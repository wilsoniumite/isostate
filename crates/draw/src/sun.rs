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
/// The light is always that of a day, in the middle of its afternoon: high enough to show
/// everything, and from one side, so that every hill and house throws a shadow one can see.
const HOUR: f64 = 38.0;
/// In a polar winter the sun would not rise. The picture lets it stand this high, or there
/// would be nothing to look at.
const LOWEST: f64 = 0.26;

/// How far north the sun stands overhead at a time of the year, in radians.
fn leaning(season: f64) -> f64 { -(LEAN * PI / 180.0) * (TAU * (season + 10.0 / 365.0)).cos() }

impl Sun {
    /// The sun over a place, `latitude` in degrees, north above nought. `season` is the share
    /// of the year gone since the first of January. The air is that of a fair day; whoever
    /// knows the month's weather puts it in afterwards.
    pub fn over(latitude: f64, season: f32, night: bool) -> Sun {
        let south = if latitude < 0.0 { -1.0 } else { 1.0 };
        if night {
            // A moon that lights the land from the other side, high and cool.
            let from = vec3(0.42, 0.74, 0.5 * south as f32).normalize();
            return Sun { from: from.to_array(), warm: 0.0, haze: 0.35, rain: 0.0, snow: 0.0 };
        }
        let (lat, lean, hour) = (latitude * PI / 180.0, leaning(season as f64), HOUR * PI / 180.0);
        let mut from = DVec3::new(
            -lean.cos() * hour.sin(),
            lat.sin() * lean.sin() + lat.cos() * lean.cos() * hour.cos(),
            lat.sin() * lean.cos() * hour.cos() - lat.cos() * lean.sin(),
        );
        if from.y < LOWEST {
            let flat = (from.x * from.x + from.z * from.z).sqrt().max(1e-6);
            let along = (1.0 - LOWEST * LOWEST).sqrt() / flat;
            from = DVec3::new(from.x * along, LOWEST, from.z * along);
        }
        let from = from.normalize().as_vec3();
        let low = 1.0 - (from.y / 0.8).clamp(0.0, 1.0);
        Sun { from: from.to_array(), warm: 0.5 + 0.5 * low, haze: 0.4 + 0.35 * low, rain: 0.0, snow: 0.0 }
    }

    /// The same sky in a month with so many millimetres of rain and so many degrees. Below 25 mm
    /// it is fair whenever one looks; at 175 it is as wet as a picture gets. In the cold it
    /// comes down as snow, and about nought as some of each.
    pub fn weather(self, rain_mm: f32, warmth_c: f32) -> Sun {
        let falls = ((rain_mm - 25.0) / 150.0).clamp(0.0, 1.0);
        let snows = ((2.0 - warmth_c) / 3.0).clamp(0.0, 1.0);
        Sun { rain: falls * (1.0 - snows), snow: falls * snows, ..self }
    }

    /// Whence it shines, in small steps of less than half a degree. On a planet as small as
    /// this the sun stands otherwise after a walk of an hour, and if it followed every move
    /// of the eye all shadows would crawl. A step moves the shadow of a house by a hand.
    pub(crate) fn way(&self) -> Vec3 {
        const STEPS: f32 = 128.0;
        let v = Vec3::from_array(self.from);
        if v.length_squared() < 1e-6 { return Vec3::Y; }
        let v = v.normalize();
        let round = (v.x.atan2(v.z) * STEPS).round() / STEPS;
        let high = (v.y.clamp(-1.0, 1.0).asin() * STEPS).round() / STEPS;
        vec3(round.sin() * high.cos(), high.sin(), round.cos() * high.cos())
    }

    /// The season as this place has it, 0 the first of a northern January, and how far its
    /// winter and summer are apart. Read back from how high the sun stands, because that is
    /// all the drawing is told of where on the planet the region lies.
    pub(crate) fn year_here(&self, season: f32, night: bool) -> (f32, f32) {
        if night {
            // The moon says only on which half of the planet it shines.
            return if self.from[2] >= 0.0 { (season, 0.8) } else { ((season + 0.5).fract(), 0.8) };
        }
        let lean = leaning(season as f64);
        let (a, b) = (lean.sin(), lean.cos() * (HOUR * PI / 180.0).cos());
        let latitude = ((self.from[2] as f64).atan2(self.from[1] as f64) + a.atan2(b)) as f32;
        let t = ((latitude.abs() - 0.26) / 0.44).clamp(0.0, 1.0);
        let strong = t * t * (3.0 - 2.0 * t);
        if latitude >= 0.0 { (season, strong) } else { ((season + 0.5).fract(), strong) }
    }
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

pub(crate) fn light(sun: &Sun, night: bool) -> Light {
    let (warm, wet) = (sun.warm.clamp(0.0, 1.0), sun.rain.max(sun.snow * 0.7).clamp(0.0, 1.0));
    if night {
        return Light {
            sun: vec3(0.20, 0.26, 0.42),
            sky: vec3(0.075, 0.105, 0.195),
            bounce: vec3(0.05, 0.06, 0.10),
            haze: vec3(0.035, 0.05, 0.10),
            dark: 0.85,
            clouds: 0.2,
        };
    }
    let mut sky = vec3(0.60, 0.70, 0.86) * 0.52;
    let high = sun.way().y.max(0.42);
    let tint = vec3(1.0, 0.97, 0.91).lerp(vec3(1.0, 0.87, 0.67), warm);
    let left = 1.0 - (sky.x + sky.y + sky.z) / 3.0;
    let mut strong = (left / high).min(1.3);
    // Under rain clouds the light is greyer and comes from everywhere.
    strong *= 1.0 - 0.5 * wet;
    sky = sky.lerp(vec3(0.52, 0.55, 0.60), wet * 0.7);
    let clear = vec3(0.66, 0.77, 0.86).lerp(vec3(0.90, 0.80, 0.66), warm * 0.55);
    Light {
        sun: tint * strong,
        sky,
        bounce: vec3(0.40, 0.35, 0.28),
        haze: clear.lerp(vec3(0.62, 0.66, 0.70), wet * 0.8),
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
}

pub(crate) const SHADES: usize = 4;
/// Which part of the view each map is made for, in distances to the point looked at.
const SLICES: [[f32; 2]; SHADES] = [[0.30, 1.30], [0.9, 2.7], [1.8, 6.5], [4.0, 18.0]];

pub(crate) fn shades(view: &View, sun: Vec3, dots: u32) -> [Shade; SHADES] {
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
        Shade { to_map, dot, slack: 0.6 * dot / (2.0 * deep), right, up, sun, middle: at, round, deep }
    })
}

impl Shade {
    /// Could a ball of this size, measured from the eye, throw a shadow into this map?
    pub fn takes(&self, middle: Vec3, round: f32) -> bool {
        let reach = self.round + round;
        let toward = middle.dot(self.sun) - self.middle.z;
        (middle.dot(self.right) - self.middle.x).abs() < reach
            && (middle.dot(self.up) - self.middle.y).abs() < reach
            && toward > -reach
            && toward < self.deep + round
    }
}
