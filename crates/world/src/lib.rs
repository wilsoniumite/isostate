//! One region, living day by day.
//!
//! Knows: the order of a day, and nothing about economics. It holds the three books (coin
//! and goods, ground, ways), the board, and one of each part.
//! Promises: the same planet, beginning and edits give the same days on every machine.
//! At the end of every month the books balance, or the world stops and says where.
//!
//! # A day
//!
//! 1. **Morning.** Promises fall due and are paid in the order of their rank. Goods
//!    spoil. The player's edits for today are made.
//! 2. **Everybody acts,** all parts at once, each on last night's board.
//! 3. **It is carried out.** Acts on coin and goods, on the ground and on the ways, in an
//!    order shuffled afresh each day; then today's markets, all towns at once.
//! 4. **Everybody hears** what came of it, and what others called.
//! 5. **Night.** Each part posts its pages. Costs are reckoned for the towns whose day it
//!    is. On the last day of a month the books are checked.
//!
//! # Where things are
//!
//! | File | Holds |
//! |---|---|
//! | `eve` | the evening before the first day, which `first_day` lays out, and the years that may be lived after it unseen |
//! | `day` | the order above, and nothing else |
//! | `parts` | doing something with all nine |
//! | `edits` | what a player changes that belongs to no part |
//! | `acts` | carrying out the trays through the three books |
//! | `market_day`, `joined` | the markets of all towns; towns that hang on one wire or pipe |
//! | `wares`, `paid` | the two pages of the board that the world writes itself |
//! | `ear` | listening to a few, for `iso-run follow` |
//! | `over`, `purses` | what becomes of all that somebody leaves who is no more; whose the coin is |
//! | `counts` | how many rows the books have for each who is there, and who lives in the streets of the towns, for whoever watches a long game |
//! | `check`, `cards`, `kept` | the month's check; cards joined; keeping and fetching |
//! | `leavings` | scrap and rags: what is left of whatever wears out |
//! | `weighed` | matter stays: what everything is made of, where it goes, and the heaps |
//! | `fair` | a market without end beside the parts, for trials of one of them |
//! | `almanac` | years of weather and harvests over a region where nobody lives |
//! | `differ`, `hands` | which part of two worlds is not the same; so many threads. For checks |
//!
//! # What comes when
//!
//! | Said | Heard |
//! |---|---|
//! | A call put on the tray while acting or hearing | the next evening |
//! | A call made because of an edit | the same evening |
//! | The world's own calls (`Opened`, `Split`), and the answers to acts | the same evening |
//! | An act put on the tray while hearing | carried out the next day, before that day's markets |
//!
//! # Why two runs agree
//!
//! Work is split among threads in five places: the parts, the three books, the towns'
//! markets, the ware lines and the costs. In each of them a thread writes only what is its
//! own, and what comes back is joined in the order of the parts or the towns. Whatever is
//! kept from one day to the next only to be quick (`Bench`) follows from the rest and is
//! made again after reading.

#[macro_use(look)]
extern crate board;

mod acts;
pub mod almanac;
mod cards;
mod check;
mod counts;
mod day;
mod differ;
mod drawn;
mod ear;
mod edits;
mod eve;
mod fair;
mod given;
mod hands;
mod joined;
mod kept;
mod laid_out;
mod leavings;
mod market_day;
mod names;
mod orders;
mod paid;
mod parts;
pub mod over;
pub mod purses;
mod wares;
pub mod weighed;

/// For whoever reads the promises of a world from outside.
pub use people::{AtBench, ForHands, Spare};
/// Who passes from one way of living to another, for `iso-run livings`.
pub mod livings { pub use people::{TradeSeen, living, watch, watched, whys}; }
pub use books;
pub use building::{EndOfIt, Layer, Sketch, Thought};
pub use drawn::{Seen, sketch};
pub use check::Pledged;
pub use counts::{Counts, Dwelling, Rows};
pub use differ::Apart;
pub use ear::{AtStalls, Coins, Ear, Heard, Lent, Ran, Stall, kind};
pub use given::GIVENS;
pub use fair::{Carts, Fair};
pub use first_day::Waiting;
pub use hands::Hands;
pub use kept::{FORM, Ground};
pub use laid_out::Takes;
pub use names::Named;
pub use towns::{Laidout, Premises, RoomsPay, Sample, SampleYard, Stands, Tally, TownTally, people_in, sample};
pub use trade::{Between, Houses, Kind as PriceKind, Says, Shop, Yard};
pub use works::unmade;
pub use works;
pub use works::{Usual, of_an_age};
/// The rule by which a new way is taken up, for whoever tries it alone (`iso-run taking`).
pub mod taking {
    pub use cost::{Gain, draws, pace_with, takes_to_it};
}

use base::*;
use board::{Beginning, Board, Card, Edit, Happening, Thing};
use books::{Books, Fault};
use facts::Catalogue;
use land::Land;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use ways::Ways;

pub struct World {
    pub(crate) seed: u64,
    /// The day that was lived last.
    pub(crate) day: Day,
    pub(crate) facts: Arc<Catalogue>,
    pub(crate) givens: Givens,
    pub(crate) land: Land,
    pub(crate) ways: Ways,
    pub(crate) books: Books,
    pub(crate) board: Board,
    pub(crate) parts: Parts,
    /// Called yesterday, to be heard today.
    pub(crate) calls: Vec<board::Call>,
    /// Asked for while hearing, to be carried out tomorrow.
    pub(crate) carried: Vec<board::Tray>,

    /// The land as it was cut and the facts as they were on the first day.
    pub(crate) ground: Arc<Ground>,
    /// What a player has changed in the facts since, in order.
    pub(crate) changed: Vec<edits::Changed>,
    /// What is remembered of every ware in every town beside its line on the board.
    pub(crate) figures: wares::Figures,
    /// Who paid whom and why, in the last month.
    pub(crate) coin: paid::Passed,
    /// Where scrap and rags lie that nobody deals in.
    pub(crate) heaps: leavings::Heaps,
    /// Where all matter is ([`weighed`]).
    pub(crate) ledger: weighed::Ledger,
    /// What happened before the first day, until somebody takes it down.
    pub(crate) before: Vec<Happening>,
    pub(crate) bench: day::Bench,
}

/// One of each. Taking one out is putting an empty one in its place.
#[derive(Default)]
pub struct Parts {
    pub people: people::People,
    pub works: works::Works,
    pub fields: fields::Fields,
    pub trade: trade::Trade,
    pub building: building::Building,
    pub towns: towns::Towns,
    pub banks: banks::Banks,
    pub state: state::State,
    pub knowing: knowing::Knowing,
}

/// What a day leaves behind for the record.
#[derive(Clone, Debug, Default)]
pub struct DayPaper {
    pub day: Day,
    /// The first paper after [`World::begin`] also brings what was worth telling of the
    /// years before, each with its own day, so that a works of 1741 has a story too.
    pub happenings: Vec<Happening>,
    /// Set on the last day of a month.
    pub month_end: bool,
}

/// The books do not balance. The day is the last one that was tried.
///
/// Also what comes of [`World::begin`] when whoever waited let go of it: then there is no
/// fault, and the one word in `others` is [`Stopped::LET_GO`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stopped { pub day: Day, pub faults: Vec<Fault>, pub others: Vec<String> }

impl Stopped {
    pub const LET_GO: &'static str = "world.begin.let_go";
    pub fn was_let_go(&self) -> bool { self.others.first().is_some_and(|o| o == Self::LET_GO) }
}

impl World {
    /// Cuts the land, draws the old country, opens every part, and lets the years before
    /// the first day go by. Afterwards [`World::today`] is the day before the first.
    pub fn begin(planet: &planet::Planet, region: &planet::Region, facts: Arc<Catalogue>, beginning: &Beginning, givens: Givens, waiting: &dyn Waiting) -> Result<World, Stopped> {
        rayon::scope(|_| eve::begin(planet, region, facts, beginning, givens, waiting))
    }

    /// One day, the one after [`World::today`]. `edits` are those that take effect on it.
    ///
    /// All of it on one of the threads that do the sums. From outside, each of the hundred or so
    /// steps of a day that are split would be handed in and waited for, and the one who waits
    /// falls asleep each time.
    pub fn day(&mut self, edits: &[Edit]) -> Result<DayPaper, Stopped> { rayon::scope(|_| self.live(edits)) }

    /// Puts something on tomorrow's trays that belongs to none of the parts, looking at the
    /// world as it stands tonight. For trials: whoever wants to see one part at work while
    /// others are not well yet can stand in for what they lack. A game never does this.
    pub(crate) fn beside(&mut self, what: &mut dyn FnMut(&board::Look, &mut board::Tray)) {
        let mut tray = board::Tray::new();
        let mut look = look!(self);
        look.day = self.day + 1;
        what(&look, &mut tray);
        self.carried.push(tray);
    }

    /// The day that was lived last. The board, the land and the books are as it left them.
    pub fn today(&self) -> Day { self.day }
    pub fn board(&self) -> &Board { &self.board }
    pub fn land(&self) -> &Land { &self.land }
    pub fn ways(&self) -> &Ways { &self.ways }
    pub fn books(&self) -> &Books { &self.books }
    pub fn facts(&self) -> &Arc<Catalogue> { &self.facts }
    pub fn givens(&self) -> &Givens { &self.givens }
    /// The number that all its luck comes from.
    pub fn seed(&self) -> u64 { self.seed }
    /// The market in which a piece of land sells from today.
    pub fn sells_in(&self, tract: TractId) -> Option<TownId> { self.parts.towns.sells_in(tract) }
    /// How its markets lie, for whoever tries the world without a picture.
    pub fn tally(&self) -> Tally { self.parts.towns.tally(&look!(self)) }
    /// Where a good is dearer in one town than bringing it from the next would make it, and what the merchants say.
    pub fn gaps(&self, least: f64) -> Vec<trade::Between> { self.parts.trade.gaps(&look!(self), least) }
    /// What the carriers of each town do on each kind of way, and what they lack.
    pub fn yards(&self) -> Vec<Yard> { self.parts.trade.yards(&look!(self)) }
    pub fn houses(&self) -> Houses { self.parts.trade.houses(&look!(self)) }
    /// Every merchant house that stands, and what it lives on.
    pub fn shops(&self) -> Vec<Shop> { self.parts.trade.shops(&look!(self)) }
    pub fn heard_of_loads(&self, home: TownId, to: TownId, good: GoodId) -> [f64; 2] { self.parts.trade.heard_of(&look!(self), home, to, good) }
    pub fn gap_between(&self, good: GoodId, from: TownId, to: TownId) -> Option<trade::Between> { self.parts.trade.gap_between(&look!(self), good, from, to) }
    /// Pounds for an hour of a kind of work in a town, done as it is cheapest there and as the law
    /// allows, and how much of that hour is still done by hands.
    pub fn an_hour(&self, town: TownId, trade: TradeId, task: facts::Task) -> (f64, f64) {
        let hour = cost::hour(&look!(self), town, trade, task, self.givens.get(&cost::WAITING));
        (hour.cost, hour.hands)
    }
    /// What a kilowatt hour costs in a town by everything that turns a wheel there, and what an hour of a trade costs and who says so.
    pub fn turners(&self, town: TownId) -> Vec<cost::Turner> { cost::turners(&look!(self), town) }
    pub fn paid_from(&self, town: TownId, trade: TradeId) -> (f64, &'static str) { cost::paid_from(&look!(self), town, trade) }
    /// What works have to turn their wheels with, and what they would rather have.
    pub fn engines(&self) -> Vec<works::unmade::Drives> { self.parts.works.engines(&look!(self)) }
    /// A run of a way of making in a town, for somebody who has nothing yet and no river.
    pub fn a_run(&self, town: TownId, recipe: RecipeId) -> Option<cost::RunCost> {
        cost::run(&look!(self), &cost::RunAsk { recipe, town, runs_a_year: 0.0, size: 1.0, skill: Some(1.0), but: &[], patience: self.givens.get(&cost::WAITING), river_kw: 0.0, ground: None, only_run: false, has: &[], lacks: &[] })
    }
    /// Does the law of the day let anybody in a town make things this way?
    pub fn lets(&self, town: TownId, recipe: RecipeId) -> bool { cost::may_spare(&look!(self), town, &self.facts.recipes[recipe].spares) }
    /// What somebody in a town would come to who thought of being the first to make a good there.
    /// How every bench stands tonight and what hours each group has for its own, and the work that hands could take up besides.
    pub fn benches(&self) -> (Vec<AtBench>, Vec<Spare>) { self.parts.people.benches(&look!(self)) }
    pub fn for_hands(&self) -> Vec<ForHands> { self.parts.people.for_hands(&look!(self)) }
    /// What is written of a works and does not agree with something else that is ([`works::Apart`]).
    pub fn works_apart(&self) -> Vec<works::Apart> { self.parts.works.apart(&look!(self), self.parts.towns.walls_offered()) }
    /// How works stand and what they ended of, for `iso-run run --works`.
    pub fn how_works_stand(&self) -> Vec<String> { self.parts.works.how_they_stand(&look!(self)) }
    /// What would pay in a town if it were made in earnest, for `iso-run ventures --gaps`.
    pub fn gaps_in_earnest(&self, town: TownId) -> Vec<String> { self.parts.works.gaps(&look!(self), town) }
    /// Every works that ever was, beside the sum of whoever founded it, for `iso-run ventures`.
    pub fn ventures(&self) -> Vec<works::Venture> { self.parts.works.ventures(&look!(self)) }
    /// Where the next tonne of an ore brings more than it costs, because somebody always buys what is made of it; and where people have dug and left.
    pub fn bonanzas(&self) -> Vec<works::Bonanza> { let look = look!(self); self.parts.works.bonanzas(&look, &trade::usual_carts(&look)) }
    pub fn left_places(&self) -> Vec<(TownId, BedId, Spot, works::Working)> { self.parts.works.left_places() }
    pub fn first(&self, town: TownId, good: GoodId) -> Vec<String> { self.parts.works.first(&look!(self), town, good) }
    /// Every way by which a good could be made for sale in a town and what stops it, and how it stands with the benches there.
    pub fn ways_to(&self, town: TownId, good: GoodId) -> Vec<works::unmade::Way> { self.parts.works.ways_to(&look!(self), town, good) }
    /// What waits for what tonight, in the works and on the sites.
    /// Whether groups of households that are cut in two and joined again have what they had ([`people::People::cut_and_joined`]).
    pub fn groups_cut_and_joined(&self) -> Result<[usize; 2], Vec<String>> { self.parts.people.cut_and_joined(&look!(self)) }
    pub fn plants(&self) -> Vec<works::unmade::Plant> { self.parts.works.plants(&look!(self)) }
    pub fn yards_wait(&self) -> Vec<(TownId, Option<PurseId>, f64, f64, Option<GoodId>)> { self.parts.building.yards_wait(&look!(self)) }
    /// Of all that wanted mending in a town in a year, what was done, and what was not for want of goods, of hands and of coin.
    pub fn yards_done(&self) -> Vec<(TownId, [f64; 4])> { self.parts.building.yards_done() }
    pub fn sites_wait(&self) -> Vec<(ProjectId, TownId, Option<GoodId>, f64, bool, bool)> { self.parts.building.waiting(&look!(self)) }
    /// What a room lets for beside what one costs to build, town by town ([`towns::RoomsPay`]).
    pub fn rooms_pay(&self) -> Vec<(TownId, towns::RoomsPay)> { self.parts.towns.rooms_pay(&look!(self)) }
    pub fn on_the_way(&self, town: TownId, good: GoodId) -> Vec<(Day, Option<ProjectId>)> { self.parts.works.on_the_way(&look!(self), town, good) }
    pub fn at_home(&self, town: TownId, good: GoodId) -> Option<(String, String)> { self.parts.people.at_home(&look!(self), town, good) }
    /// How every trade looks to whoever chooses one in a town.
    pub fn trades_seen(&self, town: TownId) -> Vec<people::TradeSeen> { self.parts.people.trades_seen(&look!(self), town) }
    /// How people who live from a trade in a town would lay out purses of so many pounds a head and year
    /// at today's prices ([`people::Folk::purse`]).
    pub fn purses(&self, town: TownId, lives: board::LivesOn, trade: Option<TradeId>, pounds: &[f64]) -> Vec<(Vec<[f64; 4]>, f64)> {
        let look = look!(self);
        let folk = people::Folk::today(&look);
        pounds.iter().map(|p| folk.purse(&look, town, lives, trade, *p)).collect()
    }
    /// What an hour of a man and a woman does by age, in work that asks so much for strength; and the hours
    /// that a home takes and how well it is kept, by what an hour is worth and how much things do.
    pub fn hours_by_age(&self, ages: &[f64], strength: f64) -> Vec<[f64; 2]> {
        let look = look!(self);
        let folk = people::Folk::today(&look);
        ages.iter().map(|a| folk.an_hour_at(&look, *a, strength)).collect()
    }
    /// What the rule by which the year of work changes makes of 1750 in some later years, where an hour's
    /// pay is worth so many hours of rest (`pay`, by year). With each year that is told stand the longest
    /// day and the free days that the law gives then.
    pub fn years_of_work(&self, pay: &[(f64, f64)], agree_from: f64, tell: &[(f64, Option<f64>, Option<f64>)]) -> Vec<board::YearOfWork> {
        let look = look!(self);
        let years: Vec<f64> = tell.iter().map(|t| t.0).collect();
        let custom = people::Folk::today(&look).through_the_years(&look, pay, agree_from, &years);
        custom.into_iter().zip(tell).map(|(y, (_, day, free))| cost::under_law(y, *day, *free)).collect()
    }
    pub fn homes_by(&self, cases: &[(f64, f64)]) -> Vec<[f64; 2]> {
        let look = look!(self);
        let folk = people::Folk::today(&look);
        cases.iter().map(|c| folk.a_home(&look, c.0, c.1)).collect()
    }
    /// Asks the part it belongs to. Where several have something to say of a thing, what
    /// they say is joined, its owner's first.
    pub fn card(&self, of: Thing) -> Option<Card> { cards::card(self, of) }

    /// Every line that somebody in a town would think of today, and what speaks against it.
    pub fn why_waits(&self, id: ProjectId) -> Option<&Said> { self.parts.building.why_waits(id) }
    /// What is still to be paid for a project, part by part, the coin it has, and what it takes to begin.
    pub fn bill_of(&self, id: ProjectId) -> Option<(building::BillParts, f64, f64)> { self.parts.building.bill_of(&look!(self), id) }
    pub fn built_there(&self, site: SiteId) -> Option<(BuildId, f64)> { self.parts.building.built_there(&look!(self), site) }
    /// What each council saves for ([`state::State::saves_for`]).
    pub fn councils_save_for(&self) -> Vec<(TownId, String, f64, f64, Day)> { self.parts.state.saves_for(&look!(self)) }
    pub fn tram_thought(&self, town: TownId) -> building::TramThought { self.parts.building.tram_thought(&look!(self), town) }
    /// The best valleys for a power dam within reach of a town, by what a megawatt hour fetches there.
    pub fn valleys(&self, town: TownId) -> Vec<works::Valley> { works::valleys(&look!(self), town) }
    /// How the water works of the towns stand.
    pub fn pumps(&self) -> Vec<state::Pumps> { self.parts.state.pumps(&look!(self)) }
    pub fn quay_thought(&self, town: TownId) -> building::QuayThought { self.parts.building.quay_thought(&look!(self), town) }
    pub fn why_laid(&self, link: LinkId) -> Option<&Said> { self.parts.building.why_laid(link) }
    /// Tonnes a year in and out at the gate of a works, and what a tonne costs it to the middle of its town
    /// and by which links, by the best way there is today.
    pub fn by_the_gate(&self, works: WorksId) -> Option<(f64, ways::Route)> {
        let look = look!(self);
        let w = self.board.works.get(works)?;
        let gate = w.site.and_then(|s| self.land.sites.get(s))?.gate;
        let middle = self.board.towns.get(w.town)?.middle;
        Some((building::by_the_gate(&look, w)?[0], self.ways.route(&self.land, gate, middle, &self.board.rates, facts::Travels::Loose, &self.facts)?))
    }
    pub fn thoughts_of_ways(&self, town: TownId) -> Vec<Thought> { self.parts.building.thoughts(&look!(self), town) }
    /// What somebody would find who walked a line between two towns today ([`building::Building::walks_out`]).
    pub fn walks_out(&self, kind: WayKindId, towns: [TownId; 2]) -> Option<(f64, f64, f64, f64, EndOfIt)> { self.parts.building.walks_out(&look!(self), kind, towns) }
    /// How each company for ways stands ([`building::Building::how_companies_stand`]).
    pub fn way_companies_stand(&self) -> Vec<building::CompanyTold> { self.parts.building.how_companies_stand(&look!(self)) }
    /// In a trial: what goes between the towns has gone there for a year ([`building::Building::take_loads_as_known`]).
    pub fn take_loads_as_known(&mut self) { self.parts.building.take_loads_as_known(); }
    /// Lines that were walked, and companies that were founded for ways, since the first day ([`building::Building::walked`], [`building::Building::ventures`]).
    pub fn lines_walked(&self) -> Vec<(WayKindId, Day, EndOfIt)> { self.parts.building.walked().collect() }
    pub fn way_companies(&self) -> Vec<(WayKindId, Day, bool, usize, Day)> { self.parts.building.ventures().collect() }

    /// Everything, to be read back exactly as it was. The planet is kept by the game.
    ///
    /// With the ground in it this is some hundreds of millions of bytes. Whoever keeps a
    /// world every year keeps its [`World::ground`] once and the years with
    /// [`World::keep_year`].
    pub fn keep(&self) -> Vec<u8> { kept::keep(self) }
    pub fn fetch(bytes: &[u8]) -> Result<World, base::keep::Unreadable> { kept::fetch(bytes) }

    /// What never changes, shared by every world that comes of one beginning.
    pub fn ground(&self) -> Arc<Ground> { Arc::clone(&self.ground) }
    /// Everything but the ground.
    pub fn keep_year(&self) -> Vec<u8> { kept::keep_year(self) }
    /// A world again, from its ground and what [`World::keep_year`] gave.
    pub fn fetch_year(ground: &Arc<Ground>, bytes: &[u8]) -> Result<World, base::keep::Unreadable> { kept::fetch_year(ground, bytes) }
    /// Goes on by other facts than those it was lived with: a trial of a number, from a day on that took hours to come to. Whatever was
    /// there has to stand in the same place in both. What only came in at the end does no harm.
    pub fn go_by(&mut self, facts: Arc<Catalogue>) -> Result<(), String> {
        fn same<I: Copy + PartialEq>(what: &str, old: &std::collections::BTreeMap<String, I>, new: &std::collections::BTreeMap<String, I>) -> Result<(), String> {
            old.iter().find(|(key, id)| new.get(*key) != Some(id)).map_or(Ok(()), |(key, _)| Err(format!("{what} {key} stands at another place in these facts, or is gone")))
        }
        let (old, new) = (&self.facts.find, &facts.find);
        same("the good", &old.good, &new.good)?;
        same("the build", &old.build, &new.build)?;
        same("the trade", &old.trade, &new.trade)?;
        if self.facts.recipes.len() > facts.recipes.len() || self.facts.wares.len() != facts.wares.len() || self.facts.ideas.len() > facts.ideas.len() { return Err("these facts have other recipes, wares or ideas".to_string()); }
        self.ground = Arc::new(Ground { land: self.ground.land.clone(), facts: Arc::clone(&facts) });
        self.facts = facts;
        self.wake();
        Ok(())
    }

    /// Two worlds of one beginning that agree on it are the same to the last bit, and kept alike. The number [`FORM`] is not in
    /// it: that somebody raised it changes nobody's life. Whether two that are kept otherwise tell the same, `Record::says` knows.
    pub fn fingerprint(&self) -> u64 { base::keep::fingerprint(&kept::year(self)) }
    /// Which parts of two worlds are not the same, and the first so many figures in each that
    /// are not. Slow: for finding out why two fingerprints differ.
    pub fn differs(&self, other: &World, most: usize) -> Vec<Apart> { differ::differ(self, other, most) }
}

/// Which parts could ever run a way of making, if everything in it were known and to be had.
/// Each part is asked for its own rule. Empty for a way that belongs to nobody: such a one
/// stands in the facts and nothing can come of it.
pub fn who_could_run(facts: &facts::Catalogue, recipe: RecipeId) -> Vec<&'static str> {
    type Rule = fn(&facts::Catalogue, RecipeId) -> bool;
    const RULES: [(&str, Rule); 4] = [("people", people::could_run), ("works", works::could_run), ("fields", fields::could_run), ("state", state::could_run)];
    RULES.iter().filter(|(_, could)| could(facts, recipe)).map(|(name, _)| *name).collect()
}

/// Would anybody ever raise a build of this kind?
pub fn who_could_build(facts: &facts::Catalogue, build: BuildId) -> bool {
    facts.builds.get(build).is_some_and(|b| b.kind == facts::BuildKind::Home)
        || facts.recipes.iter().any(|(id, r)| r.plant == Some(build) && works::could_run(facts, id))
        || fields::could_build(facts, build)
        || state::could_build(facts, build)
        || building::of_ways(facts, build)
        || building::of_places(facts, build)
}

/// What a law has to set before a town keeps a building of this kind, and from and to how much ([`state::asked_by_law`]).
pub fn asked_by_law(facts: &facts::Catalogue, build: BuildId) -> Option<(&'static str, [f64; 2])> { state::asked_by_law(facts, build) }

/// Every given that a region is lived by, for the page of rules.
///
/// Those of `planet`, `matter`, `land` and `ways` are used up when a region is made; a change
/// to them shows in the next region or not at all.
///
/// By how much the picture exaggerates is given too (`scene::GIVENS`). It is no part of a
/// region, and nothing here may know of the picture, so whoever shows the page puts that
/// list behind this one.
pub fn all_givens() -> Vec<&'static Given> { given::all() }
