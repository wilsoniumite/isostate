//! What turns the wheels: what a kilowatt hour costs in each town by hands, beasts, wind, water and engines, what the works
//! have for it and ask for, who could make an engine and what stops him; and what an hour of each trade is taken to cost, and why.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use facts::Ware;
use std::collections::BTreeMap;
use std::path::Path;
use world::World;

pub(crate) const WHEELS: Command = Command {
    name: "wheels",
    short: "what a kilowatt hour costs by everything that turns a wheel, which works has or wants an engine, and who could make one",
    help: concat!(
        "
iso-run wheels: lives a region and says every few years, town by town, what a kilowatt hour costs by hand and by everything
else that turns a wheel and can be had, an engine that is never idle. (Sails stand there with what their own part costs; what
is done with that on a calm day depends on how many hands wait.) Under it what the works have to turn their machines
with and what they ask for, how many weeks in vain, what stops every way of making it, and what runs of some ways of making
would be turned with. Last what an hour of each trade is taken to cost in the middle town, and how many towns know that from hands
who were taken on this month, from those who stand there without work, from the last years, from the next town or from nobody.

  iso-run wheels --quick --number 5 --cut 80,100 --before 0 --to 1770
  iso-run wheels ... --take-up kept/1800.world --days 1 --runs cotton_yarn.mule,cotton_cloth.power_loom

  --to YEAR           lives until the end of the year before it (default 1760)
  --days N            lives so many days instead
  --every N           looks every so many years (default 5)
  --runs LIST         ways of making, by name (default: some of cloth, flour and iron)
  --towns N           the N largest towns (default 6)
  --keep-at LIST      puts the world away on the evening before the first day of these years, for --take-up
  --keep NAME         under this name
  --edits FILE        changes made on the way
",
        setup_help!()
    ),
    run,
};

const USUAL: &str = "cotton_yarn.mule,cotton_cloth.power_loom,flour.stones,black_coal.shaft,coking_coal.shaft";

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1760)?;
    let days: i32 = args.number("days", 0)?;
    let every: i32 = args.number("every", 5)?.max(1);
    let top: usize = args.number("towns", 6)?;
    let runs = args.text("runs")?.unwrap_or_else(|| USUAL.to_string());
    let keep_at: Vec<i32> = args.numbers("keep-at")?.unwrap_or_default().into_iter().map(|y| y as i32).collect();
    let keep = args.text("keep")?.unwrap_or_else(|| "kept/wheels".to_string());
    let edits = Edits::from(args)?;
    args.done()?;
    let mut world = begin(&setup)?;
    let runs: Vec<RecipeId> = runs.split(',').flat_map(|name| setup.facts.recipes.iter().filter(move |(_, r)| r.name.starts_with(name.trim())).map(|r| r.0)).collect();
    let last = if days > 0 { world.today() + days } else { Day::of(to, Month(0), 1) - 1 };
    tell(&world, &runs, top);
    let mut began = world.today().year();
    while world.today() < last {
        let due = edits.on(world.today() + 1, &world);
        world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        let next = (world.today() + 1).year();
        if next == world.today().year() && world.today() < last { continue; }
        if keep_at.contains(&next) { std::fs::write(Path::new(&format!("{keep}-{next}.world")), world.keep()).map_err(|e| e.to_string())?; }
        if next - began >= every || world.today() >= last { began = next; tell(&world, &runs, top); }
    }
    Ok(())
}

fn tell(world: &World, runs: &[RecipeId], top: usize) {
    let (facts, board) = (world.facts(), world.board());
    println!("\n=== {}", written(world.today()));
    let name = |g: Option<GoodId>| g.map_or("bare hands", |g| facts.goods[g].name.as_str());
    let mut towns: Vec<(TownId, u32)> = board.towns_alive().map(|(id, t)| (id, t.everybody())).collect();
    towns.sort_by_key(|t| (std::cmp::Reverse(t.1), t.0));
    let line = |town: TownId, ware: WareId| &board.wares[(town, ware)];
    for (town, people) in towns.iter().take(top) {
        println!("{} ({people} people)", board.towns[*town].name);
        for t in world.turners(*town) {
            println!("  {:<18}{:>9.4} pounds a kWh: engine {:.4}, fuel {:.4}{}, minding {:.4}; one costs {:.0}", name(t.good), t.kwh, t.engine, t.fuel, t.burns.map_or(String::new(), |b| format!(" ({})", facts.goods[b].name)), t.wages, t.price);
        }
        for r in runs {
            let Some(run) = world.a_run(*town, *r) else { continue };
            let with: Vec<String> = run.engines.iter().map(|e| format!("{} for {:.2} h", facts.goods[e.good].name, e.hours)).collect();
            println!("  {:<34}{:>10.2} a measure, turned by {}", facts.recipes[*r].name, run.each, if with.is_empty() { "hands alone".to_string() } else { with.join(" and ") });
        }
    }
    // What the works have and want.
    let mut has: BTreeMap<(GoodId, bool), (usize, f64, f64, u8)> = BTreeMap::new();
    for e in world.engines() { let h = has.entry((e.good, e.must)).or_default(); *h = (h.0 + 1, h.1 + e.there, h.2 + e.wants, h.3.max(e.vain)); }
    for ((good, must), (plants, there, wants, vain)) in &has {
        println!("{plants} plants {} {}: {there:.1} there of {wants:.1}, for {vain} weeks in vain at the most", if *must { "are driven by" } else { "would rather have" }, facts.goods[*good].name);
    }
    // Whom that holds up. A plant that has fewer than it wants does as much less.
    let mut held: BTreeMap<GoodId, (usize, f64, f64, f64, BTreeMap<&str, usize>)> = BTreeMap::new();
    for p in world.plants().iter().filter(|p| !p.cold) {
        let Some(good) = p.lacks.filter(|g| facts.goods[*g].turns.is_some()) else { continue };
        let h = held.entry(good).or_default();
        (h.0, h.1, h.2, h.3) = (h.0 + 1, h.1 + p.hired, h.2 + p.hours[1], h.3 + p.hours[2]);
        *h.4.entry(&facts.goods[p.good].name).or_default() += 1;
    }
    for (good, (plants, hired, wish, runs, make)) in &held {
        let make = make.iter().map(|(g, n)| format!("{g} {n}")).collect::<Vec<_>>().join(", ");
        println!("{plants} plants with {hired:.0} hours a day of hired hands are held up for want of {}: {runs:.0} hours of work a week done of {wish:.0}. They make {make}", facts.goods[*good].name);
    }
    for (good, g) in facts.goods.iter().filter(|(_, g)| g.turns.is_some()) {
        let ware = facts.ware(Ware::Good(good));
        let lines: Vec<(TownId, &board::WareLine)> = towns.iter().map(|t| (t.0, line(t.0, ware))).collect();
        let sum = |f: &dyn Fn(&board::WareLine) -> ByMonth<Amount>| lines.iter().map(|l| f(l.1).to_f64().0).sum::<f64>();
        let (made, sold, lacks) = (sum(&|l| l.made), sum(&|l| l.sold), sum(&|l| l.lacking()));
        if made + sold + lacks <= 0.0 { continue; }
        println!("{}: {made:.2} made, {sold:.2} sold and {lacks:.2} asked for in vain in thirty days", g.name);
        if let Some((town, _)) = lines.iter().filter(|l| l.1.lacking().is_some()).max_by(|a, b| a.1.lacking().cmp(&b.1.lacking())) {
            for w in world.ways_to(*town, good) { println!("    {:<8}{:<44} {}: {}", w.kind, facts.recipes[w.recipe].name, w.stops, w.says); }
        }
    }
    println!("An hour of each trade: pounds in the middle town, and how many towns know it from whom");
    for (trade, t) in facts.trades.iter() {
        let mut pays: Vec<f64> = Vec::new();
        let mut from: BTreeMap<&str, usize> = BTreeMap::new();
        for (town, _) in &towns { let (wage, whence) = world.paid_from(*town, trade); pays.push(wage); *from.entry(whence).or_default() += 1; }
        pays.sort_by(f64::total_cmp);
        let w = facts.ware(Ware::Hours(trade));
        let (sold, offered) = towns.iter().fold((0.0, 0.0), |s, t| (s.0 + line(t.0, w).sold.to_f64().0, s.1 + line(t.0, w).offered.to_f64().0));
        println!("  {:<14}{:>8.4} to {:>8.4}  sold {sold:>8.0} of {offered:>9.0} hours; {}", t.name, pays.get(pays.len() / 2).copied().unwrap_or(0.0), pays.last().copied().unwrap_or(0.0), from.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
    }
}
