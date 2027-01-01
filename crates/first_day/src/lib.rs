//! How a country comes about, from the empty ground to the evening before its first day (design page 15; `treaties/first-day.md`).
//!
//! An old country is a going concern when it opens. Every field is somebody's, the smith owes the ironmonger since October, and everybody knows
//! what bread costs. Nobody has lived any of it. So one usual year of that country is thought out, such that everything would be as it was if it were lived again, and on
//! one evening everybody takes his place in it.
//!
//! Knows: who is asked, in which order, and how the prices are looked for at which their answers agree.
//! Does not know: any rule by which somebody decides. Eighteen faults sat here while it guessed what a part could have been asked. Whoever
//! lays out a clerk, a field or a loan calls the function by which that is decided on every other day.
//!
//! # From beginning to end ([`begin`])
//!
//! 1. **The ground.** The region is cut, and it is found where boats can go. `towns` says where the towns of the old country stand, which land is
//!    theirs and how many people live there. That is the [`board::Opening`]: from here on everybody gets it, and it fills up.
//! 2. **The years before** (`between`). A country of 1750 has what was old by then. For a later one the years are gone through for the country as a
//!    whole: ideas, births and deaths, harvests, and who went to school.
//! 3. **What everybody has long known** goes on the board: the towns, what is known in them, the laws, what the mint pays. The silver that was
//!    to be had cheaply is gone from the land.
//! 4. **The usual year** is thought out, with its prices (next heading). A later country goes through it twice, for only then is it known how many hands
//!    the land needs, and so how many people live in towns.
//! 5. **The evening** (the heading after that).
//! 6. **What lies between the towns** (`laid`): roads, lanes and quays; in a later country also every line in the year in which it would have paid.
//!
//! # The usual year (`Eve::think_out`)
//!
//! | Who is asked | For what | By what name |
//! |---|---|---|
//! | `people` | what a household buys with so many pounds, how long it works and for how little, whom it keeps | [`board::Households`] |
//! | `fields` | what the land gives and takes at these prices, and how it lies | `fields::Country` |
//! | `state`, `building` | what halls, houses and roads take to stay as they are | `usual` in each |
//! | `trade` | what a tonne takes for a kilometre, and the rounds to the villages | `usual_carts`, `usual_rounds` |
//! | `works` | by which ways a thing can be made and how far a new one has got, where ore lies, what water turns | `works::plan` |
//! | `cost`, `matter` | what all of it costs, followed back to hours and ground | as on any day |
//!
//! Neither the year nor its prices can be known without the other. So they are looked for in turn, each turn a night of its own:
//!
//! * the prices go on the board (`put_worth`, `put_dug`, `put_made`) and everybody is asked (`asks`);
//! * the year goes some times round its ring (`usual`): what is bought has to be made, that takes hours, those who have the hours are
//!   paid for them, and buy;
//! * what is made costs what the plan itself makes it for, by the ways that are really gone in the towns where it is made (`OldYear::costs`): the work, the waiting and what goes into
//!   it, at the prices of the same turn. No other sum says what a made thing costs. Whenever there were two, shortages did not end: what was made did not grow dearer with its stuff, so everybody
//!   went on asking for it, and hemp came to 4,000 million pounds. What comes off the land fetches as much as makes its farmers grow what is wanted of it: one farmer in
//!   five is asked in each turn, by the rule by which he thinks on every other evening, and what there is too little of grows dearer and what there is too much of cheaper, never by more than a
//!   fifth at once. What the ground is let for is what it then leaves. What falls off beside something else, is dug, caught or felled is as dear as makes enough of it, and no dearer than making it on purpose;
//! * between the towns a tonne off the land is dearer where the country round about does not feed them, and by no more than the way costs;
//! * with that go what an hour of rest is worth, the year of work, and how old the people are, who marry and die by how they live.
//!
//! **It stands still** when, while every farmer was asked once, everything off the land was grown to a seventh as it was wanted, by worth, too much counting like too
//! little, and all else had moved by less than a twentieth (`STILL`, `CLOSE`). So a country in which people would have to go without bread that they could pay for is not through. That
//! takes some thirty turns. Where it does not come within `TRIED` the last one
//! is taken, and [`board::Past::off`] says how far off it was. Then the prices are held, the ring goes round until who does what agrees with them, and it is written down: a
//! [`board::TownYear`] for each town.
//!
//! # The evening, in five rounds ([`Evening::round`])
//!
//! In each what was asked for is carried out, everybody hears of it, and the board is written. No day passes.
//!
//! 1. Every part opens to the plan (`open` in each). Purses are asked for, and the streets are laid.
//! 2. Everybody puts into his purse and his store what he has. It is said whose the small shops are.
//! 3. The houses go up with their owners, and the masters say that they are in their shops.
//! 4. The shops have heard it.
//! 5. Whoever keeps hands bids for the hours that the plan gives him, whoever goes out to work asks for his ([`board::Part::engage`]), and they are brought together once
//!    (`standing`). Everybody in trade owes and is owed what is usual (`old_debts`). Then landlords and tenants are, by where everybody
//!    works ([`board::Part::house`]).
//!
//! # What is promised
//!
//! * No day has been lived and no market has met. The board is that of last night, for whoever acts tomorrow morning.
//! * The books hold what was put into them on this evening and balance, and every bargain in them has an age, so they run out on different days.
//! * Every part has opened from the plan and guessed nothing of its own. Whoever adds somebody who keeps hands gives him an `engage`.
//! * The same planet, beginning, givens and luck give the same country on every machine.
//! * What was planned can still be read afterwards ([`Eve::planned`]; `iso-run morning --plan`).
//!
//! It is **not** promised that the country stays as it was planned. Nothing here is a target: it is what the rules, prices and facts say, and wrong with
//! them. What is known to be off stands in `open/first-day.md` and `open/later-starts.md`.
//!
//! **New land** is another matter: everybody landed last summer. Nothing is looked for but who does what, at the prices of home. There are no works
//! and no pits, and what a works would have to make they have brought for a year (`Plan::brings`).
//!
//! # Where things are
//!
//! | File | Holds |
//! |---|---|
//! | `begin` | the order above, the search for the prices, and the first four rounds of the evening |
//! | `between` | what came about before a game that opens later than the calendar begins |
//! | `usual` | the ring of the year; in the folder: `making` (by which ways), `digging` (where), `living` (who lives from what), `loads` (from town to town), `harvests` (what goes bad before it is used) |
//! | `standing`, `old_debts` | who works for whom and lives where; who owes whom |
//! | `laid` | the ways that such a country has laid since |
//!
//! # Below the world
//!
//! What an evening is belongs to whoever lives the days that follow: carrying out, letting everybody hear and writing the board ([`Evening`]), and
//! remembering prices ([`Remembers`]). He lends all that he holds as an [`Eve`]. So `world` uses this crate, and not the other way round.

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
    /// One round of the evening: what lies on these trays is carried out, with what was asked for while hearing in the last one; everybody hears of it,
    /// and the board is written. `trades` are bargains that stand in the books already.
    fn round(&mut self, trays: Vec<Tray>, trades: Vec<TradeDone>, news: &mut Vec<Happening>);
    /// A round for what came about in years before. Only these trays are carried out, every part hears of it and writes its pages, and no cost is reckoned
    /// anew. Between carrying out and hearing `dates` writes on everything the day on which it was. Tells what happened.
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
