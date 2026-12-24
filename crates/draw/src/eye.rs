//! From a place on the region's sheet to a dot on the window.
//!
//! The region is over 300 km long and a door is one metre wide. A graphics card counts in
//! fractions of about seven figures, so places counted from the middle of the region would
//! tremble by centimetres when one stands close. Therefore the card never hears of them:
//! everything it is given is measured **from the eye**, and the large numbers are taken
//! from one another here, with twice as many figures. Depth is written the other way round
//! (1 near, 0 endlessly far), which spreads those figures evenly over the whole view, so
//! that two surfaces a hand apart do not flicker through one another.

use glam::{DVec3, Mat4, Vec3, Vec4, vec3};
use scene::Eye;

/// An eye, ready for reckoning. The drawing's directions are x east, y up, z south.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    /// Where the eye itself is: metres east, up (as drawn, hills stretched) and south.
    pub stands: DVec3,
    pub right: Vec3,
    pub up: Vec3,
    pub ahead: Vec3,
    /// Metres to the point looked at.
    pub far: f32,
    /// Nothing nearer than this is drawn.
    pub near: f32,
    pub hills: f32,
    /// Half of what is seen at a distance of one, across and up.
    pub half: [f32; 2],
    /// Dots of the window.
    pub dots: [f32; 2],
    /// From places measured from the eye to the window.
    pub to_window: Mat4,
    /// The four sides of what is seen, facing inward.
    sides: [Vec3; 4],
}

impl View {
    /// `ground` is how high the point looked at lies, in metres, as tall as life.
    pub fn of(eye: &Eye, ground: f32, hills: f32, dots: [f32; 2]) -> View {
        let (st, ct) = eye.turn.sin_cos();
        let (sp, cp) = eye.tip.clamp(0.02, 1.57).sin_cos();
        let ahead = vec3(st * cp, -sp, -ct * cp);
        let right = vec3(ct, 0.0, st);
        let up = vec3(st * sp, cp, -ct * sp);
        let far = eye.far.max(1.0);
        let at = DVec3::new(eye.at[0], ground as f64 * hills as f64, -eye.at[1]);
        let stands = at - ahead.as_dvec3() * far;
        View::standing(Eye::FIELD, stands, right, up, ahead, far as f32, hills, dots)
    }

    /// From anywhere, looking anywhere: the ball uses this too.
    #[allow(clippy::too_many_arguments)]
    pub fn standing(field: f32, stands: DVec3, right: Vec3, up: Vec3, ahead: Vec3, far: f32, hills: f32, dots: [f32; 2]) -> View {
        let shape = dots[0].max(1.0) / dots[1].max(1.0);
        let high = (field / 2.0).tan();
        let half = [high * shape, high];
        let near = (far * 0.03).max(0.05);
        let row = |v: Vec3, w: f32| v.extend(w);
        let to_window = Mat4::from_rows(
            row(right / half[0], 0.0),
            row(up / half[1], 0.0),
            Vec4::new(0.0, 0.0, 0.0, near),
            row(ahead, 0.0),
        );
        let sides = [
            (ahead + right / half[0]).normalize_or_zero(),
            (ahead - right / half[0]).normalize_or_zero(),
            (ahead + up / half[1]).normalize_or_zero(),
            (ahead - up / half[1]).normalize_or_zero(),
        ];
        View { stands, right, up, ahead, far, near, hills, half, dots, to_window, sides }
    }

    /// A place on the sheet, measured from the eye. `up_m` is as tall as life.
    pub fn from_eye(&self, east: f64, up_m: f64, north: f64) -> Vec3 {
        (DVec3::new(east, up_m * self.hills as f64, -north) - self.stands).as_vec3()
    }

    /// Is any of a ball of this size in view? Places are measured from the eye.
    pub fn sees(&self, middle: Vec3, round: f32) -> bool {
        self.ahead.dot(middle) + round > self.near && self.sides.iter().all(|s| s.dot(middle) + round > 0.0)
    }

    /// Could its shadow fall on anything in view? A shadow goes straight away from the sun (`sun` points
    /// to it). So whatever lies beyond one side of the view, and has its shadow going away from that side
    /// as well, darkens nothing one sees.
    pub fn sees_shadow(&self, middle: Vec3, round: f32, sun: Vec3) -> bool {
        let beyond = |side: Vec3, from: f32| side.dot(middle) + round <= from && side.dot(sun) >= 0.0;
        !beyond(self.ahead, self.near) && !self.sides.iter().any(|s| beyond(*s, 0.0))
    }

    /// Dots across that a metre takes up at this distance.
    pub fn dots_a_metre(&self, distance: f32) -> f32 {
        self.dots[1] / (2.0 * self.half[1] * distance.max(self.near))
    }

    /// Where on the window, in dots from its top left, and how far ahead. None behind the eye.
    pub fn on_window(&self, place: Vec3) -> Option<([f32; 2], f32)> {
        let deep = self.ahead.dot(place);
        if deep < self.near { return None; }
        let x = self.right.dot(place) / deep / self.half[0];
        let y = self.up.dot(place) / deep / self.half[1];
        Some(([(x + 1.0) * 0.5 * self.dots[0], (1.0 - y) * 0.5 * self.dots[1]], deep))
    }
}

/// Distances rounded up to one of four steps between each number and its double. Whatever
/// has to hold still while the player zooms a little is measured by this.
pub(crate) fn stepped(metres: f32, steps: f32) -> f32 {
    2f32.powf((metres.max(1e-3).log2() * steps).ceil() / steps)
}
