//! A probe for "no price without a maker" (docs/designs/market.md, piece 1): the
//! goods that no known method can make and nobody holds, what they cost, and
//! what was asked of them.
//!
//!     cargo run --profile work -p isostate-core --example makers -- [--seed 7]
//!         [--start settled|landfall] [--years 1750,1751,1800,1850,1900]
//!
//! After the last month of each year named it prints, over the island's open
//! towns: how many (town, good) pairs have a maker (a method the town knows that
//! makes the good, or a land sector that gives it), how many have neither a
//! maker nor a stock, and of those how many were asked for in the month and
//! how far their prices stood above the good's base price; then the goods
//! nobody on the island can make or holds, with what was asked of each.
#![allow(non_snake_case)]

use isostate_core::params::Rules;
use isostate_core::report;
use isostate_core::sim;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let years: Vec<i64> = arg("--years").unwrap_or_else(|| "1750,1751,1800,1850,1900".into()).split(',').map(|s| s.parse().expect("a year")).collect();
    let end = *years.iter().max().unwrap();
    let P = report::params(seed, &start, Some(end)).expect("parameters");
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    sim.st.watch_markets = true;
    println!("planet {seed}, {start}");
    while sim.year <= end {
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
        }
        if years.contains(&sim.year) {
            let (st, C) = (&sim.st, &sim.content);
            let made_by = |t: usize, g: usize| {
                (0..C.M).any(|m| st.know[(t, m)] > 0.02 && C.method_outputs[m].iter().any(|&(o, _)| o == g))
                    || (0..C.NS).any(|s| C.sector_outputs[s].iter().any(|&(o, _)| o == g))
            };
            let (mut pairs, mut makers, mut bare, mut asked, mut dear) = (0, 0, 0, 0, Vec::new());
            let mut nowhere = vec![true; C.G];
            for t in (0..st.town_active.len()).filter(|&t| st.town_active[t]) {
                for g in 0..C.G {
                    pairs += 1;
                    let mk = made_by(t, g);
                    if mk {
                        makers += 1;
                    }
                    if mk || st.inv[(t, g)] > 0.0 {
                        nowhere[g] = false;
                        continue;
                    }
                    bare += 1;
                    if st.month_requests[(t, g)] > 0.0 {
                        asked += 1;
                        dear.push(st.price[(t, g)] / C.base_price[g]);
                    }
                }
            }
            dear.sort_by(f64::total_cmp);
            let med = dear.get(dear.len() / 2).copied().unwrap_or(f64::NAN);
            let top = dear.last().copied().unwrap_or(f64::NAN);
            println!(
                "  {}: {pairs} town-goods, {makers} with a maker, {bare} with no maker and no stock, {asked} of these asked for (price over base: median {med:.2}, most {top:.2})",
                sim.year
            );
            let mut list = Vec::new();
            for g in (0..C.G).filter(|&g| nowhere[g]) {
                let ask: f64 = (0..st.town_active.len()).filter(|&t| st.town_active[t]).map(|t| st.month_requests[(t, g)]).sum();
                let p: f64 = (0..st.town_active.len()).filter(|&t| st.town_active[t]).map(|t| st.price[(t, g)] / C.base_price[g]).fold(0.0, f64::max);
                list.push(format!("{} (asked {ask:.3e}, price x{p:.1})", C.good_label[g]));
            }
            println!("  goods nobody can make or holds: {}", list.len());
            if std::env::var_os("MAKERS_TOWN0").is_some() {
                let unpriced: Vec<String> = (0..C.G).filter(|&g| !isostate_core::prices::has_price(st, 0, g)).map(|g| {
                    let ms: Vec<String> = (0..C.M).filter(|&m| C.method_outputs[m].iter().any(|o| o.0 == g)).map(|m| format!("{}:{:.3}", C.method_name[m], st.know[(0, m)])).collect();
                    format!("{} [{}]", C.good_name[g], ms.join(","))
                }).collect();
                println!("  town 0 has no price for {}: {}", unpriced.len(), unpriced.join("; "));
            }
            for l in list.iter().take(400) {
                println!("    {l}");
            }
        }
        sim::end_year(&mut sim);
    }
}
