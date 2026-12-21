//! What a game holds in memory as it is played (docs/designs/memory.md): the
//! default game (planet 7, half settled) played year by year with no window,
//! and at each year asked for, the process's private bytes beside what each
//! part of the game weighs as it stands (state_file.rs `parts`: every number
//! as its bytes, every list as long as it is), the largest first.
//!
//!     cargo run --profile work -p isostate-core --example memory_weight -- half 1760,1800,1850,1900 [density]
//!
//! The parts of the state, of the run (`Sim`) and of the record are listed
//! together; a list's spare room (its capacity past its length) is not
//! counted, so the private bytes less the parts' sum is that room, the
//! content's tables kept outside the game, and what the allocator holds.
#![allow(non_snake_case)]

use std::time::Instant;

use isostate_core::params::Rules;
use isostate_core::save::{Game, Switches};
use isostate_core::state_file::Keep;

#[cfg(windows)]
fn private_bytes() -> (u64, u64) {
    use std::ffi::c_void;
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        page_faults: u32,
        peak_working_set: usize,
        working_set: usize,
        peak_paged_pool: usize,
        paged_pool: usize,
        peak_non_paged_pool: usize,
        non_paged_pool: usize,
        pagefile: usize,
        peak_pagefile: usize,
        private: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut Counters, cb: u32) -> i32;
    }
    let mut c = Counters { cb: std::mem::size_of::<Counters>() as u32, ..Default::default() };
    // SAFETY: the counters are the size they say they are, and the process is this one
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (c.private as u64, c.working_set as u64)
}

#[cfg(not(windows))]
fn private_bytes() -> (u64, u64) {
    (0, 0)
}

fn mb(b: u64) -> String {
    format!("{:.1}", b as f64 / 1048576.0)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start = args.get(1).cloned().unwrap_or_else(|| "half".into());
    let years: Vec<i64> = args.get(2).map_or("1800".into(), |s| s.clone()).split(',').map(|y| y.parse().unwrap()).collect();
    let mut island = isostate_core::island::Island::default();
    if let Some(d) = args.get(3) {
        island = isostate_core::island::Island::parse(&format!("density={d}")).expect("an island's settings");
    }
    let last_year = *years.iter().max().unwrap();
    let t0 = Instant::now();
    let mut g = Game::begin_with(Rules::Game, 7, 0, isostate_core::save::LATEST_YEAR, &start, Switches::default(), &island).unwrap();
    let (p, w) = private_bytes();
    println!("== begun in {:.0} s: private {} MB, working set {} MB", t0.elapsed().as_secs_f64(), mb(p), mb(w));
    let mut before: std::collections::BTreeMap<String, usize> = Default::default();
    for &year in &years {
        while g.last_year() + 1 < year {
            g.year().unwrap();
            g.turn();
        }
        let (p, w) = private_bytes();
        let mut parts: Vec<(String, usize)> = Vec::new();
        for (name, bytes) in g.sim.parts() {
            if name != "st" && name != "rec" {
                parts.push((format!("sim.{name}"), bytes.len()));
            }
        }
        for (name, bytes) in g.sim.st.parts() {
            parts.push((format!("st.{name}"), bytes.len()));
        }
        for (name, bytes) in g.sim.rec.parts() {
            parts.push((format!("rec.{name}"), bytes.len()));
        }
        let total: usize = parts.iter().map(|p| p.1).sum();
        println!(
            "== {start} at the turn into {year}, played in {:.0} s: private {} MB, working set {} MB, the parts {} MB",
            t0.elapsed().as_secs_f64(),
            mb(p),
            mb(w),
            mb(total as u64)
        );
        parts.sort_by_key(|p| std::cmp::Reverse(p.1));
        for (name, n) in parts.iter().take(30) {
            let was = before.get(name).copied().unwrap_or(0);
            println!("  {name:>28}: {:>9} MB  (+{:.1})", mb(*n as u64), (*n as f64 - was as f64) / 1048576.0);
        }
        before = parts.into_iter().collect();
    }
    // `ISOSTATE_MEMORY_SAVE=FILE`: the game at the last year asked for, saved there, to be opened in the viewer
    if let Some(path) = std::env::var_os("ISOSTATE_MEMORY_SAVE") {
        isostate_core::save::write_file(std::path::Path::new(&path), &g, "memory", false, None, 0, &Default::default()).unwrap();
        println!("saved in {}", std::path::Path::new(&path).display());
    }
}
