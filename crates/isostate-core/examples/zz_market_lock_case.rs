//! market-mends: one good's market month by month, town by town, for a lock
//! case: stock, smoothed sales, months of stock, the merchants' take, anchor,
//! price, ceiling, and the month's asking and sales. A CSV on standard output.
//!
//!     cargo run --profile work -p isostate-core --example zz_market_lock_case -- \
//!         [--seed 7] [--start landfall] [--params FILE] [--good charcoal] [--from 1750] [--to 1765] > OUT.csv
//!
//! Changes nothing in the run.
#![allow(non_snake_case)]
use isostate_core::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (mut seed, mut start, mut params, mut good, mut from, mut to) = (7u64, "landfall".to_string(), None::<String>, "charcoal".to_string(), 1750i64, 1765i64);
    let mut i = 0;
    while i < a.len() {
        let v = a.get(i + 1).cloned().expect("a value after the option");
        match a[i].as_str() {
            "--seed" => seed = v.parse().unwrap(),
            "--start" => start = v,
            "--params" => params = Some(v),
            "--good" => good = v,
            "--from" => from = v.parse().unwrap(),
            "--to" => to = v.parse().unwrap(),
            o => panic!("unknown option {o}"),
        }
        i += 2;
    }
    let mut args: Vec<String> = ["--seeds", "gate", "--rules", "game", "--families", "6", "--out", "unused", "--quiet", "--start", &start].iter().map(|s| s.to_string()).collect();
    if let Some(p) = &params {
        args.push("--params".into());
        args.push(p.clone());
    }
    let o = sweep::parse_args(&args).unwrap();
    let plan = sweep::plan(&o).unwrap();
    let mut P = plan.settings[0].params.clone();
    P.seed = seed;
    if let Some((_, island)) = o.own.iter().find(|(s, _)| *s == seed) {
        island.set(&mut P).unwrap();
    }
    let mut s = sim::try_start(&P, plan.content.clone()).unwrap();
    s.st.watch_markets = true;
    let g = s.content.good_name.iter().position(|n| *n == good).expect("a good of the content");
    println!("year,month,town,works_K,stock,outflow,months,take,anchor,price,ceiling,asked,sold");
    while s.year <= to {
        for month in 0..12 {
            sim::run_month(&mut s, month).unwrap();
            if s.year < from {
                continue;
            }
            let (st, C, P) = (&s.st, &s.content, &s.params);
            for t in 0..st.T_max {
                if !st.town_active[t] {
                    continue;
                }
                let K: f64 = (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_town[f] == t && C.method_out[st.f_method[f]] == g).map(|f| st.f_K[f]).sum();
                let (inv, of) = (st.inv[(t, g)], st.outflow[(t, g)]);
                let take = prices::take_from(&P.prices, inv, of, K);
                let hi = longrun::ceiling(st, P, C, g);
                println!(
                    "{},{month},{t},{K:.2},{inv:.3},{of:.4},{:.2},{take:.3},{:.4},{:.4},{hi:.4},{:.4},{:.4}",
                    s.year,
                    inv / of.max(1e-12),
                    st.price_anchor[(t, g)],
                    st.price[(t, g)],
                    st.month_requests[(t, g)],
                    st.month_sold[(t, g)]
                );
            }
        }
        sim::end_year(&mut s);
    }
}
