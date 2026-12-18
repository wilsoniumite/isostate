//! Saved games: a game played with edits by hand of many kinds, saved in
//! any month and opened, is the game it was and goes on the same; an edit
//! given in the middle of a year waits for its turn, saved or not; the same
//! orders given again on the same land make the same game; and orders that
//! name anything at all are refused or carried out, and the game goes on.
#![allow(non_snake_case)]

use isostate_core::edits::{Edit, Purse};
use isostate_core::save::{self, Game, Order};

use crate::again::{given, opened};
use isostate_core::*;

fn by_hand(edit: Edit) -> Order {
    Order::ByHand { edit }
}

fn series_bits(g: &Game) -> Vec<Vec<u64>> {
    g.sim.st.series.data.iter().map(|d| d.iter().map(|x| x.to_bits()).collect()).collect()
}

/// The towns standing.
fn towns(g: &Game) -> Vec<usize> {
    (0..g.sim.st.T_max).filter(|&t| g.sim.st.town_active[t]).collect()
}

/// A works the hand may build now: the first method, on the first squares of
/// the first town's market area, that the simulation would take.
fn a_works(g: &Game) -> Option<Edit> {
    let seat = towns(g)[0];
    let near: Vec<usize> = (0..g.sim.st.N).filter(|&c| g.sim.st.catch[c] == seat as i64 && g.sim.st.world.land[c]).take(40).collect();
    for method in &g.sim.content.method_name {
        for &cell in &near {
            let e = Edit::BuildWorks { method: method.clone(), cell };
            if edits::check(&g.sim, &e).is_ok() {
                return Some(e);
            }
        }
    }
    None
}

/// A scripted hand, given the year just played: a town's people, a purse and
/// the harvest multiplied, and now and then a works built. Edits are given
/// between years. Returns how many the simulation refused.
fn orders_for(g: &mut Game) -> usize {
    let year = g.last_year();
    let mut refused = 0;
    let mut give = |g: &mut Game, o: Order| {
        if g.give(o).is_err() {
            refused += 1;
        }
    };
    let ts = towns(g);
    let town = ts[(year as usize) % ts.len()];
    give(g, by_hand(Edit::People { town, factor: if year % 2 == 0 { 1.1 } else { 0.95 } }));
    if year % 3 == 0 {
        give(g, by_hand(Edit::Money { purse: Purse::Households, town: None, factor: 1.2 }));
    }
    if year % 4 == 1 {
        give(g, by_hand(Edit::Harvest { town: Some(town), factor: 0.8 }));
    }
    if year % 5 == 2 {
        if let Some(e) = a_works(g) {
            give(g, by_hand(e));
        }
    }
    // something the simulation refuses: it must leave no trace
    let before = save::check(&g.sim);
    assert!(g.give(by_hand(Edit::People { town: usize::MAX, factor: 1.1 })).is_err());
    assert_eq!(save::check(&g.sim), before, "a refused order changes nothing");
    refused
}

fn play(g: &mut Game, years: usize) {
    for _ in 0..years {
        g.year().unwrap();
        orders_for(g);
    }
}


fn months(g: &mut Game, n: usize) {
    for _ in 0..n {
        assert!(!g.month().unwrap(), "the year turned sooner than the test meant");
    }
}

/// Play on to the year's turn, and hand over what became of the orders that waited.
fn to_turn(g: &mut Game) -> Vec<save::Outcome> {
    while !g.month().unwrap() {}
    g.turn()
}

#[test]
fn a_month_at_a_time_is_the_same_game_as_a_year_at_a_time() {
    let mut a = Game::small(7, 0, 0);
    let mut b = Game::small(7, 0, 0);
    for _ in 0..4 {
        a.year().unwrap();
        orders_for(&mut a);
        for m in 0..12 {
            assert_eq!(b.month, m);
            assert_eq!(b.month().unwrap(), m == 11, "the year turns after December and not before");
        }
        assert!(b.turn().is_empty(), "nothing waited");
        assert!(b.at_turn());
        orders_for(&mut b);
    }
    assert_eq!(b.orders, a.orders);
    assert_eq!(save::check(&b.sim), save::check(&a.sim));
    assert_eq!(series_bits(&b), series_bits(&a));
}

#[test]
fn a_works_ordered_in_the_middle_of_a_year_waits_for_its_turn() {
    let mut a = Game::small(7, 0, 77);
    play(&mut a, 3);
    let at_turn = a.clone();
    months(&mut a, 4);
    assert!(!a.at_turn());
    let untouched = save::check(&a.sim);
    let works = a_works(&a).expect("a works the hand may build");
    let log = a.orders.len();

    // given in May: the works waits and nothing happens yet; an edit that does not wait is carried out at once
    assert_eq!(a.give(by_hand(works.clone())), Ok(save::Done::Waits));
    assert!(a.give(by_hand(Edit::BuildWorks { method: "steam_loom_of_the_future".into(), cell: 0 })).is_err(), "an order that could not be carried out today is refused today");
    assert_eq!(a.waiting, [by_hand(works.clone())]);
    assert_eq!((a.orders.len(), save::check(&a.sim)), (log, untouched.clone()), "an order that waits changes nothing and is not in the log");
    let town = towns(&a)[0];
    assert_eq!(a.give(by_hand(Edit::People { town, factor: 1.1 })), Ok(save::Done::Done));
    assert_eq!((a.orders.len(), a.orders[log].month), (log + 1, 4), "an edit that does not wait is logged with its month");

    // an order taken back is gone
    assert_eq!(a.give(by_hand(works.clone())), Ok(save::Done::Waits));
    assert_eq!(a.cancel(1), Ok(by_hand(works.clone())));
    assert!(a.cancel(1).is_err());

    // saved in July and opened: the same month, the same orders waiting, the same island
    months(&mut a, 2);
    let head = save::head(&a, "July", false, 0);
    assert_eq!((head.year, head.month, head.edits, head.orders), (1752, 6, a.orders.len() + 1, a.orders.len()));
    let mut b = opened(&a);
    assert_eq!((b.month, &b.waiting, b.last_year()), (6, &a.waiting, 1752));
    assert_eq!(b.orders, a.orders);
    assert_eq!(save::check(&b.sim), save::check(&a.sim));
    assert_eq!(save::head(&b, "July", false, 0), head, "saving the game opened writes the same head");

    // the turn: the works is built in both, and logged at month 0 of the turn
    for g in [&mut a, &mut b] {
        let done = to_turn(g);
        assert_eq!(done, [save::Outcome { order: by_hand(works.clone()), result: Ok(save::Done::Done) }]);
        assert!(g.waiting.is_empty() && g.turn().is_empty());
        assert_eq!(g.orders.last(), Some(&save::Given { year: 1753, month: 0, order: by_hand(works.clone()) }));
    }
    assert_eq!(save::check(&b.sim), save::check(&a.sim));

    // the same orders given again on the same land make the same island, and it goes on the same
    let c = given(Game::small(7, 0, 77), &a);
    assert_eq!(c.orders, a.orders);
    assert_eq!(save::check(&c.sim), save::check(&a.sim));
    play(&mut a, 2);
    play(&mut b, 2);
    let mut c = c;
    play(&mut c, 2);
    assert_eq!(save::check(&b.sim), save::check(&a.sim));
    assert_eq!(save::check(&c.sim), save::check(&a.sim));

    // a works ordered in May is built exactly as one ordered at the following turn: the two games are the same game
    let mut waited = at_turn.clone();
    months(&mut waited, 4);
    assert_eq!(waited.give(by_hand(works.clone())), Ok(save::Done::Waits));
    assert_eq!(to_turn(&mut waited)[0].result, Ok(save::Done::Done));
    let mut prompt = at_turn.clone();
    prompt.year().unwrap();
    assert_eq!(prompt.give(by_hand(works.clone())), Ok(save::Done::Done));
    assert_eq!(waited.orders, prompt.orders, "both are in the log as carried out at the turn");
    waited.year().unwrap();
    prompt.year().unwrap();
    assert_eq!(save::check(&waited.sim), save::check(&prompt.sim));
}

#[test]
fn a_save_made_at_a_turn_before_its_orders_are_carried_out_keeps_them() {
    let mut a = Game::small(7, 0, 0);
    play(&mut a, 3);
    months(&mut a, 4);
    let works = a_works(&a).expect("a works the hand may build");
    assert_eq!(a.give(by_hand(works)), Ok(save::Done::Waits));
    // December is played and the books are closed, but `turn` has not been called: the works still waits
    while !a.month().unwrap() {}
    let head = save::head(&a, "", false, 0);
    assert_eq!((head.year, head.month, head.edits - head.orders), (1753, 0, 1));
    let mut b = opened(&a);
    assert_eq!(b.waiting, a.waiting);
    // the turn carries it out in both, and they are the same game after
    for g in [&mut a, &mut b] {
        let done = g.turn();
        assert_eq!(done[0].result, Ok(save::Done::Done), "{done:?}");
        g.year().unwrap();
    }
    assert_eq!(b.orders, a.orders);
    assert_eq!(save::check(&b.sim), save::check(&a.sim));
}

#[test]
fn orders_that_name_anything_at_all_are_refused_or_carried_out_and_the_game_goes_on() {
    let mut g = Game::new(7, 0, 5);
    play(&mut g, 3);
    // every number an edit can hold, at its ends, just inside them and just outside: squares, towns, works
    let numbers = [0usize, 1, 2, 3, 7, 63, 64, 65, 255, 9_999, 10_000, 10_001, 1 << 20, 1 << 32, usize::MAX / 2, usize::MAX - 1, usize::MAX];
    let methods: Vec<String> = g.sim.content.method_name.iter().take(4).cloned().chain(["a works nobody knows".to_string(), String::new()]).collect();
    let mut wild: Vec<Order> = Vec::new();
    for (i, &x) in numbers.iter().enumerate() {
        let factor = [0.0, 0.5, 1.5, -1.0, 1e-300, 1e300][i % 6];
        wild.push(by_hand(Edit::People { town: x, factor }));
        wild.push(by_hand(Edit::Money { purse: Purse::Landlords, town: Some(x), factor }));
        wild.push(by_hand(Edit::Harvest { town: Some(x), factor }));
        wild.push(by_hand(Edit::FoundTown { cell: x }));
        wild.push(by_hand(Edit::BuildWorks { method: methods[i % methods.len()].clone(), cell: x }));
        wild.push(by_hand(Edit::BuildWorks { method: methods[0].clone(), cell: x }));
        wild.push(by_hand(Edit::CloseWorks { works: x }));
        wild.push(by_hand(Edit::FoundUniversity { cell: x }));
        wild.push(by_hand(Edit::CloseUniversity { town: x }));
        wild.push(by_hand(Edit::Forbid { town: x, method: methods[i % methods.len()].clone() }));
        wild.push(by_hand(Edit::RenameTown { town: x, name: format!("Wild {}", ["a", "b", "c"][i % 3]) }));
    }
    // given at a year's turn and in the middle of a year, where a works waits; and given twice
    let played = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let (mut refused, mut carried, mut waits) = (0, 0, 0);
        for round in 0..2 {
            if round == 1 {
                months(&mut g, 5);
            }
            for o in &wild {
                let before = save::check(&g.sim);
                match g.give(o.clone()) {
                    Ok(save::Done::Done) => carried += 1,
                    Ok(save::Done::Waits) => waits += 1,
                    Err(_) => {
                        refused += 1;
                        assert_eq!(save::check(&g.sim), before, "a refused order changes nothing");
                    }
                }
            }
        }
        // and it goes on: the orders that wait are tried at the year's turn, and two more years are played
        for _ in 0..2 {
            g.year().expect("the year is played");
            g.turn();
        }
        (g, refused, carried, waits)
    }));
    let (g, refused, carried, waits) = played.unwrap_or_else(|_| panic!("an order stopped the program"));
    eprintln!("{refused} refused, {carried} carried out, {waits} waited, of {}", 2 * numbers.len() * 11);
    assert!(refused > 100, "{refused} of {} orders were refused", 2 * numbers.len() * 11);
    assert_eq!(refused + carried + waits, 2 * numbers.len() * 11);
    // what was carried out is a game like any other: saved and opened, it is as it was
    assert_eq!(save::check(&opened(&g).sim), save::check(&g.sim));
}

#[test]
fn a_game_with_as_many_families_as_there_are_names_starts_and_plays() {
    assert_eq!(save::MAX_FAMILIES, 30);
    let mut g = Game::small(7, save::MAX_FAMILIES, 0);
    assert_eq!(g.sim.st.families.len(), 30);
    let names: std::collections::BTreeSet<&str> = g.sim.st.families.iter().map(|f| f.surname.as_str()).collect();
    assert_eq!(names.len(), 30, "every family has a surname of its own");
    g.year().unwrap();
    let back = opened(&g);
    assert_eq!(back.sim.st.families.len(), 30);
    assert_eq!(save::check(&back.sim), save::check(&g.sim));
}

#[test]
fn every_saves_head_says_its_land_and_its_rules() {
    // a game's land is a piece of a globe, the land's rule on, and its save's head says which
    let mut g = Game::new(7, 0, 0);
    assert!(g.on_land() && g.sim.st.world.landform.is_some() && g.sim.params.land.globe.frozen.is_none());
    g.year().unwrap();
    let head = save::head(&g, "", false, 0);
    let model = isostate_core::globeland::GlobeParams::game().model();
    assert_eq!((head.planet, head.land_model, head.start.as_str()), (7, model, "settled"));
    assert!(head.settings.plain(), "a piece of a globe is the land as it comes: the head says nothing of it but the land's model");
    // what the Load page asks of a head, without opening it: the planet the game stands on
    assert_eq!(save::head_params(&head).unwrap().land.globe, g.sim.params.land.globe);
    // opened it is the same island to the last digit
    let back = opened(&g);
    assert!(back.on_land());
    assert_eq!(back.sim.st.world.terrain, g.sim.st.world.terrain);
    assert_eq!(save::check(&back.sim), save::check(&g.sim));

    // a game is played under the game's rules and its head says so; the
    // fingerprint is of the rules' numbers, and the same each time it is taken
    assert_eq!(g.rules, Rules::Game);
    assert_eq!(head.rules, save::rules_fingerprint(Rules::Game));
    assert_eq!(save::rules_fingerprint(Rules::Game), save::rules_fingerprint(Rules::Game));

    // the tests' own land: a game there is saved and opened as any other, to the last digit
    let mut t = Game::on_test_land(params::Rules::Game, 7, 0, 0, 1900, false, save::Switches::default(), &Default::default()).unwrap();
    assert!(t.sim.params.land.globe.frozen.is_some());
    assert_ne!(t.sim.st.world.terrain, g.sim.st.world.terrain, "another land");
    t.year().unwrap();
    let back = opened(&t);
    assert_eq!(back.sim.st.world.terrain, t.sim.st.world.terrain);
    assert_eq!(save::check(&back.sim), save::check(&t.sim));
}

/// A game's last year is chosen when it is begun and its save's head says it;
/// a last year the rules do not allow is refused, in a sentence.
#[test]
fn a_games_last_year_is_kept_in_its_save_and_checked() {
    let mut g = Game::new(7, 0, 5);
    play(&mut g, 2);
    assert_eq!(g.to(), 1900);
    let head = save::head(&g, "", false, 0);
    assert_eq!(head.to, 1900);
    assert_eq!(save::head_params(&head).unwrap().end_year, g.sim.params.end_year);
    let back = opened(&g);
    assert_eq!(back.to(), 1900);
    assert_eq!(save::check(&back.sim), save::check(&g.sim));
    // a game to 1900 begun with its year has the very parameters of one begun without it
    let g1900 = Game::under_to(params::Rules::Game, 7, 0, 5, 1900).unwrap();
    assert_eq!(g1900.sim.params, Game::new(7, 0, 5).sim.params);
    // one to 2050 says so, and the head's parameters are the game's
    let g2050 = Game::under_to(params::Rules::Game, 7, 0, 5, 2050).unwrap();
    let head = save::head(&g2050, "", false, 0);
    assert_eq!((g2050.to(), head.to), (2050, 2050));
    assert_eq!(save::head_params(&head).unwrap().end_year, Some(2050));
    // a last year outside 1900 to 2050 is refused
    assert_eq!(save::last_year_allowed(params::Rules::Game, 2051).unwrap_err(), "a game is played to a year from 1900 to 2050, not 2051");
    assert!(save::last_year_allowed(params::Rules::Game, 1899).unwrap_err().ends_with("not 1899"));
    assert!(Game::under_to(params::Rules::Game, 7, 0, 5, 2100).is_err());
    assert_eq!(save::last_year_allowed(params::Rules::Game, 1900), Ok(()));
    assert_eq!(save::LATEST_YEAR, 2050);
}

#[test]
fn dates_are_written_in_utc() {
    assert_eq!(save::utc(0), "1970-01-01 00:00 UTC");
    assert_eq!(save::utc(951_782_400), "2000-02-29 00:00 UTC");
    assert_eq!(save::utc(1_794_366_765), "2026-11-11 03:12 UTC");
}
