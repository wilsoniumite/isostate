//! What stands over a shaft, a well or a washing place, and what is left beside it.

use crate::blocks::*;
use crate::vessel::fence;
use crate::{Ink, MinePart};
use glam::{Vec3, vec3};
use std::f32::consts::PI;

/// Wide, deep, tall.
pub(crate) fn size(m: &MinePart) -> [f32; 3] {
    match m {
        MinePart::HorseGin => [11.0, 11.0, 5.0],
        MinePart::EngineHouse => [8.0, 11.0, 12.0],
        MinePart::Headframe { steel, tall } => {
            let t = dm(*tall, if *steel { 24.0 } else { 12.0 });
            [(t * 0.4).max(4.0), (t * 0.7).max(6.0), t]
        }
        MinePart::WindingTower => [14.0, 14.0, 48.0],
        MinePart::Washery => [30.0, 16.0, 20.0],
        MinePart::Adit => [6.0, 5.0, 4.5],
        MinePart::Derrick { .. } => [7.0, 7.0, 24.0],
        MinePart::NoddingPump => [3.0, 8.0, 6.0],
        MinePart::Wellhead { .. } => [4.0, 4.0, 3.0],
        MinePart::Sluice => [2.4, 18.0, 2.5],
        MinePart::SaltPans => [40.0, 24.0, 6.0],
        MinePart::Tip { wide, tall, .. } => [dm(*wide, 40.0), dm(*wide, 40.0), dm(*tall, 14.0)],
        MinePart::Dredge => [14.0, 32.0, 9.0],
        MinePart::WashHouse => [16.0, 9.0, 11.0],
        MinePart::Digger { decade } => match decade {
            0..187 => [4.0, 9.0, 7.0],
            187..193 => [4.5, 10.0, 8.0],
            193..198 => [9.0, 16.0, 14.0],
            _ => [6.5, 12.0, 9.0],
        },
    }
}

pub(crate) fn make(b: &mut Blocks, m: &MinePart, turn: u8) {
    let [w, d, t] = size(m);
    let o = Vec3::ZERO;
    match m {
        MinePart::HorseGin => {
            // A drum on a post under a round roof; the horse walks beneath it.
            b.drum(Vec3::Y * t * 0.45, w, 0.0, t * 0.55, b.sides(9), Ink::Thatch, None);
            b.drum(o, 0.6, 0.6, t * 0.6, 6, Ink::DarkTimber, None);
            if !b.far() {
                for i in 0..6 {
                    let a = i as f32 / 6.0 * 2.0 * PI;
                    b.bar(vec3(a.cos() * w * 0.44, 0.0, a.sin() * w * 0.44), vec3(a.cos() * w * 0.44, t * 0.52, a.sin() * w * 0.44), BEAM, Ink::Timber);
                }
                b.bar(vec3(0.0, 1.2, 0.0), vec3(w * 0.35, 1.2, 0.0), BEAM, Ink::Timber);
            }
        }
        MinePart::EngineHouse => {
            // The beam of the engine comes out over the shaft at the front.
            let (lo, hi) = (vec3(-w * 0.35, 0.0, -d * 0.1), vec3(w * 0.35, t * 0.8, d * 0.5));
            b.walls(lo, hi, Ink::GreyStone);
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::Gable, rise: t * 0.2, over: 0.2, ends: 0.2, along_x: false, ink: Ink::Slate, gable: Ink::GreyStone });
            for (i, wall) in walls(lo, hi).into_iter().enumerate() {
                b.windows(wall, Rows { floors: 3, high: t * 0.26, sill: 0.8, pane: [0.9, 1.5], every: 3.0, ink: Ink::Glass }, Ink::Limewash, |_, floor| i == 0 && floor == 2);
            }
            b.bar(vec3(0.0, t * 0.68, d * 0.15), vec3(0.0, t * 0.6, -d * 0.45), 0.8, Ink::Iron);
            b.bar(vec3(0.0, t * 0.6, -d * 0.45), vec3(0.0, 0.0, -d * 0.45), BEAM, Ink::Iron);
            b.drum(vec3(w * 0.42, 0.0, d * 0.42), 1.8, 1.2, t * 1.25, b.sides(8), Ink::RedBrick, Some(Ink::Coal));
        }
        MinePart::Headframe { steel, .. } => {
            let ink = if *steel { Ink::Steel } else { Ink::DarkTimber };
            let head = vec3(0.0, t, -d * 0.2);
            b.lattice(vec3(0.0, 0.0, -d * 0.2), w, w * 0.5, t * 0.92, ink);
            // Two long legs lean back towards the engine that pulls the rope.
            for x in [-0.4, 0.4] {
                b.bar(vec3(x * w, 0.0, d * 0.5), head + Vec3::X * x * w * 0.5, BEAM * 1.6, ink);
            }
            for x in [-0.15, 0.15] {
                wheel(b, head + Vec3::X * x * w, t * 0.1, BAR * 1.5, Ink::Iron);
            }
        }
        MinePart::WindingTower => {
            b.stand(o, w, d, t, Ink::Concrete);
            for wall in walls(vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t, d / 2.0)) {
                b.pane(wall, w * 0.1, t * 0.8, [w * 0.8, t * 0.1], Ink::Glass);
                b.pane(wall, w * 0.44, 3.0, [w * 0.12, t * 0.7], Ink::Glass);
            }
            b.stand(vec3(-w * 0.2, t, 0.0), w * 0.4, d * 0.4, 3.0, Ink::Concrete);
        }
        MinePart::Washery => {
            // On legs, so that wagons are filled beneath.
            for x in [-0.45, -0.15, 0.15, 0.45] {
                for z in [-0.42, 0.42] {
                    b.stand(vec3(x * w, 0.0, z * d), 0.8, 0.8, t * 0.3, Ink::Concrete);
                }
            }
            let (lo, hi) = (vec3(-w / 2.0, t * 0.3, -d / 2.0), vec3(w / 2.0, t * 0.85, d / 2.0));
            b.cube(lo, hi, Ink::Rust);
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::LeanTo, rise: t * 0.15, over: 0.0, ends: 0.0, along_x: true, ink: Ink::Tin, gable: Ink::Rust });
            for wall in walls(lo, hi) {
                b.bands(wall, 2, t * 0.25, 1.4, 1.4, Ink::Glass);
            }
        }
        MinePart::Adit => {
            // A hole in the hillside between two stone cheeks.
            b.stand(vec3(-w * 0.38, 0.0, 0.0), w * 0.24, d, t, Ink::GreyStone);
            b.stand(vec3(w * 0.38, 0.0, 0.0), w * 0.24, d, t, Ink::GreyStone);
            b.cube(vec3(-w * 0.27, t * 0.62, -d / 2.0), vec3(w * 0.27, t, d / 2.0), Ink::GreyStone);
            let back = Wall { from: vec3(w * 0.26, 0.0, 0.0), along: Vec3::NEG_X, wide: w * 0.52 };
            b.pane(back, 0.0, 0.0, [w * 0.52, t * 0.62], Ink::Coal);
            if !b.far() {
                for x in [-0.6, 0.6] {
                    b.bar(vec3(x, 0.08, 0.0), vec3(x, 0.08, -d * 0.9), BAR, Ink::Iron);
                }
            }
        }
        MinePart::Derrick { .. } => {
            b.lattice(o, w, w * 0.2, t, if turn % 2 == 0 { Ink::Timber } else { Ink::Iron });
            b.stand(vec3(0.0, 0.0, d * 0.3), w * 0.7, d * 0.35, 2.6, Ink::Timber);
        }
        MinePart::NoddingPump => {
            // Nods by its turn, so that a field of them does not nod in step.
            let nod = (turn as f32 / 7.0 - 0.5) * 0.5;
            b.stand(o, w * 0.6, d, 0.4, Ink::Concrete);
            for x in [-0.25, 0.25] {
                b.bar(vec3(x * w, 0.4, -d * 0.12), vec3(0.0, t * 0.7, 0.0), BEAM, Ink::Paint2);
                b.bar(vec3(x * w, 0.4, d * 0.12), vec3(0.0, t * 0.7, 0.0), BEAM, Ink::Paint2);
            }
            let (head, tail) = (vec3(0.0, t * (0.75 + nod * 0.6), -d * 0.45), vec3(0.0, t * (0.75 - nod * 0.5), d * 0.38));
            b.bar(head, tail, 0.5, Ink::Paint1);
            b.stand(head - Vec3::Y * 0.9, 0.6, 0.7, 1.8, Ink::Paint1);
            b.bar(head, vec3(0.0, 0.4, -d * 0.45), BAR, Ink::Iron);
            b.stand(vec3(0.0, 0.4, d * 0.34), 1.2, 1.4, 1.6, Ink::Iron);
        }
        MinePart::Wellhead { .. } => {
            b.drum(o, 0.9, 0.7, t, 6, Ink::Paint1, Some(Ink::Iron));
            b.bar(vec3(-w * 0.35, t * 0.55, 0.0), vec3(w * 0.35, t * 0.55, 0.0), 0.35, Ink::Steel);
            if !b.far() {
                fence(b, w, d, 1.6, Ink::Iron);
            }
        }
        MinePart::Sluice => {
            // A wooden trough that falls towards the front.
            let (a, c) = (vec3(0.0, t * 0.8, d * 0.5), vec3(0.0, 0.5, -d * 0.5));
            for x in [-0.42, 0.42] {
                b.bar(a + Vec3::X * x * w, c + Vec3::X * x * w, BEAM * 1.4, Ink::Timber);
            }
            let half = Vec3::X * w * 0.42;
            b.plate([c + half, c - half, a - half, a + half], 0.08, Ink::Water);
            for i in 0..4 {
                let foot = a + (c - a) * (i as f32 / 4.0);
                b.bar(vec3(-w * 0.4, 0.0, foot.z), vec3(-w * 0.4, foot.y, foot.z), BEAM, Ink::Timber);
                b.bar(vec3(w * 0.4, 0.0, foot.z), vec3(w * 0.4, foot.y, foot.z), BEAM, Ink::Timber);
            }
        }
        MinePart::SaltPans => {
            for x in 0..4 {
                for z in 0..2 {
                    let at = vec3(w * (-0.375 + 0.25 * x as f32), 0.0, d * (-0.3 + 0.36 * z as f32));
                    let ink = if (x + z + turn as usize) % 3 == 0 { Ink::Limewash } else { Ink::Water };
                    b.prism(&crate::vessel::square(w * 0.23, d * 0.33).map(|p| [p[0] + at.x, p[1] + at.z]), 0.0, 0.4, 1.0, Ink::Mud, ink);
                }
            }
            // The boiling house, whose roof lets the steam out.
            let (lo, hi) = (vec3(-w * 0.2, 0.0, d * 0.28), vec3(w * 0.2, t * 0.5, d * 0.5));
            b.walls(lo, hi, Ink::DarkTimber);
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::Gable, rise: t * 0.4, over: 0.4, ends: 0.2, along_x: true, ink: Ink::Thatch, gable: Ink::DarkTimber });
        }
        MinePart::Tip { green, .. } => {
            let ink = if *green { Ink::DryGrass } else { Ink::Coal };
            let sides = b.sides(11);
            b.drum(o, w, w * 0.55, t * 0.6, sides, ink, None);
            b.drum(Vec3::Y * t * 0.6, w * 0.55, w * 0.12, t * 0.4, sides, ink, Some(ink));
            if *green && !b.far() {
                for i in 0..5 {
                    let a = (i as f32 + turn as f32 * 0.3) * 1.3;
                    b.dome(vec3(a.cos() * w * 0.34, t * 0.25, a.sin() * w * 0.34), 2.4, 2.4, 5, Ink::Leaf);
                }
            }
        }
        MinePart::Dredge => {
            // A house on a hull, the ladder of buckets down at the front, the long arm behind.
            b.stand(o, w * 0.5, d * 0.42, 1.1, Ink::Iron);
            b.stand(Vec3::Y * 1.1, w * 0.38, d * 0.3, t * 0.4, Ink::Limewash);
            b.bar(vec3(0.0, t * 0.45, -d * 0.1), vec3(0.0, 0.4, -d * 0.48), 1.0, Ink::Steel);
            b.bar(vec3(0.0, t * 0.4, d * 0.12), vec3(0.0, t * 0.6, d * 0.5), 0.8, Ink::Steel);
        }
        MinePart::WashHouse => {
            let (lo, hi) = (vec3(-w * 0.2, 0.0, -d * 0.4), vec3(w * 0.2, t * 0.75, d * 0.4));
            b.walls(lo, hi, Ink::DarkTimber);
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::Gable, rise: t * 0.25, over: 0.3, ends: 0.2, along_x: true, ink: Ink::DarkTimber, gable: Ink::DarkTimber });
            b.bar(vec3(-w * 0.5, 0.4, 0.0), vec3(-w * 0.18, t * 0.7, 0.0), 0.8, Ink::Timber);
            b.bar(vec3(w * 0.5, t * 0.3, 0.0), vec3(w * 0.18, t * 0.5, 0.0), 0.6, Ink::Timber);
        }
        MinePart::Digger { decade } => digger(b, *decade, w, d, t),
    }
}

/// Steam shovel, dragline, digger with a long arm. All eat towards the front.
fn digger(b: &mut Blocks, decade: u8, w: f32, d: f32, t: f32) {
    let old = decade < 193;
    let paint = if old { Ink::DarkTimber } else { Ink::Paint3 };
    for x in [-0.38, 0.38] {
        b.stand(vec3(x * w, 0.0, 0.0), w * 0.2, d * 0.5, 1.1, Ink::Iron);
    }
    b.cube(vec3(-w * 0.42, 1.0, -d * 0.18), vec3(w * 0.42, t * 0.45, d * 0.3), paint);
    if old {
        b.drum(vec3(0.0, t * 0.45, d * 0.18), 0.7, 0.6, t * 0.35, 6, Ink::Iron, Some(Ink::Coal));
    } else if !b.far() {
        let front = walls(vec3(-w * 0.42, 1.0, -d * 0.18), vec3(w * 0.42, t * 0.45, d * 0.3))[0];
        b.pane(front, w * 0.06, t * 0.18, [w * 0.3, t * 0.14], Ink::Glass);
    }
    let (root, elbow) = (vec3(0.0, t * 0.3, -d * 0.18), vec3(0.0, t, -d * 0.4));
    let bucket = vec3(0.0, 0.6, -d * 0.5);
    b.bar(root, elbow, if old { 0.4 } else { 0.7 }, paint);
    // A dragline hangs its bucket on ropes; the others push theirs.
    let rope = (193..198).contains(&decade);
    b.bar(elbow, bucket + Vec3::Y * 0.8, if rope { BAR } else { 0.45 }, if rope { Ink::Iron } else { paint });
    b.stand(bucket, w * 0.35, 1.3, 1.1, Ink::Rust);
}

/// A wheel that stands in the plane of y and z.
pub(crate) fn wheel(b: &mut Blocks, hub: Vec3, r: f32, thick: f32, ink: Ink) {
    let n = b.sides(10);
    let at = |i: usize| {
        let a = i as f32 / n as f32 * 2.0 * PI;
        hub + vec3(0.0, a.sin() * r, a.cos() * r)
    };
    for i in 0..n {
        b.bar(at(i), at(i + 1), thick, ink);
    }
    if b.near() {
        for i in 0..n / 2 {
            b.bar(at(i), at(i + n / 2), thick * 0.7, ink);
        }
    }
}
