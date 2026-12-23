//! What stands in the yard of a works and is no building: fire, vessels, power, cranes.

use crate::blocks::*;
use crate::{Ink, PlantPart, PlantWhat, State};
use glam::{Vec3, vec3};
use std::f32::consts::PI;

pub(crate) fn make(b: &mut Blocks, p: &PlantPart, [w, d, t]: [f32; 3], turn: u8) {
    let cold = p.state != State::InUse;
    let glow = if cold { Ink::Coal } else { Ink::Glow };
    let iron = if p.state == State::InUse || p.state == State::Cold { Ink::Iron } else { Ink::Rust };
    let brick = p.wall;
    let o = Vec3::ZERO;
    let round = b.sides(12);
    match p.what {
        PlantWhat::WaterWheel => {
            // The wheel stands in the race along the front; its axle goes into the mill.
            let turned = PI / 2.0;
            b.put(vec3(0.0, t * 0.5, 0.0), 0.0, |b| {
                let n = b.sides(12);
                for i in 0..n {
                    let (a0, a1) = (i as f32 / n as f32 * 2.0 * PI, (i + 1) as f32 / n as f32 * 2.0 * PI);
                    let at = |a: f32, r: f32| vec3(0.0, a.sin() * r, a.cos() * r);
                    b.bar(at(a0, t * 0.5), at(a1, t * 0.5), w * 0.5, Ink::DarkTimber);
                    if i % 2 == 0 && !b.far() {
                        b.bar(o, at(a0, t * 0.48), BEAM, Ink::Timber);
                    }
                }
            });
            b.put(vec3(-w * 0.5, t * 0.5, 0.0), turned, |b| b.bar(vec3(0.0, 0.0, -0.4), vec3(0.0, 0.0, w + 0.8), 0.4, Ink::Iron));
        }
        PlantWhat::Windmill => {
            let post = p.decade < 180 && turn % 3 == 0;
            let body = if post { Ink::Timber } else { brick };
            b.drum(o, w, w * 0.62, t, b.sides(9), body, None);
            b.dome(vec3(0.0, t, 0.0), w * 0.7, w * 0.3, b.sides(9), Ink::DarkTimber);
            let hub = vec3(0.0, t + 0.3, -w * 0.42);
            let lean = PI / 4.0 + turn as f32 * 0.17;
            for i in 0..4 {
                let a = lean + i as f32 * PI / 2.0;
                let (tip, side) = (vec3(a.cos(), a.sin(), 0.0) * t * 0.72, vec3(-a.sin(), a.cos(), 0.0) * 1.6);
                b.bar(hub, hub + tip, BEAM, Ink::DarkTimber);
                if !cold || turn % 2 == 0 {
                    let (near, far) = (hub + tip * 0.2, hub + tip);
                    b.plate([near + side, near, far, far + side], 0.08, Ink::Limewash);
                }
            }
            if !b.far() {
                let front = Wall { from: vec3(1.0, 0.0, -w * 0.47), along: Vec3::NEG_X, wide: 2.0 };
                b.door(front, 1.0, DOOR, Ink::Paint2);
            }
        }
        PlantWhat::Furnace => {
            b.prism(&square(w, d), 0.0, t * 0.75, 0.72, brick, brick);
            b.stand(vec3(0.0, t * 0.75, 0.0), w * 0.35, d * 0.35, t * 0.25, Ink::RedBrick);
            mouth(b, vec3(0.0, 0.0, -d / 2.0 - 0.02), w * 0.35, t * 0.3, glow);
            b.stand(vec3(0.0, 0.0, -d * 0.5 - 1.0), w * 0.5, 2.0, 0.25, Ink::Sand);
        }
        PlantWhat::BlastFurnace => {
            let foot = vec3(-w * 0.12, 0.0, 0.0);
            b.stand(foot, w * 0.6, d * 0.8, t * 0.16, brick);
            b.drum(foot + Vec3::Y * t * 0.16, w * 0.4, w * 0.5, t * 0.22, round, iron, None);
            b.drum(foot + Vec3::Y * t * 0.38, w * 0.5, w * 0.26, t * 0.42, round, iron, None);
            b.drum(foot + Vec3::Y * t * 0.8, w * 0.26, w * 0.14, t * 0.12, round, Ink::Rust, Some(Ink::Coal));
            mouth(b, foot - Vec3::Z * (d * 0.4 + 0.02), w * 0.22, t * 0.1, glow);
            // Three stoves for the hot wind beside it, a lift up its back.
            for i in 0..3 {
                let at = vec3(w * 0.36, 0.0, d * (-0.32 + 0.32 * i as f32));
                b.drum(at, w * 0.2, w * 0.2, t * 0.5, b.sides(10), Ink::Rust, None);
                b.dome(at + Vec3::Y * t * 0.5, w * 0.2, w * 0.1, b.sides(10), Ink::Rust);
            }
            b.bar(vec3(-w * 0.12, 0.0, d * 0.5), foot + vec3(0.0, t * 0.92, d * 0.05), 1.2, iron);
            b.bar(foot + vec3(0.0, t * 0.9, 0.0), vec3(w * 0.36, t * 0.55, 0.0), 1.1, Ink::Rust);
        }
        PlantWhat::BottleKiln => {
            b.drum(o, w, w, t * 0.25, round, brick, None);
            b.drum(Vec3::Y * t * 0.25, w, w * 0.55, t * 0.4, round, brick, None);
            b.drum(Vec3::Y * t * 0.65, w * 0.55, w * 0.32, t * 0.35, round, brick, Some(Ink::Coal));
            mouth(b, vec3(0.0, 0.0, -d * 0.49), 1.4, 2.2, glow);
        }
        PlantWhat::RoundKiln => {
            b.drum(o, w, w * 0.96, t * 0.6, round, brick, None);
            b.dome(Vec3::Y * t * 0.6, w * 0.96, t * 0.4, round, brick);
            for a in [0.0, PI / 2.0, PI, -PI / 2.0] {
                b.put(o, a, |b| mouth(b, vec3(0.0, 0.0, -w * 0.5), 1.0, 1.4, glow));
            }
        }
        PlantWhat::LongKiln => {
            // A steel tube that turns, a little higher at one end, on four piers.
            let (a, c) = (vec3(-w * 0.47, t * 0.62, 0.0), vec3(w * 0.47, t * 0.45, 0.0));
            b.bar(a, c, (d * 0.7).min(t * 0.5), Ink::Steel);
            for i in 0..4 {
                let u = 0.1 + 0.27 * i as f32;
                let y = a.y + (c.y - a.y) * u;
                b.stand(vec3(a.x + (c.x - a.x) * u, 0.0, 0.0), 1.8, d * 0.8, (y - d * 0.2).max(0.5), Ink::Concrete);
            }
            b.stand(vec3(w * 0.47, 0.0, 0.0), w * 0.06, d, t * 0.8, Ink::Concrete);
            b.stand(vec3(-w * 0.47, 0.0, 0.0), w * 0.06, d, t, Ink::Concrete);
        }
        PlantWhat::CokeOvens => {
            b.stand(vec3(0.0, 0.0, 0.0), w, d * 0.7, t, brick);
            let doors = if b.far() { 1 } else if b.near() { (w / 1.6) as usize } else { (w / 4.0) as usize };
            let front = walls(vec3(-w / 2.0, 0.0, -d * 0.35), vec3(w / 2.0, t, d * 0.35))[0];
            for i in 0..doors {
                let ink = if i % 5 == turn as usize % 5 { glow } else { Ink::Rust };
                b.pane(front, w * (i as f32 + 0.2) / doors as f32, 0.5, [w / doors as f32 * 0.6, t * 0.75], ink);
            }
            b.stand(vec3(w * 0.2, t, 0.0), 3.0, d * 0.7, 2.6, iron);
            b.stand(vec3(-w * 0.25, 0.0, -d * 0.45), 4.0, d * 0.15, t + 1.0, iron);
        }
        PlantWhat::Converter => {
            for x in [-0.42, 0.42] {
                b.stand(vec3(x * w, 0.0, 0.0), w * 0.12, d * 0.4, t * 0.5, iron);
            }
            b.bar(vec3(-w * 0.45, t * 0.45, 0.0), vec3(w * 0.45, t * 0.45, 0.0), 0.7, iron);
            // Tipped back while it blows.
            let lean = vec3(0.0, 0.94, -0.34);
            b.bar(vec3(0.0, t * 0.12, 0.0) , vec3(0.0, t * 0.12, 0.0) + lean * t * 0.6, w * 0.58, iron);
            b.bar(vec3(0.0, t * 0.12, 0.0) + lean * t * 0.6, vec3(0.0, t * 0.12, 0.0) + lean * t * 0.78, w * 0.34, Ink::Rust);
            b.bar(vec3(0.0, t * 0.12, 0.0) + lean * t * 0.78, vec3(0.0, t * 0.12, 0.0) + lean * t * 0.8, w * 0.28, glow);
        }
        PlantWhat::ArcFurnace => {
            b.drum(o, w * 0.7, w * 0.8, t * 0.4, round, iron, None);
            b.dome(Vec3::Y * t * 0.4, w * 0.8, t * 0.12, round, Ink::Steel);
            for i in 0..3 {
                let a = i as f32 * 2.0 * PI / 3.0;
                b.drum(vec3(a.cos() * w * 0.12, t * 0.45, a.sin() * w * 0.12), 0.7, 0.7, t * 0.55, 6, Ink::Coal, Some(Ink::Coal));
            }
            mouth(b, vec3(0.0, 0.4, -w * 0.37), 1.6, 1.2, glow);
        }
        PlantWhat::Chimney => chimney(b, p, w, t, turn),
        PlantWhat::Flare => {
            b.lattice(o, w, w * 0.4, t * 0.96, iron);
            b.drum(o, 0.5, 0.5, t * 0.97, 5, Ink::Steel, None);
            if !cold {
                b.drum(Vec3::Y * t * 0.97, 1.0, 0.0, t * 0.1, 5, Ink::Glow, None);
            }
        }
        PlantWhat::Tank | PlantWhat::Vat => {
            let ink = if p.what == PlantWhat::Vat && p.decade < 190 { Ink::Timber } else { p.wall };
            b.drum(o, w, w, t * 0.9, round, ink, None);
            if p.what == PlantWhat::Vat {
                b.drum(Vec3::Y * t * 0.9, w, w, t * 0.02, round, ink, Some(Ink::Water));
            } else {
                b.drum(Vec3::Y * t * 0.9, w, w * 0.1, t * 0.1, round, ink, Some(ink));
                if b.near() {
                    stair(b, w, t * 0.9);
                }
            }
        }
        PlantWhat::Gasholder => {
            // The bell stands as high as there is gas in it; the frame shows how high it could.
            let full = 0.35 + 0.5 * turn as f32 / 7.0;
            b.drum(o, w * 0.92, w * 0.92, t * full, round, if cold { Ink::Rust } else { Ink::Paint1 }, None);
            b.dome(Vec3::Y * t * full, w * 0.92, t * 0.08, round, Ink::Iron);
            let posts = if b.far() { 6 } else { 12 };
            let at = |i: usize, y: f32| {
                let a = i as f32 / posts as f32 * 2.0 * PI;
                vec3(a.cos() * w * 0.49, y, a.sin() * w * 0.49)
            };
            for i in 0..posts {
                b.bar(at(i, 0.0), at(i, t), 0.35, iron);
                b.bar(at(i, t), at(i + 1, t), 0.35, iron);
                if !b.far() {
                    b.bar(at(i, t * 0.5), at(i + 1, t * 0.5), BEAM, iron);
                }
            }
        }
        PlantWhat::Silo => {
            b.drum(o, w, w, t * 0.88, round, p.wall, None);
            b.dome(Vec3::Y * t * 0.88, w, t * 0.12, round, p.wall);
        }
        PlantWhat::Column => {
            b.drum(o, w * 0.5, w * 0.5, t * 0.95, b.sides(9), Ink::Steel, None);
            b.dome(Vec3::Y * t * 0.95, w * 0.5, t * 0.05, b.sides(9), Ink::Steel);
            let stages = if b.far() { 0 } else if b.near() { 6 } else { 3 };
            for i in 1..=stages {
                b.drum(Vec3::Y * t * 0.9 * i as f32 / stages as f32, w * 0.8, w * 0.8, 0.25, 6, iron, Some(iron));
            }
            b.bar(vec3(w * 0.42, 0.0, 0.0), vec3(w * 0.42, t * 0.85, 0.0), 0.45, Ink::Tin);
        }
        PlantWhat::CoolingTower => {
            b.drum(Vec3::Y * t * 0.05, w, w * 0.66, t * 0.6, round.max(6), p.wall, None);
            b.drum(Vec3::Y * t * 0.65, w * 0.66, w * 0.7, t * 0.35, round.max(6), p.wall, Some(Ink::Steam));
            let legs = if b.far() { 0 } else { round };
            for i in 0..legs {
                let a = i as f32 / legs as f32 * 2.0 * PI;
                b.bar(vec3(a.cos() * w * 0.51, 0.0, a.sin() * w * 0.51), vec3(a.cos() * w * 0.49, t * 0.06, a.sin() * w * 0.49), 0.8, Ink::Concrete);
            }
        }
        PlantWhat::Pond => {
            let rim = square(w, d);
            b.prism(&rim, 0.0, t, 0.97, Ink::Mud, Ink::Water);
        }
        PlantWhat::Conveyor => {
            // Up from the heap at the left to the building at the right.
            let (a, c) = (vec3(-w * 0.5, 1.0, 0.0), vec3(w * 0.5, t, 0.0));
            b.bar(a, c, d.min(2.6), Ink::Tin);
            for i in 1..4 {
                let foot = a + (c - a) * (i as f32 / 4.0);
                for z in [-0.35, 0.35] {
                    b.bar(vec3(foot.x, 0.0, z * d), vec3(foot.x, foot.y - 0.8, z * d * 0.6), BEAM, iron);
                }
            }
        }
        PlantWhat::PipeBridge => {
            let legs = (w / 8.0).ceil().max(1.0) as usize;
            for i in 0..=legs {
                let x = w * (i as f32 / legs as f32 - 0.5) * 0.98;
                for z in [-0.45, 0.45] {
                    b.bar(vec3(x, 0.0, z * d), vec3(x, t, z * d), BEAM, iron);
                }
                b.bar(vec3(x, t - 0.6, -0.45 * d), vec3(x, t - 0.6, 0.45 * d), BEAM, iron);
            }
            for (i, ink) in [Ink::Tin, Ink::Paint2, Ink::Steel].into_iter().enumerate() {
                let z = d * (-0.25 + 0.25 * i as f32);
                b.bar(vec3(-w / 2.0, t - 0.2, z), vec3(w / 2.0, t - 0.2, z), 0.45, ink);
            }
        }
        PlantWhat::YardCrane => {
            b.stand(o, w * 0.4, d * 0.4, 1.0, Ink::GreyStone);
            let head = vec3(0.0, t * 0.85, 0.0);
            let tip = vec3(0.0, t, -d * 0.9);
            b.bar(Vec3::Y, head, 0.5, if p.decade < 187 { Ink::DarkTimber } else { iron });
            b.bar(Vec3::Y * 1.4, tip, 0.35, if p.decade < 187 { Ink::DarkTimber } else { iron });
            b.bar(head, tip, BAR, Ink::Iron);
            b.bar(tip, vec3(tip.x, t * 0.35, tip.z), BAR, Ink::Iron);
        }
        PlantWhat::Gantry => {
            for x in [-0.5, 0.5] {
                for z in [-0.4, 0.4] {
                    b.bar(vec3(x * w, 0.0, z * d), vec3(x * w, t * 0.85, z * d * 0.5), 0.6, Ink::Paint3);
                }
            }
            b.bar(vec3(-w * 0.62, t * 0.9, 0.0), vec3(w * 0.62, t * 0.9, 0.0), 1.3, Ink::Paint3);
            b.stand(vec3(w * (0.1 * turn as f32 - 0.35), t * 0.95, 0.0), 2.4, 2.4, t * 0.1 + 0.5, Ink::Paint2);
        }
        PlantWhat::Transformers => {
            for i in 0..3 {
                let at = vec3(w * (-0.33 + 0.33 * i as f32), 0.0, 0.0);
                b.stand(at, w * 0.2, d * 0.45, t * 0.55, Ink::Steel);
                for z in [-0.12, 0.0, 0.12] {
                    b.drum(at + vec3(0.0, t * 0.55, z * d), 0.35, 0.2, t * 0.3, 5, Ink::DarkBrick, None);
                }
            }
            if !b.far() {
                fence(b, w, d, 2.0, Ink::Iron);
            }
        }
        PlantWhat::Wall => {
            b.stand(o, w, d, t, p.wall);
            if !b.far() {
                b.stand(Vec3::Y * t, w, d + 0.2, 0.18, Ink::PaleStone);
                let piers = (w / 5.0).round().max(1.0) as usize;
                for i in 0..=piers {
                    b.stand(vec3(w * (i as f32 / piers as f32 - 0.5), 0.0, 0.0), 0.6, d + 0.25, t + 0.1, p.wall);
                }
            }
        }
        PlantWhat::Gate => {
            for x in [-0.5, 0.5] {
                b.stand(vec3(x * w, 0.0, 0.0), 0.8, d, t, p.wall);
                if !b.far() {
                    b.stand(vec3(x * w, t, 0.0), 1.0, d + 0.2, 0.25, Ink::PaleStone);
                    // Its leaves stand open to the yard while there is work.
                    let (a, len) = (vec3(x * w * 0.92, 0.3, 0.2), w * 0.42);
                    let c = if cold { a - Vec3::X * x.signum() * len } else { a + Vec3::Z * len };
                    for y in [0.0, t * 0.35, t * 0.65] {
                        b.bar(a + Vec3::Y * y, c + Vec3::Y * y, BAR, Ink::Iron);
                    }
                }
            }
        }
        PlantWhat::Slipway => {
            // A ramp down to the water at the front, with a hull on it while work goes on.
            let ramp = [[-w * 0.5, d * 0.5], [w * 0.5, d * 0.5], [w * 0.5, -d * 0.5], [-w * 0.5, -d * 0.5]];
            let (below, above): (Vec<Vec3>, Vec<Vec3>) =
                ramp.iter().map(|q| (vec3(q[0], 0.0, q[1]), vec3(q[0], 0.3 + (q[1] / d + 0.5) * 2.5, q[1]))).unzip();
            b.block([below[0], below[1], below[2], below[3]], [above[0], above[1], above[2], above[3]], Ink::Concrete, false);
            if !cold {
                let hull = [[-0.3, 0.42], [0.3, 0.42], [0.36, 0.0], [0.24, -0.3], [0.0, -0.45], [-0.24, -0.3], [-0.36, 0.0]].map(|q| [q[0] * w, q[1] * d]);
                b.prism(&hull, 2.0, 2.0 + t * 0.7, 1.05, if p.decade < 187 { Ink::Timber } else { Ink::Rust }, Ink::DarkTimber);
            }
            for x in [-0.48, 0.48] {
                for z in [-0.3, 0.0, 0.3] {
                    b.bar(vec3(x * w, 0.0, z * d), vec3(x * w, t * 1.2, z * d), 0.4, if p.decade < 190 { Ink::DarkTimber } else { iron });
                }
            }
        }
        PlantWhat::Turbine => {
            let hub = vec3(0.0, t * 0.64, -w * 0.7);
            b.drum(o, w, w * 0.55, t * 0.64, b.sides(9), Ink::Limewash, None);
            b.cube(vec3(-w * 0.35, t * 0.63, -w * 0.6), vec3(w * 0.35, t * 0.63 + w * 0.7, w * 1.4), Ink::Limewash);
            for i in 0..3 {
                let a = turn as f32 * 0.26 + i as f32 * 2.0 * PI / 3.0;
                let (way, side) = (vec3(a.sin(), a.cos(), 0.0), vec3(a.cos(), -a.sin(), 0.0));
                let len = t * 0.36;
                b.plate([hub + side * w * 0.3, hub - side * w * 0.1, hub + way * len - side * 0.1, hub + way * len + side * 0.2], 0.3, Ink::Limewash);
            }
        }
        PlantWhat::PanelRow => {
            let at = |x: f32, v: f32| vec3(x * w * 0.5, t * (0.3 + 0.7 * v), d * (v - 0.5));
            b.plate([at(1.0, 0.0), at(-1.0, 0.0), at(-1.0, 1.0), at(1.0, 1.0)], 0.1, Ink::Panel);
            if !b.far() {
                for i in 0..=(w / 6.0) as usize {
                    let x = -w * 0.48 + 6.0 * i as f32;
                    b.bar(vec3(x, 0.0, d * 0.1), vec3(x, t * 0.7, d * 0.1), BAR, Ink::Steel);
                }
            }
        }
        PlantWhat::Reactor => {
            b.drum(o, w, w, t * 0.65, round.max(7), p.wall, None);
            b.dome(Vec3::Y * t * 0.65, w, t * 0.35, round.max(7), p.wall);
        }
        PlantWhat::Dam => {
            // Thick at the foot, thin at the crest, the water behind it.
            let (x, z) = (w / 2.0, d / 2.0);
            let below = [vec3(-x, 0.0, z), vec3(x, 0.0, z), vec3(x, 0.0, -z), vec3(-x, 0.0, -z)];
            let above = [vec3(-x, t, z), vec3(x, t, z), vec3(x, t, z - d * 0.25), vec3(-x, t, z - d * 0.25)];
            b.block(below, above, p.wall, false);
            let gates = if b.far() { 1 } else { 3 };
            for i in 0..gates {
                let u = w * (0.38 + 0.12 * i as f32);
                let at = |u: f32, v: f32| vec3(x - u, t * v, -z + d * 0.75 * v - 0.15);
                b.face(&[at(u, 0.1), at(u + w * 0.07, 0.1), at(u + w * 0.07, 0.85), at(u, 0.85)], Ink::Water);
            }
            if !b.far() {
                b.stand(vec3(0.0, t, z - d * 0.12), w, 0.4, 1.0, Ink::PaleStone);
            }
        }
        PlantWhat::WaterTower => {
            let (head, r) = (t * 0.72, w * 0.36);
            for i in 0..b.sides(6) {
                let a = i as f32 / b.sides(6) as f32 * std::f32::consts::TAU;
                b.bar(vec3(a.cos() * r, 0.0, a.sin() * r), vec3(a.cos() * r, head, a.sin() * r), 0.5, p.wall);
            }
            b.drum(Vec3::Y * head, w, w, t * 0.22, round, p.wall, None);
            b.drum(Vec3::Y * (head + t * 0.22), w, w * 0.1, t * 0.06, round, p.wall, Some(p.wall));
        }
        PlantWhat::Stacks => {
            for x in 0..4 {
                for z in 0..2 {
                    b.stand(vec3(w * (-0.375 + 0.25 * x as f32), 0.0, d * (-0.25 + 0.5 * z as f32)), w * 0.2, d * 0.4, t * if (x + z + turn as usize) % 3 == 0 { 0.6 } else { 1.0 }, p.wall);
                }
            }
        }
        PlantWhat::Glasshouse => {
            let (lo, hi) = (vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t, d / 2.0));
            let rise = d * 0.3;
            if p.state != State::Roofless {
                b.walls(lo, hi, Ink::Glass);
                b.roof(vec3(lo.x, t, lo.z), vec3(hi.x, t, hi.z), Roof { form: RoofForm::Gable, rise, over: 0.0, ends: 0.0, along_x: true, ink: Ink::Glass, gable: Ink::Glass });
            }
            // White ribs hold the panes, and still stand when these are gone.
            let ribs = if b.far() { 0 } else { (w / 2.5).round().max(1.0) as usize };
            for i in 0..=ribs {
                let x = w * (i as f32 / ribs.max(1) as f32 - 0.5);
                for side in [-1.0, 1.0] {
                    let eaves = vec3(x, t, side * (d / 2.0 + 0.04));
                    b.bar(vec3(x, 0.0, eaves.z), eaves, BAR, Ink::Limewash);
                    b.bar(eaves, vec3(x, t + rise + 0.04, 0.0), BAR, Ink::Limewash);
                }
            }
        }
        PlantWhat::Boxes => {
            // All of one size, so many side by side and so many high.
            let (rows, high) = ((d / 2.44).round().max(1.0), (t / 2.6).round().max(1.0));
            if b.far() { return b.stand(o, w, d, t, p.wall); }
            for i in 0..rows as usize {
                for j in 0..high as usize {
                    let ink = if (i * 3 + j * 5 + turn as usize) % 4 == 0 { Ink::Rust } else { p.wall };
                    let (z, y) = (-d / 2.0 + d / rows * i as f32, t / high * j as f32);
                    b.cube(vec3(-w / 2.0, y, z + 0.05), vec3(w / 2.0, y + t / high - 0.1, z + d / rows - 0.05), ink);
                }
            }
        }
        // Buildings are made next door.
        _ => b.stand(o, w, d, t, p.wall),
    }
}

/// Brick, then steel, then concrete with a red and white head.
fn chimney(b: &mut Blocks, p: &PlantPart, w: f32, t: f32, turn: u8) {
    let ink = if p.decade < 192 { p.wall } else if p.decade < 196 { Ink::Steel } else { Ink::Concrete };
    // Square ones are the older.
    let sides = if p.decade < 184 && turn % 2 == 0 { 4 } else { b.sides(9) };
    if p.decade < 192 {
        b.stand(Vec3::ZERO, w, w, t * 0.12, ink);
        b.drum(Vec3::Y * t * 0.12, w * 0.85, w * 0.55, t * 0.84, sides, ink, None);
        b.drum(Vec3::Y * t * 0.96, w * 0.7, w * 0.7, t * 0.04, sides, ink, Some(Ink::Coal));
    } else {
        b.drum(Vec3::ZERO, w, w * 0.7, t * 0.85, sides, ink, None);
        b.drum(Vec3::Y * t * 0.85, w * 0.7, w * 0.68, t * 0.08, sides, Ink::Paint2, None);
        b.drum(Vec3::Y * t * 0.93, w * 0.68, w * 0.66, t * 0.07, sides, ink, Some(Ink::Coal));
    }
}

/// The hot opening of a furnace, just before its wall.
fn mouth(b: &mut Blocks, foot: Vec3, wide: f32, high: f32, glow: Ink) {
    let wall = Wall { from: foot + Vec3::X * wide / 2.0, along: Vec3::NEG_X, wide };
    b.pane(wall, 0.0, 0.1, [wide, high], glow);
}

/// Steps that wind up a tank.
fn stair(b: &mut Blocks, wide: f32, high: f32) {
    let n = 10;
    let at = |i: usize| {
        let a = i as f32 / n as f32 * PI * 0.8;
        vec3(a.cos() * (wide / 2.0 + 0.4), high * i as f32 / n as f32, a.sin() * (wide / 2.0 + 0.4))
    };
    for i in 0..n {
        b.bar(at(i), at(i + 1), 0.3, Ink::Iron);
    }
}

/// Posts and two rails round a yard.
pub(crate) fn fence(b: &mut Blocks, w: f32, d: f32, high: f32, ink: Ink) {
    let corners = [vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, 0.0, d / 2.0), vec3(-w / 2.0, 0.0, d / 2.0)];
    for i in 0..4 {
        let (a, c) = (corners[i], corners[(i + 1) % 4]);
        b.bar(a, a + Vec3::Y * high, BAR, ink);
        for y in [0.5, 1.0] {
            b.bar(a + Vec3::Y * high * y, c + Vec3::Y * high * y, BAR, ink);
        }
    }
}

pub(crate) fn square(w: f32, d: f32) -> [[f32; 2]; 4] {
    [[-w / 2.0, d / 2.0], [w / 2.0, d / 2.0], [w / 2.0, -d / 2.0], [-w / 2.0, -d / 2.0]]
}
