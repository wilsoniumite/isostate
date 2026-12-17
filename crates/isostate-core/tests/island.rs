//! The island's settings (isostate_core::island, docs/rules/land.md, "The
//! island's settings"): a game made with some of them is remembered by its save
//! and played again on the same island, a save of an earlier version's land
//! is refused in one sentence, and each setting does to the land what it says.
//!
//! The game with settings is played on the land as it comes, planet 7's piece
//! (a guard: a game is the same twice on any land). What each of the island
//! maker's own settings does is read on the tests' frozen island
//! (`params::test_island`), whose settings they are; a piece of a globe has
//! its knobs (tests/globeland.rs). Both under the game's rules, on the settled
//! island; they lean on no island's history, only on a game being the same
//! twice and on what the land is made of, which no rule of the economy touches.
#![allow(non_snake_case)]

use isostate_core::island::Island;
use isostate_core::landcells::{generate_land, land_alone};
use isostate_core::params::{Rules, test_island};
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

#[test]
fn a_game_made_with_three_settings_and_gone_on_with_is_the_one_played_straight_through() {
    // planet 7's piece, six families, to 1780: twice the ore, half the woods, and half as many again of people
    let island = Island::parse("ore=2,woods=0.5,people=200000").unwrap();
    let begin = || Game::begin_with(Rules::Game, 7, 6, 1_000, 1900, false, Switches::default(), &island).unwrap();
    let mut straight = begin();
    assert_eq!((straight.sim.params.land.riches.ore, straight.sim.params.land.riches.woods, straight.sim.params.pop0), (2.0, 0.5, 200_000));
    assert_eq!(straight.island(), island);
    let mut played = begin();
    for g in [&mut straight, &mut played] {
        years(g, 6);
        g.give(Order::ByHand { edit: isostate_core::edits::Edit::People { town: 1, factor: 1.1 } }).unwrap();
        years(g, 6);
        for _ in 0..5 {
            g.month().unwrap();
        }
    }
    // saved five months into 1762 and gone on with
    let text = played.save(2_000).to_text();
    assert!(text.contains(r#""island": {"ore":2.0,"woods":0.5,"people":200000.0}"#), "{text}");
    let loaded = save::load(&Save::from_text(&text).unwrap(), |_| {}).unwrap();
    assert!(!loaded.drifted && loaded.refused.is_empty());
    let mut back = loaded.game;
    assert_eq!(back.sim.params, straight.sim.params);
    assert_eq!(back.island(), island);
    for g in [&mut straight, &mut back] {
        for _ in 0..7 {
            g.month().unwrap();
        }
        g.turn();
        years(g, 18);
        assert_eq!(g.last_year(), 1780);
    }
    assert_eq!(save::check(&back.sim), save::check(&straight.sim));
    assert!(series_bits(&back) == series_bits(&straight), "every series to the bit");
    // and a game made with no setting writes none
    let plain = Game::begin_with(Rules::Game, 7, 2, 0, 1900, false, Switches::default(), &Island::default()).unwrap();
    assert!(!plain.save(0).to_text().contains("island"));
}

#[test]
fn a_save_of_an_earlier_version_is_read_and_refused_in_one_sentence() {
    // made by main's code of 27 November 2026, which is 0.2.0's (island 7, six families, the
    // seat moved to town 1 at the turn of 1755, saved four months into 1760), on the island
    // maker's land, which was the land as it came and said nothing. It still reads, so that
    // a list of saved games can say what it is; it is not played, and the reason is one
    // sentence, the same wherever it is said.
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/settled_main_1760.json")).unwrap();
    let s = Save::from_text(&text).unwrap();
    assert!(s.format < save::FORMAT && s.land && s.island.plain());
    assert_eq!((s.seed, s.families, s.year, s.month), (7, 6, 1759, 4));
    assert_eq!(s.refused(), Some(save::EARLIER_LAND));
    assert_eq!(save::EARLIER_LAND, "made by an earlier version on a land this version no longer makes");
    assert_eq!(save::load(&s, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));
    // (and the tests' own door is not a way round it)
    assert!(save::load_on_test_island(&s, |_| {}).unwrap_err().starts_with(save::EARLIER_LAND));
    // so is a save in today's layout that says another land: the island maker's, or the first model's
    let mut made = Game::begin(Rules::Game, 7, 2, 0, 1900, false, Switches::default()).unwrap().save(0);
    assert!(made.format == save::FORMAT && made.land && made.refused().is_none(), "a game's own save is played");
    made.island.globe = Some(false);
    assert_eq!(save::load(&made, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));
    made.island.globe = None;
    made.land = false;
    assert_eq!(save::load(&made, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));
    // Naming a globe in an earlier layout cannot turn it into the current world.
    made.land = true;
    made.format = 3;
    made.island.globe = Some(true);
    assert_eq!(made.refused(), Some(save::EARLIER_WORLD));
    assert_eq!(save::load(&made, |_| {}).unwrap_err(), save::EARLIER_WORLD);
    // (the same layout with no word of a globe is 0.2's, as the kept save above)
    made.island.globe = None;
    assert_eq!(save::load(&made, |_| {}).err().as_deref(), Some(save::EARLIER_LAND));
}

#[test]
fn a_game_refuses_a_setting_that_does_not_apply() {
    let said = |words: &str| Island::parse(words).unwrap();
    let ask = |words: &str, landfall: bool| Game::begin_with(Rules::Game, 7, 1, 0, 1900, landfall, Switches::default(), &said(words)).err().unwrap_or_default();
    let on_test = |words: &str, old: bool| Game::on_test_island(Rules::Game, 7, 1, 0, 1900, old, false, Switches::default(), &said(words)).err().unwrap_or_default();
    assert!(ask("towns=3", true).contains("landfall begins with one town"));
    assert!(ask("radius=5000", false).contains("outside its range"));
    // the island maker's own on a piece of a globe, the game's land
    assert!(ask("hills=1200", false).contains("does nothing on a piece of a globe"));
    // and no setting asks for another land
    assert!(Island::parse("globe=0,hills=1200").unwrap_err().contains(isostate_core::island::ONE_LAND));
    // on the tests' islands: a setting out of its range, and the riches where the land's rule is off
    assert!(on_test("hills=3000", false).contains("outside its range"));
    assert!(on_test("coal=2", true).contains("the land's rule is on"));
}

#[test]
fn each_setting_does_to_the_land_what_it_says() {
    let seed = 2;
    let P = test_island();
    let with = |words: &str| {
        let mut Q = test_island();
        Island::parse(words).unwrap().set(&mut Q).unwrap();
        Q.land
    };
    let plain = land_alone(seed, P.W, P.H, &P.land);
    // the land alone is the island to the bit, with no first towns and the woods not thinned
    let full = generate_land(seed, P.W, P.H, P.n_towns, &P.land);
    assert!(plain.town_sites.is_empty() && full.town_sites.len() == 6);
    assert_eq!((&plain.land, &plain.h, &plain.fertility, &plain.coal), (&full.land, &full.h, &full.fertility, &full.coal));
    assert_eq!(plain.forest0, plain.forest_pot);
    let count = |v: &[f64]| v.iter().filter(|&&x| x > 0.0).count();
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    // riches: plentiful coal is more coalfield as well as richer; scarce stone is less stone
    let rich = land_alone(seed, P.W, P.H, &with("coal=2,stone=0.5,woods=0.5"));
    assert_eq!(rich.land, plain.land);
    assert!(count(&rich.coal) > count(&plain.coal) && sum(&rich.coal) > sum(&plain.coal), "coal cells {} against {}", count(&rich.coal), count(&plain.coal));
    assert!(sum(&rich.rock) < sum(&plain.rock) && sum(&rich.forest_pot) < sum(&plain.forest_pot));
    assert!(rich.coal.iter().chain(&rich.ore).chain(&rich.rock).chain(&rich.clay).chain(&rich.forest_pot).all(|&x| (0.0..=1.0).contains(&x)));
    assert_eq!(rich.fertility, plain.fertility);
    // no lakes
    let dry = land_alone(seed, P.W, P.H, &with("lakes=0"));
    assert_eq!(dry.landform.as_ref().unwrap().lakes.len(), 0);
    // more rain, more river
    let rivers = |w: &isostate_core::world::World| w.river.iter().filter(|&&r| r).count();
    let wet = land_alone(seed, P.W, P.H, &with("rain=1400"));
    assert!(rivers(&wet) > rivers(&plain), "{} river cells against {}", rivers(&wet), rivers(&plain));
    // more towns stand closer, and are all found
    let mut many = test_island();
    Island::parse("towns=12").unwrap().set(&mut many).unwrap();
    assert_eq!(generate_land(seed, P.W, P.H, many.n_towns, &many.land).town_sites.len(), 12);
}
