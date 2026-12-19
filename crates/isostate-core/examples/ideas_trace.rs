//! What an island makes of the goods its ideas wait on, and when it finds them:
//! every `--every` years the island's people, years of school, the share in
//! towns, and for each good named by `--goods` what it has made since 1750 and
//! in the year; at the end every idea found, by year, with the town that found
//! it, and every idea not found with how far it came. For medicine's ideas
//! (docs/rules/people.md): what each waited on, on each planet.
//!
//! Each row says the slowest year since the last row, in seconds by the clock, and the works alive.
//!
//! With `--prices`, each good's price too (the mean over the towns that price it) and its makers'
//! capacity a month by method, so a good that stops being made says why.
//!
//!     cargo run -p isostate-core --profile work --example ideas_trace -- --seed 1 --start settled --end-year 2050 [--people N] [--every 25] [--from 1750] [--goods glass,chemicals,electricals] [--prices] [--set name=value]
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{report, sim};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let end: i64 = arg("--end-year").map_or(2050, |s| s.parse().expect("a year"));
    let every: i64 = arg("--every").map_or(25, |s| s.parse().expect("years"));
    let from: i64 = arg("--from").map_or(1750, |s| s.parse().expect("a year"));
    let prices = args.iter().any(|a| a == "--prices");
    let goods: Vec<String> = arg("--goods").unwrap_or_else(|| "glass,chemicals,electricals,care,services".into()).split(',').map(str::to_string).collect();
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
        }
    }
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    let gi: Vec<usize> = goods.iter().map(|n| *C.good_index.get(n).unwrap_or_else(|| panic!("no good {n}"))).collect();
    println!("planet {seed}, {start}");
    print!("{:>5} {:>9} {:>5} {:>6} {:>6}", "year", "people", "life", "school", "towns");
    for n in &goods {
        print!(" {:>12} {:>10}", format!("{n} sum"), "year");
    }
    println!();
    let mut slow = 0.0f64;
    while sim.year <= end {
        let t0 = std::time::Instant::now();
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
        }
        let year = sim.year;
        sim::end_year(&mut sim);
        slow = slow.max(t0.elapsed().as_secs_f64());
        if year < from || ((year - 1750) % every != 0 && year != end) {
            continue;
        }
        let st = &sim.st;
        let a = st.ages.years.last().cloned().unwrap_or_default();
        let t1 = sim.t;
        let us = st.series.get("urban_share");
        let urban = us[t1.saturating_sub(12)..t1.min(us.len())].iter().copied().filter(|x| x.is_finite()).sum::<f64>() / 12.0;
        print!("{:>5} {:>9.0} {:>5.1} {:>6.2} {:>6.2}", year, a.people, a.life, a.school, urban);
        print!(" slowest {slow:.2}s works {}", st.f_alive.iter().filter(|&&x| x).count());
        slow = 0.0;
        for &g in &gi {
            let y: f64 = (0..st.T_max).map(|t| st.town_prod_year[(t, g)]).sum();
            print!(" {:>12.0} {:>10.0}", st.cumprod[g], y);
        }
        println!();
        if prices {
            for &g in &gi {
                let ps: Vec<f64> = (0..st.T_max).filter(|&t| st.town_active[t] && st.priced.get(t * C.G + g).copied().unwrap_or(false)).map(|t| st.price[(t, g)]).collect();
                let mut by: std::collections::BTreeMap<String, f64> = Default::default();
                for f in (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_K[f] > 0.0) {
                    let m = st.method(f);
                    if C.method_outputs[m].iter().any(|o| o.0 == g) {
                        *by.entry(C.method_name[m].clone()).or_default() += st.f_K[f];
                    }
                }
                let price = if ps.is_empty() { f64::NAN } else { ps.iter().sum::<f64>() / ps.len() as f64 };
                println!("      {} price {:.3} in {} towns; capacity {}", C.good_name[g], price, ps.len(), by.iter().map(|(k, v)| format!("{k} {v:.0}")).collect::<Vec<_>>().join(", "));
            }
        }
    }
    let st = &sim.st;
    let mut found: Vec<(i64, usize)> = (0..C.NT).filter(|&t| st.tech_year[t] >= 0).map(|t| (st.tech_year[t], t)).collect();
    found.sort();
    println!("found:");
    for (y, t) in found {
        let town = st.tech_town[t];
        println!("  {y} {} ({})", C.tech_name[t], if town >= 0 { st.town_name[town as usize].as_str() } else { "-" });
    }
    println!("not found:");
    for t in (0..C.NT).filter(|&t| st.tech_year[t] < 0 && !C.tech_known[t]) {
        let parents: Vec<String> = C.tech_needs.get(t).map_or(&[][..], |v| &v[..]).iter().filter(|&&p| !isostate_core::tech::parent_known(st, &C, p)).map(|&p| C.tech_name[p].clone()).collect();
        let waits: Vec<String> = (0..C.G).filter(|&g| st.disc_X0[(t, g)] > 0.0).map(|g| format!("{} {:.0} of {:.0}", C.good_name[g], isostate_core::tech::made_for(st, &C, t, g), st.disc_X0[(t, g)])).collect();
        println!("  {} | waits on {} | {}", C.tech_name[t], if parents.is_empty() { "-".into() } else { parents.join(" ") }, waits.join(", "));
    }
}
