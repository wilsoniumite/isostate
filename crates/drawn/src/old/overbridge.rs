//! What carries a road, a lane or a canal over a railway's cutting: a bridge where the cutting is
//! deep enough for a train to go under it, an arch of the country's stone or brick, or a flat deck
//! where the line is younger than that; and where the cutting is too shallow for one, or the way
//! only cuts across its side, the earth left standing under the way.
//!
//! The way itself is drawn by the viewer, as a ribbon on the ground as it was before the cutting.
//! This stands under it: two faces from the way's edges down to the cutting, open where the trains
//! go, the underside between them, and a parapet along each edge. The opening goes by how far a
//! place is from the middle of the line, so a way that crosses aslant, or bends as it crosses, is
//! carried as any other.

use glam::{Vec2, Vec3};

use crate::old::colour::shade;
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::portal::Style;

/// What is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carried {
    Road,
    Lane,
    /// in a trough, its water up to near the brim
    Canal,
}

impl Carried {
    /// How far the faces stand apart, half of it.
    pub fn half(self) -> f32 {
        match self {
            Carried::Road => 0.0205,
            Carried::Lane => 0.0145,
            Carried::Canal => 0.0165,
        }
    }
}

/// A way's passage over a cutting.
#[derive(Clone, Copy, Debug)]
pub struct Overbridge<'a> {
    pub carried: Carried,
    /// the year the cutting was dug, and the bridge with it
    pub built: i32,
    /// it lies in the hills, where they build in stone
    pub upland: bool,
    /// the way's middle line from the ground on one side to the ground on the other, at its surface
    pub way: &'a [Vec3],
    /// the middle of the line under it, at its bed
    pub line: &'a [Vec3],
    pub detail: Detail,
}

/// Half the opening, and the least height it must have for a train to go through.
pub(crate) const OPEN: f32 = 0.033;
pub(crate) const CLEAR: f32 = 0.032;
/// The highest an opening is built: more is wall.
pub(crate) const TALL: f32 = 0.046;
/// What the way lies on, over the opening's crown.
pub(crate) const DECK: f32 = 0.005;
/// How high a parapet stands, and how thick it is.
pub(crate) const PARAPET: (f32, f32) = (0.0055, 0.0026);

/// How far a place is from the line, and the height of the line's bed there.
pub(crate) fn from_line(line: &[Vec3], p: Vec2) -> (f32, f32) {
    line.windows(2)
        .map(|w| {
            let (a, b) = (Vec2::new(w[0].x, w[0].z), Vec2::new(w[1].x, w[1].z));
            let t = ((p - a).dot(b - a) / a.distance_squared(b).max(1e-12)).clamp(0.0, 1.0);
            (p.distance(a.lerp(b, t)), w[0].y + (w[1].y - w[0].y) * t)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or((f32::MAX, 0.0))
}

impl Overbridge<'_> {
    /// Whether trains go under it: it goes over the line, and high enough. (Otherwise the earth
    /// stands under the way, and the track runs through it at the way's own level, or beside it.)
    pub fn spans(&self) -> bool {
        let over = self.cuts().into_iter().map(|p| (from_line(self.line, Vec2::new(p.x, p.z)), p.y));
        over.min_by(|a, b| a.0 .0.total_cmp(&b.0 .0)).is_some_and(|((d, bed), y)| d < 0.5 * OPEN && y - DECK - bed >= CLEAR)
    }

    /// The way in short lengths, so that the arch is round.
    pub(crate) fn cuts(&self) -> Vec<Vec3> {
        let step = if self.detail == Detail::Far { 0.02 } else { 0.0075 };
        let mut out = Vec::new();
        for (i, w) in self.way.windows(2).enumerate() {
            let n = ((w[0].distance(w[1]) / step).ceil() as usize).max(1);
            out.extend((usize::from(i > 0)..=n).map(|k| w[0].lerp(w[1], k as f32 / n as f32)));
        }
        out
    }

    /// How high the underside is over a place: the opening's, or the ground's under the cutting's floor.
    pub(crate) fn under(&self, p: Vec2, top: f32, spans: bool) -> f32 {
        let (d, bed) = from_line(self.line, p);
        let foot = bed - 0.004;
        if !spans || d >= OPEN {
            return foot.min(top - DECK);
        }
        let crown = (top - DECK - bed).min(TALL);
        let k = match Style::of(self.built) {
            // an arch from low on its walls, or a flat deck
            Style::Dressed => 0.45 + 0.55 * (1.0 - (d / OPEN).powi(2)).max(0.0).sqrt(),
            _ => 1.0,
        };
        bed + crown * k
    }
}

/// Draw it.
pub fn overbridge(solid: &mut MeshBuf, b: &Overbridge, pal: &Palette) {
    if b.way.len() < 2 {
        return;
    }
    let spans = b.spans();
    let style = Style::of(b.built);
    let wall = match style {
        _ if !spans => *pal.rail.bank_scree,
        Style::Dressed if b.upland => shade(*pal.rail.stone, 0.62),
        Style::Dressed => *pal.rail.viaduct_brick,
        _ => shade(*pal.modern.concrete, 1.08),
    };
    let half = b.carried.half();
    // at each cut, the way there and which way its side lies
    let mut cuts: Vec<(Vec3, Vec2)> = b.cuts().into_iter().map(|p| (p, Vec2::ZERO)).collect();
    let n = cuts.len();
    for i in 0..n {
        let d = cuts[(i + 1).min(n - 1)].0 - cuts[i.saturating_sub(1)].0;
        let along = Vec2::new(d.x, d.z).normalize_or(Vec2::X);
        cuts[i].1 = Vec2::new(-along.y, along.x);
    }
    // the two edges of each cut: over, and the underside's height there
    let at = |i: usize, out: f32, y: f32| {
        let (p, side) = cuts[i];
        Vec3::new(p.x + side.x * out, y, p.z + side.y * out)
    };
    let low = |i: usize, out: f32| {
        let p = at(i, out, 0.0);
        b.under(Vec2::new(p.x, p.z), cuts[i].0.y, spans)
    };
    let under = shade(wall, 0.62);
    for i in 0..n - 1 {
        let (t0, t1) = (cuts[i].0.y - 0.0006, cuts[i + 1].0.y - 0.0006);
        for s in [-1.0f32, 1.0] {
            let e = half * s;
            let (l0, l1) = (low(i, e), low(i + 1, e));
            let (up0, up1) = if spans { (t0 + PARAPET.0, t1 + PARAPET.0) } else { (t0, t1) };
            let out = Vec3::new(cuts[i].1.x, 0.0, cuts[i].1.y) * s;
            let face = if out.x - out.z > 0.05 { shade(wall, 0.88) } else { wall };
            let foot = shade(face, 0.86);
            solid.quad_toward([at(i, e, l0), at(i + 1, e, l1), at(i + 1, e, up1), at(i, e, up0)], [foot, foot, face, face], out);
            if spans {
                let e1 = e - PARAPET.1 * s;
                solid.quad_toward([at(i, e, up0), at(i + 1, e, up1), at(i + 1, e1, up1), at(i, e1, up0)], [shade(wall, 1.12); 4], Vec3::Y);
                solid.quad_toward([at(i, e1, t0), at(i + 1, e1, t1), at(i + 1, e1, up1), at(i, e1, up0)], [shade(face, 0.95); 4], -out);
            }
        }
        // the earth or the deck under the way's own ribbon, which is not as wide
        solid.quad_toward([at(i, -half, t0), at(i + 1, -half, t1), at(i + 1, half, t1), at(i, half, t0)], [shade(wall, 1.04); 4], Vec3::Y);
        if spans {
            let q = [at(i, -half, low(i, -half)), at(i + 1, -half, low(i + 1, -half)), at(i + 1, half, low(i + 1, half)), at(i, half, low(i, half))];
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            // toward the middle of the line, and down
            let to = b.line.iter().copied().min_by(|p, r| p.distance_squared(mid).total_cmp(&r.distance_squared(mid))).unwrap_or(mid) - mid;
            solid.quad_toward(q, [under; 4], Vec3::new(to.x, to.y.min(-1e-3), to.z));
        }
    }
    // the parapets' ends
    if spans {
        for (i, back) in [(0, 1), (n - 1, n - 2)] {
            for s in [-1.0f32, 1.0] {
                let (e, e1, t) = (half * s, (half - PARAPET.1) * s, cuts[i].0.y - 0.0006);
                solid.quad_toward([at(i, e, t - 0.008), at(i, e1, t - 0.008), at(i, e1, t + PARAPET.0), at(i, e, t + PARAPET.0)], [shade(wall, 0.92); 4], cuts[i].0 - cuts[back].0);
            }
        }
    }
}
