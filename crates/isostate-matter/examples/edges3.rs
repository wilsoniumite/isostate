//! Stage 3: the edges of the matter menu, each measured with a number and drawn.
//!
//! cargo run --profile work -p isostate-matter --example edges3 -- WHAT [--out DIR] [--draws N]
//!
//! WHAT is one or more of:
//!   menu     (a) how the menu grows: rows by layer, by element and material added, by invention; how
//!            much of it is known, priced, at work and chosen, decade by decade
//!   walls    (b) prices and solvers near a self-use of one: the menu's self-shares, a pier's price
//!            against its height, the rents' tatonnement against the logit's width
//!   knife    (c) knife edges: the share of choices that flip when hours or prices move by 1 and 10 per
//!            cent, with the cheapest row alone and with the logit
//!   mc       (d) Monte Carlo: hours by class and deposits' sizes each drawn within 30 per cent, the run
//!            again; which turning points and which order of the ages survive
//!   joint    (e) joint production: by-products made beyond use, their value at the recursion's prices,
//!            the programme's prices of nought
//!   cascade  (f) cascades: what one missing element, process or piece of know-how takes down
//!   all      every one of them
//!
//! The region is the generic endowment over 40,000 km2 (the run's default).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::menu::Menu;
use isostate_matter::picture::{palette, Image};
use isostate_matter::principles;
use isostate_matter::solve::{self, Joint};
use isostate_matter::worlds::{self, Setup, WorldFile};

/// A small deterministic generator (the same draws every run).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, e: f64) -> f64 {
        1.0 + e * (2.0 * self.next() - 1.0)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-3").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let draws: usize = get("--draws").map(|v| v.parse().unwrap()).unwrap_or(40);
    let has = |k: &str| args.iter().any(|a| a == "all" || a == k);
    let t = std::time::Instant::now();
    let earth = worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None);
    println!("menu: {} goods, {} rows (built in {:.2} s)", earth.m.goods.len(), earth.m.rows.len(), t.elapsed().as_secs_f64());
    let mut summary: Vec<String> = Vec::new();
    if has("menu") {
        menu_growth(&earth, &out, &mut summary);
    }
    if has("walls") {
        walls(&earth, &out, &mut summary);
    }
    if has("knife") {
        knife(&earth, &out, &mut summary);
    }
    if has("joint") {
        joint(&earth, &out, &mut summary);
    }
    if has("cascade") {
        cascade(&earth, &out, &mut summary);
    }
    if has("mc") {
        monte_carlo(&earth, draws, &out, &mut summary);
    }
    println!("\n== the edges in one line each");
    for s in &summary {
        println!("  {s}");
    }
}

// ------------------------------------------------------------------------------------------ pictures

/// Horizontal bars, one a label.
fn bars(path: &Path, title: &str, rows: &[(String, f64)], unit: &str, logx: bool, note: &str) {
    let lw = 300usize;
    let bw = 560usize;
    let rh = 16usize;
    let mut img = Image::new(lw + bw + 120, 70 + rh * rows.len() + 40, [255, 255, 255]);
    img.text(10, 10, title, 2, [0, 0, 0]);
    let vmax = rows.iter().map(|r| r.1).fold(0.0f64, f64::max).max(1e-300);
    let vmin_pos = rows.iter().map(|r| r.1).filter(|v| *v > 0.0).fold(f64::INFINITY, f64::min);
    let scale = |v: f64| -> usize {
        if v <= 0.0 {
            return 0;
        }
        if logx {
            let lo = (vmin_pos.min(vmax) / 2.0).ln();
            (((v.ln() - lo) / (vmax.ln() - lo)).clamp(0.0, 1.0) * bw as f64) as usize
        } else {
            (v / vmax * bw as f64) as usize
        }
    };
    for (i, (l, v)) in rows.iter().enumerate() {
        let y = 50 + i * rh;
        img.text(10, y + 3, &l.chars().take(46).collect::<String>(), 1, [0, 0, 0]);
        let w = scale(*v);
        if w > 0 {
            img.rect(lw as i64, y as i64, (lw + w) as i64, (y + rh - 3) as i64, palette(i % 8 + 1));
        }
        img.text(lw + w + 6, y + 3, &format!("{} {unit}", fmt(*v)), 1, [0, 0, 0]);
    }
    img.text(10, 56 + rh * rows.len() + 10, note, 1, [80, 80, 80]);
    img.save(path).ok();
}

fn fmt(v: f64) -> String {
    if v == 0.0 {
        "0".into()
    } else if v.abs() >= 1e4 || v.abs() < 1e-2 {
        format!("{v:.2e}")
    } else if v.abs() >= 100.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.3}")
    }
}

// ------------------------------------------------------------------------------------------ (a) the menu

fn layer(e: &Setup, r: usize) -> &'static str {
    match e.pr.info.get(&r).map(|i| i.template) {
        Some("invention") => "inventions",
        Some("way") => "ways",
        Some("service") => "ways",
        Some(_) => "templates",
        None => "nature and chemistry",
    }
}

fn menu_growth(e: &Setup, out: &Path, summary: &mut Vec<String>) {
    println!("\n== (a) how the menu grows");
    let d = &e.d;
    let mut by_layer: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_class: BTreeMap<&str, usize> = BTreeMap::new();
    for (r, row) in e.m.rows.iter().enumerate() {
        *by_layer.entry(layer(e, r)).or_insert(0) += 1;
        *by_class.entry(row.class).or_insert(0) += 1;
    }
    let templates: BTreeSet<&str> = e.pr.info.values().map(|i| i.template).collect();
    println!("the tables: {} elements, {} compounds, {} deposit types, {} ores (type x grade x depth), {} materials, {} templates, {} inventions, {} ways",
        d.el.n(), d.cp.list.len(), d.deposits.len(), d.ores.len(), e.pr.mats.len(), templates.len(), e.top.inventions.len(), e.top.ways.len());
    println!("rows by layer: {:?}", by_layer);
    let mut cls: Vec<(&str, usize)> = by_class.into_iter().collect();
    cls.sort_by(|a, b| b.1.cmp(&a.1));
    println!("the twelve largest classes: {}", cls.iter().take(12).map(|(c, n)| format!("{c} {n}")).collect::<Vec<_>>().join(", "));
    // bottom up: what one element and one material add (mithril, scarce: one element, two compounds, two
    // minerals, one deposit type, one material); top down: what one invention adds
    let t = std::time::Instant::now();
    let mi = worlds::setup(&worlds::load(&worlds::dir().join("others").join("scarce-mithril.toml")), None);
    let secs = t.elapsed().as_secs_f64();
    let added_rows = mi.m.rows.len() as f64 - e.m.rows.len() as f64;
    let added_goods = mi.m.goods.len() as f64 - e.m.goods.len() as f64;
    let mut ml: BTreeMap<&str, i64> = BTreeMap::new();
    for r in 0..mi.m.rows.len() {
        *ml.entry(layer(&mi, r)).or_insert(0) += 1;
    }
    for (k, v) in &by_layer {
        *ml.entry(k).or_insert(0) -= *v as i64;
    }
    println!("bottom up: one element with its ore and its material (mithril) adds {added_goods} goods and {added_rows} rows ({:?}); the menu built in {secs:.2} s", ml);
    let inv_rows = by_layer.get("inventions").copied().unwrap_or(0) as f64 / e.top.inventions.len() as f64;
    let way_rows = by_layer.get("ways").copied().unwrap_or(0) as f64 / e.top.inventions.len() as f64;
    println!("top down: an invention adds {inv_rows:.2} rows of its own and {way_rows:.2} ways on average (each written by hand)");
    // rows a material of the templates brings: the templates' rows over the materials
    let tmpl = by_layer.get("templates").copied().unwrap_or(0) as f64;
    println!("templates: {:.1} rows a material ({} rows over {} materials); nature and chemistry: {:.1} rows an element",
        tmpl / e.pr.mats.len() as f64, tmpl, e.pr.mats.len(), by_layer.get("nature and chemistry").copied().unwrap_or(0) as f64 / d.el.n() as f64);
    // what of it is known, priced, at work, chosen, by decade
    let o = Opts::default();
    let t = std::time::Instant::now();
    let solves = history::run(&e.m, &e.top, &o);
    let run_s = t.elapsed().as_secs_f64();
    println!("{:>5} {:>7} {:>7} {:>7} {:>7} {:>8}", "year", "known", "priced", "at work", "chosen", "sweeps");
    let mut series: Vec<(String, Vec<(f64, f64)>)> = vec![("known".into(), vec![]), ("priced".into(), vec![]), ("at work".into(), vec![]), ("chosen".into(), vec![])];
    let mut csv = String::from("year,known,priced,at_work,chosen\n");
    for v in &solves {
        let known = v.allowed.iter().filter(|a| **a).count();
        let priced = e.m.rows.iter().enumerate().filter(|(r, row)| v.allowed[*r] && row.ins.iter().all(|i| v.p.p[i.0].is_finite())).count();
        let work = v.x.iter().filter(|x| **x > 0.0).count();
        let chosen: BTreeSet<usize> = v.p.best.iter().flatten().copied().filter(|&r| v.x[r] > 0.0).collect();
        println!("{:>5} {:>7} {:>7} {:>7} {:>7} {:>8}", v.year, known, priced, work, chosen.len(), v.p.sweeps);
        let _ = writeln!(csv, "{},{known},{priced},{work},{}", v.year, chosen.len());
        for (k, n) in [known, priced, work, chosen.len()].iter().enumerate() {
            series[k].1.push((v.year as f64, *n as f64));
        }
    }
    std::fs::write(out.join("edges-menu.csv"), csv).ok();
    let last = solves.last().unwrap();
    let work = last.x.iter().filter(|x| **x > 0.0).count();
    summary.push(format!("(a) menu: {} rows ({} nature and chemistry, {} templates, {} inventions, {} ways); one element and its material add {added_rows} rows bottom up, one invention {:.1} top down; in 2050 {} rows at work ({:.1}% of the menu); the run of 31 decades {:.1} s",
        e.m.rows.len(), by_layer.get("nature and chemistry").unwrap_or(&0), by_layer.get("templates").unwrap_or(&0), by_layer.get("inventions").unwrap_or(&0), by_layer.get("ways").unwrap_or(&0),
        inv_rows + way_rows, work, 100.0 * work as f64 / e.m.rows.len() as f64, run_s));
    history::lines(&out.join("edges-menu.png"), "(a) The menu by decade: rows known, priced, at work and chosen", "year", "rows", &series, false, true,
        &format!("{} rows written in all; the menu's layers: {:?}", e.m.rows.len(), by_layer));
}

// ------------------------------------------------------------------------------------------ (b) walls

fn walls(e: &Setup, out: &Path, summary: &mut Vec<String>) {
    println!("\n== (b) walls: prices and solvers near a self-use of one");
    let m = &e.m;
    // the menu's self-shares
    let mut a_all: Vec<(f64, usize)> = Vec::new();
    for (r, row) in m.rows.iter().enumerate() {
        let a = row.outs.iter().map(|&(g, q)| row.in_of(g) / q).fold(0.0f64, f64::max);
        if a > 0.0 {
            a_all.push((a, r));
        }
    }
    a_all.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
    // rows past the wall take more of a good than they give: written, and never able to make it
    let past = a_all.iter().filter(|x| x.0 >= 1.0).count();
    let past_heights: BTreeSet<String> = a_all.iter().filter(|x| x.0 >= 1.0).map(|x| m.rows[x.1].class.to_string()).collect();
    a_all.retain(|x| x.0 < 1.0);
    let count = |t: f64| a_all.iter().filter(|x| x.0 > t).count();
    println!("rows written past the wall (taking more of their product than they give, so never able to make it): {past} ({:.1}% of the menu), of the classes {:?}", 100.0 * past as f64 / m.rows.len() as f64, past_heights);
    println!("rows that take back some of what they make, short of the wall: {}; past a half {}, past 0.9 {}, past 0.99 {}, past 0.999 {}", a_all.len(), count(0.5), count(0.9), count(0.99), count(0.999));
    for (a, r) in a_all.iter().take(8) {
        println!("  {:.5}  {} (a gross iteration would take {:.0} passes to 1e-12; the closed form one)", a, m.rows[*r].name, (1e-12f64).ln() / a.ln());
    }
    // a pier's price against its height, by material: the column template's self-input
    let mut series: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    let mut wall_rows = Vec::new();
    for k in ["brickwork_lime", "ashlar", "brickwork_cement", "concrete", "wrought_iron", "cast_iron", "steel_025", "softwood"] {
        let Some(mi) = e.pr.mat_index.get(k).copied() else { continue };
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for (r, info) in &e.pr.info {
            if info.mat != Some(mi) || info.template != "column" {
                continue;
            }
            let Some(key) = m.index.iter().find(|x| *x.1 == info.product).map(|x| x.0) else { continue };
            let Some(h) = key.strip_prefix("prod:column:").and_then(|x| x.parse::<f64>().ok()) else { continue };
            let a = principles::self_share(&m.rows[*r]);
            if a < 1.0 {
                pts.push((h, 1.0 / (1.0 - a)));
            }
        }
        pts.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
        if let Some(l) = pts.last() {
            wall_rows.push(format!("{k}: tallest written {} m at x{:.2}", l.0, l.1));
        }
        if !pts.is_empty() {
            series.push((k.to_string(), pts));
        }
    }
    println!("a column's cost multiplier 1/(1-a) against its height: {}", wall_rows.join("; "));
    history::lines(&out.join("edges-walls.png"), "(b) A column's cost against its height: 1/(1-a), a its self-share", "height, m", "cost multiplier", &series, true, true,
        "The column carries its own weight: its self-share a rises with height and its cost goes as 1/(1-a), to the wall where a = 1.");
    // the rents' tatonnement against the logit's width
    println!("the rents' tatonnement against the logit's width (rounds to settle, at most 150; the share of ore mined past capacity; the extra hours the mixing costs):");
    let mut csv = String::from("theta,year,rounds,excess_ore,worst,extra_hours,secs\n");
    let mut series_r: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    let mut line = Vec::new();
    for theta in [0.0, 0.02, 0.05, 0.1, 0.25] {
        let o = Opts { theta, ..Opts::default() };
        let mut pts = Vec::new();
        let mut settled = 0;
        let mut worst_ex: f64 = 0.0;
        let mut extra = 0.0;
        let mut n = 0.0;
        for y in [1750, 1800, 1850, 1900, 1950, 2000, 2050] {
            let v = history::solve_year(&e.m, &e.top, y, &o);
            let (_, ex) = history::logit_cost(&e.m, &v);
            println!("  theta {theta:<5} {y}: {:>4} rounds, ore past capacity {:.4}, worst site x{:.3}, extra hours {:+.4}, {:.2} s", v.rounds, v.excess_ore, v.worst, ex, v.secs);
            let _ = writeln!(csv, "{theta},{y},{},{:.5},{:.4},{:.5},{:.3}", v.rounds, v.excess_ore, v.worst, ex, v.secs);
            pts.push((y as f64, v.excess_ore.max(1e-5)));
            if v.rounds < 150 {
                settled += 1;
            }
            worst_ex = worst_ex.max(v.excess_ore);
            extra += ex;
            n += 1.0;
        }
        line.push(format!("theta {theta}: {settled} of 7 decades settle, worst ore past capacity {:.1}%, extra hours {:+.2}%", 100.0 * worst_ex, 100.0 * extra / n));
        series_r.push((format!("theta {theta}"), pts));
    }
    std::fs::write(out.join("edges-theta.csv"), csv).ok();
    history::lines(&out.join("edges-theta.png"), "(b, c) Ore mined past capacity when the tatonnement stops, by the logit's width", "year", "share of ore past capacity", &series_r, false, true,
        "theta 0 is the cheapest row alone: all-or-nothing choice, rents that swing. The game's own logit is 0.25.");
    summary.push(format!("(b) walls: {past} rows written past the wall and dead; {} rows take back some of what they make, {} past 0.9 (the worst {:.4}: {}); a column's price runs to the wall as 1/(1-a); {}",
        a_all.len(), count(0.9), a_all.first().map(|x| x.0).unwrap_or(0.0), a_all.first().map(|x| m.rows[x.1].name.clone()).unwrap_or_default(), line.join("; ")));
}

// ------------------------------------------------------------------------------------------ (c) knife edges

/// The share of each good's making that moves between two sets of shares (half the sum of the
/// absolute changes), averaged over the goods in `goods`.
fn moved(a: &[Vec<(usize, f64, f64)>], b: &[Vec<(usize, f64, f64)>], goods: &[usize]) -> f64 {
    let mut tot = 0.0;
    for &g in goods {
        let mut m: BTreeMap<usize, f64> = BTreeMap::new();
        for e in &a[g] {
            *m.entry(e.0).or_insert(0.0) += e.1;
        }
        for e in &b[g] {
            *m.entry(e.0).or_insert(0.0) -= e.1;
        }
        tot += 0.5 * m.values().map(|v| v.abs()).sum::<f64>();
    }
    tot / goods.len().max(1) as f64
}

fn knife(e: &Setup, out: &Path, summary: &mut Vec<String>) {
    println!("\n== (c) knife edges: hours of every row each drawn within 1 and 10 per cent, prices again at the year's rents (20 draws)");
    let mut rng = Rng(0x9e3779b97f4a7c15);
    let mut csv = String::from("year,eps,theta,moved,flipped_by_price\n");
    let mut series: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    let mut res: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    for y in [1800, 1900, 2000] {
        let base = history::solve_year(&e.m, &e.top, y, &Opts::default());
        // the goods at work: made by some row at work
        let goods: Vec<usize> = (0..e.m.goods.len()).filter(|&g| base.p.best[g].is_some_and(|r| base.x[r] > 0.0)).collect();
        for eps in [0.01, 0.1] {
            for theta in [0.0, 0.1, 0.25] {
                let sh0 = history::shares(&e.m, &base.allowed, &base.p, &base.rent, theta);
                let mut mv = 0.0;
                let mut flip_price = 0.0;
                let draws = 20;
                for _ in 0..draws {
                    let f: Vec<f64> = (0..e.m.rows.len()).map(|_| rng.within(eps)).collect();
                    let m2 = history::scaled(&e.m, &f);
                    let p2 = solve::recursion(&m2, &base.allowed, Joint::Whole, &base.rent, 50_000);
                    let sh2 = history::shares(&m2, &base.allowed, &p2, &base.rent, theta);
                    mv += moved(&sh0, &sh2, &goods);
                    // prices alone moved: every good's price drawn within eps, each row's unit cost again
                    if theta == 0.0 {
                        let mut p3 = base.p.clone();
                        for x in p3.p.iter_mut() {
                            *x *= rng.within(eps);
                        }
                        let sh3 = history::shares(&e.m, &base.allowed, &p3, &base.rent, 1e-9);
                        flip_price += moved(&sh0, &sh3, &goods);
                    }
                }
                mv /= draws as f64;
                flip_price /= draws as f64;
                println!("  {y}: hours within {:>4.0}%, theta {theta:<4}: {:.4} of each good's making moves{}", eps * 100.0, mv,
                    if theta == 0.0 { format!(" (prices alone within {:.0}%: {:.4})", eps * 100.0, flip_price) } else { String::new() });
                let _ = writeln!(csv, "{y},{eps},{theta},{mv:.5},{flip_price:.5}");
                res.entry((format!("{eps}"), format!("{theta}"))).or_default().push(mv);
            }
        }
        println!("  ({} goods at work in {y})", goods.len());
    }
    std::fs::write(out.join("edges-knife.csv"), csv).ok();
    for theta in ["0", "0.1", "0.25"] {
        let pts: Vec<(f64, f64)> = ["0.01", "0.1"].iter().map(|eps| {
            let v = &res[&(eps.to_string(), theta.to_string())];
            (eps.parse::<f64>().unwrap() * 100.0, (v.iter().sum::<f64>() / v.len() as f64).max(1e-5))
        }).collect();
        series.push((format!("theta {theta}"), pts));
    }
    history::lines(&out.join("edges-knife.png"), "(c) Knife edges: the share of each good's making that moves when hours move", "hours drawn within, per cent", "share moved", &series, true, true,
        "Averaged over 1800, 1900 and 2000 and 20 draws each. theta 0: the cheapest row alone.");
    let avg = |eps: &str, th: &str| { let v = &res[&(eps.to_string(), th.to_string())]; v.iter().sum::<f64>() / v.len() as f64 };
    summary.push(format!("(c) knife edges: hours within 1%: {:.1}% of choices flip with the cheapest row alone, {:.1}% of making moves at theta 0.1, {:.1}% at 0.25; within 10%: {:.1}%, {:.1}%, {:.1}%",
        100.0 * avg("0.01", "0"), 100.0 * avg("0.01", "0.1"), 100.0 * avg("0.01", "0.25"), 100.0 * avg("0.1", "0"), 100.0 * avg("0.1", "0.1"), 100.0 * avg("0.1", "0.25")));
}

// ------------------------------------------------------------------------------------------ (e) joint

fn joint(e: &Setup, out: &Path, summary: &mut Vec<String>) {
    println!("\n== (e) joint production: what is made beyond use, and the programme's prices of nought");
    let m = &e.m;
    let mut rows_out: Vec<(String, f64)> = Vec::new();
    let mut line = Vec::new();
    for y in [1850, 1900, 1950, 2000] {
        let v = history::solve_year(m, &e.top, y, &Opts::default());
        let n = history::people(y);
        let mut made = vec![0.0; m.goods.len()];
        let mut taken = v.demand.clone();
        let mut hours = 0.0;
        for (r, row) in m.rows.iter().enumerate() {
            if v.x[r] <= 0.0 {
                continue;
            }
            hours += v.x[r] * row.hours();
            for &(g, q) in &row.outs {
                made[g] += v.x[r] * q;
            }
            for &(g, q) in &row.ins {
                taken[g] += v.x[r] * q;
            }
        }
        let mut surplus: Vec<(usize, f64, f64)> = (0..m.goods.len()).filter(|&g| made[g] > 0.0 && made[g] - taken[g] > 0.01 * made[g])
            .map(|g| (g, made[g] - taken[g], (made[g] - taken[g]) * if v.p.p[g].is_finite() { v.p.p[g] } else { 0.0 })).collect();
        surplus.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());
        let value: f64 = surplus.iter().map(|s| s.2).sum();
        let mass: f64 = surplus.iter().filter(|s| m.goods[s.0].atoms.iter().any(|a| *a > 0.0)).map(|s| s.1).sum();
        println!("  {y}: {} goods made beyond use (by more than 1 per cent); their value at the recursion's prices {:.2} h a head, {:.2}% of the hours worked; {:.1} kg a head of them",
            surplus.len(), value / n, 100.0 * value / hours, mass / n);
        println!("     the largest by value: {}", surplus.iter().take(6).map(|s| format!("{} {:.2} kg ({:.3} h)", m.goods[s.0].name, s.1 / n, s.2 / n)).collect::<Vec<_>>().join("; "));
        if y == 2000 {
            for s in surplus.iter().take(12) {
                rows_out.push((m.goods[s.0].name.clone(), s.2 / n));
            }
        }
        // the programme: goods with a price of nought among those it makes
        let (sol, _, nrows, _) = history::check_lp(m, &e.top, y);
        let zero = sol.prices.iter().filter(|p| **p <= 1e-12).count();
        println!("     the programme ({} rows kept, {:?}): {} of its {} goods priced at nought or below", nrows, sol.status, zero, sol.prices.len());
        line.push(format!("{y}: {} surplus goods worth {:.1}% of hours, LP prices {} of {} goods at nought", surplus.len(), 100.0 * value / hours, zero, sol.prices.len()));
    }
    bars(&out.join("edges-joint.png"), "(e) By-products made beyond use in 2000, their value at the recursion's prices", &rows_out, "h a head", true,
        "The recursion prices a by-product by its own cheapest maker; made beyond use, its true price is nought (the programme's).");
    summary.push(format!("(e) joint production: {}", line.join("; ")));
}

// ------------------------------------------------------------------------------------------ (f) cascades

fn lost(_m: &Menu, base: &solve::Prices, p: &solve::Prices, goods: &[usize]) -> usize {
    goods.iter().filter(|&&g| base.p[g].is_finite() && !p.p[g].is_finite()).count()
}

fn cascade(e: &Setup, out: &Path, summary: &mut Vec<String>) {
    println!("\n== (f) cascades: what one missing element, process or piece of know-how takes down (2000's know-how, no rents)");
    let y = 2000;
    let zero = vec![0.0; e.m.sites.len()];
    let cap = history::capability(y, &e.top);
    let allowed = e.m.allowed(&cap);
    let base = solve::recursion(&e.m, &allowed, Joint::Whole, &zero, 50_000);
    let all: Vec<usize> = (0..e.m.goods.len()).collect();
    let priced = all.iter().filter(|&&g| base.p[g].is_finite()).count();
    let base_needs: f64 = history::need_hours(&e.m, &e.top, &base, y).iter().map(|x| x.1).sum();
    println!("goods with a price: {priced} of {}; the basket's hours a head {:.1}", e.m.goods.len(), base_needs);
    // elements: every deposit type worked for the element taken away, the menu written again
    let elements: BTreeSet<String> = e.d.deposits.iter().map(|t| t.element.clone()).collect();
    let mut keys: Vec<Option<String>> = vec![None; e.m.goods.len()];
    for (k, &g) in &e.m.index {
        keys[g] = Some(k.clone());
    }
    let mut el_rows: Vec<(String, f64)> = Vec::new();
    let mut csv = String::from("kind,name,goods_lost,needs_unmet,basket_hours_change\n");
    for sym in &elements {
        let wf = WorldFile { name: format!("no {sym}"), remove_element: vec![sym.clone()], ..Default::default() };
        let s = worlds::setup(&wf, None);
        let cap = history::capability(y, &s.top);
        let al = s.m.allowed(&cap);
        let p = solve::recursion(&s.m, &al, Joint::Whole, &vec![0.0; s.m.sites.len()], 50_000);
        // compare by key: the menus differ
        let mut lost_n = 0;
        for g in 0..e.m.goods.len() {
            if !base.p[g].is_finite() {
                continue;
            }
            match keys[g].as_ref().and_then(|k| s.m.good(k)) {
                Some(g2) if p.p[g2].is_finite() => {}
                _ => lost_n += 1,
            }
        }
        let needs = history::need_hours(&s.m, &s.top, &p, y);
        let unmet = needs.iter().filter(|x| !x.1.is_finite()).count();
        let tot: f64 = needs.iter().map(|x| x.1).filter(|x| x.is_finite()).sum();
        println!("  no {sym:<3} ({} ores gone): {lost_n:>5} goods lose their price, {unmet} needs unmet, the basket's hours {:+.1}%", s.ores_removed, 100.0 * (tot / base_needs - 1.0));
        let _ = writeln!(csv, "element,{sym},{lost_n},{unmet},{:.5}", tot / base_needs - 1.0);
        el_rows.push((format!("no {sym} ({unmet} needs unmet, hours {:+.0}%)", 100.0 * (tot / base_needs - 1.0)), lost_n as f64));
    }
    el_rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    // processes: every row of a class barred
    let mut classes: BTreeMap<&str, usize> = BTreeMap::new();
    for row in &e.m.rows {
        *classes.entry(row.class).or_insert(0) += 1;
    }
    let mut cl_rows: Vec<(String, f64)> = Vec::new();
    for (c, _) in &classes {
        let al: Vec<bool> = e.m.rows.iter().zip(&allowed).map(|(r, a)| *a && r.class != *c).collect();
        let p = solve::recursion(&e.m, &al, Joint::Whole, &zero, 50_000);
        let n = lost(&e.m, &base, &p, &all);
        let needs = history::need_hours(&e.m, &e.top, &p, y);
        let unmet = needs.iter().filter(|x| !x.1.is_finite()).count();
        let _ = writeln!(csv, "process,{c},{n},{unmet},");
        if n > 0 {
            cl_rows.push((format!("{c} ({unmet} needs unmet)"), n as f64));
        }
    }
    cl_rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    println!("processes whose loss takes most down: {}", cl_rows.iter().take(15).map(|r| format!("{} {}", r.0, r.1)).collect::<Vec<_>>().join("; "));
    // know-how: each key known by 2000 taken away
    let mut key_rows: Vec<(String, f64)> = Vec::new();
    for k in cap.keys.iter() {
        let mut c2 = cap.clone();
        c2.keys.remove(k);
        let al = e.m.allowed(&c2);
        let p = solve::recursion(&e.m, &al, Joint::Whole, &zero, 50_000);
        let n = lost(&e.m, &base, &p, &all);
        let needs = history::need_hours(&e.m, &e.top, &p, y);
        let unmet = needs.iter().filter(|x| !x.1.is_finite()).count();
        let _ = writeln!(csv, "key,{k},{n},{unmet},");
        if n > 0 {
            key_rows.push((format!("{k} ({unmet} needs unmet)"), n as f64));
        }
    }
    key_rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    println!("know-how whose loss takes most down: {}", key_rows.iter().take(15).map(|r| format!("{} {}", r.0, r.1)).collect::<Vec<_>>().join("; "));
    std::fs::write(out.join("edges-cascade.csv"), csv).ok();
    let top: Vec<(String, f64)> = el_rows.iter().take(30).cloned().collect();
    bars(&out.join("edges-cascade.png"), "(f) Cascades: goods that lose their price when one element's deposits are gone (2000)", &top, "goods", false,
        &format!("Of {priced} goods with a price at 2000's know-how. The menu written again without the element's deposits."));
    let mut both: Vec<(String, f64)> = cl_rows.iter().take(15).map(|r| (format!("process {}", r.0), r.1)).collect();
    both.extend(key_rows.iter().take(15).map(|r| (format!("know-how {}", r.0), r.1)));
    bars(&out.join("edges-cascade-process.png"), "(f) Cascades: goods lost with one process or one piece of know-how barred (2000)", &both, "goods", false,
        "Every row of the class, or every row needing the key, barred; prices again at no rent.");
    let crit = el_rows.iter().filter(|r| r.1 > 0.0).count();
    summary.push(format!("(f) cascades: of {} elements with deposits, {} take goods down when missing; the worst: {}; processes: {}; know-how: {}",
        elements.len(), crit, el_rows.iter().take(4).map(|r| format!("{} {} goods", r.0, r.1)).collect::<Vec<_>>().join(", "),
        cl_rows.iter().take(3).map(|r| format!("{} {} goods", r.0, r.1)).collect::<Vec<_>>().join(", "),
        key_rows.iter().take(3).map(|r| format!("{} {} goods", r.0, r.1)).collect::<Vec<_>>().join(", ")));
}

// ------------------------------------------------------------------------------------------ (d) Monte Carlo

/// The turning points of a run: the first decade of each, None if never.
fn turning(m: &Menu, e: &Setup, solves: &[Solve]) -> BTreeMap<&'static str, Option<i32>> {
    let mut t: BTreeMap<&'static str, Option<i32>> = BTreeMap::new();
    let way = |v: &Solve, key: &str| history::chosen(m, &v.p, key);
    let first = |f: &dyn Fn(&Solve) -> bool| solves.iter().find(|v| f(v)).map(|v| v.year);
    t.insert("railway journeys", first(&|v| way(v, "prod:svc:journey").contains("railway") || way(v, "prod:svc:journey").contains("locomotive")));
    t.insert("electricity", first(&|v| m.good("electricity").is_some_and(|g| v.p.best[g].is_some_and(|r| v.x[r] > 0.0))));
    t.insert("coal under half of energy", first(&|v| {
        let en = history::energy_by_source(m, &v.p, &v.x);
        let tot: f64 = en.values().sum();
        v.year > 1800 && tot > 0.0 && en.get("coal").copied().unwrap_or(0.0) / tot < 0.5
    }));
    t.insert("nuclear electricity", first(&|v| way(v, "electricity").contains("nuclear")));
    t.insert("the motor car", first(&|v| way(v, "prod:svc:travel").contains("motor car")));
    t.insert("steel columns", first(&|v| {
        m.good("prod:column:10").and_then(|g| principles::material_of(m, &e.pr, &v.p, g)).is_some_and(|i| e.pr.mats[i].key.starts_with("steel"))
    }));
    let fam_first = |name: &str| first(&|v| {
        let used = history::materials_used(m, &e.pr, &v.x);
        let fam = history::families_used(&e.pr, &used);
        let tot: f64 = fam.iter().map(|f| f.1).sum();
        tot > 0.0 && fam.iter().find(|f| f.0 == name).is_some_and(|f| f.1 / tot > 0.05)
    });
    for f in history::FAMILIES.iter() {
        t.insert(f.0, fam_first(f.0));
    }
    t
}

fn monte_carlo(e: &Setup, draws: usize, out: &Path, summary: &mut Vec<String>) {
    println!("\n== (d) Monte Carlo: hours by class and each deposit type's size drawn within 30 per cent, {draws} runs of 31 decades");
    let t0 = std::time::Instant::now();
    let base = history::run(&e.m, &e.top, &Opts::default());
    let tb = turning(&e.m, e, &base);
    let order = |t: &BTreeMap<&'static str, Option<i32>>| -> Vec<&'static str> {
        let mut v: Vec<(i32, &'static str)> = history::FAMILIES.iter().filter_map(|f| t[f.0].map(|y| (y, f.0))).collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    };
    let ob = order(&tb);
    println!("the base run: {:?}; the order of the ages: {}", tb, ob.join(" < "));
    let classes: BTreeSet<&str> = e.m.rows.iter().map(|r| r.class).collect();
    let mut rng = Rng(0x2545f4914f6cdd1d);
    let mut all: Vec<BTreeMap<&'static str, Option<i32>>> = Vec::new();
    let mut same_order = 0;
    let mut csv = String::from("draw,");
    csv.push_str(&tb.keys().cloned().collect::<Vec<_>>().join(","));
    csv.push('\n');
    let mut unsettled = 0;
    for k in 0..draws {
        let cf: BTreeMap<&str, f64> = classes.iter().map(|c| (*c, rng.within(0.3))).collect();
        let f: Vec<f64> = e.m.rows.iter().map(|r| cf[r.class]).collect();
        let mut m2 = history::scaled(&e.m, &f);
        // each deposit type's size: its sites' capacities
        let df: BTreeMap<String, f64> = e.d.deposits.iter().map(|t| (t.name.clone(), rng.within(0.3))).collect();
        for s in m2.sites.iter_mut() {
            if let Some(c) = s.cap.as_mut() {
                if let Some((_, f)) = df.iter().find(|(n, _)| s.name.starts_with(n.as_str())) {
                    *c *= f;
                }
            }
        }
        let solves = history::run(&m2, &e.top, &Opts::default());
        unsettled += solves.iter().filter(|v| v.rounds >= 150).count();
        let t = turning(&m2, e, &solves);
        let o = order(&t);
        if o == ob {
            same_order += 1;
        }
        let _ = writeln!(csv, "{k},{}", t.values().map(|v| v.map(|y| y.to_string()).unwrap_or("never".into())).collect::<Vec<_>>().join(","));
        println!("  draw {k:>2}: {}", t.iter().filter(|(n, v)| tb[*n] != **v).map(|(n, v)| format!("{n} {}", v.map(|y| y.to_string()).unwrap_or("never".into()))).collect::<Vec<_>>().join(", "));
        all.push(t);
    }
    std::fs::write(out.join("edges-mc.csv"), csv).ok();
    println!("{draws} draws in {:.0} s; decades left unsettled: {unsettled} of {}", t0.elapsed().as_secs_f64(), draws * 31);
    println!("the order of the ages (families past 5 per cent) as in the base run: {same_order} of {draws}");
    // each turning point: the share of draws at the base's decade, within a decade, the range
    let mut pic: Vec<(String, Vec<Option<i32>>, Option<i32>)> = Vec::new();
    let mut surv = Vec::new();
    for (n, b) in &tb {
        let ys: Vec<Option<i32>> = all.iter().map(|t| t[n]).collect();
        let same = ys.iter().filter(|y| *y == b).count();
        let near = ys.iter().filter(|y| match (y, b) { (Some(a), Some(c)) => (a - c).abs() <= 10, (None, None) => true, _ => false }).count();
        let lo = ys.iter().flatten().min();
        let hi = ys.iter().flatten().max();
        let never = ys.iter().filter(|y| y.is_none()).count();
        println!("  {n:<28} base {:<6} same decade {same:>2}/{draws}, within a decade {near:>2}/{draws}, range {:?} to {:?}, never {never}", b.map(|y| y.to_string()).unwrap_or("never".into()), lo, hi);
        surv.push(format!("{n} {near}/{draws}"));
        pic.push((n.to_string(), ys, *b));
    }
    // a strip picture: each turning point's decades over the draws
    let x0 = 260usize;
    let w = 31 * 22;
    let mut img = Image::new(x0 + w + 40, 80 + 22 * pic.len() + 40, [255, 255, 255]);
    img.text(10, 10, "(d) Monte Carlo: each turning point's decade over the draws (hours by class, deposits, within 30%)", 2, [0, 0, 0]);
    for (j, y) in history::decades().iter().enumerate() {
        if y % 50 == 0 {
            img.text(x0 + j * 22, 44, &y.to_string(), 1, [0, 0, 0]);
            img.line((x0 + j * 22) as i64, 56, (x0 + j * 22) as i64, (60 + 22 * pic.len()) as i64, [220, 220, 220]);
        }
    }
    for (i, (n, ys, b)) in pic.iter().enumerate() {
        let yy = 60 + i * 22;
        img.text(10, yy + 6, n, 1, [0, 0, 0]);
        let mut counts: BTreeMap<i32, usize> = BTreeMap::new();
        for y in ys.iter().flatten() {
            *counts.entry(*y).or_insert(0) += 1;
        }
        for (y, c) in counts {
            let j = ((y - 1750) / 10) as usize;
            let shade = 255 - (200 * c / draws.max(1)).min(220) as u8;
            img.rect((x0 + j * 22) as i64, yy as i64, (x0 + j * 22 + 20) as i64, (yy + 18) as i64, [shade, shade, 255]);
        }
        if let Some(y) = b {
            let j = ((y - 1750) / 10) as usize;
            img.frame((x0 + j * 22) as i64, yy as i64, (x0 + j * 22 + 20) as i64, (yy + 18) as i64, [200, 0, 0]);
        }
    }
    img.text(10, 70 + 22 * pic.len(), "Blue: how many draws turn in that decade; red frame: the base run's decade.", 1, [80, 80, 80]);
    img.save(&out.join("edges-mc.png")).ok();
    summary.push(format!("(d) Monte Carlo, {draws} draws: the order of the ages survives in {same_order}; turning points within a decade of the base: {}", surv.join(", ")));
}
