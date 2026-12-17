//! The university (docs/rules/state.md, "The university"):
//! founded by the book in the island's seat five years after the first schools
//! act, with students who move to it and are townsfolk there, staff and rooms
//! the treasury pays for, the books still balancing and no money lost; and one
//! founded and closed by hand.
//!
//! The runs are played under the game's rules as they stand, with the switches
//! the case depends on set by name: the purse's (`state.enabled`, on the default
//! book) and the university's (`state.university`), with the people kept by
//! age as the game has them, which the students are counted from. The book's first schools act leans on
//! the island only in that its towns hold more than three in ten of its people
//! by 1900, which every island of sixteen does.
#![allow(non_snake_case)]

use isostate_core::edits::{self, Edit};
use isostate_core::purse::Book;
use isostate_core::*;

fn params(seed: u64, end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end_year);
    P.state.enabled = true;
    P.state.book = Book::Default;
    P.state.university = true;
    P
}
