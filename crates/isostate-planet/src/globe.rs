//! What the planet's view reads of a planet, taken once from the planet and its
//! wear (`Globe::of`) and kept beside the game's planets (`keep`, `read`), so
//! that a planet seen before opens at once where making it takes a minute.
//!
//! Everything the globe is drawn from lies on a grid of its own: each of the
//! cube's six faces cut into `n` by `n` squares at equal angles, as the
//! globe crate's `Grid` cuts them, with a point at every corner (`vertex`),
//! the corners on a face's edge kept on both faces. A point's values are read
//! from the worn planet at that point, so the globe shows what the game plays.
//!
//! Its key grounds (`GROUNDS`) are read as the game's mines find them, by
//! matter's crust (`isostate_matter::crust`), point by point, so that a region
//! picked on a globe read from its file says at once which it lacks: the
//! planet is not needed for it (`grounds_at`, `globeland::key_fields`). The
//! crust's code is in the planet's own key (`globeland::maker`), and this
//! file in the view's.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use isostate_globe::grid::{V3, unit};
use isostate_globe::progress::Shot;
use isostate_globe::wear::{NONE, Strat};
use isostate_globe::{Grid, Planet, Turn, Worn};
use isostate_matter::crust;
use rayon::prelude::*;

/// Squares along a face's side of the globe's grid: 512, a point about every
/// kilometre on the planet of 350 km, about what a whole globe on a screen
/// shows. The worn land under it is held at 500 m.
pub const FACE_N: usize = 512;

/// The grounds a region cannot well start without, by matter's names, as the
/// core's key grounds name them (`globeland::KEY_GROUNDS`, which a test holds
/// to these): iron, coal, copper, salt, fireclay and limestone.
pub const GROUNDS: [&str; 6] = ["iron", "coal", "copper", "salt and potash", "fireclay", "limestone"];
/// Iron's and coal's places in `GROUNDS`, which the globe's Iron and Coal layers draw.
pub const IRON: usize = 0;
pub const COAL: usize = 1;

/// The smallest river kept for the view, m³/s.
pub const RIVER_KEPT_Q: f32 = 2.0;

/// What a point is under: dry land (ice on it counted as land), the sea, a lake.
pub const LAND: u8 = 0;
pub const SEA: u8 = 1;
pub const LAKE: u8 = 2;
pub const SALT_LAKE: u8 = 3;

/// The ice's marks at a point (`Globe::ice`): ice on it today, ice on it at
/// the last ice age's height, ice on it in any ice age, and dry land at the
/// last ice age's height where the sea is today (the sea fell).
pub const ICE_NOW: u8 = 1;
pub const ICE_GLACIAL: u8 = 2;
pub const ICE_EVER: u8 = 4;
pub const DRY_IN_ICE_AGE: u8 = 8;

/// A stretch of river between two cells' middles of the worn land, with the
/// water it carries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct River {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub q: f32,
}

/// The plates as they are today, on the plates' own grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Plates {
    pub n: usize,
    pub plate: Vec<u16>,
    /// The crust's age, Myr.
    pub age_myr: Vec<u16>,
    /// `isostate_globe::Kind as u8`: ocean floor, continent, arc crust.
    pub kind: Vec<u8>,
    /// `isostate_globe::Boundary as u8`.
    pub boundary: Vec<u8>,
    pub hotspots: Vec<[f32; 3]>,
}

/// One picture of the plates' film: the land against that era's sea, m, and
/// each cell's plate.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub height_m: Vec<i16>,
    pub plate: Vec<u16>,
}

impl Frame {
    fn of(f: &isostate_globe::plates::Frame) -> Frame {
        Frame { height_m: f.height_m.clone(), plate: f.plate.clone() }
    }
}

impl From<isostate_globe::plates::Frame> for Frame {
    fn from(f: isostate_globe::plates::Frame) -> Frame {
        Frame { height_m: f.height_m, plate: f.plate }
    }
}

/// The plates' film on a grid of `n` cells a side: the start, then the end of
/// each era, as the planet keeps it; or, where the view watched the planet
/// form (`isostate_globe::progress::watch`), after every step of every era
/// (Stella's note to Lexi of 17 December 2026, "The planet seen forming, era by
/// era, while it is being made"); with how the crust moved from each picture to
/// the next (`turns`), so that the view moves it between them as the plates
/// moved it (`between`). Each picture is held once however many films hold it,
/// so that one being watched grows while the view draws from it.
#[derive(Clone, Debug, PartialEq)]
pub struct Film {
    pub n: usize,
    pub era_myr: f64,
    /// pictures to an era: 1 for the eras' ends alone, the era's steps where it was watched
    pub per_era: usize,
    /// the pictures the whole film has: more than `frames` while the plates are still moving
    pub total: usize,
    pub frames: Vec<Arc<Frame>>,
    pub turns: Vec<Turn>,
}

impl Film {
    pub fn of(p: &Planet) -> Film {
        Film { n: p.frame_grid.n, era_myr: p.settings.era_myr, per_era: 1, total: p.frames.len(), frames: p.frames.iter().map(|f| Arc::new(Frame::of(f))).collect(), turns: p.turns.clone() }
    }

    /// The film of a planet watched as it forms, from its first picture (the
    /// planet's start).
    pub fn watching(first: Shot) -> Film {
        let n = ((first.frame.height_m.len() / 6) as f64).sqrt().round() as usize;
        let per_era = first.steps.max(1);
        Film { n, era_myr: first.era_myr, per_era, total: first.eras * per_era + 1, frames: vec![Arc::new(first.frame.into())], turns: Vec::new() }
    }

    /// The next picture of a planet being watched, and how the crust moved to it.
    pub fn push(&mut self, shot: Shot) {
        if let Some(turn) = shot.turn {
            self.frames.push(Arc::new(shot.frame.into()));
            self.turns.push(turn);
        }
    }

    /// Whether every picture is in: the plates done.
    pub fn done(&self) -> bool {
        self.frames.len() >= self.total
    }

    /// How long ago a frame shows, Myr: the first is the planet's start.
    pub fn myr_ago(&self, frame: usize) -> f64 {
        let last = self.total.saturating_sub(1);
        (last - frame.min(last)) as f64 * self.era_myr / self.per_era as f64
    }

    /// The land on the film's grid (`grid`) a share `f` of the way from
    /// picture `k` to the next, its crust moved as the plates moved it
    /// (`isostate_globe::Turn::part`, by the rule a step of theirs moves it
    /// by): its heights and its plates. Picture `k` where there is no next yet.
    pub fn between(&self, grid: &Grid, k: usize, f: f32) -> (Vec<i16>, Vec<u16>) {
        let a = &self.frames[k];
        match (self.frames.get(k + 1), self.turns.get(k)) {
            (Some(b), Some(turn)) if f > 0.0 => turn.part(grid, f as f64, (&a.height_m, &a.plate), (&b.height_m, &b.plate)),
            _ => (a.height_m.clone(), a.plate.clone()),
        }
    }
}

/// The land as the region's rule reads it (`globeland::chosen`): whether each
/// cell of the worn land stands above the sea, ice counted as land.
#[derive(Clone, Debug, PartialEq)]
pub struct LandBits {
    pub n: usize,
    pub bits: Vec<u64>,
}

impl LandBits {
    pub fn get(&self, c: usize) -> bool {
        self.bits[c / 64] >> (c % 64) & 1 == 1
    }
}

/// Everything the planet's view draws.
#[derive(Clone, Debug, PartialEq)]
pub struct Globe {
    pub seed: u64,
    pub radius_km: f64,
    /// Squares along a face's side (`FACE_N`).
    pub n: usize,
    /// The ground at each point, m against the sea: under the ice, under a
    /// lake's water, the sea's floor.
    pub ground_m: Vec<i16>,
    /// The top of what is there: the ice's top on land, a lake's water, the
    /// sea's floor at sea.
    pub top_m: Vec<i16>,
    /// `LAND`, `SEA`, `LAKE`, `SALT_LAKE`.
    pub water: Vec<u8>,
    /// The rock at the surface (`Rock as u8`, 255 at sea) and the era its
    /// layer was laid in (0: older than the record).
    pub rock: Vec<u8>,
    pub rock_era: Vec<u8>,
    /// Köppen's class of today's climate (`Koppen as u8`), at each point.
    pub koppen: Vec<u8>,
    /// The same on the climate's own grid, `climate_n` cells a side, so that
    /// the ground's colours are blended between its cells and not drawn as
    /// squares of 4 km.
    pub climate_n: usize,
    pub climate: Vec<u8>,
    /// `ICE_NOW`, `ICE_GLACIAL`, `ICE_EVER`, `DRY_IN_ICE_AGE`.
    pub ice: Vec<u8>,
    /// Each of `GROUNDS` within a working's reach of the worn ground, its
    /// greatest intensity over the ground's types, 0 to 255, as the game's
    /// mines find it (`key_grounds`).
    pub grounds: Vec<[u8; 6]>,
    pub rivers: Vec<River>,
    pub plates: Plates,
    pub film: Film,
    pub land: LandBits,
    /// Where the game puts the region on this planet (`flat::played`), its
    /// middle in degrees north and east.
    pub home: Option<(f64, f64)>,
    pub eras: usize,
    pub era_myr: f64,
}

/// A point of the globe's grid: face `f`, column `i` and row `j`, each 0 to `n`.
pub fn vertex(n: usize, f: usize, i: usize, j: usize) -> V3 {
    vertex_at(n, f, i as f64, j as f64)
}

/// A point of face `f` at column `x` and row `y`, in squares, between the grid's points.
pub fn vertex_at(n: usize, f: usize, x: f64, y: f64) -> V3 {
    let step = FRAC_PI_2 / n as f64;
    let a = (-FRAC_PI_4 + x * step).tan();
    let b = (-FRAC_PI_4 + y * step).tan();
    let (k, s) = (f / 2, if f % 2 == 0 { 1.0 } else { -1.0 });
    let mut p = [0.0; 3];
    p[k] = s;
    p[(k + 1) % 3] = a;
    p[(k + 2) % 3] = b;
    unit(p)
}

/// The face a point lies over and its place on that face, in squares (0 to n).
pub fn face_of(n: usize, p: V3) -> (usize, f64, f64) {
    let ax = [p[0].abs(), p[1].abs(), p[2].abs()];
    let k = if ax[0] >= ax[1] && ax[0] >= ax[2] {
        0
    } else if ax[1] >= ax[2] {
        1
    } else {
        2
    };
    let f = 2 * k + if p[k] >= 0.0 { 0 } else { 1 };
    let d = ax[k].max(1e-12);
    let a = (p[(k + 1) % 3] / d).atan();
    let b = (p[(k + 2) % 3] / d).atan();
    let to = |x: f64| ((x + FRAC_PI_4) / FRAC_PI_2 * n as f64).clamp(0.0, n as f64);
    (f, to(a), to(b))
}

/// Points along a face's side, and in all.
pub fn side(n: usize) -> usize {
    n + 1
}

pub fn points(n: usize) -> usize {
    6 * side(n) * side(n)
}

pub fn index(n: usize, f: usize, i: usize, j: usize) -> usize {
    f * side(n) * side(n) + j * side(n) + i
}

fn to_i16(x: f64) -> i16 {
    x.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16
}

/// Each point's key grounds (`GROUNDS`), each its greatest intensity within a
/// working's reach over the ground's types, 0 to 255, as matter's crust reads
/// a place of a played region (`crust::region`: the column of the worn
/// planet's cell under it, worn to that cell's depth and under its own loose
/// cover, each type within its working's reach): the mean of four places a
/// quarter of a square round the point, as a node of the region is the mean
/// of sixteen. The sea's water a shore has at hand is the region's to add,
/// node by node (`globeland::key_fields`). A few seconds on all threads.
fn key_grounds(p: &Planet, w: &Worn, n: usize) -> Vec<[u8; 6]> {
    let all = crust::deposit_types();
    let types = crust::Types { by_name: all.iter().enumerate().map(|(i, t)| (t.name.clone(), i)).collect() };
    let of_ground: Vec<Option<usize>> = all.iter().map(|t| GROUNDS.iter().position(|g| *g == t.ground)).collect();
    let strat = Strat::new(p);
    let sea_km = crust::sea_distance(p, w);
    let read = |q: V3, sum: &mut [f32; 6]| {
        let wc = w.grid.cell_of(q);
        if w.sea[wc] {
            return;
        }
        let point = w.grid.centre(wc);
        let pc = p.grid.cell_of(point);
        let Some(ctx) = crust::ctx_at(p, w, &strat, pc, point, sea_km[pc], [0.0; 2], 0.0, None) else { return };
        let mut here = [0f32; 6];
        for l in crust::lay(&ctx, &types) {
            let Some(k) = of_ground[l.ty] else { continue };
            let ty = &all[l.ty];
            let top = if crust::surface_thick_m(&ty.name).is_some() { 0.0 } else { ctx.laid_m + l.top };
            if top < crust::reach_m(ty) {
                here[k] = here[k].max(l.x as f32);
            }
        }
        for k in 0..6 {
            sum[k] += here[k];
        }
    };
    (0..points(n))
        .into_par_iter()
        .map(|v| {
            let (f, rem) = (v / (side(n) * side(n)), v % (side(n) * side(n)));
            let (i, j) = ((rem % side(n)) as f64, (rem / side(n)) as f64);
            let mut sum = [0f32; 6];
            for (di, dj) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
                read(vertex_at(n, f, i + di, j + dj), &mut sum);
            }
            sum.map(|s| (s / 4.0 * 255.0).round().clamp(0.0, 255.0) as u8)
        })
        .collect()
}

impl Globe {
    /// Read everything the view draws from a planet and its wear: a few
    /// seconds on all threads.
    pub fn of(p: &Planet, w: &Worn, home: Option<(f64, f64)>) -> Globe {
        let n = FACE_N;
        let lakes = &w.water.lakes;
        let ice_now = !w.ice_m.is_empty();
        let ice_glacial = !w.glacial_ice_m.is_empty();
        struct Point {
            ground: i16,
            top: i16,
            water: u8,
            rock: u8,
            era: u8,
            koppen: u8,
            ice: u8,
        }
        let pts: Vec<Point> = (0..points(n))
            .into_par_iter()
            .map(|v| {
                let (f, rem) = (v / (side(n) * side(n)), v % (side(n) * side(n)));
                let (i, j) = (rem % side(n), rem / side(n));
                let q = vertex(n, f, i, j);
                let c = w.grid.cell_of(q);
                let ground = w.grid.sample(&w.height_m, q) as f64;
                let ice_m = if ice_now { w.grid.sample(&w.ice_m, q).max(0.0) as f64 } else { 0.0 };
                let lake = w.water.lake[c];
                let (water, top) = if w.sea[c] {
                    (SEA, ground.min(0.0))
                } else if lake != NONE {
                    let l = &lakes[lake as usize];
                    (if l.salt || l.playa { SALT_LAKE } else { LAKE }, w.water.surface[c].max(ground))
                } else {
                    (LAND, ground.max(0.0) + ice_m)
                };
                let koppen = w.climate.koppen[w.climate.grid.cell_of(q)] as u8;
                let mut ice = 0;
                if ice_now && w.ice_m[c] > 0.0 {
                    ice |= ICE_NOW;
                }
                if ice_glacial && w.glacial_ice_m[c] > 0.0 {
                    ice |= ICE_GLACIAL;
                }
                if w.ever_ice.get(c).copied().unwrap_or(false) {
                    ice |= ICE_EVER;
                }
                if w.sea[c] && w.glacial_sea.get(c).is_some_and(|&s| !s) {
                    ice |= DRY_IN_ICE_AGE;
                }
                let (mut rock, mut era) = (255, 0);
                if !w.sea[c] {
                    rock = w.rock[c];
                    let (st, d) = w.stack(p, c);
                    if let Some(k) = st.at(d) {
                        era = st.layer[k].era;
                    }
                }
                Point { ground: to_i16(ground), top: to_i16(top), water, rock, era, koppen, ice }
            })
            .collect();
        // the rivers: every land cell's way to the next, where it carries enough water
        let r = &w.water;
        let rivers: Vec<River> = (0..w.grid.cells())
            .into_par_iter()
            .filter_map(|c| {
                let to = r.rcv[c];
                if w.sea[c] || to == NONE || r.lake[c] != NONE || r.q[c] < RIVER_KEPT_Q {
                    return None;
                }
                let f = |x: V3| [x[0] as f32, x[1] as f32, x[2] as f32];
                Some(River { a: f(w.grid.centre(c)), b: f(w.grid.centre(to as usize)), q: r.q[c] })
            })
            .collect();
        let cells = w.grid.cells();
        let mut bits = vec![0u64; cells.div_ceil(64)];
        for c in 0..cells {
            if w.height_m[c] + w.ice(c) > 0.0 {
                bits[c / 64] |= 1 << (c % 64);
            }
        }
        let hotspots = p.hotspots.iter().map(|h| [h[0] as f32, h[1] as f32, h[2] as f32]).collect();
        Globe {
            seed: p.seed,
            radius_km: p.grid.radius_km,
            n,
            ground_m: pts.iter().map(|x| x.ground).collect(),
            top_m: pts.iter().map(|x| x.top).collect(),
            water: pts.iter().map(|x| x.water).collect(),
            rock: pts.iter().map(|x| x.rock).collect(),
            rock_era: pts.iter().map(|x| x.era).collect(),
            koppen: pts.iter().map(|x| x.koppen).collect(),
            climate_n: w.climate.grid.n,
            climate: w.climate.koppen.iter().map(|&k| k as u8).collect(),
            ice: pts.iter().map(|x| x.ice).collect(),
            grounds: key_grounds(p, w, n),
            rivers,
            plates: Plates {
                n: p.grid.n,
                plate: p.plate.clone(),
                age_myr: p.age_myr.iter().map(|&a| a.round().clamp(0.0, u16::MAX as f32) as u16).collect(),
                kind: p.kind.iter().map(|&k| k as u8).collect(),
                boundary: p.boundary.iter().map(|&b| b as u8).collect(),
                hotspots,
            },
            film: Film::of(p),
            land: LandBits { n: w.grid.n, bits },
            home,
            eras: p.settings.eras,
            era_myr: p.settings.era_myr,
        }
    }

    /// The top of what is there at a point of the sphere, m (`top_m` read
    /// between the four grid points round it).
    pub fn top_at(&self, p: V3) -> f32 {
        self.read(&self.top_m, p)
    }

    pub fn read(&self, field: &[i16], p: V3) -> f32 {
        let n = self.n;
        let (f, x, y) = face_of(n, p);
        let (i0, j0) = ((x.floor() as usize).min(n - 1), (y.floor() as usize).min(n - 1));
        let (tx, ty) = ((x - i0 as f64) as f32, (y - j0 as f64) as f32);
        let at = |i: usize, j: usize| field[index(n, f, i, j)] as f32;
        let a = at(i0, j0) * (1.0 - tx) + at(i0 + 1, j0) * tx;
        let b = at(i0, j0 + 1) * (1.0 - tx) + at(i0 + 1, j0 + 1) * tx;
        a * (1.0 - ty) + b * ty
    }

    /// What a region's key grounds are read from at a point of the sphere
    /// (`globeland::KeyNode`): its water by the nearest grid point, 0 dry land
    /// (ice on it counted as land), 1 the sea, 2 a lake; and each of
    /// `GROUNDS`, 0 to 1, read between the four grid points round it.
    pub fn grounds_at(&self, p: V3, out: &mut [f32; 6]) -> u8 {
        let n = self.n;
        let (f, x, y) = face_of(n, p);
        let (i0, j0) = ((x.floor() as usize).min(n - 1), (y.floor() as usize).min(n - 1));
        let (tx, ty) = ((x - i0 as f64) as f32, (y - j0 as f64) as f32);
        let (g00, g10, g01, g11) = (&self.grounds[index(n, f, i0, j0)], &self.grounds[index(n, f, i0 + 1, j0)], &self.grounds[index(n, f, i0, j0 + 1)], &self.grounds[index(n, f, i0 + 1, j0 + 1)]);
        for k in 0..6 {
            let a = g00[k] as f32 * (1.0 - tx) + g10[k] as f32 * tx;
            let b = g01[k] as f32 * (1.0 - tx) + g11[k] as f32 * tx;
            out[k] = (a * (1.0 - ty) + b * ty) / 255.0;
        }
        match self.water[self.nearest(p)] {
            LAND => 0,
            SEA => 1,
            _ => 2,
        }
    }

    /// The nearest grid point to a point of the sphere.
    pub fn nearest(&self, p: V3) -> usize {
        let n = self.n;
        let (f, x, y) = face_of(n, p);
        index(n, f, (x.round() as usize).min(n), (y.round() as usize).min(n))
    }

    /// The plates' grid, to read today's plates by.
    pub fn plates_grid(&self) -> Grid {
        Grid::new(self.plates.n, self.radius_km)
    }

    /// The film's grid.
    pub fn film_grid(&self) -> Grid {
        Grid::new(self.film.n, self.radius_km)
    }

    /// The climate's grid.
    pub fn climate_grid(&self) -> Grid {
        Grid::new(self.climate_n, self.radius_km)
    }

    /// The worn land's grid, to read `land` by.
    pub fn land_grid(&self) -> Grid {
        Grid::new(self.land.n, self.radius_km)
    }

    /// How much of the planet is dry land, by its grid points.
    pub fn land_share(&self) -> f64 {
        self.water.iter().filter(|&&w| w == LAND).count() as f64 / self.water.len().max(1) as f64
    }
}

// ------------------------------------------------------------------ kept on disk

const MAGIC: &[u8; 8] = b"ISGLOBE\0";

/// The version of what a kept globe holds: raised by hand whenever `Globe`
/// changes, so that one kept by an older view is made again (3: the film
/// keeps how the crust moved in each era, `Film::turns`; 4: each point keeps
/// its key grounds, `Globe::grounds`, in place of the globe crate's riches).
pub const FORMAT: u32 = 4;

/// How many globes the folder keeps: the four last seen, as the game keeps
/// four planets' regions (`globeland::PLANETS_KEPT`). Each is some 15 MB.
pub const GLOBES_KEPT: usize = 4;

/// The key of this file's code, taken when the view is built (`build.rs`):
/// a globe kept by other code has another name and is made again.
pub const VIEW_KEY: &str = env!("ISOSTATE_GLOBE_VIEW_KEY");

/// The file a planet's globe is kept in: beside its regions in the game's
/// folder of planets, under the planet's own name (`globeland::planet_name`),
/// which holds its number, every setting and a key of the code that makes the
/// planet, and then the key of this file's code (`VIEW_KEY`), which makes
/// the globe from the planet: `planet-7-6511a2f36732a5f0-0123456789abcdef.globe`.
/// Neither holds the game's version, so a new version keeps every globe
/// whose making did not change.
pub fn path(dir: &Path, planet: &str) -> PathBuf {
    dir.join(format!("{planet}-{VIEW_KEY}.globe"))
}

struct Out(Vec<u8>);

impl Out {
    fn u8s(&mut self, b: &[u8]) {
        self.u64(b.len() as u64);
        self.0.extend_from_slice(b);
    }
    fn u64(&mut self, x: u64) {
        self.0.extend_from_slice(&x.to_le_bytes());
    }
    fn f64(&mut self, x: f64) {
        self.0.extend_from_slice(&x.to_le_bytes());
    }
    fn i16s(&mut self, v: &[i16]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
    fn u16s(&mut self, v: &[u16]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
    fn f32s(&mut self, v: &[f32]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
}

struct In<'a>(&'a [u8]);

impl In<'_> {
    fn take(&mut self, k: usize) -> Option<&[u8]> {
        if self.0.len() < k {
            return None;
        }
        let (a, b) = self.0.split_at(k);
        self.0 = b;
        Some(a)
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn len(&mut self, each: usize) -> Option<usize> {
        let k = self.u64()? as usize;
        (k.checked_mul(each)? <= self.0.len()).then_some(k)
    }
    fn f64(&mut self) -> Option<f64> {
        Some(f64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn u8s(&mut self) -> Option<Vec<u8>> {
        let k = self.len(1)?;
        Some(self.take(k)?.to_vec())
    }
    fn i16s(&mut self) -> Option<Vec<i16>> {
        let k = self.len(2)?;
        Some(self.take(2 * k)?.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect())
    }
    fn u16s(&mut self) -> Option<Vec<u16>> {
        let k = self.len(2)?;
        Some(self.take(2 * k)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect())
    }
    fn f32s(&mut self) -> Option<Vec<f32>> {
        let k = self.len(4)?;
        Some(self.take(4 * k)?.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
    }
}

/// The globe as bytes, deflated, with its format and a checksum of what it holds.
pub fn to_bytes(g: &Globe) -> Vec<u8> {
    let mut o = Out(Vec::new());
    o.u64(g.seed);
    o.f64(g.radius_km);
    o.u64(g.n as u64);
    o.i16s(&g.ground_m);
    o.i16s(&g.top_m);
    o.u8s(&g.water);
    o.u8s(&g.rock);
    o.u8s(&g.rock_era);
    o.u8s(&g.koppen);
    o.u64(g.climate_n as u64);
    o.u8s(&g.climate);
    o.u8s(&g.ice);
    o.u8s(&g.grounds.concat());
    o.f32s(&g.rivers.iter().flat_map(|r| [r.a[0], r.a[1], r.a[2], r.b[0], r.b[1], r.b[2], r.q]).collect::<Vec<_>>());
    o.u64(g.plates.n as u64);
    o.u16s(&g.plates.plate);
    o.u16s(&g.plates.age_myr);
    o.u8s(&g.plates.kind);
    o.u8s(&g.plates.boundary);
    o.f32s(&g.plates.hotspots.concat());
    o.u64(g.film.n as u64);
    o.f64(g.film.era_myr);
    o.u64(g.film.frames.len() as u64);
    for f in &g.film.frames {
        o.i16s(&f.height_m);
        o.u16s(&f.plate);
    }
    o.u64(g.film.turns.len() as u64);
    for t in &g.film.turns {
        o.u8s(&t.spin.iter().map(|s| s.is_some() as u8).collect::<Vec<_>>());
        o.f32s(&t.spin.iter().flatten().flatten().copied().collect::<Vec<_>>());
        o.u16s(&t.from.iter().flat_map(|&(a, b)| [a, b]).collect::<Vec<_>>());
        o.u16s(&t.to.iter().flat_map(|&(a, b)| [a, b]).collect::<Vec<_>>());
    }
    o.u64(g.land.n as u64);
    o.u8s(&g.land.bits.iter().flat_map(|b| b.to_le_bytes()).collect::<Vec<_>>());
    match g.home {
        Some((la, lo)) => {
            o.u64(1);
            o.f64(la);
            o.f64(lo);
        }
        None => o.u64(0),
    }
    o.u64(g.eras as u64);
    o.f64(g.era_myr);
    let body = miniz_oxide::deflate::compress_to_vec(&o.0, 3);
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&FORMAT.to_le_bytes());
    out.extend_from_slice(&fnv(&o.0).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// A globe read back from its bytes; None where they are not one of this
/// format, are cut short, or fail their checksum.
pub fn from_bytes(bytes: &[u8]) -> Option<Globe> {
    let (head, body) = (bytes.get(..20)?, bytes.get(20..)?);
    if &head[..8] != MAGIC || u32::from_le_bytes(head[8..12].try_into().ok()?) != FORMAT {
        return None;
    }
    let sum = u64::from_le_bytes(head[12..20].try_into().ok()?);
    let raw = miniz_oxide::inflate::decompress_to_vec(body).ok()?;
    if fnv(&raw) != sum {
        return None;
    }
    let mut i = In(&raw);
    let seed = i.u64()?;
    let radius_km = i.f64()?;
    let n = i.u64()? as usize;
    let ground_m = i.i16s()?;
    let top_m = i.i16s()?;
    let water = i.u8s()?;
    let rock = i.u8s()?;
    let rock_era = i.u8s()?;
    let koppen = i.u8s()?;
    let climate_n = i.u64()? as usize;
    let climate = i.u8s()?;
    let ice = i.u8s()?;
    let grounds = i.u8s()?.chunks_exact(6).map(|c| c.try_into().unwrap_or([0; 6])).collect::<Vec<[u8; 6]>>();
    let rivers = i.f32s()?.chunks_exact(7).map(|c| River { a: [c[0], c[1], c[2]], b: [c[3], c[4], c[5]], q: c[6] }).collect();
    let pn = i.u64()? as usize;
    let plate = i.u16s()?;
    let age_myr = i.u16s()?;
    let kind = i.u8s()?;
    let boundary = i.u8s()?;
    let hotspots = i.f32s()?.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let fnn = i.u64()? as usize;
    let era_myr_film = i.f64()?;
    let frames_k = i.u64()? as usize;
    let mut frames = Vec::new();
    for _ in 0..frames_k.min(1000) {
        frames.push(Arc::new(Frame { height_m: i.i16s()?, plate: i.u16s()? }));
    }
    let turns_k = i.u64()? as usize;
    let mut turns = Vec::new();
    for _ in 0..turns_k.min(1000) {
        let alive = i.u8s()?;
        let spins = i.f32s()?;
        let pairs = |v: Vec<u16>| v.chunks_exact(2).map(|c| (c[0], c[1])).collect::<Vec<_>>();
        let (from, to) = (pairs(i.u16s()?), pairs(i.u16s()?));
        if spins.len() != 3 * alive.iter().filter(|&&a| a == 1).count() {
            return None;
        }
        let mut each = spins.chunks_exact(3);
        let spin = alive.iter().map(|&a| if a == 1 { each.next().map(|c| [c[0], c[1], c[2]]) } else { None }).collect();
        turns.push(Turn { spin, from, to });
    }
    let ln = i.u64()? as usize;
    let bits = i.u8s()?.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap_or([0; 8]))).collect();
    let home = match i.u64()? {
        1 => Some((i.f64()?, i.f64()?)),
        _ => None,
    };
    let eras = i.u64()? as usize;
    let era_myr = i.f64()?;
    let k = points(n);
    let ok = n >= 2
        && [ground_m.len(), top_m.len(), water.len(), rock.len(), rock_era.len(), koppen.len(), ice.len(), grounds.len()].iter().all(|&l| l == k)
        && [plate.len(), age_myr.len(), kind.len(), boundary.len()].iter().all(|&l| l == 6 * pn * pn)
        && climate.len() == 6 * climate_n * climate_n
        && frames.len() == frames_k
        && turns.len() == turns_k
        && turns_k == frames_k.saturating_sub(1)
        && frames.iter().all(|f| f.height_m.len() == 6 * fnn * fnn && f.plate.len() == 6 * fnn * fnn);
    if !ok {
        return None;
    }
    Some(Globe {
        seed,
        radius_km,
        n,
        ground_m,
        top_m,
        water,
        rock,
        rock_era,
        koppen,
        climate_n,
        climate,
        ice,
        grounds,
        rivers,
        plates: Plates { n: pn, plate, age_myr, kind, boundary, hotspots },
        film: Film { n: fnn, era_myr: era_myr_film, per_era: 1, total: frames_k, frames, turns },
        land: LandBits { n: ln, bits },
        home,
        eras,
        era_myr,
    })
}

/// Keep a globe on disk, written beside and moved into place so that a
/// globe cut short by a crash is never read; then prune the folder to the
/// last `GLOBES_KEPT` seen.
pub fn keep(file: &Path, g: &Globe) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = file.with_extension("globe-part");
    std::fs::write(&part, to_bytes(g))?;
    std::fs::rename(&part, file)?;
    if let Some(dir) = file.parent() {
        prune(dir, GLOBES_KEPT);
    }
    Ok(())
}

/// A kept globe, marked as seen now so that pruning keeps it.
pub fn read(file: &Path) -> Option<Globe> {
    let g = from_bytes(&std::fs::read(file).ok()?)?;
    if let Ok(f) = std::fs::File::options().append(true).open(file) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
    Some(g)
}

/// Keep the `n` globes in `dir` last made or seen and delete the rest.
pub fn prune(dir: &Path, n: usize) -> usize {
    let Ok(list) = std::fs::read_dir(dir) else { return 0 };
    let mut kept: Vec<(std::time::SystemTime, PathBuf)> = list
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "globe"))
        .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
        .collect();
    kept.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    kept.iter().skip(n).filter(|(_, p)| std::fs::remove_file(p).is_ok()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kept globe is made by this file, the globe crate and matter's crust
    /// alone, so that its name's two keys (`path`) cover all its making (the
    /// planet's key holds the globe crate and the crust, `globeland::maker`):
    /// the file reaches nothing else of the view (`crate::`) nor of the core,
    /// and no method of the view's is written on its types elsewhere.
    #[test]
    fn a_kept_globe_is_made_by_this_file_alone() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/globe.rs")).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap();
        let code: String = code.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        assert!(!code.contains("crate::") && !code.contains("super::"), "globe.rs reaches the view outside itself, which the globe's key does not read");
        assert!(!code.contains("isostate_core"), "globe.rs reaches the core, which neither key reads");
        for (i, use_line) in code.lines().filter(|l| l.starts_with("use isostate_matter")).enumerate() {
            assert!(use_line == "use isostate_matter::crust;" && i == 0, "globe.rs reaches matter beyond its crust, which the planet's key holds: {use_line}");
        }
        for other in ["lib.rs", "layers.rs", "mesh.rs", "shots.rs", "ui.rs", "main.rs"] {
            let t = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(other)).unwrap_or_default();
            for ty in ["Globe", "Film"] {
                assert!(!t.contains(&format!("impl {ty} {{")) && !t.contains(&format!("for {ty} {{")), "{other} writes methods of {ty}, which the globe's key does not read");
            }
        }
        let p = path(std::path::Path::new("planets"), "planet-7-0011223344556677");
        assert_eq!(p.file_name().unwrap().to_string_lossy(), format!("planet-7-0011223344556677-{VIEW_KEY}.globe"));
        assert_eq!(VIEW_KEY.len(), 16);
    }

    #[test]
    fn a_point_is_found_on_its_own_face_at_its_own_place() {
        let n = 16;
        for f in 0..6 {
            for (i, j) in [(0, 0), (3, 7), (8, 8), (15, 2)] {
                let p = vertex(n, f, i, j);
                let (g, x, y) = face_of(n, p);
                // (a point on an edge may be told to the face beside it)
                if i > 0 && j > 0 {
                    assert_eq!(g, f, "face of ({f}, {i}, {j})");
                    assert!((x - i as f64).abs() < 1e-9 && (y - j as f64).abs() < 1e-9, "({f}, {i}, {j}) read back at ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn a_globe_reads_back_as_it_was_kept_and_a_cut_one_is_refused() {
        let n = 4;
        let k = points(n);
        let g = Globe {
            seed: 7,
            radius_km: 350.0,
            n,
            ground_m: (0..k).map(|x| x as i16 - 50).collect(),
            top_m: (0..k).map(|x| x as i16).collect(),
            water: vec![LAND; k],
            rock: vec![3; k],
            rock_era: vec![1; k],
            koppen: vec![13; k],
            climate_n: 2,
            climate: vec![14; 24],
            ice: vec![0; k],
            grounds: vec![[1, 2, 3, 4, 5, 6]; k],
            rivers: vec![River { a: [1.0, 0.0, 0.0], b: [0.0, 1.0, 0.0], q: 12.5 }],
            plates: Plates { n: 2, plate: vec![1; 24], age_myr: vec![30; 24], kind: vec![0; 24], boundary: vec![0; 24], hotspots: vec![[0.0, 0.0, 1.0]] },
            film: Film {
                n: 2,
                era_myr: 50.0,
                per_era: 1,
                total: 3,
                frames: vec![Arc::new(Frame { height_m: vec![-3; 24], plate: vec![2; 24] }); 3],
                turns: vec![Turn { spin: vec![Some([0.1, 0.0, -0.2]), None, Some([0.0, 0.3, 0.0])], from: vec![(0, 2)], to: vec![(2, 1)] }; 2],
            },
            land: LandBits { n: 3, bits: vec![0b1011; 1] },
            home: Some((12.5, -40.0)),
            eras: 2,
            era_myr: 50.0,
        };
        let b = to_bytes(&g);
        assert_eq!(from_bytes(&b), Some(g));
        assert_eq!(from_bytes(&b[..b.len() - 3]), None);
        let mut wrong = b.clone();
        wrong[8] ^= 1;
        assert_eq!(from_bytes(&wrong), None);
    }
}
