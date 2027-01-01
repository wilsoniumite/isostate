//! One project: what it still needs, who pays, who is at work on it, and its days from the
//! first coin to the last nail. A cottage and a canal go through the same days.
//!
//! What could make building swing, and the cause that keeps it calm:
//!
//! * Everybody buying at once: needs are spread over the weeks of the work, each good is
//!   bought on its own market day, and stock is laid in when it is cheap (`buying.rs`).
//! * Hands standing idle on borrowed coin: nobody is hired before the goods for their work
//!   lie in the yard.
//! * Half-built walls everywhere: nothing is begun before half a year of it is covered.
//! * Waiting for ever for one good: after some weeks the bill is drawn up again at the
//!   prices of the day, and what could be of brick is now of stone.
//! * Standing still for a machine that nobody has: what machines use up is hired where they
//!   are to be had, and elsewhere the same work is done by hand and takes longer.
//! * Stopping one wall short: what turns out dearer is shared by the lender and by whoever
//!   it is built for.
//! * The coin of a whole country lying on sites where nothing goes forward: whoever builds takes it home
//!   while his house waits for doors, and brings it again when they are there.

use crate::bill::{self, CRUMB, Stage, UNIT, put};
use crate::buying::{self, Buyer};
use crate::ground::{Ground, Stake};
use crate::stages::{Stages, Takes};
use crate::unforeseen::Unforeseen;
use crate::{given, in_hand, prices};
use base::*;
use board::{Look, Plan, ProjectState, ProjectWhat, Tray};
use cost::roll::{Goes, Roll};
use books::{BookAct, Pledge, Terms, Why};
use facts::{LoanKind, Ware};
use market::Habit;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

pub mod tag {
    //! What an answer is an answer to.
    pub const OPEN: u32 = 1;
    pub const OWN: u32 = 2;
    pub const USE: u32 = 3;
    pub const STREET: u32 = 4;
    pub const LINK: u32 = 5;
    pub const NODE: u32 = 6; // and 7
    /// Coin that goes home while the work stands still, and coin that comes again for it.
    pub const HOME: u32 = 8;
    pub const AGAIN: u32 = 10;
    pub const OTHER: u32 = 9;
    pub const STAKE: u32 = 1000;
    /// Water behind a dam, by the number of the dam among the stakes.
    pub const LAKE: u32 = 1_000_000;
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    /// Has asked for a purse and a yard.
    Opening,
    /// Gathers coin.
    Gathering,
    /// Waits for a court to say what somebody has to be paid.
    Court { until: Day },
    /// Has asked for its ground.
    Staking,
    Rising,
    Stopped,
    /// The last steps, a day each.
    Ending(u8),
}

/// How somebody who founds a line reckons with it. The work that comes of it is judged by
/// the same measure, or it would be founded by one and dropped by the other.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reckons {
    /// By how much a year they expect traffic to grow.
    pub grows: f64,
    /// What they and their lenders ask for waiting, taken together.
    pub patience: f64,
    /// Pounds a year that those who own it gain by it beside what it takes in: cheaper carting.
    pub beside: f64,
    /// What a kilometre more and a metre of climb more would cost all who go there, over all the years that are reckoned with, as whoever
    /// looked for the line put it to the surveyor. If it has to be looked for again it is the same line that is wanted.
    pub uses: [f64; 2],
}

/// How it ended, for the part to act on.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Over { Built, GivenUp(Said) }

/// A bill, part by part, in pounds: goods and trades with how much of each, the dearest first.
#[derive(Clone, Debug, Default)]
pub struct BillParts {
    pub ground: f64,
    /// Whom that goes to, by the sums of today and without the court: for fields, houses, and yards and ways; and the hectares of fields.
    pub clears: [f64; 3],
    pub fields_ha: f64,
    pub goods: Vec<(GoodId, f64, f64)>,
    pub hands: Vec<(TradeId, f64, f64)>,
    pub debts: f64,
    pub weeks: f64,
}

/// Something that is built along with the main thing: a station, a basin, the lake that
/// feeds a canal.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Also {
    pub build: BuildId,
    pub size: f64,
    pub plot: land::Plot,
    pub what: land::SiteUse,
    /// Which end of the line it stands at.
    pub end: Option<u8>,
    pub town: TownId,
    /// Its outline and its level when the water is in.
    pub lake: Option<(Ring, f32)>,
    /// Metres of pipe from the lake to those who drink of it.
    pub main_m: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub key: Key,
    pub plan: Plan,
    pub town: TownId,
    pub since: Day,
    pub phase: Phase,
    /// The day something was last asked for, or from which coin is what a work that stands still lacks; and the day the work last went forward.
    pub asked: Day,
    pub moved: Day,
    pub purse: Option<PurseId>,
    pub yard: Option<StoreId>,
    pub habit: Habit,
    /// By how much a year its owner expects what it brings to grow.
    pub grows: f64,
    /// Of a line that somebody looked for: [`Reckons::uses`]. Nought for any other.
    pub uses: [f64; 2],
    /// What it brings its owners a year beside what it takes in. No lender gets anything of that.
    pub beside: f64,

    pub stages: Stages,
    /// Shares of stages that are being done today, until the books say how much of it went.
    pub doing: Vec<(u32, f64)>,
    /// Hours paid for and not yet used.
    pub rested: Vec<(TradeId, f64)>,
    pub in_hand: in_hand::InHand,
    pub jobs: Roll,
    pub made_of: Vec<(String, facts::Made)>,
    /// What parts of it would rather be of, how much, and what one is worth to it. Nobody has
    /// that for sale, so it goes up without; but it asks for it.
    pub rather: Vec<(GoodId, f64, f64)>,

    pub ground: Ground,
    pub stakes: Vec<Stake>,
    pub also: Vec<Also>,
    /// Valleys that are still to be filled, by the stake of their dam.
    pub floods: Vec<(u32, Ring, f32)>,

    /// Pounds, as first drawn up; pounds a year to keep it; years it should last.
    pub bill: f64,
    pub upkeep: f64,
    pub years: f64,
    pub spent: Coin,
    /// What nobody knew when it was drawn up.
    pub unforeseen: Unforeseen,
    /// What its owner has put in so far.
    pub paid_in: Coin,
    /// And what of that its owner has taken home again while the work stood still. He owes it to the work.
    pub at_home: Coin,
    /// The day on which the work began.
    pub risen: Option<Day>,
    /// Since when its purse has been low.
    pub low_since: Option<Day>,
    pub used: Vec<(GoodId, f64)>,
    pub hours: f64,
    pub top_hands: f32,
    /// Interest and repayment in a week, as last looked up.
    pub debts: f64,
    /// Why it stands still, and whether its owner said so.
    pub why: Option<Said>,
    pub halted: bool,
    /// The last day on which somebody said that a law wants it, so that nobody asks whether it is worth its cost
    /// ([`board::Halt::Must`]).
    pub must: Option<Day>,

    // For a way
    pub nodes: [Option<NodeId>; 2],
    pub link: Option<LinkId>,
    /// All its links: where a line meets others it becomes several in a row.
    pub links: Vec<LinkId>,
    pub toll: [Price; 2],
    /// A link whose ford or ferry is given up when the bridge opens.
    pub instead_of: Option<LinkId>,
    /// Roads that were taken up for it because they lay where a lake is now, and the places
    /// between which each ran.
    pub cut: Vec<(LinkId, [NodeId; 2])>,

    pub over: Option<Over>,
    /// Its line on the board has to be written again tonight.
    pub fresh: bool,
}

/// What is the same today for all projects, of which there are tens of thousands: on whom it falls to
/// look at what they owe and to read their plan again, and which goods are to be had in a town.
pub struct Today { owes: Turns, reads: Turns, had: Vec<OnceLock<bool>>, goods: usize }

impl Today {
    pub fn of(look: &Look) -> Today {
        let goods = look.facts.goods.len();
        Today { owes: look.turns(28, "what it owes"), reads: look.turns(365, "read the plan again"), had: vec![OnceLock::new(); look.board.towns.len() * goods], goods }
    }
    /// The answer of [`cost::is_to_be_had`].
    fn has(&self, look: &Look, town: TownId, good: GoodId) -> bool {
        let ask = || cost::is_to_be_had(look, town, good);
        self.had.get(town.index() * self.goods + good.index()).map_or_else(ask, |had| *had.get_or_init(ask))
    }
}

/// What has to be looked at to see that a plan has nothing to do today, side by side for all of them. Each plan lies in a box of its own, and most
/// of those that wait for a lender, or stand still without a penny, do something on their weekday and on the day on which loans are made and
/// on no other. To open six thousand boxes for that and shut them again took as long as all that was done with what lay in them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nap {
    sleeps: bool,
    /// The days of a week on which there may be something to do, a bit for each: in any case, and if there is more in its purse than what is
    /// spoken for.
    days: u8,
    markets: u8,
    key: Key,
    purse: Option<PurseId>,
    spoken: f64,
}

impl Nap {
    pub fn sleeps(&self) -> bool { self.sleeps }
    /// Is there nothing for it to do today either?
    pub fn goes_on(&self, look: &Look, today: &Today) -> bool {
        let today_in = |days: u8| days >> look.day.of_week() & 1 == 1;
        self.sleeps && !today_in(self.days) && !today.owes.is(self.key) && !today.reads.is(self.key)
            && (!today_in(self.markets) || self.purse.is_none_or(|p| look.books.can_pay(p).to_f64() <= self.spoken))
    }
}

/// Weeks of work that lie in a yard and are more than anybody there could be waiting for.
const IDLE_FOR: f64 = 4.0;

/// A day of a week: for less work than that nobody comes.
const LEAST_WEEKS: f64 = 0.2;

impl Project {
    pub fn party(&self) -> Party { Party::Project(self.id) }
    pub fn is_weekday(&self, day: Day) -> bool { day.of_week() as u64 == self.key.0 % 7 }
    pub fn patience(&self) -> f64 { self.habit.patience.max(0.01) }

    /// Does whoever pays look for a return, or want the thing for itself?
    pub fn for_all(&self) -> bool { matches!(self.plan.for_whom, Party::Council(_) | Party::State) }

    // ------------------------------------------------------------ what is left

    pub fn weeks_left(&self) -> f64 { self.stages.weeks_left() }

    pub fn is_done(&self) -> bool { self.stages.iter().all(Stage::is_done) }

    /// By how much of its whole work, weeks being the measure.
    pub fn share_done(&self) -> f64 {
        let (all, rest) = self.stages.iter().fold((0.0, 0.0), |(a, r), s| (a + s.weeks, r + s.weeks * (1.0 - s.done).max(0.0)));
        if all <= 0.0 { 1.0 } else { 1.0 - rest / all }
    }

    /// Would anybody see that something was begun there?
    pub fn has_walls(&self) -> bool { self.share_done() > board::A_WALL as f64 }

    /// Pounds that the work of the next so many weeks will take, beyond what lies in the
    /// yard. A good that nobody can price is left out: it cannot be paid for either.
    pub fn takes(&self, look: &Look, weeks: f64) -> f64 { self.stages.takes(weeks, |takes| self.costs(look, takes)) }
    fn costs(&self, look: &Look, takes: &Takes) -> f64 {
        let bought: f64 = takes
            .goods
            .iter()
            .chain(&look.facts.kit_worn(&takes.hours))
            .map(|(g, n)| {
                let has = self.yard.map_or(0.0, |y| look.books.has(y, *g).to_f64());
                let short = (n - has).max(0.0);
                if short > 0.0 { prices::good(look, self.town, *g).unwrap_or(0.0) * short } else { 0.0 }
            })
            .sum();
        let paid: f64 = cost::wages(look, self.town, |of| takes.hours.iter().map(|(t, h)| of(*t) * h).sum());
        bought + paid + self.debts * takes.weeks.min(self.weeks_left())
    }

    /// What has to be in the purse before anybody begins: the ground, and the first half year
    /// of the work or all of it if it is shorter.
    pub fn to_begin(&self, look: &Look) -> f64 {
        self.ground.pays * (1.0 + self.ground.costs) + self.takes(look, look.given(&given::COVERED))
    }

    /// Everything still to be paid, whatever has been spent already.
    pub fn still_to_pay(&self, look: &Look) -> f64 {
        let ground = if self.ground.is_had { 0.0 } else { self.ground.pays };
        ground + self.takes(look, f64::MAX) + self.arrears(look)
    }

    /// What is still to be paid, part by part: the ground with what a court takes, every good with how much of
    /// it is not in the yard yet, every trade with its hours, and what is owed meanwhile. For whoever asks why a bill
    /// is as long as it is.
    pub fn bill_in_parts(&self, look: &Look) -> BillParts {
        let takes = self.stages.takes_in(f64::MAX);
        let kit = look.facts.kit_worn(&takes.hours);
        let goods = takes.goods.iter().chain(&kit).filter_map(|(g, n)| {
            let short = (n - self.yard.map_or(0.0, |y| look.books.has(y, *g).to_f64())).max(0.0);
            (short > 0.0).then(|| (*g, short, prices::good(look, self.town, *g).unwrap_or(0.0) * short))
        });
        let mut goods: Vec<(GoodId, f64, f64)> = goods.collect();
        goods.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        let mut hands: Vec<(TradeId, f64, f64)> = takes.hours.iter().map(|(t, h)| (*t, *h, cost::wages(look, self.town, |of| of(*t) * h))).collect();
        hands.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        let (mut clears, mut fields_ha) = ([0.0; 3], 0.0);
        for w in &self.ground.works {
            for c in &w.clears {
                let one = land::GroundWork { clears: vec![c.clone()], ..w.clone() };
                let takes = cost::clearing_for(look, self.town, &one, self.plan.for_whom, false).or_else(|| cost::clearing_for(look, self.town, &one, self.plan.for_whom, true)).unwrap_or(0.0);
                match c {
                    land::Clears::Field { m2, .. } => { clears[0] += takes; fields_ha += *m2 as f64 / 10_000.0; }
                    land::Clears::Houses { .. } => clears[1] += takes,
                    land::Clears::Site(_) => clears[2] += takes,
                }
            }
        }
        BillParts { clears, fields_ha, ground: if self.ground.is_had { 0.0 } else { self.ground.pays * (1.0 + self.ground.costs) }, goods, hands, debts: self.debts * self.weeks_left(), weeks: self.weeks_left() }
    }

    /// The yearly return on what is still to be paid. The nearer the end, the more of it:
    /// so whoever has nearly finished outbids whoever only has a plan.
    pub fn return_on_rest(&self, look: &Look) -> f64 {
        let rest = self.still_to_pay(look).max(1.0);
        if self.plan.a_year.is_some() {
            self.hope().earns_on(rest)
        } else {
            // Wanted for itself: worth a year's waiting on what it was reckoned at.
            look.given(&cost::WAITING) * (self.bill / rest).max(1.0)
        }
    }

    /// The dearest loan it can bear. The last pound earns the whole house, but its interest has to
    /// come out of the same rent as that on all the pounds before it. So it is held against
    /// everything that will be owed when the house stands, twice, and the lower answer holds:
    /// what the house earns on all of that, and what may be added to it before it is more than
    /// the house will be worth. For the lender adds his interest to the debt, month by month and
    /// interest on interest, until the house stands, and since nobody knows how long that will
    /// be, a year of it is reckoned at least. And never more than `gives`, which is what he would
    /// give for coin if he could bear anything. What the house earns is in what coin buys, and the loan is in coin.
    fn bears_a_year(&self, look: &Look, rest: f64, gives: f64) -> f64 {
        let all = (self.debts(look) + rest).max(1.0);
        let months = 12.0 * (self.weeks_left() / rate::WEEKS_IN_YEAR).max(1.0);
        let grows_to_worth = 12.0 * (maths::pow((self.worth() / all).max(1.0), 1.0 / months) - 1.0);
        let most = grows_to_worth.min(gives);
        let bears = if self.plan.a_year.is_some() { self.hope().earns_or(all, most - cost::dearer(look)) } else { look.given(&cost::WAITING) * (self.bill / all).max(1.0) };
        cost::in_coin(look, bears).min(most)
    }

    fn hope(&self) -> cost::Hope {
        cost::Hope { a_year: ByYear::of(self.brings()), grows: self.grows, years: self.years, wait: self.weeks_left() / rate::WEEKS_IN_YEAR, scrap: 0.0, patience: self.patience() }
    }

    /// What it should bring in a year, by what the asker reckoned.
    fn brings(&self) -> f64 { self.plan.a_year.to_f64().0 }

    /// The same to those who own it and live along it. They finish what would be dropped by anybody
    /// who has nothing of it but the tolls.
    pub fn worth_to_owners(&self) -> f64 {
        if self.beside <= 0.0 || self.plan.a_year.is_none() { return self.worth(); }
        cost::Hope { a_year: ByYear::of(self.brings() + self.beside), ..self.hope() }.worth()
    }

    /// What it is worth to whoever pays, once done.
    pub fn worth(&self) -> f64 {
        if self.plan.a_year.is_some() {
            self.hope().worth()
        } else {
            // Nobody but the asker can say. They thought it worth its price, and somewhat
            // more, or they would not have asked.
            self.plan.cost.to_f64().max(self.bill) * (1.0 + self.patience() * 2.0)
        }
    }

    /// What a week of standing still costs: a week of what it would bring, and a week's
    /// waiting on what has been laid out.
    fn week_lost(&self) -> f64 {
        let brings = if self.plan.a_year.is_some() { self.brings() } else { self.bill * self.patience() };
        (brings + self.spent.to_f64() * self.patience()) / rate::WEEKS_IN_YEAR
    }

    // ------------------------------------------------------------ its days

    /// Its first acts: a purse and a yard.
    pub fn ask_for_purse(&mut self, day: Day, tray: &mut Tray) {
        tray.book(self.party(), tag::OPEN, BookAct::Open { owner: self.party(), town: self.town });
        self.asked = day;
    }

    /// Everything it does of its own accord on one day. Whoever gives it something to do on yet another day says so in [`Project::nap`], or it
    /// will be asleep.
    pub fn act(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        if !prices::stands(look, self.town) { return; }
        if self.is_weekday(look.day) {
            let me = self.party();
            self.jobs.as_agreed(look.books, me, look.day);
            self.debts = self.debts_a_week(look);
        }
        if !matches!(self.phase, Phase::Ending(_)) && today.owes.is(self.key) { self.count_debts(look); }
        match self.phase {
            Phase::Opening => {
                if self.purse.is_some() && self.yard.is_some() {
                    self.phase = Phase::Gathering;
                } else if look.day - self.asked > 4 {
                    self.ask_for_purse(look.day, tray);
                }
            }
            Phase::Gathering if self.ground.elsewhere.is_some() => {
                if look.day > self.asked { if let Some(why) = self.ground.elsewhere.take() { self.find_elsewhere(look, tray, why); } }
            }
            Phase::Gathering => {
                if today.reads.is(self.key) { self.read_again(look, tray); }
                if self.over.is_none() { self.gather(look, today, tray); }
            }
            Phase::Court { until } => {
                if look.day >= until || self.ground.may_force { self.after_the_court(look, tray); }
            }
            Phase::Staking => self.stake_again(look, tray),
            Phase::Rising | Phase::Stopped => {
                if today.reads.is(self.key) { self.read_again(look, tray); }
                if self.over.is_none() && !self.halted { self.go_on(look, tray); }
                if self.halted && self.over.is_none() && self.is_weekday(look.day) && let Some(purse) = self.purse { self.takes_home(look, tray, purse, self.keeps_by(look)); }
            }
            Phase::Ending(step) => self.end_step(look, tray, step),
        }
    }

    /// Whether it can sleep from tonight, by what it does on its days ([`Project::gather`], [`Project::go_on`]). Not while somebody
    /// has still to be told of it.
    pub fn nap(&self, look: &Look) -> Nap {
        let purse = match self.phase {
            Phase::Gathering if self.ground.elsewhere.is_none() => None,
            // On its first day it writes down that it has begun.
            Phase::Rising | Phase::Stopped if self.halted || self.risen.is_some() => self.purse.filter(|_| !self.halted),
            _ => return Nap::default(),
        };
        if self.over.is_some() || self.fresh { return Nap::default(); }
        let days = 1 << (self.key.0 % 7) | 1 << look.market_day(self.town, look.facts.ware(Ware::Loan(self.loan().0))) | self.orders_on(look);
        // Whoever would rather have something else asks for it every day ([`Project::ask_round`]).
        let markets = if purse.is_none() { 0 } else if self.asks_round() { !0 } else { self.stages.market_days(look, self.town) };
        Nap { sleeps: true, days, markets, key: self.key, purse, spoken: 2.0 * self.wages_a_week() }
    }

    /// For the lines of old, which are laid on one evening: what was asked for was asked for a day sooner,
    /// and no court sits any more.
    pub fn time_goes_by(&mut self, today: Day) {
        self.asked = self.asked - 1;
        if let Phase::Court { until } = &mut self.phase { *until = today; }
    }

    /// Coin first. Whoever puts up all of it begins at once.
    fn gather(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        // What was promised is on its way from the asker's purse on the first days.
        if look.day - self.asked < 2 { return; }
        // It adds up its bill on the days on which it could do something about it. On the market day of what it waits for it only orders that.
        let adds_up = self.is_weekday(look.day) || self.is_loan_day(look);
        if !adds_up && self.orders_on(look) >> look.day.of_week() & 1 == 0 { return; }
        // What can be made in one way only, of something that nobody has, is ordered before anybody
        // breaks ground. The walls would stand in the rain until somebody makes it.
        let nowhere = self.nowhere(look, today);
        if let Some((good, ..)) = nowhere.first() {
            if look.day.years_since(self.since) > look.given(&given::ORDER_WAITS) {
                self.over = Some(Over::GivenUp(Said::new("building.stopped.no_good").with(Arg::Good(*good))));
                return;
            }
            self.why = Some(Said::new("building.stopped.no_good").with(Arg::Good(*good)));
            let coin = look.books.can_pay(purse).to_f64();
            if let Some(by) = self.buyer() { buying::wishes(look, tray, &by, &nowhere, coin); }
            // To buy that one thing with as soon as somebody has it. The rest can wait elsewhere.
            if self.is_weekday(look.day) { self.takes_home(look, tray, purse, nowhere[0].1 * nowhere[0].2); }
            return;
        }
        if !adds_up { return; }
        self.why = None;
        let needs = self.to_begin(look);
        let has = look.books.can_pay(purse).to_f64();
        let at_home = self.has_at_home(look).to_f64();
        if has >= needs * 0.99 {
            self.go_to_the_ground(look, tray);
        } else if has + at_home >= needs * 0.99 {
            if self.is_weekday(look.day) { self.brings_again(look, tray, purse, needs - has); }
        } else {
            self.open_the_plans(look, tray);
            let short = needs - has - at_home;
            self.borrow(look, tray, short);
            if self.is_weekday(look.day) {
                self.add_to_it(look, tray, purse, short);
                // And until a lender comes what he has put together lies better at home. What was lent already stays.
                if self.debts(look) <= 0.0 { self.takes_home(look, tray, purse, 0.0); }
            }
        }
    }

    /// The weekdays on which a plan that waits for something that nobody has orders it, a bit for each: those on which its goods are sold. Until 1 January 2027 it
    /// looked only on its own weekday and on the one for loans, so that three plans in four never told anybody that the thing was wanted.
    fn orders_on(&self, look: &Look) -> u8 {
        let waits = self.phase == Phase::Gathering && self.why.as_ref().is_some_and(|w| w.word == Word::new("building.stopped.no_good"));
        if waits { self.stages.sold_on(look, self.town) } else { 0 }
    }

    /// No lender has come for a month. What was put together lies idle meanwhile, and whoever wants the
    /// thing adds to it what he can spare, once a month, until it can begin. A company asks those who own
    /// it (`Building::ask_again`).
    fn add_to_it(&mut self, look: &Look, tray: &mut Tray, purse: PurseId, short: f64) {
        const MONTH: i32 = 28;
        let since = *self.low_since.get_or_insert(look.day);
        if look.day - since < MONTH || self.plan.purse == purse || matches!(self.plan.for_whom, Party::Project(_)) { return; }
        let theirs = self.owner_spares(look);
        let most = Coin::from_f64(short).min(theirs);
        self.low_since = Some(look.day);
        if most.is_some() { tray.book(self.party(), tag::OWN, BookAct::Pay { from: self.plan.purse, to: purse, most, why: Why::Founded }); }
    }

    /// What whoever it is built for can put into it today. A family that goes hungry orders no house, and pays for none that is begun:
    /// old people once gave 22 pounds for theirs in a week in which three would have fed them, and the parish came
    /// too late, for on each of those days they had had some coin.
    fn owner_spares(&self, look: &Look) -> Coin {
        let hungry = matches!(look.books.get_purse(self.plan.purse).map(|p| p.owner), Some(Party::Group(g)) if look.board.groups.get(g).is_some_and(|g| g.hungry_months > 0.0));
        if hungry { Coin::NONE } else { look.books.can_pay(self.plan.purse).share(look.given(&given::OWNER_SPARES)) }
    }

    /// Does it wait for somebody to lend what its owner had not?
    pub fn wants_coin(&self) -> bool { self.over.is_none() && self.phase == Phase::Gathering && self.low_since.is_some() }

    /// Goods without which the work would stop, which it has not got and nobody here sells, brings or could make in
    /// time: how much of each, and what it would give for one. That is the usual price and a little, and
    /// more the longer it has waited, or no joiner would hear that his doors are wanted: a share of what the weeks have cost for
    /// which it has waited, and never so much that the house would be worth less than it costs.
    fn nowhere(&self, look: &Look, today: &Today) -> Vec<(GoodId, f64, f64)> {
        let far: Vec<(GoodId, f64)> = self.still_lacks(look).into_iter().filter(|(g, _)| !today.has(look, self.town, *g)).collect();
        if far.is_empty() { return Vec::new(); }
        let waited = (look.day - self.moved.max(self.since)) as f64 / 7.0;
        let over = (self.week_lost() * waited).min((self.worth_to_owners() - self.still_to_pay(look)) / 2.0).max(0.0) / far.len() as f64;
        far.into_iter().filter_map(|(g, n)| Some((g, n, prices::good(look, self.town, g)? * (1.0 + look.given(&given::HAGGLES)) + over / n))).collect()
    }

    fn borrow(&self, look: &Look, tray: &mut Tray, now: f64) {
        // Nobody reckons how much and at what rate on a day on which there is nobody to ask.
        if !self.is_loan_day(look) { return; }
        let Some(by) = self.buyer() else { return };
        let has = look.books.can_pay(by.purse).to_f64();
        let ahead = |weeks: f64| (self.takes(look, weeks) - has).max(0.0);
        let covered = look.given(&given::COVERED);
        let soon = [now.max(ahead(covered * 0.5)), now.max(ahead(covered)), now.max(ahead(covered * 2.0))];
        let (kind, pledge) = self.loan();
        let rest = self.still_to_pay(look);
        let days = self.pays_back_in(rest);
        let top = self.bears_a_year(look, rest, self.gives_for_coin(look, kind, soon[1], days));
        buying::coin(look, tray, &by, kind, pledge, soon, top, days);
    }

    /// The dearest loan it would take, which is another thing than the dearest it could bear.
    /// Whoever builds asks round what others lend at, and gives that, a little more for not having
    /// to haggle, and what a week of standing still would cost, spread over the years of the
    /// loan. By next week some other lender may have coin.
    fn gives_for_coin(&self, look: &Look, kind: LoanKind, coin: f64, days: i32) -> f64 {
        let ware = look.facts.ware(Ware::Loan(kind));
        let others = cost::lends_at(look, self.town, kind);
        let seen = self.habit.expects(&look.board.seen(self.town, ware), others.map(Price::from_f64)).map(Price::to_f64);
        // Where nobody lends and nobody ever did, what people ask for waiting.
        let usual = seen.into_iter().chain(others).reduce(f64::min).unwrap_or_else(|| cost::in_coin(look, self.patience()));
        let years = (days as f64 / rate::YEAR).max(1.0);
        usual * (1.0 + look.given(&given::HAGGLES)) + self.week_lost() / (coin.max(1.0) * years)
    }

    /// Days until it could have paid back all of it: the building and the years in which
    /// two thirds of what it brings go to the lender.
    fn pays_back_in(&self, rest: f64) -> i32 {
        let brings = self.brings() * 2.0 / 3.0;
        let years = if brings > 0.0 { rest / brings } else { self.years / 2.0 };
        ((self.weeks_left() / rate::WEEKS_IN_YEAR + years.min(self.years)) * rate::YEAR) as i32
    }

    fn buyer(&self) -> Option<Buyer<'_>> {
        Some(Buyer { party: self.party(), town: self.town, purse: self.purse?, yard: self.yard?, habit: &self.habit })
    }

    /// Also while the coin is still being gathered or the ground staked: whoever owes more than his
    /// house will ever be worth cannot go on. (A bank stops counting interest on such a debt of
    /// its own accord; other lenders would add it for ever while the house stands still.)
    fn count_debts(&mut self, look: &Look) {
        let owes = self.debts(look);
        if self.is_ordered(look) { self.sets_aside(owes / self.worth().max(1e-9)); }
        if self.over.is_none() && owes > self.worth() {
            self.over = Some(Over::GivenUp(Said::new("building.why.owes_too_much").with(Arg::Coin(Coin::from_f64(owes)))));
        }
    }

    /// Everything it has borrowed and not paid back, with the interest on it.
    pub(crate) fn debts(&self, look: &Look) -> f64 {
        look.books.owes(self.party()).into_iter().map(|d| if let Terms::Loan { owed, .. } = look.books.deal(d).terms { owed.to_f64() } else { 0.0 }).sum()
    }

    /// What it owes its lenders since the last days on which they were to be paid. The books take
    /// that out of its purse before it can buy a nail, so whoever gives coin to go on has to give
    /// this too.
    fn arrears(&self, look: &Look) -> f64 { look.books.owes(self.party()).into_iter().map(|d| look.books.deal(d).behind.to_f64()).sum() }

    /// Interest and repayment, by the promises that stand.
    fn debts_a_week(&self, look: &Look) -> f64 {
        look.books
            .owes(self.party())
            .into_iter()
            .map(|d| look.books.deal(d))
            // While it rises its lender adds the interest to the debt and asks for nothing.
            .filter(|d| matches!(d.terms, Terms::Loan { .. }) && d.until.is_some())
            .map(|d| d.a_year().0 / rate::WEEKS_IN_YEAR)
            .sum()
    }

    fn wages_a_week(&self) -> f64 { self.jobs.a_day() * prices::WEEK_DAYS }

    /// Have the builders got the machines that their bill was reckoned with? Where nobody
    /// sells one there is none to hire; where somebody does, they have it as far as what it
    /// uses up in a week lies in the yard.
    fn look_at_machines(&mut self, look: &Look) {
        let Some(yard) = self.yard else { return };
        let town = self.town;
        let sold = |g: GoodId| prices::line(look, town, look.facts.ware(Ware::Good(g))).is_some_and(|w| w.price.is_some() || w.offered.is_some());
        // The stage at hand, and the one that can be begun beside it, at each place.
        let mut at_hands = vec![2; self.stages.places()];
        let mut lacks: Vec<f64> = self.stages.iter().map(|s| s.lacks).collect();
        for (s, lacks) in self.stages.iter().zip(&mut lacks).filter(|(s, _)| !s.is_done()) {
            let at_hand = &mut at_hands[s.place as usize];
            let week = (1.0 - s.done).min(1.0 / s.weeks.max(1.0));
            let there = s
                .wear
                .iter()
                // No digger stands still because its horses have no shoes.
                .filter(|w| !look.facts.is_kit(w.0))
                .map(|(g, n)| {
                    let has = look.books.has(yard, *g);
                    if has.is_none() && !sold(*g) { return 0.0; }
                    if *at_hand == 0 { 1.0 } else { ((has.to_f64() + UNIT) / (n * week).max(UNIT)).min(1.0) }
                })
                .fold(1.0, f64::min);
            *lacks = 1.0 - there;
            if *at_hand > 0 { *at_hand -= 1; }
        }
        // Mostly they are where they were a week ago, and then what follows from it stands.
        if self.stages.iter().zip(&lacks).any(|(s, l)| s.lacks != *l) { for (s, l) in self.stages.change().iter_mut().zip(lacks) { s.lacks = l; } }
    }

    /// Weeks of work that the goods in the yard allow at each place, up to so many: through the stages in
    /// their order, as far as the first good that gives out. Which one that is, and whether a stage at
    /// hand can be finished before it does.
    fn yard_allows(&self, look: &Look, weeks: f64) -> (Vec<f64>, Option<GoodId>, bool) {
        let mut allows = vec![0.0; self.stages.places()];
        let Some(yard) = self.yard else { return (allows, None, false) };
        let (mut gives_out, mut finishes) = (None, false);
        let mut has: Vec<(GoodId, f64)> = Vec::new();
        for (place, allows) in allows.iter_mut().enumerate() {
            let mut first = true;
            for stage in self.stages.iter().filter(|s| s.place as usize == place && !s.is_done()) {
                let rest = 1.0 - stage.done;
                let mut share: f64 = 1.0;
                let mut lacks = None;
                for (g, n) in &stage.goods {
                    if !has.iter().any(|h| h.0 == *g) { has.push((*g, look.books.has(yard, *g).to_f64())); }
                    // Less than can be sold is nobody's reason to stand still.
                    let there = has.iter().find(|h| h.0 == *g).map_or(0.0, |h| h.1.max(0.0)) + UNIT.max(n * CRUMB);
                    if there / (n * rest) < share { (share, lacks) = (there / (n * rest), Some(*g)); }
                }
                for (g, n) in &stage.goods { put(&mut has, *g, -n * rest * share); }
                *allows += stage.weeks * rest * share;
                finishes |= std::mem::take(&mut first) && share >= 1.0;
                gives_out = gives_out.or(lacks);
                if share < 1.0 || *allows >= weeks { break; }
            }
            *allows = allows.min(weeks);
        }
        (allows, gives_out, finishes)
    }

    /// The kind of loan it can ask for, and against what.
    fn loan(&self) -> (LoanKind, Pledge) {
        if self.for_all() {
            // What taxes stand for.
            (LoanKind::Safe, Pledge::Taxes)
        } else if matches!(self.plan.what, ProjectWhat::Homes { .. } | ProjectWhat::Farmhouse { .. } | ProjectWhat::Ground { .. }) {
            // As good as sold: walls with rooms in them, drained land.
            (LoanKind::Safe, Pledge::Project(self.id))
        } else {
            (LoanKind::Venture, Pledge::Project(self.id))
        }
    }

    fn is_loan_day(&self, look: &Look) -> bool { look.meets(self.town, look.facts.ware(Ware::Loan(self.loan().0))) }

    /// A day of the work itself: buying, hiring, borrowing, and once a week building.
    fn go_on(&mut self, look: &Look, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        self.risen.get_or_insert(look.day);
        if self.is_weekday(look.day) { self.look_at_machines(look); }
        let has = look.books.can_pay(purse).to_f64();
        let wages = self.wages_a_week();
        // Wages for a fortnight and debts for a month are spoken for. But whoever can finish with what
        // he has does so before he pays his lender, who gets nothing from a line that is not open.
        // Where nothing is left beside the wages nobody has to add that up.
        let lender = if self.debts <= 0.0 || has <= 2.0 * wages || has >= self.still_to_pay(look) * 0.99 { 0.0 } else { 4.0 * self.debts };
        let free = (has - 2.0 * wages - lender).max(0.0);
        // A week of standing still costs so much, and whoever has waited long in vain has to expect
        // to wait as long again. So a price that has risen for good is refused for some weeks and
        // then paid.
        let waited = ((look.day - self.moved) as f64 / 7.0).max(1.0);
        let lost = self.week_lost() * waited;

        if let Some(by) = self.buyer().filter(|_| free > 0.0) {
            buying::goods(look, tray, &by, self.stages.needs_today(look, self.town), free, lost);
            if self.is_weekday(look.day) { buying::sends(look, tray, &by, self.stages.needs(look, self.town), free, lost); }
        }
        if free > 0.0 { self.ask_round(look, tray, free); }

        // Hands for a week, and for no more than the goods will keep busy: goods for the week that is paid for already, and for the one after it.
        let (at_each, _, finishes) = if free > 0.0 && self.stages.hires_today(look, self.town) { self.yard_allows(look, 2.5) } else { (Vec::new(), None, false) };
        let weeks = at_each.iter().copied().fold(0.0, f64::max);
        // Nobody is taken on for less than a day's work, unless it is all there is left to do of
        // the stage at hand. Were it left undone, nothing after it could begin.
        if weeks > 0.0 && (weeks > LEAST_WEEKS || finishes) && free > 0.0 {
            let hours = prices::WEEK_DAYS;
            let mut wants: Vec<(TradeId, f64, f64)> = Vec::new();
            let takes = self.stages.hours_soon(at_each);
            // Who is in his pay, and whoever has been paid and will still be there when all that lies in the yard is laid but for this week's work. Until 30 December 2026 those were not
            // counted: a shaft with a week's pay standing idle on it, for want of props, went to market and took on three hundred men more.
            let hired = |t: TradeId| {
                let beyond = takes.iter().filter(|x| x.0 == t).map(|x| x.1 * (1.0 - 1.0 / weeks.max(1.0))).sum::<f64>();
                self.jobs.hours_after(t, look.day + 6) * hours + (self.rested_of(t) - beyond).max(0.0)
            };
            for (t, h) in &takes {
                let week = h / weeks.max(1.0);
                wants.push((*t, (week - hired(*t)).max(0.0), week));
            }
            self.make_shift(look, &mut wants, &hired);
            if let Some(by) = self.buyer() { buying::hands(look, tray, &by, &wants, free, lost, look.luck(self.key, "how long hired")); }
        }

        let borrows = self.is_loan_day(look);
        if self.weeks_left() > 0.0 && (borrows || self.is_weekday(look.day)) {
            let short = self.keeps_by(look) - has;
            if short <= 0.0 { self.low_since = None; }
            // While it waits for something that nobody sells, coin is not what it lacks.
            let on_sale = |w: &Said| w.args.iter().any(|a| matches!(a, Arg::Good(g) if cost::is_to_be_had(look, self.town, *g)));
            let waits = short > 0.0 && self.phase == Phase::Stopped && self.why.as_ref().is_some_and(|w| w.word != Word::new("building.stopped.no_coin") && !on_sale(w));
            if short > 0.0 && borrows && !waits { self.borrow(look, tray, short); }
            if short > 0.0 && self.is_weekday(look.day) && !waits {
                if self.at_home.is_some() { self.brings_again(look, tray, purse, short); } else { self.ask_the_owner(look, tray, purse, has); }
            }
        }

        if self.is_weekday(look.day) {
            self.build(look, tray);
            self.judge(look, tray);
            let keeps = self.keeps_by(look);
            self.takes_home(look, tray, purse, keeps);
        }
    }

    /// Pounds that it keeps by it: for the work of eight weeks at the pace at which it has really gone, and never for less than a fortnight's. A
    /// house that has been a year over the work of a month will not need the coin for the rest of it by next Friday.
    fn keeps_by(&self, look: &Look) -> f64 {
        if self.halted { return self.arrears(look); }
        let ahead = look.given(&given::RUNS_LOW);
        let gone = self.risen.map_or(0.0, |d| (look.day - d) as f64 / 7.0);
        let all: f64 = self.stages.iter().map(|s| s.weeks).sum();
        let pace = ((all * self.share_done() + ahead) / (gone + ahead)).min(1.0);
        // It is another while each week, so nobody will ask for the same again.
        self.costs(look, &self.stages.takes_in(2.0 + (ahead - 2.0).max(0.0) * pace)) + self.arrears(look)
    }

    /// Whoever builds pays as the work goes forward. What waits on the site for boards that nobody has is of no use there, and he has
    /// better things to do with it: he pays back what was lent, for that costs him interest, and takes the others home until they
    /// are wanted ([`Project::brings_again`]).
    ///
    /// From 1900 on, 7,400 building sites held two thirds of all the coin of a country by the end of the second year, nine in ten of them without
    /// a hand at work, for want of boards and pipes. Nobody else had any left to buy with: the corn lay in the barns at a third of its
    /// price, and whoever had made anything but corn went hungry beside it.
    ///
    /// A works that is still being built has nothing but this to do, nor has a company, and its coin stays where its owners have put it: until some of it has lain there for a whole year
    /// and nothing was bought with it. Then its firm has that back, and with it whoever owns the firm. On Stella's planet a seventh of all coin lay on such sites by 1780, most of it for years.
    fn takes_home(&mut self, look: &Look, tray: &mut Tray, purse: PurseId, keeps: f64) {
        const MONTH: i32 = 28;
        if self.plan.purse == purse { return; }
        // Once a month: some of it may be on its way.
        if (look.day - self.since) / 7 % (MONTH / 7) != MONTH / 7 - 1 { return; }
        let mut over = Coin::from_f64(look.books.can_pay(purse).to_f64() - keeps);
        // What a clerk has taken to a bank he took there because nobody had a use for it, and it lies as still as if it were in the chest. And where the work stands because
        // it is not worth its rest there is nothing to wait for: 74,000 pounds, a fifth of all the coin of a country, lay for five years with the bank of a canal of which a sixth was dug.
        let at_bank = look.books.can_pay(purse) - look.books.coin(purse);
        if matches!(self.plan.for_whom, Party::Works(_) | Party::Firm(_) | Party::Project(_)) && !self.halted { over = over.min(look.books.lay_still(purse, books::A_YEAR) + at_bank); }
        // Nobody walks across the town for less than a tenth of it.
        if over.to_f64() < 1.0f64.max(0.1 * keeps) { return; }
        let mut left = over;
        for id in look.books.owes(self.party()) {
            let deal = look.books.deal(id);
            let Terms::Loan { owed, .. } = deal.terms else { continue };
            let back = left.min(owed);
            if deal.ended.is_some() || !back.is_some() { continue; }
            tray.book(self.party(), tag::OTHER, BookAct::Settle { deal: id, coin: back });
            left -= back;
        }
        let theirs = left.min((self.paid_in - self.at_home).at_least_none());
        if !theirs.is_some() || look.books.get_purse(self.plan.purse).is_none() { return; }
        tray.book(self.party(), tag::HOME, BookAct::Pay { from: purse, to: self.plan.purse, most: theirs, why: Why::Moved });
    }

    /// What was taken home is wanted again.
    fn brings_again(&self, look: &Look, tray: &mut Tray, purse: PurseId, short: f64) {
        let most = Coin::from_f64(short).min(self.has_at_home(look));
        if most.is_some() { tray.book(self.party(), tag::AGAIN, BookAct::Pay { from: self.plan.purse, to: purse, most, why: Why::Founded }); }
    }

    /// Of what its owner took home, what he has still and could bring again. Not while he goes hungry.
    fn has_at_home(&self, look: &Look) -> Coin {
        if !self.at_home.is_some() || !self.owner_spares(look).is_some() { Coin::NONE } else { self.at_home.min(look.books.can_pay(self.plan.purse)) }
    }

    /// The purse has been low for a fortnight, and no lender has filled it. What a work
    /// turns out dearer is shared (design page 11): whoever it is built for puts in the
    /// owners' part of what is wanting, once a month at most and out of what they can spare.
    fn ask_the_owner(&mut self, look: &Look, tray: &mut Tray, purse: PurseId, has: f64) {
        const FORTNIGHT: i32 = 14;
        let since = *self.low_since.get_or_insert(look.day);
        if look.day - since < FORTNIGHT || self.plan.purse == purse { return; }
        let wanting = (self.still_to_pay(look) - has).max(0.0);
        let theirs = self.owner_spares(look);
        // The last crumb no lender troubles with, and half of a crumb every fortnight never ends.
        let crumb = wanting <= self.bill * look.given(&given::DEARER);
        let most = Coin::from_f64(wanting * if crumb { 1.0 } else { look.given(&given::OWNERS_PUT) }).min(theirs);
        if !most.is_some() { return; }
        tray.book(self.party(), tag::OWN, BookAct::Pay { from: self.plan.purse, to: purse, most, why: Why::Founded });
        self.low_since = Some(look.day + FORTNIGHT);
    }

    /// Where a trade is not to be had, or not for what others would cost, the hands that are most at hand do its work too, and
    /// need longer for it: common hands, where nobody else is at work there.
    fn make_shift(&self, look: &Look, wants: &mut Vec<(TradeId, f64, f64)>, hired: &dyn Fn(TradeId) -> f64) {
        let comes = |t: TradeId| {
            let stands = prices::line(look, self.town, look.facts.ware(Ware::Hours(t))).is_some_and(|w| w.offered.is_some());
            stands && cost::hiring::comes_for(look, self.town, t) <= buying::badly(look, self.town, t, wants)
        };
        let there: Vec<TradeId> = wants.iter().map(|w| w.0).chain(prices::common(look, self.town).map(|c| c.0)).filter(|t| comes(*t)).collect();
        let missing: f64 = wants.iter().filter(|w| !there.contains(&w.0)).map(|w| w.1).sum();
        if missing <= 0.0 { return; }
        let Some(most) = wants.iter().filter(|w| there.contains(&w.0)).max_by(|a, b| a.2.total_cmp(&b.2)).map(|w| w.0).or(there.first().copied()) else { return };
        if !wants.iter().any(|w| w.0 == most) { wants.push((most, 0.0, 0.0)); }
        let shift = look.given(&given::MAKESHIFT).max(0.05);
        // Of those who were taken on for it last week nobody is taken on twice.
        for w in wants.iter_mut().filter(|w| w.0 == most) {
            w.2 += missing / shift;
            w.1 = (w.2 - hired(most)).max(0.0);
        }
    }

    /// Hours of a trade that are paid for and not yet used.
    fn rested_of(&self, t: TradeId) -> f64 { self.rested.iter().filter(|r| r.0 == t).map(|r| r.1).sum() }

    /// Once a week those are paid off for whom nothing lies in the yard: whose hours would be left over, with those of the next week, when every load that is there is laid.
    /// What is wanting of one trade the others do, and need longer for it. They come again when there is something to lay.
    ///
    /// Until 30 December 2026 all stayed for the month for which they had been taken on. Of a hundred hours that were paid for on houses forty were lost.
    fn pays_off(&mut self, look: &Look, tray: &mut Tray) {
        if self.jobs.is_empty() { return; }
        let needs = self.stages.hours_soon(self.yard_allows(look, IDLE_FOR).0);
        let need = |t: TradeId| needs.iter().filter(|n| n.0 == t).map(|n| n.1).sum::<f64>();
        let mut has = self.rested.clone();
        self.jobs.iter().for_each(|p| put(&mut has, p.trade, p.hours * prices::WEEK_DAYS));
        let over: Vec<(TradeId, f64)> = has.iter().map(|(t, h)| (*t, (h - need(*t)).max(0.0).min(self.jobs.hours_of(*t) * prices::WEEK_DAYS))).collect();
        let all: f64 = over.iter().map(|o| o.1).sum();
        let there = |t: TradeId| has.iter().filter(|h| h.0 == t).map(|h| h.1).sum::<f64>();
        let stand_in = needs.iter().map(|(t, n)| (n - there(*t)).max(0.0)).sum::<f64>() / look.given(&given::MAKESHIFT).max(0.05);
        if all <= stand_in { return; }
        let me = self.party();
        let until = look.day + look.given(&given::HIRED_DAYS) as i32;
        for (t, h) in over {
            let goes = h * (1.0 - stand_in / all) / prices::WEEK_DAYS;
            if goes > 0.0 { self.jobs.fewer(t, goes, Goes::Cut { until }, |_| false, |act| tray.book(me, tag::OTHER, act)); }
        }
        self.fresh = true;
    }

    /// The week's work: as much of the stage at hand as goods and hours allow, and the
    /// beginning of the next one where there is room for both.
    fn build(&mut self, look: &Look, tray: &mut Tray) {
        let Some(yard) = self.yard else { return };
        if !self.doing.is_empty() { return; }
        self.pays_off(look, tray);
        let shift = look.given(&given::MAKESHIFT);
        let mut hours = self.rested.clone();
        self.in_hand.makes_do(look, &mut hours);
        let mut worked: Vec<(TradeId, f64)> = Vec::new();
        let mut left: Vec<(GoodId, f64)> = Vec::new();
        let (mut lays, mut wears): (Vec<(GoodId, f64)>, Vec<(GoodId, f64)>) = (Vec::new(), Vec::new());
        // Where the stage at hand is not far enough yet, what follows it there has to wait.
        let mut waits = vec![false; self.stages.places()];
        for (i, stage) in self.stages.iter().enumerate() {
            if stage.is_done() || waits[stage.place as usize] { continue; }
            let rest = 1.0 - stage.done;
            let mut share = rest;
            for (g, n) in &stage.goods {
                if !left.iter().any(|l| l.0 == *g) { left.push((*g, look.books.has(yard, *g).to_f64())); }
                // The last half gram cannot be bought, and is not missed.
                let there = left.iter().find(|l| l.0 == *g).map_or(0.0, |l| l.1.max(0.0)) + UNIT.max(n * CRUMB);
                share = share.min(there / n);
            }
            let needs = stage.hours_now();
            share = share_by_hours(&needs, &hours, share, shift);
            if share > 1e-6 {
                for (g, n) in &stage.goods {
                    if let Some(l) = left.iter_mut().find(|l| l.0 == *g) { l.1 -= n * share; }
                    put(&mut lays, *g, n * share);
                }
                stage.wear.iter().for_each(|(g, n)| put(&mut wears, *g, n * share * (1.0 - stage.lacks)));
                spend_hours(&mut hours, &needs, share, shift);
                needs.iter().for_each(|(t, h)| put(&mut worked, *t, h * share));
                self.doing.push((i as u32, share));
            }
            waits[stage.place as usize] = stage.done + share < look.given(&given::OVERLAPS);
        }
        let keeps = look.given(&given::IDLE_KEEPS);
        hours.iter_mut().for_each(|h| h.1 *= keeps);
        self.rested = hours;
        if self.doing.is_empty() { return; }
        self.in_hand.use_up(look, tray, Party::Project(self.id), yard, &worked);
        let there = |all: Vec<(GoodId, f64)>| all.into_iter().map(|(g, n)| (g, Amount::from_f64(n).min(look.books.has(yard, g)))).filter(|t| t.1.is_some()).collect::<Vec<(GoodId, Amount)>>();
        let (lays, wears) = (there(lays), there(wears));
        if lays.is_empty() {
            self.did(look, tray, 1.0);
        } else {
            tray.book(self.party(), tag::USE, BookAct::Run { store: yard, takes: lays, gives: Vec::new(), why: Why::Built, rest: books::Rest::Stands });
        }
        // What the machines burnt and the horses ate is in no wall, nor is the iron that came off a shovel. Each thing by itself: oats and coal do not need one another, and a run does only as
        // much of all as there is of the scarcest when the walls and the hands have had theirs.
        for one in wears { tray.book(self.party(), tag::OTHER, BookAct::Run { store: yard, takes: vec![one], gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::Usual }); }
    }

    /// The books have said which share of the week's goods really went in.
    pub fn did(&mut self, look: &Look, tray: &mut Tray, ran: f64) {
        for (i, share) in std::mem::take(&mut self.doing) {
            let share = share * ran;
            if share <= 0.0 { continue; }
            let Some(stage) = self.stages.change().get_mut(i as usize) else { continue };
            stage.done = (stage.done + share).min(1.0);
            for (g, n) in &stage.goods { put(&mut self.used, *g, n * share); }
            self.moved = look.day;
        }
        self.fresh = true;
        self.meets_hidden(look, tray);
        if self.is_done() { self.phase = Phase::Ending(0); }
    }

    /// Does the work still go forward, and if not, what is it waiting for?
    fn judge(&mut self, look: &Look, tray: &mut Tray) {
        if matches!(self.phase, Phase::Ending(_)) { return; }
        let still = look.day - self.moved;
        if (still as f64) < look.given(&given::AT_A_STAND) {
            if self.phase == Phase::Stopped {
                self.phase = Phase::Rising;
                self.why = None;
                self.fresh = true;
            }
            return;
        }
        // At a stand: draw the rest up again at today's prices, once a quarter.
        if (still / 7) % 13 == 9 { self.draw_again(look); }
        let coin = self.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64());
        let lacks = self.short_of(look).or_else(|| Some(self.yard_allows(look, 1.5)).filter(|a| a.0.iter().all(|w| *w <= LEAST_WEEKS)).and_then(|a| a.1));
        // What stands still for want of doors goes on waiting for them, however little lies in its purse meanwhile.
        let waits = self.phase == Phase::Stopped && lacks.is_some() && self.why.as_ref().is_some_and(|w| w.word == Word::new("building.stopped.no_good"));
        let why = if !waits && coin < self.takes(look, 2.0) {
            Said::new("building.stopped.no_coin")
        } else if let Some(g) = lacks {
            Said::new("building.stopped.no_good").with(Arg::Good(g))
        } else {
            Said::new("building.stopped.no_hands")
        };
        if self.phase == Phase::Rising { return self.stop(look, tray, why); }
        // It stands still already, and by now perhaps for another reason: the coin has come and the doors have not, or the other way round.
        if self.why.as_ref() != Some(&why) {
            // Until last week coin was not what it lacked. So whoever is asked for some has a year from today to find it ([`Project::has_run_dry`]).
            if why.word == Word::new("building.stopped.no_coin") { self.asked = look.day; }
            (self.why, self.fresh) = (Some(why), true);
        }
    }

    /// The good that holds up the work: the one of which least is there.
    pub fn short_of(&self, look: &Look) -> Option<GoodId> {
        let yard = self.yard?;
        self.stages.needs(look, self.town)
            .iter()
            .filter(|n| n.holds_up && n.soon[0] > UNIT)
            .map(|n| (n.good, look.books.has(yard, n.good).to_f64() / n.soon[0]))
            .filter(|g| g.1 < 0.3)
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
            .map(|g| g.0)
    }

    pub fn stop(&mut self, look: &Look, tray: &mut Tray, why: Said) {
        self.phase = Phase::Stopped;
        self.fresh = true;
        self.why = Some(why.clone());
        self.let_go(tray);
        tray.tell(board::Happening {
            day: look.day,
            what: board::What::ProjectStopped,
            of: vec![board::Thing::Project(self.id), board::Thing::Town(self.town)],
            at: self.at(look),
            said: Said::new("building.told.stopped").with(self.what_arg()).with(Arg::Town(self.town)),
            because: Some(why),
            weight: self.weight(look),
        });
    }

    pub fn let_go(&mut self, tray: &mut Tray) {
        self.jobs.all_go(|act| tray.book(Party::Project(self.id), tag::OTHER, act));
    }

    /// Draws up again what is still to do, at the prices of today: what was begun in brick
    /// may go on in stone. But not in what is no more to be had than the brick, and not in what
    /// would cost more than the whole is worth: where a roof waits for timber and nobody within
    /// reach has any, the only stuff that somebody sells may be gold. Then it waits.
    pub fn draw_again(&mut self, look: &Look) {
        let Some(drawn) = self.draw(look) else { return };
        if drawn.stages.len() != self.stages.len() { return; }
        let (was, was_of) = (self.stages.to_vec(), self.made_of.clone());
        self.made_of = drawn.made_of;
        let mut others: Vec<usize> = Vec::new();
        for (old, (i, new)) in self.stages.anew().iter_mut().zip(drawn.stages.into_iter().enumerate()) {
            if old.is_done() || old.name != new.name { continue; }
            if new.goods.iter().any(|(g, _)| !old.goods.iter().any(|o| o.0 == *g)) { others.push(i); }
            // What came to light in it since is there whatever it is built of.
            let more = old.more;
            *old = Stage { done: old.done * (1.0 + more), lacks: old.lacks, ..new };
            if more != 0.0 { old.grow(more); }
        }
        let too_dear = !others.is_empty() && self.still_to_pay(look) > self.worth_to_owners();
        for i in others {
            let had = |g: &GoodId| cost::is_to_be_had(look, self.town, *g);
            if !too_dear && self.stages[i].goods.iter().all(|(g, _)| had(g)) { continue; }
            let of = |list: &[(String, facts::Made)], name: &str| list.iter().find(|m| m.0 == name).map(|m| m.1);
            if let Some(made) = of(&was_of, &was[i].name)
                && let Some(m) = self.made_of.iter_mut().find(|m| m.0 == was[i].name) { m.1 = made; }
            self.stages.anew()[i] = was[i].clone();
        }
        self.rather = drawn.rather;
        self.fresh = true;
    }

    fn asks_round(&self) -> bool { !self.rather.is_empty() && self.share_done() <= 0.5 }
    /// Asks at the market for what it would rather be built of and nobody here sells. If somebody
    /// has it after all, the rest of the plan is drawn up again with that.
    fn ask_round(&mut self, look: &Look, tray: &mut Tray, free: f64) {
        if !self.asks_round() { return; }
        if self.is_weekday(look.day) && self.rather.iter().any(|r| cost::is_to_be_had(look, self.town, r.0)) { return self.draw_again(look); }
        if let Some(by) = self.buyer() { buying::wishes(look, tray, &by, &self.rather, free); }
    }

    /// Its whole bill as things stand today.
    pub fn draw(&self, look: &Look) -> Option<bill::Drawn> { crate::begin::draw(look, self.town, &self.plan, &self.also) }

    // ------------------------------------------------------------ what comes back to it

    pub fn bought(&mut self, look: &Look, trade: &board::TradeDone) {
        match look.facts.wares[trade.ware] {
            Ware::Good(_) => self.spent += trade.coin,
            Ware::Hours(_) => {
                if self.jobs.took_on(look, trade).is_none() { return; }
                self.top_hands = self.top_hands.max(self.hands(look));
                self.fresh = true;
            }
            Ware::Loan(_) => self.fresh = true,
            Ware::Room(_) | Ware::Ground(_) => {}
        }
    }

    /// Wages were paid, and so many hours worked for them.
    pub fn worked(&mut self, trade: TradeId, hours: f64, paid: Coin) {
        put(&mut self.rested, trade, hours);
        self.hours += hours;
        self.spent += paid;
    }

    pub fn hands(&self, look: &Look) -> f32 {
        (self.jobs.hours() / cost::day_hours(look, self.town).max(1.0)) as f32
    }

    // ------------------------------------------------------------ for others to read

    pub fn state(&self) -> ProjectState {
        match (&self.over, self.phase) {
            (Some(Over::Built), _) => ProjectState::Finished,
            (Some(Over::GivenUp(_)), _) => ProjectState::GivenUp,
            (None, Phase::Opening | Phase::Gathering | Phase::Court { .. } | Phase::Staking) => ProjectState::Waiting,
            (None, Phase::Rising | Phase::Ending(_)) => ProjectState::Rising,
            (None, Phase::Stopped) => ProjectState::Stopped,
        }
    }

    /// Where among the stakes those begin of what is built beside the main thing.
    pub fn first_beside(&self) -> usize { self.stakes.len() - self.also.len().min(self.stakes.len()) }
    /// Has the dam with this number among the stakes no water behind it?
    pub fn is_dry(&self, stake: usize) -> bool { self.floods.iter().any(|f| f.0 as usize == stake) }

    pub fn site(&self) -> Option<SiteId> { self.stakes.iter().filter(|s| !s.for_now).find_map(|s| s.site) }

    pub fn at(&self, look: &Look) -> Option<Spot> {
        if let Some(p) = &self.plan.plot { return Some(p.edge.middle()); }
        match &self.plan.what {
            ProjectWhat::Way { line, .. } => line.line.at(line.length_m / 2.0).map(|a| a.0),
            ProjectWhat::Homes { street: Some(s), .. } => look.land.streets.get(*s).and_then(|s| s.line.0.get(s.line.0.len() / 2)).copied(),
            ProjectWhat::Bore { at, .. } => Some(*at),
            ProjectWhat::Farmhouse { tract, .. } => look.land.tracts.get(*tract).map(|t| t.middle),
            ProjectWhat::Net { streets, .. } => streets.first().and_then(|s| look.land.streets.get(*s)).and_then(|s| s.line.at(s.line.length_m() / 2.0)).map(|a| a.0),
            _ => self.stakes.first().map(|s| s.gate).or_else(|| look.board.towns.get(self.town).map(|t| t.middle)),
        }
    }

    pub fn what_arg(&self) -> Arg { what_arg(&self.plan.what) }

    /// How large it is of its kind, 1 being ordinary: by its bill in hands for a year.
    pub fn weight(&self, look: &Look) -> f32 {
        maths::sqrt(cost::years_work(look, self.town, self.bill).max(0.0) / cost::LARGE) as f32
    }
}

pub fn what_arg(what: &ProjectWhat) -> Arg {
    match what {
        ProjectWhat::Plant { build, .. }
        | ProjectWhat::Homes { build, .. }
        | ProjectWhat::Farmhouse { build, .. }
        | ProjectWhat::Public { build, .. }
        | ProjectWhat::Ground { build, .. }
        | ProjectWhat::Dam { build, .. }
        | ProjectWhat::Net { build, .. } => Arg::Build(*build),
        ProjectWhat::Way { line, .. } => Arg::WayKind(line.kind),
        ProjectWhat::Bore { .. } => Arg::Phrase(Word::new("building.what.bore")),
    }
}

/// Of a share of some work, how much can be done with the hours at hand. Somebody of
/// another trade can stand in, and does it less well.
pub fn share_by_hours(needs: &[(TradeId, f64)], has: &[(TradeId, f64)], most: f64, shift: f64) -> f64 {
    let can = |share: f64| {
        let (mut over, mut short) = (0.0, 0.0);
        for (t, n) in needs {
            let there = has.iter().find(|h| h.0 == *t).map_or(0.0, |h| h.1);
            let off = there - n * share;
            if off >= 0.0 { over += off } else { short -= off }
        }
        over += has.iter().filter(|h| !needs.iter().any(|n| n.0 == h.0)).map(|h| h.1).sum::<f64>();
        short <= over * shift + 1e-9
    };
    if needs.is_empty() || can(most) { return most; }
    let (mut lo, mut hi) = (0.0, most);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if can(mid) { lo = mid } else { hi = mid }
    }
    lo
}

/// Takes the hours that a share of the work used: each trade's own first, then whoever
/// stood in for those who were missing.
pub fn spend_hours(has: &mut [(TradeId, f64)], needs: &[(TradeId, f64)], share: f64, shift: f64) {
    let mut short = 0.0;
    for (t, n) in needs {
        let mut wants = n * share;
        if let Some(h) = has.iter_mut().find(|h| h.0 == *t) {
            let got = wants.min(h.1);
            h.1 -= got;
            wants -= got;
        }
        short += wants;
    }
    let over: f64 = has.iter().map(|h| h.1).sum();
    if short <= 0.0 || over <= 0.0 { return; }
    let stays = (1.0 - short / shift.max(0.05) / over).max(0.0);
    has.iter_mut().for_each(|h| h.1 *= stays);
}
