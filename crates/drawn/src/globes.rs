//! The small planets beside each setting of a planet (design page 18: "Changing a setting makes
//! nothing yet, but small pictures beside it show what it does").
//!
//! The same planet five times, from the lowest value of one setting to its highest, and all the
//! others at their usual. It is no planet that the game would make: that takes a minute. It is
//! painted dot by dot from a little noise, and exaggerates the one thing it is about.

use std::f32::consts::TAU;

/// The settings of a planet, with their names on the page. Most change what it looks like from afar; its ages are
/// shown in a cut.
const SETTINGS: [&str; 26] = [
    "radius_km", "spacing_km", "land", "continents", "plates", "plate_speed", "supercontinents", "hotspots", "islands", "axial_tilt",
    "deep_time", "warmth", "rain", "wear", "young_ranges", "ice_ages", "sea_fall_m", "coal", "ore",
    "ages", "stiff_crust", "sky_squeeze", "river_load", "wandering_rivers", "ice_cycles", "oil",
];
/// Steps from the lowest to the highest.
const STEPS: u32 = 5;

/// The number of `radius_km.3` among these pictures.
pub(crate) fn find(rest: &str) -> Option<u32> {
    let (name, step) = rest.split_once('.')?;
    let (n, step) = (SETTINGS.iter().position(|s| *s == name)? as u32, step.parse::<u32>().ok()?);
    (step < STEPS).then_some(n * STEPS + step)
}
pub(crate) const MANY: u32 = SETTINGS.len() as u32 * STEPS;
/// `radius_km.0`, `radius_km.1` and so on, for the sheet on which they are judged.
pub(crate) fn names() -> impl Iterator<Item = String> { SETTINGS.iter().flat_map(|s| (0..STEPS).map(move |n| format!("{s}.{n}"))) }

fn chance(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h = (h ^ (h >> 13)).wrapping_mul(0x5bd1_e995);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}
/// Smooth hills between nought and one, one to a unit.
fn hills(p: [f32; 3]) -> f32 {
    let f = p.map(f32::floor);
    let i = f.map(|v| v as i32);
    let t: [f32; 3] = std::array::from_fn(|k| { let v = p[k] - f[k]; v * v * (3.0 - 2.0 * v) });
    let mut sum = 0.0;
    for n in 0..8 {
        let on = [n & 1, n >> 1 & 1, n >> 2 & 1];
        let w: f32 = (0..3).map(|k| if on[k] == 1 { t[k] } else { 1.0 - t[k] }).product();
        sum += w * chance(i[0] + on[0], i[1] + on[1], i[2] + on[2]);
    }
    sum
}
fn rough(p: [f32; 3], fine: f32) -> f32 {
    let (mut sum, mut whole, mut k, mut by) = (0.0, 0.0, 1.0, 1.0);
    for _ in 0..4 { sum += hills(p.map(|v| v * by + 7.3)) * k; whole += k; k *= fine; by *= 2.1; }
    sum / whole
}
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { let t = t.clamp(0.0, 1.0); std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t) }
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

pub(crate) fn paint(number: u32, dots: u32) -> Vec<u8> {
    let name = SETTINGS.get((number / STEPS) as usize).copied().unwrap_or_default();
    let v = (number % STEPS) as f32 / (STEPS - 1) as f32;
    let when = |of: &str, usual: f32, from: f32, to: f32| if name == of { from + (to - from) * v } else { usual };
    // With room for the line round it.
    let size = when("radius_km", 0.86, 0.4, 0.88);
    let land = when("land", 0.40, 0.10, 0.90) + when("sea_fall_m", 0.0, -0.03, 0.16);
    let shelf = when("continents", 0.05, 0.0, 0.2);
    let tilt = when("axial_tilt", 0.41, 0.0, 1.57);
    let ice = when("warmth", 0.12, 0.52, -0.1) + when("ice_ages", 0.0, -0.06, 0.34);
    let hot = when("warmth", 0.0, -0.4, 0.5);
    let wet = when("rain", 0.5, 0.05, 1.0);
    let peaks = when("young_ranges", 0.5, 0.1, 1.0) * when("plate_speed", 1.0, 0.35, 1.7) * when("deep_time", 1.0, 1.5, 0.35) * when("wear", 1.0, 1.5, 0.3);
    // Soft crust folds sharp and narrow, stiff crust bends broad and low.
    let sharp = when("stiff_crust", 1.0, 2.2, 0.26);
    let squeeze = when("sky_squeeze", 0.0, -0.4, 1.0);
    let small = when("islands", 0.03, 0.0, 0.22);
    let block = when("spacing_km", 0.0, 0.0, 9.0);
    let one = name == "supercontinents";
    let (sea, deep, shallow) = ([74.0, 128.0, 176.0], [38.0, 74.0, 132.0], [124.0, 184.0, 206.0]);

    let fine = 4usize;
    let mut out = Vec::with_capacity((dots * dots * 4) as usize);
    for y in 0..dots as usize {
        for x in 0..dots as usize {
            let (mut sum, mut cover) = ([0.0f32; 3], 0.0f32);
            for n in 0..fine * fine {
                let at = |v: usize, k: usize| ((v as f32 + (k as f32 + 0.5) / fine as f32) / dots as f32 - 0.5) * 2.0 / size;
                let (px, py) = (at(x, n % fine), -at(y, n / fine));
                let r2 = px * px + py * py;
                if r2 > 1.0 {
                    // A dark line round it, as round every other picture.
                    if r2.sqrt() < 1.0 + 1.8 / (dots as f32 * 0.5 * size) { for (s, c) in sum.iter_mut().zip([58.0, 42.0, 32.0]) { *s += c * 0.85; } cover += 0.85; }
                    continue;
                }
                let mut p = [px, py, (1.0 - r2).sqrt()];
                let light = 0.5 + 0.62 * dot(p, [-0.42, 0.56, 0.71]).max(0.0);
                if block > 1.0 { let k = 22.0 / block; p = p.map(|v| (v * k).round() / k); }
                let away = (p[0] * tilt.sin() + p[1] * tilt.cos()).abs();
                let mut high = rough(p.map(|v| v * 1.7), 0.5);
                // One great land, two, or as chance has it.
                if one && v > 0.2 {
                    let near = if v < 0.7 { dot(p, [0.1, 0.1, 0.99]) } else { dot(p, [-0.72, 0.2, 0.66]).max(dot(p, [0.74, -0.12, 0.66])) };
                    high = high * 0.45 + (near - if v < 0.7 { 0.55 } else { 0.62 }) * 0.9 + 0.3;
                }
                high += (hills(p.map(|v| v * 9.0)) - 0.58).max(0.0) * small * 9.0;
                let shore = 0.66 - land * 0.32;
                // Ranges run along where one thing meets another, and are the broader the higher they are.
                let ranged = ((1.0 - (hills(p.map(|v| v * 2.6 + 31.0)) - 0.5).abs() * 4.6 * sharp / peaks.max(0.2)).max(0.0) * peaks * 1.9 * sharp.clamp(0.85, 1.5)).min(1.25);
                let mut c = if high > shore {
                    let dry = (1.0 - ((away - 0.36) * 4.4).abs()).max(0.0) * (1.3 - wet) + (0.45 - wet).max(0.0) * 1.6;
                    let green = mix([92.0, 142.0, 74.0], [62.0, 116.0, 66.0], hills(p.map(|v| v * 5.0)));
                    // The further from the sea, the drier the air has become on its way.
                    let inland = ((high - shore) * 11.0).min(1.0) * squeeze;
                    let ground = mix(green, [214.0, 188.0, 122.0], if squeeze == 0.0 { dry + hot * 0.4 } else { dry * 0.5 + inland });
                    let ground = mix(ground, [136.0, 116.0, 96.0], ranged * 0.95);
                    mix(ground, [246.0, 246.0, 246.0], (ranged - 0.62) * 2.4)
                } else {
                    let under = (shore - high) / 0.16;
                    if under * 0.16 < shelf { shallow } else { mix(sea, deep, under) }
                };
                if name == "hotspots" {
                    // A chain for each, where the crust slid over the fire.
                    for s in 0..number % STEPS * 2 {
                        let a = s as f32 * 2.4;
                        for k in 0..4 { let q = [a.cos() * 0.6 + k as f32 * 0.09, a.sin() * 0.55 - k as f32 * 0.06]; let far = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt(); if far < 0.085 - 0.014 * k as f32 { c = if k == 0 && far < 0.045 { [238.0, 112.0, 40.0] } else { [104.0, 84.0, 70.0] }; } }
                    }
                }
                if name == "plates" {
                    let many = 2 + (v * 20.0) as i32;
                    let middle = |s: i32| { let (a, h) = (chance(s, 5, 1) * TAU, chance(s, 9, 2) * 2.0 - 1.0); let k = (1.0 - h * h).sqrt(); [a.cos() * k, h, a.sin() * k] };
                    let (mut first, mut second) = ((-2.0f32, [0.0; 3]), (-2.0f32, [0.0; 3]));
                    for s in 0..many { let m = middle(s); let d = dot(p, m); if d > first.0 { second = first; first = (d, m); } else if d > second.0 { second = (d, m); } }
                    // How far it is to the line between the two nearest, however near they are to each other.
                    let apart = { let v: [f32; 3] = std::array::from_fn(|k| first.1[k] - second.1[k]); dot(v, v).sqrt().max(1e-3) };
                    if (first.0 - second.0) / apart < 0.045 { c = [206.0, 78.0, 44.0]; }
                }
                if name == "river_load" && high > shore {
                    // Along each river rock laid bare, or a plain that it has built.
                    let off = (hills(p.map(|v| v * 3.4 + 17.0)) - 0.5).abs();
                    let plain = 0.012 + v * 0.10;
                    if off < plain { c = mix([148.0, 138.0, 128.0], [176.0, 200.0, 96.0], v * 1.6); }
                    if off < 0.012 { c = [84.0, 146.0, 200.0]; }
                }
                if name == "wandering_rivers" && high > shore {
                    // In rows like the teeth of a comb, or wherever they please.
                    let bends = (hills(p.map(|w| w * 3.1 + 5.0)) - 0.5) * 7.0 * v + (hills(p.map(|w| w * 9.0)) - 0.5) * 1.6 * v;
                    let row = p[0] * 5.5 + p[1] * 1.4 + bends;
                    if (row - row.round()).abs() < 0.10 { c = [142.0, 204.0, 240.0]; }
                }
                if name == "oil" {
                    let there = hills(p.map(|v| v * 7.0 + 83.0));
                    // Under the shallow sea as well as under the land.
                    if high > shore - 0.05 && there > 0.95 - v * 0.42 { c = [58.0, 36.0, 74.0]; }
                }
                if name == "coal" || name == "ore" {
                    let there = hills(p.map(|v| v * 8.0 + if name == "coal" { 3.0 } else { 61.0 }));
                    if high > shore && there > 0.95 - v * 0.42 { c = if name == "coal" { [40.0, 38.0, 42.0] } else { [240.0, 188.0, 42.0] }; }
                }
                if away > 1.0 - ice * (0.86 + 0.3 * hills(p.map(|v| v * 6.0))) { c = [242.0, 246.0, 250.0]; }
                if name == "ice_cycles" {
                    // As far as the ice came each time, one line inside the other.
                    let spells = (v * 8.0).round();
                    let from = 1.0 - 0.09 * spells;
                    let ring = (away + 0.03 * hills(p.map(|v| v * 5.0)) - from) / 0.09;
                    if spells > 0.0 && ring > 0.0 && ring.fract() < 0.6 { c = [242.0, 246.0, 250.0]; }
                }
                if name == "ages" && px > 0.06 && py < 0.12 {
                    // A quarter is cut out, and the ages lie in it like the rings of a tree.
                    let many = 1.0 + (v * 11.0).round();
                    let r = ((px - 0.06).powi(2) + (py - 0.12).powi(2)).sqrt() / 0.98;
                    let ring = ((1.0 - r) / 0.62 * many).max(0.0);
                    c = if r < 0.38 { mix([246.0, 178.0, 74.0], [214.0, 92.0, 44.0], r * 2.6) } else {
                        let k = ring as i32;
                        let of = [[176.0, 142.0, 104.0], [122.0, 100.0, 86.0], [206.0, 182.0, 138.0], [150.0, 108.0, 82.0]][k.rem_euclid(4) as usize];
                        if ring.fract() < 0.10 * many / 6.0 { mix(of, [70.0, 54.0, 46.0], 0.6) } else { of }
                    };
                }
                for k in 0..3 { sum[k] += (c[k] * light).min(255.0); }
                cover += 1.0;
            }
            for s in sum { out.push(if cover > 0.0 { (s / cover).round() as u8 } else { 0 }); }
            out.push((cover / (fine * fine) as f32 * 255.0).round() as u8);
        }
    }
    out
}
