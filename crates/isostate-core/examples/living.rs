//! The living of 1750 taken apart, year by year: the welfare ratio (the hands'
//! budget a head over the bare living a head, the report's `living`), what a farm
//! hand makes, the farms' share of the work, the workers a head, what a month's
//! wage buys in grain, food's share of the budget, the hands' income against the
//! wage bill (`inc/w`, the books' `to_households / wage_bill`; `spd/w`, what they
//! spent on goods and house rent over it; `div/w`, `mer/w` and `new/w`, the
//! works' dividends to the households, the merchants' dividends and the new money
//! and the fund over it), births and deaths a thousand, life at birth, the goods
//! made and the hungry months; and the farms' bushels of grain an acre in the year
//! and acres a farm hand (`bu/ac`, `ac/hd`).
//!
//!     cargo run -p isostate-core --release --example living -- --seed 1 --start settled --end-year 1850 [--people N]
//!
//! `--people` sets the people of 1750 past the island setting's range (a trial of
//! the start's density, not a setting a player has).
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{report, sim};

/// A ration of grain, kg: matter's wheat unit (`data/matter/content.toml`, the farm's row).
const GRAIN_KG: f64 = 18.1;
/// A bushel of wheat, kg (Clark's, as matter's `living.rs` takes it).
const BUSHEL_KG: f64 = 27.2;
/// A square of 2 km a side in acres: 400 ha at 2.471 acres a hectare.
const SQUARE_ACRES: f64 = 400.0 * 2.471;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let end: i64 = arg("--end-year").map_or(1900, |s| s.parse().expect("a year"));
    let every: i64 = arg("--every").map_or(10, |s| s.parse().expect("years"));
    let mut P = report::params(seed, &start, Some(end)).expect("the planet");
    if let Some(n) = arg("--people") {
        let n: f64 = n.parse().expect("people");
        if P.start.landfall {
            P.start.people = n;
        } else {
            P.pop0 = n.round() as i64;
        }
    }
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    let farm = C.sector_name.iter().position(|n| n == "farm").expect("a farm sector");
    let grain = C.sector_good[farm];
    let land_cells = sim.st.world.land.iter().filter(|&&l| l).count() as f64;
    println!("planet {seed}, {start}, {} people in 1750 on {land_cells} land squares of 4 km2", P.pop0);
    println!(
        "{:>5} {:>9} {:>6} {:>7} {:>7} {:>6} {:>6} {:>6} {:>7} {:>7} {:>7} {:>5} {:>5} {:>6} {:>6} {:>5} {:>6} {:>6} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5}",
        "year", "people", "a km2", "living", "wage/gr", "wk/hd", "farm%", "land%", "make/hd", "L/sq", "farmsq", "bu/ac", "ac/hd", "food%", "rwage", "hungr", "wage", "school", "kids", "bth/k", "dth/k", "life", "spd/w", "inc/w", "div/w", "mer/w", "new/w", "goods", "secs"
    );
    let mut slowest = (0.0f64, 0i64);
    let mut hungry_total = 0usize;
    while sim.year <= end {
        let (mut fo, mut fl, mut fa, mut emp, mut ag) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut hungry = 0;
        let cpu0 = report::thread_cpu_seconds();
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
            let st = &sim.st;
            hungry += (st.engel.meals.month.hungry > 0.0) as usize;
            for u in 0..st.ex_sector.len().min(st.ex_out.len()).min(st.ex_labor.len()) {
                if st.ex_sector[u] == farm {
                    fo += isostate_core::content::made(&C.sector_outputs[farm], st.ex_out[u]).filter(|&(g, _)| g == grain).map(|(_, q)| q).sum::<f64>();
                    fl += st.ex_labor[u];
                    fa += st.ex_lam[u];
                }
            }
            let ms = &st.month_stats;
            emp += ms.employment.iter().sum::<f64>();
            ag += ms.ex_labor_by_sector.iter().zip(&C.sector_digs).filter_map(|(&h, &d)| (!d).then_some(h)).sum::<f64>();
        }
        hungry_total += hungry;
        let year = sim.year;
        sim::end_year(&mut sim);
        let secs = report::thread_cpu_seconds().zip(cpu0).map_or(f64::NAN, |(b, a)| b - a);
        if secs > slowest.0 {
            slowest = (secs, year);
        }
        let st = &sim.st;
        let t1 = sim.t;
        let mean = |name: &str| {
            let v = st.series.get(name);
            let y: Vec<f64> = v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
            if y.is_empty() { f64::NAN } else { y.iter().sum::<f64>() / y.len() as f64 }
        };
        let pop = mean("pop");
        let last = |name: &str| st.series.get(name).get(t1.wrapping_sub(1)).copied().unwrap_or(f64::NAN);
        // the books' year: what the hands received over the wage bill
        let inc_w = st.acct.years.last().map_or(f64::NAN, |y| y.to_households / y.wage_bill);
        // and its parts past pay: the works' dividends, the merchants', the new money and the fund
        let part = |f: fn(&isostate_core::accounts::IslandYear) -> f64| st.acct.years.last().map_or(f64::NAN, |y| f(y) / y.wage_bill);
        let mut is_made = vec![false; C.G];
        for f in (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_K[f] > 0.0) {
            for &(g, _) in &C.method_outputs[st.method(f)] {
                is_made[g] = true;
            }
        }
        let made = is_made.iter().filter(|&&m| m).count();
        if (year - 1750) % every == 0 || year == end {
            println!(
                "{:>5} {:>9.0} {:>6.1} {:>7.2} {:>7.2} {:>6.3} {:>6.1} {:>6.1} {:>7.1} {:>7.1} {:>7.0} {:>5.1} {:>5.1} {:>6.1} {:>6.2} {:>5} {:>6.2} {:>6.1} {:>5.2} {:>5.1} {:>5.1} {:>5.1} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5} {:>5.2}",
                year,
                pop,
                pop / (4.0 * land_cells),
                mean("real_income"),
                mean("wage") / (mean("price_grain") * C.subsistence[0]),
                emp / 12.0 / pop,
                100.0 * fl / emp,
                100.0 * ag / emp,
                fo / fl.max(1e-9),
                fl / fa.max(1e-9),
                fa / 12.0,
                fo * GRAIN_KG / BUSHEL_KG / (fa / 12.0 * SQUARE_ACRES).max(1e-9),
                fa * SQUARE_ACRES / fl.max(1e-9),
                100.0 * mean("budget_food"),
                mean("real_wage"),
                hungry,
                mean("wage"),
                last("ages_school"),
                last("ages_children"),
                mean("ages_births_k"),
                mean("ages_deaths_k"),
                mean("ages_life"),
                part(|y| y.spend_households + y.rent_town),
                inc_w,
                part(|y| y.div_households),
                part(|y| y.merchants_div),
                part(|y| y.issue + y.fund_div),
                made,
                secs,
            );
        }
    }
    println!("hungry months in all: {hungry_total}; slowest year {} at {:.2} s of processor", slowest.1, slowest.0);
}
