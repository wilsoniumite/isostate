//! A farm's buildings, and what stands at the edge of a field or in it.

use crate::blocks::*;
use crate::vessel::fence;
use crate::{FarmPart, FieldPart, Ink};
use glam::{Vec3, vec3};
use std::f32::consts::PI;

/// One piece of a hedge, a wall or a fence is so long; whoever lays them puts them end
/// to end.
pub(crate) const LENGTH: f32 = 10.0;

pub(crate) fn size(f: &FarmPart) -> [f32; 3] {
    match f {
        FarmPart::Barn { decade, wide } => [dm(*wide, 14.0), 7.5, if *decade < 190 { 4.0 } else { 5.0 }],
        FarmPart::Rick => [6.0, 4.0, 4.5],
        FarmPart::DutchBarn => [18.0, 8.0, 7.0],
        FarmPart::Silo { .. } => [5.0, 5.0, 15.0],
        FarmPart::Byre { .. } => [11.0, 5.5, 2.8],
        FarmPart::Granary => [4.0, 3.2, 3.6],
        FarmPart::SlurryStore => [8.0, 8.0, 2.2],
        FarmPart::Mast => [0.5, 0.5, 8.0],
        FarmPart::SteelShed { wide } => [dm(*wide, 30.0), 16.0, 6.0],
        FarmPart::Parlour => [24.0, 12.0, 4.0],
        FarmPart::Corral => [24.0, 18.0, 1.5],
        FarmPart::GrainStore => [12.0, 10.0, 22.0],
        FarmPart::Woodpile => [3.0, 1.0, 1.4],
        FarmPart::Privy => [1.3, 1.3, 2.2],
        FarmPart::Garage { decade } => [if *decade >= 200 { 5.4 } else { 3.0 }, 5.4, 2.4],
        FarmPart::PlotShed => [2.0, 1.7, 1.9],
    }
}

pub(crate) fn make(b: &mut Blocks, f: &FarmPart, turn: u8) {
    let [w, d, t] = size(f);
    let o = Vec3::ZERO;
    let (lo, hi) = (vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t, d / 2.0));
    let at_eaves = |v: Vec3| vec3(v.x, t, v.z);
    match f {
        FarmPart::Barn { decade, .. } => {
            let wall = match (*decade < 190, turn % 3) {
                (true, 0) => Ink::GreyStone,
                (true, 1) => Ink::DarkTimber,
                (true, _) => Ink::RedBrick,
                (false, _) => Ink::Paint2,
            };
            let roof = if *decade < 190 { [Ink::Thatch, Ink::RedTile, Ink::Slate][turn as usize % 3] } else { Ink::Tin };
            b.walls(lo, hi, wall);
            b.roof(at_eaves(lo), at_eaves(hi), Roof { form: RoofForm::Gable, rise: d * 0.45, over: 0.4, ends: 0.3, along_x: w >= d, ink: roof, gable: wall });
            let [front, right, back, left] = walls(lo, hi);
            // A loaded wagon drives in at the front and out at the back.
            for wall in [front, back] {
                b.door(wall, w * 0.5, [3.2, t * 0.85], Ink::Timber);
            }
            if !b.far() {
                for wall in [right, left] {
                    b.pane(wall, d * 0.45, t * 0.75, [0.9, 1.2], Ink::Coal);
                }
                for i in [0.15, 0.3, 0.7, 0.85] {
                    b.pane(front, w * i, t * 0.4, [0.3, 1.2], Ink::Coal);
                }
            }
        }
        FarmPart::Byre { .. } => {
            b.walls(lo, hi, Ink::GreyStone);
            b.roof(at_eaves(lo), at_eaves(hi), Roof { form: RoofForm::Gable, rise: d * 0.35, over: 0.3, ends: 0.2, along_x: true, ink: Ink::Slate, gable: Ink::GreyStone });
            for i in [0.2, 0.5, 0.8] { b.door(walls(lo, hi)[0], w * i, [1.6, t * 0.75], Ink::Coal); }
        }
        FarmPart::Granary => {
            for x in [-0.36, 0.36] { for z in [-0.36, 0.36] { b.stand(vec3(x * w, 0.0, z * d), 0.4, 0.4, 0.8, Ink::PaleStone); } }
            let (lo, hi) = (vec3(lo.x, 0.8, lo.z), vec3(hi.x, t * 0.7, hi.z));
            b.cube(lo, hi, Ink::Timber);
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::Gable, rise: t * 0.3, over: 0.2, ends: 0.2, along_x: true, ink: Ink::RedTile, gable: Ink::Timber });
        }
        FarmPart::SlurryStore => b.drum(o, w, w, t, b.sides(10), Ink::Concrete, Some(Ink::Mud)),
        FarmPart::Mast => b.bar(o, Vec3::Y * t, 0.15, Ink::Steel),
        FarmPart::Rick => {
            b.block(
                [vec3(lo.x * 0.85, 0.0, hi.z * 0.85), vec3(hi.x * 0.85, 0.0, hi.z * 0.85), vec3(hi.x * 0.85, 0.0, lo.z * 0.85), vec3(lo.x * 0.85, 0.0, lo.z * 0.85)],
                [vec3(lo.x, t * 0.55, hi.z), vec3(hi.x, t * 0.55, hi.z), vec3(hi.x, t * 0.55, lo.z), vec3(lo.x, t * 0.55, lo.z)],
                Ink::Straw,
                false,
            );
            b.roof(vec3(lo.x, t * 0.55, lo.z), vec3(hi.x, t * 0.55, hi.z), Roof { form: RoofForm::Hip, rise: t * 0.45, over: 0.2, ends: 0.2, along_x: true, ink: Ink::Thatch, gable: Ink::Straw });
        }
        FarmPart::DutchBarn => {
            for x in [-0.48, -0.16, 0.16, 0.48] {
                for z in [-0.46, 0.46] {
                    b.stand(vec3(x * w, 0.0, z * d), BEAM, BEAM, t, Ink::Iron);
                }
            }
            b.stand(vec3(-w * 0.1, 0.0, 0.0), w * 0.7, d * 0.8, t * (0.35 + 0.08 * turn as f32), Ink::Straw);
            b.roof(at_eaves(lo), at_eaves(hi), Roof { form: RoofForm::Barrel, rise: 1.8, over: 0.0, ends: 0.0, along_x: true, ink: Ink::Rust, gable: Ink::Rust });
        }
        FarmPart::Silo { .. } => {
            let sides = b.sides(10);
            b.drum(o, w, w, t * 0.85, sides, Ink::Concrete, None);
            b.dome(Vec3::Y * t * 0.85, w, t * 0.15, sides, Ink::Tin);
        }
        FarmPart::SteelShed { .. } => {
            b.walls(lo, hi, Ink::Tin);
            b.roof(at_eaves(lo), at_eaves(hi), Roof { form: RoofForm::Gable, rise: d * 0.14, over: 0.2, ends: 0.1, along_x: true, ink: Ink::Slate, gable: Ink::Tin });
            let front = walls(lo, hi)[0];
            let bays = (w / 7.0).round().max(1.0) as usize;
            for i in 0..bays {
                b.door(front, w * (i as f32 + 0.5) / bays as f32, [4.4, 4.6], if i % 3 == 0 { Ink::Coal } else { Ink::Paint2 });
            }
        }
        FarmPart::Parlour => {
            b.walls(lo, hi, Ink::Limewash);
            b.roof(at_eaves(lo), at_eaves(hi), Roof { form: RoofForm::Gable, rise: d * 0.2, over: 0.4, ends: 0.2, along_x: true, ink: Ink::Tin, gable: Ink::Limewash });
            for wall in walls(lo, hi) {
                b.windows(wall, Rows { pane: [1.8, 0.8], sill: 1.6, every: 3.4, ..Rows::of_a_house(1, Ink::Glass) }, Ink::Timber, |_, _| false);
            }
            b.drum(vec3(w * 0.5 - 1.6, 0.0, -d * 0.5 + 1.6), 2.4, 2.4, t + 1.5, b.sides(8), Ink::Steel, Some(Ink::Steel));
        }
        FarmPart::Corral => fence(b, w, d, t, Ink::Timber),
        FarmPart::GrainStore => {
            for x in [-0.25, 0.25] {
                b.drum(vec3(x * w, 0.0, 0.0), w * 0.48, w * 0.48, t * 0.75, b.sides(10), Ink::Concrete, Some(Ink::Concrete));
            }
            b.stand(vec3(0.0, 0.0, d * 0.25), w * 0.4, d * 0.4, t, Ink::Concrete);
            b.bar(vec3(0.0, t * 0.8, 0.0), vec3(-w * 0.45, t * 0.35, -d * 0.45), 0.4, Ink::Tin);
        }
        FarmPart::Woodpile => {
            b.stand(o, w, d, t * (0.6 + 0.05 * turn as f32), Ink::Bark);
            if !b.far() {
                let front = walls(lo, hi)[0];
                for i in 0..5 {
                    b.pane(front, 0.2 + i as f32 * 0.55, 0.15, [0.35, 0.35], Ink::Timber);
                }
            }
        }
        FarmPart::Privy => {
            b.stand(o, w, d, t * 0.85, Ink::Timber);
            b.roof(vec3(lo.x, t * 0.85, lo.z), vec3(hi.x, t * 0.85, hi.z), Roof { form: RoofForm::LeanTo, rise: t * 0.15, over: 0.15, ends: 0.1, along_x: true, ink: Ink::Slate, gable: Ink::Timber });
            b.door(walls(lo, hi)[0], w * 0.5, [0.8, 1.7], Ink::DarkTimber);
        }
        FarmPart::Garage { .. } | FarmPart::PlotShed => {
            let garage = *f != FarmPart::PlotShed;
            let wall = if garage { Ink::RedBrick } else { Ink::DarkTimber };
            b.walls(lo, hi, wall);
            b.roof(at_eaves(lo), at_eaves(hi), Roof { form: RoofForm::Gable, rise: w * 0.25, over: 0.15, ends: 0.15, along_x: false, ink: if garage { Ink::Slate } else { Ink::Tar }, gable: wall });
            b.door(walls(lo, hi)[0], w * 0.5, [w * if garage { 0.8 } else { 0.4 }, t * 0.85], Ink::Limewash);
        }
    }
}

pub(crate) fn field_size(f: &FieldPart) -> [f32; 3] {
    match f {
        FieldPart::Hedge => [LENGTH, 1.4, 1.7],
        FieldPart::StoneWall => [LENGTH, 0.6, 1.2],
        FieldPart::Rails | FieldPart::Wire => [LENGTH, 0.2, 1.2],
        FieldPart::Gate => [3.4, 0.2, 1.3],
        FieldPart::Stook => [1.4, 1.4, 1.6],
        FieldPart::HayCock => [2.2, 2.2, 1.9],
        FieldPart::Bale => [1.5, 1.2, 1.2],
        FieldPart::Row { tall, .. } => [LENGTH, 0.8, dm(u16::from(*tall), 0.8)],
        FieldPart::Beans => [3.2, 0.9, 2.1],
    }
}

/// Along x, its middle at nought.
pub(crate) fn field(b: &mut Blocks, f: &FieldPart, turn: u8) {
    let [w, d, t] = field_size(f);
    let o = Vec3::ZERO;
    match f {
        FieldPart::Hedge => {
            // Three lumps of unlike height: a hedge is not a green wall.
            let parts = if b.far() { 1 } else { 4 };
            for i in 0..parts {
                let x = w * ((i as f32 + 0.5) / parts as f32 - 0.5);
                let up = t * (0.85 + 0.05 * ((turn as usize + i * 3) % 5) as f32);
                let half = w / parts as f32 / 2.0 + 0.05;
                let ink = if (i + turn as usize) % 3 == 0 { Ink::Leaf } else { Ink::DarkLeaf };
                let below = [vec3(x - half, 0.0, d / 2.0), vec3(x + half, 0.0, d / 2.0), vec3(x + half, 0.0, -d / 2.0), vec3(x - half, 0.0, -d / 2.0)];
                let above = below.map(|p| vec3(x + (p.x - x) * 0.94, up, p.z * 0.6));
                b.block(below, above, ink, false);
            }
        }
        FieldPart::StoneWall => {
            b.stand(o, w, d, t * 0.88, Ink::GreyStone);
            if !b.far() {
                b.stand(Vec3::Y * t * 0.88, w, d * 0.7, t * 0.12, Ink::PaleStone);
            }
        }
        FieldPart::Rails | FieldPart::Wire => {
            let wire = *f == FieldPart::Wire;
            let ink = if wire { Ink::Iron } else { Ink::Timber };
            let posts = if b.far() { 2 } else { 5 };
            for i in 0..posts {
                b.stand(vec3(w * (i as f32 / (posts - 1) as f32 - 0.5) * 0.98, 0.0, 0.0), 0.16, 0.16, t, Ink::Timber);
            }
            let lines: &[f32] = if b.far() { &[0.8] } else if wire { &[0.4, 0.65, 0.9] } else { &[0.45, 0.85] };
            for y in lines {
                b.bar(vec3(-w / 2.0, t * y, 0.0), vec3(w / 2.0, t * y, 0.0), if wire { 0.04 } else { BAR }, ink);
            }
        }
        FieldPart::Gate => {
            for x in [-0.5, 0.5] {
                b.stand(vec3(x * w, 0.0, 0.0), 0.22, 0.22, t * 1.1, Ink::DarkTimber);
            }
            for y in [0.25, 0.5, 0.75, 1.0] {
                b.bar(vec3(-w / 2.0, t * y - 0.1, 0.0), vec3(w / 2.0, t * y - 0.1, 0.0), BAR, Ink::Timber);
            }
            b.bar(vec3(-w / 2.0, 0.2, 0.0), vec3(w / 2.0, t - 0.1, 0.0), BAR, Ink::Timber);
        }
        FieldPart::Stook => {
            // Sheaves leaned against one another, ears up.
            let sheaves = if b.far() { 1 } else { 5 };
            for i in 0..sheaves {
                let a = i as f32 / sheaves as f32 * 2.0 * PI + turn as f32 * 0.2;
                let foot = if sheaves == 1 { o } else { vec3(a.cos() * w * 0.35, 0.0, a.sin() * w * 0.35) };
                b.bar(foot, vec3(foot.x * 0.25, t, foot.z * 0.25), if sheaves == 1 { w * 0.6 } else { 0.45 }, Ink::Straw);
            }
        }
        FieldPart::HayCock => b.dome(o, w, t, b.sides(7), Ink::Straw),
        FieldPart::Bale => {
            // A round one lies on its side.
            if turn % 2 == 0 {
                b.stand(o, w, d, t, Ink::Straw);
            } else {
                b.bar(vec3(-w / 2.0, t / 2.0, 0.0), vec3(w / 2.0, t / 2.0, 0.0), t, Ink::Straw);
            }
        }
        FieldPart::Beans => {
            for i in 0..4 {
                let x = w * (i as f32 / 3.0 - 0.5);
                for s in [-0.5, 0.5] { b.bar(vec3(x, 0.0, s * d), vec3(x, t, 0.0), BAR, Ink::Timber); }
            }
            let below = [vec3(-w / 2.0, 0.2, d / 2.0), vec3(w / 2.0, 0.2, d / 2.0), vec3(w / 2.0, 0.2, -d / 2.0), vec3(-w / 2.0, 0.2, -d / 2.0)];
            b.block(below, below.map(|p| vec3(p.x, t * 0.9, p.z * 0.2)), Ink::Leaf, false);
        }
        FieldPart::Row { ink, .. } => {
            let below = [vec3(-w / 2.0, 0.0, d / 2.0), vec3(w / 2.0, 0.0, d / 2.0), vec3(w / 2.0, 0.0, -d / 2.0), vec3(-w / 2.0, 0.0, -d / 2.0)];
            b.block(below, below.map(|p| vec3(p.x, t, p.z * 0.4)), *ink, false);
        }
    }
}
