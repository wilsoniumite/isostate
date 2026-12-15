//! The game's land: a piece of a globe (docs/rules/land.md, "Stage 5b: a
//! piece of a globe"; docs/designs/globe.md, "Stage 5b"). The land as it
//! comes since stage 5c2, and from 0.3.0 the only land a game is played on.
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
//! Off, nothing here runs: that is the tests' frozen island
//! (`params::test_island`), which no game is played on.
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
use isostate_globe::{Settings, Worn, m};
/// The globe's knobs, what a knob is, and the planet's progress line, for the
/// viewer, which reads the globe through the core.
pub use isostate_globe::{KNOBS, knobs::Knob, progress};

use crate::landform::{CELL_M, Design, Grid, LandParams, ROCK_SOFT, Relief, Routing, seed_of};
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
/// made by an older rule is made again. It is in the planet's name
/// (`planet_name`), so a planet of another format is never found.
///
/// 2 (14 December 2026): the planet's sines, exponentials and powers are
/// the pure-Rust `libm`'s (`isostate_globe::m`) and no longer the system's,
/// so that a planet is the same to the byte on Windows, Linux and the Mac;
/// every planet's bytes moved, its settings did not.
///
/// 3 (15 December 2026): an `Area` carries each node's depth to the top of
/// its coal and iron and what of them shows at the surface (`coal_top_m`,
/// `coal_shown`; prospecting's stage 1, docs/designs/prospecting.md). The
/// planet and its ground are as they were, to the bit: only what is handed
/// over grew, so `FORMAT_SINCE` stays where it was.
pub const FORMAT: u32 = 3;

/// The first marked version whose planets are of this `FORMAT`. A save
/// written by an earlier version stood on a planet that this version makes
/// anew, with other ground, other towns and other names (`made_anew`, and
/// `Save::planet_anew`, which the card of a game gone on with reads). Raised
/// with `FORMAT`, to the version that will first carry the new format, when
/// the new format's ground is other than the old's (3 left it at 0.5.0: its
/// planets are 2's with more handed over).
pub const FORMAT_SINCE: &str = "0.5.0";

/// Whether a game saved by `version` stood on a planet that this version
/// makes anew: a version before `FORMAT_SINCE`. A version that does not read
/// as numbers ("0.4.2") is not said to be earlier.
pub fn made_anew(version: &str) -> bool {
    let numbers = |v: &str| v.trim().split('.').map(|n| n.parse::<u64>().ok()).collect::<Option<Vec<u64>>>();
    match (numbers(version), numbers(FORMAT_SINCE)) {
        (Some(v), Some(since)) => v < since,
        _ => false,
    }
}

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
    /// Where the player put the region on the planet: its middle's latitude
    /// and longitude, degrees north and east (`--island lat=30,lon=-45`,
    /// `--set land.globe.lat=30`), both or neither. Neither, as the game
    /// comes: the area that crosses the most climates (`flat::played`), to
    /// the bit as before. Where the area there is less than half land, or has
    /// no sea for a ship to come in by, the region is moved to the nearest
    /// place where it is both (`chosen`). Written only when given, so that a
    /// run's parameters written before read back as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lon: Option<f64>,
    /// The planet's lowland, "arcshore" (docs/designs/globe.md, "The arms
    /// measured together" and "The lowland made the game's"): the six
    /// settings of `ARCSHORE` laid on the planet's after its knobs. On in the
    /// game since 14 December 2026 (`game()`); off in `Default`, as every
    /// rule's default is, so that parameters written before read back as
    /// they were. Off, the planet is the one every game had until then, to
    /// the bit, under its old file's name; on, the settings differ, so the
    /// planet is another and is kept under a name of its own (`cache_path`).
    /// A save made before keeps its own land (`save::Save::lowland`).
    /// Written only when on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub arcshore: bool,
    /// The high mountains by their cause (docs/designs/globe.md, "The high
    /// mountains by their cause" and "The fold's second try"): a riding
    /// continent shortens over its trench (`isostate_globe::Settings::shorten`),
    /// on arcs whose magma is laid behind the whole trench (`arc_whole`), both
    /// laid on the lowland, so that on it means the lowland too (the land's
    /// model 3, `model`). Off in `Default`, as every rule's default is, and
    /// written only when on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shorten: bool,
}

/// The latest of the land's models (`GlobeParams::model`).
pub const LAND_MODEL: u32 = 3;

/// The planet's lowland as measured on 11 December 2026 (lowland-d, the arm
/// called "arcshore"): the plates' arcs yield sooner and stand no higher
/// than their neighbours, the arcs' rock is narrower, the deltas build fronts
/// in the 500 m wear, the rivers fill their own drowned valleys, and the
/// ice-age sea falls in a sawtooth. Deep time's deltas and the noises are
/// left as they are. Each is a name of `isostate_globe::Settings::set`.
pub const ARCSHORE: [(&str, &str); 6] = [
    ("arc_yield_km", "0.8"),
    ("arc_bump_m", "0"),
    ("rock.arc_km", "0.4"),
    ("wear.delta", "true"),
    ("ice.river_fill", "true"),
    ("ice.sawtooth", "true"),
];

impl GlobeParams {
    /// The game's land: a piece of a globe with the planet's lowland
    /// (`arcshore`, since 14 December 2026), no knob turned. (`Default` stays
    /// off, as every rule's does, so that a run's parameters written before
    /// the globe was the land, or before the lowland was the game's, read
    /// back as what they were.)
    pub fn game() -> GlobeParams {
        GlobeParams { enabled: true, arcshore: true, ..GlobeParams::default() }
    }

    /// The region's middle where the player put it, degrees north and east.
    pub fn at(&self) -> Option<(f64, f64)> {
        self.lat.zip(self.lon)
    }

    /// Off, with no knob turned: the tests' frozen island.
    pub fn off(&self) -> bool {
        *self == GlobeParams::default()
    }

    /// The land's model, which a save keeps (`save::Save::model`): 1 the
    /// planet before the lowland, 2 the lowland (`arcshore`), 3 the lowland
    /// with the margins' shortening (`shorten`). The next change of the land
    /// is a number here, not another field of a save.
    pub fn model(&self) -> u32 {
        if self.shorten { 3 } else if self.arcshore { 2 } else { 1 }
    }

    /// The land of a model (`model`): 1 neither switch, 2 the lowland, 3 the
    /// lowland and the shortening; a later number than this version knows is
    /// refused.
    pub fn set_model(&mut self, model: u32) -> Result<(), String> {
        if !(1..=LAND_MODEL).contains(&model) {
            return Err(format!("the land's model {model} is not one this version makes (1 to {LAND_MODEL})"));
        }
        self.arcshore = model >= 2;
        self.shorten = model >= 3;
        Ok(())
    }

    /// The planet's settings: the default's with every knob named turned,
    /// the lowland's laid on them where `arcshore` or `shorten` is on, and
    /// the margins' shortening and the arcs laid behind the whole trench
    /// where `shorten` is.
    pub fn settings(&self) -> Result<Settings, String> {
        let mut s = Settings::default();
        for (key, &v) in &self.knobs {
            let k = isostate_globe::knobs::knob(key).ok_or_else(|| format!("the globe has no knob called {key:?}; its knobs are {}", knob_names()))?;
            k.set(&mut s, v);
        }
        if self.arcshore || self.shorten {
            for (name, v) in ARCSHORE {
                s.set(name, v).map_err(|e| format!("land.globe.arcshore: {e}"))?;
            }
        }
        if self.shorten {
            s.shorten = true;
            s.arc_whole = true;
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
        return Err("land.globe: a piece of a globe is made by the land's rule, and land.enabled is off; the game has one land, and both stay on".to_string());
    }
    if (P.W, P.H) != (GLOBE_W, GLOBE_H) {
        return Err(format!("land.globe: the globe's area is laid on a map of {GLOBE_W} by {GLOBE_H} cells, north up, and W and H are left at {GLOBE_W} and {GLOBE_H}"));
    }
    g.settings()?;
    check_at(g.lat, g.lon).map_err(|e| format!("land.globe: {e}"))
}

/// Whether a region's middle can be laid where it is asked for: both its
/// latitude and its longitude, or neither, each on the planet.
pub fn check_at(lat: Option<f64>, lon: Option<f64>) -> Result<(), String> {
    match (lat, lon) {
        (None, None) => Ok(()),
        (Some(_), None) | (None, Some(_)) => Err("the region's middle is given by its lat and lon together, or by neither".to_string()),
        (Some(la), Some(lo)) if !(-90.0..=90.0).contains(&la) || !(-180.0..=180.0).contains(&lo) => Err(format!("the region's middle, lat {la} and lon {lo}: the latitude is -90 to 90 degrees and the longitude -180 to 180")),
        _ => Ok(()),
    }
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
    3000.0 * (1.0 - m::exp(-0.0009695 * (used_mm - 20.0))).max(0.0)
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
/// the tree line, where no corn ripens); hills where the ground's mean slope is
/// over one in twenty (`HILL_SLOPE`); else lowland, however high the plateau
/// stands and however far it tilts.
pub fn terrain(relief_m: f64, slope: f64, s: &Season) -> u8 {
    use crate::world::{HILLS, LOWLAND, MOUNTAINS};
    if relief_m > MOUNTAIN_RELIEF_M || slope > MOUNTAIN_SLOPE || s.warmest_c < 10.0 {
        MOUNTAINS
    } else if slope > HILL_SLOPE {
        HILLS
    } else {
        LOWLAND
    }
}

/// The island's relief limit for mountains, m, kept on the globe; and the
/// slopes (the steepest fall from a node of 500 m to a neighbour, a cell's
/// mean) that make a mountain and a hill there.
///
/// Until stage 5c2 a hill was the island's: 50 m of relief inside the cell.
/// On the island that is a fair mark, since its lowland is nearly level (three
/// fifths of its land falls less than 1 in 40). A piece of a globe stands high
/// and tilts: a plateau's flank falling 1 in 40 has 50 m of relief across a
/// 2 km cell and no hill on it, and half to three quarters of every area read
/// as hills. So a hill is read from what it costs. The carter pays 1.7 times
/// the lowland's cost on hills (`transport::TERRAIN_COST`): on the gravel
/// roads of 1750 a team draws about a fifteenth of its load on the level, and
/// 1.7 times that up a gradient of 1 in 21. The plough (`level`, which falls
/// from a slope of 0.025 to nothing at 0.2) has lost a twentieth of the corn
/// at 1 in 20. Both say about one in twenty.
pub const MOUNTAIN_RELIEF_M: f64 = 260.0;
pub const MOUNTAIN_SLOPE: f64 = 0.2;
pub const HILL_SLOPE: f64 = 0.05;
/// The island's hill, 50 m of relief inside a cell: no longer read on the
/// globe (above), kept for the probe that sets the two side by side.
pub const HILL_RELIEF_M: f64 = 50.0;

/// The best a year can do for corn, against England's (`corn_climate` is cut
/// off here where the land reads it, landcells.rs). The year's growth in the
/// wet tropics is up to twice England's, and until stage 5c2 it was held back
/// only by the field's own limit of 1, so that steep or poor tropical ground
/// read as England's best. What farming before 1900 got from such land was not
/// more corn than England's best: the growth stands in the forest, not in a
/// soil the rain has leached (a cleared field bears two or three crops and
/// then lies ten or twenty years), no winter breaks the pests' year, the
/// grain keeps badly, and where the tsetse fly is no ox draws the plough. Where
/// tropical land did feed more people than England's, on wet rice, it was
/// ground a river waters and renews, which is the flood plain's silt here. So
/// no year is better for corn than England's, and the soil, the slope and the
/// silt tell as they do there.
pub const CORN_BEST: f64 = 1.0;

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
    /// Coal's and iron's depth below the ground to the top of the first layer
    /// holding them within 300 m, m, the least over the node's points that
    /// hold any (infinite where none does); and the part of `coal` and `iron`
    /// that shows at the surface, 0 to theirs (`Flat::top_m`, `Flat::shown`;
    /// prospecting's stage 1, `prospect::Deposits`).
    pub coal_top_m: Vec<f32>,
    pub iron_top_m: Vec<f32>,
    pub coal_shown: Vec<f32>,
    pub iron_shown: Vec<f32>,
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
        let lat_of = |q: V3| m::asin(q[2].clamp(-1.0, 1.0)).to_degrees();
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
        let l = m::hypot(e, nn);
        let wind = if l > 1e-9 { (e / l, -nn / l) } else { (1.0, 0.0) };
        // the planet's small map, and the area's outline on it
        let map_rgb = whole_map(w);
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
            let (lat, lon) = (m::asin(q[2].clamp(-1.0, 1.0)), m::atan2(q[1], q[0]));
            outline.push((((lon.to_degrees() + 180.0) / 360.0) as f32, ((90.0 - lat.to_degrees()) / 180.0) as f32));
        }
        let coal = f.riches.iter().map(|r| r[0]).collect();
        let iron = f.riches.iter().map(|r| r[1]).collect();
        let (coal_top_m, iron_top_m) = (f.top_m.iter().map(|r| r[0]).collect(), f.top_m.iter().map(|r| r[1]).collect());
        let (coal_shown, iron_shown) = (f.shown.iter().map(|r| r[0]).collect(), f.shown.iter().map(|r| r[1]).collect());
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
            coal_top_m,
            iron_top_m,
            coal_shown,
            iron_shown,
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

// ------------------------------------------------------------------ the gate's areas

/// The landing gate's eight pieces of a globe (`sweep --seeds gate`; stage
/// 5c2, docs/designs/globe.md): a planet's number, the globe's knobs it is
/// made with (none: the planet as it comes), and what it is there for. Chosen
/// from planets 1 to 40 for what they cover between them, not for how their
/// histories run: every area as it comes crosses tropical, dry and temperate
/// ground (the area's search asks for all three), so each is named for what it
/// has most of or alone. Chosen again on 15 December 2026 on the lowland's
/// planets (`arcshore`), where five of the eight chosen on 5 December no
/// longer had what they were named for (docs/designs/globe.md, "The gate's
/// eight chosen again").
pub const GATE_AREAS: [(u64, &str, &str); 8] = [
    (11, "", "temperate and wet, a long coast, a great river coming in"),
    (7, "", "dry, with coal and ore"),
    (33, "", "tropical"),
    (5, "", "cold winters, rich ground"),
    (4, "radius=220", "ice in sight"),
    (3, "", "a long coast, rivers coming in, rich ground"),
    (17, "", "mostly inland, the most coal"),
    (39, "", "poor ground, high and bare, next to no coal"),
];

// ------------------------------------------------------------------ the cache

static CACHE_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
static CARRIED_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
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

/// Look in `dir` too for a planet's area before one is made: the folder of
/// planets a release carries beside the program (docs/RELEASING.md), so that
/// the first game does not wait a minute for its planet. A carried planet is
/// read where it lies and never written, pruned or marked played, and it is
/// used only when its file's name is the one `cache_path` gives: the same
/// format, version, number and settings. One made by another version is not
/// found, and the planet is made and kept as ever.
pub fn set_carried_dir(dir: PathBuf) {
    if let Ok(mut d) = CARRIED_DIR.lock() {
        *d = Some(dir);
    }
}

/// The carried planet for a kept planet's file, if a release carries it: the
/// file of the same name in the carried folder.
fn carried(planet: &Path, dir: Option<&Path>) -> Option<PathBuf> {
    let p = dir?.join(planet.file_name()?);
    p.is_file().then_some(p)
}

fn carried_for(planet: &Path) -> Option<PathBuf> {
    let dir = CARRIED_DIR.lock().ok().and_then(|d| d.clone());
    carried(planet, dir.as_deref())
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
/// workspace's version, which the globe crate shares. A region the player
/// put somewhere (`GlobeParams::at`) is kept beside the planet's own, its
/// name the planet's with a key of the place after it
/// (`planet-7-873c31272021cc03-1f0c5a9d33e2b7a4.bin`); the region as the game
/// comes keeps the name it always had.
pub fn cache_path(seed: u64, g: &GlobeParams) -> Result<PathBuf, String> {
    let planet = planet_name(seed, g)?;
    Ok(cache_dir().join(match g.at() {
        None => format!("{planet}.bin"),
        Some((la, lo)) => format!("{planet}-{:016x}.bin", fnv(format!("{} {}", la.to_bits(), lo.to_bits()).as_bytes(), FNV0)),
    }))
}

/// The start of the name of every file that keeps a region of this planet:
/// `planet-7-873c31272021cc03`. The planet's own view keeps its globe under
/// it too (`planet-7-873c31272021cc03.globe`, `isostate-planet`).
pub fn planet_name(seed: u64, g: &GlobeParams) -> Result<String, String> {
    let s = g.settings()?;
    let key = format!("{FORMAT} {} {seed} {}", env!("CARGO_PKG_VERSION"), serde_json::to_string(&s).map_err(|e| e.to_string())?);
    Ok(format!("planet-{seed}-{:016x}", fnv(key.as_bytes(), FNV0)))
}

/// Whether the area for this island and these knobs is kept on disk already,
/// or carried by the release.
pub fn cached(seed: u64, g: &GlobeParams) -> bool {
    cache_path(seed, g).is_ok_and(|p| p.is_file() || carried_for(&p).is_some())
}

/// What a command says before it plays pieces of a globe whose planets are not
/// kept yet (`to_make`: each seed with its parameters), so that nobody waits a
/// minute a planet at a silent prompt; nothing when every planet is kept or no
/// land is a piece of a globe.
pub fn wait_line(to_make: &[(u64, &Params)]) -> Option<String> {
    let mut seeds: Vec<u64> = to_make.iter().filter(|(s, P)| P.land.enabled && P.land.globe.enabled && !cached(*s, &P.land.globe)).map(|(s, _)| *s).collect();
    seeds.sort_unstable();
    seeds.dedup();
    let list = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
    match seeds.len() {
        0 => None,
        1 => Some(format!("planet {list} is not kept yet: making it takes a minute or more, once (kept in {})", cache_dir().display())),
        n => Some(format!("planets {list} are not kept yet: making them takes a minute or more each, once ({n} planets, one at a time; kept in {})", cache_dir().display())),
    }
}

/// The area for island `seed` under the knobs `g`: read from disk where it is
/// kept, else read from the release's carried planets, else made (about a
/// minute on all threads) and kept.
pub fn area(seed: u64, g: &GlobeParams) -> Result<Area, String> {
    let path = cache_path(seed, g)?;
    let pruned = CACHE_DIR.lock().ok().is_some_and(|d| d.is_some());
    if let Some(a) = read(&path) {
        if pruned {
            played(&path);
        }
        return Ok(a);
    }
    // a carried planet that cannot be read (cut short, its checksum wrong) is passed over
    if let Some(a) = carried_for(&path).and_then(|p| read(&p)) {
        return Ok(a);
    }
    // one planet made at a time in a program: a second ask waits, and reads what the first kept
    let _making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(a) = read(&path) {
        return Ok(a);
    }
    // and no planet by two programs at once, whatever the folder: the core's tests are eighty
    // programs side by side, and each would make the same planet on all threads. Different
    // planets are made side by side by different programs
    let turn = Turn::take(&path);
    if let Some(a) = read(&path) {
        return Ok(a);
    }
    let a = make_in_turn(seed, &g.settings()?, g.at(), &turn, planet_name(seed, g).ok())?;
    // a folder that cannot be written to costs only the time: the area is made again next time
    let _ = write(&path, &a);
    if pruned && let Some(dir) = path.parent() {
        prune(dir, PLANETS_KEPT);
    }
    Ok(a)
}

/// A program's turn at making one planet in a folder of kept planets: a file
/// beside the planet's own, named as it is with `.making` for `.bin`
/// (`planet-7-873c31272021cc03.making`), made by the one program that may make
/// that planet and removed when it has done. Another program that wants the
/// same planet waits for the file to go (looking every fifth of a second, and
/// no longer once the planet is kept), and takes a lock left by a program that
/// died: one not touched for `TURN_STALE_S`, which the maker touches at every
/// step of the planet's making. Where the folder cannot be written the turn is
/// nobody's and the planet is made anyway.
///
/// The lock is one a planet (since 5 December 2026; it was one a folder,
/// `making.lock`, for a day), so programs that want different planets make
/// them side by side: the core's tests on a machine with no planet kept make
/// theirs so (ten planets in 796 seconds on 5 December 2026, where eleven one
/// after another took 1,305). A planet's making already uses every thread, so
/// side by side they share the machine and the gain is small: about eighty
/// seconds a planet either way. Two programs still never make the same
/// planet, and one program still makes one planet at a time (`MAKING`).
struct Turn(Option<PathBuf>);

/// The lock's file for a kept planet's file.
fn turn_file(planet: &Path) -> PathBuf {
    planet.with_extension("making")
}

/// How long a planet's lock nobody has touched stands before another program
/// takes it, seconds: the longest a planet's slowest step takes on a busy
/// machine, several times over.
const TURN_STALE_S: u64 = 600;

impl Turn {
    fn take(planet: &Path) -> Turn {
        let Some(dir) = planet.parent() else { return Turn(None) };
        if std::fs::create_dir_all(dir).is_err() {
            return Turn(None);
        }
        let lock = turn_file(planet);
        loop {
            match std::fs::File::options().write(true).create_new(true).open(&lock) {
                Ok(mut f) => {
                    use std::io::Write;
                    let _ = writeln!(f, "{}", std::process::id());
                    return Turn(Some(lock));
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if planet.is_file() {
                        return Turn(None);
                    }
                    let stale = std::fs::metadata(&lock).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() > TURN_STALE_S);
                    if stale {
                        let _ = std::fs::remove_file(&lock);
                        continue;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
                Err(_) => return Turn(None),
            }
        }
    }

    /// Say the maker is still at work (`make_in_turn` calls it between its steps).
    fn touch(&self) {
        if let Some(p) = &self.0
            && let Ok(f) = std::fs::File::options().append(true).open(p)
        {
            let _ = f.set_modified(std::time::SystemTime::now());
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        if let Some(p) = &self.0 {
            let _ = std::fs::remove_file(p);
        }
    }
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
    make_at(seed, s, None)
}

/// `make`, the region laid where the player put it (`at`, degrees north and
/// east; `chosen`), or where the game puts it when `at` is None.
pub fn make_at(seed: u64, s: &Settings, at: Option<(f64, f64)>) -> Result<Area, String> {
    make_in_turn(seed, s, at, &Turn(None), None)
}

fn make_in_turn(seed: u64, s: &Settings, at: Option<(f64, f64)>, turn: &Turn, planet: Option<String>) -> Result<Area, String> {
    let pw = match planet.as_deref().and_then(in_hand) {
        Some(pw) => pw,
        None => {
            // (the planet in hand, if another, is let go before this one is made: one is held at a time)
            if let Ok(mut h) = IN_HAND.lock() {
                *h = None;
            }
            isostate_globe::progress::say("the plates");
            MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let p = isostate_globe::make(seed, s);
            turn.touch();
            isostate_globe::progress::say("the rivers' wear");
            let w = isostate_globe::wear(&p);
            turn.touch();
            // the whole planet's views, kept beside its regions (a folder that cannot be written to
            // costs only the views)
            if let Some(name) = &planet {
                let _ = write_bytes(&cache_dir().join(format!("{name}.views")), &views_to_bytes(&Views::of(&p, &w)));
            }
            let pw = std::sync::Arc::new((p, w));
            if let Some(name) = planet {
                hold(name, pw.clone());
            }
            pw
        }
    };
    let (p, w) = (&pw.0, &pw.1);
    isostate_globe::progress::say("the played area");
    let out = lay_flat(seed, p, w, at)?;
    isostate_globe::progress::say("made");
    Ok(out)
}

/// The region of a worn planet laid flat on the core's grid: where the game
/// puts it (`at` None) or with its middle at `at` (`chosen`).
fn lay_flat(seed: u64, p: &isostate_globe::Planet, w: &Worn, at: Option<(f64, f64)>) -> Result<Area, String> {
    let a = chosen(p, w, at).ok_or_else(|| format!("planet {seed} has no area of 240 by 168 km that is half land"))?;
    let f = flat::hand_over(p, w, &a, &Frame::CORE_GLOBE);
    Ok(Area::from_flat(p, w, &f))
}

/// Lay the region `g` asks for (`GlobeParams::at`) flat on a planet already
/// made and worn, and keep it, with the whole planet's views beside it, as
/// `area` would have made and kept them: the planet's own view does this for
/// a region picked on its globe, so that the game begun there opens at once.
pub fn keep_region(seed: u64, g: &GlobeParams, p: &isostate_globe::Planet, w: &Worn) -> Result<(), String> {
    let a = lay_flat(seed, p, w, g.at())?;
    keep(seed, g, &a)?;
    let name = planet_name(seed, g)?;
    let _ = write_bytes(&cache_dir().join(format!("{name}.views")), &views_to_bytes(&Views::of(p, w)));
    if CACHE_DIR.lock().ok().is_some_and(|d| d.is_some()) {
        prune(&cache_dir(), PLANETS_KEPT);
    }
    Ok(())
}

// ------------------------------------------------------------------ the planet in hand

static HOLDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A planet made and worn, as it is held in hand.
pub type Whole = std::sync::Arc<(isostate_globe::Planet, Worn)>;
static IN_HAND: Mutex<Option<(String, Whole)>> = Mutex::new(None);

/// Keep the last planet made in hand, worn, from now on (the start page turns
/// it on): a region moved on it is then laid flat in a fraction of a second,
/// where making the planet again takes a minute. One planet is held at a
/// time, about a gigabyte; the commands and the tests hold none.
pub fn hold_planets(on: bool) {
    HOLDING.store(on, std::sync::atomic::Ordering::Relaxed);
    if !on && let Ok(mut h) = IN_HAND.lock() {
        *h = None;
    }
}

fn hold(name: String, pw: Whole) {
    if HOLDING.load(std::sync::atomic::Ordering::Relaxed) && let Ok(mut h) = IN_HAND.lock() {
        *h = Some((name, pw));
    }
}

fn in_hand(name: &str) -> Option<Whole> {
    IN_HAND.lock().ok()?.as_ref().filter(|(n, _)| n == name).map(|(_, pw)| pw.clone())
}

/// Whether the planet of island `seed` under the knobs `g` is held in hand,
/// so that any region of it is laid flat at once (`hold_planets`).
pub fn planet_in_hand(seed: u64, g: &GlobeParams) -> bool {
    planet_name(seed, g).is_ok_and(|n| in_hand(&n).is_some())
}

/// The planet of island `seed` under the knobs `g`, made and worn, where it is
/// in hand: the planet's own view, opened on the start page, draws the page's
/// planet and does not make it a second time.
pub fn whole_in_hand(seed: u64, g: &GlobeParams) -> Option<Whole> {
    in_hand(&planet_name(seed, g).ok()?)
}

/// Hold a planet made elsewhere (the planet's own view makes one with its
/// film) as the planet of island `seed` under the knobs `g`, where holding is
/// on (`hold_planets`), in place of any other: the page's map, Make planet and
/// Begin then lay its regions flat from it, and make nothing.
pub fn give_to_hand(seed: u64, g: &GlobeParams, whole: Whole) {
    if let Ok(name) = planet_name(seed, g) {
        hold(name, whole);
    }
}

/// One planet made at a time in a program: whoever makes one outside `area`
/// (the planet's own view) holds this while it does, so that a second ask
/// for the same planet waits and finds it in hand.
pub fn making_turn() -> std::sync::MutexGuard<'static, ()> {
    MAKING.lock().unwrap_or_else(|e| e.into_inner())
}

static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many planets this program has made here (`make_in_turn`), for a
/// measure that a planet is made once.
pub fn planets_made() -> usize {
    MADE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether any region of this planet is kept on disk, or carried, or the
/// planet is in hand: whether its whole map can be shown (`planet_map`).
pub fn planet_seen(seed: u64, g: &GlobeParams) -> bool {
    planet_map(seed, g).is_some()
}

/// The small map of the whole planet (`Area::map_rgb`, `MAP_W` by `MAP_H`),
/// from the planet in hand or from any region of it kept on disk or carried,
/// the region as the game comes first; None where none is.
pub fn planet_map(seed: u64, g: &GlobeParams) -> Option<Vec<u8>> {
    let name = planet_name(seed, g).ok()?;
    if let Some(pw) = in_hand(&name) {
        return Some(whole_map(&pw.1));
    }
    let own = cache_dir().join(format!("{name}.bin"));
    let mut paths = vec![own.clone()];
    paths.extend(carried_for(&own));
    if let Ok(list) = std::fs::read_dir(cache_dir()) {
        let mut others: Vec<PathBuf> = list.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.file_name().and_then(|f| f.to_str()).is_some_and(|f| f.starts_with(&format!("{name}-")) && f.ends_with(".bin"))).collect();
        others.sort();
        paths.extend(others);
    }
    paths.iter().filter(|p| p.is_file()).find_map(|p| read(p)).map(|a| a.map_rgb)
}

/// The region's outline on the planet's small map, as `Area::outline` has it
/// (points in fractions of the map's width and height), for a region with its
/// middle at `lat`, `lon` (degrees) on a planet of `radius_km`: drawn before
/// the region is laid flat.
pub fn outline_at(lat: f64, lon: f64, radius_km: f64) -> Vec<(f32, f32)> {
    let a = isostate_globe::area::Area { lat: lat.to_radians(), lon: lon.to_radians(), ns_km: flat::AREA_NS_KM, ew_km: flat::AREA_EW_KM, radius_km };
    let (ew, ns) = (flat::AREA_EW_KM, flat::AREA_NS_KM);
    let mut out = Vec::new();
    for k in 0..=64 {
        let t = k as f64 / 16.0;
        let (x, y) = match k / 16 {
            0 => (t * ew, 0.0),
            1 => (ew, (t - 1.0) * ns),
            2 => ((3.0 - t) * ew, ns),
            _ => (0.0, (4.0 - t).max(0.0) * ns),
        };
        let q = a.point(x - ew / 2.0, ns / 2.0 - y);
        let (la, lo) = (m::asin(q[2].clamp(-1.0, 1.0)), m::atan2(q[1], q[0]));
        out.push((((lo.to_degrees() + 180.0) / 360.0) as f32, ((90.0 - la.to_degrees()) / 180.0) as f32));
    }
    out
}

/// The latitude furthest from the equator a region's middle may be on a
/// planet of `radius_km`, degrees: its frame stays a degree off the pole.
pub fn lat_limit(radius_km: f64) -> f64 {
    90.0 - (flat::AREA_NS_KM / 2.0 / radius_km).to_degrees() - 1.0
}

/// The least share of a region that is land, and the least that is sea:
/// half land, as the game's own search asks (`area::best`), and some sea, so
/// that a ship can come in (landfall's harbour, the trade with the world).
pub const REGION_LAND: f64 = 0.5;
pub const REGION_SEA: f64 = 0.02;

/// The played area of the worn planet: where the game puts it (`at` None:
/// `flat::played`, the area that crosses the most climates), or with its
/// middle at `at` (degrees north and east), its latitude kept off the poles
/// (`lat_limit`) and, where the region there is less than `REGION_LAND` land
/// or `REGION_SEA` sea, moved to the nearest middle on the search's own
/// lattice (`area::best`: every 2 degrees of latitude, about every 12 km of
/// longitude) where it is both. Shares are read at points 8 km apart, the
/// ground as the search reads it (ice on it counted as land). None where no
/// place on the planet will do.
pub fn chosen(p: &isostate_globe::Planet, w: &Worn, at: Option<(f64, f64)>) -> Option<isostate_globe::area::Area> {
    let Some(at) = at else {
        return flat::played(p, w).map(|(a, _)| a);
    };
    let land = |q: isostate_globe::grid::V3| {
        let c = w.grid.cell_of(q);
        w.height_m[c] + w.ice(c) > 0.0
    };
    chosen_by(&land, w.climate.grid.radius_km, at)
}

/// `chosen` for a region put at `at`, the land read by `land` (whether a
/// point of the sphere is land, ice counted as land) on a planet of
/// `radius_km`: the planet's own view runs it on the land it keeps, so that
/// the region it outlines is the one the game will play.
pub fn chosen_by(land: &dyn Fn(isostate_globe::grid::V3) -> bool, radius_km: f64, at: (f64, f64)) -> Option<isostate_globe::area::Area> {
    use isostate_globe::area::Area as Frame;
    let (lat, lon) = at;
    let r = radius_km;
    let frame = |la: f64, lo: f64| Frame { lat: la.to_radians(), lon: lo.to_radians(), ns_km: flat::AREA_NS_KM, ew_km: flat::AREA_EW_KM, radius_km: r };
    let land_share = |a: &Frame| {
        let pts = a.lattice(8.0);
        let on = pts.iter().filter(|&&(_, _, q)| land(q));
        on.count() as f64 / pts.len().max(1) as f64
    };
    let fits = |a: &Frame| {
        let l = land_share(a);
        l >= REGION_LAND && l <= 1.0 - REGION_SEA
    };
    let lim = lat_limit(r);
    let (lat, lon) = (lat.clamp(-lim, lim), if (-180.0..=180.0).contains(&lon) { lon } else { (lon + 180.0).rem_euclid(360.0) - 180.0 });
    let asked = frame(lat, lon);
    if fits(&asked) {
        return Some(asked);
    }
    // the search's lattice, nearest first along the planet's surface
    let mut tries = Vec::new();
    let mut la = -lim;
    while la <= lim {
        let k = ((std::f64::consts::TAU * r * m::cos(la.to_radians())) / 12.0).round().max(1.0) as usize;
        for i in 0..k {
            tries.push((la, -180.0 + i as f64 * 360.0 / k as f64));
        }
        la += 2.0;
    }
    let apart = |a: (f64, f64)| {
        let (p1, p2, dl) = (lat.to_radians(), a.0.to_radians(), (a.1 - lon).to_radians());
        m::acos((m::sin(p1) * m::sin(p2) + m::cos(p1) * m::cos(p2) * m::cos(dl)).clamp(-1.0, 1.0))
    };
    let mut by: Vec<(f64, usize)> = tries.iter().enumerate().map(|(k, &t)| (apart(t), k)).collect();
    by.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    by.into_iter().map(|(_, k)| frame(tries[k].0, tries[k].1)).find(|a| fits(a))
}

/// The whole planet seen three ways, for the start page's map of it: on the
/// small map's pixels (`MAP_W` by `MAP_H`, longitude across, latitude down),
/// whether each is land, its climate's class (`Koppen as u8`, which
/// `biome_colour` reads), and its coal within 300 m of the worn ground (0 to
/// 255, as `Area::coal` grades it). Made with the planet and kept beside its
/// regions (`planet-7-873c31272021cc03.views`, 86 KB), and carried with the
/// release's planet.
#[derive(Clone, Debug, PartialEq)]
pub struct Views {
    pub land: Vec<u8>,
    pub koppen: Vec<u8>,
    pub coal: Vec<u8>,
}

impl Views {
    pub fn of(p: &isostate_globe::Planet, w: &Worn) -> Views {
        use isostate_globe::grid::from_lat_lon;
        let n = MAP_W * MAP_H;
        let mut v = Views { land: vec![0; n], koppen: vec![0; n], coal: vec![0; n] };
        for py in 0..MAP_H {
            let lat = (90.0 - (py as f64 + 0.5) * 180.0 / MAP_H as f64).to_radians();
            for px in 0..MAP_W {
                let lon = (-180.0 + (px as f64 + 0.5) * 360.0 / MAP_W as f64).to_radians();
                let (q, i) = (from_lat_lon(lat, lon), py * MAP_W + px);
                let c = w.grid.cell_of(q);
                v.koppen[i] = w.climate.koppen[w.climate.grid.cell_of(q)] as u8;
                if !w.sea[c] {
                    v.land[i] = 1;
                    v.coal[i] = w.within(p, c, isostate_globe::rock::Rich::Coal, isostate_globe::rock::NEAR_M as f32);
                }
            }
        }
        v
    }
}

const VIEWS_MAGIC: &[u8; 8] = b"ISVIEWS\0";

/// The views as bytes, with a checksum at the end.
pub fn views_to_bytes(v: &Views) -> Vec<u8> {
    let mut o = Out(VIEWS_MAGIC.to_vec());
    for x in [FORMAT as u64, MAP_W as u64, MAP_H as u64] {
        o.u64(x);
    }
    for b in [&v.land, &v.koppen, &v.coal] {
        o.bytes(b);
    }
    let sum = fnv(&o.0, FNV0);
    o.u64(sum);
    o.0
}

/// The views read back; None if the bytes are not whole views of this format.
pub fn views_from_bytes(b: &[u8]) -> Option<Views> {
    let (body, sum) = b.split_at(b.len().checked_sub(8)?);
    if fnv(body, FNV0) != u64::from_le_bytes(sum.try_into().ok()?) || !body.starts_with(VIEWS_MAGIC) {
        return None;
    }
    let mut i = In(&body[8..]);
    if (i.u64()?, i.u64()?, i.u64()?) != (FORMAT as u64, MAP_W as u64, MAP_H as u64) {
        return None;
    }
    let v = Views { land: i.bytes()?, koppen: i.bytes()?, coal: i.bytes()? };
    [&v.land, &v.koppen, &v.coal].iter().all(|x| x.len() == MAP_W * MAP_H).then_some(v)
}

/// The views of the planet of island `seed` under the knobs `g`: kept beside
/// its regions, else carried by the release, else from the planet in hand;
/// None where none is (a planet kept by a build before them).
pub fn planet_views(seed: u64, g: &GlobeParams) -> Option<Views> {
    let name = planet_name(seed, g).ok()?;
    let own = cache_dir().join(format!("{name}.views"));
    let kept = [Some(own.clone()), carried_for(&own)].into_iter().flatten().find_map(|p| views_from_bytes(&std::fs::read(p).ok()?));
    kept.or_else(|| in_hand(&name).map(|pw| Views::of(&pw.0, &pw.1)))
}

/// Make the planet of island `seed` under the knobs `g` as `make` does, with
/// its views: the area as the game comes and the views, each as bytes with
/// the name of the file it is kept in (what a release carries).
pub fn make_carried(seed: u64, g: &GlobeParams) -> Result<[(String, Vec<u8>); 2], String> {
    let s = g.settings()?;
    let p = isostate_globe::make(seed, &s);
    let w = isostate_globe::wear(&p);
    let a = chosen(&p, &w, None).ok_or_else(|| format!("planet {seed} has no area of 240 by 168 km that is half land"))?;
    let area = Area::from_flat(&p, &w, &flat::hand_over(&p, &w, &a, &Frame::CORE_GLOBE));
    let name = planet_name(seed, &GlobeParams { lat: None, lon: None, ..g.clone() })?;
    Ok([(format!("{name}.bin"), to_bytes(&area)), (format!("{name}.views"), views_to_bytes(&Views::of(&p, &w)))])
}

/// The whole planet's small map, by height, as `Area::from_flat` draws it.
fn whole_map(w: &Worn) -> Vec<u8> {
    use isostate_globe::grid::from_lat_lon;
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
    map_rgb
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
    o.f32s(&a.coal_top_m);
    o.f32s(&a.iron_top_m);
    o.f32s(&a.coal_shown);
    o.f32s(&a.iron_shown);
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
    let (coal_top_m, iron_top_m, coal_shown, iron_shown) = (i.f32s()?, i.f32s()?, i.f32s()?, i.f32s()?);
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
        coal_top_m,
        iron_top_m,
        coal_shown,
        iron_shown,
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
    let nodes_ok = [a.sea.len(), a.ground_m.len(), a.laid_m.len(), a.ice_m.len(), a.rock.len(), a.coal.len(), a.iron.len(), a.coal_top_m.len(), a.iron_top_m.len(), a.coal_shown.len(), a.iron_shown.len(), a.rcv.len(), a.end.len(), a.surface_m.len(), a.q.len(), a.area_km2.len(), a.lake.len()].iter().all(|&l| l == n);
    let cells_ok = [a.months.temp_c.len(), a.months.rain_mm.len(), a.months.runoff_mm.len(), a.months.koppen.len(), a.months.lat_deg.len()].iter().all(|&l| l == cells);
    (nodes_ok && cells_ok && a.map_rgb.len() == map_w * map_h * 3).then_some(a)
}

fn read(path: &Path) -> Option<Area> {
    from_bytes(&std::fs::read(path).ok()?)
}

fn write(path: &Path, a: &Area) -> std::io::Result<()> {
    write_bytes(path, &to_bytes(a))
}

fn write_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    // written beside and then put in place, so that a reader never finds half a file
    let tmp = path.with_extension(format!("part{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    // (on Windows a file just written may be held for a moment by whatever scans new files,
    // and the move is then refused: seen once in thirty-two planets. Tried again for two seconds.)
    let mut tries = 0;
    loop {
        match std::fs::rename(&tmp, path) {
            Ok(()) => return Ok(()),
            Err(e) if tries >= 20 => {
                let _ = std::fs::remove_file(&tmp);
                return Err(e);
            }
            Err(_) => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
    }
}

// ------------------------------------------------------------------ the land

/// The world for island `seed` on a piece of its globe (`landcells::generate_land`
/// with `land.globe` on). Panics, in a sentence, where the planet has no area to
/// play (a knob at a strange end) or the map is not the globe's 84 by 120.
pub fn generate_land(seed: u64, W: usize, H: usize, n_towns: usize, P: &LandParams) -> World {
    let a = area(seed, &P.globe).unwrap_or_else(|e| panic!("the globe's land for island {seed}: {e}"));
    build(&a, seed, W, H, n_towns, P)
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

/// The corn land of a world, cells: its fertility summed over the land below
/// the mountains and inside the frontier (where people may live and farm).
pub fn corn_land(world: &World) -> f64 {
    use crate::world::MOUNTAINS;
    let wild = world.landform.as_deref();
    (0..world.land.len()).filter(|&c| world.land[c] && world.terrain[c] != MOUNTAINS && !wild.is_some_and(|lf| lf.is_wild(c))).map(|c| world.fertility[c]).sum()
}

/// The corn land of the island as it comes, cells: the mean of islands 1 to 8, 3,080 to 3,229
/// (`corn_land` of each; `cargo run -p isostate-core --example globe_areas --
/// 1-8 --island` prints them). A ruler for an area's ground, rich or poor,
/// and no rule's: the settled start's people are the start's on any land
/// (stage 5c2 tried them in proportion to the corn land and left it out:
/// docs/designs/globe.md, "Stage 5c2").
pub const ISLAND_CORN_LAND: f64 = 3138.0;

/// How the planet's coal and iron (0 to 255, the grade within 300 m) become
/// the core's fields (0 to 1, a seam or body worth working from 0.18 and 0.15):
/// a cell's mean grade over its dry nodes, over 255, times these, times the
/// island's `coal` and `ore` settings.
///
/// Coal's was 4 until stage 5c2, and coal ran 1.6 times the island's in 1900.
/// Part of that was the scale's: at 4 a quarter to a third of an area's coal
/// cells stood at the field's most (1), where 0 to 8 per cent of an island's
/// do, and the field's middle was 0.48 to 0.73 against the island's 0.42 to
/// 0.52. At 2 the planet's coal cells are graded as the island's are (the
/// middle 0.35 to 0.47, the ninth tenth 0.73 to 0.97 against 0.69 to 0.86, 1
/// to 9 per cent at the most; planets 1 to 8 but 3, whose field is far richer:
/// `examples/globe_areas.rs --coal`). What is left is the land's: an area has
/// from a quarter of an island's coal cells to twice as many. Iron's stays as
/// stage 5c1 left it, looked at by its output and not by its field's shape.
pub const COAL_SCALE: f64 = 2.0;
pub const IRON_SCALE: f64 = 4.0;

/// The world from a kept area.
pub fn build(a: &Area, seed: u64, W: usize, H: usize, n_towns: usize, P: &LandParams) -> World {
    // (the water and the cells are in libm's maths, as the planet is, so that its land is the same everywhere)
    build_portably(a, seed, W, H, n_towns, P)
}

fn build_portably(a: &Area, seed: u64, W: usize, H: usize, n_towns: usize, P: &LandParams) -> World {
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
    let mut z: Vec<f64> = a.ground_m.iter().map(|&v| v as f64).collect();
    // the planet's sea is its sea only where it reaches the map's edge: a pocket of it
    // closed in by land on the map is a lake at its own level (`pockets`)
    let m = Mended::of(a, P.globe.settings().map_or(EARTH_TILT_DEG, |s| s.climate.tilt_deg));
    // the sea's floor by the coast a shelf the waves and the rivers' silt lay (`shelf`)
    shelf(&mut z, &m.sea, &m.q, g.w, g.h, g.k);
    // and the floor of a lake that was a pocket of the planet's sea a shelf from the lake's own shore
    let lake_deep = lake_shelf(&mut z, &m, g.w, g.h, g.k);
    let relief = Relief {
        k: g.k,
        w: g.w,
        h: g.h,
        z: z.clone(),
        sed: (0..n).map(|k| if m.sea[k] { 0.0 } else { a.laid_m[k].max(0.0) as f64 }).collect(),
        worn: vec![0.0; n],
        rock: a.rock.iter().map(|&r| if r == 255 { ROCK_SOFT } else { r }).collect(),
        khard: vec![1.0; n],
        coal: vec![0.0; n],
    };
    let node_km2 = g.dx() * g.dx() / 1e6;
    // a node whose water goes no further on the map drains to itself (`landwater::draw_water`)
    let rcv: Vec<u32> = (0..n).map(|k| if m.rcv[k] == none { k as u32 } else { m.rcv[k] }).collect();
    let rt = Routing::given(m.surface_m.clone(), rcv, m.order.clone(), a.area_km2.iter().map(|&v| (v as f64 / node_km2).max(1.0)).collect());
    let lake_id: Vec<u16> = m.lake.iter().map(|&l| if l == none { 0 } else { (l + 1).min(u16::MAX as u32) as u16 }).collect();
    let at = |k: u32| (((k as usize % g.w) as f32 + 0.5) / g.k as f32, ((k as usize / g.w) as f32 + 0.5) / g.k as f32);
    let lakes: Vec<Lake> = m
        .lakes
        .iter()
        .zip(&lake_deep)
        .map(|(l, &deep)| Lake {
            level: l.level_m as f32,
            area_km2: l.area_km2 as f32,
            depth: deep as f32,
            x: l.x,
            y: l.y,
            // a closed lake has no outlet: its middle, under its own water
            outlet: if l.outlet == none { (l.x, l.y) } else { at(l.outlet) },
            outflow: l.outflow as f32,
        })
        .collect();
    let lake_level: Vec<f64> = m.lakes.iter().map(|l| l.level_m).collect();
    let flow: Vec<f64> = (0..n).map(|k| if m.sea[k] { 0.0 } else { m.q[k] as f64 }).collect();
    let rain: Vec<f64> = (0..N).map(|c| a.months.rain_mm[c].iter().map(|&v| v as f64).sum()).collect();
    let mut runoff = vec![0.0f32; 12 * N];
    for c in 0..N {
        for m in 0..12 {
            runoff[m * N + c] = a.months.runoff_mm[c][m];
        }
    }
    let mut wt = Water { k: g.k, w: g.w, h: g.h, z, sea: m.sea.clone(), rt, lake_id, lakes, flow, hand: Vec::new(), wet: Vec::new(), owner: Vec::new(), rivers: Vec::new(), oxbows: Vec::new(), rain, runoff, drowned: 0.0 };
    draw_water(&d, P, &relief, &mut wt, &lake_level, &vec![false; n]);
    // the rivers carried to the map's edge where they leave it or come in across it, and
    // each river's last reach brought down to the sea's level (or to its river's, where
    // that has been brought down) and the ground under it with it
    to_the_edge(&mut wt, &a.end, &a.inflow, W, H);
    to_the_sea(&mut wt, &lake_level);
    // the land read by each cell's year and its slope, not its height (docs/rules/land.md, "Stage 5c1")
    let mut world = crate::landcells::make_world_in(&d, P, &relief, &wt, &mut rng, n_towns, Some(&a.months));

    // coal and ore: the planet's coal and iron within a mine's reach
    let (mut coal, mut iron, mut dry) = (vec![0.0f64; N], vec![0.0f64; N], vec![0usize; N]);
    for k in 0..n {
        if !m.sea[k] && m.lake[k] == none {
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
    // the coal and ore node by node (prospecting's stage 1, `prospect::Deposits`): each
    // dry node's own grade on its square's scale, whose mean over the square's dry nodes is
    // the square's field above, with its depth to the top and the share of it that shows.
    // None at sea, under a lake, on a square the economy takes for water, or in the wild ring
    let mut ds = crate::prospect::Deposits::none(g.k, g.w, g.h);
    for k in 0..n {
        let c = g.cell(k);
        if m.sea[k] || m.lake[k] != none || !world.land[c] || lf.wild[c] {
            continue;
        }
        let kinds = [(&mut ds.coal, a.coal[k], a.coal_top_m[k], a.coal_shown[k], COAL_SCALE * rich.coal), (&mut ds.ore, a.iron[k], a.iron_top_m[k], a.iron_shown[k], IRON_SCALE * rich.ore)];
        for (d, grade, top_m, shown, scale) in kinds {
            if grade > 0.0 {
                d.grade[k] = (grade as f64 / 255.0 * scale) as f32;
                d.top_m[k] = top_m;
                d.shown[k] = shown / grade;
            }
        }
    }
    lf.deposits = ds;
    lf.climate = Some(Box::new(a.months.clone()));
    if let Ok(mut p) = PLACE.lock() {
        *p = Some(Place { lat_deg: a.lat_deg, lon_deg: a.lon_deg, radius_km: a.radius_km });
    }
    world
}

// ------------------------------------------------------------------ the water mended

/// The area's sea, lakes, water surface, ways and order of draining, with the
/// planet's sea that does not reach the map's edge made lakes (`pockets`).
pub struct Mended {
    pub sea: Vec<bool>,
    pub lake: Vec<u32>,
    pub surface_m: Vec<f64>,
    /// Where each node's water goes (`NONE`: nowhere on the map), and its mean flow, m³/s.
    pub rcv: Vec<u32>,
    pub q: Vec<f32>,
    pub order: Vec<u32>,
    pub lakes: Vec<AreaLake>,
    /// How many of `lakes` were the planet's sea, the last of them.
    pub from_sea: usize,
    /// What each of those lakes gets and loses, in the same order.
    pub pockets: Vec<Pocket>,
}

/// What a lake made of a pocket of the planet's sea gets and loses (`Mended::of`).
#[derive(Clone, Debug, PartialEq)]
pub struct Pocket {
    /// The pocket's own nodes, and the lake's at its level.
    pub nodes: usize,
    pub lake_nodes: usize,
    /// The water running into it, m³/s: the flow of the land draining to it.
    pub inflow: f64,
    /// The rain on it and what the warmth would take up from it, mm a year (`Season`).
    pub rain_mm: f64,
    pub evaporation_mm: f64,
    /// The height it would spill at, m, and the area it would have there, km².
    pub sill_m: f64,
    pub sill_km2: f64,
    /// Its level, m, and whether it spills there.
    pub level_m: f64,
    pub spills: bool,
    /// The level its water would stand at by what it gets and loses, m: under
    /// nought where that is below the sea's level (it is drawn at nought).
    pub balance_m: f64,
    /// What leaves by its outlet, m³/s, and what goes to the air, m³/s.
    pub outflow: f64,
    pub to_air: f64,
}

/// Seconds in a year, for a flow against a year's rain and evaporation.
const YEAR_S: f64 = 365.25 * 86400.0;
/// The most nodes a lake made of a pocket may fill to find its sill: a quarter
/// of the globe's map. Beyond it, it stands as its water allows below.
const POCKET_MOST: usize = 336 * 480 / 4;

/// The pieces of the planet's sea that do not reach the map's edge, each its nodes.
///
/// The planet calls sea every cell at or below the sea's level when its land was
/// sampled up to its finest grid (`Worn::sea`), joined to the ocean or not, so a
/// hollow below the sea's level inland is sea to it. On the map such a pocket was
/// drawn as the sea's water at the sea's level among fields standing metres over
/// it, and the economy took it for sea where it was three cells or more. Sea is
/// the sea where it is joined to the map's edge, side to side or corner to corner
/// (a ship's way, as the open sea is flooded on the cells): across the edge lies
/// the rest of the planet's ocean.
pub fn pockets(a: &Area) -> Vec<Vec<usize>> {
    let (fw, fh) = (a.fw(), a.fh());
    let n = fw * fh;
    let near = |k: usize, f: &mut dyn FnMut(usize)| {
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        for dj in -1..=1isize {
            for di in -1..=1isize {
                let (x, y) = (i + di, j + dj);
                if (di, dj) != (0, 0) && x >= 0 && y >= 0 && x < fw as isize && y < fh as isize {
                    f(y as usize * fw + x as usize);
                }
            }
        }
    };
    let mut seen = vec![false; n];
    let mut stack: Vec<usize> = (0..n).filter(|&k| a.sea[k] && (k % fw == 0 || k / fw == 0 || k % fw == fw - 1 || k / fw == fh - 1)).collect();
    for &k in &stack {
        seen[k] = true;
    }
    while let Some(k) = stack.pop() {
        near(k, &mut |m| {
            if a.sea[m] && !seen[m] {
                seen[m] = true;
                stack.push(m);
            }
        });
    }
    let mut out = Vec::new();
    for s in 0..n {
        if !a.sea[s] || seen[s] {
            continue;
        }
        seen[s] = true;
        let (mut nodes, mut stack) = (Vec::new(), vec![s]);
        while let Some(k) = stack.pop() {
            nodes.push(k);
            near(k, &mut |m| {
                if a.sea[m] && !seen[m] {
                    seen[m] = true;
                    stack.push(m);
                }
            });
        }
        nodes.sort_unstable();
        out.push(nodes);
    }
    out
}

impl Mended {
    /// Each pocket of the planet's sea (`pockets`) a lake, decided by the water
    /// it gets against what its surface loses. The planet took it for sea, so
    /// the land round it drains into it: its inflow is the flow of every node
    /// whose water goes into it, and its loss the year's evaporation over its
    /// area (`Season`, Thornthwaite's) less the rain on it, in the cell at its
    /// middle. Its sill is found as the `Flat`'s lakes are filled: flooding up
    /// from the pocket, lowest first, until the water reaches a node whose
    /// water goes elsewhere (the sea, the map's edge, another lake or basin).
    /// Where the inflow is at least the loss at the sill, it fills to the sill,
    /// drowning the land below it, and spills there, its outflow carried down
    /// the outlet's way; where it is less, it is a closed lake, salt, standing
    /// where its area loses what it gets (the Caspian, the Dead Sea), and never
    /// under the sea's level, where the drawing would take it for the sea.
    /// `tilt_deg` is the planet's axis's tilt.
    pub fn of(a: &Area, tilt_deg: f64) -> Mended {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let none = isostate_globe::wear::NONE;
        let (fw, fh, fine) = (a.fw(), a.fh(), a.fine as f32);
        let n = fw * fh;
        let node_km2 = m::powi(2.0 / a.fine as f64, 2);
        let mut m = Mended { sea: a.sea.clone(), lake: a.lake.clone(), surface_m: a.surface_m.clone(), rcv: a.rcv.clone(), q: a.q.clone(), order: Vec::new(), lakes: a.lakes.clone(), from_sea: 0, pockets: Vec::new() };
        let pieces = pockets(a);
        if pieces.is_empty() {
            m.order = a.order.clone();
            return m;
        }
        let near = |k: usize, f: &mut dyn FnMut(usize)| {
            let (i, j) = ((k % fw) as isize, (k / fw) as isize);
            for dj in -1..=1isize {
                for di in -1..=1isize {
                    let (x, y) = (i + di, j + dj);
                    if (di, dj) != (0, 0) && x >= 0 && y >= 0 && x < fw as isize && y < fh as isize {
                        f(y as usize * fw + x as usize);
                    }
                }
            }
        };
        // the pocket each node's water ends in, if any (the land's order puts each node after
        // the node its water goes to; a pocket's nodes are the planet's sea, in no order)
        let mut piece = vec![u32::MAX; n];
        for (p, nodes) in pieces.iter().enumerate() {
            for &k in nodes {
                piece[k] = p as u32;
            }
        }
        let mut ends_in = piece.clone();
        for &k in &a.order {
            let (k, r) = (k as usize, a.rcv[k as usize]);
            if r != none {
                ends_in[k] = ends_in[r as usize];
            }
        }
        for (p, nodes) in pieces.iter().enumerate() {
            let p = p as u32;
            let inflow: f64 = (0..n).filter(|&k| piece[k] == u32::MAX && a.rcv[k] != none && piece[a.rcv[k] as usize] == p).map(|k| a.q[k] as f64).sum();
            let (sx, sy) = nodes.iter().fold((0.0f32, 0.0f32), |(x, y), &k| (x + (k % fw) as f32 + 0.5, y + (k / fw) as f32 + 0.5));
            let count = nodes.len() as f32;
            let (cx, cy) = (sx / count / fine, sy / count / fine);
            let cell = (cy as usize).min(a.h - 1) * a.w + (cx as usize).min(a.w - 1);
            let year = a.months.season(cell, tilt_deg);
            let (rain_mm, evaporation_mm) = (year.rain_mm as f64, year.evaporation_mm as f64);
            // the water lost from each node of it, m³/s (less than nought where the rain is more)
            let loss_node = (evaporation_mm - rain_mm) / 1000.0 * node_km2 * 1e6 / YEAR_S;
            // flooding up from the pocket, lowest first, to the first node whose water goes elsewhere
            let height = |k: usize| if piece[k] == p { a.ground_m[k] as f64 } else { a.surface_m[k] };
            let key = |k: usize| (height(k).clamp(-1e6, 1e6) * 1000.0) as i64;
            let mut seen = vec![false; n];
            let mut heap = BinaryHeap::new();
            for &k in nodes {
                seen[k] = true;
                heap.push(Reverse((key(k), k, usize::MAX)));
            }
            let (mut flooded, mut level, mut spill): (Vec<(f64, usize)>, f64, Option<(usize, usize, f64)>) = (Vec::new(), f64::NEG_INFINITY, None);
            while let Some(Reverse((_, k, from))) = heap.pop() {
                let h = height(k);
                let mine = piece[k] == p || (!a.sea[k] && ends_in[k] == p && a.lake[k] == none);
                if !mine {
                    spill = Some((k, from, h));
                    break;
                }
                level = level.max(h);
                flooded.push((h, k));
                if flooded.len() > POCKET_MOST {
                    break;
                }
                near(k, &mut |q| {
                    if !seen[q] {
                        seen[q] = true;
                        heap.push(Reverse((key(q), q, k)));
                    }
                });
            }
            let sill = match spill {
                Some((_, _, h)) => level.max(h),
                None => level,
            };
            // the lake at a level: the pocket's own nodes, and the flooded nodes under it or at it (its
            // water's edge; spilling, the sill's own nodes, beside the outlet)
            let under = |l: f64| -> Vec<usize> { flooded.iter().filter(|&&(h, k)| piece[k] == p || h <= l).map(|&(_, k)| k).collect() };
            let at_sill = under(sill);
            let spills = spill.is_some() && (loss_node <= 0.0 || inflow >= loss_node * at_sill.len() as f64);
            let (lev, balance, lake_nodes) = if spills {
                (sill, sill, at_sill.clone())
            } else {
                // the area that loses what comes in, and the level that holds it
                let want = if loss_node > 0.0 { inflow / loss_node } else { f64::INFINITY };
                let mut hs: Vec<f64> = flooded.iter().map(|&(h, _)| h).collect();
                hs.sort_by(f64::total_cmp);
                let balance = if want >= hs.len() as f64 { sill } else { hs[want.floor() as usize] };
                let bed = nodes.iter().map(|&k| a.ground_m[k] as f64).fold(f64::INFINITY, f64::min);
                let lev = balance.min(sill).max(0.0).max(bed);
                (lev, balance, under(lev))
            };
            let id = m.lakes.len() as u32;
            let mut out = none;
            if spills {
                // the outlet: the first node beyond the sill whose water goes elsewhere, beside the
                // node of the lake the flood reached it from
                if let Some((k, _, _)) = spill {
                    out = k as u32;
                }
            }
            for &k in &lake_nodes {
                m.sea[k] = false;
                m.lake[k] = id;
                m.surface_m[k] = lev;
                m.rcv[k] = none;
                m.q[k] = 0.0;
            }
            let (mut outflow, mut to_air) = (0.0, inflow);
            if out != none {
                // the lake's nodes drain to the outlet, nearest first
                let o = out as usize;
                let mut queue = std::collections::VecDeque::new();
                let mut first = Vec::new();
                near(o, &mut |q| first.push(q));
                for q in first {
                    if m.lake[q] == id && m.rcv[q] == none {
                        m.rcv[q] = out;
                        queue.push_back(q);
                    }
                }
                while let Some(k) = queue.pop_front() {
                    let mut next = Vec::new();
                    near(k, &mut |q| next.push(q));
                    for q in next {
                        if m.lake[q] == id && m.rcv[q] == none {
                            m.rcv[q] = k as u32;
                            queue.push_back(q);
                        }
                    }
                }
                // what leaves, carried down the outlet's way
                let lost = loss_node * lake_nodes.len() as f64;
                to_air = lost.max(0.0);
                outflow = (inflow - lost).max(0.0);
                let (mut cur, mut hops) = (o, 0usize);
                loop {
                    m.q[cur] += outflow as f32;
                    let r = m.rcv[cur];
                    hops += 1;
                    if r == none || m.sea[r as usize] || m.lake[r as usize] != none || hops > n {
                        break;
                    }
                    cur = r as usize;
                }
            }
            let bed = lake_nodes.iter().map(|&k| a.ground_m[k] as f64).fold(f64::INFINITY, f64::min);
            m.lakes.push(AreaLake { level_m: lev, area_km2: lake_nodes.len() as f64 * node_km2, depth_m: lev - bed, x: cx, y: cy, outlet: out, outflow, salt: out == none });
            m.pockets.push(Pocket {
                nodes: nodes.len(),
                lake_nodes: lake_nodes.len(),
                inflow,
                rain_mm,
                evaporation_mm,
                sill_m: sill,
                sill_km2: at_sill.len() as f64 * node_km2,
                level_m: lev,
                spills: out != none,
                balance_m: balance,
                outflow,
                to_air,
            });
            m.from_sea += 1;
        }
        m.order = drain_order(&m.sea, &m.rcv);
        m
    }
}

/// The land's nodes, each after the node its water goes to (and the nodes
/// whose water goes nowhere on the map first): from the ends up.
pub fn drain_order(sea: &[bool], rcv: &[u32]) -> Vec<u32> {
    let none = isostate_globe::wear::NONE;
    let n = sea.len();
    let mut kids: Vec<Vec<u32>> = vec![Vec::new(); n];
    let mut order: Vec<u32> = Vec::with_capacity(n);
    for k in (0..n).filter(|&k| !sea[k]) {
        let r = rcv[k];
        if r == none || sea[r as usize] {
            order.push(k as u32);
        } else {
            kids[r as usize].push(k as u32);
        }
    }
    let mut i = 0;
    while i < order.len() {
        let k = order[i] as usize;
        order.extend(kids[k].iter().copied());
        i += 1;
    }
    order
}

/// The shelf the waves lay along a coast: depth `A` times the distance from
/// the shore to the two thirds (Dean's equilibrium profile of a beach, h = A
/// x^⅔, A in m^⅓ by the grain: 0.10 for sand of 0.2 mm, 0.063 for silt of
/// 0.1 mm), down to the depth the waves stop moving the bed (the closure
/// depth, some 10 m on an open coast), and beyond it the wedge's front falling
/// one in twenty to the planet's floor. Within `SILT_M` of a river's mouth the
/// bed is the river's silt, finer and so gentler.
pub const SHELF_SAND_A: f64 = 0.10;
pub const SHELF_SILT_A: f64 = 0.063;
pub const SHELF_CLOSURE_M: f64 = 10.0;
pub const SHELF_FRONT: f64 = 1.0 / 100.0;
pub const SILT_M: f64 = 1000.0;
/// The least mean flow of a river whose silt lays a shelf, m³/s: the least the viewer draws.
pub const SILT_Q: f32 = 1.0;

/// The depth of the shelf `x` metres from the shore, in metres, on a bed whose
/// profile is `a` (`SHELF_SAND_A`, `SHELF_SILT_A`).
pub fn shelf_depth(x: f64, a: f64) -> f64 {
    let xc = m::powf(SHELF_CLOSURE_M / a, 1.5);
    if x <= xc { a * m::powf(x.max(0.0), 2.0 / 3.0) } else { SHELF_CLOSURE_M + (x - xc) * SHELF_FRONT }
}

/// The distance through the water (`water`: the sea, or the lakes that were
/// pockets of it), in nodes, from the given nodes (side 1, corner √2).
fn through(water: &[bool], fw: usize, fh: usize, from: &mut dyn Iterator<Item = usize>) -> Vec<f64> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut d = vec![f64::INFINITY; fw * fh];
    let mut heap = BinaryHeap::new();
    for k in from {
        d[k] = 0.0;
        heap.push(Reverse((0u64, k)));
    }
    while let Some(Reverse((dk, k))) = heap.pop() {
        let dk = f64::from_bits(dk);
        if dk > d[k] {
            continue;
        }
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        for dj in -1..=1isize {
            for di in -1..=1isize {
                let (x, y) = (i + di, j + dj);
                if (di, dj) == (0, 0) || x < 0 || y < 0 || x >= fw as isize || y >= fh as isize {
                    continue;
                }
                let m = y as usize * fw + x as usize;
                let e = dk + if di != 0 && dj != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                if water[m] && e < d[m] {
                    d[m] = e;
                    heap.push(Reverse((e.to_bits(), m)));
                }
            }
        }
    }
    d
}

/// The sea's floor by the coast made a shelf (`shelf_depth`) where the planet's
/// is deeper. The planet's floor is its coarse ground sampled up: it falls
/// 37 to 69 m one node (500 m) off the shore and 90 to 135 m two off, where the
/// island's sea, laid by its own shore, is 1.3 to 1.7 m and 3.6 to 4.5 m deep
/// (`examples/coast_floor.rs`, the medians). A coast so steep would be a cliff
/// into deep water everywhere; a real one, sand or silt, is filled by the waves
/// to their profile. Where the planet's floor is shallower than the shelf it is
/// kept. `sea` is the map's sea (`Mended`), `q` the mean flow at each node.
pub fn shelf(z: &mut [f64], sea: &[bool], q: &[f32], fw: usize, fh: usize, fine: usize) {
    let n = fw * fh;
    let node_m = CELL_M / fine as f64;
    let flood = |from: &mut dyn Iterator<Item = usize>| through(sea, fw, fh, from);
    let shore = flood(&mut (0..n).filter(|&k| !sea[k]));
    // a mouth: a node on the land beside the sea whose water carries silt
    let near_sea = |k: usize| {
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        (-1..=1isize).any(|dj| (-1..=1isize).any(|di| {
            let (x, y) = (i + di, j + dj);
            x >= 0 && y >= 0 && x < fw as isize && y < fh as isize && sea[y as usize * fw + x as usize]
        }))
    };
    let mouth = flood(&mut (0..n).filter(|&k| !sea[k] && q[k] >= SILT_Q && near_sea(k)));
    for k in (0..n).filter(|&k| sea[k] && shore[k].is_finite()) {
        // (the shore lies between the last node on the land and the first in the sea)
        let x = (shore[k] - 0.5) * node_m;
        let silt = m::exp(-(mouth[k] * node_m) / SILT_M);
        let a = SHELF_SAND_A + (SHELF_SILT_A - SHELF_SAND_A) * silt;
        z[k] = z[k].max(-shelf_depth(x, a));
    }
}

/// The floor of each lake that was a pocket of the planet's sea (`Mended::of`)
/// made a shelf from the lake's own shore, as the sea's is (`shelf`, the sand's
/// profile under the lake's level), where the planet's is deeper. Such a lake
/// keeps the planet's coarse sea floor, 37 to 691 m down a node or two from its
/// shore on planets 1 to 8 (`examples/globe_water.rs`), which is drawn as walls
/// under its water and makes cliffs of the ground beside it. Gives each lake's
/// depth, metres, in the lakes' order: the planet's own for a lake that was no
/// pocket, and for a pocket its level over the lowest of its floor as laid here.
pub fn lake_shelf(z: &mut [f64], m: &Mended, fw: usize, fh: usize, fine: usize) -> Vec<f64> {
    let none = isostate_globe::wear::NONE;
    let n = fw * fh;
    let node_m = CELL_M / fine as f64;
    let first = (m.lakes.len() - m.from_sea) as u32;
    let mut deep: Vec<f64> = m.lakes.iter().map(|l| l.depth_m).collect();
    if m.from_sea == 0 {
        return deep;
    }
    let pocket: Vec<bool> = (0..n).map(|k| m.lake[k] != none && m.lake[k] >= first).collect();
    let shore = through(&pocket, fw, fh, &mut (0..n).filter(|&k| !pocket[k]));
    for l in deep[first as usize..].iter_mut() {
        *l = 0.0;
    }
    for k in (0..n).filter(|&k| pocket[k] && shore[k].is_finite()) {
        let l = m.lake[k] as usize;
        let level = m.lakes[l].level_m;
        z[k] = z[k].max(level - shelf_depth((shore[k] - 0.5) * node_m, SHELF_SAND_A));
        deep[l] = deep[l].max(level - z[k]);
    }
    deep
}

/// How far up a river's last reach is brought down to the water it ends in,
/// metres, and the least it may fall there (rise over run): over the last 2 km
/// the step at its end is taken away little by little, and nowhere in them does
/// the water stand more than 1 in 100 over its end.
pub const EASE_M: f64 = 2000.0;
pub const EASE_GRADE: f64 = 0.01;
/// How far up from its mouth a river's step down to the sea is looked for: a
/// node's spacing, where the planet's last node on the land stands over the sea.
pub const STEP_M: f64 = 500.0;

/// Each river's water brought down to the sea's level at its mouth. The planet's
/// nodes are 500 m apart, and a river's last node on the land stood where the
/// ground stood, as much as 38 m over the sea, with the sea's level at the next
/// point: drawn, the river stood over the sea and fell into it as a ramp. Over
/// the last `EASE_M` of the line the step is taken away little by little, and the
/// water held within `EASE_GRADE` of its end; a river that flows into one so
/// brought down is brought down to it in the same way. The ground under the
/// water is cut to it (as `draw_water` cuts it under every course), not a lake's
/// shore under the lake's level.
pub fn to_the_sea(wt: &mut Water, lake_level: &[f64]) {
    use crate::landwater::RiverEnd;
    let nr = wt.rivers.len();
    // the rivers, each after the river it flows into
    let depth = |r: usize| {
        let (mut cur, mut d) = (r, 0usize);
        while let RiverEnd::River(m) = wt.rivers[cur].end {
            cur = m;
            d += 1;
            if d > nr {
                break;
            }
        }
        d
    };
    let mut order: Vec<usize> = (0..nr).collect();
    order.sort_by_key(|&r| (depth(r), r));
    // how far each river's water was brought down at each point, metres
    let mut lowered: Vec<Vec<f32>> = wt.rivers.iter().map(|r| vec![0.0; r.level.len()]).collect();
    for r in order {
        let m = wt.rivers[r].level.len();
        if m < 2 {
            continue;
        }
        let (ex, ey) = (wt.rivers[r].x[m - 1], wt.rivers[r].y[m - 1]);
        // the step at its end, and the level of the water it ends in: at the sea, how far its
        // water stands over the gentlest fall within its last node or so (`STEP_M`)
        let (step, base) = match wt.rivers[r].end {
            RiverEnd::Sea => {
                let rv = &wt.rivers[r];
                let (mut s, mut most) = (0.0f64, 0.0f64);
                for i in (0..m - 1).rev() {
                    s += m::hypot((rv.x[i + 1] - rv.x[i]) as f64, (rv.y[i + 1] - rv.y[i]) as f64) * CELL_M;
                    // (the last point on the land whatever its distance: a line of one node has two points)
                    if s > STEP_M && i + 2 < m {
                        break;
                    }
                    most = most.max(rv.level[i] as f64 - s * EASE_GRADE);
                }
                (most, 0.0f64)
            }
            RiverEnd::River(into) => {
                let o = &wt.rivers[into];
                let j = (0..o.x.len()).min_by(|&p, &q| m::hypotf(o.x[p] - ex, o.y[p] - ey).total_cmp(&m::hypotf(o.x[q] - ex, o.y[q] - ey))).unwrap_or(0);
                (lowered[into].get(j).copied().unwrap_or(0.0) as f64, o.level[j] as f64)
            }
            _ => (0.0, 0.0),
        };
        if step <= 0.0 {
            continue;
        }
        let rv = &mut wt.rivers[r];
        let mut s = 0.0f64;
        for i in (0..m).rev() {
            if i + 1 < m {
                s += m::hypot((rv.x[i + 1] - rv.x[i]) as f64, (rv.y[i + 1] - rv.y[i]) as f64) * CELL_M;
            }
            if s > EASE_M {
                break;
            }
            let l = rv.level[i] as f64;
            // (the step taken away whole at the end, less and less of it up the reach)
            let eased = l.min((base + s * EASE_GRADE).max(l - step * (1.0 - m::powi(s / EASE_M, 2))));
            if eased < l {
                lowered[r][i] = (l - eased) as f32;
                rv.level[i] = eased as f32;
            }
        }
    }
    // the ground under the water cut to it, but not a lake's shore under its level
    let g = wt.grid();
    let off = g.offsets();
    for (r, rv) in wt.rivers.iter().enumerate() {
        for i in (0..rv.x.len()).filter(|&i| lowered[r][i] > 0.0) {
            let (fi, fj) = ((rv.x[i] as f64 * g.k as f64) as usize, (rv.y[i] as f64 * g.k as f64) as usize);
            if fi >= g.w || fj >= g.h {
                continue;
            }
            let c = fj * g.w + fi;
            if wt.sea[c] || wt.lake_id[c] != 0 || wt.z[c] <= rv.level[i] as f64 {
                continue;
            }
            let rim = fi == 0 || fj == 0 || fi + 1 == g.w || fj + 1 == g.h;
            let shore = if rim { f64::NEG_INFINITY } else { off.iter().map(|&o| wt.lake_id[(c as isize + o) as usize]).filter(|&id| id > 0).map(|id| lake_level[id as usize - 1]).fold(f64::NEG_INFINITY, f64::max) };
            wt.z[c] = wt.z[c].min((rv.level[i] as f64).max(shore));
        }
    }
}

/// How a river carried to the map's edge (`to_the_edge`) goes on: in steps of
/// `CARRY_STEP_M`, straight along its own way where that reaches the edge within
/// `CARRY_STRAIGHT_M`, and otherwise turning toward the nearest edge no more
/// sharply than the line's own bends (`most_turn` over `BEND_M`, or
/// `BEND_LEAST_DEG` where the line is straighter than that) nor than
/// `CARRY_TURN_DEG` a step; if it has not reached the edge in `CARRY_MOST_M`,
/// straight out to it from there. A line shorter than `HEADING_M` has no way of
/// its own and goes straight out to the nearest edge.
pub const CARRY_STEP_M: f32 = 125.0;
pub const CARRY_STRAIGHT_M: f32 = 3000.0;
pub const CARRY_TURN_DEG: f32 = 10.0;
pub const CARRY_MOST_M: f32 = 4000.0;
/// How far back from a line's end its own way is read, and the stretch over
/// which its bends are measured, metres.
pub const HEADING_M: f32 = 500.0;
pub const BEND_M: f32 = 500.0;
pub const BEND_LEAST_DEG: f32 = 10.0;

/// The most a line turns within any `window` metres of it, between its points
/// `from` and `to`, in degrees: the greatest angle between the ways of two of
/// its steps (of a metre or more) no more than `window` apart.
pub fn most_turn(x: &[f32], y: &[f32], from: usize, to: usize, window: f32) -> f32 {
    use std::f32::consts::PI;
    let mut steps: Vec<(f32, f32, f32)> = Vec::new(); // the way, and where it starts and ends along the line, m
    let mut s = 0.0f32;
    for i in from..to.min(x.len().saturating_sub(1)) {
        let (dx, dy) = (x[i + 1] - x[i], y[i + 1] - y[i]);
        let l = m::hypotf(dx, dy) * CELL_M as f32;
        if l > 1.0 {
            steps.push((m::atan2f(dy, dx), s, s + l));
        }
        s += l;
    }
    let mut most = 0.0f32;
    for i in 0..steps.len() {
        for j in i + 1..steps.len() {
            if steps[j].1 - steps[i].2 > window {
                break;
            }
            let d = (steps[j].0 - steps[i].0).abs();
            most = most.max(if d > PI { 2.0 * PI - d } else { d }.to_degrees());
        }
    }
    most
}

/// The point of a line `metres` along it from its end (or from its head).
pub fn back_from(x: &[f32], y: &[f32], metres: f32, head: bool) -> usize {
    let m = x.len();
    let mut s = 0.0;
    for i in 0..m.saturating_sub(1) {
        let (a, b) = if head { (i, i + 1) } else { (m - 1 - i, m - 2 - i) };
        s += m::hypotf(x[a] - x[b], y[a] - y[b]) * CELL_M as f32;
        if s >= metres {
            return b;
        }
    }
    if head { m.saturating_sub(1) } else { 0 }
}

/// The points that carry a line on from `(x, y)` along the way `(hx, hy)` (a
/// unit vector, in cells) to the edge of a map `wc` by `hc` cells, turning no
/// more than `turn_deg` a step, the last point on the edge; none if `(x, y)` is
/// not within `reach` cells of an edge.
pub fn carry(x: f32, y: f32, hx: f32, hy: f32, turn_deg: f32, wc: f32, hc: f32, reach: f32) -> Vec<(f32, f32)> {
    use std::f32::consts::PI;
    let nearest = |x: f32, y: f32| {
        let near = [x, wc - x, y, hc - y];
        let side = (0..4).min_by(|&a, &b| near[a].total_cmp(&near[b])).unwrap_or(0);
        (side, near[side])
    };
    if nearest(x, y).1 > reach {
        return Vec::new();
    }
    let step = CARRY_STEP_M / CELL_M as f32;
    // how far along (hx, hy) from (x, y) the map's edge is, cells
    let to_edge = |x: f32, y: f32, hx: f32, hy: f32| {
        let mut t = f32::INFINITY;
        for (p, h, hi) in [(x, hx, wc), (y, hy, hc)] {
            if h < -1e-6 {
                t = t.min(-p / h);
            } else if h > 1e-6 {
                t = t.min((hi - p) / h);
            }
        }
        t.max(0.0)
    };
    // straight on to the edge `t` cells away, a point a step or so apart
    let straight = |out: &mut Vec<(f32, f32)>, x: f32, y: f32, hx: f32, hy: f32, t: f32| {
        let n = (t / step).ceil().max(1.0) as usize;
        for i in 1..=n {
            let f = t * i as f32 / n as f32;
            out.push(((x + hx * f).clamp(0.0, wc), (y + hy * f).clamp(0.0, hc)));
        }
    };
    let (mut x, mut y, mut hx, mut hy) = (x, y, hx, hy);
    let mut out = Vec::new();
    let turn = turn_deg.clamp(0.0, CARRY_TURN_DEG).to_radians();
    for _ in 0..(CARRY_MOST_M / CARRY_STEP_M) as usize {
        let t = to_edge(x, y, hx, hy);
        if t * CELL_M as f32 <= CARRY_STRAIGHT_M {
            straight(&mut out, x, y, hx, hy, t);
            return out;
        }
        // turning toward the way out across the nearest edge
        let (nx, ny) = [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)][nearest(x, y).0];
        let a = m::atan2f(hy, hx);
        let mut d = m::atan2f(ny, nx) - a;
        while d > PI {
            d -= 2.0 * PI;
        }
        while d < -PI {
            d += 2.0 * PI;
        }
        let a = a + d.clamp(-turn, turn);
        (hx, hy) = (m::cosf(a), m::sinf(a));
        x = (x + hx * step).clamp(0.0, wc);
        y = (y + hy * step).clamp(0.0, hc);
        out.push((x, y));
        if x <= 0.0 || y <= 0.0 || x >= wc || y >= hc {
            return out;
        }
    }
    // (not there yet: straight out across the nearest edge)
    let (side, t) = nearest(x, y);
    let (nx, ny) = [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)][side];
    straight(&mut out, x, y, nx, ny, t);
    out
}

/// Each river that leaves the map across its edge carried to the edge, and each
/// that comes in across it begun there. The core's line ends and begins at a
/// node's middle, 250 m in from the edge or more (up to three nodes in, where
/// the planet's water comes in), so a river leaving the map was drawn as a pool
/// stopping short of it, and one coming in began inside. The line goes on along
/// its own way, as its last (or first) `HEADING_M` run, to the edge (`carry`):
/// the `Flat` does not keep the planet's river beyond the frame, only where it
/// crosses. Its water as wide and as full as the end's, its level going on as
/// the line's last 500 m fall (up as its first 500 m rise, for one coming in).
pub fn to_the_edge(wt: &mut Water, end: &[u8], inflow: &[(u32, f32)], W: usize, H: usize) {
    use crate::landwater::RiverEnd;
    let (wc, hc) = (W as f32, H as f32);
    let k = wt.k as f32;
    let (fw, fh) = (wt.w, wt.h);
    // (a line's end is at the edge if it lies within three nodes of it)
    let reach = 3.0 / k;
    // the line's own way at its end (or out of its head), a unit vector
    let heading = |rv: &crate::landwater::River, head: bool| -> (f32, f32) {
        let m = rv.x.len();
        let (mut s, mut i) = (0.0f32, 0usize);
        while i + 1 < m && s < HEADING_M {
            let (a, b) = if head { (i, i + 1) } else { (m - 1 - i, m - 2 - i) };
            s += m::hypotf(rv.x[a] - rv.x[b], rv.y[a] - rv.y[b]) * CELL_M as f32;
            i += 1;
        }
        let (from, to) = if head { (i, 0) } else { (m - 1 - i, m - 1) };
        let (dx, dy) = (rv.x[to] - rv.x[from], rv.y[to] - rv.y[from]);
        let l = m::hypotf(dx, dy);
        if l > 1e-6 { (dx / l, dy / l) } else { (1.0, 0.0) }
    };
    // how sharply the carried water may turn, a step: as the line's own bends away from that end
    // (the most it turns in any `BEND_M`, over the steps of `CARRY_STEP_M` such a stretch holds)
    let bends = |rv: &crate::landwater::River, head: bool| -> f32 {
        let m = rv.x.len();
        let k = back_from(&rv.x, &rv.y, 1000.0, head);
        let own = if head && k + 2 < m { most_turn(&rv.x, &rv.y, k, m - 1, BEND_M) } else if !head && k >= 2 { most_turn(&rv.x, &rv.y, 0, k, BEND_M) } else { most_turn(&rv.x, &rv.y, 0, m - 1, BEND_M) };
        own.max(BEND_LEAST_DEG) / (BEND_M / CARRY_STEP_M + 2.0)
    };
    // (a line too short to have a way of its own goes straight out to the nearest edge)
    let length = |rv: &crate::landwater::River| (1..rv.x.len()).map(|i| m::hypotf(rv.x[i] - rv.x[i - 1], rv.y[i] - rv.y[i - 1]) * CELL_M as f32).sum::<f32>();
    let out_of = |x: f32, y: f32| -> (f32, f32) {
        let near = [x, wc - x, y, hc - y];
        let side = (0..4).min_by(|&a, &b| near[a].total_cmp(&near[b])).unwrap_or(0);
        [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)][side]
    };
    let comes_in: std::collections::BTreeSet<u32> = inflow.iter().map(|&(nd, _)| nd).collect();
    let node_of = |x: f32, y: f32| ((y * k) as usize).min(fh - 1) * fw + ((x * k) as usize).min(fw - 1);
    // the fall over the first or last 500 m of a line, rise over run
    let fall = |rv: &crate::landwater::River, head: bool| {
        let m = rv.x.len();
        let (mut s, mut i) = (0.0f32, 0usize);
        while i + 1 < m && s < 500.0 {
            let (a, b) = if head { (i, i + 1) } else { (m - 1 - i, m - 2 - i) };
            s += m::hypotf(rv.x[a] - rv.x[b], rv.y[a] - rv.y[b]) * CELL_M as f32;
            i += 1;
        }
        let (a, b) = if head { (0, i) } else { (m - 1 - i, m - 1) };
        if s > 0.0 { ((rv.level[a] - rv.level[b]) / s).max(0.0) } else { 0.0 }
    };
    // the nodes under the water carried on, and its level there
    let mut cut: Vec<(usize, f32)> = Vec::new();
    for rv in wt.rivers.iter_mut() {
        let m = rv.x.len();
        if m < 2 {
            continue;
        }
        // (one that runs out across the frontier, not one that dries away in a basin by it)
        if rv.end == RiverEnd::Land && end.get(node_of(rv.x[m - 1], rv.y[m - 1])) == Some(&flat::END_EDGE) {
            let (hx, hy) = if length(rv) >= HEADING_M { heading(rv, false) } else { out_of(rv.x[m - 1], rv.y[m - 1]) };
            let (x0, y0, l0, slope) = (rv.x[m - 1], rv.y[m - 1], rv.level[m - 1], fall(rv, false));
            let (mut px, mut py, mut d) = (x0, y0, 0.0f32);
            for (x, y) in carry(x0, y0, hx, hy, bends(rv, false), wc, hc, reach) {
                d += m::hypotf(x - px, y - py) * CELL_M as f32;
                (px, py) = (x, y);
                rv.x.push(x);
                rv.y.push(y);
                rv.width.push(rv.width[m - 1]);
                rv.level.push((l0 - slope * d).max(0.0).min(l0));
                cut.push((node_of(x, y), (l0 - slope * d).max(0.0).min(l0)));
                rv.flow.push(rv.flow[m - 1]);
                rv.braided.push(rv.braided[m - 1]);
            }
        }
        if comes_in.contains(&(node_of(rv.x[0], rv.y[0]) as u32)) {
            let (hx, hy) = if length(rv) >= HEADING_M { heading(rv, true) } else { out_of(rv.x[0], rv.y[0]) };
            let (x0, y0, l0, slope) = (rv.x[0], rv.y[0], rv.level[0], fall(rv, true));
            let (mut px, mut py, mut d) = (x0, y0, 0.0f32);
            for (x, y) in carry(x0, y0, hx, hy, bends(rv, true), wc, hc, reach) {
                d += m::hypotf(x - px, y - py) * CELL_M as f32;
                (px, py) = (x, y);
                rv.x.insert(0, x);
                rv.y.insert(0, y);
                rv.width.insert(0, rv.width[0]);
                rv.level.insert(0, l0 + slope * d);
                cut.push((node_of(x, y), l0 + slope * d));
                rv.flow.insert(0, rv.flow[0]);
                rv.braided.insert(0, rv.braided[0]);
            }
        }
    }
    // the ground under the water carried on cut to it, as `draw_water` cuts it under every course
    for (c, level) in cut {
        if !wt.sea[c] && wt.lake_id[c] == 0 {
            wt.z[c] = wt.z[c].min(level as f64);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A save of 0.4 stood on a planet of an earlier format, which 0.5.0 makes anew; a version
    /// that does not read as numbers is not said to be earlier.
    #[test]
    fn a_version_before_the_planets_format_made_its_planet_anew() {
        assert_eq!(FORMAT_SINCE, "0.5.0");
        assert!(made_anew("0.4.2") && made_anew("0.3.0") && made_anew("0.4.10"));
        assert!(!made_anew("0.5.0") && !made_anew("0.5.1") && !made_anew("0.10.0") && !made_anew("1.0.0"));
        assert!(!made_anew("") && !made_anew("unknown"));
    }

    /// The planets' lock is one a planet: a turn at one planet does not hold
    /// up another's, a second program at the same planet waits until the
    /// first has done, and the lock's file is no kept planet (pruning counts
    /// `planet-*.bin`).
    #[test]
    fn a_turn_is_one_a_planet() {
        let dir = std::env::temp_dir().join(format!("isostate-turn-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (one, two) = (dir.join("planet-1-00000000000000aa.bin"), dir.join("planet-2-00000000000000bb.bin"));
        let first = Turn::take(&one);
        assert_eq!(first.0, Some(dir.join("planet-1-00000000000000aa.making")));
        assert!(first.0.as_ref().unwrap().is_file());
        // another planet's turn is free while the first is held (it would wait for ever if the
        // lock were the folder's)
        let other = Turn::take(&two);
        assert_eq!(other.0, Some(dir.join("planet-2-00000000000000bb.making")));
        // the same planet's turn waits, and comes when the first is given up
        let got = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|s| {
            let h = s.spawn(|| {
                let t = Turn::take(&one);
                got.store(true, std::sync::atomic::Ordering::SeqCst);
                t.0.is_some()
            });
            std::thread::sleep(std::time::Duration::from_millis(700));
            assert!(!got.load(std::sync::atomic::Ordering::SeqCst), "two programs held the same planet's turn");
            drop(first);
            assert!(h.join().unwrap(), "the turn came once the first maker had done");
        });
        // a turn given up leaves nothing behind, and a lock is not counted as a kept planet
        assert!(!dir.join("planet-1-00000000000000aa.making").exists());
        assert_eq!(prune(&dir, 0), 0, "pruning took a lock for a planet");
        assert!(other.0.as_ref().unwrap().is_file());
        // once the planet is kept, a program that finds another's lock does not wait for it
        std::fs::write(&two, b"kept").unwrap();
        assert!(Turn::take(&two).0.is_none());
        drop(other);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A carried planet is found by its kept file's own name and no other:
    /// one made under another version, format or setting has another name,
    /// and is not found.
    #[test]
    fn a_carried_planet_is_found_by_its_name() {
        let dir = std::env::temp_dir().join(format!("isostate-carried-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (kept, carry) = (dir.join("kept"), dir.join("carried"));
        std::fs::create_dir_all(&carry).unwrap();
        std::fs::write(carry.join("planet-7-00000000000000aa.bin"), b"carried").unwrap();
        assert_eq!(carried(&kept.join("planet-7-00000000000000aa.bin"), Some(&carry)), Some(carry.join("planet-7-00000000000000aa.bin")));
        assert_eq!(carried(&kept.join("planet-7-00000000000000ab.bin"), Some(&carry)), None, "a planet of another key was taken for this one");
        assert_eq!(carried(&kept.join("planet-8-00000000000000aa.bin"), Some(&carry)), None);
        assert_eq!(carried(&kept.join("planet-7-00000000000000aa.bin"), None), None);
        // and what is carried is no planet until it reads as one
        assert!(read(&carry.join("planet-7-00000000000000aa.bin")).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
