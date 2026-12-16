//! Climate: a toy built from parts that each make sense, not a model of the
//! atmosphere.
//!
//! The planet is small (350 km in radius) and Earth's climate bands are kept by
//! latitude, so one area of 240 km crosses about 40 degrees of them. Only the
//! sky is squeezed: every distance the air carries something over (moisture
//! inland, the sea's mildness, a monsoon's pull) is Earth's divided by Earth's
//! radius over ours (about 18, `Sky::shrink`), while the ground keeps its true
//! size and its true slopes.
//!
//! For each cell and each month:
//!
//! - **Temperature** at sea level from latitude, fitted to Earth's zonal means
//!   (27 °C at the equator, about 0 °C at 60°, -17 °C at the poles), a year's
//!   swing that grows with latitude and with distance from the sea upwind (the
//!   sea's year swings a quarter as much as the heart of a continent's), the
//!   southern hemisphere's seasons the other way, then 6.5 °C colder for each
//!   km of height. Cold currents chill the sea off the west coasts of
//!   continents in the subtropics, warm ones the east coasts.
//! - **Wind** from the belts of latitude: trades from the east to about 30°,
//!   westerlies to about 60°, polar easterlies beyond, the belts moving with the
//!   sun through the year, and over land the rain belt under the sun (the ITCZ)
//!   swinging farther than over sea. In summer air is drawn from the sea toward
//!   the heart of the land, in winter pushed out of it: monsoons.
//! - **Rain** from three things: the belt's own wetness (wet under the ITCZ and
//!   the storm tracks, dry under the subtropical highs and at the poles);
//!   moisture carried in off the sea along the wind and drying with distance
//!   inland; and lift, more rain on slopes that face the wind and less behind
//!   them. Cold air holds little water, so the poles are dry.
//!
//! The moisture and the sea's reach are carried along the wind by repeated
//! steps in which each cell reads the cell upwind of it (a fixed number of
//! steps, so that the answer is the same in any number of threads). It reads
//! only heights against the sea, so it can be run again after the land is worn.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::m;
use crate::grid::{Grid, V3, add, cross, scale, unit};
use crate::plates::blur;

pub const EARTH_RADIUS_KM: f64 = 6371.0;

/// The climate's settings. Distances marked "Earth's" are divided by
/// `Sky::shrink` before use.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sky {
    /// Cells along a face's side of the grid today's climate is worked on, and
    /// of the coarser grid the eras' climates are worked on (each at most the
    /// plates' own).
    pub n: usize,
    pub era_n: usize,
    /// The axis's tilt, degrees: the seasons and the swing of the belts grow with it.
    pub tilt_deg: f64,
    /// How much of the squeeze to apply: 1 divides the sky's distances by
    /// Earth's radius over ours, 0 keeps Earth's distances.
    pub squeeze: f64,
    /// Earth's e-folding distance of moisture inland, km, in a belt of 1,000 mm
    /// a year: half again as long under the ITCZ, where the forest gives the
    /// rain back, and a third shorter under the subtropical highs. Eurasia's
    /// rain from Ireland to Moscow and Novosibirsk falls by about e in 6,000 km.
    pub moisture_km: f64,
    /// Earth's distance over which air over the sea takes its moisture up, km.
    pub pickup_km: f64,
    /// Earth's distance over which the sea's mildness reaches inland, km.
    pub inland_km: f64,
    /// Earth's size of the land that draws a monsoon and pulls the ITCZ, km.
    pub monsoon_km: f64,
    /// How far the ITCZ swings from the equator over open sea and over a
    /// wholly land-covered region, degrees of latitude.
    pub itcz_sea_deg: f64,
    pub itcz_land_deg: f64,
    /// How far the belts beyond the tropics swing with the sun, degrees.
    pub belts_swing_deg: f64,
    /// Strength of the wind drawn onto the land in summer (and off it in
    /// winter), against the belts' own wind of 1.
    pub monsoon: f64,
    /// The sea's air is this much milder than the zonal mean at the poles (times
    /// the square of the sine of the latitude), a continent's heart as much
    /// colder: Ireland's year against Siberia's.
    pub maritime_c: f64,
    /// Moisture that wet, warm country gives back to the air, as a floor the
    /// air's moisture does not fall below, at most this under the ITCZ.
    pub recycle: f64,
    /// Cooling with height, °C a km.
    pub lapse_c_km: f64,
    /// Rain on a slope facing the wind: 1 + this times the rise, m a km.
    pub lift: f64,
    /// Moisture the air loses for each metre it is lifted (e-folding, m).
    pub lift_dry_m: f64,
    /// Rain behind a slope: 1 - this times the fall, m a km (at least 0.35).
    pub lee: f64,
    /// Sea colder off subtropical west coasts and warmer off east coasts, °C,
    /// over Earth's distance `current_km` from the coast.
    pub cold_current_c: f64,
    pub warm_current_c: f64,
    pub current_km: f64,
    /// Ice lies where the warmest month stays below this, °C, and the air
    /// brings at least `ice_snow_mm` a year in months below 2 °C.
    pub ice_c: f64,
    pub ice_snow_mm: f64,
    /// The glacial maximum: this much colder at the equator (twice it at the
    /// poles), the sea this much lower, m; ice sheets spread from where ice
    /// lies over land whose warmest month is below `ice_spread_c`, at most
    /// `ice_spread_km` (true ground, not squeezed).
    pub glacial_c: f64,
    pub glacial_sea_m: f64,
    pub ice_spread_c: f64,
    pub ice_spread_km: f64,
    /// The glacial maximum's ice lingers today where the warmest month stays
    /// below this, °C: an ice sheet's own height and whiteness keep it, as
    /// Greenland's and Antarctica's do.
    pub ice_keep_c: f64,
    /// The eras' warmth against today's at the equator (twice it at the poles):
    /// drawn up to `hothouse_c` warmer, and one era or two of the past
    /// `icehouse_c` colder.
    pub hothouse_c: f64,
    pub icehouse_c: f64,
    /// Today's world against Earth's at the equator, °C (twice it at the
    /// poles): from an ice age below 0 to a hothouse above. Every era's
    /// warmth and the glacial maximum's are read against it.
    pub warmth_c: f64,
    /// The rain, times Earth's: every month's rain everywhere is multiplied by it.
    pub rain: f64,
}

impl Default for Sky {
    fn default() -> Sky {
        Sky {
            n: 128,
            era_n: 64,
            tilt_deg: 23.4,
            squeeze: 1.0,
            moisture_km: 6000.0,
            pickup_km: 800.0,
            inland_km: 1500.0,
            monsoon_km: 1500.0,
            itcz_sea_deg: 5.0,
            itcz_land_deg: 18.0,
            belts_swing_deg: 6.0,
            monsoon: 1.5,
            maritime_c: 6.0,
            recycle: 0.6,
            lapse_c_km: 6.5,
            lift: 0.04,
            lift_dry_m: 2500.0,
            lee: 0.015,
            cold_current_c: 5.0,
            warm_current_c: 2.0,
            current_km: 600.0,
            ice_c: 0.0,
            ice_snow_mm: 30.0,
            glacial_c: 6.0,
            glacial_sea_m: 120.0,
            ice_spread_c: 6.0,
            ice_spread_km: 250.0,
            ice_keep_c: 3.0,
            hothouse_c: 8.0,
            icehouse_c: 4.0,
            warmth_c: 0.0,
            rain: 1.0,
        }
    }
}

impl Sky {
    /// What the sky's distances are divided by on a planet of this radius.
    pub fn shrink(&self, radius_km: f64) -> f64 {
        m::powf(EARTH_RADIUS_KM / radius_km, self.squeeze)
    }
}

/// The thirty classes of Köppen and Geiger (as Beck and others drew them in 2018).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Koppen {
    Af, Am, Aw,
    BWh, BWk, BSh, BSk,
    Csa, Csb, Csc, Cwa, Cwb, Cwc, Cfa, Cfb, Cfc,
    Dsa, Dsb, Dsc, Dsd, Dwa, Dwb, Dwc, Dwd, Dfa, Dfb, Dfc, Dfd,
    ET, EF,
}

/// Köppen's five main groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Group {
    /// Tropical: every month 18 °C or warmer.
    A = 1,
    /// Dry: less rain than the warmth would take up.
    B = 2,
    /// Temperate: the coldest month between 0 and 18 °C.
    C = 3,
    /// Continental: the coldest month below 0 °C, the warmest above 10.
    D = 4,
    /// Polar: the warmest month below 10 °C.
    E = 5,
}

impl Koppen {
    pub const ALL: [Koppen; 30] = [
        Koppen::Af, Koppen::Am, Koppen::Aw,
        Koppen::BWh, Koppen::BWk, Koppen::BSh, Koppen::BSk,
        Koppen::Csa, Koppen::Csb, Koppen::Csc, Koppen::Cwa, Koppen::Cwb, Koppen::Cwc, Koppen::Cfa, Koppen::Cfb, Koppen::Cfc,
        Koppen::Dsa, Koppen::Dsb, Koppen::Dsc, Koppen::Dsd, Koppen::Dwa, Koppen::Dwb, Koppen::Dwc, Koppen::Dwd, Koppen::Dfa, Koppen::Dfb, Koppen::Dfc, Koppen::Dfd,
        Koppen::ET, Koppen::EF,
    ];

    pub fn name(self) -> &'static str {
        const N: [&str; 30] = [
            "Af", "Am", "Aw", "BWh", "BWk", "BSh", "BSk", "Csa", "Csb", "Csc", "Cwa", "Cwb", "Cwc", "Cfa", "Cfb", "Cfc", "Dsa", "Dsb", "Dsc", "Dsd", "Dwa", "Dwb", "Dwc", "Dwd", "Dfa", "Dfb", "Dfc", "Dfd", "ET", "EF",
        ];
        N[self as usize]
    }

    /// The usual colours (Beck and others, 2018).
    pub fn colour(self) -> [u8; 3] {
        const C: [[u8; 3]; 30] = [
            [0, 0, 255], [0, 120, 255], [70, 170, 250],
            [255, 0, 0], [255, 150, 150], [245, 165, 0], [255, 220, 100],
            [255, 255, 0], [200, 200, 0], [150, 150, 0], [150, 255, 150], [100, 200, 100], [50, 150, 50], [200, 255, 80], [100, 255, 80], [50, 200, 0],
            [255, 0, 255], [200, 0, 200], [150, 50, 150], [150, 100, 150], [170, 175, 255], [90, 120, 220], [75, 80, 180], [50, 0, 135], [0, 255, 255], [55, 200, 255], [0, 125, 125], [0, 70, 95],
            [178, 178, 178], [102, 102, 102],
        ];
        C[self as usize]
    }

    pub fn group(self) -> Group {
        match self as u8 {
            0..=2 => Group::A,
            3..=6 => Group::B,
            7..=15 => Group::C,
            16..=27 => Group::D,
            _ => Group::E,
        }
    }

    /// A dry season (Aw, Cs, Cw, Ds, Dw) or a dry climate (B). Am's short dry
    /// season, which the forest rides out, is not counted.
    pub fn dry(self) -> bool {
        use Koppen::*;
        matches!(self, Aw | BWh | BWk | BSh | BSk | Csa | Csb | Csc | Cwa | Cwb | Cwc | Dsa | Dsb | Dsc | Dsd | Dwa | Dwb | Dwc | Dwd)
    }
}

/// A biome, for drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Biome {
    Rainforest,
    Savanna,
    HotDesert,
    ColdDesert,
    Steppe,
    MediterraneanScrub,
    TemperateForest,
    BorealForest,
    Tundra,
    Ice,
}

impl Biome {
    pub const ALL: [Biome; 10] = [
        Biome::Rainforest, Biome::Savanna, Biome::HotDesert, Biome::ColdDesert, Biome::Steppe,
        Biome::MediterraneanScrub, Biome::TemperateForest, Biome::BorealForest, Biome::Tundra, Biome::Ice,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Biome::Rainforest => "rainforest",
            Biome::Savanna => "savanna",
            Biome::HotDesert => "hot desert",
            Biome::ColdDesert => "cold desert",
            Biome::Steppe => "steppe",
            Biome::MediterraneanScrub => "mediterranean scrub",
            Biome::TemperateForest => "temperate forest",
            Biome::BorealForest => "boreal forest",
            Biome::Tundra => "tundra",
            Biome::Ice => "ice",
        }
    }
    pub fn colour(self) -> [u8; 3] {
        match self {
            Biome::Rainforest => [30, 110, 50],
            Biome::Savanna => [190, 180, 90],
            Biome::HotDesert => [230, 200, 140],
            Biome::ColdDesert => [200, 190, 170],
            Biome::Steppe => [200, 200, 130],
            Biome::MediterraneanScrub => [160, 150, 80],
            Biome::TemperateForest => [80, 140, 70],
            Biome::BorealForest => [50, 95, 80],
            Biome::Tundra => [150, 160, 140],
            Biome::Ice => [240, 245, 250],
        }
    }
    fn of(k: Koppen, ice: bool) -> Biome {
        use Koppen::*;
        if ice {
            return Biome::Ice;
        }
        match k {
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
    }
}

/// An era's climate at a place, in one byte, as each cell's past keeps it:
/// bits 0 to 2 the Köppen group (1 to 5, 0 never written), bit 3 a dry season
/// or a dry climate, bit 4 ice, bit 5 under the sea at the era's end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Past(pub u8);

impl Past {
    pub const UNSET: Past = Past(0);
    pub fn new(k: Koppen, ice: bool, sea: bool) -> Past {
        Past(k.group() as u8 | (k.dry() as u8) << 3 | (ice as u8) << 4 | (sea as u8) << 5)
    }
    pub fn group(self) -> Option<Group> {
        match self.0 & 7 {
            1 => Some(Group::A),
            2 => Some(Group::B),
            3 => Some(Group::C),
            4 => Some(Group::D),
            5 => Some(Group::E),
            _ => None,
        }
    }
    pub fn dry(self) -> bool {
        self.0 & 8 != 0
    }
    pub fn ice(self) -> bool {
        self.0 & 16 != 0
    }
    pub fn sea(self) -> bool {
        self.0 & 32 != 0
    }
    /// Tropical and wet the year round, or nearly (Af and Am: the swamps of coal).
    pub fn wet_tropical(self) -> bool {
        self.group() == Some(Group::A) && !self.dry()
    }
}

/// One climate, on a grid of its own.
#[derive(Clone, Debug)]
pub struct Climate {
    pub grid: Grid,
    /// The world's warmth against today's at the equator, °C.
    pub warmth_c: f32,
    /// The heights it was worked out on, m against the sea.
    pub height_m: Vec<f32>,
    pub land: Vec<bool>,
    /// Mean temperature, °C, and rain, mm, by month (January first) and cell.
    pub temp_c: Vec<Vec<f32>>,
    pub rain_mm: Vec<Vec<f32>>,
    /// The wind by month and cell, east and north, about 1 in a belt's middle.
    pub wind: Vec<Vec<[f32; 2]>>,
    /// How far the sea's mildness fails to reach, 0 on the coast to 1 in a
    /// continent's heart, the year round.
    pub inland: Vec<f32>,
    /// The sea's temperature against its latitude's, from the currents, °C.
    pub sea_anomaly_c: Vec<f32>,
    pub t_ann: Vec<f32>,
    pub rain_ann: Vec<f32>,
    pub koppen: Vec<Koppen>,
    /// Months with a mean above 5 °C and above 10 °C (the growing season), and
    /// below 0 °C (frost every night, near enough).
    pub months_5: Vec<u8>,
    pub months_10: Vec<u8>,
    pub frost_months: Vec<u8>,
    /// Rain against the water the warmth would take up (Thornthwaite's
    /// evaporation): under 0.05 hyper-arid, 0.2 arid, 0.5 semi-arid, over
    /// 0.65 humid; 20 where it never thaws.
    pub aridity: Vec<f32>,
    pub biome: Vec<Biome>,
    /// The height above which the warmest month stays below `Sky::ice_c`, m:
    /// read at any resolution, ground above it carries ice where snow falls.
    pub snowline_m: Vec<f32>,
    /// Ice on the land of this grid.
    pub ice: Vec<bool>,
}

/// Zonal mean temperature at sea level, °C, fitted to Earth's (land and sea
/// together, the year's mean): 27 at the equator, 24 at 20 degrees, 20 at 30,
/// 14.6 at 40, 7.6 at 50, 0 at 60, -8.5 at 70, -15 at 80, -17 at the pole.
pub fn zonal_c(lat: f64) -> f64 {
    let s2 = m::powi(m::sin(lat), 2);
    let s4 = s2 * s2;
    27.0 - 24.0 * s2 - 12.0 * s4 - 8.0 * s4 * s4
}

/// The belts' own wetness at a latitude against the shifted equator, degrees:
/// mm a year where air comes in saturated off the sea (about Earth's ocean zonal mean).
pub fn belt_rain_mm(lat_deg: f64) -> f64 {
    const T: [(f64, f64); 16] = [
        (0.0, 2300.0),
        (5.0, 2100.0),
        (10.0, 1500.0),
        (15.0, 900.0),
        (20.0, 500.0),
        (25.0, 300.0),
        (30.0, 350.0),
        (35.0, 600.0),
        (40.0, 1000.0),
        (45.0, 1200.0),
        (50.0, 1150.0),
        (55.0, 1000.0),
        (60.0, 800.0),
        (70.0, 400.0),
        (80.0, 200.0),
        (90.0, 150.0),
    ];
    table(&T, lat_deg.abs())
}

/// The belts' wind at a latitude against the shifted equator: east and
/// poleward, about 1 at a belt's middle.
pub fn belt_wind(lat_deg: f64) -> (f64, f64) {
    const U: [(f64, f64); 12] = [(0.0, -0.6), (10.0, -1.0), (20.0, -1.0), (27.0, -0.5), (31.0, 0.2), (40.0, 1.0), (50.0, 1.0), (57.0, 0.5), (62.0, -0.2), (70.0, -0.7), (80.0, -0.6), (90.0, -0.3)];
    const V: [(f64, f64); 12] = [(0.0, 0.0), (10.0, -0.35), (20.0, -0.4), (27.0, -0.2), (31.0, 0.0), (40.0, 0.25), (50.0, 0.25), (57.0, 0.1), (62.0, 0.0), (70.0, -0.2), (80.0, -0.2), (90.0, 0.0)];
    let a = lat_deg.abs();
    (table(&U, a), table(&V, a))
}

fn table<const K: usize>(t: &[(f64, f64); K], x: f64) -> f64 {
    if x <= t[0].0 {
        return t[0].1;
    }
    for w in t.windows(2) {
        if x <= w[1].0 {
            let f = (x - w[0].0) / (w[1].0 - w[0].0);
            return w[0].1 + (w[1].1 - w[0].1) * f;
        }
    }
    t[K - 1].1
}

/// The months' lengths in days and the middle of each, in years from 1 January.
const DAYS: [f64; 12] = [31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];

pub fn month_middle(m: usize) -> f64 {
    (m as f64 + 0.5) / 12.0
}

/// The sun's latitude (declination) in the middle of a month, radians.
fn declination(m: usize, tilt: f64) -> f64 {
    // the June solstice falls at 0.47 of the year
    tilt * m::cos(std::f64::consts::TAU * (month_middle(m) - 0.47))
}

/// Hours of daylight at a latitude in a month.
fn day_hours(lat: f64, m: usize, tilt: f64) -> f64 {
    let x = -m::tan(lat) * m::tan(declination(m, tilt));
    24.0 * m::acos(x.clamp(-1.0, 1.0)) / std::f64::consts::PI
}

/// Thornthwaite's evaporation in each month, mm, from the twelve months' temperatures.
pub fn thornthwaite(t: &[f32; 12], lat: f64, tilt: f64) -> [f64; 12] {
    let i: f64 = t.iter().map(|&v| if v > 0.0 { m::powf(v as f64 / 5.0, 1.514) } else { 0.0 }).sum();
    let mut out = [0.0; 12];
    if i <= 0.0 {
        return out;
    }
    let a = 6.75e-7 * m::powi(i, 3) - 7.71e-5 * i * i + 1.792e-2 * i + 0.49239;
    for m in 0..12 {
        let tm = t[m] as f64;
        let base = if tm <= 0.0 {
            0.0
        } else if tm < 26.5 {
            16.0 * m::powf(10.0 * tm / i, a)
        } else {
            -415.85 + 32.24 * tm - 0.43 * tm * tm
        };
        out[m] = base * day_hours(lat, m, tilt) / 12.0 * DAYS[m] / 30.0;
    }
    out
}

/// Köppen's class from twelve months of temperature (°C) and rain (mm); the
/// summer half is April to September in the north.
pub fn classify(t: &[f32; 12], p: &[f32; 12], north: bool) -> Koppen {
    use Koppen::*;
    let tmin = t.iter().cloned().fold(f32::MAX, f32::min) as f64;
    let tmax = t.iter().cloned().fold(f32::MIN, f32::max) as f64;
    let tann = t.iter().map(|&v| v as f64).sum::<f64>() / 12.0;
    let pann: f64 = p.iter().map(|&v| v as f64).sum();
    let summer = |m: usize| if north { (3..=8).contains(&m) } else { !(3..=8).contains(&m) };
    let (mut ps, mut pw) = (0.0f64, 0.0f64);
    let (mut s_dry, mut s_wet, mut w_dry, mut w_wet) = (f64::MAX, 0.0f64, f64::MAX, 0.0f64);
    for m in 0..12 {
        let v = p[m] as f64;
        if summer(m) {
            ps += v;
            s_dry = s_dry.min(v);
            s_wet = s_wet.max(v);
        } else {
            pw += v;
            w_dry = w_dry.min(v);
            w_wet = w_wet.max(v);
        }
    }
    let pdry = s_dry.min(w_dry);
    if tmax < 10.0 {
        return if tmax > 0.0 { ET } else { EF };
    }
    let pth = 20.0 * tann + if ps >= 0.7 * pann { 280.0 } else if pw >= 0.7 * pann { 0.0 } else { 140.0 };
    if pann < pth {
        let hot = tann >= 18.0;
        return match (pann < 0.5 * pth, hot) {
            (true, true) => BWh,
            (true, false) => BWk,
            (false, true) => BSh,
            (false, false) => BSk,
        };
    }
    if tmin >= 18.0 {
        return if pdry >= 60.0 {
            Af
        } else if pdry >= 100.0 - pann / 25.0 {
            Am
        } else {
            Aw
        };
    }
    let s = s_dry < 40.0 && s_dry < w_wet / 3.0;
    let w = w_dry < s_wet / 10.0;
    let warm_months = t.iter().filter(|&&v| v >= 10.0).count();
    let third = if tmax >= 22.0 {
        0
    } else if warm_months >= 4 {
        1
    } else if tmin < -38.0 {
        3
    } else {
        2
    };
    if tmin > 0.0 {
        let third = third.min(2);
        let base = if s { 7 } else if w { 10 } else { 13 };
        return Koppen::ALL[base + third];
    }
    let base = if s { 16 } else if w { 20 } else { 24 };
    Koppen::ALL[base + third]
}

/// A unit vector pointing east and one pointing north at a point.
fn east_north(p: V3) -> (V3, V3) {
    let z = [0.0, 0.0, 1.0];
    let mut e = cross(z, p);
    if e[0] * e[0] + e[1] * e[1] + e[2] * e[2] < 1e-12 {
        e = [0.0, 1.0, 0.0];
    }
    let e = unit(e);
    (e, cross(p, e))
}

fn gather(field: &[f32], st: &([u32; 4], [f32; 4])) -> f32 {
    let (c, w) = st;
    field[c[0] as usize] * w[0] + field[c[1] as usize] * w[1] + field[c[2] as usize] * w[2] + field[c[3] as usize] * w[3]
}

/// The point `km` along the surface from `p` in the tangent direction `dir`.
fn moved(p: V3, dir: V3, km: f64, radius_km: f64) -> V3 {
    unit(add(p, scale(dir, km / radius_km)))
}

/// The climate of a planet whose heights against the sea (m) are `height_m`
/// on `grid`, the world `warmth_c` warmer than today at the equator (twice it
/// at the poles).
pub fn run(grid: &Grid, height_m: &[f32], sky: &Sky, warmth_c: f64) -> Climate {
    let n = grid.cells();
    let rk = grid.radius_km;
    let q = sky.shrink(rk);
    let cell = grid.cell_km();
    // a step along the wind
    let d = 2.0 * cell;
    let tiltf = m::sin(sky.tilt_deg.to_radians()) / m::sin(23.4f64.to_radians());
    let land: Vec<bool> = height_m.iter().map(|&h| h > 0.0).collect();
    let pos: Vec<V3> = (0..n).map(|c| grid.centre(c)).collect();
    let lat: Vec<f64> = pos.iter().map(|p| m::asin(p[2].clamp(-1.0, 1.0))).collect();
    let frames: Vec<(V3, V3)> = pos.iter().map(|&p| east_north(p)).collect();
    let ground: Vec<f32> = height_m.iter().map(|&h| h.max(0.0)).collect();
    let landf: Vec<f32> = land.iter().map(|&l| l as u8 as f32).collect();
    let seaf: Vec<f32> = land.iter().map(|&l| (!l) as u8 as f32).collect();

    // how much of the country round is land, at the scale that draws a monsoon
    let mon_km = sky.monsoon_km / q;
    let landy = blur(grid, &landf, mon_km);
    let half = 0.5 * mon_km;
    let grad: Vec<[f32; 2]> = (0..n)
        .into_par_iter()
        .map(|c| {
            let (p, (e, no)) = (pos[c], frames[c]);
            let de = grid.sample(&landy, moved(p, e, half, rk)) - grid.sample(&landy, moved(p, e, -half, rk));
            let dn = grid.sample(&landy, moved(p, no, half, rk)) - grid.sample(&landy, moved(p, no, -half, rk));
            [de, dn]
        })
        .collect();

    // currents: the sea off a subtropical west coast (land to its east) is cold,
    // off an east coast warm
    let cur_km = sky.current_km / q;
    let look = (3.0 * cur_km / cell).ceil() as usize;
    let sea_anomaly_c: Vec<f32> = (0..n)
        .into_par_iter()
        .map(|c| {
            if land[c] {
                return 0.0;
            }
            let a = lat[c].to_degrees().abs();
            let band_cold = smooth(a, 8.0, 16.0) * (1.0 - smooth(a, 34.0, 44.0));
            let band_warm = smooth(a, 10.0, 18.0) * (1.0 - smooth(a, 38.0, 48.0));
            if band_cold <= 0.0 && band_warm <= 0.0 {
                return 0.0;
            }
            let (p, (e, _)) = (pos[c], frames[c]);
            let first = |sign: f64| -> f64 {
                for k in 1..=look {
                    let x = k as f64 * cell;
                    if land[grid.cell_of(moved(p, e, sign * x, rk))] {
                        return m::exp(-x / cur_km);
                    }
                }
                0.0
            };
            let west_coast = first(1.0);
            let east_coast = first(-1.0);
            (-sky.cold_current_c * west_coast * band_cold + sky.warm_current_c * east_coast * band_warm) as f32
        })
        .collect();
    // felt on the coast too
    let anomaly_near = {
        let b = blur(grid, &sea_anomaly_c, cur_km);
        let s = blur(grid, &seaf, cur_km);
        (0..n).map(|c| if land[c] { if s[c] > 0.05 { b[c] / s[c].max(0.3) * s[c].min(0.5) * 2.0 } else { 0.0 } } else { sea_anomaly_c[c] }).collect::<Vec<f32>>()
    };

    // the months' winds, and the shifted latitude the belts are read at
    let sun = |m: usize| m::cos(std::f64::consts::TAU * (month_middle(m) - 0.54));
    let mut wind = Vec::with_capacity(12);
    let mut shifted = Vec::with_capacity(12);
    for m in 0..12 {
        let sm = sun(m);
        let (w, sh): (Vec<[f32; 2]>, Vec<f32>) = (0..n)
            .into_par_iter()
            .map(|c| {
                let phi = lat[c].to_degrees();
                let itcz = tiltf * (sky.itcz_sea_deg + (sky.itcz_land_deg - sky.itcz_sea_deg) * landy[c] as f64);
                let belts = tiltf * sky.belts_swing_deg;
                let s = (belts + (itcz - belts) * m::exp(-m::powi(phi / 25.0, 2))) * sm;
                let p2 = phi - s;
                let (u, v) = belt_wind(p2);
                let v = v * p2.signum();
                // summer draws air onto the land, winter pushes it off
                let summer = sm * m::tanh(phi / 3.0);
                let band = m::exp(-m::powi((phi.abs() - 18.0) / 14.0, 2));
                let k = sky.monsoon * summer * band;
                ([(u + k * grad[c][0] as f64) as f32, (v + k * grad[c][1] as f64) as f32], p2 as f32)
            })
            .unzip();
        wind.push(w);
        shifted.push(sh);
    }

    // each cell's point upwind, by month
    let upwind: Vec<Vec<([u32; 4], [f32; 4])>> = (0..12)
        .map(|m| {
            (0..n)
                .into_par_iter()
                .map(|c| {
                    let (e, no) = frames[c];
                    let w = wind[m][c];
                    let mut dir = add(scale(e, w[0] as f64), scale(no, w[1] as f64));
                    let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
                    if l < 1e-6 {
                        dir = scale(e, -1.0);
                    } else {
                        dir = scale(dir, 1.0 / l);
                    }
                    grid.stencil(moved(pos[c], dir, -d, rk))
                })
                .collect()
        })
        .collect();

    // the sea's reach inland, carried on each month's wind, then the year's mean
    let in_km = sky.inland_km / q;
    let a_in = m::exp(-d / in_km) as f32;
    // the first month from the sea alone, each later one from the month before
    // (a fixed number of steps, enough to carry the air about 2.5 and 1.2
    // e-folding distances), but never farther than once round the planet for
    // the first month and half round it for the later ones: air carried that
    // far has crossed any continent, and with little or no squeeze the
    // distances are longer than the planet (a player's knob)
    let round = std::f64::consts::TAU * rk / d;
    let steps = |l: f64, first: bool| {
        let want = (if first { 2.5 } else { 1.2 } * l / d).ceil() as usize;
        let most = (if first { round } else { round / 2.0 }).ceil() as usize;
        want.min(most).clamp(8, 400)
    };
    let mut marine = vec![0.0f32; n];
    let mut f: Vec<f32> = seaf.clone();
    for m in 0..12 {
        for _ in 0..steps(in_km, m == 0) {
            f = (0..n).into_par_iter().map(|c| if land[c] { a_in * gather(&f, &upwind[m][c]) } else { 1.0 }).collect();
        }
        for c in 0..n {
            marine[c] += f[c] / 12.0;
        }
    }
    let near_sea = blur(grid, &seaf, in_km / 4.0);
    let inland: Vec<f32> = (0..n).map(|c| if land[c] { 1.0 - marine[c].max(0.6 * near_sea[c]).min(1.0) } else { 0.0 }).collect();

    // temperatures
    let lapse = sky.lapse_c_km;
    let temp_c: Vec<Vec<f32>> = (0..12)
        .map(|m| {
            let t = month_middle(m);
            (0..n)
                .into_par_iter()
                .map(|c| {
                    let phi = lat[c];
                    let s2 = m::powi(m::sin(phi), 2);
                    let k = inland[c] as f64;
                    // the year's swing grows to 60 degrees and falls back a third
                    // by the pole, where snow and the long night hold it (Yakutsk's
                    // half-range is 29 °C at 62 N, Eureka's about 22 at 80 N)
                    let deg = phi.to_degrees().abs();
                    let amp_land = 32.0 * tiltf * m::powf(m::sin(phi).abs(), 1.5) * (1.0 - 0.35 * smooth(deg, 60.0, 90.0));
                    let amp = amp_land * (0.25 + 0.75 * k);
                    let lag = 0.62 - 0.08 * k;
                    let hemi = if phi >= 0.0 { 1.0 } else { -1.0 };
                    // the sea's air milder than the zonal mean away from the
                    // tropics, a continent's heart colder
                    // (fading past 60 degrees, where the sea freezes)
                    let sea_mild = sky.maritime_c * s2 * (1.0 - 2.0 * k) * (1.0 - smooth(deg, 60.0, 85.0));
                    let mut v = zonal_c(phi) + warmth_c * (1.0 + s2) + sea_mild + hemi * amp * m::cos(std::f64::consts::TAU * (t - lag));
                    v -= lapse * ground[c] as f64 / 1000.0;
                    v += anomaly_near[c] as f64;
                    v as f32
                })
                .collect()
        })
        .collect();

    // moisture and rain, month by month
    let pick_km = sky.pickup_km / q;
    let a_sea = m::exp(-d / pick_km) as f32;
    let moist_km = sky.moisture_km / q;
    let wettest = moist_km * (0.5 + 0.5 * belt_rain_mm(0.0) / 1000.0);
    let mut rain_mm = Vec::with_capacity(12);
    let mut qf = vec![1.0f32; n];
    for m in 0..12 {
        let rise: Vec<f32> = (0..n).into_par_iter().map(|c| ground[c] - gather(&ground, &upwind[m][c])).collect();
        // over land the air keeps a share of its moisture for each step, less
        // where it is lifted, and wet warm country gives some back (a floor)
        let (keep, floor): (Vec<f32>, Vec<f32>) = (0..n)
            .into_par_iter()
            .map(|c| {
                if land[c] {
                    let belt = belt_rain_mm(shifted[m][c] as f64);
                    let l = moist_km * (0.5 + 0.5 * belt / 1000.0);
                    let warm = 1.0 / (1.0 + m::exp(-(temp_c[m][c] as f64 - 10.0) / 4.0));
                    let fl = sky.recycle * ((belt - 600.0) / 1500.0).clamp(0.0, 1.0) * warm;
                    ((m::exp(-d / l) * m::exp(-(rise[c].max(0.0) as f64) / sky.lift_dry_m)) as f32, fl as f32)
                } else {
                    (0.0, 0.0)
                }
            })
            .unzip();
        let source: Vec<f32> = (0..n).map(|c| (1.0 + 0.06 * sea_anomaly_c[c]).clamp(0.5, 1.2)).collect();
        for _ in 0..steps(wettest, m == 0) {
            qf = (0..n)
                .into_par_iter()
                .map(|c| {
                    let up = gather(&qf, &upwind[m][c]);
                    if land[c] { floor[c] + (up - floor[c]).max(0.0) * keep[c] } else { source[c] + (up - source[c]) * a_sea }
                })
                .collect();
        }
        let tm = &temp_c[m];
        let r: Vec<f32> = (0..n)
            .into_par_iter()
            .map(|c| {
                let slope = rise[c] as f64 / d;
                let lift = 1.0 + sky.lift * slope.max(0.0);
                let lee = (1.0 - sky.lee * (-slope).max(0.0)).max(0.35);
                let cold = 0.15 + 0.85 / (1.0 + m::exp(-(tm[c] as f64 + 10.0) / 8.0));
                let sst = (1.0 + 0.1 * anomaly_near[c] as f64).clamp(0.3, 1.2);
                let wet = m::powf(qf[c].max(0.0) as f64, 0.9);
                (belt_rain_mm(shifted[m][c] as f64) / 12.0 * wet * lift * lee * cold * sst * sky.rain) as f32
            })
            .collect();
        rain_mm.push(r);
    }

    finish(grid, height_m, sky, warmth_c, land, temp_c, rain_mm, wind, inland, sea_anomaly_c)
}

fn smooth(x: f64, a: f64, b: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[allow(clippy::too_many_arguments)]
fn finish(
    grid: &Grid,
    height_m: &[f32],
    sky: &Sky,
    warmth_c: f64,
    land: Vec<bool>,
    temp_c: Vec<Vec<f32>>,
    rain_mm: Vec<Vec<f32>>,
    wind: Vec<Vec<[f32; 2]>>,
    inland: Vec<f32>,
    sea_anomaly_c: Vec<f32>,
) -> Climate {
    let n = grid.cells();
    let tilt = sky.tilt_deg.to_radians();
    struct Row {
        t_ann: f32,
        rain_ann: f32,
        koppen: Koppen,
        m5: u8,
        m10: u8,
        frost: u8,
        aridity: f32,
        snowline: f32,
        ice: bool,
    }
    let rows: Vec<Row> = (0..n)
        .into_par_iter()
        .map(|c| {
            let mut t = [0.0f32; 12];
            let mut p = [0.0f32; 12];
            for m in 0..12 {
                t[m] = temp_c[m][c];
                p[m] = rain_mm[m][c];
            }
            let lat = m::asin(grid.centre(c)[2].clamp(-1.0, 1.0));
            let koppen = classify(&t, &p, lat >= 0.0);
            let pet: f64 = thornthwaite(&t, lat, tilt).iter().sum();
            let pann: f64 = p.iter().map(|&v| v as f64).sum();
            let aridity = if pet > 0.0 { (pann / pet).min(20.0) } else { 20.0 };
            let tmax = t.iter().cloned().fold(f32::MIN, f32::max) as f64;
            let h = height_m[c].max(0.0) as f64;
            let snowline = h + (tmax - sky.ice_c) / sky.lapse_c_km * 1000.0;
            let snow: f64 = (0..12).filter(|&m| t[m] < 2.0).map(|m| p[m] as f64).sum();
            let ice = land[c] && tmax < sky.ice_c && snow >= sky.ice_snow_mm;
            Row {
                t_ann: t.iter().sum::<f32>() / 12.0,
                rain_ann: pann as f32,
                koppen,
                m5: t.iter().filter(|&&v| v > 5.0).count() as u8,
                m10: t.iter().filter(|&&v| v > 10.0).count() as u8,
                frost: t.iter().filter(|&&v| v < 0.0).count() as u8,
                aridity: aridity as f32,
                snowline: snowline as f32,
                ice,
            }
        })
        .collect();
    Climate {
        grid: grid.clone(),
        warmth_c: warmth_c as f32,
        height_m: height_m.to_vec(),
        biome: rows.iter().map(|r| Biome::of(r.koppen, r.ice)).collect(),
        t_ann: rows.iter().map(|r| r.t_ann).collect(),
        rain_ann: rows.iter().map(|r| r.rain_ann).collect(),
        koppen: rows.iter().map(|r| r.koppen).collect(),
        months_5: rows.iter().map(|r| r.m5).collect(),
        months_10: rows.iter().map(|r| r.m10).collect(),
        frost_months: rows.iter().map(|r| r.frost).collect(),
        aridity: rows.iter().map(|r| r.aridity).collect(),
        snowline_m: rows.iter().map(|r| r.snowline).collect(),
        ice: rows.iter().map(|r| r.ice).collect(),
        land,
        temp_c,
        rain_mm,
        wind,
        inland,
        sea_anomaly_c,
    }
}

impl Climate {
    /// The climate of a cell as its past keeps it.
    pub fn past(&self, c: usize) -> Past {
        Past::new(self.koppen[c], self.ice[c], !self.land[c])
    }

    /// The cell of this climate's grid nearest a point.
    pub fn at(&self, p: V3) -> usize {
        self.grid.cell_of(p)
    }

    /// Twelve months of temperature and rain at any point, read smoothly.
    pub fn months_at(&self, p: V3) -> ([f32; 12], [f32; 12]) {
        let st = self.grid.stencil(p);
        let mut t = [0.0; 12];
        let mut r = [0.0; 12];
        for m in 0..12 {
            t[m] = gather(&self.temp_c[m], &st);
            r[m] = gather(&self.rain_mm[m], &st);
        }
        (t, r)
    }

    /// Share of the land in each Köppen group A to E, by area.
    pub fn land_groups(&self) -> [f64; 5] {
        let mut s = [0.0; 5];
        let mut all = 0.0;
        for c in 0..self.grid.cells() {
            if self.land[c] {
                let a = self.grid.area_km2(c);
                s[self.koppen[c].group() as usize - 1] += a;
                all += a;
            }
        }
        s.map(|v| if all > 0.0 { v / all } else { 0.0 })
    }

    /// Share of the land under ice, by area.
    pub fn ice_share(&self) -> f64 {
        let (mut ice, mut all) = (0.0, 0.0);
        for c in 0..self.grid.cells() {
            if self.land[c] {
                let a = self.grid.area_km2(c);
                all += a;
                if self.ice[c] {
                    ice += a;
                }
            }
        }
        if all > 0.0 { ice / all } else { 0.0 }
    }

    /// Mean temperature and rain of the land by bands of `deg` degrees of
    /// latitude from the south pole: (area km², °C, mm a year) for each band.
    pub fn land_bands(&self, deg: f64) -> Vec<(f64, f64, f64)> {
        let k = (180.0 / deg).round() as usize;
        let mut out = vec![(0.0, 0.0, 0.0); k];
        for c in 0..self.grid.cells() {
            if !self.land[c] {
                continue;
            }
            let lat = m::asin(self.grid.centre(c)[2].clamp(-1.0, 1.0)).to_degrees();
            let b = (((lat + 90.0) / deg) as usize).min(k - 1);
            let a = self.grid.area_km2(c);
            out[b].0 += a;
            out[b].1 += a * self.t_ann[c] as f64;
            out[b].2 += a * self.rain_ann[c] as f64;
        }
        out.iter().map(|&(a, t, r)| if a > 0.0 { (a, t / a, r / a) } else { (0.0, f64::NAN, f64::NAN) }).collect()
    }

    /// A fingerprint of every field, to tell two climates apart.
    pub fn eat(&self, eat: &mut impl FnMut(&[u8])) {
        for m in 0..12 {
            for c in 0..self.grid.cells() {
                eat(&self.temp_c[m][c].to_bits().to_le_bytes());
                eat(&self.rain_mm[m][c].to_bits().to_le_bytes());
                eat(&self.wind[m][c][0].to_bits().to_le_bytes());
                eat(&self.wind[m][c][1].to_bits().to_le_bytes());
            }
        }
        for c in 0..self.grid.cells() {
            eat(&[self.koppen[c] as u8, self.biome[c] as u8, self.months_5[c], self.months_10[c], self.frost_months[c], self.ice[c] as u8]);
            eat(&self.aridity[c].to_bits().to_le_bytes());
            eat(&self.snowline_m[c].to_bits().to_le_bytes());
            eat(&self.inland[c].to_bits().to_le_bytes());
            eat(&self.sea_anomaly_c[c].to_bits().to_le_bytes());
            eat(&self.t_ann[c].to_bits().to_le_bytes());
            eat(&self.rain_ann[c].to_bits().to_le_bytes());
            eat(&[self.land[c] as u8]);
        }
    }
}

/// The glacial maximum: the climate of a colder world with a lower sea, and
/// the ice sheets it would have grown.
#[derive(Clone, Debug)]
pub struct Glacial {
    pub climate: Climate,
    /// Land at the glacial maximum's sea (heights read against it).
    pub land: Vec<bool>,
    pub ice: Vec<bool>,
}

/// The glacial maximum of a planet whose heights today are `height_m` on `grid`.
pub fn glacial(grid: &Grid, height_m: &[f32], sky: &Sky) -> Glacial {
    let low: Vec<f32> = height_m.iter().map(|&h| h + sky.glacial_sea_m as f32).collect();
    let climate = run(grid, &low, sky, sky.warmth_c - sky.glacial_c);
    let n = grid.cells();
    let land = climate.land.clone();
    let warmest: Vec<f32> = (0..n).map(|c| (0..12).map(|m| climate.temp_c[m][c]).fold(f32::MIN, f32::max)).collect();
    // ice sheets flow out from where ice lies, ring by ring, over land cold enough
    let mut ice = climate.ice.clone();
    let rings = (sky.ice_spread_km / grid.cell_km()).round() as usize;
    let mut front: Vec<usize> = (0..n).filter(|&c| ice[c]).collect();
    for _ in 0..rings {
        let mut next = Vec::new();
        for &c in &front {
            for &d in grid.neighbours(c).sides() {
                let du = d as usize;
                if !ice[du] && land[du] && (warmest[du] as f64) < sky.ice_spread_c {
                    ice[du] = true;
                    next.push(du);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        front = next;
    }
    Glacial { climate, land, ice }
}

/// Today's ice with the glacial maximum's that lingers: where the glacial
/// ice lay and today's warmest month stays below `Sky::ice_keep_c`.
pub fn linger(today: &mut Climate, glacial: &Glacial, sky: &Sky) {
    for c in 0..today.grid.cells() {
        if today.land[c] && glacial.ice[c] && !today.ice[c] {
            let warmest = (0..12).map(|m| today.temp_c[m][c]).fold(f32::MIN, f32::max) as f64;
            if warmest < sky.ice_keep_c {
                today.ice[c] = true;
                today.biome[c] = Biome::Ice;
            }
        }
    }
}

impl Glacial {
    pub fn ice_share(&self) -> f64 {
        let (mut ice, mut all) = (0.0, 0.0);
        let g = &self.climate.grid;
        for c in 0..g.cells() {
            if self.land[c] {
                let a = g.area_km2(c);
                all += a;
                if self.ice[c] {
                    ice += a;
                }
            }
        }
        if all > 0.0 { ice / all } else { 0.0 }
    }
}
