//! Figures as the picture sees them: in steps.
//!
//! A patch is made anew when something in it has changed. If every hundredweight on a heap
//! counted, that would be always. So whatever swells and shrinks from day to day is taken in
//! steps, and the picture is worked out from the steps and never from the figure behind
//! them. That way a day looks the same however one came to it: a patch that was made last
//! year and has not changed a step since is the very patch that would be made today.

use base::geo::Bounds;
use base::*;

/// Steps of a quarter more or less: heaps, hands, tonnes.
pub(super) fn steps(x: f64) -> f64 { if x > 1e-9 && x.is_finite() { ((x.log2() * 3.0).round() / 3.0).exp2() } else { 0.0 } }
/// Shares by the eighth.
pub(super) fn share(x: f32) -> f32 { (x.clamp(0.0, 1.0) * 8.0).round() / 8.0 }
/// How far a thing has risen, by the twentieth.
pub(super) fn done(x: f32) -> f32 { (x.clamp(0.0, 1.0) * 20.0).round() / 20.0 }

/// The year as this patch knows it. Carts give way to lorries and hats go out of fashion
/// without anything else changing, so every patch looks at the calendar once in some years,
/// each in a year of its own.
pub(super) fn year(bounds: &Bounds, day: Day) -> i32 {
    const EVERY: i32 = 5;
    let shift = (key_of("calendar").and(bounds.lo.x as i64 as u64).and(bounds.lo.y as i64 as u64).0 % EVERY as u64) as i32;
    (day.year() + shift).div_euclid(EVERY) * EVERY - shift
}
