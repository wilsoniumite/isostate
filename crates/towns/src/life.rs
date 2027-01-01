//! How land and lanes come under another town, and how a market grows, shrinks or ends.
//!
//! Founding (`villages.rs`), keeping and ending go by one sum: what the walking and carting
//! it saves is worth to everybody who comes, against the hands that keep it. A market is not
//! given up as long as it still has the customers that such a market lives on, or one could
//! be founded for its people and ended for its savings in turn. And those hands have to be there
//! (`founders.rs`): it ends when they have left.

use crate::Towns;
use crate::given::*;
use crate::ground;
use crate::markets;
use crate::memory::*;
use crate::today::Today;
use base::*;
use board::{Call, Happening, Look, Market, Thing, Tray, What};
use land::{GroundAct, Land};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// So many of the largest towns are kept in order, for the news.
const FIRST_TOWNS: usize = 12;

fn put_in<T: Ord>(list: &mut Vec<T>, what: T) {
    if let Err(i) = list.binary_search(&what) { list.insert(i, what); }
}
pub(crate) fn take_out<T: Ord>(list: &mut Vec<T>, what: &T) {
    if let Ok(i) = list.binary_search(what) { list.remove(i); }
}

/// Is a market worth its keep? In hours of common work a year.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Worth {
    /// What its people and its country save because they need not go to the next one.
    pub saves: f64,
    /// What the hands of a full market cost there, and those of a post.
    pub full: f64,
    pub post: f64,
    /// Kilometres to a better market to which its people could go instead: a full one, or a
    /// post to which more belong. None if there is none within `FAR_KM`, as everybody measures it.
    pub better_km: Option<f64>,
}
impl Worth {
    pub fn keep(&self, what: Market) -> f64 { if what == Market::Town { self.full } else { self.post } }
}

impl Towns {
    /// Tracts that were cut in two since yesterday sell where their parent did.
    pub(crate) fn catch_up(&mut self, look: &Look) {
        let land = look.land;
        for i in self.sells.len()..land.tracts.len() {
            let id = TractId::new(i);
            let from = land.tracts[id].from;
            let town = from.and_then(|p| self.sells.get(p).copied().flatten());
            self.sells.add(town);
            // A village lies on one side of the cut.
            if let Some(p) = from {
                for (_, v) in self.villages.iter_mut().filter(|(_, v)| v.tract == p) { v.tract = land.tract_at(v.at).unwrap_or(id); }
            }
            let Some(t) = town.and_then(|t| self.towns.get_mut(t)) else { continue };
            if let Some(p) = from { take_out(&mut t.tracts, &p); }
            // Whoever builds may have a piece of it as he could have had the whole.
            if let Some(saves) = from.and_then(|p| t.offers.iter().find(|o| o.0 == p)).map(|o| o.1) { t.offers.push((id, saves)); }
            put_in(&mut t.tracts, id);
        }
        if self.belongs.len() < land.tracts.len() {
            for (_, t) in self.towns.iter_mut() { t.offers.retain(|o| land.tracts[o.0].into.is_empty()); }
            let mut rows = self.belongs.rows().to_vec();
            for i in rows.len()..land.tracts.len() {
                // Each piece of what was cut in two belongs where the whole did.
                let place = land.tracts[TractId::new(i)].from.and_then(|p| rows.get(p.index()).copied().flatten());
                rows.push(place);
            }
            self.belongs = Arc::new(Table::from_vec(rows));
        }
    }

    /// Says of each piece of land which village or town is next to it, if one is as near as villages lie to one another: of all land at the beginning (`of` none), and after
    /// that of the land next to a village that begins, or of what belonged to one that is given up. Of land that sells somewhere only those are asked that sell there too: its people have gone there with their
    /// neighbours for as long as anybody remembers. Ground with streets of a town on it is the town's ([`Towns::takes_in`]), however near a village lies to it: a city reaches further out than
    /// villages lie from one another, and those that began at its edge took half of it along to a market forty kilometres off.
    pub(crate) fn find_places(&mut self, look: &Look, of: Option<VillageId>) {
        let (land, near_km) = (look.land, look.given(&VILLAGES_APART_KM));
        let sells = |v: &Village| v.market.or_else(|| self.sells.get(v.tract).copied().flatten());
        // The ground under the streets of each town: for one village that of the towns round it will do.
        let mut built: BTreeMap<TractId, VillageId> = BTreeMap::new();
        let round = of.map(|v| self.villages[v].at);
        for (id, a) in self.streets.iter() {
            let (Some(a), Some(s)) = (a.as_ref().filter(|a| a.village.is_none()), land.streets.get(id).filter(|s| s.gone.is_none())) else { continue };
            if round.is_some_and(|at| s.line.0.first().is_none_or(|p| p.far(at) > 4.0 * near_km * 1000.0)) { continue; }
            let town = &self.towns[a.town];
            let Some(tract) = s.line.at(s.line.length_m() / 2.0).and_then(|m| land.tract_at(m.0)).filter(|_| town.stands()) else { continue };
            built.entry(tract).or_insert(town.village);
        }
        // What lies next to a village that the town has taken in lies next to the town.
        let whose = |id: VillageId, v: &Village| if v.market.is_some() { id } else { built.get(&v.tract).copied().unwrap_or(id) };
        let there: Vec<(VillageId, Spot, Option<TownId>)> = self.villages.iter().filter(|(_, v)| v.gone.is_none()).map(|(id, v)| (whose(id, v), v.at, sells(v))).collect();
        let around = markets::Around::new(there.iter().map(|v| v.1.km()).collect(), near_km);
        let begins = of.filter(|v| self.villages[*v].gone.is_none());
        let rows: Vec<Option<VillageId>> = land.tracts.rows().par_iter().enumerate().with_min_len(1024).map(|(i, t)| {
            let id = TractId::new(i);
            let was = self.belongs.get(id).copied().flatten();
            // Where one begins it takes what lies nearer to it, and where one ends all that it had goes to others.
            if of.is_some() && begins.is_none() && was != of { return was; }
            if let Some(v) = begins && t.middle.far(self.villages[v].at) > near_km * 1000.0 { return was; }
            if t.is_water() || !t.into.is_empty() || there.is_empty() { return None; }
            if let Some(town) = built.get(&id) { return Some(*town); }
            let now = self.sells.get(id).copied().flatten();
            let (x, y) = t.middle.km();
            let mut best: Option<(f64, usize)> = None;
            around.within(x, y, near_km, |n, far| if now.is_none_or(|_| there[n].2 == now) && best.is_none_or(|b| (far, n) < b) { best = Some((far, n)); });
            best.map(|b| there[b.1].0)
        }).collect();
        self.belongs = Arc::new(Table::from_vec(rows));
    }

    /// A street of a town has come to lie here, and the ground is the town's from now on. If a village stands on it that is a quarter of the town, and its fields go along: a village sells as one
    /// with all that belongs to it, and where its own ground is the town's it has no market to choose.
    pub(crate) fn takes_in(&mut self, land: &Land, town: TownId, at: Spot) {
        let town = self.towns[town].village;
        let Some(tract) = land.tract_at(at).filter(|t| !land.tracts[*t].is_water()) else { return };
        if self.belongs.get(tract).is_none_or(|v| *v == Some(town)) { return; }
        let quarters: Vec<VillageId> = self.villages.iter().filter(|(_, v)| v.stands() && v.tract == tract).map(|x| x.0).collect();
        let belongs = Arc::make_mut(&mut self.belongs);
        belongs[tract] = Some(town);
        if quarters.is_empty() { return; }
        for (_, v) in belongs.iter_mut() { if v.is_some_and(|v| quarters.contains(&v)) { *v = Some(town); } }
    }

    /// Where a piece of land sells whose fields belong to a village: where that sells, or in the market that is held there.
    pub(crate) fn sells_with(&self, tract: TractId) -> Option<TownId> {
        let v = self.villages.get((*self.belongs.get(tract)?)?)?;
        v.market.or_else(|| self.sells.get(v.tract).copied().flatten()).filter(|t| self.towns.get(*t).is_some_and(|t| t.stands()))
    }

    /// The land that comes under a market which more or less of it would have nearer: whole villages with their fields, and what belongs to none by itself.
    pub(crate) fn with_their_fields(&self, look: &Look, comes: Vec<TractId>) -> Vec<TractId> {
        let land = look.land;
        let mut it_comes = vec![false; land.tracts.len()];
        for t in &comes { it_comes[t.index()] = true; }
        let asks = |t: TractId| self.belongs.get(t).copied().flatten().map_or(t, |v| self.villages[v].tract);
        land.tracts.iter().filter(|(id, t)| t.into.is_empty() && !t.is_water() && it_comes[asks(*id).index()]).map(|x| x.0).collect()
    }

    /// Streets that others had laid out: a street for the houses of a works, a player's own.
    pub(crate) fn adopt(&mut self, look: &Look, tray: &mut Tray) {
        let land = look.land;
        while self.streets.len() < land.streets.len() { self.streets.add(None); }
        let new: Vec<StreetId> = self.streets.iter().filter(|(id, a)| a.is_none() && land.streets[*id].gone.is_none()).map(|x| x.0).collect();
        for id in new {
            let s = &land.streets[id];
            let Some(town) = self.standing(s.town) else { continue };
            let at = self.towns[town].at;
            let middle = s.line.at(s.line.length_m() / 2.0).map_or(at, |m| m.0);
            let belongs = if self.towns[town].is_out(middle) { Belongs::Fields } else { Belongs::Town };
            self.enter_street(look, id, s.town, middle, belongs, 0.0, tray);
        }
    }

    /// Itself, or if it has ended the town where its people go to market today: they live in a village again. The board says the same of it tomorrow ([`board::now`]).
    pub(crate) fn standing(&self, town: TownId) -> Option<TownId> {
        let old = self.towns.get(town)?;
        if old.stands() { return Some(town); }
        let market = self.villages.get(old.village).and_then(|v| self.sells.get(v.tract).copied().flatten());
        let stands = |t: &TownId| self.towns.get(*t).is_some_and(|t| t.stands());
        market.filter(stands).or_else(|| self.nearest(old.at, town))
    }
    /// The nearest that stands, but for one.
    fn nearest(&self, at: Spot, not: TownId) -> Option<TownId> {
        self.towns.iter().filter(|(o, t)| *o != not && t.stands()).min_by(|a, b| a.1.at.far(at).total_cmp(&b.1.at.far(at)).then(a.0.cmp(&b.0))).map(|x| x.0)
    }

    /// A street has come about that was asked for in the name of a town. Gives the town it
    /// belongs to, which may be another by now.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn enter_street(&mut self, look: &Look, id: StreetId, asked: TownId, middle: Spot, belongs: Belongs, saves: f32, tray: &mut Tray) -> Option<TownId> {
        let mut town = self.standing(asked)?;
        // The town may have ended while the surveyor was out, and is a village again; or the
        // village may have been given a market.
        let mut village = match belongs {
            Belongs::Town => (town != asked).then(|| self.towns[asked].village),
            Belongs::Village(v) => Some(v),
            Belongs::Fields => self.village_for(look, middle),
        };
        if let Some(v) = village {
            let sells = self.sells.get(self.villages[v].tract).copied().flatten();
            match self.villages[v].market {
                Some(t) => (town, village) = (t, None),
                None => town = sells.filter(|t| self.towns[*t].stands()).unwrap_or(town),
            }
        }
        while self.streets.len() <= id.index() { self.streets.add(None); }
        self.streets[id] = Some(Along { town, village, saves: if village.is_some() { 0.0 } else { saves }, rooms: 0.0, let_out: 0.0, ask: Price::default(), asked: None, empty_since: None, clearing: None, no_way: None });
        put_in(&mut self.towns[town].streets, id);
        if let Some(v) = village { put_in(&mut self.villages[v].streets, id); }
        else { self.takes_in(look.land, town, middle); }
        // Laid for one town and come to another: the land hears whose it is.
        if town != asked { tray.ground(Party::Council(town), NO_ANSWER, GroundAct::StreetTo { street: id, town }); }
        Some(town)
    }

    pub(crate) fn move_tract(&mut self, land: &Land, tract: TractId, to: TownId, tray: &mut Tray) {
        let into = &land.tracts[tract].into;
        if !into.is_empty() {
            // Cut in two since somebody spoke of it.
            for child in into { self.move_tract(land, *child, to, tray); }
            return;
        }
        let from = self.sells[tract];
        if from == Some(to) { return; }
        let m2 = land.tracts[tract].area_m2;
        if let Some(f) = from.and_then(|f| self.towns.get_mut(f)) {
            take_out(&mut f.tracts, &tract);
            f.area_m2 -= m2;
        }
        let t = &mut self.towns[to];
        put_in(&mut t.tracts, tract);
        t.area_m2 += m2;
        self.sells[tract] = Some(to);
        // The farmhouses are those of whoever sells here from now on, like the fields round them.
        if !land.tracts[tract].homes.is_empty() { tray.ground(Party::Farms(to), NO_ANSWER, GroundAct::OnFarm { tract, what: land::OnFarm::To(Party::Farms(to)) }); }
        // A village goes with the ground it lies on, and all of its lanes go with it.
        let lanes: Vec<StreetId> = self.villages.iter().filter(|(_, v)| v.tract == tract && v.stands()).flat_map(|(_, v)| v.streets.iter().copied()).collect();
        for s in lanes { self.move_street(s, to, tray); }
    }

    /// A street goes to another town with its houses, its landlords and its leases. The land
    /// is told, because it is there that a council looks for the streets it lights and drains.
    pub(crate) fn move_street(&mut self, street: StreetId, to: TownId, tray: &mut Tray) {
        let Some(a) = self.streets.get_mut(street).and_then(|a| a.as_mut()) else { return };
        let from = a.town;
        if from == to { return; }
        a.town = to;
        tray.ground(Party::Council(to), NO_ANSWER, GroundAct::StreetTo { street, town: to });
        let (rooms, empty) = (a.rooms, (a.rooms - a.let_out).max(0.0));
        let lane = a.village.is_some() as u8 as f32;
        let f = &mut self.towns[from];
        f.lanes = [(f.lanes[0] - rooms * lane).max(0.0), (f.lanes[1] - empty * lane).max(0.0)];
        take_out(&mut f.streets, &street);
        f.rooms = (f.rooms - rooms).max(0.0);
        f.empty = (f.empty - empty).max(0.0);
        let (go, stay): (Vec<Let>, Vec<Let>) = std::mem::take(&mut f.lets).into_iter().partition(|l| l.street == street);
        f.lets = stay;
        let t = &mut self.towns[to];
        put_in(&mut t.streets, street);
        t.rooms += rooms;
        t.empty += empty;
        t.lanes = [t.lanes[0] + rooms * lane, t.lanes[1] + empty * lane];
        t.lets.extend(go);
    }

    /// What would everybody have to spend more, if this market were not there?
    /// None before anybody has looked over the ways.
    pub(crate) fn worth_its_keep(&self, look: &Look, today: &Today, id: TownId) -> Option<Worth> {
        let t = &self.towns[id];
        ground::reach(look, look.land.tract_at(t.at)?)?;
        let g = look.givens;
        let c = ground::carting(self, look);
        let far = g.get(&FAR_KM);
        // Kilometres to us, and to whichever market would be next.
        let next = |tract: TractId| ground::way_to(self, look, &c, tract, |t| t != id).unwrap_or((far, None));
        let more = |tract: TractId, heads: [f64; 2]| {
            let Some(ours) = ground::way_to(self, look, &c, tract, |t| t == id) else { return 0.0 };
            let next = next(tract);
            (c.of(heads, next.0, next.1) - c.of(heads, ours.0, ours.1)).max(0.0)
        };
        let mut saves = 0.0;
        let mut door = t.own() as f64;
        for tract in &t.tracts {
            // The same people who are asked whether a market would pay them.
            let heads = today.live.get(*tract).map_or([0.0; 2], |h| h.map(|x| x as f64));
            if heads[0] + heads[1] <= 0.0 { continue; }
            if look.land.tracts[*tract].middle.far(t.at) <= g.get(&AT_THE_DOOR_KM) * 1000.0 { door += heads[0]; }
            saves += more(*tract, heads);
        }
        // Those who live in the town are at its market already.
        let own = look.land.tract_at(t.at);
        let (next_km, a_tonne) = own.map_or((far, None), next);
        let better = |o: TownId| o != id && self.towns.get(o).is_some_and(|x| x.what == Market::Town || (x.people, std::cmp::Reverse(o)) > (t.people, std::cmp::Reverse(id)));
        let better_km = own.and_then(|tract| ground::way_to(self, look, &c, tract, better)).map(|w| w.0);
        saves += c.of([0.0, t.own() as f64], next_km, a_tonne);
        let keep = |what| markets::keep_hours(what, ground::full_hands(look, id), door, cost::year_hours(look, id).0, g);
        Some(Worth { saves, full: keep(Market::Town), post: keep(Market::Post), better_km })
    }

    /// Once a year: what kind of market do the people here keep busy, if any, and who is there to
    /// keep it?
    pub(crate) fn stays(&mut self, look: &Look, today: &Today, id: TownId, tray: &mut Tray) {
        let nobody = self.towns[id].people == 0 && look.day - self.towns[id].founded > 2 * 365;
        let worth = self.worth_its_keep(look, today, id);
        let people = self.towns[id].people as f64;
        let hands = |what: Market| self.keepers(look, today, id, what);
        let (hands, full) = ([hands(Market::Town), hands(Market::Post)], ground::full_hands(look, id));
        let there = |what: Market| hands[(what == Market::Post) as usize];
        let dealers = Towns::dealers(look, id);
        self.towns[id].keepers = (hands[0] as f32, dealers as u16);
        // All of them, or it could be founded and ended in turn: what it saves, or who buys there; and
        // who sells. `has` says that it is held already.
        let holds = |what: Market, has: bool| {
            let feeds = look.given(if what == Market::Town { &FEEDS_A_MARKET } else { &FEEDS_A_POST });
            let kept = dealers > 0 && there(what) >= Towns::hands_needed(full, what, has, look.givens);
            // Where there is no saying it stays as it is.
            !nobody && kept && worth.is_none_or(|w| w.saves >= w.keep(what) || people >= feeds)
        };
        // A post is enough where nobody can go to a better market. It never gives way to a
        // smaller one: that one ends, and its people come here. Nor does one end that would pay as a
        // full one, and whose hands are still coming.
        let gives_way = look.given(&FAR_KM) * look.given(&GIVES_WAY);
        let may_be_post = worth.is_none_or(|w| w.saves >= w.full || w.better_km.is_none_or(|km| km > gives_way));
        let what = self.towns[id].what;
        let t = &mut self.towns[id];
        if what == Market::Post && worth.is_some() && holds(Market::Town, false) {
            t.what = Market::Town;
            t.poor_since = None;
            let (at, why) = (t.at, Said::new("towns.post.has_grown").with(Arg::Number(people, Unit::Count)).with(Arg::Number(hands[0].round(), Unit::Count)));
            tray.tell(Happening { day: look.day, what: What::TownFounded, of: vec![Thing::Town(id)], at: Some(at), said: Said::new("towns.founded.from_post").with(Arg::Town(id)), because: Some(why), weight: 1.5 });
            return;
        }
        if holds(what, true) && (what == Market::Town || may_be_post) {
            t.poor_since = None;
            return;
        }
        let since = *t.poor_since.get_or_insert(look.day);
        if !nobody && look.day.years_since(since) < look.given(&LAST_YEARS) { return; }
        // Is it those who keep it who are lacking, whatever it would save?
        let left = dealers == 0 || there(what) < Towns::hands_needed(full, what, true, look.givens);
        let lacks = if left { "towns.gone.dealers" } else { "towns.gone.market" };
        if what == Market::Town && may_be_post && holds(Market::Post, true) {
            // Too few are left for a full market, and there is no other for them to go to.
            t.what = Market::Post;
            t.poor_since = None;
            let at = t.at;
            self.large.retain(|t| *t != id);
            tray.tell(Happening { day: look.day, what: What::PostFounded, of: vec![Thing::Town(id)], at: Some(at), said: Said::new("towns.shrunk").with(Arg::Town(id)), because: Some(Said::new(lacks)), weight: 1.0 });
            return;
        }
        // The last town of a region is where its last people are.
        let others = self.towns.iter().any(|(o, t)| o != id && t.stands());
        if !others && !nobody { return; }
        let why = if nobody { "towns.gone.nobody" } else if what == Market::Post && !may_be_post { "towns.gone.better_near" } else { lacks };
        self.end(look, id, Said::new(why), tray);
    }

    /// The market is given up. Every piece of land goes to whichever market is next for it,
    /// and the town is a village of one of them, under the name it always had.
    pub(crate) fn end(&mut self, look: &Look, id: TownId, why: Said, tray: &mut Tray) {
        let (at, what, village) = (self.towns[id].at, self.towns[id].what, self.towns[id].village);
        let nearest = self.nearest(at, id);
        let own = look.land.tract_at(at);
        let next = |me: &Towns, tract: TractId| {
            let r = ground::reach(look, tract)?;
            [r.near, r.next].into_iter().flatten().map(|x| x.0).find(|t| *t != id && me.towns.get(*t).is_some_and(|t| t.stands()))
        };
        let into = own.and_then(|t| next(self, t)).or(nearest);
        let t = &mut self.towns[id];
        t.gone = Some(look.day);
        t.into = into;
        let people = t.own();
        let streets: Vec<StreetId> = t.streets.iter().copied().filter(|s| self.streets.get(*s).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_none())).collect();
        for s in &streets {
            if let Some(a) = self.streets.get_mut(*s).and_then(|a| a.as_mut()) { (a.village, a.saves) = (Some(village), 0.0); }
        }
        let v = &mut self.villages[village];
        (v.market, v.streets, v.people) = (None, streets, people);
        tray.call(Call::TownGone { town: id, into });
        if let Some(into) = into {
            for tract in self.towns[id].tracts.clone() {
                // A village goes as one, with its fields.
                let asked = self.belongs.get(tract).copied().flatten().map_or(tract, |v| self.villages[v].tract);
                let to = next(self, asked).unwrap_or(into);
                // For all the land of a town that ends it is said here where it sells now
                // (treaty 2). Whoever farms it may choose another market on a day of his own.
                self.move_tract(look.land, tract, to, tray);
                tray.call(Call::District { tract, from: Some(id), to });
            }
            // Its own tract may have sold elsewhere already. Then its lanes go there.
            let home = self.sells.get(self.villages[village].tract).copied().flatten().filter(|t| self.towns[*t].stands()).unwrap_or(into);
            for s in self.towns[id].streets.clone() { self.move_street(s, home, tray); }
        }
        self.walk_about(look.land);
        self.large.retain(|t| *t != id);
        let mut of = vec![Thing::Town(id)];
        of.extend(into.map(Thing::Town));
        let mut said = Said::new(if into.is_some() { "towns.gone.into" } else { "towns.gone" }).with(Arg::Town(id));
        if let Some(i) = into { said = said.with(Arg::Town(i)); }
        let (what, weight) = if what == Market::Town { (What::TownGone, 1.5) } else { (What::PostGone, 1.0) };
        tray.tell(Happening { day: look.day, what, of, at: Some(at), said, because: Some(why), weight });
    }

    pub(crate) fn rank(&mut self) {
        let mut all: Vec<(std::cmp::Reverse<u32>, TownId)> = self.towns.iter().filter(|(_, t)| t.stands() && t.what == Market::Town).map(|(id, t)| (std::cmp::Reverse(t.own()), id)).collect();
        all.sort_unstable();
        self.large = all.into_iter().take(FIRST_TOWNS).map(|x| x.1).collect();
    }

    /// Has it left behind one of the largest since it was last asked?
    pub(crate) fn overtakes(&mut self, look: &Look, id: TownId, tray: &mut Tray) {
        // A town is as large as itself, its villages not counted, and a post is none.
        if self.towns[id].what != Market::Town { return; }
        let people = self.towns[id].own();
        let mut i = match self.large.iter().position(|t| *t == id) {
            Some(i) => i,
            None => {
                let last = self.large.last().map_or(0, |t| self.towns[*t].own());
                if self.large.len() >= FIRST_TOWNS && last >= people { return; }
                self.large.truncate(FIRST_TOWNS - 1);
                self.large.push(id);
                self.large.len() - 1
            }
        };
        let mut left_behind = None;
        // By a twentieth, or two towns of one size would change places every year.
        while i > 0 && people as u64 * 20 > self.towns[self.large[i - 1]].own() as u64 * 21 {
            self.large.swap(i - 1, i);
            left_behind = Some(self.large[i]);
            i -= 1;
        }
        let Some(other) = left_behind else { return };
        tray.tell(Happening {
            day: look.day,
            what: What::TownOvertook,
            of: vec![Thing::Town(id), Thing::Town(other)],
            at: Some(self.towns[id].at),
            said: Said::new(if i == 0 { "towns.overtook.first" } else { "towns.overtook" }).with(Arg::Town(id)).with(Arg::Town(other)),
            because: None,
            weight: if i == 0 { 3.0 } else { 1.0 },
        });
    }
}
