//! Saved games: a game played for thirty years with edits by hand of many
//! kinds, saved, and loaded comes back the same to the last digit, and goes on
//! the same; a save the rules no longer agree with loads anyway, and says what
//! it could not repeat.
#![allow(non_snake_case)]

use isostate_core::edits::{Edit, Purse};
use isostate_core::save::{self, Game, Order, Save};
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


#[test]
fn a_save_the_rules_no_longer_agree_with_says_so() {
    let mut a = Game::small(7, 0, 5);
    play(&mut a, 6);
    let saved = a.save(0);
    let edited = saved.orders.iter().position(|g| matches!(g.order.edit(), Edit::People { .. })).expect("the script changed a town's people");

    // orders the simulation refuses now are skipped and counted, and the rest is played
    let mut odd = saved.clone();
    odd.orders.insert(0, save::Given { year: 1750, month: 0, order: by_hand(Edit::BuildWorks { method: "steam_loom_of_the_future".into(), cell: 10 }) });
    odd.orders.insert(1, save::Given { year: 1750, month: 0, order: by_hand(Edit::Discover { tech: "a thing nobody knows".into(), town: 0 }) });
    odd.orders.push(save::Given { year: 1900, month: 0, order: by_hand(Edit::People { town: 0, factor: 1.1 }) });
    let b = save::load_on_test_island(&odd, |_| {}).unwrap();
    assert_eq!(b.refused.len(), 3, "{:?}", b.refused);
    assert!(b.refused[0].1.contains("no method called"), "{}", b.refused[0].1);
    assert!(b.refused[1].1.contains("no method or technique called"), "{}", b.refused[1].1);
    assert!(b.refused[2].1.contains("after the save's last year"), "{}", b.refused[2].1);
    assert!(!b.drifted, "refused orders change nothing, so the island stands as it was saved");
    assert_eq!(b.game.orders, saved.orders, "the log to go on with holds what was carried out");
    assert_eq!(save::check(&b.game.sim), save::check(&a.sim));

    // an order that is missing (as if the rules had refused it) leaves the island standing differently
    let mut less = saved.clone();
    less.orders.remove(edited);
    let c = save::load_on_test_island(&less, |_| {}).unwrap();
    assert!(c.drifted, "the island is not as the save says it stood");
    assert_eq!(c.game.last_year(), a.last_year(), "it is still played to the year it was saved in");

    // other rules are noticed before anything is played
    let mut old = saved.clone();
    old.rules.fingerprint = "0000000000000000".into();
    assert!(!old.same_rules());

    // a game is played under the game's rules and its save says so; the
    // fingerprint is of the rules' numbers, and the same each time it is taken
    assert_eq!(saved.rules.name, "game");
    assert_eq!(saved.rules, save::rules_id(Rules::Game));
    assert_eq!(save::rules_id(Rules::Game), save::rules_id(Rules::Game));
    assert_eq!(saved.played_under(), Rules::Game);
    // a save that names the port (whose rules went on 3 December 2026) is
    // played again under the game's, and its rules are not today's
    let mut port_saved = saved.clone();
    port_saved.rules.name = "port".into();
    assert_eq!(port_saved.played_under(), Rules::Game);
    assert!(!port_saved.same_rules());
    // rules this version has never heard of are taken for the game's, and are not today's
    let mut odd_rules = saved.clone();
    odd_rules.rules.name = "house".into();
    assert_eq!(odd_rules.played_under(), Rules::Game);
    assert!(!odd_rules.same_rules());

    // a later layout is refused by name; rubbish is not a save
    let later = Save { format: save::FORMAT + 1, ..saved.clone() }.to_text();
    assert!(Save::from_text(&later).unwrap_err().contains("later version"));
    assert!(Save::from_text("{\"seed\": 7}").unwrap_err().contains("not a saved game"));
    assert!(Save::from_text("").unwrap_err().contains("not a saved game"));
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

    // saved in July and loaded: the same month, the same orders waiting, the same island
    months(&mut a, 2);
    let saved = a.save(0);
    assert_eq!((saved.year, saved.month, saved.waiting.len()), (1752, 6, 1));
    let text = saved.to_text();
    assert!(text.contains("\"month\": 6,") && text.contains("\"waiting\": [{"), "{text}");
    let read = Save::from_text(&text).unwrap();
    assert_eq!(read, saved);
    let mut years = Vec::new();
    let b = save::load_on_test_island(&read, |sim| years.push(sim.year - 1)).unwrap();
    assert_eq!(years, [1750, 1751, 1752], "the year in progress is not handed over as a year");
    assert!(b.refused.is_empty() && !b.drifted, "{:?}", b.refused);
    let mut b = b.game;
    assert_eq!((b.month, &b.waiting, b.last_year()), (6, &a.waiting, 1752));
    assert_eq!(save::check(&b.sim), save::check(&a.sim));
    assert_eq!(b.save(0), saved, "saving the loaded game writes the same file");

    // the turn: the works is built in both, and logged at month 0 of the turn
    for g in [&mut a, &mut b] {
        let done = to_turn(g);
        assert_eq!(done, [save::Outcome { order: by_hand(works.clone()), result: Ok(save::Done::Done) }]);
        assert!(g.waiting.is_empty() && g.turn().is_empty());
        assert_eq!(g.orders.last(), Some(&save::Given { year: 1753, month: 0, order: by_hand(works.clone()) }));
    }
    assert_eq!(save::check(&b.sim), save::check(&a.sim));

    // the log plays again to the same island
    let c = save::load_on_test_island(&Save::from_text(&a.save(0).to_text()).unwrap(), |_| {}).unwrap();
    assert!(c.refused.is_empty() && !c.drifted);
    assert_eq!(c.game.orders, a.orders);
    play(&mut a, 2);
    play(&mut b, 2);
    let mut c = c.game;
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
    let saved = a.save(0);
    assert_eq!((saved.year, saved.month, saved.waiting.len()), (1753, 0, 1));
    let b = save::load_on_test_island(&Save::from_text(&saved.to_text()).unwrap(), |_| {}).unwrap();
    assert!(b.refused.is_empty() && !b.drifted, "{:?}", b.refused);
    let mut b = b.game;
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
fn a_file_that_says_what_no_game_could_have_written_is_refused() {
    let mut g = Game::new(7, 0, 5);
    play(&mut g, 2);
    let good = g.save(0);
    assert_eq!(good.sound(), Ok(()));
    // a game saved before its first year says the year before it, and one that is over its last
    let unplayed = Game::new(7, 0, 5).save(0);
    assert_eq!((unplayed.year, unplayed.sound()), (1749, Ok(())));
    assert_eq!(Save { year: 1900, ..good.clone() }.sound(), Ok(()));

    // refused as text, and refused by `load` when it never was text, before a year is played.
    // (Until 17 December 2026 the refusal was also timed against making the island by the wall
    // clock, which a busy machine can upset; the panic below still says no year was played.)
    let refused = |s: Save| {
        let as_text = Save::from_text(&s.to_text()).unwrap_err();
        let loaded = save::load(&s, |_| panic!("a year of a save that is refused was played")).unwrap_err();
        assert_eq!(as_text, loaded);
        assert!(as_text.starts_with("not a saved game the game wrote: "), "{as_text}");
        as_text
    };
    // the year 5000 was once taken at its word and announced as 3,251 years to play
    assert!(refused(Save { year: 5000, ..good.clone() }).ends_with("it says the game had reached the year 5000, and the game's years are 1750 to 1900"));
    assert!(refused(Save { year: 1901, ..good.clone() }).contains("the year 1901"));
    assert!(refused(Save { year: 1748, ..good.clone() }).contains("the year 1748"));
    assert!(refused(Save { year: -3, ..good.clone() }).contains("the year -3"));
    // families: none in a game now, and no more than have names
    assert_eq!(save::MAX_FAMILIES, 30);
    assert!(refused(Save { families: 31, ..good.clone() }).ends_with("it names 31 families, and a game has from 0 to 30 families, not 31"));
    assert!(refused(Save { families: 4_000_000_000, ..good.clone() }).contains("it names 4000000000 families"));
    assert_eq!(good.families, 0);
    assert_eq!(save::families_allowed(0), Ok(()));
    assert_eq!(save::families_allowed(31).unwrap_err(), "a game has from 0 to 30 families, not 31");
    // months: a save is made with none to eleven of the year played
    assert_eq!(Save { month: 11, ..good.clone() }.sound(), Ok(()));
    assert!(refused(Save { month: 12, ..good.clone() }).contains("it says 12 months of a year had been played"));
    assert!(refused(Save { format: 0, ..good.clone() }).contains("layout 0"));
    // an order is dated twelve months into a year at the most
    let mut late = good.clone();
    late.orders.push(save::Given { year: 1751, month: 13, order: by_hand(Edit::People { town: 0, factor: 1.1 }) });
    assert!(refused(late).contains("an order dated 13 months into 1752"));

    // what an order names is the simulation's to refuse, one order at a time: the rest is played
    let mut wild = good.clone();
    wild.orders.push(save::Given { year: 1751, month: 0, order: by_hand(Edit::People { town: usize::MAX, factor: 1.1 }) });
    wild.orders.push(save::Given { year: 1751, month: 0, order: by_hand(Edit::CloseWorks { works: usize::MAX }) });
    wild.orders.push(save::Given { year: 1751, month: 0, order: by_hand(Edit::FoundTown { cell: usize::MAX }) });
    wild.orders.push(save::Given { year: 1751, month: 0, order: by_hand(Edit::BuildWorks { method: g.sim.content.method_name[0].clone(), cell: usize::MAX }) });
    let back = save::load(&Save::from_text(&wild.to_text()).unwrap(), |_| {}).unwrap();
    assert_eq!(back.refused.len(), 4, "{:?}", back.refused);
    assert_eq!(back.game.orders, good.orders);
    assert!(!back.drifted);
}

#[test]
fn orders_that_name_anything_at_all_are_refused_or_carried_out_and_the_game_goes_on() {
    let mut g = Game::new(7, 0, 5);
    play(&mut g, 3);
    let good = g.save(0);
    // every number an edit can hold, at its ends, just inside them and just outside: squares, towns, works
    let numbers = [0usize, 1, 2, 3, 7, 63, 64, 65, 255, 9_999, 10_000, 10_001, 1 << 20, 1 << 32, usize::MAX / 2, usize::MAX - 1, usize::MAX];
    let methods: Vec<String> = g.sim.content.method_name.iter().take(4).cloned().chain(["a works nobody knows".to_string(), String::new()]).collect();
    let mut wild: Vec<Order> = Vec::new();
    for (i, &x) in numbers.iter().enumerate() {
        let factor = [0.0, 0.5, 1.5, -1.0, f64::NAN, 1e300][i % 6];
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
    // dated at every turn of the game, at each year's end (twelve months in) and in the middle of
    // a year; in any order; and left waiting
    let mut doctored = good.clone();
    doctored.orders = wild.iter().enumerate().map(|(i, o)| save::Given { year: 1749 + (i as i64 * 5) % 4, month: [0, 12, 5, 0, 11, 1][i % 6], order: o.clone() }).collect();
    doctored.orders.push(save::Given { year: i64::MIN, month: 0, order: by_hand(Edit::People { town: 1, factor: 1.1 }) });
    doctored.orders.push(save::Given { year: i64::MAX, month: 12, order: by_hand(Edit::People { town: 1, factor: 1.1 }) });
    doctored.month = 7;
    doctored.waiting = wild.clone();
    doctored.seed = u64::MAX;
    doctored.started = u64::MAX;
    doctored.rules.name = "rules nobody knows".to_string();
    assert!(save::load(&doctored, |_| {}).is_err(), "an unknown world cannot supply the rules for the orders");
    doctored.rules = good.rules.clone();
    let text = doctored.to_text();
    // the file is read and played: what cannot be done is refused, an order at a time, and nothing stops the program
    let played = std::panic::catch_unwind(|| {
        let mut back = save::load(&Save::from_text(&text).expect("it is a saved game by its layout"), |_| {}).expect("it loads");
        let refused = back.refused.len();
        let carried = back.game.orders.len();
        // and it goes on: the orders that wait are tried at the year's turn, and two more years are played
        for _ in 0..2 {
            back.game.year().expect("the year is played");
            back.game.turn();
        }
        let again = save::load(&Save::from_text(&back.game.save(0).to_text()).unwrap(), |_| {}).expect("what it saves loads");
        (refused, carried, again.refused.len(), again.drifted)
    });
    let (refused, carried, refused_again, drifted) = played.unwrap_or_else(|_| panic!("an order in a file stopped the program"));
    assert!(refused > 100, "{refused} of {} orders were refused", doctored.orders.len());
    assert_eq!(refused + carried, doctored.orders.len());
    // what was carried out is a game like any other: saved and loaded, it comes back as it was
    assert_eq!((refused_again, drifted), (0, false));
}

#[test]
fn a_game_with_as_many_families_as_there_are_names_starts_and_plays() {
    let mut g = Game::small(7, save::MAX_FAMILIES, 0);
    assert_eq!(g.sim.st.families.len(), 30);
    let names: std::collections::BTreeSet<&str> = g.sim.st.families.iter().map(|f| f.surname.as_str()).collect();
    assert_eq!(names.len(), 30, "every family has a surname of its own");
    g.year().unwrap();
    let back = save::load_on_test_island(&Save::from_text(&g.save(0).to_text()).unwrap(), |_| {}).unwrap();
    assert!(!back.drifted);
}

#[test]
fn every_save_says_its_land_and_only_a_globes_is_played_again() {
    // a game's land is a piece of a globe, the land's rule on, and its save says so
    let mut g = Game::new(7, 0, 0);
    assert!(g.on_land() && g.sim.st.world.landform.is_some() && g.sim.params.land.globe.enabled);
    g.year().unwrap();
    let saved = g.save(0);
    assert!(saved.land && saved.same_rules() && saved.format == save::FORMAT && saved.refused().is_none());
    let text = saved.to_text();
    let model = isostate_core::globeland::GlobeParams::game().model();
    let layout = format!("\"format\": {}", save::FORMAT);
    assert!(text.contains("\"land\": true") && text.contains(&layout) && text.contains(&format!("\"land_model\": {model}")) && !text.contains("globe"), "{text}");
    // played again it is the same island to the last digit
    let back = save::load(&Save::from_text(&text).unwrap(), |_| {}).unwrap();
    assert!(back.game.on_land() && !back.drifted && back.refused.is_empty());
    assert_eq!(back.game.sim.st.world.terrain, g.sim.st.world.terrain);
    assert_eq!(save::check(&back.game.sim), save::check(&g.sim));

    // Earlier worlds are refused even if the land, fingerprint and orders
    // happen to agree. The saved planet cannot be prepared for replay either.
    assert_eq!(saved.params().unwrap().land.globe, g.sim.params.land.globe);
    assert!(!saved.planet_anew() && saved.same_land_anew());
    // (a game of the earlier development build, layouts 7 and 8, is refused in a sentence of its own)
    for format in 4..save::FORMAT {
        let earlier = Save { format, ..saved.clone() };
        let said = if format >= 7 { save::EARLIER_BUILD } else { save::EARLIER_WORLD };
        assert_eq!(earlier.refused(), Some(said));
        assert!(earlier.params().is_err());
        assert_eq!(save::load(&earlier, |_| panic!("earlier world")).unwrap_err(), said);
        assert!(save::load_on_test_island(&earlier, |_| {}).is_err());
    }
    for incompatible in [
        Save { experimental: true, ..saved.clone() },
        Save { ideas_by_sea: Some(true), ..saved.clone() },
        Save { land_model: None, ..saved.clone() },
    ] {
        assert!(incompatible.params().is_err());
        assert!(save::load(&incompatible, |_| {}).is_err());
    }

    // the same file in an earlier layout was made on the island maker's island, the land as it
    // came then: it reads, and is not played, here or on any other land
    let before = Save::from_text(&text.replace(&layout, "\"format\": 3")).unwrap();
    assert!(before.island.plain() && before.refused() == Some(save::EARLIER_LAND));
    assert_eq!(save::load(&before, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));
    // so is one with the land's line struck out (as one made before layout 3), the first model's island
    let mut struck: serde_json::Value = serde_json::from_str(&text).unwrap();
    struck.as_object_mut().unwrap().remove("land");
    let struck = Save::from_text(&struck.to_string()).unwrap();
    assert!(!struck.land);
    assert_eq!(save::load(&struck, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));

    // the tests' own islands: a game there says which it stands on, `load` refuses it as it
    // refuses those, and the tests' own door plays it again to the last digit
    for old_island in [false, true] {
        let mut t = Game::on_test_island(params::Rules::Game, 7, 0, 0, 1900, old_island, false, save::Switches::default(), &Default::default()).unwrap();
        assert_eq!((t.on_land(), t.sim.st.world.landform.is_some(), t.sim.params.land.globe.enabled), (!old_island, !old_island, false));
        assert_ne!(t.sim.st.world.terrain, g.sim.st.world.terrain, "another island");
        t.year().unwrap();
        let s = t.save(0);
        assert_eq!((s.land, s.island.globe, s.refused()), (!old_island, (!old_island).then_some(false), Some(save::EARLIER_LAND)));
        let s = Save::from_text(&s.to_text()).unwrap();
        assert!(s.params().is_err());
        assert_eq!(save::load(&s, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));
        let back = save::load_on_test_island(&s, |_| {}).unwrap();
        assert!(!back.drifted && back.refused.is_empty());
        assert_eq!(save::check(&back.game.sim), save::check(&t.sim));
    }
    // (and that door plays no save of the game's own land)
    assert!(save::load_on_test_island(&saved, |_| {}).is_err());
}

/// A save made before the game's rules took the island maker's land, by
/// main's own build of 19 November 2026 (c21ab02) in the layout of the day
/// (2), with no line for the land: island 7, six families, the family
/// choosing its trade, building, buying land, moving its seat, two edits by
/// hand, saved five months into 1775 with the seat's move waiting. It stood
/// on the first model's island. Until 0.3.0 it was played again there; the
/// game makes one land now, so it is read, for a list to say what it is, and
/// refused in the game's one sentence for it.
#[test]
fn a_save_made_on_the_first_island_is_read_and_not_played() {
    let text = include_str!("data/old_island_1775.json");
    assert!(!text.contains("\"land\""), "the file is as main wrote it, with no line for the land");
    let saved = Save::from_text(text).unwrap();
    assert_eq!((saved.format, saved.land, saved.seed, saved.families, saved.year, saved.month), (2, false, 7, 6, 1774, 5));
    // (its orders, a family's among them, are not read: a game of an earlier layout is never played)
    assert!(saved.orders.is_empty() && saved.waiting.is_empty());
    assert_eq!(saved.refused(), Some(save::EARLIER_LAND));
    assert_eq!(save::load(&saved, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));
}


/// A save that does not say how far its game is played is a game to 1900, as
/// every save before the run to 2050 was; a save's year is checked against its
/// own last year; and a last year the rules do not allow is refused, in a
/// sentence, whether a game is begun with it or a save says it.
#[test]
fn a_games_last_year_is_kept_in_its_save_and_checked() {
    let mut g = Game::new(7, 0, 5);
    play(&mut g, 2);
    assert_eq!(g.to(), 1900);
    let good = g.save(0);
    assert_eq!(good.to, None);
    assert!(!good.to_text().contains("\"to\""), "a game to 1900 writes the save it always wrote");
    let back = save::load(&Save::from_text(&good.to_text()).unwrap(), |_| {}).unwrap();
    assert!(!back.drifted);
    assert_eq!(back.game.to(), 1900);
    // a game to 1900 begun with its year has the very parameters of one begun without it
    let g1900 = Game::under_to(params::Rules::Game, 7, 0, 5, 1900).unwrap();
    assert_eq!(g1900.sim.params, Game::new(7, 0, 5).sim.params);
    assert_eq!(g1900.save(0).to, None);

    // a save of 1950 that does not say it is played past 1900 is refused as it always was; one that says 2050 is sound
    let late = Save { year: 1950, ..good.clone() };
    assert!(late.sound().unwrap_err().ends_with("it says the game had reached the year 1950, and the game's years are 1750 to 1900"));
    assert_eq!(Save { to: Some(2050), ..late.clone() }.sound(), Ok(()));
    assert_eq!(Save { year: 2050, to: Some(2050), ..good.clone() }.sound(), Ok(()));
    assert!(Save { year: 1951, to: Some(1950), ..good.clone() }.sound().unwrap_err().ends_with("the game's years are 1750 to 1950"));
    // a last year outside 1900 to 2050 is refused
    let said = |to: i64, rules: &str| {
        let mut s = Save { to: Some(to), ..good.clone() };
        s.rules.name = rules.to_string();
        s.sound().unwrap_err()
    };
    assert_eq!(said(2051, "game"), "not a saved game the game wrote: it says it is played to 2051, and a game is played to a year from 1900 to 2050, not 2051");
    assert!(said(1899, "game").ends_with("not 1899"));
    assert_eq!(Save { to: Some(1900), ..good.clone() }.sound(), Ok(()));
    // and so is a game begun with one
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
