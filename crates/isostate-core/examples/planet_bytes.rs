//! A planet's bytes, to set the planet one system makes beside another's
//! (the planets are meant to be the same to the byte on Windows, Linux and the
//! Mac: docs/designs/globe.md, "The same planet everywhere").
//!
//!     cargo run --profile work -p isostate-core --example planet_bytes -- SEEDS DIR
//!
//! SEEDS is `7` or `1-8` or `7,3`. Each planet is made as a release carries it
//! (`globeland::make_carried`, no knob turned, nothing read from the planets
//! kept on disk), its two files written into DIR, and one line printed for
//! each file: its name, its size in bytes and its 64-bit FNV-1a hash. Then the
//! game's land is built from the area as the game builds it
//! (`globeland::build`, under `default_params()`), and one more line gives the
//! hash of the whole `World` as `{:?}` writes it (Rust's own writing of
//! numbers, the same everywhere) and the first towns' cells, so that a
//! difference in the land made from the same planet is seen too.
#![allow(non_snake_case)]
use std::fmt::Write as _;

use isostate_core::globeland::{self, GlobeParams};
use isostate_core::params::default_params;

fn seeds(s: &str) -> Vec<u64> {
    match s.split_once('-') {
        Some((a, b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect(),
        None => s.split(',').map(|v| v.parse().unwrap()).collect(),
    }
}

/// 64-bit FNV-1a, fed as it goes.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn feed(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= x as u64;
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

impl std::fmt::Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.feed(s.as_bytes());
        Ok(())
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(which), Some(dir)) = (args.first(), args.get(1)) else {
        eprintln!("usage: planet_bytes SEEDS DIR");
        std::process::exit(2);
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let P = default_params();
    for seed in seeds(which) {
        let t = std::time::Instant::now();
        let files = globeland::make_carried(seed, &GlobeParams::game()).unwrap_or_else(|e| panic!("planet {seed}: {e}"));
        for (name, bytes) in &files {
            std::fs::write(dir.join(name), bytes).unwrap();
            let mut h = Fnv::new();
            h.feed(bytes);
            println!("planet {seed}: {name} {} bytes fnv {:016x}", bytes.len(), h.0);
        }
        let a = globeland::from_bytes(&files[0].1).expect("the area reads back");
        let w = globeland::build(&a, seed, P.W, P.H, P.n_towns, &P.land);
        let mut h = Fnv::new();
        write!(h, "{w:?}").unwrap();
        println!("planet {seed}: the game's land fnv {:016x}, first towns at cells {:?} ({:.0} s)", h.0, w.town_sites, t.elapsed().as_secs_f64());
    }
}
