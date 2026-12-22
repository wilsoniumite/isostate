//! How a town begins, how land comes under another one, and how a town ends.
//!
//! All three go by one sum: what the walking and carting it saves is worth to everybody
//! who comes, against the hands that keep a market. A town that has people of its own
//! counts them in, so it outlives the reason it was founded for by as long as they stay.

use crate::Towns;
use crate::given::*;
use crate::ground::{self, Site};
use crate::layout;
use crate::memory::*;
use crate::name;
use crate::place;
use crate::today::Today;
use base::*;
use board::{Call, Happening, Look, Thing, Tray, What};
use land::{GroundAct, Land, StreetPlan};
use ways::{NodeWhat, WayAct};

/// So many of the largest towns are kept in order, for the news.
const FIRST_TOWNS: usize = 12;

fn put_in<T: Ord>(list: &mut Vec<T>, what: T) {
    if let Err(i) = list.binary_search(&what) { list.insert(i, what); }
}
fn take_out<T: Ord>(list: &mut Vec<T>, what: &T) {
    if let Ok(i) = list.binary_search(what) { list.remove(i); }
}

impl Towns {
    /// Tracts that were cut in two since yesterday sell where their parent did.
    pub(crate) fn catch_up(&mut self, land: &Land) {
        for i in self.sells.len()..land.tracts.len() {
            let id = TractId::new(i);
            let from = land.tracts[id].from;
            let town = from.and_then(|p| self.sells.get(p).copied().flatten());
            self.sells.add(town);
            let Some(t) = town.and_then(|t| self.towns.get_mut(t)) else { continue };
            if let Some(p) = from { take_out(&mut t.tracts, &p); }
            put_in(&mut t.tracts, id);
        }
    }

    /// Streets that others had laid out: a street for the houses of a works, a player's own.
    pub(crate) fn adopt(&mut self, land: &Land, tray: &mut Tray) {
        while self.streets.len() < land.streets.len() { self.streets.add(None); }
        let new: Vec<StreetId> = self.streets.iter().filter(|(id, a)| a.is_none() && land.streets[*id].gone.is_none()).map(|x| x.0).collect();
        for id in new {
            let s = &land.streets[id];
            let Some(town) = self.standing(s.town) else { continue };
            // Laid for a town that has ended since: the land hears whose it is now.
            if town != s.town { tray.ground(Party::Council(town), NO_ANSWER, GroundAct::StreetTo { street: id, town }); }
            let t = &self.towns[town];
            let middle = s.line.at(s.line.length_m() / 2.0).map_or(t.at, |m| m.0);
            let country = middle.far(t.at) > 2500.0 + maths::sqrt(t.built_m2.max(0) as f64);
            let deep_m = place::lands("STREET_DEEP_M", 40.0) as f32;
            self.enter_street(id, town, deep_m, country, 0.0);
        }
    }

    /// The town that a town's land went to, if it has ended.
    pub(crate) fn standing(&self, town: TownId) -> Option<TownId> {
        let mut id = town;
        loop {
            let t = self.towns.get(id)?;
            if t.stands() { return Some(id); }
            id = t.into?;
        }
    }

    pub(crate) fn enter_street(&mut self, id: StreetId, town: TownId, deep_m: f32, country: bool, saves: f32) {
        while self.streets.len() <= id.index() { self.streets.add(None); }
        self.streets[id] = Some(Along { town, deep_m, country, saves, rooms: 0.0, let_out: 0.0, ask: Price::default(), asked: None, empty_since: None, clearing: None });
        put_in(&mut self.towns[town].streets, id);
    }

    pub(crate) fn move_tract(&mut self, land: &Land, day: Day, tract: TractId, to: TownId, tray: &mut Tray) {
        let into = &land.tracts[tract].into;
        if !into.is_empty() {
            // Cut in two since somebody spoke of it.
            for child in into { self.move_tract(land, day, *child, to, tray); }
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
        for s in ground::lanes_on(self, land, day, tract) { self.move_street(s, to, tray); }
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
        let f = &mut self.towns[from];
        take_out(&mut f.streets, &street);
        f.rooms = (f.rooms - rooms).max(0.0);
        f.empty = (f.empty - empty).max(0.0);
        let (go, stay): (Vec<Let>, Vec<Let>) = std::mem::take(&mut f.lets).into_iter().partition(|l| l.street == street);
        f.lets = stay;
        let t = &mut self.towns[to];
        put_in(&mut t.streets, street);
        t.rooms += rooms;
        t.empty += empty;
        t.lets.extend(go);
    }

    /// A town begins: a name, a point on the roads, its first streets, and the land that has
    /// it nearer here. The people on that land come along; others come if they like it.
    pub(crate) fn found(&mut self, look: &Look, site: Site, tray: &mut Tray) -> TownId {
        let land = look.land;
        let key = crate::first::key_of_town(land, site.at);
        let name = name::name(land, site.at, &|n| self.towns.iter().any(|(_, t)| t.name == n), look.chance.who(key));
        let why = site.cause.said();
        let town = Town::new(key, name, site.at, look.day, why.clone(), place::has_landing(land, site.at));
        let id = self.towns.add(town);
        let tag = self.ask(Asked::Node(id));
        tray.way(Party::Council(id), tag, WayAct::Node { at: site.at, what: NodeWhat::Town(id) });
        tray.call(Call::TownFounded { town: id });
        for t in site.comes {
            let from = self.sells[t];
            self.move_tract(land, look.day, t, id, tray);
            tray.call(Call::District { tract: t, from, to: id });
        }

        // The cottages by the shaft and the inn at the ford are in the town now.
        for s in self.towns[id].streets.clone() {
            let line = &land.streets[s].line;
            let near = line.nearest(site.at).is_some_and(|n| n.2 < 600.0);
            if let (true, Some(a)) = (near, self.streets.get_mut(s).and_then(|a| a.as_mut())) { a.country = false; }
        }

        // A street along the road that is there, or two towards the nearest towns.
        let luck = look.chance.who(key).why("the first streets");
        let mut lines: Vec<Line> = Vec::new();
        const FIRST_M: f64 = 180.0;
        for l in look.ways.links_in(&base::geo::Bounds::of(&[site.at]).grown(150.0), look.day) {
            let link = &look.ways.links[l];
            if link.closed.is_some() || look.facts.way_kinds[link.kind].medium != facts::Medium::Road { continue; }
            let Some((_, along, far)) = link.line.nearest(site.at) else { continue };
            if far > 120.0 { continue; }
            let (from, to) = ((along - FIRST_M).max(0.0), (along + FIRST_M).min(link.line.length_m()));
            let steps = ((to - from) / 40.0).ceil().max(1.0) as i32;
            lines.push(Line((0..=steps).filter_map(|i| link.line.at(from + (to - from) * i as f64 / steps as f64).map(|x| x.0)).collect()));
            break;
        }
        if lines.is_empty() {
            let mut others: Vec<Spot> = self.towns.iter().filter(|(o, t)| *o != id && t.stands()).map(|(_, t)| t.at).collect();
            others.sort_by(|a, b| a.far(site.at).total_cmp(&b.far(site.at)).then(a.cmp(b)));
            let toward = others.first().map_or(luck.between(0.0, maths::TAU), |o| maths::atan2(o.y as f64 - site.at.y as f64, o.x as f64 - site.at.x as f64));
            for (i, h) in [toward, toward + maths::PI].into_iter().enumerate() {
                lines.extend(layout::road(land, site.at, h, FIRST_M, luck.nth(i as i64)));
            }
        }
        for line in lines {
            const DEEP_M: f64 = 30.0;
            let ground = layout::ground_under(land, &line, DEEP_M, 2);
            let new = NewStreet { town: id, plan: StreetPlan::OldRoad, deep_m: DEEP_M as f32, country: false, saves: 0.0, first: Vec::new(), ground, price_m2: 0.0, wish: None };
            self.lay(tray, Party::Council(id), line, new);
        }

        let mut of = vec![Thing::Town(id)];
        of.extend(site.cause.thing());
        tray.tell(Happening {
            day: look.day,
            what: What::TownFounded,
            of,
            at: Some(site.at),
            said: Said::new("towns.founded").with(Arg::Town(id)),
            because: Some(why),
            weight: 1.5,
        });
        id
    }

    /// Once a year: is what this market saves still worth the hands that keep it?
    pub(crate) fn worth_its_keep(&self, look: &Look, today: &Today, id: TownId) -> Option<(f64, f64)> {
        let t = &self.towns[id];
        let hour = today.hour(look, id)?;
        let c = ground::carting(look, hour);
        let far = look.given(&FAR_KM);
        // How much further everybody would have to go: the difference in pounds for a tonne
        // says how many kilometres of road lie between the two markets.
        let further = |r: &ways::Reaching| -> f64 {
            let to_us = r.near.filter(|n| n.0 == id).map(|n| n.1 as f64);
            let Some(ours) = to_us else { return 0.0 };
            match r.next {
                Some((_, next)) => ((next as f64 - ours) / c.cart_km.max(1e-9)).clamp(0.0, far),
                None => (far - r.km as f64).max(0.0),
            }
        };
        let mut saved = 0.0;
        for tract in &t.tracts {
            let heads = look.board.tracts.get(*tract).map_or(0.0, |x| x.hands as f64) * look.given(&HEADS_A_HAND);
            if heads <= 0.0 { continue; }
            if let Some(r) = ground::reach(look, *tract) { saved += heads * further(&r) * c.a_km; }
        }
        // Those who live in the town itself are at its market already.
        let own = t.people.saturating_sub(t.on_land) as f64;
        let here = look.land.tract_at(t.at).and_then(|x| ground::reach(look, x)).map_or(0.0, |r| further(&r));
        Some((saved + own * here * c.a_km, ground::market_keep(look, hour)))
    }

    pub(crate) fn stays(&mut self, look: &Look, today: &Today, id: TownId, tray: &mut Tray) {
        let nobody = self.towns[id].people == 0 && look.day - self.towns[id].founded > 2 * 365;
        let poor = match self.worth_its_keep(look, today, id) {
            Some((saves, keep)) => saves < keep,
            None => nobody,
        };
        let t = &mut self.towns[id];
        if !poor && !nobody {
            t.poor_since = None;
            return;
        }
        let since = *t.poor_since.get_or_insert(look.day);
        if !nobody && look.day.years_since(since) < look.given(&LAST_YEARS) { return; }
        // The last town of a region is where its last people are.
        let others = self.towns.iter().any(|(o, t)| o != id && t.stands());
        if !others && !nobody { return; }
        let why = Said::new(if nobody { "towns.gone.nobody" } else { "towns.gone.market" });
        self.end(look, id, why, tray);
    }

    /// The market is given up. Every piece of land goes to whichever market is next for it,
    /// and what is left of the town becomes a village of one of them.
    pub(crate) fn end(&mut self, look: &Look, id: TownId, why: Said, tray: &mut Tray) {
        let at = self.towns[id].at;
        let nearest = self.towns.iter().filter(|(o, t)| *o != id && t.stands()).min_by(|a, b| a.1.at.far(at).total_cmp(&b.1.at.far(at)).then(a.0.cmp(&b.0))).map(|x| x.0);
        let own = look.land.tract_at(at);
        let next = |me: &Towns, tract: TractId| {
            let r = ground::reach(look, tract)?;
            [r.near, r.next].into_iter().flatten().map(|x| x.0).find(|t| *t != id && me.towns.get(*t).is_some_and(|t| t.stands()))
        };
        let into = own.and_then(|t| next(self, t)).or(nearest);
        self.towns[id].gone = Some(look.day);
        self.towns[id].into = into;
        tray.call(Call::TownGone { town: id, into });
        if let Some(into) = into {
            for tract in self.towns[id].tracts.clone() {
                let to = next(self, tract).unwrap_or(into);
                // For all the land of a town that ends it is said here where it sells now
                // (treaty 2). Whoever farms it may choose another market on a day of his own.
                self.move_tract(look.land, look.day, tract, to, tray);
                tray.call(Call::District { tract, from: Some(id), to });
            }
            for s in self.towns[id].streets.clone() {
                if let Some(a) = self.streets.get_mut(s).and_then(|a| a.as_mut()) {
                    a.country = true;
                    a.saves = 0.0;
                }
                self.move_street(s, into, tray);
            }
        }
        self.large.retain(|t| *t != id);
        let mut of = vec![Thing::Town(id)];
        of.extend(into.map(Thing::Town));
        let mut said = Said::new(if into.is_some() { "towns.gone.into" } else { "towns.gone" }).with(Arg::Town(id));
        if let Some(i) = into { said = said.with(Arg::Town(i)); }
        tray.tell(Happening { day: look.day, what: What::TownGone, of, at: Some(at), said, because: Some(why), weight: 1.5 });
    }

    pub(crate) fn rank(&mut self) {
        let mut all: Vec<(std::cmp::Reverse<u32>, TownId)> = self.towns.iter().filter(|(_, t)| t.stands()).map(|(id, t)| (std::cmp::Reverse(t.people), id)).collect();
        all.sort_unstable();
        self.large = all.into_iter().take(FIRST_TOWNS).map(|x| x.1).collect();
    }

    /// Has it left behind one of the largest since it was last asked?
    pub(crate) fn overtakes(&mut self, look: &Look, id: TownId, tray: &mut Tray) {
        let people = self.towns[id].people;
        let mut i = match self.large.iter().position(|t| *t == id) {
            Some(i) => i,
            None => {
                let last = self.large.last().map_or(0, |t| self.towns[*t].people);
                if self.large.len() >= FIRST_TOWNS && last >= people { return; }
                self.large.truncate(FIRST_TOWNS - 1);
                self.large.push(id);
                self.large.len() - 1
            }
        };
        let mut left_behind = None;
        // By a twentieth, or two towns of one size would change places every year.
        while i > 0 && people as u64 * 20 > self.towns[self.large[i - 1]].people as u64 * 21 {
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
