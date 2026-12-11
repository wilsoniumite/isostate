//! The two solvers side by side on the full menu: for each element freed, the
//! least hours for a kilogram by the cost recursion (by-products thrown away, and
//! by-products credited) and by the linear programme, the LP's books (no row
//! profitable at its prices, every row it runs breaking even), and the times.
//!
//! cargo run --profile work -p isostate-matter --example solve -- [--set name=value ...] [--world FILE]
//!   [--cap STEP] (a step of the ladder by name, default "+ Kroll") [--only Fe,Cu,...] [--all] [--threads N] [--no-presolve] [--single] [--no-caps]

use isostate_matter::ages;
use isostate_matter::lp::Status;
use isostate_matter::solve::{self, Joint};
use isostate_matter::{generate, Data, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, rest) = World::from_args(&args);
    let get = |k: &str| rest.iter().position(|a| a == k).map(|i| rest[i + 1].clone());
    if let Some(n) = get("--threads") {
        rayon::ThreadPoolBuilder::new().num_threads(n.parse().unwrap()).build_global().unwrap();
    }
    let step = get("--cap").unwrap_or_else(|| "+ Kroll".into());
    let d = Data::load(world);
    let (mut m, st) = generate::bottom_up(&d);
    // --no-caps: every site unbounded (the recursion never sees the sites' capacities)
    if rest.iter().any(|a| a == "--no-caps") {
        for s in m.sites.iter_mut() {
            s.cap = None;
        }
    }
    let cap = ages::ladder().into_iter().find(|c| c.name == step).expect("no such step");
    let mut allowed = m.allowed(&cap);
    // --single: only the rows with one product, where the two solvers must agree (no joint products)
    if rest.iter().any(|a| a == "--single") {
        for (i, r) in m.rows.iter().enumerate() {
            if r.outs.len() > 1 {
                allowed[i] = false;
            }
        }
    }
    let n_allowed = allowed.iter().filter(|a| **a).count();
    println!("world: {}; menu {} goods, {} rows ({} allowed at '{}'), built in {:.3} s", d.world.describe(), st.goods, st.rows, n_allowed, cap.name, st.secs);
    let rent = vec![0.0; m.sites.len()];
    let t = std::time::Instant::now();
    let whole = solve::recursion(&m, &allowed, Joint::Whole, &rent, 20_000);
    let tw = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    let credit = solve::recursion(&m, &allowed, Joint::Credit, &rent, 20_000);
    let tc = t.elapsed().as_secs_f64();
    println!("recursion, by-products thrown away: {} sweeps, {:.3} s; credited: {} sweeps, {:.3} s (converged {} {})", whole.sweeps, tw, credit.sweeps, tc, whole.converged, credit.converged);
    // the programme takes seconds an element on the whole menu: a dozen by default, --all for all
    let only: Option<Vec<String>> = if rest.iter().any(|a| a == "--all") {
        None
    } else {
        Some(get("--only").unwrap_or_else(|| "C,Fe,Cu,Sn,Pb,Ag,Au,Zn,Al,Ti,Ni,U".into()).split(',').map(|x| x.to_string()).collect())
    };
    println!("\n{:<4} {:>12} {:>12} {:>12} {:>9} {:>9} {:>10} {:>10} {:>7} {:>8}", "el", "thrown away", "credited", "LP", "LP/away", "LP price", "profit max", "active |p|", "pivots", "secs");
    let mut zero_credit = 0;
    for (_, g) in m.elements() {
        if credit.p[g] == 0.0 && whole.p[g].is_finite() {
            zero_credit += 1;
        }
    }
    let mut agree = 0;
    let mut differ = Vec::new();
    let mut worst_books: f64 = 0.0;
    let mut lp_secs = 0.0;
    let mut n = 0;
    for (e, g) in m.elements() {
        let sym = &d.el.list[e].sym;
        if let Some(o) = &only {
            if !o.contains(sym) {
                continue;
            }
        }
        if !whole.p[g].is_finite() {
            continue;
        }
        let mut demand = vec![0.0; m.goods.len()];
        demand[g] = 1.0;
        let (sol, rows) = solve::activity(&m, &allowed, &demand, !rest.iter().any(|a| a == "--no-presolve"));
        lp_secs += sol.secs;
        n += 1;
        if sol.status != Status::Optimal {
            println!("{sym:<4} {:>12.6e} {:>12.6e} {:>12?}", whole.p[g], credit.p[g], sol.status);
            continue;
        }
        let (pmax, active) = solve::books(&m, &allowed, &sol.prices, &sol.rents, &sol.x, &rows);
        worst_books = worst_books.max(pmax).max(active);
        let rel = sol.objective / whole.p[g];
        if (rel - 1.0).abs() < 1e-6 {
            agree += 1;
        } else {
            differ.push((sym.clone(), rel));
        }
        println!("{sym:<4} {:>12.6e} {:>12.6e} {:>12.6e} {:>9.6} {:>9.3e} {:>10.1e} {:>10.1e} {:>7} {:>8.3} {}x{}", whole.p[g], credit.p[g], sol.objective, rel, sol.prices[g], pmax, active, sol.pivots, sol.secs, rows.len(), sol.prices.len());
    }
    println!("\nthe recursion with by-products credited prices {zero_credit} elements at zero: crediting joint products at their own prices runs away");
    println!("{n} elements: the LP's least hours equal the recursion's (by-products thrown away) within 1e-6 for {agree}; they differ for {}", differ.len());
    for (s, r) in &differ {
        println!("  {s}: LP / recursion = {r:.6}");
    }
    println!("the LP's books: the largest profit of any row at its prices, or of any row it runs, relative to the row's cost: {worst_books:.2e}");
    println!("LP time: {lp_secs:.2} s in all, {:.3} s an element", lp_secs / n.max(1) as f64);
}
