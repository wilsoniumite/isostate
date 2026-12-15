//! The builder's search with the level in its state (One cost of ground,
//! stage 4b; docs/rules/courses.md, "The builder's way"), measured: each
//! island is played under the game's rules with six families, and it writes
//! every built course found (its search's sum beside its bill, its earth, its
//! weight), the true line's probe in the years asked, the money put in hand
//! for trunk roads by decade, and the run's wall seconds. The same source
//! builds against the code before the stage and after it, so that the two
//! programs can be run side by side under one load.
//!
//!     cargo run --profile work -p isostate-core --example level_search -- [--seeds 1-8]
//!         [--start settled,landfall] [--years 1850,1900,1950,2050] [--jobs 8]
//!         [--out DIR] [--link SEED:LINK]
//!
//! It writes `bills.csv`, `probe.csv` and `money.csv` under `--out`, and
//! with `--link` prints that link's courses and bills on that island (settled).
#![allow(non_snake_case)]

use isostate_globe::m;
use std::fmt::Write as _;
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seeds = list(&arg("--seeds").unwrap_or("1-8".into()));
    let years: Vec<i64> = list(&arg("--years").unwrap_or("1850,1900,1950,2050".into())).into_iter().map(|y| y as i64).collect();
    let starts: Vec<&'static str> = arg("--start").unwrap_or("settled,landfall".into()).split(',').map(|s| if s == "landfall" { "landfall" } else { "settled" }).collect();
    let jobs_n: usize = arg("--jobs").map(|s| s.parse().unwrap()).unwrap_or(8);
    let out = arg("--out");
    let watch: Option<(u64, u32)> = arg("--link").map(|s| {
        let (a, b) = s.split_once(':').expect("--link SEED:LINK");
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let to = *years.iter().max().unwrap();
    let mut jobs = Vec::new();
    for &start in &starts {
        for &seed in &seeds {
            jobs.push((seed, start));
        }
    }
    let next = AtomicUsize::new(0);
    let bills = Mutex::new(String::from("start,seed,link,year,kind,km,weight,sum0,bill0,sum1,bill1,sum2,bill2,earth,kept,build,steep\n"));
    let probes = Mutex::new(String::from("start,seed,year,km_lane,km_turnpike,km_trunk,km,corners,steep_km,steep_corners,mid_km,mid_near_km,mid_shared_km,edge,droppable,droppable_built\n"));
    let decades: Vec<i64> = (1900..=to).step_by(10).collect();
    let searched = Mutex::new(String::from("start,seed,kind,links,states,secs\n"));
    let money = Mutex::new(format!("start,seed,secs,routes,{}\n", decades.iter().map(|d| format!("put_{d}")).collect::<Vec<_>>().join(",")));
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
                let mut s = sim::start(&P, default_content());
                let mut rows = String::new();
                while s.year <= s.end_year {
                    let year = s.year;
                    sim::run_year(&mut s).expect("money is conserved");
                    if years.contains(&year) {
                        let p: LineProbe = courses::probe(&mut s.st);
                        let built: Vec<u32> = s.st.wc.courses.iter().filter(|(l, c)| c.kind != courses::LANE && s.st.wc.drawn[**l as usize]).map(|(&l, _)| l).collect();
                        let dropb: usize = built.iter().map(|&l| courses::droppable(&mut s.st, l)).sum();
                        let km = km_by_kind(&s.st);
                        let _ = writeln!(rows, "{start},{seed},{year},{:.3},{:.3},{:.3},{:.3},{},{:.3},{},{:.3},{:.3},{:.3},{},{},{}", km[0], km[1], km[2], p.km, p.corners, p.steep_km, p.steep_corners, p.mid_km, p.mid_near_km, p.mid_shared_km, s.st.wc.edge, p.droppable, dropb);
                    }
                    if watch.is_some_and(|(ws, _)| ws == seed && start == "settled") {
                        let l = watch.unwrap().1;
                        if let Some(c) = s.st.wc.courses.get(&l) {
                            if c.year as i64 == year {
                                eprintln!("island {seed} {start} {year}: link {l} {} course {:?} levels {:?}", courses::KINDS[c.kind as usize], c.pts.iter().map(|&p| CourseBook::at(p)).collect::<Vec<_>>(), c.levels);
                                for b in s.st.wc.bills.iter().filter(|b| b.link == l && b.year as i64 == year) {
                                    eprintln!("  bill {b:?}");
                                }
                            }
                        }
                    }
                }
                let secs = t0.elapsed().as_secs_f64();
                let st = &s.st;
                let mut b = String::new();
                for x in &st.wc.bills {
                    let _ = writeln!(b, "{start},{seed},{},{},{},{:.4},{:.1},{},{},{},{},{},{},{:.1},{},{},{}", x.link, x.year, x.kind, x.km, x.weight, x.sum[0], x.bill[0], x.sum[1], x.bill[1], x.sum[2], x.bill[2], x.earth, x.kept, x.build, x.steep_ends as u8);
                }
                let dec = |y: i64| decades.iter().rposition(|&d| y >= d);
                let mut put = vec![0.0; decades.len()];
                for r in &st.hw.routes {
                    if let Some(i) = dec(r.year) {
                        put[i] += r.cost;
                    }
                }
                eprintln!("island {seed} {start}: {secs:.0} s, {} built courses, {} routes", st.wc.bills.len(), st.hw.routes.len());
                let mut sr = String::new();
                for (k, x) in st.wc.searched.iter().enumerate() {
                    let _ = writeln!(sr, "{start},{seed},{},{},{},{:.4}", courses::KINDS[k], x.links, x.states, x.secs);
                }
                searched.lock().unwrap().push_str(&sr);
                bills.lock().unwrap().push_str(&b);
                probes.lock().unwrap().push_str(&rows);
                let _ = writeln!(money.lock().unwrap(), "{start},{seed},{secs:.1},{},{}", st.hw.routes.len(), put.iter().map(|v| format!("{v:.6e}")).collect::<Vec<_>>().join(","));
            });
        }
    });
    if let Some(dir) = out {
        std::fs::create_dir_all(&dir).expect("the folder is made");
        std::fs::write(format!("{dir}/bills.csv"), bills.into_inner().unwrap()).unwrap();
        std::fs::write(format!("{dir}/probe.csv"), probes.into_inner().unwrap()).unwrap();
        std::fs::write(format!("{dir}/money.csv"), money.into_inner().unwrap()).unwrap();
        std::fs::write(format!("{dir}/searched.csv"), searched.into_inner().unwrap()).unwrap();
    }
}
