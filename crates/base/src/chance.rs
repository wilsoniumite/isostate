//! Chance by name. The number drawn depends only on the game's seed, who asks, when
//! and why, never on who asked before. Adding a good, a town or a thread of work
//! changes nobody else's draw, and every machine draws the same.
//!
//! ```ignore
//! let luck = look.chance.who(works.key).on(day).why("machine breaks").unit();
//! ```

use crate::calendar::Day;
use crate::maths;
use serde::{Deserialize, Serialize};

/// What a thing is known by for good: a scramble of its written name or of how it
/// came to be. Ids can shift when the facts change; keys do not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Key(pub u64);

pub const fn key_of(name: &str) -> Key {
    let bytes = name.as_bytes();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    Key(mix(h))
}

impl Key {
    /// A key for something that comes out of this one: the third works of a town.
    pub const fn and(self, n: u64) -> Key {
        Key(mix(self.0 ^ mix(n.wrapping_add(0x9e37_79b9_7f4a_7c15))))
    }
}

const fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chance(u64);

/// Whose turn it is today, asked of thousands. The same answers as
/// [`Day::is_turn_of`], with all that is the same for everybody worked out once.
#[derive(Clone, Copy, Debug)]
pub struct Turns {
    all: Chance,
    every: i32,
    today: i32,
    /// The reason and the round, scrambled as [`Chance::why`] and [`Chance::nth`] do it.
    why: u64,
    round: u64,
}

impl Turns {
    /// `all` is narrowed to nobody yet.
    pub fn of(all: Chance, day: Day, every: i32, why: &str) -> Turns {
        let round = day.0.div_euclid(every.max(1)) as i64;
        Turns { all, every, today: day.0.rem_euclid(every.max(1)), why: mix(key_of(why).0), round: mix(round as u64 ^ 0x57e9) }
    }
    pub fn is(&self, who: Key) -> bool {
        if self.every <= 1 {
            return true;
        }
        let drawn = Chance(mix(mix(self.all.who(who).0 ^ self.why) ^ self.round)).below(self.every as u64);
        self.today == drawn as i32
    }
}

impl Chance {
    pub fn new(seed: u64) -> Self { Self(mix(seed)) }
    fn with(self, n: u64) -> Self { Self(mix(self.0 ^ mix(n))) }

    pub fn who(self, key: Key) -> Self { self.with(key.0) }
    pub fn on(self, day: Day) -> Self { self.with(day.0 as i64 as u64 ^ 0xda1) }
    pub fn why(self, reason: &str) -> Self { self.with(key_of(reason).0) }
    pub fn nth(self, n: i64) -> Self { self.with(n as u64 ^ 0x57e9) }

    /// The raw draw.
    pub fn draw(self) -> u64 { mix(self.0 ^ 0x5eed) }
    /// From 0 up to but not 1.
    pub fn unit(self) -> f64 { (self.draw() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn between(self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.unit() }
    /// A whole number from 0 up to but not `n`.
    pub fn below(self, n: u64) -> u64 {
        if n == 0 { 0 } else { ((self.draw() as u128 * n as u128) >> 64) as u64 }
    }
    /// True with this likelihood.
    pub fn happens(self, likelihood: f64) -> bool { self.unit() < likelihood }
    /// The usual bell round 0, with a spread of 1.
    pub fn bell(self) -> f64 {
        let u = self.nth(1).unit().max(1e-300);
        let v = self.nth(2).unit();
        maths::sqrt(-2.0 * maths::ln(u)) * maths::cos(maths::TAU * v)
    }
    /// Spread round `middle` by ratio: as often half of it as twice it. `spread` of
    /// 0.3 puts two in three within about a third of the middle. For habits,
    /// patience and skill, in which people differ.
    pub fn around(self, middle: f64, spread: f64) -> f64 {
        middle * maths::exp(self.bell() * spread)
    }
    /// How many of `n` things happen when each has this likelihood.
    pub fn how_many(self, n: u64, likelihood: f64) -> u64 {
        let p = likelihood.clamp(0.0, 1.0);
        let mean = n as f64 * p;
        if n <= 32 {
            return (0..n).filter(|&i| self.nth(i as i64).happens(p)).count() as u64;
        }
        if mean < 16.0 {
            // Few and rare: count down from a single draw.
            let mut u = self.unit();
            let mut term = maths::exp(-mean);
            let mut k = 0u64;
            while u > term && k < n {
                u -= term;
                k += 1;
                term *= mean / k as f64;
            }
            return k;
        }
        let spread = maths::sqrt(mean * (1.0 - p));
        libm::round((mean + self.bell() * spread).clamp(0.0, n as f64)) as u64
    }
    /// Puts a list in an order drawn afresh for this chance. The order of any two
    /// entries depends on them alone, so an added third does not swap them.
    pub fn shuffle<T>(self, list: &mut [T], key: impl Fn(&T) -> Key) {
        list.sort_by_cached_key(|t| { let k = key(t); (self.who(k).draw(), k.0) });
    }
    /// Picks one by weight. `None` if nothing weighs anything.
    pub fn pick(self, weights: &[f64]) -> Option<usize> {
        let sum: f64 = weights.iter().map(|w| w.max(0.0)).sum();
        if sum <= 0.0 { return None; }
        let mut u = self.unit() * sum;
        let mut last = None;
        for (i, w) in weights.iter().enumerate() {
            if *w <= 0.0 { continue; }
            last = Some(i);
            if u < *w { return last; }
            u -= *w;
        }
        last
    }
}
