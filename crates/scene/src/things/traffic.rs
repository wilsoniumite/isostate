//! Whatever goes along the ways: carts, coaches, cars and lorries, trains, barges, ships and
//! people on foot, in proportion to what really passes there and loaded with it.
//!
//! One that is drawn stands for a stated number of real ones ([`super::given`]). Along a busy
//! way they follow each other at even distances: it is cut into stretches of equal length
//! with the same few vehicles on each, and as one leaves a stretch the same one enters the
//! next, so the stream never breaks. Along a quiet one each has a part of the line for
//! itself, to whose end it goes and comes back; so two trains never meet on one track.

use super::course::Course;
use super::given::*;
use super::index::Here;
use super::put::*;
use super::{around, inks, people, seen, ways as laid};
use crate::{GroundInk, Mover};
use crate::inner::Bench;
use base::*;
use board::Thing;
use facts::{Carrier, Medium, WayKind};
use kit::{Detail, Load, PersonState, Piece, PieceWhat, Vehicle, VehicleWhat, WayPart};
use std::sync::Arc;

/// One sort of traveller on a way: how many pass in a day each way, how many of them one
/// drawn one stands for on a kilometre, and what it is.
struct Stream { what: What, a_day: [f64; 2], stands_for: f64, pace: f64, load: [Option<Vec<(Load, f32)>>; 2] }

#[derive(Clone, Copy, Debug, PartialEq)]
enum What { Alone(VehicleWhat, i32), Train { people: bool, since: i32, engine: VehicleWhat }, Walker }

pub(super) fn put(b: &mut Bench, here: &Here) {
    let sight = here.sight;
    let side_km = (b.bounds.hi.x as f64 - b.bounds.lo.x as f64) / geo::CM_IN_KM;
    // Seen from so far that a train is a dot there is no use in making it go.
    if side_km > 34.0 { return; }
    for id in sight.ways.links_in(&b.bounds, sight.day) {
        let l = &sight.ways.links[id];
        let Some(kind) = sight.facts.way_kinds.get(l.kind) else { continue };
        if matches!(kind.medium, Medium::Pipe | Medium::Wire | Medium::Air) { continue; }
        // From higher up only what is large is seen: trains and ships.
        if b.detail == Detail::Far && side_km > 5.0 && !matches!(kind.medium, Medium::Rail | Medium::Sea) { continue; }
        let Some(course) = (if b.detail == Detail::Far { Course::from_afar(here, id) } else { Course::of(here, id) }) else { continue };
        let all = streams(here, id, kind);
        // Where there is one track it is dealt out once among all trains, whatever they carry.
        let one_track = kind.medium == Medium::Rail && l.lanes < 2;
        let mut turns: Vec<(f64, usize)> = Vec::new();
        if one_track {
            for (n, s) in all.iter().enumerate() {
                let own = luck(l.key.and(n as u64), "its place among all trains");
                turns.extend((0..few(&course, l.key.and(n as u64), s)).map(|i| (own.nth(i as i64).unit(), n)));
            }
            turns.sort_by(|a, b| a.0.total_cmp(&b.0));
            turns.truncate(most(&course));
        }
        for (n, s) in all.into_iter().enumerate() {
            if s.what == What::Walker && b.detail != Detail::Near { continue; }
            let places: Vec<usize> = turns.iter().enumerate().filter(|t| t.1.1 == n).map(|t| t.0).collect();
            send(b, here, id, &course, kind, &s, n, one_track.then_some((&places, turns.len())));
        }
    }
}

// ---------------------------------------------------------------- who goes there

/// Has somebody in the region learnt what this carrier needs?
fn known(here: &Here, c: &Carrier) -> bool {
    let known = &here.sight.board.known;
    c.knows.iter().all(|i| i.index() < known.columns() && (0..known.rows()).any(|t| known[(TownId::new(t), *i)].skill > 0.0))
}
/// The year from which there could be such a vehicle here.
fn since(here: &Here, c: &Carrier) -> i32 { c.knows.iter().filter_map(|i| here.sight.facts.ideas.get(*i)).map(|i| i.year).max().unwrap_or(1700) }

fn streams(here: &Here, id: LinkId, kind: &WayKind) -> Vec<Stream> {
    let sight = here.sight;
    let all = &sight.facts;
    let l = &sight.ways.links[id];
    let narrow = kind.wide_m < 5.0;
    let mut out = Vec::new();

    // Loads, by the carrier who takes them now.
    let rate = sight.board.rates.by_kind.get(l.kind).map_or(0, |r| r.carrier as usize);
    let hauler = kind.carriers.get(rate).filter(|c| c.carries_t > 0.0).or_else(|| kind.carriers.iter().filter(|c| c.carries_t > 0.3 && known(here, c)).last());
    let tonnes = l.tonnes.map(|t| seen::steps(t as f64));
    if let Some(c) = hauler.filter(|_| tonnes[0] + tonnes[1] > 0.0) {
        let boxes = c.name.contains("container");
        let load = [0, 1].map(|way| {
            let by = here.ix.carried(sight, id)?;
            let list: Vec<(Load, f32)> = by[way].iter().enumerate().filter(|x| *x.1 > 0.0).map(|(i, t)| (if boxes && matches!(inks::LOADS[i], Load::Crates | Load::Sacks) { Load::Containers } else { inks::LOADS[i] }, *t)).collect();
            (!list.is_empty()).then_some(list)
        });
        let a_day = tonnes.map(|t| t / c.carries_t);
        let since = since(here, c);
        if let Some(v) = inks::vehicle(all, kind.medium, narrow, c) {
            let (what, stands_for) = match kind.medium {
                Medium::Rail => (What::Train { people: false, since, engine: v }, TRAINS.value),
                Medium::Sea => (What::Alone(v, since), SHIPS.value),
                Medium::Canal | Medium::River => (What::Alone(v, since), BARGES.value),
                _ => (What::Alone(v, since), if v == VehicleWhat::Lorry { LORRIES.value } else { CARTS.value }),
            };
            out.push(Stream { what, a_day, stands_for, pace: pace(v), load });
        }
    }

    // People, by whatever carries them. How they part among car, coach and their own feet
    // is on no page of the board; it is told from how many of them have cars.
    let people = l.people.map(|p| seen::steps(p as f64));
    if people[0] + people[1] <= 0.0 { return out; }
    let riders: Vec<&Carrier> = kind.carriers.iter().filter(|c| c.seats >= 1.0 && c.vehicle.is_some() && known(here, c)).collect();
    let nothing = || [None, None];
    let drawn_by = |c: &Carrier| inks::vehicle(all, kind.medium, narrow, c);
    match kind.medium {
        // The newest train there is behind the engines that the loads have by now: an engine that somebody has heard of is not yet bought.
        Medium::Rail => if let Some(c) = riders.iter().rfind(|c| hauler.is_some_and(|h| drawn_by(h) == drawn_by(c))).or(riders.last()) {
            let (what, a) = if narrow { (What::Alone(VehicleWhat::Tram, since(here, c)), 0.5) } else { (What::Train { people: true, since: since(here, c), engine: drawn_by(c).unwrap_or(VehicleWhat::Engine) }, 1.0) };
            // A train is seldom more than half full.
            out.push(Stream { what, a_day: people.map(|p| p / (c.seats * a)), stands_for: TRAINS.value, pace: if narrow { 8.0 } else { pace(VehicleWhat::Carriage) }, load: nothing() });
        },
        Medium::Road => {
            let cars = cars_near(here, id);
            let motors = kind.wide_m > 20.0;
            let drives = if riders.iter().any(|c| c.seats < 4.0 && c.burns.len() < 4 && drawn_by(c) == Some(VehicleWhat::Car)) { if motors { 0.95 } else { (cars * 2.4).min(0.92) } } else { 0.0 };
            let by = |share: f64, seats: f64| people.map(|p| p * share / seats);
            if drives > 0.02 { out.push(Stream { what: What::Alone(VehicleWhat::Car, 1890), a_day: by(drives, 1.6), stands_for: CARS.value, pace: pace(VehicleWhat::Car) * if motors { 1.7 } else { 1.0 }, load: nothing() }); }
            let far = l.length_m > WALKS_KM.value * 1000.0;
            let rides = (1.0 - drives) * if far { 0.9 } else { 0.35 };
            let coach = riders.iter().filter(|c| c.seats >= 4.0).last();
            if let Some(c) = coach {
                let v = drawn_by(c).unwrap_or(VehicleWhat::Coach);
                out.push(Stream { what: What::Alone(v, since(here, c)), a_day: by(rides, c.seats), stands_for: if v == VehicleWhat::Bus { LORRIES.value } else { CARTS.value }, pace: pace(v), load: nothing() });
            }
            let walks = (1.0 - drives) * if coach.is_none() { 1.0 } else if far { 0.1 } else { 0.65 };
            out.push(Stream { what: What::Walker, a_day: by(walks, 1.0), stands_for: WALKERS.value, pace: 2.2, load: nothing() });
        }
        _ => {}
    }
    out
}

/// Cars to a head in the towns at either end.
fn cars_near(here: &Here, id: LinkId) -> f64 {
    let (sight, l) = (here.sight, &here.sight.ways.links[id]);
    let at_end = l.ends.iter().filter_map(|n| if let ::ways::NodeWhat::Town(t) = sight.ways.nodes[*n].what { here.face(t) } else { None }).map(|f| f.cars as f64).reduce(f64::max);
    // Between two forks: whatever town the land beside it sells in.
    at_end.or_else(|| {
        let middle = l.line.at(l.length_m / 2.0)?.0;
        let market = sight.land.tract_at(middle).and_then(|t| sight.board.tracts.get(t)).and_then(|t| t.market)?;
        here.face(market).map(|f| f.cars as f64)
    }).unwrap_or(0.0)
}

/// Metres a second as drawn: slow enough for the eye to follow, whatever the calendar does,
/// and in the order in which they really overtake each other.
fn pace(v: VehicleWhat) -> f64 {
    match v {
        VehicleWhat::PackHorse | VehicleWhat::Cart | VehicleWhat::Wagon => 3.2,
        VehicleWhat::Coach | VehicleWhat::Cab | VehicleWhat::Bicycle => 6.0,
        VehicleWhat::Bus | VehicleWhat::Lorry | VehicleWhat::Van => 13.0,
        VehicleWhat::Car => 16.0,
        VehicleWhat::Tram => 8.0,
        VehicleWhat::Engine | VehicleWhat::SteamEngine | VehicleWhat::DieselEngine | VehicleWhat::ElectricEngine | VehicleWhat::BatteryEngine | VehicleWhat::Truck | VehicleWhat::BrakeVan => 14.0,
        VehicleWhat::PitEngine | VehicleWhat::PitTub | VehicleWhat::Hauler => 7.0,
        VehicleWhat::Carriage => 21.0,
        VehicleWhat::Barge | VehicleWhat::NarrowBoat | VehicleWhat::Rowboat | VehicleWhat::Smack => 3.0,
        VehicleWhat::Sailer | VehicleWhat::Trawler | VehicleWhat::Tug => 5.0,
        VehicleWhat::Steamer | VehicleWhat::Ferry => 7.0,
        VehicleWhat::MotorShip | VehicleWhat::Tanker | VehicleWhat::ContainerShip => 9.0,
        VehicleWhat::Plough | VehicleWhat::Reaper | VehicleWhat::Tractor | VehicleWhat::Combine | VehicleWhat::PortableEngine | VehicleWhat::OxPlough | VehicleWhat::Drill | VehicleWhat::HarvestWagon | VehicleWhat::Thresher | VehicleWhat::Sprayer => 4.0,
        // They are seen on the ground only.
        VehicleWhat::Aeroplane => 5.0,
    }
}

/// How much dust a vehicle raises when the road is dry: by what the road is made of, and by how fast it goes.
fn raises(here: &Here, kind: &WayKind, what: What) -> f32 {
    if kind.medium != Medium::Road { return 0.0; }
    let loose = match inks::surface(&here.sight.facts, kind) { GroundInk::Dirt => 1.0, GroundInk::Gravel => 0.6, _ => return 0.0 };
    let What::Alone(v, _) = what else { return 0.0 };
    loose * match v { VehicleWhat::PackHorse | VehicleWhat::Bicycle => 0.15, VehicleWhat::Cart | VehicleWhat::Wagon => 0.35, VehicleWhat::Coach | VehicleWhat::Cab => 0.7, _ => 1.0 }
}

// ---------------------------------------------------------------- setting them going

/// Longer stretches than this would belong to a patch too far away to be looked after.
const LONGEST_M: f64 = 6000.0;
const SHORTEST_M: f64 = 700.0;

/// Metres of way to one that is drawn, there and back together.
fn metres_to_one(s: &Stream) -> f64 { 1000.0 * s.stands_for / (s.a_day[0] + s.a_day[1]).max(1e-9) }

/// How far below its banks a river stands.
pub(super) const BELOW_BANKS_M: f32 = 0.45;
/// How deep a cart goes into a ford.
const WADES_M: f32 = 0.6;

/// How many of a stream are drawn on a way on which each has its own part of the line.
fn few(course: &Course, key: Key, s: &Stream) -> usize {
    let many = course.long / metres_to_one(s);
    (many.floor() as usize + luck(key, "is one drawn at all").happens(many.fract()) as usize).min(most(course))
}
/// And how many parts there can be.
fn most(course: &Course) -> usize { (course.long / SHORTEST_M).ceil().max(1.0) as usize }

/// `dealt`: which parts of the line are theirs, and into how many it was cut for all who go there.
#[allow(clippy::too_many_arguments)]
fn send(b: &mut Bench, here: &Here, id: LinkId, course: &Course, kind: &WayKind, s: &Stream, n: usize, dealt: Option<(&[usize], usize)>) {
    let link = &here.sight.ways.links[id];
    let key = link.key.and(n as u64);
    let half = around::half_way(here.sight, id).max(3.0);
    // From afar fewer go there, and larger.
    let larger = super::afar::larger(b.size);
    let seen_from_afar = |own: Chance| larger <= 1.0 || own.why("seen from afar").happens(1.0 / larger);
    let tracks = link.lanes.max(1) as usize;
    let one_track = course.medium == Medium::Rail && tracks < 2;
    // Nobody raises any who has to go through water.
    let raised = if b.detail == Detail::Far { 0.0 } else { raises(here, kind, s.what) };
    let dust = |from: f64, to: f64| if course.spans.iter().any(|s| s.what == ::ways::PieceWhat::Ford && s.to > from.min(to) && s.from < from.max(to)) { 0.0 } else { raised };
    // Nor does anybody go where the road is gone under a junction.
    let shut: Vec<(f64, f64)> = shut_to(b, here, course, s).into_iter().chain(here.ix.junctions(here).gone(id).iter().map(|g| (g[0], g[1]))).collect();
    // Metres of way to one drawn vehicle, each way.
    let apart = s.a_day.map(|n| if n > 0.0 { 1000.0 * s.stands_for / n } else { f64::INFINITY });

    if dealt.is_some() || metres_to_one(s) > LONGEST_M / 2.0 {
        // So few that each has its own part of the line.
        let all: Vec<usize> = (0..few(course, key, s)).collect();
        let (places, parts) = dealt.unwrap_or((&all, all.len()));
        for (i, place) in places.iter().enumerate() {
            let own = luck(key, "one of them").nth(i as i64);
            if !seen_from_afar(own) { continue; }
            let whole = course.long / parts as f64;
            let reach = whole.min(LONGEST_M);
            let from = whole * *place as f64 + (whole - reach) * own.why("which part").unit();
            if !b.mine(course.at(from).0) { continue; }
            let forth = s.a_day[1] <= 0.0 || own.why("more go one way").happens(s.a_day[0] / (s.a_day[0] + s.a_day[1]));
            let off = lane(course, kind, half, tracks, one_track, true, s.what);
            let Some((from, to)) = without(&shut, from, from + reach) else { continue };
            let line = path(b, here, id, course, from, to, off);
            let mut pieces = pieces(b, here, s, if forth { 0 } else { 1 }, own);
            white_water(b, course.medium, half, &mut pieces);
            sets_out(b, course, (from + to) / 2.0, Mover { pieces, line, metres_a_second: s.pace as f32, begins: own.why("where it is").unit() as f32, back: true, fades: [false; 2], larger: larger as f32, home: Vec::new(), dust: dust(from, to), of: Thing::Link(id) });
        }
        return;
    }
    for way in 0..2 {
        let forth = way == 0;
        if !apart[way].is_finite() { continue; }
        // Never so close that they touch.
        let gap = apart[way].max(match s.what { What::Walker => 14.0, What::Train { .. } => 420.0, What::Alone(..) => 46.0 });
        if gap > course.long * 4.0 { continue; }
        let stretch = (gap * (SHORTEST_M / gap).ceil().max(1.0)).min(LONGEST_M);
        let parts = (course.long / stretch).round().max(1.0) as usize;
        let long = course.long / parts as f64;
        let on_each = (long / gap).round() as usize;
        // On a way shorter than the gap there is now and then one.
        let on_each = if on_each == 0 { luck(key, "now and then one").nth(way as i64).happens(long / gap) as usize } else { on_each };
        if on_each == 0 { continue; }
        let phase = luck(key, "where the first one is").nth(way as i64).unit();
        let off = lane(course, kind, half, tracks, one_track, forth, s.what);
        for p in 0..parts {
            // Stretches are counted in the direction in which they are driven.
            let (from, to) = if forth { (long * p as f64, long * (p + 1) as f64) } else { (long * (p + 1) as f64, long * p as f64) };
            if !b.mine(course.at(from).0) { continue; }
            // At a ferry they turn round: the boat goes to and fro by itself. And so do boats before a bridge under which they cannot go.
            let Some((a, z)) = without(&shut, from, to) else { continue };
            let turns = (a, z) != (from, to);
            // Where the way itself ends nobody takes over.
            let fades = if turns { [false; 2] } else { [if forth { p == 0 } else { p + 1 == parts }, if forth { p + 1 == parts } else { p == 0 }] };
            let line = path(b, here, id, course, a, z, off);
            for i in 0..on_each {
                // The same one on every stretch, so that nobody is another when the next begins.
                let own = luck(key, "one of a stream").nth((way * 1000 + i) as i64);
                if !seen_from_afar(own.nth(p as i64)) { continue; }
                let mut pieces = pieces(b, here, s, way, own);
                white_water(b, course.medium, half, &mut pieces);
                sets_out(b, course, (a + z) / 2.0, Mover { pieces, line: line.clone(), metres_a_second: s.pace as f32, begins: ((i as f64 + phase) / on_each as f64).fract() as f32, back: turns, fades, larger: larger as f32, home: Vec::new(), dust: dust(a, z), of: Thing::Link(id) });
            }
        }
    }
}

/// Whoever goes on water that freezes is not seen there on the ice.
fn sets_out(b: &mut Bench, course: &Course, m: f64, who: Mover) { if course.medium == Medium::River { sails(b, who, course.at(m).0) } else { b.movers.push(who) } }

/// Where such a traveller cannot go by himself: over water where there is a ferry, and for a boat under a bridge that is lower than she is.
fn shut_to(b: &Bench, here: &Here, course: &Course, s: &Stream) -> Vec<(f64, f64)> {
    let What::Alone(what, _) = s.what else { return course.ferries().collect() };
    if course.low.is_empty() { return course.ferries().collect(); }
    let ship = Piece { what: PieceWhat::Vehicle(Vehicle { what, decade: decade(here.year), load: Load::Empty }), turn: 0 };
    let (tall, half) = (here.ix.tall(b.kit, &ship) * crate::LARGER / crate::HILLS, takes(b, &ship.what)[1] / 2.0);
    course.low.iter().filter(|l| l.clear < tall).map(|l| (l.from - half, l.to + half)).collect()
}

/// The longest part of a stretch that is not shut, in the direction
/// in which it was asked for. None if hardly any is left.
fn without(shut: &[(f64, f64)], from: f64, to: f64) -> Option<(f64, f64)> {
    let (lo, hi) = (from.min(to), from.max(to));
    let mut wet: Vec<(f64, f64)> = shut.iter().copied().filter(|s| s.1 > lo && s.0 < hi).collect();
    if wet.is_empty() { return Some((from, to)); }
    wet.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best = (lo, lo);
    let mut dry = lo;
    for (a, b) in wet.into_iter().chain([(hi, hi)]) {
        if a - dry > best.1 - best.0 { best = (dry, a); }
        dry = dry.max(b);
    }
    (best.1 - best.0 > 25.0).then(|| if from <= to { best } else { (best.1, best.0) })
}

/// Metres to the left of the middle of the way, going forth. One drives on the left.
fn lane(course: &Course, kind: &WayKind, half: f64, tracks: usize, one_track: bool, forth: bool, what: What) -> f64 {
    let side = if forth { 1.0 } else { -1.0 };
    if what == What::Walker { return side * (half - 1.0).max(0.5); }
    match course.medium {
        Medium::Rail => if one_track { 0.0 } else { side * laid::track(half, tracks, tracks - 1).abs() },
        Medium::Sea => side * 60.0,
        Medium::Canal | Medium::River => side * half * 0.32,
        _ if kind.wide_m > 20.0 => side * half * 0.5,
        // Where the road is as narrow as a street they keep a little nearer to the middle.
        _ => side * (half * 0.45).clamp(1.2, 3.3),
    }
}

/// A spot on a way or beside it, so many metres along, as high as whoever goes there is drawn.
pub(super) fn stands(b: &Bench, course: &Course, m: f64, at: Spot) -> [f32; 3] {
    let land = &b.sight.land;
    let level = laid::level_at(b, course, m);
    // Nearer to the land than this a way lies on it, but for where it has a bed of its own all the same, before a roundabout and a gate.
    let lies = (level - land.height(at)).abs() < LIES_M.value as f32 && course.span(m).is_none() && !course.formed.iter().any(|f| f[0] < m && m < f[1]);
    let up = match course.medium {
        // Water is as high as it is drawn, and a boat floats on it.
        Medium::Canal => level,
        Medium::Sea => level.max(0.0),
        // The ways know the height of the banks; the water stands a little below it.
        Medium::River => (level - BELOW_BANKS_M).max(0.0),
        Medium::Rail => if lies { land.height(at) + 0.25 } else { level + 0.2 },
        // Through a ford they wade on its bed, and never deeper than to the axle.
        _ if course.span(m) == Some(::ways::PieceWhat::Ford) => { let bed = b.ground(at); afloat(b, at).map_or(bed, |w| bed.max(w - WADES_M)) }
        _ => if lies { land.height(at) + 0.12 } else { level + 0.1 },
    };
    at_level(b, at, up)
}

/// The line a vehicle takes. It lies on the way's own height, over bridges and through
/// tunnels, and on a road that follows the land it lies on the land.
fn path(b: &Bench, here: &Here, id: LinkId, course: &Course, from: f64, to: f64, off_m: f64) -> Arc<Vec<[f32; 3]>> {
    let step = if course.medium == Medium::Sea { 300.0 } else { 16.0 };
    let n = (((to - from).abs() / step).ceil() as usize).clamp(1, 600);
    let junctions = here.ix.junctions(here);
    Arc::new(
        (0..=n)
            .map(|k| {
                let m = from + (to - from) * k as f64 / n as f64;
                stands(b, course, m, junctions.goes(id, course, m, off_m, to >= from))
            })
            .collect(),
    )
}

/// What a ship leaves behind her: her wake comes after her as the wagons do after an engine. On a canal
/// she goes at the pace of a horse and hardly stirs the water.
pub(super) fn white_water(b: &mut Bench, medium: Medium, half: f64, pieces: &mut Vec<u32>) {
    if !matches!(medium, Medium::Sea | Medium::River) { return; }
    let [Some(ship)] = [pieces.first().and_then(|r| b.pieces.rows.get(*r as usize)).cloned()] else { return };
    let PieceWhat::Vehicle(v) = &ship.what else { return };
    if v.what == VehicleWhat::Rowboat { return; }
    let [wide, long] = takes(b, &ship.what).map(|m| m / LARGE);
    // At sea it spreads as far as it likes, and on a river to the banks.
    let room = if medium == Medium::Sea { f64::INFINITY } else { half * 0.6 / LARGE };
    let out = (long * 0.55 + wide * 0.5).min(room).max(wide * 0.6);
    let what = WayPart::Wake { long: dm(long, 2.0), wide: dm(wide, 0.5), out: dm(out, 1.0) };
    let row = b.pieces.row(Piece { what: PieceWhat::Way(what), turn: 0 });
    pieces.push(row);
}

/// The pieces of one mover: a cart is one, a train is an engine and what it pulls.
fn pieces(b: &mut Bench, here: &Here, s: &Stream, way: usize, own: Chance) -> Vec<u32> {
    let year = here.year;
    let turn = turn_of(own);
    // Bought some time in the last dozen years, and not before there were any.
    let made = |since: i32| decade((year - own.why("how old it is").below(14) as i32).max(since));
    let load = |own: Chance| -> Load {
        // Where nobody says what it is there is some of everything that is carted about.
        let Some(list) = &s.load[way] else { return [Load::Crates, Load::Coal, Load::Sacks, Load::Crates, Load::Timber, Load::Barrels, Load::Coal][own.why("what it carries").below(7) as usize] };
        let weights: Vec<f64> = list.iter().map(|l| l.1 as f64).collect();
        own.why("what it carries").pick(&weights).map_or(Load::Empty, |i| list[i].0)
    };
    let mut row = |what: PieceWhat, turn: u8| b.pieces.row(Piece { what, turn });
    match s.what {
        What::Walker => vec![row(PieceWhat::Person { dress: people::dress(year), state: if own.why("carries something").happens(0.4) { PersonState::Carrying } else { PersonState::Walking } }, turn)],
        What::Alone(what, since) => {
            // Many go home empty.
            let load = if own.why("full or empty").happens(0.7) { load(own) } else { Load::Empty };
            let ten = made(since);
            let small = own.why("a small one").unit();
            let (what, ten) = match what {
                // Small loads go by the van, and who can pay for it has a carriage to himself.
                VehicleWhat::Lorry if small < 0.3 && matches!(load, Load::Crates | Load::Sacks | Load::Empty) => (VehicleWhat::Van, ten.max(190)),
                VehicleWhat::Coach if small < 0.35 => (VehicleWhat::Cab, ten),
                VehicleWhat::Smack if ten >= 189 => (VehicleWhat::Trawler, ten),
                VehicleWhat::Steamer | VehicleWhat::MotorShip if load == Load::Liquid => (VehicleWhat::Tanker, ten.max(188)),
                what => (what, ten),
            };
            // Under way her sails are set.
            let turn = if matches!(what, VehicleWhat::Sailer | VehicleWhat::Smack | VehicleWhat::Barge) { turn % 4 } else { turn };
            vec![row(PieceWhat::Vehicle(Vehicle { what, decade: ten, load }), turn)]
        }
        What::Train { people, since, engine } => {
            let ten = made(since.max(1825));
            let mut out = vec![row(PieceWhat::Vehicle(Vehicle { what: engine, decade: ten, load: Load::Empty }), turn)];
            let wagons = (WAGONS.value * own.why("how long the train is").between(0.6, 1.3)).round() as usize;
            // Coal goes by the trainload; other goods are a mixture.
            let bulk = load(own);
            let whole = matches!(bulk, Load::Coal | Load::Ore | Load::Stone | Load::Containers | Load::Cars);
            for i in 0..wagons.max(2) {
                let what = if people {
                    Vehicle { what: VehicleWhat::Carriage, decade: ten, load: Load::Empty }
                } else {
                    Vehicle { what: VehicleWhat::Truck, decade: ten, load: if whole { bulk } else { load(own.nth(i as i64)) } }
                };
                out.push(row(PieceWhat::Vehicle(what), turn));
            }
            // The guard rode behind until the brakes of a whole train were the driver's.
            if !people && ten <= 198 { out.push(row(PieceWhat::Vehicle(Vehicle { what: VehicleWhat::BrakeVan, decade: ten, load: Load::Empty }), turn)); }
            out
        }
    }
}
