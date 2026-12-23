//! What things are made of: from the inks of the kit to the palette of the old generators.
//!
//! An old generator chooses its brick for itself, by the names of the palette. Here the economy
//! has chosen. So each is handed a palette in which every name it might choose from holds what it
//! was told.

use crate::old::houses::roof::{Cover, Roof};
use crate::old::houses::{Street, Told};
use crate::old::{Colour, Palette, Rgba, Seed};
use crate::taken::marks;
use kit::{Dye, Ink, Mesh};
use std::sync::OnceLock;

/// The old palette with a mark on whatever is glass, metal or fire, and on whatever belongs to the
/// ground round a house.
pub(crate) fn palette() -> &'static Palette {
    static PALETTE: OnceLock<Palette> = OnceLock::new();
    PALETTE.get_or_init(|| {
        let mut p = Palette::standard();
        let mark = |list: &mut [&mut Colour], how: f32| list.iter_mut().for_each(|c| **c = c.settling(how));
        let (g, m, i, v) = (&mut p.glass, &mut p.modern, &mut p.iron, &mut p.vehicles);
        mark(&mut [&mut g.window, &mut g.mill_lit, &mut g.roof_light, &mut m.curtain_glass, &mut m.tower_glass, &mut m.sky_glass, &mut m.bronze_glass, &mut m.green_glass, &mut m.solar_panel, &mut v.window, &mut v.window_lit], marks::GLASS);
        mark(&mut [&mut i.winding_gear, &mut i.steelwork, &mut i.oil_tank, &mut v.engine_jacket, &mut v.engine_brass, &mut v.brightwork, &mut v.tank], marks::METAL);
        mark(&mut [&mut i.glow, &mut g.lighthouse_lamp], marks::GLOWING);
        p
    })
}

/// The palette of a house: its garden, its paths and its walls belong to the ground it stands on.
fn of_a_house() -> &'static Palette {
    static PALETTE: OnceLock<Palette> = OnceLock::new();
    PALETTE.get_or_init(|| {
        let mut p = palette().clone();
        let (g, f) = (&mut p.ground, &mut p.foliage);
        for c in [&mut g.garden, &mut g.garden_bed, &mut g.garden_path, &mut g.back_yard, &mut g.shop_pavement, &mut g.tarmac, &mut g.tarmac_worn, &mut g.road_line, &mut f.hedge, &mut f.vegetables, &mut p.timber.fence, &mut p.stone.garden_wall] {
            *c = c.settling(marks::LEFT_OUT);
        }
        p
    })
}

/// What a house is told of its walls and its roof.
/// `wall` and `tile` are its wall and its roof as plain colours, for what is built without the old
/// houses' own choosing.
pub(crate) struct Dress { pub palette: Palette, pub street: Street, pub roof: Roof, pub upland: bool, pub wall: Rgba, pub tile: Rgba }

/// Luck in choosing one of a few tints.
fn of<T: Copy>(list: &[T], n: u32) -> T { list[n as usize % list.len()] }

/// `own` differs between neighbours, `row` is the same for all that were built together, and
/// `alike` says that they were built so in one go: one brick and one slate from end to end.
pub(crate) fn dress(wall: Ink, roof: Ink, year: i32, framed: bool, own: u32, row: u32, alike: bool) -> Dress {
    let base = palette();
    let mut p = of_a_house().clone();
    let (b, w, s, m) = (&base.brick, &base.walls, &base.stone, &base.modern);
    let shaded = |c: Colour, k: f32| Colour::from_srgb(c.srgb().map(|v| (v * k).min(1.0)));
    // ------------------------------------------------ the walls
    let (told, col) = match wall {
        Ink::RedBrick => (Told::Brick, of(&[b.red, b.red, b.terrace_orange, b.red, b.terrace_brown], row)),
        Ink::YellowBrick => { let c = Colour::from_srgb([0.82, 0.69, 0.47]); (Told::Brick, of(&[c, shaded(c, 1.04), shaded(c, 0.94)], row)) }
        Ink::DarkBrick => (Told::Brick, of(&[b.terrace_sooty, b.dark, b.terrace_brown], row)),
        Ink::GreyStone => (Told::Stone, of(&s.upland_farm, row)),
        Ink::PaleStone => (Told::Stone, of(&[s.limestone, shaded(s.limestone, 0.95), s.sill], row)),
        Ink::Limewash => (Told::Washed, of(&[w.limewash, w.limewash, w.cream, w.limewash, w.sage, w.limewash, w.cream, w.rose], own)),
        Ink::Plaster => (Told::Washed, of(&[w.cream, w.ochre, w.cream, w.rose, w.cream, w.ochre, w.sage, w.cream], own)),
        // Timber of the old towns is a frame with washed walls between, and later boards.
        Ink::DarkTimber if year < 1900 => (Told::Framed, of(&[w.cream, w.limewash, w.cream, w.ochre], own)),
        Ink::DarkTimber => (Told::Boards, base.timber.barn_tarred),
        Ink::Timber => (Told::Boards, of(&[base.timber.boards, m.cladding_timber, shaded(base.timber.boards, 0.92)], own)),
        Ink::Mud => (Told::Washed, base.ground.street_earth),
        Ink::Concrete => (Told::Washed, of(&[m.concrete, m.render, shaded(m.concrete, 1.06)], row)),
        Ink::Paint1 => (Told::Washed, of(&[m.cladding_blue, shaded(m.cladding_blue, 1.1)], own)),
        Ink::Paint2 => (Told::Washed, of(&[w.rose, shaded(w.rose, 0.95)], own)),
        Ink::Paint3 => (Told::Washed, of(&[w.ochre, shaded(w.ochre, 1.04)], own)),
        Ink::Glass => (Told::Washed, m.curtain_glass),
        Ink::Steel | Ink::Tin | Ink::Iron => (Told::Washed, m.cladding_white),
        _ => (Told::Washed, w.cream),
    };
    let told = if framed && matches!(told, Told::Washed) { Told::Framed } else { told };
    let sooty = shaded(col, 0.86);
    match told {
        Told::Brick => {
            let q = &mut p.brick;
            (q.red, q.terrace_brown, q.terrace_orange, q.terrace_sooty, q.pale) = (col, col, col, col, col);
        }
        Told::Stone => {
            p.stone.upland_farm = vec![col];
            let q = &mut p.brick;
            (q.red, q.terrace_brown, q.terrace_orange, q.terrace_sooty, q.pale) = (col, col, col, col, col);
            (q.chimney, q.dark) = (sooty, sooty);
            (p.stone.limestone, p.modern.render) = (col, shaded(w.limewash, 0.97));
        }
        Told::Washed | Told::Framed | Told::Boards => {
            let q = &mut p.walls;
            (q.cream, q.limewash, q.ochre, q.rose, q.sage) = (col, col, col, col, col);
            (p.modern.render, p.timber.boards) = (col, col);
            // The forms that know only brick are rendered over it.
            let q = &mut p.brick;
            (q.red, q.terrace_brown, q.terrace_orange, q.terrace_sooty, q.pale) = (col, col, col, col, col);
        }
    }
    // ------------------------------------------------ the roof
    let (r, l) = (&base.roofs, &base.slate);
    let stone = matches!(wall, Ink::GreyStone | Ink::PaleStone);
    let (cover, tiles) = match roof {
        Ink::Thatch => (Cover::Thatch, None),
        // The hills split their own stone before the slate of far quarries could be carried.
        Ink::Slate if stone && year < 1820 => (Cover::StoneSlate, Some([l.stone; 2])),
        Ink::Slate => (Cover::Slate, Some([l.house, l.town])),
        Ink::GreyStone => (Cover::StoneSlate, Some([l.stone; 2])),
        Ink::RedTile => (Cover::Tile, None),
        Ink::Tar => (Cover::Slate, Some([m.felt; 2])),
        Ink::DarkTimber => (Cover::Tile, Some([r.barn, shaded(r.barn, 0.9)])),
        Ink::Timber => (Cover::Tile, Some([base.timber.boards; 2])),
        Ink::DryGrass | Ink::Straw => (Cover::Thatch, Some([base.thatch.weathered; 2])),
        Ink::Grass => (Cover::Thatch, Some([base.ground.churchyard_grass; 2])),
        Ink::Tin | Ink::Steel => (Cover::Slate, Some([m.shed_roof; 2])),
        Ink::Limewash => (Cover::Slate, Some([w.limewash; 2])),
        Ink::Mud => (Cover::Tile, Some([base.ground.street_earth; 2])),
        _ => (Cover::Tile, None),
    };
    if alike && cover == Cover::Tile && tiles.is_none() {
        let one = of(&[r.tile_red, r.tile_orange, r.tile_red, r.tile_dark], row);
        let q = &mut p.roofs;
        (q.tile_red, q.tile_dark, q.tile_orange) = (one, one, one);
    }
    let tiles = tiles.map(|t| if alike { [of(&t, row); 2] } else { t });
    if let Some([one, two]) = tiles {
        let q = &mut p.roofs;
        (q.tile_red, q.tile_dark, q.tile_orange, q.tile_farm) = (one, two, one, one);
        (p.slate.house, p.slate.town, p.slate.stone, p.slate.upland_farm) = (one, two, one, one);
        (p.thatch.cottage, p.thatch.farmhouse, p.thatch.weathered) = (one, one, shaded(two, 0.94));
    } else if cover == Cover::Tile {
        (p.slate.house, p.slate.town) = (r.tile_red, r.tile_dark);
    }
    let weathering = of(&[0, 1, 2, 1, 0, 2, 3, 1], if matches!(told, Told::Brick) { row } else { own });
    // What was built in one go has no manners of its own: a hipped end belongs to the end of a row.
    let family = if alike { None } else { Some(Seed::of(400 + row)) };
    let tile = match (tiles, cover) {
        (Some(t), _) => t[own as usize % 2],
        (None, Cover::Thatch) => p.thatch.farmhouse,
        _ => of(&[p.roofs.tile_red, p.roofs.tile_orange, p.roofs.tile_red, p.roofs.tile_dark], own),
    };
    Dress { wall: *col, tile: *tile, palette: p, street: Street { family, told: Some(told) }, roof: Roof { cover, weathering: if alike { of(&[0, 1, 1, 2], row) } else { weathering } }, upland: stone }
}

/// A stand-in beside a drawn house: brick is the same brick and slate the same slate, a little
/// darker toward the ground. What grows, moves or changes with the year keeps its ink.
pub(crate) fn of_the_same_stuff(mut m: Mesh) -> Mesh {
    let p = palette();
    let (b, s, g) = (&p.brick, &p.stone, &p.modern);
    let own = |ink: Ink| -> Option<(Rgba, bool)> {
        Some(match ink {
            Ink::RedBrick => (*b.red, true),
            Ink::DarkBrick => (*b.dark, true),
            Ink::GreyStone => (*s.works, true),
            Ink::PaleStone => (*s.limestone, true),
            Ink::Plaster => (*p.walls.cream, true),
            Ink::Limewash => (*p.walls.limewash, true),
            Ink::Concrete => (*g.concrete, true),
            Ink::Timber => (*p.timber.planks, true),
            Ink::DarkTimber => (*p.timber.headframe, true),
            Ink::Slate => (*p.slate.house, false),
            Ink::RedTile => (*p.roofs.tile_red, false),
            Ink::Thatch => (*p.thatch.farmhouse, false),
            Ink::Tin => (*g.shed_roof, false),
            Ink::Tar => (*g.felt, false),
            Ink::Iron => (*p.iron.plate, false),
            Ink::Steel => (*p.iron.steelwork, false),
            Ink::Glass => (*p.glass.window, false),
            Ink::Paint1 => (*g.panels[1], false),
            Ink::Paint2 => (*g.panels[0], false),
            Ink::Paint3 => (*g.panels[2], false),
            _ => return None,
        })
    };
    let high = m.points.iter().map(|q| q[1]).fold(0.0f32, f32::max);
    for (i, dye) in m.dyes.iter_mut().enumerate() {
        let Dye::Ink(ink) = *dye else { continue };
        let Some((c, wall)) = own(ink) else { continue };
        // Only what is as high as a room has a foot that the rain splashes.
        let k = if wall && high > 2.5 && m.points[i][1] < 0.3 && m.faces[i][1].abs() < 0.5 { 0.84 } else { 1.0 };
        *dye = crate::taken::dye([c[0] * k, c[1] * k, c[2] * k, c[3]]);
    }
    m
}
