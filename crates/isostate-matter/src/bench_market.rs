//! Stage 4: an iterative market like the game's, on the same programme the
//! simplex solves, to count the rounds it needs to come within 1 per cent of the
//! programme's prices and quantities (docs/designs/matter-core.md,
//! "Computation").
//!
//! The game's markets move each good's price by its excess demand, month by
//! month, and its works back the method with the best return at the prices they
//! see. Here a round is a month of that, on a menu's rows:
//!
//! 1. Each row's cost a unit of its main good at last round's prices: its inputs,
//!    hours and rents, less its other outputs at their prices only if `credit` (a
//!    by-product sold); without it the main good bears the whole cost.
//! 2. Quantities follow demand by merit order: each good's makers, cheapest first,
//!    run until the good's final demand and the other rows' inputs are met or the
//!    site's room is used up, the rest falling to the next (with `theta` > 0 the
//!    makers share the work by a logit of their costs instead). Up to 400 sweeps of
//!    the quantities, as a month's orders pass down the chain; a sweep whose
//!    quantities run away (a loop of rows that makes more of its own inputs) is
//!    counted as blown.
//! 3. A good short of its demand raises its price by a share `lambda` of its
//!    shortage. Otherwise its price moves a share `lambda` toward its marginal cost
//!    (with `theta`, the share-weighted mean cost). A good in surplus whose own
//!    works stand idle (a by-product more than covers its use) loses a share
//!    `lambda` of its price: free disposal, reached by excess supply.
//! 4. A full site's rent moves toward the Ricardian rent: the good's price less
//!    the row's cost without rent, against the next maker in the merit order.
//!
//! What it showed (docs/designs/matter-core.md, "Computation"): on rows of one
//! output iron settles within 1 per cent from the 26th round; with joint
//! products co-produced concentrates decay to nought and no demanded good
//! settles in 300 rounds, the weighted price error staying near 0.6 to 0.9.
//!
//! No price is set from the programme: the market starts with every good at an
//! hour a unit and every rent at nought.

use crate::lp::Problem;

/// What the market did.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub rounds: usize,
    /// rounds until the value-weighted price error of the demanded goods and the error in the whole
    /// hours were both under 1 per cent (None: never within the rounds allowed)
    pub to_1pct: Option<usize>,
    /// rounds until the largest price error of any demanded good was under 1 per cent
    pub to_1pct_max: Option<usize>,
    pub secs: f64,
    /// each round's (weighted price error, largest price error, hours error)
    pub trace: Vec<(f64, f64, f64)>,
    pub prices: Vec<f64>,
    /// rounds whose quantities ran away (the rows chosen at that round's prices formed a loop that makes
    /// less than it takes: the Hawkins–Simon condition broken by prices, not by the menu)
    pub blown: usize,
    /// each demanded good (a row of the problem's goods) and the round from which its price stayed
    /// within 1 per cent of the programme's to the last round (None: it did not)
    pub settled: Vec<(usize, Option<usize>)>,
}

/// Run the market on a programme for at most `max_rounds`. `main` is each column's main good (a row of
/// the problem's goods); `lp_prices` and `lp_hours` the programme's answer to measure against.
#[allow(clippy::too_many_arguments)]
pub fn run(p: &Problem, main: &[usize], lp_prices: &[f64], lp_hours: f64, lambda: f64, theta: f64, credit: bool, max_rounds: usize) -> Run {
    let t0 = std::time::Instant::now();
    let ng = p.demand.len();
    let ns = p.cap.len();
    let nc = p.cost.len();
    // each good's makers (columns whose main it is), each column's main coefficient
    let mut makers: Vec<Vec<usize>> = vec![Vec::new(); ng];
    let mut a_main = vec![0.0; nc];
    for j in 0..nc {
        let i = main[j];
        if i < ng {
            let a: f64 = p.cols[j].iter().filter(|x| x.0 == i).map(|x| x.1).sum();
            if a > 0.0 {
                makers[i].push(j);
                a_main[j] = a;
            }
        }
    }
    // the hours a unit of each site, a scale for its rent's steps: the least, over the columns that use
    // it, of the column's hours a unit of the site
    let mut site_scale = vec![f64::INFINITY; ns];
    for j in 0..nc {
        for &(k, s) in &p.site_cols[j] {
            if s > 0.0 {
                site_scale[k] = site_scale[k].min((p.cost[j] / s).max(1e-12));
            }
        }
    }
    let mut price = vec![1.0; ng];
    let mut rent = vec![0.0; ns];
    let mut x = vec![0.0; nc];
    let dem_value: Vec<f64> = (0..ng).map(|i| p.demand[i] * lp_prices[i].abs()).collect();
    let dem_total: f64 = dem_value.iter().sum::<f64>().max(1e-300);
    let mut out = Run::default();
    let mut chosen = vec![usize::MAX; ng];
    let mut unit = vec![f64::INFINITY; ng];
    let mut cost_of = vec![f64::INFINITY; nc];
    let mut order = makers.clone();
    let mut share = vec![0.0; nc];
    let mut last_out = vec![0usize; ng];
    for round in 1..=max_rounds {
        // 1. each row's cost a unit of its main good at last round's prices, and each good's cheapest
        for i in 0..ng {
            chosen[i] = usize::MAX;
            unit[i] = f64::INFINITY;
            for &j in &makers[i] {
                let mut c = p.cost[j];
                for &(g, a) in &p.cols[j] {
                    // inputs are paid; other outputs are credited only with `credit` (without it a row's
                    // whole cost falls on its main good and its by-products go free, as in the game,
                    // whose methods have one output each)
                    if g != i && (a < 0.0 || credit) {
                        c -= a * price[g];
                    }
                }
                for &(k, s) in &p.site_cols[j] {
                    c += s * rent[k];
                }
                let u = (c / a_main[j]).max(0.0);
                cost_of[j] = u;
                if u < unit[i] {
                    unit[i] = u;
                    chosen[i] = j;
                }
            }
        }
        // 2. quantities: each good's rows in order of their cost run to meet its demand and the other
        // rows' inputs, by-products first; a row runs no further than its sites have room for (a
        // deposit's year), and the next row takes the rest: a merit order
        for i in 0..ng {
            order[i].sort_by(|&a, &b| cost_of[a].total_cmp(&cost_of[b]).then(a.cmp(&b)));
        }
        x.iter_mut().for_each(|v| *v = 0.0);
        let mut need = vec![0.0; ng];
        let mut supply = vec![0.0; ng];
        let mut blown = false;
        for _sweep in 0..400 {
            for i in 0..ng {
                need[i] = p.demand[i];
                supply[i] = 0.0;
            }
            for j in 0..nc {
                if x[j] > 0.0 {
                    for &(g, a) in &p.cols[j] {
                        if a < 0.0 {
                            need[g] -= a * x[j];
                        } else if g != main[j] {
                            supply[g] += a * x[j];
                        }
                    }
                }
            }
            let mut room = p.cap.clone();
            let mut moved = 0.0f64;
            let mut size = 0.0f64;
            for i in 0..ng {
                let mut want = (need[i] - supply[i]).max(0.0);
                // with a logit's width, the rows share the good by their cost first (as the game's
                // households and works share a need among its goods); the rest in merit order
                if theta > 0.0 && order[i].len() > 1 {
                    let least = order[i].iter().map(|&j| cost_of[j]).fold(f64::INFINITY, f64::min);
                    if least.is_finite() {
                        let w: Vec<f64> = order[i].iter().map(|&j| if cost_of[j].is_finite() { (-(cost_of[j] / least.max(1e-300) - 1.0) / theta).exp() } else { 0.0 }).collect();
                        let tot: f64 = w.iter().sum();
                        let whole = want;
                        for (n, &j) in order[i].iter().enumerate() {
                            let mut most = whole * w[n] / tot / a_main[j];
                            for &(k, s) in &p.site_cols[j] {
                                if s > 0.0 {
                                    most = most.min((room[k] / s).max(0.0));
                                }
                            }
                            for &(k, s) in &p.site_cols[j] {
                                room[k] -= s * most;
                            }
                            share[j] = most;
                            want -= most * a_main[j];
                        }
                    }
                } else {
                    for &j in &order[i] {
                        share[j] = 0.0;
                    }
                }
                for &j in &order[i] {
                    let mut most = want / a_main[j];
                    for &(k, s) in &p.site_cols[j] {
                        if s > 0.0 {
                            most = most.min((room[k] / s).max(0.0));
                        }
                    }
                    if !cost_of[j].is_finite() {
                        most = 0.0;
                    }
                    for &(k, s) in &p.site_cols[j] {
                        room[k] -= s * most;
                    }
                    let level = most + share[j];
                    moved = moved.max((level - x[j]).abs());
                    size = size.max(level);
                    x[j] = level;
                    want -= most * a_main[j];
                }
            }
            if !(size < 1e30) {
                blown = true;
                break;
            }
            if moved <= 1e-12 * size.max(1e-300) {
                break;
            }
        }
        if blown {
            out.blown += 1;
        }
        // what each good has, all told, against what it needs
        let mut have = supply.clone();
        for j in 0..nc {
            if main[j] < ng {
                have[main[j]] += a_main[j] * x[j];
            }
        }
        // 3. prices: a good whose works run goes toward the cost of the dearest row running (the margin);
        // one in surplus with its works idle loses value
        for i in 0..ng {
            let marginal = if theta > 0.0 {
                // the mean cost of what is made, by the rows' shares
                let (mut num, mut den) = (0.0, 0.0);
                for &j in &order[i] {
                    if x[j] > 0.0 && cost_of[j].is_finite() {
                        num += x[j] * a_main[j] * cost_of[j];
                        den += x[j] * a_main[j];
                    }
                }
                if den > 0.0 { num / den } else { f64::NEG_INFINITY }
            } else {
                order[i].iter().filter(|&&j| x[j] > 0.0).map(|&j| cost_of[j]).fold(f64::NEG_INFINITY, f64::max)
            };
            let surplus = have[i] - need[i];
            if -surplus > 1e-9 * need[i].max(1e-300) {
                // short (the rows that make it are held by their sites): the price rises with the
                // shortage, as the game's prices rise with excess demand
                price[i] *= 1.0 + lambda * (-surplus / need[i]).min(1.0);
            } else if marginal.is_finite() {
                price[i] += lambda * (marginal - price[i]);
            } else if surplus > 1e-9 * need[i].max(have[i]).max(1e-300) || order[i].is_empty() {
                price[i] *= 1.0 - lambda;
            } else if unit[i].is_finite() {
                price[i] += lambda * (unit[i] - price[i]);
            }
        }
        // rents: a full site's rent goes toward what its row saves against the good's marginal row (the
        // Ricardian rent, per unit of the site); a site with room loses its rent
        let mut used = vec![0.0; ns];
        for j in 0..nc {
            if x[j] > 0.0 {
                for &(k, s) in &p.site_cols[j] {
                    used[k] += s * x[j];
                }
            }
        }
        let mut target = vec![0.0f64; ns];
        for i in 0..ng {
            let marginal = order[i].iter().filter(|&&j| x[j] > 0.0).map(|&j| cost_of[j]).fold(f64::NEG_INFINITY, f64::max);
            // the cost of the next row not running, if the margin is met by a row that is full
            let next = order[i].iter().find(|&&j| x[j] <= 0.0).map(|&j| cost_of[j]).unwrap_or(f64::INFINITY);
            for &j in &order[i] {
                if x[j] <= 0.0 {
                    continue;
                }
                for &(k, s) in &p.site_cols[j] {
                    if s > 0.0 && used[k] >= p.cap[k] * (1.0 - 1e-9) {
                        let edge = price[i].max(if next.is_finite() { next.max(marginal) } else { marginal });
                        let gap = (edge - cost_of[j]) * a_main[j] / s;
                        target[k] = target[k].max(rent[k] + gap.max(0.0));
                    }
                }
            }
        }
        for k in 0..ns {
            let _ = site_scale[k];
            rent[k] += lambda * (target[k] - rent[k]);
        }
        // how far from the programme
        let hours: f64 = (0..nc).map(|j| p.cost[j] * x[j]).sum();
        let mut werr = 0.0;
        let mut maxerr = 0.0f64;
        for i in 0..ng {
            if p.demand[i] > 0.0 && lp_prices[i] > 0.0 {
                let e = (price[i] - lp_prices[i]).abs() / lp_prices[i];
                werr += dem_value[i] / dem_total * e;
                maxerr = maxerr.max(e);
            }
        }
        for i in 0..ng {
            if p.demand[i] > 0.0 && lp_prices[i] > 0.0 && (price[i] - lp_prices[i]).abs() >= 0.01 * lp_prices[i] {
                last_out[i] = round;
            }
        }
        let herr = (hours - lp_hours).abs() / lp_hours.abs().max(1e-300);
        out.trace.push((werr, maxerr, herr));
        out.rounds = round;
        if out.to_1pct.is_none() && werr < 0.01 && herr < 0.01 {
            out.to_1pct = Some(round);
        }
        if out.to_1pct_max.is_none() && maxerr < 0.01 && herr < 0.01 {
            out.to_1pct_max = Some(round);
        }
        if out.to_1pct_max.is_some() && round >= out.to_1pct_max.unwrap() + 10 {
            break;
        }
    }
    out.secs = t0.elapsed().as_secs_f64();
    for i in 0..ng {
        if p.demand[i] > 0.0 && lp_prices[i] > 0.0 {
            out.settled.push((i, (last_out[i] < out.rounds).then_some(last_out[i] + 1)));
        }
    }
    out.prices = price;
    out
}
