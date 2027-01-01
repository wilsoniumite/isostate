//! Where the player looks from, and how smoothly it gets there. "the camera being smooth is
//! so nice" (Stella, 22 Dec 2026).
//!
//! There are two eyes: the one that is drawn, and the one it is on its way to. Keys and
//! the wheel move the second, and the first follows it. While one zooms, the ground under
//! the pointer stays under the pointer.
//!
//! The end of this file has the arithmetic between the ground and the window, for names,
//! outlines and stakes that are drawn over the picture.

use base::*;
use scene::{Eye, Mover};
use std::sync::Arc;

/// How quickly the drawn eye comes after the other: nine tenths of the way in a quarter of
/// a second.
const COMES: f32 = 9.0;
/// Nearer than this one would stand in a street.
const NEAREST_M: f64 = 90.0;
/// A second of a held key moves the view by so many of its own distances.
const PAN: f64 = 0.75;
const TURN: f32 = 1.3;
const TIP: f32 = 0.7;
/// It never looks quite straight down.
const STEEPEST: f32 = 1.55;

#[derive(Clone, Debug)]
pub(crate) struct Camera {
    /// What is drawn.
    pub now: Eye,
    /// Where it is going.
    pub to: Eye,
    /// The player's own tilt, over the one that comes with the distance.
    lean: f32,
    /// Both together. Where land stands in the way the eye looks more steeply, for as long as it does.
    pub tip: f32,
    /// While zooming: the place on the window and the ground that stays under it. And by how much a hill had the eye look
    /// down more steeply: that goes only when the wheel has come to rest, for with a flatter look the eye would fly off
    /// over the land to keep the same ground there.
    anchor: Option<([f32; 2], [f64; 2], f32)>,
    pub follow: Option<Follow>,
    /// Half of the region, west to east and south to north, in metres.
    half: [f64; 2],
}

/// Something on the move that the view goes along with.
#[derive(Clone, Debug)]
pub(crate) struct Follow {
    pub of: board::Thing,
    line: Arc<Vec<[f32; 3]>>,
    from: [f64; 2],
    speed: f32,
    begins: f32,
    back: bool,
    long: f32,
}

impl Follow {
    pub fn of(mover: &Mover, from: [f64; 2]) -> Option<Follow> {
        let long = length(&mover.line);
        (long > 1.0).then(|| Follow {
            of: mover.of,
            line: mover.line.clone(),
            from,
            speed: mover.metres_a_second,
            begins: mover.begins,
            back: mover.back,
            long,
        })
    }
    /// Where it is, on the region's sheet, and whether it goes from the first end to the last.
    pub fn at(&self, seconds: f32) -> ([f64; 2], bool) {
        let (metres, forth) = along(self.begins, self.back, self.speed, self.long, seconds);
        let mut left = metres;
        for w in self.line.windows(2) {
            let d = distance(w[0], w[1]);
            if left <= d && d > 0.0 {
                let t = left / d;
                let x = w[0][0] + (w[1][0] - w[0][0]) * t;
                let z = w[0][2] + (w[1][2] - w[0][2]) * t;
                return ([self.from[0] + x as f64, self.from[1] - z as f64], forth);
            }
            left -= d;
        }
        let end = self.line.last().copied().unwrap_or_default();
        ([self.from[0] + end[0] as f64, self.from[1] - end[2] as f64], forth)
    }
    /// The two ends of its way, in the direction it goes now.
    pub fn ends(&self, seconds: f32) -> [Spot; 2] {
        let spot = |p: Option<&[f32; 3]>| p.map_or(Spot::default(), |p| Spot::from_m(self.from[0] + p[0] as f64, self.from[1] - p[2] as f64));
        let ends = [spot(self.line.first()), spot(self.line.last())];
        if self.at(seconds).1 { ends } else { [ends[1], ends[0]] }
    }
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

pub(crate) fn length(line: &[[f32; 3]]) -> f32 { line.windows(2).map(|w| distance(w[0], w[1])).sum() }

/// Metres along its line after so many seconds, the same sum as the drawing's: round and
/// round, or there and back.
fn along(begins: f32, back: bool, speed: f32, long: f32, seconds: f32) -> (f32, bool) {
    let gone = begins * long + speed * seconds;
    if !back { return (gone.rem_euclid(long), speed >= 0.0); }
    let twice = gone.rem_euclid(2.0 * long);
    if twice <= long { (twice, true) } else { (2.0 * long - twice, false) }
}

/// Where a mover is now, on the region's sheet.
pub(crate) fn mover_at(mover: &Mover, from: [f64; 2], seconds: f32) -> Option<[f64; 2]> {
    Some(Follow::of(mover, from)?.at(seconds).0)
}

impl Camera {
    pub fn over(half: [f64; 2], shape: f32) -> Camera {
        let far = half[0].max(half[1]) * 2.3;
        let eye = Eye { at: [0.0, 0.0], far, turn: 0.0, tip: tip_at(far), shape };
        Camera { now: eye, to: eye, lean: 0.0, tip: eye.tip, anchor: None, follow: None, half }
    }

    /// Puts both eyes somewhere at once.
    pub fn set(&mut self, eye: Eye) {
        self.now = eye;
        self.to = eye;
        (self.tip, self.lean) = (eye.tip, eye.tip - tip_at(eye.far));
        self.anchor = None;
        self.follow = None;
    }

    pub fn shape(&mut self, shape: f32) {
        self.now.shape = shape;
        self.to.shape = shape;
    }

    fn furthest(&self) -> f64 { self.half[0].max(self.half[1]) * 3.2 }

    /// Held keys. `right` and `ahead` as seen on the window.
    pub fn push(&mut self, right: f64, ahead: f64, seconds: f32) {
        if right == 0.0 && ahead == 0.0 { return; }
        let step = self.to.far * PAN * seconds as f64;
        self.slide(right * step, ahead * step);
    }

    /// Moves the view by metres over the ground.
    fn slide(&mut self, right: f64, ahead: f64) {
        self.follow = None;
        self.anchor = None;
        let (s, c) = (self.to.turn as f64).sin_cos();
        self.to.at[0] += right * c + ahead * s;
        self.to.at[1] += -right * s + ahead * c;
        self.keep_in();
    }

    /// The ground is taken hold of at one place of the window and let go at another.
    pub fn drag(&mut self, from: [f32; 2], to: [f32; 2]) {
        let (Some(a), Some(b)) = (ground(&self.now, from), ground(&self.now, to)) else { return };
        self.follow = None;
        self.anchor = None;
        for i in 0..2 {
            let step = (a[i] - b[i]).clamp(-self.now.far, self.now.far);
            self.now.at[i] += step;
            self.to.at[i] = self.now.at[i];
        }
        self.keep_in();
    }

    /// Nearer below 1, further above it. What lies under the pointer stays there.
    pub fn zoom(&mut self, times: f64, pointer: Option<[f32; 2]>) {
        let far = (self.to.far * times).clamp(NEAREST_M, self.furthest());
        if self.follow.is_some() {
            self.goes_to(far);
            return;
        }
        let pointer = pointer.unwrap_or([0.5, 0.5]);
        // While the eye still comes after an earlier turn of the wheel, the same ground is held.
        let held = match self.anchor {
            Some((p, g, _)) if (p[0] - pointer[0]).abs() + (p[1] - pointer[1]).abs() < 0.004 => Some(g),
            _ => ground(&self.now, pointer).filter(|g| (g[0] - self.now.at[0]).hypot(g[1] - self.now.at[1]) < self.now.far * 3.0),
        };
        let steeper = (self.to.tip - self.tip).max(self.anchor.map_or(0.0, |a| a.2));
        self.goes_to(far);
        // Where the eye goes from there is reckoned with the next step.
        self.anchor = held.map(|g| (pointer, g, steeper));
    }

    pub fn turn(&mut self, by: f32, lean: f32, seconds: f32) {
        if by == 0.0 && lean == 0.0 { return; }
        self.spin(by * TURN * seconds, lean * TIP * seconds);
    }
    pub fn spin(&mut self, turn: f32, lean: f32) {
        self.anchor = None;
        self.to.turn += turn;
        self.lean = (self.lean + lean).clamp(-0.9, 0.9);
        self.goes_to(self.to.far);
    }

    /// Goes to a place, coming nearer if it is too far off to see it, and never leaping back.
    pub fn go(&mut self, at: [f64; 2], far: Option<f64>) {
        self.follow = None;
        self.anchor = None;
        self.to.at = at;
        self.goes_to(far.map_or(self.to.far, |far| far.clamp(NEAREST_M, self.furthest())));
        self.keep_in();
    }

    pub fn whole(&mut self) {
        self.to.turn = 0.0;
        self.lean = 0.0;
        self.go([0.0, 0.0], Some(self.half[0].max(self.half[1]) * 2.3));
    }

    fn goes_to(&mut self, far: f64) {
        self.tip = (tip_at(far) + self.lean).clamp(0.16, STEEPEST);
        (self.to.far, self.to.tip) = (far, self.tip);
    }

    /// A little beyond the edge one may look, and no further.
    fn keep_in(&mut self) {
        for i in 0..2 { self.to.at[i] = self.to.at[i].clamp(-self.half[i] * 1.15, self.half[i] * 1.15); }
    }

    /// A step nearer to where it is going. True while it is still on its way. `least` is how steeply an eye has to
    /// look down where it stands, so as not to stand within a hill. The tilt follows softly; should the eye come to a
    /// hill before it is steep enough, the stage lifts it over that ([`scene::Stage::look`]).
    pub fn step(&mut self, seconds: f32, clock: f32, least: &dyn Fn(&Eye) -> f32) -> bool {
        if let Some(f) = &self.follow { self.to.at = f.at(clock).0; }
        self.to = self.over_land(least);
        let share = f64::from(1.0 - (-seconds * COMES).exp());
        let off = |c: &Camera| {
            let d = (c.to.at[0] - c.now.at[0]).hypot(c.to.at[1] - c.now.at[1]) / c.now.far;
            d + (c.to.far / c.now.far).ln().abs() + f64::from((c.to.turn - c.now.turn).abs() + (c.to.tip - c.now.tip).abs())
        };
        if off(self) < 0.0004 {
            self.now = self.to;
            self.anchor = None;
            return self.follow.is_some();
        }
        // Distances shrink by a share of themselves, so that a long way down is as smooth as
        // a short one.
        self.now.far *= (self.to.far / self.now.far).powf(share);
        self.now.turn += (self.to.turn - self.now.turn) * share as f32;
        self.now.tip += (self.to.tip - self.now.tip) * share as f32;
        match self.anchor {
            Some((p, g, _)) => self.now.at = under(&self.now, p, g),
            None => for i in 0..2 { self.now.at[i] += (self.to.at[i] - self.now.at[i]) * share; },
        }
        true
    }

    /// Where it is going: with the tilt of the player, or looking down more steeply if it would stand within a hill there.
    ///
    /// While the ground under the pointer is held the eye goes elsewhere as it tips, and there the land is another. So
    /// tilt and place are looked for together: one after the other they chased each other, and the picture shook for ever.
    fn over_land(&self, least: &dyn Fn(&Eye) -> f32) -> Eye {
        let tipped = |tip: f32| { let eye = Eye { tip, ..self.to }; Eye { at: self.anchor.map_or(eye.at, |(p, g, _)| under(&eye, p, g)), ..eye } };
        // By the tilt of the player, or every answer to a hill would be another question.
        let needs = |eye: &Eye| least(&Eye { tip: self.tip, ..*eye }).min(STEEPEST);
        let plain = tipped(self.anchor.map_or(self.tip, |a| (self.tip + a.2).min(STEEPEST)));
        let enough = needs(&plain);
        if enough <= plain.tip { return plain; }
        if self.anchor.is_none() { return tipped(enough); }
        let (mut low, mut high) = (plain.tip, STEEPEST);
        for _ in 0..16 { let tip = (low + high) / 2.0; if needs(&tipped(tip)) > tip { low = tip; } else { high = tip; } }
        tipped(high)
    }
}

/// From near one looks across, from far one looks down.
fn tip_at(far: f64) -> f32 {
    let (near, high) = (400.0f64.ln(), 250_000.0f64.ln());
    let t = ((far.max(1.0).ln() - near) / (high - near)).clamp(0.0, 1.0) as f32;
    0.52 + (1.12 - 0.52) * t * t * (3.0 - 2.0 * t)
}

// ---------------------------------------------------------------- the ground and the window

/// The three directions of an eye: to its right, up, and the way it looks. East, north, up.
fn looks(eye: &Eye) -> [[f64; 3]; 3] {
    let ((st, ct), (sp, cp)) = ((eye.turn as f64).sin_cos(), (eye.tip as f64).sin_cos());
    let ahead = [st * cp, ct * cp, -sp];
    let right = [ct, -st, 0.0];
    let up = [st * sp, ct * sp, cp];
    [right, up, ahead]
}

/// Where the eye itself is, over the point it looks at.
fn stands(eye: &Eye) -> [f64; 3] {
    let ahead = looks(eye)[2];
    [eye.at[0] - ahead[0] * eye.far, eye.at[1] - ahead[1] * eye.far, -ahead[2] * eye.far]
}

/// Half of what is seen, up and down, at a distance of one.
fn half_high() -> f64 { (f64::from(FIELD) / 2.0).tan() }

/// The level ground under a place on the window, 0 to 1 from its top left. None in the sky.
pub(crate) fn ground(eye: &Eye, screen: [f32; 2]) -> Option<[f64; 2]> {
    let [right, up, ahead] = looks(eye);
    let y = (1.0 - 2.0 * f64::from(screen[1])) * half_high();
    let x = (2.0 * f64::from(screen[0]) - 1.0) * half_high() * f64::from(eye.shape);
    let way: Vec<f64> = (0..3).map(|i| ahead[i] + right[i] * x + up[i] * y).collect();
    if way[2] > -1e-4 { return None; }
    let from = stands(eye);
    let t = from[2] / -way[2];
    Some([from[0] + way[0] * t, from[1] + way[1] * t])
}

/// Where an eye has to look so that this ground is seen at this place on the window.
fn under(eye: &Eye, screen: [f32; 2], g: [f64; 2]) -> [f64; 2] {
    match ground(eye, screen) {
        Some(now) => [eye.at[0] + g[0] - now[0], eye.at[1] + g[1] - now[1]],
        None => eye.at,
    }
}

/// Where a place is seen on the window, 0 to 1 from its top left, and how far off it is.
/// `up` is counted from the height of the point looked at. None behind the eye.
pub(crate) fn on_window(eye: &Eye, at: [f64; 2], up: f64) -> Option<([f32; 2], f64)> {
    let [right, upward, ahead] = looks(eye);
    let from = stands(eye);
    let d = [at[0] - from[0], at[1] - from[1], up - from[2]];
    let dot = |a: [f64; 3]| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
    let deep = dot(ahead);
    if deep < eye.far * 0.02 { return None; }
    let x = dot(right) / deep / (half_high() * f64::from(eye.shape));
    let y = dot(upward) / deep / half_high();
    Some(([(x as f32 + 1.0) / 2.0, (1.0 - y as f32) / 2.0], deep))
}

/// How much of the height of the window the eye takes in, in radians. The same as that of
/// the drawing and of what a click hits.
pub(crate) const FIELD: f32 = 0.6;

#[cfg(test)]
mod tests {
    use super::*;

    /// Beside a mountain the eye looks down more steeply than the player has it, and goes back to his tilt once it is past.
    #[test]
    fn the_eye_stays_out_of_hills() {
        let mut camera = Camera::over([50_000.0; 2], 1.6);
        camera.set(Eye { at: [0.0; 2], far: 1000.0, turn: 0.0, tip: 0.5, shape: 1.6 });
        for _ in 0..200 { camera.step(0.03, 0.0, &|_| 0.9); }
        assert_eq!(camera.now.tip, 0.9);
        for _ in 0..200 { camera.step(0.03, 0.0, &|_| 0.1); }
        assert_eq!(camera.now.tip, 0.5);
        // However steep the land, the eye never looks over its own head.
        for _ in 0..200 { camera.step(0.03, 0.0, &|_| 3.0); }
        assert_eq!(camera.now.tip, STEEPEST);
    }

    /// The wheel holds the ground under the pointer, so the eye moves as a hill tips it. It has to come to rest all the same.
    #[test]
    fn the_wheel_beside_a_hill_comes_to_rest() {
        let mut camera = Camera::over([50_000.0; 2], 1.6);
        camera.set(Eye { at: [0.0; 2], far: 1000.0, turn: 0.0, tip: 0.5, shape: 1.6 });
        // The nearer to the hill in the south, the steeper.
        let least = |eye: &Eye| (1.4 - eye.at[1] / 400.0) as f32;
        camera.zoom(0.8, Some([0.5, 0.1]));
        let held = camera.anchor.expect("there is ground under the pointer").1;
        assert!((0..200).any(|_| !camera.step(0.03, 0.0, &least)), "it is still on its way");
        assert!(camera.now.tip > camera.tip && camera.now.tip >= least(&camera.now) - 1.0e-2);
        let there = ground(&camera.now, [0.5, 0.1]).expect("and there still is");
        assert!((there[0] - held[0]).hypot(there[1] - held[1]) < 5.0, "the ground under the pointer went away: {held:?} {there:?}");
    }
}
