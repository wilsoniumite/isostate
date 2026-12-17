//! A save made before 4 December 2026, when the people came to be kept by
//! age in the game's rules and the old people's rules went with their
//! settings (docs/rules/played.md), that carries orders by hand setting those
//! settings: it loads, each such order refused and counted, the rest played
//! as it was, and the island stands as it was saved.
//!
//! Played on island 7 under the game's rules with six families, a year. The
//! test leans on no island's history.
#![allow(non_snake_case)]

use isostate_core::edits::Edit;
use isostate_core::save::{self, Game, Given, Order};
use serde_json::json;

#[test]
fn an_old_save_with_the_deleted_orders_loads_with_them_refused_and_counted() {
    let mut a = Game::small(7, 6, 0);
    a.year().unwrap();
    let saved = a.save(0);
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
    let mut old = saved.clone();
    for (k, (name, value)) in gone.iter().enumerate() {
        let edit = Edit::Rule { name: name.to_string(), value: value.clone() };
        old.orders.insert(k, Given { year: 1750, month: 0, order: Order::ByHand { edit } });
    }
    let b = save::load_on_test_island(&old, |_| {}).unwrap();
    assert_eq!(b.refused.len(), gone.len(), "{:?}", b.refused);
    for ((given, why), (name, _)) in b.refused.iter().zip(&gone) {
        assert!(matches!(&given.order, Order::ByHand { edit: Edit::Rule { name: n, .. } } if n == name), "{given:?}");
        println!("{name}: {why}");
        assert!(why.contains(name.split('.').last().unwrap()), "{name}: {why}");
    }
    assert!(!b.drifted, "refused orders change nothing, so the island stands as it was saved");
    assert_eq!(b.game.orders, saved.orders, "the log to go on with holds what was carried out");
}
