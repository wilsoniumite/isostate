//! Stage 4b: ice and the sea's past. A toy of ice that flows and carves, run
//! inside the wear's last two grids (`wear::wear`), not a model of an ice sheet.
//!
//! - **The ice ages.** The wear's middle and finest grids alternate glacial
//!   and interglacial phases, a handful of cycles, the last ending today. A
//!   glacial phase has stage 2's colder world (`climate::glacial`), run on the
//!   land as it then stands, and the sea lower by its fall; an interglacial
//!   has today's, run on the land as it then stands too (stage 4c,
//!   `Ice::one_climate`).
//! - **The balance.** Snow falls in the months below about 0 °C at the ice's
//!   surface; melt comes from the months above, by positive degree-days.
//! - **The flux and the thickness.** The balance is summed down the ice's own
//!   surface (the wear's priority flood, run on the ice's grid, the plates'
//!   of 2 km), spread over every way down by its fall; the thickness follows
//!   from the flux by Glen's law, H = (q / (c S³))^(1/5), read as the slope
//!   the flux needs, S = (q / (c H⁵))^(1/3), and marched in from the ice's edge
//!   lowest surface first, so that the ice thickens inward and buries the
//!   bed's knolls. A few rounds of this let a sheet grow over the bed's
//!   divides rather than lie thin along its valleys.
//! - **On the fine grid** the ice's surface is read smoothly and the ice fills
//!   the ground up to it: thick in the valleys, thin on the spurs, none on the
//!   peaks that stand above it. Since stage 4c (`Ice::fine`) the ground round
//!   the sheet gives its own lowest point as the surface there, so the ice's
//!   edge follows the fine ground, and the sheet's flux is shared among the
//!   fine cells by their thickness, so the ice slides fastest in the valleys'
//!   floors (`wear::ice_at_500`).
//! - **Carving** goes as the ice's sliding speed, which is the balance speed
//!   spread across the glacier's width by the ice's depth there, so a valley
//!   widens into a U rather than deepening into a V. It is not bounded by the
//!   sea's level: the ice scours hollows that hold lakes when it leaves, and
//!   fjords where it reached the sea.
//! - **What it leaves:** till under its ground, moraines along its furthest
//!   line, outwash where its meltwater rivers drop their load, and loess blown
//!   off the outwash downwind (`Rock::Till`, `Moraine`, `Outwash`, `Loess`).
//!
//! Like the wear, every parallel loop works out each cell from the state
//! before it, and the flood runs in one order, so the same planet comes out in
//! any number of threads.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::m;
use crate::climate::Climate;
use crate::grid::{Grid, V3, add, cross, norm, scale, unit};

/// The settings of the ice (`Settings::ice`). The ice ages' cold and the
/// sea's fall are the sky's (`Sky::glacial_c`, `Sky::glacial_sea_m`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ice {
    /// Off: the wear of stage 4a, to the bit, with no ice and the sea at one level.
    pub on: bool,
    /// Glacial cycles over the wear's middle and finest grids, half on each
    /// (the middle grid takes the odd one); 0 keeps today's climate and sea
    /// throughout, with only today's ice.
    pub cycles: usize,
    /// The share of each cycle's steps that is glacial.
    pub glacial_share: f64,
    /// Melt, mm of water for each degree-day above 0 °C.
    pub melt_mm: f64,
    /// The spread of the days' temperature about a month's mean, °C: a month
    /// whose mean is below 0 still has days that melt.
    pub days_c: f64,
    /// Snow falls below this, rain above `snow_c` + 3 °C, a mix between.
    pub snow_c: f64,
    /// Glen's law for a sheet: the flux a metre of width carries, m² a year,
    /// is `glen` S³ H⁵.
    pub glen: f64,
    /// Rounds of flux and thickness in each step.
    pub rounds: usize,
    /// The thickest the ice stands, m, and the thickness its slope is read at
    /// where it is thinner (at its edge, where Glen's law would make a cliff).
    pub max_m: f64,
    pub min_m: f64,
    /// Rock carved, m, for each metre the ice slides over it.
    pub carve: f64,
    /// The share of the ice's balance speed that is sliding, where its base
    /// is at the melting point.
    pub slide: f64,
    /// The deepest the ice carves, m against today's sea.
    pub floor_m: f64,
    /// The most the ice carves from one place over all its phases, m: about
    /// the relief of the deepest troughs on Earth (the trough that deepens
    /// holds thicker ice that slides faster, which would otherwise run away).
    pub deepest_m: f64,
    /// The share of what the ice carves that it leaves under itself as till,
    /// at most `till_max_m` in a phase; the rest goes to its meltwater rivers.
    pub till: f64,
    pub till_max_m: f64,
    /// Ground the sea drowns at a glacial phase's end less deeply than this, m,
    /// is filled back to its level by the mud of the estuaries and marshes;
    /// the deeper drowned valleys stay the sea's. Not read with `river_fill`.
    pub fill_m: f64,
    /// The drowned valleys filled by their own rivers, off as the game comes.
    /// Off, the ground the sea drowns less than `fill_m` deep at a glacial
    /// phase's end is raised to a metre above the sea at once, from nothing.
    /// On, nothing is raised: each river reaches the risen sea at the head of
    /// its drowned valley, and its load fills the valley from there through
    /// the delta's front (`Wear::delta`, which it asks for; without the front
    /// the valleys stay drowned). Written into a planet's settings only when on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub river_fill: bool,
    /// The ice-age sea falls as the world's ice grows, off as the game comes.
    /// Off, the sea stands its whole fall (`Sky::glacial_sea_m`) below
    /// today's through every step of a glacial phase. On, in a phase of g
    /// steps it stands k / g of its fall down in the k-th, the whole fall only
    /// in the last (the glacial maximum), and comes back at the phase's end:
    /// the ice grows slowly and melts fast, the sawtooth of the sea-level
    /// record. Written into a planet's settings only when on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sawtooth: bool,
    /// How far the waves cut a cliff back in a Myr, km, in rock of
    /// erodibility 1 (shale 2, granite 0.4): soft rock into bays, hard rock
    /// left as headlands.
    pub wave_km: f64,
    /// The highest moraine ridge laid along the ice's furthest line in a
    /// phase, m, where fast ice brought most.
    pub moraine_m: f64,
    /// Loess laid a Myr, m, downwind of a cell of the ice's grid wholly
    /// covered by outwash in a dry glacial climate; it falls off by e every
    /// `loess_km` of true ground downwind.
    pub loess_m: f64,
    pub loess_km: f64,
    /// Stage 4c: the ice read at 500 m. Its surface is read smoothly onto the
    /// fine grid with the ground round the sheet's edge as its own (the lowest
    /// of the fine ground there), so that its edge follows the fine ground; and
    /// its sliding is gathered where it is thickest, each fine cell's share
    /// going as its thickness to the power `channel`, smoothed once over its
    /// neighbours, with the flux of each cell of the sheet kept. Off: stage
    /// 4b's reading, gated by the sheet's own thickness.
    pub fine: bool,
    pub channel: f64,
    /// Stage 4c: the waves break on a shallow foreshore. A coast is cut at
    /// the share of `wave_km` that the depth of the water before it, against
    /// this depth, m, allows (all of it in this depth or more): so a coast
    /// behind its own cut platform or the estuaries' mud slows, as a shore
    /// platform's widening slows a cliff. 0: stage 4b's waves, which cut a
    /// coast behind two metres of water as fast as one behind fifty.
    pub wave_base_m: f64,
    /// Stage 4c: one climate through the wear. Each phase's climate, the
    /// interglacials' as well as the glacial ones', is run again on the land
    /// as it stands at the phase's start. Off: the interglacials keep the
    /// plates' climate, as stage 4b had it.
    pub one_climate: bool,
}

impl Default for Ice {
    fn default() -> Ice {
        Ice {
            on: true,
            cycles: 4,
            glacial_share: 0.75,
            melt_mm: 6.0,
            days_c: 4.5,
            snow_c: -1.0,
            glen: 2.2e-5,
            rounds: 4,
            max_m: 4000.0,
            min_m: 20.0,
            carve: 2.0e-5,
            slide: 0.5,
            floor_m: -1200.0,
            deepest_m: 1500.0,
            till: 0.3,
            till_max_m: 20.0,
            fill_m: 40.0,
            river_fill: false,
            sawtooth: false,
            wave_km: 1.0,
            moraine_m: 30.0,
            loess_m: 20.0,
            loess_km: 30.0,
            fine: true,
            channel: 3.0,
            wave_base_m: 10.0,
            one_climate: true,
        }
    }
}

/// Which steps of a grid's wear are glacial: `steps` steps in `cycles`
/// cycles, each with its first `glacial_share` glacial and at least its last
/// step interglacial, so that the grid ends at today's sea.
pub fn schedule(steps: usize, cycles: usize, share: f64) -> Vec<bool> {
    let mut out = vec![false; steps];
    let cycles = cycles.min(steps / 2);
    if cycles == 0 {
        return out;
    }
    for k in 0..cycles {
        let (a, b) = (k * steps / cycles, (k + 1) * steps / cycles);
        let len = b - a;
        let g = ((share.clamp(0.0, 1.0) * len as f64).round() as usize).clamp(1, len - 1);
        for v in &mut out[a..a + g] {
            *v = true;
        }
    }
    out
}

/// How far the sea stands below today's in each step of a schedule, m: 0 in
/// the interglacial steps; in a glacial phase the whole `fall`, or with the
/// sawtooth (`Ice::sawtooth`) k / g of it in the k-th of the phase's g steps.
pub fn falls(sched: &[bool], fall: f64, sawtooth: bool) -> Vec<f64> {
    let mut out = vec![0.0; sched.len()];
    let mut i = 0;
    while i < sched.len() {
        if !sched[i] {
            i += 1;
            continue;
        }
        let g = sched[i..].iter().take_while(|&&v| v).count();
        for k in 0..g {
            out[i + k] = if sawtooth { fall * (k + 1) as f64 / g as f64 } else { fall };
        }
        i += g;
    }
    out
}

/// A climate read on the ice's grid: each cell's twelve months of
/// temperature and rain, the ground the climate was worked out at (m against
/// its sea), the year's aridity and its mean wind (a vector along the ground).
pub struct Air {
    pub t: Vec<[f32; 12]>,
    pub p: Vec<[f32; 12]>,
    pub ground: Vec<f32>,
    pub aridity: Vec<f32>,
    pub wind: Vec<V3>,
}

fn east_north(p: V3) -> (V3, V3) {
    let mut e = cross([0.0, 0.0, 1.0], p);
    if norm(e) < 1e-9 {
        e = [0.0, 1.0, 0.0];
    }
    let e = unit(e);
    (e, cross(p, e))
}

/// A climate read onto a grid.
pub fn air(clim: &Climate, grid: &Grid) -> Air {
    let cg = &clim.grid;
    let rows: Vec<([f32; 12], [f32; 12], f32, f32, V3)> = (0..grid.cells())
        .into_par_iter()
        .map(|c| {
            let q = grid.centre(c);
            let (cells, w) = cg.stencil(q);
            let read = |f: &[f32]| -> f32 { (0..4).map(|k| f[cells[k] as usize] * w[k]).sum() };
            let mut t = [0f32; 12];
            let mut p = [0f32; 12];
            let (mut u, mut v) = (0f32, 0f32);
            for m in 0..12 {
                t[m] = read(&clim.temp_c[m]);
                p[m] = read(&clim.rain_mm[m]).max(0.0);
                for k in 0..4 {
                    u += clim.wind[m][cells[k] as usize][0] * w[k] / 12.0;
                    v += clim.wind[m][cells[k] as usize][1] * w[k] / 12.0;
                }
            }
            let ground = (0..4).map(|k| clim.height_m[cells[k] as usize].max(0.0) * w[k]).sum::<f32>();
            let (e, n) = east_north(q);
            (t, p, ground, read(&clim.aridity), add(scale(e, u as f64), scale(n, v as f64)))
        })
        .collect();
    Air {
        t: rows.iter().map(|r| r.0).collect(),
        p: rows.iter().map(|r| r.1).collect(),
        ground: rows.iter().map(|r| r.2).collect(),
        aridity: rows.iter().map(|r| r.3).collect(),
        wind: rows.iter().map(|r| r.4).collect(),
    }
}

/// Positive degree-days in a month whose mean is `t` °C, the days spread by
/// `sd` °C about it (a smooth stand-in for the normal's integral that agrees
/// with it at 0 and far from it).
fn degree_days(t: f64, sd: f64) -> f64 {
    let a = 0.576 * sd.max(0.01);
    let x = t / a;
    30.4 * a * if x > 30.0 { x } else { m::ln_1p(m::exp(x)) }
}

/// The year's balance of the ice at a surface `s_m` m high where the air is
/// `air`'s cell `c`: m of ice a year, snow less melt.
pub fn balance(air: &Air, c: usize, s_m: f64, ice: &Ice, lapse_c_km: f64) -> f64 {
    let cool = lapse_c_km * (s_m.max(0.0) - air.ground[c] as f64) / 1000.0;
    let (mut snow, mut melt) = (0.0, 0.0);
    for m in 0..12 {
        let t = air.t[c][m] as f64 - cool;
        let frac = ((ice.snow_c + 3.0 - t) / 3.0).clamp(0.0, 1.0);
        snow += air.p[c][m] as f64 * frac;
        melt += ice.melt_mm * degree_days(t, ice.days_c);
    }
    (snow - melt) / 1000.0 / 0.9
}

/// The year's mean temperature at a surface.
fn t_ann(air: &Air, c: usize, s_m: f64, lapse_c_km: f64) -> f64 {
    let cool = lapse_c_km * (s_m.max(0.0) - air.ground[c] as f64) / 1000.0;
    air.t[c].iter().map(|&v| v as f64).sum::<f64>() / 12.0 - cool
}

fn smooth(x: f64, a: f64, b: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The ice on its own grid.
pub struct Sheet {
    /// Thickness, m; the surface, m (the ground where there is no ice).
    pub h: Vec<f32>,
    pub s: Vec<f32>,
    /// The flux through each cell, m³ of ice a year, and the balance speed, m a year.
    pub q: Vec<f32>,
    pub u: Vec<f32>,
    /// How much of its base is at the melting point, 0 to 1: cold-based ice
    /// on a high, cold plateau barely slides.
    pub warm: Vec<f32>,
}

/// The ice on the grid `grid` over the ground `bed` (m against the phase's
/// sea; `sea` marks the phase's sea), in the air `air`, starting from the
/// thickness `h0`: `Ice::rounds` rounds of the balance summed down the ice's
/// surface and the thickness that carries it.
pub fn sheet(grid: &Grid, centre: &[[f32; 3]], bed: &[f64], sea: &[bool], air: &Air, h0: &[f32], ice: &Ice, lapse_c_km: f64) -> Sheet {
    let n = grid.cells();
    let rk = grid.radius_km;
    let width_m = grid.cell_km() * 1000.0;
    let mut h: Vec<f64> = (0..n).map(|c| if sea[c] { 0.0 } else { h0[c] as f64 }).collect();
    let mut q = vec![0.0f64; n];
    let mut surf: Vec<f64> = vec![0.0; n];
    for _ in 0..ice.rounds.max(1) {
        surf = (0..n).map(|c| if sea[c] { bed[c].min(0.0) } else { bed[c] + h[c] }).collect();
        let fl = crate::wear::flood_of(grid, centre, &surf, sea);
        let fill = &fl.fill;
        let level = |d: usize| if sea[d] { 0.0 } else { fill[d] };
        let dist = |a: usize, d: usize| {
            let (p, o) = (centre[a], centre[d]);
            (m::powi((p[0] - o[0]) as f64, 2) + m::powi((p[1] - o[1]) as f64, 2) + m::powi((p[2] - o[2]) as f64, 2)).sqrt() * rk * 1000.0
        };
        let b: Vec<f64> = (0..n).into_par_iter().map(|c| if sea[c] { 0.0 } else { balance(air, c, surf[c], ice, lapse_c_km) * grid.area_km2(c) * 1e6 }).collect();
        // the flux, spread over every way down by its fall, as a sheet of ice
        // spreads (the rivers' one way down would gather it into lines); what
        // reaches the sea calves
        q.iter_mut().for_each(|v| *v = 0.0);
        for &c in fl.order.iter().rev() {
            let c = c as usize;
            q[c] = (q[c] + b[c]).max(0.0);
            if q[c] <= 0.0 {
                continue;
            }
            let nb = grid.neighbours(c);
            let mut wsum = 0.0;
            for &d in nb.all() {
                let du = d as usize;
                if level(du) < fill[c] {
                    wsum += (fill[c] - level(du)) / dist(c, du);
                }
            }
            if wsum <= 0.0 {
                continue;
            }
            for &d in nb.all() {
                let du = d as usize;
                if !sea[du] && level(du) < fill[c] {
                    q[du] += q[c] * (fill[c] - level(du)) / dist(c, du) / wsum;
                }
            }
        }
        // the thickness that carries the flux, marched in from the ice's edge
        let new = march(grid, bed, sea, &q, width_m, &dist, ice);
        // half way to the new thickness, then spread a little over the ice
        // round it, as a sheet of ice spreads
        let mid: Vec<f64> = (0..n).map(|c| if new[c] > 0.0 { 0.5 * (h[c] + new[c]) } else { 0.0 }).collect();
        h = (0..n)
            .into_par_iter()
            .map(|c| {
                if mid[c] <= 0.0 {
                    return 0.0;
                }
                let nb = grid.neighbours(c);
                let sides = nb.sides();
                let m = sides.iter().map(|&d| mid[d as usize]).sum::<f64>() / sides.len() as f64;
                0.5 * mid[c] + 0.5 * m
            })
            .collect();
    }
    let s: Vec<f32> = (0..n).map(|c| if sea[c] { bed[c] as f32 } else { (bed[c] + h[c]) as f32 }).collect();
    let u: Vec<f32> = (0..n).map(|c| if h[c] > 10.0 { (q[c] / (width_m * h[c])).min(3000.0) as f32 } else { 0.0 }).collect();
    let warm: Vec<f32> = (0..n)
        .map(|c| {
            if h[c] <= 0.0 {
                return 0.0;
            }
            let t = t_ann(air, c, surf[c], lapse_c_km);
            smooth(t, -30.0, -8.0).max(smooth(h[c], 1000.0, 2500.0)).max(0.05) as f32
        })
        .collect();
    Sheet { h: h.iter().map(|&v| v as f32).collect(), s, q: q.iter().map(|&v| v as f32).collect(), u, warm }
}

/// A cell waiting in the march, lowest surface first, then by its index.
#[derive(PartialEq)]
struct Front(f64, u32);
impl Eq for Front {}
impl PartialOrd for Front {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Front {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}

/// The thickness of the ice that carries the flux `q` (m³ a year through a
/// cell `width_m` wide), by Glen's law H⁵ S³ = q / c read as a slope, S =
/// (q / (c H⁵))^(1/3), and marched inward from the ice's edge (the cells with
/// no flux, and the sea) lowest surface first, as Dijkstra's paths: each cell's
/// surface is the lowest its neighbours' allow, a step of the slope the mean
/// of the two thicknesses gives (found by halving), and never below its bed.
/// The thickness so grows inward as a real sheet's does, about as the 3/8th
/// power of the distance from its edge on a flat bed, and a sheet buries the
/// bed's knolls rather than lying thin on every slope of them.
fn march(grid: &Grid, bed: &[f64], sea: &[bool], q: &[f64], width_m: f64, dist: &dyn Fn(usize, usize) -> f64, ice: &Ice) -> Vec<f64> {
    let n = grid.cells();
    let iced = |c: usize| !sea[c] && q[c] > 0.0;
    let mut s = vec![f64::INFINITY; n];
    let mut done = vec![false; n];
    let mut heap = std::collections::BinaryHeap::new();
    for c in 0..n {
        if !iced(c) {
            s[c] = if sea[c] { 0.0 } else { bed[c] };
            heap.push(Front(s[c], c as u32));
        }
    }
    let thick = |s: f64, b: f64| (s - b).max(0.0);
    let slope = |qw: f64, hm: f64| m::cbrt(qw / (ice.glen * m::powi(hm.max(ice.min_m), 5)));
    while let Some(Front(sc, c)) = heap.pop() {
        let c = c as usize;
        if done[c] || sc > s[c] {
            continue;
        }
        done[c] = true;
        let hd = if iced(c) { thick(sc, bed[c]) } else { 0.0 };
        for &d in grid.neighbours(c).all() {
            let du = d as usize;
            if done[du] || !iced(du) {
                continue;
            }
            let qw = 0.5 * (q[du] + q[c].max(0.0)) / width_m;
            let l = dist(c, du);
            // the lowest surface at du whose slope from c carries the flux
            let (mut lo, mut hi) = (sc, sc + l * slope(qw, 0.5 * hd));
            for _ in 0..24 {
                let m = 0.5 * (lo + hi);
                if m - sc >= l * slope(qw, 0.5 * (hd + thick(m, bed[du]))) {
                    hi = m;
                } else {
                    lo = m;
                }
            }
            let cand = hi.max(bed[du]).min(bed[du] + ice.max_m);
            if cand < s[du] {
                s[du] = cand;
                heap.push(Front(cand, d));
            }
        }
    }
    (0..n).map(|c| if iced(c) { thick(s[c], bed[c]) } else { 0.0 }).collect()
}

/// The ice's grid read at a point of a finer one: its surface, its thickness,
/// its balance speed and the share of its base that slides.
pub fn read(grid: &Grid, sh: &Sheet, p: V3) -> (f32, f32, f32, f32) {
    let (cells, w) = grid.stencil(p);
    let mut out = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for k in 0..4 {
        let c = cells[k] as usize;
        out.0 += sh.s[c] * w[k];
        out.1 += sh.h[c] * w[k];
        out.2 += sh.u[c] * w[k];
        out.3 += sh.warm[c] * w[k];
    }
    out
}

/// Dust carried downwind: each cell gives `src` and takes what the air
/// brings from upwind, falling by e every `Ice::loess_km`; scaled so that a
/// broad source gives its own strength.
pub fn dust(grid: &Grid, src: &[f32], air: &Air, ice: &Ice) -> Vec<f32> {
    let n = grid.cells();
    let rk = grid.radius_km;
    let d = 2.0 * grid.cell_km();
    let keep = m::exp(-d / ice.loess_km.max(0.1));
    let steps = ((3.0 * ice.loess_km / d).ceil() as usize).clamp(1, 60);
    let up: Vec<Option<([u32; 4], [f32; 4])>> = (0..n)
        .into_par_iter()
        .map(|c| {
            let w = air.wind[c];
            let s = norm(w);
            if s < 1e-3 {
                return None;
            }
            let p = grid.centre(c);
            let q = unit(add(p, scale(w, -d / rk / s)));
            Some(grid.stencil(q))
        })
        .collect();
    let mut f: Vec<f32> = src.to_vec();
    for _ in 0..steps {
        f = (0..n)
            .into_par_iter()
            .map(|c| {
                let carried = up[c].as_ref().map_or(0.0, |(cells, w)| (0..4).map(|k| f[cells[k] as usize] * w[k]).sum::<f32>());
                src[c] + keep as f32 * carried
            })
            .collect();
    }
    f.iter().map(|&v| v * (1.0 - keep) as f32).collect()
}
