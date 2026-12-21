//! A probe: the town-goods whose price the month's line moved furthest from
//! the price the last month left, in the first month of a start (or of a save
//! opened), and what the line found for each.
//!
//!     cargo run --profile work -p isostate-core --example line_wild -- --seed 7 [--open SAVE] [--months N] [--over 20]
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Switches};

/// The wildest town-goods of the month just played, against `before`.
fn wild(st: &isostate_core::state::State, C: &isostate_core::content::Content, before: &isostate_core::mat::Mat, stock: &isostate_core::mat::Mat, over: f64) -> usize {
    let mut wild: Vec<(f64, usize, usize)> = Vec::new();
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        for k in (0..C.G).filter(|&k| st.line.made[k]) {
            let (p, b) = (st.price[(t, k)], before[(t, k)]);
            if p.is_finite() && b.is_finite() && b > 0.0 && p > 0.0 && (p / b > over || b / p > over) {
                wild.push((p / b, t, k));
            }
        }
    }
    wild.sort_by(|a, b| b.0.max(1.0 / b.0).total_cmp(&a.0.max(1.0 / a.0)));
    println!("  {} town-goods moved more than {over} times", wild.len());
    for &(ratio, t, k) in wild.iter().take(40) {
        let f = st.line.found(st, t, k);
        println!(
            "  town {t:>2} {:<14} x{ratio:<10.3e} was {:.4e} now {:.4e} | line {:.4e} by {} need {:.3e} fixed {:.3e} shelf then {:.3e} homes {:.3e} | land reckoned {:.3e} called {:.3e} shelf price {:.3e} | sent {:.3e} brought {:.3e} | pexp {:.3e} land {} wage {:.3e}",
            C.good_name[k], before[(t, k)], st.price[(t, k)], f.price, f.set_by, f.need, f.fixed, stock[(t, k)], f.homes, f.reck, f.call, f.shelf, f.sent, f.brought, st.pexp[(t, k)], st.line.land[k], st.wage[t]
        );
    }
    wild.len()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--first") {
        // the first months ever played: the warm-up's own, month by month
        let game = !args.iter().any(|a| a == "--stage0");
        let P = if game { isostate_core::default_params() } else { isostate_core::test_params() };
        let content = if game { isostate_core::content::default_content() } else { isostate_core::tree::test_content() };
        let C = isostate_core::tree::content(&P, content).expect("a content");
        let (mut st, _) = isostate_core::sim::init_state(&P, &C);
        let land = isostate_core::line::land_goods(&C);
        let n: usize = args.iter().position(|a| a == "--months").map_or(14, |i| args[i + 1].parse().expect("a count"));
        let show: Vec<usize> = (0..C.G).filter(|&k| land[k] || ["meat", "milk", "cloth", "tools", "food_kept", "beer"].contains(&C.good_name[k].as_str())).collect();
        for m in 0..n {
            let (before, stock) = (st.price.clone(), st.inv.clone());
            isostate_core::econ::step_month(&mut st, &C, &P);
            let towns: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).collect();
            let wages: Vec<f64> = towns.iter().map(|&t| st.wage[t]).collect();
            println!("month {m}: wages {:.3} to {:.3}", wages.iter().fold(f64::INFINITY, |a, &b| a.min(b)), wages.iter().fold(0.0f64, |a, &b| a.max(b)));
            for &k in &show {
                // the town where it stands dearest
                let Some(&t) = towns.iter().filter(|&&t| st.price[(t, k)].is_finite()).max_by(|&&a, &&b| st.price[(a, k)].total_cmp(&st.price[(b, k)])) else { continue };
                let lo = towns.iter().map(|&t| st.price[(t, k)]).filter(|p| p.is_finite()).fold(f64::INFINITY, f64::min);
                let f = st.line.found(&st, t, k);
                println!(
                    "  {:<11} base {:.3} least {:.3e} most {:.3e} (town {t}: was {:.3e}, line {:.3e} by {}, need {:.3e}, fixed {:.3e}, shelf then {:.3e}, homes {:.3e}, land reckoned {:.3e} called {:.3e}, kitchens {:.3e}, sent {:.3e}, brought {:.3e}, made {:.3e})",
                    C.good_name[k], C.base_price[k], lo, st.price[(t, k)], before[(t, k)], f.price, f.set_by, f.need, f.fixed, stock[(t, k)], f.homes, f.reck, f.call, f.shelf, f.sent, f.brought, st.month_stats.supply.get(t).copied().unwrap_or(0.0) * 0.0 + st.town_prod[(t, k)]
                );
            }
            if show.iter().any(|&k| towns.iter().any(|&t| st.price[(t, k)] > 1e9 * C.base_price[k])) {
                break;
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--small") {
        // the tests' small island with no warm-up: the first months ever played
        let game = args.iter().any(|a| a == "--game");
        let mut P = if game { isostate_core::default_params() } else { isostate_core::test_params() };
        P.warmup_years = args.iter().position(|a| a == "--warm").map_or(P.warmup_years, |i| args[i + 1].parse().expect("years"));
        P.end_year = Some(1760);
        let content = if game { isostate_core::tree::content(&P, isostate_core::content::default_content()).expect("the game's content") } else { isostate_core::tree::test_content() };
        let mut s = isostate_core::sim::start(&P, content);
        let C = s.content.clone();
        // where the warm-up left each good the line prices, against its base
        let made = isostate_core::line::made_goods(&C);
        let land = isostate_core::line::land_goods(&C);
        for k in (0..C.G).filter(|&k| made[k]) {
            let ps: Vec<f64> = (0..s.st.T_max).filter(|&t| s.st.town_active[t]).map(|t| s.st.price[(t, k)]).filter(|p| p.is_finite()).collect();
            let (lo, hi) = ps.iter().fold((f64::INFINITY, 0.0f64), |a, &p| (a.0.min(p), a.1.max(p)));
            if land[k] || hi > 45.0 * C.base_price[k] || lo < C.base_price[k] / 45.0 {
                println!("  after the warm-up {:<14} base {:.3} least {:.4e} most {:.4e} over {} towns{}", C.good_name[k], C.base_price[k], lo, hi, ps.len(), if land[k] { " (land)" } else { "" });
            }
        }
        for m in 0..48 {
            let (before, stock) = (s.st.price.clone(), s.st.inv.clone());
            let r = isostate_core::sim::run_month(&mut s, m % 12);
            println!("month {m}: {}", r.as_ref().err().map_or("held".to_string(), |e| e.to_string()));
            let n = wild(&s.st, &C, &before, &stock, 5.0);
            if r.is_err() || n > 0 {
                break;
            }
            if m % 12 == 11 {
                isostate_core::sim::end_year(&mut s);
            }
        }
        return;
    }

    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let months: usize = arg("--months").map_or(1, |s| s.parse().expect("a count"));
    let over: f64 = arg("--over").map_or(20.0, |s| s.parse().expect("a ratio"));
    let mut g = match arg("--open") {
        Some(path) => save::open_file(std::path::Path::new(&path)).expect("the save").1,
        None => Game::begin_with(Rules::Game, seed, 0, 2050, "half", Switches::default(), &Default::default()).expect("a start"),
    };
    let C = g.sim.content.clone();
    for m in 0..months {
        let before = g.sim.st.price.clone();
        let stock = g.sim.st.inv.clone();
        let r = g.month();
        let st = &g.sim.st;
        println!("month {m} of {}: {}", g.sim.year, r.as_ref().err().map_or("held".to_string(), |e| e.to_string()));
        let mut wild: Vec<(f64, usize, usize)> = Vec::new();
        for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
            for k in (0..C.G).filter(|&k| st.line.made[k]) {
                let (p, b) = (st.price[(t, k)], before[(t, k)]);
                if p.is_finite() && b.is_finite() && b > 0.0 && p > 0.0 && (p / b > over || b / p > over) {
                    wild.push((p / b, t, k));
                }
            }
        }
        wild.sort_by(|a, b| b.0.max(1.0 / b.0).total_cmp(&a.0.max(1.0 / a.0)));
        println!("  {} town-goods moved more than {over} times", wild.len());
        for &(ratio, t, k) in wild.iter().take(40) {
            let f = st.line.found(st, t, k);
            println!(
                "  town {t:>2} {:<14} x{ratio:<10.3e} was {:.4} now {:.4e} | line {:.4e} by {} need {:.3e} fixed {:.3e} shelf then {:.3e} homes {:.3e} | land reckoned {:.3e} called {:.3e} shelf price {:.3e} | sent {:.3e} brought {:.3e} | pexp {:.3e} land {}",
                C.good_name[k], before[(t, k)], st.price[(t, k)], f.price, f.set_by, f.need, f.fixed, stock[(t, k)], f.homes, f.reck, f.call, f.shelf, f.sent, f.brought, st.pexp[(t, k)], st.line.land[k]
            );
        }
        if r.is_err() {
            break;
        }
    }
}
