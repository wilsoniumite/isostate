//! The butterfly: how far does the smallest change move a region? A ruler for
//! "is the market stable?" (docs/designs/twin.md, piece 1; docs/rules/butterfly.md).
//!
//! A game is played to January of FROM. From that moment copies of it go on to
//! TO beside the untouched game:
//!
//! - **two controls**, which must come out at nothing: a copy made by `clone`,
//!   and a copy written as a save and opened again (`save::write_file`,
//!   `open_file`). Each is held to the untouched game to the byte (the save's
//!   own bytes, `state_file::bytes_of`, with the seconds the measures took on
//!   the clock read as nothing: `unclocked`) at every year's end;
//! - **the butterfly** (`coin`): the households' purse of the largest town
//!   multiplied by 1 + 2^-52, the smallest factor that changes a purse at all
//!   (the edits by hand cannot move one coin between two purses: `Edit::Money`
//!   multiplies one purse);
//! - **a real change, for scale**: the rent dividend at a quarter by head
//!   (`law`, the Laws tab's `rent_by_head`), and the largest town's people up
//!   by a hundredth (`people`).
//!
//! By decade it prints, for each copy against the untouched game, the relative
//! difference in the people, the wage, what the wage buys (`observer::wage_series`,
//! the chart's real wage), grain's price, the works standing and the largest
//! town's people, and the share of (town, good) prices that differ by more than
//! 5% and by more than 20%, and the share of works (a method on a square) that
//! stand in one and not the other. It prints the first month in which each part
//! of the state differs, and at the end one line, the ruler's reading: at 10, 25,
//! 50 and 100 years, the butterfly's difference in people and in what the wage
//! buys beside the law's.
//!
//!     cargo run --profile work -p isostate-core --example butterfly -- 7 half 1800 1900
//!     cargo run --profile work -p isostate-core --example butterfly -- 2 half density=9.08 1800 1900 edit=coin,law
//!
//! `edit=` names the copies besides the controls (`coin`, `law`, `people`, or
//! `none` for the controls alone; all three where it is not given).
//! `controls=no` leaves the controls out. `at-once=N` plays N histories at once
//! (2 where not given). `reuse=yes` opens the save an earlier run wrote at FROM
//! (same planet, start, settings and years) in place of playing to FROM again.
//! `csv=PATH` writes every copy's every year. Saves go to `ISOSTATE_SAVES` (the system's temporary
//! folder where it is not set). Times are the process's processor seconds and
//! the clock's both.
#![allow(non_snake_case)]

use std::sync::{Arc, Mutex};
use std::time::Instant;

use isostate_core::edits::{Edit, Purse};
use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Order, Switches};
use isostate_core::state_file::{self, Keep, Packed};

/// FNV-1a over bytes: a part's fingerprint, the same on every run.
fn fnv(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// The process's processor seconds (all threads) and its memory in use, MB
/// (Windows: GetProcessTimes, K32GetProcessMemoryInfo; elsewhere NaN).
#[cfg(windows)]
mod sys {
    #[repr(C)]
    struct Pmc {
        cb: u32,
        faults: u32,
        peak_working_set: usize,
        working_set: usize,
        a: usize,
        b: usize,
        c: usize,
        d: usize,
        pagefile: usize,
        peak_pagefile: usize,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        lo: u32,
        hi: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(h: isize, p: *mut Pmc, cb: u32) -> i32;
        fn GetProcessTimes(h: isize, c: *mut FileTime, e: *mut FileTime, k: *mut FileTime, u: *mut FileTime) -> i32;
    }
    /// the memory the process holds (its private bytes), MB
    pub fn mb() -> f64 {
        let mut p = Pmc { cb: std::mem::size_of::<Pmc>() as u32, faults: 0, peak_working_set: 0, working_set: 0, a: 0, b: 0, c: 0, d: 0, pagefile: 0, peak_pagefile: 0 };
        // SAFETY: a live struct of the layout the call writes, its size given
        unsafe {
            K32GetProcessMemoryInfo(GetCurrentProcess(), &mut p, p.cb);
        }
        p.pagefile as f64 / 1e6
    }
    pub fn cpu_s() -> f64 {
        let (mut c, mut e, mut k, mut u) = (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
        // SAFETY: four live out-values of the layout the call writes
        unsafe {
            GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u);
        }
        let t = |f: FileTime| ((f.hi as u64) << 32 | f.lo as u64) as f64 * 1e-7;
        t(k) + t(u)
    }
}
#[cfg(not(windows))]
mod sys {
    pub fn mb() -> f64 {
        f64::NAN
    }
    pub fn cpu_s() -> f64 {
        f64::NAN
    }
}
use sys::cpu_s as cpu_secs;

/// Read a game with the seconds its measures took on this machine set to
/// nothing (the books' `seconds`, the courses' searches' `secs`, the railways'
/// `secs`): they are the clock's, no part of the region, and two copies played
/// alike differ in them (tests/threads.rs reads a game the same way).
fn unclocked<R>(g: &mut Game, read: impl FnOnce(&Game) -> R) -> R {
    let st = &mut g.sim.st;
    let clocked = (st.acct.seconds, st.wc.searched.map(|x| x.secs), st.rc.secs);
    st.acct.seconds = 0.0;
    st.wc.searched.iter_mut().for_each(|x| x.secs = 0.0);
    st.rc.secs = 0.0;
    let r = read(g);
    let st = &mut g.sim.st;
    st.acct.seconds = clocked.0;
    st.wc.searched.iter_mut().zip(clocked.1).for_each(|(x, secs)| x.secs = secs);
    st.rc.secs = clocked.2;
    r
}

/// The whole game's bytes' fingerprint, unclocked, hashed as they are written.
fn game_mark(g: &mut Game) -> u64 {
    unclocked(g, |g| {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut w = state_file::Writer::new(|b| {
            for &x in &b {
                h ^= x as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
        });
        g.put(&mut w);
        w.finish();
        h
    })
}

/// Each part of the state (and of the run around it) by name, with its fingerprint, unclocked.
fn part_marks(g: &mut Game) -> Vec<(&'static str, u64)> {
    unclocked(g, |g| g.sim.st.parts().into_iter().chain(g.sim.parts().into_iter().filter(|p| p.0 != "st")).map(|(n, b)| (n, fnv(&b))).collect())
}

/// A year's reading of one copy.
#[derive(Clone, Default)]
struct Year {
    year: i64,
    people: f64,
    wage: f64,
    real: f64,
    grain: f64,
    works: f64,
    largest: f64,
    towns: usize,
    /// the share of the people in towns of 10,000 or more
    in_towns: f64,
    /// how many goods some works standing makes
    made: f64,
    /// each town's people (by its slot)
    pops: Vec<f64>,
    /// the whole game's bytes' fingerprint at the year's end (the controls')
    mark: u64,
}

/// What a decade's end keeps for the comparisons that need the whole map.
struct Decade {
    year: i64,
    price: isostate_core::mat::Mat,
    active: Vec<bool>,
    /// the works standing, as (square, method), sorted
    works: Vec<(usize, usize)>,
}

/// One copy's history.
struct Run {
    name: String,
    years: Vec<Year>,
    decades: Vec<Decade>,
    /// the parts' fingerprints just after the edit (index 0) and after each month played
    months: Vec<Vec<(&'static str, u64)>>,
    /// the news from FROM on: (year, kind, title), and the towns' names by slot
    news: Vec<(f64, String, String)>,
    names: Vec<String>,
    /// the game's bytes' fingerprint at the end, unclocked (the untouched game and the controls only)
    last: Option<u64>,
    cpu: f64,
}

fn read_year(g: &Game) -> Year {
    let st = &g.sim.st;
    let t1 = g.sim.t;
    let mean = |name: &str| {
        let v = st.series.get(name);
        let y: Vec<f64> = v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
        if y.is_empty() { f64::NAN } else { y.iter().sum::<f64>() / y.len() as f64 }
    };
    let active: Vec<usize> = (0..st.pop.len().min(st.town_active.len())).filter(|&t| st.town_active[t] && st.pop[t] > 0.0).collect();
    Year {
        year: g.last_year(),
        people: active.iter().map(|&t| st.pop[t]).sum(),
        wage: mean("wage"),
        real: mean(isostate_core::observer::wage_series(&g.sim.params, &st.series)),
        grain: mean("price_grain"),
        works: (0..st.F_count).filter(|&f| st.f_alive[f]).count() as f64,
        largest: active.iter().map(|&t| st.pop[t]).fold(0.0, f64::max),
        towns: active.len(),
        in_towns: active.iter().map(|&t| st.pop[t]).filter(|&n| n >= 10_000.0).sum::<f64>() / active.iter().map(|&t| st.pop[t]).sum::<f64>().max(1e-9),
        made: {
            let C = &g.sim.content;
            let mut is_made = vec![false; C.G];
            for f in (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_K[f] > 0.0) {
                for &(gd, _) in &C.method_outputs[st.method(f)] {
                    is_made[gd] = true;
                }
            }
            is_made.iter().filter(|&&m| m).count() as f64
        },
        pops: (0..st.pop.len()).map(|t| if st.town_active.get(t).copied().unwrap_or(false) { st.pop[t] } else { 0.0 }).collect(),
        mark: 0,
    }
}

fn read_decade(g: &Game) -> Decade {
    let st = &g.sim.st;
    let mut works: Vec<(usize, usize)> = (0..st.F_count).filter(|&f| st.f_alive[f]).map(|f| (st.f_cell[f], st.method(f))).collect();
    works.sort_unstable();
    Decade { year: g.last_year(), price: st.price.clone(), active: st.town_active.clone(), works }
}

/// Play a copy from the turn into FROM to the end of TO, reading it as it goes.
fn play(name: String, mut g: Game, from: i64, to: i64, watch: usize, whole: bool) -> Run {
    let c0 = Instant::now();
    let mut run = Run { name, years: Vec::new(), decades: Vec::new(), months: vec![part_marks(&mut g)], news: Vec::new(), names: Vec::new(), last: None, cpu: 0.0 };
    let mut played = 0usize;
    while g.last_year() < to {
        let ended = g.month().unwrap_or_else(|e| panic!("{}: {e}", run.name));
        played += 1;
        if played <= watch {
            run.months.push(part_marks(&mut g));
        }
        if ended {
            g.turn();
            let mut y = read_year(&g);
            if whole {
                y.mark = game_mark(&mut g);
            }
            run.years.push(y);
            if (g.last_year() + 1 - from) % 10 == 0 || g.last_year() == to {
                run.decades.push(read_decade(&g));
            }
        }
    }
    if whole {
        run.last = Some(game_mark(&mut g));
    }
    run.news = g.sim.events.iter().filter(|e| e.year >= from as f64).map(|e| (e.year, e.kind.clone(), e.title.clone())).collect();
    run.names = g.sim.st.town_name.clone();
    run.cpu = c0.elapsed().as_secs_f64();
    eprintln!("{} played {from}-{to} in {:.0} s by the clock", run.name, run.cpu);
    run
}

fn rel(a: f64, b: f64) -> f64 {
    if b == 0.0 && a == 0.0 { 0.0 } else { (a - b) / b.abs() }
}

/// The share of (town, good) prices standing in either game that differ by
/// more than 5% and more than 20% (one standing and not the other counts as
/// more than both).
fn price_shares(a: &Decade, b: &Decade) -> (f64, f64) {
    let (mut n, mut d5, mut d20) = (0usize, 0usize, 0usize);
    let rows = a.price.rows.min(b.price.rows);
    let cols = a.price.cols.min(b.price.cols);
    let on = |d: &Decade, t: usize| d.active.get(t).copied().unwrap_or(false);
    for t in 0..rows.max(a.price.rows).max(b.price.rows) {
        for g in 0..cols {
            let pa = if t < a.price.rows && on(a, t) { a.price[(t, g)] } else { f64::NAN };
            let pb = if t < b.price.rows && on(b, t) { b.price[(t, g)] } else { f64::NAN };
            let (fa, fb) = (pa.is_finite() && pa > 0.0, pb.is_finite() && pb > 0.0);
            if !fa && !fb {
                continue;
            }
            n += 1;
            let r = if fa && fb { ((pa - pb) / pb).abs() } else { f64::INFINITY };
            d5 += (r > 0.05) as usize;
            d20 += (r > 0.20) as usize;
        }
    }
    let n = n.max(1) as f64;
    (d5 as f64 / n, d20 as f64 / n)
}

/// The share of works (a method on a square) standing in one game and not the other, over the two's.
fn works_apart(a: &[(usize, usize)], b: &[(usize, usize)]) -> f64 {
    let (mut i, mut j, mut same) = (0, 0, 0usize);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Equal => {
                same += 1;
                i += 1;
                j += 1;
            }
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
        }
    }
    let all = a.len() + b.len();
    if all == 0 { 0.0 } else { (all - 2 * same) as f64 / all as f64 }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let named = |key: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{key}=")).map(str::to_string));
    let plain: Vec<&String> = args.iter().filter(|a| !a.contains('=')).collect();
    let settings: Vec<&String> = args.iter().filter(|a| a.contains('=') && !["edit=", "controls=", "at-once=", "watch=", "reuse=", "csv="].iter().any(|k| a.starts_with(k))).collect();
    let usage = "butterfly SEED START [setting=value ...] FROM TO [edit=coin,law,people] [controls=no] [at-once=N] [watch=MONTHS]";
    let seed: u64 = plain.first().expect(usage).parse().expect("a seed");
    let start = plain.get(1).expect(usage).to_string();
    let from: i64 = plain.get(2).expect(usage).parse().expect("a year FROM");
    let to: i64 = plain.get(3).expect(usage).parse().expect("a year TO");
    let edits: Vec<String> = named("edit").map_or(vec!["coin".into(), "law".into(), "people".into()], |s| s.split(',').filter(|e| *e != "none").map(str::to_string).collect());
    let controls = named("controls").as_deref() != Some("no");
    let at_once: usize = named("at-once").map_or(2, |s| s.parse().expect("a count"));
    let watch: usize = named("watch").map_or(36, |s| s.parse().expect("months"));
    let island = isostate_core::island::Island::parse(&settings.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" ")).unwrap_or_else(|e| panic!("{e}"));

    let (cpu0, clock0) = (cpu_secs(), Instant::now());
    let dir = std::env::var_os("ISOSTATE_SAVES").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("butterfly");
    std::fs::create_dir_all(&dir).expect("the saves' folder");
    let tag: String = settings.iter().map(|s| format!("-{}", s.replace(['=', '.'], "_"))).collect();
    let path = dir.join(format!("p{seed}-{start}{tag}-{from}-to{to}.isosave"));
    // `reuse=yes`: the save this ruler wrote at FROM before, where there is one, in place of playing to FROM again
    let reuse = named("reuse").as_deref() == Some("yes") && path.exists();
    let g = if reuse {
        println!("(the game at FROM opened from {}, written by an earlier run)", path.file_name().unwrap().to_string_lossy());
        save::open_file(&path).expect("the save opens").1
    } else {
        let mut g = Game::begin_with(Rules::Game, seed, 0, to.max(1900), &start, Switches::default(), &island).unwrap_or_else(|e| panic!("{e}"));
        while g.sim.year < from {
            g.year().expect("a year");
            g.turn();
        }
        g
    };
    println!("planet {seed}, {start} {}, played to January {from} in {:.0} processor s ({:.0} s by the clock); {:.0} people, {} towns",
        settings.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" "), cpu_secs() - cpu0, clock0.elapsed().as_secs_f64(), read_year(&g).people, read_year(&g).towns);

    // ---- the region's size, and the times to copy, save and open one
    let t = Instant::now();
    let bytes = state_file::bytes_of(&g);
    let as_bytes = t.elapsed().as_secs_f64();
    let (t, mb0) = (Instant::now(), sys::mb());
    let cloned = g.clone();
    let clone_secs = t.elapsed().as_secs_f64();
    let clone_mb = sys::mb() - mb0;
    let t = Instant::now();
    save::write_file(&path, &g, "butterfly", false, None, 0, &Packed::default()).expect("a save");
    let write_secs = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let (_, opened, _) = save::open_file(&path).expect("the save opens");
    let open_secs = t.elapsed().as_secs_f64();
    let file = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    println!(
        "a region: {clone_mb:.0} MB in memory (what a clone adds to the process), {:.1} MB as its save's bytes stand ({as_bytes:.2} s to write them), {:.1} MB packed on disk; a clone in {clone_secs:.2} s, saved in {write_secs:.2} s, opened in {open_secs:.2} s (by the clock)",
        bytes.len() as f64 / 1e6,
        file as f64 / 1e6
    );
    let (same_clone, same_opened) = (state_file::bytes_of(&cloned) == bytes, state_file::bytes_of(&opened) == bytes);
    println!("controls at the start: the clone the same to the byte: {same_clone}; the opened save the same to the byte: {same_opened}");
    if !same_opened {
        let a = g.sim.st.parts();
        let b = opened.sim.st.parts();
        let differ: Vec<&str> = a.iter().zip(&b).filter(|(x, y)| x.1 != y.1).map(|(x, _)| x.0).collect();
        println!("  the opened save differs before a month is played, in: {}", differ.join(", "));
    }
    drop((cloned, opened, bytes));

    // ---- the copies, each made when its turn to be played comes (a region is
    // hundreds of MB), the untouched game itself last
    let largest = {
        let st = &g.sim.st;
        (0..st.T_max).filter(|&t| st.town_active[t]).max_by(|&a, &b| st.pop[a].total_cmp(&st.pop[b])).expect("a town")
    };
    enum Make {
        Untouched,
        Clone,
        Opened(std::path::PathBuf),
        Edited(Edit),
    }
    let mut jobs: Vec<(usize, String, Make, bool)> = Vec::new();
    if controls {
        jobs.push((1, "control: clone".into(), Make::Clone, true));
        jobs.push((2, "control: saved and opened".into(), Make::Opened(path.clone()), true));
    }
    for e in &edits {
        // `coinK`: the K-th largest town's households' purse (coin1 is `coin`)
        let kth = |k: usize| {
            let st = &g.sim.st;
            let mut t: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t] && st.hh_cash[t] > 0.0).collect();
            t.sort_by(|&a, &b| st.pop[b].total_cmp(&st.pop[a]));
            *t.get(k - 1).unwrap_or_else(|| panic!("no {k}-th town"))
        };
        let edit = match e.as_str() {
            "coin" => Edit::Money { purse: Purse::Households, town: Some(largest), factor: 1.0 + f64::EPSILON },
            c if c.starts_with("coin") => Edit::Money { purse: Purse::Households, town: Some(kth(c[4..].parse().expect("coinK"))), factor: 1.0 + f64::EPSILON },
            "law" => Edit::Rule { name: "rent_by_head".into(), value: serde_json::json!(0.25) },
            "people" => Edit::People { town: largest, factor: 1.01 },
            other => panic!("no edit {other}: coin, law or people"),
        };
        if e == "coin" {
            let mut c = g.clone();
            let before = c.sim.st.hh_cash[largest];
            c.give(Order::ByHand { edit: edit.clone() }).unwrap_or_else(|e| panic!("{e}"));
            let st = &c.sim.st;
            let money: f64 = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| st.hh_cash[t].max(0.0) + st.lord_cash[t].max(0.0) + st.merch_cash[t].max(0.0)).sum();
            let moved = st.hh_cash[largest] - before;
            println!(
                "the butterfly: {}'s households' purse times 1 + 2^-52, from {before:.17e} to {:.17e}: {moved:.3e} of money, {:.2e} of the three purses of every town ({money:.3e})",
                st.town_name[largest],
                st.hh_cash[largest],
                moved / money
            );
        }
        jobs.push((3 + jobs.len(), e.clone(), Make::Edited(edit), false));
    }
    jobs.push((0, "untouched".into(), Make::Untouched, true));
    let n_jobs = jobs.len();

    // ---- played, at most `at_once` at a time
    let cpu1 = cpu_secs();
    let start_game: Arc<Mutex<Option<Game>>> = Arc::new(Mutex::new(Some(g)));
    let queue = Arc::new(Mutex::new(jobs));
    let done: Arc<Mutex<Vec<(usize, Run)>>> = Arc::new(Mutex::new(Vec::new()));
    let workers: Vec<_> = (0..at_once.max(1))
        .map(|_| {
            let (queue, done, start_game) = (queue.clone(), done.clone(), start_game.clone());
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || loop {
                    // the copy is made under the queue's lock, so the untouched game, last, is taken only once every other copy is made
                    let next = {
                        let mut q = queue.lock().unwrap();
                        if q.is_empty() {
                            None
                        } else {
                            let (i, name, make, whole) = q.remove(0);
                            let mut held = start_game.lock().unwrap();
                            let game = match make {
                                Make::Untouched => held.take().expect("the untouched game"),
                                Make::Clone => held.as_ref().unwrap().clone(),
                                Make::Opened(path) => save::open_file(&path).expect("the save opens").1,
                                Make::Edited(edit) => {
                                    let mut c = held.as_ref().unwrap().clone();
                                    c.give(Order::ByHand { edit }).unwrap_or_else(|e| panic!("{e}"));
                                    c
                                }
                            };
                            Some((i, name, game, whole))
                        }
                    };
                    let Some((i, name, game, whole)) = next else { break };
                    let run = play(name, game, from, to, watch, whole);
                    done.lock().unwrap().push((i, run));
                })
                .unwrap()
        })
        .collect();
    for w in workers {
        w.join().expect("a history");
    }
    assert_eq!(done.lock().unwrap().len(), n_jobs, "every history played");
    let mut runs: Vec<(usize, Run)> = std::mem::take(&mut *done.lock().unwrap());
    runs.sort_by_key(|r| r.0);
    let runs: Vec<Run> = runs.into_iter().map(|r| r.1).collect();
    let cpu_all = cpu_secs() - cpu1;
    println!(
        "{} histories of {} years in {cpu_all:.0} processor s: {:.1} processor s a history-year",
        runs.len(),
        to - from + 1,
        cpu_all / (runs.len() as f64 * (to - from + 1) as f64)
    );
    let base = &runs[0];

    // ---- the controls, to the byte
    for r in runs.iter().skip(1).filter(|r| r.last.is_some()) {
        let first = r.years.iter().zip(&base.years).find(|(a, b)| a.mark != b.mark).map(|(a, _)| a.year);
        let same = r.last == base.last;
        println!("{}: the same to the byte at the end of {to}: {same}{}", r.name, first.map_or(String::new(), |y| format!("; first differs at the end of {y}")));
        if let Some((m, parts)) = first_month(r, base) {
            println!("  first differs after {} month(s) of play, in: {}", m, parts.join(", "));
            let mut ever: Vec<&str> = Vec::new();
            for k in 0..r.months.len().min(base.months.len()) {
                for p in differing(&r.months[k], &base.months[k]) {
                    if !ever.contains(&p) {
                        ever.push(p);
                    }
                }
            }
            println!("  every part that differs in the first {} months: {}", r.months.len() - 1, ever.join(", "));
        }
    }

    // ---- each copy against the untouched game
    for r in runs.iter().skip(1).filter(|r| r.last.is_none()) {
        println!();
        println!("== {} against the untouched game", r.name);
        match first_month(r, base) {
            None => println!("nothing differs in the first {} months", r.months.len() - 1),
            Some((m, parts)) => {
                println!("first differs {}: {}", if m == 0 { "at once, as edited".to_string() } else { format!("after {m} month(s) of play") }, parts.join(", "));
                // what joins it, month by month
                let mut seen: Vec<&str> = parts.clone();
                for k in (m + 1)..r.months.len().min(base.months.len()) {
                    let now: Vec<&str> = differing(&r.months[k], &base.months[k]).into_iter().filter(|p| !seen.contains(p)).collect();
                    if !now.is_empty() {
                        let total = differing(&r.months[k], &base.months[k]).len();
                        println!("  after month {k}: {} of {} parts differ; new: {}", total, r.months[k].len(), now.join(", "));
                        seen.extend(now);
                    }
                }
            }
        }
        println!(
            "{:>5} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>6} {:>6} {:>7} {:>5}",
            "year", "people", "wage", "buys", "grain", "works", "largest", ">5%", ">20%", "w.apart", "towns"
        );
        for (d, bd) in r.decades.iter().zip(&base.decades) {
            let (a, b) = (r.years.iter().find(|y| y.year == d.year).unwrap(), base.years.iter().find(|y| y.year == d.year).unwrap());
            let (p5, p20) = price_shares(d, bd);
            let pc = |x: f64| format!("{:+.2}%", 100.0 * x);
            println!(
                "{:>5} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>5.1}% {:>5.1}% {:>6.1}% {:>+5}",
                d.year,
                pc(rel(a.people, b.people)),
                pc(rel(a.wage, b.wage)),
                pc(rel(a.real, b.real)),
                pc(rel(a.grain, b.grain)),
                pc(rel(a.works, b.works)),
                pc(rel(a.largest, b.largest)),
                100.0 * p5,
                100.0 * p20,
                100.0 * works_apart(&d.works, &bd.works),
                a.towns as i64 - b.towns as i64
            );
        }
    }

    // ---- the band: every coin against the untouched game, by decade, least, median and most
    let coins: Vec<&Run> = runs.iter().filter(|r| r.name.starts_with("coin")).collect();
    if coins.len() >= 2 {
        println!();
        println!("== the band: {} coins, each against the untouched game; least / median / most of the relative difference (the share in towns of 10,000 in points, goods made in goods)", coins.len());
        println!("{:>5} {:>26} {:>26} {:>26} {:>20}", "year", "people", "what the wage buys", "in towns of 10,000", "goods made");
        let pick = |v: &mut Vec<f64>| {
            v.sort_by(f64::total_cmp);
            (v[0], v[v.len() / 2], v[v.len() - 1])
        };
        let years: Vec<i64> = base.years.iter().map(|y| y.year).filter(|y| (y + 1 - from) % 10 == 0 || *y == to).collect();
        for &year in &years {
            let b = base.years.iter().find(|y| y.year == year).unwrap();
            let of = |f: &dyn Fn(&Year, &Year) -> f64| -> (f64, f64, f64) {
                let mut v: Vec<f64> = coins.iter().filter_map(|r| r.years.iter().find(|y| y.year == year)).map(|a| f(a, b)).collect();
                pick(&mut v)
            };
            let (p, w, u, m) = (of(&|a, b| 100.0 * rel(a.people, b.people)), of(&|a, b| 100.0 * rel(a.real, b.real)), of(&|a, b| 100.0 * (a.in_towns - b.in_towns)), of(&|a, b| a.made - b.made));
            println!("{year:>5} {:>+7.2}% {:>+7.2}% {:>+7.2}% {:>+7.2}% {:>+7.2}% {:>+7.2}% {:>+7.2} {:>+7.2} {:>+7.2} {:>+6.0} {:>+6.0} {:>+6.0}", p.0, p.1, p.2, w.0, w.1, w.2, u.0, u.1, u.2, m.0, m.1, m.2);
        }
        // the spread of what the wage buys at the end, ten years' means, and how many histories a 10% difference needs
        let end10 = |r: &Run| {
            let v: Vec<f64> = r.years.iter().filter(|y| y.year > to - 10).map(|y| y.real).collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        };
        let d: Vec<f64> = coins.iter().map(|r| rel(end10(r), end10(base))).collect();
        let mean = d.iter().sum::<f64>() / d.len() as f64;
        // one history's spread about the region's own mean: the coins and the untouched game are all draws of it
        let all: Vec<f64> = coins.iter().map(|r| end10(r)).chain(std::iter::once(end10(base))).collect();
        let m_all = all.iter().sum::<f64>() / all.len() as f64;
        let sd = (all.iter().map(|x| (x / m_all - 1.0) * (x / m_all - 1.0)).sum::<f64>() / (all.len() - 1) as f64).sqrt();
        // two groups of n histories each: a difference of their means stands two standard errors clear
        let n10 = (2.0 * 2.0 * 2.0 * sd * sd / (0.10 * 0.10)).ceil();
        println!(
            "what the wage buys over the last ten years: the coins {:+.1}% at the mean against the untouched game; one history's spread about the {} histories' mean {:.1}%; a difference of 10% between two groups of n histories each stands two standard errors clear at n = {n10:.0}",
            100.0 * mean,
            all.len(),
            100.0 * sd
        );
        // ---- where the wage parts: the coin furthest from the untouched game at the end
        if let Some(r) = coins.iter().max_by(|a, b| rel(end10(a), end10(base)).abs().total_cmp(&rel(end10(b), end10(base)).abs())) {
            let first = r.years.iter().zip(&base.years).find(|(a, b)| rel(a.real, b.real).abs() > 0.02).map(|(a, _)| a.year);
            let ten = |run: &Run, y: i64| {
                let v: Vec<f64> = run.years.iter().filter(|x| x.year > y - 10 && x.year <= y).map(|x| x.real).collect();
                if v.len() < 10 { f64::NAN } else { v.iter().sum::<f64>() / 10.0 }
            };
            // from where the ten years' mean parts by 2% and stays parted
            let stays = (from + 9..=to).find(|&y| (y..=to).all(|z| rel(ten(r, z), ten(base, z)).abs() > 0.02));
            println!();
            println!("== where the wage parts: {} (its ten years' mean {:+.1}% at the end)", r.name, 100.0 * rel(end10(r), end10(base)));
            println!("first year what the wage buys differs by more than 2%: {}; the ten years' mean parted by 2% for good from {}", first.map_or("never".into(), |y| y.to_string()), stays.map_or("never".into(), |y| y.to_string()));
            for &y in first.iter().chain(stays.iter()) {
                // the towns that differ most that year, and the news of that year and the two before in one and not the other
                let (a, b) = (r.years.iter().find(|x| x.year == y).unwrap(), base.years.iter().find(|x| x.year == y).unwrap());
                let mut td: Vec<(usize, f64, f64)> = (0..a.pops.len().max(b.pops.len())).map(|t| (t, a.pops.get(t).copied().unwrap_or(0.0), b.pops.get(t).copied().unwrap_or(0.0))).collect();
                td.sort_by(|x, z| (z.1 - z.2).abs().total_cmp(&(x.1 - x.2).abs()));
                println!("  {y}: wage buys {:+.1}%; the towns that differ most (coin / untouched): {}", 100.0 * rel(a.real, b.real), td.iter().take(4).map(|&(t, x, z)| format!("{} {:.0} / {:.0}", r.names.get(t).or(base.names.get(t)).map_or("?", |s| s.as_str()), x, z)).collect::<Vec<_>>().join(", "));
                let window = |run: &Run| -> Vec<(i64, String, String)> { run.news.iter().filter(|e| e.0 >= (y - 2) as f64 && e.0 < (y + 1) as f64 && e.1 != "hand").map(|e| (e.0.floor() as i64, e.1.clone(), e.2.clone())).collect() };
                let (na, nb) = (window(r), window(base));
                let only = |x: &[(i64, String, String)], z: &[(i64, String, String)]| -> Vec<String> { x.iter().filter(|e| !z.contains(e)).map(|e| format!("{} {}: {}", e.0, e.1, e.2)).collect() };
                println!("    news in {} and not the untouched game, {}-{}:", r.name, y - 2, y);
                for l in only(&na, &nb).iter().take(14) {
                    println!("      {l}");
                }
                println!("    news in the untouched game and not {}:", r.name);
                for l in only(&nb, &na).iter().take(14) {
                    println!("      {l}");
                }
            }
        }
    }

    // ---- the ruler's reading
    println!();
    let at = |r: &Run, n: i64| {
        let year = from + n - 1;
        let (a, b) = (r.years.iter().find(|y| y.year == year), base.years.iter().find(|y| y.year == year));
        match (a, b) {
            (Some(a), Some(b)) => format!("{:+.2}% / {:+.2}%", 100.0 * rel(a.people, b.people), 100.0 * rel(a.real, b.real)),
            _ => "-".into(),
        }
    };
    let find = |name: &str| runs.iter().find(|r| r.name == name);
    let mut line = format!("the ruler, planet {seed} {start} {} from {from}, people / what the wage buys:", settings.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" "));
    for n in [10, 25, 50, 100] {
        line.push_str(&format!(" | {n} y: butterfly {} law {}", find("coin").map_or("-".into(), |r| at(r, n)), find("law").map_or("-".into(), |r| at(r, n))));
    }
    println!("{line}");
    // the same over ten years' means (the years n-9 to n), which reads a level
    // and not the phase of the region's own swings from year to year
    let at10 = |r: &Run, n: i64| {
        let span = |run: &Run, f: fn(&Year) -> f64| {
            let v: Vec<f64> = run.years.iter().filter(|y| y.year > from + n - 11 && y.year <= from + n - 1).map(f).collect();
            if v.len() < 10 { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 }
        };
        let (p, q) = (rel(span(r, |y| y.people), span(base, |y| y.people)), rel(span(r, |y| y.real), span(base, |y| y.real)));
        if p.is_finite() { format!("{:+.2}% / {:+.2}%", 100.0 * p, 100.0 * q) } else { "-".into() }
    };
    let mut line = format!("the ruler over ten years' means, planet {seed} {start} {} from {from}, people / what the wage buys:", settings.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" "));
    for n in [10, 25, 50, 100] {
        line.push_str(&format!(" | {n} y: butterfly {} law {}", find("coin").map_or("-".into(), |r| at10(r, n)), find("law").map_or("-".into(), |r| at10(r, n))));
    }
    println!("{line}");
    // the untouched game's own swing: what the wage buys, a year over the year before
    let swing: Vec<f64> = base.years.windows(2).map(|w| rel(w[1].real, w[0].real).abs()).collect();
    if !swing.is_empty() {
        let mut s = swing.clone();
        s.sort_by(f64::total_cmp);
        println!("the untouched game's own swing in what the wage buys, a year on the year before: median {:.1}%, a tenth of years over {:.1}%", 100.0 * s[s.len() / 2], 100.0 * s[s.len() * 9 / 10]);
    }
    // `csv=PATH`: every copy's every year
    if let Some(csv) = named("csv") {
        let mut out = String::from("copy,year,people,wage,real,grain,works,largest,towns,in_towns,made\n");
        for r in &runs {
            for y in &r.years {
                out.push_str(&format!("{},{},{},{},{},{},{},{},{},{},{}\n", r.name, y.year, y.people, y.wage, y.real, y.grain, y.works, y.largest, y.towns, y.in_towns, y.made));
            }
        }
        std::fs::write(&csv, out).expect("the csv");
    }
    for r in &runs {
        eprintln!("{}: {:.0} s by the clock", r.name, r.cpu);
    }
}

/// The parts whose fingerprints differ between two readings.
fn differing(a: &[(&'static str, u64)], b: &[(&'static str, u64)]) -> Vec<&'static str> {
    a.iter().zip(b).filter(|(x, y)| x.1 != y.1).map(|(x, _)| x.0).collect()
}

/// The first reading (0: just after the edit; k: after k months) in which a part differs, and which.
fn first_month(r: &Run, base: &Run) -> Option<(usize, Vec<&'static str>)> {
    (0..r.months.len().min(base.months.len())).find_map(|k| {
        let d = differing(&r.months[k], &base.months[k]);
        (!d.is_empty()).then_some((k, d))
    })
}
