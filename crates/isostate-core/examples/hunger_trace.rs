//! A people against its food, year by year: why a people grows, stops or
//! shrinks (docs/rules/people.md; the trace of planet 2's colony, devlog, 20
//! December 2026, "Why planet 2's colony explodes"). A line every `--every`
//! years, its flows a thousand of the mean people: births (`bth`), deaths
//! (`dth`), of them the dearth's (`dearth`, the worst month's food in each town
//! on its people), settlers from abroad (`came`), those who took ship (`left`)
//! and those who moved between towns (`moved`); then the wage over the basket of
//! 1750 (`1750`, the report's twentieth column), the living a head (`y`, baskets
//! after rent, which births and deaths read), its running mean (`ybar`), the
//! women's living over the living they grew up in (`y/rsd`), children a woman,
//! life at birth, the hungry months since the last line (a group somewhere under
//! the famine line), the share of people hungry in a mean month (`hshr`), food
//! eaten a head (kcal a day, a ration being 1,970), grain made a head (loads a
//! year: twelve are a year's bare food, were it all grain), acres farmed a head,
//! food's share of the budget and the share of free land that lifts births
//! (`lift`). Under each line: the crops sown; the wage, the cost of living and
//! the real wage chained and linked (the report's); and the basket of 1750's
//! eight largest goods, each with its share of that basket's cost then, its price
//! now over then, and its share of what is bought now.
//!
//!     cargo run -p isostate-core --profile work --example hunger_trace -- --seed 2 --start landfall --end-year 2050 [--every 10] [--towns 4] [--set name=value]
//!
//! `--towns N` prints the N largest towns under each line: their people, `y`,
//! `ybar`, worst month's food, births and settlers a thousand, and free land.
#![allow(non_snake_case)]
use isostate_core::ages::births;
use isostate_core::params::Rules;
use isostate_core::{report, sim};

/// Acres in a square of 2 km.
const SQUARE_ACRES: f64 = 400.0 / 0.404_686;
/// A ration a month, kcal a day (data/content.toml: 18.1 kg of grain a month).
const RATION_KCAL: f64 = 1970.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(2, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "landfall".into());
    let end: i64 = arg("--end-year").map_or(2050, |s| s.parse().expect("a year"));
    let every: i64 = arg("--every").map_or(10, |s| s.parse().expect("years"));
    let n_towns: usize = arg("--towns").map_or(0, |s| s.parse().expect("towns"));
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
    let farm = C.sector_name.iter().position(|n| n == "farm");
    println!("planet {seed}, {start}");
    println!(
        "{:>5} {:>9} {:>5} {:>5} {:>6} {:>5} {:>5} {:>5} {:>5} {:>6} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>6}",
        "year", "people", "bth", "dth", "dearth", "came", "left", "moved", "1750", "y", "ybar", "y/rsd", "kids", "life", "hungr", "hshr", "kcal", "grain", "acres", "food%", "lift", "towns", "secs"
    );
    let mut hungry = 0usize;
    let mut hungry_share = 0.0;
    let mut eaten = 0.0;
    let mut left0 = sim.st.pp_emigrants;
    let mut people0 = sim.st.pop.iter().sum::<f64>();
    while sim.year <= end {
        let t0 = std::time::Instant::now();
        let (mut h_share, mut ate) = (0.0, 0.0);
        let mut h_months = 0;
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
            let m = &sim.st.engel.meals.month;
            h_months += (m.hungry > 0.0) as usize;
            if m.people > 0.0 {
                h_share += m.hungry / m.people / 12.0;
                ate += m.eaten.iter().sum::<f64>() / m.people / 12.0;
            }
        }
        hungry += h_months;
        hungry_share += h_share;
        eaten += ate;
        // the dearth's deaths as the year's step will read them: the worst month's food in
        // each town (`food_min_acc`, cleared by the step) on its people
        let st = &sim.st;
        let dearth: f64 = (0..st.T_max)
            .filter(|&t| st.town_active[t])
            .map(|t| P.people.dearth * isostate_core::peopling::dearth_depth(&P.people, st.food_min_acc[t]) * st.pop[t])
            .sum();
        let food_min: Vec<f64> = st.food_min_acc.clone();
        let year = sim.year;
        sim::end_year(&mut sim);
        // (by the clock: the core works part of a year on threads of its own, `threads`)
        let secs = t0.elapsed().as_secs_f64();
        let st = &sim.st;
        let people: f64 = st.pop.iter().sum();
        let mid = 0.5 * (people0 + people).max(1.0);
        let came = st.immigration.years.last().filter(|(y, _)| *y == year).map_or(0.0, |(_, n)| *n);
        let left = st.pp_emigrants - left0;
        left0 = st.pp_emigrants;
        let moved: f64 = {
            let f = &st.migration_flow;
            let mut s = 0.0;
            for i in 0..f.rows {
                for j in 0..f.cols {
                    if i != j {
                        s += f[(i, j)];
                    }
                }
            }
            s
        };
        people0 = people;
        if (year - 1750) % every != 0 && year != end {
            continue;
        }
        let t1 = sim.t;
        let mean = |name: &str| {
            let v = st.series.get(name);
            let m: Vec<f64> = v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
            m.iter().sum::<f64>() / m.len().max(1) as f64
        };
        let sum12 = |name: &str| {
            let v = st.series.get(name);
            v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).sum::<f64>()
        };
        let (mut n, mut ny, mut nyb, mut nlift) = (0.0, 0.0, 0.0, 0.0);
        let (mut w, mut wyr) = (0.0, 0.0);
        for t in 0..st.T_max {
            if !st.town_active[t] {
                continue;
            }
            let Some(c) = st.ages.cohorts(t) else { continue };
            let p = c.people();
            if !(p > 0.0) {
                continue;
            }
            let y = st.y_ratio.get(t).copied().unwrap_or(f64::NAN);
            n += p;
            ny += p * y;
            nyb += p * st.ages.ybar.get(t).copied().unwrap_or(f64::NAN);
            nlift += p * st.frontier.lifted.get(t).copied().unwrap_or(0.0);
            for (age, _, m, car) in c.each() {
                if births::MOTHERS.contains(&age) && car.raised > 0.0 {
                    w += 0.5 * m;
                    wyr += 0.5 * m * y / car.raised;
                }
            }
        }
        let a = st.ages.years.last().cloned().unwrap_or_default();
        let k = |v: f64| 1000.0 * v / mid;
        let farm_sq: f64 = farm.map_or(0.0, |s| (0..st.N).map(|c| if st.lam.rows > s { st.lam[(s, c)] } else { 0.0 }).sum());
        let grain = sum12("out_grain") / people.max(1.0);
        let n_active = st.town_active.iter().filter(|&&x| x).count();
        println!(
            "{:>5} {:>9.0} {:>5.1} {:>5.1} {:>6.1} {:>5.1} {:>5.1} {:>5.1} {:>5.2} {:>6.2} {:>5.2} {:>5.2} {:>5.2} {:>5.1} {:>5} {:>5.2} {:>5.0} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5} {:>6.2}",
            year,
            people,
            a.births_k,
            a.deaths_k,
            k(dearth),
            k(came),
            k(left),
            k(moved),
            mean("real_wage"),
            ny / n,
            nyb / n,
            wyr / w.max(1e-9),
            a.children,
            a.life,
            hungry,
            hungry_share / every.min(year - 1749).max(1) as f64,
            eaten / every.min(year - 1749).max(1) as f64 * RATION_KCAL,
            grain,
            farm_sq * SQUARE_ACRES / people.max(1.0),
            mean("budget_food"),
            nlift / n,
            n_active,
            secs
        );
        hungry = 0;
        hungry_share = 0.0;
        eaten = 0.0;
        if (year - 1750) % every == 0 {
            println!("    {}", report::Crops::read(&sim).line().trim());
            println!(
                "    wage {:.3}, cpi {:.3}, grain price {:.3}, living {:.2}, wage/grain {:.2}, on land {:.1}%, real wage chained {:.2}, linked {:.2}",
                mean("wage"),
                mean("cpi"),
                mean("price_grain"),
                mean("real_income"),
                mean("wage") / (mean("price_grain") * C.subsistence[0]),
                100.0 * mean("ag_share"),
                mean("real_wage_chained"),
                if st.series.index.contains_key("real_wage_linked") { mean("real_wage_linked") } else { f64::NAN }
            );
            // the fixed basket the real wage is read on: its largest goods by their value in
            // 1750, each with its price now over then and its share of what is bought now
            let p_now = isostate_core::observer::national_prices(st);
            let base: f64 = (0..C.G).map(|g| st.cpi_basket[g] * st.cpi_base_prices[g]).sum();
            let now_q: Vec<f64> = (0..C.G).map(|g| (0..st.T_max).map(|t| st.month_stats.hh_got[(t, g)] + st.month_stats.lord_got[(t, g)]).sum()).collect();
            let spent: f64 = (0..C.G).map(|g| now_q[g] * p_now[g]).sum();
            let mut order: Vec<usize> = (0..C.G).filter(|&g| st.cpi_basket[g] > 0.0).collect();
            order.sort_by(|&a, &b| (st.cpi_basket[b] * st.cpi_base_prices[b]).total_cmp(&(st.cpi_basket[a] * st.cpi_base_prices[a])));
            let words: Vec<String> = order
                .iter()
                .take(8)
                .map(|&g| {
                    format!(
                        "{} {:.0}% x{:.2} now {:.0}%",
                        C.good_name[g],
                        100.0 * st.cpi_basket[g] * st.cpi_base_prices[g] / base.max(1e-12),
                        p_now[g] / st.cpi_base_prices[g].max(1e-12),
                        100.0 * now_q[g] * p_now[g] / spent.max(1e-12)
                    )
                })
                .collect();
            println!("    basket of 1750: {}", words.join(", "));
        }
        if n_towns > 0 {
            let mut order: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).collect();
            order.sort_by(|&a, &b| st.pop[b].total_cmp(&st.pop[a]));
            for &t in order.iter().take(n_towns) {
                let p = st.pop[t].max(1.0);
                let tc = st.immigration.came.get(t).copied().unwrap_or(0.0);
                println!(
                    "      {:<14} {:>9.0} y {:>5.2} ybar {:>5.2} food min {:>4.2} births/k {:>5.1} came/k {:>5.1} lift {:>4.2} coast {}",
                    st.town_name[t],
                    p,
                    st.y_ratio.get(t).copied().unwrap_or(f64::NAN),
                    st.ages.ybar.get(t).copied().unwrap_or(f64::NAN),
                    food_min.get(t).copied().unwrap_or(f64::NAN),
                    1000.0 * st.ages.town_births.get(t).copied().unwrap_or(0.0) / p,
                    1000.0 * tc / p,
                    st.frontier.lifted.get(t).copied().unwrap_or(0.0),
                    st.world.coast[st.town_node[t]]
                );
            }
        }
    }
}
