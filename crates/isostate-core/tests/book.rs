//! History's book of acts (docs/rules/state.md, "History's book"), under
//! `state.book = "history"`: every line comes in force in its year and no act
//! comes otherwise, made roads are kept from the roads line's year, trunk
//! roads have no year of their own, the news names the act and its country, a
//! world's empty book gives no act, and every line of `data/book.toml` that is
//! played has its source.
//!
//! The runs are played under the game's rules on the land as it comes, with
//! the purse, its book and the university set by name; most read a small book
//! of their own, with lines in the first years, so that a run of a dozen years
//! meets every kind of line. They assert no count read from one history.
#![allow(non_snake_case)]

use isostate_core::purse::{Book, history};
use isostate_core::*;

/// A folder of one test's own in the temporary folder, removed when the test is done.
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(test: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("isostate-book-{}-{test}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn file(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A small book, the same for both starts, with every kind of line in the
/// run's first years.
const EARLY: &str = r#"
[[settled]]
kind = "schools"
year = 1753
leaving_age = 9
act = "First Schools Act"
country = "Testland"
source = "made for the test"

[[settled]]
kind = "university"
year = 1754
act = "The test's university"
country = "Testland"
source = "made for the test"

[[settled]]
kind = "pension"
year = 1755
age = 70
share = 0.2
act = "First Pension Act"
country = "Testland"
source = "made for the test"

[[settled]]
kind = "roads"
year = 1756
act = "Main Roads Act"
country = "Testland"
source = "made for the test"

[[settled]]
kind = "schools"
year = 1757
leaving_age = 11
act = "Second Schools Act"
country = "Testland"
source = "made for the test"

[[settled]]
kind = "pension"
year = 1758
age = 65
act = "Second Pension Act"
country = "Testland"
source = "made for the test"
"#;

fn params(landfall: bool, end_year: i64, book: Book, file: &str) -> Params {
    let mut P = default_params();
    if landfall {
        landfall::set_start(&mut P, "landfall").unwrap();
    }
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end_year);
    P.state.enabled = true;
    P.state.university = true;
    P.state.book = book;
    P.state.book_file = file.to_string();
    P
}

fn run(P: &Params) -> sim::RunResult {
    sim::run_with(P, Rules::Game.content(), false, true).unwrap_or_else(|e| panic!("{e}"))
}

/// The early book for both starts: the settled table copied as the colony's.
fn early_both() -> String {
    format!("{EARLY}\n{}", EARLY.replace("[[settled]]", "[[landfall]]"))
}

#[test]
fn every_line_comes_in_force_in_its_year_and_in_no_other() {
    let dir = TempDir::new("years");
    let file = dir.file("book.toml", &early_both());
    for landfall in [false, true] {
        let r = run(&params(landfall, 1762, Book::History, &file));
        let p = &r.state.purse;
        let met: Vec<(i64, &str)> = p.acts.iter().map(|a| (a.year, a.what.as_str())).collect();
        assert_eq!(met, [(1753, "schools"), (1754, "university"), (1755, "pension"), (1756, "roads"), (1757, "schools"), (1758, "pension")], "landfall {landfall}");
        // the law in force through each year (the year's row holds the law it was played under)
        for y in &p.years {
            let school = if y.year >= 1757 { 6.0 } else if y.year >= 1753 { 4.0 } else { 0.0 };
            assert_eq!(y.school_law, school, "landfall {landfall}, {}", y.year);
            let (age, share) = if y.year >= 1758 { (65.0, 0.2) } else if y.year >= 1755 { (70.0, 0.2) } else { (0.0, 0.0) };
            assert_eq!((y.pension_age, y.pension_share), (age, share), "landfall {landfall}, {}", y.year);
        }
        // the seat with the first line, and the university founded in its year in the seat
        let u = &p.uni;
        assert_eq!(u.seat_year, 1752);
        assert_eq!(u.unis.len(), 1);
        assert_eq!((u.unis[0].founded, Some(u.unis[0].town)), (1754, u.seat));
    }
}

/// An island whose towns pass three in ten of its people early meets no act
/// for it under history's book: the default book set back to 1750 meets its
/// schools act on its conditions, and history's book, England's, meets none
/// before its first line (1828, a university).
#[test]
fn no_act_comes_on_the_islands_conditions() {
    let mut P = params(false, 1800, Book::Default, "");
    P.state.book_from = 1750;
    let default = run(&P);
    let towns = default.state.purse.acts.iter().find(|a| a.what == "schools").map(|a| a.year);
    let history = run(&params(false, 1800, Book::History, ""));
    assert!(history.state.purse.acts.is_empty(), "{:?}", history.state.purse.acts);
    assert_eq!(history.state.purse.treasury, 0.0);
    // (where the default meets its act on the towns' share, history's book did not)
    if let Some(y) = towns {
        assert!(y <= 1800);
    }
}

#[test]
fn made_roads_are_kept_from_the_roads_lines_year_and_not_the_year_before() {
    let dir = TempDir::new("roads");
    let file = dir.file("book.toml", &early_both());
    let C = default_content();
    let st = State::default();
    for landfall in [false, true] {
        for purse in [true, false] {
            let mut P = params(landfall, 1762, Book::History, &file);
            // (read whether or not the purse is on, and whatever keep_from and from_motor say)
            P.state.enabled = purse;
            P.lorry.keep_from = 1750;
            assert!(!lorry::keeping(&st, &C, &P, 1755));
            assert!(lorry::keeping(&st, &C, &P, 1756));
            P.lorry.keep_from = 3000;
            P.lorry.from_motor = true;
            assert!(lorry::keeping(&st, &C, &P, 1756));
            assert!(!lorry::keeping(&st, &C, &P, 1755));
        }
    }
    // the books built in: England's act of 1888, in force in 1889
    let P = params(false, 2050, Book::History, "");
    assert_eq!(history::roads_from(&P), Some(1889));
    assert!(!lorry::keeping(&st, &C, &P, 1888) && lorry::keeping(&st, &C, &P, 1889));
}

#[test]
fn the_trunk_roads_year_is_not_read() {
    let dir = TempDir::new("trunk");
    let file = dir.file("book.toml", &early_both());
    let mut a = params(false, 1790, Book::History, &file);
    a.highways.trunk_from = 1909;
    let mut b = a.clone();
    b.highways.trunk_from = 3000;
    b.lorry.from_motor = true;
    let (ra, rb) = (run(&a), run(&b));
    let (x, y) = (&ra.state.series, &rb.state.series);
    for (name, &i) in &x.index {
        let j = y.index[name];
        assert!(x.data[i].iter().zip(&y.data[j]).all(|(p, q)| p.to_bits() == q.to_bits()), "{name} differs");
    }
    assert_eq!(ra.state.hw.trunk, rb.state.hw.trunk);
}

#[test]
fn the_news_names_the_act_and_its_country() {
    let dir = TempDir::new("news");
    let file = dir.file("book.toml", &early_both());
    for landfall in [false, true] {
        let r = run(&params(landfall, 1760, Book::History, &file));
        let state: Vec<&state::Event> = r.events.iter().filter(|e| e.kind == "state").collect();
        for act in ["First Schools Act", "First Pension Act", "Main Roads Act", "Second Schools Act", "Second Pension Act"] {
            let e = state.iter().find(|e| e.title.starts_with(act)).unwrap_or_else(|| panic!("no news of {act}"));
            assert!(e.title.contains("Testland"), "{}", e.title);
            // no cause the game does not have
            assert!(!e.text.contains("towns") && !e.text.contains("over 64"), "{}", e.text);
        }
        let uni = state.iter().find(|e| e.title.starts_with("The University of")).expect("the founding's news");
        assert!(uni.text.contains("The test's university") && uni.text.contains("Testland"), "{}", uni.text);
    }
}

#[test]
fn a_worlds_empty_book_gives_no_act() {
    let dir = TempDir::new("empty");
    let file = dir.file("book.toml", "# no acts\n");
    for landfall in [false, true] {
        let r = run(&params(landfall, 1760, Book::History, &file));
        assert!(r.state.purse.acts.is_empty());
        assert_eq!(r.state.purse.treasury, 0.0);
        assert!(r.state.purse.years.iter().all(|y| y.school_law == 0.0 && y.pension_share == 0.0));
    }
    // and a file that is not there is refused by its name as the run begins
    let mut P = params(false, 1760, Book::History, "no/such/book.toml");
    P.state.enabled = true;
    assert!(history::check(&P).unwrap_err().contains("no/such/book.toml"));
}

#[test]
fn every_line_played_has_its_source_and_every_unchecked_line_is_not_played() {
    let t = history::built_in();
    assert!(!t.settled.is_empty() && !t.landfall.is_empty());
    for l in t.settled.iter().chain(&t.landfall) {
        assert!(l.source.len() > 20, "{} {}: {:?}", l.act, l.year, l.source);
        assert!(!l.act.is_empty() && !l.country.is_empty());
        assert!((1750..=2050).contains(&l.year), "{} {}", l.act, l.year);
    }
    // every line marked unchecked is a comment, and so not read
    for line in history::BOOK_TOML.lines() {
        if line.to_lowercase().contains("unchecked") {
            assert!(line.trim_start().starts_with('#'), "{line}");
        }
    }
    // a line without its source is refused
    let bad = "[[settled]]\nkind = \"roads\"\nyear = 1800\nact = \"A\"\ncountry = \"B\"\nsource = \"\"\n";
    assert!(history::table_from(bad).unwrap_err().contains("source"));
}

#[test]
fn the_book_is_fixed_as_the_run_begins_and_left_out_of_the_params_while_empty() {
    assert!(edits::fixed_at_start("state.book"));
    assert!(edits::fixed_at_start("state.book_file"));
    assert!(!edits::fixed_at_start("state.school_years"));
    let json = serde_json::to_value(default_params()).unwrap();
    assert!(json["state"].get("book_file").is_none());
    assert_eq!(default_params().state.book, Book::Default);
}
