//! The land's numbers and its fine grid (docs/rules/land.md): what the core
//! lays over a piece of a planet (globeland.rs) before it draws the water on
//! it (`landwater.rs`) and reduces it all to the `World` the economy runs on
//! (`landcells.rs`).
//!
//! It holds the land's numbers (`LandParams`), the fine grid (`Grid`, a cell's
//! side cut into `fine` nodes, the planet's), the noise the rivers and fields
//! are grained with, the rocks' names, and the planet's water ways as the core
//! reads them (`Routing`). Every random draw comes from stream 11
//! (`rng::land_stream`).
//!
//! (Until 17 December 2026 this file also made an island of its own from a
//! plan and an eroder, the game's land until 0.3.0 and the tests' frozen
//! island after it. The tests stand on a frozen piece of a planet now,
//! `params::test_land`, and the island maker is gone.)

use serde::{Deserialize, Serialize};

use crate::rng::{Rng, random};

/// A cell is 2 km square, as everywhere else.
pub const CELL_M: f64 = 2000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LandParams {
    /// Mean flow, cubic metres a second, from which a cell counts as having a river...
    pub river_flow: f64,
    /// ...and from which boats use it, where it falls less than `nav_slope`.
    pub nav_flow: f64,
    pub nav_slope: f64,
    /// Smallest stream kept as a line for drawing, cubic metres a second.
    pub stream_flow: f64,
    /// Steps of meander migration given to the lowland reaches.
    pub meander_steps: usize,
    /// The tightest bend the migration lets stand, as a radius in widths of
    /// the river as drawn (`river_width`): a point on a tighter bend is moved
    /// towards the chord across it. 0 lets bends grow as tight as they will.
    pub bend_radius: f64,
    /// Two parts of a course that come within this many widths of each other
    /// meet, and the loop between them is cut off.
    pub neck: f64,
    /// Height in metres that counts as 1 in the world's `h`.
    pub h_ref: f64,
    // the island's settings (island.rs, docs/rules/land.md, "The island's
    // settings"): dials laid over the numbers above, each 1 as the land comes,
    // and written to a run's parameters only when they are not
    /// How freely the rivers wander: the meander steps (`meander_steps`) are
    /// taken this many times over. The game's is 0 (`game`): every river runs
    /// on the course the planet's water wore, smoothed and with no bend
    /// tighter than `bend_radius`, and none of the core's own meanders are
    /// laid on it. 1 (as `Default` has it, and so as a game's rules written
    /// before 19 December 2026 read back) is the core's meanders, which those
    /// games keep: the migration in `landwater::meander` is theirs alone, and
    /// goes once their saves no longer open.
    #[serde(skip_serializing_if = "is_one")]
    pub wander: f64,
    /// How rich the ground is in each of its five riches.
    #[serde(skip_serializing_if = "Riches::plain")]
    pub riches: Riches,
    /// The planet the land is a piece of, and where (globeland.rs,
    /// docs/rules/land.md); as `Default` has it, the planet as it was before
    /// the lowland (`GlobeParams::model` 1), and then not written.
    #[serde(skip_serializing_if = "crate::globeland::GlobeParams::plain")]
    pub globe: crate::globeland::GlobeParams,
}

/// The land is made once, as the run begins: the whole rule is fixed then. It
/// has no switch: there is one land (its switches, `land.enabled` and
/// `land.globe.enabled`, went with the island maker on 17 December 2026).
impl crate::params::Rule for LandParams {
    const SWITCH: Option<&'static str> = None;
    const AT_START: crate::params::AtStart = crate::params::AtStart::Whole;
}

/// How rich the island is in what is dug and cut, each a factor on its field
/// as the land makes it: 1 as it comes, less where it is scarce, more where it
/// is plentiful. Coal and ore are raised or lowered before the least seam or
/// body worth counting is cut off (0.18 and 0.15), so plentiful coal is more
/// coalfield as well as richer; every field still lies in 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Riches {
    pub coal: f64,
    pub ore: f64,
    pub stone: f64,
    pub clay: f64,
    pub woods: f64,
}

impl Default for Riches {
    fn default() -> Riches {
        Riches { coal: 1.0, ore: 1.0, stone: 1.0, clay: 1.0, woods: 1.0 }
    }
}

impl Riches {
    /// Every one as the land makes it.
    pub fn plain(&self) -> bool {
        *self == Riches::default()
    }
}

fn is_one(v: &f64) -> bool {
    *v == 1.0
}

impl Default for LandParams {
    fn default() -> LandParams {
        LandParams {
            river_flow: 5.0,
            nav_flow: 12.0,
            nav_slope: 0.0015,
            stream_flow: 0.3,
            meander_steps: 260,
            bend_radius: 3.0,
            neck: 2.5,
            h_ref: 1500.0,
            wander: 1.0,
            riches: Riches::default(),
            globe: Default::default(),
        }
    }
}

impl LandParams {
    /// The game's land: since stage 5c2 a piece of a globe
    /// (`globeland::GlobeParams::game`; docs/rules/land.md), laid
    /// on a map of `globeland::GLOBE_W` by `GLOBE_H` cells (120 by 168), which `default_params` sets beside it.
    pub fn game() -> LandParams {
        LandParams { globe: crate::globeland::GlobeParams::game(), wander: 0.0, ..LandParams::default() }
    }

    /// The steps of meander migration, with the island's setting `wander` laid
    /// on them (at 1 they are `meander_steps`).
    pub fn meander_count(&self) -> usize {
        (self.meander_steps as f64 * self.wander.max(0.0)).round() as usize
    }
}

// ---------------------------------------------------------------- small tools

pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn hash(ix: i64, iy: i64, seed: u64) -> u64 {
    let mut h = seed ^ (ix as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (iy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 32;
    h = h.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h ^= h >> 32;
    h = h.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h ^ (h >> 32)
}

/// A number in [0, 1) that belongs to a lattice point.
pub fn hash01(ix: i64, iy: i64, seed: u64) -> f64 {
    (hash(ix, iy, seed) >> 11) as f64 / (1u64 << 53) as f64
}

/// Gradient noise, about -1 to 1, smooth, with a lattice of spacing 1.
pub fn perlin(x: f64, y: f64, seed: u64) -> f64 {
    const G: [(f64, f64); 8] = [
        (1.0, 0.0),
        (0.7071067811865476, 0.7071067811865476),
        (0.0, 1.0),
        (-0.7071067811865476, 0.7071067811865476),
        (-1.0, 0.0),
        (-0.7071067811865476, -0.7071067811865476),
        (0.0, -1.0),
        (0.7071067811865476, -0.7071067811865476),
    ];
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (ix, iy) = (x0 as i64, y0 as i64);
    let corner = |dx: i64, dy: i64| {
        let g = G[(hash(ix + dx, iy + dy, seed) >> 20) as usize & 7];
        g.0 * (fx - dx as f64) + g.1 * (fy - dy as f64)
    };
    let u = fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0);
    let v = fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0);
    let a = mix(corner(0, 0), corner(1, 0), u);
    let b = mix(corner(0, 1), corner(1, 1), u);
    1.5 * mix(a, b, v)
}

/// Octaves of `perlin`, each of half the wavelength and `pers` the weight; 0 to 1.
pub fn fbm01(x: f64, y: f64, seed: u64, octaves: u32, pers: f64) -> f64 {
    let (mut amp, mut tot, mut f, mut s) = (1.0, 0.0, 1.0, 0.0);
    for o in 0..octaves {
        s += amp * perlin(x * f, y * f, seed.wrapping_add(o as u64 * 7919));
        tot += amp;
        amp *= pers;
        f *= 2.0;
    }
    (0.5 + 0.5 * s / tot).clamp(0.0, 1.0)
}

/// A grid of nodes over the map, `k` to a cell's side. Node (i, j) has its
/// centre at ((i + 0.5) / k, (j + 0.5) / k) in cell units, so cell (x, y) holds
/// the nodes with i in x*k .. x*k + k and j likewise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub k: usize,
}

/// The eight neighbours as (dx, dy, distance in node spacings).
pub const N8: [(isize, isize, f64); 8] = [
    (-1, -1, std::f64::consts::SQRT_2),
    (0, -1, 1.0),
    (1, -1, std::f64::consts::SQRT_2),
    (-1, 0, 1.0),
    (1, 0, 1.0),
    (-1, 1, std::f64::consts::SQRT_2),
    (0, 1, 1.0),
    (1, 1, std::f64::consts::SQRT_2),
];

impl Grid {
    pub fn n(&self) -> usize {
        self.w * self.h
    }
    /// Node spacing in metres.
    pub fn dx(&self) -> f64 {
        CELL_M / self.k as f64
    }
    /// Metres from node `a` to its neighbour `b`: one node spacing straight
    /// across, 1.41 of one on the diagonal, as the erosion counts it. A fall
    /// over a step is read as a slope only over this.
    pub fn step_m(&self, a: usize, b: usize) -> f64 {
        if a % self.w != b % self.w && a / self.w != b / self.w { self.dx() * std::f64::consts::SQRT_2 } else { self.dx() }
    }
    /// A node's centre in cell units.
    pub fn xy(&self, n: usize) -> (f64, f64) {
        (((n % self.w) as f64 + 0.5) / self.k as f64, ((n / self.w) as f64 + 0.5) / self.k as f64)
    }
    /// Index offsets of the eight neighbours, in `N8` order.
    pub fn offsets(&self) -> [isize; 8] {
        let w = self.w as isize;
        [-w - 1, -w, -w + 1, -1, 1, w - 1, w, w + 1]
    }
    /// The cell a node lies in.
    pub fn cell(&self, n: usize) -> usize {
        (n / self.w / self.k) * (self.w / self.k) + (n % self.w) / self.k
    }
}

/// Bilinear sample of a node field at a point in cell units.
pub fn sample(field: &[f64], g: Grid, x: f64, y: f64) -> f64 {
    let fx = (x * g.k as f64 - 0.5).clamp(0.0, (g.w - 1) as f64);
    let fy = (y * g.k as f64 - 0.5).clamp(0.0, (g.h - 1) as f64);
    let (i, j) = ((fx as usize).min(g.w - 2), (fy as usize).min(g.h - 2));
    let (u, v) = (fx - i as f64, fy - j as f64);
    let n = j * g.w + i;
    mix(mix(field[n], field[n + 1], u), mix(field[n + g.w], field[n + g.w + 1], u), v)
}

// ---------------------------------------------------------------- the plan

/// What the core draws from a seed over a planet's region: the noise its
/// rivers and fields are grained with, and the wind.
#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    pub W: usize,
    pub H: usize,
    pub seeds: [u64; 12],
    /// The way the prevailing wind blows, a unit vector in (x, y).
    pub wind: (f64, f64),
}

/// Rock at the surface, as `Relief::rock` names it.
pub const ROCK_BASEMENT: u8 = 0;
pub const ROCK_CAP: u8 = 1;
pub const ROCK_SOFT: u8 = 2;
pub const ROCK_BAND: u8 = 3;
pub const ROCK_VALE: u8 = 4;
pub const ROCK_COAL: u8 = 5;
pub const ROCK_ALLUVIUM: u8 = 6;
pub const ROCK_NAMES: [&str; 7] = ["basement", "cap", "soft", "band", "vale", "coal measures", "alluvium"];

/// A seed drawn from the land's stream.
pub(crate) fn seed_of(rng: &mut Rng) -> u64 {
    (random(rng) * (1u64 << 53) as f64) as u64
}

// ---------------------------------------------------------------- erosion

/// Water running off a surface: where each node drains, in what order, and how
/// much land drains through it.
#[derive(Clone, Debug, Default)]
pub struct Routing {
    /// The surface with its hollows filled to their spill points, plus a hair of
    /// slope so that every node has somewhere lower to drain to.
    pub fill: Vec<f64>,
    /// The node each land node drains to.
    pub rcv: Vec<u32>,
    /// Land nodes, each after the node it drains to (the sea's edge first).
    pub order: Vec<u32>,
    /// Nodes draining through each node, itself included.
    pub area: Vec<f64>,
}

impl Routing {
    /// A routing made elsewhere: the globe's, laid flat by the planet (globeland.rs).
    pub fn given(fill: Vec<f64>, rcv: Vec<u32>, order: Vec<u32>, area: Vec<f64>) -> Routing {
        Routing { fill, rcv, order, area }
    }

    /// FOR THE TESTS: steepest descent over a surface with no hollows, each
    /// land node draining to the neighbour it falls to most steeply (the sea's
    /// nodes and the rim to themselves).
    #[cfg(test)]
    pub(crate) fn steepest(g: Grid, z: &[f64], sea: &[bool]) -> Routing {
        let n = g.n();
        let mut rcv: Vec<u32> = (0..n as u32).collect();
        for c in 0..n {
            let (i, j) = ((c % g.w) as isize, (c / g.w) as isize);
            if sea[c] || i == 0 || j == 0 || i + 1 == g.w as isize || j + 1 == g.h as isize {
                continue;
            }
            let mut best = 0.0;
            for (di, dj, d) in N8 {
                let nb = ((j + dj) as usize) * g.w + (i + di) as usize;
                let fall = (z[c] - z[nb]) / d;
                if fall > best {
                    (best, rcv[c]) = (fall, nb as u32);
                }
            }
        }
        let mut order: Vec<u32> = (0..n as u32).filter(|&c| !sea[c as usize]).collect();
        order.sort_by(|&a, &b| z[a as usize].total_cmp(&z[b as usize]));
        let mut area = vec![1.0; n];
        for &c in order.iter().rev() {
            let r = rcv[c as usize] as usize;
            if r != c as usize {
                area[r] += area[c as usize];
            }
        }
        Routing { fill: z.to_vec(), rcv, order, area }
    }
}

/// The ground under the water: `landwater` and `landcells` take it from here.
#[derive(Clone, Debug, Default)]
pub struct Relief {
    /// River-laid sediment at the surface, metres.
    pub sed: Vec<f64>,
    /// Rock at the surface (`ROCK_*`).
    pub rock: Vec<u8>,
}
