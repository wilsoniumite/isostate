//! Whatever goes: on legs, wheels, rails and water. The front looks to -z, as everything
//! does, so a train is its pieces one behind the other.

use crate::blocks::*;
use crate::living;
use crate::mine::wheel;
use crate::{AnimalState, Ink, Load, PersonState, Vehicle, VehicleWhat};
use base::key_of;
use glam::{Vec3, vec3};

/// What a kind that has no block of its own is most like.
fn like(what: VehicleWhat) -> VehicleWhat {
    match what {
        VehicleWhat::SteamEngine | VehicleWhat::DieselEngine | VehicleWhat::ElectricEngine | VehicleWhat::BatteryEngine | VehicleWhat::PitEngine => VehicleWhat::Engine,
        VehicleWhat::BrakeVan | VehicleWhat::PitTub => VehicleWhat::Truck,
        VehicleWhat::Hauler => VehicleWhat::Lorry,
        VehicleWhat::PortableEngine => VehicleWhat::Tractor,
        VehicleWhat::Van => VehicleWhat::Car,
        VehicleWhat::Cab => VehicleWhat::Coach,
        VehicleWhat::NarrowBoat => VehicleWhat::Barge,
        VehicleWhat::Trawler | VehicleWhat::Tug => VehicleWhat::Smack,
        VehicleWhat::Tanker => VehicleWhat::MotorShip,
        other => other,
    }
}

/// Wide, long, tall.
pub(crate) fn size(v: &Vehicle) -> [f32; 3] {
    let late = v.decade >= 195;
    match like(v.what) {
        VehicleWhat::PackHorse => [1.2, 2.6, 2.2],
        VehicleWhat::Cart => [1.8, 5.2, 2.2],
        VehicleWhat::Wagon => [2.1, 8.0, 2.8],
        VehicleWhat::Coach => [2.0, 8.0, 2.8],
        VehicleWhat::Bicycle => [0.6, 1.8, 1.7],
        VehicleWhat::Car => if v.decade < 193 { [1.6, 3.6, 1.9] } else { [1.8, 4.4, 1.5] },
        VehicleWhat::Bus => if late { [2.5, 11.0, 3.2] } else { [2.2, 8.0, 3.9] },
        VehicleWhat::Lorry => match v.decade {
            0..193 => [2.1, 6.0, 2.6],
            193..197 => [2.4, 8.5, 3.0],
            _ => [2.5, 16.0, 4.0],
        },
        VehicleWhat::Tram => if late { [2.5, 26.0, 3.4] } else { [2.1, 9.0, 4.4] },
        VehicleWhat::Engine => match v.decade {
            0..185 => [2.4, 7.0, 4.0],
            185..193 => [2.7, 12.0, 4.1],
            _ => [2.8, 17.0, 4.1],
        },
        VehicleWhat::Truck => if late { [2.8, 14.0, 3.6] } else { [2.4, 6.0, 2.6] },
        VehicleWhat::Carriage => if late { [2.8, 23.0, 3.9] } else { [2.6, 13.0, 3.8] },
        VehicleWhat::Rowboat => [1.6, 4.5, 1.0],
        VehicleWhat::Barge => if late { [9.0, 60.0, 5.0] } else { [2.3, 20.0, 2.2] },
        VehicleWhat::Smack => [5.0, 18.0, 15.0],
        VehicleWhat::Sailer => [8.0, 32.0, 28.0],
        VehicleWhat::Steamer => [13.0, 90.0, 22.0],
        VehicleWhat::MotorShip => [18.0, 120.0, 24.0],
        VehicleWhat::ContainerShip => if v.decade >= 200 { [45.0, 300.0, 50.0] } else { [30.0, 200.0, 36.0] },
        VehicleWhat::Ferry => [18.0, 90.0, 20.0],
        VehicleWhat::Plough => [1.6, 6.0, 1.7],
        VehicleWhat::Reaper => [3.4, 6.0, 1.9],
        VehicleWhat::OxPlough => [2.4, 9.4, 1.8],
        VehicleWhat::Drill => [2.3, 5.4, 1.8],
        VehicleWhat::HarvestWagon => [2.9, 8.8, 3.6],
        VehicleWhat::Thresher => [2.0, 9.0, 3.3],
        VehicleWhat::Sprayer => [13.0, 5.2, 2.7],
        VehicleWhat::Tractor => if late { [2.5, 4.8, 3.0] } else { [1.9, 3.4, 2.0] },
        VehicleWhat::Combine => [6.0, 8.5, 3.9],
        VehicleWhat::Aeroplane => match v.decade {
            0..193 => [12.0, 9.0, 3.4],
            193..196 => [29.0, 20.0, 5.5],
            _ => [34.0, 38.0, 11.5],
        },
        // `like` gives none of the rest.
        _ => [2.5, 6.0, 3.0],
    }
}

pub(crate) fn make(b: &mut Blocks, v: &Vehicle, turn: u8) {
    let [w, l, t] = size(v);
    let paint = [Ink::Paint1, Ink::Paint2, Ink::Paint3, Ink::Limewash][turn as usize % 4];
    let (front, back) = (-l / 2.0, l / 2.0);
    let late = v.decade >= 195;
    match like(v.what) {
        VehicleWhat::PackHorse => {
            horse(b, 0.0, 0.0, turn);
            for x in [-0.45, 0.45] {
                b.cube(vec3(x - 0.22, 0.9, -0.4), vec3(x + 0.22, 1.5, 0.5), load_ink(v.load).unwrap_or(Ink::Straw));
            }
        }
        VehicleWhat::Cart => {
            horse(b, 0.0, front + 1.3, turn);
            shafts(b, w, front + 1.6, 0.0);
            bed(b, w, 0.0, back, 0.9, 0.5, Ink::Timber);
            axle(b, w, l * 0.27, 0.7);
            freight(b, v.load, w * 0.9, 0.1, back - 0.1, 1.0, 1.0, turn);
        }
        VehicleWhat::Wagon => {
            horse(b, -0.5, front + 1.3, turn);
            horse(b, 0.5, front + 1.3, turn + 1);
            shafts(b, w, front + 1.6, front + 3.3);
            bed(b, w, front + 3.2, back, 1.0, 0.6, Ink::Paint2);
            axle(b, w, front + 4.0, 0.5);
            axle(b, w, back - 1.0, 0.7);
            if v.load == Load::Empty || turn % 2 == 0 {
                freight(b, v.load, w * 0.9, front + 3.3, back - 0.1, 1.1, 1.1, turn);
            } else {
                // Under a cloth on hoops.
                b.roof(vec3(-w * 0.48, 1.5, front + 3.3), vec3(w * 0.48, 1.5, back - 0.1), Roof { form: RoofForm::Barrel, rise: t - 1.5, over: 0.0, ends: 0.0, along_x: false, ink: Ink::Limewash, gable: Ink::Straw });
            }
        }
        VehicleWhat::Coach => {
            for (x, z) in [(-0.5, 1.2), (0.5, 1.2), (-0.5, 3.4), (0.5, 3.4)] {
                if z < 2.0 || turn % 2 == 0 {
                    horse(b, x, front + z, turn);
                }
            }
            let body = (vec3(-w * 0.42, 0.8, back - 3.0), vec3(w * 0.42, t - 0.3, back - 0.4));
            b.cube(body.0, body.1, Ink::Paint1);
            glazed(b, body.0, body.1, 0.5, 0.35, 2);
            b.stand(vec3(0.0, 1.5, back - 3.3), w * 0.7, 0.6, 0.5, Ink::DarkTimber);
            axle(b, w, back - 3.0, 0.5);
            axle(b, w, back - 0.8, 0.7);
        }
        VehicleWhat::Bicycle => {
            for z in [front + 0.35, back - 0.35] {
                wheel(b, vec3(0.0, 0.35, z), 0.33, 0.06, Ink::Iron);
            }
            b.bar(vec3(0.0, 0.35, front + 0.35), vec3(0.0, 0.8, 0.1), 0.06, Ink::Paint1);
            b.bar(vec3(0.0, 0.8, 0.1), vec3(0.0, 0.35, back - 0.35), 0.06, Ink::Paint1);
            b.put(vec3(0.0, 0.25, 0.15), 0.0, |b| living::person(b, if late { 3 } else { 2 }, PersonState::Walking, turn));
        }
        VehicleWhat::Car => {
            let floor = 0.35;
            if v.decade < 193 {
                b.cube(vec3(-w * 0.4, floor, front + 0.2), vec3(w * 0.4, 1.0, back), Ink::Coal);
                b.cube(vec3(-w * 0.42, 1.0, -0.4), vec3(w * 0.42, t, back - 0.1), Ink::DarkHide);
                glazed(b, vec3(-w * 0.42, 1.0, -0.4), vec3(w * 0.42, t, back - 0.1), 0.2, 0.5, 2);
            } else {
                let paint = [Ink::Paint1, Ink::Paint2, Ink::Paint3, Ink::Limewash, Ink::Steel, Ink::Coal, Ink::Tin, Ink::Paint1][turn as usize % 8];
                b.cube(vec3(-w / 2.0, floor, front), vec3(w / 2.0, 0.85, back), paint);
                // The cabin leans in on all sides, and lately it reaches the tail.
                let (z0, z1) = (front + l * 0.28, if v.decade >= 200 { back - 0.2 } else { back - l * 0.2 });
                let below = [vec3(-w * 0.47, 0.85, z1), vec3(w * 0.47, 0.85, z1), vec3(w * 0.47, 0.85, z0), vec3(-w * 0.47, 0.85, z0)];
                let above = [vec3(-w * 0.38, t, z1 - 0.35), vec3(w * 0.38, t, z1 - 0.35), vec3(w * 0.38, t, z0 + 0.6), vec3(-w * 0.38, t, z0 + 0.6)];
                b.block(below, above, Ink::Glass, false);
                b.face(&above.map(|p| p + Vec3::Y * 0.02), paint);
            }
            axle(b, w, front + l * 0.18, 0.33);
            axle(b, w, back - l * 0.18, 0.33);
        }
        VehicleWhat::Bus => {
            let (lo, hi) = (vec3(-w / 2.0, 0.45, front), vec3(w / 2.0, t, back));
            b.cube(lo, hi, if v.decade < 195 { Ink::Paint2 } else { paint });
            glazed(b, lo, hi, if late { 0.8 } else { 0.6 }, 0.8, (l / 1.6) as usize);
            if !late {
                glazed(b, lo, hi, 2.2, 0.7, (l / 1.6) as usize);
            }
            axle(b, w, front + l * 0.2, 0.5);
            axle(b, w, back - l * 0.22, 0.5);
        }
        VehicleWhat::Lorry => {
            let nose = if v.decade < 197 { l * 0.32 } else { 2.3 };
            let cab = (vec3(-w / 2.0, 0.6, front), vec3(w / 2.0, if v.decade < 193 { t } else { t * 0.8 }, front + nose));
            // A lorry that needs nobody has no window to look out of.
            b.cube(cab.0, cab.1, paint);
            if v.decade < 203 {
                glazed(b, cab.0, cab.1, (cab.1.y - 0.6) * 0.5, (cab.1.y - 0.6) * 0.35, 1);
            }
            bed(b, w, front + nose + 0.2, back, 0.8, if v.load == Load::Empty { 0.6 } else { 0.4 }, Ink::DarkTimber);
            if v.decade >= 197 && matches!(v.load, Load::Empty | Load::Sacks | Load::Crates | Load::Barrels) {
                b.cube(vec3(-w / 2.0, 1.0, front + nose + 0.4), vec3(w / 2.0, t, back), Ink::Limewash);
            } else {
                freight(b, v.load, w * 0.94, front + nose + 0.3, back - 0.1, 1.0, t - 1.2, turn);
            }
            axle(b, w, front + 1.1, 0.5);
            axle(b, w, back - 1.3, 0.5);
            if l > 12.0 {
                axle(b, w, back - 2.6, 0.5);
                axle(b, w, front + 3.8, 0.5);
            }
        }
        VehicleWhat::Tram => {
            let (lo, hi) = (vec3(-w / 2.0, 0.5, front), vec3(w / 2.0, t - 0.4, back));
            b.cube(lo, hi, paint);
            glazed(b, lo, hi, 0.8, 0.9, (l / 1.5) as usize);
            if !late {
                glazed(b, lo, hi, 2.4, 0.8, (l / 1.5) as usize);
            }
            // The pole to the wire; before that a horse.
            if v.decade >= 189 {
                b.bar(vec3(0.0, t - 0.4, 0.0), vec3(0.0, t + 1.4, l * 0.18), BAR, Ink::Iron);
            } else {
                horse(b, 0.0, front - 1.4, turn);
            }
            for z in [front + l * 0.25, back - l * 0.25] {
                axle(b, w * 0.8, z, 0.4);
            }
        }
        VehicleWhat::Engine => engine(b, v.decade, [w, l, t], turn),
        VehicleWhat::Truck => truck(b, v, [w, l, t], turn),
        VehicleWhat::Carriage => {
            let (lo, hi) = (vec3(-w / 2.0, 1.0, front + 0.2), vec3(w / 2.0, t - 0.4, back - 0.2));
            let ink = if v.decade < 193 { Ink::DarkBrick } else { paint };
            b.cube(lo, hi, ink);
            glazed(b, lo, hi, 1.1, 0.9, (l / 1.8) as usize);
            b.roof(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, hi.z), Roof { form: RoofForm::Barrel, rise: 0.4, over: 0.0, ends: 0.0, along_x: false, ink: Ink::Slate, gable: ink });
            bogies(b, w, l);
        }
        VehicleWhat::Rowboat => {
            hull(b, w, l, 0.0, 0.7, Ink::Timber, Ink::DarkTimber);
            b.put(vec3(0.0, 0.1, 0.3), 0.0, |b| living::person(b, 0, PersonState::Working, turn));
            for x in [-1.0, 1.0] {
                b.bar(vec3(x * w * 0.3, 0.8, 0.0), vec3(x * w * 1.3, 0.1, 0.4), 0.07, Ink::Timber);
            }
        }
        VehicleWhat::Barge => {
            let side = if late { 2.4 } else { 1.2 };
            hull(b, w, l, 0.0, side, if late { Ink::Rust } else { paint }, Ink::DarkTimber);
            let cabin = l * if late { 0.12 } else { 0.18 };
            b.cube(vec3(-w * 0.4, side, back - cabin - 1.0), vec3(w * 0.4, t, back - 1.0), Ink::Paint2);
            glazed(b, vec3(-w * 0.4, side, back - cabin - 1.0), vec3(w * 0.4, t, back - 1.0), (t - side) * 0.35, (t - side) * 0.35, 3);
            freight(b, v.load, w * 0.8, front + l * 0.14, back - cabin - 1.6, side, t * 0.4, turn);
        }
        VehicleWhat::Smack => sailing(b, [w, l, t], 1, turn),
        VehicleWhat::Sailer => sailing(b, [w, l, t], if turn % 2 == 0 { 3 } else { 2 }, turn),
        VehicleWhat::Steamer => {
            let deck = t * 0.32;
            hull(b, w, l, 0.0, deck, Ink::Coal, Ink::Timber);
            house_on_deck(b, w, vec3(0.0, deck, 0.0), l * 0.22, t * 0.28, 2);
            b.drum(vec3(0.0, deck + t * 0.28, l * 0.03), w * 0.28, w * 0.26, t * 0.36, b.sides(9), Ink::Paint1, Some(Ink::Coal));
            for z in [-0.32, 0.32] {
                b.bar(vec3(0.0, deck, z * l), vec3(0.0, t * 1.05, z * l), 0.5, Ink::Timber);
            }
            freight(b, v.load, w * 0.6, front + l * 0.14, front + l * 0.34, deck, 2.0, turn);
        }
        VehicleWhat::MotorShip => {
            let deck = t * 0.35;
            hull(b, w, l, 0.0, deck, Ink::Rust, Ink::Paint2);
            house_on_deck(b, w, vec3(0.0, deck, l * 0.34), l * 0.12, t * 0.5, 4);
            b.stand(vec3(0.0, deck + t * 0.5, l * 0.38), w * 0.25, w * 0.35, t * 0.15, Ink::Paint1);
            if v.load == Load::Liquid {
                b.bar(vec3(0.0, deck + 1.0, front + l * 0.12), vec3(0.0, deck + 1.0, l * 0.26), 0.9, Ink::Paint1);
            } else {
                for i in 0..4 {
                    b.stand(vec3(0.0, deck, l * (-0.34 + 0.15 * i as f32)), w * 0.6, l * 0.1, 1.6, Ink::Tin);
                }
                b.bar(vec3(0.0, deck, -l * 0.1), vec3(0.0, t, -l * 0.1), 0.8, Ink::Paint3);
            }
        }
        VehicleWhat::ContainerShip => {
            let deck = t * 0.42;
            hull(b, w, l, 0.0, deck, paint, Ink::Rust);
            let rows = if b.far() { 5 } else { 12 };
            for i in 0..rows {
                let z = front + l * (0.1 + 0.66 * i as f32 / rows as f32);
                let up = t * (0.24 + 0.06 * ((i * 5 + turn as usize) % 4) as f32);
                let across = if b.near() { 4 } else { 1 };
                for j in 0..across {
                    let x = w * 0.92 * ((j as f32 + 0.5) / across as f32 - 0.5);
                    b.stand(vec3(x, deck, z + l * 0.025), w * 0.9 / across as f32, l * 0.66 / rows as f32 * 0.86, up, box_ink(i + j * 3 + turn as usize));
                }
            }
            house_on_deck(b, w, vec3(0.0, deck, l * 0.36), l * 0.05, t * 0.52, 8);
        }
        VehicleWhat::Ferry => {
            let deck = t * 0.35;
            hull(b, w, l, 0.0, deck, Ink::Limewash, Ink::Tar);
            house_on_deck(b, w, vec3(0.0, deck, 0.0), l * 0.7, t * 0.4, 3);
            b.stand(vec3(0.0, deck + t * 0.4, l * 0.12), w * 0.3, w * 0.4, t * 0.22, Ink::Paint1);
        }
        VehicleWhat::Plough => {
            horse(b, -0.45, front + 1.3, turn);
            horse(b, 0.45, front + 1.3, turn + 1);
            b.bar(vec3(0.0, 0.7, front + 2.4), vec3(0.0, 0.2, 1.2), BAR, Ink::Timber);
            b.bar(vec3(0.0, 0.2, 1.2), vec3(0.0, 1.0, 2.2), BAR, Ink::Timber);
            b.stand(vec3(0.0, 0.0, 1.1), 0.35, 0.8, 0.35, Ink::Iron);
            b.put(vec3(0.0, 0.0, back - 0.3), 0.0, |b| living::person(b, 1, PersonState::Working, turn));
        }
        VehicleWhat::Reaper => {
            horse(b, -0.45, front + 1.3, turn);
            horse(b, 0.45, front + 1.3, turn + 1);
            b.cube(vec3(-0.6, 0.6, 0.0), vec3(0.6, 1.2, 1.6), Ink::Paint1);
            axle(b, 1.6, 0.8, 0.6);
            b.stand(vec3(w * 0.35, 0.0, 1.0), w * 0.6, 0.8, 0.25, Ink::Iron);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + turn as f32 * 0.2;
                b.bar(vec3(w * 0.35, 1.0, 1.0), vec3(w * 0.35, 1.0 + a.sin() * 0.9, 1.0 + a.cos() * 0.9), BAR, Ink::Timber);
            }
        }
        VehicleWhat::Tractor => {
            b.cube(vec3(-w * 0.22, 0.7, front), vec3(w * 0.22, t * 0.62, l * 0.1), if late { Ink::Paint2 } else { Ink::Paint1 });
            if late && v.decade < 203 {
                b.cube(vec3(-w * 0.32, t * 0.45, l * 0.02), vec3(w * 0.32, t, back - 0.5), Ink::Glass);
            } else if v.decade < 203 {
                b.put(vec3(0.0, 0.5, back - 0.9), 0.0, |b| living::person(b, 2, PersonState::Working, turn));
            }
            b.bar(vec3(w * 0.15, t * 0.62, front + 0.8), vec3(w * 0.15, t * 0.95, front + 0.8), BAR, Ink::Iron);
            axle(b, w * 0.8, front + 0.6, t * 0.18);
            axle(b, w, back - 0.9, t * 0.32);
        }
        VehicleWhat::Combine => {
            b.cube(vec3(-w * 0.27, 0.8, front + 2.4), vec3(w * 0.27, t * 0.9, back), Ink::Paint3);
            if v.decade < 203 {
                b.cube(vec3(-w * 0.18, t * 0.5, front + 1.4), vec3(w * 0.18, t, front + 2.6), Ink::Glass);
            }
            b.cube(vec3(-w / 2.0, 0.2, front), vec3(w / 2.0, 1.1, front + 1.4), Ink::Paint1);
            axle(b, w * 0.62, front + 3.4, 0.9);
            axle(b, w * 0.5, back - 1.2, 0.55);
        }
        VehicleWhat::Aeroplane => aeroplane(b, v.decade, [w, l, t], paint),
        // `like` gives none of the rest.
        _ => {}
    }
}

/// Two wings one over the other, then one with a motor on either side, then wings that lean
/// back with jets under them.
fn aeroplane(b: &mut Blocks, decade: u8, [w, l, t]: [f32; 3], paint: Ink) {
    let (front, back) = (-l / 2.0, l / 2.0);
    let (cloth, jet) = (decade < 193, decade >= 196);
    let skin = if cloth { Ink::Cloth3 } else { Ink::Limewash };
    let thick = if cloth { 1.0 } else { l * 0.1 };
    let body = t * if jet { 0.36 } else { 0.45 };
    b.bar(vec3(0.0, body, front + thick * 0.5), vec3(0.0, body, back - l * 0.06), thick, skin);
    b.bar(vec3(0.0, body - thick * 0.05, front), vec3(0.0, body - thick * 0.05, front + thick * 0.5), thick * 0.7, if cloth { Ink::Iron } else { skin });
    if !cloth && !b.far() {
        glazed(b, vec3(-thick / 2.0, body - thick / 2.0, front + l * 0.1), vec3(thick / 2.0, body + thick / 2.0, back - l * 0.2), thick * 0.5, thick * 0.2, (l / 2.0) as usize);
    }

    let root = l * if jet { 0.2 } else { 0.17 };
    let lean = if jet { w * 0.25 } else { 0.0 };
    let wings: &[f32] = if cloth { &[0.0, 1.5] } else { &[0.0] };
    for up in wings {
        let low = body - thick * 0.35 + up;
        for side in [-1.0_f32, 1.0] {
            let at = |out: f32, z: f32| vec3(out * side * w / 2.0, low + out * 0.5, z);
            let mut wing = [at(0.0, root * 0.5), at(1.0, lean + root * 0.25), at(1.0, lean - root * 0.1), at(0.0, -root * 0.5)];
            if side < 0.0 { wing.reverse(); }
            b.plate(wing, (thick * 0.12).max(0.1), skin);
        }
    }
    for side in [-1.0, 1.0] {
        let x = side * w * 0.17;
        if cloth {
            b.bar(vec3(x * 2.0, body - thick * 0.35, 0.0), vec3(x * 2.0, body - thick * 0.35 + 1.7, 0.0), BAR, Ink::Timber);
        } else {
            let (y, z, long) = if jet { (body - thick * 0.75, lean * 0.3 - root * 0.4, 3.4) } else { (body - thick * 0.2, -root * 0.6, 3.0) };
            b.bar(vec3(x, y, z - long * 0.4), vec3(x, y, z + long * 0.6), if jet { 1.5 } else { 1.0 }, Ink::Steel);
        }
        b.bar(vec3(side * w * 0.07, 0.0, l * 0.04), vec3(side * w * 0.07, body - thick * 0.3, l * 0.04), 0.3, Ink::Coal);
    }
    // The third wheel is at the tail of the old ones and under the nose of the late ones.
    let third = if jet { front + l * 0.14 } else { back - l * 0.1 };
    b.bar(vec3(0.0, if jet { 0.0 } else { body * 0.5 }, third), vec3(0.0, body, third), 0.25, Ink::Coal);
    b.cube(vec3(-0.12, body, back - l * 0.16), vec3(0.12, t, back - l * 0.03), paint);
    b.cube(vec3(-w * 0.17, body + thick * 0.3, back - l * 0.13), vec3(w * 0.17, body + thick * 0.3 + 0.12, back - l * 0.05), skin);
}

/// Steam while a boiler is what drives it, then a plain box with a window at each end.
fn engine(b: &mut Blocks, decade: u8, [w, l, t]: [f32; 3], turn: u8) {
    let (front, back) = (-l / 2.0, l / 2.0);
    let paint = [Ink::Paint1, Ink::DarkBrick, Ink::Coal, Ink::Paint2][turn as usize % 4];
    if decade < 195 {
        let boiler = l * if decade < 185 { 0.6 } else { 0.5 };
        let thick = w * if decade < 185 { 0.45 } else { 0.6 };
        b.cube(vec3(-w * 0.45, 0.8, front), vec3(w * 0.45, 1.15, back), Ink::Paint2);
        b.bar(vec3(0.0, 1.2 + thick / 2.0, front + 0.3), vec3(0.0, 1.2 + thick / 2.0, front + 0.3 + boiler), thick, paint);
        b.drum(vec3(0.0, 1.1 + thick, front + 0.9), 0.55, 0.65, (t - 1.1 - thick).max(0.6), b.sides(8), Ink::Coal, Some(Ink::Smoke));
        b.drum(vec3(0.0, 1.1 + thick, front + boiler * 0.65), 0.6, 0.4, 0.55, 6, Ink::Straw, Some(Ink::Straw));
        // The driver stood in the rain at first.
        if decade >= 184 {
            let cab = (vec3(-w * 0.46, 1.1, front + boiler + 0.3), vec3(w * 0.46, t - 0.3, front + boiler + 2.2));
            b.cube(cab.0, cab.1, paint);
            glazed(b, cab.0, cab.1, 1.2, 0.7, 1);
        }
        b.cube(vec3(-w * 0.44, 1.1, back - l * 0.24), vec3(w * 0.44, 2.4, back), paint);
        b.cube(vec3(-w * 0.36, 2.4, back - l * 0.22), vec3(w * 0.36, 2.7, back - 0.2), Ink::Coal);
        let wheels = if decade < 185 { 2 } else if decade < 193 { 3 } else { 5 };
        for i in 0..wheels {
            axle(b, w * 0.85, front + 1.4 + (boiler + 0.6) * i as f32 / wheels as f32, if decade < 185 { 0.65 } else { 0.85 });
        }
        for z in [back - 0.7, back - l * 0.2] {
            axle(b, w * 0.85, z, 0.5);
        }
    } else {
        let (lo, hi) = (vec3(-w / 2.0, 1.0, front), vec3(w / 2.0, t - 0.2, back));
        b.cube(lo, hi, if decade < 200 { paint } else { Ink::Limewash });
        glazed(b, lo, hi, 1.5, 0.8, 2);
        if !b.far() {
            for x in [-1.0, 1.0] {
                b.cube(vec3(x * w * 0.5 - 0.04, 1.6, front + 2.0), vec3(x * w * 0.5 + 0.04, 2.0, back - 2.0), Ink::Paint3);
            }
        }
        if turn % 2 == 0 && decade >= 196 {
            // An arm to the wire above.
            b.bar(vec3(0.0, t - 0.2, 1.0), vec3(0.0, t + 0.7, 0.0), BAR, Ink::Iron);
            b.bar(vec3(-0.8, t + 0.7, 0.0), vec3(0.8, t + 0.7, 0.0), BAR, Ink::Iron);
        }
        bogies(b, w, l);
    }
}

fn truck(b: &mut Blocks, v: &Vehicle, [w, l, t]: [f32; 3], turn: u8) {
    let (front, back) = (-l / 2.0 + 0.2, l / 2.0 - 0.2);
    let floor = 1.05;
    b.cube(vec3(-w * 0.46, 0.8, front), vec3(w * 0.46, floor, back), Ink::Iron);
    match v.load {
        Load::Liquid => b.bar(vec3(0.0, floor + t * 0.3, front + 0.2), vec3(0.0, floor + t * 0.3, back - 0.2), t * 0.55, Ink::Tin),
        Load::Containers => {
            for i in 0..2 {
                let z = front + (back - front) * (0.02 + 0.5 * i as f32);
                b.cube(vec3(-w * 0.45, floor, z), vec3(w * 0.45, floor + 2.5, z + (back - front) * 0.46), box_ink(turn as usize * 3 + i));
            }
        }
        Load::Sacks | Load::Barrels | Load::Animals | Load::Crates => {
            // A closed van.
            let (lo, hi) = (vec3(-w / 2.0, floor, front), vec3(w / 2.0, t, back));
            let ink = if v.load == Load::Animals { Ink::Timber } else { Ink::DarkBrick };
            b.cube(lo, hi, ink);
            b.roof(vec3(lo.x, t, lo.z), vec3(hi.x, t, hi.z), Roof { form: RoofForm::Barrel, rise: 0.3, over: 0.0, ends: 0.0, along_x: false, ink: Ink::Slate, gable: ink });
        }
        _ => {
            bed(b, w, front, back, floor, if v.load == Load::Timber || v.load == Load::Cars { 0.2 } else { t - floor - 0.3 }, if v.decade < 195 { Ink::DarkTimber } else { Ink::Rust });
            freight(b, v.load, w * 0.88, front + 0.15, back - 0.15, floor + if v.load == Load::Timber || v.load == Load::Cars { 0.2 } else { t - floor - 0.8 }, 0.9, turn);
        }
    }
    if l > 10.0 {
        bogies(b, w, l);
    } else {
        axle(b, w * 0.85, front + 1.1, 0.45);
        axle(b, w * 0.85, back - 1.1, 0.45);
    }
}

// ---------------------------------------------------------------------------- parts

fn horse(b: &mut Blocks, x: f32, z: f32, turn: u8) {
    b.put(vec3(x, 0.0, z), 0.0, |b| living::animal(b, key_of("horses"), AnimalState::Walking, turn));
}

fn shafts(b: &mut Blocks, w: f32, from: f32, to: f32) {
    for x in [-0.35, 0.35] {
        b.bar(vec3(x * w, 0.95, from), vec3(x * w, 0.95, to.max(from + 0.5)), BAR, Ink::Timber);
    }
}

/// Two wheels and what joins them.
fn axle(b: &mut Blocks, w: f32, z: f32, r: f32) {
    if b.far() {
        b.cube(vec3(-w / 2.0, 0.0, z - r), vec3(w / 2.0, r, z + r), Ink::Coal);
        return;
    }
    for x in [-1.0, 1.0] {
        let hub = vec3(x * w * 0.5, r, z);
        // A disc on its edge, as thick as a tyre.
        let n = b.sides(10);
        b.put(hub, 0.0, |b| {
            for i in 0..n {
                let a = |i: usize| i as f32 / n as f32 * std::f32::consts::TAU;
                let at = |i: usize, x: f32| vec3(x, a(i).sin() * r, a(i).cos() * r);
                b.face(&[at(i, -0.1), at(i, 0.1), at(i + 1, 0.1), at(i + 1, -0.1)], Ink::Coal);
                b.face(&[vec3(x * 0.1, 0.0, 0.0), if x > 0.0 { at(i + 1, 0.1) } else { at(i, -0.1) }, if x > 0.0 { at(i, 0.1) } else { at(i + 1, -0.1) }], Ink::Iron);
            }
        });
    }
}

fn bogies(b: &mut Blocks, w: f32, l: f32) {
    for z in [-l * 0.36, l * 0.36] {
        b.cube(vec3(-w * 0.4, 0.45, z - 1.4), vec3(w * 0.4, 1.0, z + 1.4), Ink::Iron);
        for by in [-0.9, 0.9] {
            axle(b, w * 0.8, z + by, 0.45);
        }
    }
}

/// An open box to load.
fn bed(b: &mut Blocks, w: f32, from: f32, to: f32, floor: f32, side: f32, ink: Ink) {
    b.cube(vec3(-w / 2.0, floor - 0.2, from), vec3(w / 2.0, floor, to), ink);
    if b.far() {
        b.cube(vec3(-w / 2.0, floor, from), vec3(w / 2.0, floor + side * 0.8, to), ink);
        return;
    }
    let t = 0.08;
    for (x0, x1, z0, z1) in [(-w / 2.0, -w / 2.0 + t, from, to), (w / 2.0 - t, w / 2.0, from, to), (-w / 2.0, w / 2.0, from, from + t), (-w / 2.0, w / 2.0, to - t, to)] {
        b.cube(vec3(x0, floor, z0), vec3(x1, floor + side, z1), ink);
    }
}

/// Panes along the two long sides and across the front.
fn glazed(b: &mut Blocks, lo: Vec3, hi: Vec3, sill: f32, high: f32, many: usize) {
    let [front, right, _, left] = walls(lo, hi);
    b.pane(front, front.wide * 0.12, sill, [front.wide * 0.76, high], Ink::Glass);
    let many = if b.far() { 1 } else { many.max(1) };
    for wall in [right, left] {
        for i in 0..many {
            let step = wall.wide / many as f32;
            b.pane(wall, step * (i as f32 + 0.12), sill, [step * 0.76, high], Ink::Glass);
        }
    }
}

/// A hull, sharp at the bow, a little narrower at the stern.
fn hull(b: &mut Blocks, w: f32, l: f32, low: f32, high: f32, side: Ink, deck: Ink) {
    let outline = [[-0.38, 0.5], [0.38, 0.5], [0.5, 0.3], [0.5, -0.18], [0.3, -0.38], [0.0, -0.5], [-0.3, -0.38], [-0.5, -0.18], [-0.5, 0.3]].map(|p| [p[0] * w * 0.94, p[1] * l * 0.96]);
    b.prism(&outline, low, high, 1.06, side, deck);
}

fn house_on_deck(b: &mut Blocks, w: f32, foot: Vec3, long: f32, high: f32, floors: usize) {
    let half = vec3(w * 0.38, 0.0, long / 2.0);
    let (lo, hi) = (foot - half, foot + half + Vec3::Y * high);
    b.cube(lo, hi, Ink::Limewash);
    let step = high / floors.max(1) as f32;
    let rows = if b.far() { 1 } else { floors };
    for floor in 0..rows {
        glazed(b, lo + Vec3::Y * step * floor as f32, hi, step * 0.35, step * 0.4, (long / 3.0) as usize);
    }
}

fn sailing(b: &mut Blocks, [w, l, t]: [f32; 3], masts: usize, turn: u8) {
    let deck = t * 0.13 + 0.6;
    hull(b, w, l, 0.0, deck, if masts == 1 { Ink::Timber } else { Ink::DarkTimber }, Ink::Timber);
    b.bar(vec3(0.0, deck, -l * 0.44), vec3(0.0, deck + t * 0.08, -l * 0.6), 0.3, Ink::Timber);
    for i in 0..masts {
        let z = if masts == 1 { -l * 0.05 } else { l * (-0.28 + 0.56 * i as f32 / (masts - 1) as f32) };
        let top = t * if i == masts / 2 { 1.0 } else { 0.86 };
        b.bar(vec3(0.0, deck, z), vec3(0.0, top, z), 0.35, Ink::Timber);
        if masts == 1 {
            // One sail along the boat, and a small one before the mast.
            b.plate([vec3(0.0, deck + 1.0, z + 0.3), vec3(0.0, deck + 1.2, l * 0.42), vec3(0.0, top * 0.72, l * 0.3), vec3(0.0, top * 0.9, z + 0.3)], 0.08, Ink::Rust);
            b.plate([vec3(0.0, deck + 0.8, -l * 0.55), vec3(0.0, deck + 1.0, z - 0.4), vec3(0.0, top * 0.8, z - 0.3), vec3(0.0, top * 0.8, z - 0.5)], 0.08, Ink::Limewash);
        } else {
            let sails = if b.far() { 1 } else { 3 };
            for j in 0..sails {
                let (y0, y1) = (deck + 1.5 + (top - deck - 2.5) * j as f32 / sails as f32, deck + 1.2 + (top - deck - 2.5) * (j + 1) as f32 / sails as f32);
                let half = w * (0.95 - 0.18 * j as f32);
                let belly = 0.5 + 0.05 * turn as f32;
                b.plate([vec3(half, y0, z - 0.4), vec3(-half, y0, z - 0.4), vec3(-half * 0.85, y1, z - 0.3 - belly * 0.2), vec3(half * 0.85, y1, z - 0.3 - belly * 0.2)], 0.1, Ink::Limewash);
            }
        }
    }
}

/// What lies in an open bed: heaped, stacked or standing.
#[allow(clippy::too_many_arguments)]
fn freight(b: &mut Blocks, load: Load, w: f32, from: f32, to: f32, floor: f32, high: f32, turn: u8) {
    let (long, middle) = (to - from, (from + to) / 2.0);
    if long <= 0.2 || w <= 0.1 {
        return;
    }
    let Some(ink) = load_ink(load) else { return };
    match load {
        Load::Empty | Load::Coal | Load::Ore | Load::Stone => {
            let below = [vec3(-w / 2.0, floor, to), vec3(w / 2.0, floor, to), vec3(w / 2.0, floor, from), vec3(-w / 2.0, floor, from)];
            b.block(below, below.map(|p| vec3(p.x * 0.45, floor + high * 0.75, middle + (p.z - middle) * 0.75)), ink, false);
        }
        Load::Timber => {
            for (row, logs) in [(0, 3), (1, 2)] {
                for i in 0..logs {
                    let x = (i as f32 - (logs - 1) as f32 / 2.0) * w / 3.2;
                    let y = floor + w * 0.15 + w * 0.27 * row as f32;
                    b.bar(vec3(x, y, from), vec3(x, y, to), w * 0.28, ink);
                }
            }
        }
        Load::Liquid => b.bar(vec3(0.0, floor + high * 0.45, from), vec3(0.0, floor + high * 0.45, to), high.min(w) * 0.85, ink),
        Load::Animals => {
            for i in 0..((long / 1.1) as usize).min(6) {
                let z = from + 0.6 + 1.1 * i as f32;
                b.put(vec3(if i % 2 == 0 { -w * 0.2 } else { w * 0.2 }, floor, z), 0.0, |b| living::animal(b, key_of("sheep"), AnimalState::Standing, turn));
            }
        }
        Load::Cars => {
            for i in 0..((long / 4.8) as usize).max(1) {
                let z = from + 2.4 + 4.8 * i as f32;
                let car = Vehicle { what: VehicleWhat::Car, decade: 198, load: Load::Empty };
                b.put(vec3(0.0, floor, z), 0.0, |b| make(b, &car, turn.wrapping_add(i as u8 * 3) % 8));
            }
        }
        Load::Sacks | Load::Barrels | Load::Crates | Load::Containers => {
            let each = match load { Load::Containers => 6.2, Load::Crates => 1.3, _ => 0.95 };
            let many = if b.far() { 1 } else { ((long / each) as usize).clamp(1, 16) };
            let step = long / many as f32;
            for i in 0..many {
                let z = from + step * (i as f32 + 0.5);
                let up = high * (0.7 + 0.1 * ((i + turn as usize) % 4) as f32);
                match load {
                    Load::Barrels if !b.far() => for x in [-0.25, 0.25] { b.drum(vec3(x * w, floor, z), w * 0.42, w * 0.42, up.min(1.0), 7, ink, Some(Ink::DarkTimber)); },
                    Load::Containers => b.stand(vec3(0.0, floor, z), w, step * 0.96, up.max(2.4), box_ink(i + turn as usize)),
                    _ => b.stand(vec3(0.0, floor, z), w * 0.86, step * 0.88, up, ink),
                }
            }
        }
    }
}

fn load_ink(load: Load) -> Option<Ink> {
    Some(match load {
        Load::Empty => return None,
        Load::Coal => Ink::Coal,
        Load::Ore => Ink::Ore,
        Load::Stone => Ink::GreyStone,
        Load::Timber => Ink::Bark,
        Load::Sacks => Ink::Straw,
        Load::Barrels => Ink::Timber,
        Load::Animals => Ink::WhiteHide,
        Load::Liquid => Ink::Steel,
        Load::Crates => Ink::Timber,
        Load::Cars => Ink::Paint1,
        Load::Containers => Ink::Paint2,
    })
}

fn box_ink(n: usize) -> Ink { [Ink::Paint1, Ink::Paint2, Ink::Paint3, Ink::Rust, Ink::Limewash, Ink::Steel][n % 6] }
