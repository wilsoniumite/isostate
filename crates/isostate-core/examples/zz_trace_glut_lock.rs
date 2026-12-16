//! switch-trace, fault 1 in the game itself: how much of the works' capacity
//! stands idle behind the merchants' brake while its margin is good, and how
//! much of that is the lock the saw pits of the matter world are in: the
//! town's stock of the good is past `glut_stop_months` of its sales, so the
//! merchants take nothing (`prices::take_from`), nothing is made, the month's
//! flow term carries the price's anchor to its ceiling (`prices::mark`), and at
//! that price the sales stay too small for the stock ever to come back under
//! the brake.
//!
//! Plays each area to the end year, month by month, and for every works with
//! capacity reckons, as `econ::step_month` does for its hands, its margin's
//! sigmoid and the merchants' take. A CSV on standard output, one line an area,
//! a decade and a good: the capacity-months in all, those the merchants turn
//! wholly away (take under 0.01), those of them with a margin the works would
//! run on (sigmoid over a half), and those of them in the lock (the anchor at
//! its ceiling and the stock past `glut_stop_months`).
//!
//!     cargo run --profile work -p isostate-core --example zz_trace_glut_lock -- \
//!         [--seeds gate] [--start settled] [--params FILE] [--end-year 2050] [--jobs 4] > OUT.csv
//!
//! market-mends added the last two columns: of the locked, those whose town's
//! market met nine tenths of its asking that month (`watch_markets`), so that
//! the lock proper (a market selling from a long stock) is told from a shortage
//! whose first small delivery is many months of the sales the bare shelf cut.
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
    println!("seed,decade,good,cap_months,turned_away,turned_away_margin,locked,locked_works_months,locked_met,locked_met_works_months");
    let mut all = out.into_inner().unwrap();
    all.sort();
    for l in all {
        println!("{l}");
    }
}

fn one(P: &Params, content: Content, seed: u64, end: i64) -> Vec<String> {
    let mut s = sim::try_start(P, content).unwrap();
    s.st.watch_markets = true;
    // (decade, good) -> [capacity-months, turned away, of which with margin, of which locked, works-months locked]
    let mut acc: BTreeMap<(i64, usize), [f64; 7]> = BTreeMap::new();
    while s.year <= end {
        for month in 0..12 {
            sim::run_month(&mut s, month).unwrap();
            let (st, C, P) = (&s.st, &s.content, &s.params);
            let fi: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_K[f] > 1e-9).collect();
            if fi.is_empty() {
                continue;
            }
            let ms: Vec<usize> = fi.iter().map(|&f| st.f_method[f]).collect();
            let K: Vec<f64> = fi.iter().map(|&f| st.f_K[f]).collect();
            let prod: Vec<f64> = fi.iter().map(|&f| st.f_prod[f]).collect();
            let (ain, _h, mut l) = econ::firm_coefficients(C, &ms, &K, &prod);
            let cells: Vec<usize> = fi.iter().map(|&f| st.f_cell[f]).collect();
            works::walk_to_work(st, P, &cells, &mut l);
            for (j, &f) in fi.iter().enumerate() {
                let (t, m, c) = (st.f_town[f], ms[j], cells[j]);
                let g = C.method_out[m];
                let take = prices::take_from(&P.prices, st.inv[(t, g)], st.outflow[(t, g)], K[j]);
                let e = acc.entry(((s.year / 10) * 10, g)).or_insert([0.0; 7]);
                e[0] += K[j];
                if take >= 0.01 {
                    continue;
                }
                e[1] += K[j];
                let pout = content::revenue(&C.method_outputs[m], |g| st.price[(t, g)] - carriage::freight_at(st, P, t) * C.weight[g] * st.dcatch[c]);
                let nonlabor: f64 = (0..C.G).map(|g| ain[(j, g)] * (st.price[(t, g)] + st.delta[(g, c)]).max(0.25 * st.price[(t, g)])).sum();
                let mm = pout - nonlabor - l[j] * st.wage[t];
                let sg = econ::sigmoid((mm / pout.max(1e-9) - P.util_target_margin) / P.util_band) * if pout > 0.0 { 1.0 } else { 0.0 };
                if sg <= 0.5 {
                    continue;
                }
                e[2] += K[j];
                let months = st.inv[(t, g)] / st.outflow[(t, g)].max(1e-12);
                if st.price_anchor[(t, g)] >= 0.98 * longrun::ceiling(st, P, C, g) && months > P.prices.glut_stop_months {
                    e[3] += K[j];
                    e[4] += 1.0;
                    if st.month_sold.rows > t && st.month_sold[(t, g)] >= 0.9 * st.month_requests[(t, g)] {
                        e[5] += K[j];
                        e[6] += 1.0;
                    }
                }
            }
        }
        sim::end_year(&mut s);
    }
    let C = &s.content;
    acc.into_iter().map(|((d, g), e)| format!("{seed},{d},{},{:.1},{:.1},{:.1},{:.1},{},{:.1},{}", C.good_name[g], e[0], e[1], e[2], e[3], e[4], e[5], e[6])).collect()
}
