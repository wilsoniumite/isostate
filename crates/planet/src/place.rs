//! Places on the ball: how they are named, how far apart they are, and what one of them
//! is like when somebody points at it.
//!
//! The axis of the planet runs through the third number of a [`Way`]; the first points
//! to where the equator meets longitude nought.

use crate::{Bed, Climate, LatLon, Net, Place, Planet, Water, Way};
use base::*;

pub(crate) type V3 = [f64; 3];

#[inline]
pub(crate) fn v3(way: Way) -> V3 {
    [way.0[0] as f64, way.0[1] as f64, way.0[2] as f64]
}

#[inline]
pub(crate) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The two directions along the ground at a place: towards the east and the north. At a
/// pole, where neither means anything, any two that stand square.
#[inline]
pub(crate) fn east_north(at: V3) -> (V3, V3) {
    let r = maths::hypot(at[0], at[1]);
    let east = if r > 1e-9 { [-at[1] / r, at[0] / r, 0.0] } else { [0.0, 1.0, 0.0] };
    let north = [
        at[1] * east[2] - at[2] * east[1],
        at[2] * east[0] - at[0] * east[2],
        at[0] * east[1] - at[1] * east[0],
    ];
    (east, north)
}

/// Kilometres between two points of a net. They are neighbours or nearly so, and over
/// such a stretch the ball is flat.
#[inline]
pub(crate) fn far_km(net: &Net, radius_km: f64, a: usize, b: usize) -> f64 {
    let (p, q) = (net.points[a].0, net.points[b].0);
    let d = [p[0] as f64 - q[0] as f64, p[1] as f64 - q[1] as f64, p[2] as f64 - q[2] as f64];
    // Two points never lie on one another; the floor keeps a broken net from dividing by it.
    (radius_km * maths::sqrt(dot(d, d))).max(1e-3)
}

pub(crate) fn way(at: LatLon) -> Way {
    let (lat, lon) = (at.lat.to_radians(), at.lon.to_radians());
    let c = maths::cos(lat);
    Way([(c * maths::cos(lon)) as f32, (c * maths::sin(lon)) as f32, maths::sin(lat) as f32])
}

pub(crate) fn lat_lon(way: Way) -> LatLon {
    let [x, y, z] = v3(way);
    LatLon {
        lat: maths::atan2(z, maths::hypot(x, y)).to_degrees(),
        lon: maths::atan2(y, x).to_degrees(),
    }
}

/// What a click on the planet tells.
pub(crate) fn place(planet: &Planet, at: LatLon) -> Place {
    if planet.net.is_empty() {
        return Place {
            at,
            height_m: 0.0,
            rock: RockId(0),
            warmth: [0.0; 12],
            rain_mm: [0.0; 12],
            climate: Climate::Ice,
            water: Water::Dry,
            flow: 0.0,
            layers: Vec::new(),
            beds: Vec::new(),
        };
    }
    let to = way(at);
    let p = planet.net.nearest(to);
    let skin = &planet.skin;
    let warmth = warmth_of(planet, p);
    let rain_mm = rain_of(planet, p);
    let layers = if planet.old_net.is_empty() {
        Vec::new()
    } else {
        planet.layers.get(planet.old_net.nearest(to)).cloned().unwrap_or_default()
    };
    Place {
        at,
        height_m: skin.height[p],
        rock: skin.rock[p],
        climate: climate(&warmth, &rain_mm),
        warmth,
        rain_mm,
        water: skin.water[p],
        flow: skin.flow[p],
        layers,
        beds: planet.beds.iter().filter(|(_, b)| lies_under(b, to)).map(|(id, _)| id).collect(),
    }
}

/// The twelve months of a point, out of the small numbers they are kept in.
pub(crate) fn warmth_of(planet: &Planet, p: usize) -> [f32; 12] {
    planet.skin.warmth[p].map(|c| c as f32)
}

pub(crate) fn rain_of(planet: &Planet, p: usize) -> [f32; 12] {
    planet.skin.rain[p].map(|r| r as f32 * 4.0)
}

/// Does a bed of ore lie under a place? Its outline is looked at from straight above its
/// middle, where the ball seems flat.
pub(crate) fn lies_under(bed: &Bed, at: Way) -> bool {
    let middle = v3(bed.middle);
    let (east, north) = east_north(middle);
    let flat = |w: Way| {
        let w = v3(w);
        let up = dot(w, middle);
        (up > 0.1).then(|| (dot(w, east) / up, dot(w, north) / up))
    };
    let Some((x, y)) = flat(at) else { return false };
    let mut inside = false;
    for i in 0..bed.edge.len() {
        let (Some(a), Some(b)) = (flat(bed.edge[i]), flat(bed.edge[(i + 1) % bed.edge.len()])) else {
            return false;
        };
        if (a.1 > y) != (b.1 > y) && x < a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1) {
            inside = !inside;
        }
    }
    inside
}

base::givens! { pub(crate) GIVENS:
    /// Trees need a month at least this warm; without one the land is tundra.
    TREES_ASK_C = 10.0, "°C in the warmest month", Unchecked, "Köppen 1936";
    /// Where no month is colder than this, palms grow.
    PALMS_ASK_C = 18.0, "°C in the coldest month", Unchecked, "Köppen 1936";
    /// A colder month than this keeps its snow.
    SNOW_LIES_C = -3.0, "°C in the coldest month", Unchecked, "Köppen 1936";
}

/// The name of a climate, after the rules of Köppen with fewer names. Dryness is judged
/// by warmth, because the same rain goes further where it is cool, and rain that falls in
/// the cold half of the year is lost to the sun least of all.
pub(crate) fn climate(warmth: &[f32; 12], rain_mm: &[f32; 12]) -> Climate {
    let mean = warmth.iter().map(|c| *c as f64).sum::<f64>() / 12.0;
    let warmest = warmth.iter().fold(f64::MIN, |m, c| m.max(*c as f64));
    let coldest = warmth.iter().fold(f64::MAX, |m, c| m.min(*c as f64));
    if warmest < 0.0 {
        return Climate::Ice;
    }
    if warmest < TREES_ASK_C.value {
        return Climate::Tundra;
    }
    let year: f64 = rain_mm.iter().map(|r| *r as f64).sum();
    // The warm half: April to September or the other six months, whichever is warmer.
    let april_on: f64 = warmth[3..9].iter().map(|c| *c as f64).sum();
    let summer_is_april_on = april_on * 2.0 >= mean * 12.0;
    let in_summer = |m: usize| (3..9).contains(&m) == summer_is_april_on;
    let summer: f64 = (0..12).filter(|m| in_summer(*m)).map(|m| rain_mm[m] as f64).sum();
    let share = if year > 0.0 { summer / year } else { 0.5 };
    let asks = 20.0 * mean
        + if share >= 0.7 {
            280.0
        } else if share >= 0.3 {
            140.0
        } else {
            0.0
        };
    if year < asks * 0.5 {
        return if mean >= 18.0 { Climate::HotDesert } else { Climate::ColdDesert };
    }
    if year < asks {
        return Climate::Steppe;
    }
    let driest = rain_mm.iter().fold(f64::MAX, |m, r| m.min(*r as f64));
    if coldest >= PALMS_ASK_C.value {
        return if driest >= 60.0 {
            Climate::Rainforest
        } else if driest >= 100.0 - year / 25.0 {
            Climate::Monsoon
        } else {
            Climate::Savanna
        };
    }
    let months_for_trees = warmth.iter().filter(|c| **c as f64 >= TREES_ASK_C.value).count();
    if months_for_trees < 4 {
        return Climate::NorthernForest;
    }
    let driest_summer = (0..12).filter(|m| in_summer(*m)).fold(f64::MAX, |m, i| m.min(rain_mm[i] as f64));
    let wettest_winter = (0..12).filter(|m| !in_summer(*m)).fold(0.0, |m: f64, i| m.max(rain_mm[i] as f64));
    if coldest > SNOW_LIES_C.value && driest_summer < 40.0 && driest_summer * 3.0 < wettest_winter {
        return Climate::DrySummer;
    }
    Climate::Temperate
}
