//! What a saved game weighs and how long it takes to write and open
//! (state_file.rs): a game of planet 7 played to each year asked for, saved,
//! opened again, and saved once more a year later from the blocks before.
//!
//!     cargo run --profile work -p isostate-core --example save_weight -- landfall 1900,1950 DIR
//!
//! `-- picture SAVE PNG [NAME]` writes SAVE again with that picture (and name),
//! as a save made in a window carries one: for pictures of the Load page.
#![allow(non_snake_case)]

use std::time::Instant;

use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Switches};
use isostate_core::state_file::{self, Keep, Packed};

fn mb(b: u64) -> String {
    format!("{:.1} MB", b as f64 / 1e6)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // `picture SAVE PNG`: the save written again with the picture given, as a save made with a window carries one
    if args.get(1).map(String::as_str) == Some("picture") {
        let (path, png) = (std::path::PathBuf::from(&args[2]), std::fs::read(&args[3]).unwrap());
        let (head, game, packed) = save::open_file(&path).unwrap();
        let name = args.get(4).cloned().unwrap_or(head.name.clone());
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        save::write_file(&path, &game, &name, head.auto, Some(&png), now, &packed).unwrap();
        return;
    }
    let landfall = args.get(1).map(|s| s == "landfall").unwrap_or(true);
    let years: Vec<i64> = args.get(2).map_or("1900".into(), |s| s.clone()).split(',').map(|y| y.parse().unwrap()).collect();
    let dir = std::path::PathBuf::from(args.get(3).cloned().unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir).unwrap();
    let last_year = *years.iter().max().unwrap();
    let mut g = Game::begin(Rules::Game, 7, 0, 0, last_year.max(1900), landfall, Switches::default()).unwrap();
    let t0 = Instant::now();
    for &year in &years {
        while g.last_year() + 1 < year {
            g.year().unwrap();
            g.turn();
        }
        println!("== {} at the turn into {year}, played in {:.0} s, {} people", if landfall { "colony" } else { "settled" }, t0.elapsed().as_secs_f64(), save::head(&g, "", false, 0).people);
        let path = dir.join(format!("{}-{year}.isosave", if landfall { "colony" } else { "settled" }));
        let t = Instant::now();
        let copy = g.clone();
        let copied = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let _ = save::write_file(&path, &copy, "weight", false, None, 0, &Packed::default()).unwrap();
        let wrote = t.elapsed().as_secs_f64();
        let size = std::fs::metadata(&path).unwrap().len();
        let raw = state_file::bytes_of(&g).len() as u64;
        println!("copy {copied:.2} s; written {} ({} as it stands) in {wrote:.2} s", mb(size), mb(raw));
        let t = Instant::now();
        let (_, h, again) = save::open_file(&path).unwrap();
        println!("opened in {:.2} s; the same bytes: {}", t.elapsed().as_secs_f64(), state_file::bytes_of(&h) == state_file::bytes_of(&g));
        drop(h);
        // the parts, as they stand and packed alone
        let mut parts: Vec<(String, usize, usize)> = Vec::new();
        for (name, bytes) in g.sim.parts().into_iter().filter(|p| p.0 != "st").chain(g.sim.st.parts()) {
            let alone = {
                use std::io::Write;
                let mut e = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::new(6));
                e.write_all(&bytes).unwrap();
                e.finish().unwrap().len()
            };
            parts.push((name.to_string(), bytes.len(), alone));
        }
        parts.sort_by_key(|p| std::cmp::Reverse(p.2));
        for (name, raw, packed) in parts.iter().take(14) {
            println!("  {name:>16}: {:>10} as it stands, {:>10} packed", mb(*raw as u64), mb(*packed as u64));
        }
        // a year on, saved from the blocks of the last
        g.year().unwrap();
        g.turn();
        let t = Instant::now();
        let copy = g.clone();
        let path = path.with_extension("next.isosave");
        let next = save::write_file(&path, &copy, "weight", false, None, 0, &again).unwrap();
        println!(
            "a year on: written in {:.2} s, {}; of its blocks, {} packed anew",
            t.elapsed().as_secs_f64(),
            mb(std::fs::metadata(&path).unwrap().len()),
            mb((next.size() - next.shared_with(&again)) as u64)
        );
    }
}
