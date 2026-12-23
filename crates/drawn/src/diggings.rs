//! What stands over a shaft, a well or a washing place, the machines that dig, and the heaps.

use crate::houses::level;
use crate::old::colour::shade;
use crate::old::diggings::parts::Pen;
use crate::old::diggings::placer::{self, Placer};
use crate::old::diggings::salt::{Saltern, saltern};
use crate::old::diggings::shaft::{self, Frame, Mine, Ore};
use crate::old::diggings::wells::{self, Rig as Fitted, Well};
use crate::old::diggings::{Learnt, Working};
use crate::old::works::diggers::{self, Rig};
use crate::old::{Greenery, MeshBuf, Rgba, Seed, Site};
use crate::stuff::palette;
use crate::taken::{METRE, Taking, centred, units};
use glam::{Quat, Vec3};
use kit::{Detail, Ink, Mesh, MinePart, WayPart};

/// Builds with the pen of the old diggings. What lies flat on the ground there is stained earth,
/// and the ground is the scene's.
fn penned(detail: Detail, draw: impl FnOnce(&mut Pen)) -> MeshBuf {
    let (mut solid, mut smoke, mut flat) = (MeshBuf::default(), MeshBuf::default(), MeshBuf::default());
    let mut pen = Pen { solid: &mut solid, smoke: &mut smoke, flat: &mut flat, site: Site::level(Vec3::ZERO, 0.0), pal: palette(), detail: level(detail), dead: false };
    draw(&mut pen);
    solid
}

fn rigged(detail: Detail, draw: impl FnOnce(&mut Rig)) -> MeshBuf {
    let mut b = MeshBuf::default();
    draw(&mut Rig::new(&mut b, Vec3::ZERO, Quat::IDENTITY, 1.0, level(detail)));
    b
}

/// A place that has always been at work, in the year of the piece.
fn working(year: i32, hands: f32, out: f32, turn: u8, detail: Detail) -> Working {
    Working { opened: year - 1, year, left: None, hands, out, raised: out * 20.0, learnt: Learnt::as_history(), detail: level(detail), seed: Seed::of(17 + u32::from(turn) * 5) }
}

pub(crate) fn make(m: &MinePart, turn: u8, detail: Detail) -> Option<Mesh> {
    let mine = |ore, year| Mine { ore, at: working(year, 100.0, 1000.0, turn, detail) };
    let phase = f32::from(turn) / 8.0;
    let plain = |b: MeshBuf, taking: Taking| { let mut out = Mesh::default(); taking.plain(&b, &mut out); Some(out) };
    let (front, nose) = (Taking::front(), Taking { bare: false, ..Taking::nose() });
    match m {
        MinePart::HorseGin => plain(penned(detail, |p| shaft::gin(p, &mine(Ore::Coal, 1780), 0)), front),
        MinePart::EngineHouse => { let b = penned(detail, |p| shaft::engine_house(p, &mine(Ore::Metal, 1820), Frame::Timber, false, 1.0, 0)); let to = centred(&b, nose)?; plain(b, to) }
        MinePart::Headframe { steel, tall } => {
            let tall = if *tall > 0 { f32::from(*tall) / 10.0 } else if *steel { 24.0 } else { 12.0 };
            // To the top of its wheels. Its long stays rake back to the engine that winds it.
            plain(penned(detail, |p| shaft::headframe(p, 0.0, units(tall) - 0.018, *steel, phase * 6.0)), nose)
        }
        MinePart::WindingTower => plain(penned(detail, |p| shaft::tower(p, units(46.0))), Taking { scale: [METRE * 2.0, METRE], ..front }),
        MinePart::Washery => {
            let b = penned(detail, |p| {
                p.pal = palette();
                shaft::screens(p, &mine(Ore::Coal, 1900), turn % 3 == 0, 1.6);
            });
            let to = centred(&b, front)?;
            plain(b, Taking { scale: [METRE * 1.8, METRE * 1.5], ..to })
        }
        // The mouth of a canal's tunnel, brought down to the height of a man with a barrow.
        MinePart::Adit => {
            let mut m = crate::ways::make(&WayPart::TunnelMouth { rail: false, decade: 180, ink: Ink::GreyStone }, turn, detail)?;
            for p in &mut m.points { *p = p.map(|v| v * 0.72); }
            Some(m)
        }
        MinePart::Derrick { decade } => {
            let rig = match decade { ..186 => Fitted::Pole, 186..189 => Fitted::Timber, _ => Fitted::Steel };
            plain(penned(detail, |p| wells::well(p, Well::Oil, rig, phase, *palette().ground.yard_earth)), nose)
        }
        MinePart::NoddingPump => { let b = penned(detail, |p| wells::nodding_pump(p, 1.35, phase)); let to = centred(&b, nose)?; plain(b, to) }
        MinePart::Wellhead { decade } if *decade >= 198 => {
            let b = penned(detail, |p| wells::pad(p, Well::Gas, phase, *palette().ground.yard_earth));
            let to = centred(&b, nose)?;
            plain(b, to)
        }
        MinePart::Wellhead { .. } => plain(penned(detail, |p| wells::valve_tree(p, Well::Gas)), nose),
        MinePart::Sluice => {
            let b = penned(detail, |p| placer::sluice(p, [-0.062, 0.0195, 0.0], [0.052, 0.0045, 0.0], 0.0092));
            let to = centred(&b, nose)?;
            plain(b, to)
        }
        MinePart::WashHouse => { let b = penned(detail, |p| placer::plant(p, &Placer { at: working(1880, 100.0, 1e4, turn, detail) })); let to = centred(&b, front)?; plain(b, to) }
        MinePart::Dredge => { let b = penned(detail, |p| placer::dredge(p, &Placer { at: working(1920, 260.0, 1e5, turn, detail) })); let to = centred(&b, nose)?; plain(b, to) }
        MinePart::SaltPans => {
            let (mut solid, mut smoke, mut flat, mut green) = (MeshBuf::default(), MeshBuf::default(), MeshBuf::default(), Greenery::default());
            let s = Saltern { shore: true, boiled: turn % 2 == 1, at: working(1850, 30.0, 4_000.0, turn, detail) };
            saltern(&mut solid, &mut smoke, &mut green, &mut flat, &Site::level(Vec3::ZERO, 0.0), &s, palette());
            let to = centred(&solid, front)?;
            let mut out = Mesh::default();
            // The pans lay on the old yard, which stood a little over the land.
            to.moved(to.shift[0], -0.0035, to.shift[2]).plain(&flat, &mut out);
            to.moved(to.shift[0], -0.0025, to.shift[2]).plain(&solid, &mut out);
            Some(out)
        }
        MinePart::Tip { wide, tall, green } => {
            let (w, t) = (if *wide > 0 { f32::from(*wide) / 10.0 } else { 40.0 }, if *tall > 0 { f32::from(*tall) / 10.0 } else { 14.0 });
            heap(units(w * 0.5), units(t), *palette().goods.coal, if *green { 0.95 } else { 0.0 }, turn, detail)
        }
        MinePart::Digger { decade } => plain(rigged(detail, |r| match decade {
            ..192 => { diggers::steam_shovel(r, palette()); }
            192..197 => diggers::dragline(r, phase, palette()),
            _ => diggers::hoe(r, *decade >= 203, palette()),
        }), Taking::nose()),
    }
}

/// A heap of loose stuff, `green` of it grown over.
fn heap(rad: f32, high: f32, col: Rgba, green: f32, turn: u8, detail: Detail) -> Option<Mesh> {
    let b = penned(detail, |p| p.heap(0.0, 0.0, rad, high, Seed::of(23 + u32::from(turn) * 9), col, green));
    let mut out = Mesh::default();
    Taking::front().plain(&b, &mut out);
    Some(out)
}

/// A heap in a yard, of what the scene says by its ink.
pub(crate) fn heaped(ink: Ink, wide: u16, turn: u8, detail: Detail) -> Option<Mesh> {
    let p = palette();
    let col = match ink {
        Ink::Coal => *p.goods.coal,
        Ink::Ore => *p.ground.spoil_ironstone,
        Ink::Gravel | Ink::GreyStone => *p.ground.spoil_stone,
        Ink::PaleStone | Ink::Limewash => shade(*p.stone.limestone, 1.05),
        Ink::RedBrick => *p.brick.red,
        Ink::Straw | Ink::Grain => *p.thatch.rick,
        Ink::Mud => *p.ground.yard_earth,
        Ink::Sand => *p.ground.lane_dust,
        _ => return None,
    };
    let w = if wide > 0 { f32::from(wide) / 10.0 } else { 6.0 };
    heap(units(w * 0.5), units(w * 0.5 * 0.62), col, 0.0, turn, detail)
}

/// Three legs with a rope for whoever builds by hand, and the great pole and jib of a quarry.
pub(crate) fn crane(tall: u16, kind: u8, turn: u8, detail: Detail) -> Option<Mesh> {
    let p = palette();
    let t = if tall > 0 { f32::from(tall) / 10.0 } else { 14.0 };
    let b = match kind {
        0 => rigged(detail, |r| { diggers::sheer_legs(r, p); }),
        1 => rigged(detail, |r| diggers::derrick(r, turn % 2 == 0, true, *p.stone.limestone, p)),
        // A tower with a long arm: only the new game has one.
        _ => return None,
    };
    let high = b.bounds()?.1.y;
    let mut out = Mesh::default();
    Taking { bare: false, scale: [t / high; 2], ..Taking::nose() }.plain(&b, &mut out);
    Some(out)
}

/// Four walls broken down to heights of their own.
pub(crate) fn ruin(wide: u16, deep: u16, tall: u16, turn: u8, detail: Detail) -> Option<Mesh> {
    let m = |v: u16, usual: f32| units(if v > 0 { f32::from(v) / 10.0 } else { usual });
    let p = palette();
    let col = [*p.stone.shed, *p.brick.shed, *p.stone.works][usize::from(turn) % 3];
    let b = penned(detail, |pen| pen.ruin(0.0, 0.0, m(wide, 9.0), m(deep, 7.0), m(tall, 4.0), Seed::of(41 + u32::from(turn) * 3), col));
    let mut out = Mesh::default();
    Taking::front().plain(&b, &mut out);
    Some(out)
}
