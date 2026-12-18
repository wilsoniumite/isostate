//! A world may bring a land sector of its own (docs/worlds/inventory.md at v0.6.0, parts
//! 2 and 3): every rule asks a sector's card, never its name or its place.
//! Here the game's content gains an eighth sector, an orchard on good soil
//! drawn as farmland, with its words on its card, and a game of it is played
//! to 1760 on the tests' island under the game's rules. The orchard gives
//! grain, so that the test needs no good of its own; it is a test's sector,
//! not one for the game.

#![allow(non_snake_case)]

use isostate_core::content::{DEFAULT_CONTENT_TOML, default_content_of};
use isostate_core::land::USE_SECTOR0;
use isostate_core::{test_params, params, sim, tree};

const ORCHARD: &str = "
[[sector]]
name = \"orchard\"
stage = 0
label = \"Orchard\"
good = \"grain\"
alpha = 0.3
A = 12.0
field = \"fertility\"
class = \"farm\"
square = \"an orchard\"
district = \"orchards\"
";

#[test]
fn a_game_with_an_eighth_sector_runs_and_numbers_its_uses_after_it() {
    let text = DEFAULT_CONTENT_TOML.replace("\r\n", "\n");
    let at = text.find("name = \"coalmine\"").expect("the colliery's card");
    let end = at + text[at..].find("\n\n").expect("its end");
    let text = format!("{}\n{}{}", &text[..end], ORCHARD, &text[end..]);
    let C = tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).unwrap();
    assert_eq!(C.NS, 8);
    let s = C.sector_name.iter().position(|n| n == "orchard").unwrap();
    assert_eq!(s, 7);
    assert!(C.tilled(s) && !C.sector_digs[s]);

    let mut P = test_params();
    params::test_land_on(&mut P);
    P.end_year = Some(1760);
    let r = sim::run_with(&P, C, false, true).expect("a game of eight sectors runs");
    let st = &r.state;
    // works, town and derelict ground are numbered on from the eighth sector
    assert_eq!((st.uses.industry, st.uses.urban, st.uses.derelict), (USE_SECTOR0 + 8, USE_SECTOR0 + 9, USE_SECTOR0 + 10));
    let orchard = USE_SECTOR0 + 7;
    assert_eq!(st.uses.square[orchard as usize], "an orchard");
    assert_eq!(isostate_core::ways::serves_word(&st.uses, orchard), "orchards");
    // its land is worked and the rest of the island is drawn as before
    let squares = st.land_use.iter().filter(|&&u| u == orchard).count();
    let hands: f64 = (0..st.ex_cell.len()).filter(|&u| st.ex_sector[u] == s).map(|u| st.ex_labor[u]).sum();
    eprintln!("the orchard in 1760: {squares} squares its main use, {hands:.0} hands");
    assert!(hands > 0.0, "the orchard is worked");
    assert!(st.land_use.iter().any(|&u| u == st.uses.urban), "town ground stands");
}

#[test]
fn a_sector_on_a_field_the_world_does_not_make_is_refused() {
    let text = DEFAULT_CONTENT_TOML.replace("\r\n", "\n");
    let at = text.find("name = \"coalmine\"").expect("the colliery's card");
    let end = at + text[at..].find("\n\n").expect("its end");
    let text = format!("{}\n{}{}", &text[..end], ORCHARD.replace("field = \"fertility\"", "field = \"moonstone\""), &text[end..]);
    let C = tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).unwrap();
    let mut P = test_params();
    params::test_land_on(&mut P);
    let e = sim::try_start(&P, C).err().expect("refused");
    for word in ["orchard", "moonstone", "fertility", "deposits.toml", "forest"] {
        assert!(e.contains(word), "{word:?} is not in {e:?}");
    }
}
