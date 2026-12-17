//! The core's tests, gathered into one program. Each file of this folder is a
//! module here under its own name, so a test that was the program `money`'s
//! `the_rate_is_1_764_per_cent_a_year_on_every_island` is now this program's
//! `money::the_rate_is_1_764_per_cent_a_year_on_every_island`, and one file's
//! tests are run with
//!
//! ```text
//! cargo test -p isostate-core --test all money::
//! ```
//!
//! Until 15 December 2026 each file was a program of its own, and every build
//! of the tests linked ninety-nine programs, each with the whole core in it:
//! on Windows most of the time the gate spent building the tests went on that
//! (docs/rules/README.md, "Running the tests", has the numbers).
//!
//! Five files stay programs of their own, named in the crate's Cargo.toml with
//! the reason for each: `golden_game` (named by the gate, which must see it
//! fail alone to take the hashes again, by `reanchor.py` and by the Mac and
//! Linux workflow), `globeland`, `planet_hand` and `prospect` (each sets
//! where its program keeps planets, which would move every other test's), and
//! `lists` (named by the gate's fast path). The crate's `autotests = false`
//! means that a file of this folder is compiled only where it is named, here
//! or there: a new file is named here, in its place in the order, unless it
//! sets something for its whole program (where planets are kept, a variable of
//! the environment, its heap), when it is a program of its own in Cargo.toml.
//! `every_file_of_tests_is_run` below fails until it is named in one of them.

/// A heap for each thread (`heaps.rs`). The program runs a test on each of
/// the machine's processors at once, and on Windows they would otherwise all
/// take their memory from the process's one heap, which serves one thread at a
/// time: without this the whole set took more than half an hour on 15
/// December 2026, where the programs one for each file, each with its own
/// heap, took thirteen minutes. It changes where memory comes from, not what
/// is computed.
#[global_allocator]
static HEAPS: isostate_core::heaps::ThreadHeaps = isostate_core::heaps::ThreadHeaps;

mod ablate;
mod abroad;
mod accounts;
mod atlas;
mod atlas_ideas;
mod births;
mod book;
mod by_month;
mod canals;
mod card;
mod care;
mod carriage;
mod carting;
mod checks;
mod chronicle;
mod clock_record;
mod courses;
mod crossings;
mod deleted_orders;
mod edits;
mod eighth_sector;
mod elegance;
mod engel;
mod entry_sparse;
mod experimental;
mod exports_ask;
mod families;
mod far_cost;
mod faults;
mod flow_stock;
mod fuel;
mod gauges;
mod goods_groups;
mod ground;
mod hands;
mod hands_by_age;
mod hands_layer;
mod harvest;
mod haulage;
mod highways;
mod husbandry;
mod inspect;
mod island;
mod island_ideas;
mod joint;
mod lab;
mod land;
mod land_century;
mod land_rungs;
mod landfall;
mod ledger;
mod longrun;
mod lorry;
mod machines;
mod making;
mod medicine;
mod mines;
mod modes;
mod money;
mod names;
mod new_good;
mod one_game;
mod outputs;
mod owners;
mod pace;
mod people;
mod pit_rungs;
mod planet_key;
mod played;
mod ports;
mod power;
mod prices;
mod rail_course;
mod railways;
mod retired;
mod roads;
mod rulebook;
mod run;
mod rungs;
mod same_maths;
mod save;
mod shelves;
mod squares;
mod start_switches;
mod state;
mod sweep;
mod tasks;
mod tending;
mod test_island;
mod town_hand;
mod towns;
mod trade_routes;
mod traffic;
mod tree;
mod units;
mod university;
mod wants;
mod who_works;
mod whole_game;
mod whole_tasks;
mod woods;
mod works;
mod worlds;
mod years;
mod years_turn;

/// Every file of this folder is run: named above as a module of this program,
/// or as a program of its own in the crate's Cargo.toml, and not both. With
/// `autotests = false` a file named in neither would be compiled by nothing,
/// and its tests would never run, without a word.
#[test]
fn every_file_of_tests_is_run() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let here = std::fs::read_to_string(dir.join("all.rs")).unwrap();
    let manifest = std::fs::read_to_string(dir.join("../Cargo.toml")).unwrap();
    let mut files = 0;
    let mut wrong = Vec::new();
    for e in std::fs::read_dir(&dir).unwrap() {
        let name = e.unwrap().file_name().into_string().unwrap();
        let Some(stem) = name.strip_suffix(".rs") else { continue };
        if stem == "all" {
            continue;
        }
        files += 1;
        let gathered = here.lines().any(|l| l.trim() == format!("mod {stem};"));
        let apart = manifest.lines().any(|l| l.trim() == format!("path = \"tests/{name}\""));
        if !gathered && !apart {
            wrong.push(format!("tests/{name} is run by nothing: add `mod {stem};` to tests/all.rs"));
        } else if gathered && apart {
            wrong.push(format!("tests/{name} is both a module of tests/all.rs and a program of its own in Cargo.toml"));
        }
    }
    assert!(files >= 90, "only {files} files of tests found in {}", dir.display());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
