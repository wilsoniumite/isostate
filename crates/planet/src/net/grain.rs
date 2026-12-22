//! Unevenness with a name. The same grain gives the same bumps at the same place on every
//! machine, on whatever net it is asked, so a coarse net and a fine one agree.

use super::arrow::Arrow;
use base::Chance;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Grain(u64);

/// Twelve directions to the edges of a cube, four of them twice, so that four bits choose.
const LEAN: [[f64; 3]; 16] = [
    [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0], [1.0, -1.0, 0.0], [-1.0, -1.0, 0.0],
    [1.0, 0.0, 1.0], [-1.0, 0.0, 1.0], [1.0, 0.0, -1.0], [-1.0, 0.0, -1.0],
    [0.0, 1.0, 1.0], [0.0, -1.0, 1.0], [0.0, 1.0, -1.0], [0.0, -1.0, -1.0],
    [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0], [0.0, -1.0, 1.0], [0.0, -1.0, -1.0],
];

impl Grain {
    pub fn new(chance: Chance) -> Grain { Grain(chance.draw()) }

    /// Another grain that has nothing to do with this one.
    pub fn other(self, n: u64) -> Grain { Grain(scramble(self.0 ^ n.wrapping_mul(0x9e37_79b9_7f4a_7c15))) }

    #[inline]
    fn corner(self, x: i64, y: i64, z: i64) -> [f64; 3] {
        let h = self.0
            ^ (x as u64).wrapping_mul(0x8da6_b343_5b1f_2c1d)
            ^ (y as u64).wrapping_mul(0xd816_3841_f2c4_9e63)
            ^ (z as u64).wrapping_mul(0xcb1a_b31f_6a09_e667);
        LEAN[(scramble(h) >> 60) as usize]
    }

    /// One smooth bump or hollow for each unit of `p`, between about -1 and 1, and 0 in
    /// the mean.
    pub fn at(self, p: Arrow) -> f64 {
        let (fx, fy, fz) = (p[0].floor(), p[1].floor(), p[2].floor());
        let (x, y, z) = (fx as i64, fy as i64, fz as i64);
        let (u, v, w) = (p[0] - fx, p[1] - fy, p[2] - fz);
        let ease = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let (a, b, c) = (ease(u), ease(v), ease(w));
        let pull = |i: i64, j: i64, k: i64| {
            let g = self.corner(x + i, y + j, z + k);
            g[0] * (u - i as f64) + g[1] * (v - j as f64) + g[2] * (w - k as f64)
        };
        let mix = |p: f64, q: f64, t: f64| p + (q - p) * t;
        mix(
            mix(mix(pull(0, 0, 0), pull(1, 0, 0), a), mix(pull(0, 1, 0), pull(1, 1, 0), a), b),
            mix(mix(pull(0, 0, 1), pull(1, 0, 1), a), mix(pull(0, 1, 1), pull(1, 1, 1), a), b),
            c,
        )
    }

    /// Bumps on bumps: `count` sizes, each half the one before it and `rough` times as
    /// high. Between about -1 and 1.
    pub fn heap(self, p: Arrow, count: u32, rough: f64) -> f64 {
        let (mut sum, mut high, mut all, mut q, mut g) = (0.0, 1.0, 0.0, p, self);
        for i in 0..count {
            sum += high * g.at(q);
            all += high * high;
            high *= rough;
            // Shifted as well as shrunk, so that no two sizes meet at the same corners.
            q = [q[0] * 2.0 + 19.1, q[1] * 2.0 - 7.7, q[2] * 2.0 + 3.3];
            g = self.other(i as u64 + 1);
        }
        // The spread of a sum grows with the root of the squares; 1.5 fills the range.
        if all > 0.0 { sum / all.sqrt() * 1.5 } else { 0.0 }
    }

    /// Crests with valleys between them, 0 to 1, 1 on the crest.
    pub fn crests(self, p: Arrow, count: u32, rough: f64) -> f64 {
        let (mut sum, mut high, mut all, mut q, mut g) = (0.0, 1.0, 0.0, p, self);
        for i in 0..count {
            let v = 1.0 - (g.at(q) * 1.6).abs().min(1.0);
            sum += high * v * v;
            all += high;
            high *= rough;
            q = [q[0] * 2.0 + 19.1, q[1] * 2.0 - 7.7, q[2] * 2.0 + 3.3];
            g = self.other(i as u64 + 101);
        }
        if all > 0.0 { sum / all } else { 0.0 }
    }

    /// A shove in some direction, for making a straight border ragged. Length up to
    /// about 1.
    pub fn shove(self, p: Arrow, count: u32, rough: f64) -> Arrow {
        [self.other(11).heap(p, count, rough), self.other(12).heap(p, count, rough), self.other(13).heap(p, count, rough)]
    }
}

#[inline]
fn scramble(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
