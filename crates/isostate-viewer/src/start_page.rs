//! The main menu. Start game and Generate planet share a single setup
//! screen. Continue takes the newest compatible save. Load game lists
//! every save, including any this version cannot open.
//!
//! The menu starts the same program with the selected arguments and
//! closes. Only a new game gets the chosen start and planet. Loading
//! uses the save's own rules, with the player's display settings.
//!
//! Why a small program of its own and not the game's first state: the game
//! makes its island, its ground and its slots in `main` before its App is
//! made, and winit cannot open a second window loop in one process, so a page
//! in the same process would mean moving all of that into systems. Starting
//! the program again costs the half second a window takes to open.
//!
//! When it shows (`wanted`): with no argument at all and no `ISOSTATE_`
//! variable but `ISOSTATE_SAVES` (the measuring tools are run with no
//! arguments and a variable); or when `--start-page` asks for it (the help
//! card's Start page does), or `--page-shot PATH` asks for a picture of it.
//! Any other argument skips it, and the game opens as it always did.
//!
//! Nothing is simulated before it shows: it reads the saved games' first
//! lines (the whole files, a few hundred kilobytes each), the choices it
//! remembers, and the devlog for What's new, on a thread of its own.

// see the note at the top of ui.rs
#![allow(deprecated)]

use std::path::PathBuf;

use bevy::app::ScheduleRunnerPlugin;
use bevy::camera::RenderTarget;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::ui::{FocusPolicy, RelativeCursorPosition};
use bevy::window::{ExitCondition, WindowResolution};
use bevy::winit::WinitPlugin;

use isostate_core::globeland::Knob;
use isostate_core::island::{default_of, range_of, Island, Part, SETTINGS};

use crate::island_map::{self, MapAsk};
use crate::saves::{self, Listed};
use crate::ui::{self, BTN, INK, MUTED, RULE};
use crate::UiFont;

mod globe;
mod menu;

// ------------------------------------------------------------------ when it shows

/// How the page was asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    /// with a window, for somebody to choose; `from_game` when a game started it
    /// (`--start-page`), so that the game it starts waits for that one to let go
    /// of its saved game
    Window { from_game: bool },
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
    /// the island's settings unfolded (`island`), and each one chosen
    /// (`island:stone=0.5`, once a setting), the picture waiting for the whole
    /// island's map
    pub island: bool,
    pub sets: Island,
    /// with the island's number (`seed:N`)
    pub seed: Option<u64>,
    /// time the page's frames (`time`): 8 s of frames as fast as they come,
    /// the stone stepped up and down every 0.5 s while the settings are open
    /// so that the map is made again and again, and a line on standard error
    /// with the times (`Timing`), before the picture
    pub time: bool,
    /// the timing with no step (`still`): the settings open and their map made once
    pub still: bool,
    /// the timing with a step every 4 s for 12 s (`slow`), so that each step's whole island is made
    pub slow: bool,
    /// Make planet pressed as the page opens (`make`), the picture waiting up to ten
    /// minutes for the planet; and the whole planet drawn by a view (`view:climate`, `view:coal`)
    pub make: bool,
    pub view: Option<usize>,
    /// Go on pressed for the newest saved game (`goon`): where its planet is not kept, the
    /// picture is of the page waiting for it to be made, the line at its foot saying how far
    /// it has gone; nothing is started
    pub goon: bool,
    /// On the globe pressed once the page is up (`globe`), the picture of the globe in the page's
    /// window; with `globe-pick` a region picked on it and chosen, and the page come back with it
    /// (`PATH-back.png`)
    pub globe: bool,
    pub globe_pick: bool,
    /// a ready-made planet of the row pressed once the page is up (`ready:N`, the first 1;
    /// carried.rs `READY`)
    pub ready: Option<usize>,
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
        return Ok((!tool).then_some(Asked { mode: Mode::Window { from_game: false }, size: None, crop: None }));
    }
    if !argv.iter().any(|a| a == "--start-page" || a == "--page-shot") {
        return Ok(None);
    }
    let mut asked = Asked { mode: Mode::Window { from_game: true }, size: None, crop: None };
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
                        "planet" | "island" => pic.island = true,
                        "time" => pic.time = true,
                        "still" => pic.still = true,
                        "slow" => pic.slow = true,
                        "goon" => pic.goon = true,
                        "make" => {
                            pic.make = true;
                            pic.island = true;
                        }
                        "globe" | "globe-pick" => {
                            pic.globe = true;
                            pic.globe_pick |= w.trim() == "globe-pick";
                            pic.island = true;
                        }
                        w if w.starts_with("view:") => {
                            let name = &w["view:".len()..];
                            pic.view = Some(island_map::PLANET_VIEWS.iter().position(|(_, n)| n.eq_ignore_ascii_case(name)).ok_or_else(|| format!("--page-shot: {w}: the planet's views are height, climate and coal"))?);
                            pic.island = true;
                        }
                        w if w.starts_with("island:") => {
                            // (a name after island:globe=0 is the island's, not the globe's knob)
                            let said = &w["island:".len()..];
                            let said = if !pic.sets.on_globe() && !said.starts_with("globe") { format!("globe=0,{said}") } else { said.to_string() };
                            pic.sets = pic.sets.and(&Island::parse(&said).map_err(|e| format!("--page-shot: {e}"))?);
                            pic.island = true;
                        }
                        w if w.starts_with("ready:") => {
                            let n: usize = w["ready:".len()..].parse().map_err(|_| format!("--page-shot: {w} needs the ready planet's place in the row after ready:"))?;
                            pic.ready = Some(n.checked_sub(1).filter(|&k| k < crate::carried::READY.len()).ok_or_else(|| format!("--page-shot: {w}: the row has ready planets 1 to {}", crate::carried::READY.len()))?);
                        }
                        w if w.starts_with("seed:") => pic.seed = Some(w["seed:".len()..].parse().map_err(|_| format!("--page-shot: {w} needs the planet's number after seed:"))?),
                        w if w.starts_with("tip:") => pic.tip = Some(w["tip:".len()..].to_string()),
                        w if w.starts_with("start:") && starts().iter().any(|s| s.word == &w["start:".len()..]) => pic.start = Some(w["start:".len()..].to_string()),
                        w => return Err(format!("--page-shot: {w} is not a word it takes: new, planet, load, settings, credits, begin, island, island:NAME=VALUE, seed:N, ready:N, time, still, slow, make, view:NAME, globe, globe-pick, tip:NAME, goon or start:WORD ({})", isostate_core::landfall::STARTS.join(", "))),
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
/// (`isostate_core::landfall::STARTS`): the settled island, and landfall, one
/// town in a corner (docs/rules/landfall.md, new on 26 November 2026). A start
/// the page has no words or argument for is not offered (a test says so).
pub fn starts() -> Vec<StartKind> {
    isostate_core::landfall::STARTS
        .iter()
        .filter_map(|w| match *w {
            "settled" => Some(StartKind { word: "settled", name: "Settled", line: "Towns and farms across the region in 1750.", arg: None }),
            "landfall" => Some(StartKind { word: "landfall", name: "Landfall", line: "A single harbour town in 1750.", arg: Some("--landfall") }),
            _ => None,
        })
        .collect()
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
    /// a map view's word (`overlay::Overlay::word`), or None for the plain map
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

/// One of the island's settings as the page offers it, in the order of
/// `isostate_core::island::SETTINGS`: its label, its term in the glossary
/// (data/words.toml), and the values its steps go through, each inside the
/// setting's range (a test says so); landfall's people have steps of their own.
pub struct OnPage {
    pub label: &'static str,
    pub term: &'static str,
    pub steps: &'static [f64],
}

const RICHES: &[f64] = &[0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 2.5];
pub const ON_PAGE: [OnPage; 7] = [
    OnPage { label: "Coal", term: "coal", steps: RICHES },
    OnPage { label: "Ore", term: "ore", steps: RICHES },
    OnPage { label: "Stone", term: "stone", steps: RICHES },
    OnPage { label: "Clay", term: "clay", steps: RICHES },
    OnPage { label: "Woodland", term: "woodland", steps: &[0.25, 0.5, 0.75, 1.0, 1.5, 2.0] },
    OnPage { label: "Population", term: "population", steps: &[30_000.0, 45_000.0, 60_000.0, 90_000.0, 135_000.0, 200_000.0, 270_000.0, 400_000.0, 540_000.0] },
    OnPage { label: "Market towns", term: "market_town", steps: &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0] },
];
/// Landfall's people, in place of the settled island's.
pub const LANDFALL_STEPS: &[f64] = &[2_000.0, 3_000.0, 4_000.0, 5_000.0, 7_000.0, 10_000.0, 14_000.0, 20_000.0];

/// The steps of setting `i` on this start.
pub fn steps_of(i: usize, landfall: bool) -> &'static [f64] {
    if landfall && SETTINGS[i].name == "people" { LANDFALL_STEPS } else { ON_PAGE[i].steps }
}

/// A setting's value as the page shows it: "1,000 m", "900 mm/yr", "×1.5", "135,000", "6".
pub fn setting_words(i: usize, v: f64) -> String {
    match SETTINGS[i].unit {
        "m" => format!("{} m", ui::thousands(v as f32)),
        "mm a year" => format!("{} mm/yr", ui::thousands(v as f32)),
        "times" => format!("\u{00d7}{v}"),
        _ => ui::thousands(v as f32),
    }
}

/// The groups the settings are laid in, by their part.
pub const GROUPS: [(Part, &str); 3] = [(Part::Land, "Land"), (Part::Riches, "Riches"), (Part::People, "People")];

/// One of the globe's knobs as the page offers it when the land is a piece of
/// a globe (docs/rules/land.md): its key, the
/// group it is laid in, and the values its steps go through, each inside the
/// knob's range (a test says so). The globe's coal stands in the island's. The globe's other knobs are said by name in
/// `--island` (`globe=1,tilt=40`), and kept, but not shown.
pub struct KnobOnPage {
    pub key: &'static str,
    pub part: Part,
    pub steps: &'static [f64],
    /// what its tooltip says (docs/designs/words.md); the knob's own `ends` is the globe's notes' wording
    pub says: &'static str,
}

pub const GLOBE_ON_PAGE: [KnobOnPage; 9] = [
    KnobOnPage {
        key: "radius",
        part: Part::Land,
        steps: &[150.0, 200.0, 250.0, 300.0, 350.0, 450.0, 600.0, 800.0, 1000.0, 1500.0],
        says: "The planet's radius in kilometres. On smaller planets the same region spans more degrees of latitude. Small planets also need more land.",
    },
    KnobOnPage {
        key: "land",
        part: Part::Land,
        steps: &[0.1, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.6, 0.75, 0.9],
        says: "The share of the planet covered by land. Type 40 for 40% land. Small planets need a higher share to fit a region.",
    },
    KnobOnPage {
        key: "warmth",
        part: Part::Land,
        steps: &[-20.0, -15.0, -10.0, -6.0, -3.0, 0.0, 3.0, 6.0, 10.0, 15.0, 20.0],
        says: "How much warmer or colder the planet is than an Earth-like world. Negative values cool it. Positive values warm it.",
    },
    KnobOnPage {
        key: "rain",
        part: Part::Land,
        steps: &[0.1, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0],
        says: "How much rain the planet's air carries. Little makes deserts. Much makes forest and wet tropics.",
    },
    KnobOnPage {
        key: "uplift",
        part: Part::Land,
        steps: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0],
        says: "How fast young mountain ranges rise. At zero they wear down. Higher values produce taller, steeper mountains.",
    },
    KnobOnPage {
        key: "deep_time",
        part: Part::Land,
        steps: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0],
        says: "How long rivers erode the land in each era. Higher values wear down mountains and widen shallow seas.",
    },
    KnobOnPage {
        key: "stiff_crust",
        part: Part::Land,
        steps: &[0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0],
        says: "How widely the ground rises as the rivers wear it away. Low keeps old ranges rugged. High shares the rise across a continent.",
    },
    KnobOnPage {
        key: "wander",
        part: Part::Land,
        steps: &[0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0],
        says: "How rivers find their way downhill across the planet. At zero they follow the steepest slope. Higher values produce fewer rivers with more bends.",
    },
    KnobOnPage {
        key: "coal",
        part: Part::Riches,
        steps: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0],
        says: "How much coal the planet's old swamps laid down. None leaves an industry without coal. Three times puts coal under every old wet lowland.",
    },
];

/// The globe's knob `k` of `GLOBE_ON_PAGE`.
pub fn knob(k: usize) -> &'static Knob {
    isostate_core::globeland::KNOBS.iter().find(|n| n.key == GLOBE_ON_PAGE[k].key).expect("a knob of the globe's")
}

/// A knob's value as the page shows it: "350 km", "30%", "+3 °C", "×1.5", "0.75".
pub fn knob_words(k: usize, v: f64) -> String {
    match knob(k).unit {
        "km" => format!("{} km", ui::thousands(v as f32)),
        "share" => {
            let percent = format!("{:.2}", v * 100.0);
            format!("{}%", percent.trim_end_matches('0').trim_end_matches('.'))
        }
        "C" if v == 0.0 => "0 \u{00b0}C".to_string(),
        "C" => format!("{v:+} \u{00b0}C"),
        "times" => format!("\u{00d7}{v}"),
        _ => format!("{v}"),
    }
}

/// Whether the island's setting `i` stands aside on a piece of a globe: the
/// coal, which the globe's coal knob is.
fn globe_hides(i: usize) -> bool {
    SETTINGS[i].name == "coal"
}

/// One choice, as a row of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Start,
    Seed,
    To,
    Advance,
    Season,
    Size,
    View,
    /// how many times taller the hills are drawn (`newland::relief`)
    Relief,
    /// one of the island's settings, by its place in `SETTINGS`
    Isle(usize),
    /// one of the globe's knobs, by its place in `GLOBE_ON_PAGE`
    Knob(usize),
    /// the rivers as the core meanders them or as the planet ran them (`Island::true_rivers`)
    Rivers,
}

impl Field {
    pub const NEW: [Field; 4] = [Field::Start, Field::Seed, Field::To, Field::Advance];
    pub const DISPLAY: [Field; 4] = [Field::Season, Field::Relief, Field::Size, Field::View];

    /// Planet controls, in the order of their groups.
    pub fn island() -> Vec<Field> {
        let mut v = Vec::new();
        for (part, _) in GROUPS {
            v.extend((0..GLOBE_ON_PAGE.len()).filter(|&k| GLOBE_ON_PAGE[k].part == part).map(Field::Knob));
            if part == Part::Land {
                v.push(Field::Rivers);
            }
            v.extend((0..SETTINGS.len()).filter(|&i| SETTINGS[i].part == part).map(Field::Isle));
        }
        v
    }

    /// The group of the island's settings it is laid in, if it is one of them.
    pub fn part(self) -> Option<Part> {
        match self {
            Field::Rivers => Some(Part::Land),
            Field::Knob(k) => Some(GLOBE_ON_PAGE[k].part),
            Field::Isle(i) => Some(SETTINGS[i].part),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Field::Isle(i) => ON_PAGE[i.min(ON_PAGE.len() - 1)].label,
            Field::Knob(k) => knob(k).name,
            Field::Rivers => "Rivers",
            Field::Start => "Start",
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
            Field::Start => "Settled begins with farms and towns across the region. Landfall begins with one harbour town. Planet settings control the starting population.",
            Field::Seed => "The planet number and its settings determine the landscape. Use Planet settings to choose a region on the map.",
            Field::To => "The game ends after this year. Resuming a saved game preserves its original end year.",
            Field::Advance => "The region develops from 1750 until you take control in January of the selected year.",
            Field::Season => "Clock changes the landscape with the seasons. Choose a season to show it all year. This affects the view only.",
            Field::Relief => "How many times taller the hills are drawn. The game draws them three times their height already. The simulation and every number shown keep the true heights.",
            Field::Size => "The size of the game's window, in pixels. The window can be made larger once the game is open.",
            Field::View => "The map view the game opens on. M steps through the views in the game.",
            // (a setting's tooltip is its term's, from the glossary: `setting_tip`)
            Field::Isle(i) => crate::words::glossary().get(ON_PAGE[i.min(ON_PAGE.len() - 1)].term).map_or("", |t| t.says.as_str()),
            Field::Knob(k) => GLOBE_ON_PAGE[k].says,
            Field::Rivers => "Choose Add bends for more curves in local rivers. Original keeps the river courses from the planet map.",
        }
    }

    /// Whether its options are laid side by side (else it steps, with - and +).
    pub fn laid_out(self) -> bool {
        matches!(self, Field::Start | Field::Season | Field::Relief | Field::Rivers)
    }

    /// The market towns are the settled island's. Landfall has one.
    pub fn shown(self, c: &Choices) -> bool {
        match self {
            Field::Knob(_) | Field::Rivers => c.island.on_globe(),
            Field::Isle(i) => match SETTINGS[i].part {
                Part::People if SETTINGS[i].name == "towns" => !c.landfall(),
                Part::People => true,
                _ => !(c.island.on_globe() && globe_hides(i)),
            },
            _ => true,
        }
    }
}

/// The map views, as their chips name them, and their words (`overlay.rs`).
fn views() -> Vec<(Option<String>, String)> {
    std::iter::once((None, "Plain".to_string())).chain(crate::overlay::Overlay::ALL.iter().map(|o| (Some(o.word().to_string()), o.chip().to_string()))).collect()
}

/// Where `x` is in `list`, or the nearest below it.
fn at_or_below<T: PartialOrd>(list: &[T], x: &T) -> usize {
    list.iter().rposition(|v| v <= x).unwrap_or(0)
}

impl Choices {
    /// Whether the start chosen is landfall.
    pub fn landfall(&self) -> bool {
        starts().get(self.start).is_some_and(|s| s.word == "landfall")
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
            Field::Season => (SEASONS.iter().map(|s| s.0.to_string()).collect(), self.season),
            Field::Relief => (RELIEFS.iter().map(|s| s.0.to_string()).collect(), self.relief),
            Field::Rivers => (vec!["Add bends".into(), "Original".into()], (self.island.true_rivers == Some(true)) as usize),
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
            Field::Isle(i) => setting_words(i, self.island_value(i)),
            Field::Knob(k) => knob_words(k, self.knob_value(k)),
            _ => self.options(f).0.get(self.options(f).1).cloned().unwrap_or_default(),
        }
    }

    /// The island's settings as the command line says them: each that differs
    /// from the usual island, inside its range on the start chosen, and of a
    /// row the page shows (`Field::shown`).
    pub fn island_said(&self) -> Island {
        let landfall = self.landfall();
        let mut out = Island::default();
        for i in 0..SETTINGS.len() {
            let Some(v) = self.island.get(i) else { continue };
            let (least, most) = range_of(i, landfall);
            if Field::Isle(i).shown(self) && v != default_of(i, landfall) && (least..=most).contains(&v) {
                *out.slot(i) = Some(v);
            }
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
            // the rivers as the planet ran them, said only when on
            out.true_rivers = self.island.true_rivers.filter(|&t| t);
        } else {
            out.globe = Some(false);
        }
        out
    }

    /// Which ready-made planet the choices are on (carried.rs `READY`): its number, and the land as
    /// the planet comes but for that planet's knobs, in the region the planet chooses itself or the
    /// one its knobs put by hand (`lat=`, `lon=`). The
    /// people's settings are no part of the planet.
    pub fn ready(&self) -> Option<usize> {
        let planet = Island { people: None, towns: None, ..self.island_said() };
        crate::carried::READY.iter().position(|r| r.seed == self.seed && Island::parse(r.knobs).ok().as_ref() == Some(&planet))
    }

    /// The globe's knob `k` of `GLOBE_ON_PAGE` as the planet will be made with it.
    pub fn knob_value(&self, k: usize) -> f64 {
        self.island_said().knobs.get(GLOBE_ON_PAGE[k].key).copied().unwrap_or(knob(k).default)
    }

    /// Put the globe's knob `k` at `v`: as the planet has it, it is not said.
    fn set_knob(&mut self, k: usize, v: f64) {
        let key = GLOBE_ON_PAGE[k].key.to_string();
        if v == knob(k).default {
            self.island.knobs.remove(&key);
        } else {
            self.island.knobs.insert(key, v);
        }
    }

    /// Setting `i` as the game will be made with it.
    pub fn island_value(&self, i: usize) -> f64 {
        self.island_said().get(i).unwrap_or_else(|| default_of(i, self.landfall()))
    }

    /// The island the small map is of (its planet not to be made, drawn by height).
    pub fn map_ask(&self) -> MapAsk {
        MapAsk { seed: self.seed, landfall: self.landfall(), island: self.island_said(), make: false, view: island_map::PlanetView::Height }
    }

    /// Put the region's middle at `lat`, `lon` (degrees), as a click on the planet does.
    pub fn put_region(&mut self, lat: f64, lon: f64) {
        (self.island.lat, self.island.lon) = (Some(lat), Some(lon));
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
            Field::Rivers => self.island.true_rivers = (i == 1).then_some(true),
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
            // along the setting's steps, from the value as it is (which may lie between two)
            Field::Isle(i) => {
                let (landfall, v) = (self.landfall(), self.island_value(i));
                let steps = steps_of(i, landfall);
                let next = if by > 0 { steps.iter().copied().find(|&s| s > v + 1e-9) } else { steps.iter().rev().copied().find(|&s| s < v - 1e-9) };
                if let Some(s) = next {
                    *self.island.slot(i) = (s != default_of(i, landfall)).then_some(s);
                }
            }
            Field::Knob(k) => {
                let (steps, v) = (GLOBE_ON_PAGE[k].steps, self.knob_value(k));
                let next = if by > 0 { steps.iter().copied().find(|&s| s > v + 1e-9) } else { steps.iter().rev().copied().find(|&s| s < v - 1e-9) };
                if let Some(s) = next {
                    self.set_knob(k, s);
                }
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
        matches!(f, Field::Seed | Field::To | Field::Advance | Field::Isle(_) | Field::Knob(_))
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
            Field::Isle(i) => {
                let landfall = self.landfall();
                let (least, most) = range_of(i, landfall);
                let x = v.clamp(least, most);
                fit(x, v, setting_words(i, x));
                *self.island.slot(i) = (x != default_of(i, landfall)).then_some(x);
            }
            Field::Knob(k) => {
                let n = knob(k);
                // Land reads 40% on the page. Also accept fractions like 0.4 as before.
                let v = if n.unit == "share" && (typed.contains('%') || v.abs() >= 1.0) { v / 100.0 } else { v };
                let x = if n.whole { v.round() } else { v }.clamp(n.low, n.high);
                fit(x, v, knob_words(k, x));
                self.set_knob(k, x);
            }
            _ => return Err(format!("{} takes no number", f.label())),
        }
        Ok(said)
    }

    /// The line under a field: a term and a number where it can be, a short sentence where not.
    pub fn line(&self, f: Field) -> String {
        match f {
            Field::Start if self.landfall() => {
                let people = self.island_said().people.unwrap_or(isostate_core::island::LANDFALL_PEOPLE.0);
                format!("One harbour town with {} people.", ui::thousands(people as f32))
            }
            Field::Start => starts().get(self.start).map_or(String::new(), |s| s.line.to_string()),
            Field::Seed => "Change the number to explore another planet.".into(),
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
            // (a setting's row has no line under it: its tooltip says what it is)
            Field::Isle(_) | Field::Knob(_) => String::new(),
            Field::Rivers => if self.island.true_rivers == Some(true) { "Each river on the course the planet's water wore.".into() } else { "The game's own bends laid on the planet's rivers.".into() },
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
                "start" => c.start = starts().iter().position(|s| s.word == value).unwrap_or(0),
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
    Planet,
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
    PlanetSettings,
    Generate,
    Continue,
    Load,
    Settings,
    Credits,
    Back,
    Reset,
    /// Make planet, under the small map while the planet waits for it
    Make,
    /// On the globe, in the planet's settings
    Globe,
    Copy,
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
    copying: Option<std::thread::JoinHandle<bool>>,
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
    /// Begin was pressed with a game of the same island and families saved where the new one
    /// would be kept: the saved one, by its place in `saves`, while the page asks (Lexi 85)
    pub confirm: Option<usize>,
    /// when the program started, for saying how long the page took
    t0: std::time::Instant,
    /// the planet Make planet (or Begin) was pressed for (`island_map::planet_of`): only it is
    /// made, and only once asked (0.3.1: a setting turned no longer starts a minute's making)
    pub make: Option<(u64, String)>,
    /// how the whole planet is drawn beside the region (`island_map::PLANET_VIEWS`)
    pub view: island_map::PlanetView,
    /// the saved game whose Delete was pressed once, and asks to be pressed again
    pub deleting: Option<usize>,
    /// the list of saved games is to be laid again (`relist_saves`)
    pub relist: bool,
    /// the ready planet last pressed, and when: pressed again within `TWICE`, its game begins
    ready_at: Option<(usize, std::time::Instant)>,
}

impl Page {
    /// The small map asked for: the island chosen, its planet made only if
    /// Make planet or Begin was pressed for it, drawn as the view chosen.
    pub fn map_ask(&self) -> MapAsk {
        let mut ask = self.choices.map_ask();
        ask.make = self.make.as_ref() == Some(&island_map::planet_of(&ask));
        ask.view = self.view;
        ask
    }

    /// Whether the chosen region's planet waits for Make planet: not kept, not in hand, not asked for.
    pub fn unmade(&self) -> bool {
        let ask = self.map_ask();
        !ask.make && island_map::waits(&ask)
    }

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
            Screen::NewGame | Screen::Planet => Focus::Begin,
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
                return [Focus::Start, Focus::Continue, Focus::Generate, Focus::Load, Focus::Settings, Focus::Credits]
                    .into_iter().filter(|&f| self.enabled(f)).collect();
            }
            Screen::Load => v.extend((0..self.saves.len()).map(Focus::Save)),
            Screen::Settings => v.extend(Field::DISPLAY.into_iter().map(Focus::Field)),
            Screen::Credits => v.extend([Focus::WhatsNew, Focus::Backlog, Focus::Showcase, Focus::Notes]),
            Screen::NewGame => {
                // (the row of ready-made planets first, New Planet last in it)
                v.extend((0..crate::carried::READY.len()).map(Focus::Ready));
                v.push(Focus::NewPlanet);
                v.extend(Field::NEW.into_iter().map(Focus::Field));
                v.extend([Focus::Draw, Focus::Begin, Focus::PlanetSettings]);
            }
            Screen::Planet => {
                v.extend(Field::NEW.into_iter().map(Focus::Field));
                v.extend([Focus::Draw, Focus::Begin, Focus::Copy, Focus::Globe, Focus::Reset]);
                v.extend(Field::island().into_iter().filter(|f| f.shown(&self.choices)).map(Focus::Field));
                if self.unmade() {
                    v.push(Focus::Make);
                }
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
    Reset,
    /// make the planet of the region chosen (a minute)
    Make,
    /// draw the whole planet by height, climate or coal (`island_map::PLANET_VIEWS`)
    View(usize),
    /// open the planet's own view in the page's window (globe.rs)
    Globe,
    Copy,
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
/// A group's name among the settings, hidden when none of its rows is shown.
#[derive(Component)]
struct GroupHead(Part);
#[derive(Component)]
struct MapImage;
/// The two numbers under the map.
#[derive(Component, Clone, Copy, PartialEq)]
enum MapNumber {
    Area,
    Density,
}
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
/// The line under the map on a piece of a globe: where the area lies on its
/// planet, or how far the planet being made has gone.
#[derive(Component)]
struct PlanetLine;
/// A chip of the planet's views under the map, by its place in `island_map::PLANET_VIEWS`.
#[derive(Component)]
struct ViewChip(usize);
/// Make planet, shown while the region chosen waits for its planet.
#[derive(Component)]
struct MakeButton;
#[derive(Component)]
struct NewCount;
/// The parts of the page whose heights decide how tall the list of saved games may be.
#[derive(Component, Clone, Copy, PartialEq)]
enum Fits {
    Page,
    Field,
    Setting,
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
            Fits::Setting if n.padding.top != Val::Px(if short { 0.0 } else { 1.0 }) => {
                n.padding = UiRect::axes(Val::Px(6.0), Val::Px(if short { 0.0 } else { 1.0 }));
                n.border = UiRect::all(Val::Px(if short { 1.0 } else { 2.0 }));
            }
            Fits::GoOn if n.max_height != want => n.max_height = want,
            _ => {}
        }
    }
}

/// What the tooltips of Command and Go on say.
pub const COMMAND_SAYS: &str = "Copy the command for this new game to the clipboard.";
pub const GO_ON_SAYS: &str = "Choose a saved game to resume it. The game replays earlier years to restore your progress. Recreating a missing planet can take a minute or more.";

/// A tooltip behind a name on the page, from its own words, with links to the
/// glossary's terms where its words name them.
fn tip(name: &str, says: &str) -> crate::tips::Tip {
    let g = crate::words::glossary();
    crate::tips::Tip::new(name, crate::tips::TipBody { term: name.to_string(), says: g.pieces(says, g.key_of(name)), ..default() })
}


/// Run the page, and return the program's exit code.
pub fn run(asked: Asked, t0: std::time::Instant) -> i32 {
    let picture = match &asked.mode {
        Mode::Picture(p) => Some(p.clone()),
        Mode::Window { .. } => None,
    };
    // what it remembers: not in a picture, which shows the page as it first opens
    let mut choices = match &picture {
        Some(_) => Choices::default(),
        None => std::fs::read_to_string(kept_at()).map(|t| Choices::from_text(&t)).unwrap_or_default(),
    };
    if let Some(i) = picture.as_ref().and_then(|p| p.start.as_ref()).and_then(|w| starts().iter().position(|s| &s.word == w)) {
        choices.start = i;
    }
    if let Some(p) = &picture {
        choices.island = choices.island.and(&p.sets);
        if let Some(s) = p.seed {
            choices.seed = s.clamp(1, MOST_SEED);
        }
    }
    let saves = saves::listed_in(&saves::folder());
    let size = asked.size.unwrap_or(choices.size);
    // a planet made on the page is held in hand, so that a region moved on it is laid flat at once
    isostate_core::globeland::hold_planets(true);
    eprintln!("the start page: {} saved game{} in {}", saves.len(), if saves.len() == 1 { "" } else { "s" }, saves::folder().display());
    let mut page = Page { choices, saves, focus: Focus::Start, screen: Screen::Home, said: None, copying: None, mode: asked.mode.clone(), typing: None, naming: None, go: None, confirm: None, t0, make: None, deleting: None, relist: true, view: island_map::PlanetView::Height, ready_at: None };
    page.show(picture.as_ref().map_or(Screen::Home, |p| {
        if p.island {
            Screen::Planet
        } else if p.start.is_some() || p.seed.is_some() || p.begin || p.ready.is_some() {
            Screen::NewGame
        } else {
            p.screen
        }
    }));
    if let Some(p) = &picture {
        if p.make {
            act(&mut page, Press::Make);
        }
        if p.goon {
            act(&mut page, Press::Menu(Focus::Continue));
        }
        if let Some(v) = p.view {
            act(&mut page, Press::View(v));
        }
        if let Some(r) = p.ready {
            act(&mut page, Press::Ready(r));
        }
    }

    let mut app = App::new();
    let mut watching = None;
    if let Some(p) = &picture {
        // (a timing runs its frames as fast as they come, so that a frame's time is its work)
        let wait = if p.time { std::time::Duration::ZERO } else { std::time::Duration::from_secs_f64(1.0 / 30.0) };
        app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() }).disable::<WinitPlugin>())
            .add_plugins(ScheduleRunnerPlugin::run_loop(wait));
        watching = Some(crate::PipelinesWaiting::watch(&mut app));
    } else {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { title: crate::build_line(), resolution: WindowResolution::new(size.0, size.1), ..default() }),
            ..default()
        }));
        // the game's icon on the page's window too, on Windows (window_icon.rs)
        app.add_plugins(crate::window_icon::plugin);
        // F11, and the page opened fullscreen, maximised or in a window as it was last left, apart
        // from the game's window (window_memory.rs; Lexi 130)
        app.add_plugins(crate::window_memory::page_plugin);
        // the page drawn at the game's pace: its cap, fewer while untouched and while behind (pace.rs)
        crate::pace::plugin(&mut app, None, true);
    }
    // its systems one after another, as the game's (pace.rs)
    crate::pace::in_turn(&mut app);
    app.insert_resource(ClearColor(GROUND))
        .insert_resource(page)
        .insert_resource(PageSize(size))
        // What's new and the backlog are the game's own cards, opened from the page's foot
        .insert_resource(crate::note::About { island: "the start page".into(), settings: "none: no game is open".into(), anew: None, kept_in: "nothing is kept from the page".into(), folder: Ok(saves::notes()) })
        .add_systems(Startup, setup)
        .add_plugins(crate::whats_new::plugin)
        .add_plugins(crate::backlog_seen::plugin)
        // the tooltips that lock and nest, behind each choice's name (tips.rs); Esc closes them first
        .add_plugins(crate::tips::plugin)
        // (after the pointer's own pass over the buttons, so that a button Enter presses stays pressed for the cards to see)
        // (the page asleep while the globe is open in its window: the keys go to the globe alone)
        .add_systems(PreUpdate, keys.after(bevy::input::InputSystems).after(bevy::ui::UiSystems::Focus).after(crate::tips::escape).run_if(globe::awake))
        .init_resource::<MapState>()
        .add_systems(Update, (ui::button_colours, ui::row_colours, ui::wheel_lists, ui::scroll_thumbs, (copy_finished, pointer, presses, map_click, draw, relist_saves, draw_ready).chain().run_if(globe::awake), save_titles, draw_island, map_ask, map_take, planet_buttons, fit, news_count, up_after, go).chain());
    globe::plugin(&mut app);
    if let Some(p) = picture {
        let globe = p.globe;
        app.insert_resource(Shooting { ask: p, crop: asked.crop, frames: 0, image: None, asked_at: None, held: None, timing: None });
        if globe {
            app.init_resource::<globe::GlobeShot>().add_systems(Update, globe::shoot.after(go));
        } else {
            app.add_systems(Update, shoot.after(go));
        }
    }
    // (a picture that was not written, a game that did not take its own, or a shader the renderer
    // refused, ends the program with 1)
    let exit = app.run();
    watching.unwrap_or_default().verdict(exit)
}

#[derive(Resource)]
struct PageSize((u32, u32));

fn setup(mut commands: Commands, mut fonts: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>, page: Res<Page>, size: Res<PageSize>, shooting: Option<ResMut<Shooting>>, mut map: ResMut<MapState>) {
    let font = fonts.add(Font::from_bytes(crate::FREDOKA.to_vec()));
    commands.insert_resource(UiFont(font.clone()));
    // (the tooltips keep themselves inside the main camera's view)
    let mut cam = commands.spawn((Camera2d, IsDefaultUiCamera, crate::MainCam));
    if let Some(mut shooting) = shooting {
        let mut img = Image::new_target_texture(size.0 .0, size.0 .1, TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let handle = images.add(img);
        cam.insert(RenderTarget::Image(handle.clone().into()));
        shooting.image = Some(handle);
    }
    // the small map's picture, clear until its first map is made
    let extent = Extent3d { width: island_map::MAP_W as u32, height: island_map::MAP_H as u32, depth_or_array_layers: 1 };
    let image = images.add(Image::new(extent, TextureDimension::D2, vec![0; island_map::MAP_W * island_map::MAP_H * 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default()));
    map.image = Some(image.clone());
    spawn_page(&mut commands, &font, &page, image, menu::art(&mut images));
}

/// The page, laid once; its fields' values are laid again as they change (`draw`).
fn spawn_page(commands: &mut Commands, f: &Handle<Font>, page: &Page, map: Handle<Image>, art: Handle<Image>) {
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
                island_card(row, f, map);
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
    if s.landfall {
        details.push("Landfall".into());
    }
    if !s.switches.plain() {
        details.push("Custom rules".into());
    }
    // where its island's settings differ from the usual island's
    details.extend(saves::island_words(&s.island));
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
pub const NEW_PLANET_SAYS: &str = "Make a planet of your own from another number. Planet settings open on its map to choose a region and turn its knobs.";

/// What the line under the row of planets says.
pub const READY_HINT: &str = "Ready-made planets begin at once. Double-click one to start.";

/// How soon a ready planet pressed again begins its game, as a double click.
const TWICE: std::time::Duration = std::time::Duration::from_millis(450);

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
/// own. I should be able to hop into a game immediately if I so choose"). A release carries each
/// ready planet (carried.rs), so a game on one begins at once: Begin, Enter on its chip, or a
/// double click on it. The chips are plain until each has its icon; the one the page is on is lit,
/// as a chosen chip is, and New Planet is lit on a planet of one's own.
fn planet_row(c: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    let ready = &crate::carried::READY;
    c.spawn(Node { margin: UiRect::vertical(Val::Px(6.0)), justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|row| {
        for i in 0..=ready.len() {
            let r = ready.get(i);
            let (focus, press) = if r.is_some() { (Focus::Ready(i), Press::Ready(i)) } else { (Focus::NewPlanet, Press::NewPlanet) };
            let (name, says) = r.map_or(("New Planet", NEW_PLANET_SAYS), |r| (r.name, r.says));
            row.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(5.0), width: Val::Px(80.0), ..default() }, Interaction::default(), FocusPolicy::Block, press, tip(name, says)))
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
                    ch.spawn(ui::text(f, name, 12.5, INK));
                });
        }
    });
    c.spawn(Node { margin: UiRect::bottom(Val::Px(6.0)), ..default() }).with_children(|h| {
        h.spawn(ui::text(f, READY_HINT, 12.5, MUTED));
    });
}

/// Light the ready planet the page is on, or New Planet on a planet of one's own while its settings
/// are open.
fn draw_ready(page: Res<Page>, mut discs: Query<(&ReadyDisc, &mut BackgroundColor)>, mut plus: Query<&mut TextColor, With<PlusSign>>) {
    if !page.is_changed() {
        return;
    }
    let on = page.choices.ready();
    let lit = |d: Option<usize>| match d {
        Some(_) => on == d,
        None => on.is_none() && page.screen == Screen::Planet,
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
            b.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::PlanetSettings), Press::Menu(Focus::PlanetSettings), menu::ChangePlanet))
                .with_children(|t| { t.spawn(ui::text(f, "Planet settings", 14.0, INK)); });
            b.spawn(Node { flex_grow: 1.0, ..default() });
            b.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Copy), Press::Copy, tip("Copy command", COMMAND_SAYS), Screen::Planet))
                .with_children(|t| { t.spawn(ui::text(f, "Copy command", 14.0, INK)); });
        });
    });
}

/// What the tooltips of Reset, Area and Density say.
pub const RESET_SAYS: &str = "Reset restores the default planet settings and clears the selected region. The planet number stays the same.";
pub const AREA_SAYS: &str = "The area of dry land in the region. This excludes lakes and sea.";
pub const DENSITY_SAYS: &str = "People per km² of land in 1750. More people on the same land give each worker less land to farm.";
/// What the tooltips of the planet's views and of Make planet say.
pub const PLANET_SAYS: &str = "The map shows height, climate or coal across the planet. Click or drag to choose a region. A selection over water moves to the nearest coast.";
pub const MAKE_SAYS: &str = "Creating a planet can take a minute or more. The game saves the planet for future visits.";

/// The tooltip of setting `i`: its term's own, from the glossary, with its
/// range and the usual island's value as rows.
fn setting_tip(i: usize) -> crate::tips::Tip {
    let g = crate::words::glossary();
    use crate::words::plain;
    let range = |landfall| {
        let (least, most) = range_of(i, landfall);
        format!("{} to {}", setting_words(i, least), setting_words(i, most))
    };
    let mut rows = vec![(plain("Range"), plain(range(false))), (plain("Usual"), plain(setting_words(i, default_of(i, false))))];
    if SETTINGS[i].name == "people" {
        rows.extend([(plain("Landfall range"), plain(range(true))), (plain("Landfall usual"), plain(setting_words(i, default_of(i, true))))]);
    }
    crate::tips::Tip::new(ON_PAGE[i].label, crate::tips::TipBody::term(g, ON_PAGE[i].term, None, rows))
}

/// The island's settings in their three groups, beside the small map of the
/// island they make, with its legend and its two numbers.
fn island_card(row: &mut ChildSpawnerCommands, f: &Handle<Font>, map: Handle<Image>) {
    row.spawn((
        Screen::Planet,
        ui::card(Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)), row_gap: Val::Px(6.0), border_radius: BorderRadius::all(Val::Px(18.0)), flex_shrink: 0.0, ..default() }),
    ))
    .with_children(|c| {
        c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|h| {
            h.spawn(ui::text(f, "Planet settings", 22.0, INK));
            h.spawn(Node { flex_grow: 1.0, ..default() });
            h.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Globe), Press::Globe)).with_children(|b| {
                b.spawn((ui::text(f, "On the globe", 14.0, INK), tip("On the globe", globe::GLOBE_SAYS)));
            });
            h.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Reset), Press::Reset)).with_children(|b| {
                b.spawn((ui::text(f, "Reset", 14.0, INK), tip("Reset", RESET_SAYS)));
            });
        });
        c.spawn(Node { column_gap: Val::Px(12.0), align_items: AlignItems::FlexStart, ..default() }).with_children(|body| {
            body.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(0.0), ..default() }).with_children(|col| {
                for (part, name) in GROUPS {
                    col.spawn((ui::text(f, name, 15.0, INK), Node { margin: UiRect::new(Val::Px(6.0), Val::Px(0.0), Val::Px(5.0), Val::Px(1.0)), ..default() }, GroupHead(part)));
                    for field in Field::island().into_iter().filter(|fl| fl.part() == Some(part)) {
                        setting_row(col, f, field);
                    }
                }
            });
            body.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(5.0), margin: UiRect::top(Val::Px(6.0)), ..default() }).with_children(|m| {
                // (a click or a drag on the planet at its right puts the region there: `map_click`)
                m.spawn((ImageNode::new(map), Node { width: Val::Px(island_map::MAP_W as f32), height: Val::Px(island_map::MAP_H as f32), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }, BackgroundColor(Color::srgb(0.86, 0.88, 0.84)), Interaction::default(), RelativeCursorPosition::default(), MapImage));
                // the planet's three views, and Make planet while the planet waits for it
                m.spawn(Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|v| {
                    v.spawn((ui::text(f, "Planet", 13.0, MUTED), Node { margin: UiRect::right(Val::Px(2.0)), ..default() }, tip("Planet", PLANET_SAYS)));
                    for (i, (_, name)) in island_map::PLANET_VIEWS.iter().enumerate() {
                        v.spawn((Node { padding: UiRect::axes(Val::Px(9.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }, BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, ViewChip(i), Press::View(i))).with_children(|b| {
                            b.spawn(ui::text(f, name, 13.0, INK));
                        });
                    }
                    v.spawn(Node { flex_grow: 1.0, ..default() });
                    v.spawn((ui_button(), BackgroundColor(CHOSEN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, Focusable(Focus::Make), Press::Make, MakeButton)).with_children(|b| {
                        b.spawn((ui::text(f, "Make planet", 14.0, Color::WHITE), tip("Make planet", MAKE_SAYS)));
                    });
                });
                // the legend: the towns of the start and the four riches' marks
                m.spawn(Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|l| {
                    let g = crate::words::glossary();
                    for (name, key, col, size) in [("Towns", "market_town", [0.22, 0.13, 0.08], 9.0), ("Coal", "coal", island_map::COAL, 6.0), ("Ore", "ore", island_map::ORE, 6.0), ("Stone", "stone", island_map::STONE, 6.0), ("Clay", "clay", island_map::CLAY, 6.0)] {
                        l.spawn(Node { column_gap: Val::Px(4.0), align_items: AlignItems::Center, ..default() }).with_children(|k| {
                            k.spawn((Node { width: Val::Px(size), height: Val::Px(size), border_radius: BorderRadius::all(Val::Px(size / 2.0)), ..default() }, BackgroundColor(Color::srgb(col[0], col[1], col[2]))));
                            k.spawn((ui::text(f, name, 13.0, MUTED), crate::tips::Tip::new(name, crate::tips::TipBody::term(g, key, None, Vec::new()))));
                        });
                    }
                });
                m.spawn(Node { column_gap: Val::Px(14.0), align_items: AlignItems::Baseline, ..default() }).with_children(|n| {
                    for (label, says, which) in [("Area", AREA_SAYS, MapNumber::Area), ("Density", DENSITY_SAYS, MapNumber::Density)] {
                        n.spawn(Node { column_gap: Val::Px(6.0), align_items: AlignItems::Baseline, ..default() }).with_children(|p| {
                            p.spawn((ui::text(f, label, 13.5, MUTED), tip(label, says)));
                            p.spawn((ui::text(f, "\u{2026}", 16.0, INK), which));
                        });
                    }
                });
                m.spawn((ui::text(f, "", 13.0, MUTED), Node { display: Display::None, max_width: Val::Px(island_map::MAP_W as f32), ..default() }, PlanetLine));
            });
        });
    });
}

/// A knob's tooltip: what its two ends make, its range, the planet's own value, and its name in `--island`.
fn knob_tip(k: usize) -> crate::tips::Tip {
    use crate::words::plain;
    let n = knob(k);
    let rows = vec![(plain("Range"), plain(format!("{} to {}", knob_words(k, n.low), knob_words(k, n.high)))), (plain("Usual"), plain(knob_words(k, n.default))), (plain("Command option"), plain(format!("{}=", n.key)))];
    crate::tips::Tip::new(n.name, crate::tips::TipBody { term: n.name.to_string(), says: plain(GLOBE_ON_PAGE[k].says), rows, ..default() })
}

/// A setting's row: its label, with its tooltip, and its value between - and +
/// (the world's, its two chips).
fn setting_row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, field: Field) {
    let says = match field {
        Field::Isle(i) => setting_tip(i),
        Field::Knob(k) => knob_tip(k),
        Field::Rivers => tip(field.label(), field.says()),
        _ => return,
    };
    p.spawn((
        Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(8.0)), flex_shrink: 0.0, ..default() },
        BorderColor::all(Color::NONE),
        Interaction::default(),
        Focusable(Focus::Field(field)),
        FieldRow(field),
        Fits::Setting,
    ))
    .with_children(|r| {
        r.spawn(Node { width: Val::Px(88.0), flex_shrink: 0.0, ..default() }).with_children(|l| {
            l.spawn((ui::text(f, field.label(), 14.0, MUTED), says));
        });
        r.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() }, FieldBox(field)));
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
        // (whether it is said, which colours it, as `lay_field` reads it: a globe's knob a hair off
        // the planet's own shows the same words, and is said)
        let said = match field {
            Field::Isle(i) => c.island_said().get(i).is_some(),
            Field::Knob(k) => c.island_said().knobs.contains_key(GLOBE_ON_PAGE[k].key),
            _ => false,
        };
        format!("{} {said} {typing:?}", c.value(field))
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
        // (a setting's value is in the colour of what is chosen while it differs from the usual island's)
        let (width, size, ink) = match field {
            Field::Size => (118.0, 17.0, INK),
            Field::Isle(i) => (84.0, 15.0, if c.island_said().get(i).is_some() { CHOSEN } else { INK }),
            Field::Knob(k) => (84.0, 15.0, if c.island_said().knobs.contains_key(GLOBE_ON_PAGE[k].key) { CHOSEN } else { INK }),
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
/// family's, or the island's) lets it follow its own again.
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

/// The keyboard accepts the signs shown by Warmth and the percent sign shown by Land.
fn type_number(field: Field, text: &mut String, input: &str) {
    for ch in input.chars() {
        let sign = text.is_empty() && matches!(ch, '+' | '-' | '\u{2212}');
        let percent = ch == '%' && matches!(field, Field::Knob(k) if knob(k).unit == "share");
        if text.len() < 12 && !text.ends_with('%') && (ch.is_ascii_digit() || ch == '.' || sign || percent) {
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
            let Some(r) = crate::carried::READY.get(i) else { return };
            // (pressed twice running, as a double click: its game begun)
            let twice = page.ready_at.is_some_and(|(j, at)| j == i && at.elapsed() < TWICE);
            page.ready_at = Some((i, std::time::Instant::now()));
            page.choices.seed = r.seed;
            // the planet as it is carried: its knobs and none of the land's settings, in the
            // region it chooses itself; the people's settings are no part of the planet
            let old = &page.choices.island;
            page.choices.island = Island { globe: old.globe, people: old.people, towns: old.towns, ..Island::parse(r.knobs).unwrap_or_default() };
            page.focus = Focus::Ready(i);
            if twice {
                page.ready_at = None;
                begin(page);
            }
        }
        Press::NewPlanet => {
            // a planet of one's own: another number, none of the ready ones, its settings as the
            // planet comes, and the planet's settings opened on its map to choose a region
            draw_another(page);
            while crate::carried::READY.iter().any(|r| r.seed == page.choices.seed) {
                draw_another(page);
            }
            let old = &page.choices.island;
            page.choices.island = Island { globe: old.globe, people: old.people, towns: old.towns, ..Island::default() };
            page.show(Screen::Planet);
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
                Focus::PlanetSettings => page.show(Screen::Planet),
                Focus::Generate => {
                    // A fresh number to try. The world is only made once the
                    // player approves it or starts a game on it.
                    draw_another(page);
                    page.show(Screen::Planet);
                    page.focus = Focus::Field(Field::Seed);
                }
                Focus::Continue => {
                    if let Some(i) = page.latest() {
                        act(page, Press::GoOn(i));
                    }
                }
                Focus::Load => page.show(Screen::Load),
                Focus::Settings => page.show(Screen::Settings),
                Focus::Credits => page.show(Screen::Credits),
                Focus::Back => {
                    let remember = page.screen == Screen::Settings && matches!(page.mode, Mode::Window { .. });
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
        Press::Reset => {
            // (the world chosen stays: Reset puts the settings of the island or the globe back)
            page.choices.island = Island { globe: page.choices.island.globe, ..Island::default() };
            page.focus = Focus::Reset;
        }
        Press::Make => {
            page.make = Some(island_map::planet_of(&page.choices.map_ask()));
            page.focus = Focus::Make;
        }
        Press::View(i) => page.view = island_map::PLANET_VIEWS.get(i).map_or(page.view, |v| v.0),
        // (the globe is opened by globe.rs, and the page is left as it is)
        Press::Globe => {}
        Press::Copy => {
            if page.copying.is_none() {
                page.copying = Some(copy(command_line(&program(), &page.args())));
                page.said = Some(COPYING.into());
            }
        }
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
    match page.clash().filter(|_| matches!(page.mode, Mode::Window { .. })) {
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
        // (a game held for its planet: Escape lets it go, and the planet goes on being made)
        if !wn.open && !backlog.open && keys.just_pressed(KeyCode::Escape) && holding(&page) {
            page.go = None;
            page.said = Some("Launch cancelled. The planet will finish generating in the background.".into());
        }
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
            // a ready planet: chosen, and its game begun, as Enter on a field begins
            Focus::Ready(i) => {
                act(&mut page, Press::Ready(i));
                act(&mut page, Press::Begin);
            }
            Focus::NewPlanet => act(&mut page, Press::NewPlanet),
            Focus::Field(_) if page.screen == Screen::Settings => act(&mut page, Press::Menu(Focus::Back)),
            Focus::Field(_) | Focus::Begin => act(&mut page, Press::Begin),
            f @ (Focus::Start | Focus::PlanetSettings | Focus::Generate | Focus::Load | Focus::Continue | Focus::Settings | Focus::Credits | Focus::Back) => act(&mut page, Press::Menu(f)),
            Focus::Draw => act(&mut page, Press::Draw),
            Focus::Reset => act(&mut page, Press::Reset),
            Focus::Make => act(&mut page, Press::Make),
            Focus::Globe => {
                globe_open.write(globe::Open);
            }
            Focus::Copy => act(&mut page, Press::Copy),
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
fn draw_island(page: Res<Page>, mut q: Query<(&mut Node, Option<&Screen>, Option<&GroupHead>, Has<menu::Back>, Has<menu::ChangePlanet>), Or<(With<Screen>, With<GroupHead>, With<menu::Back>, With<menu::ChangePlanet>)>>) {
    if !page.is_changed() {
        return;
    }
    for (mut node, screen, head, back, change) in &mut q {
        let visible = if change {
            page.screen == Screen::NewGame
        } else if back {
            page.screen != Screen::Home
        } else if let Some(h) = head {
            Field::island().iter().any(|f| f.part() == Some(h.0) && f.shown(&page.choices))
        } else {
            screen == Some(&page.screen) || (screen == Some(&Screen::NewGame) && page.screen == Screen::Planet)
        };
        let display = if visible { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

/// The small map, and the maps made for it (island_map.rs): the threads that
/// make them, the last island asked for and its number, and the map on show.
#[derive(Resource, Default)]
struct MapState {
    maker: Option<island_map::Maker>,
    turn: u64,
    asked: Option<MapAsk>,
    asked_at: Option<std::time::Instant>,
    /// the map on show: its number and whether it is the whole island
    shown: Option<(u64, bool)>,
    image: Option<Handle<Image>>,
    /// how long each map took from the ask to the page, seconds, sketch and whole
    took: Vec<(bool, f32)>,
    /// on a piece of a globe, where the area on show lies on its planet
    place: Option<String>,
    /// whether the map on show is of a region made, not of its planet waiting for Make planet
    made: bool,
}

/// Ask for the map of `ask` unless it is the one asked for last.
fn ask_map(map: &mut MapState, ask: MapAsk) {
    if map.asked.as_ref() == Some(&ask) {
        return;
    }
    map.turn += 1;
    let turn = map.turn;
    map.maker.get_or_insert_with(island_map::Maker::start).ask(turn, &ask);
    map.asked = Some(ask);
    map.asked_at = Some(std::time::Instant::now());
}

/// Whether Begin waits for the planet of a piece of a globe, or Go on for a
/// saved game's (`go`).
fn holding(page: &Page) -> bool {
    begin_waits(page) || save_waits(page).is_some()
}

/// Whether Begin waits for the planet of a piece of a globe.
fn begin_waits(page: &Page) -> bool {
    page.go.as_ref() == Some(&page.choices.args()) && island_map::waits(&page.choices.map_ask())
}

/// The planet a saved game that Go on was pressed for waits for, its number
/// and knobs: one not stored yet (`Listed::unmade`), which the page makes
/// before the game is started, so that the minute or more is spent where the
/// page can say how far it has gone and not before the game's window opens.
fn save_waits(page: &Page) -> Option<(u64, isostate_core::globeland::GlobeParams)> {
    let Focus::Save(i) = page.focus else { return None };
    let s = page.saves.get(i)?;
    (page.go.is_some() && page.go == Some(page.args()) && s.unmade()).then(|| s.planet.clone()).flatten()
}

/// A saved game's planet being made on a thread of its own (`go`): which, and
/// how its making ended, once it has.
struct SaveMaking {
    planet: (u64, isostate_core::globeland::GlobeParams),
    done: std::sync::Arc<std::sync::Mutex<Option<Result<(), String>>>>,
}

/// Ask for the map of the island chosen, once the settings are open, whenever
/// the island chosen changes. Nothing waits for it, and no planet is made
/// for it until Make planet is pressed.
fn map_ask(page: Res<Page>, mut map: ResMut<MapState>) {
    if !page.is_changed() || page.screen != Screen::Planet {
        return;
    }
    ask_map(&mut map, page.map_ask());
}

/// A click on the whole planet at the small map's right puts the region's
/// middle there; held and moved, the region follows the pointer.
fn map_click(mut page: ResMut<Page>, q: Query<(&Interaction, &RelativeCursorPosition), With<MapImage>>) {
    if page.go.is_some() {
        return;
    }
    for (i, rel) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        let Some(n) = rel.normalized else { continue };
        let Some((la, lo)) = island_map::place_at((n.x + 0.5) * island_map::MAP_W as f32, (n.y + 0.5) * island_map::MAP_H as f32) else { continue };
        if (page.choices.island.lat, page.choices.island.lon) != (Some(la), Some(lo)) {
            page.choices.put_region(la, lo);
        }
    }
}

/// The views' chips lit as chosen, and Make planet shown while the planet waits for it.
fn planet_buttons(page: Res<Page>, map: Res<MapState>, mut chips: Query<(&ViewChip, &mut BackgroundColor, &Children)>, mut texts: Query<&mut TextColor>, mut make: Query<&mut Node, With<MakeButton>>) {
    if !page.is_changed() && !map.is_changed() {
        return;
    }
    for (c, mut bg, children) in &mut chips {
        let on = island_map::PLANET_VIEWS.get(c.0).is_some_and(|v| v.0 == page.view);
        bg.set_if_neq(BackgroundColor(if on { CHOSEN } else { BTN }));
        for k in children.iter() {
            if let Ok(mut t) = texts.get_mut(k) {
                t.set_if_neq(TextColor(if on { Color::WHITE } else { INK }));
            }
        }
    }
    let display = if page.screen == Screen::Planet && page.unmade() { Display::Flex } else { Display::None };
    for mut n in &mut make {
        if n.display != display {
            n.display = display;
        }
    }
}


/// A cached globe can supply a selection before its detailed map is available.
fn preview_hint(island: &Island) -> String {
    match (island.lat, island.lon) {
        (Some(lat), Some(lon)) => format!("Region at {}. Use Make planet to preview it.", island_map::lat_lon_words(lat, lon)),
        _ => "Select Make planet to preview this region.".into(),
    }
}

/// Put a map made in the picture's place when it is newer than the one on
/// show, and dim the map while a newer one is being made.
fn map_take(mut map: ResMut<MapState>, mut images: ResMut<Assets<Image>>, mut node: Query<&mut ImageNode, With<MapImage>>, mut numbers: Query<(&mut Text, &MapNumber), Without<PlanetLine>>, mut planet: Query<(&mut Text, &mut Node), (With<PlanetLine>, Without<MapNumber>)>) {
    let made = map.maker.as_ref().map(|m| m.take()).unwrap_or_default();
    for pic in made {
        if let Some(fault) = &pic.fault {
            eprintln!("the start page's map could not be made: {fault}");
            continue;
        }
        if !island_map::replaces(map.shown, (pic.turn, pic.whole)) {
            continue;
        }
        let since = map.asked_at.map_or(0.0, |t| t.elapsed().as_secs_f32());
        if pic.turn == map.turn {
            map.took.push((pic.whole, since));
        }
        let density = pic.density();
        if !pic.made {
            eprintln!("the start page's map: planet {} is not made yet: it waits for Make planet", map.asked.as_ref().map_or(0, |a| a.seed));
        } else {
            eprintln!(
            "the start page's map: the {} of planet {} made in {:.2} s{}: {} km² of land, {} towns, {density:.1} people/km²",
            if pic.whole { "whole region" } else { "sketch" },
            map.asked.as_ref().map_or(0, |a| a.seed),
            pic.took,
            if pic.turn == map.turn { format!(", on the page {since:.2} s after it was asked for") } else { ", an older planet's".to_string() },
            pic.land_km2,
            pic.towns
        );
        }
        if let Some(mut img) = map.image.as_ref().and_then(|h| images.get_mut(h)) {
            img.data = Some(pic.rgba);
        }
        map.shown = Some((pic.turn, pic.whole));
        map.place = pic.place.clone();
        map.made = pic.made;
        for (mut t, which) in &mut numbers {
            let v = match which {
                // (a region not made yet has no land to count)
                _ if !pic.made => "\u{2026}".to_string(),
                MapNumber::Area => format!("{} km\u{00b2}", ui::thousands(pic.land_km2 as f32)),
                MapNumber::Density => format!("{density:.1} /km\u{00b2}"),
            };
            if t.0 != v {
                t.0 = v;
            }
        }
    }
    // the old map stays, dimmed, until the new one is ready
    let waiting = map.shown.is_none_or(|(turn, _)| turn < map.turn);
    // on a piece of a globe, where it lies, or while its planet is made how far that has gone
    let globe = map.asked.as_ref().is_some_and(|a| a.island.on_globe());
    // (a planet is made only once asked: Make planet, or Begin)
    let making = map.asked.as_ref().is_some_and(|a| a.make && island_map::waits(a));
    let line = match (globe, waiting) {
        (false, _) => None,
        _ if making => Some(format!("Creating the planet · {}", island_map::making())),
        (true, true) => Some("Loading the planet…".to_string()),
        (true, false) if !map.made => map.asked.as_ref().map(|a| preview_hint(&a.island)),
        (true, false) => map.place.as_ref().map(|p| format!("Region at {p}. Click the planet to move it.")),
    };
    for (mut t, mut n) in &mut planet {
        let display = if line.is_some() { Display::Flex } else { Display::None };
        if n.display != display {
            n.display = display;
        }
        let words = line.clone().unwrap_or_default();
        if t.0 != words {
            t.0 = words;
        }
    }
    let alpha = if waiting { 0.45 } else { 1.0 };
    for mut n in &mut node {
        if n.color.alpha() != alpha {
            n.color = Color::WHITE.with_alpha(alpha);
        }
    }
}

/// The count of what is new on What's new's button, once the devlog is read;
/// the game's chip for it, which stands at the top right of a game, is not shown here.
fn news_count(wn: Res<crate::whats_new::WhatsNew>, mut chip: Query<&mut Visibility, With<crate::whats_new::StartChip>>, mut count: Query<(&mut Node, &Children), With<NewCount>>, mut texts: Query<&mut Text>, mut done: Local<bool>) {
    for mut v in &mut chip {
        v.set_if_neq(Visibility::Hidden);
    }
    if *done || !wn.ready {
        return;
    }
    *done = true;
    for (mut n, children) in &mut count {
        n.display = if wn.new > 0 { Display::Flex } else { Display::None };
        for c in children.iter() {
            if let Ok(mut t) = texts.get_mut(c) {
                t.0 = wn.new.to_string();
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

/// Start the program again with what was chosen, and close; or only close.
fn go(mut page: ResMut<Page>, mut exit: MessageWriter<AppExit>, shooting: Option<Res<Shooting>>, mut map: ResMut<MapState>, mut making: Local<Option<SaveMaking>>) {
    // a saved game whose planet is not stored yet (a game of 0.4, whose planet this version makes
    // anew) waits on the page while its planet is made on a thread of its own, the page saying
    // how far it has gone; the game then reads the stored planet, the same to the byte as the
    // one it would have made itself before its window opened (and in a picture, `goon`, the page
    // waits so for its picture)
    if let Some(planet) = save_waits(&page) {
        if making.as_ref().is_none_or(|m| m.planet != planet) {
            let done = std::sync::Arc::new(std::sync::Mutex::new(None));
            let (slot, (seed, g)) = (done.clone(), planet.clone());
            eprintln!("the start page makes planet {seed} before the saved game is gone on with: a minute or more");
            std::thread::spawn(move || {
                let t = std::time::Instant::now();
                let r = isostate_core::globeland::area(seed, &g).map(|_| ());
                eprintln!("the saved game's planet {seed} {} after {:.0} s", if r.is_ok() { "is made" } else { "could not be made" }, t.elapsed().as_secs_f32());
                if let Ok(mut d) = slot.lock() {
                    *d = Some(r);
                }
            });
            *making = Some(SaveMaking { planet, done });
        }
        let ended = making.as_ref().and_then(|m| m.done.lock().ok().and_then(|d| d.clone()));
        match ended {
            // (made, and stored where it can be: a folder that could not be written to lets the game make it again itself)
            Some(Ok(())) => {}
            Some(Err(e)) => {
                *making = None;
                page.go = None;
                page.said = Some(format!("The planet could not be made: {e}"));
                return;
            }
            None => {
                let said = format!("Recreating the planet for your saved game · {}. Escape cancels the launch.", island_map::making());
                if page.said.as_deref() != Some(said.as_str()) {
                    page.said = Some(said);
                }
                return;
            }
        }
    }
    // a picture's page is pressed by its own system, when the picture is taken
    if shooting.is_some() {
        return;
    }
    let Some(args) = page.go.clone() else { return };
    if args.is_empty() {
        eprintln!("the start page is closed");
        exit.write(AppExit::Success);
        return;
    }
    let Mode::Window { from_game } = page.mode else { return };
    // a new game on a piece of a globe whose planet is still being made waits on the
    // page, which says how far it has gone (the map's thread makes it), and then begins
    if begin_waits(&page) {
        // (Begin makes the planet first, as Make planet would)
        let planet = Some(island_map::planet_of(&page.choices.map_ask()));
        if page.make != planet {
            page.make = planet;
        }
        ask_map(&mut map, page.map_ask());
        let said = format!("Creating the planet for your new game · {}. Escape cancels the launch.", island_map::making());
        if page.said.as_deref() != Some(said.as_str()) {
            page.said = Some(said);
        }
        return;
    }
    eprintln!("the start page starts: {}", command_line(&program(), &args));
    // the choices are kept for next time, off the main thread (a fresh folder is made for them)
    let (path, text) = (kept_at(), page.choices.to_text());
    let keeping = std::thread::spawn(move || {
        let _ = path.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(&path, text);
    });
    match launch(&args, from_game) {
        Ok(_) => {
            let _ = keeping.join();
            exit.write(AppExit::Success);
        }
        Err(e) => {
            page.go = None;
            page.said = Some(format!("The game could not be started: {}", saves::plainly(&e)));
        }
    }
}

/// The menu has already asked which save to play. Mark just that file in
/// the child process so a terminal's --load still opens the welcome card.
const MENU_SAVE: &str = "ISOSTATE_MENU_SAVE";

fn load_path(args: &[String]) -> Option<&str> {
    args.windows(2).find(|a| a[0] == "--load").map(|a| a[1].as_str())
}

pub fn loaded_from_menu() -> bool {
    std::env::var(MENU_SAVE).is_ok_and(|file| load_path(&crate::command_line()) == Some(file.as_str()))
}

/// The program, started again with `args`. A copy started from a game's
/// Start page (`from_game`) is told that it was restarted, so that a game
/// gone on with waits for the one closing to let go of it.
pub fn launch(args: &[String], from_game: bool) -> std::io::Result<std::process::Child> {
    let mut c = std::process::Command::new(std::env::current_exe()?);
    c.args(args);
    if let Some(file) = load_path(args) {
        c.env(MENU_SAVE, file);
    } else {
        c.env_remove(MENU_SAVE);
    }
    if from_game {
        c.env("ISOSTATE_RESTARTED", "1");
    } else {
        c.env_remove("ISOSTATE_RESTARTED");
    }
    // (the sitting's log goes on in it: diagnostics.rs)
    crate::diagnostics::hand_on(&mut c);
    c.spawn()
}

const COPYING: &str = "Copying command…";

/// Only report success once the clipboard program accepts the command.
/// Keep any newer message, such as a save error, in view.
fn copy_finished(mut page: ResMut<Page>) {
    if page.copying.as_ref().is_some_and(|job| job.is_finished()) {
        let ok = page.copying.take().unwrap().join().unwrap_or(false);
        if page.said.as_deref() == Some(COPYING) {
            page.said = Some(if ok { "Command copied." } else { "Could not copy the command. The clipboard is unavailable." }.into());
        }
    }
}

/// Put a line on the system's clipboard, on a thread of its own.
fn copy(line: String) -> std::thread::JoinHandle<bool> {
    std::thread::spawn(move || {
        use std::io::Write;
        let tries: &[(&str, &[&str])] = if cfg!(windows) {
            &[("powershell", &["-NoProfile", "-NonInteractive", "-Command", "[Console]::In.ReadToEnd() | Set-Clipboard"])]
        } else if cfg!(target_os = "macos") {
            &[("pbcopy", &[])]
        } else {
            &[("wl-copy", &[]), ("xclip", &["-selection", "clipboard"])]
        };
        for (cmd, args) in tries {
            let mut c = std::process::Command::new(cmd);
            c.args(*args).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // no console window flashing up over the page
                c.creation_flags(0x0800_0000);
            }
            if let Ok(mut child) = c.spawn() {
                let sent = child.stdin.take().is_some_and(|mut input| input.write_all(line.as_bytes()).is_ok());
                if child.wait().is_ok_and(|s| s.success()) && sent {
                    return true;
                }
            }
        }
        eprintln!("the start page could not put the command line on the clipboard");
        false
    })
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
    timing: Option<Timing>,
}

/// A timing of the page's frames (`--page-shot PATH,time`): every frame's
/// time for `TIME_SECS` seconds, a setting stepped every `TIME_STEP` seconds
/// while the settings are open, as somebody clicking + and - quickly would.
struct Timing {
    began: std::time::Instant,
    last: std::time::Instant,
    frames: Vec<f32>,
    steps: u32,
    done: bool,
}

const TIME_SECS: f32 = 8.0;
const TIME_STEP: f32 = 0.5;

impl Timing {
    /// The frames' times, ms: their number, the median, the 90th and 99th centile, the mean, the longest.
    fn words(&self) -> String {
        let mut ms: Vec<f32> = self.frames.iter().map(|s| s * 1000.0).collect();
        ms.sort_by(f32::total_cmp);
        let at = |q: f32| ms.get(((ms.len() as f32 - 1.0) * q).round() as usize).copied().unwrap_or(0.0);
        let mean = ms.iter().sum::<f32>() / ms.len().max(1) as f32;
        format!("{} frames, median {:.2} ms, 90th {:.2} ms, 99th {:.2} ms, mean {:.2} ms, longest {:.2} ms", ms.len(), at(0.5), at(0.9), at(0.99), mean, ms.last().copied().unwrap_or(0.0))
    }
}

/// With nobody at the page: wait for it to be laid out, its font drawn, its
/// shaders made and What's new read, take its picture, and with `begin` press
/// Begin, starting the game it would start with a picture of its own.
#[allow(clippy::too_many_arguments)]
fn shoot(mut commands: Commands, mut s: ResMut<Shooting>, mut page: ResMut<Page>, map: Res<MapState>, wn: Res<crate::whats_new::WhatsNew>, waiting: Res<crate::PipelinesWaiting>, mut tips: ResMut<crate::tips::Tips>, mut exit: MessageWriter<AppExit>) {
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
            // (with the settings open, the picture waits for the whole island's map)
            let mapped = page.screen != Screen::Planet || (map.turn > 0 && map.shown == Some((map.turn, true)));
            // (with goon, the line at the page's foot saying how far the saved game's planet has gone)
            let making_said = !s.ask.goon || save_waits(&page).is_none() || (page.said.is_some() && ["the plates", "the rivers' wear"].iter().any(|w| island_map::making().starts_with(w)));
            let ready = (wn.ready || held.elapsed().as_secs_f32() > 10.0) && pending == 0 && (s.ask.tip.is_none() || held.elapsed().as_secs_f32() > 2.5) && making_said;
            // (a planet made for the picture takes a minute or more on a busy machine)
            let limit = if s.ask.make { 600.0 } else { 45.0 };
            if s.frames < 20 || (!(ready && (mapped || s.timing.as_ref().is_some_and(|t| !t.done))) && held.elapsed().as_secs_f32() < limit) {
                return;
            }
            // a timing first, once the page is up: then the picture, once its map is made
            if s.ask.time && !s.timing.as_ref().is_some_and(|t| t.done) {
                let now = std::time::Instant::now();
                let (still, every, secs_all) = (s.ask.still, if s.ask.slow { 4.0 } else { TIME_STEP }, if s.ask.slow { 12.0 } else { TIME_SECS });
                let t = s.timing.get_or_insert_with(|| Timing { began: now, last: now, frames: Vec::new(), steps: 0, done: false });
                let frame = now.duration_since(t.last).as_secs_f32();
                t.last = now;
                if now != t.began {
                    t.frames.push(frame);
                }
                let secs = now.duration_since(t.began).as_secs_f32();
                if page.screen == Screen::Planet && !still && secs >= every * (t.steps + 1) as f32 {
                    // stone up a step and down again, a new island each time
                    t.steps += 1;
                    let by = if t.steps % 2 == 1 { 1 } else { -1 };
                    page.choices.step(Field::Isle(2), by);
                }
                if secs >= secs_all {
                    t.done = true;
                    let maps: Vec<String> = map.took.iter().map(|(whole, s)| format!("{}{s:.2}", if *whole { "w" } else { "s" })).collect();
                    eprintln!("the start page's frames over {secs_all} s, the settings {}: {}; {} steps; maps on the page after (s sketch, w whole, s): {}", if page.screen != Screen::Planet { "folded".to_string() } else if still { "open, still".to_string() } else { format!("open, a step every {every} s") }, t.words(), t.steps, maps.join(" "));
                }
                return;
            }
            if !mapped {
                eprintln!("the start page's map was not made in 45 s");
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
                // Begin, as a click would press it, with a picture of what opens beside the page's
                act(&mut page, Press::Begin);
                let mut args = page.go.take().unwrap_or_default();
                let path = std::path::Path::new(&s.ask.path);
                let island = path.with_file_name(format!("{}-island.png", path.file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()));
                eprintln!("the start page starts: {} (and --shot {} for the picture)", command_line(&program(), &args), island.display());
                args.extend(["--shot".to_string(), island.to_string_lossy().into_owned()]);
                match launch(&args, false).and_then(|mut c| c.wait()) {
                    Ok(status) if status.success() && island.exists() => eprintln!("the game it started took its picture: {}", island.display()),
                    Ok(status) => {
                        eprintln!("the game it started ended with {status} and {} picture", if island.exists() { "a" } else { "no" });
                        exit.write(AppExit::from_code(1));
                        return;
                    }
                    Err(e) => {
                        eprintln!("the game could not be started: {e}");
                        exit.write(AppExit::from_code(1));
                        return;
                    }
                }
            }
            exit.write(AppExit::Success);
        }
    }
}

// ------------------------------------------------------------------ a game's way back

/// The help card's button that closes the game and opens the start page.
#[derive(Component)]
pub struct OpenStartPage;

/// In a game: the help card's Start page. The game is saved as it closes
/// (`live::Live`'s drop waits for its thread and its save).
pub fn game_plugin(app: &mut App) {
    app.add_systems(Update, back_to_page);
}

fn back_to_page(q: Query<&Interaction, (Changed<Interaction>, With<OpenStartPage>)>, mut exit: MessageWriter<AppExit>) {
    if !q.iter().any(|i| *i == Interaction::Pressed) {
        return;
    }
    if crate::command_line().iter().any(|a| a == "--script") {
        // a scripted run is one program from start to end: say what would be started, and stop
        println!("script: Start page would start the program again with: --start-page");
        exit.write(AppExit::Success);
        return;
    }
    let mut c = match std::env::current_exe() {
        Ok(exe) => std::process::Command::new(exe),
        Err(e) => {
            eprintln!("the start page could not be opened: {e}");
            return;
        }
    };
    c.arg("--start-page").env_remove("ISOSTATE_RESTARTED").env_remove(MENU_SAVE);
    crate::diagnostics::hand_on(&mut c);
    match c.spawn() {
        Ok(_) => {
            eprintln!("closing the game for the start page");
            exit.write(AppExit::Success);
        }
        Err(e) => eprintln!("the start page could not be opened: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of these choices and saves, at Begin, with nothing open, asked or typed, and the
    /// planet chosen.
    pub(super) fn page_of(choices: Choices, saves: Vec<Listed>) -> Page {
        Page { choices, saves, focus: Focus::Begin, screen: Screen::Planet, said: None, copying: None, mode: Mode::Window { from_game: false }, typing: None, naming: None, go: None, confirm: None, t0: std::time::Instant::now(), make: None, deleting: None, relist: true, view: island_map::PlanetView::Height, ready_at: None }
    }

    fn line(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn only_an_empty_line_or_the_pages_own_options_open_the_page() {
        let none: Vec<String> = Vec::new();
        let window = Some(Asked { mode: Mode::Window { from_game: false }, size: None, crop: None });
        assert_eq!(wanted(&none, &none), Ok(window.clone()));
        // the saves' folder named is still a player's start; any other variable of the house is a tool's
        assert_eq!(wanted(&none, &["ISOSTATE_SAVES".into(), "PATH".into()]), Ok(window));
        for tool in ["ISOSTATE_PLAN", "ISOSTATE_BENCH", "ISOSTATE_RESTARTED", "ISOSTATE_FRAMES", "ISOSTATE_LAND_REPORT"] {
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
        assert_eq!(wanted(&line("--start-page"), &[]), Ok(Some(Asked { mode: Mode::Window { from_game: true }, size: None, crop: None })));
        assert_eq!(
            wanted(&line("--page-shot out/p.png,more,begin --size 1280x720"), &[]),
            Ok(Some(Asked { mode: Mode::Picture(PictureAsk { path: "out/p.png".into(), screen: Screen::Settings, begin: true, ..default() }), size: Some((1280, 720)), crop: None }))
        );
        // Go on pressed for the newest saved game, the page waiting for its planet
        assert!(matches!(wanted(&line("--page-shot p.png,goon"), &[]), Ok(Some(Asked { mode: Mode::Picture(PictureAsk { goon: true, .. }), .. }))));
        // the island's settings in a picture: open, each chosen, and timed
        // a part of the picture kept, and none without a picture
        assert_eq!(wanted(&line("--page-shot p.png --crop 400x300"), &[]).map(|a| a.map(|a| a.crop)), Ok(Some(Some(crate::Crop::Middle(400, 300)))));
        assert!(wanted(&line("--start-page --crop 400x300"), &[]).unwrap_err().contains("--page-shot"));
        let Ok(Some(Asked { mode: Mode::Picture(p), .. })) = wanted(&line("--page-shot p.png,island:stone=0.5,island:towns=8,seed:11,time"), &[]) else { panic!("a picture") };
        assert!(p.island && p.time && p.seed == Some(11) && p.sets == Island::parse("stone=0.5,towns=8").unwrap());
        assert!(wanted(&line("--page-shot p.png,island:rian=450"), &[]).unwrap_err().contains("rian"));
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
            ("Start: Settled", Box::new(|c| c.set(Field::Start, 0)), "--new", |a| a.sandbox && !a.landfall),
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
            ("Start: Landfall", Box::new(|c| c.set(Field::Start, 1)), "--new --landfall", |a| a.landfall && a.sandbox && a.fresh),
            // the island's settings, a row each (and every step of each below)
            // (a setting of the island maker's land is not said on a piece of a globe, whose land the planet makes)
            // the rivers as the planet ran them, said only when chosen, and off again says nothing
            ("Rivers: Original", Box::new(|c| c.set(Field::Rivers, 1)), "--new --island true_rivers=1", |a| a.island.true_rivers == Some(true)),
            ("Rivers: Original, then Add bends", Box::new(|c| { c.set(Field::Rivers, 1); c.step(Field::Rivers, 1); }), "--new", |a| a.island.plain()),
            ("Ore: ×0.25", Box::new(|c| c.island.ore = Some(0.25)), "--new --island ore=0.25", |a| a.island.ore == Some(0.25)),
            ("Stone: ×1.5", Box::new(|c| c.step(Field::Isle(2), 1)), "--new --island stone=1.5", |a| a.island.stone == Some(1.5)),
            ("Clay: ×0.75", Box::new(|c| c.step(Field::Isle(3), -1)), "--new --island clay=0.75", |a| a.island.clay == Some(0.75)),
            ("Woodland: ×2", Box::new(|c| c.island.woods = Some(2.0)), "--new --island woods=2", |a| a.island.woods == Some(2.0)),
            ("Population: 200,000", Box::new(|c| c.step(Field::Isle(5), 1)), "--new --island people=200000", |a| a.island.people == Some(200_000.0) && !a.landfall),
            ("Market towns: 12", Box::new(|c| c.island.towns = Some(12.0)), "--new --island towns=12", |a| a.island.towns == Some(12.0)),
            ("Landfall, Population: 7,000", Box::new(|c| { c.set(Field::Start, 1); c.step(Field::Isle(5), 1); }), "--new --landfall --island people=7000", |a| a.landfall && a.island.people == Some(7_000.0)),
            // (landfall has one town; another start begins with its own people)
            ("Landfall after Market towns: 8 and Population: 270,000", Box::new(|c| { c.island.towns = Some(8.0); c.island.people = Some(270_000.0); c.set(Field::Start, 1); }), "--new --landfall", |a| a.landfall && a.island.plain()),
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
        // every step of every setting, on each start and land it is shown on, begins the game its
        // argument begins: the command line's reader takes it, inside the setting's range, and
        // the setting the game is made with is the one the page shows
        let mut tried = 0;
        // (the settled island and landfall, on a piece of a globe)
        for start in [0, 1] {
            for i in 0..SETTINGS.len() {
                let base = Choices { start, ..Choices::default() };
                if !Field::Isle(i).shown(&base) {
                    continue;
                }
                for &v in steps_of(i, base.landfall()) {
                    let mut c = base.clone();
                    *c.island.slot(i) = Some(v);
                    let args = c.args();
                    let a = crate::parse(&args).unwrap_or_else(|e| panic!("{} = {v}, start {start}: {e}", SETTINGS[i].name));
                    let usual = v == default_of(i, base.landfall());
                    assert_eq!(a.island.get(i), (!usual).then_some(v), "{} = {v}: {}", SETTINGS[i].name, args.join(" "));
                    assert_eq!(c.value(Field::Isle(i)), setting_words(i, v));
                    assert_eq!(a.landfall, base.landfall());
                    tried += 1;
                }
            }
        }
        assert!(tried > 60, "{tried}");
        // every start the simulation offers is on the page, with an argument the command line knows
        assert_eq!(starts().iter().map(|s| s.word).collect::<Vec<_>>(), isostate_core::landfall::STARTS);
        for s in starts() {
            assert!(s.arg.is_none() || crate::USAGE.contains(s.arg.unwrap()), "{}", s.word);
        }
    }

    #[test]
    fn a_saved_game_is_gone_on_with_by_name_and_kept_where_it_was() {
        let dir = saves::test_dir("start-page-saves");
        let listed = |path: &str| Listed { has_orders: false, path: PathBuf::from(path), seed: 11, year: 1800, month: 3, to: 2050, refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Planet 11".into(), anew: None, planet: None, people: 0, picture: None, copy: false };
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
        let game = isostate_core::save::Game::small(11, 0, 0);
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

    #[test]
    fn copying_reports_the_result_unless_another_message_has_taken_its_place() {
        let mut app = App::new();
        app.insert_resource(page_of(Choices::default(), vec![])).add_systems(Update, copy_finished);
        for (ok, message, want) in [(true, COPYING, "Command copied."), (false, COPYING, "Could not copy"), (true, "Save error", "Save error")] {
            let job = std::thread::spawn(move || ok);
            while !job.is_finished() {
                std::thread::yield_now();
            }
            let mut page = app.world_mut().resource_mut::<Page>();
            page.copying = Some(job);
            page.said = Some(message.into());
            app.update();
            let page = app.world().resource::<Page>();
            assert!(page.copying.is_none());
            assert!(page.said.as_deref().unwrap().starts_with(want));
        }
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
        c.set(Field::Start, 1);
        assert_ne!(shown_in(Field::Start, &c, None), before, "the Start row's chip");
        c.set(Field::Start, 0);
        let land = (0..GLOBE_ON_PAGE.len()).find(|&k| GLOBE_ON_PAGE[k].key == "land").unwrap();
        let before = shown_in(Field::Knob(land), &c, None);
        c.set_knob(land, knob(land).default + 0.001);
        assert_eq!(c.value(Field::Knob(land)), "30.1%");
        c.set_knob(land, knob(land).default + 0.00001);
        assert_eq!(c.value(Field::Knob(land)), knob_words(land, knob(land).default));
        assert_ne!(shown_in(Field::Knob(land), &c, None), before, "a knob said, in the same words");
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
        c.set(Field::Start, 1);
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

    /// Every choice and button is reached by the keys alone: Down goes through
    /// all of them and round, and Left or Right changes every field.
    #[test]
    fn every_choice_is_reached_without_the_mouse() {
        let listed = Listed { has_orders: false, path: PathBuf::from("x.json"), seed: 7, year: 1790, month: 0, to: 2050, refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Planet 7".into(), anew: None, planet: None, people: 0, picture: None, copy: false };
        let mut page = page_of(Choices::default(), vec![listed.clone(), listed]);
        for (screen, start) in [(Screen::Home, 0), (Screen::NewGame, 0), (Screen::Planet, 0), (Screen::Planet, 1), (Screen::Settings, 0), (Screen::Load, 0), (Screen::Credits, 0)] {
            page.show(screen);
            page.choices = Choices { start, ..Choices::default() };
            assert_eq!(page.order().contains(&Focus::Reset), screen == Screen::Planet);
            assert_eq!(page.order().contains(&Focus::Field(Field::Isle(6))), screen == Screen::Planet && start == 0);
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
                Screen::Planet => Field::NEW.into_iter().chain(Field::island()).filter(|f| f.shown(&page.choices)).collect(),
                _ => Vec::new(),
            };
            for f in fields {
                assert!(order.contains(&Focus::Field(f)), "{f:?}");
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
        // Reset puts every planet setting back.
        page.choices = Choices { island: Island::parse("stone=0.5,towns=8").unwrap(), ..Choices::default() };
        act(&mut page, Press::Reset);
        assert!(page.choices.island.plain() && page.choices.args() == ["--new"]);
    }

    #[test]
    fn landfall_summary_follows_the_starting_population() {
        let mut c = Choices::default();
        c.set(Field::Start, starts().iter().position(|s| s.word == "landfall").unwrap());
        assert!(c.line(Field::Start).contains("5,000"));
        c.island.people = Some(14_000.0);
        assert!(c.line(Field::Start).contains("14,000"));
        assert!(!Field::Start.says().contains("5,000"));
        assert!(!c.line(Field::Start).contains("settlers"));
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
        let isle = Field::island();
        let says: Vec<(&str, &str)> = Field::NEW
            .iter()
            .chain(&Field::DISPLAY)
            .chain(&isle)
            .map(|f| (f.label(), f.says()))
            .chain([("Command", COMMAND_SAYS), ("Saved games", GO_ON_SAYS), ("Reset", RESET_SAYS), ("Area", AREA_SAYS), ("Density", DENSITY_SAYS), ("Planet", PLANET_SAYS), ("Make planet", MAKE_SAYS), ("On the globe", globe::GLOBE_SAYS)])
            .collect();
        // each of the island's settings is a term of the glossary, its label the term's name or another spelling of it
        let g = crate::words::glossary();
        assert_eq!(Field::island().iter().filter(|f| matches!(f, Field::Isle(_))).count(), SETTINGS.len());
        for (i, p) in ON_PAGE.iter().enumerate() {
            assert!(g.get(p.term).is_some(), "{}: no term {}", p.label, p.term);
            assert_eq!(g.key_of(p.label), Some(p.term), "{}", p.label);
            assert!(SETTINGS[i].term.is_empty() || SETTINGS[i].term == p.term || p.term == "population", "{}", p.label);
            // every step inside the setting's range, the usual island's among them
            for landfall in [false, true] {
                let (least, most) = range_of(i, landfall);
                let steps = steps_of(i, landfall);
                assert!(steps.iter().all(|v| (least..=most).contains(v)) && steps.windows(2).all(|w| w[0] < w[1]), "{}", p.label);
                assert!(steps.contains(&default_of(i, landfall)), "{}", p.label);
                assert_eq!((steps[0], *steps.last().unwrap()), (least, most), "{}: the steps reach both ends of the range", p.label);
            }
            assert_eq!(crate::words::label_fault(&setting_words(i, SETTINGS[i].most)), None);
        }
        assert_eq!(saves::island_words(&Island::parse("ore=2,woods=0.5,people=270000").unwrap()), ["ore \u{00d7}2", "woodland \u{00d7}0.5", "population 270,000"]);
        assert_eq!(saves::sentence(isostate_core::save::EARLIER_LAND), "Made by an earlier version on a land this version no longer makes.");
        for (name, text) in says {
            assert_eq!(crate::words::label_fault(name), None);
            let s = crate::words::sentences(text);
            assert!((1..=3).contains(&s.len()), "{name}: {} sentences", s.len());
            for sen in &s {
                assert!(sen.split_whitespace().count() <= 18 && sen.ends_with('.') && !sen.contains([':', ';', '(', ')']), "{name}: {sen}");
            }
            assert!(crate::words::kept_out_in(text).is_empty(), "{name}: {:?}", crate::words::kept_out_in(text));
        }
        // the globe's knobs: every step inside the knob's range, the planet's own among them, and their labels and values short
        for (k, on) in GLOBE_ON_PAGE.iter().enumerate() {
            let n = knob(k);
            assert!(on.steps.iter().all(|v| (n.low..=n.high).contains(v)) && on.steps.windows(2).all(|w| w[0] < w[1]), "{}", n.key);
            assert!(on.steps.contains(&n.default), "{}", n.key);
            assert_eq!(crate::words::label_fault(n.name), None);
            assert_eq!(crate::words::label_fault(&knob_words(k, n.high)), None);
        }
        assert_eq!(ago(1_000, 1_000 + 7_300), "2 h ago");
        assert_eq!(ago(0, 3 * 86_400 + 5), "3 days ago");
    }

    #[test]
    fn a_piece_of_a_globe_and_its_knobs_are_a_command_line() {
        // The globe is the one world, implicit on the command line.
        let mut c = Choices::default();
        assert_eq!(c.args().join(" "), "--new");
        // the island's coal stands aside, the knobs come in
        assert!(Field::Knob(0).shown(&c) && !Field::Isle(0).shown(&c) && Field::Isle(1).shown(&c));
        c.step(Field::Knob(1), 1);
        c.step(Field::Knob(2), -1);
        let args = c.args();
        assert_eq!(args.join(" "), "--new --island land=0.4,warmth=-3");
        let a = crate::parse(&args).unwrap();
        assert!(a.island.on_globe() && a.island.knobs.get("land") == Some(&0.4));
        assert_eq!((c.value(Field::Knob(1)).as_str(), c.value(Field::Knob(2)).as_str()), ("40%", "-3 \u{00b0}C"));
        // a typed number is brought inside the knob's range
        assert!(c.type_in(Field::Knob(0), "5000").unwrap().is_some());
        assert_eq!(c.knob_value(0), 1500.0);
        // kept and read back; Reset keeps the globe and puts its knobs back
        assert_eq!(Choices::from_text(&c.to_text()).island_said(), c.island_said());
        let mut page = Page { screen: Screen::Planet, ..page_of(c.clone(), vec![]) };
        act(&mut page, Press::Reset);
        assert_eq!(page.choices.args().join(" "), "--new");
        assert!(page.order().contains(&Focus::Field(Field::Knob(0))));
        page.show(Screen::Settings);
        assert!(page.order().contains(&Focus::Field(Field::Season)));
        assert!(!page.order().contains(&Focus::Field(Field::Knob(0))));
    }

    /// 0.3.1: a setting turned asks for no planet; Make planet asks for the planet as it stands,
    /// and a region moved on it needs no second press, where another planet does. The region's
    /// place goes on the command line, which the game's reader takes, and is kept with the page's
    /// choices.
    #[test]
    fn a_planet_is_made_only_when_asked_and_the_region_goes_where_clicked() {
        let mut page = Page { screen: Screen::Planet, ..page_of(Choices { seed: 9_999, ..Choices::default() }, vec![]) };
        assert!(island_map::waits(&page.map_ask()), "planet 9999 is kept somewhere");
        assert!(!preview_hint(&page.map_ask().island).contains("Region at"));
        page.choices.step(Field::Knob(1), 1);
        assert!(!page.map_ask().make && page.unmade() && page.order().contains(&Focus::Make));
        act(&mut page, Press::Make);
        assert!(page.map_ask().make && !page.unmade() && !page.order().contains(&Focus::Make));
        // the region moved on the same planet: still asked for
        page.choices.put_region(20.0, -30.0);
        assert!(page.map_ask().make);
        assert_eq!((page.map_ask().island.lat, page.map_ask().island.lon), (Some(20.0), Some(-30.0)));
        assert_eq!(preview_hint(&page.map_ask().island), "Region at 20\u{00b0} N, 30\u{00b0} W. Use Make planet to preview it.");
        // another planet: asked for again
        page.choices.step(Field::Seed, -1);
        assert!(!page.map_ask().make && page.unmade());
        // the place on the command line, read by the game's own reader, and kept
        let args = page.choices.args();
        assert!(args.join(" ").ends_with("--island land=0.4,lat=20,lon=-30"), "{}", args.join(" "));
        let a = crate::parse(&args).unwrap();
        assert_eq!((a.island.lat, a.island.lon), (Some(20.0), Some(-30.0)));
        assert_eq!(Choices::from_text(&page.choices.to_text()).island_said(), page.choices.island_said());
        // a click on the planet at the map's right puts the region under it; one on the region does not
        let (la, lo) = island_map::place_at(island_map::MAP_W as f32 - 86.0, 43.0).unwrap();
        assert!(la.abs() < 2.0 && lo.abs() < 2.0, "{la}, {lo}");
        assert!(island_map::place_at(50.0, 50.0).is_none());
        // the views' chips, and Reset puts the region back where the game puts it
        act(&mut page, Press::View(1));
        assert_eq!(page.map_ask().view, island_map::PlanetView::Climate);
        act(&mut page, Press::Reset);
        assert!(page.choices.island_said().lat.is_none() && page.choices.args() == ["--new", "--seed", "9998"]);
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
    fn typed_planet_settings_match_the_units_on_the_page() {
        let mut c = Choices::default();
        for (key, input, expected) in [
            ("warmth", "-6", -6.0),
            ("warmth", "\u{2212}12.5", -12.5),
            ("warmth", "+3", 3.0),
            ("land", "40", 0.4),
            ("land", "40%", 0.4),
            ("land", "0.4", 0.4),
            ("land", "32.5%", 0.325),
        ] {
            let k = GLOBE_ON_PAGE.iter().position(|n| n.key == key).unwrap();
            let field = Field::Knob(k);
            let mut typed = String::new();
            type_number(field, &mut typed, input);
            assert_eq!(c.type_in(field, &typed), Ok(None), "{input}");
            assert_eq!(c.knob_value(k), expected);
            assert_eq!(crate::parse(&c.args()).unwrap().island.knobs[key], expected);
            c.type_in(field, &c.value(field)).unwrap();
            assert_eq!(c.knob_value(k), expected);
        }
        let warmth = Field::Knob(2);
        let before = c.clone();
        assert!(c.type_in(warmth, "-").is_err());
        assert_eq!(c, before);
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
        // the people of 1750, typed as the page writes them, and past their top
        let people = SETTINGS.iter().position(|s| s.name == "people").unwrap();
        c.type_in(Field::Isle(people), "200,000").unwrap();
        assert_eq!(c.island_value(people), 200_000.0);
        assert!(c.type_in(Field::Isle(people), "9999999").unwrap().is_some());
        assert_eq!(c.island_value(people), range_of(people, false).1);
        // the usual value is said as no setting at all
        c.type_in(Field::Isle(people), &default_of(people, false).to_string()).unwrap();
        assert_eq!(c.island_said().get(people), None);
        // no number
        assert!(c.type_in(Field::Seed, "abc").is_err());
        assert!(Choices::typed(Field::Seed) && !Choices::typed(Field::Size));
    }

    #[test]
    fn a_new_island_in_a_saved_games_place_is_asked_about_first() {
        let saved = |seed: u64| Listed { has_orders: false, path: PathBuf::from("x.json"), seed, year: 1790, month: 2, to: 2050, refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: format!("Planet {seed}"), anew: None, planet: None, people: 0, picture: None, copy: false };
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
        let saved = Listed { has_orders: true, path: PathBuf::from("island-7.json"), seed: 7, year: 1790, month: 2, to: 2050, refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Planet 7".into(), anew: None, planet: None, people: 0, picture: None, copy: false };
        let mut page = page_of(Choices { seed: 7, ..Choices::default() }, vec![saved]);
        let backed_up = page.clash_words(0);
        page.saves[0].has_orders = false;
        let not = page.clash_words(0);
        page.choices.put_region(-5.2, 3.0);
        let texts = [
            READY_HINT.to_string(),
            backed_up.split("\n\n").nth(1).unwrap().to_string(),
            not.split("\n\n").nth(1).unwrap().to_string(),
            preview_hint(&page.map_ask().island),
        ];
        for text in texts {
            assert_eq!(crate::words::kept_out_in(&text), Vec::<&str>::new(), "{text}");
            for sentence in crate::words::sentences(&text) {
                assert!(sentence.split_whitespace().count() <= 12, "{sentence}");
            }
        }
        assert!(backed_up.contains("island-7.previous.json"), "{backed_up}");
    }

    /// The row of ready-made planets (Lexi, 16 December 2026): a press puts the page on the planet
    /// as a release carries it and lights it, whatever was chosen before; its command line names its
    /// number and knobs and is read back to the land the release carries; a second press begins it;
    /// and New Planet puts the page on a number of its own, none of the row's, with the planet's
    /// settings opened. On main's New Game screen since 18 December 2026, its row first.
    #[test]
    fn a_ready_planet_is_chosen_and_begun_from_its_row() {
        let ready = &crate::carried::READY;
        let mut page = page_of(Choices::default(), vec![]);
        page.choices.island.people = Some(200_000.0);
        assert!(page.choices.ready().is_none());
        for (i, r) in ready.iter().enumerate() {
            page.choices.island.knobs.insert("warmth".into(), 5.0);
            act(&mut page, Press::Ready(i));
            assert!(page.choices.ready() == Some(i) && page.go.is_none(), "{}", r.name);
            // (the people's settings are kept: they are no part of the planet)
            assert_eq!(page.choices.island.people, Some(200_000.0));
            let a = crate::parse(&page.choices.args()).unwrap();
            let mut p = isostate_core::params::Rules::Game.params();
            a.island.set(&mut p).unwrap();
            assert_eq!((a.seed, p.land.globe), (r.seed, crate::carried::land_of(r.knobs).unwrap()), "{}", r.name);
            // (a press of another chip between two of this one's is no double click)
            page.ready_at = None;
        }
        act(&mut page, Press::Ready(0));
        assert!(page.go.is_none());
        act(&mut page, Press::Ready(0));
        assert_eq!(page.go, Some(page.choices.args()));
        let mut page = page_of(Choices::default(), vec![]);
        act(&mut page, Press::Ready(2));
        act(&mut page, Press::NewPlanet);
        assert!(page.screen == Screen::Planet && page.choices.ready().is_none());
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
        app.insert_resource(page).insert_resource(PageSize((1600, 900))).init_resource::<MapState>().add_systems(Startup, setup);
        app.update();
        let world = app.world_mut();
        let shade = world.query_filtered::<&GlobalZIndex, With<ConfirmCard>>().single(world).unwrap().0;
        let card = world.query_filtered::<&GlobalZIndex, With<ConfirmFace>>().single(world).unwrap().0;
        assert!(card > shade, "the card stands at {card}, under its shade at {shade}");
    }

    #[test]
    fn both_planet_routes_review_the_world_before_starting() {
        let mut page = page_of(Choices::default(), vec![]);
        page.show(Screen::Home);
        assert_eq!(page.focus, Focus::Start);
        for item in [Focus::Continue, Focus::Load] {
            assert!(!page.order().contains(&item));
            act(&mut page, Press::Menu(item));
            assert_eq!(page.screen, Screen::Home);
            assert!(page.go.is_none());
        }
        act(&mut page, Press::Menu(Focus::Start));
        assert_eq!((page.screen, page.choices.seed), (Screen::NewGame, SEED));
        assert!(page.order().contains(&Focus::PlanetSettings));
        assert!(!page.order().contains(&Focus::Globe));
        act(&mut page, Press::Menu(Focus::PlanetSettings));
        assert_eq!((page.screen, page.choices.seed), (Screen::Planet, SEED));
        assert!(page.order().contains(&Focus::Globe));
        assert!(page.go.is_none());
        act(&mut page, Press::Menu(Focus::Back));
        act(&mut page, Press::Menu(Focus::Generate));
        assert_ne!(page.choices.seed, SEED);
        assert_eq!(page.screen, Screen::Planet);
        assert!(page.go.is_none());
        act(&mut page, Press::Begin);
        assert_eq!(page.go, Some(page.choices.args()));
        for old in ["settlers:off", "ideas-by-sea:off", "experimental"] {
            assert!(wanted(&line(&format!("--page-shot p.png,{old}")), &[]).is_err());
        }
    }

    /// Go on for a saved game whose planet is not stored yet holds on the page while the planet is
    /// made (`go`, `save_waits`), and Escape lets it go; a game whose planet is stored, or one
    /// not on a piece of a globe, starts at once. (Planet 4,000,000,007 is stored nowhere.)
    #[test]
    fn go_on_waits_for_a_saved_games_planet_not_stored_yet() {
        let globe = isostate_core::params::default_params().land.globe;
        let listed = |planet| Listed { has_orders: false, path: PathBuf::from("x.json"), seed: 7, year: 1750, month: 4, to: 2050, refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Planet 7".into(), anew: Some("0.4.2".into()), planet, people: 0, picture: None, copy: false };
        let unmade = listed(Some((4_000_000_007, globe.clone())));
        assert!(unmade.unmade() && !listed(None).unmade());
        let mut page = page_of(Choices::default(), vec![unmade, listed(None)]);
        page.show(Screen::Home);
        assert_eq!(page.focus, Focus::Continue);
        act(&mut page, Press::Menu(Focus::Continue));
        assert_eq!(page.go, Some(page.args()));
        assert_eq!(save_waits(&page).map(|(seed, _)| seed), Some(4_000_000_007));
        assert!(holding(&page) && !begin_waits(&page));
        let mut app = App::new();
        app.insert_resource(page).add_systems(Update, (pointer, presses).chain());
        app.world_mut().spawn((Interaction::Hovered, Focusable(Focus::Begin)));
        app.world_mut().spawn((Interaction::Pressed, Press::GoOn(1)));
        app.update();
        let mut page = app.world_mut().remove_resource::<Page>().unwrap();
        assert_eq!(page.focus, Focus::Save(0));
        assert!(holding(&page));
        page.go = None;
        act(&mut page, Press::GoOn(1));
        assert!(page.go.is_some() && save_waits(&page).is_none() && !holding(&page));
    }
}
