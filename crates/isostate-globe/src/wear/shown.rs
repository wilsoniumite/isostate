//! The land shown as the rivers wear it, to whoever watches (`watch`), as
//! `progress::watch` shows the plates as they move. The wear calls `step`
//! after each of its steps and gives it the land to read and not to write, so
//! that a planet watched is the same to the bit (`tests/watched.rs`); and
//! since nothing here can alter a planet, this file and the lines that call it
//! are no part of the planet's key: a change here makes no kept planet again
//! (the core's `globeland/maker.rs`, `WATCHING`).
//!
//! And here a making is held (`Hold`): stood still while whoever asked for it
//! thinks again, or given up for another (Lexi 214: "it'd be nice if you could
//! easily pause it and choose your settings before starting it again").

use std::any::Any;
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use rayon::prelude::*;

use super::{Level, NONE, Routing, blocks, mean_by};
use crate::Planet;

/// The land as the rivers wear it, after a step of the wear, sent to whoever
/// watches (`watch`; Stella, 21 December 2026: "it's unclear when the
/// rivers wear is running in the background, either we need some way to
/// visualize which would be my favourite, or just put up a fat loading bar in
/// the middle").
#[derive(Clone, Debug)]
pub struct Shot {
    /// Which grid of the wear, from 1, and of how many.
    pub grid: usize,
    pub grids: usize,
    /// Which step on that grid is done, from 1, and of how many.
    pub step: usize,
    pub steps: usize,
    /// Whether the step was worn in an ice age, its sea lower than today's.
    pub ice_age: bool,
    /// The ground on the film's grid (`Planet::frame_grid`), each cell the mean
    /// of the wear's cells in it, m against the sea as it stands in that step
    /// (lower in an ice age).
    pub height_m: Vec<i16>,
    /// The rivers that carry the watcher's least water or more.
    pub rivers: Vec<River>,
}

/// A stretch of river in a `Shot`, from a cell's middle to the next: unit
/// points and the water, m³/s.
#[derive(Clone, Copy, Debug)]
pub struct River {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub q: f32,
}

type Watcher = (f32, Box<dyn Fn(Shot) + Send>);

static WATCHER: Mutex<Option<Watcher>> = Mutex::new(None);

/// Watch the wear of the planets made from now on: after every step a
/// `Shot`, its rivers those of `least_q` m³/s or more, is handed to `f` on
/// the thread that wears the planet, until `unwatch`. The picture is read
/// from the land as it stands: a planet watched is the same to the bit.
pub fn watch(least_q: f32, f: impl Fn(Shot) + Send + 'static) {
    if let Ok(mut w) = WATCHER.lock() {
        *w = Some((least_q, Box::new(f)));
    }
}

/// Stop watching the wear.
pub fn unwatch() {
    if let Ok(mut w) = WATCHER.lock() {
        *w = None;
    }
}

/// The least water the wear's watcher asks of a river, if anyone watches.
fn watched() -> Option<f32> {
    WATCHER.lock().ok().and_then(|w| w.as_ref().map(|w| w.0))
}

/// Hand a picture of the wear to whoever watches it.
fn show(shot: Shot) {
    if let Ok(w) = WATCHER.lock()
        && let Some((_, f)) = w.as_ref()
    {
        f(shot);
    }
}

/// The land after a step of the wear handed to whoever watches it
/// (`watch`): read from the level as it stands and nothing
/// written, so that a planet watched is the same to the bit. `to_film` is the
/// film's cell each of the level's cells lies in, worked out once a level.
pub(super) fn step(p: &Planet, lv: &Level, r: &Routing, to_film: &mut Vec<u32>, grid: (usize, usize), step: (usize, usize), ice_age: bool) {
    let Some(least_q) = watched() else { return };
    let fg = &p.frame_grid;
    if to_film.is_empty() {
        *to_film = blocks(&lv.grid, fg);
    }
    // (every cell of the film's grid holds some of a finer one's; a coarser wear leaves some empty)
    let mean = mean_by(to_film, fg.cells(), |c| lv.z[c], |k| lv.z[lv.grid.cell_of(fg.centre(k))]);
    let height_m = mean.iter().map(|z| z.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16).collect();
    let rivers = (0..lv.grid.cells())
        .into_par_iter()
        .filter_map(|c| {
            let to = r.rcv[c];
            (!lv.sea[c] && to != NONE && r.lake[c] == NONE && r.q[c] >= least_q).then(|| River { a: lv.centre[c], b: lv.centre[to as usize], q: r.q[c] })
        })
        .collect();
    show(Shot { grid: grid.0, grids: grid.1, step: step.0, steps: step.1, ice_age, height_m, rivers });
    stand();
}

/// A hold on a planet's making, for whoever asked for it: the making done
/// `under` it stands still while it is asked to `wait`, goes on from there at
/// `go`, and is given up at `stop`. It listens only where a picture of it has
/// just been shown (`stand`): after a step of the plates, half a second long
/// (but an era's last, which has the era's wear in it, some seconds), or of
/// the wear. Standing still costs the processor nothing, and a planet that stood and went on is the same to the
/// bit: nothing of it is read or written here (`tests/watched.rs`).
#[derive(Clone, Debug, Default)]
pub struct Hold(Arc<Held>);

#[derive(Debug, Default)]
struct Held {
    asked: Mutex<Asked>,
    changed: Condvar,
    stands: AtomicBool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Asked {
    #[default]
    Go,
    Wait,
    Stop,
}

/// What a making given up is unwound with, so that `Hold::under` knows it from a fault.
struct GivenUp;

thread_local! {
    /// The hold the making on this thread is done under.
    static MINE: RefCell<Option<Hold>> = const { RefCell::new(None) };
}

impl Hold {
    /// Ask the making to stand still at its next picture.
    pub fn wait(&self) {
        self.ask(Asked::Wait);
    }

    /// Ask it to go on.
    pub fn go(&self) {
        self.ask(Asked::Go);
    }

    /// Give it up, for good: neither `go` nor `wait` takes that back.
    pub fn stop(&self) {
        self.ask(Asked::Stop);
    }

    fn ask(&self, what: Asked) {
        if let Ok(mut asked) = self.0.asked.lock()
            && *asked != Asked::Stop
        {
            *asked = what;
        }
        self.0.changed.notify_all();
    }

    /// Whether the making has come to where it listens and stands still there.
    pub fn stands(&self) -> bool {
        self.0.stands.load(Ordering::Relaxed)
    }

    /// Whether it was given up.
    pub fn stopped(&self) -> bool {
        self.0.asked.lock().is_ok_and(|a| *a == Asked::Stop)
    }

    /// Whether the two are a hold on the same making.
    pub fn same(&self, other: &Hold) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// `f`, a making, done under this hold: what it gives, or None where it was given up on the way.
    pub fn under<R>(&self, f: impl FnOnce() -> R) -> Option<R> {
        let before = MINE.replace(Some(self.clone()));
        let ended = catch_unwind(AssertUnwindSafe(f));
        // (the thread as it was, however `f` ended)
        MINE.set(before);
        match ended {
            Ok(made) => Some(made),
            Err(why) if why.is::<GivenUp>() => None,
            Err(fault) => resume_unwind(fault),
        }
    }
}

/// Where a making listens to its hold (`Hold`), after each picture shown of
/// it: waits here while it is asked to, and ends here, its thread unwound to
/// `Hold::under`, once it is given up. A making under no hold goes by.
pub(crate) fn stand() {
    let Some(hold) = MINE.with_borrow(|m| m.clone()) else { return };
    let held = &hold.0;
    let Ok(mut asked) = held.asked.lock() else { return };
    while *asked == Asked::Wait {
        held.stands.store(true, Ordering::Relaxed);
        asked = match held.changed.wait(asked) {
            Ok(a) => a,
            Err(_) => return,
        };
    }
    held.stands.store(false, Ordering::Relaxed);
    let over = *asked == Asked::Stop;
    drop(asked);
    if over {
        let why: Box<dyn Any + Send> = Box::new(GivenUp);
        resume_unwind(why);
    }
}
