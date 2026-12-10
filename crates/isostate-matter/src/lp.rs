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
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    Optimal,
    Infeasible,
    Unbounded,
    IterationLimit,
}

const TOL: f64 = 1e-9;

pub fn solve(p: &Problem) -> Solution {
    let t0 = std::time::Instant::now();
    let n = p.cost.len();
    let mg = p.demand.len();
    let ms = p.cap.len();
    let m = mg + ms;
    // scaling: each column to a largest entry of one, then each row
    let mut cscale = vec![1.0; n];
    for j in 0..n {
        let mx = p.cols[j].iter().map(|x| x.1.abs()).chain(p.site_cols[j].iter().map(|x| x.1.abs())).fold(0.0, f64::max);
        if mx > 0.0 {
            cscale[j] = 1.0 / mx;
        }
    }
    let mut rmax = vec![0.0f64; m];
    for j in 0..n {
        for &(i, a) in &p.cols[j] {
            rmax[i] = rmax[i].max((a * cscale[j]).abs());
        }
        for &(k, a) in &p.site_cols[j] {
            rmax[mg + k] = rmax[mg + k].max((a * cscale[j]).abs());
        }
    }
    let rscale: Vec<f64> = rmax.iter().map(|&x| if x > 0.0 { 1.0 / x } else { 1.0 }).collect();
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
        // surplus column n + i: -1 in its own sense, +1 when turned
        t[i * w + n + i] = if flip[i] { 1.0 } else { -1.0 };
        t[i * w + ncol] = if flip[i] { 0.0 } else { p.demand[i] * rscale[i] };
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
    let mut pivots = 0;
    // phase one: minimise the artificials
    let mut obj = vec![0.0; w];
    for a in 0..na {
        obj[n + m + a] = 1.0;
    }
    price_out(&t, &basis, &mut obj, w, m);
    let st = iterate(&mut t, &mut basis, &mut obj, w, m, ncol, &mut pivots, None);
    if st != Status::Optimal || -obj[ncol] > 1e-7 {
        return fail(if st == Status::Optimal { Status::Infeasible } else { st }, n, mg, ms, pivots, t0);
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
    // phase two: the cost, artificials barred
    let mut obj = vec![0.0; w];
    for j in 0..n {
        obj[j] = p.cost[j] * cscale[j];
    }
    price_out(&t, &basis, &mut obj, w, m);
    let st = iterate(&mut t, &mut basis, &mut obj, w, m, ncol, &mut pivots, Some(n + m));
    if st != Status::Optimal {
        return fail(st, n, mg, ms, pivots, t0);
    }
    // the basis factored afresh: B x_B = b and B' y = c_B, in the unscaled problem
    let col = |j: usize| -> Vec<(usize, f64)> {
        if j < n {
            let mut v: Vec<(usize, f64)> = p.cols[j].iter().map(|&(i, a)| (i, if flip[i] { -a } else { a })).collect();
            v.extend(p.site_cols[j].iter().map(|&(k, a)| (mg + k, a)));
            v
        } else if j < n + m {
            let i = j - n;
            vec![(i, if i < mg && !flip[i] { -1.0 } else { 1.0 })]
        } else {
            vec![(arts[j - n - m], 1.0)]
        }
    };
    let mut bm = vec![0.0; m * m];
    for (k, &j) in basis.iter().enumerate() {
        for (i, a) in col(j) {
            bm[i * m + k] += a;
        }
    }
    let rhs: Vec<f64> = (0..m).map(|i| if i < mg { if flip[i] { 0.0 } else { p.demand[i] } } else { p.cap[i - mg] }).collect();
    let cb: Vec<f64> = basis.iter().map(|&j| if j < n { p.cost[j] } else { 0.0 }).collect();
    let lu = Lu::new(bm, m);
    let xb = lu.solve(&rhs);
    let y = lu.solve_t(&cb);
    let mut x = vec![0.0; n];
    for (k, &j) in basis.iter().enumerate() {
        if j < n {
            x[j] = xb[k].max(0.0);
        }
    }
    let prices: Vec<f64> = (0..mg).map(|i| if flip[i] { -y[i] } else { y[i] }).collect();
    let rents: Vec<f64> = (0..ms).map(|k| -y[mg + k]).collect();
    let objective = x.iter().zip(&p.cost).map(|(a, b)| a * b).sum();
    Solution { status: Status::Optimal, x, objective, prices, rents, pivots, secs: t0.elapsed().as_secs_f64() }
}

fn fail(st: Status, n: usize, mg: usize, ms: usize, pivots: usize, t0: std::time::Instant) -> Solution {
    Solution { status: st, x: vec![0.0; n], objective: f64::NAN, prices: vec![f64::NAN; mg], rents: vec![f64::NAN; ms], pivots, secs: t0.elapsed().as_secs_f64() }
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
fn iterate(t: &mut [f64], basis: &mut [usize], obj: &mut [f64], w: usize, m: usize, ncol: usize, pivots: &mut usize, bar_from: Option<usize>) -> Status {
    let limit = 200_000;
    let mut stall = 0;
    let mut last = obj[ncol];
    let lim = bar_from.unwrap_or(ncol);
    for _ in 0..limit {
        let bland = stall > 50;
        // the entering column
        let mut q = None;
        let mut best = -TOL;
        for j in 0..lim {
            if obj[j] < best {
                if bland {
                    q = Some(j);
                    break;
                }
                best = obj[j];
                q = Some(j);
            }
        }
        let Some(q) = q else { return Status::Optimal };
        // the leaving row: the least ratio, ties to the smallest basic index (Bland)
        let mut r = None;
        let mut rbest = f64::INFINITY;
        for i in 0..m {
            let a = t[i * w + q];
            if a > TOL {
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
