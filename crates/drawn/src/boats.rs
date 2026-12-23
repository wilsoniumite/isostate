//! Whatever floats, from a rowing boat to a ship of boxes.
//!
//! All are built with the bow to +x and the water at nought; the hull goes on a little below it, for
//! the swell. A ship says her age by what drives her and where her bridge stands: sails, then a tall
//! thin funnel amidships, then a white house at the stern.
//!
//! A sailing vessel with a turn from 4 up lies at anchor and has her sails furled.

use crate::folk;
use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::{pick, shade};
use crate::stops::steel_box;
use kit::{Detail, Load, Mesh, PersonState, Vehicle, VehicleWhat};
use std::f32::consts::{FRAC_PI_2, PI};

pub(crate) fn make(v: &Vehicle, turn: u8, detail: Detail) -> Option<Mesh> {
    use VehicleWhat::*;
    let mut h = Hand::new(turn, detail);
    match v.what {
        Rowboat => rowboat(&mut h, v),
        NarrowBoat => narrow_boat(&mut h, v),
        Barge => barge(&mut h, v),
        Smack => smack(&mut h, v),
        Trawler => trawler(&mut h, v.decade),
        Tug => tug(&mut h, v.decade),
        Sailer => sailer(&mut h, v),
        Steamer => steamer(&mut h, v),
        MotorShip if v.load == Load::Liquid => tanker(&mut h, v.decade),
        MotorShip => motor_ship(&mut h, v),
        Tanker => tanker(&mut h, v.decade),
        ContainerShip => box_ship(&mut h, v.decade),
        Ferry => ferry(&mut h, v),
        _ => return None,
    }
    h.gone()
}

// ---------------------------------------------------------------- hulls

/// The shape of a hull, in shares of its length.
struct Hull {
    long: f32,
    beam: f32,
    /// The deck over the water amidships, and by how much it rises at the bow and at the stern.
    deck: f32,
    rise: [f32; 2],
    /// How high her sides go on above the deck.
    rail: f32,
    /// Where the bow begins to narrow and where the stern does, counted from the stern.
    bow: f32,
    stern: f32,
    /// How wide the stern is at its end, 0 to 1, and how blunt the bow, 1 a wedge and 2.5 a barge.
    end: f32,
    blunt: f32,
    /// By how much the bow leans out over the water.
    rake: f32,
    side: Rgba,
    foot: Rgba,
    floor: Rgba,
}

impl Hull {
    /// Half her width at a share of her length.
    fn half(&self, u: f32) -> f32 {
        let w = if u < self.stern { let t = u / self.stern; self.end + (1.0 - self.end) * (1.0 - (1.0 - t).powi(2)) } else if u > self.bow { let t = (u - self.bow) / (1.0 - self.bow); 1.0 - t.powf(self.blunt) } else { 1.0 };
        self.beam * 0.5 * w.max(0.0)
    }
    /// The height of her deck there.
    fn top(&self, u: f32) -> f32 { let t = 2.0 * u - 1.0; self.deck + if t > 0.0 { self.rise[0] * t.powi(3) } else { self.rise[1] * -t.powi(3) } }
    fn x(&self, u: f32) -> f32 { self.long * (u - 0.5) }
}

/// Where along her length her ribs stand: finer where she narrows.
fn ribs_at(h: &Hand, s: &Hull) -> Vec<f32> {
    let n = h.by(14, 9, 6);
    let mut shares: Vec<f32> = (0..=n).map(|i| i as f32 / n as f32).collect();
    if !h.far() { shares.extend([0.5 + 0.5 * s.bow, 0.965, s.bow]); shares.sort_by(f32::total_cmp); }
    shares
}

fn hull(h: &mut Hand, s: &Hull) {
    let shares = ribs_at(h, s);
    let line = (s.deck * 0.24).clamp(0.12, 2.4);
    let rib = |u: f32| -> Vec<P> {
        let (x, w, top) = (s.x(u), s.half(u), s.top(u) + s.rail);
        // Toward the water she is a little finer, and her bow stands back.
        let t = ((u - s.bow) / (1.0 - s.bow)).clamp(0.0, 1.0);
        let back = s.rake * t;
        let tuck = ((s.stern * 0.6 - u) / (s.stern * 0.6)).clamp(0.0, 1.0);
        let low = w * (0.93 - 0.28 * t * (1.0 - t) - 0.3 * tuck);
        let mid = w * (0.98 - 0.12 * t * (1.0 - t));
        vec![[x, top, -w], [x - back * 0.6, line, -mid], [x - back, -0.7, -low * 0.94], [x - back, -0.7, low * 0.94], [x - back * 0.6, line, mid], [x, top, w]]
    };
    let ribs: Vec<Vec<P>> = shares.iter().map(|u| rib(*u)).collect();
    let (side, foot) = (s.side, s.foot);
    h.skin(&ribs, false, |_, j| if matches!(j, 0 | 4) { side } else { foot });
    // The stern is closed by a flat board.
    let e = &ribs[0];
    h.face(&[e[0], e[1], e[4], e[5]], shade(side, 0.9), [-1.0, 0.0, 0.0]);
    h.face(&[e[1], e[2], e[3], e[4]], shade(foot, 0.9), [-1.0, 0.0, 0.0]);
    let thick = (s.beam * 0.02).clamp(0.06, 0.5);
    for w in shares.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (ha, hb) = ((s.half(a) - thick).max(0.0), (s.half(b) - thick).max(0.0));
        let (xa, xb) = (s.x(a), s.x(b));
        h.face(&[[xa, s.top(a), -ha], [xb, s.top(b), -hb], [xb, s.top(b), hb], [xa, s.top(a), ha]], s.floor, [0.0, 1.0, 0.0]);
        if s.rail < 0.05 || h.far() { continue; }
        // The rail, and the inside of it.
        for z in [-1.0f32, 1.0] {
            h.face(&[[xa, s.top(a) + s.rail, z * s.half(a)], [xb, s.top(b) + s.rail, z * s.half(b)], [xb, s.top(b) + s.rail, z * hb], [xa, s.top(a) + s.rail, z * ha]], shade(side, 1.35), [0.0, 1.0, 0.0]);
            h.face(&[[xa, s.top(a), z * ha], [xb, s.top(b), z * hb], [xb, s.top(b) + s.rail, z * hb], [xa, s.top(a) + s.rail, z * ha]], shade(s.floor, 0.8), [0.0, 0.0, -z]);
        }
    }
    if s.rail >= 0.05 && !h.far() { let (x, w, y) = (s.x(0.0), s.half(0.0), s.top(0.0)); h.block([x + thick * 0.5, y, 0.0], [thick, w * 2.0, s.rail], side); }
}

/// A stripe along her sides, as high as it is told from the deck down.
fn stripe(h: &mut Hand, s: &Hull, from: f32, high: f32, col: Rgba) {
    if h.far() { return; }
    for w in ribs_at(h, s).windows(2) {
        let (a, b) = (w[0], w[1]);
        if b - a < 1e-4 { continue; }
        for z in [-1.0f32, 1.0] { let p = |u: f32, d: f32| [s.x(u) + if u > 0.99 { 0.06 } else { 0.0 }, s.top(u) + s.rail - d, z * (s.half(u) + 0.06)]; h.face(&[p(a, from + high), p(b, from + high), p(b, from), p(a, from)], col, [0.0, 0.0, z]); }
    }
}

/// White rooms one over another with a row of windows to each. `at` is the middle of their foot.
#[allow(clippy::too_many_arguments)]
fn rooms(h: &mut Hand, [x, y, z]: P, long: f32, wide: f32, floors: usize, each: f32, col: Rgba, step: f32) {
    for f in 0..floors {
        let (l, w) = (long - step * f as f32, wide - 0.35 * step * f as f32);
        let yy = y + each * f as f32;
        h.block([x - step * 0.2 * f as f32, yy, z], [l, w, each], shade(col, if f % 2 == 0 { 1.0 } else { 0.985 }));
        if h.far() { h.plate([x - step * 0.2 * f as f32, yy, z], [l, w], FRONT, [-l * 0.44, l * 0.44], [each * 0.4, each * 0.74], 0.1, *h.pal.vehicles.window); h.plate([x - step * 0.2 * f as f32, yy, z], [l, w], BACK, [-l * 0.44, l * 0.44], [each * 0.4, each * 0.74], 0.1, *h.pal.vehicles.window); continue; }
        for side in 0..4 { let run = if side % 2 == 0 { l } else { w }; let every = (each * 0.75).max(1.3) * h.by(1.0, 1.5, 3.0); let (n, s) = share(run - 0.4, every); for i in 0..n { let m = -(run - 0.4) * 0.5 + s * (i as f32 + 0.5); h.plate([x - step * 0.2 * f as f32, yy, z], [l, w], side, [m - s * 0.28, m + s * 0.28], [each * 0.4, each * 0.76], 0.05, *h.pal.vehicles.window); } }
        // The edge of the deck above.
        h.block([x - step * 0.2 * f as f32, yy + each - 0.08, z], [l + 0.7, w + 0.7, 0.16], shade(col, 0.95));
    }
}

/// A funnel with the colours of its line.
fn funnel(h: &mut Hand, [x, y, z]: P, r: f32, high: f32, lean: f32, body: Rgba, band: Rgba) {
    let n = h.by(12, 8, 5);
    let at = |k: f32| [x - lean * k, y + high * k, z];
    let soot = *h.pal.smoke.soot;
    h.tube(at(0.0), at(0.62), r, r, n, body, None);
    h.tube(at(0.62), at(0.8), r * 1.01, r * 1.01, n, band, None);
    h.tube(at(0.8), at(1.0), r, r, n, soot, Some(soot));
}

fn mast(h: &mut Hand, x: f32, y: f32, high: f32, r: f32, col: Rgba) { h.tube([x, y, 0.0], [x, y + high, 0.0], r, r * 0.55, h.by(7, 5, 4), col, None); }

/// A pole that lifts goods out of a hold, leaning from the foot of its mast.
fn derrick(h: &mut Hand, x: f32, y: f32, high: f32, way: f32, col: Rgba) {
    if h.far() { return; }
    for z in [-1.0f32, 1.0] { h.tube([x, y + 1.0, z * 0.5], [x + way * high * 0.62, y + high * 0.7, z * high * 0.13], high * 0.014 + 0.05, 0.08, h.by(6, 4, 4), col, None); if h.near() { h.bar([x, y + high * 0.95, 0.0], [x + way * high * 0.62, y + high * 0.7, z * high * 0.13], 0.07, *h.pal.iron.plate); } }
}

/// The lid of a hold, or what lies on it.
fn hatch(h: &mut Hand, [x, y]: [f32; 2], [long, wide]: [f32; 2], load: Load, n: i32) {
    let p = h.pal;
    h.block([x, y, 0.0], [long, wide, 1.1], shade(*p.iron.steelwork, 1.05));
    let top = y + 1.1;
    match load {
        Load::Timber => { let c = *p.timber.planks; h.block([x, top, 0.0], [long * 0.98, wide * 1.25, 2.2], c); if !h.far() { for i in 0..4 { let z = wide * (-0.45 + 0.3 * i as f32); h.block([x, top + 2.2, z], [long * 0.98, wide * 0.24, 0.35], shade(c, 0.9 + 0.05 * (i % 2) as f32)); } for k in [-0.3f32, 0.3] { h.block([x + long * k, top, 0.0], [0.2, wide * 1.28, 2.7], *p.iron.plate); } } }
        Load::Coal | Load::Ore | Load::Stone => { let c = [*p.goods.coal, *p.ground.spoil_ironstone, *p.stone.limestone][match load { Load::Coal => 0, Load::Ore => 1, _ => 2 }]; heap(h, [x, top - 0.4, 0.0], [long * 0.94, wide * 0.92], 1.7, c); }
        Load::Cars => for i in 0..((long / 4.6) as i32).max(1) { for z in [-0.28f32, 0.28] { let c = h.motor(n * 10 + i * 2 + i32::from(z > 0.0)); h.car([x - long * 0.5 + 2.3 + 4.6 * i as f32, top, wide * z], 0.0, c); } },
        Load::Containers => for z in [-0.26f32, 0.26] { let c = pick(&p.vehicles.containers, h.luck(n * 3 + i32::from(z > 0.0))); steel_box(h, [x, top, wide * z], long.min(12.2), c); },
        Load::Crates | Load::Barrels | Load::Sacks => for i in 0..h.by(3, 2, 1) { let k = h.by(3.0, 2.0, 1.0); h.soft([x + long * ((i as f32 + 0.5) / k - 0.5), top, wide * 0.1 * ((i % 2) as f32 * 2.0 - 1.0)], [long / k * 0.8, wide * 0.6, 1.3], 0.1, [*p.timber.boards, *p.timber.planks, *p.vehicles.tarpaulin][i % 3]); },
        _ => if !h.far() { for i in 0..h.by(4, 2, 0) { let m = -long * 0.5 + long * (i as f32 + 0.5) / h.by(4.0, 2.0, 1.0); h.block([x + m, top, 0.0], [0.24, wide * 0.98, 0.14], *p.iron.steelwork); } },
    }
}

/// Loose stuff heaped in a long hold.
fn heap(h: &mut Hand, [x, y, z]: P, [long, wide]: [f32; 2], high: f32, col: Rgba) {
    let (a, b) = (long * 0.5, wide * 0.5);
    let ring = |k: f32, m: f32, y: f32| [[x - a * k, y, z + b * m], [x + a * k, y, z + b * m], [x + a * k, y, z - b * m], [x - a * k, y, z - b * m]];
    let k = 1.0 - (wide * 0.32 / long).min(0.5);
    let (lo, hi) = (ring(1.0, 1.0, y), ring(k, 0.34, y + high));
    for (i, n) in [[0.0, 1.0, 1.0], [1.0, 1.0, 0.0], [0.0, 1.0, -1.0], [-1.0, 1.0, 0.0]].into_iter().enumerate() { let j = (i + 1) % 4; h.face(&[lo[i], lo[j], hi[j], hi[i]], shade(col, [1.0, 0.92, 0.85, 0.95][i]), n); }
    h.face(&hi, shade(col, 1.08), [0.0, 1.0, 0.0]);
}

fn crew(h: &mut Hand, at: P, yaw: f32, decade: u8, state: PersonState, n: u8) {
    if !h.near() { return; }
    let dress = match decade { ..182 => 0, 182..192 => 1, 192..197 => 2, _ => 3 };
    folk::figure(h, at, yaw, dress, state, n);
}

// ---------------------------------------------------------------- small boats

fn rowboat(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let paint = [*p.vehicles.boat_hull, *p.vehicles.liveries[0], *p.walls.window_frame, *p.vehicles.liveries[1]][usize::from(h.turn) % 4];
    let s = Hull { long: 4.7, beam: 1.6, deck: 0.14, rise: [0.12, 0.05], rail: 0.42, bow: 0.48, stern: 0.4, end: 0.62, blunt: 1.7, rake: 0.5, side: paint, foot: shade(paint, 0.7), floor: *p.vehicles.boat_deck };
    hull(h, &s);
    if h.far() { return; }
    let wood = *p.timber.planks;
    for x in [-1.4f32, -0.2, 1.1] { h.block([x, 0.36, 0.0], [0.26, 1.42, 0.05], wood); }
    if h.turn >= 4 && v.load == Load::Empty { h.bar([-1.9, 0.5, -0.3], [1.6, 0.52, 0.2], 0.07, wood); return; }
    let dress = match v.decade { ..182 => 0, 182..192 => 1, 192..197 => 2, _ => 3 };
    h.within([-0.25, -0.42, 0.0], -FRAC_PI_2, |h| folk::figure(h, [0.0; 3], 0.0, dress, PersonState::Working, h.turn.wrapping_mul(2) % 8));
    for z in [-1.0f32, 1.0] { h.bar([0.35, 0.72, z * 0.3], [-0.2, 0.08, z * 2.4], h.by(0.06, 0.1, 0.2), wood); h.sheet(&[[-0.05, 0.13, z * 2.1], [-0.3, 0.12, z * 2.1], [-0.4, 0.02, z * 2.75], [-0.18, 0.02, z * 2.75]], wood, [0.0, 1.0, 0.0]); }
}

/// Seven feet wide and seventy long, because the locks are.
fn narrow_boat(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let (red, green, blue, gold) = (*p.vehicles.engine_red, *p.vehicles.engine, *p.vehicles.liveries[1], *p.vehicles.engine_brass);
    let paint = [[red, green], [green, red], [blue, red], [green, gold]][k % 4];
    let s = Hull { long: 21.4, beam: 2.14, deck: 0.35, rise: [0.35, 0.12], rail: 0.42, bow: 0.86, stern: 0.12, end: 0.35, blunt: 1.9, rake: 0.4, side: shade(*p.vehicles.engine_black, 1.3), foot: *p.vehicles.engine_black, floor: *p.vehicles.boat_deck };
    hull(h, &s);
    let dwelling = v.decade >= 197;
    // Where the family lives, or later where they spend their holidays.
    let (long, x) = if dwelling { (15.6, -0.6) } else { (3.6, -7.4) };
    h.soft([x, 0.5, 0.0], [long, 1.8, 1.45], 0.14, paint[0]);
    if !h.far() {
        h.block([x, 1.9, 0.0], [long * 0.98, 1.5, 0.1], paint[1]);
        for z in [FRONT, BACK] {
            h.plate([x, 0.5, 0.0], [long, 1.8], z, [-long * 0.46, long * 0.46], [0.42, 1.1], 0.02, paint[1]);
            let (n, step) = share(long * 0.9, 2.2);
            for i in 0..n { let m = -long * 0.45 + step * (i as f32 + 0.5); if dwelling || i == 0 { h.plate([x, 0.5, 0.0], [long, 1.8], z, [m - 0.4, m + 0.4], [0.52, 1.02], 0.05, *p.walls.window_frame); h.plate([x, 0.5, 0.0], [long, 1.8], z, [m - 0.33, m + 0.33], [0.58, 0.96], 0.07, *p.vehicles.window); } }
            if h.near() { h.plate([x, 0.5, 0.0], [long, 1.8], z, [-long * 0.48, long * 0.48], [1.14, 1.2], 0.03, gold); }
        }
        h.drum([x + long * 0.3, 1.95, 0.4], 0.09, 0.08, 0.75, h.by(8, 6, 4), *p.vehicles.engine_black, None);
        if h.near() { h.drum([x + long * 0.3, 2.45, 0.4], 0.1, 0.1, 0.08, 8, gold, None); h.drum([x - long * 0.1, 1.98, -0.3], 0.15, 0.19, 0.3, 8, red, Some(*p.foliage.vegetables)); }
        // The tiller and whoever steers.
        h.bar([-10.4, 0.7, 0.0], [-9.5, 1.3, 0.0], h.by(0.07, 0.12, 0.2), *p.walls.window_frame);
        crew(h, [-9.75, 0.42, 0.45], -FRAC_PI_2, v.decade, PersonState::Waiting, (k as u8) % 8 | 1);
    }
    if dwelling { return; }
    let (from, to) = (-5.2f32, 8.4f32);
    let (mid, run) = ((from + to) * 0.5, to - from);
    match v.load {
        Load::Empty => {}
        Load::Coal | Load::Ore | Load::Stone => { let c = [*p.goods.coal, *p.ground.spoil_ironstone, *p.stone.limestone][match v.load { Load::Coal => 0, Load::Ore => 1, _ => 2 }]; for i in 0..3 { heap(h, [from + run * (i as f32 + 0.5) / 3.0, 0.55, 0.0], [run / 3.0 * 0.98, 1.85], 0.85, c); } }
        Load::Timber => for (y, z) in [(0.55f32, -0.55f32), (0.55, 0.0), (0.55, 0.55), (0.95, -0.28), (0.95, 0.28)] { h.tube([from, y + 0.2, z], [to, y + 0.2, z], 0.25, 0.23, h.by(7, 5, 4), *p.timber.logs, Some(*p.timber.planks)); },
        // Whatever must keep dry goes under a cloth on a ridge of planks.
        _ => { let c = h.one(&[*p.vehicles.engine_black, *p.vehicles.tarpaulin, *p.vehicles.liveries[3]], 3); h.within([mid, 0.0, 0.0], 0.0, |h| { let l = run * 0.5; for z in [-1.0f32, 1.0] { h.face(&[[-l, 0.72, z * 0.98], [l, 0.72, z * 0.98], [l, 1.6, 0.0], [-l, 1.6, 0.0]], shade(c, 1.25), [0.0, 1.0, z]); } for x in [-1.0f32, 1.0] { h.face(&[[x * l, 0.72, -0.98], [x * l, 0.72, 0.98], [x * l, 1.6, 0.0]], c, [x, 0.0, 0.0]); } if h.near() { for i in 0..7 { let x = -l + run * (i as f32 + 0.5) / 7.0; for z in [-1.0f32, 1.0] { h.bar([x, 0.76, z * 1.0], [x, 1.64, 0.0], 0.05, *p.rail.rope); } } } }); }
    }
    if h.near() { h.block([9.2, 0.7, 0.0], [0.7, 1.2, 0.5], paint[0]); crew(h, [8.7, 0.35, 0.1], FRAC_PI_2, v.decade, PersonState::Walking, 2); }
}

/// The carrier of a great river: under one tan sail with a boy to help, then iron and a motor, then
/// as long as a street.
fn barge(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let load = |h: &mut Hand, from: f32, to: f32, y: f32, wide: f32| {
        let (n, step) = share(to - from, 9.0);
        for i in 0..n {
            let x = from + step * (i as f32 + 0.5);
            match v.load {
                Load::Empty => {}
                Load::Coal | Load::Ore | Load::Stone => { let c = [*p.goods.coal, *p.ground.spoil_ironstone, *p.stone.limestone][match v.load { Load::Coal => 0, Load::Ore => 1, _ => 2 }]; heap(h, [x, y, 0.0], [step * 0.98, wide], wide * 0.24, c); }
                Load::Timber => for r in 0..3 { for c in 0..(4 - r) { let z = (c as f32 - (3 - r) as f32 * 0.5) * wide * 0.23; h.tube([x - step * 0.47, y + 0.4 + 0.62 * r as f32, z], [x + step * 0.47, y + 0.4 + 0.62 * r as f32, z], wide * 0.11, wide * 0.1, h.by(7, 5, 4), *p.timber.logs, Some(*p.timber.planks)); } },
                Load::Containers => for z in [-0.3f32, 0.0, 0.3] { let c = pick(&p.vehicles.containers, h.luck(i as i32 * 5 + (z * 10.0) as i32 + 9)); steel_box(h, [x, y - 1.0, wide * z * 1.02], step.min(6.1) * 0.98, c); },
                Load::Liquid => h.tube([x - step * 0.45, y + 0.5, 0.0], [x + step * 0.45, y + 0.5, 0.0], wide * 0.3, wide * 0.3, h.by(10, 7, 5), *p.vehicles.tank, Some(*p.vehicles.tank)),
                _ => { for (a, z) in [(-0.24f32, -0.22f32), (0.22, 0.2), (-0.2, 0.24), (0.26, -0.24)] { h.soft([x + step * a, y, wide * z], [step * 0.4, wide * 0.4, wide * 0.24], 0.08, h.one(&[*p.timber.boards, *p.goods.bales, *p.timber.planks], i as i32 + (a * 10.0) as i32 + 20)); } }
            }
        }
    };
    if v.decade < 190 {
        let paint = [*p.vehicles.boat_hull, shade(*p.vehicles.engine_black, 1.4), *p.timber.barn_tarred, *p.vehicles.liveries[0]][k % 4];
        let s = Hull { long: 22.0, beam: 5.4, deck: 0.8, rise: [0.7, 0.3], rail: 0.35, bow: 0.8, stern: 0.2, end: 0.55, blunt: 2.4, rake: 0.4, side: paint, foot: shade(paint, 0.6), floor: *p.vehicles.boat_deck };
        hull(h, &s);
        stripe(h, &s, 0.0, 0.2, [*p.vehicles.engine_brass, *p.walls.window_frame, *p.vehicles.engine_red][k % 3]);
        h.block([-7.4, 0.95, 0.0], [3.2, 3.0, 1.0], *p.vehicles.liveries[k % 4]);
        load(h, -5.0, 6.6, 0.95, 3.7);
        let wood = *p.vehicles.boat_mast;
        let tan = shade(*p.brick.terrace_brown, 1.05);
        let x = 5.0;
        mast(h, x, 0.8, 14.5, 0.2, wood);
        if h.turn >= 4 { h.tube([x - 0.2, 2.4, 0.0], [x - 9.6, 3.0, 0.0], 0.34, 0.24, h.by(7, 5, 4), tan, None); h.tube([x - 0.3, 2.0, 0.1], [x - 1.4, 13.0, 0.1], 0.16, 0.12, h.by(6, 4, 4), wood, None); h.tube([x - 0.35, 3.0, 0.0], [x - 1.2, 12.0, 0.0], 0.3, 0.2, h.by(6, 5, 4), tan, None); } else {
            // The sail is held out by a sprit from its foot to its peak.
            h.sheet(&[[x - 0.3, 2.6, 0.1], [x - 9.8, 2.9, 0.9], [x - 7.4, 13.0, 0.7], [x - 0.3, 10.6, 0.1]], tan, [0.1, 0.0, 1.0]);
            h.bar([x - 0.2, 2.2, 0.25], [x - 7.4, 13.1, 0.85], h.by(0.14, 0.2, 0.3), wood);
            h.sheet(&[[10.6, 2.3, 0.0], [x + 0.4, 2.7, 0.3], [x + 0.2, 10.4, 0.1]], shade(tan, 1.08), [0.0, 0.0, 1.0]);
            h.sheet(&[[x - 0.1, 10.8, 0.1], [x - 5.6, 12.8, 0.6], [x, 15.2, 0.0]], shade(tan, 1.05), [0.0, 0.0, 1.0]);
        }
        if !h.far() { for z in [-1.0f32, 1.0] { h.sheet(&[[1.0, 0.95, z * 2.76], [-1.6, 0.95, z * 2.76], [-1.2, 0.1, z * 2.9], [0.7, 0.1, z * 2.9]], wood, [0.0, 0.0, z]); } h.bar([-11.0, 1.4, 0.0], [-8.8, 1.9, 0.0], h.by(0.1, 0.16, 0.2), wood); }
        crew(h, [-9.2, 0.8, 0.7], -FRAC_PI_2, v.decade, PersonState::Waiting, 2);
        return;
    }
    let late = v.decade >= 196;
    let (l, b) = if late { (80.0, 9.5) } else { (38.0, 5.1) };
    let deck = if late { 1.7 } else { 1.0 };
    let paint = [shade(*p.vehicles.engine_black, 1.6), *p.vehicles.liveries[1], *p.vehicles.engine, *p.vehicles.liveries[2]][k % 4];
    let s = Hull { long: l, beam: b, deck, rise: [1.1, 0.3], rail: 0.25, bow: 0.9, stern: 0.08, end: 0.6, blunt: 2.2, rake: 1.2, side: paint, foot: shade(*p.vehicles.wagon_steel, 0.8), floor: shade(*p.iron.steelwork, 0.9) };
    hull(h, &s);
    stripe(h, &s, 0.0, 0.3, *p.walls.window_frame);
    let hold = [-l * 0.5 + if late { 15.0 } else { 8.5 }, l * 0.5 - if late { 7.0 } else { 4.6 }];
    h.block([(hold[0] + hold[1]) * 0.5, deck, 0.0], [hold[1] - hold[0], b * 0.78, 0.9], shade(paint, 1.3));
    if v.load == Load::Empty { let (n, step) = share(hold[1] - hold[0], 4.0); for i in 0..n { h.block([hold[0] + step * (i as f32 + 0.5), deck + 0.9, 0.0], [step * 0.94, b * 0.8, 0.16], if i % 2 == 0 { *p.modern.shed_roof } else { shade(*p.modern.shed_roof, 0.93) }); } }
    load(h, hold[0], hold[1], deck + 0.75, b * 0.72);
    let x = -l * 0.5 + if late { 8.6 } else { 5.0 };
    rooms(h, [x - 1.0, deck + 0.05, 0.0], if late { 9.0 } else { 5.6 }, b * 0.76, 1, 2.2, *p.walls.limewash, 0.0);
    rooms(h, [x + if late { 1.0 } else { 0.4 }, deck + 2.25, 0.0], if late { 3.6 } else { 2.4 }, b * 0.56, 1, 2.2, *p.walls.window_frame, 0.0);
    h.block([x + 0.2, deck + 4.45, 0.0], [if late { 4.2 } else { 3.0 }, b * 0.62, 0.18], paint);
    if late { let c = h.motor(5); h.car([x - 5.2 + 1.6, deck + 2.3, 0.0], FRAC_PI_2, c); }
    if !h.far() { h.flag([-l * 0.5 + 0.6, deck + 0.4, 0.0], 3.2, *p.roofs.awnings[0]); mast(h, l * 0.5 - 3.0, deck + 0.6, 4.4, 0.1, *p.walls.window_frame); }
}

fn smack(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    if v.decade >= 193 { return trawler(h, v.decade); }
    let paint = [shade(*p.vehicles.engine_black, 1.5), *p.vehicles.liveries[1], *p.vehicles.liveries[0], *p.vehicles.boat_hull][k % 4];
    let s = Hull { long: 16.0, beam: 4.7, deck: 1.0, rise: [0.9, 0.35], rail: 0.5, bow: 0.52, stern: 0.4, end: 0.4, blunt: 1.6, rake: 0.7, side: paint, foot: shade(*p.vehicles.wagon_steel, 0.8), floor: *p.vehicles.boat_deck };
    hull(h, &s);
    stripe(h, &s, 0.0, 0.16, *p.walls.window_frame);
    let wood = *p.vehicles.boat_mast;
    let sail = [shade(*p.brick.terrace_brown, 1.05), *p.vehicles.sail, shade(*p.brick.terrace_orange, 0.9), *p.vehicles.jib][k % 4];
    let x = 1.6;
    mast(h, x, 1.0, 13.0, 0.19, wood);
    h.tube([7.2, 2.4, 0.0], [11.4, 3.1, 0.0], 0.14, 0.08, h.by(6, 4, 4), wood, None);
    if h.turn >= 4 {
        // Furled along the boom, with the gaff let down on it.
        h.tube([x - 0.3, 2.7, 0.0], [x - 8.4, 2.9, 0.0], 0.34, 0.24, h.by(7, 5, 4), sail, None);
        h.tube([x - 0.3, 3.05, 0.0], [x - 7.0, 3.3, 0.0], 0.1, 0.07, h.by(6, 4, 4), wood, None);
        h.tube([10.6, 2.9, 0.0], [x + 1.0, 2.5, 0.2], 0.18, 0.24, h.by(6, 4, 4), sail, None);
    } else {
        h.tube([x - 0.3, 2.6, 0.0], [x - 8.6, 2.8, 0.7], 0.12, 0.09, h.by(6, 4, 4), wood, None);
        h.sheet(&[[x - 0.3, 2.9, 0.05], [x - 8.4, 3.1, 0.75], [x - 6.2, 12.4, 0.5], [x - 0.3, 9.4, 0.05]], sail, [0.1, 0.0, 1.0]);
        h.bar([x - 0.2, 9.4, 0.05], [x - 6.4, 12.6, 0.5], h.by(0.12, 0.18, 0.24), wood);
        h.sheet(&[[11.2, 3.1, 0.0], [x + 0.6, 2.9, 0.35], [x + 0.1, 10.8, 0.1]], shade(sail, 1.08), [0.0, 0.0, 1.0]);
        h.sheet(&[[x, 10.0, 0.05], [x - 5.6, 12.6, 0.45], [x, 14.4, 0.0]], shade(sail, 1.04), [0.0, 0.0, 1.0]);
    }
    if h.far() { return; }
    h.block([-2.6, 1.05, 0.0], [2.2, 1.7, 0.75], *p.timber.boards);
    for (i, a) in [(0, -0.1f32), (1, 0.9), (2, 1.9)] { h.block([a, 1.05, if i % 2 == 0 { 0.9 } else { -0.8 }], [0.8, 0.6, 0.4], *p.timber.planks); if h.near() { h.block([a, 1.4, if i % 2 == 0 { 0.9 } else { -0.8 }], [0.7, 0.5, 0.08], *p.modern.cladding_blue); } }
    h.bar([-7.8, 1.9, 0.0], [-6.0, 2.2, 0.0], h.by(0.09, 0.15, 0.2), wood);
    // Nets hung up to dry.
    h.sheet(&[[4.6, 1.6, 1.3], [7.0, 2.1, 0.7], [6.6, 1.2, 0.8], [4.6, 1.1, 1.4]], *p.vehicles.tarpaulin, [0.0, 0.2, 1.0]);
    crew(h, [-5.6, 1.0, 0.5], -FRAC_PI_2, v.decade, PersonState::Waiting, 2);
    crew(h, [3.4, 1.0, -0.6], 0.8, v.decade, PersonState::Carrying, 0);
}

/// Iron and steam for fishing far out, and later a motor and a ramp at the stern.
fn trawler(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let steam = decade < 194;
    let paint = if steam { shade(*p.vehicles.engine_black, 1.5) } else { [*p.vehicles.driverless, *p.vehicles.liveries_late[0], *p.vehicles.liveries_late[3], *p.vehicles.liveries[1]][k % 4] };
    let (l, b) = if steam { (34.0, 6.6) } else { (28.0, 7.6) };
    let s = Hull { long: l, beam: b, deck: 1.7, rise: [2.0, if steam { 0.7 } else { 0.0 }], rail: 0.9, bow: 0.62, stern: 0.25, end: if steam { 0.4 } else { 0.85 }, blunt: 1.7, rake: if steam { 0.5 } else { 2.2 }, side: paint, foot: shade(*p.vehicles.wagon_steel, 0.85), floor: *p.vehicles.boat_deck };
    hull(h, &s);
    stripe(h, &s, 0.0, 0.22, *p.walls.window_frame);
    let white = *p.walls.limewash;
    let wood = *p.vehicles.boat_mast;
    if steam {
        rooms(h, [-4.2, 1.7, 0.0], 9.0, 3.2, 1, 2.0, *p.timber.boards, 0.0);
        rooms(h, [1.6, 2.4, 0.0], 2.8, 3.0, 1, 3.0, *p.walls.window_frame, 0.0);
        funnel(h, [-2.2, 3.6, 0.0], 0.62, 5.0, 0.4, *p.vehicles.engine_red, *p.walls.window_frame);
        mast(h, 9.4, 2.0, 11.0, 0.2, wood);
        mast(h, -10.6, 1.9, 8.6, 0.16, wood);
        h.sheet(&[[-10.8, 3.4, 0.0], [-15.0, 3.6, 0.3], [-10.8, 9.6, 0.0]], shade(*p.brick.terrace_brown, 1.05), [0.0, 0.0, 1.0]);
        derrick(h, 9.4, 2.4, 8.0, -1.0, wood);
    } else {
        rooms(h, [4.6, 2.6, 0.0], 7.0, 5.8, 1, 2.4, white, 0.0);
        rooms(h, [5.0, 5.0, 0.0], 4.4, 4.8, 1, 2.3, white, 0.0);
        h.block([4.8, 7.3, 0.0], [5.2, 5.4, 0.2], paint);
        let orange = *p.vehicles.digger;
        h.bars(&[[-11.6, 1.7, -2.6], [-11.6, 7.2, -2.2], [-11.6, 7.2, 2.2], [-11.6, 1.7, 2.6]], h.by(0.34, 0.4, 0.5), orange);
        h.tube([-7.0, 2.8, -1.7], [-7.0, 2.8, 1.7], 0.95, 0.95, h.by(10, 7, 5), *p.vehicles.liveries_late[3], Some(shade(orange, 0.8)));
        mast(h, 4.0, 7.4, 5.0, 0.13, *p.walls.window_frame);
        if !h.far() { h.tube([3.0, 8.6, -1.0], [3.0, 8.6, 1.0], 0.12, 0.12, 6, white, Some(white)); h.block([-2.6, 1.7, 1.6], [2.6, 1.4, 1.0], *p.vehicles.liveries_late[1]); }
    }
    if !h.far() { for i in 0..3 { h.block([-1.0 + 1.1 * i as f32 + if steam { 5.2 } else { -3.0 }, 1.75, -1.6], [0.9, 0.7, 0.45], if i % 2 == 0 { *p.timber.planks } else { *p.modern.cladding_blue }); } }
    crew(h, [if steam { 6.0 } else { -4.6 }, 1.7, 1.6], 0.3, decade, PersonState::Working, 0);
}

/// All engine: low behind where the rope pulls, high in front, tyres round her sides.
fn tug(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let steam = decade < 195;
    let paint = if steam { shade(*p.vehicles.engine_black, 1.4) } else { [*p.vehicles.liveries_late[1], *p.vehicles.liveries_late[0], shade(*p.vehicles.engine_black, 1.4)][usize::from(h.turn) % 3] };
    let s = Hull { long: 27.0, beam: 8.4, deck: 1.3, rise: [1.9, 0.3], rail: 0.8, bow: 0.66, stern: 0.3, end: 0.55, blunt: 2.0, rake: 0.8, side: paint, foot: shade(*p.vehicles.wagon_steel, 0.85), floor: shade(*p.vehicles.wagon_steel, 1.1) };
    hull(h, &s);
    let (white, buff) = (*p.walls.limewash, *p.walls.ochre);
    rooms(h, [1.0, 1.3, 0.0], 10.0, 4.8, 1, 2.3, if steam { *p.timber.boards } else { white }, 0.0);
    rooms(h, [3.8, 3.6, 0.0], 3.2, 4.0, 1, 2.4, white, 0.0);
    h.block([3.8, 6.0, 0.0], [3.9, 4.6, 0.2], if steam { *p.timber.boards } else { paint });
    if steam { funnel(h, [-0.6, 3.6, 0.0], 1.0, 5.2, 0.4, buff, *p.vehicles.engine_red); } else { for z in [-1.4f32, 1.4] { h.block([-2.2, 3.6, z], [1.2, 0.8, 3.0], paint); } }
    mast(h, 2.2, 6.0, 5.6, 0.12, *p.vehicles.boat_mast);
    if h.far() { return; }
    h.block([-6.0, 1.3, 0.0], [1.4, 1.2, 1.1], *p.iron.plate);
    h.bars(&[[-9.0, 1.4, -3.2], [-9.0, 2.7, -2.4], [-9.0, 2.7, 2.4], [-9.0, 1.4, 3.2]], h.by(0.2, 0.28, 0.3), *p.vehicles.warning);
    for i in 0..h.by(9, 5, 0) { let u = 0.1 + 0.78 * i as f32 / h.by(8.0, 4.0, 1.0); for z in [-1.0f32, 1.0] { h.tube([s.x(u), 0.95, z * (s.half(u) - 0.02)], [s.x(u), 0.95, z * (s.half(u) + 0.3)], 0.5, 0.5, h.by(9, 6, 4), *p.vehicles.tyres, Some(*p.vehicles.tyres)); } }
    crew(h, [-7.4, 1.3, 1.4], 2.0, decade, PersonState::Working, 0);
}

// ---------------------------------------------------------------- ships under sail

/// Three yards to a mast and later five; a bark of the first years has two masts and painted ports.
fn sailer(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let late = v.decade >= 184;
    let (l, b, masts, tall) = if late { (62.0, 11.0, 3, 38.0) } else if k % 2 == 0 { (34.0, 8.6, 3, 25.0) } else { (27.0, 7.4, 2, 21.0) };
    let deck = l * 0.055 + 0.7;
    let black = shade(*p.vehicles.engine_black, 1.4);
    let side = if late { [black, *p.vehicles.engine, black, *p.walls.limewash][k % 4] } else { [*p.vehicles.boat_hull, *p.timber.barn_tarred, black, *p.timber.boards][k % 4] };
    let s = Hull { long: l, beam: b, deck, rise: [l * 0.03, l * if late { 0.02 } else { 0.05 }], rail: 1.0, bow: 0.66, stern: 0.22, end: if late { 0.45 } else { 0.62 }, blunt: if late { 1.55 } else { 2.0 }, rake: l * 0.05, side, foot: if late { shade(*p.vehicles.wagon_steel, 0.85) } else { shade(*p.modern.copper, 0.7) }, floor: *p.vehicles.boat_deck };
    hull(h, &s);
    let band = if late { *p.walls.window_frame } else { *p.walls.ochre };
    stripe(h, &s, 0.9, deck * 0.34, band);
    if h.near() { for i in 0..if late { 13 } else { 8 } { let u = 0.14 + 0.66 * i as f32 / if late { 12.0 } else { 7.0 }; for z in [-1.0f32, 1.0] { let (x, y, w) = (s.x(u), s.top(u) + s.rail - 0.9 - deck * 0.17, s.half(u) + 0.07); h.face(&[[x - 0.3, y - 0.28, z * w], [x + 0.3, y - 0.28, z * w], [x + 0.3, y + 0.28, z * w], [x - 0.3, y + 0.28, z * w]], *p.smoke.soot, [0.0, 0.0, z]); } } }
    let wood = *p.vehicles.boat_mast;
    let sail = [*p.vehicles.sail, *p.vehicles.jib, shade(*p.vehicles.sail, 0.96), *p.vehicles.sail][k % 4];
    let furled = h.turn >= 4;
    let top = |u: f32| s.top(u);
    // Rooms at the stern with windows that look back, a boat on the hatch.
    h.block([s.x(0.11), top(0.11), 0.0], [l * 0.17, b * 0.7, 1.9], if late { *p.walls.limewash } else { *p.timber.boards });
    if !h.far() {
        h.block([s.x(0.5), deck, 0.0], [l * 0.1, b * 0.36, 0.7], *p.timber.boards);
        h.block([s.x(0.7), top(0.7), 0.0], [l * 0.09, b * 0.42, 1.8], if late { *p.walls.limewash } else { *p.timber.planks });
        h.soft([s.x(0.42), deck + 0.7, 0.0], [l * 0.12, 1.6, 0.8], 0.3, *p.walls.window_frame);
        for i in 0..h.by(4, 2, 0) { let z = b * 0.24 * (2.0 * i as f32 / h.by(3.0, 1.0, 1.0) - 1.0); let (x, y) = (s.x(0.0) - 0.05, top(0.0) - 0.4); h.face(&[[x, y, z - 0.36], [x, y, z + 0.36], [x, y + 0.7, z + 0.36], [x, y + 0.7, z - 0.36]], *p.glass.mill_lit, [-1.0, 0.0, 0.0]); }
    }
    // The bowsprit.
    let nose = [s.x(1.0) + l * 0.2, top(1.0) + l * 0.075, 0.0];
    h.tube([s.x(0.94), top(0.97) + 0.6, 0.0], nose, l * 0.007 + 0.05, 0.08, h.by(7, 5, 4), wood, None);
    let places: Vec<f32> = if masts == 3 { vec![0.78, 0.51, 0.24] } else { vec![0.7, 0.33] };
    for (m, u) in places.iter().enumerate() {
        let x = s.x(*u);
        let high = tall * [0.93, 1.0, 0.8][m.min(2)];
        let foot = top(*u);
        mast(h, x, foot, high, l * 0.0055 + 0.06, wood);
        let last = late && k % 2 == 1 && m == 2;
        let yards = if last { 0 } else if late { 5 } else { 3 };
        let (lo, hi) = (foot + high * 0.2, foot + high * 0.97);
        for y in 0..yards {
            let t0 = y as f32 / yards as f32;
            let t1 = (y as f32 + 1.0) / yards as f32;
            let half = |t: f32| b * (0.98 - 0.52 * t);
            let (y0, y1) = (lo + (hi - lo) * t0, lo + (hi - lo) * t1);
            h.bar([x + 0.3, y1, -half(t1)], [x + 0.3, y1, half(t1)], h.by(0.16, 0.24, 0.4), wood);
            if furled { h.tube([x + 0.42, y1 + 0.12, -half(t1) * 0.92], [x + 0.42, y1 + 0.12, half(t1) * 0.92], 0.2, 0.2, h.by(6, 4, 4), shade(sail, 0.94), None); continue; }
            // Each bellies forward: three strips from yard to yard.
            let belly = (y1 - y0) * 0.22;
            let n = h.by(3, 2, 1);
            let row = |k: usize| { let t = k as f32 / n as f32; let w = half(t0) * 0.96 + (half(t1) * 0.94 - half(t0) * 0.96) * t; ([x + 0.4 + (t * PI).sin() * belly, y0 + 0.25 + (y1 - y0 - 0.3) * t], w) };
            for q in 0..n { let ((a, wa), (c, wc)) = (row(q), row(q + 1)); h.sheet(&[[a[0], a[1], -wa], [a[0], a[1], wa], [c[0], c[1], wc], [c[0], c[1], -wc]], shade(sail, 1.0 - 0.03 * q as f32), [1.0, 0.0, 0.0]); }
        }
        if !h.far() {
            // Shrouds down to the sides, with rungs to climb.
            for z in [-1.0f32, 1.0] { let w = s.half(*u) + 0.05; for d in [-0.9f32, 0.0, 0.9] { h.bar([x - 0.6 + d, foot + 1.0, z * w], [x, foot + high * 0.44, z * 0.2], h.by(0.05, 0.09, 0.2), *p.iron.plate); } if h.near() { for r in 1..7 { let t = r as f32 / 8.0; let zz = z * (w + (0.2 - w) * t); let y = foot + 1.0 + (high * 0.44 - 1.0) * t; h.bar([x - 0.6 - 0.9 * (1.0 - t), y, zz], [x - 0.6 + 0.9 * (1.0 - t) + 0.5 * t, y, zz], 0.04, *p.rail.rope); } } }
        }
        if m + 1 == places.len() {
            // The spanker.
            let (a, c) = (l * 0.2, high * 0.24);
            if furled { h.tube([x - 0.3, foot + 2.6, 0.0], [x - a, foot + 3.0, 0.0], 0.3, 0.2, h.by(7, 5, 4), sail, None); } else { h.sheet(&[[x - 0.3, foot + 2.6, 0.0], [x - a, foot + 3.0, 0.6], [x - a * 0.78, foot + 3.0 + c * 1.7, 0.4], [x - 0.3, foot + 2.2 + c * 1.1, 0.0]], sail, [0.1, 0.0, 1.0]); }
            h.bar([x, foot + 2.5, 0.0], [x - a * 1.05, foot + 2.9, 0.6], h.by(0.14, 0.2, 0.3), wood);
        }
    }
    // Staysails to the bowsprit.
    let fore = s.x(places[0]);
    let foot = top(places[0]);
    for i in 0..3 {
        let t = i as f32 / 3.0;
        let tip = [nose[0] - (nose[0] - s.x(0.98)) * t, nose[1] - (nose[1] - top(0.98) - 0.8) * t, 0.0];
        let head = [fore + 0.6, foot + tall * (0.82 - 0.2 * t), 0.0];
        if furled { h.bar(tip, head, h.by(0.05, 0.09, 0.2), *p.rail.rope); } else { h.sheet(&[tip, [tip[0] - l * 0.16, tip[1] + 0.6, 0.5], [tip[0] + (head[0] - tip[0]) * 0.8, tip[1] + (head[1] - tip[1]) * 0.8, 0.1]], shade(sail, 1.03), [0.0, 0.0, 1.0]); }
    }
    h.flag([s.x(0.01), top(0.0) + 1.0, 0.0], 4.6, [*p.roofs.awnings[0], *p.vehicles.liveries[1], *p.vehicles.engine][k % 3]);
    crew(h, [s.x(0.06), top(0.06), b * 0.2], -FRAC_PI_2, v.decade, PersonState::Waiting, 2);
    crew(h, [s.x(0.6), deck, -b * 0.22], 1.0, v.decade, PersonState::Working, 0);
}

// ---------------------------------------------------------------- ships of iron

/// Wheels at her sides at first, with sails in case; then the tramp that carried the world's coal.
fn steamer(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let paddles = v.decade < 187;
    let (l, b) = if paddles { (58.0, 9.0) } else { (92.0, 13.4) };
    let deck = if paddles { 3.0 } else { 4.4 };
    let black = shade(*p.vehicles.engine_black, 1.5);
    let side = [black, black, *p.vehicles.liveries[0], shade(*p.iron.steelwork, 0.9)][k % 4];
    let s = Hull { long: l, beam: b, deck, rise: [2.2, 1.0], rail: 1.0, bow: 0.74, stern: 0.2, end: 0.42, blunt: 1.6, rake: if paddles { 3.0 } else { 1.0 }, side, foot: *p.vehicles.wagon_steel, floor: *p.vehicles.boat_deck };
    hull(h, &s);
    stripe(h, &s, 0.15, 0.4, *p.walls.window_frame);
    let (white, wood, buff) = (*p.walls.limewash, *p.vehicles.boat_mast, *p.walls.ochre);
    let line = [*p.vehicles.engine_red, *p.vehicles.liveries[1], *p.vehicles.engine, *p.vehicles.engine_red][k % 4];
    if paddles {
        for z in [-1.0f32, 1.0] {
            // The box over the wheel, painted like a rising sun.
            h.within([1.0, 0.0, z * (b * 0.5 + 1.2)], 0.0, |h| {
                let n = h.by(12, 8, 5);
                let r = 3.6;
                let fan: Vec<[f32; 2]> = (0..=n).map(|i| { let a = PI * i as f32 / n as f32; [a.cos() * r, 1.4 + a.sin() * r] }).collect();
                h.cut(&fan, -1.1, 1.1, white, shade(side, 1.3));
                h.wheel([0.0, 1.2, 0.0], 3.0, 1.7, *p.timber.waterwheel, *p.vehicles.engine_red);
                if !h.far() { for i in 1..n { let a = PI * i as f32 / n as f32; h.face(&[[a.cos() * 0.7 - 0.06, 1.5 + a.sin() * 0.7, z * 1.14], [a.cos() * 0.7 + 0.06, 1.5 + a.sin() * 0.7, z * 1.14], [a.cos() * 3.3 + 0.12, 1.5 + a.sin() * 3.3, z * 1.14], [a.cos() * 3.3 - 0.12, 1.5 + a.sin() * 3.3, z * 1.14]], line, [0.0, 0.0, z]); } }
            });
        }
        rooms(h, [-3.0, deck, 0.0], 13.0, 5.4, 1, 2.3, white, 0.0);
        funnel(h, [2.4, deck, 0.0], 0.9, 10.0, 0.9, black, line);
        for (u, high) in [(0.8f32, 19.0f32), (0.5, 20.0), (0.2, 17.0)] {
            let (x, y) = (s.x(u), s.top(u));
            mast(h, x, y, high, 0.24, wood);
            for f in [0.55f32, 0.8] { h.bar([x + 0.3, y + high * f, -b * 0.62 * (1.3 - f)], [x + 0.3, y + high * f, b * 0.62 * (1.3 - f)], h.by(0.16, 0.24, 0.3), wood); h.tube([x + 0.4, y + high * f + 0.1, -b * 0.55 * (1.3 - f)], [x + 0.4, y + high * f + 0.1, b * 0.55 * (1.3 - f)], 0.18, 0.18, h.by(6, 4, 4), *p.vehicles.sail, None); }
        }
        hatch(h, [s.x(0.68), s.top(0.68)], [7.0, 4.0], v.load, 1);
        h.tube([s.x(0.94), s.top(0.95) + 0.6, 0.0], [s.x(1.0) + 6.0, s.top(1.0) + 2.4, 0.0], 0.3, 0.12, h.by(6, 4, 4), wood, None);
    } else {
        // Three islands: bow, bridge and stern a floor higher than the holds between them.
        let y = deck;
        h.block([s.x(0.5), y, 0.0], [l * 0.2, b * 0.98, 2.3], side);
        rooms(h, [s.x(0.52), y + 2.3, 0.0], l * 0.13, b * 0.7, 2, 2.5, white, 1.6);
        h.block([s.x(0.555), y + 7.3, 0.0], [2.6, b * 0.96, 1.1], *p.timber.boards);
        funnel(h, [s.x(0.47), y + 7.2, 0.0], 1.25, 10.5, 1.2, [black, buff, black, *p.vehicles.engine_red][k % 4], line);
        rooms(h, [s.x(0.06), s.top(0.06), 0.0], l * 0.09, b * 0.62, 1, 2.4, white, 0.0);
        for (n, u) in [0.82f32, 0.69, 0.33, 0.2].into_iter().enumerate() { hatch(h, [s.x(u), s.top(u)], [l * 0.09, b * 0.5], v.load, n as i32); }
        for u in [0.755f32, 0.265] { let (x, yy) = (s.x(u), s.top(u)); mast(h, x, yy, 17.0, 0.32, buff); derrick(h, x, yy, 15.0, 1.0, buff); derrick(h, x, yy, 15.0, -1.0, buff); }
        if !h.far() { for z in [-1.0f32, 1.0] { for x in [0.46f32, 0.51] { h.soft([s.x(x), y + 5.0, z * b * 0.42], [4.6, 1.5, 1.0], 0.4, *p.walls.window_frame); } } h.drum([s.x(0.95), s.top(0.95), 0.0], 0.5, 0.5, 0.9, 6, *p.iron.plate, Some(*p.iron.plate)); }
    }
    h.flag([s.x(0.005), s.top(0.0) + 1.0, 0.0], 4.6, *p.roofs.awnings[0]);
    crew(h, [s.x(0.62), s.top(0.62), b * 0.3], 0.5, v.decade, PersonState::Working, 0);
}

fn motor_ship(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let aft = v.decade >= 196;
    let (l, b, deck) = if aft { (124.0, 19.0, 6.4) } else { (106.0, 15.6, 5.6) };
    let side = [*p.vehicles.liveries_late[1], shade(*p.vehicles.engine_black, 1.6), *p.vehicles.engine, *p.vehicles.liveries_late[0]][k % 4];
    let s = Hull { long: l, beam: b, deck, rise: [3.0, 0.6], rail: 0.9, bow: 0.8, stern: 0.12, end: 0.62, blunt: 1.7, rake: if aft { 7.0 } else { 4.0 }, side, foot: *p.vehicles.wagon_steel, floor: shade(*p.vehicles.wagon_steel, 1.05) };
    hull(h, &s);
    stripe(h, &s, 0.2, 0.5, *p.walls.window_frame);
    let (white, buff) = (*p.walls.limewash, *p.walls.ochre);
    let line = [*p.vehicles.liveries_late[2], *p.vehicles.liveries_late[0], *p.vehicles.warning, *p.vehicles.liveries_late[1]][k % 4];
    let house = if aft { 0.11 } else { 0.47 };
    let floors = if aft { 5 } else { 3 };
    rooms(h, [s.x(house), deck, 0.0], if aft { l * 0.1 } else { l * 0.15 }, b * 0.8, floors, 2.7, white, if aft { 0.7 } else { 2.2 });
    let top = deck + 2.7 * floors as f32;
    h.block([s.x(house) + if aft { 3.0 } else { 4.4 }, top - 0.1, 0.0], [3.0, b * 1.02, 0.3], white);
    if aft { h.block([s.x(0.045), deck, 0.0], [4.4, b * 0.34, 15.4], side); h.block([s.x(0.045), deck + 11.0, 0.0], [4.5, b * 0.35, 1.8], line); h.block([s.x(0.045), deck + 15.4, 0.0], [3.0, b * 0.2, 1.2], *p.smoke.soot); } else { funnel(h, [s.x(house) - 2.6, top, 0.0], 1.9, 5.6, 0.9, buff, line); }
    let holds: &[f32] = if aft { &[0.28, 0.43, 0.58, 0.73] } else { &[0.8, 0.67, 0.29, 0.16] };
    for (n, u) in holds.iter().enumerate() { hatch(h, [s.x(*u), s.top(*u)], [l * 0.105, b * 0.6], v.load, n as i32); }
    let posts: &[f32] = if aft { &[0.355, 0.655] } else { &[0.735, 0.225] };
    for u in posts {
        let (x, y) = (s.x(*u), s.top(*u));
        if aft {
            // A crane on a post, folded along the hold.
            h.drum([x, y, 0.0], 1.1, 1.0, 9.0, h.by(10, 7, 5), *p.vehicles.warning, None);
            h.block([x, y + 9.0, 0.0], [2.8, 2.8, 2.6], *p.vehicles.warning);
            h.girder([x + 1.0, y + 9.4, 0.0], [x + l * 0.13, y + 13.0, 0.0], 0.9, 1.1, 7, h.by(0.18, 0.26, 0.4), *p.vehicles.warning);
        } else { mast(h, x, y, 17.0, 0.4, buff); derrick(h, x, y, 15.0, 1.0, buff); derrick(h, x, y, 15.0, -1.0, buff); }
    }
    mast(h, s.x(house) + 1.0, top, 6.0, 0.2, white);
    if !h.far() { for z in [-1.0f32, 1.0] { h.soft([s.x(house) - 3.6, deck + 5.6, z * b * 0.43], [5.4, 1.9, 1.5], 0.5, *p.vehicles.digger); } h.block([s.x(0.93), s.top(0.93), 0.0], [2.2, 2.6, 1.2], *p.iron.steelwork); }
    h.flag([s.x(0.0), s.top(0.0) + 0.9, 0.0], 5.0, *p.roofs.awnings[0]);
}

/// A long deck with nothing on it but pipes, and everybody at the stern, away from what she carries.
fn tanker(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let (l, b) = if decade >= 197 { (180.0, 29.0) } else { (130.0, 18.0) };
    let deck = l * 0.038;
    let side = [shade(*p.vehicles.engine_black, 1.6), *p.vehicles.liveries_late[0], *p.vehicles.liveries[1], *p.vehicles.liveries_late[3]][k % 4];
    let s = Hull { long: l, beam: b, deck, rise: [2.6, 0.4], rail: 0.5, bow: 0.86, stern: 0.12, end: 0.62, blunt: 2.0, rake: 4.0, side, foot: *p.vehicles.wagon_steel, floor: shade(*p.vehicles.wagon_steel, 1.1) };
    hull(h, &s);
    stripe(h, &s, 0.0, 0.45, *p.walls.window_frame);
    let white = *p.walls.limewash;
    rooms(h, [s.x(0.13), deck, 0.0], l * 0.085, b * 0.72, 5, 2.8, white, 0.9);
    let top = deck + 14.0;
    h.block([s.x(0.14) + 2.0, top - 0.1, 0.0], [3.4, b * 1.0, 0.3], white);
    h.block([s.x(0.055), deck, 0.0], [6.0, b * 0.3, 16.5], [*p.walls.ochre, side, white][k % 3]);
    h.block([s.x(0.055), deck + 12.0, 0.0], [6.1, b * 0.31, 2.0], *p.vehicles.liveries_late[0]);
    mast(h, s.x(0.14), top, 6.5, 0.2, white);
    // Pipes from end to end, a bridge of planks over them, and where the hoses are made fast.
    let (x0, x1) = (s.x(0.2), s.x(0.9));
    let n = h.by(8, 5, 4);
    for (i, z) in [-0.1f32, -0.04, 0.04, 0.1].into_iter().enumerate() { h.tube([x0, deck + 0.9, z * b], [x1, deck + 0.9, z * b], 0.34, 0.34, n, [*p.modern.shed_roof, *p.vehicles.liveries_late[0], *p.vehicles.tank, *p.vehicles.liveries_late[3]][i], None); }
    h.block([(x0 + x1) * 0.5, deck + 2.6, b * 0.02], [x1 - x0, 1.2, 0.12], *p.iron.steelwork);
    let mid = s.x(0.52);
    for i in 0..5 { let x = mid - 4.0 + 2.0 * i as f32; h.tube([x, deck + 1.5, -b * 0.42], [x, deck + 1.5, b * 0.42], 0.26, 0.26, n, [*p.modern.shed_roof, *p.vehicles.liveries_late[3]][i % 2], None); }
    h.drum([mid + 7.0, deck, b * 0.2], 0.6, 0.5, 8.0, h.by(8, 6, 4), white, None);
    h.bar([mid + 7.0, deck + 8.0, b * 0.2], [mid - 5.0, deck + 11.0, b * 0.2], h.by(0.4, 0.5, 0.6), white);
    if h.far() { return; }
    let (m, step) = share(x1 - x0, h.by(9.0, 16.0, 40.0));
    for i in 0..=m { let x = x0 + step * i as f32; h.block([x, deck, 0.0], [0.4, b * 0.26, 2.7], *p.iron.steelwork); for z in [-1.0f32, 1.0] { h.drum([x + step * 0.5, deck, z * b * 0.3], 1.0, 1.0, 0.9, h.by(8, 6, 4), shade(*p.vehicles.wagon_steel, 1.3), Some(*p.walls.window_frame)); } }
    h.flag([s.x(0.0), s.top(0.0) + 0.5, 0.0], 5.0, *p.roofs.awnings[0]);
}

/// Boxes, and somewhere among them the people who mind them.
fn box_ship(h: &mut Hand, decade: u8) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let (l, b, across, high) = match decade { ..200 => (180.0f32, 27.0f32, 10usize, 4usize), 200..203 => (290.0, 42.0, 16, 7), _ => (330.0, 50.0, 19, 8) };
    let deck = l * 0.03 + 5.0;
    let side = [*p.vehicles.driverless, *p.vehicles.liveries_late[0], *p.vehicles.liveries_late[3], shade(*p.iron.steelwork, 0.7)][k % 4];
    let s = Hull { long: l, beam: b, deck, rise: [4.0, 0.0], rail: 0.4, bow: 0.8, stern: 0.08, end: 0.86, blunt: 1.6, rake: 9.0, side, foot: *p.vehicles.wagon_steel, floor: shade(*p.vehicles.wagon_steel, 1.1) };
    hull(h, &s);
    // The name of her line, too large to read.
    if !h.far() { for z in [-1.0f32, 1.0] { for i in 0..7 { let x = -l * 0.12 + l * 0.034 * i as f32; h.face(&[[x, deck * 0.45, z * (b * 0.5 + 0.05)], [x + l * 0.02, deck * 0.45, z * (b * 0.5 + 0.05)], [x + l * 0.02, deck * 0.78, z * (b * 0.5 + 0.05)], [x, deck * 0.78, z * (b * 0.5 + 0.05)]], *p.walls.window_frame, [0.0, 0.0, z]); } } }
    let (box_l, box_w, box_h) = (12.2, b * 0.98 / across as f32, 2.6);
    let bay = box_l + 1.6;
    let house = if decade < 200 { 0.14 } else { 0.66 };
    let bays = ((l * 0.9) / bay) as usize;
    let cols = &p.vehicles.containers;
    let middle = |i: usize| -l * 0.5 + 4.0 + bay * (i as f32 + 0.5);
    // Where the house, the funnel and the narrow stern stand there are none.
    let laid = |i: usize| { let u = middle(i) / l + 0.5; i < bays && (u - house).abs() >= (bay * 0.5 + 6.0) / l && (decade < 200 || (u - 0.2).abs() >= (bay * 0.4 + 2.0) / l) && u <= 0.93 };
    for i in (0..bays).filter(|i| laid(*i)) {
        let x = middle(i);
        let u = x / l + 0.5;
        let room = s.half(u + if u > 0.6 { box_l * 0.5 / l } else { 0.0 });
        let y = s.top(u) + 0.5;
        let most = high - usize::from(h.luck(60 + i as i32) < 0.4) - usize::from(u > 0.85);
        if h.far() { h.block([x, y, 0.0], [box_l, room * 1.96, box_h * most as f32], pick(cols, h.luck(i as i32 + 11))); continue; }
        let fit: Vec<(usize, f32)> = (0..across).map(|j| (j, box_w * (j as f32 + 0.5 - across as f32 * 0.5))).filter(|c| c.1.abs() + box_w * 0.5 <= room + 0.1).collect();
        // How many stand on one another in each row across.
        let ups: Vec<usize> = fit.iter().map(|(j, _)| most - usize::from(h.luck(500 + (i * 40 + j) as i32) < 0.22)).collect();
        let (before, behind) = (laid(i + 1), i > 0 && laid(i - 1));
        for (at, (j, z)) in fit.into_iter().enumerate() {
            let n = (i * 40 + j) as i32;
            let up = ups[at];
            let beside = [at.checked_sub(1).map_or(0, |k| ups[k]), ups.get(at + 1).copied().unwrap_or(0)];
            let own = h.seed;
            let hue = |t: usize| pick(cols, own.pick(900 + n * 9 + t as i32));
            let (x0, x1, z0, z1) = (x - box_l * 0.5, x + box_l * 0.5, z - box_w * 0.48, z + box_w * 0.48);
            let top = y + box_h * up as f32;
            h.face(&[[x0, top, z1], [x1, top, z1], [x1, top, z0], [x0, top, z0]], shade(hue(up - 1), 1.06), [0.0, 1.0, 0.0]);
            for t in 0..up {
                let (y0, y1) = (y + box_h * t as f32 + 0.04, y + box_h * (t as f32 + 1.0) - 0.04);
                let c = hue(t);
                // Only what somebody can see: a side where the next row is lower, an end where no other
                // box stands close before it.
                if t >= beside[0] { h.face(&[[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], shade(c, 0.86), [0.0, 0.0, -1.0]); }
                if t >= beside[1] { h.face(&[[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], c, [0.0, 0.0, 1.0]); }
                let shown = h.near() || t + 2 >= up;
                if shown || !before { h.face(&[[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]], shade(c, 0.93), [1.0, 0.0, 0.0]); }
                if shown || !behind { h.face(&[[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], shade(c, 0.95), [-1.0, 0.0, 0.0]); }
            }
        }
        if h.near() { h.block([x + bay * 0.5, y - 0.5, 0.0], [0.7, room * 1.9, box_h * 2.4], *p.iron.steelwork); }
    }
    let white = *p.walls.limewash;
    let floors = high + 3;
    rooms(h, [s.x(house), deck, 0.0], 11.0, b * 0.62, floors, 2.9, white, 0.0);
    let top = deck + 2.9 * floors as f32;
    h.block([s.x(house) + 1.0, top - 0.2, 0.0], [5.0, b * 1.02, 0.5], white);
    rooms(h, [s.x(house) + 0.6, top, 0.0], 7.0, b * 0.5, 1, 2.8, white, 0.0);
    mast(h, s.x(house), top + 2.8, 7.0, 0.3, white);
    let stern = if decade < 200 { house - 0.045 } else { 0.2 };
    h.block([s.x(stern), deck, 0.0], [7.0, b * 0.34, 2.9 * floors as f32 - 1.0], side);
    h.block([s.x(stern), deck + 2.9 * floors as f32 - 5.0, 0.0], [7.1, b * 0.345, 2.2], *p.walls.window_frame);
    // From the thirties on she is helped along by the wind again.
    if decade >= 203 { for u in [0.93f32, 0.06] { h.drum([s.x(u), s.top(u), 0.0], 2.4, 2.4, 26.0, h.by(14, 9, 6), white, Some(shade(white, 0.9))); h.drum([s.x(u), s.top(u) + 26.0, 0.0], 3.6, 3.6, 0.5, h.by(14, 9, 6), white, Some(white)); } }
}

/// She has a door at each end and never turns round.
fn ferry(h: &mut Hand, v: &Vehicle) {
    let p = h.pal;
    let k = usize::from(h.turn);
    let white = *p.walls.limewash;
    if v.decade < 192 {
        // A deck for carts with a funnel in the middle.
        let s = Hull { long: 34.0, beam: 10.0, deck: 1.5, rise: [0.3, 0.3], rail: 0.8, bow: 0.8, stern: 0.2, end: 0.5, blunt: 2.0, rake: 0.6, side: shade(*p.vehicles.engine_black, 1.5), foot: *p.vehicles.wagon_steel, floor: *p.vehicles.boat_deck };
        hull(h, &s);
        stripe(h, &s, 0.0, 0.3, *p.walls.window_frame);
        for z in [-1.0f32, 1.0] { rooms(h, [0.0, 1.5, z * 3.6], 15.0, 2.0, 1, 2.6, *p.timber.boards, 0.0); }
        h.block([0.0, 4.1, 0.0], [17.0, 9.6, 0.2], white);
        rooms(h, [2.0, 4.3, 0.0], 2.6, 2.8, 1, 2.3, *p.walls.window_frame, 0.0);
        funnel(h, [-2.0, 4.3, 0.0], 0.8, 6.0, 0.0, *p.vehicles.engine_red, *p.walls.window_frame);
        h.railing(&[[-8.4, 4.3, -4.7], [8.4, 4.3, -4.7], [8.4, 4.3, 4.7], [-8.4, 4.3, 4.7], [-8.4, 4.3, -4.7]], 1.0, 1.6, white);
        crew(h, [9.6, 1.5, 0.6], -FRAC_PI_2, v.decade, PersonState::Waiting, 0);
        crew(h, [10.6, 1.5, -1.0], -1.0, v.decade, PersonState::Waiting, 5);
        return;
    }
    let late = v.decade >= 197;
    let (l, b) = if late { (118.0, 21.0) } else { (64.0, 14.0) };
    let hue = [*p.vehicles.liveries_late[1], *p.vehicles.liveries_late[0], *p.vehicles.liveries_late[3], *p.vehicles.driverless][k % 4];
    let deck = if late { 4.6 } else { 2.4 };
    let s = Hull { long: l, beam: b, deck, rise: if late { [2.2, 0.0] } else { [0.4, 0.4] }, rail: 1.0, bow: if late { 0.78 } else { 0.84 }, stern: if late { 0.1 } else { 0.16 }, end: if late { 0.8 } else { 0.55 }, blunt: 1.9, rake: if late { 6.0 } else { 1.4 }, side: if late { hue } else { white }, foot: if late { shade(hue, 0.6) } else { *p.vehicles.engine }, floor: *p.ground.tarmac };
    hull(h, &s);
    stripe(h, &s, 0.2, deck * 0.2, if late { *p.walls.window_frame } else { hue });
    let floors = if late { 4 } else { 1 };
    let (x, run) = if late { (-l * 0.06, l * 0.72) } else { (0.0, l * 0.62) };
    if late { rooms(h, [x, deck, 0.0], run, b * 0.94, floors, 2.9, white, 5.0); } else {
        // Open below for the cars, and people upstairs.
        for z in [-1.0f32, 1.0] { h.block([0.0, deck, z * b * 0.44], [run, 1.6, 4.6], white); if !h.far() { let (n, step) = share(run * 0.94, 3.4); for i in 0..n { let m = -run * 0.47 + step * (i as f32 + 0.5); h.plate([0.0, deck, z * b * 0.44], [run, 1.6], if z > 0.0 { FRONT } else { BACK }, [m - 1.0, m + 1.0], [1.4, 3.4], 0.05, *p.smoke.soot); } } }
        rooms(h, [0.0, deck + 4.6, 0.0], run, b * 0.96, 1, 2.7, white, 0.0);
        for s in [-1.0f32, 1.0] { rooms(h, [s * run * 0.36, deck + 7.3, 0.0], 3.6, 5.0, 1, 2.5, white, 0.0); }
        if v.load != Load::Empty && !h.far() { for i in 0..5 { for z in [-0.18f32, 0.18] { let n = i * 2 + i32::from(z > 0.0); if h.luck(40 + n) < 0.8 { let c = h.motor(70 + n); h.car([l * 0.5 - 7.5 - 5.0 * i as f32, deck, b * z], 0.0, c); let c = h.motor(90 + n); h.car([-l * 0.5 + 7.5 + 5.0 * i as f32, deck, b * z], 0.0, c); } } } }
    }
    let top = deck + if late { 2.9 * floors as f32 } else { 7.3 };
    if late { rooms(h, [x + run * 0.3, top, 0.0], 7.0, b * 0.98, 1, 2.7, white, 0.0); }
    let fx = if late { x - run * 0.2 } else { 0.0 };
    h.within([fx, top, 0.0], 0.0, |h| {
        let (a, c, w) = if late { (5.4, 7.0, b * 0.26) } else { (2.6, 5.4, 2.6) };
        h.cut(&[[-a, 0.0], [a * 0.8, 0.0], [a * 0.4, c], [-a, c]], -w * 0.5, w * 0.5, hue, hue);
        h.cut(&[[-a * 0.99, c * 0.62], [a * 0.5, c * 0.62], [a * 0.42, c * 0.8], [-a * 0.99, c * 0.8]], -w * 0.51, w * 0.51, *p.walls.window_frame, *p.walls.window_frame);
        h.block([-a * 0.3, c, 0.0], [a, w * 0.7, 0.8], *p.smoke.soot);
    });
    if !h.far() { let (m, step) = share(run * 0.7, 9.0); for i in 0..m { for z in [-1.0f32, 1.0] { h.soft([x - run * 0.35 + step * (i as f32 + 0.5), top - if late { 2.9 } else { 0.0 }, z * b * 0.44], [6.0, 1.9, 1.5], 0.5, *p.vehicles.digger); } } }
    h.flag([s.x(0.01), deck + 1.0, 0.0], 5.0, *p.roofs.awnings[0]);
}
