//! The island's settings (isostate_core::island, docs/rules/land.md, "The
//! island's settings"): a game made with some of them is the same game played
//! straight through or gone on with, a setting that does not apply is refused,
//! and each setting does to the land what it says. (A save of an earlier
//! version's land, a list of edits, was refused here in one sentence until 18
//! December 2026; a save is the whole game now, and the viewer refuses the old
//! kind in its own tests.)
//!
//! The game with settings is played on the land as it comes, planet 7's piece
//! (a guard: a game is the same twice on any land). What the riches and the
//! towns do is read on the tests' land (`params::test_land`); a piece of a
//! globe has its knobs (tests/globeland.rs). Both under the game's rules, on
//! the settled island; they lean on no island's history, only on a game being
//! the same twice and on what the land is made of, which no rule of the
//! economy touches.
#![allow(non_snake_case)]

use isostate_core::island::Island;
use isostate_core::landcells::{generate_land, land_alone};
use isostate_core::params::{Rules, test_land};
use isostate_core::save::{Game, Switches};

#[test]
fn a_game_refuses_a_setting_that_does_not_apply() {
    let said = |words: &str| Island::parse(words).unwrap();
    let ask = |words: &str, landfall: bool| Game::begin_with(Rules::Game, 7, 0, 1900, if landfall { "landfall" } else { "half" }, Switches::default(), &said(words)).err().unwrap_or_default();
    let on_test = |words: &str| Game::on_test_land(Rules::Game, 7, 0, 1900, false, Switches::default(), &said(words)).err().unwrap_or_default();
    assert!(ask("towns=3", true).contains("landfall begins with one town"));
    assert!(ask("radius=5000", false).contains("outside its range"));
    // the island maker's own are gone, and no setting asks for another land
    assert!(Island::parse("hills=1200").unwrap_err().contains("no setting called"));
    assert!(Island::parse("globe=0,hills=1200").unwrap_err().contains(isostate_core::island::ONE_LAND));
    // on the tests' land: a setting out of its range, and the planet's knobs, which no planet takes
    assert!(on_test("stone=30").contains("outside its range"));
    assert!(on_test("radius=500").contains("a knob of the globe's"));
}

#[test]
fn each_setting_does_to_the_land_what_it_says() {
    let seed = 2;
    let P = test_land();
    let with = |words: &str| {
        let mut Q = test_land();
        Island::parse(words).unwrap().set(&mut Q).unwrap();
        Q.land
    };
    let plain = land_alone(seed, P.W, P.H, &P.land);
    // the land alone is the land to the bit, with no first towns and the woods not thinned
    let full = generate_land(seed, P.W, P.H, P.n_towns, &P.land);
    assert!(plain.town_sites.is_empty() && full.town_sites.len() == 6);
    assert_eq!((&plain.land, &plain.h, &plain.fertility, &plain.ore_or_zero("coal")), (&full.land, &full.h, &full.fertility, &full.ore_or_zero("coal")));
    assert_eq!(plain.forest0, plain.forest_pot);
    let count = |v: &[f64]| v.iter().filter(|&&x| x > 0.0).count();
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    // riches: plentiful coal is more coalfield as well as richer; scarce stone is less stone
    // (coal is said by the riches' own number: `coal=` is the planet's knob)
    let mut rich_land = with("stone=0.5,woods=0.5");
    rich_land.riches.coal = 2.0;
    let rich = land_alone(seed, P.W, P.H, &rich_land);
    assert_eq!(rich.land, plain.land);
    assert!(count(&rich.ore_or_zero("coal")) > count(&plain.ore_or_zero("coal")) && sum(&rich.ore_or_zero("coal")) > sum(&plain.ore_or_zero("coal")), "coal cells {} against {}", count(&rich.ore_or_zero("coal")), count(&plain.ore_or_zero("coal")));
    assert!(sum(&rich.rock) < sum(&plain.rock) && sum(&rich.forest_pot) < sum(&plain.forest_pot));
    assert!(rich.ore_or_zero("coal").iter().chain(&rich.ore_or_zero("iron")).chain(&rich.rock).chain(&rich.clay).chain(&rich.forest_pot).all(|&x| (0.0..=1.0).contains(&x)));
    assert_eq!(rich.fertility, plain.fertility);
    // more towns stand closer, and as many are found as there is room for
    let mut many = test_land();
    Island::parse("towns=8").unwrap().set(&mut many).unwrap();
    assert_eq!(generate_land(seed, P.W, P.H, many.n_towns, &many.land).town_sites.len(), 8);
}
