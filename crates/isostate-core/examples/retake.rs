//! The rulers a landing is read by, on one history (supply.md, piece 3, 21
//! December 2026).
//!
//! A history played as the game's window plays it (`save::Game`), month by
//! month. A line a year: the processor's seconds (the whole program's, every
//! thread: run it with `ISOSTATE_THREADS=1`, as docs/designs/speed.md's tables
//! were) and the clock's, the people, the works' records alive and their
//! shops, the towns, the months somebody somewhere went hungry, what the wage
//! buys (the game's chart) and the months of grain a month's wage buys, the
//! share in towns, the hands on the land, the goods made, the made goods'
//! unmet share by the year's books (the Goods panel's, at the towns' prices),
//! the works that have held an order over a twentieth of their plant for a
//! year or more, and the records with under one hand. Then the half-centuries:
//! the people at the mark, the hungry months in it, and the middle and the
//! slowest year's seconds.
//!
//! It reads only what main's core has too, so that the same file measures a
//! branch and main beside it; but for `--dear`, which reads the price the
//! month's kitchens pay where a shelf of grain is short (`line::kitchen`,
//! docs/rules/prices.md, "What the land grows", since 21 December 2026).
//!
//! `--dear N` adds a line a month for the N most peopled towns, `K`: grain's
//! price there (the line's, a cost) and what the kitchens pay; and a line a
//! year, `D`: the town-months of the year in which the kitchens paid over a
//! tenth more than the town's price and over twice it, the dearest of them,
//! and the year's mean prices of grain (the line's and the kitchens'), fodder
//! and meat in the largest town; and at each half-century's end a line `B` for
//! each good the land grows: the town-months in which the town's land had steps
//! on the line, those in which a kept load's worth ended them (the reach), and
//! those in which the month's buyers took all of the dearest of them, so that
//! the land's price would have stood higher but for the reach.
//!
//!     ISOSTATE_THREADS=1 cargo run --profile work -p isostate-core --example retake -- \
//!         --seed 7 --start half --end 2050 [--saves DIR --at 1900,1950] [--unmet 12]
//!     ... --example retake -- --open DIR/p7-half-1900.isosave --end 1900 --unmet 12
//!
//! `--unmet N` adds, at every fiftieth year and the last (and at once on a save
//! opened with `--open`, its own build's saves only), the N made goods with the
//! most unmet value in the year's books: what was asked, what of it did not
//! come, and what was made, at the towns' prices.
#![allow(non_snake_case)]
use std::time::Instant;

use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Switches};
use isostate_core::state_file::Packed;
use isostate_core::turn_times::process_cpu_seconds;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let end: i64 = arg("--end").map_or(2050, |s| s.parse().expect("a year"));
    let saves = arg("--saves").map(std::path::PathBuf::from);
    let at: Vec<i64> = arg("--at").map_or_else(Vec::new, |s| s.split(',').map(|y| y.parse().expect("a year")).collect());
    let top: usize = arg("--unmet").map_or(0, |s| s.parse().expect("a count"));
    let dear: usize = arg("--dear").map_or(0, |s| s.parse().expect("a count"));
    // `--stop Y`: play to Y and no further (a game is made to end in 1900 or after)
    let stop: i64 = arg("--stop").map_or(end, |s| s.parse().expect("a year"));
    let mut g = match arg("--open") {
        Some(path) => {
            let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(&path)).expect("the save");
            g
        }
        None => Game::begin_with(Rules::Game, seed, 0, end, &start, Switches::default(), &Default::default()).expect("a start"),
    };
    let key = isostate_core::goods_groups::Key::of(&g.sim.content);
    let by_works: Vec<bool> = (0..g.sim.content.G).map(|k| g.sim.content.method_out.contains(&k)).collect();
    // the made goods with the most unmet value in the last year of the books
    let unmet_by_good = |g: &Game, top: usize| {
        let (st, C) = (&g.sim.st, &g.sim.content);
        let Some(b) = isostate_core::goods_groups::year_of_books(&key, C, &st.acct.hist, st.acct.hist.n.saturating_sub(1)) else { return };
        let mut v: Vec<usize> = (0..C.G).filter(|&k| by_works[k] && b.goods[k].unmet > 0.0).collect();
        v.sort_by(|&x, &y| b.goods[y].unmet.total_cmp(&b.goods[x].unmet).then(x.cmp(&y)));
        let all: f64 = v.iter().map(|&k| b.goods[k].unmet).sum();
        for &k in v.iter().take(top) {
            let f = &b.goods[k];
            println!("  UNMET {} {}: asked {:.0}, unmet {:.0} ({:.0}% of it, {:.1}% of all the made goods' unmet), made {:.0}", g.last_year(), C.good_name[k], f.demand, f.unmet, 100.0 * f.unmet_share(), 100.0 * f.unmet / all.max(1e-300), f.output);
        }
    };
    if top > 0 && arg("--open").is_some() {
        unmet_by_good(&g, top);
    }
    // months each works has held an order over a twentieth of its plant, without a break
    let mut waited: Vec<u32> = Vec::new();
    // (year, cpu, clock, people, hungry)
    let mut rows: Vec<(i64, f64, f64, f64, f64)> = Vec::new();
    let mut stopped = None;
    // the land's reach, by good: (the half-century's end, town-months laid, ended by the reach, bound)
    let land_goods: Vec<usize> = (0..g.sim.content.G).filter(|&k| g.sim.st.line.land.get(k).copied().unwrap_or(false)).collect();
    let mut bound: Vec<Vec<(i64, usize, usize, usize)>> = vec![Vec::new(); land_goods.len()];
    'years: while g.last_year() < end.min(stop) {
        let (c0, t0) = (process_cpu_seconds(), Instant::now());
        let mut hungry = 0usize;
        let mut baskets = isostate_core::basket::Sums::default();
        // the dear months of the year: town-months counted, those over a tenth and over
        // twice, the dearest (ratio, town, month), and the largest town's sums
        let mut dm = (0usize, 0usize, 0usize, (1.0f64, usize::MAX, 0usize), [0.0f64; 4], 0usize);
        loop {
            let done = match g.month() {
                Ok(d) => d,
                Err(e) => {
                    stopped = Some(format!("{}: {e}", g.last_year() + 1));
                    break 'years;
                }
            };
            let st = &g.sim.st;
            hungry += (st.engel.meals.month.hungry > 0.0) as usize;
            baskets.add_month(st, &g.sim.content, &g.sim.params);
            if dear > 0 {
                let C = &g.sim.content;
                let mark = ((g.last_year() + 1 - 1751).div_euclid(50) + 1) * 50 + 1750;
                for (j, &k) in land_goods.iter().enumerate() {
                    if bound[j].last().is_none_or(|x| x.0 != mark) {
                        bound[j].push((mark, 0, 0, 0));
                    }
                    let at = bound[j].last_mut().expect("a half-century");
                    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
                        let i = t * C.G + k;
                        let r = st.line.land_reach.get(i).copied().unwrap_or(f64::NAN);
                        at.1 += !r.is_nan() as usize;
                        at.2 += r.is_finite() as usize;
                        at.3 += st.line.land_bound.get(i).copied().unwrap_or(false) as usize;
                    }
                }
                let grain = C.gi("grain");
                let kitchen = isostate_core::line::kitchen(st, &st.price);
                let paid = |t: usize| kitchen.as_ref().map_or(st.price[(t, grain)], |k| k[(t, grain)]);
                let mut towns: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t] && st.price[(t, grain)].is_finite() && st.price[(t, grain)] > 0.0).collect();
                towns.sort_by(|&a, &b| st.pop[b].total_cmp(&st.pop[a]).then(a.cmp(&b)));
                let month = dm.5;
                for &t in &towns {
                    let r = paid(t) / st.price[(t, grain)];
                    dm.0 += 1;
                    dm.1 += (r > 1.1) as usize;
                    dm.2 += (r > 2.0) as usize;
                    if r > dm.3.0 {
                        dm.3 = (r, t, month);
                    }
                }
                if let Some(&t) = towns.first() {
                    let at = |name: &str| C.good_name.iter().position(|n| n == name).map_or(f64::NAN, |k| st.price[(t, k)]);
                    dm.4[0] += st.price[(t, grain)];
                    dm.4[1] += paid(t);
                    dm.4[2] += at("grass");
                    dm.4[3] += at("meat");
                }
                let cols: Vec<String> = towns.iter().take(dear).map(|&t| format!("{} line {:.4} kitchen {:.4}", st.town_name[t], st.price[(t, grain)], paid(t))).collect();
                println!("K {} m{} {}", g.last_year() + 1, month, cols.join(" | "));
                dm.5 += 1;
            }
            waited.resize(st.F_count, 0);
            for f in 0..st.F_count {
                let o = st.f_order_K.get(f).copied().unwrap_or(0.0);
                waited[f] = if st.f_alive[f] && o > 0.05 * (st.f_K[f] + o) { waited[f] + 1 } else { 0 };
            }
            if done {
                break;
            }
        }
        g.turn();
        let (cpu, clock) = (process_cpu_seconds() - c0, t0.elapsed().as_secs_f64());
        let y = isostate_core::report::read_year(&g.sim, hungry, &baskets, Some(cpu));
        let (st, C) = (&g.sim.st, &g.sim.content);
        let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
        let long = alive.iter().filter(|&&f| waited.get(f).copied().unwrap_or(0) >= 12).count();
        let idle = alive.iter().filter(|&&f| st.f_labor[f] < 1.0).count();
        let unmet = isostate_core::goods_groups::year_of_books(&key, C, &st.acct.hist, st.acct.hist.n.saturating_sub(1)).map_or(f64::NAN, |b| {
            let (u, d) = (0..C.G).filter(|&k| by_works[k]).fold((0.0, 0.0), |(u, d), k| (u + b.goods[k].unmet, d + b.goods[k].demand));
            if d > 0.0 { u / d } else { f64::NAN }
        });
        println!(
            "{} cpu {cpu:.2} clock {clock:.2} people {:.0} records {} shops {:.0} towns {:.0} hungry {hungry} real {:.3} wage/grain {:.2} urban {:.1}% land {:.1}% goods {:.0} unmet {:.1}% waiting {long} underone {idle} living {:.2} allen {:.2}",
            y.year,
            y.v[0],
            alive.len(),
            y.v[6],
            y.v[4],
            y.v[2],
            y.v[12],
            100.0 * y.v[1],
            100.0 * y.v[17],
            y.v[5],
            100.0 * unmet,
            y.v[11],
            y.v[18]
        );
        if dear > 0 && dm.5 > 0 {
            let n = dm.5 as f64;
            let big = (0..st.T_max).filter(|&t| st.town_active[t]).max_by(|&a, &b| st.pop[a].total_cmp(&st.pop[b]).then(b.cmp(&a)));
            println!(
                "D {} grain: {} town-months, the kitchens paid over a tenth more in {} and over twice in {}; the dearest {:.2} times ({}, m{}); the largest town ({}): grain {:.4}, the kitchens' {:.4}, fodder {:.4}, meat {:.4}",
                y.year,
                dm.0,
                dm.1,
                dm.2,
                dm.3.0,
                if dm.3.1 == usize::MAX { "none" } else { st.town_name[dm.3.1].as_str() },
                dm.3.2,
                big.map_or("none", |t| st.town_name[t].as_str()),
                dm.4[0] / n,
                dm.4[1] / n,
                dm.4[2] / n,
                dm.4[3] / n
            );
        }
        rows.push((y.year, cpu, clock, y.v[0], hungry as f64));
        if top > 0 && (y.year % 50 == 0 || y.year == end) {
            unmet_by_good(&g, top);
        }
        if let Some(dir) = &saves {
            if at.contains(&y.year) {
                std::fs::create_dir_all(dir).expect("the saves' folder");
                let path = dir.join(format!("p{seed}-{start}-{}.isosave", y.year));
                save::write_file(&path, &g, "speed", false, None, 0, &Packed::default()).expect("a save");
            }
        }
    }
    match &stopped {
        Some(e) => println!("STOPPED: {e}"),
        None => println!("the money check held every month"),
    }
    for (j, &k) in land_goods.iter().enumerate() {
        for &(mark, laid, cut, took) in &bound[j] {
            if laid > 0 {
                println!(
                    "B to {mark} {}: the land had steps in {laid} town-months; a kept load's worth ended them in {cut} ({:.1}%); the buyers took all of the dearest in {took} ({:.1}%)",
                    g.sim.content.good_name[k],
                    100.0 * cut as f64 / laid as f64,
                    100.0 * took as f64 / laid as f64
                );
            }
        }
    }
    let middle = |mut v: Vec<f64>| -> f64 {
        v.retain(|x| x.is_finite());
        v.sort_by(|a, b| a.total_cmp(b));
        v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
    };
    let mut lo = 1750;
    while rows.iter().any(|r| r.0 > lo) {
        // (the half-century to a mark: the years after the last mark, to it)
        let ys: Vec<&(i64, f64, f64, f64, f64)> = rows.iter().filter(|r| if lo == 1750 { r.0 <= 1800 } else { r.0 > lo && r.0 <= lo + 50 }).collect();
        if let Some(last) = ys.last() {
            let slow = ys.iter().fold((0.0f64, 0i64), |a, r| if r.1 > a.0 { (r.1, r.0) } else { a });
            println!(
                "to {}: people {:.0}; hungry months {:.0}; processor {:.2} s a year at the middle, slowest {:.2} ({}); clock {:.2} at the middle",
                last.0,
                last.3,
                ys.iter().map(|r| r.4).sum::<f64>(),
                middle(ys.iter().map(|r| r.1).collect()),
                slow.0,
                slow.1,
                middle(ys.iter().map(|r| r.2).collect())
            );
        }
        lo += 50;
    }
}
