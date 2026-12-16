//! The start page (her note of 26 November 2026: "it needs a start page, to
//! go alongside what you usually use command like arguments for"). A start
//! with nothing on the command line opens a page of choices: the saved games
//! to go on with, a new island, and a few more things folded away. Every
//! choice on it is an argument. The page turns them into a command line,
//! shows that line at its foot, and runs exactly it: it starts the program
//! again with those arguments and closes, as New game on the opening card
//! does (`saves::new_game_args`). So the page cannot make a game the
//! arguments could not, and the arguments' own path is not touched.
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
use crate::saves::{self, Listed, Place};
use crate::ui::{self, BTN, INK, MUTED, RULE};
use crate::UiFont;

// the planet's own view opened in the page's window (On the globe)
mod globe;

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

/// `--page-shot PATH[,more][,family][,begin]`: a picture of the page, with More
/// open, with the family game chosen, and then Begin pressed, the game it
/// starts taking a picture of its opening view beside the page's
/// (`PATH` with `-island` before its extension).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PictureAsk {
    pub path: String,
    pub more: bool,
    pub family: bool,
    pub begin: bool,
    /// a name whose tooltip is opened and locked for the picture (`tip:Land`)
    pub tip: Option<String>,
    /// the card that asks which planet when Begin is pressed with none chosen (`which`; Lexi 143)
    pub which: bool,
    /// the start chosen, by the core's word (`start:landfall`)
    pub start: Option<String>,
    /// Landfall's settlers and ideas by sea chosen off (`settlers:off`, `ideas-by-sea:off`)
    pub no_settlers: bool,
    pub no_ideas: bool,
    /// the experimental rules chosen (`experimental`)
    pub experimental: bool,
    /// the island's settings unfolded (`island`), and each one chosen
    /// (`island:rain=450`, once a setting), the picture waiting for the whole
    /// island's map
    pub island: bool,
    pub sets: Island,
    /// with the island's number (`seed:N`)
    pub seed: Option<u64>,
    /// time the page's frames (`time`): 8 s of frames as fast as they come,
    /// the hills stepped up and down every 0.5 s while the settings are open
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
                        "more" => pic.more = true,
                        "family" => pic.family = true,
                        "begin" => pic.begin = true,
                        "which" => pic.which = true,
                        "settlers:off" => pic.no_settlers = true,
                        "ideas-by-sea:off" => pic.no_ideas = true,
                        "experimental" => pic.experimental = true,
                        "island" => pic.island = true,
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
                        w => return Err(format!("--page-shot: {w} is not a word it takes: more, family, begin, which, settlers:off, ideas-by-sea:off, experimental, island, island:NAME=VALUE, seed:N, ready:N, time, still, slow, make, view:NAME, globe, globe-pick, tip:NAME, goon or start:WORD ({})", isostate_core::landfall::STARTS.join(", "))),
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
/// The island a game is on when nobody says (`--seed`), and its families.
pub const SEED: u64 = 7;
pub const FAMILIES: usize = 6;
pub const SIZE: (u32, u32) = (1600, 1000);
/// Typing a planet number, stepping it and reading it back all take the same range.
pub const MOST_SEED: u64 = u32::MAX as u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sandbox,
    Family,
}

/// Every choice on the page, as the command line has it.
#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    pub kind: Kind,
    /// which of `starts()`
    pub start: usize,
    pub seed: u64,
    pub families: usize,
    pub to: i64,
    pub advance: usize,
    pub old_land: bool,
    /// Landfall's settlers by ship and ideas by sea (docs/rules/landfall.md,
    /// "The start's switches"): on as the start has them, offered under
    /// Landfall alone, and said on the command line only when off
    pub settlers: bool,
    pub ideas: bool,
    /// the experimental rules (docs/designs/experimental.md): the newest
    /// systems, not yet the game's; off as the page comes, said on the
    /// command line only when on
    pub experimental: bool,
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
        Choices { kind: Kind::Sandbox, start: 0, seed: SEED, families: FAMILIES, to: isostate_core::save::LATEST_YEAR, advance: 0, old_land: false, settlers: true, ideas: true, experimental: false, season: 0, relief: 0, size: SIZE, view: None, island: Island::default() }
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
pub const ON_PAGE: [OnPage; 11] = [
    OnPage { label: "Hills", term: "hills", steps: &[500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1150.0, 1300.0, 1450.0, 1600.0] },
    OnPage { label: "Rain", term: "rain", steps: &[450.0, 600.0, 750.0, 900.0, 1050.0, 1200.0, 1350.0, 1500.0, 1650.0, 1800.0] },
    OnPage { label: "Meanders", term: "meander", steps: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0] },
    OnPage { label: "Lakes", term: "lake", steps: &[0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0] },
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
/// a globe (docs/rules/land.md, "Stage 5b: a piece of a globe"): its key, the
/// group it is laid in, and the values its steps go through, each inside the
/// knob's range (a test says so). They stand in the place of the island's
/// hills, rain, meanders and lakes, which do nothing on the globe; the globe's
/// coal stands in the island's. The globe's other knobs are said by name in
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

/// The World row's chip that is lit: 0, a piece of a globe, which the land is
/// as it comes (stage 5c2), or 1, the island maker's island (`globe=0`).
fn world_chip(island: &Island) -> usize {
    !island.on_globe() as usize
}

/// Whether the island's setting `i` stands aside on a piece of a globe: the
/// land's, which the planet makes, and the coal, which the globe's coal is.
fn globe_hides(i: usize) -> bool {
    SETTINGS[i].part == Part::Land || SETTINGS[i].name == "coal"
}

/// One choice, as a row of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Kind,
    Start,
    Abroad,
    /// the game's rules or the experimental rules (docs/designs/experimental.md)
    Rules,
    Seed,
    Families,
    To,
    Advance,
    Land,
    Season,
    Size,
    View,
    /// how many times taller the hills are drawn (`newland::relief`)
    Relief,
    /// one of the island's settings, by its place in `SETTINGS`
    Isle(usize),
    /// the land an island of its own or a piece of a globe
    Ground,
    /// one of the globe's knobs, by its place in `GLOBE_ON_PAGE`
    Knob(usize),
    /// the rivers as the core meanders them or as the planet ran them (`Island::true_rivers`)
    Rivers,
}

impl Field {
    /// The new island's rows, and More's. Abroad shows under Landfall alone (`shown`).
    pub const NEW: [Field; 8] = [Field::Kind, Field::Start, Field::Abroad, Field::Rules, Field::Seed, Field::Families, Field::To, Field::Advance];
    pub const MORE: [Field; 5] = [Field::Land, Field::Season, Field::Relief, Field::Size, Field::View];

    /// The island's settings' rows, in the order of their groups: the land's
    /// head is the choice of an island or a piece of a globe, and each group
    /// holds the globe's knobs and the island's settings (`shown` says which).
    pub fn island() -> Vec<Field> {
        let mut v = Vec::new();
        for (part, _) in GROUPS {
            if part == Part::Land {
                v.push(Field::Ground);
            }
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
            Field::Ground | Field::Rivers => Some(Part::Land),
            Field::Knob(k) => Some(GLOBE_ON_PAGE[k].part),
            Field::Isle(i) => Some(SETTINGS[i].part),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Field::Isle(i) => ON_PAGE[i.min(ON_PAGE.len() - 1)].label,
            Field::Ground => "World",
            Field::Knob(k) => knob(k).name,
            Field::Rivers => "Rivers",
            Field::Kind => "Play",
            Field::Start => "Start",
            Field::Abroad => "Abroad",
            Field::Rules => "Rules",
            Field::Seed => "Planet",
            Field::Families => "Families",
            Field::To => "Last year",
            Field::Advance => "Opens in",
            Field::Land => "Land",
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
            Field::Kind => "In Sandbox you can watch the region grow and edit it. In a family game you control one family. Both modes save automatically.",
            Field::Start => "Settled begins with farms and towns across the region. Landfall begins with one harbour town. Planet settings control the starting population.",
            Field::Abroad => "Choose whether settlers and technology can arrive by sea. Higher income per head attracts settlers. Ports can learn technology from towns overseas.",
            Field::Rules => "Experimental rules let you try changes still under test. Each saved game uses the rules you chose at the start.",
            Field::Seed => "The planet number and its settings determine the landscape. Use Planet settings to choose a region on the map.",
            Field::Families => "The great families hold land and firms across the region. In the family game you play one of them.",
            Field::To => "The game ends after this year. Resuming a saved game preserves its original end year.",
            Field::Advance => "The region develops from 1750 until you take control in January of the selected year. Family games starting after 1751 have separate trial saves.",
            Field::Land => "The new land has rivers that run downhill, lakes and relief every 500 m. The old island is the land of every game before 19 November 2026.",
            Field::Season => "Clock changes the landscape with the seasons. Choose a season to show it all year. This affects the view only.",
            Field::Relief => "How many times taller the hills are drawn. The game draws them three times their height already. The simulation and every number shown keep the true heights.",
            Field::Size => "The size of the game's window, in pixels. The window can be made larger once the game is open.",
            Field::View => "The map view the game opens on. M steps through the views in the game.",
            // (a setting's tooltip is its term's, from the glossary: `setting_tip`)
            Field::Isle(i) => crate::words::glossary().get(ON_PAGE[i.min(ON_PAGE.len() - 1)].term).map_or("", |t| t.says.as_str()),
            Field::Ground => "A piece of a globe is cut from a whole planet, made from the same number. The first time, a planet takes a minute or more to make. An island is made on its own, from the settings below.",
            Field::Knob(k) => GLOBE_ON_PAGE[k].says,
            Field::Rivers => "Choose Add bends for more curves in local rivers. Original keeps the river courses from the planet map.",
        }
    }

    /// Whether its options are laid side by side (else it steps, with - and +).
    pub fn laid_out(self) -> bool {
        matches!(self, Field::Kind | Field::Start | Field::Abroad | Field::Rules | Field::Land | Field::Season | Field::Relief | Field::Ground | Field::Rivers)
    }

    /// Whether its row is on the page with these choices: Landfall's two
    /// switches only when Landfall is chosen (on the settled island both are
    /// off, and the page offers nothing to change there).
    /// The island's settings: the land's and the riches' act on the new land
    /// alone, and the market towns are the settled island's (landfall has one).
    pub fn shown(self, c: &Choices) -> bool {
        match self {
            Field::Abroad => c.landfall(),
            // (one land since 0.3.0, a piece of a globe: the two rows that chose another are not shown)
            Field::Ground | Field::Land => false,
            Field::Knob(_) | Field::Rivers => !c.old_land && c.island.on_globe(),
            Field::Isle(i) => match SETTINGS[i].part {
                Part::People if SETTINGS[i].name == "towns" => !c.landfall() && !c.old_land,
                Part::People => true,
                _ => !c.old_land && !(c.island.on_globe() && globe_hides(i)),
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

    /// Which of a field's chips are lit: the one chosen, or for chips that
    /// are each on or off (`Field::toggles`), every one that is on.
    pub fn lit(&self, f: Field) -> Vec<bool> {
        match f {
            Field::Abroad => vec![self.settlers, self.ideas],
            _ => {
                let (names, at) = self.options(f);
                (0..names.len()).map(|i| i == at).collect()
            }
        }
    }

    /// The names of a laid-out field's options, and which is chosen.
    pub fn options(&self, f: Field) -> (Vec<String>, usize) {
        match f {
            Field::Kind => (vec!["Sandbox".into(), "Family game".into()], (self.kind == Kind::Family) as usize),
            Field::Start => (starts().iter().map(|s| s.name.to_string()).collect(), self.start),
            // (each chip on or off: `lit`)
            Field::Abroad => (vec!["Settlers".into(), "Technology".into()], 0),
            Field::Rules => (vec!["Game".into(), "Experimental".into()], self.experimental as usize),
            Field::Land => (vec!["New land".into(), "Old island".into()], self.old_land as usize),
            Field::Season => (SEASONS.iter().map(|s| s.0.to_string()).collect(), self.season),
            Field::Relief => (RELIEFS.iter().map(|s| s.0.to_string()).collect(), self.relief),
            // (the globe first, and chosen as the page comes: stage 5c2)
            Field::Ground => (vec!["Piece of a globe".into(), "Island".into()], world_chip(&self.island)),
            Field::Rivers => (vec!["Add bends".into(), "Original".into()], (self.island.true_rivers == Some(true)) as usize),
            _ => (vec![self.value(f)], 0),
        }
    }

    /// What a stepped field shows.
    pub fn value(&self, f: Field) -> String {
        match f {
            Field::Seed => self.seed.to_string(),
            Field::Families => self.families.to_string(),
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
        if self.island.on_globe() && !self.old_land {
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
        } else if !self.old_land {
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
        MapAsk { seed: self.seed, landfall: self.landfall(), island: self.island_said(), make: false, view: island_map::PlanetView::Height, experimental: self.experimental }
    }

    /// Put the region's middle at `lat`, `lon` (degrees), as a click on the planet does.
    pub fn put_region(&mut self, lat: f64, lon: f64) {
        (self.island.lat, self.island.lon) = (Some(lat), Some(lon));
    }

    /// Choose a laid-out field's option `i`.
    pub fn set(&mut self, f: Field, i: usize) {
        match f {
            Field::Kind => self.kind = if i == 1 { Kind::Family } else { Kind::Sandbox },
            Field::Start => {
                let was = self.start;
                self.start = i.min(starts().len().saturating_sub(1));
                // the people are each start's own: another start begins with its own
                if self.start != was {
                    self.island.people = None;
                }
            }
            // a chip turned the other way
            Field::Rules => self.experimental = i == 1,
            Field::Abroad if i == 0 => self.settlers = !self.settlers,
            Field::Abroad => self.ideas = !self.ideas,
            // (one land: the two rows that chose another are not shown, and their chips choose nothing)
            Field::Land | Field::Ground => {}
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
            Field::Families => self.families = (self.families as i64 + by as i64).clamp(1, isostate_core::save::MAX_FAMILIES as i64) as usize,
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
            // round the four: both on, no settlers, no technology, neither
            Field::Abroad => {
                const ROUND: [(bool, bool); 4] = [(true, true), (false, true), (true, false), (false, false)];
                let at = ROUND.iter().position(|&x| x == (self.settlers, self.ideas)).unwrap_or(0) as i64;
                (self.settlers, self.ideas) = ROUND[(at + by as i64).rem_euclid(4) as usize];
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
        matches!(f, Field::Seed | Field::Families | Field::To | Field::Advance | Field::Isle(_) | Field::Knob(_))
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
            Field::Families => {
                let n = v.round().clamp(1.0, isostate_core::save::MAX_FAMILIES as f64);
                fit(n, v, n.to_string());
                self.families = n as usize;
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
            Field::Kind => match self.kind {
                Kind::Sandbox => "Watch the region grow or edit it as you play.".into(),
                Kind::Family => "Manage the land and firms of one family.".into(),
            },
            Field::Start if self.landfall() => {
                let people = self.island_said().people.unwrap_or(isostate_core::island::LANDFALL_PEOPLE.0);
                format!("One harbour town with {} people.", ui::thousands(people as f32))
            }
            Field::Start => starts().get(self.start).map_or(String::new(), |s| s.line.to_string()),
            Field::Abroad => match (self.settlers, self.ideas) {
                (true, true) => "Settlers and technology can arrive by sea.".into(),
                (false, true) => "Only technology can arrive by sea.".into(),
                (true, false) => "Only settlers can arrive by sea.".into(),
                (false, false) => "No settlers or technology from abroad.".into(),
            },
            Field::Rules => if self.experimental { format!("{} changes under test. Hover over Rules for details.", isostate_core::experimental::SET.len()) } else { "Game rules.".into() },
            Field::Seed => "Change the number to explore another planet.".into(),
            Field::Families => "Families own land and firms across the region.".into(),
            Field::To => format!("{} from 1750.", crate::clock::count((self.to - 1750 + 1).max(0) as usize, "year")),
            Field::Advance => {
                if self.advance == 0 {
                    "Play begins after the first year.".into()
                } else {
                    let trial = if self.kind == Kind::Family { " Separate trial save." } else { "" };
                    format!("{} before play, {}.{trial}", crate::clock::count(self.advance + 1, "year"), play_words(self.advance + 1))
                }
            }
            Field::Land => if self.old_land { "The island before 19 November 2026.".into() } else { "Every new game's land.".into() },
            Field::Season => if self.season == 0 { "The seasons follow the clock.".into() } else { "Held all year.".into() },
            Field::Relief => if self.relief == 0 { "The hills as the game draws them.".into() } else { "Drawn taller. Numbers stay true.".into() },
            Field::Size => "The game's window, in pixels.".into(),
            Field::View => if self.view.is_none() { "Opens on the plain map.".into() } else { "Opens on this map view. M steps through them.".into() },
            // (a setting's row has no line under it: its tooltip says what it is)
            Field::Isle(_) | Field::Knob(_) => String::new(),
            Field::Ground => if self.island.on_globe() { "Cut from the planet of the same number.".into() } else { "An island of its own.".into() },
            Field::Rivers => if self.island.true_rivers == Some(true) { "Each river on the course the planet's water wore.".into() } else { "The game's own bends laid on the planet's rivers.".into() },
        }
    }

    /// The arguments of the window: what More holds that a game gone on with takes too.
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

    /// The arguments of a new game with these choices: what the page runs, and
    /// shows at its foot. Only what differs from a game's defaults is said.
    pub fn args(&self) -> Vec<String> {
        let mut v = vec![if self.kind == Kind::Family { "--family" } else { "--sandbox" }.to_string(), "--new".to_string()];
        if let Some(a) = starts().get(self.start).and_then(|s| s.arg) {
            v.push(a.to_string());
        }
        // (landfall's own switches, said only when off: on the settled island both are off already)
        if self.landfall() && !self.settlers {
            v.extend(["--settlers".to_string(), "off".to_string()]);
        }
        if self.landfall() && !self.ideas {
            v.extend(["--ideas-by-sea".to_string(), "off".to_string()]);
        }
        if self.experimental {
            v.push("--experimental".to_string());
        }
        if self.seed != SEED {
            v.extend(["--seed".to_string(), self.seed.to_string()]);
        }
        if self.families != FAMILIES {
            v.extend(["--families".to_string(), self.families.to_string()]);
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
            "The start page's last choices. Delete this file to forget them.\nkind: {}\nstart: {start}\nsettlers: {}\nideas_by_sea: {}\nseed: {}\nfamilies: {}\nto: {}\nadvance: {}\nold_land: {}\nseason: {}\nrelief: {}\nsize: {}x{}\nview: {}\nisland: {}\n",
            if self.kind == Kind::Family { "family" } else { "sandbox" },
            if self.settlers { "on" } else { "off" },
            if self.ideas { "on" } else { "off" },
            self.seed,
            self.families,
            self.to,
            self.advance,
            self.old_land,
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
                "kind" => c.kind = if value == "family" { Kind::Family } else { Kind::Sandbox },
                "start" => c.start = starts().iter().position(|s| s.word == value).unwrap_or(0),
                "seed" => c.seed = value.parse().ok().filter(|s| (1..=MOST_SEED).contains(s)).unwrap_or(SEED),
                "families" => c.families = value.parse().ok().filter(|&n| isostate_core::save::families_allowed(n).is_ok()).unwrap_or(FAMILIES),
                "to" => c.to = value.parse().ok().filter(|y| LAST_YEARS.contains(y)).unwrap_or(c.to),
                "advance" => c.advance = value.parse().ok().filter(|a| ADVANCES.contains(a)).unwrap_or(0),
                // (a file kept by 0.2 may say the old island: there is one land now, and it is not read)
                "old_land" => {}
                "settlers" => c.settlers = value != "off",
                "ideas_by_sea" => c.ideas = value != "off",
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

/// How long playing `years` from 1750 takes before the window opens, in
/// words: measured with this build's simulation on island 7 (see the
/// viewer's README, "The start page").
pub fn play_words(years: usize) -> String {
    let secs = play_secs(years);
    if secs < 90.0 {
        format!("about {} s", (secs / 5.0).round().max(1.0) * 5.0)
    } else {
        format!("about {} min", (secs / 60.0).round())
    }
}

/// Seconds to play `years` from 1750 before a game opens. Fitted to
/// `--advance` on island 7 (crates/isostate-viewer/README.md, "The start
/// page"): the years to 1900 are quick, those after slower.
pub fn play_secs(years: usize) -> f32 {
    let early = years.min(150) as f32;
    let late = years.saturating_sub(150) as f32;
    early * EARLY_YEAR + late * LATE_YEAR
}

/// Seconds a year takes to play before the window opens, before 1900 and
/// after: `--advance 149` took 56.3 s and `--advance 249` 147.3 s on island 7
/// (the dev build, 26 November 2026, a machine busy with other builds).
const EARLY_YEAR: f32 = 0.37;
const LATE_YEAR: f32 = 0.9;

// ------------------------------------------------------------------ the page's state

/// What can hold the keyboard's attention, in the order Tab goes through it.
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
    /// the button that unfolds the island's settings, and the one that puts them back
    Island,
    Reset,
    /// Make planet, under the small map while the planet waits for it
    Make,
    /// On the globe, in the planet's settings
    Globe,
    More,
    Copy,
    WhatsNew,
    Backlog,
    /// the showcase island (showcase.rs)
    Showcase,
    Notes,
    Quit,
}

#[derive(Resource)]
pub struct Page {
    pub choices: Choices,
    pub saves: Vec<Listed>,
    pub focus: Focus,
    pub more: bool,
    /// the island's settings unfolded, with their map, in the saved games' place
    /// (More and they are not open together: the window is too short for both)
    pub island: bool,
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
    /// the planet's number and settings as the page opened, while nobody has chosen a planet on it
    /// (Lexi 143: "if User hasn't selected one when pressing Begin make a pop up that makes them
    /// make a choice before the game begins loading"): a number stepped, typed or drawn, a setting
    /// or a region changed, or the planet's settings opened, is a choice; None once one is made,
    /// and for a picture, which begins as it always did
    pub unchosen: Option<(u64, Island)>,
    /// the card that asks which planet, while it asks
    pub asking: bool,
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

    /// Whether a planet has been chosen on the page: Begin asks which while none is (Lexi 143).
    pub fn world_chosen(&self) -> bool {
        self.unchosen.as_ref().is_none_or(|(seed, island)| (*seed, island) != (self.choices.seed, &self.choices.island))
    }

    /// The which-planet card answered: it closes, and whatever planet the page then has is chosen.
    fn answered(&mut self) {
        self.asking = false;
        self.unchosen = None;
    }

    /// Whether the chosen region's planet waits for Make planet: not kept, not in hand, not asked for.
    pub fn unmade(&self) -> bool {
        let ask = self.map_ask();
        !ask.make && island_map::waits(&ask)
    }

    /// Everything the keyboard reaches, in order.
    pub fn order(&self) -> Vec<Focus> {
        let mut v: Vec<Focus> = (0..self.saves.len()).map(Focus::Save).collect();
        v.extend((0..crate::carried::READY.len()).map(Focus::Ready));
        v.push(Focus::NewPlanet);
        v.extend(Field::NEW.iter().filter(|f| f.shown(&self.choices)).map(|&f| Focus::Field(f)));
        v.extend([Focus::Draw, Focus::Begin, Focus::Island]);
        if self.island {
            v.push(Focus::Reset);
            v.extend(Field::island().into_iter().filter(|f| f.shown(&self.choices)).map(Focus::Field));
            if self.unmade() {
                v.push(Focus::Make);
            }
            v.push(Focus::Globe);
        }
        v.push(Focus::More);
        if self.more {
            v.extend(Field::MORE.iter().filter(|f| f.shown(&self.choices)).map(|&f| Focus::Field(f)));
        }
        v.extend([Focus::Copy, Focus::WhatsNew, Focus::Backlog, Focus::Showcase, Focus::Notes, Focus::Quit]);
        v
    }

    /// The saved game a new one with the choices as they stand would take the place of: the same
    /// island and number of families, kept in the same place (a family game begun some years in
    /// is a trial, kept apart).
    pub fn clash(&self) -> Option<usize> {
        let c = &self.choices;
        let place = match c.kind {
            Kind::Family if c.advance > 0 => Place::Trial,
            Kind::Family => Place::Family,
            Kind::Sandbox => Place::Sandbox,
        };
        self.saves.iter().position(|s| s.place == place && s.seed == c.seed && s.families == c.families)
    }

    /// What the page says when it asks.
    pub fn clash_words(&self, i: usize) -> String {
        let Some(s) = self.saves.get(i) else { return String::new() };
        let backup = if s.has_orders {
            let file = saves::previous(&s.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            format!("Its backup is saved as {file}. Open it with --load from the command line.")
        } else {
            "This game has no orders or edits, so it gets no backup.".to_string()
        };
        format!("“{}” \u{00b7} {} \u{00b7} Planet {} \u{00b7} {}\n\nStarting a new game replaces this save in the list. {backup}", s.name, save_date(s), s.seed, family_count(s.families))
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

fn family_count(n: usize) -> String {
    if n == 1 { "1 family".into() } else { format!("{n} families") }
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
    /// asked which planet (Lexi 143): the one the page has, begun
    BeginOn,
    /// asked which planet: another drawn at random, begun
    DrawBegin,
    /// asked which planet: the planet's settings opened, to choose a region on its map
    ChooseWorld,
    /// asked which planet: back to the page, nothing begun
    NotYet,
    Island,
    Reset,
    /// make the planet of the region chosen (a minute)
    Make,
    /// draw the whole planet by height, climate or coal (`island_map::PLANET_VIEWS`)
    View(usize),
    /// open the planet's own view in the page's window (globe.rs)
    Globe,
    More,
    Copy,
    Showcase,
    Notes,
    Quit,
}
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
/// The card that asks which planet (Lexi 143), its card, its words, the planet's button's words and
/// its foot.
#[derive(Component)]
struct WhichCard;
#[derive(Component)]
struct WhichFace;
#[derive(Component)]
struct WhichText;
#[derive(Component)]
struct WhichPlanet;
#[derive(Component)]
struct WhichFoot;
/// The saved games and More, hidden while the island's settings are open.
#[derive(Component)]
struct GoOnColumn;
/// The island's settings' card.
#[derive(Component)]
struct IslandCard;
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
struct MoreCard;
#[derive(Component)]
struct CommandText;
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
/// The word on More's button: More, or Less while it is open.
#[derive(Component)]
struct MoreWord(bool);
/// The parts of the page whose heights decide how tall the list of saved games may be.
#[derive(Component, Clone, Copy, PartialEq)]
enum Fits {
    Page,
    Field,
    Setting,
    Title,
    GoOn,
    Foot,
}

/// The saved games' card is as tall as the window leaves it, under More when
/// More is open, so that the foot stays on the screen and the list scrolls.
/// (A flex layout would do it, if a height shrunk by the flex could be shared
/// out again: in Bevy's it cannot, so the room is worked out here.)
fn fit(page: Res<Page>, cams: Query<&Camera>, parts: Query<(&Fits, &ComputedNode)>, more: Query<&ComputedNode, With<MoreCard>>, mut nodes: Query<(&Fits, &mut Node)>) {
    let Some(view) = cams.iter().find_map(|c| c.logical_viewport_size()) else { return };
    let height = |which: Fits| parts.iter().find(|(f, _)| **f == which).map_or(0.0, |(_, n)| n.size().y * n.inverse_scale_factor);
    // Keep the text at full size in a short window. The foot also names the
    // game, so the taller cards can use the title's space at 720p.
    let short = view.y < 840.0;
    let (pad, gap) = if short { (8.0, 6.0) } else { (20.0, 14.0) };
    let title = !(view.y < 770.0 && (page.island || page.choices.landfall()));
    let mut room = view.y - 2.0 * pad - 2.0 * gap - height(Fits::Foot);
    if title {
        room -= gap + height(Fits::Title);
    }
    if page.more {
        room -= more.iter().map(|n| n.size().y * n.inverse_scale_factor).fold(0.0, f32::max) + 14.0;
    }
    let want = Val::Px(room.max(120.0));
    for (f, mut n) in &mut nodes {
        match f {
            Fits::Page if n.row_gap != Val::Px(gap) => {
                n.padding = UiRect::axes(Val::Px(24.0), Val::Px(pad));
                n.row_gap = Val::Px(gap);
            }
            Fits::Title if (n.display != Display::None) != title => n.display = if title { Display::Flex } else { Display::None },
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
pub const COMMAND_SAYS: &str = "Run this command to start the game or showcase that is lit. Copy puts the new game's command on the clipboard.";
pub const GO_ON_SAYS: &str = "Choose a saved game to resume it. The game replays earlier years to restore your progress. Recreating a missing planet can take a minute or more.";

/// A tooltip behind a name on the page, from its own words, with links to the
/// glossary's terms where its words name them.
/// A name that is itself a term of the glossary (Abroad) does not link to itself.
fn tip(name: &str, says: &str) -> crate::tips::Tip {
    let g = crate::words::glossary();
    crate::tips::Tip::new(name, crate::tips::TipBody { term: name.to_string(), says: g.pieces(says, g.key_of(name)), ..default() })
}

/// The tooltip of Rules: what the experimental rules are, then one row for
/// each system they turn on, its name and a plain line, and a link for each
/// to Wikipedia where it has one (`isostate_core::experimental::SET`).
pub fn rules_tip() -> crate::tips::Tip {
    use crate::words::{Link, plain};
    let g = crate::words::glossary();
    let set = isostate_core::experimental::SET;
    let rows = set.iter().map(|l| (plain(l.label), g.pieces(l.says, None))).collect();
    let links = set.iter().filter(|l| !l.wiki.is_empty()).map(|l| (Link::Wiki(l.wiki.to_string()), l.wiki.to_string())).collect();
    crate::tips::Tip::new("Rules", crate::tips::TipBody { term: "Rules".to_string(), says: g.pieces(Field::Rules.says(), None), rows, links, ..default() })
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
    if picture.as_ref().is_some_and(|p| p.family) {
        choices.kind = Kind::Family;
    }
    if let Some(i) = picture.as_ref().and_then(|p| p.start.as_ref()).and_then(|w| starts().iter().position(|s| &s.word == w)) {
        choices.start = i;
    }
    if let Some(p) = &picture {
        choices.settlers &= !p.no_settlers;
        choices.ideas &= !p.no_ideas;
        choices.experimental |= p.experimental;
        choices.island = choices.island.and(&p.sets);
        if let Some(s) = p.seed {
            choices.seed = s.clamp(1, MOST_SEED);
        }
    }
    let saves = saves::listed_in(&saves::folder());
    let size = asked.size.unwrap_or(choices.size);
    // a planet made on the page is held in hand, so that a region moved on it is laid flat at once
    isostate_core::globeland::hold_planets(true);
    // Enter goes on with the newest saved game, as a plain start did before the page; a
    // picture of a choice made shows the new island's command line
    let chose = picture.as_ref().is_some_and(|p| p.more || p.family || p.start.is_some() || p.no_settlers || p.no_ideas || p.experimental || p.island || p.seed.is_some());
    let focus = if saves.is_empty() || chose { Focus::Begin } else { Focus::Save(0) };
    eprintln!("the start page: {} saved game{} in {}", saves.len(), if saves.len() == 1 { "" } else { "s" }, saves::folder().display());
    let island_open = picture.as_ref().is_some_and(|p| p.island);
    let unchosen = picture.is_none().then(|| (choices.seed, choices.island.clone()));
    let asking = picture.as_ref().is_some_and(|p| p.which);
    let mut page = Page { choices, saves, focus, more: picture.as_ref().is_some_and(|p| p.more) && !island_open, island: island_open, said: None, copying: None, mode: asked.mode.clone(), typing: None, naming: None, go: None, confirm: None, t0, make: None, view: island_map::PlanetView::Height, unchosen, asking, ready_at: None };
    if let Some(p) = &picture {
        if p.make {
            act(&mut page, Press::Make);
        }
        if p.goon && !page.saves.is_empty() {
            act(&mut page, Press::GoOn(0));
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
        .add_systems(Update, (ui::button_colours, ui::row_colours, ui::wheel_lists, ui::scroll_thumbs, (copy_finished, pointer, presses, map_click, draw, draw_ready).chain().run_if(globe::awake), save_titles, draw_island, map_ask, map_take, planet_buttons, fit, news_count, up_after, go).chain());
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
    spawn_page(&mut commands, &font, &page, image);
}

/// The page, laid once; its fields' values are laid again as they change (`draw`).
fn spawn_page(commands: &mut Commands, f: &Handle<Font>, page: &Page, map: Handle<Image>) {
    let now = saves::now();
    commands
        .spawn((
            Node { width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)), row_gap: Val::Px(14.0), ..default() },
            Root,
            Fits::Page,
        ))
        .with_children(|root| {
            // the name of the game
            root.spawn((Node { align_items: AlignItems::Baseline, column_gap: Val::Px(12.0), ..default() }, Fits::Title)).with_children(|t| {
                t.spawn(ui::text(f, "Isolated State", 38.0, INK));
                t.spawn(ui::text(f, &format!("version {}", crate::VERSION), 15.0, INK.with_alpha(0.7)));
            });
            // (each card as tall as what it holds; the saved games scroll when there are more than fit)
            root.spawn(Node { column_gap: Val::Px(18.0), flex_shrink: 1.0, min_height: Val::Px(0.0), align_items: AlignItems::FlexStart, ..default() }).with_children(|row| {
                // the saved games, and under them More, folded away: open, it takes the room the
                // list gives up, and the list scrolls, so that the foot stays in a window 720 high
                row.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0), max_height: Val::Percent(100.0), min_height: Val::Px(0.0), ..default() }, GoOnColumn)).with_children(|col| {
                    go_on_card(col, f, page, now);
                    col.spawn((
                        ui::card(Node { display: Display::None, flex_direction: FlexDirection::Column, width: Val::Px(520.0), padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)), row_gap: Val::Px(0.0), border_radius: BorderRadius::all(Val::Px(16.0)), flex_shrink: 0.0, ..default() }),
                        MoreCard,
                    ))
                    .with_children(|c| {
                        for f2 in Field::MORE {
                            field_row(c, f, f2);
                        }
                    });
                });
                new_card(row, f);
                // the island's settings and their map, unfolded in the saved games' place
                island_card(row, f, map);
            });
            // the foot stands at the bottom of the window
            root.spawn(Node { flex_grow: 1.0, ..default() });
            foot(root, f);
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
    // the card that asks which planet when Begin is pressed with none chosen (Lexi 143), as the one
    // above is laid
    commands
        .spawn((asking_shade(), WhichCard))
        .with_children(|w| {
            w.spawn(asking_face(500.0))
                .insert((GlobalZIndex(31), WhichFace))
                .with_children(|c| {
                    c.spawn(ui::text(f, "Which planet?", 19.0, INK));
                    c.spawn((ui::text(f, "", 14.0, MUTED), WhichText));
                    c.spawn(Node { justify_content: JustifyContent::End, column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                        // (the planet the page has, which Enter begins on, lit as Begin is)
                        for (label, press) in [("Back", Press::NotYet), ("Choose region", Press::ChooseWorld), ("Random planet", Press::DrawBegin), ("", Press::BeginOn)] {
                            let lit = label.is_empty();
                            let mut b = row.spawn((ui_button(), BackgroundColor(if lit { CHOSEN } else { BTN }), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, press));
                            if !lit {
                                b.insert(ui::Hoverable);
                            }
                            b.with_children(|b| {
                                let mut t = b.spawn(ui::text(f, label, 14.0, if lit { Color::WHITE } else { INK }));
                                if lit {
                                    t.insert(WhichPlanet);
                                }
                            });
                        }
                    });
                    c.spawn((ui::text(f, "", 12.0, MUTED), WhichFoot));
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
        ui::card(Node { flex_direction: FlexDirection::Column, width: Val::Px(520.0), padding: UiRect::axes(Val::Px(22.0), Val::Px(18.0)), row_gap: Val::Px(4.0), border_radius: BorderRadius::all(Val::Px(18.0)), min_height: Val::Px(0.0), ..default() }),
        Fits::GoOn,
        RelativeCursorPosition::default(),
    ))
    .with_children(|c| {
        let card = c.target_entity();
        let n = page.saves.len();
        heading(c, f, "Saved games", &match n { 0 => String::new(), 1 => "1 game".to_string(), n => format!("{n} games, newest first") }, Some(GO_ON_SAYS));
        if n == 0 {
            c.spawn(ui::text(f, "No saved games yet.", 15.0, MUTED));
            c.spawn(ui::text(f, "Start a new game. Progress saves automatically.", 15.0, MUTED));
            return;
        }
        ui::scroll_list(c, card, Node { flex_grow: 1.0, flex_shrink: 1.0, ..default() }, Node { flex_grow: 1.0, row_gap: Val::Px(3.0), padding: UiRect::right(Val::Px(ui::THUMB_ROOM)), ..default() }, (), |list| {
            for (i, s) in page.saves.iter().enumerate() {
                save_row(list, f, i, s, now);
            }
        });
        c.spawn((ui::text(f, "Click a name to rename it. Enter saves the name. Escape cancels.", 12.5, MUTED), Node { margin: UiRect::top(Val::Px(6.0)), ..default() }));
    });
}

/// What the row of a saved game whose planet is not stored yet says of it.
pub const FIRST_OPEN: &str = "planet needs generating";

fn save_row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, i: usize, s: &Listed, now: u64) {
    let what = match s.place {
        Place::Sandbox => "Sandbox".to_string(),
        Place::Family => "Family game".to_string(),
        Place::Trial => "Family game, a trial".to_string(),
    };
    // (its island, where its name is not the island's own)
    let island = ui::island_name(s.seed);
    let mut details = if s.name == island { vec![] } else { vec![island] };
    details.extend([save_date(s), family_count(s.families), format!("to {}", s.to)]);
    if s.landfall {
        details.push("Landfall".into());
    }
    details.extend(saves::switch_words(s.switches).into_iter().map(String::from));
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
        row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(1.0), ..default() }).with_children(|l| {
            l.spawn(Node { column_gap: Val::Px(8.0), align_items: AlignItems::Baseline, ..default() }).with_children(|t| {
                // its name: a click there types another in its place, a click elsewhere on the row goes on
                t.spawn((ui::text(f, &s.name, 17.0, INK), Interaction::default(), FocusPolicy::Block, Press::Rename(i), SaveTitle(i)));
                t.spawn(ui::text(f, &what, 15.0, if s.place == Place::Sandbox { CHOSEN } else { INK }));
            });
            l.spawn(ui::text(f, &details.join(" \u{00b7} "), 13.5, MUTED));
        });
        row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: Val::Px(2.0), ..default() }).with_children(|r| {
            r.spawn(ui::text(f, &ago(s.when, now), 13.5, MUTED));
            r.spawn((Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(9.0)), ..default() }, BackgroundColor(if s.refused.is_some() { MUTED } else { CHOSEN }))).with_children(|b| {
                b.spawn(ui::text(f, go_on, 13.5, Color::WHITE));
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

/// Light the ready planet the page is on, or New Planet on a planet of one's own, once a planet is
/// chosen on the page; none before (Lexi 143: Begin then asks which).
fn draw_ready(page: Res<Page>, mut discs: Query<(&ReadyDisc, &mut BackgroundColor)>, mut plus: Query<&mut TextColor, With<PlusSign>>) {
    if !page.is_changed() {
        return;
    }
    let on = page.world_chosen().then(|| page.choices.ready());
    let lit = |d: Option<usize>| on.is_some_and(|r| r == d);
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
                t.spawn(ui::text(f, "Begin", 18.0, Color::WHITE));
            });
            b.spawn(ui::text(f, ENTER_HINT, 13.5, MUTED));
            b.spawn(Node { flex_grow: 1.0, ..default() });
            // the island's settings, folded away until asked for, beside the new island
            b.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Island), Press::Island)).with_children(|m| {
                m.spawn((ui::text(f, "Planet settings", 14.0, INK), MoreWord(true)));
            });
            // More, folded away under the cards: the land, a season held, the window, the map view
            b.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::More), Press::More)).with_children(|m| {
                m.spawn((ui::text(f, "More", 14.0, INK), MoreWord(false)));
            });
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
        ui::card(Node { display: Display::None, flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)), row_gap: Val::Px(6.0), border_radius: BorderRadius::all(Val::Px(18.0)), flex_shrink: 0.0, ..default() }),
        IslandCard,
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
        Field::Ground | Field::Rivers => tip(field.label(), field.says()),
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
                l.spawn((ui::text(f, field.label(), 14.5, MUTED), if field == Field::Rules { rules_tip() } else { tip(field.label(), field.says()) }));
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

fn foot(root: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    root.spawn((ui::card(Node { flex_direction: FlexDirection::Column, width: Val::Px(1078.0), max_width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(22.0), Val::Px(12.0)), row_gap: Val::Px(8.0), border_radius: BorderRadius::all(Val::Px(16.0)), flex_shrink: 0.0, ..default() }), Fits::Foot)).with_children(|c| {
        // the command line that does the same
        c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|row| {
            row.spawn(Node { width: Val::Px(84.0), flex_shrink: 0.0, ..default() }).with_children(|l| {
                l.spawn((ui::text(f, "Command", 14.5, MUTED), tip("Command", COMMAND_SAYS)));
            });
            row.spawn((Node { flex_grow: 1.0, flex_shrink: 1.0, padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }, BackgroundColor(Color::srgb(0.95, 0.93, 0.87)))).with_children(|t| {
                t.spawn((ui::text(f, "", 14.0, INK), CommandText));
            });
            foot_button(row, f, "Copy", Focus::Copy, Press::Copy);
        });
        c.spawn((ui::text(f, "", 13.5, INK), SaidText, Node { display: Display::None, ..default() }));
        c.spawn((Node { height: Val::Px(1.0), ..default() }, BackgroundColor(RULE)));
        c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
            row.spawn((Node { flex_grow: 1.0, ..default() },)).with_children(|v| {
                v.spawn(ui::text(f, &format!("Isolated State {} \u{00b7} commit {}", crate::VERSION, crate::note::COMMIT), 13.5, MUTED));
            });
            // What's new, with its count once the devlog is read
            row.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::WhatsNew), crate::whats_new::OpenWhatsNew)).with_children(|b| {
                b.spawn(ui::text(f, "What's new", 14.0, INK));
                b.spawn((Node { padding: UiRect::axes(Val::Px(7.0), Val::Px(0.0)), border_radius: BorderRadius::all(Val::Px(8.0)), display: Display::None, ..default() }, BackgroundColor(crate::whats_new::NEW_INK), NewCount)).with_children(|n| {
                    n.spawn(ui::text(f, "", 12.5, Color::WHITE));
                });
            });
            row.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Backlog), crate::backlog_seen::OpenBacklog)).with_children(|b| {
                b.spawn(ui::text(f, "Backlog", 14.0, INK));
            });
            // everything the game draws, with no game (showcase.rs; Lexi, 1 December 2026)
            foot_button(row, f, "Showcase island", Focus::Showcase, Press::Showcase);
            foot_button(row, f, "Notes folder", Focus::Notes, Press::Notes);
            foot_button(row, f, "Quit", Focus::Quit, Press::Quit);
        });
    });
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
        if *i == Interaction::Pressed && (page.go.is_none() || matches!(press, Press::Quit)) {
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
    let own = saves::save_name(None, if s.place == Place::Sandbox { "" } else { &s.family }, s.seed);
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
            page.unchosen = None;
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
            page.unchosen = None;
            page.island = true;
            page.more = false;
            page.focus = Focus::NewPlanet;
        }
        Press::Draw => {
            draw_another(page);
            page.focus = Focus::Draw;
        }
        Press::Begin => {
            page.focus = Focus::Begin;
            // no planet chosen on the page: it asks which first (Lexi 143)
            if page.world_chosen() {
                begin(page);
            } else {
                page.asking = true;
            }
        }
        Press::BeginOn => {
            page.answered();
            begin(page);
        }
        Press::DrawBegin => {
            page.answered();
            draw_another(page);
            begin(page);
        }
        Press::ChooseWorld => {
            page.answered();
            page.island = true;
            page.more = false;
            page.focus = Focus::Island;
        }
        Press::NotYet => page.asking = false,
        Press::BeginAnyway => {
            page.confirm = None;
            page.go = Some(page.choices.args());
        }
        Press::KeepIt => page.confirm = None,
        Press::More => {
            page.more = !page.more;
            page.island &= !page.more;
            page.focus = Focus::More;
        }
        Press::Island => {
            // (the planet's settings looked into: the planet the page has is chosen)
            page.unchosen = None;
            page.island = !page.island;
            page.more &= !page.island;
            page.focus = Focus::Island;
        }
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
        Press::Quit => page.go = Some(Vec::new()),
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
/// button; Escape closes More, or quits. A card open over the page (What's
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
    // while the page asks which planet, Enter begins on the one it has and Escape goes back
    if page.asking {
        if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
            act(&mut page, Press::BeginOn);
        } else if keys.just_pressed(KeyCode::Escape) {
            act(&mut page, Press::NotYet);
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
                Focus::More if (by > 0) != page.more => act(&mut page, Press::More),
                Focus::Island if (by > 0) != page.island => act(&mut page, Press::Island),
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
            // a field of the new island, or of More: Enter begins with the choices as they stand
            Focus::Field(_) | Focus::Begin => act(&mut page, Press::Begin),
            Focus::Draw => act(&mut page, Press::Draw),
            Focus::Island => act(&mut page, Press::Island),
            Focus::Reset => act(&mut page, Press::Reset),
            Focus::Make => act(&mut page, Press::Make),
            Focus::Globe => {
                globe_open.write(globe::Open);
            }
            Focus::More => act(&mut page, Press::More),
            Focus::Copy => act(&mut page, Press::Copy),
            Focus::Showcase => act(&mut page, Press::Showcase),
            Focus::Notes => act(&mut page, Press::Notes),
            Focus::Quit => act(&mut page, Press::Quit),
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
        if page.more {
            page.more = false;
            if matches!(page.focus, Focus::Field(f) if Field::MORE.contains(&f)) {
                page.focus = Focus::More;
            }
        } else if page.island {
            page.island = false;
            if matches!(page.focus, Focus::Field(Field::Isle(_) | Field::Knob(_) | Field::Ground | Field::Rivers) | Focus::Reset | Focus::Make | Focus::Globe) {
                page.focus = Focus::Island;
            }
        } else {
            page.go = Some(Vec::new());
        }
    }
}

/// Lay again what changed: every field's options and line, More, the focus's
/// ring and the command line.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    page: Res<Page>,
    font: Res<UiFont>,
    boxes: Query<(Entity, &FieldBox)>,
    mut lines: Query<(&mut Text, &FieldLine), (Without<CommandText>, Without<SaidText>, Without<MoreWord>)>,
    mut command: Query<&mut Text, (With<CommandText>, Without<SaidText>, Without<MoreWord>)>,
    mut more_word: Query<(&mut Text, &MoreWord), Without<SaidText>>,
    mut said: Query<(&mut Text, &mut Node), (With<SaidText>, Without<CommandText>)>,
    mut more: Query<&mut Node, (With<MoreCard>, Without<SaidText>, Without<FieldRow>)>,
    mut rows: Query<(&mut Node, &FieldRow), (Without<SaidText>, Without<MoreCard>)>,
    mut rings: Query<(&Focusable, &mut BorderColor)>,
    mut confirm: Query<&mut Node, (With<ConfirmCard>, Without<SaidText>, Without<MoreCard>, Without<FieldRow>)>,
    mut confirm_text: Query<&mut Text, (With<ConfirmText>, Without<CommandText>, Without<SaidText>, Without<MoreWord>, Without<FieldLine>)>,
    mut which: Query<&mut Node, (With<WhichCard>, Without<ConfirmCard>, Without<SaidText>, Without<MoreCard>, Without<FieldRow>)>,
    mut which_words: Query<(&mut Text, Has<WhichText>, Has<WhichPlanet>), (Or<(With<WhichText>, With<WhichPlanet>, With<WhichFoot>)>, Without<ConfirmText>, Without<CommandText>, Without<SaidText>, Without<MoreWord>, Without<FieldLine>)>,
    mut laid: Local<std::collections::HashMap<Entity, String>>,
) {
    if !page.is_changed() {
        return;
    }
    for mut n in &mut which {
        n.display = if page.asking { Display::Flex } else { Display::None };
    }
    if page.asking {
        let n = page.choices.seed;
        for (mut t, words, planet) in &mut which_words {
            t.0 = if words {
                which_line(n)
            } else if planet {
                format!("Planet {n}")
            } else {
                format!("Enter starts on planet {n}. Escape goes back.")
            };
        }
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
    for mut t in &mut command {
        t.0 = command_line(&program(), &page.args());
    }
    for (mut t, mut n) in &mut said {
        t.0 = page.said.clone().unwrap_or_default();
        n.display = if page.said.is_some() { Display::Flex } else { Display::None };
    }
    for mut n in &mut more {
        n.display = if page.more { Display::Flex } else { Display::None };
    }
    for (mut n, r) in &mut rows {
        let display = if r.0.shown(&page.choices) { Display::Flex } else { Display::None };
        if n.display != display {
            n.display = display;
        }
    }
    // (the island's settings' button says Hide settings while they are open, as More says Less)
    for (mut t, w) in &mut more_word {
        let word = match (w.0, if w.0 { page.island } else { page.more }) {
            (true, true) => "Hide settings",
            (true, false) => "Planet settings",
            (false, true) => "Less",
            (false, false) => "More",
        };
        if t.0 != word {
            t.0 = word.to_string();
        }
    }
    for (fo, mut b) in &mut rings {
        *b = BorderColor::all(if fo.0 == page.focus { FOCUS } else { Color::NONE });
    }
}

/// Show the island's settings in the saved games' place while they are open,
/// and a group's name only while one of its rows is shown.
fn draw_island(page: Res<Page>, mut q: Query<(&mut Node, Option<&GoOnColumn>, Option<&IslandCard>, Option<&GroupHead>), Or<(With<GoOnColumn>, With<IslandCard>, With<GroupHead>)>>) {
    if !page.is_changed() {
        return;
    }
    let shown = |on: bool| if on { Display::Flex } else { Display::None };
    for (mut n, go_on, card, head) in &mut q {
        let display = match (go_on, card, head) {
            (Some(_), _, _) => shown(!page.island),
            (_, Some(_), _) => shown(page.island),
            (_, _, Some(h)) => shown(Field::island().iter().any(|f| f.part() == Some(h.0) && f.shown(&page.choices))),
            _ => continue,
        };
        if n.display != display {
            n.display = display;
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
    if !page.is_changed() || !page.island {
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
    let display = if page.island && page.unmade() { Display::Flex } else { Display::None };
    for mut n in &mut make {
        if n.display != display {
            n.display = display;
        }
    }
}

/// The line of the card that asks which planet, over its three buttons.
fn which_line(n: u64) -> String {
    format!("Begin on planet {n} or a random one, or choose a region.")
}

/// The hint beside Begin.
const ENTER_HINT: &str = "Enter starts what is lit.";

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

/// The program, started again with `args`. A copy started from a game's
/// Start page (`from_game`) is told that it was restarted, so that a game
/// gone on with waits for the one closing to let go of it.
pub fn launch(args: &[String], from_game: bool) -> std::io::Result<std::process::Child> {
    let mut c = std::process::Command::new(std::env::current_exe()?);
    c.args(args);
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
            let mapped = !page.island || (map.turn > 0 && map.shown == Some((map.turn, true)));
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
                if page.island && !still && secs >= every * (t.steps + 1) as f32 {
                    // hills up a step and down again, a new island each time
                    t.steps += 1;
                    let by = if t.steps % 2 == 1 { 1 } else { -1 };
                    page.choices.step(Field::Isle(0), by);
                }
                if secs >= secs_all {
                    t.done = true;
                    let maps: Vec<String> = map.took.iter().map(|(whole, s)| format!("{}{s:.2}", if *whole { "w" } else { "s" })).collect();
                    eprintln!("the start page's frames over {secs_all} s, the settings {}: {}; {} steps; maps on the page after (s sketch, w whole, s): {}", if !page.island { "folded".to_string() } else if still { "open, still".to_string() } else { format!("open, a step every {every} s") }, t.words(), t.steps, maps.join(" "));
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
    c.arg("--start-page").env_remove("ISOSTATE_RESTARTED");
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
        Page { choices, saves, focus: Focus::Begin, more: false, island: false, said: None, copying: None, mode: Mode::Window { from_game: false }, typing: None, naming: None, go: None, confirm: None, t0: std::time::Instant::now(), make: None, view: island_map::PlanetView::Height, unchosen: None, asking: false, ready_at: None }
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
            "--family",
            "--sandbox",
            "--new",
            "--seed 11 --families 4",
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
            Ok(Some(Asked { mode: Mode::Picture(PictureAsk { path: "out/p.png".into(), more: true, family: false, begin: true, which: false, tip: None, start: None, no_settlers: false, no_ideas: false, experimental: false, island: false, sets: Island::default(), seed: None, time: false, still: false, slow: false, make: false, view: None, goon: false, globe: false, globe_pick: false, ready: None }), size: Some((1280, 720)), crop: None }))
        );
        // Go on pressed for the newest saved game, the page waiting for its planet
        assert!(matches!(wanted(&line("--page-shot p.png,goon"), &[]), Ok(Some(Asked { mode: Mode::Picture(PictureAsk { goon: true, .. }), .. }))));
        // the island's settings in a picture: open, each chosen, and timed
        // a part of the picture kept, and none without a picture
        assert_eq!(wanted(&line("--page-shot p.png --crop 400x300"), &[]).map(|a| a.map(|a| a.crop)), Ok(Some(Some(crate::Crop::Middle(400, 300)))));
        assert!(wanted(&line("--start-page --crop 400x300"), &[]).unwrap_err().contains("--page-shot"));
        let Ok(Some(Asked { mode: Mode::Picture(p), .. })) = wanted(&line("--page-shot p.png,island:rain=450,island:lakes=0,seed:11,time"), &[]) else { panic!("a picture") };
        assert!(p.island && p.time && p.seed == Some(11) && p.sets == Island::parse("rain=450,lakes=0").unwrap());
        assert!(wanted(&line("--page-shot p.png,island:rian=450"), &[]).unwrap_err().contains("rian"));
        assert!(wanted(&line("--start-page --family"), &[]).unwrap_err().contains("--family is an option of a game"));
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
            ("as it opens: a new sandbox on island 7", Box::new(|_| {}), "--sandbox --new", |a| a.sandbox && a.new && a.fresh && a.seed == 7 && a.families == 6 && a.to.is_none() && a.advance == 0),
            ("Play: Family game", Box::new(|c| c.set(Field::Kind, 1)), "--family --new", |a| !a.sandbox && a.family && a.fresh),
            ("Start: Settled", Box::new(|c| c.set(Field::Start, 0)), "--sandbox --new", |a| a.sandbox && !a.landfall),
            ("Planet: 8", Box::new(|c| c.step(Field::Seed, 1)), "--sandbox --new --seed 8", |a| a.seed == 8),
            ("Planet: drawn, 412", Box::new(|c| c.seed = 412), "--sandbox --new --seed 412", |a| a.seed == 412),
            ("Families: 5", Box::new(|c| c.step(Field::Families, -1)), "--sandbox --new --families 5", |a| a.families == 5),
            ("Last year: 2025", Box::new(|c| c.step(Field::To, -1)), "--sandbox --new --to 2025", |a| a.to == Some(2025)),
            ("Last year: 1900", Box::new(|c| c.to = 1900), "--sandbox --new --to 1900", |a| a.to == Some(1900)),
            ("Opens in: 1760", Box::new(|c| c.step(Field::Advance, 1)), "--sandbox --new --advance 9", |a| a.advance == 9),
            ("Opens in: 1900, family", Box::new(|c| { c.set(Field::Kind, 1); c.advance = 149; }), "--family --new --advance 149", |a| a.advance == 149 && !a.sandbox),
            // (one land: the chips that chose the old island and the island maker's choose nothing)
            ("Land's and World's second chips", Box::new(|c| { c.set(Field::Land, 1); c.set(Field::Ground, 1); }), "--sandbox --new", |a| a.island.plain() && a.island.on_globe()),
            ("Season: Summer", Box::new(|c| c.set(Field::Season, 2)), "--sandbox --new --season 0.5", |a| a.season == Some(0.5)),
            ("Season: Winter", Box::new(|c| c.set(Field::Season, 4)), "--sandbox --new --season 0", |a| a.season == Some(0.0)),
            ("Relief: 1.5×", Box::new(|c| c.set(Field::Relief, 1)), "--sandbox --new --relief 1.5", |a| a.relief == 1.5),
            ("Relief: 1×, as the game comes", Box::new(|c| { c.set(Field::Relief, 2); c.set(Field::Relief, 0); }), "--sandbox --new", |a| a.relief == 1.0),
            ("Window: 1920 x 1080", Box::new(|c| { c.step(Field::Size, 1); }), "--sandbox --new --size 1920x1080", |a| a.size == (1920, 1080)),
            ("Map view: Rent", Box::new(|c| c.step(Field::View, 1)), "--sandbox --new --overlay rent", |a| a.overlay.as_deref() == Some("rent")),
            ("Start: Landfall", Box::new(|c| c.set(Field::Start, 1)), "--sandbox --new --landfall", |a| a.landfall && a.sandbox && a.fresh),
            ("Start: Landfall, family", Box::new(|c| { c.set(Field::Kind, 1); c.set(Field::Start, 1); }), "--family --new --landfall", |a| a.landfall && !a.sandbox),
            ("Landfall, Abroad: Settlers off", Box::new(|c| { c.set(Field::Start, 1); c.set(Field::Abroad, 0); }), "--sandbox --new --landfall --settlers off", |a| a.landfall && a.switches == isostate_core::save::Switches { settlers: Some(false), ideas_by_sea: None, experimental: false }),
            ("Landfall, Abroad: Technology off", Box::new(|c| { c.set(Field::Start, 1); c.set(Field::Abroad, 1); }), "--sandbox --new --landfall --ideas-by-sea off", |a| a.landfall && a.switches == isostate_core::save::Switches { settlers: None, ideas_by_sea: Some(false), experimental: false }),
            ("Landfall alone, family", Box::new(|c| { c.set(Field::Kind, 1); c.set(Field::Start, 1); c.step(Field::Abroad, -1); }), "--family --new --landfall --settlers off --ideas-by-sea off", |a| a.landfall && !a.sandbox && a.switches == isostate_core::save::Switches { settlers: Some(false), ideas_by_sea: Some(false), experimental: false }),
            ("Rules: Experimental", Box::new(|c| c.set(Field::Rules, 1)), "--sandbox --new --experimental", |a| !a.landfall && a.switches == isostate_core::save::Switches { experimental: true, ..Default::default() }),
            ("Landfall, Settlers off and on again", Box::new(|c| { c.set(Field::Start, 1); c.set(Field::Abroad, 0); c.set(Field::Abroad, 0); }), "--sandbox --new --landfall", |a| a.landfall && a.switches.plain()),
            // (the settled island has neither: a choice left off under Landfall says nothing there)
            ("Settled after Landfall alone", Box::new(|c| { c.set(Field::Start, 1); c.set(Field::Abroad, 0); c.set(Field::Abroad, 1); c.set(Field::Start, 0); }), "--sandbox --new", |a| !a.landfall && a.switches.plain()),
            // the island's settings, a row each (and every step of each below)
            // (a setting of the island maker's land is not said on a piece of a globe, whose land the planet makes)
            ("Hills on a piece of a globe", Box::new(|c| c.island.hills = Some(1150.0)), "--sandbox --new", |a| a.island.plain()),
            // the rivers as the planet ran them, said only when chosen, and off again says nothing
            ("Rivers: Original", Box::new(|c| c.set(Field::Rivers, 1)), "--sandbox --new --island true_rivers=1", |a| a.island.true_rivers == Some(true)),
            ("Rivers: Original, then Add bends", Box::new(|c| { c.set(Field::Rivers, 1); c.step(Field::Rivers, 1); }), "--sandbox --new", |a| a.island.plain()),
            ("Ore: ×0.25", Box::new(|c| c.island.ore = Some(0.25)), "--sandbox --new --island ore=0.25", |a| a.island.ore == Some(0.25)),
            ("Stone: ×1.5", Box::new(|c| c.step(Field::Isle(6), 1)), "--sandbox --new --island stone=1.5", |a| a.island.stone == Some(1.5)),
            ("Clay: ×0.75", Box::new(|c| c.step(Field::Isle(7), -1)), "--sandbox --new --island clay=0.75", |a| a.island.clay == Some(0.75)),
            ("Woodland: ×2", Box::new(|c| c.island.woods = Some(2.0)), "--sandbox --new --island woods=2", |a| a.island.woods == Some(2.0)),
            ("Population: 200,000", Box::new(|c| c.step(Field::Isle(9), 1)), "--sandbox --new --island people=200000", |a| a.island.people == Some(200_000.0) && !a.landfall),
            ("Market towns: 12", Box::new(|c| c.island.towns = Some(12.0)), "--sandbox --new --island towns=12", |a| a.island.towns == Some(12.0)),
            ("Landfall, Population: 7,000", Box::new(|c| { c.set(Field::Start, 1); c.step(Field::Isle(9), 1); }), "--sandbox --new --landfall --island people=7000", |a| a.landfall && a.island.people == Some(7_000.0)),
            // (landfall has one town; another start begins with its own people)
            ("Landfall after Market towns: 8 and Population: 270,000", Box::new(|c| { c.island.towns = Some(8.0); c.island.people = Some(270_000.0); c.set(Field::Start, 1); }), "--sandbox --new --landfall", |a| a.landfall && a.island.plain()),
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
        let listed = |place: Place, path: &str| Listed { has_orders: false, path: PathBuf::from(path), place, seed: 11, families: 4, year: 1800, month: 3, to: 2050, family: "Fairfax".into(), refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Fairfax Family".into(), anew: None, planet: None };
        let fam = crate::parse(&listed(Place::Family, "s/island-11-families-4.json").args()).unwrap();
        assert!(!fam.sandbox && fam.family && fam.load.as_deref() == Some("s/island-11-families-4.json"));
        assert_eq!(crate::opening(&fam).keeping(), crate::live::Keeping::Autosave);
        let sb = crate::parse(&listed(Place::Sandbox, "s/sandbox/island-11-families-4.json").args()).unwrap();
        assert!(sb.sandbox && sb.load.is_some());
        assert_eq!(crate::opening(&sb).keeping(), crate::live::Keeping::Session);
        let trial = crate::parse(&listed(Place::Trial, "s/trials/island-11-families-4.json").args()).unwrap();
        assert_eq!(crate::opening(&trial).keeping(), crate::live::Keeping::Named("s/trials/island-11-families-4.json".into()));
        // the window's choices go with it
        let mut page = Page { focus: Focus::Save(0), ..page_of(Choices::default(), vec![listed(Place::Sandbox, "a b/x.json")]) };
        page.choices.step(Field::Size, -1);
        assert_eq!(page.args(), ["--sandbox", "--load", "a b/x.json", "--size", "1600x900"]);
        assert_eq!(command_line("isolated-state", &page.args()), "isolated-state --sandbox --load \"a b/x.json\" --size 1600x900");
        // the listing: each island's own game, session and trial, newest first, and nothing set aside
        std::fs::create_dir_all(dir.join("sandbox")).unwrap();
        std::fs::create_dir_all(dir.join("trials")).unwrap();
        let game = isostate_core::save::Game::under(isostate_core::params::Rules::Game, 11, 4, 0);
        let text = game.save(0).to_text();
        for name in ["island-11-families-4.json", "island-11-families-4.1.json", "island-11-families-4.previous.json", "sandbox/island-11-families-4.json", "trials/island-11-families-4.json", "notes.json"] {
            std::fs::write(dir.join(name), &text).unwrap();
        }
        let found = saves::listed_in(&dir);
        let places: Vec<Place> = found.iter().map(|l| l.place).collect();
        assert_eq!(found.len(), 3, "{places:?}");
        assert!(places.contains(&Place::Family) && places.contains(&Place::Sandbox) && places.contains(&Place::Trial));
        assert!(found.iter().all(|l| l.seed == 11 && l.families == 4 && l.year == 1749));
        assert_eq!(saves::named_for("island-7-families-6.json"), Some((7, 6)));
        assert_eq!(saves::named_for("island-7-families-6.previous.json"), None);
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
        for field in [Field::Seed, Field::Families, Field::Size, Field::Kind, Field::Season] {
            let before = shown_in(field, &c, None);
            assert_eq!(shown_in(field, &c.clone(), None), before, "{field:?} changed with nothing done");
            if Choices::typed(field) {
                assert_ne!(shown_in(field, &c, Some("4")), before, "{field:?} typed into");
            }
            c.step(field, 1);
            assert_ne!(shown_in(field, &c, None), before, "{field:?} stepped on");
        }
        // the Start row's chips; the World and Land rows, not shown since 0.3.0's one land, whose
        // chips choose nothing, and so are never laid again; and a globe's knob, which is in the
        // colour of what is chosen once it is said though its words are the planet's own (the
        // land just above 30%, below the displayed precision)
        let before = shown_in(Field::Start, &c, None);
        c.set(Field::Start, 1);
        assert_ne!(shown_in(Field::Start, &c, None), before, "the Start row's chip");
        c.set(Field::Start, 0);
        for field in [Field::Ground, Field::Land] {
            let before = shown_in(field, &c, None);
            c.set(field, 1);
            assert_eq!(shown_in(field, &c, None), before, "{field:?} chose another land");
        }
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
        c.set(Field::Kind, 1);
        c.seed = 412;
        c.step(Field::Families, 2);
        c.to = 1950;
        c.advance = 49;
        c.set(Field::Season, 3);
        c.set(Field::Relief, 2);
        c.step(Field::Size, -2);
        c.step(Field::View, 3);
        c.set(Field::Start, 1);
        c.set(Field::Abroad, 0);
        assert_eq!(Choices::from_text(&c.to_text()), c);
        c.set(Field::Abroad, 1);
        assert_eq!(Choices::from_text(&c.to_text()), c);
        // the island's settings, those the start says and those it does not (the towns at landfall)
        c.island = Island::parse("land=0.4,ore=0.5,people=7000,towns=9").unwrap();
        assert_eq!(Choices::from_text(&c.to_text()), c);
        assert!(c.to_text().contains("island: land=0.4,ore=0.5,people=7000,towns=9\n"));
        // a setting out of every range is the usual island's
        assert_eq!(Choices::from_text("island: ore=0.5,people=10\n").island, Island::parse("ore=0.5").unwrap());
        // a file kept by 0.2 may say another land: there is one now, and the page opens on it
        let kept = Choices::from_text("kind: family\nold_land: true\nisland: globe=0,hills=1450\n");
        assert_eq!(kept, Choices { kind: Kind::Family, ..Choices::default() });
        assert_eq!(kept.args().join(" "), "--family --new");
        assert!(Choices::from_text("island: usual\n").island.plain());
        // a file kept before the two switches were on the page has both on, as landfall has them
        let before = "kind: sandbox\nstart: landfall\nseed: 7\n";
        assert!(Choices::from_text(before).settlers && Choices::from_text(before).ideas);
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
        let listed = Listed { has_orders: false, path: PathBuf::from("x.json"), place: Place::Sandbox, seed: 7, families: 6, year: 1790, month: 0, to: 2050, family: String::new(), refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Fairfax Family".into(), anew: None, planet: None };
        let mut page = Page { focus: Focus::Save(0), ..page_of(Choices::default(), vec![listed.clone(), listed]) };
        // on the settled island, and under Landfall with its two switches; More open, or the island's settings
        for (more, island, start) in [(false, false, 0), (true, false, 0), (false, true, 0), (false, false, 1), (true, false, 1), (false, true, 1)] {
            page.more = more;
            page.island = island;
            page.choices = Choices { start, ..Choices::default() };
            assert_eq!(page.order().contains(&Focus::Field(Field::Abroad)), start == 1);
            assert_eq!(page.order().contains(&Focus::Reset), island);
            assert_eq!(page.order().contains(&Focus::Field(Field::Isle(10))), island && start == 0, "the market towns are the settled island's");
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
            for want in [Focus::Save(1), Focus::Draw, Focus::Begin, Focus::Island, Focus::More, Focus::Copy, Focus::WhatsNew, Focus::Backlog, Focus::Showcase, Focus::Notes, Focus::Quit] {
                assert!(order.contains(&want), "{want:?}");
            }
            let settings = if island { Field::island() } else { Vec::new() };
            let fields: Vec<Field> = Field::NEW.iter().chain(if more { &Field::MORE[..] } else { &[] }).chain(&settings).copied().filter(|f| f.shown(&page.choices)).collect();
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
        // Reset puts every setting back, and the island's settings and More are not open together
        page.choices = Choices { island: Island::parse("hills=600,coal=2").unwrap(), ..Choices::default() };
        act(&mut page, Press::Reset);
        assert!(page.choices.island.plain() && page.choices.args() == ["--sandbox", "--new"]);
        page.island = false;
        page.more = true;
        act(&mut page, Press::Island);
        assert!(page.island && !page.more);
        act(&mut page, Press::More);
        assert!(page.more && !page.island);
    }

    #[test]
    fn landfall_summary_follows_the_starting_population() {
        let mut c = Choices::default();
        c.set(Field::Start, starts().iter().position(|s| s.word == "landfall").unwrap());
        assert!(c.line(Field::Start).contains("5,000"));
        c.island.people = Some(14_000.0);
        assert!(c.line(Field::Start).contains("14,000"));
        c.settlers = false;
        assert!(!Field::Start.says().contains("5,000"));
        assert!(!c.line(Field::Start).contains("settlers"));
    }

    #[test]
    fn the_pages_lines_are_short() {
        let mut c = Choices::default();
        for kind in [0, 1] {
            c.set(Field::Kind, kind);
            for (adv, on) in [(0, true), (9, false), (149, true)] {
                c.advance = adv;
                c.settlers = on;
                c.ideas = on;
                for f in Field::NEW.iter().chain(&Field::MORE) {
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
            .chain(&Field::MORE)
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
        // the globe is the page's one world, and says nothing on the command line: the row that
        // chose between it and an island, and More's that chose the old island, are not shown
        let mut c = Choices::default();
        assert!(!Field::Ground.shown(&c) && !Field::Land.shown(&c));
        assert_eq!(c.args().join(" "), "--sandbox --new");
        // the island's land and coal stand aside, the knobs come in
        assert!(Field::Knob(0).shown(&c) && !Field::Isle(0).shown(&c) && !Field::Isle(4).shown(&c) && Field::Isle(5).shown(&c));
        c.step(Field::Knob(1), 1);
        c.step(Field::Knob(2), -1);
        // (a setting of the island's hidden is not said)
        c.island.hills = Some(1200.0);
        let args = c.args();
        assert_eq!(args.join(" "), "--sandbox --new --island land=0.4,warmth=-3");
        let a = crate::parse(&args).unwrap();
        assert!(a.island.on_globe() && a.island.knobs.get("land") == Some(&0.4));
        assert_eq!((c.value(Field::Knob(1)).as_str(), c.value(Field::Knob(2)).as_str()), ("40%", "-3 \u{00b0}C"));
        // a typed number is brought inside the knob's range
        assert!(c.type_in(Field::Knob(0), "5000").unwrap().is_some());
        assert_eq!(c.knob_value(0), 1500.0);
        // kept and read back; Reset keeps the globe and puts its knobs back
        assert_eq!(Choices::from_text(&c.to_text()).island_said(), c.island_said());
        let mut page = Page { island: true, ..page_of(c.clone(), vec![]) };
        act(&mut page, Press::Reset);
        assert_eq!(page.choices.args().join(" "), "--sandbox --new");
        // nothing the keyboard reaches is a row that is not shown, with More and the settings open
        page.more = true;
        assert!(!page.order().iter().any(|f| matches!(f, Focus::Field(Field::Ground | Field::Land))));
        assert!(page.order().contains(&Focus::Field(Field::Season)) && page.order().contains(&Focus::Field(Field::Knob(0))));
    }

    /// 0.3.1: a setting turned asks for no planet; Make planet asks for the planet as it stands,
    /// and a region moved on it needs no second press, where another planet does. The region's
    /// place goes on the command line, which the game's reader takes, and is kept with the page's
    /// choices.
    #[test]
    fn a_planet_is_made_only_when_asked_and_the_region_goes_where_clicked() {
        let mut page = Page { island: true, ..page_of(Choices { seed: 9_999, ..Choices::default() }, vec![]) };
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
        assert!(page.choices.island_said().lat.is_none() && page.choices.args() == ["--sandbox", "--new", "--seed", "9998"]);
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
        // families: no more than a game can have, and it says so
        let said = c.type_in(Field::Families, "500").unwrap();
        assert_eq!(c.families, isostate_core::save::MAX_FAMILIES);
        assert!(said.is_some());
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
        let saved = |place: Place, seed: u64| Listed { has_orders: false, path: PathBuf::from("x.json"), place, seed, families: 6, year: 1790, month: 2, to: 2050, family: "Fairfax".into(), refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Fairfax Family".into(), anew: None, planet: None };
        let mut page = page_of(Choices { seed: 7, families: 6, ..Choices::default() }, vec![saved(Place::Family, 7), saved(Place::Sandbox, 7), saved(Place::Trial, 9)]);
        page.naming = Some((1, "West".into()));
        act(&mut page, Press::Rename(1));
        assert_eq!(page.naming, Some((1, "West".into())), "a second click must not erase a half-typed name");
        // a sandbox of island 7 with six families is saved: Begin asks, and begins nothing yet
        assert_eq!(page.clash(), Some(1));
        act(&mut page, Press::Begin);
        assert_eq!((page.confirm, page.go.is_some()), (Some(1), false));
        let warning = page.clash_words(1);
        for part in ["Fairfax Family", "Planet 7", "6 families", "no backup"] {
            assert!(warning.contains(part), "{warning}");
        }
        page.saves[1].has_orders = true;
        let warning = page.clash_words(1);
        assert!(warning.contains("x.previous.json") && warning.contains("--load"), "{warning}");
        assert_eq!(family_count(1), "1 family");
        // Keep save begins nothing; Replace save begins it
        act(&mut page, Press::KeepIt);
        assert_eq!((page.confirm, page.go.is_some()), (None, false));
        act(&mut page, Press::Begin);
        act(&mut page, Press::BeginAnyway);
        assert_eq!((page.confirm, page.go.clone()), (None, Some(page.choices.args())));
        // the family game is kept apart from the sandbox, and one begun some years in apart again
        page.choices.kind = Kind::Family;
        assert_eq!(page.clash(), Some(0));
        page.choices.advance = 25;
        assert_eq!(page.clash(), None);
        page.choices.seed = 9;
        assert_eq!(page.clash(), Some(2));
        // another island, or another number of families, takes no game's place
        page.choices.families = 5;
        assert_eq!(page.clash(), None);
    }
    /// The page's new lines on its cards and beside Begin keep the glossary's rules for a card:
    /// twelve words a sentence at most, none of the words kept out.
    #[test]
    fn the_pages_card_lines_keep_to_twelve_words() {
        let saved = Listed { has_orders: true, path: PathBuf::from("island-7-families-6.json"), place: Place::Sandbox, seed: 7, families: 6, year: 1790, month: 2, to: 2050, family: "Fairfax".into(), refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Fairfax Family".into(), anew: None, planet: None };
        let mut page = page_of(Choices { seed: 7, families: 6, ..Choices::default() }, vec![saved]);
        let backed_up = page.clash_words(0);
        page.saves[0].has_orders = false;
        let not = page.clash_words(0);
        page.choices.put_region(-5.2, 3.0);
        let texts = [
            which_line(4_294_967_295),
            ENTER_HINT.to_string(),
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
        assert!(backed_up.contains("island-7-families-6.previous.json"), "{backed_up}");
    }

    /// The row of ready-made planets (Lexi, 16 December 2026): a press puts the page on the planet
    /// as a release carries it and lights it, whatever was chosen before; its command line names its
    /// number and knobs and is read back to the land the release carries; a second press begins it;
    /// and New Planet puts the page on a number of its own, none of the row's, with the planet's
    /// settings opened, and lights itself.
    #[test]
    fn a_ready_planet_is_chosen_and_begun_from_its_row() {
        let ready = &crate::carried::READY;
        let mut page = page_of(Choices::default(), vec![]);
        page.choices.island.people = Some(200_000.0);
        page.unchosen = Some((page.choices.seed, page.choices.island.clone()));
        assert!(!page.world_chosen() && page.choices.ready().is_none());
        for (i, r) in ready.iter().enumerate() {
            page.choices.island.knobs.insert("warmth".into(), 5.0);
            act(&mut page, Press::Ready(i));
            assert!(page.world_chosen() && page.choices.ready() == Some(i) && page.go.is_none(), "{}", r.name);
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
        assert!(page.island && page.focus == Focus::NewPlanet && page.world_chosen() && page.choices.ready().is_none());
        assert!(!ready.iter().any(|r| r.seed == page.choices.seed) && page.choices.island_said().knobs.is_empty());
        // the keyboard reaches the row before the new game's choices, New Planet last in it
        let order = page.order();
        let at = |f: Focus| order.iter().position(|&o| o == f).unwrap();
        assert!(at(Focus::Ready(0)) < at(Focus::NewPlanet) && at(Focus::NewPlanet) < at(Focus::Field(Field::Kind)));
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
        // and so does the card that asks which planet
        let shade = world.query_filtered::<&GlobalZIndex, With<WhichCard>>().single(world).unwrap().0;
        let card = world.query_filtered::<&GlobalZIndex, With<WhichFace>>().single(world).unwrap().0;
        assert!(card > shade, "the card stands at {card}, under its shade at {shade}");
    }

    /// Lexi 143: "if User hasn't selected one when pressing Begin make a pop up that makes them make
    /// a choice before the game begins loading".
    #[test]
    fn begin_with_no_planet_chosen_asks_which_first() {
        let fresh = || {
            let c = Choices::default();
            let unchosen = Some((c.seed, c.island.clone()));
            Page { unchosen, ..page_of(c, vec![]) }
        };
        // Begin asks and begins nothing; Back goes back to the page
        let mut page = fresh();
        assert!(!page.world_chosen());
        act(&mut page, Press::Begin);
        assert_eq!((page.asking, page.go.is_some()), (true, false));
        act(&mut page, Press::NotYet);
        assert_eq!((page.asking, page.go.is_some()), (false, false));
        // the planet the page has, begun; and the next Begin does not ask again
        act(&mut page, Press::Begin);
        act(&mut page, Press::BeginOn);
        assert_eq!((page.asking, page.go.clone()), (false, Some(page.choices.args())));
        assert!(page.world_chosen());
        // one at random: another number, begun
        let mut page = fresh();
        act(&mut page, Press::Begin);
        act(&mut page, Press::DrawBegin);
        assert!(page.choices.seed != SEED && page.go == Some(page.choices.args()));
        // its map: the planet's settings opened and nothing begun, and Begin then begins
        let mut page = fresh();
        act(&mut page, Press::Begin);
        act(&mut page, Press::ChooseWorld);
        assert_eq!((page.asking, page.island, page.go.is_some()), (false, true, false));
        act(&mut page, Press::Begin);
        assert!(!page.asking && page.go.is_some());
        // a number stepped, drawn or typed, a region moved, or the settings opened, is a choice
        for chose in [
            (|p: &mut Page| act(p, Press::Step(Field::Seed, 1))) as fn(&mut Page),
            |p| act(p, Press::Draw),
            |p| p.choices.seed = 4321,
            |p| p.choices.put_region(20.0, -30.0),
            |p| act(p, Press::Island),
        ] {
            let mut page = fresh();
            chose(&mut page);
            assert!(page.world_chosen());
            act(&mut page, Press::Begin);
            assert!(!page.asking && page.go.is_some());
        }
        // a number stepped there and back again is the planet the page had: it asks
        let mut page = fresh();
        act(&mut page, Press::Step(Field::Seed, 1));
        act(&mut page, Press::Step(Field::Seed, -1));
        act(&mut page, Press::Begin);
        assert!(page.asking);
    }

    /// Go on for a saved game whose planet is not stored yet holds on the page while the planet is
    /// made (`go`, `save_waits`), and Escape lets it go; a game whose planet is stored, or one
    /// not on a piece of a globe, starts at once. (Planet 4,000,000,007 is stored nowhere.)
    #[test]
    fn go_on_waits_for_a_saved_games_planet_not_stored_yet() {
        let globe = isostate_core::params::default_params().land.globe;
        let listed = |planet| Listed { has_orders: false, path: PathBuf::from("x.json"), place: Place::Family, seed: 7, families: 6, year: 1750, month: 4, to: 2050, family: "Fairfax".into(), refused: None, landfall: false, switches: Default::default(), island: Default::default(), when: 0, started: 0, name: "Fairfax Family".into(), anew: Some("0.4.2".into()), planet };
        let unmade = listed(Some((4_000_000_007, globe.clone())));
        assert!(unmade.unmade() && !listed(None).unmade());
        let mut page = page_of(Choices::default(), vec![unmade, listed(None)]);
        act(&mut page, Press::GoOn(0));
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
