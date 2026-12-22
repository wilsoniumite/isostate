//! The planet's own view: the planet tier of her notes of 10 December 2026
//! (matter, planets and games, each with a view of its own) and the globe
//! screen of the globe's stage 6 (docs/BACKLOG.md, "A globe of our own",
//! and her note of 11 December on a planet creator).
//!
//! A globe turned in the hand, its heights drawn taller by a stated factor
//! (her rule of 10 December: the core true, the view exaggerates); layers of
//! the ground, height, climate, rock, riches, plates, the crust's age and
//! ice; the plates' film from the planet's start to today on a timeline;
//! and a region picked by a click, outlined as the game will play it
//! (`globeland::chosen_by`), with Play here.
//!
//! It is a plugin (`PlanetPlugin`) that owns nothing of its host but what it
//! spawns (`Part`), so that the game's window can take it in as a screen of
//! its own (one window, docs/backlog/for-lexi.md, 6); until then it runs as a
//! program of its own (`run`, `src/main.rs`).
//!
//! The planet is made on a thread, as the game makes it (`isostate_globe::make`
//! and `wear`, the same settings, so the same planet to the bit): about a
//! minute, the plates' film shown as they move, a picture after every step of
//! every era (`isostate_globe::progress::watch`), and then the land as the
//! rivers wear it, after every step of the wear, its rivers with it
//! (`isostate_globe::wear::shown::watch`; Stella, 21 December 2026: "it's
//! unclear when the rivers wear is running in the background, either we need
//! some way to visualize which would be my favourite, or just put up a fat
//! loading bar in the middle"). A card says what is being made and how far it
//! has gone until the planet is done (`View::making`). What the view draws is then kept beside the game's
//! planets (`globe::keep`), so a planet seen before opens at once.

// Bevy 0.20 marks `Interaction` as on its way out, for picking's `Hovered` and
// `Pressed`; the game's cards are read by it still, and so are these.
#![allow(deprecated)]

pub mod film;
pub mod flat;
pub mod globe;
pub mod layers;
pub mod mesh;
mod shots;
mod ui;
pub use ui::CanMake;

/// The picture the view's camera draws into, in place of a window: its own
/// pictures', or a host's that takes its pictures with none (the start page's).
pub use shots::Target;

/// The host's font, where the view is a guest: its cards are written in it, and no font is made
/// for each opening (each font made is kept by the text system for as long as the program runs).
#[derive(Resource)]
pub struct HostFont(pub Handle<Font>);

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};

use bevy::app::ScheduleRunnerPlugin;
use bevy::camera::RenderTarget;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::window::{ExitCondition, PrimaryWindow, WindowResolution};
use bevy::winit::WinitPlugin;
use isostate_core::globeland::{self, GlobeParams};
use isostate_core::threads;
use isostate_globe::area::Area as Frame;
use isostate_globe::grid::from_lat_lon;
use isostate_globe::progress::Shot;
use isostate_globe::wear::shown::{self, Hold};
use isostate_globe::{Grid, Planet, Worn};
use rayon::prelude::*;

use globe::{Film, Globe};
use layers::Layer;

/// The game's own letters (the viewer's `assets/fonts`): until the shared
/// interface crate is taken out (`isostate-ui`), read from beside the viewer.
pub static FREDOKA: &[u8] = include_bytes!("../../isostate-viewer/assets/fonts/Fredoka.ttf");

/// What to show: a planet by its number and the globe's knobs.
#[derive(Resource, Clone, Debug)]
pub struct Ask {
    pub seed: u64,
    /// The knobs turned, on the game's land (the lowland's arm, `arcshore`,
    /// on since 14 December 2026); the region's place is not read from it.
    pub globe: GlobeParams,
    /// Make the planet again, though its globe is kept.
    pub fresh: bool,
    /// A guest in another's window (the start page's), and not a program of
    /// its own: its cards on its own camera, Play here "Choose this region",
    /// a Back button, Escape to leave, and on leaving a `PlanetDone` written
    /// and everything of its own taken away (`leave`).
    pub guest: bool,
    /// Watched and not worked: the globe shown while a host makes its game
    /// (the viewer's loading between the menu and the game). It has no cards:
    /// the host's Loading says the planet's name and how far it has gone; the film plays
    /// as soon as it is there, the globe turns slowly by itself and may be
    /// turned by the pointer, and nothing is picked. The host takes it away
    /// (`take_away`); no `PlanetDone` is written.
    pub watch: bool,
    /// A guest's starts, by their names, offered beside the region picked (the
    /// host's: Settled, Landfall), and the one chosen; none, and Start here
    /// stands alone.
    pub starts: Vec<String>,
    pub start: usize,
}

impl Ask {
    pub fn new(seed: u64) -> Ask {
        Ask { seed, globe: GlobeParams::game(), fresh: false, guest: false, watch: false, starts: Vec::new(), start: 0 }
    }

    /// The planet's name, as the game keeps its regions under it.
    pub fn name(&self) -> Result<String, String> {
        globeland::planet_name(self.seed, &self.globe)
    }

    /// The words that begin a game on this planet with its region at `at`,
    /// as the game's command line takes them.
    pub fn game_args(&self, at: Option<(f64, f64)>) -> Vec<String> {
        let mut island: Vec<String> = self.globe.knobs.iter().map(|(k, v)| format!("{k}={v}")).collect();
        if let Some((la, lo)) = at {
            island.push(format!("lat={}", round_to(la, 3)));
            island.push(format!("lon={}", round_to(lo, 3)));
        }
        let mut args = vec!["--seed".to_string(), self.seed.to_string()];
        if !island.is_empty() {
            args.extend(["--island".to_string(), island.join(",")]);
        }
        args
    }
}

pub(crate) fn round_to(x: f64, places: i32) -> f64 {
    let k = 10f64.powi(places);
    (x * k).round() / k
}

/// A planet made and worn, held while the view is open, so that a region
/// picked on it is laid flat and kept for the game at once.
pub type Whole = Arc<(Planet, Worn)>;

/// The view left: the region chosen, its middle rounded to a thousandth of a
/// degree as the command line carries it (`ready_to_play`), or None for Back;
/// the planet it was on, which the view's own number and settings may have
/// changed; the start chosen beside the region; and whether Start here was
/// pressed, which asks the host to begin the game there. Written by a guest
/// (`Ask::guest`) as it leaves, for its host to read.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct PlanetDone {
    pub picked: Option<(f64, f64)>,
    pub seed: u64,
    /// the knobs the planet was made with (the region's place is in `picked`)
    pub globe: GlobeParams,
    pub start: usize,
    pub begin: bool,
}

/// Whether the view is busy, for a host that draws fewer frames while nobody
/// touches it (the start page's pace): the film playing, or the planet being
/// made or read.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Busy(pub bool);

static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many planets the view has made in this program (`isostate_globe::make`
/// called here), for a measure that a planet in hand is not made again.
pub fn planets_made() -> usize {
    MADE.load(std::sync::atomic::Ordering::Relaxed)
}

enum Made {
    /// The planet must be made, and waits for its turn behind this: one is made at a time in the
    /// program. With the hold its making is done under.
    Waits(Behind, Hold),
    /// Its turn has come: what the program says of a making is this one's from now on.
    Begun,
    /// The planet as it began, before anything moved: the film's first picture.
    Start(Box<Shot>),
    /// How much of the plates' making is done, 0 to 1, after each of its steps.
    Plates(f32),
    /// An era's pictures, one after each of its steps, once it is done (`film::share_wear`).
    Era(Vec<Shot>),
    /// The plates are done: their film.
    Film(Film),
    /// The land after a step of the rivers' wear.
    Wear(Box<shown::Shot>),
    /// Everything the view draws; the planet itself where it was made here
    /// or is in hand.
    Globe(Box<Globe>, Option<Whole>),
    Failed(String),
}

/// Where the planet comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Source {
    /// Its globe, kept beside the game's planets.
    Kept,
    /// The planet in hand (the start page's): its globe taken in seconds.
    Hand,
    /// Made here, about a minute.
    Made,
}

/// What a planet that must be made waits behind, until its turn comes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Behind {
    /// A planet the game or the page is making, which is made to its end.
    Another,
    /// The planet this view was making before, given up for this one: its next step is its last.
    LettingGo,
    /// Itself: left while it was being made, which went on.
    Itself,
}

/// The planet's making, on a thread of its own.
#[derive(Resource)]
struct Making {
    rx: Mutex<mpsc::Receiver<Made>>,
    began: Instant,
    /// How long it was paused in all, and since when it is.
    paused: Duration,
    paused_at: Option<Instant>,
    done: bool,
    from: Source,
    /// Whether it is known that the planet must be made, and has begun to be (`Made::Waits`, `Made::Begun`).
    turn: Option<bool>,
    behind: Behind,
}

impl Making {
    fn new(rx: mpsc::Receiver<Made>, from: Source) -> Making {
        Making { rx: Mutex::new(rx), began: Instant::now(), paused: Duration::ZERO, paused_at: None, done: false, from, turn: None, behind: Behind::Another }
    }

    /// How long it has been at it, without the time it was paused.
    fn secs(&self) -> f32 {
        let held = self.paused + self.paused_at.map_or(Duration::ZERO, |t| t.elapsed());
        self.began.elapsed().saturating_sub(held).as_secs_f32()
    }

    /// The clock stopped while the view is paused.
    fn clock(&mut self, paused: bool) {
        match (paused, self.paused_at) {
            (true, None) => self.paused_at = Some(Instant::now()),
            (false, Some(t)) => {
                self.paused += t.elapsed();
                self.paused_at = None;
            }
            _ => {}
        }
    }
}

/// The planet this view is making, by its name, and the hold on it, for as long as it is being
/// made, whether or not the view is still open on it.
static OURS: Mutex<Option<(String, Hold)>> = Mutex::new(None);

/// The planet `name` must be made, and is the one this view makes from now on: the one it was
/// making before is given up. (Until 22 December 2026 it was made to its end, and the planet
/// asked for waited minutes for it behind a black screen; Lexi 214.) The same planet asked for
/// again, left while it was being made, goes on under the hold it has.
fn take_over(name: &str) -> (Behind, Hold) {
    let mut ours = OURS.lock().unwrap_or_else(|e| e.into_inner());
    let behind = match ours.as_ref() {
        Some((n, hold)) if n == name && !hold.stopped() => return (Behind::Itself, hold.clone()),
        Some((_, hold)) => {
            hold.stop();
            Behind::LettingGo
        }
        None => Behind::Another,
    };
    let hold = Hold::default();
    *ours = Some((name.to_string(), hold.clone()));
    (behind, hold)
}

/// No longer being made here, however its making ended (`OURS`).
struct Over(Hold);

impl Drop for Over {
    fn drop(&mut self) {
        let mut ours = OURS.lock().unwrap_or_else(|e| e.into_inner());
        if ours.as_ref().is_some_and(|(_, h)| h.same(&self.0)) {
            *ours = None;
        }
    }
}

/// The threads this view's planets are made on: as many as the machine has, a step behind the
/// window's (`threads::behind`) and apart from rayon's own, which the view lays the film and
/// the flat map on. On those same threads the maker, who asks for all of them, kept the view
/// waiting: the film stood still and the flat map did not come (Lexi 214: "I can't tell if Flat
/// map isn't working for me at all or if it's just slow").
fn makers() -> &'static rayon::ThreadPool {
    static POOL: OnceLock<rayon::ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads::processors())
            .thread_name(|i| format!("the planet {i}"))
            .start_handler(|_| threads::behind())
            .build()
            .expect("the planet's threads")
    })
}

/// How much of the time the view lays the film's pictures, or paints them flat, while a planet is
/// made: it goes before the making (`makers`), and laid one after another without a rest, as they
/// were until 22 December 2026, they took half the machine from it: an era of planet 482 took 13 to
/// 20 s on four threads where it takes 8 with no film shown, and 8 to 9 with the film at this share.
const DRAWING: f32 = 0.5;

/// When the next picture may be begun, the last having taken `took`: at once where no planet is
/// being made, or it is paused.
fn rest_after(view: &View, took: Duration) -> Option<Instant> {
    (view.hold.is_some() && !view.paused).then(|| Instant::now() + took.mul_f32(1.0 / DRAWING - 1.0))
}

/// The last step's share of an era's time, the era's wear and climate in it: 3.5 of the 7.3 s
/// an era of planet 7 took on four threads (22 December 2026).
const LAST_STEP: f32 = 0.48;

/// How much of the plates' making is done after step `step` of `steps` of era `era` (from 0) of `eras`.
fn plates_done(era: usize, eras: usize, step: usize, steps: usize) -> f32 {
    let of_era = if step >= steps { 1.0 } else { (1.0 - LAST_STEP) * step as f32 / (steps - 1).max(1) as f32 };
    (era as f32 + of_era) / eras.max(1) as f32
}

/// Whoever watches the plates move for the view: the start sent as it comes, then each era's
/// pictures once the era is done, its wear shared out over them, and after every step how far
/// the plates are.
fn watch_plates(tx: mpsc::Sender<Made>) -> impl Fn(Shot) + Send + 'static {
    let era: Mutex<Vec<Shot>> = Mutex::default();
    let grid: OnceLock<Grid> = OnceLock::new();
    move |shot| {
        if shot.turn.is_none() {
            let _ = tx.send(Made::Start(Box::new(shot)));
            return;
        }
        let whole = shot.step == shot.steps;
        let _ = tx.send(Made::Plates(plates_done(shot.era, shot.eras, shot.step, shot.steps)));
        let Ok(mut so_far) = era.lock() else { return };
        so_far.push(shot);
        if whole {
            let mut era = std::mem::take(&mut *so_far);
            let grid = grid.get_or_init(|| Grid::new(((era[0].frame.height_m.len() / 6) as f64).sqrt().round() as usize, 1.0));
            film::share_wear(grid, &mut era);
            let _ = tx.send(Made::Era(era));
        }
    }
}

/// The globe of a planet made and worn: the game's own region found on it
/// and everything the view draws read from it. Kept beside the game's planets.
fn globe_of(p: &Planet, w: &Worn, file: &Result<PathBuf, String>) -> Globe {
    isostate_globe::progress::say("the game's region");
    let home = isostate_globe::flat::played(p, w).map(|(a, _)| (a.lat.to_degrees(), a.lon.to_degrees()));
    isostate_globe::progress::say("the layers");
    let g = Globe::of(p, w, home);
    if let Ok(f) = file
        && let Err(e) = globe::keep(f, &g)
    {
        eprintln!("the planet's globe was not kept in {}: {e}", f.display());
    }
    g
}

/// The planet, read in turn from where its globe is kept (beside the game's
/// planets, or carried by a release: `set_carried_dir`); from the planet in
/// hand (the start page's), its film sent at once and its globe taken in
/// seconds; or made, and given to the hand. A planet left before it is made
/// is made all the same, given to the hand and kept, and what it sends falls
/// on a closed channel; unless the view is asked to make another, for which it
/// is given up (`take_over`).
///
/// A globe read from its file has no planet behind it, and none is made: a
/// region picked on it reads its key grounds from the globe itself
/// (`Globe::grounds`), and Start here has the game make the planet as it
/// makes any it has not kept, on the loading screen.
fn start_making(ask: &Ask) -> Making {
    let (tx, rx) = mpsc::channel();
    let ask = ask.clone();
    let own = ask.name().map(|n| globe::path(&globeland::cache_dir(), &n));
    let carried = ask.name().ok().and_then(|n| carried_globe(&n));
    let kept = !ask.fresh && (own.as_ref().is_ok_and(|f| f.is_file()) || carried.is_some());
    let file = own;
    let hand = || if ask.fresh { None } else { globeland::whole_in_hand(ask.seed, &ask.globe) };
    let from = if kept {
        Source::Kept
    } else if hand().is_some() {
        Source::Hand
    } else {
        Source::Made
    };
    // (taken over here and not on the thread, so that of two asked for quickly the last one stands)
    let name = ask.name().unwrap_or_default();
    let taken = (from == Source::Made).then(|| take_over(&name));
    let _ = std::thread::Builder::new().name("the planet".into()).spawn(move || {
        let hand = || if ask.fresh { None } else { globeland::whole_in_hand(ask.seed, &ask.globe) };
        // its own kept globe first, then the release's, read where it lies and never touched
        let read = || {
            let own = file.as_ref().ok().filter(|f| f.is_file()).and_then(|f| globe::read(f));
            own.or_else(|| carried.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| globe::from_bytes(&b)))
        };
        if kept && let Some(g) = read() {
            let _ = tx.send(Made::Globe(Box::new(g), hand()));
            return;
        }
        let from_hand = |w: Whole| {
            let _ = tx.send(Made::Film(Film::of(&w.0)));
            let g = globe_of(&w.0, &w.1, &file);
            let _ = tx.send(Made::Globe(Box::new(g), Some(w)));
        };
        if let Some(w) = hand() {
            from_hand(w);
            return;
        }
        // (a kept globe that could not be read is made after all)
        let (behind, hold) = taken.unwrap_or_else(|| take_over(&name));
        let s = match ask.globe.settings() {
            Ok(s) => s,
            Err(e) => {
                drop(Over(hold));
                let _ = tx.send(Made::Failed(e));
                return;
            }
        };
        // one planet made at a time in the program: the page's map may be making this one
        let _ = tx.send(Made::Waits(behind, hold.clone()));
        let _turn = globeland::making_turn();
        // (over before the turn is let go: whoever comes next finds nothing of ours being made)
        let _over = Over(hold.clone());
        if hold.stopped() {
            return;
        }
        isostate_globe::progress::say("the plates");
        let _ = tx.send(Made::Begun);
        if let Some(w) = hand() {
            from_hand(w);
            return;
        }
        MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let make = || {
            // the plates watched as they move: a picture after every step, the planet the same to the bit
            isostate_globe::progress::watch(watch_plates(tx.clone()));
            let p = isostate_globe::make(ask.seed, &s);
            let _ = tx.send(Made::Film(Film::of(&p)));
            isostate_globe::progress::say("the rivers' wear");
            // the land watched as it is worn: a picture after every step, the planet the same to the bit
            let shots = tx.clone();
            shown::watch(RIVER_SHOWN_Q, move |shot| {
                let _ = shots.send(Made::Wear(Box::new(shot)));
            });
            let w = isostate_globe::wear(&p);
            let whole: Whole = Arc::new((p, w));
            globeland::give_to_hand(ask.seed, &ask.globe, whole.clone());
            let g = globe_of(&whole.0, &whole.1, &file);
            let _ = tx.send(Made::Globe(Box::new(g), Some(whole)));
        };
        let made = makers().install(|| hold.under(make));
        isostate_globe::progress::unwatch();
        shown::unwatch();
        if made.is_none() {
            isostate_globe::progress::say("");
        }
    });
    Making::new(rx, from)
}

static CARRIED: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Look in `dir` too for a planet's globe before one is made: the folder of
/// planets a release carries beside the program (docs/RELEASING.md), as the
/// core looks there for its regions (`globeland::set_carried_dir`). A carried
/// globe is read where it lies, and only under the name this view gives it
/// (`globe::path`): one made by other code is not found.
pub fn set_carried_dir(dir: PathBuf) {
    if let Ok(mut d) = CARRIED.lock() {
        *d = Some(dir);
    }
}

/// The carried globe of the planet named `planet`, if a release carries it.
fn carried_globe(planet: &str) -> Option<PathBuf> {
    let dir = CARRIED.lock().ok().and_then(|d| d.clone())?;
    Some(globe::path(&dir, planet)).filter(|p| p.is_file())
}

/// What a release carries of planet `seed` under the knobs `g` (the viewer's `carried.rs`), from
/// one making of the planet: its region where `g` puts it, laid flat as the game lays one it makes
/// (`globeland::area`) and as the game keeps it (`globeland::to_bytes`), and its globe, so that the
/// first game and the first visit to the globe open at once.
pub fn make_carried(seed: u64, g: &GlobeParams) -> Result<(Vec<u8>, Globe), String> {
    let s = g.settings()?;
    let p = isostate_globe::make(seed, &s);
    let w = isostate_globe::wear(&p);
    let a = globeland::chosen(&p, &w, g.at()).ok_or_else(|| format!("planet {seed} has no area of 240 by 168 km that is half land"))?;
    let area = globeland::Area::from_flat(&p, &w, &isostate_globe::flat::hand_over(&p, &w, &a, &isostate_globe::flat::Frame::CORE_GLOBE));
    Ok((globeland::to_bytes(&area), globe_of(&p, &w, &Err(String::new()))))
}

/// The land as the rivers wear it, after the step last sent (`Made::Wear`).
#[derive(Clone, Debug)]
pub struct Wearing {
    /// Which picture of the wear this is, from 1.
    pub count: usize,
    /// The grid of the wear and the step on it, from 1, and of how many.
    pub grid: (usize, usize),
    pub step: (usize, usize),
    pub ice_age: bool,
    /// The worn heights on the film's grid, and the plates' today.
    pub frame: Arc<globe::Frame>,
    pub rivers: Arc<Vec<shown::River>>,
}

/// Where each of the wear's three grids begins, as a share of the wear's time,
/// and where the third ends: the rest is the climate and the water on the worn
/// land. Measured on planet 7 (the wear example, 21 December 2026).
const GRIDS: [f32; 4] = [0.0, 0.047, 0.317, 0.84];

/// The plates' share of the planet's making, measured with `GRIDS`: 159 of
/// the 430 processor seconds.
const PLATES: f32 = 0.37;

/// How far a making is with `done` of its plates' time gone, 0 to 1 both.
fn plates_share(done: f32) -> f32 {
    0.02 + (PLATES - 0.02) * done
}

impl Wearing {
    /// How much of the wear's time has gone, 0 to 1.
    pub fn share(&self) -> f32 {
        let (g, of) = self.grid;
        let done = self.step.0 as f32 / self.step.1.max(1) as f32;
        if of == 3 {
            let k = g.clamp(1, 3) - 1;
            GRIDS[k] + (GRIDS[k + 1] - GRIDS[k]) * done
        } else {
            GRIDS[3] * (g.saturating_sub(1) as f32 + done) / of.max(1) as f32
        }
    }

    /// Whether the last step is done, and the climate and the water are being worked out on the worn land.
    pub fn over(&self) -> bool {
        self.grid.0 >= self.grid.1 && self.step.0 >= self.step.1
    }
}

/// How far a planet's making has gone, 0 to 1, by what it says
/// (`isostate_globe::progress::now`) and the wear's step last seen, where the
/// wear is watched: each era or grid is said as it begins, so unwatched its
/// share is filled once the next is said.
pub fn making_share(said: &str, wear: Option<&Wearing>) -> f32 {
    let of = |s: &str| -> Option<(f32, f32)> {
        let tail = s.rsplit(", ").next()?;
        let mut w = tail.split_whitespace();
        let (_, i, _, n) = (w.next()?, w.next()?.parse::<f32>().ok()?, w.next()?, w.next()?.parse::<f32>().ok()?);
        Some((i, n.max(1.0)))
    };
    if said.starts_with("the plates") {
        plates_share(of(said).map_or(0.0, |(i, n)| (i - 1.0).max(0.0) / n))
    } else if said.starts_with("the rivers' wear") {
        let begun = of(said).map_or(0.0, |(i, n)| if n == 3.0 { GRIDS[(i as usize).clamp(1, 3) - 1] } else { (i - 1.0).max(0.0) / n });
        PLATES + (0.97 - PLATES) * begun.max(wear.map_or(0.0, |w| w.share()))
    } else if said.is_empty() {
        0.0
    } else {
        0.97
    }
}

/// What a planet's making is doing, in the words of its card, from what it says and the wear last seen.
pub fn making_words(said: &str, wear: Option<&Wearing>) -> String {
    match wear {
        _ if said.is_empty() => "Starting".into(),
        Some(w) if said.starts_with("the rivers' wear") && w.over() => "Climate and water on the worn land".into(),
        Some(w) if said.starts_with("the rivers' wear") => {
            format!("Rivers wearing the land · grid {} of {}, step {} of {}{}", w.grid.0, w.grid.1, w.step.0, w.step.1, if w.ice_age { " · ice age, sea lower" } else { "" })
        }
        _ if said.starts_with("the rivers' wear") => said.replacen("the rivers' wear", "Rivers wearing the land", 1).replacen(", ", " · ", 1),
        _ if said.starts_with("the plates") => said.replacen("the plates", "Plates moving", 1).replacen(", ", " · ", 1),
        _ => {
            let mut c = said.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
        }
    }
}

/// What a making's card says while the planet waits for its turn.
const WAITS: &str = "Waiting for another planet to be done";

/// How long a planet read from its file, or laid out from the hand, may take before a card says
/// it is being opened, s: most are there before anyone could read it.
const OPENING_S: f32 = 0.4;

/// What is going on, as the making's card tells one thing from another (Lexi 214: "it being clear
/// when it's thinking because of something you pressed vs thinking because it's creating a planet").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    /// A planet made before is being opened: some seconds, with nothing to say how far it is.
    Opening,
    /// A new planet is being made here: minutes, and it can be paused.
    Creating,
    /// The same, paused, or about to be.
    Paused,
    /// The planet is there, and made again behind it for the region picked (`ahead`).
    Region,
}

/// What the making's card says: what is going on, its words, how far the making has gone (0 to
/// 1), and for how long, s; with no clock where the planet is made behind a globe that is there
/// already, for the region picked on it (`ahead`).
#[derive(Clone, Debug, PartialEq)]
pub struct MakingSays {
    pub doing: Doing,
    pub words: String,
    pub share: f32,
    pub secs: Option<u32>,
}

impl MakingSays {
    fn heading(&self, planet: u64) -> String {
        match self.doing {
            Doing::Opening => format!("Opening planet {planet}"),
            Doing::Creating => format!("Creating planet {planet}"),
            Doing::Paused => format!("Planet {planet} paused"),
            Doing::Region => "Preparing region".into(),
        }
    }

    /// How far it is, in figures, and for how long it has been at it.
    fn figures(&self) -> String {
        let percent = format!("{}%", (100.0 * self.share).round() as u32);
        match (self.doing, self.secs) {
            (Doing::Opening, _) => String::new(),
            (_, Some(s)) if s >= 60 => format!("{percent} · {} min {:02} s", s / 60, s % 60),
            (_, Some(s)) => format!("{percent} · {s} s"),
            (_, None) => percent,
        }
    }
}

/// What has to be laid again.
#[derive(Default, Clone, Copy)]
struct Redo {
    colours: bool,
    relief: bool,
    film: bool,
    lines: bool,
    legend: bool,
}

impl Redo {
    fn all() -> Redo {
        Redo { colours: true, relief: true, film: true, lines: true, legend: true }
    }
}

/// A region picked on the globe.
#[derive(Clone, Debug)]
pub struct Region {
    /// Where the click put it, degrees north and east.
    pub asked: (f64, f64),
    /// The region the game will play: there, or moved to the nearest place
    /// with land and sea (`globeland::chosen_by`); None where none will do.
    pub area: Option<Frame>,
    /// What it holds, a few lines.
    pub facts: Vec<String>,
    /// The key grounds it lacks, in a line, read from the globe at the pick
    /// (`key_grounds_of`); None where no region will do.
    pub grounds: Option<String>,
}

/// How far from its floor the globe's reading of a key ground is sure, as a
/// share of the floor: below the first the region lacks it, above the
/// second it holds it, and between the two it holds little, which the game
/// may find enough to mine or not. Over 160 regions of planets 7, 1, 2 and 3
/// (20 December 2026, `examples/grounds_agree.rs`) the globe said what the
/// game finds at 157; the three it missed, each a ground at its floor, are
/// in the band, with six more. Outside it the card was never wrong: 36
/// grounds lacking and 915 held, a ground at a time.
pub const LITTLE: (f64, f64) = (0.5, 1.5);

/// The key grounds a region lacks and those it holds little of, by their
/// words, from each one's greatest field over the region (`key_grounds_of`)
/// against its floor (`LITTLE`).
pub fn grounds_words(fields: &[f64; globeland::KEY_N]) -> (Vec<&'static str>, Vec<&'static str>) {
    let (mut lacks, mut little) = (Vec::new(), Vec::new());
    for ((word, ground), &f) in globeland::KEY_GROUNDS.iter().zip(fields) {
        let floor = isostate_core::prospect::floor_of(ground);
        if f < LITTLE.0 * floor {
            lacks.push(*word);
        } else if f <= LITTLE.1 * floor {
            little.push(*word);
        }
    }
    (lacks, little)
}

/// The line of a region's key grounds: those it lacks, a warning; those it
/// holds little of, a caution; or that it holds all six.
pub fn grounds_line(lacks: &[&str], little: &[&str]) -> String {
    let mut out = Vec::new();
    if !lacks.is_empty() {
        out.push(format!("lacks {}: goods that need {} can never be made here", lacks.join(", "), if lacks.len() == 1 { "it" } else { "them" }));
    }
    if !little.is_empty() {
        out.push(format!("{} {}: perhaps too little to mine", if out.is_empty() { "little" } else { "Little" }, little.join(", ")));
    }
    if out.is_empty() { "holds all six key grounds: iron, coal, copper, salt, clay, limestone".to_string() } else { out.join(". ") }
}

/// What the view shows.
#[derive(Resource)]
pub struct View {
    pub globe: Option<Arc<Globe>>,
    pub film: Option<Arc<Film>>,
    /// The land as the rivers wear it, while the planet is being made here.
    pub wear: Option<Wearing>,
    /// What the making's card says, while the planet is being made here (`ui::making`).
    pub making: Option<MakingSays>,
    whole: Option<Whole>,
    pub layer: Layer,
    pub factor: f32,
    /// Where on the timeline, in the film's pictures: 0 the planet's start,
    /// each whole number a picture (the end of an era, or of a step of one
    /// where the plates were watched as they moved), the film's last the
    /// plates' today; an era past it, the land as the rivers and the ice wore
    /// it (`today`).
    pub time: f32,
    pub playing: bool,
    pub rivers: bool,
    pub region: Option<Region>,
    /// What the planet's making last said, or what went wrong.
    pub said: String,
    redo: Redo,
    /// Whether the film has been shown through once while the planet was made.
    played_once: bool,
    /// A guest leaving, and what it chose: `leave` takes the view away at the frame's end.
    leaving: Option<PlanetDone>,
    /// The start chosen beside the region (`Ask::starts`).
    pub start: usize,
    /// The knobs as the settings card has them, made only when Make planet is pressed.
    pub knobs: std::collections::BTreeMap<String, f64>,
    /// Whether the settings card is open, in place of the layers.
    pub settings_open: bool,
    /// Another planet asked for (its number, or Make planet): `remake` lays the view again for it.
    remake: Option<Ask>,
    /// The planet drawn flat, by latitude and longitude, in place of the globe (flat.rs).
    pub flat: bool,
    /// The view laid again for another planet, the camera kept where it looked (`Reopen`).
    camera_kept: bool,
    /// The flat map shows all it should: its layer, its rivers and the region picked
    /// (`flat::draw`, which paints it on a thread of its own).
    pub flat_drawn: bool,
    /// The flat map shows the film, or the land being worn, and covers the globe (`flat::draw`).
    film_flat: bool,
    /// The flat map was asked for and no map of this planet is painted yet: the globe still shows
    /// (`flat::draw`), and a note beside the button says the map is being drawn.
    pub flat_coming: bool,
    /// The hold on the planet's making, while it is being made here.
    hold: Option<Hold>,
    /// The making paused, and the film with it (`pause`).
    pub paused: bool,
    /// How much of the plates' making is done, 0 to 1 (`Made::Plates`).
    plates: f32,
    pace: Pace,
    /// The planet's number being typed, as far as it is (`ui::typing`).
    pub typing: Option<String>,
    /// Another planet's number, chosen while the making is paused: made when Make planet is
    /// pressed, as the settings are.
    pub number: Option<u64>,
    /// Every card put out of sight by Tab, the globe or the flat map alone left (`ui::out_of_sight`).
    pub hidden: bool,
}

/// The film's pace while the plates still move: an era's pictures come all at once, as often as
/// the making is done with one, and are played over as long as the next takes.
#[derive(Clone, Copy, Debug, Default)]
struct Pace {
    /// How long an era takes to come, by the last few, and how long ago the last did, s (the
    /// pauses left out).
    era_s: f32,
    since: f32,
    /// How fast the film goes, pictures a second.
    speed: f32,
}

/// How far behind an era's coming the film still has pictures of the last to show, as a share of
/// an era's time and at least s: an era somewhat slower than the last must not stand it still.
const SPARE: (f32, f32) = (0.2, 1.2);

/// The least time the pictures in hand are spread over once the next era is overdue, as a share
/// of that: the film slows towards the last of them and does not stop at it.
const OVERDUE: f32 = 0.5;

/// How quickly the film takes up another speed, s: an era come early or late is not seen as a jolt.
const TAKE_UP_S: f32 = 0.5;

impl Pace {
    /// An era's pictures came.
    fn came(&mut self) {
        self.era_s = if self.era_s == 0.0 { self.since } else { 0.5 * (self.era_s + self.since) };
        self.since = 0.0;
    }

    /// The film's step over `dt` s with `left` pictures in hand, no faster than `most` pictures a
    /// second: `next` where another era is still to come after them.
    fn step(&mut self, dt: f32, left: f32, most: f32, next: bool) -> f32 {
        let spare = (self.era_s * SPARE.0).max(SPARE.1);
        let over = (self.era_s + spare - self.since).max(spare * OVERDUE);
        let want = if next { (left / over).min(most) } else { most };
        self.speed += (want - self.speed) * (1.0 - (-dt / TAKE_UP_S).exp());
        (self.speed * dt).min(left)
    }
}

impl View {
    /// Whether the planet itself is in hand, and not its globe alone: a region picked is laid flat and
    /// kept from it, so that the game begun there opens at once (`ready_to_play`).
    pub fn has_whole(&self) -> bool {
        self.whole.is_some()
    }

    fn new() -> View {
        View {
            globe: None,
            film: None,
            wear: None,
            making: None,
            whole: None,
            layer: Layer::Ground,
            factor: mesh::FACTOR_DEFAULT,
            time: 0.0,
            playing: false,
            rivers: true,
            region: None,
            said: String::new(),
            redo: Redo::default(),
            played_once: false,
            leaving: None,
            start: 0,
            knobs: Default::default(),
            settings_open: false,
            remake: None,
            flat: false,
            camera_kept: false,
            flat_drawn: false,
            film_flat: false,
            flat_coming: false,
            hold: None,
            paused: false,
            plates: 0.0,
            pace: Pace::default(),
            typing: None,
            number: None,
            hidden: false,
        }
    }

    /// Whether the planet shown is being made here and can be paused.
    pub fn being_made(&self) -> bool {
        self.hold.is_some()
    }

    /// The timeline's end: the land as worn today, an era past the plates' today.
    pub fn today(&self) -> f32 {
        self.film.as_ref().map_or(0.0, |f| (f.total + f.per_era).saturating_sub(1) as f32)
    }

    /// Whether the worn land is shown, and not a frame of the film.
    pub fn at_today(&self) -> bool {
        self.globe.is_some() && self.time >= self.today() - 0.001
    }

    /// The plates' today on the timeline: the film's last picture.
    fn plates_today(&self) -> f32 {
        self.film.as_ref().map_or(0.0, |f| f.total.saturating_sub(1) as f32)
    }

    /// How far along the timeline there is anything to show: today once the
    /// planet is made; the plates' newest picture while they move; and between
    /// the two, as far into the timeline's last era as the wear has gone.
    pub fn reach(&self) -> f32 {
        let Some(f) = &self.film else { return 0.0 };
        if self.globe.is_some() {
            self.today()
        } else if !f.done() {
            f.frames.len().saturating_sub(1) as f32
        } else {
            self.plates_today() + f.per_era as f32 * self.wear.as_ref().map_or(0.0, |w| w.share())
        }
    }

    /// The land as the rivers wear it, where that is what is shown: the
    /// timeline past the plates' today while the planet is not done.
    pub fn wear_shown(&self) -> Option<&Wearing> {
        let past = self.film.as_ref().is_some_and(|f| f.done()) && self.time > self.plates_today() + 1e-4;
        self.wear.as_ref().filter(|_| self.globe.is_none() && past)
    }

    /// The words for a place on the timeline.
    pub fn when(&self) -> String {
        let Some(f) = &self.film else { return String::new() };
        if self.at_today() {
            return "Today, worn by the rivers and the ice".into();
        }
        if self.wear_shown().is_some() {
            return "Today's land, being worn by the rivers and the ice".into();
        }
        // the picture nearest: between two the crust is on its way from one to the next (`draw_film`)
        let last = f.total.saturating_sub(1);
        let shown = (self.time.max(0.0).round() as usize).min(last);
        let ago = f.myr_ago(shown).round() as i64;
        let (era, step, eras) = (shown / f.per_era, shown % f.per_era, last / f.per_era);
        if shown == last {
            "Today, as the plates left it, before the rivers and the ice".into()
        } else if shown == 0 {
            format!("{ago} million years ago: the planet's start")
        } else if step == 0 {
            format!("{ago} million years ago: the end of era {era} of {eras}")
        } else {
            format!("{ago} million years ago: era {} of {eras}, step {step} of {}", era + 1, f.per_era)
        }
    }
}

/// Everything the planet's view spawns, so that leaving it takes it all away.
#[derive(Component)]
pub struct Part;

/// A plain ball where the planet will be, until there is a picture of it: the page was black
/// until then, and could not be told from one that had stopped (Lexi 214).
#[derive(Component)]
struct Blank;

#[derive(Component)]
struct TodayFace;

#[derive(Component)]
struct FilmFace;

#[derive(Component)]
struct Rivers;

/// The rivers of the land being worn (`View::wear_shown`).
#[derive(Component)]
struct WearRivers;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Outline {
    /// Where the game puts the region.
    Home,
    /// Where it was picked.
    Picked,
}

#[derive(Component)]
pub struct PlanetCam;

/// The meshes' handles and what the film reads its grid by.
#[derive(Resource, Default)]
struct Handles {
    today: Vec<Handle<Mesh>>,
    film: Vec<Handle<Mesh>>,
    film_stencils: Arc<Vec<([u32; 4], [f32; 4])>>,
    /// The film's grid, that its crust is moved on.
    film_ways: Option<Arc<film::Ways>>,
    /// Each film point's way out from the middle, in Bevy's axes.
    film_dirs: Arc<Vec<Vec3>>,
    /// The film's frame being laid on a thread (`draw_film`), and the one last laid.
    film_job: Option<Mutex<mpsc::Receiver<(FilmLaid, Duration)>>>,
    film_laid: Option<FilmKey>,
    /// When the next may be begun (`rest_after`).
    film_rest: Option<Instant>,
    ground: Handle<StandardMaterial>,
    lines: Handle<StandardMaterial>,
    rivers: Option<Handle<Mesh>>,
    wear_rivers: Option<Handle<Mesh>>,
    outlines: Vec<(Outline, Handle<Mesh>)>,
}

/// The camera, turned round the planet: where it looks from, and how far.
#[derive(Resource, Clone, Copy)]
pub struct Orbit {
    /// Degrees north and east of the point it looks down on.
    pub lat: f32,
    pub lon: f32,
    /// Its distance from the planet's middle, in planet radii.
    pub dist: f32,
    /// Where it is going: it eases there.
    pub to: (f32, f32, f32),
}

impl Orbit {
    fn at(lat: f32, lon: f32, dist: f32) -> Orbit {
        Orbit { lat, lon, dist, to: (lat, lon, dist) }
    }

    fn transform(&self) -> Transform {
        let p = mesh::to_bevy(from_lat_lon((self.lat as f64).to_radians(), (self.lon as f64).to_radians())) * self.dist;
        Transform::from_translation(p).looking_at(Vec3::ZERO, Vec3::Y)
    }
}

pub const DIST_MIN: f32 = 1.12;
pub const DIST_MAX: f32 = 6.0;

/// The pointer's press: where it went down, and whether it has moved enough
/// to be a turn of the globe and not a click on it.
#[derive(Resource, Default)]
struct Press {
    down: Option<Vec2>,
    turned: bool,
}

/// Whether the pointer is over the view's cards.
#[derive(Resource, Default)]
pub struct OverUi(pub bool);

/// The planet's view as a plugin. It does nothing until an `Ask` is put in
/// the world; then it makes or reads the planet and draws it.
pub struct PlanetPlugin;

impl Plugin for PlanetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Handles>()
            .init_resource::<Press>()
            .init_resource::<ui::CanMake>()
            .init_resource::<OverUi>()
            .init_resource::<Busy>()
            .add_message::<PlanetDone>()
            .add_systems(Update, (enter, receive, ui::over_ui, input, ui::typing, turn_slowly, ui::buttons, ui::timeline_click, advance, draw_today, draw_film, draw_lines, ease_camera, ui::texts, ui::making, ui::legend, ui::out_of_sight, busy, leave).chain().run_if(resource_exists::<Ask>))
            // (the flat map after the globe's own drawing; another planet asked for is laid last)
            // (the flat map's drawing runs with no view too: it lets go of what it painted from)
            .add_systems(Update, flat::draw.after(leave))
            .add_systems(Update, (flat::click, ui::settings, ui::number, ui::grounds_and_keys, ui::can_make, remake).chain().after(flat::draw).run_if(resource_exists::<Ask>))
            .add_systems(Update, ahead.after(leave).run_if(resource_exists::<Ask>));
    }
}

/// The dark the globe hangs in.
pub const SPACE: Color = Color::srgb(0.035, 0.04, 0.06);

/// The first frame with an `Ask`: the camera, the light, the cards, and the
/// planet's making begun. The space behind the globe and the light on it are
/// the camera's own (`Camera::clear_color`, `AmbientLight`), so a host's
/// `ClearColor` and `GlobalAmbientLight` are never touched. A `Making` put in
/// the world before the `Ask` is read in place of the planet's (the tests').
#[allow(clippy::too_many_arguments)]
fn enter(mut commands: Commands, ask: Res<Ask>, view: Option<Res<View>>, making: Option<Res<Making>>, host_font: Option<Res<HostFont>>, mut fonts: ResMut<Assets<Font>>, mut handles: ResMut<Handles>, mut mats: ResMut<Assets<StandardMaterial>>, target: Option<Res<shots::Target>>, reopen: Option<Res<Reopen>>, mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>) {
    if view.is_some() {
        return;
    }
    let font = host_font.map_or_else(|| fonts.add(Font::from_bytes(FREDOKA.to_vec())), |h| h.0.clone());
    commands.insert_resource(ui::UiFont(font.clone()));
    // (what a region can make is read again: a game may have made its land since the globe was last open)
    commands.insert_resource(ui::CanMake::default());
    // a view laid again for another planet looks where the last one looked, from as far
    let orbit = reopen.as_ref().and_then(|r| r.orbit).map_or(Orbit::at(20.0, 0.0, 3.2), |o| Orbit::at(o.to.0, o.to.1, o.to.2));
    let mut cam = commands.spawn((
        Part,
        PlanetCam,
        Camera3d::default(),
        // (a guest's camera drawn after its host's, which the host turns off while it is open)
        Camera { clear_color: ClearColorConfig::Custom(SPACE), order: if ask.guest { 1 } else { 0 }, ..default() },
        AmbientLight { color: Color::srgb(0.85, 0.88, 1.0), brightness: 700.0, ..default() },
        Msaa::Sample4,
        Projection::Perspective(PerspectiveProjection { fov: 30f32.to_radians(), near: 0.01, far: 100.0, ..default() }),
        orbit.transform(),
    ));
    // a guest's cards are laid on its own camera (`ui::spawn`), and the host's stay on the host's
    if !ask.guest {
        cam.insert(IsDefaultUiCamera);
    }
    if let Some(t) = &target {
        cam.insert(RenderTarget::Image(t.0.clone().into()));
    }
    // the light comes from over the viewer's left shoulder, wherever the globe is turned
    cam.with_children(|c| {
        c.spawn((DirectionalLight { illuminance: 9_000.0, shadow_maps_enabled: false, ..default() }, Transform::default().looking_to(Vec3::new(0.55, -0.45, -1.0), Vec3::Y)));
    });
    let cam = cam.id();
    commands.insert_resource(orbit);
    handles.ground = mats.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.92, reflectance: 0.15, ..default() });
    handles.lines = mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, ..default() });
    // (coloured by its points and in the film's own material, so that by the time the film comes
    // the card has made ready what draws it, and the ball does not give way to black)
    let mut ball = Sphere::new(0.995).mesh().ico(40).expect("a ball");
    ball.remove_attribute(Mesh::ATTRIBUTE_UV_0);
    ball.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.025f32, 0.033, 0.055, 1.0]; ball.count_vertices()]);
    commands.spawn((Part, Blank, Mesh3d(meshes.add(ball)), MeshMaterial3d(handles.ground.clone()), Transform::default()));
    let flat_image = flat::blank(&mut images);
    ui::spawn(&mut commands, &font, cam, ask.guest, ask.watch, &ask.starts, flat_image);
    let mut v = View::new();
    v.said = "the planet: looking for it".into();
    v.start = ask.start.min(ask.starts.len().saturating_sub(1));
    v.knobs = ask.globe.knobs.clone();
    if let Some(r) = reopen {
        (v.flat, v.settings_open, v.camera_kept) = (r.flat, r.settings_open, r.orbit.is_some());
        commands.remove_resource::<Reopen>();
    }
    commands.insert_resource(v);
    if making.is_none() {
        commands.insert_resource(start_making(&ask));
    }
}

/// Whether the view is busy (`Busy`): the film playing, or the planet not in yet; and not once
/// its making stands paused.
fn busy(view: Option<Res<View>>, making: Option<Res<Making>>, mut busy: ResMut<Busy>) {
    let stands = view.as_ref().is_some_and(|v| v.paused && v.hold.as_ref().is_some_and(|h| h.stands()));
    let now = Busy(view.is_some_and(|v| v.playing) || (making.is_some_and(|m| !m.done) && !stands));
    busy.set_if_neq(now);
}

/// A guest leaving (`View::leaving`): its `PlanetDone` written, and everything
/// of its own taken away, so that the host's world is as it was before the
/// `Ask`: every `Part` despawned (and what each holds), `Ask`, `View`,
/// `Making`, `Orbit` and the font removed, the meshes' handles let go. A
/// planet still being made on its thread is made to its end all the same, and
/// given to the hand and kept (`start_making`).
#[allow(clippy::too_many_arguments)]
fn leave(world: &mut World) {
    let Some(mut d) = world.get_resource::<View>().and_then(|v| v.leaving.clone()) else { return };
    if let Some(ask) = world.get_resource::<Ask>() {
        (d.seed, d.globe) = (ask.seed, ask.globe.clone());
    }
    world.write_message(d);
    take_away(world);
}

/// Another planet asked for in the view (its number stepped, or Make planet
/// with the settings turned): the view taken away and laid again for it, as
/// if it had been asked for so, the picture it draws into kept.
fn remake(world: &mut World) {
    let Some(ask) = world.get_resource_mut::<View>().and_then(|mut v| v.remake.take()) else { return };
    let target = world.remove_resource::<shots::Target>();
    let orbit = world.get_resource::<Orbit>().copied();
    let reopen = world.get_resource::<View>().map_or(Reopen { flat: false, settings_open: false, orbit: None }, |v| Reopen { flat: v.flat, settings_open: v.settings_open, orbit });
    take_away(world);
    if let Some(t) = target {
        world.insert_resource(t);
    }
    world.insert_resource(ask);
    world.insert_resource(reopen);
}

/// What a view laid again keeps of the one before it: the flat map or the
/// globe, the settings open or the layers, and where the camera looked from.
#[derive(Resource)]
struct Reopen {
    flat: bool,
    settings_open: bool,
    orbit: Option<Orbit>,
}

/// Another planet's number, from the clock, not this one (as the start page's Randomise draws one).
pub fn another_planet(this: u64) -> u64 {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() as u64);
    let seed = 1 + (nanos / 7 + this * 7_919) % 999;
    if seed == this { seed % 999 + 1 } else { seed }
}

/// The greatest number a planet has, as the start page takes it.
pub const MOST_PLANET: u64 = u32::MAX as u64;

/// The planet the view is on its way to: the number chosen while paused, or this one's.
pub fn chosen(view: &View, ask: &Ask) -> u64 {
    view.number.unwrap_or(ask.seed)
}

/// Planet `seed` chosen, by its number typed or stepped, or drawn at random: asked for at once,
/// with the settings as the card has them; but while the making is paused it is only chosen, as
/// the settings are, until Make planet is pressed (`make_chosen`).
pub fn choose_planet(view: &mut View, ask: &Ask, seed: u64) {
    let seed = seed.clamp(1, MOST_PLANET);
    if view.paused {
        view.number = (seed != ask.seed).then_some(seed);
    } else if seed != ask.seed {
        let knobs = view.knobs.clone();
        ask_again(view, ask, seed, knobs);
    }
}

/// Whether the card's planet is another than the one shown: its settings turned, or its number.
pub fn something_chosen(view: &View, ask: &Ask) -> bool {
    view.number.is_some() || view.knobs != ask.globe.knobs
}

/// Make planet: the planet of the number and the settings chosen.
pub fn make_chosen(view: &mut View, ask: &Ask) {
    if something_chosen(view, ask) {
        let (seed, knobs) = (chosen(view, ask), view.knobs.clone());
        ask_again(view, ask, seed, knobs);
    }
}

/// The making of the planet paused, its film with it, or both gone on with. The making stands
/// still after the step it is at, half a second or some seconds on, and then asks nothing of the
/// processor (`Hold`); nothing where no planet is being made here.
pub fn pause(view: &mut View, on: bool) {
    let Some(hold) = &view.hold else { return };
    if on {
        hold.wait();
    } else {
        hold.go();
    }
    view.paused = on;
    view.playing = !on && view.film.is_some();
}

/// The planet `seed` with the knobs `knobs` asked for in place of this one (`remake`).
pub fn ask_again(view: &mut View, ask: &Ask, seed: u64, knobs: std::collections::BTreeMap<String, f64>) {
    let mut a = ask.clone();
    a.seed = seed;
    a.globe.knobs = knobs;
    // (a region chosen on another planet means nothing on this one)
    (a.globe.lat, a.globe.lon) = (None, None);
    a.start = view.start;
    a.fresh = false;
    view.remake = Some(a);
}

/// Everything the view made taken away, so that its host's world is as it was
/// before the `Ask` (a guest leaving does this itself; a host takes a watched
/// view away with it). A planet still being made on its thread is made to
/// its end all the same, given to the hand and kept (`start_making`).
pub fn take_away(world: &mut World) {
    // (a planet left paused goes on: whoever waits for it would wait for good)
    if let Some(mut v) = world.get_resource_mut::<View>() {
        pause(&mut v, false);
    }
    let parts: Vec<Entity> = world.query_filtered::<Entity, With<Part>>().iter(world).collect();
    for e in parts {
        if let Ok(e) = world.get_entity_mut(e) {
            e.despawn();
        }
    }
    world.remove_resource::<Ask>();
    world.remove_resource::<View>();
    world.remove_resource::<Making>();
    world.remove_resource::<Orbit>();
    world.remove_resource::<ui::UiFont>();
    world.remove_resource::<shots::Target>();
    world.insert_resource(Handles::default());
    world.insert_resource(Press::default());
    world.resource_mut::<OverUi>().0 = false;
    world.resource_mut::<Busy>().set_if_neq(Busy(false));
}

/// Whether the globe of this planet can be shown at once: kept beside the
/// game's planets or carried by the release, or the planet in hand. One that
/// is none of these takes a minute or more to make.
pub fn at_hand(ask: &Ask) -> bool {
    let kept = ask.name().is_ok_and(|n| globe::path(&globeland::cache_dir(), &n).is_file());
    kept || ask.name().ok().and_then(|n| carried_globe(&n)).is_some() || globeland::whole_in_hand(ask.seed, &ask.globe).is_some()
}

/// Whether the view has its planet: the globe shown, or the making failed.
pub fn has_planet(view: &View) -> bool {
    view.globe.is_some() || view.said.starts_with("Could not create planet")
}

/// A watched view turns slowly by itself, 6 degrees a second, and lingers
/// where the region the game will play faces the viewer (`linger`): Stella, 21
/// December 2026: "love the loading screen spinning the world! It didn't show
/// the region I chose though".
fn turn_slowly(ask: Res<Ask>, time: Res<Time>, press: Res<Press>, view: Option<Res<View>>, mut orbit: ResMut<Orbit>) {
    if ask.watch && press.down.is_none() {
        let region = view.as_ref().and_then(|v| v.region.as_ref().and_then(|r| r.area.as_ref()).map(|a| a.lon.to_degrees() as f32).or_else(|| v.globe.as_ref().and_then(|g| g.home).map(|h| h.1 as f32)));
        let pace = region.map_or(1.0, |lon| linger(orbit.lon - lon));
        orbit.to.1 += 6.0 * pace * time.delta_secs();
        orbit.lon = orbit.to.1;
    }
}

/// The pace of a watched globe's turning with its region `off` degrees round
/// from the viewer: a fifth where the region faces the viewer, whole at its
/// back (picked by hand).
fn linger(off: f32) -> f32 {
    let s = (off.to_radians() / 2.0).sin();
    0.2 + 0.8 * s * s
}

/// The region picked, its middle rounded to a thousandth of a degree, as the
/// command line carries it; None with none picked, or none that will do.
pub fn picked_at(view: &View) -> Option<(f64, f64)> {
    view.region.as_ref().and_then(|r| r.area.as_ref()).map(|a| (round_to(a.lat.to_degrees(), 3), round_to(a.lon.to_degrees(), 3)))
}

/// A guest leaves with the region picked (Choose this region), or with none
/// (Back, and Escape with nothing picked).
pub fn leave_with(view: &mut View, picked: Option<(f64, f64)>, begin: bool) {
    view.leaving = Some(PlanetDone { picked, seed: 0, globe: GlobeParams::default(), start: view.start, begin });
}

/// What the planet's making has sent: the film first, then the land as it is worn, then the globe.
#[allow(clippy::too_many_arguments)]
fn receive(mut commands: Commands, ask: Res<Ask>, making: Option<ResMut<Making>>, view: Option<ResMut<View>>, mut handles: ResMut<Handles>, mut meshes: ResMut<Assets<Mesh>>, mut orbit: ResMut<Orbit>) {
    let (Some(mut making), Some(mut view)) = (making, view) else { return };
    let got: Vec<Made> = making.rx.lock().map(|rx| rx.try_iter().collect()).unwrap_or_default();
    for m in got {
        match m {
            // (a kept globe that could not be read is made after all)
            Made::Waits(behind, hold) => {
                (making.from, making.turn, making.behind) = (Source::Made, Some(false), behind);
                view.hold = Some(hold);
            }
            Made::Begun => making.turn = Some(true),
            Made::Start(shot) => {
                let f = Arc::new(Film::watching(*shot));
                spawn_film(&mut commands, &mut handles, &mut meshes, &f);
                view.film = Some(f);
                view.time = 0.0;
                view.playing = !view.paused;
                view.redo.film = true;
            }
            Made::Plates(done) => view.plates = done,
            Made::Era(era) => {
                if let Some(f) = view.film.as_mut().filter(|f| !f.done()) {
                    let f = Arc::make_mut(f);
                    era.into_iter().for_each(|shot| f.push(shot));
                    view.pace.came();
                    view.redo.film = true;
                }
            }
            // the film watched as the plates moved has every step: kept
            Made::Film(_) if view.film.as_ref().is_some_and(|f| f.done()) => {}
            Made::Film(f) => {
                let f = Arc::new(f);
                spawn_film(&mut commands, &mut handles, &mut meshes, &f);
                view.film = Some(f);
                view.time = 0.0;
                view.playing = !view.paused;
                view.redo.film = true;
            }
            Made::Wear(shot) => {
                let Some(plate) = view.film.as_ref().and_then(|f| f.frames.last()).map(|f| f.plate.clone()) else { continue };
                let count = view.wear.as_ref().map_or(0, |w| w.count) + 1;
                let shown::Shot { grid, grids, step, steps, ice_age, height_m, rivers } = *shot;
                view.wear = Some(Wearing { count, grid: (grid, grids), step: (step, steps), ice_age, frame: Arc::new(globe::Frame { height_m, plate }), rivers: Arc::new(rivers) });
                view.redo.film = true;
            }
            Made::Globe(g, whole) => {
                let g = Arc::new(*g);
                view.wear = None;
                if view.film.is_none() {
                    let f = Arc::new(g.film.clone());
                    spawn_film(&mut commands, &mut handles, &mut meshes, &f);
                    view.film = Some(f);
                }
                spawn_today(&mut commands, &mut handles, &mut meshes, &g);
                // a planet read back or in hand opens on today; one made here plays its film through first
                if making.from != Source::Made || view.played_once {
                    view.time = view.today();
                    view.playing = false;
                }
                // (turned to the game's region, unless it is another planet laid where the last was looked at)
                if let Some((la, lo)) = g.home.filter(|_| !view.camera_kept) {
                    *orbit = Orbit { to: (la as f32, lo as f32, orbit.to.2), ..*orbit };
                }
                // a watched globe shows the region its game will play, and turns to it at once
                if ask.watch
                    && let (Some(la), Some(lo)) = (ask.globe.lat, ask.globe.lon)
                    && let Some(area) = area_at(&g, la, lo)
                {
                    let (rla, rlo) = (area.lat.to_degrees() as f32, area.lon.to_degrees() as f32);
                    *orbit = Orbit::at(rla, rlo, orbit.to.2);
                    view.region = Some(Region { asked: (la, lo), area: Some(area), facts: Vec::new(), grounds: None });
                }
                view.globe = Some(g);
                view.whole = whole;
                view.redo = Redo::all();
                making.done = true;
                let secs = making.began.elapsed().as_secs_f32();
                view.said = match making.from {
                    Source::Made => format!("Created planet in {secs:.0} s"),
                    Source::Hand => format!("Opened planet in {secs:.1} s"),
                    Source::Kept => format!("Loaded planet in {secs:.1} s"),
                };
            }
            Made::Failed(e) => {
                view.said = format!("Could not create planet. {e}");
                making.done = true;
            }
        }
    }
    if !making.done {
        making.clock(view.paused);
        let secs = making.secs() as u32;
        view.making = match making.turn {
            Some(begun) => {
                let (words, share) = making_says(begun, making.behind, view.wear.as_ref(), view.plates);
                let (doing, words) = match &view.hold {
                    Some(h) if view.paused && (h.stands() || !begun) => (Doing::Paused, "Choose another planet or other settings, or resume".into()),
                    Some(_) if view.paused => (Doing::Paused, "Finishing this step".into()),
                    _ => (Doing::Creating, words),
                };
                Some(MakingSays { doing, words, share, secs: Some(secs) })
            }
            // (a globe read back or taken from the hand is mostly there in a moment: no card for it)
            None => (making.secs() > OPENING_S).then(|| MakingSays { doing: Doing::Opening, words: if making.from == Source::Hand { "Preparing its globe" } else { "Reading the saved planet" }.into(), share: 0.0, secs: None }),
        };
        view.said = if making.turn.is_some() { format!("Creating planet · {secs} s") } else { format!("Opening planet · {secs} s") };
    } else {
        if view.number.is_some() && view.hold.is_some() {
            // (chosen while it was paused in its last step, and done all the same: Make planet is
            // on the settings' card, the making's being gone)
            view.settings_open = true;
        }
        (view.hold, view.paused) = (None, false);
        // the planet made behind a globe read from its file, for the region picked on it (`ahead`)
        // (this planet, and not another picked on before it)
        let ahead = view.region.as_ref().and_then(|_| globeland::making_ahead()).filter(|(name, _)| ask.name().as_ref() == Ok(name));
        let behind = ahead.map(|(_, begun)| {
            let (words, share) = making_says(begun, Behind::Another, None, 0.0);
            MakingSays { doing: Doing::Region, words, share, secs: None }
        });
        if view.making != behind {
            view.making = behind;
        }
    }
}

/// The words and the share of a making that has `begun`, or waits for its turn `behind` another:
/// the program says what the one planet being made is at (`progress::now`), whichever it is; and
/// with it the wear last seen, and how much of the `plates`' making is done, where it is watched.
fn making_says(begun: bool, behind: Behind, wear: Option<&Wearing>, plates: f32) -> (String, f32) {
    let now = isostate_globe::progress::now();
    match behind {
        _ if begun => (making_words(&now, wear), making_share(&now, wear).max(plates_share(plates))),
        Behind::Itself => (format!("Still being created since you left · {}", making_words(&now, None)), making_share(&now, None)),
        Behind::LettingGo => ("Stopping the last planet".into(), 0.0),
        Behind::Another => (WAITS.into(), 0.0),
    }
}

fn spawn_today(commands: &mut Commands, handles: &mut Handles, meshes: &mut Assets<Mesh>, g: &Globe) {
    let n = g.n;
    let s = globe::side(n);
    handles.today = (0..6)
        .map(|f| {
            let blank = vec![[0.5, 0.5, 0.5, 1.0]; s * s];
            let pos = mesh::positions(n, f, &|_| 1.0);
            let h = meshes.add(mesh::face(n, f, pos, blank));
            commands.spawn((Part, TodayFace, Mesh3d(h.clone()), MeshMaterial3d(handles.ground.clone()), Transform::default(), Visibility::Hidden));
            h
        })
        .collect();
    let rivers = meshes.add(mesh::lines(Vec::new(), Vec::new()));
    commands.spawn((Part, Rivers, Mesh3d(rivers.clone()), MeshMaterial3d(handles.lines.clone()), Transform::default(), Visibility::Hidden));
    handles.rivers = Some(rivers);
    handles.outlines.clear();
    for o in [Outline::Home, Outline::Picked] {
        let h = meshes.add(mesh::lines(Vec::new(), Vec::new()));
        commands.spawn((Part, o, Mesh3d(h.clone()), MeshMaterial3d(handles.lines.clone()), Transform::default(), Visibility::Hidden));
        handles.outlines.push((o, h));
    }
}

fn spawn_film(commands: &mut Commands, handles: &mut Handles, meshes: &mut Assets<Mesh>, f: &Film) {
    let n = f.n;
    let s = globe::side(n);
    let ways = film::Ways::new(n);
    let (stencils, dirs): (Vec<_>, Vec<_>) = (0..globe::points(n))
        .into_par_iter()
        .map(|v| {
            let (face, rem) = (v / (s * s), v % (s * s));
            let q = globe::vertex(n, face, rem % s, rem / s);
            (ways.grid.stencil(q), mesh::to_bevy(q))
        })
        .unzip();
    handles.film_stencils = Arc::new(stencils);
    handles.film_ways = Some(Arc::new(ways));
    handles.film_dirs = Arc::new(dirs);
    handles.film_job = None;
    handles.film_laid = None;
    handles.film = (0..6)
        .map(|face| {
            let pos = mesh::positions(n, face, &|_| 1.0);
            let h = meshes.add(mesh::face(n, face, pos, vec![[0.5, 0.5, 0.5, 1.0]; s * s]));
            commands.spawn((Part, FilmFace, Mesh3d(h.clone()), MeshMaterial3d(handles.ground.clone()), Transform::default()));
            h
        })
        .collect();
    let rivers = meshes.add(mesh::lines(Vec::new(), Vec::new()));
    commands.spawn((Part, WearRivers, Mesh3d(rivers.clone()), MeshMaterial3d(handles.lines.clone()), Transform::default(), Visibility::Hidden));
    handles.wear_rivers = Some(rivers);
}

/// The pointer and the keys: the globe turned and zoomed, a region picked,
/// the layers, the factor, the film.
#[allow(clippy::too_many_arguments)]
fn input(
    ask: Res<Ask>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<PlanetCam>>,
    over: Res<OverUi>,
    mut press: ResMut<Press>,
    mut orbit: ResMut<Orbit>,
    view: Option<ResMut<View>>,
) {
    let Some(mut view) = view else { return };
    let cursor = windows.single().ok().and_then(|w| w.cursor_position());
    // (the flat map takes its own click: flat.rs)
    let flat = view.flat;
    // turning: a drag of the left or right button
    if buttons.just_pressed(MouseButton::Left) || buttons.just_pressed(MouseButton::Right) {
        press.down = if over.0 || flat { None } else { cursor };
        press.turned = false;
        // (a press off the cards puts in the number being typed, as one on another button does)
        if !over.0 {
            ui::put_in(&mut view, &ask);
        }
    }
    let held = buttons.pressed(MouseButton::Left) || buttons.pressed(MouseButton::Right);
    if held && press.down.is_some() {
        if let (Some(d), Some(c)) = (press.down, cursor)
            && d.distance(c) > 4.0
        {
            press.turned = true;
        }
        if press.turned && motion.delta != Vec2::ZERO {
            // a pixel turns the globe by about as much as it shows of it
            let per = 0.09 * (orbit.to.2 - 0.98).max(0.04);
            let lat = (orbit.to.0 + motion.delta.y * per).clamp(-85.0, 85.0);
            let lon = orbit.to.1 - motion.delta.x * per / (orbit.to.0.to_radians().cos().max(0.3));
            orbit.to.0 = lat;
            orbit.to.1 = lon;
            orbit.lat = lat;
            orbit.lon = lon;
        }
    }
    if ask.watch {
        if !held {
            press.down = None;
        }
        return;
    }
    if buttons.just_released(MouseButton::Left) && press.down.is_some() && !press.turned && view.at_today() {
        if let (Some(c), Ok((cam, cam_t))) = (cursor, cams.single())
            && let Some((la, lo)) = point_on_globe(cam, cam_t, c)
        {
            pick(&mut view, la, lo);
        }
    }
    if !held {
        press.down = None;
    }
    // zoom: the wheel, or + and -
    let mut lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
    };
    if over.0 {
        lines = 0.0;
    }
    if keys.pressed(KeyCode::Equal) || keys.pressed(KeyCode::NumpadAdd) {
        lines += 0.15;
    }
    if keys.pressed(KeyCode::Minus) || keys.pressed(KeyCode::NumpadSubtract) {
        lines -= 0.15;
    }
    if lines != 0.0 {
        orbit.to.2 = (1.0 + (orbit.to.2 - 1.0) * 0.87f32.powf(lines)).clamp(DIST_MIN, DIST_MAX);
    }
    // the planet's number being typed takes the keyboard (`ui::typing`)
    if view.typing.is_some() {
        return;
    }
    // the cards out of sight, and back, as the game's are (the viewer's bare.rs)
    if keys.just_pressed(KeyCode::Tab) {
        view.hidden = !view.hidden;
    }
    // turning by the keys
    let step = 1.6 * (orbit.to.2 - 0.98).max(0.05);
    for (k, dlat, dlon) in [(KeyCode::KeyW, 1.0, 0.0), (KeyCode::KeyS, -1.0, 0.0), (KeyCode::KeyA, 0.0, -1.0), (KeyCode::KeyD, 0.0, 1.0)] {
        if keys.pressed(k) {
            orbit.to.0 = (orbit.to.0 + dlat * step).clamp(-85.0, 85.0);
            orbit.to.1 += dlon * step;
        }
    }
    // the layers by their numbers
    for (k, layer) in Layer::ALL.iter().enumerate() {
        let key = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9][k];
        if keys.just_pressed(key) {
            set_layer(&mut view, *layer);
        }
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        step_factor(&mut view, 1);
    }
    if keys.just_pressed(KeyCode::BracketLeft) {
        step_factor(&mut view, -1);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        view.rivers = !view.rivers;
        view.redo.lines = true;
    }
    if keys.just_pressed(KeyCode::Space) {
        play(&mut view);
    }
    // an era at a time, however many steps of it the film has
    let per_era = view.film.as_ref().map_or(1.0, |f| f.per_era as f32);
    if keys.just_pressed(KeyCode::ArrowRight) {
        let t = (((view.time / per_era).floor() + 1.0) * per_era).min(view.today());
        set_time(&mut view, t);
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        let t = (((view.time / per_era).ceil() - 1.0) * per_era).max(0.0);
        set_time(&mut view, t);
    }
    if keys.just_pressed(KeyCode::End) || keys.just_pressed(KeyCode::KeyT) {
        let t = view.today();
        set_time(&mut view, t);
    }
    if keys.just_pressed(KeyCode::Home) {
        set_time(&mut view, 0.0);
    }
    // Escape lets the pick go; a guest with nothing picked goes back to its host
    // (a host's tooltips, if it has them, take the key first)
    // (and with the cards out of sight it brings them back and does nothing else)
    if keys.just_pressed(KeyCode::Escape) {
        if view.hidden {
            view.hidden = false;
        } else if view.region.is_some() {
            view.region = None;
            view.redo.lines = true;
        } else if ask.guest {
            leave_with(&mut view, None, false);
        }
    }
}

/// Where on the planet the pointer is, degrees north and east: where a ray
/// from the camera meets the ball at the sea's level.
fn point_on_globe(cam: &Camera, cam_t: &GlobalTransform, cursor: Vec2) -> Option<(f64, f64)> {
    let ray = cam.viewport_to_world(cam_t, cursor).ok()?;
    let (o, d) = (ray.origin, *ray.direction);
    let b = o.dot(d);
    let disc = b * b - (o.dot(o) - 1.0);
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    if t < 0.0 {
        return None;
    }
    let q = mesh::from_bevy((o + d * t).normalize());
    Some((q[2].clamp(-1.0, 1.0).asin().to_degrees(), q[1].atan2(q[0]).to_degrees()))
}

pub fn set_layer(view: &mut View, layer: Layer) {
    if view.layer != layer {
        view.layer = layer;
        view.redo.colours = true;
        view.redo.film = true;
        view.redo.legend = true;
    }
}

pub fn step_factor(view: &mut View, by: i32) {
    let k = mesh::FACTORS.iter().position(|&f| f >= view.factor - 1e-3).unwrap_or(2) as i32;
    let k = (k + by).clamp(0, mesh::FACTORS.len() as i32 - 1) as usize;
    if mesh::FACTORS[k] != view.factor {
        view.factor = mesh::FACTORS[k];
        view.redo.relief = true;
        view.redo.film = true;
        view.redo.lines = true;
    }
}

/// The planet drawn flat, or as the globe: the timeline stays where it is, the film playing or the
/// land being worn on either (Stella, 21 December 2026: "would it be possible to have the flat map
/// be an option whilst computing/animating/watching as well?").
pub fn show_flat(view: &mut View, flat: bool) {
    view.flat = flat;
    view.redo.film = true;
}

/// Play, or Pause. While the planet is being made here it pauses the making and the film as one
/// (`pause`), and Play goes on with both; a film put back to an earlier place by the timeline
/// plays on from there while the making goes on.
pub fn play(view: &mut View) {
    if view.paused {
        pause(view, false);
        return;
    }
    if view.hold.is_some() && (view.playing || view.film.is_none()) {
        pause(view, true);
        return;
    }
    if view.film.is_none() {
        return;
    }
    if view.playing && view.wear_shown().is_none() {
        view.playing = false;
    } else {
        if view.time >= view.reach() - 0.01 {
            view.time = 0.0;
        }
        view.playing = true;
        view.redo.film = true;
    }
}

pub fn set_time(view: &mut View, t: f32) {
    // nothing is shown before it is made; at the newest there is, the view goes on with the making
    let reach = view.reach();
    let newest = view.globe.is_none() && t >= reach - 1e-3;
    let t = t.clamp(0.0, reach);
    if (t - view.time).abs() > 1e-4 {
        view.time = t;
        view.redo.film = true;
        view.redo.lines = true;
    }
    view.playing = newest && view.film.is_some() && !view.paused;
}

/// The film plays at an era every this many seconds, its steps shared out
/// over it, and no faster while it is being made.
const ERA_S: f32 = 1.1;

/// The film played on: while the plates still move, an era behind them, at
/// the pace their eras come at (`Pace`), so that it goes evenly from the first
/// to the last; then to the plates' today, and on through the timeline's last
/// era as far as the rivers have worn the land, whose steps are shown as they
/// are done, until the planet is.
fn advance(time: Res<Time>, view: Option<ResMut<View>>) {
    let Some(mut view) = view else { return };
    let dt = time.delta_secs();
    // (an era's time runs from the first picture on, and not while the making is paused)
    if !view.paused && view.hold.is_some() && view.film.as_ref().is_some_and(|f| !f.done()) {
        view.pace.since += dt;
    }
    if !view.playing {
        return;
    }
    let Some(film) = view.film.clone() else { return };
    let per_era = film.per_era as f32;
    let most = per_era / ERA_S;
    if !film.done() {
        let left = film.frames.len() as f32 - 1.0 - view.time;
        if left > 0.0 {
            view.time += view.pace.step(dt, left, most, true);
            view.redo.film = true;
        }
        return;
    }
    let (last, today) = (film.total.saturating_sub(1) as f32, view.today());
    // (the last eras of a film followed as it was made take up the film's own pace from theirs)
    let step = if view.hold.is_some() { view.pace.step(dt, f32::MAX, most, false) } else { dt * most };
    let t = view.time + step;
    if t >= last {
        if view.globe.is_some() {
            view.time = today;
            view.playing = false;
            view.played_once = true;
            view.redo.lines = true;
        } else {
            // still being worn: as far as the wear has gone, and no further
            let reach = view.reach();
            view.played_once = true;
            if view.time == reach {
                return;
            }
            view.time = reach;
        }
    } else {
        view.time = t;
    }
    view.redo.film = true;
}

/// The worn land, laid again where its colours or relief changed.
fn draw_today(mut view: Option<ResMut<View>>, handles: Res<Handles>, mut meshes: ResMut<Assets<Mesh>>, mut faces: Query<&mut Visibility, (With<TodayFace>, Without<FilmFace>)>, mut film: Query<&mut Visibility, With<FilmFace>>) {
    let Some(view) = view.as_mut() else { return };
    let Some(g) = view.globe.clone() else { return };
    let today = view.at_today();
    for mut v in &mut faces {
        v.set_if_neq(if today { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut v in &mut film {
        v.set_if_neq(if today { Visibility::Hidden } else { Visibility::Inherited });
    }
    if !view.redo.colours && !view.redo.relief {
        return;
    }
    let n = g.n;
    let s = globe::side(n);
    let col = view.redo.colours.then(|| layers::colours(&g, view.layer));
    for f in 0..6 {
        let Some(h) = handles.today.get(f) else { continue };
        let Some(mut m) = meshes.get_mut(h) else { continue };
        let base = f * s * s;
        let (gr, fac) = (&g, view.factor);
        let pos = mesh::positions(n, f, &|v| mesh::drawn(gr.top_m[v] as f32, gr.water[v], gr.radius_km, fac));
        let c = col.as_ref().map(|c| c[base..base + s * s].iter().map(|&x| mesh::linear(x)).collect());
        mesh::relay(&mut m, n, pos, c);
    }
    view.redo.colours = false;
    view.redo.relief = false;
}

/// A face of the film laid: its points, their normals and colours.
type FaceLaid = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>);

/// A frame of the film laid: its faces, and the rivers' points and colours where it is the land being worn.
type FilmLaid = (Vec<FaceLaid>, Option<(Vec<[f32; 3]>, Vec<[f32; 4]>)>);

/// What a frame of the film is laid from: the picture, the share of the way
/// to the next in 256ths, the plates' colours or the height's, and the factor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct FilmKey {
    k: usize,
    s: u16,
    /// the picture of the wear shown in place of the film's (`Wearing::count`), or 0
    wear: usize,
    plates: bool,
    factor: u32,
}

/// What the film shows at the timeline's place, on the globe or flat (`flat::draw`): None at
/// today, or with no picture yet.
fn film_key(view: &View) -> Option<FilmKey> {
    let film = view.film.as_ref().filter(|f| !f.frames.is_empty() && !view.at_today())?;
    let last = film.frames.len() - 1;
    let t = view.time.clamp(0.0, last as f32);
    let k = (t.floor() as usize).min(last);
    let s = ((t - k as f32) * 256.0).round() as u16;
    Some(FilmKey { k, s, wear: view.wear_shown().map_or(0, |w| w.count), plates: view.layer == Layer::Plates, factor: view.factor.to_bits() })
}

/// The heights and the plates `key` shows, on the film's grid: the land being worn, or the film's.
fn film_land(film: &Film, ways: &film::Ways, wear: Option<&Wearing>, key: FilmKey) -> (Vec<i16>, Vec<u16>) {
    match wear {
        Some(w) => (w.frame.height_m.clone(), w.frame.plate.clone()),
        None => ways.land(film, key.k, key.s as f32 / 256.0),
    }
}

/// A river's colour by its water: the great rivers the deepest blue.
fn river_rgb(q: f32) -> [u8; 3] {
    let t = ((q / RIVER_SHOWN_Q).ln() / 5.0).clamp(0.0, 1.0);
    [(120.0 - 90.0 * t) as u8, (170.0 - 90.0 * t) as u8, (225.0 - 40.0 * t) as u8]
}

/// The film's frame for the timeline's place, laid on the film's faces:
/// between two pictures, the crust of the first moved that share of the way
/// as the plates moved it to the second (`film::Ways::land`, by the rule a step of
/// theirs moves it by), and not the two pictures' heights blended. The
/// laying is done on the pool's threads and put on the faces in the frame
/// after it is done, so that the view never waits for it (her rule of the
/// view that never waits): while one is being laid the film shows the last,
/// and a place already laid lays nothing. While the rivers wear the land, the
/// land as last worn is laid the same way, its rivers over it.
fn draw_film(mut view: Option<ResMut<View>>, mut handles: ResMut<Handles>, mut meshes: ResMut<Assets<Mesh>>, mut rivers: Query<&mut Visibility, (With<WearRivers>, Without<Blank>)>, mut blank: Query<&mut Visibility, (With<Blank>, Without<WearRivers>)>) {
    let Some(view) = view.as_mut() else { return };
    // (the plain ball until there is a picture of the planet)
    for mut v in &mut blank {
        v.set_if_neq(if view.film.is_none() && view.globe.is_none() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let shown = view.rivers && view.wear_shown().is_some();
    for mut v in &mut rivers {
        v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
    // a frame laid on the threads, put on the faces
    let laid = handles.film_job.as_ref().and_then(|j| j.lock().ok().and_then(|rx| rx.try_recv().ok()));
    if let Some(((faces, lines), took)) = laid {
        handles.film_job = None;
        handles.film_rest = rest_after(view, took);
        if let (Some((pts, col)), Some(h)) = (lines, &handles.wear_rivers)
            && let Some(mut m) = meshes.get_mut(h)
        {
            *m = mesh::lines(pts, col);
        }
        for (f, (pos, nrm, col)) in faces.into_iter().enumerate() {
            let Some(hd) = handles.film.get(f) else { continue };
            let Some(mut m) = meshes.get_mut(hd) else { continue };
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
        }
    }
    if !view.redo.film {
        return;
    }
    let Some(film) = view.film.clone() else {
        view.redo.film = false;
        return;
    };
    let Some(ways) = handles.film_ways.clone() else {
        view.redo.film = false;
        return;
    };
    let Some(key) = film_key(view).filter(|_| !handles.film_stencils.is_empty()) else {
        view.redo.film = false;
        return;
    };
    // (under the flat map too: turned back to, the globe must not stand at the era it was left at,
    // which it did for as long as the making held every thread)
    if handles.film_laid == Some(key) {
        view.redo.film = false;
        return;
    }
    // one at a time: the newest place is laid when the one on the threads is done, and has rested
    if handles.film_job.is_some() || handles.film_rest.is_some_and(|t| Instant::now() < t) {
        return;
    }
    view.redo.film = false;
    handles.film_laid = Some(key);
    let (tx, rx) = mpsc::channel();
    handles.film_job = Some(Mutex::new(rx));
    let (st, dirs) = (handles.film_stencils.clone(), handles.film_dirs.clone());
    let radius_km = view.globe.as_ref().map_or(350.0, |g| g.radius_km);
    let wear = view.wear_shown().cloned();
    rayon::spawn(move || {
        let began = Instant::now();
        let (height, plates) = film_land(&film, &ways, wear.as_ref(), key);
        let (n, sd) = (film.n, globe::side(film.n));
        let fac = f32::from_bits(key.factor);
        let laid: Vec<([f32; 3], [f32; 4])> = st
            .par_iter()
            .zip(dirs.par_iter())
            .map(|((cells, w), dir)| {
                let mut h = 0.0;
                for k in 0..4 {
                    let c = cells[k] as usize;
                    h += w[k] * height[c] as f32;
                }
                let k = (0..4).max_by(|&i, &j| w[i].total_cmp(&w[j])).unwrap_or(0);
                let plate = plates[cells[k] as usize];
                let pos = *dir * (1.0 + h.max(0.0) / (radius_km as f32 * 1000.0) * fac);
                (pos.to_array(), mesh::linear(layers::film_colour(h, plate, key.plates)))
            })
            .collect();
        let faces: Vec<FaceLaid> = (0..6)
            .into_par_iter()
            .map(|f| {
                let face = &laid[f * sd * sd..(f + 1) * sd * sd];
                let pos: Vec<[f32; 3]> = face.iter().map(|x| x.0).collect();
                let col: Vec<[f32; 4]> = face.iter().map(|x| x.1).collect();
                (mesh::normals(n, &pos), pos, col)
            })
            .map(|(nrm, pos, col)| (pos, nrm, col))
            .collect();
        // the rivers over the land as it is drawn, which is the film's grid and not their valleys' floors
        let lines = wear.map(|w| {
            let height: Vec<f32> = height.iter().map(|&h| h as f32).collect();
            let at = |p: [f32; 3]| {
                let q = [p[0] as f64, p[1] as f64, p[2] as f64];
                (mesh::to_bevy(q) * (1.0 + ways.grid.sample(&height, q).max(0.0) / (radius_km as f32 * 1000.0) * fac + LIFT)).to_array()
            };
            let pts = w.rivers.par_iter().flat_map_iter(|r| [at(r.a), at(r.b)]).collect();
            let col = w.rivers.iter().flat_map(|r| [mesh::linear(river_rgb(r.q)); 2]).collect();
            (pts, col)
        });
        let _ = tx.send(((faces, lines), began.elapsed()));
    });
}

/// How high above the land's drawn top the lines are laid, in planet radii.
const LIFT: f32 = 0.0012;

/// The rivers and the regions' outlines.
#[allow(clippy::type_complexity)]
fn draw_lines(ask: Res<Ask>, mut view: Option<ResMut<View>>, handles: Res<Handles>, mut meshes: ResMut<Assets<Mesh>>, mut rivers: Query<&mut Visibility, (With<Rivers>, Without<Outline>)>, mut outlines: Query<(&Outline, &mut Visibility), Without<Rivers>>) {
    let Some(view) = view.as_mut() else { return };
    let Some(g) = view.globe.clone() else { return };
    let today = view.at_today();
    for mut v in &mut rivers {
        v.set_if_neq(if today && view.rivers { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (o, mut v) in &mut outlines {
        let shown = today
            && match o {
                // (a watched globe with a region chosen shows that one alone)
                Outline::Home => g.home.is_some() && !(ask.watch && view.region.is_some()),
                Outline::Picked => view.region.as_ref().is_some_and(|r| r.area.is_some()),
            };
        v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
    if !view.redo.lines {
        return;
    }
    view.redo.lines = false;
    let fac = view.factor;
    let at = |p: Vec3| -> Vec3 {
        let q = mesh::from_bevy(p);
        p.normalize() * (1.0 + g.top_at(q).max(0.0) / (g.radius_km as f32 * 1000.0) * fac + LIFT)
    };
    if let Some(h) = &handles.rivers
        && let Some(mut m) = meshes.get_mut(h)
    {
        let shown: Vec<&globe::River> = g.rivers.iter().filter(|r| r.q >= RIVER_SHOWN_Q).collect();
        let pts: Vec<[f32; 3]> = shown.par_iter().flat_map_iter(|r| [at(Vec3::new(r.a[1], r.a[2], r.a[0])).to_array(), at(Vec3::new(r.b[1], r.b[2], r.b[0])).to_array()]).collect();
        let col: Vec<[f32; 4]> = shown
            .iter()
            .flat_map(|r| {
                let c = mesh::linear(river_rgb(r.q));
                [c, c]
            })
            .collect();
        *m = mesh::lines(pts, col);
    }
    for (o, h) in &handles.outlines {
        let area = match o {
            Outline::Home => g.home.map(|(la, lo)| region_frame(&g, la, lo)),
            Outline::Picked => view.region.as_ref().and_then(|r| r.area.clone()),
        };
        let Some(mut m) = meshes.get_mut(h) else { continue };
        let Some(a) = area else {
            *m = mesh::lines(Vec::new(), Vec::new());
            continue;
        };
        let ring = outline(&a);
        let colour = mesh::linear(match o {
            Outline::Home => [245, 245, 245],
            Outline::Picked => [255, 200, 40],
        });
        let mut pts = Vec::new();
        for k in 0..ring.len() {
            let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
            pts.push(at(mesh::to_bevy(p)).to_array());
            pts.push(at(mesh::to_bevy(q)).to_array());
        }
        let col = vec![colour; pts.len()];
        *m = mesh::lines(pts, col);
    }
}

/// The smallest river drawn, m³/s.
pub const RIVER_SHOWN_Q: f32 = 12.0;

/// The region's frame with its middle at `la`, `lo` degrees.
pub fn region_frame(g: &Globe, la: f64, lo: f64) -> Frame {
    use isostate_globe::flat::{AREA_EW_KM, AREA_NS_KM};
    Frame { lat: la.to_radians(), lon: lo.to_radians(), ns_km: AREA_NS_KM, ew_km: AREA_EW_KM, radius_km: g.radius_km }
}

/// A region's edge, points on the sphere a few kilometres apart, all the way round.
pub fn outline(a: &Frame) -> Vec<isostate_globe::grid::V3> {
    let (ew, ns) = (a.ew_km, a.ns_km);
    let k = 48;
    let mut out = Vec::with_capacity(4 * k);
    for s in 0..4 {
        for i in 0..k {
            let t = i as f64 / k as f64;
            let (x, y) = match s {
                0 => (-ew / 2.0 + t * ew, ns / 2.0),
                1 => (ew / 2.0, ns / 2.0 - t * ns),
                2 => (ew / 2.0 - t * ew, -ns / 2.0),
                _ => (-ew / 2.0, -ns / 2.0 + t * ns),
            };
            out.push(a.point(x, y));
        }
    }
    out
}

/// A region picked on a globe read from its file, which has no planet behind
/// it, and not kept already: the planet is begun on a thread behind the
/// window's, so that Start here finds as much of it made as the player's look
/// at the globe allowed (`globeland::make_ahead`). Picking the game's own region,
/// or one kept, begins nothing.
fn ahead(ask: Res<Ask>, view: Option<Res<View>>, mut seen: Local<Option<(f64, f64)>>) {
    let Some(view) = view else { return };
    if !view.is_changed() || ask.watch || view.whole.is_some() {
        return;
    }
    let Some((la, lo)) = picked_at(&view) else { return };
    // (once a pick: the files are looked for when the pick changes)
    if *seen == Some((la, lo)) {
        return;
    }
    *seen = Some((la, lo));
    let mut g = ask.globe.clone();
    g.lat = Some(la);
    g.lon = Some(lo);
    if !globeland::cached(ask.seed, &g) && !globeland::planet_in_hand(ask.seed, &ask.globe) {
        globeland::make_ahead(ask.seed, &ask.globe);
    }
}

/// The region the game plays when it is asked for one at `la`, `lo` degrees (`globeland::chosen_by`).
fn area_at(g: &Globe, la: f64, lo: f64) -> Option<Frame> {
    let lg = g.land_grid();
    let land = |q: isostate_globe::grid::V3| g.land.get(lg.cell_of(q));
    globeland::chosen_by(&land, g.radius_km, (la, lo))
}

/// A region picked at `la`, `lo` degrees: where the game will play it, and
/// what it holds.
pub fn pick(view: &mut View, la: f64, lo: f64) {
    let Some(g) = view.globe.clone() else { return };
    let area = area_at(&g, la, lo);
    let facts = area.as_ref().map(|a| facts(&g, a)).unwrap_or_else(|| vec![format!("a region is {} by {} km, at least half land, with some sea", isostate_globe::flat::AREA_NS_KM, isostate_globe::flat::AREA_EW_KM)]);
    // the key grounds, read from the globe as the game's mines will find them: some milliseconds
    let grounds = area.as_ref().map(|a| {
        let (lacks, little) = grounds_words(&key_grounds_of(&g, a));
        grounds_line(&lacks, &little)
    });
    view.region = Some(Region { asked: (la, lo), area, facts, grounds });
    view.redo.lines = true;
}

/// Each key ground's greatest field over the region `a` (`globeland::key_fields`), read from the
/// globe node by node (`Globe::grounds_at`), as the game's mines will find them when the region is
/// laid flat (`globeland::grounds_of_region`, which needs the planet itself).
pub fn key_grounds_of(g: &Globe, a: &Frame) -> [f64; globeland::KEY_N] {
    let (fw, fh) = globeland::region_nodes();
    let nodes: Vec<globeland::KeyNode> = (0..fw * fh)
        .into_par_iter()
        .map(|k| {
            let mut x = [0f32; globeland::KEY_N];
            let water = g.grounds_at(globeland::node_point(a, k), &mut x);
            globeland::KeyNode { water, x }
        })
        .collect();
    globeland::key_fields(&nodes)
}

/// What a region holds, in a few lines: its land, its climates, its riches.
pub fn facts(g: &Globe, a: &Frame) -> Vec<String> {
    let pts = a.lattice(3.0);
    let (mut land, mut top, mut high) = (0usize, 0f64, 0f32);
    let mut groups = [0usize; 6];
    let (mut coal, mut iron) = (0usize, 0usize);
    for &(_, _, q) in &pts {
        let v = g.nearest(q);
        if g.water[v] != globe::LAND {
            continue;
        }
        land += 1;
        let t = g.top_m[v] as f32;
        top += t as f64;
        high = high.max(t);
        if let Some(k) = isostate_globe::Koppen::ALL.get(g.koppen[v] as usize) {
            groups[k.group() as usize] += 1;
        }
        coal += (g.grounds[v][globe::COAL] > 0) as usize;
        iron += (g.grounds[v][globe::IRON] > 0) as usize;
    }
    // (a ground under some of the land, however little, is not said to lie under none of it)
    let share = |k: usize| ((100.0 * k as f64 / land.max(1) as f64).round() as i64).max((k > 0) as i64);
    let mut climates: Vec<(usize, &str)> = [(groups[1], "tropical"), (groups[2], "dry"), (groups[3], "temperate"), (groups[4], "continental"), (groups[5], "polar")].into_iter().filter(|g| g.0 * 20 >= land.max(1)).collect();
    climates.sort_by(|a, b| b.0.cmp(&a.0));
    vec![
        format!("{}% land, the rest sea and lakes", (100.0 * land as f64 / pts.len().max(1) as f64).round() as i64),
        format!("land {} m high on average, {} m at most", (top / land.max(1) as f64).round() as i64, high.round() as i64),
        format!("climates: {}", climates.iter().map(|(k, w)| format!("{w} {}%", share(*k))).collect::<Vec<_>>().join(", ")),
        format!("coal within 300 m under {}% of its land, iron under {}%", share(coal), share(iron)),
    ]
}

/// The camera eased towards where it is going.
fn ease_camera(time: Res<Time>, mut orbit: ResMut<Orbit>, mut cams: Query<&mut Transform, With<PlanetCam>>) {
    let k = 1.0 - (-time.delta_secs() * 9.0).exp();
    let (lat, lon, dist) = orbit.to;
    // (the shorter way round in longitude)
    let dlon = ((lon - orbit.lon + 540.0).rem_euclid(360.0)) - 180.0;
    orbit.lat += (lat - orbit.lat) * k;
    orbit.lon += dlon * k;
    orbit.dist += (dist - orbit.dist) * k;
    if (dlon).abs() < 1e-3 {
        orbit.lon = lon;
    }
    for mut t in &mut cams {
        *t = orbit.transform();
    }
}

/// Begin a game on the planet with the region picked, or where the game puts
/// it: the region laid flat and kept first where the planet is in hand, so
/// that the game opens at once; then the game's program, beside this one.
pub fn play_here(ask: &Ask, view: &mut View) {
    let args = ready_to_play(ask, view);
    match game_program() {
        Some(exe) => match std::process::Command::new(&exe).args(&args).spawn() {
            Ok(_) => view.said = format!("began the game: {} {}", exe.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default(), args.join(" ")),
            Err(e) => view.said = format!("the game could not be begun ({e}): {} {}", exe.display(), args.join(" ")),
        },
        None => view.said = format!("the game's program is not beside this one: begin it with {}", args.join(" ")),
    }
}

/// The game's words for the region picked (or the game's own, with none
/// picked), the region laid flat and kept first where the planet is in hand.
/// The place is rounded to a thousandth of a degree, as the command line
/// carries it, and kept under that place, so the game finds it.
pub fn ready_to_play(ask: &Ask, view: &View) -> Vec<String> {
    let at = picked_at(view);
    if let (Some(whole), Some(at)) = (&view.whole, at) {
        let mut g = ask.globe.clone();
        (g.lat, g.lon) = (Some(at.0), Some(at.1));
        if let Err(e) = globeland::keep_region(ask.seed, &g, &whole.0, &whole.1) {
            eprintln!("the region was not kept: {e}");
        }
    }
    ask.game_args(at)
}

/// The game's program, beside this one: the viewer as cargo builds it, or as
/// a release names it.
pub fn game_program() -> Option<PathBuf> {
    let me = std::env::current_exe().ok()?;
    let dir = me.parent()?;
    let ext = std::env::consts::EXE_SUFFIX;
    ["isostate-viewer", "isolated-state"].iter().map(|n| dir.join(format!("{n}{ext}"))).find(|p| p.is_file())
}

/// Where the planet's view keeps its planets, or None for where the core keeps them with no folder
/// set (`globeland::cache_dir`): `ISOSTATE_GLOBE_CACHE`, else the system's folder for temporary
/// files. A window's are in `planets` beside the game's saves. Pictures with no window are a run
/// nobody is at, which keeps out of the player's own folder as the game's do (the viewer's
/// `saves::aside`): theirs are beside the saves only where `ISOSTATE_SAVES` names the folder.
fn planets_folder(pictures: bool, var: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    if var("ISOSTATE_GLOBE_CACHE").is_some() || (pictures && var("ISOSTATE_SAVES").is_none()) {
        return None;
    }
    Some(saves_folder(var).join("planets"))
}

/// Where the game keeps its saves (the viewer's `saves::folder`), given how to look up an
/// environment variable. (Nothing asks it with the real ones but `run`, which no test calls, so a
/// test program cannot be answered with the player's own place.)
fn saves_folder(var: impl Fn(&str) -> Option<PathBuf>) -> PathBuf {
    if let Some(dir) = var("ISOSTATE_SAVES") {
        return dir;
    }
    let home = if cfg!(windows) {
        var("APPDATA").map(|d| d.join("Isolated State"))
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|d| d.join("Library").join("Application Support").join("Isolated State"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|d| d.join(".local").join("share"))).map(|d| d.join("isolated-state"))
    };
    // (the game's own folder's name, matter-saves: until 19 December 2026 this said saves, and
    // the planet's view kept its planets apart from the game's and made them again)
    home.map_or_else(|| PathBuf::from("matter-saves"), |d| d.join("matter-saves"))
}

/// The program's settings, from its command line.
#[derive(Clone, Debug)]
pub struct Args {
    pub ask: Ask,
    pub size: (u32, u32),
    /// Pictures into this folder, with no window, then close (`shots`).
    pub shots: Option<PathBuf>,
}

pub const USAGE: &str = "isostate-planet [NUMBER] [--knobs KEY=VALUE,...] [--fresh] [--size WxH] [--shots DIR]

  NUMBER          the planet's number, as the game's start page has it (7 as the game comes)
  --knobs         the globe's knobs turned, as the start page's planet settings turn them
                  (radius=600,rain=1.5); --island takes the same words
  --fresh         make the planet again, though it is kept
  --size          the window's size, 1600x1000 as it comes
  --shots DIR     pictures of the planet into DIR with no window, then close

Turn the globe with a drag or WASD, zoom with the wheel or + and -. The layers are
1 to 9, the heights drawn taller with [ and ], the rivers R. Space plays the film of
the plates; the left and right arrows step an era, Home goes to the start, End to
today. A click on today's globe picks a region, outlined in yellow as the game will
play it; the game's own region is outlined in white. Escape lets the pick go.";

pub fn parse(argv: &[String]) -> Result<Args, String> {
    let mut ask = Ask::new(7);
    let (mut size, mut shots) = ((1600, 1000), None);
    let mut i = 0;
    while i < argv.len() {
        let a = argv[i].as_str();
        let next = |i: usize| argv.get(i + 1).cloned().ok_or_else(|| format!("{a} needs a value"));
        match a {
            "--knobs" | "--island" => {
                for kv in next(i)?.split(',').filter(|s| !s.is_empty()) {
                    let (k, v) = kv.split_once('=').ok_or_else(|| format!("{kv}: a knob is KEY=VALUE"))?;
                    if isostate_globe::knobs::knob(k).is_none() {
                        return Err(format!("the globe has no knob called {k:?}; its knobs are {}", globeland::knob_names()));
                    }
                    let v: f64 = v.parse().map_err(|_| format!("{kv}: not a number"))?;
                    ask.globe.knobs.insert(k.to_string(), v);
                }
                i += 1;
            }
            "--fresh" => ask.fresh = true,
            "--size" => {
                let s = next(i)?;
                let (w, h) = s.split_once('x').ok_or("--size is WIDTHxHEIGHT")?;
                size = (w.parse().map_err(|_| "--size: a width")?, h.parse().map_err(|_| "--size: a height")?);
                i += 1;
            }
            "--shots" => {
                shots = Some(PathBuf::from(next(i)?));
                i += 1;
            }
            "--seed" | "--planet" => {
                ask.seed = next(i)?.parse().map_err(|_| format!("{a}: a whole number"))?;
                i += 1;
            }
            "-h" | "--help" => return Err(USAGE.to_string()),
            s if s.parse::<u64>().is_ok() => ask.seed = s.parse().unwrap_or(7),
            s => return Err(format!("{s}: not a setting of the planet's view\n\n{USAGE}")),
        }
        i += 1;
    }
    Ok(Args { ask, size, shots })
}

/// The planet's view as a program of its own: a window, or pictures with none.
pub fn run(args: Args) -> i32 {
    if let Some(dir) = planets_folder(args.shots.is_some(), |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)) {
        globeland::set_cache_dir(dir);
    }
    let mut app = App::new();
    match &args.shots {
        Some(_) => {
            app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() }).disable::<WinitPlugin>())
                .add_plugins(ScheduleRunnerPlugin::run_loop(std::time::Duration::from_secs_f64(1.0 / 30.0)));
        }
        None => {
            app.add_plugins(DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window { title: format!("Isolated State: planet {}", args.ask.seed), resolution: WindowResolution::new(args.size.0, args.size.1), ..default() }),
                ..default()
            }));
        }
    }
    app.add_plugins(PlanetPlugin).insert_resource(args.ask.clone());
    if let Some(dir) = &args.shots {
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let mut img = Image::new_target_texture(args.size.0, args.size.1, TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let handle = images.add(img);
        app.insert_resource(shots::Target(handle));
        shots::plugin(&mut app, dir.clone(), args.size);
    }
    match app.run() {
        AppExit::Success => 0,
        AppExit::Error(code) => code.get() as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput};

    /// The planet's view keeps its planets where the game keeps its own (the viewer's
    /// `saves::folder`, matter-saves), so neither makes again what the other made.
    #[test]
    fn the_planets_view_keeps_its_planets_beside_the_games() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|(k, _)| *k == name).map(|(_, v)| PathBuf::from(v));
        const PLAYER: [(&str, &str); 3] = [("APPDATA", "D:/roaming"), ("HOME", "/home/x"), ("XDG_DATA_HOME", "/data/x")];
        let window = planets_folder(false, env(&PLAYER)).unwrap();
        assert!(window.ends_with("matter-saves/planets") && window != PathBuf::from("matter-saves/planets"), "{}", window.display());
        // pictures with no window keep out of the player's own, unless a folder is named
        assert_eq!(planets_folder(true, env(&PLAYER)), None);
        for pictures in [false, true] {
            assert_eq!(planets_folder(pictures, env(&[("ISOSTATE_SAVES", "D:/games"), ("APPDATA", "D:/roaming")])), Some(PathBuf::from("D:/games/planets")));
            assert_eq!(planets_folder(pictures, env(&[("ISOSTATE_GLOBE_CACHE", "E:/planets"), ("APPDATA", "D:/roaming")])), None);
        }
    }

    /// A globe of four squares a face, built by hand as `globe::tests` builds one: land everywhere.
    fn tiny_globe() -> Globe {
        let n = 4;
        let k = globe::points(n);
        Globe {
            seed: 7,
            radius_km: 350.0,
            n,
            ground_m: (0..k).map(|x| x as i16 - 50).collect(),
            top_m: (0..k).map(|x| x as i16).collect(),
            water: vec![globe::LAND; k],
            rock: vec![3; k],
            rock_era: vec![1; k],
            koppen: vec![13; k],
            climate_n: 2,
            climate: vec![14; 24],
            ice: vec![0; k],
            grounds: vec![[1, 2, 3, 4, 5, 6]; k],
            rivers: vec![globe::River { a: [1.0, 0.0, 0.0], b: [0.0, 1.0, 0.0], q: 12.5 }],
            plates: globe::Plates { n: 2, plate: vec![1; 24], age_myr: vec![30; 24], kind: vec![0; 24], boundary: vec![0; 24], hotspots: vec![[0.0, 0.0, 1.0]] },
            film: Film { n: 2, era_myr: 50.0, per_era: 1, total: 3, frames: vec![Arc::new(globe::Frame { height_m: vec![-3; 24], plate: vec![2; 24] }); 3], turns: Vec::new() },
            land: globe::LandBits { n: 3, bits: vec![u64::MAX; 1] },
            home: Some((12.5, -40.0)),
            eras: 2,
            era_myr: 50.0,
        }
    }

    /// A host with no window: the assets the view lays, the keys, and settings of its own that
    /// the view must leave as they are.
    fn host() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::input::InputPlugin));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Font>().init_asset::<Image>();
        app.insert_resource(ClearColor(Color::srgb(0.66, 0.71, 0.56))).insert_resource(GlobalAmbientLight { color: Color::WHITE, brightness: 123.0, ..default() });
        app.add_plugins(PlanetPlugin);
        app
    }

    /// The planet's making, as the tests give it: a channel whose sender the test holds.
    fn given(app: &mut App) -> mpsc::Sender<Made> {
        let (tx, rx) = mpsc::channel();
        app.insert_resource(Making::new(rx, Source::Kept));
        tx
    }

    fn count<C: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<Entity, With<C>>().iter(app.world()).count()
    }

    /// Everything a view could leave behind, counted: its parts, and any camera, light, card or mesh.
    fn left(app: &mut App) -> [usize; 5] {
        [count::<Part>(app), count::<Camera>(app), count::<DirectionalLight>(app), count::<Node>(app), count::<Mesh3d>(app)]
    }

    fn done(app: &mut App) -> Vec<PlanetDone> {
        app.world_mut().resource_mut::<Messages<PlanetDone>>().drain().collect()
    }

    fn open(app: &mut App) -> mpsc::Sender<Made> {
        let tx = given(app);
        let mut ask = Ask::new(7);
        ask.guest = true;
        app.insert_resource(ask);
        app.update();
        let _ = tx.send(Made::Globe(Box::new(tiny_globe()), None));
        for _ in 0..3 {
            app.update();
        }
        tx
    }

    #[test]
    fn a_guest_opens_leaves_nothing_behind_and_opens_again() {
        let mut app = host();
        app.update();
        let before = left(&mut app);
        assert_eq!(before, [0; 5]);
        // open: the camera (not the host's default for cards), the cards on it, the faces
        let _tx = open(&mut app);
        assert!(app.world().resource::<View>().globe.is_some(), "the globe given is shown");
        let parts = count::<Part>(&mut app);
        assert!(parts > 10 && count::<Mesh3d>(&mut app) >= 12, "{parts} parts");
        assert_eq!(app.world_mut().query_filtered::<Entity, With<IsDefaultUiCamera>>().iter(app.world()).count(), 0, "a guest's camera took the host's cards");
        let cam = app.world_mut().query_filtered::<Entity, With<PlanetCam>>().single(app.world()).unwrap();
        let roots: Vec<Entity> = app.world_mut().query_filtered::<Entity, (With<Node>, Without<ChildOf>)>().iter(app.world()).collect();
        assert!(!roots.is_empty() && roots.iter().all(|&r| app.world().get::<UiTargetCamera>(r) == Some(&UiTargetCamera(cam))), "a card of the view's is not on its own camera");
        // Start here: the message, with the planet and the start, and nothing of the view's left
        let at = (12.345, -40.0);
        leave_with(&mut app.world_mut().resource_mut::<View>(), Some(at), true);
        app.update();
        assert_eq!(done(&mut app), vec![PlanetDone { picked: Some(at), seed: 7, globe: GlobeParams::game(), start: 0, begin: true }]);
        assert_eq!(left(&mut app), before, "parts, cameras, lights, cards or meshes left behind");
        for (gone, what) in [(app.world().get_resource::<Ask>().is_none(), "Ask"), (app.world().get_resource::<View>().is_none(), "View"), (app.world().get_resource::<Making>().is_none(), "Making"), (app.world().get_resource::<Orbit>().is_none(), "Orbit"), (app.world().get_resource::<ui::UiFont>().is_none(), "UiFont")] {
            assert!(gone, "{what} was left behind");
        }
        assert!(app.world().resource::<Handles>().today.is_empty() && app.world().resource::<Handles>().film.is_empty());
        assert_eq!(app.world().resource::<ClearColor>().0, Color::srgb(0.66, 0.71, 0.56));
        assert_eq!(app.world().resource::<GlobalAmbientLight>().brightness, 123.0);
        // and again: as many parts as the first time; Escape with nothing picked goes back
        let tx = open(&mut app);
        assert_eq!(count::<Part>(&mut app), parts, "opened again, the view is not what it was");
        app.world_mut().write_message(KeyboardInput { key_code: KeyCode::Escape, logical_key: Key::Escape, state: ButtonState::Pressed, text: None, repeat: false, window: Entity::PLACEHOLDER });
        app.update();
        assert_eq!(done(&mut app), vec![PlanetDone { picked: None, seed: 7, globe: GlobeParams::game(), start: 0, begin: false }]);
        assert_eq!(left(&mut app), before);
        // a planet still being made when the view was left: what it sends falls on a closed channel
        assert!(tx.send(Made::Failed("late".into())).is_err(), "the view still listens after it was left");
        // a third time, with a planet still on its way: leaving at once leaves nothing either
        let tx = given(&mut app);
        let mut ask = Ask::new(7);
        ask.guest = true;
        app.insert_resource(ask);
        app.update();
        assert!(app.world().resource::<Busy>().0, "a planet on its way is busy");
        leave_with(&mut app.world_mut().resource_mut::<View>(), None, false);
        app.update();
        assert_eq!(left(&mut app), before);
        assert!(!app.world().resource::<Busy>().0);
        drop(tx);
    }

    /// The planet's number stepped in the view, or Make planet with a setting turned, lays the
    /// view again for that planet: the same guest, the start and the flat map kept, the region
    /// gone with the planet it was on, and as many parts as before; leaving says the new planet.
    #[test]
    fn another_planet_asked_for_in_the_view_is_laid_in_its_place() {
        let mut app = host();
        app.update();
        let before = left(&mut app);
        let _tx = open(&mut app);
        let parts = count::<Part>(&mut app);
        {
            let mut v = app.world_mut().resource_mut::<View>();
            (v.start, v.flat) = (1, true);
            v.knobs.insert("rain".into(), 1.5);
        }
        let mut ask = app.world().resource::<Ask>().clone();
        ask.starts = vec!["Settled".into(), "Landfall".into()];
        let knobs = app.world().resource::<View>().knobs.clone();
        *app.world_mut().resource_mut::<Orbit>() = Orbit::at(40.0, -60.0, 2.0);
        ask_again(&mut app.world_mut().resource_mut::<View>(), &ask, 8, knobs);
        // (the planet is looked for again: given here, as the first was)
        app.update();
        let tx = given(&mut app);
        app.update();
        let _ = tx.send(Made::Globe(Box::new(tiny_globe()), None));
        for _ in 0..3 {
            app.update();
        }
        let a = app.world().resource::<Ask>();
        assert!(a.guest && a.seed == 8 && a.globe.knobs.get("rain") == Some(&1.5) && a.globe.lat.is_none(), "{a:?}");
        let v = app.world().resource::<View>();
        assert!(v.flat && v.start == 1 && v.region.is_none() && v.globe.is_some());
        // the camera where it looked, and not turned to the new planet's own region
        let o = *app.world().resource::<Orbit>();
        assert_eq!(o.to, (40.0, -60.0, 2.0), "the camera was not kept where it looked");
        assert_eq!(count::<Part>(&mut app), parts, "laid again, the view is not what it was");
        leave_with(&mut app.world_mut().resource_mut::<View>(), None, false);
        app.update();
        let d = done(&mut app);
        assert_eq!((d[0].seed, d[0].globe.knobs.get("rain"), d[0].start), (8, Some(&1.5), 1));
        assert_eq!(left(&mut app), before);
    }

    /// While the rivers wear the land the view shows it as it is worn, and never says it is today:
    /// the timeline goes as far as the wear has gone, the card says what runs, and the flat map
    /// shows it too; and all of that gives way to today once the planet is in.
    #[test]
    fn the_land_being_worn_is_shown_and_never_as_done() {
        let mut app = host();
        let tx = given(&mut app);
        let mut ask = Ask::new(7);
        ask.guest = true;
        app.insert_resource(ask);
        app.update();
        // behind another planet it says so, and not how far the other has gone
        assert!(app.world().resource::<View>().making.is_none());
        let _ = tx.send(Made::Waits(Behind::Another, Hold::default()));
        app.update();
        let says = app.world().resource::<View>().making.clone().expect("a card while it waits");
        assert_eq!((says.doing, says.words.as_str(), says.share), (Doing::Creating, WAITS, 0.0));
        let _ = tx.send(Made::Begun);
        app.update();
        assert!(app.world().resource::<View>().making.as_ref().is_some_and(|m| m.words != WAITS));
        let film = tiny_globe().film;
        let last = (film.total - 1) as f32;
        let _ = tx.send(Made::Film(film));
        app.update();
        app.world_mut().resource_mut::<View>().time = last;
        app.update();
        app.update();
        let shot = |grid: usize, step: usize| Made::Wear(Box::new(shown::Shot { grid, grids: 3, step, steps: 4, ice_age: false, height_m: vec![200; 24], rivers: vec![shown::River { a: [1.0, 0.0, 0.0], b: [0.0, 1.0, 0.0], q: 40.0 }] }));
        let mut before = 0.0;
        for (grid, step) in [(1, 1), (1, 4), (2, 2), (3, 4)] {
            let _ = tx.send(shot(grid, step));
            // (Flat map pressed halfway: the timeline stays where it is)
            if grid == 2 {
                show_flat(&mut app.world_mut().resource_mut::<View>(), true);
            }
            app.update();
            app.update();
            let v = app.world().resource::<View>();
            let w = v.wear_shown().expect("the land being worn is shown");
            assert_eq!((w.grid.0, w.step.0), (grid, step));
            assert!(v.time > last && v.time < v.today() && !v.at_today(), "{} of {}", v.time, v.today());
            assert!(w.share() > before && w.share() < 1.0);
            before = w.share();
            assert!(v.when().contains("being worn"), "{}", v.when());
            assert!(v.making.is_some(), "no card says the planet is being made");
            assert!(app.world().resource::<Busy>().0);
        }
        // Today asked for early goes as far as the wear has gone; from the start, Play shows the film again
        let mut v = app.world_mut().resource_mut::<View>();
        let today = v.today();
        set_time(&mut v, today);
        assert!(v.time < today && v.playing);
        set_time(&mut v, 0.0);
        assert!(!v.playing);
        play(&mut v);
        assert!(v.time == 0.0 && v.playing && !v.paused && v.wear_shown().is_none());
        // the flat map is painted off its thread and hangs over the globe
        for _ in 0..600 {
            app.update();
            if app.world().resource::<View>().film_flat {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(app.world().resource::<View>().film_flat, "the flat map does not show the film");
        assert!(!app.world().resource::<View>().flat_coming, "the note says the map is still being drawn");
        // the planet in: today, and nothing left of the making
        let _ = tx.send(Made::Globe(Box::new(tiny_globe()), None));
        app.update();
        app.update();
        let v = app.world().resource::<View>();
        assert!(v.at_today() && v.wear.is_none() && v.making.is_none() && v.flat);
    }

    /// What a press of `key` sends.
    fn key(app: &mut App, code: KeyCode, key: Key) {
        app.world_mut().write_message(KeyboardInput { key_code: code, logical_key: key, state: ButtonState::Pressed, text: None, repeat: false, window: Entity::PLACEHOLDER });
        app.update();
    }

    fn figures(app: &mut App, typed: &str) {
        for c in typed.chars() {
            key(app, KeyCode::Digit1, Key::Character(c.to_string().into()));
        }
    }

    /// The button `act` pressed, as the pointer presses it.
    fn press(app: &mut App, act: ui::Act) {
        let b = app.world_mut().query::<(Entity, &ui::Act)>().iter(app.world()).find(|(_, a)| **a == act).map(|(e, _)| e).expect("the button");
        *app.world_mut().get_mut::<Interaction>(b).unwrap() = Interaction::Pressed;
        app.update();
        if let Some(mut i) = app.world_mut().get_mut::<Interaction>(b) {
            *i = Interaction::None;
        }
    }

    /// A planet's making, as far as the view sees it: the turn come, under `hold`.
    fn being_made(app: &mut App, seed: u64) -> (mpsc::Sender<Made>, Hold) {
        let (tx, hold) = (given(app), Hold::default());
        if !app.world().contains_resource::<Ask>() {
            let mut ask = Ask::new(seed);
            ask.guest = true;
            app.insert_resource(ask);
        }
        let _ = tx.send(Made::Waits(Behind::Another, hold.clone()));
        let _ = tx.send(Made::Begun);
        app.update();
        app.update();
        (tx, hold)
    }

    /// Lexi 214: "You can't type in a new planet number when creating a planet"; and "it'd be nice
    /// if you could easily pause it and choose your settings before starting it again". A number
    /// typed while a planet is made asks for that planet at once, and its figures choose no
    /// layer; while the making is paused, the number and the settings are only chosen, and Make
    /// planet begins the two together.
    #[test]
    fn a_planets_number_is_typed_and_a_making_paused_while_the_next_is_chosen() {
        let mut app = host();
        let (_tx, hold) = being_made(&mut app, 7);
        let layer = app.world().resource::<View>().layer;
        // typed, with a slip mended and a letter that is no figure, and let go
        press(&mut app, ui::Act::Number);
        figures(&mut app, "12x");
        assert_eq!(app.world().resource::<View>().typing.as_deref(), Some("12"));
        key(&mut app, KeyCode::Escape, Key::Escape);
        let v = app.world().resource::<View>();
        assert!(v.typing.is_none() && v.remake.is_none() && v.leaving.is_none(), "Escape let more go than the number");
        // paused: the making asked to wait, the film with it, and the card says so
        press(&mut app, ui::Act::Hold);
        app.update();
        let v = app.world().resource::<View>();
        assert!(v.paused && !v.playing && v.making.as_ref().is_some_and(|m| m.doing == Doing::Paused));
        press(&mut app, ui::Act::Number);
        figures(&mut app, "481");
        key(&mut app, KeyCode::Backspace, Key::Backspace);
        figures(&mut app, "2");
        key(&mut app, KeyCode::Enter, Key::Enter);
        press(&mut app, ui::Act::Planet(1));
        app.world_mut().resource_mut::<View>().knobs.insert("rain".into(), 1.5);
        app.update();
        let v = app.world().resource::<View>();
        assert_eq!((v.number, v.layer), (Some(483), layer), "the number is only chosen while paused, and its figures choose no layer");
        assert_eq!(app.world().resource::<Ask>().seed, 7);
        // Make planet: the two together, and nothing left of the choice or the pause
        press(&mut app, ui::Act::Make);
        let (_tx, next) = being_made(&mut app, 0);
        let a = app.world().resource::<Ask>();
        assert!(a.seed == 483 && a.globe.knobs.get("rain") == Some(&1.5), "{a:?}");
        let v = app.world().resource::<View>();
        assert!(!v.paused && v.number.is_none() && v.being_made());
        assert!(!hold.stopped() && !next.stopped(), "given up here, where the tests' planets have no making of their own");
        // and typed while it is made, not paused: asked for at once
        press(&mut app, ui::Act::Number);
        figures(&mut app, "15");
        key(&mut app, KeyCode::Enter, Key::Enter);
        let (_tx, _hold) = being_made(&mut app, 0);
        assert_eq!(app.world().resource::<Ask>().seed, 15);
        // a view left while paused lets the making go on: the page may be waiting for that planet
        press(&mut app, ui::Act::Hold);
        leave_with(&mut app.world_mut().resource_mut::<View>(), None, false);
        app.update();
        assert!(app.world().get_resource::<View>().is_none());
    }

    /// Lexi 215: "can you hide the UI with tab like in game to see it better?" Tab puts every card
    /// out of sight and leaves the flat map, Tab again or Escape brings them back, and Escape does
    /// nothing else then; a Tab while the planet's number is typed puts the number in.
    #[test]
    fn tab_puts_the_cards_out_of_sight_and_leaves_the_planet() {
        let mut app = host();
        let (_tx, _hold) = being_made(&mut app, 7);
        // (pressed, and let go again, so that the next press is one)
        fn pressed(app: &mut App, code: KeyCode, k: Key) {
            key(app, code, k);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(code);
        }
        fn shown(app: &mut App) -> (usize, usize) {
            let mut q = app.world_mut().query_filtered::<&Visibility, (With<Part>, With<Node>, Without<ChildOf>, Without<flat::FlatFrame>)>();
            let all: Vec<bool> = q.iter(app.world()).map(|v| *v != Visibility::Hidden).collect();
            (all.iter().filter(|s| **s).count(), all.len())
        }
        let (there, all) = shown(&mut app);
        assert!(all > 5 && there == all, "{there} of {all} cards shown at first");
        pressed(&mut app, KeyCode::Tab, Key::Tab);
        assert_eq!(shown(&mut app), (0, all));
        let mut map = app.world_mut().query_filtered::<&Visibility, With<flat::FlatFrame>>();
        assert!(map.iter(app.world()).all(|v| *v != Visibility::Hidden), "the flat map went with the cards");
        pressed(&mut app, KeyCode::Tab, Key::Tab);
        assert_eq!(shown(&mut app), (all, all));
        // Escape brings them back and leaves the view, a guest's, where it is
        pressed(&mut app, KeyCode::Tab, Key::Tab);
        pressed(&mut app, KeyCode::Escape, Key::Escape);
        assert_eq!(shown(&mut app), (all, all));
        assert!(app.world().get_resource::<View>().is_some_and(|v| v.leaving.is_none()), "Escape left the view too");
        // the number's own Tab
        press(&mut app, ui::Act::Hold);
        press(&mut app, ui::Act::Number);
        figures(&mut app, "12");
        pressed(&mut app, KeyCode::Tab, Key::Tab);
        assert_eq!((app.world().resource::<View>().number, shown(&mut app)), (Some(12), (all, all)));
    }

    /// The one planet this view makes: another asked for gives it up, the same asked for again
    /// goes on under the hold it has, and once it is done nothing is left to give up.
    #[test]
    fn another_planet_asked_for_gives_up_the_one_being_made() {
        let (behind, first) = take_over("a");
        assert_eq!(behind, Behind::Another);
        let (behind, again) = take_over("a");
        assert!(behind == Behind::Itself && again.same(&first) && !first.stopped());
        let (behind, second) = take_over("b");
        assert!(behind == Behind::LettingGo && first.stopped() && !second.stopped());
        // (the first's thread ends after the second has taken over, and must not end its hold)
        drop(Over(first));
        assert_eq!(take_over("b").0, Behind::Itself);
        drop(Over(second));
        let (behind, third) = take_over("c");
        assert_eq!(behind, Behind::Another);
        drop(Over(third));
    }

    /// Eras that come all at once and a little unevenly are played evenly: once the first is
    /// under way the film never stands still and never runs, whatever the time an era takes.
    #[test]
    fn the_film_goes_evenly_while_the_eras_come_unevenly() {
        const DT: f32 = 1.0 / 60.0;
        for era_s in [0.6f32, 1.5, 3.0, 7.5] {
            let (mut pace, mut time, mut newest, most) = (Pace::default(), 0.0f32, 0.0f32, 8.0 / ERA_S);
            let mut speeds = Vec::new();
            for era in 0..12 {
                // (a tenth longer or shorter than the last, by turns, as planet 7's were)
                let this = era_s * if era % 2 == 0 { 0.95 } else { 1.05 };
                for _ in 0..(this / DT) as usize {
                    pace.since += DT;
                    time += pace.step(DT, newest - time, most, true);
                    assert!(time <= newest);
                    if era >= 3 {
                        speeds.push(pace.speed);
                    }
                }
                pace.came();
                newest += 8.0;
            }
            let (low, high) = speeds.iter().fold((f32::MAX, 0.0f32), |(l, h), &s| (l.min(s), h.max(s)));
            assert!(low > 0.6 * high && high <= most, "eras of {era_s} s: the film goes at {low:.2} to {high:.2} pictures a second");
        }
    }

    /// A watched view shows the region its game will play, outlined and turned to the viewer, and
    /// lingers there.
    #[test]
    fn a_watched_globe_shows_the_region_chosen() {
        let mut app = host();
        let tx = given(&mut app);
        let mut ask = Ask::new(7);
        (ask.guest, ask.watch) = (true, true);
        (ask.globe.lat, ask.globe.lon) = (Some(-20.0), Some(100.0));
        app.insert_resource(ask);
        app.update();
        // (land with sea enough about every place: each other cell)
        let mut g = tiny_globe();
        g.land.bits = vec![0x5555_5555_5555_5555; 1];
        let _ = tx.send(Made::Globe(Box::new(g), None));
        app.update();
        app.update();
        let at = picked_at(app.world().resource::<View>()).expect("the region chosen is shown");
        let o = *app.world().resource::<Orbit>();
        assert!((o.lat as f64 - at.0).abs() < 1.0 && (o.lon as f64 - at.1).abs() < 1.0, "looks at {}, {} and the region is at {at:?}", o.lat, o.lon);
        let seen = |app: &mut App, which: Outline| app.world_mut().query::<(&Outline, &Visibility)>().iter(app.world()).any(|(o, v)| *o == which && *v == Visibility::Inherited);
        assert!(seen(&mut app, Outline::Picked) && !seen(&mut app, Outline::Home));
        assert!((linger(0.0) - 0.2).abs() < 1e-6 && (linger(180.0) - 1.0).abs() < 1e-6 && linger(-30.0) == linger(30.0));
    }

    #[test]
    fn the_making_fills_its_bar_in_order_and_says_what_runs() {
        let wear = |grid: usize, step: usize, steps: usize| Wearing { count: 1, grid: (grid, 3), step: (step, steps), ice_age: grid > 1, frame: Arc::new(globe::Frame { height_m: vec![], plate: vec![] }), rivers: Arc::new(vec![]) };
        let mut parts = vec![making_share("", None), making_share("the plates", None), making_share("the plates, era 5 of 5", None), making_share("the rivers' wear", None)];
        for (g, k, n) in [(1, 1, 30), (1, 30, 30), (2, 6, 12), (2, 12, 12), (3, 1, 8), (3, 8, 8)] {
            parts.push(making_share(&format!("the rivers' wear, grid {g} of 3"), Some(&wear(g, k, n))));
        }
        parts.push(making_share("the game's region", None));
        assert!(parts.windows(2).all(|w| w[0] < w[1]), "{parts:?}");
        assert!(parts.iter().all(|p| (0.0..1.0).contains(p)));
        assert_eq!(making_words("the plates, era 3 of 5", None), "Plates moving · era 3 of 5");
        assert_eq!(making_words("the rivers' wear, grid 2 of 3", Some(&wear(2, 5, 12))), "Rivers wearing the land · grid 2 of 3, step 5 of 12 · ice age, sea lower");
        assert_eq!(making_words("the rivers' wear, grid 3 of 3", Some(&wear(3, 8, 8))), "Climate and water on the worn land");
        assert_eq!(making_words("the layers", None), "The layers");
    }

    /// A region picked says at once the key grounds it lacks, read from the globe alone: the
    /// grounds each point keeps, node by node, through the rule the game's mines are laid by
    /// (`globeland::key_fields`), the sea's water at a shore with them.
    #[test]
    fn a_region_says_its_key_grounds_from_the_globe_alone() {
        assert_eq!(globe::GROUNDS, globeland::KEY_GROUNDS.map(|(_, g)| g), "the globe keeps the core's key grounds, in its order");
        assert_eq!((globe::GROUNDS[globe::IRON], globe::GROUNDS[globe::COAL]), ("iron", "coal"));
        let mut g = tiny_globe();
        // iron, copper, fireclay and limestone within reach everywhere, no coal, and no salt but the sea's
        g.grounds = vec![[255, 0, 255, 0, 255, 255]; g.grounds.len()];
        let place = |q: isostate_globe::grid::V3| (q[2].asin().to_degrees(), q[1].atan2(q[0]).to_degrees());
        let (la, lo) = place(globe::vertex(g.n, 0, 2, 2));
        let fields = key_grounds_of(&g, &region_frame(&g, la, lo));
        assert_eq!(globeland::key_lacking(&fields), ["coal", "salt"]);
        let (lacks, little) = grounds_words(&fields);
        assert_eq!(grounds_line(&lacks, &little), "lacks coal, salt: goods that need them can never be made here");
        // the sea across the region's east half: a shore, and the sea's water at hand for salt
        let s = globe::side(g.n);
        for j in 0..s {
            for i in 3..s {
                g.water[globe::index(g.n, 0, i, j)] = globe::SEA;
            }
        }
        let (a, b) = (globe::vertex(g.n, 0, 2, 2), globe::vertex(g.n, 0, 3, 2));
        let (la, lo) = place(isostate_globe::grid::unit([a[0] + b[0], a[1] + b[1], a[2] + b[2]]));
        let frame = region_frame(&g, la, lo);
        let (lacks, little) = grounds_words(&key_grounds_of(&g, &frame));
        assert_eq!(grounds_line(&lacks, &little), "lacks coal: goods that need it can never be made here");
        // coal at its floor (the grade 23 of 255 is 0.09, twice which is 0.18): little, and not lacking
        for v in g.grounds.iter_mut() {
            v[globe::COAL] = 23;
        }
        let (lacks, little) = grounds_words(&key_grounds_of(&g, &frame));
        assert_eq!((lacks.as_slice(), little.as_slice()), ([].as_slice(), ["coal"].as_slice()));
        assert_eq!(grounds_line(&lacks, &little), "little coal: perhaps too little to mine");
        assert_eq!(grounds_line(&["copper"], &["coal", "iron"]), "lacks copper: goods that need it can never be made here. Little coal, iron: perhaps too little to mine");
        assert_eq!(grounds_line(&[], &[]), "holds all six key grounds: iron, coal, copper, salt, clay, limestone");
    }

    #[test]
    fn a_region_chosen_is_carried_as_the_command_line_rounds_it() {
        let mut view = View::new();
        let g = tiny_globe();
        assert_eq!(picked_at(&view), None);
        view.region = Some(Region { asked: (12.3, -40.0), area: Some(region_frame(&g, 12.34567, -40.00049)), facts: Vec::new(), grounds: None });
        let at = picked_at(&view).expect("a region picked");
        assert_eq!(at, (12.346, -40.0));
        let args = Ask::new(7).game_args(Some(at));
        assert!(args.contains(&format!("lat={},lon={}", at.0, at.1)), "{args:?}");
    }
}
