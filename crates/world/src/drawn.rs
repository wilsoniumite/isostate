//! What a way that the player draws would be, for the screens: worked out from the board as it was
//! last shown, on a thread of their own, while the world lives on. The edit is worked out in the
//! same way on the day it is made.

use base::*;
use board::{Board, Look};
use books::Books;
use building::Sketch;
use facts::Catalogue;
use land::Land;
use ways::Ways;

/// A region as it was shown, with what its game has given.
pub struct Seen<'a> {
    pub day: Day,
    pub facts: &'a Catalogue,
    pub givens: &'a Givens,
    pub board: &'a Board,
    pub land: &'a Land,
    pub ways: &'a Ways,
    pub seed: u64,
}

/// The way of a kind through these spots, from the first to the last. None where none can go.
pub fn sketch(seen: &Seen, kind: WayKindId, points: &[Spot]) -> Option<Sketch> {
    // Whose purses are how full is no business of the screens, and no line hangs on it.
    let books = Books::default();
    let look = Look { day: seen.day, facts: seen.facts, givens: seen.givens, board: seen.board, books: &books, land: seen.land, ways: seen.ways, chance: Chance::new(seen.seed) };
    if let Some(today) = as_today(&look, kind, points) { return Some(today); }
    let board = all_known(&look);
    building::sketch(&Look { board: &board, ..look }, kind, points, true)
}

/// As anybody could lay it today. None where nobody knows how, or where it would need a bridge or a
/// ferry that is not to be had.
fn as_today(look: &Look, kind: WayKindId, points: &[Spot]) -> Option<Sketch> {
    if is_ahead(look, kind, *points.first()?) { return None; }
    building::sketch(look, kind, points, false)
}

/// The board by which the player's hand lays a way that nobody could lay today. None where today's
/// will do.
pub(crate) fn board_for(look: &Look, kind: WayKindId, points: &[Spot]) -> Option<Board> { as_today(look, kind, points).is_none().then(|| all_known(look)) }

/// Is there anything about such a way that nobody knows yet in the town nearest to a spot, or that
/// cannot be had there?
fn is_ahead(look: &Look, kind: WayKindId, at: Spot) -> bool {
    let Some(town) = look.board.towns_alive().map(|(id, t)| (t.middle.far(at), id)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1) else { return false };
    let Some(k) = look.facts.way_kinds.get(kind) else { return false };
    let knows = |ideas: &[IdeaId]| ideas.iter().all(|i| look.board.knows(town, *i));
    !knows(&k.knows) || k.metre.iter().any(|(b, _)| look.facts.builds.get(*b).is_none_or(|b| !knows(&b.knows)) || cost::build(look, town, *b, 1.0).is_none())
}

/// The board as it would be if everybody knew everything: what nobody makes or sells yet costs its
/// hours, with all that history ever knew, at the wage of today.
fn all_known(look: &Look) -> Board {
    let mut board = look.board.clone();
    let terms = matter::Terms { learning: look.given(&cost::LEARNING), patience: look.given(&cost::WAITING), year_hours: cost::usual_day(look.givens, look.board) * cost::WORK_DAYS, ..Default::default() };
    let hours = matter::costs_in_hours(look.facts, &|_| true, &terms);
    let towns: Vec<TownId> = look.board.towns_alive().map(|t| t.0).collect();
    for town in towns {
        if town.index() >= board.known.rows() || town.index() >= board.costs.rows() { continue; }
        for idea in look.facts.ideas.ids() {
            let k = &mut board.known[(town, idea)];
            if k.skill <= 0.0 { k.skill = 1.0; }
        }
        let wage = look.given(&cost::FIRST_WAGE);
        for (good, h) in hours.iter() {
            let line = &mut board.costs[(town, good)];
            if let (None, Some(h)) = (line.cost, h) { (line.cost, line.hours) = (Some(Price::from_f64(h * wage).max(Price(1))), *h as f32); }
        }
    }
    board
}
