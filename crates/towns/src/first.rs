//! The towns as they stand when the old country is laid out: the high street along the
//! old road, lanes off it, a quay where boats come in, villages out among the fields, and
//! houses of many ages in all of them.
//!
//! Streets are asked for on the first day. Their houses go up on the day after, when it
//! can be seen on the board who lives in each town and who of them lives from property.

use crate::Towns;
use crate::feeds;
use crate::given::*;
use crate::homes::{self, Home, Sky};
use crate::layout::{self, Laid, Wanted};
use crate::memory::*;
use crate::name;
use crate::today::Today;
use crate::villages::key_of_village;
use crate::worth::Curve;
use base::*;
use board::{FirstTown, LivesOn, Look, Opening, Start, Tray};
use land::{GroundAct, Houses, Land, StreetPlan};
use rayon::prelude::*;
use std::collections::BTreeSet;
use ways::{NodeWhat, WayAct};

pub(crate) fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Towns {
    let mut me = Towns::default();
    me.sells = Table::filled(look.land.tracts.len(), None);
    me.began = look.day;
    let new_land = opening.beginning.start == Start::NewLand;
    for f in &opening.towns {
        let id = me.towns.next_id();
        let key = key_of_town(look.land, f.at);
        // Nobody remembers when the old ones began; their market charters say so.
        let age = look.chance.who(key).why("how old a town is").between(250.0, 900.0);
        let founded = if new_land { look.day } else { look.day - (age * 365.0) as i32 };
        let tract = look.land.tract_at(f.at).or(f.tracts.first().copied()).unwrap_or(TractId(0));
        let village = me.villages.add(Village {
            key: key_of_village(look.land.tracts[tract].key, f.at),
            name: f.name.clone(), at: f.at, tract, began: founded, gone: None, market: Some(id), raised: 1, streets: Vec::new(), people: 0, saves: 0.0, keep: 0.0, on_the_ways: true,
        });
        let mut town = Town::new(key, f.name.clone(), f.at, founded, f.why.clone(), f.what, village, crate::place::has_landing(look.land, f.at));
        town.tracts = f.tracts.clone();
        town.tracts.sort_unstable();
        town.area_m2 = f.tracts.iter().map(|t| look.land.tracts[*t].area_m2).sum();
        town.people = f.people + f.country_people;
        town.country = f.country_people;
        town.inside = (f.people as f64 / (town.people as f64).max(1.0)) as f32;
        town.most = (town.people, look.day);
        for t in &f.tracts { me.sells[*t] = Some(id); }
        me.towns.add(town);
        let tag = me.ask(Asked::Node(id));
        tray.way(Party::Council(id), tag, WayAct::Node { at: f.at, what: NodeWhat::Town(id) });
    }
    me.rank();
    me.walk_about(look.land);

    let hours = feeds::hours_in(look.facts);
    let spots: Vec<Spot> = opening.towns.iter().map(|t| t.at).collect();
    let old: Vec<Old> = opening.towns.iter().enumerate().map(|(i, f)| Old { look, hours: &hours, new_land, f, town: TownId::new(i), key: me.towns[TownId::new(i)].key }).collect();

    // The villages first, since each needs a name that no other has.
    let found: Vec<Vec<(Spot, f64)>> = old.par_iter().map(|o| o.villages()).collect();
    let mut names: BTreeSet<String> = opening.towns.iter().map(|t| t.name.clone()).collect();
    let mut villages: Vec<Vec<(VillageId, Spot, f64)>> = Vec::new();
    for (o, list) in old.iter().zip(found) {
        let mut here = Vec::new();
        for (at, people) in list {
            let Some(tract) = look.land.tract_at(at) else { continue };
            let key = key_of_village(look.land.tracts[tract].key, at);
            let name = name::name(look.land, at, &|n| names.contains(n), look.chance.who(key));
            names.insert(name.clone());
            let began = if new_land { look.day } else { me.towns[o.town].founded };
            here.push((me.villages.add(Village { key, name, at, tract, began, gone: None, market: None, raised: 0, streets: Vec::new(), people: people.round() as u32, saves: 0.0, keep: 0.0, on_the_ways: false }), at, people));
        }
        villages.push(here);
    }

    me.onto_the_ways(tray);
    let streets: Vec<Vec<(Line, NewStreet)>> = old.par_iter().zip(&villages).map(|(o, v)| o.town(&spots, v)).collect();
    for (line, new) in streets.into_iter().flatten() {
        let who = Party::Council(new.town);
        let (town, plan) = (new.town, new.plan);
        let tag = me.ask(Asked::Street(Box::new(new)));
        tray.ground(who, tag, GroundAct::LayStreet { town, line, plan });
    }
    me
}

pub(crate) fn key_of_town(land: &Land, at: Spot) -> Key {
    let ground = land.tract_at(at).map_or(Key(0), |t| land.tracts[t].key);
    key_of("town").and(ground.0).and(at.x as i64 as u64).and(at.y as i64 as u64)
}

struct Old<'a> { look: &'a Look<'a>, hours: &'a [f64], new_land: bool, f: &'a FirstTown, town: TownId, key: Key }

/// One place where houses stand together, and what it needs.
struct Cluster { middle: Spot, headings: Vec<f64>, rooms: f64, a_km: f64, village: Option<VillageId> }

impl Old<'_> {
    /// The town's own streets and the lanes of its villages.
    fn town(&self, spots: &[Spot], villages: &[(VillageId, Spot, f64)]) -> Vec<(Line, NewStreet)> {
        let (look, f) = (self.look, self.f);
        let g = look.givens;
        let luck = look.chance.who(self.key).why("the first streets");
        // The roads go to the nearest towns, and one goes on where it came from.
        let mut others: Vec<Spot> = spots.iter().copied().filter(|s| *s != f.at).collect();
        others.sort_by(|a, b| a.far(f.at).total_cmp(&b.far(f.at)).then(a.cmp(b)));
        let mut headings: Vec<f64> = Vec::new();
        for o in others.iter().take(6) {
            let h = maths::atan2(o.y as f64 - f.at.y as f64, o.x as f64 - f.at.x as f64);
            let apart = |a: &f64| { let d = (a - h).rem_euclid(maths::TAU); d.min(maths::TAU - d) };
            if headings.len() < 4 && headings.iter().all(|a| apart(a) > 0.8) { headings.push(h); }
        }
        if headings.is_empty() { headings.push(luck.why("which way the road runs").between(0.0, maths::TAU)); }
        if headings.len() == 1 { headings.push(headings[0] + maths::PI); }
        let a_head = g.get(&ROOMS_A_HEAD) * (1.0 + g.get(&EMPTY_USUAL));
        // An hour is worth an hour here: nothing has a price yet.
        let a_km = g.get(&TOWN_TRIPS) * 2.0 * g.get(&HOUR_WORTH) / g.get(&WALKS_KMH) / g.get(&ROOMS_A_HEAD);
        let mut out = self.cluster(&Cluster { middle: f.at, headings, rooms: f.people as f64 * a_head, a_km, village: None }, luck);
        for (n, (id, middle, people)) in villages.iter().enumerate() {
            let luck = luck.why("a village").nth(n as i64);
            let h = luck.why("which way its lane runs").between(0.0, maths::TAU);
            out.extend(self.cluster(&Cluster { middle: *middle, headings: vec![h, h + maths::PI], rooms: people * a_head, a_km: 0.0, village: Some(*id) }, luck));
        }
        out
    }

    /// Farm people live where their fields are: a village to every few square kilometres,
    /// more people in it where the soil is better.
    fn villages(&self) -> Vec<(Spot, f64)> {
        let (land, f) = (self.look.land, self.f);
        let apart_m = self.look.given(&VILLAGES_APART_KM) * 1000.0;
        let bears = |t: TractId| { let t = &land.tracts[t]; t.area_m2 as f64 * (t.soil as f64 + 0.05) * (1.0 - maths::ease(0.08, 0.35, t.slope as f64)) };
        let mut order: Vec<(f64, TractId)> = f
            .tracts
            .iter()
            .map(|t| {
                let tract = &land.tracts[*t];
                (tract.soil as f64 * self.look.chance.who(tract.key).why("a village").around(1.0, 0.3) - tract.slope as f64, *t)
            })
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut at: Vec<Spot> = Vec::new();
        for (_, t) in &order {
            let m = land.tracts[*t].middle;
            if bears(*t) <= 0.0 || m.far(f.at) < apart_m * 0.7 || at.iter().any(|v| v.far(m) < apart_m) { continue; }
            if !land.under(m).is_some_and(|u| u.wet == land::Wet::Dry) { continue; }
            at.push(m);
        }
        if at.is_empty() { at.push(f.at); }
        let mut shares = vec![0.0f64; at.len()];
        for t in &f.tracts {
            let m = land.tracts[*t].middle;
            let near = (0..at.len()).min_by(|a, b| at[*a].far(m).total_cmp(&at[*b].far(m)).then(a.cmp(b)));
            if let Some(i) = near { shares[i] += bears(*t); }
        }
        let whole: f64 = shares.iter().sum::<f64>().max(1e-9);
        at.into_iter().zip(shares).map(|(s, b)| (s, f.country_people as f64 * b / whole)).filter(|v| v.1 >= 1.0).collect()
    }

    fn cluster(&self, c: &Cluster, luck: Chance) -> Vec<(Line, NewStreet)> {
        let look = self.look;
        let (land, g) = (look.land, look.givens);
        let Some(tract) = land.tract_at(c.middle) else { return Vec::new() };
        let sky = Sky::of(&land.tracts[tract]);
        let homes = homes::of_old(look.facts, self.hours, &land.tracts[tract], &sky, g);
        if homes.is_empty() || c.rooms <= 0.0 { return Vec::new(); }
        let rate = g.get(&cost::WAITING);
        let radius_km = maths::sqrt(c.rooms / g.get(&ROOMS_A_HA) / 100.0 / maths::PI);
        let far = c.a_km * radius_km * g.get(&WINDS);
        let curve = Curve::of(&homes, rate, far, 0.0, g);
        let saves = |at: Spot| (far - c.a_km * at.far(c.middle) / 1000.0 * g.get(&WINDS)).max(0.0);

        let mut laid: Vec<Laid> = Vec::new();
        let mut out: Vec<(Line, NewStreet)> = Vec::new();
        let mut left = c.rooms;
        let mut add = |line: Line, plan: StreetPlan, laid: &mut Vec<Laid>, left: &mut f64| {
            let Some((middle, _)) = line.at(line.length_m() / 2.0) else { return };
            let luck = luck.why("the houses of a street").nth(out.len() as i64);
            let saves = saves(middle);
            let slope = land.under(middle).map_or(0.0, |u| u.slope as f64);
            let Some(home) = likely(&homes, &curve, saves, slope, rate, luck, g) else { return };
            let deep_m = home.deep_m().max(15.0);
            let sides = layout::sides(plan);
            let plots = (line.length_m() * deep_m * sides as f64 / home.plot_m2 as f64 * 0.92) as u32;
            let count = plots.min((*left / home.rooms as f64).ceil() as u32);
            if count == 0 { return; }
            *left -= count as f64 * home.rooms as f64;
            let ground = layout::ground_under(land, &line, deep_m, sides);
            laid.push(Laid::new(line.clone(), deep_m));
            let belongs = c.village.map_or(Belongs::Town, Belongs::Village);
            let new = NewStreet { town: self.town, plan, deep_m: deep_m as f32, belongs, saves: saves as f32, first: ages(look.day.year(), &home, count, luck), ground, price_m2: 0.0, wish: None };
            out.push((line, new));
        };

        let (least, most) = (g.get(&STREET_LEAST_M), g.get(&STREET_MOST_M));
        let arm_m = (80.0 + 3.0 * maths::sqrt(c.rooms * 10.0)).clamp(least, most);
        if c.village.is_none() && crate::place::has_landing(land, c.middle) {
            if let Some(l) = layout::quay(land, c.middle, arm_m) { add(l, StreetPlan::Quay, &mut laid, &mut left); }
        }
        for (i, h) in c.headings.iter().enumerate() {
            if left <= 0.0 { break; }
            let Some(l) = layout::road(land, c.middle, *h, arm_m, luck.why("an old road").nth(i as i64)) else { continue };
            // The arms meet at the market place, so they are not asked to keep apart.
            add(l, if c.village.is_some() { StreetPlan::Lane } else { StreetPlan::OldRoad }, &mut laid, &mut left);
        }
        // Lanes off the first streets, then lanes off those, until everybody has a room.
        let plan = if self.new_land { StreetPlan::Grid } else { StreetPlan::Lane };
        let near = |at: Spot| -at.far(c.middle);
        let (mut parent, mut tries) = (0usize, 0i64);
        while left > 0.0 && parent < laid.len() {
            let luck = luck.why("a lane").nth(parent as i64 * 8 + tries);
            let long_m = luck.why("how long").between(least, (least + most) / 2.0);
            let wanted = Wanted { plan, long_m, deep_m: 25.0 };
            match layout::branch(land, look.day, &laid, parent, &wanted, &near, 1500.0, luck) {
                Some(l) if tries < 7 => {
                    add(l, plan, &mut laid, &mut left);
                    tries += 1;
                }
                _ => {
                    parent += 1;
                    tries = 0;
                }
            }
        }
        out
    }
}

/// The house that somebody would most likely have built there, in the course of centuries.
fn likely(homes: &[Home], curve: &Curve, saves: f64, slope: f64, rate: f64, luck: Chance, g: &Givens) -> Option<Home> {
    let let_out = 1.0 - g.get(&EMPTY_USUAL);
    let room = (curve.edge_room as f64 + saves) * let_out;
    let mut best: Option<(f64, Home)> = None;
    for (i, h) in homes.iter().enumerate() {
        // Whoever built it reckoned a little differently from the next.
        let a_year = h.a_year(rate) * luck.why("how they reckoned").nth(i as i64).around(1.0, g.get(&DIFFER));
        let steep = if slope > h.steepest as f64 { 0.3 * room } else { 0.0 };
        let leaves = (room - a_year - steep) * h.rooms as f64 / h.plot_m2 as f64;
        // Where nothing is left over anywhere, what costs least is built.
        let worth = if leaves > 0.0 { leaves } else { (room - a_year - steep) * 1.0e-3 };
        if best.is_none_or(|b| worth > b.0) { best = Some((worth, *h)); }
    }
    best.map(|b| b.1)
}

/// Houses of one street, built over some generations.
fn ages(year: i32, home: &Home, count: u32, luck: Chance) -> Vec<First> {
    let rows = (1 + count / 12).min(4);
    (0..rows)
        .map(|i| {
            let u = luck.why("when they were built").nth(i as i64).unit().max(0.02);
            let age = (-maths::ln(u) * 0.6 * home.years as f64) as i32 + 1;
            let n = count / rows + u32::from(i < count % rows);
            First { build: home.build, wall: home.wall, storeys: home.storeys, built: year - age, count: n }
        })
        .filter(|f| f.count > 0)
        .collect()
}

/// Gives the houses of the first day to whoever lives from property in the town, once the
/// board says who that is. Where nobody does they belong to the families themselves, the
/// better off holding more of them.
pub(crate) fn hand_out(me: &mut Towns, look: &Look, today: &Today, tray: &mut Tray) {
    if me.waiting.is_empty() { return; }
    let waiting = std::mem::take(&mut me.waiting);
    for w in waiting {
        let owners: Vec<(Party, f64)> = {
            let of = |only: bool| -> Vec<(Party, f64)> {
                today
                    .groups_of(w.town)
                    .map(|g| (g, &look.board.groups[g]))
                    .filter(|(_, l)| !only || l.lives_on == LivesOn::Property)
                    .map(|(g, l)| (Party::Group(g), l.coin.to_f64().max(0.0) + (l.women + l.men) as f64 * 0.01))
                    .collect()
            };
            let landlords = of(true);
            if landlords.is_empty() { of(false) } else { landlords }
        };
        // A town nobody lives in yet: its council holds them until somebody comes.
        const WAITS_DAYS: i32 = 60;
        if owners.is_empty() && look.day - w.since < WAITS_DAYS {
            me.waiting.push(w);
            continue;
        }
        let luck = look.chance.who(look.land.streets[w.street].key).why("whose houses these are");
        let weights: Vec<f64> = owners.iter().map(|o| o.1).collect();
        let owner = |i: usize| luck.nth(i as i64).pick(&weights).map_or(Party::Council(w.town), |k| owners[k].0);
        for (i, f) in w.first.iter().enumerate() {
            let houses = Houses { build: f.build, material: f.wall, built: f.built, storeys: f.storeys, count: f.count, empty: 0, owner: owner(i) };
            tray.ground(houses.owner, NO_ANSWER, GroundAct::House { street: w.street, houses });
        }
        crate::ground::take(look, tray, &w.ground, owner(0), None);
    }
}
