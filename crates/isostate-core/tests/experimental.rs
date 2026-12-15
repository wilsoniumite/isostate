//! The experimental rules (`experimental.rs`, docs/designs/experimental.md):
//! each line of the set is a switch that sets and moves something, the set
//! laid by a game's switches is the set laid by `--experimental`, a save made
//! under them says so and is played again under them, and off nothing moves.
//!
//! The saved game is played on the tests' frozen island (`Game::on_test_island`),
//! so that no planet is made. The planet's lowland, the set's first line from
//! 11 to 14 December 2026 and the game's since, is held by its settings here
//! (a save made before it by tests/save.rs), and the planet itself by the
//! globe's own tests.
#![allow(non_snake_case)]

use isostate_core::experimental::{self, SET};
use isostate_core::globeland::{self, GlobeParams};
use isostate_core::params::{Rules, default_params};
use isostate_core::save::{self, Game, Save, Switches};

const ON: Switches = Switches { settlers: None, ideas_by_sea: None, experimental: true };

#[test]
fn each_line_of_the_set_is_a_switch_that_moves_the_settled_island() {
    for line in SET {
        let mut P = default_params();
        let before = P.clone();
        P = isostate_core::sweep::set_field(&P, line.name, &isostate_core::sweep::parse_value(line.value)).unwrap_or_else(|e| panic!("{}: {e}", line.name));
        assert_ne!(P, before, "{} = {} is already the game's", line.name, line.value);
        assert!(!line.says.is_empty() && line.says.split_whitespace().count() <= 12, "{}: {:?}", line.name, line.says);
        assert!(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join(line.page).is_file(), "{}: no page {}", line.name, line.page);
    }
    let mut P = default_params();
    experimental::lay(&mut P).unwrap();
    assert!(experimental::laid(&P) && !experimental::laid(&default_params()));
}

#[test]
fn off_the_switches_leave_the_start_as_it_was_and_on_they_lay_the_set() {
    for landfall in [false, true] {
        let mut P = default_params();
        if landfall {
            isostate_core::landfall::landfall(&mut P);
        }
        let start = P.clone();
        let mut off = P.clone();
        assert_eq!(Switches::default().set(&mut off), Switches::default());
        assert_eq!(off, start, "landfall {landfall}");
        let mut on = P.clone();
        assert_eq!(ON.set(&mut on), ON);
        let mut laid = P.clone();
        experimental::lay(&mut laid).unwrap();
        assert_eq!(on, laid, "landfall {landfall}");
        assert!(on.tree.causes && on.abroad.ideas && on.tasks.rungs && on.tasks.whole && on.tasks.enabled);
        on.check().unwrap_or_else(|e| panic!("landfall {landfall}: the set is refused: {e}"));
        // the lowland is the game's and no longer the set's: laid or not, the planet is the same
        assert_eq!(on.land.globe, start.land.globe);
        // a start's switch asked for by name wins over the set
        let mut alone = P.clone();
        let asked = Switches { ideas_by_sea: Some(false), ..ON };
        assert_eq!(asked.set(&mut alone).ideas_by_sea, Some(false));
        assert!(!alone.abroad.ideas && alone.tree.causes);
    }
}

/// The planet's lowland is the game's since 14 December 2026: the game's
/// settings are `ARCSHORE` laid on the default's; off, the planet is the one
/// every game had until then, under its old file's name; and the game's
/// planet keeps the name the experimental rules' planet had (the same
/// settings, so the same key), so a player's kept experimental planet is read
/// as the game's, as it should be.
#[test]
fn the_lowland_is_the_games_planet_and_off_the_planet_is_the_one_it_was() {
    let json = |s: isostate_globe::Settings| serde_json::to_value(s).unwrap();
    let g = GlobeParams::game();
    assert!(g.arcshore && default_params().land.globe == g && !GlobeParams::default().arcshore);
    let mut laid = isostate_globe::Settings::default();
    for (name, v) in globeland::ARCSHORE {
        laid.set(name, v).unwrap();
    }
    assert_eq!(json(g.settings().unwrap()), json(laid));
    let s = g.settings().unwrap();
    assert_eq!((s.arc_yield_km, s.arc_bump_m, s.rock.arc_km), (0.8, 0.0, 0.4));
    assert!(s.wear.delta && s.ice.river_fill && s.ice.sawtooth && !s.deep.delta);
    // off: the default's settings, the planet every game had until 14 December, under its own name
    let off = GlobeParams { arcshore: false, ..GlobeParams::game() };
    assert_eq!(json(off.settings().unwrap()), json(isostate_globe::Settings::default()));
    assert_ne!(globeland::cache_path(7, &off).unwrap(), globeland::cache_path(7, &g).unwrap());
    // the experimental rules' planet of 11 to 14 December: the game's land with the switch thrown
    let was = GlobeParams { arcshore: true, ..off.clone() };
    assert_eq!(globeland::cache_path(7, &was).unwrap(), globeland::cache_path(7, &g).unwrap());
    // written only when on, so parameters written before (with no such line) read back as off
    assert!(!serde_json::to_string(&off).unwrap().contains("arcshore"));
    assert!(serde_json::to_string(&g).unwrap().contains("\"arcshore\":true"));
    let before: GlobeParams = serde_json::from_str(r#"{"enabled":true}"#).unwrap();
    assert_eq!(before, off);
}

#[test]
fn a_save_under_the_experimental_rules_says_so_and_is_played_again_under_them() {
    let mut g = Game::on_test_island(Rules::Game, 3, 2, 0, 1900, false, false, ON, &Default::default()).unwrap();
    assert!(experimental::laid(&g.sim.params) && g.begun.experimental);
    for _ in 0..2 {
        g.year().unwrap();
        g.turn();
    }
    let text = g.save(0).to_text();
    assert!(text.contains("\"experimental\": true"), "{text}");
    let back = Save::from_text(&text).unwrap();
    assert!(back.experimental);
    let loaded = save::load_on_test_island(&back, |_| {}).unwrap();
    assert_eq!(loaded.game.sim.params, g.sim.params);
    assert_eq!(save::check(&loaded.game.sim), save::check(&g.sim));
    // and a game under the game's rules writes no such line
    let plain = Game::on_test_island(Rules::Game, 3, 2, 0, 1900, false, false, Switches::default(), &Default::default()).unwrap();
    assert!(!plain.save(0).to_text().contains("experimental"));
}

/// The margins' shortening (`GlobeParams::shorten`, docs/designs/globe.md,
/// "The high mountains by their cause"): off in the game and in `Default`,
/// written only when on, laid on the lowland (the land's model 3), and its
/// planet is another, under a name of its own. No planet is made here.
#[test]
fn the_shortening_is_off_in_the_game_and_is_the_lands_model_3() {
    let json = |s: isostate_globe::Settings| serde_json::to_value(s).unwrap();
    let g = GlobeParams::game();
    assert!(!g.shorten && !GlobeParams::default().shorten && g.model() == 2 && GlobeParams::default().model() == 1);
    assert!(!g.settings().unwrap().shorten && !serde_json::to_string(&g).unwrap().contains("shorten"));
    let on = GlobeParams { shorten: true, ..g.clone() };
    assert_eq!(on.model(), 3);
    let mut laid = g.settings().unwrap();
    laid.shorten = true;
    laid.arc_whole = true;
    assert_eq!(json(on.settings().unwrap()), json(laid));
    // the shortening is laid on the lowland: alone, it is the same land
    let alone = GlobeParams { arcshore: false, ..on.clone() };
    assert_eq!(globeland::cache_path(7, &alone).unwrap(), globeland::cache_path(7, &on).unwrap());
    assert_ne!(globeland::cache_path(7, &on).unwrap(), globeland::cache_path(7, &g).unwrap());
    // a model sets the switches, and a model this version does not know is refused
    for m in 1..=3 {
        let mut p = GlobeParams::game();
        p.set_model(m).unwrap();
        assert_eq!(p.model(), m);
    }
    assert!(GlobeParams::game().set_model(4).is_err() && GlobeParams::game().set_model(0).is_err());
}
