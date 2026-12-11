//! The sparse simplex of stage 2s against stage 1's dense one, on stage 1's
//! whole menu (the generic world's deposits): for each element, both solvers'
//! least hours a kilogram, their times, and the sparse one's size and
//! reinversions. They must agree to 1e-6.
//!
//! cargo run --profile work -p isostate-matter --example crust_lp -- [--only Fe,Cu,...] [--cap STEP] [--basket]

use isostate_matter::lp::{self, Status};
use isostate_matter::{ages, generate, sites_lp, Data, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, rest) = World::from_args(&args);
    let get = |k: &str| rest.iter().position(|a| a == k).map(|i| rest[i + 1].clone());
    let d = Data::load(world);
    let (m, _) = generate::bottom_up(&d);
    let step = get("--cap").unwrap_or_else(|| "+ chemistry".into());
    let cap = ages::ladder().into_iter().find(|c| c.name == step).expect("no such step");
    let allowed = m.allowed(&cap);
    let only: Vec<String> = get("--only").unwrap_or_else(|| "Fe,Cu,Pb,Zn,Sn,Ag,Au".into()).split(',').map(|s| s.to_string()).collect();
    let mut demands: Vec<(String, Vec<f64>)> = Vec::new();
    for (e, g) in m.elements() {
        if only.contains(&d.el.list[e].sym) {
            let mut dem = vec![0.0; m.goods.len()];
            dem[g] = 1.0;
            demands.push((d.el.list[e].sym.clone(), dem));
        }
    }
    if rest.iter().any(|a| a == "--basket") {
        let mut dem = vec![0.0; m.goods.len()];
        for (e, g) in m.elements() {
            if only.contains(&d.el.list[e].sym) {
                dem[g] = 1.0;
            }
        }
        demands.push(("basket".into(), dem));
    }
    println!("{:<7} {:>13} {:>13} {:>10} {:>8} {:>8} {:>7} {:>7} {:>6} {:>9} {:>9}", "demand", "dense", "sparse", "rel", "dense s", "sparse s", "pivots", "pivots", "reinv", "short", "rows x cols");
    for (name, dem) in &demands {
        let (p, _, _, _) = sites_lp::menu_problem(&m, &allowed, dem);
        let a = lp::solve(&p);
        let (b, rep) = sites_lp::solve(&p);
        let rel = if a.status == Status::Optimal && b.status == Status::Optimal { b.objective / a.objective - 1.0 } else { f64::NAN };
        println!("{name:<7} {:>13.6e} {:>13.6e} {:>10.2e} {:>8.3} {:>8.3} {:>7} {:>7} {:>6} {:>9.1e} {:>4}x{} {:?} {:?}", a.objective, b.objective, rel, a.secs, b.secs, a.pivots, b.pivots, rep.reinversions, rep.short, rep.rows, rep.cols, a.status, b.status);
    }
}
