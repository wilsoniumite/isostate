//! Mines, pits, wells, and what they throw out (design pages 14 and 17).
//!
//! What stands over a shaft is of its year: a gin that a horse walks round, an engine house,
//! a frame of steel, a tower. An open pit goes down in steps, each round narrower than the
//! one above it, with a road that winds down past all of them; it is as wide as its fence and
//! as deep as the ore it has come to, as far as that leaves it a floor. Beside either lies
//! what was thrown out.

use super::index::{Here, Rise};
use super::put::*;
use super::yard::Yard;
use super::{given, inks, people, scaffolds, seen, works};
use crate::GroundInk;
use crate::inner::Bench;
use base::*;
use board::{ProjectWhat, SentBy, Thing, WorksLine, WorksState};
use facts::Travels;
use glam::Vec3;
use kit::{Detail, Ink, Load, MinePart, PersonState, PieceWhat, PlantPart, PlantWhat, State, Vehicle, VehicleWhat, WayPart};
use land::{Site, SiteUse};

/// How a body of ore is won, told from the plant's name on page 14, or else from its shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way { Diggings, Quarry, Shaft, OpenPit, Oil, Gas, Brine, Sluice, SaltPans }

fn way_of(here: &Here, build: BuildId, good: Option<GoodId>, what: SiteUse) -> Way {
    let all = &here.sight.facts;
    let piped = good.and_then(|g| all.goods.get(g)).is_some_and(|g| g.travels == Travels::Pipe);
    match all.builds.get(build).map_or("", |b| b.name.as_str()) {
        "diggings" => Way::Diggings,
        "quarry" => Way::Quarry,
        "shaft_mine" => Way::Shaft,
        "open_pit" => Way::OpenPit,
        "oil_well" => if piped { Way::Gas } else { Way::Oil },
        "brine_well" => Way::Brine,
        "sluice" => Way::Sluice,
        "salt_pans" => Way::SaltPans,
        _ => if what == SiteUse::Pit { Way::Quarry } else { Way::Shaft },
    }
}

/// `sends`: what it has in store lies here and goes out by this gate.
struct Mine<'a> { works: Option<&'a WorksLine>, way: Way, size: f64, year: i32, state: State, good: Option<GoodId>, rising: Option<Rise>, of: Thing, sends: Option<SiteId>, runs: bool,
    /// Who is at work there: nobody in a week in which nothing is dug.
    hands: f64, hole_m3: f64, thrown_m3: f64 }

/// So many people are drawn in a pit at the most.
const MOST_HANDS: f64 = 16.0;

impl Mine<'_> {
    /// As many people as it has hands, and one where it has less than one.
    fn people(&self) -> usize { if self.hands > 0.0 { self.hands.round().clamp(1.0, MOST_HANDS) as usize } else { 0 } }
}

fn mine_of<'a>(here: &Here<'a>, id: SiteId, site: &Site) -> Option<Mine<'a>> {
    let sight = here.sight;
    let all = &sight.facts;
    if let Some(wid) = here.ix.works_on.get(&id).and_then(|w| w.first()) {
        let w = &sight.board.works[*wid];
        let first = w.makes.first().and_then(|m| all.recipes.get(m.recipe));
        // The plant that most comes from may stand on a second yard elsewhere.
        let here_alone = here.ix.largest_at_first(*wid);
        let build = here_alone.map(|p| p.0).or(w.plant).or(first.and_then(|r| r.plant))?;
        return Some(Mine {
            works: Some(w),
            way: way_of(here, build, first.map(|r| r.main()), site.what),
            size: here_alone.map_or(w.size, |p| p.2).max(0.05) as f64,
            year: here_alone.or(w.parts.last()).map_or(site.since.year(), |p| p.1 as i32),
            state: works::state_of(w, here.year),
            good: first.map(|r| r.main()),
            rising: None,
            of: Thing::Works(*wid),
            sends: Some(id),
            runs: matches!(w.state, WorksState::Running | WorksState::Slack),
            hands: digging(w) * here_alone.map_or(1.0, |p| f64::from(p.2 / w.size.max(1e-3)).min(1.0)),
            hole_m3: seen::steps(w.hole_m3 as f64),
            thrown_m3: seen::steps(w.tip_m3 as f64),
        });
    }
    // A second yard elsewhere. What it dug and threw out is not told by yard, and lies at the first.
    if let Some((wid, (build, year, size))) = here.ix.beside.get(&id) {
        let w = &sight.board.works[*wid];
        let good = w.makes.iter().filter_map(|m| all.recipes.get(m.recipe)).find(|r| r.plant == Some(*build)).map(|r| r.main());
        let runs = matches!(w.state, WorksState::Running | WorksState::Slack);
        return Some(Mine { works: Some(w), way: way_of(here, *build, good, site.what), size: size.max(0.05) as f64, year: *year as i32, state: works::state_of(w, here.year), good, rising: None, of: Thing::Works(*wid), sends: None, runs, hands: digging(w) * f64::from(size / w.size.max(1e-3)).min(1.0), hole_m3: 0.0, thrown_m3: 0.0 });
    }
    let Some(pid) = here.ix.rising_on.get(&id).and_then(|p| p.first()) else { return common_of(here, id, site) };
    let p = &sight.board.projects[*pid];
    let ProjectWhat::Plant { build, size, recipes, .. } = &p.what else { return None };
    let good = recipes.first().and_then(|r| all.recipes.get(*r)).map(|r| r.main());
    Some(Mine { works: None, way: way_of(here, *build, good, site.what), size: *size as f64, year: p.ready.year(), state: State::InUse, good, rising: Some(Rise::of(p)), of: Thing::Project(*pid), sends: None, runs: false, hands: 0.0, hole_m3: 0.0, thrown_m3: 0.0 })
}

/// The hands of a works that digs, if anything is dug there now.
pub(super) fn digging(w: &WorksLine) -> f64 {
    /// What it makes fades once nobody works any more, and is never quite nothing.
    const NOTHING: f32 = 0.002;
    if matches!(w.state, WorksState::Running | WorksState::Slack) && w.busy > NOTHING { seen::steps(w.hands as f64) } else { 0.0 }
}

/// Pits where the villages round about dig for themselves, or dug once: those that they have left are on no page, and the holes are there until
/// they are filled, as many as the fence has room for. So it is where a works has given up one of its pits and kept the ground.
fn common_of<'a>(here: &Here<'a>, id: SiteId, site: &Site) -> Option<Mine<'a>> {
    let dug = here.sight.board.commons.iter().find(|c| c.site == Some(id));
    if dug.is_none() && site.what != SiteUse::Pit { return None; }
    let ore = dug.and_then(|c| here.sight.land.beds.get(c.bed)).map(|l| l.bed.ore);
    let good = ore.and_then(|o| here.sight.facts.ores.get(o)).map(|o| o.good);
    Some(Mine {
        works: None,
        way: Way::Diggings,
        size: 0.5,
        year: site.since.year(),
        state: State::InUse,
        good,
        rising: None,
        of: Thing::Site(id),
        sends: None,
        runs: dug.is_some(),
        hands: dug.and_then(|c| here.ix.diggers.get(&(c.town, good?))).copied().unwrap_or(0.0),
        hole_m3: dug.map_or(site.edge.area_m2() * ONE_PIT_DEEP_M, |c| seen::steps(c.hole_m3 as f64)),
        thrown_m3: dug.map_or(0.0, |c| seen::steps(c.tip_m3 as f64)),
    })
}

pub(super) fn put(b: &mut Bench, here: &Here, id: SiteId, site: &Site) {
    let Some(mine) = mine_of(here, id, site) else {
        b.taken.push((site.edge.clone(), GroundInk::Dirt));
        return;
    };
    match mine.way {
        Way::Quarry | Way::OpenPit => pit(b, here, site, &mine),
        Way::Diggings => diggings(b, here, site, &mine),
        _ => above_ground(b, here, id, site, &mine),
    }
}

// ---------------------------------------------------------------- shafts, wells, washings

fn above_ground(b: &mut Bench, here: &Here, id: SiteId, site: &Site, m: &Mine) {
    b.taken.push((site.edge.clone(), if m.way == Way::SaltPans { GroundInk::Mud } else { GroundInk::Dirt }));
    let Some(mut yard) = Yard::of(site, 1.4) else { return };
    let whole = yard.span();
    let frame = yard.frame;
    let level = site.level_m;
    let year = here.year;
    let own = luck(site.key, "a mine");
    yard.close(Oblong::about(0.0, 7.0, 13.0, 14.0));
    let middle = [(whole.u0 + whole.u1) / 2.0, (whole.v0 + whole.v1) / 2.0];
    let count = |each: f64, most: f64| (m.size / each).ceil().clamp(1.0, most) as usize;

    // What stands over the shaft, how many of them, and the houses round it.
    let mut parts: Vec<(MinePart, usize)> = Vec::new();
    let deep = m.works.map_or(60.0, |w| seen::steps(w.depth_m as f64));
    let coal = m.good.and_then(|g| here.sight.facts.goods.get(g)).is_some_and(|g| g.burns.is_some());
    match m.way {
        Way::Shaft => {
            let slope = here.sight.land.tracts[site.tract].slope;
            let first = if deep < 50.0 && slope > 0.12 {
                MinePart::Adit
            } else if m.year < 1800 && m.size < 1.5 {
                MinePart::HorseGin
            } else if m.year < 1865 {
                MinePart::EngineHouse
            } else if m.year < 1958 || m.size < 8.0 {
                MinePart::Headframe { steel: m.year >= 1880, tall: dm(if m.year < 1880 { 13.0 } else { (18.0 + m.size * 0.8).min(38.0) }, 3.0) }
            } else {
                MinePart::WindingTower
            };
            parts.push((first, count(6.0, 5.0)));
            if coal && m.year >= 1880 && m.size >= 2.0 { parts.push((MinePart::Washery, count(30.0, 3.0))); }
        }
        Way::Oil => parts.push((if m.year < 1925 || m.rising.is_some() { MinePart::Derrick { decade: decade(m.year) } } else { MinePart::NoddingPump }, count(1.5, 60.0))),
        Way::Gas => parts.push((if m.rising.is_some() { MinePart::Derrick { decade: decade(m.year) } } else { MinePart::Wellhead { decade: decade(m.year) } }, count(1.5, 40.0))),
        Way::Brine => { parts.push((MinePart::Derrick { decade: decade(m.year) }, count(3.0, 4.0))); parts.push((MinePart::SaltPans, count(1.0, 6.0))); }
        Way::Sluice => {
            // Once there are engines the gravel goes through a tall house, and at last a ship digs its
            // own pond.
            if m.year >= 1895 && m.size >= 4.0 { parts.push((MinePart::Dredge, count(12.0, 3.0))); } else if m.year >= 1850 && m.size >= 1.5 { parts.push((MinePart::WashHouse, count(4.0, 3.0))); }
            parts.push((MinePart::Sluice, count(0.4, if m.year >= 1895 { 5.0 } else { 24.0 })));
        }
        Way::SaltPans => parts.push((MinePart::SaltPans, count(0.3, 60.0))),
        Way::Diggings | Way::Quarry | Way::OpenPit => {}
    }
    let mut last = middle;
    for (k, (part, many)) in parts.into_iter().enumerate() {
        let what = PieceWhat::Mine(part);
        let [wide, long] = takes(b, &what);
        let fit = (whole.wide().min(whole.deep()) * 0.7 / wide.min(long)).min(whole.wide().max(whole.deep()) * 0.85 / wide.max(long)).min(1.0);
        for i in 0..many {
            // Shafts stand side by side, wells wherever they were bored.
            let spread = matches!(m.way, Way::Oil | Way::Gas);
            let luck = own.nth((k * 1000 + i) as i64);
            let near = if spread { [luck.why("where it was bored").between(whole.u0, whole.u1), luck.why("how far in").between(whole.v0, whole.v1)] } else { [middle[0] + whole.wide() * 0.2 * k as f64, middle[1] * 0.8 + whole.v1 * 0.1 * k as f64] };
            let Some((o, turned)) = yard.take_either(wide * fit, long * fit, near, 1.5) else { break };
            let [u, v] = o.middle();
            last = [u, v];
            let faces = frame.angle - QUARTER + if turned { QUARTER } else { 0.0 };
            // A shaft that nobody works any more is seen by its house without a roof.
            if m.state == State::Roofless && !matches!(what, PieceWhat::Mine(MinePart::SaltPans | MinePart::Sluice)) {
                Item::new(PieceWhat::Ruin { wide: dm(wide * fit / LARGE * 0.7, 1.0), deep: dm(long * fit / LARGE * 0.7, 1.0), tall: 70 }, frame.spot(u, v), faces, m.of).turn(turn_of(luck)).level(level).put(b);
                continue;
            }
            if matches!(what, PieceWhat::Mine(MinePart::Dredge)) { b.taken.push((Ring((0..12).map(|k| { let a = maths::TAU * k as f64 / 12.0; frame.spot(u + maths::cos(a) * o.wide() * 0.7, v + maths::sin(a) * o.deep() * 0.62) }).collect()), GroundInk::Lake)); }
            Item::new(what.clone(), frame.spot(u, v), faces, m.of).turn(turn_of(luck)).scaled(fit).level(level).risen(m.rising.map_or(1.0, |r| r.done)).put(b);
            if m.runs && matches!(what, PieceWhat::Mine(MinePart::EngineHouse)) { smoke(b, frame.spot(u, v), level, 10.6 * fit, Ink::Smoke, 0.5); }
            if let Some(r) = m.rising.filter(|r| r.scaffold) { scaffolds::round(b, frame.spot(u, v), faces, [wide * fit / LARGE, long * fit / LARGE, 14.0], level, r.done, year, m.of); }
        }
    }

    // Sheds, the engine that winds, tanks, and the heap.
    let place = |yard: &mut Yard, b: &mut Bench, what: PlantWhat, size: [f64; 3], near: [f64; 2], wall: Ink| -> Option<Spot> {
        let (o, turned) = yard.take_either(size[0] * LARGE, size[1] * LARGE, near, 1.4)?;
        let [u, v] = o.middle();
        let part = PlantPart { what, decade: decade(m.year), wide: dm(size[0], 0.5), deep: dm(size[1], 0.5), tall: dm(size[2], 0.5), wall, state: m.state };
        Item::new(PieceWhat::Plant(part), frame.spot(u, v), frame.angle - QUARTER + if turned { QUARTER } else { 0.0 }, m.of).turn(turn_of(own)).level(level).risen(m.rising.map_or(1.0, |r| r.done)).put(b);
        Some(frame.spot(u, v))
    };
    let brick = site.town.and_then(|t| here.face(t)).map_or(Ink::RedBrick, |f| f.wall);
    match m.way {
        Way::Shaft => {
            if m.year >= 1865 {
                place(&mut yard, b, PlantWhat::EngineHouse, [9.0, 7.0, 8.0], [last[0] + 20.0, last[1] + 16.0], brick);
                if m.year < 1935 {
                    if let Some(at) = place(&mut yard, b, PlantWhat::Chimney, [3.0, 3.0, 28.0], [last[0] + 30.0, last[1] + 22.0], brick) {
                        if m.runs { smoke(b, at, level, 28.0, Ink::Smoke, 0.7); }
                    }
                }
            }
            for i in 0..count(4.0, 5.0) {
                let shed = if m.year < 1950 { PlantWhat::Workshop } else { PlantWhat::Shed };
                place(&mut yard, b, shed, [(8.0 + m.size.min(20.0) * 0.4).min(whole.wide() * 0.3 / LARGE).max(5.0), 6.0, 4.5], [whole.u0 + whole.wide() * 0.25, whole.v0 + 14.0 + 18.0 * i as f64], brick);
            }
        }
        Way::Oil | Way::Gas => {
            for _ in 0..count(8.0, 8.0) { place(&mut yard, b, PlantWhat::Tank, [8.0, 8.0, 7.0], [whole.u1 * 0.6, whole.v0 + 20.0], Ink::Limewash); }
        }
        _ => { place(&mut yard, b, PlantWhat::Workshop, [6.0, 4.5, 3.5], [whole.u1 * 0.4, whole.v0 + 12.0], brick); }
    }
    if m.way == Way::Shaft { tubs(b, &mut yard, m, year, last, level); tips(b, here, &mut yard, site, m); }
    out_of_the_gate(b, here, site, &mut yard, m);
    if m.runs && b.detail == Detail::Near { people::about(b, frame.spot(0.0, 6.0), 1.5, 4.5, (m.hands / 4.0).ceil().min(4.0) as usize, PersonState::Carrying, site.key, Some(level), Thing::Site(id)); }
}

/// Tubs on a narrow track from the shaft to the heap, pushed by hand and later pulled by a small
/// engine.
fn tubs(b: &mut Bench, yard: &mut Yard, m: &Mine, year: i32, shaft: [f64; 2], level: f32) {
    if b.detail == Detail::Far || m.rising.is_some() { return; }
    let whole = yard.span();
    let frame = yard.frame;
    let vehicle = |what, load| PieceWhat::Vehicle(Vehicle { what, decade: decade(year - 10), load });
    let coal = if m.good.is_some() { Load::Ore } else { Load::Empty };
    let [wide, long] = takes(b, &vehicle(VehicleWhat::PitTub, coal));
    let mut run = (whole.wide().max(whole.deep()) * 0.4).min(70.0);
    let found = loop {
        if run < long * 3.0 { break None; }
        if let Some(f) = yard.take_either(run, wide + 1.2, [shaft[0] - run * 0.4, shaft[1] + 8.0], 0.2) { break Some(f); }
        run *= 0.75;
    };
    let Some((o, turned)) = found else { return };
    b.taken.push((frame.ring(o), GroundInk::Ballast));
    let [u, v] = o.middle();
    let run = if turned { o.deep() } else { o.wide() };
    let angle = frame.angle + if turned { QUARTER } else { 0.0 };
    let at = |x: f64| if turned { frame.spot(u, v + x) } else { frame.spot(u + x, v) };
    let many = if m.runs { ((run - 6.0) / (long + 0.5)).floor().clamp(1.0, 7.0) as usize } else { 1 };
    for i in 0..many {
        let what = if i == 0 && year >= 1850 && m.runs { vehicle(VehicleWhat::PitEngine, Load::Empty) } else { vehicle(VehicleWhat::PitTub, if m.runs && i % 3 != 2 { coal } else { Load::Empty }) };
        Item::new(what, at(run / 2.0 - 2.0 - (long + 0.5) * (i as f64 + 0.5)), angle, m.of).turn(i as u8 % 8).level(level).put(b);
    }
}

/// What came up with the ore and is no use to anybody, and what of the ore waits to be sent.
fn tips(b: &mut Bench, here: &Here, yard: &mut Yard, site: &Site, m: &Mine) {
    let year = here.year;
    let whole = yard.span();
    let steep = given::TIP_STEEP.value;
    // A cone cut off near its top holds about three tenths of the box round it.
    let mut left = m.thrown_m3;
    let mut n = 0;
    let facts = &here.sight.facts;
    let good = m.good.and_then(|g| facts.goods.get(g));
    let black = good.is_some_and(|g| g.burns.is_some_and(|b| b.mj > 15_000.0));
    let ink = match here.sight.land.under(site.edge.middle()).map(|u| inks::rock(facts, u.rock)) {
        _ if good.is_some_and(|g| g.burns.is_some() || g.name.contains("clay")) => Ink::Mud,
        Some(GroundInk::Rock1 | GroundInk::Rock5) => Ink::PaleStone,
        Some(GroundInk::Rock2 | GroundInk::Rock4) => Ink::GreyStone,
        Some(GroundInk::Rock6) => Ink::Sand,
        Some(GroundInk::Rock7) => Ink::RedBrick,
        _ => Ink::Gravel,
    };
    let green = m.works.is_some_and(|w| !m.runs && year - w.since.year() > given::TIP_GREEN.value as i32);
    while left > 60.0 && n < 3 {
        let mut wide = (left / (0.3 * steep)).cbrt().min(whole.wide().max(whole.deep()) * 0.5 / LARGE);
        let found = loop {
            if wide < 5.0 { break None; }
            if let Some(o) = yard.take(wide * LARGE, wide * LARGE, [whole.u0 + whole.wide() * 0.15, whole.v1], 0.5) { break Some(o); }
            wide *= 0.8;
        };
        let Some(o) = found else { return };
        let [u, v] = o.middle();
        // Where the ground is dear or small a tip goes up more steeply.
        let tall = (left / (0.3 * wide * wide)).min(wide * steep * 1.5).max(1.5);
        // What is thrown out over coal is black. Elsewhere it is the rock of the place.
        let what = if green || black { PieceWhat::Mine(MinePart::Tip { wide: dm(wide, 2.0), tall: dm(tall, 1.0), green }) } else { PieceWhat::Heap { ink, wide: dm(wide, 1.0) } };
        Item::new(what, yard.frame.spot(u, v), yard.frame.angle, m.of).turn(turn_of(luck(site.key, "a tip").nth(n))).level(site.level_m).put(b);
        left -= 0.3 * wide * wide * tall;
        n += 1;
    }
}

/// Ore on its way: a heap, and the wagons, carts or lorries it leaves on.
fn out_of_the_gate(b: &mut Bench, here: &Here, site: &Site, yard: &mut Yard, m: &Mine) {
    if b.detail == Detail::Far { return; }
    let Some((w, id)) = m.works.zip(m.sends) else { return };
    let all = &here.sight.facts;
    let year = here.year;
    let whole = yard.span();
    let (frame, level, of) = (yard.frame, site.level_m, Thing::Site(id));
    for (g, n) in w.heap.iter().take(3) {
        let Some(good) = all.goods.get(*g) else { continue };
        let Some(ink) = inks::heap(good) else { continue };
        let m3 = seen::steps(*n as f64) * good.bulk_m3.max(0.3);
        if m3 < 3.0 { continue; }
        let mut wide = (2.0 * (6.0 * m3 / maths::PI).cbrt()).min(16.0);
        while wide > 1.5 {
            if let Some(o) = yard.take(wide * LARGE, wide * LARGE, [whole.u1 * 0.6, whole.v0 + whole.deep() * 0.35], 0.6) {
                let [u, v] = o.middle();
                Item::new(PieceWhat::Heap { ink, wide: dm(wide, 1.0) }, frame.spot(u, v), frame.angle, of).turn(turn_of(luck(site.key, "ore"))).level(level).put(b);
                break;
            }
            wide *= 0.75;
        }
    }
    if !m.runs { return; }
    let load = m.good.map_or(Load::Ore, |g| inks::load(all, g, year));
    let (what, many) = match w.makes.first().map(|o| o.sent).unwrap_or_default() {
        SentBy::Rail => (VehicleWhat::Truck, 6),
        SentBy::Lorry => (VehicleWhat::Lorry, 2),
        SentBy::Cart => (if year < 1790 { VehicleWhat::Cart } else { VehicleWhat::Wagon }, 2),
        SentBy::Boat | SentBy::Pipe => return,
    };
    let vehicle = PieceWhat::Vehicle(Vehicle { what, decade: decade(year - 6), load });
    let [wide, long] = takes(b, &vehicle);
    if what == VehicleWhat::Truck {
        // A siding under the screens, its wagons one behind the other.
        let run = (long + 1.5) * many as f64;
        if let Some((o, turned)) = yard.take_either(run + 8.0, wide + 1.5, [whole.u1 * 0.4, whole.v0 + 6.0], 0.3).or_else(|| yard.take_either(long * 2.0 + 8.0, wide + 1.5, [whole.u1 * 0.4, whole.v0 + 6.0], 0.3)) {
            b.taken.push((frame.ring(o), GroundInk::Ballast));
            let whole_run = if turned { o.deep() } else { o.wide() };
            let n = ((whole_run - 6.0) / (long + 1.5)).floor() as usize;
            let [u, v] = o.middle();
            let at = |x: f64| if turned { frame.spot(u, v + x) } else { frame.spot(u + x, v) };
            let angle = frame.angle + if turned { QUARTER } else { 0.0 };
            for i in 0..n { Item::new(vehicle.clone(), at(-whole_run / 2.0 + 2.0 + (long + 1.5) * (i as f64 + 0.5)), angle, of).level(level).put(b); }
            Item::new(PieceWhat::Way(WayPart::BufferStop), at(whole_run / 2.0 - 1.0), angle + maths::PI, of).level(level).put(b);
        }
        return;
    }
    for i in 0..many {
        let Some(o) = yard.take(wide, long, [whole.u1 * 0.3, whole.v0 + long], 0.7) else { break };
        let [u, v] = o.middle();
        Item::new(vehicle.clone(), frame.spot(u, v), frame.angle - QUARTER, of).turn(turn_of(luck(site.key, "a cart at the mine").nth(i as i64))).level(level).put(b);
    }
}

// ---------------------------------------------------------------- holes

/// Cubic metres that one of the small pits holds as it is drawn: some ten metres across at the
/// top and half of that at the foot, three deep.
const ONE_PIT_M3: f64 = 140.0;
const ONE_PIT_DEEP_M: f64 = 3.0;

/// Small pits and heaps of a few hands each, here and there over a vein: as many as the hole is
/// large that was dug there, old ones and new.
fn diggings(b: &mut Bench, here: &Here, site: &Site, m: &Mine) {
    let Some(mut yard) = Yard::of(site, 1.0) else { return };
    b.taken.push((site.edge.clone(), GroundInk::Dirt));
    let whole = yard.span();
    let many = (m.hole_m3 / ONE_PIT_M3).max(m.size * 2.0).ceil().clamp(2.0, 60.0) as usize;
    // Those in which somebody digs today, two to a pit, one with the spade and one with the barrow; the others are left as they are.
    let hands = m.people();
    let worked = hands.div_ceil(2);
    let tract = tract_of(b, site.gate);
    let level = site.level_m;
    tips(b, here, &mut yard, site, m);
    for i in 0..many {
        let own = luck(site.key, "a small pit").nth(i as i64);
        let near = [own.why("along").between(whole.u0, whole.u1), own.why("in").between(whole.v0, whole.v1)];
        let mut wide = own.why("how wide").between(7.0, 13.0);
        // Behind a narrow fence there is one at least, as wide as there is room for.
        while i == 0 && wide > 3.0 && yard.find(wide, wide, near, 0.8).is_none() { wide *= 0.85; }
        let Some(o) = yard.take(wide, wide, near, 0.8) else { continue };
        let [u, v] = o.middle();
        let at = yard.frame.spot(u, v);
        let ring = |r: f64| -> Vec<Spot> { (0..7).map(|k| at.step(maths::TAU * k as f64 / 7.0, r * own.why("its edge").nth(k).between(0.8, 1.0))).collect() };
        let (outer, inner) = (ring(wide / 2.0), ring(wide / 4.0));
        if touches(b, &outer) {
            let foot = level - ONE_PIT_DEEP_M as f32;
            between(b, &outer, level, &inner, foot, GroundInk::Mud, tract);
            round_floor(b, at, &inner, foot, GroundInk::Mud, tract);
        }
        b.taken.push((Ring(outer), GroundInk::Mud));
        if let Some(h) = yard.take(6.0, 6.0, [u + wide, v], 0.3) {
            let [u, v] = h.middle();
            Item::new(PieceWhat::Heap { ink: Ink::Gravel, wide: 24 }, yard.frame.spot(u, v), 0.0, m.of).turn(turn_of(own)).level(level).put(b);
        }
        if m.runs && i < worked.min(3) { dust(b, at, level - 1.5, 0.35); }
        if m.runs && i < worked && b.detail == Detail::Near { 
            let hand = |state| PieceWhat::Person { dress: people::dress(here.year), state };
            Item::new(hand(PersonState::Digging), at, own.between(0.0, maths::TAU), m.of).turn(turn_of(own)).level(level - ONE_PIT_DEEP_M as f32).put(b);
            if 2 * i + 1 < hands { Item::new(hand(PersonState::Barrow), at.step(own.why("where the barrow goes").between(0.0, maths::TAU), wide * 0.62), own.why("which way it goes").between(0.0, maths::TAU), m.of).turn(turn_of(own)).level(level).put(b); }
        }
    }
    out_of_the_gate(b, here, site, &mut yard, m);
}

/// An open pit or a quarry: steps down to a floor, a road that winds past them, whoever digs
/// there, and the heaps beside it.
fn pit(b: &mut Bench, here: &Here, site: &Site, m: &Mine) {
    let land = &here.sight.land;
    let level = site.level_m;
    let tract = tract_of(b, site.gate);
    let under = land.under(site.edge.middle()).map_or(RockId(0), |u| u.rock);
    let rock = inks::rock(&here.sight.facts, under);
    b.taken.push((site.edge.clone(), GroundInk::Dirt));

    // A fifth of the ground at the gate is for sheds, heaps and carts; the hole has the rest.
    let middle = site.edge.middle();
    let mouth_middle = site.gate.toward(middle, 1.18);
    let rim = mouth(&site.edge, mouth_middle, luck(site.key, "the edge of the hole"));
    let half = rim.iter().map(|s| s.far(mouth_middle)).fold(f64::INFINITY, f64::min);
    let done = m.rising.map_or(1.0, |r| r.done) as f64;
    // As deep as the ore it digs, as far as the hole is wide enough for steps down there.
    let wants = m.works.map_or(8.0, |w| seen::steps(w.depth_m as f64)).max(5.0) * done;
    let step_m = if m.way == Way::OpenPit { given::STEP_M.value * 1.4 } else { given::STEP_M.value * 0.55 };
    let lean = 0.45;
    let bench_m = if m.way == Way::OpenPit { 11.0 } else { 6.5 };
    let rows = ((wants / step_m).ceil().max(1.0)).min(((half * 0.72) / (bench_m + step_m * lean)).floor().max(1.0)).min(9.0) as usize;
    let step_m = (wants / rows as f64).clamp(2.0, step_m);
    let narrower = |r: f64| -> Vec<Spot> { rim.iter().map(|s| mouth_middle.toward(*s, ((half - r) / half).max(0.08))).collect() };
    let deep_at = |k: usize| level - (k as f64 * step_m) as f32;
    let owns = touches(b, &rim);
    let mut out = 0.0;
    let mut rings: Vec<Vec<Spot>> = vec![rim.clone()];
    for k in 0..rows {
        let face_in = narrower(out + step_m * lean);
        let last = k + 1 == rows;
        let ledge = if last { face_in.clone() } else { narrower(out + step_m * lean + bench_m) };
        if owns {
            between(b, &rings[rings.len() - 1].clone(), deep_at(k), &face_in, deep_at(k + 1), rock, tract);
            if !last { between(b, &face_in, deep_at(k + 1), &ledge, deep_at(k + 1), GroundInk::Dirt, tract); }
        }
        out += step_m * lean + bench_m;
        rings.push(ledge);
    }
    let bottom = rings[rows].clone();
    let floor_level = deep_at(rows);
    // A hole that nobody pumps fills with water.
    let left = m.works.is_some_and(|w| matches!(w.state, WorksState::Derelict)) && m.state != State::InUse;
    if owns {
        round_floor(b, mouth_middle, &bottom, floor_level, GroundInk::Dirt, tract);
        if left {
            let up = 0.45 * rows as f64 * step_m;
            let water: Vec<Spot> = narrower((out - bench_m).max(0.0) * 0.6);
            round_floor(b, mouth_middle, &water, floor_level + up as f32, GroundInk::Lake, tract);
        }
        road_down(b, &rings, &deep_at, rows, tract);
    }
    b.taken.push((Ring(rim.clone()), GroundInk::Dirt));

    let year = here.year;
    let own = luck(site.key, "a pit");
    if m.runs {
        // Whoever digs stands on the floor and looks at the face.
        let round = bottom.iter().map(|s| s.far(mouth_middle)).fold(f64::INFINITY, f64::min);
        let machines = year >= 1865 && m.size >= 0.3 && (m.way == Way::OpenPit || year >= 1935);
        if machines {
            let digger = PieceWhat::Mine(MinePart::Digger { decade: decade(year - 6) });
            let [wide, long] = takes(b, &digger);
            let many = (m.size.sqrt().ceil().clamp(1.0, 5.0) as usize).min((round * maths::TAU / (wide + 14.0)).floor().max(1.0) as usize);
            let fit = (round * 1.6 / long.max(1.0)).min(1.0);
            for i in 0..many {
                let angle = maths::TAU * (i as f64 + own.unit()) / many as f64;
                Item::new(digger.clone(), mouth_middle.step(angle, (round - long * fit * 0.55).max(0.0)), angle, m.of).turn(turn_of(own)).scaled(fit).level(floor_level).put(b);
                if m.hands > 0.0 { dust(b, mouth_middle.step(angle, (round - long * fit * 0.05).max(0.0)), floor_level, 0.8); }
            }
            if round > 26.0 && year >= 1935 && b.detail != Detail::Far {
                // In a great pit a truck as high as a house that never sees a road.
                let what = if year >= 1962 && m.way == Way::OpenPit && m.size >= 4.0 { VehicleWhat::Hauler } else { VehicleWhat::Lorry };
                let lorry = PieceWhat::Vehicle(Vehicle { what, decade: decade(year - 8), load: Load::Ore });
                for i in 0..many { Item::new(lorry.clone(), mouth_middle.step(maths::TAU * (i as f64 + 0.5 + own.unit()) / many as f64, round * 0.35), own.nth(i as i64).between(0.0, maths::TAU), m.of).level(floor_level).put(b); }
            }
        } else if b.detail != Detail::Far && m.hands > 0.0 {
            // One in five has the barrow.
            let (hands, barrows) = (m.people(), m.people() / 5);
            dust(b, mouth_middle.step(own.why("where they throw it up").between(0.0, maths::TAU), round * 0.7), floor_level, 0.4);
            people::about(b, mouth_middle, round * 0.4, round * 0.85, hands - barrows, PersonState::Digging, site.key, Some(floor_level), m.of);
            people::about(b, mouth_middle, round * 0.15, round * 0.4, barrows, PersonState::Barrow, site.key.and(1), Some(floor_level), m.of);
        }
    }

    // The ground at the gate: sheds, what was thrown out, what waits to be sent.
    if let Some(mut yard) = Yard::of(site, 1.0) {
        yard.close(Oblong::about(0.0, 6.0, 12.0, 12.0));
        close_round(&mut yard, &rim);
        let whole = yard.span();
        let shed = PlantPart { what: PlantWhat::Workshop, decade: decade(m.year), wide: 60, deep: 45, tall: 35, wall: Ink::DarkTimber, state: m.state };
        if let Some(o) = yard.take(6.0 * LARGE, 4.5 * LARGE, [whole.u0 * 0.3, whole.v0 + 10.0], 1.0) {
            let [u, v] = o.middle();
            Item::new(PieceWhat::Plant(shed), yard.frame.spot(u, v), yard.frame.angle - QUARTER, m.of).level(level).risen(done as f32).put(b);
        }
        tips(b, here, &mut yard, site, m);
        out_of_the_gate(b, here, site, &mut yard, m);
    }
}

/// The edge of a hole within a fence: round, a little uneven, and never over the fence.
fn mouth(edge: &Ring, middle: Spot, own: Chance) -> Vec<Spot> {
    const CORNERS: i64 = 22;
    let line = Line(edge.0.iter().copied().chain(edge.0.first().copied()).collect());
    let middle_in = edge.holds(middle);
    (0..CORNERS)
        .map(|i| {
            let angle = maths::TAU * i as f64 / CORNERS as f64;
            // Out from the middle until the fence is near.
            let far = edge.0.iter().map(|s| s.far(middle)).fold(0.0, f64::max);
            let (mut lo, mut hi) = (0.0, far);
            for _ in 0..12 {
                let mid = (lo + hi) / 2.0;
                let at = middle.step(angle, mid);
                if middle_in && edge.holds(at) && line.nearest(at).is_some_and(|n| n.2 > 4.0) { lo = mid; } else { hi = mid; }
            }
            middle.step(angle, (lo * own.why("uneven").nth(i).between(0.88, 1.0)).max(1.0))
        })
        .collect()
}

/// Closes the squares of a yard that lie in a hole.
fn close_round(yard: &mut Yard, rim: &[Spot]) {
    let ring = Ring(rim.to_vec());
    let whole = yard.span();
    const LOOKS: usize = 48;
    let (du, dv) = (whole.wide() / LOOKS as f64, whole.deep() / LOOKS as f64);
    for i in 0..LOOKS {
        for j in 0..LOOKS {
            let (u, v) = (whole.u0 + du * i as f64, whole.v0 + dv * j as f64);
            if ring.holds(yard.frame.spot(u + du / 2.0, v + dv / 2.0)) { yard.close(Oblong { u0: u, v0: v, u1: u + du, v1: v + dv }); }
        }
    }
}

/// From step to step, a ramp in the face, each further round than the one above.
fn road_down(b: &mut Bench, rings: &[Vec<Spot>], deep_at: &dyn Fn(usize) -> f32, rows: usize, tract: u32) {
    let n = rings[0].len();
    const WIDE_M: f64 = 6.0;
    for k in 0..rows {
        let (outer, inner) = (&rings[k], &rings[k + 1]);
        // Along two sides of the hole, from the edge of one step to the next below it, and round the corner between them: a hole
        // in a long yard has sharp ones, and straight from the one end to the other it would leave the face and stand in the air.
        let path = |i: usize| [outer[i % n], outer[(i + 1) % n].toward(inner[(i + 1) % n], 0.5), inner[(i + 2) % n]];
        // Where the edge bends into the hole that would lead through the land beside it, and one would look into the cut behind the
        // face: then it goes down a corner further on.
        let hole = Ring(outer.clone());
        let in_the_hole = |i: &usize| {
            let line = path(*i);
            (0..2).all(|p| (1..8).all(|t| [WIDE_M / 2.0, -WIDE_M / 2.0].iter().all(|by| hole.holds(line[p].toward(line[p + 1], t as f64 / 8.0).step(toward(line[p], line[p + 1]) + QUARTER, *by)))))
        };
        let line = path((0..n).map(|more| k * 3 + more).find(in_the_hole).unwrap_or(k * 3));
        let level = [deep_at(k), (deep_at(k) + deep_at(k + 1)) / 2.0, deep_at(k + 1)].map(|z| z + 0.15);
        let ways = [toward(line[0], line[1]), toward(line[1], line[2])];
        let half = off(ways[1], ways[0]) / 2.0;
        // Across it at its ends, and at the bend half way between the two.
        let across = [(ways[0], WIDE_M / 2.0), (ways[0] + half, WIDE_M / 2.0 / maths::cos(half).max(0.5)), (ways[1], WIDE_M / 2.0)];
        let side = |p: usize, s: f64| line[p].step(across[p].0 + QUARTER, s * across[p].1);
        for p in 0..2 {
            let q = p + 1;
            let deck = [at_level(b, side(p, 1.0), level[p]), at_level(b, side(p, -1.0), level[p]), at_level(b, side(q, -1.0), level[q]), at_level(b, side(q, 1.0), level[q])];
            face(&mut b.shaped, &deck, GroundInk::Gravel, tract, Vec3::Y);
            // The earth it lies on, down to the step below.
            for s in [1.0, -1.0] {
                let wall = [at_level(b, side(p, s), level[p]), at_level(b, side(q, s), level[q]), at_level(b, side(q, s), level[2]), at_level(b, side(p, s), level[2])];
                let away = Vec3::from_array(at_level(b, side(p, s * 2.0), 0.0)) - Vec3::from_array(at_level(b, line[p], 0.0));
                face(&mut b.shaped, &wall, GroundInk::Dirt, tract, away);
            }
        }
    }
}
