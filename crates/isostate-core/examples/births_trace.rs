//! The people traced by decade, for why a settled island grows or shrinks:
//! people, the living a head (`living`, the report's), the living births and
//! schooling read (`y`, the year's baskets a head, and `ybar`, its running
//! mean, people-weighted over the towns), children a woman, the years of
//! school of those aged 15 to 64 and of the cohort just schooled (`sch15`),
//! how far the women of 15 to 44 have gone to the schooled way (`k`), their
//! living over the living they grew up in (`y/rsd`), births and deaths a
//! thousand, life at birth, life with no crowding and no dearth (`life0`), the
//! three shares of age, those who took ship since the last line, the hungry
//! months, and the years of school the families' line gives at `ybar`
//! (`line`). At the end, when medicine's three ideas and oil from coal were
//! found and how far the island came to the goods and the ideas each waits on.
//!
//!     cargo run -p isostate-core --release --example births_trace -- --seed 1 --start settled --end-year 2050 [--people N] [--every 10] [--edits FILE.json] [--set name=value]
//!
//! `--people` sets the people of 1750 (915,000 is England's density, as
//! `living.rs` runs it); `--edits` plays a list of edits by hand, a pin of an
//! idea to its year say (`[{"before": [1751, 1], "edit": {"what": "pin", "idea": "germ_theory", "year": 1880}}]`).
#![allow(non_snake_case)]
use isostate_core::ages::{self, births};
use isostate_core::params::Rules;
use isostate_core::{report, sim};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let end: i64 = arg("--end-year").map_or(2050, |s| s.parse().expect("a year"));
    let every: i64 = arg("--every").map_or(10, |s| s.parse().expect("years"));
    let mut P = report::params(seed, &start, Some(end)).expect("the planet");
    if let Some(n) = arg("--people") {
        let n: f64 = n.parse().expect("people");
        if P.start.landfall {
            P.start.people = n;
        } else {
            P.pop0 = n.round() as i64;
        }
    }
    for (i, a) in args.iter().enumerate() {
        if a == "--set" {
            let kv = args.get(i + 1).expect("--set name=value");
            let (k, v) = kv.split_once('=').expect("--set name=value");
            P = isostate_core::params::set_field(&P, k, &isostate_core::params::parse_value(v)).unwrap_or_else(|e| panic!("{e}"));
            println!("set {k} = {v}");
        }
    }
    // `--edits FILE`, a list of edits by hand (pins of ideas, say), each before its month
    let mut edits: Vec<isostate_core::edits::Dated> = arg("--edits").map_or(Vec::new(), |f| serde_json::from_str(&std::fs::read_to_string(f).expect("the edits")).expect("a list of edits"));
    edits.sort_by_key(|d| d.before);
    let mut next = 0;
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    println!("planet {seed}, {start}, {} people in 1750", P.pop0);
    println!(
        "{:>5} {:>9} {:>7} {:>7} {:>7} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>7} {:>5} {:>5} {:>5}",
        "year", "people", "living", "y", "ybar", "kids", "schl", "sch15", "k", "y/rsd", "bth/k", "dth/k", "life", "life0", "<15", "15-64", "65+", "left", "hungr", "line", "secs"
    );
    let mut hungry = 0usize;
    let mut left0 = 0.0;
    let mut slowest = (0.0f64, 0i64);
    while sim.year <= end {
        let t0 = std::time::Instant::now();
        for month in 0..12 {
            while next < edits.len() && edits[next].before <= (sim.year, month + 1) {
                isostate_core::edits::carry_out(&mut sim, &edits[next].edit).expect("an edit carried out");
                next += 1;
            }
            sim::run_month(&mut sim, month).expect("a month");
            hungry += (sim.st.engel.meals.month.hungry > 0.0) as usize;
        }
        let year = sim.year;
        sim::end_year(&mut sim);
        // (by the clock: the core works part of a year on threads of its own, `threads`)
        let secs = t0.elapsed().as_secs_f64();
        if secs > slowest.0 {
            slowest = (secs, year);
        }
        if (year - 1750) % every != 0 && year != end {
            continue;
        }
        let st = &sim.st;
        let t1 = sim.t;
        let v = st.series.get("real_income");
        let ys: Vec<f64> = v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
        let living = ys.iter().sum::<f64>() / ys.len().max(1) as f64;
        let (mut n, mut ny, mut nyb, mut nl0) = (0.0, 0.0, 0.0, 0.0);
        let (mut w, mut wk, mut wyr) = (0.0, 0.0, 0.0);
        let (mut n15, mut s15) = (0.0, 0.0);
        for t in 0..st.T_max {
            if !st.town_active[t] {
                continue;
            }
            let Some(c) = st.ages.cohorts(t) else { continue };
            let p = c.people();
            if !(p > 0.0) {
                continue;
            }
            let y = st.y_ratio.get(t).copied().unwrap_or(f64::NAN);
            n += p;
            ny += p * y;
            nyb += p * st.ages.ybar.get(t).copied().unwrap_or(f64::NAN);
            let h = ages::hazards(&P.ages, P.people.y_still, y, 0.0, &ages::medicine(st, &C, &P, t));
            nl0 += p * ages::life_at_birth(&h);
            for (age, _, m, car) in c.each() {
                if births::MOTHERS.contains(&age) {
                    w += 0.5 * m;
                    wk += 0.5 * m * births::ramp(car.school);
                    if car.raised > 0.0 {
                        wyr += 0.5 * m * y / car.raised;
                    }
                }
                if (15..20).contains(&age) {
                    n15 += m;
                    s15 += m * car.school;
                }
            }
        }
        let a = st.ages.years.last().cloned().unwrap_or_default();
        let left = st.pp_emigrants - left0;
        left0 = st.pp_emigrants;
        println!(
            "{:>5} {:>9.0} {:>7.2} {:>7.2} {:>7.2} {:>5.2} {:>5.1} {:>5.1} {:>5.2} {:>5.2} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.2} {:>5.2} {:>5.2} {:>7.0} {:>5} {:>5.1} {:>5.2}",
            year,
            a.people,
            living,
            ny / n,
            nyb / n,
            a.children,
            a.school,
            s15 / n15.max(1e-9),
            wk / w.max(1e-9),
            wyr / w.max(1e-9),
            a.births_k,
            a.deaths_k,
            a.life,
            nl0 / n,
            a.under15,
            a.working,
            a.over64,
            left,
            hungry,
            births::school_line(nyb / n),
            secs
        );
        hungry = 0;
    }
    println!("slowest year {:.2} s by the clock ({})", slowest.0, slowest.1);
    // medicine's ideas and oil from coal (the switches' question): when found, and how far
    // the island came to what each waits on
    let st = &sim.st;
    for t in (0..C.NT).filter(|&t| ages::is_cure(&C, t) || C.tech_name[t] == "oil_from_coal") {
        let waits: Vec<String> = (0..C.G)
            .filter(|&g| st.disc_X0[(t, g)] > 0.0)
            .map(|g| format!("{} {:.0} of {:.0}", C.good_name[g], st.cumprod[g], st.disc_X0[(t, g)]))
            // and the ideas it waits on, with the year each was found (medicine's, in the game)
            .chain(C.tech_needs[t].iter().map(|&p| format!("{} {}", C.tech_name[p], if st.tech_year[p] >= 0 { st.tech_year[p].to_string() } else if C.tech_known[p] { "known".into() } else { "-".into() })))
            .collect();
        println!("{}: found {} | {}", C.tech_name[t], st.tech_year[t], waits.join(", "));
    }
}
