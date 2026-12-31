//! Who is born, who marries and when, what people die of, and who comes and goes, year by year.

use super::Command;
use super::edits::Edits;
use super::run;
use super::setup::{Setup, setup_help};
use crate::pace::now;
use base::*;
use board::{DIES_OF, LivingLine, TURNS};
use world::World;

pub(crate) const LIVES: Command = Command {
    name: "lives",
    short: "who is born, who marries when, what people die of, who came and who went home",
    help: concat!(
        "
iso-run lives: lives a region and prints three tables, a line for each year: homes and children,
deaths by their cause, and comings and goings. All of it for a thousand people in a year, but
where it says something else.

  iso-run lives --quick --number 7 --cut 120,160 --before 0 --years 12
  iso-run lives --quick --number 7 --cut 120,160 --before 0 --years 3 --town 0 --edits a.toml

  --years N           lives so many years (default 5)
  --town N            only one town, by its number
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let years: i32 = args.number("years", 5)?;
        let town: Option<u32> = args.text("town")?.map(|t| t.parse().map_err(|_| format!("--town takes a number, and not {t}"))).transpose()?;
        let edits = Edits::from(args)?;
        args.done()?;
        let mut world = run::begin(&setup)?;
        let begun = now();
        let mut lines = Vec::new();
        for _ in 0..years {
            let mut hungry = 0.0;
            for n in 0..calendar::DAYS_IN_YEAR {
                let due = edits.on(world.today(), &world);
                world.day(&due).map_err(|why| format!("It stopped on day {}: {:?} {:?}", why.day.0, why.faults.first(), why.others.first()))?;
                if n % 30 == 0 { hungry += lines_of(&world, town).map(|l| l.hungry as f64).sum::<f64>() / 13.0; }
            }
            // The year that has just gone by, whichever it was that the game began in.
            let year = (world.today() - calendar::DAYS_IN_YEAR / 2).year();
            eprintln!("    {year} in {:.1} s", begun.elapsed().as_secs_f64());
            lines.push(Year::of(&world, town, year, hungry));
        }
        tell(&lines);
        Ok(())
    },
};

fn lines_of(world: &World, town: Option<u32>) -> impl Iterator<Item = &LivingLine> {
    world.board().living.iter().filter(move |(t, _)| town.is_none_or(|n| t.0 == n)).map(|(_, l)| l)
}

/// One year of a region or a town. The turns and the dead are for a thousand people.
struct Year {
    year: i32,
    people: f64,
    turns: [f64; TURNS],
    dead_of: [f64; DIES_OF.len()],
    /// Share of the women who have a man, widows, age at marriage, readiness, children to a woman,
    /// the wish, what a child costs, those who plan, and what was put off.
    homes: [f64; 9],
    hungry: f64,
    lives_to: f64,
    away: f64,
}

impl Year {
    fn of(world: &World, town: Option<u32>, year: i32, hungry: f64) -> Year {
        let mut y = Year { year, people: 0.0, turns: [0.0; TURNS], dead_of: [0.0; DIES_OF.len()], homes: [0.0; 9], hungry, lives_to: 0.0, away: 0.0 };
        for l in lines_of(world, town) {
            let n: f64 = l.ages.iter().flatten().map(|n| *n as f64).sum();
            y.people += n;
            for (all, x) in y.turns.iter_mut().zip(l.in_a_year) { *all += x.to_f64().0; }
            for (all, x) in y.dead_of.iter_mut().zip(l.dead_of) { *all += x.to_f64().0; }
            let h = l.homes;
            for (all, x) in y.homes.iter_mut().zip([h.wed, h.widows, h.wed_at, h.ready, h.born, h.wish, h.child_costs, h.plans, h.put_off]) { *all += x as f64 * n; }
            y.lives_to += l.lives_to as f64 * n;
            y.away += h.away as f64;
        }
        let n = y.people.max(1.0);
        for x in y.turns.iter_mut().chain(&mut y.dead_of) { *x *= 1000.0 / n; }
        for x in y.homes.iter_mut().chain([&mut y.lives_to]) { *x /= n; }
        y
    }
}

fn tell(years: &[Year]) {
    println!("\nHomes and children. `wed` and `widows`: in 100 women from 20 to 45. `ready`: England about 1700 is 1. `each`: children to a woman, by this year.");
    println!("year    people hungry  born  wed%  widows%  weddings  at age  ready   each   wish  costs%  plan%  put off%  lives to");
    for y in years {
        let h = &y.homes;
        println!(
            "{} {:>9.0} {:>6.0} {:>5.1} {:>5.1} {:>8.1} {:>9.1} {:>7.1} {:>6.2} {:>6.2} {:>6.2} {:>7.1} {:>6.1} {:>9.1} {:>9.1}",
            y.year, y.people, y.hungry, y.turns[0], h[0] * 100.0, h[1] * 100.0, y.turns[8], h[2], h[3], h[4], h[5], h[6] * 100.0, h[7] * 100.0, h[8] * 100.0, y.lives_to
        );
    }
    println!("\nWhat they died of.");
    println!("year   died {}", DIES_OF.map(|d| format!("{d:>9}")).join(""));
    for y in years { println!("{} {:>6.1} {}", y.year, y.turns[1], y.dead_of.map(|d| format!("{d:>9.2}")).join("")); }
    println!("\nWho came and who went. Those who came home and those from the road are among those who came. `away for work`: people, on the last day.");
    println!("year    came  came home  by road  settlers    left  by ship  away for work");
    for y in years { println!("{} {:>7.1} {:>10.2} {:>8.2} {:>9.2} {:>7.1} {:>8.2} {:>14.0}", y.year, y.turns[2], y.turns[6], y.turns[7], y.turns[4], y.turns[3], y.turns[5], y.away); }
}
