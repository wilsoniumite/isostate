//! Little icons for the interface, drawn at startup from signed distance
//! shapes, so there are no image files to ship and every icon shares one hand.
//!
//! Most are drawn in white and tinted where they are used (`ImageNode::color`);
//! the coin keeps its own gold.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource, Clone)]
pub struct Icons {
    pub coin: Handle<Image>,
    pub works: Handle<Image>,
    pub land: Handle<Image>,
    pub people: Handle<Image>,
    pub family: Handle<Image>,
    pub holdings: Handle<Image>,
    pub markets: Handle<Image>,
    pub news: Handle<Image>,
    pub map: Handle<Image>,
    /// the sandbox's Hand tab
    pub pen: Handle<Image>,
    /// the sandbox's Rules tab
    pub scales: Handle<Image>,
    /// the tray's tools (`sandbox::tool_chip`): Look, Harvest
    pub eye: Handle<Image>,
    pub sheaf: Handle<Image>,
    /// tools still to come, drawn now so that their stages need not come here:
    /// an idea (the lamp), a town (the market cross), a road and a railway
    /// (works is `works`)
    #[allow(dead_code)]
    pub lamp: Handle<Image>,
    #[allow(dead_code)]
    pub cross: Handle<Image>,
    #[allow(dead_code)]
    pub road: Handle<Image>,
    #[allow(dead_code)]
    pub rail: Handle<Image>,
    /// a link that leaves the game, to Wikipedia (tips.rs): an arrow up and to the right
    pub out: Handle<Image>,
    /// triangles for the goods list (goods_list.rs), which the type lacks: a
    /// price up and down, and a section or group shut (pointing right; open
    /// points down)
    pub up: Handle<Image>,
    pub down: Handle<Image>,
    pub right: Handle<Image>,
    /// the crests a family may bear on its shield, in the order of `CRESTS`, and how many pixels
    /// across they are drawn (`fit_crests`)
    pub crests: Vec<Handle<Image>>,
    pub crest_px: usize,
}

/// The crests a family may bear on its shield (Lexi: "Instead of the letter I think you should get
/// to pick a crest, maybe some half dozen different simple icons to pick from for now. Like a
/// lion, three crowns, a snowflake. Look at some real life historical crests for inspiration"):
/// the lion rampant of England, Scotland and Bohemia; the three crowns of Sweden; a snowflake; the
/// tower of Castile; the fleur-de-lis of France; the ship of the Hanseatic towns. The words are
/// what a game's choice is kept as (`saves::crest_given`).
pub const CRESTS: [&str; 6] = ["lion", "crowns", "snowflake", "tower", "lily", "ship"];

/// Each crest's name, for the card that offers them.
pub const CREST_NAMES: [&str; 6] = ["A lion rampant", "Three crowns", "A snowflake", "A tower", "A fleur-de-lis", "A ship"];

/// How large a crest is shown, on the family's shield and on the card that offers them.
pub const CREST_SIZE: f32 = 28.0;

/// The crests, drawn `n` pixels across. They are drawn at the size the screen shows them, pixel for
/// pixel (`fit_crests`): at 28 pixels the least resampling softens a lion's claws and jaws.
pub fn crests(n: usize) -> Vec<Image> {
    vec![lion(n), crowns(n), snowflake(n), tower(n), lily(n), ship(n)]
}

/// The crests drawn again whenever the size the screen shows them at changes: at the start, and
/// when the window is taken to a screen of another scale.
pub fn fit_crests(windows: Query<&Window, With<bevy::window::PrimaryWindow>>, ui_scale: Option<Res<UiScale>>, mut icons: ResMut<Icons>, mut images: ResMut<Assets<Image>>) {
    let Ok(window) = windows.single() else { return };
    let px = (CREST_SIZE * window.scale_factor() * ui_scale.map_or(1.0, |s| s.0)).round() as usize;
    if px == 0 || px == icons.crest_px {
        return;
    }
    for (handle, img) in icons.crests.iter().zip(crests(px)) {
        let _ = images.insert(handle, img);
    }
    icons.crest_px = px;
}

/// The lion rampant, looking out to the left: up on one hind leg and striking with the other, both
/// forepaws raised with their claws out, the mane scalloped about its head, its jaws open and its
/// tail curled up behind.
fn lion(n: usize) -> Image {
    let mut c = Canvas::sized(n);
    // the body: a deep chest narrowing to the waist, and the haunch round behind
    c.fill(&taper(0.45, 0.38, 0.57, 0.62, 0.125, 0.08), WHITE);
    c.fill(&circle(0.59, 0.645, 0.09), WHITE);
    // the head and the mane about it, scalloped from the crown down the nape
    c.fill(&circle(0.46, 0.26, 0.13), WHITE);
    for k in 0..8 {
        let a = -1.9 + k as f32 * 0.45;
        c.fill(&circle(0.46 + a.cos() * 0.13, 0.26 + a.sin() * 0.13, 0.042), WHITE);
    }
    // the brow, the square muzzle and the jaw
    c.fill(&circle(0.37, 0.21, 0.08), WHITE);
    c.fill(&rbox(0.29, 0.205, 0.06, 0.04, 0.02), WHITE);
    c.fill(&rbox(0.31, 0.29, 0.05, 0.025, 0.02), WHITE);
    // the forelegs, one raised high and one lower
    c.fill(&curve([(0.42, 0.38), (0.33, 0.40), (0.25, 0.34), (0.20, 0.24)], 0.06, 0.035), WHITE);
    c.fill(&curve([(0.47, 0.50), (0.38, 0.53), (0.30, 0.51), (0.23, 0.45)], 0.06, 0.035), WHITE);
    // the hind leg it stands on, its foot flat, and the one raised to strike
    c.fill(&curve([(0.61, 0.68), (0.57, 0.79), (0.50, 0.78), (0.53, 0.88)], 0.07, 0.038), WHITE);
    c.fill(&segment(0.53, 0.89, 0.43, 0.90, 0.034), WHITE);
    c.fill(&curve([(0.55, 0.62), (0.45, 0.64), (0.38, 0.70), (0.33, 0.77)], 0.065, 0.034), WHITE);
    // the tail, up and over behind, with its tuft
    c.fill(&curve([(0.67, 0.64), (0.86, 0.62), (0.84, 0.40), (0.73, 0.37)], 0.03, 0.022), WHITE);
    c.fill(&circle(0.71, 0.345, 0.045), WHITE);
    // three claws at each paw, spread about the way it reaches
    for (x, y, dx, dy) in [(0.20f32, 0.24f32, -0.6f32, -0.8f32), (0.23, 0.45, -0.75, -0.65), (0.33, 0.77, -0.6, 0.8), (0.43, 0.90, -1.0, 0.0)] {
        for k in [-1.0, 0.0, 1.0] {
            let a = dy.atan2(dx) + k * 0.6;
            c.fill(&segment(x, y, x + a.cos() * 0.07, y + a.sin() * 0.07, 0.017), WHITE);
        }
    }
    // the open jaws, and the eye
    c.erase(&poly(vec![(0.22, 0.25), (0.33, 0.245), (0.22, 0.275)]));
    c.erase(&circle(0.365, 0.185, 0.02));
    c.image()
}

/// Three open crowns, two above and one below.
fn crowns(n: usize) -> Image {
    let mut c = Canvas::sized(n);
    for (x, y) in [(0.31, 0.33), (0.69, 0.33), (0.5, 0.7)] {
        // the band, its three points and a ball on each
        c.fill(&rbox(x, y + 0.045, 0.15, 0.055, 0.014), WHITE);
        for (dx, h) in [(-0.11, 0.11), (0.0, 0.15), (0.11, 0.11)] {
            c.fill(&poly(vec![(x + dx - 0.055, y + 0.0), (x + dx + 0.055, y + 0.0), (x + dx, y - h)]), WHITE);
            c.fill(&circle(x + dx, y - h - 0.012, 0.027), WHITE);
        }
        // a row of jewels let into the band
        for dx in [-0.075, 0.0, 0.075] {
            c.erase(&circle(x + dx, y + 0.045, 0.017));
        }
    }
    c.image()
}

/// A snowflake: six arms, each with a pair of branches.
fn snowflake(n: usize) -> Image {
    let mut c = Canvas::sized(n);
    for k in 0..6 {
        let a = k as f32 * std::f32::consts::FRAC_PI_3 + std::f32::consts::FRAC_PI_2;
        let (dx, dy) = (a.cos(), a.sin());
        c.fill(&segment(0.5, 0.5, 0.5 + dx * 0.38, 0.5 + dy * 0.38, 0.032), WHITE);
        for side in [-1.0f32, 1.0] {
            let b = a + side * 0.75;
            let (bx, by) = (0.5 + dx * 0.22, 0.5 + dy * 0.22);
            c.fill(&segment(bx, by, bx + b.cos() * 0.12, by + b.sin() * 0.12, 0.026), WHITE);
        }
    }
    c.fill(&circle(0.5, 0.5, 0.07), WHITE);
    c.erase(&circle(0.5, 0.5, 0.03));
    c.image()
}

/// A tower: its battlements, a window and the arch of its door.
fn tower(n: usize) -> Image {
    let mut c = Canvas::sized(n);
    c.fill(&rbox(0.5, 0.6, 0.19, 0.28, 0.01), WHITE);
    c.fill(&rbox(0.5, 0.29, 0.25, 0.07, 0.01), WHITE);
    // the gaps between the battlements
    for x in [0.39, 0.61] {
        c.erase(&rbox(x, 0.24, 0.045, 0.045, 0.0));
    }
    // a window, and the door with its round head
    c.erase(&rbox(0.5, 0.47, 0.03, 0.06, 0.01));
    c.erase(&rbox(0.5, 0.8, 0.075, 0.09, 0.0));
    c.erase(&circle(0.5, 0.71, 0.075));
    c.image()
}

/// The fleur-de-lis: its tall pointed middle petal, the two that rise out beside it and arch over
/// with their tips hanging outward, the band that binds the three, and below it the foot, a point
/// between two short curls. A thin gap parts the middle petal and the band from what lies behind
/// them, as the lines of a painted one do.
fn lily(n: usize) -> Image {
    let mut c = Canvas::sized(n);
    for side in [-1.0f32, 1.0] {
        let x = |d: f32| 0.5 + side * d;
        c.fill(&curve([(x(0.07), 0.60), (x(0.08), 0.36), (x(0.36), 0.18), (x(0.38), 0.50)], 0.08, 0.018), WHITE);
        c.fill(&curve([(x(0.04), 0.66), (x(0.10), 0.74), (x(0.20), 0.70), (x(0.21), 0.82)], 0.045, 0.016), WHITE);
    }
    let middle = || lens(0.5, 0.33, 0.12, 0.25);
    c.erase(&grow(middle(), 0.03));
    c.fill(&middle(), WHITE);
    c.fill(&lens(0.5, 0.72, 0.055, 0.13), WHITE);
    let band = || rbox(0.5, 0.625, 0.22, 0.04, 0.02);
    c.erase(&grow(band(), 0.028));
    c.fill(&band(), WHITE);
    c.image()
}

/// A ship, a cog of the Hanseatic towns: its hull, its square sail on the mast, and a pennant.
fn ship(n: usize) -> Image {
    let mut c = Canvas::sized(n);
    c.fill(&poly(vec![(0.14, 0.6), (0.86, 0.6), (0.74, 0.8), (0.26, 0.8)]), WHITE);
    c.fill(&segment(0.5, 0.18, 0.5, 0.6, 0.024), WHITE);
    c.fill(&rbox(0.5, 0.39, 0.19, 0.15, 0.03), WHITE);
    c.erase(&segment(0.3, 0.39, 0.7, 0.39, 0.008));
    c.fill(&poly(vec![(0.5, 0.11), (0.69, 0.15), (0.5, 0.19)]), WHITE);
    c.image()
}

/// How many pixels across an icon is drawn. Most are shown at 15, so each carries copies of itself
/// at half the size and half again (`Canvas::image`) for the picture to be read from near the size
/// it is shown at. (The crests are drawn at the size they are shown instead: `fit_crests`.)
const N: usize = 128;

struct Canvas {
    n: usize,
    px: Vec<[f32; 4]>,
}

type Sdf = dyn Fn(f32, f32) -> f32;

impl Canvas {
    fn new() -> Canvas {
        Canvas::sized(N)
    }

    /// A canvas `n` pixels across: the crests are drawn at the size they are shown.
    fn sized(n: usize) -> Canvas {
        Canvas { n, px: vec![[0.0; 4]; n * n] }
    }

    /// Paint where the shape's distance is below zero, with a one-pixel soft edge.
    fn fill(&mut self, sdf: &Sdf, col: [f32; 4]) {
        let n = self.n;
        for y in 0..n {
            for x in 0..n {
                let (u, v) = ((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32);
                let a = (0.5 - sdf(u, v) * n as f32).clamp(0.0, 1.0) * col[3];
                if a <= 0.0 {
                    continue;
                }
                let d = &mut self.px[y * n + x];
                let out_a = a + d[3] * (1.0 - a);
                for i in 0..3 {
                    d[i] = (col[i] * a + d[i] * d[3] * (1.0 - a)) / out_a.max(1e-6);
                }
                d[3] = out_a;
            }
        }
    }

    /// Cut the shape out of what is painted, with the same soft edge.
    fn erase(&mut self, sdf: &Sdf) {
        let n = self.n;
        for y in 0..n {
            for x in 0..n {
                let (u, v) = ((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32);
                let a = (0.5 - sdf(u, v) * n as f32).clamp(0.0, 1.0);
                self.px[y * n + x][3] *= 1.0 - a;
            }
        }
    }

    /// The picture, and below it copies of it each half the size of the last, for as long as the
    /// size halves evenly: down to a single pixel for an icon drawn `N` across (mipmaps). An icon
    /// is shown at a fifth of the size it is drawn at, or less: read straight from the drawing,
    /// the few pixels taken for each one shown skip over the rest, and edges go ragged and thin
    /// strokes break up. From a copy near its own size, nothing is skipped.
    fn image(mut self) -> Image {
        let n = self.n;
        // where nothing is painted, the colour of what is, so that an edge read between the two
        // fades out in its own colour and not toward black (a grey rim round a white icon)
        let painted = self.px.iter().fold([0.0f32; 4], |s, p| [s[0] + linear(p[0]) * p[3], s[1] + linear(p[1]) * p[3], s[2] + linear(p[2]) * p[3], s[3] + p[3]]);
        let own = [0, 1, 2].map(|k| srgb(painted[k] / painted[3].max(1e-6)));
        for p in self.px.iter_mut().filter(|p| p[3] <= 0.0) {
            *p = [own[0], own[1], own[2], 0.0];
        }
        // colours are given in sRGB, which is what the texture holds
        let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
        let mut bytes: Vec<u8> = self.px.iter().flat_map(|p| p.map(byte)).collect();
        let drawn = bytes.clone();
        // each copy is the last one's pixels averaged four at a time, as light adds up (in linear
        // colour, each weighted by how much of it is painted)
        let mut level: Vec<[f32; 4]> = self.px.iter().map(|p| [linear(p[0]) * p[3], linear(p[1]) * p[3], linear(p[2]) * p[3], p[3]]).collect();
        let (mut size, mut levels) = (n, 1);
        while size > 1 && size % 2 == 0 {
            let half = size / 2;
            level = (0..half * half)
                .map(|i| {
                    let (x, y) = (i % half * 2, i / half * 2);
                    let mut sum = [0.0f32; 4];
                    for q in [level[y * size + x], level[y * size + x + 1], level[(y + 1) * size + x], level[(y + 1) * size + x + 1]] {
                        for k in 0..4 {
                            sum[k] += q[k] * 0.25;
                        }
                    }
                    sum
                })
                .collect();
            for q in &level {
                let colour = |k: usize| if q[3] > 0.0 { srgb(q[k] / q[3]) } else { own[k] };
                bytes.extend([byte(colour(0)), byte(colour(1)), byte(colour(2)), byte(q[3])]);
            }
            (size, levels) = (half, levels + 1);
        }
        let mut img = Image::new(
            Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 },
            TextureDimension::D2,
            drawn,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        img.data = Some(bytes);
        img.texture_descriptor.mip_level_count = levels;
        // (linear between pixels, and between one copy and the next)
        img.sampler = ImageSampler::linear();
        img
    }
}

/// An sRGB colour channel as light, and back.
fn linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn srgb(c: f32) -> f32 {
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

fn rgb(h: u32) -> [f32; 4] {
    [((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0]
}

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

fn circle(cx: f32, cy: f32, r: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r
}

fn rbox(cx: f32, cy: f32, hw: f32, hh: f32, rad: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let (qx, qy) = ((x - cx).abs() - hw + rad, (y - cy).abs() - hh + rad);
        (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - rad
    }
}

/// A convex polygon, its points in either order round the edge.
fn poly(pts: Vec<(f32, f32)>) -> impl Fn(f32, f32) -> f32 {
    let area: f32 = (0..pts.len()).map(|i| {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        a.0 * b.1 - b.0 * a.1
    }).sum();
    let flip = if area < 0.0 { -1.0 } else { 1.0 };
    move |x, y| {
        let mut d = f32::MIN;
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let (ex, ey) = (b.0 - a.0, b.1 - a.1);
            let len = (ex * ex + ey * ey).sqrt().max(1e-6);
            // outward normal
            let (nx, ny) = (flip * ey / len, -flip * ex / len);
            d = d.max((x - a.0) * nx + (y - a.1) * ny);
        }
        d
    }
}

fn ring(cx: f32, cy: f32, r: f32, t: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r).abs() - t
}

/// A stroke of width `2 t` from (ax, ay) to (bx, by), with round ends.
fn segment(ax: f32, ay: f32, bx: f32, by: f32, t: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let (px, py, ex, ey) = (x - ax, y - ay, bx - ax, by - ay);
        let h = ((px * ex + py * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
        ((px - ex * h).powi(2) + (py - ey * h).powi(2)).sqrt() - t
    }
}

/// A stroke from (ax, ay) to (bx, by), `2 ra` wide at its start and `2 rb` at its end.
fn taper(ax: f32, ay: f32, bx: f32, by: f32, ra: f32, rb: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let (px, py, ex, ey) = (x - ax, y - ay, bx - ax, by - ay);
        let h = ((px * ex + py * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
        ((px - ex * h).powi(2) + (py - ey * h).powi(2)).sqrt() - (ra + (rb - ra) * h)
    }
}

/// A stroke along a curve (a cubic Bézier: from its first point to its last, drawn toward the two
/// between), `2 r0` wide at its start and `2 r1` at its end: a limb, a petal, a tail. It is laid as
/// short tapering strokes end to end, too short to show their joins.
fn curve(p: [(f32, f32); 4], r0: f32, r1: f32) -> impl Fn(f32, f32) -> f32 {
    const STEPS: usize = 24;
    let at = |t: f32| {
        let m = 1.0 - t;
        let w = [m * m * m, 3.0 * m * m * t, 3.0 * m * t * t, t * t * t];
        (0..4).fold((0.0, 0.0), |(x, y), i| (x + w[i] * p[i].0, y + w[i] * p[i].1))
    };
    let pieces: Vec<_> = (0..STEPS)
        .map(|k| {
            let (t0, t1) = (k as f32 / STEPS as f32, (k + 1) as f32 / STEPS as f32);
            let (a, b) = (at(t0), at(t1));
            taper(a.0, a.1, b.0, b.1, r0 + (r1 - r0) * t0, r0 + (r1 - r0) * t1)
        })
        .collect();
    move |x, y| pieces.iter().map(|f| f(x, y)).fold(f32::MAX, f32::min)
}

/// A petal standing upright, pointed at top and bottom, `hw` wide and `hh` tall either side of its
/// middle: what two circles side by side have in common.
fn lens(cx: f32, cy: f32, hw: f32, hh: f32) -> impl Fn(f32, f32) -> f32 {
    let r = (hw * hw + hh * hh) / (2.0 * hw);
    let (left, right) = (circle(cx - (r - hw), cy, r), circle(cx + (r - hw), cy, r));
    move |x, y| left(x, y).max(right(x, y))
}

/// The shape made larger all round by `by`.
fn grow(sdf: impl Fn(f32, f32) -> f32, by: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| sdf(x, y) - by
}

/// The lower half of a circle: a pan of the scales.
fn bowl(cx: f32, cy: f32, r: f32) -> impl Fn(f32, f32) -> f32 {
    let disc = circle(cx, cy, r);
    move |x, y| disc(x, y).max(cy - y)
}

fn pen() -> Image {
    let mut c = Canvas::new();
    // a dip pen held slanting: the holder, the nib to the lower left, and the line it has drawn
    c.fill(&poly(vec![(0.52, 0.30), (0.80, 0.02), (0.98, 0.20), (0.70, 0.48)]), WHITE);
    c.fill(&poly(vec![(0.50, 0.32), (0.68, 0.50), (0.22, 0.78)]), WHITE);
    // the slit down the nib
    c.erase(&segment(0.38, 0.62, 0.56, 0.44, 0.022));
    // and the break between holder and nib
    c.erase(&segment(0.47, 0.29, 0.73, 0.55, 0.018));
    c.fill(&rbox(0.36, 0.90, 0.30, 0.03, 0.03), [1.0, 1.0, 1.0, 0.6]);
    c.image()
}

fn scales() -> Image {
    let mut c = Canvas::new();
    // a pair of scales: the post on its foot, the beam, and a pan hung from each end
    c.fill(&rbox(0.5, 0.52, 0.035, 0.36, 0.02), WHITE);
    c.fill(&rbox(0.5, 0.90, 0.20, 0.04, 0.03), WHITE);
    c.fill(&circle(0.5, 0.15, 0.06), WHITE);
    c.fill(&rbox(0.5, 0.22, 0.40, 0.025, 0.02), WHITE);
    for x in [0.18, 0.82] {
        c.fill(&segment(x, 0.22, x - 0.12, 0.56, 0.014), WHITE);
        c.fill(&segment(x, 0.22, x + 0.12, 0.56, 0.014), WHITE);
        c.fill(&bowl(x, 0.56, 0.16), WHITE);
    }
    c.image()
}

/// An oval as wide as `rx` and as tall as `ry` either side of its centre (near
/// its edge the distance is close enough for a soft edge one pixel wide).
fn oval(cx: f32, cy: f32, rx: f32, ry: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| (((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)).sqrt().mul_add(rx.min(ry), -rx.min(ry))
}

/// The almond of an eye: what two circles, one above and one below, have in common.
fn almond(cx: f32, cy: f32, r: f32, off: f32) -> impl Fn(f32, f32) -> f32 {
    let (top, bottom) = (circle(cx, cy + off, r), circle(cx, cy - off, r));
    move |x, y| top(x, y).max(bottom(x, y))
}

fn eye() -> Image {
    let mut c = Canvas::new();
    // an almond, solid so that it reads at the size of a chip's word, the white of the eye
    // round the iris cut out of it, and the iris with a glint
    c.fill(&almond(0.5, 0.5, 0.58, 0.4), WHITE);
    c.erase(&circle(0.5, 0.5, 0.22));
    c.fill(&circle(0.5, 0.5, 0.13), WHITE);
    c.erase(&circle(0.455, 0.455, 0.04));
    c.image()
}

fn sheaf() -> Image {
    let mut c = Canvas::new();
    // a sheaf of corn: the stalks gathered at a band and spread above and below it, an ear on each
    for i in -2..=2 {
        let s = i as f32;
        c.fill(&segment(0.5 + s * 0.03, 0.6, 0.5 + s * 0.09, 0.3, 0.035), WHITE);
        c.fill(&segment(0.5 + s * 0.03, 0.6, 0.5 + s * 0.075, 0.93, 0.035), WHITE);
        c.fill(&oval(0.5 + s * 0.1, 0.19, 0.05, 0.12), WHITE);
    }
    // the band, with a gap either side of it
    c.erase(&rbox(0.5, 0.6, 0.24, 0.075, 0.03));
    c.fill(&rbox(0.5, 0.6, 0.19, 0.045, 0.03), WHITE);
    c.image()
}

fn lamp() -> Image {
    let mut c = Canvas::new();
    // an oil lamp: the bowl on its foot, the lid, a spout to the right and a handle to the left,
    // and a flame at the spout's tip with its light about it
    c.fill(&bowl(0.38, 0.64, 0.24), WHITE);
    c.fill(&rbox(0.38, 0.64, 0.26, 0.03, 0.02), WHITE);
    c.fill(&rbox(0.38, 0.9, 0.11, 0.03, 0.02), WHITE);
    c.fill(&segment(0.38, 0.84, 0.38, 0.9, 0.04), WHITE);
    c.fill(&poly(vec![(0.55, 0.64), (0.8, 0.56), (0.8, 0.62), (0.6, 0.77)]), WHITE);
    c.fill(&ring(0.1, 0.71, 0.075, 0.025), WHITE);
    // the flame stands on the spout's tip, and three strokes of light go out from it
    let (fx, fy) = (0.78, 0.42);
    c.fill(&circle(fx, fy, 0.075), WHITE);
    c.fill(&poly(vec![(fx - 0.075, fy), (fx + 0.075, fy), (fx, fy - 0.22)]), WHITE);
    for (dx, dy) in [(-1.0f32, -0.15f32), (-0.7, -0.72), (0.7, -0.72)] {
        let (ux, uy) = (dx / dx.hypot(dy), dy / dx.hypot(dy));
        let (cx, cy) = (fx, fy - 0.06);
        c.fill(&segment(cx + ux * 0.17, cy + uy * 0.17, cx + ux * 0.25, cy + uy * 0.25, 0.018), [1.0, 1.0, 1.0, 0.75]);
    }
    c.image()
}

fn market_cross() -> Image {
    let mut c = Canvas::new();
    // a market cross: three steps, the shaft, and the cross at its head
    for (i, hw) in [0.38, 0.28, 0.18].iter().enumerate() {
        c.fill(&rbox(0.5, 0.9 - i as f32 * 0.08, *hw, 0.04, 0.015), WHITE);
    }
    c.fill(&rbox(0.5, 0.42, 0.05, 0.27, 0.02), WHITE);
    c.fill(&rbox(0.5, 0.26, 0.18, 0.045, 0.02), WHITE);
    c.fill(&circle(0.5, 0.1, 0.05), WHITE);
    c.image()
}

fn road() -> Image {
    let mut c = Canvas::new();
    // a road going off to the skyline, and the marks down its middle
    c.fill(&poly(vec![(0.06, 0.95), (0.42, 0.1), (0.58, 0.1), (0.94, 0.95)]), WHITE);
    c.erase(&segment(0.5, 0.8, 0.5, 0.9, 0.035));
    c.erase(&segment(0.5, 0.52, 0.5, 0.62, 0.026));
    c.erase(&segment(0.5, 0.28, 0.5, 0.35, 0.018));
    c.image()
}

fn out() -> Image {
    let mut c = Canvas::new();
    // the shaft, from the lower left toward the upper right, and the head at its end
    let n = (0.045, 0.045);
    let (a, b) = ((0.22, 0.78), (0.62, 0.38));
    c.fill(&poly(vec![(a.0 + n.0, a.1 + n.1), (b.0 + n.0, b.1 + n.1), (b.0 - n.0, b.1 - n.1), (a.0 - n.0, a.1 - n.1)]), WHITE);
    c.fill(&poly(vec![(0.80, 0.20), (0.80, 0.62), (0.38, 0.20)]), WHITE);
    c.image()
}

/// A triangle pointing up (0), down (1) or right (2).
fn triangle(way: u8) -> Image {
    let mut c = Canvas::new();
    let pts = match way {
        0 => vec![(0.5, 0.18), (0.88, 0.80), (0.12, 0.80)],
        1 => vec![(0.12, 0.22), (0.88, 0.22), (0.5, 0.84)],
        _ => vec![(0.22, 0.12), (0.84, 0.5), (0.22, 0.88)],
    };
    c.fill(&poly(pts), WHITE);
    c.image()
}

fn rail() -> Image {
    let mut c = Canvas::new();
    // a railway going off to the skyline: the sleepers, and the two rails over them
    for (y, hw) in [(0.88, 0.36), (0.66, 0.29), (0.47, 0.23), (0.3, 0.18), (0.16, 0.14)] {
        c.fill(&rbox(0.5, y, hw, 0.025 + 0.02 * y, 0.01), [1.0, 1.0, 1.0, 0.65]);
    }
    c.fill(&segment(0.24, 0.96, 0.42, 0.06, 0.03), WHITE);
    c.fill(&segment(0.76, 0.96, 0.58, 0.06, 0.03), WHITE);
    c.image()
}

fn coin() -> Image {
    let mut c = Canvas::new();
    c.fill(&circle(0.5, 0.53, 0.40), rgb(0x9a6a1c));
    c.fill(&circle(0.5, 0.5, 0.40), rgb(0xe8b84e));
    c.fill(&ring(0.5, 0.5, 0.29, 0.025), rgb(0xc48f2c));
    // a shine
    c.fill(&rbox(0.38, 0.34, 0.035, 0.09, 0.035), [1.0, 0.97, 0.85, 0.75]);
    c.image()
}

fn works() -> Image {
    let mut c = Canvas::new();
    // two saw-tooth roofs over a long shed, and a chimney with a puff
    c.fill(&rbox(0.68, 0.36, 0.06, 0.2, 0.02), WHITE);
    c.fill(&rbox(0.5, 0.7, 0.36, 0.17, 0.04), WHITE);
    c.fill(&poly(vec![(0.14, 0.55), (0.14, 0.38), (0.36, 0.55)]), WHITE);
    c.fill(&poly(vec![(0.36, 0.55), (0.36, 0.38), (0.58, 0.55)]), WHITE);
    c.fill(&circle(0.71, 0.13, 0.07), [1.0, 1.0, 1.0, 0.8]);
    c.fill(&circle(0.82, 0.09, 0.05), [1.0, 1.0, 1.0, 0.6]);
    c.image()
}

fn land() -> Image {
    let mut c = Canvas::new();
    // a field with furrows, and a fence post at each corner
    let field = rbox(0.5, 0.55, 0.36, 0.3, 0.06);
    c.fill(&field, [1.0, 1.0, 1.0, 0.45]);
    for i in 0..4 {
        let y = 0.36 + i as f32 * 0.125;
        c.fill(&rbox(0.5, y, 0.3, 0.025, 0.02), WHITE);
    }
    c.image()
}

fn people() -> Image {
    let mut c = Canvas::new();
    c.fill(&circle(0.35, 0.33, 0.12), [1.0, 1.0, 1.0, 0.7]);
    c.fill(&rbox(0.35, 0.72, 0.19, 0.18, 0.15), [1.0, 1.0, 1.0, 0.7]);
    c.fill(&circle(0.63, 0.38, 0.13), WHITE);
    c.fill(&rbox(0.63, 0.78, 0.21, 0.19, 0.16), WHITE);
    c.image()
}

fn family() -> Image {
    let mut c = Canvas::new();
    // a shield
    c.fill(&rbox(0.5, 0.36, 0.3, 0.2, 0.05), WHITE);
    c.fill(&poly(vec![(0.2, 0.45), (0.5, 0.9), (0.8, 0.45)]), WHITE);
    c.image()
}

fn holdings() -> Image {
    let mut c = Canvas::new();
    // a house with a pennant
    c.fill(&rbox(0.46, 0.7, 0.27, 0.17, 0.03), WHITE);
    c.fill(&poly(vec![(0.13, 0.55), (0.46, 0.28), (0.79, 0.55)]), WHITE);
    c.fill(&rbox(0.8, 0.32, 0.018, 0.26, 0.01), WHITE);
    c.fill(&poly(vec![(0.82, 0.08), (0.82, 0.26), (0.98, 0.17)]), WHITE);
    c.image()
}

fn markets() -> Image {
    let mut c = Canvas::new();
    for (i, h) in [0.22, 0.36, 0.5].iter().enumerate() {
        let x = 0.25 + i as f32 * 0.25;
        c.fill(&rbox(x, 0.86 - h * 0.5 - 0.02, 0.08, h * 0.5, 0.03), WHITE);
    }
    c.fill(&rbox(0.5, 0.88, 0.4, 0.02, 0.01), [1.0, 1.0, 1.0, 0.7]);
    c.image()
}

fn news() -> Image {
    let mut c = Canvas::new();
    c.fill(&rbox(0.5, 0.52, 0.34, 0.36, 0.06), [1.0, 1.0, 1.0, 0.45]);
    c.fill(&rbox(0.5, 0.3, 0.24, 0.05, 0.02), WHITE);
    for i in 0..3 {
        c.fill(&rbox(0.5, 0.48 + i as f32 * 0.13, 0.24, 0.025, 0.02), WHITE);
    }
    c.image()
}

fn map() -> Image {
    let mut c = Canvas::new();
    // a folded map: three leaves, the middle one tipped the other way, and a place marked on it
    c.fill(&poly(vec![(0.10, 0.24), (0.36, 0.16), (0.36, 0.78), (0.10, 0.86)]), WHITE);
    c.fill(&poly(vec![(0.385, 0.16), (0.615, 0.24), (0.615, 0.86), (0.385, 0.78)]), [1.0, 1.0, 1.0, 0.6]);
    c.fill(&poly(vec![(0.64, 0.24), (0.90, 0.16), (0.90, 0.78), (0.64, 0.86)]), WHITE);
    c.fill(&circle(0.5, 0.5, 0.07), WHITE);
    c.image()
}

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut add = |img: Image| images.add(img);
    let icons = Icons {
        coin: add(coin()),
        works: add(works()),
        land: add(land()),
        people: add(people()),
        family: add(family()),
        holdings: add(holdings()),
        markets: add(markets()),
        news: add(news()),
        map: add(map()),
        pen: add(pen()),
        scales: add(scales()),
        eye: add(eye()),
        sheaf: add(sheaf()),
        lamp: add(lamp()),
        cross: add(market_cross()),
        road: add(road()),
        rail: add(rail()),
        out: add(out()),
        up: add(triangle(0)),
        down: add(triangle(1)),
        right: add(triangle(2)),
        crests: crests(CREST_SIZE as usize).into_iter().map(&mut add).collect(),
        crest_px: CREST_SIZE as usize,
    };
    commands.insert_resource(icons);
}

/// An icon node of the given size, tinted.
pub fn icon(handle: &Handle<Image>, size: f32, tint: Color) -> impl Bundle {
    (ImageNode { image: handle.clone(), color: tint, ..default() }, Node { width: Val::Px(size), height: Val::Px(size), flex_shrink: 0.0, ..default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon by name, as `setup` draws them.
    fn all() -> Vec<(&'static str, Image)> {
        vec![
            ("coin", coin()), ("works", works()), ("land", land()), ("people", people()), ("family", family()), ("holdings", holdings()), ("markets", markets()), ("news", news()), ("map", map()),
            ("pen", pen()), ("scales", scales()), ("eye", eye()), ("sheaf", sheaf()), ("lamp", lamp()), ("cross", market_cross()), ("road", road()), ("rail", rail()), ("out", out()),
            ("up", triangle(0)), ("down", triangle(1)), ("right", triangle(2)),
        ]
        .into_iter()
        .chain(CRESTS.into_iter().zip(crests(N)))
        .collect()
    }

    /// The alpha of each pixel of the drawing (not of its smaller copies), 0 to 1.
    fn alpha(img: &Image) -> Vec<f32> {
        img.data.as_ref().unwrap()[..N * N * 4].chunks(4).map(|p| p[3] as f32 / 255.0).collect()
    }

    #[test]
    fn every_icon_is_drawn_and_keeps_room_about_it() {
        for (name, img) in all() {
            let a = alpha(&img);
            let inked = a.iter().filter(|&&v| v > 0.5).count() as f32 / a.len() as f32;
            // something to see, and not a blot
            assert!((0.06..0.6).contains(&inked), "{name}: {:.0}% of it is inked", inked * 100.0);
            // nothing touches the edge of its square but by a pixel or two (of 64 across)
            let edge: f32 = (0..N).flat_map(|i| [a[i], a[(N - 1) * N + i], a[i * N], a[i * N + N - 1]]).sum();
            assert!(edge < 6.0 * N as f32 / 64.0, "{name} runs off its square ({edge:.1} pixels of ink on the edge)");
        }
    }

    /// Lexi asked why the crest looked so coarse in the game: an icon drawn at 64 pixels and shown at
    /// 24 was read a few pixels at a time with the rest skipped. Each now carries its copies at
    /// each half size, as much ink in each as in the drawing; and the white ones are white even
    /// where nothing is painted, so no grey creeps in round their edges as they are scaled.
    #[test]
    fn every_icon_carries_copies_of_itself_down_to_a_pixel_and_white_ones_stay_white() {
        for (name, img) in all() {
            let levels = img.texture_descriptor.mip_level_count as usize;
            assert_eq!(1 << (levels - 1), N, "{name}: its copies go down to a single pixel");
            let data = img.data.as_ref().unwrap();
            assert_eq!(data.len(), (0..levels).map(|l| (N >> l) * (N >> l) * 4).sum::<usize>(), "{name}");
            let mean = |bytes: &[u8]| bytes.chunks(4).map(|p| p[3] as f32 / 255.0).sum::<f32>() / (bytes.len() / 4) as f32;
            let drawn = mean(&data[..N * N * 4]);
            let mut at = 0;
            for l in 0..levels {
                let len = (N >> l) * (N >> l) * 4;
                let copy = &data[at..at + len];
                assert!((mean(copy) - drawn).abs() < 0.01, "{name}: its copy {} across has {:.3} of ink where the drawing has {drawn:.3}", N >> l, mean(copy));
                if name != "coin" {
                    assert!(copy.chunks(4).all(|p| p[..3] == [255, 255, 255]), "{name}: its copy {} across is not white throughout", N >> l);
                }
                at += len;
            }
        }
    }

    /// The crests are drawn at the size the screen shows them, pixel for pixel: at 28 across (the
    /// shield on a screen of scale 1) and at 42 (scale 1.5), each is that size with as much of it
    /// inked as in the drawing at full size, and within its square.
    #[test]
    fn a_crest_drawn_at_the_size_it_is_shown_is_the_same_crest() {
        for px in [CREST_SIZE as usize, 42] {
            for ((name, small), big) in CRESTS.iter().zip(crests(px)).zip(crests(N)) {
                assert_eq!((small.width() as usize, small.height() as usize), (px, px), "{name}");
                let a: Vec<f32> = small.data.as_ref().unwrap()[..px * px * 4].chunks(4).map(|p| p[3] as f32 / 255.0).collect();
                let (at_size, full) = (a.iter().sum::<f32>() / a.len() as f32, alpha(&big).iter().sum::<f32>() / (N * N) as f32);
                assert!((at_size - full).abs() < 0.02, "{name} at {px}: {at_size:.3} inked against {full:.3}");
                let edge: f32 = (0..px).flat_map(|i| [a[i], a[(px - 1) * px + i], a[i * px], a[i * px + px - 1]]).sum();
                assert!(edge < 2.0, "{name} at {px} runs off its square ({edge:.1})");
            }
        }
    }

    /// With ISOSTATE_ICON_SHEET naming a PNG, every icon is written to it 256
    /// pixels across, once in ink on the paper and once in white on the
    /// hand's ink, to be looked at.
    #[test]
    fn the_icons_can_be_laid_out_on_a_sheet() {
        let Some(path) = std::env::var_os("ISOSTATE_ICON_SHEET") else { return };
        let icons = all();
        let (scale, pad) = ((256 / N).max(1), 16);
        let tile = N * scale + 2 * pad;
        let (w, h) = (tile * icons.len().div_ceil(2), tile * 4);
        let paper = rgb(0xfbf6ec);
        let ink = rgb(0x332b24);
        let hand = rgb(0x213d73);
        let mut px = vec![0u8; w * h * 4];
        for (i, (_, img)) in icons.iter().enumerate() {
            let data = img.data.as_ref().unwrap();
            let (col, row) = (i / 2, (i % 2) * 2);
            for (r, (ground, tint)) in [(paper, ink), (hand, WHITE)].iter().enumerate() {
                let (x0, y0) = (col * tile, (row + r) * tile);
                for y in 0..tile {
                    for x in 0..tile {
                        let (sx, sy) = (x.wrapping_sub(pad) / scale, y.wrapping_sub(pad) / scale);
                        let s = if sx < N && sy < N { &data[(sy * N + sx) * 4..(sy * N + sx) * 4 + 4] } else { &[0, 0, 0, 0][..] };
                        let a = s[3] as f32 / 255.0;
                        let d = &mut px[((y0 + y) * w + x0 + x) * 4..((y0 + y) * w + x0 + x) * 4 + 4];
                        for k in 0..3 {
                            // the coin keeps its gold; the others take the tint
                            let c = if i == 0 { s[k] as f32 / 255.0 } else { tint[k] * s[k] as f32 / 255.0 };
                            d[k] = ((c * a + ground[k] * (1.0 - a)) * 255.0).round() as u8;
                        }
                        d[3] = 255;
                    }
                }
            }
        }
        let sheet = Image::new(Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
        sheet.try_into_dynamic().unwrap().save(&path).unwrap();
    }
}
