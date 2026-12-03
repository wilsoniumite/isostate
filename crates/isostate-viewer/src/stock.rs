//! The railway's rolling stock (Lexi 104: "The train should consist of one engine connected to a
//! small number of carts ... make it so a train puts these together with bendable connections ...
//! just make sure they're never too long (five?) and that the trains handle curves of the track
//! well ... I'd like one engine modelled similar to 1868 - CP No. 60 and UP No. 119 - American Type
//! (the big round long nose is a must) and give the passenger one some nice vintage colour and look,
//! like burgundy").
//!
//! Five models, each pointing along +x with its middle at the origin and the rail's top at y = 0:
//!
//! - the engine, an American type (a 4-4-0) of the 1860s as the two engines that met at Promontory
//!   in 1869 were: a long round boiler in a blue-grey iron jacket with its smokebox at the front, a
//!   balloon stack, a box headlamp, brass domes and bell, a cowcatcher, four small wheels in a bogie
//!   under the front and four great red driving wheels, and a cab;
//! - its tender, which carries its coal and water and is always behind it;
//! - a coal wagon, open, heaped with coal;
//! - a goods van (a box car), in one of the look's wagon colours, with a sliding door each side;
//! - a passenger carriage of the day, in burgundy lined in gold, with its row of windows, a raised
//!   clerestory along the roof and an open platform at each end.
//!
//! A train is an engine and its tender and one to four vehicles behind them (`consist`), made up as
//! trains of the time were: a passenger train of carriages, with a van for luggage at the front of
//! some; a goods train of coal wagons and vans, the coal together at the front; and a mixed train,
//! as branch lines ran, of a wagon or two with the carriages at the back. Each vehicle stands on the
//! track by its two axles or bogies (`pivots`), so on a curve it lies along the chord between them
//! as a real one does, and a coupling joins it to the next that bends as the two turn (`place`).

use bevy::math::{Quat, Vec3};

use crate::look::Look;
use crate::meshkit::{shade, Builder};

/// One vehicle of a train. A van carries the index of its colour in the look's `wagons`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Engine,
    Tender,
    Coal,
    Van(u8),
    Carriage,
}

impl Kind {
    /// What it is called, as the showcase names it (`showcase::fair::VEHICLES`, which a test holds
    /// to these).
    #[cfg(test)]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Engine => "An American-type engine (a 4-4-0)",
            Kind::Tender => "Its tender",
            Kind::Coal => "A coal wagon",
            Kind::Van(_) => "A goods van",
            Kind::Carriage => "A passenger carriage",
        }
    }
}

/// A vehicle's length about its middle and where it stands on the track, in cells along its own
/// +x: its front and back ends (both positive), and its front and rear pivots (the axle or bogie
/// each end rests on).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub front: f32,
    pub back: f32,
    pub pivots: (f32, f32),
}

/// How large the stock is drawn against the measures below, which are the models' own: the
/// railway's curves go as tight as a twentieth of a cell's radius (`rails::TIGHT`), and a train of
/// five at the models' own size would be nearly a third of a cell long.
pub const SCALE: f32 = 0.8;
/// The room between two vehicles, coupling to coupling, in cells.
pub const GAP: f32 = 0.0035 * SCALE;
/// How high a coupling is, over the rail.
pub const COUPLING_Y: f32 = 0.0055 * SCALE;
/// The most vehicles behind the engine and its tender.
pub const MOST_BEHIND: usize = 4;

/// A vehicle's length and pivots, as it is drawn (`SCALE`).
pub fn body(kind: Kind) -> Body {
    let b = model_body(kind);
    Body { front: b.front * SCALE, back: b.back * SCALE, pivots: (b.pivots.0 * SCALE, b.pivots.1 * SCALE) }
}

/// A vehicle's length and pivots in the model's own measures.
fn model_body(kind: Kind) -> Body {
    match kind {
        Kind::Engine => Body { front: 0.044, back: 0.031, pivots: (0.0215, -0.019) },
        Kind::Tender => Body { front: 0.018, back: 0.018, pivots: (0.011, -0.011) },
        Kind::Coal => Body { front: 0.013, back: 0.013, pivots: (0.0085, -0.0085) },
        Kind::Van(_) => Body { front: 0.015, back: 0.015, pivots: (0.0105, -0.0105) },
        Kind::Carriage => Body { front: 0.021, back: 0.021, pivots: (0.0145, -0.0145) },
    }
}

/// A train's vehicles, the engine first: its tender, then one to four more, made up by `seed` as
/// trains of the 1860s to the 1880s were (the module's head). `vans` is how many colours a van may
/// be painted in.
pub fn consist(seed: u32, vans: usize) -> Vec<Kind> {
    let roll = |n: u32| crate::world::hash2(seed as i32, n as i32, 71);
    let van = |n: u32| Kind::Van((roll(n) * vans.max(1) as f32) as u8 % vans.max(1) as u8);
    let mut out = vec![Kind::Engine, Kind::Tender];
    let kind = roll(0);
    if kind < 0.45 {
        // a passenger train: carriages, with a van for luggage behind the tender on some
        let luggage = roll(1) < 0.35;
        let carriages = 1 + (roll(2) * if luggage { 3.0 } else { 4.0 }) as usize;
        if luggage {
            out.push(van(3));
        }
        out.extend(std::iter::repeat_n(Kind::Carriage, carriages));
    } else if kind < 0.8 {
        // a goods train: two to four wagons, the coal together at the front
        let n = 2 + (roll(4) * 3.0) as usize;
        let coal = (roll(5) * (n + 1) as f32) as usize;
        out.extend(std::iter::repeat_n(Kind::Coal, coal));
        for i in coal..n {
            out.push(van(6 + i as u32));
        }
    } else {
        // a mixed train, as a branch line ran one: a wagon or two, then the carriages
        let wagons = 1 + (roll(7) * 2.0) as usize;
        let carriages = 1 + (roll(8) * (MOST_BEHIND - wagons) as f32) as usize;
        for i in 0..wagons {
            out.push(if roll(9 + i as u32) < 0.5 { Kind::Coal } else { van(11 + i as u32) });
        }
        out.extend(std::iter::repeat_n(Kind::Carriage, carriages));
    }
    out.truncate(2 + MOST_BEHIND);
    out
}

/// Where along the train each vehicle's pivots stand, as distances back from the engine's nose
/// (front, rear), and the train's whole length.
pub fn spans(consist: &[Kind]) -> (Vec<(f32, f32)>, f32) {
    let mut at = 0.0;
    let mut out = Vec::with_capacity(consist.len());
    for (i, &k) in consist.iter().enumerate() {
        let b = body(k);
        if i > 0 {
            at += GAP;
        }
        out.push((at + b.front - b.pivots.0, at + b.front - b.pivots.1));
        at += b.front + b.back;
    }
    (out, at)
}

/// A vehicle's turn from its own frame to the map's, pointing along `dir`: a yaw about the upright
/// and a pitch up or down the grade, never a roll.
pub fn facing(dir: Vec3) -> Quat {
    let d = dir.normalize_or(Vec3::X);
    Quat::from_rotation_y((-d.z).atan2(d.x)) * Quat::from_rotation_z(d.y.clamp(-1.0, 1.0).asin())
}

/// The vehicles of a train and the couplings between them, placed on the track: `back(d)` is the
/// point of the track `d` behind the engine's nose. Each vehicle stands with its front pivot and its
/// rear pivot on the track, along the chord between them; each coupling runs from the back of one
/// vehicle to the front of the next, as (from, its turn, its length).
pub fn place(consist: &[Kind], back: impl Fn(f32) -> Vec3) -> (Vec<(Vec3, Quat)>, Vec<(Vec3, Quat, f32)>) {
    let (spans, _) = spans(consist);
    let bodies: Vec<(Vec3, Quat)> = consist
        .iter()
        .zip(&spans)
        .map(|(&k, &(df, dr))| {
            let (pf, pr) = (back(df), back(dr));
            let q = facing(pf - pr);
            (pr - q * Vec3::new(body(k).pivots.1, 0.0, 0.0), q)
        })
        .collect();
    let couplings = (1..consist.len())
        .map(|i| {
            let (a, b) = (body(consist[i - 1]), body(consist[i]));
            let from = bodies[i - 1].0 + bodies[i - 1].1 * Vec3::new(-a.back, COUPLING_Y, 0.0);
            let to = bodies[i].0 + bodies[i].1 * Vec3::new(b.front, COUPLING_Y, 0.0);
            (from, facing(to - from), from.distance(to))
        })
        .collect();
    (bodies, couplings)
}

/// A vehicle's mesh, as it is drawn (`SCALE`).
pub fn mesh(kind: Kind, lk: &Look) -> Builder {
    let mut b = match kind {
        Kind::Engine => engine(lk),
        Kind::Tender => tender(lk),
        Kind::Coal => coal_wagon(lk),
        Kind::Van(c) => van(lk, c as usize),
        Kind::Carriage => carriage(lk),
    };
    for p in &mut b.pos {
        for v in p.iter_mut() {
            *v *= SCALE;
        }
    }
    b
}

/// A coupling: a short dark bar from the origin to (1, 0, 0), stretched to the room between two
/// vehicles.
pub fn coupling_mesh(lk: &Look) -> Builder {
    let mut b = Builder::default();
    b.beam(Vec3::ZERO, Vec3::X, 0.0018 * SCALE, *lk.vehicles.engine_black);
    b
}

/// A round prism with its axis across the track (along z): a wheel, `r` round and `thick` thick.
fn wheel(b: &mut Builder, at: Vec3, r: f32, thick: f32, seg: usize, col: isostate_gen::Rgba, hub: Option<isostate_gen::Rgba>) {
    let ring = |i: usize, z: f32| {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU;
        at + Vec3::new(a.cos() * r, a.sin() * r, z)
    };
    let (z0, z1) = (-thick * 0.5, thick * 0.5);
    for i in 0..seg {
        b.quad(ring(i, z0), ring(i + 1, z0), ring(i + 1, z1), ring(i, z1), shade(col, 0.8));
        b.tri(at + Vec3::new(0.0, 0.0, z1), ring(i, z1), ring(i + 1, z1), col);
        b.tri(at + Vec3::new(0.0, 0.0, z0), ring(i + 1, z0), ring(i, z0), col);
    }
    if let Some(h) = hub {
        for z in [z1 + 0.0002, z0 - 0.0002] {
            let c = at + Vec3::new(0.0, 0.0, z);
            let s = r * 0.32;
            let n = if z > 0.0 { 1.0 } else { -1.0 };
            let p = |x: f32, y: f32| c + Vec3::new(x, y, 0.0);
            if n > 0.0 {
                b.quad(p(-s, -s), p(s, -s), p(s, s), p(-s, s), h);
            } else {
                b.quad(p(-s, -s), p(-s, s), p(s, s), p(s, -s), h);
            }
        }
    }
}

/// A round prism along the track (along x), from `x0` to `x1`, its axis at (y, 0): a boiler, a
/// smokebox, a cylinder. `cap` closes the front end (x1).
#[allow(clippy::too_many_arguments)]
fn barrel(b: &mut Builder, x0: f32, x1: f32, y: f32, z: f32, r: f32, seg: usize, col: isostate_gen::Rgba, cap: Option<isostate_gen::Rgba>) {
    let ring = |i: usize, x: f32| {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
        Vec3::new(x, y + a.sin() * r, z + a.cos() * r)
    };
    for i in 0..seg {
        // lighter on top, as the sun has it
        let k = 0.8 + 0.2 * (((i as f32 + 0.5) / seg as f32 * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2).sin() * 0.5 + 0.5);
        b.quad(ring(i, x0), ring(i, x1), ring(i + 1, x1), ring(i + 1, x0), shade(col, k));
    }
    if let Some(c) = cap {
        let mid = Vec3::new(x1, y, z);
        for i in 0..seg {
            b.tri(mid, ring(i + 1, x1), ring(i, x1), c);
        }
    }
}

/// A flat panel on a vehicle's side, a hair proud of it and facing out: `z` is the side (its sign
/// says which), the panel from `x0` to `x1` and `y0` to `y1`.
#[allow(clippy::too_many_arguments)]
fn panel(b: &mut Builder, z: f32, x0: f32, x1: f32, y0: f32, y1: f32, col: isostate_gen::Rgba) {
    let n = z.signum();
    let p = |x: f32, y: f32| Vec3::new(x, y, z + n * 0.0001);
    if n > 0.0 {
        b.quad(p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1), col);
    } else {
        b.quad(p(x1, y0), p(x0, y0), p(x0, y1), p(x1, y1), col);
    }
}

/// A bogie or a truck: its frame and four wheels, two axles `apart` either side of `x`.
fn truck(b: &mut Builder, x: f32, apart: f32, r: f32, half_gauge: f32, lk: &Look) {
    let dark = *lk.vehicles.engine_black;
    b.block(Vec3::new(x, r * 0.7, 0.0), apart * 2.0 + r * 1.6, half_gauge * 2.0 - 0.001, r * 0.8, 0.0, dark, Some(dark), 0.0);
    for dx in [-apart, apart] {
        for z in [half_gauge, -half_gauge] {
            wheel(b, Vec3::new(x + dx, r, z), r, 0.0016, 8, shade(dark, 1.25), None);
        }
    }
}

fn engine(lk: &Look) -> Builder {
    let mut b = Builder::default();
    let v = &lk.vehicles;
    let (jacket, black, brass, red, cab) = (*v.engine_jacket, *v.engine_black, *v.engine_brass, *v.engine_red, *v.engine);
    // the frame and the running boards along it
    b.block(Vec3::new(0.0, 0.0085, 0.0), 0.062, 0.017, 0.0018, 0.0, black, Some(shade(black, 1.2)), 0.0);
    // the four great driving wheels, red with dark hubs, and the rods that drive them
    for x in [-0.021, -0.005] {
        for z in [0.0072, -0.0072] {
            wheel(&mut b, Vec3::new(x, 0.0074, z), 0.0074, 0.0022, 10, red, Some(black));
        }
    }
    for z in [0.0088, -0.0088] {
        b.beam(Vec3::new(-0.021, 0.0062, z), Vec3::new(-0.005, 0.0062, z), 0.0011, shade(jacket, 1.3));
        b.beam(Vec3::new(-0.005, 0.0074, z), Vec3::new(0.017, 0.0098, z), 0.0011, shade(jacket, 1.3));
    }
    // the leading bogie's four small wheels, under the smokebox
    for x in [0.017, 0.026] {
        for z in [0.0065, -0.0065] {
            wheel(&mut b, Vec3::new(x, 0.0042, z), 0.0042, 0.0018, 8, red, None);
        }
    }
    // a cylinder each side, ahead of the drivers
    for z in [0.0083, -0.0083] {
        barrel(&mut b, 0.017, 0.026, 0.0098, z, 0.003, 8, jacket, Some(black));
    }
    // the long round boiler in its iron jacket, with brass bands, and the smokebox at the front
    barrel(&mut b, -0.016, 0.0225, 0.0185, 0.0, 0.0068, 12, jacket, None);
    for x in [-0.004, 0.009] {
        barrel(&mut b, x, x + 0.0009, 0.0185, 0.0, 0.0070, 12, brass, None);
    }
    barrel(&mut b, 0.0225, 0.0335, 0.0185, 0.0, 0.0074, 12, black, Some(shade(black, 1.15)));
    // the smokebox door's ring
    barrel(&mut b, 0.0335, 0.0342, 0.0185, 0.0, 0.0045, 12, shade(black, 1.4), Some(shade(black, 1.2)));
    // the balloon stack, as a wood-burner's was: a slim neck, the balloon flaring wide over it, and
    // its cap drawn in again over the spark screen
    b.frustum(Vec3::new(0.028, 0.0245, 0.0), 0.0019, 0.0021, 0.0055, 8, black, None);
    b.frustum(Vec3::new(0.028, 0.03, 0.0), 0.0021, 0.0078, 0.0068, 10, black, None);
    b.frustum(Vec3::new(0.028, 0.0368, 0.0), 0.0078, 0.0056, 0.0022, 10, shade(black, 1.25), Some(shade(black, 0.6)));
    // the box headlamp on the smokebox, its lens to the front
    b.block(Vec3::new(0.0325, 0.0252, 0.0), 0.0062, 0.0058, 0.0062, 0.0, black, Some(brass), 0.0);
    b.block(Vec3::new(0.0325, 0.0314, 0.0), 0.0042, 0.0042, 0.0012, 0.0, brass, Some(brass), 0.0);
    b.quad(Vec3::new(0.0357, 0.0262, -0.0019), Vec3::new(0.0357, 0.0262, 0.0019), Vec3::new(0.0357, 0.0302, 0.0019), Vec3::new(0.0357, 0.0302, -0.0019), *v.window_lit);
    // the brass steam dome and sand dome, and the bell between the dome and the stack
    b.frustum(Vec3::new(0.006, 0.0238, 0.0), 0.0038, 0.0033, 0.0058, 8, brass, None);
    b.ball(Vec3::new(0.006, 0.0296, 0.0), 0.0033, 0.0022, 8, 3, brass, 0.0);
    b.frustum(Vec3::new(-0.009, 0.0238, 0.0), 0.0031, 0.0027, 0.0042, 8, brass, None);
    b.ball(Vec3::new(-0.009, 0.028, 0.0), 0.0027, 0.0018, 8, 3, brass, 0.0);
    b.beam(Vec3::new(0.0165, 0.0248, 0.0), Vec3::new(0.0165, 0.0272, 0.0), 0.0008, black);
    b.ball(Vec3::new(0.0165, 0.0278, 0.0), 0.0019, 0.0021, 6, 3, brass, 0.0);
    // the cab, with its windows and a roof that overhangs
    b.block(Vec3::new(-0.0235, 0.0103, 0.0), 0.015, 0.019, 0.0225, 0.0, cab, None, 0.0);
    for z in [0.0095f32, -0.0095] {
        panel(&mut b, z, -0.0285, -0.0185, 0.022, 0.0295, *v.window);
        // and a brass line along the cab's side
        panel(&mut b, z, -0.031, -0.016, 0.0195, 0.0203, brass);
    }
    b.block(Vec3::new(-0.0235, 0.0328, 0.0), 0.018, 0.0225, 0.0016, 0.0, black, Some(shade(black, 1.3)), 0.0);
    // the buffer beam and the cowcatcher, its point to the front
    b.block(Vec3::new(0.0345, 0.003, 0.0), 0.0022, 0.0175, 0.0052, 0.0, red, Some(red), 0.0);
    let (tl, tr, bl, br, tip) = (Vec3::new(0.0356, 0.0072, -0.0087), Vec3::new(0.0356, 0.0072, 0.0087), Vec3::new(0.0356, 0.0003, -0.0087), Vec3::new(0.0356, 0.0003, 0.0087), Vec3::new(0.044, 0.0004, 0.0));
    b.tri(tl, tr, tip, shade(red, 1.08));
    b.tri(tl, tip, bl, shade(red, 0.86));
    b.tri(tr, br, tip, shade(red, 0.92));
    // steam and smoke from the stack
    b.ball(Vec3::new(0.025, 0.044, 0.0), 0.0075, 0.006, 6, 3, *lk.smoke.steam, 0.3);
    b.ball(Vec3::new(0.012, 0.050, 0.003), 0.006, 0.005, 6, 3, *lk.smoke.puff, 1.1);
    b
}

fn tender(lk: &Look) -> Builder {
    let mut b = Builder::default();
    let v = &lk.vehicles;
    let (black, brass, body) = (*v.engine_black, *v.engine_brass, *v.engine);
    truck(&mut b, 0.011, 0.0034, 0.0038, 0.0068, lk);
    truck(&mut b, -0.011, 0.0034, 0.0038, 0.0068, lk);
    b.block(Vec3::new(0.0, 0.0072, 0.0), 0.035, 0.0175, 0.0018, 0.0, black, Some(black), 0.0);
    // the tank, with a brass line along it, and the coal heaped in the front of it
    b.block(Vec3::new(0.0, 0.009, 0.0), 0.034, 0.019, 0.0115, 0.0, body, Some(shade(body, 0.9)), 0.0);
    for z in [0.0095f32, -0.0095] {
        panel(&mut b, z, -0.016, 0.016, 0.0178, 0.0186, brass);
    }
    b.ball(Vec3::new(0.007, 0.0205, 0.0), 0.0095, 0.0042, 7, 3, *v.coal, 0.7);
    b.block(Vec3::new(-0.01, 0.0205, 0.0), 0.0042, 0.0042, 0.0012, 0.0, black, Some(shade(black, 1.3)), 0.0);
    b
}

fn coal_wagon(lk: &Look) -> Builder {
    let mut b = Builder::default();
    let v = &lk.vehicles;
    let (black, wood, coal) = (*v.engine_black, *v.coal_wagon, *v.coal);
    truck(&mut b, 0.0085, 0.0028, 0.0034, 0.0066, lk);
    truck(&mut b, -0.0085, 0.0028, 0.0034, 0.0066, lk);
    b.block(Vec3::new(0.0, 0.0064, 0.0), 0.026, 0.0165, 0.0016, 0.0, black, Some(black), 0.0);
    // the open box, filled to its brim, and the coal heaped over it
    b.block(Vec3::new(0.0, 0.008, 0.0), 0.025, 0.0175, 0.0082, 0.0, wood, Some(coal), 0.0);
    for x in [-0.0085, 0.0, 0.0085] {
        b.block(Vec3::new(x, 0.008, 0.0), 0.0009, 0.0181, 0.0084, 0.0, shade(wood, 0.7), None, 0.0);
    }
    b.ball(Vec3::new(0.0, 0.0162, 0.0), 0.011, 0.0034, 8, 3, coal, 2.1);
    b
}

fn van(lk: &Look, colour: usize) -> Builder {
    let mut b = Builder::default();
    let v = &lk.vehicles;
    let black = *v.engine_black;
    let body = v.wagons.get(colour).map_or(*v.engine_red, |c| **c);
    truck(&mut b, 0.0105, 0.003, 0.0034, 0.0066, lk);
    truck(&mut b, -0.0105, 0.003, 0.0034, 0.0066, lk);
    b.block(Vec3::new(0.0, 0.0064, 0.0), 0.03, 0.0165, 0.0016, 0.0, black, Some(black), 0.0);
    // the van, its roof, and a sliding door on each side, darker
    b.block(Vec3::new(0.0, 0.008, 0.0), 0.029, 0.0178, 0.0128, 0.0, body, None, 0.0);
    b.gable(Vec3::new(0.0, 0.008, 0.0), 0.029, 0.0178, 0.0128, 0.0022, 0.0, 0.0008, *v.van_roof, body);
    for z in [0.0089f32, -0.0089] {
        panel(&mut b, z, -0.0045, 0.0045, 0.0085, 0.0198, shade(body, 0.72));
    }
    b
}

fn carriage(lk: &Look) -> Builder {
    let mut b = Builder::default();
    let v = &lk.vehicles;
    let (black, body, gold, roof, glass) = (*v.engine_black, *v.carriage, *v.carriage_lining, *v.carriage_roof, *v.window);
    truck(&mut b, 0.0145, 0.0035, 0.0034, 0.0066, lk);
    truck(&mut b, -0.0145, 0.0035, 0.0034, 0.0066, lk);
    b.block(Vec3::new(0.0, 0.0064, 0.0), 0.042, 0.0165, 0.0016, 0.0, black, Some(black), 0.0);
    // the body, in burgundy
    b.block(Vec3::new(0.0, 0.008, 0.0), 0.036, 0.0182, 0.0128, 0.0, body, None, 0.0);
    // a row of windows down each side between two gold lines
    for z in [0.0091f32, -0.0091] {
        for (y0, y1) in [(0.0121, 0.0128), (0.0185, 0.0191)] {
            panel(&mut b, z, -0.0178, 0.0178, y0, y1, gold);
        }
        for i in 0..9 {
            let x = -0.0152 + i as f32 * 0.0038;
            panel(&mut b, z, x - 0.0012, x + 0.0012, 0.0134, 0.0179, glass);
        }
    }
    // the roof, and the raised clerestory along it with its little lights
    b.block(Vec3::new(0.0, 0.0208, 0.0), 0.0375, 0.0196, 0.0014, 0.0, roof, Some(shade(roof, 1.1)), 0.0);
    b.block(Vec3::new(0.0, 0.0222, 0.0), 0.029, 0.0092, 0.0026, 0.0, shade(body, 0.85), None, 0.0);
    for z in [0.0046f32, -0.0046] {
        panel(&mut b, z, -0.0135, 0.0135, 0.0228, 0.0241, shade(glass, 1.3));
    }
    b.block(Vec3::new(0.0, 0.0248, 0.0), 0.0305, 0.0112, 0.0009, 0.0, roof, Some(shade(roof, 1.15)), 0.0);
    // an open platform at each end, with its rails
    for s in [1.0f32, -1.0] {
        b.block(Vec3::new(s * 0.0195, 0.0075, 0.0), 0.003, 0.016, 0.001, 0.0, black, Some(shade(black, 1.2)), 0.0);
        for z in [0.0068, -0.0068] {
            b.beam(Vec3::new(s * 0.0205, 0.0085, z), Vec3::new(s * 0.0205, 0.0138, z), 0.0007, gold);
        }
        b.beam(Vec3::new(s * 0.0205, 0.0138, 0.0068), Vec3::new(s * 0.0205, 0.0138, -0.0068), 0.0007, gold);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_train_is_an_engine_its_tender_and_one_to_four_more_made_up_as_trains_were() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..4000 {
            let c = consist(seed, 3);
            assert_eq!(&c[..2], &[Kind::Engine, Kind::Tender], "{seed}");
            let behind = &c[2..];
            assert!((1..=MOST_BEHIND).contains(&behind.len()), "{seed}: {c:?}");
            // carriages are never ahead of a wagon, but for a van for luggage first
            let first_carriage = behind.iter().position(|&k| k == Kind::Carriage).unwrap_or(behind.len());
            assert!(behind[first_carriage..].iter().all(|&k| k == Kind::Carriage), "{seed}: {c:?}");
            // in a goods train the coal is together at the front
            if first_carriage == behind.len() {
                let first_van = behind.iter().position(|k| matches!(k, Kind::Van(_))).unwrap_or(behind.len());
                assert!(behind[first_van..].iter().all(|k| matches!(k, Kind::Van(_))), "{seed}: {c:?}");
            }
            seen.insert(behind.iter().map(|k| match k {
                Kind::Coal => 'c',
                Kind::Van(_) => 'g',
                Kind::Carriage => 'p',
                _ => '?',
            }).collect::<String>());
        }
        // Lexi's three: engine - coal - goods - goods, engine - passenger, and engine - coal - passenger x3
        for want in ["cgg", "p", "cppp"] {
            assert!(seen.contains(want), "{want} is never made; made: {seen:?}");
        }
    }

    #[test]
    fn the_round_shapes_face_outward() {
        // (a face turned inward is culled from outside, and what it hides is seen through: the
        // boiler was, at first.) Every face of a barrel looks away from its axis, its cap forward;
        // every face of a wheel away from its middle.
        let grey = [0.5, 0.5, 0.5, 1.0];
        let faces = |b: &Builder| -> Vec<(Vec3, Vec3)> {
            b.idx
                .chunks(3)
                .map(|t| {
                    let [a, c, d] = [t[0], t[1], t[2]].map(|i| Vec3::from_array(b.pos[i as usize]));
                    ((c - a).cross(d - a), (a + c + d) / 3.0)
                })
                .collect()
        };
        let mut b = Builder::default();
        barrel(&mut b, -0.01, 0.02, 0.02, 0.0, 0.007, 12, grey, Some(grey));
        for (n, mid) in faces(&b) {
            let out = if (mid.x - 0.02).abs() < 1e-6 { Vec3::X } else { Vec3::new(0.0, mid.y - 0.02, mid.z) };
            assert!(n.dot(out) > 0.0, "a barrel's face at {mid:?} looks in");
        }
        let mut b = Builder::default();
        wheel(&mut b, Vec3::new(0.0, 0.007, 0.006), 0.007, 0.002, 10, grey, Some(grey));
        for (n, mid) in faces(&b) {
            assert!(n.dot(mid - Vec3::new(0.0, 0.007, 0.006)) > 0.0, "a wheel's face at {mid:?} looks in");
        }
    }

    #[test]
    fn on_a_curve_every_vehicle_stands_on_the_track_by_its_pivots_and_the_couplings_bend() {
        // a curve as tight as the lie of the land bends a line (`rails::EASY`), the nose at its far end
        let r = 0.07;
        let back = |d: f32| {
            let a = 1.2 - d / r;
            Vec3::new(a.cos() * r, 0.0, a.sin() * r)
        };
        let c = vec![Kind::Engine, Kind::Tender, Kind::Coal, Kind::Van(1), Kind::Carriage, Kind::Carriage];
        let (bodies, couplings) = place(&c, back);
        let (spans, length) = spans(&c);
        assert!(length < 0.25, "the train is {length} long");
        for ((k, (at, q)), (df, dr)) in c.iter().zip(&bodies).zip(&spans) {
            let b = body(*k);
            // each pivot on the track: within a hair of the point it stands on
            for (x, d) in [(b.pivots.0, *df), (b.pivots.1, *dr)] {
                let p = *at + *q * Vec3::new(x, 0.0, 0.0);
                assert!(p.distance(back(d)) < 0.0005, "{k:?}: a pivot {:.5} off the track", p.distance(back(d)));
            }
            // upright: no roll and no pitch on level track
            assert!((*q * Vec3::Y - Vec3::Y).length() < 1e-4, "{k:?} leans");
        }
        // the couplings are short, and each runs back from one vehicle to the next, swinging from
        // either no more than 20 degrees past the turn between the two (an engine's long back swings
        // out on a curve)
        for (i, (_, q, len)) in couplings.iter().enumerate() {
            assert!(*len > GAP * 0.6 && *len < GAP * 2.0, "coupling {i} is {len} long");
            let (h0, h1, back) = (bodies[i].1 * Vec3::X, bodies[i + 1].1 * Vec3::X, -(*q * Vec3::X));
            let between = h0.angle_between(h1).to_degrees();
            for h in [h0, h1] {
                let off = back.angle_between(h).to_degrees();
                assert!(off <= between + 20.0, "coupling {i} swings {off:.0} degrees from a vehicle, the two turning {between:.0} from each other");
            }
        }
        // and no two vehicles overlap
        for i in 1..c.len() {
            let gap = couplings[i - 1].2;
            assert!(gap > 0.0, "{:?} and {:?} overlap", c[i - 1], c[i]);
        }
    }
}
