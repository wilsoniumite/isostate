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
  --hours             also what somebody does in an hour by age, and what a home gives to itself, to
                      be held against comparison/reading/spending.md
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
    let hours = args.flag("hours");
    args.done()?;
    let mut world = begin(&setup)?;
    if hours { by_the_hour(&world); }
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

/// What stands behind the hours of a group, beside what was read.
fn by_the_hour(world: &world::World) {
    let ages = [12.0, 14.0, 16.0, 18.0, 20.0, 25.0, 33.0, 41.0, 48.0, 56.0, 66.0, 75.0];
    println!("\nAn hour of work by age, beside a man in his best years");
    println!("  {:<34}{}", "", ages.map(|a| format!("{a:>6.0}")).concat());
    for (name, strength) in [("a labourer's work (strength 0.8)", 0.8), ("work at a desk (none)", 0.0)] {
        let rows = world.hours_by_age(&ages, strength);
        println!("  {name:<34}{}", rows.iter().map(|r| format!("{:>6.2}", r[0])).collect::<String>());
        println!("  {:<34}{}", "  a girl or a woman, 1750", rows.iter().map(|r| format!("{:>6.2}", r[1])).collect::<String>());
    }
    println!("  read: mill boys beside a labourer in 1833, 0.31 to 0.41 at 14, 0.46 to 0.60 at 16, 0.78 to 1.02 at 18; men 0.93 at 37 to 44, 0.74 at 45 to 50, 0.67 at 51 to 60");
    println!("\nWhat a home gives to itself, hours a day, and how well it is kept");
    let cases = [("1750", 1.8, 0.0, "5"), ("1750, with machines", 1.8, 0.43, "-"), ("1904, a tap and a range", 0.82, 0.13, "7.5"), ("2002, machines", 0.12, 0.43, "6.9")];
    let homes = world.homes_by(&cases.map(|c| (c.1, c.2)));
    println!("  {:<28}{:>22}{:>16}{:>8}{:>8}{:>8}", "", "an hour, in rest", "things do", "hours", "kept", "read");
    for ((name, hour, spared, read), [hours, kept]) in cases.iter().zip(homes) { println!("  {name:<28}{hour:>22.2}{spared:>16.2}{hours:>8.1}{kept:>8.2}{read:>8}"); }

    // What an hour's pay was worth in hours of rest: in 1750, 1904, 1950 and 2002 by the reckoning at the head
    // of wants.toml. No budget says it for 1800, 1850 and 2020; those three are guesses that lie between.
    let pay = [(1750.0, 3.0), (1800.0, 3.3), (1850.0, 2.8), (1904.0, 1.64), (1950.0, 0.41), (2002.0, 0.15), (2020.0, 0.12)];
    let tell = [(1750.0, "2,700"), (1800.0, "3,200"), (1856.0, "3,185"), (1873.0, "2,750"), (1900.0, "2,650"), (1930.0, "2,250"), (1950.0, "2,050"), (1980.0, "1,700"), (2000.0, "1,600"), (2019.0, "1,545")];
    let laws = |y: f64| (if y >= 1919.0 { Some(8.0) } else if y >= 1847.0 { Some(10.0) } else { None }, if y >= 1998.0 { Some(28.0) } else if y >= 1938.0 { Some(12.0) } else if y >= 1871.0 { Some(6.0) } else { None });
    let years = world.years_of_work(&pay, 1824.0, &tell.map(|t| (t.0, laws(t.0).0, laws(t.0).1)));
    println!("\nWhat becomes of the year of work where people may agree from 1824, the laws on the day and on holidays come in their");
    println!("years, and an hour's pay is worth what the budgets of 1750, 1904, 1950 and 2002 say (in 1800, 1850 and 2020 a guess);");
    println!("and the year of a man in full work as it was read. How far people bend (TOIL, REST_BENDS) was drawn from the last");
    println!("three of those years, so that the hours near 1900, 1950 and 2000 come out says little. Which days go, and when, does");
    println!("  {:<6}{:>8}{:>8}{:>8}{:>8}   days off: {:>8}{:>9}{:>11}{:>10}", "", "hours", "read", "days", "a day", "church", "Mondays", "Saturdays", "holidays");
    for ((y, read), now) in tell.iter().zip(years) {
        println!("  {y:<6.0}{:>8.0}{read:>8}{:>8.0}{:>8.1}             {:>8.0}{:>9.0}{:>11.0}{:>10.0}", now.all(), now.days(), now.hours, now.church, now.mondays, now.saturdays, now.holidays);
    }
}
