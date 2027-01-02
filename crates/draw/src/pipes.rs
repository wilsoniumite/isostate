//! The programs that run on the card, one for each kind of thing that is drawn, and what
//! each of them is handed.

use crate::card::{Card, DEPTH, LIGHT};
use wgpu::{BindingType as B, BufferBindingType as Kind, ShaderStages as Stage, VertexFormat as V};

const COMMON: &str = include_str!("shaders/common.wgsl");

/// What each program is handed, by its groups.
pub(crate) struct Layouts {
    /// The scene, the inks and the weather.
    pub told: wgpu::BindGroupLayout,
    /// Shadows and the maps laid over the land.
    pub maps: wgpu::BindGroupLayout,
    /// Patches, things, smoke, a row for each tract, what is seen of a patch in part, and what its fields wear.
    pub things: wgpu::BindGroupLayout,
    pub overlay: wgpu::BindGroupLayout,
    pub fall: wgpu::BindGroupLayout,
    pub pools: wgpu::BindGroupLayout,
    /// From where this part of the picture is seen.
    pub look: wgpu::BindGroupLayout,
    pub blur: wgpu::BindGroupLayout,
    pub finish: wgpu::BindGroupLayout,
    pub sheet: wgpu::BindGroupLayout,
    pub ball: wgpu::BindGroupLayout,
    /// The weather of the last week and of the next.
    pub mixing: wgpu::BindGroupLayout,
}

fn numbers(kind: Kind, dynamic: bool) -> B { B::Buffer { ty: kind, has_dynamic_offset: dynamic, min_binding_size: None } }
fn list() -> B { numbers(Kind::Storage { read_only: true }, false) }
fn texture(many: bool, filterable: bool) -> B {
    B::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: if many { wgpu::TextureViewDimension::D2Array } else { wgpu::TextureViewDimension::D2 },
        multisampled: false,
    }
}
fn sampler() -> B { B::Sampler(wgpu::SamplerBindingType::Filtering) }

impl Layouts {
    pub fn new(device: &wgpu::Device) -> Layouts {
        let both = Stage::VERTEX | Stage::FRAGMENT;
        let layout = |name: &str, rows: &[(Stage, B)]| {
            let entries: Vec<wgpu::BindGroupLayoutEntry> = rows
                .iter()
                .enumerate()
                .map(|(n, (visibility, ty))| wgpu::BindGroupLayoutEntry { binding: n as u32, visibility: *visibility, ty: *ty, count: None })
                .collect();
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(name), entries: &entries })
        };
        let shadow = B::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false };
        Layouts {
            told: layout("told", &[(both, numbers(Kind::Uniform, false)), (both, numbers(Kind::Uniform, false)), (both, texture(true, true)), (both, sampler()), (Stage::FRAGMENT, texture(false, true))]),
            mixing: layout("mixing", &[(Stage::FRAGMENT, numbers(Kind::Uniform, false)), (Stage::FRAGMENT, texture(true, false))]),
            maps: layout("maps", &[
                (Stage::FRAGMENT, shadow),
                (Stage::FRAGMENT, B::Sampler(wgpu::SamplerBindingType::Comparison)),
                (Stage::FRAGMENT, sampler()),
                (Stage::FRAGMENT, texture(true, true)),
                (Stage::FRAGMENT, texture(true, false)),
                (Stage::FRAGMENT, texture(true, true)),
                (both, texture(true, false)),
            ]),
            things: layout("things", &[(Stage::VERTEX, list()), (Stage::VERTEX, list()), (Stage::VERTEX, list()), (Stage::VERTEX, list()), (both, list()), (Stage::VERTEX, list())]),
            overlay: layout("overlay", &[(Stage::VERTEX, list()), (Stage::VERTEX, list())]),
            fall: layout("fall", &[(both, numbers(Kind::Uniform, false))]),
            pools: layout("pools", &[(Stage::VERTEX, list())]),
            look: layout("look", &[(both, numbers(Kind::Uniform, true))]),
            blur: layout("blur", &[
                (Stage::FRAGMENT, numbers(Kind::Uniform, false)),
                (Stage::FRAGMENT, texture(false, true)),
                (Stage::FRAGMENT, texture(false, false)),
                (Stage::FRAGMENT, sampler()),
            ]),
            finish: layout("finish", &[
                (Stage::FRAGMENT, numbers(Kind::Uniform, false)),
                (Stage::FRAGMENT, texture(false, true)),
                (Stage::FRAGMENT, texture(false, true)),
                (Stage::FRAGMENT, sampler()),
            ]),
            sheet: layout("sheet", &[(both, numbers(Kind::Uniform, false)), (Stage::FRAGMENT, texture(false, true)), (Stage::FRAGMENT, sampler()), (Stage::FRAGMENT, texture(false, true))]),
            ball: layout("ball", &[(both, numbers(Kind::Uniform, false))]),
        }
    }
}

/// Bytes in a corner of the ground, of a piece, of a ball, and in the four instance lists.
pub(crate) const GROUND_BYTES: u64 = 28;
pub(crate) const PIECE_BYTES: u64 = 20;
pub(crate) const LUMP_BYTES: u64 = 12;
/// Puffs in a plume, as `smoke.wgsl` counts them.
pub(crate) const PUFFS: u32 = 18;
pub(crate) const HATCH_BYTES: u64 = 24;
pub(crate) const BALL_BYTES: u64 = 20;
pub(crate) const THREAD_BYTES: u64 = 48;
pub(crate) const MARK_BYTES: u64 = 112;

const fn part(format: V, offset: u64, shader_location: u32) -> wgpu::VertexAttribute { wgpu::VertexAttribute { format, offset, shader_location } }

const GROUND: [wgpu::VertexAttribute; 4] = [part(V::Float32x3, 0, 0), part(V::Snorm8x4, 12, 1), part(V::Uint16x4, 16, 2), part(V::Uint32, 24, 4)];
const SLOT: [wgpu::VertexAttribute; 1] = [part(V::Uint32, 0, 5)];
const PIECE: [wgpu::VertexAttribute; 3] = [part(V::Float32x3, 0, 0), part(V::Uint32, 12, 1), part(V::Unorm8x4, 16, 3)];
const WHICH: [wgpu::VertexAttribute; 1] = [part(V::Uint32, 0, 2)];
const LUMP: [wgpu::VertexAttribute; 1] = [part(V::Float32x3, 0, 0)];
const HATCH: [wgpu::VertexAttribute; 2] = [part(V::Float32x2, 0, 0), part(V::Float32x4, 8, 1)];
const BALL: [wgpu::VertexAttribute; 3] = [part(V::Float32x3, 0, 0), part(V::Snorm8x4, 12, 1), part(V::Unorm8x4, 16, 2)];
const THREAD: [wgpu::VertexAttribute; 3] = [part(V::Float32x4, 0, 0), part(V::Float32x4, 16, 1), part(V::Float32x4, 32, 2)];
const MARK: [wgpu::VertexAttribute; 7] = [
    part(V::Float32x4, 0, 0), part(V::Float32x4, 16, 1), part(V::Float32x4, 32, 2), part(V::Float32x4, 48, 3),
    part(V::Float32x4, 64, 4), part(V::Float32x4, 80, 5), part(V::Float32x4, 96, 6),
];

fn by_corner(bytes: u64, parts: &'static [wgpu::VertexAttribute]) -> Option<wgpu::VertexBufferLayout<'static>> {
    Some(wgpu::VertexBufferLayout { array_stride: bytes, step_mode: wgpu::VertexStepMode::Vertex, attributes: parts })
}
fn by_turn(bytes: u64, parts: &'static [wgpu::VertexAttribute]) -> Option<wgpu::VertexBufferLayout<'static>> {
    Some(wgpu::VertexBufferLayout { array_stride: bytes, step_mode: wgpu::VertexStepMode::Instance, attributes: parts })
}

/// What a program is told apart from its text: which corners it reads, what it writes on,
/// what hides it, and at how many places in each dot it looks.
#[allow(clippy::too_many_arguments)]
fn build(
    device: &wgpu::Device,
    name: &str,
    shader: &wgpu::ShaderModule,
    stand: &str,
    paint: Option<&str>,
    layout: &wgpu::PipelineLayout,
    buffers: &[Option<wgpu::VertexBufferLayout>],
    targets: &[Option<wgpu::ColorTargetState>],
    depth: Option<wgpu::DepthStencilState>,
    many: u32,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(name),
        layout: Some(layout),
        vertex: wgpu::VertexState { module: shader, entry_point: Some(stand), compilation_options: Default::default(), buffers },
        // Both sides of every face are drawn: a leaf, a sail and the inside of a broken roof
        // are seen from behind as well.
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: depth,
        multisample: wgpu::MultisampleState { count: many, mask: !0, alpha_to_coverage_enabled: false },
        fragment: paint.map(|paint| wgpu::FragmentState { module: shader, entry_point: Some(paint), compilation_options: Default::default(), targets }),
        multiview_mask: None,
        cache: None,
    })
}

/// Near is 1 and far is 0, so whatever has the larger number is in front.
fn in_front(writes: bool) -> Option<wgpu::DepthStencilState> {
    Some(wgpu::DepthStencilState {
        format: DEPTH,
        depth_write_enabled: Some(writes),
        depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
        stencil: Default::default(),
        bias: Default::default(),
    })
}
fn whatever_stands_there() -> Option<wgpu::DepthStencilState> {
    Some(wgpu::DepthStencilState {
        format: DEPTH,
        depth_write_enabled: Some(false),
        depth_compare: Some(wgpu::CompareFunction::Always),
        stencil: Default::default(),
        bias: Default::default(),
    })
}
fn as_the_sun_sees() -> Option<wgpu::DepthStencilState> {
    Some(wgpu::DepthStencilState {
        format: DEPTH,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil: Default::default(),
        bias: wgpu::DepthBiasState { constant: 2, slope_scale: 1.6, clamp: 0.0 },
    })
}

fn solid(format: wgpu::TextureFormat) -> Option<wgpu::ColorTargetState> { Some(format.into()) }
/// Laid over what is there. How far out of focus a dot is stays as it was.
fn over(format: wgpu::TextureFormat, writes: wgpu::ColorWrites) -> Option<wgpu::ColorTargetState> {
    Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: writes })
}
fn added(format: wgpu::TextureFormat) -> Option<wgpu::ColorTargetState> {
    Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ADDITIVE), write_mask: wgpu::ColorWrites::COLOR })
}

pub(crate) const FIGURES: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// How far up the lines of equal value a spot stands. In halves of this the fourth line lay on a stair of steps forty
/// dots wide, and the edge of every step was drawn as a line.
pub(crate) const VALUES: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
pub(crate) const HATCHING: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub(crate) const HEIGHTS: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
pub(crate) const SEASON: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
pub(crate) const CHOSEN: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

pub(crate) struct Pipes {
    /// How many places in each dot are looked at, which is what makes edges smooth.
    pub many: u32,
    pub ground: wgpu::RenderPipeline,
    pub face: wgpu::RenderPipeline,
    pub hollow: wgpu::RenderPipeline,
    pub water: wgpu::RenderPipeline,
    pub pieces: wgpu::RenderPipeline,
    /// The same three, and further down their shadows, for patches that come or go or are seen in part.
    pub ground_passing: wgpu::RenderPipeline,
    pub water_passing: wgpu::RenderPipeline,
    pub pieces_passing: wgpu::RenderPipeline,
    /// Of what is seen where nothing else lies yet.
    pub ground_under: wgpu::RenderPipeline,
    pub water_under: wgpu::RenderPipeline,
    pub smoke: wgpu::RenderPipeline,
    pub beyond: wgpu::RenderPipeline,
    pub falling: wgpu::RenderPipeline,
    pub lamps: wgpu::RenderPipeline,
    pub rainbow: wgpu::RenderPipeline,
    pub line: wgpu::RenderPipeline,
    pub round: wgpu::RenderPipeline,
    pub ball: wgpu::RenderPipeline,
    pub ball_dark: wgpu::RenderPipeline,
    pub thread: wgpu::RenderPipeline,
    pub shade_ground: wgpu::RenderPipeline,
    pub shade_pieces: wgpu::RenderPipeline,
    pub shade_ground_passing: wgpu::RenderPipeline,
    pub shade_pieces_passing: wgpu::RenderPipeline,
    pub mark: wgpu::RenderPipeline,
    pub figures: wgpu::RenderPipeline,
    pub heights: wgpu::RenderPipeline,
    pub hatch: wgpu::RenderPipeline,
    pub blur: wgpu::RenderPipeline,
    pub mix: wgpu::RenderPipeline,
}

fn module(card: &Card, name: &str, with_common: bool, text: &str) -> wgpu::ShaderModule {
    let source = if with_common { format!("{COMMON}\n{text}") } else { text.to_owned() };
    card.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(source.into()) })
}

fn joined(card: &Card, name: &str, groups: &[Option<&wgpu::BindGroupLayout>]) -> wgpu::PipelineLayout {
    card.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(name), bind_group_layouts: groups, immediate_size: 0 })
}

impl Pipes {
    pub fn new(card: &Card, l: &Layouts, many: u32) -> Pipes {
        let d = &card.device;
        let ground = module(card, "ground", true, include_str!("shaders/ground.wgsl"));
        let pieces = module(card, "pieces", true, include_str!("shaders/pieces.wgsl"));
        let smoke = module(card, "smoke", true, include_str!("shaders/smoke.wgsl"));
        let beyond = module(card, "beyond", true, include_str!("shaders/beyond.wgsl"));
        let falling = module(card, "falling", true, include_str!("shaders/falling.wgsl"));
        let lamps = module(card, "lamps", true, include_str!("shaders/lamps.wgsl"));
        let rainbow = module(card, "rainbow", true, include_str!("shaders/rainbow.wgsl"));
        let lines = module(card, "lines", true, include_str!("shaders/lines.wgsl"));
        let ball = module(card, "ball", false, include_str!("shaders/ball.wgsl"));
        let mix = module(card, "mix", false, include_str!("shaders/mix.wgsl"));
        let blur = module(card, "blur", false, include_str!("shaders/blur.wgsl"));

        let main = joined(card, "main", &[Some(&l.told), Some(&l.maps), Some(&l.things), Some(&l.look)]);
        // Whoever draws a map cannot look at it in the same breath, so it is left out here.
        let making = joined(card, "making", &[Some(&l.told), None, Some(&l.things), Some(&l.look)]);
        let overlay = joined(card, "overlay", &[Some(&l.told), Some(&l.maps), Some(&l.overlay), Some(&l.look)]);
        let hatching = joined(card, "hatching", &[Some(&l.told), None, Some(&l.overlay), Some(&l.look)]);
        let raining = joined(card, "raining", &[Some(&l.told), Some(&l.maps), Some(&l.fall), Some(&l.look)]);
        let pooling = joined(card, "pooling", &[Some(&l.told), Some(&l.maps), Some(&l.pools), Some(&l.look)]);
        let bowing = joined(card, "rainbow", &[Some(&l.told)]);
        let alone = joined(card, "ball", &[Some(&l.ball)]);
        let mixing = joined(card, "mixing", &[Some(&l.mixing)]);
        let blurring = joined(card, "blur", &[Some(&l.blur)]);

        let ground_in = [by_corner(GROUND_BYTES, &GROUND), by_turn(4, &SLOT)];
        let piece_in = [by_corner(PIECE_BYTES, &PIECE), by_turn(4, &WHICH)];
        let lump_in = [by_corner(LUMP_BYTES, &LUMP)];
        let ball_in = [by_corner(BALL_BYTES, &BALL)];
        let thread_in = [by_turn(THREAD_BYTES, &THREAD)];
        let hatch_in = [by_corner(HATCH_BYTES, &HATCH)];

        let light = [solid(LIGHT)];
        let glass = [over(LIGHT, wgpu::ColorWrites::COLOR)];
        let glow = [added(LIGHT)];
        let figures = [solid(FIGURES), solid(VALUES)];
        let heights = [solid(HEIGHTS)];
        let hatched = [over(HATCHING, wgpu::ColorWrites::ALL).map(|t| wgpu::ColorTargetState { blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), ..t })];
        let chosen = [solid(CHOSEN)];

        Pipes {
            many,
            ground: build(d, "ground", &ground, "stand", Some("paint"), &main, &ground_in, &light, in_front(true), many),
            face: build(d, "face", &ground, "stand", Some("paint_face"), &main, &ground_in, &light, in_front(true), many),
            hollow: build(d, "hollow", &ground, "stand", Some("paint_hollow"), &main, &ground_in, &light, in_front(true), many),
            water: build(d, "water", &ground, "stand", Some("paint_water"), &main, &ground_in, &light, in_front(true), many),
            pieces: build(d, "pieces", &pieces, "stand", Some("paint"), &main, &piece_in, &light, in_front(true), many),
            ground_passing: build(d, "ground, passing", &ground, "stand_passing", Some("paint_passing"), &main, &ground_in, &light, in_front(true), many),
            water_passing: build(d, "water, passing", &ground, "stand_passing", Some("paint_water_passing"), &main, &ground_in, &light, in_front(true), many),
            pieces_passing: build(d, "pieces, passing", &pieces, "stand_passing", Some("paint_passing"), &main, &piece_in, &light, in_front(true), many),
            ground_under: build(d, "ground, under", &ground, "stand_under", Some("paint"), &main, &ground_in, &light, in_front(true), many),
            water_under: build(d, "water, under", &ground, "stand_under", Some("paint_water"), &main, &ground_in, &light, in_front(true), many),
            smoke: build(d, "smoke", &smoke, "stand", Some("paint"), &main, &lump_in, &glass, in_front(false), many),
            beyond: build(d, "beyond", &beyond, "whole", Some("paint"), &main, &[], &light, in_front(true), many),
            falling: build(d, "falling", &falling, "drop_down", Some("paint"), &raining, &[], &glass, in_front(false), many),
            lamps: build(d, "lamps", &lamps, "spread_out", Some("paint"), &pooling, &[], &glow, in_front(false), many),
            rainbow: build(d, "rainbow", &rainbow, "whole", Some("paint"), &bowing, &[], &glow, whatever_stands_there(), many),
            line: build(d, "line", &lines, "draw_line", Some("paint_line"), &overlay, &[], &glass, in_front(false), many),
            round: build(d, "round", &lines, "draw_round", Some("paint_round"), &overlay, &[], &glass, whatever_stands_there(), many),
            ball: build(d, "ball", &ball, "stand", Some("paint"), &alone, &ball_in, &light, in_front(true), many),
            ball_dark: build(d, "dark", &ball, "whole", Some("paint_dark"), &alone, &[], &light, whatever_stands_there(), many),
            thread: build(d, "thread", &ball, "draw_thread", Some("paint_thread"), &alone, &thread_in, &glass, in_front(false), many),
            shade_ground: build(d, "shade of ground", &ground, "stand_in_sun", Some("shade"), &making, &ground_in, &[], as_the_sun_sees(), 1),
            shade_pieces: build(d, "shade of pieces", &pieces, "stand_in_sun", None, &making, &piece_in, &[], as_the_sun_sees(), 1),
            shade_ground_passing: build(d, "shade of ground, passing", &ground, "stand_in_sun_passing", Some("shade_passing"), &making, &ground_in, &[], as_the_sun_sees(), 1),
            shade_pieces_passing: build(d, "shade of pieces, passing", &pieces, "stand_in_sun_passing", Some("shade_passing"), &making, &piece_in, &[], as_the_sun_sees(), 1),
            mark: build(d, "chosen", &pieces, "stand", Some("mark"), &making, &piece_in, &chosen, None, 1),
            figures: build(d, "figures", &ground, "stand_above", Some("write_figures"), &making, &ground_in, &figures, in_front(true), 1),
            heights: build(d, "heights", &ground, "stand_above", Some("write_height"), &making, &ground_in, &heights, in_front(true), 1),
            hatch: build(d, "hatch", &lines, "lay_hatch", Some("write_hatch"), &hatching, &hatch_in, &hatched, None, 1),
            blur: build(d, "blur", &blur, "whole", Some("soften"), &blurring, &[], &figures, None, 1),
            mix: build(d, "mix", &mix, "whole", Some("mix_both"), &mixing, &[], &[solid(SEASON), solid(SEASON), solid(SEASON)], None, 1),
        }
    }
}

/// The last step, which depends on the kind of paper it is written on.
pub(crate) struct Finals {
    pub format: wgpu::TextureFormat,
    pub finish: wgpu::RenderPipeline,
    pub sheet: wgpu::RenderPipeline,
}

impl Finals {
    pub fn new(card: &Card, l: &Layouts, format: wgpu::TextureFormat) -> Finals {
        let finish = module(card, "finish", false, include_str!("shaders/finish.wgsl"));
        let sheet = module(card, "sheet", false, include_str!("shaders/sheet.wgsl"));
        let finishing = joined(card, "finish", &[Some(&l.finish)]);
        let flat = joined(card, "sheet", &[Some(&l.sheet)]);
        let marks = [by_turn(MARK_BYTES, &MARK)];
        let paper = [solid(format)];
        let laid = [over(format, wgpu::ColorWrites::ALL)];
        Finals {
            format,
            finish: build(&card.device, "finish", &finish, "whole", Some("paint"), &finishing, &[], &paper, None, 1),
            sheet: build(&card.device, "sheet", &sheet, "put", Some("paint"), &flat, &marks, &laid, None, 1),
        }
    }
}

/// Numbers for the card, bound as one group in the order of the layout.
pub(crate) fn bound(card: &Card, name: &str, layout: &wgpu::BindGroupLayout, what: &[wgpu::BindingResource]) -> wgpu::BindGroup {
    let entries: Vec<wgpu::BindGroupEntry> = what.iter().enumerate().map(|(n, r)| wgpu::BindGroupEntry { binding: n as u32, resource: r.clone() }).collect();
    card.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(name), layout, entries: &entries })
}
