//! How long it takes until things that pay only together stand, in a made-up country: `works::together` with each of
//! the rules switched on by itself.

use super::Command;
use super::args::Args;
use base::*;
use world::works::together::{Came, NAMES, Trial, live};

pub(crate) const TOGETHER: Command = Command {
    name: "together",
    short: "a made-up country where coal, ore and a furnace pay only together: how long until all three stand",
    help: "
iso-run together: coal, ore and a furnace, each of which does not pay by itself at the prices of its day, and
many kinds of luck. It is lived with none of the rules, with each by itself, and with all: a founder makes for himself what is
dear; one in so many sees far; everybody is wrong in a way of his own; all are wrong together; everybody hears what came of the works of others,
beside what their founders' sums had said.

  iso-run together
  iso-run together --short 0.35 --coin 4000 --errors 0.05,0.1,0.15,0.2,0.3

  --lucks N        so many kinds of luck (default 100)
  --years N        so many years at most (default 100)
  --short X        how far each falls short of paying by itself, as a part of its price (default 0.25)
  --coin X         pounds that the families have put by together (default 10000)
  --looks X        how often in a year somebody thinks of each of the three (default 1)
  --hears X        of all that somebody hears, the part that he has from those with works, where that is tried (default 0.9)
  --rush           instead: how many begin the same thing at once, and what is lost over all the years, where nobody hears of
                   others and where everybody does. With --short below nought each of the three pays by itself, and whoever comes first does well
  --errors LIST    instead: only errors of one's own, of each of these spreads
  --given KEY=VALUE  changes a given number, such as judging::HOPES_DIFFER or works::given::SEES_FAR
",
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
    let lucks: u64 = args.number("lucks", 100)?;
    let plain = Trial { years: args.number("years", 100usize)?.max(1), short: args.number("short", 0.25)?, coin: args.number("coin", 10_000.0)?, looks: args.number("looks", 1.0)?, ..Trial::default() };
    let errors: Option<Vec<f64>> = args.text("errors")?.map(|list| list.split(',').map(|x| x.trim().parse().map_err(|_| format!("--errors {list}: numbers with commas between them"))).collect()).transpose()?;
    let (hears, rush) = (args.number("hears", 0.9)?, args.flag("rush"));
    let givens = super::setup::givens(args)?;
    args.done()?;
    let differ = givens.get(&judging::HOPES_DIFFER);
    let far = givens.get(&world::works::SEES_FAR);
    let with = |spread: f64| { let mut g = givens.clone(); g.set(judging::HOPES_DIFFER.key, spread); g };
    if rush { return rushes(lucks, &plain, hears, &with(0.0), &with(differ)); }
    println!("Each falls {:.0} in 100 of its price short of paying by itself; {} kinds of luck, {} years at most", 100.0 * plain.short, lucks, plain.years);
    println!("{:<36}{:>7}{:>7}{:>7}{:>8}{:>9}{:>8}{:>8}{:>9}{:>9}{:>8}{:>7}", "", "a tenth", "half", "nine", "never", "founded", "against", "ruined", "lost", "stand at", "hopes", "first");
    println!("{:<36}{:>7}{:>7}{:>7}{:>8}{:>9}{:>8}{:>8}{:>9}{:>9}{:>8}{:>7}", "", "by year", "", "tenths", "of 100", "", "", "", "pounds", "the end", "then", "");
    let cases: Vec<(String, Trial, Givens)> = match errors {
        Some(list) => list.into_iter().map(|e| (format!("each wrong by {:.0} in 100", 100.0 * e), plain.clone(), with(e))).collect(),
        None => vec![
            ("nobody is ever wrong".into(), plain.clone(), with(0.0)),
            ("makes for himself what is dear".into(), Trial { itself: 2, ..plain.clone() }, with(0.0)),
            (format!("{} looks in 100 see far", short(100.0 * far)), Trial { far, ..plain.clone() }, with(0.0)),
            (format!("each wrong by {:.0} in 100", 100.0 * differ), plain.clone(), with(differ)),
            ("  and hears what came of others".into(), Trial { hears, ..plain.clone() }, with(differ)),
            ("nobody wrong, and hears of others".into(), Trial { hears, ..plain.clone() }, with(0.0)),
            (format!("all wrong together by {:.0} in 100", 100.0 * differ), Trial { mood: differ, ..plain.clone() }, with(0.0)),
            ("himself, far sight and errors".into(), Trial { itself: 2, far, ..plain.clone() }, with(differ)),
            ("  and hears what came of others".into(), Trial { itself: 2, far, hears, ..plain.clone() }, with(differ)),
        ],
    };
    for (name, trial, givens) in cases {
        let came: Vec<Came> = (0..lucks).map(|n| live(&givens, &trial, Chance::new(n + 1))).collect();
        line(&name, &came);
    }
    Ok(())
}

/// How many do the same at once, and what comes of it.
fn rushes(lucks: u64, plain: &Trial, hears: f64, sober: &Givens, wrong: &Givens) -> Result<(), String> {
    println!("Each falls {:.0} in 100 of its price short of paying by itself; {lucks} kinds of luck, {} years", 100.0 * plain.short, plain.years);
    println!("{:<36}{:>9}{:>9}{:>9}{:>10}{:>10}{:>10}{:>10}{:>9}", "", "founded", "at once", "nine", "lost", "nine", "heard at", "at the", "turns");
    println!("{:<36}{:>9}{:>9}{:>9}{:>10}{:>10}{:>10}{:>10}{:>9}", "", "in all", "3 years", "tenths", "pounds", "tenths", "most", "least", "");
    for (name, givens, hears) in [("nobody is ever wrong", sober, 0.0), ("  and hears what came of others", sober, hears), ("each wrong in his own way", wrong, 0.0), ("  and hears what came of others", wrong, hears)] {
        let trial = Trial { hears, ..plain.clone() };
        let came: Vec<Came> = (0..lucks).map(|n| live(givens, &trial, Chance::new(n + 1))).collect();
        let sorted = |f: &dyn Fn(&Came) -> f64| { let mut v: Vec<f64> = came.iter().map(f).collect(); v.sort_by(f64::total_cmp); v };
        let at = |v: &[f64], part: f64| v[((v.len() - 1) as f64 * part).round() as usize];
        let figures: [&dyn Fn(&Came) -> f64; 6] = [&|c| c.ever.iter().sum::<u32>() as f64, &|c| c.rush as f64, &|c| c.lost_ever, &|c| c.heard[0], &|c| c.heard[1], &|c| c.turns as f64];
        let [ever, rush, lost, most, least, turns] = figures.map(sorted);
        println!("{name:<36}{:>9.0}{:>9.0}{:>9.0}{:>10.0}{:>10.0}{:>10.3}{:>10.3}{:>9.0}", at(&ever, 0.5), at(&rush, 0.5), at(&rush, 0.9), at(&lost, 0.5), at(&lost, 0.9), at(&most, 0.5), at(&least, 0.5), at(&turns, 0.5));
    }
    Ok(())
}

fn short(x: f64) -> String { if (x - x.round()).abs() < 1e-9 { format!("{x:.0}") } else { format!("{x:.1}") } }

fn line(name: &str, came: &[Came]) {
    let mut years: Vec<usize> = came.iter().map(|c| c.all.unwrap_or(usize::MAX)).collect();
    years.sort_unstable();
    let at = |part: f64| match years[((years.len() - 1) as f64 * part).round() as usize] { usize::MAX => "-".to_string(), y => y.to_string() };
    let n = came.len() as f64;
    let mean = |x: &dyn Fn(&Came) -> f64| came.iter().map(x).sum::<f64>() / n;
    // Which of the three was the first to stand, where any did.
    let mut first = [0; 3];
    for c in came { if let Some(g) = (0..3).filter(|g| c.each[*g].is_some()).min_by_key(|g| c.each[*g]) { first[g] += 1; } }
    let first = (0..3).max_by_key(|g| first[*g]).filter(|g| first[*g] > 0).map_or("-", |g| NAMES[g]);
    println!(
        "{name:<36}{:>7}{:>7}{:>7}{:>8.0}{:>9.1}{:>8.1}{:>8.1}{:>9.0}{:>9.0}{:>8.2}{first:>7}",
        at(0.1), at(0.5), at(0.9), 100.0 * came.iter().filter(|c| c.all.is_none()).count() as f64 / n, mean(&|c| c.founded as f64), mean(&|c| c.against as f64), mean(&|c| c.ruined as f64), mean(&|c| c.lost),
        100.0 * came.iter().filter(|c| c.at_the_end).count() as f64 / n, mean(&|c| c.hopes)
    );
}
