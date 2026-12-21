//! The island's settings (docs/rules/land.md, "The island's
//! settings"): its land, its riches and its people at the start, a short list
//! of dials said one way everywhere.
//!
//! Until 27 November 2026 an island was its number and nothing else: the land's
//! numbers were in the rules, where `--set land.rain=600` reached them for those
//! who knew the name, and a game had no argument for them and its save did not
//! remember them. These are the few that are safe to turn and worth turning,
//! each with a range every island 1 to 8 finishes a run at both ends of. Each is
//! a field of the parameters (`Params`) and nothing else, so there is one truth:
//! [`Island::set`] writes them there and [`Island::read`] reads them back.
//!
//! They are said `NAME=VALUE`, several with commas between them, in the same
//! words everywhere:
//!
//! - `isostate-core run --island rain=1.5,ore=2`;
//! - `isostate-core sweep --island ...` for every run, and `--set
//!   island.rain=0.5,1,1.5` to sweep one;
//! - `isostate-viewer --island ...` for a new game;
//! - the record's header, `meta.island`, and a saved game's `island`, each an
//!   object of the settings that are not as the island comes and written only
//!   when there is one, so that a run or a save at the defaults is the file it
//!   was.
//!
//! The start itself (settled or landfall) is the eleventh choice of the list
//! and keeps its own words (`--start landfall`, `--landfall`, a save's
//! `"landfall": true`), which came first.
//!
//! ONE LAND (0.3.0). The game's land is a piece of a globe, and nothing said
//! here chooses another: `globe=0` and `globe=1` are no longer words, and the
//! planet's knobs (`isostate_globe::KNOBS`) are the land's dials. The four
//! settings of the island maker's own land (`hills`, the island's `rain` and
//! `wander`, `lakes`) went with it on 17 December 2026: a save that names one
//! still reads (`Island::old`), and a record or a save that says `"globe":
//! false` stood on that island, which no game opens now.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::params::Params;

/// Which part of the island a setting is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The land itself: the planet's knobs and its rivers, which the start
    /// page lays in this group (none of `SETTINGS` since the island maker's
    /// own four went with it).
    Land,
    /// What is dug and cut.
    Riches,
    /// The people of 1750 and their towns.
    People,
}

/// One setting, as the command line, the record, a save and the start page say it.
#[derive(Clone, Copy, Debug)]
pub struct Setting {
    /// Its name, as `--island NAME=VALUE` takes it.
    pub name: &'static str,
    pub part: Part,
    /// Its term in the glossary (data/words.toml), by its key; empty where it has none yet.
    pub term: &'static str,
    /// What its number counts.
    pub unit: &'static str,
    /// As the island comes (on the settled island; see `default_of` for people).
    pub default: f64,
    /// The least and the most it may be set to, both tried on islands 1 to 8.
    pub least: f64,
    pub most: f64,
    /// What it does, in a sentence.
    pub does: &'static str,
}

/// The settings, in the order they are written. The ranges are those every
/// island 1 to 8 finished a run to 1900 at both ends of, on the start the
/// setting applies to (docs/rules/land.md, "The island's settings").
/// The map's area over the 84 by 120 cells the settled start's people and
/// towns were set on (`globeland::AREA_OVER_OLD`).
const F: f64 = crate::globeland::AREA_OVER_OLD;

pub const SETTINGS: [Setting; 8] = [
    Setting { name: "coal", part: Part::Riches, term: "coal", unit: "times", default: 1.0, least: 0.25, most: 2.5, does: "How rich the coalfields are, and how far they reach (land.riches.coal)." },
    Setting { name: "ore", part: Part::Riches, term: "ore", unit: "times", default: 1.0, least: 0.25, most: 2.5, does: "How rich the ore bodies are, and how far they reach (land.riches.ore)." },
    Setting { name: "stone", part: Part::Riches, term: "stone", unit: "times", default: 1.0, least: 0.25, most: 2.5, does: "How much stone lies near the surface (land.riches.stone)." },
    Setting { name: "clay", part: Part::Riches, term: "clay", unit: "times", default: 1.0, least: 0.25, most: 2.5, does: "How much clay lies in the vales (land.riches.clay)." },
    Setting { name: "woods", part: Part::Riches, term: "woodland", unit: "times", default: 1.0, least: 0.25, most: 2.0, does: "How thick the woods would grow if left (land.riches.woods); every field stays at most full." },
    Setting { name: "people", part: Part::People, term: "", unit: "people", default: 135_000.0 * F, least: 30_000.0 * F, most: 540_000.0 * F, does: "The people of 1750 (pop0 on the settled island, start.people at landfall), shared among the first towns by the corn land round each." },
    Setting { name: "towns", part: Part::People, term: "market_town", unit: "towns", default: 6.0 * F, least: 1.0, most: 12.0 * F, does: "The first towns of the settled island (n_towns); more than six to a map of 84 by 120 cells stand closer than 17 cells. Landfall has one." },
    // the half start's old country: as full as England in 1751, half that, or a fifth, today's before
    // 21 December 2026 (docs/rules/landfall.md, "Half settled")
    Setting { name: "density", part: Part::People, term: "", unit: "a km2", default: crate::landfall::ENGLAND_1751, least: crate::landfall::ENGLAND_1751 / 5.0, most: crate::landfall::ENGLAND_1751, does: "The half start's old country's people in 1750, a km2 of its open land (start.density): England's of 1751, about 45, as it comes." },
];


/// The people at landfall: as the start comes, and the range tried.
pub const LANDFALL_PEOPLE: (f64, f64, f64) = (5_000.0, 2_000.0, 20_000.0);

/// The settings an island is made with, each None where it is as the island
/// comes. Written to a record or a save with only those that are not None.
///
/// The land is a piece of a globe (globeland.rs, docs/rules/land.md): the
/// planet is made from the island's number, and the globe's knobs
/// (`isostate_globe::KNOBS`, by key) are said here, `rain=1.5,land=0.4`. A
/// knob's key is the knob, where an island's setting has the same name
/// (`rain`, `wander`, `coal`); the island maker's hills, rain, meanders and
/// lakes do nothing there and are refused.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Island {
    /// The island maker's own four, gone with it on 17 December 2026: read
    /// from a save that names them (`old`), which stood on its land, and
    /// never set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hills: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rain: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wander: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lakes: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coal: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ore: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stone: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clay: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub woods: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub people: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub towns: Option<f64>,
    /// The half start's old country's people a km² (`start.density`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub density: Option<f64>,
    /// Not a setting: what a record or a save says of its land. None on a
    /// piece of a globe, the game's one land; `Some(false)` in a record or a
    /// save of the island maker's land, which an earlier version wrote, and
    /// no game opens such a save now. Nothing can ask for
    /// it: `parse` has no such word and `set` lays no land. (A record written
    /// between stages 5b and 5c2 of the globe says `"globe": true`.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub globe: Option<bool>,
    /// The globe's knobs turned, by key, each its value.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub knobs: BTreeMap<String, f64>,
    /// Where the region lies on the planet, its middle's latitude and
    /// longitude in degrees north and east (`lat=30,lon=-45`), both or
    /// neither; neither, where the game puts it (`GlobeParams::lat`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lon: Option<f64>,
    /// Not a setting since 19 December 2026: every river runs on the course
    /// the planet's water wore (`LandParams::game`, `land.wander` 0), and the
    /// start page's choice of the core's own bends is gone. Until then
    /// `true_rivers=1` asked for that, and a save or a command line of then may
    /// still say it: the struct refuses a key it does not know
    /// (`deny_unknown_fields`) and `parse` a word it does not know, so the
    /// field and the word are kept, read and doing nothing. (A game saved
    /// before then without it keeps its bends: they are in its own rules,
    /// `land.wander` 1.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub true_rivers: Option<bool>,
}

/// The names the region's place is given by, on the planet: its middle's
/// latitude and longitude, degrees north and east.
pub const PLACE: [&str; 2] = ["lat", "lon"];

/// The word a command line of before 19 December 2026 asked for the rivers as the planet ran
/// them by, which every game has now: read, and doing nothing (`Island::true_rivers`).
pub const TRUE_RIVERS: &str = "true_rivers";

/// The setting by its name.
pub fn setting(name: &str) -> Option<(usize, &'static Setting)> {
    SETTINGS.iter().enumerate().find(|(_, s)| s.name == name)
}

/// The names a game can be given, for a sentence that lists them: the
/// riches and the people.
pub fn names() -> String {
    SETTINGS.iter().map(|s| s.name).collect::<Vec<_>>().join(", ")
}

/// What is said to one who asks for another land: there is one.
pub const ONE_LAND: &str = "the land is a piece of a globe, the only land this version makes";

/// Whether `P`'s land is the game's, a piece of a planet made from its seed.
/// The commands that play the game from the terminal (`run`) ask it of the
/// parameters they have put together, so that a parameters file cannot lay
/// the tests' frozen land under a run by a field's name.
pub fn one_land(P: &Params) -> Result<(), String> {
    match &P.land.globe.frozen {
        None => Ok(()),
        Some(_) => Err(format!("land.globe.frozen is the tests' land: {ONE_LAND}")),
    }
}

fn s_least_density() -> f64 {
    crate::landfall::ENGLAND_1751 / 5.0
}

/// A setting's value as the island comes, on this start.
pub fn default_of(i: usize, landfall: bool) -> f64 {
    if SETTINGS[i].name == "people" && landfall { LANDFALL_PEOPLE.0 } else { SETTINGS[i].default }
}

/// The least and the most a setting may be, on this start.
pub fn range_of(i: usize, landfall: bool) -> (f64, f64) {
    if SETTINGS[i].name == "people" && landfall { (LANDFALL_PEOPLE.1, LANDFALL_PEOPLE.2) } else { (SETTINGS[i].least, SETTINGS[i].most) }
}

impl Island {
    /// Every setting as the island comes.
    pub fn plain(&self) -> bool {
        *self == Island::default()
    }

    /// Whether these are a land that is a piece of a globe: every game's.
    /// False only in a save of an earlier version that stood on the island
    /// maker's land.
    pub fn on_globe(&self) -> bool {
        self.globe != Some(false) && self.old().is_none()
    }

    /// The first of the island maker's own settings these name, if any: a
    /// save of its land, which an earlier version wrote.
    pub fn old(&self) -> Option<&'static str> {
        [("hills", self.hills), ("rain", self.rain), ("wander", self.wander), ("lakes", self.lakes)].into_iter().find_map(|(n, v)| v.map(|_| n))
    }

    /// The `i`-th setting of `SETTINGS`.
    pub fn get(&self, i: usize) -> Option<f64> {
        *self.slot_ref(i)
    }

    fn slot_ref(&self, i: usize) -> &Option<f64> {
        match i {
            0 => &self.coal,
            1 => &self.ore,
            2 => &self.stone,
            3 => &self.clay,
            4 => &self.woods,
            5 => &self.people,
            6 => &self.towns,
            _ => &self.density,
        }
    }

    /// The `i`-th setting, to be set.
    pub fn slot(&mut self, i: usize) -> &mut Option<f64> {
        match i {
            0 => &mut self.coal,
            1 => &mut self.ore,
            2 => &mut self.stone,
            3 => &mut self.clay,
            4 => &mut self.woods,
            5 => &mut self.people,
            6 => &mut self.towns,
            _ => &mut self.density,
        }
    }

    /// `rain=1.5,ore=2`, as the command line takes it: the globe's knobs by
    /// their keys and names from `SETTINGS`, each once, each a number. The
    /// ranges are checked when the settings are laid on the rules (`set`),
    /// which know the start and the land.
    pub fn parse(text: &str) -> Result<Island, String> {
        let mut out = Island::default();
        for pair in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let Some((name, value)) = pair.split_once('=') else {
                return Err(format!("--island {text}: write each setting as NAME=VALUE, with commas between them (the globe's knobs {}, and {})", crate::globeland::knob_names(), names()));
            };
            let (name, value) = (name.trim(), value.trim());
            // the land is not a setting: there is one (`globe=0` and `globe=1` were words until 0.3.0)
            if name == "globe" {
                return Err(format!("--island: globe is not a setting: {ONE_LAND}"));
            }
            if setting(name).is_none() && isostate_globe::knobs::knob(name).is_none() && !PLACE.contains(&name) && name != TRUE_RIVERS {
                return Err(format!("--island: there is no setting called {name:?}; the settings are the globe's knobs {}, the region's place lat and lon, and {}", crate::globeland::knob_names(), names()));
            }
            let v: f64 = value.parse().ok().filter(|v: &f64| v.is_finite()).ok_or_else(|| format!("--island {name}={value}: {value} is not a number"))?;
            // the rivers as the planet ran them, which every game has now: a word of an older line,
            // read and doing nothing
            if name == TRUE_RIVERS {
                continue;
            }
            // where the region lies: its middle's latitude and longitude, degrees
            if PLACE.contains(&name) {
                let slot = if name == "lat" { &mut out.lat } else { &mut out.lon };
                if slot.replace(v).is_some() {
                    return Err(format!("--island: {name} is given twice"));
                }
                continue;
            }
            // a name the globe's knobs and the island's settings share (`rain`, `wander`, `coal`) is the knob
            if isostate_globe::knobs::knob(name).is_some() {
                if out.knobs.insert(name.to_string(), v).is_some() {
                    return Err(format!("--island: {name} is given twice"));
                }
                continue;
            }
            let Some((i, _)) = setting(name) else { unreachable!() };
            if out.get(i).is_some() {
                return Err(format!("--island: {name} is given twice"));
            }
            *out.slot(i) = Some(v);
        }
        Ok(out)
    }

    /// These settings with `over`'s laid on them: a setting `over` gives wins.
    pub fn and(mut self, over: &Island) -> Island {
        for i in 0..SETTINGS.len() {
            if let Some(v) = over.get(i) {
                *self.slot(i) = Some(v);
            }
        }
        if over.globe.is_some() {
            self.globe = over.globe;
        }
        for (k, &v) in &over.knobs {
            self.knobs.insert(k.clone(), v);
        }
        if over.lat.is_some() {
            self.lat = over.lat;
        }
        if over.lon.is_some() {
            self.lon = over.lon;
        }
        self
    }

    /// The settings as the command line says them: `rain=1.5,ore=2`, the
    /// globe's knobs first in their own order, then in the order of
    /// `SETTINGS`; empty when every one is as the island comes. (Which land
    /// it is, is not a setting and is not said.)
    pub fn words(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        out.extend(isostate_globe::KNOBS.iter().filter_map(|k| self.knobs.get(k.key).map(|v| format!("{}={v}", k.key))));
        out.extend([("lat", self.lat), ("lon", self.lon)].into_iter().filter_map(|(n, v)| v.map(|v| format!("{n}={v}"))));
        out.extend((0..SETTINGS.len()).filter_map(|i| self.get(i).map(|v| format!("{}={v}", SETTINGS[i].name))));
        out.join(",")
    }

    /// The settings `P` is made with, each None where it is as the island
    /// comes on `P`'s start: the globe's knobs and place, the rivers, the
    /// riches, the people, and the towns only on the settled island, since
    /// landfall has one.
    pub fn read(P: &Params) -> Island {
        let landfall = P.start.landfall;
        let half = P.start.half && !landfall;
        let mut out = Island::default();
        out.knobs = P.land.globe.knobs.clone();
        (out.lat, out.lon) = (P.land.globe.lat, P.land.globe.lon);
        for (i, s) in SETTINGS.iter().enumerate() {
            let v = match s.name {
                "coal" => P.land.riches.coal,
                "ore" => P.land.riches.ore,
                "stone" => P.land.riches.stone,
                "clay" => P.land.riches.clay,
                "woods" => P.land.riches.woods,
                // the half start's people are its density's, since 21 December 2026
                "people" if half && P.start.density > 0.0 => continue,
                "people" => crate::landfall::people(P),
                "towns" if landfall => continue,
                // the half start's alone; nothing said where a game saved before 21 December 2026 has none
                "density" if !half || P.start.density <= 0.0 => continue,
                "density" => P.start.density,
                _ => P.n_towns as f64,
            };
            if v != default_of(i, landfall) {
                *out.slot(i) = Some(v);
            }
        }
        out
    }

    /// Whether these settings can be laid on `P`: each inside its range on
    /// `P`'s start, the towns a whole number and on the settled island, and
    /// the planet's knobs and place only where the land is made from its
    /// planet (not on the tests' frozen land). Said in a sentence that names
    /// the setting. The land itself is not theirs to choose: settings read
    /// from another land are refused.
    pub fn check(&self, P: &Params) -> Result<(), String> {
        let landfall = P.start.landfall;
        if self.globe == Some(false) {
            return Err(format!("the region's globe: {ONE_LAND}"));
        }
        if let Some(name) = self.old() {
            return Err(format!("the region's {name}: a setting of the island maker's land, which this version no longer makes; the globe's knobs are {}", crate::globeland::knob_names()));
        }
        let frozen = P.land.globe.frozen.is_some();
        for (key, &v) in &self.knobs {
            let Some(k) = isostate_globe::knobs::knob(key) else {
                return Err(format!("the globe has no knob called {key:?}; its knobs are {}", crate::globeland::knob_names()));
            };
            if frozen {
                return Err(format!("the globe's {key}: a knob of the globe's, and this land is the tests' frozen land"));
            }
            if !(k.low..=k.high).contains(&v) {
                return Err(format!("the globe's {key}: {v} is outside its range, {} to {} {}", k.low, k.high, k.unit));
            }
        }
        if self.lat.is_some() || self.lon.is_some() {
            if frozen {
                return Err("the region's lat and lon: a place on the globe's planet, and this land is the tests' frozen land".to_string());
            }
            crate::globeland::check_at(self.lat.or(P.land.globe.lat), self.lon.or(P.land.globe.lon))?;
        }
        for (i, s) in SETTINGS.iter().enumerate() {
            let Some(v) = self.get(i) else { continue };
            let (least, most) = range_of(i, landfall);
            if !(least..=most).contains(&v) {
                let start = if s.name == "people" { if landfall { " at landfall" } else { " at the settled start" } } else { "" };
                return Err(format!("the region's {}: {v} is outside its range{start}, {least} to {most} {}", s.name, s.unit));
            }
            let half = P.start.half && !landfall;
            if s.name == "density" && !half {
                return Err("the region's density: the people a km2 of the half start's old country; the settled start and landfall take their people (people=)".to_string());
            }
            if s.name == "people" && half && v != default_of(i, false) && self.density.is_some() {
                return Err(format!("the region's people and density: the half start's people are its old country's density (density=, {:.0} to {:.0} a km2); people= is the rule before 21 December 2026, which a game saved then reads back as", s_least_density(), crate::landfall::ENGLAND_1751));
            }
            if s.name == "towns" {
                if v.fract() != 0.0 {
                    return Err(format!("the region's towns: {v} is not a whole number of towns"));
                }
                if landfall {
                    return Err("the region's towns: landfall begins with one town, so the number of first towns is the settled start's".to_string());
                }
            }
        }
        Ok(())
    }

    /// Lay these settings on `P`, a start already made (the rules, and the
    /// start laid on them), and say the settings `P` then has (`read`): a
    /// setting asked for as the island comes is None. Refused, with `P` left as
    /// it was, where `check` refuses. The land `P` stands on is left as it is:
    /// no setting lays another.
    pub fn set(&self, P: &mut Params) -> Result<Island, String> {
        self.check(P)?;
        let this = self;
        for (key, &v) in &this.knobs {
            let k = isostate_globe::knobs::knob(key).expect("checked");
            if v == k.default {
                P.land.globe.knobs.remove(key);
            } else {
                P.land.globe.knobs.insert(key.clone(), v);
            }
        }
        if this.lat.is_some() {
            P.land.globe.lat = this.lat;
        }
        if this.lon.is_some() {
            P.land.globe.lon = this.lon;
        }
        for (i, s) in SETTINGS.iter().enumerate() {
            let Some(v) = this.get(i) else { continue };
            match s.name {
                "coal" => P.land.riches.coal = v,
                "ore" => P.land.riches.ore = v,
                "stone" => P.land.riches.stone = v,
                "clay" => P.land.riches.clay = v,
                "woods" => P.land.riches.woods = v,
                "people" if P.start.landfall => P.start.people = v,
                // on the half start a number of people is the rule before 21 December 2026, the kept
                // towns' share of pop0, as a game saved then reads back (`Island::read`)
                "people" if P.start.half && v != default_of(i, false) => (P.pop0, P.start.density) = (v.round() as i64, 0.0),
                "people" => P.pop0 = v.round() as i64,
                "density" => P.start.density = v,
                _ => P.n_towns = v as usize,
            }
        }
        Ok(Island::read(P))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::default_params;

    #[test]
    fn the_island_as_it_comes_reads_as_nothing_set() {
        assert!(Island::read(&default_params()).plain());
        let mut P = default_params();
        crate::landfall::landfall(&mut P);
        assert!(Island::read(&P).plain());
        // and setting nothing changes nothing
        let mut Q = default_params();
        assert!(Island::default().set(&mut Q).unwrap().plain());
        assert_eq!(Q, default_params());
        // nor does setting each to its default: the globe's knobs and what the island shares with it
        let all = Island::parse("radius=350,land=0.3,rain=1,wander=1,coal=1,ore=1,stone=1,clay=1,woods=1,people=270000,towns=12").unwrap();
        let mut R = default_params();
        assert!(all.set(&mut R).unwrap().plain());
        assert_eq!(R, default_params());
        assert_eq!(serde_json::to_string(&R).unwrap(), serde_json::to_string(&default_params()).unwrap());
        // the tests' frozen land reads back as nothing set but its people and towns, which keep the
        // numbers they were set with on the map of 84 by 120 cells (20 December 2026)
        let island = Island::parse("ore=1,stone=1,clay=1,woods=1,people=135000,towns=6").unwrap();
        let mut S = crate::params::test_land();
        assert_eq!(island.set(&mut S).unwrap().words(), "people=135000,towns=6");
        assert_eq!(S, crate::params::test_land());
        assert_eq!(serde_json::to_string(&Island::read(&S)).unwrap(), r#"{"people":135000.0,"towns":6.0}"#);
    }

    #[test]
    fn no_setting_chooses_the_land() {
        // `globe` was a word until 0.3.0: it is refused by name, whatever it is set to
        for words in ["globe=0", "globe=1", "rain=1.5,globe=0", "globe=0,hills=1400"] {
            let e = Island::parse(words).unwrap_err();
            assert!(e.contains("globe is not a setting") && e.contains(ONE_LAND), "{words}: {e}");
        }
        // settings read from the tests' frozen island, or from a save of an earlier version, are
        // refused on the game's rules and leave them as they were
        let mut P = default_params();
        let e = Island { globe: Some(false), ..Island::default() }.set(&mut P).unwrap_err();
        assert!(e.contains(ONE_LAND), "{e}");
        assert_eq!(P, default_params());
        // the island maker's own settings, read from a save of its land, are refused too
        let e = Island { hills: Some(1400.0), ..Island::default() }.set(&mut P).unwrap_err();
        assert!(e.contains("island maker's land"), "{e}");
        assert!(Island::parse("hills=1400").unwrap_err().contains("no setting called"));
        // and the planet's knobs do nothing on the tests' frozen land, which no planet makes
        let mut S = crate::params::test_land();
        assert!(Island::parse("radius=500").unwrap().set(&mut S).unwrap_err().contains("a knob of the globe's"));
        assert_eq!(S, crate::params::test_land());
        // the words a land's settings are said in never name the land (the tests' land says its people and
        // towns, set on a map of 84 by 120 cells)
        assert_eq!(Island::read(&S).words(), "people=135000,towns=6");
        // and the names a sentence lists are those a game can be given
        assert_eq!(names(), "coal, ore, stone, clay, woods, people, towns, density");
    }

    #[test]
    fn every_river_runs_as_the_planet_ran_it_and_the_old_word_does_nothing() {
        // the game's rules lay none of the core's meanders on the planet's courses
        let P = default_params();
        assert_eq!(P.land.wander, 0.0);
        assert_eq!(P.land.meander_count(), 0);
        // the word of an older command line is read and does nothing, either way
        for words in ["true_rivers=1,ore=2", "true_rivers=0,ore=2", "ore=2,true_rivers=1,true_rivers=0"] {
            let t = Island::parse(words).unwrap();
            assert_eq!(t, Island::parse("ore=2").unwrap(), "{words}");
            let mut Q = default_params();
            t.set(&mut Q).unwrap();
            assert_eq!(Q.land.wander, 0.0);
            assert_eq!(Island::read(&Q).words(), "ore=2");
        }
        // a save that says it still opens: the key is read, and said back as it was
        let said: Island = serde_json::from_str(r#"{"true_rivers":true}"#).unwrap();
        assert_eq!(said.true_rivers, Some(true));
        // a game saved before, with the core's bends, keeps them: its rules say so, and its rules
        // as written leave out a wander of 1, which reads back as 1
        let mut old = default_params();
        old.land.wander = 1.0;
        let back: crate::params::Params = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
        assert_eq!(back.land.wander, 1.0);
        assert!(back.land.meander_count() > 0);
    }

    #[test]
    fn settings_are_said_and_read_back_the_same() {
        // on the tests' frozen land
        let s = Island::parse("stone=0.5, people=300000,towns=8").unwrap();
        let mut P = crate::params::test_land();
        let read = s.set(&mut P).unwrap();
        assert_eq!(read.words(), "stone=0.5,people=300000,towns=8");
        assert_eq!((read.globe, read.knobs.len()), (None, 0));
        assert_eq!((P.land.riches.stone, P.pop0, P.n_towns), (0.5, 300_000, 8));
        assert_eq!(Island::read(&P), read);
        // in JSON, only what is set
        assert_eq!(serde_json::to_string(&Island { stone: Some(0.5), ..Island::default() }).unwrap(), r#"{"stone":0.5}"#);
        // on the globe the shared names are its knobs
        let g = Island::parse("rain=1.5,land=0.4,ore=2,people=300000").unwrap();
        assert_eq!(g.words(), "land=0.4,rain=1.5,ore=2,people=300000");
        let mut G = default_params();
        assert_eq!(g.set(&mut G).unwrap(), g);
        assert_eq!((G.land.globe.knobs.get("rain"), G.land.riches.ore, G.W, G.H), (Some(&1.5), 2.0, crate::globeland::GLOBE_W, crate::globeland::GLOBE_H));
        assert_eq!(Island::parse(&g.words()).unwrap(), g);
        // landfall's people are its own
        let mut L = default_params();
        crate::landfall::landfall(&mut L);
        let l = Island::parse("people=8000").unwrap();
        assert_eq!(l.set(&mut L).unwrap(), l);
        assert_eq!((L.start.people, L.pop0), (8000.0, 270_000));
    }

    #[test]
    fn settings_out_of_reach_are_refused_in_words() {
        assert!(Island::parse("hils=3").unwrap_err().contains("no setting called \"hils\""));
        assert!(Island::parse("rain=wet").unwrap_err().contains("not a number"));
        assert!(Island::parse("rain=600,rain=700").unwrap_err().contains("given twice"));
        let mut P = default_params();
        assert!(Island::parse("rain=100").unwrap().set(&mut P).unwrap_err().contains("outside its range"));
        assert!(Island::parse("rain=1").unwrap().set(&mut crate::params::test_land()).unwrap_err().contains("a knob of the globe's"));
        assert!(Island::parse("towns=6.5").unwrap().set(&mut P).unwrap_err().contains("whole number"));
        assert_eq!(P, default_params());
        let mut L = default_params();
        crate::landfall::landfall(&mut L);
        assert!(Island::parse("towns=3").unwrap().set(&mut L).unwrap_err().contains("landfall begins with one town"));
        assert!(Island::parse("people=135000").unwrap().set(&mut L).unwrap_err().contains("at landfall"));
    }
}
