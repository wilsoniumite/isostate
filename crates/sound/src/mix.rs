//! How loud each bed is, from what is in view.
//!
//! Loudness follows the root of a share, because twice as many birds are not twice as
//! loud. The height of the camera then carries some things away and brings others near:
//! from the street one hears voices and birds, from above the wind and the sea.

use base::GoodId;
use scene::Heard;
use std::collections::BTreeMap;

/// A bed that is always the same sound.
struct Bed {
    name: &'static str,
    /// How loud down in the street and with the whole region in view.
    near: f32,
    far: f32,
    much: fn(&Heard) -> f32,
}

static BEDS: [Bed; 14] = [
    Bed { name: "nature/wind", near: 0.35, far: 0.9, much: |h| 0.25 + 0.75 * h.wind },
    Bed { name: "nature/wind_in_trees", near: 0.8, far: 0.1, much: |h| h.woods * (0.3 + 0.7 * h.wind) },
    Bed { name: "nature/birds_in_spring", near: 0.8, far: 0.0, much: |h| land(h) * dry(h) * around(h.season, 0.36, 0.16) },
    Bed { name: "nature/birds_in_summer", near: 0.5, far: 0.0, much: |h| land(h) * dry(h) * around(h.season, 0.56, 0.14) },
    Bed { name: "nature/birds_in_winter", near: 0.35, far: 0.0, much: |h| land(h) * dry(h) * around(h.season, 0.98, 0.2) },
    Bed { name: "nature/crickets", near: 0.5, far: 0.0, much: |h| h.fields * dry(h) * around(h.season, 0.62, 0.09) },
    Bed { name: "nature/farmyard", near: 0.35, far: 0.0, much: |h| h.fields * h.fields },
    Bed { name: "nature/sea", near: 0.9, far: 0.45, much: |h| h.sea * (0.5 + 0.5 * h.wind) },
    Bed { name: "nature/river", near: 0.8, far: 0.0, much: |h| h.river },
    Bed { name: "nature/rain", near: 0.9, far: 0.25, much: |h| h.rain },
    Bed { name: "town/harbour", near: 0.7, far: 0.05, much: |h| h.harbour },
    Bed { name: "town/railway", near: 0.4, far: 0.03, much: |h| h.trains },
    Bed { name: "town/building", near: 0.4, far: 0.0, much: |h| h.building },
    Bed { name: "town/smoke_and_steam", near: 0.3, far: 0.1, much: |h| works(h) * between(h.year, 1790, 1830) * (1.0 - between(h.year, 1940, 1975)) },
];

/// The sound of a street through the ages, each with the year from which it is all there
/// is to hear; the years before that it shares with the one before. The scene tells how
/// late it is and no more, so the ages go by the calendar. What a town really has on its
/// streets is seen; this is only its murmur.
static AGES: [(&str, i32); 5] = [
    // Voices, handcarts, a dog, a church clock.
    ("town/voices_and_hooves", 1700),
    // Iron tyres on stone, many feet, barrows.
    ("town/wheels_on_stone", 1840),
    // Trams, horns, motors that cough.
    ("town/trams_and_motors", 1930),
    ("town/traffic", 1975),
    // Tyres and little else.
    ("town/quiet_traffic", 2040),
];

/// Nothing here is said to be this loud by anybody; a town is heard from further than a
/// single works, and works from further than voices.
const TOWN: [f32; 2] = [0.75, 0.15];
const WORKS: [f32; 2] = [0.75, 0.06];
/// Works whose goods nobody has given a sound.
const ANY_WORKS: &str = "works/any";

/// Every bed that is to be heard and how loud, 0 to 1.
pub(crate) fn beds(h: &Heard, trades: &BTreeMap<GoodId, String>) -> BTreeMap<String, f32> {
    let mut out = BTreeMap::new();
    let high = h.height.clamp(0.0, 1.0);
    for bed in &BEDS {
        let level = loud((bed.much)(h)) * by_height(high, bed.near, bed.far);
        out.insert(bed.name.to_string(), level);
    }
    let town = loud(h.town) * by_height(high, TOWN[0], TOWN[1]);
    for (i, (name, _)) in AGES.iter().enumerate() {
        out.insert(name.to_string(), town * loud(of_age(i, h.year)));
    }
    // Several works of one trade are one sound, louder.
    let mut by_trade: BTreeMap<&str, f32> = BTreeMap::new();
    for (good, much) in &h.works {
        *by_trade.entry(trades.get(good).map_or("", String::as_str)).or_default() += much.max(0.0);
    }
    for (trade, much) in by_trade {
        let name = if trade.is_empty() { ANY_WORKS.to_string() } else { format!("works/{trade}") };
        out.insert(name, loud(much) * by_height(high, WORKS[0], WORKS[1]));
    }
    // A crowd of beds is not louder than one: the ear picks, and the loudspeaker does not
    // rattle.
    let all: f32 = out.values().map(|l| l * l).sum::<f32>().sqrt();
    if all > 1.0 { out.values_mut().for_each(|l| *l /= all); }
    out
}

pub(crate) fn names() -> Vec<String> {
    let mut all: Vec<String> = BEDS.iter().map(|b| b.name.to_string()).chain(AGES.iter().map(|a| a.0.to_string())).collect();
    all.push(ANY_WORKS.to_string());
    all
}

/// How much of an age is in the air, all ages together being 1.
fn of_age(i: usize, year: i32) -> f32 {
    // Each age comes in over the forty years before it is complete.
    let come = |i: usize| AGES.get(i).map_or(0.0, |a| between(year, a.1 - 40, a.1));
    let own = if i == 0 { 1.0 } else { come(i) };
    own * (1.0 - come(i + 1))
}

fn land(h: &Heard) -> f32 { (h.woods + 0.5 * h.fields).min(1.0) }
fn works(h: &Heard) -> f32 { h.works.iter().map(|w| w.1.max(0.0)).sum::<f32>().min(1.0) }
/// Birds and crickets fall silent in the rain.
fn dry(h: &Heard) -> f32 { 1.0 - h.rain.clamp(0.0, 1.0) }

fn loud(share: f32) -> f32 { share.clamp(0.0, 1.0).sqrt() }

/// What is near is lost quickly as one rises: from the usual height, some two kilometres
/// off, two thirds of it are gone.
fn by_height(high: f32, near: f32, far: f32) -> f32 { near + (far - near) * high.sqrt() }

/// 0 before the first year, 1 after the second.
pub(crate) fn between(year: i32, from: i32, to: i32) -> f32 { ((year - from) as f32 / (to - from).max(1) as f32).clamp(0.0, 1.0) }

/// A bell round a time of the year, which itself goes round. Both are shares of a year.
pub(crate) fn around(season: f32, peak: f32, wide: f32) -> f32 {
    let off = (season - peak).rem_euclid(1.0);
    let off = off.min(1.0 - off) / wide;
    (-off * off).exp()
}
