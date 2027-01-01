//! What one can go with who has nothing to go with (design page 8).
//!
//! A neighbour lends what a family can own. Everywhere else somebody has to have an engine, a ship or a lorry, and where nobody has one nothing goes. Carriers ask here
//! whether their loads go at all, and whoever opens a railway whether he has to see to the first engine himself.

use crate::{to_have, town, wage, year_hours};
use base::*;
use board::Look;
use facts::{Task, Ware};

/// Would a neighbour lend such a vehicle to somebody whose own is broken, or who has none? He can lend something that costs no more than hands like his earn in a year, by
/// what it has cost for years, told in the money of today like the wage: by the mere mean of three years every barge would be lent where money has lost half its worth. That is a cart, a pack horse, and one day a motor car; no engine, no steamer, no ship and no lorry.
pub fn lent(look: &Look, town: TownId, vehicle: GoodId) -> bool {
    let costs = town::line(look, town, look.facts.ware(Ware::Good(vehicle))).and_then(|l| l.long.or(l.slow)).map(Price::to_f64).or_else(|| to_have(look, town, vehicle));
    let hand = look.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map(|t| t.0);
    hand.is_some_and(|hand| costs.is_some_and(|c| c <= wage(look, town, hand) * year_hours(look, town).0))
}

/// Can loads go on a kind of way with what any family has or can borrow, or on somebody's back?
pub fn by_anybody(look: &Look, town: TownId, kind: WayKindId) -> bool {
    let knows = |i: &IdeaId| town.index() < look.board.known.rows() && look.board.knows(town, *i);
    look.facts.way_kinds[kind].carriers.iter().any(|c| c.carries_t > 0.0 && c.knows.iter().all(knows) && c.vehicle.is_none_or(|v| lent(look, town, v)))
}
