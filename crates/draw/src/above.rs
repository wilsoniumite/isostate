//! Maps drawn from straight above, which are then laid over the land.
//!
//! Tracts have borders, and nobody is to see them ("nobody looking at the map can find where
//! the economy divides up the land"). So the colours of the tracts are first drawn as a map
//! of their own, that map is smoothed, and only the smoothed one is laid on the ground. There
//! is a near map and a wide one. Their dots lie on a net fixed to the land and have sizes
//! that double, so that nothing swims when the eye moves.
//!
//! The same is done for heights, so that lines and discs lie on the hills, and for hatching.

use crate::card::{Card, DEPTH, all_layers, one_layer};
use crate::eye::View;
use crate::layers::Layers;
use crate::patches::Patches;
use crate::pipes::{FIGURES, HATCHING, HEIGHTS, Layouts, Pipes, VALUES, bound};
use crate::told::LookRow;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec4};

/// Dots along a side.
const FIGURE_DOTS: u32 = 1024;
const LAND_DOTS: u32 = 2048;
/// More than the highest mountain times the most it is stretched, in metres.
const HIGHEST: f32 = 60_000.0;

/// A square of land with an even net of dots. Its corner is metres east and south.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Net { corner: [f64; 2], dot: f64, dots: u32 }

impl Net {
    /// The finest net that covers so much land and whose dots are no smaller than asked.
    fn over(middle: [f64; 2], span: f64, dots: u32, least: f64) -> Net {
        let dot = (span / (dots as f64 - 2.0)).max(least).max(0.01).log2().ceil().exp2();
        let half = dot * (dots / 2) as f64;
        Net { corner: middle.map(|m| (m / dot).floor() * dot - half), dot, dots }
    }
    fn side(&self) -> f64 { self.dot * self.dots as f64 }
    /// Its corner measured from the eye, its side and one dot, as the shaders read it.
    pub fn row(&self, view: &View) -> [f32; 4] {
        [(self.corner[0] - view.stands.x) as f32, (self.corner[1] - view.stands.z) as f32, self.side() as f32, self.dot as f32]
    }
    /// Looks straight down on it. The highest ground is in front.
    fn look(&self, view: &View, half: f32) -> LookRow {
        let [x, z, side, _] = self.row(view);
        let s = 2.0 / side;
        LookRow::of(
            Mat4::from_rows(
                Vec4::new(s, 0.0, 0.0, -x * s - 1.0),
                Vec4::new(0.0, 0.0, -s, z * s + 1.0),
                Vec4::new(0.0, 0.5 / HIGHEST, 0.0, 0.5 + view.stands.y as f32 * 0.5 / HIGHEST),
                Vec4::W,
            ),
            half,
        )
    }
}

/// The near net and the wide one, for figures and for the land itself. Where the window is
/// parted both halves are read from the same nets.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Nets { pub figures: [Net; 2], pub land: [Net; 2] }

impl Nets {
    pub fn of(view: &View, patches: &Patches, layers: &Layers) -> Nets {
        let ahead = view.stands + (view.ahead * view.far * 1.7).as_dvec3();
        let (corner, wide) = patches.reach().unwrap_or(([-1000.0; 2], 2000.0));
        let middle = [corner[0] + wide * 0.5, corner[1] + wide * 0.5];
        // The near net is there to be finer. From far up it would have to reach beyond the region and have dots of
        // two kilometres, and what is drawn through those has square corners.
        let both = |dots, least| {
            let all = Net::over(middle, wide, dots, least);
            let near = Net::over([ahead.x, ahead.z], view.far as f64 * 5.4, dots, least);
            [if near.dot < all.dot { near } else { all }, all]
        };
        // Smoothing reaches over eight dots at the most, so for wide smoothing dots are large.
        let soft = layers.halves.iter().map(|h| h.soft_m).fold(0.0, f32::max) as f64 / 8.0;
        Nets { figures: both(FIGURE_DOTS, soft), land: both(LAND_DOTS, 0.0) }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SmoothRow { step: [f32; 4] }

struct Figures {
    halves: u32,
    colours: wgpu::Texture,
    values: wgpu::Texture,
    depth: wgpu::TextureView,
    /// Where the first half of the smoothing is written.
    between: [wgpu::TextureView; 2],
    steps: Vec<wgpu::Buffer>,
    /// Across, then down, for each layer.
    groups: Vec<[wgpu::BindGroup; 2]>,
}

/// The maps, made when a view first needs them and given back when none has for a while.
pub(crate) struct Above {
    figures: Option<Figures>,
    heights: Option<wgpu::Texture>,
    hatching: Option<(u32, wgpu::Texture)>,
    depth: Option<wgpu::TextureView>,
    /// One dot, for when there is no map.
    nothing: [wgpu::TextureView; 2],
    unused: u32,
    /// Goes up when a map has been made or given back.
    pub version: u64,
}

const DRAWN: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT.union(wgpu::TextureUsages::TEXTURE_BINDING);

impl Above {
    pub fn new(card: &Card) -> Above {
        let dot = |format| all_layers(&card.texture("nothing", [1, 1], 1, 1, format, DRAWN));
        Above { figures: None, heights: None, hatching: None, depth: None, nothing: [dot(FIGURES), dot(HEIGHTS)], unused: 0, version: 0 }
    }

    /// What the shaders read: colours, values, hatching, heights.
    pub fn views(&self) -> [wgpu::TextureView; 4] {
        let none = || self.nothing[0].clone();
        [
            self.figures.as_ref().map_or_else(none, |f| all_layers(&f.colours)),
            self.figures.as_ref().map_or_else(none, |f| all_layers(&f.values)),
            self.hatching.as_ref().map_or_else(none, |h| all_layers(&h.1)),
            self.heights.as_ref().map_or_else(|| self.nothing[1].clone(), all_layers),
        ]
    }

    /// Makes sure there are the maps these layers need.
    pub fn make_room(&mut self, card: &Card, layouts: &Layouts, even: &wgpu::Sampler, layers: &Layers) {
        if !layers.any {
            self.unused += 1;
            if self.unused == 900 && (self.figures.is_some() || self.heights.is_some() || self.hatching.is_some()) {
                (self.figures, self.heights, self.hatching, self.depth) = (None, None, None, None);
                self.version += 1;
            }
            return;
        }
        self.unused = 0;
        let halves = if layers.parted.is_some() { 2 } else { 1 };
        if layers.has_figures() && self.figures.as_ref().is_none_or(|f| f.halves < halves) {
            self.figures = Some(Figures::new(card, layouts, even, halves));
            self.version += 1;
        }
        if layers.has_shapes() && self.heights.is_none() {
            self.heights = Some(card.texture("heights", [LAND_DOTS; 2], 2, 1, HEIGHTS, DRAWN));
            self.depth = Some(card.texture("depth of heights", [LAND_DOTS; 2], 1, 1, DEPTH, wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default()));
            self.version += 1;
        }
        if layers.has_hatch() && self.hatching.as_ref().is_none_or(|h| h.0 < halves) {
            self.hatching = Some((halves, card.texture("hatching", [LAND_DOTS; 2], halves * 2, 1, HATCHING, DRAWN)));
            self.version += 1;
        }
    }

    /// The looks these maps are drawn with, in the order in which [`Above::draw`] takes them:
    /// the land near and wide, then the figures of each half.
    pub fn looks(nets: &Nets, view: &View) -> Vec<LookRow> {
        let mut out: Vec<LookRow> = nets.land.iter().map(|n| n.look(view, 0.0)).collect();
        for half in 0..2 { for n in &nets.figures { out.push(n.look(view, half as f32)); } }
        out
    }

    /// Draws every map that is needed. `look` binds one of the looks above by its number.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        card: &Card,
        words: &mut wgpu::CommandEncoder,
        pipes: &Pipes,
        layers: &Layers,
        nets: &Nets,
        patches: &Patches,
        told: &wgpu::BindGroup,
        things: &wgpu::BindGroup,
        overlay: &wgpu::BindGroup,
        look: &dyn Fn(&mut wgpu::RenderPass, u32),
    ) {
        let halves = if layers.parted.is_some() { 2 } else { 1 };
        if let (true, Some(heights), Some(depth)) = (layers.has_shapes(), &self.heights, &self.depth) {
            for level in 0..2 {
                let target = one_layer(heights, level);
                let mut run = begin(words, "heights", &[Some(cleared(&target))], Some(depth));
                run.set_pipeline(&pipes.heights);
                run.set_bind_group(0, told, &[]);
                run.set_bind_group(2, things, &[]);
                look(&mut run, level);
                // A flow over a lake lies on the water.
                all_ground(&mut run, patches, true);
            }
        }
        if let (true, Some(f)) = (layers.has_figures(), &self.figures) {
            for half in 0..halves {
                for level in 0..2 {
                    let layer = half * 2 + level;
                    let (colours, values) = (one_layer(&f.colours, layer), one_layer(&f.values, layer));
                    {
                        let mut run = begin(words, "figures", &[Some(cleared(&colours)), Some(cleared(&values))], Some(&f.depth));
                        run.set_pipeline(&pipes.figures);
                        run.set_bind_group(0, told, &[]);
                        run.set_bind_group(2, things, &[]);
                        look(&mut run, 2 + layer);
                        all_ground(&mut run, patches, false);
                    }
                    let net = nets.figures[level as usize];
                    let soft_m = layers.halves[half as usize].soft_m as f64;
                    if soft_m <= 0.0 { continue; }
                    // Over two dots at the least, or one would see the net itself, and bare dots along a shore.
                    let reach = (soft_m.max(2.0 * net.dot) / net.side()) as f32;
                    let two = &f.groups[layer as usize];
                    for (k, step) in [[reach, 0.0], [0.0, reach]].into_iter().enumerate() {
                        let row = SmoothRow { step: [step[0], step[1], 0.0, 0.0] };
                        card.queue.write_buffer(&f.steps[layer as usize * 2 + k], 0, bytemuck::bytes_of(&row));
                        let targets = if k == 0 { [&f.between[0], &f.between[1]] } else { [&colours, &values] };
                        let mut run = begin(words, "smoothing", &[Some(cleared(targets[0])), Some(cleared(targets[1]))], None);
                        run.set_pipeline(&pipes.blur);
                        run.set_bind_group(0, &two[k], &[]);
                        run.draw(0..3, 0..1);
                    }
                }
            }
        }
        if let (true, Some((_, hatching))) = (layers.has_hatch(), &self.hatching) {
            for half in 0..halves {
                for level in 0..2 {
                    let target = one_layer(hatching, half * 2 + level);
                    let mut run = begin(words, "hatching", &[Some(cleared(&target))], None);
                    let corners = layers.halves[half as usize].hatch.clone();
                    if corners.is_empty() { continue; }
                    run.set_pipeline(&pipes.hatch);
                    run.set_bind_group(0, told, &[]);
                    run.set_bind_group(2, overlay, &[]);
                    look(&mut run, level);
                    run.set_vertex_buffer(0, layers.hatch.buffer.slice(..));
                    run.draw(corners, 0..1);
                }
            }
        }
    }
}

impl Figures {
    fn new(card: &Card, layouts: &Layouts, even: &wgpu::Sampler, halves: u32) -> Figures {
        let size = [FIGURE_DOTS; 2];
        let colours = card.texture("figures", size, halves * 2, 1, FIGURES, DRAWN);
        let values = card.texture("values", size, halves * 2, 1, VALUES, DRAWN);
        let depth = card.texture("depth of figures", size, 1, 1, DEPTH, wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
        let between = [FIGURES, VALUES].map(|format| card.texture("half smoothed", size, 1, 1, format, DRAWN).create_view(&Default::default()));
        let steps: Vec<wgpu::Buffer> =
            (0..halves * 4).map(|_| card.room("smoothing", 16, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST)).collect();
        let groups = (0..halves * 2)
            .map(|layer| {
                let (c, v) = (one_layer(&colours, layer), one_layer(&values, layer));
                let group = |k: u32, c: &wgpu::TextureView, v: &wgpu::TextureView| {
                    bound(card, "smoothing", &layouts.blur, &[
                        steps[(layer * 2 + k) as usize].as_entire_binding(),
                        wgpu::BindingResource::TextureView(c),
                        wgpu::BindingResource::TextureView(v),
                        wgpu::BindingResource::Sampler(even),
                    ])
                };
                [group(0, &c, &v), group(1, &between[0], &between[1])]
            })
            .collect();
        Figures { halves, colours, values, depth, between, steps, groups }
    }
}

fn cleared(view: &wgpu::TextureView) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
    }
}

fn begin<'w>(words: &'w mut wgpu::CommandEncoder, name: &str, targets: &[Option<wgpu::RenderPassColorAttachment>], depth: Option<&wgpu::TextureView>) -> wgpu::RenderPass<'w> {
    words.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(name),
        color_attachments: targets,
        depth_stencil_attachment: depth.map(|view| wgpu::RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// The ground of all patches, whether the eye sees them or not: what is smoothed reaches in
/// from outside.
fn all_ground(run: &mut wgpu::RenderPass, patches: &Patches, water: bool) {
    run.set_vertex_buffer(1, patches.slot_numbers.slice(..));
    for o in patches.shown() {
        let many = if water { o.all } else { o.ground };
        if many == 0 { continue; }
        run.set_vertex_buffer(0, o.points.slice(..));
        run.set_index_buffer(o.corners.slice(..), wgpu::IndexFormat::Uint32);
        run.draw_indexed(0..many, 0, o.slot..o.slot + 1);
    }
}
