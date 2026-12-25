//! What is asked for in vain, good by good and town by town, by whoever would pay what it costs to make:
//! for how many weeks on end, who asks, how much more of it is made meanwhile, and at which step each way of making it stops.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use facts::{Catalogue, Ware};
use std::collections::BTreeMap;
use world::{World, unmade, unmet};

pub(crate) const WANTED: Command = Command {
    name: "wanted",
    short: "lists what is asked for in vain, town by town, and what stops each way of making it",
    help: concat!(
        "
iso-run wanted: lives a region and adds up, for each good in each town, what people asked for in vain
who had the coin and would have given what it costs to make. At the end of every year it prints the largest
of them by pounds, with who asks and for how many weeks on end, and at the end the same for all the years
with the months one by one, what stops every way of making them, what founders thought of them, and whether
more was made of the goods whose price rose most.

  iso-run wanted --quick --number 5 --cut 120,160 --before 0 --to 1753

  --to YEAR           lives until the end of the year before it (default 1753)
  --top N             so many of the largest (default 20)
  --why               what stops each way, at the end of every year and not only at the end
  --good LIST         says at the end of every year how it stands with these goods in every town
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
",
        setup_help!()
    ),
    run,
};

#[derive(Clone, Default)]
struct Row {
    /// Pounds at cost by month, and of that what was asked for for the first time.
    months: Vec<f64>,
    new: f64,
    by: [f64; 6],
    had: f64,
    /// Pounds asked for in vain at any price, at cost.
    any: f64,
    /// Pounds of what was asked for in vain in a week for which the coin was there, when all that somebody asked for in vain that week
    /// is held against what lies in his purses: summed over the weeks.
    paid_for: f64,
    weeks: u32,
    run: u32,
    longest: u32,
    /// Weeks in which somebody would have given something, and how many times the cost that was.
    times: (f64, f64),
    /// The mean cost, weighed by the weeks.
    cost: (f64, f64),
}
impl Row { fn all(&self) -> f64 { self.months.iter().sum() } }

/// Measures made and the price of each month of one good in all towns together: for what a rising price draws.
#[derive(Clone, Default)]
struct Story { made: Vec<f64>, price: Vec<f64> }

struct Books { rows: BTreeMap<(TownId, GoodId), Row>, stories: Vec<Story>, towns: BTreeMap<(TownId, GoodId), Story>, thoughts: Vec<unmade::Thought>, month: usize, weeks: Vec<(f64, f64)>, last: Vec<f64> }

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1753)?;
    let top: usize = args.number("top", 20)?;
    let why = args.flag("why");
    let goods: Vec<GoodId> = args.text("good")?.map_or(Ok(Vec::new()), |t| {
        t.split(',').map(|n| match setup.facts.wares[super::names::ware(&setup.facts, n.trim())?] { Ware::Good(g) => Ok(g), _ => Err(format!("{n} is no good that is carried")) }).collect::<Result<_, String>>()
    })?;
    let edits = Edits::from(args)?;
    args.done()?;
    unmet::listen();
    unmade::listen();
    let mut world = begin(&setup)?;
    unmet::sums();
    let facts = setup.facts.clone();
    let last = Day::of(to, Month(0), 1);
    let mut b = Books { rows: BTreeMap::new(), stories: vec![Story::default(); facts.goods.len()], towns: BTreeMap::new(), thoughts: Vec::new(), month: 0, weeks: Vec::new(), last: Vec::new() };
    let first_month = world.today() + 1;
    println!("Pounds at cost in each month: had; asked for in vain by whoever would pay the cost; of that asked for for the first time; asked for in vain at any price.
And in one week of it: asked for in vain, and what of that others than dealers had the coin for if they had been served everywhere at once");
    println!("{:<11}{:>9}{:>9}{:>9}{:>10}{:>9}{:>9}   in vain, by who asks", "", "had", "in vain", "new", "any", "a week", "coin for");
    while world.today() + 1 < last {
        let due = edits.on(world.today() + 1, &world);
        world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        let today = world.today();
        let date = today.date();
        b.month = ((date.year - first_month.date().year) * 12 + date.month.0 as i32 - first_month.date().month.0 as i32) as usize;
        if today.of_week() == 6 { week(&world, &facts, &mut b); }
        if (today + 1).date().month != date.month { month(&world, &facts, &mut b); }
        if today.is_year_end() {
            b.thoughts.extend(unmade::thoughts());
            println!("\n{}", written(today));
            of_the_year(&b, &facts);
            list(&world, &b, top, b.month + 1 - 12..b.month + 1, false);
            if why || today + 1 >= last { stops(&world, &b, top, b.month + 1 - 12..b.month + 1); }
            for g in &goods { everywhere(&world, *g); }
        }
    }
    println!("\nALL THE YEARS");
    list(&world, &b, top, 0..b.month + 1, true);
    grouped(&b, &facts);
    ways_known(&world, &b);
    thought(&b, &facts, top);
    drawn(&b, &world, &facts);
    Ok(())
}

fn cost_of(world: &World, town: TownId, good: GoodId) -> f64 {
    let board = world.board();
    let line = &board.wares[(town, world.facts().ware(Ware::Good(good)))];
    (town.index() < board.costs.rows()).then(|| board.costs[(town, good)].cost).flatten().or(line.slow).map_or(0.0, Price::to_f64)
}

fn week(world: &World, facts: &Catalogue, b: &mut Books) {
    let mut seen: BTreeMap<(TownId, GoodId), f64> = BTreeMap::new();
    let sums = unmet::sums();
    // The same pound is shown at every stall. So much of what each asked for in vain this week could he have paid at once.
    let mut asked: BTreeMap<Party, f64> = BTreeMap::new();
    for ((who, town, ware), u) in &sums { if let Ware::Good(good) = facts.wares[*ware] { *asked.entry(*who).or_default() += u.vain.to_f64() * cost_of(world, *town, good); } }
    let part: BTreeMap<Party, f64> = asked.into_iter().filter(|a| a.1 > 0.0).map(|(who, all)| (who, (world.books().purses_of(who).iter().map(|p| world.books().coin(*p).to_f64()).sum::<f64>() / all).min(1.0))).collect();
    let (mut told, mut could) = (0.0, 0.0);
    for ((who, town, ware), u) in sums {
        let Ware::Good(good) = facts.wares[ware] else { continue };
        let cost = cost_of(world, town, good);
        let row = b.rows.entry((town, good)).or_default();
        if row.months.len() <= b.month { row.months.resize(b.month + 1, 0.0); }
        let vain = u.vain.to_f64() * cost;
        let paid_for = vain * part.get(&who).copied().unwrap_or(0.0);
        row.months[b.month] += vain;
        row.by[unmet::kind(who)] += vain;
        row.new += u.new.to_f64() * cost;
        row.had += u.had.to_f64() * cost;
        row.any += u.any.to_f64() * cost;
        row.paid_for += paid_for;
        (told, could) = (told + vain, could + if matches!(who, Party::Merchant(_)) { 0.0 } else { paid_for });
        let before = seen.insert((town, good), 0.0).unwrap_or(0.0);
        seen.insert((town, good), before + vain);
        if vain > 0.0 { let line = &world.board().wares[(town, ware)]; if let Some(p) = line.turned_away.filter(|_| cost > 0.0) { row.times = (row.times.0 + p.to_f64() / cost, row.times.1 + 1.0); } row.cost = (row.cost.0 + cost, row.cost.1 + 1.0); }
    }
    b.weeks.push((told, could));
    for (key, row) in b.rows.iter_mut() {
        if seen.get(key).is_some_and(|v| *v > 0.0) {
            (row.weeks, row.run) = (row.weeks + 1, row.run + 1);
            row.longest = row.longest.max(row.run);
        } else { row.run = 0; }
    }
}

fn month(world: &World, facts: &Catalogue, b: &mut Books) {
    let board = world.board();
    for good in facts.goods.ids() {
        let ware = facts.ware(Ware::Good(good));
        let (mut made, mut coin, mut sold) = (0.0, 0.0, 0.0);
        for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            let l = &board.wares[(town, ware)];
            made += l.made.to_f64();
            if let Some(p) = l.going { (coin, sold) = (coin + p.to_f64() * l.sold.to_f64(), sold + l.sold.to_f64()); }
            let s = b.towns.entry((town, good)).or_default();
            s.made.resize(b.month, 0.0); s.made.push(l.made.to_f64());
            s.price.resize(b.month, 0.0); s.price.push(l.going.or(l.turned_away.filter(|_| l.lacking().is_some())).map_or(0.0, Price::to_f64));
        }
        let s = &mut b.stories[good.index()];
        s.made.resize(b.month, 0.0); s.made.push(made);
        s.price.resize(b.month, 0.0); s.price.push(if sold > 0.0 { coin / sold } else { 0.0 });
    }
    // This month alone: what each sum has grown by since the last.
    let sum = |f: &dyn Fn(&Row) -> f64| b.rows.values().map(f).sum::<f64>();
    let all: Vec<f64> = [sum(&|r| r.had), sum(&|r| r.all()), sum(&|r| r.new), sum(&|r| r.any)].into_iter().chain((0..6).map(|n| sum(&|r| r.by[n]))).collect();
    let was = std::mem::replace(&mut b.last, all.clone());
    let now: Vec<f64> = all.iter().enumerate().map(|(n, x)| x - was.get(n).copied().unwrap_or(0.0)).collect();
    let weeks = std::mem::take(&mut b.weeks);
    let mean = |f: &dyn Fn(&(f64, f64)) -> f64| weeks.iter().map(f).sum::<f64>() / weeks.len().max(1) as f64;
    print!("{:<11}{:>9.0}{:>9.0}{:>9.0}{:>10.0}{:>9.0}{:>9.0}  ", written(world.today()), now[0], now[1], now[2], now[3], mean(&|w| w.0), mean(&|w| w.1));
    for (n, k) in unmet::KINDS.iter().enumerate() { print!(" {k} {:.0}%", 100.0 * now[4 + n] / now[1].max(1e-9)); }
    println!();
}

fn of_the_year(b: &Books, facts: &Catalogue) {
    // Of all in vain, how much by good
    let mut by: BTreeMap<GoodId, f64> = BTreeMap::new();
    let from = b.month + 1 - 12;
    for ((_, g), r) in &b.rows { *by.entry(*g).or_default() += r.months.iter().skip(from).take(12).sum::<f64>(); }
    let all: f64 = by.values().sum();
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("  in vain in the year {:.0} pounds; by good: {}", all, by.iter().take(24).map(|(g, x)| format!("{} {:.1}%", facts.goods[*g].name, 100.0 * x / all.max(1e-9))).collect::<Vec<_>>().join(", "));
}

fn largest(b: &Books, top: usize, months: std::ops::Range<usize>) -> Vec<((TownId, GoodId), f64)> {
    let mut all: Vec<_> = b.rows.iter().map(|(k, r)| (*k, r.months.iter().skip(months.start).take(months.len()).sum::<f64>())).filter(|x| x.1 > 0.0).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all.truncate(top);
    all
}

fn list(world: &World, b: &Books, top: usize, months: std::ops::Range<usize>, by_month: bool) {
    let (board, facts) = (world.board(), world.facts());
    println!("  {:<22}{:<16}{:>9}{:>8}{:>8}{:>6}{:>6}{:>8}{:>9}{:>9}{:>9}  who asks", "good", "town", "in vain", "new", "had", "weeks", "end", "would", "cost", "price", "made");
    for ((town, good), pounds) in largest(b, top, months) {
        let r = &b.rows[&(town, good)];
        let l = &board.wares[(town, facts.ware(Ware::Good(good)))];
        let who: Vec<String> = unmet::KINDS.iter().zip(r.by).filter(|x| x.1 > 0.05 * r.all()).map(|(k, x)| format!("{k} {:.0}%", 100.0 * x / r.all().max(1e-9))).collect();
        println!(
            "  {:<22}{:<16}{:>9.0}{:>8.0}{:>8.0}{:>6}{:>6}{:>7.1}x{:>9}{:>9}{:>9}  {}",
            facts.goods[good].name, board.towns[town].name, pounds, r.new, r.had, r.weeks, r.longest, r.times.0 / r.times.1.max(1.0), short(r.cost.0 / r.cost.1.max(1.0)), l.going.map_or("-".into(), |p| short(p.to_f64())), short(l.made.to_f64()), who.join(", ")
        );
        if by_month {
            println!("      by month {}", r.months.iter().map(|x| short(*x)).collect::<Vec<_>>().join(" "));
            if let Some(s) = b.towns.get(&(town, good)) {
                println!("      made     {}", s.made.iter().map(|x| short(*x)).collect::<Vec<_>>().join(" "));
                println!("      price    {}", s.price.iter().map(|x| short(*x)).collect::<Vec<_>>().join(" "));
            }
        }
    }
}

/// What stops each way of making the largest.
fn stops(world: &World, b: &Books, top: usize, months: std::ops::Range<usize>) {
    let (board, facts) = (world.board(), world.facts());
    println!("  what stops them:");
    for ((town, good), pounds) in largest(b, top, months) {
        println!("  {} in {} ({pounds:.0} pounds)", facts.goods[good].name, board.towns[town].name);
        ways(world, town, good, "    ");
    }
}

fn ways(world: &World, town: TownId, good: GoodId, pad: &str) {
    let facts = world.facts();
    if let Some((stops, says)) = world.at_home(town, good) { println!("{pad}{:<8}{:<44} {stops}: {says}", "home", ""); }
    for w in world.ways_to(town, good) { println!("{pad}{:<8}{:<44} {}: {}", w.kind, facts.recipes[w.recipe].name, w.stops, w.says); }
    let coming = world.on_the_way(town, good);
    if !coming.is_empty() {
        let state = |p: Option<ProjectId>| p.and_then(|p| world.board().projects.get(p)).map_or("a list is out".to_string(), |p| format!("{:?} {:.0}% done, paid {:.0} of {:.0}", p.state, 100.0 * p.share_done, p.spent.to_f64(), p.bill.to_f64()));
        println!("{pad}{:<8}{}", "rising", coming.iter().map(|c| format!("since {}: {}", written(c.0), state(c.1))).collect::<Vec<_>>().join("; "));
    }
    let gaps: Vec<_> = world.gaps(0.0).into_iter().filter(|g| g.good == good && g.to == town).collect();
    if gaps.is_empty() { println!("{pad}{:<8}nowhere near is it cheaper by the way", "fetch"); }
    for g in gaps {
        let says: Vec<String> = g.says.iter().filter(|s| !matches!(s.2, world::Says::OtherTrade | world::Says::LooksElsewhere)).map(|s| format!("{:?}", s.2)).collect();
        println!("{pad}{:<8}from {} at {:.4} for {:.4} there, {:.4} left ({:?}), {:.2} offered a week: {}", "fetch", world.board().towns[g.from].name, g.here, g.there, g.left, g.kind, g.had, if says.is_empty() { "nobody deals in it".into() } else { says.join(", ") });
    }
}

fn everywhere(world: &World, good: GoodId) {
    let (board, facts) = (world.board(), world.facts());
    for (town, t) in board.towns_alive() {
        let l = &board.wares[(town, facts.ware(Ware::Good(good)))];
        println!("  {} in {}: sold {} lacking {} offered {} made {} at {}; costs {}", facts.goods[good].name, t.name, short(l.sold.to_f64()), short(l.lacking().to_f64()), short(l.offered.to_f64()), short(l.made.to_f64()), l.price.map_or("-".into(), |p| short(p.to_f64())), short(cost_of(world, town, good)));
        ways(world, town, good, "    ");
    }
}

/// By whom, and by what kind of good.
fn grouped(b: &Books, facts: &Catalogue) {
    let all: f64 = b.rows.values().map(Row::all).sum();
    let new: f64 = b.rows.values().map(|r| r.new).sum();
    let had: f64 = b.rows.values().map(|r| r.had).sum();
    println!("\n  All in vain {all:.0} pounds at cost beside {had:.0} that were had; of it {new:.0} asked for for the first time");
    let mut by: BTreeMap<GoodId, [f64; 4]> = BTreeMap::new();
    for ((_, g), r) in &b.rows {
        let x = by.entry(*g).or_default();
        for (a, y) in x.iter_mut().zip([r.all(), r.new, r.had, r.paid_for]) { *a += y; }
    }
    let mut by: Vec<_> = by.into_iter().filter(|x| x.1[0] > 0.0).collect();
    by.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]));
    let mut so_far = 0.0;
    for (g, x) in by.iter().take(40) {
        so_far += x[0];
        println!("    {:<24}{:>9.0}{:>6.1}%{:>6.1}% new {:>8.0} had {:>8.0} coin for {:>8.0}", facts.goods[*g].name, x[0], 100.0 * x[0] / all.max(1e-9), 100.0 * so_far / all.max(1e-9), x[1], x[2], x[3]);
    }
}

/// Of all that is asked for in vain, the part that falls on goods which nobody but a family at home could make by what is known.
fn ways_known(world: &World, b: &Books) {
    let (board, facts) = (world.board(), world.facts());
    let mut by: BTreeMap<&str, (f64, BTreeMap<GoodId, f64>)> = BTreeMap::new();
    for ((town, good), r) in &b.rows {
        let known = |i: &IdeaId| board.knows(*town, *i);
        let (mut home, mut shop) = (false, false);
        for r in facts.find.made_by[*good].iter().map(|r| &facts.recipes[*r]).filter(|r| r.main() == *good && !r.forbidden && r.knows.iter().all(known)) {
            if r.at_home { home = true } else if r.plant.is_some_and(|p| facts.builds[p].knows.iter().all(known)) { shop = true }
        }
        let what = if facts.find.raw[*good] { "from the land and the pits" } else { match (home, shop) { (true, true) => "at home or in a shop", (true, false) => "at home and in no shop", (false, true) => "in a shop or mill and not at home", _ => "in no way that is known" } };
        let row = by.entry(what).or_default();
        row.0 += r.all();
        *row.1.entry(*good).or_default() += r.all();
    }
    let all: f64 = by.values().map(|x| x.0).sum();
    println!("\n  Of all in vain, by where it could be made as far as people know:");
    for (what, (sum, goods)) in by {
        let mut goods: Vec<_> = goods.into_iter().collect();
        goods.sort_by(|a, b| b.1.total_cmp(&a.1));
        println!("    {what:<36}{:>5.1}%  {}", 100.0 * sum / all.max(1e-9), goods.iter().take(8).map(|(g, x)| format!("{} {:.1}", facts.goods[*g].name, 100.0 * x / all.max(1e-9))).collect::<Vec<_>>().join(", "));
    }
}

/// What came of the thoughts that founders gave the goods that are lacking, and of all.
fn thought(b: &Books, facts: &Catalogue, top: usize) {
    let mut lacks: BTreeMap<GoodId, f64> = BTreeMap::new();
    for ((_, g), r) in &b.rows { *lacks.entry(*g).or_default() += r.all(); }
    let mut goods: Vec<_> = lacks.into_iter().collect();
    goods.sort_by(|a, b| b.1.total_cmp(&a.1));
    let many: std::collections::BTreeSet<GoodId> = goods.iter().take(top).map(|g| g.0).collect();
    let mut all: BTreeMap<(bool, &str), usize> = BTreeMap::new();
    let mut each: BTreeMap<(GoodId, &str), usize> = BTreeMap::new();
    for t in &b.thoughts {
        *all.entry((many.contains(&t.good), t.came)).or_default() += 1;
        if many.contains(&t.good) { *each.entry((t.good, t.came)).or_default() += 1; }
    }
    println!("\n  What founders came to, of the {top} goods lacking most and of all others");
    for ((most, came), n) in &all { println!("    {:<8}{came:<36}{n:>6}", if *most { "most" } else { "others" }); }
    for (g, _) in goods.iter().take(top) {
        let words: Vec<String> = each.range((*g, "")..).take_while(|x| x.0.0 == *g).map(|((_, c), n)| format!("{c} {n}")).collect();
        println!("    {:<24}{}", facts.goods[*g].name, if words.is_empty() { "nobody ever thought of it".into() } else { words.join(", ") });
    }
    let short_of_coin: Vec<String> = b.thoughts.iter().filter(|t| t.came == "given up for want of coin" || t.came == "coin came in").map(|t| format!("{} {} {:.0} of {:.0}", facts.goods[t.good].name, if t.came.starts_with("coin") { "began with" } else { "had only" }, t.sums[1], t.sums[0])).collect();
    println!("  Lists laid out: {}", short_of_coin.join("; "));
}

/// Where a price at least doubled from one quarter of a year to the next: what was made there before, then and later. Those that
/// come from the land and those that somebody makes stand apart.
fn drawn(b: &Books, world: &World, facts: &Catalogue) {
    let mean = |x: &[f64], n: usize| -> Option<f64> { let y = x.get(n..n + 3)?; Some(y.iter().sum::<f64>() / 3.0) };
    let mut rose: [Vec<(f64, TownId, GoodId, usize)>; 2] = [Vec::new(), Vec::new()];
    for ((town, good), s) in &b.towns {
        // What a month of it was worth in the year before the leap or after it, at the price before.
        let mut best: Option<(f64, usize)> = None;
        // The first quarter still has in it what every home was given on the first evening.
        for n in 6..s.price.len().saturating_sub(2) {
            let (Some(was), Some(now), Some(made)) = (mean(&s.price, n - 3), mean(&s.price, n), mean(&s.made, n - 3)) else { continue };
            let most = s.made.iter().skip(3).copied().fold(0.0, f64::max);
            if was <= 0.0 || made.max(most) * was < 20.0 { continue; }
            if best.is_none_or(|x| now / was > x.0) { best = Some((now / was, n)); }
        }
        if let Some((times, n)) = best.filter(|x| x.0 >= 2.0) { rose[!facts.find.raw[*good] as usize].push((times, *town, *good, n)); }
    }
    for (of, what) in [(1, "made by hands and mills"), (0, "from fields, herds, woods and pits")] {
        let list = &mut rose[of];
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("\n  Goods {what} whose price at least doubled from one quarter to the next, {} of them (good and town): what was made of it", list.len());
        println!("  a month in the quarter before, then, and 3, 6 and 12 months later; and the price in the same quarters");
        let mut sums = [[0usize; 4]; 4];
        for (k, (times, town, good, n)) in list.iter().enumerate() {
            let s = &b.towns[&(*town, *good)];
            let at = |x: &[f64]| [n - 3, *n, n + 3, n + 6, n + 12].map(|k| mean(x, k));
            let (made, price) = (at(&s.made), at(&s.price));
            for (i, later) in made[1..].iter().enumerate() {
                let (Some(was), Some(now)) = (made[0], *later) else { continue };
                sums[i][if now <= 0.0 { 0 } else if now < 0.8 * was { 1 } else if now <= 1.25 * was { 2 } else { 3 }] += 1;
            }
            if k < 12 {
                let row = |x: &[Option<f64>; 5]| x.iter().map(|y| y.map_or("-".into(), short)).collect::<Vec<_>>().join(" > ");
                println!("    {:<22}{:<14} month {:>2} x{:<6.1} made {:<44} price {}", facts.goods[*good].name, world.board().towns[*town].name, n + 1, times, row(&made), row(&price));
            }
        }
        for (i, when) in ["in that quarter", "3 months later", "6 months later", "12 months later"].iter().enumerate() {
            let all: usize = sums[i].iter().sum::<usize>().max(1);
            println!("    {when:<16} of {all:>3}: none {}%, less {}%, about the same {}%, more {}%", 100 * sums[i][0] / all, 100 * sums[i][1] / all, 100 * sums[i][2] / all, 100 * sums[i][3] / all);
        }
    }
}

/// A number in few signs, as long as it says something.
fn short(x: f64) -> String {
    match x.abs() {
        0.0 => "0".to_string(),
        a if a >= 100.0 => format!("{x:.0}"),
        a if a >= 1.0 => format!("{x:.1}"),
        a if a >= 0.01 => format!("{x:.3}"),
        _ => format!("{x:.1e}"),
    }
}
