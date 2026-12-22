//! A history year by year, for why its people grow or fall (supply.md, piece
//! 3, round three's trace, 20 December 2026). Each line is a year from
//! `--from` to `--to`: the people; the births, the deaths and a dearth's toll
//! a thousand, and what came or went besides (the rest of the year's change);
//! children a woman and life at birth; years of school; the report's real
//! wage (the linked one) and living a head; the share on the land, and the
//! hands the land and the works hired; the market's fill of grain; the share
//! of people under the food line, the month's mean, and the worst month's
//! food over need in the worst town; and the budget's main shares.
//!
//!     cargo run --profile work -p isostate-core --example trace -- --seed 1 --start half --from 1790 --to 1840
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{report, sim};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let from: i64 = arg("--from").map_or(1790, |s| s.parse().expect("a year"));
    let to: i64 = arg("--to").map_or(1840, |s| s.parse().expect("a year"));
    let P = report::params(seed, &start, Some(to)).expect("the planet");
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    let grain = C.good_index.get("grain").copied();
    // the budget's shares a year, by need, and the needs shown: the five largest of the first year shown
    let mut shown: Vec<usize> = Vec::new();
    println!(
        "{:>5} {:>8} {:>6} {:>6} {:>6} {:>6} {:>5} {:>5} {:>5} {:>6} {:>6} {:>5} {:>7} {:>7} {:>6} {:>6} {:>6} {:>5}  budget",
        "year", "people", "birth", "death", "dearth", "moved", "ch/w", "life", "schl", "wage", "living", "land", "land_h", "works_h", "grain", "under", "worst", "hung"
    );
    while sim.year <= to {
        let year = sim.year;
        let people0: f64 = sim.st.pop.iter().sum();
        let mut hungry = 0usize;
        let mut under = 0.0;
        let mut baskets = isostate_core::basket::Sums::default();
        let (mut asked_g, mut sold_g) = (0.0, 0.0);
        for month in 0..12 {
            sim::run_month(&mut sim, month).unwrap_or_else(|e| panic!("{year}: {e}"));
            let st = &sim.st;
            let m = &st.engel.meals.month;
            hungry += (m.hungry > 0.0) as usize;
            under += if m.people > 0.0 { m.hungry / m.people } else { 0.0 } / 12.0;
            baskets.add_month(st, &sim.content, &sim.params);
            if let Some(g) = grain {
                for t in 0..st.month_requests.rows.min(st.T_max) {
                    asked_g += st.month_requests[(t, g)];
                    sold_g += st.month_sold[(t, g)];
                }
            }
        }
        // a dearth's toll as the year's step will ask it (`ages::year`): the dearth's weight
        // times each town's worst dearth of the year times its people
        let st = &sim.st;
        let T = st.T_max.min(st.pop.len());
        let dearth: f64 = (0..T).map(|t| sim.params.people.dearth * st.engel.meals.peak_dearth(t) * st.pop[t]).sum();
        let worst = (0..T).filter(|&t| st.town_active[t] && st.pop[t] > 0.0).map(|t| st.food_min_acc[t]).fold(f64::INFINITY, f64::min);
        let land: f64 = st.ex_Lprev.iter().sum();
        let works: f64 = (0..st.F_count).filter(|&f| st.f_alive[f]).map(|f| st.f_labor[f]).sum();
        // the budget's shares, the year's mean of each need's
        let s = &st.series;
        let t1 = sim.t;
        let shares: Vec<f64> = C
            .service_name
            .iter()
            .map(|name| {
                let Some(&k) = s.index.get(&format!("budget_{name}")) else { return f64::NAN };
                let m = &s.data[k][t1.saturating_sub(12)..t1];
                let ok: Vec<f64> = m.iter().copied().filter(|x| x.is_finite()).collect();
                if ok.is_empty() { f64::NAN } else { ok.iter().sum::<f64>() / ok.len() as f64 }
            })
            .collect();
        sim::end_year(&mut sim);
        if year < from {
            continue;
        }
        let r = report::read_year(&sim, hungry, &baskets, None);
        let a = sim.st.ages.years.last().cloned().unwrap_or_default();
        let people: f64 = sim.st.pop.iter().sum();
        let mid = 0.5 * (people0 + people);
        let change_k = if mid > 0.0 { (people - people0) / mid * 1000.0 } else { f64::NAN };
        let moved = change_k - a.births_k + a.deaths_k;
        if shown.is_empty() {
            let mut by: Vec<usize> = (0..shares.len()).filter(|&k| shares[k].is_finite()).collect();
            by.sort_by(|&x, &y| shares[y].total_cmp(&shares[x]));
            shown = by.into_iter().take(5).collect();
        }
        let budget: Vec<String> = shown.iter().map(|&k| format!("{} {:.2}", C.service_name[k], shares[k])).collect();
        println!(
            "{:>5} {:>8.0} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>5.2} {:>5.1} {:>5.2} {:>6.2} {:>6.2} {:>5.2} {:>7.0} {:>7.0} {:>6.3} {:>6.3} {:>6.3} {:>5}  {}",
            year,
            people,
            a.births_k,
            a.deaths_k,
            if mid > 0.0 { dearth / mid * 1000.0 } else { f64::NAN },
            moved,
            a.children,
            a.life,
            a.school,
            r.v[2],
            r.v[11],
            r.v[17],
            land,
            works,
            if asked_g > 0.0 { sold_g / asked_g } else { f64::NAN },
            under,
            worst,
            hungry,
            budget.join(", ")
        );
    }
}
