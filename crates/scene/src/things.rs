//! Whatever people have built, and whatever moves (design pages 16 and 17).
//!
//! | | |
//! |---|---|
//! | `places`, `afar` | which spot each house of the books has; a town as one sees it from afar |
//! | `streets`, `houses` | a street with its paving, yards and gardens; each house |
//! | `works`, `steps`, `yard` | a works laid out along the way of its goods; what each plant is made of; finding room |
//! | `mines`, `ruins` | shafts, wells, pits in steps, tips; and what is left of them |
//! | `farms`, `public`, `play`, `stations` | farmsteads; churches, schools, markets, parks, dams; playing fields; stations and harbours |
//! | `ways`, `course`, `bridges` | roads, rails and canals on the ground, in it and over it |
//! | `overhead`, `junctions` | masts and wires over an electric line; where a motorway ends and one gets on to it |
//! | `traffic`, `people`, `scaffolds` | what goes along the ways; who walks about; what is going up |
//! | `errands` | a shift at its gate, porters on a quay, builders, children on the way to school |
//! | `around`, `index`, `seen` | what stands near a place; a sight looked up once; figures in steps |
//! | `put`, `inks`, `given` | standing a piece; what stuff looks like; by how much all of it exaggerates |
//!
//! # Three rules that all of them keep
//!
//! 1. **Nothing overlaps.** Works, yards and stations have outlines, and the land lets no two
//!    of them share ground. Houses, farms, pylons and all else ask [`around::Around`] first,
//!    and whatever was there first keeps its place.
//! 2. **A patch is only a way to load the picture.** Everything is worked out for a whole
//!    street, yard or way, from its own key and never from the patch, and each patch puts up
//!    those pieces whose own spot lies in it. So a street that two patches share comes out
//!    the same in both.
//! 3. **Only what [`changed`] counts may decide anything here.** Figures that move every day
//!    are taken in steps (`seen`), and so is the year. Whoever adds a rule that reads one
//!    more figure adds it to [`changed`] as well.
//!
//! In [`Bench::taken`] and wherever two outlines share ground the later one lies on top, so
//! yards come first, then streets, then rails, then roads.

mod afar;
mod around;
mod bridges;
mod course;
mod fords;
mod errands;
mod farms;
mod given;
mod houses;
mod index;
mod inks;
mod junctions;
mod mines;
mod overhead;
mod people;
mod places;
mod play;
mod public;
mod quays;
mod put;
mod rivers;
mod ruins;
mod scaffolds;
mod seen;
mod stations;
mod steps;
mod streets;
mod traffic;
mod ways;
mod works;
mod yard;

pub use given::GIVENS;
pub(crate) use afar::larger;
pub(crate) use people::dress;

use crate::Lit;
use crate::inner::{Bench, Moved};
use base::geo::Bounds;
use base::*;
use index::Here;
use land::SiteUse;
use record::Sight;

pub(crate) fn put_up(bench: &mut Bench) {
    let sight = bench.sight;
    let here = Here::of(sight, &bench.bounds);
    let b = bench;
    // Towns that are seen from afar, and what of their yards is left.
    let afar = if b.size >= afar::FROM_SIZE { streets::seen_from_afar(b, &here) } else { Vec::new() };
    if from_very_far(&b.bounds) {
        // A house is less than a dot here, and a farm no more. Towns, ways and works are left.
        streets::from_afar(b, &here, &afar);
        yards_of(b, &here, &afar);
        return ways::put(b, &here);
    }
    ruins::put(b, &here);
    rivers::put(b, &here);
    if afar.is_empty() && b.size < afar::FROM_SIZE {
        farms::put(b, &here);
        streets::put(b, &here);
        public::markets(b, &here);
        for id in sight.land.sites_in(&b.bounds, sight.day) { yard(b, &here, id); }
    } else {
        streets::from_afar(b, &here, &afar);
        farms::put(b, &here);
        yards_of(b, &here, &afar);
        let larger = afar::larger(b.size);
        for id in sight.land.sites_in(&b.bounds.grown(300.0), sight.day) {
            if afar.iter().any(|(_, seen)| seen.yards.contains_key(&id)) { continue; }
            // One that lies by itself in the country grows where it is.
            let site = &sight.land.sites[id];
            let middle = site.edge.middle();
            if b.size > 4 && !matches!(here.looks(id), SiteUse::Pit | SiteUse::Tip | SiteUse::Reservoir) && site.edge.area_m2() < if b.size > 5 { 60_000.0 } else { 15_000.0 } { continue; }
            b.moved = Some(Moved { from: middle, apart: 1.0 + (larger - 1.0) * 0.55, larger });
            a_yard_from_afar(b, &here, id);
        }
        b.moved = None;
    }
    ways::put(b, &here);
    ways::being_built(b, &here);
    bridges::wires(b, &here);
    traffic::put(b, &here);
    errands::put(b, &here);
    let lights = lights(&here, &b.bounds);
    let from = b.from;
    for p in &mut b.placed { p.lit = lit_at(&lights, Spot::from_m(from[0] + p.at[0] as f64, from[1] - p.at[2] as f64)); }
}

/// Whatever stands on a piece of ground with an outline of its own.
fn yard(b: &mut Bench, here: &Here, id: SiteId) {
    let site = &here.sight.land.sites[id];
    // Ground that is only staked lies there as it did. No wall runs round it yet, and no pit is begun.
    if here.rise(id).is_some_and(|r| r.is_paper()) { return; }
    match here.looks(id) {
        SiteUse::Works => works::put(b, here, id, site),
        SiteUse::Mine | SiteUse::Pit | SiteUse::Tip => mines::put(b, here, id, site),
        SiteUse::Public(build) => public::put(b, here, id, site, build),
        SiteUse::Farm => farms::site(b, here, id, site),
        SiteUse::Station => stations::put(b, here, id, site),
        SiteUse::Harbour => stations::harbour(b, here, id, site),
        SiteUse::Park => public::park(b, here, id, site),
        SiteUse::Reservoir => public::dam(b, here, id, site),
        // Its rails or its tar are drawn from the way itself.
        SiteUse::Way(_) => {}
    }
}

/// The yards of towns that are seen from afar, where they are drawn.
fn yards_of(b: &mut Bench, here: &Here, all: &[(std::sync::Arc<places::Place>, std::sync::Arc<afar::Seen>)]) {
    for (_, seen) in all {
        for (id, m) in &seen.yards {
            let Some(m) = m else { continue };
            b.moved = Some(*m);
            a_yard_from_afar(b, here, *id);
        }
    }
    b.moved = None;
}

/// Pits, tips and dams are land and keep their ground, and so does what is drawn just as it lies.
fn a_yard_from_afar(b: &mut Bench, here: &Here, id: SiteId) {
    let Some(m) = b.moved else { return };
    let site = &here.sight.land.sites[id];
    let reach = Ring(site.edge.0.iter().map(|p| m.of(*p)).collect()).bounds().grown(60.0);
    if !reach.meets(&b.bounds) { return; }
    if matches!(here.looks(id), SiteUse::Pit | SiteUse::Tip | SiteUse::Reservoir | SiteUse::Mine | SiteUse::Harbour) {
        let (first, smoke) = (b.placed.len(), b.smoke.len());
        b.moved = None;
        yard(b, here, id);
        works::from_afar(b, first, smoke, afar::larger(b.size), 1.0);
        return;
    }
    let (first, smoke, ground) = (b.placed.len(), b.smoke.len(), b.taken.len());
    yard(b, here, id);
    if afar::storeys_of_business(here, id).is_some() {
        let taller = afar::taller(b.size);
        for p in &mut b.placed[first..] { p.size[1] *= taller; }
        b.taken.truncate(ground);
        return;
    }
    // Its ground goes with it. From higher up only what is green is told from the town round it.
    let green = |ink: crate::GroundInk| matches!(ink, crate::GroundInk::Grass | crate::GroundInk::Meadow | crate::GroundInk::Garden);
    let size = b.size;
    let rings: Vec<_> = b.taken.drain(ground..).filter(|(r, ink)| size <= 4 || (green(*ink) && r.area_m2() > 4000.0)).map(|(r, ink)| (Ring(r.0.iter().map(|p| m.of(*p)).collect()), ink)).collect();
    b.taken.extend(rings);
    works::from_afar(b, first, smoke, m.larger, m.larger);
}

/// Is this one of the largest patches, which are seen from a hundred kilometres and more?
fn from_very_far(bounds: &Bounds) -> bool { bounds.hi.x as i64 - bounds.lo.x as i64 > 5_000_000 }

/// What the towns round a patch have to see by: where each of them is, how far its houses
/// reach, and its light.
fn lights(here: &Here, bounds: &Bounds) -> Vec<(Spot, f64, Lit)> {
    let sight = here.sight;
    let near = bounds.grown(12_000.0);
    sight.board.towns_alive().filter(|(_, t)| near.holds(t.middle)).map(|(id, t)| {
        let lit = match here.face(id).and_then(|f| f.lamp) { None => Lit::Candles, Some(0) => Lit::Oil, Some(1) => Lit::Gas, Some(_) => Lit::Electric };
        (t.middle, 1.4 * maths::sqrt(seen::steps(t.built_m2 as f64) / maths::PI) + 60.0, lit)
    }).collect()
}

/// In a town one has what the town has. Pipes for gas end where the streets do; wires go on to
/// the farms, and so does the oil that the shops sell.
fn lit_at(lights: &[(Spot, f64, Lit)], at: Spot) -> Lit {
    let nearest = lights.iter().map(|l| (at.far(l.0) - l.1, l.2)).min_by(|a, b| a.0.total_cmp(&b.0));
    match nearest {
        None => Lit::Candles,
        Some((off, Lit::Gas)) if off > 0.0 => Lit::Oil,
        Some((_, lit)) => lit,
    }
}

/// One number for everything that [`put_up`] reads of a patch. Differs when anything there
/// has changed enough to be seen. A new day alone is no news: the day is the sight's own.
pub(crate) fn changed(sight: &Sight, bounds: &Bounds, _day: Day) -> u64 {
    let here = Here::of(sight, bounds);
    // From afar a town reaches into patches that it does not touch.
    let wide = if bounds.hi.x as i64 - bounds.lo.x as i64 > 300_000 { bounds.grown(afar::REACHES_M) } else { *bounds };
    let mut n = Number(0x9e37_79b9_7f4a_7c15);
    n.add(here.year);
    towns(&here, &wide, &mut n);
    for (_, round, lit) in lights(&here, bounds) { n.put(round.to_bits() ^ lit as u64); }
    streets_of(&here, &wide, &mut n);
    sites(&here, &wide, &mut n);
    links(&here, bounds, &mut n);
    farmland(&here, bounds, &mut n);
    rivers_of(&here, bounds, &mut n);
    n.0
}

struct Number(u64);
impl Number {
    fn put(&mut self, x: u64) { self.0 = (self.0 ^ x).wrapping_mul(0xff51_afd7_ed55_8ccd).rotate_left(29); }
    fn add(&mut self, x: i32) { self.put(x as i64 as u64); }
    fn id(&mut self, x: impl Id) { self.put(x.index() as u64 + 1); }
    /// A figure as the picture sees it.
    fn steps(&mut self, x: f64) { self.put(seen::steps(x).to_bits()); }
    fn share(&mut self, x: f32) { self.put(seen::share(x).to_bits() as u64); }
}

fn towns(here: &Here, bounds: &Bounds, n: &mut Number) {
    let sight = here.sight;
    let near = bounds.grown(60.0);
    for (id, t) in sight.board.towns.iter() {
        if !near.holds(t.middle) || t.gone.is_some_and(|g| g <= sight.day) || t.founded > sight.day { continue; }
        n.id(id);
        n.steps(t.built_m2 as f64);
        a_face(here, id, n);
    }
}

fn a_face(here: &Here, id: TownId, n: &mut Number) {
    let Some(f) = here.face(id) else { return };
    n.put(f.people as u64);
    n.put(f.cars.to_bits() as u64 | (f.coaches.to_bits() as u64) << 32);
    n.put(f.paving as u64 | (f.wall as u64) << 8 | (f.slates as u64) << 16 | (f.lamp.map_or(0, |l| l as u64 + 1)) << 24 | (f.runs as u64) << 40);
    n.put(f.shops.values().map(|s| *s as u64).sum());
}

fn streets_of(here: &Here, bounds: &Bounds, n: &mut Number) {
    let land = &here.sight.land;
    let mut town = None;
    for id in land.streets_in(&bounds.grown(260.0), here.sight.day) {
        let s = &land.streets[id];
        n.id(id);
        if town != Some(s.town) { a_face(here, s.town, n); }
        town = Some(s.town);
        n.share(s.built_m / s.front_m.max(1.0));
        n.put(here.ix.watered.contains(&id) as u64);
        for h in &s.houses {
            n.put(h.build.0 as u64 | (h.count as u64) << 32);
            n.add(h.built);
            n.put(h.storeys as u64 | (h.material.map_or(0, |m| m.0 as u64 + 1)) << 8);
        }
        for ((build, built, storeys), empty, worn) in houses::let_go(here, s) {
            n.put(build.0 as u64 | (built as u32 as u64) << 24 | (storeys as u64) << 56);
            n.put(empty.to_bits());
            n.put(worn.to_bits());
        }
        for f in &s.fallen { n.put(f.build.0 as u64 | (f.count as u64) << 32); }
        for (p, count) in here.ix.rising_in.get(&id).into_iter().flatten() {
            project(here, *p, n);
            n.put(*count as u64);
        }
        if let Some(f) = here.face(s.town) { n.put(f.shops.get(&id).copied().unwrap_or(0) as u64); }
    }
}

fn project(here: &Here, id: ProjectId, n: &mut Number) {
    let p = &here.sight.board.projects[id];
    n.id(id);
    n.add(p.ready.year());
    n.put(seen::done(p.share_done).to_bits() as u64 | (p.state as u64) << 32);
    n.steps(p.hands as f64);
}

fn sites(here: &Here, bounds: &Bounds, n: &mut Number) {
    let sight = here.sight;
    for id in sight.land.sites_in(bounds, sight.day) {
        let s = &sight.land.sites[id];
        if matches!(s.what, SiteUse::Way(_)) { continue; }
        n.id(id);
        n.put(s.edge.twice_area() as u64);
        n.put(s.level_m.to_bits() as u64);
        if let Some(t) = s.town { a_face(here, t, n); }
        for p in here.ix.rising_on.get(&id).into_iter().flatten() { project(here, *p, n); }
        if let Some(b) = here.ix.built_on.get(&id) { n.add(b.2); }
        if let Some(c) = (s.what == SiteUse::Pit).then(|| sight.board.commons.iter().find(|c| c.site == Some(id))).flatten() {
            n.steps(c.hole_m3 as f64);
            n.steps(c.tip_m3 as f64);
            if let Some(o) = sight.land.beds.get(c.bed).and_then(|l| sight.facts.ores.get(l.bed.ore)) { n.steps(here.ix.diggers.get(&(c.town, o.good)).copied().unwrap_or(0.0)); }
        }
        for (build, year, size) in here.ix.parts_on(&sight.board, id) {
            n.put(build.0 as u64 | (size.to_bits() as u64) << 32);
            n.add(*year as i32);
        }
        let stands = |w: &board::WorksLine| w.state as u64 | (works::state_of(w, here.year) as u64) << 8 | (w.power as u64) << 16;
        if let Some((w, _)) = here.ix.beside.get(&id) {
            let w = &sight.board.works[*w];
            n.put(stands(w));
            n.steps(mines::digging(w));
            n.share(w.busy);
            n.steps(w.depth_m as f64);
        }
        for w in here.ix.works_on.get(&id).into_iter().flatten() {
            let w = &sight.board.works[*w];
            n.put(stands(w));
            for m in &w.makes {
                n.put(m.recipe.0 as u64 | (m.sent as u64) << 32);
                n.steps(m.a_month.to_f64().0);
            }
            for (g, amount) in &w.heap {
                n.id(*g);
                n.steps(*amount as f64);
            }
            n.steps(w.hands as f64);
            n.steps(mines::digging(w));
            n.share(w.busy);
            n.steps(w.depth_m as f64);
        }
        // How much comes to a station or a quay decides how large it is drawn.
        if matches!(s.what, SiteUse::Station | SiteUse::Harbour) {
            for l in sight.ways.links_in(&s.edge.bounds().grown(60.0), sight.day) { passes(here, l, n); }
        }
    }
    for (id, around) in &here.ix.left {
        if around.meets(bounds) {
            n.id(*id);
            n.add((here.year - sight.land.sites[*id].gone.map_or(0, |g| g.year())) / 6);
        }
    }
}

/// Rivers over their banks, by hands of height, and walls beside them.
fn rivers_of(here: &Here, bounds: &Bounds, n: &mut Number) {
    let board = &here.sight.board;
    let near = bounds.grown(600.0);
    let meets = |r: ReachId| here.sight.land.reaches.get(r).is_some_and(|r| r.line.bounds().meets(&near));
    for f in board.floods.iter().filter(|f| f.over.is_none() && !f.held && f.rise_m > 0.05 && meets(f.reach)) {
        n.id(f.reach);
        n.put((f.rise_m * 5.0).round() as u64);
    }
    for w in board.walls.iter().filter(|w| meets(w.reach)) {
        n.id(w.reach);
        n.put(w.high_m.to_bits() as u64 ^ w.town.map_or(0, |t| t.0 as u64 + 1) << 32);
    }
}

fn passes(here: &Here, id: LinkId, n: &mut Number) {
    let l = &here.sight.ways.links[id];
    for t in l.tonnes.iter().chain(&l.people) { n.steps(*t as f64); }
    if let Some(by) = here.ix.carried(here.sight, id) {
        for t in by.iter().flatten() { n.put(t.to_bits() as u64); }
    }
}

fn links(here: &Here, bounds: &Bounds, n: &mut Number) {
    let sight = here.sight;
    let kinds = &sight.board.rates.by_kind;
    let near = bounds.grown(300.0);
    let found = sight.ways.links_in(&near, sight.day);
    for x in here.ix.junctions(here).marks(&near, &found) { n.put(x); }
    for id in found {
        let l = &sight.ways.links[id];
        n.id(id);
        n.put(l.kind.0 as u64 | (l.lanes as u64) << 32 | ((l.sound < ways::GROWN_OVER) as u64) << 40 | (l.toll.iter().any(|t| t.0 > 0) as u64) << 41);
        n.put(l.line.0.len() as u64);
        n.put(kinds.get(l.kind).map_or(0, |r| r.carrier as u64 + 1));
        passes(here, id, n);
    }
    for (day, id) in &here.ix.closed {
        if sight.ways.links[*id].line.bounds().grown(ways::REACH_M).meets(bounds) {
            n.id(*id);
            n.add(day.0);
        }
    }
    for (p, around) in &here.ix.rising_ways {
        // The houses of a street that it runs through make room for it, also those that stand further off.
        if around.grown(260.0).meets(bounds) { n.id(*p); }
        if around.grown(ways::REACH_M).meets(bounds) { project(here, *p, n); }
    }
}

fn farmland(here: &Here, bounds: &Bounds, n: &mut Number) {
    let sight = here.sight;
    let near = bounds.grown(130.0);
    let ring = Ring(vec![near.lo, Spot::new(near.hi.x, near.lo.y), near.hi, Spot::new(near.lo.x, near.hi.y)]);
    for id in sight.land.tracts_in(&ring) {
        let (t, Some(line)) = (&sight.land.tracts[id], sight.board.tracts.get(id)) else { continue };
        let many = farms::farms(t, line);
        if many == 0 { continue; }
        n.id(id);
        n.put(many as u64);
        for x in farms::houses_told(t) { n.put(x); }
        for ha in farms::worked_ha(t) { n.put(ha.to_bits()); }
        n.add(farms::first_worked(t));
        n.steps(line.hands as f64);
        n.share(line.machines);
        for h in &line.herds { n.steps(h.1 as f64); }
        if let Some(m) = line.market { a_face(here, m, n); }
    }
}
