//! Going to market: what a works asks for what it has made, and what it would give for
//! goods, for hands and for coin.
//!
//! Goods and labour alike are asked for by one list that falls ([`list`]). What a run leaves
//! over is shared among all that goes into it, by its weight in the bill, so each thing may
//! get dearer by the same part before the run no longer pays. A works that earns well can
//! therefore outbid one that does not, a dear input stops the worst plants first, and two
//! dear inputs are not both paid for out of the same gain.

use crate::given::*;
use crate::machine;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::*;
use crate::stores::stands;
use base::*;
use board::{Look, Tray};
use books::Pledge;
use cost::roll::Goes;
use facts::{LoanKind, Ware};
use market::{Ask, Bid};

/// Everything a works does on the market day of one good.
pub fn goods(id: WorksId, w: &mut Workplace, s: usize, fresh: f64, look: &Look, tray: &mut Tray) {
    let (Some(purse), Some(store)) = (w.purse, w.store) else { return };
    // What this morning's runs have asked for is gone before the market opens: whoever bakes on the day on which he buys his flour does not count what is in the dough.
    let lies = w.lies(s, look);
    let shelf = &w.shelves[s];
    // Bricks for a new lining and machines that are waited for: wanted once and not by the week.
    let once = w.mending_of(shelf.good) + machine::lacking(w, shelf.good, look);
    let own = w.makes_a_week(shelf.good, look.facts);
    // Something that no plant here takes any more is sold; what is only not needed this
    // week is kept.
    let used = once > 0.0 || w.lines.iter().any(|l| l.is_lit() && of(&l.sum.takes, shelf.good) > 0.0);
    if shelf.made || !used {
        // Its own later steps come first; then the merchants.
        let later = if shelf.need > 0.0 { shelf.need * (1.0 + stands(w, s, shelf.usual, look).weeks(1.0)) } else { 0.0 };
        let keeps = later + once;
        offer(id, w, s, lies + fresh - keeps, purse, store, look, tray);
    }
    let shelf = &w.shelves[s];
    if shelf.need > own * (1.0 + look.given(&HIRE_FROM)) || once > lies || shelf.owed > 0.0 {
        buy(id, w, s, fresh, own, once, purse, store, look, tray);
    }
}

// ---------------------------------------------------------------- selling

#[allow(clippy::too_many_arguments)]
fn offer(id: WorksId, w: &mut Workplace, s: usize, spare: f64, purse: PurseId, store: StoreId, look: &Look, tray: &mut Tray) {
    w.shelves[s].offered = 0.0;
    let all = Amount::from_f64(spare);
    if !all.is_some() { return; }
    let good = w.shelves[s].good;
    // For less than the mint gives nobody sells silver beside it.
    let floor = floor(w, good, look).max(look.board.mints(w.town, good).unwrap_or(Price(0)));
    if w.shelves[s].ask.0 <= 0 {
        // The first time: a little under what others get here, or cost and a margin.
        let cost = w.lines.iter().find(|l| l.main(look.facts) == good).map(|l| l.sum.full);
        let line = ware_line(look.board, w.town, w.shelves[s].ware);
        let first = expects(look, &w.mind, w.town, good, None).map(|p| line.gets(Price::from_f64(p)).to_f64() * (1.0 - w.mind.step.clamp(0.0, 0.5)));
        let first = first.or(cost.map(|c| c * (1.0 + w.mind.margin.max(0.0)))).or(cost::to_have(look, w.town, good)).unwrap_or(0.0);
        w.shelves[s].ask = Price::from_f64(first);
    }
    let mut ask = w.shelves[s].ask.max(floor).max(Price(1));
    if let Some(held) = w.held_to
        && good == w.good
    {
        ask = ask.min(held.max(floor));
    }
    w.shelves[s].ask = ask;
    w.shelves[s].offered = spare;
    w.touched = look.day;
    let who = Party::Works(id);
    let weeks = w.cover_of(good, look);
    let raw = look.facts.find.raw[good];
    if !raw && w.shelves[s].made {
        // It stands on the shelf with its price on it, all of it at the same. Whoever empties the shelf
        // has emptied it, and next week it is dearer.
        let most = w.held_to.filter(|_| good == w.good).map_or(Price(i64::MAX), |held| held.max(floor));
        let tag = w.mind.tag(w.shelves[s].tag, ask, floor.max(Price(1))).min(most);
        w.shelves[s].tag = tag;
        tray.ask(w.town, w.shelves[s].ware, Ask { who, purse, store: Some(store), amount: all, least: tag, each: None, what: None });
        return;
    }
    w.shelves[s].tag = ask;
    // What does not keep is sold today or never, and what is only left over goes as it can.
    if !w.shelves[s].made || weeks < 1.0 {
        tray.ask(w.town, w.shelves[s].ware, Ask { who, purse, store: Some(store), amount: all, least: ask, each: None, what: None });
        return;
    }
    // What comes out of the ground has a price of the day. The week's share at the week's ask; the
    // rest of the heap is there too, but dearer, since somebody will come for it later: so a run on
    // a pit lifts the price by degrees.
    let first = market::pace(all, weeks * 7.0, 7.0).min(all);
    if first.is_some() { tray.ask(w.town, w.shelves[s].ware, Ask { who, purse, store: Some(store), amount: first, least: ask, each: None, what: None }); }
    let rest = all - first;
    if rest.is_some() {
        let dearer = ask.times(1.0 + 2.0 * w.mind.step.max(0.0)).max(ask);
        tray.ask(w.town, w.shelves[s].ware, Ask { who, purse, store: Some(store), amount: rest, least: dearer, each: None, what: None });
    }
}

/// How many times its usual margin it adds, by how much of what the town buys comes from it.
fn adds_alone(w: &Workplace, s: usize, look: &Look) -> f64 {
    let shelf = &w.shelves[s];
    // A row of small shops is as many sellers.
    let shops = w.lines.iter().filter(|l| l.is_lit() && l.main(look.facts) == shelf.good).map(|l| l.count).sum::<u32>().max(1) as f64;
    let sold = ware_line(look.board, w.town, shelf.ware).sold.a_week().0;
    let part = if sold > 0.0 { (shelf.flow / sold).min(1.0) / shops } else { 1.0 / shops };
    market::adds_alone(look.givens, part)
}

/// Under this nobody sells: what a run costs in the dearest plant that is still wanted, and for a
/// by-product, or what is left of something given up, what it is worth to keep it.
///
/// And what lies there is paid for already. The more of it stands on the stalls of the town, his own and that of others, the longer the last of it waits until somebody has to
/// make it anew, and the less it is worth to keep it ([`cost::if_kept`]). An oil well of 1950 had 5,000 tonnes in its tanks and pumped
/// no more, and sold none under 1.10 pounds, for that was what a tonne came to with the crew of the whole well on it; the town gave 0.65, and half
/// of its works stood still for want of oil.
fn floor(w: &Workplace, good: GoodId, look: &Look) -> Price {
    let warm = || w.lines.iter().filter(|l| l.is_lit() && l.main(look.facts) == good);
    // With the crew that is there anyway shared out as among the runs of a usual year. In `each` is what the landlord of a pit has, so it is in this as well.
    let keeps = keeps_of_a_pound(look, w.lode.as_ref(), w.at);
    let each = |l: &Line| l.sum.each + l.sum.at_pace(l.sum.pace.max(l.full(look.facts) * look.given(&USE))) / l.out(look.facts) / keeps;
    let wanted = warm().filter(|l| l.wished > 0.05 * l.most(look.facts)).map(each).reduce(f64::max);
    // Where none of them is, the cheapest: what little it makes is only to be seen.
    let costs = wanted.or_else(|| warm().map(each).reduce(f64::min));
    Price::from_f64(if_kept(look, &w.mind, w.town, good, costs))
}

/// Measures a week that it could sell beside those it has sold, if it asked no more than what a run costs: a founder's question ([`cost::more`]), put by somebody whose halls stand already. Of what the town would take
/// at that price he counts on the part that belongs to somebody who could make as much as he can, and on no more than he can make.
///
/// Without it a works planned by its own sales alone. In a country of 1843 two hundred larger ones had an empty shelf every week and a price half as high again as their costs, and made a sixteenth of what they could: whoever had once
/// made little had little to sell, sold little, and hoped for a fifth more of that.
fn could_sell_more(w: &Workplace, s: usize, look: &Look) -> f64 {
    let shelf = &w.shelves[s];
    let warm = || w.lines.iter().filter(|l| l.is_lit() && l.main(look.facts) == shelf.good);
    let could: f64 = warm().map(|l| l.most(look.facts) * l.out(look.facts)).sum();
    let Some(costs) = warm().map(|l| l.sum.each).reduce(f64::min).filter(|_| could > shelf.sold) else { return 0.0 };
    let Some(market) = cost::more::Market::at(look, w.town, shelf.good) else { return 0.0 };
    let others = (ware_line(look.board, w.town, shelf.ware).offered.a_week().0 - shelf.offered).max(0.0);
    (market.room(costs * (1.0 + look.given(&EITHER_WAY))).a_week().0 * could / (others + could)).min(could - shelf.sold)
}

/// After the market: what the sales say about the usual week, and what to ask next time.
pub fn after(w: &mut Workplace, s: usize, look: &Look) {
    let shelf = &w.shelves[s];
    if shelf.offered <= 0.0 { return had_none(w, s, look); }
    let line = ware_line(look.board, w.town, shelf.ware);
    let left = (shelf.offered - shelf.sold).max(0.0);
    let gone = left <= shelf.offered * look.given(&SOLD_OUT);
    // What it costs in the plant that makes it now, plant and all, and a margin.
    let fair = w.lines.iter().filter(|l| l.is_lit() && l.main(look.facts) == shelf.good).map(|l| l.sum.full).fold(0.0, f64::max) * (1.0 + w.mind.margin.max(0.0) * adds_alone(w, s, look));
    // Sold out: more would have gone. How much more at what it costs him, the board says for the whole town, and
    // a maker takes the part of it that belongs to somebody of their size.
    let orders = if gone {
        let ours = ByWeek::of(shelf.offered).a_month();
        let share = ours / line.offered.to_f64().max(ours);
        let missed = line.lacking_at(line.lacking(), fair).a_week().0 * share;
        shelf.sold + missed.max(shelf.sold * look.given(&HOPE_MORE)).max(could_sell_more(w, s, look))
    } else {
        shelf.sold
    };
    let floor = floor(w, shelf.good, look);
    let weeks = w.cover_of(shelf.good, look);
    let notice = look.given(&NOTICE);
    // What the plan itself leaves over of something that spoils within days. A shelf that
    // is to be put right in so many weeks is only a part of the way there on the evening of
    // every market, and by the next baking some of that is stale. To ask for more to be left
    // than the baker means to leave would lift the price of bread week by week for ever.
    let good = &look.facts.goods[shelf.good];
    let over = if fleeting(good) {
        look.given(&SPARE)
    } else {
        let part = 1.0 / look.given(&CATCH_UP).max(1.0);
        weeks * part / (1.0 - (1.0 - lost_in_a_week(good)) * (1.0 - part))
    };
    let lies = w.store.map_or(0.0, |store| look.books.has(store, shelf.good).to_f64());
    let need = shelf.need;
    let mind = w.mind;
    let raw = look.facts.find.raw[shelf.good];
    // Of all who came to this town for it, the part that went home without.
    let vain = line.in_vain();
    // Measures that its plants could make in a week.
    let could: f64 = w.lines.iter().filter(|l| l.is_lit() && l.main(look.facts) == shelf.good).map(|l| l.most(look.facts) * l.out(look.facts)).sum();
    let shelf = &mut w.shelves[s];
    // Dearer wool is passed on, and cheaper wool too, as far as he goes by what things cost him.
    if shelf.made && fair > 0.0 {
        shelf.ask = mind.passes_on(shelf.ask, shelf.cost, fair);
        shelf.cost = fair;
    }
    shelf.flow += (orders - shelf.flow) * notice;
    let usual = (shelf.flow + need).max(1e-9);
    let (has, likes) = if weeks < 1.0 { (if gone { 0.0 } else { left / usual }, over) } else { (lies.max(left) / usual, weeks) };
    if shelf.made {
        // With more on the shelf than he likes a maker thinks of what it costs him, as much as he
        // does whenever he guesses at a price. A penny in the shilling is all a price moves for
        // a week's bad trade; but when wheat has fallen to a third, a miller who only took off
        // pennies would sit on dear flour for half a year, his mill standing still.
        let over = if has + likes > 0.0 { ((has - likes) / (has + likes)).max(0.0) } else { 0.0 };
        // And he need not look at his shelf for that: an oil mill that stands idle four days in the week, at twenty pounds
        // for what costs it nine, has oil to sell as well. It makes no more than it sells, so its shelf never says so.
        let idle = if could > 0.0 && !gone { (1.0 - usual / could).clamp(0.0, 1.0) } else { 0.0 };
        let over = f64::max(over, idle);
        if !raw && fair > 0.0 && shelf.ask.to_f64() > fair { shelf.ask = shelf.ask.times(maths::pow(fair / shelf.ask.to_f64(), mind.made.cost * over)); }
        shelf.ask = if raw {
            let worth = mind.expects(&line.seen(), None).map_or(shelf.ask, |p| line.gets(p));
            // What a harvest cost is spent, and so it is no matter at the market. A pit is dug anew every week, and one that stands idle has coal to sell as a mill has flour. Without this pits dug less until the heap was right and
            // left the price where it was: in a town of 1843 twelve of them asked seven hundredths of a pound for coal that cost them three, dug a tenth of what they could, and the town went without a hundred thousand tonnes a month.
            let worth = if fair > 0.0 && worth.to_f64() > fair { worth.times(maths::pow(fair / worth.to_f64(), mind.made.cost * idle)) } else { worth };
            mind.of_the_day(worth, floor.max(Price(1)), has, likes)
        } else {
            mind.next_among(shelf.ask, floor.max(Price(1)), has, likes, line.price.map(|p| line.gets(p)), vain)
        };
    }
    // What is only lying about goes to whoever gives what it is worth to keep it.
    else { shelf.ask = floor.max(Price(1)); }
    shelf.offered = 0.0;
    shelf.sold = 0.0;
}

/// He had nothing to sell. Those who came for it in vain tell him as much as an emptied shelf would, and what he makes
/// next is dearer, up to what they would have given. Without this a shoemaker who had run out of leather still had last
/// year's price on his door when half the town stood before it, and never earned enough on the few pairs he made to buy more.
///
/// And an empty shelf does not say that nobody buys ([`is_unsold`]). A cart shop that had got no iron for half a year took it for that, reckoned
/// with nothing for a cart, and never made one again, though carts fetched three times their cost and hundreds were asked for in vain.
fn had_none(w: &mut Workplace, s: usize, look: &Look) {
    if w.shelves[s].made { w.shelves[s].last = look.day; }
    let shelf = &w.shelves[s];
    // What comes out of the ground has the price of the day, whoever asks it.
    if !shelf.made || shelf.ask.0 <= 0 || look.facts.find.raw[shelf.good] { return; }
    let line = ware_line(look.board, w.town, shelf.ware);
    let (Some(would_give), vain) = (line.keenest().map(|p| line.gets(Price::from_f64(p))), line.in_vain()) else { return };
    if vain <= 0.0 { return; }
    let weeks = w.cover_of(shelf.good, look);
    let would = w.mind.next_among(shelf.ask, floor(w, shelf.good, look).max(Price(1)), 0.0, weeks, line.price.map(|p| line.gets(p)), vain);
    let ask = would.min(would_give).max(shelf.ask);
    // Nobody has seen another price on the door since there was something behind it.
    (w.shelves[s].ask, w.shelves[s].tag) = (ask, ask);
}

// ---------------------------------------------------------------- buying

#[allow(clippy::too_many_arguments)]
fn buy(id: WorksId, w: &mut Workplace, s: usize, fresh: f64, own: f64, once: f64, purse: PurseId, room: StoreId, look: &Look, tray: &mut Tray) {
    let facts = look.facts;
    let shelf = &w.shelves[s];
    let good = shelf.good;
    let need = (shelf.need - own).max(0.0);
    let usual = expects(look, &w.mind, w.town, good, None).unwrap_or(if shelf.usual > 0.0 { shelf.usual } else { cost::to_have(look, w.town, good).unwrap_or(0.0) });
    if usual <= 0.0 { return; }
    let later = expects_in_a_year(look, &w.mind, w.town, good).unwrap_or(usual);
    // For the week that comes, and beyond that at each of four prices beside what it will cost later.
    let (now, store) = if fleeting(&facts.goods[good]) {
        // It has to serve for the one week that comes.
        ((need * (1.0 + look.given(&SPARE)) - w.at_hand(s, look)).max(0.0), [0.0; 4])
    } else {
        let keeps = !quick(&facts.goods[good]);
        let how = stands(w, s, later, look);
        let lot = if keeps { at_a_time(w, need * usual, look) } else { 1.0 };
        let has = w.at_hand(s, look) + fresh;
        let laid = laid_in(w, good, usual, look);
        let now = (need + once - has).max(0.0);
        // As the shelf runs low the dearer of these begin to count, and when it is cheap the shelf is never full.
        let store = RUNGS.map(|price| {
            let safe = if keeps { how.weeks(price) } else { 0.0 };
            // An hour's walk is no reason to buy thread for half a year at twice what it costs.
            let lot = if price > 1.0 { 1.0 } else { lot };
            if has >= need * (1.0 + safe + laid) + once && shelf.owed <= shelf.need { return 0.0; }
            (need * (safe + lot + laid) + once + shelf.owed - has - now).max(0.0)
        });
        (now, store)
    };
    let soon = store[3];
    if now + soon <= 0.0 { return; }
    let bears = gives(w, good, look);
    if bears <= 0.0 { return; }
    let (free, share) = lays_out(w, (need + once) * usual, look);
    let spend = Coin::from_f64(free * share);
    // What the coin does not reach for he would have on trust, from whoever knows him: as much as there are hands for.
    let hands = if w.tab.line.a_month.is_some() { manned(w, look) } else { 0.0 };
    let trusted = Amount::from_f64((now + soon) * hands).is_some();
    if !spend.is_some() && !trusted { return; }
    // Whoever has more in the purse than he likes to keep there gets nothing for it, and pays. Whoever has less keeps it for his hands.
    let how = if !trusted { market::NO_TRUST } else if w.spare(look) > w.keeps() { market::COIN_FIRST } else { market::TRUST_FIRST };
    let part = if trusted { hands } else { 1.0 };
    // Only what he could have paid for, or had on trust, he looks for in vain if he comes home without it.
    let mut comes = false;
    let mut bid = |steps: [(Price, Amount); 4], spend: Coin, days: i32| if steps.iter().any(|s| s.1.is_some()) {
        comes |= spend.is_some() || trusted;
        tray.bid(w.town, w.shelves[s].ware, Bid { who: Party::Works(id), purse, store: Some(room), steps, spend, days, pledge: None });
    };
    // What the week needs it takes up to what a run bears.
    bid(list(look, bears, usual, now * part), spend, how);
    // What is to lie there, out of coin that need not lie in the purse, or on trust.
    let mut before = 0.0;
    let steps = std::array::from_fn(|n| {
        let more = (store[n] * part - before).max(0.0);
        before = f64::max(before, store[n] * part);
        (Price::from_f64((later * RUNGS[n] * UP_TO).min(bears)), Amount::from_f64(more))
    });
    let left = (w.spare(look) - w.keeps() - spend.to_f64()).max(0.0);
    bid(steps, Coin::from_f64(left * share), how | market::TO_KEEP);
    w.shelves[s].bidding = comes;
}

/// The most that it gives for a measure of something: what a run bears, or a mending, or what a machine is worth to it.
fn gives(w: &Workplace, good: GoodId, look: &Look) -> f64 {
    let mends = w.mends.iter().filter(|m| of(&m.goods, good) > 0.0).map(|m| m.bears * of(&m.at, good)).fold(0.0, f64::max);
    bears(w, good, look).max(holds_up(w, good, look)).max(mends).max(machine::worth(w, good, look))
}

/// Coin that is free for goods, and the part of it for something of which it needs so much, in pounds. Wages come first. What is left goes to the goods by their weight in
/// what it buys, and something small is bought whole.
fn lays_out(w: &Workplace, needs: f64, look: &Look) -> (f64, f64) {
    let by_week: f64 = w.shelves.iter().filter(|x| !x.made).map(|x| x.need * x.usual).sum();
    let mending: f64 = w.mends.iter().flat_map(|m| m.goods.iter()).map(|(g, a)| a * w.shelf(*g).map_or(0.0, |k| w.shelves[k].usual)).sum();
    let bill = (by_week + mending + machine::to_pay(w, look)).max(1e-9);
    (w.spare(look) - 2.0 * w.wages(), (needs / bill * look.given(&SPENDS)).clamp(0.05, 1.0))
}

/// Once a week the master looks at his yard. Of what will not last until the next market he sends for some to
/// another town ([`cost::sends_for`]), up to what he bid at home: as much as he uses until it can be here and a week longer.
///
/// Before that he stood and waited, though the same stuff lay unsold a day's drive away: no merchant brings eleven kilograms of glue a week to a paper mill, nor has heard that it stands still.
pub fn sends(id: WorksId, w: &Workplace, look: &Look, tray: &mut Tray) {
    let (Some(purse), Some(store)) = (w.purse, w.store) else { return };
    let who = Party::Works(id);
    for (s, shelf) in w.shelves.iter().enumerate() {
        let g = &look.facts.goods[shelf.good];
        let need = (shelf.need - w.makes_a_week(shelf.good, look.facts)).max(0.0);
        if shelf.made || need <= 0.0 || fleeting(g) || quick(g) || look.board.has_sent_for(who, shelf.good) { continue; }
        let has = w.at_hand(s, look);
        if has >= need { continue; }
        let bears = gives(w, shelf.good, look);
        let Some(there) = cost::sends_for(look, w.town, shelf.good, bears) else { continue };
        let (free, share) = lays_out(w, need * shelf.usual, look);
        let (much, spend) = (need * (there.weeks + 1.0) - has, Coin::from_f64(free * share));
        if spend.is_some() { tray.order(there.order(who, purse, store, w.town, shelf.good, bears, much, spend)); }
    }
}

/// Weeks' use of something that it buys at a time, when a week of it costs so much. Something small is bought seldom and much at a time: going to market
/// costs an hour, and what lies on the shelf costs the waiting. This is where the two meet.
pub(crate) fn at_a_time(w: &Workplace, a_week: f64, look: &Look) -> f64 {
    let trip = look.given(&TO_MARKET) * w.posts.first().map_or(look.given(&FIRST_WAGE), |p| p.usual.max(1e-6));
    let lot = maths::sqrt(2.0 * trip * rate::WEEKS_IN_YEAR / (w.mind.patience.max(0.01) * a_week.max(1e-9)));
    // Nobody buys further ahead than a year, and the market meets once a week.
    1.0 + (lot * rate::WEEKS_IN_YEAR) / (lot + rate::WEEKS_IN_YEAR)
}

/// Prices beside what it reckons with for later at which a works asks itself how much ought to lie there, and up to where the answer to each
/// holds: half way to the next, by ratio.
const RUNGS: [f64; 4] = [2.0, 1.41, 1.0, 0.71];
const UP_TO: f64 = 1.19;

/// Weeks' use of something that ought to lie in the yard before ice or low water stop the boats that bring
/// it (`Board::ahead`). The merchants lay it in as well, and theirs will be dearer in the winter by what it
/// cost them to have it lying; whoever waits more cheaply than they do buys in October.
fn laid_in(w: &Workplace, good: GoodId, usual: f64, look: &Look) -> f64 {
    let Some(l) = look.board.dear_ahead(w.town, good) else { return 0.0 };
    // As much dearer as the part of the town's supply is that has to come another way.
    let by_month = l.by_month.map(|m| m * l.part);
    cost::lays_in(look, &by_month, (l.today * l.part) as f64, usual, w.mind.patience.max(0.0) / rate::WEEKS_IN_YEAR + lost_in_a_week(&look.facts.goods[good]))
}

/// Of the work it would like to do in a week, the part for which it has hands in its pay, or coin to hire them ([`hands`]).
///
/// Whoever has goods on trust owes for them whether they are worked up or not. A wine cellar without a penny for anybody to press them had fruit
/// from the farms for forty pounds, let it rot, failed, and had more under its next owner: fourteen times in five years.
fn manned(w: &Workplace, look: &Look) -> f64 {
    let wage = |trade: TradeId| w.posts.iter().find(|p| p.trade == trade).map_or(0.0, |p| p.usual);
    let asks: f64 = w.lines.iter().filter(|l| l.is_lit()).map(|l| l.wished * l.sum.hands.iter().map(|h| h.1 * wage(h.0)).sum::<f64>()).sum();
    if asks <= 0.0 { return 1.0; }
    let more = (w.spare(look) - 2.0 * w.wages()).max(0.0) / rate::WEEKS_IN_MONTH;
    // What a master does himself is done, coin or no coin.
    let own: f64 = w.posts.iter().map(|p| (p.own + p.boys) * p.usual).sum::<f64>() * DAYS;
    ((w.wages() + own + more) / asks).min(1.0)
}

/// How many times its price everything that goes into a run could cost, goods and hands
/// alike, before the run no longer paid. That shares what it leaves over among them by their
/// weight in the bill. The best of its runs bear a little more than the middle one.
fn bears_times(l: &Line, w: &Workplace, look: &Look) -> f64 {
    if l.sum.gross > 0.0 { brings_now(l, w, look) / l.sum.gross * (1.0 + look.given(&EITHER_WAY)) } else { 1.0 }
}

/// The most the best of its plants would bear for one measure of something it takes: so many
/// times the price at which the run was reckoned. Not the usual price, in which years gone by
/// still weigh: when flour and bread have both doubled the baker would offer less than the
/// miller has to ask. And not today's either, if flour has gone up since the run was reckoned:
/// the dearer it got, the more he would offer for it.
fn bears(w: &Workplace, good: GoodId, look: &Look) -> f64 {
    w.lines.iter().filter(|l| l.is_lit() && of(&l.sum.takes, good) > 0.0).map(|l| of(&l.sum.at, good) * bears_times(l, w, look)).fold(0.0, f64::max)
}

/// What it is worth to a works that this one thing does not hold up all the rest.
///
/// By its weight in the bill a shoemaker would give a farthing more for thread, and stand idle for a month beside a hide that is cut
/// already, while whoever sews at home gives ten times the price. So for something small he goes up until his whole bill feels it. And where all
/// else lies there and is paid for, whatever the run leaves over is there for the one thing that is lacking: nothing else asks for a part of it.
fn holds_up(w: &Workplace, good: GoodId, look: &Look) -> f64 {
    if w.store.is_none() { return 0.0; }
    let there = |g: GoodId, much: f64| w.shelf(g).map_or(0.0, |s| w.at_hand(s, look)) >= much;
    w.lines
        .iter()
        .filter(|l| l.is_lit() && of(&l.sum.takes, good) > 0.0 && needed(look, l.recipe, good))
        .map(|l| {
            let (at, amount) = (of(&l.sum.at, good), of(&l.sum.takes, good));
            // Half a week's work, or a run where that is more.
            let half = (l.wished * 0.5).max(1e-9);
            let only = l.sum.takes.iter().all(|(g, a)| *g == good || !needed(look, l.recipe, *g) || there(*g, a * half));
            let gain = if only { (brings_now(l, w, look) - l.sum.gross).max(0.0) } else { 0.0 };
            let worth = at + gain.max(l.sum.gross * look.given(&TRIFLE)) / amount;
            if !only_drives(look, l.recipe, good) { return worth; }
            // What only turns the wheels is worth no more than the hands who would turn them.
            let hour = l.sum.wages / l.sum.hands.iter().map(|h| h.1).sum::<f64>().max(1e-9);
            worth.min(by_hand(look, w.town, l, good, 1.0) * hour / amount).max(at)
        })
        .fold(0.0, f64::max)
}

// ---------------------------------------------------------------- hands

/// The market day of a trade: hires where hands are missing, and lets some go where there
/// have been too many for some weeks.
///
/// Small shops pay by the piece, as shoemakers, tailors, weavers and nailers did in 1750 (from memory): a week without leather is a week
/// without pay, and whoever has nothing to sew looks for something else on Monday. A mill keeps its people for some weeks, since it would not find the like
/// again. When small shops kept them as mills do, two months without an input took all their coin, for hands who sat there, and they ended with the
/// leather on the shelf and nobody to pay for sewing it.
pub fn hands(id: WorksId, w: &mut Workplace, p: usize, look: &Look, tray: &mut Tray) {
    let Some(purse) = w.purse else { return };
    let Post { trade, usual, have, want, .. } = w.posts[p];
    // Where nobody of a trade is to be had, others are hired who do it less well.
    let instead: f64 = if w.posts.iter().map(|x| x.want).fold(0.0, f64::max) <= want {
        w.posts.iter().filter(|x| x.trade != trade && x.vain >= 3).map(|x| (x.want - x.have).max(0.0) / look.given(&WRONG_HAND)).sum()
    } else {
        0.0
    };
    let want = want + instead;
    let gap = want - have;
    if gap > (want * look.given(&HIRE_FROM)).max(0.05) {
        w.posts[p].over = 0;
        // An hour is worth its wage and its part of whatever a run leaves over.
        let most = w
            .lines
            .iter()
            .filter(|l| l.is_lit() && of(&l.sum.hands, trade) > 0.0)
            .map(|l| usual * bears_times(l, w, look))
            .fold(if w.mends.is_empty() && instead <= 0.0 { 0.0 } else { usual * (1.0 + look.given(&HAGGLES)) }, f64::max);
        // Those who are there anyway, or are hired in his place (above), would do it in their way (`week::staffed`), so nobody gives more for an overseer than for the hands who could do
        // without him, nor for a fitter than for the labourers who would do half as much. Without that three engine works of 1842 paid their fitters a hundred and thirty times what a labourer had.
        let most = most.min(cost::hiring::others(look, w.town, trade, w.posts.iter().map(|x| x.trade), look.given(&WRONG_HAND)));
        // Nobody is hired who cannot be paid: a month's wages lie ready for whoever comes.
        let free = w.spare(look) - 2.0 * w.wages();
        let spend = Coin::from_f64(free / (DAYS * rate::WEEKS_IN_MONTH));
        if most <= 0.0 || usual <= 0.0 || !spend.is_some() { return; }
        let lacks = cost::hiring::Lacks { trade, hours: gap, worth: most };
        let (most, usual) = cost::hiring::names(look, w.town, &lacks, cost::hiring::Names::List);
        let long = look.luck(w.key, "hired for").nth(trade.0 as i64).between(0.7, 1.3) * look.given(&HIRED_FOR);
        let steps = list(look, most, usual, gap);
        w.posts[p].bidding = true;
        let bid = Bid { who: Party::Works(id), purse, store: None, steps, spend, days: long as i32, pledge: None };
        tray.bid(w.town, w.posts[p].ware, bid);
        return;
    }
    let small = w.small;
    let post = &mut w.posts[p];
    if post.have > want * (1.0 + look.given(&LET_GO_FROM)) + 0.05 {
        post.over = post.over.saturating_add(1);
        // With no work at all nobody is kept waiting for it.
        if want <= 0.0 || small || post.over as f64 >= look.given(&LET_GO_AFTER) {
            let many = (post.have - want) * if want <= 0.0 || small { 1.0 } else { look.given(&LET_GO) };
            let_go(id, w, trade, many, tray, look);
        }
    } else {
        post.over = 0;
    }
}

/// The hands of a works that has long stood, on the evening on which its country is laid out: as many
/// as the work of its weeks takes.
pub fn keeps(id: WorksId, w: &Workplace, look: &Look, tray: &mut Tray) {
    let Some(purse) = w.purse else { return };
    for p in w.posts.iter().filter(|p| p.want - p.have >= 0.05) { cost::hiring::as_ever(look, tray, (Party::Works(id), purse, w.town), p.trade, p.want - p.have, look.given(&HIRED_FOR)); }
}

/// What a works that has long stood buys and sells in a usual month, on the same evening: for whoever writes down what it owes and is
/// owed (`cost::Buyer`).
pub fn trades(id: WorksId, w: &Workplace, look: &Look, tray: &mut Tray) {
    let (Some(purse), Some(store), true) = (w.purse, w.store, w.stands()) else { return };
    let who = Party::Works(id);
    let none = (Price::default(), Amount::NONE);
    for s in &w.shelves {
        let price = Price::from_f64(if s.made { ware_line(look.board, w.town, s.ware).price.map_or(s.usual, Price::to_f64) } else { s.usual });
        let makes: f64 = w.lines.iter().map(|l| l.wished * of(&look.facts.recipes[l.recipe].makes, s.good)).sum();
        let amount = Amount::from_f64(if s.made { makes } else { s.need } * rate::WEEKS_IN_MONTH);
        if !amount.is_some() || price.0 <= 0 { continue; }
        if s.made {
            tray.ask(w.town, s.ware, Ask { who, purse, store: Some(store), amount, least: price, each: None, what: None });
        } else {
            tray.bid(w.town, s.ware, Bid { who, purse, store: Some(store), steps: [(price, amount), none, none, none], spend: price.of(amount), days: market::TRUST_FIRST, pledge: None });
        }
    }
}

/// So many hours a day of a trade fewer. Whoever came last goes first.
pub fn let_go(id: WorksId, w: &mut Workplace, trade: TradeId, hours: f64, tray: &mut Tray, look: &Look) {
    let until = look.day + look.given(&HIRED_FOR) as i32;
    w.jobs.fewer(trade, hours, Goes::Cut { until }, |_| false, |act| tray.book(Party::Works(id), 0, act));
    if let Some(p) = w.post(trade) { w.posts[p].have = w.posts[p].own + w.posts[p].boys + w.jobs.hours_of(trade); }
}

/// Everybody goes home.
pub fn let_all_go(id: WorksId, w: &mut Workplace, tray: &mut Tray) {
    w.jobs.all_go(|act| tray.book(Party::Works(id), 0, act));
    for p in &mut w.posts { p.have = p.own + p.boys; }
}

// ---------------------------------------------------------------- coin

/// Of a loan that it asks for, the part that it wants at the rate of the day; the rest only if coin is cheap.
const FIRST_STEPS: f64 = 0.7;

/// Borrows against what lies in its store when the purse is light: grain has to be paid
/// for in autumn and flour is sold all year.
pub fn coin(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    let (Some(purse), Some(store)) = (w.purse, w.store) else { return };
    if !w.stands() || w.is_cold() { return; }
    let ware = look.facts.ware(Ware::Loan(LoanKind::Safe));
    if !look.meets(w.town, ware) { return; }
    let lacks = w.keeps() * 0.5 - w.spare(look);
    if lacks < 1.0 { return; }
    // What others owe him for goods is as good as coin to whoever knows them, and costs less than a loan on his shelves.
    if let Some((deal, amount)) = cost::turns_to_coin(look, Party::Works(id), w.town, purse, lacks) {
        let usual = ware_line(look.board, w.town, ware).price.map_or(w.mind.patience * 0.5, Price::to_f64);
        let steps = list(look, w.mind.patience * 1.5, usual.min(w.mind.patience), amount);
        let spend: Coin = steps.iter().map(|(p, a)| p.of(*a)).sum();
        tray.bid(w.town, ware, Bid { who: Party::Works(id), purse, store: None, steps, spend, days: 90, pledge: Some(Pledge::Promise(deal)) });
        return;
    }
    let owed: f64 = w.loans.iter().map(|d| owed(look, *d)).sum();
    // By what lies on his shelves as his book has it ([`crate::trust`]).
    let could = w.tab.stock * look.given(&judging::IN_A_HURRY) - owed;
    // Nobody writes papers for a week's flour. He asks for as much as they are written for, or does without.
    let least = cost::least_loan(look, w.town, LoanKind::Safe);
    let amount = lacks.max(least / FIRST_STEPS).min(could);
    if amount * FIRST_STEPS < least { return; }
    let usual = ware_line(look.board, w.town, ware).price.map_or(w.mind.patience * 0.5, Price::to_f64);
    // Nobody who asks a tenth for waiting borrows at more, except to stay open.
    let steps = list(look, w.mind.patience * 1.5, usual.min(w.mind.patience), amount * FIRST_STEPS);
    let spend: Coin = steps.iter().map(|(p, a)| p.of(*a)).sum();
    let bid = Bid { who: Party::Works(id), purse, store: None, steps, spend, days: 365, pledge: Some(Pledge::Goods(store)) };
    tray.bid(w.town, ware, bid);
}

/// Pounds of wages, rents and dues that somebody should have paid already. They come before the
/// lenders, and fall due again by themselves on every payday, also when the job itself has ended.
pub fn unpaid(look: &Look, who: Party) -> f64 {
    look.books.owes(who).into_iter().map(|d| look.books.deal(d)).filter(|d| !matches!(d.terms, books::Terms::Loan { .. } | books::Terms::Trust { .. })).map(|d| d.behind.to_f64()).sum()
}

/// Pounds that stand on a works, beyond the coin that lies there for them: its loans, what it had on trust, and what its hands and landlords wait for. All of it goes along with the
/// works, whoever has it.
pub fn stands_on(look: &Look, id: WorksId, w: &Workplace) -> f64 {
    let who = Party::Works(id);
    let owes = unpaid(look, who) + look.books.owes(who).into_iter().map(|d| owed(look, d)).sum::<f64>();
    (owes - w.free(look)).max(0.0)
}

/// Pounds still owed on a loan.
pub fn owed(look: &Look, deal: DealId) -> f64 {
    match &look.books.deal(deal).terms {
        books::Terms::Loan { owed, .. } | books::Terms::Trust { owed, .. } if look.books.deal(deal).ended.is_none() => owed.to_f64(),
        _ => 0.0,
    }
}
