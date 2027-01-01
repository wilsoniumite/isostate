//! What can be bought, learned or decreed and is no piece of the map: a sack, a bolt of cloth, a
//! chip, a crown. They are modelled like everything else, few clear shapes in flat colours, and
//! stand only on the small pictures of the pages (`pictures`).
//!
//! Each has one feature by which it is known at twenty points, drawn larger than life. The colours
//! come from the table in `pictures.toml`, so one maker serves flour, salt and cement.

use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::shade;
use crate::taken::marks;
use kit::{Detail, Mesh};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const UP: P = [0.0, 1.0, 0.0];
const HERE: P = [0.0, 0.0, 1.0];

/// The colours of one line of the table, and what stands in for one it leaves out.
struct Cols<'a>(&'a [Rgba]);
impl Cols<'_> {
    fn or(&self, n: usize, usual: &str) -> Rgba { self.0.get(n).copied().unwrap_or_else(|| ink(usual)) }
}

/// A colour as it is written on a page, `#rrggbb`, in the light the old palette counts in.
pub(crate) fn ink(hex: &str) -> Rgba {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x80_80_80);
    let light = |v: u32| { let s = (v & 255) as f32 / 255.0; if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) } };
    [light(n >> 16), light(n >> 8), light(n), 1.0]
}
fn glow(c: Rgba) -> Rgba { [c[0], c[1], c[2], marks::GLOWING] }

const OAK: &str = "#a97b4b";
const DARK: &str = "#4a3a2e";
const IRON: &str = "#5b5f66";
const STEEL: &str = "#a9b2ba";
const BRASS: &str = "#d2a23f";
const CREAM: &str = "#f1e6cc";
const PAPER: &str = "#f6efdf";
const RED: &str = "#b8402e";
const BLUE: &str = "#3f6fa3";
const GREEN: &str = "#5f8a3f";
const STRAW: &str = "#dcb95e";
const GLASS: &str = "#a8d0d8";
const BLACK: &str = "#2d2b2e";
const WHITE: &str = "#f4f2ec";
const GOLD: &str = "#e6b422";
const SKY: &str = "#5b93bd";
const LEAF: &str = "#7fae4e";
const COAL: &str = "#2f2d30";

// ---------------------------------------------------------------- shapes that many share

fn egg(h: &mut Hand, at: P, r: f32, high: f32, c: Rgba) {
    h.turned(at, &[[0.0, -high], [r * 0.7, -high * 0.7], [r, 0.0], [r * 0.7, high * 0.7], [0.0, high]], 8, c);
}
fn ball(h: &mut Hand, at: P, r: f32, c: Rgba) { egg(h, at, r, r, c); }

/// Part of a flat ring that looks to the front, with its thickness.
fn arc(h: &mut Hand, [cx, cy]: [f32; 2], [r0, r1]: [f32; 2], [a0, a1]: [f32; 2], [z0, z1]: [f32; 2], c: Rgba) {
    let n = ((a1 - a0).abs() / 0.4).ceil().max(2.0) as usize;
    let on = |a: f32, r: f32, z: f32| [cx + a.cos() * r, cy + a.sin() * r, z];
    for i in 0..n {
        let (a, b) = (a0 + (a1 - a0) * i as f32 / n as f32, a0 + (a1 - a0) * (i + 1) as f32 / n as f32);
        let m = (a + b) * 0.5;
        let out = [m.cos(), m.sin(), 0.0];
        h.face(&[on(a, r0, z1), on(a, r1, z1), on(b, r1, z1), on(b, r0, z1)], c, HERE);
        h.face(&[on(a, r1, z1), on(b, r1, z1), on(b, r1, z0), on(a, r1, z0)], shade(c, 0.9 + 0.1 * out[1]), out);
        h.face(&[on(a, r0, z1), on(b, r0, z1), on(b, r0, z0), on(a, r0, z0)], shade(c, 0.72), out.map(|v| -v));
    }
    for (a, k) in [(a0, -1.0f32), (a1, 1.0)] {
        h.face(&[on(a, r0, z0), on(a, r1, z0), on(a, r1, z1), on(a, r0, z1)], shade(c, 0.95), [-a.sin() * k, a.cos() * k, 0.0]);
    }
}
fn hoop(h: &mut Hand, at: [f32; 2], r: [f32; 2], z: [f32; 2], c: Rgba) { arc(h, at, r, [0.0, TAU], z, c); }

/// A stone broken from the rock.
fn rock(h: &mut Hand, [x, y, z]: P, r: f32, high: f32, c: Rgba, n: i32) {
    let ring = |h: &Hand, k: i32, rr: f32, yy: f32| -> Vec<P> {
        (0..6).map(|i| {
            let a = TAU * i as f32 / 6.0 + n as f32 * 0.7;
            let j = 0.82 + 0.36 * h.luck(n * 31 + i + k * 11);
            [x + a.cos() * rr * j, y + yy * (0.85 + 0.3 * h.luck(n * 17 + i + k * 7)), z + a.sin() * rr * j]
        }).collect()
    };
    let rings = [ring(h, 0, r * 0.88, 0.0), ring(h, 1, r, high * 0.5), ring(h, 2, r * 0.56, high)];
    for w in rings.windows(2) {
        for i in 0..6 {
            let j = (i + 1) % 6;
            let m = [(w[0][i][0] + w[0][j][0]) * 0.5 - x, 0.35 * high, (w[0][i][2] + w[0][j][2]) * 0.5 - z];
            h.face(&[w[0][i], w[0][j], w[1][j], w[1][i]], shade(c, 0.84 + 0.2 * h.luck(n * 13 + i as i32)), m);
        }
    }
    h.face(&rings[2], shade(c, 1.1), UP);
}
/// Lumps in a pile on the ground, `across` wide.
fn pile(h: &mut Hand, across: f32, lump: f32, cols: &[Rgba]) {
    let mut n = 0;
    for (y, r, many) in [(0.0, across * 0.5 - lump * 0.6, 9), (lump * 0.85, across * 0.3, 6), (lump * 1.7, across * 0.1, 2)] {
        for i in 0..many {
            let a = TAU * i as f32 / many as f32 + y * 3.0;
            n += 1;
            rock(h, [a.cos() * r, y, a.sin() * r * 0.8], lump * 0.72, lump * 1.1, cols[n % cols.len()], n as i32);
        }
    }
    h.turned([0.0; 3], &[[across * 0.42, 0.0], [across * 0.2, lump * 1.4], [0.0, lump * 1.9]], 8, shade(cols[0], 0.8));
}
fn balls(h: &mut Hand, y: f32, reach: [f32; 2], r: f32, cols: &[Rgba]) {
    let spots = [[-0.7, 0.75], [0.0, 0.8], [0.7, 0.75], [-0.75, 0.0], [0.72, 0.0], [0.0, -0.6], [-0.35, 0.3], [0.35, 0.35], [0.0, 0.0]];
    for (i, s) in spots.iter().enumerate() { ball(h, [s[0] * reach[0], y + if i > 5 { r * 1.0 } else { 0.0 }, s[1] * reach[1]], r, cols[i % cols.len()]); }
}
/// A leaf or a petal from its foot to its tip, `wide` in the middle.
fn blade(h: &mut Hand, a: P, b: P, wide: f32, c: Rgba) {
    let m = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = (dx * dx + dy * dy).sqrt().max(1e-3);
    let side = [-dy / l * wide * 0.5, dx / l * wide * 0.5];
    let q = m(0.45);
    h.face(&[a, [q[0] - side[0], q[1] - side[1], q[2]], b], c, HERE);
    h.face(&[a, [q[0] + side[0], q[1] + side[1], q[2]], b], shade(c, 0.86), HERE);
}
fn slab(h: &mut Hand, line: &[[f32; 2]], z: [f32; 2], c: Rgba) { h.cut(line, z[0], z[1], c, shade(c, 0.86)); }
/// A square or longer board that looks to the front: middle, half its size.
fn board(h: &mut Hand, [x, y]: [f32; 2], [w, t]: [f32; 2], z: [f32; 2], c: Rgba) { slab(h, &[[x - w, y - t], [x + w, y - t], [x + w, y + t], [x - w, y + t]], z, c); }
fn plate_round(h: &mut Hand, at: P, r: f32, thick: f32, c: Rgba) { h.tube([at[0], at[1], at[2] - thick], at, r, r, 16, c, Some(c)); }
fn sack(h: &mut Hand, at: P, k: f32, c: Rgba, tie: Rgba, mark: Option<Rgba>) {
    let [x, y, z] = at;
    h.turned(at, &[[0.36 * k, 0.0], [0.46 * k, 0.2 * k], [0.44 * k, 0.6 * k], [0.16 * k, 0.86 * k]], 8, c);
    h.turned(at, &[[0.17 * k, 0.86 * k], [0.17 * k, 0.94 * k]], 8, tie);
    h.turned([x, y + 0.94 * k, z], &[[0.14 * k, 0.0], [0.27 * k, 0.2 * k]], 8, shade(c, 1.05));
    h.disc([x, y + 1.13 * k, z], 0.25 * k, 8, UP, shade(c, 0.8));
    if let Some(m) = mark { h.face(&[[x - 0.2 * k, y + 0.22 * k, z + 0.47 * k], [x + 0.2 * k, y + 0.22 * k, z + 0.47 * k], [x + 0.2 * k, y + 0.54 * k, z + 0.47 * k], [x - 0.2 * k, y + 0.54 * k, z + 0.47 * k]], m, HERE); }
}
fn sheaf(h: &mut Hand, stalk: Rgba, ear: Rgba, tie: Rgba, how: u8) {
    h.turned([0.0; 3], &[[0.42, 0.0], [0.17, 0.62], [0.3, 1.0], [0.4, 1.1]], 9, stalk);
    h.turned([0.0, 0.56, 0.0], &[[0.2, 0.0], [0.2, 0.14]], 9, tie);
    for i in 0..13 {
        let (a, r) = if i < 9 { (TAU * i as f32 / 9.0, 0.36) } else { (TAU * i as f32 / 4.0, 0.14) };
        let (x, z) = (a.cos() * r, a.sin() * r);
        let lean = if how == 2 { 0.5 } else { 0.22 };
        let foot = [x, 1.06, z];
        let tip = [x * (1.0 + lean), if how == 2 { 1.3 } else { 1.5 }, z * (1.0 + lean)];
        h.tube(foot, tip, 0.075, 0.03, 5, shade(ear, 0.9 + 0.2 * h.luck(i)), None);
        if how == 1 { h.bar(tip, [tip[0] * 1.25, tip[1] + 0.26, tip[2] * 1.25], 0.025, shade(ear, 1.1)); }
    }
}
fn flame(h: &mut Hand, [x, y, z]: P, k: f32) {
    h.turned([x, y, z], &[[0.1 * k, 0.0], [0.3 * k, 0.28 * k], [0.2 * k, 0.62 * k], [0.0, 1.0 * k]], 7, glow(ink("#ee7f2b")));
    h.turned([x, y, z + 0.14 * k], &[[0.05 * k, 0.0], [0.17 * k, 0.2 * k], [0.1 * k, 0.44 * k], [0.0, 0.66 * k]], 6, glow(ink("#ffd35a")));
}
fn bottle(h: &mut Hand, at: P, k: f32, glass: Rgba, label: Option<Rgba>, cork: Rgba) {
    h.turned(at, &[[0.2 * k, 0.0], [0.23 * k, 0.05 * k], [0.23 * k, 0.72 * k], [0.08 * k, 0.98 * k], [0.08 * k, 1.26 * k]], 10, glass);
    if let Some(l) = label { h.turned(at, &[[0.245 * k, 0.2 * k], [0.245 * k, 0.58 * k]], 10, l); }
    h.drum([at[0], at[1] + 1.24 * k, at[2]], 0.1 * k, 0.1 * k, 0.12 * k, 8, cork, Some(cork));
}
fn gear(h: &mut Hand, at: [f32; 2], r: f32, teeth: usize, z: [f32; 2], c: Rgba, hole: Rgba) {
    for i in 0..teeth {
        let a = TAU * i as f32 / teeth as f32;
        arc(h, at, [r * 0.8, r * 1.02], [a, a + TAU / teeth as f32 * 0.52], z, c);
    }
    hoop(h, at, [r * 0.26, r * 0.84], z, c);
    h.disc([at[0], at[1], z[0] + 0.01], r * 0.3, 10, HERE, hole);
}
/// The screen of anything that has one.
fn screen(h: &mut Hand, at: [f32; 2], half: [f32; 2], z: f32, c: Rgba) {
    let [x, y] = at;
    h.shaded([[x - half[0], y - half[1], z], [x + half[0], y - half[1], z], [x + half[0], y + half[1], z], [x - half[0], y + half[1], z]], [shade(c, 0.8), shade(c, 0.9), shade(c, 1.35), shade(c, 1.15)], HERE);
}
fn oblong(h: &mut Hand, x: [f32; 2], y: [f32; 2], z: f32, c: Rgba) { h.face(&[[x[0], y[0], z], [x[1], y[0], z], [x[1], y[1], z], [x[0], y[1], z]], c, HERE); }
fn ingot(h: &mut Hand, [x, y, z]: P, [w, d, t]: P, c: Rgba) {
    let (a, b) = ([w * 0.5, d * 0.5], [w * 0.36, d * 0.42]);
    let ring = |r: [f32; 2], y: f32| [[x - r[0], y, z + r[1]], [x + r[0], y, z + r[1]], [x + r[0], y, z - r[1]], [x - r[0], y, z - r[1]]];
    let (lo, hi) = (ring(a, y), ring(b, y + t));
    for (i, n) in [[0.0, 0.3, 1.0], [1.0, 0.3, 0.0], [0.0, 0.3, -1.0], [-1.0, 0.3, 0.0]].into_iter().enumerate() {
        let j = (i + 1) % 4;
        h.face(&[lo[i], lo[j], hi[j], hi[i]], shade(c, [0.92, 0.84, 0.8, 0.96][i]), n);
    }
    h.face(&hi, shade(c, 1.12), UP);
}
/// Pins on the ground round a chip, and the chip on them.
fn chip(h: &mut Hand, half: f32, body: Rgba, top: Rgba, pins: Rgba) {
    for i in 0..6 {
        let t = -half * 0.8 + half * 1.6 * i as f32 / 5.0;
        h.block([t, 0.0, 0.0], [half * 0.15, half * 2.5, 0.1], pins);
        h.block([0.0, 0.0, t], [half * 2.5, half * 0.15, 0.1], pins);
    }
    h.soft([0.0, 0.06, 0.0], [half * 2.0, half * 2.0, 0.26], 0.05, body);
    h.block([0.0, 0.32, 0.0], [half * 1.15, half * 1.15, 0.05], top);
}
fn legs(h: &mut Hand, half: [f32; 2], high: f32, thick: f32, c: Rgba) {
    for (x, z) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] { h.block([x * half[0], 0.0, z * half[1]], [thick, thick, high], c); }
}
fn person(h: &mut Hand, x: f32, k: f32, coat: Rgba, hair: Rgba, z: f32) {
    h.turned([x, 0.0, z], &[[0.34 * k, 0.0], [0.36 * k, 0.3 * k], [0.28 * k, 0.56 * k], [0.1 * k, 0.7 * k]], 9, coat);
    ball(h, [x, 0.9 * k, z], 0.23 * k, ink("#e8b68c"));
    h.turned([x, 0.92 * k, z - 0.02 * k], &[[0.25 * k, 0.0], [0.24 * k, 0.12 * k], [0.12 * k, 0.24 * k], [0.0, 0.26 * k]], 9, hair);
}

// ---------------------------------------------------------------- one of each

/// Whatever is asked for by name. None for a name nobody knows.
pub(crate) fn make(what: &str, given: &[Rgba], turn: u8) -> Option<Mesh> {
    let mut hand = Hand::new(turn, Detail::Near);
    let c = Cols(given);
    let h = &mut hand;
    match what {
        // ---- what things come in
        "sack" => sack(h, [0.0; 3], 1.0, c.or(0, "#d9c39a"), c.or(1, DARK), c.0.get(2).copied()),
        "sacks" => {
            sack(h, [-0.42, 0.0, 0.0], 0.92, c.or(0, "#d9c39a"), c.or(1, DARK), c.0.get(2).copied());
            sack(h, [0.42, 0.0, 0.1], 0.82, shade(c.or(0, "#d9c39a"), 0.93), c.or(1, DARK), c.0.get(2).copied());
        }
        "open_sack" => {
            let cloth = c.or(1, "#d9c39a");
            h.turned([0.0; 3], &[[0.38, 0.0], [0.48, 0.2], [0.46, 0.66], [0.54, 0.76], [0.52, 0.84], [0.42, 0.8]], 9, cloth);
            let corn = c.or(0, STRAW);
            h.turned([0.0, 0.76, 0.0], &[[0.46, 0.0], [0.3, 0.2], [0.0, 0.3]], 9, corn);
            for i in 0..8 { let a = i as f32 * 2.4; ball(h, [a.cos() * 0.27, 0.94 - 0.05 * (i % 3) as f32, a.sin() * 0.27], 0.075, c.or(2, STRAW)); }
        }
        "barrel" => {
            let wood = c.or(0, OAK);
            h.turned([0.0; 3], &[[0.36, 0.0], [0.46, 0.3], [0.48, 0.55], [0.46, 0.8], [0.36, 1.1]], 12, wood);
            for y in [0.16, 0.34, 0.72, 0.9] { let r = 0.415 + 0.06 * (1.0 - ((y - 0.53f32).abs() / 0.4)); h.turned([0.0, y, 0.0], &[[r, 0.0], [r, 0.07]], 12, c.or(1, IRON)); }
            h.disc([0.0, 1.05, 0.0], 0.35, 12, UP, c.or(2, "#8a6238"));
        }
        "drum" => {
            h.drum([0.0; 3], 0.4, 0.4, 1.12, 14, c.or(0, BLUE), Some(shade(c.or(0, BLUE), 1.15)));
            for y in [0.0, 0.36, 0.72, 1.07] { h.turned([0.0, y, 0.0], &[[0.43, 0.0], [0.43, 0.06]], 14, shade(c.or(0, BLUE), 0.8)); }
            h.turned([0.0, 0.45, 0.0], &[[0.415, 0.0], [0.415, 0.24]], 14, c.or(1, CREAM));
            h.drum([0.16, 1.12, 0.12], 0.08, 0.08, 0.05, 8, c.or(2, IRON), Some(c.or(2, IRON)));
        }
        "carboy" => {
            h.turned([0.0; 3], &[[0.36, 0.0], [0.46, 0.44], [0.5, 0.48]], 12, c.or(1, "#b98f56"));
            for y in [0.12, 0.27] { h.turned([0.0, y, 0.0], &[[0.41 + y * 0.2, 0.0], [0.42 + y * 0.2, 0.06]], 12, shade(c.or(1, "#b98f56"), 0.75)); }
            h.turned([0.0; 3], &[[0.44, 0.46], [0.46, 0.62], [0.36, 0.88], [0.12, 1.04], [0.12, 1.24]], 12, c.or(0, GLASS));
            h.drum([0.0, 1.22, 0.0], 0.14, 0.14, 0.12, 8, c.or(2, "#8a5a34"), Some(c.or(2, "#8a5a34")));
        }
        "bottle" => bottle(h, [0.0; 3], 1.0, c.or(0, "#5d7f4a"), Some(c.or(1, PAPER)), c.or(2, "#8a5a34")),
        "bottles" => {
            bottle(h, [-0.42, 0.0, 0.0], 0.95, c.or(0, "#5d7f4a"), None, c.or(0, "#5d7f4a"));
            bottle(h, [0.0, 0.0, 0.2], 0.8, c.or(1, "#9c6a34"), None, c.or(1, "#9c6a34"));
            bottle(h, [0.4, 0.0, 0.0], 1.05, c.or(2, GLASS), None, c.or(2, GLASS));
        }
        "vials" => for (i, x) in [-0.4f32, 0.0, 0.4].into_iter().enumerate() {
            h.drum([x, 0.0, 0.0], 0.17, 0.17, 0.6, 9, c.or(0, GLASS), None);
            h.turned([x, 0.12, 0.0], &[[0.18, 0.0], [0.18, 0.28]], 9, if i == 1 { c.or(1, RED) } else { c.or(3, PAPER) });
            h.drum([x, 0.6, 0.0], 0.13, 0.13, 0.14, 9, c.or(2, STEEL), Some(c.or(2, STEEL)));
        },
        "gas" => for (x, k) in [(-0.27, 1.0f32), (0.27, 0.88)] {
            h.drum([x, 0.0, 0.0], 0.23, 0.23, 1.15 * k, 11, c.or(0, IRON), None);
            h.dome([x, 1.15 * k, 0.0], 0.23, 0.2, 11, c.or(1, BLUE));
            h.turned([x, 0.9 * k, 0.0], &[[0.236, 0.0], [0.236, 0.25 * k]], 11, c.or(1, BLUE));
            h.drum([x, 1.32 * k, 0.0], 0.07, 0.07, 0.18, 7, c.or(2, BRASS), Some(c.or(2, BRASS)));
        },
        "pot" => {
            h.turned([0.0; 3], &[[0.42, 0.0], [0.44, 0.66]], 12, c.or(1, STEEL));
            h.turned([0.0, 0.12, 0.0], &[[0.45, 0.0], [0.455, 0.36]], 12, c.or(0, RED));
            h.turned([0.0, 0.64, 0.0], &[[0.47, 0.0], [0.47, 0.07], [0.4, 0.07]], 12, c.or(1, STEEL));
            h.disc([0.0, 0.66, 0.0], 0.41, 12, UP, c.or(0, RED));
            h.bar([0.1, 0.62, 0.0], [0.55, 1.2, -0.1], 0.09, ink(OAK));
            h.bar([0.02, 0.5, 0.0], [0.16, 0.72, 0.0], 0.18, c.or(0, RED));
        }
        "tin" => {
            h.drum([0.0; 3], 0.42, 0.42, 0.86, 14, c.or(1, STEEL), Some(shade(c.or(1, STEEL), 1.12)));
            h.turned([0.0, 0.1, 0.0], &[[0.435, 0.0], [0.435, 0.64]], 14, c.or(0, RED));
            h.turned([0.0, 0.34, 0.0], &[[0.445, 0.0], [0.445, 0.2]], 14, c.or(2, CREAM));
        }
        "box" => {
            h.block([0.0; 3], [0.82, 0.42, 1.05], c.or(0, RED));
            oblong(h, [-0.32, 0.32], [0.38, 0.8], 0.222, c.or(1, CREAM));
            h.disc([0.0, 0.59, 0.235], 0.15, 10, HERE, c.or(2, BLUE));
        }
        "carton" => {
            let b = c.or(0, "#c39a62");
            h.block([0.0; 3], [1.0, 0.8, 0.66], b);
            for (s, x) in [(-1.0f32, -0.5), (1.0, 0.5)] { h.sheet(&[[x, 0.66, 0.4], [x, 0.66, -0.4], [x + s * 0.3, 0.86, -0.4], [x + s * 0.3, 0.86, 0.4]], shade(b, 1.1), UP); }
            h.face(&[[-0.46, 0.67, 0.36], [0.46, 0.67, 0.36], [0.46, 0.67, -0.36], [-0.46, 0.67, -0.36]], shade(b, 0.55), UP);
            oblong(h, [-0.1, 0.1], [0.0, 0.66], 0.41, c.or(1, "#a67d49"));
        }
        "crate" => {
            let w = c.or(0, OAK);
            h.block([0.0; 3], [1.1, 0.8, 0.5], shade(w, 0.62));
            for y in [0.02, 0.2, 0.38] { h.capped([0.0, y, 0.0], [1.16, 0.86, 0.13], w, shade(w, 0.7)); }
            balls(h, 0.5, [0.46, 0.32], 0.19, &[c.or(1, RED), c.or(2, GREEN)]);
        }
        "basket" => {
            let w = c.or(0, "#b98f56");
            h.turned([0.0; 3], &[[0.44, 0.0], [0.58, 0.46], [0.62, 0.5], [0.52, 0.5]], 12, w);
            h.turned([0.0, 0.2, 0.0], &[[0.51, 0.0], [0.53, 0.08]], 12, shade(w, 0.7));
            balls(h, 0.5, [0.44, 0.4], 0.17, &[c.or(1, "#efe0c0"), c.or(2, "#e2c79a")]);
        }
        "bale" => {
            h.soft([0.0; 3], [1.15, 0.75, 0.75], 0.12, c.or(0, WHITE));
            for x in [-0.32, 0.0, 0.32] { h.soft([x, 0.0, 0.0], [0.07, 0.79, 0.77], 0.12, c.or(1, "#7a5a3a")); }
        }
        "round_bale" => {
            h.tube([0.0, 0.52, -0.45], [0.0, 0.52, 0.45], 0.52, 0.52, 14, c.or(0, STRAW), Some(shade(c.or(0, STRAW), 0.86)));
            hoop(h, [0.0, 0.52], [0.3, 0.36], [0.44, 0.47], shade(c.or(0, STRAW), 0.66));
            hoop(h, [0.0, 0.52], [0.1, 0.16], [0.44, 0.47], shade(c.or(0, STRAW), 0.66));
        }
        // ---- loose
        "heap" => pile(h, 1.35, 0.32, &[c.or(0, "#2f2d30"), c.or(1, "#47444a"), c.or(2, "#3a373c")]),
        "powder" => {
            h.turned([0.0; 3], &[[0.72, 0.0], [0.5, 0.26], [0.2, 0.62], [0.0, 0.76]], 12, c.or(0, WHITE));
            h.turned([0.3, 0.0, 0.34], &[[0.36, 0.0], [0.2, 0.22], [0.0, 0.34]], 9, c.or(1, CREAM));
        }
        "ore_cubes" | "ore_needles" | "ore_plates" | "ore_round" | "ore_veins" | "ore_grains" => {
            let (base, gem) = (c.or(0, "#7b746b"), c.or(1, GOLD));
            rock(h, [0.0; 3], 0.62, 0.72, base, 3);
            rock(h, [0.5, 0.0, 0.26], 0.3, 0.32, shade(base, 0.92), 8);
            match what {
                "ore_cubes" => for (p, s) in [([-0.12, 0.66, 0.05], 0.36), ([0.2, 0.62, 0.22], 0.26), ([-0.34, 0.34, 0.42], 0.27), ([0.12, 0.2, 0.55], 0.2)] { h.within(p, 0.5, |h| h.block([0.0; 3], [s, s, s], gem)); },
                "ore_needles" => for i in 0..9 { let a = i as f32 * 2.4; let r = 0.18 + 0.1 * (i % 3) as f32; h.tube([a.cos() * r * 0.4, 0.45, a.sin() * r * 0.4 + 0.1], [a.cos() * r * 1.9, 1.0 + 0.16 * (i % 2) as f32, a.sin() * r * 1.5 + 0.15], 0.09, 0.02, 5, shade(gem, 0.85 + 0.05 * (i % 5) as f32), None); },
                "ore_plates" => for i in 0..5 { let x = -0.34 + 0.17 * i as f32; h.within([x, 0.42, 0.18 + 0.05 * (i % 2) as f32], -0.4 + 0.2 * i as f32, |h| slab(h, &[[-0.2, 0.0], [0.2, 0.0], [0.26, 0.3], [0.0, 0.5], [-0.26, 0.3]], [-0.04, 0.05], shade(gem, 0.86 + 0.07 * (i % 3) as f32))); },
                "ore_round" => for (i, p) in [[-0.22, 0.62, 0.1], [0.12, 0.7, 0.05], [0.0, 0.5, 0.36], [0.34, 0.48, 0.24], [-0.4, 0.4, 0.32], [-0.16, 0.26, 0.52], [0.24, 0.24, 0.52]].into_iter().enumerate() { ball(h, p, 0.2 + 0.03 * (i % 2) as f32, shade(gem, 0.9 + 0.08 * (i % 3) as f32)); },
                "ore_veins" => for (a, b, w) in [([-0.5, 0.14, 0.52], [0.1, 0.78, 0.36], 0.13), ([-0.1, 0.1, 0.66], [0.46, 0.62, 0.36], 0.12), ([-0.24, 0.78, 0.1], [0.32, 0.74, -0.1], 0.13)] { h.bar(a, b, w, gem); },
                _ => for i in 0..16 { let a = i as f32 * 2.4; let r = 0.1 + 0.032 * i as f32; let y = 0.74 - 0.034 * i as f32; ball(h, [a.cos() * r, y, a.sin() * r + 0.12], 0.075, shade(gem, 0.9 + 0.1 * (i % 3) as f32)); },
            }
        }
        // ---- metal
        "ingots" => {
            let m = c.or(0, STEEL);
            for x in [-0.32, 0.32] { ingot(h, [x, 0.0, 0.0], [0.6, 1.1, 0.34], shade(m, 0.96)); }
            ingot(h, [0.0, 0.34, 0.0], [0.6, 1.1, 0.34], c.or(1, STEEL));
        }
        "ingot" => ingot(h, [0.0; 3], [0.8, 1.3, 0.44], c.or(0, GOLD)),
        "pigs" => for (x, y) in [(-0.4, 0.0), (0.0, 0.0), (0.4, 0.0), (-0.2, 0.26), (0.2, 0.26)] {
            h.tube([x, y + 0.14, -0.6], [x, y + 0.14, 0.6], 0.19, 0.19, 6, c.or(0, IRON), Some(c.or(1, "#83878c")));
        },
        "bars" => {
            for (x, y) in [(-0.34, 0.0), (0.0, 0.0), (0.34, 0.0), (-0.17, 0.29), (0.17, 0.29), (0.0, 0.58)] { h.tube([x, y + 0.17, -0.75], [x, y + 0.17, 0.75], 0.16, 0.16, 8, c.or(0, IRON), Some(c.or(1, STEEL))); }
        }
        "pellets" => { for i in 0..12 { let a = i as f32 * 2.4; let r = 0.14 * (i as f32).sqrt(); egg(h, [a.cos() * r, 0.1 + 0.26 * (1.0 - r * 1.6).max(0.0), a.sin() * r], 0.17, 0.12, shade(c.or(i as usize % 2, STEEL), 0.9 + 0.1 * (i % 3) as f32)); } }
        "cathodes" => for i in 0..4 {
            let z = -0.42 + 0.28 * i as f32;
            board(h, [0.0, 0.52], [0.5, 0.5], [z, z + 0.09], c.or(0, "#c8713f"));
            board(h, [0.0, 1.07], [0.64, 0.06], [z, z + 0.09], c.or(1, IRON));
        },
        "coil" => {
            h.tube([-0.42, 0.55, 0.0], [0.42, 0.55, 0.0], 0.55, 0.55, 16, c.or(0, STEEL), Some(shade(c.or(0, STEEL), 0.85)));
            for r in [0.42, 0.24] { h.disc([0.43, 0.55, 0.0], r, 16, [1.0, 0.0, 0.0], if r > 0.3 { shade(c.or(0, STEEL), 1.05) } else { ink(DARK) }); }
        }
        "spool" => {
            for y in [0.0, 0.86] { h.drum([0.0, y, 0.0], 0.55, 0.55, 0.12, 14, c.or(1, OAK), Some(shade(c.or(1, OAK), 1.1))); }
            for i in 0..6 { h.turned([0.0, 0.12 + 0.123 * i as f32, 0.0], &[[0.4, 0.0], [0.45, 0.06], [0.4, 0.123]], 14, shade(c.or(0, "#c8713f"), if i % 2 == 0 { 1.0 } else { 0.9 })); }
            h.disc([0.0, 0.99, 0.0], 0.12, 10, UP, ink(DARK));
        }
        "rope" => {
            for i in 0..4 { let y = 0.19 * i as f32; h.turned([0.0, y, 0.0], &[[0.5, 0.0], [0.6, 0.1], [0.5, 0.2], [0.32, 0.2]], 14, shade(c.or(0, "#c9a469"), if i % 2 == 0 { 1.0 } else { 0.86 })); }
            h.disc([0.0, 0.5, 0.0], 0.34, 12, UP, ink(DARK));
            h.tube([0.55, 0.06, 0.2], [0.95, 0.05, 0.55], 0.09, 0.09, 7, c.or(0, "#c9a469"), Some(c.or(1, "#a98549")));
        }
        "beams" => for (x, y) in [(-0.36, 0.0), (0.36, 0.0), (0.0, 0.62)] {
            let m = c.or(0, "#8d4a35");
            for (yy, w, t) in [(0.0, 0.62, 0.1), (0.1, 0.12, 0.4), (0.5, 0.62, 0.1)] { h.block([x, y + yy, 0.0], [w, 1.4, t], if t > 0.2 { shade(m, 0.8) } else { m }); }
        },
        "rails" => for x in [-0.34, 0.34] {
            let m = c.or(0, IRON);
            h.block([x, 0.0, 0.0], [0.5, 1.6, 0.1], shade(m, 0.9));
            h.block([x, 0.1, 0.0], [0.14, 1.6, 0.34], shade(m, 0.75));
            h.capped([x, 0.44, 0.0], [0.28, 1.6, 0.18], m, c.or(1, STEEL));
        },
        "pipes" => for (x, y) in [(-0.36, 0.0), (0.36, 0.0), (0.0, 0.6)] {
            h.tube([x, y + 0.34, -0.65], [x, y + 0.34, 0.65], 0.34, 0.34, 11, c.or(0, IRON), Some(c.or(1, STEEL)));
            h.disc([x, y + 0.34, 0.66], 0.22, 11, HERE, ink(DARK));
        },
        "plates" => for i in 0..5 { let s = 0.05 * (i % 2) as f32; h.capped([s, 0.13 * i as f32, -s], [1.3, 0.95, 0.09], shade(c.or(0, STEEL), 0.9), c.or(1, "#c5ccd2")); },
        "nails" => {
            h.tube([-0.5, 0.0, 0.2], [0.18, 1.1, 0.0], 0.03, 0.09, 7, c.or(0, STEEL), None);
            h.tube([0.16, 1.07, 0.0], [0.22, 1.17, 0.0], 0.24, 0.24, 9, c.or(0, STEEL), Some(shade(c.or(0, STEEL), 1.15)));
            h.tube([0.5, 0.0, 0.1], [-0.1, 1.0, -0.25], 0.04, 0.13, 7, c.or(1, BRASS), None);
            h.tube([-0.1, 1.0, -0.25], [-0.16, 1.1, -0.27], 0.24, 0.2, 9, c.or(1, BRASS), Some(shade(c.or(1, BRASS), 1.2)));
        }
        "horseshoe" => {
            arc(h, [0.0, 0.66], [0.36, 0.62], [-1.05, PI + 1.05], [-0.08, 0.08], c.or(0, STEEL));
            for a in [-0.6f32, 0.0, 0.6, PI - 0.6, PI, PI + 0.6] { h.disc([0.49 * a.cos(), 0.66 + 0.49 * a.sin(), 0.09], 0.05, 8, HERE, ink(DARK)); }
        }
        "magnet" => {
            let (z, m) = ([-0.16, 0.16], c.or(0, RED));
            arc(h, [0.0, 0.7], [0.26, 0.56], [0.0, PI], z, m);
            for x in [-0.41, 0.41] { board(h, [x, 0.5], [0.15, 0.21], z, m); board(h, [x, 0.17], [0.15, 0.15], z, c.or(1, STEEL)); }
        }
        "scrap" => {
            h.turned([0.0; 3], &[[0.7, 0.0], [0.4, 0.32], [0.0, 0.5]], 8, shade(c.or(0, IRON), 0.7));
            gear(h, [-0.22, 0.52], 0.36, 8, [0.18, 0.3], c.or(0, IRON), ink(DARK));
            h.bar([-0.1, 0.1, 0.4], [0.7, 0.72, 0.1], 0.14, c.or(1, "#a0603c"));
            h.tube([0.1, 0.18, 0.5], [0.62, 0.2, 0.36], 0.16, 0.16, 8, c.or(2, STEEL), Some(ink(DARK)));
            h.sheet(&[[-0.7, 0.05, 0.3], [-0.3, 0.1, 0.62], [-0.2, 0.3, 0.55], [-0.62, 0.34, 0.25]], c.or(1, "#a0603c"), HERE);
        }
        // ---- wood, paper, stone
        "logs" => for (x, y) in [(-0.4, 0.0), (0.4, 0.0), (0.0, 0.68)] {
            h.tube([x, y + 0.38, -0.7], [x, y + 0.38, 0.7], 0.39, 0.37, 9, c.or(0, "#7a5638"), Some(c.or(1, "#dcb27a")));
            hoop(h, [x, y + 0.38], [0.17, 0.23], [0.69, 0.72], shade(c.or(1, "#dcb27a"), 0.72));
        },
        "firewood" => for (i, (x, y)) in [(-0.45, 0.0), (0.0, 0.0), (0.45, 0.0), (-0.22, 0.34), (0.24, 0.34), (0.0, 0.66)].into_iter().enumerate() {
            let s = if i % 2 == 0 { 1.0 } else { 0.9 };
            slab(h, &[[x - 0.22, y], [x + 0.22, y + 0.03], [x + 0.12, y + 0.34], [x - 0.14, y + 0.36]], [-0.4, 0.4], shade(c.or(1, "#d9aa6c"), s));
            h.face(&[[x + 0.22, y + 0.03, 0.4], [x + 0.22, y + 0.03, -0.4], [x + 0.12, y + 0.345, -0.4], [x + 0.12, y + 0.345, 0.4]], c.or(0, "#7a5638"), [1.0, 0.3, 0.0]);
        },
        "boards" => for i in 0..4 {
            let y = 0.25 * i as f32;
            for x in [-0.42, 0.0, 0.42] { h.block([x, y + 0.06, 0.0], [0.38, 1.5, 0.13], shade(c.or(0, "#d9ad70"), 0.92 + 0.08 * ((i + (x * 3.0) as i32) % 2) as f32)); }
            for z in [-0.55, 0.55] { h.block([0.0, y, z], [1.24, 0.1, 0.06], c.or(1, "#9a7040")); }
        },
        "bark" => for (x, z, k) in [(-0.34, 0.0, 1.0f32), (0.1, 0.2, 0.8), (0.42, -0.1, 0.9)] {
            h.turned([x, 0.0, z], &[[0.2 * k, 0.0], [0.24 * k, 0.6 * k], [0.2 * k, 1.1 * k]], 8, c.or(0, "#7a5638"));
            h.disc([x, 1.1 * k, z], 0.2 * k, 8, UP, c.or(1, "#c98f5a"));
            h.disc([x, 1.12 * k, z], 0.1 * k, 8, UP, ink(DARK));
        },
        "roll" => {
            h.drum([0.0; 3], 0.52, 0.52, 0.95, 16, c.or(0, PAPER), Some(shade(c.or(0, PAPER), 0.92)));
            h.disc([0.0, 0.96, 0.0], 0.3, 14, UP, shade(c.or(0, PAPER), 0.82));
            h.disc([0.0, 0.97, 0.0], 0.14, 12, UP, ink(DARK));
            h.sheet(&[[0.2, 0.0, 0.5], [0.95, 0.0, 0.62], [0.95, 0.95, 0.62], [0.2, 0.95, 0.5]], c.or(1, WHITE), HERE);
        }
        "papers" => {
            for i in 0..4 { let s = 0.06 * (i % 2) as f32; h.capped([s, 0.1 * i as f32, 0.0], [1.0, 1.3, 0.09], c.or(1, "#d9cfb8"), c.or(0, PAPER)); }
            for z in [-0.4, -0.15, 0.1, 0.35] { h.block([0.05, 0.39, z], [0.7, 0.07, 0.02], c.or(2, "#7b7468")); }
        }
        "news" => {
            for (y, w) in [(0.0, 1.0), (0.13, 0.98)] { h.capped([0.0, y, 0.0], [w, 1.24, 0.12], c.or(1, "#cfc6b2"), c.or(0, PAPER)); }
            h.block([0.0, 0.25, -0.45], [0.8, 0.16, 0.02], ink(BLACK));
            h.block([-0.22, 0.25, 0.1], [0.36, 0.7, 0.02], c.or(2, "#8d8778"));
            for z in [-0.18, 0.04, 0.26] { h.block([0.22, 0.25, z], [0.36, 0.08, 0.02], ink(BLACK)); }
        }
        "books" => {
            for (i, (y, w, col)) in [(0.0, 1.2, c.or(0, RED)), (0.28, 1.08, c.or(1, BLUE)), (0.56, 1.14, c.or(2, GREEN))].into_iter().enumerate() {
                h.within([0.0, y, 0.0], 0.12 - 0.12 * i as f32, |h| {
                    h.block([0.0; 3], [w, 0.8, 0.05], col);
                    h.block([0.03, 0.05, 0.0], [w - 0.08, 0.76, 0.17], ink(PAPER));
                    h.block([0.0, 0.22, 0.0], [w, 0.8, 0.05], col);
                    h.block([-w * 0.5 + 0.03, 0.0, 0.0], [0.08, 0.82, 0.26], shade(col, 0.85));
                });
            }
        }
        "open_book" => {
            for s in [-1.0f32, 1.0] {
                h.sheet(&[[0.0, 0.16, 0.42], [s * 0.72, 0.1, 0.42], [s * 0.72, 0.62, -0.42], [0.0, 0.68, -0.42]], c.or(0, RED), UP);
                h.sheet(&[[0.0, 0.22, 0.4], [s * 0.35, 0.33, 0.4], [s * 0.35, 0.86, -0.38], [0.0, 0.76, -0.38]], c.or(1, PAPER), UP);
                h.sheet(&[[s * 0.35, 0.33, 0.4], [s * 0.66, 0.2, 0.4], [s * 0.66, 0.74, -0.38], [s * 0.35, 0.86, -0.38]], shade(c.or(1, PAPER), 0.95), UP);
                for t in [0.2, 0.42, 0.64] { h.bar([s * 0.14, 0.31 + t * 0.55, 0.4 - t * 0.8], [s * 0.54, 0.31 + t * 0.55, 0.4 - t * 0.8], 0.045, c.or(2, "#6d665c")); }
            }
        }
        "bricks" => for y in 0..3 { for x in 0..2 { for z in 0..2 {
            let off = if y % 2 == 0 { 0.0 } else { 0.0 };
            h.block([-0.33 + 0.66 * x as f32 + off, 0.29 * y as f32, -0.2 + 0.42 * z as f32], [0.61, 0.37, 0.25], shade(c.or((x + y + z) % 2, RED), 0.94 + 0.06 * ((x + 2 * y) % 3) as f32));
        } } },
        "tiles" => for i in 0..4 {
            let (y, z) = (0.17 * i as f32, 0.42 - 0.24 * i as f32);
            for x in [-0.48, 0.0, 0.48] { h.tube([x, y + 0.02, z + 0.24], [x, y + 0.22, z - 0.2], 0.25, 0.22, 8, shade(c.or(0, "#c4633a"), if (i + (x * 3.0) as i32) % 2 == 0 { 1.0 } else { 0.9 }), Some(shade(c.or(0, "#c4633a"), 0.6))); }
        },
        "slates" => for i in 0..5 { h.within([-0.3 + 0.13 * i as f32, 0.0, 0.2 - 0.13 * i as f32], -0.25, |h| slab(h, &[[-0.42, 0.0], [0.42, 0.0], [0.42, 1.0], [-0.42, 1.0]], [0.0, 0.06], shade(c.or(i as usize % 2, "#5d6775"), 0.92 + 0.05 * (i % 3) as f32))); },
        "blocks" => {
            for (p, s) in [([-0.36, 0.0, 0.0], [0.68, 0.7, 0.5]), ([0.38, 0.0, 0.05], [0.66, 0.7, 0.5]), ([0.0, 0.52, 0.0], [0.72, 0.68, 0.46])] { h.soft(p, s, 0.05, shade(c.or(0, "#c9bda2"), 0.94 + 0.08 * h.luck((p[0] * 9.0) as i32))); }
        }
        "wall_part" => {
            let w = c.or(0, "#b9b5ac");
            for (x, half) in [(-0.52, 0.18), (0.52, 0.18)] { board(h, [x, 0.6], [half, 0.6], [-0.12, 0.12], w); }
            for (y, half) in [(0.17, 0.17), (1.06, 0.14)] { board(h, [0.0, y], [0.34, half], [-0.12, 0.12], w); }
            for x in [-0.4, 0.4] { h.bar([x, 1.2, 0.0], [x, 1.36, 0.0], 0.06, ink(IRON)); }
        }
        "board_flat" => { for i in 0..3 { let x = -0.1 * i as f32; h.within([x, 0.0, -0.16 * i as f32], -0.1, |h| { board(h, [0.0, 0.62], [0.46, 0.62], [0.0, 0.1], c.or(0, "#dcdad2")); }); } oblong(h, [-0.46, -0.36], [0.0, 1.24], 0.11, c.or(1, "#8fa5b5")); }
        "wool_roll" => {
            h.tube([-0.5, 0.44, 0.0], [0.5, 0.44, 0.0], 0.44, 0.44, 12, c.or(0, "#e9c84f"), Some(shade(c.or(0, "#e9c84f"), 0.85)));
            h.sheet(&[[-0.5, 0.06, 0.2], [0.5, 0.06, 0.2], [0.5, 0.06, 1.0], [-0.5, 0.06, 1.0]], c.or(0, "#e9c84f"), UP);
            h.disc([0.51, 0.44, 0.0], 0.28, 12, [1.0, 0.0, 0.0], c.or(1, "#c39f2f"));
            h.disc([0.52, 0.44, 0.0], 0.13, 12, [1.0, 0.0, 0.0], c.or(0, "#e9c84f"));
        }
        "pane" => {
            h.block([0.0; 3], [1.3, 0.34, 0.12], c.or(1, OAK));
            for (i, z) in [-0.1f32, 0.06].into_iter().enumerate() { let g = c.or(0, GLASS); let x = 0.1 * i as f32; h.shaded([[x - 0.58, 0.1, z], [x + 0.5, 0.1, z], [x + 0.5, 1.12, z], [x - 0.58, 1.12, z]], [shade(g, 0.85), g, shade(g, 1.2), g], HERE); board(h, [x - 0.04, 1.13], [0.54, 0.02], [z - 0.05, z + 0.01], shade(g, 0.6)); }
            h.bar([-0.26, 0.3, 0.08], [0.14, 0.98, 0.08], 0.05, ink(WHITE));
            h.bar([-0.04, 0.3, 0.08], [0.28, 0.84, 0.08], 0.035, ink(WHITE));
        }
        "jug" => {
            let p = c.or(0, "#a8623a");
            h.turned([0.0; 3], &[[0.3, 0.0], [0.46, 0.3], [0.42, 0.58], [0.24, 0.84], [0.3, 1.04], [0.24, 1.04]], 12, p);
            h.turned([0.0, 0.36, 0.0], &[[0.468, 0.0], [0.45, 0.16]], 12, c.or(1, "#e2cda0"));
            h.disc([0.0, 1.0, 0.0], 0.25, 12, UP, ink(DARK));
            arc(h, [0.4, 0.66], [0.2, 0.3], [-FRAC_PI_2, FRAC_PI_2], [-0.06, 0.06], shade(p, 0.9));
        }
        "cup" => {
            h.turned([0.0; 3], &[[0.36, 0.0], [0.62, 0.08], [0.66, 0.12], [0.3, 0.1]], 14, c.or(0, WHITE));
            h.turned([0.0, 0.1, 0.0], &[[0.18, 0.0], [0.36, 0.2], [0.42, 0.52]], 14, c.or(0, WHITE));
            h.turned([0.0, 0.42, 0.0], &[[0.41, 0.0], [0.432, 0.07]], 14, c.or(1, BLUE));
            h.disc([0.0, 0.58, 0.0], 0.38, 14, UP, c.or(2, "#6d4527"));
            arc(h, [0.44, 0.38], [0.1, 0.18], [-FRAC_PI_2, FRAC_PI_2], [-0.05, 0.05], c.or(0, WHITE));
        }
        "bath" => {
            let w = c.or(0, WHITE);
            for (x, z) in [(-0.5, 0.26), (0.5, 0.26), (-0.5, -0.26), (0.5, -0.26)] { h.drum([x, 0.0, z], 0.07, 0.1, 0.16, 6, c.or(1, BRASS), None); }
            let ring = |r: [f32; 2], y: f32| -> Vec<P> { (0..12).map(|i| { let a = TAU * i as f32 / 12.0; [a.cos() * r[0], y, a.sin() * r[1]] }).collect() };
            h.skin(&[ring([0.5, 0.28], 0.12), ring([0.72, 0.42], 0.4), ring([0.78, 0.46], 0.66), ring([0.84, 0.52], 0.7)], true, |_, _| w);
            h.face(&ring([0.76, 0.44], 0.68), c.or(2, "#9fd0dc"), UP);
            h.tube([-0.8, 0.66, 0.0], [-0.8, 1.0, 0.0], 0.05, 0.05, 6, c.or(1, BRASS), None);
            h.tube([-0.8, 1.0, 0.0], [-0.55, 0.96, 0.0], 0.05, 0.05, 6, c.or(1, BRASS), None);
        }
        // ---- to eat and to drink
        "sheaf" => sheaf(h, c.or(0, STRAW), c.or(1, "#e8c55f"), c.or(2, "#9a6b34"), 0),
        "sheaf_bearded" => sheaf(h, c.or(0, STRAW), c.or(1, "#e8c55f"), c.or(2, "#9a6b34"), 1),
        "sheaf_drooping" => sheaf(h, c.or(0, STRAW), c.or(1, "#e8c55f"), c.or(2, "#9a6b34"), 2),
        "fibres" => {
            h.turned([0.0; 3], &[[0.36, 0.0], [0.15, 0.5], [0.34, 1.1], [0.2, 1.3]], 9, c.or(0, "#d8c9a0"));
            h.turned([0.0, 0.44, 0.0], &[[0.18, 0.0], [0.18, 0.14]], 9, c.or(1, "#8a6a40"));
            for i in 0..7 { let a = i as f32 * 0.9; h.tube([a.cos() * 0.26, 1.0, a.sin() * 0.26], [a.cos() * 0.5, 1.35, a.sin() * 0.5], 0.06, 0.02, 5, shade(c.or(0, "#d8c9a0"), 1.05), None); }
        }
        "cob" => {
            let corn = c.or(0, "#f0c02e");
            for y in 0..8 { let r = [0.24, 0.29, 0.3, 0.3, 0.28, 0.25, 0.2, 0.12][y]; h.turned([0.0, 0.2 + 0.14 * y as f32, 0.0], &[[r * 0.86, 0.0], [r, 0.07], [r * 0.86, 0.14]], 9, shade(corn, if y % 2 == 0 { 1.0 } else { 0.92 })); }
            for (x, b) in [(-0.6, 0.98f32), (0.6, 0.86), (0.1, 0.6)] { blade(h, [0.0, 0.0, 0.3], [x, b, 0.34], 0.4, c.or(1, GREEN)); }
        }
        "canes" => for i in 0..5 {
            let x = -0.42 + 0.21 * i as f32; let t = 1.2 + 0.1 * (i % 2) as f32;
            for k in 0..3 { h.tube([x, t * k as f32 / 3.0, 0.0], [x, t * (k + 1) as f32 / 3.0 - 0.03, 0.0], 0.095, 0.095, 7, shade(c.or(0, "#a9b95a"), if k % 2 == 0 { 1.0 } else { 0.88 }), Some(c.or(2, CREAM))); }
            blade(h, [x, t, 0.0], [x + if i % 2 == 0 { -0.3 } else { 0.32 }, t + 0.3, 0.0], 0.13, c.or(1, GREEN));
        },
        "root" => {
            h.turned([0.0; 3], &[[0.0, 0.0], [0.1, 0.2], [0.4, 0.62], [0.42, 0.82], [0.2, 1.02]], 11, c.or(0, "#c9a3b5"));
            h.turned([0.0; 3], &[[0.0, 0.0], [0.105, 0.2], [0.33, 0.52]], 11, c.or(2, CREAM));
            for i in 0..6 { let a = i as f32 * 1.05; blade(h, [0.0, 0.98, 0.0], [a.cos() * 0.5, 1.5 + 0.1 * a.sin(), a.sin() * 0.3], 0.26, c.or(1, GREEN)); }
        }
        "tubers" => for (i, (p, r)) in [([-0.42, 0.24, 0.1], 0.32), ([0.3, 0.26, 0.0], 0.36), ([-0.04, 0.22, 0.42], 0.3), ([-0.08, 0.62, 0.05], 0.31)].into_iter().enumerate() {
            egg(h, p, r, r * 0.76, shade(c.or(0, "#c79a5f"), 0.93 + 0.05 * (i % 3) as f32));
            ball(h, [p[0] + r * 0.3, p[1] + r * 0.3, p[2] + r * 0.7], 0.045, c.or(1, "#8a6236"));
        },
        "greens" => {
            for (x, z, k) in [(-0.34, 0.0, 1.0f32), (0.36, 0.1, 0.86)] {
                ball(h, [x, 0.36 * k, z], 0.36 * k, c.or(0, "#7fae4e"));
                for i in 0..6 { let a = TAU * i as f32 / 6.0; h.sheet(&[[x + a.cos() * 0.16 * k, 0.0, z + a.sin() * 0.16 * k], [x + (a - 0.5).cos() * 0.52 * k, 0.2 * k, z + (a - 0.5).sin() * 0.52 * k], [x + (a + 0.5).cos() * 0.52 * k, 0.2 * k, z + (a + 0.5).sin() * 0.52 * k]], shade(c.or(0, "#7fae4e"), 0.72), [a.cos(), 0.6, a.sin()]); }
            }
            h.tube([-0.42, 0.13, 0.56], [0.32, 0.15, 0.6], 0.03, 0.15, 9, c.or(1, "#e8792a"), Some(c.or(1, "#e8792a")));
            for y in [0.1, 0.24, 0.4] { blade(h, [0.3, 0.15, 0.6], [0.82, y, 0.6], 0.14, c.or(2, GREEN)); }
        }
        "apple" => {
            h.turned([0.0; 3], &[[0.2, 0.02], [0.44, 0.2], [0.5, 0.5], [0.36, 0.8], [0.12, 0.82], [0.0, 0.72]], 12, c.or(0, RED));
            h.bar([0.0, 0.72, 0.0], [0.08, 1.06, 0.0], 0.07, ink(DARK));
            blade(h, [0.06, 0.92, 0.05], [0.5, 1.16, 0.05], 0.24, c.or(1, GREEN));
        }
        "grapes" => {
            for (y, n) in [(0.95, 4), (0.75, 4), (0.55, 3), (0.35, 2), (0.15, 1)] { for i in 0..n { ball(h, [(i as f32 - (n - 1) as f32 * 0.5) * 0.26, y, 0.05 * (i % 2) as f32], 0.16, shade(c.or(0, "#7b3f6e"), 0.9 + 0.12 * ((i + n) % 3) as f32)); } }
            blade(h, [0.0, 1.1, 0.1], [0.5, 1.3, 0.1], 0.4, c.or(1, GREEN)); h.bar([0.0, 1.05, 0.0], [-0.1, 1.42, 0.0], 0.07, ink(DARK));
        }
        "leaves" => {
            for (b, k) in [([-0.62, 1.0, 0.0], 1.0), ([0.6, 0.94, 0.05], 0.92), ([0.0, 1.3, 0.1], 1.08f32)] { blade(h, [0.0, 0.0, 0.1], b, 0.46, shade(c.or(0, GREEN), k)); h.bar([0.0, 0.0, 0.12], [b[0] * 0.9, b[1] * 0.9, b[2] + 0.03], 0.035, c.or(1, "#cfdc9a")); }
        }
        "bush" => {
            h.bar([0.0, 0.0, 0.0], [0.0, 0.5, 0.0], 0.12, ink("#6d4a2e"));
            for (p, r) in [([-0.36, 0.62, 0.0], 0.34), ([0.36, 0.6, 0.0], 0.32), ([0.0, 0.92, 0.0], 0.38), ([0.0, 0.55, 0.26], 0.32)] { ball(h, p, r, c.or(0, GREEN)); }
            for i in 0..8 { let a = i as f32 * 2.4; ball(h, [a.cos() * 0.42, 0.72 + 0.28 * (a * 1.7).sin(), 0.42 + 0.06 * a.sin()], 0.1, c.or(1, RED)); }
        }
        "flower" => {
            h.bar([0.0; 3], [0.0, 0.85, 0.0], 0.08, c.or(2, GREEN));
            blade(h, [0.0, 0.2, 0.03], [0.5, 0.56, 0.05], 0.26, c.or(2, GREEN)); blade(h, [0.0, 0.1, 0.03], [-0.46, 0.5, 0.05], 0.26, c.or(2, GREEN));
            for i in 0..9 { let a = TAU * i as f32 / 9.0; blade(h, [0.0, 1.0, 0.04], [a.cos() * 0.48, 1.0 + a.sin() * 0.48, 0.04], 0.3, c.or(0, "#f0c02e")); }
            plate_round(h, [0.0, 1.0, 0.14], 0.2, 0.1, c.or(1, "#6d4527"));
        }
        "clover" => {
            h.bar([0.0; 3], [0.0, 0.7, 0.0], 0.07, c.or(0, GREEN));
            for a in [FRAC_PI_2, FRAC_PI_2 + 2.1, FRAC_PI_2 - 2.1] { egg(h, [a.cos() * 0.3, 0.76 + a.sin() * 0.3, 0.0], 0.28, 0.28, c.or(0, GREEN)); }
            ball(h, [0.42, 0.98, 0.1], 0.17, c.or(1, "#d58cb0"));
        }
        "loaf" => {
            let b = c.or(0, "#c88743");
            h.skin(&[-0.72f32, -0.6, -0.2, 0.2, 0.6, 0.72].map(|x| { let k = 1.0 - (x / 0.86).powi(4); (0..9).map(|i| { let a = PI * i as f32 / 8.0; [x, a.sin() * 0.52 * k, a.cos() * 0.4 * k] }).collect::<Vec<P>>() }), false, |_, _| b);
            for x in [-0.36, 0.0, 0.36] { h.bar([x - 0.12, 0.47, 0.22], [x + 0.12, 0.5, -0.16], 0.1, c.or(1, "#efd19a")); }
        }
        "cheese" => {
            let y = c.or(0, "#efc04a");
            for i in 0..11 { let (a, b) = (0.75 + 0.5 * i as f32, 0.75 + 0.5 * (i + 1) as f32); let on = |a: f32, y: f32| [a.cos() * 0.68, y, a.sin() * 0.68]; h.face(&[on(a, 0.0), on(b, 0.0), on(b, 0.46), on(a, 0.46)], c.or(1, "#c98a2e"), [(a + 0.25).cos(), 0.0, (a + 0.25).sin()]); h.face(&[[0.0, 0.46, 0.0], on(a, 0.46), on(b, 0.46)], shade(y, 1.05), UP); }
            for (a, n) in [(0.75f32, [-0.68, 0.0, 0.73]), (6.25, [0.0, 0.0, 1.0])] { h.face(&[[0.0; 3], [a.cos() * 0.68, 0.0, a.sin() * 0.68], [a.cos() * 0.68, 0.46, a.sin() * 0.68], [0.0, 0.46, 0.0]], shade(y, 0.93), n); }
            h.within([0.5, 0.0, 0.72], 0.0, |h| h.soft([0.0; 3], [0.56, 0.36, 0.3], 0.05, c.or(2, "#f7e59a")));
        }
        "fish" => {
            let f = c.or(0, "#7fa3b5");
            h.skin(&[(-0.62f32, 0.05f32), (-0.3, 0.2), (0.1, 0.32), (0.42, 0.26), (0.68, 0.03)].map(|(x, r)| (0..8).map(|i| { let a = TAU * i as f32 / 8.0; [x, 0.5 + a.sin() * r, a.cos() * r * 0.5] }).collect::<Vec<P>>()), true, |_, j| if (4..8).contains(&j) { c.or(1, "#e6ecec") } else { f });
            slab(h, &[[-0.98, 0.18], [-0.56, 0.46], [-0.56, 0.54], [-0.98, 0.84], [-0.84, 0.5]], [-0.03, 0.03], shade(f, 0.86));
            slab(h, &[[-0.1, 0.78], [0.26, 0.78], [-0.16, 0.98]], [-0.03, 0.03], shade(f, 0.86));
            ball(h, [0.46, 0.56, 0.12], 0.05, ink(BLACK));
        }
        "ham" => {
            egg(h, [-0.12, 0.44, 0.0], 0.46, 0.42, c.or(0, "#b5563f"));
            h.tube([0.2, 0.62, 0.0], [0.66, 0.92, 0.0], 0.22, 0.12, 8, c.or(0, "#b5563f"), None);
            h.tube([0.62, 0.9, 0.0], [0.86, 1.06, 0.0], 0.07, 0.07, 7, ink(CREAM), Some(ink(CREAM))); ball(h, [0.9, 1.1, 0.0], 0.1, ink(CREAM));
            h.disc([-0.12, 0.44, 0.45], 0.26, 10, HERE, c.or(1, "#e9a18e")); h.disc([-0.12, 0.44, 0.47], 0.09, 8, HERE, ink(CREAM));
        }
        "meat" => {
            slab(h, &[[-0.7, 0.2], [-0.3, 0.02], [0.4, 0.06], [0.74, 0.4], [0.5, 0.84], [0.0, 0.96], [-0.5, 0.76]], [-0.14, 0.14], c.or(1, "#ecd2bd"));
            slab(h, &[[-0.56, 0.24], [-0.24, 0.12], [0.36, 0.15], [0.6, 0.42], [0.42, 0.74], [0.0, 0.84], [-0.4, 0.68]], [0.14, 0.18], c.or(0, "#b8402e"));
            hoop(h, [0.22, 0.46], [0.07, 0.16], [0.18, 0.22], ink(CREAM));
        }
        "eggs" => {
            h.turned([0.0; 3], &[[0.4, 0.0], [0.66, 0.26], [0.6, 0.34], [0.4, 0.2]], 12, c.or(1, "#b98f56"));
            for (p, k) in [([-0.28, 0.44, 0.12], 1.0), ([0.28, 0.44, 0.1], 0.94), ([0.0, 0.5, -0.2], 0.97f32)] { h.turned([p[0], p[1] - 0.24, p[2]], &[[0.0, 0.0], [0.2, 0.1], [0.24, 0.26], [0.16, 0.48], [0.0, 0.6]], 9, shade(c.or(0, "#f3dfc2"), k)); }
        }
        "churn" => {
            let m = c.or(0, STEEL);
            h.turned([0.0; 3], &[[0.36, 0.0], [0.38, 0.06], [0.38, 0.72], [0.2, 0.95], [0.2, 1.08], [0.27, 1.14]], 13, m);
            h.drum([0.0, 1.12, 0.0], 0.28, 0.24, 0.12, 12, shade(m, 1.1), Some(shade(m, 1.2)));
            for y in [0.12, 0.6] { h.turned([0.0, y, 0.0], &[[0.395, 0.0], [0.395, 0.06]], 13, shade(m, 0.75)); }
            for s in [-1.0f32, 1.0] { arc(h, [s * 0.33, 0.86], [0.08, 0.15], if s > 0.0 { [-1.2, 1.5] } else { [1.6, 4.4] }, [-0.04, 0.04], shade(m, 0.7)); }
            h.turned([0.62, 0.0, 0.3], &[[0.16, 0.0], [0.2, 0.46]], 10, c.or(1, WHITE)); h.disc([0.62, 0.47, 0.3], 0.2, 10, UP, c.or(1, WHITE));
        }
        "sugarloaf" => {
            h.turned([-0.1, 0.0, 0.0], &[[0.4, 0.0], [0.3, 0.6], [0.14, 1.12], [0.0, 1.2]], 12, c.or(0, WHITE));
            h.turned([-0.1, 0.0, 0.0], &[[0.42, 0.0], [0.345, 0.42]], 12, c.or(1, BLUE));
            for p in [[0.5, 0.0, 0.1], [0.36, 0.0, 0.42], [0.45, 0.22, 0.24]] { h.block(p, [0.22, 0.22, 0.22], c.or(0, WHITE)); }
        }
        "ice" => { h.within([0.0; 3], 0.3, |h| { h.soft([0.0; 3], [0.95, 0.8, 0.8], 0.09, c.or(0, "#bfe0ea")); }); h.bar([-0.3, 0.3, 0.5], [0.0, 0.66, 0.48], 0.07, ink(WHITE)); h.within([0.5, 0.0, 0.52], 0.8, |h| h.soft([0.0; 3], [0.34, 0.34, 0.3], 0.05, c.or(1, "#d9eff5"))); }
        "frozen" => { h.block([0.0; 3], [1.05, 0.46, 0.78], c.or(0, "#5b93bd")); for i in 0..3 { let a = PI * i as f32 / 3.0; h.bar([a.cos() * -0.27, 0.4 - a.sin() * 0.27, 0.25], [a.cos() * 0.27, 0.4 + a.sin() * 0.27, 0.25], 0.08, ink(WHITE)); } }
        "candles" => for (x, t) in [(-0.3, 0.72f32), (0.06, 0.98), (0.4, 0.56)] { h.drum([x, 0.0, 0.0], 0.14, 0.14, t, 9, c.or(0, "#f2e4c0"), Some(shade(c.or(0, "#f2e4c0"), 0.9))); flame(h, [x, t + 0.02, 0.0], 0.42); },
        "mug" => {
            h.drum([0.0; 3], 0.36, 0.36, 0.86, 12, c.or(0, "#e0a030"), None);
            for y in [0.0, 0.74] { h.turned([0.0, y, 0.0], &[[0.39, 0.0], [0.39, 0.1]], 12, c.or(2, "#b57a24")); }
            for i in 0..7 { let a = i as f32 * 0.9; ball(h, [a.cos() * 0.24, 0.92, a.sin() * 0.24], 0.17, c.or(1, WHITE)); }
            ball(h, [0.0, 0.98, 0.0], 0.2, c.or(1, WHITE));
            arc(h, [0.36, 0.42], [0.17, 0.28], [-FRAC_PI_2, FRAC_PI_2], [-0.07, 0.07], c.or(2, "#b57a24"));
        }
        "wine" => {
            bottle(h, [-0.24, 0.0, 0.0], 1.08, c.or(1, "#3f5a35"), Some(ink(PAPER)), ink("#7a2f3a"));
            h.turned([0.42, 0.0, 0.18], &[[0.22, 0.0], [0.03, 0.05], [0.03, 0.4], [0.2, 0.58], [0.2, 0.86]], 10, c.or(2, "#dfe9e8"));
            h.turned([0.42, 0.0, 0.18], &[[0.03, 0.4], [0.205, 0.58], [0.21, 0.74]], 10, c.or(0, "#8a2438")); h.disc([0.42, 0.75, 0.18], 0.19, 10, UP, c.or(0, "#8a2438"));
        }
        "bowl" => { h.turned([0.0; 3], &[[0.26, 0.0], [0.5, 0.2], [0.62, 0.44], [0.54, 0.44]], 12, c.or(1, "#a8623a")); balls(h, 0.42, [0.4, 0.38], 0.15, &[c.or(0, STRAW), c.or(2, STRAW)]); }
        "cocoons" => for (p, k) in [([-0.36, 0.26, 0.1], 1.0), ([0.34, 0.26, 0.0], 0.94), ([0.0, 0.62, 0.0], 0.97f32)] { h.tube([p[0] - 0.2, p[1], p[2]], [p[0] + 0.2, p[1], p[2]], 0.25, 0.25, 9, shade(c.or(0, "#f3ead0"), k), Some(shade(c.or(0, "#f3ead0"), 0.9))); for s in [-1.0f32, 1.0] { h.tube([p[0] + s * 0.2, p[1], p[2]], [p[0] + s * 0.38, p[1], p[2]], 0.25, 0.1, 9, shade(c.or(0, "#f3ead0"), k), Some(shade(c.or(0, "#f3ead0"), k))); } },
        // ---- cloth and clothes
        "fleece" => for (i, (p, r)) in [([-0.42, 0.26, 0.0], 0.3), ([0.0, 0.3, 0.2], 0.34), ([0.42, 0.26, 0.0], 0.3), ([-0.22, 0.6, 0.0], 0.3), ([0.24, 0.6, 0.0], 0.29), ([0.0, 0.32, -0.2], 0.3)].into_iter().enumerate() { ball(h, p, r, shade(c.or(0, "#efe6d2"), 0.94 + 0.04 * (i % 3) as f32)); },
        "boll" => {
            for i in 0..5 { let a = TAU * i as f32 / 5.0 + 0.3; blade(h, [0.0, 0.4, 0.0], [a.cos() * 0.62, 0.5 + a.sin() * 0.62, 0.0], 0.36, c.or(1, "#8a5f3a")); }
            for (x, y) in [(-0.2, 0.4), (0.2, 0.4), (-0.19, 0.76), (0.2, 0.76), (0.0, 0.58)] { ball(h, [x, y, 0.16], 0.24, c.or(0, WHITE)); }
            h.bar([0.0, 0.0, 0.0], [0.0, 0.4, 0.0], 0.09, ink("#6d4a2e"));
        }
        "yarn" => {
            for (i, (p, r)) in [([-0.34, 0.36, 0.0], 0.36), ([0.36, 0.3, 0.16], 0.3)].into_iter().enumerate() {
                let y = c.or(i, "#c9b38a");
                ball(h, p, r, y);
                for k in [-0.35f32, 0.0, 0.35] { let a = [p[0] - r * 0.7, p[1] + k * r - r * 0.35, p[2] + r * 0.62]; h.bar(a, [p[0] + r * 0.62, p[1] + k * r + r * 0.4, p[2] + r * 0.72], 0.05, shade(y, 0.72)); }
            }
            h.bars(&[[0.3, 0.05, 0.4], [0.0, 0.03, 0.62], [-0.5, 0.03, 0.5]], 0.05, c.or(1, "#c9b38a"));
        }
        "cones" => for (x, z, i) in [(-0.4, 0.0, 0), (0.4, 0.0, 1), (0.0, 0.34, 0)] { h.drum([x, 0.0, z], 0.3, 0.3, 0.08, 10, ink(OAK), Some(ink(OAK))); h.turned([x, 0.08, z], &[[0.3, 0.0], [0.26, 0.2], [0.13, 0.86], [0.1, 0.9]], 10, c.or(i, "#c9b38a")); h.drum([x, 0.96, z], 0.08, 0.07, 0.12, 8, ink(OAK), Some(ink(OAK))); },
        "cloth" => {
            let k = c.or(0, BLUE);
            h.tube([-0.62, 0.36, -0.1], [0.62, 0.36, -0.1], 0.36, 0.36, 12, k, Some(shade(k, 0.72)));
            for r in [0.24, 0.1] { h.disc([0.63, 0.36, -0.1], r, 10, [1.0, 0.0, 0.0], if r > 0.2 { shade(k, 1.15) } else { ink(DARK) }); }
            h.sheet(&[[-0.6, 0.5, 0.2], [0.6, 0.5, 0.2], [0.6, 0.05, 0.5], [-0.6, 0.05, 0.5]], shade(k, 1.08), HERE);
            h.sheet(&[[-0.6, 0.05, 0.5], [0.6, 0.05, 0.5], [0.6, 0.03, 0.92], [-0.6, 0.03, 0.92]], k, UP);
            if c.0.len() > 1 { for x in [-0.4, 0.0, 0.4] { h.sheet(&[[x - 0.07, 0.52, 0.215], [x + 0.07, 0.52, 0.215], [x + 0.07, 0.07, 0.515], [x - 0.07, 0.07, 0.515]], c.or(1, CREAM), HERE); h.sheet(&[[x - 0.07, 0.065, 0.5], [x + 0.07, 0.065, 0.5], [x + 0.07, 0.045, 0.92], [x - 0.07, 0.045, 0.92]], c.or(1, CREAM), UP); } }
        }
        "shirt" => {
            let s = c.or(0, BLUE);
            slab(h, &[[-0.4, 0.0], [0.4, 0.0], [0.36, 0.9], [0.18, 1.02], [-0.18, 1.02], [-0.36, 0.9]], [-0.12, 0.12], s);
            for k in [-1.0f32, 1.0] { let mut l = [[k * 0.36, 0.9], [k * 0.2, 1.0], [k * 0.56, 0.94], [k * 0.82, 0.46], [k * 0.58, 0.34]]; if k < 0.0 { l.reverse(); } slab(h, &l, [-0.1, 0.1], shade(s, 0.9)); }
            slab(h, &[[-0.16, 1.03], [0.0, 0.76], [0.16, 1.03]], [0.12, 0.15], c.or(1, CREAM));
            for y in [0.2, 0.42, 0.62] { h.disc([0.0, y, 0.14], 0.045, 7, HERE, c.or(1, CREAM)); }
        }
        "boot" => {
            let b = c.or(0, "#7a4a2b");
            h.within([0.0; 3], 0.0, |h| {
                slab(h, &[[-0.44, 0.12], [0.02, 0.12], [0.0, 1.1], [-0.42, 1.1]], [-0.2, 0.2], b);
                slab(h, &[[-0.1, 0.12], [0.7, 0.12], [0.72, 0.3], [0.5, 0.46], [0.0, 0.62]], [-0.2, 0.2], b);
                slab(h, &[[-0.48, 0.0], [-0.14, 0.0], [-0.14, 0.14], [-0.48, 0.14]], [-0.22, 0.22], c.or(1, BLACK));
                slab(h, &[[-0.14, 0.06], [0.74, 0.06], [0.74, 0.15], [-0.14, 0.15]], [-0.22, 0.22], c.or(1, BLACK));
                for y in [0.62, 0.78, 0.94] { h.bar([-0.02, y, 0.22], [-0.2, y + 0.04, 0.22], 0.05, c.or(2, CREAM)); }
            });
        }
        "hide" => slab(h, &[[-0.3, 0.02], [-0.12, 0.16], [0.12, 0.16], [0.3, 0.02], [0.56, 0.12], [0.44, 0.4], [0.46, 0.74], [0.66, 1.0], [0.4, 1.12], [0.16, 0.98], [0.0, 1.22], [-0.16, 0.98], [-0.4, 1.12], [-0.66, 1.0], [-0.46, 0.74], [-0.44, 0.4], [-0.56, 0.12]], [-0.06, 0.06], c.or(0, "#a06a3c")),
        "rags" => { for (i, p) in [[-0.36, 0.0, 0.1], [0.3, 0.0, 0.2], [0.0, 0.0, -0.1], [-0.05, 0.28, 0.12]].into_iter().enumerate() { rock(h, p, 0.42 - 0.04 * i as f32, 0.42, c.or(i % 3, "#9a8f7c"), i as i32 + 2); } for (x, i) in [(-0.5, 1), (0.42, 2)] { h.sheet(&[[x - 0.2, 0.3, 0.42], [x + 0.2, 0.34, 0.46], [x + 0.24, 0.02, 0.7], [x - 0.24, 0.02, 0.66]], c.or(i, "#8a5a4a"), HERE); } }
        // ---- of the house
        "chair" => {
            let w = c.or(0, OAK);
            legs(h, [0.32, 0.3], 0.5, 0.1, w);
            h.block([0.0, 0.5, 0.0], [0.78, 0.74, 0.1], c.or(1, RED));
            for x in [-0.34, 0.34] { h.block([x, 0.6, -0.32], [0.09, 0.09, 0.78], w); }
            for y in [0.78, 1.0, 1.22] { h.block([0.0, y, -0.32], [0.66, 0.06, 0.12], w); }
        }
        "door" => {
            let w = c.or(0, GREEN);
            board(h, [-0.36, 0.66], [0.38, 0.66], [-0.08, 0.0], ink(CREAM));
            board(h, [-0.36, 0.62], [0.3, 0.6], [0.0, 0.07], w);
            for y in [0.34, 0.86] { board(h, [-0.36, y], [0.19, 0.18], [0.07, 0.1], shade(w, 0.8)); }
            ball(h, [-0.14, 0.58, 0.12], 0.06, ink(BRASS));
            board(h, [0.48, 0.82], [0.34, 0.42], [-0.06, 0.02], ink(CREAM));
            for (x, y) in [(0.33, 1.02), (0.63, 1.02), (0.33, 0.62), (0.63, 0.62)] { screen(h, [x, y], [0.12, 0.17], 0.035, c.or(1, GLASS)); }
        }
        "stove" => {
            let m = c.or(0, "#3c3d42");
            legs(h, [0.34, 0.24], 0.16, 0.09, m);
            h.soft([0.0, 0.14, 0.0], [0.88, 0.66, 0.72], 0.05, m);
            h.block([0.0, 0.84, 0.0], [0.98, 0.74, 0.07], shade(m, 1.3));
            oblong(h, [-0.24, 0.24], [0.28, 0.6], 0.34, glow(ink("#f08a2c")));
            for x in [-0.08, 0.08] { h.bar([x, 0.28, 0.35], [x, 0.6, 0.35], 0.04, m); }
            h.drum([0.24, 0.9, -0.14], 0.12, 0.12, 0.62, 9, shade(m, 1.15), Some(ink(BLACK)));
            h.turned([-0.2, 0.91, 0.05], &[[0.18, 0.0], [0.2, 0.16], [0.06, 0.24]], 9, c.or(1, "#b5583a"));
        }
        "cooker" => {
            let w = c.or(0, WHITE);
            h.soft([0.0; 3], [0.9, 0.7, 0.98], 0.04, w);
            oblong(h, [-0.34, 0.34], [0.14, 0.62], 0.36, c.or(1, "#48525c"));
            h.bar([-0.3, 0.7, 0.4], [0.3, 0.7, 0.4], 0.05, ink(STEEL));
            for x in [-0.28, -0.09, 0.1, 0.29] { h.disc([x, 0.85, 0.365], 0.055, 8, HERE, c.or(2, IRON)); }
            for (x, z) in [(-0.22, 0.14), (0.22, 0.14), (-0.22, -0.18), (0.22, -0.18)] { h.disc([x, 1.0, z], 0.15, 10, UP, ink(BLACK)); }
        }
        "radiator" => { for i in 0..6 { h.soft([-0.55 + 0.22 * i as f32, 0.08, 0.0], [0.17, 0.3, 0.84], 0.05, c.or(0, CREAM)); } for y in [0.16, 0.74] { h.tube([-0.62, y, 0.0], [0.64, y, 0.0], 0.06, 0.06, 6, shade(c.or(0, CREAM), 0.8), None); } h.tube([0.66, 0.0, 0.0], [0.66, 0.24, 0.0], 0.06, 0.06, 6, ink(BRASS), None); }
        "fan_box" => {
            h.soft([0.0; 3], [1.2, 0.5, 0.86], 0.05, c.or(0, WHITE));
            plate_round(h, [-0.2, 0.43, 0.28], 0.34, 0.03, c.or(1, IRON));
            for i in 0..4 { let a = FRAC_PI_2 * i as f32 + 0.3; blade(h, [-0.2, 0.43, 0.3], [-0.2 + a.cos() * 0.3, 0.43 + a.sin() * 0.3, 0.3], 0.2, ink(STEEL)); }
            for y in [0.24, 0.38, 0.52, 0.66] { h.bar([0.26, y, 0.26], [0.5, y, 0.26], 0.05, c.or(2, BLUE)); }
        }
        "oil_lamp" => {
            h.turned([0.0; 3], &[[0.32, 0.0], [0.12, 0.14], [0.36, 0.34], [0.34, 0.5], [0.14, 0.6]], 11, c.or(0, BRASS));
            h.turned([0.0, 0.6, 0.0], &[[0.16, 0.0], [0.26, 0.24], [0.13, 0.6], [0.13, 0.84]], 11, c.or(1, "#e4edec"));
            flame(h, [0.0, 0.66, 0.2], 0.42);
        }
        "bulb" => {
            h.turned([0.0; 3], &[[0.0, 0.0], [0.12, 0.02], [0.17, 0.1], [0.17, 0.36]], 10, c.or(1, BRASS));
            for y in [0.12, 0.22, 0.32] { h.turned([0.0, y, 0.0], &[[0.18, 0.0], [0.2, 0.03], [0.18, 0.06]], 10, shade(c.or(1, BRASS), 0.8)); }
            h.turned([0.0, 0.36, 0.0], &[[0.17, 0.0], [0.42, 0.42], [0.42, 0.62], [0.26, 0.86], [0.0, 0.94]], 12, glow(c.or(0, "#ffe28a")));
            h.bars(&[[-0.12, 0.6, 0.44], [-0.06, 0.88, 0.46], [0.06, 0.72, 0.46], [0.12, 0.94, 0.42]], 0.045, c.or(2, "#d2691e"));
        }
        "led" => {
            h.turned([0.0; 3], &[[0.0, 0.0], [0.12, 0.02], [0.16, 0.1], [0.16, 0.26]], 10, c.or(1, STEEL));
            h.turned([0.0, 0.26, 0.0], &[[0.18, 0.0], [0.4, 0.44]], 12, c.or(2, WHITE));
            for i in 0..6 { let a = TAU * i as f32 / 6.0; h.bar([a.cos() * 0.2, 0.3, a.sin() * 0.2], [a.cos() * 0.4, 0.66, a.sin() * 0.4], 0.05, ink(STEEL)); }
            h.dome([0.0, 0.7, 0.0], 0.4, 0.42, 12, glow(c.or(0, "#fdf6d8")));
        }
        "pan" => {
            h.turned([0.0; 3], &[[0.42, 0.0], [0.46, 0.46], [0.48, 0.5]], 12, c.or(0, IRON));
            h.turned([0.0, 0.5, 0.0], &[[0.49, 0.0], [0.3, 0.14], [0.07, 0.18]], 12, shade(c.or(0, IRON), 1.3)); ball(h, [0.0, 0.74, 0.0], 0.09, c.or(1, BRASS));
            for s in [-1.0f32, 1.0] { h.tube([s * 0.44, 0.34, 0.0], [s * 0.66, 0.36, 0.0], 0.07, 0.07, 6, c.or(1, BRASS), Some(c.or(1, BRASS))); }
        }
        "cutlery" => {
            h.turned([-0.24, 0.0, 0.0], &[[0.36, 0.0], [0.4, 0.4], [0.42, 0.44]], 12, c.or(0, IRON)); h.disc([-0.24, 0.4, 0.0], 0.37, 12, UP, c.or(2, "#c98a4a"));
            h.tube([-0.6, 0.34, 0.0], [-1.0, 0.44, 0.0], 0.06, 0.06, 6, c.or(0, IRON), None);
            h.tube([0.34, 0.0, 0.3], [0.42, 0.8, 0.22], 0.05, 0.05, 6, c.or(1, STEEL), None); egg(h, [0.44, 0.98, 0.2], 0.15, 0.22, c.or(1, STEEL));
            for x in [0.62, 0.72, 0.82] { h.bar([x, 0.8, 0.2], [x + 0.02, 1.14, 0.2], 0.045, c.or(1, STEEL)); } h.block([0.72, 0.74, 0.2], [0.26, 0.05, 0.08], c.or(1, STEEL)); h.tube([0.68, 0.0, 0.3], [0.72, 0.76, 0.2], 0.05, 0.05, 6, c.or(1, STEEL), None);
        }
        "clock" => {
            plate_round(h, [0.0, 0.62, 0.12], 0.6, 0.24, c.or(0, OAK)); h.disc([0.0, 0.62, 0.13], 0.47, 16, HERE, c.or(1, PAPER));
            for i in 0..4 { let a = FRAC_PI_2 * i as f32; h.bar([a.cos() * 0.34, 0.62 + a.sin() * 0.34, 0.15], [a.cos() * 0.44, 0.62 + a.sin() * 0.44, 0.15], 0.07, ink(DARK)); }
            h.bar([0.0, 0.62, 0.16], [0.0, 0.98, 0.16], 0.07, ink(BLACK)); h.bar([0.0, 0.62, 0.16], [0.24, 0.5, 0.16], 0.08, ink(BLACK));
            for x in [-0.38, 0.38] { h.bar([x, 0.0, 0.0], [x * 0.8, 0.2, 0.0], 0.12, c.or(0, OAK)); }
        }
        "ring" => {
            hoop(h, [0.0, 0.46], [0.34, 0.46], [-0.1, 0.1], c.or(0, GOLD));
            h.turned([0.0, 0.88, 0.0], &[[0.0, 0.0], [0.27, 0.22], [0.2, 0.36], [0.0, 0.37]], 8, c.or(1, "#7fc3dc"));
        }
        "violin" => {
            let w = c.or(0, "#b5652c");
            plate_round(h, [0.0, 0.34, 0.08], 0.34, 0.16, w); plate_round(h, [0.0, 0.76, 0.08], 0.26, 0.16, w);
            board(h, [0.0, 0.56], [0.17, 0.2], [-0.08, 0.08], shade(w, 0.92));
            h.block([0.0, 0.5, 0.12], [0.09, 0.05, 0.92], ink(BLACK)); ball(h, [0.0, 1.46, 0.1], 0.09, w);
            h.block([0.0, 0.3, 0.12], [0.24, 0.07, 0.05], ink(CREAM));
            h.bar([0.42, 0.0, 0.1], [0.66, 1.36, 0.0], 0.05, c.or(1, OAK));
        }
        "kettle" => {
            h.turned([0.0; 3], &[[0.4, 0.0], [0.46, 0.2], [0.34, 0.62], [0.16, 0.74]], 12, c.or(0, STEEL)); ball(h, [0.0, 0.8, 0.0], 0.09, ink(BLACK));
            h.tube([0.34, 0.24, 0.0], [0.74, 0.7, 0.0], 0.13, 0.07, 7, c.or(0, STEEL), Some(ink(DARK)));
            arc(h, [0.0, 0.66], [0.36, 0.46], [0.5, 2.7], [-0.06, 0.06], c.or(1, BLACK)); h.drum([0.0, 0.0, 0.0], 0.5, 0.5, 0.07, 12, c.or(1, BLACK), None);
        }
        "hoover" => {
            h.soft([-0.3, 0.1, 0.0], [0.8, 0.5, 0.42], 0.14, c.or(0, RED));
            for z in [-0.26, 0.26] { h.tube([-0.5, 0.18, z - 0.04], [-0.5, 0.18, z + 0.04], 0.18, 0.18, 10, ink(BLACK), Some(ink(IRON))); }
            h.bars(&[[0.08, 0.4, 0.0], [0.24, 0.8, 0.0], [0.5, 1.2, 0.0]], 0.1, c.or(1, IRON)); h.bar([0.5, 1.2, 0.0], [0.78, 0.1, 0.1], 0.08, ink(STEEL)); h.block([0.82, 0.0, 0.1], [0.44, 0.3, 0.1], ink(BLACK));
        }
        "fridge" => {
            let w = c.or(0, WHITE);
            h.soft([0.0; 3], [0.74, 0.62, 1.42], 0.05, w);
            h.block([0.0, 0.94, 0.3], [0.74, 0.05, 0.03], shade(w, 0.55));
            for (y, t) in [(0.62, 0.26), (1.02, 0.2)] { h.block([-0.26, y, 0.34], [0.06, 0.06, t], c.or(1, STEEL)); }
        }
        "washer" => {
            h.soft([0.0; 3], [0.96, 0.7, 1.06], 0.04, c.or(0, WHITE));
            plate_round(h, [0.0, 0.46, 0.4], 0.35, 0.06, c.or(1, STEEL)); h.disc([0.0, 0.46, 0.41], 0.25, 14, HERE, c.or(2, "#5b93bd"));
            h.disc([0.32, 0.92, 0.36], 0.07, 9, HERE, ink(IRON)); oblong(h, [-0.38, -0.04], [0.86, 0.98], 0.36, c.or(1, STEEL));
        }
        "microwave" => {
            h.soft([0.0; 3], [1.24, 0.66, 0.72], 0.04, c.or(0, "#d7d9d8")); screen(h, [-0.16, 0.36], [0.38, 0.24], 0.34, c.or(1, "#3b4650"));
            for (i, y) in [0.16, 0.3, 0.44].into_iter().enumerate() { oblong(h, [0.34, 0.52], [y, y + 0.09], 0.34, if i == 0 { ink(RED) } else { ink(IRON) }); } oblong(h, [0.33, 0.53], [0.56, 0.64], 0.34, glow(ink("#7fd08a")));
        }
        "robot" => {
            let w = c.or(0, WHITE);
            for x in [-0.18, 0.18] { h.soft([x, 0.0, 0.0], [0.24, 0.3, 0.42], 0.05, shade(w, 0.85)); }
            h.soft([0.0, 0.4, 0.0], [0.68, 0.42, 0.52], 0.09, w); h.soft([0.0, 0.96, 0.0], [0.54, 0.42, 0.42], 0.12, w);
            oblong(h, [-0.2, 0.2], [1.04, 1.24], 0.22, ink(BLACK)); for x in [-0.1, 0.1] { h.disc([x, 1.14, 0.235], 0.055, 8, HERE, glow(c.or(1, "#6fd3e8"))); }
            for s in [-1.0f32, 1.0] { h.tube([s * 0.4, 0.84, 0.0], [s * 0.56, 0.42, 0.14], 0.1, 0.09, 7, shade(w, 0.8), Some(ink(IRON))); } h.disc([0.0, 0.68, 0.225], 0.08, 8, HERE, c.or(1, "#6fd3e8"));
        }
        "lift" => {
            for x in [-0.52, 0.52] { h.block([x, 0.0, 0.0], [0.1, 0.12, 1.5], ink(IRON)); } h.block([0.0, 1.4, 0.0], [1.16, 0.3, 0.12], ink(IRON)); hoop(h, [0.0, 1.46], [0.06, 0.15], [0.12, 0.2], c.or(1, BRASS));
            h.bar([0.0, 0.95, 0.0], [0.0, 1.4, 0.0], 0.05, ink(BLACK)); h.block([0.0, 0.2, 0.0], [0.84, 0.6, 0.8], c.or(0, OAK));
            for (x, w) in [(-0.19, 0.17), (0.19, 0.17)] { oblong(h, [x - w, x + w], [0.26, 0.92], 0.31, shade(c.or(1, BRASS), if x < 0.0 { 1.0 } else { 0.9 })); }
        }
        // ---- machines
        "steam_engine" => {
            let g = c.or(0, "#3f6b4f");
            h.block([0.0; 3], [1.5, 0.6, 0.16], shade(g, 0.6));
            h.tube([-0.7, 0.44, 0.0], [-0.1, 0.44, 0.0], 0.22, 0.22, 11, g, Some(c.or(1, BRASS))); for x in [-0.66, -0.12] { h.tube([x - 0.04, 0.44, 0.0], [x + 0.04, 0.44, 0.0], 0.26, 0.26, 11, c.or(1, BRASS), Some(c.or(1, BRASS))); }
            h.bar([-0.1, 0.44, 0.0], [0.4, 0.56, 0.18], 0.09, ink(STEEL)); h.spoked([0.42, 0.62, 0.1], 0.56, 0.14, 6, c.or(2, RED), c.or(2, RED));
        }
        "beam_engine" => {
            let g = c.or(0, "#3f6b4f");
            h.block([0.0; 3], [1.5, 0.6, 0.12], ink("#8a5a44")); h.lattice([0.0, 0.12, 0.0], [0.5, 0.2], 0.8, 1, 0.09, g);
            h.bar([-0.7, 0.86, 0.0], [0.7, 1.1, 0.0], 0.16, g); h.drum([-0.6, 0.12, 0.0], 0.17, 0.17, 0.44, 10, c.or(1, BRASS), Some(shade(c.or(1, BRASS), 1.2))); h.bar([-0.62, 0.5, 0.0], [-0.66, 0.86, 0.0], 0.06, ink(STEEL));
            h.spoked([0.56, 0.5, 0.16], 0.4, 0.1, 6, c.or(2, RED), c.or(2, RED)); h.bar([0.66, 1.08, 0.0], [0.62, 0.66, 0.16], 0.06, ink(STEEL));
        }
        "turbine" => {
            h.tube([-0.8, 0.5, 0.0], [0.86, 0.5, 0.0], 0.09, 0.09, 8, ink(IRON), Some(ink(STEEL)));
            for (i, x) in [-0.6f32, -0.36, -0.12, 0.14, 0.42].into_iter().enumerate() { let r = 0.2 + 0.075 * i as f32; h.tube([x - 0.06, 0.5, 0.0], [x + 0.06, 0.5, 0.0], r, r + 0.02, 14, c.or(0, STEEL), Some(shade(c.or(0, STEEL), 0.8))); h.disc([x + 0.065, 0.5, 0.0], r * 0.6, 12, [1.0, 0.0, 0.0], c.or(1, IRON)); }
            for x in [-0.72, 0.68] { h.block([x, 0.0, 0.0], [0.16, 0.44, 0.44], c.or(1, IRON)); }
        }
        "motor" => {
            let m = c.or(0, "#4f7a8f");
            h.tube([-0.5, 0.48, 0.0], [0.4, 0.48, 0.0], 0.4, 0.4, 14, m, Some(shade(m, 1.15))); for x in [-0.36, -0.18, 0.0, 0.18] { h.tube([x - 0.03, 0.48, 0.0], [x + 0.03, 0.48, 0.0], 0.45, 0.45, 14, shade(m, 0.78), None); }
            h.tube([0.4, 0.48, 0.0], [0.5, 0.48, 0.0], 0.24, 0.2, 12, shade(m, 0.8), Some(shade(m, 0.8))); h.tube([0.5, 0.48, 0.0], [0.86, 0.48, 0.0], 0.09, 0.09, 8, ink(STEEL), Some(ink(STEEL)));
            h.block([-0.05, 0.0, 0.0], [0.86, 0.62, 0.12], c.or(1, IRON)); h.block([-0.05, 0.84, 0.0], [0.32, 0.3, 0.14], c.or(2, BRASS));
        }
        "motor_block" => {
            let m = c.or(0, IRON);
            h.soft([0.0, 0.1, 0.0], [1.1, 0.56, 0.56], 0.05, m); h.soft([0.0, 0.64, 0.0], [1.0, 0.4, 0.2], 0.05, c.or(1, RED));
            for x in [-0.36, -0.12, 0.12, 0.36] { h.drum([x, 0.82, 0.0], 0.07, 0.07, 0.16, 7, c.or(2, WHITE), Some(ink(BLACK))); h.tube([x, 0.44, 0.28], [x, 0.3, 0.44], 0.07, 0.07, 6, shade(m, 0.7), Some(ink(DARK))); }
            h.tube([0.55, 0.42, 0.0], [0.66, 0.42, 0.0], 0.27, 0.27, 12, shade(m, 0.75), Some(shade(m, 1.2)));
        }
        "jet" => {
            let m = c.or(0, STEEL);
            h.skin(&[(0.7f32, 0.4f32), (0.5, 0.48), (0.0, 0.46), (-0.4, 0.34), (-0.6, 0.26)].map(|(x, r)| (0..14).map(|i| { let a = TAU * i as f32 / 14.0; [x, 0.55 + a.sin() * r, a.cos() * r] }).collect::<Vec<P>>()), true, |i, _| if i == 0 { c.or(1, WHITE) } else { m });
            h.disc([0.66, 0.55, 0.0], 0.38, 14, [1.0, 0.0, 0.0], ink(DARK)); for i in 0..9 { let a = TAU * i as f32 / 9.0; h.face(&[[0.68, 0.55, 0.0], [0.68, 0.55 + a.sin() * 0.37, a.cos() * 0.37], [0.68, 0.55 + (a + 0.36).sin() * 0.37, (a + 0.36).cos() * 0.37]], c.or(2, "#8d979f"), [1.0, 0.0, 0.0]); }
            h.tube([0.66, 0.55, 0.0], [0.86, 0.55, 0.0], 0.13, 0.0, 9, c.or(1, WHITE), None); h.tube([-0.6, 0.55, 0.0], [-0.9, 0.55, 0.0], 0.18, 0.02, 9, ink(IRON), None); h.block([0.0, 0.98, 0.0], [0.5, 0.14, 0.24], m);
        }
        "dynamo" => {
            h.block([0.0; 3], [1.2, 0.7, 0.14], ink(OAK)); hoop(h, [0.0, 0.62], [0.3, 0.5], [-0.24, 0.24], c.or(0, "#3f6b4f"));
            for i in 0..8 { let a = TAU * i as f32 / 8.0; h.tube([a.cos() * 0.2, 0.62 + a.sin() * 0.2, -0.2], [a.cos() * 0.2, 0.62 + a.sin() * 0.2, 0.32], 0.08, 0.08, 6, c.or(1, "#c8713f"), Some(shade(c.or(1, "#c8713f"), 1.2))); }
            h.tube([0.0, 0.62, 0.0], [0.0, 0.62, 0.5], 0.09, 0.09, 8, ink(STEEL), Some(ink(STEEL)));
        }
        "transformer" => {
            let m = c.or(0, "#6f8478");
            h.block([0.0, 0.08, 0.0], [0.92, 0.56, 0.7], m); for i in 0..6 { h.block([-0.4 + 0.16 * i as f32, 0.14, 0.32], [0.06, 0.12, 0.58], shade(m, 0.74)); h.block([0.5, 0.14, -0.22 + 0.09 * i as f32], [0.1, 0.04, 0.58], shade(m, 0.74)); }
            for x in [-0.28, 0.0, 0.28] { for k in 0..3 { h.drum([x, 0.78 + 0.13 * k as f32, 0.0], 0.11, 0.06, 0.12, 8, c.or(1, "#a8623a"), None); } h.drum([x, 1.17, 0.0], 0.035, 0.035, 0.12, 6, ink(STEEL), Some(ink(STEEL))); }
        }
        "battery" => {
            h.block([0.0; 3], [1.1, 0.62, 0.7], c.or(0, "#3c3d42")); h.block([0.0, 0.7, 0.0], [1.14, 0.66, 0.1], c.or(1, RED));
            for (x, i) in [(-0.36, RED), (0.36, BLUE)] { h.drum([x, 0.8, 0.0], 0.1, 0.09, 0.16, 8, ink(STEEL), Some(ink(STEEL))); h.block([x, 0.8, 0.0], [0.26, 0.26, 0.05], ink(i)); }
            h.bar([-0.44, 0.4, 0.33], [-0.2, 0.4, 0.33], 0.06, ink(WHITE)); h.bar([0.2, 0.4, 0.33], [0.44, 0.4, 0.33], 0.06, ink(WHITE)); h.bar([0.32, 0.28, 0.33], [0.32, 0.52, 0.33], 0.06, ink(WHITE));
        }
        "cells" => for (x, z, k) in [(-0.4, 0.0, 1.0f32), (0.0, 0.2, 1.0), (0.4, 0.0, 1.0)] { h.drum([x, 0.0, z], 0.2, 0.2, 0.86 * k, 11, c.or(0, "#4e9a63"), None); h.turned([x, 0.6, z], &[[0.205, 0.0], [0.205, 0.26]], 11, c.or(1, BLACK)); h.disc([x, 0.87, z], 0.2, 11, UP, ink(STEEL)); h.drum([x, 0.86, z], 0.08, 0.08, 0.09, 8, ink(STEEL), Some(ink(WHITE))); },
        "sun_panel" => {
            let (a, b) = ([-0.7f32, 0.14, 0.42], [0.7f32, 0.98, -0.3]);
            h.sheet(&[[a[0], a[1], a[2]], [b[0], a[1], a[2]], [b[0], b[1], b[2]], [a[0], b[1], b[2]]], c.or(1, STEEL), [0.0, 0.6, 1.0]);
            for i in 0..4 { for j in 0..3 { let p = |u: f32, v: f32| [a[0] + 0.05 + 1.3 * u, a[1] + 0.03 + 0.8 * v, a[2] - 0.72 * v + 0.02]; let (u, v) = (i as f32 / 4.0, j as f32 / 3.0); let k = c.or(0, "#2b4f86"); h.face(&[p(u, v), p(u + 0.225, v), p(u + 0.225, v + 0.295), p(u, v + 0.295)], shade(k, 0.9 + 0.12 * ((i + j) % 3) as f32), [0.0, 0.6, 1.0]); } }
            for x in [-0.4, 0.4] { h.bar([x, 0.0, -0.2], [x, 0.74, -0.18], 0.08, ink(IRON)); }
        }
        "gears" => { gear(h, [-0.26, 0.5], 0.5, 10, [-0.12, 0.12], c.or(0, "#6d7a86"), ink(DARK)); gear(h, [0.5, 0.88], 0.36, 8, [-0.1, 0.1], c.or(1, BRASS), ink(DARK)); }
        "tools" => {
            h.bar([-0.52, 0.04, 0.1], [0.3, 0.98, 0.0], 0.13, c.or(0, OAK)); h.within([0.34, 1.0, 0.0], 0.0, |h| { h.bar([-0.3, 0.18, 0.0], [0.26, -0.28, 0.0], 0.25, c.or(1, IRON)); });
            h.bar([0.5, 0.0, -0.1], [-0.2, 0.86, -0.2], 0.14, c.or(2, RED)); h.bar([-0.2, 0.86, -0.2], [-0.5, 1.22, -0.2], 0.1, ink(STEEL));
        }
        "spanner" => { h.bar([-0.42, 0.16, 0.0], [0.36, 1.0, 0.0], 0.17, c.or(0, STEEL)); arc(h, [0.46, 1.1], [0.13, 0.32], [1.3, 6.2], [-0.09, 0.09], c.or(0, STEEL)); hoop(h, [-0.46, 0.12], [0.1, 0.24], [-0.09, 0.09], c.or(0, STEEL)); gear(h, [0.5, 0.36], 0.32, 8, [-0.16, -0.02], c.or(1, BRASS), ink(DARK)); }
        "lathe" => {
            let m = c.or(0, "#4f6f62");
            for x in [-0.56, 0.6] { h.block([x, 0.0, 0.0], [0.26, 0.44, 0.44], shade(m, 0.7)); } h.block([0.0, 0.44, 0.0], [1.56, 0.4, 0.14], m); h.soft([-0.52, 0.58, 0.0], [0.42, 0.44, 0.5], 0.05, m); h.block([0.62, 0.58, 0.0], [0.24, 0.3, 0.34], m);
            h.tube([-0.32, 0.84, 0.0], [-0.18, 0.84, 0.0], 0.2, 0.2, 11, ink(IRON), Some(ink(STEEL))); h.tube([-0.18, 0.84, 0.0], [0.5, 0.84, 0.0], 0.09, 0.09, 8, c.or(1, BRASS), None); h.block([0.1, 0.58, 0.16], [0.24, 0.3, 0.2], c.or(2, RED));
        }
        "steam_hammer" => {
            let m = c.or(0, IRON);
            for s in [-1.0f32, 1.0] { h.bars(&[[s * 0.62, 0.0, 0.0], [s * 0.5, 0.7, 0.0], [s * 0.2, 1.08, 0.0]], 0.2, m); } h.drum([0.0, 1.0, 0.0], 0.2, 0.2, 0.5, 10, shade(m, 1.2), Some(shade(m, 1.4))); h.bar([0.0, 0.62, 0.0], [0.0, 1.0, 0.0], 0.12, ink(STEEL)); h.block([0.0, 0.42, 0.0], [0.34, 0.32, 0.24], c.or(1, STEEL)); h.block([0.0, 0.2, 0.0], [0.3, 0.26, 0.15], glow(ink("#f08a2c"))); h.block([0.0; 3], [0.5, 0.42, 0.2], shade(m, 0.8));
        }
        "power_tool" => { let m = c.or(0, "#e0a030"); h.soft([-0.1, 0.62, 0.0], [0.9, 0.34, 0.36], 0.08, m); h.tube([0.35, 0.8, 0.0], [0.52, 0.8, 0.0], 0.15, 0.1, 9, ink(IRON), Some(ink(IRON))); h.tube([0.52, 0.8, 0.0], [0.98, 0.8, 0.0], 0.05, 0.05, 6, ink(STEEL), None); h.bar([-0.3, 0.66, 0.0], [-0.44, 0.14, 0.0], 0.24, m); h.soft([-0.42, 0.0, 0.0], [0.5, 0.34, 0.2], 0.05, c.or(1, BLACK)); }
        "arm" => {
            let m = c.or(0, "#e8862e");
            h.drum([-0.3, 0.0, 0.0], 0.4, 0.34, 0.24, 12, c.or(1, IRON), Some(shade(c.or(1, IRON), 1.2))); h.bar([-0.3, 0.26, 0.0], [-0.44, 1.0, 0.0], 0.24, m); h.bar([-0.44, 1.0, 0.0], [0.42, 1.18, 0.0], 0.19, m);
            for p in [[-0.3, 0.3, 0.0], [-0.44, 1.0, 0.0], [0.42, 1.18, 0.0]] { h.tube([p[0], p[1], -0.18], [p[0], p[1], 0.18], 0.16, 0.16, 10, ink(IRON), Some(ink(STEEL))); } h.bar([0.42, 1.18, 0.0], [0.56, 0.76, 0.0], 0.13, m); for x in [-0.12, 0.12] { h.bar([0.56 + x, 0.78, 0.0], [0.56 + x * 0.8, 0.54, 0.0], 0.07, ink(IRON)); }
        }
        "belt" => {
            legs(h, [0.62, 0.2], 0.4, 0.1, ink(IRON)); h.block([0.0, 0.4, 0.0], [1.6, 0.56, 0.12], c.or(0, "#3c3d42")); for x in [-0.8, 0.8] { h.tube([x, 0.46, -0.28], [x, 0.46, 0.28], 0.09, 0.09, 8, ink(STEEL), Some(ink(STEEL))); }
            for (x, i) in [(-0.52, 1), (0.0, 2), (0.52, 1)] { h.block([x, 0.52, 0.0], [0.34, 0.34, 0.32], c.or(i, "#c39a62")); }
        }
        "loom" => {
            let w = c.or(0, OAK);
            for (x, z) in [(-0.6, 0.4), (0.6, 0.4), (-0.6, -0.4), (0.6, -0.4)] { h.block([x, 0.0, z], [0.11, 0.11, 1.16], w); } for z in [-0.4, 0.4] { h.block([0.0, 1.08, z], [1.3, 0.11, 0.11], w); }
            h.sheet(&[[-0.5, 0.5, 0.46], [0.5, 0.5, 0.46], [0.5, 0.78, -0.4], [-0.5, 0.78, -0.4]], c.or(1, BLUE), UP); for x in [-0.36, -0.12, 0.12, 0.36] { h.bar([x, 0.8, 0.0], [x, 1.1, 0.0], 0.04, ink(CREAM)); } h.tube([-0.58, 0.46, 0.44], [0.58, 0.46, 0.44], 0.12, 0.12, 8, shade(c.or(1, BLUE), 0.9), None); h.block([0.0, 0.7, 0.0], [1.1, 0.09, 0.09], w);
        }
        "spinning_wheel" => { let w = c.or(0, OAK); h.spoked([-0.24, 0.72, 0.0], 0.52, 0.1, 8, w, shade(w, 0.85)); h.bar([-0.5, 0.0, 0.1], [-0.24, 0.72, 0.1], 0.08, w); h.bar([0.0, 0.0, 0.1], [-0.24, 0.72, 0.1], 0.08, w); h.bar([-0.56, 0.24, 0.0], [0.72, 0.36, 0.0], 0.12, w); h.bar([0.6, 0.3, 0.0], [0.62, 1.1, 0.0], 0.07, w); egg(h, [0.62, 1.14, 0.0], 0.17, 0.24, c.or(1, CREAM)); }
        "jenny" => { let w = c.or(0, OAK); legs(h, [0.6, 0.34], 0.5, 0.1, w); for z in [-0.34, 0.34] { h.block([0.0, 0.5, z], [1.3, 0.1, 0.1], w); } for i in 0..6 { let x = -0.5 + 0.2 * i as f32; h.drum([x, 0.58, 0.34], 0.075, 0.03, 0.4, 7, c.or(1, CREAM), None); h.bar([x, 0.9, 0.34], [x, 0.66, -0.3], 0.025, c.or(1, CREAM)); } h.spoked([0.66, 0.62, 0.42], 0.34, 0.08, 6, c.or(2, RED), c.or(2, RED)); }
        "mill_frame" => { let m = c.or(0, "#4f6f62"); for x in [-0.66, 0.66] { h.block([x, 0.0, 0.0], [0.14, 0.6, 1.1], m); } for y in [0.2, 0.92] { h.block([0.0, y, 0.0], [1.3, 0.2, 0.13], shade(m, 0.85)); } for i in 0..6 { let x = -0.48 + 0.19 * i as f32; h.drum([x, 0.34, 0.16], 0.07, 0.07, 0.36, 7, c.or(1, CREAM), Some(ink(OAK))); h.drum([x, 1.05, 0.0], 0.08, 0.07, 0.24, 7, c.or(1, CREAM), Some(ink(OAK))); h.bar([x, 1.05, 0.1], [x, 0.7, 0.18], 0.025, c.or(1, CREAM)); } h.tube([0.74, 0.3, 0.0], [0.84, 0.3, 0.0], 0.26, 0.26, 11, c.or(2, RED), Some(c.or(2, RED))); }
        "power_loom" => { let m = c.or(0, "#4f6f62"); for x in [-0.64, 0.64] { h.soft([x, 0.0, 0.0], [0.18, 0.8, 0.86], 0.08, m); } h.tube([-0.56, 0.3, 0.42], [0.56, 0.3, 0.42], 0.17, 0.17, 10, c.or(1, CREAM), None); h.sheet(&[[-0.54, 0.44, 0.44], [0.54, 0.44, 0.44], [0.54, 0.7, 0.0], [-0.54, 0.7, 0.0]], c.or(1, CREAM), UP); h.block([0.0, 0.9, 0.0], [1.3, 0.12, 0.12], m); h.block([0.0, 0.66, 0.02], [1.1, 0.08, 0.28], shade(m, 0.7)); h.spoked([0.78, 0.5, 0.3], 0.3, 0.08, 6, c.or(2, RED), c.or(2, RED)); }
        "sewing" => { let m = c.or(0, BLACK); h.block([0.0; 3], [1.3, 0.56, 0.12], ink(OAK)); h.soft([0.42, 0.12, 0.0], [0.26, 0.26, 0.6], 0.06, m); h.soft([-0.02, 0.62, 0.0], [1.14, 0.24, 0.24], 0.07, m); h.soft([-0.48, 0.36, 0.0], [0.2, 0.22, 0.34], 0.04, m); h.bar([-0.48, 0.12, 0.0], [-0.48, 0.36, 0.0], 0.04, ink(STEEL)); h.tube([0.58, 0.72, 0.0], [0.68, 0.72, 0.0], 0.23, 0.23, 12, c.or(1, BRASS), Some(c.or(1, BRASS))); h.drum([0.12, 0.86, 0.0], 0.08, 0.08, 0.2, 7, c.or(2, RED), Some(ink(OAK))); h.sheet(&[[-0.6, 0.14, 0.3], [0.1, 0.14, 0.3], [0.1, 0.14, -0.2], [-0.6, 0.14, -0.2]], c.or(2, RED), UP); }
        "press" => { let m = c.or(0, IRON); h.block([0.0; 3], [1.1, 0.7, 0.18], m); for x in [-0.46, 0.46] { h.block([x, 0.18, 0.0], [0.16, 0.26, 0.98], m); } h.block([0.0, 1.12, 0.0], [1.1, 0.3, 0.18], m); h.drum([0.0, 0.74, 0.0], 0.1, 0.1, 0.4, 8, ink(STEEL), None); h.block([0.0, 0.62, 0.0], [0.7, 0.56, 0.12], shade(m, 1.25)); h.block([0.0, 0.36, 0.1], [0.72, 0.7, 0.1], ink(OAK)); h.block([0.0, 0.46, 0.14], [0.6, 0.62, 0.03], c.or(1, PAPER)); h.bar([0.0, 0.94, 0.1], [0.74, 1.02, 0.34], 0.08, c.or(2, OAK)); }
        "slide_rule" => { h.within([0.0; 3], 0.0, |h| { let w = c.or(0, "#e2c88f"); for (y, x, k) in [(0.36, 0.0, 1.0f32), (0.54, 0.24, 1.08), (0.72, 0.0, 1.0)] { board(h, [x, y], [0.8, 0.085], [-0.08, 0.06], shade(w, k)); for i in 0..9 { let u = x - 0.68 + 0.17 * i as f32; h.bar([u, y - 0.06, 0.08], [u, y + if i % 2 == 0 { 0.06 } else { 0.0 }, 0.08], 0.03, ink(DARK)); } } board(h, [0.12, 0.54], [0.13, 0.32], [0.06, 0.12], c.or(1, GLASS)); h.bar([0.12, 0.24, 0.14], [0.12, 0.84, 0.14], 0.03, ink(RED)); }); }
        "typewriter" => { let m = c.or(0, BLACK); h.soft([0.0; 3], [1.1, 0.9, 0.3], 0.08, m); h.soft([0.0, 0.28, -0.2], [1.0, 0.44, 0.3], 0.08, m); h.tube([-0.66, 0.66, -0.24], [0.66, 0.66, -0.24], 0.12, 0.12, 9, ink(IRON), Some(ink(STEEL))); h.sheet(&[[-0.36, 0.7, -0.26], [0.36, 0.7, -0.26], [0.36, 1.2, -0.38], [-0.36, 1.2, -0.38]], c.or(1, PAPER), HERE); for j in 0..3 { for i in 0..5 { h.drum([-0.4 + 0.2 * i as f32, 0.3, 0.12 + 0.13 * j as f32], 0.06, 0.06, 0.05, 6, c.or(2, WHITE), Some(c.or(2, WHITE))); } } }
        "adding_machine" => { let m = c.or(0, "#5a6e62"); h.soft([0.0; 3], [0.84, 0.9, 0.26], 0.05, m); h.within([0.0, 0.0, 0.0], 0.0, |h| { h.soft([0.0, 0.26, -0.2], [0.8, 0.46, 0.34], 0.1, m); }); oblong(h, [-0.32, 0.32], [0.36, 0.5], 0.04, c.or(1, PAPER)); for j in 0..3 { for i in 0..4 { h.drum([-0.27 + 0.18 * i as f32, 0.26, 0.12 + 0.12 * j as f32], 0.06, 0.06, 0.06, 6, if i == 3 { ink(RED) } else { ink(WHITE) }, Some(if i == 3 { ink(RED) } else { ink(WHITE) })); } } h.bar([0.46, 0.3, -0.1], [0.56, 0.92, 0.06], 0.07, ink(STEEL)); ball(h, [0.56, 0.96, 0.06], 0.09, ink(BLACK)); }
        "winder" => { for z in [-0.42, 0.42] { h.bars(&[[-0.6, 0.0, z], [0.0, 0.56, z], [0.6, 0.0, z]], 0.12, c.or(0, IRON)); } h.tube([0.0, 0.6, -0.36], [0.0, 0.6, 0.36], 0.44, 0.44, 14, c.or(1, "#c9a469"), Some(ink(IRON))); for z in [-0.36, 0.38] { hoop(h, [0.0, 0.6], [0.4, 0.58], [z - 0.05, z + 0.05], c.or(2, RED)); } h.bar([0.3, 1.0, 0.0], [0.92, 1.4, 0.0], 0.06, c.or(1, "#c9a469")); }
        "safety_lamp" => { h.drum([0.0; 3], 0.28, 0.28, 0.3, 11, c.or(0, BRASS), Some(c.or(0, BRASS))); h.drum([0.0, 0.3, 0.0], 0.22, 0.22, 0.34, 11, c.or(1, "#dfe9e0"), None); flame(h, [0.0, 0.34, 0.2], 0.28); for i in 0..5 { let a = TAU * i as f32 / 5.0 + 0.3; h.bar([a.cos() * 0.26, 0.3, a.sin() * 0.26], [a.cos() * 0.26, 0.66, a.sin() * 0.26], 0.04, c.or(0, BRASS)); } h.turned([0.0, 0.64, 0.0], &[[0.28, 0.0], [0.26, 0.06], [0.19, 0.12], [0.17, 0.5], [0.08, 0.6]], 11, ink(IRON)); arc(h, [0.0, 1.34], [0.1, 0.16], [0.0, TAU], [-0.03, 0.03], ink(IRON)); }
        "rock_drill" => { h.within([0.0; 3], 0.0, |h| { h.bar([-0.6, 0.0, 0.0], [-0.2, 0.7, 0.0], 0.09, ink(IRON)); h.bar([0.22, 0.0, 0.2], [-0.2, 0.7, 0.0], 0.09, ink(IRON)); h.tube([-0.7, 0.76, 0.0], [0.2, 0.66, 0.0], 0.19, 0.16, 10, c.or(0, "#c4632f"), Some(ink(IRON))); h.tube([0.2, 0.66, 0.0], [0.86, 0.58, 0.0], 0.06, 0.06, 7, ink(STEEL), None); h.tube([0.84, 0.58, 0.0], [0.96, 0.57, 0.0], 0.11, 0.05, 6, ink(STEEL), None); h.bars(&[[-0.6, 0.9, 0.0], [-0.8, 1.1, 0.0], [-0.98, 0.7, 0.0]], 0.08, ink(BLACK)); }); }
        "coal_cutter" => { h.soft([-0.24, 0.12, 0.0], [1.0, 0.66, 0.46], 0.08, c.or(0, "#c4632f")); for z in [-0.36, 0.36] { h.tube([-0.7, 0.14, z], [0.2, 0.14, z], 0.13, 0.13, 8, ink(BLACK), Some(ink(BLACK))); } h.bar([0.2, 0.36, 0.0], [0.66, 0.48, 0.0], 0.2, ink(IRON)); h.tube([0.72, 0.5, -0.36], [0.72, 0.5, 0.36], 0.26, 0.26, 9, ink(STEEL), Some(ink(IRON))); for i in 0..8 { let a = TAU * i as f32 / 8.0; h.bar([0.72 + a.cos() * 0.24, 0.5 + a.sin() * 0.24, 0.3], [0.72 + a.cos() * 0.38, 0.5 + a.sin() * 0.38, 0.32], 0.08, ink(BRASS)); } }
        "pump" => { let m = c.or(0, "#3f6b4f"); h.block([0.0; 3], [0.7, 0.6, 0.12], ink("#9a968c")); h.turned([0.0, 0.12, 0.0], &[[0.2, 0.0], [0.17, 0.06], [0.17, 0.92], [0.22, 0.98], [0.1, 1.12]], 10, m); h.tube([0.12, 0.76, 0.0], [0.52, 0.66, 0.0], 0.09, 0.09, 7, m, Some(ink(DARK))); h.bars(&[[0.0, 1.14, 0.0], [-0.36, 1.2, 0.0], [-0.62, 0.62, 0.0]], 0.09, ink(IRON)); for (y, r) in [(0.4, 0.1), (0.22, 0.13)] { ball(h, [0.56, y, 0.0], r, c.or(1, "#5b93bd")); } }
        "chainsaw" => { h.soft([-0.36, 0.2, 0.0], [0.62, 0.4, 0.46], 0.1, c.or(0, "#e0662e")); slab(h, &[[-0.05, 0.3], [0.86, 0.3], [0.98, 0.42], [0.86, 0.54], [-0.05, 0.54]], [-0.04, 0.04], ink(STEEL)); for i in 0..6 { let x = 0.1 + 0.15 * i as f32; h.block([x, 0.54, 0.0], [0.07, 0.1, 0.06], ink(BLACK)); h.block([x, 0.25, 0.0], [0.07, 0.1, 0.06], ink(BLACK)); } arc(h, [-0.36, 0.62], [0.2, 0.29], [0.2, 2.94], [-0.05, 0.05], ink(BLACK)); h.bar([-0.64, 0.36, 0.0], [-0.92, 0.5, 0.0], 0.12, ink(BLACK)); }
        "gin" => { let w = c.or(0, OAK); legs(h, [0.44, 0.26], 0.4, 0.1, w); h.block([0.0, 0.34, 0.0], [1.04, 0.64, 0.46], w); h.tube([-0.44, 0.84, 0.0], [0.44, 0.84, 0.0], 0.2, 0.2, 10, ink(IRON), None); for (x, z) in [(-0.3, 0.42), (0.0, 0.5), (0.3, 0.42)] { ball(h, [x, 0.3, z], 0.2, c.or(1, WHITE)); } h.bars(&[[0.52, 0.6, 0.0], [0.7, 0.6, 0.0], [0.7, 0.9, 0.0], [0.86, 0.9, 0.0]], 0.08, ink(IRON)); }
        "milker" => { h.turned([-0.1, 0.0, 0.0], &[[0.38, 0.0], [0.42, 0.3], [0.32, 0.56], [0.2, 0.62]], 12, c.or(0, STEEL)); h.disc([-0.1, 0.63, 0.0], 0.2, 10, UP, ink(IRON)); for i in 0..4 { let x = 0.1 + 0.2 * i as f32; h.bars(&[[-0.1, 0.64, 0.05], [x * 0.5, 0.96, 0.05], [x, 0.84, 0.1]], 0.05, ink(BLACK)); h.drum([x, 0.52, 0.1], 0.07, 0.08, 0.34, 7, c.or(1, STEEL), Some(ink(BLACK))); } }
        "drill_bit" => { h.turned([0.0; 3], &[[0.0, 0.0], [0.34, 0.24], [0.34, 0.5], [0.16, 0.62], [0.16, 1.3]], 10, c.or(0, IRON)); for i in 0..5 { let a = TAU * i as f32 / 5.0 + 0.2; ball(h, [a.cos() * 0.26, 0.2, a.sin() * 0.26], 0.12, c.or(1, BRASS)); } }
        "insert" => { h.within([0.0; 3], 0.0, |h| { slab(h, &[[-0.62, 0.08], [0.62, 0.08], [0.66, 0.2], [0.08, 1.14], [-0.08, 1.14], [-0.66, 0.2]], [-0.14, 0.14], c.or(0, GOLD)); slab(h, &[[-0.4, 0.2], [0.4, 0.2], [0.0, 0.86]], [0.14, 0.17], shade(c.or(0, GOLD), 0.8)); h.disc([0.0, 0.42, 0.18], 0.16, 12, HERE, ink(DARK)); }); }
        "twist_drill" => { let m = c.or(0, STEEL); h.tube([-0.7, 0.06, 0.0], [-0.26, 0.42, 0.0], 0.13, 0.13, 9, shade(m, 0.8), Some(m)); h.tube([-0.26, 0.42, 0.0], [0.62, 1.14, 0.0], 0.17, 0.17, 9, m, None); h.tube([0.62, 1.14, 0.0], [0.76, 1.255, 0.0], 0.17, 0.02, 9, c.or(1, "#e0862e"), None); for i in 0..5 { let t = 0.05 + 0.18 * i as f32; let p = |t: f32, up: f32| [-0.26 + 0.88 * t - up * 0.63, 0.42 + 0.72 * t + up * 0.77, 0.17]; h.bar(p(t, -0.13), p(t + 0.16, 0.13), 0.075, ink(DARK)); } }
        "bicycle" => { let f = c.or(0, "#a8342a"); for x in [-0.56, 0.56] { h.spoked([x, 0.42, 0.0], 0.42, 0.09, 8, ink(BLACK), ink(STEEL)); } h.bars(&[[-0.56, 0.42, 0.04], [-0.1, 0.36, 0.04], [0.34, 0.86, 0.04], [-0.24, 0.86, 0.04], [-0.56, 0.42, 0.04]], 0.09, f); h.bars(&[[-0.1, 0.36, 0.04], [-0.24, 0.86, 0.04], [-0.27, 0.98, 0.04]], 0.09, f); h.bars(&[[0.56, 0.42, 0.04], [0.34, 0.86, 0.04], [0.3, 1.06, 0.04], [0.52, 1.1, 0.04]], 0.08, ink(IRON)); h.block([-0.3, 0.97, 0.04], [0.32, 0.14, 0.08], ink(DARK)); plate_round(h, [-0.1, 0.36, 0.12], 0.13, 0.05, ink(BRASS)); }
        "dam" => { let s = c.or(0, "#c4c0b4"); for i in 0..8 { let (a, b) = (PI * (0.12 + 0.095 * i as f32), PI * (0.12 + 0.095 * (i + 1) as f32)); let on = |a: f32, r: f32, y: f32| [a.cos() * r, y, a.sin() * r * 0.7 - 0.4]; let m = (a + b) * 0.5; h.face(&[on(a, 1.0, 0.0), on(b, 1.0, 0.0), on(b, 0.86, 0.86), on(a, 0.86, 0.86)], shade(s, 0.86 + 0.14 * m.sin()), [m.cos(), 0.1, m.sin()]); h.face(&[on(a, 0.86, 0.86), on(b, 0.86, 0.86), on(b, 0.72, 0.86), on(a, 0.72, 0.86)], shade(s, 1.12), UP); h.face(&[on(a, 0.74, 0.74), on(b, 0.74, 0.74), [0.0, 0.74, -0.7]], ink("#5d9fc4"), UP); } for x in [-0.2, 0.2] { h.face(&[[x - 0.08, 0.6, 0.28], [x + 0.08, 0.6, 0.28], [x + 0.12, 0.0, 0.42], [x - 0.12, 0.0, 0.42]], ink(WHITE), HERE); } for s2 in [-1.0f32, 1.0] { rock(h, [s2 * 0.98, 0.0, -0.3], 0.4, 1.0, ink("#7d8a55"), 4 + s2 as i32); } }
        "price_tag" => { h.within([0.0; 3], 0.0, |h| { slab(h, &[[-0.7, 0.34], [0.3, 0.1], [0.74, 0.44], [0.62, 0.96], [-0.52, 1.06]], [-0.06, 0.06], c.or(0, CREAM)); hoop(h, [0.46, 0.52], [0.07, 0.13], [0.06, 0.1], c.or(1, IRON)); h.bars(&[[0.5, 0.56, 0.08], [0.86, 0.9, 0.05], [0.7, 1.3, 0.0]], 0.05, c.or(2, RED)); arc(h, [-0.2, 0.68], [0.12, 0.2], [0.0, 3.4], [0.06, 0.1], ink(DARK)); h.bar([-0.36, 0.66, 0.09], [-0.36, 0.38, 0.09], 0.08, ink(DARK)); h.bar([-0.48, 0.38, 0.09], [-0.02, 0.38, 0.09], 0.08, ink(DARK)); h.bar([-0.48, 0.56, 0.09], [-0.12, 0.56, 0.09], 0.07, ink(DARK)); }); }
        "coins_up" => for (x, n) in [(-0.56, 2), (0.0, 5), (0.56, 9)] { for i in 0..n { h.drum([x, 0.13 * i as f32, 0.0], 0.27, 0.27, 0.11, 12, shade(c.or(0, GOLD), 0.94), Some(c.or(0, GOLD))); } h.disc([x, 0.13 * n as f32, 0.0], 0.16, 10, UP, c.or(1, "#c9921e")); },
        "bowl_empty" => { h.turned([0.0; 3], &[[0.26, 0.0], [0.52, 0.2], [0.66, 0.46], [0.6, 0.46]], 12, c.or(0, "#a8623a")); h.disc([0.0, 0.42, 0.0], 0.58, 12, UP, ink("#4a2e20")); h.bar([0.1, 0.5, 0.1], [0.8, 0.86, -0.1], 0.08, c.or(1, OAK)); egg(h, [0.0, 0.47, 0.14], 0.16, 0.06, c.or(1, OAK)); }
        "fields_small" => { let cols = [c.or(0, "#d9b84e"), c.or(1, LEAF), c.or(2, "#8f7650"), c.or(0, "#d9b84e"), ink("#b9c46a"), c.or(1, LEAF)]; for (i, k) in cols.into_iter().enumerate() { let (x, z) = (-0.52 + 0.52 * (i % 3) as f32, -0.34 + 0.68 * (i / 3) as f32); h.capped([x, 0.0, z], [0.49, 0.64, 0.12], ink("#6d5338"), k); } for x in [-0.26, 0.26] { for z in [-0.5, -0.1, 0.3] { ball(h, [x, 0.2, z], 0.1, ink(GREEN)); } } }
        "hills" => { for (x, z, r, t, k) in [(-0.4, -0.1, 0.62, 0.8, 0), (0.42, -0.2, 0.66, 1.16, 1), (0.05, 0.36, 0.5, 0.46, 0)] { h.turned([x, 0.0, z], &[[r, 0.0], [r * 0.72, t * 0.36], [r * 0.28, t * 0.8], [0.0, t]], 8, c.or(k, if k == 0 { "#8fae5a" } else { "#a39a7e" })); } h.turned([0.42, 0.0, -0.2], &[[0.235, 0.86], [0.18, 0.95], [0.0, 1.18]], 8, c.or(2, WHITE)); }
        "slope" => { h.cut(&[[-0.8, 0.0], [0.8, 0.0], [0.8, 1.0]], -0.4, 0.4, c.or(1, "#a3917a"), c.or(0, LEAF)); h.bar([0.5, 0.86, 0.0], [-0.1, 0.5, 0.0], 0.11, c.or(2, RED)); h.bar([-0.1, 0.52, 0.0], [0.12, 0.44, 0.0], 0.11, c.or(2, RED)); h.bar([-0.1, 0.52, 0.0], [0.02, 0.72, 0.0], 0.11, c.or(2, RED)); }
        "suitcase" => { h.soft([0.0; 3], [1.16, 0.4, 0.8], 0.07, c.or(0, "#9a6a3c")); arc(h, [0.0, 0.8], [0.15, 0.24], [0.0, PI], [-0.06, 0.06], ink(DARK)); for x in [-0.36, 0.36] { h.block([x, 0.0, 0.0], [0.12, 0.43, 0.81], shade(c.or(0, "#9a6a3c"), 0.66)); } plate_round(h, [0.08, 0.42, 0.25], 0.13, 0.04, c.or(1, BLUE)); }
        "purse" => { h.turned([0.0; 3], &[[0.3, 0.0], [0.5, 0.2], [0.46, 0.5], [0.16, 0.78]], 9, c.or(0, "#9a5a3a")); h.turned([0.0, 0.76, 0.0], &[[0.18, 0.0], [0.18, 0.08]], 9, c.or(1, GOLD)); h.turned([0.0, 0.84, 0.0], &[[0.15, 0.0], [0.34, 0.24]], 9, shade(c.or(0, "#9a5a3a"), 1.1)); for (x, z) in [(0.54, 0.34), (0.3, 0.56)] { h.drum([x, 0.0, z], 0.2, 0.2, 0.09, 11, c.or(1, GOLD), Some(shade(c.or(1, GOLD), 1.1))); } }
        "thermometer" => { h.within([0.0; 3], 0.0, |h| { ball(h, [0.0, 0.22, 0.0], 0.24, c.or(0, RED)); h.drum([0.0, 0.34, 0.0], 0.13, 0.13, 1.0, 10, c.or(1, "#e4edec"), None); h.dome([0.0, 1.34, 0.0], 0.13, 0.12, 10, c.or(1, "#e4edec")); oblong(h, [-0.06, 0.06], [0.36, 0.96], 0.15, c.or(0, RED)); for y in [0.56, 0.76, 0.96, 1.16] { h.bar([0.2, y, 0.0], [0.4, y, 0.0], 0.06, ink(DARK)); } }); }
        "rain" | "snow" => { for (p, r) in [([-0.42, 0.86, 0.0], 0.3), ([0.0, 0.98, 0.0], 0.4), ([0.44, 0.88, 0.0], 0.3), ([0.0, 0.82, 0.2], 0.3)] { ball(h, p, r, c.or(0, if what == "rain" { "#8d9aa8" } else { "#c3ccd4" })); } for (i, x) in [-0.46f32, -0.12, 0.22, 0.52].into_iter().enumerate() { let y = 0.36 - 0.16 * (i % 2) as f32; if what == "rain" { h.bar([x, y + 0.14, 0.1], [x - 0.12, y - 0.16, 0.1], 0.09, c.or(1, "#4f93c4")); } else { ball(h, [x, y, 0.1], 0.1, c.or(1, WHITE)); } } }
        "twins" => for (x, k) in [(-0.4, 0), (0.42, 1)] { let w = c.or(k, if k == 0 { CREAM } else { "#c9d5dc" }); h.block([x, 0.0, 0.0], [0.6, 0.6, 0.56], w); h.turned([x, 0.56, 0.0], &[[0.5, 0.0], [0.0, 0.46]], 4, if k == 0 { ink("#b5533a") } else { ink("#5b83ab") }); oblong(h, [x - 0.09, x + 0.09], [0.0, 0.32], 0.31, ink(DARK)); },
        // ---- news and reckoning
        "telegraph" => { h.block([0.0; 3], [1.3, 0.76, 0.16], c.or(0, OAK)); h.bar([-0.5, 0.36, 0.1], [0.36, 0.42, 0.1], 0.1, c.or(1, BRASS)); h.drum([-0.5, 0.42, 0.1], 0.16, 0.14, 0.12, 9, ink(BLACK), Some(ink(BLACK))); h.block([-0.02, 0.16, 0.1], [0.12, 0.2, 0.22], c.or(1, BRASS)); for z in [-0.2, 0.12] { h.tube([0.3, 0.32, z - 0.1], [0.3, 0.32, z + 0.1], 0.14, 0.14, 10, c.or(2, "#c8713f"), Some(ink(IRON))); } h.drum([-0.4, 0.16, -0.24], 0.07, 0.07, 0.16, 7, c.or(1, BRASS), Some(c.or(1, BRASS))); }
        "telephone" => { let b = c.or(0, BLACK); h.turned([0.0; 3], &[[0.5, 0.0], [0.46, 0.1], [0.3, 0.4], [0.26, 0.5]], 4, b); h.disc([0.0, 0.26, 0.36], 0.2, 12, [0.0, 0.6, 1.0], c.or(1, BRASS)); h.disc([0.0, 0.275, 0.375], 0.09, 10, [0.0, 0.6, 1.0], ink(PAPER)); h.bar([-0.5, 0.64, 0.0], [0.5, 0.64, 0.0], 0.13, b); for x in [-0.54, 0.54] { h.drum([x, 0.44, 0.0], 0.17, 0.13, 0.22, 9, b, Some(b)); } }
        "horn" => { h.block([0.0; 3], [0.84, 0.76, 0.32], c.or(0, OAK)); h.drum([0.0, 0.32, 0.0], 0.34, 0.34, 0.05, 14, ink(BLACK), Some(ink("#3a3a3e"))); h.disc([0.0, 0.38, 0.0], 0.1, 8, UP, ink(RED)); h.bar([0.3, 0.36, -0.2], [0.3, 0.72, -0.3], 0.07, c.or(1, BRASS)); h.tube([0.3, 0.72, -0.3], [0.0, 0.94, 0.0], 0.05, 0.16, 9, c.or(1, BRASS), None); h.tube([0.0, 0.94, 0.0], [-0.34, 1.14, 0.36], 0.16, 0.48, 12, c.or(1, BRASS), Some(shade(c.or(1, BRASS), 0.55))); }
        "camera" => { h.soft([0.0, 0.1, 0.0], [1.1, 0.42, 0.7], 0.05, c.or(0, BLACK)); h.block([0.0, 0.34, 0.215], [1.1, 0.02, 0.24], c.or(1, "#8a5a34")); h.block([0.0, 0.8, 0.0], [0.4, 0.34, 0.14], ink(STEEL)); h.tube([0.0, 0.44, 0.2], [0.0, 0.44, 0.46], 0.26, 0.24, 13, ink(STEEL), Some(ink(IRON))); h.disc([0.0, 0.44, 0.475], 0.16, 12, HERE, c.or(2, "#4f7a9f")); h.drum([0.4, 0.8, 0.0], 0.09, 0.09, 0.08, 8, ink(STEEL), Some(ink(STEEL))); }
        "film" => { plate_round(h, [0.0, 0.62, 0.1], 0.6, 0.2, c.or(0, STEEL)); for i in 0..5 { let a = TAU * i as f32 / 5.0 + 0.3; h.disc([a.cos() * 0.36, 0.62 + a.sin() * 0.36, 0.115], 0.15, 9, HERE, ink(DARK)); } h.disc([0.0, 0.62, 0.115], 0.09, 8, HERE, ink(DARK)); h.sheet(&[[0.2, 0.0, 0.12], [1.05, 0.0, 0.3], [1.05, 0.26, 0.3], [0.2, 0.26, 0.12]], c.or(1, "#4b4038"), HERE); for i in 0..4 { let x = 0.34 + 0.18 * i as f32; let z = 0.13 + 0.21 * (x - 0.2); oblong(h, [x, x + 0.1], [0.07, 0.19], z + 0.03, ink(CREAM)); } }
        "valve" => { for x in [-0.16, 0.0, 0.16] { h.bar([x, 0.0, 0.0], [x, 0.18, 0.0], 0.06, ink(STEEL)); } h.drum([0.0, 0.16, 0.0], 0.3, 0.3, 0.26, 12, c.or(1, "#5a3a2a"), Some(c.or(1, "#5a3a2a"))); h.turned([0.0, 0.42, 0.0], &[[0.26, 0.0], [0.3, 0.12], [0.3, 0.72], [0.18, 0.88], [0.06, 0.92], [0.05, 1.02], [0.0, 1.05]], 12, c.or(0, "#cfe3e2")); oblong(h, [-0.13, 0.13], [0.54, 1.02], 0.31, ink("#7d868e")); h.bars(&[[-0.05, 0.6, 0.33], [0.0, 0.96, 0.33], [0.05, 0.6, 0.33]], 0.06, glow(ink("#ff8a2c"))); }
        "wafer" => { h.within([0.0, 0.0, 0.0], 0.0, |h| { plate_round(h, [0.0, 0.62, 0.05], 0.62, 0.08, c.or(0, "#8f8fb0")); for i in -3..=3i32 { for j in -3..=3i32 { if i * i + j * j < 13 { let (x, y) = (0.165 * i as f32, 0.62 + 0.165 * j as f32); oblong(h, [x - 0.07, x + 0.07], [y - 0.07, y + 0.07], 0.06, shade(c.or(1, "#b58fd0"), 0.86 + 0.12 * ((i + 2 * j).rem_euclid(3)) as f32)); } } } }); }
        "boule" => { h.tube([-0.5, 0.36, 0.0], [0.62, 0.36, 0.0], 0.36, 0.36, 14, c.or(0, "#6d7280"), Some(c.or(1, "#a5acbb"))); h.tube([-0.5, 0.36, 0.0], [-0.9, 0.36, 0.0], 0.36, 0.05, 14, shade(c.or(0, "#6d7280"), 1.1), None); h.within([0.86, 0.0, 0.2], 0.9, |h| plate_round(h, [0.0, 0.36, 0.0], 0.36, 0.05, c.or(1, "#a5acbb"))); }
        "transistor" => { for x in [-0.2, 0.0, 0.2] { h.bar([x, 0.0, 0.0], [x, 0.56, 0.0], 0.07, ink(STEEL)); } h.drum([0.0, 0.54, 0.0], 0.38, 0.38, 0.1, 12, c.or(1, STEEL), Some(c.or(1, STEEL))); h.drum([0.0, 0.62, 0.0], 0.31, 0.31, 0.46, 12, c.or(0, "#4a4b52"), Some(shade(c.or(0, "#4a4b52"), 1.3))); }
        "chip" => chip(h, 0.42, c.or(0, BLACK), c.or(1, "#55565e"), c.or(2, GOLD)),
        "chips" => { h.block([0.0; 3], [1.5, 0.56, 0.08], c.or(0, "#2f7a4f")); for x in [-0.5, -0.17, 0.17, 0.5] { h.block([x, 0.08, -0.04], [0.26, 0.38, 0.1], c.or(1, BLACK)); } for i in 0..9 { h.block([-0.64 + 0.16 * i as f32, 0.08, 0.24], [0.1, 0.08, 0.02], c.or(2, GOLD)); } }
        "ai_chip" => { chip(h, 0.46, c.or(0, "#3a3f4a"), glow(c.or(1, "#6fd3e8")), c.or(2, GOLD)); for (x, y, k) in [(0.0, 0.9, 0.26), (0.44, 1.1, 0.16), (-0.4, 1.06, 0.18f32)] { for a in [0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2] { blade(h, [x, y, 0.1], [x + a.cos() * k, y + a.sin() * k, 0.1], k * 0.5, glow(c.or(1, "#6fd3e8"))); } } }
        "radio" => { let w = c.or(0, "#a8642f"); h.soft([0.0; 3], [1.14, 0.46, 0.8], 0.1, w); plate_round(h, [-0.22, 0.42, 0.25], 0.26, 0.03, c.or(1, "#d9c08a")); for y in [0.3, 0.42, 0.54] { h.bar([-0.44, y, 0.27], [0.0, y, 0.27], 0.035, shade(w, 0.6)); } oblong(h, [0.14, 0.48], [0.44, 0.64], 0.24, glow(ink("#ffe28a"))); for x in [0.2, 0.42] { h.tube([x, 0.24, 0.2], [x, 0.24, 0.31], 0.075, 0.075, 8, ink(BLACK), Some(ink(STEEL))); } }
        "pocket_radio" => { h.soft([0.0; 3], [0.96, 0.3, 0.64], 0.06, c.or(0, "#c4533a")); plate_round(h, [-0.2, 0.32, 0.17], 0.22, 0.02, ink(STEEL)); for y in [0.24, 0.32, 0.4] { h.bar([-0.38, y, 0.185], [-0.02, y, 0.185], 0.03, ink(DARK)); } h.disc([0.26, 0.36, 0.165], 0.13, 10, HERE, ink(CREAM)); h.bar([0.4, 0.64, 0.0], [0.66, 1.34, 0.0], 0.05, ink(STEEL)); ball(h, [0.66, 1.36, 0.0], 0.06, ink(STEEL)); }
        "television" => { let w = c.or(0, "#a8642f"); for x in [-0.36, 0.36] { h.bar([x * 1.2, 0.0, 0.1], [x, 0.26, 0.0], 0.08, shade(w, 0.7)); } h.soft([0.0, 0.24, 0.0], [1.2, 0.6, 0.86], 0.06, w); screen(h, [-0.14, 0.68], [0.38, 0.31], 0.315, c.or(1, "#7d8f96")); if c.0.len() > 2 { for (i, k) in [RED, "#5fae4e", BLUE].into_iter().enumerate() { let x = -0.48 + 0.24 * i as f32; oblong(h, [x, x + 0.22], [0.4, 0.96], 0.325, glow(ink(k))); } } for y in [0.52, 0.76] { h.disc([0.42, y, 0.32], 0.075, 8, HERE, ink(CREAM)); } for x in [-0.36, 0.36] { h.bar([0.0, 1.1, 0.0], [x, 1.5, 0.0], 0.045, ink(IRON)); } }
        "flat_screen" => { h.block([0.0; 3], [0.6, 0.36, 0.06], ink(BLACK)); h.block([0.0, 0.06, 0.0], [0.14, 0.1, 0.16], ink(BLACK)); board(h, [0.0, 0.66], [0.8, 0.46], [-0.05, 0.05], c.or(0, BLACK)); screen(h, [0.0, 0.66], [0.74, 0.4], 0.065, c.or(1, "#4f93c4")); h.face(&[[-0.74, 0.26, 0.07], [0.74, 0.26, 0.07], [0.74, 0.46, 0.07], [0.2, 0.62, 0.07], [-0.3, 0.4, 0.07], [-0.74, 0.52, 0.07]], c.or(2, "#5fae6a"), HERE); }
        "mainframe" => { for (x, i) in [(-0.52, 0), (0.0, 1), (0.52, 0)] { h.soft([x, 0.0, 0.0], [0.5, 0.56, 1.3], 0.03, if i == 0 { c.or(0, "#8fa5ad") } else { c.or(1, WHITE) }); } for x in [-0.52, 0.52] { for y in [0.98, 0.56] { plate_round(h, [x, y, 0.31], 0.17, 0.03, ink(BLACK)); h.disc([x, y, 0.32], 0.07, 8, HERE, ink(STEEL)); } } for i in 0..12 { oblong(h, [-0.16 + 0.12 * (i % 3) as f32, -0.09 + 0.12 * (i % 3) as f32], [0.5 + 0.14 * (i / 3) as f32, 0.57 + 0.14 * (i / 3) as f32], 0.3, if (i * 7) % 5 < 2 { glow(ink("#ffb347")) } else { ink(IRON) }); } }
        "computer" => { let w = c.or(0, "#ddd3bd"); h.block([0.0, 0.0, -0.1], [1.0, 0.7, 0.24], w); h.soft([0.0, 0.26, -0.12], [0.84, 0.66, 0.72], 0.06, w); screen(h, [0.0, 0.64], [0.3, 0.23], 0.225, c.or(1, "#2f4a3a")); for (y, x) in [(0.76, 0.1), (0.68, 0.0), (0.6, 0.14)] { h.bar([-0.24, y, 0.24], [x, y, 0.24], 0.035, glow(ink("#8fe08a"))); } h.block([0.0, 0.0, 0.52], [0.96, 0.32, 0.08], shade(w, 0.94)); for z in [0.44, 0.54, 0.64] { h.block([0.0, 0.08, z], [0.8, 0.06, 0.03], c.or(2, "#8d8674")); } }
        "server" => { let m = c.or(0, "#33363d"); h.block([0.0; 3], [0.84, 0.7, 1.46], m); for i in 0..6 { let y = 0.1 + 0.22 * i as f32; board(h, [0.0, y + 0.08], [0.36, 0.085], [0.35, 0.38], shade(m, 1.7)); for k in 0..3 { h.disc([-0.26 + 0.1 * k as f32, y + 0.08, 0.395], 0.035, 6, HERE, glow(if (i + k) % 3 == 0 { ink("#ffb347") } else { c.or(1, "#6fd3a0") })); } h.bar([0.06, y + 0.08, 0.39], [0.3, y + 0.08, 0.39], 0.05, m); } }
        "laptop" => { h.soft([0.0, 0.0, 0.1], [1.2, 0.8, 0.07], 0.02, c.or(0, STEEL)); h.block([0.0, 0.07, 0.02], [1.0, 0.42, 0.01], ink(BLACK)); h.block([0.0, 0.07, 0.38], [0.34, 0.18, 0.01], shade(c.or(0, STEEL), 0.8)); h.within([0.0, 0.06, -0.3], 0.0, |h| { board(h, [0.0, 0.42], [0.6, 0.4], [-0.05, 0.0], c.or(0, STEEL)); screen(h, [0.0, 0.42], [0.54, 0.34], 0.012, c.or(1, "#4f93c4")); }); }
        "mobile" => { h.soft([0.0; 3], [0.5, 0.26, 1.1], 0.05, c.or(0, "#3f444c")); h.drum([-0.16, 1.08, 0.0], 0.055, 0.045, 0.42, 7, ink(BLACK), Some(ink(BLACK))); oblong(h, [-0.18, 0.18], [0.72, 0.94], 0.14, glow(c.or(1, "#a9cf8a"))); for j in 0..4 { for i in 0..3 { oblong(h, [-0.18 + 0.13 * i as f32, -0.08 + 0.13 * i as f32], [0.12 + 0.13 * j as f32, 0.21 + 0.13 * j as f32], 0.14, ink("#c9ccd0")); } } }
        "phone" => { h.within([0.0; 3], 0.0, |h| { board(h, [0.0, 0.64], [0.35, 0.64], [-0.05, 0.05], c.or(0, BLACK)); screen(h, [0.0, 0.64], [0.31, 0.58], 0.06, c.or(1, "#4f93c4")); for j in 0..4 { for i in 0..3 { let (x, y) = (-0.19 + 0.19 * i as f32, 0.24 + 0.24 * j as f32); oblong(h, [x - 0.065, x + 0.065], [y - 0.065, y + 0.065], 0.07, ink([WHITE, "#f0c02e", "#e0662e", "#5fae6a"][(i + j * 2) % 4])); } } }); }
        "satellite" => { h.block([0.0, 0.5, 0.0], [0.4, 0.4, 0.5], c.or(1, GOLD)); for s in [-1.0f32, 1.0] { h.bar([s * 0.2, 0.75, 0.0], [s * 0.34, 0.75, 0.0], 0.06, ink(STEEL)); for i in 0..3 { let x = s * (0.46 + 0.25 * i as f32); board(h, [x, 0.75], [0.115, 0.25], [-0.02, 0.02], c.or(0, "#2b4f86")); h.bar([x - 0.11, 0.75, 0.03], [x + 0.11, 0.75, 0.03], 0.03, ink(STEEL)); } } h.tube([0.0, 0.44, 0.1], [0.0, 0.2, 0.3], 0.05, 0.27, 11, ink(WHITE), Some(ink("#c9ccd0"))); }
        "fibre" => { h.tube([-0.8, 0.24, 0.0], [0.0, 0.4, 0.0], 0.2, 0.2, 10, c.or(0, BLACK), Some(c.or(1, "#e0a030"))); for i in 0..7 { let a = i as f32 - 3.0; let y = 0.44 + 0.13 * a; h.bars(&[[-0.02, 0.4 + 0.03 * a, 0.0], [0.4, 0.42 + 0.08 * a, 0.0], [0.76, y, 0.0]], 0.05, c.or(2, "#bfe6ee")); ball(h, [0.8, y, 0.0], 0.07, glow(ink(if i % 2 == 0 { "#7fe0f5" } else { "#ffe28a" }))); } }
        "router" => { h.soft([0.0; 3], [1.24, 0.76, 0.26], 0.05, c.or(0, "#3f444c")); for i in 0..5 { h.disc([-0.46 + 0.14 * i as f32, 0.12, 0.39], 0.04, 6, HERE, glow(c.or(1, "#6fd3a0"))); } for x in [0.26, 0.44] { oblong(h, [x - 0.06, x + 0.06], [0.06, 0.18], 0.39, c.or(2, GOLD)); } for x in [-0.48, 0.0, 0.48] { h.bar([x, 0.24, -0.3], [x * 1.12, 1.0, -0.34], 0.08, ink(BLACK)); } }
        "dish" => { h.bars(&[[-0.3, 0.0, 0.1], [0.0, 0.52, 0.0], [0.3, 0.0, 0.1]], 0.1, ink(IRON)); h.tube([0.0, 0.56, -0.06], [-0.2, 0.86, 0.34], 0.12, 0.62, 13, c.or(0, WHITE), Some(shade(c.or(0, WHITE), 0.82))); h.bar([0.0, 0.6, 0.0], [-0.34, 1.02, 0.6], 0.06, ink(IRON)); ball(h, [-0.34, 1.02, 0.6], 0.09, c.or(1, RED)); }
        "mast" => { h.lattice([0.0; 3], [0.6, 0.1], 1.2, 4, 0.06, c.or(0, RED)); ball(h, [0.0, 1.28, 0.0], 0.1, c.or(0, RED)); for s in [0.0, PI] { for r in [0.26, 0.46] { arc(h, [0.0, 1.28], [r - 0.045, r + 0.045], [s - 0.7, s + 0.7], [-0.03, 0.03], c.or(1, BLUE)); } } }
        "cards" => for i in 0..3 { let (x, z) = (-0.12 + 0.12 * i as f32, 0.24 - 0.2 * i as f32); h.within([x, 0.14 * i as f32, z], 0.0, |h| { slab(h, &[[-0.68, 0.0], [0.68, 0.0], [0.68, 0.76], [-0.54, 0.76], [-0.68, 0.62]], [-0.02, 0.02], shade(c.or(0, "#ecd9a5"), 0.9 + 0.05 * i as f32)); if i == 0 { for k in 0..14 { let (u, v) = (-0.54 + 0.17 * (k % 7) as f32, 0.12 + 0.3 * (k / 7) as f32 + 0.1 * ((k * 5) % 3) as f32); oblong(h, [u, u + 0.06], [v, v + 0.12], 0.035, ink(DARK)); } } }); },
        "sheet_grid" => { board(h, [0.0, 0.6], [0.7, 0.58], [-0.04, 0.04], c.or(0, WHITE)); oblong(h, [-0.7, 0.7], [1.02, 1.18], 0.05, c.or(1, "#4e9a63")); oblong(h, [-0.7, -0.44], [0.02, 1.02], 0.05, c.or(2, "#bcdcc0")); for y in [0.22, 0.42, 0.62, 0.82] { h.bar([-0.7, y, 0.05], [0.7, y, 0.05], 0.03, ink("#9aa59c")); } for x in [-0.44, -0.06, 0.32] { h.bar([x, 0.02, 0.05], [x, 1.02, 0.05], 0.03, ink("#9aa59c")); } }
        "bar_code" => { board(h, [0.0, 0.56], [0.72, 0.46], [-0.05, 0.05], c.or(0, WHITE)); let mut x = -0.6; for w in [0.09, 0.04, 0.06, 0.12, 0.04, 0.09, 0.05, 0.1] { oblong(h, [x, x + w], [0.22, 0.92], 0.06, ink(BLACK)); x += w + 0.075; } h.bar([-0.8, 0.56, 0.12], [0.8, 0.56, 0.12], 0.05, glow(c.or(1, "#e0382e"))); }
        "web" => { let spots = [[0.0, 0.6], [-0.6, 0.95], [0.58, 1.0], [0.66, 0.3], [-0.5, 0.16], [0.06, 1.24], [0.1, 0.0]]; for s in &spots[1..] { h.bar([0.0, 0.6, 0.0], [s[0], s[1], 0.0], 0.055, c.or(1, IRON)); } for (a, b) in [(1, 5), (5, 2), (2, 3), (3, 6), (6, 4), (4, 1)] { h.bar([spots[a][0], spots[a][1], -0.02], [spots[b][0], spots[b][1], -0.02], 0.04, c.or(1, IRON)); } for (i, s) in spots.iter().enumerate() { ball(h, [s[0], s[1], 0.05], if i == 0 { 0.22 } else { 0.14 }, c.or(if i == 0 { 0 } else { 2 }, BLUE)); } }
        "speech" => { h.within([0.0; 3], 0.0, |h| { slab(h, &[[-0.7, 0.36], [0.7, 0.36], [0.76, 0.5], [0.76, 1.02], [0.66, 1.14], [-0.66, 1.14], [-0.76, 1.02], [-0.76, 0.5]], [-0.08, 0.08], c.or(0, WHITE)); slab(h, &[[-0.44, 0.02], [0.0, 0.38], [-0.42, 0.38]], [-0.08, 0.08], c.or(0, WHITE)); for x in [-0.36, 0.0, 0.36] { ball(h, [x, 0.76, 0.1], 0.12, c.or(1, BLUE)); } }); }
        // ---- signs for what has no shape of its own
        "coins" => { for (x, z, n) in [(-0.4, 0.0, 5), (0.36, -0.1, 3), (0.06, 0.42, 2)] { for i in 0..n { h.drum([x + 0.02 * (i % 2) as f32, 0.12 * i as f32, z], 0.33, 0.33, 0.1, 13, shade(c.or(0, GOLD), 0.92), Some(shade(c.or(0, GOLD), 1.08))); } h.disc([x, 0.12 * n as f32, z], 0.19, 10, UP, shade(c.or(0, GOLD), 0.8)); } }
        "scales" => { let m = c.or(0, BRASS); h.drum([0.0; 3], 0.36, 0.26, 0.12, 12, m, Some(m)); h.drum([0.0, 0.1, 0.0], 0.06, 0.06, 1.1, 8, m, None); ball(h, [0.0, 1.24, 0.0], 0.1, m); h.bar([-0.68, 1.06, 0.0], [0.68, 1.06, 0.0], 0.09, m); for x in [-0.66, 0.66] { for k in [-0.22, 0.22] { h.bar([x, 1.04, 0.0], [x + k, 0.5, 0.0], 0.035, ink(DARK)); } h.turned([x, 0.34, 0.0], &[[0.1, 0.0], [0.3, 0.16], [0.24, 0.16]], 11, shade(m, 0.9)); } }
        "gavel" => { h.block([0.1, 0.0, 0.1], [0.86, 0.6, 0.12], shade(c.or(0, "#8a5230"), 0.75)); h.bar([-0.7, 0.24, 0.3], [0.2, 0.62, 0.0], 0.11, c.or(0, "#8a5230")); h.tube([0.02, 0.98, 0.0], [0.42, 0.3, 0.0], 0.2, 0.2, 11, c.or(0, "#8a5230"), Some(shade(c.or(0, "#8a5230"), 1.25))); h.tube([0.18, 0.7, 0.0], [0.27, 0.56, 0.0], 0.22, 0.22, 11, c.or(1, BRASS), None); }
        "crown" => { let g = c.or(0, GOLD); h.turned([0.0, 0.1, 0.0], &[[0.5, 0.0], [0.52, 0.24]], 12, g); for i in 0..8 { let a = TAU * i as f32 / 8.0; let on = |a: f32, r: f32, y: f32| [a.cos() * r, y, a.sin() * r]; h.sheet(&[on(a - 0.36, 0.52, 0.34), on(a + 0.36, 0.52, 0.34), on(a, 0.6, 0.82)], g, [a.cos(), 0.0, a.sin()]); ball(h, on(a, 0.61, 0.88), 0.075, c.or(1, RED)); } h.turned([0.0, 0.3, 0.0], &[[0.44, 0.0], [0.3, 0.3], [0.0, 0.38]], 11, c.or(1, RED)); }
        "scroll" => { let p = c.or(0, PAPER); board(h, [0.0, 0.62], [0.5, 0.5], [-0.03, 0.03], p); for y in [0.08, 1.18] { h.tube([-0.62, y, 0.03], [0.62, y, 0.03], 0.11, 0.11, 9, shade(p, 0.88), Some(ink(OAK))); } for y in [0.92, 0.78, 0.64, 0.5] { h.bar([-0.34, y, 0.05], [if y < 0.55 { 0.02 } else { 0.34 }, y, 0.05], 0.045, ink("#7b7468")); } plate_round(h, [0.26, 0.36, 0.1], 0.15, 0.06, c.or(1, RED)); }
        "ballot" => { h.block([0.0; 3], [0.96, 0.7, 0.74], c.or(0, OAK)); h.block([0.0, 0.74, 0.0], [1.02, 0.76, 0.08], shade(c.or(0, OAK), 1.15)); h.block([0.0, 0.82, 0.0], [0.6, 0.12, 0.01], ink(BLACK)); board(h, [0.0, 1.08], [0.25, 0.27], [-0.02, 0.02], c.or(1, PAPER)); h.bars(&[[-0.12, 1.06, 0.04], [-0.03, 0.95, 0.04], [0.14, 1.22, 0.04]], 0.06, ink(RED)); }
        "bell" => { h.turned([0.0, 0.14, 0.0], &[[0.5, 0.0], [0.4, 0.12], [0.3, 0.6], [0.16, 0.8], [0.0, 0.84]], 12, c.or(0, GOLD)); ball(h, [0.0, 0.12, 0.0], 0.12, ink(IRON)); hoop(h, [0.0, 1.06], [0.06, 0.13], [-0.05, 0.05], c.or(0, GOLD)); }
        "key" => { hoop(h, [-0.44, 0.62], [0.14, 0.32], [-0.07, 0.07], c.or(0, GOLD)); board(h, [0.32, 0.62], [0.48, 0.075], [-0.07, 0.07], c.or(0, GOLD)); for (x, t) in [(0.5, 0.15), (0.72, 0.19)] { board(h, [x, 0.55 - t], [0.07, t], [-0.07, 0.07], c.or(0, GOLD)); } }
        "letter" => { let p = c.or(0, PAPER); board(h, [0.0, 0.5], [0.76, 0.48], [-0.05, 0.05], p); h.bars(&[[-0.74, 0.96, 0.06], [0.0, 0.42, 0.07], [0.74, 0.96, 0.06]], 0.055, shade(p, 0.6)); plate_round(h, [0.0, 0.42, 0.13], 0.14, 0.06, c.or(1, RED)); }
        "stamp_letter" => { let p = c.or(0, PAPER); board(h, [0.0, 0.5], [0.76, 0.48], [-0.05, 0.05], p); board(h, [0.5, 0.74], [0.16, 0.17], [0.05, 0.08], c.or(1, RED)); for (y, x) in [(0.44, 0.24), (0.28, 0.1)] { h.bar([-0.44, y, 0.06], [x, y, 0.06], 0.055, ink(DARK)); } }
        "hourglass" => { for y in [0.0, 1.12] { h.drum([0.0, y, 0.0], 0.4, 0.4, 0.1, 12, c.or(0, OAK), Some(shade(c.or(0, OAK), 1.1))); } h.turned([0.0, 0.1, 0.0], &[[0.32, 0.0], [0.3, 0.24], [0.05, 0.5], [0.3, 0.78], [0.32, 1.02]], 11, c.or(1, "#cfe0de")); h.turned([0.0, 0.1, 0.05], &[[0.33, 0.0], [0.3, 0.14], [0.0, 0.34]], 11, c.or(2, "#e0b050")); h.turned([0.0, 0.1, 0.05], &[[0.06, 0.52], [0.26, 0.74]], 11, c.or(2, "#e0b050")); for a in [0.8f32, 2.4, 4.2] { h.bar([a.cos() * 0.36, 0.1, a.sin() * 0.36], [a.cos() * 0.36, 1.12, a.sin() * 0.36], 0.06, c.or(0, OAK)); } }
        "cap" => { h.turned([0.0, 0.28, 0.0], &[[0.36, 0.0], [0.38, 0.34]], 10, c.or(0, "#3a3d48")); h.within([0.0, 0.62, 0.0], PI * 0.25, |h| h.block([0.0; 3], [1.06, 1.06, 0.07], c.or(0, "#3a3d48"))); h.bars(&[[0.0, 0.7, 0.0], [0.5, 0.71, 0.3], [0.52, 0.3, 0.34]], 0.05, c.or(1, GOLD)); h.drum([0.52, 0.12, 0.34], 0.1, 0.05, 0.2, 7, c.or(1, GOLD), None); }
        "aid" => { h.soft([0.0; 3], [1.1, 0.5, 0.78], 0.07, c.or(0, WHITE)); arc(h, [0.0, 0.76], [0.16, 0.25], [0.0, PI], [-0.06, 0.06], ink(DARK)); for (w, t) in [(0.09, 0.26), (0.26, 0.09)] { board(h, [0.0, 0.38], [w, t], [0.25, 0.29], c.or(1, RED)); } }
        "syringe" => { h.within([0.0; 3], 0.0, |h| { h.tube([-0.36, 0.24, 0.0], [0.2, 0.8, 0.0], 0.17, 0.17, 10, c.or(0, "#dfeaea"), Some(ink(STEEL))); h.tube([-0.36, 0.24, 0.01], [-0.06, 0.54, 0.01], 0.178, 0.178, 10, c.or(1, "#5fae6a"), None); h.tube([0.2, 0.8, 0.0], [0.44, 1.04, 0.0], 0.06, 0.06, 7, ink(STEEL), None); h.tube([0.42, 1.02, 0.0], [0.5, 1.1, 0.0], 0.2, 0.2, 9, ink(STEEL), Some(ink(WHITE))); h.tube([-0.36, 0.24, 0.0], [-0.66, -0.06, 0.0], 0.045, 0.02, 6, ink(STEEL), None); }); }
        "pills" => { h.drum([-0.3, 0.0, 0.0], 0.3, 0.3, 0.72, 12, c.or(0, "#c8752e"), None); h.turned([-0.3, 0.2, 0.0], &[[0.31, 0.0], [0.31, 0.34]], 12, ink(PAPER)); h.drum([-0.3, 0.72, 0.0], 0.33, 0.33, 0.2, 12, ink(WHITE), Some(ink(WHITE))); for (p, i) in [([0.26, 0.12, 0.3], 1), ([0.5, 0.12, 0.0], 2)] { h.tube([p[0] - 0.12, p[1], p[2]], [p[0], p[1], p[2]], 0.12, 0.12, 8, c.or(i, RED), Some(c.or(i, RED))); h.tube([p[0], p[1], p[2]], [p[0] + 0.14, p[1], p[2]], 0.12, 0.12, 8, ink(WHITE), Some(ink(WHITE))); } }
        "blister" => { board(h, [0.0, 0.5], [0.7, 0.44], [-0.03, 0.03], c.or(0, STEEL)); for j in 0..3 { for i in 0..5 { ball(h, [-0.52 + 0.26 * i as f32, 0.22 + 0.28 * j as f32, 0.04], 0.1, c.or(1, "#e58fa8")); } } }
        "microscope" => { let b = c.or(0, "#3a4252"); h.soft([0.0; 3], [0.8, 0.6, 0.14], 0.04, b); h.bars(&[[-0.3, 0.14, 0.0], [-0.4, 0.62, 0.0], [-0.12, 0.96, 0.0]], 0.13, b); h.block([0.06, 0.42, 0.0], [0.56, 0.4, 0.07], ink(IRON)); h.tube([0.16, 0.52, 0.0], [-0.1, 1.02, 0.0], 0.09, 0.12, 9, c.or(1, BRASS), None); h.tube([-0.1, 1.02, 0.0], [-0.22, 1.26, 0.0], 0.09, 0.09, 9, b, Some(b)); }
        "flask" => { h.turned([0.0; 3], &[[0.5, 0.0], [0.48, 0.08], [0.16, 0.74], [0.16, 1.02], [0.2, 1.08]], 12, c.or(1, "#d5e6e6")); h.turned([0.0, 0.0, 0.0], &[[0.51, 0.02], [0.49, 0.1], [0.32, 0.46]], 12, c.or(0, "#5fae6a")); for (p, r) in [([0.05, 1.22, 0.0], 0.09), ([-0.1, 1.38, 0.0], 0.07)] { ball(h, p, r, c.or(0, "#5fae6a")); } }
        "retort" => { h.bars(&[[-0.5, 0.0, 0.0], [-0.24, 0.4, 0.0], [0.02, 0.0, 0.0]], 0.07, ink(IRON)); ball(h, [-0.24, 0.72, 0.0], 0.36, c.or(1, "#d5e6e6")); h.turned([-0.24, 0.72, 0.0], &[[0.0, -0.365], [0.26, -0.255], [0.365, 0.0]], 8, c.or(0, "#e0a030")); h.bars(&[[-0.1, 1.02, 0.0], [0.3, 0.9, 0.0], [0.66, 0.44, 0.0]], 0.11, c.or(1, "#d5e6e6")); h.turned([0.66, 0.0, 0.0], &[[0.18, 0.0], [0.18, 0.34]], 9, c.or(0, "#e0a030")); h.disc([0.66, 0.35, 0.0], 0.17, 9, UP, c.or(0, "#e0a030")); flame(h, [-0.24, 0.0, 0.1], 0.32); }
        "heart" => { let r = c.or(0, "#c8402e"); let line: Vec<[f32; 2]> = (0..18).map(|i| { let t = TAU * i as f32 / 18.0; [0.045 * 16.0 * t.sin().powi(3), 0.62 + 0.043 * (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos())] }).rev().collect(); slab(h, &line, [-0.13, 0.13], r); if c.0.len() > 1 { h.bars(&[[-0.6, 0.62, 0.16], [-0.24, 0.62, 0.16], [-0.1, 0.9, 0.16], [0.08, 0.36, 0.16], [0.2, 0.62, 0.16], [0.58, 0.62, 0.16]], 0.07, c.or(1, WHITE)); } }
        "home" => { let w = c.or(0, CREAM); h.block([0.0; 3], [1.0, 0.8, 0.62], w); for s in [-1.0f32, 1.0] { h.sheet(&[[s * 0.62, 0.52, 0.5], [s * 0.62, 0.52, -0.5], [0.0, 1.14, -0.5], [0.0, 1.14, 0.5]], c.or(1, "#b5533a"), [s, 1.0, 0.0]); } h.face(&[[-0.5, 0.62, 0.4], [0.5, 0.62, 0.4], [0.0, 1.1, 0.4]], w, HERE); oblong(h, [-0.13, 0.13], [0.0, 0.4], 0.41, c.or(2, "#5a6b4a")); h.disc([0.0, 0.72, 0.42], 0.1, 8, HERE, glow(ink("#ffe28a"))); h.block([0.32, 0.8, -0.2], [0.16, 0.16, 0.44], c.or(1, "#b5533a")); }
        "warm_home" => { let w = c.or(0, "#e8c04a"); board(h, [0.0, 0.38], [0.56, 0.38], [-0.3, 0.3], w); slab(h, &[[-0.76, 0.7], [0.76, 0.7], [0.0, 1.34]], [-0.36, 0.36], w); board(h, [0.0, 0.36], [0.42, 0.34], [0.3, 0.34], c.or(1, CREAM)); slab(h, &[[-0.5, 0.78], [0.5, 0.78], [0.0, 1.18]], [0.36, 0.4], c.or(1, CREAM)); flame(h, [0.0, 0.12, 0.4], 0.56); }
        "sun" => { let y = glow(c.or(0, "#f5b82e")); plate_round(h, [0.0, 0.7, 0.1], 0.36, 0.2, y); for i in 0..8 { let a = TAU * i as f32 / 8.0; h.bar([a.cos() * 0.48, 0.7 + a.sin() * 0.48, 0.0], [a.cos() * 0.7, 0.7 + a.sin() * 0.7, 0.0], 0.12, y); } }
        "fire" => { for (a, b) in [([-0.6, 0.12, 0.2], [0.5, 0.2, -0.1]), ([0.6, 0.12, 0.2], [-0.5, 0.2, -0.1])] { h.tube(a, b, 0.13, 0.12, 8, ink("#7a5638"), Some(ink("#dcb27a"))); } flame(h, [0.0, 0.22, 0.05], 1.1); }
        "drop" => { h.turned([0.0; 3], &[[0.0, 0.0], [0.3, 0.1], [0.44, 0.4], [0.3, 0.74], [0.0, 1.26]], 12, c.or(0, "#4f93c4")); h.bar([-0.24, 0.34, 0.38], [-0.2, 0.6, 0.34], 0.08, c.or(1, WHITE)); }
        "tap" => { let m = c.or(0, BRASS); h.tube([-0.66, 0.86, 0.0], [0.2, 0.86, 0.0], 0.15, 0.15, 10, m, Some(m)); h.tube([-0.66, 0.86, 0.0], [-0.56, 0.86, 0.0], 0.28, 0.28, 11, shade(m, 0.85), Some(m)); h.bars(&[[0.16, 0.86, 0.0], [0.34, 0.8, 0.0], [0.38, 0.54, 0.0]], 0.24, m); h.drum([-0.1, 0.98, 0.0], 0.06, 0.06, 0.2, 7, m, None); h.block([-0.1, 1.16, 0.0], [0.5, 0.12, 0.1], c.or(2, RED)); h.turned([0.38, 0.02, 0.0], &[[0.0, 0.0], [0.12, 0.05], [0.15, 0.16], [0.0, 0.42]], 9, c.or(1, "#4f93c4")); }
        "note" => { let b = c.or(0, "#3a4252"); for (x, y) in [(-0.4, 0.2), (0.4, 0.34)] { h.tube([x - 0.05, y - 0.02, 0.0], [x + 0.05, y + 0.02, 0.0], 0.2, 0.2, 10, b, Some(b)); board(h, [x + 0.15, y + 0.42], [0.05, 0.44], [-0.05, 0.05], b); } h.bar([-0.28, 1.04, 0.0], [0.58, 1.18, 0.0], 0.2, b); }
        "mask" => { let f = c.or(0, "#f0d9a8"); slab(h, &[[0.0, 0.04], [0.36, 0.3], [0.5, 0.72], [0.46, 1.1], [0.0, 1.2], [-0.46, 1.1], [-0.5, 0.72], [-0.36, 0.3]], [-0.08, 0.08], f); for s in [-1.0f32, 1.0] { arc(h, [s * 0.22, 0.74], [0.07, 0.16], [0.3, 2.84], [0.08, 0.13], ink(DARK)); } arc(h, [0.0, 0.52], [0.16, 0.28], [PI + 0.2, TAU - 0.2], [0.08, 0.13], c.or(1, RED)); for s in [-1.0f32, 1.0] { h.bar([s * 0.48, 0.8, 0.0], [s * 0.74, 0.3, -0.05], 0.09, c.or(1, RED)); } }
        "anchor" => { let m = c.or(0, "#46566a"); hoop(h, [0.0, 1.22], [0.08, 0.18], [-0.06, 0.06], m); board(h, [0.0, 0.58], [0.075, 0.5], [-0.07, 0.07], m); board(h, [0.0, 0.88], [0.32, 0.065], [-0.06, 0.06], c.or(1, OAK)); arc(h, [0.0, 0.56], [0.42, 0.57], [PI + 0.15, TAU - 0.15], [-0.07, 0.07], m); for s in [-1.0f32, 1.0] { let mut l = [[s * 0.3, 0.42], [s * 0.7, 0.44], [s * 0.54, 0.74]]; if s < 0.0 { l.reverse(); } slab(h, &l, [-0.07, 0.07], m); } }
        "steering" => { hoop(h, [0.0, 0.6], [0.46, 0.6], [-0.07, 0.07], c.or(0, BLACK)); plate_round(h, [0.0, 0.6, 0.08], 0.17, 0.12, c.or(1, STEEL)); for a in [0.0f32, PI, -FRAC_PI_2] { h.bar([a.cos() * 0.1, 0.6 + a.sin() * 0.1, 0.0], [a.cos() * 0.5, 0.6 + a.sin() * 0.5, 0.0], 0.12, c.or(1, STEEL)); } }
        "scissors" => { for s in [-1.0f32, 1.0] { hoop(h, [s * 0.3, 0.2], [0.11, 0.22], [-0.05, 0.05], c.or(1, RED)); h.bar([s * 0.22, 0.38, 0.02 * s], [-s * 0.26, 1.3, 0.02 * s], 0.12, c.or(0, STEEL)); } plate_round(h, [0.0, 0.8, 0.1], 0.07, 0.04, ink(DARK)); }
        "trowel" => { for (i, y) in [0.0, 0.27].into_iter().enumerate() { for x in [-0.4, 0.3] { h.block([x + 0.1 * i as f32, y, 0.0], [0.64, 0.4, 0.23], c.or(1, RED)); } } h.sheet(&[[-0.6, 0.56, 0.0], [-0.14, 0.58, 0.28], [0.2, 0.62, 0.0], [-0.14, 0.58, -0.28]], ink(STEEL), UP); h.bars(&[[0.16, 0.62, 0.0], [0.36, 0.82, 0.0], [0.44, 0.82, 0.0]], 0.07, ink(IRON)); h.tube([0.42, 0.82, 0.0], [0.86, 0.94, 0.0], 0.09, 0.08, 8, c.or(0, OAK), Some(c.or(0, OAK))); }
        "anvil" => { let m = c.or(0, IRON); h.drum([0.0; 3], 0.42, 0.38, 0.4, 10, ink("#8a6238"), Some(ink("#c39a62"))); h.block([0.0, 0.4, 0.0], [0.56, 0.4, 0.1], m); h.block([0.0, 0.5, 0.0], [0.3, 0.26, 0.18], m); h.capped([0.1, 0.66, 0.0], [0.84, 0.36, 0.22], m, shade(m, 1.4)); h.tube([-0.3, 0.77, 0.0], [-0.78, 0.84, 0.0], 0.14, 0.02, 8, shade(m, 1.1), None); h.block([0.18, 0.88, 0.0], [0.4, 0.12, 0.08], glow(ink("#f08a2c"))); }
        "pick" => { h.bar([-0.5, 0.0, 0.05], [0.44, 1.16, 0.05], 0.12, c.or(0, OAK)); arc(h, [-0.06, 0.62], [0.68, 0.84], [0.0, 1.5], [-0.02, 0.12], c.or(1, IRON)); h.bar([0.5, 0.0, -0.1], [-0.3, 0.92, -0.1], 0.1, c.or(0, OAK)); slab(h, &[[-0.62, 0.92], [-0.28, 0.74], [-0.12, 0.98], [-0.36, 1.3], [-0.6, 1.26]], [-0.14, -0.08], ink(STEEL)); }
        "shovel" => { h.bar([-0.4, 1.3, 0.0], [0.14, 0.6, 0.0], 0.11, c.or(0, OAK)); slab(h, &[[0.0, 0.56], [0.26, 0.06], [0.62, -0.04], [0.56, 0.34], [0.24, 0.76]], [-0.05, 0.05], c.or(1, IRON)); h.bar([-0.56, 1.2, 0.0], [-0.26, 1.42, 0.0], 0.11, c.or(0, OAK)); }
        "scythe" => { h.bars(&[[0.44, 0.0, 0.0], [0.2, 0.7, 0.0], [0.26, 1.36, 0.0]], 0.1, c.or(0, OAK)); arc(h, [0.1, 0.62], [0.66, 0.82], [1.36, 3.1], [-0.03, 0.03], c.or(1, STEEL)); h.bar([0.2, 0.7, 0.0], [0.0, 0.76, 0.06], 0.08, c.or(0, OAK)); }
        "saw" => { slab(h, &[[-0.7, 0.36], [0.4, 0.2], [0.42, 0.74], [-0.7, 0.56]], [-0.03, 0.03], c.or(1, STEEL)); for i in 0..6 { let x = -0.6 + 0.17 * i as f32; slab(h, &[[x, 0.26], [x + 0.1, 0.24], [x + 0.05, 0.36]], [-0.03, 0.03], c.or(1, STEEL)); } slab(h, &[[0.34, 0.2], [0.72, 0.12], [0.86, 0.34], [0.74, 0.76], [0.4, 0.8]], [-0.07, 0.07], c.or(0, OAK)); h.disc([0.6, 0.45, 0.08], 0.11, 8, HERE, ink(DARK)); }
        "ledger" => { h.within([0.0; 3], 0.0, |h| { h.block([0.0; 3], [1.0, 1.2, 0.06], c.or(0, "#7a3b34")); h.block([0.02, 0.06, 0.0], [0.92, 1.12, 0.16], ink(PAPER)); h.block([0.0, 0.22, 0.0], [1.0, 1.2, 0.06], c.or(0, "#7a3b34")); h.block([0.06, 0.28, -0.12], [0.5, 0.4, 0.02], ink(PAPER)); }); h.tube([-0.1, 0.32, 0.36], [0.56, 1.14, -0.1], 0.03, 0.05, 6, ink(DARK), None); for s in [-0.16f32, 0.16] { h.sheet(&[[0.1, 0.56, 0.2], [0.24 + s, 0.86 - s * 0.6, 0.05], [0.62, 1.24, -0.14]], c.or(1, WHITE), HERE); } }
        "briefcase" => { h.soft([0.0; 3], [1.2, 0.36, 0.8], 0.06, c.or(0, "#8a5a34")); arc(h, [0.0, 0.8], [0.14, 0.23], [0.0, PI], [-0.06, 0.06], c.or(1, DARK)); h.block([0.0, 0.42, 0.0], [1.22, 0.38, 0.05], shade(c.or(0, "#8a5a34"), 0.7)); for x in [-0.34, 0.34] { h.block([x, 0.36, 0.19], [0.13, 0.05, 0.17], ink(BRASS)); } }
        "dividers" => { h.sheet(&[[-0.8, 0.02, 0.5], [0.7, 0.02, 0.5], [0.7, 0.02, -0.4], [-0.8, 0.02, -0.4]], c.or(1, "#5b83ab"), UP); h.turned([-0.1, 0.03, 0.1], &[[0.3, 0.0], [0.34, 0.01]], 14, ink(WHITE)); for s in [-1.0f32, 1.0] { h.tube([0.0, 1.16, 0.0], [s * 0.36, 0.06, 0.1], 0.08, 0.03, 7, c.or(0, STEEL), None); } ball(h, [0.0, 1.2, 0.0], 0.12, c.or(0, BRASS)); }
        "blackboard" => { let w = c.or(0, OAK); for x in [-0.46, 0.46] { h.bar([x * 1.3, 0.0, 0.1], [x * 0.8, 1.3, -0.1], 0.09, w); } board(h, [0.0, 0.74], [0.74, 0.46], [-0.02, 0.06], w); board(h, [0.0, 0.74], [0.66, 0.38], [0.06, 0.08], c.or(1, "#38543f")); h.bars(&[[-0.46, 0.62, 0.1], [-0.34, 0.94, 0.1], [-0.2, 0.62, 0.1]], 0.05, ink(WHITE)); h.bar([-0.4, 0.74, 0.1], [-0.27, 0.74, 0.1], 0.045, ink(WHITE)); for y in [0.86, 0.66] { h.bar([0.04, y, 0.1], [0.46, y, 0.1], 0.05, ink(WHITE)); } }
        "palette" => { let l: Vec<[f32; 2]> = (0..14).map(|i| { let a = TAU * i as f32 / 14.0; [a.cos() * 0.7, 0.6 + a.sin() * 0.5] }).collect(); slab(h, &l, [-0.05, 0.05], c.or(0, "#c99a5a")); for (i, k) in [RED, "#f0c02e", BLUE, GREEN, WHITE].into_iter().enumerate() { let a = 0.5 + 0.66 * i as f32; plate_round(h, [a.cos() * 0.46, 0.6 + a.sin() * 0.3, 0.1], 0.13, 0.05, ink(k)); } h.disc([0.32, 0.36, 0.06], 0.1, 9, HERE, ink(DARK)); h.bar([-0.7, 0.1, 0.16], [0.1, 0.6, 0.2], 0.06, ink(OAK)); }
        "broom" => { h.turned([-0.22, 0.0, 0.0], &[[0.28, 0.0], [0.38, 0.5]], 11, c.or(0, STEEL)); h.disc([-0.22, 0.46, 0.0], 0.35, 11, UP, c.or(1, "#5b93bd")); arc(h, [-0.22, 0.5], [0.35, 0.41], [0.2, 2.94], [-0.03, 0.03], ink(IRON)); h.bar([0.56, 0.42, 0.1], [0.28, 1.5, 0.0], 0.08, ink(OAK)); h.turned([0.6, 0.0, 0.12], &[[0.3, 0.0], [0.1, 0.48]], 8, c.or(2, STRAW)); }
        "till" => { h.soft([0.0; 3], [1.06, 0.76, 0.34], 0.04, c.or(0, BRASS)); h.soft([0.0, 0.32, -0.12], [0.94, 0.5, 0.5], 0.12, c.or(0, BRASS)); board(h, [0.0, 0.98], [0.32, 0.17], [-0.2, -0.08], c.or(1, PAPER)); for j in 0..2 { for i in 0..5 { h.drum([-0.34 + 0.17 * i as f32, 0.36 + 0.14 * j as f32, 0.2 - 0.1 * j as f32], 0.055, 0.055, 0.08, 6, ink(WHITE), Some(ink(WHITE))); } } oblong(h, [-0.42, 0.42], [0.06, 0.26], 0.39, shade(c.or(0, BRASS), 0.7)); }
        "chain" => { let m = c.or(0, IRON); for (x, y, a) in [(-0.5, 0.3, 0.6f32), (-0.12, 0.56, -0.3), (0.34, 0.8, 0.6)] { h.within([x, y, 0.0], a, |h| hoop(h, [0.0, 0.0], [0.16, 0.3], [-0.06, 0.06], m)); } if c.0.len() > 1 { for k in [-0.4f32, 0.0, 0.4] { h.bar([0.6, 0.3, 0.0], [0.9, 0.3 + k, 0.0], 0.06, c.or(1, GOLD)); } } }
        "shield" => { slab(h, &[[0.0, 0.0], [0.42, 0.34], [0.54, 0.8], [0.52, 1.16], [0.0, 1.26], [-0.52, 1.16], [-0.54, 0.8], [-0.42, 0.34]], [-0.1, 0.06], c.or(1, GOLD)); slab(h, &[[0.0, 0.12], [0.34, 0.4], [0.44, 0.8], [0.42, 1.06], [0.0, 1.15], [-0.42, 1.06], [-0.44, 0.8], [-0.34, 0.4]], [0.06, 0.1], c.or(0, BLUE)); }
        "helix" => { for i in 0..9 { let (y, a) = (0.08 + 0.15 * i as f32, 0.62 * i as f32); let p = |s: f32, a: f32, y: f32| [a.cos() * 0.4 * s, y, a.sin() * 0.24 * s]; h.bar(p(1.0, a, y), p(-1.0, a, y), 0.06, c.or(2, GOLD)); for (s, k) in [(1.0, 0), (-1.0, 1)] { h.tube(p(s, a, y), p(s, a + 0.62, y + 0.15), 0.09, 0.09, 7, c.or(k, BLUE), None); } } }
        "sprout" => { h.turned([0.0; 3], &[[0.54, 0.0], [0.4, 0.2], [0.0, 0.28]], 10, c.or(1, "#6d4a2e")); h.bar([0.0, 0.2, 0.0], [0.0, 0.8, 0.0], 0.09, c.or(0, "#79b04a")); blade(h, [0.0, 0.72, 0.03], [0.62, 1.16, 0.06], 0.44, c.or(0, "#79b04a")); blade(h, [0.0, 0.72, 0.03], [-0.58, 1.08, 0.06], 0.42, shade(c.or(0, "#79b04a"), 1.12)); }
        "pallet" => { for z in [-0.36, 0.0, 0.36] { h.block([0.0, 0.0, z], [1.2, 0.14, 0.13], shade(ink(OAK), 0.8)); } h.block([0.0, 0.13, 0.0], [1.3, 0.96, 0.07], ink(OAK)); for (x, y) in [(-0.32, 0.2), (0.32, 0.2), (-0.32, 0.64), (0.32, 0.64)] { h.block([x, y, 0.0], [0.6, 0.86, 0.42], shade(c.or(0, "#c39a62"), if (x > 0.0) == (y > 0.5) { 1.0 } else { 0.92 })); oblong(h, [x - 0.06, x + 0.06], [y, y + 0.42], 0.44, c.or(1, "#a67d49")); } }
        "strata" => for (i, (y, t)) in [(0.0, 0.3), (0.3, 0.2), (0.5, 0.26), (0.76, 0.16), (0.92, 0.16)].into_iter().enumerate() { let k = [c.or(0, "#7b6a5a"), c.or(1, "#2f2d30"), c.or(2, "#c9a878"), ink("#a8623a"), ink("#79a04a")][i]; h.block([0.0, y, 0.0], [1.2, 0.8, t], k); },
        "waves_under" => { for (i, k) in ["#79a04a", "#c9a878", "#8a7560"].into_iter().enumerate() { h.block([0.0, 0.62 - 0.31 * i as f32, 0.0], [1.3, 0.8, 0.31], ink(k)); } for r in [0.28, 0.52, 0.76] { arc(h, [0.0, 0.94], [r - 0.045, r + 0.045], [PI + 0.35, TAU - 0.35], [0.4, 0.45], c.or(0, RED)); } h.drum([0.0, 0.93, 0.0], 0.2, 0.14, 0.24, 9, c.or(1, IRON), Some(ink(STEEL))); }
        "bone" => {
            // Two marrow bones, one across the other.
            for (a, b, r, k) in [([-0.5, 0.2, 0.05], [0.46, 0.62, -0.12], 0.085, 0.96), ([-0.42, 0.72, 0.2], [0.5, 0.26, 0.24], 0.095, 1.04)] {
                let col = shade(c.or(0, "#ece2c8"), k);
                h.tube(a, b, r, r, 8, col, Some(col));
                for e in [a, b] { for s in [-1.0f32, 1.0] { ball(h, [e[0] + 0.05 * s, e[1] + 0.09 * s, e[2]], r * 1.35, col); } }
            }
        }
        "bones" => { board(h, [0.0, 0.64], [0.5, 0.64], [-0.04, 0.04], c.or(0, "#2b3a4f")); let b = c.or(1, "#dbe8ee"); h.bar([0.0, 0.16, 0.06], [0.0, 1.16, 0.06], 0.1, b); for (i, y) in [0.96, 0.8, 0.64, 0.48].into_iter().enumerate() { let w = 0.36 - 0.03 * i as f32; for s in [-1.0f32, 1.0] { h.bars(&[[0.0, y + 0.06, 0.06], [s * w, y, 0.06], [s * w * 0.8, y - 0.12, 0.06]], 0.06, b); } } }
        "tooth_mask" => { h.turned([0.0; 3], &[[0.12, 0.0], [0.36, 0.2], [0.4, 0.42], [0.26, 0.52]], 11, c.or(0, "#3c4a52")); h.tube([0.0, 0.46, 0.0], [0.26, 0.98, 0.0], 0.1, 0.1, 8, c.or(1, STEEL), None); h.bars(&[[0.26, 0.98, 0.0], [0.6, 1.02, 0.0], [0.74, 0.56, 0.0]], 0.13, ink(BLACK)); ball(h, [0.74, 0.36, 0.0], 0.24, c.or(2, "#8a5a44")); }
        "germ" => { ball(h, [0.0, 0.62, 0.0], 0.38, c.or(0, "#7fae4e")); for i in 0..10 { let a = TAU * i as f32 / 10.0; h.bar([a.cos() * 0.34, 0.62 + a.sin() * 0.34, 0.05], [a.cos() * 0.58, 0.62 + a.sin() * 0.58, 0.05], 0.06, c.or(0, "#7fae4e")); ball(h, [a.cos() * 0.6, 0.62 + a.sin() * 0.6, 0.05], 0.075, c.or(1, "#5b8a3a")); } for p in [[-0.12, 0.7, 0.34], [0.14, 0.54, 0.34], [0.06, 0.82, 0.3]] { ball(h, p, 0.08, c.or(1, "#5b8a3a")); } }
        "umbrella" => { h.turned([0.0, 0.62, 0.0], &[[0.72, 0.0], [0.56, 0.3], [0.28, 0.5], [0.0, 0.58]], 8, c.or(0, RED)); h.bar([0.0, 0.1, 0.0], [0.0, 1.32, 0.0], 0.07, ink(DARK)); arc(h, [0.12, 0.12], [0.08, 0.16], [PI, TAU], [-0.04, 0.04], ink(DARK)); }
        "people" => { person(h, -0.42, 0.92, c.or(1, BLUE), ink("#6d4527"), -0.12); person(h, 0.42, 0.92, c.or(2, GREEN), ink("#2d2520"), -0.12); person(h, 0.0, 1.06, c.or(0, RED), ink("#a8703a"), 0.14); }
        "person" => person(h, 0.0, 1.0, c.or(0, BLUE), c.or(1, "#6d4527"), 0.0),
        "pair" => { person(h, -0.34, 1.0, c.or(0, BLUE), ink("#6d4527"), 0.0); person(h, 0.36, 0.96, c.or(1, RED), ink("#b5803a"), 0.05); }
        "old" => { person(h, -0.1, 1.0, c.or(0, "#6b7a8a"), ink("#e8e6e0"), 0.0); h.bar([0.46, 0.0, 0.2], [0.42, 0.72, 0.2], 0.07, ink(OAK)); arc(h, [0.34, 0.72], [0.05, 0.12], [0.0, PI], [0.17, 0.23], ink(OAK)); }
        "child" => { person(h, -0.18, 0.78, c.or(0, RED), ink("#b5803a"), 0.0); hoop(h, [0.42, 0.34], [0.26, 0.34], [-0.04, 0.04], c.or(1, OAK)); }
        "house_moved" => { h.block([0.0; 3], [1.5, 0.9, 0.05], c.or(1, "#8d877f")); h.within([-0.05, 0.05, 0.0], 0.0, |h| { h.block([0.0; 3], [0.7, 0.6, 0.46], ink(CREAM)); for s in [-1.0f32, 1.0] { h.sheet(&[[s * 0.46, 0.42, 0.36], [s * 0.46, 0.42, -0.36], [0.0, 0.86, -0.36], [0.0, 0.86, 0.36]], ink("#b5533a"), [s, 1.0, 0.0]); } h.face(&[[-0.35, 0.46, 0.3], [0.35, 0.46, 0.3], [0.0, 0.8, 0.3]], ink(CREAM), HERE); }); for s in [-1.0f32, 1.0] { h.bar([-0.42, 0.1, 0.5], [0.4, 0.86, 0.5], if s > 0.0 { 0.1 } else { 0.1 }, c.or(0, RED)); } h.bar([0.42, 0.1, 0.5], [-0.42, 0.86, 0.5], 0.1, c.or(0, RED)); }
        "column" => { let s = c.or(0, "#dccfae"); h.block([0.0; 3], [0.96, 0.7, 0.12], s); h.drum([0.0, 0.12, 0.0], 0.27, 0.23, 0.9, 10, s, None); for i in 0..5 { let a = TAU * i as f32 / 10.0 + 0.3; h.bar([a.cos() * 0.27, 0.14, a.sin() * 0.27], [a.cos() * 0.23, 1.0, a.sin() * 0.23], 0.04, shade(s, 0.7)); } h.block([0.0, 1.02, 0.0], [0.8, 0.6, 0.14], s); h.block([0.0, 1.16, 0.0], [0.96, 0.7, 0.1], shade(s, 1.05)); }
        "fence_land" => { h.block([0.0; 3], [1.5, 1.1, 0.1], c.or(0, "#86ab52")); for (z, x) in [(0.5, 0.0), (-0.5, 0.0)] { for y in [0.24, 0.4] { h.bar([-0.7 + x, y, z], [0.7 + x, y, z], 0.06, c.or(1, OAK)); } } for x in [-0.7, 0.7] { for y in [0.24, 0.4] { h.bar([x, y, -0.5], [x, y, 0.5], 0.06, c.or(1, OAK)); } } for (x, z) in [(-0.7, 0.5), (0.0, 0.5), (0.7, 0.5), (-0.7, -0.5), (0.0, -0.5), (0.7, -0.5)] { h.block([x, 0.1, z], [0.1, 0.1, 0.44], c.or(1, OAK)); } for (x, z) in [(-0.2, 0.0), (0.3, -0.1)] { egg(h, [x, 0.3, z], 0.2, 0.15, ink(WHITE)); ball(h, [x + 0.2, 0.38, z + 0.05], 0.09, ink(DARK)); } }
        "barrier" => { h.block([-0.62, 0.0, 0.0], [0.22, 0.26, 0.8], ink(CREAM)); for i in 0..5 { let x = -0.5 + 0.28 * i as f32; h.bar([x, 0.62 + 0.09 * i as f32, 0.1], [x + 0.28, 0.71 + 0.09 * i as f32, 0.1], 0.13, if i % 2 == 0 { c.or(0, RED) } else { ink(WHITE) }); } h.block([0.0; 3], [1.5, 0.8, 0.05], c.or(1, "#a3967f")); }
        "road" => { let r = c.or(0, "#5a585c"); h.sheet(&[[-0.8, 0.1, 0.7], [0.8, 0.1, 0.7], [0.36, 0.1, -0.8], [-0.36, 0.1, -0.8]], r, UP); for (z0, z1) in [(0.6, 0.26), (0.1, -0.18), (-0.34, -0.62)] { h.face(&[[-0.06, 0.12, z0], [0.06, 0.12, z0], [0.05, 0.12, z1], [-0.05, 0.12, z1]], c.or(1, WHITE), UP); } for s in [-1.0f32, 1.0] { h.sheet(&[[s * 0.8, 0.09, 0.7], [s * 1.02, 0.09, 0.7], [s * 0.56, 0.09, -0.8], [s * 0.36, 0.09, -0.8]], c.or(2, "#86ab52"), UP); } }
        "track" => { h.sheet(&[[-0.9, 0.06, 0.7], [0.9, 0.06, 0.7], [0.5, 0.06, -0.8], [-0.5, 0.06, -0.8]], c.or(1, "#a39c90"), UP); for i in 0..5 { let z = 0.56 - 0.3 * i as f32; let w = 1.5 - 0.17 * i as f32; h.block([0.0, 0.08, z], [w, 0.14, 0.08], c.or(2, "#7a5638")); } for s in [-1.0f32, 1.0] { h.bar([s * 0.5, 0.2, 0.7], [s * 0.3, 0.2, -0.76], 0.09, c.or(0, STEEL)); } if c.0.len() > 3 { h.bar([0.84, 0.0, -0.2], [0.84, 1.2, -0.2], 0.09, ink(IRON)); h.bar([0.84, 1.1, -0.2], [0.0, 1.1, -0.2], 0.07, ink(IRON)); h.bar([0.0, 1.0, 0.7], [0.0, 1.0, -0.8], 0.05, c.or(3, "#c8713f")); } }
        "water_way" => { let w = c.or(0, "#5d9fc4"); h.sheet(&[[-0.7, 0.06, 0.7], [0.7, 0.06, 0.7], [0.4, 0.06, -0.8], [-0.4, 0.06, -0.8]], w, UP); for s in [-1.0f32, 1.0] { h.block([s * 0.86, 0.0, 0.3], [0.34, 0.8, 0.2], c.or(1, "#8a9a55")); h.block([s * 0.64, 0.0, -0.45], [0.34, 0.7, 0.2], c.or(1, "#8a9a55")); } for (x, z) in [(-0.2, 0.42), (0.16, 0.06), (-0.12, -0.34)] { h.bars(&[[x - 0.2, 0.09, z], [x, 0.09, z - 0.07], [x + 0.2, 0.09, z]], 0.06, ink(WHITE)); } }
        "sea" => { for (i, z) in [0.6f32, 0.2, -0.2].into_iter().enumerate() { let y = 0.12 + 0.3 * i as f32; for k in 0..4 { let x = -0.72 + 0.48 * k as f32; arc(h, [x, y], [0.0, 0.26], [0.0, PI], [z - 0.12, z + 0.12], shade(c.or(0, "#4f93c4"), 0.86 + 0.12 * i as f32)); arc(h, [x, y], [0.2, 0.28], [0.3, PI - 0.3], [z - 0.13, z + 0.13], ink(WHITE)); } } }
        "tank_line" => { for (x, y) in [(-0.8, 0.44), (0.0, 0.44)] { h.tube([x, y, 0.0], [x + 0.8, y, 0.0], 0.24, 0.24, 11, c.or(0, STEEL), None); } for x in [-0.8, 0.0, 0.8] { h.tube([x - 0.05, 0.44, 0.0], [x + 0.05, 0.44, 0.0], 0.31, 0.31, 11, shade(c.or(0, STEEL), 0.75), Some(c.or(0, STEEL))); } for x in [-0.42, 0.42] { h.block([x, 0.0, 0.0], [0.12, 0.4, 0.24], ink("#9a968c")); } h.drum([0.0, 0.7, 0.0], 0.05, 0.05, 0.24, 7, ink(IRON), None); h.turned([0.0, 0.94, 0.0], &[[0.22, 0.0], [0.24, 0.05], [0.12, 0.05]], 10, c.or(1, RED)); }
        "pylon" => { h.lattice([0.0; 3], [0.62, 0.12], 1.4, 4, 0.055, c.or(0, "#7a858c")); for y in [0.86, 1.14] { h.bar([-0.56, y, 0.0], [0.56, y, 0.0], 0.06, c.or(0, "#7a858c")); for x in [-0.52, 0.52] { h.drum([x, y - 0.17, 0.0], 0.06, 0.04, 0.15, 6, c.or(1, "#a8623a"), None); } } }
        "airway" => { h.within([0.0; 3], 0.0, |h| { h.tube([-0.7, 0.3, 0.0], [0.62, 0.86, 0.0], 0.1, 0.14, 9, c.or(0, WHITE), None); h.sheet(&[[0.1, 0.62, 0.0], [-0.1, 0.52, 0.0], [-0.44, 0.5, 0.8], [-0.24, 0.56, 0.8]], shade(c.or(0, WHITE), 0.9), UP); h.sheet(&[[0.1, 0.66, 0.0], [-0.1, 0.56, 0.0], [-0.3, 0.8, -0.8], [-0.1, 0.86, -0.8]], c.or(0, WHITE), UP); h.sheet(&[[-0.6, 0.36, 0.0], [-0.4, 0.44, 0.0], [-0.7, 0.8, 0.0], [-0.82, 0.76, 0.0]], c.or(1, RED), HERE); ball(h, [0.66, 0.88, 0.0], 0.13, c.or(0, WHITE)); }); }
        "clean_hands" => { h.turned([0.0; 3], &[[0.34, 0.0], [0.6, 0.24], [0.66, 0.34], [0.56, 0.34]], 13, c.or(0, WHITE)); h.disc([0.0, 0.32, 0.0], 0.56, 13, UP, c.or(1, "#7fc0d8")); for (p, r) in [([-0.2, 0.42, 0.1], 0.14), ([0.08, 0.46, 0.16], 0.17), ([0.24, 0.42, -0.1], 0.12), ([-0.05, 0.62, 0.0], 0.1)] { ball(h, p, r, ink(WHITE)); } h.within([0.44, 0.38, 0.2], 0.3, |h| h.soft([0.0; 3], [0.34, 0.22, 0.14], 0.05, c.or(2, "#e58fa8"))); }
        "soap" => { h.soft([0.0; 3], [1.0, 0.64, 0.36], 0.12, c.or(0, "#e8c98a")); h.block([0.0, 0.355, 0.0], [0.5, 0.3, 0.02], shade(c.or(0, "#e8c98a"), 0.8)); for (p, r) in [([-0.36, 0.5, 0.1], 0.15), ([-0.1, 0.62, 0.0], 0.11), ([0.36, 0.48, 0.16], 0.13), ([0.5, 0.72, 0.0], 0.08)] { ball(h, p, r, c.or(1, "#dff0f3")); } }
        "matches" => { h.block([0.0; 3], [0.96, 0.6, 0.26], c.or(0, "#d8a33c")); h.block([0.0, 0.0, 0.305], [0.96, 0.02, 0.2], ink("#6d3a2e")); h.block([0.0, 0.265, 0.0], [0.6, 0.36, 0.01], c.or(1, RED)); for (a, x) in [(0.3f32, 0.0), (-0.1, 0.24)] { h.bar([x, 0.28, 0.0], [x + a, 1.02, 0.0], 0.06, ink("#e2c08a")); ball(h, [x + a, 1.05, 0.0], 0.09, c.or(1, RED)); } }
        "tyre" => { hoop(h, [0.0, 0.62], [0.36, 0.62], [-0.18, 0.18], c.or(0, BLACK)); hoop(h, [0.0, 0.62], [0.28, 0.38], [-0.1, 0.14], c.or(1, STEEL)); for i in 0..6 { let a = TAU * i as f32 / 6.0; h.bar([0.0, 0.62, 0.0], [a.cos() * 0.3, 0.62 + a.sin() * 0.3, 0.0], 0.09, c.or(1, STEEL)); } }
        "sheet_rolls" => { for (x, i) in [(-0.3, 0), (0.32, 1)] { h.drum([x, 0.0, 0.0], 0.28, 0.28, 0.96, 12, c.or(i, "#d9e6ea"), Some(shade(c.or(i, "#d9e6ea"), 0.8))); h.disc([x, 0.97, 0.0], 0.1, 8, UP, ink(DARK)); } }
        "granules" => { h.turned([0.0; 3], &[[0.42, 0.0], [0.6, 0.3], [0.62, 0.36], [0.52, 0.36]], 12, c.or(2, STEEL)); for i in 0..16 { let a = i as f32 * 2.4; let r = 0.11 * (i as f32).sqrt(); ball(h, [a.cos() * r, 0.42 + 0.16 * (1.0 - r * 2.0).max(0.0), a.sin() * r], 0.11, c.or(i % 2, "#e6eef2")); } }
        "x_ring" => { hoop(h, [0.0, 0.64], [0.32, 0.64], [-0.26, 0.26], c.or(0, WHITE)); hoop(h, [0.0, 0.64], [0.3, 0.36], [0.24, 0.29], c.or(1, "#5b93bd")); h.block([0.0, 0.36, 0.42], [0.4, 1.1, 0.1], c.or(1, "#5b93bd")); h.block([0.0, 0.0, 0.7], [0.3, 0.4, 0.36], ink(STEEL)); }
        "tongs" => { h.within([0.0; 3], 0.0, |h| { h.bar([-0.44, 0.0, 0.0], [0.3, 0.86, 0.0], 0.1, c.or(0, STEEL)); h.sheet(&[[0.26, 0.8, 0.0], [0.34, 0.72, 0.0], [0.62, 1.12, 0.0], [0.42, 1.2, 0.0]], c.or(0, STEEL), HERE); }); for s in [-1.0f32, 1.0] { hoop(h, [0.36 + s * 0.17, 0.14], [0.08, 0.16], [0.06, 0.14], c.or(0, STEEL)); h.bar([0.36 + s * 0.12, 0.28, 0.1], [-0.16 - s * 0.14, 1.12, 0.1], 0.08, c.or(0, STEEL)); } }
        "bin" => { h.turned([0.0; 3], &[[0.36, 0.0], [0.44, 0.86]], 11, c.or(0, STEEL)); for y in [0.2, 0.5] { h.turned([0.0, y, 0.0], &[[0.39 + 0.09 * y, 0.0], [0.4 + 0.09 * y, 0.06]], 11, shade(c.or(0, STEEL), 0.7)); } h.turned([0.0, 0.86, 0.0], &[[0.49, 0.0], [0.46, 0.08], [0.1, 0.18]], 11, shade(c.or(0, STEEL), 1.1)); h.block([0.0, 1.03, 0.0], [0.24, 0.07, 0.07], ink(IRON)); }
        "bed" => { for (x, t) in [(-0.76, 0.9), (0.76, 0.6)] { h.block([x, 0.0, 0.0], [0.09, 0.8, t], c.or(0, IRON)); } h.block([0.0, 0.26, 0.0], [1.46, 0.74, 0.2], ink(WHITE)); h.soft([0.2, 0.44, 0.0], [1.06, 0.8, 0.14], 0.05, c.or(1, BLUE)); h.soft([-0.54, 0.44, 0.0], [0.32, 0.56, 0.16], 0.06, ink(WHITE)); }
        "comb" => { for (i, x) in [-0.14f32, 0.36].into_iter().enumerate() { hoop(h, [x - 0.1, 0.2 + 0.1 * i as f32], [0.1, 0.2], [-0.05, 0.05], c.or(0, STEEL)); h.bar([x - 0.02, 0.36 + 0.1 * i as f32, 0.0], [-x * 0.9 + 0.2, 1.2, 0.0], 0.09, c.or(0, STEEL)); } board(h, [-0.52, 0.8], [0.09, 0.46], [-0.05, 0.05], c.or(1, RED)); for i in 0..7 { h.bar([-0.44, 0.4 + 0.13 * i as f32, 0.0], [-0.24, 0.4 + 0.13 * i as f32, 0.0], 0.05, c.or(1, RED)); } }
        "crane_hook" => { h.bar([0.0, 1.1, 0.0], [0.0, 1.46, 0.0], 0.07, ink(DARK)); plate_round(h, [0.0, 1.0, 0.1], 0.2, 0.2, c.or(0, "#e0a030")); h.bar([0.0, 0.62, 0.0], [0.0, 0.86, 0.0], 0.14, ink(IRON)); arc(h, [0.0, 0.36], [0.16, 0.3], [-3.4, 1.4], [-0.07, 0.07], ink(IRON)); }
        "vault" => { h.block([0.0; 3], [1.1, 0.7, 1.06], c.or(0, "#55656e")); board(h, [0.0, 0.54], [0.44, 0.44], [0.35, 0.41], shade(c.or(0, "#55656e"), 1.3)); hoop(h, [0.0, 0.54], [0.13, 0.2], [0.41, 0.47], c.or(1, GOLD)); for a in [0.5f32, 2.6, 4.7] { h.bar([0.0, 0.54, 0.45], [a.cos() * 0.28, 0.54 + a.sin() * 0.28, 0.45], 0.06, c.or(1, GOLD)); } }
        "shop_bag" => { h.soft([0.0; 3], [0.9, 0.46, 0.9], 0.03, c.or(0, RED)); for z in [-0.14, 0.24] { arc(h, [0.0, 0.88], [0.2, 0.27], [0.0, PI], [z - 0.02, z + 0.02], ink(DARK)); } plate_round(h, [0.0, 0.44, 0.26], 0.2, 0.03, c.or(1, CREAM)); }
        "books_shelf" => { h.block([0.0; 3], [1.3, 0.4, 0.09], ink(OAK)); for (i, x) in [-0.5f32, -0.3, -0.1, 0.12, 0.34].into_iter().enumerate() { h.block([x, 0.09, 0.0], [0.17, 0.36, [0.86, 0.96, 0.78, 0.92, 0.82][i]], c.or(i % 3, RED)); } h.bar([0.46, 0.12, 0.0], [0.6, 0.86, 0.0], 0.13, ink(GREEN)); }
        "atom" => { for a in [0.0f32, 1.05, 2.1] { for i in 0..16 { let p = |t: f32| { let (x, y) = (t.cos() * 0.66, t.sin() * 0.24); [x * a.cos() - y * a.sin(), 0.66 + x * a.sin() + y * a.cos(), 0.0] }; h.bar(p(TAU * i as f32 / 16.0), p(TAU * (i + 1) as f32 / 16.0), 0.06, c.or(1, BLUE)); } } ball(h, [0.0, 0.66, 0.05], 0.18, c.or(0, RED)); }
        "bolt" => slab(h, &[[-0.1, 0.0], [0.42, 0.74], [0.12, 0.72], [0.34, 1.34], [-0.36, 0.58], [-0.02, 0.6]], [-0.1, 0.1], glow(c.or(0, "#f5c52e"))),
        "arch" => { let s = c.or(0, "#c9bda2"); for i in 0..9 { let (a, b) = (PI * i as f32 / 9.0 + 0.02, PI * (i + 1) as f32 / 9.0 - 0.02); arc(h, [0.0, 0.3], [0.44, 0.76], [a, b], [-0.24, 0.24], shade(s, if i == 4 { 1.12 } else { 0.92 + 0.06 * (i % 2) as f32 })); } for x in [-0.6, 0.6] { h.block([x, 0.0, 0.0], [0.34, 0.5, 0.3], s); } }
        "hive" => { for (y, r0, r1) in [(0.12, 0.5, 0.56), (0.32, 0.56, 0.52), (0.52, 0.5, 0.42), (0.72, 0.4, 0.26)] { h.turned([0.0, y, 0.0], &[[r0 * 0.94, 0.0], [(r0 + r1) * 0.52, 0.1], [r1 * 0.94, 0.2]], 12, shade(c.or(0, STRAW), if (y * 5.0) as i32 % 2 == 0 { 1.0 } else { 0.92 })); } h.turned([0.0, 0.92, 0.0], &[[0.25, 0.0], [0.0, 0.14]], 12, c.or(0, STRAW)); h.block([0.0; 3], [1.3, 1.0, 0.12], ink(OAK)); h.disc([0.0, 0.26, 0.56], 0.12, 9, HERE, ink(DARK)); for p in [[0.62, 0.8, 0.3], [-0.6, 0.98, 0.2], [0.44, 1.16, 0.1]] { egg(h, p, 0.1, 0.075, ink("#f0b92e")); h.block([p[0], p[1] - 0.07, p[2]], [0.05, 0.22, 0.15], ink(BLACK)); } }
        "blocks_small" => { let k = c.or(0, "#e6a92e"); h.soft([-0.2, 0.0, 0.0], [0.86, 0.7, 0.34], 0.06, k); h.soft([0.0, 0.34, 0.0], [0.8, 0.64, 0.32], 0.06, shade(k, 1.06)); h.soft([0.56, 0.0, 0.32], [0.44, 0.44, 0.3], 0.05, shade(k, 0.95)); }
        "wire_coil" => { for i in 0..5 { let r = 0.42 + 0.045 * (i % 2) as f32; let z = -0.24 + 0.1 * i as f32; hoop(h, [0.0, 0.52], [r, r + 0.09], [z, z + 0.09], shade(c.or(0, STEEL), if i % 2 == 0 { 1.0 } else { 0.85 })); } h.bars(&[[0.46, 0.4, 0.22], [0.7, 0.14, 0.3], [0.96, 0.06, 0.34]], 0.07, c.or(0, STEEL)); h.tube([-0.12, 0.98, -0.3], [-0.12, 0.98, 0.32], 0.1, 0.1, 8, ink(OAK), Some(ink(OAK))); }
        "ladle" => { h.bar([-0.86, 0.98, 0.0], [0.86, 0.98, 0.0], 0.1, ink(IRON)); h.turned([0.0, 0.16, 0.0], &[[0.3, 0.0], [0.42, 0.14], [0.48, 0.7], [0.4, 0.7]], 12, ink("#6a6460")); h.turned([0.0, 0.62, 0.0], &[[0.5, 0.0], [0.51, 0.1]], 12, ink(IRON)); h.disc([0.0, 0.84, 0.0], 0.42, 12, UP, glow(c.or(0, "#f7922e"))); h.face(&[[-0.1, 0.84, 0.44], [0.1, 0.84, 0.44], [0.06, 0.02, 0.62], [-0.06, 0.02, 0.62]], glow(ink("#ffc04a")), HERE); h.disc([0.0, 0.02, 0.7], 0.24, 10, UP, glow(ink("#ffc04a"))); for x in [-0.5, 0.5] { h.bar([x, 0.66, 0.0], [x, 0.98, 0.0], 0.08, ink(IRON)); } }
        "stethoscope" => { arc(h, [0.0, 0.86], [0.24, 0.35], [PI, TAU], [-0.05, 0.05], c.or(0, BLACK)); for s in [-1.0f32, 1.0] { h.bar([s * 0.295, 0.84, 0.0], [s * 0.24, 1.3, 0.0], 0.1, c.or(1, STEEL)); ball(h, [s * 0.2, 1.34, 0.0], 0.085, c.or(0, BLACK)); } h.bars(&[[0.0, 0.54, 0.0], [0.06, 0.26, 0.0], [0.34, 0.1, 0.0], [0.6, 0.26, 0.0], [0.62, 0.5, 0.0]], 0.1, c.or(0, BLACK)); plate_round(h, [0.62, 0.66, 0.1], 0.2, 0.12, c.or(1, STEEL)); h.disc([0.62, 0.66, 0.11], 0.12, 11, HERE, ink(WHITE)); }
        "ploughshare" => { h.bar([-0.86, 0.62, 0.0], [0.62, 0.42, 0.0], 0.13, c.or(0, OAK)); h.sheet(&[[-0.3, 0.0, 0.1], [0.42, 0.02, 0.12], [0.6, 0.5, 0.0], [0.1, 0.46, 0.18]], c.or(1, STEEL), HERE); h.sheet(&[[-0.56, -0.02, 0.06], [-0.26, 0.0, 0.1], [0.04, 0.42, 0.16], [-0.12, 0.44, 0.1]], shade(c.or(1, STEEL), 0.8), HERE); for z in [-0.18, 0.2] { h.bar([0.5, 0.4, z * 0.3], [1.0, 1.0, z], 0.09, c.or(0, OAK)); } h.spoked([-0.82, 0.24, 0.12], 0.24, 0.07, 5, ink(IRON), ink(IRON)); }
        "seeder" => { h.skin(&[(0.42f32, 0.16f32), (0.86, 0.32), (0.94, 0.34)].map(|(y, d)| vec![[-0.7, y, d], [0.7, y, d], [0.7, y, -d], [-0.7, y, -d]]), true, |_, _| c.or(0, RED)); h.face(&[[-0.66, 0.93, 0.3], [0.66, 0.93, 0.3], [0.66, 0.93, -0.3], [-0.66, 0.93, -0.3]], ink(STRAW), UP); for i in 0..5 { let x = -0.5 + 0.25 * i as f32; h.bar([x, 0.46, 0.0], [x, 0.0, 0.18], 0.07, c.or(1, IRON)); } h.within([-0.86, 0.36, 0.0], FRAC_PI_2, |h| h.spoked([0.0; 3], 0.36, 0.09, 6, ink(OAK), ink(OAK))); h.within([0.86, 0.36, 0.0], FRAC_PI_2, |h| h.spoked([0.0; 3], 0.36, 0.09, 6, ink(OAK), ink(OAK))); }
        "thresher" => { h.soft([0.0, 0.24, 0.0], [1.3, 0.66, 0.72], 0.04, c.or(0, "#c9603a")); h.block([-0.2, 0.96, 0.0], [0.7, 0.5, 0.2], shade(c.or(0, "#c9603a"), 0.85)); for x in [-0.42, 0.42] { h.spoked([x, 0.22, 0.38], 0.22, 0.08, 6, ink(OAK), ink(OAK)); } h.tube([0.3, 0.68, 0.34], [0.3, 0.68, 0.44], 0.2, 0.2, 11, ink(IRON), Some(ink(STEEL))); h.tube([-0.3, 0.6, 0.34], [-0.3, 0.6, 0.44], 0.13, 0.13, 10, ink(IRON), Some(ink(STEEL))); h.turned([0.84, 0.0, 0.1], &[[0.34, 0.0], [0.16, 0.3], [0.0, 0.42]], 9, ink(STRAW)); h.sheet(&[[0.64, 0.84, 0.24], [0.64, 0.84, -0.24], [0.96, 0.4, -0.2], [0.96, 0.4, 0.2]], ink(STRAW), UP); }
        "bulldozer" => { let y = c.or(0, "#e5a72e"); for z in [-0.34, 0.34] { h.soft([0.12, 0.0, z], [1.1, 0.22, 0.36], 0.1, ink(BLACK)); for x in [-0.24, 0.12, 0.48] { h.disc([x, 0.18, z + 0.12], 0.11, 8, HERE, ink(IRON)); } } h.soft([0.0, 0.3, 0.0], [0.8, 0.44, 0.34], 0.05, y); h.block([0.42, 0.3, 0.0], [0.46, 0.5, 0.72], y); oblong(h, [0.24, 0.6], [0.66, 0.96], 0.26, ink("#4f6470")); h.block([0.42, 1.02, 0.0], [0.56, 0.6, 0.07], shade(y, 0.8)); h.bar([-0.7, 0.2, 0.4], [0.2, 0.24, 0.46], 0.09, y); h.soft([-0.78, 0.02, 0.0], [0.13, 1.16, 0.56], 0.04, shade(y, 0.9)); h.drum([-0.14, 0.64, 0.1], 0.05, 0.05, 0.3, 7, ink(BLACK), Some(ink(BLACK))); }
        "borer" => { h.tube([0.0, 0.62, -0.5], [0.0, 0.62, 0.2], 0.62, 0.62, 16, c.or(0, STEEL), None); plate_round(h, [0.0, 0.62, 0.3], 0.6, 0.12, shade(c.or(0, STEEL), 0.7)); for i in 0..6 { let a = TAU * i as f32 / 6.0; h.bar([a.cos() * 0.1, 0.62 + a.sin() * 0.1, 0.34], [a.cos() * 0.54, 0.62 + a.sin() * 0.54, 0.34], 0.12, c.or(1, "#e0862e")); ball(h, [(a + 0.5).cos() * 0.42, 0.62 + (a + 0.5).sin() * 0.42, 0.34], 0.08, ink(DARK)); } plate_round(h, [0.0, 0.62, 0.42], 0.14, 0.1, c.or(1, "#e0862e")); }
        "forklift" => { let y = c.or(0, "#e5a72e"); h.soft([0.2, 0.16, 0.0], [0.86, 0.6, 0.44], 0.06, y); for x in [-0.1, 0.52] { h.tube([x, 0.18, 0.26], [x, 0.18, 0.36], 0.18, 0.18, 10, ink(BLACK), Some(ink(STEEL))); } h.bars(&[[0.56, 0.6, 0.24], [0.5, 1.14, 0.24], [-0.1, 1.14, 0.24], [-0.16, 0.6, 0.24]], 0.07, ink(IRON)); h.block([0.24, 0.6, 0.0], [0.26, 0.4, 0.32], ink(BLACK)); for z in [-0.18, 0.2] { h.block([-0.32, 0.06, z], [0.08, 0.08, 1.24], ink(IRON)); h.block([-0.62, 0.34, z], [0.56, 0.1, 0.05], ink(IRON)); } h.block([-0.64, 0.4, 0.0], [0.46, 0.56, 0.44], c.or(1, "#c39a62")); }
        "pond" => { let rim = |r: [f32; 2], y: f32| -> Vec<P> { (0..14).map(|i| { let a = TAU * i as f32 / 14.0; [a.cos() * r[0], y, a.sin() * r[1]] }).collect() }; h.skin(&[rim([0.96, 0.66], 0.0), rim([0.86, 0.58], 0.2), rim([0.74, 0.48], 0.2)], true, |_, _| c.or(1, "#a39c90")); h.face(&rim([0.75, 0.49], 0.14), c.or(0, "#5f8a7a"), UP); h.bar([-0.72, 0.3, 0.0], [0.72, 0.3, 0.0], 0.09, ink(IRON)); h.drum([0.0, 0.14, 0.0], 0.1, 0.1, 0.3, 8, ink(IRON), Some(ink(STEEL))); for (x, z) in [(-0.34, 0.26), (0.36, 0.24)] { h.bars(&[[x - 0.16, 0.17, z], [x, 0.17, z - 0.05], [x + 0.16, 0.17, z]], 0.05, ink(WHITE)); } }
        "well" => { let s = c.or(0, "#b5aa96"); h.turned([0.0; 3], &[[0.52, 0.0], [0.5, 0.5], [0.34, 0.5]], 12, s); h.disc([0.0, 0.46, 0.0], 0.36, 12, UP, ink("#3f5a6a")); for x in [-0.46, 0.46] { h.block([x, 0.44, 0.0], [0.09, 0.09, 0.62], ink(OAK)); } for k in [-1.0f32, 1.0] { h.sheet(&[[-0.66, 0.98, k * 0.44], [0.66, 0.98, k * 0.44], [0.6, 1.36, 0.0], [-0.6, 1.36, 0.0]], c.or(1, "#b5533a"), [0.0, 0.8, k]); } h.tube([-0.46, 0.86, 0.0], [0.46, 0.86, 0.0], 0.07, 0.07, 7, ink(OAK), None); h.bar([0.0, 0.62, 0.0], [0.0, 0.86, 0.0], 0.04, ink(CREAM)); h.drum([0.0, 0.5, 0.0], 0.1, 0.13, 0.18, 8, ink(OAK), Some(ink(SKY))); }
        "motorway" => { h.sheet(&[[-1.0, 0.1, 0.7], [1.0, 0.1, 0.7], [0.5, 0.1, -0.8], [-0.5, 0.1, -0.8]], c.or(0, "#5f5d62"), UP); h.sheet(&[[-0.08, 0.13, 0.7], [0.08, 0.13, 0.7], [0.05, 0.13, -0.8], [-0.05, 0.13, -0.8]], ink(LEAF), UP); for s in [-1.0f32, 1.0] { for (z0, z1) in [(0.6, 0.3), (0.12, -0.14), (-0.32, -0.6)] { let at = |z: f32| s * (0.31 + 0.13 * (z + 0.05)); h.face(&[[at(z0) - 0.03, 0.12, z0], [at(z0) + 0.03, 0.12, z0], [at(z1) + 0.03, 0.12, z1], [at(z1) - 0.03, 0.12, z1]], ink(WHITE), UP); } } h.bars(&[[-0.8, 0.0, -0.1], [-0.8, 0.9, -0.1], [0.8, 0.9, -0.1], [0.8, 0.0, -0.1]], 0.08, ink(STEEL)); board(h, [-0.34, 0.92], [0.28, 0.18], [-0.06, 0.0], c.or(1, BLUE)); board(h, [0.34, 0.92], [0.28, 0.18], [-0.06, 0.0], c.or(1, BLUE)); }
        "pile" => { for y in [0.0, 1.16] { h.drum([0.0, y, 0.0], 0.4, 0.4, 0.09, 12, ink(OAK), Some(shade(ink(OAK), 1.1))); } for i in 0..7 { h.drum([0.0, 0.09 + 0.153 * i as f32, 0.0], 0.27, 0.27, 0.15, 12, [c.or(0, "#c8713f"), c.or(1, "#aebcc6"), ink(CREAM)][i % 3], None); } for a in [0.6f32, 2.6] { h.bar([a.cos() * 0.35, 0.06, a.sin() * 0.35], [a.cos() * 0.35, 1.2, a.sin() * 0.35], 0.05, ink(BRASS)); } h.bars(&[[0.26, 1.1, 0.1], [0.6, 0.9, 0.2], [0.6, 0.2, 0.24], [0.27, 0.16, 0.1]], 0.05, ink(DARK)); }
        "bubbles" => { h.turned([0.0; 3], &[[0.5, 0.0], [0.56, 0.6], [0.6, 0.66], [0.5, 0.66]], 13, ink("#9a968c")); h.disc([0.0, 0.62, 0.0], 0.52, 13, UP, c.or(1, SKY)); for (i, (x, z, r)) in [(-0.26, 0.16, 0.19), (0.08, 0.26, 0.16), (0.28, 0.0, 0.2), (-0.1, -0.16, 0.18), (0.0, 0.05, 0.22), (-0.36, -0.08, 0.13)].into_iter().enumerate() { ball(h, [x, 0.68 + if i == 4 { 0.16 } else { 0.0 }, z], r, shade(c.or(0, STEEL), 0.94 + 0.06 * (i % 3) as f32)); } h.bar([0.1, 0.7, -0.1], [0.24, 1.36, -0.2], 0.07, ink(IRON)); }
        "sheaf_short" => { h.turned([0.0; 3], &[[0.36, 0.0], [0.24, 0.24], [0.36, 0.5]], 9, c.or(0, "#a9b95a")); h.turned([0.0, 0.2, 0.0], &[[0.27, 0.0], [0.27, 0.12]], 9, ink(RED)); for i in 0..11 { let a = i as f32 * 2.4; let r = 0.1 * (i as f32).sqrt(); h.tube([a.cos() * r, 0.48, a.sin() * r], [a.cos() * r * 1.5, 1.08, a.sin() * r * 1.5], 0.12, 0.05, 6, shade(c.or(1, "#e8b93a"), 0.9 + 0.1 * (i % 3) as f32), None); } }
        "sea_cable" => { h.block([0.0; 3], [1.5, 0.9, 0.14], ink("#b5a27a")); h.tube([-0.76, 0.24, 0.1], [0.2, 0.26, 0.1], 0.15, 0.15, 10, c.or(0, BLACK), None); h.tube([0.2, 0.26, 0.1], [0.44, 0.26, 0.1], 0.1, 0.1, 9, ink("#c9a469"), None); h.tube([0.44, 0.26, 0.1], [0.72, 0.26, 0.1], 0.05, 0.05, 7, ink("#c8713f"), Some(ink("#c8713f"))); for k in 0..3 { let x = -0.5 + 0.5 * k as f32; arc(h, [x, 0.8], [0.12, 0.24], [0.0, PI], [-0.3, 0.3], ink("#4f93c4")); arc(h, [x, 0.8], [0.19, 0.26], [0.3, PI - 0.3], [-0.31, 0.31], ink(WHITE)); } h.block([0.0, 0.66, -0.0], [1.5, 0.6, 0.16], ink("#3f7fae")); }
        "props" => { h.block([0.0; 3], [1.4, 0.7, 0.12], ink(IRON)); h.block([0.0, 1.06, 0.0], [1.5, 0.8, 0.14], c.or(0, "#e0862e")); h.block([0.0, 1.2, 0.0], [1.5, 0.8, 0.18], ink(COAL)); for x in [-0.44, 0.0, 0.44] { h.drum([x, 0.12, 0.1], 0.15, 0.15, 0.5, 10, c.or(0, "#e0862e"), Some(c.or(0, "#e0862e"))); h.drum([x, 0.6, 0.1], 0.09, 0.09, 0.48, 9, ink(STEEL), None); } }
        "driverless" => { h.soft([0.0, 0.14, 0.0], [1.4, 0.7, 0.36], 0.1, c.or(0, WHITE)); h.soft([0.05, 0.48, 0.0], [0.86, 0.62, 0.32], 0.12, ink("#4f6470")); for x in [-0.42, 0.44] { h.tube([x, 0.18, 0.3], [x, 0.18, 0.38], 0.19, 0.19, 11, ink(BLACK), Some(ink(STEEL))); } h.drum([0.05, 0.8, 0.0], 0.14, 0.12, 0.13, 10, ink(BLACK), Some(ink(IRON))); for r in [0.26, 0.42] { arc(h, [0.05, 0.9], [r - 0.035, r + 0.035], [0.5, PI - 0.5], [-0.03, 0.03], c.or(1, "#6f5fc0")); } }
        _ => return None,
    }
    hand.done()
}
