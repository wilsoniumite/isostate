//! A year's seconds read from a save, so that a reading costs minutes
//! (supply.md, piece 3, round five, 21 December 2026).
//!
//! `save` plays a planet from its start and writes a save at the turn into
//! each year asked for; `play` opens one and plays a few years by the clock,
//! each year's seconds on stdout. With `ISOSTATE_TURN_TIMES=1` each year's
//! steps are printed to stderr as any run prints them (turn_times.rs), the
//! month's line and the works' entry part by part among them.
//!
//!     cargo run --profile work -p isostate-core --example speed -- save --seed 2 --start half --at 1800,1870 --dir DIR [--end 2050]
//!     cargo run --profile work -p isostate-core --example speed -- play DIR/p2-half-1870.isosave --years 2
#![allow(non_snake_case)]
use std::time::Instant;

use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Switches};
use isostate_core::state_file::Packed;
use isostate_globe::m;

/// The processor seconds this program has used, all its threads together
/// (the machine is shared: a year is compared by these, not by the clock).
#[cfg(windows)]
fn cpu_seconds() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct FileTime(u32, u32);
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetProcessTimes(h: isize, a: *mut FileTime, b: *mut FileTime, k: *mut FileTime, u: *mut FileTime) -> i32;
    }
    let (mut a, mut b, mut k, mut u) = (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
    // SAFETY: the four are ours and live through the call
    let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut k, &mut u) };
    if ok == 0 {
        return f64::NAN;
    }
    let s = |f: &FileTime| ((f.1 as u64) << 32 | f.0 as u64) as f64 * 1e-7;
    s(&k) + s(&u)
}

#[cfg(not(windows))]
fn cpu_seconds() -> f64 {
    f64::NAN
}

fn people(g: &Game) -> f64 {
    g.sim.st.pop.iter().sum::<f64>()
}

fn works(g: &Game) -> usize {
    let st = &g.sim.st;
    (0..st.F_count).filter(|&f| st.f_alive[f]).count()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    match args.first().map(String::as_str) {
        Some("save") => {
            let seed: u64 = arg("--seed").map_or(2, |s| s.parse().expect("a seed"));
            let start = arg("--start").unwrap_or_else(|| "half".into());
            let mut at: Vec<i64> = arg("--at").unwrap_or_else(|| "1800".into()).split(',').map(|y| y.parse().expect("a year")).collect();
            at.sort_unstable();
            let dir = std::path::PathBuf::from(arg("--dir").unwrap_or_else(|| ".".into()));
            std::fs::create_dir_all(&dir).expect("the folder");
            let last = *at.last().expect("a year");
            // (`--end`: the last year the saved game may be played to; 1900, or the last save's year)
            let end: i64 = arg("--end").map_or(last.max(1900), |s| s.parse().expect("a year"));
            let mut g = Game::begin_with(Rules::Game, seed, 0, end.max(last), &start, Switches::default(), &Default::default()).expect("a start");
            let t0 = Instant::now();
            for &year in &at {
                while g.last_year() + 1 < year {
                    let t = Instant::now();
                    g.year().unwrap_or_else(|e| panic!("{}: {e}", g.last_year()));
                    g.turn();
                    println!("{} {:.2} s, {:.0} people, {} works", g.last_year(), t.elapsed().as_secs_f64(), people(&g), works(&g));
                }
                let path = dir.join(format!("p{seed}-{start}-{year}.isosave"));
                save::write_file(&path, &g, "speed", false, None, 0, &Packed::default()).expect("a save");
                println!("saved {} at the turn into {year}, {:.0} s played", path.display(), t0.elapsed().as_secs_f64());
            }
        }
        Some("works") => {
            // the works of a save after a month played: how many the line ran, how big they
            // are, how old, and the methods with most of them
            let path = args.get(1).expect("a save");
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            // (`--skip N`: N years played first)
            for _ in 0..arg("--skip").map_or(0, |s| s.parse::<usize>().expect("a count of years")) {
                g.year().expect("a year");
                g.turn();
            }
            g.month().expect("a month");
            let st = &g.sim.st;
            let C = &g.sim.content;
            let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
            let ran = |f: usize| st.line.give.get(f).copied().unwrap_or(0.0);
            let n = alive.len().max(1) as f64;
            let share = |lo: f64, hi: f64| alive.iter().filter(|&&f| ran(f) > lo && ran(f) <= hi).count() as f64 / n;
            println!(
                "{} works of {:.0} people; the line gave none to {:.3} of them, up to a tenth of its capacity to {:.3}, up to a half to {:.3}, up to 0.99 to {:.3}, all to {:.3}",
                alive.len(),
                people(&g),
                alive.iter().filter(|&&f| !(ran(f) > 0.0)).count() as f64 / n,
                share(0.0, 0.1),
                share(0.1, 0.5),
                share(0.5, 0.99),
                share(0.99, 2.0)
            );
            let cap: f64 = alive.iter().map(|&f| st.f_K[f]).sum();
            let used: f64 = alive.iter().map(|&f| st.f_K[f] * ran(f)).sum();
            let hands: f64 = alive.iter().map(|&f| st.f_labor[f]).sum();
            println!("capacity in use {:.3}; hands in works {:.0}, {:.1} a works", used / cap.max(1e-12), hands, hands / n);
            let mut size: Vec<f64> = alive.iter().map(|&f| st.f_labor[f]).collect();
            size.sort_by(|a, b| a.total_cmp(b));
            let at = |q: f64| size[((size.len() - 1) as f64 * q) as usize];
            println!("hands a works: 10th {:.2} median {:.2} 90th {:.2} 99th {:.2}", at(0.1), at(0.5), at(0.9), at(0.99));
            let mut age: Vec<i64> = alive.iter().map(|&f| g.sim.year - st.f_born[f]).collect();
            age.sort_unstable();
            println!("years old: 10th {} median {} 90th {}", age[age.len() / 10], age[age.len() / 2], age[age.len() * 9 / 10]);
            let mut by: std::collections::BTreeMap<usize, (usize, usize, f64)> = Default::default();
            for &f in &alive {
                let e = by.entry(st.method(f)).or_default();
                *e = (e.0 + 1, e.1 + usize::from(ran(f) > 0.0), e.2 + st.f_labor[f]);
            }
            let mut rows: Vec<(usize, usize, usize, f64)> = by.into_iter().map(|(m, (c, r, l))| (c, r, m, l)).collect();
            rows.sort_by(|a, b| b.0.cmp(&a.0));
            for (c, r, m, l) in rows.iter().take(25) {
                println!("  {:>6} works, {:>6} of them run, {:>8.0} hands: {}", c, r, l, C.method_name[*m]);
            }
            // why the idle stand: their ground's rent, their years of loss, how much they ran
            // of late (`f_u`), and what their books hold
            let idle: Vec<usize> = alive.iter().copied().filter(|&f| !(ran(f) > 0.0)).collect();
            let ni = idle.len().max(1) as f64;
            let loss = |n: i32| idle.iter().filter(|&&f| st.f_loss_years[f] == n as i64).count() as f64 / ni;
            let mut us: Vec<f64> = idle.iter().map(|&f| st.f_u[f]).collect();
            us.sort_by(|a, b| a.total_cmp(b));
            let uq = |q: f64| if us.is_empty() { f64::NAN } else { us[((us.len() - 1) as f64 * q) as usize] };
            println!(
                "the {} given no run: no rent on {:.3} of them, no plant yet on {:.3}; years of loss none {:.3}, one {:.3}, two {:.3}; ran of late (f_u) median {:.3} 90th {:.3}; books in the red {:.3}, at nought {:.3}",
                idle.len(),
                idle.iter().filter(|&&f| !(st.f_rent[f] > 0.0)).count() as f64 / ni,
                idle.iter().filter(|&&f| !(st.f_K[f] > 1e-9)).count() as f64 / ni,
                loss(0),
                loss(1),
                loss(2),
                uq(0.5),
                uq(0.9),
                idle.iter().filter(|&&f| st.f_profit_acc[f] < 0.0).count() as f64 / ni,
                idle.iter().filter(|&&f| st.f_profit_acc[f] == 0.0).count() as f64 / ni
            );
            let mut cells: std::collections::BTreeMap<(usize, usize), usize> = Default::default();
            for &f in &alive {
                *cells.entry((st.f_cell[f], st.method(f))).or_default() += 1;
            }
            println!("{} cells with a method, {:.2} works of one method on a cell; {} towns", cells.len(), n / cells.len().max(1) as f64, st.town_active.iter().filter(|&&a| a).count());
            // by size, in hands at full run by the book: how many records, and what share
            // of all the hands at full run they hold; counted trades (shops) and named apart
            let P = &g.sim.params;
            let full = |f: usize| st.f_K[f] * C.m_labor[st.method(f)];
            let all: f64 = alive.iter().map(|&f| full(f)).sum();
            let bins = [0.0, 0.1, 0.5, 1.0, 5.0, 20.0, 100.0, f64::INFINITY];
            for (name, pick) in [("counted", true), ("named", false)] {
                let these: Vec<usize> = alive.iter().copied().filter(|&f| isostate_core::works::is_counted(st, C, P, f) == pick).collect();
                let shops: f64 = these.iter().map(|&f| st.shops(f)).sum();
                print!("{name}: {} records of {:.0} shops, {:.0} hands at full run;", these.len(), shops, these.iter().map(|&f| full(f)).sum::<f64>());
                for w in bins.windows(2) {
                    let inn: Vec<usize> = these.iter().copied().filter(|&f| full(f) >= w[0] && full(f) < w[1]).collect();
                    print!(" under {}: {} ({:.3} of all hands)", w[1], inn.len(), inn.iter().map(|&f| full(f)).sum::<f64>() / all.max(1e-12));
                }
                println!();
            }
            // the land's goods a works takes: the share of each the town got last month (what
            // the line reads a works' capacity at), the least over its inputs
            let land_fill = |f: usize| -> f64 {
                let (t, m) = (st.f_town[f], st.method(f));
                (0..C.G)
                    .filter(|&k| C.m_in[(m, k)] > 0.0 && !st.line.made.get(k).copied().unwrap_or(false))
                    .map(|k| if st.fill.rows > t && st.fill.cols > k { st.fill[(t, k)].clamp(0.0, 1.0) } else { 1.0 })
                    .fold(1.0f64, f64::min)
            };
            let takes_land = |f: usize| (0..C.G).any(|k| C.m_in[(st.method(f), k)] > 0.0 && !st.line.made.get(k).copied().unwrap_or(false));
            let landed: Vec<usize> = alive.iter().copied().filter(|&f| takes_land(f)).collect();
            let hands_of = |v: &[usize]| v.iter().map(|&f| st.f_K[f] * C.m_labor[st.method(f)]).sum::<f64>();
            let under = |x: f64| landed.iter().copied().filter(|&f| land_fill(f) < x).collect::<Vec<usize>>();
            println!(
                "{} works take a good of the land ({:.0} hands at full run); the town got under a tenth of one of them for {} ({:.0} hands), under a half for {} ({:.0}), under 0.99 for {} ({:.0})",
                landed.len(),
                hands_of(&landed),
                under(0.1).len(),
                hands_of(&under(0.1)),
                under(0.5).len(),
                hands_of(&under(0.5)),
                under(0.99).len(),
                hands_of(&under(0.99))
            );
            // the works still building: how many hold an order, how old they are, how much of
            // what they will be stands, and how many of the idle they are
            let order = |f: usize| st.f_order_K.get(f).copied().unwrap_or(0.0);
            let building: Vec<usize> = alive.iter().copied().filter(|&f| order(f) > 0.05 * (st.f_K[f] + order(f))).collect();
            let mut ages: Vec<i64> = building.iter().map(|&f| g.sim.year - st.f_born[f]).collect();
            ages.sort_unstable();
            let aq = |q: f64| if ages.is_empty() { -1 } else { ages[((ages.len() - 1) as f64 * q) as usize] };
            let built: f64 = building.iter().map(|&f| st.f_K[f] * C.m_labor[st.method(f)]).sum();
            let to_come: f64 = building.iter().map(|&f| order(f) * C.m_labor[st.method(f)]).sum();
            println!(
                "{} works hold an order for more than a twentieth of their plant ({} of them with no plant yet, {} of those given no run): years old median {} 90th {} most {}; {:.0} hands at full run built, {:.0} on order",
                building.len(),
                building.iter().filter(|&&f| !(st.f_K[f] > 1e-9)).count(),
                building.iter().filter(|&&f| !(ran(f) > 0.0)).count(),
                aq(0.5),
                aq(0.9),
                aq(1.0),
                built,
                to_come
            );
            // how big the works stand beside their trade's own size: the factor the size puts
            // on the book's hands a unit and on its inputs (`econ::unit_factors`), by the hands
            // at full run
            let (mut lab, mut inp) = (0.0, 0.0);
            let mut rs: Vec<(f64, f64)> = Vec::new();
            for &f in alive.iter().filter(|&&f| st.f_K[f] > 0.0) {
                let r = (C.m_K0[st.method(f)] / st.shop_K(f).max(1e-9)).sqrt().min(10.0);
                lab += full(f) * (1.0 + 0.8 * r);
                inp += full(f) * (1.0 + 0.1 * r);
                rs.push((r, full(f)));
            }
            rs.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut acc, mut med) = (0.0, f64::NAN);
            for &(r, w) in &rs {
                acc += w;
                if acc >= 0.5 * all {
                    med = r;
                    break;
                }
            }
            println!(
                "by the hands at full run: the size's factor on the book's hands a unit {:.3}, on its inputs {:.3}; the median works at {:.2} of its trade's own size",
                lab / all.max(1e-12),
                inp / all.max(1e-12),
                1.0 / (med * med).max(1e-12)
            );
            let mut pairs: std::collections::BTreeMap<(usize, usize), (usize, f64)> = Default::default();
            for &f in &alive {
                let e = pairs.entry((st.f_town[f], st.method(f))).or_default();
                *e = (e.0 + 1, e.1 + full(f));
            }
            let mut per: Vec<usize> = pairs.values().map(|v| v.0).collect();
            per.sort_unstable();
            let small = pairs.values().filter(|v| v.1 < 1.0).count();
            println!(
                "{} towns' trades (a town and a method); records in one: median {} 90th {} most {}; {} of them hold under one hand at full run in all",
                pairs.len(),
                per[per.len() / 2],
                per[per.len() * 9 / 10],
                per[per.len() - 1],
                small
            );
        }
        Some("entries") => {
            // the works founded in a year played from a save: how many, of which methods,
            // how big beside their trade's own size, what they reckoned, and how the works
            // of their method already standing in their town were running
            let path = args.get(1).expect("a save");
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            // (`--skip N`: N years played first)
            for _ in 0..arg("--skip").map_or(0, |s| s.parse::<usize>().expect("a count of years")) {
                g.year().expect("a year");
                g.turn();
            }
            let before: Vec<bool> = g.sim.st.f_alive.clone();
            let mut new: Vec<usize> = Vec::new();
            loop {
                let turned = g.month().expect("a month");
                for &f in &g.sim.st.new_firms_year {
                    if !new.contains(&f) {
                        new.push(f);
                    }
                }
                if turned {
                    break;
                }
            }
            let st = &g.sim.st;
            let C = &g.sim.content;
            let stood = before.iter().filter(|&&a| a).count();
            let closed = (0..before.len()).filter(|&f| before[f] && !st.f_alive[f]).count();
            println!("{}: {} works stood, {} founded in the year, {} closed", g.sim.year, stood, new.len(), closed);
            let ran = |f: usize| st.line.give.get(f).copied().unwrap_or(0.0);
            let mut by: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
            for &f in &new {
                by.entry(st.method(f)).or_default().push(f);
            }
            let mut rows: Vec<(usize, Vec<usize>)> = by.into_iter().collect();
            rows.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
            for (m, fs) in rows.iter().take(14) {
                let n = fs.len() as f64;
                let mean = |v: &dyn Fn(usize) -> f64| fs.iter().map(|&f| v(f)).sum::<f64>() / n;
                let old: Vec<usize> = (0..before.len()).filter(|&f| before[f] && st.f_alive[f] && st.method(f) == *m).collect();
                let old_ran = old.iter().filter(|&&f| ran(f) > 0.0).count();
                let old_room: f64 = old.iter().map(|&f| st.f_K[f] * (1.0 - ran(f))).sum();
                let old_cap: f64 = old.iter().map(|&f| st.f_K[f]).sum();
                let mut roi: Vec<f64> = fs.iter().map(|&f| st.f_reason[f].roi).collect();
                roi.sort_by(|a, b| a.total_cmp(b));
                println!(
                    "  {:>5} of {}: size {:.3} of the trade's own, {:.2} hands each at full run, reckoned {:.2} a year at the median ({:.2} to {:.2}), skill {:.3} (standing {:.3}), still alive {:.2}, ran this month {:.2}; standing {} with {} run, {:.2} of their capacity idle",
                    fs.len(),
                    C.method_name[*m],
                    mean(&|f| st.f_reason[f].K / C.m_K0[*m]),
                    mean(&|f| st.f_reason[f].K * st.f_reason[f].labor[0]),
                    roi[roi.len() / 2],
                    roi[0],
                    roi[roi.len() - 1],
                    mean(&|f| st.f_prod[f]),
                    old.iter().map(|&f| st.f_prod[f]).sum::<f64>() / old.len().max(1) as f64,
                    fs.iter().filter(|&&f| st.f_alive[f]).count() as f64 / n,
                    fs.iter().filter(|&&f| st.f_alive[f] && ran(f) > 0.0).count() as f64 / n,
                    old.len(),
                    old_ran,
                    old_room / old_cap.max(1e-12)
                );
            }
        }
        Some("trace") => {
            // one trade's entries, month by month from a save: each works founded of
            // `--method`, what it reckoned, its plant's bill, and its good's line in its
            // town that month; then how each ran in the months after
            let path = args.get(1).expect("a save");
            let months: usize = arg("--months").map_or(24, |s| s.parse().expect("a count of months"));
            let show: usize = arg("--show").map_or(12, |s| s.parse().expect("a count of works"));
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let name = arg("--method").expect("--method NAME");
            let m = g.sim.content.method_name.iter().position(|n| *n == name).expect("a method of that name");
            let good = g.sim.content.method_out[m];
            let mut seen: Vec<bool> = g.sim.st.f_alive.clone();
            // (works, the month it was founded, the months it was given a run, the months since)
            let mut traced: Vec<(usize, usize, usize, usize)> = Vec::new();
            let mut shown = 0;
            for month in 0..months {
                let turned = g.month().expect("a month");
                let st = &g.sim.st;
                let C = &g.sim.content;
                let G = C.G;
                let line = &st.line;
                for t in traced.iter_mut() {
                    t.3 += 1;
                    if st.f_alive[t.0] && line.give.get(t.0).copied().unwrap_or(0.0) > 0.0 {
                        t.2 += 1;
                    }
                }
                seen.resize(st.f_alive.len(), false);
                for f in 0..st.f_alive.len() {
                    if !st.f_alive[f] || seen[f] {
                        continue;
                    }
                    seen[f] = true;
                    if st.method(f) != m {
                        continue;
                    }
                    traced.push((f, month, 0, 0));
                    if shown >= show {
                        continue;
                    }
                    shown += 1;
                    let (t, r) = (st.f_town[f], &st.f_reason[f]);
                    let k = t * G + good;
                    let unit_cap: f64 = (0..G).map(|x| C.m_cap[(m, x)] * st.price[(t, x)]).filter(|v| v.is_finite()).sum();
                    let standing: Vec<usize> = (0..st.f_alive.len()).filter(|&x| x != f && st.f_alive[x] && st.method(x) == m && st.f_town[x] == t).collect();
                    let stand_K: f64 = standing.iter().map(|&x| st.f_K[x]).sum();
                    let stand_ran = standing.iter().filter(|&&x| line.give.get(x).copied().unwrap_or(0.0) > 0.0).count();
                    let stand_use: f64 = standing.iter().map(|&x| st.f_K[x] * line.give.get(x).copied().unwrap_or(0.0)).sum();
                    println!(
                        "{}-{:02} {} at {} ({}): size {:.4} ({:.2} of the trade's own), reckoned {:.2} a year, a unit sells for {:.4} and leaves {:.4} over its run; plant's bill {:.4} ({:.4} a unit of capacity), ground {:.4}; {:.2} hands at full run, wage {:.3}",
                        g.sim.year,
                        g.month,
                        name,
                        st.town_name[t],
                        r.kind,
                        r.K,
                        r.K / C.m_K0[m],
                        r.roi,
                        r.pout,
                        r.margin,
                        unit_cap * r.K,
                        unit_cap,
                        r.rent,
                        r.K * r.labor[0],
                        r.labor[1]
                    );
                    println!("    standing there: {} works of it, capacity {:.3}, {} given a run, {:.3} of the capacity used", standing.len(), stand_K, stand_ran, stand_use / stand_K.max(1e-12));
                    // what a unit of it takes, and what the town got of each last month
                    let takes: Vec<String> = (0..G)
                        .filter(|&x| C.m_in[(m, x)] > 0.0)
                        .map(|x| {
                            format!(
                                "{} {:.3} ({}, price {:.4}, asked {:.1}, got {:.2}, on the shelf {:.1})",
                                C.good_name[x],
                                C.m_in[(m, x)],
                                if line.made.get(x).copied().unwrap_or(false) { "made" } else { "the land's" },
                                st.price[(t, x)],
                                if st.requests.rows > t { st.requests[(t, x)] } else { 0.0 },
                                if st.fill.rows > t { st.fill[(t, x)] } else { 1.0 },
                                st.inv[(t, x)]
                            )
                        })
                        .collect();
                    println!("    a unit takes: {}", takes.join("; "));
                    let kind = ["none", "works", "brought", "hand", "buyers", "to build", "shelf"];
                    println!(
                        "    {}'s line there: price {:.4} set by {}, the makers asked for {:.3}, on the shelf {:.3}",
                        C.good_name[good],
                        line.price[k],
                        kind[line.set_by[k] as usize % 7],
                        line.need[k],
                        st.inv[(t, good)]
                    );
                    let mut ways: Vec<(f64, String)> = line.ways[good]
                        .iter()
                        .enumerate()
                        .filter(|(_, w)| w.town == t)
                        .map(|(i, w)| (w.cost, format!("{:?} {:.4} x {:.3} gave {:.3}", w.from, w.cost, w.cap, line.gives[good][i])))
                        .collect();
                    ways.sort_by(|a, b| a.0.total_cmp(&b.0));
                    println!("    its ways: {}", ways.iter().take(14).map(|w| w.1.clone()).collect::<Vec<_>>().join("; "));
                    let mut brought = line.brought[k].clone();
                    brought.sort_by(|a, b| a.0.total_cmp(&b.0));
                    println!("    brought: {}", brought.iter().take(8).map(|b| format!("{:.4} x {:.3}", b.0, b.1)).collect::<Vec<_>>().join("; "));
                }
                if turned {
                    g.turn();
                }
            }
            let st = &g.sim.st;
            println!("{} works of {} founded in {} months", traced.len(), name, months);
            let alive = traced.iter().filter(|t| st.f_alive[t.0]).count();
            let never = traced.iter().filter(|t| t.2 == 0 && t.3 >= 6).count();
            let old = traced.iter().filter(|t| t.3 >= 6).count();
            let share: f64 = traced.iter().filter(|t| t.3 >= 6).map(|t| t.2 as f64 / t.3 as f64).sum::<f64>() / old.max(1) as f64;
            println!("  {alive} of them still stand; of the {old} six months old or more, {never} were never given a run, and they ran {share:.2} of their months at the mean");
        }
        Some("plant") => {
            // each method's plant against its make: the plant's bill a unit of monthly capacity
            // at a town's prices over a year of its output there, the median town of those
            // where it stands (how many years of output its plant is worth)
            let path = args.get(1).expect("a save");
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            g.month().expect("a month");
            let st = &g.sim.st;
            let C = &g.sim.content;
            let G = C.G;
            // the trade's own size in hands, by the book: how many methods' usual works
            // hold under a hand, and how many would be founded (at 0.4 of it) under one
            let usual: Vec<f64> = (0..C.M).map(|m| C.m_K0[m] * C.m_labor[m]).collect();
            let under = |x: f64| usual.iter().filter(|&&h| h < x).count();
            println!(
                "{} methods; the usual works by the book holds under 0.1 hand in {}, under 1 in {}, under 2.5 (founded under one) in {}, under 20 (counted) in {}; no hands at all in {}",
                C.M,
                under(0.1),
                under(1.0),
                under(2.5),
                under(20.0),
                usual.iter().filter(|&&h| h <= 0.0).count()
            );
            let mut rows: Vec<(f64, usize, usize, f64, f64)> = Vec::new();
            for m in 0..C.M {
                let Some(&(good, yld)) = C.method_outputs[m].first() else { continue };
                let works: Vec<usize> = (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.method(f) == m).collect();
                if works.is_empty() || !(yld > 0.0) {
                    continue;
                }
                let mut towns: Vec<usize> = works.iter().map(|&f| st.f_town[f]).collect();
                towns.sort_unstable();
                towns.dedup();
                let mut ratios: Vec<f64> = towns
                    .iter()
                    .filter_map(|&t| {
                        let bill: f64 = (0..G).map(|k| C.m_cap[(m, k)] * st.price[(t, k)]).filter(|v| v.is_finite()).sum();
                        let out = 12.0 * yld * st.price[(t, good)];
                        (out.is_finite() && out > 0.0).then_some(bill / out)
                    })
                    .collect();
                if ratios.is_empty() {
                    continue;
                }
                ratios.sort_by(|a, b| a.total_cmp(b));
                let hands: f64 = works.iter().map(|&f| st.f_labor[f]).sum();
                let cap: f64 = works.iter().map(|&f| st.f_K[f]).sum();
                rows.push((ratios[ratios.len() / 2], m, works.len(), hands, cap / works.len() as f64 / C.m_K0[m]));
            }
            rows.sort_by(|a, b| a.0.total_cmp(&b.0));
            let n = rows.len();
            let q = |x: f64| rows[((n - 1) as f64 * x) as usize].0;
            println!("{} methods standing: years of output their plant is worth, 10th {:.4} median {:.4} 90th {:.4} most {:.4}", n, q(0.1), q(0.5), q(0.9), q(1.0));
            for b in [0.01, 0.03, 0.1, 0.3, 1.0] {
                println!("  under {b} of a year: {} methods, {} works", rows.iter().filter(|r| r.0 < b).count(), rows.iter().filter(|r| r.0 < b).map(|r| r.2).sum::<usize>());
            }
            for r in &rows {
                println!("  {:.4} years: {} ({} works, {:.0} hands, mean size {:.1} of the trade's own)", r.0, C.method_name[r.1], r.2, r.3, r.4);
            }
        }
        Some("good") => {
            // one good of the land's in one town, month by month: its price, what was asked
            // and got, the merchants' shelf and sales, and the works there that take it
            // (how many stand, how many the line gave a way and a run, what they made)
            let path = args.get(1).expect("a save");
            let months: usize = arg("--months").map_or(24, |s| s.parse().expect("a count of months"));
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let name = arg("--good").expect("--good NAME");
            let town = arg("--town").expect("--town NAME");
            let k = g.sim.content.good_name.iter().position(|n| *n == name).expect("a good of that name");
            let t = g.sim.st.town_name.iter().position(|n| *n == town).expect("a town of that name");
            for _ in 0..months {
                let turned = g.month().expect("a month");
                let st = &g.sim.st;
                let C = &g.sim.content;
                let line = &st.line;
                let takers: Vec<usize> = (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_town[f] == t && C.m_in[(st.method(f), k)] > 0.0).collect();
                let built = takers.iter().filter(|&&f| st.f_K[f] > 1e-9).count();
                let on_line = takers
                    .iter()
                    .filter(|&&f| C.method_outputs[st.method(f)].first().is_some_and(|&(out, _)| line.ways[out].iter().any(|w| w.from == isostate_core::line::From::Works(f))))
                    .count();
                let ran = takers.iter().filter(|&&f| line.give.get(f).copied().unwrap_or(0.0) > 0.0).count();
                let want: f64 = takers.iter().map(|&f| st.f_K[f] * C.m_in[(st.method(f), k)]).sum();
                let hands: f64 = takers.iter().map(|&f| st.f_labor[f]).sum();
                println!(
                    "{}-{:02} {} at {}: price {:.4}, asked {:.1}, got {:.2}, on the shelf {:.1}, sold a month {:.1}; {} works take it ({} built, {:.1} a month at full run), {} on the line, {} given a run, {:.1} hands",
                    g.sim.year,
                    g.month,
                    name,
                    town,
                    st.price[(t, k)],
                    st.requests[(t, k)],
                    st.fill[(t, k)],
                    st.inv[(t, k)],
                    st.outflow[(t, k)],
                    takers.len(),
                    built,
                    want,
                    on_line,
                    ran,
                    hands
                );
                if turned {
                    g.turn();
                }
            }
        }
        Some("short") => {
            // the land's goods the works could not get: two months played from a save, and for
            // every good of the land's the towns where under a tenth of what was asked came
            // in either month, with the works there that take it
            let path = args.get(1).expect("a save");
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let (T, G) = (g.sim.st.price.rows, g.sim.content.G);
            let mut least = vec![1.0f64; T * G];
            let mut asked = vec![0.0f64; T * G];
            for _ in 0..2 {
                let turned = g.month().expect("a month");
                let st = &g.sim.st;
                for t in 0..T.min(st.fill.rows) {
                    for k in 0..G {
                        least[t * G + k] = least[t * G + k].min(st.fill[(t, k)].clamp(0.0, 1.0));
                        asked[t * G + k] = asked[t * G + k].max(st.requests[(t, k)]);
                    }
                }
                if turned {
                    g.turn();
                }
            }
            let st = &g.sim.st;
            let C = &g.sim.content;
            let P = &g.sim.params;
            let alive: Vec<usize> = (0..st.f_alive.len()).filter(|&f| st.f_alive[f]).collect();
            let towns: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
            let land = |k: usize| !st.line.made.get(k).copied().unwrap_or(false);
            let hands = |f: usize| st.f_K[f] * C.m_labor[st.method(f)];
            let stuck = |f: usize| (0..G).any(|k| land(k) && C.m_in[(st.method(f), k)] > 0.0 && least[st.f_town[f] * G + k] < 0.1);
            let takers: Vec<usize> = alive.iter().copied().filter(|&f| (0..G).any(|k| land(k) && C.m_in[(st.method(f), k)] > 0.0)).collect();
            let n_stuck: Vec<usize> = takers.iter().copied().filter(|&f| stuck(f)).collect();
            println!(
                "{} works of {} take a good of the land ({:.0} hands at full run); for {} of them ({:.0} hands) the town got under a tenth of one in one of two months",
                takers.len(),
                alive.len(),
                takers.iter().map(|&f| hands(f)).sum::<f64>(),
                n_stuck.len(),
                n_stuck.iter().map(|&f| hands(f)).sum::<f64>()
            );
            let mut rows: Vec<(usize, String)> = Vec::new();
            for k in (0..G).filter(|&k| land(k)) {
                let short: Vec<usize> = towns.iter().copied().filter(|&t| least[t * G + k] < 0.1 && asked[t * G + k] > 0.0).collect();
                if short.is_empty() {
                    continue;
                }
                let works: Vec<usize> = alive.iter().copied().filter(|&f| C.m_in[(st.method(f), k)] > 0.0 && short.contains(&st.f_town[f])).collect();
                let mut prices: Vec<f64> = towns.iter().map(|&t| st.price[(t, k)]).filter(|p| p.is_finite()).collect();
                prices.sort_by(|a, b| a.total_cmp(b));
                let at_top = short.iter().filter(|&&t| st.price[(t, k)] >= 0.98 * isostate_core::longrun::ceiling_at(st, P, C, t, k)).count();
                let served = towns.iter().filter(|&&t| least[t * G + k] >= 0.5 && asked[t * G + k] > 0.0).count();
                let on_shelf = towns.iter().filter(|&&t| st.inv[(t, k)] > 0.0).count();
                rows.push((
                    works.len(),
                    format!(
                        "{:>28}: short in {} towns ({} of them at the price's ceiling), half or more came in {}, on a shelf in {}; {} works there take it ({:.0} hands); price least {:.4} median {:.4} most {:.4}",
                        C.good_name[k],
                        short.len(),
                        at_top,
                        served,
                        on_shelf,
                        works.len(),
                        works.iter().map(|&f| hands(f)).sum::<f64>(),
                        prices.first().copied().unwrap_or(f64::NAN),
                        prices.get(prices.len() / 2).copied().unwrap_or(f64::NAN),
                        prices.last().copied().unwrap_or(f64::NAN)
                    ),
                ));
            }
            rows.sort_by(|a, b| b.0.cmp(&a.0));
            for r in rows.iter().take(30) {
                println!("{}", r.1);
            }
        }
        Some("hands") => {
            // the hands' ways on the line, month by month from a save: for every town and
            // good a hand can make, whether the hand stood on the line each month; how many
            // came and went, and what set the price in the months it stood and did not
            let path = args.get(1).expect("a save");
            let months: usize = arg("--months").map_or(12, |s| s.parse().expect("a count of months"));
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let (T, G) = (g.sim.st.price.rows, g.sim.content.G);
            // (stood, the price, what set it, the least an input's fill was) each month
            let mut seen: Vec<Vec<(bool, f64, u8, f64)>> = vec![Vec::new(); T * G];
            for _ in 0..months {
                let turned = g.month().expect("a month");
                let st = &g.sim.st;
                let C = &g.sim.content;
                let line = &st.line;
                for good in 0..G {
                    let Some(h) = isostate_core::line::hand_of(C, good) else { continue };
                    let mut stood = vec![false; T];
                    for w in line.ways[good].iter().filter(|w| w.from == isostate_core::line::From::Hand) {
                        stood[w.town] = true;
                    }
                    for t in (0..T).filter(|&t| st.town_active[t]) {
                        let least = h.inputs.iter().map(|&(k, _)| if st.fill.rows > t { st.fill[(t, k)].clamp(0.0, 1.0) } else { 1.0 }).fold(1.0f64, f64::min);
                        seen[t * G + good].push((stood[t], line.price[t * G + good], line.set_by[t * G + good], least));
                    }
                }
                if turned {
                    g.turn();
                }
            }
            let C = &g.sim.content;
            let (mut all, mut always, mut never, mut flips, mut short_flips) = (0usize, 0usize, 0usize, 0usize, 0usize);
            let mut months_on = 0usize;
            let mut months_all = 0usize;
            let mut turns = 0usize;
            let mut by_good: std::collections::BTreeMap<usize, (usize, usize)> = Default::default();
            let mut moves: Vec<f64> = Vec::new();
            for (i, v) in seen.iter().enumerate().filter(|(_, v)| v.len() >= 3) {
                all += 1;
                let on = v.iter().filter(|x| x.0).count();
                months_on += on;
                months_all += v.len();
                if on == v.len() {
                    always += 1;
                } else if on == 0 {
                    never += 1;
                }
                // a turn: the hand stood, did not the month after, and stood again (or the other way)
                let n = (0..v.len() - 2).filter(|&j| v[j].0 != v[j + 1].0 && v[j].0 == v[j + 2].0).count();
                turns += n;
                if n * 2 >= v.len() - 2 {
                    flips += 1;
                    let e = by_good.entry(i % G).or_default();
                    e.0 += 1;
                    if v.iter().any(|x| x.3 < 0.1) {
                        short_flips += 1;
                        e.1 += 1;
                    }
                    for j in 0..v.len() - 1 {
                        if v[j].1 > 0.0 && v[j + 1].1 > 0.0 && v[j].1.is_finite() && v[j + 1].1.is_finite() {
                            moves.push(m::ln(v[j + 1].1 / v[j].1).abs());
                        }
                    }
                }
            }
            moves.sort_by(|a, b| a.total_cmp(b));
            println!(
                "{all} towns' goods a hand can make; the hand stood on the line every month in {always}, in none in {never}, {:.3} of the months in all; it came and went and came (or went, came and went) {turns} times",
                months_on as f64 / months_all.max(1) as f64
            );
            println!(
                "  in {flips} of them it turned every other month or oftener, {short_flips} of those with a good it takes got under a tenth in some month; their price moved {:.3} a month at the median",
                moves.get(moves.len() / 2).copied().unwrap_or(f64::NAN)
            );
            let mut rows: Vec<(usize, usize, usize)> = by_good.iter().map(|(&g, &(n, s))| (n, s, g)).collect();
            rows.sort_by(|a, b| b.0.cmp(&a.0));
            for (n, s, good) in rows.iter().take(16) {
                let h = isostate_core::line::hand_of(C, *good).unwrap();
                println!("    {}: {} towns ({} short of a good it takes); takes {}", C.good_name[*good], n, s, h.inputs.iter().map(|&(k, q)| format!("{} {:.3}", C.good_name[k], q)).collect::<Vec<_>>().join(", "));
            }
        }
        Some("runs") => {
            // how steady the works' runs are, month by month from a save: the share of its
            // capacity the line asks of each works (`give`), how far it moves from one
            // month to the next by the hands at full run, and how far the whole of a
            // town's trade moves (all its works of one good together)
            let path = args.get(1).expect("a save");
            let months: usize = arg("--months").map_or(12, |s| s.parse().expect("a count of months"));
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let G = g.sim.content.G;
            let mut was: Vec<f64> = Vec::new();
            let mut was_trade: std::collections::BTreeMap<(usize, usize), (f64, f64)> = Default::default();
            let mut was_good: std::collections::BTreeMap<usize, (f64, f64)> = Default::default();
            let (mut whole, mut whole_w) = (0.0, 0.0);
            let mut wages: Vec<Vec<f64>> = Vec::new();
            // by the hands at full run: the moves of one works' share, and of a trade's
            let (mut own, mut own_w, mut trade, mut trade_w) = (0.0, 0.0, 0.0, 0.0);
            let (mut on_off, mut works_months) = (0usize, 0usize);
            let mut hired: Vec<(f64, f64)> = Vec::new();
            for month in 0..months {
                let turned = g.month().expect("a month");
                let st = &g.sim.st;
                let C = &g.sim.content;
                let give: Vec<f64> = (0..st.f_alive.len()).map(|f| if st.f_alive[f] { st.line.give.get(f).copied().unwrap_or(0.0) } else { f64::NAN }).collect();
                let mut now_trade: std::collections::BTreeMap<(usize, usize), (f64, f64)> = Default::default();
                let mut now_good: std::collections::BTreeMap<usize, (f64, f64)> = Default::default();
                wages.push((0..st.price.rows).filter(|&t| st.town_active[t]).map(|t| st.wage[t]).collect());
                for f in (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_K[f] > 1e-9) {
                    let m = st.method(f);
                    let Some(&(good, _)) = C.method_outputs[m].first() else { continue };
                    let hands = st.f_K[f] * C.m_labor[m];
                    let e = now_trade.entry((st.f_town[f], good)).or_default();
                    e.0 += give[f] * hands;
                    e.1 += hands;
                    let e = now_good.entry(good).or_default();
                    e.0 += give[f] * hands;
                    e.1 += hands;
                    if month > 0 {
                        if let Some(&w) = was.get(f).filter(|w| w.is_finite()) {
                            own += (give[f] - w).abs() * hands;
                            own_w += hands;
                            works_months += 1;
                            if (w > 0.0) != (give[f] > 0.0) {
                                on_off += 1;
                            }
                        }
                    }
                }
                if month > 0 {
                    for (k, &(x, h)) in &now_trade {
                        if let Some(&(x0, h0)) = was_trade.get(k) {
                            let hh = 0.5 * (h + h0);
                            trade += (x / h.max(1e-12) - x0 / h0.max(1e-12)).abs() * hh;
                            trade_w += hh;
                        }
                    }
                }
                if month > 0 {
                    for (k, &(x, h)) in &now_good {
                        if let Some(&(x0, h0)) = was_good.get(k) {
                            let hh = 0.5 * (h + h0);
                            whole += (x / h.max(1e-12) - x0 / h0.max(1e-12)).abs() * hh;
                            whole_w += hh;
                        }
                    }
                }
                was_good = now_good;
                let ind: f64 = st.f_labor.iter().zip(&st.f_alive).filter(|&(_, &a)| a).map(|(l, _)| *l).sum();
                let asked: f64 = now_trade.values().map(|v| v.0).sum();
                hired.push((asked, ind));
                was = give;
                was_trade = now_trade;
                let _ = G;
                if turned {
                    g.turn();
                }
            }
            println!(
                "over {} months: a works' share of its capacity asked moved {:.4} a month by the hands at full run; a town's trade as a whole {:.4}; a works was given a run one month and none the next (or the other way) in {:.4} of works' months",
                months,
                own / own_w.max(1e-12),
                trade / trade_w.max(1e-12),
                on_off as f64 / works_months.max(1) as f64
            );
            println!("  all the towns' works of one good together moved {:.4} a month", whole / whole_w.max(1e-12));
            // the towns' wages against one another: how far a town's wage over the towns' mean moves in a month
            let mut rel: Vec<f64> = Vec::new();
            for j in 1..wages.len() {
                if wages[j].len() != wages[j - 1].len() || wages[j].is_empty() {
                    continue;
                }
                let mean = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
                let (m0, m1) = (mean(&wages[j - 1]), mean(&wages[j]));
                for t in 0..wages[j].len() {
                    rel.push(m::ln((wages[j][t] / m1) / (wages[j - 1][t] / m0)).abs());
                }
            }
            rel.sort_by(|a, b| a.total_cmp(b));
            println!(
                "  a town's wage over the towns' mean moved {:.4} a month at the median, {:.4} at the 90th",
                rel.get(rel.len() / 2).copied().unwrap_or(f64::NAN),
                rel.get(rel.len() * 9 / 10).copied().unwrap_or(f64::NAN)
            );
            println!("  hands asked at full fill and hands in works, month by month: {}", hired.iter().map(|(a, l)| format!("{a:.0}/{l:.0}")).collect::<Vec<_>>().join(" "));
        }
        Some("food") => {
            // one town's foods month by month from a save: the shelf as the month began, what
            // was asked and sold, the shelf after, what the town made in the month (a year's
            // count so far, less last month's), and the line: its price, what set it, what it
            // asked the makers for, and what each of the town's ways and each town that sent
            // any gave
            let path = args.get(1).expect("a save");
            let months: usize = arg("--months").map_or(12, |s| s.parse().expect("a count of months"));
            let skip: usize = arg("--skip").map_or(0, |s| s.parse().expect("a count of months"));
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let town = arg("--town").expect("--town NAME");
            let t = g.sim.st.town_name.iter().position(|n| *n == town).expect("a town of that name");
            g.sim.st.watch_markets = true;
            let G = g.sim.content.G;
            let foods: Vec<usize> = g.sim.content.servers[0].iter().map(|&(x, _)| x).filter(|&x| x < G).collect();
            let kind = ["none", "works", "brought", "hand", "buyers", "to build", "shelf"];
            for month in 0..skip + months {
                let inv0 = g.sim.st.inv.clone();
                let made0 = g.sim.st.town_prod.clone();
                let turned = g.month().expect("a month");
                if month >= skip {
                    let st = &g.sim.st;
                    let C = &g.sim.content;
                    let line = &st.line;
                    println!("{}-{:02} {} pop {:.0}, wage {:.3}, a month at home's price {:.3}", g.sim.year, g.month, town, st.pop[t], st.wage[t], line.home_price.get(t).copied().unwrap_or(f64::NAN));
                    for &good in &foods {
                        let k = t * G + good;
                        let made = st.town_prod[(t, good)] - if made0.rows > t && st.town_prod[(t, good)] >= made0[(t, good)] { made0[(t, good)] } else { 0.0 };
                        let ways: Vec<String> = line.ways[good]
                            .iter()
                            .enumerate()
                            .filter(|(_, w)| w.town == t)
                            .map(|(i, w)| format!("{:?} {:.3}x{:.0} gave {:.0}", w.from, w.cost, w.cap.min(1e9), line.gives[good][i]))
                            .collect();
                        let came: Vec<String> = line.flows.iter().filter(|f| f.1 == t && f.2 == good).map(|f| format!("{} {:.0}", st.town_name[f.0], f.3)).collect();
                        let went: f64 = line.flows.iter().filter(|f| f.0 == t && f.2 == good).map(|f| f.3).sum();
                        println!(
                            "    {:<10} shelf {:>8.0} asked {:>8.0} sold {:>8.0} after {:>8.0} made {:>8.0} | line {:.4} by {} need {:.0} | ways: {} | the line brought: {} | sent {:.0}",
                            C.good_name[good],
                            inv0[(t, good)],
                            st.month_requests[(t, good)],
                            st.month_sold[(t, good)],
                            st.inv[(t, good)],
                            made,
                            line.price[k],
                            kind[line.set_by[k] as usize % 7],
                            line.need[k],
                            ways.iter().take(6).cloned().collect::<Vec<_>>().join("; "),
                            came.iter().take(6).cloned().collect::<Vec<_>>().join(", "),
                            went
                        );
                    }
                    for s in st.engel.meals.month.staple.iter().filter(|s| s.town == t) {
                        println!("    staple {}: stock {:.0} asked {:.0} arrived {:.0} sent {:.0}", C.good_name[s.good], s.stock, s.asked, s.arrived, s.sent);
                    }
                    for s in st.engel.meals.month.short.iter().filter(|s| s.town == t) {
                        println!("    SHORT group {} {:.0} people held {:.2} ordered {:.2} got {:.2} ate {:.2}", s.group, s.people, s.opening, s.ordered, s.delivered, s.eaten);
                    }
                }
                if turned {
                    g.turn();
                }
            }
        }
        Some("merchants") => {
            // the merchants' books year by year from a save: for `--town` and for all the
            // towns together, what they took in less what they paid out, their dividend,
            // their stock's worth and cash at the year's end, what they owe and may owe,
            // and the months a group went short of food
            let path = args.get(1).expect("a save");
            let years: usize = arg("--years").map_or(10, |s| s.parse().expect("a count of years"));
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let town = arg("--town");
            let pick = town.as_ref().map(|n| g.sim.st.town_name.iter().position(|x| x == n).expect("a town of that name"));
            let mut done = 0;
            let mut short = vec![0usize; g.sim.st.price.rows];
            while done < years {
                let turned = g.month().expect("a month");
                for s in &g.sim.st.engel.meals.month.short {
                    if s.town < short.len() && s.group == 0 {
                        short[s.town] += 1;
                    }
                }
                if !turned {
                    continue;
                }
                let year = g.sim.year;
                g.turn();
                done += 1;
                let st = &g.sim.st;
                let C = &g.sim.content;
                let towns: Vec<usize> = (0..st.price.rows).filter(|&t| st.town_active[t]).collect();
                let fig = |t: usize, name: &str| -> f64 {
                    isostate_core::accounts::town_books(st, C, t, None).and_then(|b| b.figures.iter().find(|f| f.0 == name).map(|f| f.1)).unwrap_or(f64::NAN)
                };
                let owed = |t: usize| isostate_core::money::owed(st, isostate_core::money::Holder::Merchants(t));
                let limit = |t: usize| isostate_core::money::limit(st, C, isostate_core::money::Holder::Merchants(t));
                let row = |name: &str, ts: &[usize]| {
                    let sum = |f: &str| ts.iter().map(|&t| fig(t, f)).filter(|v| v.is_finite()).sum::<f64>();
                    println!(
                        "{year} {name}: people {:.0}, households and owners spent {:.0}, merchants' net {:.0}, their dividend {:.0}, stock {:.0}, cash {:.0}, owed {:.0}, may owe {:.0}, months the hands went short {}",
                        ts.iter().map(|&t| st.pop[t]).sum::<f64>(),
                        sum("spend_households") + sum("spend_landlords"),
                        sum("merchants_net"),
                        sum("div_merchants"),
                        sum("stock_value"),
                        ts.iter().map(|&t| st.merch_cash[t]).sum::<f64>(),
                        ts.iter().map(|&t| owed(t)).sum::<f64>(),
                        ts.iter().map(|&t| limit(t)).sum::<f64>(),
                        ts.iter().map(|&t| short[t]).sum::<usize>()
                    );
                };
                row("all towns", &towns);
                if let Some(t) = pick {
                    row(&st.town_name[t], &[t]);
                }
                // the towns that owe most against what they may
                let mut worst: Vec<(f64, usize)> = towns.iter().map(|&t| (owed(t) / limit(t).max(1e-9), t)).filter(|x| owed(x.1) > 0.0).collect();
                worst.sort_by(|a, b| b.0.total_cmp(&a.0));
                println!("    owing most of what they may: {}", worst.iter().take(6).map(|&(r, t)| format!("{} {:.2} ({:.0}, short {})", st.town_name[t], r, owed(t), short[t])).collect::<Vec<_>>().join("; "));
                short.iter_mut().for_each(|x| *x = 0);
            }
        }
        Some("rents") => {
            // what the buyers pay over what their goods cost to make: a month played from a
            // save, and for the goods the line prices, every load the line gave, at the
            // price of the town that took it and at what its way's unit cost delivered
            // there, the works' loads and the hands' apart; then which way set the price,
            // by the value sold at it; the price of a month at home beside its floor; and
            // the goods that sold most, each with its works' cost over its price
            let path = args.get(1).expect("a save");
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            // (`--skip N`: N years played first)
            for _ in 0..arg("--skip").map_or(0, |s| s.parse::<usize>().expect("a count of years")) {
                g.year().expect("a year");
                g.turn();
            }
            g.month().expect("a month");
            let st = &g.sim.st;
            let C = &g.sim.content;
            let line = &st.line;
            let (T, G) = (line.towns, line.goods);
            // (works, hand): value at the price, value at the delivered cost, value at the dearest cost any load of the good cost there
            let mut by = [(0.0f64, 0.0f64); 2];
            let mut set = [0.0f64; 7];
            let mut rows: Vec<(f64, String)> = Vec::new();
            // the share of the works' sales by how far the price stands over the load's cost
            let mut over = [0.0f64; 5];
            for gd in 0..G {
                if !line.made[gd] {
                    continue;
                }
                let (mut val, mut cost, mut hand) = (0.0, 0.0, 0.0);
                for &(w, t, load, d) in &line.takes[gd] {
                    let p = line.price[t * G + gd];
                    if !(p.is_finite() && p > 0.0 && load > 0.0 && d.is_finite()) {
                        continue;
                    }
                    set[(line.set_by[t * G + gd] as usize).min(6)] += p * load;
                    match line.ways[gd][w].from {
                        isostate_core::line::From::Works(_) => {
                            by[0].0 += p * load;
                            by[0].1 += d * load;
                            val += p * load;
                            cost += d * load;
                            let r = p / d;
                            over[if r < 1.05 { 0 } else if r < 1.25 { 1 } else if r < 2.0 { 2 } else if r < 5.0 { 3 } else { 4 }] += p * load;
                        }
                        isostate_core::line::From::Hand => {
                            by[1].0 += p * load;
                            by[1].1 += d * load;
                            hand += p * load;
                        }
                        _ => {}
                    }
                }
                if val + hand > 0.0 {
                    rows.push((val + hand, format!("    {:<26} {:>12.0} sold, {:.3} of it by hand; the works' loads cost {:.3} of their price", C.good_name[gd], val + hand, hand / (val + hand), if val > 0.0 { cost / val } else { f64::NAN })));
                }
            }
            let all = by[0].0 + by[1].0;
            println!("{path}: {:.0} people, {} works; the line sold {:.0} of made goods in the month", people(&g), works(&g), all);
            println!("  the works' loads: {:.0} at the price, {:.0} at their cost delivered ({:.3} of the price)", by[0].0, by[0].1, by[0].1 / by[0].0.max(1e-9));
            println!("  the hands' loads: {:.0} at the price ({:.3} of all sold), {:.0} at their cost", by[1].0, by[1].0 / all.max(1e-9), by[1].1);
            let w = by[0].0.max(1e-9);
            println!("  of the works' sales, the price over the load's cost: under 1.05 {:.3}, to 1.25 {:.3}, to 2 {:.3}, to 5 {:.3}, over 5 {:.3}", over[0] / w, over[1] / w, over[2] / w, over[3] / w, over[4] / w);
            let s: f64 = set.iter().sum::<f64>().max(1e-9);
            println!("  the price set by: no way {:.3}, a works {:.3}, brought {:.3}, the hand {:.3}, the buyers between two ways {:.3}, a works to be built {:.3}, the shelf {:.3}", set[0] / s, set[1] / s, set[2] / s, set[3] / s, set[4] / s, set[5] / s, set[6] / s);
            let towns: Vec<usize> = (0..T.min(st.T_max)).filter(|&t| st.town_active[t] && line.home.get(t).is_some_and(|h| *h > 0.0)).collect();
            let (mut asked, mut there, mut at_floor) = (0.0, 0.0, 0usize);
            let mut ratio: Vec<f64> = Vec::new();
            for &t in &towns {
                asked += line.home_asked[t];
                there += line.home[t];
                let r = line.home_price[t] / line.home_floor[t].max(1e-12);
                if r < 1.001 {
                    at_floor += 1;
                }
                ratio.push(line.home_price[t] / st.wage[t].max(1e-12));
            }
            ratio.sort_by(|a, b| a.total_cmp(b));
            if args.iter().any(|a| a == "--towns") {
                for &t in &towns {
                    println!("    town {t}: {:.0} people, wage {:.3}, a month at home {:.3} (floor {:.3}), {:.0} months asked of {:.0}", st.pop[t], st.wage[t], line.home_price[t], line.home_floor[t], line.home_asked[t], line.home[t]);
                }
            }
            println!(
                "  home: {:.0} months asked of {:.0} there are ({:.3}); a month at home's price at its floor in {} of {} towns; over the town's wage: least {:.3}, median {:.3}, most {:.3}",
                asked,
                there,
                asked / there.max(1e-9),
                at_floor,
                towns.len(),
                ratio.first().copied().unwrap_or(f64::NAN),
                ratio.get(ratio.len() / 2).copied().unwrap_or(f64::NAN),
                ratio.last().copied().unwrap_or(f64::NAN)
            );
            rows.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, r) in rows.iter().take(arg("--top").map_or(25, |s| s.parse().expect("a count"))) {
                println!("{r}");
            }
        }
        Some("way") => {
            // one good in one town after a month played from a save: its price and what
            // set it, a unit by hand, every way the line had for it that gave the town a
            // load or stands in it, the works of the good standing there, and what a plan
            // of each method that makes it would read on its best site
            let path = args.get(1).expect("a save");
            let name = arg("--good").expect("--good NAME");
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            for _ in 0..arg("--skip").map_or(0, |s| s.parse::<usize>().expect("a count of years")) {
                g.year().expect("a year");
                g.turn();
            }
            g.month().expect("a month");
            let mut rng = g.sim.rngs.firms.clone();
            let st = &g.sim.st;
            let C = &g.sim.content;
            let P = &g.sim.params;
            let line = &st.line;
            let G = line.goods;
            let gd = C.good_name.iter().position(|n| *n == name).expect("a good of that name");
            let t: usize = arg("--town").map_or_else(|| (0..st.T_max).filter(|&t| st.town_active[t]).max_by(|&a, &b| st.pop[a].total_cmp(&st.pop[b])).expect("a town"), |s| s.parse().expect("a town"));
            let k = t * G + gd;
            println!(
                "{name} in town {t} ({:.0} people, wage {:.3}): price {:.4} set by {}, {:.1} asked of the makers; a unit by hand {:.4}, the hand asked for {:.1}; a month at home {:.3} (floor {:.3}), {:.0} months asked of {:.0}",
                st.pop[t], st.wage[t], line.price[k], line.set_by[k], line.need[k], line.hand_cost[k], line.hand[k], line.home_price[t], line.home_floor[t], line.home_asked[t], line.home[t]
            );
            if let Some(h) = isostate_core::line::hand_of(C, gd) {
                println!("  by hand: takes {}", h.inputs.iter().map(|&(i, q)| format!("{} {:.4} at {:.4}", C.good_name[i], q, st.price[(t, i)])).collect::<Vec<_>>().join(", "));
            }
            let mut here = vec![0.0; line.ways[gd].len()];
            for &(w, to, load, _) in &line.takes[gd] {
                if to == t {
                    here[w] += load;
                }
            }
            let mut rows: Vec<usize> = (0..line.ways[gd].len()).filter(|&w| line.ways[gd][w].town == t || here[w] > 0.0).collect();
            rows.sort_by(|&a, &b| line.ways[gd][a].cost.total_cmp(&line.ways[gd][b].cost));
            println!("  {} ways stand in the town or gave it a load ({} of the good in all):", rows.len(), line.ways[gd].len());
            for &w in rows.iter().take(arg("--show").map_or(24, |s| s.parse().expect("a count"))) {
                let way = &line.ways[gd][w];
                let what = match way.from {
                    isostate_core::line::From::Works(f) => format!("works {f} ({}, K {:.2}, {:.2} hands, skill {:.3})", C.method_name[st.method(f)], st.f_K[f], st.f_labor[f], st.f_prod[f]),
                    isostate_core::line::From::Hand => "the hand".to_string(),
                    other => format!("{other:?}"),
                };
                println!("    town {:>2} cost {:>10.4} can give {:>10.2}, gave {:>10.2} in all, {:>10.2} here: {what}", way.town, way.cost, way.cap, line.gives[gd][w], here[w]);
            }
            // what a plan reads there: the ways at their plant, what is on order, and the
            // buyers at a few prices, by part
            {
                let mut ways = line.plan_reads_ways(t, gd);
                ways.sort_by(|a, b| a.0.total_cmp(&b.0));
                let orders = line.orders_at(t, gd);
                let own: f64 = line.ways[gd].iter().filter(|w| w.town == t && matches!(w.from, isostate_core::line::From::Works(_))).map(|w| w.cap).sum();
                let plant: f64 = line.ways[gd].iter().filter(|w| w.town == t).filter_map(|w| match w.from { isostate_core::line::From::Works(f) => Some(line.plant[f].max(w.cap)), _ => None }).sum();
                println!("  a plan reads: the town's works can give {own:.1} this month and {plant:.1} at their plant; {} loads on order, {:.1} a month in all; brought {:.1}", orders.len(), orders.iter().map(|o| o.1).sum::<f64>(), line.brought[k].iter().map(|b| b.1).sum::<f64>());
                let mut o = orders.clone();
                o.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (c, q) in o.iter().take(12) {
                    println!("    on order: cost {c:>10.4}, {q:>10.2} a month");
                }
                let mut at: Vec<f64> = ways.iter().map(|w| w.0).chain(o.iter().map(|x| x.0)).filter(|c| c.is_finite()).collect();
                at.push(line.price[k]);
                at.sort_by(|a, b| a.total_cmp(b));
                at.dedup_by(|a, b| (*a - *b).abs() < 1e-9 * b.abs());
                let n = at.len();
                let pick: Vec<f64> = if n <= 8 { at.clone() } else { (0..8).map(|i| at[i * (n - 1) / 7]).collect() };
                for x in pick {
                    let (fixed, hh, sent) = line.plan_reads(t, gd, x);
                    let below: f64 = ways.iter().chain(o.iter()).filter(|w| w.0 <= x).map(|w| w.1).sum();
                    println!("    at {x:>10.4}: the year's asks that do not read the price {fixed:>12.1}, households {hh:>12.1}, sent away {sent:>12.1}; the ways and orders at or under it give {below:>12.1}");
                }
            }
            let hurdle = isostate_core::plans::hurdle(P);
            println!("  plans (the rate to beat {hurdle:.3}; the town's purses hold {:.0}):", isostate_core::firms::town_pool(st, P, t));
            for m in (0..C.M).filter(|&m| C.method_makes(m, gd)) {
                let know = st.know[(t, m)];
                let source = isostate_core::prices::can_source(st, C, t, m);
                let K = isostate_core::works::entry_K(st, C, P, t, m);
                let cells = isostate_core::firms::candidate_cells(st, C, P, t, m, &mut rng);
                let n = cells.len();
                let cells = isostate_core::works::sites_with_room(st, C, P, t, m, K, cells);
                let mut said = format!("    {:<44} known {:.3}, sources {}, sites {} of {}, K {:.3}, land's share {:.3}", C.method_name[m], know, source, cells.len(), n, K, isostate_core::line::land_share_of(st, C, t, m));
                if !cells.is_empty() && know > 0.0 {
                    // (the prices and wages a site is judged at: last year's means, as `firms::site_prices`)
                    let pbar = if st.pbar.rows > 0 { &st.pbar } else { &st.price };
                    let wbar: &[f64] = if st.wbar.is_empty() { &st.wage } else { &st.wbar };
                    let ev = isostate_core::firms::evaluate_sites(st, C, P, t, m, &cells, K, pbar, wbar);
                    let j = (0..cells.len()).max_by(|&a, &b| ev.roi[a].total_cmp(&ev.roi[b])).unwrap();
                    said += &format!(
                        "; best site returns {:.3}: a unit costs {:.4} at the market (goods {:.4}, heat {:.4}, hands {:.4} a unit of capacity; {:.3} hands), leaves the price at {:.4}, sells {:.3} of its capacity; plant {:.2}, rent {:.3}",
                        ev.roi[j], ev.cost[j], ev.in_cost[j], ev.heat_cost[j], ev.labor_cost[j], K * ev.l[j], ev.price[j], ev.used[j], ev.cap_cost, ev.rent_bid[j]
                    );
                }
                println!("{said}");
            }
        }
        Some("records") => {
            // speed records SAVE [--top N]: the works' table as a save has it: how many
            // records stand and how many shops they are, the counted trades' and the
            // named apart; how many pairs of a town and a trade, and how many grounds a
            // pair stands on; how many have hands; when they were founded; and the
            // trades with most records. (What every part of a month costs by.)
            let path = args.get(1).expect("a save");
            let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let st = &g.sim.st;
            let C = &g.sim.content;
            let P = &g.sim.params;
            let top: usize = arg("--top").map_or(16, |s| s.parse().expect("a count"));
            let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
            let year = g.sim.year;
            let (mut counted, mut shops, mut named) = (0usize, 0.0f64, 0usize);
            let mut pairs: std::collections::BTreeMap<(usize, usize), (usize, f64, f64, f64)> = Default::default();
            // by trade: records, shops, capacity, hands, records without a hundredth of a hand
            let mut by_m: std::collections::BTreeMap<usize, (usize, f64, f64, f64, usize)> = Default::default();
            let mut hands = [0usize; 4];
            let mut born = [0usize; 5];
            let mut idle = [0usize; 4];
            let mut labor = 0.0;
            for &f in &alive {
                let m = st.method(f);
                if isostate_core::works::is_counted(st, C, P, f) {
                    counted += 1;
                    shops += st.shops(f);
                } else {
                    named += 1;
                }
                let l = st.f_labor[f].max(0.0);
                labor += l;
                hands[if l < 0.01 { 0 } else if l < 1.0 { 1 } else if l < 10.0 { 2 } else { 3 }] += 1;
                let age = year - st.f_born[f];
                born[if age <= 1 { 0 } else if age <= 3 { 1 } else if age <= 10 { 2 } else if age <= 30 { 3 } else { 4 }] += 1;
                idle[(st.f_loss_years[f].max(0) as usize).min(3)] += 1;
                let e = pairs.entry((st.f_town[f], m)).or_default();
                e.0 += 1;
                e.1 += st.f_K[f];
                e.2 += l;
                e.3 += st.shops(f);
                let e = by_m.entry(m).or_default();
                e.0 += 1;
                e.1 += st.shops(f);
                e.2 += st.f_K[f];
                e.3 += l;
                if l < 0.01 {
                    e.4 += 1;
                }
            }
            let towns = (0..st.T_max).filter(|&t| st.town_active[t]).count();
            println!("{year}: {} records stand in {towns} towns with {labor:.0} hands: {counted} of counted trades (standing for {shops:.0} shops) and {named} named", alive.len());
            let most = pairs.values().map(|v| v.0).max().unwrap_or(0);
            let over = [1usize, 2, 5, 10, 20].map(|n| pairs.values().filter(|v| v.0 >= n).count());
            println!("  pairs of a town and a trade: {} of {} trades; records a pair: mean {:.1}, most {most}; pairs with 2 or more {}, 5 or more {}, 10 or more {}, 20 or more {}", pairs.len(), by_m.len(), alive.len() as f64 / pairs.len().max(1) as f64, over[1], over[2], over[3], over[4]);
            println!("  hands: {} records under a hundredth of a hand, {} under one, {} under ten, {} of ten or more", hands[0], hands[1], hands[2], hands[3]);
            println!("  founded: {} in the last year, {} two or three years ago, {} within ten, {} within thirty, {} older", born[0], born[1], born[2], born[3], born[4]);
            println!("  years of loss on the books (`f_loss_years`): none {}, one {}, two {}, three or more {}", idle[0], idle[1], idle[2], idle[3]);
            let mut rows: Vec<(usize, usize)> = by_m.iter().map(|(&m, v)| (v.0, m)).collect();
            rows.sort_by(|a, b| b.cmp(a));
            for &(n, m) in rows.iter().take(top) {
                let v = by_m[&m];
                let in_towns = pairs.keys().filter(|k| k.1 == m).count();
                println!("    {:<40} {n:>6} records in {in_towns:>2} towns ({:.0} shops), capacity {:.0}, hands {:.1}, {} without hands; least size {:.1} hands{}", C.method_name[m], v.1, v.2, v.3, v.4, isostate_core::works::least_hands(C, m), if isostate_core::works::counted(C, P, m) { ", counted" } else { "" });
            }
        }
        Some("years") => {
            // speed years --seed S --start START --end YEAR: a history played as the report
            // plays it (`report::play`), a line a year when it is done: the clock's seconds
            // and the processor's on its own thread, the people, the share in towns, the
            // shops of works, the months somebody somewhere went hungry, the hands on the
            // land and the months of grain a month's wage buys; then the decades: the
            // middle year's seconds, and the hungry months added up
            let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
            let start = arg("--start").unwrap_or_else(|| "half".into());
            let end: i64 = arg("--end").map_or(1900, |s| s.parse().expect("a year"));
            let h = isostate_core::report::play(seed, &start, Some(end));
            for y in &h.years {
                println!(
                    "{} clock {:.2} cpu {:.2} people {:.0} towns {:.1}% shops {:.0} hungry {:.0} land {:.1}% wage/grain {:.2} goods {:.0} living {:.2}",
                    y.year,
                    y.clock_seconds.unwrap_or(f64::NAN),
                    y.cpu_seconds.unwrap_or(f64::NAN),
                    y.v[0],
                    100.0 * y.v[1],
                    y.v[6],
                    y.v[7],
                    100.0 * y.v[17],
                    y.v[12],
                    y.v[5],
                    y.v[11]
                );
            }
            match &h.stopped {
                Some(e) => println!("STOPPED: {e}"),
                None => println!("the money check held every month"),
            }
            let middle = |mut v: Vec<f64>| -> f64 {
                v.retain(|x| x.is_finite());
                v.sort_by(|a, b| a.total_cmp(b));
                v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
            };
            let first = h.years.first().map_or(1750, |y| y.year);
            let mut lo = first - first.rem_euclid(10);
            while h.years.iter().any(|y| y.year >= lo) {
                let ys: Vec<&isostate_core::report::Year> = h.years.iter().filter(|y| y.year >= lo && y.year < lo + 10).collect();
                if !ys.is_empty() {
                    println!(
                        "decade {lo}: processor {:.2} s a year at the middle, most {:.2}; clock {:.2}, most {:.2}; hungry months {:.0}",
                        middle(ys.iter().map(|y| y.cpu_seconds.unwrap_or(f64::NAN)).collect()),
                        ys.iter().filter_map(|y| y.cpu_seconds).fold(0.0, f64::max),
                        middle(ys.iter().map(|y| y.clock_seconds.unwrap_or(f64::NAN)).collect()),
                        ys.iter().filter_map(|y| y.clock_seconds).fold(0.0, f64::max),
                        ys.iter().map(|y| y.v[7]).sum::<f64>()
                    );
                }
                lo += 10;
            }
        }
        Some("makers") => {
            // speed makers SAVE: the goods that have a price in the save (`State::priced`, as
            // its last month left it) and none by the rule as it is built here
            // (`prices::priced`: a maker is one that can get what it needs), and the works
            // standing that make them or need them: how many, their hands, their plant on
            // order. Read on a save made before the rule, it counts the works the rule
            // would not have founded
            let path = args.get(1).expect("a save");
            let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let (st, C) = (&g.sim.st, &g.sim.content);
            let (T, G) = (st.price.rows, C.G);
            let now = isostate_core::prices::priced(st, C);
            let any = |v: &[bool], k: usize| (0..T).any(|t| st.town_active[t] && v.get(t * G + k).copied().unwrap_or(false));
            let lost: Vec<usize> = (0..G).filter(|&k| any(&st.priced, k) && !any(&now, k)).collect();
            println!("{}: {} goods have a price somewhere in the save, {} by the rule here; {} lose theirs:", g.last_year() + 1, (0..G).filter(|&k| any(&st.priced, k)).count(), (0..G).filter(|&k| any(&now, k)).count(), lost.len());
            let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
            let (mut makers, mut users) = (vec![false; alive.len()], vec![false; alive.len()]);
            for &k in &lost {
                let mut make = (0usize, 0.0f64, 0.0f64);
                let mut need = (0usize, 0.0f64, 0.0f64);
                for (i, &f) in alive.iter().enumerate() {
                    let m = st.method(f);
                    if C.method_outputs[m].iter().any(|o| o.0 == k) {
                        make = (make.0 + 1, make.1 + st.f_labor[f], make.2 + st.f_order_K[f]);
                        makers[i] = true;
                    }
                    if C.m_in[(m, k)] > 0.0 || C.m_cap[(m, k)] > 0.0 {
                        need = (need.0 + 1, need.1 + st.f_labor[f], need.2 + st.f_order_K[f]);
                        users[i] = true;
                    }
                }
                println!("  {:<34} held {:>10.1}; made by {:>5} works with {:>8.1} hands; needed by {:>5} works with {:>9.1} hands", C.good_name[k], (0..T).map(|t| st.inv[(t, k)]).sum::<f64>(), make.0, make.1, need.0, need.1);
            }
            let hit: Vec<usize> = (0..alive.len()).filter(|&i| makers[i] || users[i]).collect();
            let hands: f64 = hit.iter().map(|&i| st.f_labor[alive[i]]).sum();
            let all: f64 = alive.iter().map(|&f| st.f_labor[f]).sum();
            println!("works that make or need a good with no maker: {} of {} standing, with {:.0} of {:.0} hands; {} of them hold under a hundredth of a hand", hit.len(), alive.len(), hands, all, hit.iter().filter(|&&i| st.f_labor[alive[i]] < 0.01).count());
            let idle = alive.iter().filter(|&&f| st.f_labor[f] < 0.01).count();
            println!("works under a hundredth of a hand, all: {idle}");
        }
        Some("gluts") => {
            // speed gluts SAVE: the shelves of what the land grows, from a save as it stands
            // (22 December 2026: a glut does not shed the land's hands). For each such good:
            // the towns that hold it, those holding over one and over three years of what
            // they sell and send in a month (`st.outflow`), the island's shelf over its
            // month's outflow, the worth of what is held past a year's outflow, and the
            // towns with the longest shelves; then the towns whose merchants owe more than
            // they may
            let path = args.get(1).expect("a save");
            let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let st = &g.sim.st;
            let C = &g.sim.content;
            let towns: Vec<usize> = (0..st.price.rows).filter(|&t| st.town_active[t]).collect();
            let land = isostate_core::line::land_goods(C);
            println!("{}: {} towns, {:.0} people", g.sim.year, towns.len(), towns.iter().map(|&t| st.pop[t]).sum::<f64>());
            for k in (0..C.G).filter(|&k| land[k]) {
                let (mut held, mut sold, mut past, mut worth) = (0.0, 0.0, 0.0, 0.0);
                let (mut n, mut n1, mut n3) = (0usize, 0usize, 0usize);
                let mut long: Vec<(f64, usize)> = Vec::new();
                for &t in &towns {
                    let (inv, out) = (st.inv[(t, k)].max(0.0), st.outflow[(t, k)].max(0.0));
                    if !(inv > 0.0) {
                        continue;
                    }
                    n += 1;
                    held += inv;
                    sold += out;
                    worth += inv * st.price[(t, k)];
                    let months = inv / out.max(1e-9);
                    if months > 12.0 {
                        n1 += 1;
                        past += (inv - 12.0 * out) * st.price[(t, k)];
                    }
                    if months > 36.0 {
                        n3 += 1;
                    }
                    long.push((months, t));
                }
                long.sort_by(|a, b| b.0.total_cmp(&a.0));
                println!(
                    "  {:<12} held in {n} towns, over a year's outflow in {n1}, over three years' in {n3}; the island's shelf {:.1} months of its outflow, worth {:.0}, of which past a year's {:.0}; longest: {}",
                    C.good_name[k],
                    held / sold.max(1e-9),
                    worth,
                    past,
                    long.iter().take(4).map(|&(m, t)| format!("{} {:.0} months ({:.0} held)", st.town_name[t], m, st.inv[(t, k)])).collect::<Vec<_>>().join("; ")
                );
            }
            let owed = |t: usize| isostate_core::money::owed(st, isostate_core::money::Holder::Merchants(t));
            let limit = |t: usize| isostate_core::money::limit(st, C, isostate_core::money::Holder::Merchants(t));
            let mut over: Vec<(f64, usize)> = towns.iter().map(|&t| (owed(t) / limit(t).max(1e-9), t)).filter(|x| x.0 > 1.0 && owed(x.1) > 0.0).collect();
            over.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!(
                "  merchants: all owe {:.0} and may owe {:.0}; owing more than they may: {}",
                towns.iter().map(|&t| owed(t).max(0.0)).sum::<f64>(),
                towns.iter().map(|&t| limit(t)).sum::<f64>(),
                if over.is_empty() { "none".to_string() } else { over.iter().take(6).map(|&(r, t)| format!("{} {:.1} times ({:.0}, {:.0} people)", st.town_name[t], r, owed(t), st.pop[t])).collect::<Vec<_>>().join("; ") }
            );
        }
        Some("series") => {
            // speed series SAVE [--like TEXT] [--names a,b,c --at 1800,1850]: the monthly
            // series a save carries from its first year. With no names, their list (those
            // whose name holds TEXT); with names, each one's mean over the years asked,
            // a year a column
            let path = args.get(1).expect("a save");
            let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            let s = &g.sim.st.series;
            let y0 = g.sim.content.start_year;
            match arg("--names") {
                None => {
                    let like = arg("--like").unwrap_or_default();
                    for (i, n) in s.names.iter().enumerate().filter(|(_, n)| n.contains(&like)) {
                        println!("{n}\t{}\t{}\t{}", s.meta[i].label, s.meta[i].group, s.meta[i].unit);
                    }
                }
                Some(names) => {
                    let at: Vec<i64> = arg("--at").unwrap_or_else(|| "1800,1850,1900,1950".into()).split(',').map(|y| y.parse().expect("a year")).collect();
                    println!("{:<34}{}", "series", at.iter().map(|y| format!("{y:>12}")).collect::<String>());
                    for n in names.split(',') {
                        let Some(&k) = s.index.get(n) else {
                            println!("{n:<34} (no such series)");
                            continue;
                        };
                        let row: String = at.iter().map(|&y| format!("{:>12.4}", isostate_core::observer::annual(&s.data[k], y0, y))).collect();
                        println!("{n:<34}{row}");
                    }
                }
            }
        }
        Some("shape") => {
            // speed shape: the fingerprint of what a game is kept as, beside the one
            // `state_file::SHAPE` holds: after a merge that changes what a save keeps,
            // the number to set there without waiting for the tests to say it
            let now = isostate_core::state_file::fingerprint::<isostate_core::save::Game>();
            println!("layout {}, fingerprint {now:#018x}, state_file::SHAPE {:#018x}{}", isostate_core::state_file::LAYOUT, isostate_core::state_file::SHAPE, if now == isostate_core::state_file::SHAPE { "" } else { " (differs)" });
        }
        Some("money") => {
            // history's ruler for money (the turn's bar, 21 December 2026): a save played on
            // with every purse times `--times` (2: doubled), or with the issue of money at
            // `--growth` a year (0: none), to set beside the same save played as it is. Every
            // `--every` years: the people, the money, the wage, the cost of living's anchor,
            // every priced town-good's price beside what it was when the save opened (the
            // median of the ratios), the staple, the merchants' debt and the hungry months
            let path = args.get(1).expect("a save");
            let years: usize = arg("--years").map_or(50, |s| s.parse().expect("a count of years"));
            let every: usize = arg("--every").map_or(5, |s| s.parse().expect("a count of years"));
            let times: f64 = arg("--times").map_or(1.0, |s| s.parse().expect("a number"));
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            if let Some(x) = arg("--growth") {
                g.sim.params.money.growth = x.parse().expect("a rate a year");
            }
            if times != 1.0 {
                let st = &mut g.sim.st;
                let before = isostate_core::econ::money_total(st);
                for v in [&mut st.hh_cash, &mut st.lord_cash, &mut st.merch_cash, &mut st.f_cash, &mut st.hh_income, &mut st.lord_income, &mut st.tasks.cart_till] {
                    v.iter_mut().for_each(|x| *x *= times);
                }
                st.fund_cash *= times;
                st.purse.treasury *= times;
                st.projects.iter_mut().for_each(|p| p.cash *= times);
                // (the hand's account of money, as an edit keeps it: the month's check reads it)
                st.by_hand.money += isostate_core::econ::money_total(st) - before;
            }
            let wage = |st: &isostate_core::state::State| {
                let (mut w, mut n) = (0.0, 0.0);
                for t in (0..st.price.rows).filter(|&t| st.town_active[t]) {
                    w += st.wage[t] * st.pop[t];
                    n += st.pop[t];
                }
                w / n.max(1e-9)
            };
            let price0 = g.sim.st.price.clone();
            let priced0 = g.sim.st.priced.clone();
            let wage0 = wage(&g.sim.st);
            let grain = g.sim.content.gi("grain");
            println!("{}: every purse times {times}, the issue {} a year; money {:.0}, wage {:.3}", path, g.sim.params.money.growth, isostate_core::econ::money_total(&g.sim.st), wage0);
            let (mut done, mut hungry) = (0usize, 0usize);
            while done < years {
                let turned = g.month().unwrap_or_else(|e| panic!("{}: {e}", g.last_year()));
                hungry += g.sim.st.engel.meals.month.short.iter().filter(|s| s.group == 0).count();
                if !turned {
                    continue;
                }
                let year = g.sim.year;
                g.turn();
                done += 1;
                if done % every != 0 && done != years {
                    continue;
                }
                let st = &g.sim.st;
                let P = &g.sim.params;
                let G = g.sim.content.G;
                let towns: Vec<usize> = (0..st.price.rows).filter(|&t| st.town_active[t]).collect();
                let mut ratios: Vec<f64> = Vec::new();
                for &t in &towns {
                    for k in 0..G {
                        let i = t * G + k;
                        if priced0.get(i).copied().unwrap_or(false) && st.priced.get(i).copied().unwrap_or(false) && price0[(t, k)] > 0.0 && st.price[(t, k)] > 0.0 {
                            ratios.push(st.price[(t, k)] / price0[(t, k)]);
                        }
                    }
                }
                ratios.sort_by(|a, b| a.total_cmp(b));
                let q = |x: f64| if ratios.is_empty() { f64::NAN } else { ratios[((ratios.len() - 1) as f64 * x) as usize] };
                let owed: f64 = towns.iter().map(|&t| isostate_core::money::owed(st, isostate_core::money::Holder::Merchants(t))).sum();
                let money = isostate_core::econ::money_total(st);
                let (mut gp, mut gn) = (0.0, 0.0);
                for &t in &towns {
                    gp += st.price[(t, grain)] * st.pop[t];
                    gn += st.pop[t];
                }
                println!(
                    "{year}: people {:.0}, money {:.0}, wage {:.3} ({:.2} of the opening), anchor {:.3}, prices over the opening: tenth {:.2}, median {:.2}, ninth tenth {:.2} (of {}), grain {:.3}, merchants owe {:.1}% of the money, months the hands went short {hungry}, works {}",
                    people(&g),
                    money,
                    wage(st),
                    wage(st) / wage0,
                    isostate_core::longrun::anchor(st, P),
                    q(0.1),
                    q(0.5),
                    q(0.9),
                    ratios.len(),
                    gp / gn.max(1e-9),
                    100.0 * owed / money.max(1e-9),
                    works(&g)
                );
                hungry = 0;
            }
        }
        Some("orders") => {
            // the plant on order, by good: how much the works wait for (at the town's prices),
            // what they asked of it in a month (a twelfth of what is to come) and what came
            let path = args.get(1).expect("a save");
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            for _ in 0..arg("--skip").map_or(0, |s| s.parse::<usize>().expect("a count of years")) {
                g.year().expect("a year");
                g.turn();
            }
            g.month().expect("a month");
            let G = g.sim.content.G;
            let due = |g: &Game| -> (Vec<f64>, Vec<f64>) {
                let st = &g.sim.st;
                let (mut q, mut v) = (vec![0.0; G], vec![0.0; G]);
                for f in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_order_K[f] > 0.0) {
                    let t = st.f_town[f];
                    for (k, &x) in st.f_order.row(f).iter().enumerate() {
                        q[k] += x;
                        v[k] += x * st.price[(t, k)];
                    }
                }
                (q, v)
            };
            let (before, worth) = due(&g);
            let fresh: Vec<usize> = (0..g.sim.st.F_count).filter(|&f| g.sim.st.f_alive[f]).collect();
            g.month().expect("a month");
            let (after, _) = due(&g);
            let _ = fresh;
            let C = &g.sim.content;
            let st = &g.sim.st;
            let mut rows: Vec<(f64, usize)> = (0..G).filter(|&k| worth[k] > 0.0).map(|k| (worth[k], k)).collect();
            rows.sort_by(|a, b| b.0.total_cmp(&a.0));
            let all: f64 = worth.iter().sum();
            println!("plant on order worth {:.0} in all, in {} goods; a month's sales of goods {:.0}", all, rows.len(), st.m_trade_value);
            for &(w, k) in rows.iter().take(14) {
                // (orders added in the month make `after` larger: a floor on what came)
                let came = (before[k] - after[k]).max(0.0);
                let kinds: Vec<u8> = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| st.line.set_by.get(t * G + k).copied().unwrap_or(0)).collect();
                let count = |x: u8| kinds.iter().filter(|&&y| y == x).count();
                println!(
                    "  {:>14}: worth {:>9.0} ({:.3} of all), {:.1} units to come; of a twelfth asked, at least {:.2} came in the month; towns by what set its price: works {} brought {} hand {} buyers {} to build {} shelf {} none {}",
                    C.good_name[k],
                    w,
                    w / all,
                    before[k],
                    came / (before[k] / 12.0).max(1e-12),
                    count(1),
                    count(2),
                    count(3),
                    count(4),
                    count(5),
                    count(6),
                    count(0)
                );
            }
        }
        Some("churn") => {
            // a year from a save, by the works: how many stood, were founded and closed, how
            // many of those standing a year grew, kept their size or shrank, and the hands
            // at full run (capacity times the hands a unit) each of those groups held
            let path = args.get(1).expect("a save");
            let years: usize = arg("--years").map_or(1, |s| s.parse().expect("a count of years"));
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
            for _ in 0..years {
                let hands_of = |g: &Game, f: usize| {
                    let (st, C) = (&g.sim.st, &g.sim.content);
                    st.f_K[f] * C.m_labor[st.method(f)]
                };
                let before: Vec<(bool, f64)> = (0..g.sim.st.f_alive.len()).map(|f| (g.sim.st.f_alive[f], if g.sim.st.f_alive[f] { hands_of(&g, f) } else { 0.0 })).collect();
                loop {
                    if g.month().expect("a month") {
                        break;
                    }
                }
                let st = &g.sim.st;
                let n = st.f_alive.len();
                let (mut grew, mut same, mut shrank, mut closed, mut new) = ((0usize, 0.0f64, 0.0f64), (0usize, 0.0f64, 0.0f64), (0usize, 0.0f64, 0.0f64), (0usize, 0.0f64), (0usize, 0.0f64));
                for f in 0..n {
                    let was = before.get(f).copied().unwrap_or((false, 0.0));
                    let now = if st.f_alive[f] { hands_of(&g, f) } else { 0.0 };
                    match (was.0, st.f_alive[f]) {
                        (true, true) if now > was.1 * 1.001 => grew = (grew.0 + 1, grew.1 + was.1, grew.2 + now),
                        (true, true) if now < was.1 * 0.999 => shrank = (shrank.0 + 1, shrank.1 + was.1, shrank.2 + now),
                        (true, true) => same = (same.0 + 1, same.1 + was.1, same.2 + now),
                        (true, false) => closed = (closed.0 + 1, closed.1 + was.1),
                        (false, true) => new = (new.0 + 1, new.1 + now),
                        _ => {}
                    }
                }
                println!(
                    "{}: grew {} works ({:.0} to {:.0} hands at full run), kept {} ({:.0}), shrank {} ({:.0} to {:.0}), closed {} ({:.0}), founded {} ({:.0}); {} stand",
                    g.sim.year, grew.0, grew.1, grew.2, same.0, same.1, shrank.0, shrank.1, shrank.2, closed.0, closed.1, new.0, new.1, works(&g)
                );
                g.turn();
            }
        }
        Some("play") => {
            let path = std::path::PathBuf::from(args.get(1).expect("a save"));
            let years: i64 = arg("--years").map_or(1, |s| s.parse().expect("a count"));
            let (head, mut g, _) = save::open_file(&path).expect("the save opens");
            println!("{}: planet {} {} at the turn into {}, {:.0} people, {} works", path.display(), head.planet, head.start, g.last_year() + 1, people(&g), works(&g));
            let mut slowest = 0.0f64;
            // two rulers that need no 300 years (the brief of round five): how far each made
            // good's price in each town moved since the month before, in logs, and the flips,
            // a town-good whose last way needed changed its kind and changed back within three months
            let mut was: Vec<f64> = Vec::new();
            let mut kinds: Vec<[u8; 3]> = Vec::new();
            let (mut home_was, mut wage_was): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
            let mut slowest_cpu = 0.0f64;
            for _ in 0..years {
                let t = Instant::now();
                let cpu0 = cpu_seconds();
                let mut moves: Vec<f64> = Vec::new();
                let mut by_kind: Vec<Vec<f64>> = vec![Vec::new(); 7];
                // (the moves where the kind of the last way needed stayed, and where it changed)
                let (mut stayed, mut turned_kind): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
                // (from which kind to which, the count and the sum of the moves)
                let mut turns = [[(0usize, 0.0f64); 7]; 7];
                let mut home_moves: Vec<f64> = Vec::new();
                let mut wage_moves: Vec<f64> = Vec::new();
                let (mut flips, mut seen, mut hungry, mut passes) = (0usize, 0usize, 0usize, 0usize);
                loop {
                    let turned = g.month().unwrap_or_else(|e| panic!("{}: {e}", g.last_year()));
                    let st = &g.sim.st;
                    let line = &st.line;
                    let n = line.price.len();
                    passes += 1;
                    if !st.engel.meals.month.short.is_empty() {
                        hungry += 1;
                    }
                    if home_was.len() == line.home_price.len() {
                        for t in 0..home_was.len() {
                            let (a, b) = (home_was[t], line.home_price[t]);
                            if a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0 {
                                home_moves.push(m::ln(b / a).abs());
                            }
                            let (a, b) = (wage_was[t], st.wage[t]);
                            if a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0 && st.town_active[t] {
                                wage_moves.push(m::ln(b / a).abs());
                            }
                        }
                    }
                    home_was = line.home_price.clone();
                    wage_was = st.wage.clone();
                    if arg("--wages").is_some() {
                        // each town's wage, and the hands its works and its land hired, month by month
                        let T = st.wage.len();
                        let mut works_l = vec![0.0; T];
                        for f in (0..st.F_count).filter(|&f| st.f_alive[f]) {
                            works_l[st.f_town[f]] += st.f_labor[f];
                        }
                        let mut land_l = vec![0.0; T];
                        for (u, &t) in st.ex_town.iter().enumerate() {
                            land_l[t] += st.ex_Lprev[u];
                        }
                        let row: Vec<String> = (0..T).filter(|&t| st.town_active[t]).take(8).map(|t| format!("{:.3} w{:.0} l{:.0}", st.wage[t], works_l[t], land_l[t])).collect();
                        println!("    {}-{:02} {}", g.sim.year, g.month, row.join(" | "));
                    }
                    // (the price the town's buyers pay: the line's, or under the held-prices trial the posted one)
                    let goods = st.price.cols;
                    let paid: Vec<f64> = (0..n).map(|k| if line.price[k].is_finite() && k / goods < st.price.rows { st.price[(k / goods, k % goods)] } else { f64::NAN }).collect();
                    if was.len() == n {
                        for k in 0..n {
                            let (a, b) = (was[k], paid[k]);
                            if a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0 {
                                moves.push(m::ln(b / a).abs());
                                by_kind[line.set_by[k] as usize % 7].push(m::ln(b / a).abs());
                                seen += 1;
                                let (now, h) = (line.set_by[k], kinds[k]);
                                if now != h[0] && h[0] != 0 && (now == h[1] || now == h[2]) {
                                    flips += 1;
                                }
                                if h[0] != 0 {
                                    if now == h[0] { stayed.push(m::ln(b / a).abs()) } else { turned_kind.push(m::ln(b / a).abs()) }
                                    let cell = &mut turns[h[0] as usize % 7][now as usize % 7];
                                    *cell = (cell.0 + 1, cell.1 + m::ln(b / a).abs());
                                }
                            }
                        }
                    } else {
                        kinds = vec![[0; 3]; n];
                    }
                    for k in 0..n {
                        kinds[k] = [line.set_by[k], kinds[k][0], kinds[k][1]];
                    }
                    was = paid;
                    if turned {
                        break;
                    }
                }
                g.turn();
                let s = t.elapsed().as_secs_f64();
                let cpu = cpu_seconds() - cpu0;
                slowest = slowest.max(s);
                slowest_cpu = slowest_cpu.max(cpu);
                moves.sort_by(|a, b| a.total_cmp(b));
                let at = |q: f64| if moves.is_empty() { f64::NAN } else { moves[((moves.len() - 1) as f64 * q) as usize] };
                let changed = moves.iter().filter(|&&d| d > 1e-9).count() as f64 / moves.len().max(1) as f64;
                let over = |x: f64| moves.iter().filter(|&&d| d > m::ln(x)).count() as f64 / moves.len().max(1) as f64;
                println!(
                    "{} {s:.2} s, {:.0} people, {} works, passes {passes}, hungry months {hungry}, price moves a month: median {:.4} 90th {:.4} 99th {:.4} changed {:.3}, flips {:.4} of {seen}, check {}",
                    g.last_year(),
                    people(&g),
                    works(&g),
                    at(0.5),
                    at(0.9),
                    at(0.99),
                    changed,
                    flips as f64 / seen.max(1) as f64,
                    save::check(&g.sim)
                );
                {
                    let st = &g.sim.st;
                    let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
                    let hands: f64 = alive.iter().map(|&f| st.f_labor[f]).sum();
                    let mut each: Vec<f64> = alive.iter().map(|&f| st.f_labor[f]).collect();
                    each.sort_by(|a, b| a.total_cmp(b));
                    let q = |x: f64| if each.is_empty() { f64::NAN } else { each[((each.len() - 1) as f64 * x) as usize] };
                    println!(
                        "    {} cpu {cpu:.2} s; moved over 5% {:.4}, over 20% {:.4}, over 100% {:.4}; works {} with {hands:.0} hands, {:.2} a works (median {:.2}, 90th {:.2}), under one hand {}",
                        g.last_year(),
                        over(1.05),
                        over(1.2),
                        over(2.0),
                        alive.len(),
                        hands / alive.len().max(1) as f64,
                        q(0.5),
                        q(0.9),
                        each.iter().filter(|&&x| x < 1.0).count()
                    );
                }
                if arg("--kinds").is_some() {
                    let med = |v: &mut Vec<f64>, q: f64| {
                        v.sort_by(|a, b| a.total_cmp(b));
                        if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * q) as usize] }
                    };
                    let kind = ["none", "works", "brought", "hand", "buyers", "to build", "shelf"];
                    let all = moves.len().max(1) as f64;
                    let parts: Vec<String> = (0..7).map(|k| format!("{} {:.2} of them, median {:.4} 90th {:.4}", kind[k], by_kind[k].len() as f64 / all, med(&mut by_kind[k], 0.5), med(&mut by_kind[k], 0.9))).collect();
                    println!("    by what set the price: {}", parts.join("; "));
                    let both = (stayed.len() + turned_kind.len()).max(1) as f64;
                    let mut pairs: Vec<(usize, f64, usize, usize)> = Vec::new();
                    for a in 0..7 {
                        for b in a + 1..7 {
                            let (n, sum) = (turns[a][b].0 + turns[b][a].0, turns[a][b].1 + turns[b][a].1);
                            if n > 0 {
                                pairs.push((n, sum / n as f64, a, b));
                            }
                        }
                    }
                    pairs.sort_by(|x, y| y.0.cmp(&x.0));
                    let changes: usize = pairs.iter().map(|p| p.0).sum();
                    println!("    the kinds it changed between: {}", pairs.iter().take(8).map(|&(n, mean, a, b)| format!("{} and {} {:.2} (mean move {:.3})", kind[a], kind[b], n as f64 / changes.max(1) as f64, mean)).collect::<Vec<_>>().join("; "));
                    println!(
                        "    the kind of the last way needed stayed in {:.3} of them, median {:.4} 90th {:.4}; changed in {:.3}, median {:.4} 90th {:.4}",
                        stayed.len() as f64 / both,
                        med(&mut stayed, 0.5),
                        med(&mut stayed, 0.9),
                        turned_kind.len() as f64 / both,
                        med(&mut turned_kind, 0.5),
                        med(&mut turned_kind, 0.9)
                    );
                    println!("    a month at home's price: median {:.4} 90th {:.4}; the wage: median {:.4} 90th {:.4}", med(&mut home_moves, 0.5), med(&mut home_moves, 0.9), med(&mut wage_moves, 0.5), med(&mut wage_moves, 0.9));
                }
            }
            println!("slowest year {slowest:.2} s, {slowest_cpu:.2} s of processor");
        }
        _ => eprintln!("speed save --seed N --start half|settled|landfall --at YEAR[,YEAR...] --dir DIR | speed play SAVE [--years N]"),
    }
}
