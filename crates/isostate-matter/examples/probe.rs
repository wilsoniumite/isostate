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

fn main() {
    let rest: Vec<String> = std::env::args().skip(1).collect();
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
