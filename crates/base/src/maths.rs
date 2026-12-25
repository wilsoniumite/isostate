//! The functions a computer's own library may round differently from the next one's.
//! Everything in the world uses these and never `f64::exp` and its kin.

pub use std::f64::consts::{PI, TAU};

#[inline] pub fn exp(x: f64) -> f64 { libm::exp(x) }
#[inline] pub fn ln(x: f64) -> f64 { libm::log(x) }
#[inline] pub fn log2(x: f64) -> f64 { libm::log2(x) }
#[inline] pub fn log10(x: f64) -> f64 { libm::log10(x) }
#[inline] pub fn pow(x: f64, y: f64) -> f64 { libm::pow(x, y) }
/// Every processor rounds a root the one right way, as the standard for such numbers asks,
/// so this one may be left to it: four times as quick as `libm`, and the same to the bit.
/// Only what is no root of anything (below nought, not a number) still goes to `libm`.
#[inline] pub fn sqrt(x: f64) -> f64 { if x > 0.0 { x.sqrt() } else { no_root(x) } }
/// Apart, because it is a piece of assembly. The compiler writes down with each copy of one where it stands
/// among all the files it has read, so a hundred pieces of the program that only wanted a distance were
/// compiled anew whenever a file grew that has nothing to do with them.
#[cold]
#[inline(never)]
fn no_root(x: f64) -> f64 { libm::sqrt(x) }
#[inline] pub fn cbrt(x: f64) -> f64 { libm::cbrt(x) }
#[inline] pub fn sin(x: f64) -> f64 { libm::sin(x) }
#[inline] pub fn cos(x: f64) -> f64 { libm::cos(x) }
#[inline] pub fn tan(x: f64) -> f64 { libm::tan(x) }
#[inline] pub fn asin(x: f64) -> f64 { libm::asin(x.clamp(-1.0, 1.0)) }
#[inline] pub fn acos(x: f64) -> f64 { libm::acos(x.clamp(-1.0, 1.0)) }
#[inline] pub fn atan2(y: f64, x: f64) -> f64 { libm::atan2(y, x) }
#[inline] pub fn tanh(x: f64) -> f64 { libm::tanh(x) }
#[inline] pub fn hypot(x: f64, y: f64) -> f64 { sqrt(x * x + y * y) }

/// The nearest whole number, halves away from nought, as `libm::round` gives it; numbers too
/// large for it become the largest there is.
#[inline]
pub fn whole(x: f64) -> i32 {
    // A shade less than a half, so that nothing below a half is lifted by the adding.
    (x + (0.5 - 0.25 * f64::EPSILON).copysign(x)) as i32
}

/// The same for a large one, as coin and goods are counted in: what `libm::round` gives, at a fifth of its price. What is cut off when a
/// number is made whole is found without any rounding, so it can be held against a half as it is.
#[inline]
pub fn nearest(x: f64) -> i64 {
    let cut = x as i64;
    let rest = x - cut as f64;
    cut + (rest >= 0.5) as i64 - (rest <= -0.5) as i64
}

#[inline]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// 0 at `from`, 1 at `to`, smooth between, and flat outside.
pub fn ease(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a pound paid after so many years is worth today, at a yearly rate.
pub fn discount(rate: f64, years: f64) -> f64 {
    exp(-ln(1.0 + rate) * years)
}

/// What one pound a year for so many years is worth today, at a yearly rate.
pub fn annuity(rate: f64, years: f64) -> f64 {
    if rate.abs() < 1e-9 { years } else { (1.0 - discount(rate, years)) / rate }
}
