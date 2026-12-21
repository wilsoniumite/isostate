//! The works' sizes over a history, beside history's (least-sizes, 21 December 2026).
//!
//! Every `--every` years: the people, the linked wage, the hungry months since the last line,
//! the making works' hands and the share of them in works of 20, 100, 500 and 1,000 hands or
//! more (a "works" here is one shop: a counted record's hands over its shops), the records,
//! the shops and the idle shells among them (under one hand), and the largest kinds. At every
//! fiftieth year: the methods known somewhere with no works standing.
//!
//!     cargo run --profile work -p isostate-core --example sizes -- --seed 7 --start half --end-year 2000
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{report, sim};
use std::collections::BTreeMap;

/// Services, offices, shops and builders: not making works (the late-industry report's list, with the
/// emporium and the trades of building).
const NOT_MAKING: [&str; 9] = ["care_homes", "services", "offices", "emporium", "make_penny_post", "masons", "bricklayers", "carpenters", "contract_builders"];

fn median(v: &mut [(f64, f64)]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let tot: f64 = v.iter().map(|x| x.1).sum();
    let mut acc = 0.0;
    for &(x, w) in v.iter() {
        acc += w;
        if acc >= 0.5 * tot {
            return x;
        }
    }
    v.last().map_or(0.0, |x| x.0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let from: i64 = arg("--from").map_or(1750, |s| s.parse().expect("a year"));
    let end: i64 = arg("--end-year").map_or(2000, |s| s.parse().expect("a year"));
    let every: i64 = arg("--every").map_or(10, |s| s.parse().expect("years"));
    if args.iter().any(|a| a == "--list") {
        // every method's least size: its K0 and the hands a works of that size holds at A0
        let P = report::params(seed, &start, Some(end)).expect("the planet");
        let C = &isostate_core::tree::content(&P, Rules::Game.content()).expect("the content");
        println!("method K0 least_hands labor group");
        for m in 0..C.M {
            println!("LIST {} {} {:.1} {:e}", C.method_name[m], C.m_K0[m], isostate_core::works::least_hands(C, m), C.m_labor[m]);
        }
        return;
    }
    let P = report::params(seed, &start, Some(end)).expect("the planet");
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    println!("planet {seed}, {start}");
    println!("year people wage hungry making_hands sh20 sh100 sh500 sh1000 records shops shells largest");
    let mut hungry = 0usize;
    while sim.year <= end {
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
            hungry += (sim.st.engel.meals.month.hungry > 0.0) as usize;
        }
        let year = sim.year;
        sim::end_year(&mut sim);
        if year < from || (year % every != 0 && year != end) {
            continue;
        }
        let (st, C) = (&sim.st, &sim.content);
        let t1 = sim.t;
        let mean = |name: &str| {
            let v = st.series.get(name);
            let y: Vec<f64> = v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
            if y.is_empty() { f64::NAN } else { y.iter().sum::<f64>() / y.len() as f64 }
        };
        let pop = mean("pop");
        let wage = mean(isostate_core::observer::wage_series(&sim.params, &st.series));
        let (mut tot, mut b, mut records, mut shops, mut shells) = (0.0, [0.0f64; 4], 0usize, 0.0, 0.0);
        let mut by: BTreeMap<&str, (f64, Vec<(f64, f64)>)> = BTreeMap::new();
        let mut alive = vec![false; C.M];
        for f in (0..st.F_count).filter(|&f| st.f_alive[f]) {
            let m = st.method(f);
            alive[m] = true;
            let name = C.method_name[m].as_str();
            if NOT_MAKING.contains(&name) {
                continue;
            }
            let n = st.shops(f);
            let h = st.f_labor[f] / n;
            records += 1;
            shops += n;
            if h < 1.0 {
                shells += n;
            }
            tot += st.f_labor[f];
            for (k, lim) in [20.0, 100.0, 500.0, 1000.0].iter().enumerate() {
                if h >= *lim {
                    b[k] += st.f_labor[f];
                }
            }
            let e = by.entry(name).or_insert((0.0, Vec::new()));
            e.0 += st.f_labor[f];
            e.1.push((h, n));
        }
        let mut kinds: Vec<_> = by.into_iter().collect();
        kinds.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
        let top: Vec<String> = kinds
            .iter_mut()
            .take(8)
            .map(|(n, (h, d))| {
                let mx = d.iter().map(|x| x.0).fold(0.0, f64::max);
                format!("{n} {h:.0} (median {:.1}, max {mx:.0})", median(d))
            })
            .collect();
        let tot1 = tot.max(1e-9);
        println!(
            "SIZES {year} {pop:.0} {wage:.2} {hungry} {tot:.0} {:.2} {:.2} {:.2} {:.2} {records} {shops:.0} {shells:.0} | {}",
            b[0] / tot1,
            b[1] / tot1,
            b[2] / tot1,
            b[3] / tot1,
            top.join(", ")
        );
        hungry = 0;
        if year % 50 == 0 {
            // the methods known in some town with no works standing
            let known: Vec<&str> = (0..C.M)
                .filter(|&m| !alive[m])
                .filter(|&m| {
                    C.tech_name.iter().position(|n| *n == C.method_name[m]).is_some_and(|k| (0..st.town_active.len()).any(|t| st.town_active[t] && st.know[(t, k)] > 0.5))
                })
                .map(|m| C.method_name[m].as_str())
                .collect();
            println!("IDLE {year} {}: {}", known.len(), known.join(" "));
        }
    }
}
