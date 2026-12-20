//! The hands at home against the hours they have: a probe of the month's line
//! (docs/rules/prices.md; supply.md, piece 3). Each line is a month, or a
//! year's last month: the region's people, its hands for hire, those the land
//! and the works hired, the hours the line asked of the hands at home (all in
//! hands, a man's month each), and for the foods and the goods the hands are
//! asked most hours for: what was asked of the market, what it gave, the line's
//! price, which way set it in how many towns, and the hours at home asked.
//!
//!     cargo run -p isostate-core --release --example home_hours -- --seed 1 --start half --end-year 1760 [--months 24] [--every 5]
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{report, sim};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let end: i64 = arg("--end-year").map_or(1760, |s| s.parse().expect("a year"));
    let months: usize = arg("--months").map_or(24, |s| s.parse().expect("months"));
    let every: i64 = arg("--every").map_or(5, |s| s.parse().expect("years"));
    let mut P = report::params(seed, &start, Some(end)).expect("the planet");
    for (i, a) in args.iter().enumerate() {
        if a == "--set" {
            let kv = args.get(i + 1).expect("--set name=value");
            let (k, v) = kv.split_once('=').expect("--set name=value");
            P = isostate_core::params::set_field(&P, k, &isostate_core::params::parse_value(v)).unwrap_or_else(|e| panic!("{e}"));
        }
    }
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    sim.st.watch_markets = true;
    let C = sim.content.clone();
    let G = C.G;
    let foods: Vec<usize> = ["grain", "meat", "milk", "fish", "food_kept", "grass", "cp_chloride_na"].iter().filter_map(|n| C.good_index.get(*n).copied()).collect();
    let mut n = 0usize;
    while sim.year <= end {
        for month in 0..12 {
            let supply = isostate_core::who_works::supply(&sim.st, &sim.params);
            let ledger = sim::run_month_ledger(&mut sim, month).expect("a month");
            n += 1;
            let show = n <= months || (month == 11 && (sim.year - C.start_year) % every == 0);
            if !show {
                continue;
            }
            let st = &sim.st;
            let T = st.T_max.min(st.price.rows);
            let people: f64 = st.pop.iter().sum();
            let hands: f64 = (0..T).filter(|&t| st.town_active[t]).map(|t| supply[t]).sum();
            let land: f64 = st.ex_Lprev.iter().sum();
            let works: f64 = (0..st.F_count).filter(|&f| st.f_alive[f]).map(|f| st.f_labor[f]).sum();
            let line = &st.line;
            let mut by_good = vec![0.0; G];
            if line.on && line.goods == G {
                for t in 0..line.towns {
                    for g in 0..G {
                        let q = line.hand[t * G + g];
                        if q > 0.0 {
                            if let Some(h) = isostate_core::line::hand_of(&C, g) {
                                by_good[g] += q * h.labor;
                            }
                        }
                    }
                }
            }
            let home: f64 = by_good.iter().sum();
            let has: f64 = line.home.iter().sum();
            let (mut pw, mut fw) = (0.0, 0.0);
            for t in 0..line.home.len() {
                if line.home[t] > 0.0 {
                    pw += line.home[t] * line.home_price[t];
                    fw += line.home[t] * line.home_floor[t];
                }
            }
            let wage: f64 = (0..T).filter(|&t| st.town_active[t]).map(|t| st.wage[t] * supply[t]).sum::<f64>() / hands.max(1.0);
            println!(
                "{}-{:02} people {:.0} hands {:.0} land {:.0} works {:.0} | home has {:.0} asked {:.0} ({:.1}% of hands), its price {:.3} of its floor, floor {:.3} of the wage | passes {} moved {:.1e}",
                sim.year - i64::from(month == 11),
                month + 1,
                people,
                hands,
                land,
                works,
                has,
                home,
                100.0 * home / hands.max(1.0),
                pw / fw.max(1e-300),
                fw / has.max(1e-300) / wage.max(1e-300),
                line.passes,
                line.moved
            );
            for &(t, g, a, b) in &line.movers {
                println!("    moved: town {t} {} {:.4} -> {:.4} set by {}", C.good_name[g], a, b, line.set_by[t * G + g]);
            }
            for w in &line.why {
                println!("    why: {w}");
            }
            let say = |g: usize| {
                let (mut asked, mut sold) = (0.0, 0.0);
                let mut set = [0usize; 7];
                let mut price = 0.0;
                let mut np = 0;
                for t in (0..T).filter(|&t| st.town_active[t]) {
                    asked += st.month_requests[(t, g)];
                    sold += st.month_sold[(t, g)];
                    if line.on && line.goods == G {
                        let k = t * G + g;
                        set[(line.set_by[k] as usize).min(6)] += 1;
                        if line.price[k].is_finite() {
                            price += line.price[k];
                            np += 1;
                        }
                    }
                }
                let hand_q: f64 = if line.on && line.goods == G { (0..line.towns).map(|t| line.hand[t * G + g]).sum() } else { 0.0 };
                let need: f64 = if line.on && line.goods == G { (0..line.towns).map(|t| line.need[t * G + g]).sum() } else { 0.0 };
                let stock: f64 = (0..T).map(|t| st.inv[(t, g)].max(0.0)).sum();
                format!(
                    "    {:<14} asked {:>12.1} (line's need {:.1}, stock {:.1}) got {:>5.1}% line {:>9.4} set none/works/brought/hand/buyers/next/shelf {:?} hand asked {:>10.1} ({:.0} hands)",
                    C.good_name[g],
                    asked,
                    need,
                    stock,
                    100.0 * sold / asked.max(1e-12),
                    if np > 0 { price / np as f64 } else { f64::NAN },
                    set,
                    hand_q,
                    by_good[g]
                )
            };
            for &g in &foods {
                println!("{}", say(g));
            }
            if let Some(name) = arg("--towns") {
                if let Some(&g) = C.good_index.get(&name) {
                    for t in (0..T).filter(|&t| st.town_active[t]) {
                        let k = t * G + g;
                        let (lp, sb, nd) = if line.on && line.goods == G { (line.price[k], line.set_by[k], line.need[k]) } else { (f64::NAN, 0, 0.0) };
                        let brought: f64 = if line.on { line.brought[k].iter().map(|x| x.1).sum() } else { 0.0 };
                        let sent = if line.on { line.sent[k] } else { 0.0 };
                        let mut parts = Vec::new();
                        for kind in isostate_core::ledger::ORDER {
                            if let Some(l) = ledger.line(kind) {
                                let mut x = 0.0;
                                for r in (0..l.ask.rows).filter(|&r| l.town[r] == t) {
                                    for j in (0..l.ask.cols).filter(|&j| l.good(j) == g) {
                                        x += l.ask[(r, j)];
                                    }
                                }
                                if x > 0.0 {
                                    parts.push(format!("{:?} {:.0}", kind.0, x));
                                }
                            }
                        }
                        let made_in = if line.on && line.inputs.len() == line.towns * G { line.inputs[k] } else { 0.0 };
                        let took = if line.on && line.took.len() == line.towns * G { line.took[k] } else { (0.0, 0.0, 0.0) };
                        println!(
                            "      {name} town {t:>2} pop {:>8.0} asked {:>9.1} sold {:>9.1} inv {:>9.1} line {:.4} set {} need {:.1} brought {:.1} sent {:.1} line's makers' ask {:.0} took (households {:.0}, fixed {:.0}, stock {:.0}) | {}",
                            st.pop[t], st.month_requests[(t, g)], st.month_sold[(t, g)], st.inv[(t, g)], lp, sb, nd, brought, sent, made_in, took.0, took.1, took.2, parts.join(", ")
                        );
                    }
                }
            }
            // the works of the foods: what the line gave them against what they made
            for &g in &foods {
                let (mut gave, mut cap, mut lab, mut fill, mut n) = (0.0, 0.0, 0.0, 0.0, 0usize);
                for f in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_K[f] > 1e-9) {
                    let m = st.method(f);
                    if C.method_outputs[m].first().map(|x| x.0) != Some(g) {
                        continue;
                    }
                    let yld = C.method_outputs[m][0].1;
                    let fl = st.f_fill[f];
                    gave += line.run.get(f).copied().unwrap_or(0.0) * st.f_K[f] * yld * fl;
                    cap += st.f_K[f] * yld;
                    lab += st.f_labor[f];
                    fill += fl;
                    n += 1;
                }
                if n > 0 {
                    println!("      {} works {}: the line's run {:.1} of capacity {:.1}, hands {:.1}, mean fill {:.3}", C.good_name[g], n, gave, cap, lab, fill / n as f64);
                }
            }
            let mut top: Vec<usize> = (0..G).filter(|&g| by_good[g] > 0.0 && !foods.contains(&g)).collect();
            top.sort_by(|&a, &b| by_good[b].total_cmp(&by_good[a]));
            for &g in top.iter().take(6) {
                println!("{}", say(g));
            }
            if args.iter().any(|a| a == "--buyers") {
                for &g in foods.iter().chain(top.iter().take(6)) {
                    let mut parts = Vec::new();
                    for kind in isostate_core::ledger::ORDER {
                        if let Some(l) = ledger.line(kind) {
                            let mut x = 0.0;
                            for r in 0..l.ask.rows {
                                for j in 0..l.ask.cols {
                                    if l.good(j) == g {
                                        x += l.ask[(r, j)];
                                    }
                                }
                            }
                            if x > 0.0 {
                                parts.push(format!("{:?}/{:?} {:.1}", kind.0, kind.1, x));
                            }
                        }
                    }
                    println!("      {} asked by: {}", C.good_name[g], parts.join(", "));
                }
            }
        }
        sim::end_year(&mut sim);
    }
}
