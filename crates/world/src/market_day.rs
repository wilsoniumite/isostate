//! Today's markets, all towns at once.
//!
//! Every ware meets in every town on one weekday of its own ([`Look::meets`]). On that day
//! those who would sell it and those who would buy it stand at one stall, and `market` says
//! who gets how much at what price. This file brings them there and carries out what was
//! said: goods and coin change hands at the desk of the town, and whatever is paid later
//! becomes a promise in the books.
//!
//! * **Nobody spends a coin twice.** The stalls of a town open one after another, in an
//!   order shuffled every day. Before each one every buyer's purse is looked into again, and
//!   every seller's shelf.
//! * **Goods go first and coin follows.** Whatever cannot be paid for goes back. So whatever
//!   a list said, nothing is taken that is not there.
//! * **Whoever is trusted pays later.** Who would let whom have goods on trust is found out before the doors open
//!   (`cost::buyer`), like the papers of those who come for a loan. What a buyer's coin does not reach for he has so, and what
//!   he owes for it is written down in the evening.
//! * **What is not paid today is not held against today's purse.** A tenant pays when the
//!   month is over and a borrower has no coin, or would not come. Only for hands is it asked
//!   whether there is a day's wage in the purse.
//!
//! What hangs on one wire or pipe is one market over several towns; see `joined`.

use crate::World;
use crate::joined;
use crate::paid::Crowd;
use crate::wares::Met;
use base::*;
use board::{Board, Done, Look, Received, TradeDone, Tray, Who};
use books::{BookAct, BookDone, Books, Deal, Desk, Leased, Pledge, Terms, Why};
use facts::{Catalogue, GroundKind, LoanKind, Ware};
use market::{Ask, Bid};
use rayon::prelude::*;
use std::sync::Arc;

// ---------------------------------------------------------------- when what meets

/// The wares that meet in each town on each weekday. It never changes, so it is asked once.
#[derive(Clone, Debug, Default)]
pub(crate) struct Stalls { towns: Vec<[Vec<WareId>; 7]> }

impl Stalls {
    /// Rows for the towns that have come onto the board.
    pub fn learn(&mut self, look: &Look) {
        let new: Vec<[Vec<WareId>; 7]> = (self.towns.len()..look.board.towns.len()).into_par_iter().map(|t| week_of(look, TownId::new(t))).collect();
        self.towns.extend(new);
    }

    /// The same by ware, for whoever asks on which day it is.
    pub fn write(&self, today: &mut Arc<board::Today>) {
        if today.weekdays.len() >= self.towns.len() { return; }
        let days = &mut Arc::make_mut(today).weekdays;
        for week in &self.towns[days.len()..] {
            let mut row = vec![0; week.iter().map(Vec::len).sum()];
            for (day, wares) in week.iter().enumerate() { for w in wares { row[w.index()] = day as u8; } }
            days.push(row);
        }
    }

    pub fn on(&self, town: TownId, day: Day) -> &[WareId] {
        self.towns.get(town.index()).map_or(&[], |week| week[day.of_week() as usize].as_slice())
    }

    pub fn meets(&self, town: TownId, ware: WareId, day: Day) -> bool { self.on(town, day).binary_search(&ware).is_ok() }
}

fn week_of(look: &Look, town: TownId) -> [Vec<WareId>; 7] {
    let mut week: [Vec<WareId>; 7] = Default::default();
    for ware in look.facts.wares.ids() {
        week[look.market_day(town, ware) as usize].push(ware);
    }
    week
}

// ---------------------------------------------------------------- lining up

/// Where an ask or a bid lies, in the order of towns and wares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Slip { town: TownId, ware: WareId, tray: u32, at: u32 }

fn line_up<A: Sync>(trays: &[Tray], list: impl Fn(&Tray) -> &[(TownId, WareId, A)], slips: &mut Vec<Slip>) {
    slips.clear();
    for (n, tray) in trays.iter().enumerate() {
        let one = |(at, a): (usize, &(TownId, WareId, A))| Slip { town: a.0, ware: a.1, tray: n as u32, at: at as u32 };
        slips.par_extend(list(tray).par_iter().enumerate().with_min_len(2048).map(one));
    }
    slips.par_sort_unstable();
}

/// All slips of one town, or of one ware in it.
fn of_town(slips: &[Slip], town: TownId) -> &[Slip] {
    let from = slips.partition_point(|s| s.town < town);
    &slips[from..from + slips[from..].partition_point(|s| s.town == town)]
}
fn of_ware(slips: &[Slip], ware: WareId) -> &[Slip] {
    let from = slips.partition_point(|s| s.ware < ware);
    &slips[from..from + slips[from..].partition_point(|s| s.ware == ware)]
}

/// What all stalls of a day have in common.
pub(crate) struct Square<'a> {
    pub day: Day,
    pub facts: &'a Catalogue,
    pub board: &'a Board,
    pub crowd: &'a Crowd,
    /// Of today, and not yet of anybody.
    pub luck: Chance,
    pub trays: &'a [Tray],
    pub asks: &'a [Slip],
    pub bids: &'a [Slip],
    /// What lenders see in the papers of each of those who come for a loan today, by where their slip
    /// lies (`banks::read`), and the most interest that the law allows.
    pub papers: Vec<((u32, u32), banks::Read)>,
    pub interest: Option<Price>,
    /// Who would have goods on trust from whom, stall by stall in the order of towns and wares.
    pub trusts: Vec<Trusts>,
    /// Whoever lets others wait in more than one town today, town by town: what those who come to him there could have on trust, and those in all his towns.
    pub parts: Parts<Party>,
    /// The same of a buyer and a seller who meet in more than one: what the one could have of the other there, and in all those towns.
    pub meet_again: Parts<(Party, Party)>,
    /// Stalls at which something is to be bought for another town out of what is left (`orders`).
    pub sent_for: &'a [(TownId, WareId)],
    /// Whoever wants to hear of every stall.
    pub hears: Option<&'a crate::ear::AtStalls>,
}

/// Of something that is shared out among several towns on one day: what falls to each of them, and all of it.
type Parts<K> = Vec<((K, TownId), [i64; 2])>;

/// The part of a town in so much. All of it for whoever is in no other.
fn part_of<K: Ord + Copy>(parts: &Parts<K>, who: K, town: TownId, all: Coin) -> Coin {
    parts.binary_search_by_key(&(who, town), |p| p.0).map_or(all, |n| { let [here, of] = parts[n].1; Coin((all.0 as i128 * here as i128 / of.max(1) as i128) as i64) })
}

/// Who would have goods on trust from whom at one stall, how much and for how long: by where the slip of the buyer lies, then that
/// of the seller. And what of each seller all of them together could have.
pub(crate) struct Trusts { town: TownId, ware: WareId, all: Vec<((u32, u32), (u32, u32), cost::OnTrust)>, sellers: Vec<(Party, i64)> }

impl Square<'_> {
    pub fn asks_for(&self, town: TownId, ware: WareId) -> impl Iterator<Item = Ask> + '_ {
        of_ware(of_town(self.asks, town), ware).iter().map(move |s| self.trays[s.tray as usize].asks[s.at as usize].2)
    }
    pub fn bids_for(&self, town: TownId, ware: WareId) -> impl Iterator<Item = Bid> + '_ {
        of_ware(of_town(self.bids, town), ware).iter().map(move |s| self.trays[s.tray as usize].bids[s.at as usize].2)
    }
    /// What it costs to make a good in a town, or has gone for in the last years where nobody could make it today.
    pub fn costs(&self, town: TownId, good: GoodId, ware: WareId) -> Option<Price> {
        (town.index() < self.board.costs.rows()).then(|| self.board.costs[(town, good)].cost).flatten().or(self.board.wares[(town, ware)].slow)
    }
}

// ---------------------------------------------------------------- one town

/// The market hall of one town: what came of its day, and room to work in, kept from one
/// day to the next.
#[derive(Default)]
pub(crate) struct Hall {
    pub met: Vec<(WareId, Met)>,
    pub trades: Vec<TradeDone>,
    pub received: Vec<Received>,
    /// Coin by kind of payer and payee, for each ware.
    pub coin: Vec<(Who, Who, Why, Coin)>,
    promised: Vec<Promised>,
    asks: Vec<Ask>,
    bids: Vec<Bid>,
    /// How well lenders like each of those bids, for loans.
    likes: Vec<f64>,
    /// What those who have lent to one of them already still let him have.
    rooms: Vec<market::Room>,
    /// Where the slips of the asks and the bids at a stall lie; who trusts whom there, for how many days, and how much each
    /// seller still lets stand out; and what everybody has let others have on trust today.
    slips: [Vec<(u32, u32)>; 2],
    pairs: Vec<market::Trusted>,
    days: Vec<i32>,
    /// What each pair has agreed on at a stall, and the two people together ([`market::Trusted::with`]); and who they are, to scribble on.
    agreed: Vec<[Coin; 2]>,
    people: Vec<(Party, usize, usize)>,
    /// What each bid got, and what of that was paid today.
    had: Vec<(Amount, Coin)>,
    lets: Vec<Coin>,
    let_out: Vec<(Party, Coin)>,
    /// The same by buyer and seller, in their order: how much somebody trusts somebody holds for all that he fetches there today.
    between: Vec<((Party, Party), Coin)>,
    order: Vec<(u64, WareId)>,
    /// How much of what each asks for is gone to those before, where only whole ones are given.
    parted: Vec<Amount>,
    /// What is offered already at a stall, by shelf or by purse, in the order of their ids.
    before: Vec<(u32, Amount)>,
    /// What nobody has bought of the wares that somebody in another town has sent for, the cheapest first.
    pub left: Vec<(WareId, Ask)>,
}

/// Something agreed today that is still to be written into the books.
struct Promised {
    /// Its place among the trades of the hall.
    trade: usize,
    /// The buyer's place in the list, so that what one buyer has of one seller becomes one
    /// promise and not four.
    bid_at: usize,
    ware: Ware,
    ask: Ask,
    bid: Bid,
    amount: Amount,
    price: Price,
    /// For goods had on trust: when they are to be paid for, and out of which store into which they went.
    days: i32,
    went: Option<(StoreId, StoreId)>,
}

impl Hall {
    fn clear(&mut self) {
        self.met.clear();
        self.trades.clear();
        self.received.clear();
        self.coin.clear();
        self.promised.clear();
        self.let_out.clear();
        self.between.clear();
        self.left.clear();
    }

    /// A market day: one stall after another.
    fn hold(&mut self, town: TownId, mut desk: Desk, stalls: &[WareId], elsewhere: &[(TownId, WareId)], sq: &Square) {
        self.clear();
        let Some(line) = sq.board.towns.get(town) else { return };
        let luck = sq.luck.who(line.key);
        let order = luck.why("order of the stalls");
        self.order.clear();
        self.order.extend(stalls.iter().map(|w| (order.who(sq.facts.ware_key(*w)).draw(), *w)));
        self.order.sort_unstable();
        let (asks, bids) = (of_town(sq.asks, town), of_town(sq.bids, town));
        for n in 0..self.order.len() {
            let ware = self.order[n].1;
            if elsewhere.binary_search(&(town, ware)).is_ok() {
                continue;
            }
            let (asks, bids) = (of_ware(asks, ware), of_ware(bids, ware));
            let met = if asks.is_empty() && bids.is_empty() { Met::default() } else { self.stall(town, ware, asks, bids, &mut desk, luck, sq) };
            self.met.push((ware, met));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn stall(&mut self, town: TownId, ware: WareId, asks: &[Slip], bids: &[Slip], desk: &mut Desk, luck: Chance, sq: &Square) -> Met {
        let kind = sq.facts.wares[ware];
        self.asks.clear();
        self.bids.clear();
        self.before.clear();
        self.slips.iter_mut().for_each(Vec::clear);
        for s in asks {
            let mut ask = sq.trays[s.tray as usize].asks[s.at as usize].2;
            // Nobody sells what is not there, nor the same sack at two prices.
            let (there, out_of) = match kind {
                Ware::Good(good) => match ask.store {
                    Some(store) => (desk.has(store, good), store.0),
                    None => continue,
                },
                // One of a loan is one pound.
                Ware::Loan(_) => (Amount(desk.coin(ask.purse).0), ask.purse.0),
                Ware::Hours(_) | Ware::Room(_) | Ware::Ground(_) => {
                    if ask.amount.is_some() {
                        self.asks.push(ask);
                    }
                    continue;
                }
            };
            // Sellers mostly come in the order of their shelves, and each once.
            let at = self.before.partition_point(|b| b.0 < out_of);
            let known = self.before.get(at).is_some_and(|b| b.0 == out_of);
            let before = if known { self.before[at].1 } else { Amount::NONE };
            ask.amount = ask.amount.min(there - before);
            if ask.amount.is_some() {
                if known { self.before[at].1 += ask.amount } else { self.before.insert(at, (out_of, ask.amount)) }
                self.asks.push(ask);
                self.slips[0].push((s.tray, s.at));
            }
        }
        self.likes.clear();
        self.rooms.clear();
        for s in bids {
            let mut bid = sq.trays[s.tray as usize].bids[s.at as usize].2;
            match kind {
                Ware::Good(_) if bid.store.is_none() => continue,
                Ware::Loan(_) => {
                    // Nobody lends more on a thing than it bears, whatever is asked for on it.
                    let Ok(n) = sq.papers.binary_search_by_key(&(s.tray, s.at), |p| p.0) else { continue };
                    let read = &sq.papers[n].1;
                    let mut left = Amount::from_f64(read.most);
                    for step in &mut bid.steps {
                        step.1 = step.1.min(left);
                        left -= step.1;
                    }
                    if !bid.steps.iter().any(|x| x.1.is_some()) { continue; }
                    self.likes.push(read.likes);
                    for (lender, room) in &read.rooms {
                        // A bank stands there with its coin in several parts, the last of them dearer than the first.
                        let parts = self.asks.iter().filter(|a| a.who == *lender).count().max(1);
                        let at = self.bids.len();
                        self.rooms.extend(self.asks.iter().enumerate().filter(|(_, a)| a.who == *lender).map(|(n, _)| market::Room { bid: at, ask: n, most: Amount::from_f64(room.max(0.0) / parts as f64) }));
                    }
                }
                Ware::Good(_) | Ware::Hours(_) => bid.spend = bid.spend.min(desk.coin(bid.purse)),
                Ware::Room(_) | Ware::Ground(_) => {}
            }
            self.bids.push(bid);
            self.slips[1].push((s.tray, s.at));
        }
        self.rooms.sort_unstable_by_key(|r| (r.bid, r.ask));
        self.pairs.clear();
        self.days.clear();
        if matches!(kind, Ware::Good(_)) { self.who_trusts_whom(town, ware, sq); }

        let luck = luck.who(sq.facts.ware_key(ware));
        let meeting = match (kind, sq.interest) {
            (Ware::Loan(_), most) => market::chosen(&self.asks, &self.bids, most.unwrap_or(Price(i64::MAX)), &self.likes, &self.rooms, luck.why("market")),
            _ => meet(sq.facts, kind, &self.asks, &self.bids, market::OnTrust { pairs: &self.pairs, lets: &self.lets }, luck.why("market")),
        };
        if sq.sent_for.binary_search(&(town, ware)).is_ok() {
            let mut left = self.asks.clone();
            for t in &meeting.trades { left[t.ask].amount -= t.amount; }
            left.sort_by_key(|a| (a.least, a.who));
            self.left.extend(left.into_iter().filter(|a| a.amount.is_some()).map(|a| (ware, a)));
        }
        let costs = if let Ware::Good(good) = kind { sq.costs(town, good, ware) } else { None };
        if let (Ware::Good(good), Some(hears)) = (kind, sq.hears) {
            hears(&crate::ear::Stall { day: sq.day, town, good, costs, asks: &self.asks, bids: &self.bids, trades: &meeting.trades });
        }
        let mut met = Met {
            price: meeting.price,
            offered: self.asks.iter().map(|a| a.amount).sum(),
            next: meeting.next,
            vain: self.told(kind, &meeting, costs, sq.facts),
            ..Met::default()
        };
        if meeting.price.is_none() { return met; }
        let mut coin = Coins::default();
        let first = self.promised.len();
        self.parted.clear();
        self.parted.resize(self.asks.len(), Amount::NONE);
        for t in &meeting.trades {
            let (ask, bid, price) = (self.asks[t.ask], self.bids[t.bid], t.price);
            let done = TradeDone { town, ware, buyer: bid.who, seller: ask.who, amount: t.amount, coin: Coin::NONE, later: Coin::NONE, deal: None, to_work_up: matches!(kind, Ware::Good(_)) && bid.is_to_work_up() };
            match kind {
                Ware::Good(good) => {
                    let (Some(from), Some(to)) = (ask.store, bid.store) else { continue };
                    let mut moved = desk.shift(from, to, good, t.amount);
                    let costs = price.of(moved);
                    if t.later {
                        if !moved.is_some() { continue; }
                        met.sold += moved;
                        met.goes(moved, price, &bid);
                        match self.let_out.binary_search_by_key(&ask.who, |l| l.0) {
                            Ok(n) => self.let_out[n].1 += costs,
                            Err(n) => self.let_out.insert(n, (ask.who, costs)),
                        }
                        match self.between.binary_search_by_key(&(bid.who, ask.who), |b| b.0) {
                            Ok(n) => self.between[n].1 += costs,
                            Err(n) => self.between.insert(n, ((bid.who, ask.who), costs)),
                        }
                        let days = self.pairs.binary_search_by_key(&(t.bid, t.ask), |p| (p.bid, p.ask)).map_or(0, |n| self.days[n]);
                        self.promised.push(Promised { trade: self.trades.len(), bid_at: t.bid, ware: kind, ask, bid, amount: Amount(costs.0), price, days, went: Some((from, to)) });
                        self.trades.push(TradeDone { amount: moved, coin: costs, later: costs, ..done });
                        continue;
                    }
                    let paid = desk.pay(bid.purse, ask.purse, costs);
                    if paid < costs {
                        let worth = price.buys(paid).min(moved);
                        desk.shift(to, from, good, moved - worth);
                        moved = worth;
                    }
                    if !moved.is_some() {
                        continue;
                    }
                    met.sold += moved;
                    met.goes(moved, price, &bid);
                    self.trades.push(TradeDone { amount: moved, coin: paid, ..done });
                    self.paid(ask.who, ask.purse, bid.who, Why::Bought(ware), paid, sq.crowd, &mut coin);
                }
                Ware::Loan(_) => {
                    // The books know no debt to oneself.
                    if ask.who == bid.who { continue; }
                    let lent = desk.pay(ask.purse, bid.purse, Coin(t.amount.0));
                    if !lent.is_some() { continue; }
                    met.sold += Amount(lent.0);
                    self.paid(bid.who, bid.purse, ask.who, Why::Lent, lent, sq.crowd, &mut coin);
                    self.promise(first, t.bid, TradeDone { amount: Amount(lent.0), coin: lent, ..done }, kind, ask, bid, price);
                }
                Ware::Hours(_) | Ware::Room(_) | Ware::Ground(_) => {
                    if ask.who == bid.who { continue; }
                    let amount = match (kind, ask.what) {
                        (Ware::Hours(_), _) => t.amount,
                        // Rooms are let whole. What is over is one more room or none, by luck, so that on the whole everybody has what they
                        // agreed to. It is drawn once for all who share the rooms of one landlord, or two halves would make two rooms.
                        (Ware::Room(_), Some(Leased::Rooms { .. })) => Amount(whole(&mut self.parted[t.ask], t.amount, luck.why("half a room").nth(t.ask as i64)) * ONE),
                        (Ware::Ground(_), Some(_)) => Amount(t.amount.0 / ONE * ONE),
                        _ => Amount::NONE,
                    };
                    if !amount.is_some() { continue; }
                    met.sold += amount;
                    self.promise(first, t.bid, TradeDone { amount, coin: price.of(amount), ..done }, kind, ask, bid, price);
                }
            }
        }
        self.coin.extend(coin.0);
        met
    }

    /// Hears those who went home without. What is made is asked for at what it costs to make as well, and so is what nobody has brought today.
    fn told(&mut self, kind: Ware, met: &market::Meeting, costs: Option<Price>, facts: &Catalogue) -> market::Told {
        let Hall { asks, bids, pairs, lets, had, agreed, .. } = self;
        market::had(bids.len(), &met.trades, had);
        let costs = costs.filter(|_| asks.is_empty() || matches!(kind, Ware::Good(good) if !facts.find.raw[good]));
        let stall = market::Stall { paid: met.paid, asked: met.asked, still: met.still, costs };
        if !matches!(kind, Ware::Good(_)) { return market::told(bids, had, stall, |_| market::For::TheWeek, |n| bids[n].spend); }
        // What those who stand here today would let him have on trust is as good as coin, but for what they have let him have on another slip of his.
        agreed.clear();
        agreed.resize(pairs.len(), [Coin::NONE; 2]);
        for t in met.trades.iter().filter(|t| t.later) {
            let Ok(n) = pairs.binary_search_by_key(&(t.bid, t.ask), |p| (p.bid, p.ask)) else { continue };
            let owes = t.price.of(t.amount);
            agreed[n][0] += owes;
            agreed[pairs[n].with][1] += owes;
        }
        let trusted = |n: usize| {
            let from = pairs.partition_point(|p| p.bid < n);
            let rest = |(at, p): (usize, &market::Trusted)| (p.most - (agreed[p.with][1] - agreed[from + at][0])).at_least_none().min(lets[p.ask]);
            pairs[from..].iter().enumerate().take_while(|(_, p)| p.bid == n).map(rest).sum::<Coin>()
        };
        market::told(bids, had, stall, market::Bid::comes_for, |n| bids[n].spend + trusted(n))
    }

    /// Who would have goods on trust from whom at this stall.
    fn who_trusts_whom(&mut self, town: TownId, ware: WareId, sq: &Square) {
        let Hall { slips, pairs, days, lets, asks, bids, let_out, between, people, .. } = self;
        lets.clear();
        let Ok(stall) = sq.trusts.binary_search_by_key(&(town, ware), |t| (t.town, t.ware)) else { return };
        let mut trusts = sq.trusts[stall].all.as_slice();
        for (n, bid) in slips[1].iter().enumerate() {
            // Both lists are in the order of the slips.
            trusts = &trusts[trusts.partition_point(|t| t.0 < *bid)..];
            for (_, ask, t) in trusts.iter().take_while(|t| t.0 == *bid) {
                let Ok(at) = slips[0].binary_search(ask) else { continue };
                // What he had there at another stall this morning is off it, and what he may yet have in another town today: no town sees what is agreed in the next.
                let two = (bids[n].who, asks[at].who);
                let had = between.binary_search_by_key(&two, |b| b.0).map_or(Coin::NONE, |b| between[b].1);
                let most = (part_of(&sq.meet_again, two, town, t.most) - had).at_least_none();
                if !most.is_some() { continue; }
                pairs.push(market::Trusted { bid: n, ask: at, most, adds: Price::from_f64(t.adds), with: 0 });
                days.push(t.days);
            }
        }
        if pairs.is_empty() { return; }
        market::same_two(pairs, bids, people);
        lets.extend(asks.iter().map(|a| {
            let all = sq.board.trust.binary_search_by_key(&a.who, |l| l.0).map_or(Coin::NONE, |n| sq.board.trust[n].1.lets);
            // No town sees what is agreed in another while the halls are open. So a house that stands in several of them lets stand out in each its part by
            // those who come to it there, and in all of them no more than it means to.
            (part_of(&sq.parts, a.who, town, all) - let_out.binary_search_by_key(&a.who, |l| l.0).map_or(Coin::NONE, |n| let_out[n].1)).at_least_none()
        }));
    }

    /// Notes that somebody was paid.
    #[allow(clippy::too_many_arguments)]
    pub fn paid(&mut self, to: Party, purse: PurseId, from: Party, why: Why, much: Coin, crowd: &Crowd, coin: &mut Coins) {
        // A family that buys what it sells has been paid by nobody.
        if much.is_some() && to != from {
            self.received.push(Received { to, purse, from, why, coin: much });
            coin.add(crowd.who(from), crowd.who(to), why, much);
        }
    }

    /// A trade that is paid for later. What the same two have agreed on at this stall already
    /// grows by it.
    #[allow(clippy::too_many_arguments)]
    fn promise(&mut self, first: usize, bid_at: usize, trade: TradeDone, ware: Ware, ask: Ask, bid: Bid, price: Price) {
        let alike = |p: &&mut Promised| p.ask.who == ask.who && p.ask.purse == ask.purse && p.ask.what == ask.what;
        if let Some(p) = self.promised[first..].iter_mut().rev().take_while(|p| p.bid_at == bid_at).find(alike) {
            // A lender asks more for the second hundred than for the first. It is one loan all the same,
            // at what the two come to together.
            let (a, b) = (p.amount.0 as i128, trade.amount.0 as i128);
            p.price = Price(((p.price.0 as i128 * a + price.0 as i128 * b) / (a + b).max(1)) as i64);
            p.amount += trade.amount;
            let t = &mut self.trades[p.trade];
            t.amount += trade.amount;
            t.coin += trade.coin;
            return;
        }
        self.promised.push(Promised { trade: self.trades.len(), bid_at, ware, ask, bid, amount: trade.amount, price, days: bid.days, went: None });
        self.trades.push(trade);
    }
}

/// How a price comes about for each kind of ware (`market`, "Two ways to a price"). What is raw is sold in
/// a crowd at the price of the day, and so are hours, rooms and ground. What is made stands on a
/// shelf with its price on it, and a lender says what he asks.
pub(crate) fn meet(facts: &Catalogue, kind: Ware, asks: &[Ask], bids: &[Bid], trust: market::OnTrust, luck: Chance) -> market::Meeting {
    let posted = match kind {
        Ware::Good(good) => !facts.find.raw.get(good).copied().unwrap_or(false),
        Ware::Loan(_) => true,
        Ware::Hours(_) | Ware::Room(_) | Ware::Ground(_) => false,
    };
    if posted { market::posted(asks, bids, trust, luck) } else { market::meet(asks, bids, trust, luck) }
}

/// Coin of one stall by kinds of people: a handful of pairs.
#[derive(Default)]
pub(crate) struct Coins(pub Vec<(Who, Who, Why, Coin)>);

impl Coins {
    fn add(&mut self, from: Who, to: Who, why: Why, coin: Coin) {
        match self.0.iter_mut().find(|c| (c.0, c.1) == (from, to) && c.2 == why) {
            Some(c) => c.3 += coin,
            None => self.0.push((from, to, why, coin)),
        }
    }
}

/// So many whole ones of an amount, for the next of those who share something of which so much is `gone`: the part that is over counts by a luck that is one and the same for all of them. All
/// together have no more than there is, and each on the mean what he agreed to.
fn whole(gone: &mut Amount, amount: Amount, luck: Chance) -> i64 {
    let over = luck.below(ONE as u64) as i64;
    let before = (gone.0 + over) / ONE;
    *gone += amount;
    (gone.0 + over) / ONE - before
}

// ---------------------------------------------------------------- promises

/// Days between two payments: wages by the week, rent of rooms and what is owed on loans by
/// the month, rent of ground by the quarter.
const WEEK: i32 = 7;
const MONTH: i32 = 30;
const QUARTER: i32 = 91;

/// What was agreed, as the books want it. Whoever bid is who pays.
fn deal_of(p: &Promised, ware: WareId, day: Day, board: &Board) -> Option<Deal> {
    let (every, terms) = match p.ware {
        Ware::Hours(trade) => (WEEK, Terms::Job { trade, hours_a_day: p.amount, wage: p.price }),
        Ware::Room(_) => {
            let Some(Leased::Rooms { street, .. }) = p.ask.what else { return None };
            (MONTH, Terms::Lease { what: Leased::Rooms { street, rooms: (p.amount.0 / ONE) as u32 }, a_month: ByMonth::of(p.price.of(p.amount)) })
        }
        Ware::Ground(_) => {
            let what = match p.ask.what? {
                Leased::Farm { tract, .. } => Leased::Farm { tract, m2: p.amount.0 / ONE },
                other => other,
            };
            (QUARTER, Terms::Lease { what, a_month: ByMonth::of(Coin(p.price.of(p.amount).0 / 12)) })
        }
        Ware::Loan(kind) => {
            let against = p.bid.pledge?;
            // A family that borrows on its field until its corn is sold has nothing to pay with before: it pays in one sum on the last
            // day. By the month it would bring back in spring the coin that was to feed it until the harvest.
            let every = if matches!((p.bid.who, against), (Party::Group(_), Pledge::Ground(_))) { p.bid.days.max(1) } else { MONTH };
            (every, loan(kind, Coin(p.amount.0), p.price, p.bid.days, against))
        }
        // Paid for in one sum on the last day.
        Ware::Good(good) => (MONTH, Terms::Trust { owed: Coin(p.amount.0), good, backs: Vec::new() }),
    };
    let key = board.key_of(p.bid.who).and(board.key_of(p.ask.who).0).and(ware.0 as u64).and(day.0 as i64 as u64).and(p.amount.0 as u64);
    Some(Deal {
        key,
        from: p.bid.who,
        from_purse: p.bid.purse,
        to: p.ask.who,
        to_purse: p.ask.purse,
        terms,
        since: day,
        until: (p.days > 0).then(|| day + p.days),
        every,
        behind: Coin::NONE,
        missed: 0,
        ended: None,
    })
}

/// How much of a promise somebody gets for so many pounds of coin, at so much a year for the wait.
fn face(books: &Books, id: DealId, coin: Coin, rate: Price, day: Day) -> Coin {
    let days = books.get_deal(id).and_then(|d| d.until).map_or(0, |u| (u - day).max(0));
    let year = ONE as i128 * base::calendar::DAYS_IN_YEAR as i128;
    let with = year + rate.0.max(0) as i128 * days as i128;
    Coin(((coin.0.max(0) as i128 * with + year - 1) / year) as i64)
}

fn loan(kind: LoanKind, lent: Coin, rate: Price, days: i32, against: Pledge) -> Terms {
    Terms::Loan { kind, lent, owed: lent, rate, days, against }
}

/// Writes down what a hall has agreed. What the books will not take is taken back.
fn write_down(hall: &mut Hall, books: &mut Books, day: Day, board: &Board) {
    let Hall { promised, trades, .. } = hall;
    for p in promised.drain(..) {
        let ware = trades[p.trade].ware;
        // Whoever brought a promise that others made to him has passed it on, and owes nothing for what he got for it.
        let done = match (p.ware, p.bid.pledge) {
            (Ware::Loan(_), Some(Pledge::Promise(id))) => Some(books.act(BookAct::HandOn { deal: id, purse: p.ask.purse, much: face(books, id, Coin(p.amount.0), p.price, day) }, day)),
            // Only a landlord whose lease with the farms runs out brings fields to market.
            (Ware::Ground(GroundKind::Farm), _) => deal_of(&p, ware, day, board).map(|d| books.act(BookAct::LetAnew(d), day)),
            _ => deal_of(&p, ware, day, board).map(|d| books.act(BookAct::Agree(d), day)),
        };
        match done {
            Some(BookDone::Agreed(id)) => trades[p.trade].deal = Some(id),
            _ => {
                if matches!(p.ware, Ware::Loan(_)) {
                    books.act(BookAct::Pay { from: p.bid.purse, to: p.ask.purse, most: Coin(p.amount.0), why: Why::Repaid }, day);
                }
                if let (Ware::Good(good), Some((from, to))) = (p.ware, p.went) {
                    books.act(BookAct::Move { from: to, to: from, good, most: trades[p.trade].amount, why: Why::Sold }, day);
                }
                trades[p.trade].amount = Amount::NONE;
            }
        }
    }
    trades.retain(|t| t.amount.is_some());
}

// ---------------------------------------------------------------- the whole day

/// Rows in the order of a key, the earlier first among equals. Sorts short marks and not
/// the rows, which are long.
pub(crate) fn in_order<T: Copy + Send + Sync>(rows: &[T], key: impl Fn(&T) -> u64 + Sync, marks: &mut Vec<(u64, u32)>, out: &mut Vec<T>) {
    rows.par_iter().enumerate().map(|(n, row)| (key(row), n as u32)).collect_into_vec(marks);
    marks.par_sort_unstable();
    marks.par_iter().map(|m| rows[m.1 as usize]).collect_into_vec(out);
}

/// Everybody who would buy on trust today, beside everybody who sells what he wants and would let him. One who came with two
/// lots of a thing at two prices lets others have the first so.
///
/// Whoever buys comes to a dozen stalls, and whoever sells has a dozen things: each is looked up once for the whole day, and only what
/// the two are to one another is asked at every stall.
fn who_trusts_whom(look: &Look, trays: &[Tray], stalls: &Stalls, asks: &[Slip], bids: &[Slip]) -> Vec<Trusts> {
    if look.board.trust.is_empty() { return Vec::new(); }
    let bid_of = |s: &Slip| &trays[s.tray as usize].bids[s.at as usize].2;
    let ask_of = |s: &Slip| &trays[s.tray as usize].asks[s.at as usize].2;
    let wants: Vec<&Slip> = bids.iter().filter(|s| matches!(look.facts.wares[s.ware], Ware::Good(_)) && bid_of(s).pays() > 0 && stalls.meets(s.town, s.ware, look.day)).collect();
    // They lie in the order of towns and wares, so those who came to one stall lie together.
    let at_stalls: Vec<&[&Slip]> = wants.chunk_by(|a, b| (a.town, a.ware) == (b.town, b.ware)).collect();
    let everybody = |who: Vec<Party>| { let mut who = who; who.sort_unstable(); who.dedup(); who };
    let buyers = everybody(wants.iter().map(|s| bid_of(s).who).collect());
    let mut kinds: Vec<Party> = Vec::new();
    for who in &buyers { if !kinds.iter().any(|k| std::mem::discriminant(k) == std::mem::discriminant(who)) { kinds.push(*who); } }
    let sellers = everybody(at_stalls.iter().flat_map(|here| of_ware(of_town(asks, here[0].town), here[0].ware)).map(|s| ask_of(s).who).collect());
    let buys: Vec<Option<cost::Buyer>> = buyers.par_iter().map(|who| cost::buyer(look, *who)).collect();
    // Most of what is sold is sold by somebody who lets nobody wait.
    let gives: Vec<cost::Seller> = sellers.par_iter().filter_map(|who| cost::seller(look, *who, &kinds)).collect();
    at_stalls
        .into_par_iter()
        .filter_map(|here| {
            let (town, ware) = (here[0].town, here[0].ware);
            let Ware::Good(good) = look.facts.wares[ware] else { return None };
            let lasts = cost::waits_at_most(look, good);
            let mut there: Vec<(usize, &Slip)> = of_ware(of_town(asks, town), ware).iter().filter_map(|a| Some((gives.binary_search_by_key(&ask_of(a).who, |g| g.who).ok()?, a))).collect();
            let mut seen = vec![false; gives.len()];
            there.retain(|a| !std::mem::replace(&mut seen[a.0], true));
            if there.is_empty() { return None; }
            let (mut all, mut sellers) = (Vec::new(), vec![0i64; there.len()]);
            for s in here {
                let bid = bid_of(s);
                let Some(buyer) = buyers.binary_search(&bid.who).ok().and_then(|n| buys[n].as_ref()) else { continue };
                for ((n, a), sum) in there.iter().zip(&mut sellers) {
                    let Some(t) = buyer.trusted_by(look, &gives[*n], lasts, bid.pays()) else { continue };
                    *sum = sum.saturating_add(t.most.0);
                    all.push(((s.tray, s.at), (a.tray, a.at), t));
                }
            }
            let sellers = there.iter().zip(sellers).filter(|s| s.1 > 0).map(|((n, _), sum)| (gives[*n].who, sum)).collect();
            (!all.is_empty()).then_some(Trusts { town, ware, all, sellers })
        })
        .collect()
}

/// Who of these comes to more than one town today, and how much of his is in each ([`Square::parts`], [`Square::meet_again`]).
fn in_several_towns<K: Ord + Copy>(mut all: Vec<(K, TownId, i64)>) -> Parts<K> {
    all.sort_unstable();
    let several = all.chunk_by(|a, b| a.0 == b.0).filter(|his| his[0].1 != his[his.len() - 1].1);
    several.flat_map(|his| {
        let sum = |some: &[(K, TownId, i64)]| some.iter().fold(0i64, |sum, x| sum.saturating_add(x.2));
        let of = sum(his);
        his.chunk_by(|a, b| a.1 == b.1).map(move |here| ((here[0].0, here[0].1), [sum(here), of]))
    }).collect()
}

impl World {
    /// Holds today's markets with what lies on the trays.
    pub(crate) fn markets(&mut self, trays: &[Tray], done: &mut Done) {
        let (day, towns) = (self.day, self.board.towns.len());
        self.take_orders(trays);
        let sent_for = self.sent_for();
        {
            let _step = watch!("markets/lined up");
            line_up(trays, |t| t.asks.as_slice(), &mut self.bench.asks);
            line_up(trays, |t| t.bids.as_slice(), &mut self.bench.bids);
        }
        let nets = {
            let _step = watch!("markets/wires and pipes");
            let look = look!(self);
            self.bench.lines.nets(&look)
        };
        let joint = joined::meeting_today(&nets, &self.bench.stalls, &self.facts, day);
        let mut elsewhere: Vec<(TownId, WareId)> = joint.iter().flat_map(|j| j.towns.iter().map(|t| (*t, j.ware))).collect();
        elsewhere.sort_unstable();

        let papers = {
            let _step = watch!("markets/papers read");
            let look = look!(self);
            let kinds = Ware::LOANS.map(|k| (self.facts.ware(Ware::Loan(k)), k));
            let asked: Vec<(&Slip, LoanKind)> = self.bench.bids.iter().filter_map(|s| {
                let kind = kinds.iter().find(|k| k.0 == s.ware)?.1;
                self.bench.stalls.meets(s.town, s.ware, day).then_some((s, kind))
            }).collect();
            let mut papers: Vec<((u32, u32), banks::Read)> = asked.par_iter().filter_map(|(s, kind)| {
                let bid = trays[s.tray as usize].bids[s.at as usize].2;
                let asks: f64 = bid.steps.iter().map(|x| x.1.to_f64()).sum();
                Some(((s.tray, s.at), banks::read(&look, s.town, bid.who, *kind, bid.pledge?, asks)))
            }).collect();
            papers.sort_unstable_by_key(|p| p.0);
            papers
        };
        let trusts = {
            let _step = watch!("markets/who trusts whom");
            let look = look!(self);
            who_trusts_whom(&look, trays, &self.bench.stalls, &self.bench.asks, &self.bench.bids)
        };
        let parts = in_several_towns(trusts.iter().flat_map(|t| t.sellers.iter().map(|(who, most)| (*who, t.town, *most))).collect());
        let meet_again = {
            // Whoever buys in two towns of one house has found it in both.
            let roams = |who: Party, town: TownId| parts.binary_search_by_key(&(who, town), |p| p.0).is_ok();
            let of = |t: &Trusts| t.all.iter().filter_map(|(bid, ask, x)| {
                let seller = trays[ask.0 as usize].asks[ask.1 as usize].2.who;
                roams(seller, t.town).then(|| ((trays[bid.0 as usize].bids[bid.1 as usize].2.who, seller), t.town, x.most.0))
            }).collect::<Vec<_>>();
            if parts.is_empty() { Vec::new() } else { in_several_towns(trusts.par_iter().flat_map_iter(of).collect()) }
        };
        let interest = cost::interest_most(&look!(self)).map(Price::from_f64);
        let mut halls = std::mem::take(&mut self.bench.halls);
        halls.resize_with(towns, Hall::default);
        let square = Square {
            day,
            facts: &self.facts,
            board: &self.board,
            crowd: &self.bench.crowd,
            luck: Chance::new(self.seed).on(day).why("markets"),
            trays,
            asks: &self.bench.asks,
            bids: &self.bench.bids,
            papers,
            interest,
            trusts,
            parts,
            meet_again,
            sent_for: &sent_for,
            hears: self.bench.at_stalls.as_ref(),
        };
        let stalls = &self.bench.stalls;
        let desks = {
            let _step = watch!("markets/desks");
            self.books.desks(towns)
        };
        let held = watch!("markets/held");
        halls.par_iter_mut().zip(desks).enumerate().for_each(|(n, (hall, desk))| {
            let _step = watch!("markets/held/in a town");
            let town = TownId::new(n);
            hall.hold(town, desk, stalls.on(town, day), &elsewhere, &square);
        });

        drop(held);

        // From here on one after another, in the order of the towns.
        let written = watch!("markets/written down");
        for j in &joint {
            joined::hold(j, &nets[j.net], &mut halls, &square, &mut self.books, &mut self.ways, &mut self.figures);
        }
        self.serve_orders(&sent_for, &mut halls, &mut done.errands);
        for hall in &mut halls {
            write_down(hall, &mut self.books, day, &self.board);
            for (from, to, why, coin) in &hall.coin {
                self.coin.add(*from, *to, *why, *coin);
            }
            self.bench.received.extend_from_slice(&hall.received);
        }
        drop(written);
        let _step = watch!("markets/trades sorted");
        self.bench.trades.clear();
        for hall in &halls {
            self.bench.trades.extend_from_slice(&hall.trades);
        }
        self.note_served();
        in_order(&self.bench.trades, |t| books::key_of_party(t.buyer).0, &mut self.bench.marks, &mut done.trades);
        self.bench.halls = halls;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A house sells in two towns today and a works in one.
    #[test]
    fn what_a_house_lets_stand_out_is_shared_out_among_its_towns() {
        let (house, works) = (Party::Merchant(MerchantId(1)), Party::Works(WorksId(1)));
        let (here, there) = (TownId(0), TownId(3));
        let parts = in_several_towns(vec![(works, here, 5), (house, here, 10), (works, here, 5), (house, here, 20), (house, there, 70)]);
        assert_eq!(parts, [((house, here), [30, 100]), ((house, there), [70, 100])]);
        // And what one may have of it in both together is no more than in one of them.
        let may = |who: Party, town: TownId| part_of(&parts, who, town, Coin(50));
        assert_eq!([may(house, here), may(house, there), may(works, here)], [Coin(15), Coin(35), Coin(50)]);
    }

    /// Two families share the last three rooms of a house, and five the last two.
    #[test]
    fn no_more_rooms_are_let_than_there_are() {
        for round in 0..500 {
            for (rooms, families) in [(3, 2), (2, 5)] {
                let (mut gone, each) = (Amount::NONE, Amount(rooms * ONE / families));
                let mut let_to = || whole(&mut gone, each, Chance::new(round));
                let all: Vec<i64> = (0..families).map(|_| let_to()).collect();
                assert_eq!(all.iter().sum::<i64>(), rooms, "{all:?}");
                assert!(all.iter().all(|n| (n * ONE - each.0).abs() < ONE));
            }
        }
    }
}
