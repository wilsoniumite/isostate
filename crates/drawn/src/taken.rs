//! From the old map's measure and its way round into those of the kit.
//!
//! The old generators build in cells of a map of 2 km, with a storey of 0.0205. The kit counts in
//! metres, with a storey of 2.8. One number takes one into the other.

use crate::old::{MeshBuf, Model, Rgba};
use kit::{Behaves, Dye, Mesh};

/// Metres to one unit of the old map.
pub(crate) const METRE: f32 = 136.6;
/// So many metres in the old map's measure.
pub(crate) fn units(m: f32) -> f32 { m / METRE }

/// What stands in the fourth number of an old colour. It says how a surface behaves, and the
/// colour carries it along through every shade and mixture. The first four are the old palette's
/// own words for what winter does (`old::colour::settles`), the others are put in by `stuff`.
pub(crate) mod marks {
    pub const LEAF: f32 = 2.0;
    pub const GLASS: f32 = 3.0;
    pub const METAL: f32 = 4.0;
    pub const GLOWING: f32 = 5.0;
    pub const NEEDLES: f32 = 6.0;
    /// Belongs to the ground round a thing and not to the thing: left out.
    pub const LEFT_OUT: f32 = 9.0;
}

fn behaves(mark: f32) -> Behaves {
    match mark {
        m if m == marks::LEAF => Behaves::Leaf,
        m if m == marks::GLASS => Behaves::Glass,
        m if m == marks::METAL => Behaves::Metal,
        m if m == marks::GLOWING => Behaves::Glowing,
        m if m == marks::NEEDLES => Behaves::Needles,
        m if m == crate::old::colour::settles::ICE => Behaves::Freezes,
        m if m == crate::old::colour::settles::NOTHING => Behaves::Bare,
        _ => Behaves::Plain,
    }
}

/// From an amount of light to the way it is written on a page.
fn written(light: f32) -> u8 {
    let c = light.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round() as u8
}

/// A colour of the old palette with its mark, as one of the kit.
pub(crate) fn dye(c: Rgba) -> Dye { Dye::Own([written(c[0]), written(c[1]), written(c[2])], behaves(c[3])) }

/// Which way round a thing was built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Faces {
    /// Its front to +z, as buildings have it.
    Front,
    /// Its nose to +x, as whatever goes or walks.
    Nose,
}

/// How a mesh of the old map is taken over.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Taking {
    pub faces: Faces,
    /// Metres to a unit, across and up.
    pub scale: [f32; 2],
    /// Moved by so much before it is turned, in the old measure.
    pub shift: [f32; 3],
    /// The other way round, as a pair of houses has its doors side by side.
    pub mirrored: bool,
    /// Nothing reaches further to the left and to the right than this, in the kit's own metres: a
    /// house has no eaves over the wall it shares with its neighbour.
    pub within: [f32; 2],
    /// Snow never lies on it: whatever moves shakes it off.
    pub bare: bool,
}

impl Taking {
    pub fn front() -> Taking { Taking { faces: Faces::Front, scale: [METRE; 2], shift: [0.0; 3], mirrored: false, within: [f32::MIN, f32::MAX], bare: false } }
    pub fn nose() -> Taking { Taking { faces: Faces::Nose, bare: true, ..Taking::front() } }
    pub fn scaled(self, by: f32) -> Taking { Taking { scale: self.scale.map(|s| s * by), ..self } }
    pub fn moved(self, x: f32, y: f32, z: f32) -> Taking { Taking { shift: [x, y, z], ..self } }

    fn point(&self, p: [f32; 3]) -> [f32; 3] {
        let [x, y, z] = [p[0] + self.shift[0], p[1] + self.shift[1], p[2] + self.shift[2]];
        let x = if self.mirrored { -x } else { x };
        let [a, b] = self.turned(x, z);
        [(a * self.scale[0]).clamp(self.within[0], self.within[1]), y * self.scale[1], b * self.scale[0]]
    }
    fn turned(&self, x: f32, z: f32) -> [f32; 2] {
        match self.faces { Faces::Front => [-x, -z], Faces::Nose => [z, -x] }
    }
    fn face(&self, n: [f32; 3]) -> [f32; 3] {
        let x = if self.mirrored { -n[0] } else { n[0] };
        let [a, b] = self.turned(x, n[2]);
        [a, n[1], b]
    }

    /// Adds what was built to a mesh, but for what is left out and what `keep` does not want.
    /// `tint` has the last word on a colour.
    pub fn add(&self, from: &MeshBuf, out: &mut Mesh, tint: impl Fn(Rgba) -> Rgba, keep: impl Fn(&[[f32; 3]; 3]) -> bool) {
        let mut mine = vec![u32::MAX; from.pos.len()];
        for t in from.idx.chunks_exact(3) {
            let at = [t[0], t[1], t[2]].map(|i| i as usize);
            if from.col[at[0]][3] == marks::LEFT_OUT || !keep(&at.map(|i| from.pos[i])) { continue; }
            let placed = at.map(|i| self.point(from.pos[i]));
            if is_flat(&placed) { continue; }
            let order = if self.mirrored { [0, 2, 1] } else { [0, 1, 2] };
            for k in order {
                let i = at[k];
                if mine[i] == u32::MAX {
                    mine[i] = out.points.len() as u32;
                    let c = tint(from.col[i]);
                    let how = match behaves(c[3]) { Behaves::Plain if self.bare => Behaves::Bare, how => how };
                    out.points.push(placed[k]);
                    out.faces.push(self.face(from.nrm[i]));
                    out.dyes.push(Dye::Own([written(c[0]), written(c[1]), written(c[2])], how));
                }
                out.corners.push(mine[i]);
            }
        }
    }

    pub fn plain(&self, from: &MeshBuf, out: &mut Mesh) { self.add(from, out, |c| c, |_| true); }

    /// All that is solid of a model, and what lies flat under it. Its smoke is left behind, because
    /// the scene knows what is burnt there and the drawing lets it rise.
    pub fn model(&self, m: &Model) -> Mesh {
        let mut out = Mesh::default();
        self.plain(&m.flat, &mut out);
        self.plain(&m.solid, &mut out);
        out
    }
}

/// The middle of what was built comes to stand on nought.
pub(crate) fn centred(b: &MeshBuf, t: Taking) -> Option<Taking> {
    let (lo, hi) = b.bounds()?;
    Some(Taking { shift: [-(lo.x + hi.x) * 0.5, 0.0, -(lo.z + hi.z) * 0.5], ..t })
}

/// As large as there is room for: wide, deep and tall in metres. A height of nought means as tall as
/// it comes when it is made so wide.
pub(crate) fn into(b: &MeshBuf, t: Taking, [wide, deep, tall]: [f32; 3]) -> Option<Taking> {
    let (lo, hi) = b.bounds()?;
    let across = (wide / (hi.x - lo.x)).min(deep / (hi.z - lo.z));
    Some(Taking { scale: [across, if tall > 0.0 { tall / hi.y } else { across }], ..t })
}

/// The same for what is taken over already.
pub(crate) fn to_the_middle(m: &mut Mesh) {
    let span = |k: usize| { let (lo, hi) = m.points.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[k]), h.max(p[k]))); (lo + hi) * 0.5 };
    let (x, z) = (span(0), span(2));
    for p in &mut m.points { p[0] -= x; p[2] -= z; }
}

/// Has a triangle no face at all, as where eaves were folded back into a wall?
fn is_flat(p: &[[f32; 3]; 3]) -> bool {
    let [a, b, c] = p.map(glam::Vec3::from_array);
    (b - a).cross(c - a).length_squared() < 1e-9
}
