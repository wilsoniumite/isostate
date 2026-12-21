//! The game's land: a piece of a globe (docs/rules/land.md,
//! "How it works"). The land as it
//! comes since stage 5c2, and from 0.3.0 the only land a game is played on.
//!
//! With `land.globe.enabled` the land is not drawn from an island's plan and
//! worn by the core's eroder: a small planet is made from the island's number
//! (`isostate_globe::make`), its plates moved through the eras and its land
//! worn by the rain (`isostate_globe::wear`); the area of 336 km north to south
//! by 240 east to west that crosses the most climates is found on it
//! (`flat::played`) and laid flat on the core's cells and nodes, north up, 120
//! cells across by 168 down (`flat::hand_over`, `Frame::CORE_GLOBE`). This file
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
//! The tests' land is such a region frozen in a file (`params::test_land`,
//! `GlobeParams::frozen`), built here as any planet's; no game is played on it.
//!
//! A planet takes about a minute on all threads, so each made `Area` is kept on
//! disk by the island's number, the globe's settings, the file's format and
//! a key of the code that makes it (`cache_path`, in `globeland/planet.rs`,
//! which holds all of the planet's making), and a second game on the same
//! planet, or a saved game played again from its seed, reads it in a few
//! hundredths of a second.

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use isostate_globe::flat;
use isostate_globe::{Settings, m};
/// The globe's knobs, what a knob is, the living things' history
/// (`lineage`), the planet's progress line, its grid and its pictures, for
/// the viewer, which reads the globe through the core.
pub use isostate_globe::{KNOBS, grid, knobs::Knob, lineage, picture, progress, rock};

use crate::landform::{CELL_M, Design, Grid, LandParams, ROCK_SOFT, Relief, Routing, seed_of};
use crate::landwater::{Lake, Water, draw_water};
use crate::params::Params;
use crate::rng::land_stream;
use crate::world::World;

/// A kept planet: its making, from the globe crate to the file's bytes, and
/// the file's name (`planet.rs`); all of it is this module's too.
mod planet;
pub use planet::*;
/// A planet begun ahead of being asked for (`make_ahead`), outside `planet.rs`
/// so that the planet's key (`maker`) does not move with it.
mod ahead;
pub use ahead::*;
/// The key of the code that makes a planet, taken when the game is built.
pub mod maker;

/// The map the globe's land is laid on: 120 cells across by 168 down, north
/// up (`Frame::CORE_GLOBE`, `flat::AREA_W` and `AREA_H`). The switch asks for
/// it (`check`).
pub const GLOBE_W: usize = flat::AREA_W;
pub const GLOBE_H: usize = flat::AREA_H;

/// The map's area over the 84 by 120 cells the settled start's numbers were
/// set on (135,000 people in six towns, room for 48): 2 since 20 December
/// 2026. The settled start's people, towns and room for towns are those
/// numbers times this, so that a settled region is as thickly peopled as it
/// was (docs/rules/land.md, "The region's size").
pub const AREA_OVER_OLD: f64 = (GLOBE_W * GLOBE_H) as f64 / (84 * 120) as f64;

/// The frontier's width, cells: the map's outermost ring.
pub const WILD: usize = 1;

/// The first marked version whose planets are of this `FORMAT`. A save
/// written by an earlier version stood on a planet that this version makes
/// anew, with other ground, other towns and other names (`made_anew`). Raised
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
    /// The planet's lowland, "arcshore" (docs/designs/globe.md at the tag v0.6.0, "The arms
    /// measured together" and "The lowland made the game's"): the six
    /// settings of `ARCSHORE` laid on the planet's after its knobs. On in the
    /// game since 14 December 2026 (`game()`); off in `Default`, as every
    /// rule's default is, so that parameters written before read back as
    /// they were. Off, the planet is the one every game had until then, to
    /// the bit, under its old file's name; on, the settings differ, so the
    /// planet is another and is kept under a name of its own (`cache_path`).
    /// A save made before kept its own land.
    /// Written only when on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub arcshore: bool,
    /// The high mountains by their cause (docs/designs/globe.md at the tag v0.6.0, "The high
    /// mountains by their cause" and "The fold's second try"): a riding
    /// continent shortens over its trench (`isostate_globe::Settings::shorten`),
    /// on arcs whose magma is laid behind the whole trench (`arc_whole`), both
    /// laid on the lowland, so that on it means the lowland too (the land's
    /// model 3, `model`). Off in `Default`, as every rule's default is, and
    /// written only when on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shorten: bool,
    /// FOR THE TESTS: the region read from a frozen file of this name in the
    /// core's `tests/data` (`params::test_land`), in place of the region of
    /// the planet the seed and the settings make. Its size is the file's, and
    /// no planet is made. Written only when given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frozen: Option<String>,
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
        GlobeParams { arcshore: true, ..GlobeParams::default() }
    }

    /// The region's middle where the player put it, degrees north and east.
    pub fn at(&self) -> Option<(f64, f64)> {
        self.lat.zip(self.lon)
    }

    /// As `Default` has it: the planet before the lowland, no knob turned,
    /// nowhere asked for (not written to a run's parameters).
    pub fn plain(&self) -> bool {
        *self == GlobeParams::default()
    }

    /// The land's model, which a save's head keeps (`Head::land_model`): 1 the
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

/// What the land asks of the rest of the parameters: the map the planet's
/// region is laid on, `GLOBE_W` by `GLOBE_H` cells, or the frozen region's own size.
pub fn check(P: &Params) -> Result<(), String> {
    let g = &P.land.globe;
    if let Some(name) = &g.frozen {
        let a = frozen(name).map_err(|e| format!("land.globe.frozen: {e}"))?;
        if (P.W, P.H) != (a.w, a.h) {
            return Err(format!("land.globe.frozen: the region {name} is {} by {} cells, and W and H are left at {} and {}", a.w, a.h, a.w, a.h));
        }
    } else if (P.W, P.H) != (GLOBE_W, GLOBE_H) {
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

// (the area, its lakes and its months are kept in planet.rs, with the rest of the planet's making)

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

/// How well a place's year fits each crop of the table (`isostate_matter::crop_climate`, FAO's EcoCrop
/// read crop by crop), 0 to 1, in the table's order: its twelve months' mean temperature and rain, and the
/// share of it a river floods (the Nile's valley), which waters a year too dry.
pub fn crop_fits(temp_c: &[f32; 12], rain_mm: &[f32; 12], river: f64) -> Vec<f64> {
    isostate_matter::crop_climate::crops().iter().map(|c| c.fit(temp_c, rain_mm, river)).collect()
}

/// How well England's own year (`ISLAND_TEMP_C`, `ISLAND_RAIN_MM`) fits wheat: the grain a square gives is
/// read against it, so that a square with England's year keeps England's corn land.
pub fn england_wheat_fit() -> f64 {
    isostate_matter::crop_climate::crop("wheat").expect("the crops' table has wheat").fit(&ISLAND_TEMP_C, &ISLAND_RAIN_MM, 0.0)
}

/// The grain a place's year gives against England's, and the cereal that gives it (its place in the
/// table), from its crops' fits (`crop_fits`): the cereal that brings most, its fit times its price a
/// bushel against wheat's (`Crop::value`), each yielding as much grain as wheat where its year fits it as
/// well (data/crop_climate.toml). None where no cereal grows. Cut off at `CORN_BEST` where the land reads it.
pub fn grain_climate(fits: &[f64]) -> (f64, Option<usize>) {
    let crops = isostate_matter::crop_climate::crops();
    let value = |i: usize| crops[i].value(fits[i]);
    let best = (0..crops.len()).filter(|&i| crops[i].good == GRAIN && fits[i] > 0.0).max_by(|&a, &b| value(a).total_cmp(&value(b)).then(b.cmp(&a)));
    match best {
        Some(i) => (fits[i] / england_wheat_fit(), Some(i)),
        None => (0.0, None),
    }
}

/// The good every cereal of the table yields.
pub const GRAIN: &str = "grain";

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

/// The best a year can do for corn, against England's (`grain_climate` is cut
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

// ------------------------------------------------------------------ the gate's areas

/// The landing gate's eight pieces of a globe (`sweep --seeds gate`; stage
/// 5c2, docs/designs/globe.md at the tag v0.6.0): a planet's number, the globe's knobs it is
/// made with (none: the planet as it comes), and what it is there for. Chosen
/// from planets 1 to 40 for what they cover between them, not for how their
/// histories run: every area as it comes crosses tropical, dry and temperate
/// ground (the area's search asks for all three), so each is named for what it
/// has most of or alone. Chosen again on 15 December 2026 on the lowland's
/// planets (`arcshore`), where five of the eight chosen on 5 December no
/// longer had what they were named for (docs/designs/globe.md at the tag v0.6.0, "The gate's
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

/// What a command says before it plays pieces of a globe whose planets are not
/// kept yet (`to_make`: each seed with its parameters), so that nobody waits a
/// minute a planet at a silent prompt; nothing when every planet is kept or no
/// land is a piece of a globe.
pub fn wait_line(to_make: &[(u64, &Params)]) -> Option<String> {
    let mut seeds: Vec<u64> = to_make.iter().filter(|(s, P)| P.land.globe.frozen.is_none() && !cached(*s, &P.land.globe)).map(|(s, _)| *s).collect();
    seeds.sort_unstable();
    seeds.dedup();
    let list = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
    match seeds.len() {
        0 => None,
        1 => Some(format!("planet {list} is not kept yet: it is made once, in minutes, the plates and then the rivers' wear (kept in {})", cache_dir().display())),
        n => Some(format!("planets {list} are not kept yet: each is made once, in minutes ({n} planets, one at a time; kept in {})", cache_dir().display())),
    }
}

// ------------------------------------------------------------------ the land

/// The world for island `seed` on a piece of its globe (`landcells::generate_land`
/// with `land.globe` on). Panics, in a sentence, where the planet has no area to
/// play (a knob at a strange end) or the map is not the globe's 84 by 120.
pub fn generate_land(seed: u64, W: usize, H: usize, n_towns: usize, P: &LandParams) -> World {
    if let Some(name) = &P.globe.frozen {
        let a = frozen(name).unwrap_or_else(|e| panic!("the frozen region {name}: {e}"));
        return build(&a, seed, W, H, n_towns, P);
    }
    let a = area(seed, &P.globe).unwrap_or_else(|e| panic!("the globe's land for island {seed}: {e}"));
    build(&a, seed, W, H, n_towns, P)
}

/// The tests' land: a piece of planet 7's region as it was on 17 December
/// 2026, 2 km cells (`params::test_land`; `examples/test_land.rs` cut it).
pub const TEST_LAND: &str = "test_land.bin";

static FROZEN: Mutex<BTreeMap<String, std::sync::Arc<Area>>> = Mutex::new(BTreeMap::new());

/// The file of a frozen region, looked for when the program runs, from the folder cargo names or
/// the one it stands in, upwards. The path is never written in when the core is built: every copy
/// of the game would then carry its builder's own folders (`tools/release.py` refuses such a one).
fn frozen_file(name: &str) -> Option<std::path::PathBuf> {
    let from = std::env::var_os("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from).or_else(|| std::env::current_dir().ok())?;
    from.ancestors().map(|d| d.join("crates/isostate-core/tests/data").join(name)).find(|p| p.is_file())
}

/// A frozen region (`GlobeParams::frozen`): the file of that name in the
/// core's `tests/data`, a kept planet's bytes (`to_bytes`) deflated, read
/// once in a program and held. A file in another `FORMAT` is refused: one
/// who raises it writes the frozen regions again in the new format.
pub fn frozen(name: &str) -> Result<std::sync::Arc<Area>, String> {
    if let Some(a) = FROZEN.lock().ok().and_then(|f| f.get(name).cloned()) {
        return Ok(a);
    }
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return Err(format!("{name:?} is not the name of a file of frozen regions"));
    }
    let path = frozen_file(name).ok_or_else(|| format!("tests/data/{name} is not to be found from here: run from the repository"))?;
    let packed = std::fs::read(&path).map_err(|e| format!("tests/data/{name}: {e}"))?;
    let bytes = miniz_oxide::inflate::decompress_to_vec(&packed).map_err(|e| format!("tests/data/{name} does not inflate: {e:?}"))?;
    let a = std::sync::Arc::new(from_bytes(&bytes).ok_or_else(|| format!("tests/data/{name} is not a region in this version's format"))?);
    if let Ok(mut f) = FROZEN.lock() {
        f.insert(name.to_string(), a.clone());
    }
    Ok(a)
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

/// The corn land of the island maker's islands, cells: the mean of islands 1 to 8, 3,080 to
/// 3,229 (`corn_land` of each, taken before the island maker went on 17 December 2026). A
/// ruler for an area's ground, rich or poor,
/// and no rule's: the settled start's people are the start's on any land
/// (stage 5c2 tried them in proportion to the corn land and left it out:
/// docs/designs/globe.md at the tag v0.6.0, "Stage 5c2").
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

/// The greatest intensity of a ground's types under node k of an area, 0 to 1 (as the planet's
/// columns grade coal and iron over 255).
pub fn node_x(a: &Area, ground: &str, k: usize) -> f32 {
    a.deposits_at(k).iter().filter(|d| a.kinds.get(d.ty as usize).is_some_and(|t| t.1 == ground)).map(|d| d.x).fold(0.0, f32::max)
}

/// The grounds of an area's deposit types, each once, in the order of the types' first.
pub fn grounds_of(a: &Area) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (_, g) in &a.kinds {
        if !out.contains(g) {
            out.push(g.clone());
        }
    }
    out
}

/// The grounds a region cannot well start without, each with the word the
/// pick of a start says it by: iron and coal for tools and fuel, copper for
/// bronze and brass, salt to keep food, clay for firebrick and limestone for
/// lime and flux. The planet stays as it is made: a region that lacks one is
/// warned of where its start is chosen, as Dwarf Fortress warns of an
/// embark, and no ore is ever put where the planet has none.
pub const KEY_GROUNDS: [(&str, &str); 6] = [("iron", "iron"), ("coal", "coal"), ("copper", "copper"), ("salt", "salt and potash"), ("clay", "fireclay"), ("limestone", "limestone")];

/// The grounds a world holds, as the mines will find them (`World::ores`,
/// any square's field above nought), in the order of `data/deposits.toml`.
pub fn grounds_held(world: &World) -> Vec<String> {
    isostate_matter::crust::grounds().into_iter().filter(|g| world.ore_field(g).is_some_and(|f| f.iter().any(|&v| v > 0.0))).collect()
}

/// The key grounds a world lacks (`KEY_GROUNDS`), by their words.
pub fn key_grounds_lacking(world: &World) -> Vec<&'static str> {
    let held = grounds_held(world);
    KEY_GROUNDS.iter().filter(|(_, g)| !held.iter().any(|h| h == g)).map(|(w, _)| *w).collect()
}

/// The grounds the region `a` of a worn planet holds and the key ones it lacks
/// (`grounds_held`, `key_grounds_lacking`), as a game begun there under the
/// game's rules would find them: the region laid flat and its land built, a
/// second or two, for the planet's own view to say at the pick. (Here and not
/// in planet.rs, whose code is the key of every kept planet: `maker.rs`.)
pub fn grounds_of_region(seed: u64, p: &isostate_globe::Planet, w: &isostate_globe::Worn, a: &isostate_globe::area::Area) -> (Vec<String>, Vec<&'static str>) {
    let f = isostate_globe::flat::hand_over(p, w, a, &isostate_globe::flat::Frame::CORE_GLOBE);
    let area = Area::from_flat(p, w, &f);
    let P = crate::params::default_params();
    let world = build(&area, seed, P.W, P.H, P.n_towns, &P.land);
    (grounds_held(&world), key_grounds_lacking(&world))
}

// ------------------------------------------------------------------ the key grounds without the planet

/// How many key grounds there are (`KEY_GROUNDS`).
pub const KEY_N: usize = KEY_GROUNDS.len();

/// A node's water, as `KeyNode` gives it.
pub const NODE_DRY: u8 = 0;
pub const NODE_SEA: u8 = 1;
pub const NODE_LAKE: u8 = 2;

/// What a node of a region holds of the key grounds: its water (`NODE_DRY`,
/// `NODE_SEA`, `NODE_LAKE`) and each key ground's greatest intensity within a
/// working's reach over the ground's types, 0 to 1, in `KEY_GROUNDS`' order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyNode {
    pub water: u8,
    pub x: [f32; KEY_N],
}

/// The region's nodes across and down, as the hand-over lays them (`flat::Frame::CORE_GLOBE`).
pub fn region_nodes() -> (usize, usize) {
    let fr = flat::Frame::CORE_GLOBE;
    (fr.nodes_w(), fr.nodes_h())
}

/// The middle of node `k` of the region `a` on the planet, as the hand-over
/// lays the core's frame on the region (`flat::Flat::point`): row by row from
/// the frame's corner, the frame turned a quarter where its long side and the
/// region's lie across each other.
pub fn node_point(a: &isostate_globe::area::Area, k: usize) -> isostate_globe::grid::V3 {
    let fr = flat::Frame::CORE_GLOBE;
    let (fw, dx_km) = (fr.nodes_w(), fr.dx_m() / 1000.0);
    let (fx, fy) = ((k % fw) as f64 * dx_km + dx_km / 2.0, (k / fw) as f64 * dx_km + dx_km / 2.0);
    let (w_km, h_km) = (fr.w_km(), fr.h_km());
    let turned = (w_km > h_km) != (a.ew_km > a.ns_km) && a.ns_km != a.ew_km;
    let (ax, ay) = if turned { (h_km / 2.0 - fy, w_km / 2.0 - fx) } else { (fx - w_km / 2.0, h_km / 2.0 - fy) };
    a.point(ax, ay)
}

/// Each key ground's greatest field over the region's squares that count, by
/// the rule `build` lays the mines' fields by, from what each node holds
/// (`nodes`, `region_nodes` of them, row by row): a square's field the mean of
/// its dry nodes' grades (a node's intensity times `COAL_SCALE` or
/// `IRON_SCALE` and the riches as the game comes), the sea's water at every
/// dry node beside the sea (`isostate_matter::crust::region`, salt), and only
/// squares of land, half their nodes dry or more, outside the wild ring
/// (`WILD`). A ground is held where its field passes its floor
/// (`prospect::floor_of`; `key_lacking`). The fields are not cut at the
/// floor, so that one near it can be told from one far below.
pub fn key_fields(nodes: &[KeyNode]) -> [f64; KEY_N] {
    let fr = flat::Frame::CORE_GLOBE;
    let (W, H, k) = (fr.w, fr.h, fr.fine);
    let (fw, fh) = (fr.nodes_w(), fr.nodes_h());
    assert_eq!(nodes.len(), fw * fh, "a region of {fw} by {fh} nodes");
    let rich = crate::params::default_params().land.riches;
    let scale = KEY_GROUNDS.map(|(_, g)| if g == "coal" { COAL_SCALE * rich.coal } else { IRON_SCALE * rich.ore });
    let salt = KEY_GROUNDS.iter().position(|(_, g)| *g == "salt and potash");
    let sea = |x: usize, y: usize| nodes[y * fw + x].water == NODE_SEA;
    let mut dry = vec![0usize; W * H];
    let mut sums = vec![[0f64; KEY_N]; W * H];
    for y in 0..fh {
        for x in 0..fw {
            let n = &nodes[y * fw + x];
            if n.water != NODE_DRY {
                continue;
            }
            let c = (y / k) * W + x / k;
            dry[c] += 1;
            let shore = (x > 0 && sea(x - 1, y)) || (x + 1 < fw && sea(x + 1, y)) || (y > 0 && sea(x, y - 1)) || (y + 1 < fh && sea(x, y + 1));
            for g in 0..KEY_N {
                let v = if shore && salt == Some(g) { (n.x[g] as f64).max(1.0) } else { n.x[g] as f64 };
                sums[c][g] += v * scale[g];
            }
        }
    }
    let mut best = [0f64; KEY_N];
    for c in 0..W * H {
        let (cx, cy) = (c % W, c / W);
        let wild = cx < WILD || cy < WILD || cx >= W - WILD || cy >= H - WILD;
        if wild || dry[c] == 0 || 2 * dry[c] < k * k {
            continue;
        }
        for g in 0..KEY_N {
            best[g] = best[g].max(sums[c][g] / dry[c] as f64);
        }
    }
    best
}

/// The key grounds whose fields (`key_fields`) do not pass their floors, by their words.
pub fn key_lacking(fields: &[f64; KEY_N]) -> Vec<&'static str> {
    KEY_GROUNDS.iter().zip(fields).filter(|(k, f)| **f <= crate::prospect::floor_of(k.1)).map(|(k, _)| k.0).collect()
}

/// What each node of a kept area holds of the key grounds (`KeyNode`): its
/// water by the hand-over's sea and lakes, and each ground's greatest
/// intensity as matter's crust laid it (`node_x`), the sea's water with it.
pub fn key_nodes_of(a: &Area) -> Vec<KeyNode> {
    let none = isostate_globe::wear::NONE;
    (0..a.fw() * a.fh())
        .map(|k| KeyNode {
            water: if a.sea[k] {
                NODE_SEA
            } else if a.lake[k] != none {
                NODE_LAKE
            } else {
                NODE_DRY
            },
            x: KEY_GROUNDS.map(|(_, g)| node_x(a, g, k)),
        })
        .collect()
}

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
    let d = Design { W, H, seeds, wind: a.wind };
    let mut z: Vec<f64> = a.ground_m.iter().map(|&v| v as f64).collect();
    // the planet's sea is its sea only where it reaches the map's edge: a pocket of it
    // closed in by land on the map is a lake at its own level (`pockets`)
    let m = Mended::of(a, P.globe.settings().map_or(EARTH_TILT_DEG, |s| s.climate.tilt_deg));
    // the sea's floor by the coast a shelf the waves and the rivers' silt lay (`shelf`)
    shelf(&mut z, &m.sea, &m.q, g.w, g.h, g.k);
    // and the floor of a lake that was a pocket of the planet's sea a shelf from the lake's own shore
    let lake_deep = lake_shelf(&mut z, &m, g.w, g.h, g.k);
    let relief = Relief {
        sed: (0..n).map(|k| if m.sea[k] { 0.0 } else { a.laid_m[k].max(0.0) as f64 }).collect(),
        rock: a.rock.iter().map(|&r| if r == 255 { ROCK_SOFT } else { r }).collect(),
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
    // the land read by each cell's year and its slope, not its height (docs/rules/land.md)
    let mut world = crate::landcells::make_world_in(&d, P, &relief, &wt, &mut rng, n_towns, &a.months);

    // the grounds the mines dig (goods.md, piece 4): each node's deposits as matter's crust laid them
    // from the planet, each ground's grade on a node the greatest of its types' intensities on the
    // scale of its square's field, its depth the least, and what shows the share of the greatest
    let grounds = grounds_of(a);
    let of_kind: Vec<usize> = a.kinds.iter().map(|(_, g)| grounds.iter().position(|x| x == g).unwrap()).collect();
    let rich = P.riches;
    let scale = |gi: usize| if grounds[gi] == "coal" { COAL_SCALE * rich.coal } else { IRON_SCALE * rich.ore };
    // node by node: (ground, grade, top, shown share), dry nodes only
    let mut per: Vec<Vec<(u16, f32, f32, f32)>> = vec![Vec::new(); n];
    for k in 0..n {
        if m.sea[k] || m.lake[k] != none {
            continue;
        }
        for d in a.deposits_at(k) {
            let Some(gi) = of_kind.get(d.ty as usize).copied() else { continue };
            let grade = (d.x as f64 * scale(gi)) as f32;
            let shown = if d.x > 0.0 { d.shown / d.x } else { 0.0 };
            match per[k].iter_mut().find(|p| p.0 as usize == gi) {
                Some(p) => {
                    if grade > p.1 {
                        (p.1, p.3) = (grade, shown);
                    }
                    p.2 = p.2.min(d.top_m);
                }
                None => per[k].push((gi as u16, grade, d.top_m, shown)),
            }
        }
    }
    let mut sums = vec![vec![0.0f64; N]; grounds.len()];
    let mut dry = vec![0usize; N];
    for k in 0..n {
        if !m.sea[k] && m.lake[k] == none {
            let c = g.cell(k);
            dry[c] += 1;
            for p in &per[k] {
                sums[p.0 as usize][c] += p.1 as f64;
            }
        }
    }
    for (gi, sum) in sums.iter().enumerate() {
        let floor = crate::prospect::floor_of(&grounds[gi]);
        let field: Vec<f64> = (0..N)
            .map(|c| {
                let v = if world.land[c] && dry[c] > 0 { sum[c] / dry[c] as f64 } else { 0.0 };
                if v > floor { v.min(1.0) } else { 0.0 }
            })
            .collect();
        if field.iter().any(|&v| v > 0.0) {
            world.ores.push(crate::world::OreField { ground: grounds[gi].clone(), field });
        }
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
            for o in world.ores.iter_mut() {
                o.field[c] = 0.0;
            }
            lf.site[c] = 0.0;
            lf.site_kind[c] = crate::landcells::SITE_NONE;
        }
    }
    // each ground node by node (prospecting's stage 1, `prospect::Deposits`): each dry node's own
    // grade on its square's scale, whose mean over the square's dry nodes is the square's field
    // above, with its depth to the top and the share of it that shows. None at sea, under a lake,
    // on a square the economy takes for water, or in the wild ring
    let mut ds = crate::prospect::Deposits::none(g.k, g.w, g.h);
    for (gi, ground) in grounds.iter().enumerate() {
        if !world.ores.iter().any(|o| &o.ground == ground) {
            continue;
        }
        let d = ds.kind_mut(ground);
        for (k, list) in per.iter().enumerate() {
            let c = g.cell(k);
            if !world.land[c] || lf.wild[c] {
                continue;
            }
            if let Some(p) = list.iter().find(|p| p.0 as usize == gi).filter(|p| p.1 > 0.0) {
                d.set(k, p.1, p.2, p.3);
            }
        }
    }
    lf.deposits = ds;
    lf.climate = Some(Box::new(a.months.clone()));
    lf.history = Some(Box::new(a.history.clone()));
    lf.node = a.node.clone();
    lf.lith = a.cell_lith();
    lf.waters = Some(Box::new(crate::waters::of_area(a, &m, lf, P.globe.settings().map_or(EARTH_TILT_DEG, |s| s.climate.tilt_deg))));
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
/// one in a hundred to the planet's floor. Within `SILT_M` of a river's mouth the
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
}
