//! What goes over the fields and stands in the yards at threshing, as far as nobody had drawn it: the
//! boy who leads the oxen, the seed drill, a harvest wagon under its load, the threshing machine, and
//! the tractor with long arms that sprays. Noses to +x, like all vehicles.

use crate::folk;
use crate::hand::*;
use crate::old::colour::shade;
use kit::{PersonState, Vehicle};
use std::f32::consts::{FRAC_PI_2, PI};

fn dress(decade: u8) -> u8 { match decade { ..182 => 0, 182..192 => 1, 192..196 => 2, _ => 3 } }

/// Yokes over two pairs of oxen, the chain between them, and the boy with his goad at their side.
pub(crate) fn yokes(h: &mut Hand, v: &Vehicle) {
    let (wood, iron) = (*h.pal.timber.headframe, *h.pal.iron.plate);
    for x in [2.35f32, 5.15] { h.bar([x, 1.42, -0.95], [x, 1.42, 0.95], h.by(0.11, 0.15, 0.22), wood); }
    if !h.far() { h.bar([0.6, 0.55, 0.0], [2.35, 1.36, 0.0], 0.05, iron); h.bar([2.35, 1.36, 0.0], [5.15, 1.36, 0.0], 0.05, iron); }
    folk::figure(h, [4.1, 0.0, 1.65], FRAC_PI_2, dress(v.decade), PersonState::Walking, 2 + h.turn % 2 * 4);
    if h.near() { h.bar([4.2, 1.1, 1.45], [5.6, 1.75, 1.1], 0.035, wood); }
}

/// A box of seed on two wheels, with a row of spouts to the ground, a horse before it and a man
/// behind.
pub(crate) fn drill(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let (wood, iron) = (if v.decade < 186 { *p.timber.planks } else { *p.vehicles.engine }, *p.iron.plate);
    for z in [-1.0f32, 1.0] { h.spoked([0.0, 0.55, z * 1.05], 0.55, 0.1, h.by(8, 6, 4), iron, *p.vehicles.cart_wheels); }
    h.bar([0.0, 0.55, -1.05], [0.0, 0.55, 1.05], 0.09, iron);
    h.cut(&[[-0.28, 0.72], [0.28, 0.72], [0.38, 1.18], [-0.38, 1.18]], -0.92, 0.92, wood, shade(wood, 1.12));
    h.block([0.0, 1.18, 0.0], [0.84, 1.92, 0.05], shade(wood, 0.85));
    let n = h.by(9, 5, 0);
    for i in 0..n { let z = -0.85 + 1.7 * i as f32 / (n - 1).max(1) as f32; h.bar([-0.05, 0.74, z], [-0.42, 0.03, z], 0.05, iron); }
    for z in [-0.42f32, 0.42] { h.bar([0.2, 0.7, z], [2.6, 0.98, z], h.by(0.07, 0.11, 0.18), *p.timber.boards); }
    for z in [-0.3f32, 0.3] { h.bar([-0.35, 0.9, z], [-1.25, 1.05, z], 0.06, *p.timber.boards); }
    folk::figure(h, [-1.6, 0.0, 0.0], FRAC_PI_2, dress(v.decade), PersonState::Walking, (h.turn * 2) % 8);
}

/// Sheaves or hay, higher than the wagon and hanging over its sides, with somebody on top.
pub(crate) fn harvest_load(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let straw = if h.turn % 2 == 0 { *p.thatch.farmhouse } else { *p.thatch.rick };
    // From the floor of the wagon outward over the ladders and in again to a round top.
    let shape = [[0.8f32, 1.55f32], [1.35, 1.85], [1.42, 2.6], [1.1, 3.15], [0.45, 3.45]];
    let half = |x: f32, k: f32| -> Vec<P> { shape.iter().map(|q| [x, 1.5 + (q[1] - 1.5) * k, q[0] * k]).chain(shape.iter().rev().map(|q| [x, 1.5 + (q[1] - 1.5) * k, -q[0] * k])).collect() };
    let n = h.by(5, 4, 3);
    let mut ribs: Vec<Vec<P>> = Vec::new();
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let bulge = 0.8 + 0.2 * (PI * t).sin();
        ribs.push(half(-3.95 + 5.5 * t, bulge));
    }
    h.skin(&ribs, true, |i, j| shade(straw, 0.9 + 0.05 * ((i * 3 + j * 2) % 5) as f32));
    for (x, s) in [(-3.95f32, -1.0f32), (1.55, 1.0)] { h.face(&half(x, 0.8), shade(straw, 0.88), [s, 0.0, 0.0]); }
    if h.far() { return; }
    folk::figure(h, [-1.4, 3.4, 0.2], 0.6, dress(v.decade), PersonState::Waiting, 5);
}

/// A tall wooden box on four small wheels, all belts and pulleys, with a spout for the straw and sacks
/// under the other end. A strap runs from it to whatever drives it.
pub(crate) fn thresher(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let (pink, iron, red) = (shade(*p.vehicles.engine_red, 1.35), *p.iron.plate, *p.vehicles.cart_wheels);
    let boards = if v.decade < 184 { *p.timber.planks } else { pink };
    for x in [-1.9f32, 1.7] { for z in [-0.82f32, 0.82] { h.spoked([x, 0.45, z], 0.45, 0.14, h.by(8, 6, 4), iron, red); } }
    h.cut(&[[-2.5, 0.75], [2.2, 0.75], [2.4, 1.3], [2.4, 2.75], [-2.5, 2.75]], -0.72, 0.72, boards, shade(boards, 1.05));
    h.block([-0.3, 2.75, 0.0], [3.4, 1.5, 0.14], shade(boards, 0.8));
    // Where the sheaves go in, and where the straw comes out.
    h.cut(&[[0.3, 2.85], [1.5, 2.85], [1.7, 3.3], [0.1, 3.3]], -0.6, 0.6, shade(boards, 0.7), shade(boards, 0.7));
    h.sheet(&[[-2.5, 2.2, -0.6], [-2.5, 2.2, 0.6], [-4.1, 1.2, 0.55], [-4.1, 1.2, -0.55]], *p.timber.boards, [-0.4, 1.0, 0.0]);
    let straw = *p.thatch.farmhouse;
    h.turned([-4.9, 0.0, 0.0], &[[1.7, 0.0], [1.35, 0.7], [0.6, 1.15], [0.0, 1.25]], h.by(9, 7, 5), straw);
    if h.far() { return; }
    for (x, y, r, z) in [(-1.6f32, 1.9f32, 0.34f32, 0.8f32), (0.2, 2.2, 0.26, 0.8), (1.5, 1.6, 0.42, 0.8), (-0.6, 1.3, 0.2, 0.8), (1.0, 2.2, 0.24, -0.8), (-1.4, 1.4, 0.3, -0.8)] { h.spoked([x, y, z], r, 0.08, 5, iron, red); }
    for (a, b) in [([-1.6f32, 2.22f32], [0.2f32, 2.46f32]), ([0.2, 1.94], [1.5, 1.2]), ([-1.6, 1.56], [-0.6, 1.1])] { h.bar([a[0], a[1], 0.86], [b[0], b[1], 0.86], 0.05, *p.vehicles.horse); }
    for z in [-0.42f32, 0.0, 0.42] { h.soft([2.75, 0.0, z], [0.36, 0.38, 0.95], 0.08, *p.goods.bales); }
}

/// A light tractor with a tank behind the cab, and arms three times as wide as itself.
pub(crate) fn sprayer(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let hue = [*p.modern.panels[0], shade(*p.vehicles.engine, 1.25), *p.modern.panels[2], *p.modern.panels[1]][usize::from(h.turn) % 4];
    let (black, iron, glass, white) = (*p.vehicles.engine_black, *p.iron.plate, *p.vehicles.window, *p.walls.window_frame);
    h.block([0.2, 0.75, 0.0], [4.4, 0.6, 0.35], black);
    h.cut(&[[0.9, 1.05], [2.5, 1.05], [2.45, 1.6], [0.9, 1.85]], -0.5, 0.5, hue, shade(hue, 1.05));
    h.block([0.1, 1.05, 0.0], [1.5, 1.3, 1.5], glass);
    h.block([0.1, 2.55, 0.0], [1.7, 1.5, 0.12], hue);
    h.tube([-2.0, 1.75, 0.0], [-0.75, 1.75, 0.0], 0.72, 0.72, h.by(11, 8, 6), white, Some(shade(white, 0.92)));
    for (x, r) in [(1.7f32, 0.7f32), (-1.2, 0.85)] { for z in [-1.0f32, 1.0] { h.wheel([x, r, z * 0.98], r, 0.42, *p.vehicles.tyres, hue); } }
    // The arms and their nozzles. A mist hangs under them.
    let y = if v.decade < 199 { 0.95 } else { 1.1 };
    for z in [-1.0f32, 1.0] {
        h.bar([-2.3, y, 0.0], [-2.3, y, z * 6.4], h.by(0.08, 0.12, 0.2), iron);
        if h.far() { continue; }
        h.bar([-2.3, y + 0.55, z * 0.3], [-2.3, y + 0.06, z * 6.2], 0.05, iron);
        for i in 0..h.by(12, 6, 0) { let q = z * (0.6 + i as f32 * h.by(0.5, 1.0, 1.0)); h.bar([-2.3, y, q], [-2.42, y - 0.22, q], 0.05, black); }
    }
}
