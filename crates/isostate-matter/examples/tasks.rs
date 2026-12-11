//! The hand hours by class (docs/designs/matter-tasks.md): hours a head by class by decade, at the run's
//! quantities with every switch off and in the run with `p.era.hand` on; each kind's split beside the game's
//! shares for its nearest kind (`data/tasks.toml`, read now: the ruler); the share of hours resting on
//! estimates and fallbacks; coal's hand hours a tonne in 1750, by class; and the two runs' times.
//!
//! cargo run --profile work -p isostate-matter --example tasks -- [--out DIR]
//!
//! The region is the generic endowment (Earth, 40,000 km2). Haul comes from `hauling::haul_hours`, which is a
//! stub until matter-haul lands: on a branch without it every haul figure here is nought, and so is the haul
//! that a schedule row's hand hours should hold.

use std::collections::BTreeMap;
use std::path::PathBuf;

use isostate_matter::era::{Before, Carry, EraCtx, EraSettings};
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::kinds::{self, Flag};
use isostate_matter::menu::Menu;
use isostate_matter::principles::Settings;
use isostate_matter::tasks::{self, RowSplit, CLASSES};
use isostate_matter::{tending, worlds};

const COLOURS: [[u8; 3]; 5] = [[150, 110, 60], [60, 110, 170], [120, 170, 90], [200, 120, 40], [170, 70, 140]];

/// Each decade's split, given the run's solves (the decade before of each is the one before it; the first
/// decade's is itself).
fn splits(e: &worlds::Setup, solves: &[Solve], s: &EraSettings) -> Vec<Vec<RowSplit>> {
    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    let carry = Carry::default();
    solves.iter().enumerate().map(|(i, v)| {
        let before = Before::from_solve(&solves[i.saturating_sub(1)]);
        let cx = EraCtx { year: v.year, at_step: false, cap: &v.cap, d: &e.d, pr: &e.pr, s, before: &before, carry: &carry };
        tasks::split_with(&cx, &e.m, &of)
    }).collect()
}

/// Hours a year by class (and those resting on estimates), the activities times each row's classes.
fn by_class(x: &[f64], sp: &[RowSplit]) -> ([f64; 5], [f64; 5]) {
    let (mut h, mut est) = ([0.0; 5], [0.0; 5]);
    for (r, s) in sp.iter().enumerate() {
        if x[r] > 0.0 {
            for i in 0..5 {
                h[i] += x[r] * s.split[i];
                est[i] += x[r] * s.est[i];
            }
        }
    }
    (h, est)
}

/// Hours by class embodied in a kilogram of each good, by the rows the prices chose (a fixed point over the
/// goods, as the cost recursion's, rents left out: they are no one's hours).
fn embodied(m: &Menu, v: &Solve, sp: &[RowSplit]) -> Vec<[f64; 5]> {
    let mut l = vec![[0.0f64; 5]; m.goods.len()];
    for _ in 0..400 {
        let mut next = vec![[0.0f64; 5]; m.goods.len()];
        for g in 0..m.goods.len() {
            let Some(b) = v.p.best[g] else { continue };
            let row = &m.rows[b];
            let q = row.out_of(g) - row.in_of(g);
            if q <= 0.0 {
                continue;
            }
            let mut c = sp[b].split;
            for &(i, a) in &row.ins {
                if i != g {
                    for k in 0..5 {
                        c[k] += a * l[i][k];
                    }
                }
            }
            next[g] = c.map(|x| x / q);
        }
        l = next;
    }
    l
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-tasks").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let mut hand = Settings::default();
    hand.set("era.hand", 1.0).unwrap();
    let e = worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, &hand);
    println!("region: the generic endowment ({:.0} km2); menu {} rows. Haul is matter-haul's (hauling::haul_hours): nought on a branch without it",
        e.land_km2, e.m.rows.len());
    let bad = tending::check();
    println!("the hand rates: {}", if bad.is_empty() { "well formed".to_string() } else { format!("{bad:?}") });

    // the two runs, timed the same way (wall clock, one after the other, on a shared machine)
    let t = std::time::Instant::now();
    let off = history::run_with(&e.m, &e.top, &e.d, &e.pr, &Opts::default());
    let t_off = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    let on = history::run_with(&e.m, &e.top, &e.d, &e.pr, &Opts { era: hand.era.clone(), ..Opts::default() });
    let t_on = t.elapsed().as_secs_f64();
    println!("\nthe history run, {} decades: every switch off {t_off:.1} s; p.era.hand on {t_on:.1} s (wall clock)", off.len());
    for (label, run) in [("every switch off", &off), ("p.era.hand on", &on)] {
        let unset: Vec<i32> = run.iter().filter(|v| !v.settled || v.rounds >= 150).map(|v| v.year).collect();
        let worst = run.iter().map(|v| v.excess_ore).fold(0.0, f64::max);
        println!("{label}: decades not settled {unset:?}; unmet goods {}; most ore past capacity {:.4}", run.iter().map(|v| v.unmet.len()).sum::<usize>(), worst);
    }

    let sp_off = splits(&e, &off, &hand.era);
    let sp_on = splits(&e, &on, &hand.era);
    let years: Vec<i32> = off.iter().map(|v| v.year).collect();

    // hours a head by class by decade
    println!("\nhours a head a year by class (haul at nought until matter-haul lands)");
    println!("{:>5} {:>9} | {:>8} {:>8} {:>8} {:>8} {:>8} {:>9} | {:>8} {:>8} {:>8} {:>8} {:>8} {:>9} {:>6}", "year", "written", "haul", "tend", "clerk", "judge",
        "presence", "all", "haul", "tend", "clerk", "judge", "presence", "all", "est%");
    println!("{:>5} {:>9} | {:^56} | {:^66}", "", "(off)", "the off run's quantities x each row's classes", "the run with p.era.hand on");
    let mut head_off: Vec<[f64; 5]> = Vec::new();
    let mut head_on: Vec<[f64; 5]> = Vec::new();
    let mut est_share = Vec::new();
    for (j, y) in years.iter().enumerate() {
        let n = history::people(*y);
        let written: f64 = e.m.rows.iter().zip(&off[j].x).map(|(r, x)| x * r.labour).sum::<f64>() / n;
        let (h0, _) = by_class(&off[j].x, &sp_off[j]);
        let (h1, est1) = by_class(&on[j].x, &sp_on[j]);
        let h0 = h0.map(|x| x / n);
        let h1n = h1.map(|x| x / n);
        let all1: f64 = h1.iter().sum();
        let es = est1.iter().sum::<f64>() / all1.max(1e-300);
        est_share.push(es);
        println!("{y:>5} {written:>9.1} | {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>9.1} | {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>9.1} {:>6.1}", h0[0], h0[1], h0[2], h0[3],
            h0[4], h0.iter().sum::<f64>(), h1n[0], h1n[1], h1n[2], h1n[3], h1n[4], h1n.iter().sum::<f64>(), 100.0 * es);
        head_off.push(h0);
        head_on.push(h1n);
    }

    // each kind's split beside the game's shares for its neighbour (the ruler), at the off run's 1750 and 1900
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let text = std::fs::read_to_string(root.join("data").join("tasks.toml")).expect("the game's data/tasks.toml");
    let t: toml::Value = toml::from_str(&text).expect("tasks.toml");
    let mut ruler: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for k in t["kind"].as_array().unwrap() {
        ruler.insert(k["name"].as_str().unwrap().into(), k["tasks"].as_array().unwrap().iter().map(|v| v.as_float().unwrap()).collect());
    }
    for s in t["sector"].as_array().unwrap() {
        for n in s["names"].as_array().unwrap() {
            ruler.insert(n.as_str().unwrap().into(), s["tasks"].as_array().unwrap().iter().map(|v| v.as_float().unwrap()).collect());
        }
    }
    let ks = kinds::all();
    let hs = tending::kinds();
    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    for y in [1750, 1900] {
        let j = years.iter().position(|&x| x == y).unwrap();
        let mut by_kind = vec![[0.0f64; 5]; ks.len()];
        let mut est_kind = vec![0.0f64; ks.len()];
        for (r, s) in sp_off[j].iter().enumerate() {
            if off[j].x[r] > 0.0 {
                if let Some(k) = of[r] {
                    for i in 0..5 {
                        by_kind[k][i] += off[j].x[r] * s.split[i];
                    }
                    est_kind[k] += off[j].x[r] * s.est.iter().sum::<f64>();
                }
            }
        }
        let all: f64 = by_kind.iter().map(|h| h.iter().sum::<f64>()).sum();
        println!("\neach kind's split at the off run's {y} quantities (shares of its hours: haul tend clerk judge presence), beside the game's for its neighbour");
        println!("{:34} {:8} {:7} {:>7} | {:^34} | {:^34} {:>5} {:>6}", "kind", "flag", "total", "h%", "matter's split", "the game's (the ruler)", "dist", "est%");
        for (k, pk) in ks.iter().enumerate() {
            let tot: f64 = by_kind[k].iter().sum();
            let total = if tasks::reads_total(pk, &hs[k]) { "read" } else { "written" };
            let f = if pk.flag == Flag::Schedule { "schedule" } else { "keyed" };
            let g = ruler.get(&pk.neighbour).cloned().unwrap_or_default();
            if tot <= 0.0 {
                println!("{:34} {:8} {:7} {:>7} | {:^34} | {}", pk.name, f, total, "-", "no hours", g.iter().map(|x| format!("{x:>6.2}")).collect::<String>());
                continue;
            }
            let sh: Vec<f64> = by_kind[k].iter().map(|x| x / tot).collect();
            // the distance: half the sum of the shares' differences (0 alike, 1 nothing in common)
            let dist: f64 = sh.iter().zip(&g).map(|(a, b)| (a - b).abs()).sum::<f64>() / 2.0;
            println!("{:34} {:8} {:7} {:>7.2} | {} | {} {:>5.2} {:>6.1}", pk.name, f, total, 100.0 * tot / all, sh.iter().map(|x| format!("{x:>7.2}")).collect::<String>(),
                g.iter().map(|x| format!("{x:>7.2}")).collect::<String>(), dist, 100.0 * est_kind[k] / tot);
        }
    }

    // the rows that carry the most hand hours at the off run's 1750 and 1900 quantities, beside their written hours
    for y in [1750, 1900] {
        let j = years.iter().position(|&x| x == y).unwrap();
        let mut top: Vec<(f64, usize)> = (0..e.m.rows.len()).filter(|&r| off[j].x[r] > 0.0).map(|r| (off[j].x[r] * sp_off[j][r].split.iter().sum::<f64>(), r)).collect();
        top.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        let n = history::people(y);
        println!("\nthe rows with the most hand hours at the off run's {y} quantities (hours a head a year: hand, written; the row's kind)");
        for &(h, r) in top.iter().take(12) {
            let row = &e.m.rows[r];
            println!("  {:>8.2} {:>8.2}  {} ({})", h / n, off[j].x[r] * row.labour / n, row.name, of[r].map(|k| ks[k].name.as_str()).unwrap_or("-"));
        }
    }

    // coal's hand hours a tonne in 1750, by class, through the rows the prices chose
    let coal = e.m.good("min:bituminous coal (dry and ash-free)").expect("bituminous coal");
    for (label, runs, sps) in [("every switch off (the hand split laid on the run's rows)", &off, &sp_off), ("p.era.hand on", &on, &sp_on)] {
        let v = &runs[0];
        let l = embodied(&e.m, v, &sps[0]);
        let c = l[coal].map(|x| x * 1000.0);
        let written = {
            let unit = sps[0].iter().zip(&e.m.rows).map(|(_, r)| RowSplit { split: [r.labour, 0.0, 0.0, 0.0, 0.0], ..RowSplit::default() }).collect::<Vec<_>>();
            embodied(&e.m, v, &unit)[coal][0] * 1000.0
        };
        println!("\ncoal (bituminous) in 1750, {label}: hand hours a tonne by class {}; all {:.2} h; the written labour of the same rows {written:.2} h",
            CLASSES.iter().zip(&c).map(|(n, h)| format!("{n} {h:.2}")).collect::<Vec<_>>().join(", "), c.iter().sum::<f64>());
        let b = v.p.best[coal].map(|r| e.m.rows[r].name.clone()).unwrap_or_default();
        println!("  its row: {b}");
    }
    let rulers = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data").join("rulers.toml");
    println!("matter-rulers: {}", if rulers.exists() { "data/rulers.toml is here: run --example rulers beside this" } else { "not on this branch: no ruler is printed beside coal" });

    // the drawn works with no price the decade before nor a cost
    let np = sp_on.iter().map(|s| s.iter().zip(&on[0].allowed).filter(|(x, a)| x.no_price && **a).count()).max().unwrap_or(0);
    println!("\ndrawn works at work with no price to draw their fee from (the worst decade): {np}");

    // pictures: hours a head by class, the off run's quantities and the run with the switch on; and the mix
    let series = |h: &[[f64; 5]]| -> Vec<(String, Vec<(f64, f64)>)> {
        let mut s: Vec<(String, Vec<(f64, f64)>)> = (0..5).map(|i| (CLASSES[i].to_string(), years.iter().zip(h).map(|(y, v)| (*y as f64, v[i])).collect())).collect();
        s.push(("all".into(), years.iter().zip(h).map(|(y, v)| (*y as f64, v.iter().sum::<f64>())).collect()));
        s
    };
    let note = "the generic endowment; hours a head a year. Haul read from physics is nought until matter-haul lands: the haul here is the fallback share of written hours";
    history::lines(&out.join("matter-tasks-head-off.png"), "Hand hours a head by class: the off run's quantities", "year", "hours a head a year", &series(&head_off), false, true,
        note);
    history::lines(&out.join("matter-tasks-head-on.png"), "Hand hours a head by class: the run with p.era.hand on", "year", "hours a head a year", &series(&head_on), false, true,
        note);
    let st: Vec<(String, [u8; 3], Vec<f64>)> = (0..5).map(|i| (CLASSES[i].to_string(), COLOURS[i], head_on.iter().map(|h| h[i]).collect())).collect();
    history::stacked(&out.join("matter-tasks-mix-on.png"), "The mix of hand hours by class, p.era.hand on", &years, &st, note);
    println!("\nshare of the hand hours resting on estimates and fallbacks, p.era.hand on: 1750 {:.1} per cent, 1900 {:.1}, 2050 {:.1}", 100.0 * est_share[0],
        100.0 * est_share[15], 100.0 * est_share[est_share.len() - 1]);
    // the same within the kinds that read their total (the rest take their written hours, split by fallback)
    for y in [1750, 1900, 2050] {
        let j = years.iter().position(|&x| x == y).unwrap();
        let (mut all, mut rd, mut rd_est, mut sourced) = (0.0, 0.0, 0.0, 0.0);
        for (r, s) in sp_on[j].iter().enumerate() {
            let x = on[j].x[r];
            if x <= 0.0 {
                continue;
            }
            let h: f64 = s.split.iter().sum();
            all += x * h;
            if let Some(k) = s.kind {
                if tasks::reads_total(&ks[k], &hs[k]) {
                    rd += x * h;
                    rd_est += x * s.est.iter().sum::<f64>();
                }
            }
            sourced += x * (h - s.est.iter().sum::<f64>());
        }
        println!("{y}: kinds that read their total hold {:.1} per cent of the hand hours, {:.1} per cent of theirs on estimates and fallbacks; hours on a sourced rate, read from written hours, or haul (matter-haul's, not counted here) {:.2} per cent of all",
            100.0 * rd / all, 100.0 * rd_est / rd.max(1e-300), 100.0 * sourced / all);
    }
    println!("pictures: {}", out.display());
}
