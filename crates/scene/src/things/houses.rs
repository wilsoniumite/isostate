//! One house: how large it is, what it is built of, and what stands round it.
//!
//! The kind of house, its storeys and its year are the economy's. The picture gives it a
//! front and a depth from the ground that such a house takes, and a wall and a roof from what
//! it was built of.

use super::given;
use super::index::{Face, Here};
use super::afar::Block;
use super::places::Plot;
use super::put::*;
use super::{inks, seen};
use crate::inner::Bench;
use base::*;
use board::{ProjectState, Thing};
use facts::{Build, BuildKind, Catalogue};
use kit::{Detail, FarmPart, FieldPart, House, PieceWhat, State, Style, Vehicle, VehicleWhat};
use land::{Houses, Street, StreetPlan};

/// The forms of design page 17, by the names the facts give them. A house that is in the
/// facts and not here is drawn as whatever it is most like.
pub(super) fn style(all: &Catalogue, build: BuildId) -> Style {
    let Some(b) = all.builds.get(build) else { return Style::Cottage };
    match b.name.as_str() {
        "log_cabin" | "first_cabin" | "clay_cabin" | "stone_cabin" => Style::Cabin,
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
    /// From the paving to the back wall, and to the front one, as drawn.
    pub reach: f64,
    pub back: f64,
    /// Real homes side by side in one entry of the books.
    pub homes: f64,
}

/// One house of a kind, by the ground that the books give it.
pub(super) fn body(all: &Catalogue, build: BuildId) -> Body {
    let style = style(all, build);
    let Some(b) = all.builds.get(build) else { return Body { style, wide: 7.0, deep: 6.0, endways: false, front: 20.0, reach: 18.0, back: 3.0, homes: 1.0 } };
    // The same frontage as whoever lays out a street gives it, so that a street that is full in
    // the books is full here. An estate is entered by the ten.
    let plot = land::plot_of(b);
    let homes = plot.homes;
    let (floor, m2) = (b.floor_m2.max(12.0) / homes, (b.floor_m2 + b.yard_m2) / homes);
    let front = plot.front_m / homes;
    // The side of the ground that one drawn house has for itself.
    let side = (m2 * LARGE).sqrt();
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
    let front = if joins(style) { drawn } else { (front * LARGE).clamp(drawn + 2.0, drawn + 18.0) };
    let back = front_garden(style) * LARGE;
    Body { style, wide, deep, endways, front, reach: back + into * LARGE, back, homes }
}

/// Shops are in houses that stand close to the street and to each other.
pub(super) fn may_have_shop(all: &Catalogue, build: BuildId) -> bool {
    all.builds.get(build).is_some_and(|b: &Build| b.kind == BuildKind::Home && b.yard_m2 < 3.0 * b.floor_m2 && b.storeys[1] >= 2)
}

/// The houses of one sort in a street.
type Sort = (BuildId, i32, u8);

/// Houses of each sort that were let go: the share of them, and how far gone they are. A house that waits for its next tenant
/// looks like those next door, whoever owns it keeps it up, and who is at home one cannot see from the street. Where nobody is
/// expected any more it is mended no longer, and after some years it is further gone than the worst of those that are lived in.
/// How many are that far gone does not change when one more is let or left, for that is one of the better ones. By all that
/// stand empty a house was boarded up and lived in by turns.
pub(super) fn let_go(here: &Here, s: &Street) -> Vec<(Sort, f64, f64)> {
    // Where the town is gone nobody comes back.
    let ended = here.sight.board.towns.get(s.town).is_some_and(|t| t.gone.is_some_and(|g| g <= here.sight.day));
    // A street may stand empty altogether for a fortnight, between those who moved out and those who move in. There is nobody
    // next door to hold its houses against, and they show it when they are half gone.
    let bare = s.houses.iter().all(|h| h.empty >= h.count);
    let gone = |h: &Houses| h.empty as f64 * if ended { 1.0 } else { h.past(1, if bare { Houses::UNLIKE } else { h.worn[0] as f64 } + Houses::UNLIKE) };
    let mut out: Vec<(Sort, f64, u32, f64)> = Vec::new();
    for h in &s.houses {
        let sort = (h.build, h.built, h.storeys);
        let n = out.iter().position(|e| e.0 == sort).unwrap_or_else(|| { out.push((sort, 0.0, 0, 0.0)); out.len() - 1 });
        let (_, many, count, worn) = &mut out[n];
        *count += h.count;
        if gone(h) > 0.0 {
            *many += gone(h);
            *worn = worn.max(seen::share(h.worn[1] as f32 / 1000.0) as f64);
        }
    }
    out.into_iter().map(|(sort, many, count, worn)| (sort, seen::share((many / count.max(1) as f64) as f32) as f64, worn)).filter(|e| e.1 > 0.0).collect()
}

/// What a street tells of its houses today.
pub(super) struct Today { let_go: Vec<(Sort, f64, f64)>, shops: u32 }

impl Today {
    pub fn of(here: &Here, id: StreetId, face: Option<&Face>) -> Today {
        let shops = face.and_then(|f| f.shops.get(&id)).map_or(0, |n| (*n as f64 / LARGE).ceil() as u32);
        Today { let_go: let_go(here, &here.sight.land.streets[id]), shops }
    }
    fn of_sort(&self, p: &Plot) -> (f64, f64) { self.let_go.iter().find(|e| e.0 == (p.build, p.built, p.storeys)).map_or((0.0, 0.0), |e| (e.1, e.2)) }
    pub fn is_empty(&self, p: &Plot) -> bool { p.fell.is_some() || p.rising.is_none() && luck(p.key, "nobody lives there").unit() < self.of_sort(p).0 }
    /// How far gone an empty house is, from sound to fallen: the middle of its row, and it is a
    /// little better or worse than that.
    fn worn(&self, p: &Plot, own: Chance) -> f64 {
        self.of_sort(p).1 + own.why("how it is falling in").between(-1.0, 1.0) * land::Houses::UNLIKE / 1000.0
    }
    /// The shops of a street are in the houses nearest to the market place.
    fn is_shop(&self, all: &Catalogue, p: &Plot) -> bool { p.behind == 0.0 && p.rising.is_none() && p.fell.is_none() && p.from_market < self.shops && may_have_shop(all, p.build) }
}

/// What the walls and the roof of a house look like.
fn stuff_of(here: &Here, face: Option<&Face>, p: &Plot) -> [kit::Ink; 2] {
    let all = &*here.sight.facts;
    let own = luck(p.key, "a house");
    let place = face.map_or(own, |f| f.luck);
    let under = here.sight.land.under(p.stands()).map_or(RockId(0), |u| u.rock);
    // Neighbours in a row were put up at once and of one stuff.
    let of_row = if joins(p.body.style) { luck(p.row, "a row") } else { own };
    let wall = if p.body.style == Style::WhiteLowTile { kit::Ink::Limewash } else { inks::wall(all, p.material, under, p.built, place, of_row) };
    [wall, inks::roof(all, p.build, p.built, face.is_some_and(|f| f.slates), of_row)]
}

/// One roof of a town that is seen from afar: a great house as it is, and any others as a row.
pub(super) fn from_afar(b: &mut Bench, here: &Here, face: Option<&Face>, p: &Plot, block: &Block, larger: f64) {
    let [wall, roof] = stuff_of(here, face, p);
    let of = Thing::Street(p.street);
    let tall = LARGE * larger;
    let own = turn_of(luck(p.key, "a house"));
    if block.great {
        let what = House { style: p.body.style, decade: decade(p.built), wide: dm(p.body.wide, 0.5), deep: dm(p.body.deep, 0.5), storeys: p.storeys.max(1), wall, roof, joined: [false; 2], shop: false, state: State::InUse };
        return Item::new(PieceWhat::House(what), block.at, block.faces, of).turn(own).sized([block.long / p.body.wide, tall, block.deep / p.body.deep]).put(b);
    }
    // A house of a row, front and depth, as the kit draws it.
    const HOUSE_M: [f64; 2] = [6.2, 3.7];
    let many = (block.long / tall / HOUSE_M[0]).round().max(1.0);
    let wide = many * HOUSE_M[0];
    let floors = (block.storeys as u8).clamp(2, 4);
    let what = House { style: Style::Terrace, decade: decade(p.built).min(193), wide: dm(wide, 0.1), deep: dm(HOUSE_M[1], 0.1), storeys: floors, wall, roof, joined: [false; 2], shop: false, state: State::InUse };
    let high = tall * match block.storeys as u32 { 0 | 1 => 0.7, 5.. => 1.2, _ => 1.0 };
    Item::new(PieceWhat::House(what), block.at, block.faces, of).turn(own % 4).sized([block.long / wide, high, block.deep / HOUSE_M[1]]).put(b);
}

/// Puts up a house. `free`: may something small stand on a spot of its yard?
pub(super) fn put(b: &mut Bench, here: &Here, face: Option<&Face>, today: &Today, p: &Plot, free: &dyn Fn(Spot) -> bool) {
    let at = p.stands();
    if !b.mine(at) { return; }
    let all = &*here.sight.facts;
    let own = luck(p.key, "a house");
    let [wall, roof] = stuff_of(here, face, p);
    let empty = today.is_empty(p);
    let line = p.rising.map(|id| &here.sight.board.projects[id]);
    // Walls that somebody left before there was a roof on them.
    let left = line.is_some_and(|l| l.state == ProjectState::GivenUp);
    let state = if left { State::Roofless } else if empty { state_of(today.worn(p, own)) } else { State::InUse };
    if let Some(fell) = p.fell {
        // Two walls and a chimney at first, and in the end a rim under the nettles.
        let left = 1.0 - ((here.year - fell) as f64 / 60.0).clamp(0.0, 1.0);
        let high = (0.4 + 2.8 * left * left) * own.why("how much of the walls stands").between(0.35, 1.0);
        let what = PieceWhat::Ruin { wide: dm(p.body.wide, 0.5), deep: dm(p.body.deep, 0.5), tall: dm(high.max(0.4), 0.4) };
        return Item::new(what, at, p.angle - p.side * QUARTER, Thing::Street(p.street)).turn(turn_of(own)).put(b);
    }
    // In the kit the side of x comes first towards the right as one looks at the front; that
    // is towards the beginning of the street for houses on its left.
    let joined = if p.side > 0.0 { [p.joined[1], p.joined[0]] } else { p.joined };
    let what = PieceWhat::House(House {
        style: p.body.style,
        decade: decade(p.built),
        wide: dm(p.body.wide, 0.5),
        deep: dm(p.body.deep, 0.5),
        storeys: p.storeys.max(1),
        wall,
        roof,
        joined,
        shop: p.body.style == Style::OverShops || (!empty && today.is_shop(all, p)),
        state,
    });
    // It looks at the street, unless its end is turned to it.
    let to_street = p.angle - p.side * QUARTER;
    let faces = if p.body.endways { to_street + QUARTER } else { to_street };
    let level = floor_level(b, p);
    let of = Thing::Street(p.street);
    let risen = line.map(|l| seen::done(l.share_done));
    let item = Item::new(what, at, faces, of).turn(turn_of(own)).risen(risen.unwrap_or(1.0));
    item.level(level).put(b);
    plinth(b, p, level);
    if let Some(done) = risen {
        // Whoever gave it up took his poles along. The walls he left.
        if !left { super::scaffolds::round(b, at, faces, [p.body.wide, p.body.deep, p.storeys.max(1) as f64 * 3.0 + 2.0], level, done, here.year, of); }
        return;
    }
    if b.detail != Detail::Far { round_it(b, here, face, p, state, level, own, free); }
}

/// A street empties before its houses go, and a house that nobody has lived in for long
/// loses its windows and then its roof. How far gone it is the land knows (`land::Houses::worn`):
/// where somebody mends it, it only stands empty.
fn state_of(worn: f64) -> State { if worn > 0.8 { State::Roofless } else if worn > 0.4 { State::Broken } else { State::Empty } }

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

/// The garage of a house whose people have a car: where it stands on the plot, so far along the street from the
/// middle of the house and so far back from the paving, how much it takes along the street and across, and the ten
/// years of its own. `aside`: its door looks at the drive and not at the street.
pub(super) struct Garage { pub u: f64, pub v: f64, pub size: [f64; 2], pub decade: u8, pub aside: bool }

/// It stands behind the line of the house, at the end of a drive. Whoever has no room for the two keeps his car
/// before the door.
pub(super) fn garage(b: &Bench, here: &Here, face: Option<&Face>, p: &Plot) -> Option<Garage> {
    // Nobody built one before there were cars to put into it.
    const SINCE: i32 = 1908;
    if p.behind > 0.0 || p.rising.is_some() || p.fell.is_some() || here.year < SINCE { return None; }
    if !matches!(p.body.style, Style::Villa | Style::Pair | Style::Detached | Style::Bungalow | Style::Farmhouse | Style::SteepNorth) { return None; }
    let own = luck(p.key, "a house");
    let cars = face.map_or(0.0, |f| f.cars) as f64 * 2.4;
    if !own.why("a garage").happens((cars * 0.75).min(0.85)) { return None; }
    // An old house got one some time, a new one with its walls.
    let put_up = p.built.max(SINCE + own.why("since when there is a garage").below(60) as i32).min(here.year);
    let half = p.body.front / 2.0;
    let gap = half - p.ground().wide() / 2.0;
    const DRIVE_M: f64 = 4.2;
    if gap < DRIVE_M { return None; }
    // Two cars side by side only where there is ground for it.
    for ten in [decade(put_up), decade(put_up).min(197)] {
        let size = takes(b, &PieceWhat::Farm(FarmPart::Garage { decade: ten }));
        let v = if gap >= size[0] + 1.0 { p.body.back + size[1] / 2.0 + 6.0 } else { p.body.reach + 2.0 + size[1] / 2.0 };
        if size[0] < half && v + size[1] / 2.0 < p.deep - 0.5 { return Some(Garage { u: half - size[0] / 2.0 - 0.4, v, size, decade: ten, aside: false }); }
    }
    // On a plot that is not so deep it lies along the back of the house, and one turns into it from the drive.
    let ten = decade(put_up).min(197);
    let [wide, long] = takes(b, &PieceWhat::Farm(FarmPart::Garage { decade: ten }));
    let (u, v) = (half - DRIVE_M - 1.2 - long / 2.0, p.body.reach + 1.4 + wide / 2.0);
    (v + wide / 2.0 < p.deep - 0.3 && u - long / 2.0 > -half).then_some(Garage { u, v, size: [long, wide], decade: ten, aside: true })
}

/// Hedge, shed, woodpile, privy and car.
#[allow(clippy::too_many_arguments)]
fn round_it(b: &mut Bench, here: &Here, face: Option<&Face>, p: &Plot, state: State, level: f32, own: Chance, free: &dyn Fn(Spot) -> bool) {
    if p.behind > 0.0 { return; }
    let street = p.street;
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
    // A car or a coach beside the house, where there is room for one, or before it at the kerb.
    let [cars, coaches] = face.map_or([0.0; 2], |f| [f.cars, f.coaches]).map(|n| n as f64 * 2.4);
    if lived_in && cars + coaches > 0.0 && own.why("a car").happens(cars + coaches) {
        let made = year - own.why("how old the car is").below(12) as i32;
        let car = PieceWhat::Vehicle(Vehicle { what: if own.why("behind horses").happens(coaches / (cars + coaches)) { VehicleWhat::Cab } else { VehicleWhat::Car }, decade: decade(made), load: kit::Load::Empty });
        let turn = turn_of(own.why("which car"));
        if gap * 2.0 > 6.0 {
            Item::new(car, f.spot(half - gap * 0.9 - 0.5, side * (p.body.back + 8.0)), to_street, of).turn(turn).put(b);
        } else if has_kerb(here.sight.land.streets[street].plan) && own.why("at the kerb").happens(0.5) {
            Item::new(car, f.spot(0.0, -side * 2.4), p.angle + if side > 0.0 { 0.0 } else { maths::PI }, of).turn(turn).put(b);
        }
    }
    if let Some(g) = garage(b, here, face, p) { Item::new(PieceWhat::Farm(FarmPart::Garage { decade: g.decade }), f.spot(g.u, side * g.v), if g.aside { p.angle } else { to_street }, of).turn(turn_of(own.why("which garage"))).put(b); }
    if b.detail != Detail::Near || gap < 3.2 { return; }
    // At a corner the one side of the house is a street, or a brook runs there: then it stands on the other, if there is room.
    let beside = |u: f64, v: f64| [u, -u].into_iter().map(|u| f.spot(u, side * v)).find(|s| free(*s));
    // Water comes to one house after the other, and it is always the same ones that have it first.
    let has_water = face.is_some_and(|f| own.why("water in the house").unit() < f.piped as f64);
    if year < 1930 && !has_water && lived_in {
        if let Some(at) = beside(-half + 1.8, p.body.reach - 3.0) { Item::new(PieceWhat::Farm(FarmPart::Privy), at, to_street, of).turn(turn_of(own)).level(level).put(b); }
    }
    if matches!(p.body.style, Style::Cabin | Style::Sod | Style::Cottage | Style::SteepNorth) && year < 1950 && lived_in {
        if let Some(at) = beside(half - 1.6, p.body.back + 5.0) { Item::new(PieceWhat::Farm(FarmPart::Woodpile), at, p.angle, of).turn(turn_of(own)).put(b); }
    }
}

/// May a car stand before a house? On the roads through a town others have to pass.
fn has_kerb(plan: StreetPlan) -> bool { !matches!(plan, StreetPlan::OldRoad | StreetPlan::Lane) }

/// People about in a street with so many drawn houses.
pub(super) fn walkers(houses: usize) -> usize { (houses as f64 / given::HOUSES_A_WALKER.value).round() as usize }
