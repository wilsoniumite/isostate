//! Where in a page a figure stands. A page has three columns for every measure: one for
//! the places themselves, one for towns and one for the whole region. A column is a sheet
//! of rows and columns of its own: one long row of tracts, or a row of towns for each ware.

use crate::{At, MeasureId, Over, Sight, WHOLE};
use base::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Level { Place, Town, Whole }
pub(crate) const LEVELS: [Level; 3] = [Level::Place, Level::Town, Level::Whole];

/// One figure of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cell { pub level: Level, pub row: usize, pub col: usize }

/// How many kinds of living there are.
pub(crate) const KINDS: usize = board::LIVINGS.len();

pub(crate) fn column(measure: MeasureId, level: Level) -> usize { measure.0 as usize * LEVELS.len() + level as usize }

/// Rows and columns of a measure on a day. Ids are given once and only ever grow, so an
/// earlier page has at most as many. Pairs of towns are kept otherwise.
pub(crate) fn size(over: Over, level: Level, s: &Sight) -> (usize, usize) {
    let towns = s.board.towns.len();
    match level {
        Level::Place => match over {
            Over::Region => (1, 1),
            Over::Towns => (1, towns),
            Over::Tracts => (1, s.land.tracts.len()),
            Over::Links => (1, s.ways.links.len()),
            Over::Works => (1, s.board.works.len()),
            Over::Groups => (1, s.board.groups.len()),
            Over::Banks => (1, s.board.banks.len()),
            Over::Beds => (1, s.land.beds.len().max(s.board.lodes.len())),
            Over::Wares => (1, s.facts.wares.len()),
            Over::TownWares => (s.facts.wares.len(), towns),
            Over::TownIdeas => (s.facts.ideas.len(), towns),
            Over::Livings => (KINDS, towns),
            Over::GroupWants => (s.facts.wants.len(), s.board.groups.len()),
            Over::Pairs => (0, 0),
        },
        Level::Town => match over {
            Over::Tracts | Over::Works | Over::Groups | Over::Banks => (1, towns),
            _ => (0, 0),
        },
        Level::Whole => match over {
            Over::Towns | Over::Tracts | Over::Links | Over::Works | Over::Groups | Over::Banks | Over::Beds => (1, 1),
            Over::TownWares => (1, s.facts.wares.len()),
            Over::TownIdeas => (1, s.facts.ideas.len()),
            Over::Livings => (1, KINDS),
            Over::Region | Over::Wares | Over::GroupWants | Over::Pairs => (0, 0),
        },
    }
}

/// How a column is cut into tiles: rows and columns of one. A tile is what has to be
/// unpacked for a single figure, and it holds about four thousand.
pub(crate) fn tile(over: Over, level: Level) -> (usize, usize) {
    match (level, over) {
        (Level::Place, Over::TownWares | Over::TownIdeas | Over::Livings | Over::GroupWants) => (16, 256),
        _ => (1, 4096),
    }
}

/// Where the figure of a place stands. None if the measure has no such figure, and for
/// pairs of towns.
pub(crate) fn find(over: Over, at: At) -> Option<Cell> {
    let list = |level, i: usize| Some(Cell { level, row: 0, col: i });
    match (over, at) {
        (Over::Region, At::Region) => list(Level::Place, 0),
        (Over::Towns, At::Town(t)) => list(Level::Place, t.index()),
        (Over::Tracts, At::Tract(t)) => list(Level::Place, t.index()),
        (Over::Links, At::Link(l)) => list(Level::Place, l.index()),
        (Over::Works, At::Works(w)) => list(Level::Place, w.index()),
        (Over::Groups, At::Group(g)) => list(Level::Place, g.index()),
        (Over::Banks, At::Bank(b)) => list(Level::Place, b.index()),
        (Over::Beds, At::Bed(b)) => list(Level::Place, b.index()),
        (Over::Wares, At::Ware(w)) => list(Level::Place, w.index()),
        (Over::TownWares, At::TownWare(t, w)) => Some(Cell { level: Level::Place, row: w.index(), col: t.index() }),
        (Over::TownWares, At::Ware(w)) => list(Level::Whole, w.index()),
        (Over::TownIdeas, At::TownIdea(t, i)) => Some(Cell { level: Level::Place, row: i.index(), col: t.index() }),
        (Over::TownIdeas, At::Idea(i)) => list(Level::Whole, i.index()),
        (Over::Livings, At::Living(WHOLE, k)) => list(Level::Whole, k as usize),
        (Over::Livings, At::Living(t, k)) => Some(Cell { level: Level::Place, row: k as usize, col: t.index() }),
        (Over::GroupWants, At::GroupWant(g, w)) => Some(Cell { level: Level::Place, row: w.index(), col: g.index() }),
        (Over::Tracts | Over::Works | Over::Groups | Over::Banks, At::Town(t)) => list(Level::Town, t.index()),
        (Over::Towns | Over::Tracts | Over::Links | Over::Works | Over::Groups | Over::Banks | Over::Beds, At::Region) => list(Level::Whole, 0),
        _ => None,
    }
}

/// The place whose figure stands there.
pub(crate) fn name(over: Over, cell: Cell) -> At {
    let (row, col) = (cell.row, cell.col);
    match (cell.level, over) {
        (Level::Town, _) => At::Town(TownId::new(col)),
        (Level::Whole, Over::TownWares) => At::Ware(WareId::new(col)),
        (Level::Whole, Over::TownIdeas) => At::Idea(IdeaId::new(col)),
        (Level::Whole, Over::Livings) => At::Living(WHOLE, col as u8),
        (Level::Whole, _) | (Level::Place, Over::Region | Over::Pairs) => At::Region,
        (Level::Place, Over::Towns) => At::Town(TownId::new(col)),
        (Level::Place, Over::Tracts) => At::Tract(TractId::new(col)),
        (Level::Place, Over::Links) => At::Link(LinkId::new(col)),
        (Level::Place, Over::Works) => At::Works(WorksId::new(col)),
        (Level::Place, Over::Groups) => At::Group(GroupId::new(col)),
        (Level::Place, Over::Banks) => At::Bank(BankId::new(col)),
        (Level::Place, Over::Beds) => At::Bed(BedId::new(col)),
        (Level::Place, Over::Wares) => At::Ware(WareId::new(col)),
        (Level::Place, Over::TownWares) => At::TownWare(TownId::new(col), WareId::new(row)),
        (Level::Place, Over::TownIdeas) => At::TownIdea(TownId::new(col), IdeaId::new(row)),
        (Level::Place, Over::Livings) => At::Living(TownId::new(col), row as u8),
        (Level::Place, Over::GroupWants) => At::GroupWant(GroupId::new(col), WantId::new(row)),
    }
}

/// The measure that has a figure for a place for as long as the place is there, and at
/// which place to ask it. Where another measure says nothing, this tells a town that makes
/// no nails from a town that is not there yet. None where a place is there always.
pub(crate) fn there(at: At) -> Option<(&'static str, At)> {
    match at {
        At::Town(t) | At::TownWare(t, _) | At::TownIdea(t, _) | At::Living(t, _) if t != WHOLE => Some(("people", At::Town(t))),
        At::Between(from, _, _) => Some(("people", At::Town(from))),
        At::Tract(t) => Some(("area", At::Tract(t))),
        At::Link(l) => Some(("way_km", At::Link(l))),
        At::Works(w) => Some(("hands", At::Works(w))),
        At::Group(g) | At::GroupWant(g, _) => Some(("group_people", At::Group(g))),
        At::Bank(b) => Some(("lent", At::Bank(b))),
        _ => None,
    }
}
