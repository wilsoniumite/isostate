//! Villages: where they lie, what they are called and who lives in them; and when a market
//! in one of them would be worth its keep.
//!
//! Farm people live where their fields are, and miners by the pit. Such a place needs no
//! market of its own: somebody goes to town for all of it. So a village has a name and
//! lanes, and everything in it is bought and sold at the town's prices.
//!
//! A market comes about in one way only. Once a year each village asks what its people and
//! all those round about would save if they had a market here, in walking and carting, and
//! what the hands would cost that keep one. A full market takes some six hundred, since every
//! good needs two who compete for its sale. Where nobody can reach another market two dozen
//! are enough for a post. The village keeps its name when it is raised, and has it still when
//! the market has gone.

use crate::Towns;
use crate::given::*;
use crate::ground;
use crate::layout;
use crate::markets;
use crate::memory::*;
use crate::name;
use crate::place::{self, Cause};
use crate::today::Today;
use base::*;
use board::{Call, Happening, LivesOn, Look, Market, Thing, Tray, What};
use books::{Leased, Terms};
use land::StreetPlan;
use std::collections::BTreeMap;
use ways::{NodeWhat, WayAct};

/// Nobody founds a market again so near to where the player has ended one (treaty 43).
pub(crate) const SHUT_M: f64 = 3000.0;

pub(crate) fn key_of_village(tract: Key, at: Spot) -> Key { key_of("village").and(tract.0).and(at.x as i64 as u64).and(at.y as i64 as u64) }

/// A village in which a market would pay: what kind of one, the reason, and the land that
/// would come to it at once.
pub(crate) struct Site { pub village: VillageId, pub what: Market, pub cause: Cause, pub comes: Vec<TractId> }

/// What became of a village's year: what a market would save and take, and what follows.
pub(crate) enum VillageWish { Asked { saves: f64, keep: f64, raised: bool }, Gone }

/// Once a year for every village. Whether it is really raised is asked again when all who
/// have their turn today are through, one after the other, so that two know of each other.
pub(crate) fn turn(me: &Towns, look: &Look, today: &Today, id: VillageId) -> Option<VillageWish> {
    let v = &me.villages[id];
    if v.everybody() == 0 && v.streets.is_empty() && look.day.years_since(v.began) > look.given(&GROWN_OVER) { return Some(VillageWish::Gone); }
    let r = reckon(me, look, today, id)?;
    Some(VillageWish::Asked { saves: r.draws.saved, keep: r.keep, raised: r.pays() })
}

/// What a market in a village would do, what kind of one could be held there, and what that
/// would take. Hours of common work in a year.
pub(crate) struct Reckoned { pub draws: ground::Draws, pub what: Market, pub keep: f64 }

impl Reckoned {
    pub fn pays(&self) -> bool { self.draws.saved > 0.0 && self.draws.saved >= self.keep }
}

/// None before anybody has looked over the ways, as on the first morning of an old country: then
/// every market seems out of reach, and twenty towns would be founded where nobody lives.
pub(crate) fn reckon(me: &Towns, look: &Look, today: &Today, id: VillageId) -> Option<Reckoned> {
    let v = &me.villages[id];
    ground::reach(look, v.tract)?;
    let town = me.sells.get(v.tract).copied().flatten()?;
    let draws = ground::draws(me, look, today, v.tract);
    let keep = |m| markets::keep_hours(m, ground::full_hands(look, town), draws.at_the_door, cost::year_hours(look, town), look.givens);
    // A full one if it would pay, and else whatever is enough here.
    let least = markets::least(draws.next_km, look.givens);
    let what = if draws.saved >= keep(Market::Town) { Market::Town } else { least };
    let keep = keep(what);
    Some(Reckoned { draws, what, keep })
}

/// Would the market that is being got ready in a village still pay? What was begun as a post, because no
/// market was within reach, is one still if another has come nearer by a bend in the road: a post that
/// stands is kept by the same measure (`Towns::stays`).
pub(crate) fn still_pays(me: &Towns, look: &Look, today: &Today, id: VillageId) -> Option<Reckoned> {
    let mut r = reckon(me, look, today, id)?;
    if !r.pays() && r.draws.next_km > look.given(&FAR_KM) * look.given(&GIVES_WAY) {
        let town = me.sells.get(me.villages[id].tract).copied().flatten()?;
        r.what = Market::Post;
        r.keep = markets::keep_hours(Market::Post, ground::full_hands(look, town), r.draws.at_the_door, cost::year_hours(look, town), look.givens);
    }
    Some(r).filter(Reckoned::pays)
}

/// Would a market here be worth its keep to those it saves the way? If so, the best village
/// for it within an hour's walk.
pub(crate) fn weigh(me: &Towns, look: &Look, today: &Today, id: VillageId) -> Option<Site> {
    let Reckoned { draws: d, what, .. } = reckon(me, look, today, id).filter(Reckoned::pays)?;
    let land = look.land;
    let g = look.givens;
    let at = me.villages[id].at;
    const NEAR_M: f64 = 3500.0;
    let mut best: Option<(f64, VillageId, Cause)> = None;
    for (o, v) in me.villages.iter() {
        let far = v.at.far(at);
        // A market is given to people. Where everybody has left there is nobody to keep it.
        if !v.stands() || v.everybody() == 0 || far > NEAR_M || !d.comes.contains(&v.tract) || me.shut.iter().any(|s| s.far(v.at) < SHUT_M) { continue; }
        let t = &land.tracts[v.tract];
        let mut p = today.offers(look, v.tract);
        if t.by_sea { p.harbour = place::harbour(land, v.at); }
        // Whoever lives there already will keep it. A works with many hands is a reason by itself.
        let living = v.people as f64 / (g.get(&FIRST_HANDS) * g.get(&HEADS_A_HAND));
        let works = today.sited.iter().filter(|s| s.gate.far(v.at) < NEAR_M / 2.0).max_by(|a, b| a.hands.total_cmp(&b.hands).then(b.works.cmp(&a.works)));
        let hands = works.map_or(0.0, |w| w.hands as f64 / g.get(&FIRST_HANDS));
        let (cause, _) = p.best(g).unwrap_or((Cause::Far((d.next_km / g.get(&WINDS)) as f32), 0.0));
        let cause = works.filter(|_| hands >= 1.0).map_or(cause, |w| Cause::Works(w.works));
        let level = maths::ease(0.05, 0.25, t.slope as f64);
        let worth = 1.0 + p.pull(g) + (hands + living).min(3.0) * 0.3 - level - far / 10_000.0;
        if best.is_none_or(|b| worth > b.0) { best = Some((worth, o, cause)); }
    }
    let (_, village, cause) = best?;
    Some(Site { village, what, cause, comes: d.comes })
}

/// Of the people who live in each way, the share who live out in the country, and for each village how many
/// live in its lanes, how many on the farms round it and how many out there have no roof.
pub(crate) struct Housed { pub out: [f32; board::LIVINGS.len()], pub villages: Vec<(VillageId, [u32; 3])> }

/// Where the people of one group sleep who have rooms of their own: the part of them out on the land, the part of
/// them in houses on the farms, and the part in the lanes of each village.
#[derive(Default)]
struct Sleeps { out: f64, farm: f64, lanes: Vec<(VillageId, f64)> }

/// By where their rooms are: on a farm of their own, in a house of their own in a street or a lane, or let to
/// them there. Never more in a room than can lie in one: `people` say who of each group has no roof
/// (`GroupLine::roofless`), and those are out where the ground is that they mean to live from. Servants who live in
/// (`GroupLine::serves`) are where the houses are in which they serve, and the rooms of their group are those of the
/// others among them: counted by these, eight in ten servants of a country were townspeople on its first morning
/// and villagers a week later, and no one of them had moved. Whoever has
/// come under another town since and still has rooms here is counted in the lane where he lives, and among the
/// country people of his own town.
pub(crate) fn housed(me: &Towns, look: &Look, today: &Today, id: TownId, lets: &[Let]) -> Housed {
    let t = &me.towns[id];
    let ours = |g: GroupId| look.board.groups.get(g).is_some_and(|l| l.town == id && l.gone.is_none());
    let lane = |s: StreetId| me.streets.get(s).and_then(|a| a.as_ref()).and_then(|a| a.village);
    let mut lanes: BTreeMap<VillageId, f64> = BTreeMap::new();
    let heads = |l: &board::GroupLine| (l.women + l.men + l.children) as f64;
    let at_home = |l: &board::GroupLine| heads(l) * (1.0 - l.serves.clamp(0.0, 1.0) as f64);
    let a_room = |l: &board::GroupLine, least: f64| (at_home(l) - l.roofless as f64).max(0.0) / (l.rooms as f64).max(least).max(1e-9);
    // Rooms in the streets by whoever lives in them: let to them, and their own.
    let mut rooms: BTreeMap<GroupId, Vec<(Option<VillageId>, f64)>> = BTreeMap::new();
    for l in lets.iter().filter(|l| !l.shop) {
        let Party::Group(g) = look.books.deal(l.deal).from else { continue };
        if ours(g) { rooms.entry(g).or_default().push((lane(l.street), l.rooms as f64)); continue; }
        // Their land sells elsewhere by now, and they still live in this lane.
        let (Some(v), Some(l_)) = (lane(l.street), look.board.groups.get(g).filter(|g| g.gone.is_none())) else { continue };
        *lanes.entry(v).or_default() += l.rooms as f64 * a_room(l_, l.rooms as f64);
    }
    for s in &t.streets {
        let Some(street) = look.land.streets.get(*s).filter(|s| s.gone.is_none()) else { continue };
        for h in street.houses.iter().filter(|h| h.own > 0) {
            if let Party::Group(g) = h.owner && ours(g) { rooms.entry(g).or_default().push((lane(*s), crate::homes::rooms_in(look.facts, h.build, h.storeys) * h.own as f64)); }
        }
    }

    // Everybody of each kind, and those of them who live out there.
    let (mut all, mut outside) = ([0.0f64; board::LIVINGS.len()], [0.0f64; board::LIVINGS.len()]);
    let (mut on_farms, mut roofless) = (0.0, 0.0);
    let before = today.out.get(id.index()).copied().unwrap_or(t.out);
    let mut sleeps: BTreeMap<GroupId, Sleeps> = BTreeMap::new();
    for g in today.groups_of(id) {
        let l = &look.board.groups[g];
        let k = l.lives_on as usize;
        all[k] += heads(l);
        let n = at_home(l);
        let none = (l.roofless as f64).min(n);
        // Farm people camp by their fields, and the others wherever they were.
        let out = if k == LivesOn::Land as usize { 1.0 } else { before[k] as f64 };
        outside[k] += none * out;
        roofless += none * out;
        let there = rooms.get(&g).map_or(&[][..], |r| r);
        let in_streets: f64 = there.iter().map(|r| r.1).sum();
        let farm = l.farm_rooms as f64;
        // In the lanes of a neighbour, from before their land came to this town.
        let elsewhere: f64 = look.books.owes(Party::Group(g)).into_iter().filter_map(|d| match look.books.deal(d).terms {
            Terms::Lease { what: Leased::Rooms { street, rooms }, .. } if look.land.streets.get(street).is_some_and(|s| s.town != id) => Some(rooms as f64),
            _ => None,
        }).sum();
        let sum = in_streets + farm + elsewhere;
        // Whoever has a roof and no rooms of his own lodges with others who live as he does.
        let they = if sum <= 0.0 {
            Sleeps { out, farm: out * (k == LivesOn::Land as usize) as u8 as f64, lanes: Vec::new() }
        } else {
            let mut by: BTreeMap<VillageId, f64> = BTreeMap::new();
            for (v, r) in there { if let Some(v) = v { *by.entry(*v).or_default() += r / sum; } }
            Sleeps { out: (farm + elsewhere) / sum + by.values().sum::<f64>(), farm: farm / sum, lanes: by.into_iter().collect() }
        };
        on_farms += (n - none) * they.farm;
        outside[k] += (n - none) * they.out;
        for (v, part) in &they.lanes { *lanes.entry(*v).or_default() += (n - none) * part; }
        sleeps.insert(g, they);
    }
    // Servants, by the hours for which each house keeps them.
    for g in today.groups_of(id) {
        let l = &look.board.groups[g];
        let n = heads(l) - at_home(l);
        if n <= 0.0 { continue; }
        let houses: Vec<(GroupId, f64)> = look.books.is_owed(Party::Group(g)).into_iter().filter_map(|d| match (look.books.deal(d).from, &look.books.deal(d).terms) {
            (Party::Group(of), Terms::Job { hours_a_day, .. }) => Some((of, hours_a_day.to_f64())),
            _ => None,
        }).collect();
        let hours: f64 = houses.iter().map(|h| h.1).sum();
        for (of, h) in houses {
            let n = n * h / hours.max(1e-9);
            // Whoever serves in a house in another town for some weeks is of the land there and not of ours.
            let Some(they) = sleeps.get(&of) else { outside[l.lives_on as usize] += n; continue };
            outside[l.lives_on as usize] += n * they.out;
            on_farms += n * they.farm;
            for (v, part) in &they.lanes { *lanes.entry(*v).or_default() += n * part; }
        }
    }
    let here: Vec<VillageId> = me.villages_of(id).collect();
    let farms = crate::farmsteads::by_village(me, look, id, &here);
    let known: f64 = farms.values().sum();
    // Whoever has no roof is where the farms are, and where there are none yet by whatever village is near.
    let part = |v: &VillageId| if known > 0.0 { farms.get(v).copied().unwrap_or(0.0) / known } else { 1.0 / here.len().max(1) as f64 };
    let villages = here.iter().map(|v| (*v, [lanes.get(v).copied().unwrap_or(0.0), on_farms * part(v), roofless * part(v)].map(|n| n.round() as u32))).collect();
    let mut shares = before;
    for k in 0..board::LIVINGS.len() { if all[k] > 0.0 { shares[k] = (outside[k] / all[k]).min(1.0) as f32; } }
    Housed { out: shares, villages }
}

impl Towns {
    /// Carts have a place to stop in every village. Asked for once, when it begins.
    pub(crate) fn onto_the_ways(&mut self, tray: &mut Tray) {
        for (id, v) in self.villages.iter_mut().filter(|(_, v)| !v.on_the_ways && v.stands()) {
            v.on_the_ways = true;
            tray.way(Party::Nobody, NO_ANSWER, WayAct::Node { at: v.at, what: NodeWhat::Village(id) });
        }
    }

    /// The villages on a town's land, in the order of their ids.
    pub(crate) fn villages_of(&self, town: TownId) -> impl Iterator<Item = VillageId> + '_ {
        self.villages.iter().filter(move |(_, v)| v.stands() && self.sells.get(v.tract).copied().flatten() == Some(town)).map(|x| x.0)
    }

    /// The nearest village within so many metres.
    pub(crate) fn village_near(&self, at: Spot, within_m: f64) -> Option<VillageId> {
        self.villages.iter().filter(|(_, v)| v.stands()).map(|(id, v)| (v.at.far(at), id)).filter(|x| x.0 <= within_m).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.1)
    }

    /// Somebody has built a house where there was none for a mile.
    pub(crate) fn begin_village(&mut self, look: &Look, at: Spot) -> Option<VillageId> {
        let tract = look.land.tract_at(at)?;
        let key = key_of_village(look.land.tracts[tract].key, at);
        let name = name::name(look.land, at, &|n| self.villages.iter().any(|(_, v)| v.name == n), look.chance.who(key));
        let id = self.villages.add(Village { key, name, at, tract, began: look.day, gone: None, market: None, raised: 0, streets: Vec::new(), people: 0, on_farms: 0, roofless: 0, saves: 0.0, keep: 0.0, on_the_ways: false, ready: None });
        self.find_places(look, Some(id));
        Some(id)
    }

    /// The village that a new street out in the fields belongs to: the nearest, or one that
    /// begins with it. A village begins only as far from all others as those of the old
    /// country lie from one another; in between it is a few houses of the nearest.
    pub(crate) fn village_for(&mut self, look: &Look, at: Spot) -> Option<VillageId> {
        self.village_near(at, look.given(&VILLAGES_APART_KM) * 1000.0).or_else(|| self.begin_village(look, at))
    }

    /// A village is given a market: a point on the roads, a council if it is a full one, and
    /// the land that has it nearer here. The people on that land come along; others come if
    /// they like it. Name and streets are there already.
    pub(crate) fn raise(&mut self, look: &Look, today: &Today, site: Site, tray: &mut Tray) -> TownId {
        let land = look.land;
        let v = &self.villages[site.village];
        let (at, name, times, lanes, people) = (v.at, v.name.clone(), v.raised, v.streets.clone(), v.people);
        let mut key = crate::first::key_of_town(land, at);
        // A second market at the same place is another town.
        if times > 0 { key = key.and(times as u64); }
        let why = site.cause.said_at(land, at);
        let id = self.towns.add(Town::new(key, name, at, look.day, why.clone(), site.what, site.village, place::has_landing(land, at)));
        let v = &mut self.villages[site.village];
        v.market = Some(id);
        v.raised = v.raised.saturating_add(1);
        v.streets.clear();
        let tag = self.ask(Asked::Node(id));
        tray.way(Party::Council(id), tag, WayAct::Node { at, what: NodeWhat::Town(id) });
        tray.call(Call::TownFounded { town: id });
        let mut round = 0.0;
        for t in site.comes {
            let from = self.sells[t];
            self.move_tract(land, t, id, tray);
            tray.call(Call::District { tract: t, from, to: id });
            round += today.live.get(t).map_or(0.0, |l| (l[0] + l[1]) as f64);
        }
        self.walk_about(land);
        // Those of the village itself, who are among those of the land, are the first of its own
        // streets. On its first market day for rooms they are counted.
        self.towns[id].inside = (people as f64 / f64::max(round, 1.0)).min(1.0) as f32;

        // The cottages by the shaft and the inn at the ford are the town's now.
        for s in &lanes {
            self.move_street(*s, id, tray);
            let Some(a) = self.streets.get_mut(*s).and_then(|a| a.as_mut()) else { continue };
            a.village = None;
            let (rooms, empty) = (a.rooms, (a.rooms - a.let_out).max(0.0));
            let l = &mut self.towns[id].lanes;
            *l = [(l[0] - rooms).max(0.0), (l[1] - empty).max(0.0)];
        }
        if lanes.is_empty() { self.first_streets(look, id, tray); }

        let mut of = vec![Thing::Town(id)];
        of.extend(site.cause.thing());
        let (what, said, weight) = match site.what {
            Market::Town => (What::TownFounded, "towns.founded", 1.5),
            Market::Post => (What::PostFounded, "towns.post.founded", 1.0),
        };
        tray.tell(Happening { day: look.day, what, of, at: Some(at), said: Said::new(said).with(Arg::Town(id)), because: Some(why), weight });
        id
    }

    /// A market held where nobody has built yet, by a player's wish: a street along the road
    /// that is there, or two towards the nearest town and away from it.
    fn first_streets(&mut self, look: &Look, id: TownId, tray: &mut Tray) {
        let land = look.land;
        let (at, key) = (self.towns[id].at, self.towns[id].key);
        let luck = look.chance.who(key).why("the first streets");
        let first_m = 2.0 * look.given(&STREET_LEAST_M);
        let mut lines: Vec<Line> = Vec::new();
        for l in look.ways.links_in(&base::geo::Bounds::of(&[at]).grown(150.0), look.day) {
            let link = &look.ways.links[l];
            if link.closed.is_some() || look.facts.way_kinds[link.kind].medium != facts::Medium::Road { continue; }
            let Some((_, along, far)) = link.line.nearest(at) else { continue };
            if far > 120.0 { continue; }
            let (from, to) = ((along - first_m).max(0.0), (along + first_m).min(link.line.length_m()));
            let steps = ((to - from) / 40.0).ceil().max(1.0) as i32;
            lines.push(Line((0..=steps).filter_map(|i| link.line.at(from + (to - from) * i as f64 / steps as f64).map(|x| x.0)).collect()));
            break;
        }
        if lines.is_empty() {
            let nearest = self.towns.iter().filter(|(o, t)| *o != id && t.stands()).map(|(_, t)| t.at).min_by(|a, b| a.far(at).total_cmp(&b.far(at)).then(a.cmp(b)));
            let toward = nearest.map_or(luck.between(0.0, maths::TAU), |o| maths::atan2(o.y as f64 - at.y as f64, o.x as f64 - at.x as f64));
            for (i, h) in [toward, toward + maths::PI].into_iter().enumerate() { lines.extend(layout::road(land, at, h, first_m, first_m * 0.9, luck.nth(i as i64))); }
        }
        for line in lines {
            let (plan, deep_m) = (StreetPlan::OldRoad, look.given(&BURGAGE_M));
            let half_m = plan.half_m();
            let ground = layout::ground_under(land, &line, half_m as f64, deep_m, plan.sides());
            let new = NewStreet { town: id, plan, half_m, deep_m: deep_m as f32, belongs: Belongs::Town, saves: 0.0, first: Vec::new(), ground, price_m2: 0.0, wish: None };
            self.lay(tray, Party::Council(id), line, new);
        }
    }
}
