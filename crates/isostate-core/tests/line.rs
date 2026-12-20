//! The month's line (docs/designs/supply.md, piece 3; docs/rules/prices.md):
//! the answer put back in holds every month. Every load a town took cost it no
//! more than its price, every way with some left costs no less than the price
//! of any town it reaches, and the line found again from its own prices finds
//! them again.
#![allow(non_snake_case)]

use isostate_core::*;

/// Play `years` with the line checked every month, and give back the worst
/// month of each measure and how many prices were set.
fn checked(P: &params::Params, C: content::Content, years: i64) -> (isostate_core::line::Held, usize, i64) {
    isostate_core::line::set_check(true);
    let mut s = sim::start(P, C);
    let end = s.year + years;
    let mut worst = isostate_core::line::Held::default();
    let mut months = 0;
    while s.year < end {
        for month in 0..12 {
            sim::run_month(&mut s, month).expect("money is conserved every month");
            let h = s.st.line.held.expect("the line was checked");
            worst.used = worst.used.max(h.used);
            worst.idle = worst.idle.max(h.idle);
            worst.again = worst.again.max(h.again);
            worst.prices += h.prices;
            worst.unsettled += h.unsettled;
            months += 1;
        }
        sim::end_year(&mut s);
    }
    isostate_core::line::set_check(false);
    (worst, months, s.year)
}

#[test]
fn the_answer_put_back_in_holds_every_month() {
    let mut P = test_params();
    P.end_year = Some(1760);
    let (h, months, year) = checked(&P, tree::test_content(), 6);
    assert!(months >= 60 && year > 1755, "{months} months to {year}");
    assert!(h.prices > 0, "the line set prices");
    assert!(h.used <= 1e-9, "a town took a load dearer than its price, by {} of it", h.used);
    assert!(h.idle <= 1e-9, "a way with some left cost less than a town's price, by {} of it", h.idle);
    assert!(h.again <= 1e-4, "the line found again from its own prices moved one by {}", h.again);
}

/// The game's own content, the hand's ways laid, for a few years.
#[test]
fn the_answer_put_back_in_holds_with_the_hands() {
    let mut P = default_params();
    P.end_year = Some(1754);
    let C = tree::content(&P, content::default_content()).expect("the game's content");
    assert!(C.hand.iter().any(|h| h.is_some()), "the game lays the hand's ways");
    let (h, _, _) = checked(&P, C, 2);
    assert!(h.used <= 1e-9, "a town took a load dearer than its price, by {} of it", h.used);
    assert!(h.idle <= 1e-9, "a way with some left cost less than a town's price, by {} of it", h.idle);
    assert!(h.again <= 1e-4, "the line found again from its own prices moved one by {}", h.again);
}
