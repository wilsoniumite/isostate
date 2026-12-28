//! How a country comes about on the evening before its first day (design page 15).
//!
//! Knows: how the plan of a usual year is thought out, what came about before it, and the rounds of the one evening on which an old
//! country opens. Every rule by which somebody decides belongs to the part that lives by it afterwards, and is asked there.
//! Does not know: what an evening is. Carrying out, letting everybody hear and writing the board belong to whoever lives the days that follow
//! ([`Evening`]), and so does the memory of prices ([`Remembers`]).

#[macro_use(look)]
extern crate board;

mod begin;
mod between;
mod given;
mod laid;
mod old_debts;
mod standing;
mod usual;

pub use begin::begin;
pub use given::GIVENS;

use base::*;
use board::{Board, Happening, Opening, Past, TownYear, TradeDone, Tray, WareLine};
use books::Books;
use facts::Catalogue;
use land::Land;
use std::sync::Arc;
use ways::Ways;

/// Somebody waiting while a region is made ready.
pub trait Waiting: Sync {
    fn stage(&self, said: Said, share: f32);
    fn stop(&self) -> bool { false }
}

/// Whoever waited wants it no more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LetGo;

/// A country that is cut and drawn, before anything stands in it.
pub struct Drawn { pub seed: u64, pub day: Day, pub board: Board, pub facts: Arc<Catalogue>, pub givens: Givens, pub land: Land, pub ways: Ways }

/// The eve of a first day: what a world holds, lent out piece by piece to whoever lays out the country.
pub struct Eve<'w> {
    pub seed: u64,
    /// The day before the first.
    pub day: Day,
    pub facts: Arc<Catalogue>,
    pub givens: &'w Givens,
    pub land: &'w mut Land,
    pub ways: &'w mut Ways,
    pub books: &'w mut Books,
    pub board: &'w mut Board,
    pub figures: &'w mut dyn Remembers,
    pub trade: &'w mut trade::Trade,
    pub building: &'w mut building::Building,
    /// Asked for while hearing, to be carried out in the next round.
    pub carried: &'w mut Vec<Tray>,
    /// What happened before the first day, until somebody takes it down.
    pub before: &'w mut Vec<Happening>,
    /// What the first day was planned by, and what had come about before it, for whoever asks later what became of it.
    pub planned: &'w mut Vec<TownYear>,
    pub past: &'w mut Past,
}

/// Whoever lives the days that follow. The first day asks him for an evening, round by round, and never for a day.
pub trait Evening: Sized {
    fn of(drawn: Drawn) -> Self;
    fn eve(&mut self) -> Eve<'_>;
    /// Every part opens to the plan. A tray from each.
    fn open(&mut self, opening: &Opening) -> Vec<Tray>;
    /// Whom everybody has in his pay by the plan, and who goes out to work ([`board::Part::engage`]).
    fn engage(&mut self, opening: &Opening) -> Vec<Tray>;
    /// Whose rooms are whose, when it is known who works for whom ([`board::Part::house`]).
    fn house(&mut self, opening: &Opening) -> Vec<Tray>;
    /// One round of the evening: what lies on these trays and what was asked for while hearing in the last one is carried out, everybody hears of it, and the board is
    /// written. `trades` are bargains that stand in the books already.
    fn round(&mut self, trays: Vec<Tray>, trades: Vec<TradeDone>, news: &mut Vec<Happening>);
    /// The same with nobody listening but the parts, for what came about in years before: only these trays, and `dates` is asked between carrying out and
    /// hearing, to write on everything the day on which it was. Tells what happened.
    fn quiet_round(&mut self, trays: Vec<Tray>, dates: &mut dyn FnMut(&mut Eve)) -> Vec<Happening>;
}

/// What a usual week at one stall looks like.
#[derive(Clone, Copy, Debug)]
pub struct Week { pub price: Option<Price>, pub sold: Amount, pub unmet: Amount, pub short: Amount, pub offered: Amount }

/// What is remembered of a ware in a town beside its line on the board. An old country remembers before its first market has met.
pub trait Remembers: Send + Sync {
    /// The price that everybody goes by before there was any market.
    fn guess(&mut self, town: TownId, ware: WareId, price: Price);
    /// Nobody goes by any price for it after all: it is not to be had here.
    fn forget(&mut self, town: TownId, ware: WareId);
    /// Every week has been like this one, for as long as people remember: so many years.
    fn stands(&mut self, line: &mut WareLine, town: TownId, ware: WareId, week: &Week, day: Day, remember: f64);
    /// The same for a good: what is sold of it in a usual week, and made, used, brought and sent away.
    #[allow(clippy::too_many_arguments)]
    fn stands_good(&mut self, line: &mut WareLine, town: TownId, ware: WareId, sold: f64, moved: [f64; 4], day: Day, remember: f64);
}
