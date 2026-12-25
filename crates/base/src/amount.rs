//! Coin and quantities, in whole numbers, so that the books balance to the last grain.

use serde::{Deserialize, Serialize};
use std::iter::Sum;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

/// How many of the smallest unit make one whole: one pound, one tonne, one loom.
pub const ONE: i64 = 1_000_000;

macro_rules! whole {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub i64);
        impl $name {
            pub const NONE: Self = Self(0);
            /// From a fraction, rounded to the nearest smallest unit. For orders and
            /// plans; never to make up the other side of a payment.
            pub fn from_f64(whole: f64) -> Self {
                let v = whole * ONE as f64;
                if !v.is_finite() { return Self(0); }
                Self(crate::maths::nearest(v.clamp(-9.0e18, 9.0e18)))
            }
            pub fn to_f64(self) -> f64 { self.0 as f64 / ONE as f64 }
            pub fn is_none(self) -> bool { self.0 == 0 }
            pub fn is_some(self) -> bool { self.0 > 0 }
            pub fn at_least_none(self) -> Self { Self(self.0.max(0)) }
            pub fn min(self, other: Self) -> Self { Self(self.0.min(other.0)) }
            pub fn max(self, other: Self) -> Self { Self(self.0.max(other.0)) }
            /// A share of this, rounded down. `share` is held between 0 and 1.
            pub fn share(self, share: f64) -> Self {
                Self(libm::floor(self.0 as f64 * share.clamp(0.0, 1.0)) as i64).min(self)
            }
            pub fn times(self, n: f64) -> Self { Self::from_f64(self.to_f64() * n) }
        }
        impl Add for $name { type Output = Self; fn add(self, o: Self) -> Self { Self(self.0 + o.0) } }
        impl Sub for $name { type Output = Self; fn sub(self, o: Self) -> Self { Self(self.0 - o.0) } }
        impl Neg for $name { type Output = Self; fn neg(self) -> Self { Self(-self.0) } }
        impl AddAssign for $name { fn add_assign(&mut self, o: Self) { self.0 += o.0 } }
        impl SubAssign for $name { fn sub_assign(&mut self, o: Self) { self.0 -= o.0 } }
        impl Sum for $name { fn sum<I: Iterator<Item = Self>>(it: I) -> Self { Self(it.map(|x| x.0).sum()) } }
    };
}

whole! {
    /// Money, in millionths of a pound.
    Coin
}
whole! {
    /// So much of something, in millionths of its measure: grams for what is weighed
    /// in tonnes, millionths of a loom, of an hour, of a room for a month.
    Amount
}

/// Coin asked for one whole measure of something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Price(pub i64);

impl Price {
    pub fn from_f64(pounds: f64) -> Self {
        Self(Coin::from_f64(pounds).0.max(0))
    }
    pub fn to_f64(self) -> f64 {
        self.0 as f64 / ONE as f64
    }
    /// What so much costs. Rounded up, so that a buyer never gets the last grain free.
    pub fn of(self, amount: Amount) -> Coin {
        let v = self.0 as i128 * amount.0 as i128;
        let one = ONE as i128;
        Coin(((v + one - 1).div_euclid(one)).clamp(0, i64::MAX as i128) as i64)
    }
    /// How much so much coin buys. Rounded down, so `of(buys(c)) <= c`.
    pub fn buys(self, coin: Coin) -> Amount {
        if self.0 <= 0 {
            return Amount(i64::MAX);
        }
        let v = coin.0.max(0) as i128 * ONE as i128 / self.0 as i128;
        Amount(v.min(i64::MAX as i128) as i64)
    }
    pub fn times(self, n: f64) -> Self {
        Self::from_f64(self.to_f64() * n)
    }
}

/// Splits a whole into shares that add up to it exactly. What rounding leaves over
/// goes, one smallest unit each, to the first shares that weigh anything.
pub fn share_out(total: i64, weights: &[f64]) -> Vec<i64> {
    let sum: f64 = weights.iter().map(|w| w.max(0.0)).sum();
    if total <= 0 || sum <= 0.0 {
        return vec![0; weights.len()];
    }
    let mut out: Vec<i64> = weights
        .iter()
        .map(|w| (libm::floor(total as f64 * (w.max(0.0) / sum)) as i64).clamp(0, total))
        .collect();
    let mut left = total - out.iter().sum::<i64>();
    while left != 0 {
        let step = left.signum();
        for (o, w) in out.iter_mut().zip(weights) {
            if left == 0 {
                break;
            }
            if *w > 0.0 && *o + step >= 0 {
                *o += step;
                left -= step;
            }
        }
    }
    out
}
