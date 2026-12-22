//! Two runs beside one another: where they part, and how far.
//!
//! One coin more in one purse grows into another history, so two lines that part prove
//! nothing by themselves (design page 21). Given a few runs in which nothing but one coin was
//! changed (`what = "one_coin"` with a luck of its own in each), the spread of those stands
//! beside each difference, and a difference inside it is marked.

use super::Command;
use super::args::Args;
use super::figures::{Paper, short};
use std::path::Path;

pub(crate) const COMPARE: Command = Command {
    name: "compare",
    short: "lays two runs beside one another",
    help: "
iso-run compare: lays two sheets beside one another that `iso-run run --out` wrote.

  iso-run compare a.csv b.csv
  iso-run compare a.csv b.csv --coin c1.csv --coin c2.csv --coin c3.csv

  --coin FILE     a run like the first in which only one coin was moved. With several of
                  them a difference that is no larger than they spread is said to be chance
  --year YEAR     the year to compare (default: the last that both have)
  --strict        fails if the two are not the same history, for checking that one computer
                  or one version of the program does what another did. Both need --marks
",
    run: compare,
};

fn compare(args: &mut Args) -> Result<(), String> {
    let (Some(a), Some(b)) = (args.next(), args.next()) else { return Err("which two? iso-run compare a.csv b.csv".to_string()) };
    let coins = args.texts("coin")?.iter().map(|f| Paper::read(Path::new(f))).collect::<Result<Vec<_>, _>>()?;
    let year = args.text("year")?.map(|y| y.parse::<i32>().map_err(|e| format!("--year {y}: {e}"))).transpose()?;
    let strict = args.flag("strict");
    args.done()?;
    let (one, two) = (Paper::read(Path::new(&a))?, Paper::read(Path::new(&b))?);

    // The first year in which they are not the same.
    let same = one.rows.iter().zip(&two.rows).take_while(|(x, y)| x.year == y.year && x.mark == y.mark && x.values == y.values).count();
    let marked = one.rows.iter().chain(&two.rows).all(|r| r.mark.is_some());
    let shorter = one.rows.len().min(two.rows.len());
    let are_same = same == shorter && shorter > 0;
    match (are_same, marked) {
        (true, true) => println!("The same history, to the last coin, for {same} years."),
        (true, false) => println!("The same figures for {same} years. Only --marks can tell whether everything else was the same too."),
        (false, _) => println!("They part in {}, after {same} years that were the same.", one.rows.get(same).or(two.rows.get(same)).map_or(0, |r| r.year)),
    }

    let year = year.or_else(|| shorter.checked_sub(1).map(|n| one.rows[n].year)).ok_or("one of the two is empty")?;
    let at = |p: &Paper, head: &str| -> Option<f32> {
        let column = p.heads.iter().position(|h| h == head)?;
        p.rows.iter().find(|r| r.year == year)?.values.get(column).copied().flatten()
    };
    println!("\n{year:<26} {:>12} {:>12} {:>9} {:>9}", "first", "second", "apart", if coins.is_empty() { "" } else { "by chance" });
    for head in one.heads.iter().filter(|h| two.heads.contains(h)) {
        let (x, y) = (at(&one, head), at(&two, head));
        let apart = x.zip(y).and_then(|(x, y)| share_apart(x, y));
        // How far the coin runs lie from the first, the furthest of them.
        let chance = coins.iter().filter_map(|c| share_apart(x?, at(c, head)?)).map(f32::abs).reduce(f32::max);
        let verdict = match (apart, chance) {
            (Some(d), Some(c)) if d.abs() <= c => "  nobody can tell",
            (Some(_), Some(_)) => "  more than chance",
            _ => "",
        };
        println!("{:<26} {:>12} {:>12} {:>9} {:>9}{verdict}", head, short(x), short(y), percent(apart), if coins.is_empty() { String::new() } else { percent(chance) });
    }
    for only in one.heads.iter().filter(|h| !two.heads.contains(h)) { println!("{only:<26} only in the first"); }
    for only in two.heads.iter().filter(|h| !one.heads.contains(h)) { println!("{only:<26} only in the second"); }
    if (1..3).contains(&coins.len()) { println!("\n{} is too few to tell how far histories part by themselves; five are better.", coins.len()); }

    let pace = |p: &Paper| p.rows.iter().map(|r| r.seconds).sum::<f64>() / p.rows.len().max(1) as f64;
    println!("\nSeconds a year: {:.2} and {:.2}", pace(&one), pace(&two));
    if strict && !(are_same && marked) { return Err("they are not known to be the same history".to_string()); }
    Ok(())
}

/// The second beside the first, as a share of the first.
fn share_apart(x: f32, y: f32) -> Option<f32> { if x == y { Some(0.0) } else { (x != 0.0).then(|| y / x - 1.0) } }

fn percent(share: Option<f32>) -> String { share.map_or("·".to_string(), |s| format!("{:+.1}%", s * 100.0)) }
