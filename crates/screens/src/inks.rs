//! Colours of lines, bars and marks on the screens, out of the one box that `ui` keeps. The
//! map has its own from `views`.
//!
//! Lines carry their names, so no colour has to be told from another by hue alone.

use base::*;
use ui::look::Look;

pub(crate) type Ink = [f32; 4];

pub(crate) fn navy() -> Ink { Look::navy() }
pub(crate) fn brown() -> Ink { Look::brown() }
pub(crate) fn orange() -> Ink { Look::orange() }
pub(crate) fn rises() -> Ink { Look::rises() }
pub(crate) fn falls() -> Ink { Look::falls() }
pub(crate) fn gold() -> Ink { Look::gold() }
pub(crate) fn grey() -> Ink { Look::faint() }
/// A little darker than the panel, for what is empty in a bar.
pub(crate) fn pale() -> Ink { Look::tan() }
/// What stands above the ground on a line over the map, by day and by night.
pub(crate) fn light() -> Ink { [1.0, 1.0, 1.0, 1.0] }
pub(crate) const NONE: Ink = [0.0, 0.0, 0.0, 0.0];

/// Parts of a whole, one after another.
pub(crate) fn part(n: usize) -> Ink { Look::kind(n) }

pub(crate) fn faint(ink: Ink, much: f32) -> Ink { [ink[0], ink[1], ink[2], ink[3] * much] }

/// A thing keeps its colour from graph to graph, because the colour comes from its key.
pub(crate) fn of_key(key: Key) -> Ink { Look::kind((key.0 % Look::KINDS_THERE_ARE as u64) as usize) }

/// The same for several on one graph. Two that have the same colour cannot be told apart
/// there, so whoever comes later takes the next one that is free.
pub(crate) fn apart(keys: &[Key]) -> Vec<Ink> {
    let many = Look::KINDS_THERE_ARE;
    let mut taken = vec![false; many];
    keys.iter()
        .map(|k| {
            let own = (k.0 % many as u64) as usize;
            let n = (0..many).map(|i| (own + i) % many).find(|n| !taken[*n]).unwrap_or(own);
            taken[n] = true;
            Look::kind(n)
        })
        .collect()
}

/// From pale to dark in one ink, for how much there is of something.
pub(crate) fn shade(ink: Ink, share: f32) -> Ink {
    let s = 0.15 + 0.85 * share.clamp(0.0, 1.0);
    let from = pale();
    let mix = |a: f32, b: f32| a + (b - a) * s;
    [mix(from[0], ink[0]), mix(from[1], ink[1]), mix(from[2], ink[2]), 1.0]
}
