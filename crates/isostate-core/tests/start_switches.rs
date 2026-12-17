//! Both starts have the post. Ships bring settlers only on Landfall.
//! Neither rule is a player setting. Other sandbox orders still replay.
#![allow(non_snake_case)]

use isostate_core::edits::Edit;
use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Order, Save, Switches};

fn series_bits(g: &Game) -> Vec<Vec<u64>> {
    g.sim.st.series.data.iter().map(|d| d.iter().map(|x| x.to_bits()).collect()).collect()
}

fn years(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.year().unwrap();
        g.turn();
    }
}

fn months(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.month().unwrap();
    }
}

fn throw(name: &str, on: bool) -> Order {
    Order::ByHand { edit: Edit::Rule { name: name.to_string(), value: serde_json::json!(on) } }
}

const NO_SETTLERS: Switches = Switches { settlers: Some(false), ideas_by_sea: None, experimental: false };

#[test]
fn an_order_cannot_replace_the_rules_of_the_game() {
    let mut game = Game::landfall_to(Rules::Game, 7, 6, 1_000, 1900).unwrap();
    for step in [0, 5] {
        months(&mut game, step);
        let before = game.sim.params.clone();
        for (name, value) in [("immigration.enabled", false), ("abroad.ideas", true),
            ("agents.trade", false), ("agents.works", false), ("market_news.enabled", false),
            ("tasks.whole", false), ("ports.enabled", false), ("firms.by_month", false),
            ("machines.donor_stock", false), ("commons.carry_debt", false),
            ("mines.royalty_activity", false), ("fuel.ration", false), ("fuel.fallback", true),
            ("engel.preview_meals", false), ("tree.causes", false), ("tasks.rungs", false)] {
            assert!(game.give(throw(name, value)).is_err(), "{name}");
        }
        assert_eq!(before, game.sim.params);
        assert!(game.orders.is_empty());
    }
}

/// A save made before the start's switches, by main's own dev build of 27
/// November 2026 (55cd66c): the family game on island 7 from landfall, six
/// families, the demo's orders (the family's trade, a works at the seat), to
/// 2050, saved at the turn of 1765 (`--family --landfall --demo --advance 15
/// --save FILE --shot PATH`). It says nothing of the switches. Until 0.3.0 it
/// was played again from landfall as it comes; it stood on the island maker's
/// land, which the game no longer makes, so it is read, for a list to say
/// what it is, and refused in the game's one sentence for it.
#[test]
fn a_landfall_save_of_an_earlier_version_is_read_and_not_played() {
    let text = include_str!("data/landfall_main_1765.json");
    assert!(!text.contains("settlers") && !text.contains("ideas_by_sea"), "the file is as main wrote it");
    let saved = Save::from_text(text).unwrap();
    assert_eq!((saved.landfall, saved.land, saved.seed, saved.families, saved.year, saved.to), (true, true, 7, 6, 1765, Some(2050)));
    assert_eq!((saved.settlers, saved.ideas_by_sea), (None, None));
    // it stood on the island maker's land, which the game no longer makes (0.3.0)
    assert!(saved.format < save::FORMAT && saved.refused() == Some(save::EARLIER_LAND));
    assert_eq!(save::load(&saved, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));
}
