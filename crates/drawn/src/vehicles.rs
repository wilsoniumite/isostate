//! Whatever goes. Lorries, cars and tractors by the rung of their ladder, engines by what drives
//! them, wagons by what is in them.
//!
//! Carts, coaches, boats, ships, trams and buses were coarser in the earlier version than the
//! stand-ins, or not there at all, so those stay. Only their horses are changed for drawn ones.

use crate::houses::level;
use crate::living;
use crate::old::colour::{pick, shade};
use crate::old::farm_ages::{FarmMachine, Machine, farm_machine};
use crate::old::trains::{self, Cargo, Engine, Traction, Wagon, WagonKind, What, carriage};
use crate::old::vehicles::{Car, CarGood, Load as Lies, Lorry, LorryRung, Stuff, Tractor, TractorRung, car, lorry, tractor};
use crate::old::works::diggers::{self, Rig};
use crate::old::{MeshBuf, Seed, Site};
use crate::stuff::palette;
use crate::taken::Taking;
use base::key_of;
use glam::{Quat, Vec3};
use kit::{AnimalState, Detail, Dye, Ink, Kit, Load, Mesh, Piece, PieceWhat, Plain, Vehicle, VehicleWhat};

fn seed(turn: u8) -> Seed { Seed::of(71 + u32::from(turn) * 3) }

/// How wide and how long a vehicle is that is drawn here. A train is its pieces one behind the
/// other, so whoever puts one together has to know.
pub(crate) fn size(v: &Vehicle) -> Option<[f32; 2]> {
    let m = make(v, 0, Detail::Usual)?;
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in &m.points { for (k, c) in [p[0], p[2]].into_iter().enumerate() { lo[k] = lo[k].min(c); hi[k] = hi[k].max(c); } }
    // From coupling to coupling, with the gap between two of them.
    let gap = if is_rail(v.what) { 0.35 } else { 0.0 };
    Some([hi[0] - lo[0], (hi[1].max(-lo[1])) * 2.0 + gap])
}

fn is_rail(what: VehicleWhat) -> bool {
    use VehicleWhat::*;
    matches!(what, Engine | SteamEngine | DieselEngine | ElectricEngine | BatteryEngine | Truck | BrakeVan | Carriage | PitEngine | PitTub)
}

pub(crate) fn make(v: &Vehicle, turn: u8, detail: Detail) -> Option<Mesh> {
    use VehicleWhat::*;
    let year = i32::from(v.decade) * 10 + 5;
    match v.what {
        PackHorse | Cart | Wagon | Coach | Plough => return Some(with_horses(v, turn, detail)),
        Tram if v.decade < 189 => return Some(with_horses(v, turn, detail)),
        _ => {}
    }
    let mut b = MeshBuf::default();
    let site = Site::level(Vec3::ZERO, 0.0);
    let pal = palette();
    let (seed, lod) = (seed(turn), level(detail));
    // A vehicle of the farm has its front to +z, all others their nose to +x.
    let mut taking = Taking::nose();
    match v.what {
        Bicycle => car(&mut b, &site, &self::Car { good: CarGood::Bicycle, detail: lod, seed }, pal),
        Car => {
            let good = match v.decade { ..192 => CarGood::MotorCar, 192..196 => CarGood::MassCar, 196..203 => CarGood::ModernCar, _ => CarGood::ElectricCar };
            car(&mut b, &site, &self::Car { good, detail: lod, seed }, pal);
        }
        Lorry => {
            let rung = match v.decade {
                ..192 => LorryRung::Motor,
                192..195 => LorryRung::Pneumatic,
                195..197 => LorryRung::Diesel,
                _ if v.load == Load::Containers => LorryRung::Container,
                197..200 => LorryRung::Articulated,
                _ => LorryRung::Routed,
            };
            lorry(&mut b, &site, &self::Lorry { rung, load: lies(v.load), detail: lod, seed }, pal);
        }
        Tractor => {
            let rung = match v.decade { ..193 => TractorRung::Steel, 193..198 => TractorRung::Rubber, _ => TractorRung::FourWheel };
            if v.decade >= 203 { taking = Taking { bare: true, ..Taking::front() }; farm_machine(&mut b, &site, &FarmMachine { machine: Machine::Driverless, detail: lod, seed }, pal) } else { tractor(&mut b, &site, &self::Tractor { rung, detail: lod, seed }, pal) }
        }
        Reaper | Combine | PortableEngine => {
            taking = Taking { bare: true, ..Taking::front() };
            let machine = match v.what { Reaper => Machine::Reaper, PortableEngine => Machine::PortableEngine, _ if v.decade >= 198 => Machine::RotaryCombine, _ => Machine::Combine };
            farm_machine(&mut b, &site, &FarmMachine { machine, detail: lod, seed }, pal);
        }
        Engine | SteamEngine | DieselEngine | ElectricEngine | BatteryEngine => engine(&mut b, v.what, year, turn, detail),
        Truck => wagon(&mut b, self::Wagon::for_load(cargo(v.load, turn), year, v.load == Load::Containers), v.load != Load::Empty, turn, detail),
        BrakeVan => wagon(&mut b, trains::Wagon { kind: WagonKind::Brake, built: year, cargo: None, full: false }, false, turn, detail),
        Carriage if v.decade < 195 => {
            carriage::carriage(&mut b, detail == Detail::Near, pal);
            taking = taking.scaled(trains::SCALE);
        }
        Carriage => { late_carriage(&mut b, v.decade, turn, detail); taking = taking.scaled(trains::SCALE); }
        PitEngine => rig(&mut b, detail, |r| { diggers::pug(r, pal); }),
        PitTub => rig(&mut b, detail, |r| diggers::wagon(r, stuff(v.load), pal)),
        Hauler => rig(&mut b, detail, |r| diggers::hauler(r, v.decade >= 203, stuff(v.load), pal)),
        _ => return None,
    }
    // The machines of the farm were made to stand beside half-sized animals: a combine was shorter
    // than a car, and the horses of a reaper came up to a man's hip.
    let larger = match v.what { Reaper => 2.0, Combine => 2.1, PortableEngine => 1.6, Tractor if v.decade >= 203 => 1.9, Tractor => 1.3, _ => 1.0 };
    if larger != 1.0 { taking = taking.scaled(larger); }
    let mut out = Mesh::default();
    taking.plain(&b, &mut out);
    if out.corners.is_empty() { None } else { Some(out) }
}

fn rig(b: &mut MeshBuf, detail: Detail, draw: impl FnOnce(&mut Rig)) { draw(&mut Rig::new(b, Vec3::ZERO, Quat::IDENTITY, 1.0, level(detail))); }

fn stuff(load: Load) -> Option<crate::old::Rgba> {
    let g = &palette().ground;
    Some(match load { Load::Empty => return None, Load::Coal => *palette().goods.coal, Load::Ore => *g.spoil_ironstone, Load::Stone => *palette().stone.limestone, _ => *g.spoil_stone })
}

fn lies(load: Load) -> Lies {
    match load {
        Load::Empty => Lies::Empty,
        Load::Coal => Lies::Bulk(Stuff::Coal),
        Load::Ore => Lies::Bulk(Stuff::Ironstone),
        Load::Stone => Lies::Bulk(Stuff::Stone),
        Load::Timber => Lies::Timber,
        Load::Liquid => Lies::Liquid,
        Load::Crates | Load::Barrels | Load::Cars => Lies::Stacked(Stuff::Crated),
        Load::Sacks | Load::Animals | Load::Containers => Lies::Boxes,
    }
}

fn cargo(load: Load, turn: u8) -> Cargo {
    match load {
        Load::Coal => Cargo::Coal,
        Load::Ore => Cargo::Ore,
        Load::Stone => Cargo::Stone,
        Load::Timber => Cargo::Timber,
        Load::Sacks => Cargo::Grain,
        Load::Liquid | Load::Barrels => Cargo::Liquid,
        // Nothing in it: it goes back for more of what it was built for.
        Load::Empty => [Cargo::Coal, Cargo::Goods, Cargo::Stone, Cargo::Coal][usize::from(turn) % 4],
        _ => Cargo::Goods,
    }
}

/// One vehicle of a train, its middle at `at` along the track.
fn on_rails(b: &mut MeshBuf, what: What, turn: u8, detail: Detail, at: f32) {
    let mut smoke = MeshBuf::default();
    let site = Site::level(Vec3::new(at, 0.0, 0.0), 0.0);
    let v = trains::Vehicle { what, line: Seed::of(5 + u32::from(turn)), seed: seed(turn), detail: level(detail) };
    trains::vehicle(b, &mut smoke, &site, &v, palette());
}

fn engine(b: &mut MeshBuf, what: VehicleWhat, year: i32, turn: u8, detail: Detail) {
    let traction = match what {
        VehicleWhat::SteamEngine => Traction::Steam,
        VehicleWhat::DieselEngine => Traction::Diesel,
        VehicleWhat::ElectricEngine => Traction::Electric,
        VehicleWhat::BatteryEngine => Traction::Battery,
        // Whatever its years had.
        _ => match year { ..1955 => Traction::Steam, 1955..2000 => Traction::Diesel, 2000..2035 => Traction::Electric, _ => Traction::Battery },
    };
    let e = self::Engine { traction, built: year };
    if !e.has_tender() { return on_rails(b, What::Engine(e), turn, detail, 0.0); }
    // The two are one piece here, so that no wagon ever comes between them.
    let (front, behind) = (What::Engine(e).body(), What::Tender(e).body());
    let long = front.front + front.back + trains::GAP + behind.front + behind.back;
    on_rails(b, What::Engine(e), turn, detail, long * 0.5 - front.front);
    on_rails(b, What::Tender(e), turn, detail, -long * 0.5 + behind.back);
}

fn wagon(b: &mut MeshBuf, w: trains::Wagon, full: bool, turn: u8, detail: Detail) {
    on_rails(b, What::Wagon(trains::Wagon { full, ..w }), turn, detail, 0.0);
}

/// A carriage of the years after steam, which nobody had drawn: a long smooth box on two bogies
/// with one band of glass from end to end and the company's stripe under it. Built with the hand
/// and in the measures of the burgundy one.
fn late_carriage(b: &mut MeshBuf, decade: u8, turn: u8, detail: Detail) {
    let pal = palette();
    let v = &pal.vehicles;
    let body = pick(&v.liveries_late, f32::from(turn) / 8.0);
    let (dark, pale, glass) = (*v.engine_black, *v.livery_pale, *v.window);
    let near = detail == Detail::Near;
    let half = 0.031;
    if detail != Detail::Far { for x in [half - 0.0085, 0.0085 - half] { carriage::truck(b, x, 0.0036, 0.0033, 0.0066, near, pal); } }
    b.block(Vec3::new(0.0, 0.0056, 0.0), half * 2.0 - 0.004, 0.0150, 0.0018, 0.0, dark, Some(dark), 0.0);
    b.block(Vec3::new(0.0, 0.0072, 0.0), half * 2.0, 0.0184, 0.0142, 0.0, body, None, 0.0);
    // the roof, a little narrower than the body, its edge drawn in
    b.block(Vec3::new(0.0, 0.0214, 0.0), half * 2.0 - 0.0012, 0.0164, 0.0014, 0.0, shade(pale, 0.86), Some(shade(pale, 0.92)), 0.0);
    if detail == Detail::Far { return; }
    for z in [0.0092f32, -0.0092] {
        carriage::panel(b, z, -half + 0.001, half - 0.001, 0.0104, 0.0118, pale);
        if near {
            for i in 0..11 {
                let x = -half + 0.0072 + i as f32 * (2.0 * half - 0.0144) / 10.0;
                carriage::panel(b, z, x - 0.0021, x + 0.0021, 0.0136, 0.0184, glass);
            }
        } else {
            carriage::panel(b, z, -half + 0.005, half - 0.005, 0.0136, 0.0184, glass);
        }
        for x in [half - 0.0026, 0.0026 - half] { carriage::panel(b, z, x - 0.0014, x + 0.0014, 0.0086, 0.0192, if decade >= 200 { *v.warning } else { shade(body, 0.8) }); }
    }
}

/// The stand-in with its horses changed for drawn ones.
fn with_horses(v: &Vehicle, turn: u8, detail: Detail) -> Mesh {
    let plain = Plain.make(&Piece { what: PieceWhat::Vehicle(v.clone()), turn }, detail);
    let long = Plain.stands_on(&Piece { what: PieceWhat::Vehicle(v.clone()), turn })[1];
    let front = -long / 2.0;
    let places: &[[f32; 2]] = match v.what {
        VehicleWhat::PackHorse => &[[0.0, 0.0]],
        VehicleWhat::Cart => &[[0.0, 1.3]],
        VehicleWhat::Wagon | VehicleWhat::Plough => &[[-0.5, 1.3], [0.5, 1.3]],
        VehicleWhat::Coach if turn % 2 == 0 => &[[-0.5, 1.2], [0.5, 1.2], [-0.5, 3.4], [0.5, 3.4]],
        VehicleWhat::Coach => &[[-0.5, 1.2], [0.5, 1.2]],
        _ => &[[0.0, -1.4]],
    };
    let mut out = Mesh::default();
    let mut mine = vec![u32::MAX; plain.points.len()];
    for t in plain.corners.chunks_exact(3) {
        // A horse is the only thing of that hide before the load begins.
        let i = t[0] as usize;
        let hide = plain.dyes[i] == Dye::Ink(Ink::Hide);
        if hide && (v.load != Load::Animals || plain.points[i][2] < front + 3.0) { continue; }
        for i in t {
            let i = *i as usize;
            if mine[i] == u32::MAX { mine[i] = out.points.len() as u32; out.points.push(plain.points[i]); out.faces.push(plain.faces[i]); out.dyes.push(plain.dyes[i]); }
            out.corners.push(mine[i]);
        }
    }
    for (n, [x, z]) in places.iter().enumerate() {
        let z = if v.what == VehicleWhat::PackHorse { 0.0 } else { front + z };
        let Some(horse) = living::beast(key_of("horses"), false, AnimalState::Walking, (turn + n as u8) % 8, detail) else { continue };
        let first = out.points.len() as u32;
        out.points.extend(horse.points.iter().map(|p| [p[0] + x, p[1], p[2] + z]));
        out.faces.extend(&horse.faces);
        out.dyes.extend(&horse.dyes);
        out.corners.extend(horse.corners.iter().map(|c| c + first));
    }
    out
}
