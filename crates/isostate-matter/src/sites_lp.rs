//! Stage 2s: a sparse revised simplex for the spatial programme. Stage 1's
//! simplex (`lp.rs`) keeps the whole tableau, goods by rows, which is fine for a
//! menu of a few thousand and too much for one laid over fifty sites (some ten
//! thousand constraints by fifty thousand columns: four gigabytes of tableau).
//! This one keeps only the matrix's non-zeros and the basis's inverse as a
//! product of elementary matrices (the product form of the inverse), formed
//! afresh every so many pivots (`REINVERT`).
//!
//! It solves stage 1's `lp::Problem` and returns stage 1's `lp::Solution`, so
//! that either solver can be used on any menu and the two can be checked
//! against each other (`tests/crust.rs`): minimise c.x subject to A x >= d
//! (each good's net output at least its final demand, the surplus disposed of
//! freely), S x <= cap (each site's use within its capacity), x >= 0. Its duals
//! are the goods' prices and the sites' rents.
//!
//! Two phases (artificial variables on the goods with a demand), Dantzig's rule
//! with a fall back on Bland's when the objective stalls, Harris's two-pass
//! ratio test, rows and columns scaled geometrically. The right-hand sides of
//! the goods with no demand are lowered by a few parts in ten million each,
//! different good by good (a deficit that small allowed), so that the simplex
//! does not stall on the many degenerate vertices; the final basis is solved
//! again with the true sides, and what that leaves short is reported.
//!
//! Pricing runs over threads, each column's reduced cost its own and the least
//! taken with the lowest index on a tie, so that the answer is the same to the
//! bit whatever the number of threads.

use rayon::prelude::*;

use crate::lp::{Problem, Solution, Status};

/// Pivots between reinversions of the basis.
pub const REINVERT: usize = 120;
const TOL_P: f64 = 1e-13;
const TOL_D: f64 = 1e-11;
/// The least entry of the entering column a ratio is taken on, absolute on the scaled problem: relative
/// to the column's largest it would ignore the goods' rows whenever a site's slack, whose scale is the
/// site's whole capacity, dominates the column.
const PIVOT_TOL: f64 = 1e-11;

/// One elementary matrix: the pivot row and the entering column as the basis before it saw it.
struct Eta {
    r: usize,
    pivot: f64,
    idx: Vec<u32>,
    val: Vec<f64>,
}

/// What the last solve did, beyond `Solution`.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub rows: usize,
    pub cols: usize,
    pub nonzeros: usize,
    pub phase1_pivots: usize,
    pub reinversions: usize,
    /// The largest share of a good's demand left short when the final basis is solved with the
    /// true right-hand sides (the perturbation's leftover), and the largest negative activity.
    pub short: f64,
    pub negative: f64,
    /// The largest eta file met, non-zeros.
    pub eta_nz: usize,
    /// Columns a reinversion found dependent on the others and left out of the basis.
    pub dropped: usize,
    /// Whether the simplex lost its feasibility to rounding (and stopped), and how many times it
    /// started again.
    pub lost: bool,
    pub retries: usize,
    /// The final basis, to start next year's solve from (`solve_warm`), and what a warm start did:
    /// whether it was taken (the basis given was used and phase one skipped) and the dual simplex's
    /// pivots that brought it back to feasibility (stage 4, `bench`).
    pub basis: Vec<BasisCol>,
    pub warm: bool,
    pub dual_pivots: usize,
    /// Times the dual simplex won back a feasibility lost to rounding in the middle of a solve.
    pub repairs: usize,
}

pub fn solve(p: &Problem) -> (Solution, Report) {
    solve_limited(p, None)
}

/// As `solve`, stopping at `max_pivots` (by default fifty for each row and column, and ten thousand).
pub fn solve_limited(p: &Problem, max_pivots: Option<usize>) -> (Solution, Report) {
    // a simplex that loses its feasibility to rounding (a basic variable below nought by more than a
    // part in a million) stops, and starts again with the ties broken a hundred times harder: at
    // sixty sites one programme in about ten lost it with the first, and solved with the second
    let mut tries = 0;
    let mut out = attempt(p, max_pivots, 1e-9, None);
    for perturb in [1e-7, 1e-5] {
        if !out.1.lost {
            break;
        }
        tries += 1;
        let secs = out.0.secs;
        out = attempt(p, max_pivots, perturb, None);
        out.0.secs += secs;
    }
    out.1.retries = tries;
    if out.1.lost && out.0.status == Status::Optimal {
        out.0.status = Status::IterationLimit;
    }
    out
}

fn attempt(p: &Problem, max_pivots: Option<usize>, perturb: f64, warm: Option<&[BasisCol]>) -> (Solution, Report) {
    let t0 = std::time::Instant::now();
    let n = p.cost.len();
    let mg = p.demand.len();
    let ms = p.cap.len();
    let m = mg + ms;
    // the matrix by columns, goods' rows then sites'
    let mut cols: Vec<Vec<(usize, f64)>> = Vec::with_capacity(n);
    for j in 0..n {
        let mut c: Vec<(usize, f64)> = p.cols[j].iter().copied().chain(p.site_cols[j].iter().map(|&(k, a)| (mg + k, a))).filter(|x| x.1 != 0.0).collect();
        c.sort_by_key(|x| x.0);
        cols.push(c);
    }
    // geometric scaling, as stage 1 scales
    let mut cs = vec![1.0; n];
    let mut rs = vec![1.0; m];
    for _ in 0..6 {
        let mut lo = vec![f64::INFINITY; m];
        let mut hi = vec![0.0f64; m];
        for j in 0..n {
            for &(i, a) in &cols[j] {
                let v = (a * cs[j]).abs();
                lo[i] = lo[i].min(v);
                hi[i] = hi[i].max(v);
            }
        }
        for i in 0..m {
            if hi[i] > 0.0 {
                rs[i] = 1.0 / (lo[i] * hi[i]).sqrt();
            }
        }
        for j in 0..n {
            let (mut l, mut h) = (f64::INFINITY, 0.0f64);
            for &(i, a) in &cols[j] {
                let v = (a * rs[i]).abs();
                l = l.min(v);
                h = h.max(v);
            }
            if h > 0.0 {
                cs[j] = 1.0 / (l * h).sqrt();
            }
        }
    }
    for j in 0..n {
        let mx = cols[j].iter().map(|&(i, a)| (a * rs[i] * cs[j]).abs()).fold(0.0, f64::max);
        if mx > 0.0 {
            cs[j] /= mx;
        }
    }
    // the scaled columns in one array (CSC); then the logical columns: surplus of each good (-1), slack
    // of each site (+1), an artificial for each good with a demand (+1)
    let arts: Vec<usize> = (0..mg).filter(|&i| p.demand[i] > 0.0).collect();
    let na = arts.len();
    let ntot = n + m + na;
    let mut start = Vec::with_capacity(ntot + 1);
    let mut ridx: Vec<u32> = Vec::new();
    let mut val: Vec<f64> = Vec::new();
    for j in 0..n {
        start.push(ridx.len());
        for &(i, a) in &cols[j] {
            ridx.push(i as u32);
            val.push(a * rs[i] * cs[j]);
        }
    }
    drop(cols);
    for i in 0..m {
        start.push(ridx.len());
        ridx.push(i as u32);
        val.push(if i < mg { -1.0 } else { 1.0 });
    }
    for &i in &arts {
        start.push(ridx.len());
        ridx.push(i as u32);
        val.push(1.0);
    }
    start.push(ridx.len());
    let nnz = ridx.len();
    let cost2: Vec<f64> = (0..ntot).map(|j| if j < n { p.cost[j] * cs[j] } else { 0.0 }).collect();
    // the right-hand side, scaled; the goods with no demand lowered a little (a deficit allowed)
    let b_true: Vec<f64> = (0..m).map(|i| if i < mg { p.demand[i] * rs[i] } else { p.cap[i - mg] * rs[i] }).collect();
    // phase one's costs: each artificial by the share of its good's demand it stands for, so that a
    // demand in a row scaled small weighs the same as any other
    let cost1: Vec<f64> = (0..ntot).map(|j| if j >= n + m { 1.0 / b_true[arts[j - n - m]] } else { 0.0 }).collect();
    let mut b = b_true.clone();
    // the deficit allowed is a part in a thousand million of the whole demand, in the good's own units,
    // so that it is as small against what the programme moves whatever the row's scale
    let whole: f64 = p.demand.iter().sum::<f64>().max(1e-12);
    let perturb: f64 = std::env::var("MATTER_PERTURB").ok().and_then(|v| v.parse().ok()).unwrap_or(perturb);
    for i in 0..mg {
        if p.demand[i] <= 0.0 {
            b[i] = -perturb * whole * rs[i] * (1.0 + (i as f64 * 0.618_033_988_75).fract());
        }
    }
    // the starting basis: each good's artificial if it has a demand, else its surplus; each site's slack
    let mut head: Vec<usize> = (0..m).map(|i| n + i).collect();
    for (a, &i) in arts.iter().enumerate() {
        head[i] = n + m + a;
    }
    // a crash: a demand that a structural column meets alone (one positive entry, in that good's
    // row: a supply from abroad, say) starts with the cheapest such column in the basis in place of
    // its artificial. Without it phase one priced every column touching a demand alike and wandered
    // among haulage's degenerate cycles for 700,000 pivots with all its artificials still in.
    let mut single = vec![usize::MAX; m];
    for j in 0..n {
        if start[j + 1] - start[j] == 1 && val[start[j]] > 0.0 {
            let i = ridx[start[j]] as usize;
            let per = |j: usize| p.cost[j] * cs[j] / val[start[j]];
            if single[i] == usize::MAX || per(j) < per(single[i]) {
                single[i] = j;
            }
        }
    }
    for &i in &arts {
        if single[i] != usize::MAX {
            head[i] = single[i];
        }
    }
    let mut lp = Lp { m, n, mg, start, ridx, val, head, sigma: vec![1.0; m], etas: Vec::new(), xb: vec![0.0; m], is_basic: vec![false; ntot], rep: Report::default(), max_pivots: max_pivots.unwrap_or(50 * (m + n) + 10_000), lost: false };
    lp.rep.rows = m;
    lp.rep.cols = n;
    lp.rep.nonzeros = nnz;
    let mut pivots = 0usize;
    // a warm start (stage 4): last year's basis, brought back to feasibility by the dual simplex (the
    // costs are the same, so the basis is still optimal for them and only the sides have moved); if
    // that fails, the cold start below
    let mut warmed = false;
    if let Some(w) = warm.filter(|w| w.len() == m) {
        let crash = lp.head.clone();
        lp.head = w.iter().map(|c| match *c { BasisCol::Col(j) => j, BasisCol::Logical(i) => n + i }).collect();
        if lp.head.iter().all(|&j| j < n + m) {
            lp.reinvert(&b);
            lp.lost = false;
            let st = lp.dual(&cost2, &b, n + m, &mut pivots);
            lp.rep.dual_pivots = pivots;
            warmed = st == Status::Optimal && !lp.lost;
        }
        if !warmed {
            lp.head = crash;
            lp.lost = false;
        }
    }
    let mut status = Status::Optimal;
    if !warmed {
        lp.reinvert(&b);
        // phase one: drive the artificials out
        let st1 = lp.run(&cost1, &b, n + m + na, false, &mut pivots);
        let obj1: f64 = (0..m).filter(|&i| lp.head[i] >= n + m).map(|i| lp.xb[i] * cost1[lp.head[i]]).sum();
        lp.rep.phase1_pivots = pivots;
        if st1 != Status::Optimal || obj1 > 1e-7 {
            status = if st1 == Status::IterationLimit { Status::IterationLimit } else { Status::Infeasible };
        }
    }
    lp.rep.warm = warmed;
    if status == Status::Optimal {
        // phase two: the artificials may not come back in (columns from n + m on are left out)
        let st2 = lp.run(&cost2, &b, n + m, true, &mut pivots);
        status = st2;
    }
    // the final basis with the true sides
    lp.reinvert(&b_true);
    // (stage 4) a basis the true sides leave a little infeasible is still dual feasible: the dual
    // simplex takes it to the true sides' optimum, and phase two prices what that lets in
    if status == Status::Optimal && repair() {
        let xmax = lp.xb.iter().fold(0.0f64, |a, v| a.max(v.abs())).max(1e-300);
        if lp.xb.iter().zip(&b_true).any(|(&v, bi)| v < -(1e-9 + 1e-13 * xmax + 1e-8 * bi.abs())) {
            lp.lost = false;
            let before = pivots;
            let st = lp.dual(&cost2, &b_true, n + m, &mut pivots);
            if st == Status::Optimal && !lp.lost {
                status = lp.run(&cost2, &b_true, n + m, true, &mut pivots);
                lp.reinvert(&b_true);
            }
            lp.rep.dual_pivots += pivots - before;
        }
    }
    let mut x = vec![0.0; n];
    let mut neg: f64 = 0.0;
    for i in 0..m {
        let j = lp.head[i];
        if j < n {
            x[j] = lp.xb[i] * cs[j];
            if x[j] < 0.0 {
                neg = neg.max(-x[j]);
                x[j] = 0.0;
            }
        }
    }
    // duals with the phase-two costs
    let cb: Vec<f64> = lp.head.iter().map(|&j| cost2[j]).collect();
    let y = lp.btran(&cb);
    let prices: Vec<f64> = (0..mg).map(|i| y[i] * rs[i]).collect();
    let rents: Vec<f64> = (0..ms).map(|k| -y[mg + k] * rs[mg + k]).collect();
    let objective: f64 = (0..n).map(|j| p.cost[j] * x[j]).sum();
    // what the true sides leave short: each good's net output against its demand
    let mut net = vec![0.0; mg];
    for j in 0..n {
        if x[j] != 0.0 {
            for &(i, a) in &p.cols[j] {
                net[i] += a * x[j];
            }
        }
    }
    let mut short: f64 = 0.0;
    for i in 0..mg {
        let gap = p.demand[i] - net[i];
        if gap > 0.0 {
            short = short.max(gap / p.demand[i].max(1.0));
        }
    }
    lp.rep.short = short;
    lp.rep.basis = lp.head.iter().map(|&j| if j < n { BasisCol::Col(j) } else if j < n + m { BasisCol::Logical(j - n) } else { BasisCol::Logical(arts[j - n - m]) }).collect();
    // (the final basis with the true sides, and what it leaves short, are checked too: a programme
    // can end "optimal" on a basis whose feasibility rounding has already taken)
    // (stage 4: a demand short by a part in a hundred thousand is rounding in the net of large flows, not a
    // lost basis: stage 1's whole menu on the island's basket ends optimal three times over short by 9e-6
    // and was thrown away at the old bound of a part in a million)
    lp.rep.lost = lp.lost || short > 1e-4;
    lp.rep.negative = neg;
    if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
        eprintln!("attempt at {perturb:.0e}: {status:?}, lost {} (in the run {}), short {short:.1e}, most negative {neg:.1e}, {pivots} pivots", lp.rep.lost, lp.lost);
    }
    let rep = lp.rep.clone();
    // the answer read against the problem as given (lp::check): Optimal only if it passes
    let check = if status == Status::Optimal { crate::lp::check(p, &x, &prices, &rents) } else { crate::lp::Check::default() };
    let status = if status == Status::Optimal && !check.passes() { Status::NotOptimal } else { status };
    (Solution { status, x, objective, prices, rents, pivots, secs: t0.elapsed().as_secs_f64(), check }, rep)
}

/// A menu's programme as stage 1's `solve::activity` builds it (the same presolve), for either
/// solver: the problem, the goods kept (by the menu's index), the rows kept, the capped sites.
pub fn menu_problem(m: &crate::Menu, allowed: &[bool], demand: &[f64]) -> (Problem, Vec<usize>, Vec<usize>, Vec<usize>) {
    use crate::solve::{recursion, Joint};
    let ng = m.goods.len();
    let mut keep_row = allowed.to_vec();
    let rent = vec![0.0; m.sites.len()];
    let pr = recursion(m, allowed, Joint::Whole, &rent, 20_000);
    let makeable: Vec<bool> = pr.p.iter().map(|x| x.is_finite()).collect();
    for (ri, r) in m.rows.iter().enumerate() {
        if keep_row[ri] && r.ins.iter().any(|x| !makeable[x.0]) {
            keep_row[ri] = false;
        }
    }
    let mut need: Vec<bool> = demand.iter().map(|&q| q > 0.0).collect();
    loop {
        let mut changed = false;
        for (ri, r) in m.rows.iter().enumerate() {
            if keep_row[ri] && r.outs.iter().any(|o| need[o.0]) {
                for &(g, _) in &r.ins {
                    if !need[g] {
                        need[g] = true;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    for (ri, r) in m.rows.iter().enumerate() {
        if keep_row[ri] && !r.outs.iter().any(|o| need[o.0]) {
            keep_row[ri] = false;
        }
    }
    let goods: Vec<usize> = (0..ng).filter(|&g| need[g]).collect();
    let mut gmap = vec![usize::MAX; ng];
    for (k, &g) in goods.iter().enumerate() {
        gmap[g] = k;
    }
    let rows: Vec<usize> = (0..m.rows.len()).filter(|&i| keep_row[i]).collect();
    let capped: Vec<usize> = (0..m.sites.len()).filter(|&s| m.sites[s].cap.is_some()).collect();
    let mut site_row = vec![usize::MAX; m.sites.len()];
    for (k, &s) in capped.iter().enumerate() {
        site_row[s] = k;
    }
    let mut cols = Vec::new();
    let mut site_cols = Vec::new();
    let mut cost = Vec::new();
    for &ri in &rows {
        let r = &m.rows[ri];
        let mut c: Vec<(usize, f64)> = r.outs.iter().filter(|o| gmap[o.0] != usize::MAX).map(|&(g, q)| (gmap[g], q)).collect();
        for &(g, q) in &r.ins {
            c.push((gmap[g], -q));
        }
        c.sort_by_key(|x| x.0);
        let mut merged: Vec<(usize, f64)> = Vec::new();
        for (g, q) in c {
            match merged.last_mut() {
                Some(l) if l.0 == g => l.1 += q,
                _ => merged.push((g, q)),
            }
        }
        merged.retain(|x| x.1 != 0.0);
        cols.push(merged);
        site_cols.push(r.sites.iter().filter(|x| site_row[x.0] != usize::MAX).map(|&(s, q)| (site_row[s], q)).collect());
        cost.push(r.hours());
    }
    let cap: Vec<f64> = capped.iter().map(|&s| m.sites[s].cap.unwrap()).collect();
    let dem: Vec<f64> = goods.iter().map(|&g| demand[g]).collect();
    (Problem { cols, site_cols, cost, demand: dem, cap }, goods, rows, capped)
}

struct Lp {
    m: usize,
    n: usize,
    mg: usize,
    start: Vec<usize>,
    ridx: Vec<u32>,
    val: Vec<f64>,
    head: Vec<usize>,
    sigma: Vec<f64>,
    etas: Vec<Eta>,
    xb: Vec<f64>,
    is_basic: Vec<bool>,
    rep: Report,
    max_pivots: usize,
    lost: bool,
}

impl Lp {
    fn col(&self, j: usize) -> (&[u32], &[f64]) {
        (&self.ridx[self.start[j]..self.start[j + 1]], &self.val[self.start[j]..self.start[j + 1]])
    }

    fn is_logical(&self, j: usize) -> Option<usize> {
        if j >= self.n { Some(self.ridx[self.start[j]] as usize) } else { None }
    }

    /// B⁻¹ a, for a column given sparse.
    fn ftran_col(&self, j: usize) -> Vec<f64> {
        let mut w = vec![0.0; self.m];
        let (ri, va) = self.col(j);
        for (&i, &a) in ri.iter().zip(va) {
            w[i as usize] = a * self.sigma[i as usize];
        }
        self.apply_etas(&mut w);
        w
    }

    fn apply_etas(&self, w: &mut [f64]) {
        for e in &self.etas {
            let wr = w[e.r];
            if wr == 0.0 {
                continue;
            }
            let t = wr / e.pivot;
            w[e.r] = t;
            for (&i, &v) in e.idx.iter().zip(&e.val) {
                w[i as usize] -= v * t;
            }
        }
    }

    /// cᵀ B⁻¹.
    fn btran(&self, c: &[f64]) -> Vec<f64> {
        let mut z = c.to_vec();
        for e in self.etas.iter().rev() {
            let mut s = z[e.r];
            for (&i, &v) in e.idx.iter().zip(&e.val) {
                s -= v * z[i as usize];
            }
            z[e.r] = s / e.pivot;
        }
        for i in 0..self.m {
            z[i] *= self.sigma[i];
        }
        z
    }

    fn push_eta(&mut self, r: usize, w: &[f64]) {
        let mut idx = Vec::new();
        let mut val = Vec::new();
        for (i, &v) in w.iter().enumerate() {
            if i != r && v != 0.0 {
                idx.push(i as u32);
                val.push(v);
            }
        }
        self.etas.push(Eta { r, pivot: w[r], idx, val });
    }

    /// Form the basis's inverse afresh from its columns, and the basic variables' values for `b`.
    fn reinvert(&mut self, b: &[f64]) {
        self.rep.reinversions += 1;
        self.etas.clear();
        let m = self.m;
        let mut claimed = vec![false; m];
        let mut new_head = vec![usize::MAX; m];
        // the starting diagonal: each row's own surplus or slack, unless another logical of the row
        // claims it (an artificial)
        self.sigma = (0..m).map(|i| if i < self.mg { -1.0 } else { 1.0 }).collect();
        let mut rest: Vec<usize> = Vec::new();
        for &j in &self.head {
            match self.is_logical(j) {
                Some(i) if !claimed[i] => {
                    claimed[i] = true;
                    new_head[i] = j;
                    self.sigma[i] = self.val[self.start[j]];
                }
                _ => rest.push(j),
            }
        }
        // the structural columns, the sparsest first, each pivoted on its largest entry among the rows
        // not yet claimed
        rest.sort_by_key(|&j| (self.start[j + 1] - self.start[j], j));
        let mut dropped = Vec::new();
        for &j in &rest {
            let w = self.ftran_col(j);
            let mut best = (0.0f64, usize::MAX);
            let mut all = 0.0f64;
            for (i, &v) in w.iter().enumerate() {
                all = all.max(v.abs());
                if !claimed[i] && v.abs() > best.0 {
                    best = (v.abs(), i);
                }
            }
            if best.1 == usize::MAX || best.0 < 1e-12 * all {
                dropped.push(j);
                continue;
            }
            let r = best.1;
            claimed[r] = true;
            new_head[r] = j;
            self.push_eta(r, &w);
        }
        // a row left unclaimed takes its own logical (a singular basis repaired)
        for i in 0..m {
            if new_head[i] == usize::MAX {
                new_head[i] = self.n + i;
            }
        }
        self.rep.dropped += dropped.len();
        self.head = new_head;
        for v in self.is_basic.iter_mut() {
            *v = false;
        }
        for &j in &self.head {
            self.is_basic[j] = true;
        }
        let mut x = b.to_vec();
        for i in 0..m {
            x[i] *= self.sigma[i];
        }
        self.apply_etas(&mut x);
        self.xb = x;
        // lost: a basic variable below nought by more than a part in a million of the largest (the
        // simplex has lost its feasibility to rounding, and pivoting on only makes it worse)
        let xmax = self.xb.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        if self.xb.iter().any(|&v| v < -1e-6 * xmax) {
            self.lost = true;
        }
        if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
            // the residual of B x_B = b, and the most negative basic variable
            let mut r = b.to_vec();
            for (i, &j) in self.head.iter().enumerate() {
                let (ri, va) = self.col(j);
                for (&k, &a) in ri.iter().zip(va) {
                    r[k as usize] -= a * self.xb[i];
                }
            }
            let res = r.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            let bmax = b.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            let neg = self.xb.iter().fold(0.0f64, |a, v| a.min(*v));
            eprintln!("reinvert {}: residual {res:.2e} of {bmax:.2e}, most negative {neg:.2e}, {} etas", self.rep.reinversions, self.etas.len());
        }
        let nz: usize = self.etas.iter().map(|e| e.idx.len() + 1).sum();
        self.rep.eta_nz = self.rep.eta_nz.max(nz);
    }

    /// Simplex iterations with costs `c` over the columns below `limit`, until no column prices out.
    fn run(&mut self, c: &[f64], b: &[f64], limit: usize, phase2: bool, pivots: &mut usize) -> Status {
        let max_pivots = self.max_pivots;
        let mut since = 0usize;
        let mut stall = 0usize;
        let mut last_obj = f64::INFINITY;
        let mut skip = vec![false; self.is_basic.len()];
        let mut skipped = 0usize;
        let cmax = c[..limit].iter().fold(0.0f64, |a, v| a.max(v.abs())).max(1e-300);
        loop {
            if *pivots >= max_pivots {
                return Status::IterationLimit;
            }
            let cb: Vec<f64> = self.head.iter().map(|&j| c[j]).collect();
            let obj: f64 = cb.iter().zip(&self.xb).map(|(a, b)| a * b).sum();
            if obj < last_obj - 1e-12 * last_obj.abs().max(1.0) {
                last_obj = obj;
                stall = 0;
            } else {
                stall += 1;
            }
            let bland = stall > 200;
            // a long stall at a vertex is rounding in the reduced costs: the tolerance is relaxed tenfold
            // for each two thousand pivots without progress, to a part in a million at most
            let tol_d = (TOL_D * 10f64.powi((stall / 2000) as i32)).min(1e-6);
            let y = self.btran(&cb);
            // pricing: the column with the most negative reduced cost (Bland: the first negative)
            let (start, ridx, val, is_basic) = (&self.start, &self.ridx, &self.val, &self.is_basic);
            // each column priced against its own cost and the worth of what it touches, so that a row
            // whose costs are a millionth of another's is priced as finely (the tolerance relative)
            let price = |j: usize| -> f64 {
                let mut d = c[j];
                let mut mag = c[j].abs();
                for k in start[j]..start[j + 1] {
                    let t = y[ridx[k] as usize] * val[k];
                    d -= t;
                    mag += t.abs();
                }
                // (a floor of a part in 1e14 of the dearest cost, so that a free column whose price is
                // rounding is not taken for a bargain)
                let mag = mag + 1e-14 * cmax;
                if d < -tol_d * mag { d / mag } else { 0.0 }
            };
            let skip_now = &skip;
            let entering = if bland {
                (0..limit).find(|&j| !is_basic[j] && !skip_now[j] && price(j) < 0.0)
            } else {
                let best = (0..limit)
                    .into_par_iter()
                    .with_min_len(2048)
                    .filter(|&j| !is_basic[j] && !skip_now[j])
                    .map(|j| (price(j), j))
                    .filter(|x| x.0 < 0.0)
                    .reduce(|| (0.0, usize::MAX), |a, b| if b.1 == usize::MAX || (a.1 != usize::MAX && (a.0 < b.0 || (a.0 == b.0 && a.1 < b.1))) { a } else { b });
                if best.1 == usize::MAX { None } else { Some(best.1) }
            };
            let Some(q) = entering else { return Status::Optimal };
            let w = self.ftran_col(q);
            // Harris's ratio test; in phase two an artificial left in the basis at nought leaves as
            // soon as the entering column touches its row, either way
            let ptol = PIVOT_TOL;
            let art = |j: usize| j >= self.n + self.m;
            let mut theta_max = f64::INFINITY;
            for i in 0..self.m {
                let a = w[i];
                if a > ptol {
                    theta_max = theta_max.min((self.xb[i].max(0.0) + TOL_P) / a);
                } else if phase2 && art(self.head[i]) && a < -ptol {
                    theta_max = theta_max.min((self.xb[i].max(0.0) + TOL_P) / -a);
                }
            }
            if theta_max == f64::INFINITY {
                // a column whose every entry in the basis's terms is below the pivots' tolerance or
                // negative. With every cost at least nought no ray can lower the objective, so its
                // negative reduced cost is rounding (a free good's or a disposal's price a hair below
                // nought): the column waits out this factorisation. Only a programme with a negative
                // cost could be unbounded.
                let any_negative_cost = c[..limit].iter().any(|&v| v < 0.0);
                if !any_negative_cost && skipped < 100_000 {
                    skip[q] = true;
                    skipped += 1;
                    continue;
                }
                if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
                    let cbw: f64 = (0..self.m).map(|i| c[self.head[i]] * w[i]).sum();
                    let negc = (0..c.len()).filter(|&j| c[j] < 0.0).count();
                    eprintln!("ray: column {q} (of {} structural), cost {:.3e}, c_B.w {cbw:.3e}, {} entries, negative costs {negc}, phase2 {phase2}", self.n, c[q], self.start[q + 1] - self.start[q]);
                }
                return Status::Unbounded;
            }
            let mut r = usize::MAX;
            if bland {
                // Bland's rule whole: the least ratio, and among ties the variable of least index
                let mut least = f64::INFINITY;
                for i in 0..self.m {
                    let a = if w[i] > ptol { w[i] } else if phase2 && art(self.head[i]) && w[i] < -ptol { -w[i] } else { continue };
                    least = least.min(self.xb[i].max(0.0) / a);
                }
                for i in 0..self.m {
                    let a = if w[i] > ptol { w[i] } else if phase2 && art(self.head[i]) && w[i] < -ptol { -w[i] } else { continue };
                    if self.xb[i].max(0.0) / a <= least * (1.0 + 1e-12) && (r == usize::MAX || self.head[i] < self.head[r]) {
                        r = i;
                    }
                }
            } else {
                let mut best_a = 0.0;
                for i in 0..self.m {
                    let a = if w[i] > ptol { w[i] } else if phase2 && art(self.head[i]) && w[i] < -ptol { -w[i] } else { continue };
                    let ratio = self.xb[i].max(0.0) / a;
                    if ratio <= theta_max && a > best_a {
                        best_a = a;
                        r = i;
                    }
                }
            }
            // the entering column's level: where the leaving variable reaches nought (an artificial
            // leaving on a negative entry leaves at once, the entering column at nought)
            let theta = if w[r] > 0.0 { self.xb[r].max(0.0) / w[r] } else { 0.0 };
            for i in 0..self.m {
                if w[i] != 0.0 {
                    self.xb[i] -= theta * w[i];
                }
            }
            self.xb[r] = theta;
            self.is_basic[self.head[r]] = false;
            self.is_basic[q] = true;
            self.head[r] = q;
            self.push_eta(r, &w);
            *pivots += 1;
            since += 1;
            if since >= REINVERT {
                self.reinvert(b);
                if self.lost {
                    // (stage 4) feasibility lost to rounding is won back by the dual simplex, and the
                    // primal goes on from there; only if that fails does the solve stop
                    if !repair() {
                        return Status::IterationLimit;
                    }
                    self.lost = false;
                    if self.dual(c, b, limit, pivots) != Status::Optimal || self.lost {
                        self.lost = true;
                        return Status::IterationLimit;
                    }
                    self.rep.repairs += 1;
                }
                since = 0;
                skip.iter_mut().for_each(|s| *s = false);
            }
        }
    }
}

// ------------------------------------------------------------------- a warm start (stage 4, `bench`)

/// Whether a feasibility lost to rounding is won back by the dual simplex (stage 4); `MATTER_NO_REPAIR`
/// set turns it off, to measure what it changes.
fn repair() -> bool {
    std::env::var("MATTER_NO_REPAIR").is_err()
}

/// A column of a basis carried from one solve to the next: a structural column by the problem's index,
/// or the logical column of a constraint (a good's surplus, a site's slack) by the constraint's row, the
/// goods' rows first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BasisCol {
    Col(usize),
    Logical(usize),
}

/// As `solve`, starting from a basis an earlier solve of a problem of the same shape ended on (its
/// `Report::basis`, the columns mapped to this problem's indices by the caller). A year's programme
/// differs from the last in its sides (the demand, the sites' capacities) and keeps its costs, so last
/// year's basis is still dual feasible and the dual simplex brings it back to feasibility; phase two
/// then prices any column that has come in. If the dual simplex fails the solve starts cold, and
/// `Report::warm` says which happened.
pub fn solve_warm(p: &Problem, basis: &[BasisCol], max_pivots: Option<usize>) -> (Solution, Report) {
    let mut out = attempt(p, max_pivots, 1e-9, Some(basis));
    if out.1.lost && out.0.status == Status::Optimal {
        out.0.status = Status::IterationLimit;
    }
    out
}

impl Lp {
    /// The dual simplex with costs `c` over the columns below `limit`, from a basis whose reduced costs
    /// are (about) nought or more: the most negative basic variable leaves, and the column that keeps
    /// the reduced costs at nought or more enters (the least d_j / -alpha_j, the largest |alpha_j| among
    /// ties, then the lowest index, so the answer is the same whatever the threads). Optimal is
    /// returned once every basic variable is at nought or more; Infeasible if a row has no column to
    /// enter.
    fn dual(&mut self, c: &[f64], b: &[f64], limit: usize, pivots: &mut usize) -> Status {
        let mut since = 0usize;
        loop {
            if *pivots >= self.max_pivots {
                return Status::IterationLimit;
            }
            let xmax = self.xb.iter().fold(0.0f64, |a, v| a.max(v.abs())).max(1e-300);
            let mut r = usize::MAX;
            // (a tolerance nearly absolute on the scaled problem: a basic variable a part in 1e11 of the
            // largest below nought can be a column of large scale far below nought once unscaled)
            let mut worst = 0.0;
            for i in 0..self.m {
                let tol = 1e-9 + 1e-13 * xmax + 1e-8 * b[i].abs();
                if self.xb[i] < -tol && self.xb[i] < worst {
                    worst = self.xb[i];
                    r = i;
                }
            }
            if r == usize::MAX {
                return Status::Optimal;
            }
            let mut er = vec![0.0; self.m];
            er[r] = 1.0;
            let rho = self.btran(&er);
            let cb: Vec<f64> = self.head.iter().map(|&j| c[j]).collect();
            let y = self.btran(&cb);
            let (start, ridx, val, is_basic) = (&self.start, &self.ridx, &self.val, &self.is_basic);
            let best = (0..limit)
                .into_par_iter()
                .with_min_len(2048)
                .filter(|&j| !is_basic[j])
                .filter_map(|j| {
                    let (mut alpha, mut d, mut mag) = (0.0, c[j], 0.0f64);
                    for k in start[j]..start[j + 1] {
                        let i = ridx[k] as usize;
                        alpha += rho[i] * val[k];
                        d -= y[i] * val[k];
                        mag = mag.max(val[k].abs());
                    }
                    (alpha < -PIVOT_TOL * mag.max(1.0)).then(|| (d.max(0.0) / -alpha, -alpha, j))
                })
                .reduce(|| (f64::INFINITY, 0.0, usize::MAX), |a, b| {
                    if b.2 == usize::MAX {
                        return a;
                    }
                    if a.2 == usize::MAX {
                        return b;
                    }
                    let ord = a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1)).then(a.2.cmp(&b.2));
                    if ord == std::cmp::Ordering::Greater { b } else { a }
                });
            let q = best.2;
            if q == usize::MAX {
                return Status::Infeasible;
            }
            let w = self.ftran_col(q);
            if w[r].abs() < 1e-14 {
                return Status::IterationLimit;
            }
            let theta = self.xb[r] / w[r];
            for i in 0..self.m {
                if w[i] != 0.0 {
                    self.xb[i] -= theta * w[i];
                }
            }
            self.xb[r] = theta;
            self.is_basic[self.head[r]] = false;
            self.is_basic[q] = true;
            self.head[r] = q;
            self.push_eta(r, &w);
            *pivots += 1;
            since += 1;
            if since >= REINVERT {
                self.reinvert(b);
                self.lost = false;
                since = 0;
            }
        }
    }
}
