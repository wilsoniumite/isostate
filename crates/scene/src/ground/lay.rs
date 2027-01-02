//! The cutting: every triangle of a patch is taken apart, by shore, river, earthworks,
//! yards, tracts, fields and plain materials, until each piece has one ink.
//!
//! What a piece is made of is written down as a [`Cloth`] and not as an ink, because corn
//! ripens and rivers freeze. The ink of such a piece follows from the cloth and the month, and is told beside the patch
//! (`stage::dress`).

use super::near::{self, Near, round};
use super::net::{self, Facet, Net};
use super::poly::{Flat, Lean, Poly, Side};
use super::relief::Basin;
use super::zones::*;
use super::{Scope, TakenRing, holds, side_m};
use crate::fields::{On, Seasonal};
use crate::fields::fence::Fence;
use crate::fields::plan::{Lot, Path, Plan, shade};
use crate::inner::{Bench, Made};
use crate::water::SHELVES_M;
use crate::woods::Costume;
use crate::woods::stands::SHADE_YEARS;
use crate::{GroundInk, GroundMesh, Mover, Patch, PatchKey};
use base::*;
use land::Use;
use std::collections::{BTreeMap, BTreeSet};

/// What a piece of ground or water is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Cloth {
    Plain(GroundInk),
    /// Ploughland and meadow with this place in the order of its tract, in 65535ths, so far through
    /// its field, in 255ths: the plough and the scythe have come so far or not.
    Plough { tract: TractId, place: u16, within: u8 },
    Meadow { tract: TractId, place: u16, within: u8 },
    /// A river may freeze or dry up, each at a cold or a drought of its own. Ice on lakes and on the sea is a matter of the
    /// weather alone, which the drawing looks up.
    River { reach: ReachId, tract: TractId },
    Lake { tract: TractId },
    Sea { tract: TractId },
}

impl Cloth {
    /// What it is all year, if it is the same.
    fn lasts(&self) -> Option<GroundInk> {
        match self {
            Cloth::Plain(ink) => Some(*ink),
            Cloth::Lake { .. } => Some(GroundInk::Lake),
            Cloth::Sea { .. } => Some(GroundInk::Deep),
            Cloth::Plough { .. } | Cloth::Meadow { .. } | Cloth::River { .. } => None,
        }
    }
}

pub(crate) const NO_TRACT: TractId = TractId(u32::MAX);

/// Metres from one band of a field to the next, near by.
pub(crate) const BAND_M: f64 = 17.0;

/// A stretch on which a fence stands, in the patch's own metres east and north.
pub(crate) struct Run { pub a: [f64; 2], pub b: [f64; 2], pub up: [f64; 2], pub fence: Fence, pub tract: TractId }

/// A patch in which everything has its place.
pub(crate) struct Laid {
    /// The numbers of its pieces are places in `pieces`.
    pub patch: Patch,
    /// What goes by the calendar in it, in the order of the numbers that its ground has for that ([`GroundMesh::wears`]).
    pub worn: Vec<Cloth>,
    /// The fields of each tract in the order in which they are worked, and the last of them that was
    /// won from the wild; those fields of which this
    /// patch shows the hands, and the farmsteads.
    pub order: BTreeMap<TractId, [crate::fields::crops::Order; 2]>,
    pub newest: BTreeMap<TractId, u16>,
    pub acres: Vec<crate::fields::work::Acre>,
    pub steads: Vec<crate::fields::work::Stead>,
    pub posts: Vec<crate::fields::work::Post>,
    wear_of: BTreeMap<Cloth, u16>,
    pub pieces: Vec<Costume>,
    piece_of: BTreeMap<Costume, u32>,
    /// What stands or grazes here as long as it is out.
    pub seasonal: Vec<Seasonal>,
    /// Beasts that walk about, while they are out, and boats while there is no ice.
    pub roaming: Vec<(Mover, On)>,
    /// The tone of the ground that is being put down ([`GroundMesh::tone`]).
    tone: [u8; 2],
    /// It is fields and open land, seen from so far that woods are not cut out of it: trees may stand on it.
    is_open: bool,
}

#[derive(Clone, Copy)]
enum Sheet { Ground, Water }

impl Laid {
    pub fn new(key: PatchKey, from: [f64; 2]) -> Laid {
        Laid {
            patch: Patch {
                key,
                from,
                ground: GroundMesh::default(),
                water: GroundMesh::default(),
                placed: Vec::new(),
                movers: Vec::new(),
                smoke: Vec::new(),
                wide_m: side_m(key.size) as f32,
                tall_m: [f32::MAX, f32::MIN],
            },
            worn: Vec::new(),
            order: BTreeMap::new(),
            newest: BTreeMap::new(),
            acres: Vec::new(),
            steads: Vec::new(),
            posts: Vec::new(),
            wear_of: BTreeMap::new(),
            pieces: Vec::new(),
            piece_of: BTreeMap::new(),
            seasonal: Vec::new(),
            roaming: Vec::new(),
            tone: [0; 2],
            is_open: false,
        }
    }
    pub fn piece(&mut self, costume: Costume) -> u32 {
        if let Some(n) = self.piece_of.get(&costume) { return *n; }
        let n = self.pieces.len() as u32;
        self.pieces.push(costume.clone());
        self.piece_of.insert(costume, n);
        n
    }
    /// The next piece, whether there is one like it or not.
    pub fn numbered(&mut self, costume: Costume) {
        let n = self.pieces.len() as u32;
        self.pieces.push(costume.clone());
        self.piece_of.entry(costume).or_insert(n);
    }
    /// The land of it, with everything that stands there all year. What is left here is what has to be known to say what goes on upon it.
    pub fn land(&mut self) -> Made {
        let bare = self.nothing_on_it();
        let mut patch = std::mem::replace(&mut self.patch, bare);
        let (mut pieces, mut found) = (Vec::new(), BTreeMap::new());
        let mut number = |n: u32| *found.entry(n).or_insert_with(|| {
            if let Some(Costume::Same(p)) = self.pieces.get(n as usize) { pieces.push(p.clone()); pieces.len() as u32 - 1 } else { u32::MAX }
        });
        for p in &mut patch.placed { p.piece = number(p.piece); }
        for m in &mut patch.movers { for n in m.pieces.iter_mut().chain(&mut m.home) { *n = number(*n); } }
        Made { patch, pieces }
    }
    /// The same square without anything.
    pub fn nothing_on_it(&self) -> Patch {
        let p = &self.patch;
        Patch { key: p.key, from: p.from, ground: GroundMesh::default(), water: GroundMesh::default(), placed: Vec::new(), movers: Vec::new(), smoke: Vec::new(), wide_m: p.wide_m, tall_m: p.tall_m }
    }
    /// Is there ever anything on it that comes and goes with the weeks?
    pub fn goes_by_the_week(&self) -> bool { !(self.acres.is_empty() && self.steads.is_empty() && self.posts.is_empty() && self.seasonal.is_empty() && self.roaming.is_empty()) }
    /// The number under which the ground of this patch knows a cloth ([`GroundMesh::wears`]).
    fn cloth(&mut self, cloth: Cloth) -> u16 {
        if let Some(ink) = cloth.lasts() { return ink as u16; }
        if let Some(n) = self.wear_of.get(&cloth) { return *n; }
        let n = GroundMesh::WORN + self.worn.len() as u16;
        // More fields than can be told apart in one patch there are not. If there ever were, the rest would be grass.
        if n >= GroundMesh::WOODED { return GroundInk::Meadow as u16; }
        self.worn.push(cloth);
        self.wear_of.insert(cloth, n);
        n
    }
    fn corner(&mut self, on: Sheet, at: [f32; 3], looks: [f32; 3], cloth: u16, tone: [u8; 2], tract: TractId) -> u32 {
        let mesh = match on { Sheet::Ground => &mut self.patch.ground, Sheet::Water => &mut self.patch.water };
        // The water counts as much as its bed. Over a deep sea it lies far above it, and by the bed alone a
        // patch was taken to be out of view while its water was in the middle of it: a hole in the sea.
        self.patch.tall_m = [self.patch.tall_m[0].min(at[1]), self.patch.tall_m[1].max(at[1])];
        mesh.points.push(at);
        mesh.faces.push(looks);
        mesh.tract.push(tract.0);
        mesh.tone.push(tone);
        mesh.wears.push(cloth);
        mesh.points.len() as u32 - 1
    }
    /// Ground of its own height, put up by `things`.
    fn join(&mut self, mesh: &GroundMesh) {
        let first = self.patch.ground.points.len() as u32;
        for i in 0..mesh.points.len() {
            let cloth = self.cloth(Cloth::Plain(mesh.inks.get(i).copied().unwrap_or_default()));
            let tract = TractId(mesh.tract.get(i).copied().unwrap_or(u32::MAX));
            self.corner(Sheet::Ground, mesh.points[i], mesh.faces.get(i).copied().unwrap_or([0.0, 1.0, 0.0]), cloth, [0; 2], tract);
        }
        self.patch.ground.corners.extend(mesh.corners.iter().map(|c| c + first));
    }
}

/// One triangle while it is taken apart.
struct Cutting<'a, 's> {
    scope: &'a Scope<'s>,
    net: &'a Net,
    facet: &'a Facet,
    up: Lean,
    looks: [Lean; 3],
    spread: Spread<'a>,
    flat: Flat,
    /// The tract under its middle, for whatever lies in none.
    tract: TractId,
    /// What lies in the middle of its square of the net ([`Scope::field_at`]).
    field: Option<(&'a Plan, &'a Lot)>,
    coast: &'a Coast,
}

/// Where the sea and the lakes of a patch end, as it is drawn: what is told how far off it lies has to
/// be told the same by every triangle, or the rim of foam has teeth.
struct Coast { parts: Vec<([f64; 2], [f64; 2])>, near: Near }

impl Coast {
    fn of(scope: &Scope, net: &Net, traits: &[Traits], lines: &Lines) -> Coast {
        let side = side_m(scope.size);
        let mut coast = Coast { parts: Vec::new(), near: Near::over([0.0, -side, side, 0.0], (side / 48.0).max(16.0)) };
        // From higher up no foam is seen.
        if scope.size > net::LAST_FINE { return coast; }
        for f in &net.facets {
            let k = f.knots.map(|k| &net.knots[k as usize]);
            let at = k.map(|k| scope.local(k.at));
            let bank = f.knots.map(|k| traits[k as usize].score[BANK]);
            let around = super::around(&at);
            if let Some(w) = f.water {
                // Where a river comes down into it there is no shore, but its mouth.
                coast.level(&at, k.map(|k| k.up), w.level, |t| of_three(bank, t) < 0.0 && of_three(k.map(|k| k.natural), t) > w.level);
            }
            for (level, ring) in &lines.ponds {
                if near::meet(around, ring.around) { coast.level(&at, k.map(|k| k.up), *level, |_| false); }
            }
        }
        coast
    }

    /// The line on which a triangle of the land comes out of water so high.
    fn level(&mut self, at: &[[f64; 2]; 3], up: [f64; 3], level: f64, is_mouth: impl Fn([f64; 3]) -> bool) {
        let mut ends: Vec<[f64; 3]> = Vec::with_capacity(2);
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            if (up[i] >= level) == (up[j] >= level) { continue; }
            let t = (level - up[i]) / (up[j] - up[i]);
            let mut share = [0.0; 3];
            (share[i], share[j]) = (1.0 - t, t);
            ends.push(share);
        }
        let [a, b] = ends[..] else { return };
        let along = |t: f64| [0, 1, 2].map(|i| maths::lerp(a[i], b[i], t));
        let spot = |s: [f64; 3]| [of_three(at.map(|p| p[0]), s), of_three(at.map(|p| p[1]), s)];
        const PARTS: usize = 4;
        for n in 0..PARTS {
            let (from, to) = (n as f64 / PARTS as f64, (n + 1) as f64 / PARTS as f64);
            if is_mouth(along((from + to) / 2.0)) { continue; }
            let (p, q) = (spot(along(from)), spot(along(to)));
            self.near.put(round(p, q, 0.1), self.parts.len() as u32);
            self.parts.push((p, q));
        }
    }

    /// Metres from a spot in the water to the shore, and as far as the tone can say if there is none.
    fn off(&self, at: [f64; 2]) -> f64 {
        const FURTHEST_M: f64 = 255.0;
        let mut best = FURTHEST_M;
        for reach in [24.0, FURTHEST_M] {
            for i in self.near.meeting(round(at, at, reach)) {
                let (a, b) = self.parts[i as usize];
                best = best.min(near::off_stretch(a, b, at).0);
            }
            if best <= reach { break; }
        }
        best
    }
}

/// Between the three corners of a triangle, by the share of each.
fn of_three(v: [f64; 3], share: [f64; 3]) -> f64 { v[0] * share[0] + v[1] * share[1] + v[2] * share[2] }

/// Everything one cuts along, in the patch's own metres.
struct Lines {
    side: f64,
    ponds: Vec<(f64, TakenRing)>,
    /// Earthworks that go down into the land: over them the ground is taken away.
    works: Vec<Dug>,
    works_near: Option<Near>,
    borders: Vec<([f64; 2], [f64; 2])>,
    borders_near: Option<Near>,
}

/// A face of somebody's making under which the land is taken away: its outline, and how high it lies.
struct Dug { ring: TakenRing, up: Lean }

/// A step between the land and such a face that is less than this nobody sees.
const STEP_M: f64 = 0.02;

impl Dug {
    /// Along which part of a stretch it lies, or under it: from what share of its length to what share. Its three corners turn left.
    fn along(&self, a: [f64; 2], b: [f64; 2]) -> Option<[f64; 2]> {
        /// The stretch is mostly one of its own sides, or a part of one, and a hair beside it. What only touches it with a corner does not lie along it.
        const BESIDE_M: f64 = 0.02;
        const TOUCHES_M: f64 = 0.1;
        if !near::meet(round(a, b, BESIDE_M), self.ring.around) { return None; }
        let (mut from, mut to) = (0.0f64, 1.0f64);
        for (p, q) in self.ring.sides() {
            let inside = Lean::left_of(p, q)?;
            let (ha, hb) = (inside.at(a) + BESIDE_M, inside.at(b) + BESIDE_M);
            if ha <= 0.0 && hb <= 0.0 { return None; }
            if ha < 0.0 { from = from.max(ha / (ha - hb)); } else if hb < 0.0 { to = to.min(ha / (ha - hb)); }
        }
        ((to - from) * maths::hypot(b[0] - a[0], b[1] - a[1]) > TOUCHES_M).then_some([from, to])
    }
}

/// So much of the way from one spot to another.
fn at_share(a: [f64; 2], b: [f64; 2], share: f64) -> [f64; 2] { [maths::lerp(a[0], b[0], share), maths::lerp(a[1], b[1], share)] }

/// Lays the ground and the water of a patch, and tells where fences stand.
pub(crate) fn lay(scope: &Scope, bench: &Bench, out: &mut Laid) -> Vec<Run> {
    let net = net::net(scope);
    let traits = traits(scope, &net);
    let lines = Lines::of(scope, bench);
    let coast = Coast::of(scope, &net, &traits, &lines);
    let mut runs = Vec::new();
    // Both triangles of a square come one after the other.
    let mut field: (Option<Spot>, Option<(&Plan, &Lot)>) = (None, None);
    for k in &net.knots {
        let t = &mut out.patch.tall_m;
        *t = [t[0].min(k.up as f32), t[1].max(k.up as f32)];
    }
    if out.patch.tall_m[0] > out.patch.tall_m[1] { out.patch.tall_m = [0.0, 0.0]; }
    for facet in &net.facets {
        let corners = facet.knots.map(|k| scope.local(net.knots[k as usize].at));
        let Some(flat) = Flat::of(corners) else { continue };
        let over = |f: &dyn Fn(&net::Knot) -> f64| flat.lean(facet.knots.map(|k| f(&net.knots[k as usize])));
        let land = &scope.sight.land;
        let mut tract = facet.on.and_then(|t| land.terrain.tract.get(t as usize)).copied().unwrap_or(NO_TRACT);
        if land.tracts.get(tract).is_some_and(|t| !t.into.is_empty()) {
            // It was split since, and one of its children lies here.
            let m = scope.sheet(Poly::of(&corners).middle());
            tract = land.tract_at(Spot::from_m(m[0], m[1])).unwrap_or(tract);
        }
        if field.0 != facet.square { field = (facet.square, facet.square.and_then(|s| { let (x, y) = s.m(); scope.field_at([x, y]) })); }
        let cutting = Cutting {
            scope,
            net: &net,
            facet,
            up: over(&|k| k.up),
            looks: [over(&|k| k.looks[0] as f64), over(&|k| k.looks[1] as f64), over(&|k| k.looks[2] as f64)],
            spread: Spread::over(facet, flat, &traits),
            flat,
            tract,
            field: field.1,
            coast: &coast,
        };
        cutting.take_apart(Poly::of(&corners), &lines, out, &mut runs);
    }
    if let Some(rim) = &scope.rim { beyond(scope, rim, out); }
    out.join(&bench.shaped);
    // No figure of a map view is about the bed of a lake or of the sea. Counted as land of which nothing is
    // known it made every shore pale.
    for t in &mut out.patch.ground.tract {
        if scope.sight.land.tracts.get(TractId(*t)).is_some_and(|t| t.is_water()) { *t = NO_TRACT.0; }
    }
    runs
}

impl Lines {
    fn of(scope: &Scope, bench: &Bench) -> Lines {
        let land = &scope.sight.land;
        let local = |r: &Ring, ink: GroundInk| TakenRing::of(r, ink, scope.from);
        let side = side_m(scope.size);
        let here = [0.0, -side, side, 0.0];
        let ponds = land
            .lakes
            .iter()
            .filter(|(_, p)| p.dam.is_some() && p.since <= scope.when.day && p.edge.bounds().meets(&scope.bounds))
            .map(|(_, p)| (p.level_m as f64, local(&p.edge, GroundInk::Lake)))
            .collect();

        let mesh = &bench.shaped;
        let mut works = Vec::new();
        for t in mesh.corners.chunks_exact(3) {
            let mut c: Vec<[f64; 2]> = t.iter().filter_map(|i| mesh.points.get(*i as usize)).map(|p| [p[0] as f64, -p[2] as f64]).collect();
            if c.len() < 3 { continue; }
            let twice = (c[1][0] - c[0][0]) * (c[2][1] - c[0][1]) - (c[2][0] - c[0][0]) * (c[1][1] - c[0][1]);
            // A wall stands on a line and hides no ground. A bank or a rail lies above it.
            // Only where somebody has dug would the land close over the hole.
            if twice.abs() < 0.6 { continue; }
            let low = |p: [f64; 2], up: f64| { let s = scope.sheet(p); up < scope.height(s) - 0.15 };
            let ups: Vec<f64> = t.iter().filter_map(|i| mesh.points.get(*i as usize)).map(|p| p[1] as f64).collect();
            let middle = [(c[0][0] + c[1][0] + c[2][0]) / 3.0, (c[0][1] + c[1][1] + c[2][1]) / 3.0];
            // A road is laid in large faces, and between their corners the land may look out through the tar. A track that lies a
            // hand's breadth lower than the land would be gone altogether.
            let looks_out = || {
                let a_road = |i: &u32| matches!(mesh.inks.get(*i as usize), Some(GroundInk::Tar | GroundInk::Paving | GroundInk::Gravel | GroundInk::Dirt));
                let long = (0..3).map(|i| { let (p, q) = (c[i], c[(i + 1) % 3]); (p[0] - q[0]).abs().max((p[1] - q[1]).abs()) }).fold(0.0, f64::max);
                long > 8.0 && t.iter().all(a_road) && (0..=5).any(|i| (0..=5 - i).any(|j| {
                    let w = [i as f64 / 5.0, j as f64 / 5.0, (5 - i - j) as f64 / 5.0];
                    let at = [0, 1].map(|k| c[0][k] * w[0] + c[1][k] * w[1] + c[2][k] * w[2]);
                    ups[0] * w[0] + ups[1] * w[1] + ups[2] * w[2] < scope.height(scope.sheet(at)) + 0.04
                }))
            };
            if !low(middle, ups.iter().sum::<f64>() / 3.0) && !c.iter().zip(&ups).any(|(p, up)| low(*p, up + 0.35)) && !looks_out() { continue; }
            let Some(up) = Flat::of([c[0], c[1], c[2]]).map(|f| f.lean([ups[0], ups[1], ups[2]])) else { continue };
            if twice < 0.0 { c.swap(1, 2); }
            let ink = mesh.inks.get(t[0] as usize).copied().unwrap_or_default();
            works.push(Dug { ring: TakenRing { around: super::around(&c), corners: c, ink }, up });
        }
        let step = (side / 48.0).max(16.0);
        let works_near = (!works.is_empty()).then(|| {
            let mut n = Near::over(here, step);
            for (i, w) in works.iter().enumerate() { n.put(w.ring.around, i as u32); }
            n
        });

        let mut borders = Vec::new();
        if scope.size <= net::LAST_FINE {
            // Neighbours have the very same corners, so each stretch is met twice.
            let mut seen: BTreeSet<(Spot, Spot)> = BTreeSet::new();
            let close = scope.bounds.grown(5.0);
            for id in &scope.tracts {
                let edge = &land.tracts[*id].edge;
                if !edge.bounds().meets(&close) { continue; }
                for i in 0..edge.0.len() {
                    let (a, b) = (edge.0[i], edge.0[(i + 1) % edge.0.len()]);
                    if !base::geo::Bounds::of(&[a, b]).meets(&close) || !seen.insert((a.min(b), a.max(b))) { continue; }
                    let of = |s: Spot| { let (x, y) = s.m(); scope.local([x, y]) };
                    borders.push((of(a), of(b)));
                }
            }
        }
        let borders_near = (!borders.is_empty()).then(|| {
            let mut n = Near::over(here, step);
            for (i, (a, b)) in borders.iter().enumerate() { n.put(round(*a, *b, 0.1), i as u32); }
            n
        });
        Lines { side, ponds, works, works_near, borders, borders_near }
    }
}

/// Parts some pieces by an outline: what lies inside it, and what outside.
fn part_by(pieces: Vec<Poly>, ring: &TakenRing, side: Side) -> (Vec<Poly>, Vec<Poly>) {
    let (mut inside, mut outside) = (Vec::new(), Vec::new());
    for piece in pieces {
        if !near::meet(piece.around(), ring.around) {
            outside.push(piece);
            continue;
        }
        let mut parts = vec![piece];
        for (a, b) in ring.sides() { parts = part_along(parts, a, b, side); }
        for p in parts { if holds(&ring.corners, p.middle()) { inside.push(p) } else { outside.push(p) } }
    }
    (inside, outside)
}

fn part_along(parts: Vec<Poly>, a: [f64; 2], b: [f64; 2], side: Side) -> Vec<Poly> {
    let around = round(a, b, 0.0);
    if !parts.iter().any(|p| near::meet(p.around(), around)) { return parts; }
    let Some(line) = Lean::left_of(a, b) else { return parts };
    let mut next = Vec::with_capacity(parts.len() + 1);
    for p in parts {
        if !near::meet(p.around(), around) || !p.is_crossed(a, b) {
            next.push(p);
            continue;
        }
        let (l, r) = p.cut(&line, side);
        next.extend(l);
        next.extend(r);
    }
    next
}

impl Cutting<'_, '_> {
    fn take_apart(&self, piece: Poly, lines: &Lines, out: &mut Laid, runs: &mut Vec<Run>) {
        // The patch
        let side = lines.side;
        let mut piece = Some(piece);
        for l in [Lean { east: 1.0, north: 0.0, level: 0.0 }, Lean { east: -1.0, north: 0.0, level: side }, Lean { east: 0.0, north: -1.0, level: 0.0 }, Lean { east: 0.0, north: 1.0, level: side }] {
            piece = piece.and_then(|p| p.cut(&l, Side::Patch).0);
        }
        let Some(piece) = piece else { return };
        let mut ground = vec![piece];
        if let Some(rim) = &self.scope.rim { ground = part_by(ground, rim, Side::Region).0; }
        if ground.is_empty() { return; }
        self.below(&ground, lines, out);

        // Sea and lakes
        if let Some(w) = self.facet.water {
            ground = self.drown(ground, w, out);
        }
        for (level, ring) in &lines.ponds {
            let (inside, outside) = part_by(ground, ring, Side::Shore);
            ground = outside;
            ground.extend(self.drown(inside, Basin { level: *level, lake: Some(LakeId(0)) }, out));
        }
        // Rivers
        ground = self.rivers(ground, out);
        self.sea_wall(&ground, out);

        // What people have dug, heaped up and built on
        if let Some(near) = &lines.works_near {
            let dug: Vec<&Dug> = near.meeting(self.around(&ground)).into_iter().map(|w| &lines.works[w as usize]).collect();
            for w in &dug { ground = part_by(ground, &w.ring, Side::Taken).1; }
            self.steps(&ground, &dug, out);
        }
        for ring in self.scope.taken.meeting(self.around(&ground)) {
            if ground.is_empty() { return; }
            let (inside, outside) = part_by(ground, ring, Side::Taken);
            for p in inside { self.put(&p, Cloth::Plain(ring.ink), self.tract, out); }
            ground = outside;
        }
        ground = self.banks(ground, out);
        ground = self.shore(ground, out);
        if ground.is_empty() { return; }

        if self.scope.size > net::LAST_FINE {
            // What lies there is what is found when one comes closer.
            let nowhere = Lean::even(0.0);
            out.is_open = true;
            for p in ground {
                match self.field.or_else(|| self.scope.lot_at(self.scope.sheet(p.middle()))) {
                    Some((plan, lot)) => self.lot(p, plan, lot, &Path::NONE, &nowhere, &nowhere, out, runs),
                    None => self.open(p, None, self.tract, out),
                }
            }
            out.is_open = false;
            return;
        }
        // Tracts, and what each is used for
        if let Some(near) = &lines.borders_near {
            for b in near.meeting(self.around(&ground)) {
                let (a, b) = lines.borders[b as usize];
                ground = part_along(ground, a, b, Side::Tract);
            }
        }
        let mut last: Option<(TractId, Lean, Lean)> = None;
        for p in ground {
            let m = self.scope.sheet(p.middle());
            let tract = self.scope.sight.land.tract_at(Spot::from_m(m[0], m[1])).unwrap_or(self.tract);
            let Some(plan) = self.scope.plans.get(&tract) else {
                self.open(p, None, tract, out);
                continue;
            };
            let (u, v) = match last {
                Some((t, u, v)) if t == tract => (u, v),
                _ => {
                    let uv = self.facet.knots.map(|k| { let k = &self.net.knots[k as usize]; plan.uv(k.at, k.natural) });
                    (self.flat.lean(uv.map(|x| x[0])), self.flat.lean(uv.map(|x| x[1])))
                }
            };
            last = Some((tract, u, v));
            let mut lots = Vec::new();
            plan.part(p, &u, &v, &mut lots);
            for (p, lot, path) in lots {
                if let Some(lot) = plan.lots.get(lot as usize) { self.lot(p, plan, lot, &path, &u, &v, out, runs); }
            }
        }
    }

    fn around(&self, list: &[Poly]) -> near::Box4 {
        list.iter().map(|p| p.around()).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
    }

    // ------------------------------------------------------------ water

    /// The bed of a lake or the sea, and the water over it. Gives back what is dry.
    fn drown(&self, pieces: Vec<Poly>, water: Basin, out: &mut Laid) -> Vec<Poly> {
        let mut dry = Vec::new();
        // How deep it is; where people have dug or filled, as they left it.
        let deep = Lean::even(water.level).less(self.up);
        // Where a river has cut down through dry land to this level the water is still the river's.
        let natural = self.flat.lean(self.facet.knots.map(|k| self.net.knots[k as usize].natural));
        let bank = self.spread.lean(BANK);
        // Toward the mouth of a river its water carries the foam away.
        let off = |c: [f64; 2]| self.coast.off(c) + 14.0 * (1.0 - maths::ease(3.0, 26.0, bank.at(c)));
        let mut sea = Vec::with_capacity(pieces.len());
        for p in pieces {
            if !p.corners().iter().any(|c| bank.at(*c) < 0.0) { sea.push(p); continue; }
            let (above, below) = p.cut(&natural.plus(-water.level), Side::Shore);
            sea.extend(below);
            let Some(above) = above else { continue };
            let (beside, river) = above.cut(&bank, Side::Shore);
            sea.extend(beside);
            dry.extend(river);
        }
        for p in sea {
            let (over, under) = p.cut(&deep.times(-1.0), Side::Shore);
            dry.extend(over);
            let Some(wet) = under else { continue };
            self.put(&wet, Cloth::Plain(GroundInk::SeaBed), self.tract, out);
            // Pale as far as one can wade and darker beyond: the drawing knows how deep it is.
            let tract = self.tract;
            let level = Lean::even(water.level);
            if water.lake.is_some() {
                let cloth = out.cloth(Cloth::Lake { tract });
                self.put_water(&wet, &level, &|c| GroundMesh::off_shore(deep.at(c), off(c)), cloth, tract, out);
                continue;
            }
            // What lies along the shore freezes first: the drawing knows that as well.
            let cloth = out.cloth(Cloth::Sea { tract });
            self.put_water(&wet, &level, &|c| GroundMesh::off_shore(deep.at(c), off(c)), cloth, tract, out);
        }
        dry
    }

    fn rivers(&self, pieces: Vec<Poly>, out: &mut Laid) -> Vec<Poly> {
        let knots = self.facet.knots.map(|k| &self.net.knots[k as usize]);
        let bank = self.spread.lean(BANK);
        if !pieces.iter().any(|p| p.corners().iter().any(|c| bank.at(*c) < 12.0)) { return pieces; }
        let natural = self.flat.lean(knots.map(|k| k.natural));
        let nearest = knots.iter().filter_map(|k| self.scope.courses.bank(k.at)).min_by(|a, b| a.off.total_cmp(&b.off));
        let Some(nearest) = nearest else { return pieces };
        let course = &self.scope.courses.list[nearest.course];
        // A corner that knows of no river takes the level of the one that does.
        let level = self.flat.lean(knots.map(|k| self.scope.courses.surface(&self.scope.courses.bank(k.at).filter(|b| b.course == nearest.course || b.off < 30.0).unwrap_or(nearest), k.natural)));
        let water = out.cloth(Cloth::River { reach: course.reach, tract: self.tract });
        let mut dry = Vec::new();
        for p in pieces {
            let (land, bed) = p.cut(&bank, Side::Shore);
            if let Some(bed) = bed {
                // The net is not so fine that the bed lies under the water to its very edge, and
                // the edge is to be the river's own, without teeth: so the bed is let down until
                // nothing of it looks out.
                let out_of_it = bed.corners().iter().map(|c| self.up.at(*c) - level.at(*c)).fold(0.0, f64::max);
                let mud = out.cloth(Cloth::Plain(GroundInk::Mud));
                flat(Sheet::Ground, &bed, &self.up.plus(-out_of_it - 0.2), &|p| self.looks_at(p), mud, &|_| [0; 2], self.tract, out);
                self.cut_open(&bed, self.tract, out);
                // A brook is as pale as its bed, and a river only along its edge; and where it runs
                // into the sea its water becomes the sea's, over some lengths of its own width.
                let mouth = course.into.and(course.line.last()).map(|m| self.scope.local(*m));
                // Where the land was hardly above the sea before the river cut it, it is the sea's already.
                let low = |c: [f64; 2]| course.into.map_or(0.0, |l| 1.0 - maths::ease(0.0, SHELVES_M, natural.at(c) - l));
                let joins = |c: [f64; 2]| if course.out_there { 1.0 } else { mouth.map_or(0.0, |m| 1.0 - maths::ease(course.half * 2.2, course.half * 8.0 + 60.0, maths::hypot(c[0] - m[0], c[1] - m[1]))).max(low(c)) };
                self.put_water(&bed, &level, &|c| {
                    let share = joins(c);
                    let river = -bank.at(c) * 0.12 * (1.0 - self.scope.shallow(self.scope.sheet(c)));
                    // As deep as the sea it meets, and along its banks as even as a river.
                    let real = (level.at(c) - self.up.at(c)).max(0.0);
                    GroundMesh::joins(maths::lerp(maths::lerp(river, real.min(river.max(0.0)), share), real, low(c)), share, course.into_lake)
                }, water, self.tract, out);
            }
            dry.extend(land);
        }
        dry
    }

    /// Is this the ground of a town, whose shore is a wall?
    fn in_a_town(&self, p: [f64; 2]) -> bool { self.scope.fronts.iter().any(|r| r.holds(p)) }

    /// The wall that holds the land of a town against the water, wherever it has no quay.
    fn sea_wall(&self, pieces: &[Poly], out: &mut Laid) {
        /// How thick it is, how high it stands over the land behind it, and how far down it goes.
        const THICK_M: f64 = 1.5;
        const OVER_M: f64 = 1.0;
        const FOOT_M: f64 = 5.0;
        if self.scope.fronts.is_empty() || self.scope.size > 3 { return; }
        let mut cloth = None;
        for (a, b, made) in pieces.iter().flat_map(|p| p.edges()) {
            if made != Side::Shore { continue; }
            let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            // A brook runs through a town in its own bed.
            let at = self.scope.sheet(m);
            if self.scope.courses.bank(at).is_some_and(|k| k.off < 3.0 && k.half < 9.0) { continue; }
            if !self.in_a_town(m) || self.scope.quays.iter().any(|r| r.holds(m)) { continue; }
            let Some(inward) = Lean::left_of(a, b) else { continue };
            let cloth = *cloth.get_or_insert_with(|| out.cloth(Cloth::Plain(GroundInk::Masonry)));
            let n = [inward.east, inward.north];
            let back = |p: [f64; 2]| [p[0] + n[0] * THICK_M, p[1] + n[1] * THICK_M];
            let top = |p: [f64; 2]| self.up.at(p).max(self.up.at(back(p))) + OVER_M;
            let tract = self.tract;
            let mut face = |corners: [([f64; 2], f64); 4], looks: [f32; 3]| {
                let c = corners.map(|(p, up)| out.corner(Sheet::Ground, [p[0] as f32, up as f32, -p[1] as f32], looks, cloth, [0; 2], tract));
                out.patch.ground.corners.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
            };
            let (out_of, into) = ([-n[0] as f32, 0.0, n[1] as f32], [n[0] as f32, 0.0, -n[1] as f32]);
            face([(b, self.up.at(b) - FOOT_M), (a, self.up.at(a) - FOOT_M), (a, top(a)), (b, top(b))], out_of);
            face([(a, top(a)), (back(a), top(a)), (back(b), top(b)), (b, top(b))], [0.0, 1.0, 0.0]);
            face([(back(a), self.up.at(a) - 0.5), (back(b), self.up.at(b) - 0.5), (back(b), top(b)), (back(a), top(a))], into);
        }
    }

    /// Where the land ends at a floor that somebody has dug into it, or at a road that lies a little over it or under it, there
    /// is a step: a side from the one to the other, or one looks through between them at the sky.
    fn steps(&self, pieces: &[Poly], dug: &[&Dug], out: &mut Laid) {
        if dug.is_empty() { return; }
        for (a, b, made) in pieces.iter().flat_map(|p| p.edges()) {
            if made != Side::Taken { continue; }
            // A cut runs on through the land past the face that it was made for, and may go along more than one of them. So each
            // stretch of it is asked what lies there, and where nothing does the land goes on.
            let there: Vec<(&Dug, [f64; 2])> = dug.iter().filter_map(|w| Some((*w, w.along(a, b)?))).collect();
            let mut marks: Vec<f64> = there.iter().flat_map(|t| t.1).collect();
            marks.sort_by(f64::total_cmp);
            let mut stretches: Vec<(f64, f64, &Dug)> = Vec::new();
            for w in marks.windows(2).filter(|w| w[1] - w[0] > 1.0e-6) {
                let middle = (w[0] + w[1]) / 2.0;
                let at = at_share(a, b, middle);
                // The highest of it is what one sees.
                let Some((lies, _)) = there.iter().filter(|t| t.1[0] < middle && middle < t.1[1]).max_by(|x, y| x.0.up.at(at).total_cmp(&y.0.up.at(at))) else { continue };
                // A road is laid in many faces that go on from one another, and has one side.
                match stretches.last_mut().filter(|s| s.1 == w[0] && s.2.ring.ink == lies.ring.ink && w.iter().map(|t| at_share(a, b, *t)).all(|p| (s.2.up.at(p) - lies.up.at(p)).abs() < STEP_M)) {
                    Some(s) => s.1 = w[1],
                    None => stretches.push((w[0], w[1], lies)),
                }
            }
            for (from, to, lies) in stretches { self.step(at_share(a, b, from), at_share(a, b, to), lies, out); }
        }
    }

    /// The side between the land and what lies beyond its edge, along a stretch of it.
    fn step(&self, a: [f64; 2], b: [f64; 2], there: &Dug, out: &mut Laid) {
        // How much higher the land stands at either end. Where that changes its sign the two sides look different ways.
        let high = |p: [f64; 2]| self.up.at(p) - there.up.at(p);
        let (ha, hb) = (high(a), high(b));
        if ha.abs().max(hb.abs()) < STEP_M { return; }
        let ink = match there.ring.ink { GroundInk::River | GroundInk::Lake => GroundInk::Masonry, ink => ink };
        let cloth = out.cloth(Cloth::Plain(ink));
        let turns = at_share(a, b, ha / (ha - hb));
        let parts = if ha * hb < 0.0 { vec![(a, turns), (turns, b)] } else { vec![(a, b)] };
        for (p, q) in parts {
            let from = |s: [f64; 2]| self.up.at(s).min(there.up.at(s));
            let to = |s: [f64; 2]| self.up.at(s).max(there.up.at(s));
            let falls = high(p) + high(q) > 0.0;
            let (p, q) = if falls { (p, q) } else { (q, p) };
            let looks = outward(p, q);
            let c = [(q, from(q)), (p, from(p)), (p, to(p)), (q, to(q))].map(|(s, up)| out.corner(Sheet::Ground, [s[0] as f32, up as f32, -s[1] as f32], looks, cloth, [0; 2], self.tract));
            out.patch.ground.corners.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
        }
    }

    /// A strip of bare gravel or lush grass at the water's edge, where nobody has paved it.
    fn banks(&self, pieces: Vec<Poly>, out: &mut Laid) -> Vec<Poly> {
        let bank = self.spread.lean(BANK);
        if !pieces.iter().any(|p| p.corners().iter().any(|c| bank.at(*c) < 12.0)) { return pieces; }
        let knots = self.facet.knots.map(|k| &self.net.knots[k as usize]);
        let nearest = knots.iter().filter_map(|k| self.scope.courses.bank(k.at)).min_by(|a, b| a.off.total_cmp(&b.off));
        let Some(half) = nearest.map(|n| n.half) else { return pieces };
        let rim = (1.2 + half * 0.12).min(9.0);
        let cloth = Cloth::Plain(if half > 14.0 { GroundInk::Beach } else { GroundInk::Meadow });
        let mut dry = Vec::new();
        for p in pieces {
            let (land, strip) = p.cut(&bank.plus(-rim), Side::Zone);
            if let Some(s) = strip { let own = if half > 6.0 && self.in_a_town(s.middle()) { Cloth::Plain(GroundInk::Paving) } else { cloth }; self.put(&s, own, self.tract, out); }
            dry.extend(land);
        }
        dry
    }

    /// A rim of sand or rock round lakes and the sea.
    fn shore(&self, pieces: Vec<Poly>, out: &mut Laid) -> Vec<Poly> {
        let off = self.spread.lean(SHORE);
        let reach = if self.scope.size > net::LAST_FINE { side_m(self.scope.size) / 160.0 } else { 26.0 };
        if !pieces.iter().any(|p| p.corners().iter().any(|c| off.at(*c) < reach)) { return pieces; }
        let bare = self.spread.lean(BARE).plus(0.12);
        let mut dry = Vec::new();
        for p in pieces {
            let (land, rim) = p.cut(&off.plus(-reach), Side::Zone);
            dry.extend(land);
            let Some(rim) = rim else { continue };
            // Behind a sea wall one walks on stones, and further in is somebody's green.
            if self.in_a_town(rim.middle()) {
                let (green, paved) = rim.cut(&off.plus(-9.0), Side::Zone);
                if let Some(p) = paved { self.put(&p, Cloth::Plain(GroundInk::Paving), self.tract, out); }
                if let Some(p) = green { self.put(&p, Cloth::Plain(GroundInk::Grass), self.tract, out); }
                continue;
            }
            let (rock, sand) = rim.cut(&bare, Side::Zone);
            if let Some(r) = rock { self.put(&r, Cloth::Plain(self.spread.rock()), self.tract, out); }
            if let Some(s) = sand { self.put(&s, Cloth::Plain(GroundInk::Beach), self.tract, out); }
        }
        dry
    }

    // ------------------------------------------------------------ land

    fn open(&self, piece: Poly, woods: Option<Lean>, tract: TractId, out: &mut Laid) {
        let own = out.tone;
        self.spread.open(piece, woods, &mut |p, ink| {
            if ink == GroundInk::Glacier && self.scope.size <= 2 { return self.torn(p, tract, out); }
            // Open country is not of one shade from hill to hill. Somebody's pasture is.
            let varies = own == [0; 2] && matches!(ink, GroundInk::Grass | GroundInk::DryGrass | GroundInk::Heath | GroundInk::Tundra | GroundInk::Sand | GroundInk::RedEarth);
            if !varies { return self.put(&p, Cloth::Plain(ink), tract, out); }
            let lush = self.spread.lean(LUSH);
            let (high, rest) = p.cut(&lush.plus(-0.38), Side::Zone);
            let (middling, low) = rest.map_or((None, None), |r| r.cut(&lush.plus(0.38), Side::Zone));
            // Below the middle a shade is greener, above it yellower.
            for (p, shade) in [(high, 20), (middling, 128), (low, 236)] {
                let Some(p) = p else { continue };
                out.tone = [0, shade];
                self.put(&p, Cloth::Plain(ink), tract, out);
            }
            out.tone = own;
        });
    }

    /// Ice that flows over a step in its bed tears open across the way it goes: crevasses, along lines of one
    /// height, for the ice goes straight down. On level ice there are none.
    fn torn(&self, piece: Poly, tract: TractId, out: &mut Laid) {
        /// Metres of height from one to the next, and how much of that is open.
        const EACH_M: f64 = 9.0;
        const OPEN_M: f64 = 1.9;
        let steep = self.up.steep();
        let (torn, whole) = if steep > 0.07 && self.spread.touches(TORN) { piece.cut(&self.spread.lean(TORN), Side::Zone) } else { (None, Some(piece)) };
        let ice = Cloth::Plain(GroundInk::Glacier);
        if let Some(p) = whole { self.put(&p, ice, tract, out); }
        let Some(mut rest) = torn else { return };
        let [low, high] = rest.corners().iter().map(|c| self.up.at(*c)).fold([f64::INFINITY, f64::NEG_INFINITY], |[lo, hi], z| [lo.min(z), hi.max(z)]);
        // From the lowest up, one step of height after the other: a crack, and the ice as far as the next.
        let mut base = (low / EACH_M).floor() * EACH_M;
        loop {
            for (edge, ink) in [(base + OPEN_M, Cloth::Plain(GroundInk::River)), (base + EACH_M, ice)] {
                if high <= edge { return self.put(&rest, ink, tract, out); }
                let (above, below) = rest.cut(&self.up.plus(-edge), Side::Zone);
                if let Some(b) = below { self.put(&b, ink, tract, out); }
                let Some(a) = above else { return };
                rest = a;
            }
            base += EACH_M;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lot(&self, piece: Poly, plan: &Plan, lot: &Lot, path: &Path, u: &Lean, v: &Lean, out: &mut Laid, runs: &mut Vec<Run>) {
        let tract = plan.tract;
        let size = self.scope.size;
        if lot.fence != Fence::None && size <= 2 { self.fence(&piece, plan, lot, u, v, runs); }
        let mut rest = Some(piece);
        if let Some((ink, wide)) = lot.fence.foot() {
            // From further off a hedge is drawn wider, or it would flicker.
            let wide = wide.max(match size { 0..=2 => 0.0, 3 => 3.6, _ => 6.5 });
            for (cut, more) in path.cuts() {
                if !plan.fenced(lot, *cut) { continue; }
                let Some(p) = rest else { break };
                let inward = plan.on_ground(*cut, u, v).times(if *more { 1.0 } else { -1.0 });
                let (inner, foot) = p.cut(&inward.plus(-wide), Side::Zone);
                if let Some(f) = foot { self.foot(f, ink, lot.what, tract, out); }
                rest = inner;
            }
        }
        let Some(p) = rest else { return };
        if matches!(lot.what, Use::Plough | Use::Meadow | Use::Pasture | Use::Orchard) { out.tone = lot.tone; }
        let from_afar = size > net::LAST_FINE;
        match lot.what {
            Use::Wood | Use::Planted | Use::Wild | Use::Idle | Use::Common | Use::Site | Use::Way | Use::Water if from_afar => self.open(p, None, tract, out),
            Use::Plough => match lot.strips {
                // From further off the strips run together into the field they are parts of.
                Some([from, wide]) if size <= 2 => self.strips(p, plan, lot, v, from, wide, out),
                _ => self.bands(p, lot, v, tract, out),
            },
            Use::Meadow => self.bands(p, lot, v, tract, out),
            Use::Orchard => self.put(&p, Cloth::Plain(GroundInk::Meadow), tract, out),
            // Seedlings are set in grass, and it is years before they shade it out.
            Use::Planted => if plan.planted < SHADE_YEARS { self.open(p, None, tract, out) } else { self.put(&p, Cloth::Plain(GroundInk::ForestFloor), tract, out) },
            Use::Pasture => self.open(p, None, tract, out),
            Use::Wood => self.open(p, self.spread.kept_woods(plan.stock.held as f64), tract, out),
            // Yards, gardens and streets have ground of their own (`things::streets`). What is left
            // of a town's ground is its crofts and greens, drained long ago however wet it was.
            Use::Town => self.put(&p, Cloth::Plain(if lot.outer < 0.12 { GroundInk::Yard } else { GroundInk::Grass }), tract, out),
            // No tree shades a field that was given up yesterday.
            Use::Idle if plan.stock.come_up as f64 <= crate::woods::SCRUB => self.open(p, None, tract, out),
            Use::Wild | Use::Idle | Use::Common | Use::Site | Use::Way | Use::Water => self.open(p, self.spread.wild_woods(), tract, out),
        }
        out.tone = [0; 2];
    }

    /// The strip at the foot of a hedge. In the largest patch that has any it is told what lies beside it, for it is lost in
    /// that as one goes further off (`FAR_M` in `ground.wgsl`).
    fn foot(&self, piece: Poly, ink: GroundInk, what: Use, tract: TractId, out: &mut Laid) {
        let mut put = |p: Poly, beside: GroundInk| {
            out.tone = [1 + beside as u8, 0];
            self.put(&p, Cloth::Plain(ink), tract, out);
            out.tone = [0; 2];
        };
        match what {
            _ if self.scope.size < net::LAST_FINE => self.put(&piece, Cloth::Plain(ink), tract, out),
            Use::Pasture => self.spread.open(piece, None, &mut put),
            Use::Plough => put(piece, GroundInk::Grass),
            _ => put(piece, GroundInk::Meadow),
        }
    }

    /// An open field in strips. The whole village sows one field with one crop, for its cattle
    /// go over the stubble together; only here and there somebody has another. A strip is told
    /// from the next by its shade and by the balk of grass that nobody ploughs.
    #[allow(clippy::too_many_arguments)]
    fn strips(&self, piece: Poly, plan: &Plan, lot: &Lot, v: &Lean, from: f64, wide: f64, out: &mut Laid) {
        const BALK_M: f64 = 1.5;
        let (lo, hi) = piece.corners().iter().fold((f64::MAX, f64::MIN), |(lo, hi), c| { let x = v.at(*c); (lo.min(x), hi.max(x)) });
        let (first, last) = (((lo - from) / wide).floor() as i64, ((hi - from) / wide).floor() as i64);
        let mut left = Some(piece);
        for k in first..=last.min(first + 200) {
            let Some(p) = left else { return };
            let (more, strip) = p.cut(&v.plus(-(from + (k + 1) as f64 * wide)), Side::Zone);
            left = more;
            let Some(mut s) = strip else { continue };
            let key = lot.key.and(900).and(k as u64);
            out.tone = [lot.tone[0], shade(key)];
            if self.scope.size <= 1 {
                let (rest, balk) = s.cut(&v.plus(-(from + k as f64 * wide + BALK_M)), Side::Zone);
                if let Some(b) = balk { self.put(&b, Cloth::Plain(GroundInk::Meadow), plan.tract, out); }
                let Some(r) = rest else { continue };
                s = r;
            }
            let middle = from + (k as f64 + 0.5) * wide;
            let place = lot.odd(middle).unwrap_or(lot.place);
            let within = (lot.within(middle) * 255.0) as u8;
            self.stand(&s, Cloth::Plough { tract: plan.tract, place: (place * 65535.0) as u16, within }, plan.tract, out);
        }
    }

    /// A field in bands across its rows, for the plough goes over it band by band, and so does the
    /// scythe. While nothing is being done to it they all look alike.
    fn bands(&self, piece: Poly, lot: &Lot, v: &Lean, tract: TractId, out: &mut Laid) {
        let place = lot.at();
        let cloth = |v: f64| { let within = (lot.within(v) * 255.0) as u8; if lot.what == Use::Meadow { Cloth::Meadow { tract, place, within } } else { Cloth::Plough { tract, place, within } } };
        let n = match self.scope.size { 0 | 1 => lot.bands(BAND_M), 2 => lot.bands(BAND_M * 2.5), _ => 1 };
        let (from, wide) = (lot.reach[1], (lot.reach[3] - lot.reach[1]) / n as f64);
        let mut left = Some(piece);
        for k in 1..n {
            let Some(p) = left else { return };
            let (more, band) = p.cut(&v.plus(-(from + k as f64 * wide)), Side::Zone);
            left = more;
            if let Some(b) = band { self.stand(&b, cloth(from + (k as f64 - 0.5) * wide), tract, out); }
        }
        if let Some(b) = left { self.stand(&b, cloth(from + (n as f64 - 0.5) * wide), tract, out); }
    }

    /// Ground on which something may stand high. Near by it goes up with it, and where it ends it has
    /// a side: one sees how tall the corn is where it has been cut.
    fn stand(&self, piece: &Poly, cloth: Cloth, tract: TractId, out: &mut Laid) {
        let first = out.patch.ground.wears.len();
        self.put(piece, cloth, tract, out);
        if self.scope.size > 1 { return; }
        for w in &mut out.patch.ground.wears[first..] { *w |= GroundMesh::LIFTED; }
        let cloth = out.cloth(cloth);
        let tone = out.tone;
        for (a, b, made) in piece.edges() {
            if matches!(made, Side::Net | Side::Patch | Side::Region) { continue; }
            let looks = outward(a, b);
            let (ua, ub) = (self.up.at(a), self.up.at(b));
            let at = |out: &mut Laid, p: [f64; 2], up: f64, lift: bool| {
                let n = out.corner(Sheet::Ground, [p[0] as f32, up as f32, -p[1] as f32], looks, cloth, tone, tract);
                if lift { out.patch.ground.wears[n as usize] |= GroundMesh::LIFTED; }
                n
            };
            let c = [at(out, a, ua, true), at(out, a, ua, false), at(out, b, ub, false), at(out, b, ub, true)];
            out.patch.ground.corners.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
        }
    }

    /// Which edges of a piece of a field have a fence on them. Two fields share one.
    fn fence(&self, piece: &Poly, plan: &Plan, lot: &Lot, u: &Lean, v: &Lean, runs: &mut Vec<Run>) {
        for (a, b, side) in piece.edges() {
            let Some(inward) = Lean::left_of(a, b) else { continue };
            let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            // A step across the edge.
            let over = [middle[0] - inward.east * 1.5, middle[1] - inward.north * 1.5];
            let mine = match side {
                Side::Field(cut) if plan.fenced(lot, cut) => {
                    let other = plan.lot([u.at(over), v.at(over)]);
                    let on_more = plan.on_ground(cut, u, v).at(piece.middle()) > 0.0;
                    on_more || !other.is_some_and(|o| plan.fenced(o, cut))
                }
                Side::Tract => {
                    // Along a stream the water is fence enough.
                    let at = self.scope.sheet(over);
                    if self.scope.courses.bank(at).is_some_and(|b| b.off < 8.0) { continue; }
                    match self.scope.lot_at(at) {
                        Some((p, o)) => plan.tract < p.tract || o.fence == Fence::None,
                        None => !self.scope.is_wet(at),
                    }
                }
                _ => false,
            };
            if mine { runs.push(Run { a, b, up: [self.up.at(a), self.up.at(b)], fence: lot.fence, tract: plan.tract }); }
        }
    }

    // ------------------------------------------------------------ putting down

    fn looks_at(&self, p: [f64; 2]) -> [f32; 3] {
        let n = self.looks.map(|l| l.at(p));
        let long = maths::sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).max(1.0e-6);
        n.map(|x| (x / long) as f32)
    }

    fn put(&self, piece: &Poly, cloth: Cloth, tract: TractId, out: &mut Laid) {
        let cloth = out.cloth(cloth);
        let tone = out.tone;
        if out.is_open && self.spread.touches(WOODED) {
            // The net is too wide from here to cut woods out along their edges. The drawing finds them for every dot.
            let much = self.spread.lean(WOODED);
            flat(Sheet::Ground, piece, &self.up, &|p| self.looks_at(p), cloth | GroundMesh::WOODED, &|c| [(much.at(c).clamp(0.0, 1.0) * 255.0) as u8, tone[1]], tract, out);
        } else {
            flat(Sheet::Ground, piece, &self.up, &|p| self.looks_at(p), cloth, &|_| tone, tract, out);
        }
        self.cut_open(piece, tract, out);
    }

    /// At the edge of the region one sees that the land was cut out of a planet. The seam
    /// between two patches is hidden by the drawing, which lets the ground hang down there.
    fn cut_open(&self, piece: &Poly, tract: TractId, out: &mut Laid) {
        for (a, b, made) in piece.edges() {
            if made != Side::Region { continue; }
            let rock = out.cloth(Cloth::Plain(self.spread.rock()));
            self.cliff(a, b, rock, tract, out);
        }
    }

    fn put_water(&self, piece: &Poly, level: &Lean, tone: &dyn Fn([f64; 2]) -> [u8; 2], cloth: u16, tract: TractId, out: &mut Laid) {
        // A river down a slope looks the way the slope does, and is white where that is steep.
        let long = maths::hypot(maths::hypot(level.east, level.north), 1.0);
        let looks = [(-level.east / long) as f32, (1.0 / long) as f32, (level.north / long) as f32];
        flat(Sheet::Water, piece, level, &|_| looks, cloth, tone, tract, out);
    }

    /// The face of the cut round the region, down to below the sea.
    fn cliff(&self, a: [f64; 2], b: [f64; 2], cloth: u16, tract: TractId, out: &mut Laid) {
        const FOOT_M: f64 = -60.0;
        let looks = outward(a, b);
        let mut at = |p: [f64; 2], up: f64| out.corner(Sheet::Ground, [p[0] as f32, up as f32, -p[1] as f32], looks, cloth, [0; 2], tract);
        let (ua, ub) = (self.up.at(a), self.up.at(b));
        let c = [at(a, ua), at(a, FOOT_M.min(ua)), at(b, FOOT_M.min(ub)), at(b, ub)];
        out.patch.ground.corners.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
    }

    /// The ground below the ground: a sheet of plain earth a little deeper, so that where two
    /// cuts miss each other by a hair one sees earth and not the sky.
    fn below(&self, pieces: &[Poly], lines: &Lines, out: &mut Laid) {
        // Where somebody dug, it would lie in the hole.
        let dug = lines.works_near.as_ref().is_some_and(|n| n.meeting(self.around(pieces)).iter().any(|w| near::meet(lines.works[*w as usize].ring.around, self.around(pieces))));
        if dug { return; }
        let cloth = out.cloth(Cloth::Plain(GroundInk::Dirt));
        let up = self.up.plus(-0.7 * (1u32 << self.scope.size) as f64);
        for p in pieces { flat(Sheet::Ground, p, &up, &|c| self.looks_at(c), cloth, &|_| [0; 2], self.tract, out); }
    }
}

/// Puts a piece down as a fan of triangles. Each has corners of its own, so that no ink runs
/// into the next.
#[allow(clippy::too_many_arguments)]
fn flat(on: Sheet, piece: &Poly, up: &Lean, looks: &dyn Fn([f64; 2]) -> [f32; 3], cloth: u16, tone: &dyn Fn([f64; 2]) -> [u8; 2], tract: TractId, out: &mut Laid) {
    let mut first = 0;
    let n = piece.corners().len() as u32;
    for (i, p) in piece.corners().iter().enumerate() {
        let k = out.corner(on, [p[0] as f32, up.at(*p) as f32, -p[1] as f32], looks(*p), cloth, tone(*p), tract);
        if i == 0 { first = k; }
    }
    let corners = match on { Sheet::Ground => &mut out.patch.ground.corners, Sheet::Water => &mut out.patch.water.corners };
    for i in 1..n.saturating_sub(1) { corners.extend([first, first + i, first + i + 1]); }
}

/// Away from a piece at its edge from a to b, level.
fn outward(a: [f64; 2], b: [f64; 2]) -> [f32; 3] {
    Lean::left_of(a, b).map_or([0.0, 1.0, 0.0], |l| [-l.east as f32, 0.0, l.north as f32])
}

/// The sea round the region. It is like a model on a table: where the land was cut out the
/// water begins, pale along the cut and dark beyond. Nobody knows what weather there is, and it never freezes.
fn beyond(scope: &Scope, rim: &TakenRing, out: &mut Laid) {
    let side = side_m(scope.size);
    let here = [0.0, -side, side, 0.0];
    let close = rim.sides().any(|(a, b)| near::meet(round(a, b, 4000.0), here));
    let n = if close { 32 } else { 1 };
    let step = side / n as f64;
    let sea = out.cloth(Cloth::Plain(GroundInk::Shallow));
    for j in 0..n {
        for i in 0..n {
            let (x, y) = (i as f64 * step, -((j + 1) as f64) * step);
            let square = Poly::of(&[[x, y], [x + step, y], [x + step, y + step], [x, y + step]]);
            for p in part_by(vec![square], rim, Side::Region).1 {
                flat(Sheet::Water, &p, &Lean::even(0.0), &|_| [0.0, 1.0, 0.0], sea, &|c| GroundMesh::deep(scope.relief.rim.deep(scope.sheet(c))), NO_TRACT, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cut runs on through the land past the face that it was made for: a side hung from all of it stood in the grass by itself.
    #[test]
    fn a_step_is_as_long_as_what_was_dug() {
        let corners = vec![[0.0, 0.0], [10.0, 0.0], [0.0, 6.0]];
        let dug = Dug { ring: TakenRing { around: super::super::around(&corners), corners, ink: GroundInk::Paving }, up: Lean { east: 0.0, north: 0.0, level: 1.0 } };
        let [from, to] = dug.along([-10.0, 0.0], [30.0, 0.0]).expect("it lies along it");
        assert!((from - 0.25).abs() < 0.01 && (to - 0.5).abs() < 0.01, "{from} to {to}");
        // What only ends at it with a corner, or passes it by, has no side there.
        assert!(dug.along([0.0, 6.0], [-5.0, 9.0]).is_none() && dug.along([-10.0, -1.0], [30.0, -1.0]).is_none());
    }
}
