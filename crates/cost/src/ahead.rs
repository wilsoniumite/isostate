//! Laying in (design page 4: "A town that lives by its canal lays in coal and grain in the autumn").
//!
//! What comes by water comes dearly, or not at all, while there is ice, and in the dry month of a small
//! river. Everybody along it knows when that is in a usual year. Whoever needs the thing in those weeks
//! can have it brought before and let it lie, and does so for as many of them as lying costs less than
//! the dearer way. So a coal merchant fills his yard in October for the whole winter, a dealer in silk
//! hardly notices, and milk is not laid in at all.
//!
//! One rule for merchants and for works, each at their own patience.

use crate::given::*;
use crate::town::line;
use base::*;
use board::{Look, WareLine};
use facts::{RoomKind, Ware};

const MONTHS: usize = 12;
/// Weeks in a month.
const WEEKS: f64 = calendar::DAYS_IN_YEAR as f64 / 7.0 / 12.0;

/// Weeks from today to the middle of the month after so many others; nought for this one.
fn until(day: Day, k: usize) -> f64 { if k == 0 { 0.0 } else { (k as f64 + 0.5 - day.through_month()) * WEEKS } }

/// So many weeks' use, beside what one always has, that should lie there today, when bringing a measure
/// costs so much in each month of a usual year, and so much today. `keeps` is the part of its worth that
/// it loses in a week on the shelf.
///
/// For each month to come the cheapest time to bring what will be used in it is found, the lying counted
/// in. What falls on today lies there today. A few weeks before the ice all boats are wanted at once, and
/// so is all coin: what one month cannot bring is brought in the one before, as far as that still pays.
pub fn lays_in(look: &Look, by_month: &[f32; MONTHS], today: f64, worth: f64, keeps: f64) -> f64 {
    if worth <= 0.0 { return 0.0; }
    lays(look.day, look.given(&BEFORE_WINTER).max(1.0), look.given(&LAYS_IN_FOR), by_month, today, worth, keeps)
}

fn lays(day: Day, most: f64, least: f64, by_month: &[f32; MONTHS], today: f64, worth: f64, keeps: f64) -> f64 {
    let lying = worth * keeps.max(0.0);
    let first = day.month().0 as usize;
    let brings = |k: usize| if k == 0 { today } else { by_month[(first + k) % MONTHS] as f64 };
    let costs = |used: usize, brought: usize| brings(brought) + lying * (until(day, used) - until(day, brought));
    // Of the use of each month (the row) the part that is brought in each other, this month being the first.
    let mut comes = [[0.0f64; MONTHS]; MONTHS];
    for used in 1..MONTHS {
        // The latest, unless an earlier one saves something worth the thought.
        let mut best = used;
        for brought in (0..used).rev() {
            if costs(used, brought) + worth * least < costs(used, best) { best = brought; }
        }
        comes[used][best] = 1.0;
    }
    for brought in (1..MONTHS).rev() {
        // Its own use first, and then that of the months after it in their order.
        let mut room = most;
        for used in brought..MONTHS {
            let much = comes[used][brought];
            let stays = much.min(room);
            room -= stays;
            if much <= stays { continue; }
            comes[used][brought] = stays;
            let to = if costs(used, brought - 1) < brings(used) { brought - 1 } else { used };
            comes[used][to] += much - stays;
        }
    }
    let now: f64 = (1..MONTHS).map(|used| comes[used][0]).sum();
    // As much of it can still come before the month is over as beside the usual use.
    ((now - (1.0 - day.through_month()) * (most - 1.0)) * WEEKS).max(0.0)
}

/// Weeks until it is cheaper to bring something than it is today, where today is one of the dear times:
/// so long what lies there has to last. Nought in good times.
pub fn holds_until(day: Day, by_month: &[f32; MONTHS], today: f64) -> f64 {
    let first = day.month().0 as usize;
    let cheap = by_month.iter().copied().fold(f32::INFINITY, f32::min) as f64;
    // Dear is what costs at least as much again as in the best month.
    if today < 2.0 * cheap { return 0.0; }
    let half = (today + cheap) / 2.0;
    (1..MONTHS).find(|k| (by_month[(first + k) % MONTHS] as f64) < half).map_or(0.0, |k| ((k as f64 - day.through_month()) * WEEKS).max(0.0))
}

/// Pounds a month for which a room at the front of a house comes, for goods, a bench or a counter: what families pay for one in the same town, since whoever lets it could let it
/// to them. Whoever hires one begins with that, as whoever hires a hand begins with what hands come for ([`crate::hiring::comes_for`]), and never with what the last one was let
/// for: that was perhaps his own bid. While all began there and asked for more rooms than there were, a room for which a family gave a tenth of a pound a month cost a merchant
/// eighteen. None where nobody has let one yet.
pub fn room_comes_for(look: &Look, town: TownId) -> Option<f64> {
    let l = line(look, town, look.facts.ware(Ware::Room(RoomKind::Home)))?;
    l.slow.or(l.price).map(Price::to_f64).filter(|p| *p > 0.0)
}

/// Pounds a month for such a room by whoever adds up what it costs him to have one: what they were let for in this month, and where none was, what one comes for.
pub fn a_room(look: &Look, town: TownId) -> Option<f64> {
    let let_for = line(look, town, look.facts.ware(Ware::Room(RoomKind::Shop)))?.going.map(Price::to_f64);
    let_for.filter(|p| *p > 0.0).or_else(|| room_comes_for(look, town))
}

/// What a year on the shelf takes of a good, as a part of what it is `worth`: what rots, and the room. It is bought
/// again as it rots, so of milk that is many times its price. (Beside it stands the waiting, which each asks
/// for himself, and the thieves of a shop.)
pub fn wastes(look: &Look, town: TownId, good: GoodId, worth: f64) -> f64 {
    let g = &look.facts.goods[good];
    let m3 = g.under_a_roof_m3();
    let room = if m3 <= 0.0 { 0.0 } else { a_room(look, town).unwrap_or(0.0) * 12.0 * m3 / look.given(&ROOM_M3) };
    calendar::DAYS_IN_YEAR as f64 * g.spoils_a_day + room / worth.max(1e-9)
}

/// What the market of a town alone would have given somebody this week who came for a ware with as much coin
/// as he usually has for it: the part of those who asked at the price of the day that got it, and how many times the
/// `usual` it cost. Those who went home because the price had climbed (`WareLine::short`) are in the second already: at
/// twice the price the same coin buys half. Where nobody sells any it is as dear as those would have paid who went
/// home without. For what people remember of shortages ([`judging::Short`]).
pub fn runs_short(line: &WareLine, usual: f64) -> (f64, f64) {
    let had = part_had(line);
    let price = line.price.or(line.turned_away).map_or(usual, Price::to_f64);
    let dear = if usual > 0.0 { (price / usual).max(1.0) } else { 1.0 };
    (had / dear, dear)
}

/// Of all that was asked for at the price of the day to be used, the part that was had. Whoever came to fill his store and went without does
/// not count: he would lie in for ten weeks and finds the shelf empty, but he has not run short, and if he took it for that he would lie in for
/// more the next time. Whoever did fill his store counts among those who were served. It was there at that price, and anybody might have had it
/// for the week. (Until 25 December 2026 he did not count either, and a market on which nearly all bought for the store
/// and one buyer for the week went without was one on which there had been nothing at all.)
pub fn part_had(line: &WareLine) -> f64 {
    let (sold, lacks) = (line.sold.to_f64(), (line.unmet - line.to_keep).to_f64().max(0.0));
    if sold > 0.0 { sold / (sold + lacks) } else if lacks > 0.0 || line.price.is_none() { 0.0 } else { 1.0 }
}
