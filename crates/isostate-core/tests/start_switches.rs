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
fn begun_with_the_starts_own_switches_a_game_is_the_one_the_old_ways_begin() {
    // (island 3 with two families: only the parameters and the first state are compared)
    let (seed, fam, to) = (3, 2, 1900);
    let plain = Switches::default();
    for landfall in [false, true] {
        let old = if landfall { Game::landfall_to(Rules::Game, seed, fam, 0, to).unwrap() } else { Game::under_to(Rules::Game, seed, fam, 0, to).unwrap() };
        let new = Game::begin(Rules::Game, seed, fam, 0, to, landfall, plain).unwrap();
        assert_eq!(new.sim.params, old.sim.params, "landfall {landfall}");
        assert_eq!(save::check(&new.sim), save::check(&old.sim));
        assert_eq!(new.begun, plain);
        // a switch asked for as the start has it is the start's own
        assert!(new.sim.params.market_news.enabled && !new.sim.params.abroad.ideas);
        let same = Switches { settlers: Some(landfall), ideas_by_sea: Some(false), experimental: false };
        let g = Game::begin(Rules::Game, seed, fam, 0, to, landfall, same).unwrap();
        assert_eq!((g.begun, &g.sim.params), (plain, &old.sim.params));
    }
    assert!(Game::begin(Rules::Game, seed, fam, 0, to, true, NO_SETTLERS).is_err());
    let arrive = Switches { settlers: Some(true), ..plain };
    assert!(Game::begin(Rules::Game, seed, fam, 0, to, false, arrive).is_err());
    for start in [false, true] {
        let import = Switches { ideas_by_sea: Some(true), ..plain };
        assert!(Game::begin(Rules::Game, seed, fam, 0, to, start, import).is_err());
    }
}

#[test]
fn a_save_of_a_start_as_it_comes_says_nothing_of_the_switches() {
    // the settled island under the game's rules, and landfall as it comes: written as before
    let mut settled = Game::new(7, 2, 0);
    years(&mut settled, 1);
    let mut colony = Game::landfall_to(Rules::Game, 7, 2, 0, 1900).unwrap();
    years(&mut colony, 1);
    for (g, what) in [(&settled, "the settled island"), (&colony, "landfall")] {
        let text = g.save(0).to_text();
        assert!(!text.contains("settlers") && !text.contains("ideas_by_sea"), "{what}: {text}");
        let back = save::load(&Save::from_text(&text).unwrap(), |_| {}).unwrap();
        assert!(!back.drifted && back.game.begun.plain(), "{what}");
    }
}

#[test]
fn the_colony_replays_midyear_and_year_end_orders_with_the_same_arrivals() {
    // Change the rate of discovery partway through the year and again at the turn.
    // The ships stay open throughout, and ideas still pass between towns.
    let mut straight = Game::landfall_to(Rules::Game, 7, 6, 1_000, 1900).unwrap();
    assert!(straight.sim.params.immigration.enabled && !straight.sim.params.abroad.ideas);
    let rate = straight.sim.params.discovery_rate;
    let discover = |value: f64| Order::ByHand { edit: Edit::Rule {
        name: "discovery_rate".into(), value: serde_json::json!(value),
    }};
    let edits = |g: &mut Game| {
        if g.last_year() == 1765 && g.month == 5 {
            g.give(discover(rate * 2.0)).unwrap();
        }
        if g.last_year() == 1768 && g.month == 0 {
            g.give(discover(rate)).unwrap();
        }
    };
    let mut saved = None;
    while straight.last_year() < 1780 {
        edits(&mut straight);
        if (straight.last_year(), straight.month) == (1770, 3) {
            saved = Some(straight.save(0).to_text());
        }
        if straight.month().unwrap() {
            straight.turn();
        }
    }
    let text = saved.unwrap();
    assert!(!text.contains("\"settlers\"") && text.contains("\"landfall\": true"), "{text}");
    let back = save::load(&Save::from_text(&text).unwrap(), |_| {}).unwrap();
    assert!(!back.drifted && back.refused.is_empty(), "{:?}", back.refused);
    let mut again = back.game;
    assert_eq!((again.last_year(), again.month, again.begun), (1770, 3, Switches::default()));
    assert_eq!(again.orders.len(), 2);
    while again.last_year() < 1780 {
        if again.month().unwrap() {
            again.turn();
        }
    }
    assert_eq!(save::check(&again.sim), save::check(&straight.sim));
    assert_eq!(series_bits(&again), series_bits(&straight));
    assert_eq!(again.sim.params, straight.sim.params);
    let came = straight.sim.st.immigration.total;
    assert!(came > 1_000.0, "settlers by 1780 in the colony with ships: {came}");
    assert_eq!(came, again.sim.st.immigration.total);
}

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
