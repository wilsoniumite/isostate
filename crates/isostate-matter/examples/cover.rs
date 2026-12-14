//! A tunnel's cost at its cover (docs/designs/matter-cover.md).
//!
//!   cargo run --profile work -p isostate-matter --example cover -- [--set p.era.reach=1] [--set g=4.905] [--dump FILE]
//!
//! `--dump FILE` writes every good's price at each step, one line a good, so two builds can be compared line by
//! line (the haul's commit lists what it moved this way).

use std::io::Write;

use isostate_matter::principles::{self, Settings};
use isostate_matter::Data;

const HOURS_A_MONTH: f64 = 208.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, settings, rest) = Settings::from_args(&args);
    let dump = rest.iter().position(|a| a == "--dump").and_then(|i| rest.get(i + 1)).cloned();
    let d = Data::load(world);
    let t = std::time::Instant::now();
    let (m, pr) = principles::build(&d, &settings);
    println!("the menu: {} goods, {} rows, built in {:.3} s", m.goods.len(), m.rows.len(), t.elapsed().as_secs_f64());
    let mut out = dump.as_ref().map(|f| std::io::BufWriter::new(std::fs::File::create(f).expect("--dump")));
    let mut keys: Vec<(&String, usize)> = m.index.iter().map(|(k, &g)| (k, g)).collect();
    keys.sort();
    let tunnels: Vec<(&String, usize)> = keys.iter().filter(|k| k.0.starts_with("prod:tunnel:")).copied().collect();
    for cap in principles::steps_with(&settings) {
        let at = isostate_matter::era::step_prices(&m, &d, &pr, &cap);
        if let Some(o) = out.as_mut() {
            for (k, g) in &keys {
                writeln!(o, "{} {k} {:.9e}", cap.name, at.p.p[*g]).unwrap();
            }
        }
        let line: Vec<String> = tunnels.iter().filter(|k| k.0.split(':').count() == 5)
            .map(|(k, g)| format!("{} {:.2}", &k[12..], at.p.p[*g] / HOURS_A_MONTH)).collect();
        println!("step {}: every tunnel main writes, hand-months a metre: {}", cap.name, line.join(", "));
    }
}
