//! One house: how large it is, what it is built of, and what stands round it.
//!
//! The kind of house, its storeys and its year are the economy's. The picture gives it a
//! front and a depth from the ground that such a house takes, and a wall and a roof from what
//! it was built of.

use super::given;
use super::index::{Face, Here, Index};
use super::inks;
use super::put::*;
use crate::inner::Bench;
use base::*;
use board::{ProjectWhat, Thing};
use facts::{Build, BuildKind, Catalogue};
use kit::{Detail, FarmPart, FieldPart, House, PieceWhat, State, Style, Vehicle, VehicleWhat};
use land::StreetPlan;
use record::Sight;

/// The forms of design page 17, by the names the facts give them. A house that is in the
/// facts and not here is drawn as whatever it is most like.
pub(super) fn style(all: &Catalogue, build: BuildId) -> Style {
    let Some(b) = all.builds.get(build) else { return Style::Cottage };
    match b.name.as_str() {
        "log_cabin" => Style::Cabin,
        "sod_house" => Style::Sod,
        "cottage" => Style::Cottage,
        "farmhouse" => Style::Farmhouse,
        "timber_town_house" => Style::TimberFrame,
        "plain_town_house" => Style::PlainFront,
        "weaver_cottage" => Style::WeaverCottage,
        "brick_terrace" => Style::Terrace,
        "bay_terrace" => Style::BayTerrace,
        "villa" => Style::Villa,
        "court_block" => Style::CourtBlock,
        "flats_over_shops" => Style::OverShops,
        "semi_pair" => Style::Pair,
        "detached_house" => Style::Detached,
        "council_estate" => Style::Estate,
        "bungalow" => Style::Bungalow,
        "low_flats" => Style::LowFlats,
        "slab_block" => Style::Slab,
        "tower_block" => Style::Tower,
        "balcony_flats" => Style::BalconyFlats,
        "stepped_flats" => Style::SteppedFlats,
        "steep_roof_house" => Style::SteepNorth,
        "white_house" => Style::WhiteLowTile,
        "desert_courthouse" => Style::CourtFlatRoof,
        "raised_house" => Style::RaisedDeepEaves,
        "fronted_terrace" => Style::FrontedTerrace,
        "back_to_backs" => Style::BackToBacks,
        "tenement" => Style::Tenement,
        _ => {
            let (most, crowded) = (b.storeys[1], b.yard_m2 < 2.0 * b.floor_m2);
            match (most, crowded) {
                (13.., _) => Style::Tower,
                (6..=12, _) => Style::BalconyFlats,
                (4..=5, _) => Style::LowFlats,
                (_, true) => Style::Terrace,
                _ if b.knows.is_empty() => Style::Cottage,
                _ => Style::Detached,
            }
        }
    }
}

/// Houses of this kind stand wall to wall.
pub(super) fn joins(style: Style) -> bool {
    matches!(style, Style::Terrace | Style::BayTerrace | Style::PlainFront | Style::TimberFrame | Style::WeaverCottage | Style::OverShops | Style::Estate | Style::CourtBlock | Style::FrontedTerrace | Style::BackToBacks | Style::Tenement)
}

/// How far back from the paving a house stands, in life.
fn front_garden(style: Style) -> f64 {
    match style {
        Style::BayTerrace => 0.8,
        Style::Villa | Style::Tower | Style::Slab => 5.0,
        Style::Pair | Style::Detached | Style::Bungalow | Style::LowFlats | Style::BalconyFlats | Style::SteppedFlats => 3.0,
        Style::Farmhouse | Style::Cottage | Style::SteepNorth | Style::RaisedDeepEaves | Style::Cabin | Style::Sod => 1.2,
        Style::Estate => 1.5,
        _ => 0.3,
    }
}

/// A house's body in metres of life, and the street it takes as drawn.
#[derive(Clone, Copy, Debug)]
pub(super) struct Body {
    pub style: Style,
    pub wide: f64,
    pub deep: f64,
    /// Its long side runs back from the street.
    pub endways: bool,
    /// Metres of street as drawn, one drawn house standing for several.
    pub front: f64,
    /// From the paving to the back wall, as drawn.
    pub reach: f64,
    pub back: f64,
}

/// `each` real houses to one entry of the books: ten in an estate.
pub(super) fn body(all: &Catalogue, build: BuildId) -> Body {
    let style = style(all, build);
    let (floor, yard) = all.builds.get(build).map_or((40.0, 300.0), |b| (b.floor_m2.max(12.0), b.yard_m2.max(0.0)));
    let homes = homes_in(style);
    let plot = (floor + yard) / homes;
    let floor = floor / homes;
    // The same frontage as `towns` gives a house, so that a street that is full there is full
    // here.
    let front = (plot / 2.5).sqrt().clamp(5.0, 60.0);
    // The side of the ground that one drawn house has for itself.
    let side = (plot * LARGE).sqrt();
    let aspect = |wide_to_deep: f64| ((floor * wide_to_deep).sqrt(), (floor / wide_to_deep).sqrt());
    let (wide, deep) = match style {
        Style::Terrace | Style::BayTerrace | Style::WeaverCottage | Style::PlainFront | Style::TimberFrame | Style::OverShops => {
            let wide = front.clamp(4.5, 8.0);
            (wide, (floor / wide).clamp(5.0, 11.0))
        }
        Style::Estate => (6.0, (floor / 6.0).clamp(6.0, 9.0)),
        Style::CourtBlock => { let s = (floor * 1.3).sqrt().clamp(23.0, 36.0); (s, s) }
        Style::CourtFlatRoof => { let s = (floor * 1.15).sqrt().clamp(10.0, 16.0); (s, s) }
        Style::Tower => { let s = floor.sqrt().clamp(16.0, 24.0); (s, s) }
        Style::LowFlats => ((floor / 11.0).max(18.0), 11.0),
        // One house of a row that was drawn in one: a piece holds several homes.
        Style::FrontedTerrace => (27.0, 9.0),
        Style::BackToBacks => (19.0, 9.0),
        Style::Tenement => (20.0, 10.0),
        Style::Slab => ((floor / 12.0).max(26.0), 12.0),
        Style::BalconyFlats => ((floor / 14.0).max(20.0), 14.0),
        Style::SteppedFlats => ((floor / 20.0).max(24.0), 18.0),
        Style::SteepNorth => { let (a, b) = aspect(1.3); (b, a) }
        _ => aspect(1.35),
    };
    // Nothing is drawn so large that it would stand on its neighbour's ground. What is too
    // long for that has fewer bays.
    let most = match style {
        Style::CourtBlock => wide,
        _ if joins(style) => wide,
        _ => (0.8 * side / LARGE).max(5.0),
    };
    let (wide, deep) = (wide.min(most), deep.min(most.max(6.0)));
    let endways = matches!(style, Style::Slab | Style::LowFlats) && wide > 1.6 * deep;
    let across = if endways { deep } else { wide };
    let into = if endways { wide } else { deep };
    let drawn = across * LARGE;
    let front = if joins(style) { drawn } else { (front * LARGE).clamp(drawn + 3.0, drawn + 16.0) };
    let back = front_garden(style) * LARGE;
    Body { style, wide, deep, endways, front, reach: back + into * LARGE, back }
}

/// Homes that one entry of the books holds side by side: an estate is counted by the ten.
pub(super) fn homes_in(style: Style) -> f64 { if style == Style::Estate { 10.0 } else { 1.0 } }

/// How far the deepest house of a street reaches back from its paving, as drawn.
pub(super) fn deepest(sight: &Sight, ix: &Index, id: StreetId) -> f64 {
    let s = &sight.land.streets[id];
    let stands = s.houses.iter().filter(|h| h.count > 0).map(|h| h.build);
    let rises = ix.rising_in.get(&id).into_iter().flatten().filter_map(|p| match &sight.board.projects[*p].what {
        ProjectWhat::Homes { build, .. } => Some(*build),
        _ => None,
    });
    stands.chain(rises).map(|b| body(&sight.facts, b).reach).fold(0.0, f64::max)
}

/// Shops are in houses that stand close to the street and to each other.
pub(super) fn may_have_shop(all: &Catalogue, build: BuildId) -> bool {
    all.builds.get(build).is_some_and(|b: &Build| b.kind == BuildKind::Home && b.yard_m2 < 3.0 * b.floor_m2 && b.storeys[1] >= 2)
}

/// One house where it will stand.
pub(super) struct Plot {
    /// Its own, and that of the houses built with it.
    pub key: Key,
    pub row: Key,
    pub build: BuildId,
    pub material: Option<MaterialId>,
    pub built: i32,
    pub storeys: u8,
    pub body: Body,
    /// The middle of its front at the edge of the paving, the way the street runs there, and
    /// on which side of it: 1 to the left, -1 to the right.
    pub at: Spot,
    pub angle: f64,
    pub side: f64,
    /// Metres behind the first row.
    pub behind: f64,
    /// Has neighbours wall to wall towards the beginning of the street, and towards its end.
    pub joined: [bool; 2],
    /// Several joined houses drawn as one long one, from afar.
    pub many: u32,
    pub empty: bool,
    pub shop: bool,
    /// Still going up: how far.
    pub rising: Option<f32>,
}

impl Plot {
    pub fn frame(&self) -> Frame { Frame::new(self.at, self.angle) }
    /// The middle of the house.
    pub fn stands(&self) -> Spot { self.frame().spot(0.0, self.side * (self.behind + (self.body.back + self.body.reach) / 2.0)) }
    pub fn ground(&self) -> Oblong {
        let (a, b) = (self.behind + self.body.back, self.behind + self.body.reach);
        let across = if self.body.endways { self.body.deep } else { self.body.wide } * LARGE * self.many as f64;
        Oblong { u0: -across / 2.0, u1: across / 2.0, v0: (self.side * a).min(self.side * b), v1: (self.side * a).max(self.side * b) }
    }
}

pub(super) fn put(b: &mut Bench, here: &Here, face: Option<&Face>, street: StreetId, p: &Plot) {
    let at = p.stands();
    if !b.mine(at) { return; }
    let all = &*here.sight.facts;
    let own = luck(p.key, "a house");
    let place = face.map_or(own, |f| f.luck);
    let under = here.sight.land.under(at).map_or(RockId(0), |u| u.rock);
    // Neighbours in a row were put up at once and of one stuff.
    let of_row = if joins(p.body.style) { luck(p.row, "a row") } else { own };
    let wall = inks::wall(all, p.material, under, p.built, place, of_row);
    let wall = if p.body.style == Style::WhiteLowTile { kit::Ink::Limewash } else { wall };
    let state = state_of(here.year, p, own);
    // In the kit the side of x comes first towards the right as one looks at the front; that
    // is towards the beginning of the street for houses on its left.
    let joined = if p.side > 0.0 { [p.joined[1], p.joined[0]] } else { p.joined };
    let what = PieceWhat::House(House {
        style: p.body.style,
        decade: decade(p.built),
        wide: dm(p.body.wide * p.many as f64, 0.5),
        deep: dm(p.body.deep, 0.5),
        storeys: p.storeys.max(1),
        wall,
        roof: inks::roof(all, p.build, p.built, face.is_some_and(|f| f.slates)),
        joined,
        shop: p.shop || p.body.style == Style::OverShops,
        state,
    });
    // It looks at the street, unless its end is turned to it.
    let to_street = p.angle - p.side * QUARTER;
    let faces = if p.body.endways { to_street + QUARTER } else { to_street };
    let level = floor_level(b, p);
    let of = Thing::Street(street);
    Item::new(what, at, faces, of).turn(turn_of(own)).level(level).risen(p.rising.unwrap_or(1.0)).put(b);
    plinth(b, p, level);
    if let Some(done) = p.rising {
        super::scaffolds::round(b, at, faces, [p.body.wide * p.many as f64, p.body.deep, p.storeys.max(1) as f64 * 3.0 + 2.0], level, done, here.year, of);
        return;
    }
    if b.detail != Detail::Far { round_it(b, here, face, p, street, state, level, own); }
}

/// A street empties before its houses go, and a house that nobody has lived in for long
/// loses its windows and then its roof. How long is not kept, so its age stands in for it.
fn state_of(year: i32, p: &Plot, own: Chance) -> State {
    if !p.empty { return State::InUse; }
    let old = year - p.built;
    let falls = own.why("how it is falling in").unit();
    if old > 90 && falls < 0.08 { State::Roofless } else if old > 60 && falls < 0.3 { State::Broken } else { State::Empty }
}

/// A house stands level with its door. Uphill it is dug in, downhill it has a plinth.
fn floor_level(b: &Bench, p: &Plot) -> f32 {
    let f = p.frame();
    let g = p.ground();
    let v = if p.side > 0.0 { g.v0 } else { g.v1 };
    [g.u0, 0.0, g.u1].iter().map(|u| b.ground(f.spot(*u, v))).fold(f32::MIN, f32::max) + 0.05
}

fn plinth(b: &mut Bench, p: &Plot, level: f32) {
    if b.detail == Detail::Far { return; }
    let ring = p.frame().ring(p.ground());
    let low = ring.0.iter().map(|s| b.ground(*s)).fold(f32::MAX, f32::min);
    if level - low < 0.35 { return; }
    let tract = tract_of(b, p.at);
    block(b, &ring, low - 0.5, level, crate::GroundInk::Masonry, crate::GroundInk::Masonry, tract);
}

/// Hedge, shed, woodpile, privy and car.
#[allow(clippy::too_many_arguments)]
fn round_it(b: &mut Bench, here: &Here, face: Option<&Face>, p: &Plot, street: StreetId, state: State, level: f32, own: Chance) {
    if p.behind > 0.0 || p.many > 1 { return; }
    let of = Thing::Street(street);
    let year = here.year;
    let f = p.frame();
    let half = p.body.front / 2.0;
    let gap = half - p.ground().wide() / 2.0;
    let lived_in = state == State::InUse;
    let side = p.side;
    let to_street = p.angle - side * QUARTER;
    let gardens = matches!(p.body.style, Style::Villa | Style::Pair | Style::Detached | Style::Bungalow | Style::Farmhouse | Style::SteepNorth);

    if gardens && p.body.back > 4.0 && gap > 2.0 {
        // A hedge along the street on one side of the gate. One piece of it is ten metres.
        const HEDGE_M: f64 = 10.0;
        let u = half - HEDGE_M * LARGE / 2.0;
        if u > 0.0 && own.why("a hedge").happens(0.7) { Item::new(PieceWhat::Field(FieldPart::Hedge), f.spot(u, side * 1.8), to_street, of).turn(turn_of(own)).put(b); }
    }
    // A car beside the house, where there is room for one, or before it at the kerb.
    let cars = face.map_or(0.0, |f| f.cars) as f64 * 2.4;
    if lived_in && cars > 0.0 && own.why("a car").happens(cars) {
        let made = year - own.why("how old the car is").below(12) as i32;
        let car = PieceWhat::Vehicle(Vehicle { what: VehicleWhat::Car, decade: decade(made), load: kit::Load::Empty });
        let turn = turn_of(own.why("which car"));
        if gap * 2.0 > 6.0 {
            Item::new(car, f.spot(half - gap * 0.9 - 0.5, side * (p.body.back + 8.0)), to_street, of).turn(turn).put(b);
        } else if has_kerb(here.sight.land.streets[street].plan) && own.why("at the kerb").happens(0.5) {
            Item::new(car, f.spot(0.0, -side * 2.4), p.angle + if side > 0.0 { 0.0 } else { maths::PI }, of).turn(turn).put(b);
        }
    }
    if b.detail != Detail::Near || gap < 3.2 { return; }
    let behind = side * (p.body.reach - 3.0);
    if year < 1930 && face.is_none_or(|f| f.piped < 0.5) && lived_in {
        Item::new(PieceWhat::Farm(FarmPart::Privy), f.spot(-half + 1.8, behind), to_street, of).turn(turn_of(own)).level(level).put(b);
    }
    if matches!(p.body.style, Style::Cabin | Style::Sod | Style::Cottage | Style::SteepNorth) && year < 1950 && lived_in {
        Item::new(PieceWhat::Farm(FarmPart::Woodpile), f.spot(half - 1.6, side * (p.body.back + 5.0)), p.angle, of).turn(turn_of(own)).put(b);
    }
}

/// May a car stand before a house? On the roads through a town others have to pass.
fn has_kerb(plan: StreetPlan) -> bool { !matches!(plan, StreetPlan::OldRoad | StreetPlan::Lane) }

/// How many houses are drawn for so many real ones.
pub(super) fn drawn(count: u32, homes: f64) -> u32 { if count == 0 { 0 } else { ((count as f64 * homes / LARGE).round() as u32).max(1) } }

/// People about in a street with so many drawn houses.
pub(super) fn walkers(houses: usize) -> usize { (houses as f64 / given::HOUSES_A_WALKER.value).round() as usize }
