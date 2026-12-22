//! The land shown as the rivers wear it, to whoever watches (`watch`), as
//! `progress::watch` shows the plates as they move. The wear calls `step`
//! after each of its steps and gives it the land to read and not to write, so
//! that a planet watched is the same to the bit (`tests/watched.rs`); and
//! since nothing here can alter a planet, this file and the lines that call it
//! are no part of the planet's key: a change here makes no kept planet again
//! (the core's `globeland/maker.rs`, `WATCHING`).

use std::sync::Mutex;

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
}
