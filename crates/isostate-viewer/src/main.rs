//! Isolated State: a 3D replay viewer for runs of the island economy.
//!
//!     cargo run -p isostate-viewer --release -- runs/landlords/run.bin
//!     cargo run -p isostate-viewer --release -- runs/landlords/run.bin --year 1850 --shot out.png
//!
//! Space plays and pauses, the arrow keys step through years, drag to pan,
//! right-drag to turn, scroll to zoom.
//!
//! With `--lab SHEET --out DIR` there is no game: the viewer writes contact
//! sheets of the scenery's generators and stops (lab.rs).

// a release on Windows opens no command prompt behind the game: its words go to the prompt it was
// started from, or to a log file (console.rs)
#![cfg_attr(all(windows, not(debug_assertions), not(test)), windows_subsystem = "windows")]

mod ages_chart;
mod arcs;
mod routes;
mod sheet;
mod edges;
mod swipe;
mod console;
mod back;
mod probe;
// the backlog seen from the help card, with her notes of the day
mod backlog_seen;
mod bare;
mod purse_chart;
mod boats;
mod tree_fade;
mod built;
mod canopy;
mod old_ground;
mod carried;
mod census;
mod carts;
mod chart;
// the Chronicle: the game told on a page of its own, and at its end (chronicle_page.rs)
mod chronicle_page;
mod clock;
mod conditions;
mod course;
mod cut;
mod cursor;
mod diagnostics;
mod edit_here;
mod fields;
mod frames;
mod game;
mod goods_card;
mod goods_list;
mod ground;
mod hand_tab;
mod handover;
mod icons;
// IDEAS-PLATE: the island's ideas as a timeline (ideas_plate.rs)
mod ideas_plate;
mod firm_card;
mod inspector;
// ISLAND-MAP: the start page's small map of a new island, made off the main thread (island_map.rs)
mod island_map;
mod lab;
mod land_report;
mod layout;
mod live;
mod loading;
mod living;
mod sites;
mod spark;
mod look;
mod graph;
mod marks;
mod meshkit;
mod near;
mod network;
mod newland;
mod pace;
// a note in her words, kept where she stands (N)
mod note;
mod overlay;
mod pick;
mod plan;
mod program;
mod ranges;
mod rails;
mod lineages;
mod replay;
mod rivers;
mod road_course;
mod rulebook;
mod laws_tab;
mod sandbox;
mod saves;
mod season_hold;
// the region's own year, which the seasons' looks read (region_year.rs)
mod region_year;
mod scatter;
mod sea_lanes;
mod script;
mod search;
mod shots;
mod showcase;
// the page a start with nothing on the command line opens (start_page.rs)
mod start_page;
mod take_back;
mod naming;
// a click on a train or an animal follows it (follow.rs; Lexi 153)
mod follow;
mod window_memory;
// the program's icon on its windows, on Windows (window_icon.rs; build.rs puts it in the program)
mod window_icon;
mod terrain;
mod tips;
mod town_ideas;
// MAKING: a town's making as a panel (town_flow.rs)
mod town_flow;
mod town_page;
mod trail;
mod traffic;
mod stock;
mod trains;
mod ui;
// what's new, read from docs/DEVLOG.md (H, then What's new)
mod whats_new;
// what a click on a game's plant, flower or animal says it is
mod what_here;
mod flocks;
mod wildlife;
mod woods;
mod wage_card;
mod work_charts;
mod words;
mod world;
mod year;

use bevy::app::ScheduleRunnerPlugin;
use bevy::camera::{Exposure, Hdr, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::light::CascadeShadowConfigBuilder;
use bevy::pbr::{DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel};
use bevy::post_process::bloom::Bloom;
use bevy::post_process::dof::{DepthOfField, DepthOfFieldMode};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};
use std::sync::Arc;
use bevy::window::{ExitCondition, WindowResolution};
use bevy::winit::WinitPlugin;

use isostate_gen::trees::in_leaf;
use look::{Look, TheLook, ToColor};
use replay::Replay;
use ui::{kind_colour, kind_label, text, UiState, INK, MUTED, PAPER};
use world::Ground;
// (the year's rebuild is in `year.rs`; the rest of the viewer reaches these as `crate::...`)
use year::{check_scenery, rebuild_year, scenery_line, scenery_ready, Builds, Shown, PRINT_YEAR_MESHES};
#[cfg(test)]
use year::mesh_sum;

// ------------------------------------------------------------------ command line

struct Args {
    /// the command line as it was given, for Begin again (game.rs)
    line: Vec<String>,
    run: String,
    year: Option<i32>,
    shot: Option<String>,
    size: (u32, u32),
    /// the point the camera looks at, in map cells (`--at x,z`)
    at: Option<(f32, f32)>,
    /// a look file laid over the standard look (`--look FILE`, look.rs)
    look_file: Option<String>,
    yaw: f32,
    pitch: f32,
    dist: Option<f32>,
    frames: u32,
    /// the longest a picture waits for the renderer's shaders, in seconds (`--wait`)
    wait: Option<f32>,
    /// the moment the water is held at, in seconds of its clock (`--time`; terrain.rs `WaterClock`)
    time: Option<f32>,
    /// the most frames a second for this run, not kept (`--fps`; pace.rs)
    fps: Option<pace::Cap>,
    /// measure the frames at set views with the frame recorder, write what it finds in the notes
    /// folder, and stop (`--measure`; frames.rs `measure_plan`)
    measure: bool,
    /// how many times taller the hills are drawn than the game draws them (`--relief`;
    /// `newland::relief`): 1 unless given
    relief: f32,
    /// each picture as moments of the water side by side: how many, and how many seconds apart
    /// (`--strip`)
    strip: Option<(usize, f32)>,
    /// a strip taken while the camera slides sideways, this many cells a frame to the right
    /// (to the left if less than nought: `--pan`)
    pan: Option<f32>,
    /// the part of each picture that is kept (`--crop`)
    crop: Option<Crop>,
    tilt: bool,
    views: Vec<ShotSpec>,
    season: Option<f32>,
    describe: Option<(f32, f32)>,
    /// what is drawn where, as text (`--probe`, probe.rs)
    probe: Option<probe::Probe>,
    /// the water painted solid: the sea red, the rivers blue (`--xray`)
    xray: bool,
    /// nothing of the interface drawn, only the island (`--bare`, bare.rs)
    bare: bool,
    /// a new live game instead of a recorded run (the default when no run is named)
    new: bool,
    named_run: bool,
    seed: u64,
    /// years to play before the window opens
    advance: usize,
    /// a new game was asked for (--new, --seed or another of a new game's options): the island's autosave is not gone on with
    fresh: bool,
    /// the new game begins at landfall, one town in a corner (`--landfall`;
    /// docs/rules/landfall.md)
    landfall: bool,
    /// the new game begins on the island settled whole, every first town and
    /// no half left empty (`--settled`; docs/rules/landfall.md); neither this
    /// nor `landfall` is the game's own start, half settled
    settled: bool,
    /// Both starts use their own fixed rules.
    switches: isostate_core::save::Switches,
    /// the new game's island's settings, where asked for (`--island hills=1400,rain=600`;
    /// isostate_core::island, docs/rules/land.md, "The island's settings")
    island: isostate_core::island::Island,
    /// a saved game to go on with
    load: Option<String>,
    /// where to save, instead of the island's autosave
    save: Option<String>,
    /// keep the game in the island's autosave though the start is not plain play
    keep: bool,
    /// a live game, changed by hand (sandbox.rs): every game that is not a recorded run. Set at
    /// the end of `parse`; `--sandbox` is still taken, and says nothing more
    sandbox: bool,
    /// the showcase island (showcase.rs): everything the game draws, with no game
    showcase: bool,
    /// the camera on a thing at the showcase, found by its name (showcase/find.rs)
    go: Option<String>,
    /// the camera on a town of the game by its name (`--town`)
    town: Option<String>,
    /// print everything at the showcase and where it is, and stop
    list: bool,
    /// print what the showcase grows and keeps at each of its places, and stop
    /// (showcase/report.rs)
    places: bool,
    /// print what a game's land grows and keeps, by biome, kind of ground, plant, flower and
    /// animal, and stop (land_report.rs)
    wilds: bool,
    /// the last year of a new game (`--to`); None: `isostate_core::save::LATEST_YEAR`
    to: Option<i64>,
    /// start with this spot clicked
    pick: Option<(f32, f32)>,
    ground_debug: bool,
    class_map: bool,
    /// render the standard shots into this directory, then stop (shots.rs)
    shots: Option<String>,
    /// (task C, the land) the shots are the far views of the land (`shots::land_views`), not the standard twelve
    land_shots: bool,
    /// show each standard shot beside the one of the same name in this directory
    shots_compare: Option<String>,
    /// a line for the sheet of standard shots, such as the commit they were made from
    shots_note: String,
    /// compare two sets of standard shots already made, then stop
    compare_shots: Option<(String, String)>,
    /// two pictures compared as numbers, and where to draw the difference (`--compare`)
    compare: Option<(String, String, Option<String>)>,
    /// write a contact sheet of generators (or "all", or "list" to name them), then stop (lab.rs)
    lab: Option<String>,
    /// play the census's games to 2050 and count what their scenery builds, then stop (census.rs)
    census: Option<String>,
    /// the directory the lab's pictures go in
    out: Option<String>,
    /// the lab's pictures through the tilt-shift lens, which is otherwise off there
    lab_tilt: bool,
    /// how many times to enlarge the lab's close picture
    loupe: u32,
    /// how far the lab turns each thing about its own middle, in degrees
    lab_turn: Option<f32>,
    /// the map overlay to start with: rent, areas, reach, price (or price:coal), wages
    overlay: Option<String>,
    /// steps to play as a player would, printing what happens (see script.rs)
    script: Option<String>,
}

#[derive(Clone, Debug)]
struct ShotSpec {
    path: String,
    year: Option<i32>,
    look: Option<(f32, f32)>,
    yaw: f32,
    pitch: f32,
    dist: Option<f32>,
    /// phase of the year for this shot, overriding --season
    season: Option<f32>,
    /// the good or goods group whose card is shown on the right
    card: Option<String>,
    /// which side panel to show: Some(None) closes it
    tab: Option<Option<ui::Tab>>,
    /// the map overlay for this shot, as `overlay::parse` reads it
    overlay: Option<String>,
    /// what the Markets panel shows, as `ui::markets_word` knows it: "island" or "open:GOOD"
    markets: Option<String>,
}

const USAGE: &str = "Isolated State: the game, and a viewer for recorded runs.

  isostate-viewer [RUN.bin] [options]

With no arguments the main menu opens. Start game uses the last planet and region chosen.
On the globe opens a planet to choose a region on. Continue resumes the newest compatible
save. Load game lets you choose a save. The game shows any replay warnings before play.

A game is played on a region of a small planet, which the planet's number (--seed) makes.
With no run named, the region is watched and changed by hand. With nothing else asked for,
the planet's session is gone on with where it was left, behind a short card (Go on, or Begin
again).

  --start-page         open the main menu (with --size WxH, its window's size)

  --new                a new game, whatever is saved (with nothing else asked for, the planet's
                       session is gone on with)
  --seed N             which planet (7); a new game
  --settled            a new game begun on the region settled whole: every first town and its
                       farms, where the game's own start settles half the land and leaves the
                       rest empty (docs/rules/landfall.md). A saved game says its start itself
  --landfall           a new game begun at landfall: one town of 5,000 settlers in a corner of
                       the region, its people answering to the free land, and settlers coming
                       by sea (docs/rules/landfall.md). A saved game says its start itself
  --island NAME=VALUE[,NAME=VALUE...]
                       a new game on a planet made otherwise. The region is a piece of a planet
                       made from the planet's number, and the planet's knobs are its settings:
                       radius (km, 350), land (the share of the planet that is land, 0.3), rain,
                       wander and coal (times as much, 1) and the rest; then ore, stone, clay
                       and woods (times as rich, 1), people (in 1750: 270000 on the region
                       settled whole, or 5000 at landfall) and towns (the first towns of a
                       settled start, 12; the half-settled start keeps those on its half). Each has
                       a range (docs/rules/land.md, \"The island's settings\"). lat and lon
                       (degrees north and east, both or neither) put the region's middle on the
                       planet, moved onto land where it would fall in the sea; left out, the
                       game puts it where the most climates meet. A saved game says its
                       planet's settings itself
  --load FILE          go on with this saved game
  --save FILE          keep the game in FILE instead of the planet's autosave
  --keep               keep the game in the planet's session though the start is not plain
                       play (--advance, --script); with nobody at the game it needs
                       ISOSTATE_SAVES to name the folder
  --showcase           the showcase island: everything the game can draw set out on a
                       hand-drawn island (showcase.txt), with no game and only the seasons
  --list               print everything at the showcase and where it is, and stop
  --places             print what the showcase grows and keeps at each of its places, the
                       months they go by, and what covers each kind of ground, and stop
  --wilds              print what a new game's land grows and keeps: its biomes and kinds of
                       ground, and the plants, flowers and animals on it, each with its share
                       of the land, and stop, keeping no game (with --seed and --island for
                       the planet)
  --go NAME            open the showcase with the camera on the thing NAME names: the first
                       whose name is NAME, or else the first whose name has every word of it
                       (\"coke furnace 1760 38\"; --list shows the names)
  --town NAME          open with the camera on the town NAME names, as the game named it: the
                       first whose name is NAME, or begins with it, or has it in it, in any
                       case (\"--town sand\" finds Sandmere); --at, --dist and the rest still move it
  --sandbox            a live game (every game that is not a recorded run is one; kept so that
                       older commands still work). A tray of tools under the clock changes the
                       region by hand (money, people, the harvest) or runs it on a year, ten or
                       twenty-five. A game is kept in its planet's session (sandbox/island-7.json
                       in the saved games' folder); a plain start goes on with it, and any other
                       start makes the game anew and sets the session before it aside
                       (.previous.json)
  --to YEAR            the last year a new game is played to (2050; from 1900 to 2050). Kept in
                       its save: a game gone on with is played to its own
  --advance N          play N years before the game opens
  --year Y             open on this year
  --size WxH           the size of the window or the pictures (1600x1000)
  --fps 30|60|screen   the most frames a second, for this run (the help card's choice is kept;
                       60 unless chosen); 30 while the clock is stopped and nothing is touched,
                       10 while the window is behind others
  --measure            measure how long a frame takes on this machine: the window goes to a
                       few set views (with --showcase the real places with the most on them;
                       in a game the region from afar, its first town and years going by),
                       counts each one's frames for six seconds, with no frame cap and no
                       waiting for the screen, and stops: a table of them is printed and kept
                       with the notes (frames-DAY-TIME.txt), with the graphics card's own time
                       where it can give it. Leave the window in front until it closes
  --relief R           draw the hills R times taller (1 to 3; 1 as the game comes). The
                       simulation keeps true heights, and every number shown is true
  --at X,Z             where the camera looks, in map cells
  --look FILE          a look file laid over the standard look (two numbers are taken as --at)
  --yaw D              the camera's turn, in degrees
  --pitch D            the camera's tilt, in degrees (52)
  --dist N             the camera's distance
  --no-tilt            no miniature focus
  --season F           hold the season, the region's own: 0 midwinter, 0.25 spring, 0.5 summer,
                       0.75 autumn (south of the equator 0 is about July)
  --pick X,Z           start with this spot clicked
  --overlay NAME       start with a map view: rent, areas, reach, price, price:GOOD, wages, growth, residents
                       or plain
  --describe X,Z       print what a click there would show, and stop
  --probe X,Z[,REACH]  print a map of what is drawn round there, REACH cells either way (3):
                       the sea over ground under or above the tide, rivers, lakes, ground under
                       the tide with no water drawn, dry land, and the heights; and stop.
                       --probe shore counts the whole shore's ground under the tide with no water
                       --probe marsh lists the region's marshes, the largest first, and where
  --xray               draw the water solid: the sea and the lakes red, the rivers blue, so a
                       picture shows what is water and what is ground painted like it
  --bare               draw the region alone: no bars, panels, cards, labels or buttons over it.
                       They are still there, unseen, for a script to press (bare:on and bare:off
                       turn it on and off within a script)

Pictures and checks with no window:

  --view PATH,YEAR,X,Z,YAW,PITCH,DIST[,SEASON][,WORDS]
                       a picture; give it once for each. Empty values fall back to
                       the opening view. WORDS, in any order: a panel (markets,
                       news, hand, rules, towns or none), a map view as for
                       --overlay, and island
                       or open:GOOD or open:GROUP (a goods group, by its name or label)
                       for what the Markets panel shows (island:months and
                       open:GOOD:months for its charts month by month),
                       card:GROUP or card:GOOD for its card on the right
  --shot PATH          a picture of the opening view
  --wait S             the longest a picture waits for the renderer's shaders (45; 120 with --shots)
  --frames N           frames to let a picture settle (40)
  --time S             hold the water still at S seconds of its clock (froth, whitecaps, surf,
                       ripples), so that a picture of it is the same every time it is taken
  --strip N,STEP       each picture is N moments of the water, STEP seconds apart, from --time
                       (or 0), side by side in one picture, four to a row: its movement at a look
  --pan CELLS          with --strip N,STEP, the moments are taken while the camera slides to the
                       right, CELLS map cells a frame (to the left if less than nought), STEP
                       frames apart (after 30 frames of sliding), the water moving unless
                       --time holds it: how the picture holds up while the view moves
  --crop X,Y,W,H       keep only that part of each picture (--shot, --view, --shots, and
                       --page-shot), in its pixels from the top left; --crop WxH keeps that
                       much about its middle
  --ground-debug       draw the ground as flat class colours and nothing else
  --class-map          write the CPU's land class under every pixel of each view, and stop
  --script STEPS       play keys and clicks and print what happens (see src/script.rs)
  --page-shot PATH[,new|load|settings|credits][,start:WORD][,seed:N][,tip:NAME][,begin]
                       a picture of the main menu or the requested page. With begin,
                       open the chosen game in the same window and take a picture
                       (PATH-island.png). With globe (or planet), the globe opened from
                       the menu (flat: drawn flat; settings: its settings open); with
                       globe-pick, a region picked on it (PATH-pick.png) and Start here
                       pressed, the game begun there (PATH-game.png); pick:LAT/LON picks
                       the region there, the camera turned to it; stay closes after the
                       region's picture, with Start here not pressed.

The standard shots (src/shots.rs) and the lab (src/lab.rs):

  --shots DIR          play the whole game, take the standard shots into DIR, and stop
  --land-shots DIR     the same for the far views of the land: five cameras (the whole region,
                       mid distance over lowland wood, a hill margin, a town's surroundings,
                       the snow line) in 1800 and 1900, in summer, in October and in midwinter
  --shots-compare DIR  with --shots: set each beside the shot of the same name in DIR
  --shots-note TEXT    with --shots: a line for the sheet, such as the commit
  --compare-shots A B  compare two sets of standard shots already taken, and stop
  --compare A B [DIFF] compare two pictures and say in numbers how many pixels changed, by
                       how much and where (a box, and a grid of four by four); with DIFF,
                       draw the difference there; and stop (exit 0 if they are the same)
  --lab SHEET          contact sheets of the scenery's generators (a sheet, all, or list), and stop
  --out DIR            with --lab: where its pictures go
  --tilt               with --lab: through the miniature focus
  --loupe N            with --lab: enlarge the close picture N times (1 to 8)
  --turn D             with --lab: turn each thing D degrees about its middle
  --census DIR         play the games of five planets (or of the one --seed names) from 1750
                       to 2050, build every year's scenery and count each kind of building
                       it builds; write
                       each game and the census of every game in DIR, and stop. The showcase
                       paints red the bubble of a thing no game of its census built
                       (assets/census.txt, a copy of DIR/census.txt)

  --carry-planets DIR  make the planets a marked version carries into DIR, print the names
                       of each one's region and globe, and stop (tools/release.py;
                       docs/RELEASING.md)
  --version            the game's version and the commit it was built from
  --help               this";

/// The game's version, the workspace's (Cargo.toml), as the window's title and
/// --version give it. A marked version is a tag `v` and this (docs/RELEASING.md).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What --version prints: the version and the commit the program was built from.
fn version_line() -> String {
    format!("Isolated State {VERSION} (commit {})", note::COMMIT)
}

/// The branch the program was built from (build.rs), "HEAD" when none was checked out.
pub const BRANCH: &str = env!("ISOSTATE_BRANCH");

/// The build as the window's title and the fullscreen strip name it (Lexi 78): the version, the
/// branch unless it is the main one (a contributor's `contrib/lexi` is "Lexi"), and the commit's
/// first eight figures, a dot between each: "Isolated State 0.2.0 · Lexi · 4fc18fa1".
pub fn build_line() -> String {
    build_line_of(VERSION, BRANCH, note::COMMIT)
}

fn build_line_of(version: &str, branch: &str, commit: &str) -> String {
    let mut parts = vec![format!("Isolated State {version}")];
    let branch = branch.trim();
    if !["", "main", "master", "HEAD", "unknown"].contains(&branch) {
        parts.push(match branch.strip_prefix("contrib/") {
            Some(who) => who.split(['-', '_']).map(|w| w.chars().next().map_or(String::new(), |c| c.to_uppercase().chain(w.chars().skip(1)).collect())).collect::<Vec<_>>().join(" "),
            None => branch.to_string(),
        });
    }
    let hash: String = commit.chars().take_while(|c| c.is_ascii_hexdigit()).take(8).collect();
    if hash.len() == 8 {
        parts.push(hash);
    }
    parts.join(" \u{00b7} ")
}

/// The command line after the program's name. A Mac's Finder adds an argument
/// of its own to some starts of an app, the first start of one just downloaded
/// among them: `-psn_` and the process's number. It is not the player's, and
/// left in it would keep the start page from opening and be refused as an
/// option the game does not know, so it is taken out.
pub fn command_line() -> Vec<String> {
    std::env::args().skip(1).filter(|a| !(cfg!(target_os = "macos") && a.starts_with("-psn_"))).collect()
}

fn parse_args() -> Args {
    let v = command_line();
    // asked for anywhere on the line, as --help is, and nothing else is done
    if v.iter().any(|s| s == "--version" || s == "-V") {
        println!("{}", version_line());
        std::process::exit(0);
    }
    match parse(&v) {
        Ok(a) => a,
        // asked for
        Err(e) if e.is_empty() => {
            println!("{USAGE}");
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            std::process::exit(2);
        }
    }
}

/// A value on the command line as a number. One that cannot be read is
/// refused, like an option that is not one, rather than replaced by the
/// default without a word: --advance 3O would otherwise open on 1750.
fn number<T: std::str::FromStr>(opt: &str, s: &str) -> Result<T, String> {
    let s = s.trim();
    // "nan" and "inf" read as numbers, and would hang a wait or blank a season
    let endless = s.parse::<f32>().is_ok_and(|x| !x.is_finite());
    s.parse().ok().filter(|_| !endless).ok_or_else(|| format!("{opt}: {s} is not a number it can take"))
}

/// Two numbers with `sep` between them, as in --look 31.5,29.5 and --size 1600x1000.
fn pair<T: std::str::FromStr>(opt: &str, s: &str, sep: char) -> Result<(T, T), String> {
    match s.split_once(sep) {
        Some((a, b)) => Ok((number(opt, a)?, number(opt, b)?)),
        None => Err(format!("{opt}: {s} should be two numbers with {} between them", if sep == 'x' { "an x" } else { "a comma" })),
    }
}

/// A value that names something (a file, a directory, a sheet): it must be
/// there, and it is not the next option. `--load --size 800x600` would
/// otherwise take --size for the file to load.
fn named(opt: &str, s: String, what: &str) -> Result<String, String> {
    if s.trim().is_empty() {
        Err(format!("{opt} needs {what} after it"))
    } else if s.starts_with("--") {
        Err(format!("{opt} needs {what} after it, and {s} is another option: put the name between them (a name that begins with dashes is written ./{s})"))
    } else {
        Ok(s)
    }
}

/// Read the command line. An option that is not one is refused, with the
/// list of those there are, rather than dropped: a mistyped --sesaon would
/// otherwise run as if it had not been given. An empty error asks for the list.
/// A value that cannot be read is refused in the same way.
fn parse(v: &[String]) -> Result<Args, String> {
    let mut a = Args {
        line: v.to_vec(),
        run: "runs/landlords/run.bin".into(),
        year: None,
        shot: None,
        size: (1600, 1000),
        at: None,
        look_file: None,
        yaw: 0.0,
        pitch: shots::PLAY_PITCH,
        dist: None,
        frames: 40,
        wait: None,
        time: None,
        fps: None,
        measure: false,
        relief: 1.0,
        strip: None,
        pan: None,
        crop: None,
        tilt: true,
        views: Vec::new(),
        season: None,
        describe: None,
        probe: None,
        xray: false,
        bare: false,
        new: false,
        named_run: false,
        seed: 7,
        advance: 0,
        fresh: false,
        landfall: false,
        settled: false,
        switches: isostate_core::save::Switches::default(),
        island: isostate_core::island::Island::default(),
        load: None,
        save: None,
        keep: false,
        sandbox: false,
        showcase: false,
        go: None,
        town: None,
        list: false,
        places: false,
        wilds: false,
        to: None,
        pick: None,
        ground_debug: false,
        class_map: false,
        shots: None,
        land_shots: false,
        shots_compare: None,
        shots_note: String::new(),
        compare_shots: None,
        compare: None,
        lab: None,
        census: None,
        out: None,
        lab_tilt: false,
        loupe: 1,
        lab_turn: None,
        overlay: None,
        script: None,
    };
    let mut i = 0;
    while i < v.len() {
        let next = |i: usize| v.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value after it", v[i]));
        let opt = v[i].as_str();
        match opt {
            "--year" => { a.year = Some(number(opt, &next(i)?)?); i += 1; }
            "--shot" => { a.shot = Some(named(opt, next(i)?, "the name of a picture")?); i += 1; }
            "--size" => {
                a.size = pair(opt, &next(i)?, 'x')?;
                if a.size.0 == 0 || a.size.1 == 0 {
                    return Err(format!("{opt}: a picture needs a width and a height"));
                }
                i += 1;
            }
            "--at" => { a.at = Some(pair(opt, &next(i)?, ',')?); i += 1; }
            "--look" => {
                // a look file; two numbers are the point to look at, which --look used to mean
                let s = next(i)?;
                match s.split_once(',') {
                    Some((x, z)) if x.trim().parse::<f32>().is_ok() || z.trim().parse::<f32>().is_ok() => a.at = Some(pair(opt, &s, ',')?),
                    _ => a.look_file = Some(named(opt, s, "the name of a look file")?),
                }
                i += 1;
            }
            "--yaw" => { a.yaw = number(opt, &next(i)?)?; i += 1; }
            "--pitch" => { a.pitch = number(opt, &next(i)?)?; i += 1; }
            "--dist" => { a.dist = Some(number(opt, &next(i)?)?); i += 1; }
            "--frames" => { a.frames = number(opt, &next(i)?)?; i += 1; }
            "--wait" => { a.wait = Some(number(opt, &next(i)?)?); i += 1; }
            "--measure" => a.measure = true,
            "--fps" => {
                let w = next(i)?;
                a.fps = Some(pace::Cap::parse(&w).ok_or_else(|| format!("{opt}: {w} is not a cap: 30, 60 or screen"))?);
                i += 1;
            }
            "--relief" => {
                let r: f32 = number(opt, &next(i)?)?;
                let (lo, hi) = newland::RELIEF_RANGE;
                if !(lo..=hi).contains(&r) {
                    return Err(format!("{opt}: {r} is not a relief from {lo} to {hi}: how many times taller the hills are drawn"));
                }
                a.relief = r;
                i += 1;
            }
            "--time" => {
                let t: f32 = number(opt, &next(i)?)?;
                if t < 0.0 {
                    return Err(format!("{opt}: the water's clock is held at nought seconds or more, not {t}"));
                }
                a.time = Some(t);
                i += 1;
            }
            "--strip" => {
                let s = next(i)?;
                let (n, step) = s.split_once(',').ok_or_else(|| format!("{opt}: {s} should be how many moments and how many seconds apart, with a comma between them"))?;
                let (n, step): (usize, f32) = (number(opt, n)?, number(opt, step)?);
                if !(2..=STRIP_MOST).contains(&n) || step <= 0.0 {
                    return Err(format!("{opt}: a strip is 2 to {STRIP_MOST} moments, more than nought seconds apart (--strip 6,0.4)"));
                }
                a.strip = Some((n, step));
                i += 1;
            }
            "--pan" => {
                let c: f32 = number(opt, &next(i)?)?;
                if c == 0.0 {
                    return Err(format!("{opt}: the camera slides some cells a frame, to the right or (less than nought) to the left, not {c}"));
                }
                a.pan = Some(c);
                i += 1;
            }
            "--crop" => { a.crop = Some(Crop::parse(opt, &next(i)?)?); i += 1; }
            "--no-tilt" => a.tilt = false,
            "--new" => { a.new = true; a.fresh = true; }
            "--seed" => { a.seed = number(opt, &next(i)?)?; a.fresh = true; i += 1; }
            // (until 0.3.0 `--old-land` began a game on the first island and `--new-land` did nothing)
            "--old-land" | "--new-land" => return Err(format!("{opt} is no longer an option: {}", isostate_core::island::ONE_LAND)),
            "--landfall" => { a.landfall = true; a.new = true; a.fresh = true; }
            "--settled" => { a.settled = true; a.new = true; a.fresh = true; }
            "--island" => { a.island = a.island.and(&isostate_core::island::Island::parse(&next(i)?)?); a.new = true; a.fresh = true; i += 1; }
            "--load" => { a.load = Some(named(opt, next(i)?, "the name of a saved game")?); i += 1; }
            "--save" => { a.save = Some(named(opt, next(i)?, "the name of a file to keep the game in")?); i += 1; }
            "--keep" => a.keep = true,
            "--sandbox" => a.sandbox = true,
            "--showcase" => a.showcase = true,
            "--go" => { a.go = Some(next(i)?); a.showcase = true; i += 1; }
            "--probe" => { a.probe = Some(probe::Probe::parse(opt, &next(i)?)?); i += 1; }
            "--xray" => a.xray = true,
            "--bare" => a.bare = true,
            "--town" => { a.town = Some(named(opt, next(i)?, "a town's name")?); i += 1; }
            "--list" => { a.list = true; a.showcase = true; }
            "--places" => { a.places = true; a.showcase = true; }
            "--wilds" => { a.wilds = true; a.new = true; a.fresh = true; }
            "--advance" => { a.advance = number(opt, &next(i)?)?; i += 1; }
            "--to" => {
                let to = number(opt, &next(i)?)?;
                // refused here, before an island is made (a new game is under the game's rules)
                isostate_core::save::last_year_allowed(isostate_core::params::Rules::Game, to).map_err(|why| format!("{opt}: {why}; give a year in that range"))?;
                a.to = Some(to);
                i += 1;
            }
            "--pick" => { a.pick = Some(pair(opt, &next(i)?, ',')?); i += 1; }
            "--ground-debug" => a.ground_debug = true,
            "--class-map" => a.class_map = true,
            "--overlay" => {
                let w = next(i)?;
                if !overlay::is_word(&w) {
                    return Err(format!("{opt}: {w} is not a map view: {}", overlay::VIEWS_WORDS));
                }
                a.overlay = Some(w);
                i += 1;
            }
            "--script" => {
                let s = next(i)?;
                script::check(&s).map_err(|e| format!("{opt}: {e}"))?;
                a.script = Some(s);
                i += 1;
            }
            "--season" => { a.season = Some(number(opt, &next(i)?)?); i += 1; }
            "--shots" => { a.shots = Some(named(opt, next(i)?, "a directory")?); i += 1; }
            // (task C, the land) the same machinery as --shots, with the far views of the land
            "--land-shots" => { a.shots = Some(named(opt, next(i)?, "a directory")?); a.land_shots = true; i += 1; }
            "--shots-compare" => { a.shots_compare = Some(named(opt, next(i)?, "a directory")?); i += 1; }
            "--shots-note" => {
                // a line of text and not a name, so its refusal does not offer ./ in front of it
                let s = next(i)?;
                if s.starts_with("--") {
                    return Err(format!("{opt} needs a line of text after it, and {s} is another option: put the line between them"));
                }
                a.shots_note = named(opt, s, "a line of text")?;
                i += 1;
            }
            "--compare-shots" => {
                match (v.get(i + 1), v.get(i + 2)) {
                    (Some(x), Some(y)) => a.compare_shots = Some((named(opt, x.clone(), "two directories")?, named(opt, y.clone(), "two directories")?)),
                    _ => return Err(format!("{opt} needs two directories after it")),
                }
                i += 2;
            }
            "--compare" => {
                match (v.get(i + 1), v.get(i + 2)) {
                    (Some(x), Some(y)) => {
                        let (x, y) = (named(opt, x.clone(), "two pictures")?, named(opt, y.clone(), "two pictures")?);
                        // a third name, not an option, is where the difference is drawn
                        let diff = v.get(i + 3).filter(|d| !d.starts_with("--")).cloned();
                        i += 2 + diff.is_some() as usize;
                        a.compare = Some((x, y, diff));
                    }
                    _ => return Err(format!("{opt} needs two pictures after it")),
                }
            }
            "--lab" => { a.lab = Some(named(opt, next(i)?, "a sheet (or all, or list)")?); i += 1; }
            "--census" => { a.census = Some(named(opt, next(i)?, "a directory")?); i += 1; }
            "--out" => { a.out = Some(named(opt, next(i)?, "a directory")?); i += 1; }
            "--tilt" => a.lab_tilt = true,
            "--loupe" => { a.loupe = number::<u32>(opt, &next(i)?)?.clamp(1, 8); i += 1; }
            "--turn" => { a.lab_turn = Some(number(opt, &next(i)?)?); i += 1; }
            "--describe" => { a.describe = Some(pair(opt, &next(i)?, ',')?); i += 1; }
            "--view" => {
                // path,year,x,z,yaw,pitch,dist[,season][,words]: a number after dist is a season; a word
                // is a panel, a map overlay, or what the Markets panel shows
                let p: Vec<String> = named(opt, next(i)?, "a picture's name and its view")?.split(',').map(String::from).collect();
                // an empty value falls back; one that is not a number is refused
                let num = |j: usize| -> Result<Option<f32>, String> {
                    match p.get(j).map(|s| s.trim()) {
                        None | Some("") => Ok(None),
                        Some(s) => number(opt, s).map(Some),
                    }
                };
                let words: Vec<&String> = p.iter().skip(7).filter(|s| !s.is_empty() && s.parse::<f32>().is_err()).collect();
                // a word that is none of these is refused, and not read as no panel: a mistyped map
                // view would otherwise be taken of the plain map
                let known = |s: &str| s.starts_with("card:") || overlay::is_word(s) || ui::markets_word(s) || ui::Tab::parse(s).is_some() || s.eq_ignore_ascii_case("none");
                if let Some(w) = words.iter().find(|s| !known(s)) {
                    return Err(format!("{opt}: {w} is not a word a view takes: use a panel (markets, news, hand, rules, towns or none), a map view as for --overlay, or island or open:GOOD for the Markets panel"));
                }
                a.views.push(ShotSpec {
                    path: p.first().cloned().unwrap_or_else(|| "shot.png".into()),
                    year: num(1)?.map(|y| y as i32),
                    look: match (num(2)?, num(3)?) { (Some(x), Some(z)) => Some((x, z)), _ => None },
                    yaw: num(4)?.unwrap_or(0.0),
                    pitch: num(5)?.unwrap_or(shots::PLAY_PITCH),
                    dist: num(6)?,
                    season: p.iter().skip(7).find_map(|s| s.parse::<f32>().ok()),
                    card: words.iter().find_map(|s| s.strip_prefix("card:").map(str::to_owned)),
                    tab: words.iter().find(|s| !s.starts_with("card:") && !overlay::is_word(s) && !ui::markets_word(s)).map(|s| ui::Tab::parse(s)),
                    overlay: words.iter().find(|s| overlay::is_word(s)).map(|s| s.to_string()),
                    markets: words.iter().find(|s| ui::markets_word(s)).map(|s| s.to_string()),
                });
                i += 1;
            }
            "--help" | "-h" => return Err(String::new()),
            s if !s.starts_with('-') => { a.run = s.to_string(); a.named_run = true; }
            s => return Err(format!("{s} is not an option")),
        }
        i += 1;
    }
    if !a.named_run || a.load.is_some() {
        a.new = true;
    }
    if a.sandbox && !a.new {
        eprintln!("--sandbox changes a game by hand, and {} is a recorded history with no simulation behind it: it is opened as it was recorded", a.run);
    }
    if let (true, Some(file)) = (a.landfall, &a.load) {
        return Err(format!("--landfall starts a new game, and --load goes on with one: a saved game opens as it was left, from the start it was begun with, so leave --landfall out to go on with {file}"));
    }
    if let (true, Some(file)) = (a.settled, &a.load) {
        return Err(format!("--settled starts a new game, and --load goes on with one: a saved game opens as it was left, from the start it was begun with, so leave --settled out to go on with {file}"));
    }
    if a.settled && a.landfall {
        return Err("--settled and --landfall are two starts: a new game begins from one of them, or from neither, half settled".to_string());
    }
    if let (false, Some(file)) = (a.island.plain(), &a.load) {
        return Err(format!("--island makes a new island, and --load goes on with one: a saved game opens as it was left, on the island it was made with, so leave --island out to go on with {file}"));
    }
    // the island's settings are tried on the start asked for now, before an island is made for a range no game can have
    if !a.island.plain() {
        let mut p = isostate_core::save::params(isostate_core::params::Rules::Game, a.seed);
        isostate_core::landfall::set_start(&mut p, start_word(a.landfall, a.settled))?;
        a.island.check(&p).map_err(|why| format!("--island: {why}"))?;
    }
    // options that only mean something beside another say so, rather than being passed over in silence
    if a.lab.is_none() && (a.out.is_some() || a.lab_tilt || a.loupe != 1 || a.lab_turn.is_some()) {
        eprintln!("--out, --tilt, --turn and --loupe go with --lab and do nothing without it");
    }
    if a.script.is_some() && (a.shots.is_some() || a.shot.is_some() || !a.views.is_empty()) {
        // a scripted run takes its own pictures, where its steps say
        eprintln!("--script takes pictures with its shot:PATH step: --view, --shot and --shots are passed over beside it");
        a.shots = None;
    }
    if a.strip.is_some() && a.script.is_some() {
        return Err("--strip is for --shot, --view and --shots: a script takes its moments with time:SECONDS and shot:PATH steps".into());
    }
    if a.pan.is_some() && a.strip.is_none() {
        return Err("--pan slides the camera while a strip is taken: give --strip N,STEP with it".into());
    }
    if a.measure && (a.script.is_some() || a.shots.is_some() || a.shot.is_some() || !a.views.is_empty()) {
        return Err("--measure measures the frames of a window someone would play in: it does not go with --script, --shot, --view or --shots".into());
    }
    if (a.strip.is_some() || a.crop.is_some()) && a.shot.is_none() && a.views.is_empty() && a.shots.is_none() && a.script.is_none() {
        return Err("--strip and --crop shape the pictures this run takes: give --shot, --view or --shots with them (or --crop with --script)".into());
    }
    if let Some(Crop::At(x, y, ..)) = a.crop {
        if x >= a.size.0 || y >= a.size.1 {
            return Err(format!("--crop: {x},{y} lies outside a picture of {} by {} (--size)", a.size.0, a.size.1));
        }
    }
    if a.shots.is_none() && (a.shots_compare.is_some() || !a.shots_note.is_empty()) {
        eprintln!("--shots-compare and --shots-note go with --shots and do nothing without it (two sets already shot are compared with --compare-shots A B)");
    }
    if a.shots.is_some() {
        // the standard shots run from the first year to the last, so play the whole game first
        a.advance = usize::MAX - 1;
        // and that game ends in 1900, so that the standard pictures and their time are as they were
        if a.to.is_some_and(|y| y != isostate_core::save::content_last_year(isostate_core::params::Rules::Game)) {
            eprintln!("--shots plays a game to 1900 for the standard pictures: --to is passed over beside it");
        }
        a.to = Some(isostate_core::save::content_last_year(isostate_core::params::Rules::Game));
    }
    // a last year is chosen when a game is begun: a save keeps its own, and a recorded run is what it is
    if a.to.is_some() && a.shots.is_none() && (a.load.is_some() || !a.new) {
        eprintln!("--to is for a new game: {} keeps the last year it has", a.load.as_deref().unwrap_or(&a.run));
    }
    // what was asked for is settled: from here `a.sandbox` says a live game opens (a
    // recorded run is not changed by hand; the family game went with 0.6.0)
    a.sandbox = a.new;
    Ok(a)
}

/// Whether nobody is at the run the command line asks for: it takes pictures, describes or probes
/// what is drawn, or runs a script.
fn nobody_at_it(a: &Args) -> bool {
    a.shots.is_some() || a.shot.is_some() || !a.views.is_empty() || a.describe.is_some() || a.probe.is_some() || a.class_map || a.script.is_some()
}

/// The game the command line asks for, as `live::start` is to begin it or go
/// on with it. The Opening says the rest (`plain`, `keeping`): a plain start
/// goes on with the planet's session (`saves::session`), and any other start
/// makes the region anew and keeps it there.
/// The start's word (`isostate_core::landfall::STARTS`) a new game is begun from: landfall,
/// the island settled whole, or the game's own, half settled.
pub fn start_word(landfall: bool, settled: bool) -> &'static str {
    if landfall {
        "landfall"
    } else if settled {
        "settled"
    } else {
        isostate_core::landfall::STARTS[0]
    }
}

fn opening(a: &Args) -> live::Opening {
    // the standard shots are pictures too
    let pictures = !a.views.is_empty() || a.shot.is_some() || a.describe.is_some() || a.class_map || a.shots.is_some();
    live::Opening {
        seed: a.seed,
        save_every: None,
        advance: a.advance,
        load: a.load.clone(),
        save: a.save.clone(),
        fresh: a.fresh,
        // a scripted run is a check, not the player's game: it goes on with an autosave only
        // when ISOSTATE_SAVES names the folder to look in
        shots: pictures || (a.script.is_some() && std::env::var_os("ISOSTATE_SAVES").is_none_or(|v| v.is_empty())),
        // and, like a run that takes pictures, it writes no game unless --save names the place; nor
        // does a report of the land (--wilds), which would else write over the planet's session
        unattended: pictures || a.script.is_some() || a.wilds,
        keep: a.keep,
        landfall: a.landfall,
        settled: a.settled,
        switches: a.switches,
        island: a.island.clone(),
        // every new game runs to 2050 unless --to says otherwise (and --shots plays to 1900)
        to: Some(a.to.unwrap_or(isostate_core::save::LATEST_YEAR)),
    }
}

// ------------------------------------------------------------------ resources and markers

/// The run and what is made from it once. Shared, so a year's scenery can be
/// built on another thread from the same data; a live game changes the run
/// and the plots between years, copying them only if a build still holds them.
#[derive(Resource)]
struct Data {
    r: Arc<Replay>,
    g: Arc<Ground>,
    slots: Arc<scatter::Slots>,
    cen: Arc<Vec<(f32, f32)>>,
    /// the years are being simulated as we watch, not read from a file
    live: bool,
    /// the year that came last on its way into the run off the main thread, with its works'
    /// ground (`game::pump`): until it is in, no scenery is built and no next year is read
    arriving: Option<bevy::tasks::Task<game::Arrived>>,
}

impl Data {
    /// The last year there is anything to show for.
    fn latest(&self) -> usize {
        self.r.filled.clamp(1, self.r.ny) - 1
    }
}

#[derive(Resource)]
struct Handles {
    /// the year's land mix per cell, read by the ground shader
    year_cells: Handle<Image>,
    /// (task C, the land) the year's wood and heath as smooth fields, read by the ground shader
    year_field: Handle<Image>,
    /// the year's trees summed into the canopy they are far off (canopy.rs), read by the ground shader
    year_canopy: Handle<Image>,
    /// on a planet's land, how far each spot is the woods' floor and how far the open ground, by
    /// where the year's trees stand (`scatter::YearMeshes::floors`), read by the ground shader
    year_floors: Handle<Image>,
    /// a year's meshes, one to each of the table's list (`year::list`)
    meshes: Vec<Handle<Mesh>>,
    /// the entities that draw them, and their pieces (`handover::feed`)
    drawers: handover::Drawers,
}

#[derive(Resource)]
struct Timeline {
    t: f32,
    built: Option<usize>,
    playing: bool,
    speed: f32,
}

#[derive(Resource)]
struct Orbit {
    target: Vec3,
    yaw: f32,
    /// the tilt asked for: by the player's right button, a picture, a script or a flight
    pitch: f32,
    dist: f32,
    /// the least tilt the ground lets the camera's eye stand at (`eye_floor`, kept by
    /// `camera_input` in play and nought for pictures): the view is drawn at the greater
    floor: f32,
}

impl Orbit {
    /// The tilt the view is drawn at: the one asked for, or more where the ground behind would
    /// rise over the eye (round 47).
    fn tilt(&self) -> f32 {
        self.pitch.max(self.floor)
    }
}

#[derive(Resource)]
struct ShotPlan {
    views: Vec<ShotSpec>,
    index: usize,
    image: Handle<Image>,
    frames: u32,
    countdown: u32,
    capturing: u32,
    /// the longest a picture waits for the renderer's shaders, in seconds (`--wait`)
    wait: f32,
    default_dist: f32,
    default_look: (f32, f32),
    default_season: Option<f32>,
    /// each picture as moments of the water: how many, how many seconds apart, from what moment
    strip: Option<(usize, f32, f32)>,
    /// a strip taken while the camera slides sideways, this many cells a frame (`--pan`)
    pan: Option<f32>,
    /// how far the camera has slid so far, and over how many frames
    slid: (f32, u32),
    /// the part of each picture kept
    crop: Option<Crop>,
    /// the moment of the strip to be taken next, and those taken, as they come back
    moment: usize,
    taken: std::sync::Arc<std::sync::Mutex<Vec<Option<Image>>>>,
}

/// A piece of news shown as it happens. It carries its own words: the list
/// of news is sorted again whenever a live game adds to it, so a place in
/// that list does not stay the same item.
#[derive(Clone, Debug, PartialEq)]
struct Toast {
    kind: String,
    title: String,
    /// the square the news is about, if it is about one: a click on the toast goes there (Lexi 3)
    cell: Option<usize>,
    /// what stands over it beside its kind: the month it is dated in
    when: String,
    /// when it went up, in seconds since the app started
    since: f32,
}

#[derive(Resource, Default)]
struct Toasts {
    shown: Vec<Toast>,
    /// where the clock stood, as the news is dated, when the news was last looked through
    last: Option<f32>,
    /// how many items of news there were then: those that have come since are new
    known: usize,
    /// something was put up from elsewhere, and the box is to be drawn again
    fresh: bool,
}

impl Toasts {
    /// Put up a line that is not news of the island: what became of the player's orders.
    fn say(&mut self, kind: &str, title: &str, when: &str, now: f32) {
        self.shown.push(Toast { kind: kind.to_string(), title: title.to_string(), cell: None, when: when.to_string(), since: now });
        self.fresh = true;
    }
}

/// The major news to go up as toasts when the clock has moved from `from` to
/// `to` (both as the news is dated, in years): what is dated in between, each
/// item in its month; and what has only now come from the simulation (`known`
/// is how many items there were before) though its date is already past, as
/// most of a year's news does at the year's end, if it is no more than a year old.
fn news_toasts(events: &[replay::Event], from: f32, to: f32, known: usize, now: f32) -> Vec<Toast> {
    events
        .iter()
        .filter(|e| e.major() && e.year <= to && (e.year > from || (e.seq >= known && e.year > to - 1.0)))
        .map(|e| Toast { kind: e.kind.clone(), title: e.title.clone(), cell: e.cell.and_then(|c| usize::try_from(c).ok()), when: clock::news_month(e.year), since: now })
        .collect()
}

/// The interface's font: one for the whole run, made as the program begins. (Each font made
/// anew keeps its letters' pictures and its place in the text system for as long as the program
/// runs, so a font made for each game would grow the memory by each.)
#[derive(Resource)]
struct UiFont(Handle<Font>);

#[derive(Resource)]
struct Tilt(bool);

/// The leaves of one group of the broadleaf trees, shown while that group is
/// in leaf, and its bare limbs, shown while it is not.
// (each is Clone, so that an entity that draws a piece of a year's mesh is made as a twin of the
// first: `handover::feed`)
#[derive(Component, Clone)]
struct Leaves(usize);

#[derive(Component, Clone)]
struct BareLimbs(usize);

/// What is green all year of the trees and bushes: conifers, gorse, yews.
#[derive(Component, Clone)]
struct Evergreen;

/// Leaves or bare limbs that go by a real place's year and not the island's (the showcase's
/// Örnsköldsvik: `showcase::wilds`): they show as the island's do at `Leafing::island_phase`, and
/// the leaves have a material of their own, tinted so (`own_leaves`). A planet's land's go by its
/// few years of the leaves, a group of the broadleaves to each (conditions.rs `LeafYears`).
#[derive(Component, Clone)]
struct OwnYear(living::Leafing);

/// Materials that change with the seasons.
#[derive(Resource)]
struct SeasonMats {
    terrain: Handle<terrain::GroundMaterial>,
    trees: Handle<tree_fade::TreeMaterial>,
    rivers: Handle<cut::CutStandard>,
    /// what houses and works are drawn in, and the yards and ponds that lie flat round
    /// them: winter lies on both (`built.rs`)
    built: [Handle<built::BuiltMaterial>; 2],
    smoke: Handle<cut::CutStandard>,
    /// fixed phase of the year for stills (0 = midwinter, 0.5 = midsummer)
    forced: Option<f32>,
}

/// Draw the ground as flat class colours with nothing on it (`--ground-debug`).
#[derive(Resource)]
struct GroundDebug(bool);

#[derive(Component)]
struct GroundMesh;

#[derive(Component)]
struct Sun;

#[derive(Component)]
struct MainCam;
#[derive(Component)]
struct ToastBox;
#[derive(Component)]
struct TownLabel(usize);
/// The name on a town's label, which a click picks the town by.
/// The figure the map view's Labels row writes under a town's name.
#[derive(Component)]
struct LabelFigure;

#[derive(Component)]
struct LabelPill(usize);
#[derive(Component)]
struct InspectPanel;
/// The lines of the inspector under its title, which scroll when they are more than its room.
#[derive(Component)]
pub struct InspectBody;

/// The rolling stock's meshes (stock.rs), each van colour's its own, the couplings', and the
/// material they share.
#[derive(Resource)]
struct TrainAssets {
    engine: Handle<Mesh>,
    tender: Handle<Mesh>,
    coal: Handle<Mesh>,
    vans: Vec<Handle<Mesh>>,
    carriage: Handle<Mesh>,
    coupling: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
}

impl TrainAssets {
    fn new(lk: &look::Look, meshes: &mut Assets<Mesh>, mat: Handle<StandardMaterial>) -> TrainAssets {
        let mut add = |k: stock::Kind| meshes.add(meshkit::into_mesh(stock::mesh(k, lk)));
        let vans = (0..lk.vehicles.wagons.len().max(1)).map(|c| add(stock::Kind::Van(c as u8))).collect();
        TrainAssets {
            engine: add(stock::Kind::Engine),
            tender: add(stock::Kind::Tender),
            coal: add(stock::Kind::Coal),
            vans,
            carriage: add(stock::Kind::Carriage),
            coupling: meshes.add(meshkit::into_mesh(stock::coupling_mesh(lk))),
            mat,
        }
    }

    fn mesh_of(&self, k: stock::Kind) -> Handle<Mesh> {
        match k {
            stock::Kind::Engine => self.engine.clone(),
            stock::Kind::Tender => self.tender.clone(),
            stock::Kind::Coal => self.coal.clone(),
            stock::Kind::Van(c) => self.vans[c as usize % self.vans.len()].clone(),
            stock::Kind::Carriage => self.carriage.clone(),
        }
    }
}

/// The year's railway lines, and where they meet (`trains::joins`).
#[derive(Resource, Default)]
struct Rails(Vec<trains::TrainPath>, trains::Joins);

/// A train: where its engine's nose is, on which line and how far along it, going which way and
/// how fast; its vehicles, the engine first (stock.rs), and the entities that draw them and the
/// couplings between them; and the track behind its nose they stand on (`trains::Trail`).
#[derive(Component)]
struct Train {
    path: usize,
    s: f32,
    dir: f32,
    speed: f32,
    /// its own number, for the junctions it chooses at, and how many it has come to
    seed: u32,
    legs: u32,
    /// how long it still waits at a terminus, in seconds, and whether it turns about when it has
    turn: bool,
    wait: f32,
    consist: Vec<stock::Kind>,
    bodies: Vec<Entity>,
    couplings: Vec<Entity>,
    trail: trains::Trail,
    /// whether its vehicles are drawn: not while it is out of the main camera's view or too small
    /// in it to make out (`trains::View`), when they are not placed either, but it goes on all
    /// the same (`move_trains`)
    shown: bool,
}

/// A vehicle of a train, or a coupling, drawn: it goes with its train (`Train`).
#[derive(Component)]
struct TrainPart;

/// How long a train waits at a terminus before it turns back, in seconds.
const TERMINUS_WAIT: f32 = 2.0;
#[derive(Component)]
struct InspectText;
#[derive(Component)]
struct InspectTitle;

/// What the player clicked on last.
#[derive(Resource, Default)]
struct Picked {
    what: Option<Pick>,
    press: Option<Vec2>,
    moved: f32,
    /// raised by one at every click that sets `what`, so that a tool in hand
    /// (sandbox.rs) can tell a click from a pick that stays as it was
    stamp: u32,
    /// where on the ground the click that set `what` fell, if it was a click
    /// on the map: a tool that takes a point (sandbox.rs) takes it there,
    /// whatever thing stands on it
    at: Option<(f32, f32)>,
}

impl Picked {
    /// Whether the left button was let go this frame as a click and not a drag (`CLICK_SLOP`),
    /// having been pressed on the map (`pick`, `follow::click`).
    fn left_click(&self, buttons: &ButtonInput<MouseButton>) -> bool {
        buttons.just_released(MouseButton::Left) && self.press.is_some() && self.moved <= CLICK_SLOP
    }
}

/// What a click picks (pick.rs): a thing, never a square.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pick {
    Firm(usize),
    Town(usize),
    /// a quarry, a clay pit or a mine at work, by its pit head's cell and its kind (`replay::Working`)
    Pit { cell: usize, class: u8 },
    /// a spot in open country, which stands for the country of its market town; `cell` is the
    /// simulation's 2 km cell under it, which is what an edit or a question to the simulation names
    Place { x: f32, z: f32, cell: usize },
}

// (the bytes the program's code holds, counted: diagnostics::in_use)
#[global_allocator]
static ALLOCATOR: diagnostics::Counted = diagnostics::Counted;

static FREDOKA: &[u8] = include_bytes!("../assets/fonts/Fredoka.ttf");

fn main() {
    // a run nobody is at, with no folder named for it, keeps out of the player's own: before
    // anything below reads or writes there (saves.rs, `aside`)
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    if let Some((files, planets)) = saves::aside(&command_line(), var, &std::env::temp_dir()) {
        eprintln!("Nobody is at this run and ISOSTATE_SAVES names no folder: it keeps its files in {} and its planets in {}, not in the player's own folder.", files.display(), planets.display());
        // (the planets then go where the core keeps them with no folder set: `globeland::cache_dir`)
        saves::keep_aside(files);
    }
    if std::env::var_os("ISOSTATE_WATCH_BIG").is_some() {
        diagnostics::watch_big();
    }
    let t_start = std::time::Instant::now();
    // the threads that build a year's scenery off the frame (rayon's own pool) leave two of the
    // machine's threads to the window's main and render threads, and stand ahead of the year's,
    // which are behind them all (`scenery_ahead`)
    let machine = isostate_core::threads::processors();
    let _ = rayon::ThreadPoolBuilder::new().num_threads(machine.saturating_sub(2).max(1)).start_handler(|_| scenery_ahead()).build_global();
    console::take_words();
    // the planets of pieces of a globe are kept beside the saved games, unless the environment says where
    if std::env::var_os("ISOSTATE_GLOBE_CACHE").is_none_or(|d| d.is_empty()) && !saves::kept_aside() {
        isostate_core::globeland::set_cache_dir(saves::folder().join("planets"));
    }
    // a marked version carries the first game's planet beside the program, so that it does not wait
    if let Some(dir) = carried::folder() {
        isostate_core::globeland::set_carried_dir(dir.clone());
        isostate_planet::set_carried_dir(dir);
    }
    // the release kit asks for the planets a version carries, and nothing else is done
    match carried::asked(&command_line()).map(|dir| dir.map(|d| carried::carry(&d))) {
        Ok(None) => {}
        Ok(Some(Ok(()))) => std::process::exit(0),
        Ok(Some(Err(e))) | Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
    // nothing on the command line: the start page, in the window the game will be played in
    match start_page::asked() {
        Ok(Some(asked)) => {
            // (its window, where somebody is at it, begins the sitting's log: diagnostics.rs)
            if matches!(asked.mode, start_page::Mode::Window) {
                diagnostics::begin("the start page");
            }
            std::process::exit(diagnostics::end(run(Start::Page(asked, t_start))))
        }
        Ok(None) => {}
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            std::process::exit(2);
        }
    }
    let args = parse_args();
    if let Some((a, b, diff)) = &args.compare {
        // no island and no window: two pictures, compared as numbers
        let read = |p: &str| shots::load_rgba(std::path::Path::new(p));
        match (read(a), read(b)) {
            (Ok((wa, ha, pa)), Ok((wb, hb, pb))) if (wa, ha) == (wb, hb) => {
                let c = shots::changes(wa, ha, &pa, &pb);
                println!("{a} against {b}, {wa} by {ha}: {}", c.said());
                if let Some(d) = diff {
                    match shots::compare(std::path::Path::new(a), std::path::Path::new(b), std::path::Path::new(d)) {
                        Ok(_) if c.any > 0 => println!("the difference, sixteen times over: {d}"),
                        Ok(_) => println!("no difference to draw: {d} is not written"),
                        Err(e) => eprintln!("{e}"),
                    }
                }
                std::process::exit(if c.any == 0 { 0 } else { 1 });
            }
            (Ok((wa, ha, _)), Ok((wb, hb, _))) => {
                eprintln!("--compare: the sizes differ, {wa} by {ha} and {wb} by {hb}");
                std::process::exit(2);
            }
            (Err(e), _) | (_, Err(e)) => {
                eprintln!("--compare: {e}");
                std::process::exit(2);
            }
        }
    }
    if let Some((a, b)) = &args.compare_shots {
        // no island and no window: two sets of pictures, compared
        let same = shots::compare_sets(a, b);
        std::process::exit(if same { 0 } else { 1 });
    }
    if let Ok(list) = std::env::var("ISOSTATE_COMPARE_CLASSES") {
        // no island and no window: --ground-debug shots against their --class-map
        let mut same = true;
        for shot in list.split(';').filter(|s| !s.is_empty()) {
            match shots::compare_classes(std::path::Path::new(shot)) {
                Ok((line, ok)) => {
                    eprintln!("{line}");
                    same &= ok;
                }
                Err(e) => {
                    eprintln!("{e}");
                    same = false;
                }
            }
        }
        std::process::exit(if same { 0 } else { 1 });
    }
    // the look first, so a slip in a look file is told at once
    let look = match look_of(&args) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    if let Some(dir) = args.census.clone() {
        // no window: games played to their end, and what their scenery builds counted
        let seeds = if args.fresh { vec![args.seed] } else { census::SEEDS.to_vec() };
        match census::run(std::path::Path::new(&dir), &seeds) {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
    if let Some(sheet) = args.lab.clone() {
        // no island and no game: contact sheets of the generators
        let code = lab::run(lab::LabArgs { sheet, out: args.out.clone(), size: args.size, season: args.season, tilt: args.lab_tilt, loupe: args.loupe, turn: args.lab_turn }, look);
        std::process::exit(code);
    }
    // a run somebody is at keeps the sitting's log from here (diagnostics.rs): not the tools above,
    // nor a run that takes pictures or runs a script, nor the showcase's lists
    if !nobody_at_it(&args) && !args.places && !args.list && !args.wilds {
        diagnostics::begin(if args.showcase { "the showcase" } else if args.new { "a game" } else { "a recorded run" });
    }
    // the game made before the program's window opens, as the command line asks for it; the start
    // page makes its games in the window, as the program's Loading (loading.rs)
    let game = match prepare(&args, Some(look)) {
        Ok(g) => g,
        Err(stop) => std::process::exit(diagnostics::end(stop.code)),
    };
    // a measuring tool asked for by an environment variable, on the game as it opens (frames.rs)
    frames::chunk_tool(&game.data, &game.look);
    std::process::exit(diagnostics::end(run(Start::Game(Box::new(game)))))
}

/// The look a game is drawn in: the standard one, or with a look file laid over it, or the x-ray's.
/// (The showcase reads a look.toml beside the game, if there is one, so a colour can be tried.)
fn look_of(args: &Args) -> Result<Arc<Look>, String> {
    let look_file = args.look_file.clone().or_else(|| if args.showcase { showcase::look_file() } else { None });
    let look = if args.xray || look_file.is_some() { Look::with(look_file.as_deref(), args.xray)? } else { Look::standard() };
    Ok(Arc::new(look))
}

/// Why a game was not made: what the program ends with, and what the start
/// page says (None for a tool that did its work and stopped, which said so).
#[derive(Debug)]
struct Stopped {
    code: i32,
    said: Option<String>,
}

impl Stopped {
    fn because(code: i32, why: impl Into<String>) -> Stopped {
        let why = why.into();
        eprintln!("{why}");
        Stopped { code, said: Some(why) }
    }

    fn done() -> Stopped {
        Stopped { code: 0, said: None }
    }
}

/// A game made and ready to be shown: everything the program's window needs
/// to put it on screen as it begins (`install`). Made before the window
/// opens for a game the command line asks for, and on a thread of its own
/// while the window shows the Loading (loading.rs) for one begun on the page.
pub struct Prepared {
    data: Data,
    live: Option<live::Live>,
    showing: Option<showcase::stage::Showcase>,
    look: Arc<Look>,
    orbit: Orbit,
    picked: Picked,
    timeline: Timeline,
    season0: SeasonClock,
    forced: Option<f32>,
    tilt: bool,
    ground_debug: bool,
    overlay: overlay::MapOverlay,
    about: note::About,
    sandbox: bool,
    /// the water held still (`--time`), and for a strip from its first moment
    water: Option<f32>,
    handover: handover::Pace,
    /// the pictures a run nobody is at takes, and the sheet of the standard shots
    shots: Option<ShotPlanArgs>,
    sheet: Option<shots::Sheet>,
    /// the command line the game was begun with, for Begin again (game.rs)
    args: Vec<String>,
    /// opened from the start page's list of saved games (game.rs `welcome`)
    pub from_menu: bool,
    // what the program's window is made of, for a game the command line asks for
    headless: bool,
    size: (u32, u32),
    fps: Option<pace::Cap>,
    measure: bool,
    script: Option<String>,
    crop: Option<Crop>,
    bare: bool,
}

/// The game's command line read, and the game made, laid out and ready to be
/// shown. Every step that stopped the program before the window opened says
/// so in `Stopped`; the tools that print what they find and stop
/// (`--describe`, `--probe`, `--class-map`, the showcase's lists, the
/// measuring tools of newland.rs and the rest) do their work here.
fn prepare(args: &Args, look: Option<Arc<Look>>) -> Result<Prepared, Stopped> {
    let look = match look {
        Some(l) => l,
        None => look_of(args).map_err(|e| Stopped::because(1, e))?,
    };
    // (before any ground is made: everything is laid on the heights it was made at)
    newland::set_relief(args.relief);
    // a map view whose good a game will not have is refused before its island is made: the
    // goods are the rules' own (those of a saved game, or the game's for a new one). A recorded
    // run's goods are known once it is read, which is quick, and are checked then.
    if args.new {
        let rules = isostate_core::params::Rules::Game;
        // (with the production tree laid as the rules lay it: town gas and beer are the tree's goods)
        let c = isostate_core::tree::content(&rules.params(), rules.content()).unwrap_or_else(|_| rules.content());
        let goods: Vec<replay::Good> = c.good_name.iter().zip(&c.good_label).map(|(name, label)| replay::Good { name: name.clone(), label: label.clone(), weight: None, price: None, begins: None }).collect();
        refuse_map_views(args, |w| overlay::complaint_among(w, &goods)).map_err(|e| Stopped::because(2, e))?;
    }
    let t0 = std::time::Instant::now();
    loading::say("Beginning", 0.05);
    let mut showing = None;
    let (r, live) = if args.showcase {
        let (map, from) = showcase::map();
        let fair = showcase::fair::plan(&map, &look.palette);
        eprintln!("the showcase island, from {from}: {} sheets in {} districts", fair.blocks.len(), fair.districts.len());
        if fair.overflow() > 0.0 {
            eprintln!("showcase: the fair reaches {:.1} cells past the map's D ground", fair.overflow());
        }
        let r = showcase::replay(&map, &fair);
        // (the places of the water bay: a real place's mark names its land, which has a label of its own)
        let names = map.names.iter().filter(|(_, name)| !fair.wilds.iter().any(|w| &w.name == name)).map(|(k, name)| (Vec2::new(((k % map.fw) as f32 + 0.5) / 4.0, ((k / map.fw) as f32 + 0.5) / 4.0), name.clone())).collect();
        let mut show = showcase::stage::Showcase::new(Arc::new(fair), names, from);
        if let Some(season) = args.season {
            show.season = season.rem_euclid(1.0);
        }
        showing = Some(show);
        (r, None)
    } else if args.new {
        let opening = opening(args);
        // a check may write a session, but never among the player's own saved games
        if let Some(why) = opening.keep_refused(std::env::var_os("ISOSTATE_SAVES").is_some_and(|v| !v.is_empty())) {
            return Err(Stopped::because(1, format!("the game could not start: {why}")));
        }
        match live::start(&opening) {
            Ok((r, l)) => (r, Some(l)),
            Err(e) => return Err(Stopped::because(1, format!("the game could not start: {e}"))),
        }
    } else {
        if args.save.is_some() {
            eprintln!("--save is for a game: {} is a recorded run, and nothing is saved", args.run);
        }
        match replay::load(&args.run) {
            Ok(r) => (r, None),
            Err(e) => {
                // how to make a run is the answer to a file that is not there, not to one that is damaged
                let how = if !std::path::Path::new(&args.run).exists() { "\nMake a run first, for example:\n  cargo run --release -p isostate-core -- run --seed 7 --out runs/rust7\nor start a new game with --new" } else { "" };
                return Err(Stopped::because(1, format!("{e}{how}")));
            }
        }
    };
    loading::say("Laying the ground", 0.75);
    // the relief is the new land's: the old kind of island is drawn as it always was
    if r.land.is_none() {
        newland::set_relief(1.0);
    }
    let mut g = world::build_ground(&r);
    if let Some(show) = &showing {
        // the swatches squared, and the land of biomes' and the real places' ground from their
        // conditions
        showcase::lay_ground(&show.fair, &mut g, &r, &look);
        // the report of the real places asks for nothing more of the ground than that
        if args.places {
            print!("{}", showcase::report::places(&show.fair, living::Catalogue::standard(), &look, &g));
            return Err(Stopped::done());
        }
    } else if let Some(cells) = r.land.as_ref().and_then(|l| l.living.clone()) {
        // a game played on a planet: its land's conditions from what the core made each of its
        // cells of, and its kinds of ground worked out over all of it (Pink 4)
        let cat = living::Catalogue::standard();
        g.conditions = world::timed("the land's conditions", || conditions::of_land(&cells, g.w, g.h, cat));
        // and each cell's river whose floods reach it, of those whose stages the field keeps
        if let Some(one) = &g.one {
            let kept = g.conditions.stages.len() as u32;
            g.conditions.floods = one.water.cell_rivers().into_iter().map(|l| if l <= kept { l } else { 0 }).collect();
        }
        g.sites = world::timed("the land's kinds of ground", || sites::SiteGrid::over_field(&g));
        eprintln!("the land's conditions: {} places over {} cells, at {:.2} times the steps, the lineages told in {} steps", g.conditions.places.len(), g.conditions.cells.iter().flatten().count(), g.conditions.coarse, g.conditions.lineage_steps);
        if args.wilds {
            print!("{}", land_report::of(&g, cat));
            return Err(Stopped::done());
        }
        // and what its waters do: how many of its cells a river's floods reach, the tides cover,
        // or lie on a hardpan or the forest-steppe's, as far as their places say
        let laid: Vec<&living::Place> = g.conditions.cells.iter().flatten().map(|&(k, _)| &g.conditions.places[k]).collect();
        eprintln!(
            "the land's waters: {} rivers' stages, floods reaching {} cells, tides covering {}, hardpan under {:.0} and forest-steppe on {:.0}",
            g.conditions.stages.len(),
            g.conditions.floods.iter().filter(|&&l| l > 0).count(),
            laid.iter().filter(|p| p.tides).count(),
            laid.iter().map(|p| p.pan).sum::<f32>(),
            laid.iter().map(|p| p.steppe).sum::<f32>(),
        );
        if timing() {
            // (and how much of the land goes under them, read four by four to a cell)
            use rayon::prelude::*;
            let n = 4;
            let under: Vec<usize> = (0..g.w * g.h)
                .into_par_iter()
                .map(|c| (0..n * n).filter(|&s| sites::flooded(&g, (c % g.w) as f32 + ((s % n) as f32 + 0.5) / n as f32, (c / g.w) as f32 + ((s / n) as f32 + 0.5) / n as f32)).count())
                .collect();
            let mut most: Vec<usize> = (0..g.w * g.h).filter(|&c| under[c] > 0).collect();
            most.sort_by_key(|&c| std::cmp::Reverse(under[c]));
            let km2 = |s: usize| s as f32 * 4.0 / (n * n) as f32;
            let at: Vec<String> = most
                .iter()
                .take(5)
                .map(|&c| {
                    let (x, z) = ((c % g.w) as f32 + 0.5, (c / g.w) as f32 + 0.5);
                    let high = g.conditions.stages_at(x, z).map_or(0, |s| (0..12).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap_or(0) + 1);
                    format!("({x}, {z}) {:.1} km² high in month {high}", km2(under[c]))
                })
                .collect();
            eprintln!("timing floods: {:.1} km² of the land goes under its rivers' floods in the year, the most in cells {}", km2(under.iter().sum()), at.join(", "));
        }
    }
    loading::say("Finding places for the scenery", 0.85);
    let mut slots = scatter::make_slots(&r, &g);
    if let Some(show) = &showing {
        // nothing of the island's own grows on the fair's plinths
        showcase::fair::clear(&show.fair, &mut slots, r.w);
    }
    let cen = network::centres(&r);
    // everything at the showcase with a name, and where it is, now that the towns are placed
    if let Some(show) = showing.as_mut() {
        let towns: Vec<(String, Vec2)> = r.header.towns.iter().take(r.n_towns).map(|t| (t.name.clone(), Vec2::new(cen[t.node].0, cen[t.node].1))).collect();
        show.found = showcase::find::everything(&show.fair, &show.names, &towns);
        if args.list {
            println!("Everything at the showcase, from {}; where, in cells (x across, z down): its middle, and its size", show.from);
            print!("{}", showcase::find::list(&show.found));
            return Err(Stopped::done());
        }
    }
    // a measuring tool asked for by an environment variable (newland.rs, plan.rs, rails.rs) does its work, and that is all
    if newland::maybe_report(&r, &g, &cen) || newland::water_measure::maybe(&r, &g, &slots, &cen) || rivers::maybe_report(&r, &g.rivers) || scatter::measure(&r, &g, &slots, &cen) {
        return Err(Stopped::done());
    }
    eprintln!("prepared {} in {:.1}s", if args.new { "the game" } else { args.run.as_str() }, t0.elapsed().as_secs_f32());

    // (a game whose last year is played has none left to take any time)
    let left = r.ny.saturating_sub(r.filled);
    if live.is_some() && left > 0 {
        // the clock's speeds as asked, and no time for the years left: nothing is known yet of how
        // long a year of this game takes to work out (a year of a full old country took 3 s about
        // 1800 and 90 s about 1866 on a busy machine, 21 December 2026), so a crossing worked out
        // from a button's pace promised minutes for what took hours. The line under the date says
        // the pace reached once there is one (`clock::Reached`)
        let speeds: Vec<String> = clock::SPEEDS.iter().map(|s| format!("{} (at most {})", s.name, s.pace)).collect();
        eprintln!("the clock's speeds, {} to go to {}: {}; the line under the date says the pace reached, which is slower wherever a year takes longer to work out than the speed allows", clock::count(left, "year"), r.y0 + r.ny as i32 - 1, speeds.join(", "));
    }
    // a recorded run's map views, now its goods are known (a game's were checked before its island
    // was made, and are checked again against the goods it has)
    refuse_map_views(args, |w| overlay::complaint(w, &r)).map_err(|e| Stopped::because(2, e))?;
    let latest = r.filled.clamp(1, r.ny) - 1;
    let k0 = match args.year {
        Some(y) => ((y - r.y0).max(0) as usize).min(latest),
        None => latest,
    };
    if let Some((x, z)) = args.describe {
        // print what a click at this spot would show, then stop
        match pick::choose(&r, &g, &slots, &cen, &pick::near_of(&r, &slots, k0), x, z, k0) {
            Some(p) => {
                println!("{}", describe(&r, &cen, p, k0));
                // with --overlay, what that overlay says of the spot, as the inspector would
                if let Some(kind) = args.overlay.as_deref().and_then(|w| overlay::parse(w, &r)).and_then(|c| c.stack.map(|s| (overlay::READY[s].stack.main(), c.which))).and_then(|(m, which)| m.map(|m| (m, which))) {
                    if let Some(line) = overlay::said(&r, k0, pick_cell(&r, p), kind.0, kind.1.unwrap_or(0), None) {
                        println!("\n{line}");
                    }
                }
            }
            None => println!("nothing there"),
        }
        return Err(Stopped::done());
    }
    if let Some(p) = args.probe.clone() {
        // what is drawn where, as text, then stop
        println!("{}", probe::run(p, &r, &g));
        return Err(Stopped::done());
    }
    // the island's land, for the opening view
    let (mut x0, mut z0, mut x1, mut z1) = (f32::MAX, f32::MAX, 0f32, 0f32);
    for c in 0..r.n {
        if r.terrain[c] > 0 {
            let (x, z) = ((c % r.w) as f32, (c / r.w) as f32);
            x0 = x0.min(x);
            z0 = z0.min(z);
            x1 = x1.max(x + 1.0);
            z1 = z1.max(z + 1.0);
        }
    }
    // a game opens over its first town
    let home = live.as_ref().and_then(|_| r.header.towns.first()).map(|t| cen[t.node]);
    let island = (((x0 + x1) * 0.5, (z0 + z1) * 0.5 + 4.0), (x1 - x0).max((z1 - z0) * 1.5) * 1.05);
    // the showcase opens over the fair's first districts
    let fair_view = showing.as_ref().and_then(|s| s.fair.districts.first()).map(|d| ((d.lo.x + d.hi.x) * 0.5 + 3.0, d.hi.y + 1.0));
    // --town: the camera on a town of the game, found by its name, as the island named it
    let town_at = match args.town.as_ref() {
        None => None,
        Some(words) => match town_named(&r.header.towns, words) {
            Some(i) => {
                let t = &r.header.towns[i];
                let (x, z) = cen[t.node];
                let when = if t.founded > r.y0 { format!(", founded in {}", t.founded) } else { String::new() };
                eprintln!("--town: {}{when}, at {x:.1},{z:.1}", t.name);
                Some((x, z + 1.0))
            }
            None => {
                let some: Vec<&str> = r.header.towns.iter().take(12).map(|t| t.name.as_str()).collect();
                return Err(Stopped::because(1, format!("--town: no town of this game is called {words:?}; its towns include {}", some.join(", "))));
            }
        },
    };
    // --go: the camera on a thing at the showcase, found by its name
    let went = match (&args.go, &showing) {
        (Some(words), Some(show)) => match showcase::find::find(&show.found, words) {
            Some(i) => {
                eprintln!("--go: {}", showcase::find::full_name(&show.found, i));
                Some(showcase::find::camera_on(&show.found[i]))
            }
            None => return Err(Stopped::because(1, format!("--go: nothing at the showcase is called {words:?}; --showcase --list lists everything there"))),
        },
        _ => None,
    };
    let look_at = args.at.or(town_at).or(went.map(|w| w.0)).or(home.map(|(x, z)| (x, z + 1.0))).or(fair_view).unwrap_or(island.0);
    let dist = args.dist.or(went.map(|w| w.1)).unwrap_or(if home.is_some() || town_at.is_some() { shots::PLAY_DIST } else if fair_view.is_some() { 12.0 } else { island.1 });
    let orbit = Orbit {
        target: Vec3::new(look_at.0, world::height_at(&g, look_at.0, look_at.1).max(0.0), look_at.1),
        yaw: args.yaw.to_radians(),
        pitch: args.pitch.to_radians(),
        dist,
        floor: 0.0,
    };

    let picked = Picked {
        what: args.pick.and_then(|(x, z)| pick::choose(&r, &g, &slots, &cen, &pick::near_of(&r, &slots, k0), x, z, k0)),
        at: args.pick,
        ..default()
    };

    // a game left in the middle of a year is gone on with there, unless a year was asked for
    let months = live.as_ref().map_or(0, |l| l.months);
    let t0 = if args.year.is_none() && k0 == latest { clock::at(k0, months.min(11)) } else { k0 as f32 };
    // a game starts at a month a second; a recorded history, which is watched and not played, at a year a second
    let speed0 = if live.is_some() { clock::START_SPEED } else { clock::SPEEDS[3].rate };
    let mut views = args.views.clone();
    if let Some(path) = args.shot.clone() {
        views.insert(0, ShotSpec { path, year: args.year, look: args.at, yaw: args.yaw, pitch: args.pitch, dist: args.dist, season: None, card: None, tab: None, overlay: None, markets: None });
    }
    // a picture (or a class map) whose directory is not there would be made and then not written
    for v in &views {
        if let Some(parent) = std::path::Path::new(&v.path).parent().filter(|p| !p.as_os_str().is_empty()) {
            if let Err(e) = std::fs::create_dir_all(parent) {
                return Err(Stopped::because(1, format!("cannot make {}: {e}", parent.display())));
            }
        }
    }
    if args.class_map {
        // the CPU's answer for each view, to compare with a --ground-debug shot
        for v in &views {
            write_class_map(&r, &g, v, args.size, look_at, dist);
        }
        return Err(Stopped::done());
    }
    // the standard shots: the views in the order of their years, so the years are stepped through once
    let mut sheet = None;
    if let Some(dir) = &args.shots {
        if let Err(e) = std::fs::create_dir_all(dir) {
            return Err(Stopped::because(1, format!("cannot make {dir}: {e}")));
        }
        // (a game's pictures near its first town)
        let seat = live.as_ref().and_then(|_| (!r.header.towns.is_empty()).then_some(0));
        let standard = if args.land_shots {
            shots::land_views(&r, &g, &cen, seat, shots::island_view(&r, args.size), dir)
        } else {
            shots::standard_views(&r, &cen, &slots, seat, shots::island_view(&r, args.size), dir)
        };
        // pictures of an earlier set in this directory would be taken for this run's
        shots::clear_pictures(&standard);
        views = standard.iter().map(|s| s.spec.clone()).collect();
        views.sort_by_key(|v| v.year);
        let mut what = if args.new {
            let mut switches: String = saves::switch_words(args.switches).iter().map(|w| format!(", {w}")).collect();
            if !args.island.plain() {
                switches += &format!(", {}", args.island.words());
            }
            format!("Planet {}{}{switches}, {} by {} pixels", args.seed, if args.landfall { ", from landfall" } else if args.settled { ", settled whole" } else { "" }, args.size.0, args.size.1)
        } else {
            format!("{}, {} by {} pixels", args.run, args.size.0, args.size.1)
        };
        if let Some(path) = &args.look_file {
            what.push_str(&format!(", in the look of {path}"));
        }
        sheet = Some(shots::Sheet {
            dir: dir.clone(),
            compare: args.shots_compare.clone(),
            shots: standard.into_iter().map(|s| (s.name, s.caption)).collect(),
            about: shots::About { what, note: args.shots_note.clone() },
        });
    }
    let headless = !views.is_empty() || args.script.is_some();
    // what a note typed at the window says of the game (note.rs)
    let about = note_about(args, &r, live.is_some(), headless, showing.as_ref().map(|s| s.from.as_str()));
    // a game opens in the season of its date; pictures, a recorded run, and a game opened where
    // the bar shows a year and no month (on a year gone by, or with its last year played) in high summer
    let dated0 = live.is_some() && views.is_empty() && k0 == latest && r.filled < r.ny;
    let season0 = if dated0 { SeasonClock { phase: t0.fract(), follows: true, coarse: false } } else { SeasonClock::default() };
    let mut start_overlay = overlay::MapOverlay::new(None, 0);
    if let Some(c) = args.overlay.as_deref().and_then(|w| overlay::parse(w, &r)) {
        start_overlay.choose(&c);
    }
    // a year's meshes go to the renderer under a budget (handover.rs); where the run is there
    // to take stills the whole year goes at once, as it always did, so the pictures are the same
    let stills = args.script.is_none() && headless;
    // (a picture waits for what it needs, its year's scenery and the renderer's shaders, and then
    // some frames for it to settle (take_shot); for the shaders no longer than this, which a busy
    // machine taking the standard shots has been given more of (`--wait` says how long))
    let shots = (args.script.is_none() && headless).then(|| {
        let wait = args.wait.unwrap_or(if args.shots.is_some() { 120.0 } else { 45.0 });
        ShotPlanArgs { views, size: args.size, frames: args.frames, wait, default_dist: dist, default_look: look_at, strip: args.strip.map(|(n, step)| (n, step, args.time.unwrap_or(0.0))), pan: args.pan, crop: args.crop }
    });
    Ok(Prepared {
        data: Data { r: Arc::new(r), g: Arc::new(g), slots: Arc::new(slots), cen: Arc::new(cen), live: live.is_some(), arriving: None },
        live,
        showing,
        tilt: args.tilt && look.tilt_shift.on,
        look,
        orbit,
        picked,
        timeline: Timeline { t: t0, built: None, playing: false, speed: speed0 },
        season0,
        forced: args.season,
        ground_debug: args.ground_debug,
        overlay: start_overlay,
        about,
        sandbox: args.sandbox,
        // the water held still (--time), and for a strip from its first moment
        // (a panning strip leaves the water moving, unless --time holds it)
        water: args.time.or(args.strip.filter(|_| args.pan.is_none()).map(|_| 0.0)),
        handover: if stills { handover::Pace::Whole } else { handover::Pace::from_env() },
        shots,
        sheet,
        args: args.line.clone(),
        from_menu: false,
        headless,
        size: args.size,
        fps: args.fps,
        measure: args.measure,
        script: args.script.clone(),
        crop: args.crop,
        bare: args.bare,
    })
}

/// The threads that build the year's scenery, off the frame (rayon's own pool and Bevy's async
/// compute pool, which also works out the charts' series and the map views' ends), stay at the
/// normal priority, ahead of the year's own, which stand behind (isostate_core::threads::behind).
/// They stood behind with the year's for a morning, and on a busy machine the year's scenery then
/// waited for the processor where the core had it: 0.15 s of the wood and heath's work took 1 to
/// 23 s, and a whole year of 4.7 processor seconds a minute and more (docs/DEVLOG.md, 21 December
/// 2026). `ISOSTATE_BEHIND=all` puts them behind as well, to measure against.
fn scenery_ahead() {
    if std::env::var("ISOSTATE_BEHIND").is_ok_and(|v| v == "all") {
        isostate_core::threads::behind();
    }
}

/// The engine's pools, as they come, but for the one that works off the frame (Bevy's async
/// compute pool), whose threads are the scenery's (`scenery_ahead`), and the one the frame's own
/// systems run on (its compute pool), whose threads are the window's (`window_ahead`).
fn behind_pools() -> bevy::app::TaskPoolPlugin {
    let mut o = bevy::app::TaskPoolOptions::default();
    o.async_compute.on_thread_spawn = Some(std::sync::Arc::new(scenery_ahead));
    o.compute.on_thread_spawn = Some(std::sync::Arc::new(window_ahead));
    // as many threads in all as the processors the program may run on (`processors`)
    o.max_total_threads = isostate_core::threads::processors();
    bevy::app::TaskPoolPlugin { task_pool_options: o }
}

/// Put the thread this is called on ahead of the normal priority: the window's main thread, its
/// render thread and the pool their systems run on. They do a frame's work and then wait, so
/// ahead they take a processor at once when a frame is due and give it back within the frame,
/// where at the normal priority they queued with every other program's threads for one. A
/// frame of the game held up for one to eleven seconds while the main and the render thread
/// had 0 to 110 ms of the processor in it: on a busy machine they waited, they did not work
/// (docs/DEVLOG.md, 21 December 2026). `ISOSTATE_AHEAD=off` leaves them at the normal priority,
/// to measure against. On Windows; elsewhere a program may not raise its own threads.
fn window_ahead() {
    if std::env::var("ISOSTATE_AHEAD").is_ok_and(|v| v == "off") {
        return;
    }
    #[cfg(windows)]
    {
        // kernel32's own: THREAD_PRIORITY_ABOVE_NORMAL is 1
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> *mut std::ffi::c_void;
            fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
        }
        // SAFETY: the calling thread's own pseudo-handle, and a priority the system knows
        unsafe {
            SetThreadPriority(GetCurrentThread(), 1);
        }
    }
}

/// The render thread put ahead (`window_ahead`), once, from its own schedule: an exclusive
/// system runs on the thread that runs the schedule.
fn render_ahead(_: &mut World, mut done: Local<bool>) {
    if !std::mem::replace(&mut *done, true) {
        window_ahead();
    }
}

/// How the program begins: on the start page, or on a game made from its command line.
enum Start {
    Page(start_page::Asked, std::time::Instant),
    Game(Box<Prepared>),
}

/// The program's one window (or none, for pictures and scripts) and every
/// state it goes through, run to its end; what it ends with.
fn run(start: Start) -> i32 {
    window_ahead();
    let mut app = App::new();
    let (headless, size, fps, measure) = match &start {
        Start::Page(asked, _) => {
            let picture = matches!(asked.mode, start_page::Mode::Picture(_));
            (picture, start_page::window_size(asked), None, false)
        }
        Start::Game(g) => (g.headless, g.size, g.fps, g.measure),
    };
    // the graphics memory taken in blocks of at most 64 MB, not 256: a game left lets go of all it
    // drew, but a few small buffers of the renderer's stay for the run in the block they were put
    // in, and keep the whole block (program.rs; the script's rounds measure it)
    let render = bevy::render::RenderPlugin {
        render_creation: bevy::render::settings::RenderCreation::Automatic(Box::new(bevy::render::settings::WgpuSettings { memory_hints: bevy::render::settings::MemoryHints::MemoryUsage, ..default() })),
        ..default()
    };
    if headless {
        // (a timing of the page runs its frames as fast as they come, so that a frame's time is its work)
        let wait = match &start {
            Start::Page(start_page::Asked { mode: start_page::Mode::Picture(p), .. }, _) if p.time => std::time::Duration::ZERO,
            _ => std::time::Duration::from_secs_f64(1.0 / 30.0),
        };
        app.add_plugins(
            DefaultPlugins
                .set(render)
                .set(behind_pools())
                .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(wait));
    } else {
        app.add_plugins(DefaultPlugins.set(render).set(behind_pools()).set(WindowPlugin {
            primary_window: Some(Window {
                title: build_line(),
                resolution: WindowResolution::new(size.0, size.1),
                // the narrowest window the panels are laid out for: under 1280 the bar across the top has
                // no room for its tabs, and under 720 the side panel and a decision's options grow short
                resize_constraints: bevy::window::WindowResizeConstraints { min_width: MIN_WINDOW.0, min_height: MIN_WINDOW.1, ..default() },
                ..default()
            }),
            ..default()
        }));
        // F11, and the window opened as it was last left (window_memory.rs; Lexi 59 and 130)
        window_memory::plugin(&mut app, if matches!(start, Start::Page(..)) { window_memory::Whose::Page } else { window_memory::Whose::Game });
        // the game's icon on the window's title bar and in Alt+Tab, on Windows (window_icon.rs)
        app.add_plugins(window_icon::plugin);
    }
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render.add_systems(bevy::render::Render, render_ahead.in_set(bevy::render::RenderSystems::Cleanup));
    }
    // fewer frames: a cap, fewer while nothing moves and while the window is behind (pace.rs; Lexi 109)
    // (a measure is of the frames as fast as they come: no cap, and nobody's hand to wait for)
    pace::plugin(&mut app, fps, !headless && !measure);
    // the frame's systems one after another, which is cheaper for so many small ones (pace.rs)
    pace::in_turn(&mut app);
    // the materials the game draws in, made once for the program
    terrain::register(&mut app);
    built::register(&mut app);
    tree_fade::register(&mut app);
    cut::register(&mut app);
    app.insert_resource(game::Attended(!headless));
    // a run that takes pictures watches the renderer's pipelines: it waits for them, and ends
    // with 1 where one could not be made
    let (script, crop) = match &start {
        Start::Game(g) => (g.script.clone(), g.crop),
        Start::Page(..) => (None, None),
    };
    let watching = (headless || script.is_some()).then(|| PipelinesWaiting::watch(&mut app));
    // the cards the start page and the game share: What's new, the backlog, the tooltips; and
    // what they are written in and say of where notes go, which each state sets its own of
    let font = app.world_mut().resource_mut::<Assets<Font>>().add(Font::from_bytes(FREDOKA.to_vec()));
    app.insert_resource(UiFont(font.clone()));
    app.insert_resource(isostate_planet::HostFont(font));
    app.insert_resource(note::About { island: "the start page".into(), settings: "none: no game is open".into(), anew: None, kept_in: "nothing is kept from the page".into(), folder: Ok(saves::notes()) });
    app.add_plugins(whats_new::plugin).add_plugins(backlog_seen::plugin).add_plugins(tips::plugin);
    // the states, the start page, the globe and the loading between them
    program::plugin(&mut app, if matches!(start, Start::Page(..)) { program::Program::Menu } else { program::Program::Loading });
    let (asked, t0) = match &start {
        Start::Page(a, t0) => (Some(a.clone()), *t0),
        Start::Game(_) => (None, std::time::Instant::now()),
    };
    start_page::plugin(&mut app, asked, t0);
    loading::plugin(&mut app);
    // the game itself: its systems run only while it is played (program.rs)
    let (bare, measure_plan) = match &start {
        Start::Game(g) => (g.bare, g.measure.then(|| frames::measure_plan_of(&g.data, g.showing.is_some()))),
        Start::Page(..) => (false, None),
    };
    program::game_part(&mut app, |app| game_plugins(app, measure_plan, bare));
    game_resources(&mut app);
    let unsorted = program::unsorted(&app);
    if !unsorted.is_empty() {
        panic!("the game's plugins made resources that are neither made fresh nor kept for the run (main.rs `game_resources`): {}", unsorted.join(", "));
    }
    app.add_systems(OnEnter(program::Program::Playing), install.in_set(program::GameBegins));
    app.add_systems(OnExit(program::Program::Playing), leave_game.before(program::Sweep));
    if let Start::Game(g) = start {
        app.world_mut().resource_mut::<loading::Begin>().0 = Some(g);
    }
    if let Some(s) = &script {
        if let Err(e) = script::add(&mut app, s, size, crop) {
            eprintln!("--script: {e}");
            return 2;
        }
    }
    if diagnostics::kept() {
        app.add_systems(Last, diagnose);
    }
    let exit = app.run();
    match watching {
        Some(w) => w.verdict(exit),
        None => match exit {
            AppExit::Success => 0,
            AppExit::Error(n) => n.get() as i32,
        },
    }
}

/// The game's plugins and systems, added inside `program::game_part`: they
/// run only while a game is played, and what they do at startup is done as
/// each game begins.
fn game_plugins(app: &mut App, measure_plan: Option<String>, bare: bool) {
    // the island's season held by hand, from the help card (season_hold.rs; Lexi 114)
    app.add_plugins(season_hold::plugin);
    app.add_systems(Update, tell_pace.after(advance_time));
    terrain::plugin(app);
    // the land cut away to show what lies under it (cut.rs)
    cut::plugin(app);
    app.add_plugins(ui::plugin)
        .add_plugins(layout::plugin)
        .add_plugins(trail::plugin)
        .add_plugins(town_page::plugin)
        .add_plugins(edit_here::plugin)
        .add_plugins(game::plugin)
        .add_plugins(sandbox::plugin)
        .add_plugins(hand_tab::plugin)
        .add_plugins(inspector::plugin)
        .add_plugins(firm_card::plugin)
        .add_plugins(town_ideas::plugin)
        .add_plugins(town_flow::plugin)
        .add_plugins(goods_card::plugin)
        .add_plugins(ideas_plate::plugin)
        .add_plugins(rulebook::plugin)
        .add_plugins(take_back::plugin)
        .add_plugins(naming::plugin)
        .add_plugins(ground::plugin)
        .add_plugins(overlay::plugin)
        .add_plugins(search::plugin)
        .add_plugins(marks::plugin)
        .add_plugins(graph::plugin)
        .add_plugins(traffic::plugin)
        .add_plugins(arcs::plugin)
        .add_plugins(routes::plugin)
        .add_plugins(swipe::plugin)
        .add_plugins(sheet::plugin)
        .add_plugins(edges::plugin)
        .add_plugins(cursor::plugin)
        .add_plugins(pick::plugin)
        .add_plugins(boats::plugin)
        .add_plugins(carts::plugin)
        .add_plugins(note::plugin)
        .add_plugins(chronicle_page::plugin)
        .add_plugins(start_page::game_plugin)
        .add_plugins(window_memory::game_plugin)
        .add_systems(Startup, (setup_world, setup_ui, icons::setup).chain());
    year_systems(app);
    // the seasons' clock is read by the ground, the trees, the sun and the date alike
    app.add_systems(Update, season_clock.after(advance_time).before(seasons));
    // which of the trees' meshes show is settled in one place, by the season and the map view together
    app.add_systems(Update, (show_trees, own_leaves).after(seasons));
    app.add_systems(Update, year::show_near);
    // and the ground is told what of them it paints far off, where they have gone (canopy.rs)
    app.add_systems(Update, (canopy::compose, canopy::tell_ground).chain().after(seasons));
    // an edit taken back: what came after it is forgotten in the frame its answer is read, before the
    // year's scenery is looked at and before the square or the panels are asked about again
    app.add_systems(Update, back::taken_back.after(game::pump).before(rebuild_year).before(game::ask_site).run_if(resource_exists::<live::Live>));
    // the showcase, where it is what is shown
    app.add_plugins(showcase::stage::plugin);
    // a game's animals, on a planet's land (the showcase's real places have their own)
    app.add_plugins(wildlife::plugin);
    // and what a click on one of a game's living things says it is, on its card
    app.add_plugins(what_here::plugin);
    app.add_systems(Update, hide_all_but_ground.after(rebuild_year).run_if(|d: Option<Res<GroundDebug>>| d.is_some_and(|d| d.0)));
    // a picture of each view, where the game is there to take pictures
    app.add_systems(Update, take_shot.after(toasts).run_if(resource_exists::<ShotPlan>));
    // the frame recorder (frames.rs): asked for by ISOSTATE_FRAMES, and kept as a meter with
    // nothing written in every other run, so that a scripted run and ISOSTATE_TIMING can ask
    // what the frames cost, and a game's long frames go in its log with what held them
    frames::add(app, measure_plan);
    bare::add(app, bare);
    old_ground::add(app);
}

/// What the game's plugins make as they are added: each made again when a
/// game ends, or kept for the whole run (program.rs). A plugin that makes
/// another must say which here, or the program stops as it starts.
fn game_resources(app: &mut App) {
    use program::{fresh, keep};
    fresh::<ui::UiState>(app);
    fresh::<game::Game>(app);
    fresh::<game::CardOpen>(app);
    fresh::<hand_tab::Pending>(app);
    fresh::<hand_tab::TakingBack>(app);
    fresh::<inspector::Answers>(app);
    fresh::<town_ideas::Chosen>(app);
    fresh::<town_flow::Flow>(app);
    fresh::<wage_card::WageOpen>(app);
    fresh::<goods_card::Ready>(app);
    fresh::<ideas_plate::Plate>(app);
    fresh::<rulebook::Known>(app);
    fresh::<take_back::Undo>(app);
    fresh::<naming::Naming>(app);
    fresh::<naming::Outgoing>(app);
    fresh::<naming::SaveName>(app);
    fresh::<search::Search>(app);
    fresh::<cut::Cut>(app);
    fresh::<graph::Graph>(app);
    fresh::<graph::Play>(app);
    fresh::<ground::Brush>(app);
    fresh::<sheet::Sheet>(app);
    fresh::<edges::Reach>(app);
    fresh::<cursor::ScriptPointer>(app);
    fresh::<cursor::HoverCost>(app);
    fresh::<cursor::Hovered>(app);
    fresh::<pick::Pits>(app);
    fresh::<carts::Roads>(app);
    fresh::<boats::BoatsOut>(app);
    fresh::<note::NoteLine>(app);
    fresh::<chronicle_page::Chronicle>(app);
    fresh::<follow::Following>(app);
    fresh::<terrain::WaterClock>(app);
    fresh::<season_hold::SeasonHold>(app);
    fresh::<showcase::stage::Levels>(app);
    fresh::<showcase::roam::Roaming>(app);
    fresh::<showcase::what::Stands>(app);
    fresh::<wildlife::OnLand>(app);
    fresh::<wildlife::Coming>(app);
    fresh::<what_here::Living>(app);
    fresh::<what_here::Named>(app);
    fresh::<old_ground::Old>(app);
    fresh::<bare::Hidden>(app);
    fresh::<layout::Layout>(app);
    fresh::<layout::PanelWidth>(app);
    fresh::<layout::StripHeight>(app);
    fresh::<trail::Head>(app);
    // the frame recorder's strip and plan, and whether the interface is drawn, are the run's
    keep::<frames::Strip>(app);
    keep::<frames::Plan>(app);
    keep::<frames::Recorder>(app);
    keep::<bare::Bare>(app);
}

/// The game left: its simulation finishes the month it was asked for and saves the game on a
/// thread of its own (`live::Live`'s drop), so that the menu comes up at once; a game begun next
/// waits for it (loading.rs `Loading::leaving`).
fn leave_game(world: &mut World) {
    world::forget_kept();
    if let Some(live) = world.remove_resource::<live::Live>() {
        let handle = std::thread::Builder::new()
            .name("the game left".into())
            .spawn(move || {
                let t0 = std::time::Instant::now();
                drop(live);
                if std::env::var_os("ISOSTATE_SWEEP").is_some() {
                    eprintln!("the game left is saved and gone in {:.0} ms: {} MB in use", t0.elapsed().as_secs_f64() * 1e3, crate::diagnostics::in_use() >> 20);
                }
            })
            .ok();
        let mut loading = world.resource_mut::<loading::Loading>();
        loading::let_go(&mut loading);
        loading.leaving = handle;
    }
}

/// The game made (`Prepared`) put in the world as it begins, before its plugins' startup.
fn install(world: &mut World) {
    let Some(p) = world.resource_mut::<loading::Begin>().0.take() else {
        panic!("the game began with nothing made for it");
    };
    let p = *p;
    world.insert_resource(terrain::WaterClock(p.water));
    world.insert_resource(p.overlay);
    world.insert_resource(ClearColor(p.look.sky.background.color()));
    world.insert_resource(GlobalAmbientLight { color: p.look.sky.light.color(), brightness: p.look.sky.brightness, ..default() });
    world.insert_resource(p.data);
    world.insert_resource(Builds::default());
    world.insert_resource(Shown::default());
    world.insert_resource(p.timeline);
    world.insert_resource(p.orbit);
    world.insert_resource(Tilt(p.tilt));
    world.insert_resource(TheLook(p.look));
    world.insert_resource(ForcedSeason(p.forced));
    world.insert_resource(p.season0);
    world.insert_resource(live::Months::default());
    world.insert_resource(GroundDebug(p.ground_debug));
    world.insert_resource(Toasts::default());
    world.insert_resource(p.picked);
    world.insert_resource(Rails::default());
    world.insert_resource(p.about);
    world.insert_resource(canopy::Years::default());
    world.insert_resource(canopy::Kept::default());
    world.insert_resource(handover::HandOver::new(p.handover));
    world.insert_resource(game::Begun { args: p.args, from_menu: p.from_menu });
    if let Some(l) = p.live {
        world.insert_resource(l);
        // a game changed by hand: the tray of tools
        if p.sandbox {
            world.insert_resource(sandbox::Sandbox::default());
        }
    }
    if let Some(show) = p.showing {
        world.insert_resource(show);
    }
    if let Some(s) = p.shots {
        world.insert_resource(s);
    }
    if let Some(sheet) = p.sheet {
        // the standard shots must come out the same every run: nothing moves while they are taken
        world.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO));
        world.insert_resource(sheet);
    }
    if world.contains_resource::<script::Script>() {
        // a sandbox's inspector prints each new answer the simulation gives it
        world.insert_resource(inspector::Answers::printing());
    }
}

/// A game's frame, for the sitting's log (diagnostics.rs): how long the pause before it was and
/// the rate it was held to (pace.rs), the clock's date and speed, how far off the camera stands,
/// and the window.
fn diagnose(pace: Option<Res<pace::Pace>>, tl: Option<Res<Timeline>>, data: Option<Res<Data>>, orbit: Option<Res<Orbit>>, windows: Query<&Window, With<bevy::window::PrimaryWindow>>) {
    let sample = diagnostics::Sample { paused_ms: pace.as_ref().map_or(0.0, |p| p.paused_ms), held_to: pace.as_ref().and_then(|p| p.now), camera: orbit.map_or(0.0, |o| o.dist) };
    diagnostics::frame(sample, || {
        let clock = match (&tl, &data) {
            (Some(tl), Some(d)) => format!("{}, {}", clock::month_year(clock::date(d.r.y0, tl.t)), if tl.playing { clock::speed_said(tl.speed) } else { "stopped".to_string() }),
            _ => "no clock".to_string(),
        };
        let window = windows.single().map_or("no window".to_string(), |w| format!("{}, {}", diagnostics::window_said(w), if w.focused { "in front" } else { "behind" }));
        (clock, window)
    });
}

/// What a note typed at the window says of the game it was typed in, and
/// where notes go (note.rs). A run nobody is at keeps a note only where
/// `ISOSTATE_SAVES` names the folder, as `--keep` does, so a check never
/// writes among the notes of whoever plays.
fn note_about(args: &Args, r: &Replay, live: bool, headless: bool, showcase: Option<&str>) -> note::About {
    let named = std::env::var_os("ISOSTATE_SAVES").is_some_and(|v| !v.is_empty());
    let folder = if headless && !named { Err("nobody is at this game, so a note is kept only where ISOSTATE_SAVES names the folder".to_string()) } else { Ok(saves::notes()) };
    // the showcase is made as a recorded run of island 1, and a note there said so (Lexi's notes
    // of 5 December 2026); it is the showcase, opened by its own word
    if let Some(from) = showcase {
        return note::About {
            island: format!("the showcase island, from {from}"),
            settings: "everything the game draws, set out on a hand-drawn map, with no game".to_string(),
            anew: None,
            kept_in: "nothing kept (the showcase is drawn afresh each time it opens)".to_string(),
            folder,
        };
    }
    // (a live game's land is the run's own; a recording's is in its header)
    let land = if r.land.is_some() || r.header.land.is_some() { "on the new land" } else { "on the old island" };
    let (island, kept_in) = if live {
        let rules = isostate_core::params::Rules::Game;
        let rules = match rules {
            isostate_core::params::Rules::Game => "the game's rules",
        };
        let kept = match opening(args).keeping() {
            live::Keeping::Named(p) => format!("kept in {}", p.display()),
            live::Keeping::Session => format!("kept in {}", saves::session(r.header.meta.seed).display()),
            live::Keeping::Nowhere => "not kept, since nobody is at it (a script or pictures)".to_string(),
        };
        (format!("Planet {}, under {rules}, {land}", r.header.meta.seed), kept)
    } else {
        (format!("Planet {} as recorded, {land}", r.header.meta.seed), format!("read from {}", args.run))
    };
    let begun = live.then(|| begun(args, r.header.meta.seed)).flatten();
    let settings = begun.as_ref().map_or_else(|| if live { "not found: the saved game could not be read".to_string() } else { "as recorded".to_string() }, Begun::words);
    let anew = begun.map(|b| (b.command(), r.y0));
    note::About { island, settings, anew, kept_in, folder }
}

/// The town the words name (`--town`), by the name the island gave it: the first whose name is the
/// words, in any case, else the first whose name begins with them, else the first that has them in
/// it (Lexi, 2 December 2026: a town found by command, as the showcase finds its things).
fn town_named(towns: &[replay::Town], words: &str) -> Option<usize> {
    let w = words.trim().to_lowercase();
    if w.is_empty() {
        return None;
    }
    let names: Vec<String> = towns.iter().map(|t| t.name.to_lowercase()).collect();
    names.iter().position(|n| *n == w).or_else(|| names.iter().position(|n| n.starts_with(&w))).or_else(|| names.iter().position(|n| n.contains(&w)))
}

/// What a game was begun from, enough to begin it again: the island, its start, the switches and settings it was made with, and its last year. Read from the saved game
/// it goes on with, or from the command line of a new one (Lexi, 2 December 2026: a note says
/// these, so that the island it is about can be made again without the saved game).
#[derive(Clone, Debug, PartialEq)]
struct Begun {
    seed: u64,
    landfall: bool,
    settled: bool,
    switches: isostate_core::save::Switches,
    island: isostate_core::island::Island,
    to: Option<i64>,
}

/// The game's beginning, from its command line or the saved game it goes on with; None where that
/// cannot be read.
fn begun(args: &Args, seed: u64) -> Option<Begun> {
    // (`--load` is a game too, `args.new` with it: its beginning is in its file, not on the command line)
    if args.new && args.load.is_none() {
        return Some(Begun { seed: args.seed, landfall: args.landfall, settled: args.settled, switches: args.switches, island: args.island.clone(), to: args.to });
    }
    // the saved game gone on with says how it was begun; where it is kept is another file, or none
    // (21 December 2026: a game loaded with its old country Thin called itself "the land as it
    // comes", read from the planet's session, which another game had written)
    let path = match (&args.load, opening(args).keeping()) {
        (Some(file), _) => std::path::PathBuf::from(file),
        (None, live::Keeping::Named(p)) => p,
        (None, live::Keeping::Session) => saves::session(seed),
        (None, live::Keeping::Nowhere) => return None,
    };
    let (h, _) = isostate_core::state_file::read_head(std::path::Path::new(&path)).ok()?;
    Some(Begun::from_head(&h))
}

impl Begun {
    fn from_head(h: &isostate_core::state_file::Head) -> Begun {
        Begun { seed: h.planet, landfall: h.start == "landfall", settled: h.start == "settled", switches: h.switches(), island: h.settings.clone(), to: Some(h.to) }
    }

    /// In words: "from landfall, rain=600,lakes=0, played to 1950".
    fn words(&self) -> String {
        let mut w = vec![if self.landfall { "from landfall" } else if self.settled { "settled whole" } else { "half settled" }.to_string()];
        w.extend(saves::switch_words(self.switches).into_iter().map(String::from));
        w.push(if self.island.plain() { "the land as it comes".into() } else { self.island.words() });
        if let Some(to) = self.to {
            w.push(format!("played to {to}"));
        }
        w.join(", ")
    }

    /// The command line that begins the same game anew.
    fn command(&self) -> String {
        let mut c = format!("--new --seed {}", self.seed);
        if self.landfall {
            c.push_str(" --landfall");
        }
        if self.settled {
            c.push_str(" --settled");
        }
        if !self.island.plain() {
            c.push_str(&format!(" --island {}", self.island.words()));
        }
        if let Some(to) = self.to {
            c.push_str(&format!(" --to {to}"));
        }
        c
    }
}

/// `ISOSTATE_TIMING` is set: say on standard error what the heavy steps cost.
fn timing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ISOSTATE_TIMING").is_some())
}

/// Refuse a map view that cannot be shown, saying which option it came from,
/// so that a mistyped picture is not taken of the plain map. A word that is no
/// map view at all was refused with the options; whether a good is one the run
/// has is for `complaint` to say, given the run's goods. The good a view's
/// Markets panel opens on (open:GOOD) is asked about as its price.
fn refuse_map_views(args: &Args, complaint: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    let opened = |w: &String| {
        let lower = w.to_ascii_lowercase();
        let end = if lower.ends_with(":months") { w.len() - ":months".len() } else { w.len() };
        // (a goods group, "open:iron_steel", is no good to price, and is not asked about)
        lower[..end].strip_prefix("open:").filter(|name| !goods_list::known_group(name)).map(|_| format!("price:{}", &w["open:".len()..end]))
    };
    let words = args.overlay.iter().map(|w| ("--overlay", w.clone()))
        .chain(args.views.iter().filter_map(|v| v.overlay.as_ref().map(|w| ("--view", w.clone()))))
        .chain(args.views.iter().filter_map(|v| v.markets.as_ref().and_then(opened).map(|w| ("--view", w))));
    for (opt, w) in words {
        if let Some(why) = complaint(&w) {
            return Err(format!("{opt}: {why}"));
        }
    }
    Ok(())
}

#[derive(Resource)]
struct ForcedSeason(Option<f32>);

/// How many shader pipelines the renderer has asked for and not yet got,
/// and how many it could not make. While one is still being put together,
/// whatever it draws (the ground, say) is simply left out of the picture, so
/// screenshots wait for none to be; one the renderer refused (a shader that
/// does not compile, such as the ninety-third round's with a parameter called
/// `from`) is left out for good, and the run that took the pictures ends
/// with 1 for it (`PipelinesWaiting::verdict`).
#[derive(Resource, Clone, Default)]
struct PipelinesWaiting {
    waiting: Arc<std::sync::atomic::AtomicUsize>,
    refused: Arc<std::sync::atomic::AtomicUsize>,
}

impl PipelinesWaiting {
    /// Watches the renderer's pipelines for a run that takes pictures: the
    /// count is kept in the renderer's own world at the end of every frame it
    /// draws, and read in the app's.
    fn watch(app: &mut App) -> Self {
        let waiting = Self::default();
        app.insert_resource(waiting.clone());
        if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
            render.insert_resource(waiting.clone()).add_systems(bevy::render::Render, count_pipelines.in_set(bevy::render::RenderSystems::Cleanup));
        }
        waiting
    }

    fn pending(&self) -> usize {
        self.waiting.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// What a run that took pictures ends with: its own code, or 1 where the
    /// renderer refused a shader (its error is in the log above, from bevy).
    fn verdict(&self, exit: AppExit) -> i32 {
        let refused = self.refused.load(std::sync::atomic::Ordering::Relaxed);
        if refused > 0 {
            eprintln!("{refused} of the renderer's pipelines could not be made, as a shader did not compile (the error is above): what they draw is missing from the pictures");
        }
        match exit {
            AppExit::Error(code) => code.get() as i32,
            AppExit::Success => i32::from(refused > 0),
        }
    }
}

fn count_pipelines(cache: Option<Res<bevy::render::render_resource::PipelineCache>>, waiting: Res<PipelinesWaiting>) {
    use bevy::render::render_resource::CachedPipelineState;
    use bevy::shader::ShaderCacheError;
    if let Some(cache) = cache {
        let left = cache.waiting_pipelines().count();
        waiting.waiting.store(left, std::sync::atomic::Ordering::Relaxed);
        // (a pipeline is refused only on a frame it was waiting on, and stays refused: so the
        // pipelines are counted only while some wait, and the count kept after; a shader not
        // loaded yet is tried again by the renderer, and is not refused)
        if left == 0 {
            return;
        }
        let refused = cache.pipelines().filter(|p| matches!(&p.state, CachedPipelineState::Err(e) if !matches!(e, ShaderCacheError::ShaderNotLoaded(_) | ShaderCacheError::ShaderImportNotYetAvailable))).count();
        waiting.refused.store(refused, std::sync::atomic::Ordering::Relaxed);
    }
}

#[derive(Resource)]
struct ShotPlanArgs {
    views: Vec<ShotSpec>,
    size: (u32, u32),
    frames: u32,
    wait: f32,
    default_dist: f32,
    default_look: (f32, f32),
    /// how many moments, how many seconds apart, from what moment (`--strip`, `--time`)
    strip: Option<(usize, f32, f32)>,
    pan: Option<f32>,
    crop: Option<Crop>,
}

/// The game's own systems in `Update`, in the order they run. A year comes
/// from the simulation in `game::pump`, which writes it into the run, and goes
/// on screen through `rebuild_year`, which queues its build, and
/// `handover::feed`, which lets the queue go a mesh at a time. The pump runs
/// first, so that the frame a year arrives in is the frame `rebuild_year`
/// notices it in and holds the hand-over back (`HandOver::hold`), and so that
/// a year cannot be written in between the feed's last mesh and the next look.
/// That order is set where the pump is added (`game::plugin`); before, it held
/// only by way of `game::next_clicks`, which comes after the pump in its chain
/// and runs before `time_input`. A test holds it.
fn year_systems(app: &mut App) {
    app.add_systems(Update, (ui::ui_hover, time_input, advance_time, rebuild_year, handover::feed, move_trains, seasons, camera_input, apply_camera, tree_fade::follow_camera, labels, toasts, toast_clicks, close_note, go_there, follow::click, pick, label_clicks, inspect_panel).chain());
    // the view kept on a train or an animal clicked (follow.rs; Lexi 153)
    follow::plugin(app);
}

// ------------------------------------------------------------------ world setup

fn vertex_coloured(materials: &mut Assets<StandardMaterial>, lk: &Look, rough: f32) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: rough, reflectance: lk.surfaces.painted_reflectance, ..default() })
}

fn placeholder_mesh() -> Mesh {
    let mut b = meshkit::Builder::default();
    b.tri(Vec3::new(0.0, -50.0, 0.0), Vec3::new(0.0, -50.0, 0.01), Vec3::new(0.01, -50.0, 0.0), [0.0, 0.0, 0.0, 1.0]);
    meshkit::into_mesh(b)
}

/// A year's mesh of one kind, for the renderer, which alone keeps it.
fn non_empty(b: meshkit::Builder) -> Mesh {
    let mut m = if b.is_empty() { placeholder_mesh() } else { meshkit::into_mesh(b) };
    m.asset_usage = bevy::asset::RenderAssetUsages::RENDER_WORLD;
    m
}

#[allow(clippy::too_many_arguments)]
fn setup_world(
    mut commands: Commands,
    data: Res<Data>,
    look: Res<TheLook>,
    tl: Res<Timeline>,
    orbit: Res<Orbit>,
    tilt: Res<Tilt>,
    shot: Option<Res<ShotPlanArgs>>,
    forced: Res<ForcedSeason>,
    debug: Res<GroundDebug>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut ground_mats: ResMut<Assets<terrain::GroundMaterial>>,
    mut built_mats: ResMut<Assets<built::BuiltMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut tree_mats: ResMut<Assets<tree_fade::TreeMaterial>>,
    mut cut_mats: ResMut<Assets<cut::CutStandard>>,
) {
    let (r, g) = (&data.r, &data.g);
    let lk: &Look = &look;
    let k = tl.t.floor() as usize;
    // the region's own year (region_year.rs), and a season held on the command line, a season of it,
    // drawn at the date it falls on
    let year = region_year::of(r);
    if r.land.as_ref().is_some_and(|l| l.year.is_some()) {
        eprintln!("{}", year.said());
    }
    let forced = ForcedSeason(forced.0.map(|s| year.date_of(s)));
    let phase = season_phase(&SeasonClock::default(), forced.0);
    // ground: one heightfield, its patchwork painted per pixel from the year's land mix
    // (task C, the land) the year's land is worked out once, for its parcels and for its wood and heath
    let land = world::year_land(r, g, k);
    let year_cells = images.add(terrain::parcel_image(g, terrain::year_parcels(r, g, k, &land)));
    let year_field = images.add(terrain::field_image(g, land.field));
    let fixed_cells = images.add(terrain::parcel_image(g, terrain::fixed_parcels(r, g)));
    // (no trees yet: the year's are summed into it as they are built, `year::rebuild_year`)
    let year_canopy = images.add(canopy::Canopy::blank(g.w, g.h));
    // (and on a planet's land no woods' floor laid yet: the mean all over, as each year's trees
    // are, `year::rebuild_year`)
    let year_floors = images.add(terrain::floors_image(&g.sites, crate::woods::on_planet(&g.conditions)));
    let terrain_mat = ground_mats.add(terrain::GroundMaterial {
        base: StandardMaterial { perceptual_roughness: lk.surfaces.ground, reflectance: lk.surfaces.ground_reflectance, ..default() },
        extension: terrain::Patchwork {
            params: terrain::patchwork_params(r, g, phase, debug.0),
            year: year_cells.clone(),
            fixed: fixed_cells,
            paint: lk.land.uniform(),
            overlay: images.add(overlay::blank(r)),
            rivers: images.add(world::timed("far rivers", || terrain::river_far(g))),
            field: year_field.clone(),
            sea_paint: lk.sea.uniform(),
            shore: images.add(terrain::shore_image(g)),
            surface: lk.water_surface.uniform(look::FOLLOW_THE_GAME),
            conditions: terrain::GroundField { size: conditions::size(&g.conditions) },
            conditions_field: images.add(world::timed("the ground from its conditions", || conditions::image(&g.conditions, living::Catalogue::standard(), &lk.ground_cover))),
            sites: images.add(terrain::sites_image(&g.sites)),
            floors: year_floors.clone(),
            canopy: year_canopy.clone(),
            cut: Vec4::ZERO,
        },
    });
    for chunk in terrain::terrain_chunks(g) {
        commands.spawn((Mesh3d(meshes.add(chunk)), MeshMaterial3d(terrain_mat.clone()), GroundMesh));
    }
    // and the ground beyond the map's edge, down to the deep floor (Lexi 122)
    commands.spawn((Mesh3d(meshes.add(terrain::edge_apron(g))), MeshMaterial3d(terrain_mat.clone()), GroundMesh));

    // the sea: a deep floor beyond the map, under the sea's surface. It is cut with the rest (cut.rs):
    // until 21 December 2026 it was not, and on the camera's side it hid the cut's face below it,
    // so that the face ended in a straight edge over a field of blue
    let (w, h) = (r.w as f32, r.h as f32);
    commands.spawn((
        Mesh3d(meshes.add(terrain::plane(-4.0 * w, -4.0 * h, 5.0 * w, 5.0 * h, terrain::SEA_FLOOR))),
        MeshMaterial3d(cut_mats.add(cut::standard(StandardMaterial { base_color: lk.water.sea_floor.color(), perceptual_roughness: 1.0, ..default() }))),
    ));
    // (the sea's surface is terrain.rs's, with its own shader)

    // rivers do not change
    let river_mat = cut_mats.add(cut::standard(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: lk.surfaces.river, reflectance: lk.surfaces.river_reflectance, ..default() }));
    commands.spawn((Mesh3d(meshes.add(non_empty(network::rivers(g, lk)))), MeshMaterial3d(river_mat.clone()), bevy::light::NotShadowCaster));

    // year meshes start empty; rebuild_year fills them (`year::handles` makes their handles and
    // `year::spawn` their entities, from the table of a year's meshes)
    let vc = vertex_coloured(&mut materials, lk, lk.surfaces.buildings);
    let meshes_of_year = year::handles(&mut meshes, year::MESHES);
    // trees: what is green all year as it is; the leaves of the broadleaves under a material
    // that turns with the seasons; their bare limbs, flat blades seen from both sides. The
    // leaves and the limbs of a group are shown turn about (`seasons`), so winter costs no rebuild.
    // (each fades far off into the woods' canopy the ground paints there: tree_fade.rs, Lexi 86)
    let foliage = || StandardMaterial { base_color: Color::WHITE, perceptual_roughness: lk.surfaces.foliage, reflectance: lk.surfaces.painted_reflectance, ..default() };
    let evergreen_mat = tree_mats.add(tree_fade::material(foliage()));
    let tree_mat = tree_mats.add(tree_fade::material(foliage()));
    let bare_mat = tree_mats.add(tree_fade::material(bare_limb_material(lk)));
    // houses and works (churches, farm buildings and bridges among them) are drawn in a
    // material that winter lies on; the trains keep the plain one, an engine being warm
    let built_mat = built_mats.add(built::material_at(lk, year.snow_and_frost(phase), lk.surfaces.buildings));
    // and so is what lies flat on the ground (the yards of the works, their ponds, the farm
    // lanes, the roads and the railway's track): frost on the yards, ice on a mill pond.
    // The roads and the track are marked as trodden clear, so winter leaves them as easy
    // to follow as summer does; they are in this material all the same, because where a
    // lane meets a road the two lie at one height, and which of two materials is drawn
    // over the other there is not the same from one run of the program to the next
    let yards_mat = built_mats.add(built::material_at(lk, year.snow_and_frost(phase), lk.surfaces.paths));
    let smoke_mat = cut_mats.add(cut::standard(smoke_material(lk)));
    // the year's entities go in three runs, with the season's materials and the train's queued
    // between them where they always were: the trees (made first), then the houses and the
    // works (made second and third), then the rest
    // on a planet's land each group of the broadleaves goes by one of its years of the leaves
    // (conditions.rs `LeafYears`), its leaves under a material of their own, tinted for it
    // (`own_leaves`), and faded far off as the others are
    let leaves_as_made = tree_mats.get(&tree_mat).cloned();
    let own: Vec<(living::Leafing, Handle<tree_fade::TreeMaterial>)> = g.conditions.leaf.years.iter().filter_map(|&y| Some((y, tree_mats.add(leaves_as_made.clone()?)))).collect();
    let mut fading = vec![evergreen_mat.clone(), tree_mat.clone(), bare_mat.clone()];
    fading.extend(own.iter().map(|(_, m)| m.clone()));
    commands.insert_resource(tree_fade::TreeMats(fading));
    if !own.is_empty() {
        eprintln!("the land's years of the leaves: {}", g.conditions.leaf.summary());
    }
    // (and the canopy the ground paints far off where the trees have gone goes by the same, a
    // group's slot its number: canopy.rs `Years`, year.rs `tree_canopy`)
    commands.insert_resource(canopy::Years((0..isostate_gen::trees::LEAF_GROUPS).map(|g| (g, own.get(g).map(|&(y, _)| y))).collect()));
    let mats = year::Materials { built: built_mat.clone(), flat: yards_mat.clone(), smoke: smoke_mat.clone(), evergreen: evergreen_mat, leaves: tree_mat.clone(), bare: bare_mat, own };
    let mut drawers = handover::Drawers::default();
    year::spawn(&mut commands, &meshes_of_year, year::MESHES, &mats, ..1, &mut drawers);
    commands.insert_resource(SeasonMats { terrain: terrain_mat, trees: tree_mat, rivers: river_mat, built: [built_mat.clone(), yards_mat.clone()], smoke: smoke_mat.clone(), forced: forced.0 });
    year::spawn(&mut commands, &meshes_of_year, year::MESHES, &mats, 1..3, &mut drawers);
    commands.insert_resource(TrainAssets::new(lk, &mut meshes, vc.clone()));
    year::spawn(&mut commands, &meshes_of_year, year::MESHES, &mats, 3.., &mut drawers);
    commands.insert_resource(mats);
    commands.insert_resource(Handles { year_cells, year_field, year_canopy, year_floors, meshes: meshes_of_year, drawers });

    // a warm low sun from the south-west, and soft sky light; the seasons
    // move it from the first frame on, so this is only where it starts
    spawn_sun(&mut commands, lk);

    // the camera
    let mut cam = spawn_view_camera(&mut commands, lk, &orbit, tilt.0, debug.0);
    cam.insert((MainCam, IsDefaultUiCamera));
    if let Some(shot) = shot {
        let mut img = Image::new_target_texture(shot.size.0, shot.size.1, TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let handle = images.add(img);
        cam.insert(RenderTarget::Image(handle.clone().into()));
        commands.insert_resource(ShotPlan {
            views: shot.views.clone(),
            index: 0,
            image: handle,
            frames: shot.frames,
            countdown: shot.frames,
            capturing: 0,
            wait: shot.wait,
            default_dist: shot.default_dist,
            default_look: shot.default_look,
            default_season: forced.0,
            strip: shot.strip,
            pan: shot.pan,
            slid: (0.0, 0),
            crop: shot.crop,
            moment: 0,
            taken: Default::default(),
        });
    }
}

/// The sun, as the look has it at midsummer; `seasons` (or the lab) moves it from there.
fn spawn_sun(commands: &mut Commands, lk: &Look) {
    commands.spawn((
        Sun,
        DirectionalLight { color: lk.sun.colour(1.0), illuminance: lk.sun.strength(1.0), shadow_maps_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, lk.sun.turn, -lk.sun.height(1.0), 0.0)),
        sun_cascades(lk, 1.0),
    ));
}

/// The steps of fineness the sun's shadows are drawn in (`shadows` in the look), the finest
/// drawn over a stretch `near` times as long as the look has it: `shots::near_scale` of the
/// camera's distance, so that nearer than the close view the shadows are as fine, by the
/// picture, as they are there (round 47: from 0.4 a shadow's step was four times as coarse).
fn sun_cascades(lk: &Look, near: f32) -> bevy::light::CascadeShadowConfig {
    let first = (lk.shadows.first_far * near).max(0.2);
    CascadeShadowConfigBuilder { num_cascades: lk.shadows.cascades, first_cascade_far_bound: first, maximum_distance: lk.shadows.max_distance.max(first), ..default() }.build()
}

/// The sun at a phase of the year (0 midwinter, 0.5 midsummer): its strength, its colour and where it stands.
fn sun_at(lk: &Look, phase: f32) -> (f32, Color, Transform) {
    // the sun rides higher and warmer in summer
    sun_of(lk, 0.5 - 0.5 * (phase * std::f32::consts::TAU).cos())
}

/// The sun's strength, colour and place as high as `summer` puts it (0 the island's midwinter
/// noon, 1 its midsummer's: `look::Sun`; a region's own, region_year.rs `sun_summer`).
fn sun_of(lk: &Look, summer: f32) -> (f32, Color, Transform) {
    (lk.sun.strength(summer), lk.sun.colour(summer), Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, lk.sun.turn, -lk.sun.height(summer), 0.0)))
}

/// The material of the bare limbs of the broadleaf trees: each limb is one
/// flat blade, so it is drawn from both sides, and lets half the light
/// through, so that the side turned from the sun is not a black spike.
fn bare_limb_material(lk: &Look) -> StandardMaterial {
    StandardMaterial { base_color: Color::WHITE, perceptual_roughness: lk.surfaces.foliage, reflectance: lk.surfaces.painted_reflectance, diffuse_transmission: lk.surfaces.bare_limb_translucence, double_sided: true, cull_mode: None, ..default() }
}

/// The material of smoke: white, matt, letting some light through, and thin:
/// a plume's corners carry how solid it is there (its colour's alpha), so it
/// fades to nothing downwind.
fn smoke_material(lk: &Look) -> StandardMaterial {
    StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 1.0, reflectance: 0.0, diffuse_transmission: lk.surfaces.smoke_translucence, alpha_mode: AlphaMode::Blend, ..default() }
}

/// The camera the island is seen through, with everything the look gives it:
/// the lens, the tonemapping and exposure, the haze, bloom, ambient occlusion
/// and (if asked for) the tilt-shift. The game and the lab both spawn theirs
/// here, so the lab's picture is taken through the game's own camera.
fn spawn_view_camera<'a>(commands: &'a mut Commands, lk: &Look, orbit: &Orbit, tilt: bool, ground_debug: bool) -> EntityCommands<'a> {
    let mut cam = commands.spawn((
        Camera3d::default(),
        Hdr,
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection { fov: FOV_DEG.to_radians(), near: 0.05, far: 2000.0, ..default() }),
        tonemapping(lk.post.tonemapping),
        Exposure { ev100: lk.post.exposure },
        bevy::anti_alias::smaa::Smaa::default(),
        DistanceFog {
            color: lk.haze.colour.color(),
            directional_light_color: lk.haze.sun_glow.color().with_alpha(lk.haze.sun_glow_strength),
            directional_light_exponent: lk.haze.sun_glow_tightness,
            falloff: haze_falloff(lk, orbit_transform(orbit).translation.y, orbit.dist),
        },
        orbit_transform(orbit),
    ));
    if lk.ambient_occlusion.temporal {
        // the edges smoothed over the frames before, the camera nudged by a fraction of a
        // pixel each frame, and the ambient occlusion's grain drawn afresh each frame (Bevy
        // turns its noise with the jitter), so that the grain is resolved over frames and
        // moves with the scene instead of standing still on the screen. It brings the
        // depth and motion prepasses with it, and needs Msaa::Off, as above. It takes the
        // place of SMAA, which would sharpen the jitter back in
        cam.remove::<bevy::anti_alias::smaa::Smaa>();
        cam.insert(bevy::anti_alias::taa::TemporalAntiAliasing::default());
        // the smoothing softens the picture a little; this gives the edges back
        let s = lk.ambient_occlusion.temporal_sharpening;
        if s > 0.0 {
            cam.insert(bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening { enabled: true, sharpening_strength: s, denoise: false });
        }
    }
    if lk.post.bloom > 0.0 && !ground_debug {
        cam.insert(Bloom { intensity: lk.post.bloom, ..Bloom::NATURAL });
    }
    if lk.ambient_occlusion.on {
        let ao = &lk.ambient_occlusion;
        cam.insert(ScreenSpaceAmbientOcclusion {
            quality_level: match ao.quality {
                look::Quality::Low => ScreenSpaceAmbientOcclusionQualityLevel::Low,
                look::Quality::Medium => ScreenSpaceAmbientOcclusionQualityLevel::Medium,
                look::Quality::High => ScreenSpaceAmbientOcclusionQualityLevel::High,
                look::Quality::Ultra => ScreenSpaceAmbientOcclusionQualityLevel::Ultra,
            },
            radius: ao.radius,
            constant_object_thickness: ao.thickness,
        });
    }
    if ground_debug {
        // flat class colours must reach the image unchanged
        cam.insert(Tonemapping::None);
    }
    if tilt {
        cam.insert(tilt_shift(lk, orbit.dist));
    }
    cam
}

/// The miniature look at a camera distance: only what the camera looks at is sharp.
fn tilt_shift(lk: &Look, dist: f32) -> DepthOfField {
    DepthOfField { mode: DepthOfFieldMode::Gaussian, focal_distance: dist, aperture_f_stops: lk.tilt_shift.f_stops(dist), ..default() }
}

/// Vertical field of view of the camera, in degrees.
const FOV_DEG: f32 = 30.0;

/// The look file's name for a tonemapper, as Bevy's.
fn tonemapping(t: look::Tonemap) -> Tonemapping {
    match t {
        look::Tonemap::None => Tonemapping::None,
        look::Tonemap::Linear => Tonemapping::Linear,
        look::Tonemap::Reinhard => Tonemapping::Reinhard,
        look::Tonemap::ReinhardLuminance => Tonemapping::ReinhardLuminance,
        look::Tonemap::AcesFitted => Tonemapping::AcesFitted,
        look::Tonemap::Agx => Tonemapping::AgX,
        look::Tonemap::SomewhatBoringDisplayTransform => Tonemapping::SomewhatBoringDisplayTransform,
        look::Tonemap::TonyMcMapface => Tonemapping::TonyMcMapface,
        look::Tonemap::BlenderFilmic => Tonemapping::BlenderFilmic,
        look::Tonemap::KhronosPbrNeutral => Tonemapping::KhronosPbrNeutral,
    }
}

/// The haze, by how far a thing is across the map from the camera, whatever the camera's
/// height (Lexi 83: from low and far off the land "looks blueish when it should be forests /
/// grass", and the haze should not "kick in only near the ground"; until 30 November 2026 it
/// began at 1.2 and was complete at 4 times the camera's distance from what it looked at, so a
/// camera low and near hazed land a few cells off). The haze begins `haze.start` cells across
/// the map and is complete at `haze.end`, as if it were measured round a cylinder about the
/// camera: the renderer measures it from the camera straight, so each is put as far from the
/// camera as a spot on the sea's level that many cells across lies (`height` the camera's over
/// the sea). Everything on the map stands near that level, so for it this is the same.
///
/// From far off it begins and ends no nearer than `HAZE_START_PER_DIST` and `HAZE_END_PER_DIST`
/// times the camera's distance (`dist`) from what it looks at. Until 21 December 2026 the cells
/// alone held there too: from the furthest the camera went the middle of the view stood some
/// 135 cells across, half way into the haze, and a region larger than the old island was drawn
/// as a corner of land in a blue field, its far half gone into the haze whole.
fn haze_falloff(lk: &Look, height: f32, dist: f32) -> FogFalloff {
    let at = |across: f32| across.hypot(height.max(0.0));
    let (start, end) = (lk.haze.start.max(HAZE_START_PER_DIST * dist), lk.haze.end.max(HAZE_END_PER_DIST * dist));
    FogFalloff::Linear { start: at(start), end: at(end) }
}

/// The haze from far off, in times the camera's distance (`haze_falloff`): where it begins and
/// where it is complete. The rule it had at every distance until 30 November 2026 (picked by hand
/// then), kept for the far views, where it hazes the horizon and nothing the view looks at.
const HAZE_START_PER_DIST: f32 = 1.2;
const HAZE_END_PER_DIST: f32 = 4.0;

/// How much of a cell the camera's eye keeps above the ground drawn, for a picture
/// (`clear_pitch`).
const VIEW_CLEARANCE: f32 = 0.05;

/// The tilt a picture's camera (`--view`) looks down at: the one asked for, or, where the ground
/// between the camera and the spot it looks at rises into that line (a view across a mountain's
/// slope, its fall or its rapids, from below the hill behind), the least tilt above it, in steps of
/// two degrees, that keeps the line over the ground: by `VIEW_CLEARANCE` at the eye, and by less
/// the nearer the spot, which is on the ground, as `eye_floor` asks of the player's view. (Asked
/// for the whole of it from the line's first step on, a view over flat ground from nearer than a
/// cell and a half was always taken from straight above.) Radians.
fn clear_pitch(g: &Ground, target: Vec3, yaw: f32, pitch: f32, dist: f32) -> f32 {
    let mut p = pitch;
    while p < 89f32.to_radians() {
        let dir = Vec3::new(yaw.sin() * p.cos(), p.sin(), yaw.cos() * p.cos());
        let clear = (1..=32).all(|i| {
            // (the line comes down to the spot, so the clearance shrinks toward it)
            let t = i as f32 / 32.0;
            let at = target + dir * (dist * t);
            // (off the map there is only the sea)
            let off = at.x < 0.0 || at.z < 0.0 || at.x > g.w as f32 || at.z > g.h as f32;
            off || at.y >= world::height_at(g, at.x, at.z).max(0.0) + VIEW_CLEARANCE * t
        });
        if clear {
            break;
        }
        p += 2f32.to_radians();
    }
    p.min(89f32.to_radians()).max(pitch)
}

fn orbit_transform(o: &Orbit) -> Transform {
    let p = o.tilt();
    let dir = Vec3::new(o.yaw.sin() * p.cos(), p.sin(), o.yaw.cos() * p.cos());
    Transform::from_translation(o.target + dir * o.dist).looking_at(o.target, Vec3::Y)
}

/// How far the camera's eye keeps over the ground drawn, in cells: more than the lens's nearest
/// (0.05), so that it never cuts into the ground.
const EYE_CLEARANCE: f32 = 0.06;

/// The least and the most tilt the player may give the view with the right button. Radians.
const LOWEST_TILT: f32 = 0.22;
const HIGHEST_TILT: f32 = 1.5;

/// How far the rest of the camera's line to the spot it looks at keeps over the ground drawn, past
/// the eye's first stretch (`eye_floor`), in cells, at the eye's end: enough that a shoulder of the
/// ground between does not stand in the way. Toward the spot, which is on the ground, it shrinks
/// in step with the way left.
const LINE_CLEARANCE: f32 = 0.02;

/// The least tilt, from the lowest the player may choose, at which the camera's eye stands
/// `EYE_CLEARANCE` over the ground drawn, and the first stretch of its line toward the spot it
/// looks at as well, where the lens's nearest would otherwise cut into a steep slope; and at which
/// the rest of that line keeps `LINE_CLEARANCE` over the ground, out to the close view's distance
/// from the eye (`shots::CLOSE_DIST`) and short of the last fifth to the spot, so that the ground
/// close in front of the eye does not hide what it looks at. A ridge further off than that is a
/// view of the ridge, and is kept. Lexi, 7 December 2026: "Let the player zoom in even closer";
/// from the nearest, low, the eye stood under a slope that rose behind the spot looked at, as it
/// could already in steep country from 1.5. Found to two degrees, then halved down to a twentieth
/// of one. Radians.
fn eye_floor(g: &Ground, target: Vec3, yaw: f32, dist: f32) -> f32 {
    let clear = |p: f32| {
        let dir = Vec3::new(yaw.sin() * p.cos(), p.sin(), yaw.cos() * p.cos());
        // whether the spot `back` along the line from the eye is `by` over the ground
        let over = |back: f32, by: f32| {
            let at = target + dir * (dist - back);
            // (off the map there is only the sea)
            let off = at.x < 0.0 || at.z < 0.0 || at.x > g.w as f32 || at.z > g.h as f32;
            off || at.y >= world::height_at(g, at.x, at.z).max(0.0) + by
        };
        let stretch = (dist * 0.25).min(0.12);
        let reach = (dist * 0.8).min(shots::CLOSE_DIST);
        (0..=4).all(|i| over(stretch * i as f32 / 4.0, EYE_CLEARANCE))
            && (1..=12).all(|i| {
                // (the line comes down to the spot, so the clearance shrinks toward it)
                let back = stretch + (reach - stretch) * i as f32 / 12.0;
                over(back, LINE_CLEARANCE * (dist - back) / dist)
            })
    };
    if clear(LOWEST_TILT) {
        return LOWEST_TILT;
    }
    let step = 2f32.to_radians();
    let mut hi = LOWEST_TILT + step;
    while hi < HIGHEST_TILT && !clear(hi) {
        hi += step;
    }
    if hi >= HIGHEST_TILT {
        return HIGHEST_TILT;
    }
    let mut lo = hi - step;
    while hi - lo > 0.05f32.to_radians() {
        let mid = 0.5 * (lo + hi);
        if clear(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

/// One round of the seasons' own clock takes this many seconds, however fast
/// the years go by.
const SEASON_ROUND_SECS: f32 = 24.0;

/// The fastest the season moves to catch up with the date, in years a second.
const SEASON_GLIDE: f32 = 0.35;

/// The seasons' clock. Where the clock shows a month, and a year takes long
/// enough to follow (`clock::FOLLOW_YEAR_SECS`: the two slowest speeds, and a
/// clock that is stopped), the season is the date's: the ground, the trees,
/// the sun and the date agree. A year that goes by faster would strobe the
/// fields and the sun, so then the seasons turn in real time on a calm round
/// of their own, one in `SEASON_ROUND_SECS`. Where the clock shows a year and
/// no month (a year gone by, a still), a stopped clock holds the season where
/// it is. The season never jumps: it eases onto the date the short way round.
#[derive(Resource, Clone, Copy, Debug)]
struct SeasonClock {
    /// phase of the year: 0 midwinter, 0.25 spring, 0.5 midsummer, 0.75 autumn
    phase: f32,
    /// the season on screen is the date's
    follows: bool,
    /// the date's year goes by in less than a round of the seasons' own
    /// clock: the season is then shown in steps twice as long, so that the
    /// ground, the trees and the sun are touched no oftener than on that round
    coarse: bool,
}

impl Default for SeasonClock {
    /// High summer: where a picture or a recorded run opens.
    fn default() -> Self {
        SeasonClock { phase: 0.55, follows: false, coarse: false }
    }
}

impl SeasonClock {
    /// Move on by `dt` seconds of real time, with the year's clock at `t`
    /// years and running at `speed` years a second (or stopped). `dated` says
    /// the clock is showing a month.
    fn advance(&mut self, playing: bool, speed: f32, t: f32, dt: f32, dated: bool) {
        // a long frame must not show as a jump of the season
        let dt = dt.clamp(0.0, 0.1);
        self.follows = dated && (!playing || speed <= 1.0 / clock::FOLLOW_YEAR_SECS + 1e-4);
        self.coarse = self.follows && playing && speed > 1.0 / SEASON_ROUND_SECS + 1e-4;
        if self.follows {
            // ease onto the date the short way round, then stay on it; from far off
            // (a clock stopped after running fast) at a glide, half a year in a second and a half
            let d = (t.fract() - self.phase + 0.5).rem_euclid(1.0) - 0.5;
            let most = SEASON_GLIDE * dt;
            self.phase += (d * (1.0 - (-4.0 * dt).exp())).clamp(-most, most);
        } else if playing {
            self.phase += dt / SEASON_ROUND_SECS;
        }
        self.phase = self.phase.rem_euclid(1.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn season_clock(time: Res<Time>, tl: Res<Timeline>, data: Res<Data>, live: Option<Res<live::Live>>, stills: Option<Res<ShotPlanArgs>>, game: Option<Res<game::Game>>, mut clock: ResMut<SeasonClock>, mut held: Local<Option<f32>>) {
    // a card that waits for the player stops the clock, which would ease the season onto the
    // date (at a year's turn, midwinter): it holds the season where it stands instead, until the
    // clock is played or moved (Lexi 88: "the pop-ups of choices resets the visual seasons")
    let card = game.as_ref().is_some_and(|g| g.modal());
    if card && held.is_none() {
        *held = Some(tl.t);
    }
    if let Some(at) = *held {
        if card || (!tl.playing && (tl.t - at).abs() < 1e-4) {
            return;
        }
        *held = None;
    }
    let dated = shown_date(&tl, &data, live.as_deref(), stills.is_some()).is_some();
    clock.advance(tl.playing, tl.speed, tl.t, time.delta_secs(), dated);
}

/// The date the top bar shows, where it shows a month: wherever the clock
/// stands inside a year, and at the turn of the year a game is in. On the
/// turn of a year gone by (and at the end of the last), and in every still,
/// the bar shows that year alone, which is the year the map is of.
fn shown_date(tl: &Timeline, data: &Data, live: Option<&live::Live>, stills: bool) -> Option<clock::Date> {
    if stills {
        return None;
    }
    let r = &data.r;
    let in_progress = live.is_some() && tl.t.floor() as usize >= data.latest() && r.filled < r.ny;
    (!clock::on_turn(tl.t) || in_progress).then(|| clock::date(r.y0, tl.t))
}

/// Phase of the year for the ground, the trees, the sun and the date: the
/// seasons' clock, or the season a screenshot asked for.
fn season_phase(clock: &SeasonClock, forced: Option<f32>) -> f32 {
    match forced {
        Some(f) => f.rem_euclid(1.0),
        // 96 steps to the year, each given from a little inside it so that
        // `seasons`, which counts 192, sees every other one of its own
        None if clock.coarse => ((clock.phase * 96.0).floor() + 0.25) / 96.0,
        None => clock.phase,
    }
}

/// The step of the year a phase is in, 192 to the year, about twice a week: the materials that go
/// by the season are written anew only as it moves one (`seasons`, canopy.rs `tell_ground`).
pub fn season_step(phase: f32) -> i32 {
    (phase * 192.0).floor() as i32
}

fn seasons(
    clock: Res<SeasonClock>,
    sm: Res<SeasonMats>,
    data: Res<Data>,
    look: Res<TheLook>,
    mut materials: ResMut<Assets<cut::CutStandard>>,
    mut ground_mats: ResMut<Assets<terrain::GroundMaterial>>,
    mut built_mats: ResMut<Assets<built::BuiltMaterial>>,
    mut tree_mats: ResMut<Assets<tree_fade::TreeMaterial>>,
    (lakes, mut seas): (Option<Res<terrain::LakeWater>>, ResMut<Assets<terrain::SeaMaterial>>),
    mut sun: Query<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut last: Local<Option<i32>>,
) {
    let _frames = frames::span(frames::Sys::Seasons);
    let ph = season_phase(&clock, sm.forced);
    // only touch the materials when the season visibly moves, about twice a week
    let step = season_step(ph);
    if *last == Some(step) {
        return;
    }
    *last = Some(step);
    // every look below goes by the region's own year (region_year.rs): what grows, the cold and
    // the sun each as its months and its latitude say
    let year = region_year::of(&data.r);
    // the ground shader draws the crops, grass, heather and frost of the season: the date, at which
    // a place's own months are read (the ground from its conditions), and the island's looks at
    // the region's own year
    if let Some(mut m) = ground_mats.get_mut(&sm.terrain) {
        m.extension.params.season = ph;
        m.extension.params.isle = year.isle(ph);
        m.extension.params.cold = year.cold(ph);
    }
    // snow lies on what is built in the depth of winter, frost on the ground round it, and
    // its gardens are bare: the buildings' material is told the season and does the rest
    // per pixel (built.wesl), so winter rebuilds no mesh. Outside the winter (seven months
    // in twelve) its numbers do not change and it is left alone
    let winter = built::params_at(&look, year.snow_and_frost(ph));
    for h in &sm.built {
        if built_mats.get(h).is_some_and(|m| m.extension.params.amounts != winter.amounts) {
            if let Some(mut m) = built_mats.get_mut(h) {
                // (the map view's fade is the map's own: overlay.rs `base_scenery`)
                m.extension.params = built::WinterParams { fade: m.extension.params.fade, ..winter };
            }
        }
    }
    // and smoke stands a little fuller in the cold
    let full = built::smoke_fullness_at(&look, year.snow_and_frost(ph).1);
    if materials.get(&sm.smoke).is_some_and(|m| m.base.base_color.alpha() != full) {
        if let Some(mut m) = materials.get_mut(&sm.smoke) {
            m.base.base_color = Color::WHITE.with_alpha(full);
        }
    }
    // the leaves turn: 0 midwinter, 0.25 spring, 0.5 summer, 0.75 autumn; and each group of
    // broadleaf trees is in leaf from spring to autumn and shows its bare limbs through the
    // winter (`show_trees`). They go by the seasons' clock, as the ground and the sun do, so
    // a wood is gold, bare and green again once a round at any speed of the years, and holds
    // while paused
    if let Some(mut m) = tree_mats.get_mut(&sm.trees) {
        m.base.base_color = leaf_tint(&look, year.leaves(ph));
    }
    // the rivers go to steel in the depth of winter
    if let Some(mut m) = materials.get_mut(&sm.rivers) {
        let t = year.river_tint(&look, ph);
        m.base.base_color = Color::srgb(t[0], t[1], t[2]);
    }
    // and the lakes with them, drawn in the sea's water
    if let Some(mut m) = lakes.and_then(|l| seas.get_mut(&l.0)) {
        let t = year.river_tint(&look, ph);
        m.extension.params.tint = Vec4::new(t[0], t[1], t[2], 1.0);
    }
    let (strength, colour, stands) = sun_of(&look, year.sun_summer(ph));
    for (mut light, mut tf) in &mut sun {
        light.illuminance = strength;
        light.color = colour;
        *tf = stands;
    }
}

/// One of the three meshes a group of trees is drawn as.
#[derive(Clone, Copy, Debug, PartialEq)]
enum TreePart {
    Evergreen,
    Leaves(usize),
    BareLimbs(usize),
}

/// Whether a part of the trees shows at a phase of the year. Under a map view
/// (`aside`) none does: the woods would hide the wash under their leaves, and
/// bare limbs and conifers would speckle it. Otherwise a group of broadleaves
/// shows its leaves while it is in leaf and its bare limbs while it is not,
/// and what is evergreen always shows.
fn tree_part_shown(part: TreePart, phase: f32, aside: bool) -> bool {
    !aside
        && match part {
            TreePart::Evergreen => true,
            TreePart::Leaves(group) => in_leaf(phase, group),
            TreePart::BareLimbs(group) => !in_leaf(phase, group),
        }
}

/// Show and hide the trees' meshes. This is the one place that does: the
/// season and the map view both bear on it, and when each of them set the
/// trees' visibility for itself, the season put back the leaves a map view
/// had hidden (and the conifers and bare limbs were never hidden at all).
/// And the distance: a piece of the trees with a box (a square of the
/// island, `year::cut_squares`) that is all further from the camera than
/// the trees fade out by is left out of the drawing (Lexi 110). It runs every
/// frame over the trees' pieces, a few hundred, and writes only what changes.
#[allow(clippy::type_complexity)]
fn show_trees(
    clock: Res<SeasonClock>,
    sm: Option<Res<SeasonMats>>,
    data: Option<Res<Data>>,
    ov: Res<overlay::MapOverlay>,
    debug: Res<GroundDebug>,
    cams: Query<(&GlobalTransform, &Projection, &Camera), With<MainCam>>,
    mut trees: Query<(Option<&Leaves>, Option<&BareLimbs>, Option<&OwnYear>, Option<&bevy::camera::primitives::Aabb>, &mut Visibility), Or<(With<Leaves>, With<BareLimbs>, With<Evergreen>)>>,
) {
    let ph = season_phase(&clock, sm.and_then(|sm| sm.forced));
    // (the broadleaves by the region's own year, region_year.rs: a real place's by its own, below)
    let leaf_ph = data.map_or(ph, |d| region_year::of(&d.r).leaves(ph));
    // `--ground-debug` shows the ground alone (and `ISOSTATE_TREES_AS_CANOPY` the canopy in the trees' place)
    let aside = canopy::trees_aside(&ov, &debug);
    // where the main camera is, and how far from it the trees have all gone
    let reach = cams.iter().next().and_then(|(tf, proj, cam)| match proj {
        Projection::Perspective(p) => Some((tf.translation(), tree_fade::gone_beyond(p.fov, cam.physical_viewport_size().map_or(1000.0, |s| s.y as f32)))),
        _ => None,
    });
    for (leaves, bare, own, aabb, mut vis) in &mut trees {
        let part = match (leaves, bare) {
            (Some(l), _) => TreePart::Leaves(l.0),
            (None, Some(b)) => TreePart::BareLimbs(b.0),
            (None, None) => TreePart::Evergreen,
        };
        // (a real place's trees by its own year, read at the date)
        let ph = own.map_or(leaf_ph, |o| o.0.island_phase(living::phase_of(ph)));
        let far = matches!((reach, aabb), (Some((at, gone)), Some(b)) if tree_fade::out_of_reach(at, b, gone));
        vis.set_if_neq(if tree_part_shown(part, ph, aside) && !far { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The leaves of broadleaves that go by a year of their own (`OwnYear`: a showcase's real place's,
/// a planet's land's) tinted for it: gold when its trees are, not when the island's are. Their
/// showing and hiding is `show_trees`'s.
fn own_leaves(clock: Res<SeasonClock>, sm: Option<Res<SeasonMats>>, look: Res<TheLook>, own: Query<(&OwnYear, &MeshMaterial3d<tree_fade::TreeMaterial>), With<Leaves>>, mut tree_mats: ResMut<Assets<tree_fade::TreeMaterial>>, mut last: Local<Option<i32>>) {
    let ph = season_phase(&clock, sm.and_then(|sm| sm.forced));
    // only when the season moves, as `seasons` does
    let step = (ph * 192.0).floor() as i32;
    if *last == Some(step) || own.is_empty() {
        return;
    }
    *last = Some(step);
    for (year, m) in &own {
        if let Some(mut mat) = tree_mats.get_mut(&m.0) {
            mat.base.base_color = leaf_tint(&look.0, year.0.island_phase(living::phase_of(ph)));
        }
    }
}

/// How many of the trees' meshes are set to show, of how many (for `--script`'s `map`).
fn trees_showing(world: &mut World) -> (usize, usize) {
    let mut q = world.query_filtered::<&Visibility, Or<(With<Leaves>, With<BareLimbs>, With<Evergreen>)>>();
    q.iter(world).fold((0, 0), |(shown, all), v| (shown + (*v != Visibility::Hidden) as usize, all + 1))
}

/// What the leaves are multiplied by at a phase of the year.
fn leaf_tint(lk: &Look, phase: f32) -> Color {
    let t = lk.foliage.tint(phase);
    Color::srgb(t[0], t[1], t[2])
}

fn time_input(keys: Res<ButtonInput<KeyCode>>, mut tl: ResMut<Timeline>, data: Res<Data>, mut tilt: ResMut<Tilt>, cards: Res<game::CardOpen>) {
    // with a decision, the welcome or the end card up, the keys are the card's
    if cards.0 {
        return;
    }
    let last = data.latest() as f32;
    if keys.just_pressed(KeyCode::Space) {
        if !tl.playing && tl.t >= (data.r.ny - 1) as f32 && !data.live {
            tl.t = 0.0;
        }
        tl.playing = !tl.playing;
    }
    // in a game, forwards from the year in progress is the simulation's to give:
    // Right plays a month and Page Up plays on to the year's turn (game::next_clicks)
    let in_progress = data.live && tl.t.floor() >= last;
    if (keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::Period)) && !in_progress {
        tl.playing = false;
        tl.t = (tl.t.floor() + 1.0).min(last);
    }
    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::Comma) {
        // back to the turn the year began at, and from a turn to the one before
        tl.playing = false;
        tl.t = if clock::on_turn(tl.t) { (tl.t.floor() - 1.0).max(0.0) } else { tl.t.floor() };
    }
    if keys.just_pressed(KeyCode::PageUp) && !in_progress {
        tl.t = (tl.t.floor() + 10.0).min(last);
    }
    if keys.just_pressed(KeyCode::PageDown) {
        tl.t = (tl.t.floor() - 10.0).max(0.0);
    }
    // faster and slower go from one speed button to the next
    if keys.just_pressed(KeyCode::ArrowUp) {
        tl.speed = clock::step_speed(tl.speed, true);
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        tl.speed = clock::step_speed(tl.speed, false);
    }
    if keys.just_pressed(KeyCode::KeyT) {
        tilt.0 = !tilt.0;
    }
}

/// The pace is told whether the game goes on by itself: the clock running, or a sandbox's run on
/// under way (pace.rs draws fewer frames while it does not and nothing is touched).
fn tell_pace(tl: Res<Timeline>, sandbox: Option<Res<sandbox::Sandbox>>, pace: Option<ResMut<pace::Pace>>) {
    if let Some(mut pace) = pace {
        let lively = tl.playing || sandbox.is_some_and(|s| s.running());
        if pace.lively != lively {
            pace.lively = lively;
        }
    }
}

fn advance_time(time: Res<Time>, mut tl: ResMut<Timeline>, data: Res<Data>, game: Res<game::Game>, live: Option<Res<live::Live>>) {
    // a card that waits for the player stops the clock, however it came to be open
    if game.modal() && tl.playing {
        tl.playing = false;
    }
    if !tl.playing {
        return;
    }
    // a live game runs into the first month still to come and waits inside it
    // until that month arrives, and at December's end until the year does; where
    // the speed asked cannot be kept it goes at the pace that reaches December's
    // end as the year does, so that it rolls and does not stand (`YearWork::pace`)
    let end = (data.r.ny - 1) as f32;
    let dt = time.delta_secs();
    let on = tl.t + dt * tl.speed;
    let (cap, to) = match live.as_deref() {
        Some(l) if data.r.filled < data.r.ny => (clock::frontier(data.latest(), l.months), l.roll(tl.speed, tl.t, data.latest(), dt)),
        None if data.r.filled < data.r.ny => (clock::frontier(data.latest(), 11), on),
        _ => (end, on),
    };
    tl.t = to.min(cap);
    if tl.t >= end {
        tl.playing = false;
    }
}

// ------------------------------------------------------------------ camera

/// What a drag with the mouse is holding on to, from one frame to the next.
#[derive(Default)]
struct Drag {
    /// a drag belongs to the map only if it started on the map: left, right
    on_map: [bool; 2],
    /// the spot on the ground the left button took hold of: while it is held, that spot stays
    /// under the pointer (Lexi 1: the map ran away from the pointer at 1.5 to 2 times its speed)
    anchor: Option<Vec3>,
    /// where the pointer stood when the right button went down, to be put back there when it
    /// comes up: the pointer is hidden while the view turns, rather than wandering off over the
    /// window (Lexi 31)
    turn_from: Option<Vec2>,
}

/// The ray from the eye of an orbit through a point of the window.
fn orbit_ray(o: &Orbit, cam: &Camera, at: Vec2) -> Option<Ray3d> {
    cam.viewport_to_world(&GlobalTransform::from(orbit_transform(o)), at).ok()
}

/// Where a ray meets the level plane at height `y`, if it comes down to it ahead of the eye.
fn on_level(ray: Ray3d, y: f32) -> Option<Vec3> {
    let dy = ray.direction.y;
    if dy > -1e-3 {
        return None;
    }
    let t = (y - ray.origin.y) / dy;
    (t > 0.0).then(|| ray.origin + *ray.direction * t)
}

#[allow(clippy::too_many_arguments)]
fn camera_input(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    mut o: ResMut<Orbit>,
    data: Res<Data>,
    ui: Res<UiState>,
    mut drag: Local<Drag>,
    brush: Option<Res<ground::Brush>>,
    mut windows: Query<(&mut Window, &mut bevy::window::CursorOptions), With<bevy::window::PrimaryWindow>>,
    cams: Query<&Camera, With<MainCam>>,
    plan: Option<Res<ShotPlan>>,
    following: Option<Res<follow::Following>>,
    ov: Res<overlay::MapOverlay>,
) {
    let dt = time.delta_secs();
    // (with the brush in hand a drag with the left button paints, ground.rs; Shift, Ctrl or Alt
    // held makes it a drag of the map again, so the view can move without putting the brush
    // down: Lexi 7)
    let modifier = keys.any_pressed([
        KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::AltLeft, KeyCode::AltRight,
    ]);
    let painting = brush.is_some_and(|b| b.in_hand()) && !modifier;
    let fwd = Vec3::new(-o.yaw.sin(), 0.0, -o.yaw.cos());
    let right = Vec3::new(o.yaw.cos(), 0.0, -o.yaw.sin());
    let pan = o.dist * 0.0016;
    let furthest = shots::furthest(data.r.w, data.r.h);
    let cam = cams.iter().next();
    let mut window = windows.single_mut().ok();
    let pointer = window.as_ref().and_then(|(w, _)| w.cursor_position());
    for (i, b) in [MouseButton::Left, MouseButton::Right].into_iter().enumerate() {
        if buttons.just_pressed(b) {
            drag.on_map[i] = !ui.hover;
        }
    }
    // on a map view, Shift and a drag draws an area for the graph (graph.rs), and the view stays
    if buttons.just_pressed(MouseButton::Left) && graph::drawing(&keys, &ov) {
        drag.on_map[0] = false;
    }
    // the left button takes hold of the ground under the pointer
    if buttons.just_pressed(MouseButton::Left) {
        drag.anchor = match (cam, pointer) {
            (Some(cam), Some(at)) if drag.on_map[0] => orbit_ray(&o, cam, at).and_then(|r| ground_hit(&data.g, r)),
            _ => None,
        };
    }
    // while a train, an animal, a boat or a cart is followed the view is its (follow.rs): a drag
    // of the map and WASD do nothing rather than pull against it, and only a right click lets go
    // (Lexi, 13 December 2026); the wheel, R, F, Q, E and the right button still draw in and turn
    let following = following.is_some_and(|f| f.on());
    if buttons.pressed(MouseButton::Left) && drag.on_map[0] && !painting && !following {
        let held = match (drag.anchor, cam, pointer) {
            (Some(anchor), Some(cam), Some(at)) => orbit_ray(&o, cam, at).and_then(|r| on_level(r, anchor.y)).map(|hit| anchor - hit),
            _ => None,
        };
        match held {
            // a shift as long as the view is far is a pointer near the horizon: let it go
            Some(shift) if shift.length() < o.dist * 2.0 => {
                o.target.x += shift.x;
                o.target.z += shift.z;
            }
            Some(_) => {}
            // no hold on the ground (the pointer was over the sky, or no window): the old drag
            None => {
                let d = motion.delta;
                o.target -= right * d.x * pan;
                o.target += fwd * d.y * pan;
            }
        }
    }
    if !buttons.pressed(MouseButton::Left) {
        drag.anchor = None;
    }
    // the right button turns and tilts the view, with the pointer hidden and held still; with
    // the brush in hand it takes away instead, and Shift, Ctrl or Alt make it turn again (Lexi 55)
    if buttons.just_pressed(MouseButton::Right) && painting {
        drag.on_map[1] = false;
    }
    if buttons.just_pressed(MouseButton::Right) && drag.on_map[1] {
        if let Some((w, c)) = window.as_mut() {
            drag.turn_from = w.cursor_position();
            c.visible = false;
            c.grab_mode = bevy::window::CursorGrabMode::Locked;
        }
    }
    if buttons.pressed(MouseButton::Right) && drag.on_map[1] {
        let d = motion.delta;
        o.yaw -= d.x * 0.005;
        // (steeper from the tilt drawn, which the ground may hold above the one asked for, so it
        // answers at once; shallower from the one asked for, which the ground holds up)
        let from = if d.y > 0.0 { o.tilt() } else { o.pitch };
        o.pitch = (from + d.y * 0.004).clamp(LOWEST_TILT, HIGHEST_TILT);
    }
    if !buttons.pressed(MouseButton::Right) {
        if let Some(from) = drag.turn_from.take() {
            if let Some((w, c)) = window.as_mut() {
                c.visible = true;
                c.grab_mode = bevy::window::CursorGrabMode::None;
                w.set_cursor_position(Some(from));
            }
        }
    }
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
    };
    if lines != 0.0 && !ui.hover {
        // the wheel draws in on the spot under the pointer, which stays under it (Lexi 2);
        // with Shift held it draws in on the middle of the view, as it always did, and so it does
        // on a train or an animal the view follows (follow.rs)
        let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) || following;
        let spot = match (cam, pointer) {
            (Some(cam), Some(at)) if !shift => orbit_ray(&o, cam, at).and_then(|r| ground_hit(&data.g, r)).map(|p| (cam, at, p)),
            _ => None,
        };
        o.dist = wheel_zoom(o.dist, lines, furthest);
        if let Some((cam, at, p)) = spot {
            if let Some(now) = orbit_ray(&o, cam, at).and_then(|r| on_level(r, p.y)) {
                let shift = p - now;
                if shift.length() < o.dist * 2.0 {
                    o.target.x += shift.x;
                    o.target.z += shift.z;
                }
            }
        }
    }
    // with Shift held the view walks `WALK_FAST` times as fast (Lexi 113)
    let fast = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) { WALK_FAST } else { 1.0 };
    let kp = o.dist * 0.8 * dt * fast;
    let mut mv = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) { mv += fwd; }
    if keys.pressed(KeyCode::KeyS) { mv -= fwd; }
    if keys.pressed(KeyCode::KeyD) { mv += right; }
    if keys.pressed(KeyCode::KeyA) { mv -= right; }
    if !following {
        o.target += mv * kp;
    }
    if keys.pressed(KeyCode::KeyQ) { o.yaw += 1.2 * dt; }
    if keys.pressed(KeyCode::KeyE) { o.yaw -= 1.2 * dt; }
    if keys.pressed(KeyCode::KeyR) { o.dist = key_zoom(o.dist, -dt, furthest); }
    if keys.pressed(KeyCode::KeyF) { o.dist = key_zoom(o.dist, dt, furthest); }
    let (w, h) = (data.r.w as f32, data.r.h as f32);
    o.target.x = o.target.x.clamp(-10.0, w + 10.0);
    o.target.z = o.target.z.clamp(-10.0, h + 10.0);
    o.target.y += (view_level(&data.g, o.target, o.dist) - o.target.y) * (1.0 - (-3.0 * dt.max(1.0 / 30.0)).exp());
    // the eye kept over the ground: the least tilt the ground allows here is taken up at once, and
    // let go of over a second or so where the ground no longer asks it, back to the tilt the player
    // chose. A picture's view has its own (`clear_pitch`), so none is kept for one.
    o.floor = match plan {
        Some(_) => 0.0,
        None => next_floor(o.floor, eye_floor(&data.g, o.target, o.yaw, o.dist), dt),
    };
}

/// The camera's distance after the wheel is turned `lines` toward the player (nearer), or away,
/// from the nearest (`shots::NEAREST_DIST`) to the region's furthest (`shots::furthest`).
fn wheel_zoom(dist: f32, lines: f32, furthest: f32) -> f32 {
    (dist * (-lines * 0.12).exp()).clamp(shots::NEAREST_DIST, furthest)
}

/// The camera's distance after R (`secs` under nought: nearer, as far as the nearest) or F
/// (further, as far as the furthest) has been held so long.
fn key_zoom(dist: f32, secs: f32, furthest: f32) -> f32 {
    let d = dist * (1.0 + 1.5 * secs);
    if secs < 0.0 {
        d.max(shots::NEAREST_DIST)
    } else {
        d.min(furthest)
    }
}

/// The least tilt kept for the eye after a frame of `dt` seconds where the ground asks for
/// `need` (`eye_floor`): taken up at once, so the eye never goes under, and let go of over a
/// second or so, so the view settles back to the tilt asked for without a jump.
fn next_floor(floor: f32, need: f32, dt: f32) -> f32 {
    if need >= floor {
        need
    } else {
        floor + (need - floor) * (1.0 - (-2.5 * dt).exp())
    }
}

/// How many times as fast W, A, S and D walk the view with Shift held (Lexi 113: "Holding Shift
/// while WASDing should be faster").
const WALK_FAST: f32 = 3.0;

/// Where the view is told to be dragged at no height (Lexi 56: "it jumps up and down depending on
/// the terrain. It should be smoother when closer to the ground and disregard the height map
/// entirely once you're far enough away").
const LEVEL_NEAR: f32 = 20.0;
const LEVEL_FAR: f32 = 60.0;

/// The height the view's middle eases to: the ground under it, averaged over a ring as wide as a
/// tenth of the view's distance (a hedge or a knoll no longer lifts it) and no narrower than a
/// quarter of a cell, and from `LEVEL_NEAR` cells away drawn down to the sea's level, which it
/// reaches at `LEVEL_FAR`, where the ground's shape is no longer looked at. Until 29 November 2026
/// it was the ground at the one point under the view's middle, eased to at once. Nearer than the
/// close view the quarter shrinks with the distance (`shots::near_scale`, round 47): from 0.4 a
/// ring a quarter of a cell wide reached nearly as far as the camera stood, and on a crest or in
/// a hollow put the middle of the view well under or over the ground looked at.
fn view_level(g: &Ground, at: Vec3, dist: f32) -> f32 {
    let far = ((dist - LEVEL_NEAR) / (LEVEL_FAR - LEVEL_NEAR)).clamp(0.0, 1.0);
    let far = far * far * (3.0 - 2.0 * far);
    if far >= 1.0 {
        return 0.0;
    }
    let r = (dist * 0.1).clamp(0.25 * shots::near_scale(dist), 4.0);
    let mut sum = world::height_at(g, at.x, at.z).max(0.0) * 2.0;
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        sum += world::height_at(g, at.x + r * a.cos(), at.z + r * a.sin()).max(0.0);
    }
    (sum / 10.0) * (1.0 - far)
}

fn apply_camera(
    o: Res<Orbit>,
    tilt: Res<Tilt>,
    look: Res<TheLook>,
    mut commands: Commands,
    mut cams: Query<(Entity, &mut Transform, &mut DistanceFog, Option<&mut DepthOfField>), With<MainCam>>,
    mut suns: Query<&mut bevy::light::CascadeShadowConfig, With<Sun>>,
    mut near_was: Local<f32>,
) {
    // the sun's finest shadows drawn over a shorter stretch nearer than the close view (and only
    // when that has changed by a hundredth, since the steps are worked out again)
    let near = shots::near_scale(o.dist);
    if (near - *near_was).abs() > 0.01 {
        *near_was = near;
        for mut c in &mut suns {
            *c = sun_cascades(&look, near);
        }
    }
    for (e, mut t, mut fog, dof) in &mut cams {
        *t = orbit_transform(&o);
        fog.falloff = haze_falloff(&look, t.translation.y, o.dist);
        match (tilt.0, dof) {
            (true, Some(mut d)) => {
                d.focal_distance = o.dist;
                d.aperture_f_stops = look.tilt_shift.f_stops(o.dist);
            }
            (true, None) => {
                commands.entity(e).insert(tilt_shift(&look, o.dist));
            }
            (false, Some(_)) => {
                commands.entity(e).remove::<DepthOfField>();
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------------------ interface

/// The line in the corner when the hills are drawn taller than the game draws them (`relief`
/// not 1), and its tooltip's words; none at 1, so that the picture is the game's own.
fn relief_said(relief: f32) -> Option<(String, String)> {
    if relief == 1.0 {
        return None;
    }
    let all = newland::RELIEF * relief;
    let n = |x: f32| if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x:.1}") };
    Some((
        format!("Relief {}: heights drawn {} times", n(relief), n(all)),
        format!(
            "The land is drawn {} times as tall as it is. The game draws it {} times, and the Relief setting {} times more. Every height, grade and depth shown in numbers is true.",
            n(all),
            n(newland::RELIEF),
            n(relief)
        ),
    ))
}

/// The smallest window the game opens, in logical pixels (pictures with no window may be any size).
const MIN_WINDOW: (f32, f32) = (1280.0, 720.0);

// Interaction is deprecated in Bevy 0.20; see the note at the top of ui.rs
#[allow(deprecated)]
fn setup_ui(mut commands: Commands, font: Res<UiFont>, data: Res<Data>) {
    let f = &font.0;
    // the relief drawn, when it is not the game's own: a small line at the foot of the map, at its
    // right (layout.rs), and in its tooltip that
    // every number shown is true (`newland::relief`)
    if let Some(said) = relief_said(crate::newland::relief()) {
        commands
            .spawn((Node { justify_content: JustifyContent::End, align_items: AlignItems::End, ..default() }, layout::Place::fill(layout::Slot::MapFoot)))
            .with_children(|foot| {
            foot.spawn((
                Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() },
                BackgroundColor(PAPER),
                GlobalZIndex(4),
                Interaction::default(),
                crate::tips::Tip::new("Relief", crate::tips::TipBody { term: "Relief".to_string(), says: crate::words::glossary().pieces(&said.1, None), ..default() }),
            ))
            .with_children(|p| {
                p.spawn(ui::text(f, &said.0, 12.5, ui::MUTED));
            });
            });
    }
    // news as it happens, at the map's top right, or on a wide card while one is open (layout.rs)
    commands.spawn((
        Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), ..default() },
        layout::Place::fit(layout::Slot::Toasts),
        GlobalZIndex(layout::TOAST_Z),
        ToastBox,
    ));
    // the note of what was clicked, in the panel's place beside the rail (layout.rs), over the
    // panel's list: past its room its lines scroll under its title
    commands
        .spawn((
            Node { flex_direction: FlexDirection::Column, ..default() },
            layout::Place::fill(layout::Slot::Panel),
            GlobalZIndex(11),
            Visibility::Hidden,
            InspectPanel,
        ))
        .with_children(|room| {
            room.spawn((
                Node {
                    // (as tall as the panel's place, as the rail's pages are)
                    height: Val::Percent(100.0),
                    padding: UiRect::new(Val::Px(16.0), Val::Px(16.0 - ui::THUMB_ROOM), Val::Px(12.0), Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    border_radius: BorderRadius::all(Val::Px(16.0)),
                    ..default()
                },
                BackgroundColor(PAPER),
                BoxShadow::new(Color::srgba(0.25, 0.18, 0.10, 0.18), Val::Px(0.0), Val::Px(3.0), Val::Px(0.0), Val::Px(10.0)),
                Interaction::default(),
                bevy::ui::FocusPolicy::Block,
                bevy::ui::RelativeCursorPosition::default(),
            ))
            .with_children(|p| {
                let card = p.target_entity();
                // the panel's trail: the rail's page this was opened from (trail.rs)
                p.spawn((trail::row(), trail::ThingTrail));
                // the title, and Close, which puts the note away as Escape does (Lexi 6)
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Start, column_gap: Val::Px(10.0), padding: UiRect::right(Val::Px(ui::THUMB_ROOM)), ..default() }).with_children(|row| {
                    // the title; a town's is its name, which a click opens for typing a new one in its
                    // place (naming.rs; Lexi 22 and 68)
                    row.spawn((text(f, "", 20.0, INK), InspectTitle, Node { flex_shrink: 1.0, ..default() }, Interaction::default(), naming::RenameTitle));
                    // Go there, on a town's page or a works': a page opened from a list stands over the list,
                    // so the second click there that took the view to a town (Lexi 14) is this button now
                    row.spawn(Node { flex_shrink: 0.0, column_gap: Val::Px(6.0), ..default() }).with_children(|b| {
                        ui::small_button(b, f, "Go there", GoThere);
                        ui::small_button(b, f, "Close", CloseNote);
                    });
                });
                // MAKING: a town's chip that opens its making (town_flow.rs), at the top of the note and not
                // under its long rows, where it was hard to find (Lexi 16)
                p.spawn((Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, ..default() }, town_flow::MakingBlock));
                ui::scroll_list(p, card, Node::default(), Node { row_gap: Val::Px(4.0), padding: UiRect::right(Val::Px(ui::THUMB_ROOM)), ..default() }, InspectBody, |p| {
                    // what the note says of the thing, as terms and figures (`inspect_panel`)
                    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }, InspectText));
                    // a town's page, as terms, figures and bars (town_page.rs)
                    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), ..default() }, town_page::TownPage));
                    // a firm's card, as terms and numbers (firm_card.rs)
                    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(1.0), ..default() }, firm_card::FirmCard));
                    // in a game at the present, the hand's edits of a works or a square, and the works
                    // that may stand on the square (edit_here.rs, sandbox.rs)
                    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() }, edit_here::ThingEdits));
                    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() }, sandbox::ToolSlot));
                    // in a sandbox, what the simulation knows of the thing (inspector.rs)
                    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }, inspector::InspectorBlock));

                    // and a town's ideas, in a section of their own (town_ideas.rs)
                    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }, town_ideas::IdeasBlock));
                });
            });
        });
    // town labels (a town founded later in a live game gets its own in `labels`)
    for t in 0..data.r.header.towns.len().min(data.r.n_towns) {
        town_label(&mut commands, f, t, &data.r.header.towns[t].name);
    }
}

/// How far over its town's middle a town's label stands, in pixels, and how much further a map
/// view's figure under the name lifts it.
const LABEL_LIFT: f32 = 34.0;
const LABEL_FIGURE_LIFT: f32 = 15.0;
/// The least room between two town labels, in pixels: closer than this the smaller town's is left
/// out (`labels`).
const LABEL_GAP: f32 = 2.0;

/// A town's label, hidden until `labels` places it.
fn town_label(commands: &mut Commands, f: &Handle<Font>, t: usize, name: &str) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(220.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            TownLabel(t),
        ))
        .with_children(|p| {
            // (a click on the name picks the town: `label_clicks`)
            #[allow(deprecated)]
            p.spawn((
                Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(9.0)), ..default() },
                BackgroundColor(Color::srgba(0.99, 0.97, 0.92, 0.82)),
                Interaction::default(),
                LabelPill(t),
            ))
            .with_children(|q| {
                q.spawn(text(f, name, 15.0, INK));
                // the map view's Labels row writes its figure for the town here (overlay.rs `Marks`)
                q.spawn((text(f, "", 12.0, INK), Node { display: Display::None, ..default() }, LabelFigure));
            });
        });
}


/// A number of people: whole, with a comma for the thousands, in millions from a million up.
fn fmt_pop(p: f32) -> String {
    // round first, so that 12,999.6 is 13,000 and not 12,1000
    let n = if p.is_finite() { p.round().max(0.0) as u64 } else { 0 };
    if n >= 1_000_000 {
        format!("{:.2} million", n as f64 / 1e6)
    } else if n >= 1000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        format!("{n}")
    }
}

#[allow(clippy::too_many_arguments)]
fn labels(
    mut commands: Commands,
    font: Res<UiFont>,
    data: Res<Data>,
    tl: Res<Timeline>,
    o: Res<Orbit>,
    ov: Res<overlay::MapOverlay>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCam>>,
    mut q: Query<(&TownLabel, &mut Node, &mut Visibility, &Children)>,
    mut boxes: Query<&Children, Without<TownLabel>>,
    mut fonts: Query<&mut TextFont>,
    mut inks: Query<&mut TextColor, Without<LabelFigure>>,
    mut pills: Query<&mut BackgroundColor, With<LabelPill>>,
    mut texts: Query<&mut Text, Without<LabelFigure>>,
    mut figures: Query<(&mut Text, &mut Node, &mut TextColor), (With<LabelFigure>, Without<TownLabel>)>,
    laid: Query<(&LabelPill, &ComputedNode)>,
    cut: Option<Res<cut::Cut>>,
) {
    let _frames = frames::span(frames::Sys::Hud);
    let r = &data.r;
    // a town founded in a live game since the labels were made (by the rule or by hand) gets one
    let have = q.iter().count();
    for t in have..r.header.towns.len().min(r.n_towns) {
        town_label(&mut commands, &font.0, t, &r.header.towns[t].name);
    }
    let Ok((cam, cam_t)) = cams.single() else { return };
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    // rank towns by size so only the bigger ones are named when zoomed out
    let mut order: Vec<(usize, f32)> = (0..r.n_towns).filter(|&t| r.town_active[k * r.n_towns + t] > 0).map(|t| (t, r.town_urban[k * r.n_towns + t])).collect();
    order.sort_by(|a, b| ui::biggest_first(a.1, b.1));
    // a map view that goes by market towns names every one of them
    let max_shown = if ov.names_towns() { 99 } else if o.dist > 90.0 { 9 } else if o.dist > 45.0 { 16 } else { 99 };
    let biggest = order.first().map(|x| x.1).unwrap_or(1.0).max(1.0);
    // the labels set as a map sets them: the largest town's first, and one that would cover a
    // label already set is left out until the camera comes nearer and they stand apart (each
    // label's box as it was laid out the frame before)
    let boxes_laid: std::collections::HashMap<usize, Vec2> = laid.iter().map(|(p, c)| (p.0, c.size() * c.inverse_scale_factor())).collect();
    let mut set: Vec<Rect> = Vec::new();
    let mut room = vec![false; r.n_towns.max(r.header.towns.len())];
    for &(t, _) in order.iter().take(max_shown) {
        let (x, z) = data.cen[r.header.towns[t].node];
        // (a town on the side the cut takes away is not named over the face)
        if cut.as_ref().is_some_and(|c| c.away(x, z)) {
            continue;
        }
        let p = Vec3::new(x, world::height_at(&data.g, x, z).max(0.0) + 0.35, z);
        let Ok(v) = cam.world_to_viewport(cam_t, p) else { continue };
        let figure = ov.marks.figures.iter().any(|f| f.0 == t);
        let size = boxes_laid.get(&t).copied().unwrap_or(Vec2::ZERO);
        let top = v.y - LABEL_LIFT - if figure { LABEL_FIGURE_LIFT } else { 0.0 };
        let b = Rect::new(v.x - 0.5 * size.x - LABEL_GAP, top - LABEL_GAP, v.x + 0.5 * size.x + LABEL_GAP, top + size.y + LABEL_GAP);
        if set.iter().any(|s| !s.intersect(b).is_empty()) {
            continue;
        }
        set.push(b);
        if let Some(c) = room.get_mut(t) {
            *c = true;
        }
    }
    for (lab, mut node, mut vis, children) in &mut q {
        let t = lab.0;
        let rank = order.iter().position(|x| x.0 == t);
        let Some(rank) = rank else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        if rank >= max_shown || !room.get(t).copied().unwrap_or(false) {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        let (x, z) = data.cen[r.header.towns[t].node];
        let p = Vec3::new(x, world::height_at(&data.g, x, z).max(0.0) + 0.35, z);
        match cam.world_to_viewport(cam_t, p) {
            Ok(v) => {
                // (written only where they differ, as they do only while the camera moves: ui::put)
                // the map view's figure for the town, under its name, lifts the label by a line
                let figure = ov.marks.figures.iter().find(|f| f.0 == t).map(|f| f.1.as_str());
                ui::put(&mut node, |n| &mut n.left, Val::Px(v.x - 110.0));
                ui::put(&mut node, |n| &mut n.top, Val::Px(v.y - LABEL_LIFT - if figure.is_some() { LABEL_FIGURE_LIFT } else { 0.0 }));
                vis.set_if_neq(Visibility::Visible);
                // a city's name stands out: larger, and white on the ink (Lexi 54)
                let city = ui::is_city(order[rank].1);
                let size = 13.0 + 7.0 * (order[rank].1 / biggest).max(0.0).sqrt() + if city { 3.0 } else { 0.0 };
                for c in children.iter() {
                    if let Ok(mut bg) = pills.get_mut(c) {
                        let want = if city { INK.with_alpha(0.88) } else { Color::srgba(0.99, 0.97, 0.92, 0.82) };
                        if bg.0 != want {
                            bg.0 = want;
                        }
                    }
                    if let Ok(inner) = boxes.get_mut(c) {
                        for tc in inner.iter() {
                            if let Ok((mut tx, mut n, mut ink)) = figures.get_mut(tc) {
                                let want = figure.unwrap_or("");
                                if tx.0 != want {
                                    tx.0 = want.to_string();
                                }
                                ui::put(&mut n, |n| &mut n.display, if figure.is_some() { Display::Flex } else { Display::None });
                                let col = if city { Color::WHITE } else { INK };
                                if ink.0 != col {
                                    ink.0 = col;
                                }
                                continue;
                            }
                            // a town renamed by hand (naming.rs)
                            if let Ok(mut tx) = texts.get_mut(tc) {
                                if tx.0 != r.header.towns[t].name {
                                    tx.0 = r.header.towns[t].name.clone();
                                }
                            }
                            if let Ok(mut tf) = fonts.get_mut(tc) {
                                ui::put(&mut tf, |f| &mut f.font_size, FontSize::Px(size.round()));
                            }
                            if let Ok(mut ink) = inks.get_mut(tc) {
                                let want = if city { Color::WHITE } else { INK };
                                if ink.0 != want {
                                    ink.0 = want;
                                }
                            }
                        }
                    }
                }
            }
            Err(_) => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

// (a toast about a place is a button: Interaction is deprecated in Bevy 0.20, see the note at the top of ui.rs)
#[allow(deprecated)]
fn toasts(
    mut commands: Commands,
    mut st: ResMut<Toasts>,
    tl: Res<Timeline>,
    time: Res<Time>,
    data: Res<Data>,
    font: Res<UiFont>,
    ui: Res<UiState>,
    sheet: Option<Res<shots::Sheet>>,
    layout: Res<layout::Layout>,
    mut over_wide: Local<bool>,
    mut boxq: Query<(Entity, Option<&Children>, &mut Visibility, &mut Node), With<ToastBox>>,
) {
    let _frames = frames::span(frames::Sys::Hud);
    // with the news open the panel says it all, unless a wide card stands over it; the standard
    // shots are of the island, not the news
    for (_, _, mut v, _) in &mut boxq {
        v.set_if_neq(if (ui.tab == Some(ui::Tab::News) && !layout.wide_open) || sheet.is_some() { Visibility::Hidden } else { Visibility::Inherited });
    }
    let r = &data.r;
    let now = time.elapsed_secs();
    let mut changed = std::mem::take(&mut st.fresh);
    // where the clock stands as the news is dated; the clock's whole numbers are years' ends
    let to = clock::news_time(r.y0, tl.t.min((r.ny - 1) as f32));
    let known = r.header.events.len();
    if st.last != Some(to) || st.known != known {
        // a clock that has gone back, or on by more than a year, starts afresh with the year up to where it stands
        let from = match st.last {
            Some(l) if to >= l - 1e-4 && to - l <= 1.0 + 1e-3 => l,
            _ => {
                st.shown.clear();
                changed = true;
                to - 1.0
            }
        };
        let mut fresh = news_toasts(&r.header.events, from, to, st.known, now);
        // an edit by hand put its line up when it was answered, before its news came
        fresh.retain(|t| !st.shown.iter().any(|s| s.title == t.title));
        changed |= !fresh.is_empty();
        st.shown.extend(fresh);
        (st.last, st.known) = (Some(to), known);
    }
    while st.shown.len() > 3 {
        st.shown.remove(0);
    }
    let before = st.shown.len();
    st.shown.retain(|t| now - t.since < toast_secs(&t.kind));
    changed |= st.shown.len() != before;
    // over a wide card (a town's making, the ideas) only the answers to the hand stand, which may
    // come of an edit made on it; the island's news waits in the News list
    changed |= layout.wide_open != *over_wide;
    *over_wide = layout.wide_open;
    if !changed {
        return;
    }
    let Ok((boxe, children, _, _)) = boxq.single() else { return };
    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }
    let f = &font.0;
    let shown = st.shown.clone();
    let only_hand = *over_wide;
    commands.entity(boxe).with_children(|p| {
        for e in shown.iter().rev().filter(|e| !only_hand || matches!(e.kind.as_str(), "hand" | "orders_refused")) {
            let mut toast = p.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::new(Val::Px(14.0), Val::Px(12.0), Val::Px(8.0), Val::Px(10.0)),
                    border: UiRect::left(Val::Px(5.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(PAPER),
                BoxShadow::new(Color::srgba(0.25, 0.18, 0.10, 0.16), Val::Px(0.0), Val::Px(2.0), Val::Px(0.0), Val::Px(8.0)),
                BorderColor::all(kind_colour(&e.kind)),
            ));
            if let Some(c) = e.cell.filter(|&c| c < r.n) {
                toast.insert((Interaction::default(), bevy::ui::FocusPolicy::Block, ToastPlace(c)));
            }
            // a town founded is a bigger moment (Lexi 53): a larger card, up twice as long, that says where a click goes
            let founded = e.kind == "town";
            toast.with_children(|q| {
                q.spawn(text(f, &format!("{} \u{00b7} {}", kind_label(&e.kind), e.when), 13.0, kind_colour(&e.kind)));
                let title = if e.kind == "hand" { ui::spoken(&e.title) } else { e.title.clone() };
                q.spawn(text(f, &title, if founded { 23.0 } else { 18.0 }, INK));
                if founded && e.cell.is_some_and(|c| c < r.n) {
                    q.spawn(text(f, "Click to go and see it.", 12.5, MUTED));
                }
            });
        }
    });
}

/// How long a toast stays up, in seconds: a town founded twice as long as other news (Lexi 53).
fn toast_secs(kind: &str) -> f32 {
    if kind == "town" { 14.0 } else { 7.0 }
}

/// The note on what was clicked: its Close.
#[derive(Component)]
struct CloseNote;

/// The page's Go there: the view to the town or the works on the page, which stays open.
#[derive(Component)]
struct GoThere;

#[allow(deprecated)]
fn go_there(mut q: Query<(&Interaction, &mut Node), With<GoThere>>, picked: Res<Picked>, data: Res<Data>, mut o: ResMut<Orbit>) {
    let cell = match picked.what {
        Some(w @ (Pick::Town(_) | Pick::Firm(_))) => Some(pick_cell(&data.r, w)),
        _ => None,
    };
    for (i, mut n) in &mut q {
        let shown = if cell.is_some() { Display::Flex } else { Display::None };
        if n.display != shown {
            n.display = shown;
        }
        if let (Interaction::Pressed, Some(c)) = (i, cell) {
            hand_tab::look_at(&data, &mut o, c);
        }
    }
}

#[allow(deprecated)]
fn close_note(q: Query<&Interaction, (Changed<Interaction>, With<CloseNote>)>, mut picked: ResMut<Picked>) {
    if q.iter().any(|i| *i == Interaction::Pressed) {
        (picked.what, picked.at) = (None, None);
    }
}

/// A toast about a place: pressed, it takes the view there and opens the note on it (Lexi 3).
#[derive(Component)]
struct ToastPlace(usize);

#[allow(deprecated)]
fn toast_clicks(mut q: Query<(&Interaction, &ToastPlace, &mut BackgroundColor), Changed<Interaction>>, data: Res<Data>, mut o: ResMut<Orbit>, mut picked: ResMut<Picked>) {
    for (i, t, mut bg) in &mut q {
        bg.0 = if *i == Interaction::None { PAPER } else { ui::PAPER_2 };
        if *i == Interaction::Pressed {
            hand_tab::go_to(&data, &mut o, &mut picked, t.0);
        }
    }
}

// ------------------------------------------------------------------ headless screenshots

fn take_shot(
    mut commands: Commands,
    plan: Option<ResMut<ShotPlan>>,
    card: Res<goods_card::Ready>,
    mut exit: MessageWriter<AppExit>,
    mut tl: ResMut<Timeline>,
    mut o: ResMut<Orbit>,
    mut ui: ResMut<UiState>,
    mut sm: ResMut<SeasonMats>,
    mut ov: ResMut<overlay::MapOverlay>,
    data: Res<Data>,
    sheet: Option<Res<shots::Sheet>>,
    waiting: Res<PipelinesWaiting>,
    mut water: ResMut<terrain::WaterClock>,
    mut patience: Local<u32>,
    mut held: Local<Option<std::time::Instant>>,
    mut gave_up: Local<Option<usize>>,
) {
    let Some(mut plan) = plan else { return };
    if plan.index >= plan.views.len() {
        // the pictures are written a few frames after they are asked for, more on a slow machine
        // (an Intel program under a Mac's Rosetta closed before its one picture came): give the
        // last ones time
        let missing = plan.views.iter().filter(|v| !std::path::Path::new(&v.path).exists()).count();
        if missing > 0 && *patience < 300 {
            *patience += 1;
            return;
        }
        if missing > 0 {
            eprintln!("{missing} of the pictures asked for were not written");
        }
        if let Some(sheet) = sheet {
            shots::print_diffs(&shots::write_sheet(&sheet));
        }
        exit.write(AppExit::Success);
        return;
    }
    let v = plan.views[plan.index].clone();
    // point the camera, the clock, the calendar and the side panel at this view
    let r = &data.r;
    if let Some(y) = v.year {
        // a game has only the years played so far: a later one would draw an empty island
        tl.t = (y - r.y0).clamp(0, data.latest() as i32) as f32;
    }
    if let Some(tab) = v.tab {
        if ui.tab != tab {
            ui.tab = tab;
        }
    }
    if let Some(c) = v.overlay.as_deref().and_then(|w| overlay::parse(w, r)) {
        ov.choose(&c);
    }
    if let Some(w) = v.markets.as_deref() {
        ui.show_markets(w, r);
    }
    if let Some(name) = &v.card {
        if let Some(set) = goods_card::lookup(&r.goods, name) {
            ui.card.open(set);
        } else {
            eprintln!("{}: no good or group called {name}", v.path);
            exit.write(AppExit::error());
            return;
        }
    } else if ui.card.is_open() {
        ui.card = default();
    }
    // (a season of the region's own year, drawn at the date it falls on: region_year.rs)
    let season = v.season.or(plan.default_season).map(|s| region_year::of(&data.r).date_of(s));
    if sm.forced != season {
        sm.forced = season;
    }
    let look = v.look.unwrap_or(plan.default_look);
    o.target = Vec3::new(look.0, world::height_at(&data.g, look.0, look.1).max(0.0), look.1);
    o.yaw = v.yaw.to_radians();
    o.dist = v.dist.unwrap_or(plan.default_dist);
    // (raised, on high ground, until the camera's line to the spot is clear of the hill behind it)
    let clear = clear_pitch(&data.g, o.target, o.yaw, v.pitch.to_radians(), o.dist);
    if clear > v.pitch.to_radians() + 1e-4 && plan.capturing == 0 && o.pitch != clear {
        eprintln!("{}: the view looks down at {:.0} degrees, not {:.0}, to clear the ground behind it", v.path, clear.to_degrees(), v.pitch);
    }
    o.pitch = clear;
    // (sideways, to the camera's right, as far as a panning strip has slid it)
    let right = Vec3::new(o.yaw.cos(), 0.0, -o.yaw.sin());
    o.target += right * plan.slid.0;
    if plan.capturing > 0 {
        plan.capturing -= 1;
        if plan.capturing == 0 {
            plan.index += 1;
            plan.countdown = (plan.frames / 3).max(8);
        }
        return;
    }
    // what a picture needs: first its year's scenery on screen
    if !scenery_ready(&tl, &data) {
        return;
    }
    if v.card.is_some() && !card.showing(&ui.card, &r.goods, tl.t.floor() as usize) {
        return;
    }
    // then every shader it is drawn with: a pipeline still being put together means
    // something in view is not drawn yet, so the shot is held until it is there and has
    // been drawn for a few frames (a busy machine can take many seconds over the ground's
    // shader, and the first frames of a run are black), but no longer than `--wait`
    let pending = waiting.pending();
    if pending > 0 && *gave_up != Some(plan.index) {
        let since = *held.get_or_insert_with(std::time::Instant::now);
        if since.elapsed().as_secs_f32() < plan.wait {
            plan.countdown = plan.countdown.max(4);
            return;
        }
        eprintln!("{pending} of the renderer's shaders were still being put together after {:.0} s, so {} is taken without what they draw (--wait S gives them longer)", plan.wait, v.path);
        *held = None;
        *gave_up = Some(plan.index);
    } else if let Some(since) = held.take() {
        eprintln!("waited {:.1} s for the renderer's shaders", since.elapsed().as_secs_f32());
    }
    // and some frames for it all to settle
    if plan.countdown > 0 {
        plan.countdown -= 1;
        return;
    }
    let Some((n, step, from)) = plan.strip else {
        match plan.crop {
            None => {
                commands.spawn(Screenshot::image(plan.image.clone())).observe(save_to_disk(v.path.clone()));
            }
            Some(crop) => {
                let path = v.path.clone();
                commands.spawn(Screenshot::image(plan.image.clone())).observe(move |c: On<ScreenshotCaptured>| write_pictures(&path, std::slice::from_ref(&c.image), Some(crop)));
            }
        }
        plan.capturing = 6;
        return;
    };
    // a panning strip: the camera slides on every frame, and after PAN_WARM frames of it a moment
    // is taken every `step` frames, so that whatever smooths the picture over frames has the
    // camera's movement behind it, as in play
    if let Some(cells) = plan.pan {
        if plan.moment < n {
            plan.slid.0 += cells;
            plan.slid.1 += 1;
            let every = (step.round() as u32).max(1);
            let f = plan.slid.1;
            if f < PAN_WARM || (f - PAN_WARM) % every != 0 {
                return;
            }
            let (m, taken) = (plan.moment, plan.taken.clone());
            if m == 0 {
                *taken.lock().unwrap() = vec![None; n];
            }
            commands.spawn(Screenshot::image(plan.image.clone())).observe(move |c: On<ScreenshotCaptured>| {
                if let Some(slot) = taken.lock().unwrap().get_mut(m) {
                    *slot = Some(c.image.clone());
                }
            });
            plan.moment += 1;
            return;
        }
        let pictures: Option<Vec<Image>> = plan.taken.lock().unwrap().iter().cloned().collect();
        let Some(pictures) = pictures else { return };
        write_pictures(&v.path, &pictures, plan.crop);
        eprintln!("{}: the camera slid {cells} cells a frame, the moments {} frames apart from the {PAN_WARM}th", v.path, (step.round() as u32).max(1));
        plan.moment = 0;
        plan.slid = (0.0, 0);
        plan.taken.lock().unwrap().clear();
        plan.index += 1;
        plan.countdown = (plan.frames / 3).max(8);
        return;
    }
    // a strip: each moment in turn, the water held there and drawn so for a few frames, then taken
    if plan.moment < n {
        let at = from + plan.moment as f32 * step;
        if water.0 != Some(at) {
            water.0 = Some(at);
            plan.countdown = 3;
            return;
        }
        let (m, taken) = (plan.moment, plan.taken.clone());
        if m == 0 {
            *taken.lock().unwrap() = vec![None; n];
        }
        commands.spawn(Screenshot::image(plan.image.clone())).observe(move |c: On<ScreenshotCaptured>| {
            if let Some(slot) = taken.lock().unwrap().get_mut(m) {
                *slot = Some(c.image.clone());
            }
        });
        plan.moment += 1;
        plan.countdown = 1;
        return;
    }
    // then, once every moment has come back, laid side by side
    let pictures: Option<Vec<Image>> = plan.taken.lock().unwrap().iter().cloned().collect();
    let Some(pictures) = pictures else { return };
    write_pictures(&v.path, &pictures, plan.crop);
    eprintln!("{}: the water at {} seconds", v.path, (0..n).map(|m| format!("{:.2}", from + m as f32 * step)).collect::<Vec<_>>().join(", "));
    plan.moment = 0;
    plan.taken.lock().unwrap().clear();
    plan.index += 1;
    plan.countdown = (plan.frames / 3).max(8);
}

/// The frames a panning strip slides the camera before its first moment (`--pan`).
const PAN_WARM: u32 = 30;

/// The most moments a strip of pictures may hold (`--strip`).
const STRIP_MOST: usize = 16;

/// The part of a picture that is kept (`--crop`): a box at X,Y, W by H, in the picture's pixels
/// from its top left; or W by H about its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Crop {
    At(u32, u32, u32, u32),
    Middle(u32, u32),
}

impl Crop {
    fn parse(opt: &str, s: &str) -> Result<Crop, String> {
        let crop = if s.contains(',') {
            let n: Vec<u32> = s.split(',').map(|v| number(opt, v)).collect::<Result<_, _>>()?;
            match n[..] {
                [x, y, w, h] => Crop::At(x, y, w, h),
                _ => return Err(format!("{opt}: {s} should be X,Y,W,H, four numbers, or WxH")),
            }
        } else {
            let (w, h) = pair(opt, s, 'x')?;
            Crop::Middle(w, h)
        };
        match crop {
            Crop::At(_, _, 0, _) | Crop::At(_, _, _, 0) | Crop::Middle(0, _) | Crop::Middle(_, 0) => Err(format!("{opt}: a part of a picture needs a width and a height")),
            c => Ok(c),
        }
    }

    /// The box within a picture `w` by `h`, kept inside it: x, y, width, height.
    fn within(self, w: u32, h: u32) -> (u32, u32, u32, u32) {
        let (x, y, cw, ch) = match self {
            Crop::At(x, y, cw, ch) => (x, y, cw, ch),
            Crop::Middle(cw, ch) => (w.saturating_sub(cw) / 2, h.saturating_sub(ch) / 2, cw, ch),
        };
        let (x, y) = (x.min(w.saturating_sub(1)), y.min(h.saturating_sub(1)));
        (x, y, cw.min(w - x).max(1), ch.min(h - y).max(1))
    }
}

/// How wide the white gap between the moments of a strip is, in pixels.
const STRIP_GAP: usize = 4;

/// Write pictures to `path`, each cut to `crop`: one alone, or several side by side, four to a
/// row, with a white gap between them (a strip, `--strip`).
fn write_pictures(path: &str, pictures: &[Image], crop: Option<Crop>) {
    let cut: Vec<(usize, usize, Vec<u8>)> = pictures
        .iter()
        .filter_map(|img| {
            let rgba = img.clone().try_into_dynamic().ok()?.to_rgba8();
            let (w, h) = (rgba.width(), rgba.height());
            let (x, y, cw, ch) = crop.map_or((0, 0, w, h), |c| c.within(w, h));
            let px = rgba.into_raw();
            let mut out = Vec::with_capacity((cw * ch * 4) as usize);
            for row in y..y + ch {
                let start = ((row * w + x) * 4) as usize;
                out.extend_from_slice(&px[start..start + (cw * 4) as usize]);
            }
            Some((cw as usize, ch as usize, out))
        })
        .collect();
    if cut.len() != pictures.len() || cut.is_empty() {
        eprintln!("{path}: a picture could not be read back, and nothing was written");
        return;
    }
    let (w, h) = (cut[0].0, cut[0].1);
    // a strip says what changed from each moment to the next, so it can be read without a look
    if cut.len() > 1 && cut.iter().all(|c| (c.0, c.1) == (w, h)) {
        for i in 1..cut.len() {
            let c = shots::changes(w as u32, h as u32, &cut[i - 1].2, &cut[i].2);
            let at = c.bounds.map_or(String::new(), |(x0, y0, x1, y1)| format!(", within x {x0} to {x1}, y {y0} to {y1}"));
            eprintln!("{path}: from moment {i} to {}: {} pixels changed enough to be seen ({:.2}%){at}", i + 1, c.seen, 100.0 * c.seen as f64 / c.pixels.max(1) as f64);
        }
    }
    let across = cut.len().min(4);
    let down = cut.len().div_ceil(4);
    let (sw, sh) = (across * w + (across - 1) * STRIP_GAP, down * h + (down - 1) * STRIP_GAP);
    let mut sheet = vec![255u8; sw * sh * 4];
    for (i, (_, _, px)) in cut.iter().enumerate() {
        let (x0, y0) = ((i % 4) * (w + STRIP_GAP), (i / 4) * (h + STRIP_GAP));
        for row in 0..h {
            let at = ((y0 + row) * sw + x0) * 4;
            sheet[at..at + w * 4].copy_from_slice(&px[row * w * 4..(row + 1) * w * 4]);
        }
    }
    let size = bevy::render::render_resource::Extent3d { width: sw as u32, height: sh as u32, depth_or_array_layers: 1 };
    let image = Image::new(size, bevy::render::render_resource::TextureDimension::D2, sheet, TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::all());
    match image.try_into_dynamic().map_err(|e| e.to_string()).and_then(|d| d.save(path).map_err(|e| e.to_string())) {
        Ok(()) => {}
        Err(e) => eprintln!("{path} could not be written: {e}"),
    }
}

// ------------------------------------------------------------------ checking the ground shader

/// With `--ground-debug`, show nothing but the ground.
fn hide_all_but_ground(mut q: Query<&mut Visibility, (With<Mesh3d>, Without<GroundMesh>)>) {
    for mut v in &mut q {
        *v = Visibility::Hidden;
    }
}

/// Where a ray from `o` along unit `d` first meets the terrain mesh.
fn mesh_hit(g: &Ground, o: Vec3, d: Vec3) -> Option<Vec3> {
    // nothing stands above 2.6, so start where the ray comes down to that height
    let mut t = if d.y < 0.0 { ((o.y - 2.6) / -d.y).max(0.0) } else { 0.0 };
    let mut prev = o + d * t;
    for _ in 0..40_000 {
        t += 0.004 + t * 0.001;
        let p = o + d * t;
        if p.y <= terrain::mesh_height(g, p.x, p.z) {
            let (mut a, mut b) = (prev, p);
            for _ in 0..24 {
                let m = (a + b) * 0.5;
                if m.y <= terrain::mesh_height(g, m.x, m.z) { b = m } else { a = m }
            }
            return Some(b);
        }
        prev = p;
        if t > 1000.0 {
            break;
        }
    }
    None
}

/// Write the class that `world::class_at` gives for the ground under every
/// pixel of a view, one byte per pixel (255 for sea, beach and sky), as a PGM
/// next to the view's path. A `--ground-debug` shot of the same view shows what
/// the shader draws there; compare the two to check that they agree.
fn write_class_map(r: &Replay, g: &Ground, v: &ShotSpec, size: (u32, u32), default_look: (f32, f32), default_dist: f32) {
    use rayon::prelude::*;
    let k = v.year.map_or(r.ny - 1, |y| (y - r.y0).clamp(0, r.ny as i32 - 1) as usize);
    let (lx, lz) = v.look.unwrap_or(default_look);
    let target = Vec3::new(lx, world::height_at(g, lx, lz).max(0.0), lz);
    let dist = v.dist.unwrap_or(default_dist);
    let o = Orbit { target, yaw: v.yaw.to_radians(), pitch: clear_pitch(g, target, v.yaw.to_radians(), v.pitch.to_radians(), dist), dist, floor: 0.0 };
    let cam = orbit_transform(&o);
    let (w, h) = (size.0 as usize, size.1 as usize);
    let tan = (FOV_DEG.to_radians() * 0.5).tan();
    let aspect = w as f32 / h as f32;
    let land = world::year_land(r, g, k);
    let px: Vec<u8> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
            let d = cam.rotation * Vec3::new((x / w as f32 * 2.0 - 1.0) * tan * aspect, (1.0 - y / h as f32 * 2.0) * tan, -1.0);
            match mesh_hit(g, cam.translation, d.normalize()) {
                Some(p) if p.y >= 0.03 && p.x >= 0.0 && p.z >= 0.0 && p.x < r.w as f32 && p.z < r.h as f32 => world::class_at(g, &land, p.x, p.z),
                _ => 255,
            }
        })
        .collect();
    let path = format!("{}.classes.pgm", v.path.trim_end_matches(".png"));
    let mut out = format!("P5\n{w} {h}\n255\n").into_bytes();
    out.extend_from_slice(&px);
    match std::fs::write(&path, out) {
        Ok(()) => eprintln!("wrote {path}"),
        Err(e) => eprintln!("cannot write {path}: {e}"),
    }
}

// ------------------------------------------------------------------ click to inspect

pub(crate) fn ground_hit(g: &Ground, ray: Ray3d) -> Option<Vec3> {
    let dir = *ray.direction;
    let mut t = 0.0f32;
    let mut prev = ray.origin;
    for _ in 0..4000 {
        let step = 0.02 + t * 0.004;
        t += step;
        let p = ray.origin + dir * t;
        let h = world::height_at(g, p.x, p.z).max(0.0);
        if p.y <= h {
            // refine between prev and p
            let (mut a, mut b) = (prev, p);
            for _ in 0..12 {
                let m = (a + b) * 0.5;
                if m.y <= world::height_at(g, m.x, m.z).max(0.0) { b = m } else { a = m }
            }
            return Some(b);
        }
        prev = p;
        if t > 600.0 {
            break;
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn pick(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCam>>,
    data: Res<Data>,
    tl: Res<Timeline>,
    ui: Res<UiState>,
    mut picked: ResMut<Picked>,
    cards: Res<game::CardOpen>,
    pits: Res<pick::Pits>,
    brush: Option<Res<ground::Brush>>,
    mut right: Local<Option<f32>>,
) {
    // Esc on an open card puts that off and leaves the note alone
    if keys.just_pressed(KeyCode::Escape) && !cards.0 {
        picked.what = None;
    }
    // a right click that does not drag (which turns the view) puts the note and its ring away, as
    // Esc does (Lexi 73); not with the Ground tool in hand, whose right button takes away
    if right_click(&mut right, &buttons, motion.delta.length(), may_right_click(&ui, brush.as_deref())) && !cards.0 {
        (picked.what, picked.at) = (None, None);
    }
    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else { return };
    if buttons.just_pressed(MouseButton::Left) {
        picked.press = if ui.hover { None } else { Some(cursor) };
        picked.moved = 0.0;
    }
    if buttons.pressed(MouseButton::Left) {
        picked.moved += motion.delta.length();
    }
    if !picked.left_click(&buttons) {
        return;
    }
    picked.press = None;
    let Ok((cam, cam_t)) = cams.single() else { return };
    let Ok(ray) = cam.viewport_to_world(cam_t, cursor) else { return };
    let Some(hit) = ground_hit(&data.g, ray) else { return };
    let k = (tl.t.floor() as usize).min(data.r.ny - 1);
    picked.what = pick::choose(&data.r, &data.g, &data.slots, &data.cen, &pits.near, hit.x, hit.z, k);
    picked.at = Some((hit.x, hit.z));
    picked.stamp = picked.stamp.wrapping_add(1);
}

/// How far the mouse may move, in pixels, between a button's press and its letting go for it to be
/// a click and not a drag (`right_click`, `Picked::left_click`).
pub const CLICK_SLOP: f32 = 5.0;

/// Whether a right click on the map may be taken: not over a window, nor with the Ground tool in
/// hand, whose right button takes away (`pick`, `follow::click`).
pub fn may_right_click(ui: &UiState, brush: Option<&ground::Brush>) -> bool {
    !ui.hover && !brush.is_some_and(|b| b.in_hand())
}

/// Whether the right button was clicked this frame: pressed where it `may` be (on the map, say)
/// and let go again having moved no more than `CLICK_SLOP` pixels, where a drag would have turned
/// the view.
/// `held` keeps how far the mouse has moved since the press, from one frame to the next, and
/// `moved` is how far it moved this frame. It puts a note away (`pick`) and lets go of a thing
/// followed (`follow::click`).
pub fn right_click(held: &mut Option<f32>, buttons: &ButtonInput<MouseButton>, moved: f32, may: bool) -> bool {
    if buttons.just_pressed(MouseButton::Right) {
        *held = may.then_some(0.0);
    }
    if buttons.pressed(MouseButton::Right) {
        if let Some(m) = held.as_mut() {
            *m += moved;
        }
    }
    buttons.just_released(MouseButton::Right) && held.take().is_some_and(|m| m <= CLICK_SLOP)
}

/// A town's name on the map picks the town, as a click on its ground does.
#[allow(deprecated)]
fn label_clicks(q: Query<(&Interaction, &LabelPill), Changed<Interaction>>, mut picked: ResMut<Picked>, cards: Res<game::CardOpen>) {
    for (i, l) in &q {
        if *i == Interaction::Pressed && !cards.0 {
            picked.what = Some(Pick::Town(l.0));
            picked.at = None;
            picked.stamp = picked.stamp.wrapping_add(1);
        }
    }
}

/// The simulation's cell a picked thing stands on, for a map view's sentence about it.
fn pick_cell(r: &Replay, what: Pick) -> usize {
    match what {
        Pick::Firm(f) => r.header.firms[f].cell,
        Pick::Town(t) => r.header.towns[t].node,
        Pick::Pit { cell, .. } | Pick::Place { cell, .. } => cell,
    }
}

const DISP_NAMES: [&str; 12] = ["sea", "farmland", "pasture", "woodland", "heath", "quarry", "clay pit", "iron mine", "colliery", "works", "town", "derelict ground"];

/// What a click on a town, a pit or open country shows: its first line the
/// title, the rest the body. A works has a card of its own (firm_card.rs),
/// and here only its name.
fn describe(r: &Replay, cen: &[(f32, f32)], what: Pick, k: usize) -> String {
    match what {
        Pick::Firm(f) => r.header.firms[f].name.clone(),
        // (a town's figures are its page's, town_page.rs: here only its name)
        Pick::Town(t) => r.header.towns[t].name.clone(),
        Pick::Pit { cell, class } => pick::describe_pit(r, cen, cell, class, k),
        Pick::Place { x, z, cell } => pick::describe_place(r, cen, x, z, cell, k),
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn inspect_panel(
    mut commands: Commands,
    font: Res<UiFont>,
    picked: Res<Picked>,
    tl: Res<Timeline>,
    data: Res<Data>,
    ov: Res<overlay::MapOverlay>,
    months: Res<live::Months>,
    mut panel: Query<&mut Visibility, With<InspectPanel>>,
    txt: Query<Entity, (With<InspectText>, Without<InspectTitle>)>,
    mut title: Query<&mut Text, (With<InspectTitle>, Without<InspectText>)>,
    mut body: Query<&mut bevy::ui::ScrollPosition, With<InspectBody>>,
    named: Res<what_here::Named>,
    mut last: Local<Option<(Option<Pick>, usize, (overlay::Stack, usize, usize), Option<usize>, Option<overlay::trend::Since>, Option<showcase::what::Clicked>, u32)>>,
) {
    let k = (tl.t.floor() as usize).min(data.r.ny - 1);
    let key = (picked.what, k, ov.seen(), ov.month(), ov.trend_shown(), named.what.as_ref().map(|n| n.0), named.said);
    if *last == Some(key) {
        return;
    }
    // another thing clicked is read from its top
    if last.map(|l| l.0) != Some(picked.what) {
        for mut s in &mut body {
            s.0.y = 0.0;
        }
    }
    *last = Some(key);
    let words = named.words();
    for mut v in &mut panel {
        *v = if picked.what.is_some() || words.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    }
    // the title, and under it what the thing is, as terms and figures; a firm's figures are its
    // card's (firm_card.rs) and a town's its page's (town_page.rs), with the map view's line among them
    let spot = picked.what.map(|w| {
        let mut s = describe(&data.r, &data.cen, w, k);
        if !matches!(w, Pick::Firm(_)) {
            if let Some(line) = ov.said(&data.r, &months, k, pick_cell(&data.r, w)) {
                s.push('\n');
                s.push_str(&line);
            }
        }
        s
    });
    // (or, where a click named one of a game's living things, its name, its words under it and the
    // spot's under them: what_here.rs)
    let (head, rest) = match (words, &spot) {
        (Some(n), s) => (n.name.clone(), format!("{}\n{}", n.about, s.as_deref().unwrap_or(""))),
        (None, Some(s)) => {
            let (head, rest) = s.split_once('\n').unwrap_or((s.as_str(), ""));
            (head.to_string(), rest.to_string())
        }
        (None, None) => return,
    };
    for mut t in &mut title {
        t.0 = head.clone();
    }
    let f = &font.0;
    for e in &txt {
        commands.entity(e).despawn_children().with_children(|p| {
            for line in rest.lines().filter(|l| !l.trim().is_empty()) {
                match line.split_once('\t') {
                    Some((term, value)) => town_page::term(p, f, term, value),
                    None => {
                        p.spawn(text(f, line, 14.0, ui::MUTED));
                    }
                }
            }
        });
    }
}

/// The trains go on along their lines, every one of them, every frame; but only those the main
/// camera may see, and not too small to make out (`trains::View`), have their vehicles placed and
/// drawn (Lexi, 3 December 2026: "could you simply avoid drawing them when they're far enough
/// away? You could still keep track of the engine position behind the scenes").
fn move_trains(
    time: Res<Time>,
    rails: Res<Rails>,
    cams: Query<(&GlobalTransform, &Projection, &Camera, &bevy::camera::primitives::Frustum), With<MainCam>>,
    mut q: Query<&mut Train>,
    mut parts: Query<(&mut Transform, &mut Visibility), With<TrainPart>>,
) {
    let _frames = frames::span(frames::Sys::Traffic);
    let dt = time.delta_secs().min(0.1);
    // (with no camera, as in some tests, every train is drawn)
    let view = cams.iter().next().and_then(|(tf, proj, cam, frustum)| {
        let Projection::Perspective(p) = proj else { return None };
        let height = cam.physical_viewport_size().map_or(1000.0, |s| s.y as f32);
        Some(trains::View { frustum, at: tf.translation(), per_cell: tree_fade::pixel_per_cell(p.fov, height) })
    });
    for mut t in &mut q {
        let t = &mut *t;
        let (_, length) = stock::spans(&t.consist);
        let moved = step_train(t, &rails, dt, length);
        let seen = view.as_ref().is_none_or(|v| v.sees(t.trail.back(0.0), length));
        let back_in_view = seen && !t.shown;
        if seen != t.shown {
            t.shown = seen;
            let vis = if seen { Visibility::Inherited } else { Visibility::Hidden };
            for e in t.bodies.iter().chain(&t.couplings) {
                if let Ok((_, mut v)) = parts.get_mut(*e) {
                    *v = vis;
                }
            }
        }
        if !(seen && (moved || back_in_view)) {
            continue;
        }
        let (bodies, couplings) = stock::place(&t.consist, |d| t.trail.back(d));
        for (e, (at, rot)) in t.bodies.iter().zip(bodies) {
            if let Ok((mut tf, _)) = parts.get_mut(*e) {
                tf.translation = at;
                tf.rotation = rot;
            }
        }
        for (e, (at, rot, len)) in t.couplings.iter().zip(couplings) {
            if let Ok((mut tf, _)) = parts.get_mut(*e) {
                *tf = Transform { translation: at, rotation: rot, scale: Vec3::new(len, 1.0, 1.0) };
            }
        }
    }
}

/// A train goes on by `dt` seconds: along its line and on at the line's end, or waiting at a
/// terminus and then turning about. Whether its vehicles have moved.
fn step_train(t: &mut Train, rails: &Rails, dt: f32, length: f32) -> bool {
    if t.wait > 0.0 {
        t.wait -= dt;
        if t.wait > 0.0 || !t.turn {
            return false;
        }
        // the engine runs round its train at the terminus: it leads from the far end now, the
        // vehicles behind it the other way about, and the tender still behind it
        let tail = t.trail.mark_back(length);
        t.trail = t.trail.turned(length);
        (t.path, t.s, t.dir) = (tail.path, tail.s, -tail.dir);
        t.consist[2..].reverse();
        t.bodies[2..].reverse();
        t.turn = false;
        return true;
    }
    if t.speed == 0.0 {
        return false;
    }
    let Some(p) = rails.0.get(t.path) else { return false };
    let (from, s0) = (t.path, t.s);
    t.s += t.dir * t.speed * dt;
    // at the end of its line: on along another that meets it there, or at a terminus a wait
    let end = if t.s > p.len { Some((1, t.s - p.len)) } else if t.s < 0.0 { Some((0, -t.s)) } else { None };
    if let Some((end, over)) = end {
        let edge = if end == 1 { p.len } else { 0.0 };
        t.trail.lay(p, from, s0, edge, t.dir);
        t.legs = t.legs.wrapping_add(1);
        let pick = (world::hash2(t.seed as i32, t.legs as i32, 11) * 1024.0) as u32;
        match trains::onward(&rails.0, &rails.1, t.path, end, pick).and_then(|(q, e)| rails.0.get(q).map(|n| (q, e, n))) {
            Some((q, e, next)) => {
                let entry = if e == 0 { 0.0 } else { next.len };
                (t.path, t.s, t.dir) = if e == 0 { (q, over.min(next.len), 1.0) } else { (q, (next.len - over).max(0.0), -1.0) };
                t.trail.lay(next, q, entry, t.s, t.dir);
            }
            None => {
                t.s = edge;
                t.wait = TERMINUS_WAIT;
                t.turn = true;
            }
        }
    } else {
        t.trail.lay(p, from, s0, t.s, t.dir);
    }
    t.trail.trim(length + 0.05);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_gen::trees::LEAF_GROUPS;

    #[test]
    fn a_year_is_written_in_before_its_scenery_is_looked_at_and_handed_over() {
        // the game's systems as the game adds them, in a schedule set out but never run
        let mut app = App::new();
        game::plugin(&mut app);
        year_systems(&mut app);
        app.world_mut().schedule_scope(Update, |world, s| {
            s.initialize(world).expect("the schedule is set out");
            let g = s.graph();
            let key = |set: bevy::ecs::schedule::InternedSystemSet| *g.systems_in_set(set).unwrap().first().unwrap();
            let year = [key(game::pump.into_system_set().intern()), key(rebuild_year.into_system_set().intern()), key(handover::feed.into_system_set().intern())];
            // each pair writes something the other writes (the clock's built year, the queue), and
            // the scheduler lists every such pair it was not told the order of: none of these is listed
            for (a, b, _) in g.conflicting_systems().iter() {
                assert!(!(year.contains(a) && year.contains(b)), "the pump, rebuild_year and the feed are not all ordered against one another");
            }
            // and the order is the pump, then rebuild_year, then the feed
            let order: Vec<_> = s.systems().unwrap().map(|(k, _)| k).collect();
            let at = year.map(|k| order.iter().position(|&o| o == k).unwrap());
            assert!(at[0] < at[1] && at[1] < at[2], "{at:?}");
        });
    }

    /// A ground of 20 cells a side, its heights as `f` gives them at each vertex (x and z in
    /// cells): for the camera's rules over the ground. (A cell of the showcase's map is four of
    /// its letters a side.)
    fn ground_shaped(f: impl Fn(f32, f32) -> f32) -> Ground {
        let text: String = (0..80).map(|_| "x".repeat(80) + "\n").collect();
        let m = showcase::parse(&text).unwrap();
        let r = showcase::replay(&m, &showcase::fair::Fair::default());
        let mut g = world::build_ground(&r);
        assert_eq!((g.w, g.h, g.gw), (20, 20, 20 * world::VRES + 1));
        g.one = None;
        g.laid = None;
        for j in 0..g.gh {
            for i in 0..g.gw {
                g.hgt[j * g.gw + i] = f(i as f32 / world::VRES as f32, j as f32 / world::VRES as f32);
            }
        }
        g
    }

    #[test]
    fn the_wheel_and_r_come_nearer_than_the_close_view_and_stop_at_the_nearest() {
        // (Lexi, 7 December 2026: "Let the player zoom in even closer")
        const F: f32 = shots::FURTHEST_DIST;
        assert!(shots::NEAREST_DIST < shots::CLOSE_DIST);
        // a turn of the wheel from the close view goes nearer, as it did not before
        assert!(wheel_zoom(shots::CLOSE_DIST, 1.0, F) < shots::CLOSE_DIST);
        // from play distance enough turns come to the nearest, and no nearer
        let mut d = shots::PLAY_DIST;
        for _ in 0..60 {
            d = wheel_zoom(d, 1.0, F);
        }
        assert_eq!(d, shots::NEAREST_DIST);
        // and R held does the same, a frame at a time
        let mut d = shots::PLAY_DIST;
        for _ in 0..600 {
            d = key_zoom(d, -1.0 / 60.0, F);
        }
        assert_eq!(d, shots::NEAREST_DIST);
        // from there the wheel the other way and F draw back out, as far as the furthest
        assert!(wheel_zoom(shots::NEAREST_DIST, -1.0, F) > shots::NEAREST_DIST);
        assert!(key_zoom(shots::NEAREST_DIST, 1.0 / 60.0, F) > shots::NEAREST_DIST);
        assert_eq!(wheel_zoom(F, -1.0, F), F);
        assert_eq!(key_zoom(F, 1.0 / 60.0, F), F);
        // a region larger than the old island lets the camera further back, to see it whole
        assert_eq!(shots::furthest(110, 110), shots::FURTHEST_DIST);
        assert!(shots::furthest(240, 260) > 400.0);
        // nearer than the close view the look is scaled with the distance, and not from it out
        assert_eq!(shots::near_scale(shots::CLOSE_DIST), 1.0);
        assert_eq!(shots::near_scale(shots::PLAY_DIST), 1.0);
        assert!((shots::near_scale(0.75) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_eye_keeps_over_a_slope_that_rises_behind_the_spot_looked_at() {
        // level to z = 8, then rising 0.6 a cell to the south, where the camera stands unturned
        let g = ground_shaped(|_, z| 0.2 + 0.6 * (z - 8.0).max(0.0));
        let eye = |target: Vec3, p: f32, d: f32| target + Vec3::new(0.0, p.sin(), p.cos()) * d;
        let under = |at: Vec3| world::height_at(&g, at.x, at.z);
        let target = Vec3::new(10.0, 0.2, 7.9);
        let d = shots::NEAREST_DIST;
        // at the lowest tilt the eye would stand under the slope
        let low = eye(target, LOWEST_TILT, d);
        assert!(low.y < under(low), "{} over {}", low.y, under(low));
        let floor = eye_floor(&g, target, 0.0, d);
        assert!(floor > LOWEST_TILT + 0.2, "{}", floor.to_degrees());
        // at the floor the eye is clear of the ground by the clearance, and a little lower it is not
        let e = eye(target, floor, d);
        assert!(e.y >= under(e) + EYE_CLEARANCE - 1e-4, "{} over {}", e.y, under(e));
        let e = eye(target, floor - 0.2f32.to_radians(), d);
        assert!(e.y < under(e) + EYE_CLEARANCE, "the floor is not the least tilt: {}", floor.to_degrees());
        // a slope as steep and as long buried the eye from the close view as well, at the same tilt
        let from_close = eye_floor(&g, target, 0.0, shots::CLOSE_DIST);
        assert!((from_close - floor).abs() < 0.1f32.to_radians(), "{} {}", from_close.to_degrees(), floor.to_degrees());
        // turned to look up the slope (the camera to the north), or over level ground, the lowest will do
        assert_eq!(eye_floor(&g, target, std::f32::consts::PI, d), LOWEST_TILT);
        assert_eq!(eye_floor(&g, Vec3::new(10.0, 0.2, 4.0), 0.0, d), LOWEST_TILT);
        // the view is drawn at the greater of the tilt asked for and the ground's, the camera there
        let mut o = Orbit { target, yaw: 0.0, pitch: LOWEST_TILT, dist: d, floor: 0.0 };
        assert_eq!(o.tilt(), LOWEST_TILT);
        o.floor = floor;
        assert_eq!(o.tilt(), floor);
        assert!((orbit_transform(&o).translation - eye(target, floor, d)).length() < 1e-5);
        o.pitch = 1.2;
        assert_eq!(o.tilt(), 1.2);
    }

    #[test]
    fn the_ground_close_in_front_of_the_eye_does_not_hide_what_it_looks_at() {
        // level, with a bank 0.25 high across the line from the close view, a cell short of the spot
        let g = ground_shaped(|_, z| 0.2 + 0.25 * (1.0 - (z - 8.5).abs() / 0.3).max(0.0));
        let target = Vec3::new(10.0, 0.2, 7.5);
        // the eye stands clear of the level ground behind the bank, but the bank hides the spot
        let low_over_bank = 0.2 + LOWEST_TILT.tan();
        assert!(low_over_bank < 0.45, "{low_over_bank}");
        let floor = eye_floor(&g, target, 0.0, shots::CLOSE_DIST);
        assert!(floor > LOWEST_TILT + 1f32.to_radians(), "{}", floor.to_degrees());
        // at the floor the line goes over the bank's top (as near as the steps it is read in)
        let over_bank = 0.2 + floor.tan();
        assert!(over_bank > 0.45 && over_bank < 0.45 + LINE_CLEARANCE + 0.02, "{over_bank}");
        // from the nearest the bank is behind the eye, and the lowest will do
        assert_eq!(eye_floor(&g, target, 0.0, shots::NEAREST_DIST), LOWEST_TILT);
        // a ridge further off than the close view's distance from the eye is a view of the ridge, kept
        let g = ground_shaped(|_, z| 0.2 + (1.0 - (z - 9.5).abs() / 0.5).max(0.0));
        assert!(0.2 + 2.0 * LOWEST_TILT.tan() < 1.2);
        assert_eq!(eye_floor(&g, target, 0.0, 6.0), LOWEST_TILT);
    }

    /// A picture's view keeps the tilt asked for wherever the ground lets the eye see the spot,
    /// near or far, and is raised where it does not (`clear_pitch`). Before the eighty-eighth
    /// round its line was asked to keep the whole of `VIEW_CLEARANCE` over the ground from its
    /// first step, a thirty-second of the way, so a view nearer than a cell and a half over flat
    /// ground was always taken from straight above, and the hares and the lemmings could only be
    /// seen from over their backs.
    #[test]
    fn a_picture_s_view_keeps_its_tilt_close_in_and_is_raised_over_a_hill() {
        let level = ground_shaped(|_, _| 0.2);
        let target = Vec3::new(10.0, 0.2, 10.0);
        let deg = |p: f32| p.to_radians();
        // level ground: a near view, a close one and a far one each keep a low tilt
        for dist in [0.4, 1.0, 8.0] {
            assert_eq!(clear_pitch(&level, target, 0.0, deg(20.0), dist), deg(20.0), "{dist}");
        }
        // an eye so near and so low it would be within VIEW_CLEARANCE of the ground is raised until
        // it is not
        let p = clear_pitch(&level, target, 0.0, deg(5.0), 0.2);
        assert!(p > deg(5.0) && 0.2 * p.sin() >= VIEW_CLEARANCE && 0.2 * (p - deg(2.0)).sin() < VIEW_CLEARANCE, "{}", p.to_degrees());
        // a ridge 0.5 high a cell behind the spot, toward the eye, hides it from a low view three
        // cells off: raised until the line goes over the ridge
        let ridge = ground_shaped(|_, z| 0.2 + 0.5 * (1.0 - (z - 11.0).abs() / 0.3).max(0.0));
        let p = clear_pitch(&ridge, target, 0.0, deg(10.0), 3.0);
        assert!(p > deg(24.0) && p < deg(34.0), "{}", p.to_degrees());
        assert!(0.2 + p.tan() > 0.7, "{}", p.to_degrees());
    }

    #[test]
    fn the_tilt_the_ground_asks_is_taken_at_once_and_let_go_of_gently() {
        assert_eq!(next_floor(0.3, 0.6, 1.0 / 60.0), 0.6);
        // let go of over about a second: most of the way, not all of it, and never past
        let fall = |frames: usize| (0..frames).fold(0.6, |f, _| next_floor(f, 0.3, 1.0 / 60.0));
        assert!(fall(60) > 0.3 && fall(60) < 0.33, "{}", fall(60));
        assert!(fall(10) > 0.45, "{}", fall(10));
        assert!(fall(600) >= 0.3, "{}", fall(600));
    }

    #[test]
    fn close_up_the_view_eases_to_the_ground_it_looks_at() {
        // a ridge along x at z = 10, falling 0.8 a cell either side
        let g = ground_shaped(|_, z| 1.0 - 0.8 * (z - 10.0).abs());
        let crest = Vec3::new(10.0, 1.0, 10.0);
        // from the nearest, the middle of the view is a little under the crest
        let near = view_level(&g, crest, shots::NEAREST_DIST);
        assert!((near - 1.0).abs() < 0.035, "{near}");
        // from the close view it is as it was, the ring a quarter of a cell wide
        let close = view_level(&g, crest, shots::CLOSE_DIST);
        let ring: f32 = (0..8)
            .map(|i| {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                world::height_at(&g, 10.0 + 0.25 * a.cos(), 10.0 + 0.25 * a.sin())
            })
            .sum();
        assert!((close - (2.0 + ring) / 10.0).abs() < 1e-5, "{close}");
        // which would have put the nearest view's middle a tenth of a cell into the ridge
        assert!(1.0 - close > 0.08, "{close}");
    }

    #[test]
    fn close_up_the_suns_finest_shadows_are_drawn_over_a_shorter_stretch() {
        let lk = Look::standard();
        let first = |near: f32| sun_cascades(&lk, near).bounds[0];
        assert_eq!(first(1.0), lk.shadows.first_far);
        let near = shots::near_scale(shots::NEAREST_DIST);
        assert!((first(near) - lk.shadows.first_far * near).abs() < 1e-4, "{}", first(near));
        // and as far out as the look has them, however near the camera
        let last = *sun_cascades(&lk, near).bounds.last().unwrap();
        assert!((last - lk.shadows.max_distance).abs() < 1e-3, "{last}");
        assert_eq!(sun_cascades(&lk, near).bounds.len(), lk.shadows.cascades);
    }

    /// Run a season clock for some seconds at 30 frames a second; the year's
    /// clock runs beside it at `speed`. Returns the clock, how far the season
    /// went in all, and the biggest move between two frames.
    fn run_seasons(c: SeasonClock, playing: bool, speed: f32, secs: f32) -> (SeasonClock, f32, f32) {
        run_dated(c, playing, speed, secs, true)
    }

    /// The same, saying whether the clock shows a month (it does while it runs).
    fn run_dated(mut c: SeasonClock, playing: bool, speed: f32, secs: f32, dated: bool) -> (SeasonClock, f32, f32) {
        let dt = 1.0 / 30.0;
        let (mut t, mut went, mut jump) = (10.0f32, 0.0f32, 0.0f32);
        for _ in 0..(secs / dt).round() as usize {
            let before = c.phase;
            if playing {
                t += speed * dt;
            }
            c.advance(playing, speed, t, dt, dated);
            let d = ((c.phase - before + 0.5).rem_euclid(1.0) - 0.5).abs();
            went += d;
            jump = jump.max(d);
        }
        (c, went, jump)
    }

    #[test]
    fn seasons_take_their_time_at_any_speed() {
        // from a season a second up, one round in SEASON_ROUND_SECS and no faster
        for speed in [0.25, 0.5, 1.0, 2.0, 4.0, 20.0] {
            let (c, went, jump) = run_seasons(SeasonClock::default(), true, speed, SEASON_ROUND_SECS);
            assert!((went - 1.0).abs() < 0.01, "at {speed} years a second the season went {went} rounds in {SEASON_ROUND_SECS} s");
            assert!(jump <= 1.0 / SEASON_ROUND_SECS / 30.0 + 1e-5, "a jump of {jump} at {speed}");
            assert!(!c.follows);
            assert!((c.phase - 0.55).abs() < 0.01, "a whole round comes back to where it began, not {}", c.phase);
        }
    }

    #[test]
    fn seasons_hold_on_a_year_gone_by_and_do_not_jump_on_resuming() {
        let (c, _, _) = run_seasons(SeasonClock::default(), true, 4.0, 5.0);
        let held = c.phase;
        // stopped where the bar shows a year and no month: the season stays where it is
        let (c, went, _) = run_dated(c, false, 4.0, 60.0, false);
        assert_eq!(c.phase, held);
        assert_eq!(went, 0.0);
        assert!(!c.follows);
        let (_, _, jump) = run_seasons(c, true, 0.5, 1.0);
        assert!(jump <= 1.0 / SEASON_ROUND_SECS / 30.0 + 1e-5, "resuming jumped {jump}");
    }

    #[test]
    fn a_stopped_clock_that_shows_a_month_shows_its_season() {
        // run fast, so the seasons are on their own round, then stop in the middle of a year
        let (c, _, _) = run_seasons(SeasonClock::default(), true, 2.0, 7.3);
        assert!(!c.follows);
        // (run_dated's year clock begins at 10.0 and does not move while stopped: midwinter)
        let (c, _, jump) = run_dated(c, false, 2.0, 3.0, true);
        assert!(c.follows);
        let off = ((c.phase + 0.5).rem_euclid(1.0) - 0.5).abs();
        assert!(off < 0.005, "the season is {} off the date three seconds after stopping", off);
        assert!(jump < 0.013, "eased with a jump of {jump}");
    }

    #[test]
    fn the_two_slowest_speeds_keep_the_seasons_on_the_date() {
        for s in clock::SPEEDS {
            let (c, _, _) = run_seasons(SeasonClock { phase: 0.0, follows: true, coarse: false }, true, s.rate, 6.0);
            // the year's clock began at 10.0 and has run for six seconds
            let date = (s.rate * 6.0).fract();
            let off = ((c.phase - date + 0.5).rem_euclid(1.0) - 0.5).abs();
            if 1.0 / s.rate >= clock::FOLLOW_YEAR_SECS - 1e-3 {
                assert!(c.follows, "{}", s.name);
                assert!(off < 0.03, "{}: the season is {off} of a year off the date", s.name);
                // what is drawn is within a step of it, and at a month a second the steps are the longer ones
                let drawn = season_phase(&c, None);
                assert!((drawn - c.phase).abs() <= 1.0 / 96.0, "{}", s.name);
                assert_eq!(c.coarse, 1.0 / s.rate < SEASON_ROUND_SECS - 1e-3, "{}", s.name);
                if c.coarse {
                    // every such step is a whole number of the 192 the ground and the sun count
                    for i in 0..96 {
                        let ph = season_phase(&SeasonClock { phase: (i as f32 + 0.6) / 96.0, follows: true, coarse: true }, None);
                        assert_eq!((ph * 192.0).floor() as i32, 2 * i);
                    }
                }
            } else {
                assert!(!c.follows, "{}", s.name);
                assert!((c.phase - 6.0 / SEASON_ROUND_SECS).abs() < 0.01, "{}: the seasons' own round", s.name);
            }
        }
    }

    #[test]
    fn a_wood_sheds_and_buds_once_a_round_at_any_speed_and_holds_when_paused() {
        // the trees go by the seasons' clock: each group of broadleaves loses its leaves once and
        // gets them back once in a round, at 1x and at 8x alike, and the leaves are gold before they fall
        let dt = 1.0 / 30.0;
        let lk = Look::standard();
        for speed in [0.5, 4.0] {
            for group in 0..LEAF_GROUPS {
                let mut c = SeasonClock::default();
                let (mut t, mut shed, mut bud, mut gold) = (10.0f32, 0, 0, false);
                assert!(in_leaf(c.phase, group), "a game opens in summer leaf");
                for _ in 0..(SEASON_ROUND_SECS / dt).round() as usize {
                    let before = in_leaf(c.phase, group);
                    t += speed * dt;
                    c.advance(true, speed, t, dt, true);
                    let now = in_leaf(c.phase, group);
                    shed += (before && !now) as usize;
                    bud += (!before && now) as usize;
                    let tint = lk.foliage.tint(c.phase);
                    gold |= now && tint[0] > 1.15 * tint[1];
                }
                assert_eq!((shed, bud), (1, 1), "group {group} at {speed} years a second");
                assert!(gold, "group {group} is never gold in leaf at {speed} years a second");
                // paused in the depth of winter, the trees stay bare
                let mut c = SeasonClock { phase: 0.02, follows: false, coarse: false };
                // (on a year gone by, where the bar shows no month)
                for _ in 0..300 {
                    c.advance(false, speed, t, dt, false);
                }
                assert!(!in_leaf(c.phase, group));
            }
        }
    }

    #[test]
    fn seasons_follow_the_year_when_the_years_go_slowly() {
        // a year in 60 seconds: the season is the date's
        let speed = 1.0 / 60.0;
        let (c, _, jump) = run_seasons(SeasonClock::default(), true, speed, 30.0);
        assert!(c.follows);
        // the year's clock began at 10.0 and has run half a year, to midsummer
        assert!((c.phase - 0.5).abs() < 0.01, "the season is {} at midsummer", c.phase);
        // easing from high summer round to midwinter took no visible jump
        assert!(jump < 0.013, "eased with a jump of {jump}");
        // stopped there (the year's clock at 10.5), the season stays on the date
        let mut p = c;
        for _ in 0..150 {
            p.advance(false, speed, 10.5, 1.0 / 30.0, true);
        }
        assert!(p.follows);
        assert!((p.phase - c.phase).abs() < 0.01, "the season moved from {} to {} while the clock was stopped on its date", c.phase, p.phase);
    }

    #[test]
    fn people_are_counted_with_a_comma_for_thousands() {
        assert_eq!(fmt_pop(0.0), "0");
        assert_eq!(fmt_pop(950.0), "950");
        assert_eq!(fmt_pop(999.6), "1,000");
        assert_eq!(fmt_pop(1_004.0), "1,004");
        assert_eq!(fmt_pop(12_999.6), "13,000");
        assert_eq!(fmt_pop(254_038.2), "254,038");
        assert_eq!(fmt_pop(999_999.7), "1.00 million");
        assert_eq!(fmt_pop(1_251_000.0), "1.25 million");
        assert_eq!(fmt_pop(f32::NAN), "0");
    }

    fn news(year: f32, weight: f32, title: &str) -> replay::Event {
        replay::Event { year, kind: "town".into(), weight, title: title.into(), text: String::new(), cell: None, kept: None, seq: 0 }
    }

    #[test]
    fn toasts_keep_their_words_when_the_news_is_sorted_again() {
        let mut events = vec![news(1759.9, 0.9, "An old thing"), news(1760.7, 0.7, "Coke smelting"), news(1760.8, 0.3, "A small thing"), news(1760.95, 0.6, "A works opens")];
        // the year's major news, and nothing minor or from another year
        let shown = news_toasts(&events, 1760.0, 1761.0, events.len(), 5.0);
        let titles: Vec<&str> = shown.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["Coke smelting", "A works opens"]);
        assert!(shown.iter().all(|t| t.since == 5.0));
        assert_eq!((shown[0].when.as_str(), shown[1].when.as_str()), ("September 1760", "December 1760"));
        // a live game adds news dated before what is there and sorts the list, as live::apply_year does
        events.push(news(1760.1, 0.9, "News that came late"));
        events.sort_by(|a, b| a.year.total_cmp(&b.year));
        // the place a toast came from now holds something else; the toast still says what it said
        assert_eq!(events[1].title, "News that came late");
        assert_eq!(shown[0].title, "Coke smelting");
        assert_eq!(shown[1].title, "A works opens");
    }

    #[test]
    fn news_goes_up_in_its_month_or_when_it_comes_if_that_is_later() {
        let mut events = vec![news(1784.21, 0.9, "A line opens"), news(1784.55, 0.9, "A poor harvest"), news(1784.9, 0.9, "A town founded")];
        for (i, e) in events.iter_mut().enumerate() {
            e.seq = i;
        }
        let titles = |from: f32, to: f32, known: usize| news_toasts(&events, from, to, known, 0.0).iter().map(|t| t.title.clone()).collect::<Vec<_>>();
        // a year gone by, played again: each item as the clock passes its date
        assert_eq!(titles(1784.0, 1784.17, 3), Vec::<String>::new());
        assert_eq!(titles(1784.17, 1784.25, 3), ["A line opens"]);
        assert_eq!(titles(1784.25, 1784.5, 3), Vec::<String>::new());
        assert_eq!(titles(1784.5, 1784.58, 3), ["A poor harvest"]);
        // a live game: the line opened in March and was told then; the harvest and the town
        // are only known at the year's end, and go up when they come, dated as they are
        assert_eq!(titles(1784.17, 1784.25, 0), ["A line opens"]);
        let late = news_toasts(&events, 1784.99, 1784.999, 1, 0.0);
        assert_eq!(late.iter().map(|t| t.when.as_str()).collect::<Vec<_>>(), ["July 1784", "November 1784"]);
        // news that has come while the clock is still short of its date waits for the clock
        assert_eq!(titles(1784.4, 1784.5, 1), Vec::<String>::new());
        assert_eq!(titles(1784.5, 1784.6, 3), ["A poor harvest"]);
        assert_eq!(titles(1784.7, 1784.95, 3), ["A town founded"]);
        // and nothing goes up twice: what was known and is past stays down
        assert_eq!(titles(1784.95, 1784.999, 3), Vec::<String>::new());
    }

    fn args(line: &str) -> Result<Args, String> {
        let v: Vec<String> = line.split_whitespace().map(String::from).collect();
        parse(&v)
    }

    #[test]
    fn every_option_is_still_read() {
        let a = args(
            "runs/x/run.bin --year 1846 --shot out.png --size 800x600 --at 31.5,29.5 --look looks/dusk.toml --yaw 25 --pitch 38 --dist 10 --frames 12 --wait 3 \
             --no-tilt --seed 11 --advance 20 --pick 3,4.5 --ground-debug --class-map --season 0.25 --describe 7,8 \
             --view a.png,1900,77.5,47.5,25,38,10,0.75,markets --view b.png,,,,,,,none --view c.png --script print              --lab works-kinds --out out/lab --tilt --loupe 3 --turn 45",
        )
        .unwrap();
        assert_eq!((a.run.as_str(), a.named_run, a.new), ("runs/x/run.bin", true, false));
        assert_eq!((a.year, a.shot.as_deref(), a.size), (Some(1846), Some("out.png"), (800, 600)));
        assert_eq!((a.at, a.look_file.as_deref(), a.yaw, a.pitch, a.dist), (Some((31.5, 29.5)), Some("looks/dusk.toml"), 25.0, 38.0, Some(10.0)));
        assert_eq!((a.frames, a.wait, a.tilt), (12, Some(3.0), false));
        assert_eq!((a.lab.as_deref(), a.out.as_deref(), a.lab_tilt, a.loupe, a.lab_turn), (Some("works-kinds"), Some("out/lab"), true, 3, Some(45.0)));
        assert_eq!((a.seed, a.advance), (11, 20));
        assert_eq!((a.pick, a.describe), (Some((3.0, 4.5)), Some((7.0, 8.0))));
        assert_eq!((a.ground_debug, a.class_map, a.season, a.script.as_deref()), (true, true, Some(0.25), Some("print")));
        assert_eq!(a.views.len(), 3);
        let v = &a.views[0];
        assert_eq!((v.path.as_str(), v.year, v.look, v.yaw, v.pitch, v.dist), ("a.png", Some(1900), Some((77.5, 47.5)), 25.0, 38.0, Some(10.0)));
        assert_eq!((v.season, v.tab), (Some(0.75), Some(Some(ui::Tab::Markets))));
        // empty values fall back; "none" closes the panel
        let v = &a.views[1];
        assert_eq!((v.year, v.look, v.dist, v.season, v.tab), (None, None, None, None, Some(None)));
        assert_eq!((a.views[2].path.as_str(), a.views[2].tab), ("c.png", None));
        // a view's words: a panel, a map view and what the Markets panel shows, in any order
        let a = args("--overlay price:coal --view a.png,1850,,,,,,markets,price:coal,open:coal --view b.png,1850,,,,,,wages,0.0,island").unwrap();
        assert_eq!(a.overlay.as_deref(), Some("price:coal"));
        let v = &a.views[0];
        assert_eq!((v.tab, v.overlay.as_deref(), v.markets.as_deref()), (Some(Some(ui::Tab::Markets)), Some("price:coal"), Some("open:coal")));
        let v = &a.views[1];
        assert_eq!((v.tab, v.overlay.as_deref(), v.markets.as_deref(), v.season), (None, Some("wages"), Some("island"), Some(0.0)));
        // the standard shots play the whole game first
        let a = args("--advance 20 --shots out/shots --shots-compare out/before --shots-note abc123").unwrap();
        assert_eq!((a.shots.as_deref(), a.shots_compare.as_deref(), a.shots_note.as_str(), a.advance), (Some("out/shots"), Some("out/before"), "abc123", usize::MAX - 1));
        // a scripted run takes its own pictures
        let a = args("--advance 20 --shots out/shots --script print").unwrap();
        assert_eq!((a.shots, a.advance), (None, 20));
        // two numbers after --look are the point to look at, which --look used to mean
        let a = args("--compare-shots out/a out/b --look 31.5,29.5").unwrap();
        assert_eq!((a.compare_shots, a.at, a.look_file), (Some(("out/a".to_string(), "out/b".to_string())), Some((31.5, 29.5)), None));
    }

    #[test]
    fn no_run_named_means_a_new_game() {
        let a = args("").unwrap();
        assert!(a.new && !a.named_run);
        assert_eq!((a.seed, a.advance, a.size, a.pitch, a.frames, a.wait, a.tilt), (7, 0, (1600, 1000), shots::PLAY_PITCH, 40, None, true));
        assert!(args("--new --seed 3").unwrap().new);
        // a run and --new together: a new game, as before
        assert!(args("runs/x/run.bin --new").unwrap().new);
        // nothing asked for but the game: the island's saved game may be gone on with
        assert!(!a.fresh && a.load.is_none() && a.save.is_none());
        // --new and --seed ask for a new game whatever is saved
        assert!(args("--new").unwrap().fresh && args("--seed 3").unwrap().fresh);
        // one land (0.3.0): the options that chose another are refused by name, in a sentence
        for gone in ["--old-land", "--new-land"] {
            for line in [format!("{gone} --seed 3"), format!("runs/x/run.bin {gone}"), format!("{gone} --load mine.json")] {
                let e = args(&line).err().unwrap();
                assert_eq!(e, format!("{gone} is no longer an option: the land is a piece of a globe, the only land this version makes"), "{line}");
            }
        }
        for said in ["globe=0", "globe=1", "globe=0,rain=600", "rain=1.5,globe=0"] {
            let e = args(&format!("--island {said}")).err().unwrap();
            assert!(e.contains("globe is not a setting") && e.contains("the only land this version makes"), "{said}: {e}");
        }
        // and the island maker's own settings, gone with it
        for said in ["hills=1400", "lakes=0"] {
            assert!(args(&format!("--island {said}")).err().unwrap().contains("no setting called"), "{said}");
        }
        for retired in ["--settlers off", "--ideas-by-sea on", "--experimental"] {
            assert!(args(retired).is_err(), "{retired}");
        }
        assert!(args("--landfall").unwrap().switches.plain() && args("--new").unwrap().switches.plain());
        // the island settled whole is begun by --settled (20 December 2026), never beside landfall
        let s = args("--settled").unwrap();
        assert!(s.settled && s.new && !s.landfall && start_word(s.landfall, s.settled) == "settled");
        assert_eq!(start_word(false, false), "half");
        assert!(args("--settled --landfall").err().unwrap().contains("two starts"));
        // the island's settings (isostate_core::island) make a new game, are tried on the start
        // asked for before an island is made, and are refused beside --load
        // (the land is a piece of a globe: rain and coal are the planet's knobs)
        let a = args("--island rain=1.5,coal=2 --island ore=0.5").unwrap();
        assert!(a.new && a.fresh);
        assert_eq!(a.island.words(), "rain=1.5,coal=2,ore=0.5");
        assert!(args("--island rain=1.5 --load mine.json").err().unwrap().starts_with("--island makes a new island, and --load goes on with one"));
        assert!(args("--island rain=60").err().unwrap().contains("outside its range"));
        assert!(args("--island towns=3 --landfall").err().unwrap().contains("landfall begins with one town"));
        assert!(args("--island people=8000 --landfall").is_ok());
        // a saved game is a game, even beside a recorded run
        let a = args("runs/x/run.bin --load mine.json --save other.json").unwrap();
        assert_eq!((a.new, a.fresh, a.load.as_deref(), a.save.as_deref()), (true, false, Some("mine.json"), Some("other.json")));
    }

    #[test]
    fn a_plain_start_goes_on_with_the_session_and_every_game_is_one_kind() {
        use live::Keeping;
        // what opens, whether it is a plain start (which goes on with the planet's session), and where it is kept
        let opens = |line: &str| {
            let a = args(line).unwrap();
            let o = opening(&a);
            (a.new, a.sandbox, o.plain(), o.keeping())
        };
        // nobody asked for anything: a game, gone on with from the planet's session and kept there
        assert_eq!(opens(""), (true, true, true, Keeping::Session));
        // any other start makes the island anew, and keeps it in the session all the same
        for line in ["--seed 7", "--advance 40", "--new", "--sandbox --new"] {
            assert_eq!(opens(line), (true, true, false, Keeping::Session), "{line}");
        }
        // nobody at it: kept nowhere
        // (a script goes on with a session where ISOSTATE_SAVES names a folder, which other tests in this
        // program set, so whether it is a plain start is not asked here)
        let script = |line: &str| {
            let (new, sandbox, _, kept) = opens(line);
            (new, sandbox, kept)
        };
        assert_eq!(script("--script print"), (true, true, Keeping::Nowhere));
        // unless --keep asks for the session (refused where ISOSTATE_SAVES names no folder: `keep_refused`)
        assert_eq!(script("--script print --keep"), (true, true, Keeping::Session));
        assert!(!opens("--script print --advance 40").2, "years played first are never a plain start");
        for line in ["--shots out/shots", "--land-shots out/land", "--shot a.png", "--view a.png,1800", "--describe 30,30", "--class-map --view a.png"] {
            assert_eq!(opens(line), (true, true, false, Keeping::Nowhere), "{line}");
        }
        // a saved game is gone on with and kept in the session
        assert_eq!(opens("--load mine.json"), (true, true, false, Keeping::Session));
        // a place that was named is the place
        assert_eq!(opens("--save s.json"), (true, true, false, Keeping::Named("s.json".into())));
        // the family game's options went with it
        for gone in ["--family", "--families 6", "--demo"] {
            assert!(args(gone).err().unwrap().ends_with("is not an option"), "{gone}");
        }
        // a recorded run is no game
        let a = args("RUN.bin").unwrap();
        assert!(!a.new && !a.sandbox);
        assert!(!args("RUN.bin --sandbox").unwrap().sandbox);
        // and a new game runs to 2050
        assert_eq!(opening(&args("").unwrap()).to, Some(2050));
    }

    #[test]
    fn an_option_that_is_not_one_is_refused() {
        assert_eq!(args("--sesaon 0.5").err().unwrap(), "--sesaon is not an option");
        assert_eq!(args("--advance 30 --veiw x.png").err().unwrap(), "--veiw is not an option");
        assert_eq!(args("-x").err().unwrap(), "-x is not an option");
        // an option with nothing after it
        assert_eq!(args("--advance").err().unwrap(), "--advance needs a value after it");
        // a negative number after an option is its value, not an option
        assert_eq!(args("--yaw -30").unwrap().yaw, -30.0);
        // a value that cannot be read is refused, not replaced by the default
        assert_eq!(args("--advance 3O").err().unwrap(), "--advance: 3O is not a number it can take");
        assert_eq!(args("--advance -5").err().unwrap(), "--advance: -5 is not a number it can take");
        assert_eq!(args("--season summer").err().unwrap(), "--season: summer is not a number it can take");
        assert_eq!(args("--wait nan").err().unwrap(), "--wait: nan is not a number it can take");
        assert_eq!(args("--year 1846.5").err().unwrap(), "--year: 1846.5 is not a number it can take");
        assert_eq!(args("--describe 12").err().unwrap(), "--describe: 12 should be two numbers with a comma between them");
        assert_eq!(args("--at 31.5,here").err().unwrap(), "--at: here is not a number it can take");
        assert_eq!(args("--at 31.5").err().unwrap(), "--at: 31.5 should be two numbers with a comma between them");
        // --look takes a look file, or two numbers as --at does; half a point is refused
        assert_eq!(args("--look 31.5,here").err().unwrap(), "--look: here is not a number it can take");
        assert_eq!(args("--look").err().unwrap(), "--look needs a value after it");
        // the options of the standard shots and the lab
        assert_eq!(args("--loupe big").err().unwrap(), "--loupe: big is not a number it can take");
        assert_eq!(args("--loupe 20").unwrap().loupe, 8);
        assert_eq!(args("--turn left").err().unwrap(), "--turn: left is not a number it can take");
        assert_eq!(args("--shots").err().unwrap(), "--shots needs a value after it");
        assert_eq!(args("--compare-shots out/a").err().unwrap(), "--compare-shots needs two directories after it");
        assert_eq!(args("--lab").err().unwrap(), "--lab needs a value after it");
        // map views (a good the run does not have is refused before a game's island is made, or once a recorded run is read: tests/options.rs)
        assert_eq!(args("--overlay rents").err().unwrap(), format!("--overlay: rents is not a map view: {}", overlay::VIEWS_WORDS));
        assert!(args("--overlay rent+ever").is_err() && args("--overlay made:coal+30").is_ok() && args("--overlay deposits+all").is_ok());
        assert_eq!(args("--overlay").err().unwrap(), "--overlay needs a value after it");
        // a script's steps are read with the options
        assert_eq!(args("--script bogus").err().unwrap(), "--script: bogus: not a step (see the top of script.rs)");
        assert_eq!(args("--script key:Nope").err().unwrap(), "--script: key:Nope: no key called Nope");
        // saved games
        assert_eq!(args("--load").err().unwrap(), "--load needs a value after it");
        assert_eq!(args("--new --save").err().unwrap(), "--save needs a value after it");
        // the option after --load or --save is not the file's name (--size was once taken for it)
        assert_eq!(
            args("--load --size 800x600").err().unwrap(),
            "--load needs the name of a saved game after it, and --size is another option: put the name between them (a name that begins with dashes is written ./--size)"
        );
        assert!(args("--new --save --advance 3").err().unwrap().starts_with("--save needs the name of a file to keep the game in after it, and --advance is another option"));
        assert!(args("--shots --wait 3").err().unwrap().starts_with("--shots needs a directory after it, and --wait is another option"));
        // nor after --shot, --look, --view or --shots-note: --shot --new once took --new for the picture's name
        assert_eq!(
            args("--shot --new").err().unwrap(),
            "--shot needs the name of a picture after it, and --new is another option: put the name between them (a name that begins with dashes is written ./--new)"
        );
        assert!(args("--look --advance 3").err().unwrap().starts_with("--look needs the name of a look file after it, and --advance is another option"));
        assert!(args("--view --shot x.png").err().unwrap().starts_with("--view needs a picture's name and its view after it, and --shot is another option"));
        // (a note is a line of text, not a name: no ./ is offered for it)
        assert_eq!(
            args("--shots out --shots-note --shots-compare before").err().unwrap(),
            "--shots-note needs a line of text after it, and --shots-compare is another option: put the line between them"
        );
        assert_eq!(args("--shots out --shots-note").err().unwrap(), "--shots-note needs a value after it");
        let empty: Vec<String> = ["--shots", "out", "--shots-note", ""].map(String::from).to_vec();
        assert_eq!(parse(&empty).err().unwrap(), "--shots-note needs a line of text after it");
        assert_eq!(args("--shot ./--new.png").unwrap().shot.as_deref(), Some("./--new.png"));
        assert_eq!(args("--load ./--odd.json").unwrap().load.as_deref(), Some("./--odd.json"));
        assert_eq!(args("--load -odd.json").unwrap().load.as_deref(), Some("-odd.json"));
        // a last year no game can be played to is refused with the options, before an island is made; with none asked for, a new game runs to 2050
        // (the default is the Opening's), and the standard pictures always play a game to 1900
        assert_eq!(args("--to 2051").err().unwrap(), "--to: a game is played to a year from 1900 to 2050, not 2051; give a year in that range");
        assert_eq!(args("--to 1899").err().unwrap(), "--to: a game is played to a year from 1900 to 2050, not 1899; give a year in that range");
        assert_eq!(args("--to").err().unwrap(), "--to needs a value after it");
        assert_eq!((args("--to 1950").unwrap().to, args("--new").unwrap().to), (Some(1950), None));
        assert_eq!((args("--shots out --to 2050").unwrap().to, args("--shots out").unwrap().to), (Some(1900), Some(1900)));
        assert_eq!(args("--seed seven").err().unwrap(), "--seed: seven is not a number it can take");
        assert_eq!(args("--size 800").err().unwrap(), "--size: 800 should be two numbers with an x between them");
        assert_eq!(args("--size 0x600").err().unwrap(), "--size: a picture needs a width and a height");
        // in a view an empty value falls back, and one that is not a number is refused
        assert_eq!(args("--view a.png,l850").err().unwrap(), "--view: l850 is not a number it can take");
        assert_eq!(args("--view a.png,1850,markets").err().unwrap(), "--view: markets is not a number it can take");
        assert!(args("--view a.png,,,,,,").is_ok());
        // a word in a view that is no panel, no map view and nothing the Markets panel shows is
        // refused: "rents" was once read as no panel, and the picture taken of the plain map
        assert_eq!(
            args("--view a.png,1850,,,,,,rents").err().unwrap(),
            "--view: rents is not a word a view takes: use a panel (markets, news, hand, rules, towns or none), a map view as for --overlay, or island or open:GOOD for the Markets panel"
        );
        assert!(args("--view a.png,1850,,,,,,wages,famly").err().unwrap().starts_with("--view: famly is not a word a view takes"));
        assert!(args("--view a.png,1850,,,,,,open:months").err().unwrap().starts_with("--view: open:months is not a word a view takes"));
        for words in ["none", "None", "Markets,price:coal", "news,island:months", "open:Coal:months", "towns,plain,0.5"] {
            assert!(args(&format!("--view a.png,1850,,,,,,{words}")).is_ok(), "{words}");
        }
        // asking for the list
        assert_eq!(args("--help").err().unwrap(), "");
        // the list names every option the reader knows
        for opt in ["--new", "--seed", "--landfall", "--settled", "--load", "--save", "--keep", "--sandbox", "--wilds", "--to", "--advance", "--year", "--size", "--at", "--look", "--yaw", "--pitch", "--dist", "--no-tilt", "--season", "--pick", "--overlay", "--describe", "--probe", "--xray", "--bare", "--town", "--view", "--shot", "--wait", "--frames", "--time", "--fps", "--measure", "--relief", "--strip", "--pan", "--crop", "--ground-debug", "--class-map", "--script", "--shots", "--land-shots", "--shots-compare", "--shots-note", "--compare-shots", "--compare", "--lab", "--out", "--tilt", "--loupe", "--turn", "--census", "--places", "--version", "--help", "--start-page", "--page-shot", "--carry-planets"] {
            assert!(USAGE.contains(opt), "the usage text leaves out {opt}");
        }
    }

    /// The line in the corner says the relief, and nothing is said at the game's own.
    #[test]
    fn the_corner_says_the_relief_drawn() {
        assert_eq!(relief_said(1.0), None);
        assert_eq!(relief_said(1.5).unwrap().0, "Relief 1.5: heights drawn 4.5 times");
        assert_eq!(relief_said(2.0).unwrap().0, "Relief 2: heights drawn 6 times");
        assert!(relief_said(2.0).unwrap().1.contains("shown in numbers is true"));
    }

    /// 10 December 2026: the hills drawn taller than they are, by one stated factor.
    #[test]
    fn the_relief_is_a_number_from_one_to_three() {
        assert_eq!(args("--sandbox").unwrap().relief, 1.0);
        assert_eq!(args("--relief 1.5 --sandbox").unwrap().relief, 1.5);
        assert!(args("--relief 0.5").err().unwrap().starts_with("--relief: 0.5 is not a relief from 1 to 3"));
        assert!(args("--relief tall").is_err());
    }

    /// Lexi, 4 December 2026: the island alone, with nothing of the interface drawn over it.
    #[test]
    fn a_run_may_be_bare() {
        assert!(args("--sandbox --bare --shot a.png").unwrap().bare);
        assert!(!args("--sandbox --shot a.png").unwrap().bare);
    }

    /// Lexi, 4 December 2026: games played to 2050 and what their scenery builds counted.
    #[test]
    fn the_census_is_asked_for_with_its_directory() {
        let a = args("--census out/census --seed 11").unwrap();
        assert_eq!((a.census.as_deref(), a.seed, a.fresh), (Some("out/census"), 11, true));
        assert!(!args("--census out/census").unwrap().fresh);
        assert_eq!(args("--census").err().unwrap(), "--census needs a value after it");
    }

    /// Lexi 109: the most frames a second, for one run.
    #[test]
    fn the_frames_a_second_may_be_capped_for_a_run() {
        assert_eq!(args("--fps 30").unwrap().fps, Some(pace::Cap::Thirty));
        assert_eq!(args("--fps screen").unwrap().fps, Some(pace::Cap::Screen));
        assert_eq!(args("--new").unwrap().fps, None);
        assert!(args("--fps 144").err().unwrap().contains("30, 60 or screen"));
    }

    /// Lexi, 2 December 2026, on making the water cheaper to tweak: the water held at a moment, a
    /// strip of moments in one picture, and only a part of a picture kept.
    #[test]
    fn the_water_may_be_held_still_and_pictures_taken_as_strips_and_cut() {
        let a = args("--shot w.png --time 2.5 --strip 6,0.4 --crop 100,50,400,300").unwrap();
        assert_eq!((a.time, a.strip, a.crop), (Some(2.5), Some((6, 0.4)), Some(Crop::At(100, 50, 400, 300))));
        assert_eq!(args("--shot w.png --crop 300x200").unwrap().crop, Some(Crop::Middle(300, 200)));
        // the water held still needs no picture: a game may be watched with it so
        assert_eq!(args("--time 0").unwrap().time, Some(0.0));
        assert!(args("--time -1").err().unwrap().contains("nought seconds or more"));
        for bad in ["1,0.5", "17,0.5", "4,0", "4", "four,0.5"] {
            assert!(args(&format!("--shot w.png --strip {bad}")).is_err(), "--strip {bad}");
        }
        for bad in ["0x200", "10,10,0,5", "1,2,3", "big"] {
            assert!(args(&format!("--shot w.png --crop {bad}")).is_err(), "--crop {bad}");
        }
        // a strip taken while the camera slides, either way, which needs a strip and a slide
        assert_eq!(args("--shot w.png --strip 6,4 --pan 0.002").unwrap().pan, Some(0.002));
        assert_eq!(args("--shot w.png --strip 6,4 --pan -0.002").unwrap().pan, Some(-0.002));
        assert!(args("--shot w.png --pan 0.002").err().unwrap().contains("--strip"));
        assert!(args("--shot w.png --strip 6,4 --pan 0").err().unwrap().contains("not 0"));
        // a part of a picture with no picture, or outside it, is refused
        assert!(args("--strip 4,0.5").err().unwrap().contains("--shot, --view or --shots"));
        assert!(args("--crop 200x100").err().unwrap().contains("--shot, --view or --shots"));
        assert!(args("--shot w.png --size 800x600 --crop 900,10,50,50").err().unwrap().contains("outside"));
        // a box is kept inside the picture, and the middle is the middle
        assert_eq!(Crop::At(700, 500, 400, 400).within(800, 600), (700, 500, 100, 100));
        assert_eq!(Crop::Middle(400, 200).within(800, 600), (200, 200, 400, 200));
        assert_eq!(Crop::Middle(2000, 2000).within(800, 600), (0, 0, 800, 600));
    }

    /// A note says how its island was made, and the command that makes it again: from a new game's
    /// command line as given, and read back from it the same.
    #[test]
    fn a_game_begun_says_how_and_begins_again_the_same() {
        let a = args("--new --seed 39 --landfall --island rain=1.5,woods=0.5 --to 1950").unwrap();
        let b = begun(&a, 39).unwrap();
        assert_eq!(b.words(), "from landfall, rain=1.5,woods=0.5, played to 1950");
        let again = b.command();
        assert!(again.starts_with("--new --seed 39 --landfall --island "), "{again}");
        // the command read as a command line begins the same game
        let a2 = args(&again).unwrap();
        assert_eq!(begun(&a2, 39), Some(b));
        // an island as it comes says so
        let plain = begun(&args("--new --seed 7").unwrap(), 7).unwrap();
        assert_eq!(plain.words(), "half settled, the land as it comes");
        assert_eq!(plain.command(), "--new --seed 7");
        // the island settled whole says so, and its command begins it again (20 December 2026)
        let whole = begun(&args("--new --seed 7 --settled").unwrap(), 7).unwrap();
        assert_eq!(whole.words(), "settled whole, the land as it comes");
        assert_eq!(begun(&args(&whole.command()).unwrap(), 7), Some(whole));
    }

    /// A town found by its name: whole first, then its start, then a part of it, in any case.
    #[test]
    fn a_town_is_found_by_its_name_or_the_start_of_it() {
        let towns: Vec<replay::Town> = ["Sandmere", "Sandford", "Kelside", "Upper Kelside"].iter().enumerate().map(|(i, n)| serde_json::from_value(serde_json::json!({"name": n, "node": i, "founded": 1700})).unwrap()).collect();
        assert_eq!(town_named(&towns, "sandford"), Some(1));
        assert_eq!(town_named(&towns, "Sand"), Some(0));
        assert_eq!(town_named(&towns, " KELSIDE "), Some(2));
        assert_eq!(town_named(&towns, "upper"), Some(3));
        assert_eq!(town_named(&towns, "side"), Some(2));
        assert_eq!(town_named(&towns, "Glenwick"), None);
        assert_eq!(town_named(&towns, ""), None);
        assert_eq!(args("--new --town Sandmere").unwrap().town.as_deref(), Some("Sandmere"));
        assert!(args("--town").is_err() && args("--town --new").is_err());
    }

    /// Two pictures compared as numbers: how many pixels changed, how much, and where.
    #[test]
    fn two_pictures_are_compared_as_numbers_and_say_where_they_changed() {
        let (w, h) = (8u32, 4u32);
        let a = [50u8, 60, 70, 255].repeat((w * h) as usize);
        let mut b = a.clone();
        // two pixels changed in the top right quarter, one by too little to be seen
        for (x, y, by) in [(6usize, 0usize, 40u8), (7, 1, 30), (0, 3, 4)] {
            b[(y * w as usize + x) * 4] += by;
        }
        let c = shots::changes(w, h, &a, &b);
        assert_eq!((c.pixels, c.any, c.seen, c.most, c.bounds), (32, 3, 2, 40, Some((6, 0, 7, 1))));
        // the grid is four by four parts of two pixels by one: the top right part is all changed
        assert_eq!((c.grid[0][3], c.grid[1][3], c.grid[3][0]), (0.5, 0.5, 0.0));
        assert!(c.said().starts_with("2 of 32 pixels changed enough to be seen"), "{}", c.said());
        assert!(shots::changes(w, h, &a, &a).said().ends_with("nothing to be seen changed"));
        // the option reads two pictures and, if a third name follows, where to draw the difference
        assert_eq!(args("--compare a.png b.png").unwrap().compare, Some(("a.png".into(), "b.png".into(), None)));
        assert_eq!(args("--compare a.png b.png d.png --size 800x600").unwrap().compare, Some(("a.png".into(), "b.png".into(), Some("d.png".into()))));
        assert!(args("--compare a.png").is_err());
    }

    /// Pictures written as a strip: each cut, four to a row, a white gap between them.
    #[test]
    fn a_strip_is_its_pictures_cut_and_laid_four_to_a_row() {
        let picture = |shade: u8| {
            let size = bevy::render::render_resource::Extent3d { width: 10, height: 8, depth_or_array_layers: 1 };
            Image::new(size, bevy::render::render_resource::TextureDimension::D2, [shade, shade, shade, 255].repeat(80), TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::all())
        };
        let dir = std::env::temp_dir().join(format!("isostate-strip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("strip.png").to_string_lossy().into_owned();
        let shades = [10u8, 60, 110, 160, 210];
        write_pictures(&path, &shades.map(picture), Some(Crop::At(2, 1, 6, 5)));
        let (w, h, px) = shots::load_rgba(std::path::Path::new(&path)).unwrap();
        let at = |x: usize, y: usize| &px[(y * w as usize + x) * 4..(y * w as usize + x) * 4 + 4];
        // five pictures 6 by 5: four across and one below, with gaps between
        assert_eq!((w as usize, h as usize), (4 * 6 + 3 * STRIP_GAP, 2 * 5 + STRIP_GAP));
        for (i, shade) in shades.iter().enumerate() {
            let (x, y) = ((i % 4) * (6 + STRIP_GAP), (i / 4) * (5 + STRIP_GAP));
            assert_eq!(at(x + 5, y + 4), [*shade, *shade, *shade, 255], "picture {i}");
        }
        assert_eq!(at(6, 0), [255, 255, 255, 255], "the gap");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_version_is_the_workspaces_with_its_commit() {
        // the release command (tools/release.py) reads the version from Cargo.toml and checks
        // that the program it built says the same, with the commit it was built from
        let line = version_line();
        assert!(line.starts_with(&format!("Isolated State {} (commit ", env!("CARGO_PKG_VERSION"))), "{line}");
        assert!(!note::COMMIT.is_empty() && line.contains(note::COMMIT), "{line}");
        assert_eq!(VERSION.split('.').count(), 3, "a version is three numbers: {VERSION}");
    }

    #[test]
    fn the_build_is_named_with_its_branch_unless_main_and_its_commit() {
        assert_eq!(build_line_of("0.2.0", "contrib/lexi", "4fc18fa123dd"), "Isolated State 0.2.0 \u{00b7} Lexi \u{00b7} 4fc18fa1");
        assert_eq!(build_line_of("0.2.0", "main", "4fc18fa123dd, with changes not committed"), "Isolated State 0.2.0 \u{00b7} 4fc18fa1");
        assert_eq!(build_line_of("0.2.0", "HEAD", "unknown"), "Isolated State 0.2.0");
        assert_eq!(build_line_of("0.2.0", "contrib/sam-jones", "abcdef0123"), "Isolated State 0.2.0 \u{00b7} Sam Jones \u{00b7} abcdef01");
        assert_eq!(build_line_of("0.2.0", "feature/roads", "abcdef0123"), "Isolated State 0.2.0 \u{00b7} feature/roads \u{00b7} abcdef01");
    }

    #[test]
    fn the_trees_stand_aside_for_a_map_view_whatever_the_season_does() {
        // the three meshes of each group of trees, as setup_world spawns them, and the two
        // things that bear on which of them show
        let mut app = App::new();
        app.insert_resource(SeasonClock { phase: 0.5, follows: false, coarse: false })
            .insert_resource(SeasonMats { terrain: Handle::default(), trees: Handle::default(), rivers: Handle::default(), built: [Handle::default(), Handle::default()], smoke: Handle::default(), forced: None })
            .insert_resource(overlay::MapOverlay::new(None, 0))
            .insert_resource(GroundDebug(false))
            .add_systems(Update, show_trees);
        for group in 0..LEAF_GROUPS {
            app.world_mut().spawn((Evergreen, Visibility::default()));
            app.world_mut().spawn((Leaves(group), Visibility::default()));
            app.world_mut().spawn((BareLimbs(group), Visibility::Hidden));
        }
        let showing = |app: &mut App| trees_showing(app.world_mut());
        let all = 3 * LEAF_GROUPS;
        // high summer on the plain map: what is evergreen and every group's leaves
        app.update();
        assert_eq!(showing(&mut app), (2 * LEAF_GROUPS, all));
        // a map view goes on: every mesh of the trees is hidden, the conifers and the bare limbs too
        app.world_mut().resource_mut::<overlay::MapOverlay>().show(overlay::M::RENT);
        app.update();
        assert_eq!(showing(&mut app), (0, all), "trees show under a map view");
        // the season moves on under the view, right round the year: they stay hidden (the
        // seasons used to put each group's leaves or limbs back as it turned)
        for step in 0..=48 {
            app.world_mut().resource_mut::<SeasonClock>().phase = (0.5 + step as f32 / 48.0).rem_euclid(1.0);
            app.update();
            assert_eq!(showing(&mut app), (0, all), "trees came back under a map view when the season reached {}", step as f32 / 48.0);
        }
        // a season held for a picture does not bring them back either
        app.world_mut().resource_mut::<SeasonMats>().forced = Some(0.0);
        app.update();
        assert_eq!(showing(&mut app), (0, all));
        // the plain map again, in the midwinter the picture holds: evergreens and bare limbs
        app.world_mut().resource_mut::<overlay::MapOverlay>().set(None);
        app.update();
        assert_eq!(showing(&mut app), (2 * LEAF_GROUPS, all));
        let mut leaves = app.world_mut().query::<(&Leaves, &Visibility)>();
        assert!(leaves.iter(app.world()).all(|(_, v)| *v == Visibility::Hidden), "no tree is in leaf at midwinter");
        // and `--ground-debug` shows the ground alone
        app.world_mut().resource_mut::<GroundDebug>().0 = true;
        app.update();
        assert_eq!(showing(&mut app), (0, all));
    }

    #[test]
    fn each_part_of_a_tree_shows_in_its_season() {
        for group in 0..LEAF_GROUPS {
            for i in 0..96 {
                let ph = i as f32 / 96.0;
                // one or the other of a group's leaves and limbs, never both and never neither
                assert_ne!(tree_part_shown(TreePart::Leaves(group), ph, false), tree_part_shown(TreePart::BareLimbs(group), ph, false));
                assert!(tree_part_shown(TreePart::Evergreen, ph, false));
                for part in [TreePart::Evergreen, TreePart::Leaves(group), TreePart::BareLimbs(group)] {
                    assert!(!tree_part_shown(part, ph, true));
                }
            }
            assert!(tree_part_shown(TreePart::Leaves(group), 0.5, false) && tree_part_shown(TreePart::BareLimbs(group), 0.0, false));
        }
    }

    #[test]
    fn a_town_older_than_the_run_is_dated_by_the_run_s_first_year() {
        // Ashby was founded in 1700; a run that begins in 1800 says so, and not 1750 (the town's
        // page says when it was founded: town_page.rs; the card's head is the town's name)
        let r = replay::tiny(1800);
        assert_eq!(describe(&r, &[], Pick::Town(0), 0), "Ashby");
        assert_eq!(town_page::founded(&r, 0), "before 1800");
        assert_eq!(town_page::founded(&replay::tiny(1750), 0), "before 1750");
    }

    #[test]
    fn a_forced_season_wins() {
        let c = SeasonClock { phase: 0.3, follows: false, coarse: false };
        assert_eq!(season_phase(&c, None), 0.3);
        assert_eq!(season_phase(&c, Some(0.0)), 0.0);
        assert_eq!(season_phase(&c, Some(1.25)), 0.25);
    }

    #[test]
    fn a_train_out_of_sight_runs_on_unplaced_and_is_placed_again_when_it_comes_into_view() {
        // a line 40 cells long along x, and the camera 5 cells over its 30th cell, looking down at it
        let paths = vec![trains::TrainPath::new(vec![Vec3::ZERO, Vec3::new(40.0, 0.0, 0.0)]).unwrap()];
        let joins = trains::joins(&paths);
        let cam = Transform::from_xyz(30.0, 5.0, 5.0).looking_at(Vec3::new(30.0, 0.0, 0.0), Vec3::Y);
        let proj = PerspectiveProjection { fov: 30f32.to_radians(), aspect_ratio: 1.7, near: 0.1, far: 1000.0, ..default() };
        let frustum = bevy::camera::CameraProjection::compute_frustum(&proj, &GlobalTransform::from(cam));
        let mut app = App::new();
        app.init_resource::<Time>();
        app.world_mut().spawn((MainCam, Camera::default(), Projection::Perspective(proj), cam, GlobalTransform::from(cam), frustum));
        // a train at the line's first cell, going along it at ten cells a second (a cell a frame)
        let consist = stock::consist(1, 1);
        let (_, length) = stock::spans(&consist);
        let trail = trains::Trail::behind(&paths, &joins, 0, 1.0, 1.0, length + 0.05);
        let (bodies, couplings) = stock::place(&consist, |d| trail.back(d));
        let w = app.world_mut();
        let bodies: Vec<Entity> = bodies.into_iter().map(|(at, rot)| w.spawn((Transform::from_translation(at).with_rotation(rot), Visibility::default(), TrainPart)).id()).collect();
        let couplings: Vec<Entity> = couplings.into_iter().map(|(at, rot, _)| w.spawn((Transform::from_translation(at).with_rotation(rot), Visibility::default(), TrainPart)).id()).collect();
        let engine = bodies[0];
        let train = w.spawn(Train { path: 0, s: 1.0, dir: 1.0, speed: 10.0, seed: 1, legs: 0, turn: false, wait: 0.0, consist, bodies, couplings, trail, shown: true }).id();
        app.insert_resource(Rails(paths, joins));
        app.add_systems(Update, move_trains);
        let frame = |app: &mut App| {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_millis(100));
            app.update();
        };
        let at_first = app.world().get::<Transform>(engine).unwrap().translation;
        // out of sight: it runs on, hidden, and its engine stays where it was put
        for _ in 0..5 {
            frame(&mut app);
        }
        let t = app.world().get::<Train>(train).unwrap();
        assert!(!t.shown && (t.s - 6.0).abs() < 1e-3, "{} {}", t.shown, t.s);
        assert_eq!(*app.world().get::<Visibility>(engine).unwrap(), Visibility::Hidden);
        assert_eq!(app.world().get::<Transform>(engine).unwrap().translation, at_first);
        // come into view (its nose at the 30th cell): shown, and its engine just behind its nose
        for _ in 0..24 {
            frame(&mut app);
        }
        let t = app.world().get::<Train>(train).unwrap();
        let nose = t.trail.back(0.0);
        assert!(t.shown && (nose.x - 30.0).abs() < 1e-3, "{} {nose}", t.shown);
        assert_eq!(*app.world().get::<Visibility>(engine).unwrap(), Visibility::Inherited);
        let drawn = app.world().get::<Transform>(engine).unwrap().translation;
        assert!(drawn.distance(nose) < length, "the engine is drawn at {drawn}, the nose at {nose}");
    }
}
