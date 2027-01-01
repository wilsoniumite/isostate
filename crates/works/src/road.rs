//! The way from a gate to the town: how loads get there and back, what that costs, and who is
//! paid for the use of it.
//!
//! A works sells and buys in the market of its town. What goes through its gate has to be brought
//! there, unless it stands among the villages and deals with a neighbour, by the lane, or by the siding that somebody laid because so much
//! goes that way. So its loads are told to the ways like a merchant's, and whoever owns the
//! line has his toll for them.

use crate::given::*;
use crate::memory::*;
use crate::mine;
use crate::sums::load_t;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Why};
use facts::Travels;
use ways::WayAct;

/// Looks up the way from a gate to the middle of a town, for the kind of load that most of it
/// is.
pub fn look_up(look: &Look, at: Spot, town: TownId, good: GoodId) -> Road {
    let Some(middle) = look.board.towns.get(town).map(|t| t.middle) else { return Road::default() };
    let mut road = match look.ways.trip(look.land, at, middle, &look.board.rates, by_cart(look, good), look.facts) {
        Some(ways::Trip { route, parts }) => {
            let links: Vec<(LinkId, bool, f64)> = route.links.iter().zip(parts).map(|((l, forth), part)| (*l, *forth, part)).collect();
            let toll: f64 = links.iter().filter_map(|(l, _, part)| Some(toll(look.ways.links.get(*l)?, *part))).sum();
            let hours = hands(look, &links, route.km as f64, route.changes);
            Road { on: Some(look.day), tonne: route.tonne, toll: toll.min(route.tonne), hours, hire: 0.0, links }
        }
        None => Road { on: Some(look.day), tonne: mine::cart(look, at, town), hours: hands(look, &[], at.far(middle) / 1000.0, 0), ..Road::default() },
    };
    road.hire = hire(&road, town, look);
    road
}

/// Pounds a tonne to the owner of a way for going along a part of it.
fn toll(link: &ways::Link, part: f64) -> f64 { link.toll[0].to_f64() * link.to_go_m() / 1000.0 * part }

/// How a good goes through a gate. What goes out by a wire needs a cart all the same for what comes in.
pub fn by_cart(look: &Look, good: GoodId) -> Travels {
    match look.facts.goods[good].travels {
        Travels::Never | Travels::Pipe | Travels::Wire | Travels::Signal => Travels::Loose,
        by_road => by_road,
    }
}

/// Pounds a tonne from a spot to the market of its town by the ways that are there: what a works would pay whose gate stood at that spot ([`look_up`]), for whoever thinks of founding one.
///
/// Founders went by the way of a farmer ([`mine::cart`]), who begins in the middle of his field and has open ground to cross before he comes to a lane. On the mean of 5,500 works of 1836 that was three and a half times what
/// their carts really cost: clay and sand an hour from a town seemed to cost more to fetch than to dig and burn, and nobody opened a pit there; and where it was too cheap somebody did, and found out.
pub fn tonne(look: &Look, at: Spot, town: TownId, travels: Travels) -> f64 {
    let way = look.board.towns.get(town).and_then(|t| look.ways.route(look.land, at, t.middle, &look.board.rates, travels, look.facts));
    way.map_or_else(|| mine::cart(look, at, town), |r| r.tonne)
}

/// Hours of hands for a tonne over a way, there and back with an empty cart, and at both ends.
/// They follow from how much a cart holds and how fast it goes. Were they reckoned back from
/// pounds, a town with low wages under a dear country's freight would seem to need a hundred
/// carters for one cart, and would bid for them.
fn hands(look: &Look, links: &[(LinkId, bool, f64)], km: f64, changes: u8) -> f64 {
    let kinds = &look.facts.way_kinds;
    let on = |kind: WayKindId| {
        let carrier = look.board.rates.by_kind.get(kind).map_or(0, |r| r.carrier as usize);
        kinds.get(kind)?.carriers.get(carrier).or(kinds.get(kind)?.carriers.first()).filter(|c| c.carries_t > 0.0 && c.km_an_hour > 0.0)
    };
    let crew = |c: &facts::Carrier| c.crew.iter().map(|m| m.1).sum::<f64>();
    let mut hours = 0.0;
    let mut by_links = 0.0;
    let mut load = 0.0f64;
    for (l, part) in links.iter().filter_map(|(l, _, part)| Some((look.ways.links.get(*l)?, *part))) {
        let Some(c) = on(l.kind) else { continue };
        let along = l.to_go_m() / 1000.0 * part;
        by_links += along;
        hours += 2.0 * along * crew(c) / (c.km_an_hour * c.carries_t);
        load = load.max(c.load_hours_t);
    }
    // The rest goes over open ground.
    hours + (km - by_links).max(0.0) * look.given(&FIRST_CART) + load * (2.0 + 2.0 * changes as f64)
}

/// Looks it up again when it is time to, or when something new was built. Small shops stand in
/// the town and have no gate.
pub fn see_to(w: &mut Workplace, look: &Look) {
    if !w.has_ground() || w.lines.is_empty() { return; }
    // No cart leaves the gate of a works that is cold. When it is lit again it asks.
    if w.is_cold() && w.road.on.is_some() { return; }
    let old = w.road.on.is_none_or(|on| (look.day - on) as f64 >= look.given(&ROAD_DAYS));
    if old { w.road = look_up(look, w.at, w.town, w.good); }
}

/// Pounds a tonne for the horse and the cart: whatever the freight of the country is more than
/// what a works' own hands cost here.
pub fn hire(road: &Road, town: TownId, look: &Look) -> f64 {
    let wage = crate::sums::hauler(look).map_or(0.0, |t| cost::wage(look, town, t));
    (road.tonne - road.toll - road.hours * wage).max(0.0)
}

/// Something went out of the gate or came in, to somebody or from somebody. What a works among
/// the villages sells to its neighbours or buys of them never goes by the town, and neither a
/// horse nor a toll is paid for it ([`crate::sums::load_by_town`] expects as much).
pub fn passes(w: &mut Workplace, good: GoodId, amount: f64, out: bool, other: Party, look: &Look) {
    if !w.has_ground() { return; }
    let is_out = look.board.towns.get(w.town).is_some_and(|t| t.is_out(w.at));
    let by_town = if is_out { 1.0 - look.board.out_there(other, look.land) } else { 1.0 };
    w.passed[if out { 0 } else { 1 }] += load_t(look, &[(good, amount)]) * by_town;
}

/// Once a week: tells the ways what went over them, and pays the tolls.
pub fn tell(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    let [out, back] = std::mem::take(&mut w.passed);
    if out + back <= 0.0 { return; }
    let who = Party::Works(id);
    for (link, forth, part) in &w.road.links {
        let Some(l) = look.ways.links.get(*link).filter(|l| l.closed.is_none()) else {
            // It is not there any more. The carter has gone round and wants to be asked again.
            w.road.on = None;
            continue;
        };
        // Traffic is counted by whole links: what goes along a part of one passes there all the same.
        for (tonnes, forth) in [(out, *forth), (back, !*forth)] {
            if tonnes > 0.0 { tray.way(who, 0, WayAct::Pass { link: *link, forth, tonnes: tonnes as f32, people: 0.0, near: true }); }
        }
        let due = Coin::from_f64(toll(l, *part) * (out + back));
        if due.is_some()
            && l.owner != Party::Nobody
            && let Some(purse) = w.purse
            && let Some(to) = look.books.purses_of(l.owner).first().copied()
        {
            // What of it was paid stands in his accounts tonight (`hear`).
            tray.book(who, 0, BookAct::Pay { from: purse, to, most: due, why: Why::Toll });
        }
    }
    // The horse and its cart are a farmer's, who is paid for lending them.
    let hire = Coin::from_f64(w.road.hire * (out + back));
    let farms = Party::Farms(w.town);
    if hire.is_some()
        && let Some(purse) = w.purse
        && let Some(to) = look.books.purse_at(farms, w.town).or_else(|| look.books.purses_of(farms).first().copied())
    {
        tray.book(who, 0, BookAct::Pay { from: purse, to, most: hire, why: Why::Freight });
        w.accounts.month.goods += hire.to_f64();
    }
}
