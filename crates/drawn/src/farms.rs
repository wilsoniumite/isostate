//! A farm's buildings. They were made for a farm half as large as the ones the scene lays out, so
//! each is brought to the size its stand-in has.

use crate::houses::level;
use crate::old::colour::shade;
use crate::old::farm::{self, Fabric};
use crate::old::farm_ages::{self as ages, AgedFarm, Holds};
use crate::old::houses::roof::Cover;
use crate::old::kit::Wall;
use crate::old::{MeshBuf, Seed, Site};
use crate::stuff::palette;
use crate::taken::{METRE, Taking, centred, into, units};
use glam::Vec3;
use kit::{Detail, FarmPart, Mesh};

pub(crate) fn make(f: &FarmPart, turn: u8, detail: Detail) -> Option<Mesh> {
    let pal = palette();
    let lod = level(detail);
    let site = Site::level(Vec3::ZERO, 0.0);
    let seed = Seed::of(53 + u32::from(turn) * 11);
    let mut b = MeshBuf::default();
    // A large farm that keeps the cattle or grows the corn that its turn says.
    let aged = |year: i32| AgedFarm { founded: year, year, holds: Holds::default(), arable: turn % 2 == 0, upland: turn % 3 == 0, detail: lod, seed: Seed { v: 0.8, ..seed } };
    // Stone under slates, boards under thatch, brick under tiles.
    let fabric = |late: bool| {
        let (col, boarded, roof, cover) = match turn % 3 {
            0 => (*pal.stone.upland_barn, false, *pal.slate.upland_barn, Cover::Slate),
            1 => (*pal.timber.barn_tarred, true, if late { *pal.slate.works } else { *pal.thatch.weathered }, if late { Cover::Slate } else { Cover::Thatch }),
            _ => (*pal.brick.barn, false, if late { *pal.slate.house } else { *pal.roofs.tile_farm }, if late { Cover::Slate } else { Cover::Tile }),
        };
        Fabric { wall: Wall { col, plinth: (!boarded).then(|| shade(col, 0.84)), frame: *pal.walls.window_frame, sill: *pal.stone.sill }, boarded, roof, cover }
    };
    let told = match f {
        FarmPart::Barn { decade, wide } => {
            farm::barn(&mut b, &site, &fabric(*decade >= 186), *pal.timber.door, lod, seed, pal);
            let w = if *wide > 0 { f32::from(*wide) / 10.0 } else { 14.0 };
            [w, 7.5, 0.0]
        }
        FarmPart::Byre { decade } => { farm::side_range(&mut b, &site, &fabric(*decade >= 186), turn % 2 == 0, lod, pal); [11.0, 5.7, 0.0] }
        FarmPart::Granary => { farm::granary(&mut b, &site, &fabric(false), lod, pal); [4.4, 3.4, 0.0] }
        FarmPart::Rick if turn % 2 == 0 => { ages::long_rick(&mut b, &site, lod, pal); [7.5, 4.6, 0.0] }
        FarmPart::Rick => { farm::rick(&mut b, Vec3::ZERO, lod, pal); [4.8, 4.8, 0.0] }
        FarmPart::DutchBarn => { let year = 1900 + i32::from(turn) * 8; ages::dutch_barn(&mut b, &site, &aged(year), year, pal); [18.0, 8.6, 7.6] }
        FarmPart::Silo { decade } if *decade >= 197 => { ages::steel_silo(&mut b, Vec3::ZERO, 0.0, lod, pal); [5.4, 5.4, 17.0] }
        FarmPart::Silo { .. } => { ages::silo(&mut b, Vec3::ZERO, units(13.0), 0.0, lod, pal); [4.6, 4.8, 15.0] }
        FarmPart::SteelShed { wide } => {
            ages::great_shed(&mut b, &site, &aged(1990), turn % 2 == 1, pal);
            [if *wide > 0 { f32::from(*wide) / 10.0 } else { 30.0 }, 16.0, 7.0]
        }
        FarmPart::Parlour => { ages::parlour(&mut b, &site, lod, pal); [19.0, 8.0, 4.4] }
        FarmPart::GrainStore => {
            // Four bins round the elevator that fills them.
            let (r, h) = (units(2.9), units(13.0));
            for (x, z) in [(-1.05, -1.05), (1.05, -1.05), (-1.05, 1.05), (1.05, 1.05)] { ages::bin(&mut b, Vec3::new(x * r, 0.0, z * r), r, h, 0.4, lod, pal); }
            let steel = ages::galvanised(pal);
            let top = h * 1.45;
            b.block(Vec3::ZERO, 0.0052, 0.0052, top, 0.0, shade(steel, 0.86), Some(steel), 0.004);
            if detail != Detail::Far { for (x, z) in [(-1.05, -1.05), (1.05, -1.05), (-1.05, 1.05), (1.05, 1.05)] { b.beam(Vec3::Y * top * 0.97, Vec3::new(x * r, h + r * 0.5, z * r), 0.0016, steel); } }
            [12.4, 12.4, 0.0]
        }
        FarmPart::SlurryStore => { ages::slurry(&mut b, Vec3::ZERO, 0.0, lod, pal); [8.0, 8.0, 2.4] }
        FarmPart::Mast => { ages::mast(&mut b, Vec3::ZERO, detail == Detail::Near, false, pal); [0.0; 3] }
        FarmPart::Corral | FarmPart::Woodpile | FarmPart::Privy | FarmPart::Garage { .. } | FarmPart::PlotShed => return None,
    };
    let to = centred(&b, Taking::front())?;
    let to = if told[0] > 0.0 { into(&b, to, told)? } else { Taking { scale: [METRE; 2], ..to } };
    let mut out = Mesh::default();
    to.plain(&b, &mut out);
    Some(out)
}
