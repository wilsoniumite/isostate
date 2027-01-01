//! A street: its paving, the plots along it with their yards and gardens, and the houses that
//! `places` has found room for.
//!
//! The ground of a street is what the books say it is: so wide between the walls, and plots so
//! deep on either side. All of it is drawn as the town's, so that no field comes up to a back
//! door, and whatever is not built on is somebody's yard or garden.

use super::around::Around;
use super::index::{Face, Here};
use super::places::{self, Place};
use super::afar::{self, Seen};
use super::put::*;
use super::{houses, inks, people, public, quays};
use crate::GroundInk;
use crate::inner::{Bench, Tree};
use base::geo::Bounds;
use base::*;
use board::Thing;
use kit::{Detail, FarmPart, FieldPart, PieceWhat, Public, Style, WayPart};
use land::{Street, StreetPlan};
use std::collections::BTreeMap;

pub(super) fn put(b: &mut Bench, here: &Here) {
    let land = &here.sight.land;
    // No house is seen from further off its street than this.
    let reach = b.bounds.grown(120.0);
    let found = here.places_in(&reach);
    let mut streets: Vec<StreetId> = Vec::new();
    for (ids, _) in &found { streets.extend(ids.iter().copied().filter(|s| { let s = &land.streets[*s]; s.line.bounds().grown((s.half_m + s.deep_m) as f64 + 10.0).meets(&b.bounds) })); }
    let all: Vec<_> = found.iter().map(|(ids, around)| places::place(here, ids, around)).collect();
    for id in &streets { ground(b, here, *id); }
    for p in &all { yards(b, here, p); }
    for p in &all { left_open(b, here, p); }
    for p in &all { stand(b, here, p, &reach); }
    // What is put down last lies on top: the paving of one street over the yards of another.
    let mut doors: BTreeMap<StreetId, [f64; 2]> = BTreeMap::new();
    for p in all.iter().flat_map(|p| &p.plots) {
        let half = p.body.front / 2.0;
        let d = doors.entry(p.street).or_insert([f64::MAX, f64::MIN]);
        *d = [d[0].min(p.along - half), d[1].max(p.along + half)];
    }
    // And where two streets share ground the better paved one, and the market place on all of them.
    let mut by_worth = streets.clone();
    by_worth.sort_by_cached_key(|id| { let s = &land.streets[*id]; (inks::worth(paving(here, s)), s.plan == StreetPlan::Market, *id) });
    for id in &by_worth { pave(b, *id, here, doors.get(id).copied()); }
    for id in &streets { if land.streets[*id].plan == StreetPlan::Quay { quays::put(b, here, *id); } }
    for id in &streets { front(b, here, *id); }
}

/// The houses of a place that a patch has to put up.
fn stand(b: &mut Bench, here: &Here, place: &Place, reach: &Bounds) {
    let mut today: BTreeMap<StreetId, (houses::Today, Option<std::sync::Arc<Face>>, usize)> = BTreeMap::new();
    // What stands in a yard is seen from near by only, and there it is asked what runs past.
    let near = (b.detail == Detail::Near).then(|| Around::of(here, &b.bounds.grown(20.0)));
    const ROOM_M: f64 = 1.5;
    for p in &place.plots {
        if !reach.holds(p.at) { continue; }
        let free = |at: Spot| near.as_ref().is_some_and(|n| n.is_free(here.sight, at, at, &|s| s.half_m + ROOM_M)) && !place.is_built(at, ROOM_M, p.key);
        let (t, face, lived_in) = today.entry(p.street).or_insert_with(|| {
            let face = here.face(here.sight.land.streets[p.street].town);
            (houses::Today::of(here, p.street, face.as_deref()), face, 0)
        });
        houses::put(b, here, face.as_deref(), t, p, &free);
        if p.rising.is_none() && !t.is_empty(p) { *lived_in += 1; }
    }
    if b.detail == Detail::Near { for (id, (_, _, n)) in today { people::in_the_street(b, here, id, n); } }
}

// ---------------------------------------------------------------- the ground

/// Where the water comes up to the plots of a town its people have built a wall: nobody leaves the
/// land that his house stands on to the waves.
fn front(b: &mut Bench, here: &Here, id: StreetId) {
    const BEYOND_M: f64 = 34.0;
    let s = &here.sight.land.streets[id];
    let Some(face) = here.face(s.town) else { return };
    // A village pulls its boats up the beach.
    if s.houses.is_empty() || here.sight.board.towns.get(s.town).is_none_or(|t| t.people < 1500 || !t.is_town()) || s.line.0.iter().all(|p| p.far(face.middle) > 6000.0) { return; }
    let reach = (s.half_m + s.deep_m) as f64 + BEYOND_M;
    let near = s.line.bounds().grown(reach);
    if !near.meets(&b.bounds) { return; }
    let long = s.line.length_m();
    let steps = (long / 25.0).ceil().max(1.0) as usize;
    let wet = |at: Spot| here.sight.land.under(at).is_none_or(|u| u.wet != land::Wet::Dry);
    let by_water = (0..=steps).filter_map(|k| s.line.at(long * k as f64 / steps as f64)).any(|(at, a)| [0.45, 0.7, 1.0].iter().any(|t| wet(at.step(a + QUARTER, reach * t)) || wet(at.step(a - QUARTER, reach * t))) || wet(at.step(a, reach)) || wet(at.step(a + maths::PI, reach)));
    if !by_water { return; }
    let ends = [s.line.at(0.0), s.line.at(long)].map(|e| e.unwrap_or((s.line.0[0], 0.0)));
    // A little beyond both of its ends as well.
    let mut line = s.line.clone();
    line.0.insert(0, ends[0].0.step(ends[0].1, -BEYOND_M));
    line.0.push(ends[1].0.step(ends[1].1, BEYOND_M));
    b.fronts.push(line.strip(2.0 * reach));
}

/// The strip on one side of a street, from so many metres off its middle to so many.
fn strip(line: &Line, side: f64, from: f64, to: f64) -> Ring {
    let p = &line.0;
    let n = p.len();
    if n < 2 { return Ring::default(); }
    // At a corner the strip is as wide as along the stretches on either side of it.
    let at = |i: usize, off: f64| {
        let (a, c) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
        let (before, after) = (if i > 0 { toward(a, p[i]) } else { toward(p[i], c) }, if i + 1 < n { toward(p[i], c) } else { toward(a, p[i]) });
        let half = super::put::off(after, before) / 2.0;
        p[i].step(before + half + side * QUARTER, off / maths::cos(half).max(0.6))
    };
    let mut ring: Vec<Spot> = (0..n).map(|i| at(i, from)).collect();
    ring.extend((0..n).rev().map(|i| at(i, to)));
    if side < 0.0 { ring.reverse(); }
    // An outline turns left.
    let ring = Ring(ring);
    if ring.twice_area() < 0 { Ring(ring.0.into_iter().rev().collect()) } else { ring }
}

/// Share of the front of a street that has houses, as drawn, or a house of business, a church or a
/// school with ground of its own.
fn built(here: &Here, s: &Street) -> f64 {
    let sight = here.sight;
    let near = s.line.bounds().grown(s.half_m as f64 + 4.0);
    let yards: f64 = sight.land.sites_in(&near, sight.day).into_iter().map(|id| &sight.land.sites[id])
        .filter(|y| !matches!(y.what, land::SiteUse::Way(_) | land::SiteUse::Park) && s.line.nearest_within(y.gate, s.half_m as f64 + 4.0).is_some())
        .map(|y| maths::sqrt(y.edge.area_m2()))
        .sum();
    let front: f64 = yards + s.houses.iter().filter_map(|h| Some(land::plot_of(here.sight.facts.builds.get(h.build)?).front_m * h.count as f64)).sum::<f64>();
    front / (s.line.length_m() * s.plan.sides() as f64).max(1.0)
}

/// Is this street so closely built that nobody has room for cabbages?
fn is_close(here: &Here, s: &Street) -> bool { matches!(s.plan, StreetPlan::Market | StreetPlan::Quay) || (built(here, s) > 0.75 && s.deep_m < 34.0) || built(here, s) > 1.15 }

fn ground(b: &mut Bench, here: &Here, id: StreetId) {
    let s = &here.sight.land.streets[id];
    if s.houses.is_empty() && s.fallen.is_empty() && !here.ix.rising_in.contains_key(&id) { return; }
    let close = is_close(here, s);
    // From afar the paths and yards among the gardens are in one colour with them.
    let afar = b.size >= afar::FROM_SIZE && here.sight.board.towns.get(s.town).is_some_and(|t| t.is_town());
    let ink = if close { GroundInk::Yard } else if afar { GroundInk::TownGreen } else { GroundInk::Meadow };
    let deep = s.deep_m as f64;
    let sides: &[f64] = if s.plan == StreetPlan::Quay { &[places::dry_side(here, &s.line)] } else { &[1.0, -1.0] };
    for side in sides {
        let ring = strip(&s.line, *side, s.half_m as f64 - 0.5, s.half_m as f64 + deep);
        if ring.0.len() >= 3 && ring.bounds().meets(&b.bounds) { b.taken.push((ring, ink)); }
    }
}

/// How far the crown of a garden tree reaches from its trunk, beside its height.
const CROWN: f64 = 0.3;

/// Yards and gardens from the paving to the end of the plots.
fn yards(b: &mut Bench, here: &Here, place: &Place) {
    let near = b.bounds.grown(90.0);
    let mut close: BTreeMap<StreetId, bool> = BTreeMap::new();
    for p in &place.plots {
        if !near.holds(p.at) { continue; }
        let close = *close.entry(p.street).or_insert_with(|| is_close(here, &here.sight.land.streets[p.street]));
        let f = p.frame();
        let half = p.body.front / 2.0;
        let own = luck(p.key, "what is behind the house");
        let lay = |b: &mut Bench, u0: f64, u1: f64, from: f64, to: f64, ink: GroundInk| {
            let (v0, v1) = (p.side * from, p.side * to);
            b.taken.push((f.ring(Oblong { u0, u1, v0: v0.min(v1), v1: v0.max(v1) }), ink));
        };
        if p.fell.is_some() {
            // Grass comes back over the yard before the walls are gone.
            lay(b, -half, half, 0.0, p.deep, GroundInk::Meadow);
            continue;
        }
        if p.behind > 0.0 {
            let g = p.ground();
            b.taken.push((f.ring(Oblong { u0: g.u0 - 1.2, u1: g.u1 + 1.2, v0: g.v0 - 1.2, v1: g.v1 + 1.2 }), GroundInk::Yard));
            continue;
        }
        let open = p.deep - p.body.reach;
        let gardened = matches!(p.body.style, Style::Cottage | Style::Villa | Style::Pair | Style::Detached | Style::Bungalow | Style::Farmhouse | Style::SteepNorth | Style::Estate | Style::Cabin | Style::Sod | Style::RaisedDeepEaves);
        // Flats by themselves stand in a lawn that nobody digs.
        let lawn = matches!(p.body.style, Style::LowFlats | Style::Slab | Style::Tower | Style::BalconyFlats | Style::SteppedFlats);
        // The house and the trodden ground about it.
        lay(b, -half, half, 0.0, p.body.back, if (gardened || lawn) && p.body.back > 2.0 { GroundInk::Grass } else { GroundInk::Yard });
        lay(b, -half, half, p.body.back, p.body.reach + 2.5f64.min(open.max(0.0)), if lawn { GroundInk::Grass } else { GroundInk::Yard });
        if open < 5.0 { continue; }
        // Behind it a garden, or in town as often a paved yard.
        let green = lawn || own.why("a garden").happens(if gardened { 0.9 } else if close { 0.4 } else { 0.7 });
        if !green {
            if !close { lay(b, -half, half, p.body.reach + 2.5, p.deep, GroundInk::Yard); }
            continue;
        }
        let dug = !lawn && own.why("cabbages").happens(if p.built < 1920 { 0.6 } else { 0.3 });
        lay(b, -half + 0.4, half - 0.4, p.body.reach + 2.5, p.deep - 0.4, if dug { GroundInk::Garden } else { GroundInk::Grass });
        // The drive to a garage, and room to turn before it.
        let face = here.face(here.sight.land.streets[p.street].town);
        let garage = houses::garage(b, here, face.as_deref(), p);
        if let Some(g) = &garage {
            // Up to its door, or past it as far as one has to go to turn in.
            let front = if g.aside { g.v + g.size[1] / 2.0 } else { g.v - g.size[1] / 2.0 };
            let ink = if here.year < 1955 { GroundInk::Gravel } else { GroundInk::Paving };
            lay(b, half - 4.6, half - 0.4, 0.0, front, ink);
            if !g.aside { lay(b, g.u - g.size[0] / 2.0, half - 0.4, front - 5.0, front, ink); }
        }
        // A tree or two at the end of it.
        let trees = own.why("trees").between(if lawn { 1.0 } else { 0.0 }, if lawn { 5.0 } else if gardened { 2.4 } else { 1.3 }) as i64;
        for k in 0..trees {
            let own = own.why("a tree").nth(k);
            let at = f.spot(own.why("along").between(-half * 0.7, half * 0.7), p.side * own.why("back").between(p.body.reach + 5.0, (p.deep - 1.0).max(p.body.reach + 5.5)));
            if let Some(g) = &garage { let [u, v] = f.uv(at); if (u - g.u).abs() < g.size[0] / 2.0 + 1.5 && (v.abs() - g.v).abs() < g.size[1] / 2.0 + 1.5 { continue; } }
            let tall_m = own.why("how tall").between(4.0, if gardened { 8.0 } else { 6.0 });
            // The house of the next street may stand there, and no crown grows through a roof.
            if place.is_built(at, CROWN * tall_m * LARGE, p.key) { continue; }
            b.trees.push(Tree { at, key: p.key.and(0x7ee).and(k as u64), tall_m, larger: 1.0 });
        }
    }
}

/// Ground in the middle of a block, or beside a street where nobody has built. Near the market it is
/// a court with a tree in it, and once people drive the cars stand there, on decks where there is
/// most to come for. Further out it is a green, or people from the rows without gardens dig it.
fn left_open(b: &mut Bench, here: &Here, place: &Place) {
    if place.open.is_empty() { return; }
    let near = b.bounds.grown(40.0);
    for o in &place.open {
        let middle = { let [u, v] = o.ground.middle(); o.frame.spot(u, v) };
        if !near.holds(middle) || b.tipped.iter().any(|h| h.overlaps(&o.frame.ring(o.ground))) { continue; }
        let Some(face) = here.face(here.sight.land.streets[o.street].town) else { continue };
        let own = luck(o.key, "what is made of open ground");
        let out = middle.far(place.reach.middle) / place.reach.round_m.max(1.0);
        let (wide, deep) = (o.ground.wide(), o.ground.deep());
        let of = Thing::Street(o.street);
        // How many come here by car, and do not live here.
        let drive = (face.cars as f64 * 2.2).min(1.0) * (1.0 - maths::ease(0.15, 0.6, out)).max(0.18);
        let parks = wide > 24.0 && own.why("do they park here").happens(drive * 0.85);
        if b.size >= afar::FROM_SIZE {
            // From afar it is a little green, with fewer trees and larger ones, or it is lost in the grey.
            let (least_m, a_tree_m2, larger) = match b.size { 3 => (0.0, 420.0, 1.3), 4 => (24.0, 900.0, 1.9), _ => (38.0, 4500.0, 3.1) };
            if wide < least_m || (parks && b.size > afar::FROM_SIZE) { continue; }
            b.taken.push((o.frame.ring(o.ground), if parks { GroundInk::Tar } else { GroundInk::TownGreen }));
            let trees = wide * deep / a_tree_m2;
            let many = if parks { 0 } else { trees as i64 + own.why("one more").happens(trees.fract()) as i64 };
            for k in 0..many {
                let own = own.why("a tree from afar").nth(k);
                let at = o.frame.spot(maths::lerp(o.ground.u0, o.ground.u1, own.why("along").between(0.1, 0.9)), maths::lerp(o.ground.v0, o.ground.v1, own.why("across").between(0.1, 0.9)));
                b.trees.push(Tree { at, key: o.key.and(0x7ee).and(k as u64), tall_m: own.why("how tall").between(6.0, 12.0), larger });
            }
            continue;
        }
        let inner = |by: f64| Oblong { u0: o.ground.u0 + by, u1: o.ground.u1 - by, v0: o.ground.v0 + by, v1: o.ground.v1 - by };
        let mut lay = |ground: Oblong, ink: GroundInk| b.taken.push((o.frame.ring(ground), ink));
        if parks {
            lay(o.ground, GroundInk::Tar);
            let decks = PieceWhat::Public(Public::CarPark);
            if wide > 45.0 && deep > 30.0 && out < 0.3 && here.year >= 1960 && own.why("on decks").happens(0.55) {
                Item::new(decks, middle, o.frame.angle - QUARTER, of).turn(turn_of(own)).put(b);
            } else if out > 0.3 && here.year >= 1954 && own.why("garages in rows").happens(0.6) && lock_ups(b, o, own, of) {
                // Whoever lives in a row or in a flat has his car behind the houses.
            } else {
                public::cars_in(b, here, o.frame, inner(1.0), (face.cars as f64 * 1.4).clamp(0.12, 0.85), None, o.key, of, usize::MAX);
            }
            continue;
        }
        let ripe = |k: i64| own.why("a tree").nth(k);
        let plant = |b: &mut Bench, u: f64, v: f64, k: i64, tall: [f64; 2]| b.trees.push(Tree { at: o.frame.spot(u, v), key: o.key.and(0x7ee).and(k as u64), tall_m: ripe(k).why("how tall").between(tall[0], tall[1]), larger: 1.0 });
        let digs = if here.year < 1800 { 0.35 } else if here.year < 1955 { 0.55 } else { 0.3 };
        if out < 0.22 && own.why("a court").happens(0.55) {
            // A paved court with a tree or two.
            lay(o.ground, GroundInk::Yard);
            if wide > 20.0 { lay(inner(wide.min(deep) * 0.32), GroundInk::Grass); }
            for k in 0..1 + (wide > 30.0) as i64 { plant(b, o.ground.middle()[0] + (k as f64 - 0.5 * (wide > 30.0) as i64 as f64) * wide * 0.3, o.ground.middle()[1], k, [6.0, 11.0]); }
        } else if wide > 22.0 && own.why("do they dig").happens(digs) {
            // Beds side by side, each somebody's, with a path along them.
            lay(o.ground, GroundInk::Meadow);
            const BED_M: f64 = 7.5;
            let beds = ((wide - 2.0) / BED_M).floor() as i64;
            for k in 0..beds {
                let u = o.ground.u0 + 1.0 + k as f64 * BED_M;
                for (v0, v1) in [(o.ground.v0 + 1.0, o.ground.middle()[1] - 1.0), (o.ground.middle()[1] + 1.0, o.ground.v1 - 1.0)] {
                    let own = own.why("a bed").nth(k * 2 + (v0 > o.ground.v0 + 2.0) as i64);
                    if own.why("lies fallow").happens(0.18) { continue; }
                    lay(Oblong { u0: u + 0.5, u1: u + BED_M - 0.5, v0, v1 }, if own.why("what grows there").happens(0.7) { GroundInk::Garden } else { GroundInk::Dirt });
                }
            }
            if here.year >= SHEDS_SINCE { on_the_beds(b, here, o, beds, BED_M, own, of); }
            for k in 0..2 { plant(b, o.ground.u0 + 1.5 + own.why("along").nth(k).unit() * (wide - 3.0), if k == 0 { o.ground.v0 + 1.0 } else { o.ground.v1 - 1.0 }, k, [3.5, 6.0]); }
        } else {
            // A green with trees round it.
            lay(o.ground, GroundInk::Grass);
            let round = 2.0 * (wide + deep);
            let many = (round / 21.0) as i64;
            for k in 0..many {
                let own = ripe(k);
                if own.why("was one planted").happens(0.3) { continue; }
                let m = round * (k as f64 + own.why("along").between(0.1, 0.9)) / many as f64;
                let (u, v) = if m < wide { (m, 2.0) } else if m < wide + deep { (wide - 2.0, m - wide) } else if m < 2.0 * wide + deep { (m - wide - deep, deep - 2.0) } else { (2.0, m - 2.0 * wide - deep) };
                plant(b, o.ground.u0 + u, o.ground.v0 + v, k, [6.0, 13.0]);
            }
        }
    }
}

/// From when on beds away from the house are let by the year, and people put up what they need there.
const SHEDS_SINCE: i32 = 1845;

/// Whoever rents a bed has a shed on it before long, with a barrel and a frame of glass, and poles for beans.
/// Two or three share one. They stand at the outer end, so that the path along the middle stays free.
fn on_the_beds(b: &mut Bench, here: &Here, o: &places::Open, beds: i64, bed_m: f64, own: Chance, of: Thing) {
    let (shed, beans) = (PieceWhat::Farm(FarmPart::PlotShed), PieceWhat::Field(FieldPart::Beans));
    let [_, shed_deep] = takes(b, &shed);
    let middle = o.ground.middle()[1];
    let half = o.ground.deep() / 2.0;
    if half < shed_deep + 6.0 { return; }
    for k in 0..beds {
        let u = o.ground.u0 + 1.0 + (k as f64 + 0.5) * bed_m;
        for side in [-1.0f64, 1.0] {
            let own = own.why("what stands on a bed").nth(k * 2 + (side > 0.0) as i64);
            let faces = o.frame.angle - side * QUARTER;
            if own.why("a shed").happens(0.42) { Item::new(shed.clone(), o.frame.spot(u + own.why("aside").between(-0.6, 0.6), middle + side * (half - 1.5 - shed_deep / 2.0)), faces, of).turn(turn_of(own)).put(b); }
            else if own.why("beans").happens(0.5) && half > 14.0 { Item::new(beans.clone(), o.frame.spot(u, middle + side * own.why("how far in").between(6.5, half - 6.5)), o.frame.angle, of).turn(turn_of(own)).put(b); }
        }
    }
    if b.detail == Detail::Near { people::about(b, o.frame.spot(o.ground.middle()[0], middle), 1.0, half * 0.6, (beds as usize / 3).clamp(1, 3), kit::PersonState::Digging, o.key, None, of); }
    let _ = here;
}

/// Garages in two rows with a yard between them, or in one along a fence. False if there is no room.
fn lock_ups(b: &mut Bench, o: &places::Open, own: Chance, of: Thing) -> bool {
    let what = PieceWhat::Farm(FarmPart::Garage { decade: 196 });
    let [wide, long] = takes(b, &what);
    let room = o.ground.wide() - 3.0;
    let many = (room / (wide + 0.1)).floor() as i64;
    // A car has to turn before them.
    const TURNS_M: f64 = 13.0;
    if many < 3 || o.ground.deep() < long + TURNS_M { return false; }
    let rows: &[f64] = if o.ground.deep() >= 2.0 * long + TURNS_M + 2.0 { &[-1.0, 1.0] } else { &[1.0] };
    let [u, v] = o.ground.middle();
    for side in rows {
        for i in 0..many {
            // They look at the yard, and whoever put up a row bought all its doors at once.
            let at = o.frame.spot(u + (i as f64 + 0.5 - many as f64 / 2.0) * (wide + 0.1), v + side * (o.ground.deep() / 2.0 - 1.0 - long / 2.0));
            Item::new(what.clone(), at, o.frame.angle - side * QUARTER, of).turn(turn_of(own.why("the paint of its doors"))).put(b);
        }
    }
    true
}

// ---------------------------------------------------------------- the paving

/// What a street is laid with.
fn paving(here: &Here, s: &Street) -> GroundInk {
    match (here.face(s.town).map_or(GroundInk::Dirt, |f| f.paving), s.plan) {
        // A back lane is mended last, and a market place is the first that is paved.
        (GroundInk::Paving, StreetPlan::Lane) => GroundInk::Gravel,
        (GroundInk::Dirt | GroundInk::Gravel, StreetPlan::Market | StreetPlan::Quay) => GroundInk::Paving,
        (ink, _) => ink,
    }
}

/// The part of a street that is paved: all of it as far as another street or a road goes on from its
/// end, and otherwise to the last door. Nobody lays a street into the grass.
fn paved(here: &Here, id: StreetId, doors: Option<[f64; 2]>) -> (Line, [bool; 2]) {
    let sight = here.sight;
    let s = &sight.land.streets[id];
    let long = s.line.length_m();
    let ends = [s.line.0[0], s.line.0[s.line.0.len() - 1]];
    let goes_on = ends.map(|end| {
        let near = Bounds::of(&[end]).grown(12.0);
        sight.land.streets_in(&near, sight.day).into_iter().filter(|o| *o != id).any(|o| { let o = &sight.land.streets[o]; o.line.nearest_within(end, o.half_m as f64 + 3.0).is_some() })
            || sight.ways.links_in(&near, sight.day).into_iter().any(|l| !sight.ways.is_natural(l) && sight.facts.way_kinds.get(sight.ways.links[l].kind).is_some_and(|k| k.medium == facts::Medium::Road) && sight.ways.links[l].line.nearest_within(end, 7.0).is_some())
    });
    if s.plan == StreetPlan::Market || goes_on == [true; 2] { return (s.line.clone(), goes_on); }
    // A works, a school or a church has its door on the street as well.
    let [mut from, mut to] = doors.unwrap_or([long * 0.4, long * 0.6]);
    for y in sight.land.sites_in(&s.line.bounds().grown(s.half_m as f64 + 5.0), sight.day) {
        let y = &sight.land.sites[y];
        if matches!(y.what, land::SiteUse::Way(_)) { continue; }
        if let Some((_, m, _)) = s.line.nearest_within(y.gate, s.half_m as f64 + 5.0) { (from, to) = (from.min(m - 8.0), to.max(m + 8.0)); }
    }
    const PAST_M: f64 = 2.0;
    let from = if goes_on[0] { 0.0 } else { (from - PAST_M).clamp(0.0, long) };
    let to = if goes_on[1] { long } else { (to + PAST_M).clamp(from, long) };
    (Line(super::around::part(&s.line, from, to)), goes_on)
}

fn pave(b: &mut Bench, id: StreetId, here: &Here, doors: Option<[f64; 2]>) {
    let s = &here.sight.land.streets[id];
    let ink = paving(here, s);
    // Nobody has gone along it for some years: grass between two rows of fallen walls.
    const GROWS_OVER: f64 = 8.0;
    let left = s.houses.is_empty() && !here.ix.rising_in.contains_key(&id) && !s.fallen.is_empty() && s.fallen.iter().all(|f| here.sight.day.years_since(f.fell) > GROWS_OVER);
    let ink = if left { GroundInk::DryGrass } else { ink };
    let half = s.half_m as f64;
    let (line, goes_on) = paved(here, id, doors);
    if line.0.len() < 2 { return; }
    let mut ring = line.strip(half * 2.0);
    if ring.0.len() < 3 || !ring.bounds().grown(half).meets(&b.bounds) { return; }
    // Round where another begins, so that no gap is left where two of them meet at an angle; and at
    // the end of a close, where cars turn. All of it is one outline: a round of its own would lie as a disc on a wider street.
    if b.detail != Detail::Far && s.plan != StreetPlan::Market {
        let n = line.0.len();
        let is_round = |k: usize| goes_on[k] || s.plan == StreetPlan::Close;
        // The outline goes along the right side and comes back along the left one, so it turns left round either end.
        let round = |end: Spot, from: f64| (1..5).map(move |k| end.step(from + maths::PI * k as f64 / 5.0, half));
        if is_round(0) { ring.0.extend(round(line.0[0], toward(line.0[0], line.0[1]) + QUARTER)); }
        if is_round(1) { ring.0.splice(n..n, round(line.0[n - 1], toward(line.0[n - 2], line.0[n - 1]) - QUARTER)); }
    }
    b.taken.push((ring, ink));
    if b.detail != Detail::Far { over_brooks(b, here, &line, half, ink); }
    // Lamps, each on its own side by turns.
    let Some(kind) = here.face(s.town).and_then(|f| f.lamp) else { return };
    if b.detail == Detail::Far || s.houses.is_empty() { return; }
    const APART_M: f64 = 35.0;
    // Only so far as the houses reach.
    let lit = s.line.length_m() * places::full(s).max(0.25);
    let mut m = APART_M / 2.0;
    let mut n = 0;
    while m < lit {
        if let Some((at, angle)) = s.line.at(m) {
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let at = at.step(angle + side * QUARTER, half - 0.6);
            Item::new(PieceWhat::Way(WayPart::Lamp { kind }), at, angle - side * QUARTER, Thing::Street(id)).put(b);
        }
        m += APART_M * 2.0;
        n += 1;
    }
}

/// Where a street comes to a brook this is led under it (`towns` lays streets over those and over no wider water): its paving
/// goes on from bank to bank, on two walls. Where a road runs along the street its bridge is the ways' own.
fn over_brooks(b: &mut Bench, here: &Here, line: &Line, half: f64, ink: GroundInk) {
    let (land, ways) = (&here.sight.land, &here.sight.ways);
    let courses = b.courses;
    let m = |s: Spot| { let (x, y) = s.m(); [x, y] };
    for c in courses.list.iter().filter(|c| land.reaches[c.reach].is_led_under()) {
        for w in line.0.windows(2) {
            for (k, r) in c.line.windows(2).enumerate() {
                let Some((t, u)) = where_crossed(m(w[0]), m(w[1]), r[0], r[1]) else { continue };
                let at = w[0].toward(w[1], t);
                if ways.links_in(&Bounds::of(&[at]).grown(half), here.sight.day).into_iter().any(|l| !ways.is_natural(l) && super::around::half_way(here.sight, l) > 0.0 && ways.links[l].line.nearest_within(at, half).is_some()) { continue; }
                // Where none of it is to be seen nothing is led under.
                let wide = c.half_at(k, u);
                if wide <= 0.0 { continue; }
                let along = toward(w[0], w[1]);
                // The more aslant it comes, the longer is the way over it from side to side.
                let turn = maths::atan2(r[1][1] - r[0][1], r[1][0] - r[0][0]) - along;
                let across = maths::sin(turn).abs().max(0.4);
                let long = (wide + 0.6 + half * maths::cos(turn).abs()) / across;
                let water = maths::lerp(c.level[k], c.level[k + 1], u) as f32;
                let f = Frame::new(at, along);
                let corners = [(-long, -half), (long, -half), (long, half), (-long, half)].map(|(u, v)| f.spot(u, v));
                if !touches(b, &corners) { continue; }
                let tract = tract_of(b, at);
                let top = corners.map(|s| at_level(b, s, (b.ground(s) + 0.05).max(water + 0.5)));
                face(&mut b.shaped, &top, ink, tract, glam::Vec3::Y);
                // At either end it goes down into the bank, in the same stuff, so that no edge shows across the street.
                for (p, q, out, ink) in [(0, 1, along - QUARTER, GroundInk::Masonry), (3, 2, along + QUARTER, GroundInk::Masonry), (1, 2, along, ink), (3, 0, along + maths::PI, ink)] {
                    let down = |p: [f32; 3]| [p[0], water - 0.4, p[2]];
                    face(&mut b.shaped, &[down(top[p]), down(top[q]), top[q], top[p]], ink, tract, glam::Vec3::new(maths::cos(out) as f32, 0.0, -maths::sin(out) as f32));
                }
            }
        }
    }
}

/// How far along each of two stretches they cross, 0 to 1, if they do.
fn where_crossed(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<(f64, f64)> {
    let (p, q, r) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]], [c[0] - a[0], c[1] - a[1]]);
    let det = p[0] * q[1] - p[1] * q[0];
    if det.abs() < 1.0e-9 { return None; }
    let (t, u) = ((r[0] * q[1] - r[1] * q[0]) / det, (r[0] * p[1] - r[1] * p[0]) / det);
    ((0.0..1.0).contains(&t) && (0.0..1.0).contains(&u)).then_some((t, u))
}

// ---------------------------------------------------------------- from afar

/// The places that a patch has to do with where towns are seen from afar, and what is seen of each.
pub(super) fn seen_from_afar(b: &Bench, here: &Here) -> Vec<(std::sync::Arc<Place>, std::sync::Arc<Seen>)> {
    let found = here.places_in(&b.bounds.grown(afar::REACHES_M + 200.0));
    let all = found.iter().map(|(ids, around)| places::place(here, ids, around));
    // From where a region is a hand wide no village is seen.
    all.filter(|p| b.size < 7 || p.reach.town.is_some()).map(|p| { let s = afar::of(here, &p, b.size); (p, s) }).collect()
}

/// Towns and villages as one ground each, with their main streets and their roofs.
pub(super) fn from_afar(b: &mut Bench, here: &Here, all: &[(std::sync::Arc<Place>, std::sync::Arc<Seen>)]) {
    let land = &here.sight.land;
    let size = b.size;
    for (place, seen) in all {
        let town = place.reach.town.is_some();
        for ring in &seen.ground {
            if !ring.bounds().grown(400.0).meets(&b.bounds) { continue; }
            b.towns.push(ring.clone());
            // A village lies in its gardens, and from higher up its few roofs are all of it. The grey
            // ground is the towns' alone.
            let ink = match (town, size) { (true, 3) => GroundInk::TownGreen, (true, _) => GroundInk::Town, (false, ..=4) => GroundInk::Meadow, _ => continue };
            if ring.bounds().meets(&b.bounds) { b.taken.push((ring.clone(), ink)); }
        }
        if size == 5 && town { let streets: std::collections::BTreeSet<StreetId> = place.plots.iter().map(|p| p.street).collect(); for id in streets { gardens(b, here, place, id); } }
        if town && size <= 5 { trees_from_afar(b, place); }
        if town && size <= 5 { left_open(b, here, place); }
        if size <= 4 {
            let streets: std::collections::BTreeSet<StreetId> = place.plots.iter().map(|p| p.street).collect();
            // The first size from afar still has the ground as it is from near by, so that no line is
            // seen through a town where the two meet.
            for id in &streets { if size == 3 { ground(b, here, *id) } else { gardens(b, here, place, *id) } }
            for id in streets {
                let s = &land.streets[id];
                // From higher up only the roads through a town are told from its lanes.
                if size > 3 && !matches!(s.plan, StreetPlan::OldRoad | StreetPlan::Market | StreetPlan::Quay) { continue; }
                let ring = s.line.strip(2.0 * (s.half_m as f64).max(if size > 3 { 7.0 } else { 0.0 }));
                if ring.0.len() >= 3 && ring.bounds().meets(&b.bounds) { b.taken.push((ring, paving(here, s))); }
            }
        }
        let mut faces: BTreeMap<TownId, Option<std::sync::Arc<Face>>> = BTreeMap::new();
        for block in &seen.blocks {
            if !b.mine(block.at) { continue; }
            let p = &place.plots[block.plot as usize];
            let of = land.streets[p.street].town;
            let face = faces.entry(of).or_insert_with(|| here.face(of)).clone();
            houses::from_afar(b, here, face.as_deref(), p, block, afar::larger(size));
        }
    }
}

/// Where a street has gardens behind its houses one sees green between the roofs.
fn gardens(b: &mut Bench, here: &Here, place: &Place, id: StreetId) {
    let s = &here.sight.land.streets[id];
    if s.deep_m < 17.0 || is_close(here, s) { return; }
    if !s.line.bounds().grown((s.half_m + s.deep_m) as f64 * 2.0).meets(&b.bounds) { return; }
    let (from, to) = (s.half_m as f64 + s.deep_m as f64 * 0.5, (s.half_m + s.deep_m) as f64);
    let sides: &[f64] = if s.plan == StreetPlan::Quay { &[places::dry_side(here, &s.line)] } else { &[1.0, -1.0] };
    for side in sides {
        let ring = strip(&s.line, *side, from, to);
        if ring.0.len() >= 3 && ring.bounds().meets(&b.bounds) { b.taken.push((ring, if place.reach.town.is_some() { GroundInk::TownGreen } else { GroundInk::Meadow })); }
    }
}

/// Trees behind the houses, fewer of them and larger: without them a town would turn from green to
/// red along the line where it begins to be seen from afar.
fn trees_from_afar(b: &mut Bench, place: &Place) {
    let (share, larger) = match b.size { 3 => (0.3, 1.3), 4 => (0.17, 1.9), _ => (0.05, 3.2) };
    for p in &place.plots {
        let own = luck(p.key, "what is behind the house");
        if p.behind > 0.0 || p.deep - p.body.reach < 3.0 || !own.why("a tree from afar").happens(share) { continue; }
        let at = p.frame().spot(own.why("along").between(-0.4, 0.4) * p.body.front, p.side * (p.deep - 1.0));
        if !b.mine(at) { continue; }
        b.trees.push(Tree { at, key: p.key.and(0x7ee), tall_m: own.why("how tall").between(4.0, 8.0), larger });
    }
}
