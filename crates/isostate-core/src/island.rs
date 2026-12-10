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
//! four settings of the island maker's own land (`hills`, the island's `rain`
//! and `wander`, `lakes`: `Part::Land`) are refused on the globe, where the
//! planet makes the land and its knobs (`isostate_globe::KNOBS`) are the
//! dials. Those four stay in the list for the tests' frozen island alone
//! (`params::test_island`), on which a test may still turn them; a record or
//! a save that says `"globe": false` stood on that island or was written by
//! an earlier version, and such a save is refused (`save::Save::refused`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::params::Params;

/// Which part of the island a setting is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The island maker's ground and its water: the tests' frozen island's
    /// alone (`params::test_island`), and refused on a piece of a globe.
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
pub const SETTINGS: [Setting; 11] = [
    Setting { name: "hills", part: Part::Land, term: "hills", unit: "m", default: 1000.0, least: 500.0, most: 1600.0, does: "The height the mountain belt is lifted towards, metres (land.relief)." },
    Setting { name: "rain", part: Part::Land, term: "rain", unit: "mm a year", default: 900.0, least: 450.0, most: 1800.0, does: "Rain on the windward coast at sea level, mm a year (land.rain); more falls on the hills and less in their lee." },
    Setting { name: "wander", part: Part::Land, term: "meander", unit: "times", default: 1.0, least: 0.0, most: 2.0, does: "How freely the rivers wander: the meander steps taken this many times over (land.wander); 0 leaves them where the erosion put them." },
    Setting { name: "lakes", part: Part::Land, term: "lake", unit: "times", default: 1.0, least: 0.0, most: 3.0, does: "How many lakes: the upland lakes looked for and the chance of the lowland lake, this many times over (land.lakes)." },
    Setting { name: "coal", part: Part::Riches, term: "coal", unit: "times", default: 1.0, least: 0.25, most: 2.5, does: "How rich the coalfields are, and how far they reach (land.riches.coal)." },
    Setting { name: "ore", part: Part::Riches, term: "ore", unit: "times", default: 1.0, least: 0.25, most: 2.5, does: "How rich the ore bodies are, and how far they reach (land.riches.ore)." },
    Setting { name: "stone", part: Part::Riches, term: "stone", unit: "times", default: 1.0, least: 0.25, most: 2.5, does: "How much stone lies near the surface (land.riches.stone)." },
    Setting { name: "clay", part: Part::Riches, term: "clay", unit: "times", default: 1.0, least: 0.25, most: 2.5, does: "How much clay lies in the vales (land.riches.clay)." },
    Setting { name: "woods", part: Part::Riches, term: "woodland", unit: "times", default: 1.0, least: 0.25, most: 2.0, does: "How thick the woods would grow if left (land.riches.woods); every field stays at most full." },
    Setting { name: "people", part: Part::People, term: "", unit: "people", default: 135_000.0, least: 30_000.0, most: 540_000.0, does: "The people of 1750 (pop0 on the settled island, start.people at landfall), shared among the first towns by the corn land round each." },
    Setting { name: "towns", part: Part::People, term: "market_town", unit: "towns", default: 6.0, least: 1.0, most: 12.0, does: "The first towns of the settled island (n_towns); more than six stand closer than 17 cells. Landfall has one." },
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
    /// Not a setting: what a record or a save says of its land. None on a
    /// piece of a globe, the game's one land; `Some(false)` read back from
    /// rules on the tests' frozen island (`params::test_island`), so that its
    /// record says `"globe": false`, as a save of 0.2 on the island maker's
    /// land is taken to (`save::Save::refused`). Nothing can ask for it:
    /// `parse` has no such word and `set` lays no land. (A record written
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
    /// The rivers as the planet ran them (`true_rivers=1`): on a piece of a
    /// globe, the core lays no meanders of its own on the planet's courses
    /// (`land.wander` 0, `landwater::meander`), so each river follows the
    /// course the planet's water wore, smoothed, and not the bends the core
    /// grows on it. The rivers and what stands by them are the game's, so it is
    /// a setting of the land, kept in a save. None as the game comes.
    /// If the core's meanders are one day taken out and this with them (the
    /// rivers are to be redone: docs/backlog/for-lexi.md, 8), a save that says it must still
    /// load: the struct refuses a key it does not know (`deny_unknown_fields`)
    /// and `parse` a word it does not know, so keep the field and the word,
    /// read and doing nothing, rather than removing them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub true_rivers: Option<bool>,
}

/// The names the region's place is given by, on the planet: its middle's
/// latitude and longitude, degrees north and east.
pub const PLACE: [&str; 2] = ["lat", "lon"];

/// The name the rivers as the planet ran them are asked for by (`Island::true_rivers`), 1 or 0.
pub const TRUE_RIVERS: &str = "true_rivers";

/// The setting by its name.
pub fn setting(name: &str) -> Option<(usize, &'static Setting)> {
    SETTINGS.iter().enumerate().find(|(_, s)| s.name == name)
}

/// The names a game can be given, for a sentence that lists them: the
/// riches and the people (the island maker's own four are the tests').
pub fn names() -> String {
    SETTINGS.iter().filter(|s| s.part != Part::Land).map(|s| s.name).collect::<Vec<_>>().join(", ")
}

/// What is said to one who asks for another land: there is one.
pub const ONE_LAND: &str = "the land is a piece of a globe, the only land this version makes";

/// Whether `P`'s land is the game's, a piece of a globe. The commands that
/// play the game from the terminal (`run`, `sweep`, `lab`) ask it of the
/// parameters they have put together, so that `--set` or a parameters file
/// cannot lay another land under a run by a field's name. (The core's table
/// of switches, `ablate`, whose reference is the island with no rule at all,
/// and the atlases, whose tests' small cases are 48 cells by 36, stand on the
/// tests' islands and do not ask: neither plays a game.)
pub fn one_land(P: &Params) -> Result<(), String> {
    if P.land.enabled && P.land.globe.enabled {
        Ok(())
    } else {
        Err(format!("land.enabled and land.globe.enabled stay on: {ONE_LAND}"))
    }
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
    /// False only read back from the tests' frozen island, or in a save of
    /// an earlier version that stood on the island maker's land.
    pub fn on_globe(&self) -> bool {
        self.globe != Some(false)
    }

    /// The `i`-th setting of `SETTINGS`.
    pub fn get(&self, i: usize) -> Option<f64> {
        *self.slot_ref(i)
    }

    fn slot_ref(&self, i: usize) -> &Option<f64> {
        match i {
            0 => &self.hills,
            1 => &self.rain,
            2 => &self.wander,
            3 => &self.lakes,
            4 => &self.coal,
            5 => &self.ore,
            6 => &self.stone,
            7 => &self.clay,
            8 => &self.woods,
            9 => &self.people,
            _ => &self.towns,
        }
    }

    /// The `i`-th setting, to be set.
    pub fn slot(&mut self, i: usize) -> &mut Option<f64> {
        match i {
            0 => &mut self.hills,
            1 => &mut self.rain,
            2 => &mut self.wander,
            3 => &mut self.lakes,
            4 => &mut self.coal,
            5 => &mut self.ore,
            6 => &mut self.stone,
            7 => &mut self.clay,
            8 => &mut self.woods,
            9 => &mut self.people,
            _ => &mut self.towns,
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
                return Err(format!("--island: there is no setting called {name:?}; the settings are the globe's knobs {}, the region's place lat and lon, {TRUE_RIVERS}, and {}", crate::globeland::knob_names(), names()));
            }
            let v: f64 = value.parse().ok().filter(|v: &f64| v.is_finite()).ok_or_else(|| format!("--island {name}={value}: {value} is not a number"))?;
            // the rivers as the planet ran them: 1, or 0 for the core's meanders as the game comes
            if name == TRUE_RIVERS {
                if v != 0.0 && v != 1.0 {
                    return Err(format!("--island {name}={value}: it is 1 (the rivers as the planet ran them) or 0 (with the core's meanders)"));
                }
                if out.true_rivers.replace(v == 1.0).is_some() {
                    return Err(format!("--island: {name} is given twice"));
                }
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
        if over.true_rivers.is_some() {
            self.true_rivers = over.true_rivers;
        }
        self
    }

    /// The settings as the command line says them: `rain=1.5,ore=2`, the
    /// globe's knobs first in their own order, then in the order of
    /// `SETTINGS`; empty when every one is as the island comes. (Which land
    /// it is, is not a setting and is not said: `sweep::land_word` says it.)
    pub fn words(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        out.extend(isostate_globe::KNOBS.iter().filter_map(|k| self.knobs.get(k.key).map(|v| format!("{}={v}", k.key))));
        out.extend([("lat", self.lat), ("lon", self.lon)].into_iter().filter_map(|(n, v)| v.map(|v| format!("{n}={v}"))));
        out.extend(self.true_rivers.map(|t| format!("{TRUE_RIVERS}={}", t as u8)));
        out.extend((0..SETTINGS.len()).filter_map(|i| self.get(i).map(|v| format!("{}={v}", SETTINGS[i].name))));
        out.join(",")
    }

    /// The settings `P` is made with, each None where it is as the island
    /// comes on `P`'s start. The land's and the riches' settings are read only
    /// where the land's rule is on, which alone they act on; the towns only
    /// on the settled island, since landfall has one. On the tests' frozen
    /// island it says so (`globe: Some(false)`).
    pub fn read(P: &Params) -> Island {
        let landfall = P.start.landfall;
        let mut out = Island::default();
        let globe = P.land.enabled && P.land.globe.enabled;
        if globe {
            out.knobs = P.land.globe.knobs.clone();
            (out.lat, out.lon) = (P.land.globe.lat, P.land.globe.lon);
            // (on the globe the core's meanders are this setting's alone: none is the rivers as the planet ran them)
            out.true_rivers = (P.land.wander == 0.0).then_some(true);
        } else if P.land.enabled {
            // the tests' frozen island (the tests' old island says nothing: a save's `land` line says it)
            out.globe = Some(false);
        }
        for (i, s) in SETTINGS.iter().enumerate() {
            let v = match s.name {
                _ if s.part != Part::People && !P.land.enabled => continue,
                "wander" if globe => continue,
                "hills" => P.land.relief,
                "rain" => P.land.rain,
                "wander" => P.land.wander,
                "lakes" => P.land.lakes,
                "coal" => P.land.riches.coal,
                "ore" => P.land.riches.ore,
                "stone" => P.land.riches.stone,
                "clay" => P.land.riches.clay,
                "woods" => P.land.riches.woods,
                "people" => crate::landfall::people(P),
                "towns" if landfall => continue,
                _ => P.n_towns as f64,
            };
            if v != default_of(i, landfall) {
                *out.slot(i) = Some(v);
            }
        }
        out
    }

    /// These settings as they are meant on a land that is a piece of a globe
    /// (`globe`) or the tests' frozen island. `parse` reads a name the globe's
    /// knobs and the island's settings share (`rain`, `wander`, `coal`) as the
    /// knob; laid on rules whose land is the tests' island already
    /// (`params::test_island`) it is that island's setting.
    fn meant(&self, globe: bool) -> Island {
        let mut out = self.clone();
        if !globe {
            for (i, s) in SETTINGS.iter().enumerate() {
                if out.get(i).is_none()
                    && let Some(v) = out.knobs.remove(s.name)
                {
                    *out.slot(i) = Some(v);
                }
            }
        }
        out
    }

    /// Whether these settings can be laid on `P`: each inside its range on
    /// `P`'s start, the towns a whole number and on the settled island, the
    /// riches' only where the land's rule is on, and the island maker's own
    /// four only on the tests' frozen island. Said in a sentence that names
    /// the setting. The land itself is not theirs to choose: settings read
    /// from one land (`globe`) are refused on the other.
    pub fn check(&self, P: &Params) -> Result<(), String> {
        let landfall = P.start.landfall;
        // whether `P`'s land is a piece of a globe, which no setting changes
        let globe = P.land.enabled && P.land.globe.enabled;
        if self.globe.is_some_and(|g| g != globe) {
            return Err(if globe { format!("the island's globe: {ONE_LAND}") } else { "the island's globe: these settings are a piece of a globe's, and this land is the tests' island".to_string() });
        }
        let me = self.meant(globe);
        let this = &me;
        for (key, &v) in &this.knobs {
            let Some(k) = isostate_globe::knobs::knob(key) else {
                return Err(format!("the globe has no knob called {key:?}; its knobs are {}", crate::globeland::knob_names()));
            };
            if !globe {
                return Err(format!("the globe's {key}: a knob of the globe's, and this land is the tests' island"));
            }
            if !(k.low..=k.high).contains(&v) {
                return Err(format!("the globe's {key}: {v} is outside its range, {} to {} {}", k.low, k.high, k.unit));
            }
        }
        if this.lat.is_some() || this.lon.is_some() {
            if !globe {
                return Err("the region's lat and lon: a place on the globe's planet, and this land is the tests' island".to_string());
            }
            crate::globeland::check_at(this.lat.or(P.land.globe.lat), this.lon.or(P.land.globe.lon))?;
        }
        if this.true_rivers.is_some() && !globe {
            return Err(format!("the island's {TRUE_RIVERS}: the rivers as a planet ran them, and this land is the tests' island"));
        }
        for (i, s) in SETTINGS.iter().enumerate() {
            let Some(v) = this.get(i) else { continue };
            let (least, most) = range_of(i, landfall);
            if !(least..=most).contains(&v) {
                let start = if s.name == "people" { if landfall { " at landfall" } else { " on the settled island" } } else { "" };
                return Err(format!("the island's {}: {v} is outside its range{start}, {least} to {most} {}", s.name, s.unit));
            }
            if s.part != Part::People && !P.land.enabled {
                return Err(format!("the island's {}: it acts where the land's rule is on, and here it is off", s.name));
            }
            if s.part == Part::Land && globe {
                return Err(format!("the island's {}: it does nothing on a piece of a globe, whose land the planet makes; the globe's knobs are {}", s.name, crate::globeland::knob_names()));
            }
            if s.name == "towns" {
                if v.fract() != 0.0 {
                    return Err(format!("the island's towns: {v} is not a whole number of towns"));
                }
                if landfall {
                    return Err("the island's towns: landfall begins with one town, so the number of first towns is the settled island's".to_string());
                }
                if !P.land.enabled {
                    return Err("the island's towns: it acts where the land's rule is on, and here it is off".to_string());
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
        let me = self.meant(P.land.enabled && P.land.globe.enabled);
        let this = &me;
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
        // (checked: on the globe alone, where the core's meanders are this setting's)
        if let Some(t) = this.true_rivers {
            P.land.wander = if t { 0.0 } else { crate::landform::LandParams::default().wander };
        }
        for (i, s) in SETTINGS.iter().enumerate() {
            let Some(v) = this.get(i) else { continue };
            match s.name {
                "hills" => P.land.relief = v,
                "rain" => P.land.rain = v,
                "wander" => P.land.wander = v,
                "lakes" => P.land.lakes = v,
                "coal" => P.land.riches.coal = v,
                "ore" => P.land.riches.ore = v,
                "stone" => P.land.riches.stone = v,
                "clay" => P.land.riches.clay = v,
                "woods" => P.land.riches.woods = v,
                "people" if P.start.landfall => P.start.people = v,
                "people" => P.pop0 = v.round() as i64,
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
        let all = Island::parse("radius=350,land=0.3,rain=1,wander=1,coal=1,ore=1,stone=1,clay=1,woods=1,people=135000,towns=6").unwrap();
        let mut R = default_params();
        assert!(all.set(&mut R).unwrap().plain());
        assert_eq!(R, default_params());
        assert_eq!(serde_json::to_string(&R).unwrap(), serde_json::to_string(&default_params()).unwrap());
        // the tests' frozen island reads back as itself and nothing set, and its record says which land it is
        let island = Island::parse("hills=1000,rain=900,wander=1,lakes=1,coal=1,ore=1,stone=1,clay=1,woods=1,people=135000,towns=6").unwrap();
        let mut S = crate::params::test_island();
        assert_eq!(island.set(&mut S).unwrap(), Island { globe: Some(false), ..Island::default() });
        assert_eq!(S, crate::params::test_island());
        assert_eq!(serde_json::to_string(&Island::read(&S)).unwrap(), r#"{"globe":false}"#);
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
        // and a globe's settings do not turn the tests' island into one
        let mut S = crate::params::test_island();
        assert!(Island { globe: Some(true), ..Island::default() }.set(&mut S).is_err());
        assert!(Island::parse("radius=500").unwrap().set(&mut S).unwrap_err().contains("a knob of the globe's"));
        assert_eq!(S, crate::params::test_island());
        // the words a land's settings are said in never name the land
        assert_eq!(Island::read(&S).words(), "");
        // and the names a sentence lists are those a game can be given
        assert_eq!(names(), "coal, ore, stone, clay, woods, people, towns");
    }

    #[test]
    fn the_rivers_as_the_planet_ran_them_are_a_setting_of_the_globe() {
        // on: no meanders of the core's, said and read back, and kept in JSON
        let t = Island::parse("true_rivers=1,ore=2").unwrap();
        assert_eq!(t.words(), "true_rivers=1,ore=2");
        let mut P = default_params();
        assert_eq!(t.set(&mut P).unwrap(), t);
        assert_eq!(P.land.wander, 0.0);
        assert_eq!(Island::read(&P), t);
        assert_eq!(Island::parse(&t.words()).unwrap(), t);
        assert_eq!(serde_json::to_string(&Island { true_rivers: Some(true), ..Island::default() }).unwrap(), r#"{"true_rivers":true}"#);
        // off, as the game comes: the rules as they were, and nothing said
        let mut Q = default_params();
        assert!(Island::parse("true_rivers=0").unwrap().set(&mut Q).unwrap().plain());
        assert_eq!(Q, default_params());
        // and laid on rules that had it on, off puts the core's meanders back
        let off = t.clone().and(&Island::parse("true_rivers=0").unwrap());
        assert!(off.set(&mut P).unwrap().true_rivers.is_none());
        assert_eq!(P.land.wander, default_params().land.wander);
        // 1 or 0, once, and on a planet's land alone
        assert!(Island::parse("true_rivers=0.5").unwrap_err().contains("1 (the rivers as the planet ran them)"));
        assert!(Island::parse("true_rivers=1,true_rivers=1").unwrap_err().contains("given twice"));
        let mut S = crate::params::test_island();
        assert!(t.set(&mut S).unwrap_err().contains("the tests' island"));
        assert_eq!(S, crate::params::test_island());
    }

    #[test]
    fn settings_are_said_and_read_back_the_same() {
        // the island maker's own settings, on the tests' frozen island: the names it shares with
        // the globe's knobs (`rain`, `coal`) are the island's there
        let s = Island::parse("rain=600, hills=1400,coal=2,people=270000,towns=8").unwrap();
        let mut P = crate::params::test_island();
        let read = s.set(&mut P).unwrap();
        assert_eq!(read.words(), "hills=1400,rain=600,coal=2,people=270000,towns=8");
        assert_eq!((read.globe, read.knobs.len()), (Some(false), 0));
        assert_eq!((P.land.relief, P.land.rain, P.land.riches.coal, P.pop0, P.n_towns), (1400.0, 600.0, 2.0, 270_000, 8));
        assert_eq!(Island::read(&P), read);
        // in JSON, only what is set
        assert_eq!(serde_json::to_string(&Island { rain: Some(600.0), ..Island::default() }).unwrap(), r#"{"rain":600.0}"#);
        // on the globe the shared names are its knobs
        let g = Island::parse("rain=1.5,land=0.4,ore=2,people=270000").unwrap();
        assert_eq!(g.words(), "land=0.4,rain=1.5,ore=2,people=270000");
        let mut G = default_params();
        assert_eq!(g.set(&mut G).unwrap(), g);
        assert_eq!((G.land.globe.knobs.get("rain"), G.land.rain, G.land.riches.ore, G.W, G.H), (Some(&1.5), 900.0, 2.0, 84, 120));
        assert_eq!(Island::parse(&g.words()).unwrap(), g);
        // landfall's people are its own
        let mut L = default_params();
        crate::landfall::landfall(&mut L);
        let l = Island::parse("people=8000").unwrap();
        assert_eq!(l.set(&mut L).unwrap(), l);
        assert_eq!((L.start.people, L.pop0), (8000.0, 135_000));
    }

    #[test]
    fn settings_out_of_reach_are_refused_in_words() {
        assert!(Island::parse("hils=3").unwrap_err().contains("no setting called \"hils\""));
        assert!(Island::parse("rain=wet").unwrap_err().contains("not a number"));
        assert!(Island::parse("rain=600,rain=700").unwrap_err().contains("given twice"));
        let mut P = default_params();
        assert!(Island::parse("rain=100").unwrap().set(&mut P).unwrap_err().contains("outside its range"));
        assert!(Island::parse("rain=100").unwrap().set(&mut crate::params::test_island()).unwrap_err().contains("outside its range"));
        assert!(Island::parse("towns=6.5").unwrap().set(&mut P).unwrap_err().contains("whole number"));
        assert!(Island::parse("hills=1400").unwrap().set(&mut P).unwrap_err().contains("does nothing on a piece of a globe"));
        assert_eq!(P, default_params());
        let mut L = default_params();
        crate::landfall::landfall(&mut L);
        assert!(Island::parse("towns=3").unwrap().set(&mut L).unwrap_err().contains("landfall begins with one town"));
        assert!(Island::parse("people=135000").unwrap().set(&mut L).unwrap_err().contains("at landfall"));
        let mut old = default_params();
        crate::params::test_old_island(&mut old);
        assert!(Island::parse("coal=2").unwrap().set(&mut old).unwrap_err().contains("the land's rule is on"));
        assert!(Island::parse("people=60000").unwrap().set(&mut old).is_ok());
    }
}
