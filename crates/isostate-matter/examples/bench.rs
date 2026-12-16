//! Stage 4, computation: build a menu of one size, time its generation, the cost
//! recursion, the linear programme cold and warm (next year's sides from this
//! year's basis), and an iterative market like the game's, and read the
//! process's peak memory. One size a run, so that each size's memory is its own;
//! `bench curves` draws what a set of runs wrote.
//!
//!   cargo run --profile work -p isostate-matter --example bench -- size NAME [--cap 1900] [--csv FILE]
//!       [--max-pivots N] [--rounds N] [--no-lp] [--no-market] [--trace FILE]
//!   cargo run --profile work -p isostate-matter --example bench -- curves --csv FILE --out DIR
//!   cargo run --profile work -p isostate-matter --example bench -- size NAME --rule textbook [--market-csv FILE]
//!       [--traces DIR] [--steps 1750,1800,1850,1900,1950,2000] [--measured 1900] [--smoothing game|small|middle|both|all]
//!       [--rounds N] [--repeat N]
//!   cargo run --profile work -p isostate-matter --example bench -- market-curves --traces DIR --out FILE
//!       [--sizes s1-4types,s1-all,s2]
//!
//! `--rule textbook` runs the textbook market (`bench_market::textbook`, docs/designs/matter-market.md):
//! the chain of steps warm from 1750's cold start, then at the measured step the shock and the cold
//! start, at each smoothing, and the old rule's 300 rounds on the measured step for the pictures.
//!
//! NAME is one of `bench::SIZES` (s1-4types, s1-16types, s1-all, s1-all-x4, s2, s2-x2, s2-x5, s2-x10).

use std::collections::HashMap;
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
        Status::NotOptimal => "not optimal",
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
        Some("market-curves") => market_curves(&rest),
        _ => {
            eprintln!("bench size NAME [--rule old|textbook] | bench curves --csv FILE --out DIR | bench market-curves --traces DIR --out FILE; sizes: {}",
                SIZES.iter().map(|s| s.0).collect::<Vec<_>>().join(", "));
            std::process::exit(2);
        }
    }
}

fn size(rest: &[String], world: &isostate_matter::World) {
    match arg(rest, "--rule").as_deref() {
        None | Some("old") => {}
        Some("textbook") => return market(rest, world),
        Some(r) => panic!("no rule {r}: old (the default) or textbook"),
    }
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

/// A state carried from one step to the next by the menu's own numbers: prices by good, rents by site,
/// activities by row (a row from abroad by the good it brings in).
struct Carried {
    prices: HashMap<usize, f64>,
    rents: HashMap<usize, f64>,
    activity: HashMap<usize, f64>,
}

/// A column's key across steps: its menu row below `base_rows`, or a row from abroad by its good.
fn col_key(st: &bench::Step, c: usize) -> usize {
    let ri = st.rows[c];
    if ri < st.base_rows { ri } else { usize::MAX / 2 + st.menu.rows[ri].main }
}

fn carry(st: &bench::Step, prices: &[f64], rents: &[f64], activity: &[f64]) -> Carried {
    Carried {
        prices: st.goods.iter().zip(prices).map(|(&g, &p)| (g, p)).collect(),
        rents: st.capped.iter().zip(rents).map(|(&k, &r)| (k, r)).collect(),
        activity: (0..st.rows.len()).map(|c| (col_key(st, c), activity[c])).collect(),
    }
}

/// A carried state laid onto a step: the start, the supply scale (the carried activity, no less than
/// `COLD_SCALE`), and the counts of columns new at the step and of columns that ran below the floor.
fn onto(c: &Carried, st: &bench::Step) -> (bench_market::Start, Vec<f64>, usize, usize) {
    let prices = st.goods.iter().map(|g| c.prices.get(g).copied().unwrap_or(bench_market::COLD_PRICE)).collect();
    let rents = st.capped.iter().map(|k| c.rents.get(k).copied().unwrap_or(0.0)).collect();
    let (mut new, mut idle) = (0, 0);
    let mut activity = Vec::with_capacity(st.rows.len());
    let mut scale = Vec::with_capacity(st.rows.len());
    for col in 0..st.rows.len() {
        match c.activity.get(&col_key(st, col)) {
            Some(&a) => {
                activity.push(a);
                if a < bench_market::COLD_SCALE {
                    idle += 1;
                }
                scale.push(a.max(bench_market::COLD_SCALE));
            }
            None => {
                new += 1;
                activity.push(0.0);
                scale.push(bench_market::COLD_SCALE);
            }
        }
    }
    (bench_market::Start { prices, rents, activity }, scale, new, idle)
}

const MARKET_HEAD: &str = "size,rule,smoothing,start,step,goods,sites,cols,joint_cols,programme,rounds,to_1pct,to_1pct_max,within_from,at_rest,secs,ms_round,\
price_err,price_max_err,hours_err,qty_err,qty_single_err,qty_joint_err,joint_value_err,rent_err,new_cols,idle_cols,free_goods,programme_free_goods,books_goods,books_rows,least_term,\
sweeps_mean,sweeps_most,unsettled_months";

/// One run of the textbook market: its line for `--market-csv`, its trace for `--traces`, a line on stderr.
#[allow(clippy::too_many_arguments)]
fn report(rest: &[String], size: &str, sm_name: &str, start: &str, st: &bench::Step, r: &bench_market::Textbook, new: usize, idle: usize) {
    let p = &st.problem;
    let optimal = st.solution.status == Status::Optimal;
    let joint = (0..p.cost.len()).filter(|&j| p.cols[j].iter().any(|&(i, a)| a > 0.0 && i != st.main[j])).count();
    let free = r.prices.iter().filter(|&&x| x <= bench_market::PRICE_FLOOR).count();
    let prog_free = if optimal { st.solution.prices.iter().filter(|&&x| x <= 1e-12).count().to_string() } else { String::new() };
    let o = |v: Option<usize>| v.map(|x| x.to_string()).unwrap_or("-".into());
    let end = r.trace.last().copied();
    let e = |f: fn(&bench_market::Measures) -> f64| end.map(|m| format!("{:.4e}", f(&m))).unwrap_or_default();
    let line = [size.to_string(), "textbook".into(), sm_name.into(), start.into(), st.name.clone(), p.demand.len().to_string(), p.cap.len().to_string(),
        p.cost.len().to_string(), joint.to_string(), status(st.solution.status).into(), r.rounds.to_string(),
        if optimal { o(r.to_1pct) } else { String::new() }, if optimal { o(r.to_1pct_max) } else { String::new() },
        if optimal { o(r.within_from) } else { String::new() }, o(r.at_rest), format!("{:.4}", r.secs), format!("{:.5}", 1e3 * r.secs / r.rounds.max(1) as f64),
        e(|m| m.price), e(|m| m.price_max), e(|m| m.hours), e(|m| m.quantity), e(|m| m.quantity_single), e(|m| m.quantity_joint), e(|m| m.joint_value), e(|m| m.rent),
        new.to_string(), idle.to_string(), free.to_string(), prog_free, format!("{:.1e}", r.books_goods), format!("{:.1e}", r.books_rows), format!("{:.1e}", r.least_term),
        format!("{:.1}", r.sweeps_total as f64 / r.rounds.max(1) as f64), r.sweeps_most.to_string(), r.unsettled_months.to_string()].join(",");
    eprintln!("textbook {sm_name} {start} {}: {} rounds ({:.1} years), within 1 per cent from {} to {}, at rest {}; end errors prices {} hours {} quantities {} (joint {}) joint value {} rents {}; \
{new} new and {idle} idle columns at the floor scale; {free} goods free",
        st.name, r.rounds, r.rounds as f64 / 12.0, o(r.to_1pct), o(r.within_from), o(r.at_rest), e(|m| m.price), e(|m| m.hours), e(|m| m.quantity), e(|m| m.quantity_joint),
        e(|m| m.joint_value), e(|m| m.rent));
    if let Some(f) = arg(rest, "--market-csv") {
        let new_file = !std::path::Path::new(&f).exists();
        let mut w = std::fs::OpenOptions::new().create(true).append(true).open(&f).unwrap();
        if new_file {
            writeln!(w, "{MARKET_HEAD}").unwrap();
        }
        writeln!(w, "{line}").unwrap();
    }
    if let Some(d) = arg(rest, "--traces") {
        if !r.trace.is_empty() {
            let mut w = std::fs::File::create(std::path::Path::new(&d).join(format!("{size}-{sm_name}-{start}-{}.csv", st.name))).unwrap();
            writeln!(w, "round,price,price_max,hours,quantity,quantity_single,quantity_joint,joint_value,rent").unwrap();
            for (i, m) in r.trace.iter().enumerate() {
                writeln!(w, "{},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e}", i + 1, m.price, m.price_max, m.hours, m.quantity, m.quantity_single, m.quantity_joint,
                    m.joint_value, m.rent).unwrap();
            }
        }
    }
}

/// `--explain`: the goods and rows furthest from the programme at the end of a run.
fn explain(st: &bench::Step, r: &bench_market::Textbook) {
    let p = &st.problem;
    let s = &st.solution;
    let ok = s.status == Status::Optimal;
    let gname = |i: usize| st.menu.goods[st.goods[i]].name.clone();
    let rname = |j: usize| st.menu.rows[st.rows[j]].name.clone();
    let mut g: Vec<(f64, usize)> = (0..p.demand.len()).map(|i| (r.prices[i].max(if ok { s.prices[i] } else { 0.0 }), i)).collect();
    g.sort_by(|a, b| b.0.total_cmp(&a.0));
    for &(_, i) in g.iter().take(8) {
        eprintln!("    price {:<56} market {:>11.4e} programme {:>11.4e} demand {:>10.3e}", gname(i), r.prices[i], if ok { s.prices[i] } else { f64::NAN }, p.demand[i]);
    }
    let mut c: Vec<(f64, usize)> = (0..p.cost.len()).map(|j| (p.cost[j] * (r.activity[j] - if ok { s.x[j] } else { 0.0 }).abs(), j)).collect();
    c.sort_by(|a, b| b.0.total_cmp(&a.0));
    for &(h, j) in c.iter().take(8) {
        eprintln!("    row {:<58} ran {:>11.4e} hands {:>11.4e} programme {:>11.4e} hours a unit {:>10.3e} gap in hours {:>10.3e}", rname(j), r.activity[j], r.hands[j],
            if ok { s.x[j] } else { f64::NAN }, p.cost[j], h);
    }
}

/// The co-products at nought at the end of a run: the goods made only beside another row's main good
/// (by-products of every row that makes them), with the market's price and the programme's, and how
/// many sit at the floor in each.
fn co_products(st: &bench::Step, r: &bench_market::Textbook) {
    let p = &st.problem;
    let ng = p.demand.len();
    let (mut as_main, mut as_by) = (vec![false; ng], vec![false; ng]);
    for j in 0..p.cost.len() {
        for &(i, a) in &p.cols[j] {
            if a > 0.0 {
                if i == st.main[j] { as_main[i] = true } else { as_by[i] = true }
            }
        }
    }
    let co: Vec<usize> = (0..ng).filter(|&i| as_by[i] && !as_main[i]).collect();
    let optimal = st.solution.status == Status::Optimal;
    let both = co.iter().filter(|&&i| r.prices[i] <= bench_market::PRICE_FLOOR && optimal && st.solution.prices[i] <= 1e-12).count();
    let market_only = co.iter().filter(|&&i| r.prices[i] <= bench_market::PRICE_FLOOR && !(optimal && st.solution.prices[i] <= 1e-12)).count();
    let prog_only = co.iter().filter(|&&i| r.prices[i] > bench_market::PRICE_FLOOR && optimal && st.solution.prices[i] <= 1e-12).count();
    eprintln!("  co-products (made only beside another row's main good) at {}: {}; at nought in both {both}, in the market alone {market_only}, in the programme alone {prog_only}",
        st.name, co.len());
    for &i in &co {
        let pp = if optimal { format!("{:.4e}", st.solution.prices[i]) } else { "-".into() };
        eprintln!("    {:<60} market {:>11.4e} programme {:>11}", st.menu.goods[st.goods[i]].name, r.prices[i], pp);
    }
}

/// `size NAME --rule textbook`: the chain warm from 1750, then the shock and the cold start at the
/// measured step, at each smoothing; the time a round; the old rule's 300 rounds for the pictures.
fn market(rest: &[String], world: &isostate_matter::World) {
    use bench_market::{Smoothing, Start};
    let name = rest.get(1).expect("a size's name").clone();
    let steps: Vec<String> = arg(rest, "--steps").unwrap_or_else(|| "1750,1800,1850,1900,1950,2000".into()).split(',').map(|s| s.to_string()).collect();
    let measured = arg(rest, "--measured").unwrap_or_else(|| "1900".into());
    let rounds: usize = arg(rest, "--rounds").map(|v| v.parse().unwrap()).unwrap_or(bench_market::ROUNDS);
    let repeat: usize = arg(rest, "--repeat").map(|v| v.parse().unwrap()).unwrap_or(5);
    let smoothings: Vec<(&str, Smoothing)> = match arg(rest, "--smoothing").as_deref() {
        Some("game") => vec![("game", Smoothing::game())],
        Some("small") => vec![("small", Smoothing::small())],
        Some("middle") => vec![("middle", Smoothing::middle())],
        Some("effective") => vec![("game-eff", Smoothing::game().effective()), ("small-eff", Smoothing::small().effective()),
            ("middle-eff", Smoothing::middle().effective())],
        Some("both") => vec![("game", Smoothing::game()), ("small", Smoothing::small())],
        None | Some("all") => vec![("game", Smoothing::game()), ("small", Smoothing::small()), ("middle", Smoothing::middle())],
        Some(s) => panic!("no smoothing {s}: game, small, middle, both (game and small) or all"),
    };
    let b = bench::build(&name, world);
    eprintln!("{name}: {} goods, {} rows, {} sites; rule textbook; steps {}; measured at {measured}; limit {rounds} rounds ({} years)", b.menu.goods.len(),
        b.menu.rows.len(), b.menu.sites.len(), steps.join(", "), rounds / 12);
    // each step's programme from its own copy of the menu
    let progs: Vec<bench::Step> = steps.iter().map(|s| bench::step_programme(&b, s, 1.0)).collect();
    for st in &progs {
        eprintln!("  {}: programme {} goods and {} sites by {} columns ({} from abroad), {}, hours {:.4e}", st.name, st.problem.demand.len(), st.problem.cap.len(),
            st.problem.cost.len(), st.abroad, status(st.solution.status), st.solution.objective);
    }
    let mi = progs.iter().position(|s| s.name == measured).expect("the measured step among the steps");
    let shocked = bench::step_programme(&b, &measured, bench_market::SHOCK);
    eprintln!("  {measured} shocked (demand times {}): {} goods and {} sites by {} columns, {}, hours {:.4e}", bench_market::SHOCK, shocked.problem.demand.len(),
        shocked.problem.cap.len(), shocked.problem.cost.len(), status(shocked.solution.status), shocked.solution.objective);
    fn against(st: &bench::Step) -> Option<&isostate_matter::lp::Solution> {
        (st.solution.status == Status::Optimal).then_some(&st.solution)
    }
    for (sm_name, sm) in &smoothings {
        let mut prev: Option<Carried> = None;
        let mut warm_scale: Option<Carried> = None;
        let mut warm_start: Option<(Start, Vec<f64>)> = None;
        for (si, st) in progs.iter().enumerate() {
            let p = &st.problem;
            let (start, scale, new, idle, kind) = match &prev {
                None => (Start::cold(p), vec![bench_market::COLD_SCALE; p.cost.len()], p.cost.len(), 0, "cold"),
                Some(c) => {
                    let (s, sc, n, i) = onto(c, st);
                    (s, sc, n, i, "warm")
                }
            };
            let r = bench_market::textbook(p, &st.main, &start, &scale, sm, against(st), rounds);
            report(rest, &name, sm_name, kind, st, &r, new, idle);
            if rest.iter().any(|a| a == "--explain") {
                explain(st, &r);
            }
            if si == mi {
                co_products(st, &r);
                // the warm start's scale, carried to the shocked programme by the menu's numbers
                warm_scale = Some(carry(st, &start.prices, &start.rents, &scale));
                warm_start = Some((start.clone(), scale.clone()));
            }
            prev = Some(carry(st, &r.prices, &r.rents, &r.activity));
        }
        let st = &progs[mi];
        // the shock: the programme's own answer, demand raised by a tenth, the warm start's scale
        if st.solution.status == Status::Optimal {
            let from = onto(&carry(st, &st.solution.prices, &st.solution.rents, &st.solution.x), &shocked);
            // (the warm scale was carried as an "activity", so `onto` floors it again and counts the columns
            // new to it, and those that took the floor)
            let (scale, new, idle) = match warm_scale.as_ref().map(|c| onto(c, &shocked)) {
                Some((s, _, n, i)) => (s.activity.iter().map(|&a| a.max(bench_market::COLD_SCALE)).collect(), n, i),
                None => (vec![bench_market::COLD_SCALE; shocked.problem.cost.len()], shocked.problem.cost.len(), 0),
            };
            let r = bench_market::textbook(&shocked.problem, &shocked.main, &from.0, &scale, sm, against(&shocked), rounds);
            report(rest, &name, sm_name, "shock", &shocked, &r, new, idle);
        } else {
            eprintln!("textbook {sm_name} shock {measured}: not run, the programme at the step is {}", status(st.solution.status));
        }
        // the cold start at the measured step
        let r = bench_market::textbook(&st.problem, &st.main, &Start::cold(&st.problem), &vec![bench_market::COLD_SCALE; st.problem.cost.len()], sm, against(st), rounds);
        report(rest, &name, sm_name, "cold", st, &r, st.problem.cost.len(), 0);
        // the time a round: the warm run at the measured step again, the median of `repeat`
        if let Some((start, scale)) = &warm_start {
            let mut per: Vec<f64> = Vec::new();
            let mut to1 = None;
            let mut n = 0;
            for _ in 0..repeat.max(1) {
                let r = bench_market::textbook(&st.problem, &st.main, start, scale, sm, against(st), rounds);
                per.push(r.secs / r.rounds.max(1) as f64);
                to1 = r.to_1pct;
                n = r.rounds;
            }
            per.sort_by(|a, b| a.total_cmp(b));
            let med = per[per.len() / 2];
            let year = to1.map(|r| r as f64 * med);
            eprintln!("time a round, {name} {sm_name} warm {measured}: median {:.4} ms of {} runs (least {:.4}, most {:.4}); twelve rounds {:.3} ms; \
matter's market, a year at {name}: {} rounds to within 1 per cent, {}",
                1e3 * med, per.len(), 1e3 * per[0], 1e3 * per[per.len() - 1], 12e3 * med, to1.map(|r| r.to_string()).unwrap_or(format!("not within {n}")),
                year.map(|s| format!("{:.3} s", s)).unwrap_or(format!("{:.3} s to the limit", n as f64 * med)));
            if let Some(f) = arg(rest, "--market-csv") {
                let t = std::path::Path::new(&f).with_extension("times.csv");
                let new_file = !t.exists();
                let mut w = std::fs::OpenOptions::new().create(true).append(true).open(&t).unwrap();
                if new_file {
                    writeln!(w, "size,smoothing,step,runs,ms_round_median,ms_round_least,ms_round_most,ms_twelve_rounds,rounds_to_1pct,rounds_run,s_to_1pct").unwrap();
                }
                writeln!(w, "{name},{sm_name},{measured},{},{:.5},{:.5},{:.5},{:.4},{},{n},{}", per.len(), 1e3 * med, 1e3 * per[0], 1e3 * per[per.len() - 1], 12e3 * med,
                    to1.map(|r| r.to_string()).unwrap_or("-".into()), year.map(|s| format!("{s:.4}")).unwrap_or("-".into())).unwrap();
            }
        }
    }
    // the old rule's 300 rounds on the measured step, for the pictures (its trace as `--trace` writes it)
    let st = &progs[mi];
    if st.solution.status == Status::Optimal {
        let mk = bench_market::run(&st.problem, &st.main, &st.solution.prices, st.solution.objective, 0.5, 0.0, true, 300);
        eprintln!("old rule {measured}: 300 rounds, within 1 per cent after {:?}, end errors prices {:.4e} hours {:.4e}, {} ran away", mk.to_1pct,
            mk.trace.last().map(|t| t.0).unwrap_or(f64::NAN), mk.trace.last().map(|t| t.2).unwrap_or(f64::NAN), mk.blown);
        if let Some(d) = arg(rest, "--traces") {
            let mut w = std::fs::File::create(std::path::Path::new(&d).join(format!("{name}-old-{measured}.csv"))).unwrap();
            writeln!(w, "round,price,price_max,hours").unwrap();
            for (i, t) in mk.trace.iter().enumerate() {
                writeln!(w, "{},{:.6e},{:.6e},{:.6e}", i + 1, t.0, t.1, t.2).unwrap();
            }
        }
    }
}

/// The convergence curves: for each menu and start, the textbook market's weighted errors of prices,
/// hours and quantities by month on a log scale, at the game's smoothing (thick) and the small copy's
/// (thin), with the old rule's 300 rounds (grey) beside them.
fn market_curves(rest: &[String]) {
    let dir = arg(rest, "--traces").expect("--traces");
    let out = arg(rest, "--out").expect("--out");
    let sizes: Vec<String> = arg(rest, "--sizes").unwrap_or_else(|| "s1-4types,s1-all,s2".into()).split(',').map(|s| s.to_string()).collect();
    // the panels across: each start at each step named (by default the three starts at 1900)
    let steps: Vec<String> = arg(rest, "--measured").unwrap_or_else(|| "1900".into()).split(',').map(|s| s.to_string()).collect();
    let start_names: Vec<String> = arg(rest, "--starts").unwrap_or_else(|| "warm,shock,cold".into()).split(',').map(|s| s.to_string()).collect();
    let cols: Vec<(String, String)> = steps.iter().flat_map(|m| start_names.iter().map(move |s| (m.clone(), s.clone()))).collect();
    // the first smoothing drawn thick, the second thin
    let sms: Vec<String> = arg(rest, "--smoothings").unwrap_or_else(|| "game,small".into()).split(',').map(|s| s.to_string()).collect();
    let words = |n: &str| match n {
        "game" => "THE GAME'S SPEEDS (WIDTH 0.04, STEP 0.08)",
        "small" => "THE SMALL COPY'S (WIDTH 0.1, STEP 0.05)",
        "middle" => "THE GAME'S AT HALF CAPACITY (WIDTH 0.08, STEP 0.08)",
        _ => "?",
    };
    let read = |f: &str| -> Option<Vec<Vec<f64>>> {
        let text = std::fs::read_to_string(std::path::Path::new(&dir).join(f)).ok()?;
        Some(text.lines().skip(1).map(|l| l.split(',').map(|v| v.parse().unwrap_or(f64::NAN)).collect()).collect())
    };
    let (pw, ph) = (620i64, 420i64);
    let (w, h) = (60 + pw * cols.len() as i64 + 40, 150 + ph * sizes.len() as i64 + 40);
    let mut img = Image::new(w as usize, h as usize, [255, 255, 255]);
    img.text(60, 18, &format!("MATTER'S TEXTBOOK MARKET AT {}'S CAPABILITY: ERRORS AGAINST THE PROGRAMME BY MONTH (LOG SCALES)", steps.join(", ")), 3, [20, 20, 20]);
    let legend = [("PRICES", palette(0)), ("HOURS", palette(4)), ("QUANTITIES", palette(2)), ("OLD RULE, 300 ROUNDS FROM COLD: PRICES", [110, 110, 110]), ("ITS HOURS", [190, 190, 190])];
    let mut lx = 60usize;
    for (l, c) in legend {
        img.rect(lx as i64, 52, lx as i64 + 24, 62, c);
        img.text(lx + 32, 50, l, 2, c);
        lx += 60 + Image::text_w(l, 2);
    }
    let thin = sms.get(1).map(|n| format!(" THIN: {}.", words(n))).unwrap_or_default();
    img.text(60, 76, &format!("THICK: {}.{thin} DASHED: 1 PER CENT. MONTHS 1 TO 3600, LOG.", words(&sms[0])), 2, [70, 70, 70]);
    let (lx0, lx1) = (0.0f64, 3600f64.log10());
    let (ly0, ly1) = (-4.0f64, 2.0f64);
    for (ri, size) in sizes.iter().enumerate() {
        for (ci, (measured, start)) in cols.iter().enumerate() {
            let (x0, y0) = (60 + ci as i64 * pw + 40, 120 + ri as i64 * ph + 30);
            let (x1, y1) = (x0 + pw - 80, y0 + ph - 90);
            let px = |m: f64| x0 + ((m.max(1.0).log10() - lx0) / (lx1 - lx0) * (x1 - x0) as f64) as i64;
            let py = |v: f64| y1 - ((v.max(1e-300).log10().clamp(ly0, ly1) - ly0) / (ly1 - ly0) * (y1 - y0) as f64) as i64;
            img.text(x0 as usize, y0 as usize - 22, &format!("{size}, {start}, {measured}"), 3, [20, 20, 20]);
            for e in (ly0 as i32)..=(ly1 as i32) {
                let y = py(10f64.powi(e));
                img.line(x0, y, x1, y, [228, 228, 228]);
                let l = if e == ly1 as i32 { format!("1E{e}+") } else { format!("1E{e}") };
                img.text(x0 as usize - 38, y as usize - 4, &l, 2, [90, 90, 90]);
            }
            for (m, l) in [(1.0, "1"), (12.0, "12"), (120.0, "120"), (300.0, "300"), (1200.0, "1200"), (3600.0, "3600")] {
                let x = px(m);
                img.line(x, y0, x, y1, [228, 228, 228]);
                img.text(x as usize - 6, y1 as usize + 8, l, 2, [90, 90, 90]);
            }
            let one = py(0.01);
            let mut x = x0;
            while x < x1 {
                img.line(x, one, (x + 6).min(x1), one, [120, 120, 120]);
                x += 12;
            }
            img.frame(x0, y0, x1, y1, [40, 40, 40]);
            let draw = |img: &mut Image, rows: &[Vec<f64>], col: usize, c: [u8; 3], wd: i64| {
                let pts: Vec<(i64, i64)> = rows.iter().filter(|r| r.len() > col && r[col].is_finite()).map(|r| (px(r[0]), py(r[col]))).collect();
                for s in pts.windows(2) {
                    if wd > 1 { img.thick(s[0].0, s[0].1, s[1].0, s[1].1, wd, c) } else { img.line(s[0].0, s[0].1, s[1].0, s[1].1, c) }
                }
            };
            if let Some(old) = read(&format!("{size}-old-{measured}.csv")) {
                draw(&mut img, &old, 3, [215, 215, 215], 1);
                draw(&mut img, &old, 1, [110, 110, 110], 1);
            }
            for (k, sm) in sms.iter().enumerate().rev() {
                let wd = if k == 0 { 3 } else { 1 };
                let f = format!("{size}-{sm}-{start}-{measured}.csv");
                match read(&f) {
                    Some(rows) => {
                        let fade = |c: [u8; 3]| if wd == 1 { c.map(|v| (v as u16 + (255 - v as u16) / 3) as u8) } else { c };
                        draw(&mut img, &rows, 1, fade(palette(0)), wd);
                        draw(&mut img, &rows, 3, fade(palette(4)), wd);
                        draw(&mut img, &rows, 4, fade(palette(2)), wd);
                    }
                    None => img.text(x0 as usize + 20, (y0 + 20 + 20 * wd) as usize, &format!("NO TRACE {f}"), 2, [200, 0, 0]),
                }
            }
        }
    }
    img.text(60, (h - 30) as usize, "ERRORS: PRICES WEIGHTED BY THE VALUE OF DEMAND; HOURS, THE WHOLE AGAINST THE PROGRAMME'S; QUANTITIES, EACH ROW'S ACTIVITY WEIGHTED BY ITS HOURS. ERRORS ABOVE 100 ARE DRAWN AT 100.", 2, [70, 70, 70]);
    img.save(std::path::Path::new(&out)).unwrap();
    println!("{out}");
}
