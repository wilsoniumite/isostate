//! Wells: a field of many small ones round the tanks they feed.

use super::parts::{Pen, Stuff, LAYER, LIFT};
use super::{many, scrub, Learnt, Working, STANDS};
use crate::old::trees::Greenery;
use crate::old::colour::{lerp, shade, Rgba};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::scale::STOREY;
use crate::old::site::Site;

/// What a well brings up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Well {
    Oil,
    Gas,
    /// sulphur melted underground and run out to set in a block
    Sulphur,
    /// strong brine from under a salt flat
    Brine,
}

impl Well {
    pub const ALL: [Well; 4] = [Well::Oil, Well::Gas, Well::Sulphur, Well::Brine];

    /// What the field is, in plain words.
    pub fn label(self) -> &'static str {
        match self {
            Well::Oil => "an oil field",
            Well::Gas => "a gas field",
            Well::Sulphur => "a sulphur field",
            Well::Brine => "a brine field",
        }
    }

    /// Tonnes a year at which a field shows its first three wells (picked by hand).
    pub(crate) fn unit(self) -> f32 {
        match self {
            Well::Oil => 3_000.0,
            Well::Gas | Well::Sulphur => 6_000.0,
            Well::Brine => 20_000.0,
        }
    }
}

/// A field of wells to draw.
#[derive(Clone, Copy, Debug)]
pub struct Wells {
    pub kind: Well,
    pub at: Working,
}

/// How a well is rigged, by what its town knew in the year it was last fitted out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Rig {
    /// a hole punched by hand: three poles, and a springing sapling that lifts the chisel
    Pole,
    /// a timber derrick over the hole, a walking beam and an engine's shed
    Timber,
    /// the same in steel, taller
    Steel,
    /// no derrick: a nodding pump, or a gas well's tree of valves
    Pump,
    /// several wells drilled from one levelled pad
    Pad,
}

impl Rig {
    pub(crate) fn of(year: i32, t: &Learnt) -> Rig {
        if year >= t.cnc {
            Rig::Pad
        } else if year >= t.diesel_lorry {
            Rig::Pump
        } else if year >= t.steel_frame {
            Rig::Steel
        } else if year >= t.cable_tool {
            Rig::Timber
        } else {
            Rig::Pole
        }
    }
}

/// The years a well's rig lasts before it is fitted out afresh.
pub(crate) const RIG_LIFE: f32 = 25.0;
/// How far apart wells stand (each has this squared, about, of ground), and
/// the room kept in the middle for the tanks.
pub(crate) const APART: f32 = 0.052;
pub(crate) const MIDDLE: f32 = 1.9;

impl Wells {
    /// How many wells the field has drilled that still give.
    pub fn count(&self) -> usize {
        many(self.at.out, self.kind.unit(), 3.0, 2, 24)
    }

    /// Where the `i`th well is, about the tanks: each beyond the last, so a field grows outward.
    pub(crate) fn place(&self, i: usize) -> (f32, f32) {
        let s = self.at.seed;
        let a = s.u * 6.0 + i as f32 * 2.399_963 + 0.35 * (s.pick(40 + i as i32) - 0.5);
        let r = self.ponds() + APART * (i as f32 + MIDDLE).sqrt();
        (a.cos() * r, a.sin() * r)
    }

    /// How far the field reaches from its middle.
    pub fn reach(&self) -> f32 {
        self.ponds() + APART * (self.count() as f32 - 1.0 + MIDDLE).sqrt() + 0.078
    }

    /// The room its ponds take in the middle beyond what tanks do.
    pub(crate) fn ponds(&self) -> f32 {
        if self.kind == Well::Brine { 0.03 } else { 0.0 }
    }
}

/// A field of wells: small rigs scattered about a set of tanks, tied to it
/// by worn ways or pipes, with no headframe and no heap. It is told from a
/// mine by being many small things, and its age by whether derricks stand
/// over it or pumps nod in it. Left, it stands rusting for some years and
/// then only its worn ground shows.
pub fn wells(solid: &mut MeshBuf, smoke: &mut MeshBuf, green: &mut Greenery, flat: &mut MeshBuf, site: &Site, w: &Wells, pal: &Palette) {
    let idle = w.at.idle();
    let mut p = Pen { solid, smoke, flat, site: *site, pal, detail: w.at.detail, dead: idle.is_some() };
    let cleared = idle.is_some_and(|y| y > STANDS);
    let overgrown = idle.map_or(0.0, |y| (y as f32 / 58.0).min(0.85));
    let ground = |c: Rgba| lerp(c, *pal.ground.yard_weeds, overgrown);
    let n = w.count();
    // the ways from the tanks out to each well, and the trodden ground
    let dust = ground(*pal.ground.lane_dust);
    // the ground is black where oil has been spilt on it for years, and cinders where gas and sulphur are handled
    let soiled = match w.kind {
        Well::Oil => shade(*pal.ground.yard_cinders, 0.56),
        Well::Brine => *pal.ground.yard_earth,
        _ => shade(*pal.ground.yard_cinders, 0.86),
    };
    p.round(0.0, 0.0, 0.062, 0.052, LIFT, w.at.seed, ground(shade(soiled, 1.15)));
    for i in 0..n {
        let rig = Rig::of(w.at.fitted(RIG_LIFE, 60 + i as i32), &w.at.learnt);
        let (x, z) = w.place(i);
        // wells are drilled several to a pad: of the old places every third is kept
        if rig == Rig::Pad && i % 3 != 0 {
            continue;
        }
        // from just inside the edge of the middle's ground
        let e = if w.kind == Well::Brine { 0.049 / x.abs().max(z.abs()).max(0.05) } else { 0.036 / x.hypot(z).max(0.05) };
        p.way((x * e, z * e), (x, z), 0.006, LIFT - LAYER, dust);
        let was = p.enter(x, z, (w.at.seed.pick(90 + i as i32) - 0.5) * 1.3);
        let phase = w.at.seed.pick(130 + i as i32);
        if cleared {
            p.round(0.0, 0.0, 0.021, 0.016, LIFT, w.at.seed, ground(soiled));
            // a capped pipe stands where the well was
            p.boxy(0.0, 0.0, 0.003, 0.003, 0.0, 0.0085, *pal.iron.plate, *pal.iron.plate);
        } else {
            well(&mut p, w.kind, rig, phase, soiled);
        }
        p.site = was;
        if w.kind != Well::Oil && !cleared {
            // what comes up under its own pressure goes by pipe
            p.pipe((x * e, z * e), (x * 0.94, z * 0.94), 0.0024, p.tone(*pal.iron.steelwork));
        }
    }
    if !cleared {
        middle(&mut p, w, n);
    }
    // what is left long enough goes to scrub: a clump at every old well, and some about the tanks'
    scrub(green, &p, idle, (0..n).map(|i| w.place(i)).chain([(-0.03, 0.012), (0.026, -0.02), (0.008, 0.03)]), w.at.seed);
}

/// One well, its hole at the frame's middle and its machinery along +x.
pub(crate) fn well(p: &mut Pen, kind: Well, rig: Rig, phase: f32, soiled: Rgba) {
    let pal = p.pal;
    let seed = crate::old::hash::Seed::new(phase, 0.3);
    if rig == Rig::Pad {
        return pad(p, kind, phase, soiled);
    }
    p.round(0.013, 0.0, 0.037, 0.022, LIFT, seed, soiled);
    if rig == Rig::Pole {
        return spring_pole(p, phase);
    }
    if rig == Rig::Pump {
        return if kind == Well::Oil { nodding_pump(p, 1.35, phase) } else { valve_tree(p, kind) };
    }
    let (col, h, hb, t) = match rig {
        Rig::Timber => (*pal.timber.boards, 0.106, 0.0145, p.by(0.0046, 0.0046, 0.0034)),
        _ => (shade(*pal.iron.steelwork, 0.8), 0.13, 0.0135, p.by(0.004, 0.004, 0.0028)),
    };
    let col = p.tone(col);
    p.lattice(0.0, 0.0, hb, 0.0034, h, t, 5, col);
    // boarded in below against the weather, or sheeted: it is this that is seen from afar
    let (skin, up) = (if rig == Rig::Timber { *pal.timber.boards } else { shade(*pal.iron.steelwork, 0.66) }, 0.4);
    let foot = p.r(0.0, 0.0, 0.0);
    let turn = std::f32::consts::FRAC_PI_4 - p.site.yaw;
    let wide = |r: f32| (r + 0.0008) * std::f32::consts::SQRT_2;
    p.solid.frustum_turned(foot, wide(hb), wide(hb + (0.0034 - hb) * up), h * up, 4, turn, 0.004, p.tone(skin), None);
    // the crown block, where the ropes go over
    p.boxy(0.0, 0.0, 0.0084, 0.0076, h, 0.0032, shade(col, 0.72), shade(col, 0.82));
    // the engine's shed at the far end of the beam
    let shed = if rig == Rig::Timber { Stuff::Boards } else { Stuff::Sheet };
    p.shed(0.043, 0.0, 0.0, 0.017, 0.0135, 0.0125, shed);
    if p.far() {
        return;
    }
    // the floor of boards and its low wall of planks
    if p.near() {
        p.boxy(0.0, 0.0, 2.7 * hb, 2.7 * hb, 0.0, 0.0028, shade(*pal.timber.planks, 0.8), *pal.timber.planks);
    }
    // the walking beam on its post, one end over the hole
    let wood = p.tone(*pal.timber.headframe);
    let dip = if p.dead { 0.0042 } else { 0.0044 * (phase * std::f32::consts::TAU).sin() };
    p.beam([0.016, 0.0, 0.0], [0.016, 0.0225, 0.0], 0.0036, wood);
    p.beam([-0.001, 0.0235 + dip, 0.0], [0.034, 0.0235 - dip * 1.06, 0.0], 0.0036, shade(wood, 1.25));
    p.beam([0.0335, 0.004, 0.0], [0.0335, 0.0225 - dip, 0.0], 0.0022, wood);
    if p.near() {
        p.beam([0.0, 0.003, 0.0], [0.0, 0.023 + dip, 0.0], 0.0006, *pal.iron.winding_gear);
        p.wheel([0.0335, 0.0062, 0.0042], 0.0058, 0.0016, phase, wood);
        p.beam([0.016, 0.0, 0.006], [0.016, 0.017, 0.0], 0.0018, wood);
        p.beam([0.016, 0.0, -0.006], [0.016, 0.017, 0.0], 0.0018, wood);
        // the ladder up one side
        for k in 1..8 {
            let y = h * k as f32 / 9.0;
            let r = hb + (0.0034 - hb) * y / h;
            p.beam([-r, y, -0.0016], [-r, y, 0.0016], 0.0006, shade(col, 0.8));
        }
    }
}

/// A hole punched and drawn by hand: three poles over it, a long sapling
/// held down at its butt and propped so that its tip springs, and the tubs
/// that are filled from it.
pub(crate) fn spring_pole(p: &mut Pen, phase: f32) {
    let pal = p.pal;
    let (wood, bark) = (p.tone(*pal.timber.scaffold_pole), p.tone(*pal.timber.logs));
    let t = p.by(0.003, 0.0026, 0.0019);
    for f in [[-0.011, -0.004, 0.01], [-0.011, -0.004, -0.01], [0.012, -0.004, 0.0]] {
        p.beam(f, [0.0, 0.038, 0.0], t, wood);
    }
    p.beam([0.05, 0.002, 0.0], [0.026, 0.0125, 0.0], 0.0032, bark);
    p.beam([0.026, 0.0125, 0.0], [0.0, 0.0225 + 0.003 * phase, 0.0], 0.0024, bark);
    p.beam([0.026, -0.004, 0.0], [0.026, 0.0125, 0.0], 0.0028, bark);
    let was = p.enter(0.014, 0.019, 0.1);
    p.shed(0.0, 0.0, 0.0, 0.0175, 0.0135, 0.0125, Stuff::Boards);
    p.site = was;
    if !p.far() {
        for i in 0..3 {
            p.drum(-0.016 + i as f32 * 0.0056, -0.0155, 0.0, 0.0023, 0.0046, 0.0008, bark, shade(bark, 1.3));
        }
    }
    if p.near() {
        p.beam([0.0, 0.003, 0.0], [0.0, 0.0225, 0.0], 0.0006, *pal.rail.rope);
    }
}

/// A nodding pump: a beam on an A of legs, a horse's head at the well's end
/// of it, and the weights that swing round at the other.
pub(crate) fn nodding_pump(p: &mut Pen, k: f32, phase: f32) {
    let pal = p.pal;
    let (paint, dark) = (p.tone(*pal.iron.pump_paint), p.tone(*pal.iron.winding_gear));
    let turn = if p.dead { 1.9 } else { phase * std::f32::consts::TAU };
    let (px, py) = (0.0185 * k, 0.031 * k);
    let tilt = 0.3 * turn.sin();
    // a point of the beam, `u` along it from the pivot and `v` above it
    let on = |u: f32, v: f32| (px + (u * tilt.cos() - v * tilt.sin()) * k, py + (u * tilt.sin() + v * tilt.cos()) * k);
    if p.far() {
        p.boxy(px, 0.0, 0.034 * k, 0.005 * k, 0.0, 0.026 * k, paint, paint);
        return;
    }
    // the bed it all stands on
    p.boxy(0.024 * k, 0.0, 0.041 * k, 0.0095 * k, 0.0, 0.0024, *pal.modern.concrete, *pal.modern.concrete);
    for z in [-0.0052, 0.0052] {
        p.beam([px - 0.0085 * k, 0.0, z * k], [px, py, 0.0], 0.0022 * k, dark);
        p.beam([px + 0.0085 * k, 0.0, z * k], [px, py, 0.0], 0.0022 * k, dark);
    }
    p.plate(&[on(-0.0155, -0.0024), on(0.0185, -0.0024), on(0.0185, 0.0024), on(-0.0155, 0.0024)], -0.0023 * k, 0.0023 * k, paint);
    // the horse's head: its face is the arc of a circle about the pivot
    let r = 0.0195;
    let arc = |a: f32| on(-r * a.cos(), r * a.sin());
    let head = if p.near() { vec![on(-0.0135, -0.006), on(-0.0135, 0.0056), arc(0.4), arc(0.2), arc(0.0), arc(-0.2), arc(-0.4)] } else { vec![on(-0.0135, -0.006), on(-0.0135, 0.0056), arc(0.4), arc(0.0), arc(-0.4)] };
    p.plate(&head, -0.003 * k, 0.003 * k, paint);
    // the cranks and their weights, and the engine that turns them
    let (cx, cy) = (px + 0.0165 * k, 0.0105 * k);
    let swing = |a: f32, u: f32, v: f32| (cx + (a.cos() * u - a.sin() * v) * k, cy + (a.sin() * u + a.cos() * v) * k);
    let a = -turn;
    for z in [-0.0046f32, 0.0046] {
        let w = [swing(a, -0.0015, -0.0014), swing(a, 0.0085, -0.0036), swing(a, 0.0085, 0.0036), swing(a, -0.0015, 0.0014)];
        p.plate(&w, (z - 0.001) * k, (z + 0.001) * k, dark);
        let (sx, sy) = swing(a, 0.005, 0.0);
        let (bx, by) = on(0.017, 0.0);
        if p.near() {
            p.beam([sx, sy, z * k], [bx, by, 0.0], 0.001 * k, dark);
        }
    }
    p.boxy(cx, 0.0, 0.0066 * k, 0.0052 * k, 0.0, 0.0125 * k, dark, shade(dark, 1.3));
    p.boxy(cx + 0.0105 * k, 0.0, 0.0062 * k, 0.0056 * k, 0.0, 0.0068 * k, paint, shade(paint, 1.1));
    if p.near() {
        // the rod down the hole, from the bridle on the horse's face
        let (hx, hy) = arc(0.0);
        p.beam([hx, 0.004, 0.0], [hx, hy, 0.0], 0.0006, dark);
        p.boxy(hx, 0.0, 0.0026, 0.0026, 0.0, 0.0052, dark, dark);
    }
}

/// The valves at the head of a well whose pressure brings it up, and the hut that keeps them.
pub(crate) fn valve_tree(p: &mut Pen, kind: Well) {
    let pal = p.pal;
    let paint = p.tone(match kind {
        Well::Gas => *pal.walls.lighthouse_red,
        _ => shade(*pal.modern.cladding_blue, 0.62),
    });
    p.boxy(0.0, 0.0, 0.0075, 0.0075, 0.0, 0.0215, paint, shade(paint, 1.1));
    if p.far() {
        return;
    }
    p.boxy(0.0, 0.0, 0.0225, 0.0058, 0.0105, 0.0056, paint, shade(paint, 1.1));
    p.shed(0.028, 0.0, 0.0, 0.0145, 0.0138, 0.012, Stuff::Sheet);
    if p.near() {
        p.wheel([0.0, 0.0245, 0.0], 0.0036, 0.0009, 0.2, paint);
        for x in [-0.008, 0.008] {
            p.wheel([x, 0.0133, 0.0036], 0.003, 0.0009, 0.4, shade(paint, 0.8));
        }
        p.boxy(0.0, 0.0, 0.0108, 0.0108, 0.0, 0.0034, *pal.modern.concrete, *pal.modern.concrete);
    }
}

/// A levelled pad of gravel with several wells in a row, their tanks or
/// vessels beside them and a steel hut for the switches.
pub(crate) fn pad(p: &mut Pen, kind: Well, phase: f32, soiled: Rgba) {
    let pal = p.pal;
    p.square(-0.02, 0.065, -0.028, 0.028, LIFT + LAYER, if kind == Well::Brine { *pal.ground.yard_cinders } else { soiled });
    let pale = p.tone(*pal.iron.oil_tank);
    for (i, z) in [-0.013f32, 0.011].into_iter().enumerate() {
        let was = p.enter(-0.008, z, 0.0);
        if kind == Well::Oil {
            nodding_pump(p, 1.0, (phase + 0.43 * i as f32).fract());
        } else {
            valve_tree(p, kind);
        }
        p.site = was;
    }
    if kind == Well::Oil {
        for z in [-0.0175, 0.0, 0.0175] {
            p.drum(0.055, z, 0.0, 0.0078, 0.0145, 0.0012, pale, shade(pale, 1.1));
        }
    } else {
        p.vessel(0.051, 0.0082, -0.001, 0.02, 0.0052, pale);
    }
    if p.near() {
        p.boxy(0.033, 0.0232, 0.0088, 0.0046, 0.0, 0.0092, *pal.modern.cladding_green, shade(*pal.modern.cladding_green, 1.1));
    }
    if p.near() {
        // posts and a rail round it
        let c = [(-0.0185, 0.0272), (0.0638, 0.0272), (0.0638, -0.0272), (-0.0185, -0.0272)];
        for i in 0..4 {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            p.beam([a.0, 0.0105, a.1], [b.0, 0.0105, b.1], 0.0005, *pal.iron.steelwork);
            for k in 0..4 {
                let t = k as f32 / 4.0;
                let (x, z) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                p.beam([x, -0.002, z], [x, 0.011, z], 0.0007, *pal.iron.steelwork);
            }
        }
    }
}

/// What stands in the middle of the field: oil's tanks, gas's vessels, a
/// block of sulphur setting, brine's ponds.
pub(crate) fn middle(p: &mut Pen, w: &Wells, n: usize) {
    let pal = p.pal;
    let year = w.at.fitted(40.0, 7);
    let size = 1 + n / 5;
    match w.kind {
        Well::Oil => {
            // wooden tubs, then riveted iron under red lead, then welded steel under pale paint
            let tubs = year < w.at.learnt.steel_frame;
            let (rad, h, rise, col) = if tubs {
                (0.0135, 0.018, 0.0024, *pal.timber.boards)
            } else if year < w.at.learnt.diesel_lorry {
                (0.015, 0.0175, 0.0036, lerp(*pal.walls.lighthouse_red, *pal.iron.steelwork, 0.3))
            } else {
                (0.0162, 0.018, 0.002, *pal.modern.cladding_white)
            };
            let col = p.tone(col);
            for i in 0..size.min(6) {
                let (x, z) = ((i % 3) as f32 * 0.0335 - 0.0335, if i < 3 { -0.0168 } else { 0.0168 });
                p.drum(x, z, 0.0, rad, h, rise, col, shade(col, 1.16));
                if p.near() {
                    // hoops on a tub, a stair on a tank
                    if tubs {
                        for y in [0.004, 0.0098] {
                            let base = p.r(x, y, z);
                            p.solid.frustum_turned(base, rad + 0.0005, rad + 0.0005, 0.0012, 12, 0.3 - p.site.yaw, 0.0, *pal.iron.winding_gear, None);
                        }
                    } else {
                        p.beam([x - rad * 0.8, 0.0, z + rad + 0.001], [x + rad * 0.5, h, z + rad * 0.9 + 0.001], 0.0012, shade(col, 0.7));
                    }
                }
            }
            if size < 4 {
                p.shed(0.0, 0.024, 0.0, 0.026, 0.0155, 0.0145, if tubs { Stuff::Boards } else { Stuff::Brick });
            }
        }
        Well::Gas => {
            let col = p.tone(*pal.iron.oil_tank);
            if year >= w.at.learnt.nitrogen_works {
                // gas kept under pressure is kept in balls
                for i in 0..size.min(3) {
                    let x = i as f32 * 0.031 - 0.0295;
                    let c = p.r(x, 0.0185, -0.012);
                    let (seg, rings) = p.by((6, 3), (8, 5), (12, 7));
                    p.solid.ball(c, 0.0128, 0.0128, seg, rings, col, 0.0);
                    if !p.far() {
                        for (dx, dz) in [(-0.009, 0.006), (0.009, 0.006), (0.0, -0.0105)] {
                            p.beam([x + dx, 0.0, dz - 0.012], [x + dx, 0.017, dz - 0.012], 0.0016, shade(col, 0.8));
                        }
                    }
                }
            } else {
                for i in 0..size.min(4) {
                    p.vessel(-0.006, 0.0085, -0.024 + i as f32 * 0.0125, 0.03, 0.0052, p.tone(*pal.iron.steelwork));
                }
            }
            p.shed(0.014, 0.031, 0.0, 0.036, 0.0185, STOREY, Stuff::Brick);
        }
        Well::Sulphur => {
            // a block as wide as what the year brought, run out layer on layer to set
            let k = (w.at.out / 60_000.0).cbrt().clamp(0.55, 1.5);
            let (l, d, h) = (0.044 * k, 0.029 * k, 0.017 * k);
            let col = p.tone(*pal.ground.sulphur);
            p.boxy(0.0, -0.008, l, d, 0.0, h * 0.55, shade(col, 0.95), shade(col, 0.98));
            p.boxy(-l * 0.09, -0.008, l * 0.82, d, h * 0.55, h * 0.45, col, shade(col, 1.08));
            if !p.far() {
                // the boards it is run out between
                for x in [-l * 0.5 - 0.0012, l * 0.5 + 0.0012] {
                    p.boxy(x, -0.008, 0.0024, d, 0.0, h * 0.7, *pal.timber.boards, *pal.timber.boards);
                }
            }
        }
        Well::Brine => {
            for i in 0..(2 * size).min(6) {
                let (x, z) = ((i % 2) as f32 * 0.044 - 0.044, (i / 2) as f32 * 0.029 - 0.043);
                let t = i as f32 / 6.0;
                p.pan(x, x + 0.041, z, z + 0.026, *pal.ground.yard_earth, lerp(*pal.ground.brine, *pal.ground.salt, 0.7 * t));
            }
        }
    }
}
