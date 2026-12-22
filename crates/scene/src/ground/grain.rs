//! Evenness with a little life in it: values that wander slowly over the land and come out
//! the same whoever asks, from the spot alone. They shape the edge of a wood and the bend
//! of a hedge. No pattern of them repeats, and none knows where a tract or a patch ends.

use base::{Key, maths};

fn lattice(x: i64, y: i64, of: Key) -> f64 {
    let k = of.and((x as u64).wrapping_mul(0x9e37_79b9) ^ (y as u64).rotate_left(32));
    (k.0 >> 11) as f64 / (1u64 << 53) as f64
}

/// Slow hills and hollows, 0 to 1, about so many metres from one to the next.
pub(crate) fn slow(at: [f64; 2], wave_m: f64, of: Key) -> f64 {
    // Turned, so that its rows lie along nothing else on the map.
    let turn = (of.0 % 628) as f64 / 100.0;
    let (c, s) = (maths::cos(turn), maths::sin(turn));
    let (x, y) = ((at[0] * c - at[1] * s) / wave_m, (at[0] * s + at[1] * c) / wave_m);
    let (i, j) = (x.floor(), y.floor());
    let smooth = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (smooth(x - i), smooth(y - j));
    let (i, j) = (i as i64, j as i64);
    let row = |j: i64| maths::lerp(lattice(i, j, of), lattice(i + 1, j, of), u);
    maths::lerp(row(j), row(j + 1), v)
}

/// The same from -1 to 1.
pub(crate) fn sway(at: [f64; 2], wave_m: f64, of: Key) -> f64 { slow(at, wave_m, of) * 2.0 - 1.0 }

/// Patches with ragged edges: a value from 0 to 1 of which every tenth takes up about a
/// tenth of the land. Whatever covers a third of the ground is found where it is below a
/// third.
pub(crate) fn patches(at: [f64; 2], wave_m: f64, of: Key) -> f64 {
    let sum = slow(at, wave_m, of) + 0.45 * slow(at, wave_m / 2.7, of.and(1)) + 0.18 * slow(at, wave_m / 7.0, of.and(2));
    // The sum heaps up round its middle; this spreads it evenly again.
    let from_middle = (sum - 0.815) / 0.245;
    1.0 / (1.0 + maths::exp(-1.7 * from_middle))
}

/// A number from 0 to 1 that belongs to something for good.
pub(crate) fn unit(key: Key, why: u64) -> f64 { (key.and(why).0 >> 11) as f64 / (1u64 << 53) as f64 }
