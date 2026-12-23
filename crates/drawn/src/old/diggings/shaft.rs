//! The underground mine: what winds up the shaft, by its age; what stands
//! round it, by its hands; and the tip beside it, by all it has raised.

use super::parts::{Pen, Stuff, LAYER, LIFT};
use super::Working;
use crate::old::colour::{lerp, shade, Rgba};
use crate::old::hash::Seed;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::scale::STOREY;
use crate::old::site::Site;
use crate::old::trees::{bush, Greenery};

/// What the mine raises, as far as its tip and its buildings show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ore {
    Coal,
    Iron,
    /// copper, tin, lead and the rest: grey rock, and an engine house of stone
    Metal,
}

impl Ore {
    pub const ALL: [Ore; 3] = [Ore::Coal, Ore::Iron, Ore::Metal];

    /// What the mine is, in plain words.
    pub fn label(self) -> &'static str {
        match self {
            Ore::Coal => "a colliery",
            Ore::Iron => "an iron mine",
            Ore::Metal => "a metal mine",
        }
    }
}

/// What stands over the shaft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Frame {
    /// a windlass drum turned by a horse, and three poles over the hole
    Gin,
    /// a timber headframe and a steam winding engine
    Timber,
    /// a lattice of steel
    Steel,
    /// a concrete tower with the winding engine in its head
    Tower,
}

impl Frame {
    pub const ALL: [Frame; 4] = [Frame::Gin, Frame::Timber, Frame::Steel, Frame::Tower];

    pub fn label(self) -> &'static str {
        match self {
            Frame::Gin => "horse gin",
            Frame::Timber => "timber headframe",
            Frame::Steel => "steel headframe",
            Frame::Tower => "winding tower",
        }
    }
}

/// A mine to draw.
#[derive(Clone, Copy, Debug)]
pub struct Mine {
    pub ore: Ore,
    pub at: Working,
}

/// How long the gear over a shaft lasts, in years: the hoist's `life` in data/matter/tasks.toml.
pub(crate) const GEAR_LIFE: f32 = 30.0;
/// The hands at which a mine has a second shaft, and at which it is worth a tower.
pub(crate) const SECOND_SHAFT: f32 = 350.0;
/// Cubic metres of dead rock brought up with a tonne of what is wanted (picked by hand).
pub(crate) const WASTE: f32 = 0.15;
/// The tips: each begins where the one before was full, in cubic metres, and
/// stands where it stood. The last takes all that is left.
pub(crate) const TIPS: [(f32, f32, f32); 4] = [(4.0e3, 0.052, -0.016), (3.0e4, 0.079, 0.026), (3.0e5, 0.142, -0.022), (1.0e6, 0.215, 0.012)];
/// How wide a tip of a cubic metre would be, in map units: a cone's true
/// size, drawn twice over (a house is drawn some twelve times over).
pub(crate) const TIP: f32 = 0.00124;
/// A tip's height over its half-width.
pub(crate) const STEEP: f32 = 0.56;

impl Mine {
    /// The year the gear over the shaft was last put up.
    pub(crate) fn fitted(&self) -> i32 {
        self.at.fitted(GEAR_LIFE, 11)
    }

    /// What stands over the shaft: by what the town knew when it was put up.
    pub fn frame(&self) -> Frame {
        let (year, t) = (self.fitted(), &self.at.learnt);
        if year < t.hoist {
            Frame::Gin
        } else if year >= t.power_loader && self.at.hands >= 150.0 {
            Frame::Tower
        } else if year >= t.steel_frame {
            Frame::Steel
        } else {
            Frame::Timber
        }
    }

    /// Each tip that has been begun: its middle, its half-width, its height.
    pub fn tips(&self) -> Vec<(f32, f32, f32, f32)> {
        let mut rest = self.at.raised.max(0.0) * WASTE;
        let mut out = Vec::new();
        for (room, x, z) in TIPS {
            let v = rest.min(room);
            rest -= v;
            let r = TIP * v.cbrt();
            if r > 0.007 || out.is_empty() {
                let r = r.max(0.007);
                out.push((x, z, r, r * STEEP));
            }
        }
        out
    }

    /// How far it reaches from the shaft: to the left (its engine house and
    /// yard), to the right (its tips), and to back and front.
    pub fn reach(&self) -> (f32, f32, f32) {
        let tips = self.tips();
        let right = tips.iter().map(|t| t.0 + t.2 * 1.12).fold(0.07, f32::max);
        let deep = tips.iter().map(|t| t.1.abs() + t.2 * 1.12).fold(0.105, f32::max);
        (0.162, right, deep)
    }
}

/// A mine: the gear over the shaft, the house of the engine that winds it,
/// the yard and its sheds as its hands need them, and the tips, of which the
/// last still grows. Left, it goes cold; its headframe comes down in its
/// turn, its engine house loses its roof, and the tips green over.
pub fn mine(solid: &mut MeshBuf, smoke: &mut MeshBuf, green: &mut Greenery, flat: &mut MeshBuf, site: &Site, m: &Mine, pal: &Palette) {
    let frame = m.frame();
    let idle = m.at.idle();
    let mut p = Pen { solid, smoke, flat, site: *site, pal, detail: m.at.detail, dead: idle.is_some() };
    let seed = m.at.seed;
    let years = idle.unwrap_or(0);
    let grown = (years as f32 / 45.0).min(1.0);
    let spoil = match m.ore {
        Ore::Coal => *pal.ground.spoil_coal,
        Ore::Iron => *pal.ground.spoil_ironstone,
        Ore::Metal => *pal.ground.spoil_stone,
    };
    // the yard, black with coal or red with ore
    let yard = lerp(lerp(*pal.ground.yard_earth, spoil, 0.36), *pal.ground.yard_weeds, grown * 0.85);
    let big = m.at.hands >= SECOND_SHAFT;
    let mid = m.at.hands >= 90.0;
    let half = if big { 0.125 } else if mid { 0.098 } else { 0.07 };
    p.round(-0.012 - half * 0.18, 0.008, half, half * 0.72, LIFT, seed, yard);
    let tips = m.tips();
    for (i, t) in tips.iter().enumerate() {
        p.heap(t.0, t.1, t.2, t.3, Seed::new(seed.pick(50 + i as i32), seed.pick(60 + i as i32)), shade(spoil, 1.0 - 0.04 * i as f32), grown * 1.1);
    }
    // what grows on it, once it has been left long enough
    if years > 18 {
        for (i, t) in tips.iter().enumerate() {
            let n = ((t.2 * 55.0) as usize).min(7) * (years as usize - 10).min(40) / 40;
            for k in 0..n {
                let a = seed.pick(200 + (i * 9 + k) as i32) * std::f32::consts::TAU;
                let f = 0.45 + 0.4 * seed.pick(300 + (i * 9 + k) as i32);
                let at = p.r(t.0 + a.cos() * t.2 * f, t.3 * (1.0 - f) * 0.92 - 0.004, t.1 + a.sin() * t.2 * f);
                bush(green, &Site::level(at, 0.0), 0.5 + 0.5 * f, a, pal);
            }
        }
    }
    if frame == Frame::Gin {
        gin(&mut p, m, years);
        if years <= 15 && mid {
            p.shed(-0.02, 0.05, 0.1, 0.028, 0.0165, 0.0145, Stuff::Boards);
        }
        return;
    }
    let electric = m.fitted() >= m.at.learnt.cutter;
    let stands = match frame {
        Frame::Timber => years <= 12,
        Frame::Steel => years <= 22,
        _ => years <= 32,
    };
    let k = if big { 1.18 } else if mid { 1.0 } else { 0.82 };
    if stands {
        match frame {
            Frame::Timber => headframe(&mut p, 0.0, 0.092 * k, false, seed.u),
            Frame::Steel => headframe(&mut p, 0.0, 0.122 * k, true, seed.u),
            _ => tower(&mut p, 0.17 * k),
        }
        if big && frame != Frame::Tower {
            // the second shaft, which brings up the air
            let was = p.enter(-0.014, -0.058, 0.0);
            headframe(&mut p, 0.0, if frame == Frame::Steel { 0.1 } else { 0.082 }, frame == Frame::Steel, seed.v);
            p.site = was;
        }
        // the way the tubs go up the tip that still grows
        if let (Some(t), false) = (tips.last(), idle.is_some()) {
            if t.2 > 0.018 {
                gantry(&mut p, (0.012, 0.0, 0.017), (t.0 - t.2 * 0.12, t.1, t.3 + 0.004), frame);
            }
        }
    } else {
        // the shaft, filled and capped
        p.boxy(0.0, 0.0, 0.017, 0.017, 0.0, 0.0062, *pal.stone.shed, shade(*pal.stone.shed, 1.08));
    }
    engine_house(&mut p, m, frame, electric, k, years);
    if years > 15 {
        return;
    }
    let yards = if electric { Stuff::Sheet } else if m.ore == Ore::Metal { Stuff::Stone } else { Stuff::Brick };
    if mid {
        // the smithy and the stores, and the lamp room and the baths once there are any
        p.shed(-0.052, 0.054, 0.0, 0.046, 0.019, STOREY, yards);
        screens(&mut p, m, electric, if big { 1.35 } else { 1.0 });
    }
    if big {
        p.shed(-0.119, 0.05, std::f32::consts::FRAC_PI_2, 0.05, 0.022, 2.0 * STOREY, Stuff::Brick);
    }
    if !p.far() && idle.is_none() {
        // props for the workings, stacked in the yard
        let logs = *pal.timber.logs;
        for i in 0..if mid { 3 } else { 1 } {
            p.boxy(0.012 + i as f32 * 0.011, 0.031, 0.0084, 0.0125, 0.0, 0.0062, shade(logs, 1.2), shade(logs, 1.05));
        }
    }
}

/// A drum on an upright post turned by a horse walking a ring, and three
/// poles over the hole it winds from.
pub(crate) fn gin(p: &mut Pen, m: &Mine, years: i32) {
    let pal = p.pal;
    let wood = p.tone(*pal.timber.headframe);
    if years > 12 {
        p.round(0.0, 0.0, 0.0085, 0.0085, LIFT + LAYER, m.at.seed, *pal.ground.yard_cinders);
        return;
    }
    // over the hole
    let top = [0.0, 0.042, 0.0];
    let t = p.by(0.0036, 0.0032, 0.0026);
    for f in [[-0.013, -0.004, 0.011], [-0.013, -0.004, -0.011], [0.015, -0.004, 0.0]] {
        p.beam(f, top, t, wood);
    }
    p.boxy(0.0, 0.0, 0.0125, 0.0125, 0.0, 0.0046, shade(wood, 1.3), *pal.smoke.soot);
    // the ring the horse treads, and the drum in the middle of it under a thatched cap
    let (cx, cz) = (-0.05, 0.004);
    p.round(cx, cz, 0.0285, 0.0285, LIFT + LAYER, m.at.seed, *pal.ground.lane_dust);
    p.drum(cx, cz, 0.0145, 0.0092, 0.0068, 0.001, shade(*pal.timber.boards, 1.05), *pal.timber.boards);
    p.beam([cx, 0.0, cz], [cx, 0.031, cz], 0.0032, wood);
    // the beam overhead that holds the post, on its two legs
    p.beam([cx, 0.03, cz - 0.031], [cx, 0.03, cz + 0.031], 0.003, wood);
    for s in [-1.0f32, 1.0] {
        p.beam([cx - 0.008, -0.004, cz + s * 0.031], [cx, 0.03, cz + s * 0.031], 0.0026, wood);
        if !p.far() {
            p.beam([cx + 0.008, -0.004, cz + s * 0.031], [cx, 0.03, cz + s * 0.031], 0.0026, wood);
        }
    }
    if p.far() {
        return;
    }
    // the arm, and the horse at the end of it
    let a = m.at.seed.v * std::f32::consts::TAU;
    let at = |r: f32| (cx + a.cos() * r, cz + a.sin() * r);
    let (ex, ez) = at(0.0225);
    p.beam([cx, 0.0118, cz], [ex, 0.0098, ez], 0.0022, wood);
    if !p.dead {
        // (the horse faces along the ring)
        let was = p.enter(ex, ez, -a - std::f32::consts::FRAC_PI_2);
        let bay = *pal.timber.door;
        p.boxy(0.0, 0.0, 0.0088, 0.0032, 0.0048, 0.0036, bay, shade(bay, 1.12));
        p.beam([0.0038, 0.0072, 0.0], [0.0068, 0.0118, 0.0], 0.0022, bay);
        p.beam([0.0062, 0.0116, 0.0], [0.009, 0.0104, 0.0], 0.0018, shade(bay, 0.9));
        if p.near() {
            for (x, z) in [(-0.0036, -0.001), (-0.0036, 0.001), (0.0034, -0.001), (0.0034, 0.001)] {
                p.beam([x, 0.0, z], [x, 0.005, z], 0.001, shade(bay, 0.8));
            }
        }
        p.site = was;
    }
    if p.near() {
        // the two ropes from the drum over the pulleys and down
        for s in [-1.0f32, 1.0] {
            p.beam([cx + 0.002, 0.018, cz + s * 0.0088], [0.0, 0.0405, s * 0.002], 0.0005, *pal.rail.rope);
        }
        p.wheel([0.0, 0.041, 0.0032], 0.0036, 0.0012, 0.0, *pal.iron.winding_gear);
    }
}

/// A headframe `h` high over a shaft: four legs, two long stays raking back
/// toward the engine that winds it, two wheels at the head, and the stage at
/// its foot where the tubs come out.
pub(crate) fn headframe(p: &mut Pen, x: f32, h: f32, steel: bool, turn: f32) {
    let pal = p.pal;
    let col: Rgba = p.tone(if steel { *pal.iron.steelwork } else { *pal.timber.headframe });
    let iron = p.tone(*pal.iron.winding_gear);
    let (hb, ht, t) = if steel { (0.0125, 0.0072, 0.0026) } else { (0.0145, 0.0062, 0.0036) };
    let stay = h * if steel { 0.5 } else { 0.44 };
    if p.far() {
        p.lattice(x, 0.0, hb, ht, h, t, 0, col);
        p.beam([x - stay, -0.004, 0.0], [x, h * 0.97, 0.0], 0.0046, shade(col, 0.95));
        p.wheel([x, h + 0.006, 0.0], 0.0125, 0.004, 0.0, iron);
        return;
    }
    p.lattice(x, 0.0, hb, ht, h, t, if steel { 5 } else { 4 }, col);
    let spread = if steel { 0.016 } else { 0.0125 };
    for s in [-1.0f32, 1.0] {
        p.beam([x - stay, -0.006, s * spread], [x - ht * 0.4, h, s * ht], t * 1.25, shade(col, 0.96));
    }
    if p.near() {
        for k in [0.3, 0.55, 0.78] {
            let q = |s: f32, k: f32| [x - stay + (stay - ht * 0.4) * k, h * k, s * (spread + (ht - spread) * k)];
            p.beam(q(-1.0, k), q(1.0, k), t * 0.7, shade(col, 0.88));
            p.beam(q(-1.0, k), q(1.0, k - 0.2), t * 0.45, shade(col, 0.84));
        }
    }
    // the platform at the head, and the wheels, one a little behind the other
    p.boxy(x, 0.0, ht * 2.6, ht * 2.9, h, 0.0022, shade(col, 0.8), shade(col, 0.95));
    let rad = if steel { 0.0125 } else { 0.0108 };
    for (dx, z) in [(0.0, 0.0034), (-0.002, -0.0034)] {
        p.wheel([x + dx, h + rad * 0.92, z], rad, 0.0024, turn * 2.0, iron);
        if p.near() {
            // the rope over it, back to the engine and down the shaft
            if !p.dead {
                p.beam([x + dx - rad * 0.6, h + rad * 1.65, z], [x - stay * 1.32, 0.016, z * 0.8], 0.0005, iron);
                p.beam([x + dx + rad * 0.95, h + rad * 0.92, z], [x + dx + rad * 0.6, 0.02, z * 0.8], 0.0005, iron);
            }
            p.beam([x + dx, h, z - 0.0026], [x + dx, h + rad, z - 0.0026], 0.0012, col);
            p.beam([x + dx, h, z + 0.0026], [x + dx, h + rad, z + 0.0026], 0.0012, col);
        }
    }
    if steel {
        // a little roof over the wheels
        let y = h + rad * 2.12;
        p.boxy(x, 0.0, rad * 2.2, ht * 2.5, y, 0.0022, shade(col, 0.9), *pal.modern.shed_roof);
        for s in [-1.0f32, 1.0] {
            p.beam([x + s * rad * 0.95, h, 0.0066 * s], [x + s * rad * 0.95, y, 0.0066 * s], 0.0014, col);
        }
    }
    // the stage, boarded in
    let w = p.tone(if steel { *pal.brick.shed } else { *pal.timber.boards });
    p.boxy(x + 0.002, 0.0, hb * 2.0 + 0.012, hb * 2.0 + 0.006, 0.0, 0.0165, w, shade(*pal.roofs.barn, 1.1));
    p.boxy(x + 0.002, hb + 0.0034, 0.0098, 0.0014, 0.0, 0.0105, *pal.smoke.soot, *pal.smoke.soot);
}

/// A concrete tower over the shaft, `h` high, the winding engine behind the glass at its head.
pub(crate) fn tower(p: &mut Pen, h: f32) {
    let pal = p.pal;
    let col = p.tone(*pal.modern.concrete);
    let glass = *pal.modern.curtain_glass;
    let (w, d) = (0.034, 0.029);
    p.boxy(0.0, 0.0, w, d, 0.0, h * 0.76, col, col);
    p.boxy(0.0, 0.0, w + 0.007, d + 0.006, h * 0.76, h * 0.24, shade(col, 1.04), *pal.modern.felt);
    // the band of glass round its head
    let (y, tall) = (h * 0.84, 0.0095);
    p.boxy(0.0, 0.0, w + 0.0084, d + 0.0074, y, tall, glass, glass);
    // and one slot of it up the front
    p.boxy(0.0, d * 0.5, 0.0052, 0.0016, 0.022, h * 0.68, glass, glass);
    p.shed(0.0, 0.029, 0.0, 0.05, 0.026, 1.4 * STOREY, Stuff::Sheet);
    if p.near() {
        for i in 0..5 {
            let y = 0.03 + i as f32 * 0.022;
            if y < h * 0.7 {
                p.boxy(0.0, 0.0, w + 0.0009, d + 0.0009, y, 0.0009, shade(col, 0.88), col);
            }
        }
        for x in [-0.014, -0.005, 0.005, 0.014] {
            p.boxy(x, 0.0, 0.0012, d + 0.0092, y, tall, col, col);
        }
        p.boxy(0.009, -0.006, 0.0085, 0.0072, h, 0.0055, shade(col, 0.94), col);
        p.beam([-0.012, h, 0.006], [-0.012, h + 0.017, 0.006], 0.0007, *pal.iron.steelwork);
    }
}

/// The house of the winding engine, on the side the stays rake to, with its
/// boilers' chimney while it is steam that winds.
pub(crate) fn engine_house(p: &mut Pen, m: &Mine, frame: Frame, electric: bool, k: f32, years: i32) {
    if frame == Frame::Tower {
        return;
    }
    let pal = p.pal;
    let x = -0.079 * k.max(0.9);
    let stone = m.ore == Ore::Metal && !electric;
    let roofed = years <= 12;
    if stone {
        // the tall house of a beam engine, its chimney built into one corner: they stand long after
        let col = *pal.stone.works;
        let h = 2.6 * STOREY * k.min(1.05);
        if roofed {
            p.shed(x, 0.0, std::f32::consts::FRAC_PI_2, 0.0225, 0.0255, h, Stuff::Stone);
        } else {
            p.ruin(x, 0.0, 0.026, 0.0225, h, m.at.seed, col);
        }
        p.chimney(x - 0.0155, -0.0125, h * 1.42, 0.0058, col, 0.9, m.at.seed.pick(5));
        if roofed {
            // the engine's beam through the wall, over its own pit
            let dip = if p.dead { 0.004 } else { 0.0045 * (m.at.seed.v * 6.0).sin() };
            p.beam([x + 0.008, h * 0.8 - dip * 0.4, 0.0], [x + 0.032, h * 0.8 + dip, 0.0], 0.0038, *pal.iron.winding_gear);
            if !p.far() {
                p.beam([x + 0.0315, 0.0, 0.0], [x + 0.0315, h * 0.8 + dip, 0.0], 0.0022, *pal.timber.headframe);
            }
        }
        return;
    }
    let (len, dep, h) = (0.043 * k, 0.026, if electric { 1.3 * STOREY } else { 1.45 * STOREY });
    if !roofed {
        if years <= 50 {
            p.ruin(x, 0.0, len, dep, h * 0.8, m.at.seed, *pal.brick.shed);
        }
        return;
    }
    p.shed(x, 0.0, 0.0, len, dep, h, Stuff::Brick);
    if !electric {
        // the boilers in the open under a lean roof of sheet, and their chimney
        let plate = *pal.iron.plate;
        for i in 0..if k > 1.1 { 3 } else { 2 } {
            p.vessel(x + 0.002, 0.0062, -0.022 - i as f32 * 0.0115, 0.028, 0.0048, plate);
        }
        let tall = if frame == Frame::Steel { 0.118 } else { 0.092 };
        p.chimney(x - len * 0.5 - 0.0115, -0.026, tall * k, 0.0066, *pal.brick.chimney, 1.25 * k, m.at.seed.pick(5));
    }
}

/// The shed on legs where what comes up is picked over and tipped into wagons, tied to the shaft by a bridge.
pub(crate) fn screens(p: &mut Pen, m: &Mine, electric: bool, k: f32) {
    let pal = p.pal;
    let (wall, roof) = if electric { (*pal.modern.cladding_blue, *pal.modern.shed_roof) } else { (*pal.timber.boards, *pal.roofs.barn) };
    let (wall, roof) = (p.tone(wall), p.tone(roof));
    let (x, z, len, dep) = (0.018, 0.064, 0.05 * k, 0.026);
    let (y, h) = (0.0165, if electric { 0.036 * k } else { 0.0215 * k });
    p.boxy(x, z, len, dep, y, h, wall, roof);
    let post = shade(wall, 0.66);
    let n = p.by(2, 3, 4);
    for i in 0..n {
        let px = x - len * 0.5 + 0.004 + (len - 0.008) * i as f32 / (n - 1) as f32;
        for s in [-1.0f32, 1.0] {
            p.beam([px, -0.004, z + s * (dep * 0.5 - 0.003)], [px, y, z + s * (dep * 0.5 - 0.003)], 0.003, post);
        }
    }
    // the bridge from the stage at the shaft
    p.beam([0.004, 0.018, 0.012], [x - 0.006, y + h * 0.55, z - dep * 0.5], 0.0062, shade(wall, 0.88));
    if p.far() {
        return;
    }
    let glass = *pal.glass.window;
    let panes = (len / 0.0125) as usize;
    for i in 0..panes {
        let px = x - len * 0.5 + len * (i as f32 + 0.5) / panes as f32;
        p.boxy(px, z + dep * 0.5, 0.0064, 0.0014, y + h * 0.42, 0.0066, glass, glass);
    }
    // the wagons under it, loaded
    if !p.dead {
        let load = match m.ore {
            Ore::Coal => *pal.goods.coal,
            Ore::Iron => *pal.ground.spoil_ironstone,
            Ore::Metal => *pal.ground.spoil_stone,
        };
        for i in 0..panes.min(4) {
            let px = x - len * 0.5 + 0.0075 + i as f32 * 0.0135;
            p.boxy(px, z, 0.0112, 0.0072, 0.0032, 0.0062, *pal.timber.fence, load);
        }
    }
}

/// The way up a tip: a track on trestles from the stage at the shaft to the top of the heap.
pub(crate) fn gantry(p: &mut Pen, a: (f32, f32, f32), b: (f32, f32, f32), frame: Frame) {
    let pal = p.pal;
    let col = if frame == Frame::Timber { *pal.timber.headframe } else { *pal.iron.steelwork };
    let at = |t: f32| [a.0 + (b.0 - a.0) * t, a.2 + (b.2 - a.2) * t, a.1 + (b.1 - a.1) * t];
    p.beam(at(0.0), at(1.0), 0.0042, shade(col, 1.05));
    if p.far() {
        return;
    }
    let n = (((b.0 - a.0) / 0.034) as usize).clamp(1, 6);
    for i in 0..n {
        let q = at((i as f32 + 0.6) / n as f32);
        p.beam([q[0], -0.004, q[2] + 0.004], q, 0.0022, shade(col, 0.85));
        p.beam([q[0], -0.004, q[2] - 0.004], q, 0.0022, shade(col, 0.8));
    }
    if p.near() {
        // tubs on their way up
        for t in [0.25, 0.5, 0.75] {
            let q = at(t);
            p.boxy(q[0], q[2], 0.006, 0.0042, q[1] + 0.0022, 0.0036, *pal.iron.winding_gear, *pal.goods.coal);
        }
    }
}
