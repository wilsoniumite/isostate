//! Does the standing check bite? (docs/rules/README.md, "The standing check";
//! docs/rules/standing.md, "The twelve, area by area".)
//!
//! Since stage 5c2 of the globe the gate's eight runs are pieces of a globe
//! chosen to be unlike, and the twelve facts are read area by area: each
//! area's fact against the same area's in the reference, the areas' shared
//! move held to a tolerance written down from the island maker's islands
//! (`standing::TOLERANCE`). This probe takes a kept sweep and shows, on its
//! own numbers, that the reading does what it is for:
//!
//! - the sweep set against itself passes, twelve of twelve;
//! - the sweep with every area's people a tenth more, and a tenth fewer, fails
//!   (and how the old reading, the mean within the reference's least to
//!   greatest, takes the same change);
//! - with `--now DIR`, a later sweep of the same seeds read both ways, area by
//!   area and by the mean, whether or not either says its land (a sweep
//!   written before 5 December 2026 does not: the probe takes the same seeds
//!   for the same areas and says so, which the check itself never does);
//! - with `--tolerance DIR`, the tolerances as that sweep's islands would give
//!   them, the half-spread over the mean, beside the numbers written down.
//!
//!     cargo run --profile work -p isostate-core --example standing_bites -- REFERENCE_DIR [AREAS_CSV] [--now DIR] [--tolerance ISLANDS_DIR]
//!
//! It ends with a non-zero exit code when the sweep against itself does not
//! pass or the tenth does not fail. It runs no island.

use std::collections::HashMap;
use std::path::Path;

use isostate_core::facts::Kind;
use isostate_core::standing::{self, Measure, Verdict};
use isostate_core::sweep::{Then, read_then, stat};

/// How each fact of a sweep prints, from its facts.json.
fn kinds(dir: &Path) -> HashMap<String, Kind> {
    let text = std::fs::read_to_string(dir.join("facts.json")).unwrap_or_default();
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    doc["facts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| Some((f["name"].as_str()?.to_string(), Kind::parse(f["kind"].as_str()?)?)))
        .collect()
}

/// The first setting of the sweep in `dir`, its seeds taken for areas of their
/// own where the sweep does not say its land.
fn arm(dir: &Path, label: &str) -> Then {
    let mut t = read_then(dir).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    })
    .remove(0);
    if t.lands.is_empty() {
        println!("({} does not say its land: each seed is taken for an area of its own, seed N's the same in every such sweep)", dir.display());
        for &s in &t.seeds {
            t.lands.insert(s, format!("seed {s}"));
        }
    }
    t.label = label.to_string();
    t
}

/// The count of the twelve not inside under the old reading.
fn old_not_inside(reference: &Then, later: &Then) -> Vec<&'static str> {
    let st = |a: &Then, f: &str| a.values.get(f).and_then(|v| stat(v));
    standing::FACTS.iter().copied().filter(|f| standing::verdict(st(reference, f), st(later, f)) != Verdict::Inside).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut dirs: Vec<&str> = Vec::new();
    let (mut now, mut islands) = (None, None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--now" => {
                now = args.get(i + 1);
                i += 1;
            }
            "--tolerance" => {
                islands = args.get(i + 1);
                i += 1;
            }
            a => dirs.push(a),
        }
        i += 1;
    }
    let Some(dir) = dirs.first().map(Path::new) else {
        eprintln!("usage: standing_bites REFERENCE_DIR [AREAS_CSV] [--now DIR] [--tolerance ISLANDS_DIR]");
        std::process::exit(2);
    };
    let kinds = kinds(dir);
    let reference = arm(dir, "the reference");
    let mut wrong = 0;

    // the tolerances as a sweep's islands give them
    if let Some(d) = islands {
        let isl = arm(Path::new(d), "the islands");
        println!("the tolerances as {d} gives them ({} start): (greatest - least) / (2 * mean), and for a year (greatest - least) / 2", isl.start);
        println!("  {:<32} {:>12} {:>12} {:>12} {:>10} {:>10}", "", "least", "greatest", "mean", "from these", "written");
        for &f in &standing::FACTS {
            let Some(s) = isl.values.get(f).and_then(|v| stat(v)) else { continue };
            let (measure, written) = standing::tolerance(f, isl.start == "landfall").unwrap();
            let got = if measure == Measure::Years { (s.max - s.min) / 2.0 } else { (s.max - s.min) / (2.0 * s.mean) };
            println!("  {f:<32} {:>12.4} {:>12.4} {:>12.4} {got:>10.4} {written:>10.4}", s.min, s.max, s.mean);
        }
        println!();
    }

    // 1. two sweeps that differ by nothing
    let mut same = reference.clone();
    same.label = "the same again".to_string();
    let bad = standing::outside_by_area(&reference, &same);
    println!("1. the sweep against itself: {} of 12 not inside area by area, {} by the mean", bad.len(), old_not_inside(&reference, &same).len());
    if !bad.is_empty() {
        println!("   WRONG: a sweep set against itself must pass\n   {}", bad.join("\n   "));
        wrong += 1;
    }

    // 2. every area's people a tenth more, and a tenth fewer
    for (by, words) in [(1.1, "a tenth more"), (0.9, "a tenth fewer")] {
        let mut moved = reference.clone();
        moved.label = format!("people {words}");
        for f in ["pop_1800", "pop_1850", "pop_1900"] {
            for (_, x) in moved.values.get_mut(f).into_iter().flatten() {
                *x *= by;
            }
        }
        let bad = standing::outside_by_area(&reference, &moved);
        let old = old_not_inside(&reference, &moved);
        println!(
            "\n2. every area's people {words} (pop_1800, pop_1850, pop_1900 times {by}): {} of 12 not inside area by area; by the mean {}{}",
            bad.len(),
            old.len(),
            if old.is_empty() { " (the old reading passes it)".to_string() } else { format!(" ({})", old.join(", ")) }
        );
        for line in &bad {
            println!("   {line}");
        }
        for f in ["pop_1800", "pop_1850", "pop_1900"] {
            let a = standing::fact_by_area(f, &reference, &moved);
            println!("   {f}: shared {} against a tolerance of {}: {}", a.shared().map_or("-".to_string(), |m| a.show(m)), a.show_tolerance(), a.verdict().as_str());
        }
        if bad.is_empty() {
            println!("   WRONG: a tenth on every area's people must fail");
            wrong += 1;
        }
    }

    // 3. a later sweep, read both ways
    if let Some(d) = now {
        let later = arm(Path::new(d), "now");
        println!("\n3. {d} against {}", dir.display());
        match standing::same_areas(&reference, &later) {
            Ok(()) => {
                print!("{}", standing::check_by_area(&reference, &later, &kinds, &dir.display().to_string()));
                let bad = standing::outside_by_area(&reference, &later);
                let old = old_not_inside(&reference, &later);
                println!("\narea by area {} of 12 not inside; by the mean {}{}", bad.len(), old.len(), if old.is_empty() { String::new() } else { format!(" ({})", old.join(", ")) });
                for line in &bad {
                    println!("  {line}");
                }
                if let Some(out) = dirs.get(1) {
                    let csv = format!("{}{}", standing::AREAS_CSV_HEAD, standing::areas_csv(&reference, &later));
                    std::fs::write(out, csv).unwrap();
                    println!("wrote {out}");
                }
            }
            Err(why) => println!("not read area by area: {why}"),
        }
    }
    if wrong > 0 {
        std::process::exit(1);
    }
}
