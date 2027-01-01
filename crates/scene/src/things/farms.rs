//! Farmsteads among their fields, cabins at the edge of the woods, ranches on the range, and
//! the few farm buildings that have a site of their own.
//!
//! The land's book says which houses stand among the fields of a tract, of what they are, when they were
//! built and whether somebody lives there (`land::Tract::homes`), and each of them is drawn once: a cabin with
//! its woodpile, a farmhouse with its barn. What belongs to the great farm that hires is worked out from the
//! hands and the fields, for nobody lives there: a barn and a yard to every so many fields, where no house
//! stands on the tract. A farmstead stands where it always stood. Its places are strewn over the land as it was cut
//! on the first day, so a tract that is split leaves them where they are.

use super::around::{Around, STEEP, all_of};
use super::index::Here;
use super::put::*;
use super::yard::Yard;
use super::{given, inks, people, seen};
use crate::GroundInk;
use crate::fields::plan::field_ha;
use crate::fields::work::Stead;
use crate::inner::Bench;
use base::geo::Bounds;
use base::*;
use board::{Thing, TractLine};
use kit::{Detail, FarmPart, House, Ink, Load, PersonState, PieceWhat, PlantPart, PlantWhat, State, Style, Vehicle, VehicleWhat};
use land::{Site, Tract, Use, Wet};

/// Places looked at on each tract of the first day. No farm country is so crowded that it
/// would want more.
const PLACES: usize = 96;

pub(super) fn put(b: &mut Bench, here: &Here) {
    let sight = here.sight;
    let land = &sight.land;
    // A yard reaches no further than this from the spot it is known by.
    let reach = b.bounds.grown(130.0);
    let ring = Ring(vec![reach.lo, Spot::new(reach.hi.x, reach.lo.y), reach.hi, Spot::new(reach.lo.x, reach.hi.y)]);
    for id in land.tracts_in(&ring) {
        let t = &land.tracts[id];
        let Some(line) = sight.board.tracts.get(id) else { continue };
        let many = farms(t, line);
        if many == 0 { continue; }
        let houses = standing(t);
        let near_m = if houses.len() > 6 { 95.0 } else { 190.0 };
        for (n, (key, at)) in places(here, id, many, near_m).into_iter().enumerate() {
            if reach.holds(at) { farm(b, here, id, t, line, many, key, at, houses.get(n).copied()); }
        }
    }
}

/// Hectares that are ploughed, mown, grazed or planted.
pub(super) fn worked_ha(t: &Tract) -> [f64; 2] {
    let ha = |uses: &[Use]| seen::steps(uses.iter().map(|u| t.m2_of(*u)).sum::<i64>() as f64 / 10_000.0);
    [ha(&[Use::Plough, Use::Meadow, Use::Orchard]), ha(&[Use::Pasture])]
}

/// More houses than these are not drawn on one tract: there is no room for their yards.
const MOST: usize = 24;

/// One house of those that stand on a farm.
#[derive(Clone, Copy)]
struct Stands { build: BuildId, material: Option<MaterialId>, built: i32, storeys: u8, empty: bool, worn: u16 }

/// The houses of a tract, the oldest first, so that a new one takes a new place and the others keep theirs.
/// Of a row that is partly empty the last ones are.
fn standing(t: &Tract) -> Vec<Stands> {
    let mut rows: Vec<&land::Houses> = t.homes.iter().collect();
    rows.sort_by_key(|h| (h.built, h.build, h.material));
    let one = |h: &land::Houses, n: u32| Stands { build: h.build, material: h.material, built: h.built, storeys: h.storeys, empty: n + h.empty >= h.count, worn: h.worn[(n + h.empty >= h.count) as usize] };
    rows.into_iter().flat_map(|h| (0..h.count).map(move |n| one(h, n))).take(MOST).collect()
}

/// How many farmsteads stand on a tract: its houses, or the yards of a farm on whose land nobody lives.
pub(super) fn farms(t: &Tract, line: &TractLine) -> usize {
    let houses: u32 = t.homes.iter().map(|h| h.count).sum();
    if houses > 0 { (houses as usize).min(MOST) } else { yards(t, line) }
}

/// What tells one state of its houses from another, for whoever asks whether the picture has to be made anew.
pub(super) fn houses_told(t: &Tract) -> impl Iterator<Item = u64> + '_ { t.homes.iter().flat_map(|h| [h.build.0 as u64, h.built as u64, h.count as u64, h.empty as u64, h.worn[1] as u64 / 200]) }

fn yards(t: &Tract, line: &TractLine) -> usize {
    let [tilled, grazed] = worked_ha(t);
    if tilled + grazed < 2.0 || line.market.is_none() { return 0; }
    // The range is counted a tenth: it feeds a family from ten times the ground.
    let counts = tilled + grazed * if tilled < grazed * 0.1 { 0.1 } else { 0.6 };
    let hands = seen::steps(line.hands as f64);
    // The size of the fields that are drawn round it.
    let many = (counts / (field_ha(t, Some(line)) * given::FIELDS_A_FARM.value)).min(hands / given::HANDS_A_FARM.value);
    // A lone family has land in several tracts, and its house stands on one of them.
    if many < 1.0 { luck(t.key, "a lone farm").happens(many) as usize } else { (many.round() as usize).min(12) }
}

/// Where the farms of a tract stand: the first so many of the places of the land it was cut
/// from that lie in it and are fit to live on.
fn places(here: &Here, id: TractId, many: usize, apart_m: f64) -> Vec<(Key, Spot)> {
    let land = &here.sight.land;
    let mut first = id;
    while let Some(parent) = land.tracts[first].from { first = parent; }
    let (root, own) = (&land.tracts[first], &land.tracts[id]);
    let around = Around::of(here, &own.edge.bounds().grown(40.0));
    let box_ = root.edge.bounds();
    let mut out: Vec<(Key, Spot)> = Vec::new();
    for i in 0..PLACES {
        if out.len() >= many { break; }
        let key = root.key.and(i as u64);
        let own_luck = luck(key, "a place for a farm");
        let at = box_.lo;
        let at = Spot::new(
            at.x + ((box_.hi.x as f64 - at.x as f64) * own_luck.why("east").unit()) as i32,
            at.y + ((box_.hi.y as f64 - at.y as f64) * own_luck.why("north").unit()) as i32,
        );
        if !own.edge.holds(at) { continue; }
        let Some(u) = land.under(at) else { continue };
        if u.wet != Wet::Dry || u.slope > STEEP { continue; }
        // Not on top of the next farm, and not in anybody's way.
        if out.iter().any(|o| o.1.far(at) < apart_m) { continue; }
        let yard = Ring::rectangle(at, 84.0, 74.0, 0.0);
        if !around.is_free_ring(here.sight, &yard, &all_of) { continue; }
        out.push((key, at));
    }
    out
}

pub(super) fn first_worked(t: &Tract) -> i32 {
    t.held.iter().filter(|h| matches!(h.what, Use::Plough | Use::Meadow | Use::Pasture | Use::Orchard)).map(|h| h.since.year()).min().unwrap_or(1750)
}

/// The year in which somebody first worked the ground: the oldest farmland still held, and
/// for the old country some generations before anybody wrote it down.
fn begun(t: &Tract, own: Chance) -> i32 {
    let since = first_worked(t);
    if since <= 1752 { 1750 - own.why("how old the house is").below(90) as i32 } else { since + own.why("how soon they built").below(6) as i32 }
}

#[allow(clippy::too_many_arguments)]
fn farm(b: &mut Bench, here: &Here, id: TractId, t: &Tract, line: &TractLine, many: usize, key: Key, at: Spot, house: Option<Stands>) {
    let sight = here.sight;
    let land = &sight.land;
    let of = Thing::Tract(id);
    let year = here.year;
    let own = luck(key, "a farm");
    // From afar one farmstead stands for its neighbours too, and all of it is larger.
    let larger = super::afar::larger(b.size);
    if larger > 1.0 && !own.why("seen from afar").happens(maths::pow(larger, -1.4)) { return; }
    let [tilled, grazed] = worked_ha(t);
    let farm_ha = (tilled + grazed) / many as f64;
    let range = grazed > tilled * 4.0 && farm_ha > 120.0;
    let built = house.map_or_else(|| begun(t, own), |h| h.built);
    // What a family put up by itself has a woodpile and a privy, and no barn yet.
    let cabin = house.and_then(|h| sight.facts.builds.get(h.build)).is_some_and(|b| b.own_hands);

    // The yard lies along the hill, its house looking down it.
    let fall = land.under(at).map_or(0.0, |u| if u.slope > 0.02 { u.falls_to as f64 } else { own.why("which way it looks").between(0.0, maths::TAU) });
    let f = Frame::new(at, fall + QUARTER);
    let yard = Oblong::about(0.0, 0.0, if cabin { 34.0 } else { 62.0 }, if cabin { 30.0 } else { 50.0 });
    let wide = |o: Oblong| Oblong { u0: o.u0 * larger, v0: o.v0 * larger, u1: o.u1 * larger, v1: o.v1 * larger };
    b.taken.push((f.ring(wide(yard)), if cabin { GroundInk::Dirt } else { GroundInk::Yard }));
    if !cabin { b.taken.push((f.ring(wide(Oblong { u0: yard.u0, v0: yard.v0 - 12.0, u1: yard.u1 * 0.2, v1: yard.v0 })), GroundInk::Garden)); }

    let under = land.under(at).map_or(RockId(0), |u| u.rock);
    let town = line.market.and_then(|m| here.face(m));
    let hands = seen::steps(line.hands as f64);
    let empty = house.map_or(hands < 0.3, |h| h.empty);
    // As it stands in the book: what it is, of what its walls are, and how far gone.
    let house = house.map(|h| {
        let body = super::houses::body(&sight.facts, h.build);
        let name = sight.facts.builds.get(h.build).map_or("", |b| b.name.as_str());
        let washed = own.why("washed white").happens(0.35);
        let wall = match (body.style, name) {
            (Style::Cabin, "clay_cabin") => Ink::Mud,
            (Style::Cabin, "stone_cabin") => Ink::GreyStone,
            (Style::Cabin, _) => Ink::DarkTimber,
            (Style::Sod, _) => Ink::Mud,
            _ if h.material.is_none() => town.as_ref().map_or(Ink::GreyStone, |f| if washed { Ink::Limewash } else { f.wall }),
            _ => inks::wall(&sight.facts, h.material, under, h.built, own, own),
        };
        let roof = match (body.style, name) {
            (Style::Cabin, "clay_cabin" | "stone_cabin") => Ink::Thatch,
            (Style::Cabin | Style::SteepNorth, _) => Ink::DarkTimber,
            (Style::Sod, _) => Ink::Grass,
            (Style::CourtFlatRoof, _) => Ink::Limewash,
            (Style::RaisedDeepEaves, _) => if year < 1930 { Ink::Thatch } else { Ink::Tin },
            (Style::Cottage, _) if h.built < 1850 => Ink::Thatch,
            _ => if town.as_ref().is_some_and(|f| f.slates) { Ink::Slate } else { Ink::RedTile },
        };
        // The roof comes in some years before the walls.
        const BROKEN: u16 = 500;
        const OPEN: u16 = 850;
        let state = if h.empty && h.worn > OPEN { State::Roofless } else if h.empty && h.worn > BROKEN { State::Broken } else if h.empty { State::Empty } else { State::InUse };
        House { style: body.style, decade: decade(h.built), wide: dm(body.wide, 0.5), deep: dm(body.deep, 0.5), storeys: h.storeys.max(1), wall, roof, joined: [false; 2], shop: false, state }
    });
    let stands = |b: &mut Bench, what: PieceWhat, u: f64, v: f64, faces: f64, n: i64| {
        let spot = f.spot(u * larger, v * larger);
        let [wide, deep] = takes(b, &what);
        let item = Item::new(what, spot, faces, of).turn(turn_of(own.nth(n))).scaled(larger);
        // A barn is level though its yard is not; a rick or a cart stands as the ground does.
        if wide.max(deep) < 12.0 || b.detail == Detail::Far { return item.put(b); }
        let level = founded(b, &Frame::new(spot, faces - QUARTER).ring(Oblong::about(0.0, 0.0, wide, deep)));
        item.level(level).put(b);
    };
    let (front, back) = (f.angle - QUARTER, f.angle + QUARTER);
    // House at the garden, barns on the other sides, the yard open in the middle.
    if let Some(house) = house { stands(b, PieceWhat::House(house), if cabin { 0.0 } else { -12.0 }, if cabin { 4.0 } else { yard.v0 + 10.0 }, front, 0); }
    if cabin {
        if empty { return; }
        stands(b, PieceWhat::Farm(FarmPart::Woodpile), 13.0, 2.0, front, 1);
        if b.detail == Detail::Near && year < 1930 { stands(b, PieceWhat::Farm(FarmPart::Privy), -13.0, 11.0, front, 2); }
        return;
    }
    let barn_year = (built + own.why("the barn came later").below(40) as i32).min(year);
    let wide = (8.0 + farm_ha.sqrt() * 0.7).clamp(9.0, 16.0);
    stands(b, PieceWhat::Farm(FarmPart::Barn { decade: decade(barn_year), wide: dm(wide, 2.0) }), 2.0, yard.v1 - 11.0, front, 3);
    if range {
        stands(b, PieceWhat::Farm(FarmPart::Corral), yard.u1 + 34.0, 0.0, front, 4);
        b.taken.push((f.ring(Oblong::about(yard.u1 + 34.0, 0.0, 62.0, 48.0)), GroundInk::Dirt));
    }
    if b.detail == Detail::Far { return; }
    // Later ages put their own beside what stands.
    let beasts = line.herds.iter().map(|h| seen::steps(h.1 as f64)).sum::<f64>() / many as f64;
    // Corn and hay lie in ricks behind the barn, threshed and fed through the winter. How many stand
    // there in this week, and who threshes, is `fields::work`'s to say.
    let mut stead = Stead { tract: id, town: line.market, key, many, at, stacks: at, ricks: Vec::new(), floor: b.place(f.spot(2.0 * larger, (yard.v1 - 26.0) * larger), 0.05), beside: b.place(at, 0.05), turn: (front - QUARTER) as f32, cart: b.place(f.spot(-yard.u1 * 0.45, 3.0), 0.0), lane: None };
    let mut stacks: Option<Oblong> = None;
    if tilled + grazed > 5.0 && larger <= 1.0 {
        let around = Around::of(here, &Bounds::of(&[at]).grown(150.0));
        const EACH: [f64; 2] = [23.0, 14.5];
        let rows = if farm_ha > 45.0 { 4 } else { 3 };
        // And room beside them for the threshing machine and its engine.
        const SET_M: f64 = 17.0;
        let wide = [EACH[0] * 2.0 + 5.0, EACH[1] * rows as f64 + 3.0 + SET_M];
        // On whichever side nothing is in the way.
        let sides = [[yard.u1 + wide[0] / 2.0 + 1.0, 2.0], [yard.u0 - wide[0] / 2.0 - 1.0, 2.0], [0.0, yard.v1 + wide[1] / 2.0 + 1.0]];
        if let Some([u, v]) = sides.into_iter().find(|[u, v]| around.is_free_ring(sight, &f.ring(Oblong::about(*u, *v, wide[0], wide[1])), &all_of)) {
            let ring = Oblong::about(u, v, wide[0], wide[1]);
            b.taken.push((f.ring(ring), GroundInk::Dirt));
            stacks = Some(ring);
            stead.stacks = f.spot(u, v);
            stead.beside = b.place(f.spot(u, v + (wide[1] - SET_M) / 2.0), 0.05);
            for i in 0..2 * rows {
                let (column, row) = (i / rows, i % rows);
                let spot = f.spot(u + (column as f64 - 0.5) * EACH[0], v - SET_M / 2.0 + (row as f64 - (rows - 1) as f64 / 2.0) * EACH[1]);
                stead.ricks.push((b.place(spot, 0.0), f.angle as f32));
            }
        }
    }
    if larger <= 1.0 { b.steads.push(stead); }
    // They stand outside the old yard, wherever no road or stream is in the way.
    let mut wanted: Vec<(FarmPart, [f64; 2], [f64; 2], f64)> = Vec::new();
    if (1885..1985).contains(&year) && farm_ha > 15.0 && !range { wanted.push((FarmPart::DutchBarn, [yard.u1 - 12.0, yard.v1 + 13.0], [48.0, 24.0], front)); }
    if year >= 1960 && farm_ha > 40.0 {
        let shed = dm((14.0 + farm_ha.sqrt()).min(42.0), 4.0);
        wanted.push((FarmPart::SteelShed { wide: shed }, [-4.0, yard.v1 + 49.0], [shed as f64 / 10.0 * LARGE + 5.0, 45.0], front));
    }
    if year >= 1965 && beasts > 50.0 && !range { wanted.push((FarmPart::Parlour, [yard.u0 - 19.0, 4.0], [36.0, 64.0], f.angle)); }
    if year >= 1968 && beasts > 60.0 && !range { wanted.push((FarmPart::SlurryStore, [yard.u0 - 17.0, yard.v1 + 6.0], [24.0, 24.0], front)); }
    if year >= 1930 && tilled / many as f64 > 80.0 { wanted.push((FarmPart::GrainStore, [yard.u1 + 18.0, yard.v0 + 14.0], [33.0, 28.0], back)); }
    if !wanted.is_empty() {
        let around = Around::of(here, &Bounds::of(&[at]).grown(150.0));
        for (n, (part, [u, v], [w, d], faces)) in wanted.into_iter().enumerate() {
            let own = Oblong::about(u, v, w, d);
            if stacks.is_some_and(|s| own.u0 < s.u1 && s.u0 < own.u1 && own.v0 < s.v1 && s.v0 < own.v1) { continue; }
            let ring = f.ring(own);
            if !around.is_free_ring(sight, &ring, &all_of) { continue; }
            b.taken.push((ring, GroundInk::Yard));
            stands(b, PieceWhat::Farm(part), u, v, faces, 20 + n as i64);
        }
    }
    // Cattle in a low range along the side, corn on stones where no rat comes.
    if year < 1965 && beasts > 8.0 && !range { stands(b, PieceWhat::Farm(FarmPart::Byre { decade: decade(barn_year) }), yard.u0 + 9.0, 6.0, f.angle, 13); }
    if (1750..1910).contains(&year) && tilled / many as f64 > 12.0 { stands(b, PieceWhat::Farm(FarmPart::Granary), yard.u1 - 20.0, yard.v0 + 6.0, front, 14); }
    if year >= 2008 && tilled / many as f64 > 60.0 { stands(b, PieceWhat::Farm(FarmPart::Mast), yard.u1 - 5.0, yard.v1 - 5.0, front, 17); }
    if year >= 1955 && beasts > 30.0 { stands(b, PieceWhat::Farm(FarmPart::Silo { decade: decade(year - 8) }), yard.u0 + 8.0, yard.v1 - 8.0, front, 12); }
    if empty { return; }
    // Near by a cart stands in the yard, or whatever machine the farm has: `fields::work` knows which.
    if b.size > crate::fields::work::SEEN {
        let cart = Vehicle { what: if year < 1935 { VehicleWhat::Cart } else { VehicleWhat::Tractor }, decade: decade(year - 5), load: Load::Empty };
        stands(b, PieceWhat::Vehicle(cart), -yard.u1 * 0.45, 3.0, f.angle, 15);
    }
    if b.detail != Detail::Near { return; }
    if year < 1930 { stands(b, PieceWhat::Farm(FarmPart::Privy), yard.u0 + 5.0, yard.v0 + 5.0, front, 16); }
    people::about(b, f.spot(4.0, 0.0), 1.0, 7.0, (hands / many as f64).round().clamp(1.0, 3.0) as usize, PersonState::Carrying, key, None, of);
}

// ---------------------------------------------------------------- farm buildings with a site

/// Greenhouses, fish ponds, a beach where boats are drawn up, an ice house.
pub(super) fn site(b: &mut Bench, here: &Here, id: SiteId, site: &Site) {
    let of = Thing::Site(id);
    let sight = here.sight;
    let build = here.ix.built_on.get(&id).map(|x| x.0).or_else(|| here.ix.rising_on.get(&id)?.iter().find_map(|p| match &sight.board.projects[*p].what { board::ProjectWhat::Plant { build, .. } => Some(*build), _ => None }));
    let name = build.and_then(|x| sight.facts.builds.get(x)).map_or("", |x| x.name.as_str());
    let rising = here.rise(id);
    let year = here.year;
    let Some(mut yard) = Yard::of(site, 1.0) else { return };
    let whole = yard.span();
    let (frame, level) = (yard.frame, site.level_m);
    let own = luck(site.key, "a farm building");
    let ink = match name { "fish_landing" => GroundInk::Beach, "fish_ponds" => GroundInk::Meadow, "greenhouse" => GroundInk::Garden, _ => GroundInk::Yard };
    b.taken.push((site.edge.clone(), ink));
    let part = |what, w: f64, d: f64, t: f64, wall| PieceWhat::Plant(PlantPart { what, decade: decade(site.since.year()), wide: dm(w, 1.0), deep: dm(d, 1.0), tall: dm(t, 0.5), wall, state: State::InUse });
    let area = site.edge.area_m2();
    let mut row = |b: &mut Bench, what: PieceWhat, size: [f64; 2], many: usize| {
        for i in 0..many {
            let near = [whole.u0 + whole.wide() * ((i % 4) as f64 + 0.5) / 4.0, whole.v0 + whole.deep() * 0.5];
            let Some((o, turned)) = yard.take_either(size[0] * LARGE, size[1] * LARGE, near, 1.2) else { break };
            let [u, v] = o.middle();
            let faces = frame.angle - QUARTER + if turned { QUARTER } else { 0.0 };
            let turn = turn_of(own.nth(i as i64));
            // A boat that is drawn up has nobody at her oars.
            let turn = if matches!(what, PieceWhat::Vehicle(_)) { 4 + turn % 4 } else { turn };
            Item::new(what.clone(), frame.spot(u, v), faces, of).turn(turn).level(level).risen(rising.map_or(1.0, |r| r.done)).put(b);
            if i == 0 && rising.is_some_and(|r| r.scaffold) { super::scaffolds::heaps(b, frame.spot(u, v), faces, [size[0], size[1], 3.0], level, of); }
        }
    };
    match name {
        "greenhouse" => row(b, part(PlantWhat::Glasshouse, 14.0, 5.0, 2.5, Ink::Glass), [14.0, 5.0], ((area / 900.0).ceil() as usize).clamp(1, 24)),
        "fish_ponds" => row(b, part(PlantWhat::Pond, 18.0, 11.0, 0.5, Ink::Mud), [18.0, 11.0], ((area / 2600.0).ceil() as usize).clamp(1, 16)),
        "fish_landing" => {
            row(b, PieceWhat::Way(kit::WayPart::Quay { long: 90 }), [9.0, 6.0], 1);
            row(b, part(PlantWhat::Workshop, 5.0, 4.0, 2.8, Ink::DarkTimber), [5.0, 4.0], 2);
            // Boats come when there is somewhere to draw them up.
            if rising.is_some() { return; }
            let boat = PieceWhat::Vehicle(Vehicle { what: VehicleWhat::Rowboat, decade: decade(year), load: Load::Empty });
            row(b, boat, [1.6, 4.5], ((area / 300.0) as usize).clamp(2, 9));
        }
        "farmyard" | "" => row(b, PieceWhat::Farm(FarmPart::Barn { decade: decade(site.since.year()), wide: 140 }), [14.0, 7.5], ((area / 2400.0).ceil() as usize).clamp(1, 6)),
        _ => row(b, part(PlantWhat::Workshop, 9.0, 6.0, 3.5, Ink::GreyStone), [9.0, 6.0], 1),
    }
}
