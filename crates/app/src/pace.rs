//! When the next picture is due.
//!
//! A picture is drawn when something moves or somebody has done something, never oftener
//! than the player allows, and otherwise only now and then: a paused region is a picture,
//! and the computer has peace.

use crate::behind::Seen;
use std::time::{Duration, Instant};

/// Nothing moves. What other threads have finished is still taken in soon enough.
const AT_REST: Duration = Duration::from_millis(1000);
/// In view beside something else: smooth enough for carts and smoke.
const BESIDE: Duration = Duration::from_millis(33);
/// Covered. Pictures nobody sees, for the sake of what they take in.
const BEHIND: Duration = Duration::from_secs(5);

pub struct Pace {
    /// When the last picture was begun.
    last: Instant,
    /// The screens want another one soon.
    again: bool,
    /// Something was pressed, moved or resized since.
    touched: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Due { Now, At(Instant) }

impl Pace {
    pub fn new() -> Pace { Pace { last: now(), again: true, touched: true } }

    pub fn touch(&mut self) { self.touched = true; }

    /// A picture begins. Gives the seconds since the one before.
    pub fn begin(&mut self) -> f32 {
        let now = now();
        let since = now.duration_since(self.last);
        self.last = now;
        self.touched = false;
        since.as_secs_f32()
    }
    pub fn end(&mut self, again: bool) { self.again = again; }

    /// `most` is how many pictures a second there may be.
    pub fn next(&self, seen: Seen, most: u32) -> Due {
        let limit = Duration::from_secs_f64(1.0 / f64::from(most.max(1)));
        let gap = match seen {
            Seen::Behind => BEHIND,
            _ if !(self.again || self.touched) => AT_REST,
            Seen::Beside => limit.max(BESIDE),
            Seen::Front => limit,
        };
        let at = self.last + gap;
        if at <= now() { Due::Now } else { Due::At(at) }
    }
}

impl Default for Pace {
    fn default() -> Pace { Pace::new() }
}

#[allow(clippy::disallowed_methods)]
pub fn now() -> Instant { Instant::now() }
