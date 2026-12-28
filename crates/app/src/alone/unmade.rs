//! What is wanted and not made, beside the hands that have nothing to do: a line for each month, and the
//! same four things to hold two runs against each other by.
//!
//! What is asked for in vain is counted at what it costs to make, and only as far as whoever asked would
//! have paid that. The same wish counts again on every market day on which it is not met, as it does for
//! everybody who reads the board.

use super::Command;
use super::benches::{open_benches, seats};
use super::edits::Edits;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::{LIVINGS, WorksState};
use facts::{Catalogue, Ware};
use std::collections::BTreeMap;
use world::World;

pub(crate) const UNMADE: Command = Command {
    name: "unmade",
    short: "what is asked for in vain by those who have the coin, beside hands without work, works and what is made",
    help: concat!(
        "
iso-run unmade: lives a region and prints a line for each month (or each year): people, hands and those
of them without work, works that stand and works that run, what was made in thirty days by worth at the
first day's prices (off the land, and in shops, mills and at benches), what was bought, and what was asked
for in vain by people who would have paid what it costs to make, at that cost, as a part of what was bought. After
that the same without silver, which the mint takes at any time at one price; what hands and mills made without it, and all
that was sold, both at the first day's prices; the coin in all purses; and by the year what homes ate, wore,
burnt and were served, at the first day's prices, whoever made it.

  iso-run unmade --quick --number 5 --cut 120,160 --before 0 --to 1753
  iso-run unmade --quick --number 7 --cut 120,160 --before 0 --to 1752 --every 365 --goods 20 --hands

  --to YEAR           lives until the end of the year before it (default 1753)
  --every N           a line for every so many days (default 30); every year has one besides
  --goods N           at the end of every year: the N goods of which most is lacking, by worth
  --hands             at the end of every year: who is without work, by how he lives and by trade
  --towns             at the end of every year: the same by town
  --benches N         at the end of every year: what becomes of the hours that people mean to give to their benches, by
                      the N things made with most of them; and the N kinds of work for hands that are asked for most, with who could do them
  --at LIST           with every line: how it stands in each town with these goods as work for hands, and with
                      every group whose trade it is or who sits at it, at all of its benches
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
",
        setup_help!()
    ),
    run,
};

/// A region on one evening.
#[derive(Clone, Default)]
struct Row {
    day: Day,
    people: f64,
    hands: f64,
    idle: f64,
    stand: u32,
    run: u32,
    /// Pounds in thirty days at the first day's prices: off the land, and by hands and mills.
    land: f64,
    made: f64,
    /// Pounds in thirty days, at the prices paid.
    bought: f64,
    vain: f64,
    /// All that is lacking at its cost, whether or not they would pay that.
    lacks: f64,
    /// What of `vain` is not silver, for which the mint asks alone and which outweighs all else in some months.
    but_silver: f64,
    /// Of `made` what is no silver either: whoever smelts it is paid by the mint in new coin, and nobody wears or eats it.
    goods: f64,
    /// All that was sold in thirty days at the first day's prices, silver left out: how much changes hands, whatever it costs by now.
    sold: f64,
    /// Coin in all purses.
    coin: f64,
    /// What homes ate, wore, burnt and were served in the whole year at the first day's prices, whoever made it, themselves too.
    homes: f64,
}

/// What each good cost on the first morning, in the mean of the towns that sold it.
pub(crate) fn first_prices(world: &World, facts: &Catalogue) -> Vec<f64> {
    let board = world.board();
    facts.goods.ids().map(|g| {
        let ware = facts.ware(Ware::Good(g));
        let (mut coin, mut sold, mut costs) = (0.0, 0.0, Vec::new());
        for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            let l = &board.wares[(town, ware)];
            if let Some(p) = l.price.or(l.slow) { (coin, sold) = (coin + p.to_f64() * (l.sold.to_f64() + 1e-9), sold + l.sold.to_f64() + 1e-9); }
            if town.index() < board.costs.rows() && let Some(c) = board.costs[(town, g)].cost { costs.push(c.to_f64()); }
        }
        costs.sort_by(f64::total_cmp);
        if sold > 0.0 { coin / sold } else { costs.get(costs.len() / 2).copied().unwrap_or(0.0) }
    }).collect()
}

/// Of one good in one town: pounds that were bought, and what was lacking at its cost, of those who would have
/// paid as much and of all.
fn vain(world: &World, town: TownId, good: GoodId, first: &[f64]) -> (f64, f64, f64) {
    let (board, facts) = (world.board(), world.facts());
    let l = &board.wares[(town, facts.ware(Ware::Good(good)))];
    let bought = l.sold.to_f64() * l.going.or(l.price).or(l.slow).map_or(0.0, Price::to_f64);
    let lacks = l.lacking().to_f64();
    if lacks <= 0.0 { return (bought, 0.0, 0.0); }
    let cost = board.costs[(town, good)].cost.map_or(first[good.index()], Price::to_f64);
    let part = match judging::would_pay(l.keenest(), l.was(Some(cost))) {
        _ if cost <= 0.0 => 0.0,
        // Somebody sells it here for less than it costs, and it is gone: whoever goes without would give at least the last price.
        Some((pays, part)) if pays >= cost => part,
        // A tenth of them would give so much, or more.
        _ if l.turned_away.is_some_and(|p| p.to_f64() >= cost) => market::IN_EARNEST,
        _ => 0.0,
    };
    (bought, lacks * cost * part, lacks * cost)
}

impl Row {
    fn of(world: &World, first: &[f64]) -> Row {
        let (board, facts) = (world.board(), world.facts());
        let mut r = Row { day: world.today(), ..Row::default() };
        for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
            r.people += (g.women + g.men + g.children) as f64;
            r.hands += (g.at_work + g.looking) as f64;
            r.idle += g.looking as f64;
        }
        for (_, w) in board.works.iter() {
            if !matches!(w.state, WorksState::Rising | WorksState::Derelict | WorksState::Gone) { r.stand += w.how_many.max(1); }
            if w.state == WorksState::Running || w.state == WorksState::Slack { r.run += w.how_many.max(1); }
        }
        for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            for good in facts.goods.ids() {
                let l = &board.wares[(town, facts.ware(Ware::Good(good)))];
                let made = l.made.to_f64() * first[good.index()];
                if l.raw { r.land += made } else { r.made += made }
                let (bought, vain, lacks) = vain(world, town, good, first);
                (r.bought, r.vain, r.lacks) = (r.bought + bought, r.vain + vain, r.lacks + lacks);
                if facts.goods[good].name != "silver" { r.but_silver += vain; r.sold += l.sold.to_f64() * first[good.index()]; if !l.raw { r.goods += made; } }
            }
        }
        r.coin = world.books().purses().map(|(_, p)| p.coin.to_f64()).sum();
        r
    }
    /// What homes used since this was last asked.
    fn homes_used(world: &mut World, first: &[f64]) -> f64 {
        let mut sum = 0.0;
        let served: Vec<bool> = world.facts().goods.iter().map(|(_, g)| g.spoils_a_day > 0.5).collect();
        for ((who, why, good), n) in world.sums() {
            let g = good.index();
            // An hour of a nurse is gone when it is made, and whoever paid for it had it.
            if served[g] { if n > 0.0 { sum += n * first[g]; } }
            else if n < 0.0 && who == "people" && why != "spoiled" && !why.to_lowercase().starts_with("made") { sum -= n * first[g]; }
        }
        sum
    }
    fn print(&self) {
        println!(
            "{:<11}{:>8.0}{:>8.0}{:>8.0}{:>7.1}{:>7}{:>6}{:>10.0}{:>10.0}{:>10.0}{:>10.0}{:>7.1}{:>8.1}{:>10.0}{:>7.1}{:>10.0}{:>10.0}{:>10.0}{:>10.0}",
            written(self.day), self.people, self.hands, self.idle, 100.0 * self.idle / self.hands.max(1.0), self.stand, self.run, self.land, self.made, self.bought, self.vain,
            100.0 * self.vain / self.bought.max(1e-9), 100.0 * self.lacks / self.bought.max(1e-9), self.but_silver, 100.0 * self.but_silver / self.bought.max(1e-9), self.goods, self.sold, self.coin, self.homes
        );
    }
}

fn head() {
    println!("{:<11}{:>8}{:>8}{:>8}{:>7}{:>7}{:>6}{:>10}{:>10}{:>10}{:>10}{:>7}{:>8}{:>10}{:>7}{:>10}{:>10}{:>10}{:>10}", "", "people", "hands", "no work", "%", "works", "run", "off land", "made", "bought", "in vain", "%", "lacks %", "no silver", "%", "goods", "sold", "coin", "homes use");
}

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1753)?;
    let every: i32 = args.number("every", 30)?.max(1);
    let goods: usize = args.number("goods", 0)?;
    let (hands, towns) = (args.flag("hands"), args.flag("towns"));
    let benches: usize = args.number("benches", 0)?;
    let at: Vec<GoodId> = args.text("at")?.map_or(Ok(Vec::new()), |t| t.split(',').map(|n| setup.facts.good(n.trim()).ok_or_else(|| format!("there is no good {n}"))).collect::<Result<_, String>>())?;
    let edits = Edits::from(args)?;
    args.done()?;
    let mut world = begin(&setup)?;
    let first = super::worth::prices_of(&world, &setup)?;
    super::streams::begin(&mut world);
    let mut years: Vec<Row> = Vec::new();
    let mut year = Row::default();
    head();
    Row::of(&world, &first).print();
    let last = Day::of(to, Month(1), 1);
    let mut n = 0;
    while world.today() + 1 < last {
        let due = edits.on(world.today() + 1, &world);
        world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        n += 1;
        let ends = world.today().is_year_end();
        if n % 30 == 0 || ends {
            // Every month of the year goes into its sum, the days over at its end as the part of a month that they are.
            let r = Row::of(&world, &first);
            let part = if n % 30 == 0 { 1.0 } else { (n % 30) as f64 / 30.0 };
            for (sum, x) in [(&mut year.land, r.land), (&mut year.made, r.made), (&mut year.bought, r.bought), (&mut year.vain, r.vain), (&mut year.lacks, r.lacks), (&mut year.but_silver, r.but_silver), (&mut year.goods, r.goods), (&mut year.sold, r.sold)] { *sum += x * part; }
            if ends {
                year = Row { day: r.day, people: r.people, hands: r.hands, idle: r.idle, stand: r.stand, run: r.run, coin: r.coin, homes: Row::homes_used(&mut world, &first), ..std::mem::take(&mut year) };
                years.push(std::mem::take(&mut year));
                r.print();
                n = 0;
                if goods > 0 { by_good(&world, &first, goods); }
                if hands { by_hands(&world); for_hire(&world); }
                if towns { by_town(&world, &first); }
                if benches > 0 { came_to_nothing(&mut world, &first, benches); by_bench(&world, benches); open(&world, benches); }
                continue;
            }
        }
        if n % every == 0 {
            Row::of(&world, &first).print();
            if !at.is_empty() { benches_of(&world, &at); }
        }
    }
    println!("\nBy the year: what was made, bought and asked for in vain in all of it, and how things stood at its end");
    head();
    for y in &years { y.print(); }
    Ok(())
}

fn by_good(world: &World, first: &[f64], most: usize) {
    let (board, facts) = (world.board(), world.facts());
    let mut rows: BTreeMap<GoodId, [f64; 7]> = BTreeMap::new();
    for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
        for good in facts.goods.ids() {
            let l = &board.wares[(town, facts.ware(Ware::Good(good)))];
            let (bought, vain, _) = vain(world, town, good, first);
            let row = rows.entry(good).or_default();
            let lacks = l.lacking().to_f64();
            for (sum, x) in row.iter_mut().zip([vain, bought, l.sold.to_f64(), lacks, l.made.to_f64(), lacks * l.turned_away.map_or(0.0, Price::to_f64), lacks * board.costs[(town, good)].cost.map_or(first[good.index()], Price::to_f64)]) { *sum += x; }
        }
    }
    let mut rows: Vec<_> = rows.into_iter().filter(|r| r.1[0] > 0.0).collect();
    rows.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]));
    println!("  asked for in vain in thirty days (pounds at cost), bought (pounds), measures sold, lacking, made; what those without would give, times the cost");
    for (good, r) in rows.into_iter().take(most) {
        println!("    {:<24}{:>9.0}{:>9.0}{:>12.2}{:>12.2}{:>12.2}{:>8.1}", facts.goods[good].name, r[0], r[1], r[2], r[3], r[4], r[5] / r[6].max(1e-9));
    }
}

/// Of each kind of people: grown people, hands, those without work, hours a hand that are left over in a day and what a head has.
fn by_hands(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let mut rows: BTreeMap<(usize, Option<TradeId>), [f64; 9]> = BTreeMap::new();
    for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let thinks: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let of = |name: &str| thinks.get(name).copied().unwrap_or(0.0);
        let seats: f64 = thinks.iter().filter(|x| x.0.starts_with("bench.seats.")).map(|x| x.1).sum();
        let row = rows.entry((g.lives_on as usize, g.trade)).or_default();
        for (sum, x) in row.iter_mut().zip([
            (g.women + g.men) as f64, (g.at_work + g.looking) as f64, g.looking as f64, of("own.idle"), of("hours.own") + of("hours.other"), of("own.hours"),
            of("bench.hours") / books::WORKING_DAYS as f64, seats / books::WORKING_DAYS as f64, g.income.iter().map(|x| *x as f64).sum::<f64>() * (g.women + g.men + g.children) as f64,
        ]) { *sum += x; }
    }
    let mut rows: Vec<_> = rows.into_iter().collect();
    rows.sort_by(|a, b| b.1[2].total_cmp(&a.1[2]));
    println!("  who lives how: grown, hands, without work, %; hours a day and hand: idle, hired, own ground, at the bench, meant for it");
    for ((lives, trade), r) in rows.into_iter().filter(|r| r.1[2] >= 20.0) {
        let h = r[1].max(1.0);
        println!("    {:<9}{:<18}{:>8.0}{:>8.0}{:>8.0}{:>6.1} {:>7.2}{:>7.2}{:>7.2}{:>7.2}{:>7.2}", format!("{:?}", LIVINGS[lives]).to_lowercase(), trade.map_or("-", |t| facts.trades[t].name.as_str()), r[0], r[1], r[2], 100.0 * r[2] / h, r[3] / h, r[4] / h, r[5] / h, r[6] / h, r[7] / h);
    }
}

/// The markets for hands, all towns together: hours a day in thirty days of markets.
fn for_hire(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    println!("  for hire, hours a day offered in a month of markets, taken, and wanted in vain; pounds for a thousand hours paid, the cheapest not taken, and what those would have given who found nobody");
    for (t, trade) in facts.trades.iter() {
        let mut r = [0.0; 9];
        for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            let l = &board.wares[(town, facts.ware(Ware::Hours(t)))];
            let (o, s, v) = (l.offered.to_f64(), l.sold.to_f64(), l.lacking().to_f64());
            for (sum, x) in r.iter_mut().zip([o, s, v]) { *sum += x; }
            for (n, p, w) in [(3, l.price.or(l.slow), o), (5, l.next, o), (7, l.turned_away.filter(|_| v > 0.0), v)] { if let Some(p) = p { (r[n], r[n + 1]) = (r[n] + p.to_f64() * w, r[n + 1] + w); } }
        }
        if r[0] + r[2] < 100.0 { continue; }
        let of = |n: usize| if r[n + 1] > 0.0 { format!("{:.2}", 1e3 * r[n] / r[n + 1]) } else { "-".to_string() };
        println!("    {:<16}{:>9.0}{:>9.0}{:>9.0}{:>9}{:>9}{:>12}", trade.name, r[0], r[1], r[2], of(3), of(5), of(7));
    }
}

fn by_town(world: &World, first: &[f64]) {
    let (board, facts) = (world.board(), world.facts());
    println!("  towns: people, hands, without work, %, works that stand, bought and in vain in thirty days");
    for (town, line) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
        let (mut hands, mut idle) = (0.0, 0.0);
        for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none() && g.town == town) { (hands, idle) = (hands + (g.at_work + g.looking) as f64, idle + g.looking as f64); }
        let stand: u32 = board.works.iter().filter(|(_, w)| w.town == town && !matches!(w.state, WorksState::Rising | WorksState::Derelict | WorksState::Gone)).map(|(_, w)| w.how_many.max(1)).sum();
        let (mut bought, mut lost) = (0.0, 0.0);
        for good in facts.goods.ids() { let v = vain(world, town, good, first); (bought, lost) = (bought + v.0, lost + v.1); }
        println!("    {:<18}{:>8}{:>8.0}{:>8.0}{:>6.1}{:>6}{:>10.0}{:>10.0}", line.name, line.everybody(), hands, idle, 100.0 * idle / f64::max(hands, 1.0), stand, bought, lost);
    }
}

/// What was set out to be made of stuff that lay there, in pounds at the first prices, and what of it came to nothing since the store was emptied before it
/// was somebody's turn; at the benches and by everybody else.
fn came_to_nothing(world: &mut World, first: &[f64], most: usize) {
    let mut by: BTreeMap<&str, Vec<(GoodId, [f64; 2])>> = BTreeMap::new();
    for ((who, good), n) in world.fell_short() { by.entry(who).or_default().push((good, n.map(|x| x * first[good.index()]))); }
    for (who, mut rows) in by {
        rows.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]));
        let all = rows.iter().fold([0.0; 2], |s, r| [s[0] + r.1[0], s[1] + r.1[1]]);
        println!("  {who} set out to make things for {:.0} pounds in the year, and {:.0} of it came to nothing ({:.1} in 100): {}", all[0], all[1], 100.0 * all[1] / all[0].max(1.0),
            rows.iter().filter(|r| r.1[1] >= 0.5).take(most).map(|(g, r)| format!("{} {:.0} of {:.0}", world.facts().goods[*g].name, r[1], r[0])).collect::<Vec<_>>().join(", "));
    }
}

/// Hours a week that are meant for the benches, by what is made there, and why not all of them are worked.
fn by_bench(world: &World, most: usize) {
    let facts = world.facts();
    // Meant, worked, dearer than rest, no buyers, no stuff, pounds that the worked ones brought, pounds that all would at today's prices, rest.
    let mut goods: BTreeMap<Option<GoodId>, [f64; 8]> = BTreeMap::new();
    let mut lacks: BTreeMap<GoodId, f64> = BTreeMap::new();
    let mut all = [0.0; 8];
    let mut whys: BTreeMap<super::benches::Lacks, f64> = BTreeMap::new();
    // Of all groups with a bench: how many benches, and how many of those where less than a tenth of the hours is worked.
    let mut groups: BTreeMap<GroupId, (u32, u32)> = BTreeMap::new();
    let seats = seats(world);
    for s in &seats {
        if s.lacks.is_some() { *whys.entry(s.why).or_default() += s.stuff; }
        if s.makes.is_some() && s.meant > 1.0 { let g = groups.entry(s.group).or_default(); (g.0, g.1) = (g.0 + 1, g.1 + (s.worked < 0.1 * s.meant) as u32); }
        let row = [s.meant, s.worked, s.rests, s.buyers, s.stuff, s.brought * s.worked, s.pays * s.meant, s.rest * s.meant];
        for (sum, x) in goods.entry(s.makes).or_default().iter_mut().zip(row) { *sum += x; }
        for (sum, x) in all.iter_mut().zip(row) { *sum += x; }
        if let Some(l) = s.lacks { *lacks.entry(l).or_default() += s.stuff; }
    }
    println!("  hours a week meant for benches: of them worked, not worth the evening, no buyers, no stuff; pounds for a thousand hours: brought, would bring, rest");
    let line = |name: &str, r: &[f64; 8]| println!("    {name:<24}{:>10.0}{:>10.0}{:>10.0}{:>10.0}{:>10.0}{:>9.2}{:>9.2}{:>9.2}", r[0], r[1], r[2], r[3], r[4], 1e3 * r[5] / r[1].max(1.0), 1e3 * r[6] / r[0].max(1.0), 1e3 * r[7] / r[0].max(1.0));
    line("all", &all);
    let mut rows: Vec<_> = goods.into_iter().collect();
    rows.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]));
    for (good, r) in rows.iter().take(most) { line(good.map_or("(no bench)", |g| facts.goods[g].name.as_str()), r); }
    let vain: Vec<(GoodId, f64)> = {
        let mut sums: BTreeMap<GoodId, f64> = BTreeMap::new();
        for s in &seats {
            let Some(g) = s.makes else { continue };
            let l = &world.board().wares[(s.town, facts.ware(Ware::Good(g)))];
            if l.lacking() > l.sold && s.buyers > 0.0 { *sums.entry(g).or_default() += s.buyers; }
        }
        let mut v: Vec<_> = sums.into_iter().collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    };
    println!("    of those without buyers, at things of which most who ask for them get none: {:.0}: {}", vain.iter().map(|v| v.1).sum::<f64>(), vain.iter().take(10).map(|(g, h)| format!("{} {h:.0}", facts.goods[*g].name)).collect::<Vec<_>>().join(", "));
    println!("    stuff is not there since: {}", whys.iter().map(|(w, h)| format!("{w:?} {h:.0}")).collect::<Vec<_>>().join(", "));
    let n = groups.len().max(1) as f64;
    println!("    benches of a group {:.1}, of them all but dead {:.1}", groups.values().map(|g| g.0 as f64).sum::<f64>() / n, groups.values().map(|g| g.1 as f64).sum::<f64>() / n);
    let mut lacks: Vec<_> = lacks.into_iter().collect();
    lacks.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("    held up for want of: {}", lacks.iter().take(12).map(|(g, h)| format!("{} {h:.0}", facts.goods[*g].name)).collect::<Vec<_>>().join(", "));
}

/// What hands could make that is asked for in vain, in all towns together, beside those who could do it.
fn open(world: &World, most: usize) {
    let facts = world.facts();
    let mut rows: BTreeMap<RecipeId, [f64; 8]> = BTreeMap::new();
    for o in open_benches(world).into_iter().filter(|o| o.in_vain > 0.0) {
        for (sum, x) in rows.entry(o.recipe).or_default().iter_mut().zip([o.in_vain, o.wanted, o.offered, o.an_hour * o.in_vain, o.masters_idle * books::WORKING_DAYS as f64, o.would * books::WORKING_DAYS as f64, o.idle * books::WORKING_DAYS as f64, o.slow * o.idle * books::WORKING_DAYS as f64]) { *sum += x; }
    }
    let mut rows: Vec<_> = rows.into_iter().collect();
    rows.sort_by(|a, b| b.1[3].total_cmp(&a.1[3]));
    println!("  work for hands that is asked for in vain, hours a week: in vain, wanted, offered; pounds for a thousand practised hours; hours a week that are idle there of masters, of those it would pay better, of all; hours of theirs for one of practised hands");
    for (r, x) in rows.into_iter().take(most) {
        println!("    {:<34}{:>10.0}{:>10.0}{:>10.0}{:>9.2}{:>10.0}{:>10.0}{:>10.0}{:>7.1}", facts.recipes[r].name, x[0], x[1], x[2], 1e3 * x[3] / x[0].max(1e-9), x[4], x[5], x[6], x[7] / x[6].max(1e-9));
    }
}

/// How it stands in every town with some goods as work for hands: the work itself, and everybody whose trade it is or
/// who sits at it.
fn benches_of(world: &World, goods: &[GoodId]) {
    let (board, facts) = (world.board(), world.facts());
    let (seats, open) = (seats(world), open_benches(world));
    for good in goods {
        for (town, line) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            let l = &board.wares[(town, facts.ware(Ware::Good(*good)))];
            if l.lacking().is_none() && l.sold.is_none() { continue; }
            let p = |x: Option<Price>| x.map_or("-".to_string(), |p| format!("{:.4}", p.to_f64()));
            println!("  {} in {}: price {}, sold {:.3}, lacking {:.3}, made {:.3}, turned away {}, costs {}", facts.goods[*good].name, line.name, p(l.price), l.sold.to_f64(), l.lacking().to_f64(), l.made.to_f64(), p(l.turned_away), p(board.costs[(town, *good)].cost));
            let mut trades: Vec<TradeId> = Vec::new();
            for o in open.iter().filter(|o| o.town == town && o.good == *good) {
                println!("    {}: {:.2} for a thousand hours, wanted {:.0} h a week, offered {:.0}, in vain {:.0}; idle masters {:.0}, all {:.0}", facts.recipes[o.recipe].name, 1e3 * o.an_hour, o.wanted, o.offered, o.in_vain, o.masters_idle * 6.0, o.idle * 6.0);
                if let Some(h) = facts.recipes[o.recipe].hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours)) { trades.push(h.trade); }
            }
            for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none() && g.town == town) {
                let theirs: Vec<&super::benches::Seat> = seats.iter().filter(|s| s.group == id).collect();
                if !(g.trade.is_some_and(|t| trades.contains(&t)) || theirs.iter().any(|s| s.makes == Some(*good))) { continue; }
                print!("      G{} {} born {}, {} hands, {} idle, coin {:.1}:", id.0, g.trade.map_or("-", |t| facts.trades[t].name.as_str()), g.born, g.at_work + g.looking, g.looking, g.coin.to_f64());
                for s in theirs {
                    print!(" {} {:.0}h[{:.0} worked, rest {:.0}, unsold {:.0}, stuff {:.0} {}; brings {:.1}, would {:.1}]", s.makes.map_or("nothing", |g| facts.goods[g].name.as_str()), s.meant, s.worked, s.rests, s.buyers, s.stuff, s.lacks.map_or("", |g| facts.goods[g].name.as_str()), 1e3 * s.brought, 1e3 * s.pays);
                }
                println!();
            }
        }
    }
}
