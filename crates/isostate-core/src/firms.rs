//! Firms: where they set up, when they grow, when they fail, and why.
//!
//! Entry is local and short-sighted. Each town's savers look at a handful of
//! candidate sites for every method the town knows, price the output and inputs
//! *at that site* (delivered-price fields), add the rent needed to outbid the
//! current land use, and back the best returns. Every new firm keeps the numbers
//! that justified it, so the map can say why a works stands where it does.

use isostate_globe::m;
use std::collections::{BTreeMap, BTreeSet};

use crate::content::Content;
use crate::econ::firm_coefficients;
use crate::mat::Mat;
use crate::names::{self, firm_name};
use crate::ndimage::{self, Mode};
use crate::params::Params;
use crate::rng::{Rng, choice_without_replacement};
use crate::state::{Reason, State};
use crate::util::{argmax, argsort, pairwise_sum, round_dp};
use crate::works;

pub fn learning(C: &Content, P: &Params, Q: &[f64]) -> Vec<f64> {
    #[cfg(feature = "caps-count")]
    for m in (0..C.M).filter(|&m| Q[m] > 0.0) {
        let a = C.m_A0[m] * m::powf(1.0 + Q[m] / C.m_Q0[m], C.m_b[m]);
        crate::caps!(LearnTop, m, 1.0, a, a.min(P.learn_cap));
    }
    (0..C.M).map(|m| P.learn_cap.min(C.m_A0[m] * m::powf(1.0 + Q[m] / C.m_Q0[m], C.m_b[m]))).collect()
}

/// The number of works of each method within a 5x5 window of every cell, as
/// `ndimage::uniform_filter` of each method's count of works by cell (mode
/// constant) times 25, to the bit, kept only on the rows of the grid where it
/// can be other than nought: `same[(m, c)]` reads it.
///
/// It was a matrix of every method by every cell until December 2026: at 1,200
/// methods on a grid of the new land's size that is a gigabyte and more, made
/// anew every year (twice, with the matrix it replaced still held), where the
/// works of a method stand on a few rows of it. The filter runs down each
/// column and then along each row; down a column it sums whole counts, which is
/// exact, so a row whose window holds no works of the method is nought to the
/// bit, and a row that does is filtered along its whole length as the filter
/// does it, so that the rounding of its running sum is the filter's.
#[derive(Clone, Debug, Default)]
pub struct SameCounts {
    /// The grid's width.
    pub w: usize,
    /// By method, the rows that are not nought: (row, its W values), by row.
    pub rows: Vec<Vec<(u32, Vec<f64>)>>,
}

impl SameCounts {
    /// The count for method `m` at cell `c`.
    pub fn get(&self, m: usize, c: usize) -> f64 {
        let (y, x) = ((c / self.w) as u32, c % self.w);
        match self.rows.get(m) {
            Some(rows) => match rows.binary_search_by_key(&y, |r| r.0) {
                Ok(i) => rows[i].1[x],
                Err(_) => 0.0,
            },
            None => 0.0,
        }
    }

    /// The values it keeps, for a measure of its size.
    pub fn kept(&self) -> usize {
        self.rows.iter().map(|r| r.len() * self.w).sum()
    }
}

impl std::ops::Index<(usize, usize)> for SameCounts {
    type Output = f64;
    fn index(&self, (m, c): (usize, usize)) -> &f64 {
        static NOUGHT: f64 = 0.0;
        let (y, x) = ((c / self.w) as u32, c % self.w);
        match self.rows.get(m).map(|rows| rows.binary_search_by_key(&y, |r| r.0)) {
            Some(Ok(i)) => &self.rows[m][i].1[x],
            _ => &NOUGHT,
        }
    }
}

/// Number of firms of each method within a 5x5 window of every cell.
pub fn same_method_counts(st: &State, C: &Content) -> SameCounts {
    let (H, W) = (st.world.H, st.world.W);
    // each method's works by cell, in cell order, with the shops each stands for
    // (works, L: one for a named works; whole numbers, so the sums stay exact)
    let mut by_method: Vec<Vec<(usize, f64)>> = vec![Vec::new(); C.M];
    for f in 0..st.F_count {
        if st.f_alive[f] {
            by_method[st.method(f)].push((st.f_cell[f], st.shops(f)));
        }
    }
    let mut rows = vec![Vec::new(); C.M];
    let (mut col, mut line, mut out) = (vec![0.0; W], vec![0.0; W], vec![0.0; W]);
    for (m, cells) in by_method.iter_mut().enumerate() {
        if cells.is_empty() {
            continue; // no firms of this method: the filtered counts are all zero
        }
        cells.sort_unstable_by_key(|&(c, _)| c);
        // the rows whose window down the column holds a works (two either side)
        let mut ys: Vec<usize> = Vec::new();
        for &(c, _) in cells.iter() {
            let y = c / W;
            for yy in y.saturating_sub(2)..(y + 3).min(H) {
                if ys.last().is_none_or(|&l| l < yy) {
                    ys.push(yy);
                }
            }
        }
        for &y in &ys {
            // the filter down each column: the whole count of works in rows y - 2 to y + 2,
            // over the filter's size (a running sum of whole numbers is exact)
            col.iter_mut().for_each(|v| *v = 0.0);
            let lo = cells.partition_point(|&(c, _)| c / W + 2 < y);
            for &(c, n) in cells[lo..].iter().take_while(|&&(c, _)| c / W <= y + 2) {
                col[c % W] += n;
            }
            for (l, &n) in line.iter_mut().zip(&col) {
                *l = n / 5.0;
            }
            // and along the row, as the filter runs it
            ndimage::uniform_filter_line(&line, 5, Mode::Constant, &mut out);
            rows[m].push((y as u32, out.iter().map(|v| v * 25.0).collect::<Vec<f64>>()));
        }
    }
    SameCounts { w: W, rows }
}

pub fn update_productivity(st: &mut State, C: &Content, P: &Params) {
    let mut A = learning(C, P, &st.method_Q);
    // machines (docs/rules/machines.md): a new method inherits part of its predecessor's skill
    crate::machines::inherit_skill(st, C, P, &mut A);
    let counts = same_method_counts(st, C);
    for f in 0..st.F_count {
        if st.f_alive[f] {
            let (m, c, t) = (st.method(f), st.f_cell[f], st.f_town[f]);
            let k = st.know[(t, m)];
            let agglo = 1.0 + P.agglo_same * m::ln_1p((counts[(m, c)] - 1.0).max(0.0));
            st.f_prod[f] = A[m] * (0.5 + 0.5 * k) * agglo;
            // city (docs/rules/ground.md): after 1900, more productive in a larger town
            if let Some(s) = crate::city::scale(st, t) {
                st.f_prod[f] *= s;
            }
        }
    }
    st.method_A = A;
    st.same_counts = counts;
}

/// ROI and the accounting behind it for one method on candidate cells.
#[derive(Clone, Debug, Default)]
pub struct SiteEval {
    pub roi: Vec<f64>,
    pub margin: Vec<f64>,
    pub pout: Vec<f64>,
    pub pin: Mat,
    pub a: Mat,
    pub h: Vec<f64>,
    pub hunit: Vec<f64>,
    pub l: Vec<f64>,
    pub rent_bid: Vec<f64>,
    pub cap_cost: f64,
    pub agglo: Vec<f64>,
    pub in_cost: Vec<f64>,
    pub heat_cost: Vec<f64>,
    pub labor_cost: Vec<f64>,
    /// tasks (docs/rules/tasks.md): the plant of the machines a unit of
    /// capacity takes at the town's target, at the town's prices (in `cap_cost`).
    pub machines: f64,
    /// The line (docs/rules/prices.md, "A plan reads the price it leaves"):
    /// on each site, what a unit of its good would cost at the town's market
    /// (NaN for a good the line does not price), the price its works would
    /// leave there, and the share of its capacity it would sell.
    pub cost: Vec<f64>,
    pub price: Vec<f64>,
    pub used: Vec<f64>,
}

/// What a plan of method m in town i, of capacity K, earns on a site, as the
/// month's line reads it (docs/rules/prices.md, "A plan reads the price it
/// leaves"). `run` is a run's inputs, heat and hands at the site, `cart` the
/// carting of a unit of each output to market (`carts`), `rent` the site's
/// rent a month and `cap_cost` its plant; `price` the town's prices.
/// Returns its return a year, a run's margin, a run's revenue, and a unit's
/// cost at the market, the price it leaves and the share it sells (the last
/// three as `SiteEval` keeps them). Where the line prices its good, the plan
/// adds its works to the town's line and reads what it would sell there and
/// at what price; a good the line does not price (the land's, until its
/// season) it sells whole at the town's price.
#[allow(clippy::too_many_arguments)]
pub fn site_return(st: &State, C: &Content, P: &Params, i: usize, m: usize, K: f64, run: f64, cart: &dyn Fn(usize) -> f64, rent: f64, cap_cost: f64, price: &dyn Fn(usize) -> f64) -> (f64, f64, f64, f64, f64, f64) {
    let outs = &C.method_outputs[m];
    let spread = P.merchant_spread;
    // (its plant reckoned at no less than history's capital to output: `plant_worth`)
    let cap_cost = plant_worth(cap_cost, K * run);
    if let [(g, yld)] = outs[..] {
        if yld > 0.0 && K > 0.0 {
            let cost = (run / yld + cart(g)) / (1.0 - spread);
            // (its plant works as far as the town gets the land's goods its run takes: `line::land_share_of`)
            let share = crate::line::land_share_of(st, C, i, m);
            if !(share > 1e-6) {
                let pout = yld * (price(g) * (1.0 - spread) - cart(g));
                return (site_roi(K, 0.0, pout - run, rent, cap_cost), pout - run, pout, cost, f64::NAN, 0.0);
            }
            if let Some(left) = crate::turn_times::time(crate::turn_times::Step::EntryLeft, || st.line.left(i, g, cost, K * yld * share)) {
                let used = (left.sold / (K * yld)).clamp(0.0, 1.0);
                let pout = yld * (left.price * (1.0 - spread) - cart(g));
                let margin = pout - run;
                return (site_roi(K, used, margin, rent, cap_cost), margin, pout, cost, left.price, used);
            }
        }
    }
    // (joint, docs/rules/joint.md: at the merchants' take of each, as the town's land has it)
    let rev = crate::joint::revenue(st, outs, i, |g| price(g) - cart(g));
    let pout = rev - works::entry_spread(P, crate::joint::revenue(st, outs, i, price));
    let margin = pout - run;
    (site_roi(K, 1.0, margin, rent, cap_cost), margin, pout, f64::NAN, f64::NAN, 1.0)
}

/// Return ROI and the accounting behind it for method m on candidate cells.
///
/// The line (docs/rules/prices.md): what a works buys is read at the month's
/// prices delivered to each site, and its hands at the month's wage, as the
/// month's line costs a works' run; what it sells at the price it would leave
/// (`site_return`). Its plant at `pbar`.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_sites(st: &State, C: &Content, P: &Params, i: usize, m: usize, cells: &[usize], K: f64, pbar: &Mat, wbar: &[f64]) -> SiteEval {
    weigh_sites(st, C, P, i, m, cells, K, pbar, wbar, None).expect("with no rate to beat every site is weighed")
}

/// `evaluate_sites` for a plan that is taken only where its best site
/// returns more than `need`: None where no site does, else the weighing with
/// its best site's sums as `evaluate_sites` has them, to the bit, and every
/// other site's return at less than nothing (`best_site`: the line is read
/// for as few sites as settle which is best, where the sites' weighing reads
/// it for each).
#[allow(clippy::too_many_arguments)]
pub fn evaluate_sites_over(st: &State, C: &Content, P: &Params, i: usize, m: usize, cells: &[usize], K: f64, pbar: &Mat, wbar: &[f64], need: f64) -> Option<SiteEval> {
    let ev = weigh_sites(st, C, P, i, m, cells, K, pbar, wbar, Some(need));
    if crate::entry::checking() {
        // the check: the full weighing takes the same site at the same return, or none
        let full = evaluate_sites(st, C, P, i, m, cells, K, pbar, wbar);
        let j = argmax(&full.roi);
        match &ev {
            None => assert!(!(full.roi[j] > need), "the sites' bound passed over {} in town {i}, which returns {} against a rate of {need}", C.method_name[m], full.roi[j]),
            Some(ev) => {
                let k = argmax(&ev.roi);
                assert!(k == j && ev.roi[k].to_bits() == full.roi[j].to_bits(), "the best site of {} in town {i} is site {k} at {} by the bound, site {j} at {} by the full weighing", C.method_name[m], ev.roi[k], full.roi[j]);
            }
        }
    }
    ev
}

/// What `site_return` gives of one site: its return a year, a run's margin
/// and revenue, a unit's cost at the market, the price left and the share sold.
pub(crate) type Six = (f64, f64, f64, f64, f64, f64);

/// The site of `n` that returns most to a plan of method m in town i of
/// capacity K, and what `site_return` gives of it, where that is more than
/// `need` a year: the first of the greatest, as `argmax` of every site's
/// return has it. `site` gives a site's cell, what a run costs there and its
/// rent; `weigh` is `site_return` of it; `cap_cost` is the plant's bill.
///
/// The line is read for as few sites as settle it. With a plan on it the
/// line's price is the middle of three: the plan's own cost a unit, the price
/// with its load on the line at no cost, and the price without it
/// (`line::Line::left`: the plan is one more way in its place by its cost).
/// So of two sites the one whose unit costs more at the market sells no
/// more, and leaves a price no higher than the greater of the other's and its
/// own cost. The sites are read cheapest first, and one that could not beat
/// the best so far (nor `need`), at the share the last one read sells and the
/// most its price could stand over its own cost, is passed over without
/// reading the line (by more than rounding could explain).
///
/// Every site is weighed where the reasoning does not hold: a method of
/// several goods, a good the line does not price, a `need` under nought.
#[allow(clippy::too_many_arguments)]
pub(crate) fn best_site(st: &State, C: &Content, P: &Params, i: usize, m: usize, K: f64, n: usize, site: &dyn Fn(usize) -> (usize, f64, f64), cap_cost: f64, need: f64, weigh: &mut dyn FnMut(usize) -> Six) -> Option<(usize, Six)> {
    // every site weighed (but one already read), the first of the greatest taken
    let plain = |weigh: &mut dyn FnMut(usize) -> Six, known: Option<(usize, Six)>| -> Option<(usize, Six)> {
        let mut best: Option<(usize, Six)> = None;
        for j in 0..n {
            let r = match known {
                Some((k, r)) if k == j => r,
                _ => weigh(j),
            };
            if best.as_ref().is_none_or(|b| r.0 > b.1.0) {
                best = Some((j, r));
            }
        }
        best.filter(|b| b.1.0 > need)
    };
    let spread = P.merchant_spread;
    let (g, yld) = match C.method_outputs[m][..] {
        [(g, yld)] if yld > 0.0 && K > 0.0 && n > 1 && need >= 0.0 && spread < 1.0 && cap_cost >= 0.0 && crate::line::land_share_of(st, C, i, m) > 1e-6 => (g, yld),
        _ => return plain(weigh, None),
    };
    // each site's unit cost at the market, as `site_return` reckons it, cheapest first
    let freight = crate::carriage::freight_at(st, P, i);
    let mut order: Vec<(f64, usize)> = Vec::with_capacity(n);
    for j in 0..n {
        let (c, run, rent) = site(j);
        let cost = (run / yld + freight * C.weight[g] * st.dcatch[c]) / (1.0 - spread);
        if !(cost > 0.0 && cost.is_finite() && run > 0.0 && rent >= 0.0 && rent.is_finite()) {
            return plain(weigh, None);
        }
        order.push((cost, j));
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut best: Option<(usize, Six)> = None;
    // the dearest site read so far: the price it leaves and the share it sells
    let mut last: Option<(f64, f64)> = None;
    for &(cost, j) in &order {
        if let Some((price, used)) = last {
            let (_, run, rent) = site(j);
            let margin = (yld * (1.0 - spread) * (price.max(cost) - cost)).max(0.0);
            let cap = plant_worth(cap_cost, K * run);
            let most = site_roi(K, used, margin, rent, cap);
            let slack = 1e-9 * (most.abs() + 12.0 * (K * yld * price.abs() + rent) / cap.max(1e-9)) + 1e-12;
            let to_beat = best.as_ref().map_or(need, |b| b.1.0.max(need));
            if most + slack < to_beat {
                continue;
            }
        }
        let r = weigh(j);
        if !(r.4.is_finite() && r.5.is_finite() && r.0.is_finite() && r.3.to_bits() == cost.to_bits()) {
            // the line does not price its good here, or the site is not costed as above
            return plain(weigh, Some((j, r)));
        }
        last = Some((r.4, r.5));
        if best.as_ref().is_none_or(|b| r.0 > b.1.0 || (r.0 == b.1.0 && j < b.0)) {
            best = Some((j, r));
        }
    }
    best.filter(|b| b.1.0 > need)
}

/// The sites' weighing (`evaluate_sites`), and with a rate to beat, the best
/// site alone, or None where no site beats it (`best_site`).
#[allow(clippy::too_many_arguments)]
fn weigh_sites(st: &State, C: &Content, P: &Params, i: usize, m: usize, cells: &[usize], K: f64, pbar: &Mat, wbar: &[f64], need: Option<f64>) -> Option<SiteEval> {
    let _timer = crate::turn_times::timer(crate::turn_times::Step::EntrySites);
    let G = C.G;
    let A = st.method_A[m];
    let k = st.know[(i, m)];
    let n = cells.len();
    let agglo: Vec<f64> = cells.iter().map(|&c| 1.0 + P.agglo_same * m::ln_1p(st.same_counts[(m, c)])).collect();
    let mut prod: Vec<f64> = agglo.iter().map(|&g| A * (0.5 + 0.5 * k) * g).collect();
    // city (docs/rules/ground.md): after 1900, more productive in a larger town
    if let Some(s) = crate::city::scale(st, i) {
        prod.iter_mut().for_each(|p| *p *= s);
    }
    let (mut a, h, mut l) = firm_coefficients(C, &vec![m; n], &vec![K; n], &prod);
    works::walk_to_work(st, P, cells, &mut l); // works: hands walk out from the town
    // tasks (docs/rules/tasks.md): a works built here has the town's machines:
    // fewer hands a unit and their minders, their run goods among its inputs,
    // and their plant in what its capacity costs (at the sites' mean hands)
    let mut machines = 0.0;
    if let Some(adj) = crate::tasks::at_target(st, C, P, i, m) {
        let mean = l.iter().sum::<f64>() / n.max(1) as f64;
        machines = crate::tasks::plant_cost(&adj, mean, &|g| pbar[(i, g)]);
        for j in 0..n {
            let base = l[j];
            l[j] = base * adj.factor;
            for &(g, v) in &adj.run {
                a[(j, g)] += base * v;
            }
        }
    }
    // the year's prices and wage, as the year's line has the standing works' costs: a
    // founder reads a year, not a month (docs/rules/prices.md, "A plan reads the year")
    let flow = pbar.row(i);
    let wage = wbar.get(i).copied().filter(|w| w.is_finite() && *w > 0.0).unwrap_or(st.wage[i]);
    let mut pin = Mat::zeros(n, G);
    for (j, &c) in cells.iter().enumerate() {
        for g in 0..G {
            pin[(j, g)] = (flow[g] + st.delta[(g, c)]).max(0.25 * flow[g]);
        }
    }
    let fuels = &C.fuel_goods;
    let heat_f: Vec<f64> = fuels.iter().map(|&g| C.heat[g]).collect();
    let mut share = vec![0.0; fuels.len()];
    let had = crate::line::fuels_had(st, C, i);
    let hunit: Vec<f64> = (0..n)
        .map(|j| {
            let fp: Vec<f64> = fuels.iter().map(|&g| if crate::prices::has_price(st, i, g) { pin[(j, g)] } else { f64::INFINITY }).collect();
            crate::econ::heat_mix_had(&fp, &heat_f, P.heat_theta, &had, &mut share)
        })
        .collect();
    let in_cost: Vec<f64> = (0..n).map(|j| C.sum_goods(|g| a[(j, g)] * pin[(j, g)])).collect();
    let heat_cost: Vec<f64> = (0..n).map(|j| h[j] * hunit[j]).collect();
    let labor_cost: Vec<f64> = (0..n).map(|j| l[j] * wage).collect();
    let foot = works::land_take(C, P, m, K);
    let rent_bid: Vec<f64> = cells.iter().map(|&c| 0.01f64.max(1.25 * st.land_rent_only[c] * foot)).collect();
    #[cfg(feature = "caps-count")]
    for &c in cells {
        crate::caps!(SiteRent, m, 1.0, 1.25 * st.land_rent_only[c] * foot, 0.01f64.max(1.25 * st.land_rent_only[c] * foot));
    }
    let mut cap_cost = K * C.sum_goods(|g| C.m_cap[(m, g)] * pbar[(i, g)]);
    if machines > 0.0 {
        cap_cost += K * machines;
    }
    let mut weigh = |j: usize| -> Six {
        let c = cells[j];
        let cart = |g: usize| crate::carriage::freight_at(st, P, i) * C.weight[g] * st.dcatch[c];
        let run = in_cost[j] + heat_cost[j] + labor_cost[j];
        site_return(st, C, P, i, m, K, run, &cart, rent_bid[j], cap_cost, &|g| flow[g])
    };
    let mut ev = SiteEval { roi: vec![0.0; n], margin: vec![0.0; n], pout: vec![0.0; n], cost: vec![0.0; n], price: vec![0.0; n], used: vec![0.0; n], ..SiteEval::default() };
    match need {
        None => {
            for j in 0..n {
                (ev.roi[j], ev.margin[j], ev.pout[j], ev.cost[j], ev.price[j], ev.used[j]) = weigh(j);
            }
        }
        Some(need) => {
            // the best site alone, where it returns more than the rate: the rest at less than nothing
            let site = |j: usize| (cells[j], in_cost[j] + heat_cost[j] + labor_cost[j], rent_bid[j]);
            let (j, six) = best_site(st, C, P, i, m, K, n, &site, cap_cost, need, &mut weigh)?;
            ev.roi = vec![f64::NEG_INFINITY; n];
            for v in [&mut ev.margin, &mut ev.pout, &mut ev.cost, &mut ev.price, &mut ev.used] {
                v.iter_mut().for_each(|x| *x = f64::NAN);
            }
            (ev.roi[j], ev.margin[j], ev.pout[j], ev.cost[j], ev.price[j], ev.used[j]) = six;
        }
    }
    Some(SiteEval { pin, a, h, hunit, l, rent_bid, cap_cost, agglo, in_cost, heat_cost, labor_cost, machines, ..ev })
}

/// The years of its run's cost a works' plant is reckoned at where its bill
/// of goods is worth less (`plant_worth`): one. Picked by hand, under
/// history's: Britain's capital stood at 2.0 to 2.3 years of its income
/// between 1760 and 1860 (Allen 2005, opened 21 December 2026), houses and
/// farms' stock with the works'.
pub const PLANT_YEARS: f64 = 1.0;

/// The years running in which the year's line had no need of a works at any
/// price that pays its keep, after which it closes (`review_month`): three,
/// picked by hand, the count the rule before it used for its years of loss.
pub const IDLE_YEARS: i64 = 3;

/// What a plant is reckoned at by whoever weighs building it, growing it or
/// keeping it: its bill of goods, and no less than `PLANT_YEARS` of what its
/// run costs at full run (`run` a month's). The content's bills are
/// fragments (docs/designs/matter-plant-bills.md: no building hours, most
/// methods a formula), a hundredth to a third of a year's output where
/// history's works stood at about a year of theirs; until matter writes the
/// whole bill a founder reckons on history's.
pub fn plant_worth(bill: f64, run: f64) -> f64 {
    #[cfg(feature = "caps-count")]
    if run.is_finite() && run > 0.0 {
        crate::caps!(PlantWorth, 0, 1.0, bill, bill.max(PLANT_YEARS * 12.0 * run));
    }
    if run.is_finite() && run > 0.0 { bill.max(PLANT_YEARS * 12.0 * run) } else { bill }
}

/// The yearly return entry expects from a site: twelve months of output at
/// the share `used` of capacity it would sell (`site_return`) times the unit
/// margin, less the rent bid, over the capacity's cost.
pub fn site_roi(K: f64, used: f64, margin: f64, rent_bid: f64, cap_cost: f64) -> f64 {
    12.0 * (K * used * margin - rent_bid) / cap_cost.max(1e-9)
}

/// A cell a new works may stand on: not nine tenths built over, and neither
/// sea (use 0) nor derelict.
pub fn can_stand(st: &State, c: usize) -> bool {
    st.cell_K_share[c] < 0.9 && st.land_use[c] != 0 && st.land_use[c] != st.uses.derelict
}

thread_local! {
    /// `exp(-dcatch / 10)` by cell, kept with the distance it was taken at (`util::Kept`).
    static NEARNESS: std::cell::RefCell<crate::util::Kept> = std::cell::RefCell::new(crate::util::Kept::default());
}

pub fn candidate_cells(st: &State, C: &Content, P: &Params, i: usize, m: usize, rng: &mut Rng) -> Vec<usize> {
    let cells = standable_cells(st, i);
    if cells.is_empty() {
        return cells;
    }
    let p = site_shares(&site_weights(st, &cells, Some(m)));
    let n = P.candidates.min(cells.len());
    let mut chosen: BTreeSet<usize> = choice_without_replacement(rng, n, &p).into_iter().map(|j| cells[j]).collect();
    // resource-oriented candidates: where the bulkiest input is cheapest
    if let Some(g) = bulkiest_input(C, m) {
        chosen.extend(cheapest_cells(st, g, &cells));
    }
    chosen.into_iter().collect()
}

/// The cells of town i a new works may stand on (`can_stand`), the population
/// `candidate_cells` draws from.
pub fn standable_cells(st: &State, i: usize) -> Vec<usize> {
    st.town_cells[i].iter().copied().filter(|&c| can_stand(st, c)).collect()
}

/// The weight `candidate_cells` gives each of `cells` for a works of method m:
/// near the town, on the water, and among works, most of all works of its own
/// method. With m None, the weights of a method no works of which stands near
/// any of the cells (`same_counts` nothing on all of them), which are the same
/// to the bit for every such method.
pub fn site_weights(st: &State, cells: &[usize], m: Option<usize>) -> Vec<f64> {
    // the nearness of each cell, kept by cell: it moves only when the ways do
    // (asked for 170 million times in a run to 2050, by every trade of every town)
    NEARNESS.with_borrow_mut(|kept| {
        cells
            .iter()
            .map(|&c| {
                let water = if st.water[c] { 1.0 } else { 0.0 };
                let d = st.dcatch[c];
                let same = m.map_or(0.0, |m| st.same_counts[(m, c)]);
                kept.get(c, d, 0.0, || m::exp(-d / 10.0)) * (1.0 + 1.5 * water) * (1.0 + 2.0 * same + 0.5 * st.any_counts[c]) + 1e-12
            })
            .collect()
    })
}

/// Weights as shares of their sum.
pub fn site_shares(w: &[f64]) -> Vec<f64> {
    let total = pairwise_sum(w);
    w.iter().map(|&x| x / total).collect()
}

/// The input of method m that weighs most for a unit of output, if it has any.
pub fn bulkiest_input(C: &Content, m: usize) -> Option<usize> {
    let a: Vec<f64> = (0..C.G).map(|g| C.m_in[(m, g)] * C.weight[g]).collect();
    (a.iter().cloned().fold(f64::NEG_INFINITY, f64::max) > 0.0).then(|| argmax(&a))
}

/// The eight of `cells` where good g is cheapest to bring (`delta`).
pub fn cheapest_cells(st: &State, g: usize, cells: &[usize]) -> Vec<usize> {
    let d: Vec<f64> = cells.iter().map(|&c| st.delta[(g, c)]).collect();
    argsort(&d).iter().take(8).map(|&j| cells[j]).collect()
}

/// The year the works' table filled, if it did. A place in it is never given back,
/// so from then on nobody can found a works: `create_firm` and the checks before it
/// refuse without a word, and the run says so instead (a fact, `works_table_full`;
/// a line in the sweep's summary and at the end of `isostate-core run`).
pub fn table_full(st: &State) -> Option<i64> {
    (st.F_count > 0 && st.F_count >= st.f_alive.len()).then(|| st.f_born[st.F_count - 1])
}

/// What a run says when its works' table of `places` filled in `year`.
pub fn table_full_message(year: i64, places: usize) -> String {
    format!(
        "the works' table was full in {year}: all {} of its places were taken, and no works could be founded after",
        crate::util::fmt_thousands(places as i64)
    )
}

/// Extend the columns indexed by permanent firm number together. A closed
/// firm's records remain available for the history of the town and its owners.
/// Optional tables open separately, some only after the warm-up.
pub(crate) fn size_register(st: &mut State, n: usize) {
    st.f_alive.resize(n, false);
    st.f_steps.resize(n, works::Steps::default());
    for v in [&mut st.f_cell, &mut st.f_town] {
        v.resize(n, 0);
    }
    for v in [&mut st.f_born, &mut st.f_died, &mut st.f_loss_years, &mut st.f_parent] {
        v.resize(n, 0);
    }
    for v in [
        &mut st.f_K, &mut st.f_shops, &mut st.f_joined, &mut st.f_order_K, &mut st.f_cash, &mut st.f_rent,
        &mut st.f_u, &mut st.f_fill, &mut st.f_prod, &mut st.f_profit_acc,
        &mut st.f_out_acc, &mut st.f_cost_m, &mut st.f_labor,
    ] {
        v.resize(n, 0.);
    }
    if !st.works_lease.is_empty() {
        st.works_lease.resize(n, 0.);
    }
    if !st.works_hands.is_empty() {
        st.works_hands.resize(n, 1.);
    }
    if !st.works_floor.is_empty() {
        st.works_floor.resize(n, false);
    }
    if !st.bm.f_month.is_empty() {
        st.bm.f_month.resize(n, 0);
        st.bm.f_held.resize(n, 0);
    }
}

/// Open firm slot `F_count` and order its capacity. Return None if the
/// table is full or the order is smaller than the method's first plant.
#[allow(clippy::too_many_arguments)]
pub fn create_firm(
    st: &mut State,
    C: &Content,
    P: &Params,
    rng: &mut Rng,
    i: usize,
    m: usize,
    cell: usize,
    K: f64,
    rent_bid_one: f64,
    reason: Reason,
    year: i64,
    funding: f64,
    name: Option<String>,
    parent: Option<usize>,
) -> Option<usize> {
    let fid = st.F_count;
    if fid >= st.f_alive.len() || K < works::minimum(C, P, m) {
        return None;
    }
    st.F_count += 1;
    // The sandbox and private investors check for room before
    // drawing funds. Make space before any of them sees a full register.
    if P.F_max == 0 && st.F_count == st.f_alive.len() {
        size_register(st, st.F_count * 2);
    }
    st.f_alive[fid] = true;
    st.f_steps[fid] = works::Steps::one(m);
    st.f_cell[fid] = cell;
    st.f_town[fid] = i;
    st.f_K[fid] = 0.0;
    st.f_shops[fid] = 1.0;
    st.f_joined[fid] = 0.0;
    let order = st.f_order.open(fid);
    for g in 0..C.G {
        order[g] = K * C.m_cap[(m, g)];
    }
    st.f_order_K[fid] = K;
    st.f_cash[fid] = funding;
    st.f_rent[fid] = rent_bid_one;
    st.f_born[fid] = year;
    st.f_died[fid] = -1;
    st.f_u[fid] = 0.5;
    st.f_fill[fid] = 1.0;
    st.f_prod[fid] = 1.0;
    st.f_profit_acc[fid] = 0.0;
    st.f_loss_years[fid] = 0;
    crate::by_month::founded(st, fid); // by month: the month it was founded in
    let nm = match name {
        Some(n) => n,
        None => firm_name(rng, &C.method_name[m], &st.town_name[i]),
    };
    st.f_name.push(nm);
    st.f_reason.push(reason);
    st.f_parent[fid] = parent.map_or(-1, |p| p as i64);
    if st.firm_at[cell] < 0 {
        st.firm_at[cell] = fid as i64;
    }
    // works (part J): a works of the blocks on a town's cell lets floor there, not a yard
    works::opened_on_floor(st, C, P, fid);
    *works::ground_mut(st, fid) += works::land_take(C, P, m, K);
    works::opened(st, C, P, fid, K); // works: the year's room and the lease
    crate::tasks::opened(st, C, fid); // tasks: built at its town's target
    Some(fid)
}

/// The numbers that justified a firm, kept for the map inspector.
#[allow(clippy::too_many_arguments)]
pub fn reason_record(st: &State, i: usize, m: usize, cell: usize, ev: &SiteEval, j: usize, K: f64, year: i64, kind: &str) -> Reason {
    let _ = m;
    let G = ev.a.cols;
    let inputs = (0..G)
        .filter(|&g| ev.a[(j, g)] > 0.0)
        .map(|g| (g, round_dp(ev.a[(j, g)], 4), round_dp(ev.pin[(j, g)], 4)))
        .collect();
    Reason {
        kind: kind.to_string(),
        year,
        town: i,
        cell,
        K: round_dp(K, 4),
        roi: round_dp(ev.roi[j], 4),
        margin: round_dp(ev.margin[j], 4),
        pout: round_dp(ev.pout[j], 4),
        inputs,
        heat: [round_dp(ev.h[j], 4), round_dp(ev.hunit[j], 4)],
        labor: [round_dp(ev.l[j], 4), round_dp(ev.labor_cost[j] / ev.l[j].max(1e-12), 4)],
        rent: round_dp(ev.rent_bid[j], 4),
        displaced: st.uses.names[st.land_use[cell] as usize].clone(),
        agglo: round_dp(ev.agglo[j], 3),
        dist: round_dp(st.dcatch[cell], 2),
        n_cand: ev.roi.len(),
    }
}

/// What a town's savers offer to its works: the owners' offer alone. The hands,
/// who live on their wages, put nothing into the works (docs/rules/owners.md),
/// until saving comes with the rate (docs/designs/incomes.md, piece 4).
pub fn town_pool(st: &State, P: &Params, i: usize) -> f64 {
    P.invest_frac_lord * st.lord_cash[i].max(0.0)
}

/// Money for an existing firm: from its town's savers (`draw_pool_parts`),
/// whose shares of the works move with what each of them paid
/// (docs/rules/owners.md).
pub fn back_firm(st: &mut State, C: &Content, P: &Params, fid: usize, amount: f64) -> f64 {
    let (got, paid) = draw_pool_parts(st, P, st.f_town[fid], amount);
    crate::owners::paid_in(st, C, P, fid, paid);
    got
}

/// The prices a site is judged at: last year's means, or today's before
/// there are any.
pub(crate) fn site_prices(st: &State) -> &Mat {
    if st.pbar.rows > 0 { &st.pbar } else { &st.price }
}

/// The wages a site is judged at: last year's means, or today's before there
/// are any.
pub(crate) fn site_wages(st: &State) -> &[f64] {
    if st.wbar.is_empty() { &st.wage } else { &st.wbar }
}

/// Why nothing can be built on a cell, if so; otherwise its town.
pub(crate) fn buildable(st: &State, cell: usize) -> Result<usize, String> {
    if cell >= st.N {
        return Err(format!("cell {cell} is off the map"));
    }
    if !st.world.land[cell] {
        return Err("the cell is sea".to_string());
    }
    let t = st.catch[cell];
    if t < 0 {
        return Err("the cell is out of every town's reach".to_string());
    }
    if st.land_use[cell] == st.uses.derelict {
        return Err("the cell is derelict ground".to_string());
    }
    if st.cell_K_share[cell] >= 0.9 {
        return Err("the cell is already built up".to_string());
    }
    Ok(t as usize)
}

/// Take funding from a town's pool (`town_pool`), as far as it goes.
pub fn draw_pool(st: &mut State, P: &Params, i: usize, amount: f64) -> f64 {
    draw_pool_parts(st, P, i, amount).0
}

/// `draw_pool`, saying also how much came from each purse: the households',
/// the landlords', the savers' fund's and the public's (owners, docs/rules/owners.md).
/// The households' part is nothing: the pool is the owners' (`town_pool`).
pub fn draw_pool_parts(st: &mut State, P: &Params, i: usize, amount: f64) -> (f64, [f64; 4]) {
    let tot = town_pool(st, P, i);
    if tot <= 0.0 {
        return (0.0, [0.0; 4]);
    }
    let amount = amount.min(tot);
    st.lord_cash[i] -= amount;
    (amount, [0.0, amount, 0.0, 0.0])
}

/// A town's case for a new works of one method: its best site's return, the
/// sites weighed (the best is `cells[j]`), the sums on the best (`ev` at
/// `at`: the sums on every site, or on the best alone), and the works' size.
pub(crate) struct Proposal {
    pub(crate) roi: f64,
    pub(crate) i: usize,
    pub(crate) m: usize,
    pub(crate) cells: Vec<usize>,
    pub(crate) ev: SiteEval,
    pub(crate) j: usize,
    pub(crate) at: usize,
    pub(crate) K: f64,
}

/// New firms where returns are best.
#[allow(clippy::too_many_arguments)]
pub fn entry(st: &mut State, C: &Content, P: &Params, rng: &mut Rng, year: i64, pbar: &Mat, wbar: &[f64], max_new: Option<usize>) -> usize {
    entry_where(st, C, P, rng, year, pbar, wbar, max_new, &|_| true)
}

/// by month (src/by_month.rs): entry in the towns whose month it is, at the
/// ring's prices and wages. Within a town, entry is the year's end's.
#[allow(clippy::too_many_arguments)]
pub fn entry_month(st: &mut State, C: &Content, P: &Params, rng: &mut Rng, year: i64, month: u8, pbar: &Mat, wbar: &[f64]) -> usize {
    if !(0..st.T_max).any(|i| st.town_active[i] && crate::by_month::town_month(i) == month) {
        return 0; // no town's month
    }
    entry_where(st, C, P, rng, year, pbar, wbar, None, &|i| crate::by_month::town_month(i) == month)
}

/// Entry in the towns `due` admits: each town's best proposals, ranked by
/// their return, drawing on its pool.
#[allow(clippy::too_many_arguments)]
fn entry_where(st: &mut State, C: &Content, P: &Params, rng: &mut Rng, year: i64, pbar: &Mat, wbar: &[f64], max_new: Option<usize>, due: &dyn Fn(usize) -> bool) -> usize {
    // the sparse weighing (src/entry.rs), which proposes what the full one does
    let mut laps = crate::turn_times::laps();
    let mut proposals = if crate::entry::checking() {
        crate::entry::checked(st, C, P, rng, year, pbar, wbar, due)
    } else {
        crate::entry::proposals(st, C, P, rng, year, pbar, wbar, due)
    };
    crate::turn_times::lap(&mut laps, crate::turn_times::Step::EntryPropose);
    crate::entry::print_counts(year);
    // a stable sort on -roi, as Python's list.sort
    proposals.sort_by(|a, b| b.roi.total_cmp(&a.roi));
    // the line (docs/rules/prices.md, "A plan reads the price it leaves"): each
    // works taken goes on the town's line, and a plan of the same good in the same
    // town read before it is read again with it there, and taken only if it still
    // returns more than the rate; a trade takes as many works as the line pays for
    let need = crate::plans::hurdle(P);
    let mut queue: Vec<(Proposal, u32)> = proposals.into_iter().map(|p| (p, 0)).collect();
    let mut taken: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    let mut made = 0;
    let mut used_cells: BTreeSet<(usize, usize)> = BTreeSet::new();
    // works (L): the counted shops already open, which a new shop on their cell joins
    let mut pools = works::Pools::new(st, C, P);
    crate::turn_times::lap(&mut laps, crate::turn_times::Step::EntryPools);
    let _queue = crate::turn_times::timer(crate::turn_times::Step::EntryQueue);
    while !queue.is_empty() {
        let (pr, seen) = queue.remove(0);
        let Proposal { roi, i, m, cells, ev, j, at, K } = pr;
        let g = C.method_out[m];
        let now = taken.get(&(i, g)).copied().unwrap_or(0);
        if seen != now {
            // read again on the line as it stands now, on the sites still free
            if let Some(again) = weigh_again(st, C, P, i, m, &cells, &used_cells, K, pbar, wbar, need) {
                insert_by_roi(&mut queue, (again, now));
            }
            continue;
        }
        let cell = cells[j];
        if used_cells.contains(&(cell, m)) || st.cell_K_share[cell] >= 0.9 || !works::cell_fits(st, C, P, cell, m, K) {
            continue;
        }
        let mut cost = K * C.sum_goods(|g| C.m_cap[(m, g)] * pbar[(i, g)]) * 1.15;
        if ev.machines > 0.0 {
            cost += K * ev.machines * 1.15; // tasks: and its machines' plant
        }
        crate::caps!(Pool, i, 1.0, cost, cost.min(town_pool(st, P, i)));
        if town_pool(st, P, i) < cost || st.F_count >= st.f_alive.len() {
            continue;
        }
        let _ = roi;
        let pr_K = K;
        if let Some(f) = pools.at(i, m, cell) {
            // owners: what each purse paid is what it holds of the new works
            let (got, paid) = draw_pool_parts(st, P, i, cost);
            // the line: its works is on order, and the next plan of its good here reads it
            let on_line = |st: &mut State| {
                if let Some(&(g, yld)) = C.method_outputs[m].first() {
                    st.line.order(i, g, ev.cost[at], K * yld * crate::line::land_share_of(st, C, i, m));
                }
            };
            // works (L): a shop of a counted trade joins those on its cell
            works::join(st, C, P, f, K, got, paid);
            used_cells.insert((cell, m));
            on_line(st);
            *taken.entry((i, g)).or_insert(0) += 1;
            made += 1;
            if max_new.is_some_and(|mx| made >= mx) {
                break;
            }
            requeue(st, C, P, &mut queue, &taken, &used_cells, i, m, &cells, K, pbar, wbar, need);
            continue;
        }
        // the size it is built to (docs/rules/prices.md, "A plan reads the price it
        // leaves"): the load that earns most over its run, its plant at the rate and
        // wear and its ground, as far as its cell holds and its town's purses reach;
        // never less than the smallest works of its trade
        let (K, cost) = match C.method_outputs[m].first() {
            Some(&(g, yld)) if yld > 0.0 && ev.cost[at].is_finite() => {
                // (a unit of plant gives what the land's goods it takes let it: `line::land_share_of`)
                let yld = yld * crate::line::land_share_of(st, C, i, m).max(1e-6);
                let worth = plant_worth(ev.cap_cost, K * (ev.in_cost[at] + ev.heat_cost[at] + ev.labor_cost[at]));
                let charge = (worth / K * need / 12.0 + ev.rent_bid[at] / K) / yld;
                let most = works::max_K(C, P, m) * yld;
                let orders = st.line.orders_at(i, g);
                match crate::turn_times::time(crate::turn_times::Step::EntrySize, || st.line.size(i, g, ev.cost[at], charge, most, &orders)) {
                    Some(load) if load / yld > K => {
                        let mut big = load / yld;
                        while big > K && !(works::cell_fits(st, C, P, cell, m, big) && town_pool(st, P, i) >= cost * big / K) {
                            big = (0.5 * big).max(K);
                        }
                        crate::caps!(FoundSize, m, 1.0, load / yld, big);
                        (big, cost * big / K)
                    }
                    _ => (K, cost),
                }
            }
            _ => (K, cost),
        };
        let (got, paid) = draw_pool_parts(st, P, i, cost);
        let on_line = |st: &mut State| {
            if let Some(&(g, yld)) = C.method_outputs[m].first() {
                st.line.order(i, g, ev.cost[at], K * yld * crate::line::land_share_of(st, C, i, m));
            }
        };
        let rent_bid_one = ev.rent_bid[at] * K / pr_K;
        let mut reason = reason_record(st, i, m, cell, &ev, at, K, year, "new");
        reason.n_cand = cells.len();
        let Some(fid) = create_firm(st, C, P, rng, i, m, cell, K, rent_bid_one, reason, year, got, None, None) else {
            break;
        };
        crate::owners::founded(st, fid, paid);
        pools.opened(st, C, P, fid);
        used_cells.insert((cell, m));
        on_line(st);
        *taken.entry((i, g)).or_insert(0) += 1;
        made += 1;
        st.new_firms_year.push(fid);
        if max_new.is_some_and(|mx| made >= mx) {
            break;
        }
        requeue(st, C, P, &mut queue, &taken, &used_cells, i, m, &cells, pr_K, pbar, wbar, need);
    }
    made
}

/// A plan taken, its trade may take another works this round: the same
/// method weighed again on its sites still free, on the line with the works
/// just taken, and queued where it still returns more than the rate (`need`).
#[allow(clippy::too_many_arguments)]
fn requeue(st: &State, C: &Content, P: &Params, queue: &mut Vec<(Proposal, u32)>, taken: &BTreeMap<(usize, usize), u32>, used: &BTreeSet<(usize, usize)>, i: usize, m: usize, cells: &[usize], K: f64, pbar: &Mat, wbar: &[f64], need: f64) {
    let now = taken.get(&(i, C.method_out[m])).copied().unwrap_or(0);
    if let Some(again) = weigh_again(st, C, P, i, m, cells, used, K, pbar, wbar, need) {
        insert_by_roi(queue, (again, now));
    }
}

/// Method m in town i weighed again on those of `cells` still free (`used`
/// holds the sites taken this round), at the line as it stands: a proposal on
/// its best site where that returns more than `need`.
#[allow(clippy::too_many_arguments)]
fn weigh_again(st: &State, C: &Content, P: &Params, i: usize, m: usize, cells: &[usize], used: &BTreeSet<(usize, usize)>, K: f64, pbar: &Mat, wbar: &[f64], need: f64) -> Option<Proposal> {
    let free: Vec<usize> = cells.iter().copied().filter(|&c| !used.contains(&(c, m)) && works::cell_fits(st, C, P, c, m, K)).collect();
    if free.is_empty() {
        return None;
    }
    // (the line read for as few sites as settle which is best: `best_site`)
    let ev = evaluate_sites_over(st, C, P, i, m, &free, K, pbar, wbar, need)?;
    let j = argmax(&ev.roi);
    (ev.roi[j] > need).then(|| Proposal { roi: ev.roi[j], i, m, cells: free, ev, j, at: j, K })
}

/// Into the queue, kept highest return first, after any of equal return.
fn insert_by_roi(queue: &mut Vec<(Proposal, u32)>, x: (Proposal, u32)) {
    let at = queue.partition_point(|q| q.0.roi >= x.0.roi);
    queue.insert(at, x);
}

/// The full weighing: every method each town admitted by `due` knows, drawn,
/// sized and weighed on every candidate site, and proposed where its best site
/// returns more than the rate and its wear at the price it would leave. It is
/// entry's definition; the sparse weighing
/// (src/entry.rs) proposes the same to the bit and is what a run plays, and
/// this is kept for its check (`entry::checked`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn proposals_full(st: &State, C: &Content, P: &Params, rng: &mut Rng, pbar: &Mat, wbar: &[f64], due: &dyn Fn(usize) -> bool) -> Vec<Proposal> {
    let mut proposals: Vec<Proposal> = Vec::new();
    for i in 0..st.T_max {
        if !st.town_active[i] || !due(i) {
            continue;
        }
        for m in 0..C.M {
            if !(st.know[(i, m)] > 0.02) {
                continue;
            }
            // TOWN-FLOW-HAND: a method turned off here by hand (edits.rs; none in a run with no such edit)
            if crate::edits::forbidden(st, i, m) {
                continue;
            }
            // prices (docs/rules/prices.md): nor one that needs a good with no price here
            if !crate::prices::can_source(st, C, i, m) {
                continue;
            }
            let cells = candidate_cells(st, C, P, i, m, rng);
            if cells.is_empty() {
                continue;
            }
            let K = works::entry_K(st, C, P, i, m);
            // works: only where the year's room is not taken and the cell can hold it
            let cells = works::sites_with_room(st, C, P, i, m, K, cells);
            if cells.is_empty() {
                continue;
            }
            let ev = evaluate_sites(st, C, P, i, m, &cells, K, pbar, wbar);
            let j = argmax(&ev.roi);
            let need = crate::plans::hurdle(P);
            if ev.roi[j] > need {
                proposals.push(Proposal { roi: ev.roi[j], i, m, cells, ev, j, at: j, K });
            }
        }
    }
    proposals
}

/// Grow profitable firms, shrink idle ones, close the hopeless.
pub fn review(st: &mut State, C: &Content, P: &Params, rng: &mut Rng, year: i64, pbar: &Mat, wbar: &[f64]) -> Vec<usize> {
    let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
    works::year_ground(st, C, P); // works: the ground works no longer need goes back
    review_these(st, C, P, rng, year, pbar, wbar, &alive)
}

/// by month (src/by_month.rs): the review of the works whose month is
/// `month`, the best earners served first, at the ring's prices and wages.
#[allow(clippy::too_many_arguments)]
pub fn review_month(st: &mut State, C: &Content, P: &Params, rng: &mut Rng, year: i64, month: u8, pbar: &Mat, wbar: &[f64]) -> Vec<usize> {
    let these: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f] && st.bm.f_month.get(f) == Some(&month)).collect();
    review_these(st, C, P, rng, year, pbar, wbar, &these)
}

/// The review of the works `alive`, in that order: each grows, shrinks or
/// closes on the books it holds, which are then set back to nothing.
#[allow(clippy::too_many_arguments)]
fn review_these(st: &mut State, C: &Content, P: &Params, rng: &mut Rng, year: i64, pbar: &Mat, wbar: &[f64], alive: &[usize]) -> Vec<usize> {
    let mut closed = Vec::new();
    // the works a sister's growth may go to, read once for the whole pass
    let sisters = works::Sisters::new(st, C);
    // works (L): the counted shops open, which a sister's shop on their cell joins
    let mut pools = works::Pools::new(st, C, P);
    for &fid in alive {
        let (i, m) = (st.f_town[fid], st.method(fid));
        let K = st.f_K[fid];
        let unit_cap = C.sum_goods(|g| C.m_cap[(m, g)] * pbar[(i, g)]);
        // tasks (docs/rules/tasks.md): and the plant of the machines a unit
        // of capacity takes at the town's target
        let machines = machines_a_unit(st, C, P, fid, pbar);
        let unit_cap_all = if machines > 0.0 { unit_cap + machines } else { unit_cap };
        let capval = K.max(1e-9) * unit_cap_all;
        // (the plant its return is reckoned on: no less than history's capital to output,
        // `plant_worth`, at what a unit of its good costs it on the month's line)
        let unit_worth = match C.method_outputs[m].first() {
            Some(&(g, yld)) if yld > 0.0 => plant_worth(unit_cap_all, st.line.cost_of(fid, g).map_or(0.0, |c| c * yld * (1.0 - P.merchant_spread))),
            _ => unit_cap_all,
        };
        // by month: its own months' profit as a year's (the year's books while off)
        let roi = crate::by_month::year_profit(st, fid) / (K.max(1e-9) * unit_worth).max(1e-9);
        let u = st.f_u[fid];
        // (works, L: a counted works' shops at work, whatever its new shops still build)
        let building = works::building(P, K, works::own_order(st, fid));
        // money (docs/rules/money.md): what it owes counts against its cash
        let works = crate::money::Holder::Works(fid);
        if crate::money::net(st, works) < 0.0 && year - st.f_born[fid] <= 3 {
            let need = -crate::money::net(st, works);
            st.f_cash[fid] += back_firm(st, C, P, fid, need);
        }
        if K > 0.0 {
            st.f_K[fid] = K * crate::by_month::kept_after_wear(st, P, fid);
        }
        // A year of loss is one in which the year's line had no need of the works at any
        // price that would pay its keep, its ground's rent and its plant's wear
        // (`Line::needed`, docs/rules/works.md, "A works closes"); where the line does not
        // read it (a good of the land's, a works with no plant yet), a year of loss on its
        // books while it ran under 15%
        let short = match C.method_outputs[m].first() {
            Some(&(g, _)) if K > 0.0 => {
                let cap = st.line.plant.get(fid).copied().unwrap_or(0.0);
                let keep = if cap > 0.0 { (st.f_rent[fid] + P.depreciation * K * unit_worth / 12.0) / (cap * (1.0 - P.merchant_spread)) } else { 0.0 };
                st.line.needed(i, g, fid, keep).map(|share| share <= 0.0)
            }
            _ => None,
        };
        let lost = match short {
            Some(short) => short,
            None => roi < 0.0 && u < 0.15 && !building,
        };
        if lost {
            st.f_loss_years[fid] += 1;
        } else {
            st.f_loss_years[fid] = 0;
        }
        let loss_most = IDLE_YEARS;
        let insolvent = crate::money::net(st, works) < -(6.0 * st.f_cost_m[fid]).max(0.4 * capval) - 1.0;
        // (a counted works' shops, each: `shop_K`)
        // (or its plant under half its least size a shop, `works::least_K`: with what it has
        // on order while it may still be building its first, and what stands after that)
        let young = !works::unbuilt_too_long(year - st.f_born[fid]);
        let whole = if young { st.f_K[fid] + st.f_order_K[fid] } else { st.f_K[fid] };
        let tiny = (st.shop_K(fid) < 0.03 * C.m_K0[m] && !building) || whole / st.shops(fid) < works::WORN_OUT * works::least_K(C, m);
        let stale = building && K <= 0.0 && works::unbuilt_too_long(year - st.f_born[fid]);
        // works (L): the shops of a counted works close as a flow while it loses,
        // as each would after three years of loss with their years spread: a
        // third of them after its first such year, half the rest after its
        // second, the last after its third
        let loss = st.f_loss_years[fid];
        if loss > 0 && st.shops(fid) > 1.0 && !(insolvent || tiny || stale) && works::is_counted(st, C, P, fid) {
            let share = 1.0 / (4 - loss.min(3)) as f64;
            if works::close_shops(st, C, P, fid, share) {
                continue;
            }
        }
        #[cfg(feature = "caps-count")]
        if loss > 0 && !(insolvent || tiny || stale) {
            crate::caps!(IdleYears, m, st.f_labor[fid], loss_most as f64, st.f_loss_years[fid].min(loss_most as _) as f64);
        }
        if insolvent || tiny || stale || st.f_loss_years[fid] >= loss_most {
            closed.push(fid);
            continue;
        }
        #[cfg(feature = "caps-count")]
        if !building && K > 0.0 {
            crate::caps!(IdleCut, m, st.f_labor[fid], if u < 0.25 { 0.85 / u.max(1e-6) } else { 1.0 }, 1.0);
        }
        if u < 0.25 && !building && K > 0.0 {
            st.f_K[fid] *= 0.85;
        }
        // the rate and its wear
        let need = crate::plans::hurdle(P);
        // the line (docs/rules/prices.md, "A plan reads the price it leaves"): its
        // step, read on the town's line with the step on it at the works' own run's
        // cost; it grows only where the step would earn the rate there too
        let step = if K > 0.0 { K * 0.5f64.min(0.2 * roi / need) } else { 0.0 };
        let step_roi = if u > 0.65 && !building && step > 0.0 { step_return(st, C, P, fid, step, unit_worth) } else { f64::NAN };
        if u > 0.65 && !building && K > 0.0 {
            crate::plans::note(st, C, P, crate::plans::Kind::Growth, year, i, m, step, step_roi, pbar);
        }
        if roi > need && step_roi > need && u > 0.65 && !building && K > 0.0 {
            let dK = step;
            crate::caps!(GrowthStep, m, st.f_labor[fid], 1.0 + 0.2 * roi / need, 1.0 + dK / K);
            crate::caps!(MostSize, m, st.f_labor[fid], (K + dK) / st.shops(fid), ((K + dK) / st.shops(fid)).min(works::max_K(C, P, m)));
            if (K + dK) / st.shops(fid) > works::max_K(C, P, m) || !works::cell_fits(st, C, P, st.f_cell[fid], m, dK) {
                // (works, L: a counted works' shops each stay within the largest a works
                // grows where it stands; the cell's ground holds them all, `cell_fits`)
                // works: a sister works it already has takes the growth, if one has room
                if !works::extend_sister(st, C, P, &sisters, fid, dK, unit_cap_all) {
                    spawn_sister(st, C, P, rng, &mut pools, fid, year, pbar, wbar, dK);
                }
            } else {
                // a works grows from its own earnings, ploughed back: the town's savers
                // found new works and back a young one through its first years, but a
                // standing works' growth is paid from what it holds (docs/rules/works.md,
                // "The review"), as the mills grew mostly on their own profits
                let cost = dK * unit_cap_all;
                crate::caps!(GrowthCash, m, st.f_labor[fid], 0.5 * cost, (0.5 * cost).min(crate::money::net(st, works).max(0.0)));
                if crate::money::net(st, works) > 0.5 * cost {
                    for g in 0..C.G {
                        st.f_order[(fid, g)] += dK * C.m_cap[(m, g)];
                    }
                    st.f_order_K[fid] += dK;
                    works::ordered(st, C, P, fid, dK); // works: the lease
                    // the line: the step is on order, and the next plan of its good here reads it
                    if let Some(&(g, yld)) = C.method_outputs[m].first() {
                        if let Some(c) = st.line.cost_of(fid, g) {
                            st.line.order(i, g, c, dK * yld);
                        }
                    }
                }
            }
        }
    }
    for &fid in &closed {
        close_firm(st, C, P, fid, year);
    }
    for &f in alive {
        st.f_profit_acc[f] = 0.0;
        st.f_out_acc[f] = 0.0;
        if let Some(n) = st.bm.f_held.get_mut(f) {
            *n = 0; // by month: no months of books held after its review
        }
    }
    closed
}

/// What a step of `dK` more capacity at works `fid` would return a year on
/// its plant (`unit_cap` a unit of capacity), read on the month's line
/// (docs/rules/prices.md, "A plan reads the price it leaves"): the step at the
/// works' own run's cost on its town's line, what it would sell there and the
/// price it would leave. Nothing where the line did not cost the works' run;
/// a works of a good the line does not price grows on its books alone.
fn step_return(st: &State, C: &Content, P: &Params, fid: usize, dK: f64, unit_cap: f64) -> f64 {
    let (i, m) = (st.f_town[fid], st.method(fid));
    let outs = &C.method_outputs[m];
    let [(g, yld)] = outs[..] else { return f64::INFINITY };
    if !st.line.on || !st.line.made.get(g).copied().unwrap_or(false) {
        return f64::INFINITY;
    }
    let Some(cost) = st.line.plan_cost_of(fid, g) else { return 0.0 };
    let Some(left) = st.line.left(i, g, cost, dK * yld) else { return 0.0 };
    let spread = P.merchant_spread;
    12.0 * left.sold * (1.0 - spread) * (left.price - cost) / (dK * unit_cap).max(1e-9)
}

/// tasks (docs/rules/tasks.md): the plant of the machines a unit of works
/// `fid`'s capacity takes at its town's target, at prices `pbar`; nothing
/// while no machine would be held there.
fn machines_a_unit(st: &State, C: &Content, P: &Params, fid: usize, pbar: &Mat) -> f64 {
    let (i, m) = (st.f_town[fid], st.method(fid));
    let Some(adj) = crate::tasks::at_target(st, C, P, i, m) else { return 0.0 };
    let (_, _, mut l) = firm_coefficients(C, &[m], &[st.shop_K(fid)], &[st.f_prod[fid]]);
    works::walk_to_work(st, P, &[st.f_cell[fid]], &mut l);
    crate::tasks::plant_cost(&adj, l[0], &|g| pbar[(i, g)])
}

/// A works at full size grows by opening a new site next door. `dK` is the
/// growth it would have ordered (under the port a sister works is always of the
/// usual size).
#[allow(clippy::too_many_arguments)]
pub fn spawn_sister(st: &mut State, C: &Content, P: &Params, rng: &mut Rng, pools: &mut works::Pools, parent: usize, year: i64, pbar: &Mat, wbar: &[f64], dK: f64) -> Option<usize> {
    let (i, m) = (st.f_town[parent], st.method(parent));
    // TOWN-FLOW-HAND: no sister of a method turned off here by hand
    if crate::edits::forbidden(st, i, m) {
        return None;
    }
    let (H, W) = (st.world.H, st.world.W);
    let (y, x) = (st.f_cell[parent] / W, st.f_cell[parent] % W);
    let mut cand = Vec::new();
    for dy in -2isize..=2 {
        for dx in -2isize..=2 {
            let (ny, nx) = (y as isize + dy, x as isize + dx);
            if ny >= 0 && ny < H as isize && nx >= 0 && nx < W as isize && (dy != 0 || dx != 0) {
                let c = ny as usize * W + nx as usize;
                if st.cell_K_share[c] < 0.7 && st.catch[c] == i as i64 && st.land_use[c] != 0 {
                    cand.push(c);
                }
            }
        }
    }
    // works: a sister works the size of the growth step, on a cell with room for it
    let K = works::sister_K(C, P, m, dK);
    cand.retain(|&c| works::cell_fits(st, C, P, c, m, K));
    if cand.is_empty() {
        return None;
    }
    let ev = evaluate_sites(st, C, P, i, m, &cand, K, pbar, wbar);
    let j = argmax(&ev.roi);
    crate::plans::note(st, C, P, crate::plans::Kind::Sister, year, i, m, K, ev.roi[j], pbar);
    if ev.roi[j] < crate::plans::hurdle(P) {
        return None;
    }
    // the line: the sister is on order, and the next plan of its good here reads it
    if let Some(&(g, yld)) = C.method_outputs[m].first() {
        st.line.order(i, g, ev.cost[j], K * yld);
    }
    let mut cost = K * C.sum_goods(|g| C.m_cap[(m, g)] * pbar[(i, g)]) * 1.15;
    if ev.machines > 0.0 {
        cost += K * ev.machines * 1.15; // tasks: and its machines' plant
    }
    let mut fund = (st.f_cash[parent].max(0.0) * 0.8).min(cost);
    st.f_cash[parent] -= fund;
    // owners (docs/rules/owners.md): who paid for the sister works, purse by
    // purse: the part from the parent's cash as the parent is held, the rest
    // from the pool. The parent's own shares do not move.
    let s = crate::owners::shares(st, P, parent);
    let mut paid = s.map(|v| v * fund);
    if fund < cost {
        let (got, y) = draw_pool_parts(st, P, i, cost - fund);
        fund += got;
        (0..4).for_each(|h| paid[h] += y[h]);
    }
    if fund < 0.6 * cost || st.F_count >= st.f_alive.len() {
        // the town's savers have it back as the sister works would have been held
        crate::owners::pay_by(st, i, &paid, fund);
        return None;
    }
    // works (L): the town's shops of a counted trade grow as a shop that joins
    // those on the cell chosen, where there are some
    if let Some(f) = pools.at(i, m, cand[j]) {
        works::join(st, C, P, f, K, fund, paid);
        return Some(f);
    }
    let rent_bid_one = ev.rent_bid[j];
    let reason = reason_record(st, i, m, cand[j], &ev, j, K, year, "expansion");
    let nm = &st.f_name[parent];
    let base = nm.split(" No.").next().unwrap_or(nm).to_string();
    // works (docs/rules/works.md): only the works of this very name are counted
    let count = names::works_of_name(&st.f_name, &base);
    let name = format!("{base} No. {}", count + 1);
    let fid = create_firm(st, C, P, rng, i, m, cand[j], K, rent_bid_one, reason, year, fund, Some(name), Some(parent));
    if let Some(f) = fid {
        st.new_firms_year.push(f);
        crate::owners::founded(st, f, paid);
        pools.opened(st, C, P, f);
    }
    fid
}

pub fn close_firm(st: &mut State, C: &Content, P: &Params, fid: usize, year: i64) {
    let i = st.f_town[fid];

    // money (docs/rules/money.md): its cash pays its lenders back first, all it
    // owes or all it holds, and what it still owes is struck out, which they
    // lose; then what is left of its cash is paid out to its owners, or what it
    // lacks is a last loss on its town's merchants, who sold it its goods
    let works = crate::money::Holder::Works(fid);
    if st.f_cash[fid] > 0.0 {
        crate::money::settle(st, C, P, works);
    }
    crate::money::write_off(st, works);
    let cash = st.f_cash[fid];
    if cash >= 0.0 {
        // owners: paid out by its shares to the town it stands in
        crate::owners::pay_out(st, P, fid, cash);
    } else {
        // what they cannot pay or borrow stays on their purse, below nothing
        let paid = crate::money::pay(st, C, P, crate::money::Holder::Merchants(i), -cash);
        st.merch_cash[i] += cash + paid;
    }
    let held = works::land_held(st, C, P, fid); // works: the land it gives up
    // unfinished orders: nothing more is bought
    st.f_cash[fid] = 0.0;
    st.f_order.clear_row(fid);
    st.f_order_K[fid] = 0.0;
    if let Some(j) = st.f_joined.get_mut(fid) {
        *j = 0.0;
    }
    st.f_alive[fid] = false;
    st.f_died[fid] = year;
    let c = st.f_cell[fid];
    let m = st.method(fid);
    let g = works::ground_mut(st, fid);
    *g = (*g - held).max(0.0);
    if works::leaves_derelict(C, P, m, st.f_K[fid]) && st.cell_K_share[c] < 0.05 && !st.urban[c] {
        st.derelict_timer[c] = 6;
    }
    st.closed_year.push(fid);
}
