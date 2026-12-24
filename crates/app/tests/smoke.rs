//! The smoke tests: does it build, start, run, keep what it has and paint? They are written
//! in `app::alone::smoke`, where `iso-run check --all` finds them too. Run them with
//! `cargo test --release`: without that word the years pass many times slower.
//!
//! No test here asks about the economy: no prices, hunger, sizes of towns or stability.

use app::alone::smoke;

fn passes(name: &str) {
    let smoke = smoke::ALL.iter().find(|s| s.name == name).expect("a check of this name");
    if let Err(why) = (smoke.run)() { panic!("{why}"); }
}

/// Both programs are built before any test runs.
#[test]
fn the_program_builds() {
    for file in [env!("CARGO_BIN_EXE_isolated-state"), env!("CARGO_BIN_EXE_iso-run")] { assert!(std::path::Path::new(file).is_file(), "{file} is not there"); }
}

#[test]
fn ten_small_landscapes() { passes("ten small landscapes, a sensible line on each") }
#[test]
fn a_coarse_planet() { passes("a coarse planet is made, and kept") }
#[test]
fn half_settled() { passes("a region begins half settled and lives") }
#[test]
fn settled() { passes("a region begins settled and lives") }
#[test]
fn new_land() { passes("a region begins on new land and lives") }
#[test]
fn ground_of_their_own() { passes("families live from ground of their own") }
#[test]
fn homes_and_deaths() { passes("couples set up homes, children are born to them, and every death has a cause") }
#[test]
fn put_away_and_taken_up() { passes("a world put away in the middle of a year goes on the same") }
#[test]
fn saved_and_opened() { passes("a game saved, closed and opened goes on the same") }
#[test]
fn one_thread_and_eight() { passes("one thread and eight live the same history") }
#[test]
fn pictures() { passes("a picture of the land and one of a page are made") }
#[test]
fn every_piece() { passes("every piece is put together, whatever its size and age") }
