//! A planet's model survives the old preset's retirement.
use isostate_core::globeland::{self, GlobeParams};
use isostate_core::params::{Rules, test_params};
use isostate_core::save::{Game, Switches};

#[test]
fn the_retired_preset_is_refused_before_making_a_planet() {
    let old = Switches { experimental: true, ..Default::default() };
    assert!(Game::begin(Rules::Game, 7, 6, 0, 1900, false, old).is_err());
    assert!(Game::on_test_island(Rules::Game, 7, 6, 0, 1900, false, false, old, &Default::default()).is_err());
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
    assert!(g.arcshore && test_params().land.globe == g && !GlobeParams::default().arcshore);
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

/// The margins' shortening (`GlobeParams::shorten`, docs/designs/globe.md at the tag v0.6.0,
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
