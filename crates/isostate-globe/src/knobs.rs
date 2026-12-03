//! The players' knobs: the settings a player may turn on the start page's
//! globe (docs/designs/globe.md, "Knobs for players"), each with a name a
//! player would use and a range that is safe at both ends.
//!
//! A knob moves one setting, or several together under one name (the plates'
//! speed moves the slowest and the fastest). Every value is clamped into the
//! knob's range, so that a knob can make a strange planet but never a broken
//! one: no panic, no hang, nothing that is not a number, and no run much
//! slower than the default's. The settings for tuning (the widths of bells,
//! the thresholds) stay settings and are not knobs.
//!
//! Every knob at its default leaves the settings as `Settings::default()` has
//! them, to the bit. Knobs are meant to be turned on the default settings:
//! two of them reach into others (the planet's size sets the plates' grid
//! and may raise the land's share), so a planet's settings are the default's
//! with every knob turned, in any order.

use crate::Settings;

/// One knob.
pub struct Knob {
    /// The knob's name as a player sees it.
    pub name: &'static str,
    /// Its key, as `--knob key=value` takes it.
    pub key: &'static str,
    /// The settings it moves, and how.
    pub moves: &'static str,
    /// Its unit, or "" for a bare number.
    pub unit: &'static str,
    pub low: f64,
    pub default: f64,
    pub high: f64,
    /// Whole numbers only.
    pub whole: bool,
    /// What its two ends make, in a line.
    pub ends: &'static str,
    read: fn(&Settings) -> f64,
    write: fn(&mut Settings, f64),
}

impl Knob {
    /// The knob's value in these settings.
    pub fn get(&self, s: &Settings) -> f64 {
        (self.read)(s)
    }

    /// Turns the knob: the value is clamped into the range (a value that is
    /// not a number gives the default) and rounded if the knob is whole.
    /// Returns the value set.
    pub fn set(&self, s: &mut Settings, v: f64) -> f64 {
        let v = if v.is_nan() { self.default } else { v.clamp(self.low, self.high) };
        let v = if self.whole { v.round() } else { v };
        (self.write)(s, v);
        v
    }
}

/// The knob with this key.
pub fn knob(key: &str) -> Option<&'static Knob> {
    KNOBS.iter().find(|k| k.key == key)
}

/// What is wrong with a planet that a later stage would trip on: a field that
/// is not a finite number, rain below nothing, a record of the past left
/// unset, no land at all. Empty when all is well.
pub fn faults(p: &crate::Planet) -> Vec<String> {
    let mut out = Vec::new();
    let mut finite = |name: &str, v: &mut dyn Iterator<Item = f32>| {
        let bad = v.filter(|x| !x.is_finite()).count();
        if bad > 0 {
            out.push(format!("{name}: {bad} values not finite"));
        }
    };
    finite("height_m", &mut p.height_m.iter().copied());
    finite("thickness_km", &mut p.thickness_km.iter().copied());
    finite("age_myr", &mut p.age_myr.iter().copied());
    finite("era_warmth_c", &mut p.era_warmth_c.iter().copied());
    for (name, c) in [("climate", &p.climate), ("glacial", &p.glacial.climate)] {
        for m in 0..12 {
            finite(&format!("{name}.temp_c[{m}]"), &mut c.temp_c[m].iter().copied());
            finite(&format!("{name}.rain_mm[{m}]"), &mut c.rain_mm[m].iter().copied());
            finite(&format!("{name}.wind[{m}]"), &mut c.wind[m].iter().flat_map(|w| [w[0], w[1]]));
        }
        finite(&format!("{name}.inland"), &mut c.inland.iter().copied());
        finite(&format!("{name}.sea_anomaly_c"), &mut c.sea_anomaly_c.iter().copied());
        finite(&format!("{name}.t_ann"), &mut c.t_ann.iter().copied());
        finite(&format!("{name}.rain_ann"), &mut c.rain_ann.iter().copied());
        finite(&format!("{name}.aridity"), &mut c.aridity.iter().copied());
        finite(&format!("{name}.snowline_m"), &mut c.snowline_m.iter().copied());
    }
    for (k, ec) in p.era_climates.iter().enumerate() {
        finite(&format!("era {}.t_ann", k + 1), &mut ec.t_ann.iter().copied());
        finite(&format!("era {}.rain_ann", k + 1), &mut ec.rain_ann.iter().copied());
    }
    let below: usize = (0..12).map(|m| p.climate.rain_mm[m].iter().filter(|&&v| v < 0.0).count()).sum();
    if below > 0 {
        out.push(format!("climate.rain_mm: {below} values below 0"));
    }
    if p.unset_records() > 0 {
        out.push(format!("{} records of the past with no latitude", p.unset_records()));
    }
    if p.unset_climates() > 0 {
        out.push(format!("{} records of the past with no climate", p.unset_climates()));
    }
    if !p.height_m.iter().any(|&h| h > 0.0) {
        out.push("no land at all".to_string());
    }
    if !p.climate.land.iter().any(|&l| l) {
        out.push("no land on the climate's grid".to_string());
    }
    out
}

/// The default plates' speeds, which the speed knob multiplies.
const SPEED_MIN_KM: f64 = 50.0;
const SPEED_MAX_KM: f64 = 140.0;

/// The plates' grid on a planet of this radius: the default's 256 a side at
/// 350 km and larger, fewer on a smaller planet, so that its cells stay about
/// 2 km. Every rule of the plates is in km, so on cells of 0.9 km (150 km at
/// 256 a side) a belt or an arc spans five times as many cells, and a planet
/// took 2 to 2.6 times as long to make.
pub fn plates_n(radius_km: f64) -> usize {
    (256.0 * radius_km.min(350.0) / 350.0).round() as usize
}

/// The least land a planet keeps, km²: about four played areas' worth, so
/// that some area of 240 by 168 km is half land. A tenth of the default
/// planet; on a small planet it is a larger share (0.53 at 150 km).
pub const LEAST_LAND_KM2: f64 = 150_000.0;

/// The least share of land on a planet of this radius.
pub fn least_land(radius_km: f64) -> f64 {
    (LEAST_LAND_KM2 / (4.0 * std::f64::consts::PI * radius_km * radius_km)).min(0.9)
}

pub const KNOBS: [Knob; 15] = [
    Knob {
        name: "Planet size",
        key: "radius",
        moves: "radius_km; below 350 km also n, the plates' grid, in proportion (`plates_n`), and the land's share up to its least (`least_land`)",
        unit: "km",
        low: 150.0,
        default: 350.0,
        high: 1500.0,
        whole: false,
        ends: "small: an area crosses 90 degrees, pole to equator, and the continents are sky-small; large: an area holds one climate, Earth-like belts",
        read: |s| s.radius_km,
        write: |s, v| {
            s.radius_km = v;
            s.n = plates_n(v);
            s.land_share = s.land_share.max(least_land(v));
        },
    },
    Knob {
        name: "Land",
        key: "land",
        moves: "land_share (the sea's level), at least `least_land` of the planet's radius",
        unit: "share",
        // below a tenth some seeds hold no area of 240 by 168 km that is half
        // land, and a game could not be placed (0.03 and 0.06 on seeds 1 to 4)
        low: 0.10,
        default: 0.30,
        high: 0.90,
        whole: false,
        ends: "low: peaks and ridges as islands in a world ocean; high: a world of land with seas in its basins",
        read: |s| s.land_share,
        write: |s, v| s.land_share = v.max(least_land(s.radius_km)),
    },
    Knob {
        name: "Continents",
        key: "continents",
        moves: "continental_share",
        unit: "share",
        low: 0.05,
        default: 0.36,
        high: 0.85,
        whole: false,
        ends: "low: one small craton, the rest of the land raised ocean floor; high: the ocean is a few narrow seaways",
        read: |s| s.continental_share,
        write: |s, v| s.continental_share = v,
    },
    Knob {
        name: "Plates",
        key: "plates",
        moves: "plates",
        unit: "",
        low: 2.0,
        default: 7.0,
        high: 30.0,
        whole: true,
        ends: "few: broad, slow-built continents; many: a shattered crust of small blocks and many belts",
        read: |s| s.plates as f64,
        write: |s, v| s.plates = v as usize,
    },
    Knob {
        name: "Plate speed",
        key: "speed",
        moves: "speed_min_km and speed_max_km, both times the knob (50 and 140 km an era at 1)",
        unit: "times",
        low: 0.2,
        default: 1.0,
        high: 3.0,
        whole: false,
        ends: "slow: the supercontinent barely breaks; fast: continents cross the globe and pile into high belts",
        read: |s| s.speed_max_km / SPEED_MAX_KM,
        write: |s, v| {
            s.speed_min_km = SPEED_MIN_KM * v;
            s.speed_max_km = SPEED_MAX_KM * v;
        },
    },
    Knob {
        name: "Age",
        key: "eras",
        moves: "eras (50 Myr each)",
        unit: "eras",
        low: 1.0,
        default: 10.0,
        // each era costs a tenth of the default's time: 20 eras took 1.9 to
        // 2.2 times as long alone, and more beside other costly knobs
        high: 15.0,
        whole: true,
        ends: "young: the first supercontinent just broken; old: many cycles of gathering and breaking",
        read: |s| s.eras as f64,
        write: |s, v| s.eras = v as usize,
    },
    Knob {
        name: "Hotspots",
        key: "hotspots",
        moves: "hotspots",
        unit: "",
        low: 0.0,
        default: 4.0,
        high: 40.0,
        whole: true,
        ends: "none: no chains of volcanoes; many: the ocean floor dotted with swells and seamounts",
        read: |s| s.hotspots as f64,
        write: |s, v| s.hotspots = v as usize,
    },
    Knob {
        name: "Supercontinents",
        key: "supercontinents",
        moves: "supercontinents (0 lets the seed choose: one, three times in five)",
        unit: "",
        low: 0.0,
        default: 0.0,
        high: 2.0,
        whole: true,
        ends: "one: a single land breaking up; two: two far apart, which may meet again",
        read: |s| s.supercontinents as f64,
        write: |s, v| s.supercontinents = v as usize,
    },
    Knob {
        name: "Mountains",
        key: "mountains",
        moves: "belt_keep (the share of crust pushed into a collision that piles up)",
        unit: "share",
        low: 0.1,
        default: 0.5,
        high: 1.0,
        whole: false,
        ends: "low: worn hills where continents met; high: walls of high mountains",
        read: |s| s.belt_keep,
        write: |s, v| s.belt_keep = v,
    },
    Knob {
        name: "Axial tilt",
        key: "tilt",
        moves: "climate.tilt_deg",
        unit: "deg",
        low: 0.0,
        default: 23.4,
        high: 90.0,
        whole: false,
        ends: "none: no seasons, fixed belts; on its side: wild seasons, the rain belt sweeping far from the equator",
        read: |s| s.climate.tilt_deg,
        write: |s, v| s.climate.tilt_deg = v,
    },
    Knob {
        name: "Warmth",
        key: "warmth",
        moves: "climate.warmth_c (and with it each era's and the glacial maximum's)",
        unit: "C",
        low: -20.0,
        default: 0.0,
        high: 20.0,
        whole: false,
        ends: "cold: an ice age, glaciers to the tropics; warm: a hothouse, jungle to high latitudes and no ice",
        read: |s| s.climate.warmth_c,
        write: |s, v| s.climate.warmth_c = v,
    },
    Knob {
        name: "Rain",
        key: "rain",
        moves: "climate.rain",
        unit: "times",
        low: 0.1,
        default: 1.0,
        high: 4.0,
        whole: false,
        ends: "dry: a desert world with green only on the windward slopes; wet: forest nearly everywhere",
        read: |s| s.climate.rain,
        write: |s, v| s.climate.rain = v,
    },
    Knob {
        name: "Sky squeeze",
        key: "squeeze",
        moves: "climate.squeeze",
        unit: "",
        low: 0.0,
        default: 1.0,
        high: 1.5,
        whole: false,
        ends: "none: Earth's sky on a small ball, every coast maritime and no dry hearts; strong: even small lands have deserts in their hearts",
        read: |s| s.climate.squeeze,
        write: |s, v| s.climate.squeeze = v,
    },
    Knob {
        name: "Monsoons",
        key: "monsoons",
        moves: "climate.monsoon",
        unit: "",
        low: 0.0,
        default: 1.5,
        high: 5.0,
        whole: false,
        ends: "none: the belts' winds alone; strong: summer air drawn deep onto the land, wet summers and dry winters",
        read: |s| s.climate.monsoon,
        write: |s, v| s.climate.monsoon = v,
    },
    Knob {
        name: "Ice ages",
        key: "ice_ages",
        moves: "climate.glacial_c (how much colder the glacial maximum was; its ice lingers today where summers stay cold)",
        unit: "C",
        low: 0.0,
        default: 6.0,
        high: 15.0,
        whole: false,
        ends: "none: no ice sheets left from the past; deep: ice sheets from the last cold still lie over the high latitudes",
        read: |s| s.climate.glacial_c,
        write: |s, v| s.climate.glacial_c = v,
    },
];
