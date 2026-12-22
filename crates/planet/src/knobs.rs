//! Every setting of a planet as the screen needs it: its two ends, the usual, and the
//! part of the making it changes.
//!
//! The ends are honest. At either end of any knob, and at any mixture of ends, the
//! making has to come out with a planet that can be looked at and played on; an end is
//! where turning further would change little or would ask for more computer than there is.
//!
//! What a value means is said once, here. Most are multipliers with 1 as the usual.
//! `land` and `continents` are shares of the surface. `radius_km`, `spacing_km` and
//! `sea_fall_m` carry their unit in their name, and `plates`, `ages` and `ice_cycles`
//! are counts. The words stand under `planet.knob.<name>` and `tip.planet.knob.<name>`.
//! The number of a planet (`seed`) is a name and no knob: every one is as good as another.

use crate::{Group, Knob, Settings};

macro_rules! knob {
    ($group:ident $field:ident, $lo:expr, $usual:expr, $hi:expr) => {
        Knob {
            name: stringify!($field),
            group: Group::$group,
            lo: $lo,
            hi: $hi,
            usual: $usual,
            get: |s: &Settings| s.$field,
            set: |s: &mut Settings, v: f64| s.$field = within(v, $lo, $usual, $hi),
        }
    };
    (whole $group:ident $field:ident, $lo:expr, $usual:expr, $hi:expr) => {
        Knob {
            name: stringify!($field),
            group: Group::$group,
            lo: $lo,
            hi: $hi,
            usual: $usual,
            get: |s: &Settings| s.$field as f64,
            set: |s: &mut Settings, v: f64| s.$field = (within(v, $lo, $usual, $hi) + 0.5) as u32,
        }
    };
}

/// A value the screen or a file hands over, brought between the ends of its knob.
fn within(v: f64, lo: f64, usual: f64, hi: f64) -> f64 {
    if v.is_finite() { v.clamp(lo, hi) } else { usual }
}

/// In the order of the making, which is also the order on the screen.
pub(crate) static KNOBS: [Knob; 26] = [
    // Plates and crust. At 175 km the usual region runs from the equator to the pole; at
    // 600 it stays within one climate and the planet has room for many continents.
    knob!(Crust radius_km, 175.0, 350.0, 600.0),
    // Not on the page of the design, but no setting is kept from the player. A coarse
    // planet is made in seconds, for trying the other settings out.
    knob!(Crust spacing_km, 0.6, 0.7, 2.8),
    knob!(Crust land, 0.08, 0.34, 0.92),
    // As on the Earth, seven tenths of the thick crust and its rims stand dry at the usual.
    // With less crust the sea has to be drawn down over its edge to leave so much land.
    knob!(Crust continents, 0.12, 0.48, 0.90),
    knob!(whole Crust plates, 2.0, 7.0, 24.0),
    knob!(Crust plate_speed, 0.1, 1.0, 3.0),
    knob!(whole Crust ages, 1.0, 10.0, 12.0),
    // Nought is chance.
    Knob {
        name: "supercontinents",
        group: Group::Crust,
        lo: 0.0,
        hi: 2.0,
        usual: 0.0,
        get: |s: &Settings| s.supercontinents.unwrap_or(0) as f64,
        set: |s: &mut Settings, v: f64| {
            let n = (within(v, 0.0, 0.0, 2.0) + 0.5) as u32;
            s.supercontinents = if n == 0 { None } else { Some(n) };
        },
    },
    knob!(Crust hotspots, 0.0, 1.0, 4.0),
    knob!(Crust islands, 0.0, 1.0, 3.0),
    // Beside the Earth's 23.4 degrees; the upper end lies on its side.
    knob!(Crust axial_tilt, 0.0, 1.0, 3.85),
    knob!(Crust stiff_crust, 0.4, 1.0, 2.5),
    knob!(Crust deep_time, 0.2, 1.0, 4.0),
    // Water and ice.
    knob!(Water warmth, 0.0, 1.0, 2.0),
    knob!(Water rain, 0.2, 1.0, 3.0),
    knob!(Water sky_squeeze, 0.0, 1.0, 3.0),
    knob!(Water wear, 0.1, 1.0, 5.0),
    knob!(Water young_ranges, 0.3, 1.0, 2.5),
    knob!(Water river_load, 0.0, 1.0, 3.0),
    knob!(Water wandering_rivers, 0.0, 1.0, 3.0),
    knob!(Water ice_ages, 0.0, 1.0, 2.5),
    knob!(Water sea_fall_m, 0.0, 120.0, 400.0),
    knob!(whole Water ice_cycles, 0.0, 4.0, 8.0),
    // In the ground.
    knob!(Ground coal, 0.0, 1.0, 20.0),
    knob!(Ground ore, 0.0, 1.0, 20.0),
    knob!(Ground oil, 0.0, 1.0, 20.0),
];

/// Every knob at its usual.
pub(crate) fn usual() -> Settings {
    let mut s = Settings {
        seed: 1,
        radius_km: 0.0,
        spacing_km: 0.0,
        land: 0.0,
        continents: 0.0,
        plates: 0,
        plate_speed: 0.0,
        ages: 0,
        supercontinents: None,
        hotspots: 0.0,
        islands: 0.0,
        axial_tilt: 0.0,
        stiff_crust: 0.0,
        deep_time: 0.0,
        warmth: 0.0,
        rain: 0.0,
        sky_squeeze: 0.0,
        wear: 0.0,
        young_ranges: 0.0,
        river_load: 0.0,
        wandering_rivers: 0.0,
        ice_ages: 0.0,
        sea_fall_m: 0.0,
        ice_cycles: 0,
        coal: 0.0,
        ore: 0.0,
        oil: 0.0,
    };
    for k in &KNOBS {
        (k.set)(&mut s, k.usual);
    }
    s
}

/// The same settings with every value between its ends, whoever wrote them. Everything
/// behind the door works on settings that have been through here.
pub(crate) fn sound(s: &Settings) -> Settings {
    let mut out = s.clone();
    for k in &KNOBS {
        (k.set)(&mut out, (k.get)(s));
    }
    out
}

/// Do two sets of settings differ in anything of this group? The planet's number counts
/// with the crust, because everything follows from it.
pub(crate) fn differ(a: &Settings, b: &Settings, group: Group) -> bool {
    (group == Group::Crust && a.seed != b.seed)
        || KNOBS.iter().any(|k| k.group == group && (k.get)(a) != (k.get)(b))
}
