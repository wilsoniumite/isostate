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
//! Every loop over cells that is parallel works out each cell from the state
//! before it, and the flood and the passes along the drainage run in one
//! order, so the same planet comes out in any number of threads.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::time::Instant;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::climate::{self, Climate, thornthwaite};
use crate::grid::{Grid, V3};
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
struct Flood {
    fill: Vec<f64>,
    rcv: Vec<u32>,
    order: Vec<u32>,
    hollow: Vec<u32>,
    outlet: Vec<u32>,
}

/// The rise the flood gives each cell it raises over the one it came from, m:
/// enough to order the cells, too little to see.
const EPS: f64 = 1e-4;

fn flood(grid: &Grid, centre: &[[f32; 3]], z: &[f64], sea: &[bool]) -> Flood {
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
        let mut best = (0.0f64, NONE);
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
            let s = (fill[c] - fd) / dist_m(centre, c, du, rk);
            if s > best.0 {
                best = (s, d);
            }
        }
        rcv[c] = best.1;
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
pub fn route(grid: &Grid, centre: &[[f32; 3]], z: &[f64], sea: &[bool], runoff: &[f32], evap: &[f32], lake_min_m: f64) -> Routing {
    let n = z.len();
    let rk = grid.radius_km;
    let fl = flood(grid, centre, z, sea);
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
                let mut best = (0.0f64, NONE);
                for &d in nb.all() {
                    let du = d as usize;
                    if state[du] != 2 || hollow[du] != h || surface[du] >= surface[c] {
                        continue;
                    }
                    let s = (surface[c] - surface[du]) / dist_m(centre, c, du, rk);
                    if s > best.0 {
                        best = (s, d);
                    }
                }
                rcv[c] = best.1;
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
            let lat = g.centre(c)[2].clamp(-1.0, 1.0).asin();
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
    (0..p.grid.cells())
        .into_par_iter()
        .map(|c| {
            let past = p.past_of(c);
            let mut g = 0.0f64;
            let mut rift = 0.0f64;
            for j in 0..3.min(e) {
                let w = 0.5f64.powi(j as i32);
                g += past[e - 1 - j].gain_qkm as f64 / 4.0 * w;
                if j < 2 && past[e - 1 - j].what == What::Rift {
                    rift = rift.max(w);
                }
            }
            // a volcanic island of the ocean floor does not rise: its pile is
            // already in its height, and the sea wears it
            let up = if p.kind[c] == Kind::Continent { (ws.uplift * g).min(ws.uplift_max) } else { 0.0 };
            (up - ws.subside * rift) as f32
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
            if lv.sed[c] > 1.0 {
                return Rock::Alluvium.erodibility();
            }
            let p = lv.centre[c].map(|v| v as f64);
            let st = strat.stack(p);
            st.at(lv.ero[c]).map_or(1.0, |k| st.layer[k].rock.erodibility())
        })
        .collect()
}

/// Takes a change of height into the books: a fall wears the alluvium first
/// and then the rock, a rise lays alluvium.
fn book(ero: &mut f32, sed: &mut f32, change: f64) {
    if change < 0.0 {
        let take = (*sed as f64).min(-change);
        *sed -= take as f32;
        *ero += (-change - take) as f32;
    } else {
        *sed += change as f32;
    }
}

/// One step of wear over `dt` Myr on the routing `r` of the land as it stands.
fn erode(lv: &mut Level, r: &Routing, erod: &[f32], ws: &Wear, dt: f64) {
    let n = lv.z.len();
    let rk = lv.grid.radius_km;
    let mut vol = vec![0.0f64; n];
    for &c in &r.order {
        let c = c as usize;
        let a_m2 = lv.grid.area_km2(c) * 1e6;
        let lifted = lv.z[c] + lv.up[c] as f64 * dt;
        let rc = r.rcv[c];
        let mut zn = lifted;
        if r.lake[c] == NONE && rc != NONE {
            let rc = rc as usize;
            let base = if lv.sea[rc] {
                0.0
            } else if r.lake[rc] != NONE {
                r.lakes[r.lake[rc] as usize].level_m
            } else {
                lv.z[rc]
            };
            let d = dist_m(&lv.centre, c, rc, rk);
            let f = ws.k * erod[c] as f64 * dt * (r.q[c].max(0.0) as f64).powf(ws.m) / d;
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
        }
        lv.z[c] = zn;
        let change = zn - lifted;
        book(&mut lv.ero[c], &mut lv.sed[c], change);
        vol[c] = -change * a_m2;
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
            let low = lv.grid.neighbours(c).all().iter().filter(|&&d| !lv.sea[d as usize]).map(|&d| lv.z[d as usize]).fold(f64::INFINITY, f64::min);
            let lay = (vol[c].max(0.0) / (lv.grid.area_km2(c) * 1e6)).min(if low.is_finite() { (low - lv.z[c]).max(0.0) } else { 0.0 });
            lv.z[c] += lay;
            lv.sed[c] += lay as f32;
            continue;
        }
        let rc = rc as usize;
        if lv.sea[rc] {
            let room = (-1.0 - lv.z[rc]).max(0.0);
            lv.z[rc] += (vol[c].max(0.0) / (lv.grid.area_km2(rc) * 1e6)).min(room);
            continue;
        }
        vol[rc] += vol[c];
    }
    lv.load = vol;
    if into_lake.iter().any(|&v| v > 0.0) {
        let mut floor = vec![0.0f64; r.lakes.len()];
        for c in 0..n {
            let l = r.lake[c];
            if l != NONE {
                floor[l as usize] += lv.grid.area_km2(c) * 1e6;
            }
        }
        for c in 0..n {
            let l = r.lake[c];
            if l != NONE && floor[l as usize] > 0.0 {
                let lk = &r.lakes[l as usize];
                let lay = (into_lake[l as usize] / floor[l as usize]).min((lk.level_m - 0.01 - lv.z[c]).max(0.0));
                lv.z[c] += lay;
                lv.sed[c] += lay as f32;
            }
        }
    }
    // soil creeps on the hillsides (not in the channels or under lakes)
    if ws.creep > 0.0 && dt > 0.0 {
        let z0 = &lv.z;
        let grid = &lv.grid;
        let sea = &lv.sea;
        let centre = &lv.centre;
        let dz: Vec<f64> = (0..n)
            .into_par_iter()
            .map(|c| {
                if sea[c] || r.lake[c] != NONE || r.area_km2[c] as f64 > 4.0 * grid.area_km2(c) {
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
                book(&mut lv.ero[c], &mut lv.sed[c], dz[c]);
            }
        }
    }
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
    let lakef: Vec<f32> = (0..n0).map(|c| if r.lake[c] != NONE { 1.0 } else { 0.0 }).collect();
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
    let sea: Vec<bool> = z.iter().map(|&v| v <= 0.0).collect();
    // the noise makes no hollow of its own
    let fl = flood(&grid, &centre, &z, &sea);
    for c in 0..n {
        if fl.hollow[c] != NONE && fields[c].3 < 0.5 {
            z[c] = fl.fill[c];
        }
    }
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
        grid,
    }
}

/// The plates' smooth land given detail to start from: noise of `Wear::rough`
/// times the local relief and a hundredth of the height, features three cells
/// across; it makes no hollow that was not there before.
fn roughen(grid: &Grid, centre: &[[f32; 3]], z: &mut [f64], sea: &[bool], ws: &Wear, seed: u64) {
    let n = z.len();
    let before = flood(grid, centre, z, sea);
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
    let after = flood(grid, centre, z, sea);
    for c in 0..n {
        if after.hollow[c] != NONE && before.hollow[c] == NONE {
            z[c] = after.fill[c];
        }
    }
}

/// Land that has sunk to the sea's level or below (a rift's floor) and
/// touches the sea, or touches such land, is the sea's.
fn drown(grid: &Grid, z: &[f64], sea: &mut [bool]) {
    let mut front: Vec<u32> = (0..z.len()).filter(|&c| !sea[c] && z[c] <= 0.0 && grid.neighbours(c).all().iter().any(|&d| sea[d as usize])).map(|c| c as u32).collect();
    while let Some(c) = front.pop() {
        let c = c as usize;
        if sea[c] {
            continue;
        }
        sea[c] = true;
        for &d in grid.neighbours(c).all() {
            let du = d as usize;
            if !sea[du] && z[du] <= 0.0 {
                front.push(d);
            }
        }
    }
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
    pub river_q: f32,
    width: (f64, f64),
    depth: (f64, f64),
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
    let mut noise = stream(p.seed, 9);
    let mut lv: Option<Level> = None;
    let mut last: Option<(Routing, Vec<f32>)> = None;
    for (li, &(n, steps, myr)) in plan.iter().enumerate() {
        let tl = Instant::now();
        let mut cur = match (lv.take(), last.take()) {
            (Some(prev), Some((r, erod))) => refine(&prev, &r, &erod, Grid::new(n, s.radius_km), ws, noise.seed()),
            _ => {
                let grid = p.grid.clone();
                let centre = centres(&grid);
                let mut z: Vec<f64> = p.height_m.iter().map(|&v| v as f64).collect();
                let sea: Vec<bool> = z.iter().map(|&v| v <= 0.0).collect();
                roughen(&grid, &centre, &mut z, &sea, ws, noise.seed());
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
                    grid,
                }
            }
        };
        cur.up = if li == 0 { up0.clone() } else { read(&p.grid, &up0, &cur.grid) };
        cur.runoff = per_second(&cur.grid, &read(&p.climate.grid, &run_mm, &cur.grid));
        cur.evap = per_second(&cur.grid, &read(&p.climate.grid, &ev_mm, &cur.grid));
        let dt = if steps > 0 { myr / steps as f64 } else { 0.0 };
        let mut r = None;
        let mut erod = Vec::new();
        for _ in 0..steps.max(1) {
            drown(&cur.grid, &cur.z, &mut cur.sea);
            erod = erodibility(&cur, &strat);
            let rr = route(&cur.grid, &cur.centre, &cur.z, &cur.sea, &cur.runoff, &cur.evap, ws.lake_min_m);
            if steps > 0 && dt > 0.0 {
                erode(&mut cur, &rr, &erod, ws, dt);
            }
            r = Some(rr);
        }
        times.push((format!("wear at n {n}"), tl.elapsed().as_secs_f64()));
        last = Some((r.unwrap(), erod));
        lv = Some(cur);
    }
    let mut lv = lv.unwrap();
    // the climate again, on the worn land
    let tc = Instant::now();
    let cg = &p.climate.grid;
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
    drown(&lv.grid, &lv.z, &mut lv.sea);
    let mut water = route(&lv.grid, &lv.centre, &lv.z, &lv.sea, &lv.runoff, &lv.evap, ws.lake_min_m);
    // flats and the dry hollows of closed basins are filled to their water's
    // surface, as their sediment would: so the ground is the water's surface
    // wherever there is no lake
    for c in 0..lv.z.len() {
        if !lv.sea[c] && water.lake[c] == NONE {
            if water.surface[c] > lv.z[c] {
                let lay = water.surface[c] - lv.z[c];
                lv.z[c] = water.surface[c];
                lv.sed[c] += lay as f32;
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
            lv.sed[c] += (below - lv.z[c]) as f32;
            lv.z[c] = below;
            water.surface[c] = below;
        }
    }
    times.push(("water".into(), tw.elapsed().as_secs_f64()));
    let tr = Instant::now();
    let rock: Vec<u8> = (0..lv.z.len())
        .into_par_iter()
        .map(|c| {
            if lv.sea[c] {
                return 255;
            }
            if lv.sed[c] > 1.0 {
                return Rock::Alluvium as u8;
            }
            let st = strat.stack(lv.centre[c].map(|v| v as f64));
            st.at(lv.ero[c]).map_or(255, |k| st.layer[k].rock as u8)
        })
        .collect();
    let before_m = read(&p.grid, &p.height_m, &lv.grid);
    times.push(("rock at the surface".into(), tr.elapsed().as_secs_f64()));
    times.push(("all".into(), t.elapsed().as_secs_f64()));
    Worn {
        height_m: lv.z.iter().map(|&v| v as f32).collect(),
        before_m,
        worn_m: lv.ero,
        laid_m: lv.sed,
        water,
        rock,
        climate,
        levels: plan.iter().map(|v| v.0).collect(),
        times,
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
        (self.width.0 * (self.water.q[c] as f64).powf(self.width.1)) as f32
    }

    pub fn depth_m(&self, c: usize) -> f32 {
        (self.depth.0 * (self.water.q[c] as f64).powf(self.depth.1)) as f32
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
        h
    }

    /// What is wrong with the water, by the rules every planet's water is to
    /// keep (docs/designs/globe.md, stage 4a), as a list; empty when all is well.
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
            if !self.is_lake(c) && (w.surface[c] - self.height_m[c] as f64).abs() > 0.01 {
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
