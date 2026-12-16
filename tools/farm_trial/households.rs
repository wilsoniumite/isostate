//! Experiment only. Hook just before households submit their orders, and
//! after the ledger has assigned their deliveries. No second market.
use crate::{content::Content, engel, mat::Mat, params::Params, state::State};
mod choice;
pub use choice::Policy;

const BUDGETS: [f64; 5] = [0.375, 0.525, 0.8, 1.25, 2.05];

#[derive(Default, Debug, Clone)]
pub struct Trial {
    pub policy: Policy,
    // Absolute stock per town and group, surviving the year's population changes.
    stock: Vec<[f64; 5]>,
    pub month: Reading,
}

#[derive(Default, Debug, Clone)]
pub struct Reading {
    pub people: f64,
    pub asked: f64,
    pub delivered: f64,
    pub other_grain: f64,
    pub ate: f64,
    pub upgraded: f64,
    pub open: f64,
    pub lost: f64,
    pub close: f64,
    pub hungry: f64,
    pub town_hungry: f64,
    pub gap: f64,
    pub bottom: f64,
    pub top: f64,
    pub bottom_hungry: f64,
    pub basics: f64,
}

fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 1e-8 * (1. + b.abs()),
        "expected {b}, got {a}"
    );
}

pub fn orders(
    st: &mut State,
    c: &Content,
    p: &Params,
    pc: &[f64],
    unit: &Mat,
    q: &mut Mat,
) -> Vec<Mat> {
    let policy = st.trial.policy;
    st.trial.stock.resize(st.T_max, [0.; 5]);
    if matches!(policy, Policy::Game | Policy::Counted) {
        return vec![q.clone()];
    }

    assert!(p.engel.enabled);
    let rich = engel::rich_now(c, &p.engel, st.engel.year_now);
    assert!(crate::care::town_rich(st, c, p, &rich).is_none());
    let groups = policy.groups();
    let mut plans = Vec::new();
    q.data.fill(0.);
    for (i, &weight) in BUDGETS.iter().take(groups).enumerate() {
        let factor = if groups == 1 { 1. } else { weight };
        let cash: Vec<_> = pc.iter().map(|&x| x * factor).collect();
        let (mut plan, _) = engel::les(&cash, unit, &c.subsistence, &c.shares, &rich, &p.engel);
        for t in 0..st.T_max {
            if st.pop[t] <= 0. {
                continue;
            }
            let row = plan.row_mut(t);
            let prices = unit.row(t);
            let cost = |r: &[f64]| r.iter().zip(prices).map(|(x, p)| x * p).sum::<f64>();
            close(cost(row), cash[t]);
            if policy.ladder() && cash[t] > 0. {
                // Keep the relative mix of the other needs, including brewing.
                let old = st.trial.stock[t][i] * groups as f64 / st.pop[t];
                let other = cash[t] - row[0] * prices[0];
                assert!(other > 0.);
                row[0] = policy.order(cash[t] / prices[0], old);
                let scale = (cash[t] - row[0] * prices[0]) / other;
                for x in &mut row[1..] {
                    *x *= scale;
                }
                close(cost(row), cash[t]);
            }
            for (avg, &x) in q.row_mut(t).iter_mut().zip(row.iter()) {
                assert!(x.is_finite() && x >= 0.);
                *avg += x / groups as f64;
            }
            if i + 1 == groups {
                close(cost(q.row(t)), pc[t]);
            }
        }
        plans.push(plan);
    }
    plans
}

impl Trial {
    pub fn receive(
        &mut self,
        c: &Content,
        pop: &[f64],
        plans: &[Mat],
        share: &Mat,
        fill: &Mat,
        got: &Mat,
        ratio: &mut [f64],
    ) {
        let g = c.gi("grain");
        assert_eq!(c.subsistence[0], 1.);
        for k in 0..c.G {
            assert_eq!(c.props[(k, 0)], if k == g { 1. } else { 0. });
        }
        let decay = c.decay[g].unwrap();
        let mut r = Reading::default();
        for (t, &people) in pop.iter().enumerate() {
            let heads = people / plans.len() as f64;
            let mut eaten = 0.;
            let mut receipts = 0.;
            let mut other = 0.;
            let mut service_fill = vec![0.; c.S];
            for (s, f) in service_fill.iter_mut().enumerate() {
                *f = (0..c.G)
                    .map(|k| share[(t, k * c.S + s)] * fill[(t, k)])
                    .sum();
            }
            for (i, plan) in plans.iter().enumerate() {
                let stock = &mut self.stock[t][i];
                r.open += *stock;
                if heads > 0. {
                    let ask = plan[(t, 0)];
                    let purchase = ask * fill[(t, g)];
                    let uses = self.policy.use_grain(*stock / heads + purchase);
                    let food = uses.eat;
                    r.asked += heads * ask;
                    receipts += heads * purchase;
                    eaten += heads * food;
                    r.upgraded += heads * uses.extra;
                    *stock = heads * uses.keep;
                    let hungry = if food < 0.82 { heads } else { 0. };
                    r.hungry += hungry;
                    r.gap += heads * (1. - food).max(0.);
                    if i == 0 {
                        r.bottom += people * food;
                        r.bottom_hungry += hungry * plans.len() as f64;
                    }
                    if i + 1 == plans.len() {
                        r.top += people * food;
                    }
                    let mut cover = 0.;
                    let mut n = 0;
                    for s in 1..c.S {
                        if c.props[(g, s)] > 0. {
                            other += heads * plan[(t, s)] * share[(t, g * c.S + s)] * fill[(t, g)]
                                / c.props[(g, s)];
                        }
                        if c.subsistence[s] > 0. {
                            cover += (plan[(t, s)] * service_fill[s] / c.subsistence[s]).min(1.);
                            n += 1;
                        }
                    }
                    r.basics += heads * cover / n as f64;
                }
                r.lost += *stock * decay;
                *stock *= 1. - decay;
                r.close += *stock;
            }
            close(receipts + other, got[(t, g)]);
            r.other_grain += other;
            r.delivered += receipts;
            r.ate += eaten;
            r.people += people;
            if eaten < 0.82 * people {
                r.town_hungry += people;
            }
            if self.policy != Policy::Game {
                ratio[t] = eaten / people.max(1.);
            }
        }
        close(r.open + r.delivered, r.ate + r.upgraded + r.lost + r.close);
        self.month = r;
    }
}
