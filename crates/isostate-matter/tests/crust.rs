//! Stage 2s: the sparse simplex against stage 1's dense one on random programmes of the menu's
//! shape, and (in later tests) the crust's and the sites' invariants.

use isostate_matter::lp::{self, Problem, Status};
use isostate_matter::sites_lp;

/// A small generator of numbers, so that the test needs no crate.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// A random menu: goods, rows that each take a few goods and give one or two (joint products), a
/// few rows from nature with a site, a demand for a few goods.
fn random_problem(seed: u64, ng: usize, nr: usize, ns: usize) -> Problem {
    let mut r = Rng(seed);
    let mut cols = Vec::new();
    let mut site_cols = Vec::new();
    let mut cost = Vec::new();
    for j in 0..nr {
        let mut c: Vec<(usize, f64)> = Vec::new();
        let out = if j < ng { j } else { (r.next() * ng as f64) as usize };
        c.push((out, 1.0));
        if r.next() < 0.3 {
            let o2 = (r.next() * ng as f64) as usize;
            if o2 != out {
                c.push((o2, 0.2 + r.next()));
            }
        }
        let mut sc = Vec::new();
        if j < ng || r.next() < 0.2 {
            // from nature: a site
            let s = (r.next() * ns as f64) as usize;
            sc.push((s, 0.5 + r.next()));
        } else {
            for _ in 0..(1 + (r.next() * 3.0) as usize) {
                let g = (r.next() * ng as f64) as usize;
                if !c.iter().any(|x| x.0 == g) {
                    c.push((g, -(0.1 + r.next() * 0.8)));
                }
            }
        }
        c.sort_by_key(|x| x.0);
        cols.push(c);
        site_cols.push(sc);
        cost.push(0.1 + r.next() * 3.0);
    }
    let demand: Vec<f64> = (0..ng).map(|_| if r.next() < 0.15 { 1.0 + r.next() * 5.0 } else { 0.0 }).collect();
    let cap: Vec<f64> = (0..ns).map(|_| 50.0 + r.next() * 500.0).collect();
    Problem { cols, site_cols, cost, demand, cap }
}

#[test]
fn the_sparse_simplex_agrees_with_the_dense_one() {
    let mut met = 0;
    for seed in 1..=40u64 {
        let p = random_problem(seed, 300, 900, 30);
        let a = lp::solve(&p);
        let (b, rep) = sites_lp::solve(&p);
        assert_eq!(a.status == Status::Optimal, b.status == Status::Optimal, "seed {seed}: dense {:?}, sparse {:?}", a.status, b.status);
        if a.status != Status::Optimal {
            continue;
        }
        met += 1;
        let rel = (b.objective / a.objective - 1.0).abs();
        assert!(rel < 1e-7, "seed {seed}: dense {} sparse {} ({rel:e}); {rep:?}", a.objective, b.objective);
        assert!(rep.short < 1e-6, "seed {seed}: short {}", rep.short);
    }
    assert!(met >= 20, "only {met} random programmes were feasible");
}
