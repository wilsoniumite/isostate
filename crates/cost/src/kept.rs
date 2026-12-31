//! What a thing is worth that is kept, and the room in which it lies (design page 23, *What it will fetch later*).
//!
//! Whoever has too much of a thing knows that the last of it will be wanted again. So he asks what it will fetch when all is gone that stands there now, less what it costs him to
//! wait for that: [`if_kept`], one sum for whoever sells. How much stands there says [`lies`], and what the next one will cost then [`anew`]. Room, rot and waiting are reckoned by
//! [`wastes`], and what a room costs whoever has goods to lay down by [`a_room`].

use crate::given::*;
use crate::sum::NEVER;
use crate::town::{line, with};
use base::*;
use board::{Look, WareLine};
use facts::{RoomKind, Ware};
use judging::{Ahead, Costs, Lies};

/// Pounds for which a room at the front of a house comes, for goods, a bench or a counter: what families pay for one in the same town, since whoever lets it could let it
/// to them. Whoever hires one begins with that, as whoever hires a hand begins with what hands come for ([`crate::hiring::comes_for`]), and never with what the last one was let
/// for: that was perhaps his own bid. While all began there and asked for more rooms than there were, a room for which a family gave a tenth of a pound a month cost a merchant
/// eighteen. None where nobody has let one yet.
pub fn room_comes_for(look: &Look, town: TownId) -> Option<ByMonth<f64>> {
    let l = line(look, town, look.facts.ware(Ware::Room(RoomKind::Home)))?;
    l.slow.or(l.price).map(|p| ByMonth::of(p.to_f64())).filter(|p| p.is_some())
}

/// Pounds for such a room by whoever adds up what it costs him to have one: what they were let for in this month, and where none was, what one comes for.
pub fn a_room(look: &Look, town: TownId) -> Option<ByMonth<f64>> {
    let let_for = line(look, town, look.facts.ware(Ware::Room(RoomKind::Shop)))?.going.map(|p| ByMonth::of(p.to_f64()));
    let_for.filter(|p| p.is_some()).or_else(|| room_comes_for(look, town))
}

/// How much of a thing is for sale in a town, in weeks until it is gone, and when there is more. Of what comes off the land the farms count every barn ([`board::OffLand`]). Of all else it is
/// what is left on the stalls when the market is over, beside what users buy there and merchants carry away: a town has stoves and clocks for thirty years in its houses, and for a week in its
/// shops.
pub fn lies(look: &Look, town: TownId, good: GoodId) -> Lies {
    if let Some(x) = look.board.off_land(town, good) {
        // Of what comes in all the year round there is always more tomorrow, and nobody waits for a harvest of milk or wood.
        return Lies { weeks: x.weeks as f64, until: if x.every > 0.0 { x.until as f64 } else { 0.0 }, every: x.every as f64, grows: x.grows as f64, lacks: x.lacks as f64 };
    }
    let on_the_stalls = |l: &WareLine| {
        // Of a month each, and offered once a week: what goes at its first market has not waited, and what stands there for the tenth time has waited nine weeks.
        let goes = (l.to_use.max(l.use_usual) + l.carried).to_f64();
        let left = l.offered.to_f64() - goes;
        if !left.is_some() { 0.0 } else if goes.is_some() { left / goes } else { f64::INFINITY }
    };
    Lies { weeks: line(look, town, look.facts.ware(Ware::Good(good))).map_or(0.0, on_the_stalls), until: 0.0, every: 0.0, grows: 1.0, lacks: 0.0 }
}

/// What the next of it will cost in a town when all is gone that stands there: what it takes to make it or to have it sent, whichever is less, whatever it went for while there was too
/// much of it. None for what fields and herds give and for what falls off beside something else: nobody makes more of that because it is wanted, and it costs what it has cost for years.
fn anew(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let made_for_itself = |r: RecipeId| look.facts.recipes[r].main() == good;
    if !look.facts.find.made_by[good].iter().any(|r| made_for_itself(*r)) { return None; }
    with(look, town, |t| {
        let own = if t.last_week().get(good.index()).and_then(|c| c.recipe).is_some_and(made_for_itself) { t.own(good) } else { NEVER };
        Some(own.min(t.brought(good).each)).filter(|c| *c > 0.0 && *c < NEVER)
    })
}

/// Pounds that a measure of a thing is worth today to whoever has too much of it and can keep it: what it will fetch when its turn comes, less the waiting, the rot and the room until then
/// ([`Ahead::to_keep`]). One sum for whoever sells, be it a farm, a family, a bench, a works, a merchant or a carrier (`TREATIES.md`, *What a sack is worth that is kept*), and nobody who
/// has a heap asks less, but for the two that are named there. `ahead` is what he makes of its price, and `waits` what he asks for a year without his coin.
///
/// While each had a rule of his own, and each of those took a part off last week's price, the next week took a part of that: salt that cost a third of a pound to make fell to a
/// ten-thousandth of it within eight weeks and stood at a few hundredths for years, beside a heap that nobody could have made again for it.
pub fn if_kept(look: &Look, town: TownId, good: GoodId, ahead: Ahead, waits: f64, lies: Lies) -> f64 {
    let ahead = Ahead { usual: anew(look, town, good).filter(|_| lies.every <= 0.0).unwrap_or(ahead.usual), ..ahead };
    ahead.to_keep(look.givens, Costs { waits, wastes: wastes(look, town, good, ahead.usual) }, lies)
}

/// What a year on the shelf takes of a good, as a part of what it is `worth`: what rots, and the room. It is bought
/// again as it rots, so of milk that is many times its price. (Beside it stands the waiting, which each asks
/// for himself, and the thieves of a shop.)
pub fn wastes(look: &Look, town: TownId, good: GoodId, worth: f64) -> f64 {
    let g = &look.facts.goods[good];
    let m3 = g.under_a_roof_m3();
    let room = if m3 <= 0.0 { 0.0 } else { a_room(look, town).unwrap_or_default().a_year().0 * m3 / look.given(&ROOM_M3) };
    calendar::DAYS_IN_YEAR as f64 * g.spoils_a_day + room / worth.max(1e-9)
}
