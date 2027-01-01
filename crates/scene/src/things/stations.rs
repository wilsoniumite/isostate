//! Stations and goods yards, quays, docks and container ports, and the field where
//! aeroplanes come down: wherever loads and people change from one way to another.
//!
//! The books of the ground hold an outline and a year, and no more. What stands inside
//! follows from what comes there: rails or water, people or tonnes, and how much of each.

use super::around::{Around, Runs, all_of, half_of};
use super::course::Course;
use super::given::DROPS_T;
use super::index::Here;
use super::put::*;
use super::yard::Yard;
use super::{inks, people, public, seen};
use crate::GroundInk;
use crate::inner::Bench;
use base::geo::Bounds;
use base::*;
use board::Thing;
use facts::Medium;
use kit::{Detail, Ink, Load, PersonState, PieceWhat, PlantPart, PlantWhat, State, Vehicle, VehicleWhat, WayPart};
use land::{Site, Wet};
use ways::NodeWhat;

/// A station with less ground than this has no yard for goods beside it.
const GOODS_M2: f64 = 6_500.0;

/// What comes to a place in a day by one medium: all of it together, and the line, the spot and the load of the busiest.
struct Comes { angle: f64, tonnes: f64, people: f64, at: Spot, load: Load, coal: f64 }

fn comes(here: &Here, site: &Site, medium: Medium) -> Option<Comes> {
    let sight = here.sight;
    let mut best: Option<Comes> = None;
    // What comes by the busiest line alone.
    let mut most = 0.0;
    for id in sight.ways.links_in(&site.edge.bounds().grown(60.0), sight.day) {
        let l = &sight.ways.links[id];
        let Some(k) = sight.facts.way_kinds.get(l.kind) else { continue };
        if k.medium != medium || k.wide_m < 5.0 && medium == Medium::Rail { continue; }
        let Some((at, along, far)) = l.line.nearest(site.gate).or_else(|| l.line.nearest(site.edge.middle())) else { continue };
        if far > 160.0 { continue; }
        let angle = l.line.at(along).map_or(0.0, |a| a.1);
        let (tonnes, people) = (seen::steps((l.tonnes[0] + l.tonnes[1]) as f64), seen::steps((l.people[0] + l.people[1]) as f64));
        let load = here.ix.carried(sight, id).map_or(Load::Crates, |c| (0..c[0].len()).max_by(|a, b| (c[0][*a] + c[1][*a]).total_cmp(&(c[0][*b] + c[1][*b]))).map_or(Load::Crates, |i| inks::LOADS[i]));
        // Of that, coal, whichever way it goes.
        let coal = here.ix.carried(sight, id).map_or(0.0, |c| (0..2).map(|way| seen::steps(l.tonnes[way] as f64) * c[way][Load::Coal as usize] as f64).sum::<f64>());
        match &mut best {
            Some(b) => {
                if tonnes + people > most { (b.angle, b.at, b.load) = (angle, at, load); }
                (b.tonnes, b.people, b.coal) = (b.tonnes + tonnes, b.people + people, b.coal.max(coal));
            }
            None => best = Some(Comes { angle, tonnes, people, at, load, coal }),
        }
        most = most.max(tonnes + people);
    }
    best
}

pub(super) fn put(b: &mut Bench, here: &Here, id: SiteId, site: &Site) {
    // A field for aeroplanes is larger than any station, and no rails end on it.
    let rail = comes(here, site, Medium::Rail);
    if rail.is_none() && site.edge.area_m2() > 120_000.0 { return airfield(b, here, id, site); }
    let of = Thing::Site(id);
    let year = here.year;
    let built = public::year_of(here, id, site);
    b.taken.push((site.edge.clone(), GroundInk::Gravel));
    let Some(mut yard) = Yard::of(site, 1.0) else { return };
    let whole = yard.span();
    let (frame, level) = (yard.frame, site.level_m);
    let own = luck(site.key, "a station");
    let rising = here.rise(id).map(|r| r.done);
    // Nobody waits where no train comes.
    let served = rail.is_some();
    let (angle, tonnes, travellers, load, coal) = rail.map_or((frame.angle, 0.0, 50.0, Load::Crates, 0.0), |c| (c.angle, c.tonnes, c.people, c.load, c.coal));
    // Do the tracks run along the gate side, or into the yard?
    let along = off(angle, frame.angle);
    let runs_along = along.abs() < QUARTER / 2.0 || along.abs() > QUARTER * 1.5;
    let size = if travellers > 40_000.0 { 4 } else if travellers > 9000.0 { 3 } else if travellers > 1500.0 { 2 } else if travellers > 200.0 { 1 } else { 0 };
    // The outline decides in the end: a yard has no station house, and a small one no hall.
    let passengers = travellers >= 1.0 || tonnes <= 0.0;
    let goods = tonnes > 0.0 && (site.edge.area_m2() > GOODS_M2 || !passengers);

    if passengers {
        let mut size: u8 = size;
        loop {
            let what = PieceWhat::Way(WayPart::Station { size, decade: decade(built) });
            let [wide, deep] = takes(b, &what);
            // Its platform reaches a little before its front.
            let deep = deep + 8.0;
            let near = [whole.u1 * 0.3 + whole.u0 * 0.2, whole.v0 + deep / 2.0 + 3.0];
            let found = if runs_along { yard.take(wide, deep, near, 0.5).map(|o| (o, false)) } else { yard.take(deep, wide, near, 0.5).map(|o| (o, true)) };
            if let Some((o, turned)) = found {
                let [u, v] = o.middle();
                let at = frame.spot(u, v);
                // The rails lie before its front.
                let rails = rail_side(here, site, at, frame.angle + if turned { QUARTER } else { 0.0 });
                Item::new(what, at, rails, of).turn(turn_of(own)).level(level).risen(rising.unwrap_or(1.0)).put(b);
                if b.detail == Detail::Near && rising.is_none() && served { people::about(b, at.step(rails, deep * 0.35), 1.0, wide * 0.3, 2 + size as usize * 3, PersonState::Waiting, site.key, Some(level), of); }
                // On the side of the town stand those who bring people there and take them away.
                if b.detail != Detail::Far && rising.is_none() && size > 0 { forecourt(b, &mut yard, year, at, rails + maths::PI, deep, size, own, level, of); }
                break;
            }
            if size == 0 { break; }
            size -= 1;
        }
    }
    // What most of the wagons bring has the best place after the travellers.
    let drops = goods && rising.is_none() && coal_drops(b, here, &mut yard, site, coal, runs_along, level, own, of);
    // Engines drink, and stand under a roof at night.
    if rising.is_none() && (1840..1966).contains(&year) && tonnes + travellers > 300.0 {
        if let Some(o) = yard.take(16.0, 16.0, [whole.u1 - 12.0, whole.v1 - 12.0], 0.8) {
            let [u, v] = o.middle();
            let part = PlantPart { what: PlantWhat::WaterTower, decade: decade(built.max(1840)), wide: 45, deep: 45, tall: 90, wall: Ink::Iron, state: State::InUse };
            Item::new(PieceWhat::Plant(part), frame.spot(u, v), frame.angle, of).turn(turn_of(own)).level(level).put(b);
        }
        let shed = PieceWhat::Way(WayPart::EngineShed);
        let [w, d] = takes(b, &shed);
        if goods { if let Some((o, turned)) = yard.take_either(w, d, [whole.u1 - w, whole.v1 - 30.0], 1.0) {
            let [u, v] = o.middle();
            Item::new(shed, frame.spot(u, v), frame.angle - QUARTER + if turned { QUARTER } else { 0.0 }, of).turn(turn_of(own)).level(level).put(b);
        } }
    }
    if !goods { return; }
    // Sidings side by side, a shed beside them, wagons on some.
    const TRACK_M: f64 = 10.0;
    let tracks = ((tonnes / 400.0).ceil().clamp(2.0, 8.0) as usize).min(((whole.deep() * 0.6) / TRACK_M).max(1.0) as usize);
    let long = whole.wide().max(whole.deep()) * 0.75;
    let shed_near = [whole.u0 + whole.wide() * 0.25, whole.v1 - 14.0];
    let shed = if built < 1930 { PlantWhat::Workshop } else { PlantWhat::Shed };
    let mut shed_long = (tonnes.sqrt() * 0.7 + 8.0).clamp(8.0, 48.0).min(long * 0.6 / LARGE);
    // Beside the drops it is as long as there is still room for.
    while drops && shed_long > 9.0 && yard.find(shed_long * LARGE, 9.0 * LARGE, shed_near, 1.0).is_none() && yard.find(9.0 * LARGE, shed_long * LARGE, shed_near, 1.0).is_none() { shed_long *= 0.8; }
    if let Some((o, turned)) = yard.take_either(shed_long * LARGE, 9.0 * LARGE, shed_near, 1.0) {
        let [u, v] = o.middle();
        let wall = site.town.and_then(|t| here.face(t)).map_or(Ink::RedBrick, |f| f.wall);
        let part = PlantPart { what: shed, decade: decade(built), wide: dm(shed_long, 1.0), deep: 90, tall: 55, wall, state: State::InUse };
        Item::new(PieceWhat::Plant(part), frame.spot(u, v), frame.angle - QUARTER + if turned { QUARTER } else { 0.0 }, of).turn(turn_of(own)).level(level).risen(rising.unwrap_or(1.0)).put(b);
    }
    let wagon = |load| PieceWhat::Vehicle(Vehicle { what: VehicleWhat::Truck, decade: decade(year - 8), load });
    let each = takes(b, &wagon(load))[1] + 1.5;
    for t in 0..tracks {
        let near = if runs_along { [(whole.u0 + whole.u1) / 2.0, whole.v1 - 20.0 - TRACK_M * t as f64] } else { [whole.u0 + 20.0 + TRACK_M * t as f64, (whole.v0 + whole.v1) / 2.0] };
        let mut run = long;
        let found = loop {
            let o = if runs_along { yard.take(run, TRACK_M - 1.0, near, 0.0) } else { yard.take(TRACK_M - 1.0, run, near, 0.0) };
            if o.is_some() { break o; }
            run *= 0.7;
            if run < each * 2.0 { break None; }
        };
        let Some(o) = found else { break };
        b.taken.push((frame.ring(o), GroundInk::Ballast));
        if b.detail == Detail::Far || rising.is_some() { continue; }
        let [u, v] = o.middle();
        let own = own.nth(t as i64);
        let place = |x: f64| if runs_along { frame.spot(u + x, v) } else { frame.spot(u, v + x) };
        let angle = frame.angle + if runs_along { 0.0 } else { QUARTER };
        let fits = ((run - 6.0) / each).floor().max(0.0) as usize;
        let stands = (fits as f64 * own.why("how full").between(0.2, 0.9)) as usize;
        let from = own.why("where they stand").between(0.0, 1.0) * (fits - stands.min(fits)) as f64;
        for i in 0..stands {
            let x = -run / 2.0 + 2.0 + each * (from.floor() + i as f64 + 0.5);
            let full = own.why("loaded").nth(i as i64).happens(0.55);
            Item::new(wagon(if full { load } else { Load::Empty }), place(x), angle, of).level(level).put(b);
        }
        Item::new(PieceWhat::Way(WayPart::BufferStop), place(run / 2.0 - 1.2), angle + maths::PI, of).level(level).put(b);
    }
}

/// Where a town's coal comes by rail its merchants have bays under a raised line, and their carts back up to
/// them. That was over when houses were warmed by other things and lorries brought what was left.
#[allow(clippy::too_many_arguments)]
fn coal_drops(b: &mut Bench, here: &Here, yard: &mut Yard, site: &Site, coal: f64, runs_along: bool, level: f32, own: Chance, of: Thing) -> bool {
    if coal < DROPS_T.value * 0.5 || !(1826..1968).contains(&here.year) || site.town.is_none() { return false; }
    let ink = match site.town.and_then(|t| here.face(t)).map_or(Ink::RedBrick, |f| f.wall) { stone @ (Ink::GreyStone | Ink::PaleStone) => stone, brick => brick };
    let whole = yard.span();
    let mut bays = (coal / DROPS_T.value).ceil().clamp(2.0, 8.0) as u8;
    while bays >= 2 {
        let what = PieceWhat::Way(WayPart::CoalDrops { bays, ink });
        // Before the bays there has to be room for a cart to turn.
        const TURNS_M: f64 = 7.0;
        let [long, deep] = takes(b, &what);
        let near = [whole.u0 + whole.wide() * 0.6, whole.v0 + whole.deep() * 0.45];
        let mut lie = |along: bool| if along { yard.take(long, deep + TURNS_M, near, 0.6) } else { yard.take(deep + TURNS_M, long, near, 0.6) }.map(|o| (o, along));
        if let Some((o, runs_along)) = lie(runs_along).or_else(|| lie(!runs_along)) {
            let [u, v] = o.middle();
            let frame = yard.frame;
            // It looks at the gate side, where the carts come from; or along the yard if the rails run into it.
            let faces = if runs_along { frame.angle - QUARTER } else { frame.angle };
            let at = if runs_along { frame.spot(u, v + TURNS_M / 2.0) } else { frame.spot(u - TURNS_M / 2.0, v) };
            Item::new(what, at, faces, of).turn(turn_of(own.why("coal drops"))).level(level).put(b);
            let year = here.year;
            let cart = PieceWhat::Vehicle(Vehicle { what: if year < 1925 { VehicleWhat::Cart } else { VehicleWhat::Lorry }, decade: decade(year - 6), load: Load::Coal });
            for i in 0..(bays as usize).div_ceil(3) {
                let k = own.why("which bay a cart stands at").nth(i as i64).between(-0.05, 0.42) * long;
                let at = if runs_along { frame.spot(u - k, v - deep / 2.0 + 1.0) } else { frame.spot(u + deep / 2.0 - 1.0, v - k) };
                if b.detail != Detail::Far { Item::new(cart.clone(), at, faces, of).turn(turn_of(own.nth(i as i64))).level(level).put(b); }
            }
            return true;
        }
        bays -= 1;
    }
    false
}

/// The same where the station of a town has no yard: beside the line, on the nearest free ground before it.
pub(super) fn drops_by_the_line(b: &mut Bench, here: &Here, id: LinkId, course: &Course, half: f64, of: Thing) {
    let sight = here.sight;
    if b.detail == Detail::Far || !(1826..1968).contains(&here.year) { return; }
    let link = &sight.ways.links[id];
    let coal = |id: LinkId| here.ix.carried(sight, id).map_or(0.0, |c| (0..2).map(|way| seen::steps(sight.ways.links[id].tonnes[way] as f64) * c[way][Load::Coal as usize] as f64).sum::<f64>());
    let own_coal = coal(id);
    if own_coal < DROPS_T.value * 0.5 { return; }
    for end in [0usize, 1] {
        let node = &sight.ways.nodes[link.ends[end]];
        let NodeWhat::Station(station) = node.what else { continue };
        let Some(site) = sight.land.sites.get(station) else { continue };
        let Some(town) = site.town.filter(|_| site.edge.area_m2() <= GOODS_M2) else { continue };
        // Of several railways that meet there the one that brings the most.
        let more = |o: &LinkId| *o != id && sight.facts.way_kinds.get(sight.ways.links[*o].kind).is_some_and(|k| k.medium == Medium::Rail) && sight.ways.links[*o].closed.is_none_or(|c| c > sight.day) && (coal(*o), std::cmp::Reverse(*o)).partial_cmp(&(own_coal, std::cmp::Reverse(id))) == Some(std::cmp::Ordering::Greater);
        if node.links.iter().any(more) { continue; }
        let ink = match here.face(town).map_or(Ink::RedBrick, |f| f.wall) { stone @ (Ink::GreyStone | Ink::PaleStone) => stone, brick => brick };
        let bays = (own_coal / DROPS_T.value).ceil().clamp(2.0, 8.0) as u8;
        let what = PieceWhat::Way(WayPart::CoalDrops { bays, ink });
        let [long, deep] = takes(b, &what);
        let (wide, across) = (long + 14.0, deep + 20.0);
        let own = luck(link.key, "coal drops").nth(end as i64);
        let first = if own.happens(0.5) { 1.0 } else { -1.0 };
        let found = (0..30).map(|k| 70.0 + long / 2.0 + 25.0 * k as f64).take_while(|m| *m < course.long * 0.45).find_map(|out| {
            let m = if end == 0 { out } else { course.long - out };
            if course.span(m).is_some() { return None; }
            let (at, angle) = course.at(m);
            // On a bank or in a cutting nobody could get to it with a cart.
            if (course.level(m) - sight.land.height(at)).abs() > 1.5 { return None; }
            [first, -first].into_iter().find_map(|side| {
                let f = Frame::new(at.step(angle + side * QUARTER, half + 3.0 + across / 2.0), angle);
                let ring = f.ring(Oblong::about(0.0, 0.0, wide, across));
                let around = Around::of(here, &ring.bounds().grown(40.0));
                let level = ring.0.iter().map(|s| sight.land.height(*s)).fold([f32::MAX, f32::MIN], |[lo, hi], h| [lo.min(h), hi.max(h)]);
                (level[1] - level[0] < 3.0 && around.is_free_ring(sight, &ring, &|s| if s.of == Runs::Link(id) { 0.0 } else { all_of(s) })).then_some((f, side, ring, m))
            })
        });
        let Some((f, side, ring, m)) = found else { continue };
        let level = founded(b, &ring);
        b.taken.push((ring, GroundInk::Gravel));
        // The bays look away from the line, and the wagons are pushed up from it.
        let back = f.spot(0.0, -side * (across / 2.0 - deep / 2.0 - 2.0));
        let faces = f.angle + side * QUARTER;
        Item::new(what, back, faces, of).turn(turn_of(own)).level(level).put(b);
        let foot = back.step(f.angle, side * long / 2.0);
        let (joins, _) = course.at((m + side * (long / 2.0 + 55.0)).clamp(0.0, course.long));
        b.taken.push((Line(vec![joins, joins.toward(foot, 0.55).step(f.angle, -side * 6.0), foot]).strip(6.0), GroundInk::Ballast));
        let cart = PieceWhat::Vehicle(Vehicle { what: if here.year < 1925 { VehicleWhat::Cart } else { VehicleWhat::Lorry }, decade: decade(here.year - 6), load: Load::Coal });
        for i in 0..(bays as i64 + 2) / 3 {
            let u = -side * own.why("which bay a cart stands at").nth(i).between(-0.05, 0.42) * long;
            Item::new(cart.clone(), back.step(f.angle, u).step(faces, deep / 2.0 + 6.0), faces, of).turn(turn_of(own.nth(i))).level(level).put(b);
        }
    }
}

/// Carriages, then motor cars, that wait in a row before a station.
#[allow(clippy::too_many_arguments)]
fn forecourt(b: &mut Bench, yard: &mut Yard, year: i32, station: Spot, out: f64, deep: f64, size: u8, own: Chance, level: f32, of: Thing) {
    for i in 0..(1 + size as usize * 2) {
        let (what, since) = match (year, i) { (1905.., 3) => (VehicleWhat::Bus, 1905), (..1912, _) => (VehicleWhat::Cab, 1750), _ => (VehicleWhat::Car, 1905) };
        let vehicle = PieceWhat::Vehicle(Vehicle { what, decade: decade((year - own.why("a cab").nth(i as i64).below(10) as i32).max(since)), load: Load::Empty });
        let [w, l] = takes(b, &vehicle);
        let at = station.step(out, deep / 2.0 + 5.0).step(out + QUARTER, (l + 2.0) * (i as f64 - size as f64));
        let [u, v] = yard.frame.uv(at);
        // Beside each other or not at all: a yard that is full has no room for them.
        let along = off(out, yard.frame.angle).abs();
        let turned = along < QUARTER / 2.0 || along > QUARTER * 1.5;
        let Some(o) = yard.take(if turned { w } else { l }, if turned { l } else { w }, [u, v], 0.3) else { return };
        let [u, v] = o.middle();
        Item::new(vehicle, yard.frame.spot(u, v), out + QUARTER, of).turn(turn_of(own.nth(i as i64))).level(level).put(b);
    }
}

/// Which way a station has to look to have the rails before it.
fn rail_side(here: &Here, site: &Site, at: Spot, along: f64) -> f64 {
    let near = comes(here, site, Medium::Rail).map_or(site.gate, |c| c.at);
    let left = along + QUARTER;
    if off(toward(at, near), left).abs() < QUARTER { left } else { left + maths::PI }
}

fn airfield(b: &mut Bench, here: &Here, id: SiteId, site: &Site) {
    let of = Thing::Site(id);
    b.taken.push((site.edge.clone(), GroundInk::Grass));
    let (frame, long, deep) = public::shape_of(site);
    let (along, across, turned) = if long >= deep { (long, deep, false) } else { (deep, long, true) };
    let ring = |u: f64, v: f64, w: f64, d: f64| if turned { frame.ring(Oblong::about(-v, u, d, w)) } else { frame.ring(Oblong::about(u, v, w, d)) };
    let place = |u: f64, v: f64| if turned { frame.spot(-v, u) } else { frame.spot(u, v) };
    // Tar and paving are laid from the middle outward.
    let rising = here.rise(id).map(|r| r.done);
    let laid = rising.unwrap_or(1.0) as f64;
    if laid > 0.0 {
        b.taken.push((ring(0.0, across * 0.18, along * 0.92 * laid, 60.0), GroundInk::Tar));
        b.taken.push((ring(0.0, -across * 0.05, along * 0.7 * laid, 26.0), GroundInk::Tar));
        b.taken.push((ring(along * 0.05, -across * 0.22, along * 0.34 * laid, across * 0.2), GroundInk::Paving));
    }
    let built = public::year_of(here, id, site);
    let hall = PlantPart { what: PlantWhat::PaleFactory, decade: decade(built), wide: dm((along * 0.22 / LARGE).clamp(20.0, 120.0), 3.0), deep: 160, tall: 84, wall: Ink::Concrete, state: State::InUse };
    let faces = frame.angle + if turned { QUARTER } else { 0.0 } + QUARTER;
    Item::new(PieceWhat::Plant(hall), place(along * 0.05, -across * 0.36), faces, of).level(site.level_m).risen(rising.unwrap_or(1.0)).put(b);
    if rising.is_some() { return; }
    // As many stand on the apron as so many travellers fill, their noses to the hall. Where
    // nobody flies there is none.
    let flown = comes(here, site, Medium::Air).map_or(0.0, |c| c.people + c.tonnes * 10.0);
    if flown > 0.0 {
        let plane = PieceWhat::Vehicle(Vehicle { what: VehicleWhat::Aeroplane, decade: decade(here.year - 8), load: Load::Empty });
        let [wide, long] = takes(b, &plane);
        let fit = (across * 0.2 / long).min(along * 0.3 / wide).min(1.0);
        let many = ((flown / 400.0).ceil() as usize).min(((along * 0.34 / (wide * fit + 6.0)) as usize).max(1));
        for i in 0..many {
            let own = luck(site.key, "an aeroplane").nth(i as i64);
            let u = along * (0.05 + 0.34 * ((i as f64 + 0.5) / many as f64 - 0.5));
            Item::new(plane.clone(), place(u, -across * 0.2), faces + maths::PI, of).turn(turn_of(own)).scaled(fit).level(site.level_m).put(b);
        }
    }
    let cars = site.town.and_then(|t| here.face(t)).map_or(0.4, |f| f.cars as f64);
    if b.detail != Detail::Far && !turned { public::cars_in(b, here, frame, Oblong::about(along * 0.05, -across * 0.45, along * 0.2, 34.0), cars.min(0.8), site.level_m, site.key, of, 160); }
}

// ---------------------------------------------------------------- harbours

/// Which side of a harbour's outline the water lies at: the middle of it, the way along it
/// and the way out.
fn water_side(here: &Here, site: &Site) -> Option<(Spot, Spot, f64)> {
    let land = &here.sight.land;
    let r = &site.edge.0;
    let mut best: Option<(usize, f64, Spot, Spot)> = None;
    for i in 0..r.len() {
        let (a, c) = (r[i], r[(i + 1) % r.len()]);
        if a.far(c) < 6.0 { continue; }
        // The outside of a side lies to its right, for an outline turns left.
        let out = toward(a, c) - QUARTER;
        let wet = (1..=9).filter(|k| {
            let at = a.toward(c, ((k - 1) % 3) as f64 * 0.3 + 0.2).step(out, 8.0 + 12.0 * ((k - 1) / 3) as f64);
            land.under(at).is_some_and(|u| u.wet != Wet::Dry)
        }).count();
        if wet == 0 { continue; }
        let score = wet as f64 * 10.0 + a.far(c) * 0.01;
        if best.is_none_or(|b| score > b.1) { best = Some((i, score, a, c)); }
    }
    best.map(|(_, _, a, c)| (a, c, toward(a, c) - QUARTER))
}

/// How far the basin of a canal reaches out from its wharf, and how wide the walk round it is.
const BASIN_M: f64 = 34.0;
const WALK_M: f64 = 3.0;

/// The basin in which a canal ends. No river runs there, so it lies before the side of the wharf that looks to the canal.
pub(super) struct Basin {
    pub ring: Ring,
    /// The side at which boats lie, and which way is out from it over the water.
    quay: [Spot; 2],
    out: f64,
    /// How high its water stands.
    level: f32,
    /// How far from the end of the canal its line leaves the basin, and where.
    pub from_end_m: f64,
    mouth: Spot,
    /// Half the width of the canal's water.
    half: f64,
}

/// None where no canal ends at a site, or something stands where the basin would lie.
pub(super) fn basin(sight: &record::Sight, site: &Site) -> Option<Basin> {
    let near = site.edge.bounds().grown(60.0);
    let ends_here = |id: LinkId| {
        let l = &sight.ways.links[id];
        let canal = sight.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Canal);
        let (first, last) = (*l.line.0.first()?, *l.line.0.last()?);
        let far = [first.far(site.gate), last.far(site.gate)];
        (canal && far[0].min(far[1]) < 60.0).then_some((id, far[1] < far[0], far[0].min(far[1])))
    };
    let (id, from_the_last, _) = sight.ways.links_in(&near, sight.day).into_iter().filter_map(ends_here).min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))?;
    let line = &sight.ways.links[id].line;
    let long = line.length_m();
    // As it is drawn, with its bends.
    let course = Course::plain(sight, id)?;
    let along = |m: f64| -> Option<Spot> { Some(course.at(if from_the_last { long - m } else { m }).0) };
    if long < 6.0 * BASIN_M { return None; }
    // The side that looks to where the canal comes from.
    let comes_from = toward(site.edge.middle(), along(2.0 * BASIN_M)?);
    let r = &site.edge.0;
    let sides = (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).filter(|(a, c)| a.far(*c) >= 6.0);
    let (a, c) = sides.min_by(|x, y| off(toward(x.0, x.1) - QUARTER, comes_from).abs().total_cmp(&off(toward(y.0, y.1) - QUARTER, comes_from).abs()))?;
    let (angle, wide) = (toward(a, c), a.far(c).clamp(68.0, 120.0));
    let out = angle - QUARTER;
    let frame = Frame::new(a.toward(c, 0.5).step(out, BASIN_M / 2.0), angle);
    let lies = |by: f64| frame.ring(Oblong::about(0.0, 0.0, wide + 2.0 * by, BASIN_M + 2.0 * by));
    let ring = lies(0.0);
    // Nobody digs one under his neighbour's house.
    let all = lies(WALK_M + 2.0);
    let taken = sight.land.sites_in(&all.bounds(), sight.day).into_iter().map(|s| &sight.land.sites[s]).any(|s| s.key != site.key && !matches!(s.what, land::SiteUse::Way(_)) && s.edge.overlaps(&all))
        || sight.land.streets_in(&all.bounds(), sight.day).into_iter().any(|s| { let s = &sight.land.streets[s]; s.houses.iter().any(|h| h.count > 0) && s.line.nearest(all.middle()).is_some_and(|n| n.2 < BASIN_M) });
    if taken { return None; }
    // It ends at the gate of the wharf. From there back it comes into the basin first, and then out of it.
    let mut inside = (0..(4.0 * BASIN_M) as i32).map(f64::from).skip_while(|m| along(*m).is_some_and(|s| !ring.holds(s)));
    let from_end_m = inside.find(|m| along(*m).is_some_and(|s| !ring.holds(s)))?;
    let ground = ring.0.iter().chain([&frame.spot(0.0, 0.0)]).map(|s| sight.land.height(*s)).fold(f32::MIN, f32::max);
    let v = BASIN_M / 2.0;
    Some(Basin { quay: [frame.spot(-wide / 2.0, v), frame.spot(wide / 2.0, v)], out, level: ground + 0.2, from_end_m, mouth: along(from_end_m)?, ring, half: sight.facts.way_kinds.get(sight.ways.links[id].kind).map_or(7.0, |k| half_of(k, 1) * 0.7) })
}

/// Its water, and the walk round it, which the canal comes through.
fn draw_basin(b: &mut Bench, k: &Basin) {
    let half = k.half;
    let r = &k.ring.0;
    let middle = k.ring.middle();
    let n = r.len();
    let grown = |by: f64| -> Vec<Spot> { r.iter().map(|s| s.step(toward(middle, *s), by * maths::sqrt(2.0))).collect() };
    b.taken.push((Ring(grown(WALK_M)), GroundInk::Dirt));
    if !touches(b, r) { return; }
    let tract = tract_of(b, middle);
    floor(b, &k.ring, k.level, GroundInk::River, tract);
    for i in 0..n {
        let (p, q) = (r[i], r[(i + 1) % n]);
        let (long, angle) = (p.far(q), toward(p, q));
        let out = angle - QUARTER;
        let f = Frame::new(p, angle);
        let [at, aside] = f.uv(k.mouth);
        // Where the canal comes in there is no walk.
        let open = if aside.abs() < 3.0 && at > 0.0 && at < long { Some([(at - half).max(0.0), (at + half).min(long)]) } else { None };
        let parts = match open { Some([a, c]) => vec![[0.0, a], [c, long]], None => vec![[0.0, long]] };
        for [a, c] in parts {
            if c - a < 0.5 { continue; }
            let (pa, pc) = (p.step(angle, a), p.step(angle, c));
            let (oa, oc) = (pa.step(out, WALK_M), pc.step(out, WALK_M));
            let (fa, fc) = (oa.step(out, 2.0), oc.step(out, 2.0));
            let top = k.level + 0.55;
            let walk = [at_level(b, pa, top), at_level(b, pc, top), at_level(b, oc, top), at_level(b, oa, top)];
            face(&mut b.shaped, &walk, GroundInk::Paving, tract, glam::Vec3::Y);
            let wall = [at_level(b, pa, k.level - 0.1), at_level(b, pc, k.level - 0.1), at_level(b, pc, top), at_level(b, pa, top)];
            let inward = glam::Vec3::new(-maths::cos(out) as f32, 0.0, maths::sin(out) as f32);
            face(&mut b.shaped, &wall, GroundInk::Masonry, tract, inward);
            let (ga, gc) = (b.ground(fa) - 0.2, b.ground(fc) - 0.2);
            let bank = [at_level(b, oa, top), at_level(b, oc, top), at_level(b, fc, gc), at_level(b, fa, ga)];
            face(&mut b.shaped, &bank, GroundInk::Grass, tract, glam::Vec3::Y);
        }
    }
}

fn water_level(b: &Bench, at: Spot, out: f64) -> f32 {
    (1..8).find_map(|k| afloat(b, at.step(out, 10.0 * k as f64))).unwrap_or_else(|| b.ground(at) - 1.0)
}

pub(super) fn harbour(b: &mut Bench, here: &Here, id: SiteId, site: &Site) {
    let of = Thing::Site(id);
    let year = here.year;
    let built = public::year_of(here, id, site);
    let sea = comes(here, site, Medium::Sea);
    let inland = comes(here, site, Medium::Canal).or_else(|| comes(here, site, Medium::River));
    let area = site.edge.area_m2();
    // Containers want a wide floor and nothing on it; docks are of the age of steam.
    let boxes = area > 40_000.0 && built >= 1960;
    b.taken.push((site.edge.clone(), if boxes { GroundInk::Tar } else { GroundInk::Paving }));
    let Some(mut yard) = Yard::of(site, 1.0) else { return };
    let whole = yard.span();
    let (frame, level) = (yard.frame, site.level_m);
    let own = luck(site.key, "a harbour");
    let rising = here.rise(id).map(|r| r.done);
    let tonnes = sea.as_ref().map_or(0.0, |c| c.tonnes) + inland.as_ref().map_or(0.0, |c| c.tonnes);
    let load = sea.as_ref().or(inland.as_ref()).map_or(Load::Crates, |c| c.load);

    // Where no water is by nature it is the basin of a canal.
    let dug = if water_side(here, site).is_none() && rising.is_none() { basin(here.sight, site) } else { None };
    if let Some(k) = &dug { draw_basin(b, k); }
    if let Some((a, c, out)) = water_side(here, site).or(dug.as_ref().map(|k| (k.quay[0], k.quay[1], k.out))) {
        let long = a.far(c);
        let water = dug.as_ref().map_or_else(|| water_level(b, a.toward(c, 0.5), out), |k| k.level);
        // The wall of the quay, down into the water.
        let along = toward(a, c);
        let tract = tract_of(b, site.gate);
        if rising != Some(0.0) && Bounds::of(&[a, c]).grown(4.0).meets(&b.bounds) {
            let foot = water - 6.0;
            let top = foot + (level + 0.1 - foot) * rising.unwrap_or(1.0);
            let wall = [at_level(b, a, foot), at_level(b, c, foot), at_level(b, c, top), at_level(b, a, top)];
            let outward = glam::Vec3::new(maths::cos(out) as f32, 0.0, -maths::sin(out) as f32);
            face(&mut b.shaped, &wall, GroundInk::Masonry, tract, outward);
        }
        // Cranes stand along it, one to every ship's length or two.
        let crane = PieceWhat::Way(WayPart::HarbourCrane { decade: decade(if boxes { built.max(1970) } else { year.min(built + 60).min(1960) }) });
        let [cw, cd] = takes(b, &crane);
        let each = if boxes { 130.0 } else { 70.0 };
        let cranes = ((long / each).ceil() as usize).clamp(1, 9).min(((long - 4.0) / cw).max(1.0) as usize);
        let fit = (whole.deep().min(whole.wide()) * 0.4 / cd).min(1.0);
        for i in 0..cranes {
            let at = a.toward(c, (i as f64 + 0.5) / cranes as f64).step(out + maths::PI, cd * fit * 0.35 + 2.0);
            let [u, v] = frame.uv(at);
            yard.close(Oblong::about(u, v, cw * fit + 2.0, cw * fit + 2.0));
            Item::new(crane.clone(), at, out, of).turn(turn_of(own.nth(i as i64))).scaled(fit).level(level).risen(rising.unwrap_or(1.0)).put(b);
        }
        if rising.is_none() && b.detail != Detail::Far { ships(b, here, site, [a, c], out, water, year, tonnes, load, sea.is_some(), boxes, dug.is_some(), of); }
        // A light where the open sea begins.
        if sea.is_some() && built < 1980 {
            let end = a.toward(c, if own.why("which end the light stands at").happens(0.5) { 0.02 } else { 0.98 }).step(out + maths::PI, 12.0);
            let [u, v] = frame.uv(end);
            yard.close(Oblong::about(u, v, 20.0, 20.0));
            Item::new(PieceWhat::Way(WayPart::Lighthouse), end, along, of).scaled((area.sqrt() / 160.0).clamp(0.35, 1.0)).level(level).risen(rising.unwrap_or(1.0)).put(b);
        }
    }

    // Behind the quay: transit sheds and warehouses, or boxes in rows.
    if boxes {
        if rising.is_some() { return; }
        const BOX_M: [f64; 2] = [12.2, 2.44];
        let colours = [Ink::Paint1, Ink::Paint2, Ink::Paint3, Ink::Tin, Ink::Rust];
        let rows = ((tonnes / 300.0).ceil().clamp(4.0, 60.0) as usize).min(if b.detail == Detail::Far { 20 } else { 60 });
        for i in 0..rows {
            let own = own.why("a stack").nth(i as i64);
            let near = [own.why("u").between(whole.u0, whole.u1), own.why("v").between(whole.v0, whole.v1)];
            // Stacked three and four high and six long: one block of one line's colour.
            let (w, d, t) = (BOX_M[0] * 2.0, BOX_M[1] * 3.0, 2.6 * (1 + own.why("how high").below(4)) as f64);
            let Some(o) = yard.take(w * LARGE, d * LARGE, near, 1.6) else { break };
            let [u, v] = o.middle();
            let part = PlantPart { what: PlantWhat::Boxes, decade: decade(year), wide: dm(w, 0.1), deep: dm(d, 0.1), tall: dm(t, 0.1), wall: colours[own.why("its line").below(5) as usize], state: State::InUse };
            Item::new(PieceWhat::Plant(part), frame.spot(u, v), frame.angle - QUARTER, of).turn(turn_of(own)).level(level).put(b);
        }
        return;
    }
    let sheds = ((area / 5000.0).ceil() as usize).clamp(1, 12);
    let wall = site.town.and_then(|t| here.face(t)).map_or(Ink::RedBrick, |f| f.wall);
    for i in 0..sheds {
        let own = own.why("a shed").nth(i as i64);
        let near = [whole.u0 + whole.wide() * (i as f64 + 0.5) / sheds as f64, (whole.v0 + whole.v1) / 2.0];
        let tall = built < 1930 && own.why("a warehouse of floors").happens(0.5);
        let (mut w, d) = (own.why("how long").between(12.0, 30.0), if tall { 10.0 } else { 11.0 });
        while w > 5.0 {
            if let Some((o, turned)) = yard.take_either(w * LARGE, d * LARGE, near, 1.6) {
                let [u, v] = o.middle();
                let part = PlantPart { what: if tall { PlantWhat::Mill } else if built < 1930 { PlantWhat::Workshop } else { PlantWhat::Shed }, decade: decade(built), wide: dm(w, 1.0), deep: dm(d, 1.0), tall: if tall { 130 } else { 55 }, wall, state: State::InUse };
                Item::new(PieceWhat::Plant(part), frame.spot(u, v), frame.angle - QUARTER + if turned { QUARTER } else { 0.0 }, of).turn(turn_of(own)).level(level).risen(rising.unwrap_or(1.0)).put(b);
                break;
            }
            w *= 0.7;
        }
    }
    if b.detail == Detail::Near && rising.is_none() { people::about(b, site.gate.toward(site.edge.middle(), 0.4), 2.0, 9.0, (tonnes / 40.0).clamp(2.0, 9.0) as usize, PersonState::Carrying, site.key, Some(level), of); }
}

/// Ships alongside, as many as a harbour with so much trade has in it, and no longer than
/// its quay.
#[allow(clippy::too_many_arguments)]
fn ships(b: &mut Bench, here: &Here, site: &Site, quay: [Spot; 2], out: f64, water: f32, year: i32, tonnes: f64, load: Load, at_sea: bool, boxes: bool, dug: bool, of: Thing) {
    let land = &here.sight.land;
    let long = quay[0].far(quay[1]);
    let narrow = here.sight.ways.links_in(&site.edge.bounds().grown(60.0), here.sight.day).into_iter().any(|l| here.sight.facts.way_kinds.get(here.sight.ways.links[l].kind).is_some_and(|k| k.medium == Medium::Canal && k.wide_m < 16.0));
    let kind = |i: usize| -> VehicleWhat {
        if !at_sea { return if narrow { VehicleWhat::NarrowBoat } else { VehicleWhat::Barge }; }
        if boxes { return VehicleWhat::ContainerShip; }
        if load == Load::Liquid && year >= 1890 && i % 2 == 0 { return VehicleWhat::Tanker; }
        match (year, i % 3) { (..1900, 2) => VehicleWhat::Smack, (1900.., 2) if tonnes < 900.0 => VehicleWhat::Trawler, (..1870, _) => VehicleWhat::Sailer, (..1935, _) => VehicleWhat::Steamer, _ => VehicleWhat::MotorShip }
    };
    // A boat of sixteen tonnes lies there for as long as it takes to empty it.
    let many = (tonnes / if dug { 20.0 } else { 250.0 }).ceil().clamp(if tonnes > 0.0 { 1.0 } else { 0.0 }, 5.0) as usize;
    let mut from = 6.0;
    for i in 0..many {
        let ship = PieceWhat::Vehicle(Vehicle { what: kind(i), decade: decade(year - 10), load });
        let [wide, whole] = takes(b, &ship);
        if from + whole > long + whole * 0.4 { break; }
        let at = quay[0].toward(quay[1], (from + whole / 2.0) / long).step(out, wide / 2.0 + 1.5);
        from += whole + 10.0;
        let along = toward(quay[0], quay[1]);
        // Water under it from end to end, or it stays away.
        let floats = [-0.45, 0.0, 0.45].iter().all(|t| { let s = at.step(along, whole * t); land.under(s).is_some_and(|u| u.wet != Wet::Dry) });
        if !floats && !dug { continue; }
        let turned = luck(site.key, "which way she lies").nth(i as i64).happens(0.5);
        Item::new(ship, at, along + if turned { maths::PI } else { 0.0 }, of).turn(4 + i as u8 % 4).level(water).put(b);
    }
    // Large ships are pulled to their berths.
    if at_sea && year >= 1855 && tonnes > 700.0 {
        let tug = PieceWhat::Vehicle(Vehicle { what: VehicleWhat::Tug, decade: decade(year - 12), load: Load::Empty });
        let [_, l] = takes(b, &tug);
        let along = toward(quay[0], quay[1]);
        let at = quay[0].toward(quay[1], luck(site.key, "where the tug lies").between(0.2, 0.8)).step(out, 75.0);
        if [-0.5, 0.0, 0.5].iter().all(|t| land.under(at.step(along, l * t)).is_some_and(|u| u.wet != Wet::Dry)) { Item::new(tug, at, along, of).turn(1).level(water).put(b); }
    }
}
