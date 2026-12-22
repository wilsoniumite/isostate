//! A scripted run, for checking what a still cannot show: keys, clicks and
//! timing. `--script "key:Space;wait:2;print"` runs the game with no window,
//! plays the steps in order as a player's presses and clicks, prints what the
//! clock, the cards and the order panel did, and stops. It takes its own
//! pictures (`shot:PATH`). Nobody is at a scripted game, so it is not kept and
//! writes over no saved game: `--save FILE` keeps it in a file, and `--keep`
//! in the island's autosave, which is for checks of the saving itself and
//! wants `ISOSTATE_SAVES` to name the folder. Where `ISOSTATE_SAVES` names a
//! folder a script goes on with the autosave it finds there, as a player's
//! start would, and shows the card for it. Where it names none, the run
//! writes nothing in the player's own folder and reads nothing there: its
//! files and any planet it must make go to the folder for temporary files,
//! and it says so (saves.rs, `aside`).
//!
//! Steps, separated by semicolons:
//!
//!     key:NAME        press a key for one frame (Space, Left, Right, Up, Down,
//!                     PageUp, PageDown, Escape, Tab, a letter or a digit;
//!                     Shift+M with Shift held; Ctrl+Z with Control,
//!                     Ctrl+Shift+Z with both; Home, End and Delete too)
//!     hold:NAME       press a key and keep it down, until release:NAME lets it
//!                     go (hold:w walks the view; hold:o, the ground painted the
//!                     old way: old_ground.rs; key:tab puts the interface out of
//!                     sight and back, bare.rs)
//!     click:LABEL     click the button that says LABEL (the smallest thing on
//!                     screen holding that text; a card open over it stops the click)
//!     wait:SECONDS    let the game run
//!     frames:N        let N frames pass
//!     settle          wait until nothing is being worked out (the renderer's
//!                     shaders too), no order is out,
//!                     the scenery shows the year on the clock and the camera
//!                     has come to rest where it was sent; it stops the run
//!                     after two minutes in which no month or year came, and
//!                     at once if the welcome card holds a run on (a script
//!                     that cannot go on says what stands in its way)
//!     sample:SECONDS  let the game run and count, frame by frame, where the
//!                     clock stood, how far the season moved and how long the
//!                     frames' work took (those a month or a year came in apart)
//!     run:SECONDS     the same, keeping the years going: a clock that a card
//!                     stopped is started again
//!     until:PART      let the game run until the clock is this far through a
//!                     year (until:0.95 is just before the year turns)
//!     goto:YEAR       the clock to January of YEAR: at or behind the present
//!                     as dragging the knob there does; ahead of it, in a
//!                     game, a run on to that January (settle waits for it)
//!     long            list every text on screen of more than twelve words,
//!                     outside tooltips, the news, help and the cards that
//!                     open and close a game (docs/designs/screens.md: a term
//!                     and a number on a panel, sentences in tooltips)
//!     print[:NOTE]    print the clock and its date, the game and how it was
//!                     begun (as a note says it), the cards (the opening card
//!                     in its own words), the edits that wait for the year's
//!                     turn, what scenery is on screen and
//!                     what putting it there cost, the side panel's title and
//!                     text, every text of the note about what was clicked,
//!                     and in a sandbox how wide the tray is laid out
//!     scenery[:NOTE]  build the year on the clock afresh and say whether what
//!                     is on screen is that; stops the run if it is not
//!     tab:NAME        open a side panel (markets, news, towns, none; a game's
//!                     hand and rules)
//!     pick:X,Z        click the map at this spot (pick.rs says what that picks);
//!                     pick:town:NAME and pick:works:NAME pick a town or a
//!                     standing works by the start of its name, pick:pit:KIND
//!                     the first pit at work of stone, clay, iron or coal
//!                     (pick:pit:coal:3 the third), and fly the camera to it
//!                     (pick:town:@largest the town with the most people)
//!     hover:X,Z       rest the pointer on this spot of the map, which lights
//!                     what is under it (cursor.rs); hover:none gives it back
//!                     to the mouse. print says what it rests on and what
//!                     asking cost
//!     tip:WORDS       rest the pointer on the piece of the interface that
//!                     shows WORDS (a row of a firm's card by its label, a
//!                     link by its words), the one in the topmost tooltip
//!                     first; let the game run with wait: for the tooltip to
//!                     open and lock (tips.rs). tip:middle is a middle click
//!                     where it rests, tip:none gives the pointer back to the
//!                     mouse. print lists the tooltips open and what the
//!                     test under the pointer cost
//!     look:X,Z,DIST   point the camera
//!     scroll:PIXELS   scroll the side panel down this far
//!     card:PIXELS     scroll the card of what was clicked down this far (a
//!                     town's ideas stand under its rows)
//!     shot:PATH       save a picture (cut to --crop, where it is given), and go
//!                     on once it is on the disk
//!     time:SECONDS    hold the water still at this moment of its clock, as
//!                     --time does (terrain.rs `WaterClock`); time:off lets it
//!                     follow the game's clock again
//!     go:NAME         at the showcase, put the camera on the thing NAME names,
//!                     as --go does (showcase/find.rs); so one run takes a
//!                     picture of each of many things:
//!                     go:a flat beach;time:0.7;frames:8;shot:beach.png;go:the L-bend;shot:bend.png
//!     rule:NAME=WORD  in a sandbox, press the chip WORD on the Rules tab's row
//!                     NAME (rule:money.growth=None), opening the tab and the
//!                     rule first if it must: many rows share None and Double
//!     takeback        press the tray's Take back the last edit (take_back.rs),
//!                     or say why there is none; settle waits for the answer
//!                     and for the island to be forgotten. `back` is the same
//!     type:TEXT       type TEXT as the keyboard would, letter by letter, into
//!                     the note's line (key:N opens it, key:Enter keeps the
//!                     note, key:Escape drops it, key:Backspace takes a letter
//!                     back: note.rs); settle waits for the note's picture
//!     card:GROUP      open a goods group or a good by name, or card:back or card:close;
//!                     card:good:NAME the good alone where a group has its name (grain)
//!     point:NAME      on a goods card, hover over a row or a method by label
//!     point:NAME      in a sandbox's Making panel (town_flow.rs), rest the
//!                     pointer on the box whose name starts so, or on the
//!                     ribbon GOOD>BOX (point:coal>households); point:none
//!                     gives the pointer back to the mouse; point:town:NAME
//!                     picks the town by its name and opens its making;
//!                     point:menu:NAME opens the hand's menu of a box
//!                     (TOWN-FLOW-HAND), point:menu:none shuts it
//!     ideas:WHAT      the panel of the island's ideas (ideas_plate.rs):
//!                     ideas:open, ideas:shut, ideas:fold:GROUP and
//!                     ideas:unfold:GROUP (or all), ideas:show:NAME (its row
//!                     scrolled into view), ideas:point:NAME (point:none), and
//!                     ideas:drag:NAME@YEAR, the idea's mark dropped on YEAR;
//!                     click: then presses what the drop offers
//!     stroke:X,Z,...  in a sandbox with the Ground tool in hand, draw the
//!                     brush through these spots on the map (x,z pairs), a
//!                     square a frame as a hand drags it, and let it go at
//!                     the last (ground.rs); it says what the frames' work
//!                     was meanwhile, as `sample` does
//!
//! and for the one window (program.rs), with no clock:
//!
//!     menu            leave the game for the start page, as its Start page
//!                     button does, and wait until the page is up and the
//!                     game's save is written
//!     again           begin the game again, with the command line it was
//!                     begun with, and wait until it is on screen and settled
//!     begin:WORDS     begin the game these words would begin on the command
//!                     line (begin:--new --seed 12); settle waits for it
//!     film            after begin:, wait in the Loading until the planet's
//!                     film is on screen behind it (loading.rs)
//!     memory[:NOTE]   say how much memory the program holds and has taken
//!     rounds:N        menu, again and memory, N times over; the memory taken
//!                     after the last round must be within a tenth of what it
//!                     was after the second, or the run stops with 1
//!
//! and for the map views and the Markets panel:
//!
//!     chip:NAME       click a ready stack on the map's column: rent, areas,
//!                     reach, price, made, wages, growth, residents, deposits,
//!                     traffic, workers, market, methods, density, made_km2,
//!                     made_head, trade, works, routes, migration, owners, cost,
//!                     gap, income, makers, costs, good, or plain (and pill, the
//!                     same) for the Plain map button
//!     base:WORD       the base under the stack's rows: diorama, faded or paper
//!     pin             pin the trail's place on the graph over the timeline
//!                     (graph.rs), as its Pin button does; up to four
//!     area:X0,Z0,X1,Z1  draw an area on the map between two corners, as
//!                     Shift and a drag does; area:none clears it
//!     layer:ROW       turn a row of the stack on or off: colour, contours,
//!                     borders, flows, works, towns or labels
//!     search:WORDS    type WORDS in the column's search (search.rs), which
//!                     lists its answers in place of the stacks; search:enter
//!                     takes the first, as Enter does
//!     good:next       the next good, or kind of ground, on the map, as G
//!     good:back       and Shift and G
//!     range:year      the legend's chip for how the colours' ends are taken:
//!     range:30        this year, thirty years gliding, the whole run
//!     range:all
//!     scale:even      the legend's Scale chip, on the four views by ratio
//!     scale:ratio     (rent, residents, made, traffic): Even or By ratio
//!     trend:10        the legend's Trend chip: off, 5, 10 or 30 years; map
//!                     then adds the span, the ends and the movers
//!     since:YEAR      hold the year a change is counted since, as Shift and
//!     since:off       a click on the timeline does; the Colour row shows its
//!                     change since then
//!     unit:own        the change in the measure's own unit, or (unit:rate)
//!     unit:rate       in per cent a year: the legend's In chips
//!     tradecheck:GOOD@YEAR  print how a good's arcs add up against the books
//!     routecheck:YEAR  print how the trade laid on the kept paths meets the traffic record
//!     swipe:YEAR      compare the Colour row with YEAR across the swipe (swipe.rs), as the
//!     swipe:off       legend's Compare chip does with a year held; swipeat:SHARE stands the
//!     swipeat:SHARE   line that share of the window's width from its left
//!     sheet           open the sheet of years (sheet.rs), timed from now; sheet:off shuts
//!     sheet:off       it, and sheet:time prints how long its maps took to lay
//!     sheet:time
//!     mark:TERM       press the map mark of a panel's row by its term
//!     mark:shift:TERM (mark:Town on a town's page, mark:Rent on a square's,
//!                     mark:Prices on a good's card); with shift: into Contours
//!     span:Y0,Y1      a span of years on the graph's strip, as a drag along
//!     span:none       it chooses one
//!     playspan:RATE   play the span at RATE years a second, round and round,
//!     playspan:stop   on paper; stop it, and the year's scenery comes
//!     mover:N         click a town among the movers on the legend card:
//!                     0 to 2 rising fastest, 3 to 5 falling; it says which
//!                     town, and map then says where the camera points
//!     row:GOOD       click a good's row in the Markets panel (row:coal), or a
//!                     goods group's (row:iron_steel) or a section's (row:metals)
//!     half:island     click a chip of the Markets panel: the island's charts,
//!     half:goods      the goods, or the island's work and owners (print on
//!     half:work       that half gives its figures, a line for each fifty
//!                     years and one for the year on the clock)
//!     map[:NOTE]      let the panels catch up, then print in one line what
//!                     the map and the Markets panel show
//!     rows[:NOTE]     let the panels catch up, then print how many of the goods
//!                     list's rows are on screen and, against the last rows,
//!                     how many moved, came and went, and whether the panel
//!                     kept its height: a list that holds still while a run
//!                     goes on says 0 moved
//!     find:WORDS      type WORDS in the goods list's search; find:enter opens
//!                     the first good found, as Enter does; find: alone empties it
//!     by:kind         lay the goods list out by the key's sections, or by
//!     by:chain        the steps of making between a good and the land
//!     index:NAME      press a chip of the list's index: a section's or a
//!                     step's name, or all
//!     findgood        press the good's name in the map's column, which opens
//!                     its card over the goods list
//!     part:WORD       tick or untick one of the good's three questions on the
//!                     map's column: makers (who makes it), trade (where it
//!                     goes) or costs (what it costs); chip:good puts all three
//!                     on, as a good found by the column's search does
//!
//! The lines it prints start with "script:" and go to standard output.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::ui::{FocusPolicy, ScrollPosition, UiSystems};

use crate::game::Game;
use crate::live::Live;
use crate::overlay::{MapOverlay, StackChip};
use crate::ui::{self, GoodRow, MarketsChip, MarketsShow, UiState};
use crate::program::Program;
use crate::{world, Data, MainCam, Orbit, Picked, Timeline};

#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// the key, and whether Shift is held with it
    Key(KeyCode, bool),
    /// the key with Control held (key:Ctrl+Z), and whether Shift is held too (key:Ctrl+Shift+Z)
    Ctrl(KeyCode, bool),
    Click(String),
    Wait(f32),
    Frames(u32),
    Settle,
    /// seconds, and whether to keep the clock going
    Sample(f32, bool),
    /// how far through a year the clock must be
    Until(f32),
    /// the clock to January of this year
    Goto(i32),
    Print(String),
    /// every text on screen of more than twelve words, outside tooltips, news and help
    Long,
    Scenery(String),
    Tab(Option<ui::Tab>),
    Pick(PickAt),
    /// the pointer rests on this spot of the map (cursor.rs), or goes back to the mouse
    Hover(Option<(f32, f32)>),
    Look(f32, f32, f32),
    /// the water held at a moment of its clock, or following the game's
    Time(Option<f32>),
    /// the season held at a phase of the year (0 midwinter, 0.5 midsummer)
    Season(f32),
    /// at the showcase, the camera on a thing by its name
    Go(String),
    Scroll(f32),
    /// scroll the card of what was clicked down this far
    Card(f32),
    /// the view follows the train, animal, boat or cart nearest its middle, as a click on it does
    /// (follow.rs; Lexi 153)
    Follow(crate::follow::Kind),
    Shot(String),
    /// the interface left undrawn, or drawn again (`--bare`, bare.rs)
    Bare(bool),
    /// a key pressed and kept down, or let go
    Hold(KeyCode, bool),
    /// a chip of the legend card: an overlay, or none for Plain map and the pill
    Chip(String),
    /// words typed in the map's search, or None for Enter, which takes its first answer
    Search(Option<String>),
    /// the base under the stack's rows
    Base(crate::overlay::Base),
    /// the trail's place pinned on the graph
    Pin,
    /// an area drawn on the map between two corners, or cleared
    Area(Option<(f32, f32, f32, f32)>),
    /// a row of the stack turned on or off
    StackRow(crate::overlay::Row),
    /// the legend's step through the goods: 1 on, -1 back
    Good(i32),
    /// the legend's chip for how the colours' ends are taken
    Range(crate::ranges::Range),
    /// the legend's Scale chip: true for Even, false for By ratio
    Scale(bool),
    /// the legend's Trend chip: off, or its years
    Trend(Option<crate::overlay::trend::Span>),
    /// the year a change is counted since (a calendar year), as Shift and a click on the
    /// timeline holds it, or let go
    Since(Option<i32>),
    /// the change in the measure's own unit, or in per cent a year
    Unit(bool),
    /// a span of years on the graph's strip, as a drag along it chooses one, or let go
    SpanOf(Option<(i32, i32)>),
    /// the span played at so many years a second, or stopped
    SpanPlay(Option<f32>),
    /// press the map mark of a panel's row by its term (with Shift, into the Contours row)
    Mark(String, bool),
    /// print how a good's arcs in a year add up against each town's books
    TradeCheck(String, i32),
    RouteCheck(i32),
    /// the year compared across the swipe, or none; and where the line stands
    Swipe(Option<i32>),
    SwipeAt(f32),
    /// the sheet of years opened (timed), shut, or its time printed
    Sheet(Option<bool>),
    /// a town among the movers on the legend card, by its place among them
    /// (0 to 2 rising, 3 to 5 falling)
    Mover(usize),
    /// a good's row in the Markets panel, by name
    Row(String),
    Half(MarketsShow),
    Map(String),
    /// the goods list's rows where they stand on screen, set against the last `rows` (goods_list.rs)
    Rows(String),
    /// words typed in the goods list's search, or None for Enter
    Find(Option<String>),
    /// the goods list by the key or by the chain
    By(crate::goods_list::By),
    /// a chip of the goods list's index, by its words ("all" for none)
    Index(String),
    /// the good's button on the map's legend, which opens the goods list to find one
    FindGood,
    /// one of a good's three questions on the map's column, by its place in `GOOD_ASKS`
    Part(usize),
    /// the Rules tab's chip: a name and the word on its chip
    Rule(String, String),
    /// take the last edit by hand back
    Back,
    /// MAKING: the Making panel's pointer, on a box or a ribbon by name (town_flow.rs)
    Point(String),
    GoodsCard(String),
    /// IDEAS-PLATE: a step for the panel of the island's ideas (ideas_plate.rs)
    Ideas(String),
    /// GROUND-BRUSH: the brush drawn through these spots on the map (ground.rs)
    Stroke(Vec<(f32, f32)>),
    /// letters typed as the keyboard gives them, into the note's line (note.rs)
    Type(String),
    /// the pointer rests on a piece of the interface by its words, or none, or a middle click (tips.rs)
    Tip(String),
    /// to the start page, and back into the game, and the memory said (program.rs)
    Menu,
    Again,
    Begin(Vec<String>),
    Film,
    Memory(String),
    Rounds(u32),
}

/// What a `pick` step clicks: a spot on the map, or a town or works by its name (pick.rs).
#[derive(Clone, Debug, PartialEq)]
enum PickAt {
    Spot(f32, f32),
    Named(String),
}

/// Frames a `map` step lets pass, so that a panel rebuilt after a press is there to be read.
const CATCH_UP: u32 = 8;

/// What a `sample` step counted.
#[derive(Default)]
struct Tally {
    frames: u32,
    /// frames with the clock running
    playing: u32,
    /// of those, frames in which the simulation stood at a year's turn, so an
    /// order given then would be carried out at once
    can_act: u32,
    /// frames with a month or a year's end being worked out
    stepping: u32,
    /// of those, frames in which the clock stood still waiting for it
    waited: u32,
    last_t: f32,
    /// where the clock stood when the counting began
    t0: f32,
    /// how far round the year the season went, forwards and backwards
    season_fwd: f32,
    season_back: f32,
    last_phase: Option<f32>,
    /// the biggest move of the season between two frames
    season_jump: f32,
    dates: Vec<String>,
    k0: usize,
    /// how long the main world's work took in each frame, in milliseconds, with
    /// what came in during it: a year from the simulation, a year's scenery, a month
    work: Vec<(f32, bool, bool, bool, bool)>,
    /// how long the extract after each of those frames took, in milliseconds: the main
    /// world held still while the renderer takes what changed
    extract: Vec<f32>,
    /// the years worked out, the scenery's year and the months that had come
    /// when the last frame was counted
    last_filled: usize,
    last_built: Option<usize>,
    last_months: u64,
    /// the step of the season the last frame drew (the ground, the trees and the sun are touched when it changes)
    last_season: i32,
    /// start the clock again once a card that stopped it has gone
    resume: bool,
    /// how long the clock stood, by the wall's clock, and when the counting began by it
    stands: crate::clock::Stands,
    real0: f64,
}

#[derive(Resource)]
pub struct Script {
    steps: Vec<Step>,
    at: usize,
    /// the step in hand has started and is waiting
    begun: bool,
    until: f32,
    frames: u32,
    /// the keys held this frame, to be let go of in the next
    keys: Vec<KeyCode>,
    clicked: Option<Entity>,
    tally: Tally,
    image: Handle<Image>,
    /// frames left before stopping, once the steps are done
    closing: Option<u32>,
    /// the part of each picture kept (`--crop`)
    crop: Option<crate::Crop>,
    /// whether the picture in hand is on the disk (`shot`)
    written: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// where the camera stood and the way it looked in the frame before (`settle`)
    eye_was: Option<(Vec3, Vec3)>,
    /// the rounds to the menu and back: how far through each (`rounds`), and the memory taken after each
    round: Round,
    /// the goods list's rows as the last `rows` found them: each row's name and its top on screen,
    /// and the panels' heights
    rows: Option<(Vec<(String, f32)>, Vec<f32>)>,    /// the year and month worked out when `settle` last saw one come (its two minutes run from then)
    worked: Option<(usize, usize)>,
}

/// Where a round to the menu and back has got (`menu`, `again`, `rounds`).
#[derive(Default)]
struct Round {
    /// rounds done, and rounds asked for
    done: u32,
    of: u32,
    stage: Stage,
    /// frames in this stage: the only clock the rounds keep (a stage that never ends stops the run)
    frames: u32,
    /// the memory taken after each round, bytes
    taken: Vec<u64>,
    /// the game's command line, for `again`
    args: Vec<String>,
    /// frames since the program was where the stage asked for
    at_there: u32,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    #[default]
    Idle,
    /// asked for the menu, waiting for it
    ToMenu,
    /// asked for the game, waiting for it to be on screen and settled
    ToGame,
}

/// The most frames a round's stage may take before the run stops: many times what any machine
/// needs for a game to be made and settled, and so a hang, not a slow machine.
const ROUND_FRAMES: u32 = 60_000;

/// How far the camera may move from one frame to the next and still be at rest (`settle`), as a
/// share of its distance from the middle of the view, and how far it may turn, in radians: a
/// tenth of a pixel or so at 750 pixels high. After a camera's move the view's height eases to
/// the ground about the middle (`view_level`) and the eye's least tilt is let go of (`next_floor`),
/// over some frames.
const EYE_STILL: f32 = 1e-4;

/// How many frames a picture is waited for, at the most, before the script goes on (`shot`): it is
/// on the disk two or three frames after the frame it was taken of, which is the frame the step
/// began in, whatever the steps after it do.
const SHOT_WAIT: u32 = 8;

/// How long `settle` waits, on the wall's clock, with nothing worked out (no month and no year
/// come) before it stops the run: two minutes, many times the slowest year seen (15 s, a
/// landfall region in the 1960s, 21 December 2026), so that only a game that hangs is stopped.
const SETTLE_GIVE_UP: f32 = 120.0;

fn key_code(name: &str) -> Option<KeyCode> {
    let n = name.to_ascii_lowercase();
    Some(match n.as_str() {
        "space" => KeyCode::Space,
        "left" => KeyCode::ArrowLeft,
        "right" => KeyCode::ArrowRight,
        "up" => KeyCode::ArrowUp,
        "down" => KeyCode::ArrowDown,
        "pageup" => KeyCode::PageUp,
        "pagedown" => KeyCode::PageDown,
        "escape" | "esc" => KeyCode::Escape,
        "tab" => KeyCode::Tab,
        "period" => KeyCode::Period,
        "comma" => KeyCode::Comma,
        "1" => KeyCode::Digit1,
        "2" => KeyCode::Digit2,
        "3" => KeyCode::Digit3,
        "4" => KeyCode::Digit4,
        "5" => KeyCode::Digit5,
        "6" => KeyCode::Digit6,
        "7" => KeyCode::Digit7,
        "8" => KeyCode::Digit8,
        "9" => KeyCode::Digit9,
        "a" => KeyCode::KeyA,
        "c" => KeyCode::KeyC,
        "d" => KeyCode::KeyD,
        "e" => KeyCode::KeyE,
        "f" => KeyCode::KeyF,
        "g" => KeyCode::KeyG,
        "h" => KeyCode::KeyH,
        "m" => KeyCode::KeyM,
        "n" => KeyCode::KeyN,
        "o" => KeyCode::KeyO,
        "enter" | "return" => KeyCode::Enter,
        "backspace" => KeyCode::Backspace,
        "q" => KeyCode::KeyQ,
        "r" => KeyCode::KeyR,
        "s" => KeyCode::KeyS,
        "t" => KeyCode::KeyT,
        "w" => KeyCode::KeyW,
        "x" => KeyCode::KeyX,
        "y" => KeyCode::KeyY,
        "z" => KeyCode::KeyZ,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "delete" | "del" => KeyCode::Delete,
        _ => return None,
    })
}

fn parse(s: &str) -> Result<Vec<Step>, String> {
    let mut steps = Vec::new();
    for part in s.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let (word, arg) = part.split_once(':').unwrap_or((part, ""));
        let num = |what: &str| arg.parse::<f32>().map_err(|_| format!("{part}: {what} must be a number"));
        let nums = || arg.split(',').map(|v| v.trim().parse::<f32>()).collect::<Result<Vec<f32>, _>>().map_err(|_| format!("{part}: numbers separated by commas"));
        steps.push(match word {
            "key" if arg.len() > 5 && arg[..5].eq_ignore_ascii_case("ctrl+") => {
                let rest = &arg[5..];
                let (shift, name) = if rest.len() > 6 && rest[..6].eq_ignore_ascii_case("shift+") { (true, &rest[6..]) } else { (false, rest) };
                Step::Ctrl(key_code(name).ok_or_else(|| format!("{part}: no key called {name}"))?, shift)
            }
            "key" => {
                let (shift, name) = match arg.split_once('+') {
                    Some((with, name)) if with.eq_ignore_ascii_case("shift") => (true, name),
                    _ => (false, arg),
                };
                Step::Key(key_code(name).ok_or_else(|| format!("{part}: no key called {name}"))?, shift)
            }
            "hold" | "release" => Step::Hold(key_code(arg).ok_or_else(|| format!("{part}: no key called {arg}"))?, word == "hold"),
            "click" if !arg.is_empty() => Step::Click(arg.to_string()),
            "wait" => Step::Wait(num("the seconds")?),
            "frames" => Step::Frames(num("the frames")? as u32),
            "settle" => Step::Settle,
            "takeback" | "back" => Step::Back,
            "sample" => Step::Sample(num("the seconds")?, false),
            "run" => Step::Sample(num("the seconds")?, true),
            "until" => match num("how far through the year")? {
                part if (0.0..1.0).contains(&part) => Step::Until(part),
                _ => return Err(format!("{part}: a part of a year runs from 0 to just under 1")),
            },
            "goto" => Step::Goto(arg.trim().parse::<i32>().map_err(|_| format!("{part}: goto takes a year, as goto:1800"))?),
            "print" => Step::Print(arg.to_string()),
            "long" => Step::Long,
            "scenery" => Step::Scenery(arg.to_string()),
            // a panel that is none of these is refused, and not taken for closing the panel
            "tab" if ui::Tab::parse(arg).is_some() || arg.eq_ignore_ascii_case("none") => Step::Tab(ui::Tab::parse(arg)),
            "tab" => return Err(format!("{part}: the panels are markets, news, towns, hand, rules and none")),
            "pick" if arg.starts_with("town:") || arg.starts_with("works:") || arg.starts_with("pit:") =>Step::Pick(PickAt::Named(arg.to_string())),
            "pick" => match nums()?.as_slice() {
                [x, z] => Step::Pick(PickAt::Spot(*x, *z)),
                _ => return Err(format!("{part}: pick takes x,z, town:NAME or works:NAME")),
            },
            "hover" if arg.eq_ignore_ascii_case("none") => Step::Hover(None),
            "hover" => match nums()?.as_slice() {
                [x, z] => Step::Hover(Some((*x, *z))),
                _ => return Err(format!("{part}: hover takes x,z or none")),
            },
            "look" => match nums()?.as_slice() {
                [x, z, d] => Step::Look(*x, *z, *d),
                _ => return Err(format!("{part}: look takes x,z,distance")),
            },
            "time" if arg.trim().eq_ignore_ascii_case("off") => Step::Time(None),
            "time" => match arg.trim().parse::<f32>() {
                Ok(t) if t.is_finite() && t >= 0.0 => Step::Time(Some(t)),
                _ => return Err(format!("{part}: time takes the seconds of the water's clock, nought or more, or off")),
            },
            "season" => match arg.trim().parse::<f32>() {
                Ok(s) if (0.0..=1.0).contains(&s) => Step::Season(s),
                _ => return Err(format!("{part}: season takes a phase of the year from 0 to 1: 0 midwinter, 0.25 spring, 0.5 midsummer, 0.75 autumn")),
            },
            "go" if !arg.trim().is_empty() => Step::Go(arg.trim().to_string()),
            "go" => return Err(format!("{part}: go takes the name of a thing at the showcase, as go:a flat beach")),
            "scroll" => Step::Scroll(num("the pixels")?),
            "card" if arg.parse::<f32>().is_ok() => Step::Card(num("the pixels")?),
            "follow" => match crate::follow::Kind::called(arg.trim()) {
                Some(what) => Step::Follow(what),
                None => return Err(format!("{part}: follow takes train, animal, boat or cart")),
            },
            "shot" if !arg.is_empty() => Step::Shot(arg.to_string()),
            "bare" => match crate::bare::word(arg) {
                Some(on) => Step::Bare(on),
                None => return Err(format!("{part}: bare takes on (the island alone, nothing of the interface drawn) or off")),
            },
            "chip" if arg.eq_ignore_ascii_case("pill") || crate::overlay::is_word(arg) && !arg.contains(':') && !arg.contains('+') => Step::Chip(arg.to_ascii_lowercase()),
            "chip" => return Err(format!("{part}: the chips are rent, areas, reach, price, made, wages, growth, residents, deposits, traffic, workers, market, methods, density, made_km2, made_head, trade, works, routes, migration, owners, cost, gap, income, plain and pill")),
            "search" if arg.eq_ignore_ascii_case("enter") => Step::Search(None),
            "search" => Step::Search(Some(arg.to_string())),
            "base" => Step::Base(match arg {
                "diorama" => crate::overlay::Base::Diorama,
                "faded" => crate::overlay::Base::Faded,
                "paper" => crate::overlay::Base::Paper,
                _ => return Err(format!("{part}: the base is diorama, faded or paper")),
            }),
            "pin" => Step::Pin,
            "area" if arg.eq_ignore_ascii_case("none") => Step::Area(None),
            "area" => match nums()?.as_slice() {
                [x0, z0, x1, z1] => Step::Area(Some((*x0, *z0, *x1, *z1))),
                _ => return Err(format!("{part}: area takes x0,z0,x1,z1 or none")),
            },
            "layer" => Step::StackRow(match crate::overlay::Row::ALL.into_iter().find(|&r| crate::overlay::row_word(r).eq_ignore_ascii_case(arg)) {
                Some(r) => r,
                None => return Err(format!("{part}: the rows are colour, contours, borders, flows, towns and labels")),
            }),
            "range" => Step::Range(crate::ranges::Range::parse(arg).ok_or_else(|| format!("{part}: range:year, range:30 or range:all"))?),
            "scale" => match arg.to_ascii_lowercase().as_str() {
                "even" => Step::Scale(true),
                "ratio" => Step::Scale(false),
                _ => return Err(format!("{part}: scale:even or scale:ratio")),
            },
            "trend" if arg.eq_ignore_ascii_case("off") => Step::Trend(None),
            "trend" => Step::Trend(Some(crate::overlay::trend::Span::parse(arg).ok_or_else(|| format!("{part}: trend:off, trend:5, trend:10 or trend:30"))?)),
            "since" if arg.eq_ignore_ascii_case("off") => Step::Since(None),
            "since" => Step::Since(Some(num("the year")? as i32)),
            "unit" => match arg.to_ascii_lowercase().as_str() {
                "own" => Step::Unit(true),
                "rate" => Step::Unit(false),
                _ => return Err(format!("{part}: unit:own or unit:rate")),
            },
            "span" if arg.eq_ignore_ascii_case("none") => Step::SpanOf(None),
            "span" => match nums()?.as_slice() {
                [a, b] if a < b => Step::SpanOf(Some((*a as i32, *b as i32))),
                _ => return Err(format!("{part}: span takes the first and last years, span:1750,1900, or none")),
            },
            "tradecheck" => match arg.split_once('@').and_then(|(g, y)| Some((g.to_string(), y.parse().ok()?))) {
                Some((g, y)) => Step::TradeCheck(g, y),
                None => return Err(format!("{part}: tradecheck:GOOD@YEAR, as tradecheck:coal@1850")),
            },
            "routecheck" => Step::RouteCheck(num("a year")? as i32),
            "swipe" if arg.eq_ignore_ascii_case("off") => Step::Swipe(None),
            "swipe" => Step::Swipe(Some(num("a year")? as i32)),
            "swipeat" => Step::SwipeAt(num("a share of the window's width")? as f32),
            "sheet" if arg.is_empty() => Step::Sheet(Some(true)),
            "sheet" if arg.eq_ignore_ascii_case("off") => Step::Sheet(Some(false)),
            "sheet" if arg.eq_ignore_ascii_case("time") => Step::Sheet(None),
            "sheet" => return Err(format!("{part}: sheet, sheet:off or sheet:time")),
            "mark" => match arg.strip_prefix("shift:") {
                Some(t) => Step::Mark(t.to_string(), true),
                None => Step::Mark(arg.to_string(), false),
            },
            "playspan" if arg.eq_ignore_ascii_case("stop") => Step::SpanPlay(None),
            "playspan" => Step::SpanPlay(Some(num("years a second")?)),
            "mover" => match num("the mover's place")? {
                i if (0.0..6.0).contains(&i) => Step::Mover(i as usize),
                _ => return Err(format!("{part}: mover:0 to mover:2 are the towns rising fastest, mover:3 to mover:5 those falling fastest")),
            },
            "good" => match arg.to_ascii_lowercase().as_str() {
                "next" => Step::Good(1),
                "back" => Step::Good(-1),
                _ => return Err(format!("{part}: good:next or good:back")),
            },
            "row" if !arg.is_empty() => Step::Row(arg.to_string()),
            "half" => match arg.to_ascii_lowercase().as_str() {
                "island" => Step::Half(MarketsShow::Island),
                "goods" => Step::Half(MarketsShow::Prices),
                "work" => Step::Half(MarketsShow::Work),
                _ => return Err(format!("{part}: half:island, half:goods or half:work")),
            },
            "map" => Step::Map(arg.to_string()),
            "rows" => Step::Rows(arg.to_string()),
            "find" if arg.eq_ignore_ascii_case("enter") => Step::Find(None),
            "find" => Step::Find(Some(arg.to_string())),
            "by" => match arg.to_ascii_lowercase().as_str() {
                "kind" => Step::By(crate::goods_list::By::Kind),
                "chain" => Step::By(crate::goods_list::By::Chain),
                _ => return Err(format!("{part}: by:kind or by:chain")),
            },
            "index" if !arg.is_empty() => Step::Index(arg.to_string()),
            "findgood" => Step::FindGood,
            "part" => Step::Part(match crate::overlay::GOOD_ASKS.iter().position(|a| a.0.eq_ignore_ascii_case(arg)) {
                Some(i) => i,
                None => return Err(format!("{part}: the parts of a good are makers, trade and costs")),
            }),
            // GROUND-BRUSH: the brush drawn from spot to spot (ground.rs)
            "stroke" => match nums()?.as_slice() {
                v if !v.is_empty() && v.len() % 2 == 0 => Step::Stroke(v.chunks(2).map(|p| (p[0], p[1])).collect()),
                _ => return Err(format!("{part}: stroke takes x,z pairs, as stroke:40.5,30.5,44.5,31.5")),
            },
            // One step either way on a goods card.
            "card" if !arg.is_empty() => Step::GoodsCard(arg.to_string()),
            "point" if !arg.is_empty() => Step::Point(arg.to_string()),
            "tip" if !arg.is_empty() => Step::Tip(arg.to_string()),
            // IDEAS-PLATE: the panel of the island's ideas (ideas_plate.rs)
            "ideas" if !arg.is_empty() => Step::Ideas(arg.to_string()),
            // (the text as written, spaces at either end and all, but for the step's own trimming)
            "type" if !arg.is_empty() => Step::Type(arg.to_string()),
            "rule" => match arg.split_once('=').map(|(n, w)| (n.trim(), w.trim())) {
                Some((name, word)) if !name.is_empty() && !word.is_empty() => Step::Rule(name.to_string(), word.to_string()),
                _ => return Err(format!("{part}: rule takes a name and a chip's word, as rule:money.growth=None")),
            },
            "menu" => Step::Menu,
            "again" => Step::Again,
            "begin" if !arg.trim().is_empty() => Step::Begin(arg.split_whitespace().map(String::from).collect()),
            "film" => Step::Film,
            "memory" => Step::Memory(arg.to_string()),
            "rounds" => match arg.trim().parse::<u32>() {
                Ok(n) if n >= 3 => Step::Rounds(n),
                _ => return Err(format!("{part}: rounds takes how many, three or more, as rounds:10")),
            },
            _ => return Err(format!("{part}: not a step (see the top of script.rs)")),
        });
    }
    if steps.is_empty() {
        return Err("the script has no steps".into());
    }
    Ok(steps)
}

/// What is wrong with a script, if anything: said with the options, before an island is made.
pub fn check(script: &str) -> Result<(), String> {
    parse(script).map(|_| ())
}

/// Add the scripted run to the app, or say what is wrong with the script.
pub fn add(app: &mut App, script: &str, size: (u32, u32), crop: Option<crate::Crop>) -> Result<(), String> {
    let steps = parse(script)?;
    // a script that checks what is on screen has each year's build take its meshes' fingerprints
    if steps.iter().any(|s| matches!(s, Step::Scenery(_))) {
        crate::PRINT_YEAR_MESHES.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render.add_systems(bevy::render::Render, render_held.in_set(bevy::render::RenderSystems::Cleanup));
    }
    app.insert_resource(Script { steps, at: 0, begun: false, until: 0.0, frames: 0, keys: Vec::new(), clicked: None, tally: Tally::default(), image: Handle::default(), closing: None, crop, written: Default::default(), eye_was: None, round: Round::default(), rows: None, worked: None })
        .add_systems(PostStartup, move |mut images: ResMut<Assets<Image>>, mut sc: ResMut<Script>| {
            // with no window, the camera draws into a picture the shot step can save
            let mut img = Image::new_target_texture(size.0, size.1, TextureFormat::Rgba8UnormSrgb, None);
            img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
            sc.image = images.add(img);
        })
        // (each camera the page, the Loading and the game make draws into it, as each is made)
        .add_systems(Update, |mut commands: Commands, sc: Res<Script>, cams: Query<Entity, Added<MainCam>>| {
            for cam in &cams {
                commands.entity(cam).insert(RenderTarget::Image(sc.image.clone().into()));
            }
        })
        // after the interface has read the (absent) pointer and keyboard, so a press made here lasts the frame
        .add_systems(PreUpdate, run.after(UiSystems::Focus).after(bevy::input::InputSystems).before(crate::note::keys).before(crate::tips::escape).before(crate::bare::toggle));
    // (what the frames cost is the frame recorder's to say, which a scripted run keeps on
    // as a meter: frames.rs, `last_work`)
    Ok(())
}

fn plain(s: &str) -> String {
    s.replace('\u{00d7}', "x").trim().to_lowercase()
}

/// Every text under an entity, in order.
fn texts(world: &World, e: Entity, out: &mut Vec<String>) {
    if let Some(t) = world.get::<Text>(e) {
        out.push(t.0.clone());
    }
    // a text's spans: a firm's card is made of them (tips.rs, `spawn_pieces`)
    if let Some(t) = world.get::<TextSpan>(e) {
        out.push(t.0.clone());
    }
    if let Some(ch) = world.get::<Children>(e) {
        for c in ch.iter() {
            texts(world, c, out);
        }
    }
}

fn root_z(world: &World, mut e: Entity) -> i32 {
    while let Some(p) = world.get::<ChildOf>(e) {
        e = p.parent();
    }
    world.get::<GlobalZIndex>(e).map_or(0, |z| z.0)
}

/// More words than this in one text is a sentence, which belongs in a tooltip (`Step::Long`).
const LONG_WORDS: usize = 12;

/// Every text shown of more than `LONG_WORDS` words, outside tooltips, the news (its page, the
/// Edit page's list of what the hand did, and the toasts), the help, What's new and the backlog, and the cards over the whole screen (the
/// welcome, the start page): what a panel says in sentences.
fn long_texts(world: &mut World) -> Vec<String> {
    // the news, and the Edit page's list of what the hand did, which is the island's news of the hand
    let news = matches!(world.resource::<UiState>().tab, Some(ui::Tab::News) | Some(ui::Tab::Hand));
    // a text's words are its own and its spans' (a line drawn in pieces of ink, as `ui::money_line` draws one)
    let mut q = world.query::<(Entity, &Text, Option<&Children>)>();
    let spans: Vec<(Entity, String, Vec<Entity>)> = q.iter(world).map(|(e, t, c)| (e, t.0.clone(), c.map_or(Vec::new(), |c| c.iter().collect()))).collect();
    let all: Vec<(Entity, String)> = spans
        .into_iter()
        .map(|(e, mut t, kids)| {
            for k in kids {
                if let Some(sp) = world.get::<TextSpan>(k) {
                    t.push_str(&sp.0);
                }
            }
            (e, t)
        })
        .collect();
    let mut out = Vec::new();
    for (e, t) in all {
        if t.split_whitespace().count() <= LONG_WORDS {
            continue;
        }
        let mut at = Some(e);
        let mut keep = true;
        // the layer of the card it is on, said with it so that it can be found
        let mut layer = None;
        while let Some(a) = at {
            if layer.is_none() {
                layer = world.get::<GlobalZIndex>(a).map(|z| z.0);
            }
            let skip = !shown(world, a)
                || world.get::<crate::tips::TipCard>(a).is_some()
                || world.get::<ui::HelpCard>(a).is_some()
                || world.get::<crate::ToastBox>(a).is_some()
                || (news && world.get::<ui::PanelBody>(a).is_some())
                || world.get::<GlobalZIndex>(a).is_some_and(|z| z.0 >= 20);
            if skip {
                keep = false;
                break;
            }
            at = world.get::<ChildOf>(a).map(|c| c.parent());
        }
        if keep {
            out.push(match layer {
                Some(z) => format!("[layer {z}] {t}"),
                None => t,
            });
        }
    }
    out
}

/// Whether a piece of the interface is on screen: it and every piece it stands in are displayed
/// and visible. (`Display::None` on a panel hides what is in it without touching their
/// `InheritedVisibility`, so each piece above is looked at: on 21 December 2026 a click on a
/// town's page pressed the hidden Edit page's chip of the same words.)
fn shown(world: &World, e: Entity) -> bool {
    let mut at = Some(e);
    while let Some(e) = at {
        if world.get::<InheritedVisibility>(e).is_some_and(|v| !v.get()) || world.get::<Node>(e).is_some_and(|n| n.display == Display::None) {
            return false;
        }
        at = world.get::<ChildOf>(e).map(|c| c.parent());
    }
    true
}

/// The layer of the topmost card that covers the whole screen and takes the
/// pointer, as the welcome and the decisions do: nothing under it can be clicked.
fn cover_z(world: &mut World) -> i32 {
    let mut q = world.query::<(Entity, &Node, &FocusPolicy, &GlobalZIndex)>();
    let zero = Val::Px(0.0);
    q.iter(world)
        .filter(|(e, n, f, _)| **f == FocusPolicy::Block && n.left == zero && n.right == zero && n.top == zero && n.bottom == zero && shown(world, *e))
        .map(|(_, _, _, z)| z.0)
        .max()
        .unwrap_or(i32::MIN)
}

/// The smallest clickable thing on screen that holds this text.
fn find_button(world: &mut World, label: &str) -> Result<Entity, String> {
    let want = plain(label);
    let mut q = world.query_filtered::<Entity, With<Interaction>>();
    let all: Vec<Entity> = q.iter(world).collect();
    let mut best: Option<(usize, Entity)> = None;
    for e in all {
        if !shown(world, e) {
            continue;
        }
        let mut t = Vec::new();
        texts(world, e, &mut t);
        if t.iter().any(|s| plain(s) == want) && best.is_none_or(|b| t.len() < b.0) {
            best = Some((t.len(), e));
        }
    }
    let Some((_, e)) = best else { return Err(format!("nothing on screen says \"{label}\"")) };
    if root_z(world, e) < cover_z(world) {
        return Err(format!("\"{label}\" is under an open card and cannot be clicked"));
    }
    Ok(e)
}

fn press(world: &mut World, sc: &mut Script, e: Entity) {
    if let Some(mut i) = world.get_mut::<Interaction>(e) {
        *i = Interaction::Pressed;
        sc.clicked = Some(e);
    }
}

fn clock_year(world: &World) -> (usize, usize) {
    let (tl, data) = (world.resource::<Timeline>(), world.resource::<Data>());
    ((tl.t.floor() as usize).min(data.r.ny - 1), data.latest())
}

/// The season drawn, of the region's own year, as `season:` takes it (region_year.rs).
fn season(world: &World) -> f32 {
    let forced = world.get_resource::<crate::SeasonMats>().and_then(|m| m.forced);
    let date = crate::season_phase(world.resource::<crate::SeasonClock>(), forced);
    world.get_resource::<Data>().map_or(date, |d| crate::region_year::of(&d.r).season_of(date))
}

fn date_text(world: &mut World) -> String {
    let mut q = world.query_filtered::<&Text, With<ui::DateText>>();
    q.iter(world).next().map(|t| t.0.clone()).unwrap_or_default()
}

fn stepping(world: &World) -> bool {
    world.get_resource::<Live>().is_some_and(|l| l.stepping())
}

/// The line under the date.
fn note_text(world: &mut World) -> String {
    let mut q = world.query_filtered::<&Text, With<ui::StepNote>>();
    q.iter(world).next().map(|t| t.0.clone()).unwrap_or_default()
}

fn print_state(world: &mut World, note: &str) {
    let date = date_text(world);
    let under = note_text(world);
    let (k, latest) = clock_year(world);
    let (tl, data) = (world.resource::<Timeline>(), world.resource::<Data>());
    let y0 = data.r.y0;
    let d = crate::clock::date(y0, tl.t);
    // the speed asked, and where the simulation holds the clock back the pace reached, as the
    // line under the date says it (21 December 2026: "Fastest (two years a second)" where a
    // year took 90 s)
    let reached = crate::clock::speed_at(tl.speed).filter(|s| tl.playing && !under.is_empty() && under != s.pace && under.contains("second"));
    let speed = match (crate::clock::speed_at(tl.speed), reached) {
        (Some(s), Some(_)) => format!("{} (asked {}, reached {under})", s.name, s.pace),
        (Some(s), None) => format!("{} ({})", s.name, s.pace),
        (None, _) => format!("{} years a second", tl.speed),
    };
    let clock = format!("clock {:.3} ({} {}, {:.0}% through; the map is of {}), {} at {}", tl.t, crate::clock::MONTHS[d.month], d.year, d.part * 100.0, y0 + k as i32, if tl.playing { "playing" } else { "paused" }, speed);
    let live = world.get_resource::<Live>();
    let sim = format!(
        "newest year {}, {} of the next year's months worked out{}",
        y0 + latest as i32,
        live.map_or(0, |l| l.months),
        match live {
            Some(l) if l.turning() => ", the year's end on its way",
            Some(l) if l.stepping() => ", a month on its way",
            _ => "",
        }
    );
    let cards = world.resource::<Game>().summary();
    let ph = season(world);
    println!("script: {}{}; {}; date \"{}\"; season {:.3}", if note.is_empty() { String::new() } else { format!("[{note}] ") }, clock, sim, date, ph);
    println!("script:   {cards}");
    // the game in a line, as a note says it: its planet and how it was begun (the half start's
    // old country among its settings, where it is not England's)
    if let Some(about) = world.get_resource::<crate::note::About>() {
        println!("script:   the game: {}; begun {}", about.island, about.settings);
    }
    if let Some(line) = world.get_resource::<crate::note::NoteLine>() {
        println!("script:   the note's line: {}{}", line.said(), line.last.as_ref().map(|p| format!("; the last note kept: {}", p.display())).unwrap_or_default());
    }
    // what waits for the year's turn, as the Hand tab lists it
    if let Some(l) = live {
        let lines: Vec<String> = l.standing.waiting.iter().map(|o| crate::live::order_words(o, &data.r)).collect();
        println!(
            "script:   under the date: \"{under}\"; waiting for the year's turn: {}; pegs on {} squares",
            if lines.is_empty() { "nothing".to_string() } else { lines.join(" | ") },
            l.standing.pegs.len()
        );
    }
    println!("script:   {}", crate::scenery_line(world));
    // the opening card in its own words: what a game gone on with is told of its save
    let mut q = world.query_filtered::<Entity, With<crate::game::Welcome>>();
    let card: Vec<Entity> = q.iter(world).collect();
    let mut says = Vec::new();
    for e in card {
        texts(world, e, &mut says);
    }
    if !says.is_empty() {
        println!("script:   the welcome card says: {}", says.join(" | "));
    }
    // the side panel: how many rows, how far scrolled, and its last few lines
    let mut q = world.query_filtered::<(Entity, &ScrollPosition, &ComputedNode), With<ui::PanelBody>>();
    let body: Vec<(Entity, f32, f32)> = q.iter(world).map(|(e, s, c)| (e, s.0.y, ((c.content_size().y - c.size().y) * c.inverse_scale_factor).max(0.0))).collect();
    if let (Some(tab), Some(&(e, y, max))) = (world.resource::<UiState>().tab, body.first()) {
        let rows = world.get::<Children>(e).map_or(0, |c| c.len());
        let mut t = Vec::new();
        texts(world, e, &mut t);
        let tail: Vec<String> = t.iter().rev().take(3).rev().map(|s| s.chars().take(60).collect()).collect();
        println!("script:   {tab:?} panel: {rows} rows, scrolled {y:.0} of {max:.0}; first line \"{}\"; ends \"{}\"", t.first().cloned().unwrap_or_default(), tail.join(" | "));
        // and what it says, so that a log can be read where a picture would otherwise be needed
        let mut q = world.query_filtered::<&Text, With<ui::PanelTitle>>();
        let title = q.iter(world).next().map(|t| t.0.clone()).unwrap_or_default();
        println!("script:   the panel says: {title}: {}", said_in_one_line(&t, PANEL_SAID));
        // the Work half's figures, from the very vectors its charts draw
        if tab == ui::Tab::Markets && world.resource::<UiState>().markets == MarketsShow::Work {
            for line in crate::work_charts::said(&world.resource::<Data>().r, k) {
                println!("script:   {line}");
            }
            // and the reckoning of pay by class, at the game's dials
            let dials = crate::work_charts::Dials::default();
            for line in crate::work_charts::said_pay(&world.resource::<Data>().r, k, dials) {
                println!("script:   {line}");
            }
        }
        // the island half's people by age (docs/rules/people.md), as its chart draws them
        if tab == ui::Tab::Markets && world.resource::<UiState>().markets == MarketsShow::Island {
            // the wage card, the region's and its largest town's (wage_card.rs)
            let r = &world.resource::<Data>().r;
            println!("script:   {}", crate::wage_card::said(r, k, None));
            if let Some(t) = crate::wage_card::largest(r, k) {
                println!("script:   {}", crate::wage_card::said(r, k, Some(t)));
            }
            if let Some(line) = crate::ages_chart::said(&world.resource::<Data>().r, k) {
                println!("script:   {line}");
            }
            // and who works by age (docs/rules/hands.md)
            if let Some(line) = crate::ages_chart::said_work(&world.resource::<Data>().r, k) {
                println!("script:   {line}");
            }
            // and the state's purse (docs/rules/state.md), as its chart draws it
            if let Some(line) = crate::purse_chart::said(&world.resource::<Data>().r, k) {
                println!("script:   {line}");
            }
        }
    }
    // the note about what was clicked, every text of it, while it shows
    let mut q = world.query_filtered::<Entity, With<crate::InspectPanel>>();
    let cards: Vec<Entity> = q.iter(world).filter(|&e| world.get::<InheritedVisibility>(e).is_some_and(|v| v.get())).collect();
    let mut note = Vec::new();
    for e in cards {
        texts(world, e, &mut note);
    }
    if note.iter().any(|s| !s.trim().is_empty()) {
        println!("script:   the inspector says: {}", said_in_one_line(&note, usize::MAX));
    }
    // the tooltips open, and what the test under the pointer cost (tips.rs)
    if let Some(tips) = world.get_resource::<crate::tips::Tips>() {
        let now = world.resource::<Time<Real>>().elapsed_secs();
        for line in tips.said(now) {
            println!("script:   tooltip {line}");
        }
        println!("script:   the tooltips' test under the pointer: {}", tips.cost_said());
    }
    // what the pointer rests on, and what asking cost (cursor.rs)
    if let Some(p) = world.get_resource::<crate::cursor::ScriptPointer>().and_then(|p| p.0) {
        let over = world.get_resource::<crate::cursor::Hovered>().and_then(|h| h.0);
        let made = world.get_resource::<crate::pick::Pits>().map_or(0.0, |p| p.took_ms);
        println!("script:   the pointer rests at {:.2},{:.2}, over {:?}; {}; the year's pits and works were listed for it in {made:.1} ms off the main thread", p.0, p.1, over, world.resource::<crate::cursor::HoverCost>().said());
    }
    // the carts on the year's roads, and how many went on from the year before (carts.rs)
    if let Some(roads) = world.get_resource::<crate::carts::Roads>() {
        println!("script:   {}", roads.said());
    }
    // the boats off the harbours, and how many sailed on from the year before (boats.rs)
    if let Some(boats) = world.get_resource::<crate::boats::BoatsOut>() {
        println!("script:   {}", boats.said());
    }
    // the hand's ticks on the timeline
    if world.contains_resource::<crate::sandbox::Sandbox>() {
        let ticks = crate::ui::hand_ticks(world);
        println!("script:   the timeline has {ticks} tick{} of the hand", if ticks == 1 { "" } else { "s" });
        if world.resource::<UiState>().tab == Some(ui::Tab::Rules) {
            if let Some(line) = crate::rulebook::said(world) {
                println!("script:   {line}");
            }
        }
        if world.resource::<UiState>().tab == Some(ui::Tab::Laws) {
            for line in crate::laws_tab::said(world) {
                println!("script:   {line}");
            }
        }
        // the island's money from the record, each December of the last dozen years and the
        // newest month there is, so that a rule of money set by hand can be read in a log
        let r = &world.resource::<Data>().r;
        let newest = (0..r.series_len).rev().find(|&t| crate::replay::month(r, "money", t).is_some());
        if let Some(t) = newest {
            let decembers: Vec<String> = (t.saturating_sub(12 * 12)..=t)
                .filter(|m| m % 12 == 11 || *m == t)
                .filter_map(|m| crate::replay::month(r, "money", m).map(|v| format!("{} {} {:.6e}", &crate::clock::MONTHS[m % 12][..3], r.y0 + (m / 12) as i32, v)))
                .collect();
            println!("script:   the island's money (the record's series): {}", decembers.join(", "));
        }
    }
}

/// How much of the side panel's text `print` gives, in characters.
const PANEL_SAID: usize = 600;

/// Texts joined by " | " on one line (a text's own line breaks become " / "),
/// the empty ones left out, cut at `most` characters with an ellipsis.
fn said_in_one_line(texts: &[String], most: usize) -> String {
    let joined = texts.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).map(|s| s.replace('\n', " / ")).collect::<Vec<_>>().join(" | ");
    if joined.chars().count() > most {
        format!("{}\u{2026}", joined.chars().take(most).collect::<String>())
    } else {
        joined
    }
}

/// The `rule:NAME=WORD` step: the chip to press, None while the tab, the rules
/// or the rule's numbers are still to come (the tab and the rule are opened
/// here when they must be), or why nothing will be pressed.
fn rule_chip(world: &mut World, name: &str, word: &str) -> Result<Option<Entity>, String> {
    if !world.contains_resource::<crate::sandbox::Sandbox>() {
        return Err("the Rules tab is a sandbox's".to_string());
    }
    // a law's chips are on the Laws tab, the rest on the Rules tab
    let tab = if isostate_core::rulebook::LAWS.iter().any(|l| l.0 == name) { ui::Tab::Laws } else { ui::Tab::Rules };
    if world.resource::<UiState>().tab != Some(tab) {
        world.resource_mut::<UiState>().tab = Some(tab);
        return Ok(None);
    }
    let known = world.resource::<crate::rulebook::Known>();
    if known.entries().is_empty() {
        return Ok(None);
    }
    let Some(e) = known.entry(name) else { return Err(format!("there is no rule called {name}")) };
    let Some(o) = e.offers.iter().find(|o| o.word.eq_ignore_ascii_case(word)) else {
        let words: Vec<&str> = e.offers.iter().map(|o| o.word.as_str()).collect();
        return Err(if words.is_empty() { format!("{name} offers nothing{}", e.fixed.as_ref().map_or(String::new(), |f| format!(": {f}"))) } else { format!("{name} offers {}", words.join(", ")) });
    };
    if crate::rulebook::same(&o.value, &e.value) {
        return Err(format!("{name} is at {} already", o.word));
    }
    if let Some(why) = &o.refused {
        return Err(format!("not drawn, since an edit would be refused: {why}"));
    }
    let (rule, open) = (e.rule.clone(), known.open().map(str::to_string));
    match find_marked::<crate::rulebook::RuleChip>(world, &format!("rule:{name}={word}"), |c| c.name == name && c.word.eq_ignore_ascii_case(word)) {
        Ok(chip) => Ok(Some(chip)),
        Err(_) => {
            // its rule is not open: open it, and the chip comes when the tab is drawn again
            if open.as_deref() != Some(rule.as_str()) {
                world.resource_mut::<crate::rulebook::Known>().open_rule(&rule);
                world.resource_mut::<UiState>().dirty += 1;
            }
            Ok(None)
        }
    }
}

/// What the map and the Markets panel show, in one line.
fn print_map(world: &World, note: &str) {
    let (ov, ui, data) = (world.resource::<MapOverlay>(), world.resource::<UiState>(), world.resource::<Data>());
    let good = |i: usize| data.r.header.goods.get(i).map_or("?", |g| g.name.as_str());
    let map = match (ov.on(), ov.ready()) {
        (false, _) => "plain".to_string(),
        (true, Some(i)) => crate::overlay::READY[i].word.to_string(),
        (true, None) => format!("own:{}", ov.stack.layers().map(|(_, m)| m.word()).collect::<Vec<_>>().join("+")),
    };
    let half = match ui.markets {
        MarketsShow::Island => "island",
        MarketsShow::Prices => "goods",
        MarketsShow::Work => "work",
    };
    let panel = ui.tab.map_or("none".to_string(), |t| format!("{t:?}").to_lowercase());
    // a view that colours by a number adds its range, its ends and its round figures
    let k = (world.resource::<Timeline>().t.floor() as usize).min(data.r.ny - 1);
    let range = if ov.stack.main().is_some_and(|k| k.scaled()) { format!(" {}", ov.range_said(&data.r, k)) } else { String::new() };
    let o = world.resource::<Orbit>();
    println!(
        "script: {}map: {map:<6} price of: {:<9} panel: {panel:<8} markets half: {half:<6} open good: {}{range} camera: {:.1},{:.1} at {:.1}",
        if note.is_empty() { String::new() } else { format!("[{note}] ") },
        good(ov.good),
        ui.good.map_or("none", good),
        o.target.x,
        o.target.z,
        o.dist
    );
    // and the graph on the timeline, while a view is on
    if ov.on() {
        let g = world.resource::<crate::graph::Graph>();
        // each line's name, and its figure in the newest year it has one
        let m = ov.stack.main();
        let lines: Vec<String> = g
            .drawn
            .iter()
            .map(|l| {
                let last = m.and_then(|m| crate::graph::series(&data.r, m, ov.which(m), &l.place, data.r.filled.min(data.r.ny)).into_iter().rev().find(|v| v.is_finite()));
                format!("{} {}", l.place.name(&data.r), last.map_or("none".to_string(), |v| format!("{v:.4}")))
            })
            .collect();
        println!("script: graph: {} lines ({}), painted {} times, the last in {:.1} ms and the longest in {:.1} ms, {} pins", lines.len(), lines.join(", "), g.painted, g.paint_ms.0, g.paint_ms.1, g.pins.len());
    }
}

/// The goods list's rows on screen, each by what it is ("good coal", "group 3") and its top in
/// logical pixels, in the list's order.
fn goods_rows(world: &mut World) -> Vec<(String, f32)> {
    let mut out = Vec::new();
    let mut q = world.query::<(Entity, &bevy::ui::UiGlobalTransform, &bevy::ui::ComputedNode, Option<&GoodRow>, Option<&crate::goods_list::GroupRow>, Option<&crate::goods_list::SectionRow>, Option<&crate::goods_list::StepRow>)>();
    let book = &world.resource::<Data>().r.goods;
    let found: Vec<(Entity, String, f32)> = q
        .iter(world)
        .filter_map(|(e, gt, node, good, group, section, step)| {
            let name = match (good, group, section, step) {
                (Some(g), ..) => format!("good {}", book.names.get(g.0).map_or("?", |n| n.as_str())),
                (_, Some(g), ..) => format!("group {}", book.key.groups.get(g.0).map_or("?", |x| x.name.as_str())),
                (_, _, Some(s), _) => format!("section {}", book.key.sections.get(s.0).map_or("?", |x| x.name.as_str())),
                (_, _, _, Some(s)) => format!("step {}", s.0),
                _ => return None,
            };
            let top = (gt.translation.y - node.size.y / 2.0) * node.inverse_scale_factor;
            Some((e, name, top))
        })
        .collect();
    for (e, name, top) in found {
        if shown(world, e) {
            out.push((name, top));
        }
    }
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out
}

/// The heights of the side panel's body and of the good's card, in logical pixels, where shown.
fn panel_heights(world: &mut World) -> Vec<f32> {
    let mut q = world.query_filtered::<(Entity, &bevy::ui::ComputedNode), With<ui::PanelBody>>();
    let all: Vec<(Entity, f32)> = q.iter(world).map(|(e, n)| (e, n.size.y * n.inverse_scale_factor)).collect();
    all.into_iter().filter(|(e, _)| shown(world, *e)).map(|(_, h)| h).collect()
}

/// The rows now against the last: how many there are, how many moved and by how much at most,
/// how many came and went, and whether the panel kept its height.
fn rows_said(was: Option<&(Vec<(String, f32)>, Vec<f32>)>, now: &[(String, f32)], heights: &[f32]) -> String {
    let mut s = format!("{} rows on screen", now.len());
    let Some((before, h0)) = was else { return s };
    let mut moved = Vec::new();
    for (name, top) in now {
        if let Some((_, t0)) = before.iter().find(|(n, _)| n == name) {
            if (top - t0).abs() > 0.5 {
                moved.push((name.clone(), top - t0));
            }
        }
    }
    let new: Vec<&str> = now.iter().filter(|(n, _)| !before.iter().any(|(b, _)| b == n)).map(|(n, _)| n.as_str()).collect();
    let gone: Vec<&str> = before.iter().filter(|(n, _)| !now.iter().any(|(b, _)| b == n)).map(|(n, _)| n.as_str()).collect();
    let most = moved.iter().map(|m| m.1.abs()).fold(0.0f32, f32::max);
    s.push_str(&format!("; since the last: {} moved (by {most:.0} px at most), {} new, {} gone", moved.len(), new.len(), gone.len()));
    if !moved.is_empty() {
        s.push_str(&format!(" [moved: {}]", moved.iter().take(6).map(|m| format!("{} {:+.0}", m.0, m.1)).collect::<Vec<_>>().join(", ")));
    }
    if !new.is_empty() {
        s.push_str(&format!(" [new: {}]", new.iter().take(6).copied().collect::<Vec<_>>().join(", ")));
    }
    if !gone.is_empty() {
        s.push_str(&format!(" [gone: {}]", gone.iter().take(6).copied().collect::<Vec<_>>().join(", ")));
    }
    let same = h0.len() == heights.len() && h0.iter().zip(heights).all(|(a, b)| (a - b).abs() <= 0.5);
    s.push_str(&if same { "; the panel kept its height".to_string() } else { format!("; the panel's height went from {h0:.0?} to {heights:.0?}") });
    s
}

/// The thing of one kind that the pointer could reach, chosen by `want`: on
/// screen, and not under an open card.
fn find_marked<C: Component>(world: &mut World, what: &str, want: impl Fn(&C) -> bool) -> Result<Entity, String> {
    let e = visible_mark::<C>(world, want);
    pressable(world, what, e)
}

fn visible_mark<C: Component>(world: &mut World, want: impl Fn(&C) -> bool) -> Option<Entity> {
    let mut q = world.query::<(Entity, &C)>();
    q.iter(world).find_map(|(e, c)| (want(c) && shown(world, e)).then_some(e))
}

/// A good and its group can have the same name. When the group is
/// closed only its own row can be clicked, likewise a closed section.
fn market_row(world: &mut World, name: &str, good: Option<usize>, group: Option<usize>, section: Option<usize>) -> Result<Entity, String> {
    let e = good.and_then(|i| visible_mark::<GoodRow>(world, |g| g.0 == i))
        .or_else(|| group.and_then(|i| visible_mark::<crate::goods_list::GroupRow>(world, |g| g.0 == i)))
        .or_else(|| section.and_then(|i| visible_mark::<crate::goods_list::SectionRow>(world, |s| s.0 == i)));
    pressable(world, &format!("row:{name}"), e)
}

fn pressable(world: &mut World, what: &str, e: Option<Entity>) -> Result<Entity, String> {
    let Some(e) = e else { return Err(format!("{what}: nothing to press")) };
    if root_z(world, e) < cover_z(world) {
        return Err(format!("{what} is under an open card and cannot be clicked"));
    }
    Ok(e)
}

fn sample(world: &mut World, t: &mut Tally) {
    let (k, latest) = clock_year(world);
    // the frame before this one: how long its work took, and whether a year or its scenery came in during it
    let (filled, built, months) = (world.resource::<Data>().r.filled, world.resource::<Timeline>().built, world.resource::<UiState>().months);
    let now_t = world.resource::<Timeline>().t;
    let season_step = (season(world) * 192.0).floor() as i32;
    if t.frames == 0 {
        t.k0 = k;
        t.t0 = now_t;
    } else {
        // from the frame recorder, the one measure of a frame there is: the main world's
        // schedules, from the start of `First` to the end of `Last` (the work a hitch would
        // show in), and the extract that follows them
        let work = crate::frames::last_work(world);
        let (ms, parts) = work.as_ref().map_or((0.0, [0.0; 3]), |w| (w.ms, w.parts));
        t.extract.push(work.map_or(0.0, |w| w.extract_ms));
        t.work.push((ms, filled != t.last_filled, built != t.last_built && built.is_some(), months != t.last_months, season_step != t.last_season));
        // a frame long enough to see is told as it happens: where the clock stood, what came in, and where the time went
        if ms > 100.0 {
            println!(
                "script:   a frame's work took {ms:.0} ms with the clock at {now_t:.3}: {:.0} ms before the game's systems, {:.0} ms in them, {:.0} ms after (laying out the interface, transforms, what is in view); a year came: {}, scenery went up: {}, a month came: {}",
                parts[0],
                parts[1],
                parts[2],
                filled != t.last_filled,
                built != t.last_built && built.is_some(),
                months != t.last_months
            );
        }
    }
    if t.frames > 0 && filled != t.last_filled {
        if let Some(live) = world.get_resource::<Live>() {
            println!("script:   a year came: its months took, in seconds, December's with the year's end: {}", live.work.said());
        }
    }
    (t.last_filled, t.last_built, t.last_months, t.last_season) = (filled, built, months, season_step);
    t.frames += 1;
    let step = stepping(world);
    let real = world.resource::<Time<Real>>().elapsed_secs_f64();
    if t.frames == 1 {
        t.real0 = real;
    }
    if world.resource::<Timeline>().playing {
        t.stands.feed(real, now_t);
        t.playing += 1;
        t.stepping += step as u32;
        t.waited += (step && t.frames > 1 && now_t == t.last_t) as u32;
        t.can_act += (k >= latest && world.get_resource::<Live>().is_some_and(|l| l.at_turn())) as u32;
    }
    t.last_t = now_t;
    let ph = season(world);
    if let Some(last) = t.last_phase {
        // the short way round
        let d = (ph - last + 0.5).rem_euclid(1.0) - 0.5;
        if d >= 0.0 { t.season_fwd += d } else { t.season_back -= d }
        t.season_jump = t.season_jump.max(d.abs());
    }
    t.last_phase = Some(ph);
    let date = date_text(world);
    if t.dates.last() != Some(&date) {
        t.dates.push(date);
    }
}

/// For a `run` step: start the clock again once a card that stopped it has
/// gone. True if something was pressed this frame.
fn keep_playing(world: &mut World, sc: &mut Script) -> bool {
    let busy = world.resource::<Game>().busy;
    if sc.tally.resume && !busy {
        sc.tally.resume = false;
        if !world.resource::<Timeline>().playing {
            world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Space);
            sc.keys.push(KeyCode::Space);
            return true;
        }
    }
    false
}

fn print_tally(world: &World, t: &Tally, secs: f32) {
    let (k, _) = clock_year(world);
    let pc = |n: u32| 100.0 * n as f32 / t.playing.max(1) as f32;
    println!(
        "script: sampled {secs} s, {} frames, {} years' turns, {:.1} months on the clock; the clock ran in {} frames: in {:.0}% of them the simulation stood at a year's turn (an order would be carried out at once), in {:.0}% a month or the year's end was being worked out, in {:.1}% the clock stood waiting for it",
        t.frames,
        k.saturating_sub(t.k0),
        (world.resource::<Timeline>().t - t.t0) * 12.0,
        t.playing,
        pc(t.can_act),
        pc(t.stepping),
        pc(t.waited)
    );
    println!(
        "script:   the season went {:.2} of a year forwards and {:.2} back, {:.3} at most between two frames; the date read {} different things: {}",
        t.season_fwd,
        t.season_back,
        t.season_jump,
        t.dates.len(),
        t.dates.iter().take(14).cloned().collect::<Vec<_>>().join(", ") + if t.dates.len() > 14 { ", \u{2026}" } else { "" }
    );
    // the clock's stands: the most real time over a tenth of a month (`clock::Stands`)
    let (real, went) = (world.resource::<Time<Real>>().elapsed_secs_f64() - t.real0, world.resource::<Timeline>().t - t.t0);
    let y0 = world.resource::<Data>().r.y0;
    println!(
        "script:   the clock went {went:.2} years in {real:.1} s of real time; its longest stand was {:.2} s, in {}; by year: {}",
        t.stands.longest.0,
        crate::clock::month_year(crate::clock::date(y0, t.stands.longest.1)),
        t.stands.by_year.iter().map(|(k, s)| format!("{} {s:.2}", y0 + *k as i32 + 1)).collect::<Vec<_>>().join(", ")
    );
    print_work(t);
}

/// The middle, the 99th in a hundred and the longest of some frame times, in milliseconds.
fn spread(ms: &mut [f32]) -> Option<(f32, f32, f32)> {
    if ms.is_empty() {
        return None;
    }
    ms.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f32| ms[((ms.len() - 1) as f32 * q).round() as usize];
    Some((at(0.5), at(0.99), ms[ms.len() - 1]))
}

/// What a `sample` step says of the frames' work: of them all, and of those a
/// month or a year arrived in or a year's scenery went up in, which are the
/// ones that can hitch.
fn print_work(t: &Tally) {
    let line = |what: &str, mut ms: Vec<f32>| match spread(&mut ms) {
        Some((mid, p99, max)) => println!("script:   frame work, {what}: {} frames, middle {mid:.1} ms, 99th in a hundred {p99:.1} ms, longest {max:.1} ms", ms.len()),
        None => println!("script:   frame work, {what}: no frames"),
    };
    line("all", t.work.iter().map(|w| w.0).collect());
    let over = |ms: f32| t.work.iter().filter(|w| w.0 > ms).count();
    println!("script:   frames over 16.7 ms: {}, over 33.4 ms: {}", over(16.7), over(33.4));
    line("nothing coming in and the season as it was", t.work.iter().filter(|w| !w.1 && !w.2 && !w.3 && !w.4).map(|w| w.0).collect());
    line("a step of the season and nothing else", t.work.iter().filter(|w| !w.1 && !w.2 && !w.3 && w.4).map(|w| w.0).collect());
    line("a month arriving", t.work.iter().filter(|w| w.3 && !w.1).map(|w| w.0).collect());
    line("a year arriving", t.work.iter().filter(|w| w.1).map(|w| w.0).collect());
    line("a year's scenery going up", t.work.iter().filter(|w| w.2).map(|w| w.0).collect());
    // (the frame work above is the main world's schedules; the renderer's taking of what
    // changed comes after them, with both worlds held still)
    if let Some((mid, p99, max)) = spread(&mut t.extract.clone()) {
        println!("script:   the extract after them: middle {mid:.1} ms, 99th in a hundred {p99:.1} ms, longest {max:.1} ms");
    }
}

/// The `goto:YEAR` step: the clock to January of `year`. At or behind the
/// present it goes there as the knob dragged there would; ahead of it a game
/// runs on to it, as a press on the timeline there does.
fn goto(world: &mut World, year: i32) {
    let data = world.resource::<Data>();
    let (y0, latest) = (data.r.y0, data.latest());
    let k = crate::clock::january(y0, year);
    let to = |k: usize| crate::clock::month_year(crate::clock::date(y0, k as f32));
    if k <= latest {
        let mut tl = world.resource_mut::<Timeline>();
        tl.playing = false;
        tl.t = k as f32;
        println!("script: goto:{year}: the clock to {}", to(k));
        return;
    }
    let present = world.get_resource::<Live>().map(|live| crate::sandbox::Present::of(world.resource::<Data>(), live));
    match present {
        Some(at) if world.contains_resource::<crate::sandbox::Sandbox>() => {
            let now = world.resource::<Time>().elapsed_secs();
            let going = world.resource_scope(|world, mut sb: Mut<crate::sandbox::Sandbox>| sb.run_to(&mut world.resource_mut::<Timeline>(), at, k, None, now));
            if going && world.resource::<Game>().modal() {
                fail(&format!("goto:{year}: the welcome card is up and the clock waits behind it, so the run on cannot begin (click:Go on first)"));
            }
            if going {
                let cut = if k > at.last { format!(" (January {year} is past the run's last year, {}, and the run on stops at its end)", y0 + at.last as i32) } else { String::new() };
                println!("script: goto:{year}: running on to {}{cut}", to(k.min(at.last)));
            } else {
                println!("script: goto:{year}: nothing to run on to: the run's last year has been played");
            }
        }
        Some(_) => println!("script: goto:{year}: nothing done: January {year} is ahead of the present ({})", to(latest)),
        None => println!("script: goto:{year}: nothing done: January {year} is past the end of this recorded run"),
    }
}

fn fail(why: &str) -> ! {
    eprintln!("script: stopped: {why}");
    std::process::exit(1);
}

impl Script {
    /// The picture the script's cameras draw into, with no window.
    pub fn image(&self) -> Handle<Image> {
        self.image.clone()
    }
}

/// What the render world held at its last frame: its entities, meshes, pictures and meshes'
/// places in its buffers (`held`).
static RENDER_HELD: std::sync::Mutex<(u32, usize, usize, usize, Option<(u64, u64)>)> = std::sync::Mutex::new((0, 0, 0, 0, None));

fn render_held(world: &mut World) {
    use bevy::render::render_asset::RenderAssets;
    let meshes = world.get_resource::<RenderAssets<bevy::render::mesh::RenderMesh>>().map_or(0, |a| a.iter().count());
    let images = world.get_resource::<RenderAssets<bevy::render::texture::GpuImage>>().map_or(0, |a| a.iter().count());
    let places = world.get_resource::<bevy::render::mesh::allocator::MeshAllocator>().map_or(0, |a| a.index_allocation_count());
    // (the graphics memory the program has, and of it what is in use, where the driver says)
    let report = world.get_resource::<bevy::render::renderer::RenderDevice>().and_then(|d| d.wgpu_device().generate_allocator_report());
    let gpu = report.as_ref().map(|r| (r.total_reserved_bytes, r.total_allocated_bytes));
    if let Some(r) = report.filter(|_| std::env::var_os("ISOSTATE_GPU_BLOCKS").is_some() && WANT_BLOCKS.swap(false, std::sync::atomic::Ordering::Relaxed)) {
        // (by name, with their bytes, the largest first: what holds the graphics memory)
        let mut names: std::collections::BTreeMap<&str, (usize, u64)> = Default::default();
        for a in &r.allocations {
            let e = names.entry(a.name.as_str()).or_default();
            e.0 += 1;
            e.1 += a.size;
        }
        let mut names: Vec<_> = names.into_iter().collect();
        names.sort_by_key(|n| std::cmp::Reverse(n.1 .1));
        eprintln!("gpu allocations by name: {}", names.iter().map(|(n, (k, b))| format!("{} x{k} {} MB", if n.is_empty() { "(unnamed)" } else { n }, b >> 20)).collect::<Vec<_>>().join("; "));
        let views: Vec<String> = world.query::<&bevy::render::view::ExtractedView>().iter(world).map(|v| format!("{:?}", v.retained_view_entity)).collect();
        eprintln!("views drawn: {}", views.join(", "));
        use bevy::render::render_phase::ViewBinnedRenderPhases;
        let o = world.get_resource::<ViewBinnedRenderPhases<bevy::core_pipeline::core_3d::Opaque3d>>().map(|p| p.keys().map(|k| format!("{k:?}")).collect::<Vec<_>>());
        let s = world.get_resource::<ViewBinnedRenderPhases<bevy::pbr::Shadow>>().map(|p| p.keys().map(|k| format!("{k:?}")).collect::<Vec<_>>());
        let pre = world.get_resource::<ViewBinnedRenderPhases<bevy::core_pipeline::prepass::Opaque3dPrepass>>().map(|p| p.len());
        eprintln!("opaque phases: {o:?}; shadow phases: {s:?}; prepass phases {pre:?}");
        for (i, b) in r.blocks.iter().enumerate() {
            let a = &r.allocations[b.allocations.clone()];
            let used: u64 = a.iter().map(|a| a.size).sum();
            let names: Vec<String> = a.iter().take(6).map(|a| format!("{} {} KB", a.name, a.size / 1024)).collect();
            eprintln!("gpu block {i}: {} MB, {} allocations, {} MB used: {}", b.size >> 20, a.len(), used >> 20, names.join("; "));
        }
    }
    *RENDER_HELD.lock().unwrap_or_else(|e| e.into_inner()) = (world.entities().count_spawned(), meshes, images, places, gpu);
}

static WANT_BLOCKS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Megabytes, or "?" where the system was not asked.
fn mb(b: Option<u64>) -> String {
    b.map_or("?".to_string(), |b| format!("{:.0} MB", b as f64 / 1_048_576.0))
}

/// What the world holds: its entities, and the meshes, pictures and materials in hand.
fn held(world: &World) -> String {
    let n = |len: Option<usize>| len.map_or("?".to_string(), |l| l.to_string());
    if std::env::var_os("ISOSTATE_SWEEP").is_some() {
        eprintln!(
            "assets: ground {} built {} trees {} fonts {} atlases {} archetypes {} tables {} components {}",
            n(world.get_resource::<Assets<crate::terrain::GroundMaterial>>().map(|a| a.len())),
            n(world.get_resource::<Assets<crate::built::BuiltMaterial>>().map(|a| a.len())),
            n(world.get_resource::<Assets<crate::tree_fade::TreeMaterial>>().map(|a| a.len())),
            n(world.get_resource::<Assets<Font>>().map(|a| a.len())),
            n(world.get_resource::<Assets<TextureAtlasLayout>>().map(|a| a.len())),
            world.archetypes().len(),
            world.storages().tables.len(),
            world.components().len()
        );
        for (n, b, at) in crate::diagnostics::big_in_use().into_iter().take(8) {
            eprintln!("big: {n} pieces, {} KB: {at}", b >> 10);
        }
        eprintln!("in use by size: {:?}", crate::diagnostics::in_use_by_size().iter().map(|(p, b)| (*p, *b >> 10)).collect::<Vec<_>>());
    }
    let r = *RENDER_HELD.lock().unwrap_or_else(|e| e.into_inner());
    let gpu = r.4.map_or(String::new(), |(reserved, used)| format!("; graphics memory {} kept, {} in use", mb(Some(reserved)), mb(Some(used))));
    format!(
        "{} in the program's own use; {} entities, {} meshes, {} pictures, {} materials; drawn, {} entities, {} meshes ({} of them indexed), {} pictures",
        mb(Some(crate::diagnostics::in_use())),
        world.entities().count_spawned(),
        n(world.get_resource::<Assets<Mesh>>().map(|a| a.len())),
        n(world.get_resource::<Assets<Image>>().map(|a| a.len())),
        n(world.get_resource::<Assets<StandardMaterial>>().map(|a| a.len())),
        r.0,
        r.1,
        r.3,
        r.2
    ) + &gpu
}

/// What the largest things the window holds take, each counted as the bytes a copy of it asks
/// the allocator for (`diagnostics::in_use`, before and after the copy): the run (the record of
/// every year so far, its series and its maps) and the plots the scenery is built on. Other threads go on
/// asking for memory meanwhile, so each is near and not exact. (A step of a script, with the
/// clock stopped, where a copy of some hundreds of megabytes costs nobody a frame.)
fn parts(world: &World) -> String {
    let Some(data) = world.get_resource::<crate::Data>() else { return "no game".into() };
    let size = |copy: &dyn Fn() -> Box<dyn std::any::Any>| {
        let before = crate::diagnostics::in_use();
        let c = copy();
        let after = crate::diagnostics::in_use();
        drop(c);
        mb(Some(after.saturating_sub(before)))
    };
    let r = size(&|| Box::new((*data.r).clone()));
    let slots = size(&|| Box::new((*data.slots).clone()));
    format!("the run {r} ({} years of {}), the plots {slots}", data.r.filled, data.r.ny)
}

/// What the window's own large owners hold, each by copying it and counting what the copy asked
/// for (`diagnostics::in_use`; a copy's lists are as long as they are, so the room a list keeps
/// past its length is not counted), the largest first: the run by its large fields, the plots,
/// the ground, the months' figures, and the meshes and pictures in hand. Other threads ask for
/// memory meanwhile, so each is near and not exact. For `memory` with `ISOSTATE_OWNERS` set
/// (docs/designs/memory.md); the clock should stand still.
fn owners(world: &World) -> String {
    fn size(copy: &dyn Fn() -> Box<dyn std::any::Any>) -> u64 {
        let before = crate::diagnostics::in_use();
        let c = copy();
        let after = crate::diagnostics::in_use();
        drop(c);
        after.saturating_sub(before)
    }
    let mut out: Vec<(String, u64)> = Vec::new();
    if let Some(data) = world.get_resource::<crate::Data>() {
        let r = &*data.r;
        let mut run: Vec<(&str, u64)> = vec![
            ("header", size(&|| Box::new(r.header.clone()))),
            ("layers", size(&|| Box::new((r.use_.clone(), r.inten.clone(), r.trans.clone(), r.catch.clone(), r.rent.clone(), r.dist.clone(), r.mix_a.clone(), r.mix_b.clone(), r.mix_s.clone())))),
            ("towns' ground", size(&|| Box::new((r.built.clone(), r.res.clone(), r.works.clone())))),
            ("towns", size(&|| Box::new((r.town_active.clone(), r.town_pop.clone(), r.town_urban.clone(), r.town_wage.clone(), r.town_living.clone())))),
            ("works", size(&|| Box::new((r.firm_first.clone(), r.firm_len.clone(), r.firm_off.clone(), r.firm_k.clone(), r.workings.clone())))),
            ("series", size(&|| Box::new((r.series.clone(), r.series_names.clone())))),
            ("land", size(&|| Box::new((r.elev.clone(), r.terrain.clone(), r.river.clone(), r.down.clone())))),
            ("holds", size(&|| Box::new(r.holds.clone()))),
            ("builds", size(&|| Box::new(r.builds.clone()))),
            ("traffic", size(&|| Box::new(r.traffic.clone()))),
            ("goods", size(&|| Box::new(r.goods.clone()))),
            ("wages", size(&|| Box::new(r.wages.clone()))),
        ];
        run.sort_by_key(|p| std::cmp::Reverse(p.1));
        let total: u64 = run.iter().map(|p| p.1).sum();
        out.push((format!("the run ({} years of {}: {})", r.filled, r.ny, run.iter().filter(|p| p.1 >= 1 << 20).map(|(n, b)| format!("{n} {}", mb(Some(*b)))).collect::<Vec<_>>().join(", ")), total));
        out.push(("the plots".into(), size(&|| Box::new((*data.slots).clone()))));
        out.push(("the run's land".into(), r.land.as_ref().map_or(0, |l| size(&|| Box::new((**l).clone())))));
    }
    if let Some(m) = world.get_resource::<crate::live::Months>() {
        out.push(("the months".into(), m.bytes()));
    }
    if let Some(meshes) = world.get_resource::<Assets<Mesh>>() {
        // (a mesh handed to the renderer alone keeps nothing here: its bytes are the renderer's)
        let bytes: usize = meshes.iter().map(|(_, m)| m.try_attributes().map_or(0, |a| a.map(|(_, v)| v.get_bytes().len()).sum::<usize>()) + m.try_indices_option().ok().flatten().map_or(0, |i| i.len() * 4)).sum();
        out.push((format!("{} meshes in hand", meshes.len()), bytes as u64));
    }
    if let Some(images) = world.get_resource::<Assets<Image>>() {
        let bytes: usize = images.iter().map(|(_, i)| i.data.as_ref().map_or(0, |d| d.len())).sum();
        out.push((format!("{} pictures in hand", images.len()), bytes as u64));
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.1));
    let named: u64 = out.iter().map(|p| p.1).sum();
    format!("{} named of {} in use: {}{}", mb(Some(named)), mb(Some(crate::diagnostics::in_use())), out.iter().map(|(n, b)| format!("{n} {}", mb(Some(*b)))).collect::<Vec<_>>().join("; "), graphics(world))
}

/// What the graphics hold, as the pictures and meshes say of themselves: each
/// picture by its size and kind, as the card is given it (its mip levels and
/// layers counted), whether or not a copy is kept in hand, the largest kinds
/// first; and the meshes by their make (what each vertex carries), with their
/// vertices and bytes, of those whose bytes are still in hand. What the driver
/// keeps beside them is not seen here (docs/designs/memory.md, "The graphics").
fn graphics(world: &World) -> String {
    let mut out = String::new();
    if let Some(images) = world.get_resource::<Assets<Image>>() {
        let mut by: std::collections::BTreeMap<(u32, u32, u32, String), (usize, u64)> = Default::default();
        for (_, i) in images.iter() {
            let d = &i.texture_descriptor;
            let texel = d.format.block_copy_size(None).unwrap_or(4) as u64;
            let mut bytes = 0u64;
            for level in 0..d.mip_level_count.max(1) {
                bytes += ((d.size.width >> level).max(1) as u64) * ((d.size.height >> level).max(1) as u64) * texel;
            }
            bytes *= d.size.depth_or_array_layers.max(1) as u64;
            let e = by.entry((d.size.width, d.size.height, d.size.depth_or_array_layers, format!("{:?}{}", d.format, if i.data.is_some() { "" } else { ", none in hand" }))).or_default();
            e.0 += 1;
            e.1 += bytes;
        }
        let total: u64 = by.values().map(|v| v.1).sum();
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by_key(|p| std::cmp::Reverse(p.1 .1));
        out += &format!("; pictures on the card {} ({})", mb(Some(total)), v.iter().take(8).map(|((w, h, l, f), (n, b))| format!("{n} of {w}x{h}x{l} {f} {}", mb(Some(*b)))).collect::<Vec<_>>().join(", "));
    }
    if let Some(meshes) = world.get_resource::<Assets<Mesh>>() {
        let mut by: std::collections::BTreeMap<String, (usize, usize, u64)> = Default::default();
        let mut gone = 0;
        for (_, m) in meshes.iter() {
            let Ok(attrs) = m.try_attributes() else {
                gone += 1;
                continue;
            };
            let (mut names, mut bytes) = (Vec::new(), 0usize);
            for (a, v) in attrs {
                names.push(a.name.trim_start_matches("Vertex_").to_string());
                bytes += v.get_bytes().len();
            }
            bytes += m.try_indices_option().ok().flatten().map_or(0, |i| i.len() * 4);
            let e = by.entry(names.join("+")).or_default();
            e.0 += 1;
            e.1 += m.count_vertices();
            e.2 += bytes as u64;
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by_key(|p| std::cmp::Reverse(p.1 .2));
        out += &format!("; meshes by make, {gone} handed to the card alone ({})", v.iter().take(6).map(|(k, (n, vx, b))| format!("{n} of {k}, {vx} vertices, {}", mb(Some(*b)))).collect::<Vec<_>>().join(", "));
    }
    out
}

/// Whether the program stands at the start page, with nothing left of the game being saved.
fn round_at_menu(world: &World) -> bool {
    let menu = world.get_resource::<State<Program>>().is_some_and(|s| *s.get() == Program::Menu);
    menu && world.get_resource::<crate::loading::Loading>().is_some_and(|l| l.leaving.is_none())
}

/// Whether the game is on screen and settled: its year's scenery shown, no shader waited for.
fn round_in_game(world: &World) -> bool {
    let playing = world.get_resource::<State<Program>>().is_some_and(|s| *s.get() == Program::Playing);
    playing
        && world.get_resource::<crate::PipelinesWaiting>().is_none_or(|w| w.pending() == 0)
        && match (world.get_resource::<Timeline>(), world.get_resource::<Data>()) {
            (Some(tl), Some(d)) => crate::scenery_ready(tl, d),
            _ => false,
        }
}

/// A round's stage: asked for at its first frame, and done once the program is there (a few
/// frames on, so that what was left has gone). The game's command line is kept from the first.
fn round_step(world: &mut World, sc: &mut Script, to: Stage) -> bool {
    if sc.round.stage != to {
        sc.round.stage = to;
        sc.round.frames = 0;
        if let Some(b) = world.get_resource::<crate::game::Begun>() {
            sc.round.args = b.args.clone();
        }
        let args = sc.round.args.clone();
        world.resource_scope(|world, mut loading: Mut<crate::loading::Loading>| {
            let mut next = world.resource_mut::<NextState<Program>>();
            match to {
                Stage::ToMenu => next.set(Program::Menu),
                _ => crate::loading::begin(&mut loading, &mut next, args, false),
            }
        });
        return false;
    }
    sc.round.frames += 1;
    if sc.round.frames > ROUND_FRAMES {
        fail(&format!("{} did not come in {ROUND_FRAMES} frames", if to == Stage::ToMenu { "the start page" } else { "the game" }));
    }
    let there = if to == Stage::ToMenu { round_at_menu(world) } else { round_in_game(world) };
    // (counted from when it is there: the frames after that let what was left go)
    if !there {
        sc.round.frames = sc.round.frames.min(ROUND_FRAMES - 1);
        return false;
    }
    sc.round.at_there += 1;
    if sc.round.at_there < 30 {
        return false;
    }
    sc.round.at_there = 0;
    sc.round.stage = Stage::Idle;
    true
}

fn run(world: &mut World) {
    let Some(mut sc) = world.remove_resource::<Script>() else { return };
    step(world, &mut sc);
    world.insert_resource(sc);
}

fn step(world: &mut World, sc: &mut Script) {
    // let go of what the last frame pressed
    if !sc.keys.is_empty() {
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        for k in sc.keys.drain(..) {
            keys.release(k);
        }
        return;
    }
    if let Some(e) = sc.clicked.take() {
        if let Some(mut i) = world.get_mut::<Interaction>(e) {
            *i = Interaction::None;
        }
        return;
    }
    if let Some(left) = sc.closing {
        // (a note's picture is written off the main thread: the run waits for it)
        if crate::note::writing() {
            return;
        }
        if left == 0 {
            world.write_message(AppExit::Success);
        }
        sc.closing = Some(left.saturating_sub(1));
        return;
    }
    let now = world.resource::<Time>().elapsed_secs();
    loop {
        let Some(st) = sc.steps.get(sc.at).cloned() else {
            // a few frames for the last picture to reach the disk
            sc.closing = Some(8);
            return;
        };
        // a step of the game waits for the game: the program opens on its Loading (program.rs)
        let in_game = world.get_resource::<State<Program>>().is_some_and(|s| *s.get() == Program::Playing);
        if !in_game && !matches!(st, Step::Menu | Step::Again | Step::Begin(_) | Step::Film | Step::Memory(_) | Step::Rounds(_) | Step::Wait(_) | Step::Frames(_) | Step::Shot(_)) {
            return;
        }
        // a step that takes time comes back here every frame until it is done
        let mut done = true;
        let mut frame = false;
        match st {
            Step::Key(k, shift) => {
                let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
                if shift {
                    keys.press(KeyCode::ShiftLeft);
                    sc.keys.push(KeyCode::ShiftLeft);
                }
                keys.press(k);
                sc.keys.push(k);
                frame = true;
            }
            Step::Ctrl(k, shift) => {
                let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
                for held in [Some(KeyCode::ControlLeft), shift.then_some(KeyCode::ShiftLeft)].into_iter().flatten() {
                    keys.press(held);
                    sc.keys.push(held);
                }
                keys.press(k);
                sc.keys.push(k);
                frame = true;
            }
            Step::Click(label) => {
                match find_button(world, &label) {
                    Ok(e) => press(world, sc, e),
                    // the clock had a button for each speed until Lexi 11 put them under one
                    // word with a step either side: a click on a speed's old button sets that
                    // speed and plays, and one on Pause stops the clock, as they did
                    Err(why) => match crate::clock::SPEEDS.iter().find(|s| s.name.eq_ignore_ascii_case(&label)) {
                        Some(s) => {
                            let mut tl = world.resource_mut::<Timeline>();
                            tl.speed = s.rate;
                            tl.playing = true;
                        }
                        None if label.eq_ignore_ascii_case("Pause") => world.resource_mut::<Timeline>().playing = false,
                        None => println!("script: no click: {why}"),
                    },
                }
                frame = true;
            }
            Step::Wait(s) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.until = now + s;
                }
                done = now >= sc.until;
            }
            Step::Frames(n) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.frames = n;
                }
                done = sc.frames == 0;
                sc.frames = sc.frames.saturating_sub(1);
            }
            Step::Settle => {
                // the two minutes are counted on the wall's clock from the last month or year worked
                // out, so a long run on that is still going is waited for (the game's own clock
                // gives a slow frame a quarter of a second at most, which stretched them to half an hour)
                let real = world.resource::<Time<Real>>().elapsed_secs();
                let worked = world.get_resource::<Live>().map(|live| crate::sandbox::Present::of(world.resource::<Data>(), live)).map(|p| (p.latest, p.months));
                if !sc.begun || worked != sc.worked {
                    sc.begun = true;
                    sc.until = real + SETTLE_GIVE_UP;
                    sc.worked = worked;
                }
                // a card that wants an answer holds the clock: a run on asked for behind it never comes
                if world.resource::<Game>().modal() && world.get_resource::<crate::sandbox::Sandbox>().is_some_and(|s| s.running()) {
                    fail("the game cannot settle: the welcome card is up and the run on waits behind it (click:Go on first)");
                }
                // (the camera come to rest where it was sent)
                // (the way it looks, as a unit vector, which a turn moves by its angle in radians)
                let eye = world.query_filtered::<&Transform, With<MainCam>>().iter(world).next().map(|t| (t.translation, t.forward().as_vec3()));
                let dist = world.resource::<Orbit>().dist;
                let still = match (eye, sc.eye_was) {
                    (Some((at, looks)), Some((was, looked))) => at.distance(was) <= EYE_STILL * dist && looks.distance(looked) <= EYE_STILL,
                    (None, _) => true,
                    _ => false,
                };
                sc.eye_was = eye;
                let game = world.resource::<Game>();
                // (a sandbox's run on lets go of the clock for a frame between one year and the next)
                let running = world.get_resource::<crate::sandbox::Sandbox>().is_some_and(|s| s.running());
                // (and the Rules tab's question answered)
                let asking = world.get_resource::<crate::rulebook::Known>().is_some_and(|k| k.out());
                // (and a take back pressed, until its answer has come and been taken in)
                let undoing = world.get_resource::<crate::take_back::Undo>().is_some_and(|u| u.out());
                // (and a note's picture written, and every shader the renderer has been asked for made)
                let shaders = world.get_resource::<crate::PipelinesWaiting>().is_none_or(|w| w.pending() == 0);
                // (and the ideas panel's chart painted, off the main thread, where it is open)
                let frame = world.get_resource::<bevy::diagnostic::FrameCount>().map_or(u32::MAX, |f| f.0);
                let ideas = world.get_resource::<crate::ideas_plate::Plate>().is_none_or(|p| p.painted(frame));
                let quiet = still && shaders && ideas && !crate::note::writing() && !stepping(world) && !game.busy && game.follow.is_none() && !running && !asking && !undoing && crate::scenery_ready(world.resource::<Timeline>(), world.resource::<Data>());
                if !quiet && real >= sc.until {
                    fail("the game did not settle: nothing was worked out for two minutes");
                }
                done = quiet;
            }
            Step::Sample(s, keep_going) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.until = now + s;
                    sc.tally = Tally::default();
                }
                if keep_going && keep_playing(world, sc) {
                    return;
                }
                sample(world, &mut sc.tally);
                done = now >= sc.until;
                if done {
                    print_tally(world, &sc.tally, s);
                }
            }
            Step::Until(part) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.until = now + 60.0;
                }
                // a clock that a card stopped is started again, as `run` does, to keep the years going
                if keep_playing(world, sc) {
                    return;
                }
                let tl = world.resource::<Timeline>();
                done = tl.playing && tl.t.fract() >= part;
                if !done && now >= sc.until {
                    fail(&format!("until:{part}: the clock is {} and did not come to that part of a year in a minute", if tl.playing { "running" } else { "stopped" }));
                }
            }
            Step::Goto(year) => {
                goto(world, year);
                frame = true;
            }
            Step::Back => {
                // the tray's chip, as a player presses it (take_back.rs: it stops the clock and sends the
                // order once no month is on its way); with nothing to take back the tray has no chip
                let has = world.get_resource::<Live>().is_some_and(|l| crate::take_back::last_edit(&l.standing).is_some());
                if !has {
                    println!("script: no take back: the tray has no {} chip, since there is nothing to take back (no edit since the window opened, or the last was taken back already)", crate::take_back::TRAY_CHIP);
                } else {
                    match find_button(world, crate::take_back::TRAY_CHIP) {
                        Ok(e) => press(world, sc, e),
                        Err(why) => println!("script: no take back: {why}"),
                    }
                }
                frame = true;
            }
            Step::Print(note) => print_state(world, &note),
            Step::Long => {
                let long = long_texts(world);
                println!("script: texts of more than {LONG_WORDS} words outside tooltips, news and help: {}", if long.is_empty() { "none".to_string() } else { long.len().to_string() });
                for t in long {
                    println!("script:   long: {t}");
                }
            }
            Step::Scenery(note) => {
                let note = if note.is_empty() { String::new() } else { format!("[{note}] ") };
                match crate::check_scenery(world) {
                    Ok(said) => println!("script: {note}scenery: {said}"),
                    Err(why) => fail(&format!("{note}scenery: {why}")),
                }
            }
            Step::Tab(t) => {
                world.resource_mut::<UiState>().tab = t;
                frame = true;
            }
            Step::Pick(at) => {
                let (k, _) = clock_year(world);
                let data = world.resource::<Data>();
                let near = crate::pick::near_of(&data.r, &data.slots, k);
                let named = matches!(at, PickAt::Named(_));
                let (what, spot) = match at {
                    // a spot on the map, as a click there (an old script's click on a square's middle is a spot)
                    PickAt::Spot(x, z) => (crate::pick::choose(&data.r, &data.g, &data.slots, &data.cen, &near, x, z, k), Some((x, z))),
                    PickAt::Named(name) => match crate::pick::by_name(&data.r, &near.pits, k, &name) {
                        Ok(p) => (Some(p), None),
                        Err(why) => {
                            println!("script: no pick: {why}");
                            (None, None)
                        }
                    },
                };
                let stands = what.and_then(|p| crate::pick::spot_of(&data.r, &data.slots, &data.cen, &near.pits, p));
                println!("script: picked {what:?}{}", stands.map_or(String::new(), |(x, z)| format!(", which stands at {x:.2},{z:.2}")));
                // a thing picked by its name is flown to, as a row of a list flies to it
                if let Some((x, z)) = stands.filter(|_| named) {
                    let y = world::height_at(&data.g, x, z).max(0.0);
                    world.resource_mut::<Orbit>().target = Vec3::new(x, y, z);
                }
                let mut picked = world.resource_mut::<Picked>();
                picked.what = what;
                picked.at = spot;
                picked.stamp = picked.stamp.wrapping_add(1);
                frame = true;
            }
            Step::Hover(at) => {
                world.resource_mut::<crate::cursor::ScriptPointer>().0 = at;
                frame = true;
            }
            Step::Menu | Step::Again => {
                let to = if st == Step::Menu { Stage::ToMenu } else { Stage::ToGame };
                done = round_step(world, sc, to);
            }
            Step::Begin(args) => {
                // (asked for, and not waited for: film, or settle, waits)
                world.resource_scope(|world, mut loading: Mut<crate::loading::Loading>| {
                    let mut next = world.resource_mut::<NextState<Program>>();
                    crate::loading::begin(&mut loading, &mut next, args, false);
                });
                frame = true;
            }
            Step::Film => {
                let film = world.get_resource::<isostate_planet::View>().is_some_and(|v| v.film.is_some());
                let playing = world.get_resource::<State<Program>>().is_some_and(|s| *s.get() == Program::Playing);
                sc.frames += 1;
                if sc.frames > ROUND_FRAMES {
                    fail("the planet's film did not come in the Loading");
                }
                done = (film && sc.frames > 60) || playing;
                if done {
                    sc.frames = 0;
                    println!("script: film: {}", if film { "the planet's film is behind the Loading" } else { "the game began before any film" });
                }
            }
            Step::Memory(note) => {
                WANT_BLOCKS.store(true, std::sync::atomic::Ordering::Relaxed);
                let (held, taken) = crate::diagnostics::memory();
                println!("script: memory{}: {} held, {} taken; {}", if note.is_empty() { String::new() } else { format!(" ({note})") }, mb(held), mb(taken), self::held(world));
                println!("script: memory, in parts: {}", parts(world));
                if std::env::var_os("ISOSTATE_OWNERS").is_some() {
                    println!("script: owners{}: {}", if note.is_empty() { String::new() } else { format!(" ({note})") }, owners(world));
                }
            }
            Step::Rounds(n) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.round.done = 0;
                    sc.round.of = n;
                    sc.round.taken.clear();
                }
                // menu, then the game again, then the memory: a round
                let to = if sc.round.stage == Stage::ToGame || (sc.round.stage == Stage::Idle && round_at_menu(world)) { Stage::ToGame } else { Stage::ToMenu };
                if round_step(world, sc, to) {
                    if to == Stage::ToMenu {
                        // (the memory once the game is left and its save written, the page up)
                        let (held, taken) = crate::diagnostics::memory();
                        sc.round.done += 1;
                        sc.round.taken.push(taken.unwrap_or(0));
                        println!("script: round {} of {}: memory at the menu {} held, {} taken; {}", sc.round.done, sc.round.of, mb(held), mb(taken), self::held(world));
                    }
                }
                done = sc.round.done >= sc.round.of && sc.round.stage == Stage::Idle;
                if done {
                    let taken = &sc.round.taken;
                    let (second, last) = (taken[1] as f64, taken[taken.len() - 1] as f64);
                    let change = (last - second) / second.max(1.0);
                    println!("script: rounds: the memory taken after round {} is {:+.1}% of what it was after the second ({} against {})", taken.len(), 100.0 * change, mb(Some(last as u64)), mb(Some(second as u64)));
                    if change.abs() > 0.1 {
                        fail(&format!("rounds: after {} rounds to the menu and back the memory taken moved {:+.1}% from the second round's, more than a tenth", taken.len(), 100.0 * change));
                    }
                }
            }
            // the pointer on a piece of the interface, by its words (tips.rs)
            Step::Tip(words) => {
                let mut tips = world.resource_mut::<crate::tips::Tips>();
                match words.to_ascii_lowercase().as_str() {
                    "none" => tips.aim = None,
                    "middle" => tips.middle = true,
                    _ => tips.aim = Some(words.clone()),
                }
                frame = true;
            }
            // GROUND-BRUSH: the brush drawn through the spots, a square a frame (ground.rs)
            Step::Stroke(points) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.tally = Tally::default();
                    let r = &world.resource::<Data>().r;
                    let (w, h) = (r.w, r.h);
                    let at = |&(x, z): &(f32, f32)| (x.floor().clamp(0.0, (w - 1) as f32) as usize) + (z.floor().clamp(0.0, (h - 1) as f32) as usize) * w;
                    let cells: Vec<usize> = points.iter().map(at).collect();
                    let mut squares = vec![cells[0]];
                    for p in cells.windows(2) {
                        squares.extend(crate::ground::line(p[0], p[1], w).into_iter().skip(1));
                    }
                    match world.get_resource_mut::<crate::ground::Brush>() {
                        Some(mut b) => b.script(squares),
                        None => println!("script: no stroke: the brush is a sandbox's"),
                    }
                }
                sample(world, &mut sc.tally);
                done = !world.get_resource::<crate::ground::Brush>().is_some_and(|b| b.scripting());
                if done {
                    println!("script: stroke: the brush was drawn over {} frames", sc.tally.frames);
                    print_work(&sc.tally);
                }
            }
            Step::Look(x, z, d) => {
                let y = world::height_at(&world.resource::<Data>().g, x, z).max(0.0);
                let mut o = world.resource_mut::<Orbit>();
                o.target = Vec3::new(x, y, z);
                o.dist = d;
                frame = true;
            }
            Step::Time(t) => {
                world.resource_mut::<crate::terrain::WaterClock>().0 = t;
                match t {
                    Some(t) => println!("script: time: the water held at {t} seconds"),
                    None => println!("script: time: the water follows the game's clock"),
                }
                frame = true;
            }
            Step::Season(s) => {
                crate::season_hold::pin(world, s);
                println!("script: season: held at {s}");
                frame = true;
            }
            Step::Go(words) => {
                match crate::showcase::stage::aim(world, &words) {
                    Ok(name) => println!("script: go: {name}"),
                    Err(e) => fail(&e),
                }
                frame = true;
            }
            Step::Scroll(px) => {
                // as the wheel would, a positive turn of the wheel being up
                let mut q = world.query_filtered::<(&mut ScrollPosition, &ComputedNode), With<ui::PanelBody>>();
                for (mut s, c) in q.iter_mut(world) {
                    ui::scroll_panel(&mut s, c, -px);
                }
                frame = true;
            }
            Step::Card(px) => {
                let mut q = world.query_filtered::<(&mut ScrollPosition, &ComputedNode), With<crate::InspectBody>>();
                for (mut s, c) in q.iter_mut(world) {
                    ui::scroll_panel(&mut s, c, -px);
                }
                frame = true;
            }
            Step::Follow(what) => {
                let at = world.resource::<crate::Orbit>().target;
                // (of those drawn, as a click takes them: not a real place's animals of the other
                // part of the year, hidden)
                let mut q = world.query::<(Entity, &GlobalTransform, &InheritedVisibility, &crate::follow::Followable)>();
                match crate::follow::nearest(q.iter(world).filter(|(_, _, v, _)| v.get()).map(|(e, t, _, f)| (e, t, f)), what, at) {
                    Some((e, at, _)) => world.resource_mut::<crate::follow::Following>().take(e, what, at),
                    None => println!("script: follow: no {} drawn", what.word()),
                }
                frame = true;
            }
            Step::Chip(name) => {
                // Plain map and the pill are the same chip: the one that asks for no overlay
                let want: Option<usize> = crate::overlay::parse(&name, &world.resource::<Data>().r).and_then(|p| p.stack);
                // a good's parts are boxes on the column, not chips (part:WORD presses them): its
                // stacks are put on the map as a chip would
                let good_part = want.is_some_and(|i| crate::overlay::stack::good_parts(&crate::overlay::READY[i].stack).is_some());
                match find_marked::<StackChip>(world, &format!("chip:{name}"), |c| c.0 == want) {
                    _ if good_part => world.resource_mut::<MapOverlay>().set(want),
                    Ok(e) => press(world, sc, e),
                    // while a stack's rows show, the stacks are behind the column's Stacks button:
                    // it is pressed, and the chip a few frames after
                    Err(_) if !sc.begun && want.is_some() && world.resource::<MapOverlay>().on() && !world.resource::<MapOverlay>().list => {
                        world.resource_mut::<MapOverlay>().list_stacks();
                        (sc.begun, sc.frames, done) = (true, 4, false);
                    }
                    Err(_) if sc.begun && sc.frames > 0 => {
                        sc.frames -= 1;
                        done = false;
                    }
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Pin => {
                let place = crate::graph::held(world.resource::<crate::graph::Graph>(), world.resource::<crate::Picked>());
                match place {
                    Some(p) => world.resource_mut::<crate::graph::Graph>().pin(p),
                    None => println!("script: nothing to pin: pick a town or a square first"),
                }
                frame = true;
            }
            Step::Area(corners) => {
                let area = corners.map(|(x0, z0, x1, z1)| crate::graph::Area::of(&world.resource::<Data>().r, (x0, z0), (x1, z1)));
                world.resource_mut::<crate::graph::Graph>().area = area;
                frame = true;
            }
            Step::Base(b) => {
                match find_marked::<crate::overlay::BaseChip>(world, "base", |c| c.0 == b) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::StackRow(row) => {
                match find_marked::<crate::overlay::RowToggle>(world, "row", |c| c.0 == row) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Search(words) => {
                let mut s = world.resource_mut::<crate::search::Search>();
                match words {
                    Some(w) => s.set(crate::search::MAP, &w),
                    None => s.enter = Some(crate::search::MAP),
                }
                frame = true;
            }
            Step::Good(turn) => {
                // (the legend's Back and Next went on 20 December 2026: G steps on, Shift and G back)
                let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
                if turn < 0 {
                    keys.press(KeyCode::ShiftLeft);
                    sc.keys.push(KeyCode::ShiftLeft);
                }
                keys.press(KeyCode::KeyG);
                sc.keys.push(KeyCode::KeyG);
                frame = true;
            }
            Step::Range(range) => {
                match find_marked::<crate::overlay::RangeChip>(world, &format!("range:{}", range.word()), |c| c.1 == range) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Scale(even) => {
                let what = if even { "scale:even" } else { "scale:ratio" };
                match find_marked::<crate::overlay::ScaleChip>(world, what, |c| c.1 == even) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Trend(span) => {
                let what = format!("trend:{}", span.map_or("off", |s| s.word()));
                match find_marked::<crate::overlay::TrendChip>(world, &what, |c| c.0 == span) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Since(year) => {
                let y0 = world.resource::<Data>().r.y0;
                let k = year.map(|y| (y - y0).max(0) as usize);
                world.resource_mut::<MapOverlay>().set_since(k);
                frame = true;
            }
            Step::Unit(own) => {
                let what = if own { "unit:own" } else { "unit:rate" };
                match find_marked::<crate::overlay::UnitChip>(world, what, |c| c.0 == own) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::SpanOf(span) => {
                let (y0, latest) = (world.resource::<Data>().r.y0, world.resource::<Data>().latest());
                let at = |y: i32| ((y - y0).max(0) as usize).min(latest);
                let mut p = world.resource_mut::<crate::graph::Play>();
                p.stop();
                p.span = span.map(|(a, b)| (at(a), at(b)));
                frame = true;
            }
            Step::TradeCheck(good, year) => {
                let r = &world.resource::<Data>().r;
                let k = (year - r.y0).max(0) as usize;
                match r.header.goods.iter().position(|g| g.name.eq_ignore_ascii_case(&good) || g.label.eq_ignore_ascii_case(&good)) {
                    None => println!("script: tradecheck: no good {good}"),
                    Some(g) => {
                        let ng = r.header.goods.len();
                        let sums = crate::arcs::sums(r, k, g);
                        let (mut gap, mut towns, mut out, mut books) = (0.0f64, 0, 0.0f64, 0.0f64);
                        for (t, &(s, got)) in sums.iter().enumerate() {
                            let Some((bs, bg)) = r.holds.sent(k, t, g, ng) else { continue };
                            if s == 0.0 && got == 0.0 && bs == 0.0 && bg == 0.0 {
                                continue;
                            }
                            towns += 1;
                            (out, books) = (out + s, books + bs as f64);
                            gap = gap.max((s - bs as f64).abs() / (bs as f64).abs().max(1.0)).max((got - bg as f64).abs() / (bg as f64).abs().max(1.0));
                        }
                        let arcs = crate::arcs::arcs(r, k, g).len();
                        println!("script: tradecheck {good} {year}: {arcs} arcs, {towns} towns trading, sent by the arcs {out:.1} and by the books {books:.1}, the largest gap at a town {gap:.2e} of its figure");
                    }
                }
            }
            Step::Swipe(year) => {
                let y0 = world.resource::<Data>().r.y0;
                let k = year.map(|y| (y - y0).max(0) as usize);
                world.resource_mut::<crate::overlay::MapOverlay>().set_compare(k);
                frame = true;
            }
            Step::SwipeAt(share) => {
                world.resource_mut::<crate::overlay::MapOverlay>().swipe_at = share.clamp(0.02, 0.98);
                frame = true;
            }
            Step::Sheet(Some(true)) => {
                crate::sheet::ask(world);
                frame = true;
            }
            Step::Sheet(Some(false)) => {
                world.resource_mut::<crate::overlay::MapOverlay>().set_sheet(false);
                frame = true;
            }
            Step::Sheet(None) => match world.resource::<crate::sheet::Sheet>().ms {
                Some(ms) => println!("script: sheet: its {} maps laid in {ms:.0} ms", crate::sheet::YEARS),
                None => println!("script: sheet: not laid (no Colour row by a number, or the sheet is shut)"),
            },
            Step::RouteCheck(year) => {
                let r = &world.resource::<Data>().r;
                let k = (year - r.y0).max(0) as usize;
                let t0 = std::time::Instant::now();
                match crate::routes::check(r, k) {
                    None => println!("script: routecheck {year}: the record keeps no routes or no traffic for the year"),
                    Some(c) => println!(
                        "script: routecheck {year}: {} links carried trade, {} of them trade alone, {} of those at the record's byte to its step (the farthest {} steps off); {:.0} of the trade's weight laid, {:.0} with no kept path; {:.0} ms",
                        c.links,
                        c.alone,
                        c.agree,
                        c.worst,
                        c.laid,
                        c.lost,
                        t0.elapsed().as_secs_f64() * 1e3
                    ),
                }
            }
            Step::Mark(term, shift) => {
                // the mark of the row with that term, or of the good's card's Price and Output
                let want = term.to_ascii_lowercase();
                let found = {
                    let mut q = world.query::<(Entity, &crate::overlay::MapMark)>();
                    q.iter(world).find_map(|(e, m)| match &m.0 {
                        crate::overlay::Sends::Term(t) if t.to_ascii_lowercase() == want => Some(e),
                        crate::overlay::Sends::Measure(m, _) if m.row().term.to_ascii_lowercase() == want || m.word() == want => Some(e),
                        _ => None,
                    })
                };
                match found {
                    Some(e) => {
                        if shift {
                            world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ShiftLeft);
                            sc.keys.push(KeyCode::ShiftLeft);
                        }
                        // (the mark shows, as the pointer resting on its row shows it)
                        if let Some(mut v) = world.get_mut::<Visibility>(e) {
                            *v = Visibility::Inherited;
                        }
                        press(world, sc, e);
                        println!("script: mark:{term} pressed");
                    }
                    None => println!("script: no mark for {term} on screen"),
                }
                frame = true;
            }
            Step::SpanPlay(rate) => {
                let now = world.resource::<Time>().elapsed_secs();
                let mut p = world.resource_mut::<crate::graph::Play>();
                match rate {
                    Some(v) => {
                        p.speed = v;
                        p.start(now);
                        if !p.playing() {
                            println!("script: playspan: no span to play: span:Y0,Y1 first");
                        }
                    }
                    None => p.stop(),
                }
                frame = true;
            }
            Step::Mover(i) => {
                // the town in that place among the movers the card shows, and where the camera went
                let town = world.resource::<MapOverlay>().mover(i);
                match town {
                    Some(t) => match find_marked::<crate::overlay::MoverRow>(world, &format!("mover:{i}"), |m| m.0 == t) {
                        Ok(e) => {
                            press(world, sc, e);
                            let name = world.resource::<Data>().r.header.towns.get(t).map_or(String::new(), |t| t.name.clone());
                            println!("script: mover:{i} is {name}");
                        }
                        Err(why) => println!("script: no click: {why}"),
                    },
                    None => println!("script: no click: mover:{i}: the card names no town there"),
                }
                frame = true;
            }
            Step::Row(name) => {
                // a good of the list, else a goods group, else a section (goods_list.rs)
                let book = &world.resource::<Data>().r.goods;
                let is = |n: &str, l: &str| n.eq_ignore_ascii_case(&name) || l.eq_ignore_ascii_case(&name);
                let good = (0..book.names.len()).find(|&i| is(&book.names[i], &book.labels[i]));
                let group = book.key.groups.iter().position(|g| is(&g.name, &g.label));
                let section = book.key.sections.iter().position(|s| is(&s.name, &s.label));
                match market_row(world, &name, good, group, section) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Half(half) => {
                let what = match half {
                    MarketsShow::Island => "half:island",
                    MarketsShow::Prices => "half:goods",
                    MarketsShow::Work => "half:work",
                };
                match find_marked::<MarketsChip>(world, what, |c| c.0 == half) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Rows(note) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.frames = CATCH_UP;
                }
                done = sc.frames == 0;
                sc.frames = sc.frames.saturating_sub(1);
                if done {
                    let now = goods_rows(world);
                    let heights = panel_heights(world);
                    let said = rows_said(sc.rows.as_ref(), &now, &heights);
                    println!("script: rows{}: {said}", if note.is_empty() { String::new() } else { format!(" [{note}]") });
                    sc.rows = Some((now, heights));
                }
            }
            Step::Find(words) => {
                let mut s = world.resource_mut::<crate::search::Search>();
                match words {
                    // (words typed take the keyboard; none, as find: alone, empty the field and let it go)
                    Some(w) => {
                        s.set(crate::search::GOODS, &w);
                        s.focus = (!w.is_empty()).then_some(crate::search::GOODS);
                    }
                    None => {
                        s.focus = None;
                        s.enter = Some(crate::search::GOODS);
                    }
                }
                frame = true;
            }
            Step::By(by) => {
                match find_marked::<crate::goods_list::ByChip>(world, &format!("by:{by:?}").to_lowercase(), |c| c.0 == by) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Index(words) => {
                let book = &world.resource::<Data>().r.goods;
                let w = words.to_ascii_lowercase();
                let to: Option<Option<usize>> = if w == "all" {
                    Some(None)
                } else {
                    book.key.sections.iter().position(|s| s.label.eq_ignore_ascii_case(&w) || s.name.eq_ignore_ascii_case(&w)).or_else(|| crate::goods_list::STEPS.iter().position(|s| s.eq_ignore_ascii_case(&w))).map(Some)
                };
                match to {
                    Some(to) => match find_marked::<crate::goods_list::IndexChip>(world, &format!("index:{words}"), |c| c.0 == to) {
                        Ok(e) => press(world, sc, e),
                        Err(why) => println!("script: no click: {why}"),
                    },
                    None => println!("script: no click: index:{words}: no section or step of that name"),
                }
                frame = true;
            }
            Step::Part(i) => {
                match find_marked::<crate::overlay::GoodPart>(world, "part", |p| p.0 == i) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::FindGood => {
                match find_marked::<crate::overlay::FindGood>(world, "findgood", |_| true) {
                    Ok(e) => press(world, sc, e),
                    Err(why) => println!("script: no click: {why}"),
                }
                frame = true;
            }
            Step::Map(note) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.frames = CATCH_UP;
                }
                done = sc.frames == 0;
                sc.frames = sc.frames.saturating_sub(1);
                if done {
                    print_map(world, &note);
                    // whether the trees stand aside for a map view, as they are set this frame
                    let (shown, all) = crate::trees_showing(world);
                    println!("script:   trees: {shown} of {all} meshes showing");
                }
            }
            Step::Type(text) => {
                crate::note::type_text(world, &text);
                frame = true;
            }
            // One step either way on a goods card.
            Step::GoodsCard(name) => {
                let set = crate::goods_card::lookup(&world.resource::<crate::Data>().r.goods, &name);
                let mut ui = world.resource_mut::<crate::ui::UiState>();
                match name.as_str() {
                    "back" => ui.card.back(),
                    "close" => ui.card = default(),
                    _ => match set {
                        Some(s) => ui.card.open(s),
                        None => eprintln!("card: no good or group called {name}"),
                    },
                }
                frame = true;
            }
            Step::Point(words) => {
                if world.get_resource::<crate::ui::UiState>().is_some_and(|ui| ui.card.is_open()) {
                    world.resource_mut::<crate::tips::Tips>().aim = (!words.eq_ignore_ascii_case("none")).then(|| words.clone());
                } else if let Some(mut flow) = world.get_resource_mut::<crate::town_flow::Flow>() {
                    flow.point = (!words.eq_ignore_ascii_case("none")).then(|| words.clone());
                }
                frame = true;
            }
            // IDEAS-PLATE: the panel of the island's ideas (ideas_plate.rs)
            Step::Ideas(what) => {
                if let Some(mut plate) = world.get_resource_mut::<crate::ideas_plate::Plate>() {
                    plate.script = Some(what.clone());
                }
                frame = true;
            }
            Step::Rule(name, word) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.until = now + 10.0;
                }
                match rule_chip(world, &name, &word) {
                    Ok(Some(e)) => {
                        press(world, sc, e);
                        frame = true;
                    }
                    // the tab, the rules or the rule's numbers are still to come
                    Ok(None) => {
                        done = now >= sc.until;
                        if done {
                            println!("script: no click: rule:{name}={word}: the chip did not come in ten seconds");
                        }
                    }
                    Err(why) => {
                        println!("script: no click: rule:{name}={word}: {why}");
                        frame = true;
                    }
                }
            }
            Step::Bare(on) => {
                world.insert_resource(crate::bare::Bare(on));
                println!("script: bare: {}", if on { "the interface is not drawn" } else { "the interface is drawn" });
                frame = true;
            }
            Step::Hold(k, down) => {
                let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
                if down { keys.press(k) } else { keys.release(k) }
                frame = true;
            }
            Step::Shot(path) => {
                if !sc.begun {
                    sc.begun = true;
                    sc.frames = SHOT_WAIT;
                    let written = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                    sc.written = written.clone();
                    // a picture whose directory is not there would be made and then not written
                    if let Some(parent) = std::path::Path::new(&path).parent().filter(|p| !p.as_os_str().is_empty()) {
                        if let Err(e) = std::fs::create_dir_all(parent) {
                            fail(&format!("cannot make {}: {e}", parent.display()));
                        }
                    }
                    match sc.crop {
                        None => {
                            let mut save = save_to_disk(path);
                            world.spawn(Screenshot::image(sc.image.clone())).observe(move |c: On<bevy::render::view::screenshot::ScreenshotCaptured>| {
                                save(c);
                                written.store(true, std::sync::atomic::Ordering::Release);
                            });
                        }
                        Some(crop) => {
                            world.spawn(Screenshot::image(sc.image.clone())).observe(move |c: On<bevy::render::view::screenshot::ScreenshotCaptured>| {
                                crate::write_pictures(&path, std::slice::from_ref(&c.image), Some(crop));
                                written.store(true, std::sync::atomic::Ordering::Release);
                            });
                        }
                    }
                }
                // on as soon as the picture is on the disk, or after SHOT_WAIT frames as before
                done = sc.written.load(std::sync::atomic::Ordering::Acquire) || sc.frames == 0;
                sc.frames = sc.frames.saturating_sub(1);
            }
        }
        if !done {
            return;
        }
        sc.begun = false;
        sc.at += 1;
        if frame {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_named_market_row_opens_the_visible_parent_before_its_good() {
        let mut world = World::new();
        let press = |w: &mut World| market_row(w, "grain", Some(8), Some(3), Some(1));
        assert!(press(&mut world).is_err());
        let section = world.spawn(crate::goods_list::SectionRow(1)).id();
        assert_eq!(press(&mut world), Ok(section));
        let group = world.spawn(crate::goods_list::GroupRow(3)).id();
        assert_eq!(press(&mut world), Ok(group));
        let good = world.spawn(GoodRow(8)).id();
        assert_eq!(press(&mut world), Ok(good));
    }

    #[test]
    fn the_steps_of_both_kinds_are_read() {
        let steps = parse("key:Space; wait:2;click:Next year;frames:3;settle;sample:5;run:10;print:a note;tab:markets;pick:31.5,27.5;look:60,46,130;scroll:36;shot:out/a.png").unwrap();
        assert_eq!(steps.len(), 13);
        assert_eq!(steps[0], Step::Key(KeyCode::Space, false));
        assert_eq!(steps[2], Step::Click("Next year".into()));
        assert_eq!((&steps[5], &steps[6]), (&Step::Sample(5.0, false), &Step::Sample(10.0, true)));
        assert_eq!(steps[9], Step::Pick(PickAt::Spot(31.5, 27.5)));
        // a town or a works by its name, and the pointer resting on a spot
        let named = parse("pick:town:Oakbury;pick:works:Fairfax Mill;hover:43.5,37.2;hover:none").unwrap();
        assert_eq!(named, vec![Step::Pick(PickAt::Named("town:Oakbury".into())), Step::Pick(PickAt::Named("works:Fairfax Mill".into())), Step::Hover(Some((43.5, 37.2))), Step::Hover(None)]);
        assert!(parse("pick:31").is_err() && parse("hover:1").is_err());
        // the map views and the Markets panel
        let steps = parse("key:M;key:Shift+M;key:shift+g;chip:rent;chip:Plain;chip:pill;good:next;good:back;row:coal;half:island;half:goods;map;map:after;half:Work").unwrap();
        assert_eq!(steps.last(), Some(&Step::Half(MarketsShow::Work)));
        let steps = &steps[..steps.len() - 1];
        assert_eq!(steps[..3], [Step::Key(KeyCode::KeyM, false), Step::Key(KeyCode::KeyM, true), Step::Key(KeyCode::KeyG, true)]);
        assert_eq!(steps[3..6], [Step::Chip("rent".into()), Step::Chip("plain".into()), Step::Chip("pill".into())]);
        assert_eq!(steps[6..9], [Step::Good(1), Step::Good(-1), Step::Row("coal".into())]);
        assert_eq!(steps[9..], [Step::Half(MarketsShow::Island), Step::Half(MarketsShow::Prices), Step::Map(String::new()), Step::Map("after".into())]);
    }

    #[test]
    fn a_step_that_is_not_one_is_refused() {
        assert_eq!(parse("").err().unwrap(), "the script has no steps");
        assert_eq!(parse("bogus").err().unwrap(), "bogus: not a step (see the top of script.rs)");
        assert_eq!(parse("key:Nope").err().unwrap(), "key:Nope: no key called Nope");
        assert_eq!(parse("key:Shift+Nope").err().unwrap(), "key:Shift+Nope: no key called Nope");
        assert_eq!(parse("key:Ctrl+Z;key:ctrl+shift+z;key:Home;key:Delete").unwrap(), [Step::Ctrl(KeyCode::KeyZ, false), Step::Ctrl(KeyCode::KeyZ, true), Step::Key(KeyCode::Home, false), Step::Key(KeyCode::Delete, false)]);
        assert_eq!(parse("wait:long").err().unwrap(), "wait:long: the seconds must be a number");
        assert_eq!(parse("chip:rents").err().unwrap(), "chip:rents: the chips are rent, areas, reach, price, made, wages, growth, residents, deposits, traffic, workers, market, methods, density, made_km2, made_head, trade, works, routes, migration, owners, cost, gap, income, plain and pill");
        assert_eq!(parse("chip:price:coal").err().unwrap(), "chip:price:coal: the chips are rent, areas, reach, price, made, wages, growth, residents, deposits, traffic, workers, market, methods, density, made_km2, made_head, trade, works, routes, migration, owners, cost, gap, income, plain and pill");
        assert_eq!(parse("range:ever").err().unwrap(), "range:ever: range:year, range:30 or range:all");
        assert_eq!(parse("scale:even;scale:ratio").unwrap(), [Step::Scale(true), Step::Scale(false)]);
        assert_eq!(parse("scale:log").err().unwrap(), "scale:log: scale:even or scale:ratio");
        assert_eq!(parse("good:up").err().unwrap(), "good:up: good:next or good:back");
        assert_eq!(parse("half:all").err().unwrap(), "half:all: half:island, half:goods or half:work");
        // a panel that is no panel was once taken for closing the panel
        assert_eq!(parse("tab:famly").err().unwrap(), "tab:famly: the panels are markets, news, towns, hand, rules and none");
        assert_eq!(parse("tab").err().unwrap(), "tab: the panels are markets, news, towns, hand, rules and none");
        assert_eq!(parse("tab:none;tab:None;tab:Towns").unwrap(), [Step::Tab(None), Step::Tab(None), Step::Tab(Some(ui::Tab::Towns))]);
        // the family game's panels went with it
        assert!(parse("tab:family").is_err() && parse("tab:holdings").is_err());
        // what print says of a panel: on one line, the empty texts left out, cut where asked
        let said: Vec<String> = ["March 1791", "", "By hand: the people\nof Garside halved", " "].map(String::from).to_vec();
        assert_eq!(said_in_one_line(&said, 600), "March 1791 | By hand: the people / of Garside halved");
        assert_eq!(said_in_one_line(&said, 5), "March\u{2026}");
        // a game's tabs (key 5 is its fifth tab)
        assert_eq!(parse("tab:hand;tab:Rules;tab:markets;key:5").unwrap(), [Step::Tab(Some(ui::Tab::Hand)), Step::Tab(Some(ui::Tab::Rules)), Step::Tab(Some(ui::Tab::Markets)), Step::Key(KeyCode::Digit5, false)]);
        // steps are parted by semicolons: commas belong to pick and look
        assert!(parse("key:M,key:M").is_err());
    }

    /// Lexi, 2 December 2026, on making pictures cheaper: many pictures from one run, each of a
    /// thing at the showcase by its name, with the water held at a moment.
    #[test]
    fn the_water_s_moment_and_a_thing_at_the_showcase_are_steps() {
        assert_eq!(
            parse("go:a flat beach;time:0.7;frames:8;shot:beach.png;go:The L-bend;time:off").unwrap(),
            [Step::Go("a flat beach".into()), Step::Time(Some(0.7)), Step::Frames(8), Step::Shot("beach.png".into()), Step::Go("The L-bend".into()), Step::Time(None)]
        );
        for bad in ["time:-1", "time:soon", "time:", "go:", "go: "] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    /// Lexi, 4 December 2026: the island alone, with nothing of the interface over it, for pictures.
    #[test]
    fn the_interface_is_left_undrawn_and_drawn_again_by_steps() {
        assert_eq!(parse("bare:on;shot:a.png;bare:Off;shot:b.png").unwrap(), [Step::Bare(true), Step::Shot("a.png".into()), Step::Bare(false), Step::Shot("b.png".into())]);
        assert_eq!(parse("hold:tab;shot:a.png;release:Tab").unwrap(), [Step::Hold(KeyCode::Tab, true), Step::Shot("a.png".into()), Step::Hold(KeyCode::Tab, false)]);
        assert_eq!(parse("hold:capslock").err().unwrap(), "hold:capslock: no key called capslock");
        for bad in ["bare:", "bare:yes", "bare"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn goto_takes_a_year_and_nothing_else() {
        assert_eq!(parse("goto:1800;goto: 1795;settle").unwrap(), [Step::Goto(1800), Step::Goto(1795), Step::Settle]);
        for bad in ["goto", "goto:", "goto:soon", "goto:1800.5", "goto:1800,1"] {
            assert_eq!(parse(bad).err().unwrap(), format!("{bad}: goto takes a year, as goto:1800"));
        }
        assert!(check("wait:6;goto:1800;settle").is_ok());
        assert!(check("goto:next").is_err());
    }

    #[test]
    fn takeback_is_a_step_and_back_its_other_name() {
        assert_eq!(parse("takeback;settle;back").unwrap(), [Step::Back, Step::Settle, Step::Back]);
        assert!(check("wait:6;takeback;settle;print").is_ok());
    }

    #[test]
    fn a_note_is_opened_typed_and_kept_the_keys_own_way() {
        assert_eq!(
            parse("key:N;type:Dunheath: too flat, café;key:Backspace;key:Enter;key:Return").unwrap(),
            [Step::Key(KeyCode::KeyN, false), Step::Type("Dunheath: too flat, café".into()), Step::Key(KeyCode::Backspace, false), Step::Key(KeyCode::Enter, false), Step::Key(KeyCode::Enter, false)]
        );
        assert_eq!(parse("type").err().unwrap(), "type: not a step (see the top of script.rs)");
    }

    #[test]
    fn rule_takes_a_name_and_a_chips_word() {
        assert_eq!(parse("rule:money.growth=None;rule: hurdle = Half again").unwrap(), [Step::Rule("money.growth".into(), "None".into()), Step::Rule("hurdle".into(), "Half again".into())]);
        for bad in ["rule", "rule:", "rule:money.growth", "rule:=None", "rule:money.growth="] {
            assert_eq!(parse(bad).err().unwrap(), format!("{bad}: rule takes a name and a chip's word, as rule:money.growth=None"));
        }
        assert!(check("tab:rules;rule:money.growth=None;settle").is_ok());
    }
}
