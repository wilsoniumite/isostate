//! Who drives: one place where it is settled whose train, barge, ship or lorry takes what a town sends on a kind of way.
//!
//! A carrier goes with what stands in his own yard. What a family can go with alone he can have from a neighbour, and a pair of feet he has himself, so no town is
//! without a cart ([`cost::lent`]). For everything else somebody has to have an engine: his load goes with the nearest yard on the same rails, or on the same
//! water, that has one with room. That yard burns the coal, wears out the engine and has the freight for that part of the way ([`Aside`]). Where none has, nothing
//! goes there. The load goes round by the roads ([`crate::common::Common::round`]), and if it would have gone by rail for less, whoever could have sent it
//! remembers what he lost by having no engine, and buys one for so much ([`crate::carrier::Work::lost`]).

use crate::carrier::Carrier;
use crate::common::Common;
use crate::fares::{Fare, NOBODY};
use crate::given::*;
use crate::legs::Inn;
use base::*;
use board::Look;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// What a town can count on for one kind of way: by whose vehicles loads go there, and by whose people, and what those ask. None where nobody drives.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Driver {
    pub loads: Option<TownId>,
    /// Who takes what finds no room with these.
    pub then: Option<TownId>,
    pub people: Option<TownId>,
    /// Who hears of a load that found no room, and buys an engine for it. Mostly whoever drives; and where nobody does yet whoever has one for sale in his own town.
    pub buys: TownId,
    /// Kilometres of people that they could still take in a day, beside their own.
    pub seats_km: f32,
    pub fare: Fare,
}

/// A part of a load, or of a journey, that goes with the vehicles of another yard than that which was paid for the whole way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Aside {
    pub by: TownId,
    pub kind: WayKindId,
    /// Kilometres, climbing put in as length, for loads or for people; how many tonnes are put on or taken off, and hands' hours of it all.
    pub km: f64,
    pub loads: f64,
    pub hours: f64,
    pub place: u8,
    pub people: bool,
}

impl Common {
    /// What the carriers of a town go by on each kind of way: what they ask themselves, or those whose trains they use.
    pub fn fares_of(&self, town: TownId) -> Vec<Fare> { self.drives.get(town).map_or(Vec::new(), |d| d.iter().map(|d| d.fare).collect()) }
    /// Who buys an engine when a load from a town finds no room on a kind of way.
    pub fn who_buys(&self, town: TownId, kind: WayKindId) -> TownId { self.drives.get(town).and_then(|d| d.get(kind.index())).map_or(town, |d| d.buys) }
    /// By whose vehicles the loads of a town go on a kind of way, its own first.
    pub fn driver(&self, town: TownId, kind: WayKindId) -> Option<TownId> { self.drives.get(town)?.get(kind.index())?.loads }

    /// Every morning, when each yard has been looked over: whose vehicles go for each town, and what is said at its inn for them. Names the towns for which that is another than yesterday, or
    /// asks something else. Where nobody drove yesterday and somebody does today, or the other way round, the ways are looked for anew.
    pub fn who_drives(&mut self, look: &Look, carriers: &[Carrier]) -> Vec<TownId> {
        let kinds = look.facts.way_kinds.len();
        self.drives.grow_to(look.board.towns.len(), Vec::new());
        let yards: Vec<&Carrier> = carriers.iter().filter(|c| c.stands() && !c.fares.is_empty()).collect();
        // Where each town comes on to each kind of way: by that one knows whether two of them are on the same rails.
        let nets = &Nets::of(look, self, &yards);
        let common = &*self;
        let new: Vec<(TownId, Vec<Driver>)> = yards.par_iter().map(|c| {
            let drives = (0..kinds).map(|k| {
                let mut d = Driver { loads: c.drives(k).then_some(c.town), then: None, buys: c.town, people: c.seats_on(k).then_some(c.town), seats_km: 0.0, fare: c.fares[k] };
                if cost::by_anybody(look, c.town, WayKindId::new(k)) { d.loads = Some(c.town); return d; }
                let goes = common.stops.get(c.town).and_then(|s| s.get(k)).is_some_and(|s| s.is_some());
                if goes {
                    // The nearest of those with room for a sack; and where all of them are full, whoever has an engine at all.
                    let others = || yards.iter().filter(|o| o.town != c.town && o.drives(k) && nets.joined(c.town, o.town, k));
                    let with_room = nearest(look, c.town, others().filter(|o| o.has_room(look, k)));
                    let has_own = d.loads.is_some();
                    match with_room.or_else(|| if has_own { None } else { nearest(look, c.town, others()) }) {
                        // Its own engine goes on, and what that has no room for goes with the other.
                        Some(o) if has_own && c.has_room(look, k) => d.then = Some(o.town),
                        Some(o) => {
                            let mine = d.fare;
                            (d.loads, d.buys, d.fare) = (Some(o.town), o.town, o.fares[k]);
                            // Who rides goes on as he did.
                            d.fare.of_people(&mine);
                        }
                        None if has_own => {}
                        None => {
                            let sells = |o: &&&Carrier| {
                                let v = look.facts.way_kinds.rows()[k].carriers.get(o.fares[k].buys[0] as usize).and_then(|c| c.vehicle);
                                nets.joined(c.town, o.town, k) && v.is_some_and(|v| crate::common::line(look, o.town, look.facts.ware(facts::Ware::Good(v))).offered.is_some())
                            };
                            if let Some(o) = nearest(look, c.town, yards.iter().filter(sells)) { d.buys = o.town; }
                        }
                    }
                }
                // And so with whoever wants to travel. He has to buy a seat in the train that there is.
                if c.week[k].sound < 1.0 && c.fares[k].buys[1] != NOBODY {
                    // Whoever has empty ones, and where all are taken the nearest all the same: he has to wait for the next.
                    let others = |idle: bool| yards.iter().filter(move |o| o.town != c.town && o.seats_on(k) && (o.week[k].idle > 0.0 || !idle) && nets.joined(c.town, o.town, k));
                    if let Some(o) = nearest(look, c.town, others(true)).or_else(|| if d.people.is_none() { nearest(look, c.town, others(false)) } else { None }) {
                        (d.people, d.seats_km) = (Some(o.town), o.week[k].idle);
                        if !c.seats_on(k) { let theirs = o.fares[k]; d.fare.of_people(&theirs); }
                    }
                }
                d
            }).collect();
            (c.town, drives)
        }).collect();
        // What a yard has room for it promises to its own town, and once more to all the others together who use its engines, or four towns would each fill the same train.
        // (Shared out among its own and the others alike every town was promised a fifth of what its own trains could take, mostly for the sake of some who never came.)
        let mut users: Cross<TownId, WayKindId, [u16; 2]> = Cross::new(look.board.towns.len(), kinds);
        for (town, drives) in &new {
            for (k, d) in drives.iter().enumerate() {
                for by in [d.loads, d.then].into_iter().flatten().filter(|by| by != town) { users[(by, WayKindId::new(k))][0] += 1; }
                if let Some(by) = d.people.filter(|by| by != town) { users[(by, WayKindId::new(k))][1] += 1; }
            }
        }
        let yard = |town: TownId| yards.iter().find(|c| c.town == town);
        let (mut all_inns, mut all) = (Vec::new(), Vec::new());
        for (town, mut drives) in new {
            let inns: Vec<Inn> = drives.iter().enumerate().map(|(k, d)| {
                // It has to come here first.
                let comes = |o: &Carrier| (far(look, town, o.town) / 1000.0 / (o.fares[k].km_day as f64).max(1.0)) as f32;
                let of = |by: TownId| yard(by).map(|o| { let w = &o.work[k]; let n = if by == town { 1.0 } else { users[(by, WayKindId::new(k))][0].max(1) as f32 }; Inn { dear: w.dear, wait_days: w.inn.wait_days.map(|d| d + comes(o)), room_h: w.inn.room_h.map(|h| h / n), ..w.inn } });
                match (d.loads.and_then(of), d.then.and_then(of)) {
                    (Some(first), Some(then)) => Inn { room_h: std::array::from_fn(|n| first.room_h[n] + then.room_h[n]), few: first.few && then.few, ..first },
                    (Some(first), None) => first,
                    (None, _) => Inn { dear: 1.0, few: true, ..Inn::default() },
                }
            }).collect();
            for (k, d) in drives.iter_mut().enumerate() { if let Some(by) = d.people.filter(|by| *by != town) { d.seats_km /= users[(by, WayKindId::new(k))][1].max(1) as f32; } }
            all_inns.push(inns);
            all.push((town, drives));
        }
        let mut others = Vec::new();
        for ((town, drives), inns) in all.into_iter().zip(all_inns) {
            let was = &self.drives[town];
            if was.len() != drives.len() || was.iter().zip(&drives).any(|(a, b)| (a.loads, a.fare) != (b.loads, b.fare)) { others.push(town); }
            let goes = |d: &Driver| (d.loads.is_some(), d.people.is_some());
            if was.len() != drives.len() || was.iter().zip(&drives).any(|(a, b)| goes(a) != goes(b)) { self.stale.insert(town); }
            self.drives[town] = drives;
            if let Some(row) = self.inns.get_mut(town) { *row = inns; }
        }
        others
    }
}

fn far(look: &Look, a: TownId, b: TownId) -> f64 { look.board.towns[a].middle.far(look.board.towns[b].middle) }
fn nearest<'a, 'b: 'a>(look: &Look, town: TownId, of: impl Iterator<Item = &'a &'b Carrier>) -> Option<&'a Carrier> {
    of.map(|o| (far(look, town, o.town), *o)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.town.cmp(&b.1.town))).map(|o| o.1)
}

/// Which towns can send a vehicle to one another over the ways on which it goes.
struct Nets {
    /// For each kind of way that somebody without an engine uses: the piece of net on which each town comes on to it.
    of: Vec<Option<Vec<Option<u32>>>>,
}

impl Nets {
    fn of(look: &Look, common: &Common, yards: &[&Carrier]) -> Nets {
        let kinds = look.facts.way_kinds.rows();
        let towns = look.board.towns.len();
        // Only where the loads of somebody go.
        let mut used = vec![false; kinds.len()];
        for s in yards.iter().filter_map(|c| common.stops.get(c.town)) { for (used, s) in used.iter_mut().zip(s) { *used |= s.is_some(); } }
        let of = (0..kinds.len()).map(|k| {
            if yards.len() < 2 || !used[k] || kinds[k].carriers.iter().any(|c| c.vehicle.is_none() && c.carries_t > 0.0) { return None; }
            // A steamer goes from the river into the lake, and an engine wherever its own rails go.
            let vehicles: Vec<GoodId> = kinds[k].carriers.iter().filter_map(|c| c.vehicle).collect();
            let goes: Vec<bool> = kinds.iter().map(|o| o.carriers.iter().any(|c| c.vehicle.is_some_and(|v| vehicles.contains(&v)))).collect();
            let mut up: Vec<u32> = (0..look.ways.nodes.len() as u32).collect();
            for (_, l) in look.ways.links.iter().filter(|(_, l)| l.closed.is_none() && goes[l.kind.index()]) {
                let (a, b) = (top(&mut up, l.ends[0].0), top(&mut up, l.ends[1].0));
                if a != b { up[a.max(b) as usize] = a.min(b); }
            }
            let mut piece = vec![None; towns];
            for c in yards {
                // Where its loads come on to these ways. A bargeman's own river may lead into the lake.
                let first = common.stops.get(c.town).and_then(|s| s.iter().zip(&goes).filter(|s| *s.1).find_map(|s| *s.0));
                let node = first.unwrap_or(look.board.towns[c.town].node);
                piece[c.town.index()] = Some(top(&mut up, node.0));
            }
            Some(piece)
        }).collect();
        Nets { of }
    }
    fn joined(&self, a: TownId, b: TownId, kind: usize) -> bool { self.of[kind].as_ref().is_some_and(|p| p[a.index()].is_some() && p[a.index()] == p[b.index()]) }
}

/// The name of the piece to which a node belongs: the lowest number in it.
fn top(up: &mut [u32], mut at: u32) -> u32 {
    while up[at as usize] != at { let next = up[up[at as usize] as usize]; up[at as usize] = next; at = next; }
    at
}

impl Carrier {
    /// Does anything stand in this yard that goes there with loads, and with it enough beasts to move it?
    pub fn drives(&self, kind: usize) -> bool { self.ranks.get(kind).is_some_and(|r| !r[0].is_empty()) && self.work[kind].sound > 0.0 }
    pub fn seats_on(&self, kind: usize) -> bool { self.ranks.get(kind).is_some_and(|r| !r[1].is_empty()) && self.week[kind].sound > 0.0 }
    /// Would it take another sack today?
    fn has_room(&self, look: &Look, kind: usize) -> bool {
        let f = &self.fares[kind];
        self.has_room_for(kind, look.given(&HANDFUL_T) * (look.given(&HAUL_KM) * f.hours_km as f64 + 2.0 * f.hours_load as f64))
    }
    /// And so many hours of hands more of them, beside what has been handed in today?
    pub fn has_room_for(&self, kind: usize, hours: f64) -> bool { self.work[kind].inn.room_h[0] as f64 > hours }
}
