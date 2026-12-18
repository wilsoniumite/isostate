//! The players' knobs: the settings a player may turn on the start page's
//! globe (docs/designs/globe.md at the tag v0.6.0, "Knobs for players"), each with a name a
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
    // stage 3: every land cell has a column, every column a basement and no
    // more layers than kept, and the stripping is a number
    let cells = p.grid.cells();
    if p.rock.start.len() != cells + 1 {
        out.push(format!("{} columns' starts for {} cells", p.rock.start.len(), cells + 1));
    } else {
        let bare = (0..cells).filter(|&c| p.is_land(c) && p.rock.count(c) == 0).count();
        if bare > 0 {
            out.push(format!("{bare} land cells with no column"));
        }
        let over = (0..cells).filter(|&c| p.rock.count(c) > crate::rock::MAX_LAYERS).count();
        if over > 0 {
            out.push(format!("{over} columns over {} layers", crate::rock::MAX_LAYERS));
        }
    }
    let bad = p.rock.strip_m.iter().filter(|x| !x.is_finite()).count();
    if bad > 0 {
        out.push(format!("rock.strip_m: {bad} values not finite"));
    }
    out
}

/// What is wrong with a worn planet: a field that is not a finite number,
/// discharge below nothing, and what is wrong with its water
/// (`Worn::faults`). Empty when all is well.
pub fn worn_faults(w: &crate::Worn) -> Vec<String> {
    let mut out = Vec::new();
    let mut finite = |name: &str, v: &mut dyn Iterator<Item = f32>| {
        let bad = v.filter(|x| !x.is_finite()).count();
        if bad > 0 {
            out.push(format!("{name}: {bad} values not finite"));
        }
    };
    finite("worn.height_m", &mut w.height_m.iter().copied());
    finite("worn.worn_m", &mut w.worn_m.iter().copied());
    finite("worn.laid_m", &mut w.laid_m.iter().copied());
    finite("worn.q", &mut w.water.q.iter().copied());
    finite("worn.climate.t_ann", &mut w.climate.t_ann.iter().copied());
    finite("worn.climate.rain_ann", &mut w.climate.rain_ann.iter().copied());
    if w.water.q.iter().any(|&q| q < 0.0) {
        out.push("worn.q below nothing".to_string());
    }
    if !(0..w.grid.cells()).any(|c| w.is_land(c)) {
        out.push("no land after the wear".to_string());
    }
    out.extend(w.faults());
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

pub const KNOBS: [Knob; 25] = [
    Knob {
        name: "Planet size",
        key: "radius",
        moves: "radius_km; below 350 km also n, the plates' grid, in proportion (`plates_n`), and the land's share up to its least (`least_land`)",
        unit: "km",
        low: 150.0,
        default: 350.0,
        high: 1500.0,
        whole: false,
        ends: "150 km: half the ball is land (the least it may keep), an area spans 90 degrees, ice on a fifth of the land; 1500 km: many small continents, an area crosses 9 degrees",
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
        ends: "0.1: scattered continents in a world ocean, wetter and more tropical; 0.9: the sea sinks to the old ocean floor, land stands up to 10 km and half of it is under ice",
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
        ends: "0.05: the old continents stand as high icy plateaus among raised ocean floor; 0.85: low, flat continents and narrow seas",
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
        // 30 plates beside the fastest speed took 3.2 times the default's
        // wall clock (54 s against 17, seed 12, little of it in parallel);
        // 20 there 1.45 times
        high: 20.0,
        whole: true,
        ends: "2: one long continent, dry at heart; 20: many small blocks, on most seeds more of the land polar",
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
        ends: "0.2: the first continents barely part; 3: they cross the ball and pile into high, icy belts",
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
        // each era costs about a tenth of the default's time: 20 eras took 1.9
        // to 2.2 times as long alone, and 15 beside no squeeze and the other
        // costly knobs 3.1 times (processor time); 12 there 2.6 times
        high: 12.0,
        whole: true,
        ends: "1: the first supercontinent just broken into rafts; 12: gathered and broken again",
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
        ends: "0 or 40: a subtle knob; more hotspots thicken the crust they pass and shift the coasts a little",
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
        ends: "1: one land breaking up, drier; 2: two far apart (0 lets the seed choose)",
        read: |s| s.supercontinents as f64,
        write: |s, v| s.supercontinents = v as usize,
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
        ends: "0: no seasons, polar caps of ice and tundra; 90: wild seasons, much of the land continental (D) and almost no ice",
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
        ends: "-20: a snowball, all polar and four fifths under ice; +20: a hothouse desert, no ice, the best area near 60 degrees",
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
        ends: "0.1: four fifths desert, the rest polar; 4: deserts gone, forest and wet tropics",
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
        ends: "0: Earth's distances on the small ball, every coast maritime, almost no D, more tundra; 1.5: even small lands dry at heart",
        read: |s| s.climate.squeeze,
        write: |s, v| s.climate.squeeze = v,
    },
    Knob {
        name: "Islands",
        key: "islands",
        moves: "volcano",
        unit: "times",
        low: 0.0,
        default: 1.0,
        high: 2.0,
        whole: false,
        ends: "0: hardly an island, as stages 1 and 2 had it; 2: long chains of high volcanic islands off every trench and over every hotspot",
        read: |s| s.volcano,
        write: |s, v| s.volcano = v,
    },
    Knob {
        name: "Coal",
        key: "coal",
        moves: "rock.coal: how much of the swamps of the wet tropics lay coal, and how rich",
        unit: "times",
        low: 0.0,
        default: 1.0,
        high: 3.0,
        whole: false,
        ends: "0: no coal anywhere, an industry without it; 3: coal under every wet tropical lowland and foreland of the past",
        read: |s| s.rock.coal,
        write: |s, v| s.rock.coal = v,
    },
    Knob {
        name: "Ore",
        key: "riches",
        moves: "rock.riches: how much of the noise's range lays iron, copper, gold, lead, zinc and tin, and how rich",
        unit: "times",
        low: 0.0,
        default: 1.0,
        high: 3.0,
        whole: false,
        ends: "0: no metal ore at all; 3: ore in most old shields, granites and belts",
        read: |s| s.rock.riches,
        write: |s, v| s.rock.riches = v,
    },
    Knob {
        name: "Oil",
        key: "oil",
        moves: "rock.oil: which black shales give oil, and how many layers up it rises",
        unit: "times",
        low: 0.0,
        default: 1.0,
        high: 3.0,
        whole: false,
        ends: "0: no oil or gas; 3: every black shale gives it, risen up to seven layers",
        read: |s| s.rock.oil,
        write: |s, v| s.rock.oil = v,
    },
    Knob {
        name: "Wear",
        key: "wear",
        moves: "how long the rivers have worked (wear.myr_coarse, wear.myr_mid and wear.myr_fine, 12, 3 and 1 Myr at 1; the young ranges rise no higher for it, wear.lift_myr), with rock.wear (0.3 at 1) and rock.strip: each era's wear, and the rough stripping of a planet not worn",
        unit: "times",
        low: 0.0,
        default: 1.0,
        high: 3.0,
        whole: false,
        ends: "0: the plates' land as they left it, smooth and high, young sediment over everything; 3: deep valleys, low land, the old basement and the belts' roots bared",
        read: |s| s.rock.strip,
        write: |s, v| {
            s.rock.wear = WEAR * v;
            s.rock.strip = v;
            s.wear.myr_coarse = MYR[0] * v;
            s.wear.myr_mid = MYR[1] * v;
            s.wear.myr_fine = MYR[2] * v;
        },
    },
    Knob {
        name: "Young ranges",
        key: "uplift",
        moves: "with deep time, deep.young: how fast the last era's ranges rise through the 500 m wear, times the plates' own rate of thickening (deep time B); without it, wear.uplift and wear.uplift_max together (10 m a Myr for each km of crust the last era added, at most 120 m a Myr, at 1; stage 4a)",
        unit: "times",
        low: 0.0,
        default: 1.0,
        high: 3.0,
        whole: false,
        ends: "0: the young ranges rise no further through the last 16 Myr and are worn down where they stand (seed 1's highest 5.1 km); 3: they rise three times as fast into sharp, high walls, the highest near 10 km",
        read: |s| s.wear.uplift / UPLIFT[0],
        write: |s, v| {
            s.wear.uplift = UPLIFT[0] * v;
            s.wear.uplift_max = UPLIFT[1] * v;
            s.deep.young = v;
        },
    },
    Knob {
        name: "River load",
        key: "load",
        moves: "wear.deposit: how much of what rivers carry they drop where they slow, on plains, in basins and lakes",
        unit: "times",
        low: 0.0,
        default: 1.0,
        high: 3.0,
        whole: false,
        ends: "0: rivers carry everything to the sea, valleys cut in bare rock; 3: broad plains of alluvium along every river and lakes filled",
        read: |s| s.wear.deposit,
        write: |s, v| s.wear.deposit = v,
    },
    Knob {
        name: "Ice ages",
        key: "ice_ages",
        moves: "climate.glacial_c: how much colder an ice age is at the equator (twice it at the poles), for the glacial maximum's climate and every glacial phase of the wear",
        unit: "°C",
        low: 0.0,
        default: 6.0,
        high: 15.0,
        whole: false,
        ends: "0: no colder phases, ice only where it lies today, though the sea still falls; 15: ice sheets down into the mid-latitudes and on the high tropical ranges, fjords on most cold coasts",
        read: |s| s.climate.glacial_c,
        write: |s, v| s.climate.glacial_c = v,
    },
    Knob {
        name: "Sea's fall",
        key: "sea_fall",
        moves: "climate.glacial_sea_m: how far the sea falls in an ice age, m; the rivers cut down to it and the sea drowns their valleys when it rises",
        unit: "m",
        low: 0.0,
        default: 120.0,
        high: 300.0,
        whole: false,
        ends: "0: the sea at one level, smooth coasts; 300: the shelves bared in every ice age, deep drowned valleys and ragged coasts",
        read: |s| s.climate.glacial_sea_m,
        write: |s, v| s.climate.glacial_sea_m = v,
    },
    Knob {
        name: "Ice-age cycles",
        key: "ice_cycles",
        moves: "ice.cycles: glacial and interglacial phases in turn over the wear's last two grids, the last ending today",
        unit: "",
        low: 0.0,
        default: 4.0,
        high: 8.0,
        whole: true,
        ends: "0: today's climate and sea throughout, only today's ice; 8: a glacial phase in nearly every other step, the troughs and lakes carved deepest",
        read: |s| s.ice.cycles as f64,
        write: |s, v| s.ice.cycles = v as usize,
    },
    Knob {
        name: "Wandering rivers",
        key: "wander",
        moves: "wear.wander: how the water picks its way down among the lower neighbours, each weighed by its slope to the power 1 / this (stage 4c)",
        unit: "",
        low: 0.0,
        default: 1.0,
        high: 4.0,
        whole: false,
        ends: "0: every stream takes the steepest way, straight valleys in rows down every slope; 4: streams wander almost at random downhill and gather into fewer, more crooked rivers",
        read: |s| s.wear.wander,
        write: |s, v| s.wear.wander = v,
    },
    Knob {
        name: "Deep time",
        key: "deep_time",
        moves: "deep.on and deep.time: how long the rivers wear every era of the plates, a share of each era's 50 Myr; 0 wears only the last 16 Myr, at 500 m (deep time A)",
        unit: "",
        low: 0.0,
        default: 1.0,
        high: 2.0,
        whole: false,
        ends: "0: the plates' land as they leave it, worn only at 500 m: high, smooth, old belts standing above the shields; 2: every era worn twice as long, low land, broad shallow shelves and inland seas, old ranges worn down to the shields",
        read: |s| if s.deep.on { s.deep.time } else { 0.0 },
        write: |s, v| {
            if v > 0.0 {
                s.deep.on = true;
                s.deep.time = v;
            } else {
                s.deep.on = false;
            }
        },
    },
    Knob {
        name: "Stiff crust",
        key: "stiff_crust",
        moves: "deep.flex_km and deep.flex_sea_km together (40 and 80 km at 1): how widely the land rises as it is worn and the shelf sinks under its load (deep time A; nothing without deep time)",
        unit: "",
        low: 0.25,
        default: 1.0,
        high: 3.0,
        whole: false,
        ends: "0.25: each range rises under its own wear and old ranges stand long and rugged; 3: the rebound is shared across a continent, ranges wear down and lowlands rise",
        read: |s| s.deep.flex_km / 40.0,
        write: |s, v| {
            s.deep.flex_km = 40.0 * v;
            s.deep.flex_sea_km = 80.0 * v;
        },
    },
];

/// The eras' wear at the default, which the wear knob multiplies.
const WEAR: f64 = 0.3;

/// The true wear's millions of years on each grid at the default (`wear::Wear`),
/// which the wear knob multiplies.
const MYR: [f64; 3] = [12.0, 3.0, 1.0];

/// The uplift for each km of crust the last era added, and its most, m a Myr, at
/// the default, which the young ranges' knob multiplies.
const UPLIFT: [f64; 2] = [10.0, 120.0];
