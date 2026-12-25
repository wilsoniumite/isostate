//! What a town builds for all: church, school, market, hospital, and large shops.

use crate::blocks::*;
use crate::{Ink, Public};
use glam::{Vec3, vec3};
use std::f32::consts::PI;

/// Wide, deep, tall to the eaves.
pub(crate) fn size(p: &Public) -> [f32; 3] {
    match p {
        Public::Cross => [3.0, 3.0, 5.0],
        Public::MarketHall => [16.0, 9.0, 7.5],
        // The nave is wide by what is given, and longer the wider it is.
        Public::Church { wide, .. } => {
            let w = dm(*wide, 9.0);
            [w * 1.25, w * 2.8, w * 0.85]
        }
        Public::School { decade, .. } => if *decade < 192 { [22.0, 9.0, 5.0] } else { [44.0, 14.0, 7.0] },
        Public::University { .. } => [48.0, 36.0, 11.0],
        Public::TownHall { .. } | Public::Court { .. } | Public::Library { .. } => [26.0, 14.0, 11.0],
        Public::Hospital { decade, .. } => if *decade < 193 { [50.0, 12.0, 9.5] } else { [60.0, 22.0, 20.0] },
        Public::CareHome { .. } | Public::Workhouse => [34.0, 14.0, 6.0],
        Public::Bank => [12.0, 11.0, 9.0],
        Public::DepartmentStore { .. } => [34.0, 24.0, 17.0],
        Public::ShoppingCentre => [90.0, 60.0, 11.0],
        Public::CarPark => [50.0, 32.0, 14.0],
        Public::Bandstand => [6.0, 6.0, 5.0],
        Public::Grave => [0.8, 2.0, 1.0],
        Public::Fountain => [6.0, 6.0, 3.0],
        Public::Goal { .. } => [7.6, 2.2, 2.5],
        Public::Pavilion => [16.0, 7.0, 3.0],
    }
}

pub(crate) fn make(b: &mut Blocks, p: &Public, turn: u8) {
    let [w, d, t] = size(p);
    let o = Vec3::ZERO;
    match p {
        Public::Cross => {
            b.stand(o, w, d, 0.4, Ink::PaleStone);
            b.stand(Vec3::Y * 0.4, w * 0.65, d * 0.65, 0.4, Ink::PaleStone);
            b.stand(Vec3::Y * 0.8, 0.4, 0.4, t - 0.8, Ink::PaleStone);
            b.cube(vec3(-0.8, t * 0.76, -0.18), vec3(0.8, t * 0.86, 0.18), Ink::PaleStone);
        }
        Public::MarketHall => {
            // A room on arches, open below.
            for x in 0..5 {
                for z in [-0.44, 0.44] {
                    b.stand(vec3(w * (-0.46 + 0.23 * x as f32), 0.0, z * d), 0.8, 0.8, t * 0.45, Ink::PaleStone);
                }
            }
            let (lo, hi) = (vec3(-w / 2.0, t * 0.45, -d / 2.0), vec3(w / 2.0, t, d / 2.0));
            b.cube(lo, hi, Ink::RedBrick);
            for wall in walls(lo, hi) {
                b.windows(wall, Rows::of_a_house(1, Ink::Glass), Ink::Limewash, |_, _| false);
            }
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::Hip, rise: d * 0.35, over: 0.5, ends: 0.5, along_x: true, ink: Ink::Slate, gable: Ink::RedBrick });
            b.stand(vec3(0.0, t + d * 0.25, 0.0), 1.8, 1.8, 2.6, Ink::Limewash);
            b.drum(vec3(0.0, t + d * 0.25 + 2.6, 0.0), 2.6, 0.0, 1.8, 4, Ink::Slate, None);
        }
        Public::Church { spire, .. } => church(b, w, d, t, *spire, turn),
        Public::School { decade, .. } => {
            let old = *decade < 192;
            let wall = if old { Ink::RedBrick } else { Ink::Plaster };
            let form = if old { RoofForm::Gable } else { RoofForm::Flat };
            hall(b, o, [w, d, t], wall, form, if old { Ink::Slate } else { Ink::Tar }, Rows { floors: if old { 1 } else { 2 }, high: 3.4, sill: 1.1, pane: if old { [1.3, 2.4] } else { [2.6, 1.7] }, every: 3.2, ink: Ink::Glass });
            if old {
                b.stand(vec3(0.0, t, 0.0), 1.3, 1.3, d * 0.35 + 2.2, wall);
                b.drum(vec3(0.0, t + d * 0.35 + 2.2, 0.0), 2.0, 0.0, 1.8, 4, Ink::Slate, None);
            } else {
                b.stand(vec3(w * 0.3, 0.0, -d * 0.35), 9.0, 8.0, t + 2.4, Ink::YellowBrick);
            }
        }
        Public::University { .. } => {
            // Four ranges round a lawn, a tower over the gate.
            let wing = 8.0;
            for (at, long, deep) in [(vec3(0.0, 0.0, -d / 2.0 + wing / 2.0), w, wing), (vec3(0.0, 0.0, d / 2.0 - wing / 2.0), w, wing), (vec3(-w / 2.0 + wing / 2.0, 0.0, 0.0), wing, d - 2.0 * wing), (vec3(w / 2.0 - wing / 2.0, 0.0, 0.0), wing, d - 2.0 * wing)] {
                hall(b, at, [long, deep, t], Ink::PaleStone, RoofForm::Gable, Ink::Slate, Rows { floors: 3, high: 3.5, sill: 1.0, pane: [1.1, 1.9], every: 3.0, ink: Ink::Glass });
            }
            tower(b, vec3(0.0, 0.0, -d / 2.0 + wing / 2.0), 7.0, t * 2.0, Ink::PaleStone, 3.0);
            b.face(&[vec3(-w * 0.3, 0.1, d * 0.25), vec3(w * 0.3, 0.1, d * 0.25), vec3(w * 0.3, 0.1, -d * 0.25), vec3(-w * 0.3, 0.1, -d * 0.25)], Ink::Grass);
        }
        Public::TownHall { .. } | Public::Court { .. } | Public::Library { .. } => {
            hall(b, o, [w, d, t], Ink::PaleStone, RoofForm::Hip, Ink::Slate, Rows { floors: 3, high: 3.6, sill: 1.0, pane: [1.2, 2.1], every: 3.0, ink: Ink::Glass });
            columns_before(b, w * 0.4, d / 2.0, t * 0.75);
            tower(b, vec3(0.0, 0.0, -d * 0.15), 5.0, t * 2.2, Ink::PaleStone, 4.0);
        }
        Public::Hospital { decade, .. } => {
            if *decade < 193 {
                hall(b, o, [w, d, t], Ink::RedBrick, RoofForm::Gable, Ink::Slate, Rows::of_a_house(3, Ink::Glass));
                for x in [-0.42, 0.0, 0.42] {
                    hall(b, vec3(x * w, 0.0, 0.0), [8.0, d + 5.0, t], Ink::RedBrick, RoofForm::Gable, Ink::Slate, Rows::of_a_house(3, Ink::Glass));
                }
            } else {
                hall(b, o, [w, d, t], Ink::Limewash, RoofForm::Flat, Ink::Tar, Rows { floors: 6, high: t / 6.0, sill: 1.0, pane: [2.2, 1.4], every: 3.0, ink: Ink::Glass });
                hall(b, vec3(0.0, 0.0, -d * 0.6), [w * 0.6, d * 0.5, 4.5], Ink::Concrete, RoofForm::Flat, Ink::Tar, Rows { floors: 1, high: 4.0, sill: 0.8, pane: [3.0, 2.2], every: 4.0, ink: Ink::Glass });
            }
            sign(b, vec3(0.0, t * 0.8, -d / 2.0 - if *decade < 193 { 2.6 } else { 0.1 }));
        }
        Public::CareHome { .. } | Public::Workhouse => {
            hall(b, o, [w, d, t], Ink::YellowBrick, RoofForm::Hip, Ink::RedTile, Rows::of_a_house(2, Ink::Glass));
            b.stand(vec3(0.0, 0.0, -d / 2.0 - 1.4), 5.0, 2.8, 2.8, Ink::Limewash);
        }
        Public::Bank => {
            hall(b, o, [w, d, t], Ink::GreyStone, RoofForm::Flat, Ink::Slate, Rows { floors: 2, high: 4.2, sill: 1.4, pane: [1.2, 2.2], every: 3.2, ink: Ink::Glass });
            columns_before(b, w * 0.85, d / 2.0, t * 0.8);
        }
        Public::DepartmentStore { .. } => {
            hall(b, o, [w, d, t], Ink::PaleStone, RoofForm::Flat, Ink::Tar, Rows { floors: 4, high: 4.2, sill: 1.0, pane: [2.6, 2.4], every: 4.0, ink: Ink::Glass });
            let front = walls(vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t, d / 2.0))[0];
            b.pane(front, 1.0, 0.4, [w - 2.0, 3.0], Ink::Glass);
            b.pane(front, 1.0, 3.6, [w - 2.0, 0.8], Ink::Paint1);
            // A round corner with a small dome, where the two streets meet.
            b.drum(vec3(w / 2.0 - 2.5, 0.0, -d / 2.0 + 2.5), 7.0, 7.0, t + 1.5, b.sides(10), Ink::PaleStone, None);
            b.dome(vec3(w / 2.0 - 2.5, t + 1.5, -d / 2.0 + 2.5), 7.0, 3.6, b.sides(10), Ink::Slate);
        }
        Public::ShoppingCentre => {
            hall(b, o, [w, d, t], Ink::YellowBrick, RoofForm::Flat, Ink::Tar, Rows { floors: 1, high: t, sill: 1.0, pane: [5.0, 2.6], every: 12.0, ink: Ink::Glass });
            // Daylight over the walk between the shops.
            b.roof(vec3(-w * 0.42, t, -4.0), vec3(w * 0.42, t, 4.0), Roof { form: RoofForm::Barrel, rise: 3.6, over: 0.0, ends: 0.0, along_x: true, ink: Ink::Glass, gable: Ink::Glass });
            b.stand(vec3(0.0, 0.0, -d / 2.0 - 1.0), 14.0, 3.0, t * 0.8, Ink::Glass);
            b.stand(vec3(w * 0.3, t * 0.6, -d / 2.0 - 0.2), 12.0, 0.4, 2.2, Ink::Paint2);
        }
        Public::CarPark => {
            let floors = 5;
            for i in 0..floors {
                let y = t * i as f32 / floors as f32;
                b.cube(vec3(-w / 2.0, y + 2.0, -d / 2.0), vec3(w / 2.0, y + 2.9, d / 2.0), Ink::Concrete);
            }
            for x in [-0.46, -0.15, 0.15, 0.46] {
                for z in [-0.42, 0.42] {
                    b.stand(vec3(x * w, 0.0, z * d), 0.7, 0.7, t, Ink::Concrete);
                }
            }
            b.stand(vec3(-w * 0.42, 0.0, 0.0), 5.0, 6.0, t + 3.5, Ink::Concrete);
        }
        Public::Bandstand => {
            b.drum(o, w, w, 0.8, 8, Ink::PaleStone, Some(Ink::Timber));
            for i in 0..8 {
                let a = (i as f32 + 0.5) / 8.0 * 2.0 * PI;
                b.bar(vec3(a.cos() * w * 0.44, 0.8, a.sin() * w * 0.44), vec3(a.cos() * w * 0.44, t * 0.65, a.sin() * w * 0.44), BAR, Ink::Limewash);
            }
            b.drum(Vec3::Y * t * 0.65, w * 1.1, 0.0, t * 0.35, 8, Ink::Paint1, None);
        }
        Public::Grave => {
            b.stand(vec3(0.0, 0.0, d * 0.42), w, 0.2, t * (0.7 + 0.04 * turn as f32), Ink::GreyStone);
            b.stand(vec3(0.0, 0.0, -d * 0.05), w, d * 0.8, 0.12, Ink::Grass);
        }
        Public::Fountain => {
            let sides = b.sides(10);
            b.drum(o, w, w, 0.7, sides, Ink::PaleStone, Some(Ink::Water));
            b.drum(o, 0.7, 0.5, t * 0.7, 6, Ink::PaleStone, None);
            b.drum(Vec3::Y * t * 0.6, 0.6, w * 0.4, 0.4, sides, Ink::PaleStone, Some(Ink::Water));
        }
        Public::Goal { .. } => {
            for x in [-0.5, 0.5] { b.bar(vec3(x * w, 0.0, 0.0), vec3(x * w, t, 0.0), 0.16, Ink::Limewash); }
            b.bar(vec3(-w / 2.0, t, 0.0), vec3(w / 2.0, t, 0.0), 0.16, Ink::Limewash);
        }
        Public::Pavilion => hall(b, o, [w, d, t], Ink::Limewash, RoofForm::Hip, Ink::RedTile, Rows::of_a_house(1, Ink::Glass)),
    }
}

/// A plain hall with its windows and its roof: most public buildings are one or two.
fn hall(b: &mut Blocks, at: Vec3, [w, d, t]: [f32; 3], wall: Ink, form: RoofForm, roof: Ink, rows: Rows) {
    let (lo, hi) = (at + vec3(-w / 2.0, 0.0, -d / 2.0), at + vec3(w / 2.0, t, d / 2.0));
    b.walls(lo, hi, wall);
    let along_x = w >= d;
    let rise = if form == RoofForm::Flat { 0.8 } else { w.min(d) * 0.3 };
    let over = if form == RoofForm::Flat || b.far() { 0.0 } else { 0.35 };
    b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form, rise, over, ends: over, along_x, ink: roof, gable: wall });
    for (i, face) in walls(lo, hi).into_iter().enumerate() {
        let door = columns(face.wide, rows.every, rows.pane[0]) / 2;
        b.windows(face, rows, crate::house::frame(wall), |column, floor| i == 0 && floor == 0 && column == door);
        if b.far() && rows.floors > 1 {
            b.bands(face, rows.floors, rows.high, rows.sill, rows.pane[1], rows.ink);
        }
        if i == 0 {
            b.door(face, face.wide * 0.5, [1.8, 2.5], Ink::DarkTimber);
        }
    }
}

fn church(b: &mut Blocks, w: f32, d: f32, t: f32, spire: bool, turn: u8) {
    let stone = if turn % 3 == 0 { Ink::PaleStone } else { Ink::GreyStone };
    let nave = w / 1.25;
    // The tower at the front, the nave behind it, a lower choir at the end.
    let side = nave * 0.55;
    let (lo, hi) = (vec3(-nave / 2.0, 0.0, -d / 2.0 + side * 0.8), vec3(nave / 2.0, t, d * 0.28));
    b.walls(lo, hi, stone);
    b.roof(vec3(lo.x, t, lo.z), vec3(hi.x, t, hi.z), Roof { form: RoofForm::Gable, rise: nave * 0.55, over: 0.2, ends: 0.2, along_x: false, ink: Ink::Slate, gable: stone });
    let (clo, chi) = (vec3(-nave * 0.32, 0.0, d * 0.28), vec3(nave * 0.32, t * 0.75, d * 0.5));
    b.walls(clo, chi, stone);
    b.roof(vec3(clo.x, chi.y, clo.z), vec3(chi.x, chi.y, chi.z), Roof { form: RoofForm::Gable, rise: nave * 0.35, over: 0.2, ends: 0.0, along_x: false, ink: Ink::Slate, gable: stone });
    for (i, wall) in walls(lo, hi).into_iter().enumerate() {
        if i % 2 == 1 {
            b.windows(wall, Rows { floors: 1, high: t, sill: t * 0.25, pane: [1.1, t * 0.5], every: 3.6, ink: Ink::Glass }, Ink::PaleStone, |_, _| false);
            if !b.far() {
                // Buttresses, one between every two windows.
                let bays = columns(wall.wide, 3.6, 1.1);
                for j in 0..=bays {
                    b.stand(wall.at(wall.wide * j as f32 / bays.max(1) as f32, 0.0, 0.35), 0.6, 0.6, t * 0.8, stone);
                }
            }
        }
    }
    let foot = vec3(0.0, 0.0, -d / 2.0 + side / 2.0);
    let high = t * if spire { 2.0 } else { 2.3 };
    tower(b, foot, side, high, stone, if spire { side * 2.4 } else { 0.0 });
    if !b.far() {
        let front = Wall { from: foot + vec3(1.0, 0.0, -side / 2.0), along: Vec3::NEG_X, wide: 2.0 };
        b.door(front, 1.0, [1.5, 2.6], Ink::DarkTimber);
    }
}

/// A square tower with openings for the bells, under a spire or with a flat top.
fn tower(b: &mut Blocks, foot: Vec3, wide: f32, high: f32, ink: Ink, spire: f32) {
    b.stand(foot, wide, wide, high, ink);
    let half = vec3(wide / 2.0, 0.0, wide / 2.0);
    if !b.far() {
        for wall in walls(foot - half, foot + half + Vec3::Y * high) {
            b.pane(wall, wide * 0.35, high * 0.78, [wide * 0.3, high * 0.14], Ink::DarkTimber);
        }
    }
    if spire > 0.0 {
        b.drum(foot + Vec3::Y * high, wide * 1.35, 0.0, spire, 4, Ink::Slate, None);
    } else {
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            b.stand(foot + vec3(x * wide * 0.42, high, z * wide * 0.42), wide * 0.16, wide * 0.16, wide * 0.3, ink);
        }
    }
}

/// A row of columns under a low gable, before the front.
fn columns_before(b: &mut Blocks, wide: f32, front: f32, high: f32) {
    let many = if b.far() { 2 } else { 6 };
    for i in 0..many {
        let x = wide * (i as f32 / (many - 1) as f32 - 0.5);
        b.drum(vec3(x, 0.4, -front - 1.3), 0.7, 0.6, high - 0.4, b.sides(8), Ink::PaleStone, None);
    }
    b.stand(vec3(0.0, 0.0, -front - 1.0), wide + 1.4, 2.4, 0.4, Ink::PaleStone);
    let (lo, hi) = (vec3(-wide / 2.0 - 0.6, high, -front - 2.0), vec3(wide / 2.0 + 0.6, high, -front + 0.4));
    b.cube(lo, hi + Vec3::Y * 0.6, Ink::PaleStone);
    b.roof(vec3(lo.x, high + 0.6, lo.z), vec3(hi.x, high + 0.6, hi.z), Roof { form: RoofForm::Gable, rise: wide * 0.16, over: 0.0, ends: 0.0, along_x: false, ink: Ink::Slate, gable: Ink::PaleStone });
}

/// A white board with a red cross.
fn sign(b: &mut Blocks, at: Vec3) {
    let wall = Wall { from: at + Vec3::X * 1.5, along: Vec3::NEG_X, wide: 3.0 };
    b.cube(at + vec3(-1.5, 0.0, 0.0), at + vec3(1.5, 3.0, 0.3), Ink::Limewash);
    b.pane(wall, 1.15, 0.4, [0.7, 2.2], Ink::Paint2);
    b.pane(wall, 0.4, 1.15, [2.2, 0.7], Ink::Paint2);
}
