//! What the card is told before each picture of the region: the same rows as `Scene` in
//! `shaders/common.wgsl`, in the same order.

use crate::Sun;
use crate::eye::View;
use crate::sun::{Light, SHADES, Shade};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

/// After so many seconds waves and smoke begin again. Every one of them goes through a whole
/// number of rounds in that time, so nobody can see it. Seconds since the program began would
/// lose their fractions after a day.
pub(crate) const ROUND_S: f64 = 600.0;
/// Clouds: metres in a cell of them, and cells until they come round again.
const CLOUD_M: f64 = 5200.0;
const CLOUD_CELLS: f64 = 64.0;
/// Fine patterns come round again after so many metres.
const FINE_M: f64 = 1024.0;

/// What a map view does to one half of the picture.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct SideRow { pub land: [f32; 4], pub lines: [f32; 4], pub hatch: [f32; 4] }

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct SceneRow {
    pub eye: [f32; 4],
    pub fine: [f32; 4],
    pub ahead: [f32; 4],
    pub right: [f32; 4],
    pub up: [f32; 4],
    pub sun: [f32; 4],
    pub sunlight: [f32; 4],
    pub skylight: [f32; 4],
    pub bounce: [f32; 4],
    pub haze: [f32; 4],
    pub air: [f32; 4],
    pub wind: [f32; 4],
    pub drift: [f32; 4],
    pub cut: [f32; 4],
    pub focus: [f32; 4],
    pub overlay: [f32; 4],
    pub shade_dot: [f32; 4],
    pub shade_slack: [f32; 4],
    pub shade_to: [[[f32; 4]; 4]; SHADES],
    pub figure_at: [[f32; 4]; 2],
    pub above_at: [[f32; 4]; 2],
    pub side: [SideRow; 2],
    pub weather_at: [f32; 4],
    pub season: [f32; 4],
    pub dusk: [f32; 4],
}

/// From where one part of a picture is seen.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct LookRow { pub to_window: [[f32; 4]; 4], pub more: [f32; 4] }

impl LookRow {
    pub fn of(to_window: Mat4, more: f32) -> LookRow { LookRow { to_window: to_window.to_cols_array_2d(), more: [more, 0.0, 0.0, 0.0] } }
}

fn four(v: Vec3, w: f32) -> [f32; 4] { [v.x, v.y, v.z, w] }

/// Everything but what a map view adds. `goes` are the seconds of people and goods, and `seconds` those of water, smoke and clouds.
pub(crate) fn scene(view: &View, sun: &Sun, light: &Light, [goes, seconds]: [f64; 2], shades: Option<&[Shade; SHADES]>, narrow: bool, many: u32) -> SceneRow {
    let s = view.stands;
    let fine = |v: f64| v.rem_euclid(FINE_M) as f32;
    let cloud = |v: f64, pace: f64| (v / CLOUD_M + seconds * pace).rem_euclid(CLOUD_CELLS) as f32;
    let far = view.far.max(900.0);
    // The nearer the player looks, the less air there is before what they look at. From high
    // above the haze would lie over everything, so it always begins behind the middle.
    let thick = (0.02 + 0.11 * sun.haze.clamp(0.0, 1.5) + 0.28 * sun.grey.clamp(0.0, 1.0)) / far;
    let mut row = SceneRow {
        eye: [s.x as f32, s.y as f32, s.z as f32, view.far],
        fine: [fine(s.x), fine(s.z), view.dots[0], view.dots[1]],
        ahead: four(view.ahead, view.near),
        right: four(view.right * view.half[0], (goes.rem_euclid(ROUND_S)) as f32),
        up: four(view.up * view.half[1], 0.0),
        sun: four(sun.way(), if shades.is_some() { light.dark } else { 0.0 }),
        sunlight: four(light.sun, sun.dark.clamp(0.0, 1.0)),
        skylight: four(light.sky, (seconds.rem_euclid(ROUND_S)) as f32),
        bounce: four(light.bounce, view.hills),
        haze: four(light.haze, thick),
        air: [sun.rain.clamp(0.0, 1.0), sun.snow.clamp(0.0, 1.0), light.clouds, view.far * 1.15],
        wind: [
            cloud(s.x, 0.012),
            cloud(s.z, -0.007),
            fine(seconds * 0.9),
            fine(seconds * -0.5),
        ],
        drift: [fine(seconds * -0.6), fine(seconds * 0.8), view.dots_a_metre(view.near) * view.near, sun.up.clamp(0.0, 1.0)],
        cut: [0.0; 4],
        focus: [view.far, if narrow { 1.6 } else { 0.0 }, f32::MAX, many as f32],
        overlay: [0.0, 0.0, 1.0, 1.2],
        shade_dot: [1.0; 4],
        shade_slack: [0.0; 4],
        shade_to: [Mat4::IDENTITY.to_cols_array_2d(); SHADES],
        figure_at: [[0.0, 0.0, 1.0, 1.0]; 2],
        above_at: [[0.0, 0.0, 1.0, 1.0]; 2],
        side: [SideRow::default(); 2],
        weather_at: [0.0; 4],
        season: [0.0; 4],
        // Red where the sun sets, as long as there is light in the sky, and how strong a rainbow is.
        dusk: [sun.sets[0], sun.sets[1], sun.low * (1.0 - 0.85 * sun.grey.clamp(0.0, 1.0)), sun.bow()],
    };
    if let Some(shades) = shades {
        for (i, shade) in shades.iter().enumerate() {
            row.shade_dot[i] = shade.dot;
            row.shade_slack[i] = shade.slack;
            row.shade_to[i] = shade.to_map.to_cols_array_2d();
        }
    }
    row
}

/// The line of a cut, measured from the eye: the direction in which the land stays, and how
/// far the eye is on that side of it.
pub(crate) fn cut_row(view: &View, ends: [[f64; 2]; 2]) -> [f32; 4] {
    let (dx, dz) = (ends[1][0] - ends[0][0], -(ends[1][1] - ends[0][1]));
    let long = (dx * dx + dz * dz).sqrt();
    if long < 1e-6 { return [0.0; 4]; }
    let mut away = [-dz / long, dx / long];
    // What stays is what lies beyond the line as the player looks.
    if away[0] * view.ahead.x as f64 + away[1] * view.ahead.z as f64 <= 0.0 { away = [-away[0], -away[1]]; }
    let off = (view.stands.x - ends[0][0]) * away[0] + (view.stands.z + ends[0][1]) * away[1];
    [away[0] as f32, away[1] as f32, off as f32, 1.0]
}
