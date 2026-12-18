//! Pace (docs/rules/pace.md): works that ask each month for a twelfth of the
//! plant still to come, not a quarter, so that it comes in over a year on the
//! mean. On under the game's rules: the cure of the timber-and-brick cycle
//! (docs/probes/tr-timber.md at v0.6.0).
#![allow(non_snake_case)]

use isostate_core::pace::{self, PaceParams, QUARTER_SHARE};
use isostate_core::*;

#[test]
fn the_rule_is_the_games_with_its_numbers() {
    assert_eq!(test_params().pace, PaceParams::default());
    assert_eq!(PaceParams::default().months, 12.0);
}

/// With the works reviewed each in its own month (src/by_month.rs), pace is
/// the time to build from 1750, the recorded run's first year; the warm-up's
/// months (which carry no year) are not paced.
#[test]
fn by_month_paces_from_1750() {
    let P = test_params();
    assert_eq!(pace::FROM, 1750);
    let mut st = State::default();
    assert_eq!(pace::share(&st, &P), QUARTER_SHARE, "the warm-up is not paced");
    st.engel.year_now = 1749;
    assert_eq!(pace::share(&st, &P), QUARTER_SHARE);
    st.engel.year_now = 1750;
    assert_eq!(pace::share(&st, &P), 1.0 / 12.0);
}
