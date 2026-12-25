//! The merchant houses of a country year by year: how many there are, who set them up, what each lives on, and why
//! those ended that did.

use super::Command;
use super::names;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use std::collections::BTreeMap;
use world::{Shop, World};

pub(crate) const SHOPS: Command = Command {
    name: "shops",
    short: "counts the merchant houses year by year: who set them up, what each lives on, why some ended",
    help: concat!(
        "
iso-run shops: lives a region and counts its merchant houses at the end of every year: how many
stand and for how many people each, how many began and ended in it and why, and what they live on.
What a house adds to the price of what it sells in a year is held against what feeds one family there
by common work, and so is what it really gained. A house that adds less than half of that for two
years gives up when it takes stock, where others deal in the same.

  iso-run shops --quick --number 7 --cut 120,160 --before 0 --to 1765
  iso-run shops --quick --number 5 --cut 120,160 --before 0 --to 1755 --goods

  --to YEAR           lives until the end of the year before it (default 1755)
  --goods             at the end of every year, a line for each family of goods
  --each              at the very end, a line for every house
",
        setup_help!()
    ),
    run,
};

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1755)?;
    let (goods, each) = (args.flag("goods"), args.flag("each"));
    args.done()?;
    let mut world = begin(&setup)?;
    let last = names::day(&to.to_string()).unwrap_or(Day(0));
    println!("\n{:>5} {:>8} {:>6} {:>7} {:>6} {:>6} {:>6} {:>6} {:>6}  {:>17}  {:>17} {:>6} {:>6} {:>7} {:>6}   why they ended", "year", "people", "houses", "to each", "second", "waits", "began", "ended", "old", "adds, of a living", "gains, the same", "little", "shares", "shelves", "a week");
    let mut before: Vec<Shop> = world.shops();
    let mut why: BTreeMap<String, u32> = BTreeMap::new();
    while world.today() + 1 < last {
        let paper = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        for h in &paper.happenings {
            if let Some(b) = h.because.as_ref().filter(|b| b.word.0.starts_with("merchant.house.ended")) { *why.entry(b.word.0.trim_start_matches("merchant.house.ended.").to_string()).or_default() += 1; }
        }
        let today = world.today();
        if today.date().year != (today + 1).date().year || today + 1 >= last {
            let now = world.shops();
            tell(&world, &before, &now, &why);
            if goods { by_goods(&now); }
            (before, why) = (now, BTreeMap::new());
        }
    }
    if each { for s in &before { one(&world, s); } }
    Ok(())
}

/// The one of so many below which so large a part of them lies.
fn at(sorted: &[f64], part: f64) -> f64 { sorted.get(((sorted.len() as f64 - 1.0) * part).round().max(0.0) as usize).copied().unwrap_or(0.0) }

fn tell(world: &World, before: &[Shop], now: &[Shop], why: &BTreeMap<String, u32>) {
    let (today, board) = (world.today(), world.board());
    let people: f64 = board.towns_alive().map(|t| t.1.people as f64 + t.1.country as f64).sum();
    let there = |of: &[Shop], id: MerchantId| of.iter().any(|s| s.id == id);
    let began = now.iter().filter(|s| !there(before, s.id)).count();
    let ended = before.iter().filter(|s| !there(now, s.id)).count();
    let old: Vec<&Shop> = now.iter().filter(|s| today.years_since(s.since) >= 2.0).collect();
    let parts = |of: &dyn Fn(&Shop) -> f64| { let mut x: Vec<f64> = now.iter().map(|s| of(s) / s.living.max(1e-9)).collect(); x.sort_by(f64::total_cmp); x };
    let three = |x: &[f64]| format!("{:>5.2} {:>5.2} {:>5.1}", at(x, 0.1), at(x, 0.5), at(x, 0.9));
    let (adds, gains) = (parts(&|s| s.adds), parts(&|s| s.gains));
    let little = now.iter().filter(|s| today.years_since(s.since) >= 2.0 && s.adds < 0.5 * s.living).count();
    // How much of all that is sold the largest tenth of them sells.
    let mut sells: Vec<f64> = now.iter().map(|s| s.sells).collect();
    sells.sort_by(|a, b| b.total_cmp(a));
    let tenth = sells.iter().take(sells.len().div_ceil(10)).sum::<f64>() / sells.iter().sum::<f64>().max(1e-9);
    let shelves: u32 = now.iter().map(|s| s.shelves).sum();
    println!(
        "{:>5} {:>8.0} {:>6} {:>7.0} {:>6} {:>6} {:>6} {:>6} {:>6}  {}  {} {:>6} {:>6.2} {:>7} {:>6}   {}",
        today.date().year, people, now.len(), people / now.len().max(1) as f64,
        now.iter().filter(|s| s.set_up.is_some()).count(), now.iter().filter(|s| s.waits).count(), began, ended, old.len(),
        three(&adds), three(&gains), little, tenth, shelves, now.iter().map(|s| s.selling).sum::<u32>(),
        why.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "),
    );
}

fn by_goods(now: &[Shop]) {
    let mut by: BTreeMap<&str, Vec<&Shop>> = BTreeMap::new();
    for s in now.iter().filter(|s| s.families.len() == 1) { by.entry(&s.families[0]).or_default().push(s); }
    println!("      {:<16} {:>6} {:>7} {:>9} {:>8} {:>8} {:>8}   houses that deal in this alone, in pounds a year on the mean", "", "houses", "towns", "sells", "adds", "gains", "living");
    let mut rows: Vec<_> = by.into_iter().collect();
    rows.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(b.0)));
    for (name, of) in rows {
        let mean = |f: &dyn Fn(&Shop) -> f64| of.iter().map(|s| f(s)).sum::<f64>() / of.len() as f64;
        let mut towns: Vec<TownId> = of.iter().map(|s| s.town).collect();
        towns.sort();
        towns.dedup();
        println!("      {:<16} {:>6} {:>7} {:>9.1} {:>8.2} {:>8.2} {:>8.2}", name, of.len(), towns.len(), mean(&|s| s.sells), mean(&|s| s.adds), mean(&|s| s.gains), mean(&|s| s.living));
    }
}

fn one(world: &World, s: &Shop) {
    let town = world.board().towns.get(s.town).map_or("?", |t| t.name.as_str());
    println!(
        "  {:>5} {:<12} {:<9} since {} sells {:>9.1} adds {:>8.2} gains {:>8.2} living {:>6.2} coin {:>8.1} stock {:>8.1} worth {:>9.1} desks {:>2} shelves {:>3} selling {:>3}  {}",
        s.id.0, town, s.set_up.unwrap_or("old"), names::written(s.since), s.sells, s.adds, s.gains, s.living, s.coin, s.stock, s.worth, s.desks, s.shelves, s.selling, s.families.join(", "),
    );
}
