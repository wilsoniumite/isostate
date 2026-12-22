//! Filling a street with the houses that the books count in it.
//!
//! The books say how many houses of which kind, year and height stand in a street. Where
//! each of them stands is decided here, by these rules:
//!
//! * **The oldest choose first.** Every row has a place it would like best, drawn from its
//!   own name, and takes the nearest one that is free. So a new row never moves an old one,
//!   and a street looks the same after ten years but for what was built in them.
//! * **Rows are rows.** Terraces are put up by the dozen, wall to wall; a villa stands alone.
//! * **A street fills from its beginning,** which is where it leaves an older one, and
//!   straggles towards its end.
//! * **Nobody builds on what was there:** roads, rails, yards, water, the paving of any
//!   street, and the houses of an older street. The older street has the corner.
//! * What finds no room at the front stands behind, in a court, as it did.

use super::around::{Around, Runs, Strip, half_street};
use super::houses::{self, Body, Plot, body, drawn, homes_in, joins};
use super::index::{Face, Here};
use super::put::*;
use super::{people, seen};
use crate::GroundInk;
use crate::inner::Bench;
use base::*;
use board::{ProjectWhat, Thing};
use kit::{Detail, PieceWhat, WayPart};
use land::StreetPlan;
use std::collections::BTreeMap;

/// Metres from one look along the frontage to the next.
const LOOK_M: f64 = 3.0;
/// Rows of houses one behind the other: the front, and two courts.
const ROWS: usize = 3;
/// A yard between a house and the court behind it.
const COURT_M: f64 = 6.0;
/// Kept free round the cross in the middle of a town.
pub(super) const MARKET_M: f64 = 24.0;

/// Houses that were built together.
struct Group { key: Key, build: BuildId, material: Option<MaterialId>, built: i32, storeys: u8, count: u32, empty: u32, rising: Option<f32> }

pub(super) fn put(b: &mut Bench, here: &Here) {
    let land = &here.sight.land;
    // No house stands further from its street than this.
    const DEEPEST_M: f64 = 260.0;
    let ids = land.streets_in(&b.bounds.grown(DEEPEST_M), here.sight.day);
    for id in &ids {
        let id = *id;
        let s = &land.streets[id];
        if s.line.0.len() < 2 { continue; }
        let face = here.face(s.town);
        let around = surroundings(here, id, face.as_deref());
        let plots = lay(here, id, &around, face.as_deref(), b.detail);
        gardens(b, here, id, &around, &plots);
        for p in &plots { houses::put(b, here, face.as_deref(), id, p); }
        if b.detail == Detail::Near { people::in_the_street(b, here, id, plots.iter().filter(|p| !p.empty && p.rising.is_none()).count()); }
    }
    // What is put down last lies on top: the paving of one street over the yards of another.
    for id in ids {
        let s = &land.streets[id];
        if s.line.0.len() >= 2 { pave(b, id, here, here.face(s.town).as_deref()); }
    }
}

/// Towns as patches of roof, half as large again as the ground they cover, or a small one would
/// be lost among the fields.
pub(super) fn from_very_far(b: &mut Bench, here: &Here) {
    const LARGER_TOWNS: f64 = 1.5;
    for (_, t) in here.sight.board.towns_alive() {
        let round = maths::sqrt(seen::steps(t.built_m2.max(20_000) as f64) / maths::PI) * LARGER_TOWNS;
        if !b.bounds.grown(round * 1.4).holds(t.middle) { continue; }
        let own = luck(t.key, "its outline from afar");
        let corners = 9;
        let ring = Ring((0..corners).map(|k| t.middle.step(maths::TAU * k as f64 / corners as f64, round * own.nth(k).between(0.7, 1.3))).collect());
        b.taken.push((ring, GroundInk::Roofs));
    }
}

fn surroundings(here: &Here, id: StreetId, face: Option<&Face>) -> Around {
    let s = &here.sight.land.streets[id];
    let (half, deep) = here.front(id);
    let mut around = Around::of(here, &s.line.bounds().grown(half + deep * ROWS as f64 + 40.0));
    if let Some(f) = face { around.keep_open(f.middle, MARKET_M); }
    around
}

// ---------------------------------------------------------------- the paving

fn pave(b: &mut Bench, id: StreetId, here: &Here, face: Option<&Face>) {
    let s = &here.sight.land.streets[id];
    let ink = match (face.map_or(GroundInk::Dirt, |f| f.paving), s.plan) {
        // A back lane is mended last.
        (GroundInk::Paving, StreetPlan::Lane) => GroundInk::Gravel,
        (ink, _) => ink,
    };
    let ring = s.line.strip(half_street(s.plan) * 2.0);
    if ring.0.len() < 3 || !ring.bounds().meets(&b.bounds) { return; }
    b.taken.push((ring, ink));
    // Lamps, each on its own side by turns.
    let Some(kind) = face.and_then(|f| f.lamp) else { return };
    if b.detail == Detail::Far || s.houses.is_empty() { return; }
    const APART_M: f64 = 35.0;
    let long = s.line.length_m();
    // Only so far as the houses reach.
    let lit = long * seen::share(s.built_m / s.front_m.max(1.0)).max(0.25) as f64;
    let mut m = APART_M / 2.0;
    let mut n = 0;
    while m < lit {
        if let Some((at, angle)) = s.line.at(m) {
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let at = at.step(angle + side * QUARTER, half_street(s.plan) - 0.6);
            Item::new(PieceWhat::Way(WayPart::Lamp { kind }), at, angle - side * QUARTER, Thing::Street(id)).put(b);
        }
        m += APART_M * 2.0;
        n += 1;
    }
}

// ---------------------------------------------------------------- finding places

/// The same free stretches for every group whose houses are as deep.
type Open = Vec<(f64, f64)>;

struct Street<'a> {
    here: &'a Here<'a>,
    around: &'a Around,
    line: &'a Line,
    long: f64,
    half: f64,
    laid: Day,
    id: StreetId,
    /// Links that run along it, whose paving is the street's own.
    along: Vec<LinkId>,
    /// Rows behind the front stand this much further back, each.
    court: f64,
    sides: Vec<f64>,
    open: BTreeMap<(usize, usize, u32), Open>,
    /// Taken by houses, by side and row.
    used: [[Open; ROWS]; 2],
}

fn lay(here: &Here, id: StreetId, around: &Around, face: Option<&Face>, detail: Detail) -> Vec<Plot> {
    let s = &here.sight.land.streets[id];
    let all = &*here.sight.facts;
    let groups = groups(here, id);
    if groups.is_empty() { return Vec::new(); }
    let long = s.line.length_m();
    let (half, deep) = here.front(id);
    // On a quay the houses stand on the side away from the water.
    let sides = if s.plan == StreetPlan::Quay { vec![dry_side(here, &s.line)] } else { vec![1.0, -1.0] };
    let mut st = Street {
        here,
        around,
        line: &s.line,
        long,
        half,
        laid: s.laid,
        id,
        along: along(here, around, &s.line, half),
        court: deep + COURT_M,
        sides,
        open: BTreeMap::new(),
        used: Default::default(),
    };
    // A street on cheap ground straggles; one that is nearly full has no beginning.
    let full = groups.iter().map(|g| { let b = body(all, g.build); drawn(g.count, homes_in(b.style)) as f64 * b.front }).sum::<f64>() / (long * st.sides.len() as f64).max(1.0);
    let leans = if full > 0.75 { 1.0 } else { 1.7 };

    let mut plots = Vec::new();
    for g in &groups {
        let shape = body(all, g.build);
        let mut left = drawn(g.count, homes_in(shape.style));
        let empty = seen::share(g.empty as f32 / g.count.max(1) as f32) as f64;
        let (mut run, mut number) = (0i64, 0u64);
        while left > 0 && run < 400 {
            let luck = luck(g.key, "a row of it").nth(run);
            let wanted = if joins(shape.style) && shape.style != kit::Style::CourtBlock { 3 + luck.why("how many wall to wall").below(8) as u32 } else { 1 };
            let mut n = wanted.min(left);
            let best = long * maths::pow(luck.why("how far along").unit(), leans);
            let first_side = luck.why("which side").below(st.sides.len() as u64) as usize;
            let found = loop {
                if let Some(f) = st.place(first_side, best, n, &shape) { break Some(f); }
                if n == 1 { break None; }
                n = n.div_ceil(2).min(n - 1);
            };
            // Not even one more of them has room anywhere along the street.
            let Some((side, row, from)) = found else { break };
            left -= n;
            run += 1;
            // From afar a row is one long house.
            let (pieces, each) = if detail == Detail::Far && joins(shape.style) { (1, n) } else { (n, 1) };
            for k in 0..pieces {
                let m = from + shape.front * each as f64 * (k as f64 + 0.5);
                let Some((at, angle)) = s.line.at(m) else { continue };
                let key = g.key.and(number);
                number += each as u64;
                let turn = st.sides[side];
                plots.push(Plot {
                    key,
                    row: g.key,
                    build: g.build,
                    material: g.material,
                    built: g.built,
                    storeys: g.storeys,
                    body: shape,
                    at: at.step(angle + turn * QUARTER, half),
                    angle,
                    side: turn,
                    behind: row as f64 * st.court,
                    joined: [joins(shape.style) && k > 0, joins(shape.style) && k + 1 < pieces],
                    many: each,
                    empty: super::put::luck(key, "nobody lives there").unit() < empty,
                    shop: false,
                    rising: g.rising,
                });
            }
        }
    }
    if let Some(f) = face { open_shops(here, id, f, &mut plots); }
    plots
}

/// The rows of the books put together: who owns a house does not show.
fn groups(here: &Here, id: StreetId) -> Vec<Group> {
    let s = &here.sight.land.streets[id];
    let key = |build: BuildId, built: i32, storeys: u8| s.key.and(here.sight.facts.builds[build].key.0).and(built as i64 as u64).and(storeys as u64);
    let mut out: Vec<Group> = Vec::new();
    for h in s.houses.iter().filter(|h| h.count > 0) {
        match out.iter_mut().find(|g| g.build == h.build && g.built == h.built && g.storeys == h.storeys) {
            Some(g) => (g.count, g.empty) = (g.count + h.count, g.empty + h.empty),
            None => out.push(Group { key: key(h.build, h.built, h.storeys), build: h.build, material: h.material, built: h.built, storeys: h.storeys, count: h.count, empty: h.empty, rising: None }),
        }
    }
    for p in here.ix.rising_in.get(&id).into_iter().flatten() {
        let p = &here.sight.board.projects[*p];
        let ProjectWhat::Homes { build, count, storeys, .. } = &p.what else { continue };
        let built = p.ready.year();
        // The same material as its youngest neighbours, until the books say.
        let material = s.houses.iter().max_by_key(|h| h.built).and_then(|h| h.material);
        out.push(Group { key: key(*build, built, *storeys), build: *build, material, built, storeys: *storeys, count: *count, empty: 0, rising: Some(seen::done(p.share_done)) });
    }
    out.sort_by_key(|g| (g.rising.is_some(), g.built, g.key));
    out
}

/// Roads that follow the street: somebody going through the town drives along it.
fn along(here: &Here, around: &Around, line: &Line, half: f64) -> Vec<LinkId> {
    let long = line.length_m();
    let looks: Vec<Spot> = [0.1, 0.3, 0.5, 0.7, 0.9].iter().filter_map(|t| line.at(long * t)).map(|a| a.0).collect();
    let mut out = Vec::new();
    for s in &around.strips {
        let Runs::Link(id) = s.of else { continue };
        let on = Line(s.line.clone());
        let near = looks.iter().filter(|p| on.nearest(**p).is_some_and(|n| n.2 < half * 0.6)).count();
        let rail = here.sight.facts.way_kinds.get(here.sight.ways.links[id].kind).is_some_and(|k| k.medium == facts::Medium::Rail && k.wide_m > 5.0);
        if near >= 2 && !rail { out.push(id); }
    }
    out
}

fn dry_side(here: &Here, line: &Line) -> f64 {
    let Some((at, angle)) = line.at(line.length_m() / 2.0) else { return 1.0 };
    let wet = |side: f64| {
        (1..=4).filter(|k| here.sight.land.under(at.step(angle + side * QUARTER, 9.0 * *k as f64)).is_none_or(|u| u.wet != land::Wet::Dry)).count()
    };
    if wet(1.0) <= wet(-1.0) { 1.0 } else { -1.0 }
}

impl Street<'_> {
    /// A stretch for so many houses side by side: which side, which row, and where it begins.
    fn place(&mut self, first_side: usize, best: f64, n: u32, shape: &Body) -> Option<(usize, usize, f64)> {
        let need = n as f64 * shape.front;
        for row in 0..ROWS {
            for k in 0..self.sides.len() {
                let side = (first_side + k) % self.sides.len();
                let deep = (shape.reach * 2.0).round() as u32;
                if !self.open.contains_key(&(side, row, deep)) {
                    let open = self.look_along(self.sides[side], row, shape.reach);
                    self.open.insert((side, row, deep), open);
                }
                let mut found: Option<(f64, f64)> = None;
                for (a, b) in without(&self.open[&(side, row, deep)], &self.used[side][row]) {
                    if b - a < need { continue; }
                    let mut from = (best - need / 2.0).min(b - need).max(a);
                    // No gap is left in which nobody could build.
                    if from - a < shape.front * 0.6 { from = a; } else if b - need - from < shape.front * 0.6 { from = b - need; }
                    let far = (from + need / 2.0 - best).abs();
                    if found.is_none_or(|f| far < f.0) { found = Some((far, from)); }
                }
                if let Some((_, from)) = found {
                    let used = &mut self.used[side][row];
                    used.push((from, from + need));
                    used.sort_by(|a, b| a.0.total_cmp(&b.0));
                    return Some((side, row, from));
                }
            }
        }
        None
    }

    /// Where along the street a house so deep could stand.
    fn look_along(&self, side: f64, row: usize, reach: f64) -> Open {
        let (near, far) = (self.half + row as f64 * self.court + 0.4, self.half + row as f64 * self.court + reach);
        let keep = |s: &Strip| self.keeps(s, row);
        let steps = (self.long / LOOK_M).floor().max(1.0) as usize;
        let mut out: Open = Vec::new();
        for i in 0..steps {
            let (a, b) = (self.long * i as f64 / steps as f64, self.long * (i + 1) as f64 / steps as f64);
            let Some((at, angle)) = self.line.at((a + b) / 2.0) else { continue };
            let to = angle + side * QUARTER;
            let (p, q) = (at.step(to, near), at.step(to, far));
            let ok = self.around.is_free(self.here.sight, p, q, &keep) && !self.in_a_bend((a + b) / 2.0, side, far) && self.is_bearable(p, q);
            if !ok { continue; }
            match out.last_mut() {
                Some(last) if (last.1 - a).abs() < 1e-6 => last.1 = b,
                _ => out.push((a, b)),
            }
        }
        out
    }

    /// Metres to keep off the middle of something long.
    fn keeps(&self, s: &Strip, row: usize) -> f64 {
        match s.of {
            // Its own houses are looked after by row. A court keeps off the paving too.
            Runs::Street(id) if id == self.id => 0.0,
            Runs::Street(id) => {
                let older = (s.laid, id) < (self.laid, self.id);
                let behind = if older && row > 0 { s.built_m + COURT_M } else { 0.0 };
                s.half_m + 0.8 + if older || row > 0 { s.built_m + behind } else { 0.0 }
            }
            Runs::Link(id) if self.along.contains(&id) => s.half_m.min(self.half),
            Runs::Link(_) => s.half_m + 1.5,
            Runs::Reach(_) => s.half_m + 3.0,
        }
    }

    /// On the inside of a bend the backs of the houses would stand in one another.
    fn in_a_bend(&self, m: f64, side: f64, deep: f64) -> bool {
        let mut along = 0.0;
        let p = &self.line.0;
        for i in 1..p.len().saturating_sub(1) {
            along += p[i - 1].far(p[i]);
            let turn = off(toward(p[i], p[i + 1]), toward(p[i - 1], p[i]));
            if turn.abs() < 0.06 { continue; }
            let inside = turn * side > 0.0;
            let gap = if inside { deep * maths::tan((turn.abs() / 2.0).min(1.2)) + 0.5 } else if turn.abs() > 0.2 { 0.6 } else { 0.0 };
            if (m - along).abs() < gap + LOOK_M / 2.0 && gap > 0.0 { return true; }
        }
        false
    }

    /// Nobody puts a house over a cliff.
    fn is_bearable(&self, p: Spot, q: Spot) -> bool {
        let land = &self.here.sight.land;
        (land.height(p) - land.height(q)).abs() < (p.far(q) * 0.45) as f32
    }
}

/// What is left of some stretches when others are taken out of them. Both in order.
fn without(open: &[(f64, f64)], used: &[(f64, f64)]) -> Open {
    let mut out = Vec::new();
    for (a, b) in open {
        let mut from = *a;
        for (u, v) in used {
            if *v <= from || *u >= *b { continue; }
            if *u > from { out.push((from, *u)); }
            from = from.max(*v);
        }
        if *b > from { out.push((from, *b)); }
    }
    out
}

// ---------------------------------------------------------------- shops, gardens

/// The shops of a street are in the houses nearest to the market place.
fn open_shops(here: &Here, id: StreetId, face: &Face, plots: &mut [Plot]) {
    let Some(n) = face.shops.get(&id) else { return };
    let all = &here.sight.facts;
    let mut fit: Vec<(f64, usize)> = plots
        .iter()
        .enumerate()
        .filter(|(_, p)| p.behind == 0.0 && !p.empty && p.rising.is_none() && houses::may_have_shop(all, p.build))
        .map(|(i, p)| (p.at.far(face.middle), i))
        .collect();
    fit.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, i) in fit.into_iter().take(drawn(*n, 1.0) as usize) { plots[i].shop = true; }
}

/// Gardens and yards behind the houses, where nothing else has the ground.
fn gardens(b: &mut Bench, here: &Here, id: StreetId, around: &Around, plots: &[Plot]) {
    if b.detail == Detail::Far { return; }
    let s = &here.sight.land.streets[id];
    let keep = |x: &Strip| match x.of {
        Runs::Street(o) if o == id => 0.0,
        _ => super::around::all_of(x),
    };
    for p in plots.iter().filter(|p| p.behind == 0.0) {
        if !b.bounds.grown(60.0).holds(p.at) { continue; }
        let f = p.frame();
        let half = p.body.front * p.many as f64 / 2.0;
        // The house itself stands on it: its yard is one piece of ground from the paving back.
        let room = [16.0, 9.0, 3.0].into_iter().find(|more| {
            let to = p.side * (p.body.reach + more);
            let from = p.side * 0.4;
            let ring = f.ring(Oblong { u0: -half, u1: half, v0: from.min(to), v1: from.max(to) });
            around.is_free_ring(here.sight, &ring, &keep)
        });
        // Behind a full street the courts begin, and they are paved.
        let crowded = plots.iter().any(|o| o.behind > 0.0 && o.at.far(p.at) < half + o.body.front);
        let more = if crowded { COURT_M.min(room.unwrap_or(0.0)) } else { room.unwrap_or(0.0) };
        let to = p.side * (p.body.reach + more);
        let ring = f.ring(Oblong { u0: -half, u1: half, v0: 0.0f64.min(to), v1: 0.0f64.max(to) });
        let green = !crowded && more > 5.0 && !p.empty;
        b.taken.push((ring, if green { GroundInk::Garden } else if s.plan == StreetPlan::Lane { GroundInk::Dirt } else { GroundInk::Yard }));
    }
    for p in plots.iter().filter(|p| p.behind > 0.0) {
        if !b.bounds.grown(60.0).holds(p.stands()) { continue; }
        let g = p.ground();
        b.taken.push((p.frame().ring(Oblong { u0: g.u0 - 1.0, u1: g.u1 + 1.0, v0: g.v0 - 1.0, v1: g.v1 + 1.0 }), GroundInk::Yard));
    }
}
