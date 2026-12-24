//! One market day in one ware.
//!
//! Some twenty thousand of these are held every day of a grown region, most of them with a
//! handful of asks and some dozens of bids. So nothing is sorted that need not be, the price
//! is found by asking "how much would you all take at this price?" a few times, and the lists
//! for scribbling on are kept by each thread from one meeting to the next.
//!
//! Prices and amounts are whole numbers all the way through. Two machines find the same price.

use crate::{Ask, Bid, Meeting, Trade};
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
    /// How much each of them gets.
    gets: Vec<(u32, i64)>,
    /// Prices at which somebody changes their mind.
    marks: Vec<i64>,
    /// What is left behind each door, and what each buyer has bought so far and has left to spend.
    left: Vec<i64>,
    got: Vec<(i64, i64)>,
    /// Who goes when: how keen, whose turn among equals, which buyer, and for how much if not for all.
    errands: Vec<(i64, u32, u32, Option<i64>)>,
}

thread_local! {
    static SLATE: RefCell<Slate> = RefCell::new(Slate::default());
}

pub(crate) fn posted(asks: &[Ask], bids: &[Bid], luck: Chance) -> Meeting {
    SLATE.with_borrow_mut(|slate| by_the_door(slate, asks, bids, luck, None))
}

pub(crate) fn chosen(asks: &[Ask], bids: &[Bid], most: Price, likes: &[f64], luck: Chance) -> Meeting {
    SLATE.with_borrow_mut(|slate| by_the_door(slate, asks, bids, luck, Some((most, likes))))
}

pub(crate) fn meet(asks: &[Ask], bids: &[Bid], luck: Chance) -> Meeting {
    SLATE.with_borrow_mut(|slate| held(slate, asks, bids, luck))
}

fn held(slate: &mut Slate, asks: &[Ask], bids: &[Bid], luck: Chance) -> Meeting {
    let mut out = Meeting::default();
    let offered = line_up(slate, asks, luck.why("among sellers"));
    out.left = Amount(offered);
    let Some(first) = slate.levels.first().copied() else {
        // Nobody sells. What was wanted is told all the same, each step at its own price, and
        // all of it is what somebody could sell who made it.
        out.unmet = Amount(bids.iter().fold(0i64, |sum, b| sum.saturating_add(wish(b))));
        out.short = out.unmet;
        out.turned_away = in_earnest(bids, i64::MAX);
        return out;
    };

    // The first source that is not used up at its own ask. Going up the line, buyers fall
    // away and goods are added, so once it is so it stays so, and the line can be halved.
    let (mut from, mut to) = (0, slate.levels.len());
    while from < to {
        let middle = (from + to) / 2;
        let (ask, there) = slate.levels[middle];
        if wants(bids, ask) < there { to = middle } else { from = middle + 1 }
    }
    let before = if from == 0 { 0 } else { slate.levels[from - 1].1 };

    let (price, there) = match slate.levels.get(from).copied() {
        // It is needed, and not all of it: its ask is the price.
        Some((ask, there)) if wants(bids, ask) > before => (ask, there),
        // Even the cheapest asks more than anybody gives.
        _ if from == 0 => {
            out.next = Some(Price(first.0));
            out.turned_away = in_earnest(bids, i64::MAX);
            return out;
        }
        // All that are needed are used up. The price climbs, at most to the next source.
        next => {
            let last = slate.levels[from - 1].0;
            let most = next.map_or_else(|| keenest(bids, i64::MAX).map_or(last, |p| p.0), |n| n.0);
            out.short = Amount((wants(bids, last) - before).max(0));
            (climb(&mut slate.marks, bids, before, last, most), before)
        }
    };

    let wanted = wants(bids, price);
    let sold = wanted.min(there);
    out.price = Some(Price(price));
    out.unmet = Amount(wanted - sold);
    who_gets(slate, bids, price, sold, luck.why("among buyers"));
    let (sold, next) = pair_up(slate, asks, bids, price, &mut out.trades);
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

fn wants(bids: &[Bid], price: i64) -> i64 { bids.iter().fold(0i64, |sum, b| sum.saturating_add(want(b, price))) }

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

/// How much of all that was wanted in vain has to be wanted at a price before it is told as what
/// people would give.
const IN_EARNEST: f64 = 0.1;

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

/// The highest price named below a price, by anybody who has coin.
fn keenest(bids: &[Bid], below: i64) -> Option<Price> {
    bids.iter()
        .filter(|b| b.spend.0 > 0)
        .flat_map(|b| b.steps.iter())
        .filter(|(most, more)| more.0 > 0 && most.0 > 0 && most.0 < below)
        .map(|s| s.0)
        .max()
}

// ---------------------------------------------------------------- the climb

/// The highest price from `low` to `high` at which at least so much is still wanted. It is
/// wanted at `low`.
fn climb(marks: &mut Vec<i64>, bids: &[Bid], there: i64, low: i64, high: i64) -> i64 {
    if high <= low {
        return low;
    }
    if wants(bids, high) >= there {
        return high;
    }
    // Between which two of the prices that buyers named does it lie?
    marks.clear();
    marks.push(low);
    for bid in bids {
        marks.extend(bid.steps.iter().filter(|(p, a)| a.0 > 0 && p.0 > low && p.0 < high).map(|s| s.0.0));
    }
    marks.push(high);
    marks.sort_unstable();
    marks.dedup();
    let (mut a, mut b) = (0, marks.len() - 1);
    while b - a > 1 {
        let middle = (a + b) / 2;
        if wants(bids, marks[middle]) >= there { a = middle } else { b = middle }
    }
    // Between two of them nobody changes their mind. Only those who have come to the end of
    // their coin get less and less for it. How much coin that is gives the price at once,
    // unless somebody else comes to the end of theirs on the way; so guess, look, and halve
    // what is left in between if the guess was off.
    let (mut low, mut high) = (marks[a], marks[b]);
    let mut guess = true;
    while high - low > 1 {
        let price = if guess { by_coin(bids, there, low + 1).clamp(low + 1, high - 1) } else { low + (high - low) / 2 };
        guess = !guess;
        if wants(bids, price) >= there { low = price } else { high = price }
    }
    low
}

/// The price at which exactly so much is wanted, if the same people stay at the end of their
/// coin as at `price`.
fn by_coin(bids: &[Bid], there: i64, price: i64) -> i64 {
    let (mut free, mut coin) = (0i128, 0i128);
    for bid in bids {
        let amount: i64 = bid.steps.iter().filter(|(p, a)| p.0 >= price && a.0 > 0).fold(0, |s, x| s.saturating_add(x.1.0));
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

/// Says how much each buyer gets. When there is not enough, those who would have given more
/// than the price come first, and among those who would give just that, luck decides.
fn who_gets(slate: &mut Slate, bids: &[Bid], price: i64, sold: i64, luck: Chance) {
    slate.buyers.clear();
    slate.gets.clear();
    let mut wanted = 0i64;
    for (i, bid) in bids.iter().enumerate() {
        let amount = want(bid, price);
        if amount > 0 {
            wanted = wanted.saturating_add(amount);
            slate.buyers.push((luck.who(books::key_of_party(bid.who)).draw(), i as u32));
        }
    }
    slate.buyers.sort_unstable();
    if wanted <= sold {
        slate.gets.extend(slate.buyers.iter().map(|(_, i)| (*i, want(&bids[*i as usize], price))));
        return;
    }
    let mut left = sold;
    for (_, i) in &slate.buyers {
        let bid = &bids[*i as usize];
        let sure: i64 = bid.steps.iter().filter(|(p, a)| p.0 > price && a.0 > 0).fold(0, |s, x| s.saturating_add(x.1.0));
        let gets = within(sure, bid.spend.0, price).min(left);
        left -= gets;
        slate.gets.push((*i, gets));
    }
    for (i, gets) in &mut slate.gets {
        if left == 0 {
            break;
        }
        let more = (want(&bids[*i as usize], price) - *gets).min(left);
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
            trades.push(Trade { ask: ask as usize, bid: *bid as usize, amount: Amount(amount), price: Price(price) });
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

// ---------------------------------------------------------------- prices on the door

/// Buyers go from door to door, the cheapest first. With `by`, one after another in the order in which the seller likes
/// them; and else by how much each part of what they came for matters to them. Whoever has no bread in the house
/// stands there at dawn, and whoever fills his larder comes in the afternoon.
fn by_the_door(slate: &mut Slate, asks: &[Ask], bids: &[Bid], luck: Chance, by: Option<(Price, &[f64])>) -> Meeting {
    let law = by;
    let mut out = Meeting::default();
    let offered = line_up(slate, asks, luck.why("among sellers"));
    if let Some((most, _)) = law { slate.sources.retain(|s| s.0 <= most.0); }
    out.left = Amount(offered);
    if slate.sources.is_empty() {
        out.unmet = Amount(bids.iter().fold(0i64, |sum, b| sum.saturating_add(wish(b))));
        out.short = out.unmet;
        out.turned_away = in_earnest(bids, i64::MAX);
        out.next = slate.levels.first().map(|l| Price(l.0));
        return out;
    }

    slate.buyers.clear();
    let among = luck.why("among buyers");
    slate.buyers.extend(bids.iter().enumerate().map(|(i, bid)| (among.who(books::key_of_party(bid.who)).draw(), i as u32)));
    slate.buyers.sort_unstable();
    if let Some((_, likes)) = law {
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
    let mut at = 0;
    let (mut sold, mut paid) = (0i64, 0i128);
    // The dearest door at which anybody bought, and how many doors anybody has been to.
    let (mut last, mut opened) = (0, 0);
    for n in 0..slate.errands.len() {
        let (keen, _, i, step) = slate.errands[n];
        let bid = &bids[i as usize];
        let (mut got, mut coin) = slate.got[i as usize];
        let mut here = 0i64;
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
            if more <= 0 { break; }
            let [least, most] = asks[ask as usize].each.map_or([0, i64::MAX], |e| [e[0].0, e[1].0]);
            if more < least {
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
            out.trades.push(Trade { ask: ask as usize, bid: i as usize, amount: Amount(amount), price: Price(price) });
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
    out.trades.sort_by_key(|t| (t.bid, t.ask));
    out.trades.dedup_by(|b, a| {
        let same = (a.bid, a.ask) == (b.bid, b.ask);
        if same { a.amount += b.amount; }
        same
    });
    out.sold = Amount(sold);
    out.left = Amount(offered - sold);
    out.next = slate.sources.get(opened).map(|s| Price(s.0));
    if sold <= 0 {
        out.turned_away = in_earnest(bids, i64::MAX);
        return out;
    }
    out.price = Some(Price((paid * ONE as i128 / sold as i128) as i64).max(Price(1)));
    if slate.left.iter().all(|l| *l == 0) {
        // The shelves are empty. Whoever came too late would have bought so much more at the last door.
        let lacks = slate.gets.iter().fold(0i64, |sum, (i, got)| sum.saturating_add((want(&bids[*i as usize], last) - got).max(0)));
        (out.unmet, out.short) = (Amount(lacks), Amount(lacks));
    }
    out.turned_away = went_without(slate, bids);
    out
}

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
