//! The flat map: the whole planet laid out by latitude and longitude, in the
//! layer the globe shows, with its rivers, the game's region in white and the
//! region picked in yellow, and the same click (docs/designs/front-door.md, 4).
//! Stella, 17 December 2026: "I don't think there's a flat mode for the
//! planet. I think somehow that got lost when I asked for it"; and on 20
//! December: "planet generator should always be the globe/flat view".
//!
//! Each pixel takes the colour of the globe's nearest point (`Globe::nearest`),
//! so the flat map is the globe's own colours and not a second drawing of
//! them. The land is lit by its slope with the light from the north-west,
//! the heights drawn `SHADE` times steeper than they are, as the globe draws
//! them taller (the core true, the view exaggerates). The slope is read on the
//! planet a grid square each way from each point of the globe, and not from
//! pixel to pixel, so that the map is lit the same where it is stretched: by
//! the poles a pixel is a few hundred metres across and a grid square spans
//! many of them. Off today it shows what the globe shows there, on the film's
//! own grid: the plates' film, or the land as the rivers wear it while the
//! planet is being made (`FilmPainter`).
//!
//! The map is painted on a thread of its own (`draw`), so that no frame waits
//! for it: what it is painted from is read once for each globe (`Painter`),
//! and a region picked is drawn again on the map as last painted.

use std::sync::{Arc, Mutex, Weak, mpsc};
use std::time::{Duration, Instant};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::RelativeCursorPosition;
use isostate_globe::Grid;
use isostate_globe::grid::{from_lat_lon, unit};
use rayon::prelude::*;

use crate::globe::{self, Globe};
use crate::layers::{self, Layer};
use crate::{FilmKey, View};

/// The map's size in pixels: two to one, a pixel about a kilometre at the
/// equator of the game's planet (350 km to its middle).
pub const W: usize = 2048;
pub const H: usize = 1024;
/// How many times steeper the slopes are drawn than they are, for the shading.
pub const SHADE: f32 = 6.0;

/// The flat map's picture on the screen.
#[derive(Component)]
pub(crate) struct FlatMap;

/// The frame the flat map hangs in, the whole window: hidden while the globe is shown.
#[derive(Component)]
pub(crate) struct FlatFrame;

/// The flat map's picture, blank until a planet is drawn on it.
pub(crate) fn blank(images: &mut Assets<Image>) -> Handle<Image> {
    let extent = Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 };
    images.add(Image::new(extent, TextureDimension::D2, vec![0; W * H * 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default()))
}

/// A pixel's middle, degrees north and east.
pub fn lat_lon_of(px: f64, py: f64) -> (f64, f64) {
    (90.0 - (py + 0.5) / H as f64 * 180.0, -180.0 + (px + 0.5) / W as f64 * 360.0)
}

/// Where a point of the sphere falls on the map, in pixels.
pub fn pixel_of(p: [f64; 3]) -> (f64, f64) {
    let lat = p[2].clamp(-1.0, 1.0).asin().to_degrees();
    let lon = p[1].atan2(p[0]).to_degrees();
    ((lon + 180.0) / 360.0 * W as f64, (90.0 - lat) / 180.0 * H as f64)
}

/// The place a click at `n` lands on, with `n` the pointer's place on the
/// map's picture from its middle (each axis -0.5 to 0.5, as Bevy gives it).
pub fn lat_lon_at(n: Vec2) -> (f64, f64) {
    (90.0 - (n.y as f64 + 0.5).clamp(0.0, 1.0) * 180.0, -180.0 + (n.x as f64 + 0.5).clamp(0.0, 1.0) * 360.0)
}

/// What the map is painted from, read once from a globe: the globe's point
/// under each pixel, and each point's light by the slope of its land.
pub struct Painter {
    at: Vec<u32>,
    light: Vec<f32>,
}

impl Painter {
    /// Some tens of milliseconds on all threads, once for a globe.
    pub fn of(g: &Globe) -> Painter {
        let at = (0..W * H)
            .into_par_iter()
            .map(|i| {
                let (la, lo) = lat_lon_of((i % W) as f64, (i / W) as f64);
                g.nearest(from_lat_lon(la.to_radians(), lo.to_radians())) as u32
            })
            .collect();
        let light = (0..g.water.len()).into_par_iter().map(|v| light_at(g, v)).collect();
        Painter { at, light }
    }

    /// The map of `g` in `layer`, RGBA: the globe's colours, the land lit by its slope.
    pub fn paint(&self, g: &Globe, layer: Layer) -> Vec<u8> {
        let cols = layers::colours(g, layer);
        let mut out = vec![0u8; W * H * 4];
        // (row by row: a pixel a piece is more work for the threads than the pixels are)
        out.par_chunks_mut(W * 4).zip(self.at.par_chunks(W)).for_each(|(row, at)| {
            for (px, &v) in row.chunks_exact_mut(4).zip(at) {
                let (c, l) = (cols[v as usize], self.light[v as usize]);
                for k in 0..3 {
                    px[k] = (c[k] as f32 * l).round().clamp(0.0, 255.0) as u8;
                }
                px[3] = 255;
            }
        });
        out
    }
}

/// The map of `g` in `layer` (`Painter::paint`, its painter read for it alone).
pub fn paint(g: &Globe, layer: Layer) -> Vec<u8> {
    Painter::of(g).paint(g, layer)
}

/// A point's light on the map: 1 on water and flat land, more on land that
/// faces the light from the north-west and less on land turned from it. The
/// slope is the height (`Globe::top_at`, read between the grid's points) a
/// grid square east and west of the point and a grid square north and south,
/// on the planet.
fn light_at(g: &Globe, v: usize) -> f32 {
    if g.water[v] != globe::LAND {
        return 1.0;
    }
    let s = globe::side(g.n);
    let (f, rem) = (v / (s * s), v % (s * s));
    let q = globe::vertex(g.n, f, rem % s, rem / s);
    let (east, north) = ways(q);
    // a grid square, as an angle and on the ground
    let step = std::f64::consts::FRAC_PI_2 / g.n as f64;
    let step_m = (step * g.radius_km * 1000.0) as f32;
    let h = |d: [f64; 3], k: f64| g.top_at(unit([q[0] + d[0] * step * k, q[1] + d[1] * step * k, q[2] + d[2] * step * k])).max(0.0);
    // rising to the east, and to the south: lit where the land falls away towards both
    let dx = (h(east, 1.0) - h(east, -1.0)) / (2.0 * step_m);
    let dy = (h(north, -1.0) - h(north, 1.0)) / (2.0 * step_m);
    lit(dx, dy)
}

/// What the film is painted from on the flat map, read once for the film's
/// grid: the cell under each pixel, and each cell's neighbours a cell away to
/// the east, west, south and north.
struct FilmPainter {
    n: usize,
    at: Vec<u32>,
    round: Vec<[u32; 4]>,
}

impl FilmPainter {
    fn of(grid: &Grid) -> FilmPainter {
        let at = (0..W * H)
            .into_par_iter()
            .map(|i| {
                let (la, lo) = lat_lon_of((i % W) as f64, (i / W) as f64);
                grid.cell_of(from_lat_lon(la.to_radians(), lo.to_radians())) as u32
            })
            .collect();
        let step = std::f64::consts::FRAC_PI_2 / grid.n as f64;
        let round = (0..grid.cells())
            .into_par_iter()
            .map(|c| {
                let q = grid.centre(c);
                let (east, north) = ways(q);
                let to = |d: [f64; 3], k: f64| grid.cell_of(unit([q[0] + d[0] * step * k, q[1] + d[1] * step * k, q[2] + d[2] * step * k])) as u32;
                [to(east, 1.0), to(east, -1.0), to(north, -1.0), to(north, 1.0)]
            })
            .collect();
        FilmPainter { n: grid.n, at, round }
    }

    /// The land `height`, m, and its plates painted in the film's colours, the land lit by its slope as today's is.
    fn paint(&self, height: &[i16], plate: &[u16], plates: bool, radius_km: f64) -> Vec<u8> {
        let step_m = (std::f64::consts::FRAC_PI_2 / self.n as f64 * radius_km * 1000.0) as f32;
        let cols: Vec<[u8; 3]> = (0..height.len())
            .into_par_iter()
            .map(|c| {
                let col = layers::film_colour(height[c] as f32, plate[c], plates);
                if height[c] <= 0 {
                    return col;
                }
                let [e, w, s, n] = self.round[c].map(|k| (height[k as usize] as f32).max(0.0));
                let l = lit((e - w) / (2.0 * step_m), (s - n) / (2.0 * step_m));
                col.map(|x| (x as f32 * l).round().clamp(0.0, 255.0) as u8)
            })
            .collect();
        let mut out = vec![255u8; W * H * 4];
        out.par_chunks_mut(W * 4).zip(self.at.par_chunks(W)).for_each(|(row, at)| {
            for (px, &c) in row.chunks_exact_mut(4).zip(at) {
                px[..3].copy_from_slice(&cols[c as usize]);
            }
        });
        out
    }
}

/// The ways east and north at a point of the sphere.
fn ways(q: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let (lat, lon) = (q[2].clamp(-1.0, 1.0).asin(), q[1].atan2(q[0]));
    ([-lon.sin(), lon.cos(), 0.0], [-lat.sin() * lon.cos(), -lat.sin() * lon.sin(), lat.cos()])
}

/// The light on land that rises by `dx` to the east and `dy` to the south.
fn lit(dx: f32, dy: f32) -> f32 {
    (1.0 + SHADE * (dx + dy) * -0.5).clamp(0.55, 1.35)
}

/// A line of `rgb` on the map from `a` to `b`, in pixels, `wide` across; one
/// that would cross the map's edge at the date line is not drawn.
fn line(img: &mut [u8], a: (f64, f64), b: (f64, f64), rgb: [u8; 3], wide: i64) {
    if (a.0 - b.0).abs() > W as f64 / 2.0 {
        return;
    }
    let steps = (a.0 - b.0).abs().max((a.1 - b.1).abs()).ceil().max(1.0) as usize;
    for s in 0..=steps {
        let t = s as f64 / steps as f64;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        for dy in 0..wide {
            for dx in 0..wide {
                let (px, py) = ((x as i64 + dx - wide / 2).rem_euclid(W as i64) as usize, (y as i64 + dy - wide / 2).clamp(0, H as i64 - 1) as usize);
                let i = (py * W + px) * 4;
                img[i..i + 3].copy_from_slice(&rgb);
            }
        }
    }
}

/// A region's edge on the map.
fn outline(img: &mut [u8], a: &crate::Frame, rgb: [u8; 3]) {
    let pts: Vec<(f64, f64)> = crate::outline(a).into_iter().map(pixel_of).collect();
    for k in 0..pts.len() {
        line(img, pts[k], pts[(k + 1) % pts.len()], rgb, 3);
    }
}

/// A stretch of river on the map, the great rivers' twice as wide.
fn river(img: &mut [u8], a: [f32; 3], b: [f32; 3], q: f32) {
    let p = |a: [f32; 3]| pixel_of([a[0] as f64, a[1] as f64, a[2] as f64]);
    let great = (q / crate::RIVER_SHOWN_Q).ln() > 2.5;
    line(img, p(a), p(b), crate::river_rgb(q), 1 + great as i64);
}

/// The map of `g` in `layer` with its rivers (where they are shown) and the
/// game's own region, before the region picked is drawn on it.
fn base_map(g: &Globe, painter: &Painter, layer: Layer, rivers: bool) -> Vec<u8> {
    let mut img = painter.paint(g, layer);
    if rivers {
        for r in g.rivers.iter().filter(|r| r.q >= crate::RIVER_SHOWN_Q) {
            river(&mut img, r.a, r.b, r.q);
        }
    }
    if let Some((la, lo)) = g.home {
        outline(&mut img, &crate::region_frame(g, la, lo), [245, 245, 245]);
    }
    img
}

/// What the map shows: the picture it is painted into, the layer, the rivers
/// shown, and the region picked (to a thousandth of a degree).
#[derive(Clone, PartialEq)]
pub(crate) struct Drawn {
    image: AssetId<Image>,
    layer: Layer,
    rivers: bool,
    picked: Option<(i64, i64)>,
}

/// The map's painting: what was last laid on the screen, and of which globe;
/// the painting under way and what it paints; the painter read for the last
/// globe; and the map as last painted before the region picked was drawn on it.
#[derive(Default)]
pub(crate) struct Painting {
    shown: Option<(Weak<Globe>, Drawn)>,
    job: Option<(Weak<Globe>, Drawn, Mutex<mpsc::Receiver<Painted>>)>,
    painter: Option<(Weak<Globe>, Arc<Painter>)>,
    base: Option<(Weak<Globe>, Drawn, Arc<Vec<u8>>)>,
    /// The film's painting, off today: what is on the screen, and the one under way.
    film_shown: Option<FilmDrawn>,
    film_job: Option<(FilmDrawn, Mutex<mpsc::Receiver<FilmPainted>>)>,
    /// When the next may be begun (`crate::rest_after`).
    film_rest: Option<Instant>,
    film_painter: Option<Arc<FilmPainter>>,
}

/// What the map shows off today: the picture it is painted into, the film's or the wear's frame,
/// and whether the worn land's rivers are drawn.
#[derive(Clone, Copy, PartialEq)]
struct FilmDrawn {
    image: AssetId<Image>,
    key: FilmKey,
    rivers: bool,
}

/// A painting of the film done on its thread: what painted it, the map, and how long it took.
type FilmPainted = (Arc<FilmPainter>, Vec<u8>, Duration);

/// A painting done on its thread.
struct Painted {
    painter: Arc<Painter>,
    base: Arc<Vec<u8>>,
    img: Vec<u8>,
    ms: f64,
}

/// Whether `w` is the globe `g`, and not one gone or another.
fn is(w: &Weak<Globe>, g: &Arc<Globe>) -> bool {
    w.upgrade().is_some_and(|x| Arc::ptr_eq(&x, g))
}

/// The film, or the land being worn, on the flat map: painted on a thread of its own, one at a
/// time, the newest place on the timeline when the one before is done. True once the map shows
/// all it should.
fn draw_film(view: &View, ways: Option<&Arc<crate::film::Ways>>, map: &ImageNode, images: &mut Assets<Image>, p: &mut Painting) -> bool {
    let (Some(film), Some(key), Some(ways)) = (view.film.clone(), crate::film_key(view), ways) else { return false };
    let id = map.image.id();
    // (the heights' factor is the globe's: the flat map is the same at any)
    let now = FilmDrawn { image: id, key: FilmKey { factor: 0, ..key }, rivers: view.rivers };
    let done = p.film_job.as_ref().and_then(|(_, rx)| rx.lock().ok().and_then(|r| r.try_recv().ok()));
    if let Some((painter, img, took)) = done
        && let Some((what, _)) = p.film_job.take()
    {
        p.film_rest = crate::rest_after(view, took);
        p.film_painter = Some(painter);
        if what.image == id
            && let Some(mut image) = images.get_mut(&map.image)
        {
            image.data = Some(img);
            p.film_shown = Some(what);
            // (today's map is no longer in the picture)
            p.shown = None;
        }
    }
    let ready = p.film_shown == Some(now);
    if !ready && p.film_job.is_none() && p.film_rest.is_none_or(|t| Instant::now() >= t) {
        let painter = p.film_painter.clone().filter(|x| x.n == film.n);
        let (tx, rx) = mpsc::channel();
        let (ways, wear) = (ways.clone(), view.wear_shown().cloned());
        let radius_km = view.globe.as_ref().map_or(350.0, |g| g.radius_km);
        let _ = std::thread::Builder::new().name("the flat film".into()).spawn(move || {
            let painter = painter.unwrap_or_else(|| Arc::new(FilmPainter::of(&ways.grid)));
            let began = Instant::now();
            let (height, plate) = crate::film_land(&film, &ways, wear.as_ref(), key);
            let mut img = painter.paint(&height, &plate, key.plates, radius_km);
            if let Some(w) = wear.filter(|_| now.rivers) {
                for r in w.rivers.iter() {
                    river(&mut img, r.a, r.b, r.q);
                }
            }
            let _ = tx.send((painter, img, began.elapsed()));
        });
        p.film_job = Some((now, Mutex::new(rx)));
    }
    ready
}

/// The flat map shown while it is chosen, today's land on it or, off today,
/// what the globe shows there (`draw_film`), and painted again on a thread of its own when what it shows has changed: the map shown
/// stays until the new one is ready, so that no frame waits for it, and the
/// globe stays in its place until the first map of it is ready
/// (`View::flat_drawn` says when the map shows all it should). With
/// `ISOSTATE_TIMING` set, each painting's time is said.
#[allow(clippy::type_complexity)]
pub(crate) fn draw(view: Option<ResMut<View>>, handles: Res<crate::Handles>, mut images: ResMut<Assets<Image>>, maps: Query<&ImageNode, With<FlatMap>>, mut frames: Query<&mut Node, With<FlatFrame>>, mut p: Local<Painting>) {
    let Some(mut view) = view else {
        // the view left: what the map was painted from goes with it (some 30 MB)
        if p.shown.is_some() || p.job.is_some() || p.painter.is_some() || p.base.is_some() || p.film_job.is_some() || p.film_painter.is_some() {
            *p = Painting::default();
        }
        return;
    };
    let wanted = view.flat && view.at_today();
    let (globe, map) = (view.globe.clone().filter(|_| wanted), maps.iter().next());
    let mut ready = false;
    let mut film_flat = false;
    if let Some(map) = map.filter(|_| view.flat && !view.at_today()) {
        ready = draw_film(&view, handles.film_ways.as_ref(), map, &mut images, &mut p);
        // (over the globe once there is any map of this planet in the picture)
        let id = map.image.id();
        film_flat = p.film_shown.is_some_and(|d| d.image == id);
        let d = if film_flat || p.shown.as_ref().is_some_and(|(_, d)| d.image == id) { Display::Flex } else { Display::None };
        for mut n in &mut frames {
            if n.display != d {
                n.display = d;
            }
        }
    } else if let (Some(g), Some(map)) = (&globe, map) {
        let picked = view.region.as_ref().and_then(|r| r.area.clone());
        let now = Drawn { image: map.image.id(), layer: view.layer, rivers: view.rivers, picked: picked.as_ref().map(|a| ((a.lat.to_degrees() * 1000.0) as i64, (a.lon.to_degrees() * 1000.0) as i64)) };
        // a painting done is laid on the screen
        let done = p.job.as_ref().and_then(|(_, _, rx)| rx.lock().ok().and_then(|r| r.try_recv().ok()));
        if let Some(done) = done
            && let Some((of, what, _)) = p.job.take()
        {
            if what.image == map.image.id()
                && let Some(mut image) = images.get_mut(&map.image)
            {
                image.data = Some(done.img);
            }
            if std::env::var_os("ISOSTATE_TIMING").is_some() {
                eprintln!("the flat map painted in {:.0} ms on its own thread", done.ms);
            }
            p.painter = Some((of.clone(), done.painter));
            p.base = Some((of.clone(), Drawn { picked: None, ..what.clone() }, done.base));
            p.shown = Some((of, what));
            p.film_shown = None;
        }
        let shown = p.shown.as_ref().filter(|(w, d)| is(w, g) && d.image == map.image.id()).map(|(_, d)| d.clone());
        ready = shown.as_ref() == Some(&now);
        if !ready && p.job.is_none() {
            let painter = p.painter.as_ref().filter(|(w, _)| is(w, g)).map(|(_, pa)| pa.clone());
            let base = p.base.as_ref().filter(|(w, d, _)| is(w, g) && *d == Drawn { picked: None, ..now.clone() }).map(|(_, _, b)| b.clone());
            let (tx, rx) = mpsc::channel();
            let (globe, layer, rivers) = (g.clone(), view.layer, view.rivers);
            let _ = std::thread::Builder::new().name("the flat map".into()).spawn(move || {
                let t = Instant::now();
                let painter = painter.unwrap_or_else(|| Arc::new(Painter::of(&globe)));
                let base = base.unwrap_or_else(|| Arc::new(base_map(&globe, &painter, layer, rivers)));
                let mut img = (*base).clone();
                if let Some(a) = &picked {
                    outline(&mut img, a, [255, 200, 40]);
                }
                let _ = tx.send(Painted { painter, base, img, ms: t.elapsed().as_secs_f64() * 1000.0 });
            });
            p.job = Some((Arc::downgrade(g), now, Mutex::new(rx)));
        }
        // the map hangs in its frame once a map of this globe is in it; the globe shows till then
        // (or the film's last picture, where the flat map showed the film)
        let d = if shown.is_some() || p.film_shown.is_some_and(|d| d.image == map.image.id()) { Display::Flex } else { Display::None };
        for mut n in &mut frames {
            if n.display != d {
                n.display = d;
            }
        }
    } else {
        for mut n in &mut frames {
            if n.display != Display::None {
                n.display = Display::None;
            }
        }
    }
    if view.film_flat != film_flat {
        view.film_flat = film_flat;
    }
    // the map asked for and not over the globe yet, though there is something to paint it from
    let hidden = frames.iter().any(|n| n.display == Display::None);
    let coming = view.flat && hidden && (view.film.is_some() || view.globe.is_some());
    if view.flat_coming != coming {
        view.flat_coming = coming;
    }
    if view.flat_drawn != ready {
        view.flat_drawn = ready;
    }
}

/// A click on the flat map picks the region there, as a click on today's globe does.
pub(crate) fn click(view: Option<ResMut<View>>, q: Query<(&Interaction, &RelativeCursorPosition), (Changed<Interaction>, With<FlatMap>)>) {
    let Some(mut view) = view else { return };
    if !view.flat || !view.at_today() {
        return;
    }
    for (i, rel) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        if let Some(n) = rel.normalized {
            let (la, lo) = lat_lon_at(n);
            crate::pick(&mut view, la, lo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_goes_to_its_pixel_and_back() {
        for (la, lo) in [(0.0, 0.0), (45.0, 90.0), (-30.0, -150.0), (60.0, 179.0)] {
            let (px, py) = pixel_of(from_lat_lon(f64::to_radians(la), f64::to_radians(lo)));
            let (la2, lo2) = lat_lon_of(px - 0.5, py - 0.5);
            assert!((la - la2).abs() < 0.2 && (lo - lo2).abs() < 0.2, "{la},{lo} came back as {la2},{lo2}");
            // the click's own reckoning, from the picture's middle
            let n = Vec2::new((px / W as f64 - 0.5) as f32, (py / H as f64 - 0.5) as f32);
            let (la3, lo3) = lat_lon_at(n);
            assert!((la - la3).abs() < 0.2 && (lo - lo3).abs() < 0.2, "{la},{lo} clicked at {la3},{lo3}");
        }
    }
}
