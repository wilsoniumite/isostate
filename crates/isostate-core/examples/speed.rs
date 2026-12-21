//! A year's seconds read from a save, so that a reading costs minutes
//! (supply.md, piece 3, round five, 21 December 2026).
//!
//! `save` plays a planet from its start and writes a save at the turn into
//! each year asked for; `play` opens one and plays a few years by the clock,
//! each year's seconds on stdout. With `ISOSTATE_TURN_TIMES=1` each year's
//! steps are printed to stderr as any run prints them (turn_times.rs), the
//! month's line and the works' entry part by part among them.
//!
//!     cargo run --profile work -p isostate-core --example speed -- save --seed 2 --start half --at 1800,1870 --dir DIR
//!     cargo run --profile work -p isostate-core --example speed -- play DIR/p2-half-1870.isosave --years 2
#![allow(non_snake_case)]
use std::time::Instant;

use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Switches};
use isostate_core::state_file::Packed;

fn people(g: &Game) -> f64 {
    g.sim.st.pop.iter().sum::<f64>()
}

fn works(g: &Game) -> usize {
    let st = &g.sim.st;
    (0..st.F_count).filter(|&f| st.f_alive[f]).count()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    match args.first().map(String::as_str) {
        Some("save") => {
            let seed: u64 = arg("--seed").map_or(2, |s| s.parse().expect("a seed"));
            let start = arg("--start").unwrap_or_else(|| "half".into());
            let mut at: Vec<i64> = arg("--at").unwrap_or_else(|| "1800".into()).split(',').map(|y| y.parse().expect("a year")).collect();
            at.sort_unstable();
            let dir = std::path::PathBuf::from(arg("--dir").unwrap_or_else(|| ".".into()));
            std::fs::create_dir_all(&dir).expect("the folder");
            let last = *at.last().expect("a year");
            let mut g = Game::begin_with(Rules::Game, seed, 0, last.max(1900), &start, Switches::default(), &Default::default()).expect("a start");
            let t0 = Instant::now();
            for &year in &at {
                while g.last_year() + 1 < year {
                    let t = Instant::now();
                    g.year().unwrap_or_else(|e| panic!("{}: {e}", g.last_year()));
                    g.turn();
                    println!("{} {:.2} s, {:.0} people, {} works", g.last_year(), t.elapsed().as_secs_f64(), people(&g), works(&g));
                }
                let path = dir.join(format!("p{seed}-{start}-{year}.isosave"));
                save::write_file(&path, &g, "speed", false, None, 0, &Packed::default()).expect("a save");
                println!("saved {} at the turn into {year}, {:.0} s played", path.display(), t0.elapsed().as_secs_f64());
            }
        }
        Some("play") => {
            let path = std::path::PathBuf::from(args.get(1).expect("a save"));
            let years: i64 = arg("--years").map_or(1, |s| s.parse().expect("a count"));
            // `--trail N`: the first N months' lines pass by pass, and no more is played
            let trail: usize = arg("--trail").map_or(0, |s| s.parse().expect("a count of months"));
            let (head, mut g, _) = save::open_file(&path).expect("the save opens");
            println!("{}: planet {} {} at the turn into {}, {:.0} people, {} works", path.display(), head.planet, head.start, g.last_year() + 1, people(&g), works(&g));
            if trail > 0 {
                isostate_core::line::set_trail(true);
                let C = g.sim.content.clone();
                for _ in 0..trail {
                    g.month().unwrap_or_else(|e| panic!("{}: {e}", g.last_year()));
                    let line = &g.sim.st.line;
                    println!("{}-{:02}: {} passes, moved {:.2e} in the last", g.sim.year, g.month, line.passes, line.moved);
                    let kind = ["none", "works", "brought", "hand", "buyers", "to build", "shelf"];
                    for (i, p) in line.trail.iter().enumerate() {
                        let top: Vec<String> = p.top.iter().take(4).map(|&(t, k, a, b, by)| format!("{}@{t} {a:.4}>{b:.4} {}", C.good_name[k], kind[by as usize % 7])).collect();
                        println!("  pass {:>2}: found {:>3}, moved {:>4} by at most {:.2e}, home {:.2e}, asks moved {:>4}, towns' choice {:>2} | {}", i + 1, p.found, p.movers, p.moved, p.home, p.inputs, p.chose, top.join("; "));
                    }
                    for w in &line.why {
                        println!("  why: {w}");
                    }
                }
                return;
            }
            let mut slowest = 0.0f64;
            // two rulers that need no 300 years (the brief of round five): how far each made
            // good's price in each town moved since the month before, in logs, and the flips,
            // a town-good whose last way needed changed its kind and changed back within three months
            let mut was: Vec<f64> = Vec::new();
            let mut kinds: Vec<[u8; 3]> = Vec::new();
            let (mut home_was, mut wage_was): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
            for _ in 0..years {
                let t = Instant::now();
                let mut moves: Vec<f64> = Vec::new();
                let mut by_kind: Vec<Vec<f64>> = vec![Vec::new(); 7];
                // (the moves where the kind of the last way needed stayed, and where it changed)
                let (mut stayed, mut turned_kind): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
                let mut home_moves: Vec<f64> = Vec::new();
                let mut wage_moves: Vec<f64> = Vec::new();
                let (mut flips, mut seen, mut hungry, mut passes) = (0usize, 0usize, 0usize, 0usize);
                loop {
                    let turned = g.month().unwrap_or_else(|e| panic!("{}: {e}", g.last_year()));
                    let st = &g.sim.st;
                    let line = &st.line;
                    let n = line.price.len();
                    passes += line.passes;
                    if !st.engel.meals.month.short.is_empty() {
                        hungry += 1;
                    }
                    if home_was.len() == line.home_price.len() {
                        for t in 0..home_was.len() {
                            let (a, b) = (home_was[t], line.home_price[t]);
                            if a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0 {
                                home_moves.push((b / a).ln().abs());
                            }
                            let (a, b) = (wage_was[t], st.wage[t]);
                            if a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0 && st.town_active[t] {
                                wage_moves.push((b / a).ln().abs());
                            }
                        }
                    }
                    home_was = line.home_price.clone();
                    wage_was = st.wage.clone();
                    if arg("--wages").is_some() {
                        // each town's wage, and the hands its works and its land hired, month by month
                        let T = st.wage.len();
                        let mut works_l = vec![0.0; T];
                        for f in (0..st.F_count).filter(|&f| st.f_alive[f]) {
                            works_l[st.f_town[f]] += st.f_labor[f];
                        }
                        let mut land_l = vec![0.0; T];
                        for (u, &t) in st.ex_town.iter().enumerate() {
                            land_l[t] += st.ex_Lprev[u];
                        }
                        let row: Vec<String> = (0..T).filter(|&t| st.town_active[t]).take(8).map(|t| format!("{:.3} w{:.0} l{:.0}", st.wage[t], works_l[t], land_l[t])).collect();
                        println!("    {}-{:02} {}", g.sim.year, g.month, row.join(" | "));
                    }
                    if was.len() == n {
                        for k in 0..n {
                            let (a, b) = (was[k], line.price[k]);
                            if a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0 {
                                moves.push((b / a).ln().abs());
                                by_kind[line.set_by[k] as usize % 7].push((b / a).ln().abs());
                                seen += 1;
                                let (now, h) = (line.set_by[k], kinds[k]);
                                if now != h[0] && h[0] != 0 && (now == h[1] || now == h[2]) {
                                    flips += 1;
                                }
                                if h[0] != 0 {
                                    if now == h[0] { stayed.push((b / a).ln().abs()) } else { turned_kind.push((b / a).ln().abs()) }
                                }
                            }
                        }
                    } else {
                        kinds = vec![[0; 3]; n];
                    }
                    for k in 0..n {
                        kinds[k] = [line.set_by[k], kinds[k][0], kinds[k][1]];
                    }
                    was = line.price.clone();
                    if turned {
                        break;
                    }
                }
                g.turn();
                let s = t.elapsed().as_secs_f64();
                slowest = slowest.max(s);
                moves.sort_by(|a, b| a.total_cmp(b));
                let at = |q: f64| if moves.is_empty() { f64::NAN } else { moves[((moves.len() - 1) as f64 * q) as usize] };
                let changed = moves.iter().filter(|&&d| d > 1e-9).count() as f64 / moves.len().max(1) as f64;
                println!(
                    "{} {s:.2} s, {:.0} people, {} works, passes {passes}, hungry months {hungry}, price moves a month: median {:.4} 90th {:.4} 99th {:.4} changed {:.3}, flips {:.4} of {seen}, check {}",
                    g.last_year(),
                    people(&g),
                    works(&g),
                    at(0.5),
                    at(0.9),
                    at(0.99),
                    changed,
                    flips as f64 / seen.max(1) as f64,
                    save::check(&g.sim)
                );
                if arg("--kinds").is_some() {
                    let med = |v: &mut Vec<f64>, q: f64| {
                        v.sort_by(|a, b| a.total_cmp(b));
                        if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * q) as usize] }
                    };
                    let kind = ["none", "works", "brought", "hand", "buyers", "to build", "shelf"];
                    let all = moves.len().max(1) as f64;
                    let parts: Vec<String> = (0..7).map(|k| format!("{} {:.2} of them, median {:.4} 90th {:.4}", kind[k], by_kind[k].len() as f64 / all, med(&mut by_kind[k], 0.5), med(&mut by_kind[k], 0.9))).collect();
                    println!("    by what set the price: {}", parts.join("; "));
                    let both = (stayed.len() + turned_kind.len()).max(1) as f64;
                    println!(
                        "    the kind of the last way needed stayed in {:.3} of them, median {:.4} 90th {:.4}; changed in {:.3}, median {:.4} 90th {:.4}",
                        stayed.len() as f64 / both,
                        med(&mut stayed, 0.5),
                        med(&mut stayed, 0.9),
                        turned_kind.len() as f64 / both,
                        med(&mut turned_kind, 0.5),
                        med(&mut turned_kind, 0.9)
                    );
                    println!("    a month at home's price: median {:.4} 90th {:.4}; the wage: median {:.4} 90th {:.4}", med(&mut home_moves, 0.5), med(&mut home_moves, 0.9), med(&mut wage_moves, 0.5), med(&mut wage_moves, 0.9));
                }
            }
            println!("slowest year {slowest:.2} s");
        }
        _ => eprintln!("speed save --seed N --start half|settled|landfall --at YEAR[,YEAR...] --dir DIR | speed play SAVE [--years N]"),
    }
}
