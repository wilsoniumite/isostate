//! A probe for "small works live in houses" (docs/designs/works.md, "The
//! picture"): the works at work in each town in a few years, and how many
//! of them the viewer draws as buildings. A works, or a town's counted shops
//! of one step on one cell, is drawn once its hands at its capacity (its
//! step's hands at its least size, in proportion) reach twenty
//! (`isostate-viewer` `scatter::built_from`); this counts those at work over
//! the line in the year, so a works that has shrunk under it since it was
//! built, which the viewer still draws, is not counted here.
//!
//!     cargo run --profile work -p isostate-core --example works_drawn -- [--seed 7]
//!         [--start settled|landfall] [--years 1800,1850,1900] [--towns Glenwick,Granbourne]
//!
//! `--towns` names towns (by the start of their names) whose works over the
//! line are listed by step.
#![allow(non_snake_case)]

use isostate_core::params::Rules;
use isostate_core::{report, sim, works};

/// The viewer's line (`scatter::BUILT_HANDS`).
const BUILT_HANDS: f64 = 20.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let years: Vec<i64> = arg("--years").unwrap_or_else(|| "1800,1850,1900".into()).split(',').map(|s| s.parse().expect("a year")).collect();
    let named: Vec<String> = arg("--towns").map_or(Vec::new(), |t| t.split(',').map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty()).collect());
    let end = *years.iter().max().unwrap();
    let P = report::params(seed, &start, Some(end)).expect("parameters");
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    println!("planet {seed}, {start}");
    while sim.year <= end {
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
        }
        if years.contains(&sim.year) {
            let (st, C, Pp) = (&sim.st, &sim.content, &sim.params);
            let T = st.town_active.len();
            // by town: works and counted records at work, the shops they stand for, and those over the line
            let mut row = vec![(0usize, 0.0f64, 0usize); T];
            let mut steps: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
            for f in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_town[f] < T) {
                let m = st.method(f);
                let hands = st.f_K[f] / C.m_K0[m] * works::least_hands(C, m);
                let r = &mut row[st.f_town[f]];
                r.0 += 1;
                r.1 += st.shops(f);
                let e = steps.entry(C.method_name[m].as_str()).or_default();
                e.0 += 1;
                if hands >= BUILT_HANDS {
                    r.2 += 1;
                    e.1 += 1;
                }
            }
            let all = row.iter().fold((0, 0.0, 0), |a, r| (a.0 + r.0, a.1 + r.1, a.2 + r.2));
            println!("{}: {} works and counted records at work in towns ({:.0} shops; {} counted), {} with twenty hands or more", sim.year, all.0, all.1, (0..st.F_count).filter(|&f| st.f_alive[f] && works::is_counted(st, C, Pp, f)).count(), all.2);
            let mut towns: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
            towns.sort_by(|&a, &b| st.pop[b].total_cmp(&st.pop[a]));
            let line = |t: usize| format!("  {:<16} {:>7.0} people: {:>4} at work ({:>5.0} shops), {:>3} with twenty hands", st.town_name[t], st.pop[t], row[t].0, row[t].1, row[t].2);
            for &t in towns.iter().take(5) {
                println!("{}", line(t));
            }
            for &t in towns.iter().filter(|&&t| (4000.0..7000.0).contains(&st.pop[t])).take(4) {
                println!("{} (about 5,000)", line(t));
            }
            // the towns named: their works over the line, by step
            for name in &named {
                let Some(t) = (0..T).find(|&t| st.town_active[t] && st.town_name[t].to_lowercase().starts_with(name.as_str())) else { continue };
                let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
                for f in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_town[f] == t) {
                    let m = st.method(f);
                    if st.f_K[f] / C.m_K0[m] * works::least_hands(C, m) >= BUILT_HANDS {
                        *by.entry(C.method_name[m].as_str()).or_default() += 1;
                    }
                }
                let mut v: Vec<(&str, usize)> = by.into_iter().collect();
                v.sort_by(|a, b| b.1.cmp(&a.1));
                println!("  {} over the line, by step: {}", st.town_name[t], v.iter().map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "));
            }
            let mut big: Vec<(&str, (usize, usize))> = steps.into_iter().filter(|s| s.1 .1 > 0).collect();
            big.sort_by(|a, b| b.1 .1.cmp(&a.1 .1));
            println!("  over the line, by step: {}", big.iter().take(14).map(|(n, (all, over))| format!("{n} {over} of {all}")).collect::<Vec<_>>().join(", "));
        }
        sim::end_year(&mut sim);
    }
}
