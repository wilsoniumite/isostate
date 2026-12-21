//! A history played year by year with the turn timed (turn_times.rs), each
//! year's steps written as a row of a table: where a late year's time goes
//! (year-fast, 21 December 2026; docs/designs/speed.md).
//!
//! Each row holds the year, its people, the works' records (alive, and every
//! record the state holds, the closed among them), the towns, the year's
//! processor seconds (all the program's threads) and the clock's, and then
//! every step's processor seconds. A save is written at each year asked for
//! (`--saves`), and its writing timed. The history stops once a year passes
//! `--cap` processor seconds.
//!
//!     ISOSTATE_THREADS=1 cargo run --profile work -p isostate-core --example year_parts -- \
//!         --seed 7 --start half --to 2050 --out DIR/p7.tsv [--saves DIR --at 1800,1850] [--cap 120]
//!     ... --example year_parts -- --open DIR/p7-half-1850.isosave --years 3 --out DIR/p7-1850.tsv
//!
//! `--open` plays on from a save instead (its own build's saves only).
//! `--keep-yearly FILE` saves every year as the game's window does (a copy
//! of the game taken, then written with what the last save packed), and
//! writes the copy's and the writing's processor seconds in `save_cpu` as
//! `copy+write`.
#![allow(non_snake_case)]
use std::io::Write;
use std::time::Instant;

use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Switches};
use isostate_core::state_file::Packed;
use isostate_core::turn_times::{self, process_cpu_seconds};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    // the timer on, its lines kept off stderr: the table holds them
    if std::env::var("ISOSTATE_TURN_TIMES").is_err() {
        // SAFETY: set before any other thread is started
        unsafe { std::env::set_var("ISOSTATE_TURN_TIMES", "quiet") };
    }
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let to: i64 = arg("--to").map_or(2050, |s| s.parse().expect("a year"));
    let cap: f64 = arg("--cap").map_or(120.0, |s| s.parse().expect("seconds"));
    let saves = arg("--saves").map(std::path::PathBuf::from);
    let at: Vec<i64> = arg("--at").map_or_else(Vec::new, |s| s.split(',').map(|y| y.parse().expect("a year")).collect());
    let out = arg("--out").expect("--out FILE");
    let mut g = match arg("--open") {
        Some(path) => {
            let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(&path)).expect("the save");
            g
        }
        None => Game::begin_with(Rules::Game, seed, 0, to, &start, Switches::default(), &Default::default()).expect("a start"),
    };
    let years: Option<i64> = arg("--years").map(|s| s.parse().expect("a count"));
    let last = years.map_or(to, |n| g.last_year() + n);
    let mut file = std::io::BufWriter::new(std::fs::File::create(&out).expect("the table"));
    let mut head = false;
    let keep_yearly = arg("--keep-yearly").map(std::path::PathBuf::from);
    let mut packed = Packed::default();
    while g.last_year() < last {
        let (c0, t0) = (process_cpu_seconds(), Instant::now());
        if let Err(e) = g.year() {
            eprintln!("{}: {e}", g.last_year() + 1);
            break;
        }
        g.turn();
        let (cpu, clock) = (process_cpu_seconds() - c0, t0.elapsed().as_secs_f64());
        let year = g.last_year();
        let st = &g.sim.st;
        let people: f64 = (0..st.pop.len()).filter(|&t| st.town_active.get(t).copied().unwrap_or(false)).map(|t| st.pop[t]).sum();
        let alive = (0..st.F_count.min(st.f_alive.len())).filter(|&f| st.f_alive[f]).count();
        let towns = st.town_active.iter().filter(|&&a| a).count();
        let parts = turn_times::last_year();
        if !head {
            write!(file, "year\tpeople\tworks\trecords\ttowns\tcpu\tclock\tsave_cpu").unwrap();
            for p in &parts {
                write!(file, "\t{}", p.name).unwrap();
            }
            write!(file, "\tupdate_transport_calls").unwrap();
            writeln!(file).unwrap();
            head = true;
        }
        let mut save_cpu = 0.0;
        let mut copy_cpu = 0.0;
        if let Some(path) = &keep_yearly {
            let c = process_cpu_seconds();
            let copy = Box::new(g.clone());
            copy_cpu = process_cpu_seconds() - c;
            let c = process_cpu_seconds();
            packed = save::write_file(path, &copy, "year_parts", true, None, 0, &packed).expect("a save");
            save_cpu = process_cpu_seconds() - c;
        }
        if let Some(dir) = &saves {
            if at.contains(&year) {
                std::fs::create_dir_all(dir).expect("the saves' folder");
                let path = dir.join(format!("p{seed}-{start}-{year}.isosave"));
                let c = process_cpu_seconds();
                save::write_file(&path, &g, "year_parts", false, None, 0, &Packed::default()).expect("a save");
                save_cpu = process_cpu_seconds() - c;
            }
        }
        let save_col = if keep_yearly.is_some() { format!("{copy_cpu:.3}+{save_cpu:.3}") } else { format!("{save_cpu:.3}") };
        let st = &g.sim.st;
        write!(file, "{year}\t{people:.0}\t{alive}\t{}\t{towns}\t{cpu:.3}\t{clock:.3}\t{save_col}", st.F_count).unwrap();
        for p in &parts {
            write!(file, "\t{:.4}", p.cpu).unwrap();
        }
        // (the cost graph is made once in `yearly` and once for each town the founding tries)
        write!(file, "\t{}", parts.iter().find(|p| p.name == "update_transport").map_or(0, |p| p.calls)).unwrap();
        writeln!(file).unwrap();
        file.flush().unwrap();
        println!("{year}: {cpu:.2} s of processor, {clock:.2} s by the clock, {people:.0} people, {alive} works of {} records, {towns} towns; saved {save_col}", st.F_count);
        if years.is_some() && g.last_year() == last {
            // the history's fingerprint (`save::check`), to hold two builds to the same game
            let h = save::check(&g.sim).bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3));
            println!("check {h:016x}");
        }
        if cpu > cap {
            println!("stopped: {year} took {cpu:.1} processor seconds, over the cap of {cap}");
            break;
        }
    }
}
