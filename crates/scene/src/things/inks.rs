//! What stuff looks like: walls and roofs from what they are built of, heaps and loads from
//! what is in them, roads from what is laid on them.
//!
//! The economy says which material a house was built of, because at the time it was the
//! cheapest to be had there. So brick towns stand on clay and stone towns on stone, and
//! nothing here decides it again.

use crate::GroundInk;
use base::*;
use facts::{Catalogue, Good, Medium, Travels, WayKind};
use kit::{Ink, Load, VehicleWhat};

fn good_of(all: &Catalogue, material: MaterialId) -> Option<&Good> { all.goods.get(all.materials.get(material)?.good) }

/// How light the rock of a place is, 0 to 1, from the colour the facts give it.
fn light(all: &Catalogue, rock: RockId) -> f32 {
    let Some([r, g, b]) = all.rocks.get(rock).and_then(|r| rgb(&r.ink)) else { return 0.6 };
    (r * 0.3 + g * 0.59 + b * 0.11) / 255.0
}
fn rgb(ink: &str) -> Option<[f32; 3]> {
    let n = u32::from_str_radix(ink.trim_start_matches('#'), 16).ok()?;
    Some([(n >> 16) as f32, (n >> 8 & 255) as f32, (n & 255) as f32])
}

/// The rock of a cliff, a quarry or a retaining wall, as one of the seven kinds that are
/// told apart: the one nearest in colour.
pub(super) fn rock(all: &Catalogue, rock: RockId) -> GroundInk {
    const KINDS: [(GroundInk, [f32; 3]); 7] = [
        (GroundInk::Rock1, [201.0, 184.0, 170.0]),
        (GroundInk::Rock2, [91.0, 88.0, 82.0]),
        (GroundInk::Rock3, [150.0, 145.0, 132.0]),
        (GroundInk::Rock4, [95.0, 104.0, 115.0]),
        (GroundInk::Rock5, [230.0, 224.0, 206.0]),
        (GroundInk::Rock6, [214.0, 190.0, 140.0]),
        (GroundInk::Rock7, [184.0, 105.0, 74.0]),
    ];
    let Some(c) = all.rocks.get(rock).and_then(|r| rgb(&r.ink)) else { return GroundInk::Rock3 };
    let off = |k: &[f32; 3]| (0..3).map(|i| (k[i] - c[i]).powi(2)).sum::<f32>();
    KINDS.iter().min_by(|a, b| off(&a.1).total_cmp(&off(&b.1))).map_or(GroundInk::Rock3, |k| k.0)
}

/// The wall of a house or a works. `place` is luck that a whole town shares, so that its
/// bricks come from one clay; `own` is that of the house.
pub(super) fn wall(all: &Catalogue, material: Option<MaterialId>, under: RockId, year: i32, place: Chance, own: Chance) -> Ink {
    let pale = light(all, under) > 0.68;
    let stone = if pale { Ink::PaleStone } else { Ink::GreyStone };
    let brick = || {
        // The clay of a place burns to one colour, and soot has darkened what is old.
        match place.why("what its clay burns to").below(10) {
            0..=1 => Ink::YellowBrick,
            2 => Ink::DarkBrick,
            _ if (1830..1900).contains(&year) && own.why("soot").happens(0.2) => Ink::DarkBrick,
            _ => Ink::RedBrick,
        }
    };
    let washed = || match own.why("wash").below(5) { 0 => Ink::Plaster, 1 if year > 1950 => Ink::Paint3, _ => Ink::Limewash };
    let Some(good) = material.and_then(|m| good_of(all, m)) else { return if year < 1815 { washed() } else { brick() } };
    match (good.family.as_str(), good.name.as_str()) {
        (_, "bricks") => if year < 1850 && own.why("plastered over").happens(0.15) { washed() } else { brick() },
        ("wood", name) => if name == "timber" && year < 1900 { Ink::DarkTimber } else if own.why("painted").happens(0.35) { washed() } else { Ink::Timber },
        // Daub, rammed earth and mud brick are washed with lime, or the rain takes them.
        (_, "clay") => if own.why("lime was dear").happens(0.2) { Ink::Plaster } else { washed() },
        (_, "limestone") => Ink::PaleStone,
        (_, "concrete_parts" | "sand_gravel" | "cement") => match own.why("rendered").below(6) { 0..=2 => Ink::Concrete, 3 => Ink::Paint1, 4 => Ink::Plaster, _ => Ink::Limewash },
        ("stone", _) => if year < 1800 && own.why("washed").happens(0.25) { washed() } else { stone },
        ("metal", _) => if own.why("painted").happens(0.6) { [Ink::Paint1, Ink::Paint2, Ink::Paint3][own.why("which").below(3) as usize] } else { Ink::Steel },
        _ => brick(),
    }
}

/// What the arches of a bridge and the mouth of a tunnel are built of: the stone of the place where
/// the land is steep enough to show it, and brick in the lowlands once railways carried it.
pub(super) fn arches(here: &super::index::Here, at: Spot, year: i32) -> Ink {
    let land = &here.sight.land;
    let Some(t) = land.tract_at(at).map(|t| &land.tracts[t]) else { return Ink::GreyStone };
    if year >= 1930 { return Ink::Concrete; }
    if year >= 1825 && t.slope < 0.06 { return Ink::RedBrick; }
    if light(&here.sight.facts, t.rock) > 0.68 { Ink::PaleStone } else { Ink::GreyStone }
}

/// The roof of a house, from the goods that its cover is made of. `slates` says that the
/// town splits its tiles from slate today. A roof is laid anew once in two generations, so in a
/// town that has changed over some are still of the other kind.
pub(super) fn roof(all: &Catalogue, build: BuildId, year: i32, slates: bool, own: Chance) -> Ink {
    let slates = slates != (year >= 1800 && own.why("the roof is of another age").happens(0.22));
    let Some(b) = all.builds.get(build) else { return Ink::RedTile };
    let cover = b.parts.iter().find(|p| p.name.contains("cover")).or(b.parts.iter().find(|p| p.name.contains("roof")));
    let Some(first) = cover.and_then(|p| p.ways.first()).and_then(|w| w.goods.first()) else { return Ink::RedTile };
    let good = &all.goods[first.0];
    match (good.name.as_str(), good.family.as_str()) {
        ("straw" | "hay", _) => Ink::Thatch,
        ("roof_tiles", _) => if slates { Ink::Slate } else { Ink::RedTile },
        ("asphalt", _) => Ink::Tar,
        ("clay", _) => Ink::Limewash,
        ("bark", _) => Ink::DryGrass,
        (_, "wood") => if year < 1900 { Ink::DarkTimber } else { Ink::Timber },
        (_, "metal") => Ink::Tin,
        _ => Ink::RedTile,
    }
}

/// The heap a good lies in, if it is a thing that is heaped in a yard.
pub(super) fn heap(good: &Good) -> Option<Ink> {
    match (good.travels, good.family.as_str()) {
        (Travels::Never | Travels::Pipe | Travels::Wire | Travels::Signal | Travels::Tank | Travels::OnFoot, _) => None,
        (Travels::Loose, "wood") => Some(Ink::Timber),
        (Travels::Loose, _) if good.burns.is_some() => Some(if good.name.contains("peat") || good.name.contains("brown") { Ink::Mud } else { Ink::Coal }),
        (Travels::Loose, "ore") => Some(Ink::Ore),
        (Travels::Loose, "stone") => Some(match good.name.as_str() {
            "bricks" | "roof_tiles" | "drainpipes" => Ink::RedBrick,
            "clay" | "fireclay" => Ink::Mud,
            "sand_gravel" | "quartz_sand" => Ink::Sand,
            "slag" => Ink::Gravel,
            _ => Ink::PaleStone,
        }),
        (Travels::Loose, "metal") => Some(if good.name.contains("scrap") { Ink::Rust } else { Ink::Iron }),
        (Travels::Loose, "food") => Some(Ink::Straw),
        (Travels::Loose, "chemical") => Some(Ink::Limewash),
        (Travels::Loose, _) => Some(Ink::Iron),
        (Travels::Sacks, _) => Some(Ink::Plaster),
        (Travels::Boxed, _) => Some(Ink::Timber),
    }
}

/// What lies in the open in stacks and not in a heap, by the ink the kit's `Stacks` goes by: trunks,
/// boards, metal, bricks, bales, barrels, crates.
pub(super) fn stacked(good: &Good, year: i32) -> Option<Ink> {
    match (good.travels, good.family.as_str()) {
        (Travels::Loose, "wood") if good.burns.is_some() && good.name.contains("fire") => None,
        (Travels::Loose, "wood") => Some(if good.name == "timber" || good.name.contains("log") || good.name.contains("prop") { Ink::DarkTimber } else { Ink::Timber }),
        (Travels::Loose, "metal") if !good.name.contains("scrap") => Some(Ink::Iron),
        (Travels::Loose, "stone") if matches!(good.name.as_str(), "bricks" | "roof_tiles" | "drainpipes" | "firebricks") => Some(Ink::RedBrick),
        (Travels::Loose, "stone") if matches!(good.name.as_str(), "concrete_parts" | "building_stone") => Some(if good.name == "building_stone" { Ink::GreyStone } else { Ink::Concrete }),
        (Travels::Sacks, _) => Some(Ink::Limewash),
        (Travels::Tank, _) if year < 1890 => Some(Ink::Paint1),
        (Travels::Boxed, _) => Some(Ink::Paint2),
        _ => None,
    }
}

/// How a good looks on a cart, a wagon or a deck.
pub(super) fn load(all: &Catalogue, id: GoodId, year: i32) -> Load {
    let Some(g) = all.goods.get(id) else { return Load::Crates };
    match (g.travels, g.family.as_str()) {
        (Travels::OnFoot, _) => Load::Animals,
        (Travels::Tank | Travels::Pipe, _) => if year < 1880 { Load::Barrels } else { Load::Liquid },
        (Travels::Sacks, _) => Load::Sacks,
        (Travels::Loose, "wood") => Load::Timber,
        (Travels::Loose, _) if g.burns.is_some() => Load::Coal,
        (Travels::Loose, "ore") => Load::Ore,
        (Travels::Loose, "stone") => Load::Stone,
        (Travels::Loose, "food") => Load::Sacks,
        // A thing with wheels that people buy for themselves.
        (Travels::Loose, "vehicle") if !g.serves.is_empty() && year > 1890 => Load::Cars,
        _ => Load::Crates,
    }
}
pub(super) const LOADS: [Load; 12] =
    [Load::Empty, Load::Coal, Load::Ore, Load::Stone, Load::Timber, Load::Sacks, Load::Barrels, Load::Animals, Load::Liquid, Load::Crates, Load::Cars, Load::Containers];

/// What one drives, rides or walks on, from what is laid on a way. From the poorest to the
/// best: earth, gravel, setts, tar.
pub(super) fn surface(all: &Catalogue, kind: &WayKind) -> GroundInk {
    match kind.medium {
        Medium::Canal | Medium::River => return GroundInk::River,
        Medium::Rail => return if kind.wide_m < 5.0 { GroundInk::Paving } else { GroundInk::Ballast },
        Medium::Pipe => return GroundInk::DryGrass,
        _ => {}
    }
    let mut best = GroundInk::Dirt;
    for (build, _) in &kind.metre {
        let Some(b) = all.builds.get(*build) else { continue };
        for (good, _) in b.parts.iter().flat_map(|p| &p.ways).flat_map(|w| &w.goods) {
            let g = &all.goods[*good];
            let ink = match g.name.as_str() {
                "asphalt" | "cement" => GroundInk::Tar,
                "building_stone" | "bricks" => GroundInk::Paving,
                "sand_gravel" | "limestone" | "slag" => GroundInk::Gravel,
                _ => continue,
            };
            if worth(ink) > worth(best) { best = ink; }
        }
    }
    // A gravelled road is broken stone; setts are laid only on what is named after them.
    if best == GroundInk::Paving && !kind.knows.is_empty() { GroundInk::Gravel } else { best }
}
pub(super) fn worth(road: GroundInk) -> u8 {
    match road { GroundInk::Tar => 3, GroundInk::Paving => 2, GroundInk::Gravel => 1, _ => 0 }
}

/// What a carrier drives, from the vehicle the facts name for it.
pub(super) fn vehicle(all: &Catalogue, medium: Medium, narrow: bool, c: &facts::Carrier) -> Option<VehicleWhat> {
    let Some(good) = c.vehicle.and_then(|v| all.goods.get(v)) else { return None };
    let name = good.name.as_str();
    Some(match name {
        "horses" | "oxen" | "camels" => VehicleWhat::PackHorse,
        "cart" => if c.carries_t > 1.5 { VehicleWhat::Wagon } else { VehicleWhat::Cart },
        "coach" => VehicleWhat::Coach,
        "bicycle" => VehicleWhat::Bicycle,
        "lorry" | "electric_lorry" => VehicleWhat::Lorry,
        "bus" => VehicleWhat::Bus,
        "barge" => if c.name.starts_with("narrow") { VehicleWhat::NarrowBoat } else { VehicleWhat::Barge },
        "fishing_boat" => VehicleWhat::Smack,
        "sailing_ship" | "iron_sailing_ship" => VehicleWhat::Sailer,
        "steamship" | "paddle_steamer" => VehicleWhat::Steamer,
        "motor_ship" => VehicleWhat::MotorShip,
        "container_ship" => VehicleWhat::ContainerShip,
        "steam_locomotive" => VehicleWhat::SteamEngine,
        "diesel_locomotive" => VehicleWhat::DieselEngine,
        "electric_train" if !narrow => VehicleWhat::ElectricEngine,
        _ => match medium {
            Medium::Rail => if narrow { VehicleWhat::Tram } else { VehicleWhat::Engine },
            Medium::Road => if c.carries_t > 1.0 { VehicleWhat::Lorry } else { VehicleWhat::Car },
            Medium::Canal | Medium::River => VehicleWhat::Barge,
            Medium::Sea => VehicleWhat::MotorShip,
            Medium::Pipe | Medium::Wire | Medium::Air => return None,
        },
    })
}
