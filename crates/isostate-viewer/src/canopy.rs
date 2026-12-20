//! The woods far off, drawn from their own trees (Lexi 131 to 135, 146, 147 and 152: "The LOD
//! ground needs to match the regular ground"; "The ground is the wrong colour when viewed at an
//! angle").
//!
//! Far off the trees go, a patch at a time, as they come down to a pixel or two (tree_fade.rs),
//! and the ground paints in their place what they were. It painted one green for every wood,
//! wherever the map had wood and whatever grew there: from afar the poplars of the Tarim, the
//! acacias of a savanna and the bare ground of Svalbard were the same green, and it began before
//! the trees had gone, in bands under them that moved with the view's angle.
//!
//! Here the trees themselves are summed, triangle by triangle, into a texture over the map,
//! `PER_CELL` texels to a cell: for what is green all year, for the leaves and for the bare limbs,
//! how much of the ground their crowns cover seen from above (their tops) and from the side (their
//! sides), and their colour. The ground's shader reads it where the trees have gone, as far as
//! they have gone (terrain.wesl `canopy_of`, `trees_gone`): from above the gaps between the crowns
//! show the ground, from low down the crowns close up as the trees did, and the leaves are out or
//! the limbs bare as each group of trees has them in the season, in the leaves' tint for it
//! (`leaves_now`).

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor, TextureViewDimension};
use isostate_gen::MeshBuf;

/// The canopy's texels to a cell of the map, each way. A tree is some 0.05 of a cell across and
/// goes at about a pixel, so where the trees have gone a texel is five pixels and more.
pub const PER_CELL: usize = 4;
/// How many years of the leaves the ground is told of (`Years`): the island's four groups of
/// trees, and the real places' own.
pub const SLOTS: usize = 32;
/// The smaller copies kept for the view far off (the last of them a texel to two cells).
const LEVELS: u32 = 4;
/// Numbers to a texel: for each of the three parts its colour summed over its crowns and its tops;
/// then the three parts' sides, and the slot of its leaves' year (`Years`).
const N: usize = 16;

/// What part of a tree a mesh is, as the year draws it (year.rs `Drawn`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Evergreen,
    Leaves,
    Bare,
}

impl Part {
    fn index(self) -> usize {
        match self {
            Part::Evergreen => 0,
            Part::Leaves => 1,
            Part::Bare => 2,
        }
    }
}

/// The trees of a map summed into texels (see the top).
#[derive(Clone, Default)]
pub struct Canopy {
    /// texels across and down
    w: usize,
    h: usize,
    /// each texel's numbers (`N`): the evergreens' colour summed by their crowns' area and their
    /// tops, the leaves' likewise, the bare limbs' likewise (each linear, as the meshes' colours
    /// are, and as much of the ground as they cover); the three parts' sides; and the slot
    t: Vec<[f32; N]>,
    /// how much of the leaves and the limbs the slot was chosen by
    best: Vec<f32>,
}

impl Canopy {
    /// No trees, over a map this many cells across and down.
    pub fn new(cells_w: usize, cells_h: usize) -> Canopy {
        let (w, h) = (cells_w * PER_CELL, cells_h * PER_CELL);
        Canopy { w, h, t: vec![[0.0; N]; w * h], best: vec![0.0; w * h] }
    }

    /// A mesh of trees added: each triangle to the texel under its middle, its tops as much as it
    /// faces up, its sides as much as it faces out (seen from a side at random); both sides of
    /// the bare limbs, which are flat blades seen from either. `slot` is the year its leaves and
    /// its limbs go by (`Years`): a texel's is the one with most of them there.
    pub fn add(&mut self, mesh: &MeshBuf, part: Part, slot: usize) {
        let k = part.index();
        let two_sided = part == Part::Bare;
        let seasonal = part != Part::Evergreen;
        // (a texel is a sixteenth of a cell: what covers it all is one)
        let per_area = (PER_CELL * PER_CELL) as f32;
        // (what of this mesh is on each texel, and the texels it is on: a mesh's trees are few
        // to the map's texels, and only those are looked at again)
        let mut here: Vec<f32> = if seasonal { vec![0.0; self.t.len()] } else { Vec::new() };
        let mut touched: Vec<usize> = Vec::new();
        for tri in mesh.idx.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| Vec3::from(mesh.pos[i as usize]));
            let n = (b - a).cross(c - a);
            // (as much as it faces up, a half of the cross product's length is its area seen from
            // above; and from a side at random, its area facing out over pi)
            let (up, out) = (n.y * 0.5, Vec2::new(n.x, n.z).length() * 0.5 / std::f32::consts::PI);
            let (top, side) = if two_sided { (up.abs(), 2.0 * out) } else { (up.max(0.0), out) };
            if top + side <= 0.0 {
                continue;
            }
            let mid = (a + b + c) / 3.0;
            let (x, z) = ((mid.x * PER_CELL as f32).floor(), (mid.z * PER_CELL as f32).floor());
            if x < 0.0 || z < 0.0 || x >= self.w as f32 || z >= self.h as f32 {
                continue;
            }
            let i = z as usize * self.w + x as usize;
            let col = [tri[0], tri[1], tri[2]].map(|v| mesh.col[v as usize]);
            let (top, side) = (top * per_area, side * per_area);
            let t = &mut self.t[i];
            for ch in 0..3 {
                t[4 * k + ch] += (col[0][ch] + col[1][ch] + col[2][ch]) / 3.0 * (top + side);
            }
            t[4 * k + 3] += top;
            t[12 + k] += side;
            if seasonal {
                if here[i] == 0.0 {
                    touched.push(i);
                }
                here[i] += top + side;
            }
        }
        for i in touched {
            let w = here[i];
            if w > self.best[i] {
                self.best[i] = w;
                self.t[i][15] = slot as f32;
            }
        }
    }

    /// A group of trees' three meshes added (isostate-gen `Greenery`), the leaves and the limbs by
    /// `slot`.
    pub fn add_green(&mut self, green: &isostate_gen::Greenery, slot: usize) {
        self.add(&green.evergreen, Part::Evergreen, slot);
        self.add(&green.leaves, Part::Leaves, slot);
        self.add(&green.bare, Part::Bare, slot);
    }

    /// Another's trees added to these (the same map's).
    pub fn merge(&mut self, other: &Canopy) {
        if other.t.len() != self.t.len() {
            return;
        }
        for ((t, b), (o, ob)) in self.t.iter_mut().zip(self.best.iter_mut()).zip(other.t.iter().zip(&other.best)) {
            for ch in 0..15 {
                t[ch] += o[ch];
            }
            if *ob > *b {
                *b = *ob;
                t[15] = o[15];
            }
        }
    }

    /// The texture's data: four layers of half floats (the evergreens', the leaves', the bare
    /// limbs', and the sides with the slot), each with its smaller copies after it (`LEVELS`), a
    /// texel of one the mean of four of the one before, its slot the one of them with most leaves.
    pub fn bytes(&self) -> Vec<u8> {
        let mut halves: Vec<Canopy> = Vec::new();
        for _ in 1..self.levels() {
            let half = halves.last().unwrap_or(self).half();
            halves.push(half);
        }
        let copies = || std::iter::once(self).chain(&halves);
        let mut out = Vec::with_capacity(copies().map(|c| c.t.len()).sum::<usize>() * N * 2);
        for layer in 0..4 {
            for Canopy { t, .. } in copies() {
                for texel in t {
                    for &v in &texel[4 * layer..4 * layer + 4] {
                        out.extend_from_slice(&crate::sites::half_bits(v).to_le_bytes());
                    }
                }
            }
        }
        out
    }

    /// The texture's data (`bytes`) with `wild`'s trees summed in where there are any: the showcase's
    /// own, with the year's (`Kept::bytes`, year.rs `Scenery::with_canopy`).
    pub fn bytes_with(&self, wild: Option<&Canopy>) -> Vec<u8> {
        match wild {
            Some(w) => {
                let mut all = self.clone();
                all.merge(w);
                all.bytes()
            }
            None => self.bytes(),
        }
    }

    /// How many sizes the texture holds: `LEVELS`, as far as the map halves so many times.
    pub fn levels(&self) -> u32 {
        let mut n = 1;
        while n < LEVELS && (self.w >> n) >= 1 && (self.h >> n) >= 1 {
            n += 1;
        }
        n
    }

    /// The texture of these trees, as the tests read it (the game's is `blank`, its data written
    /// anew from `bytes`).
    #[cfg(test)]
    pub fn image(&self) -> Image {
        self.image_of(if self.t.is_empty() { vec![0; 4 * 4 * 2] } else { self.bytes() })
    }

    /// The texture (terrain.rs `Patchwork::canopy`) of no trees over a map this many cells across
    /// and down, as `Canopy::new`'s `image` is, its data noughts without summing any (a half
    /// float's nought is all noughts): the game's at the start, before a year's trees are summed
    /// (main.rs `setup_world`). Its data replaced goes up as a new texture, not copied into the
    /// old one: Bevy's copy into the old one writes the first size of each layer as though there
    /// were no others, and the smaller copies not at all (so the leaves', the limbs' and the
    /// sides' layers came out of the first's smaller copies, and far off there was no canopy).
    /// The ground is told to bind the new one (`Kept::write`).
    pub fn blank(cells_w: usize, cells_h: usize) -> Image {
        let c = Canopy { w: cells_w * PER_CELL, h: cells_h * PER_CELL, t: Vec::new(), best: Vec::new() };
        let texels: usize = (0..c.levels()).map(|n| (c.w >> n).max(1) * (c.h >> n).max(1)).sum();
        c.image_of(vec![0; texels * N * 2])
    }

    /// The texture of its size with this data (`blank`).
    fn image_of(&self, data: Vec<u8>) -> Image {
        let size = Extent3d { width: self.w.max(1) as u32, height: self.h.max(1) as u32, depth_or_array_layers: 4 };
        let mut img = Image::new_uninit(size, TextureDimension::D2, TextureFormat::Rgba16Float, RenderAssetUsages::default());
        img.texture_descriptor.mip_level_count = self.levels();
        img.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING;
        img.data = Some(data);
        img.sampler = ImageSampler::linear();
        img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
        img
    }
}

impl Canopy {
/// A copy of half the size: a texel the mean of the four under it (of three or two or one at an
/// odd edge, as the graphics card's own copies go, the last row or column left out), its slot the
/// slot of the one of them with most leaves.
fn half(&self) -> Canopy {
    let Canopy { w, h, ref t, ref best } = *self;
    let (hw, hh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = vec![[0.0; N]; hw * hh];
    let mut out_best = vec![0.0; hw * hh];
    for z in 0..hh {
        for x in 0..hw {
            let o = z * hw + x;
            let mut most = -1.0;
            let mut n = 0.0;
            for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (sx, sz) = (2 * x + dx, 2 * z + dz);
                if sx >= w || sz >= h {
                    continue;
                }
                let i = sz * w + sx;
                n += 1.0;
                for ch in 0..15 {
                    out[o][ch] += t[i][ch];
                }
                if best[i] > most {
                    most = best[i];
                    out[o][15] = t[i][15];
                    out_best[o] = best[i];
                }
            }
            for ch in 0..15 {
                out[o][ch] /= n;
            }
        }
    }
    Canopy { w: hw, h: hh, t: out, best: out_best }
}
}

/// The years of the leaves the canopy's slots go by: the island's groups of trees, each by the
/// island's year, and the real places' own (a place's `Leafing`), as many as there are.
#[derive(Resource, Clone)]
pub struct Years(pub Vec<(usize, Option<crate::living::Leafing>)>);

impl Default for Years {
    fn default() -> Years {
        Years((0..isostate_gen::trees::LEAF_GROUPS).map(|g| (g, None)).collect())
    }
}

impl Years {
    /// The slot of a group of trees by a year (`None` the island's), given one if it has none yet
    /// (the last there is, past `SLOTS`).
    pub fn slot(&mut self, group: usize, year: Option<crate::living::Leafing>) -> usize {
        if let Some(i) = self.0.iter().position(|&(g, y)| g == group && y == year) {
            return i;
        }
        if self.0.len() < SLOTS {
            self.0.push((group, year));
        }
        self.0.len() - 1
    }
}

/// What the ground is told of each slot's leaves at a phase of the year: their tint, linear (the
/// leaves' material's: main.rs `leaf_tint`), and 1 while the group is in leaf, 0 while it shows
/// its bare limbs (main.rs `tree_part_shown`), each by its own year where it has one, and else by
/// the region's (region_year.rs `leaves`); `phase` is the date.
pub fn leaves_now(years: &Years, phase: f32, look: &crate::look::Look, region: &crate::region_year::RegionYear) -> [Vec4; SLOTS] {
    let mut out = [Vec4::ZERO; SLOTS];
    for (o, &(group, year)) in out.iter_mut().zip(&years.0) {
        let ph = year.map_or(region.leaves(phase), |y| y.island_phase(crate::living::phase_of(phase)));
        let lin = crate::leaf_tint(look, ph).to_linear();
        *o = Vec4::new(lin.red, lin.green, lin.blue, if isostate_gen::trees::in_leaf(ph, group) { 1.0 } else { 0.0 });
    }
    out
}

/// The canopies kept to make the texture of: the year's trees (year.rs, built with each year) and
/// those the showcase grows once (its land of biomes and its real places' lands), the two summed.
#[derive(Resource, Default)]
pub struct Kept {
    pub year: Option<Canopy>,
    pub wild: Option<std::sync::Arc<Canopy>>,
    /// the texture is to be made again from the two (`compose`)
    pub dirty: bool,
    /// frames until the ground is to bind the texture written anew (`write`, `tell_ground`)
    rebind: u8,
}

impl Kept {
    /// Trees the showcase grows of its own added, and the texture made again.
    pub fn add_wild(&mut self, more: Canopy) {
        let wild = match self.wild.take() {
            Some(w) => {
                let mut w = std::sync::Arc::try_unwrap(w).unwrap_or_else(|w| (*w).clone());
                w.merge(&more);
                w
            }
            None => more,
        };
        self.wild = Some(std::sync::Arc::new(wild));
        self.dirty = true;
    }

    /// The texture written anew, and the ground told to bind it a frame on, once the new one has
    /// gone up (Bevy binds a material's textures as it makes it ready, and not again when one of
    /// them changes).
    pub fn write(&mut self, images: &mut Assets<Image>, handle: &Handle<Image>, bytes: Vec<u8>) {
        if let Some(mut img) = images.get_mut(handle) {
            img.data = Some(bytes);
            self.rebind = 2;
        }
    }

    /// The texture's data of the two summed.
    pub fn bytes(&self) -> Option<Vec<u8>> {
        match (&self.year, &self.wild) {
            (Some(y), w) => Some(y.bytes_with(w.as_deref())),
            (None, Some(w)) => Some(w.bytes()),
            (None, None) => None,
        }
    }
}

/// The canopy's texture made again where it is to be (`Kept::dirty`): the showcase has grown trees
/// of its own. (A year's is made off the main thread as it is built: year.rs `with_canopy`.)
pub fn compose(mut kept: ResMut<Kept>, handles: Option<Res<crate::Handles>>, mut images: ResMut<Assets<Image>>) {
    if !kept.dirty {
        return;
    }
    let Some(handles) = handles else { return };
    kept.dirty = false;
    if let Some(bytes) = kept.bytes() {
        kept.write(&mut images, &handles.year_canopy, bytes);
    }
}

/// Whether the trees are left out of the drawing, near and far: under a map view, with
/// `--ground-debug` (the ground alone) and with `ISOSTATE_TREES_AS_CANOPY` (the canopy in their
/// place). main.rs `show_trees` hides them by it, and the ground paints no canopy far off where
/// they are hidden by it (`tell_ground`).
pub fn trees_aside(ov: &crate::overlay::MapOverlay, debug: &crate::GroundDebug) -> bool {
    ov.on() || debug.0 || trees_as_canopy()
}

/// Whether every tree is drawn as the canopy it is far off, near as well (`ISOSTATE_TREES_AS_CANOPY`,
/// for pictures: the same view with the trees and with the canopy in their place, side by side,
/// shows whether the two are alike).
pub fn trees_as_canopy() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ISOSTATE_TREES_AS_CANOPY").is_some_and(|v| !v.is_empty() && v != "0"))
}

/// The ground told, as it changes, what of the trees it paints far off: each year of the leaves'
/// tint and whether it is in leaf (`leaves_now`), as the season moves a step, as the trees' own
/// leaves are (main.rs `seasons`: a material written anew is bound anew and its meshes made
/// ready again, so not every frame); whether the trees are drawn at all (`trees_aside`); and to
/// bind the canopy's texture where it was written anew (`Kept::write`).
#[allow(clippy::too_many_arguments)]
pub fn tell_ground(
    mut last: Local<Option<i32>>,
    mut kept: ResMut<Kept>,
    clock: Res<crate::SeasonClock>,
    sm: Option<Res<crate::SeasonMats>>,
    look: Res<crate::look::TheLook>,
    years: Res<Years>,
    data: Option<Res<crate::Data>>,
    ov: Res<crate::overlay::MapOverlay>,
    debug: Res<crate::GroundDebug>,
    mut ground: ResMut<Assets<crate::terrain::GroundMaterial>>,
) {
    let Some(sm) = sm else { return };
    let rebind = kept.rebind == 1;
    kept.rebind = kept.rebind.saturating_sub(1);
    let ph = crate::season_phase(&clock, sm.forced);
    let step = crate::season_step(ph);
    let hidden = if trees_aside(&ov, &debug) { 1.0 } else { 0.0 };
    let Some(m) = ground.get(&sm.terrain) else { return };
    if !rebind && *last == Some(step) && !years.is_changed() && !look.is_changed() && m.extension.params.trees_hidden == hidden {
        return;
    }
    *last = Some(step);
    let region = data.map_or_else(crate::region_year::RegionYear::island, |d| crate::region_year::of(&d.r));
    let leaves = leaves_now(&years, ph, &look.0, &region);
    if rebind || m.extension.params.leaves != leaves || m.extension.params.trees_hidden != hidden {
        if let Some(mut m) = ground.get_mut(&sm.terrain) {
            m.extension.params.leaves = leaves;
            m.extension.params.trees_hidden = hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box of side `s` standing on the ground at (x, z), its faces' corners in `col`.
    fn cube(x: f32, z: f32, s: f32, col: [f32; 4]) -> MeshBuf {
        let mut m = MeshBuf::default();
        let c = |dx: f32, dy: f32, dz: f32| [x + dx * s, dy * s, z + dz * s];
        // the faces, each two triangles wound to face out
        let faces: [[[f32; 3]; 4]; 6] = [
            [c(0., 1., 0.), c(0., 1., 1.), c(1., 1., 1.), c(1., 1., 0.)], // top
            [c(0., 0., 0.), c(1., 0., 0.), c(1., 0., 1.), c(0., 0., 1.)], // bottom
            [c(0., 0., 0.), c(0., 1., 0.), c(1., 1., 0.), c(1., 0., 0.)], // -z
            [c(0., 0., 1.), c(1., 0., 1.), c(1., 1., 1.), c(0., 1., 1.)], // +z
            [c(0., 0., 0.), c(0., 0., 1.), c(0., 1., 1.), c(0., 1., 0.)], // -x
            [c(1., 0., 0.), c(1., 1., 0.), c(1., 1., 1.), c(1., 0., 1.)], // +x
        ];
        for f in faces {
            let b = m.pos.len() as u32;
            m.pos.extend(f);
            m.nrm.extend([[0.0; 3]; 4]);
            m.col.extend([col; 4]);
            m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        m
    }

    #[test]
    fn a_box_covers_its_texel_by_its_top_and_its_sides() {
        // a box an eighth of a texel each way, in the middle of the texel (1, 2) of a map of 4 cells
        let side = 0.25 / 8.0;
        let mut c = Canopy::new(4, 4);
        let at = (1.0 + 0.4) / PER_CELL as f32;
        let az = (2.0 + 0.4) / PER_CELL as f32;
        c.add(&cube(at, az, side, [0.2, 0.5, 0.1, 1.0]), Part::Evergreen, 0);
        let t = c.t[2 * c.w + 1];
        // seen from above it covers a sixty-fourth of the texel; its four sides, an eighth of a
        // texel wide and as tall, are on average 2/pi of one of them across, seen from the side
        assert!((t[3] - 1.0 / 64.0).abs() < 1e-5, "{}", t[3]);
        assert!((t[12] - 4.0 / 64.0 / std::f32::consts::PI).abs() < 1e-5, "{}", t[12]);
        // and its colour, summed by all it covers, is its own
        let w = t[3] + t[12];
        assert!((t[0] / w - 0.2).abs() < 1e-5 && (t[1] / w - 0.5).abs() < 1e-5 && (t[2] / w - 0.1).abs() < 1e-5);
        // nothing anywhere else, and no leaves or limbs
        assert!(c.t.iter().enumerate().all(|(i, t)| i == 2 * c.w + 1 || t.iter().all(|&v| v == 0.0)));
        assert!(t[4..12].iter().all(|&v| v == 0.0) && t[13] == 0.0 && t[14] == 0.0);
    }

    #[test]
    fn a_texel_goes_by_the_year_with_most_leaves_there() {
        let mut c = Canopy::new(2, 2);
        let s = 0.02;
        c.add(&cube(0.1, 0.1, s, [0.3; 4]), Part::Leaves, 2);
        let mut more = cube(0.12, 0.1, s, [0.3; 4]);
        more.append(cube(0.1, 0.13, s, [0.3; 4]));
        c.add(&more, Part::Leaves, 5);
        c.add(&cube(0.6, 0.1, s, [0.3; 4]), Part::Bare, 1);
        assert_eq!(c.t[0][15], 5.0);
        assert_eq!(c.t[2][15], 1.0);
        // what is green all year does not choose
        c.add(&cube(1.1, 1.1, s, [0.3; 4]), Part::Evergreen, 7);
        assert_eq!(c.t[4 * c.w + 4][15], 0.0);
        // and two canopies summed keep the slot of the one with more there
        let mut other = Canopy::new(2, 2);
        let mut lots = cube(0.1, 0.1, s, [0.3; 4]);
        for k in 0..5 {
            lots.append(cube(0.1 + 0.02 * k as f32, 0.12, s, [0.3; 4]));
        }
        other.add(&lots, Part::Leaves, 9);
        let before = c.t[0][4..8].to_vec();
        c.merge(&other);
        assert_eq!(c.t[0][15], 9.0);
        assert!(c.t[0][7] > before[3]);
    }

    #[test]
    fn the_texture_holds_four_layers_each_with_its_smaller_copies() {
        let mut c = Canopy::new(5, 3);
        c.add(&cube(0.05, 0.05, 0.05, [0.4, 0.4, 0.4, 1.0]), Part::Leaves, 3);
        assert_eq!((c.w, c.h), (20, 12));
        assert_eq!(c.levels(), LEVELS);
        let texels: usize = [(20, 12), (10, 6), (5, 3), (2, 1)].iter().map(|(w, h)| w * h).sum();
        assert_eq!(c.bytes().len(), 4 * texels * 4 * 2);
        let img = c.image();
        assert_eq!(img.texture_descriptor.size.depth_or_array_layers, 4);
        assert_eq!(img.texture_descriptor.mip_level_count, LEVELS);
        // the blank one, made without summing, is no trees' summed
        for (w, h) in [(5, 3), (7, 2), (0, 0)] {
            let (blank, none) = (Canopy::blank(w, h), Canopy::new(w, h).image());
            assert_eq!((&blank.data, blank.texture_descriptor), (&none.data, none.texture_descriptor), "{w} by {h}");
        }
        // a smaller copy is the mean of the four under it, and keeps their slot
        let Canopy { w, h, t, best } = c.half();
        assert_eq!((w, h), (10, 6));
        assert!((t[0][7] - (c.t[0][7] + c.t[1][7] + c.t[c.w][7] + c.t[c.w + 1][7]) / 4.0).abs() < 1e-6);
        assert_eq!(t[0][15], 3.0);
        assert!(best[0] > 0.0);
    }

    #[test]
    fn the_ground_reads_the_canopy_as_it_is_made() {
        let src = include_str!("terrain.wesl").replace("\r\n", "\n");
        assert!(src.contains(&format!("const CANOPY_PER_CELL: f32 = {:.1};", PER_CELL as f32)));
        assert!(src.contains(&format!("leaves: array<vec4<f32>, {SLOTS}>,")) && src.contains(&format!(", 0, {});", SLOTS - 1)));
        assert!(src.contains("var canopy_tex: texture_2d_array<f32>;"));
    }

    #[test]
    fn each_slot_is_in_leaf_by_its_own_year() {
        let look = crate::look::Look::standard();
        let mut years = Years::default();
        assert_eq!(years.slot(2, None), 2);
        // midsummer: every group of the island's in leaf, in the summer's tint
        let now = leaves_now(&years, 0.5, &look, &crate::region_year::RegionYear::island());
        for (g, l) in now.iter().take(isostate_gen::trees::LEAF_GROUPS).enumerate() {
            assert_eq!(l.w, 1.0, "group {g}");
            assert!((l.x - crate::leaf_tint(&look, 0.5).to_linear().red).abs() < 1e-6);
        }
        // midwinter: none
        assert!(leaves_now(&years, 0.0, &look, &crate::region_year::RegionYear::island()).iter().take(isostate_gen::trees::LEAF_GROUPS).all(|l| l.w == 0.0));
        // the slots past those there are say nothing
        assert!(now[years.0.len()..].iter().all(|l| *l == Vec4::ZERO));
    }
}
