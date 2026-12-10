//! Where it explodes: how the menu grows with the deposits it knows, how long it
//! takes to build and to solve, the rows no step ever chooses, and the prices
//! that feed on themselves (a deep mine drained by engines that burn its own
//! coal) as gravity rises.
//!
//! cargo run --profile work -p isostate-matter --example edges -- [--set name=value ...] [--world FILE] [--lp]

use isostate_matter::ages;
use isostate_matter::solve::{self, Joint};
use isostate_matter::{deposits, generate, Data, World};
use std::collections::BTreeMap;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, rest) = World::from_args(&args);
    let with_lp = rest.iter().any(|a| a == "--lp");
    let base = Data::load(world.clone());
    println!("world: {}", base.world.describe());

    // 1. growth with the deposit types known
    println!("\n1. the menu as the deposit types grow (the first k of the table):");
    println!("{:>4} {:>6} {:>7} {:>7} {:>8} {:>8} {:>9} {:>9}  largest classes", "k", "ores", "goods", "rows", "build s", "MB", "recur s", "LP Fe s");
    let full_cap = ages::ladder().into_iter().find(|c| c.name == "+ Kroll").unwrap();
    for k in [4usize, 8, 16, 32, base.deposits.len()] {
        let mut d = Data::load(world.clone());
        d.deposits.truncate(k);
        d.ores = deposits::ores(&d.deposits, &d.mins, &d.el, &d.world);
        let (m, st) = generate::bottom_up(&d);
        let allowed = m.allowed(&full_cap);
        let t = std::time::Instant::now();
        let p = solve::recursion(&m, &allowed, Joint::Whole, &vec![0.0; m.sites.len()], 20_000);
        let tr = t.elapsed().as_secs_f64();
        let mut lp_s = f64::NAN;
        if with_lp {
            if let Some(&(_, g)) = m.elements().iter().find(|x| x.0 == d.el.idx("Fe")) {
                if p.p[g].is_finite() {
                    let mut dem = vec![0.0; m.goods.len()];
                    dem[g] = 1.0;
                    let (sol, _) = solve::activity(&m, &allowed, &dem, true);
                    lp_s = sol.secs;
                }
            }
        }
        let mut classes = m.by_class();
        classes.sort_by(|a, b| b.1.cmp(&a.1));
        let top: Vec<String> = classes.iter().take(4).map(|(c, n)| format!("{c} {n}")).collect();
        println!("{:>4} {:>6} {:>7} {:>7} {:>8.3} {:>8.1} {:>9.4} {:>9.2}  {}", k, d.ores.len(), st.goods, st.rows, st.secs, st.bytes as f64 / 1e6, tr, lp_s, top.join(", "));
    }

    // 2. rows no step chooses
    let (m, _) = generate::bottom_up(&base);
    let mut chosen = vec![false; m.rows.len()];
    for cap in ages::ladder() {
        let allowed = m.allowed(&cap);
        let p = solve::recursion(&m, &allowed, Joint::Whole, &vec![0.0; m.sites.len()], 20_000);
        for r in p.best.iter().flatten() {
            chosen[*r] = true;
        }
    }
    let mut by: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (i, r) in m.rows.iter().enumerate() {
        let e = by.entry(r.class).or_default();
        e.0 += 1;
        if !chosen[i] {
            e.1 += 1;
        }
    }
    let never = chosen.iter().filter(|c| !**c).count();
    println!("\n2. rows the recursion never chooses at any step of the ladder for any good: {never} of {} ({:.0}%)", m.rows.len(), 100.0 * never as f64 / m.rows.len() as f64);
    for (c, (n, k)) in &by {
        println!("  {c:<16} {k:>5} of {n:>5}");
    }

    // 3. self-use: gravity
    for step in ["+ chemistry", "+ electricity"] {
    println!("\n3. gravity: the price of coal and what it drags (hours a kg at '{step}'):");
    println!("{:>7} {:>10} {:>10} {:>10} {:>10} {:>10} {:>8}  deepest coal ore with a price; how work is had", "g", "coal", "work MJ", "iron", "copper", "gold", "freed");
    let cap = ages::ladder().into_iter().find(|c| c.name == step).unwrap();
    for g in [9.81, 30.0, 100.0, 300.0, 1000.0, 3000.0, 10000.0] {
        let mut w = world.clone();
        w.set("g", &g.to_string()).unwrap();
        let d = Data::load(w);
        let (m, _) = generate::bottom_up(&d);
        let allowed = m.allowed(&cap);
        let p = solve::recursion(&m, &allowed, Joint::Whole, &vec![0.0; m.sites.len()], 20_000);
        let price = |name: &str| m.goods.iter().position(|x| x.name == name).map(|i| p.p[i]).unwrap_or(f64::NAN);
        let el = |s: &str| m.elements().iter().find(|x| x.0 == d.el.idx(s)).map(|x| p.p[x.1]).unwrap_or(f64::NAN);
        let freed = m.elements().iter().filter(|x| p.p[x.1].is_finite()).count();
        // the coal ores: which still have a price
        let mut deepest = String::from("none");
        let mut best_depth = -1.0;
        for (i, gd) in m.goods.iter().enumerate() {
            if gd.name.starts_with("crushed ") || !(gd.name.contains("bituminous") || gd.name.contains("anthracite") || gd.name.contains("lignite")) {
                continue;
            }
            if p.p[i].is_finite() {
                if let Some(dm) = gd.name.rsplit(", ").next().and_then(|s| s.trim_end_matches(" m").parse::<f64>().ok()) {
                    if dm > best_depth {
                        best_depth = dm;
                        deepest = format!("{} ({:.2e} h a kg)", gd.name, p.p[i]);
                    }
                }
            }
        }
        let wi = m.goods.iter().position(|x| x.name == "work").unwrap();
        let how = p.best[wi].map(|r| m.rows[r].name.clone()).unwrap_or_default();
        println!("{:>7} {:>10.3e} {:>10.3e} {:>10.3e} {:>10.3e} {:>10.3e} {:>8}  {}; {}", g, price("bituminous coal (dry and ash-free)"), price("work"), el("Fe"), el("Cu"), el("Au"), freed, deepest, how);
    }
    }
}
