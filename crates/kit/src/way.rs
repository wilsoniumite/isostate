//! What a way needs along it: bridges, tunnel mouths, locks, stations, quays, lamps.
//!
//! A bridge, a quay and a lock lie along x with their middle at nought; the top of a
//! bridge's deck is as high as the piece says. A tunnel mouth looks to the front.

use crate::blocks::*;
use crate::{Ink, WayPart};
use glam::{Vec3, vec3};
use std::f32::consts::PI;

/// Coal drops: how wide a bay is, how high its rails lie, how deep it is, and how long the slope up to them.
const DROPS: [f32; 4] = [4.4, 4.2, 5.2, 16.0];

/// Two carts can pass on a bridge.
const DECK: f32 = 6.0;

pub(crate) fn size(p: &WayPart) -> [f32; 3] {
    match p {
        WayPart::StoneArch { long, high, .. } | WayPart::TimberBridge { long, high } | WayPart::IronBridge { long, high } | WayPart::Truss { long, high } | WayPart::ConcreteBridge { long, high } | WayPart::Cable { long, high, .. } => [dm(*long, 20.0), DECK, dm(*high, 5.0)],
        WayPart::Pier { high, .. } => [3.0, DECK, dm(*high, 8.0)],
        WayPart::TunnelMouth { rail, .. } => if *rail { [11.0, 5.0, 8.5] } else { [12.0, 5.0, 7.0] },
        WayPart::Lock { high } => [30.0, 9.0, dm(*high, 3.0)],
        WayPart::LockCottage => [7.0, 5.5, 2.8],
        WayPart::WindingHouse => [12.0, 8.0, 7.0],
        WayPart::EngineShed => [11.0, 5.0, 4.5],
        WayPart::Station { size, decade } => {
            let long = [12.0, 24.0, 48.0, 90.0, 110.0][usize::from(*size).min(4)];
            [long, if *size >= 3 { 26.0 } else { 9.0 }, if *decade < 195 { 4.0 } else { 5.0 }]
        }
        WayPart::SignalBox => [4.5, 3.5, 5.5],
        WayPart::Signal { .. } => [0.6, 0.6, 6.5],
        WayPart::BufferStop => [2.6, 1.6, 1.4],
        WayPart::Crossing { .. } => [9.0, 5.0, 1.3],
        WayPart::Quay { long } => [dm(*long, 30.0), 6.0, 2.0],
        WayPart::Lighthouse => [7.0, 7.0, 26.0],
        WayPart::HarbourCrane { decade } => match decade {
            0..185 => [3.0, 3.0, 7.0],
            185..197 => [6.0, 6.0, 18.0],
            _ => [16.0, 26.0, 48.0],
        },
        WayPart::Pylon { .. } => [7.0, 7.0, 38.0],
        WayPart::Substation => [24.0, 18.0, 6.0],
        WayPart::Lamp { .. } => [0.5, 0.5, 4.5],
        WayPart::TollHouse => [5.5, 5.5, 2.8],
        WayPart::PetrolStation { .. } => [18.0, 14.0, 5.0],
        WayPart::MarketStall | WayPart::StallPacked => [2.6, 2.0, 2.4],
        WayPart::CoalDrops { bays, .. } => [f32::from((*bays).max(1)) * DROPS[0] + DROPS[3], DROPS[2], DROPS[1]],
        WayPart::Overhead { reach, .. } => [2.0 * dm(*reach, 3.0), crate::OVERHEAD_M, 8.0],
        WayPart::RoadSign { wide } => [dm(*wide, 3.0), 0.4, 3.6],
        WayPart::SignGantry { wide } => [dm(*wide, 14.0), 0.8, 7.5],
        // As long as nothing, so that it stays at the stern of the ship it comes after.
        WayPart::Wake { .. } => [1.0, 0.1, 0.1],
    }
}

pub(crate) fn make(b: &mut Blocks, p: &WayPart, turn: u8) {
    let [w, d, t] = size(p);
    let o = Vec3::ZERO;
    match p {
        WayPart::StoneArch { ink, .. } => arches(b, w, d, t, *ink),
        WayPart::ConcreteBridge { .. } | WayPart::Cable { .. } => {
            deck(b, w, d, t, 0.9, Ink::Concrete, Ink::Concrete);
            legs(b, w, d, t - 0.9, 22.0, 1.2, Ink::Concrete);
        }
        WayPart::TimberBridge { .. } => {
            deck(b, w, d, t, 0.4, Ink::Timber, Ink::Timber);
            let bents = (w / 5.0).ceil().max(1.0) as usize;
            for i in 0..=bents {
                let x = w * (i as f32 / bents as f32 - 0.5) * 0.96;
                for z in [-0.4, 0.4] {
                    b.bar(vec3(x, 0.0, z * d * 1.15), vec3(x, t - 0.4, z * d), BEAM * 1.3, Ink::DarkTimber);
                }
                if !b.far() && t > 2.0 {
                    b.bar(vec3(x, 0.4, -0.4 * d), vec3(x, t - 0.6, 0.4 * d), BEAM, Ink::DarkTimber);
                }
            }
        }
        WayPart::IronBridge { .. } => {
            // A single bow under the deck.
            deck(b, w, d, t, 0.45, Ink::Iron, Ink::Gravel);
            let parts = if b.far() { 4 } else { 10 };
            let at = |i: usize, z: f32| {
                let u = i as f32 / parts as f32;
                vec3(w * (u - 0.5), (t - 0.6) * (u * PI).sin(), z)
            };
            for z in [-d * 0.42, d * 0.42] {
                for i in 0..parts {
                    b.bar(at(i, z), at(i + 1, z), 0.4, Ink::Iron);
                    if !b.far() && i > 0 {
                        let foot = at(i, z);
                        b.bar(foot, vec3(foot.x, t - 0.4, z), BAR * 1.5, Ink::Iron);
                    }
                }
            }
            for x in [-0.5, 0.5] {
                b.stand(vec3(x * w, 0.0, 0.0), 1.6, d, t, Ink::GreyStone);
            }
        }
        WayPart::Truss { .. } => {
            deck(b, w, d, t, 0.5, Ink::Iron, Ink::Gravel);
            let (up, bays) = (5.5, ((w / 6.0).round().max(2.0)) as usize);
            for z in [-d * 0.5, d * 0.5] {
                let at = |i: usize, y: f32| vec3(w * (i as f32 / bays as f32 - 0.5), t + y, z);
                b.bar(at(1, up), at(bays - 1, up), 0.4, Ink::Iron);
                for i in 0..bays {
                    let (y0, y1) = (if i % 2 == 0 { 0.0 } else { up }, if i % 2 == 0 { up } else { 0.0 });
                    let last = i + 1 == bays && y1 > 0.0;
                    b.bar(at(i, y0), at(i + 1, if last { 0.0 } else { y1 }), 0.3, Ink::Iron);
                    if !b.far() && i > 0 {
                        b.bar(at(i, 0.0), at(i, up), BEAM, Ink::Iron);
                    }
                }
            }
            legs(b, w, d, t - 0.5, 40.0, 2.2, Ink::GreyStone);
        }
        WayPart::Pier { ink, .. } => {
            b.block(
                [vec3(-w / 2.0, 0.0, d / 2.0), vec3(w / 2.0, 0.0, d / 2.0), vec3(w / 2.0, 0.0, -d / 2.0), vec3(-w / 2.0, 0.0, -d / 2.0)],
                [vec3(-w * 0.35, t, d * 0.42), vec3(w * 0.35, t, d * 0.42), vec3(w * 0.35, t, -d * 0.42), vec3(-w * 0.35, t, -d * 0.42)],
                *ink,
                false,
            );
        }
        WayPart::TunnelMouth { ink, .. } => {
            // A face of stone with a dark arch, and wings that hold the earth on both sides.
            let (lo, hi) = (vec3(-w / 2.0, 0.0, -0.6), vec3(w / 2.0, t, d - 0.6));
            b.cube(lo, hi, *ink);
            b.stand(vec3(0.0, t, -0.4), w + 0.4, 1.0, 0.5, Ink::PaleStone);
            let r = w * 0.32;
            let spring = t * 0.72 - r * 0.7;
            let sides = if b.far() { 4 } else { 8 };
            let mut arch = vec![vec3(r, 0.0, -0.66), vec3(-r, 0.0, -0.66)];
            for i in 0..=sides {
                let a = PI - i as f32 / sides as f32 * PI;
                arch.push(vec3(a.cos() * r, spring + a.sin() * r * 0.7, -0.66));
            }
            b.face(&arch, Ink::Coal);
            for x in [-1.0, 1.0] {
                b.plate(
                    if x > 0.0 {
                        [vec3(w * 0.5, 0.0, -0.6), vec3(w * 0.72, 0.0, -d), vec3(w * 0.72, t * 0.35, -d), vec3(w * 0.5, t, -0.6)]
                    } else {
                        [vec3(-w * 0.72, 0.0, -d), vec3(-w * 0.5, 0.0, -0.6), vec3(-w * 0.5, t, -0.6), vec3(-w * 0.72, t * 0.35, -d)]
                    },
                    0.5,
                    Ink::GreyStone,
                );
            }
        }
        WayPart::Lock { .. } => {
            for z in [-0.42, 0.42] {
                b.stand(vec3(0.0, 0.0, z * d), w, d * 0.16, t + 0.6, Ink::PaleStone);
            }
            // Full above the upper gate and half full in the chamber.
            let water = |b: &mut Blocks, x0: f32, x1: f32, y: f32| {
                let z = d * 0.34;
                b.face(&[vec3(x0, y, z), vec3(x1, y, z), vec3(x1, y, -z), vec3(x0, y, -z)], Ink::Water);
            };
            water(b, -w * 0.5, w * 0.3, t * 0.5);
            water(b, w * 0.3, w * 0.5, t);
            for x in [-0.38, 0.3] {
                b.stand(vec3(x * w, 0.0, 0.0), 0.35, d * 0.68, t + 0.4, Ink::DarkTimber);
                if !b.far() {
                    for z in [-1.0, 1.0] {
                        b.bar(vec3(x * w, t + 1.0, z * d * 0.2), vec3(x * w + 1.4, t + 1.0, z * d * 0.85), 0.3, Ink::Limewash);
                    }
                }
            }
        }
        WayPart::LockCottage | WayPart::TollHouse => {
            let wall = if *p == WayPart::LockCottage { Ink::Limewash } else { Ink::GreyStone };
            cottage(b, w, d, t, wall, if *p == WayPart::LockCottage { RoofForm::Gable } else { RoofForm::Hip }, turn);
        }
        WayPart::Station { size, decade } => station(b, [w, d, t], *size, *decade),
        WayPart::SignalBox => {
            b.stand(o, w * 0.9, d * 0.9, t * 0.5, Ink::RedBrick);
            let (lo, hi) = (vec3(-w / 2.0, t * 0.5, -d / 2.0), vec3(w / 2.0, t * 0.85, d / 2.0));
            b.cube(lo, hi, Ink::Limewash);
            for wall in walls(lo, hi) {
                b.pane(wall, wall.wide * 0.06, 0.6, [wall.wide * 0.88, t * 0.35 - 0.8], Ink::Glass);
            }
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::Hip, rise: t * 0.2, over: 0.4, ends: 0.4, along_x: true, ink: Ink::Slate, gable: Ink::Limewash });
        }
        WayPart::WindingHouse | WayPart::EngineShed => {
            let (lo, hi) = (vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t * 0.7, d / 2.0));
            b.walls(lo, hi, Ink::DarkBrick);
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::Gable, rise: t * 0.3, over: 0.2, ends: 0.2, along_x: true, ink: Ink::Slate, gable: Ink::DarkBrick });
            b.door(walls(lo, hi)[1], d * 0.5, [d * 0.5, t * 0.6], Ink::Coal);
        }
        WayPart::Signal { .. } => {
            b.drum(o, 0.35, 0.25, t, 6, Ink::Limewash, Some(Ink::Iron));
            let up = if turn % 2 == 0 { 0.0 } else { 0.7 };
            b.bar(vec3(0.0, t * 0.92, -0.2), vec3(1.6, t * 0.92 + up, -0.2), 0.28, Ink::Paint2);
        }
        WayPart::BufferStop => {
            for x in [-0.35, 0.35] {
                b.bar(vec3(x * w, 0.0, d * 0.5), vec3(x * w, t * 0.85, -d * 0.3), BEAM, Ink::DarkTimber);
                b.bar(vec3(x * w, 0.0, -d * 0.3), vec3(x * w, t, -d * 0.3), BEAM, Ink::DarkTimber);
            }
            b.cube(vec3(-w / 2.0, t * 0.65, -d * 0.5), vec3(w / 2.0, t, -d * 0.3), Ink::Paint2);
        }
        WayPart::Crossing { .. } => {
            // Gates that shut the road.
            for (x, turned) in [(-0.5, 0.0), (0.5, PI)] {
                b.put(vec3(x * w, 0.0, x * d), turned, |b| {
                    b.stand(o, 0.3, 0.3, t * 1.2, Ink::Limewash);
                    for y in [0.3, 0.65, 1.0] {
                        b.bar(vec3(0.0, t * y, 0.0), vec3(w * 0.85, t * y, 0.0), BAR, Ink::Limewash);
                    }
                    b.stand(vec3(w * 0.45, t * 0.45, -0.1), 0.8, 0.08, 0.8, Ink::Paint2);
                });
            }
        }
        WayPart::Quay { .. } => {
            b.cube(vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t, d / 2.0), Ink::GreyStone);
            b.cube(vec3(-w / 2.0, t, -d / 2.0), vec3(w / 2.0, t + 0.25, -d / 2.0 + 0.7), Ink::PaleStone);
            if !b.far() {
                for i in 0..(w / 8.0) as usize {
                    b.drum(vec3(-w / 2.0 + 4.0 + 8.0 * i as f32, t + 0.25, -d / 2.0 + 0.4), 0.4, 0.5, 0.6, 6, Ink::Iron, Some(Ink::Iron));
                }
            }
        }
        WayPart::Lighthouse => {
            let sides = b.sides(10);
            for i in 0..4 {
                let (u0, u1) = (i as f32 / 4.0, (i + 1) as f32 / 4.0);
                b.drum(Vec3::Y * t * 0.82 * u0, w * (1.0 - 0.45 * u0), w * (1.0 - 0.45 * u1), t * 0.205, sides, if i % 2 == 0 { Ink::Limewash } else { Ink::Paint2 }, None);
            }
            b.drum(Vec3::Y * t * 0.82, w * 0.75, w * 0.75, 0.4, sides, Ink::Iron, Some(Ink::Iron));
            b.drum(Vec3::Y * t * 0.835, w * 0.4, w * 0.4, t * 0.1, sides, Ink::LitGlass, None);
            b.drum(Vec3::Y * t * 0.935, w * 0.5, 0.0, t * 0.065, sides, Ink::Paint2, None);
        }
        WayPart::HarbourCrane { decade } => {
            if *decade < 185 {
                b.bar(o, Vec3::Y * t * 0.7, 0.45, Ink::DarkTimber);
                b.bar(Vec3::Y * 1.0, vec3(0.0, t, -d * 1.5), 0.35, Ink::DarkTimber);
                b.bar(vec3(0.0, t, -d * 1.5), vec3(0.0, 1.0, -d * 1.5), BAR, Ink::Iron);
            } else if *decade < 197 {
                b.lattice(o, w, w * 0.6, t * 0.4, Ink::Iron);
                b.stand(Vec3::Y * t * 0.4, w * 0.6, d * 0.6, t * 0.18, Ink::Paint2);
                b.bar(vec3(0.0, t * 0.5, -1.0), vec3(0.0, t, -d * 1.7), 0.6, Ink::Iron);
                b.bar(vec3(0.0, t, -d * 1.7), vec3(0.0, t * 0.2, -d * 1.7), BAR, Ink::Iron);
            } else {
                // Four legs astride the rails, and an arm that reaches over the ship.
                for x in [-0.5, 0.5] {
                    for z in [-0.3, 0.3] {
                        b.bar(vec3(x * w, 0.0, z * d), vec3(x * w, t * 0.62, z * d), 1.3, Ink::Paint2);
                    }
                    b.bar(vec3(x * w, t * 0.35, -0.3 * d), vec3(x * w, t * 0.35, 0.3 * d), 1.1, Ink::Paint2);
                }
                for x in [-0.2, 0.2] {
                    b.bar(vec3(x * w, t * 0.64, d * 0.6), vec3(x * w, t * 0.64, -d * 1.6), 1.4, Ink::Paint2);
                }
                b.bar(vec3(0.0, t * 0.64, -d * 0.25), vec3(0.0, t, -d * 0.1), 1.2, Ink::Paint2);
                b.bar(vec3(0.0, t, -d * 0.1), vec3(0.0, t * 0.66, -d * 1.4), 0.4, Ink::Iron);
                b.bar(vec3(0.0, t, -d * 0.1), vec3(0.0, t * 0.66, d * 0.55), 0.4, Ink::Iron);
                b.stand(vec3(0.0, t * 0.56, -d * (0.5 + 0.1 * turn as f32)), 6.0, 2.5, 2.4, Ink::Paint1);
            }
        }
        WayPart::Pylon { .. } => {
            b.lattice(o, w, 1.4, t, Ink::Steel);
            for (y, reach) in [(0.72, 7.0), (0.83, 5.5), (0.94, 4.2)] {
                b.bar(vec3(-reach, t * y, 0.0), vec3(reach, t * y, 0.0), 0.35, Ink::Steel);
                if b.near() {
                    for x in [-reach, reach] {
                        b.bar(vec3(x, t * y, 0.0), vec3(x, t * y - 1.6, 0.0), 0.2, Ink::DarkBrick);
                    }
                }
            }
        }
        WayPart::Substation => {
            crate::vessel::fence(b, w, d, 2.2, Ink::Iron);
            for i in 0..3 {
                let x = w * (-0.3 + 0.3 * i as f32);
                b.stand(vec3(x, 0.0, d * 0.15), 3.0, 4.0, 3.2, Ink::Steel);
                b.bar(vec3(x, 0.0, -d * 0.3), vec3(x, t, -d * 0.3), 0.3, Ink::Steel);
            }
            b.bar(vec3(-w * 0.36, t, -d * 0.3), vec3(w * 0.36, t, -d * 0.3), 0.3, Ink::Steel);
        }
        WayPart::Lamp { kind } => {
            // Oil, gas, electric.
            let ink = if *kind < 2 { Ink::Iron } else { Ink::Steel };
            let high = [3.0, 3.8, 7.0][usize::from(*kind).min(2)];
            b.drum(o, 0.25, 0.14, high, 5, ink, None);
            if *kind < 2 {
                b.drum(Vec3::Y * high, 0.3, 0.45, 0.5, 4, Ink::LitGlass, None);
                b.drum(Vec3::Y * (high + 0.5), 0.55, 0.0, 0.25, 4, ink, None);
            } else {
                b.bar(Vec3::Y * high, vec3(0.0, high + 0.3, -1.6), 0.12, ink);
                b.cube(vec3(-0.18, high + 0.15, -2.2), vec3(0.18, high + 0.32, -1.5), Ink::LitGlass);
            }
        }
        WayPart::PetrolStation { .. } => {
            for x in [-0.3, 0.3] {
                b.stand(vec3(x * w, 0.0, -d * 0.2), 0.5, 0.5, t, Ink::Limewash);
                b.stand(vec3(x * w, 0.0, -d * 0.2 + 1.0), 0.8, 0.5, 1.6, Ink::Paint1);
            }
            b.cube(vec3(-w * 0.45, t, -d * 0.45), vec3(w * 0.45, t + 0.7, d * 0.05), Ink::Paint1);
            let (lo, hi) = (vec3(-w * 0.35, 0.0, d * 0.2), vec3(w * 0.35, t * 0.65, d * 0.5));
            b.cube(lo, hi, Ink::Limewash);
            b.pane(walls(lo, hi)[0], 0.6, 0.5, [w * 0.7 - 1.2, 2.0], Ink::Glass);
        }
        WayPart::StallPacked => {
            b.cube(vec3(-w * 0.45, 0.0, -0.25), vec3(w * 0.45, 0.22, 0.25), Ink::Timber);
            b.cube(vec3(-w * 0.4, 0.22, -0.15), vec3(w * 0.4, 0.42, 0.15), [Ink::Paint1, Ink::Paint2, Ink::Limewash, Ink::Paint3][turn as usize % 4]);
        }
        WayPart::MarketStall => {
            for x in [-0.45, 0.45] {
                for z in [-0.42, 0.42] {
                    b.bar(vec3(x * w, 0.0, z * d), vec3(x * w, t * 0.85, z * d), 0.1, Ink::Timber);
                }
            }
            b.cube(vec3(-w * 0.45, 0.7, -d * 0.42), vec3(w * 0.45, 0.9, d * 0.2), Ink::Timber);
            let cloth = [Ink::Paint1, Ink::Paint2, Ink::Limewash, Ink::Paint3][turn as usize % 4];
            b.roof(vec3(-w / 2.0, t * 0.8, -d / 2.0), vec3(w / 2.0, t * 0.8, d / 2.0), Roof { form: RoofForm::Gable, rise: t * 0.2, over: 0.2, ends: 0.1, along_x: true, ink: cloth, gable: cloth });
            for (i, ink) in [Ink::Leaf, Ink::Straw, Ink::Paint2].into_iter().enumerate() {
                b.stand(vec3(w * (-0.28 + 0.28 * i as f32), 0.9, -d * 0.1), w * 0.24, d * 0.35, 0.25, ink);
            }
        }
        WayPart::CoalDrops { bays, ink } => {
            let [bay, high, deep, slope] = DROPS;
            let from = -w / 2.0 + slope;
            for i in 0..=usize::from((*bays).max(1)) {
                b.stand(vec3((from + bay * i as f32).min(w / 2.0 - 0.3), 0.0, 0.0), 0.6, deep, high - 0.4, *ink);
            }
            b.cube(vec3(from, 0.0, deep * 0.4), vec3(w / 2.0, high - 0.4, deep * 0.5), *ink);
            b.cube(vec3(from, high - 0.4, -deep * 0.5), vec3(w / 2.0, high - 0.1, deep * 0.5), Ink::Timber);
            let below = [vec3(-w / 2.0, 0.0, deep * 0.4), vec3(from, 0.0, deep * 0.4), vec3(from, 0.0, -deep * 0.4), vec3(-w / 2.0, 0.0, -deep * 0.4)];
            b.block(below, [vec3(-w / 2.0, 0.1, deep * 0.4), vec3(from, high - 0.1, deep * 0.4), vec3(from, high - 0.1, -deep * 0.4), vec3(-w / 2.0, 0.1, -deep * 0.4)], *ink, false);
            for i in 0..usize::from((*bays).max(1)) { b.dome(vec3(from + bay * (i as f32 + 0.5), 0.0, -0.4), bay * 0.8, 1.3 + 0.3 * ((i + turn as usize) % 3) as f32, 6, Ink::Coal); }
        }
        WayPart::Overhead { half, reach, tracks, .. } => {
            let (half, reach, n) = (dm(*half, 2.5), dm(*reach, 3.0), usize::from((*tracks).max(1)));
            let end = crate::OVERHEAD_M / 2.0;
            for i in 0..n {
                let x = if n < 2 { 0.0 } else { half * ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * 0.82 };
                let side = if n < 2 { if turn % 2 == 0 { 1.0 } else { -1.0 } } else if x < 0.0 { -1.0 } else { 1.0 };
                b.bar(vec3(side * reach, 0.0, end), vec3(side * reach, t, end), 0.25, Ink::Steel);
                b.bar(vec3(side * reach, t * 0.85, end), vec3(x, t * 0.85, end), 0.12, Ink::Steel);
                if !b.far() { b.bar(vec3(x, 5.5, end), vec3(x, 5.5, -end), 0.06, Ink::Iron); }
            }
        }
        WayPart::RoadSign { .. } | WayPart::SignGantry { .. } => {
            let over = matches!(p, WayPart::SignGantry { .. });
            let board = if over { 2.4 } else { t * 0.55 };
            for x in [-0.5, 0.5] { b.stand(vec3(x * w * if over { 1.0 } else { 0.7 }, 0.0, 0.0), 0.2, 0.2, t, Ink::Steel); }
            b.cube(vec3(-w * 0.5, t - board, -0.12), vec3(w * 0.5, t, 0.0), Ink::Paint1);
        }
        WayPart::Wake { long, wide, out } => {
            let (l, w, out) = (dm(*long, 20.0), dm(*wide, 5.0), dm(*out, 16.0));
            for s in [-1.0f32, 1.0] {
                let mut arm = [vec3(s * w * 0.45, 0.12, -l * 0.8), vec3(s * out, 0.12, l * 2.0), vec3(s * (out + w * 0.2), 0.12, l * 2.0)];
                if s > 0.0 { arm.swap(1, 2); }
                b.face(&arm, Ink::Snow);
            }
            b.face(&[vec3(-w * 0.4, 0.12, 0.0), vec3(0.0, 0.12, l * 1.4), vec3(w * 0.4, 0.12, 0.0)], Ink::Snow);
        }
    }
}

/// The road itself with a low rail on either side.
fn deck(b: &mut Blocks, w: f32, d: f32, t: f32, thick: f32, ink: Ink, top: Ink) {
    b.cube(vec3(-w / 2.0, t - thick, -d / 2.0), vec3(w / 2.0, t, d / 2.0), ink);
    b.face(&[vec3(-w / 2.0, t + 0.04, d * 0.44), vec3(w / 2.0, t + 0.04, d * 0.44), vec3(w / 2.0, t + 0.04, -d * 0.44), vec3(-w / 2.0, t + 0.04, -d * 0.44)], top);
    for z in [-d * 0.48, d * 0.48] {
        b.bar(vec3(-w / 2.0, t + 0.9, z), vec3(w / 2.0, t + 0.9, z), BAR * 1.5, ink);
        if b.near() {
            for i in 0..=(w / 3.0) as usize {
                let x = (-w / 2.0 + 3.0 * i as f32).min(w / 2.0);
                b.bar(vec3(x, t, z), vec3(x, t + 0.9, z), BAR, ink);
            }
        }
    }
}

/// Legs under a deck, as far apart as its beams can reach.
fn legs(b: &mut Blocks, w: f32, d: f32, t: f32, apart: f32, thick: f32, ink: Ink) {
    let spans = (w / apart).ceil().max(1.0) as usize;
    for i in 0..=spans {
        let x = w * (i as f32 / spans as f32 - 0.5);
        b.stand(vec3(x, 0.0, 0.0), thick, d * 0.8, t.max(0.2), ink);
    }
}

/// A wall with round arches in it, as many as its height asks for.
fn arches(b: &mut Blocks, w: f32, d: f32, t: f32, ink: Ink) {
    let span = (t * 1.1).clamp(5.0, 16.0);
    let many = (w / span).round().max(1.0) as usize;
    let step = w / many as f32;
    let pier = (step * 0.16).max(0.8);
    let crown = 0.8_f32.min(t * 0.25);
    let half = (step - pier) / 2.0;
    // A round arch where there is height enough, a flat one where there is not.
    let rise = half.min((t - crown) * 0.8);
    let spring = t - crown - rise;
    let parts = if b.far() { 2 } else { 6 };
    for i in 0..many {
        let x = -w / 2.0 + step * (i as f32 + 0.5);
        let curve = |j: usize| {
            let a = PI - j as f32 / parts as f32 * PI;
            (x + a.cos() * half, spring + a.sin() * rise)
        };
        for j in 0..parts {
            let ((x0, y0), (x1, y1)) = (curve(j), curve(j + 1));
            for z in [-d / 2.0, d / 2.0] {
                let mut face = [vec3(x0, y0, z), vec3(x1, y1, z), vec3(x1, t, z), vec3(x0, t, z)];
                if z < 0.0 {
                    face.reverse();
                }
                b.face(&face, ink);
            }
            // The underside of the arch.
            b.face(&[vec3(x0, y0, -d / 2.0), vec3(x1, y1, -d / 2.0), vec3(x1, y1, d / 2.0), vec3(x0, y0, d / 2.0)], Ink::DarkBrick);
        }
    }
    for i in 0..=many {
        let x = -w / 2.0 + step * i as f32;
        let (x0, x1) = ((x - pier / 2.0).max(-w / 2.0), (x + pier / 2.0).min(w / 2.0));
        b.cube(vec3(x0, 0.0, -d / 2.0), vec3(x1, t, d / 2.0), ink);
    }
    b.face(&[vec3(-w / 2.0, t, d / 2.0), vec3(w / 2.0, t, d / 2.0), vec3(w / 2.0, t, -d / 2.0), vec3(-w / 2.0, t, -d / 2.0)], Ink::Gravel);
    for z in [-d / 2.0 + 0.2, d / 2.0 - 0.2] {
        b.cube(vec3(-w / 2.0, t, z - 0.2), vec3(w / 2.0, t + 0.9, z + 0.2), ink);
    }
}

fn cottage(b: &mut Blocks, w: f32, d: f32, t: f32, wall: Ink, form: RoofForm, turn: u8) {
    let (lo, hi) = (vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t, d / 2.0));
    b.walls(lo, hi, wall);
    b.roof(vec3(lo.x, t, lo.z), vec3(hi.x, t, hi.z), Roof { form, rise: d * 0.42, over: 0.35, ends: 0.2, along_x: true, ink: Ink::Slate, gable: wall });
    b.stand(vec3(if turn % 2 == 0 { -w * 0.4 } else { w * 0.4 }, t, 0.0), 0.75, 0.9, d * 0.42 + 0.9, Ink::RedBrick);
    let faces = walls(lo, hi);
    for (i, face) in faces.into_iter().enumerate() {
        b.windows(face, Rows::of_a_house(1, Ink::Glass), crate::house::frame(wall), |column, _| i == 0 && column == 1);
    }
    b.door(faces[0], w * 0.5, DOOR, Ink::Paint2);
}

/// The tracks lie before the front; a large one has a roof of glass over them.
fn station(b: &mut Blocks, [w, d, t]: [f32; 3], size: u8, decade: u8) {
    let wall = if decade < 193 { Ink::YellowBrick } else { Ink::Limewash };
    let house = 9.0_f32.min(d);
    let (lo, hi) = (vec3(-w * 0.32, 0.0, d / 2.0 - house), vec3(w * 0.32, t, d / 2.0));
    b.walls(lo, hi, wall);
    let (form, rise) = if decade < 193 { (RoofForm::Gable, house * 0.35) } else { (RoofForm::Flat, 0.6) };
    b.roof(vec3(lo.x, t, lo.z), vec3(hi.x, t, hi.z), Roof { form, rise, over: 0.3, ends: 0.3, along_x: true, ink: Ink::Slate, gable: wall });
    for (i, face) in walls(lo, hi).into_iter().enumerate() {
        let door = columns(face.wide, 2.8, PANE[0]) / 2;
        b.windows(face, Rows { every: 2.8, pane: [1.0, 1.7], ..Rows::of_a_house(1, Ink::Glass) }, crate::house::frame(wall), |column, _| i % 2 == 0 && column == door);
        if i % 2 == 0 {
            b.door(face, face.wide * 0.5, [1.6, 2.3], Ink::Paint2);
        }
    }
    b.cube(vec3(-w / 2.0, 0.0, -d / 2.0 - 3.0), vec3(w / 2.0, 0.9, d / 2.0 - house), Ink::PaleStone);
    if size == 0 || (b.far() && size < 3) {
        return;
    }
    if size >= 3 {
        b.roof(vec3(-w / 2.0, 6.0, -d / 2.0 - 3.0), vec3(w / 2.0, 6.0, d / 2.0 - house), Roof { form: RoofForm::Barrel, rise: 9.0, over: 0.0, ends: 0.0, along_x: true, ink: Ink::Glass, gable: Ink::Glass });
        for i in 0..=6 {
            let x = w * (i as f32 / 6.0 - 0.5);
            for z in [-d / 2.0 - 3.0, d / 2.0 - house] {
                b.stand(vec3(x, 0.0, z), 0.5, 0.5, 6.0, Ink::Iron);
            }
        }
        b.stand(vec3(w * 0.32, 0.0, d / 2.0 - 2.5), 4.0, 4.0, t * 3.4, wall);
    } else {
        // A roof on posts along the platform.
        b.plate([vec3(w * 0.4, 3.2, -d / 2.0 - 1.5), vec3(-w * 0.4, 3.2, -d / 2.0 - 1.5), vec3(-w * 0.4, 3.9, lo.z), vec3(w * 0.4, 3.9, lo.z)], 0.12, Ink::Tin);
        for i in 0..=4 {
            b.bar(vec3(w * 0.4 * (i as f32 / 2.0 - 1.0), 0.9, -d / 2.0 - 1.2), vec3(w * 0.4 * (i as f32 / 2.0 - 1.0), 3.2, -d / 2.0 - 1.2), BEAM * 0.7, Ink::Paint2);
        }
    }
}
