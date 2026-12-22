//! The main menu. Start game opens the new game's card; the planet and its
//! region are seen and chosen on the globe alone (globe.rs), reached in one
//! step from the menu or from that card, and Start here on the globe begins
//! the game there. Continue takes the newest compatible save. Load game lists
//! every save, including any this version cannot open.
//!
//! Stella, 20 December 2026: "planet generator should always be the
//! globe/flat view, the planet settings screen should go". The settings
//! screen and its small map are gone: the globe's knobs are on the globe's
//! own Settings card, and the island's riches and people are no longer
//! offered (the planet says what lies in its ground, and the start says who
//! lives there; `--island` still takes them on the command line).
//!
//! The menu is a state of the program (program.rs, `AtMenu`), in the window
//! the game is played in: a game chosen goes to the Loading (loading.rs) and
//! then to the game, and the game's way back comes here, the window open all
//! the while. Only a new game gets the chosen start and planet. Loading
//! uses the save's own rules, with the player's display settings.
//!
//! When it shows first (`wanted`): with no argument at all and no `ISOSTATE_`
//! variable but `ISOSTATE_SAVES` (the measuring tools are run with no
//! arguments and a variable); or when `--start-page` asks for it, or
//! `--page-shot PATH` asks for a picture of it. Any other argument opens the
//! game as it always did, and the menu is a press away.
//!
//! Nothing is simulated before it shows: it reads the saved games' first
//! lines (the whole files, a few hundred kilobytes each), the choices it
//! remembers, and the devlog for What's new, on a thread of its own.

// see the note at the top of ui.rs
#![allow(deprecated)]

use std::path::PathBuf;

use bevy::camera::RenderTarget;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::ui::{FocusPolicy, RelativeCursorPosition};

use isostate_core::island::{range_of, Island, SETTINGS};

use crate::island_map::{self, MapAsk};
use crate::saves::{self, Listed};
use crate::ui::{self, BTN, INK, MUTED, RULE};
use crate::UiFont;

mod can_make;
mod globe;
mod menu;

// ------------------------------------------------------------------ when it shows

/// How the page was asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    /// with a window, for somebody to choose
    Window,
    /// a picture of the page with nobody at it (`--page-shot`)
    Picture(PictureAsk),
}

/// A picture of the menu or one of its screens. With `begin` the game it starts takes a second picture.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PictureAsk {
    pub path: String,
    screen: Screen,
    pub begin: bool,
    /// a name whose tooltip is opened and locked for the picture (`tip:Land`)
    pub tip: Option<String>,
    /// the start chosen, by the core's word (`start:landfall`)
    pub start: Option<String>,
    /// the old country's stop chosen, the first 1 (`old:1`, `OLD_COUNTRY`)
    pub old: Option<usize>,
    /// with the planet's number (`seed:N`)
    pub seed: Option<u64>,
    /// with the globe (`globe,time`): 8 s of the globe's frames as fast as they come, the film
    /// playing (or held, `still`), and a line on standard error with the times, before the picture
    pub time: bool,
    pub still: bool,
    /// On the globe pressed once the page is up (`globe`, or `planet`), the picture of the globe
    /// in the page's window; with `globe-pick` a region picked on it, a second picture of it
    /// (`PATH-pick.png`), and Start here pressed, which begins the game there; with `flat`, the
    /// planet drawn flat; with `settings`, the globe's settings open
    pub globe: bool,
    pub globe_pick: bool,
    pub flat: bool,
    /// a ready-made planet of the row chosen once the page is up (`ready:N`, the first 1;
    /// carried.rs `READY`): the new game's card on it, or with `globe` the globe opened on it
    pub ready: Option<usize>,
    /// with `globe-pick`, the region picked there (`pick:LAT/LON`, degrees north and east), and not
    /// beside the game's own
    pub pick: Option<(f64, f64)>,
    /// `pick:home`: the game's own region picked, where the game puts it
    pub pick_home: bool,
    /// with `globe-pick`, `stay`: the program closes after the region's picture, and Start here is
    /// not pressed (a game away from a kept region waits for its planet to be made)
    pub stay: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub mode: Mode,
    /// `--size` beside the page's options: the page's own window or picture
    pub size: Option<(u32, u32)>,
    /// `--crop` beside `--page-shot`: the part of the picture kept (main.rs `Crop`)
    pub crop: Option<crate::Crop>,
}

/// Whether this start opens the page. `argv` is the command line after the
/// program's name, `set` the names of the environment variables set (to
/// something). An empty line with no variable of the house's but
/// `ISOSTATE_SAVES` opens it, and so do its own two options; anything else is
/// a start the page never meets. Its options beside a game's are refused.
pub fn wanted(argv: &[String], set: &[String]) -> Result<Option<Asked>, String> {
    if argv.is_empty() {
        let tool = set.iter().any(|v| v.starts_with("ISOSTATE_") && v != "ISOSTATE_SAVES");
        return Ok((!tool).then_some(Asked { mode: Mode::Window, size: None, crop: None }));
    }
    if !argv.iter().any(|a| a == "--start-page" || a == "--page-shot") {
        return Ok(None);
    }
    let mut asked = Asked { mode: Mode::Window, size: None, crop: None };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--start-page" => {}
            "--page-shot" => {
                let spec = argv.get(i + 1).filter(|s| !s.starts_with("--") && !s.trim().is_empty()).ok_or("--page-shot needs the name of a picture after it")?;
                let mut parts = spec.split(',');
                let mut pic = PictureAsk { path: parts.next().unwrap_or_default().to_string(), ..default() };
                for w in parts {
                    match w.trim() {
                        "settings" | "more" => pic.screen = Screen::Settings,
                        "load" => pic.screen = Screen::Load,
                        "credits" => pic.screen = Screen::Credits,
                        "begin" => pic.begin = true,
                        "new" => pic.screen = Screen::NewGame,
                        "time" => pic.time = true,
                        "still" => pic.still = true,
                        "flat" => pic.flat = true,
                        "stay" => pic.stay = true,
                        "globe" | "planet" | "globe-pick" => {
                            pic.globe = true;
                            pic.globe_pick |= w.trim() == "globe-pick";
                        }
                        w if w.starts_with("ready:") => {
                            let n: usize = w["ready:".len()..].parse().map_err(|_| format!("--page-shot: {w} needs the ready planet's place in the row after ready:"))?;
                            pic.ready = Some(n.checked_sub(1).filter(|&k| k < crate::carried::READY.len()).ok_or_else(|| format!("--page-shot: {w}: the row has ready planets 1 to {}", crate::carried::READY.len()))?);
                        }
                        // the game's own region, picked where the game puts it
                        "pick:home" => {
                            pic.pick_home = true;
                            pic.globe = true;
                            pic.globe_pick = true;
                        }
                        w if w.starts_with("pick:") => {
                            let place = w["pick:".len()..].split_once('/').and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)));
                            pic.pick = Some(place.filter(|(la, lo)| la.abs() <= 90.0 && lo.abs() <= 180.0).ok_or_else(|| format!("--page-shot: {w} needs a place after pick:, degrees north and east (pick:12.5/-40)"))?);
                            pic.globe = true;
                            pic.globe_pick = true;
                        }
                        w if w.starts_with("seed:") => pic.seed = Some(w["seed:".len()..].parse().map_err(|_| format!("--page-shot: {w} needs the planet's number after seed:"))?),
                        w if w.starts_with("tip:") => pic.tip = Some(w["tip:".len()..].to_string()),
                        w if w.starts_with("old:") => {
                            let n: usize = w["old:".len()..].parse().map_err(|_| format!("--page-shot: {w} needs the old country's stop after old:, 1 to {}", OLD_COUNTRY.len()))?;
                            pic.old = Some(n.checked_sub(1).filter(|&k| k < OLD_COUNTRY.len()).ok_or_else(|| format!("--page-shot: {w}: the old country has stops 1 to {}", OLD_COUNTRY.len()))?);
                        }
                        w if w.starts_with("start:") && starts().iter().any(|s| s.word == &w["start:".len()..]) => pic.start = Some(w["start:".len()..].to_string()),
                        w => return Err(format!("--page-shot: {w} is not a word it takes: new, load, settings, credits, begin, seed:N, ready:N, globe (or planet), globe-pick, pick:LAT/LON, pick:home, stay, flat, time, still, tip:NAME, old:N or start:WORD ({})", isostate_core::landfall::STARTS.join(", "))),
                    }
                }
                asked.mode = Mode::Picture(pic);
                i += 1;
            }
            "--size" => {
                let s = argv.get(i + 1).ok_or("--size needs a value after it")?;
                asked.size = Some(crate::pair("--size", s, 'x')?);
                i += 1;
            }
            "--crop" => {
                let s = argv.get(i + 1).ok_or("--crop needs a value after it")?;
                asked.crop = Some(crate::Crop::parse("--crop", s)?);
                i += 1;
            }
            a => return Err(format!("--start-page and --page-shot open the start page, and {a} is an option of a game: the page makes its own (give the game's options without --start-page to skip the page)")),
        }
        i += 1;
    }
    if asked.crop.is_some() && !matches!(asked.mode, Mode::Picture(_)) {
        return Err("--crop shapes a picture: give --page-shot with it".into());
    }
    Ok(Some(asked))
}

/// `wanted` for this process.
pub fn asked() -> Result<Option<Asked>, String> {
    let argv = crate::command_line();
    let set: Vec<String> = std::env::vars_os().filter(|(_, v)| !v.is_empty()).map(|(k, _)| k.to_string_lossy().into_owned()).collect();
    wanted(&argv, &set)
}

// ------------------------------------------------------------------ the choices

/// The way an island begins, as the simulation offers them.
#[derive(Clone, Debug, PartialEq)]
pub struct StartKind {
    /// its word in the core (`settled`)
    pub word: &'static str,
    /// its name on the page
    pub name: &'static str,
    /// a line under it, of twelve words at most
    pub line: &'static str,
    /// the viewer's argument that asks for it; None for the settled island, every game's start
    pub arg: Option<&'static str>,
}

/// The starts there are, as the simulation lists them
/// (`isostate_core::landfall::STARTS`), the game's own first: half settled,
/// the settled island's towns on half the land and the rest open to them (the
/// `big-region` piece; Stella, 20 December 2026: "there should be a 50 percent
/// settled game (and arguably this should be the default)"); the island
/// settled whole, by `--settled`; and landfall, one town in a corner, by
/// `--landfall` (docs/rules/landfall.md, new on 26 November 2026). The first
/// is the page's default and is begun with no argument: a game is begun by
/// its start's word (`save::Game::begin_with`), so every start the command
/// line has an argument for is offered. A start the page has no words for is
/// not offered (a test says so).
pub fn starts() -> Vec<StartKind> {
    let first = isostate_core::landfall::STARTS.first().copied();
    isostate_core::landfall::STARTS
        .iter()
        .filter_map(|w| {
            let arg = match *w {
                w if Some(w) == first => None,
                "settled" => Some("--settled"),
                "landfall" => Some("--landfall"),
                _ => return None,
            };
            match *w {
                "half" => Some(StartKind { word: "half", name: "Half settled", line: "Towns on half the land, the rest open to them.", arg }),
                "settled" => Some(StartKind { word: "settled", name: "Settled", line: "Towns and farms across the region in 1750.", arg }),
                "landfall" => Some(StartKind { word: "landfall", name: "Landfall", line: "A single harbour town in 1750.", arg }),
                _ => None,
            }
        })
        .collect()
}

/// The people the settled start opens 1750 with: the island's `people` setting where it is set,
/// else its default (`isostate_core::island::SETTINGS`, `pop0`).
pub fn settled_people(island: &isostate_core::island::Island) -> f64 {
    let i = isostate_core::island::SETTINGS.iter().position(|s| s.name == "people").expect("the people setting");
    island.get(i).unwrap_or(isostate_core::island::SETTINGS[i].default).round()
}

/// The place of the start `word` among the page's starts (0, the game's own, where it is not offered).
pub fn start_at(word: &str) -> usize {
    starts().iter().position(|s| s.word == word).unwrap_or(0)
}

/// The last years a new game can be played to, on the page.
pub const LAST_YEARS: [i64; 7] = [1900, 1925, 1950, 1975, 2000, 2025, 2050];
/// The years played before a game opens, on the page: it opens in January of
/// 1751 and these after.
pub const ADVANCES: [usize; 8] = [0, 9, 24, 49, 99, 149, 199, 249];
/// The window's sizes on the page.
pub const SIZES: [(u32, u32); 7] = [(1280, 720), (1280, 800), (1600, 900), (1600, 1000), (1920, 1080), (1920, 1200), (2560, 1440)];
/// The seasons that can be held, as `--season` takes them; the first follows the clock.
pub const SEASONS: [(&str, Option<f32>); 5] = [("Clock", None), ("Spring", Some(0.25)), ("Summer", Some(0.5)), ("Autumn", Some(0.75)), ("Winter", Some(0.0))];
/// How many times taller the hills may be drawn, as `--relief` takes it (`newland::relief`); the
/// first is the game's own.
pub const RELIEFS: [(&str, f32); 4] = [("1×", 1.0), ("1.5×", 1.5), ("2×", 2.0), ("3×", 3.0)];
/// How full the half start's old country is in 1750, as the page offers it: a
/// term, and the people a km² of its open land (`start.density`, the island's
/// `density`; docs/rules/landfall.md, "Half settled"). The full one is England's
/// of 1751; the thin one a fifth of it, the half start's before 21 December
/// 2026, and the least the island's setting takes; the middle one half of it.
pub const OLD_COUNTRY: [(&str, f64); 3] = [
    ("Thin", isostate_core::landfall::ENGLAND_1751 / 5.0),
    ("Middling", isostate_core::landfall::ENGLAND_1751 / 2.0),
    ("Full", isostate_core::landfall::ENGLAND_1751),
];
/// Which of `OLD_COUNTRY` a new game opens on when nobody chooses. The release
/// decides it: the full country is truer and plays slower in its later years
/// (21 December 2026, the full one, as the core has it). Changing it is this
/// line and the tests' expected command lines.
pub const OLD_COUNTRY_USUAL: usize = 2;
/// The island a game is on when nobody says (`--seed`).
pub const SEED: u64 = 7;
pub const SIZE: (u32, u32) = (1600, 1000);
/// Typing a planet number, stepping it and reading it back all take the same range.
pub const MOST_SEED: u64 = u32::MAX as u64;

/// Every choice on the page, as the command line has it.
#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    /// which of `starts()`
    pub start: usize,
    pub seed: u64,
    pub to: i64,
    pub advance: usize,
    /// which of `SEASONS`
    pub season: usize,
    /// which of `RELIEFS`
    pub relief: usize,
    pub size: (u32, u32),
    /// a map view's word (`overlay::Ready::word`), or None for the plain map
    pub view: Option<String>,
    /// the island's settings (isostate_core::island), each None as the usual
    /// island has it; said on the command line only where the start and the
    /// land chosen take it (`island_said`)
    pub island: Island,
}

impl Default for Choices {
    fn default() -> Self {
        Choices { start: 0, seed: SEED, to: isostate_core::save::LATEST_YEAR, advance: 0, season: 0, relief: 0, size: SIZE, view: None, island: Island::default() }
    }
}

/// One choice, as a row of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Start,
    /// how full the half start's old country is (`OLD_COUNTRY`)
    OldCountry,
    Seed,
    To,
    Advance,
    Season,
    Size,
    View,
    /// how many times taller the hills are drawn (`newland::relief`)
    Relief,
}

impl Field {
    pub const NEW: [Field; 5] = [Field::Start, Field::OldCountry, Field::Seed, Field::To, Field::Advance];
    pub const DISPLAY: [Field; 4] = [Field::Season, Field::Relief, Field::Size, Field::View];

    pub fn label(self) -> &'static str {
        match self {
            Field::Start => "Start",
            Field::OldCountry => "Old country",
            Field::Seed => "Planet",
            Field::To => "Last year",
            Field::Advance => "Opens in",
            Field::Season => "Season",
            Field::Relief => "Relief",
            Field::Size => "Window",
            Field::View => "Map view",
        }
    }

    /// What its name's tooltip says: what the choice is, then what it decides
    /// (docs/designs/words.md: three sentences at most, 18 words each).
    pub fn says(self) -> &'static str {
        match self {
            Field::Start => "Half settled begins with towns on half the region. Settled fills it, and Landfall begins with one harbour town. Each start sets the people of 1750.",
            Field::OldCountry => "How thickly the old country is peopled in 1750, a km\u{00b2} of its open land. England in 1751 had 45. A fuller country plays slower in its later years.",
            Field::Seed => "The planet's number and its settings make its landscape. On the globe shows the planet and picks the region.",
            Field::To => "The game ends after this year. Resuming a saved game preserves its original end year.",
            Field::Advance => "The region develops from 1750 until you take control in January of the selected year.",
            Field::Season => "Clock changes the landscape with the seasons. Choose a season to show it all year. This affects the view only.",
            Field::Relief => "How many times taller the hills are drawn. The game draws them three times their height already. The simulation and every number shown keep the true heights.",
            Field::Size => "The size of the game's window, in pixels. The window can be made larger once the game is open.",
            Field::View => "The map view the game opens on. M steps through the views in the game.",
        }
    }

    /// Whether its options are laid side by side (else it steps, with - and +).
    pub fn laid_out(self) -> bool {
        matches!(self, Field::Start | Field::OldCountry | Field::Season | Field::Relief)
    }

    /// Whether the field is shown on the start chosen: the old country is the half start's alone
    /// (the settled start fills the region and landfall has none; their people are their own).
    pub fn shown(self, c: &Choices) -> bool {
        self != Field::OldCountry || c.start_word() == "half"
    }
}

/// The map views, as their chips name them, and their words (`overlay.rs`).
fn views() -> Vec<(Option<String>, String)> {
    std::iter::once((None, "Plain".to_string())).chain(crate::overlay::READY.iter().map(|s| (Some(s.word.to_string()), s.name.to_string()))).collect()
}

/// Where `x` is in `list`, or the nearest below it.
fn at_or_below<T: PartialOrd>(list: &[T], x: &T) -> usize {
    list.iter().rposition(|v| v <= x).unwrap_or(0)
}

impl Choices {
    /// Whether the start chosen is landfall.
    pub fn landfall(&self) -> bool {
        self.start_word() == "landfall"
    }

    /// The start chosen, by its word (`isostate_core::landfall::STARTS`).
    pub fn start_word(&self) -> &'static str {
        starts().get(self.start).map_or(isostate_core::landfall::STARTS[0], |s| s.word)
    }

    /// The opening years the page offers under the last year chosen: a game
    /// must have a year left to play when it opens.
    pub fn advances(&self) -> Vec<usize> {
        ADVANCES.iter().copied().filter(|&a| 1751 + a as i64 <= self.to).collect()
    }

    /// Which option of a laid-out field is lit.
    pub fn lit(&self, f: Field) -> Vec<bool> {
        let (names, at) = self.options(f);
        (0..names.len()).map(|i| i == at).collect()
    }

    /// The names of a laid-out field's options, and which is chosen.
    pub fn options(&self, f: Field) -> (Vec<String>, usize) {
        match f {
            Field::Start => (starts().iter().map(|s| s.name.to_string()).collect(), self.start),
            Field::OldCountry => (OLD_COUNTRY.iter().map(|(term, v)| format!("{term} {v:.0}")).collect(), self.old_country()),
            Field::Season => (SEASONS.iter().map(|s| s.0.to_string()).collect(), self.season),
            Field::Relief => (RELIEFS.iter().map(|s| s.0.to_string()).collect(), self.relief),
            _ => (vec![self.value(f)], 0),
        }
    }

    /// What a stepped field shows.
    pub fn value(&self, f: Field) -> String {
        match f {
            Field::Seed => self.seed.to_string(),
            Field::To => self.to.to_string(),
            Field::Advance => (1751 + self.advance).to_string(),
            Field::Size => format!("{} \u{00d7} {}", self.size.0, self.size.1),
            Field::View => views().into_iter().find(|(w, _)| *w == self.view).map_or("Plain".into(), |(_, name)| name),
            _ => self.options(f).0.get(self.options(f).1).cloned().unwrap_or_default(),
        }
    }

    /// The planet as the command line says it: the globe's knobs turned on
    /// the globe's Settings card and the region's place picked on it. The
    /// island's own settings (its riches and people) are no longer the page's
    /// to say: the planet says what lies in its ground and the start says who
    /// lives there (`--island` on the command line still takes them).
    pub fn island_said(&self) -> Island {
        let mut out = Island::default();
        // the half start's old country, said where it is not as the core has it (England's)
        let (i, _) = isostate_core::island::setting("density").expect("the island has a density");
        let full = OLD_COUNTRY[self.old_country()].1;
        if self.start_word() == "half" && full != isostate_core::island::default_of(i, false) {
            out.density = Some(full);
        }
        // the globe, on the new land, with each knob inside its range that is not as the planet has it;
        // the island maker's land is said (`globe=0`), since the globe is the land as it comes
        if self.island.on_globe() {
            for (key, &v) in &self.island.knobs {
                if isostate_core::globeland::KNOBS.iter().any(|k| k.key == key && v != k.default && (k.low..=k.high).contains(&v)) {
                    out.knobs.insert(key.clone(), v);
                }
            }
            // where the region lies, put there by a click on the planet
            if isostate_core::globeland::check_at(self.island.lat, self.island.lon).is_ok() {
                (out.lat, out.lon) = (self.island.lat, self.island.lon);
            }
        } else {
            out.globe = Some(false);
        }
        out
    }

    /// Which ready-made planet the choices are on (carried.rs `READY`): its number, and the land as
    /// the planet comes but for that planet's knobs, in the region the planet chooses itself or the
    /// one its knobs put by hand (`lat=`, `lon=`). The people's settings are no part of the planet.
    pub fn ready(&self) -> Option<usize> {
        let planet = Island { people: None, towns: None, density: None, ..self.island_said() };
        crate::carried::READY.iter().position(|r| r.seed == self.seed && Island::parse(r.knobs).ok().as_ref() == Some(&planet))
    }

    /// Which of `OLD_COUNTRY` is chosen: the one the island's density is nearest, or
    /// `OLD_COUNTRY_USUAL` where nobody chose.
    pub fn old_country(&self) -> usize {
        match self.island.density {
            Some(d) => (0..OLD_COUNTRY.len()).min_by(|&a, &b| (OLD_COUNTRY[a].1 - d).abs().total_cmp(&(OLD_COUNTRY[b].1 - d).abs())).unwrap_or(OLD_COUNTRY_USUAL),
            None => OLD_COUNTRY_USUAL,
        }
    }

    /// The new game's island, as the globe is asked for it (globe.rs, `ask_of`).
    pub fn map_ask(&self) -> MapAsk {
        MapAsk { seed: self.seed, start: self.start_word(), island: self.island_said() }
    }

    /// Put the region's middle at `lat`, `lon` (degrees), as a click on the planet does.
    pub fn put_region(&mut self, lat: f64, lon: f64) {
        (self.island.lat, self.island.lon) = (Some(lat), Some(lon));
    }

    /// The planet the globe was left on: its number and its knobs, with no region on it where
    /// it is another planet than the one chosen before (the region is then the game's own, or
    /// the one picked: `put_region`).
    pub fn put_planet(&mut self, seed: u64, knobs: &std::collections::BTreeMap<String, f64>) {
        if seed != self.seed || *knobs != self.island.knobs {
            (self.island.lat, self.island.lon) = (None, None);
        }
        self.seed = seed.clamp(1, MOST_SEED);
        self.island.knobs = knobs.clone();
    }

    /// Choose a laid-out field's option `i`.
    pub fn set(&mut self, f: Field, i: usize) {
        match f {
            Field::Start => {
                let was = self.start;
                self.start = i.min(starts().len().saturating_sub(1));
                // the people are each start's own: another start begins with its own
                if self.start != was {
                    self.island.people = None;
                }
            }
            Field::OldCountry => self.island.density = Some(OLD_COUNTRY[i.min(OLD_COUNTRY.len() - 1)].1),
            Field::Season => self.season = i.min(SEASONS.len() - 1),
            Field::Relief => self.relief = i.min(RELIEFS.len() - 1),
            _ => {}
        }
    }

    /// One step along a field (left, right, - or +); a laid-out field goes round.
    pub fn step(&mut self, f: Field, by: i32) {
        let go = |i: usize, n: usize| (i as i64 + by as i64).clamp(0, n as i64 - 1) as usize;
        match f {
            Field::Seed => self.seed = (self.seed as i64 + by as i64).clamp(1, MOST_SEED as i64) as u64,
            Field::To => {
                self.to = LAST_YEARS[go(at_or_below(&LAST_YEARS, &self.to), LAST_YEARS.len())];
                // a game that would open after its last year opens as late as it can
                let can = self.advances();
                if !can.contains(&self.advance) {
                    self.advance = can.last().copied().unwrap_or(0);
                }
            }
            Field::Advance => {
                let can = self.advances();
                self.advance = can[go(at_or_below(&can, &self.advance), can.len())];
            }
            Field::Size => self.size = SIZES[go(SIZES.iter().position(|s| *s == self.size).unwrap_or(3), SIZES.len())],
            Field::View => {
                let all = views();
                let at = all.iter().position(|(w, _)| *w == self.view).unwrap_or(0);
                self.view = all[go(at, all.len())].0.clone();
            }
            _ => {
                let (names, at) = self.options(f);
                let n = names.len().max(1);
                self.set(f, ((at as i64 + by as i64).rem_euclid(n as i64)) as usize);
            }
        }
    }

    /// Whether a number can be typed into the field (`type_in`).
    pub fn typed(f: Field) -> bool {
        matches!(f, Field::Seed | Field::To | Field::Advance)
    }

    /// Keep a typed sign and ignore units and thousands separators ("1,000 m" is 1000).
    /// A number outside what the field can be is
    /// brought to its nearest end, and one between the years a field offers to
    /// the nearest of them; what was done is said. Err if there is no number.
    pub fn type_in(&mut self, f: Field, typed: &str) -> Result<Option<String>, String> {
        let digits: String = typed.replace('\u{2212}', "-").chars().filter(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+')).collect();
        let v: f64 = digits.parse().map_err(|_| format!("\"{}\" is not a number", typed.trim()))?;
        let nearest = |list: &[i64], x: f64| list.iter().copied().min_by(|a, b| (*a as f64 - x).abs().total_cmp(&(*b as f64 - x).abs())).unwrap_or(list[0]);
        let mut said = None;
        let mut fit = |got: f64, want: f64, words: String| {
            if (got - want).abs() > 1e-9 {
                said = Some(format!("{} set to {words}, the nearest available value.", f.label()));
            }
        };
        match f {
            Field::Seed => {
                let n = v.round().clamp(1.0, MOST_SEED as f64);
                fit(n, v, n.to_string());
                self.seed = n as u64;
            }
            Field::To => {
                self.to = nearest(&LAST_YEARS, v);
                fit(self.to as f64, v, self.to.to_string());
                let can = self.advances();
                if !can.contains(&self.advance) {
                    self.advance = can.last().copied().unwrap_or(0);
                }
            }
            Field::Advance => {
                let years: Vec<i64> = self.advances().iter().map(|&a| 1751 + a as i64).collect();
                let y = nearest(&years, v);
                fit(y as f64, v, y.to_string());
                self.advance = (y - 1751) as usize;
            }
            _ => return Err(format!("{} takes no number", f.label())),
        }
        Ok(said)
    }

    /// The line under a field: a term and a number where it can be, a short sentence where not.
    pub fn line(&self, f: Field) -> String {
        match f {
            Field::Start if self.landfall() => format!("One harbour town with {} people.", ui::thousands(isostate_core::island::LANDFALL_PEOPLE.0 as f32)),
            // the settled start's people, as the island's setting has them (21 December 2026: it
            // opens with a third of the half start's people, and the card said nothing of it)
            Field::Start if self.start_word() == "settled" => format!("Towns across the region, {} people in 1750.", ui::thousands(settled_people(&self.island) as f32)),
            Field::Start => starts().get(self.start).map_or(String::new(), |s| s.line.to_string()),
            Field::OldCountry => match self.old_country() {
                i if i + 1 == OLD_COUNTRY.len() => "People a km\u{00b2}, as in England in 1751. Slowest after 1900.".into(),
                0 => "People a km\u{00b2}, a fifth of England's. Plays fastest.".into(),
                _ => "People a km\u{00b2}, half of England's.".into(),
            },
            Field::Seed => match (self.island.lat, self.island.lon) {
                (Some(la), Some(lo)) => format!("Region at {}, picked on the globe.", island_map::lat_lon_words(la, lo)),
                _ => "The game's own region. Pick another on the globe.".into(),
            },
            Field::To => format!("{} from 1750.", crate::clock::count((self.to - 1750 + 1).max(0) as usize, "year")),
            Field::Advance => {
                if self.advance == 0 {
                    "Play begins after the first year.".into()
                } else {
                    play_words(self.advance + 1)
                }
            }
            Field::Season => if self.season == 0 { "The seasons follow the clock.".into() } else { "Held all year.".into() },
            Field::Relief => if self.relief == 0 { "The hills as the game draws them.".into() } else { "Drawn taller. Numbers stay true.".into() },
            Field::Size => "The game's window, in pixels.".into(),
            Field::View => if self.view.is_none() { "Opens on the plain map.".into() } else { "Opens on this map view. M steps through them.".into() },
        }
    }

    /// Display settings apply equally to new games and saves.
    pub fn window_args(&self) -> Vec<String> {
        let mut v = Vec::new();
        if let Some(s) = SEASONS[self.season.min(SEASONS.len() - 1)].1 {
            v.extend(["--season".to_string(), s.to_string()]);
        }
        let relief = RELIEFS[self.relief.min(RELIEFS.len() - 1)].1;
        if relief != 1.0 {
            v.extend(["--relief".to_string(), relief.to_string()]);
        }
        if self.size != SIZE {
            v.extend(["--size".to_string(), format!("{}x{}", self.size.0, self.size.1)]);
        }
        if let Some(w) = &self.view {
            v.extend(["--overlay".to_string(), w.clone()]);
        }
        v
    }

    /// A new game uses the rules of the chosen start.
    pub fn args(&self) -> Vec<String> {
        let mut v = vec!["--new".to_string()];
        if let Some(a) = starts().get(self.start).and_then(|s| s.arg) {
            v.push(a.to_string());
        }
        if self.seed != SEED {
            v.extend(["--seed".to_string(), self.seed.to_string()]);
        }
        if self.to != isostate_core::save::LATEST_YEAR {
            v.extend(["--to".to_string(), self.to.to_string()]);
        }
        if self.advance > 0 {
            v.extend(["--advance".to_string(), self.advance.to_string()]);
        }
        let island = self.island_said();
        if !island.plain() {
            v.extend(["--island".to_string(), island.words()]);
        }
        v.extend(self.window_args());
        v
    }

    /// As the page keeps them between starts, a line a choice.
    pub fn to_text(&self) -> String {
        let start = starts().get(self.start).map_or("settled", |s| s.word);
        format!(
            "The start page's last choices. Delete this file to forget them.\nstart: {start}\nseed: {}\nto: {}\nadvance: {}\nseason: {}\nrelief: {}\nsize: {}x{}\nview: {}\nisland: {}\n",
            self.seed,
            self.to,
            self.advance,
            SEASONS[self.season.min(SEASONS.len() - 1)].0,
            RELIEFS[self.relief.min(RELIEFS.len() - 1)].1,
            self.size.0,
            self.size.1,
            self.view.as_deref().unwrap_or("plain"),
            // (every setting the page holds, said or not on this start, so that a start chosen back finds its own)
            if self.island.plain() { "usual".to_string() } else { self.island.words() }
        )
    }

    /// What the page kept, read back: a line that cannot be read, or a value no
    /// longer offered, leaves that choice as it is by default.
    pub fn from_text(text: &str) -> Choices {
        let mut c = Choices::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once(": ") else { continue };
            let value = value.trim();
            match key {
                "start" => c.start = start_at(value),
                "seed" => c.seed = value.parse().ok().filter(|s| (1..=MOST_SEED).contains(s)).unwrap_or(SEED),
                "to" => c.to = value.parse().ok().filter(|y| LAST_YEARS.contains(y)).unwrap_or(c.to),
                "advance" => c.advance = value.parse().ok().filter(|a| ADVANCES.contains(a)).unwrap_or(0),
                "season" => c.season = SEASONS.iter().position(|s| s.0 == value).unwrap_or(0),
                "relief" => c.relief = value.parse::<f32>().ok().and_then(|r| RELIEFS.iter().position(|s| s.1 == r)).unwrap_or(0),
                "size" => c.size = value.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).filter(|s| SIZES.contains(s)).unwrap_or(SIZE),
                "view" => c.view = views().into_iter().find(|(w, _)| w.as_deref() == Some(value)).and_then(|(w, _)| w),
                // (a setting outside every start's range is left as the usual island has it)
                "island" => {
                    let mut isl = Island::parse(value).unwrap_or_default();
                    for i in 0..SETTINGS.len() {
                        let ok = |landfall| {
                            let (least, most) = range_of(i, landfall);
                            isl.get(i).is_some_and(|v| (least..=most).contains(&v))
                        };
                        if !ok(false) && !ok(true) {
                            *isl.slot(i) = None;
                        }
                    }
                    c.island = isl;
                }
                _ => {}
            }
        }
        if !c.advances().contains(&c.advance) {
            c.advance = 0;
        }
        c
    }
}

/// The file the page keeps its last choices in, beside the saved games.
pub fn kept_at() -> PathBuf {
    saves::folder().join("start-page.txt")
}

/// Later turns cost more as firms accumulate. A precise time based on
/// the old economy can be off by an order of magnitude on a large island.
pub fn play_words(years: usize) -> String {
    let span = crate::clock::count(years, "year");
    match years {
        0..=24 => format!("Plays {span} first."),
        25..=149 => format!("Plays {span}. Can take minutes."),
        _ => format!("Plays {span}. Can take 10 min or more."),
    }
}

// ------------------------------------------------------------------ the page's state

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Screen {
    #[default]
    Home,
    NewGame,
    Load,
    Settings,
    Credits,
}

/// An active item on the current screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Save(usize),
    /// a ready-made planet of the row at the head of the new game's card (carried.rs `READY`)
    Ready(usize),
    /// New Planet, last in that row: a planet of one's own
    NewPlanet,
    Field(Field),
    Draw,
    Begin,
    Start,
    Continue,
    Load,
    Settings,
    Credits,
    Back,
    /// On the globe: on the menu, and on the new game's card
    Globe,
    WhatsNew,
    Backlog,
    /// the showcase island (showcase.rs)
    Showcase,
    Notes,
}

#[derive(Resource)]
pub struct Page {
    pub choices: Choices,
    pub saves: Vec<Listed>,
    pub focus: Focus,
    screen: Screen,
    /// a line from the page itself: what it could not do
    pub said: Option<String>,
    pub mode: Mode,
    /// a number being typed into a field, in place of its value, until Enter, Tab or a press
    /// elsewhere puts it in and Escape lets it go (Lexi 42: "click on the number to manually type
    /// one in instead of only having + and -")
    pub typing: Option<(Field, String)>,
    /// a saved game's name being typed, in place of its name, by its place in `saves`, until Enter
    /// puts it in and Escape or a press elsewhere lets it go (Lexi 107: "The ability to rename saves")
    pub naming: Option<(usize, String)>,
    /// the arguments to start the program with, once chosen
    go: Option<Vec<String>>,
    /// Begin was pressed with a game of the same island saved where the new one
    /// would be kept: the saved one, by its place in `saves`, while the page asks (Lexi 85)
    pub confirm: Option<usize>,
    /// when the program started, for saying how long the page took
    t0: std::time::Instant,
    /// the saved game whose Delete was pressed once, and asks to be pressed again
    pub deleting: Option<usize>,
    /// the list of saved games is to be laid again (`relist_saves`)
    pub relist: bool,
    /// a ready planet's chip or New Planet pressed: the globe is to be opened on the page's choices
    /// (globe.rs `open`), so that the row of planets leads into the globe and not round it
    pub open_globe: bool,
}

impl Page {
    fn latest(&self) -> Option<usize> {
        self.saves.iter().position(|s| s.refused.is_none())
    }

    /// The same availability check serves both keyboard and pointer.
    fn enabled(&self, item: Focus) -> bool {
        match item {
            Focus::Continue => self.latest().is_some(),
            Focus::Load => !self.saves.is_empty(),
            _ => true,
        }
    }

    fn show(&mut self, screen: Screen) {
        self.said = None;
        self.screen = screen;
        self.focus = match screen {
            Screen::Home => if self.latest().is_some() { Focus::Continue } else { Focus::Start },
            Screen::NewGame => Focus::Begin,
            Screen::Load => self.latest().map_or(Focus::Back, Focus::Save),
            Screen::Settings => Focus::Field(Field::Season),
            Screen::Credits => Focus::Back,
        };
    }

    /// Everything the keyboard reaches on this screen, in order.
    pub fn order(&self) -> Vec<Focus> {
        let mut v = Vec::new();
        match self.screen {
            Screen::Home => {
                return [Focus::Start, Focus::Continue, Focus::Globe, Focus::Load, Focus::Settings, Focus::Credits]
                    .into_iter().filter(|&f| self.enabled(f)).collect();
            }
            Screen::Load => v.extend((0..self.saves.len()).map(Focus::Save)),
            Screen::Settings => v.extend(Field::DISPLAY.into_iter().map(Focus::Field)),
            Screen::Credits => v.extend([Focus::WhatsNew, Focus::Backlog, Focus::Showcase, Focus::Notes]),
            Screen::NewGame => {
                // (the row of ready-made planets first, New Planet last in it)
                v.extend((0..crate::carried::READY.len()).map(Focus::Ready));
                v.push(Focus::NewPlanet);
                v.extend(Field::NEW.into_iter().filter(|f| f.shown(&self.choices)).map(Focus::Field));
                v.extend([Focus::Draw, Focus::Begin, Focus::Globe]);
            }
        }
        v.push(Focus::Back);
        v
    }

    /// The saved game a new one with the choices as they stand would take the place of: the
    /// session of the same planet.
    pub fn clash(&self) -> Option<usize> {
        self.saves.iter().position(|s| s.seed == self.choices.seed)
    }

    /// What the page says when it asks.
    pub fn clash_words(&self, i: usize) -> String {
        let Some(s) = self.saves.get(i) else { return String::new() };
        let backup = if s.has_orders {
            let file = saves::previous(&s.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            format!("Its backup is saved as {file}. Open it with --load from the command line.")
        } else {
            "This game has no edits, so it gets no backup.".to_string()
        };
        format!("“{}” \u{00b7} {} \u{00b7} Planet {}\n\nStarting a new game replaces this save in the list. {backup}", s.name, save_date(s), s.seed)
    }

    fn move_focus(&mut self, by: i32) {
        let order = self.order();
        let at = order.iter().position(|f| *f == self.focus).unwrap_or(0) as i64;
        self.focus = order[(at + by as i64).rem_euclid(order.len() as i64) as usize];
    }

    /// The arguments of what has the focus: a saved game's, or the new island's.
    pub fn args(&self) -> Vec<String> {
        match self.focus {
            Focus::Save(i) => self.saves.get(i).map(|s| [s.args(), self.choices.window_args()].concat()).unwrap_or_default(),
            Focus::Showcase => showcase_args(&self.choices),
            _ => self.choices.args(),
        }
    }
}

/// The command line that does what `args` does, ready to copy: the program's
/// own name, and each argument quoted where a shell would split it.
pub fn command_line(program: &str, args: &[String]) -> String {
    let quoted = |a: &String| if a.is_empty() || a.contains([' ', '\t', '"', '&', '(', ')']) { format!("\"{a}\"") } else { a.clone() };
    std::iter::once(program.to_string()).chain(args.iter().map(quoted)).collect::<Vec<_>>().join(" ")
}

/// The program's name as a player would type it.
fn program() -> String {
    std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned())).unwrap_or_else(|| "isolated-state".into())
}

/// "2 h ago", "3 days ago", or a date: when a saved game was last written.
pub fn ago(when: u64, now: u64) -> String {
    let secs = now.saturating_sub(when);
    match secs {
        0..60 => "just now".into(),
        60..3_600 => format!("{} min ago", secs / 60),
        3_600..86_400 => format!("{} h ago", secs / 3_600),
        86_400..172_800 => "yesterday".into(),
        172_800..1_209_600 => format!("{} days ago", secs / 86_400),
        _ => crate::note::day_and_time(when).0,
    }
}

/// A saved game's date as the clock would show it: "March 1784", or the last
/// year alone when it is over.
fn save_date(s: &Listed) -> String {
    if s.year >= s.to {
        return s.year.to_string();
    }
    crate::clock::month_year(crate::clock::Date { year: (s.year + 1) as i32, month: s.month.min(11), part: 0.0 })
}

// ------------------------------------------------------------------ the program

/// The page's colours: plain ground behind the cards, and the hand's ink for
/// what is chosen.
const GROUND: Color = Color::srgb(0.66, 0.71, 0.56);
const CHOSEN: Color = crate::sandbox::HAND_INK;
const FOCUS: Color = Color::srgb(0.76, 0.40, 0.17);

#[derive(Component)]
struct Root;
/// Something the keyboard can reach; the pointer over it gives it the focus.
#[derive(Component)]
struct Focusable(Focus);
/// What a press does.
#[derive(Component, Clone, Copy)]
enum Press {
    Step(Field, i32),
    /// the value of a field that takes a number: pressed, a number is typed in its place
    Type(Field),
    Pick(Field, usize),
    GoOn(usize),
    /// a saved game's name clicked: typed again in its place
    Rename(usize),
    /// a ready-made planet chosen (carried.rs `READY`); pressed twice running, begun
    Ready(usize),
    /// New Planet: another number, its settings as the planet comes, opened on its map
    NewPlanet,
    Draw,
    Begin,
    /// the page asked, and the new island is begun all the same
    BeginAnyway,
    /// the page asked, and nothing is begun
    KeepIt,
    Menu(Focus),
    /// open the planet's own view in the page's window (globe.rs)
    Globe,
    Showcase,
    Notes,
    /// a saved game's Delete: pressed once it asks, pressed again it deletes
    Delete(usize),
    /// a saved game's Copy: a copy of it is kept (`saves::copy_save`)
    KeepCopy(usize),
}

/// The list of saved games on the Load page, laid again when a game is
/// deleted or copied (`relist_saves`).
#[derive(Component)]
struct SaveList;

/// How wide a saved game's picture is on its row.
const THUMB_W: f32 = 120.0;
/// A saved game's name on its row, by its place in `saves`: a click types another in its place.
#[derive(Component)]
struct SaveTitle(usize);

/// The card that asks before a new island takes a saved game's place, and its words.
#[derive(Component)]
struct ConfirmCard;
/// The card itself, over the shade `ConfirmCard` lays across the page.
#[derive(Component)]
struct ConfirmFace;
#[derive(Component)]
struct ConfirmText;
/// Where a field's options or value are laid, made again when they change.
#[derive(Component)]
struct FieldBox(Field);
#[derive(Component)]
struct FieldLine(Field);
/// A field's whole row, hidden while the field is not `shown`.
#[derive(Component)]
struct FieldRow(Field);
#[derive(Component)]
struct SaidText;
#[derive(Component)]
struct NewCount;
/// The parts of the page whose heights decide how tall the list of saved games may be.
#[derive(Component, Clone, Copy, PartialEq)]
enum Fits {
    Page,
    Field,
    GoOn,
}

/// Keep the saved list scrollable and the Back button on screen.
fn fit(cams: Query<&Camera>, mut nodes: Query<(&Fits, &mut Node)>) {
    let Some(view) = cams.iter().find_map(|c| c.logical_viewport_size()) else { return };
    let short = view.y < 840.0;
    let (pad, gap) = if short { (8.0, 6.0) } else { (20.0, 14.0) };
    let want = Val::Px((view.y - 2.0 * pad - 120.0).max(120.0));
    for (f, mut n) in &mut nodes {
        match f {
            Fits::Page if n.row_gap != Val::Px(gap) => {
                n.padding = UiRect::axes(Val::Px(24.0), Val::Px(pad));
                n.row_gap = Val::Px(gap);
            }
            Fits::Field if n.padding.top != Val::Px(if short { 2.0 } else { 4.0 }) => {
                n.padding = UiRect::axes(Val::Px(8.0), Val::Px(if short { 2.0 } else { 4.0 }));
            }
            Fits::GoOn if n.max_height != want => n.max_height = want,
            _ => {}
        }
    }
}

/// What the tooltip of Go on says.
pub const GO_ON_SAYS: &str = "Choose a saved game to resume it. The game replays earlier years to restore your progress. Recreating a missing planet can take a minute or more.";

/// A tooltip behind a name on the page, from its own words, with links to the
/// glossary's terms where its words name them.
fn tip(name: &str, says: &str) -> crate::tips::Tip {
    let g = crate::words::glossary();
    crate::tips::Tip::new(name, crate::tips::TipBody { term: name.to_string(), says: g.pieces(says, g.key_of(name)), ..default() })
}


/// The page's window, or its picture: as asked, or as the page last kept it.
pub fn window_size(asked: &Asked) -> (u32, u32) {
    asked.size.unwrap_or_else(|| match &asked.mode {
        Mode::Picture(_) => Choices::default().size,
        Mode::Window => std::fs::read_to_string(kept_at()).map(|t| Choices::from_text(&t)).unwrap_or_default().size,
    })
}

/// The page as it is first shown: what it remembers (not in a picture, which
/// shows the page as it first opens), on the screen asked for.
fn page_for(mode: Mode, t0: std::time::Instant) -> Page {
    let picture = match &mode {
        Mode::Picture(p) => Some(p.clone()),
        Mode::Window => None,
    };
    let mut choices = match &picture {
        Some(_) => Choices::default(),
        None => std::fs::read_to_string(kept_at()).map(|t| Choices::from_text(&t)).unwrap_or_default(),
    };
    if let Some(i) = picture.as_ref().and_then(|p| p.start.as_ref()).and_then(|w| starts().iter().position(|s| &s.word == w)) {
        choices.start = i;
    }
    if let Some(s) = picture.as_ref().and_then(|p| p.seed) {
        choices.seed = s.clamp(1, MOST_SEED);
    }
    if let Some(i) = picture.as_ref().and_then(|p| p.old) {
        choices.set(Field::OldCountry, i);
    }
    let saves = saves::listed_in(&saves::folder());
    eprintln!("the start page: {} saved game{} in {}", saves.len(), if saves.len() == 1 { "" } else { "s" }, saves::folder().display());
    let mut page = Page { choices, saves, focus: Focus::Start, screen: Screen::Home, said: None, mode, typing: None, naming: None, go: None, confirm: None, t0, deleting: None, relist: true, open_globe: false };
    // (the globe is opened over the menu as it first shows)
    page.show(picture.as_ref().map_or(Screen::Home, |p| {
        if p.globe {
            Screen::Home
        } else if p.start.is_some() || p.seed.is_some() || p.begin || p.ready.is_some() {
            Screen::NewGame
        } else {
            p.screen
        }
    }));
    // (a ready planet chosen, its chip lit; the globe opened on it only where the picture asks for the globe)
    if let Some(r) = picture.as_ref().and_then(|p| p.ready) {
        choose_ready(&mut page, r);
    }
    page
}

/// The page, a state of the program (program.rs, `AtMenu`): laid out each time
/// the menu is entered, its systems running only while it is shown. `asked` is
/// the page the program opens on, if it does (`--page-shot` among them).
pub fn plugin(app: &mut App, asked: Option<Asked>, t0: std::time::Instant) {
    use crate::program::{AtMenu, Program};
    let picture = asked.as_ref().and_then(|a| match &a.mode {
        Mode::Picture(p) => Some(p.clone()),
        Mode::Window => None,
    });
    if let Some(a) = &asked {
        app.insert_resource(page_for(a.mode.clone(), t0));
    }
    app.init_resource::<can_make::Row>();
    app.insert_resource(PageSize(asked.as_ref().map_or(SIZE, window_size)))
        .add_systems(OnEnter(AtMenu), (enter, setup).chain())
        // (after the pointer's own pass over the buttons, so that a button Enter presses stays pressed for the cards to see)
        // (the page asleep while the globe is open in its window: the keys go to the globe alone)
        .add_systems(PreUpdate, keys.after(bevy::input::InputSystems).after(bevy::ui::UiSystems::Focus).after(crate::tips::escape).run_if(globe::awake).run_if(in_state(Program::Menu)))
        .add_systems(Update, (ui::button_colours, ui::row_colours, ui::wheel_lists, ui::scroll_thumbs, (pointer, presses, draw, relist_saves, draw_ready, can_make::draw_row).chain().run_if(globe::awake), save_titles, draw_screens, fit, news_count, up_after, saved, go).chain().run_if(in_state(AtMenu)));
    globe::plugin(app);
    if let Some(p) = picture {
        let globe = p.globe;
        app.insert_resource(Shooting { ask: p, crop: asked.and_then(|a| a.crop), frames: 0, image: None, asked_at: None, held: None, begun: false });
        if globe {
            app.init_resource::<globe::GlobeShot>().add_systems(Update, globe::shoot.after(go).run_if(in_state(AtMenu)));
        } else {
            app.add_systems(Update, shoot.after(go).run_if(in_state(AtMenu)));
        }
    }
}

/// The menu entered: the page made where the program opened elsewhere, back on
/// its first screen after a game, saying why a game asked for was not begun,
/// and its map asked for again (it is laid out anew).
fn enter(world: &mut World) {
    // a planet made on the page is held in hand, so that a region moved on it is laid flat at once
    isostate_core::globeland::hold_planets(true);
    // (the page is laid anew with its Can make row empty, and a game may have made the region since)
    world.insert_resource(can_make::Row::default());
    if !world.contains_resource::<Page>() {
        let page = page_for(Mode::Window, std::time::Instant::now());
        world.insert_resource(page);
    }
    let failed = world.resource_mut::<crate::loading::Loading>().failed.take();
    let mut page = world.resource_mut::<Page>();
    if page.go.take().is_some() {
        page.show(Screen::Home);
        page.saves = saves::listed_in(&saves::folder());
        page.relist = true;
    }
    if failed.is_some() {
        page.said = failed;
    }
    world.insert_resource(ClearColor(GROUND));
    // What's new and the backlog are the game's own cards, opened from the page's foot
    world.insert_resource(crate::note::About { island: "the start page".into(), settings: "none: no game is open".into(), anew: None, kept_in: "nothing is kept from the page".into(), folder: Ok(saves::notes()) });
}

/// The game left for the menu is saved on its own thread (loading.rs `Leaving`): once it is,
/// the list of saved games is read again, with it at its top.
fn saved(mut loading: ResMut<crate::loading::Loading>, mut page: ResMut<Page>) {
    if loading.leaving.as_ref().is_some_and(|h| h.is_finished()) {
        crate::loading::let_go(&mut loading);
        page.saves = saves::listed_in(&saves::folder());
        page.relist = true;
    }
}

#[derive(Resource)]
struct PageSize((u32, u32));

fn setup(mut commands: Commands, ui_font: Res<UiFont>, mut images: ResMut<Assets<Image>>, page: Res<Page>, size: Res<PageSize>, shooting: Option<ResMut<Shooting>>) {
    let font = ui_font.0.clone();
    // (the tooltips keep themselves inside the main camera's view)
    let mut cam = commands.spawn((Camera2d, IsDefaultUiCamera, crate::MainCam));
    if let Some(mut shooting) = shooting {
        let mut img = Image::new_target_texture(size.0 .0, size.0 .1, TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let handle = images.add(img);
        cam.insert(RenderTarget::Image(handle.clone().into()));
        shooting.image = Some(handle);
    }
    spawn_page(&mut commands, &font, &page, menu::art(&mut images));
}

/// The page, laid once; its fields' values are laid again as they change (`draw`).
fn spawn_page(commands: &mut Commands, f: &Handle<Font>, page: &Page, art: Handle<Image>) {
    let now = saves::now();
    commands
        .spawn((
            Node { width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)), row_gap: Val::Px(14.0), ..default() },
            Root,
            Fits::Page,
        ))
        .with_children(|root| {
            menu::home(root, f, page, art);
            root.spawn((Node { column_gap: Val::Px(14.0), align_items: AlignItems::FlexStart, ..default() }, Screen::NewGame)).with_children(|row| {
                new_card(row, f);
            });
            go_on_card(root, f, page, now);
            menu::settings(root, f);
            menu::credits(root, f);
            root.spawn((ui::text(f, "", 16.0, INK), SaidText, Node { display: Display::None, max_width: Val::Percent(90.0), ..default() }));
            root.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Back), Press::Menu(Focus::Back), menu::Back))
                .with_children(|b| { b.spawn(ui::text(f, "Back", 16.0, INK)); });
        });
    // the card that asks before a saved game's place is taken, over the page
    commands
        .spawn((asking_shade(), ConfirmCard))
        .with_children(|w| {
            w.spawn(asking_face(470.0))
                .insert((GlobalZIndex(31), ConfirmFace))
                .with_children(|c| {
                    c.spawn(ui::text(f, "Replace saved game?", 19.0, INK));
                    c.spawn((ui::text(f, "", 14.0, MUTED), ConfirmText));
                    c.spawn(Node { justify_content: JustifyContent::End, column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                        for (label, press) in [("Keep save", Press::KeepIt), ("Replace save", Press::BeginAnyway)] {
                            row.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, press)).with_children(|b| {
                                b.spawn(ui::text(f, label, 14.0, INK));
                            });
                        }
                    });
                    c.spawn(ui::text(f, "Enter replaces the save. Escape keeps it.", 12.0, MUTED));
                });
        });
}

/// The shade over the whole page that a card asking something stands on, hidden until it asks:
/// the page under it takes no click while it asks.
fn asking_shade() -> impl Bundle {
    (
        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, display: Display::None, ..default() },
        BackgroundColor(Color::srgba(0.1, 0.1, 0.12, 0.25)),
        GlobalZIndex(30),
        Interaction::default(),
        FocusPolicy::Block,
    )
}

/// The card on that shade, `width` wide. Its caller lifts it to 31, over the shade: a card
/// stands at 10 of its own, under the shade, which then took every click (Lexi 105: "Keeping or
/// beginning a new save buttons ... don't work, only Enter and Esc does").
fn asking_face(width: f32) -> impl Bundle {
    ui::card(Node { flex_direction: FlexDirection::Column, width: Val::Px(width), row_gap: Val::Px(10.0), padding: UiRect::axes(Val::Px(22.0), Val::Px(16.0)), border_radius: BorderRadius::all(Val::Px(16.0)), ..default() })
}

fn heading(p: &mut ChildSpawnerCommands, f: &Handle<Font>, title: &str, aside: &str, says: Option<&str>) {
    p.spawn(Node { align_items: AlignItems::Baseline, column_gap: Val::Px(10.0), margin: UiRect::bottom(Val::Px(4.0)), ..default() }).with_children(|h| {
        let mut t = h.spawn(ui::text(f, title, 22.0, INK));
        if let Some(says) = says {
            t.insert(tip(title, says));
        }
        h.spawn(ui::text(f, aside, 14.0, MUTED));
    });
}

fn go_on_card(row: &mut ChildSpawnerCommands, f: &Handle<Font>, page: &Page, now: u64) {
    row.spawn((
        ui::card(Node { flex_direction: FlexDirection::Column, width: Val::Px(720.0), max_width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(22.0), Val::Px(18.0)), row_gap: Val::Px(4.0), border_radius: BorderRadius::all(Val::Px(18.0)), min_height: Val::Px(0.0), ..default() }),
        Screen::Load,
        Fits::GoOn,
        RelativeCursorPosition::default(),
    ))
    .with_children(|c| {
        let card = c.target_entity();
        let n = page.saves.len();
        heading(c, f, "Load game", &match n { 0 => String::new(), 1 => "1 game".to_string(), n => format!("{n} games, newest first") }, Some(GO_ON_SAYS));
        if n == 0 {
            c.spawn(ui::text(f, "No saved games yet.", 15.0, MUTED));
            c.spawn(ui::text(f, "Start a new game. Progress saves automatically.", 15.0, MUTED));
            return;
        }
        ui::scroll_list(c, card, Node { flex_grow: 1.0, flex_shrink: 1.0, ..default() }, Node { flex_grow: 1.0, row_gap: Val::Px(3.0), padding: UiRect::right(Val::Px(ui::THUMB_ROOM)), ..default() }, SaveList, |list| {
            for (i, s) in page.saves.iter().enumerate() {
                save_row(list, f, i, s, now, None, page.deleting == Some(i));
            }
        });
        c.spawn((ui::text(f, "Click a name to rename it. Enter saves the name. Escape cancels.", 12.5, MUTED), Node { margin: UiRect::top(Val::Px(6.0)), ..default() }));
    });
}

/// What the row of a saved game whose planet is not stored yet says of it.
pub const FIRST_OPEN: &str = "planet needs generating";

/// Lay the list of saved games again, with their pictures: when the page
/// opens, and after a game is deleted or copied.
fn relist_saves(mut commands: Commands, mut page: ResMut<Page>, font: Res<UiFont>, lists: Query<Entity, With<SaveList>>, mut images: ResMut<Assets<Image>>, mut thumbs: Local<Vec<(std::path::PathBuf, u64, Handle<Image>)>>) {
    if !page.relist || lists.is_empty() {
        return;
    }
    page.relist = false;
    let now = saves::now();
    // (a picture is made into an image once, and kept while its save is listed)
    thumbs.retain(|(path, when, _)| page.saves.iter().any(|s| &s.path == path && s.when == *when));
    let rows: Vec<(usize, Listed, Option<Handle<Image>>)> = page
        .saves
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let have = thumbs.iter().find(|(p, w, _)| p == &s.path && *w == s.when).map(|t| t.2.clone());
            let thumb = have.or_else(|| {
                use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
                let png = s.picture.as_ref()?;
                let image = Image::from_buffer(png, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::default()).ok()?;
                let h = images.add(image);
                thumbs.push((s.path.clone(), s.when, h.clone()));
                Some(h)
            });
            (i, s.clone(), thumb)
        })
        .collect();
    let (f, deleting) = (font.0.clone(), page.deleting);
    for e in &lists {
        commands.entity(e).despawn_children();
        commands.entity(e).with_children(|list| {
            for (i, s, thumb) in &rows {
                save_row(list, &f, *i, s, now, thumb.clone(), deleting == Some(*i));
            }
        });
    }
}

fn save_row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, i: usize, s: &Listed, now: u64, thumb: Option<Handle<Image>>, deleting: bool) {
    // (its island, where its name is not the island's own)
    let island = ui::island_name(s.seed);
    let mut details = if s.name == island { vec![] } else { vec![island] };
    details.extend([save_date(s), format!("{} people", crate::ui::thousands(s.people as f32)), format!("to {}", s.to)]);
    if s.start == "landfall" {
        details.push("Landfall".into());
    }
    if !s.switches.plain() {
        details.push("Custom rules".into());
    }
    // where its island's settings differ from the usual island's
    details.extend(saves::island_words(&s.island, s.start));
    // a game of an earlier version whose planet this version makes anew, and a game whose
    // planet is not stored yet, which the first Go on makes (a minute or more: `go`)
    if let Some(version) = &s.anew {
        details.push(format!("version {version}"));
    }
    if s.unmade() {
        details.push(FIRST_OPEN.to_string());
    }
    // a game this version does not go on with says why, and nothing else
    let go_on = if let Some(why) = s.refused {
        details = vec![saves::sentence(why)];
        "Unavailable"
    } else {
        "Resume"
    };
    p.spawn((
        Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(10.0)), flex_shrink: 0.0, ..default() },
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        Interaction::default(),
        FocusPolicy::Block,
        ui::RowHover { open: false },
        Focusable(Focus::Save(i)),
        Press::GoOn(i),
    ))
    .with_children(|row| {
        // its picture, taken of the window as it was saved (none for a game saved with no window)
        let frame = Node { width: Val::Px(THUMB_W), height: Val::Px(THUMB_W * 9.0 / 16.0), margin: UiRect::right(Val::Px(12.0)), border_radius: BorderRadius::all(Val::Px(6.0)), flex_shrink: 0.0, ..default() };
        match thumb {
            Some(h) => {
                row.spawn((ImageNode::new(h), frame));
            }
            None => {
                row.spawn((frame, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.06))));
            }
        }
        row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(1.0), flex_grow: 1.0, ..default() }).with_children(|l| {
            l.spawn(Node { column_gap: Val::Px(8.0), align_items: AlignItems::Baseline, ..default() }).with_children(|t| {
                // its name: a click there types another in its place, a click elsewhere on the row goes on
                t.spawn((ui::text(f, &s.name, 17.0, INK), Interaction::default(), FocusPolicy::Block, Press::Rename(i), SaveTitle(i)));
            });
            l.spawn(ui::text(f, &details.join(" \u{00b7} "), 13.5, MUTED));
        });
        row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: Val::Px(2.0), ..default() }).with_children(|r| {
            r.spawn(ui::text(f, &ago(s.when, now), 13.5, MUTED));
            r.spawn(Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|b| {
                // copy and delete: small words beside the button that goes on
                for (word, press) in [("Copy", Press::KeepCopy(i)), (if deleting { "Delete? Press again" } else { "Delete" }, Press::Delete(i))] {
                    let ink = if deleting && matches!(press, Press::Delete(_)) { Color::srgb(0.7, 0.15, 0.1) } else { MUTED };
                    b.spawn((Node { padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)), ..default() }, Interaction::default(), FocusPolicy::Block, ui::Hoverable, BackgroundColor(Color::NONE), press)).with_children(|w| {
                        w.spawn(ui::text(f, word, 13.0, ink));
                    });
                }
                b.spawn((Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(9.0)), ..default() }, BackgroundColor(if s.refused.is_some() { MUTED } else { CHOSEN }))).with_children(|b| {
                    b.spawn(ui::text(f, go_on, 13.5, Color::WHITE));
                });
            });
        });
    });
}

/// What New Planet's tooltip says.
pub const NEW_PLANET_SAYS: &str = "Make a planet of your own from another number. The globe opens on it to choose its region and knobs.";

/// What the line under the row of planets says.
pub const READY_HINT: &str = "Each opens on the globe, where Start here begins it.";

/// A ready planet's round chip, by its place in carried.rs `READY`; None is New Planet's.
#[derive(Component)]
struct ReadyDisc(Option<usize>);

/// New Planet's plus, white on its chip while it is lit.
#[derive(Component)]
struct PlusSign;

/// The row of ready-made planets at the head of the new game's card, each a round chip with its
/// name under it, and last New Planet, an empty one with a plus, for a planet of one's own (Lexi,
/// 16 December 2026: "I want to be able to boot up the game from a new download and have these five
/// choices be easy to pick (we should give them all an icon each later in the shape of a circle)
/// and the last one be an empty icon with a plus labelled "New Planet" or similar for making your
/// own. I should be able to hop into a game immediately if I so choose"). The globe is the one
/// planet screen (Stella, 20 December 2026: "planet generator should always be the globe/flat
/// view"), so the row leads into it: a click on a chip, or Enter on it, puts the page on that
/// planet and opens it on the globe (`open_globe`), where Start here begins its game, at once, as a
/// release carries each ready planet's region (carried.rs); New Planet draws a number of one's own
/// and opens it there. The chips are plain until each has its icon; the one the page is on is lit,
/// as a chosen chip is, and New Planet is lit on a planet of one's own.
fn planet_row(c: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    let ready = &crate::carried::READY;
    c.spawn(Node { margin: UiRect::vertical(Val::Px(6.0)), justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|row| {
        for i in 0..=ready.len() {
            let r = ready.get(i);
            let (focus, press) = if r.is_some() { (Focus::Ready(i), Press::Ready(i)) } else { (Focus::NewPlanet, Press::NewPlanet) };
            let (name, says) = r.map_or(("New Planet", NEW_PLANET_SAYS), |r| (r.name, r.says));
            // a ready planet's tooltip says what its region can make (can_make.rs)
            let mut chip_tip = tip(name, says);
            if let Some(said) = r.and_then(|r| Island::parse(r.knobs).ok().and_then(|i| can_make::carried(r.seed, &i))) {
                let mut body = (*chip_tip.body).clone();
                body.rows = std::iter::once(("Can make".to_string(), format!("{} of {} goods", said.can, said.of)))
                    .chain(said.lacks.iter().take(3).map(|(w, n)| (format!("No {w}"), crate::clock::count(*n, "good"))))
                    .map(|(a, b)| (crate::words::plain(a), crate::words::plain(b)))
                    .collect();
                chip_tip.body = std::sync::Arc::new(body);
            }
            row.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(5.0), width: Val::Px(80.0), ..default() }, Interaction::default(), FocusPolicy::Block, press, chip_tip))
                .with_children(|ch| {
                    ch.spawn((
                        Node { width: Val::Px(50.0), height: Val::Px(50.0), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                        BackgroundColor(BTN),
                        BorderColor::all(Color::NONE),
                        Focusable(focus),
                        ReadyDisc(r.map(|_| i)),
                    ))
                    .with_children(|d| {
                        if r.is_none() {
                            d.spawn((ui::text(f, "+", 26.0, INK), PlusSign));
                        }
                    });
                    // (on one line, as every name in the row: "Average world" is a little wider than its chip's place)
                    ch.spawn((ui::text(f, name, 12.5, INK), TextLayout::default().with_no_wrap()));
                });
        }
    });
    c.spawn(Node { margin: UiRect::bottom(Val::Px(6.0)), ..default() }).with_children(|h| {
        h.spawn(ui::text(f, READY_HINT, 12.5, MUTED));
    });
}

/// Light the ready planet the page is on, or New Planet on a planet of one's own.
fn draw_ready(page: Res<Page>, mut discs: Query<(&ReadyDisc, &mut BackgroundColor)>, mut plus: Query<&mut TextColor, With<PlusSign>>) {
    if !page.is_changed() {
        return;
    }
    let on = page.choices.ready();
    let lit = |d: Option<usize>| match d {
        Some(_) => on == d,
        None => on.is_none(),
    };
    for (d, mut b) in &mut discs {
        let colour = if lit(d.0) { CHOSEN } else { BTN };
        if b.0 != colour {
            b.0 = colour;
        }
    }
    for mut t in &mut plus {
        t.0 = if lit(None) { Color::WHITE } else { INK };
    }
}

fn new_card(row: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    row.spawn(ui::card(Node { flex_direction: FlexDirection::Column, width: Val::Px(540.0), padding: UiRect::axes(Val::Px(22.0), Val::Px(18.0)), row_gap: Val::Px(2.0), border_radius: BorderRadius::all(Val::Px(18.0)), flex_shrink: 0.0, ..default() })).with_children(|c| {
        heading(c, f, "New game", "From 1750", None);
        planet_row(c, f);
        for field in Field::NEW {
            field_row(c, f, field);
            // what the planet's region can make, under the planet (can_make.rs)
            if field == Field::Seed {
                can_make::row(c, f);
            }
        }
        c.spawn(Node { margin: UiRect::top(Val::Px(10.0)), column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|b| {
            b.spawn((
                Node { padding: UiRect::axes(Val::Px(26.0), Val::Px(9.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(13.0)), ..default() },
                BackgroundColor(CHOSEN),
                BorderColor::all(Color::NONE),
                Interaction::default(),
                FocusPolicy::Block,
                Focusable(Focus::Begin),
                Press::Begin,
            ))
            .with_children(|t| {
                t.spawn(ui::text(f, "Start game", 18.0, Color::WHITE));
            });
            b.spawn(ui::text(f, "Saves automatically", 13.5, MUTED));
            // the planet and its region, seen and picked on the globe (globe.rs)
            b.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Globe), Press::Globe))
                .with_children(|t| { t.spawn((ui::text(f, "On the globe", 14.0, INK), tip("On the globe", globe::GLOBE_SAYS))); });
        });
    });
}

/// A field: its label, its options or its value with - and +, and its line.
fn field_row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, field: Field) {
    p.spawn((
        Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(10.0)), row_gap: Val::Px(1.0), flex_shrink: 0.0, ..default() },
        BorderColor::all(Color::NONE),
        Interaction::default(),
        Focusable(Focus::Field(field)),
        FieldRow(field),
        Fits::Field,
    ))
    .with_children(|r| {
        r.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|line| {
            line.spawn((Node { width: Val::Px(84.0), flex_shrink: 0.0, ..default() },)).with_children(|l| {
                l.spawn((ui::text(f, field.label(), 14.5, MUTED), tip(field.label(), field.says())));
            });
            line.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), ..default() }, FieldBox(field)));
        });
        r.spawn((ui::text(f, "", 13.0, MUTED), Node { margin: UiRect::left(Val::Px(94.0)), ..default() }, FieldLine(field)));
    });
}

/// What a field shows (`lay_field`), in a word: it is laid again only when this changes.
fn shown_in(field: Field, c: &Choices, typing: Option<&str>) -> String {
    if field.laid_out() {
        format!("{:?} {:?}", c.options(field).0, c.lit(field))
    } else {
        format!("{} {typing:?}", c.value(field))
    }
}

/// A field's options as chips, or its value between - and +.
fn lay_field(p: &mut ChildSpawnerCommands, f: &Handle<Font>, field: Field, c: &Choices, typing: Option<&str>) {
    let chip = |p: &mut ChildSpawnerCommands, label: &str, on: bool, press: Press| {
        p.spawn((
            Node { padding: UiRect::axes(Val::Px(11.0), Val::Px(4.0)), border_radius: BorderRadius::all(Val::Px(9.0)), ..default() },
            BackgroundColor(if on { CHOSEN } else { BTN }),
            Interaction::default(),
            FocusPolicy::Block,
            press,
        ))
        .with_children(|b| {
            b.spawn(ui::text(f, label, 14.5, if on { Color::WHITE } else { INK }));
        });
    };
    if field.laid_out() {
        let (names, lit) = (c.options(field).0, c.lit(field));
        for (i, name) in names.iter().enumerate() {
            chip(p, name, lit.get(i).copied().unwrap_or(false), Press::Pick(field, i));
        }
        if field == Field::Start && names.len() == 1 {
            p.spawn(ui::text(f, "more starts to come", 13.0, MUTED));
        }
    } else {
        let step = |p: &mut ChildSpawnerCommands, label: &str, by: i32| {
            p.spawn((Node { width: Val::Px(28.0), justify_content: JustifyContent::Center, padding: UiRect::vertical(Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(9.0)), ..default() }, BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Press::Step(field, by)))
                .with_children(|b| {
                    b.spawn(ui::text(f, label, 15.0, INK));
                });
        };
        step(p, "\u{2212}", -1);
        let (width, size, ink) = match field {
            Field::Size => (118.0, 17.0, INK),
            _ => (64.0, 17.0, INK),
        };
        let mut value = p.spawn(Node { min_width: Val::Px(width), justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(7.0)), padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)), ..default() });
        match typing {
            // the number as typed so far, with a mark where the next figure goes
            Some(t) => {
                value.insert((BorderColor::all(CHOSEN), BackgroundColor(Color::WHITE))).with_children(|v| {
                    v.spawn(ui::text(f, &format!("{t}|"), size, CHOSEN));
                });
            }
            None => {
                // a value that takes a number is a button: pressed, a number is typed in its place
                if Choices::typed(field) {
                    value.insert((BorderColor::all(Color::NONE), BackgroundColor(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, ui::ClearAtRest, Press::Type(field), tip("Type a number", "Click to type a value. Enter or Tab applies it. Escape cancels the change.")));
                }
                value.with_children(|v| {
                    v.spawn(ui::text(f, &c.value(field), size, ink));
                });
            }
        }
        step(p, "+", 1);
        if field == Field::Seed {
            p.spawn((Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(9.0)), margin: UiRect::left(Val::Px(6.0)), ..default() }, BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Draw), Press::Draw))
                .with_children(|b| {
                    b.spawn(ui::text(f, "Randomise", 14.0, INK));
                });
        }
    }
}

fn ui_button() -> Node {
    Node { padding: UiRect::axes(Val::Px(11.0), Val::Px(4.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(10.0)), column_gap: Val::Px(7.0), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }
}

fn foot_button(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, focus: Focus, press: Press) {
    p.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(focus), press)).with_children(|b| {
        b.spawn(ui::text(f, label, 14.0, INK));
    });
}

// ------------------------------------------------------------------ what the page does

/// The pointer over something gives it the focus, so that the command line
/// at the foot says what a click there would start.
fn pointer(mut page: ResMut<Page>, q: Query<(&Interaction, &Focusable), Changed<Interaction>>) {
    // The pending save is identified by its focused row. Hovering elsewhere
    // must not skip the wait for its planet or change the launch command.
    if page.go.is_some() {
        return;
    }
    for (i, f) in &q {
        if *i == Interaction::Hovered && page.focus != f.0 {
            page.focus = f.0;
        }
    }
}

/// A click on a chip, a step, a saved game or a button.
fn presses(mut page: ResMut<Page>, q: Query<(&Interaction, &Press), Changed<Interaction>>) {
    for (i, press) in &q {
        if *i == Interaction::Pressed && page.go.is_none() {
            act(&mut page, *press);
        }
    }
}

/// Put in the saved game's name being typed, if any: kept by when its game began (`saves::names_in`),
/// and the list read again. Nothing typed leaves the name as it was; its own name typed again (the
/// island's) lets it follow its own again.
fn name_in(page: &mut Page) {
    let Some((i, typed)) = page.naming.take() else { return };
    let typed = typed.trim().to_string();
    let Some(s) = page.saves.get(i) else { return };
    if typed.is_empty() {
        return;
    }
    let own = saves::save_name(None, s.seed);
    let folder = saves::folder();
    match saves::set_name(&folder, s.started, if typed == own { "" } else { &typed }) {
        Ok(()) => {
            let at = s.path.clone();
            page.saves = saves::listed_in(&folder);
            // (the list keeps its order: naming a game does not write it)
            if let Some(j) = page.saves.iter().position(|x| x.path == at) {
                page.focus = Focus::Save(j);
            }
        }
        Err(e) => page.said = Some(format!("Could not save the name. {}", saves::plainly(&e))),
    }
}

/// Each saved game's name on its row: as typed, with a mark where the next letter goes, while it
/// is typed there, and else as it stands; in the page's blue under the pointer, to say a click
/// does something there.
fn save_titles(page: Res<Page>, mut titles: Query<(&mut Text, &mut TextColor, &Interaction, &SaveTitle)>) {
    for (mut t, mut ink, hover, title) in &mut titles {
        let typing = page.naming.as_ref().filter(|(i, _)| *i == title.0).map(|(_, typed)| format!("{typed}|"));
        let want = typing.clone().unwrap_or_else(|| page.saves.get(title.0).map_or(String::new(), |s| s.name.clone()));
        if t.0 != want {
            t.0 = want;
        }
        let colour = if typing.is_some() || *hover != Interaction::None { CHOSEN } else { INK };
        if ink.0 != colour {
            ink.0 = colour;
        }
    }
}

/// The keyboard takes figures, a point and a sign.
fn type_number(field: Field, text: &mut String, input: &str) {
    for ch in input.chars() {
        let sign = text.is_empty() && matches!(ch, '+' | '-' | '\u{2212}');
        let _ = field;
        if text.len() < 12 && (ch.is_ascii_digit() || ch == '.' || sign) {
            text.push(ch);
        }
    }
}

/// Put in the number being typed, if any, and say what became of it.
fn put_in(page: &mut Page) {
    if let Some((f, typed)) = page.typing.take() {
        if typed.trim().is_empty() {
            return;
        }
        page.said = match page.choices.type_in(f, &typed) {
            Ok(said) => said,
            Err(why) => Some(format!("{why}.")),
        };
    }
}

fn act(page: &mut Page, press: Press) {
    // a press anywhere puts in what was being typed (a press on the field being typed leaves it be)
    if !matches!((press, &page.typing), (Press::Type(f), Some((t, _))) if f == *t) {
        put_in(page);
    }
    // and lets a saved game's name being typed go (a press on that name leaves it be); a press on
    // a saved game's row then only does that, and does not go on with it
    let was_naming = page.naming.is_some();
    if !matches!((press, &page.naming), (Press::Rename(i), Some((n, _))) if i == *n) {
        page.naming = None;
        if was_naming && matches!(press, Press::GoOn(_)) {
            return;
        }
    }
    match press {
        Press::Type(f) => {
            if page.typing.is_none() {
                page.typing = Some((f, String::new()));
                page.said = None;
            }
            page.focus = Focus::Field(f);
        }
        Press::Step(f, by) => {
            page.choices.step(f, by);
            page.focus = Focus::Field(f);
        }
        Press::Pick(f, i) => {
            page.choices.set(f, i);
            page.focus = Focus::Field(f);
        }
        Press::Rename(i) => {
            // (begun empty, as a number typed on the page is: Enter with nothing typed leaves the name)
            if page.naming.is_none() {
                page.naming = Some((i, String::new()));
            }
            page.focus = Focus::Save(i);
            return;
        }
        Press::KeepCopy(i) => {
            page.focus = Focus::Save(i);
            page.deleting = None;
            if let Some(s) = page.saves.get(i).cloned() {
                let folder = saves::folder();
                match saves::copy_save(&folder, &s) {
                    Ok(_) => page.saves = saves::listed_in(&folder),
                    Err(e) => page.said = Some(format!("Could not copy the game. {e}")),
                }
            }
            page.relist = true;
            return;
        }
        Press::Delete(i) => {
            page.focus = Focus::Save(i);
            if page.deleting != Some(i) {
                page.deleting = Some(i);
            } else if let Some(s) = page.saves.get(i).cloned() {
                page.deleting = None;
                match saves::delete_save(&s) {
                    Ok(()) => {
                        page.saves = saves::listed_in(&saves::folder());
                        page.focus = if page.saves.is_empty() { Focus::Back } else { Focus::Save(i.min(page.saves.len() - 1)) };
                    }
                    Err(e) => page.said = Some(format!("Could not delete the game. {e}")),
                }
            }
            page.relist = true;
            return;
        }
        Press::GoOn(i) => {
            page.focus = Focus::Save(i);
            // (a game on a land this version no longer makes is said, not started)
            match page.saves.get(i).and_then(|s| s.refused) {
                Some(why) => page.said = Some(saves::sentence(why)),
                None => page.go = Some(page.args()),
            }
        }
        Press::Ready(i) => {
            // (into the globe, the one planet screen, where Start here begins it)
            if choose_ready(page, i) {
                page.open_globe = true;
            }
        }
        Press::NewPlanet => {
            // a planet of one's own: another number, none of the ready ones, its settings as the
            // planet comes, opened on the globe to choose a region and turn its knobs
            draw_another(page);
            while crate::carried::READY.iter().any(|r| r.seed == page.choices.seed) {
                draw_another(page);
            }
            let old = &page.choices.island;
            page.choices.island = Island { globe: old.globe, people: old.people, towns: old.towns, density: old.density, ..Island::default() };
            page.focus = Focus::NewPlanet;
            page.open_globe = true;
        }
        Press::Draw => {
            draw_another(page);
            page.focus = Focus::Draw;
        }
        Press::Menu(item) => {
            if !page.enabled(item) {
                return;
            }
            match item {
                Focus::Start => page.show(Screen::NewGame),
                Focus::Continue => {
                    if let Some(i) = page.latest() {
                        act(page, Press::GoOn(i));
                    }
                }
                Focus::Load => page.show(Screen::Load),
                Focus::Settings => page.show(Screen::Settings),
                Focus::Credits => page.show(Screen::Credits),
                Focus::Back => {
                    let remember = page.screen == Screen::Settings && matches!(page.mode, Mode::Window);
                    page.show(Screen::Home);
                    if remember {
                        let path = kept_at();
                        if let Err(e) = std::fs::create_dir_all(saves::folder()).and_then(|_| std::fs::write(path, page.choices.to_text())) {
                            page.said = Some(format!("Could not keep the settings. {}", saves::plainly(&e)));
                        }
                    }
                }
                _ => {}
            }
        }
        Press::Begin => {
            page.focus = Focus::Begin;
            begin(page);
        }
        Press::BeginAnyway => {
            page.confirm = None;
            page.go = Some(page.choices.args());
        }
        Press::KeepIt => page.confirm = None,
        // (the globe is opened by globe.rs, and the page is left as it is)
        Press::Globe => page.focus = Focus::Globe,
        Press::Notes => {
            let dir = saves::notes();
            let _ = std::fs::create_dir_all(&dir);
            if let Err(e) = open_folder(&dir) {
                page.said = Some(format!("The folder could not be opened: {}", saves::plainly(&e)));
            }
        }
        Press::Showcase => page.go = Some(showcase_args(&page.choices)),
    }
}

/// Another planet: any number is one, so a number from the clock will do.
/// The page put on ready planet `i` (carried.rs `READY`), as a release carries it: its number and
/// knobs and none of the land's settings, in the region it chooses itself or its knobs put by hand;
/// the people's settings are no part of the planet and are kept. False where there is no such planet.
fn choose_ready(page: &mut Page, i: usize) -> bool {
    let Some(r) = crate::carried::READY.get(i) else { return false };
    page.choices.seed = r.seed;
    let old = &page.choices.island;
    page.choices.island = Island { globe: old.globe, people: old.people, towns: old.towns, density: old.density, ..Island::parse(r.knobs).unwrap_or_default() };
    page.focus = Focus::Ready(i);
    true
}

fn draw_another(page: &mut Page) {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() as u64);
    let mut seed = 1 + (nanos / 7 + page.choices.seed * 7_919) % 999;
    if seed == page.choices.seed {
        seed = seed % 999 + 1;
    }
    page.choices.seed = seed;
}

/// The new game begun, unless a saved game of the same planet is where it would be kept: then the
/// page asks first (Lexi 85; only somebody at the page is asked: a picture of it begins as it always
/// did).
fn begin(page: &mut Page) {
    match page.clash().filter(|_| matches!(page.mode, Mode::Window)) {
        Some(i) => page.confirm = Some(i),
        None => page.go = Some(page.choices.args()),
    }
}

/// The showcase island's command line: the window as the page has it.
fn showcase_args(choices: &Choices) -> Vec<String> {
    let mut v = vec!["--showcase".to_string()];
    if choices.size != SIZE {
        v.extend(["--size".to_string(), format!("{}x{}", choices.size.0, choices.size.1)]);
    }
    v
}

/// The keys: Up, Down and Tab move through the page; Left and Right change
/// what has the focus; Enter (or Space) starts what is lit or presses a
/// button; Escape goes back, or quits. A card open over the page (What's
/// new, the backlog) has the keys to itself, and Escape closes it.
fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut page: ResMut<Page>,
    wn: Res<crate::whats_new::WhatsNew>,
    backlog: Res<crate::backlog_seen::BacklogCard>,
    mut buttons: Query<(&Focusable, &mut Interaction)>,
    mut globe_open: MessageWriter<globe::Open>,
) {
    use bevy::input::keyboard::Key;
    // (read every frame, so that keys pressed before a number was begun are not taken for it)
    let typed: Vec<_> = typed.read().filter(|k| k.state.is_pressed()).map(|k| k.logical_key.clone()).collect();
    if wn.open || backlog.open || page.go.is_some() {
        return;
    }
    // while the page asks, Enter begins all the same and Escape does not
    if page.confirm.is_some() {
        if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
            act(&mut page, Press::BeginAnyway);
        } else if keys.just_pressed(KeyCode::Escape) {
            act(&mut page, Press::KeepIt);
        }
        return;
    }
    // a saved game's name being typed takes the keyboard: letters, figures, spaces and a few marks,
    // Backspace, Enter to put it in, Escape to let it go
    if page.naming.is_some() {
        for k in typed {
            match k {
                Key::Character(c) => {
                    if let Some((_, t)) = page.naming.as_mut() {
                        for ch in c.chars().filter(|ch| ch.is_alphanumeric() || " -'.,&!?()".contains(*ch)) {
                            if t.chars().count() < saves::NAME_LONGEST {
                                t.push(ch);
                            }
                        }
                    }
                }
                Key::Space => {
                    if let Some((_, t)) = page.naming.as_mut() {
                        if t.chars().count() < saves::NAME_LONGEST {
                            t.push(' ');
                        }
                    }
                }
                Key::Backspace => {
                    if let Some((_, t)) = page.naming.as_mut() {
                        t.pop();
                    }
                }
                Key::Enter => {
                    name_in(&mut page);
                    break;
                }
                Key::Escape => {
                    page.naming = None;
                    break;
                }
                _ => {}
            }
        }
        return;
    }
    // a number being typed takes the keyboard: a sign, figures and units, Backspace, Enter or Tab to
    // put it in, Escape to let it go
    if page.typing.is_some() {
        for k in typed {
            match k {
                Key::Character(c) => {
                    if let Some((field, t)) = page.typing.as_mut() {
                        type_number(*field, t, &c);
                    }
                }
                Key::Backspace => {
                    if let Some((_, t)) = page.typing.as_mut() {
                        t.pop();
                    }
                }
                Key::Enter | Key::Tab => {
                    put_in(&mut page);
                    break;
                }
                Key::Escape => {
                    page.typing = None;
                    break;
                }
                _ => {}
            }
        }
        return;
    }
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if keys.just_pressed(KeyCode::ArrowDown) || (keys.just_pressed(KeyCode::Tab) && !shift) {
        page.move_focus(1);
    }
    if keys.just_pressed(KeyCode::ArrowUp) || (keys.just_pressed(KeyCode::Tab) && shift) {
        page.move_focus(-1);
    }
    for (key, by) in [(KeyCode::ArrowLeft, -1), (KeyCode::ArrowRight, 1)] {
        if keys.just_pressed(key) {
            match page.focus {
                Focus::Field(f) => page.choices.step(f, by),
                // (along the row of planets, New Planet last)
                Focus::Ready(_) | Focus::NewPlanet => {
                    let at = match page.focus {
                        Focus::Ready(i) => i as i32,
                        _ => crate::carried::READY.len() as i32,
                    };
                    let to = (at + by).clamp(0, crate::carried::READY.len() as i32) as usize;
                    page.focus = if to < crate::carried::READY.len() { Focus::Ready(to) } else { Focus::NewPlanet };
                }
                _ => {}
            }
        }
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        match page.focus {
            Focus::Save(i) => act(&mut page, Press::GoOn(i)),
            // a ready planet: chosen, and opened on the globe, as a click on its chip does
            Focus::Ready(i) => act(&mut page, Press::Ready(i)),
            Focus::NewPlanet => act(&mut page, Press::NewPlanet),
            Focus::Field(_) if page.screen == Screen::Settings => act(&mut page, Press::Menu(Focus::Back)),
            Focus::Field(_) | Focus::Begin => act(&mut page, Press::Begin),
            f @ (Focus::Start | Focus::Load | Focus::Continue | Focus::Settings | Focus::Credits | Focus::Back) => act(&mut page, Press::Menu(f)),
            Focus::Draw => act(&mut page, Press::Draw),
            Focus::Globe => {
                globe_open.write(globe::Open);
            }
            Focus::Showcase => act(&mut page, Press::Showcase),
            Focus::Notes => act(&mut page, Press::Notes),
            // the game's own cards open as their buttons are pressed
            f @ (Focus::WhatsNew | Focus::Backlog) => {
                for (b, mut i) in &mut buttons {
                    if b.0 == f {
                        *i = Interaction::Pressed;
                    }
                }
            }
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        if page.screen == Screen::Home {
            page.go = Some(Vec::new());
        } else {
            act(&mut page, Press::Menu(Focus::Back));
        }
    }
}

/// Update each field, its line and the keyboard focus.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    page: Res<Page>,
    font: Res<UiFont>,
    boxes: Query<(Entity, &FieldBox)>,
    mut lines: Query<(&mut Text, &FieldLine), Without<SaidText>>,
    mut said: Query<(&mut Text, &mut Node), With<SaidText>>,
    mut rows: Query<(&mut Node, &FieldRow), Without<SaidText>>,
    mut rings: Query<(&Focusable, &mut BorderColor)>,
    mut confirm: Query<&mut Node, (With<ConfirmCard>, Without<SaidText>, Without<FieldRow>)>,
    mut confirm_text: Query<&mut Text, (With<ConfirmText>, Without<SaidText>, Without<FieldLine>)>,
    mut laid: Local<std::collections::HashMap<Entity, String>>,
) {
    if !page.is_changed() {
        return;
    }
    for mut n in &mut confirm {
        n.display = if page.confirm.is_some() { Display::Flex } else { Display::None };
    }
    if let Some(i) = page.confirm {
        for mut t in &mut confirm_text {
            t.0 = page.clash_words(i);
        }
    }
    let f = &font.0;
    // a field laid again only where what it shows has changed: laid again whenever the page
    // changed (the pointer going from one row to the next moves the focus), every field's value
    // under the pointer was made anew and lost its hover, and the settings flickered (Lexi 115)
    for (e, b) in &boxes {
        let (field, c) = (b.0, &page.choices);
        let typing = page.typing.as_ref().filter(|(t, _)| *t == field).map(|(_, s)| s.clone());
        let shows = shown_in(field, c, typing.as_deref());
        if laid.get(&e) == Some(&shows) {
            continue;
        }
        laid.insert(e, shows);
        commands.entity(e).despawn_children();
        let c = c.clone();
        commands.entity(e).with_children(|p| lay_field(p, f, field, &c, typing.as_deref()));
    }
    laid.retain(|e, _| boxes.contains(*e));
    for (mut t, l) in &mut lines {
        t.0 = page.choices.line(l.0);
    }
    for (mut t, mut n) in &mut said {
        t.0 = page.said.clone().unwrap_or_default();
        n.display = if page.said.is_some() { Display::Flex } else { Display::None };
    }
    for (mut n, r) in &mut rows {
        let display = if r.0.shown(&page.choices) { Display::Flex } else { Display::None };
        if n.display != display {
            n.display = display;
        }
    }
    for (fo, mut b) in &mut rings {
        *b = BorderColor::all(if fo.0 == page.focus { FOCUS } else { Color::NONE });
    }
}

/// Only the active screen takes up space or accepts input.
fn draw_screens(page: Res<Page>, mut q: Query<(&mut Node, Option<&Screen>, Has<menu::Back>), Or<(With<Screen>, With<menu::Back>)>>) {
    if !page.is_changed() {
        return;
    }
    for (mut node, screen, back) in &mut q {
        let visible = if back { page.screen != Screen::Home } else { screen == Some(&page.screen) };
        let display = if visible { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}


/// The count of what is new on What's new's button, once the devlog is read;
/// the game's chip for it, which stands at the map's top left in a game, is not shown here (whats_new.rs `chip_shown`).
fn news_count(wn: Res<crate::whats_new::WhatsNew>, mut count: Query<(&mut Node, &Children), With<NewCount>>, mut texts: Query<&mut Text>, mut done: Local<bool>) {
    if *done || !wn.ready {
        return;
    }
    *done = true;
    for (mut n, children) in &mut count {
        n.display = if wn.count > 0 { Display::Flex } else { Display::None };
        for c in children.iter() {
            if let Ok(mut t) = texts.get_mut(c) {
                t.0 = wn.count.to_string();
            }
        }
    }
}

/// Say once how long the page took to be laid out from the program's start.
fn up_after(page: Res<Page>, root: Query<&ComputedNode, With<Root>>, mut said: Local<bool>) {
    if *said || !root.iter().any(|n| n.size().x > 0.0) {
        return;
    }
    *said = true;
    eprintln!("the start page is up {:.2} s after the program started", page.t0.elapsed().as_secs_f32());
}

/// Begin what was chosen, in this window (loading.rs); or close.
fn go(page: ResMut<Page>, mut exit: MessageWriter<AppExit>, shooting: Option<Res<Shooting>>, mut loading: ResMut<crate::loading::Loading>, mut next: ResMut<NextState<crate::program::Program>>, mut begun: Local<Option<Vec<String>>>) {
    // a picture's page is pressed by its own system, when the picture is taken
    if shooting.is_some() {
        return;
    }
    let Some(args) = page.go.clone() else {
        *begun = None;
        return;
    };
    if args.is_empty() {
        eprintln!("the start page is closed");
        exit.write(AppExit::Success);
        return;
    }
    // (once: the state changes at the next frame's start)
    if begun.as_ref() == Some(&args) {
        return;
    }
    *begun = Some(args.clone());
    eprintln!("the start page begins: {}", command_line(&program(), &args));
    // the choices are kept for next time, off the main thread (a fresh folder is made for them)
    let (path, text) = (kept_at(), page.choices.to_text());
    std::thread::spawn(move || {
        let _ = path.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(&path, text);
    });
    // (a saved game chosen from the list: its card need not ask again, game.rs `direct_resume`)
    let from_menu = load_path(&args).is_some();
    crate::loading::begin(&mut loading, &mut next, args, from_menu);
}

/// The saved game a command line goes on with (`--load FILE`).
fn load_path(args: &[String]) -> Option<&str> {
    args.windows(2).find(|a| a[0] == "--load").map(|a| a[1].as_str())
}

/// Open a folder in the system's own window for files.
pub(crate) fn open_folder(dir: &std::path::Path) -> std::io::Result<()> {
    let cmd = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(cmd).arg(dir).spawn().map(|_| ())
}

// ------------------------------------------------------------------ a picture of the page

#[derive(Resource)]
struct Shooting {
    ask: PictureAsk,
    crop: Option<crate::Crop>,
    frames: u32,
    image: Option<Handle<Image>>,
    asked_at: Option<u32>,
    held: Option<std::time::Instant>,
    /// Begin pressed for the picture of the game (`begin`): back on the page, it did not begin
    begun: bool,
}

/// With nobody at the page: wait for it to be laid out, its font drawn, its
/// shaders made and What's new read, take its picture, and with `begin` press
/// Begin, starting the game it would start with a picture of its own.
#[allow(clippy::too_many_arguments)]
fn shoot(mut commands: Commands, mut s: ResMut<Shooting>, mut page: ResMut<Page>, wn: Res<crate::whats_new::WhatsNew>, waiting: Res<crate::PipelinesWaiting>, mut tips: ResMut<crate::tips::Tips>, mut exit: MessageWriter<AppExit>, mut loading: ResMut<crate::loading::Loading>, mut next: ResMut<NextState<crate::program::Program>>, can_make: Res<can_make::Row>) {
    s.frames += 1;
    // the pointer rests on a name, as a script's does (tips.rs), long enough for its tooltip to lock
    if tips.aim.is_none() {
        tips.aim = s.ask.tip.clone();
    }
    let Some(image) = s.image.clone() else { return };
    match s.asked_at {
        None => {
            let held = *s.held.get_or_insert_with(std::time::Instant::now);
            let pending = waiting.pending();
            // (and what the region can make, read on a thread for a planet not carried: can_make.rs)
            let ready = (wn.ready || held.elapsed().as_secs_f32() > 10.0) && pending == 0 && (s.ask.tip.is_none() || held.elapsed().as_secs_f32() > 2.5) && !can_make.pending();
            if s.frames < 20 || (!ready && held.elapsed().as_secs_f32() < 45.0) {
                return;
            }
            if let Some(parent) = std::path::Path::new(&s.ask.path).parent().filter(|p| !p.as_os_str().is_empty()) {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::remove_file(&s.ask.path);
            match s.crop {
                None => {
                    commands.spawn(Screenshot::image(image)).observe(save_to_disk(s.ask.path.clone()));
                }
                Some(crop) => {
                    let path = s.ask.path.clone();
                    commands.spawn(Screenshot::image(image)).observe(move |c: On<bevy::render::view::screenshot::ScreenshotCaptured>| crate::write_pictures(&path, std::slice::from_ref(&c.image), Some(crop)));
                }
            }
            s.asked_at = Some(s.frames);
        }
        Some(at) => {
            let there = std::path::Path::new(&s.ask.path).exists();
            if !there && s.frames < at + 300 {
                return;
            }
            if !there {
                eprintln!("the picture of the start page was not written: {}", s.ask.path);
                exit.write(AppExit::from_code(1));
                return;
            }
            eprintln!("the start page's picture is in {} ({:.1} s after the program started)", s.ask.path, page.t0.elapsed().as_secs_f32());
            if s.ask.begin {
                // Begin, as a click would press it, with a picture of the game it begins beside the page's
                if s.begun {
                    eprintln!("the game the start page began did not take its picture: {}", page.said.clone().unwrap_or_default());
                    exit.write(AppExit::from_code(1));
                    return;
                }
                act(&mut page, Press::Begin);
                let mut args = page.go.clone().unwrap_or_default();
                let path = std::path::Path::new(&s.ask.path);
                let island = path.with_file_name(format!("{}-island.png", path.file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()));
                eprintln!("the start page begins: {} (and --shot {} for the picture)", command_line(&program(), &args), island.display());
                args.extend(["--shot".to_string(), island.to_string_lossy().into_owned()]);
                page.go = Some(args.clone());
                s.begun = true;
                crate::loading::begin(&mut loading, &mut next, args, false);
                return;
            }
            exit.write(AppExit::Success);
        }
    }
}

// ------------------------------------------------------------------ a game's way back

/// The help card's button that leaves the game for the start page.
#[derive(Component)]
pub struct OpenStartPage;

/// In a game: the help card's Start page, and the quit card's. The game is
/// saved as it is left (program.rs `end_playing`), and the menu comes up in
/// the same window.
pub fn game_plugin(app: &mut App) {
    app.add_systems(Update, back_to_page);
}

fn back_to_page(q: Query<&Interaction, (Changed<Interaction>, With<OpenStartPage>)>, mut next: ResMut<NextState<crate::program::Program>>) {
    if q.iter().any(|i| *i == Interaction::Pressed) {
        eprintln!("leaving the game for the start page");
        next.set(crate::program::Program::Menu);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of these choices and saves, at Begin, with nothing open, asked or typed, and the
    /// planet chosen.
    pub(super) fn page_of(choices: Choices, saves: Vec<Listed>) -> Page {
        Page { choices, saves, focus: Focus::Begin, screen: Screen::NewGame, said: None, mode: Mode::Window, typing: None, naming: None, go: None, confirm: None, t0: std::time::Instant::now(), deleting: None, relist: true, open_globe: false }
    }

    fn line(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn only_an_empty_line_or_the_pages_own_options_open_the_page() {
        let none: Vec<String> = Vec::new();
        let window = Some(Asked { mode: Mode::Window, size: None, crop: None });
        assert_eq!(wanted(&none, &none), Ok(window.clone()));
        // the saves' folder named is still a player's start; any other variable of the house is a tool's
        assert_eq!(wanted(&none, &["ISOSTATE_SAVES".into(), "PATH".into()]), Ok(window));
        for tool in ["ISOSTATE_PLAN", "ISOSTATE_BENCH", "ISOSTATE_FRAMES", "ISOSTATE_LAND_REPORT"] {
            assert_eq!(wanted(&none, &[tool.into()]), Ok(None), "{tool}");
        }
        // a run named, and every start the house's scripts and pictures make, never meets the page
        for start in [
            "runs/rust7/run.bin",
            "runs/x/run.bin --year 1850 --shot out.png",
            "--keep",
            "--sandbox",
            "--new",
            "--seed 11",
            "--size 1600x1000",
            "--no-tilt",
            "--advance 5 --sandbox --shot trial.png",
            "--shots out/std",
            "--lab all --out out/lab",
            "--script click:Begin",
            "--describe 31,29",
            "--load a.json",
            "--island rain=600",
            "--help",
            "--version",
        ] {
            assert_eq!(wanted(&line(start), &[]), Ok(None), "{start}");
        }
        // asked for by name
        assert_eq!(wanted(&line("--start-page"), &[]), Ok(Some(Asked { mode: Mode::Window, size: None, crop: None })));
        assert_eq!(
            wanted(&line("--page-shot out/p.png,more,begin --size 1280x720"), &[]),
            Ok(Some(Asked { mode: Mode::Picture(PictureAsk { path: "out/p.png".into(), screen: Screen::Settings, begin: true, ..default() }), size: Some((1280, 720)), crop: None }))
        );
        // a part of the picture kept, and none without a picture
        assert_eq!(wanted(&line("--page-shot p.png --crop 400x300"), &[]).map(|a| a.map(|a| a.crop)), Ok(Some(Some(crate::Crop::Middle(400, 300)))));
        assert!(wanted(&line("--start-page --crop 400x300"), &[]).unwrap_err().contains("--page-shot"));
        // the globe in a picture: opened on a planet, picked on, flat, with its settings, timed
        let Ok(Some(Asked { mode: Mode::Picture(p), .. })) = wanted(&line("--page-shot p.png,seed:11,globe-pick,flat,settings,time"), &[]) else { panic!("a picture") };
        assert!(p.globe && p.globe_pick && p.flat && p.time && p.seed == Some(11) && p.screen == Screen::Settings);
        let Ok(Some(Asked { mode: Mode::Picture(p), .. })) = wanted(&line("--page-shot p.png,pick:-49.4/-107.4,stay"), &[]) else { panic!("a picture") };
        assert!(p.globe && p.globe_pick && p.stay && p.pick == Some((-49.4, -107.4)), "a place picked, and the page stays");
        let Ok(Some(Asked { mode: Mode::Picture(p), .. })) = wanted(&line("--page-shot p.png,planet"), &[]) else { panic!("a picture") };
        assert!(p.globe && !p.globe_pick, "the planet's picture is the globe's");
        // (the settings screen's words went with it)
        assert!(wanted(&line("--page-shot p.png,island:stone=0.5"), &[]).unwrap_err().contains("island:stone"));
        // the old country's stop, the first 1
        assert!(matches!(wanted(&line("--page-shot p.png,new,old:1"), &[]).unwrap().unwrap().mode, Mode::Picture(PictureAsk { old: Some(0), .. })));
        assert!(wanted(&line("--page-shot p.png,old:4"), &[]).unwrap_err().contains("stops 1 to 3"));
        assert!(wanted(&line("--start-page --landfall"), &[]).unwrap_err().contains("--landfall is an option of a game"));
        assert!(wanted(&line("--page-shot"), &[]).is_err());
        assert!(wanted(&line("--page-shot p.png,blue"), &[]).unwrap_err().contains("blue"));
    }

    /// One row a choice: the choice made on the page, the arguments it gives,
    /// and what the command line's own reader makes of them, which must be
    /// the game the choice says.
    #[test]
    fn every_choice_gives_the_options_its_argument_gives() {
        type Check = fn(&crate::Args) -> bool;
        let rows: Vec<(&str, Box<dyn Fn(&mut Choices)>, &str, Check)> = vec![
            ("as it opens: a new game on island 7", Box::new(|_| {}), "--new", |a| a.sandbox && a.new && a.fresh && a.seed == 7 && a.to.is_none() && a.advance == 0),
            ("Start: Half settled", Box::new(|c| c.set(Field::Start, 0)), "--new", |a| a.sandbox && !a.landfall && !a.settled),
            ("Start: Settled", Box::new(|c| c.set(Field::Start, start_at("settled"))), "--new --settled", |a| a.settled && !a.landfall && a.sandbox && a.fresh),
            ("Planet: 8", Box::new(|c| c.step(Field::Seed, 1)), "--new --seed 8", |a| a.seed == 8),
            ("Planet: drawn, 412", Box::new(|c| c.seed = 412), "--new --seed 412", |a| a.seed == 412),
            ("Last year: 2025", Box::new(|c| c.step(Field::To, -1)), "--new --to 2025", |a| a.to == Some(2025)),
            ("Last year: 1900", Box::new(|c| c.to = 1900), "--new --to 1900", |a| a.to == Some(1900)),
            ("Opens in: 1760", Box::new(|c| c.step(Field::Advance, 1)), "--new --advance 9", |a| a.advance == 9),
            // (one land: the chips that chose the old island and the island maker's choose nothing)
            ("Season: Summer", Box::new(|c| c.set(Field::Season, 2)), "--new --season 0.5", |a| a.season == Some(0.5)),
            ("Season: Winter", Box::new(|c| c.set(Field::Season, 4)), "--new --season 0", |a| a.season == Some(0.0)),
            ("Relief: 1.5×", Box::new(|c| c.set(Field::Relief, 1)), "--new --relief 1.5", |a| a.relief == 1.5),
            ("Relief: 1×, as the game comes", Box::new(|c| { c.set(Field::Relief, 2); c.set(Field::Relief, 0); }), "--new", |a| a.relief == 1.0),
            ("Window: 1920 x 1080", Box::new(|c| { c.step(Field::Size, 1); }), "--new --size 1920x1080", |a| a.size == (1920, 1080)),
            ("Map view: Rent", Box::new(|c| c.step(Field::View, 1)), "--new --overlay rent", |a| a.overlay.as_deref() == Some("rent")),
            ("Start: Landfall", Box::new(|c| c.set(Field::Start, start_at("landfall"))), "--new --landfall", |a| a.landfall && a.sandbox && a.fresh),
            // the globe's knobs turned on its Settings card, and the region picked on it
            ("Globe: rain ×1.5", Box::new(|c| { c.island.knobs.insert("rain".into(), 1.5); }), "--new --island rain=1.5", |a| a.island.knobs.get("rain") == Some(&1.5)),
            ("Globe: region picked", Box::new(|c| c.put_region(20.0, -30.0)), "--new --island lat=20,lon=-30", |a| (a.island.lat, a.island.lon) == (Some(20.0), Some(-30.0))),
            ("Globe: planet 9, rain ×2, region picked", Box::new(|c| { c.put_planet(9, &[("rain".to_string(), 2.0)].into_iter().collect()); c.put_region(-5.0, 7.5); }), "--new --seed 9 --island rain=2,lat=-5,lon=7.5", |a| a.seed == 9 && a.island.knobs.get("rain") == Some(&2.0)),
            // (the island's riches and people are no longer the page's to say, kept from before or not)
            ("A kept ore ×0.25 and 8 towns", Box::new(|c| { c.island.ore = Some(0.25); c.island.towns = Some(8.0); }), "--new", |a| a.island.plain()),
        ];
        for (name, choose, want, check) in rows {
            let mut c = Choices::default();
            choose(&mut c);
            let args = c.args();
            assert_eq!(args.join(" "), want, "{name}");
            let parsed = crate::parse(&args).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(check(&parsed), "{name}: {want} does not open the game the choice says");
            // and the game it opens is a new one with somebody at it, kept as any such start keeps it
            let o = crate::opening(&parsed);
            assert!(!o.plain() && !o.unattended, "{name}");
        }
        // the game's own start is the page's first, and landfall is offered; every start offered is
        // the simulation's, with an argument the command line knows, and only the first has none
        let words: Vec<&str> = starts().iter().map(|s| s.word).collect();
        assert_eq!(words.first().copied(), isostate_core::landfall::STARTS.first().copied());
        assert!(words.contains(&"landfall") && words.iter().all(|w| isostate_core::landfall::STARTS.contains(w)), "{words:?}");
        for (i, s) in starts().iter().enumerate() {
            assert_eq!(s.arg.is_none(), i == 0, "{}", s.word);
            assert!(s.arg.is_none() || crate::USAGE.contains(s.arg.unwrap()), "{}", s.word);
        }
        // (the half-settled start is the page's first, the game's own, and every start is offered:
        // the island settled whole by `--settled`, 20 December 2026)
        assert_eq!(words[0], "half");
        assert_eq!(words, isostate_core::landfall::STARTS);
    }

    #[test]
    fn a_saved_game_is_gone_on_with_by_name_and_kept_where_it_was() {
        let dir = saves::test_dir("start-page-saves");
        let listed = |path: &str| Listed { has_orders: false, path: PathBuf::from(path), seed: 11, year: 1800, month: 3, to: 2050, refused: None, start: "half", switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Planet 11".into(), anew: None, planet: None, people: 0, picture: None, copy: false };
        let sb = crate::parse(&listed("s/sandbox/island-11.json").args()).unwrap();
        assert!(sb.sandbox && sb.load.as_deref() == Some("s/sandbox/island-11.json"));
        assert_eq!(crate::opening(&sb).keeping(), crate::live::Keeping::Session);
        assert_eq!(load_path(&listed("a folder/game.json").args()), Some("a folder/game.json"));
        assert_eq!(load_path(&Choices::default().args()), None);
        // the window's choices go with it
        let mut page = Page { focus: Focus::Save(0), ..page_of(Choices::default(), vec![listed("a b/x.json")]) };
        page.choices.step(Field::Size, -1);
        assert_eq!(page.args(), ["--load", "a b/x.json", "--size", "1600x900"]);
        assert_eq!(command_line("isolated-state", &page.args()), "isolated-state --load \"a b/x.json\" --size 1600x900");
        // the listing: each planet's session, newest first, and nothing set aside, nor a game of the
        // development build's names before 0.7.0
        std::fs::create_dir_all(dir.join("sandbox")).unwrap();
        std::fs::create_dir_all(dir.join("trials")).unwrap();
        let game = isostate_core::save::Game::small(11, 0);
        let text = isostate_core::save::file_of(&game, "Planet 11", false, None, 0, &Default::default()).1;
        for name in ["island-11.isosave", "sandbox/island-11.isosave", "sandbox/island-11.1.isosave", "sandbox/island-11.previous.isosave", "sandbox/island-11-families-4.isosave", "notes.isosave"] {
            std::fs::write(dir.join(name), &text).unwrap();
        }
        let found = saves::listed_in(&dir);
        assert_eq!(found.len(), 1, "{:?}", found.iter().map(|l| l.path.clone()).collect::<Vec<_>>());
        assert!(found.iter().all(|l| l.seed == 11 && l.year == 1749 && l.switches.plain()));
        // a game begun with a switch as its start does not have it is listed with its switches,
        // and its row says so (`save_row`, "Custom rules")
        let mut custom = game.clone();
        custom.begun.settlers = Some(false);
        std::fs::write(dir.join("sandbox/island-11.isosave"), isostate_core::save::file_of(&custom, "Planet 11", false, None, 0, &Default::default()).1).unwrap();
        let found = saves::listed_in(&dir);
        assert_eq!(found[0].switches, custom.begun);
        assert!(!found[0].switches.plain());
        assert_eq!(saves::named_for("island-7.isosave"), Some(7));
        assert_eq!(saves::named_for("island-7.json"), None);
        assert_eq!(saves::named_for("island-7.previous.isosave"), None);
        assert_eq!(saves::named_for("island-7-families-6.isosave"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Lexi 115: a field is laid out again only when what it shows changes (its value, its chips
    /// lit, a number being typed into it), not every time the page does, as when the pointer
    /// moves from row to row; so the value under the pointer keeps its hover, and nothing flickers.
    #[test]
    fn a_field_is_laid_again_only_when_what_it_shows_changes() {
        let mut c = Choices::default();
        for field in [Field::Seed, Field::Size, Field::Season] {
            let before = shown_in(field, &c, None);
            assert_eq!(shown_in(field, &c.clone(), None), before, "{field:?} changed with nothing done");
            if Choices::typed(field) {
                assert_ne!(shown_in(field, &c, Some("4")), before, "{field:?} typed into");
            }
            c.step(field, 1);
            assert_ne!(shown_in(field, &c, None), before, "{field:?} stepped on");
        }
        // The start chips and the first small change to a knob.
        let before = shown_in(Field::Start, &c, None);
        c.set(Field::Start, start_at("landfall"));
        assert_ne!(shown_in(Field::Start, &c, None), before, "the Start row's chip");
        c.set(Field::Start, 0);
    }

    #[test]
    fn the_choices_are_kept_and_read_back() {
        let mut c = Choices::default();
        c.seed = 412;
        c.to = 1950;
        c.advance = 49;
        c.set(Field::Season, 3);
        c.set(Field::Relief, 2);
        c.step(Field::Size, -2);
        c.step(Field::View, 3);
        c.set(Field::Start, start_at("settled"));
        assert_eq!(Choices::from_text(&c.to_text()), c);
        c.set(Field::Start, start_at("landfall"));
        assert_eq!(Choices::from_text(&c.to_text()), c);
        // the island's settings, those the start says and those it does not (the towns at landfall)
        c.island = Island::parse("land=0.4,ore=0.5,people=7000,towns=9").unwrap();
        assert_eq!(Choices::from_text(&c.to_text()), c);
        assert!(c.to_text().contains("island: land=0.4,ore=0.5,people=7000,towns=9\n"));
        // a setting out of every range is the usual island's
        assert_eq!(Choices::from_text("island: ore=0.5,people=10\n").island, Island::parse("ore=0.5").unwrap());
        // a file kept by 0.2 may say another land: there is one now, and the page opens on it
        // (and the family game it may say, and its families, went with 0.7.0: what opens is a game)
        let kept = Choices::from_text("kind: family\nfamilies: 4\nold_land: true\nisland: globe=0,hills=1450\n");
        assert_eq!(kept, Choices::default());
        assert_eq!(kept.args().join(" "), "--new");
        assert!(Choices::from_text("island: usual\n").island.plain());
        // Old menu choices never switch on extra rules for a new game.
        let old = Choices::from_text("kind: sandbox\nstart: landfall\nsettlers: off\nideas_by_sea: on\nexperimental: on\n");
        assert_eq!(old.args(), ["--new", "--landfall"]);
        // what cannot be read is left as it is by default
        assert_eq!(Choices::from_text("seed: x\nfamilies: 99\nto: 1913\nsize: 13x7\nview: rents\nnonsense"), Choices::default());
        // a game that would open after its last year opens as late as it can
        let mut c = Choices { advance: 249, ..Choices::default() };
        c.to = 2000;
        c.step(Field::To, -1);
        assert_eq!((c.to, c.advance), (1975, 199));
        assert!(c.advances().iter().all(|a| 1751 + *a as i64 <= c.to));
    }

    /// The half start's old country: each stop begins a game that full, is kept and comes back,
    /// and the row is the half start's alone.
    #[test]
    fn the_old_country_is_chosen_kept_and_begun() {
        let usual = Choices::default();
        assert_eq!(usual.old_country(), OLD_COUNTRY_USUAL);
        assert!(Field::OldCountry.shown(&usual));
        assert_eq!(usual.options(Field::OldCountry).0, ["Thin 9", "Middling 23", "Full 45"]);
        for (i, &(_, density)) in OLD_COUNTRY.iter().enumerate() {
            let mut c = Choices::default();
            c.set(Field::OldCountry, i);
            assert_eq!(c.lit(Field::OldCountry).iter().position(|&on| on), Some(i));
            // the game it begins is that full, by its command line, as the program reads it
            let a = crate::parse(&c.args()).unwrap();
            let ask = MapAsk { seed: a.seed, start: crate::start_word(a.landfall, a.settled), island: a.island.clone() };
            assert_eq!(island_map::params_for(&ask).unwrap().start.density, density, "{:?}", c.args());
            // England's is the core's own, and said by nothing
            assert_eq!(c.args() == ["--new"], density == isostate_core::landfall::ENGLAND_1751, "{:?}", c.args());
            // kept, and read back
            let back = Choices::from_text(&c.to_text());
            assert_eq!((back.old_country(), &back), (i, &c));
            // a ready planet or a planet of one's own keeps it
            let mut page = page_of(c.clone(), vec![]);
            assert!(choose_ready(&mut page, 0));
            assert_eq!(page.choices.old_country(), i);
        }
        assert_eq!(OLD_COUNTRY[OLD_COUNTRY_USUAL].1, isostate_core::landfall::ENGLAND_1751, "main opens on the full country; a release that opens on another changes the expected lines above");
        // the settled start and landfall have no old country: the row is hidden and nothing is said
        for start in ["settled", "landfall"] {
            let mut c = Choices::default();
            c.set(Field::OldCountry, 0);
            c.set(Field::Start, start_at(start));
            assert!(!Field::OldCountry.shown(&c) && c.island_said().density.is_none());
            assert!(!c.args().iter().any(|w| w.contains("density")));
            let mut page = page_of(c, vec![]);
            page.show(Screen::NewGame);
            assert!(!page.order().contains(&Focus::Field(Field::OldCountry)));
        }
    }

    /// Every choice and button is reached by the keys alone: Down goes through
    /// all of them and round, and Left or Right changes every field.
    #[test]
    fn every_choice_is_reached_without_the_mouse() {
        let listed = Listed { has_orders: false, path: PathBuf::from("x.json"), seed: 7, year: 1790, month: 0, to: 2050, refused: None, start: "half", switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Planet 7".into(), anew: None, planet: None, people: 0, picture: None, copy: false };
        let mut page = page_of(Choices::default(), vec![listed.clone(), listed]);
        for (screen, start) in [(Screen::Home, 0), (Screen::NewGame, 0), (Screen::NewGame, 1), (Screen::Settings, 0), (Screen::Load, 0), (Screen::Credits, 0)] {
            page.show(screen);
            page.choices = Choices { start, ..Choices::default() };
            // the globe a key away from the menu and from the new game's card
            assert_eq!(page.order().contains(&Focus::Globe), matches!(screen, Screen::Home | Screen::NewGame));
            let order = page.order();
            let mut seen = Vec::new();
            page.focus = order[0];
            for _ in 0..order.len() {
                seen.push(page.focus);
                page.move_focus(1);
            }
            assert_eq!(seen, order);
            assert_eq!(page.focus, order[0], "round again");
            page.move_focus(-1);
            assert_eq!(page.focus, *order.last().unwrap());
            assert_eq!(order.contains(&Focus::Back), screen != Screen::Home);
            assert_eq!(order.contains(&Focus::Save(1)), screen == Screen::Load);
            let fields: Vec<Field> = match screen {
                Screen::Settings => Field::DISPLAY.to_vec(),
                Screen::NewGame => Field::NEW.to_vec(),
                _ => Vec::new(),
            };
            for f in fields {
                // (the old country is the half start's row alone, and the keys pass it by elsewhere)
                assert_eq!(order.contains(&Focus::Field(f)), f.shown(&page.choices), "{f:?}");
                if !f.shown(&page.choices) {
                    continue;
                }
                let before = page.choices.clone();
                page.choices.step(f, 1);
                if page.choices == before {
                    page.choices.step(f, -1);
                }
                // (a start with one way to begin has nothing to change to)
                assert!(page.choices != before || (f == Field::Start && starts().len() == 1), "{f:?} does not change with the keys");
                // (Start stepped away from Landfall would hide the rows after it)
                page.choices.start = start;
            }
        }
    }

    #[test]
    fn landfall_summary_follows_the_starting_population() {
        let mut c = Choices::default();
        c.set(Field::Start, start_at("landfall"));
        assert!(c.line(Field::Start).contains("5,000"));
        assert!(!Field::Start.says().contains("5,000"));
        assert!(!c.line(Field::Start).contains("settlers"));
        // the settled start says its people too
        c.set(Field::Start, start_at("settled"));
        assert_eq!(c.line(Field::Start), format!("Towns across the region, {} people in 1750.", ui::thousands(settled_people(&c.island) as f32)));
        assert!(settled_people(&c.island) > 100_000.0);
    }

    #[test]
    fn the_pages_lines_are_short() {
        let mut c = Choices::default();
        {
            for adv in [0, 9, 149] {
                c.advance = adv;
                for f in Field::NEW.iter().chain(&Field::DISPLAY) {
                    let l = c.line(*f);
                    for sentence in l.split(['.', ':']).filter(|s| !s.trim().is_empty()) {
                        assert!(sentence.split_whitespace().count() <= 12, "{f:?}: {sentence}");
                    }
                    assert!(crate::words::kept_out_in(&l).is_empty(), "{f:?}: {l} holds {:?}", crate::words::kept_out_in(&l));
                    for (_, name) in c.options(*f).0.iter().enumerate() {
                        assert_eq!(crate::words::label_fault(name), None, "{f:?}");
                    }
                }
            }
        }
        for s in starts() {
            assert!(s.line.split_whitespace().count() <= 12, "{}", s.line);
            assert_eq!(crate::words::label_fault(s.name), None);
        }
        // the tooltips keep the glossary's rules (docs/designs/words.md): three sentences, 18 words each
        let says: Vec<(&str, &str)> = Field::NEW.iter().chain(&Field::DISPLAY).map(|f| (f.label(), f.says())).chain([("Saved games", GO_ON_SAYS), ("On the globe", globe::GLOBE_SAYS)]).collect();
        assert_eq!(saves::island_words(&Island::parse("ore=2,woods=0.5,people=270000").unwrap(), "settled"), ["ore \u{00d7}2", "woodland \u{00d7}0.5", "population 270,000"]);
        // a half-settled game's people are those of the island settled whole, of which it keeps its half's
        assert_eq!(saves::island_words(&Island::parse("people=135000").unwrap(), "half"), ["population 135,000 settled whole"]);
        assert_eq!(saves::sentence("made by an earlier version on a land this version no longer makes"), "Made by an earlier version on a land this version no longer makes.");
        for (name, text) in says {
            assert_eq!(crate::words::label_fault(name), None);
            let s = crate::words::sentences(text);
            assert!((1..=3).contains(&s.len()), "{name}: {} sentences", s.len());
            for sen in &s {
                assert!(sen.split_whitespace().count() <= 18 && sen.ends_with('.') && !sen.contains([':', ';', '(', ')']), "{name}: {sen}");
            }
            assert!(crate::words::kept_out_in(text).is_empty(), "{name}: {:?}", crate::words::kept_out_in(text));
        }
        assert_eq!(ago(1_000, 1_000 + 7_300), "2 h ago");
        assert_eq!(ago(0, 3 * 86_400 + 5), "3 days ago");
    }

    /// The planet the globe was left on goes on the command line: its knobs, and the region picked
    /// on it, which the game's reader takes and the page keeps; another planet drops the region.
    #[test]
    fn the_planet_and_region_chosen_on_the_globe_are_a_command_line() {
        let mut c = Choices::default();
        assert_eq!(c.args().join(" "), "--new");
        c.put_planet(7, &[("land".to_string(), 0.4), ("warmth".to_string(), -3.0)].into_iter().collect());
        c.put_region(20.0, -30.0);
        let args = c.args();
        assert_eq!(args.join(" "), "--new --island land=0.4,warmth=-3,lat=20,lon=-30");
        let a = crate::parse(&args).unwrap();
        assert!(a.island.on_globe() && a.island.knobs.get("land") == Some(&0.4) && (a.island.lat, a.island.lon) == (Some(20.0), Some(-30.0)));
        assert_eq!(Choices::from_text(&c.to_text()).island_said(), c.island_said());
        assert!(c.line(Field::Seed).contains("20\u{00b0} N, 30\u{00b0} W"), "{}", c.line(Field::Seed));
        // the same planet left again keeps its region; another drops it, as do other knobs
        c.put_planet(7, &c.island.knobs.clone());
        assert_eq!(c.island.lat, Some(20.0));
        c.put_planet(7, &Default::default());
        assert_eq!((c.island.lat, c.args().join(" ").as_str()), (None, "--new"));
        c.put_region(1.0, 2.0);
        c.put_planet(8, &Default::default());
        assert_eq!((c.seed, c.island.lat), (8, None));
        assert!(c.line(Field::Seed).contains("globe"));
    }

    #[test]
    fn large_planet_numbers_survive_steps_and_the_next_visit() {
        let mut c = Choices::default();
        c.type_in(Field::Seed, "12345").unwrap();
        c.step(Field::Seed, 1);
        assert_eq!(c.seed, 12346);
        assert_eq!(Choices::from_text(&c.to_text()).seed, c.seed);
        c.type_in(Field::Seed, "4294967296").unwrap();
        c.step(Field::Seed, 1);
        assert_eq!(c.seed, u32::MAX as u64);
    }

    #[test]
    fn a_typed_number_goes_in_at_the_nearest_it_can_be() {
        let mut c = Choices::default();
        // an island by its number, any number
        assert_eq!(c.type_in(Field::Seed, "4321"), Ok(None));
        assert_eq!(c.seed, 4321);
        // the last year: the nearest of those offered
        c.type_in(Field::To, "1940").unwrap();
        assert_eq!(c.to, 1950);
        // a planet's number typed with its thousands marked
        assert_eq!(c.type_in(Field::Seed, "12,000"), Ok(None));
        assert_eq!(c.seed, 12_000);
        // no number
        assert!(c.type_in(Field::Seed, "abc").is_err());
        assert!(Choices::typed(Field::Seed) && !Choices::typed(Field::Size));
    }

    #[test]
    fn a_new_island_in_a_saved_games_place_is_asked_about_first() {
        let saved = |seed: u64| Listed { has_orders: false, path: PathBuf::from("x.json"), seed, year: 1790, month: 2, to: 2050, refused: None, start: "half", switches: Default::default(), island: Default::default(), when: 0, started: 0, name: format!("Planet {seed}"), anew: None, planet: None, people: 0, picture: None, copy: false };
        let mut page = page_of(Choices { seed: 7, ..Choices::default() }, vec![saved(7), saved(9)]);
        page.naming = Some((1, "West".into()));
        act(&mut page, Press::Rename(1));
        assert_eq!(page.naming, Some((1, "West".into())), "a second click must not erase a half-typed name");
        // planet 7's session is saved: Begin asks, and begins nothing yet
        assert_eq!(page.clash(), Some(0));
        act(&mut page, Press::Begin);
        assert_eq!((page.confirm, page.go.is_some()), (Some(0), false));
        let warning = page.clash_words(0);
        for part in ["Planet 7", "no backup"] {
            assert!(warning.contains(part), "{warning}");
        }
        page.saves[0].has_orders = true;
        let warning = page.clash_words(0);
        assert!(warning.contains("x.previous.json") && warning.contains("--load"), "{warning}");
        // Keep save begins nothing; Replace save begins it
        act(&mut page, Press::KeepIt);
        assert_eq!((page.confirm, page.go.is_some()), (None, false));
        act(&mut page, Press::Begin);
        act(&mut page, Press::BeginAnyway);
        assert_eq!((page.confirm, page.go.clone()), (None, Some(page.choices.args())));
        // a game begun some years in takes the session's place all the same; another planet its own
        page.choices.advance = 25;
        assert_eq!(page.clash(), Some(0));
        page.choices.seed = 9;
        assert_eq!(page.clash(), Some(1));
        page.choices.seed = 8;
        assert_eq!(page.clash(), None);
    }
    /// The page's new lines on its cards and beside Begin keep the glossary's rules for a card:
    /// twelve words a sentence at most, none of the words kept out.
    #[test]
    fn the_pages_card_lines_keep_to_twelve_words() {
        let saved = Listed { has_orders: true, path: PathBuf::from("island-7.json"), seed: 7, year: 1790, month: 2, to: 2050, refused: None, start: "half", switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Planet 7".into(), anew: None, planet: None, people: 0, picture: None, copy: false };
        let mut page = page_of(Choices { seed: 7, ..Choices::default() }, vec![saved]);
        let backed_up = page.clash_words(0);
        page.saves[0].has_orders = false;
        let not = page.clash_words(0);
        page.choices.put_region(-5.2, 3.0);
        let texts = [
            READY_HINT.to_string(),
            backed_up.split("\n\n").nth(1).unwrap().to_string(),
            not.split("\n\n").nth(1).unwrap().to_string(),
            page.choices.line(Field::Seed),
        ];
        for text in texts {
            assert_eq!(crate::words::kept_out_in(&text), Vec::<&str>::new(), "{text}");
            for sentence in crate::words::sentences(&text) {
                assert!(sentence.split_whitespace().count() <= 12, "{sentence}");
            }
        }
        assert!(backed_up.contains("island-7.previous.json"), "{backed_up}");
    }

    /// The row of ready-made planets (Lexi, 16 December 2026), leading into the globe, the one planet
    /// screen (Stella, 20 December 2026): a press puts the page on the planet as a release carries it
    /// and lights it, whatever was chosen before, and asks for the globe on it, and begins nothing;
    /// its command line names its number and knobs and is read back to the land the release carries;
    /// and New Planet puts the page on a number of its own, none of the row's, and asks for the globe
    /// too. On the New Game screen, its row first.
    #[test]
    fn a_ready_planet_is_chosen_and_opened_on_the_globe_from_its_row() {
        let ready = &crate::carried::READY;
        let mut page = page_of(Choices::default(), vec![]);
        page.choices.island.people = Some(200_000.0);
        assert!(page.choices.ready().is_none());
        for (i, r) in ready.iter().enumerate() {
            page.choices.island.knobs.insert("warmth".into(), 5.0);
            page.open_globe = false;
            act(&mut page, Press::Ready(i));
            assert!(page.choices.ready() == Some(i) && page.open_globe && page.go.is_none(), "{}", r.name);
            // (the people's settings are kept: they are no part of the planet)
            assert_eq!(page.choices.island.people, Some(200_000.0));
            let a = crate::parse(&page.choices.args()).unwrap();
            let mut p = isostate_core::params::Rules::Game.params();
            a.island.set(&mut p).unwrap();
            assert_eq!((a.seed, p.land.globe), (r.seed, crate::carried::land_of(r.knobs).unwrap()), "{}", r.name);
        }
        // pressed again, it is opened on the globe again: never begun round it
        act(&mut page, Press::Ready(0));
        act(&mut page, Press::Ready(0));
        assert!(page.go.is_none() && page.open_globe);
        let mut page = page_of(Choices::default(), vec![]);
        act(&mut page, Press::Ready(2));
        page.open_globe = false;
        act(&mut page, Press::NewPlanet);
        assert!(page.open_globe && page.go.is_none() && page.choices.ready().is_none());
        assert!(!ready.iter().any(|r| r.seed == page.choices.seed) && page.choices.island_said().knobs.is_empty());
        // the keyboard reaches the row before the new game's choices, New Planet last in it
        page.show(Screen::NewGame);
        let order = page.order();
        let at = |f: Focus| order.iter().position(|&o| o == f).unwrap();
        assert!(at(Focus::Ready(0)) < at(Focus::NewPlanet) && at(Focus::NewPlanet) < at(Focus::Field(Field::Start)));
    }

    #[test]
    fn the_card_that_asks_stands_over_the_shade_it_lays_on_the_page() {
        // (the shade takes every click under it: a card under it could be pressed by keys alone)
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Font>().init_asset::<Image>();
        let page = page_of(Choices::default(), vec![]);
        // (the font is the run's, made as the program begins: main.rs)
        app.insert_resource(UiFont(Handle::default()));
        app.insert_resource(page).insert_resource(PageSize((1600, 900))).add_systems(Startup, setup);
        app.update();
        let world = app.world_mut();
        let shade = world.query_filtered::<&GlobalZIndex, With<ConfirmCard>>().single(world).unwrap().0;
        let card = world.query_filtered::<&GlobalZIndex, With<ConfirmFace>>().single(world).unwrap().0;
        assert!(card > shade, "the card stands at {card}, under its shade at {shade}");
    }

    /// The globe is a step from the menu and from the new game's card, and the planet settings
    /// screen is gone: the menu's On the globe and the card's open the globe and begin nothing; the
    /// card's Start game begins the game on the planet chosen.
    #[test]
    fn the_globe_is_one_step_from_the_menu_and_the_card() {
        let mut page = page_of(Choices::default(), vec![]);
        page.show(Screen::Home);
        assert_eq!(page.focus, Focus::Start);
        for item in [Focus::Continue, Focus::Load] {
            assert!(!page.order().contains(&item));
            act(&mut page, Press::Menu(item));
            assert_eq!(page.screen, Screen::Home);
            assert!(page.go.is_none());
        }
        assert!(page.order().contains(&Focus::Globe));
        act(&mut page, Press::Globe);
        assert_eq!((page.screen, page.focus, page.go.is_none()), (Screen::Home, Focus::Globe, true));
        act(&mut page, Press::Menu(Focus::Start));
        assert_eq!((page.screen, page.choices.seed), (Screen::NewGame, SEED));
        assert!(page.order().contains(&Focus::Globe));
        act(&mut page, Press::Globe);
        assert!(page.go.is_none() && page.screen == Screen::NewGame);
        act(&mut page, Press::Begin);
        assert_eq!(page.go, Some(page.choices.args()));
        for old in ["settlers:off", "ideas-by-sea:off", "experimental", "make", "view:climate", "island:stone=2"] {
            assert!(wanted(&line(&format!("--page-shot p.png,{old}")), &[]).is_err(), "{old}");
        }
    }
}
