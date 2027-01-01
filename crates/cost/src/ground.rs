//! Ground made ready, and whoever stands on it bought out.
//!
//! Earth is moved by hours, and those are a kind of work of their own: what digs helps there
//! and nowhere else. A steam shovel takes its share of them where it costs less than the
//! spade, so a cheaper shovel makes every cutting cheaper, and nothing here knows what a
//! shovel is.

use crate::Bill;
use crate::bill::{Heap, months};
use crate::given::*;
use crate::sum::{Patience, Size};
use crate::town::{HECTARE_M2, Shelf, Town, line};
use base::geo::Bounds;
use base::*;
use board::{Look, WorksState};
use facts::{GroundKind, Medium, Task, Ware};
use land::{Clears, GroundWork, SiteUse, Use};
use ways::{NodeWhat, PieceWhat};

/// Hours by hand for a cubic metre of a rock, and tonnes of powder.
///
/// Hard rock is blasted (design page 8). Where there is no powder it is broken with fire
/// and wedges, as before anybody had any.
fn digging(town: &Town, rock: RockId) -> (f64, f64) {
    let rocks = &town.facts().rocks;
    let look = &town.look;
    let Some(rock) = rocks.get(rock) else {
        // Nobody knows what it is: as hard as rock is in the mean.
        let all: f64 = rocks.rows().iter().map(|r| r.dig_hours_m3).sum();
        return (all / rocks.len().max(1) as f64, 0.0);
    };
    let hours = rock.dig_hours_m3.max(0.1);
    if !rock.needs_powder {
        return (hours, 0.0);
    }
    let much = look.given(&POWDER);
    let by_wedge = hours * look.given(&BY_WEDGE).max(1.0);
    let hour = earth_hour(town);
    // Only where somebody sells it: a line through rock stood still for good, waiting for what it could have done without.
    let powder = town.facts().good(EXPLOSIVES).filter(|g| town.soon(*g)).map_or(f64::INFINITY, |g| town.had(g).each);
    if hours * hour + much * powder < by_wedge * hour { (hours, much) } else { (by_wedge, 0.0) }
}

/// Metres to the nearest place that gives or takes earth.
const NEAR_M: f64 = 100.0;

const EXPLOSIVES: &str = "explosives";

/// To dig a cubic metre, cart it off and lay it down somewhere near.
pub(crate) fn dig_m3(town: &Town, rock: RockId) -> f64 {
    let (hours, powder) = digging(town, rock);
    let look = &town.look;
    let blast = if powder > 0.0 { powder * town.facts().good(EXPLOSIVES).map_or(0.0, |g| town.had(g).each) } else { 0.0 };
    earth_hour(town) * (hours + land::carry_hours(look.givens, NEAR_M) + look.given(&land::FILL_HOURS)) + blast
}

/// To bring a cubic metre of filling from a pit beside the line, and ram it.
pub(crate) fn fill_m3(town: &Town) -> f64 {
    earth_hour(town) * (loosest(town) + land::carry_hours(town.look.givens, NEAR_M) + town.look.given(&land::FILL_HOURS))
}

/// Hours to dig a cubic metre of the loosest ground there is: whoever needs filling and has none
/// looks for that.
fn loosest(town: &Town) -> f64 {
    let hours = town.facts().rocks.rows().iter().map(|r| r.dig_hours_m3.max(0.1)).fold(f64::INFINITY, f64::min);
    if hours.is_finite() { hours } else { 0.0 }
}

fn earth_hour(town: &Town) -> f64 {
    town.packed.earth.map_or(town.sheet.common, |kind| town.hired(kind))
}

/// Earth, rock, piles, walls and drains, by the amounts that `land` found.
pub(crate) fn ready(town: &Town, work: &GroundWork) -> Bill {
    let look = &town.look;
    let mut heap = Heap::default();
    let mut earth = 0.0;
    let mut powder = 0.0;
    let mut cut = 0.0;
    for (rock, m3) in &work.cut_m3 {
        let (hours, blast) = digging(town, *rock);
        earth += hours * m3;
        powder += blast * m3;
        cut += m3;
    }
    // What was tipped and what was brought stand together in `over_t`. What is left of cut and fill
    // went from the one to the other, and only the rest of the bank had to be dug somewhere else.
    let over_m3 = work.over_t / look.given(&land::FILL_T_M3).max(0.1);
    let used = ((cut + work.fill_m3 - over_m3) / 2.0).clamp(0.0, cut.min(work.fill_m3));
    earth += work.fill_m3 * look.given(&land::FILL_HOURS);
    // Whatever is neither from the cutting nor brought from elsewhere is dug as far off as the plan says: all of the earth for a dam.
    let near = (work.fill_m3 - used - over_m3).max(0.0);
    earth += (used + near) * land::carry_hours(look.givens, work.carried_m);
    earth += (work.fill_m3 - used) * loosest(town);
    earth += work.over_t * look.given(&OVER_HOURS);
    earth += work.drained_m2 * look.given(&DRAIN_HOURS);
    if powder > 0.0
        && let Some(good) = town.facts().good(EXPLOSIVES)
    {
        heap.good(good, powder);
    }

    if work.piles_m > 0.0 {
        match town.facts().good(facts::load::TIMBER).filter(|g| town.had(*g).can()) {
            Some(timber) => {
                heap.good(timber, work.piles_m * look.given(&PILE_M3));
                heap.hours(town, town.packed.usual[Task::Hauling as usize], Task::Hauling, work.piles_m * look.given(&PILE_HOURS));
            }
            // Where no tree grows one digs down to firm ground and fills the hole with it.
            None => earth += work.piles_m * (land::carry_hours(look.givens, NEAR_M) + look.given(&land::FILL_HOURS)),
        }
    }

    let wall_m3: f64 = work.walls_m.iter().map(|(high, long)| look.given(&WALL_THICK) * high * high * long).sum();
    if wall_m3 > 0.0 {
        match masonry(town) {
            Some(material) => {
                let (goods, hours) = laid(town, material, wall_m3);
                goods.into_iter().for_each(|(g, n)| heap.good(g, n));
                heap.hours(town, town.packed.mason, Task::Tending, hours);
            }
            // Nothing to lay a wall of: the slope is dug back until it stands by itself,
            // three metres out for two up.
            None => {
                let bank: f64 = work.walls_m.iter().map(|(high, long)| 0.75 * high * high * long).sum();
                earth += bank * (land::carry_hours(look.givens, NEAR_M) + look.given(&land::FILL_HOURS));
            }
        }
    }
    heap.earth(town, earth);

    // Every good on the heap was looked for first, so there is always a bill.
    let mut bill = heap.settle(town).unwrap_or_default();
    let hours: f64 = bill.hours.iter().map(|h| h.1).sum();
    bill.months = months(town, hours, look.given(&GANG) * maths::pow(hours.max(1.0), 2.0 / 3.0));
    bill
}

/// The stuff that a retaining wall is laid of here: the one that costs least for each year
/// it stands.
fn masonry(town: &Town) -> Option<MaterialId> {
    *town.sheet.masonry.get_or_init(|| {
        let mason = town.packed.mason?;
        let hour = town.hired(town.packed.general(mason, Task::Tending));
        let mut best: Option<(f64, MaterialId)> = None;
        for (id, m) in town.facts().materials.iter() {
            // What bears nothing says so with a nought.
            if m.crush <= 0.0 || m.density <= 0.0 || !m.can.iter().any(|c| c == "laid") {
                continue;
            }
            let (goods, hours) = laid(town, id, 1.0);
            let coin: f64 = goods.iter().map(|(g, n)| n * town.had(*g).each).sum::<f64>() + hours * hour;
            let a_year = coin * town.waiting.a_year(m.lasts);
            if a_year.is_finite() && best.is_none_or(|b| a_year < b.0) {
                best = Some((a_year, id));
            }
        }
        best.map(|b| b.1)
    })
}

/// So many cubic metres of walling: the goods, and the mason's hours.
fn laid(town: &Town, material: MaterialId, m3: f64) -> (Vec<(GoodId, f64)>, f64) {
    let facts = town.facts();
    let m = &facts.materials[material];
    let weight = |g: GoodId| facts.goods[g].weight_t;
    let tonnes = m.density / 1000.0 * m3;
    // `with` stands for each tonne of the stuff itself, so mortar weighs in the wall too.
    let mortar: f64 = m.with.iter().map(|(g, n)| n * weight(*g)).sum();
    let itself = tonnes / (1.0 + mortar);
    let mut goods = vec![(m.good, if weight(m.good) > 0.0 { itself / weight(m.good) } else { itself })];
    goods.extend(m.with.iter().map(|(g, n)| (*g, n * itself)));
    (goods, tonnes * m.work_hours[0])
}

// ---------------------------------------------------------------- who stands there

/// To buy out and clear everybody on some ground, but for whoever wants to build there. None
/// where somebody will not sell.
pub(crate) fn clearing(town: &Town, work: &GroundWork, asker: Party, forced: bool) -> Option<f64> {
    let own = |holder: Party| asker != Party::Nobody && holder == asker;
    let mut all = 0.0;
    for who in &work.clears {
        all += match who {
            Clears::Field { holder, .. } if own(*holder) => continue,
            Clears::Site(id) if town.look.land.sites.get(*id).is_some_and(|s| own(s.holder)) => continue,
            Clears::Field { tract, what, m2, .. } => field(town, *tract, *what, forced)? * *m2 as f64,
            Clears::Houses { street, count } => houses(town, *street, *count as f64, forced)?,
            Clears::Site(id) => site(town, *id, forced)?,
        };
    }
    Some(all)
}

/// [`crate::is_crossed`].
pub(crate) fn is_crossed(look: &Look, yard: &Ring) -> bool {
    // A twentieth of its breadth is a corner, for a smithy as for an airfield.
    let corner_m = maths::sqrt(yard.area_m2()) / 20.0;
    let each_m = corner_m.clamp(2.0, 25.0);
    let round = yard.bounds();
    look.ways.links_in(&round, look.day).into_iter().any(|id| {
        let l = &look.ways.links[id];
        if !look.facts.way_kinds.get(l.kind).is_some_and(|k| matches!(k.medium, Medium::Road | Medium::Rail | Medium::Canal | Medium::River)) { return false; }
        // The track to a gate that leads nowhere else ends there and does not go through: when a works moves its fence outward the last steps to its own gate lie inside.
        let is_at_a_gate = |n: &NodeId| {
            let n = &look.ways.nodes[*n];
            matches!(n.what, NodeWhat::Gate(_)) && yard.holds(n.at) && n.links.iter().filter(|l| look.ways.links[**l].closed.is_none()).count() == 1
        };
        if l.ends.iter().any(is_at_a_gate) { return false; }
        let mut inside = 0;
        let mut along = 0.0;
        for w in l.line.0.windows(2) {
            let long = w[0].far(w[1]);
            let n = (long / each_m).ceil().max(1.0);
            let under = |m: f64| l.pieces.iter().any(|p| p.what == PieceWhat::Tunnel && p.from_m as f64 <= m && m <= p.to_m as f64);
            if Bounds::of(w).meets(&round) { inside += (0..n as usize).filter(|i| { let t = *i as f64 / n; yard.holds(w[0].toward(w[1], t)) && !under(along + long * t) }).count(); }
            along += long;
        }
        inside as f64 * each_m > corner_m
    })
}

/// What a pound a year for as long as anybody thinks ahead is worth to an owner.
fn for_ever(town: &Town) -> f64 {
    maths::annuity(town.waiting.rate, town.look.given(&AHEAD).max(1.0))
}

/// Will this owner not sell? Asked by name and not by day, so the answer stands for as long
/// as the thing does, and nobody gets another one by asking again.
fn will_not(town: &Town, whose: Key, share: &Given) -> bool {
    let look = &town.look;
    look.chance.who(whose).why("will not sell").happens(look.given(share))
}

/// What an owner takes for a thing that is worth so much to them.
fn takes(town: &Town, worth: f64, forced: bool) -> f64 {
    worth * (1.0 + town.look.given(if forced { &COURT_ADDS } else { &WANTS_MORE }))
}

/// A square metre of open ground in somebody's hands, by what the land earns.
pub(crate) fn field(town: &Town, tract: TractId, what: Use, forced: bool) -> Option<f64> {
    let look = &town.look;
    let owner = look.land.tracts.get(tract)?.key.and(what as u64);
    if !forced && will_not(town, owner, &FIELD_WILL_NOT) {
        return None;
    }
    let earns = look.board.tracts.get(tract).map_or(0.0, |t| t.rent.to_f64().0) / HECTARE_M2;
    // What fields let for where this one lies. A line goes through the country of many towns, and
    // what is asked at the gate of the one that builds it is nothing to those sixty kilometres off.
    let market = look.board.tracts.get(tract).and_then(|t| t.market).unwrap_or(town.id);
    let ground = town.rent_in(market, GroundKind::Farm);
    // Standing timber is not reckoned: whoever sells a wood fells it first.
    Some(takes(town, earns.max(ground).max(0.0) * for_ever(town), forced))
}

/// So many of a street's houses: their walls or what they are let for, whichever is more,
/// their dear ground, and pulling them down.
pub(crate) fn houses(town: &Town, street: StreetId, count: f64, forced: bool) -> Option<f64> {
    let look = &town.look;
    let s = look.land.streets.get(street)?;
    let all: u32 = s.houses.iter().map(|h| h.count).sum();
    if all == 0 || count <= 0.0 {
        return Some(0.0);
    }
    if !forced && will_not(town, s.key, &WILL_NOT) {
        return None;
    }
    let room = line(look, town.id, look.facts.ware(Ware::Room(look.board.rooms_of(street)))).and_then(|l| l.going.or(l.price).or(l.slow));
    let one = Size::new(1.0);
    let mut worth = 0.0;
    let mut work = 0.0;
    for h in &s.houses {
        let share = h.count as f64 / all as f64 * count;
        let Some(build) = look.facts.builds.get(h.build) else { continue };
        let age = (look.day.year() - h.built).max(0) as f64;
        let let_for = room.map_or(0.0, |r| ByMonth::of(r.to_f64()).a_year().0 * build.rooms * (1.0 - h.empty as f64 / h.count.max(1) as f64));
        // What cannot be built any more has no walls to be paid for, only its rent.
        let house = match town.raised(h.build) {
            None => let_for * for_ever(town),
            Some(raised) => {
                let left = (raised.longest - age).max(10.0);
                let upkeep: f64 = raised.a_year(&one, &Patience::new(0.0), 0.0).0;
                work += raised.labour * look.given(&PULL_DOWN) * share;
                let walls = raised.coin(&one) * (1.0 - raised.worn(age));
                walls.max((let_for - upkeep).max(0.0) * maths::annuity(town.waiting.rate, left))
            }
        };
        let ground = (build.floor_m2 + build.yard_m2) * town.rent(GroundKind::Town) * for_ever(town);
        worth += (house + ground) * share;
    }
    Some(takes(town, worth, forced) + work)
}

/// A whole site. A works is worth its plant or what it earns. A road or a railway wants a
/// new course round. A school or a church has to be built again somewhere else.
pub(crate) fn site(town: &Town, id: SiteId, forced: bool) -> Option<f64> {
    let look = &town.look;
    let s = look.land.sites.get(id)?;
    if s.gone.is_some() {
        return Some(0.0);
    }
    let ground = s.edge.area_m2() * town.rent(GroundKind::Works) * for_ever(town);
    let mut stubborn = true;
    let walls = match s.what {
        SiteUse::Way(link) => {
            let link = look.ways.links.get(link)?;
            let kind = look.facts.way_kinds.get(link.kind)?;
            let mut metre = 0.0;
            for (build, n) in &kind.metre {
                // Where nobody here knows how to lay such a one, or it is not to be had, the new course
                // is a track. That is no reason to let nobody across.
                metre += town.raised(*build).map_or(0.0, |r| r.coin(&Size::new(1.0))) * n;
            }
            return Some(metre * link.lanes.max(1) as f64 * look.given(&NEW_COURSE));
        }
        SiteUse::Works | SiteUse::Mine | SiteUse::Pit | SiteUse::Tip => {
            let works = town.page.works_at(look, id).and_then(|w| look.board.works.get(w));
            match works.filter(|w| matches!(w.state, WorksState::Rising | WorksState::Running | WorksState::Slack | WorksState::Homes)) {
                // The flats in it are entered in the street, and nothing says to whom those in these walls belong. Whoever bought the ground would pay none of them, so nobody gets it.
                Some(w) if w.state == WorksState::Homes => return None,
                Some(w) => {
                    let mut again = 0.0;
                    let mut left = 1.0f64;
                    for (build, year, size) in &w.parts {
                        let Some(raised) = town.raised(*build) else { continue };
                        let age = (look.day.year() - *year as i32).max(0) as f64;
                        again += raised.coin(&Size::new(*size as f64)) * (1.0 - raised.worn(age));
                        left = left.max(raised.longest - age);
                    }
                    again.max(w.earns.to_f64().at_least_none().0 * maths::annuity(town.waiting.rate, left))
                }
                // Cold walls. Their owner is glad of anybody.
                None => {
                    stubborn = false;
                    0.0
                }
            }
        }
        SiteUse::Public(build) => {
            let b = look.facts.builds.get(build)?;
            let size = (s.edge.area_m2() / (b.floor_m2 + b.yard_m2).max(1.0)).clamp(b.sizes[0], b.sizes[1].max(b.sizes[0]));
            match town.raised(build) {
                Some(again) => again.coin(&Size::new(size)),
                // Nobody can build another. Then only a court gets it down.
                None if forced => 0.0,
                None => return None,
            }
        }
        SiteUse::Farm | SiteUse::Park => 0.0,
        // The town cannot do without it, and nothing here can say what another would cost.
        SiteUse::Station | SiteUse::Harbour | SiteUse::Reservoir => return None,
    };
    if stubborn && !forced && will_not(town, s.key, &WILL_NOT) {
        return None;
    }
    Some(takes(town, walls + ground, forced))
}
