//! Trees and bushes: the broadleaves and conifers of the woods, the smaller
//! trees of the hedgerows, and the gorse and broom of the heath.
//!
//! A tree has no age yet: the simulation's woods are a share of a cell, and
//! every tree slot in a wood is drawn full grown. `size` only varies them.
//!
//! A broadleaf tree has two forms, and both are built every time: its crown
//! of leaves, and the bare limbs it shows when they are down. They go into
//! different buffers of a `Greenery`, so that the viewer can turn the leaves
//! through the year and change one form for the other by showing and hiding,
//! without building anything again (`in_leaf` says which is to be seen).
//! Conifers, gorse and broom keep their green, and stay as they are.

use glam::Vec3;

use crate::old::colour::{pick, shade, Rgba};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::site::Site;

/// What trees and bushes are built into: four buffers, as the viewer draws
/// each its own way through the year.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Greenery {
    /// trunks, conifers and bushes: the same all year
    pub evergreen: MeshBuf,
    /// the crowns of the broadleaf trees, which turn with the seasons and
    /// are not drawn while the leaves are down
    pub leaves: MeshBuf,
    /// the bare limbs of the broadleaf trees, drawn only while the leaves
    /// are down. They are flat blades seen from both sides.
    pub bare: MeshBuf,
    /// the flowers of a tree that is covered in them for a few weeks of the
    /// year, over its crown (the wattle's gold in late winter), or its fruit
    /// while it ripens (the date palm's dates, from August to October):
    /// drawn only in those weeks, by its place's months (the viewer's
    /// catalogue, `Plant::blooms`)
    pub blossom: MeshBuf,
}

impl Greenery {
    pub fn parts(&self) -> [&MeshBuf; 4] {
        [&self.evergreen, &self.leaves, &self.bare, &self.blossom]
    }

    pub fn parts_mut(&mut self) -> [&mut MeshBuf; 4] {
        [&mut self.evergreen, &mut self.leaves, &mut self.bare, &mut self.blossom]
    }

    pub fn is_empty(&self) -> bool {
        self.parts().into_iter().all(|b| b.is_empty())
    }
}

/// The island's broadleaf trees are in this many groups, each coming into
/// leaf and shedding at a time of its own, so that a wood turns over some
/// weeks and not in a day.
pub const LEAF_GROUPS: usize = 4;

/// The group a tree is in, by a number of its own from 0 to 1.
pub fn leaf_group(v: f32) -> usize {
    ((v * 53.7).fract() * LEAF_GROUPS as f32) as usize % LEAF_GROUPS
}

/// Whether the trees of a group are in leaf at a phase of the year (0
/// midwinter, 0.25 spring, 0.5 midsummer, 0.75 autumn): the buds break from
/// the middle of March and the last leaves are down by the end of November.
pub fn in_leaf(phase: f32, group: usize) -> bool {
    let late = 0.06 * (group % LEAF_GROUPS) as f32 / LEAF_GROUPS as f32;
    let phase = phase.rem_euclid(1.0);
    phase >= 0.19 + late && phase < 0.84 + late
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Broadleaf,
    Conifer,
}

/// A tree of the woods and fields.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub species: Species,
    /// 1 is a tree 0.11 units tall, which is more than a four-storey house; the woods run from 0.85 to 1.25
    pub size: f32,
    /// which of the species' greens it takes, from 0 to 1
    pub tint: f32,
    /// how its crown is turned, in radians, so that no two look alike
    pub turn: f32,
}

/// A tree: a trunk under a lumpy ball of leaves (and the bare limbs that
/// show when they are down), or under two cones for a conifer.
pub fn tree(green: &mut Greenery, site: &Site, t: &Tree, pal: &Palette) {
    let (p, s) = (site.origin, t.size);
    let trunk = *pal.foliage.trunk;
    match t.species {
        Species::Conifer => {
            let g = pick(&pal.foliage.conifer, t.tint);
            let b = &mut green.evergreen;
            b.frustum(p, 0.007 * s, 0.005 * s, 0.025 * s, 3, trunk, None);
            b.frustum(p + Vec3::Y * 0.02 * s, 0.048 * s, 0.0, 0.085 * s, 6, g, None);
            b.frustum(p + Vec3::Y * 0.062 * s, 0.035 * s, 0.0, 0.065 * s, 5, shade(g, 1.08), None);
        }
        Species::Broadleaf => {
            let g = pick(&pal.foliage.broadleaf, t.tint);
            // the trunk runs up through the crown to a point, as the leader of the bare tree
            green.evergreen.frustum(p, 0.009 * s, 0.0, 0.104 * s, 3, trunk, None);
            green.leaves.ball(p + Vec3::Y * 0.062 * s, 0.06 * s, 0.05 * s, 5, 3, g, t.turn);
            limbs(&mut green.bare, p, s, t.turn, *pal.foliage.bare_limb);
        }
    }
}

/// A hedgerow tree: a smaller, plainer broadleaf, as there are many of them.
/// `tint` may run past 1; it goes round the greens again.
pub fn hedge_tree(green: &mut Greenery, site: &Site, size: f32, tint: f32, turn: f32, pal: &Palette) {
    let (p, s) = (site.origin, size);
    let g = pick(&pal.foliage.broadleaf, tint);
    green.evergreen.frustum(p, 0.007 * s, 0.0, 0.088 * s, 3, *pal.foliage.trunk, None);
    green.leaves.ball(p + Vec3::Y * 0.056 * s, 0.056 * s, 0.042 * s, 5, 3, g, turn);
    limbs(&mut green.bare, p, s * 0.9, turn, *pal.foliage.bare_limb);
}

/// A low bush on the heath: gorse for the lower half of `v`, broom for the upper.
pub fn bush(green: &mut Greenery, site: &Site, v: f32, turn: f32, pal: &Palette) {
    let col = if v < 0.5 { *pal.foliage.gorse } else { *pal.foliage.broom };
    green.evergreen.ball(site.origin + Vec3::Y * 0.012, 0.022 + 0.01 * v, 0.014, 5, 2, col, turn);
}

/// How many limbs a bare tree shows: four boughs off the trunk, and a lesser
/// limb forking from each of the lower three.
pub(crate) const LIMBS: usize = 7;
pub(crate) const BOUGHS: usize = 4;

/// The limbs of a bare broadleaf tree of size `s` standing at `p`: slim
/// tapered blades. The boughs leave the trunk at different heights and
/// turns, the lower ones longer and nearer level, and reach as far as the
/// crown does in leaf; a lesser limb forks upward from each of the lower
/// ones, so that they cross as they are seen and the tree keeps the outline
/// of its crown. A blade is one triangle, drawn from both sides.
pub fn limbs(bare: &mut MeshBuf, p: Vec3, s: f32, turn: f32, col: Rgba) {
    let place = placed(p, s, turn);
    for l in shape_of(turn) {
        bare.tri(place(l.corners[0]), place(l.corners[1]), place(l.corners[2]), shade(col, l.shade));
    }
}

/// The tips of the limbs that `limbs` draws for the same tree: where a tree that flowers while
/// it is bare carries its flowers (flora.rs, the ipê).
pub(crate) fn limb_tips(p: Vec3, s: f32, turn: f32) -> [Vec3; LIMBS] {
    let place = placed(p, s, turn);
    shape_of(turn).map(|l| place(l.corners[2]))
}

/// Which shape of bare tree a tree turned by `turn` has.
pub(crate) fn shape_of(turn: f32) -> &'static [Limb; LIMBS] {
    // there are tens of thousands of trees, so the limbs of a tree of size 1 are worked out
    // once, in a few shapes, and each tree turns and scales one of them
    static SHAPES: std::sync::OnceLock<[[Limb; LIMBS]; LIMB_SHAPES]> = std::sync::OnceLock::new();
    &SHAPES.get_or_init(|| std::array::from_fn(bare_tree))[(turn.abs() * 5.0) as usize % LIMB_SHAPES]
}

/// Where a point of a bare tree of size 1 at the origin goes on a tree of size `s` at `p`, turned
/// by `turn`: the same turn about the upright as a site's yaw.
pub(crate) fn placed(p: Vec3, s: f32, turn: f32) -> impl Fn(Vec3) -> Vec3 {
    let (sin, cos) = turn.sin_cos();
    move |v: Vec3| p + Vec3::new(v.x * cos + v.z * sin, v.y, -v.x * sin + v.z * cos) * s
}

/// How many shapes of bare tree there are.
pub(crate) const LIMB_SHAPES: usize = 4;

/// One limb of a bare tree of size 1 standing at the origin: the two corners
/// of the blade at its root and its tip, and how light it is.
#[derive(Clone, Copy)]
pub(crate) struct Limb {
    corners: [Vec3; 3],
    shade: f32,
}

/// The limbs of a bare tree of size 1 standing at the origin, in one of its shapes.
pub(crate) fn bare_tree(shape: usize) -> [Limb; LIMBS] {
    // the way a limb points: round the trunk by `a`, and `rise` above the level
    let toward = |a: f32, rise: f32| Vec3::new(rise.cos() * a.cos(), rise.sin(), rise.cos() * a.sin());
    // a blade from `from` along `dir`: its width lies half across and half up, so that it
    // is seen from above and from the side
    let blade = |from: Vec3, dir: Vec3, len: f32, a: f32, half_width: f32, shade: f32| {
        let across = Vec3::new(-a.sin(), 0.0, a.cos());
        let width = (across + dir.cross(across) * 0.7).normalize_or_zero() * half_width;
        Limb { corners: [from - width, from + width, from + dir * len], shade }
    };
    let mut limbs = [Limb { corners: [Vec3::ZERO; 3], shade: 1.0 }; LIMBS];
    for i in 0..BOUGHS {
        let f = i as f32 / (BOUGHS - 1) as f32;
        // round the trunk by the golden angle, so no two boughs lie over one another
        let a = i as f32 * 2.399 + shape as f32 * 0.9;
        let rise = 0.6 + 0.3 * f + 0.1 * (shape as f32 * 2.3 + i as f32).sin();
        let from = Vec3::Y * (0.03 + 0.036 * f);
        let len = 0.064 - 0.018 * f;
        let dir = toward(a, rise);
        limbs[i] = blade(from, dir, len, a, 0.0055 - 0.002 * f, 0.92 + 0.12 * f);
        if BOUGHS + i < LIMBS {
            // the lesser limb leaves the bough part of the way along it, turned aside and more upright
            let aside = a + if (shape + i) % 2 == 0 { 0.95 } else { -0.95 };
            limbs[BOUGHS + i] = blade(from + dir * (len * 0.42), toward(aside, rise + 0.4), len * 0.6, aside, 0.0032, 1.0 + 0.08 * f);
        }
    }
    limbs
}
