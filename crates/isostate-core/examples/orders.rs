//! Why a works' order for plant never fills (plant-bills, 21 December 2026).
//!
//! Plays a start and, at each year named, prints: the works, how many hold an order over a twentieth of
//! their plant and how many have held one for twelve months or more; the plant's use (capacity-weighted
//! `f_u`); the unmet share of the made goods (the Goods panel's, `goods_groups`); people and the wage. Then,
//! for each good the waiting works wait for (by what is still on order): the amount on order, the year's
//! make of it, its makers (works, hands, and how many of them wait themselves), and their inputs not made.
//!
//!     cargo run --profile work -p isostate-core --example orders -- --seed 2 --start half --at 1760,1800
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{goods_groups, report, sim};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(2, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let at: Vec<i64> = arg("--at").unwrap_or_else(|| "1760,1800".into()).split(',').map(|s| s.parse().expect("a year")).collect();
    let end = *at.iter().max().expect("a year");
    let P = report::params(seed, &start, Some(end)).expect("the planet");
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    println!("planet {seed}, {start}");
    // months each works has held an order over a twentieth of its plant, without a break
    let mut waited: Vec<u32> = Vec::new();
    while sim.year <= end {
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
            let st = &sim.st;
            waited.resize(st.F_count, 0);
            for f in 0..st.F_count {
                let o = st.f_order_K.get(f).copied().unwrap_or(0.0);
                waited[f] = if st.f_alive[f] && o > 0.05 * (st.f_K[f] + o) { waited[f] + 1 } else { 0 };
            }
        }
        let year = sim.year;
        sim::end_year(&mut sim);
        if !at.contains(&year) {
            continue;
        }
        let (st, C) = (&sim.st, &sim.content);
        let t1 = sim.t;
        let mean = |name: &str| {
            let v = st.series.get(name);
            let y: Vec<f64> = v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
            if y.is_empty() { f64::NAN } else { y.iter().sum::<f64>() / y.len() as f64 }
        };
        let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
        let order = |f: usize| st.f_order_K.get(f).copied().unwrap_or(0.0);
        let holding = alive.iter().filter(|&&f| order(f) > 0.05 * (st.f_K[f] + order(f))).count();
        let year_long: Vec<usize> = alive.iter().copied().filter(|&f| waited.get(f).copied().unwrap_or(0) >= 12).collect();
        let kk: f64 = alive.iter().map(|&f| st.f_K[f]).sum();
        let use_: f64 = alive.iter().map(|&f| st.f_K[f] * st.f_u[f]).sum::<f64>() / kk.max(1e-9);
        // the unmet share of the made goods, as the Goods panel reads it
        let key = goods_groups::Key::of(C);
        let made_by_works: Vec<bool> = (0..C.G).map(|g| C.method_out.contains(&g)).collect();
        let unmet = goods_groups::year_of_books(&key, C, &st.acct.hist, st.acct.hist.n.saturating_sub(1)).map_or(f64::NAN, |y| {
            let (u, d) = (0..C.G).filter(|&g| made_by_works[g]).fold((0.0, 0.0), |(u, d), g| (u + y.goods[g].unmet, d + y.goods[g].demand));
            if d > 0.0 { u / d } else { f64::NAN }
        });
        println!(
            "\nYEAR {year}: people {:.0}, wage {:.2}; works {}, holding an order {} ({:.0}%), for a year or more {} ({:.0}%); use {:.2}; made goods unmet {:.0}%",
            mean("pop"),
            mean(isostate_core::observer::wage_series(&sim.params, &st.series)),
            alive.len(),
            holding,
            100.0 * holding as f64 / alive.len().max(1) as f64,
            year_long.len(),
            100.0 * year_long.len() as f64 / alive.len().max(1) as f64,
            use_,
            100.0 * unmet,
        );
        // what the year-long waiters wait for, by good: the amount on order, and the works whose largest
        // missing part (by the bill's share still owed) it is
        let mut on = vec![0.0; C.G];
        let mut first = vec![0usize; C.G];
        for &f in &year_long {
            let m = st.method(f);
            let row = st.f_order.row(f);
            let mut worst = (0.0, usize::MAX);
            for g in 0..C.G {
                on[g] += row[g];
                let need = order(f) * C.m_cap[(m, g)];
                if need > 0.0 && row[g] / need > worst.0 {
                    worst = (row[g] / need, g);
                }
            }
            if worst.1 < C.G {
                first[worst.1] += 1;
            }
        }
        let made = |g: usize| (0..st.T_max).map(|t| st.town_prod_year[(t, g)]).sum::<f64>();
        let mut goods: Vec<usize> = (0..C.G).filter(|&g| first[g] > 0).collect();
        goods.sort_by(|a, b| first[*b].cmp(&first[*a]));
        for g in goods.into_iter().take(8) {
            println!(
                "  WAIT {year} {}: {} works wait on it most; {:.0} on order, {:.0} made in the year",
                C.good_name[g], first[g], on[g], made(g)
            );
            for m in (0..C.M).filter(|&m| C.method_outputs[m].iter().any(|&(o, _)| o == g)) {
                let mk: Vec<usize> = alive.iter().copied().filter(|&f| st.method(f) == m).collect();
                let hands: f64 = mk.iter().map(|&f| st.f_labor[f]).sum();
                let waiting = mk.iter().filter(|&&f| waited.get(f).copied().unwrap_or(0) >= 12).count();
                let cap: f64 = mk.iter().map(|&f| st.f_K[f]).sum();
                let u: f64 = mk.iter().map(|&f| st.f_K[f] * st.f_u[f]).sum::<f64>() / cap.max(1e-9);
                let ins: Vec<String> = (0..C.G).filter(|&i| C.m_in[(m, i)] > 0.0).map(|i| format!("{}{}", C.good_name[i], if made(i) > 0.0 { "" } else { " (NOT MADE)" })).collect();
                let plant: Vec<String> = (0..C.G).filter(|&i| C.m_cap[(m, i)] > 0.0).map(|i| format!("{} {:.3}", C.good_name[i], C.m_cap[(m, i)])).collect();
                println!(
                    "      by {}: {} works ({} waiting a year), {:.0} hands, capacity {:.0}/mo at use {:.2}; inputs [{}]; plant a unit [{}]",
                    C.method_name[m], mk.len(), waiting, hands, cap, u, ins.join(" "), plant.join(" ")
                );
            }
        }
    }
}
