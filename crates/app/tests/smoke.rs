//! The smoke tests: does it build, start, run, keep what it has and paint? They are written
//! in `app::alone::smoke`, where `iso-run check --all` finds them too and shares them among four copies of
//! itself. Here they go one after another, all that are in the list. Run them with `cargo test --release`: without
//! that word the years pass many times slower.
//!
//! No test here asks about the economy: no prices, hunger, sizes of towns or stability.

use app::alone::smoke;

/// Both programs are built before any test runs.
#[test]
fn the_program_builds() {
    for file in [env!("CARGO_BIN_EXE_isolated-state"), env!("CARGO_BIN_EXE_iso-run")] { assert!(std::path::Path::new(file).is_file(), "{file} is not there"); }
}

/// The whole list, so that no name has to be written twice. Every one is tried, also after one that failed. `ISO_ONLY` takes a word, as `check --only` does.
#[test]
fn everything_that_has_to_work() { assert!(smoke::all(&std::env::var("ISO_ONLY").unwrap_or_default()), "something that has to work does not"); }
