//! A piece of a globe in place of the island (docs/rules/land.md, "Stage 5b:
//! a piece of a globe"; docs/designs/globe.md, "Stage 5b").
//!
//! With `land.globe.enabled` the land is not drawn from an island's plan and
//! worn by the core's eroder: a small planet is made from the island's number
//! (`isostate_globe::make`), its plates moved through the eras and its land
//! worn by the rain (`isostate_globe::wear`); the area of 240 km north to south
//! by 168 east to west that crosses the most climates is found on it
//! (`flat::played`) and laid flat on the core's cells and nodes, north up, 84
//! cells across by 120 down (`flat::hand_over`, `Frame::CORE_GLOBE`). This file
//! keeps what the core reads of that (`Area`), on disk as well as in hand, and
//! builds the `World` from it:
//!
//! - the ground, the sea, the rock, the loose cover and the water's ways,
//!   discharge and lakes are the planet's; the core draws the rivers on them
//!   (`landwater::draw_water`: wet ground, the lines traced from its own least
//!   stream, meanders, oxbows, the course cut into the ground) and reduces it
//!   all to cells as it reduces the island (`landcells::make_world`);
//! - the island's plan, its eroder, its lakes scooped, the sea let in, the
//!   floors planed, its rain and runoff are not run: rain and runoff by month
//!   are the planet's climate;
//! - coal and ore are the planet's coal and iron within a mine's reach;
//! - the map's outermost ring of cells is the frontier: wilderness the game
//!   does not enter (no town, road, farm or works), where the played area
//!   meets the rest of the planet. Water runs in across it and out across it;
//!   trade with the world goes by sea, as on the island;
//! - the climate, each cell's twelve months, is carried in `Landform::climate`
//!   (`Months`), made again from the planet each time and never recorded.
//!
//! Off, nothing here runs and the island is as it was to the bit.
//!
//! A planet takes about a minute on all threads, so each made `Area` is kept on
//! disk by the island's number, the globe's settings and the format's version
//! (`cache_path`), and a second game on the same planet, or a saved game
//! played again from its seed, reads it in a few hundredths of a second.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use isostate_globe::flat::{self, Flat, Frame};
use isostate_globe::{Settings, Worn};
/// The globe's knobs, what a knob is, and the planet's progress line, for the
/// viewer, which reads the globe through the core.
pub use isostate_globe::{KNOBS, knobs::Knob, progress};

use crate::landform::{Design, Grid, LandParams, ROCK_SOFT, Relief, Routing, seed_of};
use crate::landwater::{Lake, Water, draw_water};
use crate::params::Params;
use crate::rng::land_stream;
use crate::world::World;

/// The map the globe's land is laid on: 84 cells across by 120 down, north
/// up (`Frame::CORE_GLOBE`). The switch asks for it (`check`).
pub const GLOBE_W: usize = 84;
pub const GLOBE_H: usize = 120;

/// The frontier's width, cells: the map's outermost ring.
pub const WILD: usize = 1;

/// The version of what is kept on disk: raised by hand whenever the globe
/// crate or this file changes what an `Area` holds, so that a kept planet
/// made by an older rule is made again.
pub const FORMAT: u32 = 1;

/// The switch and the globe's knobs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GlobeParams {
    /// The land a piece of a globe.
    pub enabled: bool,
    /// The players' knobs turned (`isostate_globe::KNOBS`, by key: `rain`,
    /// `land`, `radius`, ...), each its value; a knob not named is at its
    /// default. Each value is clamped into the knob's range when the planet
    /// is made, so that a knob makes a strange planet and never a broken one.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub knobs: BTreeMap<String, f64>,
}

impl GlobeParams {
    /// Off, with no knob turned: the island.
    pub fn off(&self) -> bool {
        *self == GlobeParams::default()
    }

    /// The planet's settings: the default's with every knob named turned.
    pub fn settings(&self) -> Result<Settings, String> {
        let mut s = Settings::default();
        for (key, &v) in &self.knobs {
            let k = isostate_globe::knobs::knob(key).ok_or_else(|| format!("the globe has no knob called {key:?}; its knobs are {}", knob_names()))?;
            k.set(&mut s, v);
        }
        Ok(s)
    }
}

/// The knobs' keys, for a sentence that lists them.
pub fn knob_names() -> String {
    KNOBS.iter().map(|k| k.key).collect::<Vec<_>>().join(", ")
}

/// What the switch asks of the rest of the parameters: the new land, and
/// the map of 84 by 120 cells the planet's area is laid on.
pub fn check(P: &Params) -> Result<(), String> {
    let g = &P.land.globe;
    if !g.enabled {
        return Ok(());
    }
    if !P.land.enabled {
        return Err("land.globe: a piece of a globe is the new land's, and land.enabled is off".to_string());
    }
    if (P.W, P.H) != (GLOBE_W, GLOBE_H) {
        return Err(format!("land.globe: the globe's area is laid on a map of {GLOBE_W} by {GLOBE_H} cells, north up; set W={GLOBE_W} and H={GLOBE_H} too (the island's settings' globe=1 does both)"));
    }
    g.settings().map(|_| ())
}

// ------------------------------------------------------------------ what is kept

/// A lake of the area.
#[derive(Clone, Debug, PartialEq)]
pub struct AreaLake {
    pub level_m: f64,
    pub area_km2: f64,
    pub depth_m: f64,
    /// Its middle, cell units.
    pub x: f32,
    pub y: f32,
    /// The node it spills through, or `NONE` (a closed lake, or one that
    /// runs out across the frontier).
    pub outlet: u32,
    /// What flows out, m³/s.
    pub outflow: f64,
    /// A closed lake with water in it.
    pub salt: bool,
}

/// Each cell's climate, month by month (January first), at the cell's mean
/// ground: what a plant or a farmer asks of a place. `Landform::climate`.
///
/// For the catalogue of living things (the viewer's `living.rs`, on another
/// branch, which works out its own `Climate::of` from the same twelve
/// months): a cell's `season(c, tilt_deg)`, the four numbers a plant asks
/// of a place, worked out as the land reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Months {
    pub w: usize,
    pub h: usize,
    /// Mean temperature, °C.
    pub temp_c: Vec<[f32; 12]>,
    /// Rain, mm.
    pub rain_mm: Vec<[f32; 12]>,
    /// Runoff, mm: rain less Thornthwaite's evaporation, where more.
    pub runoff_mm: Vec<[f32; 12]>,
    /// The Köppen class (`isostate_globe::Koppen as u8`).
    pub koppen: Vec<u8>,
    /// The cell's middle's latitude, degrees north.
    pub lat_deg: Vec<f32>,
}

impl Months {
    /// The coldest month's mean, °C.
    pub fn coldest_c(&self, c: usize) -> f32 {
        self.temp_c[c].iter().copied().fold(f32::INFINITY, f32::min)
    }
    /// The warmest month's mean, °C.
    pub fn warmest_c(&self, c: usize) -> f32 {
        self.temp_c[c].iter().copied().fold(f32::NEG_INFINITY, f32::max)
    }
    /// Growing degree-days over `base_c` (5 °C is the usual), from the months' means.
    pub fn growing_degree_days(&self, c: usize, base_c: f32) -> f32 {
        const DAYS: [f32; 12] = [31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
        self.temp_c[c].iter().zip(DAYS).map(|(&t, d)| (t - base_c).max(0.0) * d).sum()
    }
    /// The year's rain, mm.
    pub fn rain_year_mm(&self, c: usize) -> f32 {
        self.rain_mm[c].iter().sum()
    }
    /// The Köppen class's name ("Cfb").
    pub fn koppen_name(&self, c: usize) -> &'static str {
        isostate_globe::Koppen::ALL.get(self.koppen[c] as usize).map_or("", |k| k.name())
    }
    /// What a plant or a farmer asks of cell `c`'s year (`season`), on a planet
    /// whose axis is tilted `tilt_deg`.
    pub fn season(&self, c: usize, tilt_deg: f64) -> Season {
        season(self.lat_deg[c], &self.temp_c[c], &self.rain_mm[c], tilt_deg)
    }
}

/// The colour a map draws a land cell of Köppen class `k` (`Months::koppen`)
/// in: the colour of the biome the globe draws that class as
/// (`isostate_globe::Biome::colour`; the class's biome by the globe's own
/// rule, which the globe keeps to itself, said again here), RGB. Ice is the
/// caller's, from `Area::ice_m`.
pub fn biome_colour(k: u8) -> [u8; 3] {
    use isostate_globe::{Biome, Koppen::*};
    let Some(&class) = isostate_globe::Koppen::ALL.get(k as usize) else { return Biome::Tundra.colour() };
    match class {
        Af | Am => Biome::Rainforest,
        Aw => Biome::Savanna,
        BWh => Biome::HotDesert,
        BWk => Biome::ColdDesert,
        BSh | BSk => Biome::Steppe,
        Csa | Csb | Csc | Dsa | Dsb => Biome::MediterraneanScrub,
        Cwa | Cwb | Cwc | Cfa | Cfb | Cfc | Dwa | Dwb | Dfa | Dfb => Biome::TemperateForest,
        Dsc | Dsd | Dwc | Dwd | Dfc | Dfd => Biome::BorealForest,
        ET => Biome::Tundra,
        EF => Biome::Ice,
    }
    .colour()
}

// ------------------------------------------------------------------ the year a place has

/// What a plant, a crop or a farmer asks of a place's twelve months: the
/// four numbers the catalogue of living things reads (the coldest month, the
/// warmest, the warmth of the growing season, how wet the year is) and the
/// water a year's plants can use, which the land's corn reads (`growth`).
/// One function, `season`, works them all out, so that the land and the
/// catalogue read a place alike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Season {
    /// The coldest and the warmest month's mean, °C.
    pub coldest_c: f32,
    pub warmest_c: f32,
    /// Degree-days above 5 °C, from the months' means.
    pub growing_dd: f32,
    /// The year's rain over its evaporation (Thornthwaite's): under 0.2 arid,
    /// 0.2 to 0.5 semi-arid, over 0.65 humid; 10 where nothing evaporates, and
    /// never more.
    pub wetness: f32,
    /// The year's rain and the water the warmth would take up (Thornthwaite's
    /// evaporation), mm.
    pub rain_mm: f32,
    pub evaporation_mm: f32,
    /// The water the plants use and give back, mm: month by month the lesser
    /// of the month's rain and its evaporation (no water kept in the soil
    /// from month to month).
    pub used_mm: f32,
}

/// The year a place has, from its latitude (degrees north) and its twelve
/// months' mean temperature (°C) and rain (mm), January first, on a planet
/// whose axis is tilted `tilt_deg` (Earth's 23.4). The evaporation is the
/// globe's own (`isostate_globe::climate::thornthwaite`), as its runoff is.
pub fn season(lat_deg: f32, temp_c: &[f32; 12], rain_mm: &[f32; 12], tilt_deg: f64) -> Season {
    const DAYS: [f32; 12] = [31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
    let evap = isostate_globe::climate::thornthwaite(temp_c, (lat_deg as f64).to_radians(), tilt_deg.to_radians());
    let rain: f64 = rain_mm.iter().map(|&v| v as f64).sum();
    let ev: f64 = evap.iter().sum();
    let used: f64 = (0..12).map(|m| (rain_mm[m] as f64).min(evap[m])).sum();
    Season {
        coldest_c: temp_c.iter().copied().fold(f32::INFINITY, f32::min),
        warmest_c: temp_c.iter().copied().fold(f32::NEG_INFINITY, f32::max),
        growing_dd: temp_c.iter().zip(DAYS).map(|(&t, d)| (t - 5.0).max(0.0) * d).sum(),
        wetness: if ev > 1.0 { (rain / ev).min(10.0) as f32 } else { 10.0 },
        rain_mm: rain as f32,
        evaporation_mm: ev as f32,
        used_mm: used as f32,
    }
}

/// The island's own climate, England's: the mean of each month at Central
/// England's stations, 1961 to 1990 (9.5 °C the year), and 800 mm of rain
/// spread over the months as England's falls, at 52.5° N. A piece of a globe's
/// land is read against it, so that a cell with the island's climate keeps
/// the island's corn land.
pub const ISLAND_LAT_DEG: f32 = 52.5;
pub const ISLAND_TEMP_C: [f32; 12] = [3.8, 3.8, 5.7, 7.9, 11.2, 14.2, 16.1, 15.8, 13.6, 10.6, 6.5, 4.7];
pub const ISLAND_RAIN_MM: [f32; 12] = [78.0, 57.0, 61.0, 55.0, 56.0, 58.0, 56.0, 70.0, 68.0, 78.0, 80.0, 83.0];
/// Earth's tilt, degrees, for the island's year.
pub const EARTH_TILT_DEG: f64 = 23.4;

/// The island's year (`season` of `ISLAND_TEMP_C` and `ISLAND_RAIN_MM`).
pub fn island_season() -> Season {
    season(ISLAND_LAT_DEG, &ISLAND_TEMP_C, &ISLAND_RAIN_MM, EARTH_TILT_DEG)
}

/// A year's growth of plants from the water they use and give back, g of dry
/// matter a square metre: Lieth and Box's Thornthwaite Memorial model (1972),
/// `3000 (1 - exp(-0.0009695 (E - 20)))` with E the water used, mm. It reads
/// warmth and water together, since a month's evaporation is its warmth and
/// what it uses of it is its rain; where the year is warm and dry it gives
/// less than Lieth's Miami model, which reads the year's rain alone.
pub fn growth(used_mm: f64) -> f64 {
    3000.0 * (1.0 - (-0.0009695 * (used_mm - 20.0)).exp()).max(0.0)
}

/// How much of the corn's need for warmth a year meets: none below 600
/// degree-days over 5 °C, all from 1,100, smoothly between. Barley and oats,
/// the hardiest corn, want about 1,000 to ripen; England's year has 1,750.
pub fn ripens(growing_dd: f64) -> f64 {
    crate::landform::smoothstep(600.0, 1100.0, growing_dd)
}

/// How a cell of a piece of a globe is read for its corn, against the island:
/// its year's growth over the island's year's, times how far its corn
/// ripens. `river` is the share of the cell that a river's water reaches (its
/// flood plain), where the plants use all the water the warmth would take up,
/// whatever the rain (the Nile's valley). 1 for the island's own year.
pub fn corn_climate(s: &Season, river: f64) -> f64 {
    let used = s.used_mm as f64 + river.clamp(0.0, 1.0) * (s.evaporation_mm - s.used_mm).max(0.0) as f64;
    growth(used) / growth(island_season().used_mm as f64) * ripens(s.growing_dd as f64)
}

/// The tree line: trees stand where the warmest month's mean reaches 10 °C
/// (smoothly from 9 to 11), and where the year is not arid (none under a
/// wetness of 0.2, all from the humid 0.65).
pub fn trees_grow(s: &Season) -> f64 {
    use crate::landform::smoothstep;
    smoothstep(9.0, 11.0, s.warmest_c as f64) * smoothstep(0.2, 0.65, s.wetness as f64)
}

/// The terrain of a cell of a piece of a globe, from its roughness and its
/// cold, not from its height above the sea: mountains where the relief inside
/// the cell is over 260 m, the ground's mean slope is over 0.2 (where the
/// island's plough gives up), or the warmest month stays under 10 °C (above
/// the tree line, where no corn ripens); hills where the relief is over 50 m,
/// as the island's; else lowland, however high the plateau stands.
pub fn terrain(relief_m: f64, slope: f64, s: &Season) -> u8 {
    use crate::world::{HILLS, LOWLAND, MOUNTAINS};
    if relief_m > MOUNTAIN_RELIEF_M || slope > MOUNTAIN_SLOPE || s.warmest_c < 10.0 {
        MOUNTAINS
    } else if relief_m > HILL_RELIEF_M {
        HILLS
    } else {
        LOWLAND
    }
}

/// The island's relief limits, m, kept on the globe; and the slope (the
/// steepest fall from a node of 500 m to a neighbour, a cell's mean) that
/// makes a mountain there. (A slope for hills, 0.05, was tried: it added
/// 5 to 13 cells an area to the relief's, so the relief alone says it.)
pub const MOUNTAIN_RELIEF_M: f64 = 260.0;
pub const HILL_RELIEF_M: f64 = 50.0;
pub const MOUNTAIN_SLOPE: f64 = 0.2;

/// What the core keeps of the played area of a planet, and builds the land
/// from: the `Flat` less what only the globe's checks read.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    /// Cells across and down, and nodes to a cell's side.
    pub w: usize,
    pub h: usize,
    pub fine: usize,
    // nodes, row-major
    pub sea: Vec<bool>,
    /// The ground, m against the sea (the sea's floor, a lake's bed, the ice's top).
    pub ground_m: Vec<f32>,
    /// The loose cover, m, and today's ice, m.
    pub laid_m: Vec<f32>,
    pub ice_m: Vec<f32>,
    /// The core's seven rocks (`landform::ROCK_*`), 255 under the sea.
    pub rock: Vec<u8>,
    /// Coal and iron within 300 m, 0 to 255 as the planet's columns grade them.
    pub coal: Vec<f32>,
    pub iron: Vec<f32>,
    /// Where each node's water goes, or `NONE` (`end` says why: a closed lake
    /// or basin, the frontier).
    pub rcv: Vec<u32>,
    pub end: Vec<u8>,
    /// Land nodes, each after the node its water goes to.
    pub order: Vec<u32>,
    /// The water's surface, m.
    pub surface_m: Vec<f64>,
    /// Mean discharge, m³/s, and the area draining through, km².
    pub q: Vec<f32>,
    pub area_km2: Vec<f32>,
    /// The lake a node lies under, or `NONE`.
    pub lake: Vec<u32>,
    pub lakes: Vec<AreaLake>,
    /// Water running in across the frontier: the node it comes in at and m³/s.
    pub inflow: Vec<(u32, f32)>,
    // cells
    pub months: Months,
    /// The area's middle, degrees, and the planet's radius, km.
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub radius_km: f64,
    /// The year's wind at the middle, as the map has it (x across, y down), a unit vector.
    pub wind: (f64, f64),
    /// A small map of the whole planet (longitude across, latitude down,
    /// `map_w` by `map_h`, RGB) and the played area's outline on it, as
    /// points in fractions of the map's width and height.
    pub map_w: usize,
    pub map_h: usize,
    pub map_rgb: Vec<u8>,
    pub outline: Vec<(f32, f32)>,
    /// What the water faults the hand-over found, if any (`Flat::faults`).
    pub faults: Vec<String>,
}

/// The planet's small map's size, pixels.
pub const MAP_W: usize = 240;
pub const MAP_H: usize = 120;

impl Area {
    /// What the core keeps of the area `f` of the worn planet `w`.
    pub fn from_flat(p: &isostate_globe::Planet, w: &Worn, f: &Flat) -> Area {
        use isostate_globe::grid::{from_lat_lon, V3};
        let (cw, ch) = (f.frame.w, f.frame.h);
        let cell_km = f.frame.cell_m / 1000.0;
        let lat_of = |q: V3| q[2].clamp(-1.0, 1.0).asin().to_degrees();
        let mut lat_deg = Vec::with_capacity(cw * ch);
        for y in 0..ch {
            for x in 0..cw {
                lat_deg.push(lat_of(f.point((x as f64 + 0.5) * cell_km, (y as f64 + 0.5) * cell_km)) as f32);
            }
        }
        // the wind at the middle, through the year: east and north on the planet, x and -y here
        let mid = from_lat_lon(f.area.lat, f.area.lon);
        let cc = p.climate.grid.cell_of(mid);
        let (mut e, mut nn) = (0.0f64, 0.0f64);
        for m in 0..12 {
            e += p.climate.wind[m][cc][0] as f64;
            nn += p.climate.wind[m][cc][1] as f64;
        }
        let l = e.hypot(nn);
        let wind = if l > 1e-9 { (e / l, -nn / l) } else { (1.0, 0.0) };
        // the planet's small map, and the area's outline on it
        let mut map_rgb = Vec::with_capacity(MAP_W * MAP_H * 3);
        for py in 0..MAP_H {
            let lat = (90.0 - (py as f64 + 0.5) * 180.0 / MAP_H as f64).to_radians();
            for px in 0..MAP_W {
                let lon = (-180.0 + (px as f64 + 0.5) * 360.0 / MAP_W as f64).to_radians();
                let c = w.grid.cell_of(from_lat_lon(lat, lon));
                let rgb = if w.ice(c) > 1.0 {
                    [236.0, 240.0, 244.0]
                } else if w.sea[c] {
                    isostate_globe::picture::height_colour(w.height_m[c].min(-1.0) as f64)
                } else {
                    isostate_globe::picture::height_colour(w.height_m[c].max(1.0) as f64)
                };
                map_rgb.extend(rgb.iter().map(|&v| v.clamp(0.0, 255.0) as u8));
            }
        }
        let (fw_km, fh_km) = (cw as f64 * cell_km, ch as f64 * cell_km);
        let mut outline = Vec::new();
        for k in 0..=64 {
            let t = k as f64 / 16.0;
            let (fx, fy) = match k / 16 {
                0 => (t * fw_km, 0.0),
                1 => (fw_km, (t - 1.0) * fh_km),
                2 => ((3.0 - t) * fw_km, fh_km),
                _ => (0.0, (4.0 - t).max(0.0) * fh_km),
            };
            let q = f.point(fx, fy);
            let (lat, lon) = (q[2].clamp(-1.0, 1.0).asin(), q[1].atan2(q[0]));
            outline.push((((lon.to_degrees() + 180.0) / 360.0) as f32, ((90.0 - lat.to_degrees()) / 180.0) as f32));
        }
        let coal = f.riches.iter().map(|r| r[0]).collect();
        let iron = f.riches.iter().map(|r| r[1]).collect();
        Area {
            w: cw,
            h: ch,
            fine: f.frame.fine,
            sea: f.sea.clone(),
            ground_m: f.ground_m.clone(),
            laid_m: f.laid_m.clone(),
            ice_m: f.ice_m.clone(),
            rock: f.core_rock.clone(),
            coal,
            iron,
            rcv: f.rcv.clone(),
            end: f.end.clone(),
            order: f.order.clone(),
            surface_m: f.surface_m.clone(),
            q: f.q.clone(),
            area_km2: f.area_km2.clone(),
            lake: f.lake.clone(),
            lakes: f
                .lakes
                .iter()
                .map(|l| AreaLake { level_m: l.level_m, area_km2: l.area_km2, depth_m: l.depth_m, x: l.x, y: l.y, outlet: l.outlet, outflow: l.outflow, salt: l.salt })
                .collect(),
            inflow: f.frontier.inflow.iter().map(|c| (c.node, c.q)).collect(),
            months: Months {
                w: cw,
                h: ch,
                temp_c: f.temp_c.clone(),
                rain_mm: f.rain_mm.clone(),
                runoff_mm: f.runoff_mm.clone(),
                koppen: f.koppen.iter().map(|&k| k as u8).collect(),
                lat_deg,
            },
            lat_deg: f.area.lat.to_degrees(),
            lon_deg: f.area.lon.to_degrees(),
            radius_km: f.area.radius_km,
            wind,
            map_w: MAP_W,
            map_h: MAP_H,
            map_rgb,
            outline,
            faults: f.faults(),
        }
    }

    pub fn fw(&self) -> usize {
        self.w * self.fine
    }
    pub fn fh(&self) -> usize {
        self.h * self.fine
    }
}

// ------------------------------------------------------------------ the cache

static CACHE_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
static MAKING: Mutex<()> = Mutex::new(());

/// Where made planets' areas are kept: the folder set by `set_cache_dir` (the
/// viewer sets one beside its saved games), else `ISOSTATE_GLOBE_CACHE` from
/// the environment, else `isostate-globe` in the machine's temporary folder.
/// Reading one in place of making it gives the same land to the bit.
pub fn cache_dir() -> PathBuf {
    if let Some(d) = CACHE_DIR.lock().ok().and_then(|d| d.clone()) {
        return d;
    }
    match std::env::var_os("ISOSTATE_GLOBE_CACHE") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => std::env::temp_dir().join("isostate-globe"),
    }
}

/// How many planets the folder `set_cache_dir` names keeps (the viewer's,
/// beside the saved games): the four last made or played. Each is 9 to 10 MB
/// and every new knob setting makes one, so eight are about 77 MB; four is
/// a game's planet and three tried beside it, and one pruned is made again
/// in a minute when it is asked for. A folder named by `ISOSTATE_GLOBE_CACHE`
/// or the temporary folder is never pruned, so that a sweep over eight
/// islands keeps all eight.
pub const PLANETS_KEPT: usize = 4;

/// Keep made planets' areas in `dir` from now on, the last `PLANETS_KEPT` made
/// or played and no more.
pub fn set_cache_dir(dir: PathBuf) {
    if let Ok(mut d) = CACHE_DIR.lock() {
        *d = Some(dir);
    }
}

fn fnv(bytes: &[u8], mut h: u64) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}
const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

/// The file a planet's area is kept in: by the island's number, the globe's
/// settings (every one, as the knobs set them) and `FORMAT` with the
/// workspace's version, which the globe crate shares.
pub fn cache_path(seed: u64, g: &GlobeParams) -> Result<PathBuf, String> {
    let s = g.settings()?;
    let key = format!("{FORMAT} {} {seed} {}", env!("CARGO_PKG_VERSION"), serde_json::to_string(&s).map_err(|e| e.to_string())?);
    Ok(cache_dir().join(format!("planet-{seed}-{:016x}.bin", fnv(key.as_bytes(), FNV0))))
}

/// Whether the area for this island and these knobs is kept on disk already.
pub fn cached(seed: u64, g: &GlobeParams) -> bool {
    cache_path(seed, g).is_ok_and(|p| p.is_file())
}

/// The area for island `seed` under the knobs `g`: read from disk where it is
/// kept, else made (about a minute on all threads) and kept.
pub fn area(seed: u64, g: &GlobeParams) -> Result<Area, String> {
    let path = cache_path(seed, g)?;
    let pruned = CACHE_DIR.lock().ok().is_some_and(|d| d.is_some());
    if let Some(a) = read(&path) {
        if pruned {
            played(&path);
        }
        return Ok(a);
    }
    // one planet made at a time in a program: a second ask waits, and reads what the first kept
    let _making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(a) = read(&path) {
        return Ok(a);
    }
    let a = make(seed, &g.settings()?)?;
    // a folder that cannot be written to costs only the time: the area is made again next time
    let _ = write(&path, &a);
    if pruned && let Some(dir) = path.parent() {
        prune(dir, PLANETS_KEPT);
    }
    Ok(a)
}

/// Mark a kept planet as played now, so that pruning keeps it.
fn played(path: &Path) {
    if let Ok(f) = std::fs::File::options().append(true).open(path) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// Keep the `n` planets in `dir` last made or played (`planet-*.bin`, by the
/// time each was last written or played) and delete the rest. Returns how
/// many were deleted. Nothing else in the folder is touched.
pub fn prune(dir: &Path, n: usize) -> usize {
    let Ok(list) = std::fs::read_dir(dir) else { return 0 };
    let mut kept: Vec<(std::time::SystemTime, PathBuf)> = list
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|f| f.to_str()).is_some_and(|f| f.starts_with("planet-") && f.ends_with(".bin")))
        .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
        .collect();
    kept.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    kept.iter().skip(n).filter(|(_, p)| std::fs::remove_file(p).is_ok()).count()
}

/// Keep `a` on disk as the area for island `seed` under the knobs `g` (a test
/// keeps a small planet so in place of the full one).
pub fn keep(seed: u64, g: &GlobeParams, a: &Area) -> Result<(), String> {
    let path = cache_path(seed, g)?;
    write(&path, a).map_err(|e| format!("{}: {e}", path.display()))
}

/// The small planet of the globe's own tests (the plates on 48 cells a side,
/// the wear on 48, 72 and 96: seconds where the full planet takes a minute),
/// for the core's and the viewer's tests to make and `keep` in the full one's place.
pub fn small_planet() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, wear: isostate_globe::Wear { n_mid: 72, n_fine: 96, steps_coarse: 10, steps_mid: 4, steps_fine: 2, ..Default::default() }, ..Settings::default() }
}

/// Make the planet, wear it, find its played area and lay it flat.
pub fn make(seed: u64, s: &Settings) -> Result<Area, String> {
    isostate_globe::progress::say("the plates");
    let p = isostate_globe::make(seed, s);
    isostate_globe::progress::say("the rivers' wear");
    let w = isostate_globe::wear(&p);
    isostate_globe::progress::say("the played area");
    let (a, _) = flat::played(&p, &w).ok_or_else(|| format!("planet {seed} has no area of 240 by 168 km that is half land"))?;
    let f = flat::hand_over(&p, &w, &a, &Frame::CORE_GLOBE);
    let out = Area::from_flat(&p, &w, &f);
    isostate_globe::progress::say("made");
    Ok(out)
}

struct Out(Vec<u8>);

impl Out {
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }
    fn bytes(&mut self, v: &[u8]) {
        self.u64(v.len() as u64);
        self.0.extend_from_slice(v);
    }
    fn f32s(&mut self, v: &[f32]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_bits().to_le_bytes());
        }
    }
    fn u32s(&mut self, v: &[u32]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
    fn f64s(&mut self, v: &[f64]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_bits().to_le_bytes());
        }
    }
    fn months(&mut self, v: &[[f32; 12]]) {
        self.f32s(&v.iter().flatten().copied().collect::<Vec<f32>>());
    }
    fn text(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }
}

struct In<'a>(&'a [u8]);

impl In<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        if self.0.len() < n {
            return None;
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn f64(&mut self) -> Option<f64> {
        Some(f64::from_bits(self.u64()?))
    }
    fn len(&mut self, size: usize) -> Option<usize> {
        let n = self.u64()? as usize;
        if n.checked_mul(size)? > self.0.len() { None } else { Some(n) }
    }
    fn bytes(&mut self) -> Option<Vec<u8>> {
        let n = self.len(1)?;
        Some(self.take(n)?.to_vec())
    }
    fn f32s(&mut self) -> Option<Vec<f32>> {
        let n = self.len(4)?;
        Some(self.take(4 * n)?.chunks_exact(4).map(|b| f32::from_bits(u32::from_le_bytes(b.try_into().unwrap()))).collect())
    }
    fn u32s(&mut self) -> Option<Vec<u32>> {
        let n = self.len(4)?;
        Some(self.take(4 * n)?.chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect())
    }
    fn f64s(&mut self) -> Option<Vec<f64>> {
        let n = self.len(8)?;
        Some(self.take(8 * n)?.chunks_exact(8).map(|b| f64::from_bits(u64::from_le_bytes(b.try_into().unwrap()))).collect())
    }
    fn months(&mut self) -> Option<Vec<[f32; 12]>> {
        let v = self.f32s()?;
        if v.len() % 12 != 0 {
            return None;
        }
        Some(v.chunks_exact(12).map(|m| m.try_into().unwrap()).collect())
    }
    fn text(&mut self) -> Option<String> {
        String::from_utf8(self.bytes()?).ok()
    }
}

const MAGIC: &[u8; 8] = b"ISGLOBE\0";

/// The area as bytes: every number to the bit, and a checksum at the end.
pub fn to_bytes(a: &Area) -> Vec<u8> {
    let mut o = Out(MAGIC.to_vec());
    o.u64(FORMAT as u64);
    for v in [a.w, a.h, a.fine, a.map_w, a.map_h] {
        o.u64(v as u64);
    }
    for v in [a.lat_deg, a.lon_deg, a.radius_km, a.wind.0, a.wind.1] {
        o.f64(v);
    }
    o.bytes(&a.sea.iter().map(|&b| b as u8).collect::<Vec<u8>>());
    o.f32s(&a.ground_m);
    o.f32s(&a.laid_m);
    o.f32s(&a.ice_m);
    o.bytes(&a.rock);
    o.f32s(&a.coal);
    o.f32s(&a.iron);
    o.u32s(&a.rcv);
    o.bytes(&a.end);
    o.u32s(&a.order);
    o.f64s(&a.surface_m);
    o.f32s(&a.q);
    o.f32s(&a.area_km2);
    o.u32s(&a.lake);
    o.u64(a.lakes.len() as u64);
    for l in &a.lakes {
        for v in [l.level_m, l.area_km2, l.depth_m, l.outflow] {
            o.f64(v);
        }
        o.f32s(&[l.x, l.y]);
        o.u32s(&[l.outlet, l.salt as u32]);
    }
    o.u32s(&a.inflow.iter().map(|i| i.0).collect::<Vec<u32>>());
    o.f32s(&a.inflow.iter().map(|i| i.1).collect::<Vec<f32>>());
    o.months(&a.months.temp_c);
    o.months(&a.months.rain_mm);
    o.months(&a.months.runoff_mm);
    o.bytes(&a.months.koppen);
    o.f32s(&a.months.lat_deg);
    o.bytes(&a.map_rgb);
    o.f32s(&a.outline.iter().flat_map(|p| [p.0, p.1]).collect::<Vec<f32>>());
    o.u64(a.faults.len() as u64);
    for f in &a.faults {
        o.text(f);
    }
    let sum = fnv(&o.0, FNV0);
    o.u64(sum);
    o.0
}

/// An area read back from `to_bytes`, or None where the bytes are not one
/// (another format, cut short, the checksum wrong).
pub fn from_bytes(b: &[u8]) -> Option<Area> {
    if b.len() < MAGIC.len() + 16 || &b[..8] != MAGIC {
        return None;
    }
    let (body, sum) = b.split_at(b.len() - 8);
    if fnv(body, FNV0) != u64::from_le_bytes(sum.try_into().ok()?) {
        return None;
    }
    let mut i = In(&body[8..]);
    if i.u64()? != FORMAT as u64 {
        return None;
    }
    let (w, h, fine, map_w, map_h) = (i.u64()? as usize, i.u64()? as usize, i.u64()? as usize, i.u64()? as usize, i.u64()? as usize);
    let (lat_deg, lon_deg, radius_km, wx, wy) = (i.f64()?, i.f64()?, i.f64()?, i.f64()?, i.f64()?);
    let sea = i.bytes()?.into_iter().map(|b| b != 0).collect();
    let (ground_m, laid_m, ice_m) = (i.f32s()?, i.f32s()?, i.f32s()?);
    let rock = i.bytes()?;
    let (coal, iron) = (i.f32s()?, i.f32s()?);
    let rcv = i.u32s()?;
    let end = i.bytes()?;
    let order = i.u32s()?;
    let surface_m = i.f64s()?;
    let (q, area_km2) = (i.f32s()?, i.f32s()?);
    let lake = i.u32s()?;
    let nl = i.u64()? as usize;
    let mut lakes = Vec::new();
    for _ in 0..nl {
        let (level_m, area_km2, depth_m, outflow) = (i.f64()?, i.f64()?, i.f64()?, i.f64()?);
        let xy = i.f32s()?;
        let os = i.u32s()?;
        if xy.len() != 2 || os.len() != 2 {
            return None;
        }
        lakes.push(AreaLake { level_m, area_km2, depth_m, x: xy[0], y: xy[1], outlet: os[0], outflow, salt: os[1] != 0 });
    }
    let (inn, inq) = (i.u32s()?, i.f32s()?);
    let months = Months { w, h, temp_c: i.months()?, rain_mm: i.months()?, runoff_mm: i.months()?, koppen: i.bytes()?, lat_deg: i.f32s()? };
    let map_rgb = i.bytes()?;
    let ol = i.f32s()?;
    let nf = i.u64()? as usize;
    let mut faults = Vec::new();
    for _ in 0..nf.min(10_000) {
        faults.push(i.text()?);
    }
    let a = Area {
        w,
        h,
        fine,
        sea,
        ground_m,
        laid_m,
        ice_m,
        rock,
        coal,
        iron,
        rcv,
        end,
        order,
        surface_m,
        q,
        area_km2,
        lake,
        lakes,
        inflow: inn.into_iter().zip(inq).collect(),
        months,
        lat_deg,
        lon_deg,
        radius_km,
        wind: (wx, wy),
        map_w,
        map_h,
        map_rgb,
        outline: ol.chunks_exact(2).map(|p| (p[0], p[1])).collect(),
        faults,
    };
    // every array the length its grid says
    let (n, cells) = (a.fw() * a.fh(), w * h);
    let nodes_ok = [a.sea.len(), a.ground_m.len(), a.laid_m.len(), a.ice_m.len(), a.rock.len(), a.coal.len(), a.iron.len(), a.rcv.len(), a.end.len(), a.surface_m.len(), a.q.len(), a.area_km2.len(), a.lake.len()].iter().all(|&l| l == n);
    let cells_ok = [a.months.temp_c.len(), a.months.rain_mm.len(), a.months.runoff_mm.len(), a.months.koppen.len(), a.months.lat_deg.len()].iter().all(|&l| l == cells);
    (nodes_ok && cells_ok && a.map_rgb.len() == map_w * map_h * 3).then_some(a)
}

fn read(path: &Path) -> Option<Area> {
    from_bytes(&std::fs::read(path).ok()?)
}

fn write(path: &Path, a: &Area) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    // written beside and then put in place, so that a reader never finds half a file
    let tmp = path.with_extension(format!("part{}", std::process::id()));
    std::fs::write(&tmp, to_bytes(a))?;
    std::fs::rename(&tmp, path)
}

// ------------------------------------------------------------------ the land

/// The world for island `seed` on a piece of its globe (`landcells::generate_land`
/// with `land.globe` on). Panics, in a sentence, where the planet has no area to
/// play (a knob at a strange end) or the map is not the globe's 84 by 120.
pub fn generate_land(seed: u64, W: usize, H: usize, n_towns: usize, P: &LandParams) -> World {
    let a = area(seed, &P.globe).unwrap_or_else(|e| panic!("the globe's land for island {seed}: {e}"));
    build(&a, seed, W, H, n_towns, P)
}

/// The globe's land where its planet is kept on disk, else a map of sea with
/// no land yet (the start page's small map while the planet is made).
pub fn sketch_land(seed: u64, W: usize, H: usize, n_towns: usize, P: &LandParams) -> World {
    if cached(seed, &P.globe) {
        return generate_land(seed, W, H, n_towns, P);
    }
    let N = W * H;
    World {
        W,
        H,
        land: vec![false; N],
        h: vec![0.0; N],
        terrain: vec![0; N],
        down: vec![-1; N],
        acc: vec![0.0; N],
        river: vec![false; N],
        navigable: vec![false; N],
        coast: vec![false; N],
        fertility: vec![0.0; N],
        pasture: vec![0.0; N],
        forest_pot: vec![0.0; N],
        rock: vec![0.0; N],
        clay: vec![0.0; N],
        ore: vec![0.0; N],
        coal: vec![0.0; N],
        jitter: vec![0.0; N],
        town_sites: Vec::new(),
        forest0: vec![0.0; N],
        landform: None,
    }
}

/// Where a piece of a globe lies on its planet: its middle, degrees north and
/// east, and the planet's radius, km.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub radius_km: f64,
}

static PLACE: Mutex<Option<Place>> = Mutex::new(None);

/// Where the piece of a globe this program last built a world on lies, if
/// it has built one (the viewer's card says it in a game).
pub fn place() -> Option<Place> {
    PLACE.lock().ok().and_then(|p| *p)
}

/// How the planet's coal and iron (0 to 255, the grade within 300 m) become
/// the core's fields (0 to 1, a seam or body worth working from 0.18 and 0.15):
/// a cell's mean grade over its dry nodes, over 255, times these, times the
/// island's `coal` and `ore` settings.
pub const COAL_SCALE: f64 = 4.0;
pub const IRON_SCALE: f64 = 4.0;

/// The world from a kept area.
pub fn build(a: &Area, seed: u64, W: usize, H: usize, n_towns: usize, P: &LandParams) -> World {
    assert!((W, H) == (a.w, a.h), "the globe's area is {} by {} cells and the map {W} by {H}: set W={} and H={}", a.w, a.h, a.w, a.h);
    let g = Grid { w: a.fw(), h: a.fh(), k: a.fine };
    let (n, N) = (g.n(), W * H);
    let none = isostate_globe::wear::NONE;
    // the core's noise is drawn from the land's stream as an island's plan draws it first
    let mut rng = land_stream(seed);
    let mut seeds = [0u64; 12];
    for s in seeds.iter_mut() {
        *s = seed_of(&mut rng);
    }
    let d = Design {
        W,
        H,
        seeds,
        wind: a.wind,
        spine: [(0.0, 0.0); 3],
        belt_w: 0.0,
        gaps: Vec::new(),
        tables: Vec::new(),
        basins: Vec::new(),
        lowland_lake: false,
        upland_lakes: 0,
        coal: Vec::new(),
        ore: Vec::new(),
        band_ang: 0.0,
        band_len: 1.0,
        shore: 0.0,
    };
    let z: Vec<f64> = a.ground_m.iter().map(|&v| v as f64).collect();
    let relief = Relief {
        k: g.k,
        w: g.w,
        h: g.h,
        z: z.clone(),
        sed: (0..n).map(|k| if a.sea[k] { 0.0 } else { a.laid_m[k].max(0.0) as f64 }).collect(),
        worn: vec![0.0; n],
        rock: a.rock.iter().map(|&r| if r == 255 { ROCK_SOFT } else { r }).collect(),
        khard: vec![1.0; n],
        coal: vec![0.0; n],
    };
    let node_km2 = g.dx() * g.dx() / 1e6;
    // a node whose water goes no further on the map drains to itself (`landwater::draw_water`)
    let rcv: Vec<u32> = (0..n).map(|k| if a.rcv[k] == none { k as u32 } else { a.rcv[k] }).collect();
    let rt = Routing::given(a.surface_m.clone(), rcv, a.order.clone(), a.area_km2.iter().map(|&v| (v as f64 / node_km2).max(1.0)).collect());
    let lake_id: Vec<u16> = a.lake.iter().map(|&l| if l == none { 0 } else { (l + 1).min(u16::MAX as u32) as u16 }).collect();
    let at = |k: u32| (((k as usize % g.w) as f32 + 0.5) / g.k as f32, ((k as usize / g.w) as f32 + 0.5) / g.k as f32);
    let lakes: Vec<Lake> = a
        .lakes
        .iter()
        .map(|l| Lake {
            level: l.level_m as f32,
            area_km2: l.area_km2 as f32,
            depth: l.depth_m as f32,
            x: l.x,
            y: l.y,
            // a closed lake has no outlet: its middle, under its own water
            outlet: if l.outlet == none { (l.x, l.y) } else { at(l.outlet) },
            outflow: l.outflow as f32,
        })
        .collect();
    let lake_level: Vec<f64> = a.lakes.iter().map(|l| l.level_m).collect();
    let flow: Vec<f64> = (0..n).map(|k| if a.sea[k] { 0.0 } else { a.q[k] as f64 }).collect();
    let rain: Vec<f64> = (0..N).map(|c| a.months.rain_mm[c].iter().map(|&v| v as f64).sum()).collect();
    let mut runoff = vec![0.0f32; 12 * N];
    for c in 0..N {
        for m in 0..12 {
            runoff[m * N + c] = a.months.runoff_mm[c][m];
        }
    }
    let mut wt = Water { k: g.k, w: g.w, h: g.h, z, sea: a.sea.clone(), rt, lake_id, lakes, flow, hand: Vec::new(), wet: Vec::new(), owner: Vec::new(), rivers: Vec::new(), oxbows: Vec::new(), rain, runoff, drowned: 0.0 };
    draw_water(&d, P, &relief, &mut wt, &lake_level, &vec![false; n]);
    // the land read by each cell's year and its slope, not its height (docs/rules/land.md, "Stage 5c1")
    let mut world = crate::landcells::make_world_in(&d, P, &relief, &wt, &mut rng, n_towns, Some(&a.months));

    // coal and ore: the planet's coal and iron within a mine's reach
    let (mut coal, mut iron, mut dry) = (vec![0.0f64; N], vec![0.0f64; N], vec![0usize; N]);
    for k in 0..n {
        if !a.sea[k] && a.lake[k] == none {
            let c = g.cell(k);
            coal[c] += a.coal[k] as f64;
            iron[c] += a.iron[k] as f64;
            dry[c] += 1;
        }
    }
    let rich = P.riches;
    for c in 0..N {
        let (co, ir) = if world.land[c] && dry[c] > 0 { (coal[c] / dry[c] as f64 / 255.0 * COAL_SCALE * rich.coal, iron[c] / dry[c] as f64 / 255.0 * IRON_SCALE * rich.ore) } else { (0.0, 0.0) };
        world.coal[c] = if co > 0.18 { co.min(1.0) } else { 0.0 };
        world.ore[c] = if ir > 0.15 { ir.min(1.0) } else { 0.0 };
    }

    // the frontier: wilderness, its woods left standing and nothing else to be had
    let lf = world.landform.as_deref_mut().expect("the land's form");
    lf.wild = (0..N).map(|c| c % W < WILD || c / W < WILD || c % W >= W - WILD || c / W >= H - WILD).collect();
    for c in 0..N {
        if lf.wild[c] {
            world.fertility[c] = 0.0;
            world.pasture[c] = 0.0;
            world.rock[c] = 0.0;
            world.clay[c] = 0.0;
            world.ore[c] = 0.0;
            world.coal[c] = 0.0;
            lf.site[c] = 0.0;
            lf.site_kind[c] = crate::landcells::SITE_NONE;
        }
    }
    lf.climate = Some(Box::new(a.months.clone()));
    if let Ok(mut p) = PLACE.lock() {
        *p = Some(Place { lat_deg: a.lat_deg, lon_deg: a.lon_deg, radius_km: a.radius_km });
    }
    world
}
