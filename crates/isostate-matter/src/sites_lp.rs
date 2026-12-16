//! Stage 2s: a sparse revised simplex for the spatial programme. Stage 1's
//! simplex (`lp.rs`) keeps the whole tableau, goods by rows, which is fine for a
//! menu of a few thousand and too much for one laid over fifty sites (some ten
//! thousand constraints by fifty thousand columns: four gigabytes of tableau).
//! This one keeps only the matrix's non-zeros and the basis as LU factors
//! (Gaussian elimination in Markowitz's order with a threshold, `Factor`), with
//! each pivot since as an elementary matrix (the product form), formed afresh
//! every so many pivots (`REINVERT`).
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
//! again with the true sides, cleared by the dual simplex to what `lp::check`
//! allows, and the answer read by the check.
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

/// The least pivot of a simplex step, as a share of the largest entry of the entering column in the basis's
/// terms: below it the column waits for the next factorisation.
const REL_PIVOT: f64 = 1e-11;

/// One elementary matrix: the pivot row and the entering column as the basis before it saw it.
struct Eta {
    r: usize,
    pivot: f64,
    idx: Vec<u32>,
    val: Vec<f64>,
}

/// The least share of its column's largest entry a pivot of the factorisation may have (Markowitz's
/// threshold: the multipliers are at most ten, so rounding cannot grow much from one elimination to the next).
pub const THRESHOLD: f64 = 0.1;

/// The basis as factors, P B Q = L U, from Gaussian elimination (`Lp::factor`). Elimination t pivots on
/// row `row[t]`, and the basis's column it pivots on stands at position `row[t]` too (the positions are
/// renumbered so), so a solve's answer is read by position as the old product form's was.
#[derive(Default)]
struct Factor {
    row: Vec<u32>,
    piv: Vec<f64>,
    /// the multipliers of elimination t: row i less l times the pivot row
    l_start: Vec<usize>,
    l_idx: Vec<u32>,
    l_val: Vec<f64>,
    /// the pivot row's other entries at elimination t, by position
    u_start: Vec<usize>,
    u_idx: Vec<u32>,
    u_val: Vec<f64>,
    /// the least pivot met, as a share of its column's largest entry before elimination
    least: f64,
}

impl Factor {
    fn nonzeros(&self) -> usize {
        self.piv.len() + self.l_idx.len() + self.u_idx.len()
    }

    /// B⁻¹ x in place: x by rows in, by positions out.
    fn ftran(&self, x: &mut [f64]) {
        for t in 0..self.row.len() {
            let xr = x[self.row[t] as usize];
            if xr != 0.0 {
                for k in self.l_start[t]..self.l_start[t + 1] {
                    x[self.l_idx[k] as usize] -= self.l_val[k] * xr;
                }
            }
        }
        for t in (0..self.row.len()).rev() {
            let r = self.row[t] as usize;
            let mut s = x[r];
            for k in self.u_start[t]..self.u_start[t + 1] {
                s -= self.u_val[k] * x[self.u_idx[k] as usize];
            }
            x[r] = s / self.piv[t];
        }
    }

    /// B⁻ᵀ x in place: x by positions in, by rows out.
    fn btran(&self, x: &mut [f64]) {
        for t in 0..self.row.len() {
            let r = self.row[t] as usize;
            let v = x[r] / self.piv[t];
            x[r] = v;
            if v != 0.0 {
                for k in self.u_start[t]..self.u_start[t + 1] {
                    x[self.u_idx[k] as usize] -= self.u_val[k] * v;
                }
            }
        }
        for t in (0..self.row.len()).rev() {
            let r = self.row[t] as usize;
            let mut s = x[r];
            for k in self.l_start[t]..self.l_start[t + 1] {
                s -= self.l_val[k] * x[self.l_idx[k] as usize];
            }
            x[r] = s;
        }
    }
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
    /// Whether the simplex lost its feasibility to rounding.
    pub lost: bool,
    /// Cold restarts, and columns dropped in attempts other than the one returned.
    pub retries: usize,
    pub retry_dropped: usize,
    /// The final basis, to start next year's solve from (`solve_warm`), and what a warm start did:
    /// whether it was taken (the basis given was used and phase one skipped) and the dual simplex's
    /// pivots that brought it back to feasibility (stage 4, `bench`).
    pub basis: Vec<BasisCol>,
    pub warm: bool,
    pub dual_pivots: usize,
    /// Times the dual simplex won back a feasibility lost to rounding in the middle of a solve.
    pub repairs: usize,
    /// The largest residual of B x_B = b after a factorisation and its refinement, as a share of the
    /// largest side.
    pub residual: f64,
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
    let mut retry_dropped = 0;
    let mut out = attempt(p, max_pivots, 1e-9, None);
    for perturb in [1e-7, 1e-5] {
        // A repaired basis may pass the final check even though a reinversion had to
        // replace a dependent column. Try for a basis that kept them all. Preserve
        // the checked optimum if the new attempt fails or needs as many repairs.
        // A caller with a pivot budget only retries a lost solve, as before.
        let repaired = max_pivots.is_none() && out.0.status == Status::Optimal && out.1.dropped > 0;
        if !out.1.lost && !repaired {
            break;
        }
        tries += 1;
        let mut next = attempt(p, max_pivots, perturb, None);
        if out.1.lost || (next.0.status == Status::Optimal && next.1.dropped < out.1.dropped) {
            std::mem::swap(&mut out, &mut next);
        }
        out.0.secs += next.0.secs;
        retry_dropped += next.1.dropped;
    }
    out.1.retries = tries;
    out.1.retry_dropped = retry_dropped;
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
    if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
        let dmax = p.demand.iter().fold(0.0f64, |a, &v| a.max(v));
        let sides: Vec<f64> = (0..mg).filter(|&i| p.demand[i] > 0.0).map(|i| p.demand[i] * rs[i]).collect();
        eprintln!("the whole demand {whole:.3e}, the largest {dmax:.3e}; scaled sides {:.2e} to {:.2e}; row scales {:.2e} to {:.2e}", sides.iter().fold(f64::INFINITY, |a, &v| a.min(v)), sides.iter().fold(0.0f64, |a, &v| a.max(v)),
            rs[..mg].iter().fold(f64::INFINITY, |a, &v| a.min(v)), rs[..mg].iter().fold(0.0f64, |a, &v| a.max(v)));
    }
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
    let mut lp = Lp { m, n, mg, start, ridx, val, head, lu: Factor::default(), vtol: None, rs: rs.clone(), etas: Vec::new(), xb: vec![0.0; m], is_basic: vec![false; ntot], rep: Report::default(), max_pivots: max_pivots.unwrap_or(50 * (m + n) + 10_000), lost: false };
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
    // simplex takes it to the true sides' optimum, and phase two prices what that lets in. Each basic
    // variable is held to a hundredth of what lp::check allows it, read in the problem's own units (a
    // good's shortfall against its throughput, a site's use over its capacity, an activity below nought
    // against the largest), so that what the perturbation leaves is cleared wherever the check would see it,
    // and rounding in a row of large flows is not chased.
    if status == Status::Optimal && repair() {
        for _ in 0..3 {
            let tol = lp.check_tolerances(p, &rs, &cs);
            let over = (0..m).filter(|&i| lp.xb[i] < -tol[lp.head[i]]).count();
            if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
                let least = lp.xb.iter().fold(0.0f64, |a, v| a.min(*v));
                eprintln!("the true sides: {over} basic variables below their tolerance, the least {least:.2e}");
            }
            if over == 0 {
                break;
            }
            lp.vtol = Some(tol);
            lp.lost = false;
            let before = pivots;
            let st = lp.dual(&cost2, &b_true, n + m, &mut pivots);
            if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
                eprintln!("the true sides' repair: the dual simplex {st:?}, lost {}, {} pivots", lp.lost, pivots - before);
            }
            if st == Status::Optimal && !lp.lost {
                status = lp.run(&cost2, &b_true, n + m, true, &mut pivots);
                lp.reinvert(&b_true);
            }
            if st == Status::Infeasible {
                // a basic variable below nought that no column can raise: with the true sides the programme
                // has no answer (the perturbation's deficits were what made it feasible). Played area 22's
                // basket of 2000 and 2050 asks for more metal than its deposits give in a year.
                status = Status::Infeasible;
            }
            lp.vtol = None;
            lp.rep.dual_pivots += pivots - before;
            if status != Status::Optimal || st != Status::Optimal {
                break;
            }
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
    // the answer read against the problem as given (lp::check): Optimal only if it passes. An answer that
    // passes is not lost, whatever rounding the last factorisation saw on the way; an Optimal that fails is,
    // and solve_limited tries again with the ties broken harder. (Before the check, `short` stood for it: the
    // largest shortfall against a demand of at least one unit, which read a deficit of two units of a good
    // that flows by the thousand million as a lost basis.)
    let check = if status == Status::Optimal { crate::lp::check(p, &x, &prices, &rents) } else { crate::lp::Check::default() };
    lp.rep.lost = if status == Status::Optimal { !check.passes() } else { lp.lost };
    lp.rep.negative = neg;
    if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
        eprintln!("attempt at {perturb:.0e}: {status:?}, lost {} (in the run {}), short {short:.1e}, most negative {neg:.1e}, {pivots} pivots", lp.rep.lost, lp.lost);
    }
    let rep = lp.rep.clone();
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
    lu: Factor,
    /// while the true sides are cleared at the end, each column's tolerance below nought (scaled), from
    /// `check_tolerances`, which the dual simplex reads in place of its own
    vtol: Option<Vec<f64>>,
    /// the rows' scales, by which a row's dual is its good's price or its site's rent
    rs: Vec<f64>,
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

    /// B⁻¹ a, for a column given sparse.
    fn ftran_col(&self, j: usize) -> Vec<f64> {
        let mut w = vec![0.0; self.m];
        let (ri, va) = self.col(j);
        for (&i, &a) in ri.iter().zip(va) {
            w[i as usize] = a;
        }
        self.lu.ftran(&mut w);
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
        self.lu.btran(&mut z);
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
        self.factor();
        for v in self.is_basic.iter_mut() {
            *v = false;
        }
        for &j in &self.head {
            self.is_basic[j] = true;
        }
        let mut x = b.to_vec();
        self.lu.ftran(&mut x);
        // iterative refinement: the residual of B x_B = b solved for and added, while it shrinks
        let bmax = b.iter().fold(0.0f64, |a, v| a.max(v.abs())).max(1e-300);
        let mut res = self.residual(b, &x);
        for _ in 0..3 {
            let size = res.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            if size <= 1e-15 * bmax {
                break;
            }
            let mut dx = res.clone();
            self.lu.ftran(&mut dx);
            let tried: Vec<f64> = x.iter().zip(&dx).map(|(a, d)| a + d).collect();
            let r2 = self.residual(b, &tried);
            if r2.iter().fold(0.0f64, |a, v| a.max(v.abs())) >= size {
                break;
            }
            x = tried;
            res = r2;
        }
        self.rep.residual = self.rep.residual.max(res.iter().fold(0.0f64, |a, v| a.max(v.abs())) / bmax);
        self.xb = x;
        // lost: a basic variable below nought by more than a part in a million of the largest (the
        // simplex has lost its feasibility to rounding, and pivoting on only makes it worse)
        let xmax = self.xb.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        if self.xb.iter().any(|&v| v < -1e-6 * xmax) {
            self.lost = true;
        }
        if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
            // the residual of B x_B = b, and the most negative basic variable
            let r = self.residual(b, &self.xb);
            let res = r.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            let neg = self.xb.iter().fold(0.0f64, |a, v| a.min(*v));
            eprintln!("reinvert {}: residual {res:.2e} of {bmax:.2e}, most negative {neg:.2e}, factors {} non-zeros, {} dropped, least pivot {:.1e} of its column",
                self.rep.reinversions, self.lu.nonzeros(), self.rep.dropped, self.lu.least);
        }
        self.rep.eta_nz = self.rep.eta_nz.max(self.lu.nonzeros());
    }

    /// Each column's tolerance below nought, scaled, at a hundredth of what lp::check allows the answer the
    /// current basis gives: a good's surplus its shortfall against its throughput (at least a millionth of the
    /// largest good's), a site's slack its use over its capacity, an activity its level below nought against
    /// the largest activity and what putting it at nought moves in each good's and site's books. (An
    /// artificial is held as its good's surplus.)
    fn check_tolerances(&self, p: &Problem, rs: &[f64], cs: &[f64]) -> Vec<f64> {
        let (n, mg, m) = (self.n, self.mg, self.m);
        let mut x = vec![0.0; n];
        for i in 0..m {
            if self.head[i] < n {
                x[self.head[i]] = self.xb[i] * cs[self.head[i]];
            }
        }
        let xmax = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        let mut thru: Vec<f64> = p.demand.iter().map(|d| d.abs()).collect();
        for (j, &xj) in x.iter().enumerate() {
            if xj != 0.0 {
                for &(i, a) in &p.cols[j] {
                    thru[i] += (a * xj).abs();
                }
            }
        }
        let floor = 1e-6 * thru.iter().fold(0.0f64, |a, &v| a.max(v));
        let share = 1e-2 * crate::lp::CHECK_PRIMAL;
        let mut tol = vec![0.0; self.is_basic.len()];
        // (an activity is put at nought where it ends below: so its tolerance is also what that moves in any
        // good's or site's books, held to the same hundredth of each one's own)
        for j in 0..n {
            let mut t = share * xmax;
            for &(g, a) in &p.cols[j] {
                t = t.min(share * thru[g].max(floor) / a.abs());
            }
            for &(k, a) in &p.site_cols[j] {
                if a != 0.0 {
                    t = t.min(share * p.cap[k].abs() / a.abs());
                }
            }
            tol[j] = t / cs[j];
        }
        for g in 0..mg {
            tol[n + g] = share * thru[g].max(floor) * rs[g];
        }
        for k in 0..m - mg {
            tol[n + mg + k] = share * p.cap[k].abs() * rs[mg + k];
        }
        for a in n + m..tol.len() {
            tol[a] = tol[n + self.ridx[self.start[a]] as usize];
        }
        for t in tol.iter_mut() {
            *t = t.max(1e-30);
        }
        tol
    }

    /// b - B x, by rows.
    fn residual(&self, b: &[f64], x: &[f64]) -> Vec<f64> {
        let mut r = b.to_vec();
        for (i, &j) in self.head.iter().enumerate() {
            if x[i] == 0.0 {
                continue;
            }
            let (ri, va) = self.col(j);
            for (&k, &a) in ri.iter().zip(va) {
                r[k as usize] -= a * x[i];
            }
        }
        r
    }

    /// The basis factorised afresh (`Factor`): Gaussian elimination on the basis's columns, each pivot chosen by
    /// Markowitz's rule (the entry whose row and column have fewest others, so the least fill) among the
    /// entries at least `THRESHOLD` of the largest left in their column (so that no multiplier exceeds
    /// 1 / THRESHOLD and rounding does not grow). Columns with one entry go first, then rows with one entry
    /// that passes the threshold, then the search. A column whose entries cancel to nothing is dependent on
    /// the others: it leaves the basis, and a row left without a pivot takes its own logical (a singular
    /// basis repaired). The positions are then renumbered so that the column pivoted on row r stands at
    /// position r.
    fn factor(&mut self) {
        let m = self.m;
        let mut colv: Vec<Vec<(u32, f64)>> = (0..m).map(|p| {
            let (ri, va) = self.col(self.head[p]);
            ri.iter().copied().zip(va.iter().copied()).collect()
        }).collect();
        let mut rowp: Vec<Vec<u32>> = vec![Vec::new(); m];
        for (p, c) in colv.iter().enumerate() {
            for &(i, _) in c {
                rowp[i as usize].push(p as u32);
            }
        }
        let absmax = |c: &[(u32, f64)]| c.iter().fold(0.0f64, |a, e| a.max(e.1.abs()));
        let orig: Vec<f64> = colv.iter().map(|c| absmax(c)).collect();
        let mut cmax = orig.clone();
        let mut col_done = vec![false; m];
        let mut row_done = vec![false; m];
        let mut f = Factor { row: Vec::with_capacity(m), piv: Vec::with_capacity(m), l_start: vec![0], u_start: vec![0], least: 1.0, ..Factor::default() };
        let mut piv_pos: Vec<u32> = Vec::with_capacity(m);
        let mut col_q: Vec<u32> = (0..m as u32).rev().filter(|&p| colv[p as usize].len() == 1).collect();
        let mut row_q: Vec<u32> = (0..m as u32).rev().filter(|&r| rowp[r as usize].len() == 1).collect();
        let mut act_cols: Vec<u32> = (0..m as u32).collect();
        let mut act_rows: Vec<u32> = (0..m as u32).collect();
        let mut scatter = vec![u32::MAX; m];
        let mut dropped: Vec<usize> = Vec::new();
        let mut lcol: Vec<(u32, f64)> = Vec::new();
        let mut gone: Vec<u32> = Vec::new();
        let mut done = 0usize;
        // a column's entries cancelled to below this share of its first largest are rounding
        let dependent = |p: usize, cmax: &[f64]| cmax[p] <= 1e-11 * orig[p];
        while done + dropped.len() < m {
            // the pivot: a column singleton, a row singleton that passes, or Markowitz's search
            let mut pick: Option<(usize, usize)> = None;
            while let Some(p) = col_q.pop() {
                let p = p as usize;
                if !col_done[p] && colv[p].len() == 1 {
                    if dependent(p, &cmax) {
                        break;
                    }
                    pick = Some((colv[p][0].0 as usize, p));
                    break;
                }
            }
            if pick.is_none() {
                while let Some(r) = row_q.pop() {
                    let r = r as usize;
                    if !row_done[r] && rowp[r].len() == 1 {
                        let p = rowp[r][0] as usize;
                        let v = colv[p].iter().find(|e| e.0 as usize == r).unwrap().1;
                        if v.abs() >= THRESHOLD * cmax[p] && !dependent(p, &cmax) {
                            pick = Some((r, p));
                            break;
                        }
                    }
                }
            }
            if pick.is_none() {
                act_cols.retain(|&p| !col_done[p as usize]);
                act_rows.retain(|&r| !row_done[r as usize]);
                // columns with nothing left, or with only rounding left, are dependent on the pivoted ones
                for &p in &act_cols {
                    let p = p as usize;
                    if colv[p].is_empty() || dependent(p, &cmax) {
                        for &(i, _) in &colv[p] {
                            let rp = &mut rowp[i as usize];
                            let k = rp.iter().position(|&q| q as usize == p).unwrap();
                            rp.swap_remove(k);
                        }
                        colv[p].clear();
                        col_done[p] = true;
                        dropped.push(p);
                    }
                }
                act_cols.retain(|&p| !col_done[p as usize]);
                if act_cols.is_empty() {
                    break;
                }
                // Markowitz's search over the columns and the rows with fewest entries (four of each)
                let mut cs: Vec<(usize, u32)> = act_cols.iter().map(|&p| (colv[p as usize].len(), p)).collect();
                let mut rs: Vec<(usize, u32)> = act_rows.iter().filter(|&&r| !rowp[r as usize].is_empty()).map(|&r| (rowp[r as usize].len(), r)).collect();
                let k = 4;
                if cs.len() > k {
                    cs.select_nth_unstable(k - 1);
                    cs.truncate(k);
                }
                if rs.len() > k {
                    rs.select_nth_unstable(k - 1);
                    rs.truncate(k);
                }
                cs.sort_unstable();
                rs.sort_unstable();
                // (cost, the entry's share of its column's largest, row, position): least cost, then largest share,
                // then the lowest indices
                let mut best: Option<(usize, f64, usize, usize)> = None;
                let consider = |cost: usize, share: f64, r: usize, p: usize, best: &mut Option<(usize, f64, usize, usize)>| {
                    let better = match *best {
                        None => true,
                        Some((c, s, br, bp)) => cost < c || (cost == c && (share > s || (share == s && (p, r) < (bp, br)))),
                    };
                    if better {
                        *best = Some((cost, share, r, p));
                    }
                };
                for &(cc, p) in &cs {
                    let p = p as usize;
                    for &(i, v) in &colv[p] {
                        let share = v.abs() / cmax[p];
                        if share >= THRESHOLD {
                            consider((rowp[i as usize].len() - 1) * (cc - 1), share, i as usize, p, &mut best);
                        }
                    }
                }
                for &(rc, r) in &rs {
                    let r = r as usize;
                    for &p in &rowp[r] {
                        let p = p as usize;
                        let v = colv[p].iter().find(|e| e.0 as usize == r).unwrap().1;
                        let share = v.abs() / cmax[p];
                        if share >= THRESHOLD {
                            consider((rc - 1) * (colv[p].len() - 1), share, r, p, &mut best);
                        }
                    }
                }
                let (_, _, r, p) = best.expect("a column's largest entry always passes the threshold");
                pick = Some((r, p));
            }
            let Some((r, p)) = pick else {
                // a column singleton gone to rounding: dependent
                continue;
            };
            // eliminate: the multipliers (L), the pivot row's other entries (U), and the update of the rest
            let v = colv[p].iter().find(|e| e.0 as usize == r).unwrap().1;
            f.least = f.least.min(v.abs() / orig[p].max(1e-300));
            lcol.clear();
            for &(i, a) in &colv[p] {
                let i = i as usize;
                let rp = &mut rowp[i];
                let k = rp.iter().position(|&q| q as usize == p).unwrap();
                rp.swap_remove(k);
                if i != r {
                    lcol.push((i as u32, a / v));
                }
            }
            colv[p].clear();
            col_done[p] = true;
            row_done[r] = true;
            f.row.push(r as u32);
            f.piv.push(v);
            piv_pos.push(p as u32);
            for &(i, l) in &lcol {
                f.l_idx.push(i);
                f.l_val.push(l);
            }
            f.l_start.push(f.l_idx.len());
            let urow = std::mem::take(&mut rowp[r]);
            for &k in &urow {
                let k = k as usize;
                let at = colv[k].iter().position(|e| e.0 as usize == r).unwrap();
                let u = colv[k].swap_remove(at).1;
                f.u_idx.push(k as u32);
                f.u_val.push(u);
                if !lcol.is_empty() {
                    for (s, &(i, _)) in colv[k].iter().enumerate() {
                        scatter[i as usize] = s as u32;
                    }
                    gone.clear();
                    for &(i, l) in &lcol {
                        let d = -l * u;
                        let s = scatter[i as usize];
                        if s != u32::MAX {
                            let e = &mut colv[k][s as usize];
                            let was = e.1;
                            e.1 += d;
                            // (an exact cancellation leaves rounding, not an entry)
                            if e.1.abs() <= 1e-14 * was.abs().max(d.abs()) {
                                gone.push(i);
                            }
                        } else {
                            scatter[i as usize] = colv[k].len() as u32;
                            colv[k].push((i, d));
                            rowp[i as usize].push(k as u32);
                        }
                    }
                    for &(i, _) in &colv[k] {
                        scatter[i as usize] = u32::MAX;
                    }
                    if !gone.is_empty() {
                        colv[k].retain(|e| !gone.contains(&e.0));
                        for &i in &gone {
                            let rp = &mut rowp[i as usize];
                            let q = rp.iter().position(|&q| q as usize == k).unwrap();
                            rp.swap_remove(q);
                            if rp.len() == 1 {
                                row_q.push(i);
                            }
                        }
                    }
                }
                cmax[k] = absmax(&colv[k]);
                if colv[k].len() == 1 {
                    col_q.push(k as u32);
                }
            }
            f.u_start.push(f.u_idx.len());
            for &(i, _) in &lcol {
                if rowp[i as usize].len() == 1 {
                    row_q.push(i);
                }
            }
            done += 1;
        }
        // the rows left without a pivot take their own logicals, in the dropped columns' places
        let free_rows: Vec<usize> = (0..m).filter(|&r| !row_done[r]).collect();
        dropped.sort_unstable();
        debug_assert_eq!(free_rows.len(), dropped.len());
        for (&r, &p) in free_rows.iter().zip(&dropped) {
            let j = self.n + r;
            self.head[p] = j;
            f.row.push(r as u32);
            f.piv.push(self.val[self.start[j]]);
            piv_pos.push(p as u32);
            f.l_start.push(f.l_idx.len());
            f.u_start.push(f.u_idx.len());
        }
        self.rep.dropped += dropped.len();
        // renumber: the column pivoted on row r to position r
        let mut to_row = vec![0u32; m];
        for (t, &p) in piv_pos.iter().enumerate() {
            to_row[p as usize] = f.row[t];
        }
        for k in f.u_idx.iter_mut() {
            *k = to_row[*k as usize];
        }
        let mut new_head = vec![usize::MAX; m];
        for p in 0..m {
            new_head[to_row[p] as usize] = self.head[p];
        }
        self.head = new_head;
        self.lu = f;
    }

    /// Simplex iterations with costs `c` over the columns below `limit`, until no column prices out.
    fn run(&mut self, c: &[f64], b: &[f64], limit: usize, phase2: bool, pivots: &mut usize) -> Status {
        let max_pivots = self.max_pivots;
        let mut since = 0usize;
        let mut stall = 0usize;
        let mut last_obj = f64::INFINITY;
        let mut skip = vec![false; self.is_basic.len()];
        let mut skipped = 0usize;
        // whether the columns set aside since the last pivot have had a fresh factorisation's look
        let mut looked = false;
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
            let (start, ridx, val, is_basic, rs, n, m) = (&self.start, &self.ridx, &self.val, &self.is_basic, &self.rs, self.n, self.m);
            let pmax = y.iter().zip(rs).fold(0.0f64, |a, (v, s)| a.max((v * s).abs()));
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
                // a good's surplus or a site's slack prices out when its row's price or rent is below nought;
                // relative to itself that is always all of it, so it is read as lp::check reads the sign,
                // against the largest price, with a thousandfold margin. (Without it two goods' surpluses
                // took turns in the basis for 790,000 pivots on played area 22 in 1950, each pricing the
                // other's row a hair below nought.)
                if j >= n && j < n + m && -d * rs[j - n] <= 1e-12 * pmax {
                    return 0.0;
                }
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
            let Some(q) = entering else {
                // columns set aside (a pivot that was rounding, or no pivot at all) are priced once more on a
                // fresh factorisation before the basis is called optimal: their profit may be real
                if skip.iter().any(|&s| s) && !looked {
                    self.reinvert(b);
                    skip.iter_mut().for_each(|s| *s = false);
                    since = 0;
                    looked = true;
                    continue;
                }
                return Status::Optimal;
            };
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
            // a pivot that is rounding against the rest of its column would make the basis singular, or nearly
            // (the factorisation then finds a column dependent on the others and drops it, and the basis so
            // repaired is far from feasible): the column waits out this factorisation instead
            let rel: f64 = std::env::var("MATTER_REL_PIVOT").ok().and_then(|v| v.parse().ok()).unwrap_or(REL_PIVOT);
            let wmax = w.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            if w[r].abs() < rel * wmax && skipped < 100_000 {
                skip[q] = true;
                skipped += 1;
                continue;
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
            if std::env::var("MATTER_PIVOT_TRACE").is_ok() {
                let wmax = w.iter().fold(0.0f64, |a, v| a.max(v.abs()));
                let neg = self.xb.iter().fold(0.0f64, |a, v| a.min(*v));
                eprintln!("pivot {} phase2 {phase2}: q {q} leaves {} at row {r}, w_r {:.2e} of {wmax:.2e}, theta {theta:.3e}, least x {neg:.2e}", *pivots, self.head[r], w[r]);
            }
            self.is_basic[self.head[r]] = false;
            self.is_basic[q] = true;
            self.head[r] = q;
            self.push_eta(r, &w);
            *pivots += 1;
            looked = false;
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
                let tol = match &self.vtol {
                    Some(v) => v[self.head[i]],
                    None => 1e-9 + 1e-13 * xmax + 1e-8 * b[i].abs(),
                };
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
            // the row r of B⁻¹A over the non-basic columns, with their reduced costs, in the columns' order
            let cand: Vec<(usize, f64, f64, f64)> = (0..limit)
                .into_par_iter()
                .with_min_len(2048)
                .filter(|&j| !is_basic[j])
                .filter_map(|j| {
                    let (mut alpha, mut d, mut mag) = (0.0, c[j], c[j].abs());
                    let mut amag = 0.0f64;
                    for k in start[j]..start[j + 1] {
                        let i = ridx[k] as usize;
                        alpha += rho[i] * val[k];
                        d -= y[i] * val[k];
                        mag += (y[i] * val[k]).abs();
                        amag = amag.max(val[k].abs());
                    }
                    (alpha < -PIVOT_TOL * amag.max(1.0)).then_some((j, alpha, d, mag))
                })
                .collect();
            // Harris's two passes, as the primal's: the step the reduced costs allow with each bent by its
            // tolerance, then among the columns within it the largest pivot; a pivot that is rounding against
            // the row's largest is not taken
            let amax = cand.iter().fold(0.0f64, |a, e| a.max(-e.1));
            let floor = REL_PIVOT * amax;
            let mut theta_max = f64::INFINITY;
            for &(_, alpha, d, mag) in &cand {
                if -alpha >= floor {
                    theta_max = theta_max.min((d.max(0.0) + TOL_D * mag) / -alpha);
                }
            }
            let mut best = (0.0f64, usize::MAX);
            for &(j, alpha, d, _) in &cand {
                if -alpha >= floor && d.max(0.0) / -alpha <= theta_max && -alpha > best.0 {
                    best = (-alpha, j);
                }
            }
            let q = best.1;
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
