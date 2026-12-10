//! Stage 4, computation: build a menu of one size, time its generation, the cost
//! recursion, the linear programme cold and warm (next year's sides from this
//! year's basis), and an iterative market like the game's, and read the
//! process's peak memory. One size a run, so that each size's memory is its own;
//! `bench curves` draws what a set of runs wrote.
//!
//!   cargo run --profile work -p isostate-matter --example bench -- size NAME [--cap 1900] [--csv FILE]
//!       [--max-pivots N] [--rounds N] [--no-lp] [--no-market] [--trace FILE]
//!   cargo run --profile work -p isostate-matter --example bench -- curves --csv FILE --out DIR
//!
//! NAME is one of `bench::SIZES` (s1-4types, s1-16types, s1-all, s1-all-x4, s2, s2-x2, s2-x5, s2-x10).

use std::io::Write;

use isostate_matter::bench::{self, SIZES};
use isostate_matter::bench_market;
use isostate_matter::lp::{Problem, Status};
use isostate_matter::picture::{palette, Image};
use isostate_matter::solve::{self, Joint};
use isostate_matter::{principles, sites_lp};

fn arg(rest: &[String], name: &str) -> Option<String> {
    rest.iter().position(|a| a == name).and_then(|i| rest.get(i + 1).cloned())
}

/// The largest profit of any column at the prices and rents, against its cost (the books).
fn books(p: &Problem, prices: &[f64], rents: &[f64]) -> f64 {
    let mut worst: f64 = 0.0;
    for j in 0..p.cost.len() {
        let rev: f64 = p.cols[j].iter().map(|&(i, a)| a * prices[i]).sum();
        let site: f64 = p.site_cols[j].iter().map(|&(k, s)| s * rents[k]).sum();
        let c = p.cost[j] + site;
        worst = worst.max((rev - c) / c.abs().max(rev.abs()).max(1e-12));
    }
    worst
}

fn status(s: Status) -> &'static str {
    match s {
        Status::Optimal => "optimal",
        Status::Infeasible => "infeasible",
        Status::Unbounded => "unbounded",
        Status::IterationLimit => "limit",
    }
}

const HEAD: &str = "size,sites,templates,goods,rows,menu_mb,gen_s,rec_s,rec_sweeps,lp_rows,lp_cols,lp_nnz,cold_s,cold_pivots,cold_status,books,\
year2_cold_s,year2_cold_pivots,warm_s,warm_pivots,warm_dual_pivots,warm_taken,warm_obj_rel,mkt_rounds_1pct,mkt_rounds_1pct_max,mkt_rounds,mkt_s,mkt_settled,mkt_median_round,mkt_last_price_err,mkt_last_hours_err,peak_mb";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, _settings, rest) = principles::Settings::from_args(&args);
    let world = if rest.iter().any(|a| a == "--earth") { world } else { isostate_matter::World { land_km2: bench::ISLAND_KM2, ..world } };
    match rest.first().map(|s| s.as_str()) {
        Some("size") => size(&rest, &world),
        Some("curves") => curves(&rest),
        _ => {
            eprintln!("bench size NAME | bench curves --csv FILE --out DIR; sizes: {}", SIZES.iter().map(|s| s.0).collect::<Vec<_>>().join(", "));
            std::process::exit(2);
        }
    }
}

fn size(rest: &[String], world: &isostate_matter::World) {
    let name = rest.get(1).expect("a size's name").clone();
    let cap_name = arg(rest, "--cap").unwrap_or_else(|| "1900".into());
    let cap = principles::step(&cap_name);
    let max_piv: Option<usize> = arg(rest, "--max-pivots").map(|v| v.parse().unwrap());
    let rounds: usize = arg(rest, "--rounds").map(|v| v.parse().unwrap()).unwrap_or(2000);
    let with_lp = !rest.iter().any(|a| a == "--no-lp");
    let with_market = !rest.iter().any(|a| a == "--no-market");

    let mut b = bench::build(&name, world);
    if rest.iter().any(|a| a == "--single") {
        // rows with one output only (stage 1's `--single`): no joint production anywhere
        let before = b.menu.rows.len();
        b.menu.rows.retain(|r| r.outs.len() == 1);
        eprintln!("single-output rows only: {} of {before}", b.menu.rows.len());
    }
    let mb = isostate_matter::generate::bytes(&b.menu) as f64 / 1e6;
    eprintln!("{name}: {} goods, {} rows, {} sites, built in {:.2} s, {:.1} MB", b.menu.goods.len(), b.menu.rows.len(), b.menu.sites.len(), b.gen_s, mb);
    // the recursion at the step, rents at nought
    let allowed = b.menu.allowed(&cap);
    let t = std::time::Instant::now();
    let pr = solve::recursion(&b.menu, &allowed, Joint::Whole, &vec![0.0; b.menu.sites.len()], 50_000);
    let rec_s = t.elapsed().as_secs_f64();
    eprintln!("recursion: {} sweeps, {:.4} s, converged {}", pr.sweeps, rec_s, pr.converged);
    let mut line = vec![name.clone(), b.sites.to_string(), b.templates.to_string(), b.menu.goods.len().to_string(), b.menu.rows.len().to_string(),
        format!("{mb:.2}"), format!("{:.3}", b.gen_s), format!("{rec_s:.5}"), pr.sweeps.to_string()];
    if with_lp {
        let dem = bench::demand(&b, &cap, &cap_name, rest.iter().any(|a| a == "--every-element"));
        if !rest.iter().any(|a| a == "--keep-walls") {
            // rows near their wall (a member carrying itself, a self-input past nine tenths of what it
            // makes) put net coefficients of a thousandth beside ones of a thousand in a column: both
            // simplexes lose their feasibility on them, the recursion's closed form does not
            let before = b.menu.rows.len();
            b.menu.rows.retain(|r| principles::self_share(r) <= 0.9);
            eprintln!("rows near their wall left out of the programme: {}", before - b.menu.rows.len());
        }
        let lifted = if rest.iter().any(|a| a == "--all-caps") { 0 } else { bench::lift_caps(&mut b.menu, &dem) };
        eprintln!("capacities lifted (cannot bind): {lifted} of {}", b.menu.sites.len());
        let n_abroad = bench::add_abroad(&mut b.menu, &cap, &dem);
        let allowed = b.menu.allowed(&cap);
        let (prob, goods, rows, _capped) = sites_lp::menu_problem(&b.menu, &allowed, &dem);
        let nnz: usize = prob.cols.iter().map(|c| c.len()).sum::<usize>() + prob.site_cols.iter().map(|c| c.len()).sum::<usize>();
        eprintln!("programme: {} goods and {} sites by {} columns ({} from abroad), {} non-zeros", prob.demand.len(), prob.cap.len(), prob.cost.len(), n_abroad, nnz);
        if rest.iter().any(|a| a == "--dense") {
            let s = isostate_matter::lp::solve(&prob);
            eprintln!("dense: {} in {} pivots, {:.2} s, hours {:.4e}", status(s.status), s.pivots, s.secs, s.objective);
        }
        let (sol, rep) = sites_lp::solve_limited(&prob, max_piv);
        let bk = if sol.status == Status::Optimal { books(&prob, &sol.prices, &sol.rents) } else { f64::NAN };
        let abroad_h: f64 = rows.iter().enumerate().filter(|(_, ri)| b.menu.rows[**ri].class == "abroad").map(|(k, &ri)| sol.x[k] * b.menu.rows[ri].hours()).sum();
        let binding = sol.rents.iter().filter(|&&r| r > 1e-12).count();
        eprintln!("cold: {} in {} pivots, {:.2} s, hours {:.4e} ({:.1} per cent from abroad), books {bk:.1e}, {} sites with a rent, short {:.1e}",
            status(sol.status), sol.pivots, sol.secs, sol.objective, 100.0 * abroad_h / sol.objective.max(1e-300), binding, rep.short);
        eprintln!("  (retries {}, repairs {}, dual pivots {}, lost {}, most negative {:.1e}, dropped {}, phase one {})", rep.retries, rep.repairs, rep.dual_pivots, rep.lost,
            rep.negative, rep.dropped, rep.phase1_pivots);
        line.extend([prob.demand.len().to_string() + "+" + &prob.cap.len().to_string(), prob.cost.len().to_string(), nnz.to_string(), format!("{:.3}", sol.secs),
            sol.pivots.to_string(), status(sol.status).into(), format!("{bk:.1e}")]);
        // next year: the same shape, its sides moved; cold, then warm from this year's basis
        if sol.status == Status::Optimal {
            let (d2, c2) = bench::next_year(&prob.demand, &prob.cap, 1);
            let prob2 = Problem { cols: prob.cols.clone(), site_cols: prob.site_cols.clone(), cost: prob.cost.clone(), demand: d2, cap: c2 };
            let (s2, _) = sites_lp::solve_limited(&prob2, max_piv);
            let (w2, wrep) = sites_lp::solve_warm(&prob2, &rep.basis, max_piv);
            let rel = (w2.objective - s2.objective).abs() / s2.objective.abs().max(1e-300);
            eprintln!("year two: cold {} pivots {:.2} s; warm {} pivots ({} dual) {:.3} s, taken {}, {}; objectives differ by {rel:.1e}",
                s2.pivots, s2.secs, w2.pivots, wrep.dual_pivots, w2.secs, wrep.warm, status(w2.status));
            line.extend([format!("{:.3}", s2.secs), s2.pivots.to_string(), format!("{:.4}", w2.secs), w2.pivots.to_string(), wrep.dual_pivots.to_string(),
                wrep.warm.to_string(), format!("{rel:.1e}")]);
        } else {
            line.extend(std::iter::repeat_n(String::new(), 7));
        }
        if with_market && sol.status == Status::Optimal {
            // each column's main good among the programme's goods
            let mut gpos = vec![usize::MAX; b.menu.goods.len()];
            for (k, &g) in goods.iter().enumerate() {
                gpos[g] = k;
            }
            let main: Vec<usize> = rows.iter().map(|&ri| gpos[b.menu.rows[ri].main]).collect();
            let theta: f64 = arg(rest, "--theta").map(|v| v.parse().unwrap()).unwrap_or(0.0);
            let lambda: f64 = arg(rest, "--lambda").map(|v| v.parse().unwrap()).unwrap_or(0.5);
            let credit = !rest.iter().any(|a| a == "--no-credit");
            let mk = bench_market::run(&prob, &main, &sol.prices, sol.objective, lambda, theta, credit, rounds);
            eprintln!("market: within 1 per cent (weighted prices and hours) after {:?} rounds, every demanded price after {:?}; {} rounds in {:.2} s, {} ran away",
                mk.to_1pct, mk.to_1pct_max, mk.rounds, mk.secs, mk.blown);
            let settled: Vec<String> = mk.settled.iter().map(|(k, r)| format!("{} {}", b.menu.goods[goods[*k]].name, r.map(|v| v.to_string()).unwrap_or("never".into()))).collect();
            eprintln!("  settled within 1 per cent from round: {}", settled.join("; "));
            let n_settled = mk.settled.iter().filter(|x| x.1.is_some()).count();
            let n_demanded = mk.settled.len();
            let mut rs: Vec<usize> = mk.settled.iter().filter_map(|x| x.1).collect();
            rs.sort();
            let median_settle = rs.get(rs.len() / 2).copied();
            if rest.iter().any(|a| a == "--explain") {
                let mut errs: Vec<(f64, usize)> = (0..goods.len()).filter(|&k| prob.demand[k] > 0.0 && sol.prices[k] > 0.0)
                    .map(|k| ((mk.prices[k] - sol.prices[k]).abs() / sol.prices[k], k)).collect();
                errs.sort_by(|a, b| b.0.total_cmp(&a.0));
                // the goods the programme uses most, by value, whose market price is furthest from its own
                let mut used = vec![0.0; goods.len()];
                for (c, col) in prob.cols.iter().enumerate() {
                    for &(i, a) in col {
                        if a < 0.0 {
                            used[i] -= a * sol.x[c];
                        }
                    }
                }
                let mut gap: Vec<(f64, usize)> = (0..goods.len()).map(|k| ((mk.prices[k] - sol.prices[k]).abs() * used[k], k)).collect();
                gap.sort_by(|a, b| b.0.total_cmp(&a.0));
                for (v, k) in gap.iter().take(10) {
                    eprintln!("  used: {:<40} programme {:>11.4e} market {:>11.4e} used {:>9.3e} gap in hours {:>9.3e}", b.menu.goods[goods[*k]].name, sol.prices[*k], mk.prices[*k], used[*k], v);
                }
                for (e, k) in errs.iter().take(12) {
                    let g = goods[*k];
                    let from_abroad: f64 = rows.iter().enumerate().filter(|(_, ri)| b.menu.rows[**ri].class == "abroad" && b.menu.rows[**ri].main == g).map(|(c, _)| sol.x[c]).sum();
                    eprintln!("  {:<40} programme {:>11.4e} market {:>11.4e} error {:>8.2e} demand {:>9.3e} abroad {:>9.3e}", b.menu.goods[g].name, sol.prices[*k], mk.prices[*k], e,
                        prob.demand[*k], from_abroad);
                }
            }
            if let Some(f) = arg(rest, "--trace") {
                let mut w = std::fs::File::create(&f).unwrap();
                writeln!(w, "round,weighted_price_err,max_price_err,hours_err").unwrap();
                for (i, t) in mk.trace.iter().enumerate() {
                    writeln!(w, "{},{:.6e},{:.6e},{:.6e}", i + 1, t.0, t.1, t.2).unwrap();
                }
            }
            line.extend([mk.to_1pct.map(|r| r.to_string()).unwrap_or("-".into()), mk.to_1pct_max.map(|r| r.to_string()).unwrap_or("-".into()), mk.rounds.to_string(),
                format!("{:.3}", mk.secs), format!("{n_settled}/{n_demanded}"), median_settle.map(|r| r.to_string()).unwrap_or("-".into()),
                format!("{:.3}", mk.trace.last().map(|t| t.0).unwrap_or(f64::NAN)), format!("{:.3}", mk.trace.last().map(|t| t.2).unwrap_or(f64::NAN))]);
        } else {
            line.extend(std::iter::repeat_n(String::new(), 8));
        }
    } else {
        line.extend(std::iter::repeat_n(String::new(), 22));
    }
    let peak = bench::peak_bytes() as f64 / 1e6;
    eprintln!("peak working set {peak:.0} MB");
    line.push(format!("{peak:.0}"));
    let text = line.join(",");
    println!("{text}");
    if let Some(f) = arg(rest, "--csv") {
        let new = !std::path::Path::new(&f).exists();
        let mut w = std::fs::OpenOptions::new().create(true).append(true).open(&f).unwrap();
        if new {
            writeln!(w, "{HEAD}").unwrap();
        }
        writeln!(w, "{text}").unwrap();
    }
}

/// The timing curves: seconds against the menu's rows, log on both axes, one line a method.
fn curves(rest: &[String]) {
    let csv = arg(rest, "--csv").expect("--csv");
    let out = arg(rest, "--out").expect("--out");
    let text = std::fs::read_to_string(&csv).unwrap();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    let col = |n: &str| head.iter().position(|h| *h == n).unwrap_or_else(|| panic!("no column {n}"));
    let rows: Vec<Vec<String>> = lines.map(|l| l.split(',').map(|s| s.to_string()).collect()).collect();
    let num = |r: &Vec<String>, n: &str| r.get(col(n)).and_then(|v| v.parse::<f64>().ok());
    // (label, x column, y column)
    let series: [(&str, &str, &str); 6] = [
        ("generate the menu", "rows", "gen_s"),
        ("recursion, fixed point", "rows", "rec_s"),
        ("programme, cold", "rows", "cold_s"),
        ("programme, next year cold", "rows", "year2_cold_s"),
        ("programme, next year warm", "rows", "warm_s"),
        ("market, all its rounds (none came within 1 %)", "rows", "mkt_s"),
    ];
    let (w, h) = (1200usize, 760usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    let (x0, y0, x1, y1) = (110i64, 70i64, 1150i64, 650i64);
    let (lx0, lx1) = (3.0f64, 6.0f64); // 1e3 .. 1e6 rows
    let (ly0, ly1) = (-5.0f64, 4.0f64); // 1e-5 .. 1e4 s
    let px = |x: f64| x0 + ((x.log10() - lx0) / (lx1 - lx0) * (x1 - x0) as f64) as i64;
    let py = |y: f64| y1 - ((y.log10().clamp(ly0, ly1) - ly0) / (ly1 - ly0) * (y1 - y0) as f64) as i64;
    img.text(110, 20, "MATTER: SECONDS AGAINST THE MENU'S ROWS (LOG BOTH WAYS), ONE PROCESS A SIZE", 3, [20, 20, 20]);
    for e in (lx0 as i32)..=(lx1 as i32) {
        let x = px(10f64.powi(e));
        img.line(x, y0, x, y1, [225, 225, 225]);
        img.text(x as usize - 20, y1 as usize + 12, &format!("1E{e}"), 3, [60, 60, 60]);
    }
    for e in (ly0 as i32)..=(ly1 as i32) {
        let y = py(10f64.powi(e));
        img.line(x0, y, x1, y, [225, 225, 225]);
        img.text(20, y as usize - 6, &format!("1E{e} S"), 3, [60, 60, 60]);
    }
    // one second, one minute
    for (s, l) in [(1.0, "A SECOND"), (60.0, "A MINUTE")] {
        let y = py(s);
        img.thick(x0, y, x1, y, 2, [170, 170, 170]);
        img.text(x1 as usize - 120, y as usize - 18, l, 3, [120, 120, 120]);
    }
    img.frame(x0, y0, x1, y1, [40, 40, 40]);
    img.text(560, 700, "ROWS OF THE MENU", 3, [40, 40, 40]);
    img.text(110, 728, "HOLLOW: THE PROGRAMME DID NOT SOLVE (ITS PIVOT LIMIT OR A LOST FEASIBILITY), TIME TO GIVING UP", 2, [90, 90, 90]);
    for (si, (label, xc, yc)) in series.iter().enumerate() {
        let c = palette(si);
        // a programme that did not solve is drawn hollow and left out of the line
        let solved = |r: &Vec<String>| !yc.contains("cold") || r.get(col("cold_status")).is_some_and(|v| v == "optimal");
        for r in rows.iter().filter(|r| !solved(r)) {
            if let (Some(x), Some(y)) = (num(r, xc), num(r, yc)) {
                img.frame(px(x) - 7, py(y) - 7, px(x) + 7, py(y) + 7, c);
                img.frame(px(x) - 6, py(y) - 6, px(x) + 6, py(y) + 6, c);
            }
        }
        let mut pts: Vec<(f64, f64)> = rows.iter().filter(|r| solved(r)).filter_map(|r| Some((num(r, xc)?, num(r, yc)?))).filter(|p| p.0 > 0.0 && p.1 > 0.0).collect();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        for w2 in pts.windows(2) {
            img.thick(px(w2[0].0), py(w2[0].1), px(w2[1].0), py(w2[1].1), 3, c);
        }
        for p in &pts {
            img.rect(px(p.0) - 5, py(p.1) - 5, px(p.0) + 5, py(p.1) + 5, c);
        }
        let ly = 90 + si * 26;
        img.rect(140, ly as i64, 170, ly as i64 + 12, c);
        img.text(180, ly, label, 3, c);
    }
    let path = std::path::Path::new(&out).join("matter-4-timings.png");
    img.save(&path).unwrap();
    println!("{}", path.display());
}
