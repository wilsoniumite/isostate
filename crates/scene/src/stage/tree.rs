//! Which patches are wanted: small ones near the eye, larger ones further off, each four
//! times as much ground as the last. And which of those that are ready are shown, so that
//! there is never a hole and never two patches in one place.

use crate::ground::{LARGEST, bounds_of, side_m, detail_of};
use crate::{Eye, PatchKey};
use base::geo::Bounds;
use glam::{DVec3, dvec3};
use land::Land;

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
#[derive(Clone, Copy, Debug)]
pub(crate) struct Watch { pub stands: DVec3, ground: f64, sides: [DVec3; 4] }

impl Watch {
    pub fn of(eye: &Eye, land: &Land, hills: f32) -> Watch {
        let ground = land.height(base::Spot::from_m(eye.at[0], eye.at[1])) as f64 * hills as f64;
        let v = crate::pick::aim::Aim::of(eye, ground);
        Watch { stands: v.stands, ground, sides: v.sides() }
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
        let middle = dvec3((w + e) / 2.0, self.ground, (s + n) / 2.0) - self.stands;
        // Mountains stand higher than the ground looked at, and by more the wider the patch.
        let round = side * 0.71 + side.min(4000.0) * 0.4;
        self.sides.iter().all(|o| o.dot(middle) + round > 0.0)
    }
    /// How soon a patch is wanted: what is in view first, the nearest first.
    pub fn urgent(&self, k: PatchKey) -> (bool, i64) { (!self.sees(k), self.far(k) as i64 / 50) }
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

/// What is shown: the patches wanted, and where one is not ready the larger one that holds it
/// or the smaller ones it holds. One that is out of view and not ready holds up nothing.
pub(crate) fn shown(roots: &[PatchKey], watch: &Watch, ready: &dyn Fn(PatchKey) -> bool) -> Vec<PatchKey> {
    let mut out = Vec::new();
    for r in roots { cover(*r, watch, ready, &mut out); }
    out
}

fn cover(k: PatchKey, watch: &Watch, ready: &dyn Fn(PatchKey) -> bool, out: &mut Vec<PatchKey>) -> bool {
    let n = out.len();
    if !watch.parts(k) {
        if finer(k, ready, out) { return true; }
        out.truncate(n);
        return !watch.sees(k);
    }
    let mut whole = true;
    for c in children(k) { whole &= cover(c, watch, ready, out); }
    if whole { return true; }
    if ready(k) {
        out.truncate(n);
        out.push(k);
        return true;
    }
    false
}

fn finer(k: PatchKey, ready: &dyn Fn(PatchKey) -> bool, out: &mut Vec<PatchKey>) -> bool {
    if ready(k) {
        out.push(k);
        return true;
    }
    k.size > 0 && children(k).into_iter().all(|c| finer(c, ready, out))
}
