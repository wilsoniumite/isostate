//! The game's maths is the same on every system (docs/rules/README.md, "The
//! same game everywhere"): no sine, exponential, logarithm or power in the
//! core's source or its examples is Rust's own, which calls the system's maths
//! library (Microsoft's on Windows, glibc on Linux, Apple's on the Mac) and
//! rounds the last digit its own way. Each goes through `isostate_globe::m`,
//! the pure-Rust `libm`, as the planet's does (the globe's own
//! tests/same_maths.rs holds that crate). A game is made of millions of such
//! calls, each fed by the last, so one call left to the system is enough for a
//! game to come out another on Linux or the Mac, and the game's golden hashes
//! (tests/golden_game.rs) to fail there.
//!
//! This test reads every `.rs` file under src/ and examples/ and fails on any
//! call such as `x.exp()`, `x.powf(y)` or `f64::ln`, naming the file and the
//! line. Comments are not read. What needs no help is not counted: `sqrt`,
//! `abs`, `floor`, `ceil`, `round`, `mul_add` and their like are exact by the
//! IEEE standard, one rounding of the true answer, on every system. The tests
//! in tests/ may use the system's functions, to check against them.

use std::path::{Path, PathBuf};

/// Rust's own floating-point functions whose last digit is the system's.
const SYSTEMS: [&str; 29] = [
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "sin_cos", "exp", "exp2", "exp_m1", "ln", "log", "log2", "log10", "ln_1p", "powf", "powi", "cbrt", "hypot", "gamma", "ln_gamma", "erf",
];

/// Each place a line of code calls one of `SYSTEMS` as Rust's own.
fn calls(line: &str) -> Vec<&'static str> {
    let code = line.split("//").next().unwrap_or("");
    SYSTEMS.iter().copied().filter(|f| code.contains(&format!(".{f}(")) || code.contains(&format!("f64::{f}")) || code.contains(&format!("f32::{f}"))).collect()
}

/// Every `.rs` file under `dir`, in order.
fn sources(dir: &Path, into: &mut Vec<PathBuf>) {
    let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            sources(&p, into);
        } else if p.extension().is_some_and(|x| x == "rs") {
            into.push(p);
        }
    }
}

#[test]
fn no_maths_of_the_systems_own() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "examples"] {
        sources(&root.join(dir), &mut files);
    }
    let mut found = Vec::new();
    for p in &files {
        for (k, line) in std::fs::read_to_string(p).unwrap().lines().enumerate() {
            for f in calls(line) {
                found.push(format!("{}:{}: {f}: {}", p.strip_prefix(root).unwrap().display(), k + 1, line.trim()));
            }
        }
    }
    assert!(files.len() > 100, "only {} files read", files.len());
    assert!(found.is_empty(), "the system's own maths, where isostate_globe::m's is wanted:\n{}", found.join("\n"));
}

/// The test sees what it is meant to see.
#[test]
fn the_test_sees_a_call() {
    assert_eq!(calls("let a = (x * 2.0).exp() + y;"), vec!["exp"]);
    assert_eq!(calls("let a = q.powf(1.5).ln();"), vec!["ln", "powf"]);
    assert_eq!(calls("v.iter().map(f64::exp)"), vec!["exp"]);
    assert!(calls("let a = m::exp(x) + m::powf(q, 1.5) + x.sqrt() + d.mul_add(2.0, 1.0);").is_empty());
    assert!(calls("    // x.ln() in a comment").is_empty());
}

/// Where a call was written out for speed (15 December 2026), it gives what
/// `isostate_globe::m` gave, to the bit: a step's length of 1 or the root of 2.
#[test]
fn what_was_written_out_is_what_libm_gave() {
    use isostate_globe::m;
    for (k, &(dy, dx)) in isostate_core::world::NEIGH8.iter().enumerate() {
        assert_eq!(isostate_core::transport::step_len(k).to_bits(), m::hypot(dy as f64, dx as f64).to_bits(), "step {k}");
    }
}
