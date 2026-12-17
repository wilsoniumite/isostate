//! The planet's maths is the same on every system (src/m.rs; docs/designs/globe.md at the tag v0.6.0,
//! "The same planet everywhere"): no sine, exponential, logarithm or power in this
//! crate's source or its examples is Rust's own, which calls the system's maths
//! library and rounds the last digit its own way. Each goes through `m`, the
//! pure-Rust `libm`. This test reads the source and fails on any call such as
//! `x.sin()`, `x.powf(y)` or `f64::exp`, naming the file and the line, so that one
//! cannot slip back in unseen. (`sqrt`, `to_radians` and their like are exact by
//! the IEEE standard and are not counted. Comments are not read. The tests in
//! tests/ may use the system's functions, to check against them.)

use std::path::Path;

/// Rust's own floating-point functions whose last digit is the system's.
const SYSTEMS: [&str; 30] = [
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "sin_cos", "exp", "exp2", "exp_m1", "ln", "log", "log2", "log10", "ln_1p", "powf", "powi", "cbrt", "hypot", "mul_add", "gamma", "ln_gamma", "erf",
];

/// Each place a line of code calls one of `SYSTEMS` as Rust's own.
fn calls(line: &str) -> Vec<&'static str> {
    let code = line.split("//").next().unwrap_or("");
    SYSTEMS.iter().copied().filter(|f| code.contains(&format!(".{f}(")) || code.contains(&format!("f64::{f}")) || code.contains(&format!("f32::{f}"))).collect()
}

#[test]
fn no_maths_of_the_systems_own() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    let mut files = 0;
    for dir in ["src", "examples"] {
        let mut paths: Vec<_> = std::fs::read_dir(root.join(dir)).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "rs")).collect();
        paths.sort();
        for p in paths {
            // (m.rs is the maths, and its own test sets it beside the system's)
            if dir == "src" && p.file_name().is_some_and(|f| f == "m.rs") {
                continue;
            }
            files += 1;
            for (k, line) in std::fs::read_to_string(&p).unwrap().lines().enumerate() {
                for f in calls(line) {
                    found.push(format!("{}:{}: {f}: {}", p.strip_prefix(root).unwrap().display(), k + 1, line.trim()));
                }
            }
        }
    }
    assert!(files > 10, "only {files} files read");
    assert!(found.is_empty(), "the system's own maths, where m's is wanted (src/m.rs):\n{}", found.join("\n"));
}

/// The test sees what it is meant to see.
#[test]
fn the_test_sees_a_call() {
    assert_eq!(calls("let a = (x * 2.0).sin() + y;"), vec!["sin"]);
    assert_eq!(calls("let a = q.powf(1.5).ln();"), vec!["ln", "powf"]);
    assert_eq!(calls("v.iter().map(f64::exp)"), vec!["exp"]);
    assert!(calls("let a = m::sin(x) + m::powf(q, 1.5) + x.sqrt() + d.to_radians();").is_empty());
    assert!(calls("    // x.sin() in a comment").is_empty());
}
