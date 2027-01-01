//! Which patches are wanted: small ones near the eye, larger ones further off, each four
//! times as much ground as the last. And which of those that are ready is seen where, so that
//! there is never a hole and never two patches in one place.

use crate::ground::{LARGEST, bounds_of, side_m, detail_of};
use crate::{Eye, PatchKey};
use base::Spot;
use base::geo::Bounds;
use glam::{DVec3, dvec3};
use land::{Land, Terrain};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// A patch is taken apart when the eye is nearer to it than so many of its sides.
const NEARER: f64 = 1.6;
/// How far out at sea the picture goes on, in patches of the largest size.
const OUT_AT_SEA: i32 = 1;

pub(crate) fn key(x: i32, y: i32, size: u8) -> PatchKey { PatchKey { x, y, detail: detail_of(size), size } }

/// The four patches that cover the same ground.
pub(crate) fn children(k: PatchKey) -> [PatchKey; 4] {
    let s = k.size - 1;
    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| key(k.x * 2 + i, k.y * 2 + j, s))
}

/// The largest patches that hold the region and some sea round it.
pub(crate) fn roots(land: &Land) -> Vec<PatchKey> {
    let b: Bounds = land.region.outline.bounds();
    if b.lo.x > b.hi.x { return Vec::new(); }
    let side = side_m(LARGEST);
    let cell = |cm: i32| (cm as f64 / 100.0 / side).floor() as i32;
    let mut out = Vec::new();
    for y in cell(b.lo.y) - OUT_AT_SEA..=cell(b.hi.y) + OUT_AT_SEA {
        for x in cell(b.lo.x) - OUT_AT_SEA..=cell(b.hi.x) + OUT_AT_SEA { out.push(key(x, y, LARGEST)); }
    }
    out
}

/// Where the eye is and what it can see, in metres: x east, y up as drawn, z north.
pub(crate) struct Watch { pub stands: DVec3, ground: f64, sides: [DVec3; 4], hills: f64, highs: Arc<Highs> }

/// How high the land of a region lies, for whoever asks of thousands of patches with every picture whether they are in
/// view.
#[derive(Default)]
pub(crate) struct Highs {
    terrain: Arc<Terrain>,
    /// Its highest summit, in metres.
    top: f64,
    /// The middle of each patch that had to be looked up.
    known: Mutex<BTreeMap<PatchKey, f64>>,
}

impl Highs {
    pub fn of(terrain: &Arc<Terrain>) -> Highs { Highs { terrain: terrain.clone(), top: terrain.height_m.iter().fold(0.0f32, |a, b| a.max(*b)) as f64, known: Mutex::default() } }
    fn middle_of(&self, k: PatchKey, at: [f64; 2]) -> f64 {
        let look = || self.terrain.height_at(Spot::from_m(at[0], at[1])).map_or(0.0, |h| h.max(0.0));
        self.known.lock().map_or(0.0, |mut all| *all.entry(k).or_insert_with(look))
    }
}

impl Watch {
    pub fn of(eye: &Eye, land: &Land, hills: f32, highs: &Arc<Highs>) -> Watch {
        let ground = crate::pick::looked_at_m(land, eye.at) * hills as f64;
        let v = crate::pick::aim::Aim::of(eye, ground);
        Watch { stands: v.stands, ground, sides: v.sides(), hills: hills as f64, highs: highs.clone() }
    }
    /// Metres from the eye to the nearest ground of a patch.
    fn far(&self, k: PatchKey) -> f64 {
        let b = bounds_of(k);
        let ((w, s), (e, n)) = (b.lo.m(), b.hi.m());
        let dx = (w - self.stands.x).max(self.stands.x - e).max(0.0);
        let dy = (s - self.stands.z).max(self.stands.z - n).max(0.0);
        let up = self.stands.y - self.ground;
        (dx * dx + dy * dy + up * up).sqrt()
    }
    pub fn parts(&self, k: PatchKey) -> bool { k.size > 0 && self.far(k) < side_m(k.size) * NEARER }
    /// The size of the patch in which a spot is shown, metres east and north.
    pub fn size_at(&self, at: [f64; 2]) -> u8 {
        let mut size = LARGEST;
        let there = |size: u8| key((at[0] / side_m(size)).floor() as i32, (at[1] / side_m(size)).floor() as i32, size);
        while self.parts(there(size)) { size -= 1; }
        size
    }
    pub fn sees(&self, k: PatchKey) -> bool {
        let b = bounds_of(k);
        let ((w, s), (e, n)) = (b.lo.m(), b.hi.m());
        let side = e - w;
        let (x, y) = ((w + e) / 2.0, (s + n) / 2.0);
        // Parts of it stand higher than its middle, and by more the wider the patch.
        let round = side * 0.71 + side.min(4000.0) * 0.4;
        let inside = |o: &DVec3, high: f64| o.dot(dvec3(x, high * self.hills, y) - self.stands) + round > 0.0;
        // At the height of its own ground: a mountain close before the eye stands far above the ground looked at, and
        // was taken for out of view. That height is looked up only where it matters.
        let (low, top) = (self.sides.map(|o| inside(&o, 0.0)), self.sides.map(|o| inside(&o, self.highs.top)));
        if low.iter().zip(&top).any(|(a, b)| !a && !b) { return false; }
        if low.iter().chain(&top).all(|a| *a) { return true; }
        let high = self.highs.middle_of(k, [x, y]);
        self.sides.iter().all(|o| inside(o, high))
    }
    /// How soon a patch is wanted: what is in view first, and what fills the most of the picture first.
    pub fn urgent(&self, k: PatchKey) -> (bool, i64) {
        let ((w, s), (e, n)) = { let b = bounds_of(k); (b.lo.m(), b.hi.m()) };
        let up = (self.stands.y - self.ground).max(1.0);
        let far = ((((w + e) / 2.0 - self.stands.x).powi(2) + ((s + n) / 2.0 - self.stands.z).powi(2)) + up * up).sqrt();
        let fills = ((e - w) / far).powi(2) * up / far;
        (!self.sees(k), (-1000.0 * fills) as i64)
    }
}

/// The patches that cover the ground as finely as the eye asks.
pub(crate) fn wanted(roots: &[PatchKey], watch: &Watch) -> Vec<PatchKey> {
    fn go(k: PatchKey, watch: &Watch, out: &mut Vec<PatchKey>) {
        if watch.parts(k) { for c in children(k) { go(c, watch, out); } } else { out.push(k); }
    }
    let mut out = Vec::new();
    for r in roots { go(*r, watch, &mut out); }
    out
}

/// The larger patches that hold those wanted, the smallest of them first. They are made when there
/// is nothing else to do, and lie ready for an eye that moves faster than the fine ones can be
/// made: without them the picture would fall back to the coarsest of all.
pub(crate) fn behind(wanted: &[PatchKey]) -> Vec<PatchKey> {
    let mut out: Vec<PatchKey> = Vec::new();
    let mut last: Vec<PatchKey> = wanted.to_vec();
    while !last.is_empty() {
        let mut up: Vec<PatchKey> = last.iter().filter(|k| k.size < LARGEST).map(|k| key(k.x.div_euclid(2), k.y.div_euclid(2), k.size + 1)).collect();
        up.sort_unstable();
        up.dedup();
        out.extend(up.iter().filter(|k| !wanted.contains(k)));
        last = up;
    }
    out.sort_by_key(|k| (k.size, *k));
    out.dedup();
    out
}

/// A patch is told from another by eighths of its side and no closer: three halvings.
const HALVINGS: u8 = 3;

/// What is seen where: a patch, and the square of ground in which it is seen, which has a key as well.
/// Where the patch that is wanted is not ready, smaller ones stand in for it as far as there are any, and
/// else the larger one that holds it, in that square alone. So whatever is missing is coarse for a moment,
/// and nothing round it waits for it or goes back to being coarse because of it.
pub(crate) fn seen(roots: &[PatchKey], watch: &Watch, ready: &dyn Fn(PatchKey) -> bool) -> Vec<(PatchKey, PatchKey)> {
    let mut out = Vec::new();
    for r in roots { fill(*r, None, watch, ready, &mut out); }
    out
}

fn fill(k: PatchKey, above: Option<PatchKey>, watch: &Watch, ready: &dyn Fn(PatchKey) -> bool, out: &mut Vec<(PatchKey, PatchKey)>) {
    if !watch.parts(k) { return stand_in(k, above, HALVINGS, watch, ready, out); }
    let first = out.len();
    let above = if ready(k) { Some(k) } else { above };
    for c in children(k) { fill(c, above, watch, ready, out); }
    join(k, first, watch, out);
}

fn stand_in(k: PatchKey, above: Option<PatchKey>, deep: u8, watch: &Watch, ready: &dyn Fn(PatchKey) -> bool, out: &mut Vec<(PatchKey, PatchKey)>) {
    if ready(k) { return out.push((k, k)); }
    if deep == 0 || k.size == 0 { return out.extend(above.map(|a| (a, k))); }
    let first = out.len();
    for c in children(k) { stand_in(c, above, deep - 1, watch, ready, out); }
    join(k, first, watch, out);
}

/// Makes one square of what was found for the quarters of one, where they show the same larger patch, or
/// where the parts of it would be smaller than it can be told by. Such a part that is out of view is left
/// empty instead: what is in view round it stays as fine as it is.
fn join(k: PatchKey, first: usize, watch: &Watch, out: &mut Vec<(PatchKey, PatchKey)>) {
    let too_small = |(of, at): &(PatchKey, PatchKey)| of.size > at.size + HALVINGS;
    if out[first..].iter().any(too_small) {
        let rest = out.split_off(first);
        out.extend(rest.into_iter().filter(|p| !too_small(p) || watch.sees(p.1)));
    }
    let own = &out[first..];
    let small = own.iter().find(|p| too_small(p)).map(|p| p.0);
    let alike = own.first().map(|p| p.0).filter(|of| own.len() == 4 && own.iter().all(|(o, at)| o == of && at != of && at.size + 1 == k.size));
    if let Some(of) = small.or(alike) {
        out.truncate(first);
        out.push((of, k));
    }
}

/// The larger patch of such a size that holds this one.
pub(crate) fn holder(k: PatchKey, size: u8) -> PatchKey {
    let by = size.saturating_sub(k.size);
    key(k.x >> by, k.y >> by, k.size + by)
}
