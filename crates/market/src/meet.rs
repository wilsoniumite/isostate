//! One market day in one ware.
//!
//! Some twenty thousand of these are held every day of a grown region, most of them with a
//! handful of asks and some dozens of bids. So nothing is sorted that need not be, the price
//! is found by asking "how much would you all take at this price?" a few times, and the lists
//! for scribbling on are kept by each thread from one meeting to the next.
//!
//! Prices and amounts are whole numbers all the way through. Two machines find the same price.

use crate::{Ask, Bid, Meeting, OnTrust, Trade, Trusted};
use base::*;
use std::cell::RefCell;

/// What a thread scribbles on. Emptied at the start of every meeting.
#[derive(Default)]
struct Slate {
    /// Asks from the cheapest up: least, luck, place in the list.
    sources: Vec<(i64, u64, u32)>,
    /// Each different ask, and how much there is up to it, itself included.
    levels: Vec<(i64, i64)>,
    /// Bidders in the order of their luck.
    buyers: Vec<(u64, u32)>,
    /// How much each of all who bid would take at the price that was found.
    takes: Vec<i64>,
    /// How much each of them gets.
    gets: Vec<(u32, i64)>,
    /// Prices at which somebody changes their mind.
    marks: Vec<i64>,
    /// What is left behind each door, and what each buyer has bought so far and has left to spend.
    left: Vec<i64>,
    got: Vec<(i64, i64)>,
    /// What each seller still lets stand out, and each two of them between themselves.
    lets: Vec<i64>,
    trusts: Vec<i64>,
    /// Whoever is trusted at doors that are open today: his luck, his place in the list, the place of the door in the
    /// line and which of the pairs it is. In this order, so that each has his own together, the cheapest first.
    doors: Vec<(u64, u32, u32, u32)>,
    /// Who goes when: how keen, whose turn among equals, which buyer, and for how much if not for all.
    errands: Vec<(i64, u32, u32, Option<i64>)>,
}

thread_local! {
    static SLATE: RefCell<Slate> = RefCell::new(Slate::default());
}

pub(crate) fn posted(asks: &[Ask], bids: &[Bid], trust: OnTrust, luck: Chance) -> Meeting {
    SLATE.with_borrow_mut(|slate| by_the_door(slate, asks, bids, trust, luck, None))
}

pub(crate) fn chosen(asks: &[Ask], bids: &[Bid], most: Price, likes: &[f64], rooms: &[crate::Room], luck: Chance) -> Meeting {
    SLATE.with_borrow_mut(|slate| by_the_door(slate, asks, bids, OnTrust::default(), luck, Some((most, likes, rooms))))
}

pub(crate) fn meet(asks: &[Ask], bids: &[Bid], trust: OnTrust, luck: Chance) -> Meeting {
    SLATE.with_borrow_mut(|slate| held(slate, asks, bids, trust, luck))
}

fn held(slate: &mut Slate, asks: &[Ask], bids: &[Bid], trust: OnTrust, luck: Chance) -> Meeting {
    let mut out = Meeting::default();
    let offered = line_up(slate, asks, luck.why("among sellers"));
    out.left = Amount(offered);
    let Some(first) = slate.levels.first().copied() else {
        // Nobody sells. What was wanted is told all the same, each step at its own price, and
        // all of it is what somebody could sell who made it.
        (out.unmet, out.to_keep) = wished(bids);
        out.short = out.unmet;
        out.turned_away = in_earnest(bids, i64::MAX);
        return out;
    };
    let among = luck.why("among buyers");
    let Slate { sources, levels, marks, left, lets, doors, .. } = slate;
    who_is_trusted(doors, left, sources, asks.len(), bids, trust, among);
    let mut crowd = Crowd { asks, bids, trust, sources, doors, left, lets };

    // The first source that is not used up at its own ask. Going up the line, buyers fall
    // away and goods are added, so once it is so it stays so, and the line can be halved. With trust there can be
    // more than one such place, since a dearer door may trust somebody whom no cheaper one does; any of them will do.
    let (mut from, mut to) = (0, levels.len());
    while from < to {
        let middle = (from + to) / 2;
        let (ask, there) = levels[middle];
        if crowd.wants(ask) < there { to = middle } else { from = middle + 1 }
    }
    let before = if from == 0 { 0 } else { levels[from - 1].1 };

    let (price, there) = match levels.get(from).copied() {
        // It is needed, and not all of it: its ask is the price.
        Some((ask, there)) if crowd.wants(ask) > before => (ask, there),
        // Even the cheapest asks more than anybody gives.
        _ if from == 0 => {
            out.next = Some(Price(first.0));
            out.turned_away = in_earnest(bids, i64::MAX);
            only_his_own(&mut out, asks, bids);
            return out;
        }
        // All that are needed are used up. The price climbs, at most to the next source.
        next => {
            let last = levels[from - 1].0;
            let most = next.map_or_else(|| keenest(bids, i64::MAX, !crowd.doors.is_empty()).map_or(last, |p| p.0.max(last)), |n| n.0);
            out.short = Amount((crowd.would_have(last) - before).max(0));
            (climb(marks, &mut crowd, before, last, most), before)
        }
    };

    let wanted = crowd.wants(price);
    let sold = wanted.min(there);
    out.price = Some(Price(price));
    out.unmet = Amount(wanted - sold);
    crowd.each_takes(&mut slate.takes, price);
    who_gets(slate, bids, price, sold, among);
    if wanted > sold { out.to_keep = Amount(slate.gets.iter().filter(|g| bids[g.0 as usize].is_to_keep()).fold(0i64, |sum, g| sum.saturating_add((slate.takes[g.0 as usize] - g.1).max(0)))); }
    let (sold, next) = if slate.doors.is_empty() { pair_up(slate, asks, bids, price, &mut out.trades) } else { pair_on_trust(slate, asks, bids, trust, price, &mut out.trades) };
    // Bills too small to be written may have been all there was.
    if sold <= 0 { out.price = None; }
    out.sold = Amount(sold);
    out.left = Amount(offered - sold);
    out.next = next.map(Price);
    out.turned_away = if out.unmet.is_some() { Some(Price(price)) } else { in_earnest(bids, price) };
    out
}

/// Puts the asks in line, the cheapest first, and adds up what there is. Says how much that is.
fn line_up(slate: &mut Slate, asks: &[Ask], luck: Chance) -> i64 {
    slate.sources.clear();
    slate.levels.clear();
    for (i, ask) in asks.iter().enumerate() {
        if ask.amount.0 > 0 {
            slate.sources.push((ask.least.0.max(0), luck.who(books::key_of_party(ask.who)).draw(), i as u32));
        }
    }
    slate.sources.sort_unstable();
    let mut there = 0i64;
    for (least, _, i) in &slate.sources {
        there = there.saturating_add(asks[*i as usize].amount.0);
        match slate.levels.last_mut() {
            Some(level) if level.0 == *least => level.1 = there,
            _ => slate.levels.push((*least, there)),
        }
    }
    there
}

// ---------------------------------------------------------------- buyers

/// How much one buyer takes at a price: every step that goes so high, as far as their coin.
#[inline]
fn want(bid: &Bid, price: i64) -> i64 {
    let mut amount = 0i64;
    for (most, more) in &bid.steps {
        if most.0 >= price && more.0 > 0 {
            amount = amount.saturating_add(more.0);
        }
    }
    within(amount, bid.spend.0, price)
}

/// How much of something a buyer would have at a price, whatever he can pay.
#[inline]
fn up_to(bid: &Bid, price: i64) -> i64 { bid.steps.iter().filter(|(p, a)| p.0 >= price && a.0 > 0).fold(0i64, |s, x| s.saturating_add(x.1.0)) }

/// Everybody who has come to buy, asked again and again what they would take at some price.
///
/// Trust is not coin. It counts only as far as it can be used: with the one who gives it, for what lies at his stall, up to
/// what he lets stand out in all, and for no more than the buyer would have at the dearer price that he is asked for the
/// wait. Once it was counted as so much more in the purse. Then the price of corn climbed to the highest that a house
/// without a penny had named; on trust it was dearer still, so that house did not buy either, and those who had come with
/// coin went home hungry from a full stall.
struct Crowd<'a> {
    asks: &'a [Ask],
    bids: &'a [Bid],
    trust: OnTrust<'a>,
    sources: &'a [(i64, u64, u32)],
    doors: &'a [(u64, u32, u32, u32)],
    left: &'a mut Vec<i64>,
    lets: &'a mut Vec<i64>,
}

impl Crowd<'_> {
    /// How much all of them take at a price.
    fn wants(&mut self, price: i64) -> i64 {
        let with_coin = self.bids.iter().fold(0i64, |sum, b| sum.saturating_add(want(b, price)));
        if self.doors.is_empty() { return with_coin; }
        (self.left.clear(), self.left.extend(self.sources.iter().map(|s| self.asks[s.2 as usize].amount.0)));
        with_coin.saturating_add(self.beside_coin(price, |_, _| ()))
    }

    /// The same if there were enough of it at every stall that is open at this price.
    fn would_have(&mut self, price: i64) -> i64 {
        let with_coin = self.bids.iter().fold(0i64, |sum, b| sum.saturating_add(want(b, price)));
        (self.left.clear(), self.left.resize(self.sources.len(), i64::MAX));
        with_coin.saturating_add(self.beside_coin(price, |_, _| ()))
    }

    /// How much each of them takes.
    fn each_takes(&mut self, takes: &mut Vec<i64>, price: i64) {
        (takes.clear(), takes.extend(self.bids.iter().map(|b| want(b, price))));
        if self.doors.is_empty() { return; }
        (self.left.clear(), self.left.extend(self.sources.iter().map(|s| self.asks[s.2 as usize].amount.0)));
        self.beside_coin(price, |bid, more| takes[bid] += more);
    }

    /// What trust adds to what they can pay for.
    fn beside_coin(&mut self, price: i64, mut tells: impl FnMut(usize, i64)) -> i64 {
        new_day(self.lets, self.asks.len(), self.trust);
        let mut sum = 0i64;
        for his in self.doors.chunk_by(|a, b| a.1 == b.1) {
            let bid = &self.bids[his[0].1 as usize];
            let all = up_to(bid, price);
            let coin = within(all, bid.spend.0, price);
            let mut trusted = 0;
            has_on_trust(his, self.sources, self.trust, bid, all, coin, price, self.left, self.lets, |_, amount, _| trusted += amount);
            let more = if bid.pays() == crate::TRUST_FIRST { trusted + (all - trusted).min(coin) - coin } else { trusted };
            if more > 0 {
                tells(his[0].1 as usize, more);
                sum = sum.saturating_add(more);
            }
        }
        sum
    }
}

/// Goes with one buyer to every door where he is trusted, the cheapest first, and tells what he has there on trust: which
/// of the pairs, how much, and at what price. `all` is what he would have in all, and `coin` how much of that he can pay for.
/// The keenest steps are paid with coin, or, for whoever would rather keep his coin, had on trust. Of the rest he wants no
/// more than he would have at the dearer price, in all and not at each door; and nobody sells below his own ask because
/// he trusts somebody.
#[allow(clippy::too_many_arguments)]
fn has_on_trust(his: &[(u64, u32, u32, u32)], sources: &[(i64, u64, u32)], trust: OnTrust, bid: &Bid, all: i64, coin: i64, price: i64, left: &mut [i64], lets: &mut [i64], mut tells: impl FnMut(usize, i64, i64)) {
    let mut had = if bid.pays() == crate::TRUST_FIRST { 0 } else { coin };
    for (_, _, door, pair) in his {
        let (door, pair) = (*door as usize, *pair as usize);
        if had >= all || sources[door].0 > price { break; }
        let t = &trust.pairs[pair];
        let dear = t.price(price);
        let amount = all.min(up_to(bid, dear)).saturating_sub(had).min(left[door]);
        if amount <= 0 { continue; }
        let amount = within(amount, t.most.0.min(lets[t.ask]), dear);
        if amount <= 0 { continue; }
        let owes = costs(amount, dear);
        if owes < crate::LEAST_BILL.0 { continue; }
        lets[t.ask] -= owes;
        left[door] -= amount;
        had += amount;
        tells(pair, amount, dear);
    }
}

/// What each seller lets stand out in all when nobody has had anything yet.
fn new_day(lets: &mut Vec<i64>, asks: usize, trust: OnTrust) {
    lets.clear();
    lets.extend((0..asks).map(|n| trust.lets.get(n).map_or(0, |c| c.0.max(0))));
}

/// Puts whoever is trusted at a door that is open today in the order of their luck, each with his doors from the cheapest up.
fn who_is_trusted(doors: &mut Vec<(u64, u32, u32, u32)>, place: &mut Vec<i64>, sources: &[(i64, u64, u32)], asks: usize, bids: &[Bid], trust: OnTrust, among: Chance) {
    doors.clear();
    if trust.pairs.is_empty() { return; }
    (place.clear(), place.resize(asks, -1));
    for (n, s) in sources.iter().enumerate() { place[s.2 as usize] = n as i64; }
    for (n, his) in trust.pairs.chunk_by(|a, b| a.bid == b.bid).scan(0, |n, his| { let from = *n; *n += his.len(); Some((from, his)) }) {
        let mut luck = None;
        for (m, t) in his.iter().enumerate().filter(|(_, t)| t.most.0 > 0 && place[t.ask] >= 0) {
            let luck = *luck.get_or_insert_with(|| among.who(books::key_of_party(bids[t.bid].who)).draw());
            doors.push((luck, t.bid as u32, place[t.ask] as u32, (n + m) as u32));
        }
    }
    doors.sort_unstable();
}

/// So much of an amount as the coin pays for. Asks for a division only when it has to.
#[inline]
fn within(amount: i64, spend: i64, price: i64) -> i64 {
    if pays(amount, spend, price) { amount } else { buys(spend, price) }
}

/// Is there coin enough for so much at a price? The same as `Price::of(amount) <= spend`.
#[inline]
fn pays(amount: i64, spend: i64, price: i64) -> bool { amount as i128 * price as i128 <= spend.max(0) as i128 * ONE as i128 }

/// The same as [`Price::buys`], and quicker for all but the largest purses. Only for a
/// price above nought.
#[inline]
fn buys(spend: i64, price: i64) -> i64 {
    match spend.max(0).checked_mul(ONE) {
        Some(v) => v / price,
        None => Price(price).buys(Coin(spend)).0,
    }
}

/// The same as [`Price::of`], and quicker for small sums.
#[inline]
fn costs(amount: i64, price: i64) -> i64 {
    match amount.checked_mul(price).and_then(|v| v.checked_add(ONE - 1)) {
        Some(v) => v / ONE,
        None => Price(price).of(Amount(amount)).0,
    }
}

/// What a buyer would take where nobody sells, each step at the price named for it.
fn wish(bid: &Bid) -> i64 {
    let (mut amount, mut coin) = (0i64, bid.spend.0);
    for (most, more) in &bid.steps {
        if more.0 <= 0 || most.0 <= 0 || coin <= 0 {
            continue;
        }
        let some = within(more.0, coin, most.0);
        amount = amount.saturating_add(some);
        coin -= costs(some, most.0);
    }
    amount
}

/// Nobody sells to himself. A bargeman who wants three boats more names a price for the half of one that he has, at which he would do without; where nobody
/// else has any for sale, nobody sells any to him, and all that he came for was wanted in vain. By that price of his own a town in which he had offered ten times what
/// a boat costs heard that one was to be had and nobody asked for it, and no boat was built in it for years.
///
/// So it is too where another had a splinter of one, which was gone at once ([`by_the_door`]).
///
/// Only what he would use up himself, and only as far as it is more than what he has standing there: a farm with four hundred oxen for sale that would have half of another at a lower
/// price lacks none, nor does a merchant who has the only plaster in town and would buy more of it at half his price.
fn only_his_own(out: &mut Meeting, asks: &[Ask], bids: &[Bid]) {
    let mut offered = asks.iter().filter(|a| a.amount.0 > 0);
    // Goods alone lie in a store.
    let Some(who) = offered.next().filter(|a| a.store.is_some()).map(|a| a.who) else { return };
    if offered.any(|a| a.who != who) { return; }
    let his = bids.iter().filter(|b| b.who == who && b.is_to_use()).map(|b| (wish(b), b.is_to_keep())).filter(|b| b.0 > 0);
    let (lacks, to_keep) = his.fold((0i64, 0i64), |(all, keeps), (much, keep)| (all.saturating_add(much), keeps.saturating_add(if keep { much } else { 0 })));
    let lacks = lacks - out.left.0;
    if lacks <= 0 { return; }
    (out.unmet, out.short, out.to_keep, out.next) = (Amount(lacks), Amount(lacks), Amount(to_keep.min(lacks)), None);
}

/// All that was wanted where nobody sells, and what of it was only to lie somewhere.
fn wished(bids: &[Bid]) -> (Amount, Amount) {
    let (mut all, mut to_keep) = (0i64, 0i64);
    for bid in bids {
        let his = wish(bid);
        all = all.saturating_add(his);
        if bid.is_to_keep() { to_keep = to_keep.saturating_add(his); }
    }
    (Amount(all), Amount(to_keep))
}

/// How much of all that was wanted in vain has to be wanted at a price before it is told as what
/// people would give.
pub const IN_EARNEST: f64 = 0.1;

/// What people offered who went without: the price at which a tenth of all that they wanted would
/// still have been bought. The very highest offer says nothing. A builder whose house waits for
/// one nail would give a thousand pounds for it, and whoever took that for the price of nails
/// would found a works on it, reckon its walls by it, and offer more for the next nail.
fn in_earnest(bids: &[Bid], below: i64) -> Option<Price> {
    let mut offers: Vec<(i64, i64)> = Vec::with_capacity(bids.len() * 2);
    for bid in bids {
        let mut coin = bid.spend.0;
        for (most, more) in bid.steps.iter().filter(|s| s.0.0 > 0 && s.1.0 > 0) {
            if coin <= 0 { break; }
            let some = within(more.0, coin, most.0);
            coin -= costs(some, most.0);
            if some > 0 && most.0 < below { offers.push((most.0, some)); }
        }
    }
    offers.sort_unstable_by(|a, b| b.cmp(a));
    let all: f64 = offers.iter().map(|o| o.1 as f64).sum();
    let mut so_far = 0.0;
    offers.into_iter().find(|o| { so_far += o.1 as f64; so_far >= all * IN_EARNEST }).map(|o| Price(o.0))
}

pub(crate) fn in_vain(bids: &[Bid], had: &[(Amount, Coin)], of: impl Fn(&Bid) -> bool) -> Option<Price> {
    let mut offers: Vec<(i64, i64)> = Vec::new();
    for (bid, (got, paid)) in bids.iter().zip(had).filter(|b| of(b.0)) {
        let (mut had, mut coin) = (got.0, (bid.spend.0 - paid.0).max(0));
        for (most, more) in bid.steps.iter().filter(|s| s.0.0 > 0 && s.1.0 > 0) {
            let rest = more.0 - had.min(more.0);
            had -= had.min(more.0);
            let some = if bid.pays() == crate::NO_TRUST { within(rest, coin, most.0) } else { rest };
            coin = (coin - costs(some, most.0)).max(0);
            if some > 0 { offers.push((most.0, some)); }
        }
    }
    offers.sort_unstable_by(|a, b| b.cmp(a));
    let all: f64 = offers.iter().map(|o| o.1 as f64).sum();
    let mut so_far = 0.0;
    offers.into_iter().find(|o| { so_far += o.1 as f64; so_far >= all * IN_EARNEST }).map(|o| Price(o.0))
}

/// The highest price named below a price, by anybody who has coin; or by anybody, where some are trusted.
fn keenest(bids: &[Bid], below: i64, all: bool) -> Option<Price> {
    bids.iter()
        .filter(|b| all || b.spend.0 > 0)
        .flat_map(|b| b.steps.iter())
        .filter(|(most, more)| more.0 > 0 && most.0 > 0 && most.0 < below)
        .map(|s| s.0)
        .max()
}

// ---------------------------------------------------------------- the climb

/// The highest price from `low` to `high` at which at least so much is still wanted. It is
/// wanted at `low`.
fn climb(marks: &mut Vec<i64>, crowd: &mut Crowd, there: i64, low: i64, high: i64) -> i64 {
    if high <= low {
        return low;
    }
    if crowd.wants(high) >= there {
        return high;
    }
    // Between which two of the prices that buyers named does it lie?
    marks.clear();
    marks.push(low);
    for bid in crowd.bids {
        marks.extend(bid.steps.iter().filter(|(p, a)| a.0 > 0 && p.0 > low && p.0 < high).map(|s| s.0.0));
    }
    marks.push(high);
    marks.sort_unstable();
    marks.dedup();
    let (mut a, mut b) = (0, marks.len() - 1);
    while b - a > 1 {
        let middle = (a + b) / 2;
        if crowd.wants(marks[middle]) >= there { a = middle } else { b = middle }
    }
    // Between two of them nobody changes their mind, but for those who are asked more for the wait. Only those who have
    // come to the end of their coin get less and less for it. How much coin that is gives the price at once,
    // unless somebody else comes to the end of theirs on the way; so guess, look, and halve
    // what is left in between if the guess was off.
    let (mut low, mut high) = (marks[a], marks[b]);
    let mut guess = true;
    while high - low > 1 {
        let price = if guess { by_coin(crowd.bids, there, low + 1).clamp(low + 1, high - 1) } else { low + (high - low) / 2 };
        guess = !guess;
        if crowd.wants(price) >= there { low = price } else { high = price }
    }
    low
}

/// The price at which exactly so much is wanted, if the same people stay at the end of their
/// coin as at `price`.
fn by_coin(bids: &[Bid], there: i64, price: i64) -> i64 {
    let (mut free, mut coin) = (0i128, 0i128);
    for bid in bids {
        let amount = up_to(bid, price);
        if pays(amount, bid.spend.0, price) { free += amount as i128 } else { coin += bid.spend.0.max(0) as i128 }
    }
    let rest = there as i128 - free;
    if coin == 0 {
        // Nobody is at the end of theirs, so either all of it goes here or none.
        return if rest > 0 { price } else { i64::MAX };
    }
    if rest <= 0 { i64::MAX } else { (coin * ONE as i128 / rest).min(i64::MAX as i128) as i64 }
}

// ---------------------------------------------------------------- sharing out

/// Says how much each buyer gets, of what each `takes` at the price. When there is not enough, those who would have given more
/// than the price come first, and among those who would give just that, luck decides.
fn who_gets(slate: &mut Slate, bids: &[Bid], price: i64, sold: i64, luck: Chance) {
    let Slate { buyers, takes, gets, .. } = slate;
    buyers.clear();
    gets.clear();
    let mut wanted = 0i64;
    for (i, bid) in bids.iter().enumerate().filter(|(i, _)| takes[*i] > 0) {
        wanted = wanted.saturating_add(takes[i]);
        buyers.push((luck.who(books::key_of_party(bid.who)).draw(), i as u32));
    }
    buyers.sort_unstable();
    if wanted <= sold {
        gets.extend(buyers.iter().map(|(_, i)| (*i, takes[*i as usize])));
        return;
    }
    let mut left = sold;
    for (_, i) in buyers.iter() {
        let sure = up_to(&bids[*i as usize], price.saturating_add(1)).min(takes[*i as usize]).min(left);
        left -= sure;
        gets.push((*i, sure));
    }
    for (i, gets) in gets.iter_mut() {
        if left == 0 {
            break;
        }
        let more = (takes[*i as usize] - *gets).min(left);
        *gets += more;
        left -= more;
    }
}

/// Buyers in the order of their luck go to the cheapest source that still has something.
/// Says how much was sold and what the cheapest source asks that sold nothing.
fn pair_up(slate: &Slate, asks: &[Ask], bids: &[Bid], price: i64, trades: &mut Vec<Trade>) -> (i64, Option<i64>) {
    trades.reserve(slate.gets.len() + 4);
    let mut sold = 0i64;
    let mut at = 0;
    let mut has = slate.sources.first().map_or(0, |s| asks[s.2 as usize].amount.0);
    let mut touched = false;
    for (bid, gets) in &slate.gets {
        let (mut gets, mut coin) = (*gets, bids[*bid as usize].spend.0.max(0));
        while gets > 0 && at < slate.sources.len() {
            let mut amount = gets.min(has);
            let mut cost = costs(amount, price);
            if cost > coin {
                // Every sale is rounded up to a whole coin, so whoever buys from two sources
                // can be one short of what they reckoned.
                amount = buys(coin, price).min(amount);
                cost = costs(amount, price);
                gets = amount;
            }
            if amount <= 0 {
                break;
            }
            let ask = slate.sources[at].2;
            trades.push(Trade { ask: ask as usize, bid: *bid as usize, amount: Amount(amount), price: Price(price), later: false });
            touched = true;
            sold += amount;
            coin -= cost;
            gets -= amount;
            has -= amount;
            if has == 0 {
                at += 1;
                touched = false;
                has = slate.sources.get(at).map_or(0, |s| asks[s.2 as usize].amount.0);
            }
        }
    }
    let next = slate.sources.get(if touched { at + 1 } else { at }).map(|s| s.0);
    (sold, next)
}

/// The pairs of one buyer.
fn of_bid(pairs: &[Trusted], bid: usize) -> std::ops::Range<usize> {
    let from = pairs.partition_point(|t| t.bid < bid);
    from..from + pairs[from..].partition_point(|t| t.bid == bid)
}

/// The same as [`pair_up`] where some buy on trust. Those go first, each to whoever trusts him, the cheapest source
/// first; and then everybody goes with his coin to what is left.
fn pair_on_trust(slate: &mut Slate, asks: &[Ask], bids: &[Bid], trust: OnTrust, price: i64, trades: &mut Vec<Trade>) -> (i64, Option<i64>) {
    let Slate { sources, gets, left, lets, doors, .. } = slate;
    left.clear();
    left.extend(sources.iter().map(|s| asks[s.2 as usize].amount.0));
    new_day(lets, asks.len(), trust);
    let mut sold = 0i64;
    // Both lists are in the order of the same luck.
    let mut his = doors.chunk_by(|a, b| a.1 == b.1).peekable();
    let among = |bid: u32, doors: &[(u64, u32, u32, u32)]| doors[0].1 == bid;
    for (bid, gets) in gets.iter_mut() {
        // Whoever is trusted and takes nothing at this price does not stand in the list of those who get something.
        while his.peek().is_some_and(|d| !among(*bid, d) && slate.takes[d[0].1 as usize] <= 0) { his.next(); }
        let Some(doors) = his.next_if(|d| among(*bid, d)) else { continue };
        let buyer = &bids[*bid as usize];
        let coin = within(*gets, buyer.spend.0, price);
        let mut trusted = 0;
        has_on_trust(doors, sources, trust, buyer, *gets, coin, price, left, lets, |pair, amount, dear| {
            trades.push(Trade { ask: trust.pairs[pair].ask, bid: *bid as usize, amount: Amount(amount), price: Price(dear), later: true });
            trusted += amount;
        });
        sold += trusted;
        // What nobody would let him have he pays for after all.
        *gets = (*gets - trusted).min(coin);
    }
    let mut at = 0;
    for (bid, gets) in gets.iter() {
        let (mut gets, mut coin) = (*gets, bids[*bid as usize].spend.0.max(0));
        while gets > 0 && at < sources.len() {
            if left[at] == 0 {
                at += 1;
                continue;
            }
            let mut amount = gets.min(left[at]);
            if costs(amount, price) > coin {
                amount = buys(coin, price).min(amount);
                gets = amount;
            }
            if amount <= 0 { break; }
            trades.push(Trade { ask: sources[at].2 as usize, bid: *bid as usize, amount: Amount(amount), price: Price(price), later: false });
            coin -= costs(amount, price);
            gets -= amount;
            left[at] -= amount;
            sold += amount;
        }
    }
    trades.sort_by_key(|t| (t.bid, t.ask, t.later));
    let next = sources.iter().enumerate().find(|(n, s)| left[*n] == asks[s.2 as usize].amount.0).map(|(_, s)| s.0);
    (sold, next)
}

// ---------------------------------------------------------------- prices on the door

/// Buyers go from door to door, the cheapest first. With `by`, one after another in the order in which the seller likes
/// them; and else by how much each part of what they came for matters to them. Whoever has no bread in the house
/// stands there at dawn, and whoever fills his larder comes in the afternoon.
fn by_the_door(slate: &mut Slate, asks: &[Ask], bids: &[Bid], trust: OnTrust, luck: Chance, by: Option<(Price, &[f64], &[crate::Room])>) -> Meeting {
    let law = by;
    let mut out = Meeting::default();
    let offered = line_up(slate, asks, luck.why("among sellers"));
    if let Some((most, ..)) = law { slate.sources.retain(|s| s.0 <= most.0); }
    out.left = Amount(offered);
    if slate.sources.is_empty() {
        (out.unmet, out.to_keep) = wished(bids);
        out.short = out.unmet;
        out.turned_away = in_earnest(bids, i64::MAX);
        out.next = slate.levels.first().map(|l| Price(l.0));
        return out;
    }

    slate.buyers.clear();
    let among = luck.why("among buyers");
    slate.buyers.extend(bids.iter().enumerate().map(|(i, bid)| (among.who(books::key_of_party(bid.who)).draw(), i as u32)));
    slate.buyers.sort_unstable();
    let rooms = law.map_or(&[][..], |l| l.2);
    if let Some((_, likes, _)) = law {
        // The luck of the draw only among those he likes equally well.
        let like = |i: u32| likes.get(i as usize).copied().unwrap_or(0.0);
        slate.buyers.sort_by(|a, b| like(b.1).total_cmp(&like(a.1)));
    }

    // Each errand is one buyer and the most he would give: for all he wants where the seller chooses, and else for one
    // step of his list, the keenest steps of all buyers first.
    slate.errands.clear();
    match law {
        Some(_) => slate.errands.extend(slate.buyers.iter().enumerate().map(|(n, b)| (n as i64, 0, b.1, None))),
        None => {
            for (n, (_, i)) in slate.buyers.iter().enumerate() {
                slate.errands.extend(bids[*i as usize].steps.iter().filter(|s| s.0.0 > 0 && s.1.0 > 0).map(|s| (-s.0.0, n as u32, *i, Some(s.1.0))));
            }
            slate.errands.sort_unstable();
        }
    }
    slate.left.clear();
    slate.left.extend(slate.sources.iter().map(|s| asks[s.2 as usize].amount.0));
    slate.got.clear();
    slate.got.extend(bids.iter().map(|b| (0i64, b.spend.0.max(0))));
    slate.lets.clear();
    slate.lets.extend(trust.lets.iter().map(|c| c.0.max(0)));
    slate.trusts.clear();
    slate.trusts.extend(trust.pairs.iter().map(|t| t.most.0.max(0)));
    let mut at = 0;
    let (mut sold, mut paid) = (0i64, 0i128);
    // The dearest door at which anybody bought, and how many doors anybody has been to.
    let (mut last, mut opened) = (0, 0);
    for n in 0..slate.errands.len() {
        let (keen, _, i, step) = slate.errands[n];
        let bid = &bids[i as usize];
        let (mut got, mut coin) = slate.got[i as usize];
        let mut here = 0i64;
        let trusted = of_bid(trust.pairs, i as usize);
        while at < slate.left.len() && slate.left[at] == 0 { at += 1; }
        let mut door = at;
        while let Some(&(price, _, ask)) = slate.sources.get(door) {
            if slate.left[door] == 0 {
                door += 1;
                continue;
            }
            let wishes = match step {
                // This step, if the price is one he would give for it.
                Some(much) => if price <= -keen { much - here } else { 0 },
                // What he would have in all at this price, less what he has bought cheaper.
                None => bid.steps.iter().filter(|(p, a)| p.0 >= price && a.0 > 0).fold(0i64, |s, x| s.saturating_add(x.1.0)) - got,
            };
            let more = within(wishes.max(0), coin, price);
            if !trusted.is_empty() {
                if wishes <= 0 { break; }
                let mut buys_here = |amount: i64, each: i64, later: bool, left: &mut i64, here: &mut i64| {
                    out.trades.push(Trade { ask: ask as usize, bid: i as usize, amount: Amount(amount), price: Price(each), later });
                    (sold, paid, last, opened) = (sold + amount, paid + costs(amount, price) as i128, last.max(price), opened.max(door + 1));
                    got += amount;
                    *here += amount;
                    *left -= amount;
                };
                let here_on_trust = trust.pairs[trusted.clone()].binary_search_by_key(&(ask as usize), |t| t.ask).ok().map(|n| trusted.start + n);
                let first = bid.pays() == crate::TRUST_FIRST;
                for on_trust in [first, !first] {
                    let rest = (much_left(step, keen, price, &here)).min(slate.left[door]);
                    if rest <= 0 { break; }
                    if on_trust {
                        let Some(n) = here_on_trust else { continue };
                        let dear = trust.pairs[n].price(price);
                        let room = slate.trusts[n].min(slate.lets[ask as usize]);
                        let amount = if dear <= -keen { within(rest, room, dear) } else { 0 };
                        let owes = costs(amount, dear);
                        if amount <= 0 || owes < crate::LEAST_BILL.0 { continue; }
                        slate.trusts[n] -= owes;
                        slate.lets[ask as usize] -= owes;
                        buys_here(amount, dear, true, &mut slate.left[door], &mut here);
                    } else {
                        let amount = within(rest, coin, price);
                        let amount = if amount > 0 && costs(amount, price) > coin { buys(coin, price).min(amount) } else { amount };
                        if amount <= 0 { continue; }
                        coin -= costs(amount, price);
                        buys_here(amount, price, false, &mut slate.left[door], &mut here);
                    }
                }
                // Another may trust him where this one does not.
                door += 1;
                continue;
            }
            if more <= 0 { break; }
            let [least, most] = asks[ask as usize].each.map_or([0, i64::MAX], |e| [e[0].0, e[1].0]);
            let most = rooms.binary_search_by_key(&(i as usize, ask as usize), |r| (r.bid, r.ask)).map_or(most, |n| most.min(rooms[n].most.0));
            if more.min(most) < least {
                door += 1;
                continue;
            }
            let mut amount = more.min(slate.left[door]).min(most);
            if costs(amount, price) > coin { amount = buys(coin, price).min(amount); }
            if amount <= 0 {
                if most <= 0 { door += 1; continue; }
                break;
            }
            let cost = costs(amount, price);
            out.trades.push(Trade { ask: ask as usize, bid: i as usize, amount: Amount(amount), price: Price(price), later: false });
            (sold, paid, last, opened) = (sold + amount, paid + cost as i128, last.max(price), opened.max(door + 1));
            coin -= cost;
            got += amount;
            here += amount;
            slate.left[door] -= amount;
            // On to the next door where this one is empty, or lets nobody have more.
            if slate.left[door] > 0 && amount < most { break; }
            door += 1;
        }
        slate.got[i as usize] = (got, coin);
    }
    slate.gets.clear();
    slate.gets.extend(slate.buyers.iter().map(|b| (b.1, slate.got[b.1 as usize].0)));
    // What one buyer had of one seller in several steps is one sale.
    out.trades.sort_by_key(|t| (t.bid, t.ask, t.later));
    out.trades.dedup_by(|b, a| {
        let same = (a.bid, a.ask, a.later) == (b.bid, b.ask, b.later);
        if same { a.amount += b.amount; }
        same
    });
    out.sold = Amount(sold);
    out.left = Amount(offered - sold);
    out.next = slate.sources.get(opened).map(|s| Price(s.0));
    if sold <= 0 {
        out.turned_away = in_earnest(bids, i64::MAX);
        only_his_own(&mut out, asks, bids);
        return out;
    }
    out.price = Some(Price((paid * ONE as i128 / sold as i128) as i64).max(Price(1)));
    // What is left stands only with him who would use up more than that himself: to all others the shelves are empty.
    let his_own = || {
        let mut left = slate.sources.iter().zip(&slate.left).filter(|(_, l)| **l > 0).map(|(s, _)| &asks[s.2 as usize]);
        let Some(who) = left.next().filter(|a| a.store.is_some()).map(|a| a.who) else { return false };
        left.all(|a| a.who == who) && bids.iter().enumerate().filter(|(_, b)| b.who == who && b.is_to_use()).map(|(i, b)| (want(b, last) - slate.got[i].0).max(0)).fold(0i64, i64::saturating_add) > out.left.0
    };
    if out.left.0 == 0 || his_own() {
        // The shelves are empty, but for what he keeps for himself. Whoever came too late would have bought so much more at the last door.
        let (mut lacks, mut to_keep) = (-out.left.0, 0i64);
        for (i, got) in &slate.gets {
            let bid = &bids[*i as usize];
            let his = (want(bid, last) - got).max(0);
            lacks = lacks.saturating_add(his);
            if bid.is_to_keep() { to_keep = to_keep.saturating_add(his); }
        }
        (out.unmet, out.short, out.to_keep) = (Amount(lacks), Amount(lacks), Amount(to_keep.min(lacks)));
    }
    out.turned_away = went_without(slate, bids);
    out
}

/// What is still wanted of one step at a price.
fn much_left(step: Option<i64>, keen: i64, price: i64, here: &i64) -> i64 { if price <= -keen { step.unwrap_or(0) - here } else { 0 } }

/// The same as [`in_earnest`], for those parts of the lists that were not filled: what they had is
/// taken off from the keenest step down.
fn went_without(slate: &Slate, bids: &[Bid]) -> Option<Price> {
    let mut offers: Vec<(i64, i64)> = Vec::new();
    for (i, got) in &slate.gets {
        let mut had = *got;
        for (most, more) in bids[*i as usize].steps.iter().filter(|s| s.0.0 > 0 && s.1.0 > 0) {
            let rest = more.0 - had.min(more.0);
            had -= had.min(more.0);
            if rest > 0 { offers.push((most.0, rest)); }
        }
    }
    offers.sort_unstable_by(|a, b| b.cmp(a));
    let all: f64 = offers.iter().map(|o| o.1 as f64).sum();
    let mut so_far = 0.0;
    offers.into_iter().find(|o| { so_far += o.1 as f64; so_far >= all * IN_EARNEST }).map(|o| Price(o.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(who: u32, tonnes: f64, least: f64) -> Ask {
        Ask { who: Party::Farms(TownId(who)), purse: PurseId(who), store: None, amount: Amount::from_f64(tonnes), least: Price::from_f64(least), each: None, what: None }
    }
    fn bid(who: u32, steps: [(f64, f64); 2], coin: f64, days: i32) -> Bid {
        let step = |n: usize| steps.get(n).map_or((Price::default(), Amount::NONE), |s| (Price::from_f64(s.0), Amount::from_f64(s.1)));
        Bid { who: Party::Group(GroupId(who)), purse: PurseId(100 + who), store: None, steps: [step(0), step(1), step(2), step(3)], spend: Coin::from_f64(coin), days, pledge: None }
    }
    fn had(m: &Meeting, bid: usize, later: bool) -> f64 { m.trades.iter().filter(|t| t.bid == bid && t.later == later).map(|t| t.amount.to_f64()).sum() }

    /// A farm with ten tonnes at 3 pounds, a house without a penny that would give 20 and to which the farm lets six pounds
    /// stand out, and a family that has come with coin. The family gets its corn at what the farm asks.
    #[test]
    fn a_house_without_coin_does_not_make_the_price() {
        let asks = [ask(1, 10.0, 3.0)];
        let bids = [bid(1, [(20.0, 30.0), (10.0, 10.0)], 0.0, crate::COIN_FIRST), bid(2, [(6.0, 1.0), (4.0, 1.0)], 50.0, crate::NO_TRUST)];
        let pairs = [Trusted { bid: 0, ask: 0, most: Coin::from_f64(100.0), adds: Price::from_f64(0.1) }];
        let m = meet(&asks, &bids, OnTrust { pairs: &pairs, lets: &[Coin::from_f64(6.0)] }, Chance::new(7));
        assert_eq!(m.price, Some(Price::from_f64(3.0)));
        assert!((had(&m, 1, false) - 2.0).abs() < 1e-6, "the family got {}", had(&m, 1, false));
        assert!((had(&m, 0, true) - 6.0 / 3.3).abs() < 1e-3, "the house got {} on trust", had(&m, 0, true));
        // Where the house is trusted for all of it, it may outbid the family; and then it does get the corn.
        let m = meet(&asks, &bids, OnTrust { pairs: &pairs, lets: &[Coin::from_f64(1000.0)] }, Chance::new(7));
        assert!(m.price.unwrap() > Price::from_f64(3.0) && (m.sold.to_f64() - 10.0).abs() < 1e-3, "{m:?}");
        assert!(had(&m, 0, true) > 7.9);
    }

    /// Whatever comes together at a market: nobody sells more than he brought or below his ask, nobody spends coin he
    /// has not or is let more than he may be, and corn that is left over is dearer than what anybody with coin would still give.
    #[test]
    fn no_market_stands_still_beside_coin() {
        for round in 0..3000i64 {
            let draw = |what: &str, n: usize| Chance::new(11).why(what).nth(round * 100 + n as i64).draw() as f64 / u64::MAX as f64;
            let (sellers, buyers) = (1 + (draw("sellers", 0) * 5.0) as usize, 1 + (draw("buyers", 0) * 8.0) as usize);
            let asks: Vec<Ask> = (0..sellers).map(|n| ask(n as u32, 20.0 * draw("tonnes", n), 1.0 + 4.0 * draw("least", n))).collect();
            let bids: Vec<Bid> = (0..buyers).map(|n| {
                let most = 1.0 + 9.0 * draw("most", n);
                let coin = if draw("poor", n) < 0.4 { 0.0 } else { 40.0 * draw("coin", n) };
                bid(n as u32, [(most, 8.0 * draw("wants", n)), (most * 0.6, 8.0 * draw("more", n))], coin, [crate::NO_TRUST, crate::COIN_FIRST, crate::TRUST_FIRST][(draw("days", n) * 3.0) as usize % 3])
            }).collect();
            let mut pairs = Vec::new();
            for (b, _) in bids.iter().enumerate().filter(|b| b.1.pays() != crate::NO_TRUST) {
                for a in 0..sellers { if draw("trusted", b * 10 + a) < 0.5 { pairs.push(Trusted { bid: b, ask: a, most: Coin::from_f64(30.0 * draw("room", b * 10 + a)), adds: Price::from_f64(0.2 * draw("adds", a)) }); } }
            }
            let lets: Vec<Coin> = (0..sellers).map(|n| Coin::from_f64(40.0 * draw("lets", n))).collect();
            let m = meet(&asks, &bids, OnTrust { pairs: &pairs, lets: &lets }, Chance::new(round as u64));
            for (n, a) in asks.iter().enumerate() {
                let of = |later: bool| m.trades.iter().filter(move |t| t.ask == n && t.later == later);
                let goes: i64 = of(true).chain(of(false)).map(|t| t.amount.0).sum();
                assert!(goes <= a.amount.0, "round {round}: {n} sells more than he has");
                assert!(goes == 0 || m.price.unwrap() >= a.least);
                assert!(of(true).map(|t| t.price.of(t.amount).0).sum::<i64>() <= lets[n].0, "round {round}: {n} lets more stand out than he meant to");
            }
            for (n, b) in bids.iter().enumerate() {
                assert!(m.trades.iter().filter(|t| t.bid == n && !t.later).map(|t| t.price.of(t.amount).0).sum::<i64>() <= b.spend.0, "round {round}: {n} spends more than he has");
            }
            let Some(cheapest) = asks.iter().filter(|a| a.amount.is_some()).map(|a| a.least).min() else { continue };
            let would = bids.iter().any(|b| b.spend > Coin::from_f64(0.1) && b.steps[0].0 >= cheapest && b.steps[0].1 > Amount::from_f64(0.01));
            assert!(!would || m.sold.is_some(), "round {round}: somebody has coin and would give what is asked, and nothing is sold: {m:?}");
            if let Some(price) = m.price && m.left.is_some() {
                let open: i64 = asks.iter().filter(|a| a.least < price).map(|a| a.amount.0).sum();
                assert!(m.sold.0 >= open - 1_000_000.min(open / 1000 + 10), "round {round}: the price rose above {open} that nobody took: {m:?}");
            }
        }
    }

    /// A merchant, a herdsman who wants one to breed from, and a butcher all went home without a beast. What the butcher would have given is what it is worth
    /// to anybody who uses it; the herdsman's offer counts for whoever would bring him one, and the merchant's for nobody.
    #[test]
    fn who_would_breed_from_it_does_not_say_what_it_is_worth() {
        let bids = [bid(1, [(900.0, 1.0), (0.0, 0.0)], 5000.0, crate::TO_SELL), bid(2, [(400.0, 1.0), (0.0, 0.0)], 5000.0, crate::TO_SOW), bid(3, [(5.0, 1.0), (0.0, 0.0)], 50.0, crate::NO_TRUST)];
        let had = [(Amount::NONE, Coin::NONE); 3];
        let offers = crate::use_in_vain(&bids, &had).map(|p| p.map_or(0.0, Price::to_f64));
        assert_eq!(offers, [400.0, 5.0]);
        assert_eq!(crate::use_in_vain(&bids[..2], &had[..2])[1], None);
    }

    /// Whoever has the only half boat and would use three finds nobody who sells him the rest, whatever he asks for his own. Where somebody else has one it is to
    /// be had, and too dear for him. And whoever has more for sale than he would use himself lacks none.
    #[test]
    fn nobody_sells_to_himself() {
        let bids = [bid(1, [(400.0, 3.0), (0.0, 0.0)], 5000.0, crate::NO_TRUST)];
        let own = Ask { who: bids[0].who, store: Some(StoreId(1)), ..ask(1, 0.5, 7000.0) };
        let deals = [bid(1, [(400.0, 3.0), (0.0, 0.0)], 5000.0, crate::TO_SELL)];
        assert_eq!(meet(std::slice::from_ref(&own), &deals, OnTrust::default(), Chance::new(7)).short, Amount::NONE);
        // A splinter of one that another had is no answer either.
        assert_eq!(posted(&[own.clone(), Ask { store: Some(StoreId(2)), ..ask(2, 0.001, 10.0) }], &bids, OnTrust::default(), Chance::new(7)).short.to_f64(), 2.499);
        let plenty = Ask { amount: Amount::from_f64(4.0), ..own.clone() };
        for (asks, short) in [(vec![own.clone()], 2.5), (vec![plenty.clone()], 0.0), (vec![own, ask(2, 0.5, 7000.0)], 0.0)] {
            for m in [meet(&asks, &bids, OnTrust::default(), Chance::new(7)), posted(&asks, &bids, OnTrust::default(), Chance::new(7))] {
                assert_eq!((m.short.to_f64(), m.price, m.next.is_some()), (short, None, short == 0.0));
            }
        }
        // Nor where he has sold some of it to another at a lower price than he asks for the rest.
        let cheap = Ask { who: plenty.who, store: plenty.store, ..ask(1, 1.0, 100.0) };
        assert_eq!(posted(&[cheap, plenty], &[bids[0], bid(2, [(400.0, 1.0), (0.0, 0.0)], 5000.0, crate::NO_TRUST)], OnTrust::default(), Chance::new(7)).short, Amount::NONE);
    }
}
