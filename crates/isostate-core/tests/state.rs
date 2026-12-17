//! The state's purse (docs/rules/state.md): with nothing in
//! it the run is the run without it; with the book it pays from 1901, keeps
//! its treasury within one and three months of its spending, loses no money
//! and keeps the books; and a chip overrides the book.
//!
//! The runs are played under the game's rules as they stand, with the purse's
//! switch and the ages' (which it counts its pupils and pensioners from) set by
//! name. The book's acts lean on the island only in that its towns hold more
//! than three in ten of its people and its over-64s more than 0.055 of them by
//! 1900, which every island of sixteen does (docs/rules/state.md).
#![allow(non_snake_case)]

use isostate_core::purse::Book;
use isostate_core::*;

fn params(seed: u64, end_year: i64, on: bool, book: Book) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end_year);
    P.state.enabled = on;
    P.state.book = book;
    P
}

fn run(P: &Params) -> sim::RunResult {
    sim::run_with(P, test_content(), false, true).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_chip_overrides_the_book_from_the_year_it_is_set() {
    // set from the start: nine years of school and no pension, whatever the book says
    let mut P = params(5, 1901, true, Book::Default);
    P.state.school_years = 9.0;
    P.state.pension_share = 0.0;
    let r = run(&P);
    let p = &r.state.purse;
    assert!(p.acts.iter().any(|a| a.what == "schools"), "the book still meets its act, and the chip stands over it");
    // a chip is not the book: set in 1750, it is the law from 1751
    for v in p.years.iter().filter(|v| v.year > 1750) {
        assert_eq!(v.school_law, 9.0);
        assert_eq!(v.pensions, 0.0);
        assert!(v.schools > 0.0);
    }
    // the programme's first year reaches the room a trade has, of the law of nine,
    // and the law in seven years
    let level = |y: i64| p.years.iter().find(|v| v.year == y).unwrap().school_level;
    assert!((level(1751) - 0.15 * 9.0).abs() < 1e-12, "{}", level(1751));
    assert!(level(1756) < 9.0 && level(1757) == 9.0);
}
