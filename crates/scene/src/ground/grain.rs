//! Evenness with a little life in it: values that wander slowly over the land and come out
//! the same whoever asks, from the spot alone. They shape the edge of a wood and the bend
//! of a hedge. No pattern of them repeats, and none knows where a tract or a patch ends.

use base::{Key, maths};
#[cfg(test)]
use base::key_of;
use rayon::prelude::*;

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

/// The same as [`patches`] for whoever asks for every spot of a region: what its waves go by is looked up once.
pub(crate) struct Patches { waves: [Wave; 3] }
struct Wave { turned: [f64; 2], wave_m: f64, high: f64, from: [i64; 2], wide: usize, knots: Vec<f32> }

impl Patches {
    /// `area` is west, south, east, north.
    pub fn over(area: [f64; 4], wave_m: f64, of: Key) -> Patches {
        Patches { waves: [(wave_m, 1.0, of), (wave_m / 2.7, 0.45, of.and(1)), (wave_m / 7.0, 0.18, of.and(2))].map(|(wave_m, high, of)| Wave::over(area, wave_m, high, of)) }
    }
    pub fn at(&self, at: [f64; 2]) -> f64 {
        let from_middle = (self.waves.iter().map(|w| w.high * w.at(at)).sum::<f64>() - 0.815) / 0.245;
        1.0 / (1.0 + maths::exp(-1.7 * from_middle))
    }
}

impl Wave {
    fn over([w, s, e, n]: [f64; 4], wave_m: f64, high: f64, of: Key) -> Wave {
        let turn = (of.0 % 628) as f64 / 100.0;
        let turned = [maths::cos(turn), maths::sin(turn)];
        let corners = [[w, s], [e, s], [w, n], [e, n]].map(|p| Wave::cell(turned, wave_m, p));
        let (lo, hi) = corners.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), c| ([0, 1].map(|k| lo[k].min(c[k])), [0, 1].map(|k| hi[k].max(c[k]))));
        let from = lo.map(|v| v.floor() as i64);
        let [wide, deep] = [0, 1].map(|k| (hi[k].floor() as i64 - from[k] + 2) as usize);
        let knots = (0..wide * deep).into_par_iter().map(|n| lattice(from[0] + (n % wide) as i64, from[1] + (n / wide) as i64, of) as f32).collect();
        Wave { turned, wave_m, high, from, wide, knots }
    }
    fn cell([c, s]: [f64; 2], wave_m: f64, at: [f64; 2]) -> [f64; 2] { [(at[0] * c - at[1] * s) / wave_m, (at[0] * s + at[1] * c) / wave_m] }
    fn at(&self, at: [f64; 2]) -> f64 {
        let [x, y] = Wave::cell(self.turned, self.wave_m, at);
        let (i, j) = (x.floor(), y.floor());
        let smooth = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let (u, v) = (smooth(x - i), smooth(y - j));
        let first = ((j as i64 - self.from[1]) as usize) * self.wide + (i as i64 - self.from[0]) as usize;
        let knot = |n: usize| self.knots.get(n).copied().unwrap_or(0.5) as f64;
        maths::lerp(maths::lerp(knot(first), knot(first + 1), u), maths::lerp(knot(first + self.wide), knot(first + self.wide + 1), u), v)
    }
}

/// A number from 0 to 1 that belongs to something for good.
pub(crate) fn unit(key: Key, why: u64) -> f64 { (key.and(why).0 >> 11) as f64 / (1u64 << 53) as f64 }

#[cfg(test)]
mod tests {
    use super::*;

    /// The woods from afar are cut out by this, and those near by by the other.
    #[test]
    fn a_region_knows_the_same_patches_as_a_spot() {
        let of = key_of("woods");
        let all = Patches::over([-5000.0, -3000.0, 4000.0, 6000.0], 650.0, of);
        for k in 0..500 {
            let at = [-5000.0 + 9000.0 * unit(of, k), -3000.0 + 9000.0 * unit(of, 1000 + k)];
            assert!((all.at(at) - patches(at, 650.0, of)).abs() < 1.0e-5, "{at:?}");
        }
    }
}
