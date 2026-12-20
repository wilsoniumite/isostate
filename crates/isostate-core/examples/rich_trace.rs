//! Where a region's riches come from, decade by decade: output a head and the
//! real wage taken apart into the terms history measures.
//!
//! - **The economy:** people, hands a head (a hand is a man's year: hours are
//!   fixed, docs/rules/hands.md), the share of the hands on the land and on the
//!   farms, hectares farmed a head, a farm hand's make in rations of grain, the
//!   farms' multiplier (`econ::sector_tfp`: tools, machines and improvements)
//!   and the land machines' quality q, the wage in grain, food's share of the
//!   budget, the real wage, output a head (`gdp_pc`) and Allen's ratio.
//! - **Plant and make at 1750's prices:** the land's make a land hand and the
//!   works' make, value added and plant a works hand, each good at its price at
//!   the warm-up's end (a good with no price then at its first, taken back
//!   to 1750's money by the price index of that year).
//! - **The measure:** the real wage is the wage over the price of 1750's basket
//!   (`observer::record_month`), so one over it is the sum over the basket's
//!   goods of each good's share of 1750's basket times its price in wages
//!   against 1750's. The line prints the largest shares with that price ratio,
//!   and the parts of one over the real wage they make.
//! - **The methods:** the works' methods with most hands, each with its share
//!   of the works' hands, its learning A (`firms::learning`), its runs a hand
//!   and its first year of work.
//!
//!     cargo run -p isostate-core --release --example rich_trace -- --seed 1 --start settled --end-year 1900 [--every 10] [--set name=value]
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{basket, report, sim};

/// A square of the grid in hectares (2 km a side).
const SQUARE_HA: f64 = 400.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let end: i64 = arg("--end-year").map_or(1900, |s| s.parse().expect("a year"));
    let every: i64 = arg("--every").map_or(10, |s| s.parse().expect("years"));
    let mut P = report::params(seed, &start, Some(end)).expect("the planet");
    for (i, a) in args.iter().enumerate() {
        if a == "--set" {
            let kv = args.get(i + 1).expect("--set name=value");
            let (k, v) = kv.split_once('=').expect("--set name=value");
            P = isostate_core::params::set_field(&P, k, &isostate_core::params::parse_value(v)).unwrap_or_else(|e| panic!("{e}"));
            println!("set {k} = {v}");
        }
    }
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    let farm = C.sector_name.iter().position(|n| n == "farm").expect("a farm sector");
    let grain = C.sector_good[farm];
    // 1750's prices: the warm-up's last, as the price index reads them
    let mut p0: Vec<f64> = sim.st.cpi_base_prices.clone();
    let known0: Vec<bool> = p0.iter().map(|p| p.is_finite() && *p > 0.0).collect();
    let basket0 = sim.st.cpi_basket.clone();
    let w0 = sim.st.wage_base;
    let spent0: f64 = (0..C.G).filter(|&g| known0[g]).map(|g| basket0[g] * p0[g]).sum();
    let mut first_work: Vec<i64> = vec![0; C.M];
    let mut runs_hand0: Vec<f64> = vec![f64::NAN; C.M];
    let mut base = (f64::NAN, f64::NAN, f64::NAN);
    println!("planet {seed}, {start}");
    println!(
        "{:>5} {:>8} {:>5} {:>5} {:>5} {:>6} {:>6} {:>5} {:>5} {:>6} {:>5} {:>6} {:>6} {:>6} {:>5} | {:>7} {:>7} {:>7} {:>8} {:>5}",
        "year", "people", "hd/hd", "land%", "farm%", "ha/hd", "make", "tfp", "q", "wg/gr", "food%", "rwage", "out/hd", "out÷", "allen", "land/hd", "wk/hd", "va/whd", "plant/wh", "wage%"
    );
    let mut methods_lines: Vec<String> = Vec::new();
    let mut measure_lines: Vec<String> = Vec::new();
    let mut land_lines: Vec<String> = Vec::new();
    let mut sec_make0: Vec<f64> = vec![f64::NAN; C.NS];
    while sim.year <= end {
        let (mut fo, mut fl, mut fa, mut emp, mut ag) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let (mut tfp_w, mut tfp_n) = (0.0, 0.0);
        let mut land_val = 0.0;
        let mut works_val = 0.0;
        let mut works_va = 0.0;
        let mut works_hands = 0.0;
        let mut method_hands = vec![0.0; C.M];
        let mut method_runs = vec![0.0; C.M];
        let mut wage_bill = 0.0;
        let mut gdp_nom = 0.0;
        let mut sums = basket::Sums::default();
        let (mut sec_hands, mut sec_out, mut sec_tfp) = (vec![0.0; C.NS], vec![0.0; C.NS], vec![0.0; C.NS]);
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
            let st = &sim.st;
            sums.add_month(st, &C, &sim.params);
            for u in 0..st.ex_sector.len().min(st.ex_out.len()).min(st.ex_labor.len()) {
                let sec = st.ex_sector[u];
                sec_hands[sec] += st.ex_labor[u];
                sec_out[sec] += isostate_core::content::made(&C.sector_outputs[sec], st.ex_out[u]).filter(|&(g, _)| g == C.sector_good[sec]).map(|(_, q)| q).sum::<f64>();
                if st.ex_labor[u] > 0.0 {
                    let (mult, _) = isostate_core::econ::sector_tfp(st, &C, &sim.params, sec, st.ex_town[u], &st.pexp);
                    sec_tfp[sec] += st.ex_labor[u] * mult;
                }
                for (g, q) in isostate_core::content::made(&C.sector_outputs[sec], st.ex_out[u]) {
                    if p0[g].is_finite() {
                        land_val += q * p0[g];
                    }
                }
                if sec == farm {
                    fo += isostate_core::content::made(&C.sector_outputs[farm], st.ex_out[u]).filter(|&(g, _)| g == grain).map(|(_, q)| q).sum::<f64>();
                    fl += st.ex_labor[u];
                    fa += st.ex_lam[u];
                }
            }
            // the farms' multiplier, weighted by each town's farm hands
            for t in 0..st.T_max {
                if !st.town_active[t] {
                    continue;
                }
                let hands: f64 = (0..st.ex_sector.len().min(st.ex_labor.len())).filter(|&u| st.ex_sector[u] == farm && st.ex_town[u] == t).map(|u| st.ex_labor[u]).sum();
                if hands > 0.0 {
                    let (mult, _) = isostate_core::econ::sector_tfp(st, &C, &sim.params, farm, t, &st.pexp);
                    tfp_w += hands * mult;
                    tfp_n += hands;
                }
            }
            let ms = &st.month_stats;
            emp += ms.employment.iter().sum::<f64>();
            ag += ms.ex_labor_by_sector.iter().zip(&C.sector_digs).filter_map(|(&h, &d)| (!d).then_some(h)).sum::<f64>();
            for m in 0..C.M {
                let runs = ms.method_out[m];
                let hands = ms.firm_labor_by_method[m];
                method_hands[m] += hands;
                method_runs[m] += runs;
                works_hands += hands;
                if runs > 0.0 {
                    let out: f64 = C.method_outputs[m].iter().map(|&(g, y)| if p0[g].is_finite() { y * p0[g] } else { 0.0 }).sum();
                    let inp: f64 = (0..C.G).map(|g| { let a = C.m_in[(m, g)]; if a > 0.0 && p0[g].is_finite() { a * p0[g] } else { 0.0 } }).sum();
                    works_val += runs * out;
                    works_va += runs * (out - inp);
                }
            }
            let wage_t: f64 = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| st.wage[t] * ms.employment.get(t).copied().unwrap_or(0.0)).sum();
            wage_bill += wage_t;
            gdp_nom += ms.hh_spend + ms.lord_spend + ms.urban_rent + st.m_invest;
        }
        let year = sim.year;
        sim::end_year(&mut sim);
        let st = &sim.st;
        let t1 = sim.t;
        let mean = |name: &str| {
            let v = st.series.get(name);
            let y: Vec<f64> = v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
            if y.is_empty() { f64::NAN } else { y.iter().sum::<f64>() / y.len() as f64 }
        };
        let pop = mean("pop");
        let cpi = mean("cpi");
        // a good first priced after 1750 takes its first price, back in 1750's money
        let nat = isostate_core::observer::national_prices(st);
        for g in 0..C.G {
            if !(p0[g].is_finite() && p0[g] > 0.0) && nat[g].is_finite() && nat[g] > 0.0 && cpi > 0.0 {
                p0[g] = nat[g] / cpi;
            }
        }
        for m in 0..C.M {
            if method_hands[m] > 0.0 && first_work[m] == 0 {
                first_work[m] = year;
            }
            if runs_hand0[m].is_nan() && method_hands[m] > 0.0 {
                runs_hand0[m] = method_runs[m] / method_hands[m];
            }
        }
        let out_hd = mean("gdp_pc");
        if year == 1750 {
            base = (out_hd, mean("real_wage"), 0.0);
        }
        if (year - 1750) % every == 0 || year == end {
            let land_hands = ag.max(1e-9);
            println!(
                "{:>5} {:>8.0} {:>5.3} {:>5.1} {:>5.1} {:>6.2} {:>6.2} {:>5.2} {:>5.2} {:>6.1} {:>5.1} {:>6.2} {:>6.3} {:>6.2} {:>5.2} | {:>7.3} {:>7.3} {:>7.3} {:>8.2} {:>5.1}",
                year,
                pop,
                emp / 12.0 / pop,
                100.0 * ag / emp,
                100.0 * fl / emp,
                fa / 12.0 * SQUARE_HA / pop,
                fo / fl.max(1e-9),
                tfp_w / tfp_n.max(1e-9),
                isostate_core::machines::island_quality(st, &C, &sim.params),
                mean("wage") / (mean("price_grain") * C.subsistence[0]),
                100.0 * mean("budget_food"),
                mean("real_wage"),
                out_hd,
                out_hd / base.0,
                sums.bare_ratio(),
                land_val / land_hands,
                works_val / works_hands.max(1e-9),
                works_va / works_hands.max(1e-9),
                {
                    let plant: f64 = (0..st.f_alive.len()).filter(|&f| st.f_alive[f]).map(|f| {
                        let m = st.method(f);
                        st.f_K[f] * (0..C.G).map(|g| { let a = C.m_cap[(m, g)]; if a > 0.0 && p0[g].is_finite() { a * p0[g] } else { 0.0 } }).sum::<f64>()
                    }).sum();
                    plant / (works_hands / 12.0).max(1e-9)
                },
                100.0 * wage_bill / gdp_nom.max(1e-9),
            );
            // the measure: one over the real wage is the shares of 1750's basket times each price in wages over 1750's
            let w = mean("wage");
            let mut parts: Vec<(f64, f64, usize)> = (0..C.G)
                .filter(|&g| known0[g] && basket0[g] > 0.0)
                .map(|g| {
                    let s = basket0[g] * p0[g] / spent0;
                    let r = if nat[g].is_finite() { (nat[g] / w) / (p0[g] / w0) } else { f64::NAN };
                    (s, r, g)
                })
                .collect();
            parts.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            let inv: f64 = parts.iter().filter(|p| p.1.is_finite()).map(|p| p.0 * p.1).sum();
            let mut line = format!("{year} measure: 1/rwage {:.3} (rwage {:.2}) |", inv, 1.0 / inv);
            for &(s, r, g) in parts.iter().take(10) {
                line.push_str(&format!(" {} {:.0}% x{:.2} ={:.3};", C.good_name[g], 100.0 * s, r, s * r));
            }
            measure_lines.push(line);
            // the methods with most hands
            let mut ms: Vec<usize> = (0..C.M).filter(|&m| method_hands[m] > 0.0).collect();
            ms.sort_by(|&a, &b| method_hands[b].partial_cmp(&method_hands[a]).unwrap());
            let mut line = format!("{year} methods (works hands {:.0}):", works_hands / 12.0);
            for &m in ms.iter().take(12) {
                let rh = method_runs[m] / method_hands[m];
                line.push_str(&format!(
                    " {} {:.0}% A{:.2} r/h {:.3}(x{:.2}) from {};",
                    C.method_name[m],
                    100.0 * method_hands[m] / works_hands,
                    st.method_A[m],
                    rh,
                    rh / runs_hand0[m],
                    first_work[m]
                ));
            }
            methods_lines.push(line);
            // the land by sector: its share of the hands, its multiplier (tools, machines, improvements),
            // and its make a hand against 1750's
            let mut line = format!("{year} land (steel made in all {:.0}):", {
                let steel = C.good_index.get("steel").copied();
                steel.map_or(0.0, |s| (0..C.M).filter_map(|m| C.method_outputs[m].iter().find(|o| o.0 == s).map(|&(_, y)| y * st.method_Q[m])).sum::<f64>())
            });
            for sec in 0..C.NS {
                let (h, o) = (sec_hands[sec], sec_out[sec]);
                if h <= 0.0 {
                    continue;
                }
                let mh = o / h;
                if sec_make0[sec].is_nan() {
                    sec_make0[sec] = mh;
                }
                line.push_str(&format!(" {} {:.1}% x{:.2} make/h x{:.2};", C.sector_name[sec], 100.0 * h / emp, sec_tfp[sec] / h, mh / sec_make0[sec]));
            }
            land_lines.push(line);
        }
    }
    // the goods made at the end, by name, as the report counts them (a works at work that makes it)
    {
        let st = &sim.st;
        let mut made = vec![false; C.G];
        for f in (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_K[f] > 0.0) {
            for &(g, _) in &C.method_outputs[st.method(f)] {
                made[g] = true;
            }
        }
        let names: Vec<&str> = (0..C.G).filter(|&g| made[g]).map(|g| C.good_name[g].as_str()).collect();
        println!("goods made at the end ({}): {}", names.len(), names.join(" "));
    }
    println!("the land by sector: share of all hands, the multiplier, make a hand over its first printed year's");
    for l in &land_lines {
        println!("{l}");
    }
    println!("the measure: each good's share of 1750's basket, its price in wages over 1750's, and its part of 1/rwage");
    for l in &measure_lines {
        println!("{l}");
    }
    println!("the methods with most hands: share of the works' hands, learning A, runs a hand (over its first year's), first year at work");
    for l in &methods_lines {
        println!("{l}");
    }
}
