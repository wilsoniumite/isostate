//! Hands that would work and wait for something: at benches, in works and on building sites, for want of what, and
//! where that chain ends. Whoever sews waits for linen, whoever weaves it for yarn, and whoever spins for flax: so
//! the hours of all three wait for flax, and it is flax that somebody has to see to.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use facts::Ware;
use std::collections::BTreeMap;
use world::{World, unmet};

pub(crate) const STUCK: Command = Command {
    name: "stuck",
    short: "follows what hands wait for back to where the chain ends, and says what is made of each good by the month",
    help: concat!(
        "
iso-run stuck: lives a region and looks every so many days at who means to make something and waits: the
hours at benches at home and in works, and the pounds that building sites have still to lay out. It says
for want of which good they wait, and follows that good back through whoever makes it in the same town until
nobody waits for another good: there stands why no more of it is made. At the end it prints by the month
what was made of every good that matters.

  iso-run stuck --quick --number 5 --cut 120,160 --before 0 --to 1752

  --to YEAR           lives until the end of the year before it (default 1752)
  --every N           looks every so many days (default 91)
  --top N             lines in each list (default 14)
  --edits FILE        changes made on the way
",
        setup_help!()
    ),
    run,
};

/// Whoever makes one good in one town: hours meant for it and hours that wait, by what for.
#[derive(Clone, Default)]
struct Makers { meant: f64, worked: f64, waits: BTreeMap<GoodId, f64>, no_coin: f64, no_hands: f64, poor: f64, cold: f64 }

fn makers(world: &World) -> BTreeMap<(TownId, GoodId), Makers> {
    let mut all: BTreeMap<(TownId, GoodId), Makers> = BTreeMap::new();
    for (town, _) in world.board().towns_alive() {
        for (_, good, [meant, worked, held], lacks) in world.benches_wait(town) {
            let m = all.entry((town, good)).or_default();
            (m.meant, m.worked) = (m.meant + meant, m.worked + worked);
            if let Some(l) = lacks.filter(|_| held > 0.0) { *m.waits.entry(l).or_default() += held; }
        }
    }
    for p in world.plants() {
        let m = all.entry((p.town, p.good)).or_default();
        if p.cold { m.cold += p.hours[0]; continue; }
        let held = (p.hours[1] - p.hours[2]).max(0.0);
        (m.meant, m.worked) = (m.meant + p.hours[1], m.worked + p.hours[2]);
        if let Some(l) = p.lacks { *m.waits.entry(l).or_default() += held; } else if p.no_coin { m.no_coin += held; } else if p.no_hands { m.no_hands += held; } else if p.poor { m.poor += held; }
    }
    all
}

/// Hours worked and meant, by what is made.
fn hours_by_good(world: &World) -> BTreeMap<GoodId, [f64; 2]> {
    let mut out: BTreeMap<GoodId, [f64; 2]> = BTreeMap::new();
    for ((_, good), m) in makers(world) { let h = out.entry(good).or_default(); (h[0], h[1]) = (h[0] + m.worked, h[1] + m.meant); }
    out
}

/// Where a chain ends that begins with a good that is lacking in a town, and why there.
fn end(world: &World, all: &BTreeMap<(TownId, GoodId), Makers>, town: TownId, good: GoodId) -> (GoodId, &'static str) {
    let facts = world.facts();
    let mut seen = vec![good];
    let mut at = good;
    loop {
        let l = &world.board().wares[(town, facts.ware(Ware::Good(at)))];
        let Some(m) = all.get(&(town, at)).filter(|m| m.meant + m.cold > 1.0) else {
            return (at, if l.raw { if l.made.is_some() { "off the land, and too little" } else { "off the land, and none" } } else if l.came.is_some() { "nobody makes it here; some is brought" } else { "nobody makes it here" });
        };
        let held: f64 = m.waits.values().sum();
        let Some((next, much)) = m.waits.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(g, x)| (*g, *x)) else {
            return (at, if l.raw { "off the land, and too little" } else if m.no_coin > 0.3 * m.meant { "its makers have no coin" } else if m.no_hands > 0.3 * m.meant { "its makers find no hands" } else if m.worked < 0.3 * m.meant { "its makers could make more and do not" } else { "its makers are busy" });
        };
        if held < 0.3 * m.meant || much < 0.3 * held { return (at, "its makers are busy or wait for many things"); }
        if seen.contains(&next) { return (next, "a ring: it is needed for itself"); }
        seen.push(next);
        at = next;
    }
}

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1752)?;
    let every: i32 = args.number("every", 91)?.max(1);
    let top: usize = args.number("top", 14)?;
    let edits = Edits::from(args)?;
    args.done()?;
    unmet::listen();
    let mut world = begin(&setup)?;
    // What each asked for and had at the last market of each good, and in the week in which that was.
    let mut asked: Asked = BTreeMap::new();
    let facts = setup.facts.clone();
    let last = Day::of(to, Month(0), 1);
    let first = super::unmade::first_prices(&world, &facts);
    let made = |world: &World| -> Vec<f64> { facts.goods.ids().map(|g| world.board().towns_alive().filter(|t| t.0.index() < world.board().wares.rows()).map(|(t, _)| world.board().wares[(t, facts.ware(Ware::Good(g)))].made.to_f64()).sum()).collect() };
    let mut months: Vec<Vec<f64>> = vec![made(&world)];
    let mut n = 0;
    let mut worked: Vec<(Day, BTreeMap<GoodId, [f64; 2]>)> = Vec::new();
    while world.today() + 1 < last {
        let due = edits.on(world.today() + 1, &world);
        world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        n += 1;
        for (k, u) in unmet::sums() { asked.insert(k, (world.today(), u)); }
        if n % every == 0 || world.today() + 1 >= last { look(&world, top, &asked); worked.push((world.today(), hours_by_good(&world))); }
        if (world.today() + 1).date().month != world.today().date().month { months.push(made(&world)); }
    }
    println!("\nHours a week in all towns, thousands: worked, and meant for it, at benches at home and in works together");
    print!("  {:<22}", "");
    for (day, _) in &worked { print!("{:>14}", written(*day)); }
    println!();
    let mut most: BTreeMap<GoodId, f64> = BTreeMap::new();
    for (g, h) in worked.iter().flat_map(|w| &w.1) { let m = most.entry(*g).or_default(); *m = m.max(h[1]); }
    let mut most: Vec<_> = most.into_iter().collect();
    most.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (g, _) in most.iter().take(40) {
        print!("  {:<22}", facts.goods[*g].name);
        for (_, w) in &worked { let h = w.get(g).copied().unwrap_or_default(); print!("{:>14}", format!("{:.0} of {:.0}", h[0] / 1000.0, h[1] / 1000.0)); }
        println!();
    }
    println!("\nMade in thirty days in all towns: as laid out on the first day, and at the end of each month; those worth most on the first day");
    let worth = |g: GoodId| first[g.index()] * months.iter().map(|m| m[g.index()]).fold(0.0, f64::max);
    let mut goods: Vec<GoodId> = facts.goods.ids().filter(|g| worth(*g) > 0.0).collect();
    goods.sort_by(|a, b| worth(*b).total_cmp(&worth(*a)));
    for g in goods.iter().take(70) {
        println!("  {:<22}{:>8.0} {}", facts.goods[*g].name, worth(*g), months.iter().map(|m| { let x = m[g.index()] / months[0][g.index()].max(1e-12); if months[0][g.index()] <= 0.0 { format!("{:.3}", m[g.index()]) } else { format!("{x:.2}") } }).collect::<Vec<_>>().join(" "));
    }
    Ok(())
}

type Asked = BTreeMap<(Party, TownId, WareId), (Day, unmet::Unmet)>;

/// Why somebody has not got the stuff he waits for.
fn why_not(world: &World, asked: &Asked, who: Party, town: TownId, good: GoodId) -> &'static str {
    let ware = world.facts().ware(Ware::Good(good));
    let l = &world.board().wares[(town, ware)];
    let left = l.offered.to_f64() > 1.1 * l.sold.to_f64();
    let coin: f64 = world.books().purses_of(who).iter().map(|p| world.books().coin(*p).to_f64()).sum();
    match asked.get(&(who, town, ware)).filter(|a| world.today() - a.0 <= 8) {
        Some((_, u)) if u.any.is_none() => "had all he asked for",
        Some(_) if left => "some is on sale, dearer than he gives",
        Some(_) if l.offered.is_none() => "none is on sale",
        Some(_) => "others were before him",
        None if coin < 1.0 => "did not ask, with no pound in the purse",
        None if !l.offered.is_some() && l.price.is_none() && l.slow.is_none() => "did not ask, it has no price here",
        None => "did not ask, though he has coin",
    }
}

fn look(world: &World, top: usize, asked: &Asked) {
    let (board, facts) = (world.board(), world.facts());
    let all = makers(world);
    let name = |g: GoodId| facts.goods[g].name.as_str();
    let (mut meant, mut worked) = (0.0, 0.0);
    let mut direct: BTreeMap<GoodId, f64> = BTreeMap::new();
    let mut ends: BTreeMap<(GoodId, &str), f64> = BTreeMap::new();
    let mut whys: BTreeMap<&str, f64> = BTreeMap::new();
    let mut by_made: BTreeMap<GoodId, [f64; 2]> = BTreeMap::new();
    for ((town, good), m) in &all {
        (meant, worked) = (meant + m.meant, worked + m.worked);
        let row = by_made.entry(*good).or_default();
        (row[0], row[1]) = (row[0] + m.meant, row[1] + m.waits.values().sum::<f64>());
        for (lacks, hours) in &m.waits {
            *direct.entry(*lacks).or_default() += hours;
            let e = end(world, &all, *town, *lacks);
            *ends.entry(e).or_default() += hours;
            *whys.entry(e.1).or_default() += hours;
        }
    }
    let held: f64 = direct.values().sum();
    println!("\n{}: {meant:.0} hours a week are meant for benches and works, {worked:.0} are worked, {held:.0} wait for stuff", written(world.today()));
    let list = |mut x: Vec<(String, f64)>, all: f64| { x.sort_by(|a, b| b.1.total_cmp(&a.1)); x.into_iter().take(top).map(|(n, h)| format!("{n} {:.1}%", 100.0 * h / all.max(1e-9))).collect::<Vec<_>>().join(", ") };
    println!("  meant for     {}", list(by_made.iter().map(|(g, x)| (name(*g).to_string(), x[0])).collect(), meant));
    println!("  wait for      {}", list(direct.iter().map(|(g, h)| (name(*g).to_string(), *h)).collect(), held));
    println!("  chains end at {}", list(ends.iter().map(|((g, why), h)| (format!("{} ({why})", name(*g)), *h)).collect(), held));
    println!("  since         {}", list(whys.iter().map(|(w, h)| (w.to_string(), *h)).collect(), held));
    let mut whys: BTreeMap<&str, f64> = BTreeMap::new();
    let mut of_good: BTreeMap<(GoodId, &str), f64> = BTreeMap::new();
    for (town, _) in board.towns_alive() {
        for (group, _, [_, _, held], lacks) in world.benches_wait(town) {
            let Some(l) = lacks.filter(|_| held > 0.0) else { continue };
            let why = why_not(world, asked, Party::Group(group), town, l);
            *whys.entry(why).or_default() += held;
            *of_good.entry((l, why)).or_default() += held;
        }
    }
    println!("  benches lack it because {}", list(whys.iter().map(|(w, h)| (w.to_string(), *h)).collect(), whys.values().sum()));
    println!("  by good       {}", list(of_good.iter().map(|((g, w), h)| (format!("{} ({w})", name(*g)), *h)).collect(), whys.values().sum()));
    let sites = world.sites_wait();
    let left: f64 = sites.iter().map(|s| s.3).sum();
    let still = sites.iter().filter(|s| s.4).count();
    let mut on: BTreeMap<String, f64> = BTreeMap::new();
    let mut ends: BTreeMap<String, f64> = BTreeMap::new();
    for (_, town, lacks, pounds, stopped, coin) in &sites {
        let (what, e) = match lacks {
            Some(g) => { let e = end(world, &all, *town, *g); (name(*g).to_string(), format!("{} ({})", name(e.0), e.1)) }
            None if !coin => ("no coin".into(), "no coin".into()),
            None if *stopped => ("hands or a trifle".into(), "hands or a trifle".into()),
            None => ("goes on".into(), "goes on".into()),
        };
        *on.entry(what).or_default() += pounds;
        *ends.entry(e).or_default() += pounds;
    }
    let coin: f64 = sites.iter().filter_map(|s| board.projects.get(s.0).map(|_| world.books().purses_of(Party::Project(s.0)).iter().map(|p| world.books().coin(*p).to_f64()).sum::<f64>())).sum();
    println!("  {} sites, {still} at a stand, with {left:.0} pounds still to lay out and {coin:.0} in their purses; by pounds they wait for {}", sites.len(), list(on.into_iter().collect(), left));
    println!("  and those chains end at {}", list(ends.into_iter().collect(), left));
    // Whose sites they are, and whose purses all the coin lies in.
    let mut whose: BTreeMap<String, [f64; 4]> = BTreeMap::new();
    for (id, _, lacks, pounds, _, _) in &sites {
        let Some(p) = board.projects.get(*id) else { continue };
        let what = format!("{:?}", p.what);
        let key = format!("{} for {}", what.split([' ', '{', '(']).next().unwrap_or("?"), match p.for_whom { Party::Group(_) => "families", Party::Works(_) | Party::Firm(_) => "works", Party::Farms(_) => "farms", Party::Council(_) | Party::State => "halls", _ => "others" });
        let has: f64 = world.books().purses_of(Party::Project(*id)).iter().map(|p| world.books().coin(*p).to_f64()).sum();
        let row = whose.entry(key).or_default();
        for (a, x) in row.iter_mut().zip([1.0, *pounds, has, lacks.is_some() as u8 as f64]) { *a += x; }
    }
    println!("  sites: {}", whose.iter().map(|(k, x)| format!("{:.0} {k} with {:.0} of {:.0}, {:.0} of them short of a good", x[0], x[2], x[1], x[3])).collect::<Vec<_>>().join("; "));
    // Houses in streets: ever begun, finished, given up; and how long those have stood open that are not done.
    let mut houses = [0u32; 4];
    let mut open: Vec<f64> = Vec::new();
    for (_, p) in board.projects.iter() {
        let board::ProjectWhat::Homes { count, .. } = p.what else { continue };
        match p.state {
            board::ProjectState::Finished => houses[1] += count,
            board::ProjectState::GivenUp => houses[2] += count,
            _ => { houses[3] += count; open.push((world.today() - p.since) as f64 / 30.4); }
        }
        houses[0] += count;
    }
    open.sort_by(f64::total_cmp);
    println!("  houses in streets: {} begun since the first day, {} finished, {} given up, {} open, half of the rows for more than {:.0} months", houses[0], houses[1], houses[2], houses[3], open.get(open.len() / 2).copied().unwrap_or(0.0));
    let yards = world.yards_wait();
    let menders: Vec<PurseId> = yards.iter().filter_map(|y| y.1).collect();
    println!("  menders: {}", yards.iter().map(|y| format!("{} has {:.0}, paid {:.0} a year, still lacks goods for {:.0}, most of it {}", board.towns[y.0].name, y.1.map_or(0.0, |p| world.books().coin(p).to_f64()), y.3, y.2, y.4.map_or("-", |g| facts.goods[g].name.as_str()))).collect::<Vec<_>>().join("; "));
    let live: std::collections::BTreeSet<ProjectId> = sites.iter().map(|s| s.0).collect();
    let mut coin: BTreeMap<&str, f64> = BTreeMap::new();
    for (id, p) in world.books().purses() {
        let who = match p.owner { _ if menders.contains(&id) => "menders", Party::Project(p) if !live.contains(&p) => "plans and companies", Party::Group(_) => "families", Party::Farms(_) => "farms", Party::Works(_) => "works", Party::Firm(_) => "firms", Party::Merchant(_) => "dealers", Party::Bank(_) => "banks", Party::Project(_) => "sites", Party::Council(_) => "councils", Party::State => "state", _ => "others" };
        *coin.entry(who).or_default() += p.coin.to_f64();
    }
    let all: f64 = coin.values().sum();
    println!("  coin {all:.0}: {}", list(coin.into_iter().map(|(k, x)| (k.to_string(), x)).collect(), all));
}
