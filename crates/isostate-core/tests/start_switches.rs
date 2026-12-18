//! Both starts have the post. Ships bring settlers only on Landfall.
//! Neither rule is a player setting: an order cannot throw either.
#![allow(non_snake_case)]

use isostate_core::edits::Edit;
use isostate_core::params::Rules;
use isostate_core::save::{Game, Order};

fn months(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.month().unwrap();
    }
}

fn throw(name: &str, on: bool) -> Order {
    Order::ByHand { edit: Edit::Rule { name: name.to_string(), value: serde_json::json!(on) } }
}

#[test]
fn an_order_cannot_replace_the_rules_of_the_game() {
    let mut game = Game::landfall_to(Rules::Game, 7, 6, 1_000, 1900).unwrap();
    for step in [0, 5] {
        months(&mut game, step);
        let before = game.sim.params.clone();
        for (name, value) in [("immigration.enabled", false),
            ("market_news.enabled", false),
            ("tree.causes", false), ("tasks.rungs", false)] {
            assert!(game.give(throw(name, value)).is_err(), "{name}");
        }
        assert_eq!(before, game.sim.params);
        assert!(game.orders.is_empty());
    }
}
