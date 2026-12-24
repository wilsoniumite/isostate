//! From the eye to a place on the window and back, the same way round as the drawing does
//! it. Directions are x east, y up as drawn (hills stretched), z north.

use crate::Eye;
use base::maths;
use glam::{DVec3, dvec3};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Aim {
    pub stands: DVec3,
    pub ahead: DVec3,
    right: DVec3,
    up: DVec3,
    /// Half of what is seen at a distance of one, across and up.
    half: [f64; 2],
}

impl Aim {
    /// `ground` is the height of the point looked at, as drawn.
    pub fn of(eye: &Eye, ground: f64) -> Aim {
        let (turn, tip) = (eye.turn as f64, (eye.tip as f64).clamp(0.02, 1.57));
        let (st, ct, sp, cp) = (maths::sin(turn), maths::cos(turn), maths::sin(tip), maths::cos(tip));
        let ahead = dvec3(st * cp, -sp, ct * cp);
        let right = dvec3(ct, 0.0, -st);
        let up = dvec3(st * sp, cp, ct * sp);
        let high = (Eye::FIELD / 2.0).tan() as f64;
        let stands = dvec3(eye.at[0], ground, eye.at[1]) - ahead * eye.far.max(1.0);
        Aim { stands, ahead, right, up, half: [high * eye.shape.max(0.1) as f64, high] }
    }

    /// The direction of a place on the window, which runs from 0 to 1 across and down.
    pub fn toward(&self, screen: [f32; 2]) -> DVec3 {
        let (x, y) = (screen[0] as f64 * 2.0 - 1.0, 1.0 - screen[1] as f64 * 2.0);
        (self.ahead + self.right * (x * self.half[0]) + self.up * (y * self.half[1])).normalize()
    }

    /// Where a spot is on the window, and how far ahead. None behind the eye.
    pub fn on_window(&self, p: DVec3) -> Option<([f64; 2], f64)> {
        let d = p - self.stands;
        let deep = self.ahead.dot(d);
        if deep <= 0.01 { return None; }
        let (x, y) = (self.right.dot(d) / deep / self.half[0], self.up.dot(d) / deep / self.half[1]);
        Some(([(x + 1.0) / 2.0, (1.0 - y) / 2.0], deep))
    }

    /// How much farther a corner of the window may lie than it lies ahead.
    pub fn slant(&self) -> f64 { (1.0 + self.half[0] * self.half[0] + self.half[1] * self.half[1]).sqrt() }

    /// The four sides of what is seen, facing inward.
    pub fn sides(&self) -> [DVec3; 4] {
        let (r, u) = (self.right / self.half[0], self.up / self.half[1]);
        [self.ahead + r, self.ahead - r, self.ahead + u, self.ahead - u].map(|s| s.normalize())
    }
}
