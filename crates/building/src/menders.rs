//! Keeping up what stands. Every town has a menders' yard. Once a year the owner of a hall, a station, a stretch of road or a row of
//! houses orders a year's mending there; the yard buys the slates and hires the hands in the town's own markets, and works its orders
//! off, the oldest first. An owner who cannot pay falls behind, and what is long behind falls down.
//!
//! **The yard is a shop of master masons and carpenters** who live in the town ([`Menders::whose`]). They have their parts in it like the
//! shoemakers in theirs (`works/masters.rs`), and every week they take home what it does not need. Hands are paid by the hour, their own
//! as well, since a mason sells his hours to the yard like any other.
//!
//! **An owner pays for what has been done.** At the beginning he gives what the stuff costs that is to be had, and a master who has nothing in hand asks
//! the first weeks' wages of him too. The rest is asked for week by week as it goes in. A tile that nobody makes is asked for in the market and not of
//! him: his roof lacks it, and he keeps his coin. What he gave for stuff that has not come goes back to him, and an order on which nothing goes on is closed.
//!
//! What goes in is reckoned at what it costs on that day. What prices take from the yard beside that it puts on its bills until its masters have again in
//! hand what they need; what they leave over is theirs.
//!
//! Until 26 December 2026 the yard was nobody's, and whoever ordered paid a whole year beforehand, doors and glass that nobody could bring with it. The coin stayed, and when it
//! covered the next order that one was dropped: in Stella's game eight tenths of all coin lay there in 1815.

use rayon::prelude::*;
use crate::bill::{Stage, put, wear};
use crate::buying::{self, Buyer, Need, WEEKS_AHEAD};
use crate::project::{share_by_hours, spend_hours, tag};
use crate::{Building, SELF, given, in_hand, prices};
use base::*;
use board::{HousesToMend, Look, RowToMend, Tray};
use cost::roll::Roll;
use books::{BookAct, Deal, Terms, Why};
use facts::Ware;
use land::GroundAct;
use market::Habit;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use ways::WayAct;

/// Something that somebody keeps up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Minded { Link(LinkId), Site(SiteId), Net(u32), Wall(u32), Houses(StreetId, Party) }

/// So much of something has still to go into an order, and pounds for one of it as it has cost for as long as people remember: by these it is weighed how much of the work is done.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Part<T> { pub of: T, pub left: f64, pub each: f64 }

/// What somebody wants mended.
pub struct Asked<'a> {
    pub owner: Party,
    pub what: Minded,
    /// What it takes, so many times.
    pub needs: &'a Stage,
    pub times: f64,
    /// How many years of wear it makes good, how much sounder a link gets, and of houses which of them and how much less far gone they are then.
    pub years: f32,
    pub sounder: f32,
    pub rows: Vec<RowToMend>,
    /// All that the thing lacks, and not only what a flood has done to it: an older order for the same that still waits is in this one.
    pub all: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Order {
    pub tag: u32,
    pub asked: Day,
    /// The last day on which something of it was done.
    pub went_on: Day,
    pub what: Minded,
    /// Who pays, and out of which purse. Nobody: it was paid before the first day.
    pub owner: Party,
    pub from: PurseId,
    pub goods: Vec<Part<GoodId>>,
    pub hours: Vec<Part<TradeId>>,
    /// Pounds that it was to cost by the prices of the day.
    pub costs: f64,
    /// The whole of it, what of that is done, and what of that has been told: in pounds as everything has always cost.
    pub whole: f64,
    pub done: f64,
    pub told: f64,
    /// Pounds: what he has paid so far, what the work has come to so far, and what he has been asked for and has not answered or not paid.
    pub paid: f64,
    pub comes_to: f64,
    pub owes: f64,
    pub years: f32,
    pub sounder: f32,
    pub rows: Vec<RowToMend>,
}

impl Order {
    /// Nothing of it is left to do.
    fn is_done(&self) -> bool { self.goods.iter().all(|g| g.left <= CRUMB) && self.hours.iter().all(|h| h.left <= CRUMB) }
    /// Hands have done all that they can without the goods that are lacking.
    fn waits_for_goods(&self) -> bool { self.hours.iter().all(|h| h.left <= CRUMB) }
    /// Pounds of his that lie in the yard for what has still to be bought.
    fn his(&self) -> f64 { (self.paid - self.comes_to).max(0.0) }
    /// He can pay for this part of it, and orders no more.
    fn less(&mut self, share: f64) {
        self.goods.iter_mut().for_each(|g| g.left *= share);
        self.hours.iter_mut().for_each(|h| h.left *= share);
        self.whole *= share;
        self.costs *= share;
        self.years *= share as f32;
        self.sounder *= share as f32;
        for r in &mut self.rows {
            r.work *= share;
            r.by = r.by.map(|b| (b as f64 * share).round() as i32);
        }
    }
}
const CRUMB: f64 = 1e-6;

/// What goes into one order today: so much of each good, and this share of the hours that are left.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Doing { tag: u32, goods: Vec<(GoodId, f64)>, hours: f64 }

/// The orders that a yard has taken on. In a country of two million a yard has some fifteen hundred of them, most of which wait for a pane or a pound of lead, and whoever orders is told what lies there
/// that is spoken for already. So what all of them still want is added up once, one more order comes on top of that, and it is forgotten when any of them changes: that is only possible through [`Orders::change`].
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Orders {
    all: Vec<Order>,
    #[serde(skip)]
    left: OnceLock<Vec<(GoodId, f64)>>,
    /// Pounds in the yard that belong to those who ordered, and who ordered what, in the same row as they stand: for whoever only looks for one of them.
    #[serde(skip)]
    held: OnceLock<f64>,
    #[serde(skip)]
    whose: OnceLock<Vec<(Minded, Party, u32)>>,
    /// Behind the one that was looked for last by its number.
    #[serde(skip)]
    next: usize,
}

impl std::ops::Deref for Orders {
    type Target = [Order];
    fn deref(&self) -> &[Order] { &self.all }
}

impl Orders {
    pub fn change(&mut self) -> &mut Vec<Order> {
        self.forget_the_sum();
        self.whose = OnceLock::new();
        &mut self.all
    }
    /// One more, behind all the others: what it wants comes on top of what they do.
    pub fn push(&mut self, o: Order) {
        if let Some(left) = self.left.get_mut() { still_wants(&o, left); }
        if let Some(held) = self.held.get_mut() { *held += o.his(); }
        if let Some(whose) = self.whose.get_mut() { whose.push((o.what, o.owner, o.tag)); }
        self.all.push(o);
    }
    /// This one is had no more: what it still wanted comes off what all want, and the others are not added up again.
    fn take_out(&mut self, at: usize) -> Order {
        let o = self.all.remove(at);
        if let Some(whose) = self.whose.get_mut() { whose.remove(at); }
        if let Some(held) = self.held.get_mut() { *held = (*held - o.his()).max(0.0); }
        if let Some(left) = self.left.get_mut() { for g in o.goods.iter().filter(|g| g.left > CRUMB) { if let Some(x) = left.iter_mut().find(|x| x.0 == g.of) { x.1 = (x.1 - g.left).max(0.0); } } }
        o
    }
    /// Every morning all of it is added up afresh, so that nobody can tell a country that was put away in the evening from one that went on.
    fn forget_the_sum(&mut self) { (self.left, self.held) = (OnceLock::new(), OnceLock::new()); }
    fn held(&self) -> f64 { *self.held.get_or_init(|| self.all.iter().map(Order::his).sum()) }
    /// Where the order of somebody for something stands.
    fn of(&self, what: Minded, owner: Party) -> Option<usize> { self.in_short().iter().position(|w| (w.0, w.1) == (what, owner)) }
    fn in_short(&self) -> &[(Minded, Party, u32)] { self.whose.get_or_init(|| self.all.iter().map(|o| (o.what, o.owner, o.tag)).collect()) }
    /// Where the order with this number stands. The week's work is entered and paid for in the order in which it was done, and the orders stand in it too: so whoever looks for one
    /// goes on from the last, and only if it is not there from the front. A yard of an old town has thousands of them, and each of its owners' payments went through all.
    fn by_number(&mut self, tag: u32) -> Option<usize> {
        let from = self.next.min(self.all.len());
        let all = self.in_short();
        let is = |w: &(Minded, Party, u32)| w.2 == tag;
        let at = all[from..].iter().position(is).map(|i| from + i).or_else(|| all[..from].iter().position(is))?;
        self.next = at + 1;
        Some(at)
    }
    /// Its owner has paid something. That changes nothing of what has still to go into it.
    pub fn paid(&mut self, which: u32, coin: f64) {
        let Some(at) = self.by_number(which) else { return };
        let o = &mut self.all[at];
        let before = o.his();
        o.paid += coin;
        if let Some(held) = self.held.get_mut() { *held += o.his() - before; }
        // A penny short is no debt.
        o.owes = if o.owes - coin > (o.owes * 0.01).max(0.01) { o.owes - coin } else { 0.0 };
    }
    /// All the goods that have still to go into them.
    pub fn goods_left(&self) -> &[(GoodId, f64)] {
        self.left.get_or_init(|| {
            let mut all = Vec::new();
            for o in &self.all { still_wants(o, &mut all); }
            all
        })
    }
}

fn still_wants(o: &Order, all: &mut Vec<(GoodId, f64)>) { for g in o.goods.iter().filter(|g| g.left > CRUMB) { put(all, g.of, g.left); } }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Menders {
    pub id: ProjectId,
    pub key: Key,
    pub town: TownId,
    pub since: Day,
    pub purse: Option<PurseId>,
    pub yard: Option<StoreId>,
    pub asked: Day,
    pub habit: Habit,
    /// Orders for which the first coin has been asked; and those that are taken on, the oldest first.
    pub offers: Vec<Order>,
    pub orders: Orders,
    pub jobs: Roll,
    pub rested: Vec<(TradeId, f64)>,
    pub in_hand: in_hand::InHand,
    /// What is going in today.
    pub doing: Vec<Doing>,
    /// Pounds of orders in the last year, gliding; and the hours of them by trade, by which it goes who the masters are.
    pub a_year: f64,
    pub crafts: Vec<(TradeId, f64)>,
    /// Pounds that went home to the masters in the last year, gliding.
    pub home: f64,
    /// Of what was wanted in the last year and is closed, gliding: all of it, and what was left undone for want of goods, for want of hands and because its owner could not pay. Weighed
    /// as in [`Order::whole`].
    pub closed: [f64; 4],
    pub serial: u32,
}

const FIRST_ORDER: u32 = 100_000;

impl Menders {
    pub(crate) fn party(&self) -> Party { Party::Project(self.id) }

    /// The hours that have still to go into its orders, of those whose owners have paid for last week.
    fn hours_left(&self) -> Vec<(TradeId, f64)> {
        let mut all = Vec::new();
        for o in self.orders.iter().filter(|o| o.owes <= 0.0) { for h in o.hours.iter().filter(|h| h.left > CRUMB) { put(&mut all, h.of, h.left); } }
        all
    }

    /// Pounds that a yard with so much work a year has to have in hand: hands are paid on Saturday, and the owner when the week's work is done.
    fn in_hand(look: &Look, a_year: f64) -> f64 { a_year * look.given(&given::MENDERS_FLOAT) / rate::WEEKS_IN_YEAR }
    /// Pounds that belong to those who ordered, and are for stuff that has not been bought yet.
    pub fn held(&self) -> f64 { self.orders.held() }
    /// Pounds that the masters have in it themselves.
    fn own(&self, look: &Look) -> f64 { self.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()) - self.held() }
    /// What a bill is beside the bare cost of the day: more while the masters have less in hand than they need.
    fn on_top(&self, look: &Look) -> f64 {
        if self.a_year <= 0.0 { return 1.0; }
        1.0 + (Self::in_hand(look, self.a_year) - self.own(look)).max(0.0) / self.a_year
    }

    /// Somebody wants something mended.
    pub fn offer(&mut self, look: &Look, tray: &mut Tray, a: Asked) {
        let (Some(purse), Some(yard)) = (self.purse, self.yard) else { return };
        let Some(from) = prices::purse_of(look.books, a.owner, self.town) else { return };
        // Whatever still waits of older orders for the same thing is counted in this one: that of a family that has moved in with him since too. What was given for them is his.
        while a.all && let Some(i) = self.orders.of(a.what, a.owner) {
            let old = self.orders.take_out(i);
            self.a_year = (self.a_year - old.costs * (1.0 - old.done / old.whole.max(1e-9))).max(0.0);
            self.gives_back(&old, purse, tray);
            self.counts(&old);
        }
        let left = self.orders.goods_left();
        let spare = |g: GoodId| (look.books.has(yard, g).to_f64() - left.iter().find(|x| x.0 == g).map_or(0.0, |x| x.1)).max(0.0);
        // The stuff that he pays beforehand is that which can be brought and does not lie there yet.
        let (mut goods, mut stuff, mut costs) = (Vec::new(), 0.0, 0.0);
        for (g, n) in &a.needs.goods {
            // What nobody can bring at any price is mended with what there is.
            let Some(each) = prices::good(look, self.town, *g) else { continue };
            let n = n * a.times;
            if n <= CRUMB { continue; }
            costs += each * n;
            goods.push(Part { of: *g, left: n, each: prices::as_ever(look, self.town, look.facts.ware(Ware::Good(*g))).unwrap_or(each) });
            if cost::is_to_be_had(look, self.town, *g) { stuff += each * (n - spare(*g)).max(0.0); }
        }
        let hours: Vec<Part<TradeId>> = a.needs.hours.iter().map(|(t, h)| Part { of: *t, left: h * a.times, each: prices::as_ever(look, self.town, look.facts.ware(Ware::Hours(*t))).unwrap_or_else(|| prices::wage(look, self.town, *t)) }).filter(|h| h.left > CRUMB).collect();
        let wages: f64 = hours.iter().map(|h| prices::hour(look, self.town, h.of) * h.left).sum();
        costs += wages;
        let whole = hours.iter().map(|h| h.each * h.left).sum::<f64>() + goods.iter().map(|g| g.each * g.left).sum::<f64>();
        if whole <= 0.0 || costs <= 0.0 { return; }
        let on_top = self.on_top(look);
        self.serial = (self.serial + 1) % 50_000;
        let mut o = Order { tag: FIRST_ORDER + self.serial, asked: look.day, went_on: look.day, what: a.what, owner: a.owner, from, goods, hours, costs, whole, done: 0.0, told: 0.0, paid: 0.0, comes_to: 0.0, owes: 0.0, years: a.years, sounder: a.sounder, rows: a.rows };
        // Nobody orders what he cannot pay in the end.
        let can = (prices::may_spend(look, a.owner, from).to_f64() / (costs * on_top)).min(1.0);
        if can < LEAST_PART { return self.unpaid(whole); }
        self.unpaid((1.0 - can) * o.whole);
        o.less(can);
        // A master who has something in hand pays the hands himself until the week is done.
        let lacks = (Self::in_hand(look, self.a_year + o.costs) - self.own(look)).max(0.0);
        let first = Coin::from_f64((stuff + lacks.min(wages)) * can * on_top);
        if first.is_none() { return self.takes_on(o); }
        o.owes = first.to_f64();
        tray.book(self.party(), o.tag, BookAct::Pay { from, to: purse, most: first, why: mending(look) });
        self.offers.push(o);
    }

    /// Once a week: what somebody had ordered who has moved in with others since is for those from now on, for they have his houses and his coin. As long as the order kept his name
    /// it asked a purse that was closed, nobody went on with it, what was over went back to nobody, and houses that were mended all the same were looked for among his and
    /// stayed as they were. Where nobody goes on in his place nobody wants it any more,
    /// nor where the way or the yard is not there any more: a week's stuff and work went into it all the same.
    pub fn follow_owners(&mut self, look: &Look, tray: &mut Tray) {
        let gone = |o: &Order| look.board.gone_since(o.owner).is_some();
        // What stood paid for on the first evening was nobody's in particular, and still says whose houses it was for.
        let paid_for = |o: &Order| o.owner == Party::Nobody && matches!(o.what, Minded::Houses(_, whose) if look.last_of(whose) != whose);
        let is_not_there = |o: &Order| match o.what {
            Minded::Link(id) => look.gone_since(Name::Link(id)).is_some(),
            Minded::Site(id) => look.gone_since(Name::Site(id)).is_some(),
            Minded::Houses(street, _) => look.gone_since(Name::Street(street)).is_some(),
            Minded::Net(_) | Minded::Wall(_) => false,
        };
        let Some(purse) = self.purse.filter(|_| self.orders.iter().any(|o| gone(o) || paid_for(o) || is_not_there(o))) else { return };
        let town = self.town;
        let mut over = Vec::new();
        self.orders.change().retain_mut(|o| {
            if paid_for(o) && let Minded::Houses(_, whose) = &mut o.what { *whose = look.last_of(*whose); }
            if is_not_there(o) {
                over.push(o.clone());
                return false;
            }
            if !gone(o) { return true; }
            let was = o.owner;
            let Some((to, from)) = look.who_now(was).and_then(|to| Some((to, prices::purse_of(look.books, to, town)?))) else {
                over.push(o.clone());
                return false;
            };
            (o.owner, o.from) = (to, from);
            if let Minded::Houses(_, whose) = &mut o.what { if *whose == was { *whose = to; } }
            for r in o.rows.iter_mut().filter(|r| r.row.owner == was) { r.row.owner = to; }
            true
        });
        for o in &over {
            self.a_year = (self.a_year - o.costs * (1.0 - o.done / o.whole.max(1e-9))).max(0.0);
            self.gives_back(o, purse, tray);
            self.counts(o);
        }
    }

    fn takes_on(&mut self, o: Order) {
        self.a_year += o.costs;
        for h in &o.hours { put(&mut self.crafts, h.of, h.left); }
        self.orders.push(o);
    }

    fn unpaid(&mut self, much: f64) { (self.closed[0], self.closed[3]) = (self.closed[0] + much, self.closed[3] + much); }

    /// An order is closed: what became of it.
    fn counts(&mut self, o: &Order) {
        let left: [f64; 3] = [o.whole, o.goods.iter().map(|g| g.left * g.each).sum(), o.hours.iter().map(|h| h.left * h.each).sum()];
        for (all, one) in self.closed.iter_mut().zip(left) { *all += one; }
    }

    /// What was given for an order and has not been used goes back.
    fn gives_back(&self, o: &Order, purse: PurseId, tray: &mut Tray) {
        let back = Coin::from_f64(o.his());
        if back.is_some() && o.owner != Party::Nobody { tray.book(self.party(), tag::OTHER, BookAct::Pay { from: purse, to: o.from, most: back, why: Why::Moved }); }
    }

    /// An owner has answered: with all that was asked of him, some of it, or nothing.
    pub fn paid(&mut self, which: u32, coin: Coin) {
        let coin = coin.to_f64();
        if let Some(i) = self.offers.iter().position(|o| o.tag == which) {
            let mut o = self.offers.remove(i);
            let share = (coin / o.owes).min(1.0);
            self.unpaid((1.0 - share) * o.whole);
            if share >= LEAST_PART { if share < 1.0 { o.less(share); } }
            (o.paid, o.owes) = (coin, 0.0);
            // For next to nothing nobody comes; but he has paid that, and it goes back when the order is closed.
            if share < LEAST_PART { o.goods.clear(); o.hours.clear(); (o.whole, o.costs) = (0.0, 0.0); if coin <= 0.0 { return; } }
            self.takes_on(o);
        } else {
            self.orders.paid(which, coin);
        }
    }

    /// The yard of an old country on the evening on which it is laid out. What stands there takes so much
    /// mending in a `year`, and has always had it: some weeks of orders are paid and in hand, half of the
    /// slates for them lie in the yard, there is coin for the rest and for the wages, and the masons and
    /// carpenters who do it have been with the yard for a while.
    pub fn as_ever(&mut self, look: &Look, year: &board::Takes, tray: &mut Tray) {
        let (Some(purse), Some(yard)) = (self.purse, self.yard) else { return };
        let part = look.given(&given::MENDERS_WEEKS).max(1.0) / rate::WEEKS_IN_YEAR;
        // Spades and trowels go by the hours, and stand on no order. Of what these orders use up of them half lies there, as of the slates.
        let is_kit = |g: GoodId| look.facts.is_kit(g);
        let kit = year.goods.iter().filter(|g| is_kit(g.0)).map(|(g, n)| (*g, Amount::from_f64(n.0 * part * 0.5)));
        let goods: Vec<Part<GoodId>> = year.goods.iter().filter(|g| !is_kit(g.0)).filter_map(|(g, n)| Some(Part { of: *g, left: n.0 * part, each: prices::good(look, self.town, *g)? })).collect();
        let hours: Vec<Part<TradeId>> = year.hours.iter().map(|(t, h)| Part { of: *t, left: h.0 * part, each: prices::wage(look, self.town, *t) }).collect();
        let stuff: f64 = goods.iter().map(|g| g.each * g.left).sum();
        let work: f64 = hours.iter().map(|h| h.each * h.left).sum();
        // Whose houses they are does not matter any more: they are paid for.
        let Some((street, owner)) = look.land.streets.iter().find(|(_, s)| s.town == self.town && s.gone.is_none() && !s.houses.is_empty()).map(|(id, s)| (id, s.houses[0].owner)) else { return };
        if stuff + work <= 0.0 { return; }
        self.serial += 1;
        self.a_year = (stuff + work) / part;
        self.crafts = year.hours.iter().map(|(t, h)| (*t, h.0)).collect();
        // What the masters have in hand themselves is a part of the coin that lies there.
        let (coin, lies) = (stuff * 0.5 + work, goods.iter().map(|g| (g.of, Amount::from_f64(g.left * 0.5))).chain(kit).filter(|g| g.1.is_some()).collect::<Vec<_>>());
        let paid = (coin - Self::in_hand(look, self.a_year)).max(0.0);
        self.orders.change().push(Order { tag: FIRST_ORDER + self.serial, asked: look.day, went_on: look.day, what: Minded::Houses(street, owner), owner: Party::Nobody, from: purse, goods, hours, costs: stuff + work, whole: stuff + work, done: 0.0, told: 0.0, paid, comes_to: 0.0, owes: 0.0, years: 0.0, sounder: 0.0, rows: Vec::new() });
        tray.book(self.party(), tag::OTHER, BookAct::Coin { purse, coin: Coin::from_f64(coin) });
        if !lies.is_empty() { tray.book(self.party(), tag::OTHER, BookAct::Run { store: yard, takes: Vec::new(), gives: lies, why: Why::ByHand, rest: books::Rest::Usual }); }
        for (t, h) in &year.hours { cost::hiring::as_ever(look, tray, (self.party(), purse, self.town), *t, h.0 / cost::WORK_DAYS, look.given(&given::HIRED_DAYS)); }
        self.whose(look, tray);
    }

    /// Whose the yard is: of those in the town who live by the trades that do its work, so many as its work feeds. One who has moved away, or whose heir is a weaver, hands his part
    /// on to another who is a mason, and is paid out what it has in hand.
    fn whose(&mut self, look: &Look, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        let me = self.party();
        let owners = look.books.owners(me);
        let is_one = |g: GroupId| look.board.groups.get(g).is_some_and(|g| g.gone.is_none() && g.town == self.town && g.trade.is_some_and(|t| self.crafts.iter().any(|c| c.0 == t)));
        let hours: f64 = self.crafts.iter().map(|c| c.1).sum();
        // One master to so many hands.
        let masters = (hours / cost::year_hours(look, self.town).0.max(1.0) / look.given(&given::HANDS_A_MASTER)).ceil().max(1.0) as u32;
        let crafts: Vec<(TradeId, f64)> = self.crafts.iter().map(|c| (c.0, c.1 / hours.max(1e-9))).collect();
        let now = cost::masters::could_be(look, self.town, &crafts, masters, look.luck(self.key, "whose the yard is"));
        if now.is_empty() { return; }
        let left: Vec<_> = owners.iter().filter(|o| !matches!(o.1, Party::Group(g) if is_one(g))).copied().collect();
        // Nobody here lives by it, and those who have it now know as much of it as anybody else.
        if !owners.is_empty() && (left.is_empty() || !now.iter().any(|n| is_one(n.0))) { return; }
        let all: f64 = owners.iter().map(|o| o.3 as f64).sum::<f64>().max(1.0);
        let own = self.own(look).max(0.0);
        for (deal, _, _, parts) in &left {
            let theirs = Coin::from_f64(own * *parts as f64 / all);
            if theirs.is_some() { tray.book(me, tag::OTHER, BookAct::Settle { deal: *deal, coin: theirs }); }
            tray.book(me, tag::OTHER, BookAct::End { deal: *deal });
        }
        let free = if owners.is_empty() { 1000.0 } else { left.iter().map(|o| o.3 as f64).sum::<f64>() };
        for (n, (group, parts)) in now.into_iter().enumerate() {
            let to = Party::Group(group);
            let Some(theirs) = look.books.purses_of(to).first().copied() else { continue };
            let parts = (parts as f64 * free / 1000.0).round() as u32;
            if parts == 0 { continue; }
            let key = self.key.and(look.day.0 as i64 as u64).and(n as u64);
            tray.book(me, tag::OTHER, BookAct::Agree(Deal { key, from: me, from_purse: purse, to, to_purse: theirs, terms: Terms::Owned { of: me, parts }, since: look.day, until: None, every: 91, behind: Coin::NONE, missed: 0, ended: None }));
        }
    }

    /// Once a week the masters take home what the yard does not need: neither for its hands until the owners have paid, nor for the stuff that these have paid for.
    fn takes_home(&mut self, look: &Look, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        let keeps = Self::in_hand(look, self.a_year);
        let over = self.own(look) - keeps;
        if over < (keeps * look.given(&given::MENDERS_OVER)).max(1.0) { return; }
        self.shares_out(look, tray, purse, over);
    }

    /// So many pounds go home to the masters, by their parts.
    fn shares_out(&mut self, look: &Look, tray: &mut Tray, purse: PurseId, pounds: f64) {
        let owners = look.books.owners(self.party());
        let all: f64 = owners.iter().map(|o| o.3 as f64).sum();
        for (_, _, to, parts) in &owners {
            let theirs = Coin::from_f64(pounds * *parts as f64 / all);
            if !theirs.is_some() { continue; }
            self.home += theirs.to_f64();
            tray.book(self.party(), tag::OTHER, BookAct::Pay { from: purse, to: *to, most: theirs, why: Why::OwnShop });
        }
    }

    /// The town is no more. Everybody has back what he gave for work that nobody will do, and the masters what is theirs.
    pub fn winds_up(&mut self, look: &Look, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        let own = self.own(look);
        for o in std::mem::take(self.orders.change()) { self.gives_back(&o, purse, tray); }
        self.offers.clear();
        self.doing.clear();
        self.a_year = 0.0;
        if own > 0.0 { self.shares_out(look, tray, purse, own); }
    }

    /// A day at the yard, but for the work itself ([`Menders::work`]).
    pub fn act(&mut self, look: &Look, tray: &mut Tray) {
        self.orders.forget_the_sum();
        if !prices::stands(look, self.town) { return; }
        // Every offer had its answer on the evening of the day it was made, or of the next if it
        // was made in the evening, when somebody had called for the menders.
        self.offers.retain(|o| look.day - o.asked < 2);
        let (Some(purse), Some(yard)) = (self.purse, self.yard) else {
            if look.day - self.asked > 4 {
                tray.book(self.party(), tag::OPEN, BookAct::Open { owner: self.party(), town: self.town });
                self.asked = look.day;
            }
            return;
        };
        let me = self.party();
        if self.is_weekday(look.day) {
            self.jobs.as_agreed(look.books, me, look.day);
            for x in [&mut self.a_year, &mut self.home].into_iter().chain(&mut self.closed) { *x *= 1.0 - 1.0 / rate::WEEKS_IN_YEAR; }
            self.crafts.iter_mut().for_each(|c| c.1 *= 1.0 - 1.0 / rate::WEEKS_IN_YEAR);
            self.closes(look, tray, purse);
            if !self.crafts.is_empty() && look.books.owners(me).is_empty() { self.whose(look, tray); }
            self.takes_home(look, tray);
        }
        if look.turn(self.key, 365, "whose the menders' yard is") { self.whose(look, tray); }
        if self.orders.is_empty() { return; }
        let week = prices::WEEK_DAYS;
        let spoken = 2.0 * week * self.jobs.a_day();
        let free = (look.books.can_pay(purse).to_f64() - spoken).max(0.0);
        if free <= 0.0 { return; }
        let all_in = look.given(&given::MENDERS_WEEKS).max(1.0);
        let mut needs: Vec<Need> = self.orders.goods_left().iter().map(|&(g, n)| Need { good: g, soon: WEEKS_AHEAD.map(|w| n * (w / all_in).min(1.0)), whole: n, weeks_each: 0.0, holds_up: false }).collect();
        let hours = self.hours_left();
        let soon = WEEKS_AHEAD.map(|w| hours.iter().map(|(t, h)| (*t, h * (w / all_in).min(1.0))).collect::<Vec<_>>());
        if let Some(kit) = in_hand::needs(look, soon.each_ref().map(Vec::as_slice)) { in_hand::beside(&mut needs, kit); }
        let by = Buyer { party: self.party(), town: self.town, purse, yard, habit: &self.habit };
        // A leaking roof can wait a week: nothing is lost by a dear one.
        buying::goods(look, tray, &by, &needs, free, 0.0);
        let wants: Vec<(TradeId, f64, f64)> = hours
            .iter()
            .map(|(t, h)| {
                let hired: f64 = self.jobs.hours_after(*t, look.day + 6) * week;
                (*t, (h / all_in - hired).max(0.0), h / all_in)
            })
            .collect();
        buying::hands(look, tray, &by, &wants, free, 0.0, look.luck(self.key, "how long hired"));
    }

    fn is_weekday(&self, day: Day) -> bool { day.of_week() as u64 == self.key.0 % 7 }

    /// The work of a week, on the yard's day. Tells what was finished that took no goods.
    pub fn work(&mut self, look: &Look, tray: &mut Tray) -> Vec<(Minded, f32)> {
        let Some(yard) = self.yard.filter(|_| self.purse.is_some() && self.is_weekday(look.day) && prices::stands(look, self.town)) else { return Vec::new() };
        self.mend(look, tray, yard)
    }

    /// The week's mending, the oldest order first. A good that is wanting holds up only itself: the tiler works on
    /// when the glazier has no glass. Nobody goes on with the roof of an owner who has not paid for last week.
    fn mend(&mut self, look: &Look, tray: &mut Tray, yard: StoreId) -> Vec<(Minded, f32)> {
        if self.orders.is_empty() || !self.doing.is_empty() { return Vec::new(); }
        let shift = look.given(&given::MAKESHIFT);
        self.in_hand.makes_do(look, &mut self.rested);
        let mut rested = self.rested.clone();
        let mut worked: Vec<(TradeId, f64)> = Vec::new();
        let mut lies: Vec<(GoodId, f64)> = self.orders.goods_left().iter().map(|&(g, _)| (g, look.books.has(yard, g).to_f64())).collect();
        let mut takes: Vec<(GoodId, f64)> = Vec::new();
        for o in self.orders.iter().filter(|o| o.owes <= 0.0) {
            let needs: Vec<(TradeId, f64)> = o.hours.iter().filter(|h| h.left > CRUMB).map(|h| (h.of, h.left)).collect();
            let hours = share_by_hours(&needs, &rested, 1.0, shift);
            if hours <= 1e-6 { continue; }
            spend_hours(&mut rested, &needs, hours, shift);
            needs.iter().for_each(|(t, h)| put(&mut worked, *t, h * hours));
            let mut goods = Vec::new();
            for g in o.goods.iter().filter(|g| g.left > CRUMB) {
                let Some(there) = lies.iter_mut().find(|l| l.0 == g.of).filter(|l| l.1 > 0.0) else { continue };
                let n = (g.left * hours).min(there.1);
                there.1 -= n;
                put(&mut takes, g.of, n);
                goods.push((g.of, n));
            }
            if goods.is_empty() && needs.is_empty() { continue; }
            self.doing.push(Doing { tag: o.tag, goods, hours });
        }
        self.in_hand.use_up(look, tray, Party::Project(self.id), yard, &worked);
        let takes: Vec<(GoodId, Amount)> = takes.into_iter().map(|(g, n)| (g, Amount::from_f64(n).min(look.books.has(yard, g)))).filter(|t| t.1.is_some()).collect();
        if takes.is_empty() { return self.did(look, tray, 1.0); }
        // The old gutter comes down when the new one goes up.
        let gives = look.board.leavings(takes.iter().map(|(g, a)| (*g, a.to_f64()))).into_iter().map(|(g, a)| (g, Amount::from_f64(a))).filter(|x| x.1.is_some()).collect();
        tray.book(self.party(), tag::USE, BookAct::Run { store: yard, takes, gives, why: Why::Built, rest: books::Rest::Replaces });
        Vec::new()
    }

    /// The week's work is done, or this share of it. Writes down what it came to at today's prices, asks the owners for it, and says how much sounder everything is.
    pub fn did(&mut self, look: &Look, tray: &mut Tray, ran: f64) -> Vec<(Minded, f32)> {
        let shift = look.given(&given::MAKESHIFT);
        let on_top = self.on_top(look);
        let mut done = Vec::new();
        let did = std::mem::take(&mut self.doing);
        let places: Vec<Option<usize>> = did.iter().map(|d| self.orders.by_number(d.tag)).collect();
        let orders = self.orders.change();
        for (d, at) in did.into_iter().zip(places) {
            let Some(o) = at.map(|at| &mut orders[at]) else { continue };
            for (good, n) in d.goods {
                let Some(g) = o.goods.iter_mut().find(|g| g.of == good) else { continue };
                let n = (n * ran).min(g.left);
                g.left -= n;
                o.done += n * g.each;
                o.comes_to += n * prices::good(look, self.town, good).unwrap_or(g.each) * on_top;
            }
            let share = d.hours * ran;
            let needs: Vec<(TradeId, f64)> = o.hours.iter().map(|h| (h.of, h.left)).collect();
            spend_hours(&mut self.rested, &needs, share, shift);
            for h in &mut o.hours {
                let n = h.left * share;
                h.left -= n;
                o.done += n * h.each;
                o.comes_to += n * prices::hour(look, self.town, h.of) * on_top;
            }
            o.went_on = look.day;
            done.extend(o.tells(tray));
            let asks = Coin::from_f64(o.comes_to - o.paid);
            if let Some(purse) = self.purse.filter(|_| asks.is_some() && o.owner != Party::Nobody) {
                o.owes = asks.to_f64();
                tray.book(Party::Project(self.id), o.tag, BookAct::Pay { from: o.from, to: purse, most: asks, why: mending(look) });
            }
        }
        let keeps = look.given(&given::IDLE_KEEPS);
        self.rested.iter_mut().for_each(|h| h.1 *= keeps);
        done
    }

    /// Orders that are done leave the row, and so do those with which nothing goes on. Whoever owes something for last week is asked again. Where the hands have done what they can and the
    /// tiles have not come for some weeks the owner has his coin back, and need not think of it; the yard goes on asking for them, and he pays when they are on his roof. After a year,
    /// or when he orders the next year's mending, that is over too.
    fn closes(&mut self, look: &Look, tray: &mut Tray, purse: PurseId) {
        let (waits, lies) = (look.given(&given::MENDERS_WEEKS) as i32 * 7, look.given(&given::ORDER_LIES) as i32 * 7);
        let mut over = Vec::new();
        self.orders.change().retain(|o| {
            let idle = look.day - o.went_on;
            let gone = o.owes <= 0.0 && o.is_done() || idle > if o.owes > 0.0 { waits } else if o.waits_for_goods() { calendar::DAYS_IN_YEAR } else { lies };
            if gone { over.push(o.clone()); }
            !gone
        });
        let idle: Vec<Order> = self.orders.change().iter_mut().filter(|o| look.day - o.went_on > waits && o.owes <= 0.0 && o.waits_for_goods() && o.his() > 0.0).map(|o| { let was = o.clone(); o.paid = o.comes_to; was }).collect();
        for o in &idle { self.gives_back(o, purse, tray); }
        for o in &over { self.gives_back(o, purse, tray); }
        for o in &over { self.counts(o); }
        for o in self.orders.iter().filter(|o| o.owes > 0.0) {
            tray.book(self.party(), o.tag, BookAct::Pay { from: o.from, to: purse, most: Coin::from_f64(o.owes), why: mending(look) });
        }
    }

    pub fn bought(&mut self, look: &Look, trade: &board::TradeDone) {
        self.jobs.took_on(look, trade);
    }
}

/// For less than this part of what he wants nobody comes to an owner.
const LEAST_PART: f64 = 0.02;

impl Order {
    /// What has been done since it was last told makes the thing sounder: the part of the whole, by what it is worth.
    fn tells(&mut self, tray: &mut Tray) -> Option<(Minded, f32)> {
        if self.whole <= 0.0 { return None; }
        let (was, now) = ((self.told / self.whole).min(1.0), (self.done / self.whole).min(1.0));
        self.told = self.done;
        if now <= was { return None; }
        let part = (now - was) as f32;
        if let Minded::Link(link) = self.what { tray.way(SELF, tag::OTHER, WayAct::Mend { link, by: self.sounder * part }); }
        if let Minded::Houses(street, _) = self.what {
            // If they have passed to somebody else meanwhile nobody finds them under this name, and it was the new landlord's luck.
            for r in &self.rows {
                let by = r.by.map(|b| (b as f64 * was).round() as i32 - (b as f64 * now).round() as i32);
                if by != [0, 0] { tray.ground(SELF, tag::OTHER, GroundAct::Wear { street, row: r.row, by }); }
            }
        }
        Some((self.what, self.years * part))
    }
}

/// Under what name a payment for mending is entered: as mending bought.
fn mending(look: &Look) -> Why { look.facts.good("repair").map_or(Why::Founded, |g| Why::Bought(look.facts.ware(Ware::Good(g)))) }

impl Building {
    /// The menders of a town, called together when there is first something to mend.
    pub(crate) fn menders_of(&mut self, look: &Look, town: TownId, tray: &mut Tray) -> usize {
        if let Some(i) = self.menders.iter().position(|m| m.town == town) { return i; }
        let id = self.new_id();
        let key = look.board.towns.get(town).map_or(key_of("menders"), |t| t.key).and(key_of("menders").0);
        tray.book(Party::Project(id), tag::OPEN, BookAct::Open { owner: Party::Project(id), town });
        self.menders.push(Menders {
            id,
            key,
            town,
            since: look.day,
            purse: None,
            yard: None,
            asked: look.day,
            habit: Habit::draw(look.givens, look.chance.who(key).why("how a builder reckons"), look.given(&cost::WAITING), look.given(&given::PATIENCE_SPREAD)),
            offers: Vec::new(),
            orders: Orders::default(),
            jobs: Roll::default(),
            rested: Vec::new(),
            in_hand: Default::default(),
            doing: Vec::new(),
            a_year: 0.0,
            crafts: Vec::new(),
            home: 0.0,
            closed: [0.0; 4],
            serial: 0,
        });
        self.fresh.push(id);
        self.menders.len() - 1
    }

    /// Landlords have looked at their houses in a street and want them mended: a hundred orders on a day, and those of one town are nobody's business in another.
    pub(crate) fn mend_houses(&mut self, look: &Look, tray: &mut Tray, calls: &[board::Call]) {
        let mut by_yard: Vec<Vec<(&HousesToMend, Stage)>> = Vec::new();
        for m in calls.iter().filter_map(|c| if let board::Call::MendHouses(m) = c { Some(m) } else { None }) {
            if !prices::stands(look, m.town) { continue; }
            let mut all = Stage { name: "upkeep".to_string(), weeks: rate::WEEKS_IN_YEAR, ..Stage::default() };
            for r in &m.rows {
                let Some(one) = self.wear_of_one(look, m.town, r.row.build, true, m.owner) else { continue };
                one.goods.iter().for_each(|(g, n)| put(&mut all.goods, *g, n * r.work));
                one.hours.iter().for_each(|(t, h)| put(&mut all.hours, *t, h * r.work));
            }
            let at = self.menders_of(look, m.town, tray);
            if by_yard.len() <= at { by_yard.resize_with(at + 1, Vec::new); }
            by_yard[at].push((m, all));
        }
        let trays: Vec<Tray> = self.menders.par_iter_mut().zip(by_yard.par_iter()).map(|(yard, asked)| {
            let mut tray = Tray::new();
            for (m, all) in asked {
                yard.offer(look, &mut tray, Asked { owner: m.owner, what: Minded::Houses(m.street, m.owner), needs: all, times: 1.0, years: 0.0, sounder: 0.0, rows: m.rows.clone(), all: true });
            }
            tray
        }).collect();
        for t in trays { tray.join(t); }
    }

    /// What one of a thing wears in a year in a town. Reckoned anew every few months, since
    /// slates and masons do not change their price from one street to the next.
    ///
    /// It matters whose it is. A council builds of what lasts, and its stone is mended with
    /// stone. Ways are of the same stuff for everybody: ask for those in nobody's name.
    pub(crate) fn wear_of_one(&mut self, look: &Look, town: TownId, build: BuildId, minded: bool, whose: Party) -> Option<Stage> {
        let key = (town, build, minded, matches!(whose, Party::Council(_) | Party::State));
        let old = self.wears.get(&key).filter(|w| look.day - w.0 < 120);
        if let Some(w) = old { return Some(w.1.clone()); }
        let new = wear(look, town, build, 1.0, minded, cost::patience_of(look, whose))?;
        self.wears.insert(key, (look.day, new.clone()));
        Some(new)
    }
}
