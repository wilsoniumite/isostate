//! A market tried alone: three made-up towns that bake, buy and trade one good, and
//! nothing else in the world. No planet, no facts, no days off.
//!
//! What it is for stands in `market`'s own door, under "What to measure first": how often
//! the price is a scarcity, how far it moves from week to week, whether it swings by itself,
//! and how it comes to rest after a shock. It is tried in two ways: everybody lined up and one price for all,
//! as corn is sold, and each maker with a price on the door, as pots are. The people here are drawn with the same habits as
//! those of the game and meet by the same rule; only who they are is made up.

use super::Command;
use super::args::Args;
use super::figures::short;
use base::*;
use market::{Ask, Bid, Habit, Meeting, Seen, meet, pace, posted, steps};

pub(crate) const MARKET: Command = Command {
    name: "market",
    short: "tries the market alone, with three made-up towns",
    help: "
iso-run market: three towns, Ambry, Bexley and Corrow, with bakers, buyers and carriers, and
one good. Ambry makes it cheaply, Bexley at a middling cost, Corrow dearly.

  iso-run market
  iso-run market --shock harvest --at 260 --weeks 520 --every 4

  --weeks N        how long (default 520: ten years)
  --every N        prints every Nth week (default 26)
  --makers N       in each town (default 5)
  --buyers N       in each town (default 60). With three of them a village can be seen
  --bends X        how easily people do without: 0.4 for bread, 1 keeps the spending even,
                   2 for what is easily replaced (default 0.7)
  --spread X       how unlike people are (default 0.3)
  --spare X        how much more the makers could make than is wanted (default 0.15)
  --carriage X     pounds to bring one to the next town (default 0.25)
  --alone          no carriers: three towns that know nothing of one another
  --only WAY       crowd (one price for all, of the day) or door (each maker's own, which stands
                   until it is a tenth off). Without it both are tried, on the same luck
  --raw            instead: which goods of the facts are sold in a crowd, and which with a price on
                   the door
  --shock KIND     none (the default), harvest (Ambry makes a third for half a year),
                   crowd (Corrow wants half as much again from then on), dear (making costs
                   half as much again everywhere)
  --at WEEK        when it comes (default: half way)
  --luck N         another run of luck
  --given KEY=VALUE  changes a given number, such as how long a price is remembered
",
    run: try_it,
};

/// About what a sack of something ordinary costs. Only the ratios matter.
const COSTS: [f64; 3] = [1.0, 1.25, 1.6];
const NAMES: [&str; 3] = ["Ambry", "Bexley", "Corrow"];
const YEAR: usize = 52;
/// Weeks of sales on a maker's shelf.
const COVER: f64 = 3.0;

#[derive(Clone, Copy, PartialEq)]
enum Shock { None, Harvest, Crowd, Dear }

struct Trial { makers: usize, buyers: usize, bends: f64, spread: f64, spare: f64, carriage: f64, carriers: bool, shock: Shock, at: usize, luck: Chance, givens: Givens, door: bool }

/// Reckons as a works does (`works/market_day.rs`): `flow` is what is asked for in a usual week, `fair` its
/// cost and a margin when it last thought about it.
struct Maker { habit: Habit, cost: f64, a_week: f64, shelf: Amount, ask: Price, tag: Price, flow: f64, fair: f64 }
struct Buyer { habit: Habit, wants: f64, spends: f64 }
struct Town { makers: Vec<Maker>, buyers: Vec<Buyer>, prices: Vec<Option<Price>>, slow: Option<f64>, weeks: Vec<Week> }
/// Buys in one town and has it in the next a week later.
struct Carrier { habit: Habit, from: usize, to: usize, there: Amount, on_the_way: Amount, paid: f64 }

#[derive(Clone, Copy)]
struct Week { price: Option<f64>, sold: f64, unmet: f64, short: f64, scarce: bool, came: f64 }

fn try_it(args: &mut Args) -> Result<(), String> {
    if args.flag("raw") {
        let facts = super::setup::work_out(args)?.catalogue;
        args.done()?;
        for (raw, how) in [(true, "In a crowd, at the price of the day"), (false, "With a price on the door")] {
            let names: Vec<&str> = facts.goods.iter().filter(|(id, _)| facts.find.raw[*id] == raw).map(|(_, g)| g.name.as_str()).collect();
            println!("{how}, {} goods:\n  {}\n", names.len(), names.join(", "));
        }
        return Ok(());
    }
    let weeks = args.number("weeks", 520usize)?.max(2);
    let every = args.number("every", 26usize)?.max(1);
    let shock = match args.text("shock")?.as_deref() {
        None | Some("none") => Shock::None,
        Some("harvest") => Shock::Harvest,
        Some("crowd") => Shock::Crowd,
        Some("dear") => Shock::Dear,
        Some(other) => return Err(format!("--shock {other}: there is none, harvest, crowd and dear")),
    };
    let ways: &[bool] = match args.text("only")?.as_deref() {
        None => &[false, true],
        Some("crowd") => &[false],
        Some("door") => &[true],
        Some(other) => return Err(format!("--only {other}: there is crowd and door")),
    };
    let mut trial = Trial {
        door: false,
        makers: args.number("makers", 5usize)?.max(1),
        buyers: args.number("buyers", 60usize)?.max(1),
        bends: args.number("bends", 0.7)?,
        spread: args.number("spread", 0.3)?,
        spare: args.number("spare", 0.15)?,
        carriage: args.number("carriage", 0.25)?,
        carriers: !args.flag("alone"),
        shock,
        at: args.number("at", weeks / 2)?,
        luck: Chance::new(args.number("luck", 1u64)?),
        givens: super::setup::givens(args)?,
    };
    args.done()?;
    for (n, door) in ways.iter().enumerate() {
        trial.door = *door;
        if n > 0 { println!(); }
        println!("{}", if *door { "WITH A PRICE ON EVERY DOOR" } else { "ONE PRICE FOR ALL, OF THE DAY" });
        one_way(&trial, weeks, every);
    }
    Ok(())
}

fn one_way(trial: &Trial, weeks: usize, every: usize) {
    let shock = trial.shock;
    let mut towns: Vec<Town> = (0..3).map(|t| town(trial, t)).collect();
    let mut carriers = if trial.carriers { carriers(trial) } else { Vec::new() };
    println!("{:>5}  {}", "week", NAMES.map(|n| format!("{n:>9} {:>7} {:>7}", "sold", "short")).join("   "));
    for week in 0..weeks {
        live(trial, &mut towns, &mut carriers, week);
        if week % every == 0 || (week == trial.at && shock != Shock::None) {
            let row = towns.iter().map(|t| {
                let w = t.weeks[week];
                format!("{:>9} {:>7} {:>7}", short(w.price.map(|p| p as f32)), short(Some(w.sold as f32)), short(Some(w.short as f32)))
            });
            println!("{week:>5}  {}{}", row.collect::<Vec<_>>().join("   "), if week == trial.at && shock != Shock::None { "   the shock" } else { "" });
        }
    }
    for (t, town) in towns.iter().enumerate() { study(trial, t, town); }
}

fn who(town: usize, kind: &str, n: usize) -> Key { key_of(kind).and(town as u64).and(n as u64) }

fn town(trial: &Trial, t: usize) -> Town {
    let patience = 0.10;
    // A hundred a week are wanted in each town at its own cost, however many want them.
    let wanted = 100.0;
    let makers = (0..trial.makers)
        .map(|n| {
            let luck = trial.luck.who(who(t, "maker", n));
            let cost = luck.why("cost").around(COSTS[t], 0.06);
            let habit = Habit::draw(&trial.givens, luck, patience, trial.spread);
            let a_week = wanted * (1.0 + trial.spare) / trial.makers as f64;
            Maker { habit, cost, a_week, shelf: Amount::from_f64(a_week * 2.0), ask: Price::from_f64(cost * (1.0 + habit.margin)), tag: Price(0), flow: wanted / trial.makers as f64, fair: 0.0 }
        })
        .collect();
    let buyers = (0..trial.buyers)
        .map(|n| {
            let luck = trial.luck.who(who(t, "buyer", n));
            let wants = luck.why("wants").around(wanted / trial.buyers as f64, 0.4);
            // Enough to pay twice the usual price, on the middle. The poorest are the first
            // to go without.
            Buyer { habit: Habit::draw(&trial.givens, luck, patience, trial.spread), wants, spends: wants * COSTS[t] * luck.why("purse").around(2.2, 0.4) }
        })
        .collect();
    Town { makers, buyers, prices: Vec::new(), slow: None, weeks: Vec::new() }
}

fn carriers(trial: &Trial) -> Vec<Carrier> {
    let mut all = Vec::new();
    for from in 0..3 {
        for to in (0..3).filter(|to| *to != from) {
            for n in 0..3 {
                let luck = trial.luck.who(who(from * 3 + to, "carrier", n));
                all.push(Carrier { habit: Habit::draw(&trial.givens, luck, 0.10, trial.spread), from, to, there: Amount::NONE, on_the_way: Amount::NONE, paid: 0.0 });
            }
        }
    }
    all
}

impl Town {
    fn seen(&self, raw: bool) -> Seen {
        let last = self.prices.iter().rev().take(8).find_map(|p| *p);
        let year_ago = self.prices.len().checked_sub(YEAR).and_then(|w| self.prices[w]);
        Seen { last, slow: self.slow.map(Price::from_f64), year_ago, long: None, raw }
    }
}

/// One week in all three towns. Everybody looks at last week's prices, and then meets.
fn live(trial: &Trial, towns: &mut [Town], carriers: &mut [Carrier], week: usize) {
    let day = Day(week as i32 * 7);
    let struck = trial.shock != Shock::None && week >= trial.at;
    let seen: Vec<Seen> = towns.iter().map(|t| t.seen(!trial.door)).collect();
    for c in carriers.iter_mut() { c.there += std::mem::take(&mut c.on_the_way); }

    for (t, town) in towns.iter_mut().enumerate() {
        let (mut asks, mut bids) = (Vec::new(), Vec::new());
        for (n, m) in town.makers.iter_mut().enumerate() {
            let cost = m.cost * if struck && trial.shock == Shock::Dear { 1.5 } else { 1.0 };
            let poor = struck && trial.shock == Shock::Harvest && t == 0 && week < trial.at + YEAR / 2;
            let could = m.a_week * if poor { 0.33 } else { 1.0 };
            // He makes what is asked for in a week, and what puts his shelf right within some weeks; and
            // nothing at a price that does not pay.
            let expects = m.habit.expects(&seen[t], Some(Price::from_f64(cost))).map_or(cost, Price::to_f64);
            let wishes = (m.flow + (COVER * m.flow - m.shelf.to_f64()) / 6.0).clamp(0.0, could);
            // Whoever writes his own price writes one that pays; whether it sells is another thing.
            if trial.door || expects >= cost * 0.95 { m.shelf += Amount::from_f64(wishes); }
            // With more on the shelf than he likes he thinks of what it cost him.
            let fair = cost * (1.0 + m.habit.margin);
            m.ask = m.habit.passes_on(m.ask, m.fair, fair);
            m.fair = fair;
            let weeks = m.shelf.to_f64() / m.flow.max(1e-9);
            let over = ((weeks - COVER) / (weeks + COVER)).max(0.0);
            if m.ask.to_f64() > fair { m.ask = m.ask.times(maths::pow(fair / m.ask.to_f64(), m.habit.made.cost * over)); }
            m.ask = if trial.door {
                let vain = town.weeks.last().map_or(0.0, |w| w.short / (w.sold + w.short).max(1e-9));
                m.habit.next_among(m.ask, Price::from_f64(cost), weeks, COVER, seen[t].last, vain)
            } else {
                m.habit.next_ask(m.ask, Price::from_f64(cost), weeks, COVER)
            };
            if trial.door {
                m.tag = m.habit.tag(m.tag, m.ask, Price::from_f64(cost));
                asks.push(ask(who(t, "maker", n), m.shelf, m.tag));
            } else {
                asks.push(ask(who(t, "maker", n), pace(m.shelf, COVER * 7.0, 7.0), m.ask));
            }
        }
        for (n, b) in town.buyers.iter().enumerate() {
            // Two weeks in three, each in weeks of their own.
            let luck = trial.luck.who(who(t, "buyer", n)).on(day);
            if !luck.why("comes").happens(2.0 / 3.0) { continue; }
            let more = if struck && trial.shock == Shock::Crowd && t == 2 { 1.5 } else { 1.0 };
            let Some(worth) = b.habit.expects(&seen[t], None).or(Some(Price::from_f64(COSTS[t]))) else { continue };
            bids.push(bid(who(t, "buyer", n), steps(worth, Amount::from_f64(b.wants * 1.5 * more), trial.bends), b.spends * 1.5 * more));
        }
        // Carriers come after everybody who lives here: who of them sells, and who buys.
        let at_the_end = [asks.len(), bids.len()];
        let (mut sellers, mut takers) = (Vec::new(), Vec::new());
        for (n, c) in carriers.iter().enumerate() {
            if c.to == t && c.there.is_some() {
                // What it cost is spent. It is sold for what it brings, and not for less than
                // it would fetch where it came from.
                let floor = Price::from_f64((c.paid * 0.9).max(0.01));
                let hopes = c.habit.expects(&seen[t], None).unwrap_or(floor);
                asks.push(ask(who(t, "seller", n), c.there, floor.max(hopes.times(0.97))));
                sellers.push(n);
            } else if c.from == t {
                let there = seen[c.to];
                let Some(hopes) = c.habit.expects(&there, None) else { continue };
                let most = (hopes.to_f64() - trial.carriage) / (1.0 + c.habit.margin);
                if most <= 0.0 { continue; }
                // One price and not a list: above it the way does not pay.
                let mut list = [(Price(0), Amount::NONE); 4];
                list[0] = (Price::from_f64(most), Amount::from_f64(10.0));
                bids.push(bid(who(t, "carrier", n), list, most * 10.0));
                takers.push(n);
            }
        }
        let luck = trial.luck.who(who(t, "town", 0)).on(day);
        let met = if trial.door { posted(&asks, &bids, Default::default(), luck) } else { meet(&asks, &bids, Default::default(), luck) };
        let had: Vec<f64> = town.makers.iter().map(|m| m.shelf.to_f64()).collect();
        let mut got = Vec::new();
        market::had(bids.len(), &met.trades, &mut got);
        let costs = trial.door.then(|| Price::from_f64(COSTS[t]));
        let vain = market::told(&bids, &got, market::Stall { paid: met.paid, asked: met.asked, still: met.still, costs }, Bid::comes_for, |n| bids[n].spend);
        settle(town, carriers, &met, &vain, at_the_end, &sellers, &takers);
        // Whoever sold out would have sold more: his part of what was lacking, or a fifth.
        for (n, m) in town.makers.iter_mut().enumerate() {
            let (sold, brought) = (had[n] - m.shelf.to_f64(), asks[n].amount.to_f64());
            let share = brought / asks.iter().map(|a| a.amount.to_f64()).sum::<f64>().max(1e-9);
            let orders = if sold >= 0.97 * brought { sold + (vain.short.to_f64() * share).max(0.2 * sold) } else { sold };
            m.flow += (orders - m.flow) * 0.25;
        }
    }
}

fn ask(who: Key, amount: Amount, least: Price) -> Ask {
    // Purses and stores have no number here: nothing is entered in any books.
    let n = (who.0 >> 32) as u32;
    Ask { who: Party::Hand, purse: PurseId(n), store: Some(StoreId(n)), amount, least, each: None, what: None }
}
fn bid(who: Key, steps: [(Price, Amount); 4], spend: f64) -> Bid {
    let n = (who.0 >> 32) as u32;
    Bid { who: Party::Hand, purse: PurseId(n), store: Some(StoreId(n)), steps, spend: Coin::from_f64(spend), days: 0, pledge: None }
}

/// Carries out the trades. Asks and bids are known by their places in the lists: those of
/// the town come first, and then the carriers in the order given.
fn settle(town: &mut Town, carriers: &mut [Carrier], met: &Meeting, vain: &market::Told, [asks, bids]: [usize; 2], sellers: &[usize], takers: &[usize]) {
    let price = met.price.map(Price::to_f64);
    let mut came = Amount::NONE;
    for trade in &met.trades {
        if trade.ask < asks {
            town.makers[trade.ask].shelf -= trade.amount;
        } else {
            carriers[sellers[trade.ask - asks]].there -= trade.amount;
            came += trade.amount;
        }
        if trade.bid >= bids {
            let c = &mut carriers[takers[trade.bid - bids]];
            c.on_the_way += trade.amount;
            c.paid = trade.price.to_f64();
        }
    }
    // Scarcity: everything on offer was sold, and the price stands above every ask.
    let scarce = met.left.is_none() && vain.short.is_some();
    town.weeks.push(Week { price, sold: met.sold.to_f64(), unmet: vain.unmet.to_f64(), short: vain.short.to_f64(), scarce, came: came.to_f64() });
    town.prices.push(met.price);
    if let Some(p) = price { town.slow = Some(town.slow.map_or(p, |s| s + (p - s) / (3 * YEAR) as f64)); }
}

/// The five things to measure first.
fn study(trial: &Trial, t: usize, town: &Town) {
    // The first year is spent finding out who is who.
    let weeks = &town.weeks[YEAR.min(town.weeks.len() / 4)..];
    let prices: Vec<f64> = weeks.iter().filter_map(|w| w.price).collect();
    println!("\n{}, where making costs about {:.2}", NAMES[t], COSTS[t]);
    if prices.len() < 3 {
        println!("  hardly anything was ever sold");
        return;
    }
    let share = |many: usize| 100.0 * many as f64 / weeks.len() as f64;
    let mean = prices.iter().sum::<f64>() / prices.len() as f64;
    println!("  price: {mean:.3} on the mean, {:.3} to {:.3}", least(&prices), -least(&prices.iter().map(|p| -p).collect::<Vec<_>>()));
    println!("  weeks in which it was a scarcity and not a cost: {:.0}%", share(weeks.iter().filter(|w| w.scarce).count()));
    println!("  weeks without a price: {:.0}%", share(weeks.iter().filter(|w| w.price.is_none()).count()));

    let mut moves: Vec<f64> = prices.windows(2).map(|w| (w[1] / w[0] - 1.0).abs() * 100.0).collect();
    moves.sort_by(f64::total_cmp);
    println!("  from one week to the next: {:.1}% on the middle, {:.1}% in the worst week of twenty", at(&moves, 0.5), at(&moves, 0.95));
    let (sold, unmet, came) = weeks.iter().fold((0.0, 0.0, 0.0), |s, w| (s.0 + w.sold, s.1 + w.unmet, s.2 + w.came));
    println!("  sold {:.1} a week, {:.0}% of it brought from elsewhere; {:.1}% wanted at the price and not to be had", sold / weeks.len() as f64, 100.0 * came / f64::max(sold, 1e-9), 100.0 * unmet / f64::max(sold + unmet, 1e-9));
    match swing(&prices) {
        Some((weeks, how)) if how > 0.3 => println!("  it swings: up and down in about {weeks} weeks (likeness {how:.2}). Nothing in the world does that here, so it is the market's own"),
        _ => println!("  no swing of its own"),
    }
    if trial.shock != Shock::None && trial.at > 0 && trial.at < town.weeks.len() {
        let before = mean_of(&town.weeks[trial.at.saturating_sub(YEAR / 2)..trial.at]);
        let after = &town.weeks[trial.at..];
        let highest = after.iter().filter_map(|w| w.price).fold(0.0, f64::max);
        let end = mean_of(&after[after.len().saturating_sub(YEAR / 2)..]);
        if let (Some(before), Some(end)) = (before, end) {
            // Back to rest: for good within a twentieth of where it ends.
            let rest = after.iter().rposition(|w| w.price.is_some_and(|p| (p / end - 1.0).abs() > 0.05)).map_or(0, |w| w + 1);
            println!("  the shock: from {before:.3} to {highest:.3} at the most, {end:.3} at the end; at rest after {rest} weeks");
        }
    }
}

fn least(of: &[f64]) -> f64 { of.iter().copied().fold(f64::INFINITY, f64::min) }
fn at(sorted: &[f64], share: f64) -> f64 { sorted.get(((sorted.len() - 1) as f64 * share).round() as usize).copied().unwrap_or(0.0) }
fn mean_of(weeks: &[Week]) -> Option<f64> {
    let all: Vec<f64> = weeks.iter().filter_map(|w| w.price).collect();
    (!all.is_empty()).then(|| all.iter().sum::<f64>() / all.len() as f64)
}

/// How like itself the line is some weeks later, and at which distance it is most so, once
/// it has first been unlike itself: the length of a swing.
fn swing(prices: &[f64]) -> Option<(usize, f64)> {
    let n = prices.len();
    let mean = prices.iter().sum::<f64>() / n as f64;
    let all: f64 = prices.iter().map(|p| (p - mean) * (p - mean)).sum();
    if n < 40 || all <= 0.0 { return None; }
    let like = |lag: usize| prices[lag..].iter().zip(prices).map(|(a, b)| (a - mean) * (b - mean)).sum::<f64>() / all;
    let unlike = (1..n / 3).find(|lag| like(*lag) < 0.0)?;
    (unlike..n / 3).map(|lag| (lag, like(lag))).max_by(|a, b| a.1.total_cmp(&b.1))
}
