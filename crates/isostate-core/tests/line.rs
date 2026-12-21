//! The month's line (docs/designs/supply.md, piece 3; docs/rules/prices.md),
//! played as one sweep: what a month promises. Every load a town took cost it
//! no more than its price, and every way with some left costs no less than the
//! price of any town it reaches, at the month's own costs; the money balances
//! every month; and a game saved and opened plays on as the same game.
//!
//! Until 21 December 2026 the line was searched for, pass after pass, and its
//! test was that the answer put back in gave itself again within a
//! ten-thousandth. The sweep gives that up on purpose: it reckons every way's
//! cost from the prices the last month left and finds each good once, so the
//! line found again from its own prices is next month's line, not the same.
#![allow(non_snake_case)]

use isostate_core::*;

/// Play `years` with the line checked every month, and give back the worst
/// month of each measure and the months played.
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
            worst.prices += h.prices;
            months += 1;
        }
        sim::end_year(&mut s);
    }
    isostate_core::line::set_check(false);
    (worst, months, s.year)
}

#[test]
fn a_month_holds_at_its_own_costs() {
    let mut P = test_params();
    P.end_year = Some(1760);
    let (h, months, year) = checked(&P, tree::test_content(), 6);
    assert!(months >= 60 && year > 1755, "{months} months to {year}");
    assert!(h.prices > 0, "the line set prices");
    assert!(h.used <= 1e-9, "a town took a load dearer than its price, by {} of it", h.used);
    assert!(h.idle <= 1e-9, "a way with some left cost less than a town's price, by {} of it", h.idle);
}

/// The game's own content, the hand's ways laid, for a few years.
#[test]
fn a_month_holds_with_the_hands() {
    let mut P = default_params();
    P.end_year = Some(1754);
    let C = tree::content(&P, content::default_content()).expect("the game's content");
    assert!(C.hand.iter().any(|h| h.is_some()), "the game lays the hand's ways");
    let (h, _, _) = checked(&P, C, 2);
    assert!(h.prices > 0, "the line set prices");
    assert!(h.used <= 1e-9, "a town took a load dearer than its price, by {} of it", h.used);
    assert!(h.idle <= 1e-9, "a way with some left cost less than a town's price, by {} of it", h.idle);
}

/// A game saved and opened plays on as the same game: the month's line reads
/// nothing a save does not keep (`line::Was`: a month at home's price, the
/// other buyers' asks, the year's line, what the works expect of the land's
/// goods; and what the works reckon they pay, `State::price_anchor`).
#[test]
fn a_game_saved_and_opened_is_the_same_game() {
    use isostate_core::save::{self, Game};
    use isostate_core::state_file::Packed;
    let mut g = Game::small(7, 0);
    while g.last_year() + 1 < 1753 {
        g.year().unwrap();
        g.turn();
    }
    for _ in 0..5 {
        g.month().unwrap();
    }
    let dir = std::env::temp_dir().join(format!("isostate-line-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.isosave");
    save::write_file(&path, &g, "line", false, None, 0, &Packed::default()).unwrap();
    let (_, mut h, _) = save::open_file(&path).unwrap();
    for _ in 0..2 {
        g.year().unwrap();
        g.turn();
        h.year().unwrap();
        h.turn();
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(save::check(&g.sim), save::check(&h.sim), "two years on, the history differs");
}
