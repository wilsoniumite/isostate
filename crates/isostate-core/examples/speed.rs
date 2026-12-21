//! A year's seconds read from a save, so that a reading costs minutes
//! (supply.md, piece 3, round five, 21 December 2026).
//!
//! `save` plays a planet from its start and writes a save at the turn into
//! each year asked for; `play` opens one and plays a few years by the clock,
//! each year's seconds on stdout. With `ISOSTATE_TURN_TIMES=1` each year's
//! steps are printed to stderr as any run prints them (turn_times.rs), the
//! month's line and the works' entry part by part among them.
//!
//!     cargo run --profile work -p isostate-core --example speed -- save --seed 2 --start half --at 1800,1870 --dir DIR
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
            let mut g = Game::begin_with(Rules::Game, seed, 0, last.max(1900), &start, Switches::default(), &Default::default()).expect("a start");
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
            let mut cells: std::collections::BTreeMap<(usize, usize), usize> = Default::default();
            for &f in &alive {
                *cells.entry((st.f_cell[f], st.method(f))).or_default() += 1;
            }
            println!("{} cells with a method, {:.2} works of one method on a cell; {} towns", cells.len(), n / cells.len().max(1) as f64, st.town_active.iter().filter(|&&a| a).count());
        }
        Some("entries") => {
            // the works founded in a year played from a save: how many, of which methods,
            // how big beside their trade's own size, what they reckoned, and how the works
            // of their method already standing in their town were running
            let path = args.get(1).expect("a save");
            let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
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
        Some("play") => {
            let path = std::path::PathBuf::from(args.get(1).expect("a save"));
            let years: i64 = arg("--years").map_or(1, |s| s.parse().expect("a count"));
            // `--trail N`: the first N months' lines pass by pass, and no more is played
            let trail: usize = arg("--trail").map_or(0, |s| s.parse().expect("a count of months"));
            let (head, mut g, _) = save::open_file(&path).expect("the save opens");
            println!("{}: planet {} {} at the turn into {}, {:.0} people, {} works", path.display(), head.planet, head.start, g.last_year() + 1, people(&g), works(&g));
            if trail > 0 {
                isostate_core::line::set_trail(true);
                let C = g.sim.content.clone();
                for _ in 0..trail {
                    g.month().unwrap_or_else(|e| panic!("{}: {e}", g.last_year()));
                    let line = &g.sim.st.line;
                    println!("{}-{:02}: {} passes, moved {:.2e} in the last", g.sim.year, g.month, line.passes, line.moved);
                    let kind = ["none", "works", "brought", "hand", "buyers", "to build", "shelf"];
                    for (i, p) in line.trail.iter().enumerate() {
                        let top: Vec<String> = p.top.iter().take(4).map(|&(t, k, a, b, by)| format!("{}@{t} {a:.4}>{b:.4} {}", C.good_name[k], kind[by as usize % 7])).collect();
                        println!("  pass {:>2}: found {:>3}, moved {:>4} by at most {:.2e}, home {:.2e}, asks moved {:>4}, towns' choice {:>2} | {}", i + 1, p.found, p.movers, p.moved, p.home, p.inputs, p.chose, top.join("; "));
                    }
                    for w in &line.why {
                        println!("  why: {w}");
                    }
                }
                return;
            }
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
                    passes += line.passes;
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
                    if was.len() == n {
                        for k in 0..n {
                            let (a, b) = (was[k], line.price[k]);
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
                    was = line.price.clone();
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
