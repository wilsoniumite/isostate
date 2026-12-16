//! Plant as goods with a life (docs/designs/matter-plant.md): what `p.era.plant` moves, on Earth's generic
//! endowment. Prints how many rows have a bill and which the durable table holds; a step's rounds to its fixed
//! point at r = 0.05, 0.06, 0.10 and 0.12; and the run from 1750 to 2050 with plant off and on, at r = 0.06 and
//! 0.12: iron and steel a head beside history's ruler, the new plant the carry builds, the least sizes that
//! swing, the rounds of the rents, the share of hours still resting on stated plant hours, and the run's time.
//! Then the goods whose prices plant moves most, at 1850 and 1950. With `--bills test` the runs are made again
//! with plant.rs's test bills: TEST VALUES, not the game's.
//!
//! cargo run --profile work -p isostate-matter --example plant -- [--out DIR] [--bills test] [--quick]
//!
//! --quick runs the decades 1750 to 1900 only. The run's loop is `history::run_with`'s, written out here so that
//! each decade's menu and carry can be read; the first run with plant on is checked against `run_with` itself.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::picture::{palette, Image};
use isostate_matter::plant::{self, test_values, Plan, RowBills, Source};
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::worlds::{self, Setup};
use isostate_matter::Menu;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-plant").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let quick = args.iter().any(|a| a == "--quick");
    let test = get("--bills").as_deref() == Some("test");
    let years: Vec<i32> = history::decades().into_iter().filter(|&y| !quick || y <= 1900).collect();
    let wf = worlds::load(&worlds::dir().join("others").join("earth.toml"));
    let t = std::time::Instant::now();
    let off = worlds::setup_with(&wf, None, &Settings::default());
    println!("region: the generic endowment; menu {} goods, {} rows, built in {:.1} s", off.m.goods.len(), off.m.rows.len(), t.elapsed().as_secs_f64());
    println!("r is p.era.r, 0.06 by default (the core's rail_hurdle); 0.12 is the core's hurdle, reported beside it");
    println!("every ratio here rests on rows nobody has yet read against a source");

    let mut sources: Vec<Source> = vec![plant::BILLS];
    if test {
        sources.push(test_values::SOURCE_NO_LEAST);
        sources.push(test_values::SOURCE);
    }
    let mut runs: Vec<Run> = Vec::new();
    let t = std::time::Instant::now();
    runs.push(run(&off, None, &years, 0.0));
    println!("\nthe run with plant off: {} decades in {:.1} s of wall time", years.len(), t.elapsed().as_secs_f64());
    for src in &sources {
        let mut s = Settings::default();
        s.era.plant = true;
        let e = plant::with_source(*src, || worlds::setup_with(&wf, None, &s));
        census(&e, src);
        steps(&e, src);
        for r in [0.06, 0.12] {
            runs.push(plant::with_source(*src, || run(&e, Some(src.name), &years, r)));
        }
        if src.name == plant::BILLS.name && !quick {
            // the loop below is run_with's: checked once, with plant on at r = 0.06; and the run's time, the
            // library's own calls timed the same way, each twice (the machine is shared: the lesser of the two)
            let o = Opts { era: EraSettings { plant: true, ..EraSettings::default() }, ..Opts::default() };
            let (mut t_on, mut t_off) = (f64::INFINITY, f64::INFINITY);
            let mut w = Vec::new();
            for _ in 0..2 {
                let t = std::time::Instant::now();
                w = history::run_with(&e.m, &e.top, &e.d, &e.pr, &o);
                t_on = t_on.min(t.elapsed().as_secs_f64());
                let t = std::time::Instant::now();
                let _ = history::run(&off.m, &off.top, &Opts::default());
                t_off = t_off.min(t.elapsed().as_secs_f64());
            }
            let mine = runs.iter().find(|x| x.source == Some(src.name) && x.r == 0.06).unwrap();
            let same = w.iter().zip(&mine.solves).all(|(a, b)| a.x.iter().zip(&b.x).all(|(p, q)| p.to_bits() == q.to_bits()) && a.rounds == b.rounds);
            println!("\nthe example's loop against history::run_with, plant on at r = 0.06: {}", if same { "the same to the bit" } else { "NOT THE SAME" });
            println!("the run's time, wall, the lesser of two: history::run with plant off {t_off:.1} s; history::run_with with plant on (the crate's bills) {t_on:.1} s, {:.2} times",
                t_on / t_off);
        }
        report(&off, &e, &runs, src, &years, &out);
    }
}

/// One run and what it saw each decade.
struct Run {
    source: Option<&'static str>,
    r: f64,
    secs: f64,
    solves: Vec<Solve>,
    seen: Vec<Seen>,
}

#[derive(Default, Clone)]
struct Seen {
    census: plant::Census,
    /// iron and steel built in, kg a head (history's own count: rows that take materials), and the carry's iron
    /// and steel demanded as materials, kg a head (the durable table's new stock, which no row takes)
    iron_steel: f64,
    carried_direct: f64,
    /// new plant the carry adds to the next decade, iron and steel in it, tonnes a decade: from bills, from the
    /// durable table
    new_iron_bills_t: f64,
    new_iron_durable_t: f64,
    swings: usize,
    swing_rows: Vec<String>,
    held_now: usize,
    least_rows: usize,
    ways_in_used: usize,
    plain_share: f64,
}

fn is_iron_or_steel(k: &str) -> bool {
    k.starts_with("steel_") || k.starts_with("wire_steel") || matches!(k, "stainless" | "tool_steel" | "hss" | "cast_iron" | "wrought_iron" | "iron" | "wire_iron" | "wire_wrought_iron")
}

fn iron_steel_of(pr: &Principles, g: usize) -> bool {
    pr.mat_of_good.get(&g).map(|&i| is_iron_or_steel(&pr.mats[i].key)).unwrap_or(false)
}

/// The run: `history::run_with`'s loop, written out (with plant off, `history::run`'s).
fn run(e: &Setup, source: Option<&'static str>, years: &[i32], r: f64) -> Run {
    let t = std::time::Instant::now();
    let era = EraSettings { plant: source.is_some(), r: if source.is_some() { r } else { 0.06 }, ..EraSettings::default() };
    let o = Opts { era: era.clone(), ..Opts::default() };
    let mut solves: Vec<Solve> = Vec::new();
    let mut seen: Vec<Seen> = Vec::new();
    let mut carry = Carry::default();
    for &y in years {
        let cap = history::capability_with(y, &e.top, &o.era);
        let mut oo = o.clone();
        if let Some(prev) = solves.last() {
            oo.start_rent = Some(prev.rent.clone());
        }
        if source.is_none() {
            let s = history::solve_year(&e.m, &e.top, y, &oo);
            seen.push(Seen { iron_steel: iron_steel_head(e, &s.x, y), plain_share: plain_share(&e.m, &e.m, None, &s.x), ..Seen::default() });
            solves.push(s);
            continue;
        }
        let before = match solves.last() {
            Some(prev) => Before::from_solve(prev),
            None => {
                let off = Opts { era: EraSettings { r: o.era.r, ..EraSettings::default() }, extra_demand: None, ..o.clone() };
                Before::from_solve(&history::solve_year(&e.m, &e.top, y, &off))
            }
        };
        let snap = carry.clone();
        let cx = EraCtx { year: y, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &o.era, before: &before, carry: &snap };
        let ym = era::menu_at(&e.m, &cx);
        let extra = carry.extra_demand(&cx, &ym);
        if let Some(x) = &extra {
            oo.extra_demand = Some(x.clone());
        }
        let s = history::solve_year(&ym, &e.top, y, &oo);
        let rb = snap.plant.bills_for(&cx, &ym);
        let mut sn = Seen { iron_steel: iron_steel_head(e, &s.x, y), ..Seen::default() };
        let mut probe = e.m.clone();
        sn.census = plant::year_pass_with(&cx, &mut probe, &rb, &snap.plant.least);
        sn.plain_share = plain_share(&e.m, &ym, Some(&rb), &s.x);
        sn.ways_in_used = rb.ways_in.iter().filter(|w| s.x[w.0] > 0.0).count();
        // rows held a decade that the decade itself could price: their bill or stock had no price the decade
        // before and has one now
        sn.held_now = rb.plan.iter().enumerate().filter(|(i, p)| {
            let (then, now) = match p {
                Plan::Billed(b) => (plant::product_value(b.life, before.p[b.prod]), plant::product_value(b.life, s.p.p[b.prod])),
                Plan::Durable(_, st) => (plant::stock_value(st, &before.p), plant::stock_value(st, &s.p.p)),
                _ => return false,
            };
            !then.is_finite() && now.is_finite() && cap.allows(&e.m.rows[*i].req)
        }).count();
        if let Some(x) = &extra {
            sn.carried_direct = x.iter().enumerate().filter(|(g, _)| iron_steel_of(&e.pr, *g)).map(|(_, v)| v).sum::<f64>() / history::people(y);
        }
        carry.after_year(&cx, &ym, &s);
        if let Some(b) = carry.plant.log.last() {
            for &(g, a, from_bill) in &b.demand {
                let t_decade = iron_in(&ym, &e.pr, &rb, g, a) * plant::YEARS_A_DECADE / 1000.0;
                if from_bill { sn.new_iron_bills_t += t_decade } else { sn.new_iron_durable_t += t_decade }
            }
            sn.swings = b.swings.len();
            sn.swing_rows = b.swings.iter().take(3).map(|s| format!("{} (output {:.3e}, factor {:.3e} to {:.3e}, target {:.3e})", ym.rows[s.0].name, s.1, s.2, s.4, s.3)).collect();
        }
        sn.least_rows = carry.plant.least.iter().filter(|f| **f > 1.0 + 1e-9).count();
        seen.push(sn);
        solves.push(s);
    }
    Run { source, r, secs: t.elapsed().as_secs_f64(), solves, seen }
}

/// Iron and steel in `a` of good `g`, kg: a material's own, or a plant product's maker's iron and steel.
fn iron_in(m: &Menu, pr: &Principles, rb: &RowBills, g: usize, a: f64) -> f64 {
    if iron_steel_of(pr, g) {
        return a;
    }
    for p in &rb.plan {
        if let Plan::Billed(b) = p {
            if b.prod == g {
                let row = &m.rows[b.maker];
                let q = row.out_of(g);
                return row.ins.iter().filter(|i| iron_steel_of(pr, i.0)).map(|i| i.1 / q * a).sum();
            }
        }
    }
    0.0
}

/// Iron and steel built in, kg a head: history's count (`materials_used`), as examples/history.rs sums it.
fn iron_steel_head(e: &Setup, x: &[f64], y: i32) -> f64 {
    let used = history::materials_used(&e.m, &e.pr, x);
    used.iter().filter(|(k, _)| is_iron_or_steel(k)).map(|x| x.1).sum::<f64>() / history::people(y)
}

/// Of the year's hours, the share resting on stated plant hours: the plant hours of rows with no bill, and the
/// stated part of the durable rows' (their interest left out).
fn plain_share(m: &Menu, ym: &Menu, rb: Option<&RowBills>, x: &[f64]) -> f64 {
    let (mut on, mut all) = (0.0, 0.0);
    for (r, row) in ym.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        all += x[r] * row.hours();
        let stated = match rb.map(|b| &b.plan[r]) {
            Some(Plan::Billed(_)) => 0.0,
            Some(Plan::Durable(..)) => m.rows[r].plant,
            _ => row.plant,
        };
        on += x[r] * stated;
    }
    if all > 0.0 { on / all } else { 0.0 }
}

fn census(e: &Setup, src: &Source) {
    let rb = RowBills::with(&e.m, &e.d, &e.pr, src);
    println!("\n== bills from {}: {} rows of {} have a bill whose product stands; {} rows have a bill the build did not write; {} durable rows given a bill were set aside",
        src.name, rb.billed(), e.m.rows.len(), rb.plan.iter().filter(|p| matches!(p, Plan::Unbuilt(_))).count(), rb.set_aside);
    let mut by: Vec<usize> = vec![0; plant::DURABLE.len()];
    for p in &rb.plan {
        if let Plan::Durable(i, _) = p {
            by[*i] += 1;
        }
    }
    println!("   the durable table holds {} rows:", by.iter().sum::<usize>());
    for (d, n) in plant::DURABLE.iter().zip(&by) {
        println!("     {:>5}  {}{}", n, d.name, if d.estimated.is_empty() { "" } else { " (estimated)" });
    }
    let failed: Vec<&String> = e.pr.failed.iter().filter(|f| f.starts_with("plant:")).collect();
    if !failed.is_empty() {
        println!("   refused at build: {failed:?}");
    }
}

fn steps(e: &Setup, src: &Source) {
    println!("\n== a step's rounds to its fixed point (no price moves by more than 1e-6 of itself), bills from {}", src.name);
    print!("{:>6}", "r");
    for c in principles::steps() {
        print!(" {:>6}", c.name);
    }
    println!();
    for r in [0.05, 0.06, 0.10, 0.12] {
        let mut pr = e.pr.clone();
        pr.settings.era.r = r;
        print!("{r:>6.2}");
        for c in principles::steps() {
            let a = plant::with_source(*src, || era::step_prices(&e.m, &e.d, &pr, &c));
            print!(" {:>5}{}", a.rounds, if a.settled { " " } else { "!" });
        }
        println!();
    }
}

fn report(off: &Setup, e: &Setup, runs: &[Run], src: &Source, years: &[i32], out: &Path) {
    let base = &runs[0];
    let mine: Vec<&Run> = runs.iter().filter(|x| x.source == Some(src.name)).collect();
    // history's rulers as data/rulers.toml reads them (matter-rulers): every read line set against iron and steel a head,
    // in kg a head (Great Britain 1852, the United States 1900 to 2000), each point shown at its nearest decade
    let ruler: Vec<(i32, f64)> = history::rulers().into_iter().filter(|x| x.measure == "iron_steel_kg" && x.compared_unit == "kg a head")
        .flat_map(|x| x.points()).filter_map(|(y, v)| isostate_matter::rulers::nearest(years, y).map(|j| (years[j], v))).collect();
    println!("\n== the run, bills from {}: iron and steel a head, kg (history's count of what rows build in), beside history's ruler", src.name);
    println!("   (+carried: the carry's new stock of the durable table, demanded as iron and steel, which no row takes, kg a head; new t: iron and");
    println!("   steel in the new plant the carry adds to the NEXT decade's demand, tonnes a decade, from bills and from the durable table)");
    print!("{:>5} {:>7} {:>8}", "year", "ruler", "off");
    for x in &mine {
        print!(" {:>9} {:>8} {:>9} {:>9} {:>6} {:>5} {:>5} {:>5} {:>6}", format!("on {:.2}", x.r), "+carried", "new t,bill", "new t,dur", "rounds", "held", "least", "swing", "way in");
    }
    println!(" {:>6}", "off rounds");
    let mut csv = String::new();
    let _ = writeln!(csv, "year,ruler,off,{}", mine.iter().map(|x| format!("on_{0},carried_{0},new_bill_t_{0},new_durable_t_{0},rounds_{0}", x.r)).collect::<Vec<_>>().join(","));
    for (j, &y) in years.iter().enumerate() {
        let rl = ruler.iter().find(|p| p.0 == y).map(|p| format!("{:.0}", p.1)).unwrap_or_default();
        print!("{:>5} {:>7} {:>8.2}", y, rl, base.seen[j].iron_steel);
        let mut line = format!("{y},{rl},{:.4}", base.seen[j].iron_steel);
        for x in &mine {
            let s = &x.seen[j];
            print!(" {:>9.2} {:>8.2} {:>9.0} {:>9.0} {:>6} {:>5} {:>5} {:>5} {:>6}", s.iron_steel, s.carried_direct, s.new_iron_bills_t, s.new_iron_durable_t, x.solves[j].rounds, s.held_now,
                s.least_rows, s.swings, s.ways_in_used);
            let _ = write!(line, ",{:.4},{:.4},{:.1},{:.1},{}", s.iron_steel, s.carried_direct, s.new_iron_bills_t, s.new_iron_durable_t, x.solves[j].rounds);
        }
        println!(" {:>6}", base.solves[j].rounds);
        let _ = writeln!(csv, "{line}");
    }
    std::fs::write(out.join(format!("plant-run-{}.csv", slug(src.name))), csv).ok();
    println!("   (held: rows the year allows whose bill or stock had no price the decade before and has one now; least: rows whose least size binds;");
    println!("   swing: least sizes turning back; way in: ways in used; rounds: the rents' rounds in the year, off in the last column)");
    let mean = |v: &[Solve]| v.iter().map(|s| s.rounds as f64).sum::<f64>() / v.len().max(1) as f64;
    let capped = |v: &[Solve]| v.iter().filter(|s| s.rounds >= Opts::default().max_rounds).count();
    println!("   the rents' rounds a decade, mean (decades at the cap of {}): off {:.1} ({}); {}", Opts::default().max_rounds, mean(&base.solves), capped(&base.solves),
        mine.iter().map(|x| format!("on at r = {:.2}: {:.1} ({})", x.r, mean(&x.solves), capped(&x.solves))).collect::<Vec<_>>().join("; "));
    println!("\n   the run's time, wall, this example's loop (with its readings): off {:.1} s; {}", base.secs,
        mine.iter().map(|x| format!("on at r = {:.2}: {:.1} s", x.r, x.secs)).collect::<Vec<_>>().join("; "));
    let c = &mine[0].seen[years.len() / 2].census;
    println!("   at {}, r = {:.2}: {} rows take their plant product, {} durable rows pay interest, {} held, {} with a bill unbuilt, {} keep stated plant hours",
        years[years.len() / 2], mine[0].r, c.billed, c.durable, c.held, c.unbuilt, c.plain);
    print!("   share of the run's hours resting on stated plant hours (off, then on at {:.2}):", mine[0].r);
    for (j, &y) in years.iter().enumerate() {
        if y % 50 == 0 {
            print!(" {y} {:.3}/{:.3}", base.seen[j].plain_share, mine[0].seen[j].plain_share);
        }
    }
    println!();
    for x in &mine {
        for (j, &y) in years.iter().enumerate() {
            if x.seen[j].swings > 0 {
                println!("   least-size swings at {y}, r = {:.2}: {} rows, e.g. {}", x.r, x.seen[j].swings, x.seen[j].swing_rows.join("; "));
            }
        }
    }

    // iron and steel a head: the picture
    let mut series: Vec<(String, Vec<(f64, f64)>)> = vec![("ruler".into(), ruler.iter().map(|p| (p.0 as f64, p.1)).collect()), ("plant off".into(), pts(years, &base.seen, |s| s.iron_steel))];
    for x in &mine {
        series.push((format!("on, r {:.2}", x.r), pts(years, &x.seen, |s| s.iron_steel)));
        series.push((format!("on, r {:.2}, +carried", x.r), pts(years, &x.seen, |s| s.iron_steel + s.carried_direct)));
    }
    history::lines(&out.join(format!("plant-iron-{}.png", slug(src.name))), &format!("Iron and steel a head, kg a year: plant off and on (bills: {})", src.name), "year", "kg a head",
        &series, false, true, "generic endowment; history's rulers read in data/rulers.toml (Britain 1852, the US 1900-2000); +carried: new stock demanded as metal");

    // the goods plant moves most, at 1850 and 1950
    for y in [1850, 1950] {
        let Some(j) = years.iter().position(|&z| z == y) else { continue };
        let mut moved: Vec<(String, Vec<f64>)> = Vec::new();
        for (k, &g) in &off.m.index {
            let Some(h) = e.m.good(k) else { continue };
            let p0 = base.solves[j].p.p[g];
            if !(p0.is_finite() && p0 > 0.0) || !made(&off.m, &base.solves[j].x, g) {
                continue;
            }
            let ratios: Vec<f64> = mine.iter().map(|x| x.solves[j].p.p[h] / p0).collect();
            moved.push((off.m.goods[g].name.clone(), ratios));
        }
        moved.sort_by(|a, b| b.1[0].partial_cmp(&a.1[0]).unwrap_or(std::cmp::Ordering::Equal));
        println!("\n== at {y}, bills from {}: the goods made whose price plant moves most (on / off), of {} goods made", src.name, moved.len());
        for (name, r) in moved.iter().take(15) {
            println!("   {}  {}", r.iter().map(|v| format!("{v:>7.3}")).collect::<Vec<_>>().join(" "), name);
        }
        let med = |i: usize| -> f64 {
            let mut v: Vec<f64> = moved.iter().map(|x| x.1[i]).filter(|v| v.is_finite()).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
        };
        println!("   the median good made: {}", mine.iter().enumerate().map(|(i, x)| format!("{:.4} at r = {:.2}", med(i), x.r)).collect::<Vec<_>>().join(", "));
        bars(&out.join(format!("plant-prices-{y}-{}.png", slug(src.name))), &format!("{y}: the goods whose price plant moves most, on / off (bills: {})", src.name),
            &moved.iter().take(14).cloned().collect::<Vec<_>>(), &mine.iter().map(|x| format!("r = {:.2}", x.r)).collect::<Vec<_>>());
    }
}

fn made(m: &Menu, x: &[f64], g: usize) -> bool {
    m.rows.iter().enumerate().any(|(r, row)| x[r] > 0.0 && row.out_of(g) > 0.0)
}

fn pts(years: &[i32], seen: &[Seen], f: impl Fn(&Seen) -> f64) -> Vec<(f64, f64)> {
    years.iter().zip(seen).map(|(&y, s)| (y as f64, f(s))).collect()
}

fn slug(s: &str) -> String {
    s.replace(", ", "-").replace([' ', '_'], "-")
}

/// Bars of price ratios (on / off), one group a good, one bar a rate.
fn bars(path: &Path, title: &str, rows: &[(String, Vec<f64>)], legend: &[String]) {
    let (w, h) = (1100usize, 70 + 36 * rows.len().max(1) + 50);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, title, 2, [0, 0, 0]);
    let (l, r) = (460i64, 90i64);
    let top = 60i64;
    let max = rows.iter().flat_map(|x| x.1.iter().copied()).filter(|v| v.is_finite()).fold(1.0f64, f64::max).max(1.0) * 1.05;
    // past twenty times, a logarithmic axis from one tenth
    let log = max > 20.0;
    if log {
        img.text(10, 34, "logarithmic axis: each bar from a tenth", 1, [90, 90, 90]);
    }
    let xs = |v: f64| {
        let f = if log { (v.max(0.1).log10() + 1.0) / (max.log10() + 1.0) } else { v / max };
        l + (f * (w as i64 - l - r) as f64) as i64
    };
    for (i, (name, v)) in rows.iter().enumerate() {
        let y0 = top + 36 * i as i64;
        let label: String = name.chars().take(74).collect();
        img.text(10, y0 as usize + 8, &label, 1, [0, 0, 0]);
        for (k, val) in v.iter().enumerate() {
            let yy = y0 + 4 + 14 * k as i64;
            if val.is_finite() {
                img.rect(l, yy, xs(*val), yy + 11, palette(k));
                let t = if *val < 1000.0 { format!("{val:.2}") } else { format!("{val:.2e}") };
                img.text(xs(*val) as usize + 4, yy as usize + 1, &t, 1, [60, 60, 60]);
            }
        }
    }
    // one: no change
    let x1 = xs(1.0);
    img.line(x1, top - 6, x1, top + 36 * rows.len() as i64, [0, 0, 0]);
    img.text(x1 as usize - 4, (top - 18) as usize, "1", 1, [0, 0, 0]);
    for (k, s) in legend.iter().enumerate() {
        let y = h as i64 - 34;
        img.rect(l + 160 * k as i64, y, l + 160 * k as i64 + 14, y + 12, palette(k));
        img.text((l + 160 * k as i64 + 20) as usize, y as usize, s, 1, [0, 0, 0]);
    }
    img.save(path).ok();
}
