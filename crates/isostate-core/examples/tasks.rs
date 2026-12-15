//! The machines for tasks on some islands, a line a year (docs/rules/tasks.md).
//!
//!     cargo run --release -p isostate-core --example tasks -- [--seeds 1-8] [--end-year 2050]
//!         [--families 6] [--off] [--experimental] [--json '{"hurdle": 0.15}'] [--from 1895] [--csv FILE]
//!
//! Each island is played under the game's rules on a thread of its own. For
//! every year from `--from` it prints, and writes to `--csv`: the quality of
//! the works' machine (the electric drive where the tree lays it, else the
//! hoist; nothing until found), the share of the works' hauling machines
//! in place do, the same at the pits and quarries (`tasks.land`), the share
//! of each the works and pits mean them to do ("A machine works once it
//! stands"), the towns' target for it, the wage over a unit's cost (the
//! waterline), the margin's gap, the machines' book in years of the wage
//! bill, the shares of hands on the land and in the works, the share living
//! in towns, and the island's mean wage and price of machinery and coal.
//! `--off` plays with the rule off; `--experimental` lays the experimental
//! rules (experimental.rs) on the game's; `--json` lays settings over both.
//!
//! The quality: off `tasks.rungs`, the island's one quality, grown by the
//! use's `pace` from its find up to its `cap`. Under `tasks.rungs`
//! (docs/rules/tasks.md, "Rungs"; in the experimental rules since 15 December
//! 2026) no pace is read: each town has its own quality from the rungs it
//! knows, and the column is the towns' mean weighted by their people, read
//! from the record (`Record::use_quality`), as are the two last columns, the
//! rungs the towns know of the machine's ladder (the same mean) and the
//! ladder's length. Off, those two are 1 and 1 once the use is found.
#![allow(non_snake_case)]
use isostate_globe::m;
use isostate_core::observer::annual;
use isostate_core::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut seeds, mut families, mut end_year, mut csv, mut off, mut json, mut from, mut experimental) = (vec![7u64], 6usize, None, None::<String>, false, None::<String>, 1895i64, false);
    let mut i = 0;
    while i < args.len() {
        let next = || args.get(i + 1).cloned().expect("a value after the option");
        match args[i].as_str() {
            "--seeds" => {
                let s = next();
                seeds = match s.split_once('-') {
                    Some((a, b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect(),
                    None => s.split(',').map(|x| x.parse().unwrap()).collect(),
                }
            }
            "--families" => families = next().parse().unwrap(),
            "--end-year" => end_year = Some(next().parse().unwrap()),
            "--csv" => csv = Some(next()),
            "--json" => json = Some(next()),
            "--from" => from = next().parse().unwrap(),
            "--off" => {
                off = true;
                i += 1;
                continue;
            }
            "--experimental" => {
                experimental = true;
                i += 1;
                continue;
            }
            other => panic!("unknown option {other}"),
        }
        i += 2;
    }
    let mut P = Rules::Game.params();
    if experimental {
        experimental::lay(&mut P).expect("the experimental rules are laid");
    }
    if let Some(j) = &json {
        P = P.with_json_overrides(j).expect("the settings are known");
    }
    P.n_families = families;
    P.end_year = end_year;
    if off {
        P.tasks.enabled = false;
    }
    let handles: Vec<_> = seeds
        .iter()
        .map(|&seed| {
            let mut P = P.clone();
            P.seed = seed;
            std::thread::spawn(move || {
                let r = sim::run_with(&P, Rules::Game.content(), false, true).expect("money is conserved every month");
                rows(&r, seed, from)
            })
        })
        .collect();
    let head = "seed,year,quality,auto_haul,auto_haul_pits,aim_haul,aim_haul_pits,target_haul,waterline,margin_gap,machines_years,land_share,works_share,urban_share,wage,price_machinery,price_coal,elec_to_machines,rungs,rungs_of";
    let mut out = vec![head.to_string()];
    for h in handles {
        let rs = h.join().expect("a run");
        for r in &rs {
            println!("{}", r.replace(',', "  "));
        }
        out.extend(rs);
    }
    if let Some(path) = csv {
        std::fs::write(&path, out.join("\n") + "\n").expect("the csv is written");
    }
}

fn rows(r: &RunResult, seed: u64, from: i64) -> Vec<String> {
    let (st, C) = (&r.state, &r.content);
    let y0 = C.start_year;
    let s = |name: &str, y: i64| st.series.index.get(name).map_or(f64::NAN, |&k| annual(&st.series.data[k], y0, y));
    let ratio = |a: f64, b: f64| if b.abs() > 1e-12 { a / b } else { f64::NAN };
    let mut out = Vec::new();
    for t in st.tasks.years.iter().filter(|t| t.year >= from) {
        let y = t.year;
        // the works' machine: the electric drive where it is laid, else the hoist
        let w = C.tasks.uses.iter().position(|u| u.on_works).unwrap_or(0);
        let found = matches!(st.tasks.found.get(w), Some(&f) if f >= 0 && f <= y);
        let (q, rungs, rungs_of) = if !found {
            (f64::NAN, f64::NAN, f64::NAN)
        } else if r.params.tasks.rungs {
            // each town's own, from the rungs it knows: the towns' mean by their people
            let (q, rungs) = by_town(r, y, w);
            (q, rungs, C.tasks.uses[w].rungs.len() as f64)
        } else {
            let f = st.tasks.found[w];
            (m::powf(1.0 + C.tasks.uses[w].pace, (y - f) as f64).min(C.tasks.uses[w].cap), 1.0, 1.0)
        };
        let bill = st.acct.years.iter().find(|a| a.year == y).map_or(f64::NAN, |a| a.wage_bill);
        // of the electricity made in the year, the share machines ran on (nothing without electricity)
        let elec = C.good_index.get("electricity").map_or(f64::NAN, |&g| {
            let col = accounts::GOODS_FIELDS.iter().position(|&n| n == "made").unwrap();
            let book = st.acct.years.iter().position(|b| b.year == y).and_then(|k| st.acct.year(k));
            let made: f64 = book.map_or(f64::NAN, |b| (0..st.T_max).map(|t| b.goods[(t * C.G + g) * accounts::KG + col] as f64).sum());
            ratio(t.run_used.get(g).copied().unwrap_or(0.0), made)
        });
        let pits = (0..C.NS.min(t.land_work.len())).filter(|&k| mines::is_extractive(C, k));
        let (ph, pa, pw) = pits.fold((0.0, 0.0, 0.0), |(h, a, w), k| (h + t.land_held[k][0], a + t.land_aim.get(k).map_or(0.0, |r| r[0]), w + t.land_work[k][0]));
        out.push(format!(
            "{seed},{y},{q:.3},{:.4},{:.4},{:.4},{:.4},{:.4},{:.3},{:.3},{:.3},{:.4},{:.4},{:.4},{:.3},{:.3},{:.3},{elec:.4},{rungs:.2},{rungs_of}",
            ratio(t.held[0], t.work[0]),
            ratio(ph, pw),
            ratio(t.aim[0], t.work[0]),
            ratio(pa, pw),
            t.target[0],
            t.waterline[0],
            t.margin_gap[0],
            ratio(t.book, bill),
            s("ag_share", y),
            s("ind_share", y),
            s("urban_share", y),
            s("wage", y),
            s("price_machinery", y),
            s("price_coal", y),
        ));
    }
    out
}

/// Use `u`'s quality and rungs known in year `y` under `tasks.rungs`, each the
/// mean over the towns standing that know the use, weighted by their people,
/// from the record the run kept at the year's end.
fn by_town(r: &RunResult, y: i64, u: usize) -> (f64, f64) {
    let rec = &r.rec;
    let (T, nu) = (rec.T, record::kept_uses(&r.content, &r.params));
    let k = (y - r.content.start_year) as usize;
    let (mut w, mut q, mut n) = (0.0, 0.0, 0.0);
    for t in 0..T {
        let i = (k * T + t) * nu + u;
        let (Some(&qt), Some(&nt)) = (rec.use_quality.get(i), rec.use_rungs.get(i)) else { continue };
        let pop = rec.town_pop.get(k * T + t).copied().unwrap_or(0.0) as f64;
        if rec.town_active.get(k * T + t) != Some(&1) || !qt.is_finite() || pop <= 0.0 {
            continue;
        }
        w += pop;
        q += pop * qt as f64;
        n += pop * nt as f64;
    }
    if w > 0.0 { (q / w, n / w) } else { (f64::NAN, f64::NAN) }
}
