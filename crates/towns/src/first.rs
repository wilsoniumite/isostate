//! The towns and villages as they stand when the old country is laid out.
//!
//! What the streets of a town are and which houses stand along them was drawn with the plan
//! (`plan`, `ages`), before any part opened. Here they are asked for, with the lanes of the
//! villages out among the fields. Their houses go up on the day after, when it can be seen on
//! the board who lives in each town and who of them lives from property.

use crate::Towns;
use crate::ages::{Ages, Heart, Known, Past};
use crate::given::*;
use crate::layout;
use crate::memory::*;
use crate::name;
use crate::sample;
use crate::today::Today;
use crate::villages::key_of_village;
use base::*;
use board::{FirstStreet, FirstTown, LivesOn, Look, Opening, Start, Tray};
use land::{GroundAct, Houses, Land};
use crate::farmsteads::Farmhouses;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use ways::{NodeWhat, WayAct};

pub(crate) fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Towns {
    let mut me = Towns::default();
    me.sells = Table::filled(look.land.tracts.len(), None);
    me.began = look.day;
    me.laid = Some(0);
    let new_land = opening.beginning.start == Start::NewLand;
    for f in &opening.towns {
        let id = me.towns.next_id();
        let key = key_of_town(look.land, f.at);
        // Nobody remembers when the old ones began; their market charters say so.
        let age = look.chance.who(key).why("how old a town is").between(250.0, 900.0);
        let founded = if new_land { look.day } else { look.day - (age * rate::YEAR) as i32 };
        let tract = look.land.tract_at(f.at).or(f.tracts.first().copied()).unwrap_or(TractId(0));
        let village = me.villages.add(Village {
            key: key_of_village(look.land.tracts[tract].key, f.at),
            name: f.name.clone(), at: f.at, tract, began: founded, gone: None, market: Some(id), raised: 1, streets: Vec::new(), people: 0, on_farms: 0, roofless: 0, saves: 0.0, keep: 0.0, on_the_ways: true, ready: None,
        });
        let mut town = Town::new(key, f.name.clone(), f.at, founded, f.why.clone(), f.what, village, crate::place::has_landing(look.land, f.at));
        town.tracts = f.tracts.clone();
        town.tracts.sort_unstable();
        town.area_m2 = f.tracts.iter().map(|t| look.land.tracts[*t].area_m2).sum();
        town.people = f.people + f.country_people;
        town.country = f.country_people;
        town.inside = (f.people as f64 / (town.people as f64).max(1.0)) as f32;
        for t in &f.tracts { me.sells[*t] = Some(id); }
        me.towns.add(town);
        let tag = me.ask(Asked::Node(id));
        tray.way(Party::Council(id), tag, WayAct::Node { at: f.at, what: NodeWhat::Town(id) });
    }
    me.rank();
    me.walk_about(look.land);

    // The villages first, since each needs a name that no other has.
    let now = look.day.year();
    let known = Known::here(look.facts, opening, if opening.beginning.is_later() { crate::ages::steps(now - VILLAGE_YEARS, now) } else { vec![now] }.into_iter().map(|y| y - sample::behind(y) as i32));
    let old: Vec<Old> = opening.towns.iter().enumerate().map(|(n, f)| Old { look, f, on_farms: crate::farmsteads::on_farms(opening, n) }).collect();
    me.first_farms = opening.towns.iter().map(|f| if new_land { Farmhouses::Cabins } else { crate::farmsteads::kinds_of_old(look, &known, f).map_or(Farmhouses::None, Farmhouses::Old) }).collect();
    let found: Vec<Vec<(Spot, f64)>> = old.par_iter().map(|o| o.villages()).collect();
    let mut names: BTreeSet<String> = opening.towns.iter().map(|t| t.name.clone()).collect();
    let mut villages: Vec<(TownId, VillageId, Spot, f64)> = Vec::new();
    for (i, list) in found.into_iter().enumerate() {
        let town = TownId::new(i);
        for (at, people) in list {
            let Some(tract) = look.land.tract_at(at) else { continue };
            let key = key_of_village(look.land.tracts[tract].key, at);
            let name = name::name(look.land, at, &|n| names.contains(n), look.chance.who(key));
            names.insert(name.clone());
            let began = if new_land { look.day } else { me.towns[town].founded };
            // Of all who belong to it those are in no lane.
            let out = old[i].on_farms;
            let on_farms = (people * out / (1.0 - out)).round() as u32;
            villages.push((town, me.villages.add(Village { key, name, at, tract, began, gone: None, market: None, raised: 0, streets: Vec::new(), people: people.round() as u32, on_farms, roofless: 0, saves: 0.0, keep: 0.0, on_the_ways: false, ready: None }), at, people));
        }
    }
    me.find_places(look, None);
    me.onto_the_ways(tray);
    for (i, f) in opening.towns.iter().enumerate() {
        for s in &f.streets { lay(&mut me, look, tray, s.clone(), TownId::new(i), Belongs::Town); }
    }
    me.lanes_of_old = Some(LanesOfOld { known, new_land });
    me
}

fn lay(me: &mut Towns, look: &Look, tray: &mut Tray, s: FirstStreet, town: TownId, belongs: Belongs) {
    let ground = layout::ground_under(look.land, &s.line, s.half_m as f64, s.deep_m as f64, s.plan.sides());
    let new = NewStreet { town, plan: s.plan, half_m: s.half_m, deep_m: s.deep_m, belongs, saves: s.saves.0, first: s.houses, ground, price_m2: 0.0, wish: None };
    me.lay(tray, Party::Council(town), s.line, new);
}

/// What it takes to draw the lanes of the villages, until that is done.
#[derive(Clone, Debug)]
pub(crate) struct LanesOfOld { known: Known, new_land: bool }

/// The lanes of the villages, and the farmhouses round them, as soon as the board says what is ploughed and what is grazed.
pub(crate) fn lay_lanes(me: &mut Towns, look: &Look, today: &Today, tray: &mut Tray) {
    let Some(old) = me.lanes_of_old.take() else { return };
    as_large_as_its_work(me, look);
    if !me.first_farms.is_empty() { crate::farmsteads::first_farms(me, look, today, tray); }
    let villages: Vec<(TownId, VillageId)> = me.villages.iter().filter(|(_, v)| v.stands() && v.market.is_none() && v.people > 0).filter_map(|(id, v)| Some((me.sells[v.tract]?, id))).collect();
    let lanes: Vec<Vec<FirstStreet>> = villages.par_iter().map(|(_, id)| { let v = &me.villages[*id]; old.lanes(look, v.key, v.at, v.people as f64) }).collect();
    for ((town, id), streets) in villages.into_iter().zip(lanes) {
        for s in streets { lay(me, look, tray, s, town, Belongs::Village(id)); }
    }
}

pub(crate) fn key_of_town(land: &Land, at: Spot) -> Key {
    let ground = land.tract_at(at).map_or(Key(0), |t| land.tracts[t].key);
    key_of("town").and(ground.0).and(at.x as i64 as u64).and(at.y as i64 as u64)
}

/// So long ago the oldest cottages of a village that still stand were built.
const VILLAGE_YEARS: i32 = 260;

struct Old<'a> { look: &'a Look<'a>, f: &'a FirstTown,
    /// The part of its country people who live on their farms and not in a village.
    on_farms: f64 }

impl LanesOfOld {
    /// The lanes of a village, with cottages that have come one by one.
    fn lanes(&self, look: &Look, key: Key, middle: Spot, people: f64) -> Vec<FirstStreet> {
        let luck = look.chance.who(key).why("a village");
        let to = look.day.year();
        let from = if self.new_land { to - 1 } else { to - VILLAGE_YEARS };
        let h = luck.why("which way its lane runs").between(0.0, maths::TAU);
        // Another lane leaves the first in the middle of the larger ones.
        let mut roads = vec![h, h + maths::PI];
        if people > 260.0 && luck.why("a crossing").happens(0.6) { roads.push(h + maths::PI / 2.0 * if luck.why("on which side").happens(0.5) { 1.0 } else { -1.0 }); }
        let a_head = look.given(&ROOMS_A_HEAD);
        let past = Past {
            from,
            to,
            people: &|y| people * (0.7 + 0.3 * (y - from) as f64 / (to - from).max(1) as f64),
            rooms_a_head: &|y| a_head * sample::rooms(y),
            pace: &|_| 1.0,
            at_once: &|_| 1.2,
            behind: &|y| sample::behind(y),
        };
        let ages = Ages { all: look.facts, g: look.givens, land: look.land, day: look.day, known: &self.known, luck, surveyed: false };
        ages.grow(&Heart::new(middle, roads, false, false), &past, &[]).streets
    }
}

impl Old<'_> {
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
        at.into_iter().zip(shares).map(|(s, b)| (s, f.country_people as f64 * (1.0 - self.on_farms) * b / whole)).filter(|v| v.1 >= 1.0).collect()
    }
}

/// Gives the houses of the first day to whoever lives from property in the town, once the
/// board says who that is. Where nobody does they belong to the families themselves, the
/// better off holding more of them.
pub(crate) fn hand_out(me: &mut Towns, look: &Look, today: &Today, tray: &mut Tray) {
    if me.waiting.is_empty() { return; }
    let waiting = std::mem::take(&mut me.waiting);
    let mut dwellers = crate::sale::Dwellers::default();
    let mut taken = crate::ground::Taken::new();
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
            // Some have belonged to whoever lives in them for as long as anybody can say.
            let houses = dwellers.has_his_own(look, today, w.town, f, luck.nth(i as i64)).unwrap_or(Houses { owner: owner(i), ..*f });
            tray.ground(houses.owner, NO_ANSWER, GroundAct::House { street: w.street, houses });
        }
        crate::ground::take(look, tray, &w.ground, owner(0), &mut taken);
    }
}

/// Makes each village so large that in its lanes and on the farms round it as many people have a bed as its fields give work.
///
/// When the villages are chosen nobody knows yet what is ploughed and what is grazed, and each is as large as its soil is good. But thirty households of labourers live next to so much wheat, and
/// two shepherds next to as much grass. By their soil every fifth of those who live out there on planet 5 would have had to live in another village on the first morning (luck 4).
fn as_large_as_its_work(me: &mut Towns, look: &Look) {
    // By village: hands that its fields ask for, and hectares on which its farmhouses stand.
    let mut land: BTreeMap<VillageId, [f64; 2]> = BTreeMap::new();
    for (tract, v) in me.belongs.iter() {
        let (Some(v), Some(line)) = (*v, look.board.tracts.get(tract)) else { continue };
        let x = land.entry(v).or_default();
        *x = [x[0] + line.hands.max(0.0) as f64, x[1] + line.own as f64 * look.land.tracts[tract].farmed_m2() as f64];
    }
    for town in me.towns.ids() {
        let villages: Vec<VillageId> = me.villages_of(town).collect();
        let sum = |of: &dyn Fn(&VillageId) -> f64| villages.iter().map(of).sum::<f64>();
        let has = |v: &VillageId| land.get(v).copied().unwrap_or_default();
        let (lanes, farms) = (sum(&|v| me.villages[*v].people as f64), sum(&|v| me.villages[*v].on_farms as f64));
        let (hands, own) = (sum(&|v| has(v)[0]), sum(&|v| has(v)[1]));
        if hands <= 0.0 || lanes <= 0.0 { continue; }
        let wants = |v: &VillageId| ((lanes + farms) * has(v)[0] / hands - farms * has(v)[1] / own.max(1e-9)).max(0.0);
        let by = lanes / sum(&wants).max(1e-9);
        let new: Vec<(VillageId, f64)> = villages.iter().map(|v| (*v, wants(v) * by)).collect();
        for (v, n) in new { me.villages[v].people = n.round() as u32; }
    }
}

/// The rooms of an old country, on the evening on which it is laid out: those by the market place first, so that whoever works in the town finds a roof there. The lanes of its
/// villages come after them, one row from here and one from there, for landlord and tenant are brought together in the order in which they are named (`world`): so every
/// village is as full as the others, and smiths and labourers live in all of them. When the lanes too were named from the market place outward, 73,700 rooms
/// between twenty and thirty-five kilometres from the towns of the cool country had 13,000 people in them on the first morning, where there are 69,000 now, and 15,800 rooms close to the towns had
/// 27,000.
pub(crate) fn lets(me: &Towns, look: &Look, tray: &mut Tray) {
    let ware = |lane: bool| look.facts.ware(facts::Ware::Room(if lane { facts::RoomKind::Lane } else { facts::RoomKind::Home }));
    for (id, t) in me.towns.iter().filter(|(_, t)| t.stands()) {
        let mut rows: Vec<(bool, u64, StreetId, usize)> = Vec::new();
        for s in &t.streets {
            let Some((a, land)) = me.streets.get(*s).and_then(|a| a.as_ref()).zip(look.land.streets.get(*s)).filter(|x| x.1.gone.is_none()) else { continue };
            let Some((middle, _)) = land.line.at(land.line.length_m() / 2.0) else { continue };
            let (lane, luck) = (a.village.is_some(), look.chance.who(land.key).why("who is named first"));
            rows.extend((0..land.houses.len()).map(|n| (lane, if lane { luck.nth(n as i64).draw() } else { middle.far(t.at) as u64 }, *s, n)));
        }
        rows.sort_unstable();
        // Rooms are let whole. What is over of one row goes to the next of the street, or a street of many rows would let more of them than it has.
        let mut so_far: BTreeMap<StreetId, [f64; 2]> = BTreeMap::new();
        for (lane, _, street, n) in rows {
            let h = &look.land.streets[street].houses[n];
            let Some(purse) = crate::today::purse_in(look, h.owner, id) else { continue };
            let [there, named] = so_far.entry(street).or_default();
            *there += crate::homes::rooms_in(look.facts, h.build, h.storeys) * h.for_others() as f64;
            let rooms = (*there + 1.0e-6).floor() - *named;
            if rooms < 1.0 { continue; }
            *named += rooms;
            tray.ask(id, ware(lane), market::Ask { who: h.owner, purse, store: None, amount: Amount::from_f64(rooms), least: Price(1), each: None, what: Some(books::Leased::Rooms { street, rooms: rooms as u32 }) });
        }
    }
}

/// Who lives where, counted for the first time: how many rooms stand empty, and who has gone to live out
/// in the villages.
pub(crate) fn count_rooms(me: &mut Towns, look: &Look, tray: &mut Tray) {
    crate::rooms::enter(me, look);
    let today = Today::of(me, look);
    let ids: Vec<TownId> = me.towns.iter().filter(|(id, t)| t.stands() && crate::today::posted(look, *id)).map(|t| t.0).collect();
    for id in ids {
        let letting = crate::rooms::market(me, look, &today, id, crate::rooms::Meets { homes: true, shops: false, lanes: true });
        // Nobody asks for a tenant tonight: only what is written in the land goes on the tray.
        let mut asked = Tray::new();
        me.enter_letting(look, id, letting, &mut asked);
        asked.asks.clear();
        tray.join(asked);
    }
    let today = Today::of(me, look);
    me.count(look, &today);
    // The largest by this count and not by the plan: whoever stands before another only since tonight has
    // overtaken nobody.
    me.rank();
    me.live = today.live;
}
