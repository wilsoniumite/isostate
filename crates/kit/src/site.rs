//! What is only for a time: heaps, scaffolds, cranes, and what is left when a roof is gone.

use crate::blocks::*;
use crate::Ink;
use glam::{Vec3, vec3};

/// Loose stuff lies about as steep as this, half as high as its foot reaches out.
const REST: f32 = 0.36;

pub(crate) fn heap(b: &mut Blocks, ink: Ink, wide: f32, turn: u8) {
    let sides = b.sides(9);
    let high = wide * REST;
    b.drum(Vec3::ZERO, wide, wide * 0.55, high * 0.55, sides, ink, None);
    // Its top is a little to one side, where the last cart was tipped.
    let a = turn as f32 * 0.8;
    b.drum(vec3(a.cos() * wide * 0.02, high * 0.55, a.sin() * wide * 0.02), wide * 0.55, wide * 0.08, high * 0.45, sides, ink, Some(ink));
}
pub(crate) fn heap_size(wide: f32) -> [f32; 2] { [wide, wide] }

/// Poles, boards and ties round a box, with nothing in it.
pub(crate) fn scaffold(b: &mut Blocks, w: f32, d: f32, t: f32, steel: bool) {
    let ink = if steel { Ink::Steel } else { Ink::Timber };
    let thick = if b.far() { 0.3 } else if steel { 0.1 } else { 0.16 };
    let lift = if b.far() { t.max(2.0) } else { 2.0 };
    let floors = (t / lift).ceil().max(1.0) as usize;
    let apart = if b.near() { 2.4 } else { 4.8 };
    let (lo, hi) = (vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t, d / 2.0));
    for wall in walls(lo, hi) {
        let bays = if b.far() { 1 } else { (wall.wide / apart).ceil().max(1.0) as usize };
        for i in 0..bays {
            let u = wall.wide * i as f32 / bays as f32;
            b.bar(wall.at(u, 0.0, 0.0), wall.at(u, t + 0.8, 0.0), thick, ink);
            if b.near() && i % 3 == 0 {
                b.bar(wall.at(u, 0.0, 0.0), wall.at(wall.wide * (i + 1) as f32 / bays as f32, t, 0.0), thick * 0.8, ink);
            }
        }
        for floor in 1..=floors {
            let y = (floor as f32 * lift).min(t);
            b.bar(wall.at(0.0, y, 0.0), wall.at(wall.wide, y, 0.0), thick, ink);
            if !b.far() {
                // Boards to stand on, inside the poles.
                let at = |u: f32, off: f32| wall.at(u, y, off);
                b.plate([at(0.0, 0.0), at(wall.wide, 0.0), at(wall.wide, -0.9), at(0.0, -0.9)], 0.07, Ink::Timber);
            }
        }
    }
}

pub(crate) fn crane_size(tall: f32, kind: u8) -> [f32; 2] {
    match kind { 0 => [3.0, 3.0], 1 => [tall * 0.3, tall * 0.3], _ => [4.0, 4.0] }
}

/// 0 worked by hand, 1 by steam, others a tower with a long arm.
pub(crate) fn crane(b: &mut Blocks, t: f32, kind: u8, turn: u8) {
    let swing = turn as f32 / 8.0 * std::f32::consts::TAU;
    match kind {
        0 => {
            // Three poles and a rope.
            for a in [0.0_f32, 2.1, 4.2] {
                b.bar(vec3(a.cos() * 1.5, 0.0, a.sin() * 1.5), Vec3::Y * t, 0.22, Ink::Timber);
            }
            b.bar(Vec3::Y * t, Vec3::Y * t * 0.3, 0.08, Ink::Straw);
            b.stand(Vec3::Y * t * 0.15, 0.9, 0.6, 0.6, Ink::GreyStone);
        }
        1 => {
            b.stand(Vec3::ZERO, t * 0.28, t * 0.28, 0.8, Ink::Iron);
            b.put(Vec3::Y * 0.8, swing, |b| {
                b.stand(vec3(0.0, 0.0, 0.6), t * 0.2, t * 0.24, t * 0.2, Ink::DarkTimber);
                b.drum(vec3(0.0, t * 0.2, t * 0.12), 0.8, 0.7, t * 0.16, b.sides(8), Ink::Iron, Some(Ink::Coal));
                b.bar(vec3(0.0, 0.4, 0.0), vec3(0.0, t - 0.8, -t * 0.55), 0.35, Ink::Iron);
                b.bar(vec3(0.0, t - 0.8, -t * 0.55), vec3(0.0, t * 0.2, -t * 0.55), 0.1, Ink::Iron);
            });
        }
        _ => {
            b.stand(Vec3::ZERO, 4.0, 4.0, 0.8, Ink::Concrete);
            b.lattice(Vec3::Y * 0.8, 1.8, 1.8, t * 0.88, Ink::Paint3);
            b.put(Vec3::Y * t * 0.9, swing, |b| {
                let long = t * 0.85;
                b.bar(vec3(0.0, 0.0, long * 0.3), vec3(0.0, 0.0, -long), 0.9, Ink::Paint3);
                b.bar(Vec3::ZERO, Vec3::Y * t * 0.1, 0.7, Ink::Paint3);
                b.bar(Vec3::Y * t * 0.1, vec3(0.0, 0.3, -long * 0.75), 0.12, Ink::Iron);
                b.bar(Vec3::Y * t * 0.1, vec3(0.0, 0.3, long * 0.28), 0.12, Ink::Iron);
                b.stand(vec3(0.0, -1.6, long * 0.27), 1.8, 1.6, 1.8, Ink::Concrete);
                b.bar(vec3(0.0, 0.0, -long * 0.6), vec3(0.0, -t * 0.4, -long * 0.6), 0.1, Ink::Iron);
            });
        }
    }
}
