//! The start page's small map of a new island (start_page.rs, "Island
//! settings"): land and sea, heights, rivers and lakes, the towns of the
//! start and marks for coal, ore, stone and clay, with the land's area and
//! the people a square kilometre at the start under it.
//!
//! It is made off the main thread, by two threads of its own that each take
//! only the newest island asked for: a quick one and, once the settings have
//! rested for a moment, a slow one. The page never waits for either: it shows
//! the last map it has, dimmed while a newer one is being made.
//!
//! Everything here but the threads is plain arithmetic on the core's `World`,
//! so the tests can draw a map without a window.
//!
//! The land is a piece of a globe (docs/rules/land.md), the game's one land since 0.3.0. It is drawn north up at one scale,
//! 84 cells across and 120 down, at the map's left, with the whole planet small
//! at its right and the area outlined on it. The quick thread draws the whole
//! area once the planet is kept on disk; until then it draws nothing, and the
//! slow thread makes the planet (about a minute), the page saying how far it
//! has gone (`making`). (Until 0.3.0 the quick thread drew a sketch of the
//! island maker's island and the slow one the island whole.)

use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use isostate_core::island::Island;
use isostate_core::params::{Params, Rules};
use isostate_core::world::World;

/// The map's size in pixels: three to a 2 km cell of the 120 by 84 island.
pub const MAP_W: usize = 360;
pub const MAP_H: usize = 252;
/// Where a piece of a globe leaves the map bare, the page's own grey-green.
const BARE: Rgb = [0.86, 0.88, 0.84];
/// The planet's ice on a piece of a globe, as the planet's own map draws it.
const ICE: Rgb = [0.925, 0.941, 0.957];
/// The planet's small map's width at the map's right, pixels.
const PLANET_W: usize = 172;
/// A cell's area, km² (a cell is 2 km square).
pub const CELL_KM2: f64 = 4.0;

/// The island a map is asked for: everything on the page that changes its land
/// or its towns.
#[derive(Clone, Debug, PartialEq)]
pub struct MapAsk {
    pub seed: u64,
    /// the start, by its word (`isostate_core::landfall::STARTS`)
    pub start: &'static str,
    /// the settings as the command line will say them (`Choices::island_said`)
    pub island: Island,
    /// whether the planet may be made for this map, if it is not kept (Make
    /// planet or Begin pressed): a planet is made only when somebody asks
    pub make: bool,
    /// how the whole planet is drawn at the map's right
    pub view: PlanetView,
}

/// The whole planet's map, at the small map's right: by height, as the planet
/// is kept; by climate, each place the colour of its biome; or by coal, the
/// coalfields within a mine's reach dark on pale land.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlanetView {
    #[default]
    Height,
    Climate,
    Coal,
}

/// The views, with their names on the page.
pub const PLANET_VIEWS: [(PlanetView, &str); 3] = [(PlanetView::Height, "Height"), (PlanetView::Climate, "Climate"), (PlanetView::Coal, "Coal")];

/// A map made.
#[derive(Clone, Debug)]
pub struct MapPicture {
    /// which ask it answers, counted up by the page
    pub turn: u64,
    /// the whole island, and not the sketch
    pub whole: bool,
    /// MAP_W by MAP_H, RGBA, 8 bits each, sRGB
    pub rgba: Vec<u8>,
    pub land_km2: f64,
    /// the people of the start
    pub people: f64,
    pub towns: usize,
    /// seconds it took to make, land and drawing
    pub took: f32,
    /// what could not be made, said plainly; the picture is then empty sea
    pub fault: Option<String>,
    /// on a piece of a globe, where the area lies on its planet, in words
    pub place: Option<String>,
    /// whether the region was made: false while its planet waits for Make
    /// planet, when the map shows the planet alone (if any region of it is
    /// kept) with the region asked for outlined
    pub made: bool,
    /// the grounds the region holds, as its mines will find them
    /// (`globeland::grounds_held`), and the key ones it lacks by their words
    /// (`globeland::KEY_GROUNDS`); both empty until the region is made
    pub held: Vec<String>,
    pub lacks: Vec<&'static str>,
}

impl MapPicture {
    /// People a square kilometre of land at the start.
    pub fn density(&self) -> f64 {
        if self.land_km2 > 0.0 { self.people / self.land_km2 } else { 0.0 }
    }
}

/// The rules a new game with these choices begins on, as `Game::begin_with` lays them.
pub fn params_for(ask: &MapAsk) -> Result<Params, String> {
    let mut p = isostate_core::save::params(Rules::Game, ask.seed);
    isostate_core::landfall::set_start(&mut p, ask.start)?;
    ask.island.set(&mut p)?;
    Ok(p)
}

/// The land with the towns of the start: landfall's one harbour, the first
/// towns on the old country's half (half settled, `landfall::halve`), or the
/// first towns; and the share of the settled start's people the start begins
/// with (`sim::init_state`).
fn sited(p: &Params, mut world: World) -> (World, Vec<usize>, f64) {
    let mut share = 1.0;
    if p.start.landfall {
        world.town_sites = isostate_core::landfall::site(&world).into_iter().collect();
    } else if p.start.half {
        share = isostate_core::landfall::halve(&mut world).1;
    }
    let sites = world.town_sites.clone();
    (world, sites, share)
}

/// Make the map for `ask`, on whatever thread calls it. A piece of a globe is
/// always whole: its planet is read, or made and kept. (`whole` says which of
/// the two threads asked, for a map that cannot be made.)
pub fn make(ask: &MapAsk, turn: u64, whole: bool) -> MapPicture {
    let t0 = Instant::now();
    let empty = |fault: String| MapPicture { turn, whole, rgba: vec![0; MAP_W * MAP_H * 4], land_km2: 0.0, people: 0.0, towns: 0, took: 0.0, fault: Some(fault), place: None, made: false, held: Vec::new(), lacks: Vec::new() };
    let p = match params_for(ask) {
        Ok(p) => p,
        Err(e) => return empty(e),
    };
    // (one land: the rules a game begins on are a piece of a globe's, and no setting lays another)
    if let Err(e) = isostate_core::island::one_land(&p) {
        return empty(e);
    }
    let g = &p.land.globe;
    // (a planet is made only when somebody asks: until then the planet alone, if any of it is kept)
    if !ask.make && waits(ask) {
        let mut rgb = vec![BARE; MAP_W * MAP_H];
        if let Some(map) = isostate_core::globeland::planet_map(p.seed, g) {
            let radius = g.settings().map_or(350.0, |s| s.radius_km);
            let outline = g.at().map(|(la, lo)| isostate_core::globeland::outline_at(la, lo, radius));
            draw_planet(&mut rgb, &map, outline.as_deref(), ask.view, isostate_core::globeland::planet_views(p.seed, g).as_ref());
        }
        return MapPicture { turn, whole, rgba: to_rgba(&rgb), land_km2: 0.0, people: isostate_core::landfall::people(&p), towns: 0, took: t0.elapsed().as_secs_f32(), fault: None, place: None, made: false, held: Vec::new(), lacks: Vec::new() };
    }
    let area = match isostate_core::globeland::area(p.seed, g) {
        Ok(a) => a,
        Err(e) => return empty(e),
    };
    let (world, sites, share) = sited(&p, isostate_core::globeland::build(&area, p.seed, p.W, p.H, p.n_towns, &p.land));
    let views = if ask.view == PlanetView::Height { None } else { isostate_core::globeland::planet_views(p.seed, g) };
    let rgba = draw_globe(&world, &sites, &area, ask.view, views.as_ref());
    let land = world.land.iter().filter(|&&l| l).count() as f64 * CELL_KM2;
    let (held, lacks) = (isostate_core::globeland::grounds_held(&world), isostate_core::globeland::key_grounds_lacking(&world));
    MapPicture { turn, whole: true, rgba, land_km2: land, people: isostate_core::landfall::people(&p) * share, towns: sites.len(), took: t0.elapsed().as_secs_f32(), fault: None, place: Some(place_words(&area)), made: true, held, lacks }
}

/// Whether the map of `ask` waits for its planet to be made: a piece of a
/// globe whose region is not kept on disk yet, and whose planet is not in
/// hand (a region moved on a planet in hand is laid flat at once).
pub fn waits(ask: &MapAsk) -> bool {
    params_for(ask).is_ok_and(|p| !isostate_core::globeland::cached(p.seed, &p.land.globe) && !isostate_core::globeland::planet_in_hand(p.seed, &p.land.globe))
}

/// A different region of the same planet needs no second build.
pub fn planet_of(ask: &MapAsk) -> (u64, String) {
    let words = Island { knobs: ask.island.knobs.clone(), ..Island::default() }.words();
    (ask.seed, words)
}

/// The latitude and longitude, degrees, under a pixel of the map, if the
/// pixel is on the whole planet at its right (to a tenth of a degree).
pub fn place_at(px: f32, py: f32) -> Option<(f64, f64)> {
    let (pw, ph) = (PLANET_W as f32, (PLANET_W * isostate_core::globeland::MAP_H / isostate_core::globeland::MAP_W) as f32);
    let (x, y) = (px - (MAP_W - PLANET_W) as f32, py);
    if !(0.0..pw).contains(&x) || !(0.0..ph).contains(&y) {
        return None;
    }
    let tenth = |v: f64| (v * 10.0).round() / 10.0;
    Some((tenth(90.0 - (y as f64 / ph as f64) * 180.0), tenth(-180.0 + (x as f64 / pw as f64) * 360.0)))
}

/// How far the planet being made has gone, in words ("the plates, era 3 of 5").
pub fn making() -> String {
    isostate_core::globeland::progress::now()
}

/// Where a piece of a globe lies: "41° N, 12° E, on a planet 350 km across".
pub fn place_words(a: &isostate_core::globeland::Area) -> String {
    format!("{}, on a planet of {} km radius", lat_lon_words(a.lat_deg, a.lon_deg), a.radius_km.round())
}

/// A latitude and longitude in degrees as the page writes them: "21° N, 142° E".
pub fn lat_lon_words(lat: f64, lon: f64) -> String {
    let (ns, ew) = (if lat < 0.0 { "S" } else { "N" }, if lon < 0.0 { "W" } else { "E" });
    format!("{:.0}\u{00b0} {ns}, {:.0}\u{00b0} {ew}", lat.abs(), lon.abs())
}

// ------------------------------------------------------------------ the drawing

type Rgb = [f32; 3];

const SEA_DEEP: Rgb = [0.33, 0.50, 0.62];
const SEA_SHALLOW: Rgb = [0.56, 0.73, 0.79];
const LAKE: Rgb = [0.44, 0.65, 0.80];
const RIVER: Rgb = [0.27, 0.47, 0.70];
const WOODS: Rgb = [0.33, 0.50, 0.29];
/// The marks of the four riches, as the legend under the map shows them.
pub const COAL: Rgb = [0.10, 0.10, 0.11];
pub const ORE: Rgb = [0.74, 0.26, 0.15];
pub const STONE: Rgb = [0.40, 0.38, 0.62];
pub const CLAY: Rgb = [0.90, 0.60, 0.25];
const TOWN: Rgb = [0.22, 0.13, 0.08];

/// Where a mark counts a cell as rich in it: coal wherever a coalfield is,
/// ore where the ore bodies are (not the ironstone of the coal measures, which
/// coal's mark already shows), stone and clay where they are thick.
pub const STONE_MARK: f64 = 0.9;
pub const CLAY_MARK: f64 = 0.54;
pub const ORE_MARK: f64 = 0.15;

/// The land's colour by height, metres: lowland green, upland tan, high
/// ground brown and grey, snow on the tops.
fn by_height(z: f32) -> Rgb {
    const STOPS: [(f32, Rgb); 6] = [(0.0, [0.60, 0.71, 0.44]), (150.0, [0.69, 0.75, 0.49]), (400.0, [0.78, 0.73, 0.53]), (700.0, [0.67, 0.58, 0.46]), (1000.0, [0.68, 0.64, 0.61]), (1300.0, [0.96, 0.96, 0.96])];
    if z <= STOPS[0].0 {
        return STOPS[0].1;
    }
    for w in STOPS.windows(2) {
        if z <= w[1].0 {
            let t = (z - w[0].0) / (w[1].0 - w[0].0);
            return mix(w[0].1, w[1].1, t);
        }
    }
    STOPS[5].1
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// The map of a piece of a globe: the area at the left at one scale, north
/// up, and the whole planet small at the right with the area outlined.
pub fn draw_globe(world: &World, sites: &[usize], a: &isostate_core::globeland::Area, view: PlanetView, views: Option<&isostate_core::globeland::Views>) -> Vec<u8> {
    let mut rgb = draw_land(world, sites, Some(a));
    draw_planet(&mut rgb, &a.map_rgb, Some(&a.outline), view, views);
    to_rgba(&rgb)
}

/// The whole planet small at the map's right, from its map by height
/// (`Area::map_rgb`) or, by climate and by coal, from its views (by height
/// where they are not kept); with a region's outline (in fractions of the
/// map) where there is one.
fn draw_planet(rgb: &mut Vec<Rgb>, map_rgb: &[u8], outline: Option<&[(f32, f32)]>, view: PlanetView, views: Option<&isostate_core::globeland::Views>) {
    let (map_w, map_h) = (isostate_core::globeland::MAP_W, isostate_core::globeland::MAP_H);
    let (pw, ph) = (PLANET_W, PLANET_W * map_h / map_w);
    let (x0, y0) = (MAP_W - pw, 0);
    let by_height = |k: usize| [map_rgb[k * 3] as f32 / 255.0, map_rgb[k * 3 + 1] as f32 / 255.0, map_rgb[k * 3 + 2] as f32 / 255.0];
    // (the planet's pixels, the nearest of its map's; the sea and the ice as the map by height has them)
    for y in 0..ph.min(MAP_H) {
        for x in 0..pw {
            let (mx, my) = ((x * map_w / pw).min(map_w - 1), (y * map_h / ph).min(map_h - 1));
            let k = my * map_w + mx;
            let ice = map_rgb[k * 3..k * 3 + 3] == [236, 240, 244];
            let col = match (view, views) {
                (PlanetView::Climate, Some(v)) if v.land[k] == 1 && !ice => {
                    let c = isostate_core::globeland::biome_colour(v.koppen[k]);
                    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
                }
                (PlanetView::Coal, Some(v)) if v.land[k] == 1 => {
                    if v.coal[k] > 0 { mix([0.62, 0.58, 0.52], COAL, (v.coal[k] as f32 / 120.0).clamp(0.35, 1.0)) } else { [0.86, 0.84, 0.78] }
                }
                _ => by_height(k),
            };
            rgb[(y0 + y) * MAP_W + x0 + x] = col;
        }
    }
    let Some(outline) = outline else { return };
    let mut canvas = Canvas { rgb: std::mem::take(rgb), sx: pw as f32, sy: ph as f32, ox: x0 as f32, oy: y0 as f32, w: MAP_W, h: ph.min(MAP_H) };
    // the area's outline, in fractions of the map, a dark line under a light one; a
    // step across the map's seam (longitude 180) is not drawn
    for (w, col) in [(2.6, [0.12, 0.10, 0.08]), (1.2, [1.0, 0.86, 0.30])] {
        for s in outline.windows(2) {
            if (s[0].0 - s[1].0).abs() < 0.5 {
                canvas.line_any(s[0], s[1], w, col, 1.0);
            }
        }
    }
    *rgb = canvas.rgb;
}

fn to_rgba(rgb: &[Rgb]) -> Vec<u8> {
    rgb.iter().flat_map(|c| [to_u8(c[0]), to_u8(c[1]), to_u8(c[2]), 255]).collect()
}

/// The land drawn at one scale for both ways, from the map's top left: the
/// island fills the map, a piece of a globe stands at its left, and what it
/// leaves is bare. The island's land is coloured by its height; a piece of a
/// globe's (`globe`) by its climate, each cell the colour of its biome as the
/// globe draws it, and white where the planet has ice.
fn draw_land(world: &World, sites: &[usize], globe: Option<&isostate_core::globeland::Area>) -> Vec<Rgb> {
    let (cols, rows) = (world.W, world.H);
    let s = (MAP_W as f32 / cols as f32).min(MAP_H as f32 / rows as f32);
    let (sx, sy) = (s, s);
    // the pixels the land covers
    let (fw, fh) = (((cols as f32 * s).round() as usize).min(MAP_W), ((rows as f32 * s).round() as usize).min(MAP_H));
    let cell_of = |px: usize, py: usize| ((((py as f32 + 0.5) / sy) as usize).min(rows - 1)) * cols + (((px as f32 + 0.5) / sx) as usize).min(cols - 1);
    let lf = world.landform.as_deref();
    // the height of every pixel, metres (below 0 at sea), whether it is under a lake, and under ice
    let mut z = vec![0f32; MAP_W * MAP_H];
    let mut lake = vec![false; MAP_W * MAP_H];
    let mut ice = vec![false; MAP_W * MAP_H];
    for py in 0..fh {
        for px in 0..fw {
            let i = py * MAP_W + px;
            let (xc, yc) = ((px as f32 + 0.5) / sx, (py as f32 + 0.5) / sy);
            match lf {
                Some(lf) => {
                    let k = lf.fine as f32;
                    let (fx, fy) = ((xc * k - 0.5).clamp(0.0, (lf.fw - 1) as f32), (yc * k - 0.5).clamp(0.0, (lf.fh - 1) as f32));
                    let (x0, y0) = (fx as usize, fy as usize);
                    let (x1, y1) = ((x0 + 1).min(lf.fw - 1), (y0 + 1).min(lf.fh - 1));
                    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
                    let at = |x: usize, y: usize| lf.height[y * lf.fw + x];
                    z[i] = (at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx) * (1.0 - ty) + (at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx) * ty;
                    let near = (fy.round() as usize).min(lf.fh - 1) * lf.fw + (fx.round() as usize).min(lf.fw - 1);
                    lake[i] = lf.lake_id[near] > 0;
                    ice[i] = globe.is_some_and(|a| a.ice_m.get(near).is_some_and(|&m| m > 1.0));
                }
                None => {
                    let c = cell_of(px, py);
                    z[i] = if world.land[c] { 5.0 + world.h[c] as f32 * 1200.0 } else { -60.0 };
                }
            }
        }
    }
    let wet = |i: usize| z[i] <= 0.0 && !lake[i];
    let mut rgb = vec![BARE; MAP_W * MAP_H];
    // the metres a pixel spans, and the relief shown three times over, so that a small map reads
    let span = 2000.0 / sx;
    // a piece of a globe's colour at a pixel: its cells' biomes, blended between the
    // middles of the four land cells nearest
    let by_climate = |a: &isostate_core::globeland::Area, px: usize, py: usize| -> Rgb {
        let (xc, yc) = ((px as f32 + 0.5) / sx - 0.5, (py as f32 + 0.5) / sy - 0.5);
        let (x0, y0) = (xc.floor().clamp(0.0, (cols - 1) as f32) as usize, yc.floor().clamp(0.0, (rows - 1) as f32) as usize);
        let (tx, ty) = ((xc - x0 as f32).clamp(0.0, 1.0), (yc - y0 as f32).clamp(0.0, 1.0));
        let (mut sum, mut wsum) = ([0f32; 3], 0f32);
        for (dx, dy, w) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
            let c = (y0 + dy).min(rows - 1) * cols + (x0 + dx).min(cols - 1);
            if world.land[c] && w > 0.0 {
                let k = isostate_core::globeland::biome_colour(a.months.koppen[c]);
                for j in 0..3 {
                    sum[j] += w * k[j] as f32 / 255.0;
                }
                wsum += w;
            }
        }
        if wsum > 0.0 {
            [sum[0] / wsum, sum[1] / wsum, sum[2] / wsum]
        } else {
            let k = isostate_core::globeland::biome_colour(a.months.koppen[cell_of(px, py)]);
            [k[0] as f32 / 255.0, k[1] as f32 / 255.0, k[2] as f32 / 255.0]
        }
    };
    for py in 0..fh {
        for px in 0..fw {
            let i = py * MAP_W + px;
            if lake[i] {
                rgb[i] = LAKE;
                continue;
            }
            if wet(i) {
                rgb[i] = mix(SEA_SHALLOW, SEA_DEEP, (-z[i] / 160.0).clamp(0.0, 1.0));
                continue;
            }
            let c = cell_of(px, py);
            let mut col = match globe {
                Some(_) if ice[i] => ICE,
                // (the woods by the land's own reading, not faded with height)
                Some(a) => mix(by_climate(a, px, py), WOODS, 0.2 * world.forest_pot.get(c).copied().unwrap_or(0.0) as f32),
                None => mix(by_height(z[i]), WOODS, 0.28 * world.forest_pot.get(c).copied().unwrap_or(0.0) as f32 * (1.0 - (z[i] / 900.0).clamp(0.0, 1.0))),
            };
            // light from the north-west
            let zl = z[py * MAP_W + px.saturating_sub(1)].max(0.0);
            let zr = z[py * MAP_W + (px + 1).min(fw - 1)].max(0.0);
            let zu = z[py.saturating_sub(1) * MAP_W + px].max(0.0);
            let zd = z[(py + 1).min(fh - 1) * MAP_W + px].max(0.0);
            let (nx, ny) = (-3.0 * (zr - zl) / (2.0 * span), -3.0 * (zd - zu) / (2.0 * span));
            let lambert = (-0.55 * nx - 0.55 * ny + 0.63) / (nx * nx + ny * ny + 1.0).sqrt();
            let shade = (1.0 + 1.3 * (lambert - 0.63)).clamp(0.62, 1.22);
            col = [col[0] * shade, col[1] * shade, col[2] * shade];
            // the coast, a darker line
            let near_sea = [(px.wrapping_sub(1), py), (px + 1, py), (px, py.wrapping_sub(1)), (px, py + 1)].iter().any(|&(x, y)| x < fw && y < fh && wet(y * MAP_W + x));
            if near_sea {
                col = [col[0] * 0.72, col[1] * 0.72, col[2] * 0.72];
            }
            rgb[i] = col;
        }
    }
    // rivers: the lines of the land, or on the old island each river cell to the next
    let mut canvas = Canvas { rgb, sx, sy, ox: 0.0, oy: 0.0, w: fw, h: fh };
    match lf {
        Some(lf) => {
            for r in &lf.rivers {
                for k in 1..r.x.len() {
                    let w = (0.45 + 0.3 * (r.flow[k] / 15.0).sqrt()).min(1.6);
                    canvas.line((r.x[k - 1], r.y[k - 1]), (r.x[k], r.y[k]), w, RIVER, 0.95);
                }
            }
        }
        None => {
            for c in 0..cols * rows {
                let d = world.down[c];
                if world.land[c] && world.river[c] && d >= 0 {
                    let d = d as usize;
                    let at = |c: usize| ((c % cols) as f32 + 0.5, (c / cols) as f32 + 0.5);
                    canvas.line(at(c), at(d), 0.6, RIVER, 0.9);
                }
            }
        }
    }
    // the riches, a dot in a corner of each cell rich in one
    for c in 0..cols * rows {
        if !world.land[c] {
            continue;
        }
        let (x, y) = ((c % cols) as f32, (c / cols) as f32);
        let (coal, ore) = (world.ore_at("coal", c), world.ore_at("iron", c));
        let ore_bodies = ore > ORE_MARK && ore > 0.4 * coal + 1e-9;
        for (on, (ox, oy), col) in [(coal > 0.0, (0.3, 0.3), COAL), (ore_bodies, (0.7, 0.3), ORE), (world.rock[c] >= STONE_MARK, (0.3, 0.7), STONE), (world.clay[c] >= CLAY_MARK, (0.7, 0.7), CLAY)] {
            if on {
                canvas.dot((x + ox, y + oy), 0.62, col, 1.0);
            }
        }
    }
    // the towns, a dark dot in a pale ring
    for &c in sites {
        let at = ((c % cols) as f32 + 0.5, (c / cols) as f32 + 0.5);
        canvas.dot(at, 4.0, [0.98, 0.96, 0.90], 1.0);
        canvas.dot(at, 2.8, TOWN, 1.0);
    }
    canvas.rgb
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// MAP_W by MAP_H pixels, drawn on within `w` by `h` from (`ox`, `oy`), a unit
/// `sx` by `sy` pixels.
struct Canvas {
    rgb: Vec<Rgb>,
    sx: f32,
    sy: f32,
    ox: f32,
    oy: f32,
    w: usize,
    h: usize,
}

impl Canvas {
    /// A round mark of radius `r` pixels at `at` (cell units), its edge soft.
    fn dot(&mut self, at: (f32, f32), r: f32, col: Rgb, alpha: f32) {
        let (cx, cy) = (self.ox + at.0 * self.sx, self.oy + at.1 * self.sy);
        let (left, top) = (self.ox as usize, self.oy as usize);
        let (x0, x1) = ((cx - r - 1.0).floor().max(left as f32) as usize, ((cx + r + 1.0).ceil() as usize).min(left + self.w - 1));
        let (y0, y1) = ((cy - r - 1.0).floor().max(top as f32) as usize, ((cy + r + 1.0).ceil() as usize).min(top + self.h - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let a = (r + 0.5 - d).clamp(0.0, 1.0) * alpha;
                if a > 0.0 {
                    let p = &mut self.rgb[y * MAP_W + x];
                    *p = mix(*p, col, a);
                }
            }
        }
    }

    /// A line from `a` to `b` (cell units), `w` pixels across, drawn where it
    /// makes a pixel bluer (a river over the land).
    fn line(&mut self, a: (f32, f32), b: (f32, f32), w: f32, col: Rgb, alpha: f32) {
        self.stroke(a, b, w, col, alpha, true);
    }

    /// A line drawn over whatever is there.
    fn line_any(&mut self, a: (f32, f32), b: (f32, f32), w: f32, col: Rgb, alpha: f32) {
        self.stroke(a, b, w, col, alpha, false);
    }

    fn stroke(&mut self, a: (f32, f32), b: (f32, f32), w: f32, col: Rgb, alpha: f32, bluer: bool) {
        let (ax, ay, bx, by) = (self.ox + a.0 * self.sx, self.oy + a.1 * self.sy, self.ox + b.0 * self.sx, self.oy + b.1 * self.sy);
        let r = w * 0.5;
        let (left, top) = (self.ox as usize, self.oy as usize);
        let (x0, x1) = ((ax.min(bx) - r - 1.0).floor().max(left as f32) as usize, ((ax.max(bx) + r + 1.0).ceil() as usize).min(left + self.w - 1));
        let (y0, y1) = ((ay.min(by) - r - 1.0).floor().max(top as f32) as usize, ((ay.max(by) + r + 1.0).ceil() as usize).min(top + self.h - 1));
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
                let d = ((px - ax - t * dx).powi(2) + (py - ay - t * dy).powi(2)).sqrt();
                let a = (r + 0.5 - d).clamp(0.0, 1.0) * alpha;
                if a > 0.0 {
                    let p = &mut self.rgb[y * MAP_W + x];
                    // (segments meet: a pixel already as blue as this one is not made bluer)
                    let m = mix(*p, col, a);
                    if !bluer || (m[2] - m[0]) > (p[2] - p[0]) {
                        *p = m;
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ the two threads

/// The two threads and what they send back.
pub struct Maker {
    sketch: Sender<(u64, MapAsk)>,
    whole: Sender<(u64, MapAsk)>,
    done: Mutex<Receiver<MapPicture>>,
}

/// How long the settings must rest before the whole island is made. While
/// somebody clicks + and - the sketches alone are made: a whole island made
/// beside the page lengthens its frames by a tenth or more, as one simulation
/// run beside it does (crates/isostate-viewer/README.md, "Island settings").
/// Putting the thread in the background (Windows' `THREAD_MODE_BACKGROUND_BEGIN`),
/// or on processors of their own, was tried and made no difference.
const REST: Duration = Duration::from_millis(1000);

impl Maker {
    pub fn start() -> Maker {
        let (done_tx, done) = channel::<MapPicture>();
        let mut senders = Vec::new();
        for whole in [false, true] {
            let (tx, rx) = channel::<(u64, MapAsk)>();
            senders.push(tx);
            let done_tx = done_tx.clone();
            let spawned = std::thread::Builder::new().name(if whole { "island map, whole" } else { "island map, sketch" }.into()).spawn(move || loop {
                let Ok(mut job) = rx.recv() else { return };
                if whole {
                    // only once the settings rest: a click every half second makes sketches alone
                    loop {
                        match rx.recv_timeout(REST) {
                            Ok(j) => job = j,
                            Err(RecvTimeoutError::Timeout) => break,
                            Err(RecvTimeoutError::Disconnected) => return,
                        }
                    }
                }
                while let Ok(j) = rx.try_recv() {
                    job = j;
                }
                // (the quick thread never makes a planet, which the slow one does once asked to)
                if !whole {
                    job.1.make = false;
                }
                if done_tx.send(make(&job.1, job.0, whole)).is_err() {
                    return;
                }
            });
            if let Err(e) = spawned {
                eprintln!("the start page could not start a thread for its map: {e}");
            }
        }
        let whole = senders.pop().expect("two senders");
        let sketch = senders.pop().expect("two senders");
        Maker { sketch, whole, done: Mutex::new(done) }
    }

    /// Ask for the map of `ask`, numbered `turn`.
    pub fn ask(&self, turn: u64, ask: &MapAsk) {
        let _ = self.sketch.send((turn, ask.clone()));
        let _ = self.whole.send((turn, ask.clone()));
    }

    /// The maps made since last asked, oldest first.
    pub fn take(&self) -> Vec<MapPicture> {
        self.done.lock().map(|rx| rx.try_iter().collect()).unwrap_or_default()
    }
}

/// Of the map on show (its turn and whether whole) and one just made, whether
/// the new one takes its place: a newer ask always, the same ask's whole
/// island over its sketch, and never an older one.
pub fn replaces(shown: Option<(u64, bool)>, new: (u64, bool)) -> bool {
    match shown {
        None => true,
        Some((turn, whole)) => new.0 > turn || (new.0 == turn && new.1 && !whole),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_is_drawn_for_each_start_and_says_its_land() {
        let ask = MapAsk { seed: 7, start: "half", island: Island::default(), make: true, view: PlanetView::Height };
        let m = make(&ask, 1, false);
        assert!(m.fault.is_none(), "{:?}", m.fault);
        assert_eq!(m.rgba.len(), MAP_W * MAP_H * 4);
        // the island settled whole: twelve towns, 270,000 people; and the game's own start, half
        // settled (20 December 2026): the towns on its half, with their share of the people
        let whole = make(&MapAsk { start: "settled", ..ask.clone() }, 6, false);
        assert_eq!((whole.towns, whole.people), (12, 270_000.0));
        assert!((1..whole.towns).contains(&m.towns), "{} towns of {}", m.towns, whole.towns);
        assert!(m.people > 0.0 && m.people < whole.people, "{}", m.people);
        assert_eq!(m.land_km2, whole.land_km2);
        // island 7 on the larger region: twice the 23,000 km² of land it had, near six a km² settled whole
        assert!((30_000.0..70_000.0).contains(&m.land_km2), "{}", m.land_km2);
        assert!((3.0..10.0).contains(&whole.density()), "{}", whole.density());
        // the game's own start holds the six key grounds, and says which it holds
        // (planets 2 and 3 lack copper where the game puts their regions: `examples/globe_areas.rs`)
        assert!(m.lacks.is_empty(), "the default start lacks {:?}", m.lacks);
        assert!(isostate_core::globeland::KEY_GROUNDS.iter().all(|(_, g)| m.held.iter().any(|h| h == g)), "{:?}", m.held);
        // sea and land both drawn: some pixels blue, some green
        let px: Vec<&[u8]> = m.rgba.chunks(4).collect();
        assert!(px.iter().any(|p| p[2] > p[1] && p[2] > p[0]));
        assert!(px.iter().any(|p| p[1] > p[2]));
        // landfall: one town, 5,000 people
        let lf = make(&MapAsk { start: "landfall", ..ask.clone() }, 2, false);
        assert_eq!((lf.towns, lf.people), (1, 5_000.0));
        // more people, the same land
        let crowded = make(&MapAsk { start: "settled", island: Island::parse("people=1080000,towns=24").unwrap(), ..ask.clone() }, 3, false);
        assert_eq!(crowded.towns, 24);
        assert_eq!(crowded.land_km2, m.land_km2);
        assert!((crowded.density() / whole.density() - 4.0).abs() < 1e-9);
        // a setting no game can have is said, not drawn: out of its range, or of another land
        let other = make(&MapAsk { island: Island { globe: Some(false), ..Island::default() }, ..ask.clone() }, 4, false);
        assert!(other.fault.unwrap().contains(isostate_core::island::ONE_LAND));
        let bad = make(&MapAsk { island: Island::parse("rain=10").unwrap(), ..ask }, 5, false);
        assert!(bad.fault.unwrap().contains("outside its range"));
    }

    /// A map written three times as large.
    fn write_big(pic: &MapPicture, path: &std::path::Path) {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).unwrap();
        }
        let k = 3;
        let mut big = vec![0u8; MAP_W * k * MAP_H * k * 4];
        for y in 0..MAP_H * k {
            for x in 0..MAP_W * k {
                let (s, d) = (((y / k) * MAP_W + x / k) * 4, (y * MAP_W * k + x) * 4);
                big[d..d + 4].copy_from_slice(&pic.rgba[s..s + 4]);
            }
        }
        let extent = bevy::render::render_resource::Extent3d { width: (MAP_W * k) as u32, height: (MAP_H * k) as u32, depth_or_array_layers: 1 };
        let img = bevy::image::Image::new(extent, bevy::render::render_resource::TextureDimension::D2, big, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default());
        img.try_into_dynamic().unwrap().save(path).unwrap();
    }

    /// The maps of the gate's eight pieces of a globe
    /// (`globeland::GATE_AREAS`, each with the knobs it is made with),
    /// from the planets kept in `ISOSTATE_GLOBE_CACHE` (made where not, a
    /// minute each), each timed and written three times as large to
    /// `ISOSTATE_MAP_OUT` (a folder):
    ///
    ///     ISOSTATE_GLOBE_CACHE=planets ISOSTATE_MAP_OUT=out/maps cargo test -p isostate-viewer --bin isostate-viewer -- globe_maps --ignored --nocapture
    #[test]
    #[ignore]
    fn globe_maps() {
        let out = std::env::var("ISOSTATE_MAP_OUT").ok().map(std::path::PathBuf::from);
        for &(seed, knobs, _) in isostate_core::globeland::GATE_AREAS.iter() {
            let ask = MapAsk { seed, start: "half", island: Island::parse(knobs).unwrap(), make: true, view: PlanetView::Height };
            let m = make(&ask, 1, true);
            println!("globe {seed}: {:.2} s; {} km² of land, {} towns; {}", m.took, m.land_km2, m.towns, m.place.as_deref().or(m.fault.as_deref()).unwrap_or(""));
            if let Some(dir) = &out {
                write_big(&m, &dir.join(format!("globe-{seed}.png")));
            }
        }
    }

    /// A piece of a globe, its planet the globe's tests' small one kept in the
    /// full one's place: drawn whole, its sketch too, at one scale at the map's
    /// left, the planet at its right, the land between bare, where it lies said.
    #[test]
    #[ignore = "sets the folder of planets for the whole test program, so the other tests make planet 7 in a temporary folder; run it alone with --ignored"]
    fn a_piece_of_a_globe_is_drawn_with_its_planet() {
        let dir = std::env::temp_dir().join(format!("isostate-viewer-globe-{}", std::process::id()));
        isostate_core::globeland::set_cache_dir(dir.clone());
        let ask = MapAsk { seed: 1, start: "half", island: Island::default(), make: false, view: PlanetView::Height };
        let p = params_for(&ask).unwrap();
        assert!(waits(&ask), "no planet is kept in a new folder");
        // (0.3.1) no planet is made until somebody asks: the map comes back at once, the region
        // not made and nothing drawn, and the planet is still not kept
        let unmade = make(&ask, 1, true);
        assert!(!unmade.made && unmade.fault.is_none() && unmade.towns == 0, "{:?}", unmade.fault);
        let bare = BARE.iter().map(|&v| to_u8(v)).collect::<Vec<_>>();
        assert!(unmade.rgba.chunks(4).all(|px| px[..3] == bare[..]), "an unmade planet is drawn");
        assert!(waits(&ask) && !isostate_core::globeland::planet_seen(1, &p.land.globe), "a planet was made though nobody asked");
        let a = isostate_core::globeland::make(1, &isostate_core::globeland::small_planet()).unwrap();
        isostate_core::globeland::keep(1, &p.land.globe, &a).unwrap();
        assert!(!waits(&ask));
        let m = make(&ask, 1, false);
        assert!(m.fault.is_none() && m.whole && m.towns == 6, "{:?}", m.fault);
        assert!(m.place.as_deref().is_some_and(|w| w.ends_with("on a planet of 350 km radius")), "{:?}", m.place);
        let px = |x: usize, y: usize| m.rgba[(y * MAP_W + x) * 4..(y * MAP_W + x) * 4 + 3].to_vec();
        // 84 cells at 2.1 pixels: the area ends at 176; the bare strip, and under the planet
        let bare = BARE.iter().map(|&v| to_u8(v)).collect::<Vec<_>>();
        assert_eq!(px(180, 10), bare);
        assert_eq!(px(MAP_W - 1, MAP_H - 1), bare);
        assert_ne!(px(100, 100), bare);
        assert_ne!(px(MAP_W - 10, 20), bare, "the planet");
        // landfall's harbour on it
        let lf = make(&MapAsk { start: "landfall", ..ask.clone() }, 2, true);
        assert_eq!((lf.towns, lf.people), (1, 5_000.0));
        // the region moved: until it is made, the planet alone, the region asked for outlined on it
        let moved = MapAsk { island: Island::parse("lat=20,lon=-30").unwrap(), ..ask.clone() };
        assert!(waits(&moved) && planet_of(&moved) == planet_of(&ask));
        let m2 = make(&moved, 3, true);
        let px2 = |x: usize, y: usize| m2.rgba[(y * MAP_W + x) * 4..(y * MAP_W + x) * 4 + 3].to_vec();
        assert!(!m2.made && px2(100, 100) == bare && px2(MAP_W - 10, 20) != bare, "the moved region's map before it is made");
        // the outline's yellow where the click put the region's middle (a frame of 168 km by 240)
        let (la, lo) = place_at(MAP_W as f32 - PLANET_W as f32 + (180.0 - 30.0) / 360.0 * PLANET_W as f32, (90.0 - 20.0) / 180.0 * 86.0).unwrap();
        assert!((la - 20.0).abs() < 1.5 && (lo + 30.0).abs() < 1.5, "{la}, {lo}");
        assert!(place_at(100.0, 100.0).is_none() && place_at(MAP_W as f32 - 5.0, 120.0).is_none());
        // made, it is drawn as any region is
        let gm = params_for(&moved).unwrap().land.globe;
        let am = isostate_core::globeland::make_at(1, &isostate_core::globeland::small_planet(), gm.at()).unwrap();
        isostate_core::globeland::keep(1, &gm, &am).unwrap();
        let m3 = make(&moved, 4, true);
        assert!(m3.made && m3.towns == 6 && m3.land_km2 > 0.0, "{:?}", m3.fault);
        assert_ne!(m3.rgba, m.rgba, "the moved region is drawn as the first");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The whole planet by climate and by coal, where its views are kept; by
    /// height where they are not.
    #[test]
    fn the_planet_is_drawn_by_height_climate_or_coal() {
        let (w, h) = (isostate_core::globeland::MAP_W, isostate_core::globeland::MAP_H);
        let map: Vec<u8> = (0..w * h).flat_map(|_| [10u8, 20, 200]).collect();
        let mut v = isostate_core::globeland::Views { land: vec![1; w * h], koppen: vec![0; w * h], coal: vec![0; w * h] };
        v.coal[0] = 200;
        let draw = |view, views: Option<&isostate_core::globeland::Views>| {
            let mut rgb = vec![BARE; MAP_W * MAP_H];
            draw_planet(&mut rgb, &map, None, view, views);
            rgb[(MAP_W - PLANET_W) + 40]
        };
        let height = draw(PlanetView::Height, Some(&v));
        assert!((height[2] - 200.0 / 255.0).abs() < 1e-6);
        let biome = isostate_core::globeland::biome_colour(0);
        assert!((draw(PlanetView::Climate, Some(&v))[0] - biome[0] as f32 / 255.0).abs() < 1e-6);
        assert_eq!(draw(PlanetView::Climate, None), height, "with no views kept, the planet by height");
        assert_ne!(draw(PlanetView::Coal, Some(&v)), height);
        let mut first = vec![BARE; MAP_W * MAP_H];
        draw_planet(&mut first, &map, None, PlanetView::Coal, Some(&v));
        assert!(first[MAP_W - PLANET_W][0] < 0.4, "the coal is dark: {:?}", first[MAP_W - PLANET_W]);
    }

    #[test]
    fn a_newer_map_replaces_an_older_and_the_whole_island_its_sketch() {
        assert!(replaces(None, (1, false)));
        assert!(replaces(Some((1, false)), (1, true)));
        assert!(replaces(Some((1, true)), (2, false)));
        assert!(!replaces(Some((2, false)), (1, true)));
        assert!(!replaces(Some((2, true)), (2, false)));
        assert!(!replaces(Some((2, true)), (2, true)));
    }
}
