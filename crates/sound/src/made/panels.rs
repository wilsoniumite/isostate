//! What the panels say: of wood and thin metal, small, and all in the key of the bell.

use super::{HIGH, MID, Made, PANEL_LOUD, short_of};
use crate::tape::*;
use base::Chance;

/// A block of hard wood of the size of a die is tapped.
pub(super) fn click(luck: Chance) -> Made {
    short_of(luck, 4, PANEL_LOUD - 4.0, |l| {
        let hz = 1318.5 * between(l.why("hz"), 0.985, 1.015);
        struck(HIGH, &[(hz, 0.045, 1.0), (hz * 2.42, 0.022, 0.38), (hz * 0.5, 0.05, 0.3)], 0.000_45)
    })
}

/// A tongue of a thumb piano: a round note with a short high ring at its beginning.
fn tongue(hz: f32, ring: f32, l: Chance) -> Tape {
    struck(MID, &[(hz, ring, 1.0), (hz * TONGUE[1] * between(l, 0.98, 1.02), ring * 0.12, 0.13), (hz * 2.0, ring * 0.3, 0.07)], 0.0013)
}

fn two(luck: Chance, first: f32, second: f32) -> Made {
    short_of(luck, 3, PANEL_LOUD - 2.0, |l| {
        let mut out = Tape::silent(MID, 0.02);
        out.lay_and_grow(&tongue(first, 0.30, l.nth(1)), 0.0, 0.75);
        out.lay_and_grow(&tongue(second, 0.42, l.nth(2)), between(l.why("gap"), 0.060, 0.072), 1.0);
        out
    })
}

/// G and C upward: something has come.
pub(super) fn open(luck: Chance) -> Made { two(luck, 391.995, 523.25) }
/// The same two downward: it has gone.
pub(super) fn close(luck: Chance) -> Made { two(luck, 523.25, 391.995) }

/// Small bars of metal, struck with a soft hammer: C, E, G and the C above.
pub(super) fn good_news(luck: Chance) -> Made {
    short_of(luck, 3, PANEL_LOUD, |l| {
        let mut out = Tape::silent(HIGH, 0.02);
        let mut at = 0.0;
        for (n, hz) in [523.25, 659.26, 783.99, 1046.5].into_iter().enumerate() {
            let one = l.why("bar").nth(n as i64);
            let last = n == 3;
            out.lay_and_grow(&struck(HIGH, &bar(&BAR[..3], hz, if last { 1.5 } else { 0.9 }, 1.25, 0.24), 0.0011), at, if last { 1.0 } else { between(one, 0.6, 0.75) });
            at += between(one.nth(1), 0.088, 0.100);
        }
        out.echoing(0.5, 9.0, 3500.0, 0.12)
    })
}

/// Low wooden bars, whose second note is tuned two octaves above the first: E flat, and C
/// under it. Grave, and no alarm.
pub(super) fn bad_news(luck: Chance) -> Made {
    short_of(luck, 3, PANEL_LOUD, |l| {
        let mut out = Tape::silent(MID, 0.02);
        for (at, hz, loud) in [(0.0, 311.13, 0.85), (between(l.why("gap"), 0.20, 0.22), 261.63, 1.0)] {
            out.lay_and_grow(&struck(MID, &[(hz, 0.75, 1.0), (hz * 4.0, 0.16, 0.16), (hz * 9.9, 0.05, 0.05)], 0.0019), at, loud);
        }
        out.echoing(0.5, 9.0, 1800.0, 0.12)
    })
}
