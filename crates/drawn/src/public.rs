//! What a town builds for all, as far as it was drawn before: the church, the market, the
//! university of three ages, the bank, the shed of shops in a sea of cars and the decks to park on.

use crate::houses::level;
use crate::old::forms::offices::{self, Bank};
use crate::old::forms::sheds::{self, Deck, RetailShed};
use crate::old::town::church::{Church, NAVE_WIDTH, church};
use crate::old::town::{campus, market};
use crate::old::{Greenery, MeshBuf, Model, Palette, Seed, Site};
use crate::stuff::palette;
use crate::taken::{METRE, Taking, centred, marks, units};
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
        Public::University { decade } => {
            // Courts side by side, each with its gate to the front.
            let year = i32::from(*decade) * 10 + 5;
            for (i, (x, z)) in [(-1.0, 0.5), (0.0, 0.5), (1.0, 0.5), (-1.0, -0.5), (0.0, -0.5), (1.0, -0.5)].into_iter().enumerate() {
                campus::quad(&mut b, &site, (x * (campus::QUAD + 0.006), z * (campus::QUAD + 0.006)), 0, year, lod, without_its_yard(), seed.pick(i as i32));
            }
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
        Public::CarPark => {
            let mut m = Model::default();
            sheds::deck(&mut m, &site, &Deck { w: units(50.0), d: units(32.0), decks: 4, full: 0.6, detail: lod, seed }, pal);
            b = m.solid;
        }
        // A school, a hospital, a town hall, a home for the old and the rest were never drawn.
        _ => return None,
    }
    let mut drawn = Mesh::default();
    if matches!(p, Public::Church { .. } | Public::ShoppingCentre) {
        // About the middle of what is left when the yard is gone.
        to.plain(&b, &mut drawn);
        crate::taken::to_the_middle(&mut drawn);
    } else {
        centred(&b, to)?.plain(&b, &mut drawn);
    }
    Some(drawn)
}
