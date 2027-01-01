//! What things and hands cost in a town, as somebody who builds there sees them; and a few
//! looks at the board that every page of this part needs.

use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{Look, WareLine};
use books::Books;
use facts::{Task, Ware};

pub fn line<'a>(look: &Look<'a>, town: TownId, ware: WareId) -> Option<&'a WareLine> {
    let wares = &look.board.wares;
    (town.index() < wares.rows() && ware.index() < wares.columns()).then(|| &wares[(town, ware)])
}

/// Pounds for one measure of a good, bought here or brought here. None where it cannot be
/// had at any price.
///
/// Whoever builds is at it for a year and buys by the load. So a bill is made at what a thing has
/// gone for in the last month, every market weighed by what was sold on it, and not at the last mark: that
/// may be what somebody gave this morning for the last eight grams of lime, with his hands standing by. The
/// mean of three years stands in only where nothing was sold: a bill made by it is years behind.
pub fn good(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let seen = line(look, town, look.facts.ware(Ware::Good(good))).and_then(|w| w.going.or(w.slow).or(w.price));
    seen.map(|p| p.to_f64()).or_else(|| cost::to_have(look, town, good))
}

/// What a ware has cost for as long as people remember. By it the parts of a work are weighed against one another: a beam holds up as much of a roof in a year in which
/// timber is forty times as dear.
pub fn as_ever(look: &Look, town: TownId, ware: WareId) -> Option<f64> { line(look, town, ware).and_then(|w| w.long.or(w.slow)).map(|p| p.to_f64()).filter(|p| *p > 0.0) }

/// Pounds for an hour of a trade. Everybody asks `cost`, so one question has one answer.
pub fn wage(look: &Look, town: TownId, trade: TradeId) -> f64 { cost::wage(look, town, trade) }

/// And what it costs whoever builds, with what he has in his hands.
pub fn hour(look: &Look, town: TownId, trade: TradeId) -> f64 { wage(look, town, trade) + cost::kit(look, town, &[(trade, 1.0)]) }

/// The trade of whoever has learnt nothing, and what an hour of it costs.
pub fn common(look: &Look, town: TownId) -> Option<(TradeId, f64)> {
    let trade = look.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map(|t| t.0)?;
    Some((trade, wage(look, town, trade)))
}

pub fn knows(look: &Look, town: TownId, ideas: &[IdeaId]) -> bool {
    ideas.is_empty() || (town.index() < look.board.known.rows() && ideas.iter().all(|i| look.board.knows(town, *i)))
}

/// A setting that laws or ideas have made, or what it is where nobody has said anything.
pub fn setting(look: &Look, town: TownId, what: &str, otherwise: f64) -> f64 {
    look.board.effects.to(Some(town), what, None).unwrap_or(otherwise)
}

/// Working days in a week, as the books pay them.
pub const WEEK_DAYS: f64 = books::WORKING_DAYS as f64;

/// What whoever builds may spend out of his purse. In the chest of the government lies more than it has for roads: the pay of its
/// own clerks, and what it has borrowed for the towns.
pub fn may_spend(look: &Look, who: Party, purse: PurseId) -> Coin {
    let has = look.books.can_pay(purse);
    if who == Party::State { has.min(look.board.treasury.free) } else { has }
}

/// From which purse somebody pays in a town: the one they keep there, else their fullest.
pub fn purse_of(books: &Books, who: Party, town: TownId) -> Option<PurseId> {
    if who == Party::Nobody { return None; }
    books
        .purses_of(who)
        .into_iter()
        .filter(|p| !books.purse(*p).closed)
        .max_by_key(|p| (books.purse(*p).home == town, books.can_pay(*p), std::cmp::Reverse(*p)))
}

/// Is this town still there?
pub fn stands(look: &Look, town: TownId) -> bool {
    look.board.towns.get(town).is_some_and(|t| t.gone.is_none())
}

/// Which of a long list has its look today: one in 365, drawn afresh in every round, and
/// without going through the others. For what is only looked after and decides nothing.
pub fn visited(look: &Look, why: &str, len: usize) -> impl Iterator<Item = usize> + use<> {
    let every = DAYS_IN_YEAR;
    let round = look.day.0.div_euclid(every);
    let shift = look.chance.why(why).nth(round as i64).below(every as u64) as i32;
    let first = (look.day.0.rem_euclid(every) + shift) % every;
    (first as usize..len.max(first as usize)).step_by(every as usize)
}

