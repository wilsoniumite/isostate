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

/// The month played as one sweep (`line::sweep`, a trial beside the passes):
/// what it promises, and what it gives up on purpose. It reckons every way's
/// cost from the prices the last month left and finds each good once, so the
/// line found again from its own prices is next month's line, not the same
/// (`again` is not held). What it holds every month: one finding, every load a
/// town took cost it no more than its price, and every way with some left costs
/// no less, at the month's own costs; the money balances.
#[test]
fn a_month_of_the_sweep_holds_at_its_own_costs() {
    let mut P = test_params();
    P.end_year = Some(1760);
    isostate_core::line::sweep::set(true);
    isostate_core::line::set_check(true);
    let mut s = sim::start(&P, tree::test_content());
    let (mut used, mut idle, mut months, mut prices) = (0.0f64, 0.0f64, 0, 0);
    while s.year < 1756 {
        for month in 0..12 {
            sim::run_month(&mut s, month).expect("money is conserved every month");
            let h = s.st.line.held.expect("the line was checked");
            assert_eq!(s.st.line.passes, 1, "the sweep finds each good once");
            used = used.max(h.used);
            idle = idle.max(h.idle);
            prices += h.prices;
            months += 1;
        }
        sim::end_year(&mut s);
    }
    isostate_core::line::set_check(false);
    isostate_core::line::sweep::set(false);
    assert!(months >= 60 && prices > 0, "{months} months, {prices} prices");
    assert!(used <= 1e-9, "a town took a load dearer than its price, by {used} of it");
    assert!(idle <= 1e-9, "a way with some left cost less than a town's price, by {idle} of it");
}

/// A game played by the sweep, saved and opened, plays on as the same game:
/// the sweep reads nothing a save does not keep.
#[test]
fn a_game_of_the_sweep_saved_and_opened_is_the_same_game() {
    use isostate_core::save::{self, Game};
    use isostate_core::state_file::Packed;
    isostate_core::line::sweep::set(true);
    let mut g = Game::small(7, 0);
    while g.last_year() + 1 < 1753 {
        g.year().unwrap();
        g.turn();
    }
    for _ in 0..5 {
        g.month().unwrap();
    }
    let dir = std::env::temp_dir().join(format!("isostate-sweep-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.isosave");
    save::write_file(&path, &g, "sweep", false, None, 0, &Packed::default()).unwrap();
    let (_, mut h, _) = save::open_file(&path).unwrap();
    for _ in 0..2 {
        g.year().unwrap();
        g.turn();
        h.year().unwrap();
        h.turn();
    }
    isostate_core::line::sweep::set(false);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(save::check(&g.sim), save::check(&h.sim), "two years on, the history differs");
}
