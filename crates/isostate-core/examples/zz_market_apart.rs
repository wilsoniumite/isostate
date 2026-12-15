//! market-mends: why prices stay apart by more than carriage. Plays each area
//! month by month and, at the end of every month, reckons next month's trade
//! from the state as `econ::step_month` will (the carriage, the gap, the share
//! of the cheaper town's stock each route wants, and the cap on what it may
//! send), and for every pair of towns and good whose prices are apart by more
//! than 1.1 times the carriage while the cheaper town holds stock, says which
//! bound held the trade: the cap on the stock (`trade_cap`), the clamp on the
//! gap's share of the price (0.5), or neither (the trade's brake, `trade_k`,
//! in proportion to the gap). And how the cheaper town's own price reads its
//! stock: as short or as long.
//!
//! A CSV on standard output, one line an area, a decade, a class: pair-good-months
//! apart, the median and ninetieth centile of the gap over the carriage, the
//! median of the gap's share of the dearer price, of the cheaper town's months of
//! stock, and the share of them where the cheaper town's stock reads long.
//!
//!     cargo run --profile work -p isostate-core --example zz_market_apart -- \
//!         [--seeds gate] [--start settled] [--params FILE] [--end-year 2050] [--jobs 4] > OUT.csv
//!
//! Changes nothing in the runs.
#![allow(non_snake_case)]
use isostate_core::*;
use std::collections::BTreeMap;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (mut seeds, mut start, mut params, mut end, mut jobs) = ("gate".to_string(), "settled".to_string(), None::<String>, 2050i64, 4usize);
    let mut i = 0;
    while i < a.len() {
        let v = a.get(i + 1).cloned().expect("a value after the option");
        match a[i].as_str() {
            "--seeds" => seeds = v,
            "--start" => start = v,
            "--params" => params = Some(v),
            "--end-year" => end = v.parse().unwrap(),
            "--jobs" => jobs = v.parse().unwrap(),
            o => panic!("unknown option {o}"),
        }
        i += 2;
    }
    let endw = end.to_string();
    let mut args: Vec<String> = ["--seeds", &seeds, "--rules", "game", "--families", "6", "--out", "unused", "--quiet", "--start", &start, "--end-year", &endw].iter().map(|s| s.to_string()).collect();
    if let Some(p) = &params {
        args.push("--params".into());
        args.push(p.clone());
    }
    let o = sweep::parse_args(&args).unwrap();
    let plan = sweep::plan(&o).unwrap();
    let todo: Vec<u64> = o.seeds.clone();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::<String>::new());
    std::thread::scope(|scope| {
        for _ in 0..jobs.min(todo.len()).max(1) {
            scope.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&seed) = todo.get(k) else { break };
                let mut P = plan.settings[0].params.clone();
                P.seed = seed;
                if let Some((_, island)) = o.own.iter().find(|(s, _)| *s == seed) {
                    island.set(&mut P).unwrap();
                }
                let lines = one(&P, plan.content.clone(), seed, end);
                out.lock().unwrap().extend(lines);
                eprintln!("seed {seed} done");
            });
        }
    });
    println!("seed,decade,class,months_apart,ratio_median,ratio_p90,gap_share_median,stock_months_median,cheap_reads_long");
    let mut all = out.into_inner().unwrap();
    all.sort();
    for l in all {
        println!("{l}");
    }
}

fn q(v: &mut [f64], p: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f64 * p).round() as usize]
}

fn one(P: &Params, content: Content, seed: u64, end: i64) -> Vec<String> {
    let mut s = sim::try_start(P, content).unwrap();
    // (decade, class) -> (ratios, gap shares, stock months, reads long)
    let mut acc: BTreeMap<(i64, &'static str), (Vec<f64>, Vec<f64>, Vec<f64>, usize)> = BTreeMap::new();
    while s.year <= end {
        for month in 0..12 {
            sim::run_month(&mut s, month).unwrap();
            let (st, C, P) = (&s.st, &s.content, &s.params);
            let A: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).collect();
            if A.len() < 2 {
                continue;
            }
            let tg = tree::traded_goods(C);
            for &g in &tg {
                for &ti in &A {
                    let inv = st.inv[(ti, g)];
                    if !(inv > 0.0) {
                        continue;
                    }
                    let pi = st.price[(ti, g)];
                    // each route's want, as the trade reckons it
                    let mut rows: Vec<(f64, f64, f64)> = Vec::new(); // (ratio, gap share, frac clamped?)
                    let mut tot = 0.0;
                    for &tj in &A {
                        if ti == tj {
                            continue;
                        }
                        let c0 = st.town_cost[(ti, tj)];
                        let c = if c0.is_finite() { c0 } else { 1e9 };
                        let tau = carriage::freight_at(st, P, ti) * C.weight[g] * c + P.handling * pi;
                        let pj = st.price[(tj, g)];
                        let gap = pj - pi - tau;
                        if gap <= 0.0 {
                            continue;
                        }
                        let share = gap / pj.max(1e-9);
                        tot += share.clamp(0.0, 0.5) * P.trade_k * inv;
                        if pj - pi > 1.1 * tau {
                            rows.push(((pj - pi) / tau.max(1e-300), share, if share > 0.5 { 1.0 } else { 0.0 }));
                        }
                    }
                    if rows.is_empty() {
                        continue;
                    }
                    let capped = tot > P.trade_cap * inv;
                    let of = st.outflow[(ti, g)];
                    let months = inv / of.max(1e-12);
                    let long = tree::price_gap(C, P, g, inv, of, 0.0, 0.0) < 0.0;
                    for (r, sh, cl) in rows {
                        let class = if capped { "cap" } else if cl > 0.0 { "clamp" } else { "brake" };
                        let e = acc.entry(((s.year / 10) * 10, class)).or_default();
                        e.0.push(r);
                        e.1.push(sh);
                        e.2.push(months);
                        if long {
                            e.3 += 1;
                        }
                    }
                }
            }
        }
        sim::end_year(&mut s);
    }
    acc.into_iter()
        .map(|((d, c), (mut r, mut sh, mut mo, long))| {
            let n = r.len();
            format!("{seed},{d},{c},{n},{:.3},{:.3},{:.4},{:.3},{:.3}", q(&mut r, 0.5), q(&mut r, 0.9), q(&mut sh, 0.5), q(&mut mo, 0.5), long as f64 / n.max(1) as f64)
        })
        .collect()
}
