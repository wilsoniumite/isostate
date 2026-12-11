//! The goods' units (docs/designs/units.md): every good of the content has a
//! mass a unit (`unit_t`, tonnes) or says why it has none (`no_mass`), never
//! both. Nothing in play reads either, so this plays no island.
#![allow(non_snake_case)]

use isostate_core::*;

/// Every good, its stage's mass or its reason, in a content.
fn check(C: &Content, what: &str) {
    assert_eq!(C.unit_t.len(), C.G, "{what}: a unit for each good");
    assert_eq!(C.no_mass.len(), C.G, "{what}: a reason for each good");
    for g in 0..C.G {
        let name = &C.good_name[g];
        match (C.unit_t[g], C.no_mass[g].trim().is_empty()) {
            (Some(t), true) => assert!(t > 0.0 && t < 1.0, "{what}: {name} weighs {t} t a unit, which is no unit of this content (a few kilograms to some tens)"),
            (None, false) => {}
            (Some(t), false) => panic!("{what}: {name} has both a mass ({t} t) and no_mass {:?}: say one", C.no_mass[g]),
            (None, true) => panic!("{what}: {name} has no unit_t and no no_mass saying why (data/content.toml; docs/designs/units.md)"),
        }
    }
}

#[test]
fn every_good_has_a_unit_or_a_reason_for_none() {
    // the content with every stage of the tree laid, the game's goods after 1900 too
    check(&tree::game_content_at(u32::MAX), "every stage");
    // and as a run is played on it, the overlay laid over stage 0 by the game's rules
    check(&tree::content(&default_params(), default_content()).unwrap(), "the game's rules");
    // stage 0 alone, read from the file with no tree laid
    check(&default_content(), "stage 0");
}

#[test]
fn grain_is_a_month_of_bread() {
    // Grain's unit is the needs': a head eats 1.0 of food a month and a unit of grain
    // is 1.0 of food, so a unit is a twelfth of the quarter of wheat (480 lb) a head
    // ate in a year, 40 lb. (The other goods weigh their `weight` times grain's when
    // written; a later change to a weight need not move its unit, and is not held here.)
    let C = tree::game_content_at(u32::MAX);
    let grain = C.good_index["grain"];
    let food = C.service_name.iter().position(|s| s == "food").unwrap();
    let lb = 0.45359237e-3;
    assert!((C.unit_t[grain].unwrap() - 40.0 * lb).abs() < 0.0001, "grain: {:?} t a unit", C.unit_t[grain]);
    assert_eq!(C.subsistence[food], 1.0, "a head eats 1.0 of food a month");
    assert_eq!(C.props[(grain, food)], 1.0, "a unit of grain is 1.0 of food");
}
