//! What a region can ever make (`can_make`, docs/designs/made-when.md):
//! planet 7's numbers, the default start, as they stood on 21 December 2026.

#![allow(non_snake_case)]
use isostate_core::can_make;
use isostate_core::params::Rules;
use isostate_core::save::{Game, Switches};

#[test]
fn planet_7_makes_151_of_its_goods_and_lacks_gas_sulphur_tin_tungsten_nickel_and_platinum() {
    let g = Game::begin_with(Rules::Game, 7, 0, 1900, "half", Switches::default(), &Default::default()).expect("a start");
    let (st, C) = (&g.sim.st, &g.sim.content);
    let r = can_make::region(st, C);
    assert_eq!((C.G, r.count), (249, 151), "goods, and those planet 7's ground reaches");
    let root = |name: &str| r.roots.iter().find(|x| C.good_name[x.good] == name).map(|x| x.opens.len());
    // the grounds it has none of, and how many goods each alone would add
    assert_eq!(root("ore_natural_gas_field_ore_rich_54_m"), Some(27));
    assert_eq!(root("ore_native_sulfur_in_salt_domes_ore_rich_300_m"), Some(21));
    assert_eq!(root("ore_lode_tin_ore_rich_50_m"), Some(5));
    assert_eq!(root("ore_tungsten_skarn_ore_rich_50_m"), Some(4));
    assert_eq!(root("ore_nickel_laterite_ore_rich"), Some(2));
    assert_eq!(root("ore_layered_intrusion_chromite_and_platinum_reef_ore_rich_50_m"), Some(2));
    assert_eq!(C.good_name[r.roots[0].good], "ore_natural_gas_field_ore_rich_54_m");
    // what the start knows of its ground is no more than the ground holds
    let known = can_make::region_known(st, C);
    assert!(known.count <= r.count);
    assert!((0..C.G).all(|g| !known.can[g] || r.can[g]));
}
