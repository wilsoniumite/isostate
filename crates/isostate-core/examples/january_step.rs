//! A history played month by month, with two things written down: how long
//! each month and each year's end took by the clock, and how far the wage
//! steps into each month of the year (docs/designs/wheel.md, 21 December 2026).
//!
//! The first says how much of a year is a lump at its end. The second is a
//! ruler for what the year's end does to the economy: the step into January
//! crosses it, the other eleven do not, so a wage that steps further into
//! January than into any other month is stepped by what happens once a year.
//!
//!     cargo run --profile work -p isostate-core --example january_step -- \
//!         --seed 7 --start half --to 1900 --out DIR [--calm] [--series all]
//!
//! `--calm` plays with the weather off (`harvest.enabled`), since the year's
//! weather is drawn at the turn and is one honest cause of a step there.
//! `DIR/times.tsv` holds a row a year: its people, works and towns, each
//! month's seconds, the year's end's, and every step of the turn's timer
//! (turn_times.rs) by the clock. `DIR/series.tsv` holds a row a month of the
//! monthly series named (`--series all` for every one). The last lines printed
//! are the ruler, for the mean wage and the real wage.
#![allow(non_snake_case)]
use std::io::Write;
use std::time::Instant;

use isostate_core::params::Rules;
use isostate_core::{report, sim, turn_times};

/// The series kept when none are named.
const KEEP: [&str; 8] = ["pop", "wage", "real_wage", "cpi", "gdp_real", "firms", "ag_share", "ind_share"];

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { 0.5 * (v[n / 2 - 1] + v[n / 2]) }
}

/// The ruler for one monthly series: its steps in logs, those into January
/// (across a year's end) beside those into March to December. February is
/// left out of both, since it may give back what January took.
fn ruler(name: &str, x: &[f64]) {
    let (mut jan, mut feb, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    let (mut up, mut sq_jan, mut sq_all) = (0usize, 0.0, 0.0);
    for t in 1..x.len() {
        if !(x[t] > 0.0 && x[t - 1] > 0.0) {
            continue;
        }
        let d = (x[t] / x[t - 1]).ln();
        sq_all += d * d;
        match t % 12 {
            0 => {
                jan.push(d.abs());
                up += (d > 0.0) as usize;
                sq_jan += d * d;
            }
            1 => feb.push(d.abs()),
            _ => rest.push(d.abs()),
        }
    }
    let n = jan.len();
    println!(
        "{name}: the step into January {:.2}% (median size), into February {:.2}%, into March to December {:.2}%; up in {} of {n} Januaries; January holds {:.0}% of all its movement (an even month holds 8%)",
        median(&mut jan) * 100.0,
        median(&mut feb) * 100.0,
        median(&mut rest) * 100.0,
        up,
        100.0 * sq_jan / sq_all.max(1e-300),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    // the timer on, its lines kept off stderr: the table holds them
    if std::env::var("ISOSTATE_TURN_TIMES").is_err() {
        // SAFETY: set before any other thread is started
        unsafe { std::env::set_var("ISOSTATE_TURN_TIMES", "quiet") };
    }
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let to: i64 = arg("--to").map_or(1900, |s| s.parse().expect("a year"));
    let out = std::path::PathBuf::from(arg("--out").expect("--out DIR"));
    std::fs::create_dir_all(&out).expect("the folder");
    let mut P = report::params(seed, &start, Some(to)).expect("the rules");
    if args.iter().any(|a| a == "--calm") {
        P.harvest.enabled = false;
    }
    let mut s = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let mut times = std::io::BufWriter::new(std::fs::File::create(out.join("times.tsv")).expect("the table"));
    let mut head = false;
    while s.year <= to {
        let year = s.year;
        let mut months = [0.0f64; 12];
        for (m, secs) in months.iter_mut().enumerate() {
            let t0 = Instant::now();
            if let Err(e) = sim::run_month(&mut s, m) {
                eprintln!("{year}: {e}");
                return;
            }
            *secs = t0.elapsed().as_secs_f64();
        }
        let t0 = Instant::now();
        sim::end_year(&mut s);
        let end = t0.elapsed().as_secs_f64();
        let parts = turn_times::last_year();
        let st = &s.st;
        let people: f64 = (0..st.pop.len()).filter(|&t| st.town_active.get(t).copied().unwrap_or(false)).map(|t| st.pop[t]).sum();
        let works = (0..st.F_count.min(st.f_alive.len())).filter(|&f| st.f_alive[f]).count();
        let towns = st.town_active.iter().filter(|&&a| a).count();
        if !head {
            write!(times, "year\tpeople\tworks\ttowns").unwrap();
            for m in 1..=12 {
                write!(times, "\tm{m:02}").unwrap();
            }
            write!(times, "\tend").unwrap();
            for p in &parts {
                write!(times, "\t{}", p.name).unwrap();
            }
            writeln!(times).unwrap();
            head = true;
        }
        write!(times, "{year}\t{people:.0}\t{works}\t{towns}").unwrap();
        for m in months {
            write!(times, "\t{m:.4}").unwrap();
        }
        write!(times, "\t{end:.4}").unwrap();
        for p in &parts {
            write!(times, "\t{:.4}", p.secs).unwrap();
        }
        writeln!(times).unwrap();
        times.flush().unwrap();
        let all: f64 = months.iter().sum::<f64>() + end;
        println!("{year}: {all:.2} s, its end {end:.2} s ({:.0}%), {people:.0} people, {works} works, {towns} towns", 100.0 * end / all);
    }
    // the monthly series, a row a month
    let series = &s.st.series;
    let n = ((to - s.content.start_year + 1) * 12) as usize;
    let named: Vec<String> = match arg("--series").as_deref() {
        Some("all") => series.names.clone(),
        Some(list) => list.split(',').map(str::to_string).collect(),
        None => KEEP.iter().map(|k| k.to_string()).collect(),
    };
    let named: Vec<String> = named.into_iter().filter(|k| series.index.contains_key(k)).collect();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out.join("series.tsv")).expect("the table"));
    writeln!(f, "t\t{}", named.join("\t")).unwrap();
    for t in 0..n {
        write!(f, "{t}").unwrap();
        for k in &named {
            write!(f, "\t{}", series.get(k).get(t).copied().unwrap_or(f64::NAN)).unwrap();
        }
        writeln!(f).unwrap();
    }
    for k in ["wage", "real_wage"] {
        let x = series.get(k);
        ruler(k, &x[..n.min(x.len())]);
    }
}
