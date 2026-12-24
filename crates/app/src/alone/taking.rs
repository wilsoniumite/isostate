//! How a new thing gets about, tried alone: a made-up country of eighty-four counties, each with
//! a few works of all sizes, and one machine that takes a part of their hands' work. No planet and
//! no facts. Ideas travel and works take to them by the same rules as in the game
//! (`knowing::spread`, `cost::pace`), so that the long S can be laid beside those that were counted.

use super::Command;
use super::args::Args;
use base::*;
use world::taking::{Gain, draws, pace_with, takes_to_it};

pub(crate) const TAKING: Command = Command {
    name: "taking",
    short: "tries alone how a new machine gets about, by town and by size of works",
    help: "
iso-run taking: 84 counties 45 km apart, each with works of a few hands and of a few hundred. A
machine is thought of in one of them. Prices are in hours of common work.

  iso-run taking
  iso-run taking --price 60000 --wages 0.01 --years 200

  --years N        how long (default 120)
  --every N        prints every Nth year (default 10)
  --works N        in each county (default 12)
  --price X        what one machine costs, in hours of work (default 9000)
  --does X         hours of hands' work that it does in one of its own (default 4)
  --minds X        hours of hands with it in one of its own (default 0.5)
  --lasts X        years (default 20)
  --part X         of the hands' hours in a works, those that it could do (default 0.5)
  --wages X        by how much hands get dearer beside the machine in a year (default 0.005)
  --news X         by how much word gets about faster in a year (default 0.004: 1.6 times as fast after
                   150 years and 1.8 after 200, where a region that opens in 1900 has 1.5 and one of 1950 has
                   2.0, by its letters and papers: `Board::word`)
  --luck N         another run of luck
  --given KEY=VALUE  changes a given number, such as cost::given::TAKES_UP
",
    run: try_it,
};

const WIDE: usize = 12;
const TALL: usize = 7;
const APART_KM: f64 = 45.0;
/// Hours that hands and machines work in a year.
const YEAR: f64 = 2800.0;
const SIZES: [&str; 3] = ["small", "middling", "large"];

struct Works { county: usize, hands: f64, uses: bool }

fn try_it(args: &mut Args) -> Result<(), String> {
    let years = args.number("years", 120usize)?.max(2);
    let every = args.number("every", 10usize)?.max(1);
    let many = args.number("works", 12usize)?.max(1);
    let price: f64 = args.number("price", 9000.0)?;
    let does: f64 = args.number("does", 4.0)?;
    let minds: f64 = args.number("minds", 0.5)?;
    let lasts: f64 = args.number("lasts", 20.0)?;
    let part: f64 = args.number("part", 0.5)?;
    let dearer: f64 = args.number("wages", 0.005)?;
    let faster: f64 = args.number("news", 0.004)?;
    let luck = Chance::new(args.number("luck", 1u64)?);
    let givens = super::setup::givens(args)?;
    args.done()?;
    let all = world::all_givens();
    let given = |key: &str| all.iter().find(|g| g.key == key).map_or(0.0, |g| givens.get(g));
    let waiting = given("cost::given::WAITING");
    let at_home = given("knowing::given::TALK_HOME").max(1e-6);
    let (passes, trade, road, visit, slow) = (given("knowing::given::PASSES"), given("knowing::given::TALK_TRADE"), given("knowing::given::TALK_ROAD"), given("knowing::given::VISIT_HOURS"), given("knowing::given::UNSCHOOLED"));

    let counties = WIDE * TALL;
    let km = |a: usize, b: usize| {
        let (x, y) = ((a % WIDE) as f64 - (b % WIDE) as f64, (a / WIDE) as f64 - (b / WIDE) as f64);
        maths::sqrt(x * x + y * y) * APART_KM
    };
    // A cart goes four kilometres in an hour.
    let near = |a: usize, b: usize| maths::exp(-km(a, b) / 4.0 / visit);
    let mut works: Vec<Works> = (0..counties * many)
        .map(|n| {
            let hands = luck.who(key_of("works").and(n as u64)).why("hands").around(12.0, 1.3).clamp(1.0, 2000.0);
            Works { county: n % counties, hands, uses: false }
        })
        .collect();
    let gain = |hands: f64, year: usize| {
        let wage = maths::exp(dearer * year as f64);
        let hours = hands * part * YEAR;
        let machines = (hours / (does * YEAR)).ceil().max(1.0);
        let laid_out = price * machines * (waiting + 1.0 / lasts);
        // What a works owns is about what its hands earn in half a year, and machines are bought one
        // by one.
        Gain::of(&givens, hours * wage, hours / does * minds * wage + laid_out, laid_out, price / (hands * YEAR * 0.5 * wage))
    };
    let mut knows = vec![false; counties];
    let first = counties / 2 + WIDE / 2;
    knows[first] = true;
    let size = |hands: f64| if hands < 20.0 { 0 } else if hands < 100.0 { 1 } else { 2 };
    let mut lines: Vec<[f64; 5]> = Vec::new();
    println!("{:>5} {:>8} {:>8} {:>8} {:>8} {:>8}    of all works, by number", "year", "know", "all", SIZES[2], SIZES[1], SIZES[0]);
    for year in 0..years {
        let news = 1.0 + faster * year as f64;
        // What the largest works of a county would have of it is what a seller goes by.
        let best: Vec<f64> = (0..counties).map(|c| works.iter().filter(|w| w.county == c).map(|w| gain(w.hands, year).pays).fold(0.0, f64::max)).collect();
        let hears: Vec<usize> = (0..counties)
            .filter(|c| !knows[*c])
            .filter(|c| {
                let trades: Vec<f64> = (0..counties).map(|o| if o == *c { 0.0 } else { maths::exp(-km(*c, o) / 90.0) }).collect();
                let whole: f64 = trades.iter().sum();
                let talk = |o: usize| trade * 0.4 * trades[o] / whole + road * near(*c, o);
                let others = (0..counties).filter(|o| *o != *c);
                // Whoever hears more from afar hears less from next door (`knowing::hearing`).
                let all: f64 = others.clone().map(talk).sum();
                let talk = others.filter(|o| knows[*o]).map(talk).sum::<f64>() / (1.0 + all / at_home);
                let a_year = passes * draws(&givens, Some(best[*c])) * talk * maths::lerp(slow, 1.0, 0.5) * news;
                luck.who(key_of("county").and(*c as u64)).why("hears").nth(year as i64).happens(1.0 - maths::exp(-a_year))
            })
            .collect();
        for c in hears {
            knows[c] = true;
            // The first is one whom it pays.
            let here: Vec<usize> = (0..works.len()).filter(|n| works[*n].county == c && gain(works[*n].hands, year).pays >= 1.0).collect();
            let weights: Vec<f64> = here.iter().map(|n| maths::sqrt(works[*n].hands)).collect();
            if let Some(k) = luck.who(key_of("first").and(c as u64)).pick(&weights) { works[here[k]].uses = true; }
        }
        // Of all of whom one hears, those at home count as much as all their talk, and the others by theirs.
        let hears = |a: usize, b: usize| if a == b { at_home } else { trade * 0.4 * maths::exp(-km(a, b) / 90.0) / (0..counties).filter(|o| *o != a).map(|o| maths::exp(-km(a, o) / 90.0)).sum::<f64>() + road * near(a, b) };
        let of: Vec<Vec<f64>> = (0..counties).map(|a| (0..counties).map(|b| hears(a, b)).collect()).collect();
        let seen: Vec<f64> = (0..counties)
            .map(|c| {
                let (does, could) = works.iter().filter(|w| knows[w.county]).fold((0.0, 0.0), |a, w| {
                    let n = of[c][w.county] * w.hands;
                    (a.0 + if w.uses { n } else { 0.0 }, a.1 + n)
                });
                if could > 0.0 { does / could } else { 0.0 }
            })
            .collect();
        for (n, w) in works.iter_mut().enumerate().filter(|(_, w)| !w.uses && knows[w.county]) {
            let pace = pace_with(&givens, news, gain(w.hands, year));
            w.uses = luck.who(key_of("takes").and(n as u64)).nth(year as i64).happens(takes_to_it(&givens, pace, seen[w.county], 1.0));
        }
        let share = |of: &dyn Fn(&Works) -> bool, much: &dyn Fn(&Works) -> f64| {
            let (does, could) = works.iter().filter(|w| of(w)).fold((0.0, 0.0), |a, w| (a.0 + if w.uses { much(w) } else { 0.0 }, a.1 + much(w)));
            if could > 0.0 { does / could } else { 0.0 }
        };
        let hands = |w: &Works| w.hands;
        let row = [
            knows.iter().filter(|k| **k).count() as f64 / counties as f64,
            share(&|_| true, &hands),
            share(&|w| size(w.hands) == 2, &hands),
            share(&|w| size(w.hands) == 1, &hands),
            share(&|w| size(w.hands) == 0, &hands),
        ];
        if year % every == 0 || year + 1 == years {
            let cells: String = row.iter().map(|x| format!(" {:>7.0}%", x * 100.0)).collect();
            println!("{year:>5}{cells}    {:>4.0}%", share(&|_| true, &|_| 1.0) * 100.0);
        }
        lines.push(row);
    }
    println!("\nYears until a tenth, half and nine tenths of all there are, and where it stands at the end");
    for (n, name) in ["counties that know", "all work", "in large works", "in middling works", "in small works"].iter().enumerate() {
        let when = |x: f64| lines.iter().position(|l| l[n] >= x).map_or("never".to_string(), |y| y.to_string());
        println!("  {name:<20} {:>6} {:>6} {:>6}   {:.0}%", when(0.1), when(0.5), when(0.9), lines[lines.len() - 1][n] * 100.0);
    }
    for (hands, name) in [(5.0, "five"), (20.0, "twenty"), (60.0, "sixty"), (300.0, "three hundred")] {
        let (then, now) = (gain(hands, 0), gain(hands, years - 1));
        println!("  for {name} hands it pays {:.2} times over at first and {:.2} at the end; the S is {:.2} and {:.2} a year steep", then.pays, now.pays, pace_with(&givens, 1.0, then), pace_with(&givens, 1.0 + faster * years as f64, now));
    }
    println!("\nWhat was counted (comparison/reading/ideas.md), in years from the first");
    for (name, years) in COUNTED { println!("  {name:<66} {years}"); }
    Ok(())
}

const COUNTED: [(&str, &str); 10] = [
    ("counties with a Newcomen engine, of 30 that came to four or more", "8 half, 52 nine tenths"),
    ("counties with an engine of Watt's, of 14", "1, 3, 14"),
    ("counties that never had four of Newcomen's engines", "54 of 84"),
    ("mule, of machine spindles in Britain", "9, 17, 32"),
    ("power loom, of cotton cloth in Britain", "20, 31, 43"),
    ("electric motors, of driving power in works of the United States", "17, 34"),
    ("hybrid corn, of acres in the United States", "12, 18, 30"),
    ("tractors, of draught power in the United States", "9, 24, 43"),
    ("threshing machines on German farms, in 1882, 1895 and 1907", "large 47, 81, 99%, small 3, 12, 29%"),
    ("steam in works of the United States in 1880", "20% of the works, 51% of the hands"),
];
