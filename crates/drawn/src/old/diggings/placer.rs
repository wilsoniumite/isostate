//! Gold and tin washed out of river gravel.

use super::parts::{Pen, Stuff, LAYER, LIFT};
use super::{scrub, Learnt, Working, STANDS};
use crate::old::trees::Greenery;
use crate::old::colour::{lerp, shade};
use crate::old::hash::Seed;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::site::Site;

/// A washing to draw. Its +z side is the stream's.
#[derive(Clone, Copy, Debug)]
pub struct Placer {
    pub at: Working,
}

/// How the gravel is washed, by what its town knew in the year the gear
/// was last put up. No card of a washing names a machine: these are the
/// nearest things the town knows that the gear could not be made without.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gear {
    /// long boxes of boards with a stream led through them, fed by shovel
    Sluice,
    /// a tall timber plant that lifts the gravel and washes it on the way down
    Plant,
    /// a dredge afloat on a pond of its own
    Dredge,
    /// a steel drum screen and a belt
    Screen,
}

impl Gear {
    pub(crate) fn of(year: i32, big: bool, t: &Learnt) -> Gear {
        if year >= t.articulated_lorry || (year >= t.diesel_lorry && !big) {
            Gear::Screen
        } else if year >= t.steel_frame && big {
            Gear::Dredge
        } else if year >= t.hoist && big || year >= t.steel_frame {
            Gear::Plant
        } else {
            Gear::Sluice
        }
    }
}

/// The gravel in one ridge of what has been washed, in tonnes, and how far apart ridges lie.
pub(crate) const RIDGE: f32 = 50_000.0;
pub(crate) const STEP: f32 = 0.034;

impl Placer {
    /// How many ridges of washed gravel lie behind it, by all it has washed.
    pub fn ridges(&self) -> usize {
        // each ridge is longer than the last, so they are not as many as the tonnes
        ((self.at.raised / RIDGE).max(0.0).powf(0.55).ceil() as usize).clamp(1, 8)
    }

    /// Half its breadth, and how far it reaches back and to the front.
    pub fn reach(&self) -> (f32, f32, f32) {
        (0.13, 0.03 + self.ridges() as f32 * STEP + 0.052, 0.075)
    }
}

/// A washing: pale ridges of clean gravel lying in rows behind it, one for
/// each stretch it has worked through, and the gear by the water in front.
pub fn placer(solid: &mut MeshBuf, smoke: &mut MeshBuf, growth: &mut Greenery, flat: &mut MeshBuf, site: &Site, w: &Placer, pal: &Palette) {
    let big = w.at.hands >= 80.0;
    let gear = Gear::of(w.at.fitted(25.0, 5), big, &w.at.learnt);
    let idle = w.at.idle();
    let green = idle.map_or(0.0, |y| y as f32 / 45.0);
    let mut p = Pen { solid, smoke, flat, site: *site, pal, detail: w.at.detail, dead: idle.is_some() };
    let seed = w.at.seed;
    let gravel = *pal.ground.washed_gravel;
    let (hw, back, _) = w.reach();
    // the ground it has turned over
    let n = w.ridges();
    let turned = lerp(shade(*pal.ground.yard_earth, 0.72), *pal.ground.yard_weeds, green.min(0.8));
    p.round(0.0, (0.055 - back) * 0.5, hw * 0.97, (0.055 + back) * 0.5, LIFT, seed, turned);
    for j in 0..n {
        let z = -0.03 - j as f32 * STEP;
        let k = |i: i32| seed.pick(20 + j as i32 * 4 + i);
        // every third is broken off by a pool the water has gathered in
        let end = if j % 3 == 1 { 0.004 } else { 0.084 - 0.026 * k(1) };
        if j % 3 == 1 {
            p.round(0.042, z, 0.034, 0.0135, LIFT + LAYER, Seed::new(k(1), k(2)), *pal.water.river);
        }
        ridge(&mut p, (-0.082 + 0.024 * k(0), z), (end, z + 0.005 * (k(2) - 0.5)), 0.0135, 0.0155 + 0.005 * k(3), Seed::new(k(0), k(3)), shade(gravel, 0.96 + 0.08 * k(2)), green);
    }
    scrub(growth, &p, idle, (0..n * 2).map(|i| (if i % 2 == 0 { -0.05 } else { 0.03 }, -0.013 - (i / 2) as f32 * STEP)), seed);
    if idle.is_some_and(|y| y > STANDS) {
        // the hollow it left by the stream holds water
        p.round(0.0, 0.03, 0.055, 0.02, LIFT + LAYER, seed, *pal.water.river);
        return;
    }
    match gear {
        Gear::Sluice => sluices(&mut p, w),
        Gear::Plant => plant(&mut p, w),
        Gear::Dredge => dredge(&mut p, w),
        Gear::Screen => screen(&mut p, w),
    }
}

/// A long low ridge of gravel, its ends tapering out.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ridge(p: &mut Pen, a: (f32, f32), b: (f32, f32), half: f32, h: f32, seed: Seed, col: crate::old::colour::Rgba, green: f32) {
    let n = p.by(3, 5, 8);
    let grass = *p.pal.ground.furnace_bank;
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    };
    let tall = |i: usize| if i == 0 || i == n { 0.0 } else { h * (0.78 + 0.3 * seed.pick(i as i32)) };
    for i in 0..n {
        let ((x0, z0), (x1, z1)) = (at(i), at(i + 1));
        let (h0, h1) = (tall(i), tall(i + 1));
        for (s, k) in [(1.0f32, 1.0), (-1.0, 0.84)] {
            let c = if green > 0.15 + 0.7 * seed.pick(50 + i as i32 * 2 + (s > 0.0) as i32) { grass } else { col };
            let w = |i: usize| if i == 0 || i == n { half * 0.45 } else { half };
            let q = [p.g(x0, -0.003, z0 + s * w(i)), p.g(x1, -0.003, z1 + s * w(i + 1)), p.g(x1, h1, z1), p.g(x0, h0, z0)];
            let out = p.site.turn() * glam::Vec3::new(0.0, 0.7, s);
            p.solid.quad_toward(q, [shade(c, k * 0.88), shade(c, k * 0.88), shade(c, k), shade(c, k)], out);
        }
    }
}

/// A box of boards on trestles, falling from `a` to `b`, water running in it.
pub(crate) fn sluice(p: &mut Pen, a: [f32; 3], b: [f32; 3], wide: f32) {
    let pal = p.pal;
    let wood = p.tone(*pal.timber.planks);
    let n = 4;
    let at = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    // its floor and its two sides
    let run = glam::Vec2::new(b[0] - a[0], b[2] - a[2]).normalize_or(glam::Vec2::X);
    let across = glam::Vec2::new(-run.y, run.x);
    let mid = |q: [f32; 3], dy: f32, side: f32| p.r(q[0] + across.x * side, q[1] + dy, q[2] + across.y * side);
    let hw = wide * 0.5;
    let (water, side) = (if p.dead { shade(wood, 0.7) } else { *pal.water.river }, 0.0036);
    let floor = [mid(a, 0.0014, hw), mid(b, 0.0014, hw), mid(b, 0.0014, -hw), mid(a, 0.0014, -hw)];
    let mut walls = Vec::new();
    for s in [-1.0f32, 1.0] {
        walls.push((s, [mid(a, -0.001, s * hw), mid(b, -0.001, s * hw), mid(b, side, s * hw), mid(a, side, s * hw)]));
    }
    let out = p.site.turn() * glam::Vec3::new(across.x, 0.0, across.y);
    p.solid.quad_toward(floor, [water; 4], glam::Vec3::Y);
    for (s, w) in walls {
        p.solid.quad_toward(w, [wood; 4], out * s);
        p.solid.quad_toward(w, [shade(wood, 0.8); 4], out * -s);
    }
    if p.far() {
        return;
    }
    for i in 0..=n {
        let q = at(i as f32 / n as f32);
        if q[1] > 0.004 {
            for s in [-1.0f32, 1.0] {
                let (o, i) = (across * s * (hw + 0.0022), across * s * hw * 0.6);
                p.beam([q[0] + o.x, -0.004, q[2] + o.y], [q[0] + i.x, q[1], q[2] + i.y], 0.0014, shade(wood, 0.72));
            }
        }
    }
}

/// Sluice boxes side by side, a heap waiting at the head of each, and the diggers' huts.
pub(crate) fn sluices(p: &mut Pen, w: &Placer) {
    let pal = p.pal;
    let n = if w.at.hands < 25.0 { 1 } else if w.at.hands < 80.0 { 2 } else { 3 };
    for i in 0..n {
        let z = 0.002 + i as f32 * 0.02;
        let x = -0.008 * i as f32;
        p.heap(-0.071 + x, z, 0.0105, 0.0085, Seed::new(w.at.seed.pick(i), 0.2), *pal.ground.yard_earth, 0.0);
        sluice(p, [-0.062 + x, 0.0195, z], [0.052 + x, 0.0045, z], 0.0092);
    }
    // the water led to them, high on legs, and away
    let far = 0.002 + (n - 1) as f32 * 0.02;
    sluice(p, [-0.063, 0.0235, far + 0.018], [-0.06, 0.0205, -0.004], 0.0052);
    p.way((0.056, 0.01), (0.1, 0.045), 0.006, LIFT + LAYER, *pal.water.river);
    for i in 0..n {
        p.shed(-0.03 + i as f32 * 0.036, 0.0625, 0.12 * (i as f32 - 1.0), 0.0205, 0.0145, 0.0135, Stuff::Boards);
    }
}

/// A tall timber plant: the gravel goes up the ramp, the water comes in by a
/// flume on legs, and both come down through the screens.
pub(crate) fn plant(p: &mut Pen, w: &Placer) {
    let pal = p.pal;
    let k = if w.at.hands >= 200.0 { 1.25 } else { 1.0 };
    let wood = p.tone(*pal.timber.boards);
    p.shed(0.0, 0.012, 0.0, 0.034 * k, 0.024, 0.046 * k, Stuff::Boards);
    p.shed(0.0, 0.0335, 0.0, 0.048 * k, 0.019, 0.0165, Stuff::Boards);
    // the ramp up to its head
    p.beam([-0.088, 0.004, 0.012], [-0.012 * k, 0.045 * k, 0.012], 0.0046, wood);
    if !p.far() {
        for i in 1..4 {
            let t = i as f32 / 4.0;
            let (x, y) = (-0.088 + (0.088 - 0.012 * k) * t, 0.004 + (0.045 * k - 0.004) * t);
            for z in [0.006, 0.018] {
                p.beam([x, -0.004, z], [x, y, 0.012], 0.0022, shade(wood, 0.8));
            }
        }
    }
    sluice(p, [0.1, 0.034 * k, 0.012], [0.016 * k, 0.03 * k, 0.012], 0.006);
    sluice(p, [0.026 * k, 0.012, 0.052], [0.096, 0.004, 0.06], 0.0062);
    p.heap(-0.092, 0.012, 0.0135, 0.011, w.at.seed, *pal.ground.yard_earth, 0.0);
    p.shed(-0.064, 0.055, 0.2, 0.024, 0.0155, 0.0145, Stuff::Boards);
    // it lifts by steam
    p.chimney(0.029 * k, 0.025, 0.058 * k, 0.0036, *pal.iron.plate, 0.8, w.at.seed.pick(8));
}

/// A dredge: a house afloat on the pond it digs before it and fills behind
/// it, a ladder of buckets let down at its bow, a long arm at its stern that
/// lays the washed gravel in ridges.
pub(crate) fn dredge(p: &mut Pen, w: &Placer) {
    let pal = p.pal;
    let k = if w.at.hands >= 250.0 { 1.2 } else { 1.0 };
    p.round(0.012, 0.03, 0.094, 0.037, LIFT + LAYER, w.at.seed, *pal.water.river);
    let steel = p.tone(*pal.iron.steelwork);
    let (hull, wall, roof) = (p.tone(*pal.iron.plate), p.tone(*pal.modern.cladding_white), p.tone(*pal.modern.shed_roof));
    let was = p.enter(0.0, 0.026, -0.16);
    p.boxy(0.0, 0.0, 0.076 * k, 0.029, 0.0, 0.0085, hull, *pal.timber.planks);
    // its house, two decks and a third
    p.boxy(-0.004, 0.0, 0.054 * k, 0.0225, 0.0085, 0.0205, wall, roof);
    p.boxy(-0.009, 0.0, 0.03 * k, 0.0165, 0.029, 0.0135, shade(wall, 0.97), roof);
    if !p.far() {
        let glass = *pal.glass.window;
        for (y, n, half) in [(0.0165, 4, 0.0113), (0.0335, 2, 0.0083)] {
            for i in 0..n {
                let x = -0.004 + (i as f32 - (n as f32 - 1.0) * 0.5) * 0.0125 * k - if n == 2 { 0.005 } else { 0.0 };
                for s in [-1.0f32, 1.0] {
                    p.boxy(x, s * half, 0.0062, 0.0014, y, 0.0068, glass, glass);
                }
            }
        }
    }
    // the gantry and the bucket ladder at the bow
    let bow = 0.036 * k;
    for z in [-0.0085, 0.0085] {
        p.beam([bow - 0.004, 0.0085, z], [bow + 0.004, 0.047, z * 0.45], 0.0032, steel);
        p.beam([bow - 0.018, 0.03, z], [bow + 0.004, 0.046, z * 0.45], 0.0022, steel);
    }
    p.beam([bow - 0.022, 0.028, 0.0], [bow + 0.034, 0.004, 0.0], 0.0064, shade(steel, 0.8));
    if !p.far() {
        p.beam([bow + 0.004, 0.0465, 0.0], [bow + 0.026, 0.009, 0.0], 0.0009, *pal.iron.winding_gear);
    }
    if p.near() {
        // the buckets on their chain
        for i in 0..8 {
            let t = i as f32 / 8.0;
            p.boxy(bow - 0.014 + 0.046 * t, 0.0, 0.0038, 0.0074, 0.0285 - 0.0197 * t, 0.0036, *pal.iron.winding_gear, *pal.iron.plate);
        }
    }
    // the stacker astern, held up by a mast
    p.beam([-0.028 * k, 0.026, 0.0], [-0.098, 0.034, -0.008], 0.0052, steel);
    p.beam([-0.026 * k, 0.029, 0.0], [-0.026 * k, 0.055, 0.0], 0.0028, steel);
    if !p.far() {
        p.beam([-0.026 * k, 0.054, 0.0], [-0.088, 0.035, -0.007], 0.0009, *pal.iron.winding_gear);
    }
    p.site = was;
}

/// A steel drum turning on a frame, a hopper at its head, belts that throw
/// the clean gravel into cones, and the pond where the water settles.
pub(crate) fn screen(p: &mut Pen, w: &Placer) {
    let pal = p.pal;
    let k = if w.at.hands >= 80.0 { 1.25 } else { 1.0 };
    let (paint, steel) = (p.tone(*pal.iron.pump_paint), p.tone(*pal.iron.steelwork));
    p.round(0.05, 0.048, 0.044, 0.021, LIFT + LAYER, w.at.seed, *pal.water.river);
    p.vessel(-0.008, 0.021 * k, 0.012, 0.036 * k, 0.0088 * k, paint);
    for x in [-0.02, 0.006] {
        for z in [0.005, 0.019] {
            p.beam([x * k, -0.004, z], [x * k, 0.015 * k, 0.012], 0.0028, steel);
        }
    }
    // the hopper it is fed from
    p.boxy(-0.04 * k, 0.012, 0.0145, 0.0155, 0.0135, 0.0145 * k, steel, *pal.ground.yard_earth);
    for z in [0.0055, 0.0185] {
        p.beam([-0.045 * k, -0.004, z], [-0.045 * k, 0.0135, z], 0.0026, steel);
        p.beam([-0.035 * k, -0.004, z], [-0.035 * k, 0.0135, z], 0.0026, steel);
    }
    for (x, z, r) in [(0.074, 0.006, 0.0165), (0.05, -0.012, 0.0125)] {
        p.beam([0.012 * k, 0.012, 0.01], [x - 0.005, r * k * 0.8 + 0.006, z], 0.0032, steel);
        p.heap(x, z, r * k, r * k * 0.8, w.at.seed, *pal.ground.washed_gravel, 0.0);
    }
    p.heap(-0.078, 0.014, 0.017 * k, 0.012 * k, w.at.seed, *pal.ground.yard_earth, 0.0);
    p.shed(-0.052, 0.056, 0.0, 0.03, 0.015, 0.0145, Stuff::Sheet);
}
