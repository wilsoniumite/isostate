//! What a town has in common: its market place, church, schools, hospital, halls, parks,
//! waterworks and dams.

use super::index::Here;
use super::put::*;
use super::{people, play};
use crate::GroundInk;
use crate::inner::Bench;
use base::*;
use board::Thing;
use kit::{Detail, Ink, PersonState, PieceWhat, PlantPart, PlantWhat, Public, State, WayPart};
use land::{Site, SiteUse, StreetPlan};

// ---------------------------------------------------------------- the market place

/// Every town meets somewhere. In the middle of the place stands the cross and round it the
/// stalls, more of them in a larger town, until shops have taken their trade. Where a road goes
/// through, all of that stands beside it.
pub(super) fn markets(b: &mut Bench, here: &Here) {
    let sight = here.sight;
    let land = &sight.land;
    for (id, t) in sight.board.towns.iter() {
        if t.gone.is_some_and(|g| g <= sight.day) || t.founded > sight.day || !b.bounds.grown(260.0).holds(t.middle) { continue; }
        let Some(face) = here.face(id) else { continue };
        // The place itself is a street like others, only wider. A post in the wild has none, and
        // meets where its lanes do.
        let place = land.streets_in(&base::geo::Bounds::of(&[t.middle]).grown(300.0), sight.day).into_iter().map(|s| &land.streets[s]).find(|s| s.plan == StreetPlan::Market && s.town == id);
        let (at, angle, long, half) = match place {
            Some(s) => {
                let long = s.line.length_m();
                let Some((at, angle)) = s.line.at(long / 2.0) else { continue };
                (at, angle, long, s.half_m as f64)
            }
            None => (t.middle, luck(t.key, "which way the cross looks").between(0.0, maths::TAU), 26.0, 13.0),
        };
        let free = |at: Spot| land.under(at).is_some_and(|u| u.wet == land::Wet::Dry) && !land.sites_in(&base::geo::Bounds::of(&[at]), sight.day).into_iter().any(|s| { let s = &land.sites[s]; !matches!(s.what, SiteUse::Way(_)) && s.edge.holds(at) });
        if !free(at) { continue; }
        let of = Thing::Town(id);
        let f = Frame::new(at, angle);
        // Half of what is kept free for those who drive through: as far from the middle as they keep (`traffic`), and half of a lorry.
        const DRIVES_M: f64 = 6.5;
        let roads: Vec<Vec<Spot>> = sight.ways.links_in(&base::geo::Bounds::of(&[at]).grown(long / 2.0 + half), sight.day).into_iter()
            .filter(|l| !sight.ways.is_natural(*l) && super::around::half_way(sight, *l) > 0.0)
            .flat_map(|l| super::around::above_ground(&sight.ways.links[l]))
            .collect();
        let off_the_road = |at: Spot, room: f64| roads.iter().flat_map(|l| l.windows(2)).all(|w| super::around::off_stretch(w[0], w[1], at) >= DRIVES_M + room);
        // Cross or fountain: in the middle, or else between the road and the houses, as near to the middle as may be and no larger
        // than there is room for. Where there is none the town does without.
        let heart = PieceWhat::Public(if face.runs { Public::Fountain } else { Public::Cross });
        let wide = takes(b, &heart)[0];
        // Behind it people go along the houses.
        const PASSES_M: f64 = 3.0;
        let beside = ((half - DRIVES_M - PASSES_M) / wide).clamp(0.4, 1.0);
        let side = if luck(t.key, "on which side of the road").happens(0.5) { 1.0 } else { -1.0 };
        let along = (0..).map(|k| 6.0 * k as f64).take_while(|u| *u < (long - wide * beside) / 2.0).flat_map(|u| [(u, side), (u, -side), (-u, side), (-u, -side)]);
        let places = std::iter::once((at, 1.0)).chain(along.map(|(u, s)| (f.spot(u, s * (half - PASSES_M - wide * beside / 2.0)), beside)));
        let cross = places.into_iter().find(|(at, fit)| free(*at) && off_the_road(*at, wide * fit / 2.0)).map(|(at, fit)| (at, wide * fit / 2.0, fit));
        if let Some((at, _, fit)) = cross { Item::new(heart, at, angle, of).scaled(fit).put(b); }
        // Nobody stands on its steps or in its basin.
        let off_the_cross = |at: Spot, room: f64| cross.is_none_or(|(c, round, _)| at.far(c) > round + room);
        if b.detail == Detail::Far { continue; }
        // One stall for every few hundred people who have no shop to go to.
        let shops: u32 = face.shops.values().sum();
        let stalls = ((face.people as f64 / 250.0).sqrt() * 2.0 - shops as f64 / 60.0).clamp(2.0, 16.0) as usize;
        // In two rows along the place, with room between them for carts and past them for people.
        const EACH_M: f64 = 11.0;
        let stall = PieceWhat::Way(WayPart::MarketStall);
        let [broad, deep] = takes(b, &stall);
        let across = (half * 0.42).min(8.5).max((DRIVES_M + deep / 2.0 + 0.2).min(half - deep / 2.0));
        let columns = (((long - 24.0) / EACH_M).floor() as usize).max(2);
        let mut left = stalls;
        for i in 0..columns * 2 {
            if left == 0 { break; }
            let own = luck(t.key, "a stall").nth(i as i64);
            // From the cross outward, now on this side and now on that.
            let step = (i / 4) as f64 + 0.9;
            let (u, v) = (EACH_M * step * if i % 4 < 2 { 1.0 } else { -1.0 }, across * if i % 2 == 0 { 1.0 } else { -1.0 });
            let spot = f.spot(u + own.why("a little to the side").between(-1.2, 1.2), v);
            if !free(spot) || !off_the_road(spot, deep / 2.0) || !off_the_cross(spot, broad / 2.0) { continue; }
            left -= 1;
            let looks = angle + QUARTER * if v > 0.0 { -1.0 } else { 1.0 };
            Item::new(stall.clone(), spot, looks, of).turn(turn_of(own)).put(b);
            Item::new(PieceWhat::Way(WayPart::StallPacked), spot, looks, of).turn(turn_of(own)).put(b);
            // Whoever sells stands behind the table, and looks out over it.
            if b.detail == Detail::Near { Item::new(PieceWhat::Person { dress: people::dress(here.year), state: PersonState::Selling }, spot.step(looks, -0.9 * LARGE), looks, of).turn(turn_of(own.why("who sells there"))).put(b); }
        }
        if b.detail == Detail::Near {
            let will_do = |s: Spot| off_the_cross(s, 0.8) && off_the_road(s, 0.5) && free(s);
            people::about_where(b, at, [5.0, half * 0.9], stalls * 2, PersonState::Buying, t.key, None, of, &will_do);
            // At night two or three are on their way home.
            people::about_where(b, at, [6.0, half * 0.8], if stalls > 6 { 3 } else { 2 }, PersonState::Late, t.key.and(7), None, of, &will_do);
            // Those who came hungry and on foot sit round the cross with their bags, until they have
            // found something: a month or so. One is drawn for a family.
            let came = sight.board.living.get(id).map_or(ByYear::NONE, |l| l.in_a_year[board::BY_ROAD]).a_month();
            let families = (came.0 as f32 / 5.0).round().clamp(0.0, 14.0) as usize;
            let (cross, round, _) = cross.unwrap_or((at, 3.0, 1.0));
            if families > 0 { people::about_where(b, cross, [round + 0.8, round + 2.6], families, PersonState::Sitting, t.key.and(9), None, of, &|s| off_the_road(s, 0.5)); }
        }
    }
}

// ---------------------------------------------------------------- public buildings

/// How large one building of a kind is in the facts, beside the one that stands here.
fn size_of(here: &Here, build: BuildId, site: &Site) -> f64 {
    here.sight.facts.builds.get(build).map_or(1.0, |b| site.edge.area_m2() / (b.floor_m2 + b.yard_m2).max(1.0))
}

pub(super) fn put(b: &mut Bench, here: &Here, id: SiteId, site: &Site, build: BuildId) {
    let Some(kind) = here.sight.facts.builds.get(build) else { return };
    let of = Thing::Site(id);
    let size = size_of(here, build, site);
    let rising = here.rise(id);
    let done = rising.map_or(1.0, |r| r.done);
    let built = year_of(here, id, site);
    let ten = decade(built);
    let name = kind.name.as_str();
    // Whatever is no house but a field of vessels or a pavement is laid out like a works.
    let yard = match name {
        "church" | "park" | "well_shaft" => GroundInk::Grass,
        "school" | "high_school" | "hospital" | "university" | "care_home" => GroundInk::Garden,
        "car_park" => GroundInk::Tar,
        _ if kind.floor_m2 <= 0.0 => GroundInk::Grass,
        _ => GroundInk::Paving,
    };
    if name == "lamp_posts" { return; }
    b.taken.push((site.edge.clone(), yard));
    if matches!(name, "water_works" | "sewage_works") { return super::works::vessels(b, here, id, site, build, size, built); }

    let shape = shape_of(site);
    let (frame, long, deep) = shape;
    // Into the room there is, and never larger than life has it beside a house.
    let what = match name {
        "church" => {
            // Its length is about three times its breadth, and it has to lie within its yard.
            let wide = (long.max(deep) * 0.8 / LARGE / 2.8).min(long.min(deep) * 0.8 / LARGE / 1.25).clamp(4.5, 16.0);
            PieceWhat::Public(Public::Church { wide: dm(wide, 0.5), spire: size > 0.8 && luck(site.key, "a spire").happens(0.45) })
        }
        "market_hall" => PieceWhat::Public(Public::MarketHall),
        // One large building and not several small ones, as far as its ground holds it.
        "school" | "high_school" | "town_hall" | "hospital" => {
            let of_size = |size| PieceWhat::Public(match name { "school" | "high_school" => Public::School { size, decade: ten }, "hospital" => Public::Hospital { size, decade: ten }, _ => Public::TownHall { size, decade: ten } });
            let mut large: u8 = if size < 0.55 { 0 } else if size < 1.9 { 1 } else { 2 };
            while large > 0 { let [w, d] = takes(b, &of_size(large)); if w * 0.75 <= long.max(deep) && d * 0.75 <= long.min(deep) { break; } large -= 1; }
            of_size(large)
        }
        "university" => PieceWhat::Public(Public::University { decade: ten }),
        "court" => PieceWhat::Public(Public::Court { decade: ten }),
        "library" => PieceWhat::Public(Public::Library { decade: ten }),
        "care_home" => PieceWhat::Public(Public::CareHome { decade: ten }),
        "workhouse" => PieceWhat::Public(Public::Workhouse),
        "bank_house" => PieceWhat::Public(Public::Bank),
        "car_park" if rising.is_some() => return,
        "car_park" => return parked(b, here, id, site, &shape),
        "well_shaft" => PieceWhat::Public(Public::Fountain),
        _ => {
            let floor = (kind.floor_m2 * size / LARGE).max(20.0);
            let wide = (floor * 1.6).sqrt().min(long * 0.8 / LARGE);
            let storeys = kind.storeys[0].max(1) as f64;
            PieceWhat::Plant(PlantPart { what: PlantWhat::Office, decade: ten, wide: dm(wide, 1.0), deep: dm((floor / wide).min(deep * 0.8 / LARGE), 1.0), tall: dm(storeys * 3.4, 1.0), wall: Ink::PaleStone, state: State::InUse })
        }
    };
    let spire = matches!(what, PieceWhat::Public(Public::Church { .. }));
    // One building for each step in size, side by side, and never so many that it is a town.
    let [w, d] = takes(b, &what);
    // A school or a hospital grows by another wing. A market hall or a town hall is one house, and a
    // greater one in a greater town: three of the same side by side are three towns' halls. What comes
    // in sizes has grown already.
    let one = spire || matches!(name, "market_hall" | "town_hall" | "court" | "library" | "bank_house" | "well_shaft");
    let more = if matches!(name, "school" | "town_hall" | "hospital") { size / 5.0 } else { size };
    let many = if one { 1 } else { (more.sqrt().round() as usize).clamp(1, 4) };
    let grown = if one && !spire { more.sqrt().clamp(1.0, 1.75) } else { 1.0 };
    let (along, each) = if long >= deep { (long, true) } else { (deep, false) };
    let across = if each { deep } else { long };
    // A church lies with its long side along its yard, all others look at the gate.
    let (w, d, turned) = if spire && w < d { (d, w, true) } else { (w, d, false) };
    let fit = (along * 0.88 / many as f64 / w).min(across * 0.8 / d).min(grown);
    let ground = site.level_m;
    for i in 0..many {
        let u = along * ((i as f64 + 0.5) / many as f64 - 0.5);
        let at = if each { frame.spot(u, 0.0) } else { frame.spot(0.0, u) };
        let front = frame.angle + if each { -QUARTER } else { 0.0 };
        let faces = if turned { front + QUARTER } else { front };
        // The one that looks at the gate if either side would do.
        let faces = if !turned && off(toward(at, site.gate), faces).abs() > QUARTER { faces + maths::PI } else { faces };
        Item::new(what.clone(), at, faces, of).turn(turn_of(luck(site.key, "a public building").nth(i as i64))).scaled(fit).level(ground).risen(done).put(b);
        if rising.is_some_and(|r| r.scaffold) {
            let size = [w / LARGE * fit, d / LARGE * fit, 9.0 * fit];
            super::scaffolds::round(b, at, front, size, ground, done, here.year, of);
            if i == 0 { super::scaffolds::crane(b, at.step(front, d * fit * 0.5 + 4.0), front + maths::PI, 12.0, ground, here.year, of); }
        }
    }
    // What its houses leave of the ground of a school is played on, where there is enough of it.
    if matches!(name, "school" | "high_school" | "university") && rising.is_none() {
        let houses: Vec<(Frame, [f64; 2])> = (0..many).map(|i| {
            let u = along * ((i as f64 + 0.5) / many as f64 - 0.5);
            let at = if each { frame.spot(u, 0.0) } else { frame.spot(0.0, u) };
            (Frame::new(at, frame.angle + if each { 0.0 } else { QUARTER }), [w * fit / 2.0 + 6.0, d * fit / 2.0 + 6.0])
        }).collect();
        let gate = site.gate;
        let open = |s: Spot| s.far(gate) > 9.0 && houses.iter().all(|(f, half)| { let [u, v] = f.uv(s); u.abs() > half[0] || v.abs() > half[1] });
        if let Some(p) = play::room(here, site, &open) { play::put(b, here, &p, site.key, of); }
    }
    if spire && rising.is_none() && b.detail != Detail::Far { graves(b, site, &shape, [w * fit, d * fit], here.year - built, of); }
    if matches!(name, "school" | "high_school") && b.detail == Detail::Near && rising.is_none() { people::about(b, site.gate.toward(site.edge.middle(), 0.35), 2.0, 9.0, (size * 5.0).clamp(3.0, 12.0) as usize, PersonState::Playing, site.key, Some(ground), of); }
}

/// The year a thing on a site was built: what the council's list says, or its builders, or
/// the day the ground was staked.
pub(super) fn year_of(here: &Here, id: SiteId, site: &Site) -> i32 {
    let by_council = site.town.and_then(|t| here.sight.board.councils.get(t)).and_then(|c| c.public.iter().find(|p| p.1 == id)).map(|p| p.2 as i32);
    by_council.or_else(|| here.ix.built_on.get(&id).map(|b| b.2)).unwrap_or(site.since.year())
}

/// The directions of a yard: a frame in its middle along its first side, how long it is that
/// way and how deep.
pub(super) fn shape_of(site: &Site) -> (Frame, f64, f64) {
    let r = &site.edge.0;
    let Some((a, c)) = (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).max_by(|x, y| x.0.far(x.1).total_cmp(&y.0.far(y.1))) else { return (Frame::new(site.gate, 0.0), 10.0, 10.0) };
    let frame = Frame::new(site.edge.middle(), toward(a, c));
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for s in r {
        let p = frame.uv(*s);
        for k in 0..2 { (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k])); }
    }
    let long = hi[0] - lo[0];
    // An outline that is no rectangle holds less than the box round it.
    let deep = (site.edge.area_m2() / long.max(1.0)).min(hi[1] - lo[1]);
    (frame, long, deep)
}

/// Rows of graves on the sunny side, more of them as the church grows old.
fn graves(b: &mut Bench, site: &Site, shape: &(Frame, f64, f64), church: [f64; 2], age: i32, of: Thing) {
    let (frame, long, deep) = shape;
    let (along, across) = if long >= deep { (*long, *deep) } else { (*deep, *long) };
    let place = |u: f64, v: f64| if long >= deep { frame.spot(u, v) } else { frame.spot(-v, u) };
    const APART: [f64; 2] = [4.5, 7.5];
    let free = across / 2.0 - church[1] / 2.0 - 5.0;
    let rows = (free / APART[1]).floor().max(0.0) as usize;
    let each = ((along - 10.0) / APART[0]).floor().max(0.0) as usize;
    let share = (age as f64 / 150.0).clamp(0.1, 1.0);
    let most = if b.detail == Detail::Near { 160 } else { 40 };
    let mut put = 0;
    for side in [-1.0, 1.0] {
        for r in 0..rows {
            for i in 0..each {
                let own = luck(site.key, "a grave").nth((r * 1000 + i) as i64 * if side > 0.0 { 1 } else { -1 });
                if put >= most || !own.happens(0.75 * share) { continue; }
                let at = place((i as f64 + 0.5) * APART[0] - (along - 10.0) / 2.0, side * (church[1] / 2.0 + 3.0 + APART[1] * (r as f64 + 0.5)));
                if !site.edge.holds(at) { continue; }
                Item::new(PieceWhat::Public(Public::Grave), at, frame.angle, of).turn(turn_of(own)).level(site.level_m).put(b);
                put += 1;
            }
        }
    }
}

/// A car park: rows of cars as full as the town has cars.
fn parked(b: &mut Bench, here: &Here, id: SiteId, site: &Site, shape: &(Frame, f64, f64)) {
    let (frame, long, deep) = shape;
    let cars = site.town.and_then(|t| here.face(t)).map_or(0.3, |f| f.cars as f64);
    // Where the ground is dear the cars go up: one deck over the other, in the middle of a city.
    let town = site.town.and_then(|t| here.sight.board.towns.get(t));
    let middle = town.is_some_and(|t| t.people > 40_000 && t.middle.far(site.edge.middle()) < 900.0);
    if year_of(here, id, site) >= 1955 && middle {
        let what = PieceWhat::Public(Public::CarPark);
        let [w, d] = takes(b, &what);
        let turned = deep > long;
        let fit = (long.max(*deep) * 0.92 / w).min(long.min(*deep) * 0.9 / d).min(1.0);
        if fit > 0.4 {
            Item::new(what, site.edge.middle(), frame.angle + if turned { 0.0 } else { -QUARTER }, Thing::Site(id)).turn(turn_of(luck(site.key, "a car park"))).scaled(fit).level(site.level_m).put(b);
            return;
        }
    }
    if b.detail == Detail::Far { return; }
    cars_in(b, here, *frame, Oblong::about(0.0, 0.0, long * 0.92, deep * 0.9), (cars * 1.4).min(0.9), site.level_m, site.key, Thing::Site(id), usize::MAX);
}

/// Cars side by side in a piece of ground, so full.
#[allow(clippy::too_many_arguments)]
pub(super) fn cars_in(b: &mut Bench, here: &Here, frame: Frame, ground: Oblong, full: f64, level: impl Into<Option<f32>>, key: Key, of: Thing, most: usize) {
    let level = level.into();
    // A bay as drawn, and a lane between two rows of them.
    const BAY: [f64; 2] = [6.0, 12.5];
    const LANE_M: f64 = 9.0;
    let year = here.year;
    let across = (ground.wide() / BAY[0]).floor() as usize;
    let rows = ((ground.deep() + LANE_M) / (BAY[1] + LANE_M)).floor().max(if ground.deep() >= BAY[1] { 1.0 } else { 0.0 }) as usize;
    let mut left = most;
    for r in 0..rows {
        for i in 0..across {
            let own = luck(key, "a parked car").nth((r * 10_000 + i) as i64);
            if left == 0 || !own.happens(full) { continue; }
            left -= 1;
            let at = frame.spot(ground.u0 + BAY[0] * (i as f64 + 0.5), ground.v0 + BAY[1] / 2.0 + (BAY[1] + LANE_M) * r as f64);
            let made = year - own.why("how old").below(12) as i32;
            let car = PieceWhat::Vehicle(kit::Vehicle { what: kit::VehicleWhat::Car, decade: decade(made), load: kit::Load::Empty });
            let car = Item::new(car, at, frame.angle + if own.why("backs in").happens(0.5) { QUARTER } else { -QUARTER }, of).turn(turn_of(own));
            match level { Some(l) => car.level(l), None => car }.put(b);
        }
    }
}

// ---------------------------------------------------------------- parks and dams

/// A park keeps the hill it was laid out on: paths that cross it, a bandstand, a fountain.
/// Its lawns and trees are the country's.
pub(super) fn park(b: &mut Bench, here: &Here, id: SiteId, site: &Site) {
    let of = Thing::Site(id);
    let middle = site.edge.middle();
    let n = site.edge.0.len();
    let rising = here.rise(id);
    let done = rising.map_or(1.0, |r| r.done);
    b.taken.push((site.edge.clone(), GroundInk::Grass));
    let paths = 4.min(n);
    let mut paths: Vec<[Spot; 3]> = (0..paths).map(|i| {
        let (a, c) = (site.edge.0[i * n / paths], site.edge.0[(i * n / paths + 1) % n]);
        let gate = a.toward(c, 0.5);
        let bend = gate.toward(middle, 0.5).step(toward(gate, middle) + QUARTER, gate.far(middle) * luck(site.key, "a winding path").nth(i as i64).between(-0.18, 0.18));
        [gate, bend, middle]
    }).collect();
    // Where the lawns are wide enough there is one to play on, and no tree stands on it.
    let open = |paths: &[[Spot; 3]], at: Spot| at.far(middle) > 15.0 && paths.iter().all(|p| p.windows(2).all(|w| super::around::off_stretch(w[0], w[1], at) > 4.5));
    let mut pitch = play::room(here, site, &|at| open(&paths, at));
    // For the pitch of a club one of the paths gives way, where that is all it takes: from the other gates one comes to the middle
    // as before.
    if here.year >= play::SINCE && paths.len() > 3 && !pitch.as_ref().is_some_and(play::Pitch::is_a_clubs) {
        let without = |n: usize| { let mut rest = paths.clone(); rest.remove(n); rest };
        if let Some((rest, p)) = (0..paths.len()).map(without).find_map(|rest| play::room(here, site, &|at| open(&rest, at)).filter(|p| p.is_a_clubs()).map(|p| (rest, p))) { (paths, pitch) = (rest, Some(p)); }
    }
    let lawn = |at: Spot| open(&paths, at);
    if let Some(p) = pitch.as_ref().filter(|_| rising.is_none()) { play::put(b, here, p, site.key, of); }
    // Planted in clumps and along its edge, with lawns between. From afar they are fewer and larger,
    // and the last thing of a park that is seen.
    let larger = match b.size { 0..=2 => 1.0, 3 => 1.5, 4 => 2.4, 5 => 4.0, _ => 6.5 };
    // But no crown is wider than half the park.
    let larger = f64::min(larger, 1.0 + site.edge.area_m2().sqrt() / 45.0);
    {
        let around = site.edge.bounds();
        let many = ((site.edge.area_m2() * b.moved.map_or(1.0, |m| m.apart * m.apart) / (260.0 * larger * larger)) as i64).clamp(3, 700);
        // One after the other, as the work goes on.
        for i in 0..(many as f32 * done) as i64 {
            let own = luck(site.key, "a tree in a park").nth(i);
            let at = Spot::new(around.lo.x + ((around.hi.x - around.lo.x) as f64 * own.why("east").unit()) as i32, around.lo.y + ((around.hi.y - around.lo.y) as f64 * own.why("north").unit()) as i32);
            let edge = (0..n).map(|k| super::around::off_stretch(site.edge.0[k], site.edge.0[(k + 1) % n], at)).fold(f64::INFINITY, f64::min);
            let clump = crate::ground::grain::slow({ let (x, y) = at.m(); [x, y] }, 60.0, key_of("clumps in a park"));
            if !site.edge.holds(at) || edge < 4.0 || at.far(middle) < 16.0 || (edge > 14.0 * larger && clump < 0.62) { continue; }
            if pitch.as_ref().is_some_and(|p| p.off(at) < 5.0 * larger) { continue; }
            let at = b.moved.map_or(at, |m| m.of(at));
            b.trees.push(crate::inner::Tree { at, key: site.key.and(0x9a4).and(i as u64), tall_m: own.why("how tall").between(8.0, 16.0), larger });
        }
    }
    for p in &paths { b.taken.push((Line(p.to_vec()).strip(3.6), GroundInk::Gravel)); }
    if let Some(p) = pitch.as_ref().filter(|_| b.detail != Detail::Far && rising.is_none()) { play::pavilion(b, here, site, p, &lawn, of); }
    let round = 9.0f64.min(site.edge.area_m2().sqrt() / 5.0);
    b.taken.push((Ring((0..8).map(|i| middle.step(maths::TAU * i as f64 / 8.0, round)).collect()), GroundInk::Gravel));
    let built = year_of(here, id, site);
    let what = if (1840..1930).contains(&built) { Public::Bandstand } else { Public::Fountain };
    let fit = (round * 1.6 / takes(b, &PieceWhat::Public(what.clone()))[0]).min(1.0);
    Item::new(PieceWhat::Public(what), middle, toward(middle, site.gate), of).scaled(fit).risen(done).put(b);
    if b.detail == Detail::Near && rising.is_none() { people::about(b, middle, round * 0.7, round * 1.5, (site.edge.area_m2() / 2500.0).clamp(1.0, 8.0) as usize, PersonState::Walking, site.key, None, of); }
}

/// A dam across its valley, from bank to bank.
pub(super) fn dam(b: &mut Bench, here: &Here, id: SiteId, site: &Site) {
    let land = &here.sight.land;
    let pond = land.lakes.iter().find(|(_, p)| p.dam == Some(id)).map(|(_, p)| p);
    let (frame, long, deep) = shape_of(site);
    let top = pond.map_or(site.level_m, |p| p.level_m) + 1.0;
    let foot = site.edge.0.iter().map(|s| land.height(*s)).fold(land.height(site.edge.middle()), f32::min) - 1.0;
    let high = (top - foot).max(2.0);
    let built = year_of(here, id, site);
    // Its height is the valley's, and so it is laid as ground, like a bank: a wall that has
    // to reach from one height of the land to another must grow with the hills.
    let ink = if built < 1900 { GroundInk::Masonry } else { GroundInk::Concrete };
    let tract = tract_of(b, site.gate);
    let parts = ((long / 12.0).ceil() as usize).max(1);
    let works = here.ix.works_on.get(&id).into_iter().flatten().map(|w| &here.sight.board.works[*w]).find(|w| !w.parts.is_empty());
    // For more turbines nobody pulls down the dam that they stand behind.
    let rising = here.rise(id).filter(|_| works.is_none());
    let top = foot + high * rising.map_or(1.0, |r| r.done).max(0.05);
    // As broad as it is high there. The ground of a works is raised to its level, and of a dam that belongs to one only the crest looks out of the bank.
    let broad = |high: f32| (deep / 2.0).min(high.max(0.0) as f64 * 0.9 + 3.0);
    let crest = 2.5;
    for i in 0..parts {
        let ends = [i, i + 1].map(|i| long * (i as f64 / parts as f64 - 0.5));
        let ground = ends.map(|u| land.height(frame.spot(u, 0.0)));
        // So far up the slopes the work has not come yet.
        if ground.iter().all(|g| *g > top) { continue; }
        let half = ground.map(|g| broad(top - g + 1.0));
        if !touches(b, &[frame.spot(ends[0], -half[0]), frame.spot(ends[1], -half[1]), frame.spot(ends[0], half[0]), frame.spot(ends[1], half[1])]) { continue; }
        // It goes a hand's breadth into the ground and no deeper: where a face lies far below the land, the land over it is taken away.
        let on_top = |n: usize, side: f64| at_level(b, frame.spot(ends[n], side * crest), top.max(ground[n] + 0.2));
        let below = |n: usize, side: f64| { let s = frame.spot(ends[n], side * half[n]); at_level(b, s, land.height(s) - 0.3) };
        let faces = [[below(0, -1.0), below(1, -1.0), on_top(1, -1.0), on_top(0, -1.0)], [below(0, 1.0), below(1, 1.0), on_top(1, 1.0), on_top(0, 1.0)], [on_top(0, -1.0), on_top(1, -1.0), on_top(1, 1.0), on_top(0, 1.0)]];
        for f in faces { face(&mut b.shaped, &f, ink, tract, glam::Vec3::Y); }
    }
    b.taken.push((site.edge.clone(), GroundInk::Grass));
    let half = broad(high);
    if rising.is_some_and(|r| r.scaffold) { super::scaffolds::crane(b, frame.spot(0.0, half + 6.0), frame.angle, 14.0, foot + 1.0, here.year, Thing::Site(id)); }
    // Where a power house belongs to it, it stands at the foot, away from the water, where the valley goes on beyond the bank.
    if let Some(w) = works {
        let dry = if pond.is_some_and(|p| p.edge.holds(frame.spot(0.0, deep / 2.0 + 30.0))) { -1.0 } else { 1.0 };
        let floor = site.edge.0.iter().filter_map(|s| land.terrain.height_at(*s)).fold(foot as f64, f64::min) as f32;
        let toe = (0..40).map(|k| half + 20.0 + 6.0 * k as f64).find(|v| land.height(frame.spot(0.0, dry * v)) < floor + 4.0).unwrap_or(half + 20.0);
        let what = PieceWhat::Plant(PlantPart { what: PlantWhat::Hall, decade: ten_of(w, built), wide: 240, deep: 120, tall: 100, wall: Ink::Concrete, state: State::InUse });
        Item::new(what, frame.spot(0.0, dry * toe), frame.angle + dry * QUARTER, Thing::Site(id)).put(b);
    }
}
fn ten_of(w: &board::WorksLine, built: i32) -> u8 { decade(w.parts.first().map_or(built, |p| p.1 as i32)) }
