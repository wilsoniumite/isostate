//! What is remembered of each works and each firm, and nothing else.

use crate::begin::Later;
use crate::given::*;
use crate::taking::Took;
use crate::trust::Tab;
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{CostParts, Look, Power, SentBy, WorksState};
use cost::roll::Roll;
use facts::{Catalogue, Good};
use judging::{Lived, On, Short, Temper};
use market::Habit;
use serde::{Deserialize, Serialize};

pub const WEEKS_IN_YEAR: f64 = DAYS_IN_YEAR as f64 / 7.0;
pub const WEEKS_IN_MONTH: f64 = WEEKS_IN_YEAR / 12.0;
/// Working days in a week: a job is for so many hours on each of them.
pub const DAYS: f64 = books::WORKING_DAYS as f64;
/// Days without a single sale after which a maker reckons that nobody wants it: half a year.
pub const SILENT_DAYS: i32 = DAYS_IN_YEAR / 2;
/// Days since the last sale for which a price on the door is still one at which people buy: a month
/// of markets.
pub const TAKEN_LATELY: i32 = 30;

/// One works, or all the small ones that make one good in one town, counted together.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workplace {
    pub key: Key,
    pub name: String,
    pub firm: FirmId,
    pub town: TownId,
    /// Its gate; for small shops the middle of their town.
    pub at: Spot,
    pub site: Option<SiteId>,
    pub small: bool,
    /// What it was founded to make.
    pub good: GoodId,
    pub purse: Option<PurseId>,
    pub store: Option<StoreId>,
    pub state: WorksState,
    pub since: Day,
    pub founded: Day,
    pub lines: Vec<Line>,
    /// Older walls in which they stand, if it was made of a works that had died ([`crate::refit`]).
    pub walls: Vec<Walls>,
    /// People live in them, and nothing is made there any more.
    pub homes: bool,
    /// Every good it makes, needs or still has lying about, in the order of the goods.
    pub shelves: Vec<Shelf>,
    /// Every trade it has work for, in the order of the trades.
    pub posts: Vec<Post>,
    pub jobs: Roll,
    pub loans: Vec<DealId>,
    /// What it owes and is owed for goods had on trust, and how it stands in trade.
    pub tab: Tab,
    /// How its owner reckons, for life.
    pub mind: Habit,
    /// Weeks of sales it likes to have on the shelf.
    pub cover: f64,
    /// Weeks of its outlay that stay in the purse, the week that comes among them, how often that ran dry, and what a pound more would save it in a year
    /// beside what it asks for waiting, if there is not enough of them for all that it would keep
    /// ([`crate::stores`]).
    pub purse_weeks: f64,
    pub broke: Short,
    pub tight: f64,
    /// Weeks of stuff that lie there beside what its people would have kept before they knew better ways of ordering it.
    pub by_plan: f64,
    /// Put by to live on while people come round to what it is the first to sell.
    pub lean: Option<Lean>,
    /// Plants on their way.
    pub coming: Vec<Coming>,
    /// How far it is with each new way that is known in its town and that it could go by.
    pub took: Vec<Took>,
    /// Machines that would pay it and that it has not got, and what one would be worth to it.
    pub would_have: Vec<(GoodId, f64, f64)>,
    /// Whom it keeps to study its own work, by the last sum it made: a learned trade, and hours a day.
    pub studies: Option<(TradeId, f64)>,
    /// How much better or worse it is at its trade than others with the same practice, for life:
    /// added to its skill. What a master sees and another does not.
    pub knack: f32,
    /// Steps that will be built on its ground once that is staked.
    pub later: Vec<Later>,
    pub mends: Vec<Mend>,
    /// Coin in the purse that is spoken for by a plan.
    pub pledged: Coin,
    pub lode: Option<Working>,
    /// The river at hand and the kilowatts its fall would give here. The small mills of a town
    /// have the best of its villages' streams, and the kilowatts of all they stand on.
    pub river: Option<(ReachId, f32)>,
    /// The lake that is to stand behind a dam put up by hand, until its ground is had.
    #[serde(default)]
    pub fills: Option<(Ring, f32)>,
    /// How its loads get to the market of its town and back.
    pub road: Road,
    /// Tonnes that went out of the gate and came in since it was last told on the ways.
    pub passed: [f64; 2],
    pub sent: SentBy,
    pub accounts: Accounts,
    /// Asked for a works that stands cold.
    pub for_sale: Option<Coin>,
    /// Closed by the player's hand, and stays so until the player opens it. Nobody lights it
    /// again and nobody buys it.
    pub shut: bool,
    /// The law lets nobody who sells alone ask more than this.
    pub held_to: Option<Price>,
    /// What it is given to begin with: on the day the old country is laid out, or by the
    /// player's hand.
    pub gift: Option<Gift>,
    /// The sum its founder made, for the card.
    pub told: Option<Box<Told>>,
    /// None for what stood on the first day or was put there by the player, for a pit dug along with somebody's furnace, and for
    /// whoever joins a row of small works that is there already.
    pub origin: Option<Origin>,
    /// What was promised of it, or of the part of it that somebody founded, and what it has kept since ([`crate::came`]).
    pub promised: Option<crate::came::Promised>,
    /// The last thing that kept it from making more.
    pub lacks: Option<GoodId>,
    /// Tools and machines worn out in its service, until they are sold for what is in them.
    pub old: Vec<(GoodId, f64)>,
    /// Pay days in a row on which the purse was too light.
    pub short: u16,
    /// Of a small shop: those whose own it is, and how many hours they give to it ([`crate::masters`]).
    pub sits: Vec<crate::masters::Sits>,
    /// Boys who are bound to them, hours of a working day that each does of somebody who knows the trade, and pounds a year that one more at the table costs.
    pub boys: f64,
    pub boy_does: f64,
    pub keep: f64,
    /// And what the board tells them of it tonight.
    pub told_own: board::OwnShop,
    /// Rooms that its shops have hired or look for, and the agreements for them ([`crate::premises`]).
    pub rents: f64,
    pub leases: Vec<DealId>,
    /// Who opened the last shops that joined this row, and when.
    pub joined: Vec<(Day, Party, u32)>,
    /// The last day on which anything here changed that the board shows.
    pub touched: Day,
}

/// Walls, floors and a roof that have outlived what was in them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Walls { pub build: BuildId, pub year: i16, pub size: f64 }
/// Pounds to begin with and to live on in the first years, and over how many years they are used up once everything
/// stands that was planned. Until then all of it is kept. Nobody has to fill it up again when it is spent.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lean { pub coin: f64, pub years: f64, pub since: Option<Day> }

impl Lean {
    pub fn left(&self, day: Day) -> f64 { self.coin * (1.0 - self.since.map_or(0.0, |s| day.years_since(s)) / self.years.max(0.1)).clamp(0.0, 1.0) }
}

/// A plant and the one way of making it was built for. For small works, all their plants
/// of one kind together.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Line {
    pub recipe: RecipeId,
    pub build: BuildId,
    /// In the sizes of the build, all of them together.
    pub size: f64,
    /// How much more or less it does here than where its recipe was written (`cost::by_sky`).
    pub sky: f64,
    pub count: u32,
    pub year: i16,
    /// How much of its life each part of the build has behind it, 1 being worn out; and how
    /// many years that life has in full use, by what the part is made of.
    pub worn: Vec<f32>,
    pub lasts: Vec<f32>,
    /// What it cost, in pounds, for its worth.
    pub paid: f64,
    /// Kept for life, like the way of making.
    pub fuel: Option<GoodId>,
    pub skill: f32,
    pub cold: Option<Day>,
    /// The weekday on which a week's making is done: the market day of what it makes, so
    /// that bread is fresh and a journey is driven when somebody wants it.
    pub day: u8,
    pub sum: RunSum,
    /// Runs a week it would like to do, and has done of late.
    pub wished: f64,
    pub runs: f64,
    /// Runs asked for today, until the answer comes, and what of its tools they use up.
    pub asked: f64,
    pub using: Vec<(GoodId, f64)>,
    /// Which part of its plan it could carry out of late, with the inputs, the hands and the
    /// coin it had; and which part the inputs alone would have let it. Orders are not in
    /// either: whoever stands idle for want of buyers is able to make all he can.
    pub able: f64,
    pub fed: f64,
    /// Begun and not yet ready: hides in the pit, malt on the floor.
    pub ripening: Vec<(Day, f64)>,
    /// The part of it that stands in hired rooms, of which somebody else mends the roof.
    pub hired: f32,
    /// Weeks in a row in which a run would not have paid.
    pub poor: u16,
    /// Weeks in a row in which it made hardly anything, whatever the reason.
    pub still: u16,
    /// Machines that take work from hands here, bought one by one since the plant stood; and
    /// one that is being put in today.
    pub machines: Vec<Machines>,
    pub fitting: Option<(GoodId, f64)>,
}

/// So many machines of one kind in a plant.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Machines {
    pub good: GoodId,
    pub count: f64,
    /// How many of them are worn out, all their wear put together, and not yet replaced.
    pub worn: f64,
}

/// What such a machine does in one run, where it is there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Help {
    pub good: GoodId,
    /// Hours it runs in a run of the plant, and how much of one machine that uses up.
    pub hours: f64,
    pub wear: f64,
    /// The hands it does the work of, and those who mind it, in hours of a run.
    pub instead: (TradeId, f64),
    pub minds: Vec<(TradeId, f64)>,
    pub burns: Vec<(GoodId, f64)>,
    /// Pounds that a run costs less by it, before its own wear.
    pub saves: f64,
    /// What one costs here.
    pub price: f64,
    /// The part of the work, and so of the small shops that are counted together, that is meant to go by
    /// it.
    pub by: f64,
    /// How many the pace of the plant asks for, and which part of the work those that are
    /// there can do.
    pub wants: f64,
    pub there: f64,
    /// It stands in for nobody's hands: the work is done with it or not at all ([`crate::machine::kept`]).
    pub must: bool,
    /// Of what turns the wheels, or of what lifts the water of a pit where that is something else (`lifts`), the part that comes from it. Nought for whatever turns nothing.
    pub part: f64,
    pub lifts: bool,
}

/// The way from a gate to the middle of the town, for loads.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Road {
    /// The day it was looked up. None: not yet, or something has changed.
    pub on: Option<Day>,
    /// Pounds for a tonne, and how much of that is toll.
    pub tonne: f64,
    pub toll: f64,
    /// Hours of the works' own hands for a tonne, on the box and at both ends, and pounds for
    /// the horse and the cart, which are hired.
    pub hours: f64,
    pub hire: f64,
    /// The links used on the way out, and whether from first end to second.
    pub links: Vec<(LinkId, bool)>,
}

/// What one run takes and costs whoever has the plant already.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunSum {
    pub on: Day,
    pub takes: Vec<(GoodId, f64)>,
    /// What a measure of each of these cost when the run was reckoned.
    pub at: Vec<(GoodId, f64)>,
    pub hands: Vec<(TradeId, f64)>,
    /// Pounds for all of it, before anything is sold.
    pub gross: f64,
    /// Of that, what is not paid out of the purse of the shop: what the hours of its masters are worth to them, and what boys and journeymen eat at their table.
    pub own: f64,
    /// Pounds for one measure of the main product, by-products and carting counted.
    pub each: f64,
    /// The same with a return on the plant, at the pace at which such plants usually go.
    pub full: f64,
    pub wages: f64,
    /// Runs a year at which all of this was reckoned, and pounds a year of it for those who mind the plant however little it makes.
    pub pace: f64,
    pub crew: f64,
    pub parts: CostParts,
    pub power: Power,
    /// Machines that would pay here. The hands above are those needed with the ones that are
    /// there.
    pub helps: Vec<Help>,
}

impl RunSum {
    /// What it is dearer or cheaper, a run, for so many runs a year: the crew is shared out among more or fewer of them.
    pub fn at_pace(&self, pace: f64) -> f64 { if self.pace > 0.0 && pace > 0.0 { self.crew * (1.0 / pace - 1.0 / self.pace) } else { 0.0 } }
}

/// One good as a works sees it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shelf {
    pub good: GoodId,
    pub ware: WareId,
    pub weekday: u8,
    pub made: bool,
    /// What its maker would ask today, and the price that is written on the door. The first moves with the
    /// shelf and with what it costs him, and the second follows when it is some way off
    /// (`market::Habit::tag`).
    pub ask: Price,
    pub tag: Price,
    /// What a measure cost in full when he last thought about it, plant and all.
    pub cost: f64,
    /// Measures asked for in a usual week.
    pub flow: f64,
    /// Measures its own plants would use in a week.
    pub need: f64,
    /// Offered at the last market, and sold there; and the last day on which any was sold.
    pub offered: f64,
    pub sold: f64,
    pub last: Day,
    /// What is in the vat: bought and taken out of the store at once, because it does not keep. And how much the books have still to take out of
    /// the store, for the vat or for a run that was asked for ([`Shelf::asks_for`]).
    pub drawn: f64,
    pub drawing: f64,
    /// Wear that has been put off: tools and machines that should have been bought.
    pub owed: f64,
    /// What it usually costs here.
    pub usual: f64,
    /// Bid for today, and markets in a row at which nothing was to be had.
    pub bidding: bool,
    pub vain: u16,
    /// How often the town ran short of it, and what a week's use is worth here while there is none, beside
    /// what it usually costs ([`crate::stores`]).
    pub short: Short,
    pub hurt: f64,
}

impl Shelf {
    /// What the next run may count on in the vat: with what comes into it today, since that is asked for before any run.
    pub fn in_vat(&self) -> f64 { (self.drawn + self.drawing).max(0.0) }
    /// So much was asked for out of the store for a run. It lies there until the evening and is nobody else's, and into the vat it does not go.
    pub fn asks_for(&mut self, much: f64) {
        self.drawing += much;
        self.drawn -= much;
    }
    /// The books have taken it out, or such a part of it as was there.
    pub fn is_out(&mut self, share: f64) {
        self.drawn = (self.drawn + self.drawing * share).max(0.0);
        self.drawing = 0.0;
    }
    /// For how many measures `usual` counts beside so many that were bought just now: a crumb says little about what a thing costs, a week's need of it much.
    pub fn known_by(&self, bought: f64) -> f64 { (self.need + self.owed).max(bought * 1e-3) }
}

/// Work of one trade.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Post {
    pub trade: TradeId,
    pub ware: WareId,
    pub weekday: u8,
    /// Hours a day it has work for, and has hired.
    pub want: f64,
    pub have: f64,
    /// Of those it has, the hours that its masters do themselves, and those of their boys.
    pub own: f64,
    pub boys: f64,
    pub usual: f64,
    /// Weeks in a row with too many hands, and markets at which nobody came.
    pub over: u16,
    pub bidding: bool,
    pub vain: u16,
}

/// A plant that is being built for it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Coming {
    pub recipe: RecipeId,
    pub build: BuildId,
    pub size: f64,
    pub since: Day,
    pub project: Option<ProjectId>,
    /// The outline it should have when that is finished.
    pub edge: Option<Ring>,
    pub change: bool,
    /// Rooms that are hired for it, once the builders have been called.
    pub rooms: f64,
    /// Its owner has told the builders to stop.
    pub halted: bool,
}

/// A worn part that is being replaced.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mend {
    pub line: usize,
    pub part: usize,
    /// Which share of the part: small works are not all mended at once.
    pub share: f64,
    pub goods: Vec<(GoodId, f64)>,
    pub hours: Vec<(TradeId, f64)>,
    /// How much of the hours is done.
    pub done: f64,
    /// How many times its price the mending would still be worth, and how many years it will
    /// last.
    pub bears: f64,
    /// Pounds for a measure of each of its goods on the day on which that was reckoned. By the price of the day it was so many times whatever somebody
    /// had last paid: a pottery that lacked moulds bid fifty times the price of gypsum in one week and fifty times that in the next, up to 280,000 pounds a tonne.
    pub at: Vec<(GoodId, f64)>,
    pub years: f64,
    pub since: Day,
}

/// Where in a body of ore a mine works.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Working {
    pub bed: BedId,
    /// Rich, ordinary or lean.
    pub class: u8,
    pub grade: f32,
    pub depth_m: f32,
    /// Tonnes of clean ore it has brought up, cubic metres of hole it has left, and of barren
    /// rock on its tip.
    pub dug_t: f64,
    pub hole_m3: f64,
    pub tip_m3: f64,
    /// From above, or down a shaft or a bore.
    pub open: bool,
}

/// Pounds, this month and over the last year, gliding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Accounts {
    pub month: Flows,
    pub year: Flows,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flows {
    pub sales: f64,
    pub goods: f64,
    pub wages: f64,
    /// Rent, tolls, dues for the ground above a mine.
    pub dues: f64,
    pub mending: f64,
    /// Interest and what was paid back. It is no cost of the works but the lenders' part of
    /// what it leaves over, so it is not taken off what the works earns.
    pub lenders: f64,
    /// What the hours of masters were worth to them, which nobody has paid, and how many hours that was; and what they have taken home, less what they have brought
    /// from there. That is their living.
    pub own: f64,
    pub gave: f64,
    pub home: f64,
    /// And what hands and boys who live with them cost them there.
    pub table: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Gift {
    pub coin: f64,
    pub goods: Vec<(GoodId, f64)>,
}

/// A founder's sum: what a measure would sell for, what it costs, what is left; beside it
/// the same for the next best place.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Told {
    pub on: Day,
    pub good: GoodId,
    pub price_now: f64,
    pub price_left: f64,
    pub parts: CostParts,
    pub cartage: f64,
    pub outlay: f64,
    pub back: f64,
    pub lines: Vec<f64>,
    pub beside: Option<(TownId, GoodId, Vec<f64>)>,
}

/// How a works came about: who had the thought, a family or a firm, and how far it went beyond the prices of the day. What
/// was built there later changes nothing in it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Origin {
    pub on: Day,
    pub by: Party,
    pub outlay: f64,
    /// What a measure was to cost with everything in it, the plant and the waiting too.
    pub costs: f64,
    pub daring: Daring,
    /// The day on which whoever built it lost it: he could not pay, or let it go cold and sold it.
    pub ruined: Option<Day>,
    /// It has been told how it made others rich ([`crate::folly`]).
    pub thanked: bool,
}

/// How far a plan went beyond the prices of its day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Daring {
    /// What its founder hoped that it would fetch, beside what the sums said: 1.1 is a tenth more.
    pub hopes: f64,
    /// Pounds that it was worth to him beyond its outlay by the sums alone. Below nothing: founded against them.
    pub plain: f64,
    /// He reckoned with what this would cost, or with who would buy it, if somebody made it in earnest.
    pub counts_on: Option<GoodId>,
    /// Things that he makes for himself because it comes cheaper than buying them.
    pub makes_itself: u8,
}

impl Daring {
    /// Would nobody have built it who believed the prices of that day?
    pub fn against_the_sums(&self) -> bool { self.plain < 0.0 }
}

/// A part of a firm that is for sale: whose, how many parts there were in all before, until when it is offered.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sells { pub deal: DealId, pub to: PurseId, pub whole: u32, pub until: Day }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Firm {
    pub key: Key,
    pub name: String,
    pub home: TownId,
    pub purse: Option<PurseId>,
    pub founded: Day,
    /// Since when it has had nothing to run.
    pub idle: Option<Day>,
    pub gone: Option<Day>,
    pub works: Vec<WorksId>,
    /// Whoever founded it goes on in it: what he is like, and what has been lost since by what it built.
    pub temper: Temper,
    pub lived: Lived,
    /// Works of its own that stand cold, and what it has given up for lost on each.
    pub given_up: Vec<(WorksId, f64)>,
    /// Coin it is keeping together for a plan.
    pub saving: f64,
    /// Coin in its purse that belongs to a plan already: what it puts up itself, and what
    /// others have paid in.
    pub pledged: Coin,
    /// Handed up by its works, this quarter and in the last year, gliding.
    pub quarter: f64,
    pub earned: f64,
    /// One of its owners hands on his part, and people of the town are asked to buy it.
    pub sells: Option<Sells>,
    /// Whoever owned it when it was last looked up, in parts of a thousand.
    pub owners: Vec<(Party, u32)>,
    pub worth: f64,
    pub owes: f64,
    pub touched: Day,
}

// ---------------------------------------------------------------- goods that do not keep

pub use cost::fleeting;
/// So soon spoiled that it is worked up on the day it comes: milk, fresh fish.
pub fn quick(good: &Good) -> bool {
    // Half of it gone within a week.
    good.spoils_a_day > 0.1
}
/// Share of a good lost in a week on the shelf.
pub fn lost_in_a_week(good: &Good) -> f64 {
    1.0 - maths::pow((1.0 - good.spoils_a_day).clamp(0.0, 1.0), 7.0)
}

// ---------------------------------------------------------------- asking a works about itself

impl Line {
    /// What turns its wheels, if most of one stands there, and how large a part of those that it takes still does its work: whoever has one horse of ten has nine to
    /// pay for, and a wheel that is worn out is no reason to have another like it.
    pub fn engines(&self, look: &Look) -> Vec<(GoodId, f64)> {
        let there = self.machines.iter().filter(|m| m.count >= 0.5 && look.facts.goods[m.good].turns.is_some());
        there.map(|m| (m.good, (crate::machine::at_work(self, m.good, look) / crate::machine::wants_of(&self.sum.helps, m.good).max(1.0)).min(1.0))).collect()
    }
    /// What it began in the weeks before the first morning and is not ready yet: hides in the pits, beer in the cellar, hams in the
    /// smoke. Without them a country that has tanned for ages had no leather for a year, and no bacon until the middle of
    /// February.
    pub fn lies_in(&mut self, facts: &Catalogue, today: Day) {
        let days = facts.recipes[self.recipe].days as i32;
        if days < 7 || self.wished <= 0.0 { return; }
        self.ripening = (0..days).step_by(7).map(|ago| (today + days - ago, self.wished)).rev().collect();
    }
    /// `lasts` is the life of each part of the build in years ([`crate::mend::lasts_of`]).
    pub fn new(recipe: RecipeId, build: BuildId, size: f64, count: u32, year: i32, paid: f64, skill: f64, lasts: Vec<f32>) -> Line {
        Line {
            recipe,
            build,
            size,
            sky: 1.0,
            count: count.max(1),
            year: year as i16,
            worn: vec![0.0; lasts.len()],
            lasts,
            paid,
            fuel: None,
            skill: skill.clamp(0.0, 1.0) as f32,
            cold: None,
            day: 0,
            sum: RunSum::default(),
            wished: 0.0,
            runs: 0.0,
            asked: 0.0,
            using: Vec::new(),
            able: 1.0,
            fed: 1.0,
            ripening: Vec::new(),
            hired: 0.0,
            poor: 0,
            still: 0,
            machines: Vec::new(),
            fitting: None,
        }
    }
    /// Whoever begins anew with it does so with a clear head: the weeks in which it did not pay or stood still were those of the last fire, or of the last owner.
    pub fn clear_head(&mut self) { (self.poor, self.still, self.able, self.fed) = (0, 0, 1.0, 1.0); }
    pub fn main(&self, facts: &Catalogue) -> GoodId { facts.recipes[self.recipe].main() }
    /// Measures of the main product in one run.
    pub fn out(&self, facts: &Catalogue) -> f64 { facts.recipes[self.recipe].makes[0].1 }
    /// Measures of it that it has made in a week of late. What a plant did glides away when it does nothing any more and never comes to nought by itself; less than the smallest unit is none.
    pub fn makes(&self, facts: &Catalogue) -> f64 {
        let a_week = self.runs * self.out(facts);
        if a_week * (ONE as f64) < 1.0 { 0.0 } else { a_week }
    }
    /// Runs in a year of all of it, while it is new and nothing is lacking.
    pub fn full(&self, facts: &Catalogue) -> f64 { facts.recipes[self.recipe].runs_a_year * self.size * self.sky }
    /// Runs in a week when nothing is lacking.
    pub fn most(&self, facts: &Catalogue) -> f64 { self.full(facts) / WEEKS_IN_YEAR * self.fit() }
    /// What wear has left of it. A part past its life still serves, worse every month,
    /// and by half a life more it is done for.
    pub fn fit(&self) -> f64 {
        let worst = self.worn.iter().fold(0.0f32, |a, b| a.max(*b)) as f64;
        (1.0 - 2.0 * (worst - 1.0)).clamp(0.0, 1.0)
    }
    /// How new it still is, all parts together, for what it would fetch.
    pub fn left(&self) -> f64 {
        if self.worn.is_empty() { return 1.0; }
        let gone: f64 = self.worn.iter().map(|w| (*w as f64).min(1.0)).sum();
        1.0 - gone / self.worn.len() as f64
    }
    /// A week goes by, in which it was so busy.
    pub fn wear(&mut self, busy: f64, idle: f64) {
        let use_ = idle + (1.0 - idle) * busy.clamp(0.0, 1.0);
        for (worn, years) in self.worn.iter_mut().zip(&self.lasts) {
            if *years > 0.0 { *worn += (use_ / WEEKS_IN_YEAR) as f32 / years; }
        }
    }
}

impl Workplace {
    /// How well one of its plants is run: what has been learnt there, and what it has a gift for.
    pub fn skill_of(&self, line: &Line) -> f64 { (line.skill + self.knack).max(0.0) as f64 }
    pub fn shelf(&self, good: GoodId) -> Option<usize> { self.shelves.binary_search_by_key(&good, |s| s.good).ok() }
    /// What lies in the store of what is on a shelf and has not been asked for yet today. The books take it out in the evening, and as long as each plant looked there for itself two of them asked for the
    /// same last tools: the second found none, and its whole week's run fell through. What is gone by the evening is never lying there.
    pub fn lies(&self, s: usize, look: &Look) -> f64 {
        let shelf = &self.shelves[s];
        if fleeting(&look.facts.goods[shelf.good]) { return 0.0; }
        self.store.map_or(0.0, |store| (look.books.has(store, shelf.good).to_f64() - shelf.drawing).max(0.0))
    }
    /// All that there is of it this morning for whoever asks next, in the vat and in the store. What a pit digs with it asks for only in the evening, when the ground has answered ([`crate::hear`]): that is spoken for as well, or its other
    /// pit counts on the same props, and whoever buys current on the day on which he digs counts the current of tonight, buys next to none, and digs by hand the week after.
    pub fn at_hand(&self, s: usize, look: &Look) -> f64 {
        let (shelf, today) = (&self.shelves[s], look.day.of_week() as u8);
        let digs = self.lines.iter().filter(|l| l.asked > 0.0 && l.day == today && look.facts.recipes[l.recipe].digs.is_some());
        (self.lies(s, look) + shelf.in_vat() - digs.map(|l| l.asked * of(&l.sum.takes, shelf.good)).sum::<f64>()).max(0.0)
    }
    pub fn post(&self, trade: TradeId) -> Option<usize> { self.posts.binary_search_by_key(&trade, |p| p.trade).ok() }

    /// Has it ground of its own, with a gate? The small shops of a town are houses among houses.
    /// But a row of small pits lies where the ore is, however few dig there.
    pub fn has_ground(&self) -> bool { !self.small || self.lode.is_some() }

    pub fn stands_or_rises(&self) -> bool { self.state != WorksState::Gone && !self.is_cold() || self.state == WorksState::Rising }
    pub fn stands(&self) -> bool { !matches!(self.state, WorksState::Rising | WorksState::Gone) }
    /// No fire is lit anywhere in it.
    pub fn is_cold(&self) -> bool { self.lines.iter().all(|l| l.cold.is_some()) }
    pub fn hours(&self) -> f64 { self.jobs.hours() }
    /// Pounds of wages in a week, in coin.
    pub fn wages(&self) -> f64 { self.jobs.a_day() * DAYS }

    /// How much of what it could make it makes, each plant weighed by the work in it.
    pub fn busy(&self, facts: &Catalogue) -> f64 {
        let (mut done, mut could) = (0.0, 0.0);
        for l in &self.lines {
            let hours: f64 = facts.recipes[l.recipe].hours.iter().map(|h| h.hours).sum::<f64>().max(1e-6);
            done += l.runs * hours;
            could += l.full(facts) / WEEKS_IN_YEAR * hours;
        }
        if could > 0.0 { (done / could).min(1.0) } else { 0.0 }
    }

    /// Measures of a good that its plants turn out in a week, of late.
    pub fn makes_a_week(&self, good: GoodId, facts: &Catalogue) -> f64 {
        self.lines.iter().map(|l| l.runs * of(&facts.recipes[l.recipe].makes, good)).sum()
    }

    /// What it lays out in a week when it runs as it means to. Nobody is paid for the hours of its masters.
    pub fn outlay(&self) -> f64 {
        self.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.wished * (l.sum.gross - l.sum.own)).sum()
    }

    /// Weeks of a good that are worth having on the shelf. What spoils is kept for less
    /// time, until what is lost is as much as one would make too much anyway.
    pub fn cover_of(&self, good: GoodId, look: &Look) -> f64 {
        let g = &look.facts.goods[good];
        if fleeting(g) { return 0.0; }
        let spare = look.given(&SPARE);
        self.cover * spare / (spare + lost_in_a_week(g))
    }

    pub fn mending_of(&self, good: GoodId) -> f64 {
        self.mends.iter().flat_map(|m| m.goods.iter()).filter(|g| g.0 == good).map(|g| g.1).sum()
    }

    /// The working coin it keeps: as many weeks of what it lays out as its own bad weeks have taught it
    /// ([`crate::stores`]).
    pub fn keeps(&self) -> f64 { self.outlay().max(self.wages()) * self.purse_weeks }

    /// What nobody takes out of it: that, or what is left of the coin that its founder put in to begin with ([`Lean`]). A new works has had no bad weeks yet and lays out next to nothing before its first engine
    /// turns. By what it keeps alone all its first coin was over, and went up to its owners in the first month: of sixteen thousand pounds with which 46 works opened in 1839 ten thousand were gone so within
    /// eight weeks, and they stood there with their hands hired and could not pay for the first cart of stuff.
    pub fn holds(&self, look: &Look) -> f64 { self.keeps().max(self.lean.map_or(0.0, |l| l.left(look.day))) }

    /// Has its owner given it its time ([`GIVEN_TIME`])? He counts from the day on which it was to stand by the plan of whoever founded, refitted or bought it last ([`crate::came`]), or since when it runs again, and not from the one on which
    /// somebody else once built there. By that a mill that had just been bought was an old one that hardly turned and made a loss, and was put out again on the next day of its large decisions, before its first yarn had come. More coin for a works that never went
    /// cold is no new beginning. And one that its own firm has lit has no two years for certain: if half a year later it is called slack, it is judged like any old one.
    pub fn had_its_time(&self, look: &Look) -> bool {
        let runs_since = if self.state == WorksState::Running { self.since } else { self.founded };
        let begun = runs_since.max(self.promised.as_ref().map_or(self.founded, |p| p.from));
        look.day.years_since(begun) > look.given(&GIVEN_TIME)
    }

    /// Is a part of what was planned for it still rising? Then what stands already has not had
    /// its chance: there is current, and the lamps are not made yet.
    pub fn is_half_done(&self) -> bool { !self.later.is_empty() || self.coming.iter().any(|c| !c.change && !c.halted) }

    /// If nothing more is on its way the builders have drawn what was theirs, or have given the rest of it up. What is left of the coin is the first stock of what stands, and from today people can come round to it.
    pub fn nothing_more_comes(&mut self, day: Day) {
        if !self.coming.is_empty() || !self.later.is_empty() { return; }
        self.pledged = Coin::NONE;
        if let Some(l) = &mut self.lean { l.since = l.since.or(Some(day)); }
    }

    /// Coin that is not spoken for.
    pub fn free(&self, look: &Look) -> f64 {
        self.purse.map_or(0.0, |p| (look.books.can_pay(p) - self.pledged).to_f64().max(0.0))
    }

    /// The part of it that can be laid out: not what has to go to others within the month for goods that were had on trust.
    pub fn spare(&self, look: &Look) -> f64 { (self.free(look) - self.tab.bound()).max(0.0) }

    pub fn change(&mut self, to: WorksState, day: Day) {
        if self.state != to {
            self.state = to;
            self.since = day;
        }
        self.touched = day;
    }

    /// Everything its plants cost, less what is worn, in pounds.
    pub fn standing(&self) -> f64 { self.lines.iter().map(|l| l.paid * l.left()).sum() }
}

impl Firm {
    /// Of every pound that it puts into works for a year, what it reckons to lose. At first it believes its own sums, and what others here and in the towns of which it hears have lost by theirs. A loss is
    /// measured by all it was worth before: when its only works goes cold a firm is worth next to nothing.
    pub fn fears(&self, look: &Look) -> f64 {
        let heard = look.board.first_lost(look.givens, self.home, board::LivesOn::Business, On::Share, 0.0, self.lived.risked(On::Share));
        self.lived.loses(look.givens, look.day, On::Share, heard, self.had(look.givens, look.day, look.books))
    }

    /// All it was worth before it lost any of it.
    pub(crate) fn had(&self, givens: &Givens, day: Day, books: &books::Books) -> f64 {
        let free = self.purse.map_or(0.0, |p| (books.can_pay(p) - self.pledged).to_f64().max(0.0));
        self.worth.max(free) + self.lived.lost_in_all(givens, day)
    }

    /// Coin that is not promised to a plan.
    pub fn free(&self, look: &Look) -> f64 {
        self.purse.map_or(0.0, |p| (look.books.can_pay(p) - self.pledged).to_f64().max(0.0))
    }
}

impl Accounts {
    /// A month goes into the year, and a twelfth of the year goes out of it.
    pub fn turn(&mut self) {
        let glide = |year: &mut f64, month: &mut f64| {
            *year = *year * 11.0 / 12.0 + *month;
            *month = 0.0;
        };
        glide(&mut self.year.sales, &mut self.month.sales);
        glide(&mut self.year.goods, &mut self.month.goods);
        glide(&mut self.year.wages, &mut self.month.wages);
        glide(&mut self.year.dues, &mut self.month.dues);
        glide(&mut self.year.mending, &mut self.month.mending);
        glide(&mut self.year.lenders, &mut self.month.lenders);
        glide(&mut self.year.own, &mut self.month.own);
        glide(&mut self.year.gave, &mut self.month.gave);
        glide(&mut self.year.home, &mut self.month.home);
        glide(&mut self.year.table, &mut self.month.table);
    }
    /// Pounds a year left over, for lenders and owners together, when the hours of those owners are paid who work there themselves.
    pub fn earns(&self) -> f64 { self.year.sales - self.year.goods - self.year.wages - self.year.own - self.year.table - self.year.dues - self.year.mending }
}

// ---------------------------------------------------------------- short lists

/// How much of one thing stands in a short list.
pub fn of<I: Copy + PartialEq>(list: &[(I, f64)], what: I) -> f64 {
    list.iter().filter(|x| x.0 == what).map(|x| x.1).sum()
}
pub fn put<I: Copy + PartialEq>(list: &mut Vec<(I, f64)>, what: I, n: f64) {
    match list.iter_mut().find(|x| x.0 == what) {
        Some(x) => x.1 += n,
        None => list.push((what, n)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shelf(drawn: f64, drawing: f64) -> Shelf {
        Shelf { good: GoodId(0), ware: WareId(0), weekday: 0, made: false, ask: Price(0), tag: Price(0), cost: 0.0, flow: 0.0, need: 0.0, offered: 0.0, sold: 0.0, last: Day(0), drawn, drawing, owed: 0.0, usual: 0.0, bidding: false, vain: 0, short: Default::default(), hurt: 1.0 }
    }

    /// Milk that was bought last night is drawn this morning before the cheese is begun: it is in the vat for it, and gone in the evening.
    #[test]
    fn what_is_on_its_way_to_the_vat_is_in_it() {
        let mut s = shelf(2.0, 10.0);
        assert_eq!(s.in_vat(), 12.0);
        s.drawn -= 12.0;
        assert_eq!(s.in_vat(), 0.0);
        s.is_out(1.0);
        assert_eq!((s.drawn, s.drawing), (0.0, 0.0));
    }

    /// What a run has asked for is in no vat, and once the books have answered nothing of it is left on the slate.
    #[test]
    fn what_a_run_asked_for_is_nobody_elses() {
        let mut s = shelf(0.0, 0.0);
        s.asks_for(3.0);
        assert_eq!((s.in_vat(), s.drawing), (0.0, 3.0));
        s.is_out(1.0);
        assert_eq!((s.drawn, s.drawing), (0.0, 0.0));
    }
}
