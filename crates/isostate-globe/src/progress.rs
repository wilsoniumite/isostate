//! What the making of a planet is doing now, in a few words, for a screen
//! that waits on it (stage 5b: the game's new-game screen says the era the
//! plates are in, then the wear's grid). Nothing here changes the planet: it
//! is a line of text the making writes and anyone may read.
//!
//! One line for the whole program: two planets made at once write over each
//! other's line, which is only a waiting screen's loss.

use std::sync::Mutex;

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
