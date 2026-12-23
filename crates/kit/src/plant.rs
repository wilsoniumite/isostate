//! The buildings of a works. A works is larger than a house because it has more bays and
//! more floors; its windows and doors are like any others, and no long wall is left bare.
//! Furnaces, vessels and whatever else is no building stand in `vessel`.

use crate::blocks::*;
use crate::house::{frame, glass, shell};
use crate::vessel;
use crate::{Ink, PlantPart, PlantWhat, State};
use glam::vec3;
use std::f32::consts::PI;

/// Wide, deep, tall, where the piece does not say. Tall is up to the eaves of a
/// building and to the top of everything else.
pub(crate) fn size(p: &PlantPart) -> [f32; 3] {
    let usual = match p.what {
        PlantWhat::Workshop => [10.0, 7.0, 4.0],
        PlantWhat::Mill => [36.0, 13.0, 16.0],
        PlantWhat::SawRoof => [48.0, 36.0, 5.0],
        PlantWhat::Hall => [40.0, 18.0, 12.0],
        PlantWhat::PaleFactory => [60.0, 18.0, 13.0],
        PlantWhat::Shed => [60.0, 36.0, 8.0],
        PlantWhat::CleanHall => [80.0, 50.0, 12.0],
        PlantWhat::Office => [22.0, 11.0, 10.0],
        PlantWhat::Gatehouse => [5.0, 4.0, 3.0],
        PlantWhat::BoilerHouse => [14.0, 10.0, 7.0],
        PlantWhat::EngineHouse => [8.0, 6.0, 9.0],
        PlantWhat::WaterWheel => [1.8, 6.0, 6.0],
        PlantWhat::Windmill => [7.0, 7.0, 13.0],
        PlantWhat::Furnace => [6.0, 6.0, 7.0],
        PlantWhat::BlastFurnace => [16.0, 14.0, 30.0],
        PlantWhat::BottleKiln => [8.0, 8.0, 17.0],
        PlantWhat::RoundKiln => [7.0, 7.0, 5.0],
        PlantWhat::LongKiln => [60.0, 5.0, 8.0],
        PlantWhat::CokeOvens => [40.0, 9.0, 5.0],
        PlantWhat::Converter => [6.0, 6.0, 9.0],
        PlantWhat::ArcFurnace => [9.0, 9.0, 8.0],
        PlantWhat::Chimney => [4.0, 4.0, 35.0],
        PlantWhat::Flare => [2.0, 2.0, 30.0],
        PlantWhat::Tank => [12.0, 12.0, 9.0],
        PlantWhat::Gasholder => [28.0, 28.0, 20.0],
        PlantWhat::Silo => [6.0, 6.0, 18.0],
        PlantWhat::Column => [4.0, 4.0, 32.0],
        PlantWhat::Vat => [4.0, 4.0, 3.0],
        PlantWhat::CoolingTower => [45.0, 45.0, 70.0],
        PlantWhat::Pond => [30.0, 20.0, 0.5],
        PlantWhat::Conveyor => [30.0, 2.5, 10.0],
        PlantWhat::PipeBridge => [24.0, 2.5, 6.0],
        PlantWhat::YardCrane => [6.0, 6.0, 10.0],
        PlantWhat::Gantry => [24.0, 8.0, 12.0],
        PlantWhat::Transformers => [12.0, 7.0, 5.0],
        PlantWhat::Wall => [20.0, 0.4, 2.4],
        PlantWhat::Gate => [6.0, 0.8, 3.0],
        PlantWhat::Slipway => [18.0, 70.0, 10.0],
        PlantWhat::Turbine => [4.0, 4.0, 90.0],
        PlantWhat::PanelRow => [24.0, 3.0, 2.2],
        PlantWhat::Reactor => [36.0, 36.0, 48.0],
        PlantWhat::Dam => [120.0, 14.0, 30.0],
        PlantWhat::Glasshouse => [14.0, 5.0, 2.5],
        PlantWhat::Boxes => [24.4, 7.3, 7.8],
        PlantWhat::WaterTower => [7.0, 7.0, 22.0],
        PlantWhat::Stacks => [9.0, 5.0, 1.6],
        PlantWhat::Watermill => [13.0, 9.0, 8.4],
    };
    [dm(p.wide, usual[0]), dm(p.deep, usual[1]), dm(p.tall, usual[2])]
}

pub(crate) fn make(b: &mut Blocks, p: &PlantPart, turn: u8) {
    let [w, d, t] = size(p);
    match p.what {
        PlantWhat::Workshop | PlantWhat::Mill | PlantWhat::SawRoof | PlantWhat::Hall | PlantWhat::PaleFactory | PlantWhat::Shed
        | PlantWhat::CleanHall | PlantWhat::Office | PlantWhat::Gatehouse | PlantWhat::BoilerHouse | PlantWhat::EngineHouse | PlantWhat::Watermill => {
            if p.state == State::Roofless { shell(b, w, d, t, p.wall, turn) } else { building(b, p, w, d, t, turn) }
        }
        _ => vessel::make(b, p, [w, d, t], turn),
    }
}

/// How a kind of building is put together.
struct Build {
    /// From floor to floor.
    floor: f32,
    form: RoofForm,
    pitch: f32,
    roof: Ink,
    pane: [f32; 2],
    every: f32,
    sill: f32,
}

fn building(b: &mut Blocks, p: &PlantPart, w: f32, d: f32, t: f32, turn: u8) {
    use RoofForm::*;
    let old = p.decade < 190;
    let slate = if old { Ink::Slate } else { Ink::Tin };
    let how = match p.what {
        PlantWhat::Mill => Build { floor: 3.3, form: Gable, pitch: 0.5, roof: Ink::Slate, pane: PANE, every: 2.8, sill: 1.0 },
        PlantWhat::Workshop => Build { floor: t.max(2.0), form: Gable, pitch: 0.7, roof: if old { Ink::RedTile } else { Ink::Tin }, pane: [1.6, 1.4], every: 3.2, sill: 1.0 },
        PlantWhat::SawRoof => Build { floor: t.max(2.0), form: Saw((w / 8.0).round().max(2.0) as usize), pitch: 0.0, roof: slate, pane: [1.2, 1.8], every: 4.0, sill: 1.2 },
        PlantWhat::Hall => Build { floor: t.max(2.0), form: Gable, pitch: 0.45, roof: slate, pane: [1.6, t * 0.55], every: 4.5, sill: t * 0.25 },
        PlantWhat::PaleFactory => Build { floor: 4.2, form: Flat, pitch: 0.0, roof: Ink::Tar, pane: [3.4, 2.5], every: 4.2, sill: 1.0 },
        PlantWhat::Shed => Build { floor: t.max(2.0), form: Gable, pitch: 0.12, roof: Ink::Tin, pane: [2.0, 1.0], every: 9.0, sill: t * 0.7 },
        PlantWhat::CleanHall => Build { floor: t.max(2.0), form: Flat, pitch: 0.0, roof: Ink::Limewash, pane: [2.4, 1.0], every: 12.0, sill: 1.2 },
        PlantWhat::Office => Build { floor: 3.2, form: if old { Hip } else { Flat }, pitch: 0.6, roof: if old { Ink::Slate } else { Ink::Tar }, pane: [1.3, 1.6], every: 2.6, sill: 0.9 },
        PlantWhat::Gatehouse => Build { floor: t.max(2.0), form: if old { Hip } else { Flat }, pitch: 0.7, roof: if old { Ink::Slate } else { Ink::Tar }, pane: PANE, every: 2.4, sill: 0.95 },
        PlantWhat::BoilerHouse => Build { floor: t.max(2.0), form: Gable, pitch: 0.5, roof: slate, pane: [1.2, 2.6], every: 3.6, sill: 1.6 },
        // An engine wants one tall room, and light for whoever oils it.
        _ => Build { floor: t.max(2.0), form: Gable, pitch: 0.8, roof: Ink::Slate, pane: [1.1, t * 0.5], every: 3.4, sill: t * 0.25 },
    };
    let (lo, hi) = (vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, t, d / 2.0));
    b.walls(lo, hi, p.wall);
    let along_x = matches!(how.form, Saw(_)) || w >= d;
    let half = 0.5 * if along_x { d } else { w };
    let rise = match how.form {
        Saw(teeth) => (w / teeth as f32 * 0.45).min(4.0),
        Flat => 0.9,
        _ => half * how.pitch,
    };
    let over = if b.far() || how.form == Flat { 0.0 } else { 0.3 };
    b.roof(vec3(lo.x, t, lo.z), vec3(hi.x, t, hi.z), Roof { form: how.form, rise, over, ends: over, along_x, ink: how.roof, gable: p.wall });

    let ink = glass(p.state);
    let floors = ((t / how.floor).round() as usize).max(1);
    let rows = Rows { floors, high: t / floors as f32, sill: how.sill, pane: how.pane, every: how.every, ink };
    let faces = walls(lo, hi);
    // Goods go in at the front: a wide door, more of them where lorries come.
    let docks = match p.what {
        PlantWhat::Shed | PlantWhat::CleanHall if p.decade >= 193 => (w / 14.0).floor().clamp(1.0, 12.0) as usize,
        PlantWhat::Office | PlantWhat::Gatehouse => 0,
        _ => 1,
    };
    for (i, wall) in faces.into_iter().enumerate() {
        if b.far() {
            // From afar the rows of a mill still tell it from a barn.
            if floors > 1 && wall.wide > 9.0 {
                b.bands(wall, floors, rows.high, rows.sill, rows.pane[1], ink);
            }
            continue;
        }
        let door = columns(wall.wide, rows.every, rows.pane[0]) / 2;
        b.windows(wall, rows, frame(p.wall), |column, floor| i == 0 && floor == 0 && docks > 0 && column == door && docks == 1);
    }
    if b.far() {
        return;
    }
    let front = faces[0];
    if docks == 1 {
        b.door(front, w * 0.5, [3.0_f32.min(w * 0.3), 3.0_f32.min(t * 0.75)], Ink::DarkTimber);
    }
    let lorries = if docks > 1 { docks } else { 0 };
    for i in 0..lorries {
        let u = w * (i as f32 + 0.5) / docks as f32;
        b.door(front, u, [3.2, 3.6_f32.min(t * 0.5)], Ink::Paint1);
        b.stand(front.at(u, 0.0, 0.8), 3.6, 1.6, 1.1, Ink::Concrete);
    }
    if docks == 0 {
        b.door(front, w * 0.5, [1.6, 2.3], Ink::Paint2);
    }
    match p.what {
        PlantWhat::Mill => {
            // The stair and its tank, which every mill of several floors has.
            b.stand(vec3(-w * 0.38, 0.0, d * 0.5 - 0.2), 4.0, 3.6, t + rise + 1.5, p.wall);
            if b.near() {
                b.pane(faces[1], d * 0.42, t - 1.4, [d * 0.16, 2.0], Ink::DarkTimber);
            }
        }
        PlantWhat::Shed => {
            // Lights in the roof, or the whole of it would be one bare sheet.
            let rows = if b.near() { (w / 9.0) as usize } else { (w / 16.0) as usize };
            for i in 0..rows {
                let x = w * ((i as f32 + 0.5) / rows as f32 - 0.5);
                for side in [-1.0, 1.0] {
                    let at = |u: f32, v: f32| vec3(x + u, t + rise * v + 0.12, side * half * (1.0 - v));
                    let mut face = [at(1.2, 0.3), at(-1.2, 0.3), at(-1.2, 0.7), at(1.2, 0.7)];
                    if side > 0.0 {
                        face.reverse();
                    }
                    if along_x {
                        b.face(&face, Ink::Glass);
                    }
                }
            }
        }
        PlantWhat::Hall if old => {
            // Smoke has to go somewhere: a raised strip along the ridge.
            let (long, turned) = if along_x { (w, 0.0) } else { (d, PI / 2.0) };
            b.put(vec3(0.0, t + rise - 0.6, 0.0), turned, |b| b.stand(vec3(0.0, 0.1, 0.0), long * 0.7, 2.0, 1.5, Ink::Slate));
        }
        PlantWhat::CleanHall => {
            for i in 0..4 {
                b.stand(vec3(w * (-0.3 + 0.2 * i as f32), t, d * 0.15), w * 0.08, d * 0.2, 2.2, Ink::Steel);
            }
        }
        PlantWhat::PaleFactory => {
            // One tall corner with the stair and the name.
            b.stand(vec3(w * 0.5 - 2.5, 0.0, -d * 0.5 + 2.0), 5.2, 4.4, t + 4.0, p.wall);
            b.stand(vec3(w * 0.5 - 2.5, t + 2.0, -d * 0.5 - 0.25), 3.6, 0.2, 1.2, Ink::Paint1);
        }
        _ => {}
    }
}
