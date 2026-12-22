//! What the making of a planet is doing now, for a screen that waits on it
//! (stage 5b: the game's new-game screen says the era the plates are in, then
//! the wear's grid): a few words (`say`), and, for a screen that watches the
//! planet form (`watch`), a picture of the plates after every step of every era
//! (Stella's note to Lexi of 17 December 2026, "The planet seen forming, era by
//! era, while it is being made"). Nothing here changes the planet: the words are
//! a line of text the making writes and anyone may read, and a picture is taken
//! of the plates as they stand, the planet watched the same to the bit as one
//! that is not (`plates::make`).
//!
//! One line and one watcher for the whole program: two planets made at once
//! write over each other's line and send their pictures to the one watcher,
//! which is only a waiting screen's loss (the game makes one at a time).

use std::sync::Mutex;

use crate::plates::{Frame, Turn};

static NOW: Mutex<String> = Mutex::new(String::new());

/// Say what the making is doing now.
pub fn say(what: impl Into<String>) {
    if let Ok(mut now) = NOW.lock() {
        *now = what.into();
    }
}

/// What the making last said it was doing; empty before anything has been made.
pub fn now() -> String {
    NOW.lock().map(|n| n.clone()).unwrap_or_default()
}

/// The plates as they stood after a step of an era, sent to whoever watches the
/// planet being made (`watch`): which step of which era (step 0 of era 0 the
/// planet's start, the era's last step its end), how many of each the planet
/// has and how long an era is, Myr, the picture (as `Planet::frames` keeps the start and each era's end),
/// and how the crust moved from the picture before (none for the start).
#[derive(Clone, Debug)]
pub struct Shot {
    pub era: usize,
    pub step: usize,
    pub eras: usize,
    pub steps: usize,
    pub era_myr: f64,
    pub frame: Frame,
    pub turn: Option<Turn>,
}

type Watcher = Box<dyn Fn(Shot) + Send>;

static WATCHER: Mutex<Option<Watcher>> = Mutex::new(None);

/// Watch the planets made from now on: every step's picture is handed to `f`,
/// on the thread that makes the planet, until `unwatch`. A planet made with
/// none watching takes no pictures but the eras' ends it keeps.
pub fn watch(f: impl Fn(Shot) + Send + 'static) {
    if let Ok(mut w) = WATCHER.lock() {
        *w = Some(Box::new(f));
    }
}

/// Stop watching.
pub fn unwatch() {
    if let Ok(mut w) = WATCHER.lock() {
        *w = None;
    }
}

/// Whether anyone watches.
pub(crate) fn watched() -> bool {
    WATCHER.lock().is_ok_and(|w| w.is_some())
}

/// Hand a picture to whoever watches.
pub(crate) fn show(shot: Shot) {
    if let Ok(w) = WATCHER.lock()
        && let Some(f) = w.as_ref()
    {
        f(shot);
    }
    // (the planet's making waits or ends here where whoever asked for it says so: `shown::Hold`)
    crate::wear::shown::stand();
}
