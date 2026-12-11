//! The machines that take tasks, and machinery as a template (docs/designs/matter-machines.md).
//!
//! cargo run --profile work -p isostate-matter --example machines -- [--dump]
//!
//! --dump prints every good's price by key on Earth's menu, as `f64::to_bits`, at the six steps
//! (principles::steps), one line a good and step, sorted: two dumps compared line by line show
//! whether any price moved by so much as a bit.

use isostate_matter::principles::{self, Settings};
use isostate_matter::worlds;

fn earth() -> worlds::Setup {
    worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None)
}

fn dump() {
    let e = earth();
    let s = Settings::default();
    let mut keys: Vec<(&String, &usize)> = e.m.index.iter().collect();
    keys.sort();
    for cap in principles::steps() {
        let p = principles::prices(&e.m, &s, &cap);
        for &(k, &g) in &keys {
            println!("{}\t{}\t{:016x}", cap.name, k, p.p[g].to_bits());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--dump") {
        dump();
    }
}
