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
What a house means to add in a year to the price of what it sells is held against what feeds one family there
by common work, and so is what it really gained by its books. A house that has stood for two years and
gained less than half of that in the last gives up, where others deal in the same. At the very end, for those that
began in each year: what they thought they would earn, what they had gained when they were a year old, and
how many still stood after one year, two, three and so on.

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
    let mut begun: BTreeMap<MerchantId, Begun> = BTreeMap::new();
    while world.today() + 1 < last {
        let paper = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        for h in &paper.happenings {
            if let Some(b) = h.because.as_ref().filter(|b| b.word.0.starts_with("merchant.house.ended")) { *why.entry(b.word.0.trim_start_matches("merchant.house.ended.").to_string()).or_default() += 1; }
        }
        let today = world.today();
        if today.of_week() == 0 {
            for s in world.shops().into_iter().filter(|s| s.set_up.is_some()) {
                let b = begun.entry(s.id).or_insert(Begun { since: s.since, ..Begun::default() });
                if let Some([_, earns]) = s.asks { b.hopes = earns / s.living.max(1e-9); }
                if b.gained.is_none() && today - s.since >= 365 { b.gained = Some(s.gains / s.living.max(1e-9)); }
                b.seen = today;
            }
        }
        if today.date().year != (today + 1).date().year || today + 1 >= last {
            let now = world.shops();
            tell(&world, &before, &now, &why);
            if goods { by_goods(&now); }
            (before, why) = (now, BTreeMap::new());
        }
    }
    if each { for s in &before { one(&world, s); } }
    came_of_them(&begun, world.today());
    Ok(())
}

/// One that somebody opened: what he thought it would earn in a year and what it had gained when it was a year old, both of a
/// common living, and the last day on which it stood.
#[derive(Default)]
struct Begun { since: Day, hopes: f64, gained: Option<f64>, seen: Day }

fn came_of_them(begun: &BTreeMap<MerchantId, Begun>, today: Day) {
    println!("\n  second houses by the year in which they began: the middle one's hopes and its gain a year later, of a living, and how many in 100 still stood after so many years");
    println!("  {:>5} {:>6} {:>8} {:>8}   {}", "began", "houses", "hoped", "gained", (1..=10).map(|y| format!("{y:>4}")).collect::<String>());
    let years: std::collections::BTreeSet<i32> = begun.values().map(|b| b.since.date().year).collect();
    for year in years {
        let of: Vec<&Begun> = begun.values().filter(|b| b.since.date().year == year).collect();
        let middle = |mut x: Vec<f64>| { x.sort_by(f64::total_cmp); at(&x, 0.5) };
        let stood = |y: i32| {
            let old: Vec<&&Begun> = of.iter().filter(|b| today - b.since >= y * 365 + 7).collect();
            if old.len() < of.len() { return "    ".to_string(); }
            format!("{:>4.0}", 100.0 * old.iter().filter(|b| b.seen - b.since >= y * 365).count() as f64 / of.len() as f64)
        };
        println!("  {:>5} {:>6} {:>8.1} {:>8.1}   {}", year, of.len(), middle(of.iter().map(|b| b.hopes).collect()), middle(of.iter().filter_map(|b| b.gained).collect()), (1..=10).map(stood).collect::<String>());
    }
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
    let little = now.iter().filter(|s| today.years_since(s.since) >= 2.0 && s.gains < 0.5 * s.living).count();
    // How much of all that is sold the largest tenth of them sells.
    let mut sells: Vec<f64> = now.iter().map(|s| s.sells).collect();
    sells.sort_by(|a, b| b.total_cmp(a));
    let tenth = sells.iter().take(sells.len().div_ceil(10)).sum::<f64>() / sells.iter().sum::<f64>().max(1e-9);
    let shelves: u32 = now.iter().map(|s| s.shelves).sum();
    println!(
        "{:>5} {:>8.0} {:>6} {:>7.0} {:>6} {:>6} {:>6} {:>6} {:>6}  {}  {} {:>6} {:>6.2} {:>7} {:>6}   {}",
        today.date().year, people, now.len(), people / now.len().max(1) as f64,
        now.iter().filter(|s| s.set_up.is_some()).count(), now.iter().filter(|s| s.asks.is_some()).count(), began, ended, old.len(),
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
