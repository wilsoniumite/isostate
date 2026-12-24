//! What a way needs along it, as far as the earlier version had drawn it: tunnel mouths, buffer
//! stops, the light at the harbour, the houses that help trains up a hill. Bridges are in `spans`,
//! stations and what stands beside a road in `stops`.

use crate::houses::level;
use crate::old::colour::shade;
use crate::old::portal::{Hill, TunnelMouth, Way, tunnel_mouth};
use crate::old::town::lighthouse;
use crate::old::{MeshBuf, Palette, Seed, Site, rail};
use crate::stuff::palette;
use crate::taken::{Taking, centred, marks, units};
use glam::Vec3;
use kit::{Detail, Ink, Mesh, WayPart};
use std::sync::OnceLock;

/// The palette of a mouth without its cutting, which the scene digs.
fn without_its_earth() -> &'static Palette {
    static PALETTE: OnceLock<Palette> = OnceLock::new();
    PALETTE.get_or_init(|| {
        let mut p = palette().clone();
        for c in [&mut p.rail.bank_grass, &mut p.rail.bank_grass_shade, &mut p.rail.bank_scree, &mut p.rail.bank_top, &mut p.timber.fence, &mut p.water.river, &mut p.ground.garden_path] { *c = c.settling(marks::LEFT_OUT); }
        p
    })
}

pub(crate) fn make(w: &WayPart, turn: u8, detail: Detail) -> Option<Mesh> {
    let pal = palette();
    let lod = level(detail);
    let site = Site::level(Vec3::ZERO, 0.0);
    let mut out = Mesh::default();
    match w {
        WayPart::TunnelMouth { rail, decade, ink } => {
            let hill = Hill { depth: 0.062, along: 0.12, across: 0.0, foot: 0.004 };
            let course = hill.course();
            let mut p = without_its_earth().clone();
            let hills = !matches!(ink, Ink::RedBrick | Ink::DarkBrick);
            if *ink == Ink::PaleStone { p.rail.stone = p.stone.limestone; }
            let m = TunnelMouth { way: if *rail { Way::Rail } else { Way::Canal { towpath: true } }, built: i32::from(*decade) * 10 + 5, upland: hills, fell: 0.0, relief: 1.0, course: &course, detail: lod, seed: Seed::of(79 + u32::from(turn)) };
            let (mut b, mut flat) = (MeshBuf::default(), MeshBuf::default());
            tunnel_mouth(&mut b, &mut flat, &m, &|x, z| hill.height(x, z), &p);
            // Its face and the first of its wings. Further out the walls of the cutting take over.
            let near = units(5.5);
            Taking::front().add(&b, &mut out, |c| c, |t| t.iter().all(|q| q[2] < near));
        }
        WayPart::BufferStop => {
            let mut b = MeshBuf::default();
            rail::buffer_stop(&mut b, &site, lod, pal);
            // It stops what comes from the -x side, and in the kit that is the front.
            Taking { bare: false, mirrored: true, ..Taking::nose() }.plain(&b, &mut out);
        }
        WayPart::Lighthouse => {
            let mut b = MeshBuf::default();
            lighthouse::lighthouse(&mut b, &site, lod, pal);
            let high = b.bounds()?.1.y;
            Taking { scale: [28.0 / high; 2], ..Taking::front() }.plain(&b, &mut out);
        }
        WayPart::WindingHouse => {
            let (mut b, mut smoke) = (MeshBuf::default(), MeshBuf::default());
            rail::winding_house(&mut b, &mut smoke, &site, lod, pal);
            centred(&b, Taking::front())?.plain(&b, &mut out);
        }
        WayPart::EngineShed => {
            let mut b = MeshBuf::default();
            rail::banker_shed(&mut b, &site, lod, pal);
            centred(&b, Taking::front())?.plain(&b, &mut out);
        }
        WayPart::Quay { .. } => return quay(w, turn, detail),
        _ => return None,
    }
    if out.corners.is_empty() { None } else { Some(out) }
}

/// A landing stage: a wall of dressed stone with a coping and bollards along its edge. The long quays
/// of a harbour are laid by the scene as ground; this is what a ferry or a fishing boat comes to.
fn quay(w: &WayPart, _turn: u8, detail: Detail) -> Option<Mesh> {
    let WayPart::Quay { long } = w else { return None };
    let pal = palette();
    let (l, d, t) = (units(if *long > 0 { f32::from(*long) / 10.0 } else { 30.0 }), units(6.0), units(2.0));
    let (stone, top) = (*pal.stone.yard_wall, shade(*pal.ground.market_paving, 0.94));
    let mut b = MeshBuf::default();
    b.block(Vec3::ZERO, l, d, t, 0.0, stone, Some(top), 0.01);
    if detail != Detail::Far {
        // A coping, and what ships are made fast to.
        b.block(Vec3::new(0.0, t, d * 0.5 - 0.002), l, 0.004, 0.001, 0.0, shade(stone, 1.12), Some(shade(stone, 1.16)), 0.0);
        let n = (l / 0.055).round().max(1.0) as usize;
        for i in 0..n { b.frustum(Vec3::new(l * ((i as f32 + 0.5) / n as f32 - 0.5), t, d * 0.5 - 0.0065), 0.002, 0.0026, 0.0042, 6, *pal.iron.plate, Some(shade(*pal.iron.plate, 1.2))); }
    }
    let mut out = Mesh::default();
    Taking::front().plain(&b, &mut out);
    Some(out)
}
