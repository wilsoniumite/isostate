//! What a town builds for all, as far as it was drawn before: the church, the market, the bank and
//! the shed of shops in a sea of cars. What it never had is in `civic`.

use crate::hand::Hand;
use crate::houses::level;
use crate::old::colour::shade;
use crate::old::forms::offices::{self, Bank};
use crate::old::forms::sheds::{self, RetailShed};
use crate::old::town::church::{Church, NAVE_WIDTH, church};
use crate::old::town::market;
use crate::old::{Greenery, MeshBuf, Palette, Seed, Site};
use crate::stuff::palette;
use crate::taken::{METRE, Taking, centred, marks};
use glam::Vec3;
use kit::{Detail, Mesh, Public};
use std::f32::consts::PI;
use std::sync::OnceLock;

/// A church stands in a yard that the scene lays out, and its graves with it.
fn without_its_yard() -> &'static Palette {
    static PALETTE: OnceLock<Palette> = OnceLock::new();
    PALETTE.get_or_init(|| {
        let mut p = palette().clone();
        for c in [&mut p.ground.churchyard_grass, &mut p.stone.churchyard_wall, &mut p.ground.market_paving, &mut p.foliage.yew, &mut p.foliage.trunk, &mut p.stone.gravestone, &mut p.ground.garden_path] { *c = c.settling(marks::LEFT_OUT); }
        p
    })
}

pub(crate) fn make(p: &Public, turn: u8, detail: Detail) -> Option<Mesh> {
    let pal = palette();
    let lod = level(detail);
    let site = Site::level(Vec3::ZERO, 0.0);
    let seed = Seed::of(61 + u32::from(turn) * 13);
    let mut b = MeshBuf::default();
    let mut to = Taking::front();
    match p {
        Public::Cross => { market::market_cross(&mut b, &site, lod, pal); }
        Public::MarketHall => { market::market_hall(&mut b, &site, lod, pal); to = to.scaled(1.45); }
        Public::Church { wide, spire } => {
            let told = if *wide > 0 { f32::from(*wide) / 10.0 } else { 9.0 };
            // The nave is as wide as it is told. A large one has an aisle on either side of it.
            let big = told >= 9.0;
            church(&mut b, &site, &Church { big, spire: *spire, seed }, lod, without_its_yard());
            let nave = NAVE_WIDTH * if big { 1.25 } else { 1.0 };
            // A tower does not grow with the nave under it, or a large church would stand as high as a
            // cathedral.
            let k = told / nave / METRE;
            to.scale = [METRE * k, METRE * k.min(1.0) * if big { 0.85 } else { 1.0 }];
        }
        Public::Bank => { offices::bank(&mut b, &site, &Bank { detail: lod, seed }, pal); }
        Public::ShoppingCentre => {
            let (mut flat, mut green) = (MeshBuf::default(), Greenery::default());
            // Halls back to back. The ground for the cars is not theirs.
            for (n, (x, z, turned)) in [(-0.155, 0.103, 0.0), (0.155, 0.103, 0.0), (-0.155, -0.103, PI), (0.155, -0.103, PI)].into_iter().enumerate() {
                let here = site.moved(site.at(x, z), turned);
                let mut hall = MeshBuf::default();
                sheds::retail_shed(&mut hall, &mut flat, &mut green, &here, &RetailShed { size: 4.0, detail: lod, seed: Seed::of(67 + u32::from(turn) * 4 + n as u32) }, pal);
                // Without the cars before its doors, which would stand on nothing.
                let front = |p: [f32; 3]| (p[2] - z) * if turned == 0.0 { 1.0 } else { -1.0 };
                let first = b.pos.len() as u32;
                b.idx.extend(hall.idx.chunks_exact(3).filter(|t| t.iter().all(|i| front(hall.pos[*i as usize]) < 0.112)).flatten().map(|i| i + first));
                b.pos.append(&mut hall.pos);
                b.nrm.append(&mut hall.nrm);
                b.col.append(&mut hall.col);
            }
        }
        // The rest is new, and stands in `civic`.
        _ => return None,
    }
    let mut drawn = Mesh::default();
    if matches!(p, Public::Church { .. } | Public::ShoppingCentre) {
        // About the middle of what is left when the yard is gone.
        to.plain(&b, &mut drawn);
        crate::taken::to_the_middle(&mut drawn);
        if *p == Public::ShoppingCentre { arcade(&mut drawn, turn, detail); }
    } else {
        centred(&b, to)?.plain(&b, &mut drawn);
    }
    Some(drawn)
}

/// What makes one place of four halls: a street under glass between them with a door at either end,
/// what cools them on the roofs, and a sign that is read from the road.
fn arcade(m: &mut Mesh, turn: u8, detail: Detail) {
    let reach = |k: usize| m.points.iter().map(|p| p[k]).fold(0.0f32, f32::max);
    let (w, d, high) = (reach(0) * 2.0, reach(2) * 2.0, reach(1));
    let mut h = Hand::new(turn, detail);
    let glass = shade(*h.pal.modern.curtain_glass, 1.5);
    let (frame, sign) = (*h.pal.modern.concrete, h.bright()[usize::from(turn) % 4]);
    // The street runs from the front to the back.
    let arch = |x: f32| (0..=6).map(|i| { let a = PI * i as f32 / 6.0; [x + a.cos() * 4.2, high - 0.6 + a.sin() * 3.6] }).collect::<Vec<[f32; 2]>>();
    h.cut(&arch(0.0), -d * 0.5 - 1.2, d * 0.5 + 1.2, glass, glass);
    if !h.far() {
        let bays = h.by(12, 7, 0);
        for i in 0..=bays { let z = -d * 0.5 + d * i as f32 / bays as f32; h.block([0.0, high + 2.9, z], [1.2, 0.3, 0.25], frame); }
        for s in [-1.0f32, 1.0] {
            h.block([0.0, 0.0, s * (d * 0.5 + 0.6)], [8.4, 1.4, high - 0.6], glass);
            h.block([0.0, 3.4, s * (d * 0.5 + 2.4)], [11.0, 4.0, 0.4], frame);
            for x in [-4.6, 4.6] { h.block([x, 0.0, s * (d * 0.5 + 3.8)], [0.4, 0.4, 3.4], frame); }
        }
        for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            h.plant(x * w * 0.27, high - 0.5, z * d * 0.25, [w * 0.26, d * 0.24], 5, frame);
            for k in [-1.0f32, 1.0] { h.block([x * w * 0.27 + k * w * 0.13, high - 0.5, z * d * 0.25], [1.6, d * 0.3, 0.5], glass); }
        }
    }
    h.block([w * 0.5 + 2.0, 0.0, d * 0.5 + 2.0], [1.0, 1.0, high + 7.0], frame);
    h.block([w * 0.5 + 2.0, high + 3.0, d * 0.5 + 2.0], [5.4, 1.2, 4.0], sign);
    let Some(more) = h.done() else { return };
    let first = m.points.len() as u32;
    m.points.extend(more.points);
    m.faces.extend(more.faces);
    m.dyes.extend(more.dyes);
    m.corners.extend(more.corners.iter().map(|c| c + first));
}
