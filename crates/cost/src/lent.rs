//! What one can go with who has nothing to go with (design page 8).
//!
//! A neighbour lends what a family can go with alone. Everywhere else somebody has to have an engine, a ship or a lorry, and where nobody has one nothing goes. Carriers ask here
//! whether their loads go at all, and whoever opens a railway whether he has to see to the first engine himself.

use crate::given::FAMILY_HOURS;
use base::*;
use board::Look;
use facts::Carrier;

/// Would a neighbour lend such a vehicle to somebody whose own is broken, or who has none? He has one himself where a family can go with it alone: it burns nothing that has to be bought for it, and
/// takes fewer hands than two people have hours in a day. That is a pack horse and a cart, and no barge, ship, engine or lorry.
///
/// Until 1 January 2027 it was whatever had cost no more for years than a labourer earns in a year. A barge costs two such years, and wages may run ahead of prices: in countries of 1870 in which
/// they do a neighbour lent a locomotive within nine months, in nine towns of ten, and trains went without one as before.
pub fn lent(look: &Look, c: &Carrier) -> bool { c.burns.iter().all(|(g, _)| look.facts.goods[*g].burns.is_none()) && c.crew.iter().map(|t| t.1).sum::<f64>() * c.hours_a_day < look.given(&FAMILY_HOURS) }

/// Can loads go on a kind of way with what any family has or can borrow, or on somebody's back?
pub fn by_anybody(look: &Look, town: TownId, kind: WayKindId) -> bool {
    let knows = |i: &IdeaId| town.index() < look.board.known.rows() && look.board.knows(town, *i);
    look.facts.way_kinds[kind].carriers.iter().any(|c| c.carries_t > 0.0 && c.knows.iter().all(knows) && (c.vehicle.is_none() || lent(look, c)))
}
