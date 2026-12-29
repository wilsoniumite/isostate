//! Listening to a few, for whoever wants to follow them through their days (`iso-run follow`).
//!
//! What somebody asks, bids and has done lies on the trays for one morning and is gone. Here
//! a copy is taken of what those said who are listened to, and of what came of it. Nobody in
//! the region can tell that it is done, and nothing of it is kept with a game.

use crate::World;
use base::*;
use board::{TradeDone, Tray};
use books::{BookAct, BookDone, Pledge, Terms, Why};
use market::{Ask, Bid, Trade};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Whom to listen to, and at which stalls. Both lists sorted.
#[derive(Clone, Debug, Default)]
pub struct Ear {
    pub who: Vec<Party>,
    pub stalls: Vec<(TownId, WareId)>,
}

/// What was heard on the day lived last.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    pub asks: Vec<(TownId, WareId, Ask)>,
    pub bids: Vec<(TownId, WareId, Bid)>,
    /// Trades of those listened to, as buyers or sellers, and all trades at the stalls.
    pub trades: Vec<TradeDone>,
    /// Coin that they were paid or paid themselves for anything but goods, which stand among
    /// the trades.
    pub paid: Vec<Coins>,
    pub runs: Vec<Ran>,
    /// Everything else they had entered in the books, and the answer, as the books write it.
    pub acts: Vec<(Party, String)>,
    /// Goods made and used up in the whole region since somebody last asked, by everybody: who,
    /// why and which. What was used up stands below nought.
    pub sums: BTreeMap<(&'static str, String, GoodId), f64>,
    /// Of every debt in the whole region, what was given up for lost since somebody last asked.
    pub let_go: Vec<(DealId, Coin)>,
    /// Of what somebody set out to make of stuff, by the first good that it gives: measures meant since somebody last asked, and those that came to nothing
    /// because something was gone from the store when it was his turn.
    pub fell_short: BTreeMap<(&'static str, GoodId), [f64; 2]>,
}

/// One good on one market day in one town, when all is said and sold: what it costs to make there, what was asked and bid with what was really there, and
/// the trades, which name an ask and a bid by their places.
pub struct Stall<'a> { pub day: Day, pub town: TownId, pub good: GoodId, pub costs: Option<Price>, pub asks: &'a [Ask], pub bids: &'a [Bid], pub trades: &'a [Trade] }
/// For whoever adds up something at all of them. Towns hold their markets side by side, so it is called by several threads and in no order.
pub type AtStalls = Arc<dyn Fn(&Stall) + Send + Sync>;

#[derive(Clone, Debug)]
pub struct Coins { pub from: Party, pub to: Party, pub why: String, pub coin: Coin }

/// Something that was made, eaten, burnt or worn: what it took stands below nought.
#[derive(Clone, Debug)]
pub struct Ran { pub who: Party, pub why: String, pub goods: Vec<(GoodId, f64)> }

/// A loan as it stands.
#[derive(Clone, Debug)]
pub struct Lent {
    pub deal: DealId,
    pub to: Party,
    pub by: Party,
    pub coin: Coin,
    pub owed: Coin,
    /// A year, and for how many days.
    pub rate: Price,
    pub days: i32,
    pub against: &'static str,
}

fn word(why: Why) -> String { format!("{why:?}").to_lowercase() }

impl Ear {
    pub fn new(mut who: Vec<Party>, mut stalls: Vec<(TownId, WareId)>) -> Ear {
        who.sort_unstable();
        who.dedup();
        stalls.sort_unstable();
        stalls.dedup();
        Ear { who, stalls }
    }
    pub(crate) fn to(&self, who: Party) -> bool { self.who.binary_search(&who).is_ok() }
    fn at(&self, town: TownId, ware: WareId) -> bool { self.stalls.binary_search(&(town, ware)).is_ok() }
}

impl World {
    /// Listens to these from tomorrow on. None: to nobody.
    pub fn listen(&mut self, ear: Option<Ear>) {
        self.bench.ear = ear;
        self.bench.heard = Heard::default();
    }

    pub fn heard(&self) -> &Heard { &self.bench.heard }

    /// Every coin that changed hands on the day lived last, and every sale of it. Whoever keeps an account of all towns takes it from here.
    pub fn paid_today(&self) -> &[board::Received] { &self.bench.done.received }
    pub fn sold_today(&self) -> &[TradeDone] { &self.bench.done.trades }

    /// The sums heard since this was last asked.
    pub fn sums(&mut self) -> BTreeMap<(&'static str, String, GoodId), f64> { std::mem::take(&mut self.bench.heard.sums) }

    /// The same for debts that were given up for lost.
    pub fn let_go(&mut self) -> Vec<(DealId, Coin)> { std::mem::take(&mut self.bench.heard.let_go) }
    /// And for what was meant to be made and came to nothing.
    pub fn fell_short(&mut self) -> BTreeMap<(&'static str, GoodId), [f64; 2]> { std::mem::take(&mut self.bench.heard.fell_short) }

    /// Calls this at every stall from tomorrow on. Whatever it does, nobody at the market can tell.
    pub fn at_stalls(&mut self, hears: AtStalls) { self.bench.at_stalls = Some(hears); }

    /// What lies in all stores, by who has it and by good, when somebody listens.
    pub(crate) fn weigh_stores(&self) -> Vec<(&'static str, Vec<f64>)> {
        if self.bench.ear.is_none() { return Vec::new(); }
        let mut all: Vec<(&'static str, Vec<f64>)> = Vec::new();
        for (_, s) in self.books.stores() {
            let who = kind(s.owner);
            let at = all.iter().position(|a| a.0 == who).unwrap_or_else(|| {
                all.push((who, vec![0.0; self.facts.goods.len()]));
                all.len() - 1
            });
            for (g, a) in &s.goods { all[at].1[g.index()] += a.to_f64(); }
        }
        all
    }
    pub(crate) fn note_spoiled(&mut self, before: Vec<(&'static str, Vec<f64>)>) {
        for ((who, before), (_, after)) in before.iter().zip(self.weigh_stores()) {
            for (n, (a, b)) in before.iter().zip(after).enumerate().filter(|(_, (a, b))| *a > b) { *self.bench.heard.sums.entry((*who, "spoiled".to_string(), GoodId::new(n))).or_default() -= a - b; }
        }
    }

    /// Who tells whom what he has been through, from tonight on ([`board::Talk`]): for a history in which nobody hears anybody, to
    /// lay beside one in which everybody does. No game asks for it.
    pub fn talk(&mut self, talk: board::Talk) { self.board.hearing.talk = talk; }

    /// What somebody thinks who is no more than a number on the board: whatever the parts
    /// care to say of them, each figure with its name.
    pub fn thinks(&self, who: Party) -> Vec<(String, f64)> {
        let look = look!(self);
        self.parts.all().iter().flat_map(|part| part.thinks(&look, who)).collect()
    }

    /// Every loan that was agreed on the day lived last, whoever is listened to.
    pub fn lent_today(&self) -> Vec<Lent> { self.loans(|d| d.since == self.day) }

    /// The largest debts of all that stand.
    pub fn most_owed(&self, many: usize) -> Vec<Lent> {
        let mut all = self.loans(|d| d.ended.is_none());
        all.sort_by(|a, b| b.owed.cmp(&a.owed).then(a.deal.cmp(&b.deal)));
        all.truncate(many);
        all
    }

    /// Every loan that somebody still owes.
    pub fn owed_by(&self, who: Party) -> Vec<Lent> { self.loans(|d| d.from == who) }

    fn loans(&self, which: impl Fn(&books::Deal) -> bool) -> Vec<Lent> {
        let one = |(deal, d): (DealId, &books::Deal)| {
            let Terms::Loan { lent, owed, rate, days, against, .. } = d.terms else { return None };
            let against = match against {
                Pledge::Goods(_) => "goods",
                Pledge::Works(_) => "a works",
                Pledge::Ground(_) => "ground",
                Pledge::Link(_) => "a way",
                Pledge::Houses(_) => "houses",
                Pledge::Taxes => "taxes",
                Pledge::Promise(_) => "a promise",
                Pledge::Project(_) => "a plan",
            };
            Some(Lent { deal, to: d.from, by: d.to, coin: lent, owed, rate, days, against })
        };
        self.books.deals().filter(|(_, d)| which(d)).filter_map(one).collect()
    }

    /// Pounds that a measure of each good would cost at first by the hours in it, at what a million
    /// kilocalories fetched in the middle of the old country. Something to hold prices against.
    pub fn first_worth(&self) -> Vec<f64> {
        let hours = matter::costs_in_hours(&self.facts, &|idea| self.facts.ideas[idea].year <= base::calendar::FIRST_YEAR, &matter::Terms::default());
        let hour = self.givens.get(&cost::FIRST_WAGE);
        self.facts.goods.ids().map(|g| hours.get(g).copied().flatten().map_or(0.0, |h| h * hour)).collect()
    }

    /// Million kilocalories that a measure of each good comes to on a table, wheat as flour.
    pub fn food_in(&self) -> Vec<f64> { cost::food_in(&self.facts) }
    /// The same of what a kitchen can use, without a press or a sugar house.
    pub fn eaten_at_home(&self) -> Vec<f64> { cost::eaten_at_home(&self.facts) }

    /// The plan of the first day, town by town. Empty in a game that was put away since.
    pub fn planned(&self) -> &[board::TownYear] { &self.bench.planned }
    /// What was reckoned to have come about before the first day.
    pub fn past(&self) -> &board::Past { &self.bench.past }

    /// Hours of a full day of work, by custom: what one pair of hands offers.
    pub fn usual_day(&self) -> f64 { cost::usual_day(&self.givens, &self.board) }

    /// Before the trays are emptied. The asks and bids are as they were made: what a purse or a
    /// store really had shows in the trades.
    pub(crate) fn hear_trays(&mut self, trays: &[Tray]) {
        let Some(ear) = &self.bench.ear else { return };
        let heard = &mut self.bench.heard;
        heard.asks.clear();
        heard.bids.clear();
        for t in trays {
            heard.asks.extend(t.asks.iter().filter(|a| ear.to(a.2.who) || ear.at(a.0, a.1)).copied());
            heard.bids.extend(t.bids.iter().filter(|b| ear.to(b.2.who) || ear.at(b.0, b.1)).copied());
        }
    }

    pub(crate) fn hear_done(&mut self) {
        let Some(ear) = &self.bench.ear else { return };
        let heard = &mut self.bench.heard;
        heard.trades.clear();
        heard.trades.extend(self.bench.trades.iter().filter(|t| ear.to(t.buyer) || ear.to(t.seller) || ear.at(t.town, t.ware)).copied());
        heard.paid.clear();
        let paid = self.bench.received.iter().filter(|r| ear.to(r.from) || ear.to(r.to)).filter(|r| !matches!(r.why, Why::Bought(_)) && r.from != r.to);
        heard.paid.extend(paid.map(|r| Coins { from: r.from, to: r.to, why: word(r.why), coin: r.coin }));
    }
}

/// What somebody is called whom nobody follows by name.
pub fn kind(who: Party) -> &'static str {
    match who {
        Party::Group(_) => "people",
        Party::Farms(_) => "farms",
        Party::Works(_) => "works",
        Party::Firm(_) => "firms",
        Party::Merchant(_) => "merchants",
        Party::Bank(_) => "banks",
        Party::Council(_) => "councils",
        Party::State => "state",
        Party::Project(_) => "projects",
        Party::Nobody | Party::Hand => "nobody",
    }
}

impl Heard {
    /// Adds up what a run took and gave, and what is lost on debts, whoever it was.
    pub(crate) fn sum(&mut self, who: Party, act: &BookAct, done: &BookDone) {
        if let (BookAct::WriteOff { deal, .. }, BookDone::Paid(lost)) = (act, done) { self.let_go.push((*deal, *lost)); }
        let (BookAct::Run { takes, gives, why, .. }, BookDone::Ran(share)) = (act, done) else { return };
        if let (false, Some((good, much))) = (takes.is_empty(), gives.first()) {
            let row = self.fell_short.entry((kind(who), *good)).or_default();
            *row = [row[0] + much.to_f64(), row[1] + much.to_f64() * (1.0 - share)];
        }
        for (g, a) in takes.iter().map(|(g, a)| (*g, -a.to_f64())).chain(gives.iter().map(|(g, a)| (*g, a.to_f64()))) { *self.sums.entry((kind(who), word(*why), g)).or_default() += a * share; }
    }
    /// Something that was carried out for somebody who is listened to.
    pub(crate) fn note(&mut self, who: Party, act: BookAct, done: &BookDone) {
        match (act, done) {
            (BookAct::Run { takes, gives, why, .. }, BookDone::Ran(share)) => {
                let goods = takes.iter().map(|(g, a)| (*g, -a.to_f64() * share)).chain(gives.iter().map(|(g, a)| (*g, a.to_f64() * share))).collect();
                self.runs.push(Ran { who, why: word(why), goods });
            }
            (act, done) => self.acts.push((who, format!("{act:?} -> {done:?}"))),
        }
    }
}
