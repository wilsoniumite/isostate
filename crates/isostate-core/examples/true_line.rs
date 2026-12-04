//! The true line (`docs/rules/courses.md`, "The true line"), probed: each
//! island is played under the game's rules with six families twice, with
//! `ways.true_line` off and on, and the courses drawn in the years asked are
//! measured (`courses::probe`): their corners a km, and those on ground
//! steeper than their kind's ruling grade; the share of their length within
//! one square (125 m) of another drawn course, all of it and away from their
//! own ends; and their corners that could be dropped for a lower price on the
//! true line. With `--rules off,line,carters` the carter's way (`ways.carters`,
//! stage 2) is played as a third rule, and the share of length shared with
//! another course (within a quarter of a square) is counted, with the courses
//! that touched their box's edge and those sought again with the carter's
//! refusals lifted.
//!
//!     cargo run --profile work -p isostate-core --example true_line -- [--seeds 1-8]
//!         [--start settled,landfall] [--years 1900,2050] [--jobs 8] [--out FILE.csv]
//!         [--rules off,line]
//!
//! It prints, for each start, year and rule, the islands summed, and writes
//! one row for each island to `--out`.
#![allow(non_snake_case)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use isostate_core::courses::{self, LineProbe};
use isostate_core::*;

fn list(s: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for part in s.split(',') {
        match part.split_once('-') {
            Some((a, b)) => out.extend(a.parse::<u64>().unwrap()..=b.parse::<u64>().unwrap()),
            None => out.push(part.parse().unwrap()),
        }
    }
    out
}

/// The `n` cells whose drawn courses have the most corners on ground steeper
/// than 1 in 12 (a lane's ruling), with their counts: where to point a
/// picture (`--hills N`, printed for the runs with the true line off).
fn most_corners(st: &State, n: usize, steep_only: bool) -> String {
    let w = st.world.W;
    let lf = st.world.landform.as_deref().unwrap();
    let land = crossings::OnLand { lf, w, h: st.world.H };
    let d = 0.5 / 16.0;
    let m = |x: f32, y: f32| crossings::metres_at(&land, x, y);
    let mut by: std::collections::BTreeMap<usize, usize> = Default::default();
    for (&l, c) in &st.wc.courses {
        if !st.wc.drawn[l as usize] {
            continue;
        }
        for &p in &c.pts[1..c.pts.len().saturating_sub(1).max(1)] {
            let (x, y) = courses::CourseBook::at(p);
            let grade = (m(x + d, y) - m(x - d, y)).hypot(m(x, y + d) - m(x, y - d)) / 125.0;
            if !steep_only || grade > 1.0 / 12.0 {
                *by.entry(y as usize * w + x as usize).or_default() += 1;
            }
        }
    }
    let mut v: Vec<(usize, usize)> = by.into_iter().collect();
    v.sort_by_key(|&(c, k)| (std::cmp::Reverse(k), c));
    v.iter().take(n).map(|&(c, k)| format!("({}.5,{}.5) {k}", c % w, c / w)).collect::<Vec<_>>().join(", ")
}

const RULES: [&str; 4] = ["off", "line", "carters", "builders"];

/// The builder's way's courses found so far (`CourseBook::bills`), summed:
/// how many, how many the search and the grader rank differently against
/// the straight line or the lane's course, how many kept one of those two
/// over the search's own, how many climb between ends steeper than their
/// ruling, and their km and earth.
#[derive(Clone, Copy, Debug, Default)]
struct Bills {
    graded: usize,
    differ: usize,
    differ_straight: usize,
    differ_lane: usize,
    kept_other: usize,
    steep_ends: usize,
    km: f64,
    earth: f64,
    earth_hm: f64,
    bill: f64,
    /// the search's sum and the bill of the courses the search found, where both are reckoned, and how many of those the bill finds more than twice the sum
    sum_found: f64,
    bill_found: f64,
    twice: usize,
}

fn bills(b: &[courses::Bill]) -> Bills {
    let mut t = Bills::default();
    // two prices rank two courses alike unless they order them differently by more than a thousandth
    let apart = |x: f32, y: f32| (x - y).abs() > 1e-3 * x.abs().max(y.abs());
    for r in b {
        t.graded += 1;
        let mut any = false;
        for i in 1..3 {
            let (s, g) = ((r.sum[0], r.sum[i]), (r.bill[0], r.bill[i]));
            if [s.0, s.1, g.0, g.1].iter().all(|v| v.is_finite()) && apart(s.0, s.1) && apart(g.0, g.1) && (s.0 < s.1) != (g.0 < g.1) {
                any = true;
                if i == 1 { t.differ_straight += 1 } else { t.differ_lane += 1 }
            }
        }
        t.differ += any as usize;
        t.kept_other += (r.kept != 0) as usize;
        t.steep_ends += r.steep_ends as usize;
        t.km += r.km as f64;
        t.earth += r.earth as f64;
        t.bill += r.bill[r.kept as usize] as f64;
        if r.sum[0].is_finite() && r.bill[0].is_finite() {
            t.sum_found += r.sum[0] as f64;
            t.bill_found += r.bill[0] as f64;
            t.twice += (r.bill[0] > 2.0 * r.sum[0]) as usize;
        }
    }
    t.earth_hm = t.earth / 110.0;
    t
}

struct Row {
    seed: u64,
    start: &'static str,
    /// 0 off, 1 the true line, 2 the carter's way
    on: usize,
    year: i64,
    probe: LineProbe,
    /// corners the true line dropped from the courses found so far
    dropped: usize,
    /// courses found so far whose way touched their box's edge, and sought again with the refusals lifted
    edge: usize,
    lifted: usize,
    /// the builder's way's courses so far
    bills: Bills,
    /// the run's wall seconds
    secs: f64,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seeds = list(&arg("--seeds").unwrap_or("1-8".into()));
    let years: Vec<i64> = list(&arg("--years").unwrap_or("1900,2050".into())).into_iter().map(|y| y as i64).collect();
    let starts: Vec<&'static str> = arg("--start").unwrap_or("settled,landfall".into()).split(',').map(|s| if s == "landfall" { "landfall" } else { "settled" }).collect();
    let jobs_n: usize = arg("--jobs").map(|s| s.parse().unwrap()).unwrap_or(8);
    let hills: usize = arg("--hills").map(|s| s.parse().unwrap()).unwrap_or(0);
    let rules: Vec<usize> = arg("--rules").unwrap_or("off,line".into()).split(',').map(|r| RULES.iter().position(|&x| x == r).expect("a rule: off, line, carters or builders")).collect();
    let to = *years.iter().max().unwrap();
    let mut jobs = Vec::new();
    for &start in &starts {
        for &seed in &seeds {
            for &on in &rules {
                jobs.push((seed, start, on));
            }
        }
    }
    let next = AtomicUsize::new(0);
    let rows: Mutex<Vec<Row>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..jobs_n.min(jobs.len()) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                let Some(&(seed, start, on)) = jobs.get(k) else { break };
                let t0 = Instant::now();
                let mut P = default_params();
                P.seed = seed;
                P.n_families = 6;
                P.end_year = Some(to);
                if start == "landfall" {
                    isostate_core::landfall::landfall(&mut P);
                }
                P.ways.true_line = on >= 1;
                P.ways.carters = on >= 2;
                P.ways.builders = on >= 3;
                let mut s = sim::start(&P, default_content());
                let mut mine = Vec::new();
                while s.year <= s.end_year {
                    let year = s.year;
                    sim::run_year(&mut s).expect("money is conserved");
                    if years.contains(&year) {
                        if hills > 0 {
                            eprintln!("island {seed} {start} {year} rule={}: the cells whose drawn courses have the most corners on ground steeper than 1 in 12: {}", RULES[on], most_corners(&s.st, hills, true));
                            eprintln!("island {seed} {start} {year} rule={}: every cell's corners: {}", RULES[on], most_corners(&s.st, usize::MAX, false));
                        }
                        let probe = courses::probe(&mut s.st);
                        mine.push(Row { seed, start, on, year, probe, dropped: s.st.wc.dropped, edge: s.st.wc.edge, lifted: s.st.wc.lifted.1, bills: bills(&s.st.wc.bills), secs: 0.0 });
                        if on >= 3 && hills > 0 {
                            // where to point a picture: the drawn built courses that move most earth,
                            // and those that were a lane before
                            let w = s.st.world.W;
                            let mut last: std::collections::BTreeMap<u32, &courses::Bill> = Default::default();
                            for b in &s.st.wc.bills {
                                last.insert(b.link, b);
                            }
                            let mut v: Vec<(&u32, &&courses::Bill)> = last.iter().filter(|(l, _)| s.st.wc.drawn[**l as usize]).collect();
                            v.sort_by(|a, b| b.1.earth.total_cmp(&a.1.earth));
                            let show = |(l, b): &(&u32, &&courses::Bill)| format!("({},{} slot {}) {} {} {:.0} m3 {:.2} km w {:.0} found {}", (**l / 4) as usize % w, (**l / 4) as usize / w, **l % 4, courses::KINDS[b.kind as usize], if b.bill[2].is_finite() { "was a lane" } else { "" }, b.earth, b.km, b.weight, b.year);
                            eprintln!("island {seed} {start} {year}: drawn built courses with most earth: {}", v.iter().take(hills).map(show).collect::<Vec<_>>().join("; "));
                            let up: Vec<String> = v.iter().filter(|(_, b)| b.bill[2].is_finite() && b.kind == courses::TRUNK).take(hills).map(show).collect();
                            eprintln!("island {seed} {start} {year}: drawn trunk roads that were lanes: {}", up.join("; "));
                        }
                        if on >= 3 {
                            let p = s.st.wc.prices;
                            eprintln!("island {seed} {start} {year}: the builder's prices, hand-months a km: surface turnpike {:.1} trunk {:.1}; haul a unit of weight a year turnpike {:.3e} trunk {:.3e}", p.surface[1], p.surface[2], p.haul[1], p.haul[2]);
                        }
                    }
                }
                let secs = t0.elapsed().as_secs_f64();
                eprintln!("island {seed} {start} rule={}: {secs:.0} s", RULES[on]);
                if on >= 3 {
                    if let Some(path) = arg("--bills") {
                        let mut csv = String::from("link,year,kind,km,weight,sum_found,sum_straight,sum_lane,bill_found,bill_straight,bill_lane,earth_m3,kept,steep_ends
");
                        for b in &s.st.wc.bills {
                            csv += &format!("{},{},{},{:.3},{:.1},{},{},{},{},{},{},{:.0},{},{}
", b.link, b.year, b.kind, b.km, b.weight, b.sum[0], b.sum[1], b.sum[2], b.bill[0], b.bill[1], b.bill[2], b.earth, b.kept, b.steep_ends as u8);
                        }
                        std::fs::write(format!("{path}-{seed}-{start}.csv"), csv).expect("the bills are written");
                    }
                }
                for mut r in mine {
                    r.secs = secs;
                    rows.lock().unwrap().push(r);
                }
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|r| (r.start, r.year, r.on, r.seed));
    println!("| start | year | rule | courses | km | corners a km | km on steep ground | corners on it a km | length within a square of another course | the same, away from its ends | of which shared (within 31 m) | courses that share | corners that could be dropped | corners dropped so far | courses at their box's edge so far | sought again across water (ferries) | km over standing water |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for &start in &starts {
        for &year in &years {
            for &on in &rules {
                let mut t = LineProbe::default();
                let (mut dropped, mut edge, mut lifted) = (0, 0, 0);
                for r in rows.iter().filter(|r| r.start == start && r.year == year && r.on == on) {
                    let p = &r.probe;
                    t.courses += p.courses;
                    t.km += p.km;
                    t.corners += p.corners;
                    t.steep_km += p.steep_km;
                    t.steep_corners += p.steep_corners;
                    t.near_km += p.near_km;
                    t.mid_km += p.mid_km;
                    t.mid_near_km += p.mid_near_km;
                    t.droppable += p.droppable;
                    t.mid_shared_km += p.mid_shared_km;
                    t.joining += p.joining;
                    t.water_km += p.water_km;
                    dropped += r.dropped;
                    edge += r.edge;
                    lifted += r.lifted;
                }
                println!(
                    "| {start} | {year} | {} | {} | {:.0} | {:.2} | {:.0} | {:.2} | {:.3} | {:.3} | {:.3} | {} | {} | {} | {} | {} | {:.1} |",
                    RULES[on],
                    t.courses,
                    t.km,
                    t.corners as f64 / t.km.max(1e-9),
                    t.steep_km,
                    t.steep_corners as f64 / t.steep_km.max(1e-9),
                    t.near_km / t.km.max(1e-9),
                    t.mid_near_km / t.mid_km.max(1e-9),
                    t.mid_shared_km / t.mid_km.max(1e-9),
                    t.joining,
                    t.droppable,
                    dropped,
                    edge,
                    lifted,
                    t.water_km
                );
            }
        }
    }
    if rules.contains(&3) {
        println!();
        println!("| start | year | built courses found so far | ranked differently by the search's sum and the bill | of them against the straight line | against the lane's course | kept the straight line or the lane's course | ends steeper than the ruling | km | earth, million m3 | earth, hand-months a km | bill, hand-months a km | the found courses' bills over their search's sums | found courses billed over twice their sum |");
        println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
        for &start in &starts {
            for &year in &years {
                let mut t = Bills::default();
                for r in rows.iter().filter(|r| r.start == start && r.year == year && r.on == 3) {
                    let b = &r.bills;
                    t.graded += b.graded;
                    t.differ += b.differ;
                    t.differ_straight += b.differ_straight;
                    t.differ_lane += b.differ_lane;
                    t.kept_other += b.kept_other;
                    t.steep_ends += b.steep_ends;
                    t.km += b.km;
                    t.earth += b.earth;
                    t.earth_hm += b.earth_hm;
                    t.bill += b.bill;
                    t.sum_found += b.sum_found;
                    t.bill_found += b.bill_found;
                    t.twice += b.twice;
                }
                println!("| {start} | {year} | {} | {} | {} | {} | {} | {} | {:.0} | {:.2} | {:.1} | {:.1} | {:.2} | {} |", t.graded, t.differ, t.differ_straight, t.differ_lane, t.kept_other, t.steep_ends, t.km, t.earth / 1e6, t.earth_hm / t.km.max(1e-9), t.bill / t.km.max(1e-9), t.bill_found / t.sum_found.max(1e-9), t.twice);
            }
        }
    }
    if let Some(path) = arg("--out") {
        let mut csv = String::from("seed,start,true_line,year,courses,km,corners,steep_km,steep_corners,near_km,mid_km,mid_near_km,mid_shared_km,joining,droppable,dropped,edge,lifted,water_km,run_s\n");
        for r in &rows {
            let p = &r.probe;
            csv += &format!(
                "{},{},{},{},{},{:.3},{},{:.3},{},{:.3},{:.3},{:.3},{:.3},{},{},{},{},{},{:.3},{:.1}\n",
                r.seed, r.start, RULES[r.on], r.year, p.courses, p.km, p.corners, p.steep_km, p.steep_corners, p.near_km, p.mid_km, p.mid_near_km, p.mid_shared_km, p.joining, p.droppable, r.dropped, r.edge, r.lifted, p.water_km, r.secs
            );
        }
        std::fs::write(&path, csv).expect("the table is written");
    }
}
