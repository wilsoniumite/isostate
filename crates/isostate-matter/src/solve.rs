//! The two solvers, written so that any stage can call them on any menu.
//!
//! (a) The cost recursion with the choice of technique: each good's price is the
//! least cost, in hours, over the rows known that make it, its inputs at their own
//! prices, iterated to a fixed point from above (Leontief 1936; Sraffa 1960). Joint
//! products two ways: `Joint::Whole` charges a row's whole cost to each output in
//! turn (each by-product thrown away: the price of a good made alone), and
//! `Joint::Credit` credits the other outputs at their current prices, never below
//! zero. A row that takes its own output (a mine drained by engines that burn its
//! coal) is solved in closed form, p = c / (q - a): it has no price once a >= q.
//!
//! (b) The activity-analysis linear programme: activity levels meeting a final
//! demand at least labour, within the sites' capacities, the surplus of any good
//! disposed of freely (lp.rs). Its duals are the prices of the goods and the rents
//! of the sites.

use crate::lp;
use crate::menu::Menu;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Joint {
    Whole,
    Credit,
}

#[derive(Clone, Debug)]
pub struct Prices {
    pub p: Vec<f64>,
    pub best: Vec<Option<usize>>,
    pub sweeps: usize,
    pub converged: bool,
}

/// The cost of a row at prices `p` and site rents `rent`, leaving out the input `skip`; None if
/// an input has no price yet.
fn cost(m: &Menu, r: &crate::menu::Row, p: &[f64], rent: &[f64], skip: Option<usize>) -> Option<f64> {
    let mut c = r.hours();
    for &(g, q) in &r.ins {
        if Some(g) == skip {
            continue;
        }
        let v = p[g];
        if !v.is_finite() {
            return None;
        }
        c += q * v;
    }
    for &(s, q) in &r.sites {
        c += q * rent.get(s).copied().unwrap_or(0.0);
    }
    let _ = m;
    Some(c)
}

pub fn recursion(m: &Menu, allowed: &[bool], joint: Joint, rent: &[f64], max_sweeps: usize) -> Prices {
    let n = m.goods.len();
    let mut p = vec![f64::INFINITY; n];
    let mut best = vec![None; n];
    let mut sweeps = 0;
    let mut converged = false;
    // first the whole-cost prices; credit starts from them
    for phase in 0..2 {
        if phase == 1 && joint == Joint::Whole {
            break;
        }
        let credit = phase == 1;
        loop {
            sweeps += 1;
            let mut changed = false;
            for (ri, r) in m.rows.iter().enumerate() {
                if !allowed[ri] {
                    continue;
                }
                for &(j, q) in &r.outs {
                    let a = r.in_of(j);
                    if q <= a {
                        continue;
                    }
                    let Some(mut c) = cost(m, r, &p, rent, Some(j)) else { break };
                    if credit {
                        for &(k, qk) in &r.outs {
                            if k != j && p[k].is_finite() {
                                c -= qk * p[k];
                            }
                        }
                    }
                    let cand = (c / (q - a)).max(0.0);
                    if cand < p[j] * (1.0 - 1e-13) - 1e-300 {
                        p[j] = cand;
                        best[j] = Some(ri);
                        changed = true;
                    }
                }
            }
            if !changed {
                converged = true;
                break;
            }
            if sweeps >= max_sweeps {
                converged = false;
                break;
            }
        }
    }
    Prices { p, best, sweeps, converged }
}

/// The linear programme for a menu: the rows a capability allows, a final demand (kg or MJ of each
/// good), the sites' capacities (a year's; None is unbounded). Returns the solution and the
/// rows' indices in the menu, one per activity.
pub fn activity(m: &Menu, allowed: &[bool], demand: &[f64]) -> (lp::Solution, Vec<usize>) {
    let rows: Vec<usize> = (0..m.rows.len()).filter(|&i| allowed[i]).collect();
    let mut cols = Vec::with_capacity(rows.len());
    let mut site_cols = Vec::with_capacity(rows.len());
    let mut cost = Vec::with_capacity(rows.len());
    // sites with a capacity become constraints; their order kept
    let capped: Vec<usize> = (0..m.sites.len()).filter(|&s| m.sites[s].cap.is_some()).collect();
    let mut site_row = vec![usize::MAX; m.sites.len()];
    for (k, &s) in capped.iter().enumerate() {
        site_row[s] = k;
    }
    for &ri in &rows {
        let r = &m.rows[ri];
        let mut c: Vec<(usize, f64)> = Vec::new();
        for &(g, q) in &r.outs {
            c.push((g, q));
        }
        for &(g, q) in &r.ins {
            c.push((g, -q));
        }
        c.sort_by_key(|x| x.0);
        let mut merged: Vec<(usize, f64)> = Vec::new();
        for (g, q) in c {
            if let Some(last) = merged.last_mut() {
                if last.0 == g {
                    last.1 += q;
                    continue;
                }
            }
            merged.push((g, q));
        }
        merged.retain(|x| x.1 != 0.0);
        cols.push(merged);
        site_cols.push(r.sites.iter().filter(|x| site_row[x.0] != usize::MAX).map(|&(s, q)| (site_row[s], q)).collect());
        cost.push(r.hours());
    }
    let cap: Vec<f64> = capped.iter().map(|&s| m.sites[s].cap.unwrap()).collect();
    let prob = lp::Problem { cols, site_cols, cost, demand: demand.to_vec(), cap };
    let mut sol = lp::solve(&prob);
    // rents back onto every site
    let mut rents = vec![0.0; m.sites.len()];
    if sol.status == lp::Status::Optimal {
        for (k, &s) in capped.iter().enumerate() {
            rents[s] = sol.rents[k];
        }
    }
    sol.rents = rents;
    (sol, rows)
}

/// The books at a solution: for every allowed row, its profit at the prices and rents (revenue
/// less inputs, labour, plant and rents). Returns (the largest profit of any row, the largest
/// absolute profit of an active row), both relative to the row's cost.
pub fn books(m: &Menu, allowed: &[bool], prices: &[f64], rents: &[f64], x: &[f64], rows: &[usize]) -> (f64, f64) {
    let mut max_profit: f64 = 0.0;
    let mut max_active: f64 = 0.0;
    let mut level = vec![0.0; m.rows.len()];
    for (k, &ri) in rows.iter().enumerate() {
        level[ri] = x[k];
    }
    for (ri, r) in m.rows.iter().enumerate() {
        if !allowed[ri] {
            continue;
        }
        let rev: f64 = r.outs.iter().map(|&(g, q)| q * prices[g]).sum();
        let c: f64 = r.hours() + r.ins.iter().map(|&(g, q)| q * prices[g]).sum::<f64>() + r.sites.iter().map(|&(s, q)| q * rents[s]).sum::<f64>();
        let scale = c.abs().max(rev.abs()).max(1e-12);
        let profit = (rev - c) / scale;
        max_profit = max_profit.max(profit);
        if level[ri] > 1e-12 {
            max_active = max_active.max(profit.abs());
        }
    }
    (max_profit, max_active)
}
