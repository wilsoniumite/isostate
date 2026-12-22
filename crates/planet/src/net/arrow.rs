//! Three numbers that say where something is or which way it goes, seen from the middle
//! of the planet. Points on the ball are arrows of length 1.
//!
//! `f64::sqrt` is used here and in the rest of the crate: it is the one root that every
//! machine is bound to round in the same way.

use crate::Way;
use base::maths;

pub(crate) type Arrow = [f64; 3];

#[inline]
pub(crate) fn dot(a: Arrow, b: Arrow) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline]
pub(crate) fn cross(a: Arrow, b: Arrow) -> Arrow {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline]
pub(crate) fn sub(a: Arrow, b: Arrow) -> Arrow { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
#[inline]
pub(crate) fn add(a: Arrow, b: Arrow) -> Arrow { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline]
pub(crate) fn times(a: Arrow, k: f64) -> Arrow { [a[0] * k, a[1] * k, a[2] * k] }
#[inline]
pub(crate) fn long(a: Arrow) -> f64 { dot(a, a).sqrt() }
/// The same direction with length 1. Nothing has no direction and is given one.
#[inline]
pub(crate) fn unit(a: Arrow) -> Arrow {
    let l = long(a);
    if l > 1e-300 { times(a, 1.0 / l) } else { [0.0, 0.0, 1.0] }
}
/// Straight through the ball between two points of it. For neighbours it is as good as
/// the way over the surface: a hundred kilometres are out by four metres in a thousand.
#[inline]
pub(crate) fn far(a: Arrow, b: Arrow) -> f64 { long(sub(a, b)) }
/// The way over the surface, in radians.
pub(crate) fn round(a: Arrow, b: Arrow) -> f64 { 2.0 * maths::asin(0.5 * far(a, b)) }

#[inline]
pub(crate) fn of(way: Way) -> Arrow { [way.0[0] as f64, way.0[1] as f64, way.0[2] as f64] }
#[inline]
pub(crate) fn way(a: Arrow) -> Way {
    let u = unit(a);
    Way([u[0] as f32, u[1] as f32, u[2] as f32])
}

/// What part of an arrow lies along the ground at a place.
#[inline]
pub(crate) fn along_ground(at: Arrow, a: Arrow) -> Arrow { sub(a, times(at, dot(a, at) / dot(at, at))) }

/// Two directions along the ground at a place, at right angles, the second to the left
/// of the first.
pub(crate) fn ground(at: Arrow) -> (Arrow, Arrow) {
    let hint = if at[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let a = unit(cross(hint, at));
    (a, cross(at, a))
}

/// So far over the ground from a place, in a direction along it. Radians.
pub(crate) fn step(at: Arrow, toward: Arrow, radians: f64) -> Arrow {
    let t = unit(along_ground(at, toward));
    unit(add(times(at, maths::cos(radians)), times(t, maths::sin(radians))))
}

/// A turning of the ball: three rows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Turn([Arrow; 3]);

impl Turn {
    pub const NONE: Turn = Turn([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    /// Round an arrow, by as many radians as it is long, turning left as seen from its tip.
    pub fn round(spin: Arrow) -> Turn {
        let angle = long(spin);
        if angle < 1e-15 { return Turn::NONE; }
        let [x, y, z] = times(spin, 1.0 / angle);
        let (s, c) = (maths::sin(angle), maths::cos(angle));
        let t = 1.0 - c;
        Turn([
            [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
            [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
            [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
        ])
    }
    #[inline]
    pub fn on(&self, a: Arrow) -> Arrow { [dot(self.0[0], a), dot(self.0[1], a), dot(self.0[2], a)] }
    /// Turns back.
    #[inline]
    pub fn off(&self, a: Arrow) -> Arrow {
        add(add(times(self.0[0], a[0]), times(self.0[1], a[1])), times(self.0[2], a[2]))
    }
    /// This turning, and then another.
    pub fn then(&self, next: &Turn) -> Turn {
        let m = &self.0;
        let row = |r: Arrow| add(add(times(m[0], r[0]), times(m[1], r[1])), times(m[2], r[2]));
        Turn([row(next.0[0]), row(next.0[1]), row(next.0[2])])
    }
}
