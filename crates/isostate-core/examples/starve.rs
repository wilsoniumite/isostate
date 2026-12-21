//! Which towns and months go short of food, and of what (supply.md, piece 3,
//! round four's first step, 20 December 2026). Each month from `--from` to
//! `--to` that has a group under its ration somewhere: the town, its groups
//! short (people, what they ordered and got a head, in rations), and for each
//! food the town's stock as the month began, what was asked and sold, the
//! stock after the month, the stock in every other town, and the line's
//! price, which way set it and what it asked the makers for; then the staple
//! market's stock, asks and what trade brought and took. At the end, each
//! town's count of short months.
//!
//!     cargo run --profile work -p isostate-core --example starve -- --seed 1 --start half --from 1800 --to 1805
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{report, sim};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let from: i64 = arg("--from").map_or(1800, |s| s.parse().expect("a year"));
    let to: i64 = arg("--to").map_or(1805, |s| s.parse().expect("a year"));
    let most: usize = arg("--most").map_or(40, |s| s.parse().expect("a count"));
    let P = report::params(seed, &start, Some(to)).expect("the planet");
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    // (the market's asks and sales by town are kept only for a watcher)
    sim.st.watch_markets = true;
    let C = sim.content.clone();
    let G = C.G;
    let foods: Vec<usize> = C.servers[0].iter().map(|&(g, _)| g).filter(|&g| g < G).collect();
    let mut count: Vec<(usize, f64)> = Vec::new();
    let mut shown = 0usize;
    while sim.year <= to {
        for month in 0..12 {
            let inv0 = sim.st.inv.clone();
            sim::run_month(&mut sim, month).unwrap_or_else(|e| panic!("{}: {e}", sim.year));
            if sim.year < from {
                continue;
            }
            let st = &sim.st;
            let m = &st.engel.meals.month;
            let mut towns: Vec<usize> = m.short.iter().map(|s| s.town).collect();
            towns.sort_unstable();
            towns.dedup();
            for &t in &towns {
                if count.len() <= t {
                    count.resize(t + 1, (0, 0.0));
                }
                count[t].0 += 1;
                count[t].1 += m.short.iter().filter(|s| s.town == t).map(|s| s.people).sum::<f64>();
                if shown >= most {
                    continue;
                }
                shown += 1;
                let short: Vec<String> = m
                    .short
                    .iter()
                    .filter(|s| s.town == t)
                    .map(|s| format!("group {} {:.0} people held {:.2} ordered {:.2} got {:.2} ate {:.2}", s.group, s.people, s.opening, s.ordered, s.delivered, s.eaten))
                    .collect();
                println!("{}-{:02} town {t} {} pop {:.0}: {}", sim.year, month + 1, st.town_name.get(t).map_or("?", |s| s.as_str()), st.pop[t], short.join("; "));
                for &g in &foods {
                    let elsewhere: f64 = (0..inv0.rows).filter(|&o| o != t).map(|o| inv0[(o, g)].max(0.0)).sum();
                    let line = &st.line;
                    let k = t * G + g;
                    let (lp, sb, need) = if line.on && line.goods == G && k < line.price.len() { (line.price[k], line.set_by[k], line.need[k]) } else { (f64::NAN, 0, f64::NAN) };
                    println!(
                        "    {:<14} stock {:>9.1} asked {:>9.1} sold {:>9.1} after {:>9.1} | elsewhere {:>10.1} | line {:.4} set {} need {:.1} | price {:.4}",
                        C.good_name[g],
                        inv0[(t, g)],
                        st.month_requests[(t, g)],
                        st.month_sold[(t, g)],
                        st.inv[(t, g)],
                        elsewhere,
                        lp,
                        sb,
                        need,
                        st.price[(t, g)]
                    );
                }
                for s in m.staple.iter().filter(|s| s.town == t) {
                    println!("    staple {}: stock {:.1} asked {:.1} arrived {:.1} sent {:.1}", C.good_name[s.good], s.stock, s.asked, s.arrived, s.sent);
                }
            }
        }
        sim::end_year(&mut sim);
    }
    println!("short months by town, {from} to {to}:");
    for (t, &(n, p)) in count.iter().enumerate().filter(|(_, c)| c.0 > 0) {
        println!("  town {t} {}: {n} months, {:.0} people short a month on average", sim.st.town_name.get(t).map_or("?", |s| s.as_str()), p / n as f64);
    }
}
