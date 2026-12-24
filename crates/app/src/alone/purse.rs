//! How a purse is laid out: what people who live from some trade would buy with so many pounds a year at
//! the prices of a town, want by want, and where one shilling more would go. To be held against the
//! budgets at the head of facts/people/wants.toml.

use super::Command;
use super::args::Args;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::LivesOn;

pub(crate) const PURSE: Command = Command {
    name: "purse",
    short: "how poor and rich purses are laid out, and where a shilling more would go",
    help: concat!(
        "
iso-run purse: begins a region and prints, for purses of several sizes, what people would buy with
them at the prices of the day, and what they would do with a tenth more.

  iso-run purse --number 7 --quick --cut 120,160 --before 0
  iso-run purse --number 7 --quick --cut 120,160 --before 0 --days 0,200 --earns 3,6,12,50

  --days LIST         after how many days it looks (default 0)
  --earns LIST        pounds a year for each head (default a half, one, two, four and sixteen times what
                      a labourer's family has who is always at work)
",
        setup_help!()
    ),
    run,
};

fn list(text: &str, name: &str) -> Result<Vec<f64>, String> { text.split(',').map(|d| d.trim().parse::<f64>().map_err(|e| format!("--{name} {d}: {e}"))).collect() }

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let days = args.text("days")?.map_or(Ok(vec![0.0]), |t| list(&t, "days"))?;
    let earns = args.text("earns")?.map(|t| list(&t, "earns")).transpose()?;
    args.done()?;
    let mut world = begin(&setup)?;
    let begun = world.today();
    for day in days {
        while world.today() - begun < day as i32 {
            world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        }
        let facts = &setup.facts;
        let Some(labourer) = facts.trade("labourer") else { return Err("nobody here is a labourer".to_string()) };
        let Some((town, line)) = world.board().towns_alive().max_by_key(|t| (t.1.everybody(), std::cmp::Reverse(t.0))) else { continue };
        let hour = world.an_hour(town, labourer, facts::Task::Hauling).0;
        let living = &world.board().living.get(town).map(|l| l.year).filter(|y| y.hours > 0.0);
        println!("\n{} on day {day}, {} people with its country; an hour of common work {:.5} pounds", line.name, line.everybody(), hour);
        if let Some(y) = living { println!("  the year of work: {:.0} days of {:.1} hours, {:.0} hours; off beside the Sundays: church {:.0}, Mondays {:.0}, Saturdays {:.0}, holidays {:.0}", y.days(), y.hours, y.all(), y.church, y.mondays, y.saturdays, y.holidays); }
        // Two in five of all heads bring home a wage.
        let usual = hour * world.usual_day() * 313.0 * 0.4;
        let pounds = earns.clone().unwrap_or_else(|| [0.5, 1.0, 2.0, 4.0, 16.0].iter().map(|x| x * usual).collect());
        let purses = world.purses(town, LivesOn::Shopwork, Some(labourer), &pounds);
        println!("  pounds a head and year; units a head; the part of the purse in 100; and of one shilling more");
        print!("  {:<14}{:>10}", "", "hours each");
        for p in &pounds { print!("  |{:>9.2} pounds       ", p); }
        println!();
        for (w, want) in facts.wants.iter() {
            print!("  {:<14}{:>10.2}", want.name, purses[0].0[w.index()][0] / hour);
            for ((rows, _), p) in purses.iter().zip(&pounds) {
                let [_, units, coin, next] = rows[w.index()];
                print!("  |{units:>9.3}{:>6.1}{:>6.0}", 100.0 * coin / p, 100.0 * next);
            }
            println!();
        }
        print!("  {:<14}{:>10}", "put by", "");
        for ((rows, _), p) in purses.iter().zip(&pounds) {
            print!("  |{:>9}{:>6.1}{:>6.0}", "", 100.0 - 100.0 * rows.iter().map(|r| r[2]).sum::<f64>() / p, 100.0 - 100.0 * rows.iter().map(|r| r[3]).sum::<f64>());
        }
        println!();
        print!("  {:<24}", "an hour's pay, in rest");
        for (_, rest) in &purses { print!("  |{rest:>9.2}{:>12}", ""); }
        println!();
    }
    Ok(())
}
