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
iso-run schooling: lives a region and prints two tables, a line for each month. The first has the
three levels of school: months of one pupil that were sold in thirty days, that were asked for and not
to be had, and what one cost. The second has every trade that asks for some years at school: those who
live by it, those who are learning it, and the hours a day for which it was hired.

  iso-run schooling --quick --number 7 --cut 120,160 --before 0 --years 3
  iso-run schooling --quick --number 7 --cut 120,160 --before 0 --years 8 --every 365 --edits act.toml --towns

  --years N           lives so many years (default 3)
  --every N           a line for every so many days (default 30)
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
  --towns             at the end: every town, and who gives lessons there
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
        if n % every == 0 || n == years * calendar::DAYS_IN_YEAR { rows.push(Row::of(&world, facts)); }
    }
    println!("\nLessons in thirty days: sold, asked for in vain, and pounds for one; benches that give them; students; the part of the town children who have a place that all pay for.");
    println!("{:<11}{:>8} {}{:>9}{:>9}{:>8}{:>7}", "", "people", LEVELS.map(|l| format!("{l:>15} sold{:>8}{:>9}", "in vain", "pounds")).join(""), "benches", "students", "places", "read%");
    for r in &rows {
        let lessons: String = r.lessons.iter().map(|l| format!("{:>20.0}{:>8.0}{:>9}", l[0], l[1], if l[0] > 0.0 { format!("{:.4}", l[2] / l[0]) } else { "-".to_string() })).collect();
        println!("{:<11}{:>8.0} {}{:>9}{:>9}{:>8.2}{:>7.1}", written(r.day), r.people, lessons, r.benches, r.students, r.places, 100.0 * r.read);
    }
    println!("\nThose who live by a trade that asks for school / those who are learning it / hours a day for which it was hired");
    println!("{:<11}{}", "", learned.iter().map(|t| format!("{:>21}", facts.trades[*t].name)).collect::<String>());
    for r in &rows {
        println!("{:<11}{}", written(r.day), learned.iter().map(|t| { let x = r.trades.get(t).copied().unwrap_or_default(); format!("{:>21}", format!("{:.0}/{:.0}/{:.0}", x[0], x[1], x[2])) }).collect::<String>());
    }
    if towns { by_town(&world, facts); }
    Ok(())
}

/// A region on one evening.
struct Row {
    day: Day,
    people: f64,
    lessons: [[f64; 3]; 3],
    benches: usize,
    students: u32,
    places: f64,
    read: f64,
    trades: BTreeMap<TradeId, [f64; 3]>,
}

impl Row {
    fn of(world: &World, facts: &Catalogue) -> Row {
        let board = world.board();
        let mut r = Row { day: world.today(), people: 0.0, lessons: [[0.0; 3]; 3], benches: 0, students: 0, places: 0.0, read: 0.0, trades: BTreeMap::new() };
        for (n, name) in LEVELS.iter().enumerate() {
            let Some(good) = facts.good(name) else { continue };
            for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
                let line = &board.wares[(town, facts.ware(Ware::Good(good)))];
                let sold = line.sold.to_f64();
                r.lessons[n][0] += sold;
                r.lessons[n][1] += line.lacking().to_f64();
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
            if town.index() < board.wares.rows() {
                for (t, _) in facts.trades.iter() { r.trades.entry(t).or_default()[2] += board.wares[(town, facts.ware(Ware::Hours(t)))].sold.to_f64() * 7.0 / 30.0; }
            }
        }
        r.read /= r.people.max(1.0);
        r.places /= r.people.max(1.0);
        for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
            if let Some(t) = g.trade { r.trades.entry(t).or_default()[0] += (g.women + g.men) as f64; }
            for (name, n) in world.thinks(Party::Group(id)) {
                if let Some(t) = name.strip_prefix("learns.").and_then(|t| facts.trade(t)) { r.trades.entry(t).or_default()[1] += n; }
                r.benches += (name == "makes.schooling") as usize;
            }
        }
        r
    }
}

/// Every town, and who gives lessons there.
fn by_town(world: &World, facts: &Catalogue) {
    let board = world.board();
    println!("\nTowns: lessons of the first kind sold and asked for in vain in thirty days, the part that can read, and who gives them (how many people, hours a week)");
    for (town, line) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
        let ware = facts.good(LEVELS[0]).map(|g| &board.wares[(town, facts.ware(Ware::Good(g)))]);
        let (sold, vain) = ware.map_or((0.0, 0.0), |w| (w.sold.to_f64(), w.lacking().to_f64()));
        print!("  {:<16}{:>7} people {:>7.0} sold {:>7.0} in vain {:>5.1}% read", line.name, line.everybody(), sold, vain, 100.0 * board.living.get(town).map_or(0.0, |l| l.schooled as f64));
        for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none() && g.town == town) {
            for (_, hours) in world.thinks(Party::Group(id)).into_iter().filter(|x| x.0 == "makes.schooling") {
                print!("; {} {} ({hours:.0} h)", g.women + g.men, g.trade.map_or(format!("{:?}", g.lives_on).to_lowercase(), |t| facts.trades[t].name.clone()));
            }
        }
        println!();
    }
}
