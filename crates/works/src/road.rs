//! The way from a gate to the town: how loads get there and back, what that costs, and who is
//! paid for the use of it.
//!
//! A works sells and buys in the market of its town. Everything that goes through its gate
//! has to be brought there, by the lane, or by the siding that somebody laid because so much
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
    let travels = match look.facts.goods[good].travels {
        // What goes out by a wire needs a cart all the same for what comes in.
        Travels::Never | Travels::Pipe | Travels::Wire => Travels::Loose,
        by_road => by_road,
    };
    match look.ways.route(look.land, at, middle, &look.board.rates, travels, look.facts) {
        Some(route) => {
            let toll: f64 = route.links.iter().filter_map(|(l, _)| look.ways.links.get(*l)).map(|l| l.toll[0].to_f64() * l.length_m / 1000.0).sum();
            Road { on: Some(look.day), tonne: route.tonne, toll: toll.min(route.tonne), links: route.links }
        }
        None => Road { on: Some(look.day), tonne: mine::cart(look, at, town), toll: 0.0, links: Vec::new() },
    }
}

/// Looks it up again when it is time to, or when something new was built. Small shops stand in
/// the town and have no gate.
pub fn see_to(w: &mut Workplace, look: &Look) {
    if !w.has_ground() || w.lines.is_empty() { return; }
    let old = w.road.on.is_none_or(|on| (look.day - on) as f64 >= look.given(&ROAD_DAYS));
    if old { w.road = look_up(look, w.at, w.town, w.good); }
}

/// Something went out of the gate or came in.
pub fn passes(w: &mut Workplace, good: GoodId, amount: f64, out: bool, look: &Look) {
    if !w.has_ground() { return; }
    w.passed[if out { 0 } else { 1 }] += load_t(look, &[(good, amount)]);
}

/// Once a week: tells the ways what went over them, and pays the tolls.
pub fn tell(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    let [out, back] = std::mem::take(&mut w.passed);
    if out + back <= 0.0 { return; }
    let who = Party::Works(id);
    for (link, forth) in &w.road.links {
        let Some(l) = look.ways.links.get(*link).filter(|l| l.closed.is_none()) else {
            // It is not there any more. The carter has gone round and wants to be asked again.
            w.road.on = None;
            continue;
        };
        for (tonnes, forth) in [(out, *forth), (back, !*forth)] {
            if tonnes > 0.0 { tray.way(who, 0, WayAct::Pass { link: *link, forth, tonnes: tonnes as f32, people: 0.0 }); }
        }
        let due = Coin::from_f64(l.toll[0].to_f64() * l.length_m / 1000.0 * (out + back));
        if due.is_some()
            && l.owner != Party::Nobody
            && let Some(purse) = w.purse
            && let Some(to) = look.books.purses_of(l.owner).first().copied()
        {
            tray.book(who, 0, BookAct::Pay { from: purse, to, most: due, why: Why::Toll });
            w.accounts.month.dues += due.to_f64();
        }
    }
}
