//! The probe of joint products (docs/designs/matter-probe.md): the core's own monthly rule of stock and
//! price (`bench_core`), run on the four cases and the control (`bench_cases`), under both arms and
//! both readings of the flow term, at the stated capacity rule and its two controls, each run 300
//! months (25 years). It prints, for each, the months to settle against each line of the bar, the
//! weighted price error raw and grossed up, each co-product against the programme, quantities and hours
//! against the programme's, the joint value of each joint row, and the books' largest gap.
//!
//!   cargo run --profile work -p isostate-matter --example probe -- [--out DIR] [--months N]
//!
//! With `--out` it writes each case's price paths by month, the best and the worst of its four runs at
//! the stated capacity rule, with the programme's duals as flat lines (matter-probe-<case>.png).
//! Timings go to stderr only, so two runs compare byte for byte on stdout.

use isostate_matter::bench_cases::{self, Case};
use isostate_matter::bench_core::{self as core, Arm, Capacity, Flow, Run, Settings, Verdict};
use isostate_matter::lp;
use isostate_matter::picture::{palette, Image};

fn arg(rest: &[String], name: &str) -> Option<String> {
    rest.iter().position(|a| a == name).and_then(|i| rest.get(i + 1).cloned())
}

/// A number in a short form.
fn f(x: f64) -> String {
    if !x.is_finite() {
        return format!("{x}");
    }
    let a = x.abs();
    if a == 0.0 {
        "0".to_string()
    } else if a >= 1000.0 {
        format!("{x:.0}")
    } else if a >= 10.0 {
        format!("{x:.2}")
    } else if a >= 0.01 {
        format!("{x:.3}")
    } else {
        format!("{x:.2e}")
    }
}

fn months_to(l: &core::Line, months: usize) -> String {
    if !l.applies {
        return "none in this case".to_string();
    }
    match (l.met, l.from) {
        (true, Some(m)) => format!("from month {m}"),
        (false, Some(m)) => format!("not met (holds only from month {m})"),
        (false, None) | (true, None) => format!("never in {months} months ({} years)", months / 12),
    }
}

struct Done {
    case: usize,
    cap: Capacity,
    arm: Arm,
    flow: Flow,
    run: Run,
    v: Verdict,
}

/// `probe -- find PATTERN [--menu s1-all|s2] [--cap 1900]`: the rows of a menu whose name or class holds
/// the pattern, allowed at the step, with their inputs and outputs, hours and the whole-cost prices.
fn find(rest: &[String]) {
    let pat = rest.get(1).expect("a pattern").to_lowercase();
    let menu = arg(rest, "--menu").unwrap_or_else(|| "s2".into());
    let capn = arg(rest, "--cap").unwrap_or_else(|| "1900".into());
    let cap = isostate_matter::principles::step(&capn);
    let b = isostate_matter::bench::build(&menu, &isostate_matter::bench::island_world());
    let m = &b.menu;
    let allowed = m.allowed(&cap);
    let pr = isostate_matter::solve::recursion(m, &allowed, isostate_matter::solve::Joint::Whole, &vec![0.0; m.sites.len()], 50_000);
    let gn = |g: usize| format!("{} [{}]", m.goods[g].name, f(pr.p[g]));
    if rest.iter().any(|a| a == "--goods") {
        // patterns joined by "," read as any of them; "=" at a pattern's head matches a key exactly
        let hit = |s: &str| pat.split(',').any(|q| if let Some(e) = q.strip_prefix('=') { s.to_lowercase() == e } else { s.to_lowercase().contains(q) });
        let mut keys: Vec<(&String, &usize)> = m.index.iter().filter(|x| hit(x.0)).collect();
        keys.sort();
        for (k, &g) in keys {
            println!("{k} = {}", gn(g));
        }
        for (s, st) in m.sites.iter().enumerate() {
            if st.name.to_lowercase().contains(&pat) {
                println!("site {s} {} cap {:?} {}", st.name, st.cap, st.unit);
            }
        }
        return;
    }
    for (ri, r) in m.rows.iter().enumerate() {
        if !(r.name.to_lowercase().contains(&pat) || r.class.to_lowercase().contains(&pat)) {
            continue;
        }
        let outs: Vec<String> = r.outs.iter().map(|&(g, q)| format!("{} {}", gn(g), f(q))).collect();
        let ins: Vec<String> = r.ins.iter().map(|&(g, q)| format!("{} {}", gn(g), f(q))).collect();
        let sites: Vec<String> = r.sites.iter().map(|&(s, q)| format!("{} {} (cap {:?} {})", m.sites[s].name, f(q), m.sites[s].cap, m.sites[s].unit)).collect();
        println!("{ri} [{}] {} {}: labour {} plant {}; main {}\n   out: {}\n   in: {}\n   sites: {}", r.class, if allowed[ri] { "ALLOWED" } else { "not" }, r.name, f(r.labour), f(r.plant), m.goods[r.main].name, outs.join("; "), ins.join("; "), sites.join("; "));
    }
}

fn main() {
    let rest: Vec<String> = std::env::args().skip(1).collect();
    if rest.first().map(|s| s.as_str()) == Some("find") {
        find(&rest);
        return;
    }
    if rest.first().map(|s| s.as_str()) == Some("step2") {
        step2::main(&rest);
        return;
    }
    if rest.first().map(|s| s.as_str()) == Some("need") {
        step2::need(&rest);
        return;
    }
    if rest.first().map(|s| s.as_str()) == Some("trace") {
        step2::trace(&rest);
        return;
    }
    let out = arg(&rest, "--out");
    let months: usize = arg(&rest, "--months").and_then(|s| s.parse().ok()).unwrap_or(300);
    let t0 = std::time::Instant::now();
    let cases = bench_cases::all();
    let caps = [Capacity::Demand(core::GROW_USE), Capacity::Demand(1.0), Capacity::Twice];
    let runs = [(Arm::A, Flow::Today), (Arm::A, Flow::Offered), (Arm::B, Flow::Today), (Arm::B, Flow::Offered)];
    println!("The probe of joint products: the core's own monthly rule of stock and price, copied into matter's");
    println!("bench (bench_core.rs), on four cases and a control (bench_cases.rs). Every run is {months} months ({} years).", months / 12);
    println!("The bar is bench_core.rs's head, committed before the first run. A line is met when it holds in each");
    println!("of the last 50 months; 'from month m' is the first month from which it holds to the end.");
    let mut done: Vec<Done> = Vec::new();
    for (ci, c) in cases.iter().enumerate() {
        let lp = bench_cases::check(c).unwrap_or_else(|e| panic!("{e}"));
        let p = &c.problem;
        let sh = core::Shape::of(p, &c.main);
        let base = core::whole_cost(p);
        println!();
        println!("==== {} ====", c.name);
        println!("programme: {} hours", f(c.answer.hours));
        for j in 0..p.cost.len() {
            let outs: Vec<String> = sh.outs[j].iter().map(|&(g, a)| format!("{} {}", c.goods[g], f(a))).collect();
            let ins: Vec<String> = sh.ins[j].iter().map(|&(g, a)| format!("{} {}", c.goods[g], f(a))).collect();
            let site: Vec<String> = p.site_cols[j].iter().map(|&(s, a)| format!("{} {}", c.sites[s], f(a))).collect();
            println!(
                "  row {:<24} makes {}{}, {} h{}; main good {}; runs at {}",
                c.rows[j],
                outs.join(", "),
                if ins.is_empty() { String::new() } else { format!(" from {}", ins.join(", ")) },
                f(p.cost[j]),
                if site.is_empty() { String::new() } else { format!(", on {}", site.join(", ")) },
                c.goods[c.main[j]],
                f(lp.x[j])
            );
        }
        for g in 0..p.demand.len() {
            println!(
                "  good {:<10} final demand {:<6} dual {:<7} base (whole cost, rents nought) {:<7}{}",
                c.goods[g],
                f(p.demand[g]),
                f(lp.prices[g]),
                f(base[g]),
                if sh.co[g] { " co-product" } else { "" }
            );
        }
        for s in 0..p.cap.len() {
            println!(
                "  site {:<10} cap {} a month, rent {}{}",
                c.sites[s],
                f(p.cap[s]),
                f(lp.rents[s]),
                c.answer.second_could_pay.map_or(String::new(), |x| format!("; what the second works could pay a unit, {}", f(x)))
            );
        }
        for &cap in &caps {
            let k = core::capacity(p, &sh, cap, &lp.x);
            let gross = core::grossed(p, &sh, &k, &lp);
            println!();
            println!("-- {}", cap.name());
            let ks: Vec<String> = (0..p.cost.len()).map(|j| format!("{} {} (use in the programme's answer {})", c.rows[j], f(k[j]), f(lp.x[j] / k[j].max(1e-300)))).collect();
            println!("   capacities: {}", ks.join("; "));
            match &gross {
                Some(gr) => println!("   grossed-up duals: {}", (0..gr.len()).map(|g| format!("{} {}", c.goods[g], f(gr[g]))).collect::<Vec<_>>().join(", ")),
                None => println!("   grossed-up duals: none (a row the programme runs would need a use of one); read raw"),
            }
            for &(arm, flow) in &runs {
                let s = Settings { months, ..Settings::new(arm, flow) };
                let r = core::run(p, &c.main, &c.loss, &k, &s);
                let v = core::judge(&r, p, &c.main, &lp, gross.as_deref(), arm);
                eprintln!("{} {:?} {:?} {:?}: {:.2} ms", c.key, cap, arm, flow, r.secs * 1e3);
                print_run(c, &lp, gross.as_deref(), &k, arm, flow, &r, &v, months);
                done.push(Done { case: ci, cap, arm, flow, run: r, v });
            }
        }
    }
    // the summary
    println!();
    println!("==== summary: each case, capacity rule, arm and reading, at {months} months ({} years) ====", months / 12);
    println!("{:<10} {:<9} {:<6} {:<8} {:<5} {:<8} {:<8} {:<8} {:<8} {:>9} {:>9} {:>8}", "case", "capacity", "arm", "flow", "bar", "line 1", "line 2", "line 3", "line 4", "err raw", "err gross", "hours/lp");
    for d in &done {
        let c = &cases[d.case];
        let l = |i: usize| -> String {
            let x = &d.v.lines[i];
            if !x.applies {
                "-".to_string()
            } else if x.met {
                format!("{}", x.from.unwrap_or(0))
            } else {
                x.from.map_or("never".to_string(), |m| format!("late {m}"))
            }
        };
        let capn = match d.cap {
            Capacity::Demand(u) if u == core::GROW_USE => "stated",
            Capacity::Demand(_) => "full use",
            Capacity::Twice => "twice lp",
        };
        println!(
            "{:<10} {:<9} {:<6} {:<8} {:<5} {:<8} {:<8} {:<8} {:<8} {:>9} {:>9} {:>8}",
            c.key,
            capn,
            if d.arm == Arm::A { "A" } else { "B" },
            if d.flow == Flow::Today { "today" } else { "offered" },
            if d.v.passes() { "met" } else { "not" },
            l(0),
            l(1),
            l(2),
            l(3),
            f(d.v.werr_raw),
            d.v.werr_grossed.map_or("-".to_string(), f),
            f(d.v.hours / c.answer.hours)
        );
    }
    let worst_books = done.iter().map(|d| d.v.books).fold(0.0, f64::max);
    println!("the books' largest gap in any month of any run: {}", f(worst_books));
    if let Some(dir) = out {
        std::fs::create_dir_all(&dir).unwrap();
        // each case at the stated capacity, and copper under the brief's words at full use, the control
        // that shows why the stated rule reads them at 0.65
        let mut shown: Vec<(usize, Capacity, &str, String)> = (0..cases.len()).map(|ci| (ci, Capacity::Demand(core::GROW_USE), "STATED CAPACITY", format!("matter-probe-{}.png", cases[ci].key))).collect();
        shown.push((0, Capacity::Demand(1.0), "CONTROL: CAPACITY AT FULL USE", "matter-probe-copper-full-use.png".to_string()));
        for (ci, cap, label, file) in shown {
            let c = &cases[ci];
            let mine: Vec<&Done> = done.iter().filter(|d| d.case == ci && d.cap == cap).collect();
            // the bar met first, then the weighted price error as the bar reads it
            let score = |d: &Done| if d.v.passes() { 0.0 } else { 1e6 } + d.v.werr_grossed.unwrap_or(d.v.werr_raw);
            let best = mine.iter().min_by(|a, b| score(a).total_cmp(&score(b))).unwrap();
            let worst = mine.iter().max_by(|a, b| score(a).total_cmp(&score(b))).unwrap();
            let lp = bench_cases::check(c).unwrap();
            let sh = core::Shape::of(&c.problem, &c.main);
            let k = core::capacity(&c.problem, &sh, cap, &lp.x);
            let gross = core::grossed(&c.problem, &sh, &k, &lp);
            let path = std::path::Path::new(&dir).join(file);
            picture(c, &lp, gross.as_deref(), best, worst, label, &path);
            println!("{}", path.display());
        }
    }
    eprintln!("all runs: {:.2} s", t0.elapsed().as_secs_f64());
}

#[allow(clippy::too_many_arguments)]
fn print_run(c: &Case, lp: &lp::Solution, gross: Option<&[f64]>, k: &[f64], arm: Arm, flow: Flow, r: &Run, v: &Verdict, months: usize) {
    let p = &c.problem;
    let sh = core::Shape::of(p, &c.main);
    println!("   {}, {}: the bar {}", arm.name(), flow.name(), if v.passes() { "MET" } else { "not met" });
    for (i, name) in ["steady", "the programme's prices", "the books", "the unwanted co-product"].iter().enumerate() {
        println!("     line {} ({}): {}", i + 1, name, months_to(&v.lines[i], months));
    }
    println!(
        "     weighted price error at {months} months ({} years): raw {}, grossed up {}{}",
        months / 12,
        f(v.werr_raw),
        v.werr_grossed.map_or("none".to_string(), f),
        if v.read_grossed { " (the bar reads it grossed up)" } else { " (the bar reads it raw)" }
    );
    let end = &r.months[r.months.len() - 1];
    let prices: Vec<String> = (0..sh.ng)
        .map(|g| {
            format!(
                "{} {} (dual {}{}; floor {})",
                c.goods[g],
                f(v.price[g]),
                f(lp.prices[g]),
                gross.map_or(String::new(), |gr| format!(", grossed {}", f(gr[g]))),
                f(r.floor[g])
            )
        })
        .collect();
    println!("     prices, mean of the last 12 months: {}", prices.join("; "));
    for g in 0..sh.ng {
        if sh.co[g] && lp.prices[g] > 1e-9 {
            let t = gross.map_or(lp.prices[g], |gr| gr[g]);
            println!(
                "     co-product {} at {} against {} {}: {:+.1} per cent (raw {:+.1})",
                c.goods[g],
                f(end.price[g]),
                if gross.is_some() { "its grossed-up dual" } else { "its dual" },
                f(t),
                (end.price[g] / t - 1.0) * 100.0,
                (end.price[g] / lp.prices[g] - 1.0) * 100.0
            );
        }
    }
    for u in &v.unwanted {
        println!(
            "     unwanted co-product {} at {} (floor {}, base {}): a month over the last 50, made beyond use {}, thrown away {}, into the stock {} (the programme's surplus {}); stock at the end {}",
            c.goods[u.good],
            f(u.price),
            f(u.floor),
            f(u.base),
            f(u.beyond_use),
            f(u.thrown),
            f(u.stocked),
            f(u.lp_surplus),
            f(end.stock[u.good])
        );
    }
    let acts: Vec<String> = (0..sh.nr).map(|j| format!("{} {} (programme {}, capacity {})", c.rows[j], f(v.q[j]), f(lp.x[j]), f(k[j]))).collect();
    println!("     activity, mean of the last 12 months: {}", acts.join("; "));
    let made: Vec<String> = (0..sh.ng)
        .map(|g| {
            let lp_made: f64 = (0..sh.nr).map(|j| p.cols[j].iter().filter(|x| x.0 == g && x.1 > 0.0).map(|x| x.1).sum::<f64>() * lp.x[j]).sum();
            format!("{} {} (programme {})", c.goods[g], f(end.made[g]), f(lp_made))
        })
        .collect();
    println!("     made in the last month: {}", made.join("; "));
    println!("     hours kept, mean of the last 12 months: {} (programme {}; ratio {})", f(v.hours), f(c.answer.hours), f(v.hours / c.answer.hours));
    for j in 0..sh.nr {
        if sh.outs[j].len() > 1 {
            let worth: f64 = sh.outs[j].iter().map(|&(g, a)| a * v.price[g]).sum();
            let lp_worth: f64 = sh.outs[j].iter().map(|&(g, a)| a * lp.prices[g]).sum();
            let inputs: f64 = sh.ins[j].iter().map(|&(g, a)| a * v.price[g]).sum();
            let gr = gross.map(|gr| sh.outs[j].iter().map(|&(g, a)| a * gr[g]).sum::<f64>());
            println!(
                "     joint row {}: its outputs worth {} a unit at the market's prices, against its cost {} (hours {} and inputs {}); the programme's worth {}{}",
                c.rows[j],
                f(worth),
                f(p.cost[j] + inputs),
                f(p.cost[j]),
                f(inputs),
                f(lp_worth),
                gr.map_or(String::new(), |x| format!(", grossed {}", f(x)))
            );
        }
    }
    for s in 0..p.cap.len() {
        let surplus: Vec<String> = (0..sh.nr)
            .filter(|&j| p.site_cols[j].iter().any(|x| x.0 == s && x.1 > 0.0))
            .map(|j| {
                let worth: f64 = sh.outs[j].iter().map(|&(g, a)| a * v.price[g]).sum();
                let inputs: f64 = sh.ins[j].iter().map(|&(g, a)| a * v.price[g]).sum();
                format!("{} {}", c.rows[j], f(worth - inputs - p.cost[j]))
            })
            .collect();
        println!(
            "     site {}: rent {} (programme {}{}); each works' surplus a unit at the market's prices: {}",
            c.sites[s],
            f(end.rent[s]),
            f(lp.rents[s]),
            c.answer.second_could_pay.map_or(String::new(), |x| format!(", what the second could pay {}", f(x))),
            surplus.join(", ")
        );
    }
    let drift: Vec<String> = (0..sh.ng).map(|g| format!("{} {:+.2} per cent", c.goods[g], (v.drift[g].exp() - 1.0) * 100.0)).collect();
    println!("     largest move of a price in the last 50 months: {:.2} per cent; drift over them: {}", v.last_move * 100.0, drift.join(", "));
    println!("     books: largest gap in any month {}", f(v.books));
}

/// A case's price paths by month: the best run on the left, the worst on the right, log scale, each
/// good its colour, the programme's duals as flat dashed lines and the grossed-up duals dotted.
#[allow(clippy::too_many_arguments)]
fn picture(c: &Case, lp: &lp::Solution, gross: Option<&[f64]>, best: &Done, worst: &Done, label: &str, path: &std::path::Path) {
    let ng = c.goods.len();
    let (w, h) = (1500usize, 720usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    let base = core::whole_cost(&c.problem);
    // from below the least price drawn or dual, but no lower than half the mark of nought
    let mark = (0..ng).map(|g| core::NOUGHT * base[g]).fold(f64::INFINITY, f64::min) * 0.5;
    let mut lo = f64::INFINITY;
    let mut hi = 0.0f64;
    for d in [best, worst] {
        for m in &d.run.months {
            for &x in &m.price {
                hi = hi.max(x);
                lo = lo.min(x);
            }
        }
    }
    for g in 0..ng {
        hi = hi.max(lp.prices[g]);
        if lp.prices[g] > 1e-9 {
            lo = lo.min(lp.prices[g]);
        }
    }
    let lo = (lo * 0.6).max(mark);
    let (ly0, ly1) = (lo.log10().floor(), (hi * 1.3).log10().ceil());
    let months = best.run.months.len() - 1;
    img.text(30, 18, &format!("{}: PRICES BY MONTH OVER {} MONTHS ({} YEARS), {}", c.name, months, months / 12, label), 3, [20, 20, 20]);
    img.text(30, 42, "THE BEST AND THE WORST OF FOUR RUNS. SOLID: THE MARKET. DASHED: THE PROGRAMME'S DUAL. DOTTED: THE DUAL GROSSED UP BY THE CORE'S WEDGE. LOG SCALE, HOURS A UNIT.", 2, [80, 80, 80]);
    for (pi, d) in [best, worst].iter().enumerate() {
        let x0 = 90 + pi as i64 * 720;
        let x1 = x0 + 620;
        let (y0, y1) = (110i64, 620i64);
        let px = |t: usize| x0 + (t as f64 / months.max(1) as f64 * (x1 - x0) as f64) as i64;
        let py = |v: f64| y1 - ((v.max(1e-300).log10().clamp(ly0, ly1) - ly0) / (ly1 - ly0) * (y1 - y0) as f64) as i64;
        let label = format!(
            "{}: {}, {}. BAR {}, PRICE ERROR {}",
            if pi == 0 { "BEST" } else { "WORST" },
            if d.arm == Arm::A { "ARM A" } else { "ARM B" },
            if d.flow == Flow::Today { "FLOW READ TODAY" } else { "FLOW AS OFFERED" },
            if d.v.passes() { "MET" } else { "NOT MET" },
            f(d.v.werr_grossed.unwrap_or(d.v.werr_raw))
        );
        img.text(x0 as usize, 84, &label, 2, [20, 20, 20]);
        for e in (ly0 as i32)..=(ly1 as i32) {
            let y = py(10f64.powi(e));
            img.line(x0, y, x1, y, [228, 228, 228]);
            img.text((x0 - 70).max(0) as usize, (y - 5).max(0) as usize, &format!("1E{e}"), 2, [90, 90, 90]);
        }
        for yr in (0..=months / 12).step_by(5) {
            let x = px(yr * 12);
            img.line(x, y0, x, y1, [236, 236, 236]);
            img.text((x - 8).max(0) as usize, y1 as usize + 10, &format!("{yr}"), 2, [90, 90, 90]);
        }
        img.text((x0 + 240) as usize, y1 as usize + 30, "YEARS", 2, [60, 60, 60]);
        img.frame(x0, y0, x1, y1, [60, 60, 60]);
        for g in 0..ng {
            let col = palette(g);
            if lp.prices[g] > 1e-9 {
                let y = py(lp.prices[g]);
                let mut x = x0;
                while x < x1 {
                    img.thick(x, y, (x + 10).min(x1), y, 2, col);
                    x += 18;
                }
            } else {
                img.text((x1 - 150) as usize, (y1 - 14 - 12 * g as i64) as usize, &format!("{} DUAL NOUGHT", c.goods[g]), 2, col);
            }
            if let Some(gr) = gross {
                if gr[g] > 1e-9 {
                    let y = py(gr[g]);
                    let mut x = x0;
                    while x < x1 {
                        img.rect(x, y - 1, x + 3, y + 2, col);
                        x += 9;
                    }
                }
            }
            for t in 1..=months {
                let (a, b) = (d.run.months[t - 1].price[g], d.run.months[t].price[g]);
                img.thick(px(t - 1), py(a), px(t), py(b), 3, col);
            }
        }
    }
    for g in 0..ng {
        let col = palette(g);
        let x = 90 + g * 240;
        img.rect(x as i64, 668, x as i64 + 26, 680, col);
        img.text(x + 34, 668, c.goods[g], 3, col);
    }
    img.save(path).unwrap();
}

/// Step 2 of the probe (docs/designs/matter-probe.md, "Step 2's results"): matter's own joint rows cut from
/// its menus, two hand cases with fields beside the flocks, and two whole menus, under both arms and both
/// readings, capacity frozen and following use, demand fixed and by need, each then shocked by a tenth up
/// and down. One town, no trade, no carriage. 300 rounds are 300 months, 25 years; a shock runs 300 more.
///
///   cargo run --profile work -p isostate-matter --example probe -- step2 [--out DIR] [--only hand,real,menus]
///       [--content FILE] [--menu-caps frozen|both] [--menu-shocks]
mod step2 {
    use super::{arg, f};
    use isostate_matter::bench::{self, Built};
    use isostate_matter::bench_cases::{self, Case};
    use isostate_matter::bench_core::{self as core, Arm, Demand, Flow, Households, Need, Opts, Run, Settings, Shape, ShockGood, Verdict};
    use isostate_matter::lp::{self, Problem, Solution, Status};
    use isostate_matter::picture::{palette, Image};
    use isostate_matter::{principles, sites_lp, worlds};

    /// The one rate (the core's `rail_hurdle`, params.rs :869), passed to the review's plant.
    const R: f64 = 0.06;
    /// The months before the shock, and the months it runs after.
    const BASE: usize = 300;
    const AFTER: usize = 300;

    #[derive(Clone, Copy, PartialEq, Debug)]
    pub enum Cap {
        Frozen,
        Following,
        /// the labelled control: each row at twice the programme's activity, frozen
        Twice,
    }

    impl Cap {
        fn name(self) -> &'static str {
            match self {
                Cap::Frozen => "frozen",
                Cap::Following => "following use",
                Cap::Twice => "control at twice the programme's activity",
            }
        }
    }

    /// A case ready to run.
    struct Setup {
        case: Case,
        hh: Option<Households>,
        kind: &'static str,
        /// columns from abroad (the whole menus)
        abroad: Vec<bool>,
        /// the programme at the fixed demand
        lp: Solution,
        build_s: f64,
        /// the run's capacities (the stated rule through the chosen makers) and whether its fixed point closed
        k: Vec<f64>,
        k_ok: bool,
    }

    /// One run and what was read of it.
    struct One {
        setup: usize,
        arm: Arm,
        flow: Flow,
        cap: Cap,
        need: bool,
        v: Verdict,
        /// the run itself, kept for the pictures (cases only)
        run: Option<Run>,
        lp_ref: Vec<f64>,
        gross: Option<Vec<f64>>,
        /// each shock: its factor, the goods read, and the run (cases only)
        shocks: Vec<(f64, Vec<ShockGood>, Option<Run>)>,
        secs: f64,
        abroad_share: f64,
        books: f64,
        books_rel: f64,
        /// the goods asked for with bare shelves in the last month
        bare: Vec<usize>,
    }

    fn solve(p: &Problem, big: bool) -> Solution {
        if big { sites_lp::solve_limited(p, None).0 } else { lp::solve(p) }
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

    /// The households of a case that serves needs: its heads, and a budget a head of twice the
    /// subsistence bundle at the opening prices (the bar's lines for step 2). Its fixed demand of each good
    /// that serves a need becomes what they ask at those prices.
    fn households(c: &mut Case, needs: &[Need]) -> Households {
        let base = core::whole_cost(&c.problem);
        let mut hh = Households { heads: c.heads, budget: 0.0, needs: needs.to_vec(), props: c.serves.clone() };
        hh.budget = 2.0 * hh.subsistence_cost(&base);
        let asks = hh.asks(&base, c.goods.len(), 1.0);
        for &(g, _, _) in &c.serves {
            c.problem.demand[g] = asks[g];
        }
        hh
    }

    fn ready(mut case: Case, hh: Option<Households>, kind: &'static str, abroad: Vec<bool>, build_s: f64, big: bool) -> Setup {
        if kind != "hand" {
            // a joint row named for a good nobody wants is named for the output it must make least of
            let named = core::named_for_demand(&case.problem, &case.main);
            let moved = named.iter().zip(&case.main).filter(|(a, b)| a != b).count();
            if moved > 0 {
                println!("({}: {moved} joint rows named anew for the output they must make least of, their own named good having no whole demand)", case.key);
            }
            case.main = named;
        }
        let lp = solve(&case.problem, big);
        let hours = lp.x.iter().zip(&case.problem.cost).map(|(x, h)| x * h).sum();
        case.answer = bench_cases::Answer { x: lp.x.clone(), prices: lp.prices.clone(), rents: lp.rents.clone(), hours, second_could_pay: None };
        let sh = Shape::of(&case.problem, &case.main);
        let (k, k_ok) = core::capacity_once(&case.problem, &sh, core::GROW_USE);
        Setup { case, hh, kind, abroad, lp, build_s, k, k_ok }
    }

    fn opts(s: &Setup, need: bool, shock: Option<f64>) -> Opts {
        let c = &s.case;
        let plant = c.plant_h.as_ref().map(|ph| core::plant_from_hours(ph, R).into_iter().map(|x| x.unwrap_or(0.0)).collect());
        let labour_share = match (&c.plant_h, &c.labour_h) {
            (Some(ph), Some(lh)) => Some(ph.iter().zip(lh).map(|(&p, &l)| if p + l > 0.0 { l / (p + l) } else { 1.0 }).collect()),
            _ => None,
        };
        let mut mask = vec![false; c.goods.len()];
        for &g in &c.shocked {
            mask[g] = true;
        }
        Opts {
            plant,
            labour_share,
            demand: if need { Demand::Need(s.hh.clone().unwrap()) } else { Demand::Fixed },
            shock: shock.map(|x| (BASE, x)),
            shock_goods: mask,
        }
    }

    /// The two diagnostics of the verdict of 14 December (`Settings::flow_new` and `markup`): the core's in
    /// every run of step 2.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Diag {
        pub flow_new: f64,
        pub markup: f64,
    }

    pub const CORE: Diag = Diag { flow_new: 1.0, markup: core::MARKUP };

    fn play(s: &Setup, arm: Arm, flow: Flow, cap: Cap, need: bool, shock: Option<f64>) -> Run {
        play_with(s, arm, flow, cap, need, shock, CORE)
    }

    #[allow(clippy::too_many_arguments)]
    fn play_with(s: &Setup, arm: Arm, flow: Flow, cap: Cap, need: bool, shock: Option<f64>, d: Diag) -> Run {
        let set = Settings { months: if shock.is_some() { BASE + AFTER } else { BASE }, review: cap == Cap::Following, flow_new: d.flow_new, markup: d.markup, ..Settings::new(arm, flow) };
        let twice: Vec<f64>;
        let k = if cap == Cap::Twice {
            twice = s.lp.x.iter().map(|x| 2.0 * x).collect();
            &twice
        } else {
            &s.k
        };
        core::run_with(&s.case.problem, &s.case.main, &s.case.loss, k, &set, &opts(s, need, shock))
    }

    /// The mean final demand over months `from..=to`.
    fn wanted(r: &Run, from: usize, to: usize) -> Vec<f64> {
        let n = (to + 1 - from) as f64;
        let ng = r.months[to].wanted.len();
        (0..ng).map(|g| (from..=to).map(|t| r.months[t].wanted[g]).sum::<f64>() / n).collect()
    }

    fn with_demand(p: &Problem, d: Vec<f64>) -> Problem {
        Problem { cols: p.cols.clone(), site_cols: p.site_cols.clone(), cost: p.cost.clone(), demand: d, cap: p.cap.clone() }
    }

    fn gross_of(p: &Problem, sh: &Shape, k: &[f64], lp: &Solution, big: bool) -> Option<Vec<f64>> {
        // on a whole menu the grossed-up system is a dense square of over a thousand goods, whose rows are
        // seldom as many as its goods: the menus are read raw
        if big { None } else { core::grossed(p, sh, k, lp) }
    }

    /// The goods a shock is read on: each co-product the programme prices above nought, and each single
    /// good with a final demand (a co-product at nought is read by its quantities, as step 1 decided; a
    /// demand under a billionth of the largest counts as none).
    fn shock_goods(s: &Setup, sh: &Shape, lp: &Solution, d: &[f64]) -> Vec<usize> {
        let top = d.iter().cloned().fold(0.0, f64::max);
        (0..s.case.goods.len()).filter(|&g| if sh.co[g] { lp.prices[g] > 1e-12 * lp.prices.iter().cloned().fold(0.0, f64::max) } else { d[g] > 1e-9 * top }).collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn one(si: usize, s: &Setup, arm: Arm, flow: Flow, cap: Cap, need: bool, keep: bool, shocks: bool) -> One {
        one_with(si, s, arm, flow, cap, need, keep, shocks, CORE)
    }

    #[allow(clippy::too_many_arguments)]
    fn one_with(si: usize, s: &Setup, arm: Arm, flow: Flow, cap: Cap, need: bool, keep: bool, shocks: bool, d: Diag) -> One {
        let big = s.kind == "menu";
        let p = &s.case.problem;
        let sh = Shape::of(p, &s.case.main);
        let r = play_with(s, arm, flow, cap, need, None, d);
        let mut secs = r.secs;
        // what the run is read against: the programme at the fixed demand, or at the households' last asks
        let (p_ref, lp_ref) = if need {
            let pr = with_demand(p, wanted(&r, BASE - 11, BASE));
            let l = solve(&pr, big);
            (pr, l)
        } else {
            (with_demand(p, p.demand.clone()), s.lp.clone())
        };
        let k_end = r.months[BASE].capacity.clone();
        let gross = if lp_ref.status == Status::Optimal { gross_of(&p_ref, &sh, &k_end, &lp_ref, big) } else { None };
        let v = core::judge(&r, &p_ref, &s.case.main, &lp_ref, gross.as_deref(), arm);
        let hours_all: f64 = (BASE - 11..=BASE).map(|t| r.months[t].hours.iter().sum::<f64>()).sum();
        let hours_abroad: f64 = (BASE - 11..=BASE).map(|t| r.months[t].hours.iter().enumerate().filter(|x| s.abroad.get(x.0).copied().unwrap_or(false)).map(|x| x.1).sum::<f64>()).sum();
        let mut books = r.months.iter().map(|m| m.books).fold(0.0, f64::max);
        let mut books_rel = r.months.iter().map(|m| m.books_rel).fold(0.0, f64::max);
        let bare: Vec<usize> = (0..sh.ng).filter(|&g| r.months[BASE].asked[g] > 0.0 && r.months[BASE].stock[g] < 1e-6 * r.months[BASE].asked[g]).collect();
        // (MATTER_PROBE_WHY=good prints that good's makers in the last month on stderr: what each makes
        // against its capacity and the programme, and the fill of each of its inputs)
        if let Ok(name) = std::env::var("MATTER_PROBE_WHY") {
            if let Some(g) = s.case.goods.iter().position(|&x| x == name) {
                let m = &r.months[BASE];
                eprintln!("why {} {name} {arm:?} {flow:?} {cap:?}: price {:.4e} base {:.4e} stock {:.4e} asked {:.4e} made {:.4e}", s.case.key, m.price[g], r.base[g], m.stock[g], m.asked[g], m.made[g]);
                for j in (0..sh.nr).filter(|&j| sh.outs[j].iter().any(|o| o.0 == g) && (s.lp.x[j] > 0.0 || m.q[j] > 0.0)) {
                    let ins: Vec<String> = sh.ins[j].iter().map(|&(i, _)| format!("{} stock {:.2e} asked {:.2e} price {:.2e}", s.case.goods[i], m.stock[i], m.asked[i], m.price[i])).collect();
                    eprintln!("  {} q {:.4e} capacity {:.4e} programme {:.4e}; inputs: {}", s.case.rows[j], m.q[j], m.capacity[j], s.lp.x[j], ins.join("; "));
                }
            }
        }
        let mut out_shocks = Vec::new();
        if shocks {
            for factor in [1.1, 0.9] {
                let r2 = play_with(s, arm, flow, cap, need, Some(factor), d);
                secs += r2.secs;
                books = books.max(r2.months.iter().map(|m| m.books).fold(0.0, f64::max));
                books_rel = books_rel.max(r2.months.iter().map(|m| m.books_rel).fold(0.0, f64::max));
                // the programme at the shocked demand
                let d = if need {
                    let mut d = wanted(&r2, BASE - 11, BASE);
                    for &(g, _, _) in &s.case.serves {
                        d[g] *= factor;
                    }
                    d
                } else {
                    (0..p.demand.len()).map(|g| p.demand[g] * if s.case.shocked.contains(&g) { factor } else { 1.0 }).collect()
                };
                let ps = with_demand(p, d.clone());
                let ls = solve(&ps, big);
                let prog = if ls.status == Status::Optimal { Some(gross_of(&ps, &sh, &r2.months[BASE].capacity, &ls, big).unwrap_or_else(|| ls.prices.clone())) } else { None };
                let goods = if ls.status == Status::Optimal { shock_goods(s, &sh, &ls, &d) } else { shock_goods(s, &sh, &s.lp, &d) };
                let read = core::shock_read(&r2, &sh, BASE, &goods, prog.as_deref());
                out_shocks.push((factor, read, if keep { Some(r2) } else { None }));
            }
        }
        One {
            setup: si,
            arm,
            flow,
            cap,
            need,
            v,
            run: if keep { Some(r) } else { None },
            lp_ref: lp_ref.prices.clone(),
            gross,
            shocks: out_shocks,
            secs,
            abroad_share: hours_abroad / hours_all.max(1e-300),
            books,
            books_rel,
            bare,
        }
    }

    /// The whole menu of a size, built as `bench size` builds it, as a case.
    fn whole_menu(name: &str, world: &isostate_matter::World) -> Setup {
        let t = std::time::Instant::now();
        let cap = principles::step("1900");
        let mut b: Built = bench::build(name, world);
        let dem = bench::demand(&b, &cap, "1900", false);
        let before = b.menu.rows.len();
        b.menu.rows.retain(|r| principles::self_share(r) <= 0.9);
        let walls = before - b.menu.rows.len();
        let lifted = bench::lift_caps(&mut b.menu, &dem);
        let n_abroad = bench::add_abroad(&mut b.menu, &cap, &dem);
        let allowed = b.menu.allowed(&cap);
        let (prob, goods, rows, _capped) = sites_lp::menu_problem(&b.menu, &allowed, &dem);
        let m = &b.menu;
        let pr = isostate_matter::solve::recursion(m, &allowed, isostate_matter::solve::Joint::Whole, &vec![0.0; m.sites.len()], 50_000);
        let mut gpos = vec![usize::MAX; m.goods.len()];
        for (k, &g) in goods.iter().enumerate() {
            gpos[g] = k;
        }
        // each column's main good: the menu's where the programme keeps it, else its output of most worth
        let main: Vec<usize> = rows
            .iter()
            .enumerate()
            .map(|(j, &ri)| {
                let mg = gpos[m.rows[ri].main];
                if mg != usize::MAX && prob.cols[j].iter().any(|x| x.0 == mg && x.1 > 0.0) {
                    mg
                } else {
                    prob.cols[j].iter().filter(|x| x.1 > 0.0).max_by(|a, b| (a.1 * pr.p[goods[a.0]]).total_cmp(&(b.1 * pr.p[goods[b.0]])).then(b.0.cmp(&a.0))).map(|x| x.0).expect("a column with no output")
                }
            })
            .collect();
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let ng = goods.len();
        let shocked: Vec<usize> = (0..ng).filter(|&g| prob.demand[g] > 0.0).collect();
        let abroad: Vec<bool> = rows.iter().map(|&ri| m.rows[ri].class == "abroad").collect();
        let how = format!(
            "built as the bench builds it: {} goods and {} rows in the menu, {walls} rows near their wall left out, {lifted} capacities lifted, {n_abroad} rows from abroad; a programme of {} goods and {} sites by {} columns",
            m.goods.len(),
            before,
            ng,
            prob.cap.len(),
            prob.cost.len()
        );
        let case = Case {
            key: leak(name.to_string()),
            name: leak(format!("the whole menu {name} (1900)")),
            goods: goods.iter().map(|&g| leak(m.goods[g].name.clone())).collect(),
            rows: rows.iter().map(|&ri| leak(m.rows[ri].name.clone())).collect(),
            sites: Vec::new(),
            main,
            loss: vec![0.0; ng],
            answer: bench_cases::Answer { x: vec![], prices: vec![], rents: vec![], hours: 0.0, second_could_pay: None },
            plant_h: Some(rows.iter().map(|&ri| m.rows[ri].plant).collect()),
            labour_h: Some(rows.iter().map(|&ri| m.rows[ri].labour).collect()),
            shocked,
            serves: Vec::new(),
            heads: 0.0,
            how,
            problem: prob,
        };
        ready(case, None, "menu", abroad, t.elapsed().as_secs_f64(), true)
    }

    fn content_path(rest: &[String]) -> String {
        arg(rest, "--content").unwrap_or_else(|| format!("{}/../../data/content.toml", env!("CARGO_MANIFEST_DIR")))
    }

    pub fn main(rest: &[String]) {
        let t0 = std::time::Instant::now();
        let out = arg(rest, "--out");
        let only = arg(rest, "--only").unwrap_or_else(|| "hand,real,menus".into());
        let menu_caps = if arg(rest, "--menu-caps").as_deref() == Some("both") { vec![Cap::Frozen, Cap::Following] } else { vec![Cap::Frozen] };
        let menu_shocks = rest.iter().any(|a| a == "--menu-shocks");
        // the game's needs, read at run time (never compiled in)
        let path = content_path(rest);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let needs = core::needs_from_content(&text, 6, &["food", "clothing"]).unwrap();
        let (grain_t, grain_food) = core::content_good(&text, "grain", "food").unwrap();
        let (wool_t, wool_cl) = core::content_good(&text, "wool", "clothing").unwrap();
        let food_kg = grain_t * 1000.0 / grain_food;
        let clothing_kg = wool_t * 1000.0 / wool_cl;
        println!("The probe of joint products, step 2: matter's own joint rows and whole menus. One town, no trade, no carriage.");
        println!("Each run is {BASE} months ({} years); a shock of a tenth up or down at month {BASE} runs {AFTER} months more, to month {} ({} years).", BASE / 12, BASE + AFTER, (BASE + AFTER) / 12);
        println!("The game's needs (content.toml, stage 6, the game's calibration):");
        for n in &needs {
            println!("  {}: subsistence {} a head a month, marginal share {}, the logit's width {}", n.name, n.sub, n.share, n.theta);
        }
        println!("  a unit of food is {} kg of grain ({} Mcal at 3.4 a kg); a unit of clothing is {} kg of wool", f(food_kg), f(food_kg * 3.4), f(clothing_kg));
        let mut setups: Vec<Setup> = Vec::new();
        if only.contains("hand") {
            for flocks in [2, 1] {
                let mut c = bench_cases::with_fields(flocks);
                let hh = households(&mut c, &needs);
                setups.push(ready(c, Some(hh), "hand", Vec::new(), 0.0, false));
            }
        }
        if only.contains("real") {
            let world = bench::island_world();
            let cap = principles::step("1900");
            let t = std::time::Instant::now();
            let s1 = bench::build("s1-all", &world);
            let c = bench_cases::copper_acid(&s1.menu, &cap);
            setups.push(ready(c, None, "real", Vec::new(), t.elapsed().as_secs_f64(), false));
            let t = std::time::Instant::now();
            let c = bench_cases::fuels(&s1.menu, &cap);
            setups.push(ready(c, None, "real", Vec::new(), t.elapsed().as_secs_f64() + s1.gen_s, false));
            let t = std::time::Instant::now();
            let s2 = bench::build("s2", &world);
            let mut c = bench_cases::whole_sheep(&s2.menu, &cap, food_kg, clothing_kg);
            let hh = households(&mut c, &needs);
            setups.push(ready(c, Some(hh), "real", Vec::new(), t.elapsed().as_secs_f64(), false));
            let t = std::time::Instant::now();
            let earth = worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None);
            let c = bench_cases::full_deposit(&earth.m, &earth.top);
            setups.push(ready(c, None, "real", Vec::new(), t.elapsed().as_secs_f64(), false));
        }
        if only.contains("menus") {
            let world = bench::island_world();
            for name in ["s1-all", "s2"] {
                setups.push(whole_menu(name, &world));
            }
        }
        let runs = [(Arm::A, Flow::Today), (Arm::A, Flow::Offered), (Arm::B, Flow::Today), (Arm::B, Flow::Offered)];
        let mut done: Vec<One> = Vec::new();
        for (si, s) in setups.iter().enumerate() {
            let c = &s.case;
            let p = &c.problem;
            let sh = Shape::of(p, &c.main);
            println!();
            println!("==== {} ({}) ====", c.name, c.how);
            let nco = (0..sh.ng).filter(|&g| sh.co[g]).count();
            let njoint = (0..sh.nr).filter(|&j| sh.outs[j].len() > 1).count();
            println!(
                "{} goods ({} co-products), {} rows ({} joint), {} capped sites; built in {:.2} s; the programme {} at {} hours a month; capacities' fixed point {}",
                sh.ng,
                nco,
                sh.nr,
                njoint,
                sh.ns,
                s.build_s,
                status(s.lp.status),
                f(c.answer.hours),
                if s.k_ok { "closed" } else { "NOT closed in 2,000 sweeps" }
            );
            if s.kind != "menu" {
                let base = core::whole_cost(p);
                for j in 0..sh.nr {
                    if s.lp.x[j] > 1e-12 || sh.outs[j].len() > 1 {
                        let outs: Vec<String> = sh.outs[j].iter().map(|&(g, a)| format!("{} {}", c.goods[g], f(a))).collect();
                        println!(
                            "  row {} [{}] makes {}; {} h; named for {}; the programme runs it at {} (capacity {})",
                            c.rows[j],
                            if sh.outs[j].len() > 1 { "joint" } else { "single" },
                            outs.join(", "),
                            f(p.cost[j]),
                            c.goods[c.main[j]],
                            f(s.lp.x[j]),
                            f(s.k[j])
                        );
                    }
                }
                for g in 0..sh.ng {
                    if p.demand[g] > 0.0 || sh.co[g] {
                        println!("  good {:<36} final demand {:<10} dual {:<10} base {:<10}{}", c.goods[g], f(p.demand[g]), f(s.lp.prices[g]), f(base[g]), if sh.co[g] { " co-product" } else { "" });
                    }
                }
                for (k, name) in c.sites.iter().enumerate() {
                    println!("  site {name}: cap {} a month, rent {}", f(p.cap[k]), f(s.lp.rents[k]));
                }
            } else {
                let abroad_h: f64 = (0..sh.nr).filter(|&j| s.abroad[j]).map(|j| s.lp.x[j] * p.cost[j]).sum();
                println!("  the programme takes {:.2} per cent of its hours from abroad", 100.0 * abroad_h / c.answer.hours.max(1e-300));
            }
            if let Some(hh) = &s.hh {
                println!("  households: {} heads, a budget of {} hours a head a month (twice the subsistence bundle at the opening prices)", f(hh.heads), f(hh.budget));
            }
            if s.lp.status != Status::Optimal {
                println!("  the programme is not optimal: no run");
                continue;
            }
            let caps = match s.kind {
                "menu" => menu_caps.clone(),
                "real" => vec![Cap::Frozen, Cap::Following, Cap::Twice],
                _ => vec![Cap::Frozen, Cap::Following],
            };
            let needs_of: Vec<bool> = if s.hh.is_some() { vec![false, true] } else { vec![false] };
            for &cap in &caps {
                for &need in &needs_of {
                    for &(arm, flow) in &runs {
                        let keep = s.kind != "menu";
                        let shocks = s.kind != "menu" || menu_shocks;
                        let o = one(si, s, arm, flow, cap, need, keep, shocks);
                        eprintln!("{} {:?} {:?} {:?} need {}: {:.2} s", c.key, cap, arm, flow, need, o.secs);
                        print_one(s, &o);
                        done.push(o);
                    }
                }
            }
            // two runs the same to the bit (arm B, flow as offered, the last capacity rule and demand, shocked up)
            let cap = if caps.contains(&Cap::Following) { Cap::Following } else { caps[0] };
            let need = *needs_of.last().unwrap();
            let a = play(s, Arm::B, Flow::Offered, cap, need, Some(1.1));
            let b = play(s, Arm::B, Flow::Offered, cap, need, Some(1.1));
            let bits = |r: &Run| -> Vec<u64> { r.months.iter().flat_map(|m| m.price.iter().chain(&m.stock).chain(&m.q).chain(&m.hours).chain(&m.rent).chain(&m.thrown).chain(&m.capacity).map(|x| x.to_bits())).collect() };
            println!();
            println!("  two runs (arm B, flow as offered, {}, {}, shocked up) are the same to the bit: {}", cap.name(), if need { "by need" } else { "fixed demand" }, if bits(&a) == bits(&b) { "yes" } else { "NO" });
        }
        summary(&setups, &done);
        if let Some(dir) = out {
            std::fs::create_dir_all(&dir).unwrap();
            pictures(&setups, &done, std::path::Path::new(&dir));
        }
        eprintln!("all of step 2: {:.1} s", t0.elapsed().as_secs_f64());
    }

    /// The two hand cases with fields, set up as `main` sets them up.
    fn hand_setups(rest: &[String]) -> Vec<Setup> {
        let path = content_path(rest);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let needs = core::needs_from_content(&text, 6, &["food", "clothing"]).unwrap();
        let mut setups = Vec::new();
        for flocks in [2, 1] {
            let mut c = bench_cases::with_fields(flocks);
            let hh = households(&mut c, &needs);
            setups.push(ready(c, Some(hh), "hand", Vec::new(), 0.0, false));
        }
        setups
    }

    /// `probe -- trace [--case wool-need|sheep-need] [--arm A|B] [--flow today|offered] [--cap frozen|following]
    /// [--fixed] [--shock 1.1] [--goods "wool;mutton"] [--from M] [--to M]`: one hand case's run, month by month,
    /// with what the price rule read: for each good named its price, anchor, stock, smoothed sales, the
    /// households' and the works' asks, what was made, what the merchants refused (thrown away), what the flow
    /// term counted as arriving, the gap and the imbalance; and each row's capacity, use at the margin and make.
    pub fn trace(rest: &[String]) {
        let key = arg(rest, "--case").unwrap_or_else(|| "wool-need".into());
        let setups = if key == "copper-acid" {
            let s1 = bench::build("s1-all", &bench::island_world());
            vec![ready(bench_cases::copper_acid(&s1.menu, &principles::step("1900")), None, "real", Vec::new(), 0.0, false)]
        } else {
            hand_setups(rest)
        };
        let s = setups.iter().find(|s| s.case.key == key).unwrap_or_else(|| panic!("no case {key}"));
        let arm = if arg(rest, "--arm").as_deref() == Some("A") { Arm::A } else { Arm::B };
        let flow = if arg(rest, "--flow").as_deref() == Some("today") { Flow::Today } else { Flow::Offered };
        let cap = match arg(rest, "--cap").as_deref() {
            Some("frozen") => Cap::Frozen,
            Some("twice") => Cap::Twice,
            _ => Cap::Following,
        };
        let need = s.hh.is_some() && !rest.iter().any(|a| a == "--fixed");
        let shock: Option<f64> = arg(rest, "--shock").and_then(|x| x.parse().ok());
        let r = play(s, arm, flow, cap, need, shock);
        let c = &s.case;
        // goods named with ";" between them (a good's name may hold a comma); all of them where none is named
        let goods: Vec<usize> = match arg(rest, "--goods") {
            Some(names) => names.split(';').map(|n| c.goods.iter().position(|&x| x == n).unwrap_or_else(|| panic!("no good {n}"))).collect(),
            None => (0..c.goods.len()).collect(),
        };
        let end = r.months.len() - 1;
        let from: usize = arg(rest, "--from").and_then(|x| x.parse().ok()).unwrap_or(1).max(1);
        let to: usize = arg(rest, "--to").and_then(|x| x.parse().ok()).unwrap_or(end).min(end);
        println!("trace: {} ({key}), {}, {}, capacity {}, demand {}, shock {}", c.name, arm.name(), flow.name(), cap.name(), if need { "by need" } else { "fixed" }, shock.map_or("none".into(), |x| format!("x{x} after month {BASE}")));
        for &g in &goods {
            println!();
            println!("{}: month, price, anchor, stock, sales (smoothed), wanted (final), asked (all), made, refused, arriving, gap, imbalance", c.goods[g]);
            for t in from..=to {
                let m = &r.months[t];
                println!(
                    "  {t:>4} {:>10.4e} {:>10.4e} {:>10.4e} {:>10.4e} {:>10.4e} {:>10.4e} {:>10.4e} {:>10.4e} {:>10.4e} {:>+8.4} {:>+8.4}",
                    m.price[g], m.anchor[g], m.stock[g], m.sales[g], m.wanted[g], m.asked[g], m.made[g], m.thrown[g], m.arriving[g], m.gap[g], m.imbalance[g]
                );
            }
        }
        println!();
        // the rows that make or take a good traced
        let sh = Shape::of(&c.problem, &c.main);
        let rows: Vec<usize> = (0..sh.nr).filter(|&j| sh.outs[j].iter().chain(&sh.ins[j]).any(|x| goods.contains(&x.0))).collect();
        println!("rows that make or take them: month, then for each row its capacity, use at the margin and make");
        let names: Vec<String> = rows.iter().map(|&j| c.rows[j].to_string()).collect();
        println!("        {}", names.join(" | "));
        for t in from..=to {
            let m = &r.months[t];
            let cells: Vec<String> = rows.iter().map(|&j| format!("{:>9.4e} {:>5.3} {:>9.4e}", m.capacity[j], m.use_sig[j], m.q[j])).collect();
            println!("  {t:>4} {}", cells.join(" | "));
        }
    }

    /// The first month after `at` from which `series` stays within a tenth of `target` to its end, counted
    /// from `at` (0: it never left), as `shock_read` counts it; None where it is outside at the end.
    fn back_of(series: &[f64], at: usize, target: f64) -> Option<usize> {
        let end = series.len() - 1;
        let within = |t: usize| (series[t] / target - 1.0).abs() <= 0.1;
        if !(target > 0.0) || !within(end) {
            return None;
        }
        let mut t = end;
        while t > at + 1 && within(t - 1) {
            t -= 1;
        }
        Some(if t == at + 1 && within(at + 1) { 0 } else { t - at })
    }

    fn months_or_never(x: Option<usize>) -> String {
        x.map_or("never".into(), |m| m.to_string())
    }

    /// `probe -- need [--out DIR]`: the verdict of 14 December (docs/designs/matter-probe.md, "The verdict, 14
    /// December"). Why arm B read as offered is the odd one out under demand by need on the two hand cases, read
    /// from the bench's own record, and what copper's chatter at twice the programme is. Each reading is printed
    /// under the core's rule and under the two diagnostics (`Settings::flow_new`, `markup`), which are not cures.
    pub fn need(rest: &[String]) {
        let t0 = std::time::Instant::now();
        let mut setups = hand_setups(rest);
        let s1 = bench::build("s1-all", &bench::island_world());
        setups.push(ready(bench_cases::copper_acid(&s1.menu, &principles::step("1900")), None, "real", Vec::new(), 0.0, false));
        let runs = [(Arm::A, Flow::Today), (Arm::A, Flow::Offered), (Arm::B, Flow::Today), (Arm::B, Flow::Offered)];
        let tag = |arm: Arm, flow: Flow| format!("{} {}", if arm == Arm::A { "A" } else { "B" }, if flow == Flow::Today { "today" } else { "offered" });
        let diags = [
            ("the core's rule", CORE),
            ("diagnostic: the flow term's asked and arriving smoothed 0.8 old, 0.2 new", Diag { flow_new: 0.2, markup: core::MARKUP }),
            ("diagnostic: the merchants' markup on the gap 0.15, not 0.5", Diag { flow_new: 1.0, markup: 0.15 }),
        ];
        println!("The verdict of 14 December: arm B read as offered under demand by need, and copper's chatter.");
        println!("Hand cases by need, {BASE} months ({} years), shocked a tenth at month {BASE} and run to month {}.", BASE / 12, BASE + AFTER);
        let mut kept: Vec<(usize, Arm, Flow, Run)> = Vec::new();
        for (dname, d) in diags {
            println!();
            println!("==== {dname} ====");
            for (si, s) in setups.iter().enumerate().filter(|x| x.1.kind == "hand") {
                let c = &s.case;
                let sh = Shape::of(&c.problem, &c.main);
                println!();
                println!("{} ({}):", c.name, c.key);
                println!("  refused: the last month in which the merchants refused anything, over the run and its two shocks (frozen; following use)");
                let mut line = String::new();
                for &(arm, flow) in &runs {
                    let mut last = Vec::new();
                    for cap in [Cap::Frozen, Cap::Following] {
                        let mut l = 0usize;
                        for shock in [None, Some(1.1), Some(0.9)] {
                            let r = play_with(s, arm, flow, cap, true, shock, d);
                            for (t, m) in r.months.iter().enumerate().skip(1) {
                                if (0..sh.ng).any(|g| m.thrown[g] > 1e-9 * m.made[g].max(1e-300)) {
                                    l = l.max(t);
                                }
                            }
                        }
                        last.push(if l == 0 { "none".to_string() } else { l.to_string() });
                    }
                    line += &format!("   {}: {}", tag(arm, flow), last.join("; "));
                }
                println!(" {line}");
                // frozen: line 2, the chatter, and the reference's knife edge
                println!("  frozen: prices (line 2) from; largest move in the last 50 months; each co-product the households buy, asked against made over the last 12 months; the programme's dual at their asks; each joint row's worth at the market against the reference's");
                for &(arm, flow) in &runs {
                    let o = one_with(si, s, arm, flow, Cap::Frozen, true, true, false, d);
                    let r = o.run.as_ref().unwrap();
                    let mut cos = Vec::new();
                    for g in (0..sh.ng).filter(|&g| sh.co[g] && c.serves.iter().any(|x| x.0 == g)) {
                        let (mut w, mut m) = (0.0, 0.0);
                        for t in BASE - 11..=BASE {
                            w += r.months[t].wanted[g];
                            m += r.months[t].made[g];
                        }
                        cos.push(format!("{} at {} asked {:+.2}% of made, dual {}", c.goods[g], f(o.v.price[g]), 100.0 * (w / m.max(1e-300) - 1.0), f(o.lp_ref[g])));
                    }
                    let refp = o.gross.as_ref().unwrap_or(&o.lp_ref);
                    let mut joints = Vec::new();
                    for j in (0..sh.nr).filter(|&j| sh.outs[j].len() > 1 && o.v.q[j] > 1e-6) {
                        let worth: f64 = sh.outs[j].iter().map(|&(g, a)| a * o.v.price[g]).sum();
                        let rw: f64 = sh.outs[j].iter().map(|&(g, a)| a * refp[g]).sum();
                        joints.push(format!("{} {} against {} ({:+.1}%)", c.rows[j], f(worth), f(rw), 100.0 * (worth / rw.max(1e-300) - 1.0)));
                    }
                    println!(
                        "   {}: prices {}; move {:.1}%; {}; reference {}; {}",
                        tag(arm, flow),
                        months_of(&o.v.lines[1]),
                        100.0 * o.v.last_move,
                        cos.join(", "),
                        if o.gross.is_some() { "grossed up" } else { "raw (no grossed-up duals)" },
                        joints.join(", ")
                    );
                }
                // following use: the shock, read four ways
                println!("  following use, each good the ruler reads, months back within a tenth: (a) of the rule's new rest, the mean of months 541-600 (the bar's ruler); (b) of the mean of months 361-600; (c) the yearly mean against (a); and the range after month 360 against (a)");
                for &(arm, flow) in &runs {
                    let o = one_with(si, s, arm, flow, Cap::Following, true, true, true, d);
                    for (factor, read, r2) in &o.shocks {
                        let r2 = r2.as_ref().unwrap();
                        let mut parts = Vec::new();
                        for x in read {
                            let p: Vec<f64> = r2.months.iter().map(|m| m.price[x.good]).collect();
                            let end = p.len() - 1;
                            let long = p[BASE + 61..=end].iter().sum::<f64>() / (end - BASE - 60) as f64;
                            let yearly: Vec<f64> = (0..=end).map(|t| if t <= BASE { p[t] } else { p[(t - 11).max(BASE + 1)..=t].iter().sum::<f64>() / (t + 1 - (t - 11).max(BASE + 1)) as f64 }).collect();
                            let (lo, hi) = p[BASE + 61..=end].iter().fold((f64::INFINITY, 0.0f64), |(a, b), &v| (a.min(v), b.max(v)));
                            parts.push(format!(
                                "{} (a) {} (b) {} (c) {}, {:+.1}% to {:+.1}%",
                                c.goods[x.good],
                                months_or_never(x.back_rest),
                                months_or_never(back_of(&p, BASE, long)),
                                months_or_never(back_of(&yearly, BASE, x.rest)),
                                100.0 * (lo / x.rest - 1.0),
                                100.0 * (hi / x.rest - 1.0)
                            ));
                        }
                        // the review's largest step of growth after the shock, on any row (a month's record holds the
                        // capacity it ran at, so the review at the end of month t shows in month t + 1)
                        let mut step = 0.0f64;
                        for j in 0..sh.nr {
                            for t in (BASE + 12..BASE + AFTER).step_by(12) {
                                let (a, b) = (r2.months[t].capacity[j], r2.months[t + 1].capacity[j]);
                                if a > 1e-6 {
                                    step = step.max(b / a - 1.0);
                                }
                            }
                        }
                        println!("   {} x{factor}: {}; the review's largest yearly step {:+.1}%", tag(arm, flow), parts.join("; "), 100.0 * step);
                    }
                    if d == CORE && s.case.key == "wool-need" && flow == Flow::Offered {
                        if let Some((_, _, Some(r2))) = o.shocks.into_iter().find(|x| x.0 > 1.0) {
                            kept.push((si, arm, flow, r2));
                        }
                    }
                }
            }
            // copper at twice the programme
            let (si, s) = setups.iter().enumerate().find(|x| x.1.case.key == "copper-acid").unwrap();
            let c = &s.case;
            let sh = Shape::of(&c.problem, &c.main);
            println!();
            println!("{} at twice the programme's activity: the goods whose price moves more than 1 per cent a month in months 251-300, by kind", c.name);
            for &(arm, flow) in &runs {
                let o = one_with(si, s, arm, flow, Cap::Twice, false, true, false, d);
                let r = o.run.as_ref().unwrap();
                let (mut chatter, mut thrown, mut unmade, mut other) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                let mut refused_on_chatter = 0.0;
                for g in 0..sh.ng {
                    let mv: Vec<f64> = (251..=BASE).map(|t| (r.months[t].price[g] / r.months[t - 1].price[g]).ln()).collect();
                    if mv.iter().all(|x| x.abs() <= 0.01) {
                        continue;
                    }
                    let made: f64 = (251..=BASE).map(|t| r.months[t].made[g]).sum();
                    let thr: f64 = (251..=BASE).map(|t| r.months[t].thrown[g]).sum();
                    let flips = mv.windows(2).filter(|w| w[0] * w[1] < 0.0).count() as f64 / (mv.len() - 1) as f64;
                    let name = c.goods[g].to_string();
                    if made <= 0.0 {
                        unmade.push(name);
                    } else if thr >= 0.9 * made {
                        thrown.push(name);
                    } else if flips >= 0.8 {
                        chatter.push(name);
                        refused_on_chatter += thr / made;
                    } else {
                        other.push(name);
                    }
                }
                let n = chatter.len() + thrown.len() + unmade.len() + other.len();
                println!("   {}: {n} moving. Glut and want in turn ({}, refused {:.1e} of their make): {}", tag(arm, flow), chatter.len(), refused_on_chatter, chatter.join("; "));
                println!("      thrown away whole, falling to nought ({}): {}", thrown.len(), if thrown.is_empty() { "none".into() } else { thrown.join("; ") });
                println!("      made by none, drifting down ({}): {}", unmade.len(), if unmade.is_empty() { "none".into() } else { unmade.join("; ") });
                if !other.is_empty() {
                    println!("      other ({}): {}", other.len(), other.join("; "));
                }
            }
        }
        if let Some(dir) = arg(rest, "--out") {
            std::fs::create_dir_all(&dir).unwrap();
            let path = std::path::Path::new(&dir).join("matter-probe-need-sawtooth.png");
            sawtooth(&path, &setups, &kept);
            println!("{}", path.display());
            // the chatter: the last 30 months of the frozen wool and of copper's sulphur at twice the programme, arm B
            // read as offered, under the core's markup and the diagnostic's
            let mut panels: Vec<(String, Vec<(String, Vec<f64>)>)> = Vec::new();
            for d in [CORE, Diag { flow_new: 1.0, markup: 0.15 }] {
                let mk = if d == CORE { "THE CORE'S MARKUP 0.5" } else { "DIAGNOSTIC: MARKUP 0.15" };
                let s = &setups[0];
                let r = play_with(s, Arm::B, Flow::Offered, Cap::Frozen, true, None, d);
                let w = s.case.goods.iter().position(|&x| x == "wool").unwrap();
                let series = |f: &dyn Fn(&core::Month) -> f64| -> Vec<f64> { (BASE - 30..=BASE).map(|t| f(&r.months[t])).collect() };
                panels.push((
                    format!("WOOL BY NEED, FROZEN: {mk}"),
                    vec![("WOOL'S PRICE".into(), series(&|m| m.price[w])), ("THE HOUSEHOLDS' ASK".into(), series(&|m| m.wanted[w])), ("THE STOCK'S GAP + 1".into(), series(&|m| 1.0 + m.gap[w]))],
                ));
            }
            for d in [CORE, Diag { flow_new: 1.0, markup: 0.15 }] {
                let mk = if d == CORE { "THE CORE'S MARKUP 0.5" } else { "DIAGNOSTIC: MARKUP 0.15" };
                let s = setups.iter().find(|s| s.case.key == "copper-acid").unwrap();
                let r = play_with(s, Arm::B, Flow::Offered, Cap::Twice, false, None, d);
                let gi = |n: &str| s.case.goods.iter().position(|&x| x == n).unwrap();
                let ri = |n: &str| s.case.rows.iter().position(|&x| x == n).unwrap();
                let (su, so2) = (gi("sulfur"), gi("SO2"));
                let (burn, claus) = (ri("burn sulfur"), ri("the Claus process"));
                let series = |f: &dyn Fn(&core::Month) -> f64| -> Vec<f64> { (BASE - 30..=BASE).map(|t| f(&r.months[t])).collect() };
                panels.push((
                    format!("COPPER AT TWICE THE PROGRAMME: {mk}"),
                    vec![
                        ("SULPHUR'S PRICE".into(), series(&|m| m.price[su])),
                        ("SO2'S PRICE".into(), series(&|m| m.price[so2])),
                        ("BURN SULFUR'S USE".into(), series(&|m| m.use_sig[burn])),
                        ("CLAUS PROCESS'S USE".into(), series(&|m| m.use_sig[claus])),
                    ],
                ));
            }
            let path = std::path::Path::new(&dir).join("matter-probe-need-chatter.png");
            chatter(&path, &panels);
            println!("{}", path.display());
        }
        eprintln!("need: {:.1} s", t0.elapsed().as_secs_f64());
    }

    /// Month-by-month series, each drawn against its own mean over the window (so that a price and a use share
    /// one axis), two panels to a row.
    fn chatter(path: &std::path::Path, panels: &[(String, Vec<(String, Vec<f64>)>)]) {
        let (pw, ph) = (760i64, 380i64);
        let rows = panels.len().div_ceil(2) as i64;
        let (w, h) = (110 + 2 * pw, 110 + rows * (ph + 120));
        let mut img = Image::new(w as usize, h as usize, [255, 255, 255]);
        img.text(30, 16, "A MONTH OF GLUT, A MONTH OF WANT: THE LAST 30 MONTHS OF 300, ARM B READ AS OFFERED", 3, [20, 20, 20]);
        img.text(30, 46, "EACH SERIES OVER ITS OWN MEAN OF THE 30 MONTHS. NONE OF THESE GOODS IS REFUSED IN THESE MONTHS.", 2, [80, 80, 80]);
        for (k, (label, series)) in panels.iter().enumerate() {
            let x0 = 100 + (k as i64 % 2) * pw;
            let y0 = 120 + (k as i64 / 2) * (ph + 120);
            let (x1, y1) = (x0 + pw - 130, y0 + ph - 60);
            let (lo, hi) = (0.0f64, 2.0f64);
            let n = series[0].1.len();
            let px = |t: usize| x0 + (t as f64 / (n - 1) as f64 * (x1 - x0) as f64) as i64;
            let py = |v: f64| y1 - ((v.clamp(lo, hi) - lo) / (hi - lo) * (y1 - y0) as f64) as i64;
            img.text(x0 as usize, (y0 - 26) as usize, label, 2, [20, 20, 20]);
            for v in [0.0, 0.5, 1.0, 1.5, 2.0] {
                img.line(x0, py(v), x1, py(v), [232, 232, 232]);
                img.text((x0 - 60).max(0) as usize, (py(v) - 5).max(0) as usize, &format!("{v:.1}"), 2, [90, 90, 90]);
            }
            img.frame(x0, y0, x1, y1, [60, 60, 60]);
            for (i, (name, v)) in series.iter().enumerate() {
                let mean = v.iter().sum::<f64>() / v.len() as f64;
                let col = palette(i);
                for t in 1..v.len() {
                    img.thick(px(t - 1), py(v[t - 1] / mean.max(1e-300)), px(t), py(v[t] / mean.max(1e-300)), 3, col);
                }
                img.rect(x0 + (i as i64 % 2) * 300, y1 + 14 + (i as i64 / 2) * 22, x0 + (i as i64 % 2) * 300 + 20, y1 + 26 + (i as i64 / 2) * 22, col);
                img.text((x0 + (i as i64 % 2) * 300 + 28) as usize, (y1 + 14 + (i as i64 / 2) * 22) as usize, name, 2, col);
            }
        }
        img.save(path).unwrap();
    }

    /// Mutton's price after the shock beside the capacity of the flock that makes it, one panel a run: the band of
    /// a tenth about the rule's new rest (the mean of months 541-600, the bar's ruler) shaded, the mean of months
    /// 361-600 dashed, the months outside the band marked in red.
    fn sawtooth(path: &std::path::Path, setups: &[Setup], kept: &[(usize, Arm, Flow, Run)]) {
        let (pw, ph, cap_h) = (760i64, 430i64, 150i64);
        let n = kept.len().max(1) as i64;
        let (w, h) = (110 + n * pw, 150 + ph + cap_h + 90);
        let mut img = Image::new(w as usize, h as usize, [255, 255, 255]);
        img.text(30, 16, "WOOL AND MUTTON BY NEED, CAPACITY FOLLOWING USE, THE HEADS UP A TENTH AT MONTH 300", 3, [20, 20, 20]);
        img.text(30, 46, "MUTTON'S PRICE, HOURS A UNIT. SHADED: A TENTH EITHER SIDE OF THE MEAN OF MONTHS 541-600 (THE RULER). DASHED: THE MEAN OF MONTHS 361-600.", 2, [80, 80, 80]);
        img.text(30, 66, "BLUE: THE PRICE. RED: A MONTH OUTSIDE THE SHADED BAND. BELOW: THE MEAT SHEEP'S CAPACITY, UNITS A MONTH (FIVE YEARS OF WEAR, THEN ONE STEP OF GROWTH).", 2, [80, 80, 80]);
        let (t0, t1) = (240usize, BASE + AFTER);
        for (k, (si, arm, flow, r)) in kept.iter().enumerate() {
            let c = &setups[*si].case;
            let g = c.goods.iter().position(|&x| x == "mutton").unwrap();
            let j = c.rows.iter().position(|&x| x == "meat sheep").unwrap();
            let p: Vec<f64> = r.months.iter().map(|m| m.price[g]).collect();
            let rest = p[t1 - 59..=t1].iter().sum::<f64>() / 60.0;
            let long = p[BASE + 61..=t1].iter().sum::<f64>() / (t1 - BASE - 60) as f64;
            let x0 = 100 + k as i64 * pw;
            let (x1, y0, y1) = (x0 + pw - 130, 130i64, 130 + ph);
            let (lo, hi) = (rest * 0.85, rest * 1.15);
            let px = |t: usize| x0 + ((t - t0) as f64 / (t1 - t0) as f64 * (x1 - x0) as f64) as i64;
            let py = |v: f64| y1 - ((v.clamp(lo, hi) - lo) / (hi - lo) * (y1 - y0) as f64) as i64;
            img.text(x0 as usize, (y0 - 34) as usize, &format!("{}, {}", if *arm == Arm::A { "ARM A" } else { "ARM B" }, if *flow == Flow::Today { "FLOW TODAY" } else { "FLOW OFFERED" }), 2, [20, 20, 20]);
            img.rect(px(BASE + 1), py(rest * 1.1), x1, py(rest * 0.9), [226, 236, 248]);
            for v in [lo, rest * 0.9, rest, rest * 1.1, hi] {
                img.line(x0, py(v), x1, py(v), [232, 232, 232]);
                img.text((x0 - 80).max(0) as usize, (py(v) - 5).max(0) as usize, &f(v), 2, [90, 90, 90]);
            }
            let mut x = px(BASE + 61);
            while x < x1 {
                img.thick(x, py(long), (x + 10).min(x1), py(long), 2, [90, 90, 90]);
                x += 18;
            }
            for yr in (t0 / 12..=t1 / 12).step_by(5) {
                let xx = px(yr * 12);
                img.line(xx, y0, xx, y1 + cap_h + 20, [236, 236, 236]);
                img.text((xx - 10).max(0) as usize, (y1 + cap_h + 28) as usize, &format!("{yr}"), 2, [90, 90, 90]);
            }
            img.thick(px(BASE), y0, px(BASE), y1, 2, [120, 120, 120]);
            img.thick(px(BASE + 36), y0, px(BASE + 36), y1, 2, [200, 60, 60]);
            img.text((px(BASE + 36) + 4) as usize, (y0 + 4) as usize, "36 MONTHS", 2, [200, 60, 60]);
            img.frame(x0, y0, x1, y1, [60, 60, 60]);
            for t in t0 + 1..=t1 {
                img.thick(px(t - 1), py(p[t - 1]), px(t), py(p[t]), 2, [40, 90, 170]);
            }
            for t in BASE + 1..=t1 {
                if (p[t] / rest - 1.0).abs() > 0.1 {
                    img.rect(px(t) - 3, py(p[t]) - 3, px(t) + 3, py(p[t]) + 3, [210, 30, 30]);
                }
            }
            // the capacity beneath
            let (cy0, cy1) = (y1 + 20, y1 + 20 + cap_h - 20);
            let kv: Vec<f64> = r.months.iter().map(|m| m.capacity[j]).collect();
            let (klo, khi) = kv[t0..=t1].iter().fold((f64::INFINITY, 0.0f64), |(a, b), &v| (a.min(v), b.max(v)));
            let ky = |v: f64| cy1 - ((v - klo * 0.95) / (khi * 1.05 - klo * 0.95) * (cy1 - cy0) as f64) as i64;
            img.frame(x0, cy0, x1, cy1, [60, 60, 60]);
            for t in t0 + 1..=t1 {
                img.thick(px(t - 1), ky(kv[t - 1]), px(t), ky(kv[t]), 2, palette(3));
            }
            img.text((x0 - 80).max(0) as usize, (cy0 + 2) as usize, &f(khi), 2, [90, 90, 90]);
            img.text((x0 - 80).max(0) as usize, (cy1 - 12) as usize, &f(klo), 2, [90, 90, 90]);
        }
        img.text((w / 2 - 40) as usize, (h - 30) as usize, "YEARS", 2, [60, 60, 60]);
        img.save(path).unwrap();
    }

    fn months_of(l: &core::Line) -> String {
        if !l.applies {
            "-".into()
        } else if l.met {
            format!("{}", l.from.unwrap_or(0))
        } else {
            l.from.map_or("never".to_string(), |m| format!("late {m}"))
        }
    }

    /// The largest swing after a shock and the months back of the slowest, against the rule's new rest,
    /// with how many came back inside 36: for the co-products, and for the single goods.
    fn shock_line(read: &[ShockGood]) -> (String, String) {
        let part = |co: bool| -> String {
            let g: Vec<&ShockGood> = read.iter().filter(|x| x.co == co).collect();
            if g.is_empty() {
                return "none".into();
            }
            let swing = g.iter().map(|x| x.swing).fold(0.0, f64::max);
            let worst = if g.iter().any(|x| x.back_rest.is_none()) { "never".to_string() } else { format!("{}", g.iter().map(|x| x.back_rest.unwrap()).max().unwrap()) };
            let met = g.iter().filter(|x| x.ruler_met()).count();
            format!("{:.1}% back {} ({}/{} in 36)", swing * 100.0, worst, met, g.len())
        };
        (part(true), part(false))
    }

    fn print_one(s: &Setup, o: &One) {
        let c = &s.case;
        let sh = Shape::of(&c.problem, &c.main);
        println!();
        println!(
            "-- {}, {}, capacity {}, demand {}: the bar {}",
            o.arm.name(),
            o.flow.name(),
            o.cap.name(),
            if o.need { "by need (read against the programme at the households' last asks)" } else { "fixed" },
            if o.v.passes() { "MET" } else { "not met" }
        );
        println!(
            "   lines (from month, of {BASE}, {} years): steady {}, prices {}, books {}, unwanted {}; error raw {}, grossed {}; hours / programme's {}; books {} (relative {})",
            BASE / 12,
            months_of(&o.v.lines[0]),
            months_of(&o.v.lines[1]),
            months_of(&o.v.lines[2]),
            months_of(&o.v.lines[3]),
            f(o.v.werr_raw),
            o.v.werr_grossed.map_or("-".into(), f),
            f(o.v.hours / c.answer.hours.max(1e-300)),
            f(o.books),
            f(o.books_rel)
        );
        println!("   largest move of a price in the last 50 months {:.2} per cent", o.v.last_move * 100.0);
        if s.kind == "menu" {
            println!("   hours from abroad, the last 12 months: {:.2} per cent", o.abroad_share * 100.0);
            let mut far: Vec<(f64, usize)> = (0..sh.ng).filter(|&g| o.lp_ref[g] > 1e-12 && c.problem.demand[g] > 0.0).map(|g| ((o.v.price[g] / o.lp_ref[g]).ln().abs(), g)).collect();
            far.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let fars: Vec<String> = far.iter().map(|&(e, g)| format!("{} {} against {} (x{:.2})", c.goods[g], f(o.v.price[g]), f(o.lp_ref[g]), e.exp())).collect();
            println!("   the goods with a final demand, mean of the last 12 months: {}", fars.join("; "));
            // the goods whose stock is nought at the end while asked for: what starves the menu, if anything
            let bare: Vec<String> = o.bare.iter().take(12).map(|&g| c.goods[g].to_string()).collect();
            println!("   goods asked for with bare shelves at the end ({}): {}", o.bare.len(), if bare.is_empty() { "none".into() } else { bare.join("; ") });
            let base = core::whole_cost(&c.problem);
            let mut mv = 0usize;
            let mut at_ceiling = 0usize;
            for g in 0..sh.ng {
                if o.v.drift[g].abs() > 0.01 {
                    mv += 1;
                }
                if o.v.price[g] >= 0.99 * core::PRICE_CEILING * base[g].max(1e-12) {
                    at_ceiling += 1;
                }
            }
            println!("   goods whose price drifted more than 1 per cent over the last 50 months: {mv} of {}; at their ceiling: {at_ceiling}", sh.ng);
        } else {
            let mut co: Vec<String> = Vec::new();
            for g in 0..sh.ng {
                if sh.co[g] && o.lp_ref[g] > 1e-12 {
                    let t = o.gross.as_ref().map_or(o.lp_ref[g], |gr| gr[g]);
                    co.push(format!("{} {} against {} ({:+.1}%)", c.goods[g], f(o.v.price[g]), f(t), (o.v.price[g] / t - 1.0) * 100.0));
                }
            }
            println!("   co-products the programme prices, mean of the last 12 months: {}", if co.is_empty() { "none".into() } else { co.join("; ") });
            let fin: Vec<String> = (0..sh.ng)
                .filter(|&g| !sh.co[g] && c.problem.demand[g] > 0.0)
                .map(|g| {
                    let t = o.gross.as_ref().map_or(o.lp_ref[g], |gr| gr[g]);
                    format!("{} {} against {} ({:+.1}%)", c.goods[g], f(o.v.price[g]), f(t), (o.v.price[g] / t.max(1e-300) - 1.0) * 100.0)
                })
                .collect();
            println!("   single goods with a final demand, mean of the last 12 months: {}", if fin.is_empty() { "none".into() } else { fin.join("; ") });
            // the goods furthest from the programme by value used (the cause of a large error, where there is one)
            let mut far: Vec<(f64, usize)> = (0..sh.ng).filter(|&g| o.lp_ref[g] > 1e-12).map(|g| ((o.v.price[g] / o.lp_ref[g]).ln().abs(), g)).collect();
            far.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let far: Vec<String> = far.iter().take(5).map(|&(e, g)| format!("{} x{:.2}", c.goods[g], e.exp())).collect();
            println!("   furthest from the programme's dual (ratio either way): {}", far.join("; "));
            // the rows the programme runs, against the run's last 12 months
            let r = o.run.as_ref().unwrap();
            let end = r.months.len() - 1;
            // the goods whose prices still move most over the last 50 months, and how
            let mut mv: Vec<(f64, usize)> = (0..sh.ng)
                .map(|g| ((end - 49..=end).map(|t| (r.months[t].price[g] / r.months[t - 1].price[g]).ln().abs()).fold(0.0, f64::max), g))
                .filter(|x| x.0 > 0.01)
                .collect();
            mv.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let mvs: Vec<String> = mv
                .iter()
                .take(6)
                .map(|&(x, g)| {
                    let (lo, hi) = (end - 49..=end).map(|t| r.months[t].price[g]).fold((f64::INFINITY, 0.0f64), |(a, b), p| (a.min(p), b.max(p)));
                    format!("{} {:.1}% (between {} and {}, base {})", c.goods[g], x * 100.0, f(lo), f(hi), f(r.base[g]))
                })
                .collect();
            println!("   goods still moving more than 1 per cent a month in the last 50 ({} of {}): {}", mv.len(), sh.ng, if mvs.is_empty() { "none".into() } else { mvs.join("; ") });
            // (MATTER_PROBE_TRACE=good prints that good's last 24 months on stderr, to read how it moves)
            if let Ok(name) = std::env::var("MATTER_PROBE_TRACE") {
                if let Some(g) = c.goods.iter().position(|&x| x == name) {
                    eprintln!("trace {} {} {:?} {:?} {:?}: month price anchor stock asked wanted made sold thrown", c.key, name, o.arm, o.flow, o.cap);
                    for t in end - 23..=end {
                        let m = &r.months[t];
                        eprintln!("  {t} {:.5e} {:.5e} {:.4e} {:.4e} {:.4e} {:.4e} {:.4e} {:.4e}", m.price[g], m.anchor[g], m.stock[g], m.asked[g], m.wanted[g], m.made[g], m.sold[g], m.thrown[g]);
                    }
                    let makers: Vec<usize> = (0..sh.nr).filter(|&j| sh.outs[j].iter().any(|x| x.0 == g)).collect();
                    for j in makers {
                        eprintln!("  maker {}: q {:?}", c.rows[j], (end - 7..=end).map(|t| format!("{:.4e}", r.months[t].q[j])).collect::<Vec<_>>());
                    }
                }
            }
            let mut acts: Vec<String> = Vec::new();
            for j in 0..sh.nr {
                if c.answer.x[j] > 1e-12 || o.v.q[j] > 1e-12 {
                    let ratio = o.v.q[j] / c.answer.x[j].max(1e-300);
                    if !(0.9..=1.1).contains(&ratio) {
                        let short: Vec<String> = sh.ins[j].iter().filter(|&&(g, _)| r.months[end].asked[g] > 0.0 && r.months[end].stock[g] < 1e-9 * r.months[end].asked[g]).map(|&(g, _)| c.goods[g].to_string()).collect();
                        acts.push(format!("{} {} (programme {}, capacity {}{})", c.rows[j], f(o.v.q[j]), f(c.answer.x[j]), f(r.months[end].capacity[j]), if short.is_empty() { String::new() } else { format!(", short of {}", short.join(", ")) }));
                    }
                }
            }
            println!("   rows more than a tenth off the programme's activity, mean of the last 12 months: {}", if acts.is_empty() { "none".into() } else { acts.join("; ") });
            for u in &o.v.unwanted {
                println!(
                    "   unwanted co-product {} at {} (floor {}): a month over the last 50, beyond use {}, thrown {}, stocked {} (programme's surplus {})",
                    c.goods[u.good],
                    f(u.price),
                    f(u.floor),
                    f(u.beyond_use),
                    f(u.thrown),
                    f(u.stocked),
                    f(u.lp_surplus)
                );
            }
            for j in 0..sh.nr {
                if sh.outs[j].len() > 1 {
                    let worth: f64 = sh.outs[j].iter().map(|&(g, a)| a * o.v.price[g]).sum();
                    let inputs: f64 = sh.ins[j].iter().map(|&(g, a)| a * o.v.price[g]).sum();
                    let lpw: f64 = sh.outs[j].iter().map(|&(g, a)| a * o.lp_ref[g]).sum();
                    println!(
                        "   joint row {}: worth {} a unit at the market against its cost {}, the programme's worth {}; runs at {} (programme {})",
                        c.rows[j],
                        f(worth),
                        f(c.problem.cost[j] + inputs),
                        f(lpw),
                        f(o.v.q[j]),
                        f(c.answer.x[j])
                    );
                }
            }
        }
        for (factor, read, _) in &o.shocks {
            let (co, single) = shock_line(read);
            println!("   shock x{factor}: co-products' largest swing {co}; single goods {single}");
            if s.kind != "menu" {
                for x in read {
                    println!(
                        "      {} {}: at month {BASE} {}, swing {:.1}%, new rest {} (back {}), programme {} (back {})",
                        if x.co { "co" } else { "single" },
                        c.goods[x.good],
                        f(x.p_at),
                        x.swing * 100.0,
                        f(x.rest),
                        x.back_rest.map_or("never".into(), |m| format!("in {m} months")),
                        x.prog.map_or("-".into(), f),
                        x.back_prog.map_or("never".into(), |m| format!("in {m} months"))
                    );
                }
            }
        }
        println!("   time: {:.3} s for the run and its shocks (wall, one thread)", o.secs);
    }

    fn summary(setups: &[Setup], done: &[One]) {
        println!();
        println!("==== summary, step 2: {BASE} months ({} years) a run; shocks at month {BASE} to month {} ====", BASE / 12, BASE + AFTER);
        println!(
            "{:<13} {:<8} {:<6} {:<3} {:<7} {:<4} {:<9} {:<9} {:>8} {:>8} {:>7} {:<30} {:<30} {:>7}",
            "case", "capacity", "demand", "arm", "flow", "bar", "steady", "prices", "err raw", "err grs", "hrs/lp", "shock up: co swing, back", "shock down: co swing, back", "secs"
        );
        for o in done {
            let s = &setups[o.setup];
            let up = o.shocks.iter().find(|x| x.0 > 1.0).map(|x| shock_line(&x.1).0);
            let down = o.shocks.iter().find(|x| x.0 < 1.0).map(|x| shock_line(&x.1).0);
            println!(
                "{:<13} {:<8} {:<6} {:<3} {:<7} {:<4} {:<9} {:<9} {:>8} {:>8} {:>7} {:<30} {:<30} {:>7.2}",
                s.case.key,
                match o.cap {
                    Cap::Frozen => "frozen",
                    Cap::Following => "follows",
                    Cap::Twice => "twice lp",
                },
                if o.need { "need" } else { "fixed" },
                if o.arm == Arm::A { "A" } else { "B" },
                if o.flow == Flow::Today { "today" } else { "offered" },
                if o.v.passes() { "met" } else { "not" },
                months_of(&o.v.lines[0]),
                months_of(&o.v.lines[1]),
                f(o.v.werr_raw),
                o.v.werr_grossed.map_or("-".into(), f),
                f(o.v.hours / s.case.answer.hours.max(1e-300)),
                up.unwrap_or("-".into()),
                down.unwrap_or("-".into()),
                o.secs
            );
        }
        let books = done.iter().map(|o| o.books).fold(0.0, f64::max);
        let rel = done.iter().map(|o| o.books_rel).fold(0.0, f64::max);
        let small = done.iter().filter(|o| setups[o.setup].kind == "hand").map(|o| o.books).fold(0.0, f64::max);
        println!("the books' largest gap in any month of any run: {} absolute ({} on the hand cases), {} relative to the good's make and stock", f(books), f(small), f(rel));
    }

    /// One panel of a picture: a run, and where it is a shock's, the goods' reading after it.
    struct Panel<'a> {
        label: String,
        run: &'a Run,
        shock: Option<&'a [ShockGood]>,
    }

    /// Price paths, panel by panel, two to a row: each good its colour, on a logarithm; a shock's panel
    /// draws the shock's month, the 36-month mark and the band of a tenth about each good's new rest.
    fn draw(path: &std::path::Path, title: &str, sub: &str, goods: &[(usize, &str)], panels: &[Panel], duals: Option<&[f64]>) {
        let cols = panels.len().clamp(1, 2);
        let rows = panels.len().div_ceil(2).max(1);
        let (pw, ph) = (720usize, 520usize);
        let legend_rows = goods.len().div_ceil(6);
        let (w, h) = (90 + cols * pw, 100 + rows * ph + 30 * legend_rows + 20);
        let mut img = Image::new(w, h, [255, 255, 255]);
        img.text(30, 16, title, 3, [20, 20, 20]);
        img.text(30, 42, sub, 2, [80, 80, 80]);
        for (pi, pn) in panels.iter().enumerate() {
            let x0 = 90 + (pi % 2) as i64 * pw as i64;
            let y0 = 100 + (pi / 2) as i64 * ph as i64 + 40;
            let x1 = x0 + pw as i64 - 110;
            let y1 = y0 + ph as i64 - 110;
            let months = pn.run.months.len() - 1;
            let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
            for m in &pn.run.months {
                for &(g, _) in goods {
                    let x = m.price[g];
                    if x > 1e-12 {
                        lo = lo.min(x);
                        hi = hi.max(x);
                    }
                }
            }
            if let Some(d) = duals {
                for &(g, _) in goods {
                    if d[g] > 1e-12 {
                        lo = lo.min(d[g]);
                        hi = hi.max(d[g]);
                    }
                }
            }
            if !lo.is_finite() {
                lo = 1e-3;
                hi = 1.0;
            }
            let (ly0, ly1) = ((lo * 0.8).log10().floor(), (hi * 1.25).log10().ceil());
            let ly1 = if ly1 <= ly0 { ly0 + 1.0 } else { ly1 };
            let px = |t: usize| x0 + (t as f64 / months.max(1) as f64 * (x1 - x0) as f64) as i64;
            let py = |v: f64| y1 - ((v.max(1e-300).log10().clamp(ly0, ly1) - ly0) / (ly1 - ly0) * (y1 - y0) as f64) as i64;
            img.text(x0 as usize, (y0 - 26) as usize, &pn.label, 2, [20, 20, 20]);
            for e in (ly0 as i32)..=(ly1 as i32) {
                let y = py(10f64.powi(e));
                img.line(x0, y, x1, y, [228, 228, 228]);
                img.text((x0 - 70).max(0) as usize, (y - 5).max(0) as usize, &format!("1E{e}"), 2, [90, 90, 90]);
            }
            let step = if months > 360 { 10 } else { 5 };
            for yr in (0..=months / 12).step_by(step) {
                let x = px(yr * 12);
                img.line(x, y0, x, y1, [236, 236, 236]);
                img.text((x - 8).max(0) as usize, y1 as usize + 8, &format!("{yr}"), 2, [90, 90, 90]);
            }
            img.text((x0 + 250) as usize, y1 as usize + 26, "YEARS", 2, [60, 60, 60]);
            if let Some(read) = pn.shock {
                let xs = px(BASE);
                for (k, &(g, _)) in goods.iter().enumerate() {
                    if let Some(x) = read.iter().find(|x| x.good == g) {
                        let col = palette(k);
                        let light = [(col[0] as u16 / 4 + 190) as u8, (col[1] as u16 / 4 + 190) as u8, (col[2] as u16 / 4 + 190) as u8];
                        img.rect(xs, py(x.rest * 1.1), x1, py(x.rest / 1.1), light);
                    }
                }
                let x36 = px(BASE + 36);
                img.thick(xs, y0, xs, y1, 2, [120, 120, 120]);
                img.thick(x36, y0, x36, y1, 2, [200, 60, 60]);
                img.text((x36 + 4) as usize, (y0 + 4) as usize, "36 MONTHS", 2, [200, 60, 60]);
            }
            img.frame(x0, y0, x1, y1, [60, 60, 60]);
            for (k, &(g, _)) in goods.iter().enumerate() {
                let col = palette(k);
                if let Some(d) = duals {
                    if d[g] > 1e-12 {
                        let y = py(d[g]);
                        let mut x = x0;
                        while x < x1 {
                            img.thick(x, y, (x + 10).min(x1), y, 2, col);
                            x += 18;
                        }
                    }
                }
                for t in 1..=months {
                    let (a, b) = (pn.run.months[t - 1].price[g], pn.run.months[t].price[g]);
                    img.thick(px(t - 1), py(a), px(t), py(b), 3, col);
                }
            }
        }
        for (k, &(_, name)) in goods.iter().enumerate() {
            let col = palette(k);
            let x = 90 + (k % 6) * 230;
            let y = h - 20 - 30 * legend_rows + 30 * (k / 6);
            img.rect(x as i64, y as i64, x as i64 + 22, y as i64 + 12, col);
            img.text(x + 28, y, &name.chars().take(24).collect::<String>().to_uppercase(), 2, col);
        }
        img.save(path).unwrap();
    }

    /// The goods a case's pictures draw: its joint rows' outputs and its final goods, at most twelve.
    fn drawn(s: &Setup) -> Vec<(usize, &'static str)> {
        let c = &s.case;
        let sh = Shape::of(&c.problem, &c.main);
        let mut g: Vec<usize> = Vec::new();
        for j in 0..sh.nr {
            if sh.outs[j].len() > 1 {
                for &(x, _) in &sh.outs[j] {
                    if !g.contains(&x) {
                        g.push(x);
                    }
                }
            }
        }
        for x in 0..sh.ng {
            if c.problem.demand[x] > 0.0 && !g.contains(&x) {
                g.push(x);
            }
        }
        g.truncate(12);
        g.into_iter().map(|x| (x, c.goods[x])).collect()
    }

    fn label(o: &One, what: &str) -> String {
        format!(
            "{}: {}, {}, CAPACITY {}{}. BAR {}, ERROR {}",
            what,
            if o.arm == Arm::A { "ARM A" } else { "ARM B" },
            if o.flow == Flow::Today { "FLOW TODAY" } else { "FLOW OFFERED" },
            o.cap.name().to_uppercase(),
            if o.need { ", BY NEED" } else { "" },
            if o.v.passes() { "MET" } else { "NOT MET" },
            f(o.v.werr_grossed.unwrap_or(o.v.werr_raw))
        )
    }

    fn pictures(setups: &[Setup], done: &[One], dir: &std::path::Path) {
        let score = |o: &One| if o.v.passes() { 0.0 } else { 1e6 } + o.v.werr_grossed.unwrap_or(o.v.werr_raw);
        for (si, s) in setups.iter().enumerate() {
            if s.kind == "menu" {
                continue;
            }
            let goods = drawn(s);
            let key = s.case.key;
            // the best and the worst arm, frozen above following use, fixed demand
            let mut panels = Vec::new();
            for cap in [Cap::Frozen, Cap::Following] {
                let mine: Vec<&One> = done.iter().filter(|o| o.setup == si && o.cap == cap && !o.need).collect();
                if mine.is_empty() {
                    continue;
                }
                let best = mine.iter().min_by(|a, b| score(a).total_cmp(&score(b))).unwrap();
                let worst = mine.iter().max_by(|a, b| score(a).total_cmp(&score(b))).unwrap();
                panels.push(Panel { label: label(best, "BEST"), run: best.run.as_ref().unwrap(), shock: None });
                panels.push(Panel { label: label(worst, "WORST"), run: worst.run.as_ref().unwrap(), shock: None });
            }
            let title = format!("{}: PRICES BY MONTH, {} MONTHS ({} YEARS)", s.case.name.to_uppercase(), BASE, BASE / 12);
            let sub = "ONE TOWN, NO TRADE, NO CARRIAGE. TOP: CAPACITY FROZEN; BELOW: FOLLOWING USE. DASHED: THE PROGRAMME'S DUAL. LOG SCALE, HOURS A UNIT.";
            let file = dir.join(format!("matter-probe-2-{key}.png"));
            draw(&file, &title, sub, &goods, &panels, Some(&s.lp.prices));
            println!("{}", file.display());
            // fixed demand beside demand by need, each shocked up (where the case has households)
            if s.hh.is_some() {
                let mut panels = Vec::new();
                for need in [false, true] {
                    if let Some(o) = done.iter().find(|o| o.setup == si && o.cap == Cap::Frozen && o.need == need && o.arm == Arm::B && o.flow == Flow::Offered) {
                        if let Some((_, read, Some(r))) = o.shocks.iter().find(|x| x.0 > 1.0) {
                            panels.push(Panel { label: format!("{}: ARM B, FLOW OFFERED, FROZEN; UP A TENTH AT MONTH {BASE}", if need { "BY NEED (THE HEADS)" } else { "FIXED (MEAT)" }), run: r, shock: Some(read) });
                        }
                    }
                }
                let title = format!("{}: FIXED DEMAND BESIDE DEMAND BY NEED, {} MONTHS ({} YEARS)", s.case.name.to_uppercase(), BASE + AFTER, (BASE + AFTER) / 12);
                let sub = "GREY: THE SHOCK. RED: 36 MONTHS AFTER. SHADED: A TENTH EITHER SIDE OF EACH GOOD'S NEW REST. ONE TOWN, NO TRADE, NO CARRIAGE.";
                let file = dir.join(format!("matter-probe-2-{key}-need.png"));
                draw(&file, &title, sub, &goods, &panels, None);
                println!("{}", file.display());
            }
            // one shock's path: arm B, flow as offered, following use, up and down
            if let Some(o) = done.iter().find(|o| o.setup == si && o.cap == Cap::Following && !o.need && o.arm == Arm::B && o.flow == Flow::Offered) {
                let panels: Vec<Panel> = o
                    .shocks
                    .iter()
                    .filter_map(|(factor, read, r)| r.as_ref().map(|r| Panel { label: format!("X{factor} AT MONTH {BASE}: ARM B, FLOW OFFERED, FOLLOWING USE"), run: r, shock: Some(read) }))
                    .collect();
                let title = format!("{}: A SHOCK OF A TENTH TO ITS DEMAND, {} MONTHS ({} YEARS)", s.case.name.to_uppercase(), BASE + AFTER, (BASE + AFTER) / 12);
                let sub = "GREY: THE SHOCK. RED: 36 MONTHS AFTER. SHADED: A TENTH EITHER SIDE OF EACH GOOD'S NEW REST (THE MEAN OF ITS LAST 60 MONTHS). ONE TOWN, NO TRADE.";
                let file = dir.join(format!("matter-probe-2-{key}-shock.png"));
                draw(&file, &title, sub, &goods, &panels, None);
                println!("{}", file.display());
            }
        }
    }
}
