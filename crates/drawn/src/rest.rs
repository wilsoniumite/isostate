//! What is only for a time, and what is left: scaffolds, the tower crane, walls without a roof. And
//! the small things about a farm that the earlier version did without: hedges, walls and fences,
//! gates, sheaves and bales, the woodpile, the privy, the corral.
//!
//! Hedges and fences are the most common pieces of all, so they are the plainest.

use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::shade;
use crate::taken::marks;
use kit::{Detail, FarmPart, FieldPart, Ink, Mesh};
use std::f32::consts::{FRAC_PI_2, TAU};

fn leaf(c: Rgba) -> Rgba { [c[0], c[1], c[2], marks::LEAF] }

// ---------------------------------------------------------------- the edge of a field

/// A piece of fence is so long, and whoever lays them puts them end to end.
const LONG: f32 = 10.0;

pub(crate) fn field(f: &FieldPart, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    match f {
        FieldPart::Hedge => hedge(&mut h),
        FieldPart::StoneWall => dry_wall(&mut h),
        FieldPart::Rails => rails(&mut h),
        FieldPart::Wire => wire(&mut h),
        FieldPart::Gate => gate(&mut h),
        FieldPart::Stook => stook(&mut h),
        FieldPart::HayCock => cock(&mut h),
        FieldPart::Bale => bale(&mut h),
        FieldPart::Row { ink, tall } => row(&mut h, *ink, if *tall > 0 { f32::from(*tall) / 10.0 } else { 0.8 }),
        FieldPart::Beans => beans(&mut h),
    }
    h.done()
}

/// Hawthorn laid and grown again: broad below, uneven above, with a tree let up now and then.
fn hedge(h: &mut Hand) {
    let p = h.pal;
    let parts = h.by(6, 3, 1);
    let greens = [leaf(shade(*p.foliage.hedge, 1.0)), leaf(shade(*p.foliage.hedge, 0.88)), leaf(shade(*p.flora.hawthorn, 0.92)), leaf(shade(*p.foliage.hedge, 1.1))];
    let step = LONG / parts as f32;
    let high = |i: usize, k: &Hand| 1.35 + 0.5 * k.luck(i as i32 % parts as i32 * 3);
    for i in 0..parts {
        let (x0, x1) = (-LONG * 0.5 + step * i as f32, -LONG * 0.5 + step * (i + 1) as f32);
        let (a, b) = (high(i, h), high(i + 1, h));
        let c = greens[(i + usize::from(h.turn)) % 4];
        let (w, t) = (0.72, 0.36);
        // The belly of it hangs out over its foot.
        for z in [-1.0f32, 1.0] {
            h.face(&[[x0, 0.0, z * 0.5], [x1, 0.0, z * 0.5], [x1, b * 0.5, z * w], [x0, a * 0.5, z * w]], shade(c, 0.78), [0.0, -0.2, z]);
            h.face(&[[x0, a * 0.5, z * w], [x1, b * 0.5, z * w], [x1, b, z * t], [x0, a, z * t]], c, [0.0, 0.5, z]);
        }
        h.face(&[[x0, a, t], [x1, b, t], [x1, b, -t], [x0, a, -t]], shade(c, 1.12), [0.0, 1.0, 0.0]);
    }
    for (x, s, k) in [(-LONG * 0.5, -1.0f32, 0usize), (LONG * 0.5, 1.0, parts)] { let a = high(k, h); h.face(&[[x, 0.0, 0.5], [x, a * 0.5, 0.72], [x, a, 0.36], [x, a, -0.36], [x, a * 0.5, -0.72], [x, 0.0, -0.5]], shade(greens[1], 0.84), [s, 0.0, 0.0]); }
}

/// Stones without mortar, a little narrower toward the top, and a row of them on edge along it.
fn dry_wall(h: &mut Hand) {
    let p = h.pal;
    let c = h.one(&[*p.stone.garden_wall, *p.stone.yard_wall, *p.stone.shed], 1);
    let (a, b, t) = (0.34, 0.22, 1.08);
    for z in [-1.0f32, 1.0] { h.shaded([[-LONG * 0.5, 0.0, z * a], [LONG * 0.5, 0.0, z * a], [LONG * 0.5, t, z * b], [-LONG * 0.5, t, z * b]], [shade(c, 0.8), shade(c, 0.8), c, c], [0.0, 0.1, z]); }
    for s in [-1.0f32, 1.0] { h.face(&[[s * LONG * 0.5, 0.0, a], [s * LONG * 0.5, 0.0, -a], [s * LONG * 0.5, t, -b], [s * LONG * 0.5, t, b]], shade(c, 0.9), [s, 0.0, 0.0]); }
    if h.near() {
        // Some stones stand out of the face, and the top is a saw.
        for i in 0..12 { let (u, v) = (h.luck(i * 3), h.luck(i * 3 + 1)); let z = if i % 2 == 0 { 1.0 } else { -1.0 }; h.block([-4.7 + 9.4 * u, 0.12 + 0.72 * v, z * 0.27], [0.5, 0.16, 0.15], shade(c, 0.9 + 0.25 * h.luck(i * 3 + 2))); }
        let n = 26;
        for i in 0..n { let x = -LONG * 0.5 + LONG * (i as f32 + 0.5) / n as f32; h.block([x, t - 0.02, 0.0], [LONG / n as f32 * 0.7, 0.4, 0.2 + 0.1 * h.luck(60 + i)], shade(c, 1.0 + 0.14 * h.luck(90 + i))); }
    } else { h.block([0.0, t, 0.0], [LONG, 0.42, 0.18], shade(c, 1.1)); }
}

fn rails(h: &mut Hand) {
    let wood = h.one(&[*h.pal.timber.fence, shade(*h.pal.timber.fence, 1.12), *h.pal.timber.logs], 1);
    let n = h.by(4, 3, 1);
    for i in 0..n { let x = -LONG * 0.5 + LONG * (i as f32 + 0.5) / n as f32; h.block([x, 0.0, 0.0], [0.15, 0.15, 1.22], wood); }
    for y in if h.far() { vec![0.8f32] } else { vec![0.45f32, 0.95] } { h.bar([-LONG * 0.5, y, 0.05], [LONG * 0.5, y, 0.05], h.by(0.11, 0.15, 0.3), shade(wood, 1.12)); }
}

fn wire(h: &mut Hand) {
    let (wood, iron) = (*h.pal.timber.logs, *h.pal.iron.steelwork);
    let n = h.by(4, 3, 2);
    for i in 0..n { let x = -LONG * 0.5 + LONG * (i as f32 + 0.5) / n as f32; if h.near() { h.tube([x, 0.0, 0.0], [x + 0.02, 1.2, 0.0], 0.07, 0.06, 5, wood, Some(shade(wood, 1.3))); } else { h.block([x, 0.0, 0.0], [0.15, 0.15, 1.2], wood); } }
    let lines: &[f32] = match h.by(0, 1, 2) { 0 => &[0.35, 0.62, 0.9, 1.12], 1 => &[0.55, 1.05], _ => &[] };
    for y in lines { h.bar([-LONG * 0.5, *y, 0.0], [LONG * 0.5, *y, 0.0], h.by(0.025, 0.05, 0.1), iron); }
}

/// Five bars and a strut, between two posts.
fn gate(h: &mut Hand) {
    let p = h.pal;
    let wood = h.one(&[*p.timber.planks, *p.walls.window_frame, shade(*p.timber.fence, 1.2)], 1);
    let (w, t) = (3.4, 1.25);
    for s in [-1.0f32, 1.0] { h.block([s * w * 0.5, 0.0, 0.0], [0.22, 0.22, t * 1.12], *p.timber.logs); }
    let k = h.by(0.09, 0.13, 0.24);
    for i in 0..h.by(5, 3, 2) { let y = 0.2 + (t - 0.25) * i as f32 / h.by(4.0, 2.0, 1.0); h.bar([-w * 0.47, y, 0.0], [w * 0.47, y, 0.0], k, wood); }
    if h.far() { return; }
    for x in [-0.45f32, 0.0, 0.45] { h.bar([w * x, 0.18, 0.04], [w * x, t, 0.04], k, wood); }
    h.bar([-w * 0.45, 0.2, 0.05], [0.0, t - 0.05, 0.05], k, shade(wood, 0.92));
    h.bar([w * 0.45, 0.2, 0.05], [0.0, t - 0.05, 0.05], k, shade(wood, 0.92));
}

/// Sheaves leant together with their ears up, and sometimes one laid over them against the rain.
fn stook(h: &mut Hand) {
    let p = h.pal;
    let (straw, ear) = (*p.thatch.rick, shade(*p.thatch.rick, 1.12));
    if h.far() { h.drum([0.0; 3], 0.75, 0.3, 1.4, 4, straw, Some(ear)); return; }
    let many = h.by(6, 4, 1);
    for i in 0..many {
        let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let x = 0.42 * ((i / 2) as f32 - (many / 2 - 1) as f32 * 0.5);
        let (foot, head) = ([x, 0.0, s * 0.46], [x * 0.9, 1.3, s * 0.1]);
        let mid = [(foot[0] + head[0]) * 0.5, 0.72, (foot[2] + head[2]) * 0.5];
        h.tube(foot, mid, 0.24, 0.13, h.by(7, 5, 4), straw, None);
        h.tube(mid, head, 0.13, 0.25, h.by(7, 5, 4), ear, Some(shade(ear, 0.94)));
        if h.near() { h.tube([mid[0], 0.68, mid[2]], [mid[0], 0.76, mid[2]], 0.15, 0.15, 6, shade(straw, 0.72), None); }
    }
}

fn cock(h: &mut Hand) {
    let c = h.one(&[*h.pal.thatch.rick, shade(*h.pal.thatch.farmhouse, 1.06), shade(*h.pal.thatch.rick, 0.94)], 1);
    let r = 1.0 + 0.16 * h.luck(2);
    h.turned([0.0; 3], &[[r, 0.0], [r * 1.05, 0.35], [r * 0.82, 1.05], [r * 0.4, 1.65], [0.0, 1.95]], h.by(9, 7, 5), c);
}

/// Round ones lie on their sides, square ones are piled by threes, and the last are wrapped.
fn bale(h: &mut Hand) {
    let p = h.pal;
    let straw = *p.thatch.rick;
    match h.turn % 4 {
        0 => { for (x, y, z, turned) in [(-0.5f32, 0.0f32, 0.0f32, false), (0.5, 0.0, 0.0, false), (0.0, 0.45, 0.0, true)] { if h.far() && y > 0.0 { continue; } h.soft([x, y, z], if turned { [0.95, 1.1, 0.44] } else { [0.92, 1.15, 0.44] }, 0.05, shade(straw, if turned { 1.05 } else { 0.98 })); if h.near() { for q in [-0.24f32, 0.24] { h.block([x + q, y - 0.004, z], [0.035, 1.17, 0.452], shade(straw, 0.66)); } } } }
        n => {
            let wrapped = n == 3;
            let c = if wrapped { *p.walls.limewash } else { straw };
            let (r, half) = (0.72, 0.62);
            h.tube([-half, r - 0.02, 0.0], [half, r - 0.02, 0.0], r, r, h.by(14, 9, 6), c, Some(shade(c, 0.86)));
            if h.near() { for q in [0.45f32, 0.22] { for s in [-1.0f32, 1.0] { h.disc([s * (half + 0.012 + 0.01 * (0.5 - q)), r, 0.0], r * (q + 0.3), 12, [s, 0.0, 0.0], shade(c, if q > 0.3 { 0.94 } else { 0.8 })); } } }
        }
    }
}

/// A row of whatever grows: tufts side by side, of the colour the scene says.
fn row(h: &mut Hand, ink: Ink, tall: f32) {
    let p = h.pal;
    let c = match ink {
        Ink::Leaf | Ink::Grass => leaf(*p.foliage.vegetables),
        Ink::DarkLeaf | Ink::Needle => leaf(*p.foliage.hedge),
        Ink::PaleLeaf => leaf(shade(*p.foliage.vegetables, 1.25)),
        Ink::Blossom | Ink::Limewash => *p.goods.cloth,
        Ink::Mud => *p.ground.garden_bed,
        _ => *p.thatch.rick,
    };
    let n = h.by(14, 6, 1);
    let step = LONG / n as f32;
    for i in 0..n {
        let x = -LONG * 0.5 + step * (i as f32 + 0.5);
        let t = tall * (0.86 + 0.28 * h.luck(i as i32));
        let (a, b) = (step * 0.5, 0.36);
        for (q, s) in [([x - a, b], [0.0f32, 1.0f32]), ([x + a, b], [1.0, 0.0]), ([x + a, -b], [0.0, -1.0]), ([x - a, -b], [-1.0, 0.0])].windows(2).map(|w| ((w[0].0, w[1].0), w[0].1)) { h.face(&[[q.0[0], 0.0, q.0[1]], [q.1[0], 0.0, q.1[1]], [x, t, 0.0]], shade(c, 0.94), [s[0], 0.6, s[1]]); }
        h.face(&[[x - a, 0.0, -b], [x - a, 0.0, b], [x, t, 0.0]], shade(c, 1.04), [-1.0, 0.6, 0.0]);
    }
}

// ---------------------------------------------------------------- about the farm

pub(crate) fn farm(f: &FarmPart, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    match f {
        FarmPart::Corral => corral(&mut h),
        FarmPart::Woodpile => woodpile(&mut h),
        FarmPart::Privy => privy(&mut h),
        FarmPart::Garage { decade } => garage(&mut h, *decade),
        FarmPart::PlotShed => plot_shed(&mut h),
        _ => return None,
    }
    h.done()
}

/// Poles tied to posts, a chute at one side, a trough and a lean-to.
fn corral(h: &mut Hand) {
    let p = h.pal;
    let (w, d) = (24.0f32, 18.0f32);
    let wood = *p.timber.logs;
    let corner = [[-w * 0.5, d * 0.5], [w * 0.5, d * 0.5], [w * 0.5, -d * 0.5], [-w * 0.5, -d * 0.5]];
    for i in 0..4 {
        let (a, b) = (corner[i], corner[(i + 1) % 4]);
        let l = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        let (n, _) = share(l, h.by(2.8, 5.0, 12.0));
        for k in 0..n { let t = k as f32 / n as f32; let q = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]; h.tube([q[0], 0.0, q[1]], [q[0], 1.75, q[1]], 0.13, 0.11, h.by(6, 4, 4), wood, Some(*p.timber.planks)); }
        // The gate stands open in the front.
        let gap = i == 0;
        for y in if h.far() { vec![1.0f32] } else { vec![0.5f32, 1.0, 1.5] } {
            if gap { h.bar([a[0], y, a[1]], [-2.0, y, a[1]], h.by(0.14, 0.2, 0.36), wood); h.bar([2.0, y, a[1]], [b[0], y, b[1]], h.by(0.14, 0.2, 0.36), wood); h.bar([2.0, y, a[1]], [3.0, y, a[1] - 3.6], h.by(0.1, 0.16, 0.3), *p.timber.planks); } else { h.bar([a[0], y, a[1]], [b[0], y, b[1]], h.by(0.14, 0.2, 0.36), wood); }
        }
    }
    h.bar([0.0, 0.5, 0.0], [0.0, 0.5, -d * 0.5], h.by(0.14, 0.2, 0.3), wood);
    h.bar([0.0, 1.2, 0.0], [0.0, 1.2, -d * 0.5], h.by(0.14, 0.2, 0.3), wood);
    h.block([-w * 0.3, 0.0, 3.0], [3.4, 0.9, 0.6], *p.timber.boards);
    h.face(&[[-w * 0.3 - 1.6, 0.62, 3.36], [-w * 0.3 + 1.6, 0.62, 3.36], [-w * 0.3 + 1.6, 0.62, 2.64], [-w * 0.3 - 1.6, 0.62, 2.64]], *p.water.river, [0.0, 1.0, 0.0]);
    let (x, z) = (w * 0.31, -d * 0.5 + 2.2);
    for (a, b, t) in [(-4.0f32, 1.8f32, 2.5f32), (0.0, 1.8, 2.5), (4.0, 1.8, 2.5), (-4.0, -1.8, 3.3), (0.0, -1.8, 3.3), (4.0, -1.8, 3.3)] { h.bar([x + a * 0.95, 0.0, z + b], [x + a * 0.95, t, z + b], h.by(0.2, 0.26, 0.36), wood); }
    h.sheet(&[[x - 4.3, 2.45, z + 2.3], [x + 4.3, 2.45, z + 2.3], [x + 4.3, 3.4, z - 2.1], [x - 4.3, 3.4, z - 2.1]], *p.roofs.sheet_iron, [0.0, 1.0, 0.3]);
}

fn woodpile(h: &mut Hand) {
    let p = h.pal;
    let (w, d) = (3.0f32, 0.9f32);
    let (bark, end) = (*p.timber.logs, *p.timber.planks);
    for s in [-1.0f32, 1.0] { h.block([s * w * 0.5, 0.0, 0.0], [0.12, 0.7, 1.5], *p.timber.headframe); }
    if h.far() { h.block([0.0; 3], [w, d, 1.2], bark); return; }
    let r = h.by(0.13, 0.2, 0.3);
    let (n, step) = share(w - 0.2, r * 2.02);
    let rows = (1.2 / (r * 1.78)) as usize;
    for k in 0..rows { for i in 0..n - k % 2 { if k + 1 == rows && h.luck((k * 30 + i) as i32) < 0.4 { continue; } let x = -(w - 0.2) * 0.5 + step * (i as f32 + 0.5 + 0.5 * (k % 2) as f32); let y = r + r * 1.78 * k as f32; let c = shade(bark, 0.9 + 0.2 * h.luck((k * 30 + i) as i32 + 7)); h.tube([x, y, -d * 0.5], [x, y, d * 0.5], r, r, h.by(6, 5, 4), c, Some(shade(end, 0.9 + 0.16 * h.luck((k * 30 + i) as i32 + 90)))); } }
    // The block one splits it on, with the axe in it.
    h.drum([w * 0.5 + 0.7, 0.0, 0.35], 0.28, 0.26, 0.5, h.by(9, 6, 4), bark, Some(end));
    h.bar([w * 0.5 + 0.7, 0.55, 0.35], [w * 0.5 + 1.15, 1.05, 0.5], h.by(0.05, 0.08, 0.1), end);
    h.block([w * 0.5 + 0.68, 0.48, 0.34], [0.07, 0.22, 0.18], *p.iron.steelwork);
}

fn privy(h: &mut Hand) {
    let p = h.pal;
    let boards = h.one(&[*p.timber.boards, *p.timber.fence, *p.timber.barn_tarred, *p.brick.red], 1);
    let roof = h.one(&[*p.slate.works, *p.roofs.tile_dark, *p.timber.fence], 2);
    let door = [hole(FRONT, 0.0, 0.05, 0.75, 1.75, door(h.paint()))];
    h.body(&Body::new([0.0; 3], [1.35, 1.35, 1.95], boards, *p.stone.sill, *p.walls.window_frame).holes(&door));
    h.sheet(&[[-0.85, 2.05, 0.85], [0.85, 2.05, 0.85], [0.85, 2.42, -0.85], [-0.85, 2.42, -0.85]], roof, [0.0, 1.0, 0.2]);
    for s in [-1.0f32, 1.0] { h.face(&[[s * 0.675, 1.95, 0.675], [s * 0.675, 1.95, -0.675], [s * 0.675, 2.36, -0.675], [s * 0.675, 2.06, 0.675]], shade(boards, 0.93), [s, 0.0, 0.0]); }
    h.face(&[[-0.675, 1.95, -0.675], [0.675, 1.95, -0.675], [0.675, 2.36, -0.675], [-0.675, 2.36, -0.675]], shade(boards, 0.86), [0.0, 0.0, -1.0]);
    // A moon is cut in the door.
    if h.near() { h.disc([0.0, 1.45, 0.62], 0.1, 8, [0.0, 0.0, 1.0], *p.smoke.soot); h.disc([0.05, 1.48, 0.625], 0.08, 8, [0.0, 0.0, 1.0], h.paint()); }
}

/// A room for the motor car. The first are of boards or brick with two leaves to open; those of the years
/// after the war have a flat roof and one leaf that swings up; the latest take two cars, and one fills up there.
fn garage(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let white = *p.walls.window_frame;
    let doors = h.one(&[*p.vehicles.engine, *p.roofs.sheet_iron, *p.timber.door, white], 5);
    match decade {
        ..194 => {
            let (w, d) = (3.0, 5.4);
            let boards = h.turn % 3 == 1;
            let wall = if boards { h.one(&[*p.timber.barn_tarred, *p.timber.boards, *p.vehicles.engine], 1) } else { h.one(&[*p.brick.red, *p.brick.terrace_orange, *p.walls.limewash], 1) };
            let roof = h.one(&[*p.roofs.tile_dark, *p.slate.house, *p.roofs.tile_orange], 2);
            h.body(&Body::new([0.0; 3], [w, d, 2.35], wall, white, white).top(Top::Across(1.1, GABLES), roof).holes(&[hole(FRONT, 0.0, 0.0, 2.3, 2.1, leaves(doors, false)), hole(RIGHT, 0.6, 0.9, 0.9, 0.8, CASEMENT)]));
        }
        ..198 => {
            let (w, d) = (2.9, 5.4);
            let wall = h.one(&[*p.modern.concrete, *p.brick.pale, *p.brick.terrace_brown], 1);
            h.body(&Body::new([0.0; 3], [w, d, 2.35], wall, white, white).top(Top::Flat(0.12), *p.modern.felt).holes(&[hole(LEFT, 0.8, 1.2, 0.9, 0.6, CASEMENT)]));
            up_and_over(h, [0.0, 0.0, d * 0.5], 2.3, h.bright()[usize::from(h.turn) % 4], h.turn % 2 == 0);
        }
        _ => {
            let (w, d) = (5.2, 5.6);
            let wall = h.one(&[*p.brick.pale, *p.modern.render, *p.brick.terrace_orange, *p.modern.cladding_timber], 1);
            let roof = h.one(&[*p.roofs.tile_dark, *p.slate.house, *p.roofs.tile_dark], 2);
            if decade >= 201 { h.body(&Body::new([0.0; 3], [w, d, 2.7], wall, white, *p.modern.mullion).top(Top::Flat(0.25), *p.modern.green_roof)); } else { h.body(&Body::new([0.0; 3], [w, d, 2.5], wall, white, white).top(Top::Across(1.7, GABLES), roof)); }
            up_and_over(h, [0.0, 0.0, d * 0.5], 4.4, if decade >= 201 { *p.modern.mullion } else { white }, true);
            // Where the current comes out for the car.
            if decade >= 201 && !h.far() { h.soft([w * 0.5 - 0.25, 1.05, d * 0.5 + 0.1], [0.3, 0.18, 0.5], 0.06, *p.modern.cladding_white); h.bars(&[[w * 0.5 - 0.25, 1.1, d * 0.5 + 0.2], [w * 0.5 - 0.25, 0.5, d * 0.5 + 0.3], [w * 0.5 - 0.25, 1.0, d * 0.5 + 0.2]], h.by(0.05, 0.08, 0.1), *p.vehicles.tyres); }
        }
    }
}

/// A leaf as wide as the car that swings up under the roof, with the ribs that keep it stiff.
fn up_and_over(h: &mut Hand, [x, y, z]: P, wide: f32, col: Rgba, upright: bool) {
    let high = 2.05;
    h.face(&[[x - wide * 0.5, y + 0.04, z + 0.05], [x + wide * 0.5, y + 0.04, z + 0.05], [x + wide * 0.5, y + high, z + 0.05], [x - wide * 0.5, y + high, z + 0.05]], col, [0.0, 0.0, 1.0]);
    if h.far() { return; }
    let line = shade(col, 0.8);
    if upright { let (n, step) = share(wide - 0.3, h.by(0.36, 0.7, 2.0)); for i in 1..n { let q = x - (wide - 0.3) * 0.5 + step * i as f32; h.face(&[[q - 0.035, y + 0.2, z + 0.07], [q + 0.035, y + 0.2, z + 0.07], [q + 0.035, y + high - 0.16, z + 0.07], [q - 0.035, y + high - 0.16, z + 0.07]], line, [0.0, 0.0, 1.0]); } }
    else { let n = h.by(5, 3, 1); for i in 1..n { let q = y + high * i as f32 / n as f32; h.face(&[[x - wide * 0.5 + 0.1, q - 0.04, z + 0.07], [x + wide * 0.5 - 0.1, q - 0.04, z + 0.07], [x + wide * 0.5 - 0.1, q + 0.04, z + 0.07], [x - wide * 0.5 + 0.1, q + 0.04, z + 0.07]], line, [0.0, 0.0, 1.0]); } }
    if h.near() { h.block([x, y + 0.95, z + 0.1], [0.22, 0.08, 0.06], *h.pal.vehicles.brightwork); }
}

/// The shed on a rented bed, put together from whatever came to hand: boards of three colours, somebody's old
/// front door, tarred felt or a sheet of iron, and a barrel for the rain.
fn plot_shed(h: &mut Hand) {
    let p = h.pal;
    let (w, d) = (1.9 + 0.5 * h.luck(3), 1.6);
    let boards = h.one(&[*p.timber.boards, *p.timber.barn_tarred, *p.vehicles.engine, *p.timber.fence], 1);
    let roof = h.one(&[*p.modern.felt, *p.roofs.sheet_iron, *p.modern.felt, *p.vehicles.tarpaulin], 2);
    let leans = h.turn % 2 == 0;
    let holes = [hole(FRONT, w * 0.22, 0.05, 0.75, 1.7, door(h.paint())), hole(FRONT, -w * 0.24, 0.9, 0.6, 0.55, CASEMENT)];
    let body = Body::new([0.0; 3], [w, d, 1.85], boards, boards, *p.walls.window_frame).holes(&holes);
    if leans {
        h.body(&body);
        h.sheet(&[[-w * 0.5 - 0.15, 1.9, d * 0.5 + 0.25], [w * 0.5 + 0.15, 1.9, d * 0.5 + 0.25], [w * 0.5 + 0.15, 2.3, -d * 0.5 - 0.1], [-w * 0.5 - 0.15, 2.3, -d * 0.5 - 0.1]], roof, [0.0, 1.0, 0.2]);
        for s in [-1.0f32, 1.0] { h.face(&[[s * w * 0.5, 1.85, d * 0.5], [s * w * 0.5, 1.85, -d * 0.5], [s * w * 0.5, 2.24, -d * 0.5], [s * w * 0.5, 1.94, d * 0.5]], shade(boards, 0.93), [s, 0.0, 0.0]); }
        h.face(&[[-w * 0.5, 1.85, -d * 0.5], [w * 0.5, 1.85, -d * 0.5], [w * 0.5, 2.24, -d * 0.5], [-w * 0.5, 2.24, -d * 0.5]], shade(boards, 0.86), [0.0, 0.0, -1.0]);
    } else { h.body(&body.top(Top::Pitched(0.6, GABLES), roof)); }
    if h.far() { return; }
    // A sheet of it was not enough for the whole side.
    if h.near() { h.plate([0.0; 3], [w, d], RIGHT, [-0.5, 0.1], [0.15, 1.2], 0.03, *p.timber.planks); }
    h.drum([w * 0.5 + 0.42, 0.0, d * 0.3], 0.3, 0.34, 0.85, h.by(8, 6, 5), *p.timber.barn_tarred, Some([p.water.river[0], p.water.river[1], p.water.river[2], crate::old::colour::settles::ICE]));
    // Glass over the seedlings.
    let x = -w * 0.5 - 0.75;
    h.block([x, 0.0, 0.2], [1.1, 1.5, 0.25], *p.timber.planks);
    h.face(&[[x - 0.5, 0.29, 0.9], [x + 0.5, 0.29, 0.9], [x + 0.5, 0.44, -0.5], [x - 0.5, 0.44, -0.5]], *p.glass.roof_light, [0.0, 1.0, 0.2]);
    if h.near() { h.bar([w * 0.5 + 0.06, 0.0, -0.1], [w * 0.5 + 0.02, 1.25, -0.25], 0.05, *p.timber.scaffold_pole); h.block([w * 0.5 + 0.08, 0.0, -0.08], [0.05, 0.2, 0.28], *p.iron.plate); }
}

/// Poles that lean together in two rows with one along their heads, and what climbs up them.
fn beans(h: &mut Hand) {
    let p = h.pal;
    let (w, d, t) = (3.2f32, 0.95f32, 2.1f32);
    let pole = *p.timber.scaffold_pole;
    let n = h.by(6, 4, 2);
    let greens = [leaf(shade(*p.foliage.hedge, 1.18)), leaf(shade(*p.foliage.hedge, 1.02)), leaf(shade(*p.flora.hawthorn, 1.12))];
    if h.far() { for s in [-1.0f32, 1.0] { h.face(&[[-w * 0.5, 0.0, s * d * 0.5], [w * 0.5, 0.0, s * d * 0.5], [w * 0.5, t, 0.0], [-w * 0.5, t, 0.0]], greens[0], [0.0, 0.3, s]); } return; }
    h.bar([-w * 0.5 - 0.15, t - 0.12, 0.0], [w * 0.5 + 0.15, t - 0.12, 0.0], h.by(0.05, 0.08, 0.1), pole);
    for i in 0..n {
        let x = w * (i as f32 / (n - 1) as f32 - 0.5);
        for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            h.bar([x, 0.0, s * d * 0.5], [x, t + 0.12, -s * 0.07], h.by(0.045, 0.075, 0.1), pole);
            // A ragged strip of leaves, wide at the knee and narrow at the head.
            let top = t * (0.78 + 0.22 * h.luck((i * 2 + k) as i32));
            let at = |u: f32, a: f32| [x + a, top * u, s * d * 0.5 * (1.0 - top / t * u) + s * 0.05];
            let r = w / n as f32 * 0.55;
            let c = greens[(i + k * 2 + usize::from(h.turn)) % 3];
            h.face(&[at(0.06, -r * 0.6), at(0.06, r * 0.5), at(0.42, r), at(0.42, -r)], shade(c, 0.88), [0.0, 0.3, s]);
            h.face(&[at(0.42, -r), at(0.42, r), at(1.0, r * 0.3), at(1.0, -r * 0.4)], c, [0.0, 0.4, s]);
            if h.near() { for j in 0..3 { let q = at(0.3 + 0.2 * j as f32, r * (h.luck((i * 6 + k * 3 + j) as i32) - 0.5)); h.block([q[0], q[1], q[2] + s * 0.04], [0.1, 0.05, 0.1], *p.vehicles.engine_red); } }
        }
    }
}

// ---------------------------------------------------------------- work under way

/// Poles, boards and ladders round whatever is going up.
pub(crate) fn scaffold(wide: f32, deep: f32, tall: f32, steel: bool, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let h = &mut h;
    let p = h.pal;
    let (pole, board) = if steel { (*p.modern.shed_roof, *p.timber.scaffold_board) } else { (*p.timber.scaffold_pole, *p.timber.scaffold_board) };
    let t = if steel { h.by(0.07, 0.13, 0.3) } else { h.by(0.14, 0.2, 0.34) };
    let lift = h.by(2.0, 2.0, tall.max(2.0));
    let floors = (tall / lift).ceil().max(1.0) as usize;
    let inner = 0.95;
    let corner = |k: f32| [[-wide * 0.5 + k, deep * 0.5 - k], [wide * 0.5 - k, deep * 0.5 - k], [wide * 0.5 - k, -deep * 0.5 + k], [-wide * 0.5 + k, -deep * 0.5 + k]];
    let (out, ins) = (corner(0.0), corner(inner));
    for side in 0..4 {
        let j = (side + 1) % 4;
        let (a, b, c, e) = (out[side], out[j], ins[side], ins[j]);
        let l = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        let (n, _) = share(l, h.by(2.4, 4.0, 10.0));
        let at = |k: f32, p: [f32; 2], q: [f32; 2], y: f32| [p[0] + (q[0] - p[0]) * k, y, p[1] + (q[1] - p[1]) * k];
        for i in 0..n {
            let k = i as f32 / n as f32;
            // Poles of wood are never of one length.
            let up = tall + if steel { 1.05 } else { 0.7 + 0.9 * h.luck((side * 20 + i) as i32) };
            h.bar(at(k, a, b, 0.0), at(k, a, b, up), t, pole);
            if h.near() { h.bar(at(k, c, e, 0.0), at(k, c, e, tall), t, pole); }
            if !h.far() && (i + side) % 3 == 0 { h.bar(at(k, a, b, 0.0), at((k + 1.0 / n as f32).min(1.0), a, b, tall), t * 0.8, pole); }
        }
        for f in 1..=floors {
            let y = (lift * f as f32).min(tall);
            h.bar(at(0.0, a, b, y - 0.1), at(1.0, a, b, y - 0.1), t, pole);
            if h.far() { continue; }
            h.sheet(&[[a[0], y, a[1]], [b[0], y, b[1]], [e[0], y, e[1]], [c[0], y, c[1]]], if f % 2 == 0 { board } else { shade(board, 0.94) }, [0.0, 1.0, 0.0]);
            h.bar(at(0.0, a, b, y + 0.95), at(1.0, a, b, y + 0.95), t * 0.8, pole);
        }
        // Ladders from floor to floor in the front.
        if side == 0 && h.near() { for f in 0..floors.min(6) { let y = lift * f as f32; let x = -wide * 0.5 + 1.0 + (wide * 0.3) * (f % 2) as f32; for q in [-0.22f32, 0.22] { h.bar([x + q, y, a[1] - 0.15], [x + q + 0.5, y + lift + 0.7, a[1] - 0.5], 0.05, board); } for r in 0..5 { let u = (r as f32 + 0.5) / 5.0; h.bar([x - 0.22 + 0.5 * u, y + (lift + 0.7) * u, a[1] - 0.15 - 0.35 * u], [x + 0.22 + 0.5 * u, y + (lift + 0.7) * u, a[1] - 0.15 - 0.35 * u], 0.04, board); } } }
        // Later a net hangs on it, so that nothing falls on those who pass.
        if steel && !h.far() && (side + usize::from(turn)) % 2 == 0 && tall > 4.0 { let net = if turn % 3 == 0 { *p.modern.cladding_green } else { *p.modern.cladding_blue }; let y0 = lift; for i in 0..n { if (i + side) % 3 == 1 { continue; } let (k0, k1) = (i as f32 / n as f32, (i as f32 + 0.94) / n as f32); let mid = at((k0 + k1) * 0.5, a, b, 0.0); h.sheet(&[at(k0, a, b, y0), at(k1, a, b, y0), at(k1, a, b, tall), at(k0, a, b, tall)].map(|q| [q[0] * 1.004, q[1], q[2] * 1.004]), net, [mid[0] * if side % 2 == 1 { 1.0 } else { 0.0 }, 0.0, mid[2] * if side % 2 == 0 { 1.0 } else { 0.0 }]); } }
    }
    std::mem::replace(h, Hand::new(turn, detail)).done()
}

/// A mast of lattice, an arm that reaches over the whole site, and blocks of concrete to hold it
/// level.
pub(crate) fn tower_crane(tall: f32, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let p = h.pal;
    let c = [*p.vehicles.warning, *p.vehicles.digger, *p.vehicles.liveries_late[0], *p.vehicles.warning][usize::from(turn) % 4];
    h.block([0.0; 3], [4.4, 4.4, 0.7], *p.modern.concrete);
    let y = tall * 0.9;
    h.lattice([0.0, 0.7, 0.0], [1.9, 1.9], y - 0.7, (tall / 2.6) as usize, h.by(0.18, 0.26, 0.5), c);
    h.block([0.0, y, 0.0], [2.3, 2.3, 0.7], *p.iron.plate);
    let swing = f32::from(turn) / 8.0 * TAU;
    let long = (tall * 0.85).clamp(16.0, 52.0);
    h.within([0.0, y + 0.7, 0.0], swing, |h| {
        let head = tall * 0.13 + 2.0;
        h.lattice([0.0; 3], [1.7, 0.3], head, 3, h.by(0.16, 0.22, 0.4), c);
        h.girder([0.0, 0.5, 0.9], [0.0, 0.5, long], 1.3, 1.3, (long / 2.2) as usize, h.by(0.14, 0.22, 0.45), c);
        h.girder([0.0, 0.5, -0.9], [0.0, 0.5, -long * 0.3], 0.9, 1.3, 5, h.by(0.14, 0.22, 0.45), c);
        for z in [long * 0.72, long * 0.34] { h.bar([0.0, head, 0.0], [0.0, 1.8, z], h.by(0.08, 0.13, 0.26), *p.iron.plate); }
        h.bar([0.0, head, 0.0], [0.0, 1.2, -long * 0.28], h.by(0.08, 0.13, 0.26), *p.iron.plate);
        for i in 0..3 { h.block([0.0, -1.5, -long * 0.3 + 0.55 + 0.75 * i as f32], [1.8, 0.65, 2.3], if i % 2 == 0 { *p.modern.concrete } else { shade(*p.modern.concrete, 0.9) }); }
        h.block([1.35, -0.3, 0.9], [1.2, 1.5, 1.9], *p.modern.cladding_white);
        if !h.far() { h.plate([1.35, -0.3, 0.9], [1.2, 1.5], FRONT, [-0.5, 0.5], [0.5, 1.7], 0.03, *p.vehicles.window); h.plate([1.35, -0.3, 0.9], [1.2, 1.5], RIGHT, [-0.6, 0.6], [0.7, 1.6], 0.03, *p.vehicles.window); }
        // What it carries hangs from a small carriage that runs along the arm.
        let z = long * (0.42 + 0.4 * h.luck(3));
        let low = -tall * (0.2 + 0.4 * h.luck(4));
        h.block([0.0, 0.2, z], [1.4, 1.2, 0.3], *p.iron.plate);
        for a in [-0.25f32, 0.25] { h.bar([a, 0.2, z], [a * 0.5, low, z], h.by(0.05, 0.09, 0.2), *p.iron.plate); }
        h.block([0.0, low - 0.5, z], [0.4, 0.4, 0.5], *p.vehicles.warning);
        match turn % 3 {
            0 => { for a in [-1.0f32, 1.0] { h.bar([0.0, low - 0.5, z], [a * 1.8, low - 1.9, z], h.by(0.05, 0.09, 0.2), *p.rail.rope); } for i in 0..3 { h.block([0.0, low - 2.3 + 0.13 * i as f32, z], [5.0, 0.3, 0.12], *p.iron.steelwork); } }
            1 => { h.turned([0.0, low - 2.3, z], &[[0.35, 0.0], [0.7, 0.7], [0.75, 1.5], [0.65, 1.5]], h.by(9, 6, 4), *p.iron.steelwork); h.bar([0.0, low - 0.5, z], [0.0, low - 0.8, z], 0.1, *p.iron.plate); }
            _ => { for a in [-1.0f32, 1.0] { h.bar([0.0, low - 0.5, z], [a * 0.7, low - 1.5, z], h.by(0.05, 0.09, 0.2), *p.rail.rope); } h.block([0.0, low - 2.4, z], [1.6, 1.1, 0.9], *p.goods.bricks); }
        }
    });
    h.done()
}

// ---------------------------------------------------------------- without a roof

/// What stands when the roof has fallen in: walls of unlike height with holes where the windows
/// were, a stack that would not fall, rubble within, and what grows where nobody sweeps.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shell(wide: f32, deep: f32, tall: f32, wall: Ink, house: bool, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let p = h.pal;
    let c = match wall { Ink::GreyStone => *p.stone.works, Ink::PaleStone => *p.stone.limestone, Ink::Limewash | Ink::Plaster => shade(*p.walls.limewash, 0.92), Ink::DarkBrick => *p.brick.dark, Ink::YellowBrick => shade(*p.walls.ochre, 0.85), Ink::Timber | Ink::DarkTimber => *p.timber.fence, Ink::Concrete => shade(*p.modern.concrete, 0.94), Ink::Mud => *p.ground.street_earth, _ => shade(*p.brick.red, 0.94) };
    let sooty = [c[0] * 0.8 + 0.01, c[1] * 0.8 + 0.01, c[2] * 0.8 + 0.01, c[3]];
    let thick = 0.42;
    let each = 2.8f32;
    let corner = [[-wide * 0.5, deep * 0.5], [wide * 0.5, deep * 0.5], [wide * 0.5, -deep * 0.5], [-wide * 0.5, -deep * 0.5]];
    let bay = if house { 2.0 } else { 2.9 };
    for side in 0..4 {
        let (a, b) = (corner[side], corner[(side + 1) % 4]);
        let l = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        let (n, step) = share(l, h.by(bay, bay * 1.4, l));
        let (ux, uz) = ((b[0] - a[0]) / l, (b[1] - a[1]) / l);
        // Out of the wall is a quarter turn from along it.
        let (ox, oz) = (-uz, ux);
        // Highest at the corners, which hold each other.
        let high = |i: usize, h: &Hand| { let k = i as f32 / n as f32; let edge = (2.0 * k - 1.0).abs(); (tall * (0.3 + 0.4 * h.luck((side * 40 + i % n.max(1)) as i32) + 0.42 * edge * edge)).min(tall) };
        let at = |u: f32, y: f32, inward: f32| [a[0] + ux * u - ox * inward, y, a[1] + uz * u - oz * inward];
        let k = [1.0, 0.93, 0.86, 0.95][side];
        for i in 0..n {
            let (u0, u1) = (step * i as f32, step * (i + 1) as f32);
            let (y0, y1) = (high(i, &h), high(i + 1, &h));
            for (inward, s, col) in [(0.0f32, 1.0f32, shade(c, k)), (thick, -1.0, shade(sooty, k * 0.9))] {
                let toward = [ox * s, 0.0, oz * s];
                let mut from = 0.0;
                let low = y0.min(y1);
                if !h.far() {
                    let mut f = 0;
                    while each * (f as f32 + 1.0) < low + 0.4 {
                        let base = each * f as f32;
                        let (h0, h1) = (base + if f == 0 && i == n / 2 && side == 0 { 0.0 } else { 0.9 }, base + 2.15);
                        let (w0, w1) = (u0 + step * 0.28, u1 - step * 0.28);
                        let top = base + each;
                        for q in [[u0, u1, base, h0], [u0, w0, h0, h1], [w1, u1, h0, h1], [u0, u1, h1, top]] { if q[3] - q[2] > 0.02 { h.face(&[at(q[0], q[2], inward), at(q[1], q[2], inward), at(q[1], q[3], inward), at(q[0], q[3], inward)], if q[2] < 0.1 { shade(col, 0.9) } else { col }, toward); } }
                        // The sides of the hole.
                        if s > 0.0 { for (u, d) in [(w0, 1.0f32), (w1, -1.0)] { h.face(&[at(u, h0, 0.0), at(u, h0, thick), at(u, h1, thick), at(u, h1, 0.0)], shade(col, 0.72), [ux * d, 0.0, uz * d]); } h.face(&[at(w0, h0, 0.0), at(w1, h0, 0.0), at(w1, h0, thick), at(w0, h0, thick)], shade(col, 1.05), [0.0, 1.0, 0.0]); }
                        from = top;
                        f += 1;
                    }
                }
                if y0.max(y1) > from { h.face(&[at(u0, from, inward), at(u1, from, inward), at(u1, y1.max(from), inward), at(u0, y0.max(from), inward)], col, toward); }
            }
            h.face(&[at(u0, y0, 0.0), at(u1, y1, 0.0), at(u1, y1, thick), at(u0, y0, thick)], shade(c, 1.12), [0.0, 1.0, 0.0]);
        }
    }
    if h.far() { return h.done(); }
    if house { let x = wide * 0.5 - 0.6; h.stack(x, 0.0, 0.0, tall + 1.6, [0.9, 0.7], 1); } else { for i in 0..3 { let z = deep * (-0.3 + 0.3 * i as f32); h.bar([-wide * 0.46, 0.3 + 0.4 * i as f32, z], [wide * (0.05 + 0.1 * i as f32), tall * (0.55 + 0.1 * i as f32), z + 0.6], h.by(0.24, 0.3, 0.4), *p.timber.barn_tarred); } }
    for i in 0..h.by(6, 3, 0) { let (u, v, w) = (h.luck(200 + i), h.luck(220 + i), h.luck(240 + i)); let r = 0.6 + 0.9 * w; h.turned([wide * 0.7 * (u - 0.5), 0.0, deep * 0.6 * (v - 0.5)], &[[r, 0.0], [r * 0.6, r * 0.32], [0.0, r * 0.45]], 6, shade(c, 0.86 + 0.2 * w)); }
    let green = leaf(*p.foliage.hedge);
    for i in 0..h.by(5, 3, 0) { let (u, v, w) = (h.luck(300 + i), h.luck(320 + i), h.luck(340 + i)); let r = 0.5 + 0.7 * w; let q = [wide * 0.8 * (u - 0.5), 0.0, deep * 0.8 * (v - 0.5)]; let at = h.at([q[0], r * 0.8, q[2]]); h.b.ball(at, crate::taken::units(r), crate::taken::units(r * 1.1), h.by(7, 5, 4), 4, shade(green, 0.9 + 0.3 * w), w * 5.0); }
    h.done()
}

// ---------------------------------------------------------------- to lift and to lay down

/// Three poles that lean together, a winch at their foot and a stone on the rope: how whoever built
/// by hand got a beam onto a wall.
pub(crate) fn sheers(tall: f32, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let p = h.pal;
    let (wood, pale, rope) = (*p.timber.headframe, *p.timber.boards, *p.rail.rope);
    let thick = h.by(0.26, 0.32, 0.5) * (tall / 14.0).clamp(0.7, 1.3);
    let top = [0.0, tall * 0.97, 0.0];
    let feet = [[-tall * 0.17, 0.0, tall * 0.15], [tall * 0.17, 0.0, tall * 0.15], [0.0, 0.0, -tall * 0.24]];
    for (i, f) in feet.iter().enumerate() {
        // Each goes on a little past the lashing that holds them.
        let past = [top[0] - f[0] * 0.05, tall * (1.0 + 0.012 * i as f32), top[2] - f[2] * 0.05];
        h.tube(*f, past, thick * 0.6, thick * 0.4, h.by(7, 6, 4), if i == 2 { wood } else { shade(wood, 1.12) }, None);
        if !h.far() { h.block(*f, [0.9, 0.9, 0.12], pale); }
    }
    if !h.far() { h.turned([0.0, tall * 0.93, 0.0], &[[thick * 1.3, 0.0], [thick * 1.45, 0.25], [thick * 1.3, 0.5]], 7, rope); }
    // The winch hangs between the two legs in front.
    let y = 1.1;
    let x = tall * 0.17 * (1.0 - y / tall) + 0.1;
    let z = tall * 0.15 * (1.0 - y / tall);
    h.tube([-x, y, z], [x, y, z], 0.16, 0.16, h.by(8, 6, 4), pale, Some(shade(pale, 0.8)));
    if !h.far() {
        h.tube([-0.5, y, z], [0.5, y, z], 0.24, 0.24, 8, rope, None);
        for s in [-1.0f32, 1.0] { for a in [0.4f32, 0.4 + FRAC_PI_2] { let q = [a.cos() * 0.8, a.sin() * 0.8]; h.bar([s * x * 0.72, y - q[1], z - q[0]], [s * x * 0.72, y + q[1], z + q[0]], 0.09, wood); } }
    }
    let line = h.by(0.06, 0.1, 0.2);
    let hangs = tall * (0.3 + 0.3 * h.luck(3));
    h.bar([0.0, tall * 0.92, 0.0], [0.0, y + 0.2, z], line, rope);
    for a in [-0.12f32, 0.12] { h.bar([a, tall * 0.92, 0.0], [a, hangs + 1.4, 0.0], line, rope); }
    h.block([0.0, hangs + 1.0, 0.0], [0.34, 0.24, 0.5], wood);
    load(&mut h, [0.0, hangs, 0.0], turn);
    h.done()
}

/// What hangs on the hook: a dressed stone, a beam, or a tub of mortar.
fn load(h: &mut Hand, [x, y, z]: P, turn: u8) {
    let p = h.pal;
    let line = h.by(0.05, 0.08, 0.16);
    match turn % 3 {
        0 => { h.block([x, y - 0.7, z], [1.3, 0.8, 0.7], *p.stone.limestone); for s in [-1.0f32, 1.0] { h.bar([x, y + 1.0, z], [x + s * 0.55, y, z], line, *p.rail.rope); } }
        1 => { h.block([x, y - 0.4, z], [4.6, 0.34, 0.36], *p.timber.boards); for s in [-1.0f32, 1.0] { h.bar([x, y + 1.0, z], [x + s * 1.3, y, z], line, *p.rail.rope); } }
        _ => { h.turned([x, y - 0.8, z], &[[0.36, 0.0], [0.5, 0.8]], h.by(9, 7, 5), *p.timber.planks); h.disc([x, y - 0.06, z], 0.48, h.by(9, 7, 5), [0.0, 1.0, 0.0], *p.ground.lane_dust); for s in [-1.0f32, 1.0] { h.bar([x, y + 1.0, z], [x + s * 0.46, y, z], line, *p.rail.rope); } }
    }
}

/// A mast held by two stiff legs, an arm that swings from its foot, and an engine with its boiler
/// that winds both: what builders had from the first steam winches to the tower crane.
pub(crate) fn derrick(tall: f32, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let p = h.pal;
    let steel = turn % 2 == 1;
    let c = if steel { *p.iron.steelwork } else { *p.timber.headframe };
    let t = h.by(0.36, 0.42, 0.6);
    let mast = tall * 0.72;
    h.bar([0.0, 0.5, 0.0], [0.0, mast, 0.0], t, c);
    h.block([0.0, 0.0, 0.0], [1.5, 1.5, 0.5], *p.timber.planks);
    let back = tall * 0.42;
    for s in [-1.0f32, 1.0] {
        let foot = [s * back * 0.72, 0.3, -back];
        h.bar([0.0, mast, 0.0], foot, t * 0.8, c);
        h.bar([0.0, 0.4, 0.0], foot, t * 0.7, shade(c, 0.9));
        h.block([foot[0], 0.0, foot[2]], [1.6, 1.6, 0.9], *p.stone.works);
    }
    // The arm, swung somewhere over the work.
    let swing = (f32::from(turn) - 3.5) * 0.24;
    let (long, lift) = (tall * 0.86, 0.95f32);
    let tip = [swing.sin() * long * lift.cos(), 0.9 + long * lift.sin(), swing.cos() * long * lift.cos()];
    if steel && !h.far() { h.girder([0.0, 0.9, 0.4], tip, 0.6, 0.6, (long / 1.6) as usize, h.by(0.1, 0.16, 0.3), c); } else { h.bar([0.0, 0.9, 0.3], tip, t * 0.75, c); }
    let line = h.by(0.06, 0.1, 0.2);
    h.bar([0.0, mast, 0.0], tip, line, *p.iron.plate);
    let hangs = (tip[1] * (0.3 + 0.35 * h.luck(4))).max(1.6);
    h.bar(tip, [tip[0], hangs + 1.4, tip[2]], line, *p.iron.plate);
    h.block([tip[0], hangs + 1.0, tip[2]], [0.34, 0.3, 0.5], *p.iron.plate);
    load(&mut h, [tip[0], hangs, tip[2]], turn);
    // The winch between the legs, with its boiler standing up behind it.
    let z = -back * 0.55;
    h.block([0.0, 0.0, z], [2.3, 3.0, 0.3], *p.timber.planks);
    h.drum([0.0, 0.3, z - 0.8], 0.55, 0.55, 1.9, h.by(11, 8, 6), *p.vehicles.engine_black, Some(shade(*p.vehicles.engine_black, 1.5)));
    h.drum([0.0, 2.2, z - 0.8], 0.14, 0.14, 1.3, h.by(7, 5, 4), *p.vehicles.engine_black, Some(*p.smoke.soot));
    h.tube([-0.8, 0.85, z + 0.7], [0.8, 0.85, z + 0.7], 0.36, 0.36, h.by(10, 7, 5), *p.rail.rope, Some(*p.iron.plate));
    for s in [-1.0f32, 1.0] { h.tube([s * 0.82, 0.85, z + 0.7], [s * 0.96, 0.85, z + 0.7], 0.56, 0.56, h.by(10, 7, 5), *p.walls.lighthouse_red, Some(*p.walls.lighthouse_red)); }
    h.bar([0.0, 1.2, z + 0.7], [0.0, mast * 0.98, 0.0], line, *p.iron.plate);
    h.done()
}

/// A heap as it falls from a cart: as steep as loose stuff lies, not quite round, with a second
/// load against its side and some that rolled away.
pub(crate) fn heap(wide: f32, col: Rgba, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let (r, high) = (wide * 0.5, wide * 0.31);
    let sides = h.by(11, 8, 6);
    let cone = |h: &mut Hand, [cx, cz]: [f32; 2], r: f32, high: f32, n: i32| {
        let at = |h: &Hand, i: usize, k: f32, y: f32| { let i = i % sides; let a = TAU * i as f32 / sides as f32; let j = 0.84 + 0.18 * h.luck(n * 40 + i as i32); [cx + a.cos() * r * k * j, y, cz + a.sin() * r * k * j] };
        let top = [cx + r * 0.05, high, cz - r * 0.04];
        for i in 0..sides {
            let a = TAU * (i as f32 + 0.5) / sides as f32;
            let toward = [a.cos(), 0.9, a.sin()];
            let c = shade(col, 0.88 + 0.16 * h.luck(n * 40 + 20 + i as i32));
            let (p, q, s, t) = (at(h, i, 1.0, 0.0), at(h, i + 1, 1.0, 0.0), at(h, i + 1, 0.52, high * 0.56), at(h, i, 0.52, high * 0.56));
            h.face(&[p, q, s, t], c, toward);
            h.face(&[t, s, top], shade(c, 1.07), toward);
        }
    };
    cone(&mut h, [-r * 0.12, -r * 0.08], r * 0.86, high, 1);
    if !h.far() { cone(&mut h, [r * 0.42, r * 0.3], r * 0.55, high * 0.62, 2); }
    if h.near() {
        for i in 0..7 { let a = i as f32 * 2.4 + 0.6; let k = r * (0.86 + 0.16 * h.luck(300 + i)); let s = (wide * 0.035).clamp(0.05, 0.4); h.within([a.cos() * k, 0.0, a.sin() * k], a, |h| h.block([0.0; 3], [s * 1.3, s, s * 0.8], shade(col, 1.05))); }
    }
    h.done()
}
