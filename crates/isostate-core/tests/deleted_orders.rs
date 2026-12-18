//! The settings that went on 4 December 2026, when the people came to be
//! kept by age in the game's rules and the old people's rules went with their
//! settings (docs/rules/people.md): an order by hand that sets one is refused,
//! in words that name it, and changes nothing. (Until 18 December 2026 this was
//! a save made before that day, played again with such orders refused and
//! counted; a save no longer plays its orders again.)
//!
//! Played on island 7 under the game's rules with six families, a year. The
//! test leans on no island's history.
#![allow(non_snake_case)]

use isostate_core::edits::Edit;
use isostate_core::save::{self, Game, Order};
use serde_json::json;

#[test]
fn an_order_setting_a_deleted_setting_is_refused_and_changes_nothing() {
    let mut a = Game::small(7, 6, 0);
    a.year().unwrap();
    // the settings that went: the share of the people in work, the transition's
    // switch, who works' switch, year and seam, the switch of the people played
    // and of the ages watched, the old rate's ceiling and the frontier's reach; and
    // births' ease, which went the same evening with births compared against a fixed
    // bare living (docs/rules/births.md)
    let gone = [
        ("participation", json!(0.6)),
        ("transition.enabled", json!(false)),
        ("who_works.enabled", json!(false)),
        ("who_works.from", json!(1950)),
        ("who_works.keep_seam", json!(false)),
        ("people.played", json!(false)),
        ("ages.watch", json!(false)),
        ("people.growth_top", json!(0.02)),
        ("frontier.reach", json!(3.0)),
        ("people.ease", json!(0.5)),
    ];
    let (before, log, params) = (save::check(&a.sim), a.orders.clone(), a.sim.params.clone());
    // at a turn and in the middle of a year
    for months in [0, 4] {
        for _ in 0..months {
            a.month().unwrap();
        }
        let before = if months == 0 { before.clone() } else { save::check(&a.sim) };
        for (name, value) in &gone {
            let edit = Edit::Rule { name: name.to_string(), value: value.clone() };
            let why = a.give(Order::ByHand { edit }).expect_err(name);
            println!("{name}: {why}");
            assert!(why.contains(name.split('.').last().unwrap()), "{name}: {why}");
        }
        assert_eq!(save::check(&a.sim), before, "refused orders change nothing");
        assert_eq!((&a.orders, &a.sim.params), (&log, &params), "and are not in the log");
        assert!(a.waiting.is_empty());
    }
}
