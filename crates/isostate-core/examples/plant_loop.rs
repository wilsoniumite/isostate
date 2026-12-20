//! The opening's plant loop, month by month: for each good watched, what the
//! region holds, its price and anchor over grain's, its reckoned cost over
//! grain's, what each buyer's line asked and got, and what was made; for each
//! method that makes one, its works, what they have built and still have on
//! order, their fill, their hands and their make.
//!
//!     cargo run -p isostate-core --release --example plant_loop -- --seed 1 --start settled --end-year 1780 [--every 1] [--set name=value]
//!
//! `--every N` prints every Nth month (1, every month). `--goods a,b,c` names the
//! goods watched (matter's keys); the default is the loop of tools, bricks,
//! wrought iron, iron ore, lumber, tool steel and meat.
#![allow(non_snake_case)]
use isostate_core::ledger::{Buyer, Trade, ORDER};
use isostate_core::params::Rules;
use isostate_core::{report, sim};

const LOOP: [&str; 9] = ["tools", "bricks", "bar_iron", "iron_ore", "lumber", "mat_tool_steel", "meat", "timber", "charcoal"];

fn short(k: (Buyer, Trade)) -> &'static str {
    match k {
        (Buyer::Households, _) => "hh",
        (Buyer::Landlords, _) => "lords",
        (Buyer::Works, _) => "works",
        (Buyer::LandMachinery, _) => "landmach",
        (Buyer::LandChemicals, _) => "landchem",
        (Buyer::LandTasks, Trade::Day) => "landtask",
        (Buyer::LandTasks, Trade::Plant) => "landtaskP",
        (Buyer::Lorries, Trade::Day) => "lorry",
        (Buyer::Lorries, Trade::Plant) => "lorryP",
        (Buyer::WorksTasks, _) => "worktaskP",
        (Buyer::WorksOrders, _) => "plant",
        (Buyer::Ways, _) => "ways",
        (Buyer::University, _) => "univ",
        (Buyer::Hands, _) => "hands",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let end: i64 = arg("--end-year").map_or(1780, |s| s.parse().expect("a year"));
    let every: usize = arg("--every").map_or(1, |s| s.parse().expect("months"));
    let mut P = report::params(seed, &start, Some(end)).expect("the planet");
    for (i, a) in args.iter().enumerate() {
        if a == "--set" {
            let kv = args.get(i + 1).expect("--set name=value");
            let (k, v) = kv.split_once('=').expect("--set name=value");
            P = isostate_core::params::set_field(&P, k, &isostate_core::params::parse_value(v)).unwrap_or_else(|e| panic!("{e}"));
            println!("set {k} = {v}");
        }
    }
    let names: Vec<String> = arg("--goods").map_or_else(|| LOOP.iter().map(|s| s.to_string()).collect(), |s| s.split(',').map(String::from).collect());
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    let grain = C.good_index["grain"];
    let watch: Vec<usize> = names.iter().filter_map(|n| C.good_index.get(n.as_str()).copied()).collect();
    println!("planet {seed}, {start}; people {}", sim.st.pop.iter().sum::<f64>().round());
    // the bills of the methods that make the goods watched, and of meat's
    for m in 0..C.M {
        let makes = C.method_outputs[m].iter().any(|&(g, _)| watch.contains(&g));
        if !makes {
            continue;
        }
        let bill: Vec<String> = (0..C.G).filter(|&g| C.m_cap[(m, g)] > 0.0).map(|g| format!("{} {:.4}", C.good_name[g], C.m_cap[(m, g)])).collect();
        let ins: Vec<String> = (0..C.G).filter(|&g| C.m_in[(m, g)] > 0.0).map(|g| format!("{} {:.4}", C.good_name[g], C.m_in[(m, g)])).collect();
        println!(
            "method {} -> {}: known {:?}, K0 {:.3}, labour {:.5}, heat {:.4}; inputs [{}]; plant [{}]",
            C.method_name[m],
            C.good_name[C.method_out[m]],
            C.tech_known.get(m),
            C.m_K0[m],
            C.m_labor[m],
            C.m_heat[m],
            ins.join(", "),
            bill.join(", ")
        );
    }
    for &g in &watch {
        println!("good {}: base {:.4} ({:.2} of grain), stock0 {:.3e} a head", C.good_name[g], C.base_price[g], C.base_price[g] / C.base_price[grain], isostate_core::tree::stock0(&C, g));
    }
    if args.iter().any(|a| a == "--warmup") {
        // the warm-up's months, played as `sim::start_from` plays them, from the same state and streams
        let C = isostate_core::tree::content(&P, Rules::Game.content()).expect("the content");
        let (mut st, mut rngs) = sim::init_state(&P, &C);
        let y0 = C.start_year - P.warmup_years;
        for wy in 0..P.warmup_years {
            for month in 0..12 {
                let ledger = isostate_core::econ::month_ledger(&mut st, &C, &P);
                if (wy as usize * 12 + month) % every == 0 {
                    print_month(&st, &C, &P, &ledger, &watch, &format!("warm-up {}-{:02}", y0 + wy, month + 1));
                }
            }
            sim::yearly(&mut st, &C, &P, &mut rngs, y0 + wy, &mut Vec::new(), true);
        }
        return;
    }
    let mut k = 0usize;
    while sim.year <= end {
        for month in 0..12 {
            let ledger = sim::run_month_ledger(&mut sim, month).expect("a month");
            k += 1;
            if (k - 1) % every == 0 {
                print_month(&sim.st, &C, &sim.params, &ledger, &watch, &format!("{}-{:02}", sim.year, month + 1));
            }
        }
        sim::end_year(&mut sim);
    }
}

/// One month's lines: the goods watched, the methods that make them, the land's sectors that dig or cut them.
fn print_month(st: &isostate_core::state::State, C: &isostate_core::content::Content, P: &isostate_core::params::Params, ledger: &isostate_core::ledger::Ledger, watch: &[usize], label: &str) {
    let grain = C.good_index["grain"];
                let T = st.pop.len();
    let reck = isostate_core::reckoning::last(st);
    println!("-- {label}");
    for &g in watch {
        // the region's stock, its price and anchor over grain's weighted by what was asked
        let stock: f64 = (0..T).map(|t| st.inv[(t, g)]).sum();
        let (mut wp, mut wa, mut wr, mut w, mut wrk) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for t in 0..T {
            let n = st.pop[t].max(0.0);
            let pg = st.price[(t, grain)];
            if !(n > 0.0) || !(pg > 0.0) || !st.price[(t, g)].is_finite() {
                continue;
            }
            wp += n * st.price[(t, g)] / pg;
            wa += n * st.price_anchor[(t, g)] / pg;
            w += n;
            if let Some(r) = reck.and_then(|y| y.at(C.G, t, g)).filter(|r| *r > 0.0) {
                wr += n * r / pg;
                wrk += n;
            }
        }
        let mut parts: Vec<String> = Vec::new();
        for kind in ORDER {
            let Some(line) = ledger.line(kind) else { continue };
            let cols: Vec<usize> = match &line.goods {
                Some(gs) => gs.iter().enumerate().filter(|&(_, &x)| x == g).map(|(j, _)| j).collect(),
                None => vec![g],
            };
            if cols.is_empty() {
                continue;
            }
            let (mut a, mut got) = (0.0, 0.0);
            for r in 0..line.ask.rows {
                for &j in &cols {
                    a += line.ask[(r, j)];
                    if line.got.rows == line.ask.rows {
                        got += line.got[(r, j)];
                    }
                }
            }
            if a > 1e-9 {
                parts.push(format!("{} {:.3}/{:.3}", short(kind), a, got));
            }
        }
        let made = st.month_stats.prod.get(g).copied().unwrap_or(0.0);
        // the towns whose price stands at the ceiling of longrun.md, and the ceiling over grain
        let ceil = isostate_core::longrun::ceiling(st, P, C, g);
        let towns = (0..T).filter(|&t| st.pop[t] > 0.0 && st.town_active.get(t).copied().unwrap_or(false)).count();
        let at = (0..T).filter(|&t| st.pop[t] > 0.0 && st.town_active.get(t).copied().unwrap_or(false) && st.price[(t, g)] >= 0.999 * ceil).count();
        let pg = (0..T).filter(|&t| st.pop[t] > 0.0).map(|t| st.price[(t, grain)] * st.pop[t]).sum::<f64>() / (0..T).map(|t| st.pop[t].max(0.0)).sum::<f64>().max(1e-12);
        println!(
            "  {:<15} stock {:>10.3} made {:>9.3} p {:>8.2} anc {:>8.2} reck {:>7.2} ceil {:>7.2} ({at}/{towns} at it) | {}",
            C.good_name[g],
            stock,
            made,
            wp / w.max(1e-12),
            wa / w.max(1e-12),
            if wrk > 0.0 { wr / wrk } else { f64::NAN },
            ceil / pg,
            parts.join(", ")
        );
    }
    // the methods that make them
    for m in 0..C.M {
        if !C.method_outputs[m].iter().any(|&(g, _)| watch.contains(&g)) {
            continue;
        }
        let fs: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f] && st.method(f) == m).collect();
        if fs.is_empty() {
            continue;
        }
        let K: f64 = fs.iter().map(|&f| st.f_K[f]).sum();
        let oK: f64 = fs.iter().map(|&f| st.f_order_K[f]).sum();
        let shops: f64 = fs.iter().map(|&f| st.f_shops[f]).sum();
        let fill = fs.iter().map(|&f| st.f_fill[f] * st.f_K[f]).sum::<f64>() / K.max(1e-12);
        let u = fs.iter().map(|&f| st.f_u[f] * st.f_K[f]).sum::<f64>() / K.max(1e-12);
        let hands: f64 = fs.iter().map(|&f| st.f_labor[f]).sum();
        let building = fs.iter().filter(|&&f| isostate_core::works::building(P, st.f_K[f], st.f_order_K[f])).count();
        // what the orders still want, by good
        let mut owed: Vec<(usize, f64)> = (0..C.G).map(|g| (g, fs.iter().map(|&f| st.f_order[(f, g)]).sum::<f64>())).filter(|&(_, x)| x > 1e-9).collect();
        owed.sort_by(|a, b| b.1.total_cmp(&a.1));
        // the month's fill of each input and fuel in the works' towns, weighted by their capacity
        let mut ins: Vec<usize> = (0..C.G).filter(|&g| C.m_in[(m, g)] > 0.0).collect();
        if C.m_heat[m] > 0.0 {
            for &g in &C.fuel_goods { if !ins.contains(&g) { ins.push(g); } }
        }
        let fills: Vec<String> = ins
            .iter()
            .map(|&g| {
                let x = fs.iter().map(|&f| (if st.fill.rows > st.f_town[f] && st.fill.cols > g { st.fill[(st.f_town[f], g)] } else { f64::NAN }) * (st.f_K[f] + 1e-9)).sum::<f64>() / fs.iter().map(|&f| st.f_K[f] + 1e-9).sum::<f64>();
                format!("{} {:.2}", C.good_name[g], x)
            })
            .collect();
        println!(
            "  [{:<20}] works {:>4} ({:>5.0} shops, {:>4} building) K {:>9.3} on order {:>9.3} fill {:.3} u {:.3} hands {:>8.1} make {:>9.3} | fills {} | owes {}",
            C.method_name[m],
            fs.len(),
            shops,
            building,
            K,
            oK,
            fill,
            u,
            hands,
            st.month_stats.method_out.get(m).copied().unwrap_or(0.0),
            fills.join(", "),
            owed.iter().take(5).map(|&(g, x)| format!("{} {:.3}", C.good_name[g], x)).collect::<Vec<_>>().join(", ")
        );
    }
    // who owes the most of each good watched on their plant orders
    for &g in watch {
        let mut by: Vec<(usize, f64, usize)> = (0..C.M).map(|m| (m, 0.0, 0)).collect();
        for f in (0..st.F_count).filter(|&f| st.f_alive[f]) {
            let x = st.f_order[(f, g)];
            if x > 0.0 {
                by[st.method(f)].1 += x;
                by[st.method(f)].2 += 1;
            }
        }
        by.sort_by(|a, b| b.1.total_cmp(&a.1));
        let total: f64 = by.iter().map(|b| b.1).sum();
        if total > 0.0 {
            println!(
                "  owed {} {:.1}: {}",
                C.good_name[g],
                total,
                by.iter().take(6).filter(|b| b.1 > 0.0).map(|b| format!("{} {:.1} ({} works, {:.4} a unit)", C.method_name[b.0], b.1, b.2, C.m_cap[(b.0, g)])).collect::<Vec<_>>().join(", ")
            );
        }
    }
    // the land's sectors that dig or cut a watched good
    for s in 0..C.NS {
        if !watch.contains(&C.sector_good[s]) {
            continue;
        }
        let hands = st.month_stats.ex_labor_by_sector.get(s).copied().unwrap_or(0.0);
        // a mine's workings sunk, and by town the stock of its good against what was asked
        let g = C.sector_good[s];
        let mut more = String::new();
        if let Some(r) = st.mine_sectors.iter().position(|&x| x == s) {
            let N = st.N;
            let open = (0..N).filter(|&h| st.mine_opened.get(r * N + h).is_some_and(|&o| o != 0)).count();
            more.push_str(&format!(" workings {open} |"));
            for t in 0..st.pop.len() {
                let (inv, asked) = (st.inv[(t, g)], if st.requests.rows > t { st.requests[(t, g)] } else { 0.0 });
                if inv > 0.5 || asked > 0.5 {
                    more.push_str(&format!(" t{t} {inv:.1}/{asked:.1}"));
                }
            }
        }
        println!("  <{:<20}> hands {:>9.1}{more}", C.sector_name[s], hands);
    }
}
