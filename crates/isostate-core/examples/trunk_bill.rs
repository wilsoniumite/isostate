//! The trunk road's bill and the ways' planned move (One cost of ground,
//! stage 4; docs/rules/courses.md and docs/rules/highways.md), measured: each
//! island is played under the game's rules with six families, and in the
//! years asked the drawn courses are summed by kind (km of lane, turnpike and
//! trunk road) and probed (`courses::probe`); over the run, the money the
//! treasury put in hand for trunk roads by decade, the year of the first
//! trunk road, and the run's wall seconds a year. The same source builds
//! against the code before the move and after it, so the two programs can be
//! run side by side under one load.
//!
//!     cargo run --profile work -p isostate-core --example trunk_bill -- [--seeds 1-8]
//!         [--start settled,landfall] [--years 1850,1900,1950,2050] [--jobs 8]
//!         [--trunk-from YEAR] [--out FILE.csv] [--hills N]
//!
//! It writes one row for each island and year to `--out`, and the run's
//! trunk money by decade to `--out` with `-money` before its extension.
//! With `--hills N` it names, for each island, the N trunk roads' courses
//! that moved the most earth a km, with where they run: a trunk road over a
//! hill, for a picture.
#![allow(non_snake_case)]

use isostate_globe::m;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use isostate_core::courses::{self, CourseBook, LineProbe};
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

/// Km of drawn course by kind (lane, turnpike, trunk road).
fn km_by_kind(st: &State) -> [f64; 3] {
    let mut km = [0.0; 3];
    for (&l, c) in &st.wc.courses {
        if !st.wc.drawn.get(l as usize).copied().unwrap_or(false) {
            continue;
        }
        let len: f64 = c.pts.windows(2).map(|p| {
            let (a, b) = (CourseBook::at(p[0]), CourseBook::at(p[1]));
            m::hypot((b.0 - a.0) as f64, (b.1 - a.1) as f64) * 2.0
        }).sum();
        km[(c.kind as usize).min(2)] += len;
    }
    km
}

struct Row {
    seed: u64,
    start: &'static str,
    year: i64,
    km: [f64; 3],
    probe: LineProbe,
}

struct Money {
    seed: u64,
    start: &'static str,
    /// money put in hand for trunk roads (the routes' reckoned cost), by decade from 1900
    put: Vec<f64>,
    /// the treasury's works paid, by decade
    paid: Vec<f64>,
    /// the first trunk road open, and the first put in hand
    first_open: f64,
    first_hand: f64,
    routes: usize,
    secs_year: f64,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seeds = list(&arg("--seeds").unwrap_or("1-8".into()));
    let years: Vec<i64> = list(&arg("--years").unwrap_or("1850,1900,1950,2050".into())).into_iter().map(|y| y as i64).collect();
    let starts: Vec<&'static str> = arg("--start").unwrap_or("settled,landfall".into()).split(',').map(|s| if s == "landfall" { "landfall" } else { "settled" }).collect();
    let jobs_n: usize = arg("--jobs").map(|s| s.parse().unwrap()).unwrap_or(8);
    let trunk_from: Option<i64> = arg("--trunk-from").map(|s| s.parse().unwrap());
    let hills: usize = arg("--hills").map(|s| s.parse().unwrap()).unwrap_or(0);
    let to = *years.iter().max().unwrap();
    let mut jobs = Vec::new();
    for &start in &starts {
        for &seed in &seeds {
            jobs.push((seed, start));
        }
    }
    let next = AtomicUsize::new(0);
    let rows: Mutex<Vec<Row>> = Mutex::new(Vec::new());
    let money: Mutex<Vec<Money>> = Mutex::new(Vec::new());
    let decades: Vec<i64> = (1900..=to).step_by(10).collect();
    std::thread::scope(|sc| {
        for _ in 0..jobs_n.min(jobs.len()) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                let Some(&(seed, start)) = jobs.get(k) else { break };
                let t0 = Instant::now();
                let mut P = default_params();
                P.seed = seed;
                P.n_families = 6;
                P.end_year = Some(to);
                if start == "landfall" {
                    isostate_core::landfall::landfall(&mut P);
                }
                if let Some(y) = trunk_from {
                    P.highways.trunk_from = y;
                }
                let mut s = sim::start(&P, default_content());
                let y0 = s.year;
                let mut mine = Vec::new();
                while s.year <= s.end_year {
                    let year = s.year;
                    sim::run_year(&mut s).expect("money is conserved");
                    if years.contains(&year) {
                        let probe = courses::probe(&mut s.st);
                        mine.push(Row { seed, start, year, km: km_by_kind(&s.st), probe });
                    }
                }
                let secs = t0.elapsed().as_secs_f64();
                let st = &s.st;
                let dec = |y: i64| decades.iter().rposition(|&d| y >= d);
                let mut put = vec![0.0; decades.len()];
                for r in &st.hw.routes {
                    if let Some(i) = dec(r.year) {
                        put[i] += r.cost;
                    }
                }
                let mut paid = vec![0.0; decades.len()];
                for y in &st.hw.years {
                    if let Some(i) = dec(y.year) {
                        paid[i] += y.paid;
                    }
                }
                let first_open = st.hw.trunk.iter().copied().filter(|&y| y != highways::NOT).min().map_or(f64::NAN, |y| y as f64);
                let first_hand = st.hw.routes.iter().map(|r| r.year).min().map_or(f64::NAN, |y| y as f64);
                eprintln!("island {seed} {start}: {secs:.0} s, first trunk road in hand {first_hand}, open {first_open}, {} routes", st.hw.routes.len());
                // the trunk roads' courses that moved the most earth a km, still kept
                let mut cut: Vec<&courses::Bill> = st.wc.bills.iter().filter(|b| b.kind == courses::TRUNK && b.km > 0.0 && st.wc.courses.get(&b.link).is_some_and(|c| c.kind == courses::TRUNK && c.year == b.year)).collect();
                cut.sort_by(|a, b| (b.earth / b.km).total_cmp(&(a.earth / a.km)));
                for b in cut.iter().take(hills) {
                    let c = &st.wc.courses[&b.link];
                    let (p, q) = (CourseBook::at(c.pts[0]), CourseBook::at(*c.pts.last().unwrap()));
                    eprintln!("  island {seed} {start}: link {} found {}, {:.2} km, {:.0} m3 a km, build {:.0} hand-months, from {:.2},{:.2} to {:.2},{:.2}, levels {:?}", b.link, b.year, b.km, b.earth / b.km, b.build, p.0, p.1, q.0, q.1, c.levels);
                }
                money.lock().unwrap().push(Money { seed, start, put, paid, first_open, first_hand, routes: st.hw.routes.len(), secs_year: secs / (to - y0 + 1) as f64 });
                rows.lock().unwrap().extend(mine);
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|r| (r.start, r.year, r.seed));
    let mut money = money.into_inner().unwrap();
    money.sort_by_key(|m| (m.start, m.seed));
    println!("| start | year | km lane | km turnpike | km trunk | corners a km | corners a km on steep ground | shared within 31 m, away from ends |");
    println!("|---|---|---|---|---|---|---|---|");
    for &start in &starts {
        for &year in &years {
            let (mut km, mut t) = ([0.0; 3], LineProbe::default());
            for r in rows.iter().filter(|r| r.start == start && r.year == year) {
                for i in 0..3 {
                    km[i] += r.km[i];
                }
                t.km += r.probe.km;
                t.corners += r.probe.corners;
                t.steep_km += r.probe.steep_km;
                t.steep_corners += r.probe.steep_corners;
                t.mid_km += r.probe.mid_km;
                t.mid_shared_km += r.probe.mid_shared_km;
            }
            println!("| {start} | {year} | {:.0} | {:.0} | {:.0} | {:.2} | {:.2} | {:.3} |", km[0], km[1], km[2], t.corners as f64 / t.km.max(1e-9), t.steep_corners as f64 / t.steep_km.max(1e-9), t.mid_shared_km / t.mid_km.max(1e-9));
        }
    }
    println!();
    println!("| start | island | first trunk road in hand | open | routes | s a year | {} |", decades.iter().map(|d| format!("put in hand {d}s")).collect::<Vec<_>>().join(" | "));
    println!("|---|---|---|---|---|---|{}", "---|".repeat(decades.len()));
    for m in &money {
        println!("| {} | {} | {} | {} | {} | {:.2} | {} |", m.start, m.seed, m.first_hand, m.first_open, m.routes, m.secs_year, m.put.iter().map(|v| format!("{:.3e}", v)).collect::<Vec<_>>().join(" | "));
    }
    if let Some(path) = arg("--out") {
        let mut csv = String::from("seed,start,year,km_lane,km_turnpike,km_trunk,km,corners,steep_km,steep_corners,mid_km,mid_shared_km\n");
        for r in &rows {
            let p = &r.probe;
            csv += &format!("{},{},{},{:.3},{:.3},{:.3},{:.3},{},{:.3},{},{:.3},{:.3}\n", r.seed, r.start, r.year, r.km[0], r.km[1], r.km[2], p.km, p.corners, p.steep_km, p.steep_corners, p.mid_km, p.mid_shared_km);
        }
        std::fs::write(&path, csv).expect("the table is written");
        let mut csv = format!("seed,start,first_hand,first_open,routes,secs_year,{},{}\n", decades.iter().map(|d| format!("put_{d}")).collect::<Vec<_>>().join(","), decades.iter().map(|d| format!("paid_{d}")).collect::<Vec<_>>().join(","));
        for m in &money {
            csv += &format!("{},{},{},{},{},{:.3},{},{}\n", m.seed, m.start, m.first_hand, m.first_open, m.routes, m.secs_year, m.put.iter().map(|v| format!("{v:.6e}")).collect::<Vec<_>>().join(","), m.paid.iter().map(|v| format!("{v:.6e}")).collect::<Vec<_>>().join(","));
        }
        std::fs::write(path.replace(".csv", "-money.csv"), csv).expect("the money is written");
    }
}
