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
//! difference in the land made from the same planet is seen too. With
//! `PLANET_BYTES_PARTS=1` each part of the land gets a line of its own;
//! `--land FILE.bin SEED` prints those lines for a kept area.
//!
//!     ... --example planet_bytes -- --draw FILE.bin OUT.png [SEED]
//!
//! draws a kept area (as this build's format reads it): the whole planet's
//! small map three times over with the area's outline in red, beside the
//! area's ground node by node, with the first towns of the land built from it
//! as white squares when the planet's number is given.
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

/// The picture `--draw` makes of a kept area.
fn draw(a: &globeland::Area, towns: &[usize]) -> (usize, usize, Vec<u8>) {
    use isostate_globe::picture::height_colour;
    let k = 3;
    let (mw, mh) = (a.map_w * k, a.map_h * k);
    let (fw, fh) = (a.fw(), a.fh());
    let (w, h) = (mw + 8 + fw, mh.max(fh));
    let mut rgb = vec![255u8; w * h * 3];
    let put = |x: usize, y: usize, c: [u8; 3], rgb: &mut Vec<u8>| {
        if x < w && y < h {
            rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&c);
        }
    };
    for y in 0..mh {
        for x in 0..mw {
            let i = ((y / k) * a.map_w + x / k) * 3;
            put(x, y, [a.map_rgb[i], a.map_rgb[i + 1], a.map_rgb[i + 2]], &mut rgb);
        }
    }
    for &(fx, fy) in &a.outline {
        let (x, y) = ((fx * mw as f32) as usize, (fy * mh as f32) as usize);
        for d in 0..4 {
            put(x + d % 2, y + d / 2, [220, 30, 30], &mut rgb);
        }
    }
    for y in 0..fh {
        for x in 0..fw {
            let n = y * fw + x;
            let g = a.ground_m[n] as f64;
            let c = height_colour(if a.sea[n] { g.min(-1.0) } else { g.max(1.0) });
            put(mw + 8 + x, y, [c[0] as u8, c[1] as u8, c[2] as u8], &mut rgb);
        }
    }
    for &t in towns {
        let (cx, cy) = (t % a.w, t / a.w);
        for dy in 0..a.fine {
            for dx in 0..a.fine {
                put(mw + 8 + cx * a.fine + dx, cy * a.fine + dy, [255, 255, 255], &mut rgb);
            }
        }
    }
    (w, h, rgb)
}

/// The hash of each part of the land, for finding which differs: the
/// `World`'s fields, then its `Landform`'s.
fn parts(w: &isostate_core::world::World) -> Vec<(&'static str, u64)> {
    let h = |v: &dyn std::fmt::Debug| {
        let mut f = Fnv::new();
        write!(f, "{v:?}").unwrap();
        f.0
    };
    let mut out = vec![("land", h(&w.land)), ("h", h(&w.h)), ("terrain", h(&w.terrain)), ("down", h(&w.down)), ("acc", h(&w.acc)), ("river", h(&w.river)), ("navigable", h(&w.navigable)), ("coast", h(&w.coast)), ("fertility", h(&w.fertility)), ("pasture", h(&w.pasture)), ("forest_pot", h(&w.forest_pot)), ("rock", h(&w.rock)), ("clay", h(&w.clay)), ("ore", h(&w.ore)), ("coal", h(&w.coal)), ("jitter", h(&w.jitter)), ("town_sites", h(&w.town_sites)), ("forest0", h(&w.forest0))];
    if let Some(l) = w.landform.as_deref() {
        out.extend([("landform.height", h(&l.height)), ("landform.rock", h(&l.rock)), ("landform.lake_id", h(&l.lake_id)), ("landform.flow", h(&l.flow)), ("landform.wet", h(&l.wet)), ("landform.rivers", h(&l.rivers)), ("landform.oxbows", h(&l.oxbows)), ("landform.lakes", h(&l.lakes)), ("landform.outlets", h(&l.outlets)), ("landform.wind", h(&l.wind)), ("landform.drowned", h(&l.drowned)), ("landform.h_ref", h(&l.h_ref)), ("landform.metres", h(&l.metres)), ("landform.lake", h(&l.lake)), ("landform.shore", h(&l.shore)), ("landform.lake_share", h(&l.lake_share)), ("landform.rain", h(&l.rain)), ("landform.runoff", h(&l.runoff)), ("landform.estuary", h(&l.estuary)), ("landform.discharge", h(&l.discharge)), ("landform.basin", h(&l.basin)), ("landform.stream", h(&l.stream)), ("landform.power", h(&l.power)), ("landform.floodplain", h(&l.floodplain)), ("landform.marsh", h(&l.marsh)), ("landform.wetness", h(&l.wetness)), ("landform.slope", h(&l.slope)), ("landform.relief", h(&l.relief)), ("landform.site_kind", h(&l.site_kind)), ("landform.site", h(&l.site)), ("landform.wild", h(&l.wild)), ("landform.climate", h(&l.climate))]);
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--land") {
        let (Some(file), Some(seed)) = (args.get(1), args.get(2).and_then(|s| s.parse::<u64>().ok())) else {
            eprintln!("usage: planet_bytes --land FILE.bin SEED");
            std::process::exit(2);
        };
        let a = globeland::from_bytes(&std::fs::read(file).unwrap()).expect("an area of this build's format");
        let P = default_params();
        let w = globeland::build(&a, seed, P.W, P.H, P.n_towns, &P.land);
        let mut h = Fnv::new();
        write!(h, "{w:?}").unwrap();
        println!("planet {seed}: the game's land fnv {:016x}, first towns at cells {:?}", h.0, w.town_sites);
        for (name, h) in parts(&w) {
            println!("planet {seed}: part {name} {h:016x}");
        }
        return;
    }
    if args.first().is_some_and(|a| a == "--draw") {
        let (Some(file), Some(out)) = (args.get(1), args.get(2)) else {
            eprintln!("usage: planet_bytes --draw FILE.bin OUT.png [SEED]");
            std::process::exit(2);
        };
        let a = globeland::from_bytes(&std::fs::read(file).unwrap()).expect("an area of this build's format");
        let towns = match args.get(3) {
            Some(s) => {
                let P = default_params();
                globeland::build(&a, s.parse().unwrap(), P.W, P.H, P.n_towns, &P.land).town_sites
            }
            None => Vec::new(),
        };
        let (w, h, rgb) = draw(&a, &towns);
        std::fs::write(out, isostate_globe::picture::png(w, h, &rgb)).unwrap();
        return;
    }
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
        if std::env::var_os("PLANET_BYTES_PARTS").is_some() {
            for (name, h) in parts(&w) {
                println!("planet {seed}: part {name} {h:016x}");
            }
        }
    }
}
