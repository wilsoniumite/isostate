//! School and what hangs on it, month by month: lessons that were sold and lessons asked for in vain,
//! who teaches, who learns which of the learned trades, who studies, and how many can read.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run::{begin, tell, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use facts::{Catalogue, Ware};
use std::collections::BTreeMap;
use world::World;

pub(crate) const SCHOOLING: Command = Command {
    name: "schooling",
    short: "lessons sold and asked for in vain, who teaches, who learns a learned trade, who can read",
    help: concat!(
        "
iso-run schooling: lives a region and prints four tables, a line for each month. The first has the
three levels of school: months of one pupil that were sold in thirty days, that were asked for and not
to be had, and what one cost. The second has every trade that asks for some years at school: those who
live by it, those of them who are at work, and those who are learning it. The third has what parents
mean to buy, whether or not they ask for it, and what they could give. The fourth has the study that
somebody pays for.

  iso-run schooling --quick --number 7 --cut 120,160 --before 0 --years 3
  iso-run schooling --quick --number 7 --cut 120,160 --before 0 --years 8 --every 365 --edits act.toml --towns

  --years N           lives so many years (default 3)
  --every N           a line for every so many days (default 30)
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
  --towns             at the end: every town, and who gives lessons there; and every works that would keep
                      an engineer
  --trade NAME        with each line: every group that lives by this trade, and what it does
  --news X            tells what happened, from this weight up, on the way
",
        setup_help!()
    ),
    run,
};

const LEVELS: [&str; 3] = ["schooling", "high_schooling", "study"];

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let years: i32 = args.number("years", 3)?;
    let every: i32 = args.number("every", 30)?.max(1);
    let edits = Edits::from(args)?;
    let towns = args.flag("towns");
    let trade = args.text("trade")?.map(|t| setup.facts.trade(&t).ok_or_else(|| format!("there is no trade \"{t}\""))).transpose()?;
    let news: Option<f32> = args.text("news")?.map(|t| t.parse().map_err(|_| format!("--news takes a number, and not {t}"))).transpose()?;
    args.done()?;
    let facts = &setup.facts;
    let learned: Vec<TradeId> = facts.trades.iter().filter(|(_, t)| t.school_years >= 2.0).map(|(id, _)| id).collect();
    let mut world = begin(&setup)?;
    let mut rows = vec![Row::of(&world, facts)];
    for n in 1..=years * calendar::DAYS_IN_YEAR {
        let due = edits.on(world.today() + 1, &world);
        let done = world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        if let Some(least) = news { tell(&done.happenings, least, &setup, world.board()); }
        if n % every == 0 || n == years * calendar::DAYS_IN_YEAR {
            rows.push(Row::of(&world, facts));
            if let Some(t) = trade { who(&world, t); }
        }
    }
    println!("\nLessons in thirty days: sold, asked for in vain, and pounds for one; benches that give them; students; the part of the town children who have a place that all pay for.");
    println!("{:<11}{:>8} {}{:>9}{:>9}{:>8}{:>7}", "", "people", LEVELS.map(|l| format!("{l:>15} sold{:>8}{:>9}", "in vain", "pounds")).join(""), "benches", "students", "places", "read%");
    for r in &rows {
        let lessons: String = r.lessons.iter().map(|l| format!("{:>20.0}{:>8.0}{:>9}", l[0], l[1], if l[0] > 0.0 { format!("{:.4}", l[2] / l[0]) } else { "-".to_string() })).collect();
        println!("{:<11}{:>8.0} {}{:>9}{:>9}{:>8.2}{:>7.1}", written(r.day), r.people, lessons, r.benches, r.students, r.places, 100.0 * r.read);
    }
    println!("\nThose who live by a trade that asks for school / those of them who are at work, for hire or at a bench / those who are learning it");
    println!("{:<11}{}", "", learned.iter().map(|t| format!("{:>21}", facts.trades[*t].name)).collect::<String>());
    for r in &rows {
        println!("{:<11}{}", written(r.day), learned.iter().map(|t| { let x = r.trades.get(t).copied().unwrap_or_default(); format!("{:>21}", format!("{:.0}/{:.0}/{:.0}", x[0], x[1], x[2])) }).collect::<String>());
    }
    println!("\nWhat parents would buy in thirty days, first and high school: months that their children should have, those of them in families that have nothing to give for it, those in families that have only the bread of the next weeks in the purse, and the pounds that the others would give for one");
    for r in &rows { println!("{:<11}{}", written(r.day), r.asks.map(|a| format!("{:>10.0}{:>10.0}{:>10.0}{:>10}", a[0], a[1], a[2], if a[0] > a[1] + a[2] { format!("{:.4}", a[3] / (a[0] - a[1] - a[2])) } else { "-".to_string() })).join("   ")); }
    println!("\nStudy that somebody pays for: works that would keep an engineer, hours a day that they want of them and have, and hours a day of scholars in rich houses");
    for r in &rows { println!("{:<11}{:>8.0}{:>10.1}{:>10.1}{:>10.1}", written(r.day), r.study[0], r.study[1], r.study[2], r.study[3]); }
    if towns { by_town(&world, facts); }
    Ok(())
}

/// A region on one evening.
struct Row {
    day: Day,
    people: f64,
    lessons: [[f64; 3]; 3],
    /// Of the two levels that parents buy: months that they mean their children to have in thirty days, those in
    /// families that can give nothing for it, those in families without coin for it, and what the others would
    /// give for theirs.
    asks: [[f64; 4]; 2],
    benches: usize,
    students: u32,
    places: f64,
    read: f64,
    /// Works that mean to keep somebody to study their work, the hours a day they want and have of them, and
    /// those of scholars in rich houses.
    study: [f64; 4],
    trades: BTreeMap<TradeId, [f64; 3]>,
}

impl Row {
    fn of(world: &World, facts: &Catalogue) -> Row {
        let board = world.board();
        let mut r = Row { day: world.today(), people: 0.0, lessons: [[0.0; 3]; 3], asks: [[0.0; 4]; 2], benches: 0, students: 0, places: 0.0, read: 0.0, study: [0.0; 4], trades: BTreeMap::new() };
        for (n, name) in LEVELS.iter().enumerate() {
            let Some(good) = facts.good(name) else { continue };
            for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
                let line = &board.wares[(town, facts.ware(Ware::Good(good)))];
                let sold = line.sold.to_f64().0;
                r.lessons[n][0] += sold;
                r.lessons[n][1] += line.lacking().to_f64().0;
                r.lessons[n][2] += sold * line.going.or(line.slow).map_or(0.0, |p| p.to_f64());
            }
        }
        for (town, line) in board.towns_alive() {
            let heads = line.everybody() as f64;
            r.people += heads;
            if let Some(l) = board.living.get(town) {
                r.read += l.schooled as f64 * heads;
                r.students += l.students;
            }
            r.places += board.councils.get(town).map_or(0.0, |c| c.schools as f64) * heads;
        }
        r.read /= r.people.max(1.0);
        r.places /= r.people.max(1.0);
        for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
            if let Some(t) = g.trade {
                let row = r.trades.entry(t).or_default();
                (row[0], row[1]) = (row[0] + (g.women + g.men) as f64, row[1] + g.at_work as f64);
            }
            let thinks = world.thinks(Party::Group(id));
            let of = |name: &str| thinks.iter().find(|x| x.0 == name).map_or(0.0, |x| x.1);
            for (a, level) in r.asks.iter_mut().zip(["first", "high"]) {
                let [year, gives, coin] = ["asks", "gives", "coin"].map(|x| of(&format!("school.{level}.{x}")));
                let months = year / rate::MONTHS_IN_YEAR;
                a[0] += months;
                if gives <= 0.0 { a[1] += months; } else if coin <= 0.0 { a[2] += months; } else { a[3] += months * gives; }
            }
            for (name, n) in thinks {
                if let Some(t) = name.strip_prefix("learns.").and_then(|t| facts.trade(t)) { r.trades.entry(t).or_default()[2] += n; }
                r.benches += (name == "makes.schooling") as usize;
                if name == "keeps.scholars" { r.study[3] += n; }
            }
        }
        for (id, _) in board.works.iter().filter(|(_, w)| w.hands > 0.0) {
            for (name, n) in world.thinks(Party::Works(id)) {
                match name.as_str() {
                    "studies.wants" => (r.study[0], r.study[1]) = (r.study[0] + 1.0, r.study[1] + n),
                    "studies.has" => r.study[2] += n,
                    _ => {}
                }
            }
        }
        r
    }
}

/// Every group that lives by a trade: how many, how many of them are at work, what they make at a bench, for
/// how many hours a week and what an hour of it brings, and what a head has in a year.
fn who(world: &World, trade: TradeId) {
    let board = world.board();
    for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none() && g.trade == Some(trade)) {
        let thinks = world.thinks(Party::Group(id));
        let of = |name: &str| thinks.iter().find(|x| x.0 == name).map_or(0.0, |x| x.1);
        let makes = thinks.iter().find_map(|x| x.0.strip_prefix("makes.")).unwrap_or("nothing");
        println!(
            "    {} G{} in {}, born {}: {} grown and {} children, {} at work and {} looking, {:.1} years of school, skill {:.2}; at the bench {makes}, {:.0} h at {:.5}; the trade pays {:.5}; {:.2} pounds a head",
            written(world.today()), id.0, board.towns.get(g.town).map_or("", |t| t.name.as_str()), g.born, g.women + g.men, g.children, g.at_work, g.looking, g.school_years, g.skill, of("bench.hours"), of("bench.an_hour"), of("hour"), g.income.iter().map(|x| x.0).sum::<f32>()
        );
    }
}

/// Every town, and who gives lessons there.
fn by_town(world: &World, facts: &Catalogue) {
    let board = world.board();
    println!("\nTowns: lessons of the first kind sold and asked for in vain in thirty days, the part that can read, and who gives them (how many people, hours a week)");
    for (town, line) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
        let ware = facts.good(LEVELS[0]).map(|g| &board.wares[(town, facts.ware(Ware::Good(g)))]);
        let (sold, vain) = ware.map_or((0.0, 0.0), |w| (w.sold.to_f64().0, w.lacking().to_f64().0));
        print!("  {:<16}{:>7} people {:>7.0} sold {:>7.0} in vain {:>5.1}% read", line.name, line.everybody(), sold, vain, 100.0 * board.living.get(town).map_or(0.0, |l| l.schooled as f64));
        for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none() && g.town == town) {
            for (_, hours) in world.thinks(Party::Group(id)).into_iter().filter(|x| x.0 == "makes.schooling") {
                print!("; {} {} ({hours:.0} h)", g.women + g.men, g.trade.map_or(format!("{:?}", g.lives_on).to_lowercase(), |t| facts.trades[t].name.clone()));
            }
        }
        println!();
    }
    println!("\nWorks that would keep somebody to study their work: hours a day that they want and have");
    for (id, w) in board.works.iter().filter(|(_, w)| w.hands > 0.0) {
        let thinks = world.thinks(Party::Works(id));
        let of = |name: &str| thinks.iter().find(|x| x.0 == name).map(|x| x.1);
        let Some(wants) = of("studies.wants") else { continue };
        let makes = w.makes.first().map_or("", |m| facts.recipes[m.recipe].name.as_str());
        println!("  W{} {} in {}, {:.0} hands, {makes}: {wants:.1} and {:.1}", id.0, w.name, board.towns.get(w.town).map_or("", |t| t.name.as_str()), w.hands, of("studies.has").unwrap_or(0.0));
    }
}
