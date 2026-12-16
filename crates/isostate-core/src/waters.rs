//! What the globe's land does beyond its means, for the drawing of it
//! (docs/rules/land.md, "Floods, tides, hardpan and shaded slopes"): how far
//! each river rises over its banks and falls in its bed through the year, how
//! high the spring tides come at each coast and how much of each cell's land
//! they cover, and where the ground's level land lies on a hardpan or its
//! slopes from the sun hold a wood its open ground is too dry for. Worked out
//! once the land is made, from the planet's months, the area's sea floor and
//! its rock, with no draw of the land's stream; the economy reads none of it.
//! The island has none (its months have no temperature).

use std::collections::VecDeque;

use isostate_globe::m;
use isostate_globe::wear::{NONE, runoff_months, shares};

use crate::globeland::{Area, Mended};
use crate::landcells::Landform;
use crate::landform::{Grid, smoothstep};

/// What the land does beyond its means, cell by cell and river by river.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Waters {
    /// River (`Landform::rivers`, in their order): its stage in each month,
    /// January first, as a share of its mean depth (`depth_m`) over (more
    /// than nought) or under (less) the level it is drawn at, its mean flow's
    /// (`stage`). A point of it stands `rise_m` over that level in a month.
    pub stage: Vec<[f32; 12]>,
    /// Cell: the spring tides' range at its coast, m, the most of its sea's
    /// and its neighbours' (`range_m`); nought where no sea is near.
    pub tide_m: Vec<f32>,
    /// Cell: the share of its dry ground the spring tides cover: lower than
    /// their high water (half the range over the sea) and joined to the sea
    /// by ground as low.
    pub tidal: Vec<f32>,
    /// Cell: how far its level ground lies on a hardpan, 0 to 1 (`hardpan`).
    pub hardpan: Vec<f32>,
    /// Cell: how far its open ground is too dry for the wood that stands on
    /// its slopes turned from the afternoon's sun, 0 to 1 (`shade`).
    pub shade: Vec<f32>,
}

/// A river's mean depth, m, at a mean flow of `q` m³/s: 0.18 q^0.4. The
/// depth of Leopold and Maddock's hydraulic geometry (1953), as deep as a
/// river `landwater::river_width` wide (11 √q) carries its water at 0.5 q^0.1
/// m/s: 0.45 m at 10 m³/s, 2.9 m at 1,000, 24 m at the Amazon's 200,000.
pub fn depth_m(q: f32) -> f32 {
    DEPTH_M * m::powff(q.max(0.0), DEPTH_F)
}
const DEPTH_M: f32 = 0.18;
const DEPTH_F: f32 = 0.4;

/// A river's stage at a flow `share` times its mean, as a share of its mean
/// depth: its depth rises and falls with its flow as Leopold and Maddock
/// found at a station (q^0.4), so at twice its mean flow it stands 0.32 of
/// its depth higher, and dry its bed is bare. At Manaus (a flow 1.5 times the
/// mean in June and half of it in November, a depth of 24 m) some 10 m from
/// low water to high, as the Rio Negro rises.
pub fn stage(share: f32) -> f32 {
    m::powff(share.max(0.0), DEPTH_F) - 1.0
}

/// How far over its drawn level a river of mean flow `q` stands at `stage`, m.
pub fn rise_m(q: f32, stage: f32) -> f32 {
    depth_m(q) * stage
}

/// The spring tides' range in the open ocean, m: twice the sum of the moon's
/// and the sun's main tides (M2, S2), some 0.45 and 0.2 m in the deep ocean
/// away from their amphidromes.
pub const OPEN_RANGE_M: f32 = 1.3;
/// The moon's main tide's frequency, radians a second (M2, 12.42 hours).
const M2: f64 = 1.405e-4;
/// The sea's floor counts as the shelf to this depth, m.
const SHELF_EDGE_M: f64 = 200.0;
/// The most the shelf raises the tide by: its quarter wave, near resonance,
/// held off at ωL/√(gh) of 1.4 (5.9 times the ocean's).
const NEAR_RESONANCE: f64 = 1.4;

/// The spring tides' range at a coast whose shelf runs `l_m` metres out to
/// the ocean at a mean depth of `h_m`: the ocean's (`OPEN_RANGE_M`) raised as
/// the shelf's quarter wave is (Clarke and Battisti, 1981), by 1 / cos(ωL /
/// √(gh)): little on a narrow shelf, five times and more on a wide shallow
/// one, as the Bay of Bengal's and Patagonia's. A shelf 30 km wide and 100 m
/// deep raises it by under one per cent, 200 km and 50 m by 3.4 times.
pub fn range_m(l_m: f64, h_m: f64) -> f32 {
    let x = (M2 * l_m / (9.81 * h_m.max(1.0)).sqrt()).min(NEAR_RESONANCE);
    OPEN_RANGE_M / m::cos(x) as f32
}

/// How far a cell's level ground lies on a hardpan, 0 to 1, from its year
/// and its rock: a calcrete, the lime the rain brings down through the soil
/// and the dry season leaves a few decimetres under it, set hard. It forms
/// where the year's rain is from about a tenth to a half of what the warmth
/// would take up, the semi-arid lands' (Goudie 1973: from 200 to 600 mm of
/// rain), fading out over the dry sub-humid; on rock that gives up lime
/// (`lime`); and in the warmth (a mean of 4 °C and less has none, 10 °C and
/// more all). The Serengeti's plains (0.79)
/// lie just past it: theirs is the Crater Highlands' ash's, which the planet
/// does not lay (the showcase keeps it by its heights, `Place::hardpan`).
pub fn hardpan(wetness: f32, mean_c: f32, rock: u8) -> f32 {
    let w = wetness as f64;
    let band = smoothstep(0.08, 0.15, w) * (1.0 - smoothstep(0.4, 0.65, w));
    (band * smoothstep(4.0, 10.0, mean_c as f64)) as f32 * lime(rock)
}

/// How much lime a rock of the planet's gives its soil (`isostate_globe::rock::Rock`), 0 to 1:
/// limestone, chalk and marble all of theirs, and the evaporites, and the
/// loess blown off them; half the volcanic rocks, basalt and andesite, as
/// weathering frees their calcium, and the alluvium, shale, red beds and
/// till, mixed as they are; none the granite, gneiss, schist, slate,
/// sandstone, quartzite and coal measures, nor the moraine and outwash.
pub fn lime(rock: u8) -> f32 {
    match rock {
        6 | 7 | 9 | 14 | 20 => 1.0,
        2 | 3 | 5 | 10 | 16 | 17 => 0.5,
        _ => 0.0,
    }
}

/// How far a cell's open ground is too dry for the wood that stands on its
/// slopes from the afternoon's sun, 0 to 1: the forest-steppe's, as Hustai's
/// (wetness 0.45, 47.7° N), Denver's foothills' and Santa Fe's, where the
/// year's rain is about a third to two-thirds of its evaporation, too little
/// for a wood on the open ground but enough where the sun is lowest on the
/// ground and the snow lies longest; in the middle latitudes (none under 30°,
/// all over 40°), where the sun's slant makes the slopes so different; and
/// with a summer warm enough for a wood (a warmest month of 15 °C none, 18 °C
/// all).
pub fn shade(wetness: f32, warmest_c: f32, lat_deg: f32) -> f32 {
    let w = wetness as f64;
    let band = smoothstep(0.25, 0.4, w) * (1.0 - smoothstep(0.55, 0.7, w));
    (band * smoothstep(30.0, 40.0, lat_deg.abs() as f64) * smoothstep(15.0, 18.0, warmest_c as f64)) as f32
}

/// The land's waters and ground beyond their means, for an area built into
/// `lf` (`globeland::build`), on an axis tilted `tilt_deg`.
pub fn of_area(a: &Area, m: &Mended, lf: &Landform, tilt_deg: f64) -> Waters {
    let g = Grid { w: a.fw(), h: a.fh(), k: a.fine };
    let cells = a.w * a.h;
    let seasons: Vec<_> = (0..cells).map(|c| a.months.season(c, tilt_deg)).collect();
    let lith = &lf.lith;
    Waters {
        stage: stages(a, m, lf, &g, tilt_deg),
        tide_m: Vec::new(),
        tidal: Vec::new(),
        hardpan: (0..cells).map(|c| hardpan(seasons[c].wetness, mean_c(&a.months.temp_c[c]), lith.get(c).copied().unwrap_or(255))).collect(),
        shade: (0..cells).map(|c| shade(seasons[c].wetness, seasons[c].warmest_c, a.months.lat_deg[c])).collect(),
    }
    .with_tides(a, m, lf, &g)
}

fn mean_c(t: &[f32; 12]) -> f32 {
    t.iter().sum::<f32>() / 12.0
}

/// Each river's stage by months (`Waters::stage`): the runoff of each node's
/// cell by months as a river carries it on (`runoff_months`), with what comes
/// in across the frontier by its own months (`Area::inflow_year`), gathered
/// down the area's drainage, read where the river's flow is greatest.
fn stages(a: &Area, m: &Mended, lf: &Landform, g: &Grid, tilt_deg: f64) -> Vec<[f32; 12]> {
    let n = g.n();
    let tilt = tilt_deg.to_radians();
    let node_km2 = g.dx() * g.dx() / 1e6;
    let cell_q: Vec<[f64; 12]> = (0..a.w * a.h)
        .map(|c| {
            let lat = (a.months.lat_deg[c] as f64).to_radians();
            runoff_months(&a.months.temp_c[c], &a.months.rain_mm[c], lat, tilt).map(|mm| mm as f64 * node_km2)
        })
        .collect();
    let mut q: Vec<[f64; 12]> = (0..n).map(|k| if m.sea[k] { [0.0; 12] } else { cell_q[g.cell(k)] }).collect();
    for (&(k, f), year) in a.inflow.iter().zip(&a.inflow_year) {
        // in the runoff's units (mm over a km²), as the share of the months is all that is read
        let per = f as f64 * (365.25 * 86400.0 / 12.0) / 1e3;
        for (v, s) in q[k as usize].iter_mut().zip(year) {
            *v += per * *s as f64;
        }
    }
    for &k in m.order.iter().rev() {
        let r = m.rcv[k as usize];
        if r != NONE && !m.sea[r as usize] {
            let v = q[k as usize];
            for (a, b) in q[r as usize].iter_mut().zip(v) {
                *a += b;
            }
        }
    }
    lf.rivers
        .iter()
        .map(|r| {
            let most = (0..r.x.len())
                .map(|i| ((r.y[i] as f64 * g.k as f64) as usize).min(g.h - 1) * g.w + ((r.x[i] as f64 * g.k as f64) as usize).min(g.w - 1))
                .max_by(|&p, &s| q[p].iter().sum::<f64>().total_cmp(&q[s].iter().sum::<f64>()));
            most.map_or([0.0; 12], |k| shares(&q[k]).map(stage))
        })
        .collect()
}

impl Waters {
    /// Its tides (`tide_m`, `tidal`): each sea node's range from the shelf
    /// between it and the ocean (`range_m`), as far as the nearest water
    /// deeper than `SHELF_EDGE_M` or the frontier, and as deep as the sea is
    /// on the way there on the planet's floor; and the land lower than half
    /// of it that the sea reaches over ground as low.
    fn with_tides(mut self, a: &Area, m: &Mended, lf: &Landform, g: &Grid) -> Waters {
        let (n, w, h) = (g.n(), g.w, g.h);
        let next = |k: usize| {
            let (i, j) = (k % w, k / w);
            [(i > 0).then(|| k - 1), (i + 1 < w).then(|| k + 1), (j > 0).then(|| k - w), (j + 1 < h).then(|| k + w)].into_iter().flatten()
        };
        let depth = |k: usize| -(a.ground_m[k] as f64);
        // out from the ocean over the shelf: nodes and summed depth from the nearest deep water or frontier
        let mut steps = vec![u32::MAX; n];
        let mut sum = vec![0.0f64; n];
        let mut todo = VecDeque::new();
        for k in 0..n {
            let edge = k % w == 0 || k / w == 0 || k % w == w - 1 || k / w == h - 1;
            if m.sea[k] && (depth(k) >= SHELF_EDGE_M || edge) {
                steps[k] = 0;
                todo.push_back(k);
            }
        }
        while let Some(k) = todo.pop_front() {
            for d in next(k) {
                if m.sea[d] && steps[d] == u32::MAX {
                    steps[d] = steps[k] + 1;
                    sum[d] = sum[k] + depth(d).max(0.0);
                    todo.push_back(d);
                }
            }
        }
        let dx = g.dx();
        let range: Vec<f32> = (0..n).map(|k| if m.sea[k] && steps[k] != u32::MAX && steps[k] > 0 { range_m(steps[k] as f64 * dx, sum[k] / steps[k] as f64) } else if m.sea[k] { OPEN_RANGE_M } else { 0.0 }).collect();
        // the land the spring tides reach: lower than the high water of the sea it joins
        let land = |k: usize| !m.sea[k] && m.lake[k] == NONE;
        let mut high = vec![f32::NAN; n];
        let mut todo = VecDeque::new();
        for k in 0..n {
            if m.sea[k] && next(k).any(land) {
                high[k] = range[k] / 2.0;
                todo.push_back(k);
            }
        }
        while let Some(k) = todo.pop_front() {
            for d in next(k) {
                if land(d) && high[d].is_nan() && lf.height[d] < high[k] {
                    high[d] = high[k];
                    todo.push_back(d);
                }
            }
        }
        let cells = a.w * a.h;
        let (mut covered, mut dry, mut most) = (vec![0u32; cells], vec![0u32; cells], vec![0.0f32; cells]);
        for k in 0..n {
            let c = g.cell(k);
            if land(k) {
                dry[c] += 1;
                covered[c] += !high[k].is_nan() as u32;
            } else if m.sea[k] && !high[k].is_nan() {
                most[c] = most[c].max(range[k]);
            }
        }
        self.tidal = (0..cells).map(|c| if dry[c] > 0 { covered[c] as f32 / dry[c] as f32 } else { 0.0 }).collect();
        self.tide_m = (0..cells)
            .map(|c| {
                let (x, y) = ((c % a.w) as isize, (c / a.w) as isize);
                let mut r = 0.0f32;
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (u, v) = (x + dx, y + dy);
                    if u >= 0 && v >= 0 && (u as usize) < a.w && (v as usize) < a.h {
                        r = r.max(most[v as usize * a.w + u as usize]);
                    }
                }
                r
            })
            .collect();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_river_stands_at_its_level_at_its_mean_flow_and_its_bed_is_bare_dry() {
        assert_eq!(stage(1.0), 0.0);
        assert_eq!(stage(0.0), -1.0);
        assert!((stage(2.0) - 0.3195).abs() < 1e-3);
        // Manaus: the Rio Negro some 10 m from low water to high
        let amazon = rise_m(200_000.0, stage(1.5)) - rise_m(200_000.0, stage(0.5));
        assert!((9.0..11.0).contains(&amazon), "{amazon}");
        assert!((depth_m(10.0) - 0.45).abs() < 0.01 && (depth_m(1000.0) - 2.86).abs() < 0.01);
    }

    #[test]
    fn a_wide_shallow_shelf_raises_the_tide_and_a_narrow_one_does_not() {
        assert!((range_m(30_000.0, 100.0) / OPEN_RANGE_M - 1.0).abs() < 0.01);
        let wide = range_m(200_000.0, 50.0) / OPEN_RANGE_M;
        assert!((3.2..3.6).contains(&wide), "{wide}");
        assert!(range_m(1e7, 10.0) <= OPEN_RANGE_M / (m::cos(NEAR_RESONANCE) as f32) + 1e-3);
        assert!(range_m(100_000.0, 30.0) > range_m(50_000.0, 30.0));
    }

    #[test]
    fn hardpans_lie_in_the_warm_dry_lands_on_lime() {
        // a semi-arid limestone plain, warm
        assert_eq!(hardpan(0.3, 18.0, 6), 1.0);
        // granite, or too wet, or too cold, or a desert: none
        assert_eq!(hardpan(0.3, 18.0, 1), 0.0);
        assert_eq!(hardpan(1.1, 18.0, 6), 0.0);
        assert_eq!(hardpan(0.3, 2.0, 6), 0.0);
        assert_eq!(hardpan(0.03, 25.0, 6), 0.0);
        // the Serengeti's 0.79 on its ash: past it
        assert_eq!(hardpan(0.79, 20.8, 3), 0.0);
        // the dry sub-humid (0.55) on limestone, a third or so; basalt half
        assert!((0.25..0.45).contains(&hardpan(0.55, 18.0, 6)));
        assert_eq!(hardpan(0.3, 18.0, 2), 0.5);
    }

    #[test]
    fn the_forest_steppe_is_in_the_middle_latitudes_between_steppe_and_forest() {
        // Hustai: wetness 0.45, warmest 19.1 °C, 47.7° N
        assert_eq!(shade(0.45, 19.1, 47.7), 1.0);
        assert_eq!(shade(0.45, 19.1, -47.7), 1.0);
        // a forest's year, a desert's, the tropics, the tundra: none
        assert_eq!(shade(1.2, 19.1, 47.7), 0.0);
        assert_eq!(shade(0.1, 25.0, 40.0), 0.0);
        assert_eq!(shade(0.45, 28.0, 20.0), 0.0);
        assert_eq!(shade(0.45, 7.0, 78.2), 0.0);
        // Denver's foothills (0.59, 23.2 °C, 39.7° N) much of it
        assert!(shade(0.59, 23.2, 39.7) > 0.7);
    }

    #[test]
    fn snow_holds_the_winter_back_and_the_ground_lets_the_water_out_after() {
        // a cold winter's snow comes down in the spring's melt
        let t = [-15.0, -12.0, -5.0, 3.0, 10.0, 15.0, 18.0, 16.0, 10.0, 3.0, -6.0, -13.0];
        let p = [30.0f32; 12];
        let r = runoff_months(&t, &p, 55f64.to_radians(), 23.4f64.to_radians());
        let most = (0..12).max_by(|&a, &b| r[a].total_cmp(&r[b])).unwrap();
        assert!((3..=5).contains(&most), "{r:?}");
        assert!(r[0] < r[most] / 4.0, "{r:?}");
        // the same rain the year round in the warmth runs off near the same each month (the
        // months' evaporation as long as they are)
        let r = runoff_months(&[25.0; 12], &[200.0; 12], 0.0, 23.4f64.to_radians());
        assert!(r.iter().all(|&v| (v / r[0] - 1.0).abs() < 0.1), "{r:?}");
    }
}
