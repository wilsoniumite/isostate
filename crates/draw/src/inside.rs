//! All that is kept from one picture to the next: the card, its programs, and what lies on it.

use crate::above::Above;
use crate::ball::Globe;
use crate::card::{Card, DEPTH, Growing, all_layers, one_layer};
use crate::face::Face;
use crate::inks::Palette;
use crate::layers::Layers;
use crate::letters::{Dots, Letters};
use crate::lists::Lists;
use crate::marks::Mark;
use crate::names::Names;
use crate::patches::{CELLS, Patches, SLOTS};
use crate::pieces::Pieces;
use crate::pipes::{Finals, LUMP_BYTES, Layouts, Pipes, bound};
use crate::season::Dress;
use crate::sun::SHADES;
use crate::told::{LookRow, SceneRow};
use crate::{NoCard, Quality};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::sync::Arc;
use std::time::Instant;
use winit::window::Window;

/// Rows that are chosen by where they begin have to begin at such steps.
pub(crate) const STEP: u64 = 256;
/// A word for each cell of a patch.
pub(crate) const CELLS_BYTES: u64 = (CELLS * CELLS * 4) as u64;

/// What a picture is painted on before it is finished. It follows the size of the window.
pub(crate) struct Targets {
    pub size: [u32; 2],
    pub many: Option<wgpu::TextureView>,
    pub light: wgpu::TextureView,
    pub depth: wgpu::TextureView,
    pub chosen: wgpu::TextureView,
    pub finish: wgpu::BindGroup,
}

pub(crate) struct ShadeMaps { pub dots: u32, pub layers: Vec<wgpu::TextureView>, all: wgpu::TextureView }

/// What goes on by itself in a picture: people, carts and the goods on a map, which stop with the calendar; smoke and rain; and water, which glitters
/// so slowly that fewer pictures do.
#[derive(Clone, Copy, Default)]
pub(crate) struct Stirs { pub people: bool, pub smoke: bool, pub water: bool }

/// The last picture, to tell whether the next would be the same.
pub(crate) struct Last { pub digest: u64, pub marks: Vec<Mark>, pub at: Instant, pub seconds: f32, pub air: f32, pub stirs: Stirs }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct FinishRow { pub dots: [f32; 4], pub outline: [f32; 4], pub more: [f32; 4] }
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct FallRow { pub middle: [f32; 4], pub slid: [f32; 4], pub way: [f32; 4] }
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct PoolRow { pub at: [f32; 3], pub wide: f32, pub ink: [f32; 3], pub shines: f32 }

/// The card, its programs and what lies on it.
pub(crate) struct Inside {
    pub card: Card,
    pub quality: Quality,
    pub layouts: Layouts,
    pub pipes: Pipes,
    pub finals: Vec<Finals>,
    pub even: wgpu::Sampler,

    pub scene: wgpu::Buffer,
    pub inks: wgpu::Buffer,
    pub painted_with: Option<Palette>,
    pub told: (wgpu::BindGroup, u64),
    /// What the land wears.
    pub dress: Dress,
    pub looks: wgpu::Buffer,
    pub look: wgpu::BindGroup,
    pub slots: wgpu::Buffer,
    /// For each cell of each patch in which of the places of a dot it is seen. Asked only for a patch in part.
    pub cells: wgpu::Buffer,

    pub shades: ShadeMaps,
    /// Of the wide shadow maps: what they were last drawn from.
    pub shades_done: [u64; SHADES],
    /// The wide ones as they were drawn last, from where, and with hills how tall; whose turn it is, whether one of
    /// them is a moment old in the last picture, and from where that was seen.
    pub shades_kept: [Option<(crate::sun::Shade, glam::DVec3, f32)>; SHADES],
    pub shades_turn: bool,
    pub shades_old: bool,
    pub eye_was: Option<(glam::DVec3, glam::Vec3, f32)>,
    pub above: Above,
    pub maps: (wgpu::BindGroup, u64),

    pub pieces: Pieces,
    pub patches: Patches,
    pub lists: Lists,
    pub layers: Layers,
    pub plumes: Growing,
    pub pools: Growing,
    pub things: (wgpu::BindGroup, [u64; 4]),
    pub overlay: (wgpu::BindGroup, [u64; 2]),
    pub pooling: (wgpu::BindGroup, u64),
    pub fall: wgpu::Buffer,
    pub falling: wgpu::BindGroup,
    pub lump: wgpu::Buffer,
    pub lump_corners: u32,
    pub face: Option<Face>,
    pub globe: Globe,

    pub letters: Letters,
    pub pictures: Letters,
    pub names: Names,
    pub marks: Growing,
    pub sheet: wgpu::Buffer,
    pub sheet_group: (wgpu::BindGroup, u64),
    pub finish: wgpu::Buffer,
    pub targets: Option<Targets>,

    /// Pictures so far.
    pub count: u64,
    pub last: Option<Last>,
}

impl Inside {
    pub fn open(window: Option<Arc<Window>>, quality: Quality) -> Result<Inside, NoCard> {
        let card = Card::open(window)?;
        let layouts = Layouts::new(&card.device);
        let pipes = Pipes::new(&card, &layouts, many(&quality));
        let finals = vec![Finals::new(&card, &layouts, card.format())];
        let uniform = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let storage = wgpu::BufferUsages::STORAGE;

        let sampler = |compare| {
            card.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("even"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                compare,
                ..Default::default()
            })
        };
        let even = sampler(None);
        let beyond = sampler(Some(wgpu::CompareFunction::LessEqual));
        let scene = card.room("scene", size_of::<SceneRow>() as u64, uniform);
        let inks = card.room("inks", Palette::BYTES, uniform);
        let dress = Dress::new(&card, &layouts);
        let told = (told_group(&card, &layouts, &scene, &inks, &dress, &even), dress.version);
        let looks = card.room("looks", STEP * 16, uniform);
        let look_row = wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &looks, offset: 0, size: wgpu::BufferSize::new(size_of::<LookRow>() as u64) });
        let look = bound(&card, "look", &layouts.look, &[look_row]);
        let slots = card.room("slots", (SLOTS as u64 + 1) * 16, storage | wgpu::BufferUsages::COPY_DST);

        let cells = card.room("cells of patches", SLOTS as u64 * CELLS_BYTES, storage | wgpu::BufferUsages::COPY_DST);

        let shades = ShadeMaps::new(&card, shade_dots(&quality));
        let above = Above::new(&card);
        let maps = (maps_group(&card, &layouts, &shades, &beyond, &even, &above), 0);

        let pieces = Pieces::new(&card);
        let patches = Patches::new(&card);
        let lists = Lists::new(&card);
        let layers = Layers::new(&card);
        let plumes = Growing::new(&card, "smoke", 256, storage);
        let pools = Growing::new(&card, "lamps", 256, storage);
        let things = (things_group(&card, &layouts, &slots, &cells, &patches, &plumes, &layers), [0; 4]);
        let overlay = (overlay_group(&card, &layouts, &layers), [0; 2]);
        let pooling = (bound(&card, "pools", &layouts.pools, &[pools.buffer.as_entire_binding()]), 0);
        let fall = card.room("fall", size_of::<FallRow>() as u64, uniform);
        let falling = bound(&card, "fall", &layouts.fall, &[fall.as_entire_binding()]);
        let round = lump();
        let globe = Globe::new(&card, &layouts);
        let (letters, pictures) = (Letters::new(&card, Dots::Ink), Letters::new(&card, Dots::Colour));
        let sheet = card.room("sheet", 16, uniform);
        let sheet_group = (sheet_group(&card, &layouts, &sheet, &letters, &pictures, &even), 0);
        Ok(Inside {
            quality,
            pipes,
            finals,
            scene,
            inks,
            painted_with: None,
            told,
            dress,
            looks,
            look,
            slots,
            cells,
            shades,
            shades_done: [0; SHADES],
            shades_kept: [None; SHADES],
            shades_turn: false,
            shades_old: false,
            eye_was: None,
            above,
            maps,
            pieces,
            patches,
            lists,
            layers,
            plumes,
            pools,
            things,
            overlay,
            pooling,
            fall,
            falling,
            lump: card.buffer("lump", bytemuck::cast_slice(&round), wgpu::BufferUsages::VERTEX),
            lump_corners: (round.len() * 4) as u32 / LUMP_BYTES as u32,
            face: None,
            globe,
            letters,
            pictures,
            names: Names::default(),
            marks: Growing::new(&card, "marks", 1 << 16, wgpu::BufferUsages::VERTEX),
            sheet,
            sheet_group,
            finish: card.room("finish", size_of::<FinishRow>() as u64, uniform),
            targets: None,
            count: 0,
            last: None,
            even,
            layouts,
            card,
        })
    }

    /// The card went away. Everything is laid on it again as it is next asked for; only the
    /// letters have to be kept, because nobody hands them over twice.
    pub(crate) fn reopen(&mut self) {
        self.card.let_go();
        match Inside::open(self.card.window.clone(), self.quality) {
            Ok(mut new) => {
                let old = std::mem::replace(&mut self.letters, Letters::new(&new.card, Dots::Ink));
                new.letters = old.moved(&new.card);
                let old = std::mem::replace(&mut self.pictures, Letters::new(&new.card, Dots::Colour));
                new.pictures = old.moved(&new.card);
                *self = new;
            }
            // Perhaps the driver is still being put in. The next picture tries again.
            Err(e) => eprintln!("no graphics card just now: {}", e.0),
        }
    }

    pub fn resize(&mut self, wide: u32, high: u32) {
        self.card.configure(wide, high);
        self.last = None;
    }

    pub fn change(&mut self, quality: Quality) {
        if many(&quality) != self.pipes.many {
            self.pipes = Pipes::new(&self.card, &self.layouts, many(&quality));
            self.targets = None;
        }
        if shade_dots(&quality) != self.shades.dots {
            self.shades = ShadeMaps::new(&self.card, shade_dots(&quality));
            self.shades_done = [0; SHADES];
            self.shades_kept = [None; SHADES];
            self.maps.1 = u64::MAX;
        }
        self.quality = quality;
        self.last = None;
    }

    /// Is something still on its way to the card?
    pub fn is_waiting(&self) -> bool { self.patches.is_waiting() || self.pieces.is_waiting() || self.shades_old || self.dress.is_changing() }
    pub fn moves(&self) -> bool { self.last.as_ref().is_some_and(|l| l.stirs.people) || self.blows() }
    pub fn blows(&self) -> bool { self.last.as_ref().is_some_and(|l| l.stirs.smoke || l.stirs.water) }
}

/// Two places in a dot cannot be had on every card, and eight cost more than they show.
fn many(q: &Quality) -> u32 { if q.smooth_edges >= 2 { 4 } else { 1 } }

/// `shadows` is how many dots a shadow map has along a side. Small numbers are taken as
/// steps: 1 plain, 2 usual, 3 and more fine.
fn shade_dots(q: &Quality) -> u32 {
    match q.shadows { 0 => 16, 1 => 1024, 2 => 2048, 3..=255 => 4096, n => n.clamp(512, 8192).next_power_of_two().min(8192) }
}

impl ShadeMaps {
    fn new(card: &Card, dots: u32) -> ShadeMaps {
        let texture = card.texture("shadows", [dots, dots], SHADES as u32, 1, DEPTH, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
        ShadeMaps { dots, layers: (0..SHADES as u32).map(|n| one_layer(&texture, n)).collect(), all: all_layers(&texture) }
    }
}

pub(crate) fn told_group(card: &Card, layouts: &Layouts, scene: &wgpu::Buffer, inks: &wgpu::Buffer, dress: &Dress, even: &wgpu::Sampler) -> wgpu::BindGroup {
    bound(card, "told", &layouts.told, &[scene.as_entire_binding(), inks.as_entire_binding(), wgpu::BindingResource::TextureView(&dress.map()), wgpu::BindingResource::Sampler(even), wgpu::BindingResource::TextureView(dress.grain())])
}

pub(crate) fn maps_group(card: &Card, layouts: &Layouts, shades: &ShadeMaps, beyond: &wgpu::Sampler, even: &wgpu::Sampler, above: &Above) -> wgpu::BindGroup {
    let [colours, values, hatching, heights] = above.views();
    bound(card, "maps", &layouts.maps, &[
        wgpu::BindingResource::TextureView(&shades.all),
        wgpu::BindingResource::Sampler(beyond),
        wgpu::BindingResource::Sampler(even),
        wgpu::BindingResource::TextureView(&colours),
        wgpu::BindingResource::TextureView(&values),
        wgpu::BindingResource::TextureView(&hatching),
        wgpu::BindingResource::TextureView(&heights),
    ])
}

pub(crate) fn things_group(card: &Card, layouts: &Layouts, slots: &wgpu::Buffer, cells: &wgpu::Buffer, patches: &Patches, plumes: &Growing, layers: &Layers) -> wgpu::BindGroup {
    bound(card, "things", &layouts.things, &[
        slots.as_entire_binding(),
        patches.things.buffer.as_entire_binding(),
        plumes.buffer.as_entire_binding(),
        layers.tracts.buffer.as_entire_binding(),
        cells.as_entire_binding(),
        patches.worn.buffer.as_entire_binding(),
    ])
}

pub(crate) fn overlay_group(card: &Card, layouts: &Layouts, layers: &Layers) -> wgpu::BindGroup {
    bound(card, "overlay", &layouts.overlay, &[layers.stretches.buffer.as_entire_binding(), layers.rounds.buffer.as_entire_binding()])
}

pub(crate) fn sheet_group(card: &Card, layouts: &Layouts, sheet: &wgpu::Buffer, letters: &Letters, pictures: &Letters, even: &wgpu::Sampler) -> wgpu::BindGroup {
    bound(card, "sheet", &layouts.sheet, &[
        sheet.as_entire_binding(),
        wgpu::BindingResource::TextureView(&letters.view),
        wgpu::BindingResource::Sampler(even),
        wgpu::BindingResource::TextureView(&pictures.view),
    ])
}

/// A puff of smoke: a ball of eighty faces. It is a ball about nought, so each corner is also the
/// way it looks.
fn lump() -> Vec<f32> {
    let g = (1.0 + 5f32.sqrt()) / 2.0;
    let p = [
        [-1.0, g, 0.0], [1.0, g, 0.0], [-1.0, -g, 0.0], [1.0, -g, 0.0], [0.0, -1.0, g], [0.0, 1.0, g],
        [0.0, -1.0, -g], [0.0, 1.0, -g], [g, 0.0, -1.0], [g, 0.0, 1.0], [-g, 0.0, -1.0], [-g, 0.0, 1.0],
    ]
    .map(|v: [f32; 3]| Vec3::from_array(v).normalize());
    const FACES: [[usize; 3]; 20] = [
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    let mut out = Vec::with_capacity(80 * 3 * 3);
    for f in FACES {
        let [a, b, c] = f.map(|n| p[n]);
        let half = |a: Vec3, b: Vec3| (a + b).normalize();
        let (ab, bc, ca) = (half(a, b), half(b, c), half(c, a));
        for n in [a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca] { out.extend_from_slice(&n.to_array()); }
    }
    out
}
