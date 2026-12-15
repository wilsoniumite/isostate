//! The linear programmes the solver is measured on (docs/designs/matter-solver.md): the decades' programmes
//! of history's check (the year's basket, the year's capacities, the sparse simplex), and a battery of 32
//! single-good programmes on Earth's menu at history's capability of 1750, 1800, 1850 and 1900.
//!
//! cargo run --profile work -p isostate-matter --example lp_battery -- decades [--land FILE] [--run] [--why] [--years 1800,1850]
//! cargo run --profile work -p isostate-matter --example lp_battery -- battery [--years 1900] [--keys electricity]
//!
//! decades: each decade's programme, its status by lp::check, the check's four figures, the pivots, the
//! factorisations, the columns a factorisation found dependent, the largest residual after one; with --run, the
//! run's hours too (history::solve_year, the recursion with rents) and the ratio LP / run; with --why, the year's
//! largest demands, the sites the run left full and the rows that take the most hours.
//! battery: for each programme the dense simplex alone, the sparse one alone, and lp::solve (dense, then the
//! sparse one's answer if it passes), each with its status and hours, and the count of Optimal answers.

use isostate_matter::lp::{self, Status};
use isostate_matter::principles::Settings;
use isostate_matter::sites_land::Land;
use isostate_matter::{history, sites_lp, worlds};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let years = |def: &[i32]| -> Vec<i32> { get("--years").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(def.to_vec()) };
    let land: Option<Land> = get("--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let e = worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), land.as_ref(), &Settings::default());
    println!("region: {}; menu {} goods, {} rows", if let Some(l) = &land { format!("played area of seed {}", l.seed) } else { "the generic endowment".into() }, e.m.goods.len(), e.m.rows.len());
    match args.first().map(|s| s.as_str()) {
        Some("decades") => {
            let run = args.iter().any(|a| a == "--run");
            let why = args.iter().any(|a| a == "--why");
            println!("{:>5} {:>6} {:>14} {:>7} {:>7} {:>13} {:>13} {:>8} {:>8} {:>8} {:>8} {:>8} {:>6} {:>5} {:>8} {:>7}", "year", "rows", "status", "pivots", "secs", "LP hours", "run hours", "LP/run",
                "primal", "sign", "dual", "gap", "facts", "drop", "residual", "repairs");
            let opts = history::Opts::default();
            for y in years(&[1750, 1800, 1850, 1900, 1950, 2000, 2050]) {
                let (sol, rep, n, _) = history::check_lp(&e.m, &e.top, y);
                let v = (run || why).then(|| history::solve_year(&e.m, &e.top, y, &opts));
                let run_h = v.as_ref().map_or(f64::NAN, |v| e.m.rows.iter().enumerate().map(|(r, row)| v.x[r] * row.hours()).sum());
                if why {
                    // what the year asks and what the run found full: the largest demands, the sites the run's
                    // tatonnement left at or over their capacity, and the rows that take the most hours
                    let v = v.as_ref().unwrap();
                    let mut d: Vec<(f64, usize)> = v.demand.iter().enumerate().filter(|x| *x.1 > 0.0).map(|(g, &q)| (q, g)).collect();
                    d.sort_by(|a, b| b.0.total_cmp(&a.0));
                    for &(q, g) in d.iter().take(4) {
                        println!("  {y} demand {:<40} {q:.3e}, the run's price {:.3e} h", e.m.goods[g].name, v.p.p[g]);
                    }
                    let mut full: Vec<(f64, usize)> = (0..e.m.sites.len()).filter_map(|s| v.caps[s].filter(|c| *c > 0.0).map(|c| (v.used[s] / c, s))).filter(|x| x.0 > 0.99).collect();
                    full.sort_by(|a, b| b.0.total_cmp(&a.0));
                    for &(u, s) in full.iter().take(6) {
                        println!("  {y} site {:<40} used {u:.4} of its capacity {:.3e} {}, rent {:.3e} h", e.m.sites[s].name, v.caps[s].unwrap(), e.m.sites[s].unit, v.rent[s]);
                    }
                    let mut h: Vec<(f64, usize)> = e.m.rows.iter().enumerate().map(|(r, row)| (v.x[r] * row.hours(), r)).filter(|x| x.0 > 0.0).collect();
                    h.sort_by(|a, b| b.0.total_cmp(&a.0));
                    for &(hh, r) in h.iter().take(4) {
                        println!("  {y} row {:<60} {hh:.3e} h", e.m.rows[r].name);
                    }
                    println!("  {y} the run: worst use against capacity {:.4}, ore mined past capacity {:.3}, unmet goods {}, settled {}", v.worst, v.excess_ore, v.unmet.len(), v.settled);
                }
                let c = sol.check;
                println!("{:>5} {:>6} {:>14} {:>7} {:>7.1} {:>13.6e} {:>13.6e} {:>8.4} {:>8.1e} {:>8.1e} {:>8.1e} {:>8.1e} {:>6} {:>5} {:>8.1e} {:>7}", y, n, format!("{:?}", sol.status), sol.pivots, sol.secs, sol.objective, run_h,
                    sol.objective / run_h, c.primal, c.sign, c.dual, c.gap, rep.reinversions, rep.dropped, rep.residual, rep.repairs);
            }
        }
        Some("battery") => battery(&e, &years(&[1750, 1800, 1850, 1900]), get("--keys")),
        _ => println!("say decades or battery"),
    }
}

fn battery(e: &worlds::Setup, years: &[i32], only: Option<String>) {
    let all = ["mat:wrought_iron", "mat:cast_iron", "mat:steel_025", "mat:brass", "mat:brickwork_lime", "mat:hardwood", "prod:viaduct:30", "electricity"];
    let keys: Vec<&str> = all.iter().copied().filter(|k| only.as_ref().map_or(true, |o| o.split(',').any(|x| x == *k))).collect();
    let (mut n, mut dense_ok, mut sparse_ok, mut ok, mut false_optima) = (0, 0, 0, 0, 0);
    let mut secs = 0.0;
    let show = |s: &lp::Solution| if s.status == Status::Optimal { format!("Optimal {:.6e}", s.objective) } else { format!("{:?}", s.status) };
    for &year in years {
        let cap = history::capability(year, &e.top);
        let allowed = e.m.allowed(&cap);
        for &k in &keys {
            let Some(g) = e.m.good(k) else { continue };
            let mut demand = vec![0.0; e.m.goods.len()];
            demand[g] = 1.0;
            let (prob, _, _, _) = sites_lp::menu_problem(&e.m, &allowed, &demand);
            n += 1;
            let d = lp::dense(&prob);
            let (sp, rep) = sites_lp::solve(&prob);
            let t = std::time::Instant::now();
            let s = lp::solve(&prob);
            secs += t.elapsed().as_secs_f64();
            // whatever a solver says, an Optimal is read again against the problem: a false optimum is counted
            for x in [&d, &sp, &s] {
                if x.status == Status::Optimal && !lp::check(&prob, &x.x, &x.prices, &x.rents).passes() {
                    false_optima += 1;
                }
            }
            dense_ok += (d.status == Status::Optimal) as usize;
            sparse_ok += (sp.status == Status::Optimal) as usize;
            ok += (s.status == Status::Optimal) as usize;
            let c = s.check;
            println!("{year} {k:>20} cols {:>5} | dense {:<22} | sparse {:<22} facts {:>3} drop {:>2} | solve {:<22} {:>6.2} s | check {:.1e} {:.1e} {:.1e} {:.1e}", prob.cost.len(), show(&d), show(&sp),
                rep.reinversions, rep.dropped, show(&s), s.secs, c.primal, c.sign, c.dual, c.gap);
        }
    }
    println!("programmes {n}: dense alone Optimal {dense_ok}; sparse alone Optimal {sparse_ok}; lp::solve Optimal {ok}, not {}; false optima {false_optima}; lp::solve's seconds {secs:.1}", n - ok);
}
