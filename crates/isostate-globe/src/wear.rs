//! Stage 4a: water and wear. The plates' land, sampled up from their grid to
//! 500 m, is worn by the rain that stage 2's climate gives it, and its water
//! is found: where every cell's water goes, how much, its lakes and salt lakes.
//!
//! - **Coarse to fine.** The land is worn longest on the plates' own grid,
//!   then sampled up to a middle grid and worn less, then sampled up to the
//!   finest and worn least. Detail added at each step is noise shaped by the
//!   rock and the relief, so that the rivers have something to work on, and
//!   it never makes a hollow of its own.
//! - **The law.** Stream power, dz/dt = U - K k(rock) Q^m S, solved implicitly
//!   from the sea upwards along the drainage, one pass a step (Braun and
//!   Willett, 2013), as `isostate-core`'s `landform.rs` does it for the island;
//!   a river drops load where it runs slack (the upstream load's term of Yuan
//!   and others, 2019, taken from the step before), lakes catch all that
//!   reaches them, the sea's first cell some; steep ground slides back to a
//!   slope it can stand at, and soil creeps on the hillsides.
//! - **Discharge from the climate,** not from area: each cell gives the rain
//!   of each month less Thornthwaite's evaporation, summed over the months that
//!   give any. Rivers swell in monsoon lands and carry little out of deserts.
//! - **Uplift from the past.** Ground that the last three eras thickened (the
//!   crust added, `Era::gain_qkm`) rises while it is worn, the last era's most;
//!   old shields do not rise.
//! - **Erodibility from the rock,** read at the depth the surface has worn to,
//!   in the columns of stage 3 read smoothly across cells (`Strat`).
//! - **Lakes.** Hollows are found by a priority flood from the sea over the
//!   cube-sphere's graph (Barnes and others, 2014). A hollow whose inflow beats
//!   its evaporation fills to its rim and spills at its one outlet, the lowest
//!   point of the rim; otherwise it is a closed lake below its rim, at the
//!   level where its evaporation meets what flows in: a salt lake, or a dry
//!   playa if too little comes to keep any water.
//!
//! - **Rivers that wander** (stage 4c): each cell's way down is drawn among
//!   its lower neighbours by their slopes, by a hash of the cell and the
//!   seed (`Wear::wander`), so that rivers on an even slope gather into a
//!   tree rather than run side by side in straight rows.
//!
//! Every loop over cells that is parallel works out each cell from the state
//! before it, and the flood and the passes along the drainage run in one
//! order, so the same planet comes out in any number of threads.

/// The land shown as it is worn: read from the wear, and no part of the planet's key
/// (the core's `globeland/maker.rs`, `WATCHING`).
pub mod shown;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::time::Instant;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::m;
use crate::climate::{self, Climate, thornthwaite};
use crate::grid::{Grid, V3};
use crate::ice;
use crate::noise::{fbm, stream};
use crate::plates::{Kind, Planet, What};
use crate::rock::{Layer, Rich, Rock};

/// No cell.
pub const NONE: u32 = u32::MAX;

/// Seconds in a year.
const YEAR_S: f64 = 365.25 * 86400.0;

/// The settings of the wear.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Wear {
    /// The middle and the finest grid, cells along a face's side (the first
    /// is the plates' own, `Settings::n`). A grid no finer than the one
    /// before it is left out. 1,100 is cells of 0.46 km at 350 km.
    pub n_mid: usize,
    pub n_fine: usize,
    /// Steps and millions of years of wear on each grid.
    pub steps_coarse: usize,
    pub steps_mid: usize,
    pub steps_fine: usize,
    pub myr_coarse: f64,
    pub myr_mid: f64,
    pub myr_fine: f64,
    /// Stream power: metres a Myr a river with 1 m³/s cuts on a slope of 1 in
    /// rock of erodibility 1; the exponent of the discharge.
    pub k: f64,
    pub m: f64,
    /// Uplift, metres a Myr for each km of crust the last era added (half that
    /// for the era before, a quarter for the one before that), at most
    /// `uplift_max`.
    pub uplift: f64,
    pub uplift_max: f64,
    /// Ground a rift stretched in the last era sinks this many metres a Myr
    /// (half for the era before): the floors of rift valleys, where lakes lie.
    pub subside: f64,
    /// The span, millions of years, that the uplift and the rifts' sinking
    /// are spread over whatever the time the rivers work: their rates are
    /// scaled by this over the wear's own years, so that rivers working
    /// longer wear land lifted no higher (16, the wear's years at the default).
    pub lift_myr: f64,
    /// How much of the load a river carries it drops where it runs slack: the
    /// mean depth worn off upstream, times this.
    pub deposit: f64,
    /// Soil creep on the hillsides, m² a year.
    pub creep: f64,
    /// The steepest slope ground stands at; steeper slides back.
    pub max_slope: f64,
    /// The detail added when the land is sampled up: noise of this share of
    /// the local relief of the coarser grid.
    pub rough: f64,
    /// A hollow shallower than this is not a lake, m: it is filled as a flat.
    pub lake_min_m: f64,
    /// Discharge from which a stream counts as a river, m³/s.
    pub river_q: f64,
    /// Hydraulic geometry: a river's width, m, is `width_a` Q^`width_b`, its
    /// depth `depth_c` Q^`depth_f` (Leopold and Maddock's exponents).
    pub width_a: f64,
    pub width_b: f64,
    pub depth_c: f64,
    pub depth_f: f64,
    /// How much the water wanders (stage 4c): each cell's way down is drawn
    /// among its lower neighbours, each weighed by its slope to the power
    /// 1 / `wander`, by a hash of the cell and the seed. 0 takes the steepest
    /// of the eight ways, as stages 4a and 4b did; 1 weighs them by their
    /// slope (Fairfield and Leymarie, 1991); higher, more evenly.
    pub wander: f64,
    /// A delta's front (`front`), off as the game comes. Off, a river's load
    /// that reaches the sea fills the sea's first cell to 1 m below the sea
    /// and the rest is dropped, and what the waves cut is dropped too. On, the
    /// load builds the sea floor up to the river's flood height above the
    /// sea, nearest the mouth first, with a front sloping down from it at
    /// `front_deg`, down to where it meets the sea floor (its foot); the
    /// waves' cut builds a terrace 2 m under the sea in front of its coast
    /// the same way. What reaches the ocean floor deeper than the ice age's
    /// fall of the sea (`Sky::glacial_sea_m`, where the shelves end) passes to
    /// the deep, booked and not laid. Written into a planet's settings only
    /// when on, so that a kept planet's name is the same as before it was a
    /// setting.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub delta: bool,
    /// The angle the front stands at, degrees: 3, the continental slope's
    /// mean (1 to 10). Written only when not 3.
    #[serde(skip_serializing_if = "today::front_deg")]
    pub front_deg: f64,
}

/// Settings added after planets were kept by name, at the value each had
/// before it was a setting (as `Settings`'s own).
mod today {
    pub const FRONT_DEG: f64 = 3.0;

    pub fn front_deg(v: &f64) -> bool {
        *v == FRONT_DEG
    }
}

impl Default for Wear {
    fn default() -> Wear {
        Wear {
            n_mid: 512,
            n_fine: 1100,
            steps_coarse: 30,
            steps_mid: 12,
            steps_fine: 8,
            myr_coarse: 12.0,
            myr_mid: 3.0,
            myr_fine: 1.0,
            k: 2000.0,
            m: 0.5,
            uplift: 10.0,
            uplift_max: 120.0,
            subside: 30.0,
            lift_myr: 16.0,
            deposit: 1.0,
            creep: 0.01,
            max_slope: 0.7,
            rough: 0.25,
            lake_min_m: 1.0,
            river_q: 2.0,
            width_a: 4.0,
            width_b: 0.5,
            depth_c: 0.3,
            depth_f: 0.4,
            wander: 1.0,
            delta: false,
            front_deg: today::FRONT_DEG,
        }
    }
}

impl Rock {
    /// How easily a river cuts it, against sandstone's 1.
    pub fn erodibility(self) -> f32 {
        use Rock::*;
        match self {
            Gneiss => 0.5,
            Granite => 0.4,
            Basalt => 0.7,
            Andesite => 0.8,
            Sandstone => 1.0,
            Shale => 2.0,
            Limestone => 0.9,
            Chalk => 1.5,
            CoalMeasures => 1.6,
            Evaporite => 3.0,
            RedBeds => 1.6,
            Tillite => 1.3,
            Slate => 0.8,
            Schist => 0.6,
            Marble => 0.6,
            Quartzite => 0.35,
            Alluvium => 2.5,
            Till => 1.5,
            Moraine => 2.0,
            Outwash => 2.5,
            Loess => 3.0,
        }
    }
}

/// The layers under a point, read smoothly across the columns round it.
#[derive(Clone, Copy)]
pub struct Stack {
    pub len: usize,
    /// Each layer's top, m below the plates' surface, the top layer first.
    pub top: [f32; 16],
    pub layer: [Layer; 16],
}

const BLANK_LAYER: Layer = Layer { thick_m: 0, rock: Rock::Gneiss, era: 0, fold: crate::rock::Fold::Flat, marks: 0, rich: [Rich::None; 2], amount: [0; 2] };

impl Stack {
    /// The index of the layer at a depth (the deepest if below them all).
    pub fn at(&self, depth_m: f32) -> Option<usize> {
        if self.len == 0 {
            return None;
        }
        let mut k = 0;
        while k + 1 < self.len && self.top[k + 1] <= depth_m {
            k += 1;
        }
        Some(k)
    }

    /// The most of a rich in any layer that reaches within `reach_m` below `depth_m`.
    pub fn within(&self, depth_m: f32, r: Rich, reach_m: f32) -> u8 {
        let Some(k0) = self.at(depth_m) else { return 0 };
        let mut best = 0;
        for k in k0..self.len {
            if self.top[k] >= depth_m + reach_m {
                break;
            }
            best = best.max(self.layer[k].holds(r));
        }
        best
    }

    /// The first layer holding any of a rich that `within` reads, from the
    /// same depth and reach: the depth of its top, m (`depth_m` where it is
    /// the layer at that depth), and whether it is that layer. None where no
    /// layer within reach holds any (prospecting's stage 1,
    /// docs/designs/prospecting.md).
    pub fn first(&self, depth_m: f32, r: Rich, reach_m: f32) -> Option<(f32, bool)> {
        let k0 = self.at(depth_m)?;
        for k in k0..self.len {
            if self.top[k] >= depth_m + reach_m {
                break;
            }
            if self.layer[k].holds(r) > 0 {
                return Some((self.top[k].max(depth_m), k == k0));
            }
        }
        None
    }
}

/// Stage 3's columns read smoothly: each layer of the nearest column has its
/// top at the weighted mean of the tops of the same era's layer (the same
/// one of that era, counted from the top) in the four columns round the
/// point, its own where a column has none of that era. So strata dip from
/// one column to the next and outcrop in bands, where stage 3's columns stood
/// as walls 2 km wide. The top layer starts at the surface. Which column
/// is the nearest is read at the point pushed aside by noise of half a
/// column's width, so that where two columns' stacks differ the line
/// between them wanders as a geological boundary does, not a cell's edge.
pub struct Strat<'a> {
    pub planet: &'a Planet,
    seed: u64,
}

impl<'a> Strat<'a> {
    pub fn new(planet: &'a Planet) -> Strat<'a> {
        Strat { planet, seed: stream(planet.seed, 10).seed() }
    }

    pub fn stack(&self, p: V3) -> Stack {
        let grid = &self.planet.grid;
        let cols = &self.planet.rock;
        let (cells, w) = grid.stencil(p);
        let ck = grid.cell_km();
        let rk = grid.radius_km;
        let jog = [fbm(p, rk, 2.0 * ck, self.seed, 2, 0.5), fbm(p, rk, 2.0 * ck, self.seed ^ 0x5A5A, 2, 0.5), fbm(p, rk, 2.0 * ck, self.seed ^ 0xA5A5_0000, 2, 0.5)];
        let a = 0.8 * ck / rk;
        let q = crate::grid::unit([p[0] + a * jog[0], p[1] + a * jog[1], p[2] + a * jog[2]]);
        let near_cell = grid.cell_of(q) as u32;
        let k_near = match cells.iter().position(|&c| c == near_cell) {
            Some(k) if w[k] > 0.0 => k,
            _ => {
                let mut k_near = 0;
                for k in 1..4 {
                    if w[k] > w[k_near] {
                        k_near = k;
                    }
                }
                k_near
            }
        };
        let near = cols.of(cells[k_near] as usize);
        let mut out = Stack { len: near.len().min(16), top: [0.0; 16], layer: [BLANK_LAYER; 16] };
        if out.len == 0 {
            return out;
        }
        // each column's layers from the top: era, which of that era, top depth
        let mut info = [[(0u8, 0u8, 0f32); 16]; 4];
        let mut lens = [0usize; 4];
        for k in 0..4 {
            if w[k] <= 0.0 && k != k_near {
                continue;
            }
            let col = cols.of(cells[k] as usize);
            let mut d = 0.0f32;
            for (i, l) in col.iter().rev().enumerate().take(16) {
                let ord = info[k][..i].iter().filter(|x| x.0 == l.era).count() as u8;
                info[k][i] = (l.era, ord, d);
                d += l.thick_m as f32;
            }
            lens[k] = col.len().min(16);
        }
        let wsum: f32 = w.iter().sum::<f32>().max(1e-6);
        for i in 0..out.len {
            let (era, ord, own) = info[k_near][i];
            let mut t = 0.0f32;
            for k in 0..4 {
                if w[k] <= 0.0 {
                    continue;
                }
                let li = &info[k][..lens[k]];
                let found = li.iter().find(|x| x.0 == era && x.1 == ord).or_else(|| li.iter().find(|x| x.0 == era));
                t += w[k] * found.map_or(own, |x| x.2);
            }
            let t = if i == 0 { 0.0 } else { (t / wsum).max(out.top[i - 1]) };
            out.top[i] = t;
            out.layer[i] = near[near.len() - 1 - i];
        }
        out
    }
}

/// A lake, or a hollow that would hold one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lake {
    /// Where it spills, or `NONE` for a closed lake.
    pub outlet: u32,
    /// Its water's surface, m against the sea; for a closed lake below its rim.
    pub level_m: f64,
    /// The lowest point of its rim, m: where it would spill.
    pub rim_m: f64,
    /// Area under water, km².
    pub area_km2: f64,
    /// What flows in (rivers and the rain on its hollow), and out, m³/s.
    pub inflow: f64,
    pub outflow: f64,
    /// A closed lake with water in it: salt.
    pub salt: bool,
    /// A closed hollow too dry to hold any water: a playa.
    pub playa: bool,
}

/// Where the water goes over a surface.
#[derive(Clone, Debug, Default)]
pub struct Routing {
    /// The cell each land cell's water goes to: a land cell, a lake's cell or a
    /// sea cell; `NONE` for the sea and for a closed lake's cells, where it ends.
    pub rcv: Vec<u32>,
    /// Land cells (lakes' too), each after the cell its water goes to.
    pub order: Vec<u32>,
    /// Discharge, m³/s, and the area draining through each cell, km².
    pub q: Vec<f32>,
    pub area_km2: Vec<f32>,
    /// The water's surface, m: the lake's level in a lake, the ground elsewhere.
    pub surface: Vec<f64>,
    /// The lake a cell lies under, or `NONE`.
    pub lake: Vec<u32>,
    pub lakes: Vec<Lake>,
}

fn key(x: f64) -> u64 {
    let b = x.to_bits();
    if b >> 63 == 1 { !b } else { b | (1 << 63) }
}

/// The distance between two cells' middles, m.
fn dist_m(centre: &[[f32; 3]], a: usize, b: usize, radius_km: f64) -> f64 {
    let (p, q) = (centre[a], centre[b]);
    let d = [(p[0] - q[0]) as f64, (p[1] - q[1]) as f64, (p[2] - q[2]) as f64];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() * radius_km * 1000.0
}

/// A priority flood from the sea (Barnes and others, 2014): the filled surface,
/// each land cell's first receiver (the steepest way down the filled surface
/// among the cells already reached; inside a hollow only to the same hollow or
/// its outlet), the order cells were reached in, and the hollows: cells the
/// flood raised, each hollow with the cell it was entered from (its outlet).
pub(crate) struct Flood {
    pub(crate) fill: Vec<f64>,
    pub(crate) rcv: Vec<u32>,
    pub(crate) order: Vec<u32>,
    hollow: Vec<u32>,
    outlet: Vec<u32>,
}

/// The priority flood, for the ice (`ice::sheet`).
pub(crate) fn flood_of(grid: &Grid, centre: &[[f32; 3]], z: &[f64], sea: &[bool]) -> Flood {
    flood(grid, centre, z, sea, Wander::NONE)
}

/// How the water chooses its way down among a cell's lower neighbours
/// (stage 4c, `Wear::wander`): `amount` 0 takes the steepest; otherwise each
/// lower neighbour is weighed by its slope to the power 1 / `amount` and one
/// is drawn by a hash of the cell and `seed`, so that the planet is the same
/// every time and in any number of threads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wander {
    pub amount: f64,
    pub seed: u64,
}

impl Wander {
    pub const NONE: Wander = Wander { amount: 0.0, seed: 0 };

    /// A draw in [0, 1) for a cell.
    fn draw(self, c: usize) -> f64 {
        let mut z = self.seed ^ (c as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The way down for cell `c` among `ways` (each a slope and a cell, in
    /// the neighbours' order): the steepest, or one drawn by their slopes.
    fn choose(self, c: usize, ways: &[(f64, u32)]) -> u32 {
        let mut best = (0.0f64, NONE);
        for &(s, d) in ways {
            if s > best.0 {
                best = (s, d);
            }
        }
        if self.amount <= 0.0 || ways.len() < 2 || best.1 == NONE {
            return best.1;
        }
        let e = 1.0 / self.amount;
        let w = |s: f64| m::powf(s / best.0, e);
        let sum: f64 = ways.iter().map(|&(s, _)| w(s)).sum();
        let mut at = self.draw(c) * sum;
        for &(s, d) in ways {
            at -= w(s);
            if at < 0.0 {
                return d;
            }
        }
        best.1
    }
}

/// The rise the flood gives each cell it raises over the one it came from, m:
/// enough to order the cells, too little to see.
const EPS: f64 = 1e-4;

fn flood(grid: &Grid, centre: &[[f32; 3]], z: &[f64], sea: &[bool], wander: Wander) -> Flood {
    let n = z.len();
    let rk = grid.radius_km;
    let mut fill = z.to_vec();
    let mut state = vec![0u8; n];
    let mut rcv = vec![NONE; n];
    let mut hollow = vec![NONE; n];
    let mut outlet: Vec<u32> = Vec::new();
    let mut order: Vec<u32> = Vec::new();
    let mut heap: BinaryHeap<Reverse<(u64, u32)>> = BinaryHeap::new();
    let mut pit: VecDeque<u32> = VecDeque::new();
    for c in 0..n {
        if sea[c] {
            state[c] = 2;
            fill[c] = 0.0;
        }
    }
    for c in 0..n {
        if !sea[c] && grid.neighbours(c).all().iter().any(|&d| sea[d as usize]) {
            state[c] = 1;
            heap.push(Reverse((key(z[c]), c as u32)));
        }
    }
    loop {
        let c = if let Some(c) = pit.pop_front() {
            c as usize
        } else if let Some(Reverse((_, c))) = heap.pop() {
            c as usize
        } else {
            break;
        };
        state[c] = 2;
        order.push(c as u32);
        let nb = grid.neighbours(c);
        let h = hollow[c];
        let mut ways = [(0.0f64, NONE); 8];
        let mut nw = 0;
        for &d in nb.all() {
            let du = d as usize;
            if state[du] != 2 {
                continue;
            }
            if h != NONE && hollow[du] != h && d != outlet[h as usize] {
                continue;
            }
            let fd = if sea[du] { 0.0 } else { fill[du] };
            if fd >= fill[c] {
                continue;
            }
            ways[nw] = ((fill[c] - fd) / dist_m(centre, c, du, rk), d);
            nw += 1;
        }
        rcv[c] = wander.choose(c, &ways[..nw]);
        let lvl = fill[c] + EPS;
        // the cells this one floods all join its hollow, or one new hollow
        // with this cell as its outlet (two hollows spilling at one point
        // are one water)
        let mut h = h;
        for &d in nb.all() {
            let du = d as usize;
            if state[du] != 0 {
                continue;
            }
            state[du] = 1;
            if z[du] <= lvl {
                fill[du] = lvl;
                if h == NONE {
                    outlet.push(c as u32);
                    h = (outlet.len() - 1) as u32;
                }
                hollow[du] = h;
                pit.push_back(d);
            } else {
                fill[du] = z[du];
                heap.push(Reverse((key(z[du]), d)));
            }
        }
    }
    Flood { fill, rcv, order, hollow, outlet }
}

/// Where the water goes over the surface `z` (sea where `sea`), with each
/// cell giving `runoff` m³/s as land and losing `evap` m³/s as lake.
/// Each cell's way down is the steepest, or drawn among the lower ones
/// (`wander`, stage 4c).
pub fn route(grid: &Grid, centre: &[[f32; 3]], z: &[f64], sea: &[bool], runoff: &[f32], evap: &[f32], lake_min_m: f64, wander: Wander) -> Routing {
    let n = z.len();
    let rk = grid.radius_km;
    let fl = flood(grid, centre, z, sea, wander);
    let Flood { fill, rcv: rcv1, order: order1, mut hollow, outlet } = fl;
    let nh = outlet.len();
    // the hollows' cells, each hollow's lowest first; a hollow shallower than
    // lake_min_m is a flat, not a lake
    let mut count = vec![0u32; nh + 1];
    for c in 0..n {
        if hollow[c] != NONE {
            count[hollow[c] as usize + 1] += 1;
        }
    }
    for h in 0..nh {
        count[h + 1] += count[h];
    }
    let mut cells = vec![0u32; count[nh] as usize];
    {
        let mut at = count.clone();
        for c in 0..n {
            let h = hollow[c];
            if h != NONE {
                cells[at[h as usize] as usize] = c as u32;
                at[h as usize] += 1;
            }
        }
    }
    let mut deep = vec![false; nh];
    for h in 0..nh {
        let s = &mut cells[count[h] as usize..count[h + 1] as usize];
        s.sort_by(|&a, &b| z[a as usize].total_cmp(&z[b as usize]).then(a.cmp(&b)));
        let rim = z[outlet[h] as usize];
        deep[h] = s.first().is_some_and(|&c| rim - z[c as usize] >= lake_min_m);
    }
    for c in 0..n {
        let h = hollow[c];
        if h != NONE && !deep[h as usize] {
            hollow[c] = NONE;
        }
    }
    // each hollow's outlets, as a list from the cell
    let mut first = vec![NONE; n];
    let mut next = vec![NONE; nh];
    for h in (0..nh).rev() {
        if deep[h] {
            let o = outlet[h] as usize;
            next[h] = first[o];
            first[o] = h as u32;
        }
    }
    // the water's balance, hollow by hollow, from the top of the drainage down
    let mut lakes: Vec<Lake> = vec![Lake { outlet: NONE, level_m: 0.0, rim_m: 0.0, area_km2: 0.0, inflow: 0.0, outflow: 0.0, salt: false, playa: false }; nh];
    let mut q = vec![0.0f64; n];
    for c in 0..n {
        if !sea[c] && hollow[c] == NONE {
            q[c] = runoff[c] as f64;
        }
    }
    let mut inflow = vec![0.0f64; nh];
    let mut lake_cells = vec![0u32; nh];
    for &c in order1.iter().rev() {
        let c = c as usize;
        let h = hollow[c];
        if h != NONE {
            inflow[h as usize] += q[c];
            continue;
        }
        let mut hh = first[c];
        while hh != NONE {
            let hu = hh as usize;
            let s = &cells[count[hu] as usize..count[hu + 1] as usize];
            let rim = z[c];
            let evap_all: f64 = s.iter().map(|&x| evap[x as usize] as f64).sum();
            let land_all: f64 = s.iter().map(|&x| runoff[x as usize] as f64).sum();
            let ext = inflow[hu];
            let lk = &mut lakes[hu];
            lk.rim_m = rim;
            if ext - evap_all > 0.0 {
                lk.outlet = c as u32;
                lk.level_m = rim;
                lk.inflow = ext + land_all;
                lk.outflow = ext - evap_all;
                lake_cells[hu] = s.len() as u32;
                q[c] += lk.outflow;
            } else {
                // a closed lake: as it fills, each cell it takes stops giving
                // its runoff and starts losing its evaporation
                let mut bal = ext + land_all;
                lk.inflow = bal;
                let mut k = 0;
                for &x in s {
                    k += 1;
                    bal -= runoff[x as usize] as f64 + evap[x as usize] as f64;
                    if bal <= 0.0 {
                        break;
                    }
                }
                lk.level_m = z[s[k - 1] as usize];
                lk.playa = ext + land_all < (evap[s[0] as usize] as f64).max(0.0);
                lk.salt = !lk.playa;
                lake_cells[hu] = if lk.playa { 0 } else { k as u32 };
            }
            hh = next[hu];
        }
        let r = rcv1[c];
        if r != NONE && !sea[r as usize] {
            q[r as usize] += q[c];
        }
    }
    // the cells under water, and the final receivers
    let mut lake = vec![NONE; n];
    let mut rcv = rcv1;
    for h in 0..nh {
        if !deep[h] {
            continue;
        }
        let s = &cells[count[h] as usize..count[h + 1] as usize];
        for &x in &s[..lake_cells[h] as usize] {
            lake[x as usize] = h as u32;
        }
    }
    let mut surface = fill;
    // a closed hollow's dry ground drains to its lake (or to its lowest cell,
    // a playa): a second flood inside the hollow, from the water up
    {
        let mut state = vec![0u8; n];
        let mut seed = vec![false; n];
        let mut heap: BinaryHeap<Reverse<(u64, u32)>> = BinaryHeap::new();
        for h in 0..nh {
            if !deep[h] || lakes[h].outlet != NONE {
                continue;
            }
            let s = &cells[count[h] as usize..count[h + 1] as usize];
            let wet = (lake_cells[h] as usize).max(1);
            for &x in &s[..wet] {
                let xu = x as usize;
                state[xu] = 1;
                seed[xu] = true;
                rcv[xu] = NONE;
                surface[xu] = lakes[h].level_m.max(z[xu]);
                heap.push(Reverse((key(surface[xu]), x)));
            }
        }
        while let Some(Reverse((_, c))) = heap.pop() {
            let c = c as usize;
            state[c] = 2;
            let h = hollow[c];
            let nb = grid.neighbours(c);
            if !seed[c] {
                let mut ways = [(0.0f64, NONE); 8];
                let mut nw = 0;
                for &d in nb.all() {
                    let du = d as usize;
                    if state[du] != 2 || hollow[du] != h || surface[du] >= surface[c] {
                        continue;
                    }
                    ways[nw] = ((surface[c] - surface[du]) / dist_m(centre, c, du, rk), d);
                    nw += 1;
                }
                rcv[c] = wander.choose(c, &ways[..nw]);
            }
            let lvl = surface[c] + EPS;
            for &d in nb.all() {
                let du = d as usize;
                if state[du] != 0 || hollow[du] != h {
                    continue;
                }
                state[du] = 1;
                surface[du] = z[du].max(lvl);
                heap.push(Reverse((key(surface[du]), d)));
            }
        }
    }
    for h in 0..nh {
        if deep[h] && lakes[h].outlet != NONE {
            let s = &cells[count[h] as usize..count[h + 1] as usize];
            for &x in s {
                surface[x as usize] = lakes[h].level_m;
            }
        }
    }
    // the order: each cell after the one its water goes to
    let mut nd = vec![0u32; n + 1];
    for c in 0..n {
        let r = rcv[c];
        if !sea[c] && r != NONE {
            nd[r as usize + 1] += 1;
        }
    }
    for c in 0..n {
        nd[c + 1] += nd[c];
    }
    let mut donors = vec![0u32; nd[n] as usize];
    {
        let mut at = nd.clone();
        for c in 0..n {
            let r = rcv[c];
            if !sea[c] && r != NONE {
                donors[at[r as usize] as usize] = c as u32;
                at[r as usize] += 1;
            }
        }
    }
    let mut order: Vec<u32> = Vec::with_capacity(order1.len());
    for c in 0..n {
        if sea[c] {
            continue;
        }
        let r = rcv[c];
        if r == NONE || sea[r as usize] {
            order.push(c as u32);
        }
    }
    let mut k = 0;
    while k < order.len() {
        let c = order[k] as usize;
        order.extend_from_slice(&donors[nd[c] as usize..nd[c + 1] as usize]);
        k += 1;
    }
    // the discharge and the area draining through each cell
    let mut qf = vec![0.0f64; n];
    let mut area = vec![0.0f64; n];
    for &c in &order {
        let c = c as usize;
        area[c] = grid.area_km2(c);
        qf[c] = if lake[c] != NONE { -(evap[c] as f64) } else { runoff[c] as f64 };
    }
    for &c in order.iter().rev() {
        let c = c as usize;
        let r = rcv[c];
        if r != NONE && !sea[r as usize] {
            qf[r as usize] += qf[c];
            area[r as usize] += area[c];
        }
    }
    // the lakes' areas
    for c in 0..n {
        if lake[c] != NONE {
            lakes[lake[c] as usize].area_km2 += grid.area_km2(c);
        }
    }
    // hollows that were flats keep no record: number the lakes afresh
    let mut renum = vec![NONE; nh];
    let mut kept = Vec::new();
    for h in 0..nh {
        if deep[h] {
            renum[h] = kept.len() as u32;
            kept.push(lakes[h]);
        }
    }
    for c in 0..n {
        if lake[c] != NONE {
            lake[c] = renum[lake[c] as usize];
        }
    }
    Routing {
        rcv,
        order,
        q: qf.iter().map(|&v| v.max(0.0) as f32).collect(),
        area_km2: area.iter().map(|&v| v as f32).collect(),
        surface,
        lake,
        lakes: kept,
    }
}

/// Each cell of a climate's grid: the water it gives as land (each month's
/// rain less Thornthwaite's evaporation, summed over the months that give
/// any) and the water it loses as a lake (the year's evaporation less its
/// rain, below nothing where the rain wins), both mm a year.
pub fn water_mm(clim: &Climate, tilt_deg: f64) -> (Vec<f32>, Vec<f32>) {
    let g = &clim.grid;
    let tilt = tilt_deg.to_radians();
    (0..g.cells())
        .into_par_iter()
        .map(|c| {
            let lat = m::asin(g.centre(c)[2].clamp(-1.0, 1.0));
            let mut t = [0f32; 12];
            let mut p = [0f32; 12];
            for m in 0..12 {
                t[m] = clim.temp_c[m][c];
                p[m] = clim.rain_mm[m][c];
            }
            let pet = thornthwaite(&t, lat, tilt);
            let (mut run, mut ev) = (0.0f64, 0.0f64);
            for m in 0..12 {
                run += (p[m] as f64 - pet[m]).max(0.0);
                ev += pet[m] - p[m] as f64;
            }
            (run as f32, ev as f32)
        })
        .unzip()
}

/// Each month's runoff from a place, mm, as a river carries it on: rain
/// less Thornthwaite's evaporation as `water_mm` takes it, but what falls in
/// the cold as snow lies until the warmth melts it, and the ground lets
/// the water out over the month after (a store emptying by e each month).
/// `t` and `p` are the months' mean temperature, °C, and rain, mm, January
/// first, at latitude `lat` (radians) on an axis tilted `tilt` (radians).
///
/// Snow: all of a month's rain below −2 °C, none above 2 °C, a share
/// between; it melts up to 100 mm for each degree over freezing. The year is
/// run twice so the store of snow and of water carried over settles; snow
/// that never melts (on an ice cap) gives nothing.
pub fn runoff_months(t: &[f32; 12], p: &[f32; 12], lat: f64, tilt: f64) -> [f32; 12] {
    const MELT_MM_PER_C: f64 = 100.0;
    let pet = thornthwaite(t, lat, tilt);
    let keep = m::exp(-1.0);
    let (mut snow, mut store) = (0.0f64, 0.0f64);
    let mut out = [0f32; 12];
    for _ in 0..2 {
        for m in 0..12 {
            let tm = t[m] as f64;
            let fall = (0.5 - tm / 4.0).clamp(0.0, 1.0);
            snow += fall * p[m] as f64;
            let melt = snow.min(MELT_MM_PER_C * tm.max(0.0));
            snow -= melt;
            let given = ((1.0 - fall) * p[m] as f64 + melt - pet[m]).max(0.0);
            store = keep * store + (1.0 - keep) * given;
            out[m] = store as f32;
        }
    }
    out
}

/// A year's twelve flows as shares of their mean (1 each month where there
/// is no flow).
pub fn shares(v: &[f64; 12]) -> [f32; 12] {
    let mean = v.iter().sum::<f64>() / 12.0;
    if mean > 0.0 { v.map(|x| (x / mean) as f32) } else { [1.0; 12] }
}

/// Each cell of the drainage's grid `grid`: the runoff month by month as a
/// river carries it on (`runoff_months` of the climate), m³/s, gathered
/// down the planet's drainage `wt`. For the flow's seasons, not its amount:
/// a lake neither loses water nor evens out the months here.
pub fn flow_months(clim: &Climate, tilt_deg: f64, grid: &Grid, sea: &[bool], wt: &Routing) -> Vec<[f64; 12]> {
    let cg = &clim.grid;
    let tilt = tilt_deg.to_radians();
    let mm: Vec<[f32; 12]> = (0..cg.cells())
        .into_par_iter()
        .map(|c| {
            let lat = m::asin(cg.centre(c)[2].clamp(-1.0, 1.0));
            let t: [f32; 12] = std::array::from_fn(|m| clim.temp_c[m][c]);
            let p: [f32; 12] = std::array::from_fn(|m| clim.rain_mm[m][c]);
            runoff_months(&t, &p, lat, tilt)
        })
        .collect();
    let by_month: Vec<Vec<f32>> = (0..12).map(|m| read(cg, &mm.iter().map(|v| v[m]).collect::<Vec<f32>>(), grid)).collect();
    let mut q: Vec<[f64; 12]> = (0..grid.cells())
        .map(|c| {
            let a = grid.area_km2(c) * 1e3 / (YEAR_S / 12.0);
            if sea[c] { [0.0; 12] } else { std::array::from_fn(|m| by_month[m][c] as f64 * a) }
        })
        .collect();
    for &c in wt.order.iter().rev() {
        let r = wt.rcv[c as usize];
        if r != NONE && !sea[r as usize] {
            let v = q[c as usize];
            for (a, b) in q[r as usize].iter_mut().zip(v) {
                *a += b;
            }
        }
    }
    q
}

/// The land on one grid while it is worn.
struct Level {
    grid: Grid,
    centre: Vec<[f32; 3]>,
    z: Vec<f64>,
    sea: Vec<bool>,
    /// Rock worn away, m, and alluvium laid on it, m.
    ero: Vec<f32>,
    sed: Vec<f32>,
    /// Uplift, m a Myr.
    up: Vec<f32>,
    /// m³/s each cell gives as land, and loses as lake.
    runoff: Vec<f32>,
    evap: Vec<f32>,
    /// The load that reached each cell in the step before, m³.
    load: Vec<f64>,
    /// The loose cover (`sed` m of it): its top rock (`Rock as u8`), how
    /// thick that is, m, and the rock of the cover under it (stage 4b; all
    /// alluvium when there is no ice).
    kind: Vec<u8>,
    top: Vec<f32>,
    below: Vec<u8>,
    /// Stage 4b, empty with the ice off: the ice's thickness in the step
    /// just worn, m; the rock it has carved in all, m; whether it ever lay
    /// here; and the last glacial phase's ice at its furthest, m, and its sea.
    ice: Vec<f32>,
    carved: Vec<f32>,
    ever: Vec<bool>,
    gice: Vec<f32>,
    gsea: Vec<bool>,
    /// Deep time (`deep`), empty otherwise: the load each river brought to
    /// the sea in the step, m³, by the sea cell it reached, for laying on the
    /// shelf rather than in the sea's first cell alone; and, for the books,
    /// the load blown off dry basins or carried over a full lake's rim, m³.
    lost: Vec<f64>,
    dust: f64,
    /// Deep time, part B (`Deep::spill`): full lakes pass on what they cannot
    /// hold; and what they passed on, m³.
    spill: bool,
    spilt: f64,
    /// With the spill: the dust blown off dry basins and full closed lakes
    /// this step, m³, by the cell it rose from.
    blown: Vec<f64>,
    /// The 500 m wear with a delta's front (`Wear::delta`), empty otherwise:
    /// the cells over ocean floor; and how far below the sea of the moment
    /// such a cell is the deep, m: the ice age's fall of the sea, so that the
    /// deep begins where the shelves of the ice ages end.
    ocean: Vec<bool>,
    deep_m: f64,
    /// The 500 m wear's books, m³: what the rivers and the waves brought to
    /// the sea; what the front laid (with the delta off, what filled the
    /// sea's first cell), and of that what went into the loose cover; and
    /// what went to the deep or was dropped.
    to_sea: f64,
    front: f64,
    front_sed: f64,
    deep: f64,
}

impl Level {
    /// Takes a change of height into the books: a fall wears the loose cover
    /// first, its top rock first, and then the rock; a rise lays `kind`.
    fn book(&mut self, c: usize, change: f64, kind: Rock) {
        if change < 0.0 {
            let take = (self.sed[c] as f64).min(-change);
            self.sed[c] -= take as f32;
            self.ero[c] += (-change - take) as f32;
            self.top[c] -= take as f32;
            if self.top[c] <= 0.0 {
                self.kind[c] = self.below[c];
                self.top[c] = self.sed[c];
            }
        } else {
            self.lay(c, change, kind);
        }
    }

    /// Lays `m` metres of `kind` on the loose cover.
    fn lay(&mut self, c: usize, m: f64, kind: Rock) {
        self.sed[c] += m as f32;
        let k = kind as u8;
        if self.kind[c] == k || self.top[c] <= 0.0 {
            self.kind[c] = k;
            self.top[c] += m as f32;
        } else {
            self.below[c] = self.kind[c];
            self.kind[c] = k;
            self.top[c] = m as f32;
        }
    }

    /// The rock of the loose cover that shows, where more than a metre lies.
    fn cover(&self, c: usize) -> Option<Rock> {
        if self.sed[c] > 1.0 {
            Some(Rock::ALL[if self.top[c] >= 1.0 { self.kind[c] } else { self.below[c] } as usize])
        } else {
            None
        }
    }

    /// Load a dry basin or a full closed lake cannot hold, m³, blown off it:
    /// lost as dust, or with deep time's books (part B) kept where it rose,
    /// to be laid over the land about it (`blown`).
    fn blow(&mut self, c: usize, m3: f64) {
        if self.spill {
            self.blown[c] += m3;
        } else {
            self.dust += m3;
        }
    }

    fn iced(&self, c: usize) -> bool {
        self.ice.get(c).is_some_and(|&h| h > 0.0)
    }

    /// With the delta, whether a cell is the deep: under the sea, over the
    /// ocean floor, and deeper than `deep_m`.
    fn is_deep(&self, c: usize) -> bool {
        self.ocean.get(c).is_some_and(|&o| o) && self.sea[c] && self.z[c] < -self.deep_m
    }
}

/// The ice in one step of the wear, as the rivers see it (stage 4b).
struct Step<'a> {
    /// The ice's thickness on each cell, m.
    h: &'a [f32],
    /// What the ice carved on each cell this step and gives its meltwater, m³.
    debris: &'a [f64],
    /// Cells under the ice or downstream of it: their rivers lay outwash.
    melt: &'a [bool],
}

/// Every cell's middle, as `route` takes them.
pub fn centres(grid: &Grid) -> Vec<[f32; 3]> {
    (0..grid.cells()).into_par_iter().map(|c| grid.centre(c).map(|v| v as f32)).collect()
}

/// A field of one grid read at every cell of another.
fn read(from: &Grid, field: &[f32], to: &Grid) -> Vec<f32> {
    from.resample(field, to)
}

/// mm a year over each cell, as m³/s.
fn per_second(grid: &Grid, mm: &[f32]) -> Vec<f32> {
    (0..grid.cells()).into_par_iter().map(|c| (mm[c] as f64 / 1000.0 * grid.area_km2(c) * 1e6 / YEAR_S) as f32).collect()
}

/// Uplift on the plates' grid, m a Myr: the crust the last three eras added,
/// the last era's whole, the one before half and the one before that a quarter,
/// on continental crust only; less where a rift stretched the crust in the
/// last two eras, which sinks.
fn uplift(p: &Planet, ws: &Wear) -> Vec<f32> {
    let e = p.eras();
    // deep time B: the last era's ranges rise through the 500 m wear's years
    // at the plates' own rate (the rise their wear left, over those years)
    let years = ws.myr_coarse + ws.myr_mid + ws.myr_fine;
    let young = if p.rise_m.is_empty() || years <= 0.0 { 0.0 } else { p.settings.deep.young.max(0.0) / years };
    (0..p.grid.cells())
        .into_par_iter()
        .map(|c| {
            let past = p.past_of(c);
            let mut g = 0.0f64;
            let mut rift = 0.0f64;
            for j in 0..3.min(e) {
                let w = m::powi(0.5f64, j as i32);
                g += past[e - 1 - j].gain_qkm as f64 / 4.0 * w;
                if j < 2 && past[e - 1 - j].what == What::Rift {
                    rift = rift.max(w);
                }
            }
            // a volcanic island of the ocean floor does not rise: its pile is
            // already in its height, and the sea wears it; and with deep time
            // no range rises by this rule, whose ranges are kept up by their
            // rebound and were worn sharp already (the active rifts still sink)
            let up = if p.kind[c] == Kind::Continent && !p.settings.deep.on { (ws.uplift * g).min(ws.uplift_max) } else { 0.0 };
            let rise = if young > 0.0 { p.rise_m[c] as f64 * young } else { 0.0 };
            (up - ws.subside * rift + rise) as f32
        })
        .collect()
}

/// How easily the rock at each cell's surface wears.
fn erodibility(lv: &Level, strat: &Strat) -> Vec<f32> {
    (0..lv.z.len())
        .into_par_iter()
        .map(|c| {
            if lv.sea[c] {
                return 1.0;
            }
            if let Some(r) = lv.cover(c) {
                return r.erodibility();
            }
            let p = lv.centre[c].map(|v| v as f64);
            let st = strat.stack(p);
            st.at(lv.ero[c]).map_or(1.0, |k| st.layer[k].rock.erodibility())
        })
        .collect()
}

/// One step of wear over `dt` Myr on the routing `r` of the land as it
/// stands; with ice (stage 4b), its rivers do not cut under it, its carving
/// goes to its meltwater, and what that meltwater drops is outwash.
fn erode(lv: &mut Level, r: &Routing, erod: &[f32], ws: &Wear, dt: f64, ice: Option<&Step>) {
    let n = lv.z.len();
    let rk = lv.grid.radius_km;
    let iced = |c: usize| ice.is_some_and(|i| i.h[c] > 0.0);
    let mut vol = vec![0.0f64; n];
    // with the delta: each sea cell a river reaches, its load, m³, and the
    // discharge into it, m³/s
    let mut mouths: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
    for &c in &r.order {
        let c = c as usize;
        let a_m2 = lv.grid.area_km2(c) * 1e6;
        let lifted = lv.z[c] + lv.up[c] as f64 * dt;
        let rc = r.rcv[c];
        let mut zn = lifted;
        let mut kind = Rock::Alluvium;
        if r.lake[c] == NONE && rc != NONE && !iced(c) {
            let rc = rc as usize;
            let base = if lv.sea[rc] {
                0.0
            } else if r.lake[rc] != NONE {
                r.lakes[r.lake[rc] as usize].level_m
            } else {
                match ice {
                    Some(i) => lv.z[rc] + i.h[rc] as f64,
                    None => lv.z[rc],
                }
            };
            let d = dist_m(&lv.centre, c, rc, rk);
            let f = ws.k * erod[c] as f64 * dt * m::powf(r.q[c].max(0.0) as f64, ws.m) / d;
            if lifted > base {
                zn = (lifted + f * base) / (1.0 + f);
            }
            // a river drops load where it runs slack, and builds its bed no
            // steeper than it can carry the load over; big rivers on gentler slopes
            let area = (r.area_km2[c] as f64).max(1e-6);
            let drop = ws.deposit * lv.load[c].max(0.0) / (area * 1e6);
            let carry = base + (0.02 / area.sqrt()).clamp(0.0003, 0.03) * d;
            if drop > 0.0 && zn < carry {
                zn = (zn + drop / (1.0 + f)).min(carry).max(zn);
            }
            let steepest = base + ws.max_slope * d;
            if zn > steepest && lifted > base {
                zn = steepest;
            }
            if ice.is_some_and(|i| i.melt[c]) {
                kind = Rock::Outwash;
            }
        }
        lv.z[c] = zn;
        let change = zn - lifted;
        lv.book(c, change, kind);
        vol[c] = -change * a_m2;
    }
    if let Some(i) = ice {
        for c in 0..n {
            vol[c] += i.debris[c];
        }
    }
    // the load for the next step: what was worn upstream, caught by lakes
    // and dropped in the sea's first cell
    let mut into_lake = vec![0.0f64; r.lakes.len()];
    for &c in r.order.iter().rev() {
        let c = c as usize;
        if r.lake[c] != NONE {
            into_lake[r.lake[c] as usize] += vol[c].max(0.0);
            vol[c] = 0.0;
            continue;
        }
        let rc = r.rcv[c];
        if rc == NONE {
            // a playa's lowest cell keeps what reaches it, up to the height of
            // its lowest neighbour (the rest is blown away as dust): laid all
            // in one cell, a large dry basin's load built a spire of 20 km
            if iced(c) {
                continue;
            }
            let low = lv.grid.neighbours(c).all().iter().filter(|&&d| !lv.sea[d as usize]).map(|&d| lv.z[d as usize]).fold(f64::INFINITY, f64::min);
            let lay = (vol[c].max(0.0) / (lv.grid.area_km2(c) * 1e6)).min(if low.is_finite() { (low - lv.z[c]).max(0.0) } else { 0.0 });
            lv.z[c] += lay;
            lv.lay(c, lay, Rock::Alluvium);
            // (the 500 m wear drops the rest; its books count it as dust)
            let blown = vol[c].max(0.0) - lay * lv.grid.area_km2(c) * 1e6;
            lv.blow(c, blown);
            continue;
        }
        let rc = rc as usize;
        if lv.sea[rc] {
            if !lv.lost.is_empty() {
                lv.lost[rc] += vol[c].max(0.0);
                continue;
            }
            let m3 = vol[c].max(0.0);
            lv.to_sea += m3;
            if !lv.ocean.is_empty() {
                // the delta's front, built once every river has reached the sea
                let m = mouths.entry(rc as u32).or_insert((0.0, 0.0));
                m.0 += m3;
                m.1 += r.q[c].max(0.0) as f64;
                continue;
            }
            let a = lv.grid.area_km2(rc) * 1e6;
            let room = (-1.0 - lv.z[rc]).max(0.0);
            let fill = (m3 / a).min(room);
            lv.z[rc] += fill;
            lv.front += fill * a;
            lv.deep += m3 - fill * a;
            continue;
        }
        vol[rc] += vol[c];
    }
    lv.load = vol;
    if !mouths.is_empty() {
        // each mouth's load builds its front, the mouths in the order of
        // their cells; its top is the sea plus the flood depth of the rivers
        // that reach it (one bankfull depth)
        let tan = m::tan(ws.front_deg.to_radians());
        let mut s = Search::new(n);
        for (&mc, &(m3, q)) in &mouths {
            let top = ws.depth_c * m::powf(q, ws.depth_f);
            front(lv, &mut s, mc as usize, m3, top, tan);
        }
    }
    if lv.spill && into_lake.iter().any(|&v| v > 0.0) {
        // deep time's books (part B): each lake fills, its deepest water
        // first, and passes on what it cannot hold down its outlet to the
        // next lake or the sea; a closed lake fills to its rim, and what it
        // still cannot hold is dust
        spill(lv, r, &mut into_lake);
    } else if into_lake.iter().any(|&v| v > 0.0) {
        let mut floor = vec![0.0f64; r.lakes.len()];
        for c in 0..n {
            let l = r.lake[c];
            if l != NONE && !iced(c) {
                floor[l as usize] += lv.grid.area_km2(c) * 1e6;
            }
        }
        // (what the lakes cannot hold is dust, in deep time's books and the
        // 500 m wear's alike)
        lv.dust += into_lake.iter().zip(&floor).filter(|v| *v.1 > 0.0).map(|v| v.0).sum::<f64>();
        for c in 0..n {
            let l = r.lake[c];
            if l != NONE && !iced(c) && floor[l as usize] > 0.0 {
                let lk = &r.lakes[l as usize];
                let lay = (into_lake[l as usize] / floor[l as usize]).min((lk.level_m - 0.01 - lv.z[c]).max(0.0));
                lv.z[c] += lay;
                lv.lay(c, lay, Rock::Alluvium);
                lv.dust -= lay * lv.grid.area_km2(c) * 1e6;
            }
        }
    }
    // soil creeps on the hillsides (not in the channels, under lakes or under ice)
    if ws.creep > 0.0 && dt > 0.0 {
        let z0 = &lv.z;
        let grid = &lv.grid;
        let sea = &lv.sea;
        let centre = &lv.centre;
        let dz: Vec<f64> = (0..n)
            .into_par_iter()
            .map(|c| {
                if sea[c] || r.lake[c] != NONE || r.area_km2[c] as f64 > 4.0 * grid.area_km2(c) || iced(c) {
                    return 0.0;
                }
                let nb = grid.neighbours(c);
                let mut s = 0.0;
                for &d in nb.sides() {
                    let du = d as usize;
                    s += if sea[du] { 0.0 } else { z0[du] };
                }
                let d = dist_m(centre, c, nb.sides()[0] as usize, rk);
                let coef = (ws.creep * dt * 1e6 / (d * d)).min(0.2);
                coef * (s / nb.sides as f64 - z0[c])
            })
            .collect();
        for c in 0..n {
            if dz[c] != 0.0 {
                lv.z[c] += dz[c];
                lv.book(c, dz[c], Rock::Alluvium);
            }
        }
    }
}

/// Deep time's lakes (part B): each lake takes the load that reached it
/// (`into`, m³) on its floor, as an even layer over the cells that still have
/// room (to a centimetre under its level, or under its rim for a closed
/// lake), and what it cannot hold goes down its outlet to the next lake, the
/// sea's first cell (the shelf's) or a playa, passing through every cell on
/// the way (their load for the next step). The lakes are taken upstream
/// first, so a lake that fills passes on to one not yet filled. Stage 4a's
/// rule kept only what an even layer could lay and dropped the rest as dust:
/// a lake that fills within a step passed nothing on.
fn spill(lv: &mut Level, r: &Routing, into: &mut [f64]) {
    let n = lv.z.len();
    let nl = r.lakes.len();
    // each lake's cells, and where it lies in the drainage (its first cell in
    // the routing's order: a lake downstream of another comes before it)
    let mut first = vec![usize::MAX; nl];
    for (k, &c) in r.order.iter().enumerate() {
        let l = r.lake[c as usize];
        if l != NONE && first[l as usize] == usize::MAX {
            first[l as usize] = k;
        }
    }
    let mut cells: Vec<Vec<u32>> = vec![Vec::new(); nl];
    for c in 0..n {
        let l = r.lake[c];
        if l != NONE {
            cells[l as usize].push(c as u32);
        }
    }
    let mut lakes: Vec<usize> = (0..nl).filter(|&l| first[l] != usize::MAX).collect();
    lakes.sort_by(|&a, &b| first[b].cmp(&first[a]).then(a.cmp(&b)));
    for l in lakes {
        if into[l] <= 0.0 {
            continue;
        }
        let lk = &r.lakes[l];
        let top = if lk.outlet == NONE { lk.rim_m } else { lk.level_m } - 0.01;
        // the room in each cell, m, and its area, m²; an even layer t over
        // them takes the sum of min(t, room) times the area
        let mut room: Vec<(f64, f64)> = cells[l].iter().map(|&c| ((top - lv.z[c as usize]).max(0.0), lv.grid.area_km2(c as usize) * 1e6)).collect();
        room.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut full, mut a_left) = (0.0f64, room.iter().map(|v| v.1).sum::<f64>());
        let mut t = f64::INFINITY;
        for &(m, a) in &room {
            // every cell left takes m: does it hold what came?
            if full + m * a_left >= into[l] {
                t = (into[l] - full) / a_left;
                break;
            }
            full += m * a;
            a_left -= a;
        }
        let mut laid = 0.0;
        for &c in &cells[l] {
            let c = c as usize;
            let lay = t.min((top - lv.z[c]).max(0.0));
            if lay > 0.0 {
                lv.z[c] += lay;
                lv.lay(c, lay, Rock::Alluvium);
                laid += lay * lv.grid.area_km2(c) * 1e6;
            }
        }
        let rest = (into[l] - laid).max(0.0);
        if rest <= 0.0 {
            continue;
        }
        if lk.outlet == NONE {
            lv.blow(cells[l][0] as usize, rest);
            continue;
        }
        lv.spilt += rest;
        let mut c = lk.outlet as usize;
        loop {
            lv.load[c] += rest;
            let rc = r.rcv[c];
            if rc == NONE {
                lv.blow(c, rest);
                break;
            }
            let rc = rc as usize;
            if lv.sea[rc] {
                lv.lost[rc] += rest;
                break;
            }
            if r.lake[rc] != NONE {
                into[r.lake[rc] as usize] += rest;
                break;
            }
            c = rc;
        }
    }
}

/// What `front` searches with, kept from one mouth to the next: each cell's
/// distance from the mouth, m, and the round in which it was found and in
/// which it was settled (so that nothing is cleared between rounds).
struct Search {
    round: u32,
    seen: Vec<u32>,
    done: Vec<u32>,
    dist: Vec<f64>,
    heap: BinaryHeap<Reverse<(u64, u32)>>,
    /// The cells the front reached in the last round, and their distance
    /// from the mouth, m.
    hit: Vec<(u32, f64)>,
}

impl Search {
    fn new(n: usize) -> Search {
        Search { round: 0, seen: vec![0; n], done: vec![0; n], dist: vec![0.0; n], heap: BinaryHeap::new(), hit: Vec::new() }
    }
}

/// The ground a front with apex `a` would build from `mouth`: its surface
/// stands at `top` + `a` - `tan` D, never above `top`, where D is the way
/// from the mouth over the sea, m, through the cells it stands above. With
/// `a` above 0 a flat top runs `a` / `tan` m out from the mouth before the
/// front slopes down; below 0 the front is a cone short of the top. It goes
/// no further than where it meets the sea floor (its foot), or than the
/// deep: a cell over the ocean floor deeper than `Level::deep_m` takes what
/// the front would lay on it (to be booked to the deep, not laid) and passes
/// nothing on. Leaves the cells it reached and their distances in `s.hit`
/// and returns the volume, m³.
fn cone(lv: &Level, s: &mut Search, mouth: usize, top: f64, tan: f64, a: f64) -> f64 {
    if s.round == u32::MAX {
        s.seen.iter_mut().for_each(|v| *v = 0);
        s.done.iter_mut().for_each(|v| *v = 0);
        s.round = 0;
    }
    s.round += 1;
    let round = s.round;
    s.hit.clear();
    s.heap.clear();
    let rk = lv.grid.radius_km;
    let h = |d: f64| (top + a - tan * d).min(top);
    s.seen[mouth] = round;
    s.dist[mouth] = 0.0;
    s.heap.push(Reverse((key(0.0), mouth as u32)));
    let mut vol = 0.0;
    while let Some(Reverse((_, c))) = s.heap.pop() {
        let c = c as usize;
        if s.done[c] == round {
            continue;
        }
        s.done[c] = round;
        let d0 = s.dist[c];
        let fill = h(d0) - lv.z[c];
        if fill > 0.0 {
            s.hit.push((c as u32, d0));
            vol += fill * lv.grid.area_km2(c) * 1e6;
        }
        if lv.is_deep(c) {
            continue;
        }
        for &d in lv.grid.neighbours(c).all() {
            let du = d as usize;
            if !lv.sea[du] || s.done[du] == round {
                continue;
            }
            let nd = d0 + dist_m(&lv.centre, c, du, rk);
            if h(nd) <= lv.z[du] {
                continue;
            }
            if s.seen[du] != round || nd < s.dist[du] {
                s.seen[du] = round;
                s.dist[du] = nd;
                s.heap.push(Reverse((key(nd), d)));
            }
        }
    }
    vol
}

/// What the front with apex `a` would lay on the cells of `hit` at their
/// distances, m³ (`cone`'s volume, with the ways it found held fixed).
fn on_list(lv: &Level, hit: &[(u32, f64)], top: f64, tan: f64, a: f64) -> f64 {
    hit.iter().map(|&(c, d)| ((top + a - tan * d).min(top) - lv.z[c as usize]).max(0.0) * lv.grid.area_km2(c as usize) * 1e6).sum()
}

/// The apex between `lo` (taking `flo` + the load, below it) and `hi`
/// (`fhi` + the load, at or above it) at which `vol` takes the load, by false
/// position (Illinois' way), to `tol` of the load or `tries` tries: the
/// last `lo` and its shortfall, and the last `hi` and its excess.
#[allow(clippy::too_many_arguments)]
fn solve(mut lo: f64, mut flo: f64, mut hi: f64, mut fhi: f64, m3: f64, tol: f64, tries: usize, mut vol: impl FnMut(f64) -> f64) -> (f64, f64, f64, f64) {
    let mut side = 0;
    for _ in 0..tries {
        if -flo <= tol * m3 || hi - lo < 1e-6 {
            break;
        }
        let mut x = (lo * fhi - hi * flo) / (fhi - flo);
        if !(x > lo && x < hi) {
            x = 0.5 * (lo + hi);
        }
        let f = vol(x) - m3;
        if f >= 0.0 {
            hi = x;
            fhi = f;
            if side == 1 {
                flo *= 0.5;
            }
            side = 1;
        } else {
            lo = x;
            flo = f;
            if side == -1 {
                fhi *= 0.5;
            }
            side = -1;
        }
    }
    (lo, flo, hi, fhi)
}

/// A delta's front (`Wear::delta`): `m3` of load brought to the sea cell
/// `mouth` builds the sea floor up nearest the mouth first, to `top` m (the
/// sea plus the flood's depth for a river, so that the cells filled are
/// land), with a front sloping down from the top at `tan` (`cone`). The apex
/// is found so that the front takes the load: the volume grows with it, so
/// it is bracketed (the apex raised by 1 cm, 4 cm, 16 cm...), found on the
/// cells the bracket's top reached with their ways held fixed, and then
/// found again with the ways searched afresh (at most six tries, to a
/// thousandth of the load), by false position each time. What the front lays over the ocean
/// floor deeper than the ice age's sea (`Level::deep_m`) is booked to the
/// deep and not laid, as is what is left over: it passes the front's foot to
/// the fans of the ocean floor.
fn front(lv: &mut Level, s: &mut Search, mouth: usize, m3: f64, top: f64, tan: f64) {
    if m3 <= 0.0 {
        return;
    }
    // lo takes less than the load and hi at least all of it
    let base = lv.z[mouth].min(top) - top;
    let (mut lo, mut flo) = (base - 1.0e4, -m3);
    let mut step = 0.01;
    let mut hi = base + step;
    let mut fhi;
    loop {
        fhi = cone(lv, s, mouth, top, tan, hi) - m3;
        if fhi >= 0.0 {
            break;
        }
        lo = hi;
        flo = fhi;
        step *= 4.0;
        // a front with its top 4,000 km across has filled the sea it is in
        if step > 2.0e5 {
            break;
        }
        // the cells this front reached, their ways held, take less at a
        // higher apex than the search would find: where they take the load
        // is high enough, if they can
        let far = s.hit.iter().fold(0.0f64, |m, v| m.max(v.1));
        let all = tan * far + top + 1.0;
        let hit = std::mem::take(&mut s.hit);
        let room = on_list(lv, &hit, top, tan, all) - m3;
        let next = if room >= 0.0 { solve(hi, fhi, all, room, m3, 1e-3, 60, |x| on_list(lv, &hit, top, tan, x)).2 } else { hi + step };
        s.hit = hit;
        hi = next.max(hi + 0.01);
    }
    if fhi >= 0.0 {
        // first on the cells hi reached, their ways held: arithmetic only
        let hit = std::mem::take(&mut s.hit);
        let (a, ..) = solve(lo, flo, hi, fhi, m3, 1e-5, 60, |x| on_list(lv, &hit, top, tan, x));
        s.hit = hit;
        // then searched afresh: the ways can only be longer, so the volume
        // at a is no more than the load, and it is taken up to it
        let fa = cone(lv, s, mouth, top, tan, a) - m3;
        if fa < 0.0 && a > lo {
            lo = a;
            flo = fa;
        }
        let (a, ..) = solve(lo, flo, hi, fhi, m3, 1e-3, 4, |x| cone(lv, s, mouth, top, tan, x));
        lo = a;
    }
    cone(lv, s, mouth, top, tan, lo);
    let mut laid = 0.0;
    for k in 0..s.hit.len() {
        let (c, d) = s.hit[k];
        let c = c as usize;
        let m = (top + lo - tan * d).min(top) - lv.z[c];
        let a = lv.grid.area_km2(c) * 1e6;
        laid += m * a;
        if lv.is_deep(c) {
            lv.deep += m * a;
            continue;
        }
        lv.z[c] += m;
        lv.lay(c, m, Rock::Alluvium);
        lv.front_sed += m * a;
        lv.front += m * a;
        if lv.z[c] > 0.0 {
            lv.sea[c] = false;
        }
    }
    lv.deep += (m3 - laid).max(0.0);
}

/// The land sampled up onto a finer grid, with detail added: noise of
/// `Wear::rough` times the local relief, rougher on hard rock, which is
/// then filled wherever it made a hollow that was not a lake before.
fn refine(prev: &Level, r: &Routing, erod: &[f32], grid: Grid, ws: &Wear, seed: u64) -> Level {
    let n0 = prev.z.len();
    let z32: Vec<f32> = prev.z.iter().map(|&v| v as f32).collect();
    let relief: Vec<f32> = (0..n0)
        .into_par_iter()
        .map(|c| {
            if prev.sea[c] {
                return 0.0;
            }
            let nb = prev.grid.neighbours(c);
            nb.all().iter().filter(|&&d| !prev.sea[d as usize]).map(|&d| (z32[d as usize] - z32[c]).abs()).fold(0.0f32, f32::max).min(500.0)
        })
        .collect();
    // lakes keep their hollows, and so does ground under the ice
    let lakef: Vec<f32> = (0..n0).map(|c| if r.lake[c] != NONE || prev.iced(c) { 1.0 } else { 0.0 }).collect();
    let g0 = &prev.grid;
    let centre = centres(&grid);
    let rk = grid.radius_km;
    let feature = 3.0 * grid.cell_km();
    let n = grid.cells();
    let fields: Vec<(f64, f32, f32, f32)> = (0..n)
        .into_par_iter()
        .map(|c| {
            let p = grid.centre(c);
            let z = g0.sample(&z32, p) as f64;
            let ero = g0.sample(&prev.ero, p).max(0.0);
            let sed = g0.sample(&prev.sed, p).max(0.0);
            let lake = g0.sample(&lakef, p);
            if z <= 0.0 {
                return (z, ero, sed, lake);
            }
            let hard = (1.0 / g0.sample(erod, p).max(0.1)).sqrt().clamp(0.6, 1.6) as f64;
            let amp = ws.rough * g0.sample(&relief, p) as f64 * hard;
            let z = (z + amp * fbm(p, rk, feature, seed, 3, 0.5)).max(0.5);
            (z, ero, sed, lake)
        })
        .collect();
    let mut z: Vec<f64> = fields.iter().map(|v| v.0).collect();
    // the nearest cell of the coarser grid, for what is not read smoothly
    let near: Vec<u32> = (0..n).into_par_iter().map(|c| g0.cell_of(grid.centre(c)) as u32).collect();
    let with_ice = !prev.ice.is_empty();
    // with the ice, a hollow it scoured below the sea's level inland stays
    // land (a lake), as it was on the coarser grid
    let sea: Vec<bool> = if with_ice { (0..n).map(|c| z[c] <= 0.0 && prev.sea[near[c] as usize]).collect() } else { z.iter().map(|&v| v <= 0.0).collect() };
    // the noise makes no hollow of its own
    let fl = flood(&grid, &centre, &z, &sea, Wander::NONE);
    for c in 0..n {
        if fl.hollow[c] != NONE && fields[c].3 < 0.5 {
            z[c] = fl.fill[c];
        }
    }
    let pick = |v: &Vec<u8>| -> Vec<u8> { near.iter().map(|&k| v[k as usize]).collect() };
    let pick_b = |v: &Vec<bool>| -> Vec<bool> { if v.is_empty() { Vec::new() } else { near.iter().map(|&k| v[k as usize]).collect() } };
    let smooth = |v: &Vec<f32>| -> Vec<f32> { if v.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| g0.sample(v, grid.centre(c)).max(0.0)).collect() } };
    Level {
        centre,
        z,
        sea,
        ero: fields.iter().map(|v| v.1).collect(),
        sed: fields.iter().map(|v| v.2).collect(),
        up: Vec::new(),
        runoff: Vec::new(),
        evap: Vec::new(),
        load: vec![0.0; n],
        kind: pick(&prev.kind),
        top: (0..n).into_par_iter().map(|c| g0.sample(&prev.top, grid.centre(c)).max(0.0)).collect(),
        below: pick(&prev.below),
        ice: if with_ice { vec![0.0; n] } else { Vec::new() },
        carved: smooth(&prev.carved),
        ever: pick_b(&prev.ever),
        gice: smooth(&prev.gice),
        gsea: pick_b(&prev.gsea),
        lost: Vec::new(),
        dust: 0.0,
        spill: false,
        spilt: 0.0,
        blown: Vec::new(),
        ocean: Vec::new(),
        deep_m: 0.0,
        to_sea: 0.0,
        front: 0.0,
        front_sed: 0.0,
        deep: 0.0,
        grid,
    }
}

/// The plates' smooth land given detail to start from: noise of `Wear::rough`
/// times the local relief and a hundredth of the height, features three cells
/// across; it makes no hollow that was not there before.
fn roughen(grid: &Grid, centre: &[[f32; 3]], z: &mut [f64], sea: &[bool], ws: &Wear, seed: u64) {
    let n = z.len();
    let before = flood(grid, centre, z, sea, Wander::NONE);
    let rk = grid.radius_km;
    let feature = 3.0 * grid.cell_km();
    let z0 = z.to_vec();
    z.par_iter_mut().enumerate().for_each(|(c, v)| {
        if sea[c] {
            return;
        }
        let nb = grid.neighbours(c);
        let relief = nb.all().iter().filter(|&&d| !sea[d as usize]).map(|&d| (z0[d as usize] - z0[c]).abs()).fold(0.0f64, f64::max).min(500.0);
        let amp = ws.rough * relief + 0.01 * z0[c].max(0.0);
        *v = (z0[c] + amp * fbm(grid.centre(c), rk, feature, seed, 3, 0.5)).max(0.5);
    });
    let after = flood(grid, centre, z, sea, Wander::NONE);
    for c in 0..n {
        if after.hollow[c] != NONE && before.hollow[c] == NONE {
            z[c] = after.fill[c];
        }
    }
}

/// Land that has sunk to the sea's level or below (a rift's floor) and
/// touches the sea, or touches such land, is the sea's; but not while ice
/// stands on it above the sea (`ice`, m, or empty for none).
fn drown(grid: &Grid, z: &[f64], ice: &[f32], sea: &mut [bool]) {
    let low = |c: usize| if ice.is_empty() { z[c] <= 0.0 } else { z[c] + ice[c] as f64 <= 0.0 };
    let mut front: Vec<u32> = (0..z.len()).filter(|&c| !sea[c] && low(c) && grid.neighbours(c).all().iter().any(|&d| sea[d as usize])).map(|c| c as u32).collect();
    while let Some(c) = front.pop() {
        let c = c as usize;
        if sea[c] {
            continue;
        }
        sea[c] = true;
        for &d in grid.neighbours(c).all() {
            let du = d as usize;
            if !sea[du] && low(du) {
                front.push(d);
            }
        }
    }
}

/// The share of the land (above 0) lying in closed hollows more than 1 m deep.
pub(crate) fn hollow_share(grid: &Grid, z: &[f64]) -> f64 {
    let centre = centres(grid);
    let sea: Vec<bool> = z.iter().map(|&v| v <= 0.0).collect();
    let fl = flood(grid, &centre, z, &sea, Wander::NONE);
    let (mut land, mut deep) = (0.0, 0.0);
    for c in 0..z.len() {
        if !sea[c] {
            let a = grid.area_km2(c);
            land += a;
            if fl.fill[c] - z[c] > 1.0 {
                deep += a;
            }
        }
    }
    if land > 0.0 { deep / land } else { 0.0 }
}

/// Fills the hollows of the land (above 0) by at most `cap_m` a cell: the
/// pits the plates' carrying of the relief broke into the land. Returns the
/// share of the land in hollows deeper than 1 m before and after, and what
/// each cell was raised by, m.
pub(crate) fn fill_pits(grid: &Grid, z: &mut [f64], cap_m: f64) -> (f64, f64, Vec<f32>) {
    let centre = centres(grid);
    let sea: Vec<bool> = z.iter().map(|&v| v <= 0.0).collect();
    let fl = flood(grid, &centre, z, &sea, Wander::NONE);
    let (mut land, mut before, mut after) = (0.0, 0.0, 0.0);
    let mut raise = vec![0.0f32; z.len()];
    for c in 0..z.len() {
        if sea[c] {
            continue;
        }
        let a = grid.area_km2(c);
        land += a;
        let depth = fl.fill[c] - z[c];
        if depth > 1.0 {
            before += a;
        }
        let r = depth.min(cap_m.max(0.0)).max(0.0);
        if depth - r > 1.0 {
            after += a;
        }
        z[c] += r;
        raise[c] = r as f32;
    }
    let share = |v: f64| if land > 0.0 { v / land } else { 0.0 };
    (share(before), share(after), raise)
}

/// Deep time (`deep`): what one stretch of an era's wear did on the plates'
/// grid.
pub(crate) struct DeepOut {
    /// The surface at the end, m against the stretch's sea.
    pub(crate) z: Vec<f64>,
    /// Rock worn off each cell, m, and what was laid on it (rivers, lakes and
    /// the shelf), m.
    pub(crate) worn: Vec<f32>,
    pub(crate) laid: Vec<f32>,
    /// Rock worn off in all; laid on the land (rivers, lakes, playas) and on
    /// the shelf; lost to the deep; blown off dry basins or carried over a
    /// full lake's rim, km³.
    pub(crate) worn_km3: f64,
    pub(crate) land_km3: f64,
    pub(crate) shelf_km3: f64,
    pub(crate) deep_km3: f64,
    pub(crate) dust_km3: f64,
    /// What full lakes passed on down their outlets, km³ (part B).
    pub(crate) spill_km3: f64,
    /// Dust blown off dry basins and laid on the land as loess, km³ (part
    /// B; counted in what was laid on land).
    pub(crate) loess_km3: f64,
    /// s on the clock: the routing, the wear, the shelf, the rebound.
    pub(crate) times: [f64; 4],
}

/// Deep time's three spreads, worked out once a planet: the shelf's load
/// about the rivers' mouths, the land's rebound and the shelf's sinking.
pub(crate) struct DeepSpreads {
    pub(crate) shelf: crate::deep::Spread,
    pub(crate) land: crate::deep::Spread,
    pub(crate) sea: crate::deep::Spread,
    /// With `deep.rock` and its forelands: a belt's root, borne wide (read
    /// in the plates' heights).
    pub(crate) foreland: Option<crate::deep::Spread>,
}

impl DeepSpreads {
    pub(crate) fn new(grid: &Grid, d: &crate::deep::Deep) -> DeepSpreads {
        use crate::deep::Spread;
        let foreland = if d.rock && d.foreland_km > 0.0 { Some(Spread::new(grid, d.foreland_km)) } else { None };
        DeepSpreads { shelf: Spread::new(grid, d.shelf_km), land: Spread::new(grid, d.flex_km), sea: Spread::new(grid, d.flex_sea_km), foreland }
    }
}

/// Deep time (`deep`): the land of one stretch of an era worn on the plates'
/// grid for `myr` in `steps`, by stream power on the runoff and evaporation
/// given (mm a year on `cg`), with each cell's erodibility (`erod`, against
/// sandstone's; loose cover twice as soft). What the rivers bring to the sea
/// is laid on the shelf near their mouths, spread over `d.shelf_km`, up to
/// `d.shelf_top_m` below the sea, the rest lost to the deep; with
/// `d.delta`, each mouth's load builds a delta's front (`front`) instead,
/// which ends where the ocean floor (`ocean`, the crust that does not float)
/// lies deeper than `deep_m` below the sea, and what passes it is booked to
/// the deep. After each step
/// the ground rebounds by `d.rebound` of the mass taken off the land, spread
/// over the land within `d.flex_km`, and the sea floor sinks by as much of
/// what was laid on it, spread over the sea within `d.flex_sea_km`: each on
/// its own side of the coast. With `rough`, the plates' smooth land is given
/// detail first, as stage 4a gives it. `rise` (m, or empty) is raised in
/// equal parts before each step: the ranges the stretch thickened, rising
/// while they wear (the plates' height, neither booked nor rebounded). With `cover` (m, or
/// empty: part B), the rock wears `d.cover` times faster while its cover
/// lasts (`erod` is the basement's), loose cover laid in the wear included.
#[allow(clippy::too_many_arguments)]
pub(crate) fn deep_wear(grid: &Grid, z: Vec<f64>, cg: &Grid, run_mm: &[f32], ev_mm: &[f32], erod: &[f32], d: &crate::deep::Deep, sp: &DeepSpreads, ws: &Wear, myr: f64, steps: usize, wander: Wander, rough: Option<u64>, rise: &[f32], cover: &[f32], ocean: &[bool], deep_m: f64) -> DeepOut {
    let n = grid.cells();
    let centre = centres(grid);
    let mut z = z;
    let mut sea: Vec<bool> = z.iter().map(|&v| v <= 0.0).collect();
    if let Some(seed) = rough {
        roughen(grid, &centre, &mut z, &sea, ws, seed);
    }
    let mut lv = Level {
        centre,
        sea: sea.clone(),
        z,
        ero: vec![0.0; n],
        sed: vec![0.0; n],
        up: vec![0.0; n],
        runoff: per_second(grid, &read(cg, run_mm, grid)),
        evap: per_second(grid, &read(cg, ev_mm, grid)),
        load: vec![0.0; n],
        kind: vec![Rock::Alluvium as u8; n],
        top: vec![0.0; n],
        below: vec![Rock::Alluvium as u8; n],
        ice: Vec::new(),
        carved: Vec::new(),
        ever: Vec::new(),
        gice: Vec::new(),
        gsea: Vec::new(),
        lost: vec![0.0; n],
        dust: 0.0,
        spill: d.spill,
        spilt: 0.0,
        blown: if d.spill { vec![0.0; n] } else { Vec::new() },
        ocean: if d.delta { ocean.to_vec() } else { Vec::new() },
        deep_m,
        to_sea: 0.0,
        front: 0.0,
        front_sed: 0.0,
        deep: 0.0,
        grid: grid.clone(),
    };
    let dt = if steps > 0 { myr / steps as f64 } else { 0.0 };
    let (mut shelf, mut deep, mut loess) = (0.0f64, 0.0f64, 0.0f64);
    let area: Vec<f64> = (0..n).map(|c| grid.area_km2(c) * 1e6).collect();
    let mut times = [0.0f64; 4];
    for _ in 0..steps {
        let t0 = Instant::now();
        if !rise.is_empty() {
            let k = 1.0 / steps as f64;
            for c in 0..n {
                lv.z[c] += rise[c] as f64 * k;
            }
        }
        // the sea is wherever the ground stands below it: land that rebounds
        // out of the sea is land again
        for c in 0..n {
            sea[c] = lv.z[c] <= 0.0;
        }
        lv.sea.clone_from(&sea);
        let e: Vec<f32> = if cover.is_empty() {
            (0..n).map(|c| erod[c] * if lv.sed[c] > 1.0 { 2.0 } else { 1.0 }).collect()
        } else {
            let soft = d.cover as f32;
            (0..n).map(|c| erod[c] * if lv.sed[c] > 1.0 || cover[c] > lv.ero[c] { soft } else { 1.0 }).collect()
        };
        let r = route(grid, &lv.centre, &lv.z, &lv.sea, &lv.runoff, &lv.evap, ws.lake_min_m, wander);
        let t1 = Instant::now();
        times[0] += (t1 - t0).as_secs_f64();
        let before = lv.z.clone();
        erode(&mut lv, &r, &e, ws, dt, None);
        // the dust blown off dry basins is laid as loess over the land within
        // the shelf's width about where it rose, all of it (part B's books)
        let blown: f64 = lv.blown.iter().sum();
        if blown > 0.0 {
            let t: Vec<f32> = (0..n).map(|c| (lv.blown[c] / area[c]) as f32).collect();
            let land: Vec<bool> = lv.sea.iter().map(|&v| !v).collect();
            let want = sp.shelf.within(grid, &t, &land);
            let total: f64 = (0..n).map(|c| if land[c] { want[c] as f64 * area[c] } else { 0.0 }).sum();
            if total > 0.0 {
                let k = blown / total;
                for c in 0..n {
                    if land[c] && want[c] > 0.0 {
                        let m = k * want[c] as f64;
                        lv.z[c] += m;
                        lv.lay(c, m, Rock::Loess);
                    }
                }
                loess += blown;
            } else {
                lv.dust += blown;
            }
            lv.blown.iter_mut().for_each(|v| *v = 0.0);
        }
        let t2 = Instant::now();
        times[1] += (t2 - t1).as_secs_f64();
        // the load brought to the sea, laid on the shelf about each mouth: the
        // spread is a mean, so what it would lay beyond what came is not laid
        let to_sea: f64 = lv.lost.iter().sum();
        if to_sea > 0.0 && !lv.ocean.is_empty() {
            // with the delta (`Deep::delta`), each mouth builds its front, the
            // mouths in the order of their cells, its top the sea plus one
            // bankfull depth of the rivers that reach it (as in the 500 m wear)
            let mut q = vec![0.0f64; n];
            for c in 0..n {
                let rc = r.rcv[c];
                if !sea[c] && r.lake[c] == NONE && rc != NONE && sea[rc as usize] {
                    q[rc as usize] += r.q[c].max(0.0) as f64;
                }
            }
            let tan = m::tan(ws.front_deg.to_radians());
            let mut s = Search::new(n);
            let (f0, d0) = (lv.front, lv.deep);
            for c in 0..n {
                let m3 = lv.lost[c];
                if m3 > 0.0 {
                    front(&mut lv, &mut s, c, m3, ws.depth_c * m::powf(q[c], ws.depth_f), tan);
                }
            }
            shelf += lv.front - f0;
            deep += lv.deep - d0;
            lv.lost.iter_mut().for_each(|v| *v = 0.0);
        } else if to_sea > 0.0 {
            let t: Vec<f32> = (0..n).map(|c| (lv.lost[c] / area[c]) as f32).collect();
            let want = sp.shelf.within(grid, &t, &sea);
            let lay: Vec<f64> = (0..n).map(|c| if sea[c] { (want[c] as f64).min((-d.shelf_top_m - lv.z[c]).max(0.0)) } else { 0.0 }).collect();
            let total: f64 = (0..n).map(|c| lay[c] * area[c]).sum();
            let k = if total > to_sea { to_sea / total } else { 1.0 };
            for c in 0..n {
                if lay[c] > 0.0 {
                    lv.z[c] += k * lay[c];
                    lv.lay(c, k * lay[c], Rock::Alluvium);
                }
            }
            shelf += k * total;
            deep += to_sea - k * total;
            lv.lost.iter_mut().for_each(|v| *v = 0.0);
        }
        let t3 = Instant::now();
        times[2] += (t3 - t2).as_secs_f64();
        // the land rebounds as the load comes off it, and the shelf sinks
        // under what is laid on it, each on its own side of the coast
        if d.rebound > 0.0 {
            let dz: Vec<f32> = (0..n).map(|c| (lv.z[c] - before[c]) as f32).collect();
            let land: Vec<bool> = sea.iter().map(|&v| !v).collect();
            let up = sp.land.within(grid, &dz, &land);
            let down = sp.sea.within(grid, &dz, &sea);
            for c in 0..n {
                lv.z[c] -= d.rebound * if sea[c] { down[c] } else { up[c] } as f64;
            }
        }
        times[3] += t3.elapsed().as_secs_f64();
    }
    let worn: f64 = (0..n).map(|c| lv.ero[c] as f64 * area[c]).sum();
    let laid: f64 = (0..n).map(|c| lv.sed[c] as f64 * area[c]).sum();
    DeepOut { z: lv.z, worn: lv.ero, laid: lv.sed, worn_km3: worn * 1e-9, land_km3: (laid - shelf) * 1e-9, shelf_km3: shelf * 1e-9, deep_km3: deep * 1e-9, dust_km3: lv.dust * 1e-9, spill_km3: lv.spilt * 1e-9, loess_km3: loess * 1e-9, times }
}

/// The planet worn: its land at the finest grid, its water, and its climate
/// run again on the worn land.
#[derive(Clone, Debug)]
pub struct Worn {
    pub grid: Grid,
    /// The sea: cells at or below its level when the land was sampled up.
    pub sea: Vec<bool>,
    /// Height against the sea, m: worn, and as the plates left it (sampled up).
    pub height_m: Vec<f32>,
    pub before_m: Vec<f32>,
    /// Rock worn away, m, and alluvium laid on what is left, m.
    pub worn_m: Vec<f32>,
    pub laid_m: Vec<f32>,
    /// Where the water goes, its discharge, the lakes.
    pub water: Routing,
    /// The rock at the surface (`Rock as u8`; 255 under the sea).
    pub rock: Vec<u8>,
    /// Today's climate run again on the worn land (on the climate's grid).
    pub climate: Climate,
    /// The grids the land was worn on, cells along a face's side.
    pub levels: Vec<usize>,
    /// What each part took, s on the clock.
    pub times: Vec<(String, f64)>,
    /// The books of the wear, a line for each grid and one for the flats.
    pub books: Vec<Books>,
    pub river_q: f32,
    width: (f64, f64),
    depth: (f64, f64),
    /// Stage 4b, each empty with the ice off (`Ice::on`). Today's ice, m
    /// thick, on the ground (`height_m` is the ground under it).
    pub ice_m: Vec<f32>,
    /// The rock the ice carved, m in all, and whether ice ever lay here.
    pub carved_m: Vec<f32>,
    pub ever_ice: Vec<bool>,
    /// The last glacial phase's ice at its furthest, m thick, and its sea.
    pub glacial_ice_m: Vec<f32>,
    pub glacial_sea: Vec<bool>,
    /// The loose cover's top rock (`Rock as u8`) and its thickness, m, and the
    /// rock of the cover under it; `laid_m` is the whole cover.
    pub cover_rock: Vec<u8>,
    pub cover_top_m: Vec<f32>,
    pub cover_below: Vec<u8>,
    /// Whether glacial ice reached the sea, and how many glacial phases there were.
    pub ice_reached_sea: bool,
    pub glacial_phases: usize,
}

/// The books of one part of the 500 m wear, km³.
///
/// - `worn`: rock worn away (by the rivers, the ice, the waves and creep),
///   beneath what loose cover there was;
/// - `land`: loose cover laid and kept, less the front's (by the rivers on
///   their beds, the lakes, the ice's till and moraines, loess, the refill
///   after an ice age, the flats); net of cover worn off again, so that it
///   can fall below 0 where the rivers cut into their own plains;
/// - `to_sea`: what the rivers and the waves brought to the sea;
/// - `front`: what the delta's front laid (`Wear::delta`); with the delta
///   off, what filled the sea's first cell, to 1 m under the sea;
/// - `deep`: what went to the deep and was not laid: with the delta on, what
///   reached the ocean floor deeper than the ice age's sea and the little the
///   front's search leaves over; with it off, what the first cell could not
///   hold and the waves' cut;
/// - `dust`: what the lakes and dry basins could not hold.
#[derive(Clone, Debug, Default)]
pub struct Books {
    pub what: String,
    pub worn_km3: f64,
    pub land_km3: f64,
    pub to_sea_km3: f64,
    pub front_km3: f64,
    pub deep_km3: f64,
    pub dust_km3: f64,
}

/// Each cell of a fine grid's cell on a coarser one.
fn blocks(fine: &Grid, coarse: &Grid) -> Vec<u32> {
    (0..fine.cells()).into_par_iter().map(|c| coarse.cell_of(fine.centre(c)) as u32).collect()
}

/// A field of a fine grid averaged over each cell of a coarser one (`blocks`),
/// each fine cell alike; a coarse cell with none gets `empty`.
fn mean_by(map: &[u32], coarse_cells: usize, field: impl Fn(usize) -> f64, empty: impl Fn(usize) -> f64) -> Vec<f64> {
    let mut sum = vec![0.0f64; coarse_cells];
    let mut count = vec![0u32; coarse_cells];
    for (c, &k) in map.iter().enumerate() {
        sum[k as usize] += field(c);
        count[k as usize] += 1;
    }
    (0..coarse_cells).map(|k| if count[k] > 0 { sum[k] / count[k] as f64 } else { empty(k) }).collect()
}

/// A glacial phase's furthest ice, m, the most it slid, m a year, and what it carved, m.
struct Phase {
    h: Vec<f32>,
    u: Vec<f32>,
    carved: Vec<f32>,
    /// Land when the phase began, at today's sea.
    land: Vec<bool>,
}

/// The ice leaves at the end of a glacial phase: till on the ground it
/// covered, a share of what it carved there, and a moraine ridge along its
/// furthest line, higher where fast ice brought more.
fn end_phase(lv: &mut Level, ph: &Phase, is: &crate::ice::Ice) {
    let n = lv.z.len();
    for c in 0..n {
        if !lv.sea[c] && ph.h[c] > 0.0 {
            let t = (is.till * ph.carved[c] as f64).min(is.till_max_m);
            if t > 0.01 {
                lv.z[c] += t;
                lv.lay(c, t, Rock::Till);
            }
        }
    }
    let grid = &lv.grid;
    let sea = &lv.sea;
    let ridge: Vec<f64> = (0..n)
        .into_par_iter()
        .map(|c| {
            if sea[c] || ph.h[c] > 0.0 {
                return 0.0;
            }
            let u = grid.neighbours(c).all().iter().filter(|&&d| ph.h[d as usize] > 0.0).map(|&d| ph.u[d as usize]).fold(-1.0f32, f32::max);
            if u <= 0.0 {
                return 0.0;
            }
            is.moraine_m * (u as f64 / 100.0).clamp(0.15, 1.0)
        })
        .collect();
    for c in 0..n {
        if ridge[c] > 0.0 {
            lv.z[c] += ridge[c];
            lv.lay(c, ridge[c], Rock::Moraine);
        }
    }
}

/// The waves cut back the land along the sea of the moment, `km_myr` km a
/// Myr for rock of erodibility 1: each coastal cell free of ice is lowered by
/// the share of its width the cliff retreats in `dt`, down to 2 m below the
/// sea at most, so that soft rock is cut into bays while hard rock stands out
/// as headlands. What the waves take goes out to sea: dropped, or with the
/// delta (`Wear::delta`) laid by `front` from the deepest sea beside the
/// cell, as a terrace up to the 2 m below the sea that they cut to.
///
/// With `base_m` above 0 (stage 4c) the waves break on a shallow foreshore:
/// the cut is taken by the depth of the deepest sea beside the cell over
/// `base_m`, at most 1.
fn waves(lv: &mut Level, erod: &[f32], km_myr: f64, dt: f64, base_m: f64, tan: f64) {
    let n = lv.z.len();
    let cell_m = lv.grid.cell_km() * 1000.0;
    // the deepest sea across a side of a cell, and its depth
    let deepest = |lv: &Level, c: usize| -> (u32, f64) {
        let mut best = (NONE, f64::NEG_INFINITY);
        for &d in lv.grid.neighbours(c).sides() {
            if lv.sea[d as usize] && -lv.z[d as usize] > best.1 {
                best = (d, -lv.z[d as usize]);
            }
        }
        best
    };
    let cut: Vec<(f64, u32)> = (0..n)
        .into_par_iter()
        .map(|c| {
            if lv.sea[c] || lv.iced(c) || lv.z[c] <= 0.0 {
                return (0.0, NONE);
            }
            let (to, front) = deepest(lv, c);
            if front == f64::NEG_INFINITY {
                return (0.0, NONE);
            }
            let reach = if base_m > 0.0 { (front / base_m).clamp(0.0, 1.0) } else { 1.0 };
            let f = (km_myr * 1000.0 * dt * erod[c] as f64 * reach / cell_m).min(1.0);
            ((lv.z[c] + 2.0) * f, to)
        })
        .collect();
    let delta = !lv.ocean.is_empty();
    let mut sand: BTreeMap<u32, f64> = BTreeMap::new();
    for c in 0..n {
        let (m, to) = cut[c];
        if m > 0.0 {
            lv.z[c] -= m;
            lv.book(c, -m, Rock::Alluvium);
            let m3 = m * lv.grid.area_km2(c) * 1e6;
            lv.to_sea += m3;
            if delta {
                *sand.entry(to).or_insert(0.0) += m3;
            } else {
                lv.deep += m3;
            }
        }
    }
    // a stack of one cell, with the sea on six of its eight sides, is taken
    // by the waves; an inlet of one cell, with land on six of its eight and
    // not carved by the ice, is closed by the sand the waves drift along the
    // shore: the coast is drawn by its bays, not by single cells
    let around = |c: usize, sea: bool| lv.grid.neighbours(c).all().iter().filter(|&&d| lv.sea[d as usize] == sea).count();
    let change: Vec<i8> = (0..n)
        .into_par_iter()
        .map(|c| {
            if !lv.sea[c] && !lv.iced(c) && lv.z[c] > -2.0 && around(c, true) >= 6 {
                -1
            } else if lv.sea[c] && lv.z[c] > -10.0 && lv.carved[c] < 10.0 && around(c, false) >= 6 {
                1
            } else {
                0
            }
        })
        .collect();
    for c in 0..n {
        match change[c] {
            -1 => {
                let m = lv.z[c] + 2.0;
                lv.z[c] -= m;
                lv.book(c, -m, Rock::Alluvium);
                let m3 = m * lv.grid.area_km2(c) * 1e6;
                lv.to_sea += m3;
                let (to, _) = deepest(lv, c);
                if delta && to != NONE {
                    *sand.entry(to).or_insert(0.0) += m3;
                } else {
                    lv.deep += m3;
                }
            }
            1 => {
                let m = 1.0 - lv.z[c];
                lv.z[c] += m;
                lv.lay(c, m, Rock::Alluvium);
                lv.sea[c] = false;
            }
            _ => {}
        }
    }
    if !sand.is_empty() {
        let mut s = Search::new(n);
        for (&to, &m3) in &sand {
            front(lv, &mut s, to as usize, m3, -2.0, tan);
        }
    }
}

/// Cells under the ice or downstream of it along the water's ways.
fn melt_paths(r: &Routing, h: &[f32], sea: &[bool]) -> Vec<bool> {
    let mut m: Vec<bool> = h.iter().map(|&v| v > 0.0).collect();
    for &c in r.order.iter().rev() {
        let c = c as usize;
        if m[c] {
            let rc = r.rcv[c];
            if rc != NONE && !sea[rc as usize] {
                m[rc as usize] = true;
            }
        }
    }
    m
}

/// The ice on a fine grid from the ice's own (`ice::sheet`): it fills the
/// ground up to the sheet's surface read smoothly, where the sheet lies.
/// Each cell's thickness, m, and its sliding speed, m a year. `to_pg` is each
/// fine cell's cell of the ice's grid (`blocks`).
fn ice_on_fine(pg: &Grid, sh: &crate::ice::Sheet, lv: &Level, is: &crate::ice::Ice, to_pg: &[u32]) -> Vec<(f32, f32)> {
    if is.fine {
        return ice_at_500(pg, sh, lv, is, to_pg);
    }
    (0..lv.z.len())
        .into_par_iter()
        .map(|c| {
            if lv.sea[c] {
                return (0.0, 0.0);
            }
            let (sf, hc, u, warm) = crate::ice::read(pg, sh, lv.grid.centre(c));
            if hc < 2.0 {
                return (0.0, 0.0);
            }
            let hf = (sf as f64 - lv.z[c]).clamp(0.0, is.max_m);
            if hf <= 0.0 {
                return (0.0, 0.0);
            }
            // the balance speed spread across the glacier's width by its depth
            let ub = is.slide * warm as f64 * u as f64 * m::powi(hf / (hc as f64).max(10.0), 2).min(4.0);
            (hf as f32, ub as f32)
        })
        .collect()
}

/// Stage 4c: the ice read at 500 m (`Ice::fine`).
///
/// - **Its surface** is the sheet's, read smoothly; round the sheet, each
///   cell of the ice's grid with no ice gives as its surface the lowest fine
///   ground in it and its eight neighbours (a metre under it, and never above
///   its own surface), so no fine cell is iced by the ice-free cells round it,
///   and the ice thins to its edge over the fine ground: it runs on down the
///   valleys and stops short on the spurs, its edge following the contours.
/// - **Its thickness** is that surface less the fine ground, never below
///   nothing, where any of the four cells it is read from holds ice.
/// - **Its sliding** is gathered where it is thick: each fine cell's share of
///   the flux of its cell of the sheet goes as its thickness to the power
///   `Ice::channel`, smoothed once over its neighbours (a glacier slides
///   fastest along its middle and drags at its sides), and the flux through
///   each cell of the sheet is kept. On a flat bed this is the sheet's own
///   speed; in a valley, the ice in its floor slides fastest and deepens it,
///   so the troughs and fjords come out as wide as the valleys the ice found.
fn ice_at_500(pg: &Grid, sh: &crate::ice::Sheet, lv: &Level, is: &crate::ice::Ice, to_pg: &[u32]) -> Vec<(f32, f32)> {
    let n = lv.z.len();
    let np = pg.cells();
    let grid = &lv.grid;
    // the lowest fine ground in each cell of the ice's grid, and with its neighbours
    let mut low = vec![f64::INFINITY; np];
    for c in 0..n {
        if !lv.sea[c] {
            let k = to_pg[c] as usize;
            low[k] = low[k].min(lv.z[c]);
        }
    }
    let low3: Vec<f64> = (0..np).into_par_iter().map(|k| pg.neighbours(k).all().iter().map(|&d| low[d as usize]).fold(low[k], f64::min)).collect();
    let surf: Vec<f64> = (0..np).map(|k| if sh.h[k] > 0.0 { sh.s[k] as f64 } else { (sh.s[k] as f64).min(low3[k] - 1.0) }).collect();
    let flux: Vec<f64> = (0..np).map(|k| sh.u[k] as f64 * sh.h[k] as f64).collect();
    // the thickness, and the flux a metre of width carries and the share of
    // the base that slides, read smoothly
    let rows: Vec<(f64, f64, f64)> = (0..n)
        .into_par_iter()
        .map(|c| {
            if lv.sea[c] {
                return (0.0, 0.0, 0.0);
            }
            let (cells, w) = pg.stencil(grid.centre(c));
            if !(0..4).any(|k| w[k] > 0.0 && sh.h[cells[k] as usize] > 0.0) {
                return (0.0, 0.0, 0.0);
            }
            let (mut sf, mut q, mut warm) = (0.0f64, 0.0f64, 0.0f64);
            for k in 0..4 {
                let d = cells[k] as usize;
                sf += w[k] as f64 * surf[d];
                q += w[k] as f64 * flux[d];
                warm += w[k] as f64 * sh.warm[d] as f64;
            }
            ((sf - lv.z[c]).clamp(0.0, is.max_m), q, warm)
        })
        .collect();
    // each cell's weight, its thickness to the power, smoothed once over the ice round it
    let pw: Vec<f64> = rows.iter().map(|r| if r.0 > 0.0 { m::powf(r.0, is.channel.max(0.0)) } else { 0.0 }).collect();
    let wt: Vec<f64> = (0..n)
        .into_par_iter()
        .map(|c| {
            if pw[c] <= 0.0 {
                return 0.0;
            }
            let nb = grid.neighbours(c);
            let (mut s, mut k) = (0.0, 0.0);
            for &d in nb.all() {
                if pw[d as usize] > 0.0 {
                    s += pw[d as usize];
                    k += 1.0;
                }
            }
            0.5 * pw[c] + 0.5 * if k > 0.0 { s / k } else { pw[c] }
        })
        .collect();
    // the mean of thickness times weight over each cell of the sheet (all its
    // fine cells, the ice-free too), read smoothly: the flux each carries
    let mut sum = vec![0.0f64; np];
    let mut count = vec![0u32; np];
    for c in 0..n {
        let k = to_pg[c] as usize;
        sum[k] += rows[c].0 * wt[c];
        count[k] += 1;
    }
    let mean: Vec<f32> = (0..np).map(|k| if count[k] > 0 { (sum[k] / count[k] as f64) as f32 } else { 0.0 }).collect();
    (0..n)
        .into_par_iter()
        .map(|c| {
            let hf = rows[c].0;
            if hf <= 0.0 {
                return (0.0, 0.0);
            }
            let m = pg.sample(&mean, grid.centre(c)) as f64;
            let u = if m > 0.0 { rows[c].1 * wt[c] / m } else { 0.0 };
            let ub = (is.slide * rows[c].2 * u).min(3000.0);
            (hf as f32, ub as f32)
        })
        .collect()
}

/// Wears a planet's land (`Settings::wear`).
pub fn wear(p: &Planet) -> Worn {
    let s = &p.settings;
    let ws = &s.wear;
    let strat = Strat::new(p);
    let mut times = Vec::new();
    let t = Instant::now();
    let (run_mm, ev_mm) = water_mm(&p.climate, s.climate.tilt_deg);
    // the same lift spread over however long the rivers work (1 at the
    // default, so that the default planet is as it was to the bit)
    let years = ws.myr_coarse + ws.myr_mid + ws.myr_fine;
    let spread = if years > 0.0 { ws.lift_myr / years } else { 1.0 };
    // (deep time B's rise is already spread over the years: with deep time on
    // the uplift has no other part to spread but the rifts' sinking)
    let spread = if p.rise_m.is_empty() { spread } else { 1.0 };
    let up0: Vec<f32> = uplift(p, ws).into_iter().map(|u| (u as f64 * spread) as f32).collect();
    let mut plan = vec![(p.grid.n, ws.steps_coarse, ws.myr_coarse)];
    for (n, st, myr) in [(ws.n_mid, ws.steps_mid, ws.myr_mid), (ws.n_fine, ws.steps_fine, ws.myr_fine)] {
        if n > plan.last().unwrap().0 {
            plan.push((n, st, myr));
        } else {
            // a grid left out: its wear is done on the one before
            let last = plan.last_mut().unwrap();
            last.1 += st;
            last.2 += myr;
        }
    }
    // stage 4b: the ice, worked out on the plates' grid; the sea's fall in a
    // glacial phase; today's air for the interglacials
    let is = &s.ice;
    let fall = if is.on { s.climate.glacial_sea_m.max(0.0) } else { 0.0 };
    let lapse = s.climate.lapse_c_km;
    let pg = &p.grid;
    let cg = &p.climate.grid;
    let pcentre = if is.on { centres(pg) } else { Vec::new() };
    let today_air = if is.on { ice::air(&p.climate, pg) } else { ice::Air { t: Vec::new(), p: Vec::new(), ground: Vec::new(), aridity: Vec::new(), wind: Vec::new() } };
    let mut sheet_h = vec![0.0f32; if is.on { pg.cells() } else { 0 }];
    let mut reached_sea = false;
    let mut glacial_phases = 0;
    let mut ice_s = 0.0;
    let mut noise = stream(p.seed, 9);
    // stage 4c: the water's draws, one set for each grid
    let wander_seed = stream(p.seed, 11).seed();
    let wander_on = |n: usize| Wander { amount: ws.wander.max(0.0), seed: wander_seed ^ (n as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93) };
    let mut lv: Option<Level> = None;
    let mut last: Option<(Routing, Vec<f32>)> = None;
    let mut books = Vec::new();
    for (li, &(n, steps, myr)) in plan.iter().enumerate() {
        crate::progress::say(format!("the rivers' wear, grid {} of {}", li + 1, plan.len()));
        let tl = Instant::now();
        let mut cur = match (lv.take(), last.take()) {
            (Some(prev), Some((r, erod))) => refine(&prev, &r, &erod, Grid::new(n, s.radius_km), ws, noise.seed()),
            _ => {
                let grid = p.grid.clone();
                let centre = centres(&grid);
                let mut z: Vec<f64> = p.height_m.iter().map(|&v| v as f64).collect();
                let sea: Vec<bool> = z.iter().map(|&v| v <= 0.0).collect();
                // with deep time the plates' land carries the relief its
                // rivers wore on 2 km cells; with `Deep::hand_km` only its
                // broad shape is handed on, and the 500 m wear cuts its own
                // valleys in it, from the noise as without deep time
                let seed = noise.seed();
                let hand = s.deep.on && s.deep.hand_km > 0.0;
                if hand {
                    let land: Vec<bool> = sea.iter().map(|&v| !v).collect();
                    let zf: Vec<f32> = z.iter().map(|&v| v as f32).collect();
                    let spread = crate::deep::Spread::new(&grid, s.deep.hand_km);
                    let broad = spread.within(&grid, &zf, &land);
                    // and the sea floor likewise (part B, `Deep::hand_sea`):
                    // the shelf deep time laid on 2 km cells showed at 500 m
                    // as a stair of 2 km steps
                    let floor = if s.deep.hand_sea { spread.within(&grid, &zf, &sea) } else { Vec::new() };
                    for c in 0..z.len() {
                        if land[c] {
                            z[c] = (broad[c] as f64).max(0.5);
                        } else if !floor.is_empty() {
                            z[c] = (floor[c] as f64).min(-0.5);
                        }
                    }
                }
                if !s.deep.on || hand {
                    roughen(&grid, &centre, &mut z, &sea, ws, seed);
                }
                let nn = grid.cells();
                Level {
                    centre,
                    sea,
                    z,
                    ero: vec![0.0; nn],
                    sed: vec![0.0; nn],
                    up: Vec::new(),
                    runoff: Vec::new(),
                    evap: Vec::new(),
                    load: vec![0.0; nn],
                    kind: vec![Rock::Alluvium as u8; nn],
                    top: vec![0.0; nn],
                    below: vec![Rock::Alluvium as u8; nn],
                    ice: Vec::new(),
                    carved: Vec::new(),
                    ever: Vec::new(),
                    gice: Vec::new(),
                    gsea: Vec::new(),
                    lost: Vec::new(),
                    dust: 0.0,
                    spill: false,
                    spilt: 0.0,
                    blown: Vec::new(),
                    ocean: Vec::new(),
                    deep_m: 0.0,
                    to_sea: 0.0,
                    front: 0.0,
                    front_sed: 0.0,
                    deep: 0.0,
                    grid,
                }
            }
        };
        cur.up = if li == 0 { up0.clone() } else { read(&p.grid, &up0, &cur.grid) };
        // the delta's front ends where the ocean floor begins: the crust that
        // does not float, read on the plates' grid
        if ws.delta {
            cur.ocean = blocks(&cur.grid, pg).iter().map(|&k| !p.kind[k as usize].floats()).collect();
            cur.deep_m = s.climate.glacial_sea_m.max(0.0);
        }
        let area_m2: Vec<f64> = (0..cur.z.len()).map(|c| cur.grid.area_km2(c) * 1e6).collect();
        let sum = |v: &[f32]| -> f64 { v.iter().zip(&area_m2).map(|(&m, &a)| m as f64 * a).sum() };
        let (ero0, sed0) = (sum(&cur.ero), sum(&cur.sed));
        cur.runoff = per_second(&cur.grid, &read(&p.climate.grid, &run_mm, &cur.grid));
        cur.evap = per_second(&cur.grid, &read(&p.climate.grid, &ev_mm, &cur.grid));
        let dt = if steps > 0 { myr / steps as f64 } else { 0.0 };
        let wand = wander_on(n);
        let mut r = None;
        let mut erod = Vec::new();
        // stage 4b: ice on the grids after the first (or on the only one)
        let iced = is.on && (li > 0 || plan.len() == 1);
        let nc = cur.z.len();
        if iced && cur.ice.is_empty() {
            cur.ice = vec![0.0; nc];
            cur.carved = vec![0.0; nc];
            cur.ever = vec![false; nc];
            cur.gice = vec![0.0; nc];
            cur.gsea = cur.sea.clone();
        }
        let cycles = if !iced {
            0
        } else if plan.len() == 3 {
            if li == 1 { is.cycles.div_ceil(2) } else { is.cycles / 2 }
        } else {
            is.cycles
        };
        let sched = ice::schedule(steps.max(1), cycles, is.glacial_share);
        let falls = ice::falls(&sched, fall, is.sawtooth);
        // how far the sea stands below today's in the step being worn, m
        let mut sea_fall = 0.0f64;
        let to_pg = if iced { blocks(&cur.grid, pg) } else { Vec::new() };
        let mut glacial = false;
        let mut gair: Option<ice::Air> = None;
        // stage 4c: the interglacials' air, run on the land as it stands (or
        // the plates' climate, as stage 4b had it)
        let mut iair: Option<ice::Air> = None;
        let one = iced && is.one_climate;
        // today's climate run again on the land as it stands: its runoff and
        // evaporation on this grid, and its air on the ice's grid
        let to_cg = if iced { blocks(&cur.grid, cg) } else { Vec::new() };
        let today_on = |lv: &Level| {
            let h: Vec<f32> = mean_by(&to_cg, cg.cells(), |c| lv.z[c], |k| p.climate.height_m[k] as f64).iter().map(|&v| v as f32).collect();
            let cl = climate::run(cg, &h, &s.climate, s.climate.warmth_c);
            let (r, e) = water_mm(&cl, s.climate.tilt_deg);
            (per_second(&lv.grid, &read(cg, &r, &lv.grid)), per_second(&lv.grid, &read(cg, &e, &lv.grid)), ice::air(&cl, pg))
        };
        if one && sched.first().is_some_and(|&g| !g) {
            let (r, e, a) = today_on(&cur);
            cur.runoff = r;
            cur.evap = e;
            iair = Some(a);
        }
        let mut phase: Option<Phase> = None;
        // deep time: the land rebounds as it is worn here too, as it did in
        // every era before (`Deep::fine_rebound`)
        let dp = &s.deep;
        let flex = if dp.on && dp.fine_rebound && dp.rebound > 0.0 { Some(crate::deep::Spread::new(&cur.grid, dp.flex_km)) } else { None };
        // (what rose or sank by the plates' rule, the uplift, is the crust's
        // own height and is not rebounded: deep time B)
        let lifted = dp.rise;
        let rebound = |lv: &mut Level, before: &[f64]| {
            if let Some(sp) = &flex {
                let dz: Vec<f32> = (0..lv.z.len()).map(|c| (lv.z[c] - before[c] - if lifted && !lv.sea[c] { lv.up[c] as f64 * dt } else { 0.0 }) as f32).collect();
                let land: Vec<bool> = lv.sea.iter().map(|&v| !v).collect();
                let up = sp.within(&lv.grid, &dz, &land);
                for c in 0..lv.z.len() {
                    if land[c] {
                        lv.z[c] -= dp.rebound * up[c] as f64;
                    }
                }
            }
        };
        // the land shown as it is worn, to whoever watches (`shown`)
        let mut to_film: Vec<u32> = Vec::new();
        for (si, &g) in sched.iter().enumerate() {
            if g != glacial {
                if g {
                    // into an ice age: the colder world run on the land as it
                    // stands, and the sea lower by its fall
                    let was_land: Vec<bool> = cur.sea.iter().map(|&v| !v).collect();
                    let h: Vec<f32> = mean_by(&to_cg, cg.cells(), |c| cur.z[c], |k| p.climate.height_m[k] as f64).iter().map(|&v| v as f32).collect();
                    let gl = climate::glacial(cg, &h, &s.climate);
                    let (gr, ge) = water_mm(&gl.climate, s.climate.tilt_deg);
                    cur.runoff = per_second(&cur.grid, &read(cg, &gr, &cur.grid));
                    cur.evap = per_second(&cur.grid, &read(cg, &ge, &cur.grid));
                    gair = Some(ice::air(&gl.climate, pg));
                    sea_fall = falls[si];
                    for c in 0..nc {
                        cur.z[c] += sea_fall;
                        if cur.sea[c] && cur.z[c] > 0.0 {
                            cur.sea[c] = false;
                        }
                    }
                    phase = Some(Phase { h: vec![0.0; nc], u: vec![0.0; nc], carved: vec![0.0; nc], land: was_land });
                    glacial_phases += 1;
                } else {
                    // out of it: what the ice leaves, and the sea back where it was
                    let ph = phase.take().unwrap();
                    end_phase(&mut cur, &ph, is);
                    cur.gice = ph.h;
                    cur.gsea = cur.sea.clone();
                    for c in 0..nc {
                        cur.z[c] -= sea_fall;
                        cur.ice[c] = 0.0;
                    }
                    sea_fall = 0.0;
                    // the sea rises into the valleys the rivers cut to its
                    // lower level; the mud of the estuaries and marshes fills
                    // back what it drowns shallowly, so the deep valleys stay
                    // drowned (rias) and the plains between them come back.
                    // With `Ice::river_fill` nothing is raised here: the
                    // rivers now reach the sea at their valleys' heads, and
                    // their load fills the valleys from there by the front
                    if is.fill_m > 0.0 && !is.river_fill {
                        let mut wet = cur.sea.clone();
                        drown(&cur.grid, &cur.z, &[], &mut wet);
                        for c in 0..nc {
                            if wet[c] && !cur.sea[c] && ph.land[c] && cur.z[c] > -is.fill_m && cur.gice[c] <= 0.0 {
                                let m = 1.0 - cur.z[c];
                                cur.z[c] += m;
                                cur.lay(c, m, Rock::Alluvium);
                            }
                        }
                    }
                    if one {
                        let (r, e, a) = today_on(&cur);
                        cur.runoff = r;
                        cur.evap = e;
                        iair = Some(a);
                    } else {
                        cur.runoff = per_second(&cur.grid, &read(cg, &run_mm, &cur.grid));
                        cur.evap = per_second(&cur.grid, &read(cg, &ev_mm, &cur.grid));
                    }
                }
                glacial = g;
            } else if g && falls[si] != sea_fall {
                // the sawtooth (`Ice::sawtooth`): the sea falls further as
                // the world's ice grows through the phase
                let more = falls[si] - sea_fall;
                for c in 0..nc {
                    cur.z[c] += more;
                    if cur.sea[c] && cur.z[c] > 0.0 {
                        cur.sea[c] = false;
                    }
                }
                sea_fall = falls[si];
            }
            drown(&cur.grid, &cur.z, &cur.ice, &mut cur.sea);
            erod = erodibility(&cur, &strat);
            let z_step = if flex.is_some() { cur.z.clone() } else { Vec::new() };
            if !iced {
                let rr = route(&cur.grid, &cur.centre, &cur.z, &cur.sea, &cur.runoff, &cur.evap, ws.lake_min_m, wand);
                if steps > 0 && dt > 0.0 {
                    erode(&mut cur, &rr, &erod, ws, dt, None);
                    rebound(&mut cur, &z_step);
                }
                shown::step(p, &cur, &rr, &mut to_film, (li + 1, plan.len()), (si + 1, sched.len()), glacial);
                r = Some(rr);
                continue;
            }
            // the ice on its own grid, from the ground's mean and the sea
            let ti = Instant::now();
            let air = if glacial { gair.as_ref().unwrap() } else { iair.as_ref().unwrap_or(&today_air) };
            let bed = mean_by(&to_pg, pg.cells(), |c| cur.z[c], |k| p.height_m[k] as f64 + if glacial { sea_fall } else { 0.0 });
            let seaf = mean_by(&to_pg, pg.cells(), |c| cur.sea[c] as u8 as f64, |k| (p.height_m[k] <= 0.0) as u8 as f64);
            let psea: Vec<bool> = seaf.iter().map(|&v| v > 0.5).collect();
            let sh = ice::sheet(pg, &pcentre, &bed, &psea, air, &sheet_h, is, lapse);
            sheet_h.clone_from(&sh.h);
            // on this grid: the ice fills the ground up to its surface, and
            // carves as it slides, no deeper than the floor
            let rows = ice_on_fine(pg, &sh, &cur, is, &to_pg);
            let floor = is.floor_m + if glacial { sea_fall } else { 0.0 };
            let yr = dt * 1e6;
            let mut hf: Vec<f32> = rows.iter().map(|v| v.0).collect();
            let mut debris = vec![0.0f64; nc];
            for c in 0..nc {
                if hf[c] <= 0.0 {
                    continue;
                }
                let e = (is.carve * rows[c].1 as f64 * yr).min((cur.z[c] - floor).max(0.0)).min((is.deepest_m - cur.carved[c] as f64).max(0.0));
                if e > 0.0 {
                    cur.z[c] -= e;
                    cur.book(c, -e, Rock::Alluvium);
                    cur.carved[c] += e as f32;
                    debris[c] = (1.0 - is.till) * e * cur.grid.area_km2(c) * 1e6;
                    hf[c] += e as f32;
                }
                cur.ever[c] = true;
                if let Some(ph) = phase.as_mut() {
                    ph.h[c] = ph.h[c].max(hf[c]);
                    ph.u[c] = ph.u[c].max(rows[c].1);
                    ph.carved[c] += e.max(0.0) as f32;
                    if !reached_sea && cur.grid.neighbours(c).all().iter().any(|&d| cur.sea[d as usize]) {
                        reached_sea = true;
                    }
                }
            }
            ice_s += ti.elapsed().as_secs_f64();
            // the water runs over the ice's surface and leaves from its snouts
            let ze: Vec<f64> = (0..nc).map(|c| cur.z[c] + hf[c] as f64).collect();
            let rr = route(&cur.grid, &cur.centre, &ze, &cur.sea, &cur.runoff, &cur.evap, ws.lake_min_m, wand);
            drop(ze);
            let melt = melt_paths(&rr, &hf, &cur.sea);
            if steps > 0 && dt > 0.0 {
                erode(&mut cur, &rr, &erod, ws, dt, Some(&Step { h: &hf, debris: &debris, melt: &melt }));
            }
            cur.ice = hf;
            if steps > 0 && dt > 0.0 && is.wave_km > 0.0 {
                waves(&mut cur, &erod, is.wave_km, dt, is.wave_base_m, m::tan(ws.front_deg.to_radians()));
            }
            // loess: silt blown off the bare outwash in a glacial world, more where it is dry
            if glacial && dt > 0.0 && is.loess_m > 0.0 {
                let t_loess = Instant::now();
                let src0 = mean_by(&to_pg, pg.cells(), |c| (!cur.sea[c] && cur.ice[c] <= 0.0 && cur.kind[c] == Rock::Outwash as u8 && cur.top[c] >= 0.5) as u8 as f64, |_| 0.0);
                let src: Vec<f32> = (0..pg.cells()).map(|k| (src0[k] * (0.3 + 0.7 * (1.2 - air.aridity[k] as f64).clamp(0.0, 1.0))) as f32).collect();
                let dust = ice::dust(pg, &src, air, is);
                let lay: Vec<f64> = (0..nc)
                    .into_par_iter()
                    .map(|c| if cur.sea[c] || cur.ice[c] > 0.0 || rr.lake[c] != NONE { 0.0 } else { is.loess_m * dt * pg.sample(&dust, cur.grid.centre(c)) as f64 })
                    .collect();
                for c in 0..nc {
                    if lay[c] > 1e-3 {
                        cur.z[c] += lay[c];
                        cur.lay(c, lay[c], Rock::Loess);
                    }
                }
                ice_s += t_loess.elapsed().as_secs_f64();
            }
            if steps > 0 && dt > 0.0 {
                rebound(&mut cur, &z_step);
            }
            shown::step(p, &cur, &rr, &mut to_film, (li + 1, plan.len()), (si + 1, sched.len()), glacial);
            r = Some(rr);
        }
        times.push((format!("wear at n {n}"), tl.elapsed().as_secs_f64()));
        let laid = sum(&cur.sed) - sed0;
        books.push(Books {
            what: format!("the wear at n {n}, {myr} Myr"),
            worn_km3: (sum(&cur.ero) - ero0) * 1e-9,
            land_km3: (laid - cur.front_sed) * 1e-9,
            to_sea_km3: cur.to_sea * 1e-9,
            front_km3: cur.front * 1e-9,
            deep_km3: cur.deep * 1e-9,
            dust_km3: cur.dust * 1e-9,
        });
        last = Some((r.unwrap(), erod));
        lv = Some(cur);
    }
    if is.on {
        times.push(("the ice, within the wear".into(), ice_s));
    }
    let mut lv = lv.unwrap();
    // the climate again, on the worn land
    let tc = Instant::now();
    let h32: Vec<f32> = lv.z.iter().map(|&v| v as f32).collect();
    let mean = block_mean(&lv.grid, &h32, cg);
    let mut climate = climate::run(cg, &mean, &s.climate, s.climate.warmth_c);
    // with the glacial maximum's ice that lingers, as `make` has today's
    let glacial = climate::glacial(cg, &mean, &s.climate);
    climate::linger(&mut climate, &glacial, &s.climate);
    times.push(("climate again".into(), tc.elapsed().as_secs_f64()));
    // the water as it now stands
    let tw = Instant::now();
    let (run2, ev2) = water_mm(&climate, s.climate.tilt_deg);
    lv.runoff = per_second(&lv.grid, &read(cg, &run2, &lv.grid));
    lv.evap = per_second(&lv.grid, &read(cg, &ev2, &lv.grid));
    // today's ice caps, with their thickness on the ground, from today's
    // climate on the worn land: they fill the hollows of their own surface,
    // so that no lake lies on them, and their meltwater leaves from their snouts
    let ice_m: Vec<f32> = if is.on {
        let ti = Instant::now();
        let n = lv.z.len();
        drown(&lv.grid, &lv.z, &[], &mut lv.sea);
        let to_pg = blocks(&lv.grid, pg);
        let bed = mean_by(&to_pg, pg.cells(), |c| lv.z[c], |k| p.height_m[k] as f64);
        let seaf = mean_by(&to_pg, pg.cells(), |c| lv.sea[c] as u8 as f64, |k| (p.height_m[k] <= 0.0) as u8 as f64);
        let psea: Vec<bool> = seaf.iter().map(|&v| v > 0.5).collect();
        let sh = ice::sheet(pg, &pcentre, &bed, &psea, &ice::air(&climate, pg), &sheet_h, is, lapse);
        let mut h: Vec<f32> = ice_on_fine(pg, &sh, &lv, is, &to_pg).iter().map(|v| v.0).collect();
        let ze: Vec<f64> = (0..n).map(|c| lv.z[c] + h[c] as f64).collect();
        // a hollow that holds any ice is the ice's, all of it: it flows into
        // the dips between its tongues rather than leaving a lake there
        let fl = flood(&lv.grid, &lv.centre, &ze, &lv.sea, Wander::NONE);
        let ids = fl.hollow.iter().filter(|&&v| v != NONE).map(|&v| v as usize + 1).max().unwrap_or(0);
        let mut icy = vec![false; ids];
        for c in 0..n {
            if h[c] > 0.0 && fl.hollow[c] != NONE {
                icy[fl.hollow[c] as usize] = true;
            }
        }
        for c in 0..n {
            let in_icy = fl.hollow[c] != NONE && icy[fl.hollow[c] as usize] && fl.fill[c] - ze[c] >= 0.5 * ws.lake_min_m;
            if (h[c] > 0.0 || in_icy) && fl.fill[c] > ze[c] {
                h[c] += (fl.fill[c] - ze[c] + ws.lake_min_m) as f32;
            }
        }
        for c in 0..n {
            if h[c] > 0.0 {
                lv.ever[c] = true;
            }
        }
        times.push(("today's ice".into(), ti.elapsed().as_secs_f64()));
        h
    } else {
        Vec::new()
    };
    let mut ice_m = ice_m;
    let wand = wander_on(lv.grid.n);
    drown(&lv.grid, &lv.z, &ice_m, &mut lv.sea);
    let mut water = if ice_m.is_empty() {
        route(&lv.grid, &lv.centre, &lv.z, &lv.sea, &lv.runoff, &lv.evap, ws.lake_min_m, wand)
    } else {
        let ze: Vec<f64> = (0..lv.z.len()).map(|c| lv.z[c] + ice_m[c] as f64).collect();
        route(&lv.grid, &lv.centre, &ze, &lv.sea, &lv.runoff, &lv.evap, ws.lake_min_m, wand)
    };
    // a lake the routing still finds against the ice (dammed by tongues the
    // hollows' filling raised) is the ice's too: it fills it and the water
    // is routed again
    if !ice_m.is_empty() {
        let n = lv.z.len();
        for _ in 0..4 {
            let nl = water.lake.iter().filter(|&&v| v != NONE).map(|&v| v as usize + 1).max().unwrap_or(0);
            let mut icy = vec![false; nl];
            for c in 0..n {
                if water.lake[c] != NONE && ice_m[c] > 0.0 {
                    icy[water.lake[c] as usize] = true;
                }
            }
            if !icy.iter().any(|&v| v) {
                break;
            }
            for c in 0..n {
                if water.lake[c] != NONE && icy[water.lake[c] as usize] {
                    let top = water.surface[c] + ws.lake_min_m;
                    ice_m[c] = ice_m[c].max((top - lv.z[c]) as f32);
                    lv.ever[c] = true;
                }
            }
            let ze: Vec<f64> = (0..n).map(|c| lv.z[c] + ice_m[c] as f64).collect();
            water = route(&lv.grid, &lv.centre, &ze, &lv.sea, &lv.runoff, &lv.evap, ws.lake_min_m, wand);
        }
    }
    // flats and the dry hollows of closed basins are filled to their water's
    // surface, as their sediment would: so the ground is the water's surface
    // wherever there is no lake (on the ice, the ice's surface is raised)
    let mut flats = 0.0f64;
    for c in 0..lv.z.len() {
        if !lv.sea[c] && water.lake[c] == NONE {
            let on_ice = !ice_m.is_empty() && ice_m[c] > 0.0;
            if on_ice {
                let top = lv.z[c] + ice_m[c] as f64;
                if water.surface[c] > top {
                    ice_m[c] += (water.surface[c] - top) as f32;
                }
                water.surface[c] = lv.z[c] + ice_m[c] as f64;
                continue;
            }
            if water.surface[c] > lv.z[c] {
                let lay = water.surface[c] - lv.z[c];
                lv.z[c] = water.surface[c];
                lv.lay(c, lay, Rock::Alluvium);
                flats += lay * lv.grid.area_km2(c) * 1e6;
            }
            water.surface[c] = lv.z[c];
        }
    }
    // the floods' small steps can leave a cell a few mm below the one its
    // water goes to (a closed hollow's floor, flooded from its lake, may
    // stand a hair above the rim's ground outside it): raised to it, down the
    // drainage from the sea up, so that no surface rises downstream
    for k in 0..water.order.len() {
        let c = water.order[k] as usize;
        let r = water.rcv[c];
        if water.lake[c] != NONE || r == NONE || lv.sea[r as usize] {
            continue;
        }
        let below = water.surface[r as usize];
        if below > water.surface[c] {
            if !ice_m.is_empty() && ice_m[c] > 0.0 {
                ice_m[c] = (below - lv.z[c]) as f32;
            } else {
                let lay = below - lv.z[c];
                lv.lay(c, lay, Rock::Alluvium);
                lv.z[c] = below;
                flats += lay * lv.grid.area_km2(c) * 1e6;
            }
            water.surface[c] = below;
        }
    }
    times.push(("water".into(), tw.elapsed().as_secs_f64()));
    books.push(Books { what: "the flats filled to their water".into(), land_km3: flats * 1e-9, ..Books::default() });
    let tr = Instant::now();
    let rock: Vec<u8> = (0..lv.z.len())
        .into_par_iter()
        .map(|c| {
            if lv.sea[c] {
                return 255;
            }
            if let Some(r) = lv.cover(c) {
                return r as u8;
            }
            let st = strat.stack(lv.centre[c].map(|v| v as f64));
            st.at(lv.ero[c]).map_or(255, |k| st.layer[k].rock as u8)
        })
        .collect();
    let before_m = read(&p.grid, &p.height_m, &lv.grid);
    times.push(("rock at the surface".into(), tr.elapsed().as_secs_f64()));
    times.push(("all".into(), t.elapsed().as_secs_f64()));
    let (cover_rock, cover_top_m, cover_below) = if is.on { (std::mem::take(&mut lv.kind), std::mem::take(&mut lv.top), std::mem::take(&mut lv.below)) } else { (Vec::new(), Vec::new(), Vec::new()) };
    Worn {
        ice_m,
        carved_m: std::mem::take(&mut lv.carved),
        ever_ice: std::mem::take(&mut lv.ever),
        glacial_ice_m: std::mem::take(&mut lv.gice),
        glacial_sea: std::mem::take(&mut lv.gsea),
        cover_rock,
        cover_top_m,
        cover_below,
        ice_reached_sea: reached_sea,
        glacial_phases,
        height_m: lv.z.iter().map(|&v| v as f32).collect(),
        before_m,
        worn_m: lv.ero,
        laid_m: lv.sed,
        water,
        rock,
        climate,
        levels: plan.iter().map(|v| v.0).collect(),
        times,
        books,
        river_q: ws.river_q as f32,
        width: (ws.width_a, ws.width_b),
        depth: (ws.depth_c, ws.depth_f),
        sea: lv.sea,
        grid: lv.grid,
    }
}

/// A field of a fine grid averaged over each cell of a coarser one, by area.
pub fn block_mean(fine: &Grid, field: &[f32], coarse: &Grid) -> Vec<f32> {
    let mut sum = vec![0.0f64; coarse.cells()];
    let mut wt = vec![0.0f64; coarse.cells()];
    for c in 0..fine.cells() {
        let k = coarse.cell_of(fine.centre(c));
        let a = fine.area_km2(c);
        sum[k] += field[c] as f64 * a;
        wt[k] += a;
    }
    (0..coarse.cells()).map(|k| if wt[k] > 0.0 { (sum[k] / wt[k]) as f32 } else { fine.sample(field, coarse.centre(k)) }).collect()
}

impl Worn {
    pub fn is_land(&self, c: usize) -> bool {
        !self.sea[c]
    }

    pub fn is_lake(&self, c: usize) -> bool {
        self.water.lake[c] != NONE
    }

    /// A river: land not under a lake, with at least `Wear::river_q`.
    pub fn is_river(&self, c: usize) -> bool {
        self.is_land(c) && !self.is_lake(c) && self.water.q[c] >= self.river_q
    }

    /// A river's width and depth, m, from its discharge.
    pub fn width_m(&self, c: usize) -> f32 {
        (self.width.0 * m::powf(self.water.q[c] as f64, self.width.1)) as f32
    }

    pub fn depth_m(&self, c: usize) -> f32 {
        (self.depth.0 * m::powf(self.water.q[c] as f64, self.depth.1)) as f32
    }

    /// The rock under a river's banks: the rock at the surface.
    pub fn bank_rock(&self, c: usize) -> Option<Rock> {
        Rock::ALL.get(self.rock[c] as usize).copied()
    }

    /// The layers under a cell, read smoothly, and how deep the worn surface
    /// stands in them, m.
    pub fn stack(&self, p: &Planet, c: usize) -> (Stack, f32) {
        (Strat::new(p).stack(self.grid.centre(c)), self.worn_m[c])
    }

    /// The most of a rich within `reach_m` of the surface (under any alluvium).
    pub fn within(&self, p: &Planet, c: usize, r: Rich, reach_m: f32) -> u8 {
        let reach = reach_m - self.laid_m[c].max(0.0);
        if reach <= 0.0 {
            return 0;
        }
        let (st, d) = self.stack(p, c);
        st.within(d, r, reach)
    }

    /// The layer at the worn surface (the bedrock under any alluvium).
    pub fn bedrock(&self, p: &Planet, c: usize) -> Option<Layer> {
        let (st, d) = self.stack(p, c);
        st.at(d).map(|k| st.layer[k])
    }

    /// Where a cell's water ends: a sea cell, or a closed lake's or a playa's
    /// cell; `NONE` if it goes round in a loop (which it never should).
    pub fn end_of(&self, c: usize) -> u32 {
        let mut c = c;
        for _ in 0..self.grid.cells() {
            let r = self.water.rcv[c];
            if r == NONE {
                return c as u32;
            }
            if !self.is_land(r as usize) {
                return r;
            }
            c = r as usize;
        }
        NONE
    }

    /// A fingerprint of the worn heights, the water's ways, its discharge and
    /// the lakes, to tell two worn planets apart.
    pub fn fingerprint(&self) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        let mut eat = |bytes: &[u8]| {
            for &b in bytes {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01B3);
            }
        };
        let w = &self.water;
        for c in 0..self.grid.cells() {
            eat(&self.height_m[c].to_bits().to_le_bytes());
            eat(&self.worn_m[c].to_bits().to_le_bytes());
            eat(&self.laid_m[c].to_bits().to_le_bytes());
            eat(&w.rcv[c].to_le_bytes());
            eat(&w.q[c].to_bits().to_le_bytes());
            eat(&w.lake[c].to_le_bytes());
            eat(&[self.rock[c]]);
        }
        for &c in &w.order {
            eat(&c.to_le_bytes());
        }
        for l in &w.lakes {
            eat(&l.outlet.to_le_bytes());
            eat(&l.level_m.to_bits().to_le_bytes());
            eat(&l.area_km2.to_bits().to_le_bytes());
            eat(&[l.salt as u8, l.playa as u8]);
        }
        self.climate.eat(&mut eat);
        // stage 4b's fields, only with the ice on, so that with it off the
        // fingerprint is stage 4a's
        if !self.ice_m.is_empty() {
            for c in 0..self.grid.cells() {
                eat(&self.ice_m[c].to_bits().to_le_bytes());
                eat(&self.carved_m[c].to_bits().to_le_bytes());
                eat(&self.glacial_ice_m[c].to_bits().to_le_bytes());
                eat(&self.cover_top_m[c].to_bits().to_le_bytes());
                eat(&[self.ever_ice[c] as u8, self.glacial_sea[c] as u8, self.cover_rock[c], self.cover_below[c]]);
            }
            eat(&[self.ice_reached_sea as u8, self.glacial_phases as u8]);
        }
        h
    }

    /// Today's ice on a cell, m thick.
    pub fn ice(&self, c: usize) -> f32 {
        self.ice_m.get(c).copied().unwrap_or(0.0)
    }

    pub fn is_ice(&self, c: usize) -> bool {
        self.ice(c) > 0.0
    }

    /// What is wrong with the water, by the rules every planet's water is to
    /// keep (docs/designs/globe.md at the tag v0.6.0, stage 4a), as a list; empty when all is well.
    pub fn faults(&self) -> Vec<String> {
        let n = self.grid.cells();
        let w = &self.water;
        let mut out = Vec::new();
        // 1. every land cell drains to the sea, a lake or a closed basin, with
        // no loop: every land cell is in the order, after where its water goes
        let mut pos = vec![NONE; n];
        for (k, &c) in w.order.iter().enumerate() {
            pos[c as usize] = k as u32;
        }
        let (mut lost, mut back, mut stuck) = (0, 0, 0);
        for c in 0..n {
            if !self.is_land(c) {
                continue;
            }
            if pos[c] == NONE {
                lost += 1;
                continue;
            }
            let r = w.rcv[c];
            if r != NONE && self.is_land(r as usize) && pos[r as usize] >= pos[c] {
                back += 1;
            }
            if r == NONE {
                // the water ends here: a closed lake, or a playa's lowest cell
                let l = w.lake[c];
                let closed = l != NONE && w.lakes[l as usize].outlet == NONE;
                let low = self.grid.neighbours(c).all().iter().all(|&d| !self.is_land(d as usize) || w.surface[d as usize] >= w.surface[c]);
                if !closed && !(l == NONE && low) {
                    stuck += 1;
                }
            }
        }
        if lost > 0 {
            out.push(format!("{lost} land cells drain nowhere"));
        }
        if back > 0 {
            out.push(format!("{back} land cells drain to a cell not before them in the order (a loop)"));
        }
        if stuck > 0 {
            out.push(format!("{stuck} land cells end their water where there is no closed lake or basin"));
        }
        // 2. a lake that spills has one outlet, at the lowest point of its rim;
        // a closed lake has none
        let nl = w.lakes.len();
        let mut rim_low = vec![f64::INFINITY; nl];
        let mut exits = vec![0u32; nl];
        let mut wrong_exit = vec![0u32; nl];
        for c in 0..n {
            let l = w.lake[c];
            if l == NONE {
                continue;
            }
            let lu = l as usize;
            for &d in self.grid.neighbours(c).all() {
                let du = d as usize;
                if w.lake[du] != l && self.is_land(du) {
                    rim_low[lu] = rim_low[lu].min(w.surface[du]);
                }
            }
            let r = w.rcv[c];
            if r != NONE && w.lake[r as usize] != l {
                exits[lu] += 1;
                if r != w.lakes[lu].outlet {
                    wrong_exit[lu] += 1;
                }
            }
        }
        let (mut bad_outlet, mut bad_rim, mut closed_exit, mut many) = (0, 0, 0, 0);
        for l in 0..nl {
            let lk = &w.lakes[l];
            if lk.outlet == NONE {
                if exits[l] > 0 {
                    closed_exit += 1;
                }
                continue;
            }
            if wrong_exit[l] > 0 {
                many += 1;
            }
            let o = lk.outlet as usize;
            if self.is_lake(o) || !self.is_land(o) {
                bad_outlet += 1;
            }
            if rim_low[l].is_finite() && w.surface[o] > rim_low[l] + 0.01 {
                bad_rim += 1;
            }
        }
        if bad_outlet > 0 {
            out.push(format!("{bad_outlet} lakes spill through a cell that is not dry land"));
        }
        if many > 0 {
            out.push(format!("{many} lakes spill through more than their one outlet"));
        }
        if bad_rim > 0 {
            out.push(format!("{bad_rim} lakes spill above the lowest point of their rim"));
        }
        if closed_exit > 0 {
            out.push(format!("{closed_exit} closed lakes have an outlet"));
        }
        // 3. along a river the water's surface never rises downstream, and the
        // ground is the water's surface wherever there is no lake: no pool hidden
        let (mut rises, mut hidden) = (0, 0);
        for c in 0..n {
            if !self.is_land(c) {
                continue;
            }
            if !self.is_lake(c) && (w.surface[c] - self.height_m[c] as f64 - self.ice(c) as f64).abs() > 0.01 {
                hidden += 1;
            }
            let r = w.rcv[c];
            if r == NONE {
                continue;
            }
            let below = if self.is_land(r as usize) { w.surface[r as usize] } else { 0.0 };
            if below > w.surface[c] + 1e-6 {
                rises += 1;
            }
        }
        if rises > 0 {
            out.push(format!("{rises} cells where the water's surface rises downstream"));
        }
        if hidden > 0 {
            out.push(format!("{hidden} dry cells whose water stands above or below the ground"));
        }
        // 4. every river goes on into a river, a lake or the sea, or ends where
        // its water ends, in a closed basin: none stops on dry land
        let mut vanish = 0;
        for c in 0..n {
            if !self.is_river(c) {
                continue;
            }
            let r = w.rcv[c];
            if r == NONE {
                continue;
            }
            let ru = r as usize;
            if !(self.is_river(ru) || self.is_lake(ru) || !self.is_land(ru) || w.rcv[ru] == NONE) {
                vanish += 1;
            }
        }
        if vanish > 0 {
            out.push(format!("{vanish} rivers stop on dry land"));
        }
        // 5. a river's mouth meets the coast: its last cell touches the sea, at
        // the sea's level or above
        let mut sunk = 0;
        for c in 0..n {
            if self.is_river(c) && w.rcv[c] != NONE && !self.is_land(w.rcv[c] as usize) && w.surface[c] < 0.0 {
                sunk += 1;
            }
        }
        if sunk > 0 {
            out.push(format!("{sunk} river mouths below the sea"));
        }
        out
    }
}
