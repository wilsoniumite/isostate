//! The trial of goods made together (docs/rules/joint.md, "The trial"): the
//! gate's eight areas from both starts to 2050, a line a town a year, with what
//! the bar and the trial's tables read: the year's mean price of coke, gas,
//! mutton, wool, coal and grain; what each town offered of coke, gas, mutton and
//! wool (kept and thrown) and what it threw away; the gasworks' capacity and
//! runs; the pasture's land and the land's land and hands; and what the
//! households and landlords ate of grain and mutton.
//!
//!     cargo run --profile work -p isostate-core --example joint_trial -- OUT.csv [--params FILE] [--set key=value]... [--jobs N] [--end YEAR]
//!
//! Played as `isostate-core sweep --seeds gate --rules game --families 6
//! --start settled,landfall` plays them; the planets are read from the cache
//! `ISOSTATE_GLOBE_CACHE` names, as the sweep's are. A good the content does
//! not have is written as nothing (the game has no coke and no mutton).
#![allow(non_snake_case)]

use std::fmt::Write as _;
use std::sync::Mutex;

use isostate_core::*;

const GOODS: [&str; 6] = ["coke", "gas", "mutton", "wool", "coal", "grain"];
const MADE: [&str; 4] = ["coke", "gas", "mutton", "wool"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().expect("OUT.csv").clone();
    let (mut file, mut sets, mut jobs, mut end) = (None, Vec::new(), 8usize, 2050i64);
    let mut k = 1;
    while k < args.len() {
        let v = args.get(k + 1).cloned().unwrap_or_default();
        match args[k].as_str() {
            "--params" => file = Some(v),
            "--set" => sets.push(v),
            "--jobs" => jobs = v.parse().unwrap(),
            "--end" => end = v.parse().unwrap(),
            a => panic!("unknown argument {a}"),
        }
        k += 2;
    }
    let mut runs = Vec::new();
    for start in ["settled", "landfall"] {
        for &(seed, words, _) in globeland::GATE_AREAS.iter() {
            runs.push((start, seed, words));
        }
    }
    let header = {
        let mut h = String::from("start,seed,year,town,pop");
        for g in GOODS {
            let _ = write!(h, ",p_{g}");
        }
        for g in MADE {
            let _ = write!(h, ",made_{g},thrown_{g}");
        }
        h + ",K_gasworks,runs_gasworks,land_pasture,land_all,hands_land,food_grain,food_mutton\n"
    };
    let rows: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());
    let next = Mutex::new(0usize);
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                let Some(&(start, seed, words)) = runs.get(i) else { return };
                let mut P = match &file {
                    Some(f) => default_params().load_over(std::path::Path::new(f)).unwrap(),
                    None => default_params(),
                };
                for kv in &sets {
                    let (key, v) = kv.split_once('=').unwrap();
                    P = sweep::set_field(&P, key, &sweep::parse_value(v)).unwrap();
                }
                P.seed = seed;
                P.n_families = 6;
                P.end_year = Some(end);
                if !words.is_empty() {
                    island::Island::parse(words).unwrap().set(&mut P).unwrap();
                }
                landfall::set_start(&mut P, start).unwrap();
                let text = one(&P, start, seed);
                eprintln!("{start} {seed}: done");
                rows.lock().unwrap().push((i, text));
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|r| r.0);
    let body: String = rows.into_iter().map(|r| r.1).collect();
    std::fs::write(&out, header + &body).unwrap();
}

/// One run, a line a town a year.
fn one(P: &Params, start: &str, seed: u64) -> String {
    let mut s = sim::try_start(P, default_content()).unwrap_or_else(|e| panic!("{start} {seed}: {e}"));
    let C = s.content.clone();
    let g = |n: &str| C.good_index.get(n).copied();
    let goods: Vec<Option<usize>> = GOODS.iter().map(|n| g(n)).collect();
    let made: Vec<Option<usize>> = MADE.iter().map(|n| g(n)).collect();
    let food = C.service_name.iter().position(|n| n == "food").unwrap();
    let gasworks = C.method_name.iter().position(|n| n == "gasworks").unwrap();
    let pasture = C.sector_name.iter().position(|n| n == "pasture").unwrap();
    let T = s.st.T_max;
    let mut out = String::new();
    while s.year <= P.end_year.unwrap() {
        let year = s.year;
        let (mut eat_g, mut eat_m, mut hands) = (vec![0.0; T], vec![0.0; T], vec![0.0; T]);
        let q0 = s.st.method_Q[gasworks];
        for month in 0..12 {
            sim::run_month(&mut s, month).unwrap_or_else(|e| panic!("{start} {seed} {year}: {e}"));
            let st = &s.st;
            for t in 0..T {
                let got = |x: usize| st.month_stats.hh_got[(t, x)] + st.month_stats.lord_got[(t, x)];
                eat_g[t] += got(g("grain").unwrap()) * C.props[(g("grain").unwrap(), food)];
                if let Some(m) = g("mutton") {
                    eat_m[t] += got(m) * C.props[(m, food)];
                }
            }
            for (u, &t) in st.ex_town.iter().enumerate() {
                hands[t] += st.ex_labor[u] / 12.0;
            }
        }
        sim::end_year(&mut s);
        let st = &s.st;
        let runs = st.method_Q[gasworks] - q0;
        let jy = st.joint.years.last();
        for t in (0..T).filter(|&t| st.town_active[t]) {
            let _ = write!(out, "{start},{seed},{year},{t},{:.1}", st.pop[t]);
            for x in &goods {
                match x {
                    Some(x) => {
                        let _ = write!(out, ",{:.6e}", st.pbar[(t, *x)]);
                    }
                    None => out.push(','),
                }
            }
            for x in &made {
                match x {
                    Some(x) => {
                        let (offered, thrown) = match jy.filter(|_| joint::made_together(st, *x)) {
                            Some(y) => (y.offered[(t, *x)], y.thrown[(t, *x)]),
                            None => (st.town_prod_year[(t, *x)], 0.0),
                        };
                        let _ = write!(out, ",{offered:.6e},{thrown:.6e}");
                    }
                    None => out.push_str(",,"),
                }
            }
            let K: f64 = (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_town[f] == t && st.f_method[f] == gasworks).map(|f| st.f_K[f]).sum();
            let (mut lp, mut la) = (0.0, 0.0);
            for u in 0..st.ex_town.len() {
                if st.ex_town[u] == t {
                    la += st.ex_lam[u];
                    if st.ex_sector[u] == pasture {
                        lp += st.ex_lam[u];
                    }
                }
            }
            // the gasworks' runs are the island's; written on every town's line of the year
            let _ = writeln!(out, ",{K:.6e},{runs:.6e},{lp:.6e},{la:.6e},{:.6e},{:.6e},{:.6e}", hands[t], eat_g[t], eat_m[t]);
        }
    }
    out
}
