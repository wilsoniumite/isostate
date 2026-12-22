//! One save laid out by its parts: what each step of writing it costs in
//! processor seconds, and what each part of the game weighs in it (year-fast,
//! 21 December 2026; docs/designs/speed.md, "The save").
//!
//!     cargo run --profile work -p isostate-core --example save_parts -- SAVE [--levels 1,6]
#![allow(non_snake_case)]
use std::io::Write;

use isostate_core::save::{self, Game};
use isostate_core::state_file::{Keep, Packed, Writer};
use isostate_core::turn_times::process_cpu_seconds;

fn timed<R>(f: impl FnOnce() -> R) -> (R, f64) {
    let c = process_cpu_seconds();
    let r = f();
    (r, process_cpu_seconds() - c)
}

fn packed_len(raw: &[u8], level: u32) -> usize {
    let mut e = flate2::write::DeflateEncoder::new(Vec::with_capacity(raw.len() / 4), flate2::Compression::new(level));
    e.write_all(raw).unwrap();
    e.finish().unwrap().len()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let path = args.first().expect("a save");
    let levels: Vec<u32> = arg("--levels").unwrap_or_else(|| "1,2,3,6".into()).split(',').map(|s| s.parse().unwrap()).collect();
    let ((_, g, _), open) = timed(|| {
        let r: (_, Game, Packed) = save::open_file(std::path::Path::new(path)).expect("the save");
        r
    });
    let st = &g.sim.st;
    let alive = (0..st.F_count.min(st.f_alive.len())).filter(|&f| st.f_alive[f]).count();
    println!("{path}: year {}, {} works alive of {} records ({} places), opened in {open:.2} processor s", g.last_year(), alive, st.F_count, st.f_alive.len());
    let (_, copy) = timed(|| std::hint::black_box(g.clone()));
    println!("  the game copied (the window's keeper does): {copy:.2} s");
    let (check, head) = timed(|| save::check(&g.sim));
    println!("  the head's check of the history (save::check): {head:.2} s, {} bytes of words", check.len());
    // the game written to bytes, the blocks kept in hand
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let (_, put) = timed(|| {
        let mut w = Writer::new(|b| blocks.push(b));
        g.put(&mut w);
        w.finish()
    });
    let raw: usize = blocks.iter().map(|b| b.len()).sum();
    println!("  written to bytes: {put:.2} s, {:.1} MB in {} blocks", raw as f64 / 1e6, blocks.len());
    let (_, hash) = timed(|| {
        for b in &blocks {
            std::hint::black_box(crc32fast::hash(b));
        }
    });
    println!("  the blocks' crc32: {hash:.2} s (the second check, FNV-1a, a little more)");
    for &level in &levels {
        let (size, s) = timed(|| blocks.iter().map(|b| packed_len(b, level)).sum::<usize>());
        println!("  packed at deflate level {level}: {s:.2} s on one thread, {:.1} MB", size as f64 / 1e6);
    }
    let (_, pv) = timed(|| isostate_core::state_file::pack_value(&g, &Packed::default()));
    println!("  pack_value as a save does it (all threads, nothing copied from the last): {pv:.2} s");
    // the parts: the state's fields by weight, raw
    let mut parts: Vec<(&'static str, usize)> = st.parts().into_iter().map(|(n, b)| (n, b.len())).collect();
    let state: usize = parts.iter().map(|p| p.1).sum();
    let works: usize = parts.iter().filter(|p| p.0.starts_with("f_")).map(|p| p.1).sum();
    parts.sort_by(|a, b| b.1.cmp(&a.1));
    println!("  the state {:.1} MB raw; the works' records (f_*) {:.1} MB; the rest of the game {:.1} MB", state as f64 / 1e6, works as f64 / 1e6, (raw - state) as f64 / 1e6);
    println!("  the heaviest: {}", parts.iter().take(16).map(|(n, b)| format!("{n} {:.1}", *b as f64 / 1e6)).collect::<Vec<_>>().join(", "));
    // the books' history (accounts::Hist), part by part, in MB, and how much of it is nought
    let h = &st.acct.hist;
    let mb = |n: usize, each: usize| (n * each) as f64 / 1e6;
    // (the two large tables are kept sparse, accounts::Sparse: what they hold, and what they would laid out whole)
    let kept = |s: &isostate_core::accounts::Sparse| (s.bytes().0 as f64 / 1e6, (s.years() * s.len * 4) as f64 / 1e6);
    println!(
        "  the books' {} years: by town and good {:.1} MB (laid out whole {:.1}), by town and sector {:.1}, by town and method {:.1} (laid out whole {:.1}), by town {:.1}, needs {:.1}, trade {:.1} ({} flows), uses {:.1} ({} rows), works {:.1} (the last year's only)",
        h.n,
        kept(&h.goods).0,
        kept(&h.goods).1,
        mb(h.land.len(), 4),
        kept(&h.methods).0,
        kept(&h.methods).1,
        mb(h.towns.len(), 4),
        mb(h.needs.len(), 4),
        mb(h.trade.len(), std::mem::size_of::<isostate_core::accounts::Flow>()),
        h.trade.len(),
        mb(h.uses.len(), std::mem::size_of::<isostate_core::accounts::Use>()),
        h.uses.len(),
        mb(h.works.len(), 4)
    );
    let sim: Vec<(&'static str, usize)> = g.sim.parts().into_iter().map(|(n, b)| (n, b.len())).collect();
    println!("  the run: {}", sim.iter().map(|(n, b)| format!("{n} {:.1}", *b as f64 / 1e6)).collect::<Vec<_>>().join(", "));
}
