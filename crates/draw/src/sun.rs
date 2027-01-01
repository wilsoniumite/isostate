//! One sun, the light it makes, and the shadows it throws.
//!
//! The shadows come from four maps, each drawn as the sun sees the land: a small sharp one
//! round the place looked at, and wider ones round it. Two things keep them from crawling.
//! The maps have one size as long as the player stays about as far away, whatever way the eye
//! turns; and their dots lie on a net fixed to the land, so that a moving eye slides the map
//! by whole dots and the edge of a roof's shadow falls into the same dots as before.

use crate::Sun;
use crate::eye::{View, stepped};
use glam::{DVec3, Mat4, Vec3, Vec4, vec3};
use std::f64::consts::{PI, TAU};

/// How far the planet leans. The one people know from Earth; the picture needs no better.
const LEAN: f64 = 23.4;
/// Unless another hour is asked for, the light is that of the middle of an afternoon: high
/// enough to show everything, and from one side, so that every hill and house throws a shadow
/// one can see. Hours after noon, of which each turns the planet by 15 degrees.
const AFTERNOON: f64 = 38.0 / 15.0;
/// In a polar winter the sun would not rise. The picture lets it stand this high, or there
/// would be nothing to look at. Where the player has picked an hour it may stand lower, but
/// never so low that a shadow has no end.
const LOWEST: f64 = 0.26;
const LOWEST_BY_THE_HOUR: f64 = 0.085;
/// How high the sun stands, by the sine of it, when it begins to grow dark, and when it is
/// night: some three degrees above the edge of the land and nine below it.
const DUSK: [f64; 2] = [0.05, -0.16];

/// So near to that hour, in hours, one light goes over into the other.
const BESIDE_IT: f64 = 1.5;

/// How far north the sun stands overhead at a time of the year, in radians.
fn leaning(season: f64) -> f64 { -(LEAN * PI / 180.0) * (TAU * (season + 10.0 / 365.0)).cos() }

impl Sun {
    /// The sun over a place, `latitude` in degrees, north above nought. `season` is the share
    /// of the year gone since the first of January. `at` is the hour of the day, noon being 12;
    /// None is the light of an afternoon. The air is that of a fair day; whoever knows the
    /// month's weather puts it in afterwards.
    pub fn over(latitude: f64, season: f32, at: Option<f32>) -> Sun {
        let after_noon = at.map_or(AFTERNOON, |h| h.rem_euclid(24.0) as f64 - 12.0);
        // By the hour it may stand low and set. In the afternoon that is always shown it does not, and between the two there is no step.
        let by_hour = smooth(((after_noon - AFTERNOON).abs() / BESIDE_IT) as f32);
        let (lat, lean, hour) = (latitude * PI / 180.0, leaning(season as f64), after_noon * PI / 12.0);
        let mut from = DVec3::new(
            -lean.cos() * hour.sin(),
            lat.sin() * lean.sin() + lat.cos() * lean.cos() * hour.cos(),
            lat.sin() * lean.cos() * hour.cos() - lat.cos() * lean.sin(),
        );
        let dark = smooth(((DUSK[0] - from.y) / (DUSK[0] - DUSK[1])) as f32) * by_hour;
        // It grows red some fifteen degrees over the edge of the land, and the last of it is gone when it is as far under it as it is then dark.
        let low = smooth(((0.27 - from.y) / 0.22) as f32) * smooth(((from.y + 0.20) / 0.16) as f32) * by_hour;
        let flat = (from.x * from.x + from.z * from.z).sqrt().max(1e-6);
        let sets = [(from.x / flat) as f32, (from.z / flat) as f32];
        let moves = at.is_some();
        let up = at.map_or(1.0, up_at);
        if dark > 0.5 {
            // A moon that lights the land from the other side, high and cool.
            let south = if latitude < 0.0 { -1.0 } else { 1.0 };
            let from = vec3(0.42, 0.74, 0.5 * south).normalize();
            return Sun { from: from.to_array(), warm: 1.0, haze: 0.75 - 0.4 * dark, rain: 0.0, snow: 0.0, grey: 0.0, low, sets, dark, up, moves, latitude: latitude as f32 };
        }
        let lowest = LOWEST + (LOWEST_BY_THE_HOUR - LOWEST) * by_hour as f64;
        if from.y < lowest {
            let along = (1.0 - lowest * lowest).sqrt() / flat;
            from = DVec3::new(from.x * along, lowest, from.z * along);
        }
        let from = from.normalize().as_vec3();
        let down = 1.0 - (from.y / 0.8).clamp(0.0, 1.0);
        Sun { from: from.to_array(), warm: 0.5 + 0.5 * down, haze: 0.4 + 0.35 * down, rain: 0.0, snow: 0.0, grey: 0.0, low, sets, dark, up, moves, latitude: latitude as f32 }
    }

    /// The same sky in a month with so many millimetres of rain and so many degrees, at a moment of it: `seconds` go by the clock on the
    /// wall. It rains in showers, with fair weather between them, for as much of the time as such a month has days with rain. In the cold it comes down as
    /// snow, and about nought as some of each. Clouds come before the rain and go after it, but for a shower here and there that falls in full sun.
    pub fn weather(self, rain_mm: f32, warmth_c: f32, seconds: f64) -> Sun {
        // A month of sixty millimetres has some nine days with rain in it, and one of two hundred hardly a dry one, but it does not rain all day.
        let share = ((rain_mm - 8.0) / 400.0).clamp(0.0, 0.5);
        if share <= 0.0 { return self; }
        let now = share - even(slow(seconds / 24.0, 1) * 0.7 + slow(seconds / 9.0, 2) * 0.3);
        let falls = smooth(now / 0.10) * (0.35 + 0.65 * scene::falls(rain_mm));
        let sunny = smooth((slow(seconds / 60.0, 3) - 0.66) / 0.08);
        let snows = ((2.0 - warmth_c) / 3.0).clamp(0.0, 1.0);
        Sun { rain: falls * (1.0 - snows), snow: falls * snows, grey: smooth((now + 0.14) / 0.22) * (1.0 - 0.9 * sunny * (1.0 - snows)) * (0.55 + 0.45 * scene::falls(rain_mm)), ..self }
    }

    /// How strong a rainbow is: there has to be rain and sun, and the sun low enough for the bow to rise above the land.
    pub(crate) fn bow(&self) -> f32 {
        let high = self.from[1].clamp(0.0, 1.0).asin();
        smooth(self.rain / 0.3) * (1.0 - smooth(self.grey / 0.45)) * smooth((0.733 - high) / 0.12) * (1.0 - self.dark * 2.0).max(0.0)
    }

    /// Whence it shines, in small steps of less than half a degree. On a planet as small as
    /// this the sun stands otherwise after a walk of an hour, and if it followed every move
    /// of the eye all shadows would crawl. A step moves the shadow of a house by a hand.
    pub(crate) fn way(&self) -> Vec3 {
        let steps: f32 = if self.moves { 1024.0 } else { 128.0 };
        let v = Vec3::from_array(self.from);
        if v.length_squared() < 1e-6 { return Vec3::Y; }
        let v = v.normalize();
        let round = (v.x.atan2(v.z) * steps).round() / steps;
        let high = (v.y.clamp(-1.0, 1.0).asin() * steps).round() / steps;
        vec3(round.sin() * high.cos(), high.sin(), round.cos() * high.cos())
    }

    /// The season as this place has it, 0 the first of a northern January, and how far its
    /// winter and summer are apart.
    pub(crate) fn year_here(&self, season: f32) -> (f32, f32) {
        let strong = smooth((self.latitude.abs().to_radians() - 0.26) / 0.44);
        if self.latitude >= 0.0 { (season, strong) } else { ((season + 0.5).fract(), strong) }
    }
}

/// Slow hills and hollows along the time, 0 to 1, one in each.
fn slow(t: f64, of: u32) -> f32 {
    let knot = |k: i64| {
        let h = (k as u32).wrapping_mul(0x9E37_79B1) ^ of.wrapping_mul(0x85EB_CA77);
        let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        ((h ^ (h >> 13)) & 0xFFFF) as f32 / 65535.0
    };
    let k = t.floor();
    knot(k as i64) + (knot(k as i64 + 1) - knot(k as i64)) * smooth((t - k) as f32)
}
/// Such sums heap up round their middle. This spreads them evenly again, so that they are below a third for about a third of the time.
fn even(sum: f32) -> f32 { 1.0 / (1.0 + (-1.7 * (sum - 0.5) / 0.19).exp()) }

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How many are up at an hour, beside the evening: nearly nobody at three, and at six the
/// first fires are lit.
fn up_at(hour: f32) -> f32 {
    const ROUND: [(f32, f32); 7] = [(0.0, 0.42), (2.0, 0.12), (4.0, 0.12), (6.5, 0.75), (8.0, 1.0), (21.5, 1.0), (24.0, 0.42)];
    let h = hour.rem_euclid(24.0);
    ROUND.windows(2).find(|w| h <= w[1].0).map_or(1.0, |w| w[0].1 + (w[1].1 - w[0].1) * (h - w[0].0) / (w[1].0 - w[0].0))
}

/// Amounts of light, red, green and blue. Level ground in full sun gives back just the
/// colour of its ink.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Light {
    pub sun: Vec3,
    /// From above, and from below: what the ground throws back.
    pub sky: Vec3,
    pub bounce: Vec3,
    pub haze: Vec3,
    /// Share of the sun a shadow takes away.
    pub dark: f32,
    /// Share of the sky covered with clouds that throw shadows.
    pub clouds: f32,
}

pub(crate) fn light(sun: &Sun) -> Light {
    if sun.dark <= 0.0 { return by_day(sun); }
    let (day, night) = (by_day(sun), NIGHT);
    let k = sun.dark.clamp(0.0, 1.0);
    // The sun fades out before the moon comes up, so that no shadow leaps from one side to the
    // other. Between them all light comes from the sky, which is red low down.
    let clear = (2.0 * k - 1.0).abs();
    let glow = (1.0 - clear) * (1.0 - sun.grey.clamp(0.0, 1.0) * 0.8);
    Light {
        sun: if k < 0.5 { day.sun.lerp(vec3(1.05, 0.52, 0.26) * day.sun.x, 0.7 * glow) * clear } else { night.sun * clear },
        sky: day.sky.lerp(night.sky, k) + vec3(0.05, 0.025, 0.035) * glow,
        bounce: day.bounce.lerp(night.bounce, k),
        haze: day.haze.lerp(night.haze, k).lerp(vec3(0.62, 0.33, 0.24), 0.6 * glow),
        dark: if k < 0.5 { day.dark } else { night.dark },
        clouds: day.clouds + (night.clouds - day.clouds) * k,
    }
}

/// By the moon. The eye sees next to no colour then (`lit` in `common.wgsl`).
const NIGHT: Light = Light {
    sun: vec3(0.140, 0.180, 0.285),
    sky: vec3(0.050, 0.068, 0.125),
    bounce: vec3(0.033, 0.040, 0.066),
    haze: vec3(0.024, 0.034, 0.068),
    dark: 0.85,
    clouds: 0.2,
};

fn by_day(sun: &Sun) -> Light {
    let (warm, wet) = (sun.warm.clamp(0.0, 1.0), sun.grey.clamp(0.0, 1.0));
    // Behind clouds one sees little of a sunset.
    let red = sun.low * (1.0 - 0.85 * wet);
    let mut sky = vec3(0.60, 0.70, 0.86) * 0.52;
    let high = sun.way().y.max(0.42);
    let tint = vec3(1.0, 0.97, 0.91).lerp(vec3(1.0, 0.87, 0.67), warm);
    let tint = tint.lerp(vec3(1.0, 0.56, 0.27), 0.85 * red);
    let left = 1.0 - (sky.x + sky.y + sky.z) / 3.0;
    let mut strong = (left / high).min(1.3);
    // Under rain clouds the light is greyer and comes from everywhere.
    strong *= 1.0 - 0.5 * wet;
    sky = sky.lerp(vec3(0.52, 0.55, 0.60), wet * 0.7).lerp(vec3(0.36, 0.30, 0.44), 0.75 * red);
    let clear = vec3(0.66, 0.77, 0.86).lerp(vec3(0.90, 0.80, 0.66), warm * 0.55);
    Light {
        sun: tint * strong,
        sky,
        bounce: vec3(0.40, 0.35, 0.28),
        haze: clear.lerp(vec3(0.62, 0.66, 0.70), wet * 0.8).lerp(vec3(0.74, 0.47, 0.42), 0.8 * red),
        dark: 1.0 - 0.45 * wet,
        clouds: (0.22 + 0.5 * wet + 0.1 * sun.haze.clamp(0.0, 1.0)).min(0.8),
    }
}

/// One shadow map: a square of land as the sun sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shade {
    /// From places measured from the eye to the map: -1 to 1 across it, 0 to 1 away from the sun.
    pub to_map: Mat4,
    /// Metres of land in one dot of the map.
    pub dot: f32,
    /// What is added to a depth so that a face does not shade itself.
    pub slack: f32,
    right: Vec3,
    up: Vec3,
    sun: Vec3,
    /// The middle in those three directions, and how far the map reaches in each.
    middle: Vec3,
    round: f32,
    deep: f32,
    /// How low the land lies anywhere, measured from the eye: no shadow goes on below that.
    low: f32,
    /// Metres by which this map may be drawn again beside where it lies now, before the wider ones are.
    loose: f32,
}

pub(crate) const SHADES: usize = 4;
/// Which part of the view each map is made for, in distances to the point looked at.
const SLICES: [[f32; 2]; SHADES] = [[0.30, 1.30], [0.9, 2.7], [1.8, 6.5], [4.0, 18.0]];

/// `low` is where the lowest of the land lies, measured from the eye.
pub(crate) fn shades(view: &View, sun: Vec3, low: f32, dots: u32) -> [Shade; SHADES] {
    let side = if sun.y.abs() > 0.999 { Vec3::X } else { Vec3::Y };
    let right = side.cross(sun).normalize();
    let up = sun.cross(right);
    let wide = (view.half[0] * view.half[0] + view.half[1] * view.half[1]).sqrt();
    let steady = stepped(view.far, 4.0);
    SLICES.map(|[near, end]| {
        // The smallest ball round this part of what is seen. It is the same ball whichever
        // way the eye turns.
        let along = ((near + end) * 0.5 * (1.0 + wide * wide)).min(end);
        let round = ((end - along).powi(2) + (end * wide).powi(2)).sqrt() * steady;
        let dot = 2.0 * round / dots.max(1) as f32;
        let middle = view.stands + (view.ahead * along * view.far).as_dvec3();
        let onto = |axis: Vec3| {
            let axis = axis.as_dvec3();
            let step = dot as f64;
            ((middle.dot(axis) / step).floor() * step - view.stands.dot(axis)) as f32
        };
        let at = vec3(onto(right), onto(up), (middle - view.stands).dot(sun.as_dvec3()) as f32);
        // Hills far off in the direction of the sun still throw their shadow in here.
        let deep = round * 1.5 + 3000.0 * view.hills;
        let to_map = Mat4::from_rows(
            (right / round).extend(-at.x / round),
            (up / round).extend(-at.y / round),
            (-sun / (2.0 * deep)).extend(0.5 + at.z / (2.0 * deep)),
            Vec4::W,
        );
        Shade { to_map, dot, slack: 0.6 * dot / (2.0 * deep), right, up, sun, middle: at, round, deep, low, loose: 0.0 }
    })
}

impl Shade {
    /// The same map, for an eye that has gone on by so much since it was drawn.
    pub fn seen_from(&self, on: Vec3) -> Shade {
        Shade { to_map: self.to_map * Mat4::from_translation(on), middle: self.middle - vec3(on.dot(self.right), on.dot(self.up), on.dot(self.sun)), low: self.low - on.y, ..*self }
    }
    /// Does it still lie nearly where this one would, and show the land as large?
    pub fn is_like(&self, o: &Shade) -> bool {
        // Beside the next smaller map that is not much more than its rim, by which `loosened` goes.
        const FAR: f32 = 0.03;
        self.sun == o.sun && self.dot == o.dot && (self.middle - o.middle).truncate().length() < FAR * o.round && (self.middle.z - o.middle.z).abs() < 0.1 * o.deep
    }
    /// It may be drawn again a little beside this in the next picture, and what stands near its edge has to be in the
    /// wider one as well.
    pub fn loosened(self) -> Shade { Shade { loose: 0.1 * self.round, ..self } }

    /// Does all of the shadow of such a ball fall where only this map is asked? As the sun sees it a
    /// thing lies where its shadow does, and each spot of the land asks the smallest map it lies in, but
    /// for the rim, where the next one is asked as well (`in_sun` in `common.wgsl`). A wider map asks some
    /// dots to every side, `dot` metres each. But a map ends in the direction of the light as well, and what
    /// lies behind that end asks the next: with a low sun that is half of the land one sees.
    fn serves(&self, middle: Vec3, round: f32, dot: f32) -> bool {
        const RIM: f32 = 0.82;
        let reach = RIM * self.round - round - 8.0 * dot - self.loose;
        let long = (middle.y + round - self.low).max(0.0) / self.sun.y.max(0.01);
        middle.dot(self.sun) - self.middle.z - round - long - 8.0 * dot > -self.deep
            && (middle.dot(self.right) - self.middle.x).abs() < reach
            && (middle.dot(self.up) - self.middle.y).abs() < reach
    }

    /// Does this ball belong into this map? It does if its shadow falls into it and may lie on something in
    /// view, and if no smaller map serves it.
    pub fn wants(&self, view: &View, smaller: &[Shade], middle: Vec3, round: f32) -> bool {
        // The edge of a shadow is softened over some dots of the map.
        self.takes(middle, round) && view.sees_shadow(middle, round + 8.0 * self.dot, self.sun) && !smaller.iter().any(|s| s.serves(middle, round, self.dot))
    }

    /// Could a ball of this size, measured from the eye, throw a shadow into this map?
    fn takes(&self, middle: Vec3, round: f32) -> bool {
        let reach = self.round + round;
        let toward = middle.dot(self.sun) - self.middle.z;
        (middle.dot(self.right) - self.middle.x).abs() < reach
            && (middle.dot(self.up) - self.middle.y).abs() < reach
            && toward.abs() < self.deep + round
    }
}
