//! Deep time, part A: the land's shape from its history (4 December 2026;
//! docs/designs/globe.md at the tag v0.6.0, "Deep time A"). The rivers wear the land in every
//! era of the plates, not only in the last 16 Myr, and the wear goes into the
//! crust: rock worn off a column of floating crust thins it, so the plates'
//! own rule for height lowers the ground by 150 m for each km taken, while the
//! ground rebounds by 85 per cent of the mass taken off, spread over the
//! crust's stiffness; what the rivers carry to the sea is laid on the shelf
//! about their mouths, which sinks under it on its own, stiffer side.
//!
//! The plates keep no height: each era's heights are worked out afresh from
//! the crust. So the worn surface's departure from what the plates' rule gives
//! is kept as `relief`, carried with the crust from cell to cell as its
//! thickness is. Each era's wear and fill go into the cell's past (two numbers
//! an era), for part B, which is to lay the rock from them.
//!
//! In part A the rock is stage 3's: its rules for kind and thickness, and the
//! 500 m wear bares it as before (`Deep::rock` lays it from the wear's record
//! instead, the study's way, off until part B).
//!
//! It is on by default; `Deep::on` false gives the planet of stage 4c, to the
//! bit.

use serde::{Deserialize, Serialize};

use crate::grid::Grid;

/// The settings of deep time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Deep {
    pub on: bool,
    /// How long the deep past is worn, times: each era's wear lasts this
    /// share of the era (the players' knob "Deep time"; 0 is no wear).
    pub time: f64,
    /// Stretches an era is cut into: the plates move for one stretch's
    /// steps, then the rivers wear for its share of the era, in turn.
    pub stretches: usize,
    /// Steps of wear in an era (each stretch takes its share).
    pub steps: usize,
    /// How soft the world's rock is: erodibility against sandstone's 1,
    /// before the belts' hard cores (crust over 45 km, times 0.6) and the
    /// loose cover (times 2).
    pub soft: f64,
    /// Share of the mass taken off (or laid on) that the ground rebounds by
    /// (or sinks): 0.85 is the plates' own rule (150 m of height for each km
    /// of crust).
    pub rebound: f64,
    /// The widths the land's unloading and the shelf's loading are spread
    /// over, km, each on its own side of the coast: the margin's crust is
    /// older and colder, so stiffer.
    pub flex_km: f64,
    pub flex_sea_km: f64,
    /// The rivers' load is spread over the sea about each mouth over this
    /// width, km, and laid up to this depth below the sea, m; the rest is
    /// lost to the deep. With `delta` the rivers' load no longer reads them
    /// (the dust laid as loess is still spread over `shelf_km`).
    pub shelf_km: f64,
    pub shelf_top_m: f64,
    /// A delta's front in deep time (lowland-c), off as the game comes: the
    /// load each mouth brings to the sea builds the sea floor up to the
    /// river's flood height, nearest the mouth first, with a front at
    /// `Wear::front_deg` down to its foot, as the 500 m wear's does with
    /// `Wear::delta` (`wear::front`); what reaches the ocean floor deeper than
    /// the ice age's fall of the sea is booked to the deep. Written into a
    /// planet's settings only when on, so that a kept planet keeps its name.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub delta: bool,
    /// Before each stretch's wear, hollows the plates' carrying of the relief
    /// broke into the land are filled, each cell by at most this, m (0, none).
    pub pit_m: f64,
    /// The last era's wear stops short of today by the 500 m wear's years,
    /// so that the last 16 Myr are worn once, at 500 m.
    pub leave_fine: bool,
    /// The 500 m wear rebounds as deep time's does, on the land, over
    /// `flex_km`; with deep time on, it does not lift the young ranges by
    /// stage 4a's rule (`Wear::uplift`), whatever this says.
    pub fine_rebound: bool,
    /// The era's climate, run on the land as the plates leave it for the
    /// era's wear, is also the one written into the era's past (but the
    /// last era's, whose past takes today's climate on today's grid): one
    /// climate an era rather than two. Off, the past's is run again on the
    /// worn land.
    pub one_climate: bool,
    /// The 500 m wear starts from the worn land's broad shape alone, the
    /// mean over this width, km, and roughened as without deep time (0: from
    /// the worn land as it is, not roughened).
    pub hand_km: f64,
    /// Part B: the sea floor is handed on as the land is, its mean over
    /// `hand_km` (the shelf laid on 2 km cells showed as a stair at 500 m).
    pub hand_sea: bool,
    /// Part B: each stretch's thickening (the crust collisions, arcs and
    /// hotspots added to the continents) rises through its wear's steps, at
    /// the plates' own 150 m for each km, rather than standing whole at the
    /// wear's start; in the last era the share the 500 m wear's years hold
    /// is left to rise through them (`Planet::rise_m`). Off, deep time A's
    /// lump.
    pub rise: bool,
    /// How fast the last era's ranges rise through the 500 m wear, times the
    /// plates' own rate (the players' knob "Young ranges").
    pub young: f64,
    /// Part B: a lake that fills in a step passes on what it cannot hold,
    /// down its outlet (stage 4a's rule, off, drops it as dust); a closed
    /// lake fills to its rim.
    pub spill: bool,
    /// Part B, off: the sea keeps the water it had at the first stretch,
    /// rather than being set each era so that `land_share` is land: its
    /// level comes from the water's volume and the ocean basins' depth, so
    /// worn and low continents are flooded by shallow platform seas.
    pub water: bool,
    /// With `water`: the ocean's volume, times the water the first era's sea
    /// holds at `land_share` (a setting, not a knob: at the defaults the
    /// knob "Land" sets the sea).
    pub ocean: f64,
    /// Part B, off: the rock is laid from each era's wear and fill (the
    /// study's `rock::lay_deep`), with no rough stripping, stage 3's rules
    /// for how thick the clastic layers are retired; and with it the two
    /// processes that keep a continent's cover (below).
    pub rock: bool,
    /// With `rock`: a thickened belt's root is borne over this width, so the
    /// crust beside it bows down by the mean of the thickening round it less
    /// its own, times `rebound` (the foreland basin, which the range's waste
    /// fills), worked out in the plates' heights from the crust as it is;
    /// 0, none.
    pub foreland_km: f64,
    /// With `rock`: the sediment cover wears this many times faster than the
    /// basement it lies on (gneiss's 0.5 against the cover's 1.5, stage 4a's
    /// own erodibilities); 0 leaves deep time A's one erodibility.
    pub cover: f64,
}

impl Default for Deep {
    fn default() -> Deep {
        Deep {
            on: true,
            time: 1.0,
            stretches: 1,
            steps: 10,
            soft: 1.0,
            rebound: 0.85,
            flex_km: 40.0,
            flex_sea_km: 80.0,
            shelf_km: 30.0,
            shelf_top_m: 20.0,
            delta: false,
            pit_m: 50.0,
            leave_fine: true,
            fine_rebound: true,
            one_climate: true,
            hand_km: 6.0,
            hand_sea: true,
            rise: true,
            young: 1.0,
            spill: true,
            water: false,
            ocean: 1.0,
            rock: false,
            foreland_km: 100.0,
            cover: 3.0,
        }
    }
}

/// One stretch of deep time's wear, for the report.
#[derive(Clone, Debug, Default)]
pub struct Stretch {
    pub era: usize,
    /// Myr worn, and the steps.
    pub myr: f64,
    pub steps: usize,
    /// s on the clock: the climate, the wear, the heights worked out again.
    pub climate_s: f64,
    pub wear_s: f64,
    pub heights_s: f64,
    /// Of the wear, s on the clock: the routing, the stream power, the shelf,
    /// the rebound; and the floods that fill the pits and measure the hollows.
    pub parts_s: [f64; 5],
    /// km³: rock worn off the land, laid on land (rivers, lakes, playas),
    /// laid on the shelf (with `Deep::delta`, on the front), lost to the deep
    /// (with the delta, passed beyond the front's foot to the ocean floor),
    /// and blown off dry basins as dust.
    pub worn_km3: f64,
    pub land_km3: f64,
    pub shelf_km3: f64,
    pub deep_km3: f64,
    pub dust_km3: f64,
    /// What full lakes passed on down their outlets, km³ (part B).
    pub spill_km3: f64,
    /// Dust blown off dry basins and laid on the land about them as loess,
    /// km³ (part B; counted in `land_km3`).
    pub loess_km3: f64,
    /// The land's mean and median height before and after the stretch's wear, m.
    pub mean_before: f64,
    pub mean_after: f64,
    pub median_before: f64,
    pub median_after: f64,
    /// The share of the land in closed hollows deeper than 1 m: as the
    /// plates' carrying left it, once its pits were filled, and after the wear.
    pub hollow_carried: f64,
    pub hollow_before: f64,
    pub hollow_after: f64,
    /// The share of the land the era's climate holds under ice.
    pub ice: f64,
}

/// A field spread over a width, as `plates::blur` spreads it: the mean,
/// weighed by area, over the cells of a coarse grid whose cells are about the
/// width across, smoothed twice over their neighbours, and read back
/// smoothly. Faster, for a field spread at every step of the wear and at
/// 500 m: each cell's coarse cell is found from its column and row (the two
/// grids' faces are cut alike), and a cell whose four coarse neighbours lie on
/// its own face is read back bilinearly from them, as `Grid::sample` would;
/// only cells near a face's edge are read through `Grid::sample` itself.
pub struct Spread {
    /// The coarse grid, or `None` where it would be no coarser than the
    /// grid's own (the field is then kept as it is).
    coarse: Option<Grid>,
}

impl Spread {
    pub fn new(grid: &Grid, km: f64) -> Spread {
        let face_km = std::f64::consts::FRAC_PI_2 * grid.radius_km;
        let nc = ((face_km / km.max(1e-3)).round() as usize).max(4);
        Spread { coarse: if nc >= grid.n { None } else { Some(Grid::new(nc, grid.radius_km)) } }
    }

    /// The means of `fields` over each coarse cell, smoothed: summed in the
    /// cells' order, so the same in any number of threads.
    fn means(coarse: &Grid, grid: &Grid, fields: &[&[f32]]) -> Vec<Vec<f64>> {
        use rayon::prelude::*;
        let k = fields.len();
        let nc = coarse.cells();
        let (n, m) = (grid.n, coarse.n);
        let mut sum = vec![0.0f64; nc * k];
        let mut wt = vec![0.0f64; nc];
        for c in 0..grid.cells() {
            let (f, i, j) = grid.fij(c);
            let t = coarse.cell(f, ((2 * i + 1) * m / (2 * n)).min(m - 1), ((2 * j + 1) * m / (2 * n)).min(m - 1));
            let a = grid.area_km2(c);
            wt[t] += a;
            for (q, fl) in fields.iter().enumerate() {
                sum[t * k + q] += fl[c] as f64 * a;
            }
        }
        (0..k)
            .map(|q| {
                let mut v: Vec<f64> = (0..nc).map(|t| if wt[t] > 0.0 { sum[t * k + q] / wt[t] } else { 0.0 }).collect();
                for _ in 0..2 {
                    v = (0..nc)
                        .into_par_iter()
                        .map(|t| {
                            let nb = coarse.neighbours(t);
                            let mut s = 2.0 * v[t];
                            for &d in nb.all() {
                                s += v[d as usize];
                            }
                            s / (2.0 + nb.len as f64)
                        })
                        .collect();
                }
                v
            })
            .collect()
    }

    /// A coarse field read at every cell of `grid`.
    fn read_back(coarse: &Grid, v: &[f32], grid: &Grid) -> Vec<f32> {
        use rayon::prelude::*;
        let (n, m) = (grid.n as f64, coarse.n);
        (0..grid.cells())
            .into_par_iter()
            .map(|c| {
                let (f, i, j) = grid.fij(c);
                let x = (i as f64 + 0.5) * m as f64 / n - 0.5;
                let y = (j as f64 + 0.5) * m as f64 / n - 0.5;
                let top = (m - 1) as f64;
                if x >= 0.0 && y >= 0.0 && x <= top && y <= top {
                    let (i0, j0) = ((x.floor() as usize).min(m - 2), (y.floor() as usize).min(m - 2));
                    let (t, s) = (x - i0 as f64, y - j0 as f64);
                    let at = |a: usize, b: usize| v[coarse.cell(f, a, b)] as f64;
                    ((1.0 - t) * (1.0 - s) * at(i0, j0) + t * (1.0 - s) * at(i0 + 1, j0) + (1.0 - t) * s * at(i0, j0 + 1) + t * s * at(i0 + 1, j0 + 1)) as f32
                } else {
                    coarse.sample(v, grid.centre(c))
                }
            })
            .collect()
    }

    /// The fields spread.
    pub fn apply(&self, grid: &Grid, fields: &[&[f32]]) -> Vec<Vec<f32>> {
        let Some(coarse) = &self.coarse else {
            return fields.iter().map(|f| f.to_vec()).collect();
        };
        Spread::means(coarse, grid, fields)
            .iter()
            .map(|v| {
                let vf: Vec<f32> = v.iter().map(|&x| x as f32).collect();
                Spread::read_back(coarse, &vf, grid)
            })
            .collect()
    }

    /// `field` spread over the cells where `mask` holds only, as their mean
    /// (0 where the mask does not hold): on the coarse grid, the spread of the
    /// field over the spread of the mask, read back once.
    pub fn within(&self, grid: &Grid, field: &[f32], mask: &[bool]) -> Vec<f32> {
        let Some(coarse) = &self.coarse else {
            return field.iter().zip(mask).map(|(&v, &k)| if k { v } else { 0.0 }).collect();
        };
        let m: Vec<f32> = mask.iter().map(|&v| v as u8 as f32).collect();
        let f: Vec<f32> = field.iter().zip(mask).map(|(&v, &k)| if k { v } else { 0.0 }).collect();
        let means = Spread::means(coarse, grid, &[&f, &m]);
        let ratio: Vec<f32> = means[0].iter().zip(&means[1]).map(|(&s, &w)| if w > 1e-12 { (s / w) as f32 } else { 0.0 }).collect();
        Spread::read_back(coarse, &ratio, grid).into_iter().zip(mask).map(|(v, &k)| if k { v } else { 0.0 }).collect()
    }
}
