//! What households spent (docs/rules/engel.md): the kitchens account for the
//! food brought home, a run conserves money and repeats itself, its budget
//! shares are shares of one budget, and the chained index is one Fisher link a
//! year on what was bought. The rule of what they buy is tested in `wants.rs`.
#![allow(non_snake_case)]

use isostate_core::econ;
use isostate_core::engel;
use isostate_core::sim::{self, RunResult};
use isostate_core::{Params, test_content, test_params};

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn the_groups_buy_during_warmup_and_account_for_the_food_brought_home() {
    let mut on = isostate_core::params::test_land();
    on.end_year = Some(1750);
    let mut s = sim::start(&on, test_content());
    // The market has already spent the 1740s feeding its people.
    let mut stock = s.st.engel.meals.month.closing;
    assert!(stock > 0.);
    for month in 0..12 {
        sim::run_month(&mut s, month).unwrap();
        let m = &s.st.engel.meals.month;
        let eat = m.eaten.iter().sum::<f64>();
        assert_eq!(stock, m.opening);
        assert!((m.opening + m.delivered - eat - m.lost - m.closing).abs() < 1e-8 * (1. + m.delivered));
        assert!(m.delivered <= m.ordered + 1e-7);
        assert!((s.st.pop.iter().zip(&s.st.food_ratio).map(|(n, f)| n.max(1.) * f).sum::<f64>() - eat).abs() < 1e-7);
        stock = m.closing;
    }
}

fn run_to(P: &Params, end_year: i64) -> RunResult {
    let mut P = P.clone();
    P.end_year = Some(end_year);
    // run_with checks every month that money only changed by what was issued
    sim::run_with(&P, test_content(), false, true).expect("money is conserved every month")
}

fn engel_params(seed: u64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P
}

#[test]
fn a_run_conserves_money_and_repeats_itself() {
    let P = engel_params(3);
    let a = run_to(&P, 1794);
    let b = run_to(&P, 1794);
    let st = &a.state;
    let drift = econ::money_total(st) - (st.money_start + st.issued);
    assert!(drift.abs() <= 1e-9 * econ::money_total(st), "money drifted by {drift:e}");
    assert_eq!(a.state.series.names, b.state.series.names);
    for (k, name) in a.state.series.names.iter().enumerate() {
        assert_eq!(bits(&a.state.series.data[k]), bits(&b.state.series.data[k]), "series {name} differs between identical runs");
    }
    assert_eq!(a.events, b.events);
    // the curve's series are there, found by name wherever they stand (another
    // mechanism switched on beside it may add its own before or after them),
    // and every month has a number
    let names = &a.state.series.names;
    let budgets: Vec<String> = a.content.service_name.iter().map(|s| format!("budget_{s}")).collect();
    assert_eq!(budgets[..6], ["budget_food", "budget_warmth", "budget_shelter", "budget_clothing", "budget_implements", "budget_comfort"]);
    let indices = ["cpi_chained", "real_wage_chained", "real_income"].map(String::from);
    for name in indices.iter().chain(&budgets) {
        assert!(names.contains(name), "the curve's series {name} is missing");
        assert!(a.state.series.get(name).iter().all(|v| v.is_finite() && *v >= 0.0), "{name} has a month without a number");
    }
    // the budget shares are shares of one budget
    let months = a.state.series.get("budget_food").len();
    for t in (0..months).step_by(7) {
        let sum: f64 = budgets.iter().map(|name| a.state.series.get(name)[t]).sum();
        assert!((sum - 1.0).abs() < 1e-9, "month {t}: the budget shares add up to {sum}");
    }
}

#[test]
fn six_families_conserve_money() {
    let mut P = engel_params(7);
    P.n_families = 6;
    let r = run_to(&P, 1774);
    let st = &r.state;
    let drift = econ::money_total(st) - (st.money_start + st.issued);
    assert!(drift.abs() <= 1e-9 * econ::money_total(st), "money drifted by {drift:e}");
}

#[test]
fn the_chained_index_is_one_fisher_link_a_year_on_what_was_bought() {
    // the chain worked out again here, month by month, from the state the observer reads
    let mut P = engel_params(3);
    let years = 6;
    P.end_year = Some(1750 + years as i64 - 1);
    let mut sim = sim::start(&P, test_content());
    let G = sim.content.G;
    let (mut base_p, mut base_q) = (sim.st.cpi_base_prices.clone(), sim.st.cpi_basket.clone());
    let wage_base = sim.st.wage_base;
    let mut chain = 1.0;
    let mut want = Vec::new();
    let mut links = Vec::new();
    for _ in 0..years {
        let (mut sum_p, mut sum_q) = (vec![0.0; G], vec![0.0; G]);
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("money is conserved");
            let st = &sim.st;
            let p = isostate_core::observer::national_prices(st);
            let q: Vec<f64> = (0..G).map(|g| (0..st.T_max).map(|t| st.month_stats.hh_got[(t, g)] + st.month_stats.lord_got[(t, g)]).sum()).collect();
            // a month is read against the last complete year
            want.push(chain * engel::fisher(&base_p, &base_q, &p, &q));
            for g in 0..G {
                sum_p[g] += p[g] / 12.0;
                sum_q[g] += q[g] / 12.0;
            }
        }
        // and the year's own means close the link
        chain *= engel::fisher(&base_p, &base_q, &sum_p, &sum_q);
        links.push(chain);
        (base_p, base_q) = (sum_p, sum_q);
        let year = sim.year;
        let sim::Sim { st, content, params, rngs, events, rec, .. } = &mut sim;
        sim::yearly(st, content, params, rngs, year, events, false);
        isostate_core::observer::yearly(st, content, params, year, events);
        isostate_core::record::snapshot(rec, st, content, params, (year - content.start_year) as usize);
        sim.year += 1;
    }
    let st = &sim.st;
    let (got, wage, real) = (st.series.get("cpi_chained"), st.series.get("wage"), st.series.get("real_wage_chained"));
    assert_eq!(got.len(), want.len());
    for t in 0..want.len() {
        assert!((got[t] / want[t] - 1.0).abs() < 1e-12, "month {t}: {} against {}", got[t], want[t]);
        assert!((real[t] / (wage[t] / got[t] / wage_base) - 1.0).abs() < 1e-12, "month {t}: the real wage is not the wage over the index");
    }
    // a year's twelve readings average to the link the year closes on, nearly
    // (they differ because a month's purchases are not the year's)
    for (k, link) in links.iter().enumerate() {
        let mean = got[k * 12..k * 12 + 12].iter().sum::<f64>() / 12.0;
        assert!((mean / link - 1.0).abs() < 0.005, "year {k}: the months average {mean}, the link closes on {link}");
    }
}
