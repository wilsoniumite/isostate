//! A dense simplex of its own: minimise c.x subject to A x >= d (each good: the
//! rows' net output at least the final demand, the surplus disposed of freely),
//! S x <= cap (each site's use within its capacity), x >= 0.
//!
//! Two phases (artificial variables only on the goods with a demand), Dantzig's
//! rule with Bland's rule against cycling when the objective stalls, rows and
//! columns scaled to a largest entry of one. The tableau's pivots are spread over
//! threads row by row, each row's update its own, so the answer is the same to the
//! bit whatever the number of threads. At the end the basis is factored again (an
//! LU with partial pivoting) and the activity levels and the duals solved from it
//! afresh, so that they are clean to rounding: the duals are the prices of the
//! goods and the rents of the sites.
//!
//! Then the answer is read against the problem as given (`check`): it is called
//! Optimal only if it is feasible, no price or rent is below nought, no activity
//! makes a profit at the prices and rents, and the hours equal the value of the
//! demand less the rents, each within a stated tolerance. A tableau carried through
//! hundreds of pivots whose steps run to a hundred thousand million in the scaled
//! units can lose its way to rounding (a basic value pushed below nought by a
//! column entry that is only rounding, then pivoted on); before 14 December 2026 it
//! then still said Optimal, with activities clipped at nought (a viaduct for nought
//! hours) or prices below nought (36 of them). Now such an answer is `NotOptimal`,
//! and `solve` asks the crate's other simplex (`sites_lp`, which keeps the basis's
//! inverse rather than the tableau) for an answer that passes the same check.

use rayon::prelude::*;

pub struct Problem {
    /// columns: for each activity, (row, coefficient) of the goods' constraints
    pub cols: Vec<Vec<(usize, f64)>>,
    /// for each activity, (site, use) of the sites' constraints
    pub site_cols: Vec<Vec<(usize, f64)>>,
    pub cost: Vec<f64>,
    pub demand: Vec<f64>,
    pub cap: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct Solution {
    pub status: Status,
    pub x: Vec<f64>,
    pub objective: f64,
    pub prices: Vec<f64>,
    pub rents: Vec<f64>,
    pub pivots: usize,
    pub secs: f64,
    /// the answer read against the problem as given (all nought when there is no answer to read)
    pub check: Check,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    Optimal,
    Infeasible,
    Unbounded,
    IterationLimit,
    /// the simplex stopped at a basis whose answer, read against the problem as given, is not
    /// optimal within the stated tolerances (`Solution::check` says how far it is out)
    NotOptimal,
}

/// An answer read against the problem as given, each figure relative, so that one tolerance serves
/// a programme of kilograms of trace metals and one of millions of tonnes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Check {
    /// feasibility: the largest shortfall of a good's net output below its demand, relative to the
    /// good's throughput (what the activities make and take of it, and its demand; at least a
    /// millionth of the largest good's), or of a site's
    /// capacity below its use, relative to the capacity; and the most negative activity, relative to
    /// the largest
    pub primal: f64,
    /// the duals' signs: the most negative price or rent, relative to the largest price
    pub sign: f64,
    /// the books: the largest profit of any activity at the prices and rents, relative to what its
    /// inputs, hours and rents cost (or its revenue, if larger; or a million-millionth of an hour)
    pub dual: f64,
    /// the hours against the value of the demand at the prices less the sites' rents (the duality
    /// gap), relative to the hours
    pub gap: f64,
}

/// The tolerances of the check: an answer is Optimal only within all four.
pub const CHECK_PRIMAL: f64 = 1e-7;
pub const CHECK_SIGN: f64 = 1e-9;
pub const CHECK_DUAL: f64 = 1e-9;
pub const CHECK_GAP: f64 = 1e-7;

impl Check {
    pub fn passes(&self) -> bool {
        self.primal <= CHECK_PRIMAL && self.sign <= CHECK_SIGN && self.dual <= CHECK_DUAL && self.gap <= CHECK_GAP
    }
}

/// Read an answer against the problem as given (see `Check`).
pub fn check(p: &Problem, x: &[f64], prices: &[f64], rents: &[f64]) -> Check {
    let mg = p.demand.len();
    let ms = p.cap.len();
    let mut net = vec![0.0; mg];
    let mut thru = p.demand.iter().map(|d| d.abs()).collect::<Vec<f64>>();
    let mut used = vec![0.0; ms];
    let xmax = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
    let mut primal: f64 = 0.0;
    for (j, &xj) in x.iter().enumerate() {
        if xj < 0.0 {
            primal = primal.max(-xj / xmax.max(1e-300));
        }
        if xj == 0.0 {
            continue;
        }
        for &(i, a) in &p.cols[j] {
            net[i] += a * xj;
            thru[i] += (a * xj).abs();
        }
        for &(k, a) in &p.site_cols[j] {
            used[k] += a * xj;
        }
    }
    // (a good's throughput is taken as at least a millionth of the largest good's, so that a
    // crumb of rounding in a good the programme barely touches is not read as a shortfall of all of it)
    let floor = 1e-6 * thru.iter().fold(0.0f64, |a, &v| a.max(v));
    let trace = std::env::var("MATTER_LP_TRACE").is_ok();
    for i in 0..mg {
        let short = (p.demand[i] - net[i]) / thru[i].max(floor).max(1e-300);
        if trace && short > CHECK_PRIMAL {
            eprintln!("  check: good {i} short {short:e} of its throughput {:e}, demand {:e}, price {:e}", thru[i], p.demand[i], prices[i]);
        }
        primal = primal.max(short);
    }
    for k in 0..ms {
        let over = used[k] - p.cap[k];
        if over > 0.0 {
            primal = primal.max(over / p.cap[k].abs().max(used[k].abs()).max(1e-300));
        }
    }
    let pmax = prices.iter().chain(rents.iter()).fold(0.0f64, |a, v| a.max(v.abs()));
    let least = prices.iter().chain(rents.iter()).fold(0.0f64, |a, &v| a.min(v));
    let sign = if least < 0.0 { -least / pmax.max(1e-300) } else { 0.0 };
    let mut dual: f64 = 0.0;
    for j in 0..x.len() {
        let rev: f64 = p.cols[j].iter().filter(|e| e.1 > 0.0).map(|&(i, a)| a * prices[i]).sum();
        let inp: f64 = p.cols[j].iter().filter(|e| e.1 < 0.0).map(|&(i, a)| -a * prices[i]).sum();
        let rent: f64 = p.site_cols[j].iter().map(|&(k, a)| a * rents[k]).sum();
        let c = p.cost[j] + inp + rent;
        // (against a million-millionth of an hour at least, as solve::books)
        let scale = c.abs().max(rev.abs()).max(1e-12);
        if trace && (rev - c) / scale > dual.max(CHECK_DUAL) {
            eprintln!("  check: column {j} profits {:e}: revenue {rev:e} cost {:e} inputs {inp:e} rents {rent:e} x {:e} entries {:?}", (rev - c) / scale, p.cost[j], x[j], p.cols[j]);
        }
        dual = dual.max((rev - c) / scale);
    }
    let hours: f64 = x.iter().zip(&p.cost).map(|(a, b)| a * b).sum();
    let value: f64 = p.demand.iter().zip(prices).map(|(d, q)| d * q).sum::<f64>() - p.cap.iter().zip(rents).filter(|(_, r)| **r != 0.0).map(|(c, r)| c * r).sum::<f64>();
    let gap = (hours - value).abs() / hours.abs().max(value.abs()).max(1e-300);
    Check { primal, sign, dual: if dual.is_nan() { f64::INFINITY } else { dual }, gap: if gap.is_nan() { f64::INFINITY } else { gap } }
}

const TOL: f64 = 1e-9;
/// The least entry a pivot may be on: smaller ones are rounding.
const PIVOT_TOL: f64 = 1e-8;
/// The most pivots of one solve.
pub const LIMIT: usize = 40_000;

/// The programme solved and its answer checked: first by this dense simplex; if its answer does not
/// pass the check (or it stops on a status other than Optimal), by the crate's other simplex, the
/// sparse revised simplex of `sites_lp` (which keeps the basis's inverse rather than the whole tableau,
/// and so keeps its precision where the tableau's long steps lose it), whose answer is read by the same
/// check. Optimal only if one of the two answers passes; otherwise the dense simplex's status (or
/// NotOptimal if it came to an answer). The pivots and seconds are both solves'.
pub fn solve(p: &Problem) -> Solution {
    let first = dense(p);
    if first.status == Status::Optimal {
        return first;
    }
    let (mut second, _) = crate::sites_lp::solve(p);
    let finite = second.prices.iter().chain(&second.rents).all(|v| v.is_finite()) && second.x.iter().all(|v| v.is_finite());
    let chk = if finite { check(p, &second.x, &second.prices, &second.rents) } else { Check::default() };
    if std::env::var("MATTER_LP_TRACE").is_ok() {
        eprintln!("the dense simplex ended {:?} {:?}; the sparse one {:?}, {chk:?}", first.status, first.check, second.status);
    }
    second.pivots += first.pivots;
    second.secs += first.secs;
    if second.status == Status::Optimal && finite && chk.passes() {
        for v in second.prices.iter_mut().chain(second.rents.iter_mut()) {
            if *v < 0.0 {
                *v = 0.0;
            }
        }
        second.check = chk;
        return second;
    }
    first
}

/// The dense simplex alone, its answer checked (see the head of this file).
pub fn dense(p: &Problem) -> Solution {
    dense_limited(p, LIMIT)
}

/// The dense simplex stopped after at most `limit` pivots. Stopped in phase two, its basis is solved and
/// checked all the same, and returned with its levels, prices and check under IterationLimit: what a
/// basis short of the optimum looks like to the check.
pub fn dense_limited(p: &Problem, limit: usize) -> Solution {
    let t0 = std::time::Instant::now();
    let n = p.cost.len();
    let mg = p.demand.len();
    let ms = p.cap.len();
    let m = mg + ms;
    // scaling: a few rounds of geometric scaling (each row, then each column, divided by the
    // square root of its largest and smallest entries), which narrows the span of a matrix whose
    // entries run from parts per billion to thousands; then each column to a largest entry of one
    let mut cscale = vec![1.0; n];
    let mut rscale = vec![1.0; m];
    let entries = |j: usize| p.cols[j].iter().map(|&(i, a)| (i, a)).chain(p.site_cols[j].iter().map(|&(k, a)| (mg + k, a))).collect::<Vec<_>>();
    let cols_all: Vec<Vec<(usize, f64)>> = (0..n).map(entries).collect();
    for _ in 0..6 {
        let mut lo = vec![f64::INFINITY; m];
        let mut hi = vec![0.0f64; m];
        for j in 0..n {
            for &(i, a) in &cols_all[j] {
                let v = (a * cscale[j]).abs();
                if v > 0.0 {
                    lo[i] = lo[i].min(v);
                    hi[i] = hi[i].max(v);
                }
            }
        }
        for i in 0..m {
            if hi[i] > 0.0 {
                rscale[i] = 1.0 / (lo[i] * hi[i]).sqrt();
            }
        }
        for j in 0..n {
            let (mut l, mut h) = (f64::INFINITY, 0.0f64);
            for &(i, a) in &cols_all[j] {
                let v = (a * rscale[i]).abs();
                if v > 0.0 {
                    l = l.min(v);
                    h = h.max(v);
                }
            }
            if h > 0.0 {
                cscale[j] = 1.0 / (l * h).sqrt();
            }
        }
    }
    for j in 0..n {
        let mx = cols_all[j].iter().map(|&(i, a)| (a * rscale[i] * cscale[j]).abs()).fold(0.0, f64::max);
        if mx > 0.0 {
            cscale[j] /= mx;
        }
    }
    // the rows: goods with a demand keep their sense (A x - s + art = d); goods without are turned
    // (-A x + s = 0) so that the surplus is basic at zero; sites: S x + t = cap
    let flip: Vec<bool> = (0..mg).map(|i| p.demand[i] <= 0.0).collect();
    let arts: Vec<usize> = (0..mg).filter(|&i| !flip[i]).collect();
    let na = arts.len();
    let ncol = n + m + na;
    let w = ncol + 1; // the last column is the right-hand side
    let mut t = vec![0.0; m * w];
    for j in 0..n {
        for &(i, a) in &p.cols[j] {
            let v = a * cscale[j] * rscale[i];
            t[i * w + j] += if flip[i] { -v } else { v };
        }
        for &(k, a) in &p.site_cols[j] {
            t[(mg + k) * w + j] += a * cscale[j] * rscale[mg + k];
        }
    }
    let mut basis = vec![0usize; m];
    for i in 0..mg {
        // surplus column n + i: -1 in its own sense, +1 when turned. The turned rows' right-hand
        // sides, all zero, are lifted by a small amount each, different row by row, so that no two
        // bases tie and the simplex does not stall on the degenerate vertices; the final basis is
        // solved afresh below with the true sides.
        t[i * w + n + i] = if flip[i] { 1.0 } else { -1.0 };
        t[i * w + ncol] = if flip[i] { 1e-7 * (1.0 + (i as f64 * 0.618_033_988_75).fract()) } else { p.demand[i] * rscale[i] };
        basis[i] = n + i;
    }
    for (a, &i) in arts.iter().enumerate() {
        t[i * w + n + m + a] = 1.0;
        basis[i] = n + m + a;
    }
    for k in 0..ms {
        let i = mg + k;
        t[i * w + n + i] = 1.0;
        t[i * w + ncol] = p.cap[k] * rscale[i];
        basis[i] = n + i;
    }
    let t_init = t.clone();
    let trace = std::env::var("MATTER_LP_TRACE").is_ok();
    let mut pivots = 0;
    let fail = |st: Status, pivots: usize| Solution { status: st, x: vec![0.0; n], objective: f64::NAN, prices: vec![f64::NAN; mg], rents: vec![f64::NAN; ms], pivots, secs: t0.elapsed().as_secs_f64(), check: Check::default() };
    // phase one: minimise the artificials
    if trace {
        eprintln!("phase one: m {m} n {n} w {w}, {:.2} s in", t0.elapsed().as_secs_f64());
    }
    let mut obj = vec![0.0; w];
    for a in 0..na {
        obj[n + m + a] = 1.0;
    }
    price_out(&t, &basis, &mut obj, w, m);
    // what is left of the artificials, against what they began at
    let start = -obj[ncol];
    let st = iterate(&mut t, &mut basis, &mut obj, w, m, ncol, &mut pivots, None, TOL, None, limit);
    // (the artificials' sum is never below nought: a tableau whose sum reads below it has lost its way to
    // rounding, and says nothing of whether the programme is feasible: NotOptimal, not a success, as it was
    // taken before 14 December, nor Infeasible)
    let left = -obj[ncol];
    if st != Status::Optimal || left.abs() > 1e-9 * start.max(1.0) {
        if trace {
            eprintln!("phase one ends {st:?} at pivot {pivots}: artificials {left:e} of {start:e}");
        }
        return fail(if st != Status::Optimal { st } else if left < 0.0 { Status::NotOptimal } else { Status::Infeasible }, pivots);
    }
    // drive artificials out of the basis where they sit at zero
    for i in 0..m {
        if basis[i] >= n + m {
            if let Some(j) = (0..n + m).find(|&j| t[i * w + j].abs() > 1e-7) {
                pivot(&mut t, &mut basis, &mut obj, w, m, i, j);
                pivots += 1;
            }
        }
    }
    // each column's norm for pricing in phase two: its own cost in the scaled problem (a row's
    // reduced cost is judged against what the row costs); a column with no cost, by its scale
    let norm: Vec<f64> = (0..w).map(|j| if j < n { (p.cost[j] * cscale[j]).abs().max(1e-300).max(cscale[j] * 1e-6) } else { 1.0 }).collect();
    // phase two: the cost, artificials barred
    let mut obj = vec![0.0; w];
    for j in 0..n {
        obj[j] = p.cost[j] * cscale[j];
    }
    price_out(&t, &basis, &mut obj, w, m);
    let st = iterate(&mut t, &mut basis, &mut obj, w, m, ncol, &mut pivots, Some(n + m), TOL, Some(&norm), limit);
    // (stopped at the limit, the basis it stopped at is solved and checked below, and so reported)
    let stopped = st == Status::IterationLimit;
    if st != Status::Optimal && !stopped {
        return fail(st, pivots);
    }
    // the tableau rebuilt from the first one and the basis, with the true right-hand sides, so that
    // the rounding of hundreds of pivots is gone; then pivot on with a finer tolerance until no
    // column prices in (a few rounds at most)
    let mut cost_s = vec![0.0; w];
    for j in 0..n {
        cost_s[j] = p.cost[j] * cscale[j];
    }
    // the rounds rebuild from the first tableau with its lifted sides (the lift moves no reduced
    // cost); the true sides are put back only for the last solve
    let mut t_true = t_init;
    for _round in 0..if stopped { 0 } else { 6 } {
        if trace {
            eprintln!("round at pivot {pivots}, {:.2} s in", t0.elapsed().as_secs_f64());
        }
        let mut bm = vec![0.0; m * m];
        for (k, &j) in basis.iter().enumerate() {
            for i in 0..m {
                bm[i * m + k] = t_true[i * w + j];
            }
        }
        let lu = Lu::new(bm, m);
        if trace {
            eprintln!("  factored, {:.2} s in", t0.elapsed().as_secs_f64());
        }
        // the inverse of the basis, column by column, then each column of the first tableau (a
        // few entries each) carried through it
        let inv_cols: Vec<Vec<f64>> = (0..m).into_par_iter().map(|k| {
            let mut e = vec![0.0; m];
            e[k] = 1.0;
            lu.solve(&e)
        }).collect();
        if trace {
            eprintln!("  inverted, {:.2} s in", t0.elapsed().as_secs_f64());
        }
        let sparse: Vec<Vec<(usize, f64)>> = (0..w).map(|j| (0..m).filter_map(|i| {
            let v = t_true[i * w + j];
            if v != 0.0 { Some((i, v)) } else { None }
        }).collect()).collect();
        t.par_chunks_mut(w).enumerate().for_each(|(i, row)| {
            for (j, col) in sparse.iter().enumerate() {
                let mut s = 0.0;
                for &(k, v) in col {
                    s += inv_cols[k][i] * v;
                }
                row[j] = s;
            }
        });
        if trace {
            eprintln!("rebuilt the tableau at pivot {pivots}: m {m} w {w}, {:.2} s in", t0.elapsed().as_secs_f64());
        }
        for (k, &j) in basis.iter().enumerate() {
            for i in 0..m {
                t[i * w + j] = if i == k { 1.0 } else { 0.0 };
            }
        }
        obj = cost_s.clone();
        price_out(&t, &basis, &mut obj, w, m);
        let before = pivots;
        let kept = basis.clone();
        let obj_before = -obj[ncol];
        let st = iterate(&mut t, &mut basis, &mut obj, w, m, ncol, &mut pivots, Some(n + m), 1e-12, Some(&norm), limit);
        // a round that fails, or that raises the cost (rounding, not the simplex), is undone
        if st != Status::Optimal || -obj[ncol] > obj_before + 1e-9 * obj_before.abs().max(1e-12) {
            if trace {
                eprintln!("  round undone: {st:?}, cost {obj_before:e} -> {:e}", -obj[ncol]);
            }
            basis = kept;
            break;
        }
        if pivots == before {
            break;
        }
    }
    for i in 0..mg {
        if flip[i] {
            t_true[i * w + ncol] = 0.0;
        }
    }
    // the basis factored afresh in the scaled problem with the true sides, B x_B = b and B' y = c_B,
    // each refined twice against its residual; then unscaled (x_j = x_s,j c_j, y_i = y_s,i r_i)
    let mut bm = vec![0.0; m * m];
    for (k, &j) in basis.iter().enumerate() {
        for i in 0..m {
            bm[i * m + k] = t_true[i * w + j];
        }
    }
    let lu = Lu::new(bm.clone(), m);
    let rhs: Vec<f64> = (0..m).map(|i| t_true[i * w + ncol]).collect();
    let cb: Vec<f64> = basis.iter().map(|&j| cost_s[j]).collect();
    let mut xb = lu.solve(&rhs);
    let mut y = lu.solve_t(&cb);
    for _ in 0..2 {
        let rx: Vec<f64> = (0..m).map(|i| rhs[i] - (0..m).map(|k| bm[i * m + k] * xb[k]).sum::<f64>()).collect();
        let ry: Vec<f64> = (0..m).map(|k| cb[k] - (0..m).map(|i| bm[i * m + k] * y[i]).sum::<f64>()).collect();
        let dx = lu.solve(&rx);
        let dy = lu.solve_t(&ry);
        for k in 0..m {
            xb[k] += dx[k];
            y[k] += dy[k];
        }
    }
    let y: Vec<f64> = (0..m).map(|i| y[i] * rscale[i]).collect();
    // the activities as solved, a value a hair below nought (the lifted sides' leftover, rounding) put
    // at nought; one further below is left as it is, for the check to find (it used to be clipped at
    // nought and the answer called optimal: a viaduct at nought hours)
    let xmax = basis.iter().zip(&xb).filter(|(j, _)| **j < n).map(|(&j, v)| (v * cscale[j]).abs()).fold(0.0, f64::max);
    let mut x = vec![0.0; n];
    for (k, &j) in basis.iter().enumerate() {
        if j < n {
            let v = xb[k] * cscale[j];
            x[j] = if v < 0.0 && -v <= 1e-9 * xmax { 0.0 } else { v };
        }
    }
    let mut prices: Vec<f64> = (0..mg).map(|i| if flip[i] { -y[i] } else { y[i] }).collect();
    let mut rents: Vec<f64> = (0..ms).map(|k| -y[mg + k]).collect();
    let objective = x.iter().zip(&p.cost).map(|(a, b)| a * b).sum();
    let chk = check(p, &x, &prices, &rents);
    let status = if stopped { Status::IterationLimit } else if chk.passes() { Status::Optimal } else { Status::NotOptimal };
    if status == Status::Optimal {
        // a price or rent within the check's hair of nought is nought
        for v in prices.iter_mut().chain(rents.iter_mut()) {
            if *v < 0.0 {
                *v = 0.0;
            }
        }
    }
    if trace {
        eprintln!("the end at pivot {pivots}: {status:?}, {chk:?}, {:.2} s", t0.elapsed().as_secs_f64());
    }
    Solution { status, x, objective, prices, rents, pivots, secs: t0.elapsed().as_secs_f64(), check: chk }
}

fn price_out(t: &[f64], basis: &[usize], obj: &mut [f64], w: usize, m: usize) {
    for i in 0..m {
        let c = obj[basis[i]];
        if c != 0.0 {
            for j in 0..w {
                obj[j] -= c * t[i * w + j];
            }
        }
    }
}

fn pivot(t: &mut [f64], basis: &mut [usize], obj: &mut [f64], w: usize, _m: usize, r: usize, q: usize) {
    let pv = t[r * w + q];
    {
        let row = &mut t[r * w..(r + 1) * w];
        for v in row.iter_mut() {
            *v /= pv;
        }
    }
    let prow: Vec<f64> = t[r * w..(r + 1) * w].to_vec();
    let nz: Vec<usize> = (0..w).filter(|&j| prow[j] != 0.0).collect();
    t.par_chunks_mut(w).enumerate().for_each(|(i, row)| {
        if i == r {
            return;
        }
        let f = row[q];
        if f != 0.0 {
            for &j in &nz {
                row[j] -= f * prow[j];
            }
            row[q] = 0.0;
        }
    });
    let f = obj[q];
    if f != 0.0 {
        for &j in &nz {
            obj[j] -= f * prow[j];
        }
        obj[q] = 0.0;
    }
    basis[r] = q;
}

#[allow(clippy::too_many_arguments)]
fn iterate(t: &mut [f64], basis: &mut [usize], obj: &mut [f64], w: usize, m: usize, ncol: usize, pivots: &mut usize, bar_from: Option<usize>, tol: f64, norm: Option<&[f64]>, limit: usize) -> Status {
    let trace = std::env::var("MATTER_LP_TRACE").is_ok();
    let mut stall = 0;
    let mut last = obj[ncol];
    let lim = bar_from.unwrap_or(ncol);
    while *pivots < limit {
        let bland = stall > 50;
        // the entering column
        let mut q = None;
        // a column prices in when its reduced cost, against its norm (in phase two the column's
        // own cost, so that the test is relative to what the row costs), is below -tol
        let mut best = -tol;
        for j in 0..lim {
            let d = match norm {
                Some(nv) => obj[j] / nv[j],
                None => obj[j],
            };
            if d < best {
                if bland {
                    q = Some(j);
                    break;
                }
                best = d;
                q = Some(j);
            }
        }
        let Some(q) = q else { return Status::Optimal };
        // the leaving row: the least ratio, ties to the smallest basic index (Bland)
        let mut r = None;
        let mut rbest = f64::INFINITY;
        for i in 0..m {
            let a = t[i * w + q];
            if a > PIVOT_TOL {
                let ratio = t[i * w + ncol].max(0.0) / a;
                let better = match r {
                    None => true,
                    Some(rr) => ratio < rbest - 1e-12 || (ratio <= rbest + 1e-12 && basis[i] < basis[rr]),
                };
                if better {
                    rbest = ratio;
                    r = Some(i);
                }
            }
        }
        let Some(r) = r else { return Status::Unbounded };
        if trace && *pivots % 1000 == 0 {
            eprintln!("pivot {} objective {:.12e} entering {} reduced {:.3e} pivot {:.3e} ratio {:.3e} stall {}", *pivots, -obj[ncol], q, obj[q], t[r * w + q], rbest, stall);
        }
        pivot(t, basis, obj, w, m, r, q);
        *pivots += 1;
        if obj[ncol] < last - 1e-12 || obj[ncol] > last + 1e-12 {
            stall = 0;
            last = obj[ncol];
        } else {
            stall += 1;
        }
    }
    Status::IterationLimit
}

/// A dense LU factorisation with partial pivoting.
pub struct Lu {
    a: Vec<f64>,
    perm: Vec<usize>,
    n: usize,
}

impl Lu {
    pub fn new(mut a: Vec<f64>, n: usize) -> Lu {
        let mut perm: Vec<usize> = (0..n).collect();
        for k in 0..n {
            let (p, _) = (k..n).map(|i| (i, a[i * n + k].abs())).fold((k, -1.0), |b, x| if x.1 > b.1 { x } else { b });
            if p != k {
                for j in 0..n {
                    a.swap(k * n + j, p * n + j);
                }
                perm.swap(k, p);
            }
            let pv = a[k * n + k];
            if pv.abs() < 1e-300 {
                continue;
            }
            let rowk: Vec<f64> = a[k * n + k + 1..(k + 1) * n].to_vec();
            let (_, rest) = a.split_at_mut((k + 1) * n);
            rest.par_chunks_mut(n).for_each(|row| {
                let f = row[k] / pv;
                if f != 0.0 {
                    row[k] = f;
                    for (j, v) in rowk.iter().enumerate() {
                        row[k + 1 + j] -= f * v;
                    }
                }
            });
        }
        Lu { a, perm, n }
    }

    /// Solve A x = b.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let n = self.n;
        let mut y: Vec<f64> = self.perm.iter().map(|&i| b[i]).collect();
        for i in 0..n {
            let mut s = y[i];
            for j in 0..i {
                s -= self.a[i * n + j] * y[j];
            }
            y[i] = s;
        }
        for i in (0..n).rev() {
            let mut s = y[i];
            for j in i + 1..n {
                s -= self.a[i * n + j] * y[j];
            }
            y[i] = s / self.a[i * n + i];
        }
        y
    }

    /// Solve A' x = b.
    pub fn solve_t(&self, b: &[f64]) -> Vec<f64> {
        let n = self.n;
        // A = P' L U, so A' x = b is U' L' (P x) = b
        let mut z = b.to_vec();
        for i in 0..n {
            let mut s = z[i];
            for j in 0..i {
                s -= self.a[j * n + i] * z[j];
            }
            z[i] = s / self.a[i * n + i];
        }
        for i in (0..n).rev() {
            let mut s = z[i];
            for j in i + 1..n {
                s -= self.a[j * n + i] * z[j];
            }
            z[i] = s;
        }
        let mut x = vec![0.0; n];
        for (k, &i) in self.perm.iter().enumerate() {
            x[i] = z[k];
        }
        x
    }
}
