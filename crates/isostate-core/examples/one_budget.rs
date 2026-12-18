//! The rulers of "one budget, cleared together" (docs/rules/wants.md), read off
//! a played history: the share of the households' budget that goes on food, the
//! share of income that goes to work, and which goods clothe the island, year by
//! year, with each one's price a unit of clothing (the weavers' switch from wool
//! to cotton in the year cotton got cheap).
//!
//!     cargo run -p isostate-core --profile work --example one_budget -- --seed 1 --start settled --end-year 1900
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{report, sim};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let end: i64 = arg("--end-year").map_or(1900, |s| s.parse().expect("a year"));
    let P = report::params(seed, &start, Some(end)).expect("the planet");
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    let clothing = C.service_name.iter().position(|n| n == "clothing").expect("a need of clothing");
    let wears: Vec<(usize, f64)> = C.servers[clothing].clone();
    println!("planet {seed}, {start}");
    println!("year  food/budget  work/income  clothing bought (loads a year) and price a unit of clothing, by good");
    let mut last_cheap = None;
    while sim.year <= end {
        let mut bought = vec![0.0; C.G];
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
            let st = &sim.st;
            for t in 0..st.T_max {
                for &(g, _) in &wears {
                    bought[g] += st.month_stats.hh_got[(t, g)] + st.month_stats.lord_got[(t, g)];
                }
            }
        }
        let p = isostate_core::observer::national_prices(&sim.st);
        let year = sim.year;
        sim::end_year(&mut sim);
        let st = &sim.st;
        // the year's mean of a monthly series, and a yearly one's figure
        let last = |name: &str| {
            let v = st.series.get(name);
            let year: Vec<f64> = v.iter().rev().take(12).copied().filter(|x| x.is_finite()).collect();
            if year.is_empty() { f64::NAN } else { year.iter().sum::<f64>() / year.len() as f64 }
        };
        let mut row: Vec<(usize, f64, f64)> = wears.iter().filter(|&&(g, _)| bought[g] > 0.0).map(|&(g, prop)| (g, bought[g], p[g] / prop)).collect();
        row.sort_by(|a, b| b.1.total_cmp(&a.1));
        let cheap = row.iter().min_by(|a, b| a.2.total_cmp(&b.2)).map(|r| r.0);
        if year % 10 == 0 || cheap != last_cheap {
            let goods: Vec<String> = row.iter().take(4).map(|&(g, q, u)| format!("{} {:.0} at {:.3}", C.good_name[g], q, u)).collect();
            println!("{year}  {:>10.1}%  {:>10.1}%  {}", 100.0 * last("budget_food"), 100.0 * last("gauge_work_net"), goods.join(", "));
        }
        last_cheap = cheap;
    }
}
