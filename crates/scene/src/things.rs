//! Whatever people have built, and whatever moves (design pages 16 and 17).
//!
//! | | |
//! |---|---|
//! | `places` | which spot each house of the books has, near by and from afar |
//! | `streets`, `houses` | a street with its paving, yards and gardens; each house |
//! | `works`, `steps`, `yard` | a works laid out along the way of its goods; what each plant is made of; finding room |
//! | `mines`, `ruins` | shafts, wells, pits in steps, tips; and what is left of them |
//! | `farms`, `public`, `stations` | farmsteads; churches, schools, markets, parks, dams; stations and harbours |
//! | `ways`, `course`, `bridges` | roads, rails and canals on the ground, in it and over it |
//! | `traffic`, `people`, `scaffolds` | what goes along the ways; who walks about; what is going up |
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

mod around;
mod bridges;
mod course;
mod farms;
mod given;
mod houses;
mod index;
mod inks;
mod mines;
mod people;
mod places;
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
pub(crate) use people::dress;
pub(crate) use places::larger;

use crate::Lit;
use crate::inner::Bench;
use base::geo::Bounds;
use base::*;
use index::Here;
use land::SiteUse;
use record::Sight;

pub(crate) fn put_up(bench: &mut Bench) {
    let sight = bench.sight;
    let here = Here::of(sight, &bench.bounds);
    let b = bench;
    if from_very_far(&b.bounds) {
        // A house is less than a dot here, and a farm no more. Towns, ways and works are left.
        streets::from_very_far(b, &here);
        return ways::put(b, &here);
    }
    ruins::put(b, &here);
    rivers::put(b, &here);
    farms::put(b, &here);
    streets::put(b, &here);
    public::markets(b, &here);
    for id in sight.land.sites_in(&b.bounds, sight.day) {
        let site = &sight.land.sites[id];
        let (first, smoke) = (b.placed.len(), b.smoke.len());
        match site.what {
            SiteUse::Works => works::put(b, &here, id, site),
            SiteUse::Mine | SiteUse::Pit | SiteUse::Tip => mines::put(b, &here, id, site),
            SiteUse::Public(build) => public::put(b, &here, id, site, build),
            SiteUse::Farm => farms::site(b, &here, id, site),
            SiteUse::Station => stations::put(b, &here, id, site),
            SiteUse::Harbour => stations::harbour(b, &here, id, site),
            SiteUse::Park => public::park(b, &here, id, site),
            SiteUse::Reservoir => public::dam(b, &here, id, site),
            // Its rails or its tar are drawn from the way itself.
            SiteUse::Way(_) => {}
        }
        works::from_afar(b, first, smoke, site.edge.middle());
    }
    ways::put(b, &here);
    ways::being_built(b, &here);
    bridges::wires(b, &here);
    traffic::put(b, &here);
    let lights = lights(&here, &b.bounds);
    let from = b.from;
    for p in &mut b.placed { p.lit = lit_at(&lights, Spot::from_m(from[0] + p.at[0] as f64, from[1] - p.at[2] as f64)); }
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
    let mut n = Number(0x9e37_79b9_7f4a_7c15);
    n.add(here.year);
    towns(&here, bounds, &mut n);
    for (_, round, lit) in lights(&here, bounds) { n.put(round.to_bits() ^ lit as u64); }
    streets_of(&here, bounds, &mut n);
    sites(&here, bounds, &mut n);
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
    n.put(f.cars.to_bits() as u64);
    n.put(f.piped.to_bits() as u64);
    n.put(f.paving as u64 | (f.wall as u64) << 8 | (f.slates as u64) << 16 | (f.lamp.map_or(0, |l| l as u64 + 1)) << 24);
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
        for h in &s.houses {
            n.put(h.build.0 as u64 | (h.count as u64) << 32);
            n.add(h.built);
            n.put(h.storeys as u64 | (h.material.map_or(0, |m| m.0 as u64 + 1)) << 8);
            n.share(h.empty as f32 / h.count.max(1) as f32);
            if h.empty > 0 { n.share(h.worn[1] as f32 / 1000.0); }
        }
        for f in &s.fallen { n.put(f.build.0 as u64 | (f.count as u64) << 32); }
        for p in here.ix.rising_in.get(&id).into_iter().flatten() { project(here, *p, n); }
        if let Some(f) = here.face(s.town) { n.put(f.shops.get(&id).copied().unwrap_or(0) as u64); }
    }
}

fn project(here: &Here, id: ProjectId, n: &mut Number) {
    let p = &here.sight.board.projects[id];
    n.id(id);
    n.add(p.ready.year());
    n.put(seen::done(p.share_done).to_bits() as u64 | (p.state as u64) << 32);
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
        for w in here.ix.works_on.get(&id).into_iter().flatten() {
            let w = &sight.board.works[*w];
            n.put(w.state as u64 | (works::state_of(w, here.year) as u64) << 8 | (w.power as u64) << 16);
            for (build, year, size) in &w.parts {
                n.put(build.0 as u64 | (size.to_bits() as u64) << 32);
                n.add(*year as i32);
            }
            for m in &w.makes {
                n.put(m.recipe.0 as u64 | (m.sent as u64) << 32);
                n.steps(m.a_month as f64);
            }
            for (g, amount) in &w.heap {
                n.id(*g);
                n.steps(*amount as f64);
            }
            n.steps(w.hands as f64);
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
    for id in sight.ways.links_in(&bounds.grown(300.0), sight.day) {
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
    for p in &here.ix.rising_ways {
        if let board::ProjectWhat::Way { line, .. } = &sight.board.projects[*p].what {
            if line.line.bounds().grown(ways::REACH_M).meets(bounds) { project(here, *p, n); }
        }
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
        for ha in farms::worked_ha(t) { n.put(ha.to_bits()); }
        n.add(farms::first_worked(t));
        n.steps(line.hands as f64);
        n.share(line.machines);
        for h in &line.herds { n.steps(h.1 as f64); }
        if let Some(m) = line.market { a_face(here, m, n); }
    }
}
