//! The planet in hand shared between the start page and the planet's own view
//! (`globeland::whole_in_hand`, `give_to_hand`): a planet the view made and
//! gave to the hand is the one the hand gives back, and a region laid flat
//! from it is the area the game makes there, to the bit. So the page's map,
//! Make planet and Begin need not make the planet the view made, and the
//! other way about.
//!
//! A program of its own, since holding a planet is the program's (a static):
//! beside the tests of tests/globeland.rs it would lend them a planet they did
//! not make. On the small planet of the globe's own tests, in the full one's
//! place, as tests/globeland.rs keeps its planets; no rule is played.

use isostate_core::globeland::{self, GlobeParams};

#[test]
fn a_planet_given_to_the_hand_is_the_one_its_regions_are_laid_from() {
    let dir = std::env::temp_dir().join(format!("isostate-planet-hand-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    globeland::set_cache_dir(dir.clone());
    globeland::hold_planets(true);
    let seed = 3;
    let s = globeland::small_planet();
    let p = isostate_globe::make(seed, &s);
    let w = isostate_globe::wear(&p);
    let whole = std::sync::Arc::new((p, w));
    let g = GlobeParams::game();
    assert!(globeland::whole_in_hand(seed, &g).is_none(), "nothing is in hand before it is given");
    globeland::give_to_hand(seed, &g, whole.clone());
    let held = globeland::whole_in_hand(seed, &g).expect("the planet given is in hand");
    assert!(std::sync::Arc::ptr_eq(&held, &whole), "the hand gives back another planet than the one given");
    assert!(globeland::planet_in_hand(seed, &g));
    // (another planet's name finds nothing: the hand is the one planet's)
    assert!(globeland::whole_in_hand(seed + 1, &g).is_none());
    // a region laid flat from the hand, where the page asks for it, as the game makes it: nothing
    // is kept yet, so `area` would make the planet if the hand did not hold it
    let made_before = globeland::planets_made();
    let mut at = g.clone();
    (at.lat, at.lon) = (Some(-10.0), Some(60.0));
    let from_hand = globeland::area(seed, &at).expect("a region laid flat from the planet in hand");
    let own = globeland::area(seed, &g).expect("the game's own region, from the planet in hand");
    assert_eq!(globeland::planets_made(), made_before, "a planet was made though it was in hand");
    // (`make_at` makes the planet afresh, and lets go of the one in hand: it comes last)
    let made = globeland::make_at(seed, &s, at.at()).expect("the region made on the small planet");
    assert!(from_hand == made, "the region laid flat from the hand is not the one made there");
    let made_own = globeland::make(seed, &s).expect("the game's own region made on the small planet");
    assert!(own == made_own, "the game's own region laid flat from the hand is not the one made");
    assert_eq!(globeland::planets_made(), made_before + 2);
    globeland::hold_planets(false);
    let _ = std::fs::remove_dir_all(&dir);
}
