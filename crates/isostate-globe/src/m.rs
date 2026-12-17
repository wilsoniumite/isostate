//! The planet's maths, the same on every system (docs/designs/globe.md at the tag v0.6.0, "The
//! same planet everywhere").
//!
//! Rust's own `f64::sin`, `exp`, `powf` and the like call the system's maths
//! library (Microsoft's on Windows, glibc on Linux, Apple's on the Mac), and
//! each rounds the last digit its own way. A planet is made by millions of
//! such calls, each fed by the last, so until 14 December 2026 the same
//! planet number was a different world on each system (0.4.0's planet 7
//! differed from its 80th byte). Every function here is the pure-Rust `libm`
//! crate's instead, which is the same code, giving the same bits, everywhere.
//!
//! Every such call in this crate goes through here, and (since 15 December
//! 2026) every one in the core too, the economy's as well as the land's, so
//! that a whole game is the same on every system: the tests
//! `tests/same_maths.rs` of each crate fail if a method call such as
//! `x.sin()` comes back into its source. What needs no help is left as it is: `sqrt`, `abs`, `floor`,
//! `round`, `min`, `max`, `rem_euclid`, `to_radians` and `to_degrees` are
//! exact, or one multiplication, by the IEEE standard on every system.
//!
//! The few calls in `f32` (the core's rivers) have twins named with an `f`
//! after them, as `libm` names them.

#[inline]
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
#[inline]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
/// `(sin(x), cos(x))`.
#[inline]
pub fn sin_cos(x: f64) -> (f64, f64) {
    libm::sincos(x)
}
#[inline]
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}
#[inline]
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}
#[inline]
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}
#[inline]
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}
/// The angle of the point (x, y), as `y.atan2(x)`.
#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
#[inline]
pub fn tanh(x: f64) -> f64 {
    libm::tanh(x)
}
#[inline]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
/// The natural logarithm.
#[inline]
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}
/// The logarithm to base 10.
#[inline]
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}
/// The logarithm to base 2.
#[inline]
pub fn log2(x: f64) -> f64 {
    libm::log2(x)
}
/// `ln(1 + x)`, exact for small x.
#[inline]
pub fn ln_1p(x: f64) -> f64 {
    libm::log1p(x)
}
/// 2 to the power `x`.
#[inline]
pub fn exp2(x: f64) -> f64 {
    libm::exp2(x)
}
/// `exp(x) - 1`, exact for small x.
#[inline]
pub fn exp_m1(x: f64) -> f64 {
    libm::expm1(x)
}
/// `x` to the power `y`, as `x.powf(y)`.
#[inline]
pub fn powf(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}
/// `x` to the whole power `n`, by squaring, as compiler-rt's `__powidf2`
/// does it (what `x.powi(n)` calls where the compiler does not work it out
/// itself): the same multiplications in the same order everywhere.
#[inline]
pub fn powi(x: f64, n: i32) -> f64 {
    let (mut r, mut a, mut b) = (1.0f64, x, n.unsigned_abs());
    loop {
        if b & 1 == 1 {
            r *= a;
        }
        b >>= 1;
        if b == 0 {
            break;
        }
        a *= a;
    }
    if n < 0 { 1.0 / r } else { r }
}
#[inline]
pub fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}
/// The length of (x, y), as `x.hypot(y)`.
#[inline]
pub fn hypot(x: f64, y: f64) -> f64 {
    libm::hypot(x, y)
}

#[inline]
pub fn sinf(x: f32) -> f32 {
    libm::sinf(x)
}
#[inline]
pub fn cosf(x: f32) -> f32 {
    libm::cosf(x)
}
#[inline]
pub fn atan2f(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}
#[inline]
pub fn hypotf(x: f32, y: f32) -> f32 {
    libm::hypotf(x, y)
}
#[inline]
pub fn expf(x: f32) -> f32 {
    libm::expf(x)
}
/// The natural logarithm of an `f32`.
#[inline]
pub fn lnf(x: f32) -> f32 {
    libm::logf(x)
}
/// `x` to the power `y` for an `f32`, as `x.powf(y)`.
#[inline]
pub fn powff(x: f32, y: f32) -> f32 {
    libm::powf(x, y)
}
/// `powi` for an `f32`, by squaring as compiler-rt's `__powisf2` does.
#[inline]
pub fn powif(x: f32, n: i32) -> f32 {
    let (mut r, mut a, mut b) = (1.0f32, x, n.unsigned_abs());
    loop {
        if b & 1 == 1 {
            r *= a;
        }
        b >>= 1;
        if b == 0 {
            break;
        }
        a *= a;
    }
    if n < 0 { 1.0 / r } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functions agree with the system's to within a few units of the last
    /// place, and `powi` with the system's exactly on whole numbers.
    #[test]
    fn they_are_the_functions_they_say() {
        for &x in &[0.0f64, 0.1, 0.5, 1.0, 2.5, -3.7, 10.0, 123.456] {
            let near = |a: f64, b: f64| (a - b).abs() <= 1e-14 * b.abs().max(1.0);
            assert!(near(sin(x), x.sin()) && near(cos(x), x.cos()) && near(tanh(x), x.tanh()) && near(exp(x / 10.0), (x / 10.0).exp()));
            assert!(near(atan2(x, 1.5), x.atan2(1.5)) && near(hypot(x, 2.0), x.hypot(2.0)) && near(cbrt(x), x.cbrt()));
            assert_eq!(sin_cos(x), (sin(x), cos(x)));
            if x > 0.0 {
                assert!(near(ln(x), x.ln()) && near(powf(x, 1.7), x.powf(1.7)) && near(ln_1p(x), x.ln_1p()));
            }
            for n in [-3, -1, 0, 1, 2, 3, 4, 7] {
                assert!(near(powi(x, n), x.powi(n)) || x == 0.0 && n < 0, "{x} {n}");
            }
        }
        assert_eq!(powi(3.0, 2), 9.0);
        assert_eq!(powi(2.0, -2), 0.25);
    }
}
