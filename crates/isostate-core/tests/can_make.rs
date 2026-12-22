//! What a region can ever make (`can_make`, docs/designs/made-when.md):
//! planet 7's numbers, the default start, as they stood on 21 December 2026.

#![allow(non_snake_case)]
use isostate_core::can_make;
use isostate_core::params::Rules;
use isostate_core::save::{Game, Switches};

#[test]
fn planet_7s_ground_reaches_three_fifths_of_the_goods_and_lacks_gas_sulphur_tin_tungsten_nickel_and_platinum() {
    let g = Game::begin_with(Rules::Game, 7, 0, 1900, "half", Switches::default(), &Default::default()).expect("a start");
    let (st, C) = (&g.sim.st, &g.sim.content);
    let r = can_make::region(st, C);
    // 151 of 249 when it was first counted; 153 of 251 since crude oil's two goods joined (wells bored deeper);
    // 145 of 237 since the comfort pick names only what a household keeps (21 December 2026, with
    // the month's line): fourteen goods left the game, eight of them goods this ground reached, and
    // gas, sulphur and lode tin each open one good fewer
    assert_eq!((C.G, r.count), (237, 145), "goods, and those planet 7's ground reaches");
    let root = |name: &str| r.roots.iter().find(|x| C.good_name[x.good] == name).map(|x| x.opens.len());
    // the grounds it has none of, and how many goods each alone would add
    assert_eq!(root("ore_natural_gas_field_ore_rich_54_m"), Some(26));
    assert_eq!(root("ore_native_sulfur_in_salt_domes_ore_rich_300_m"), Some(20));
    assert_eq!(root("ore_lode_tin_ore_rich_50_m"), Some(4));
    assert_eq!(root("ore_tungsten_skarn_ore_rich_50_m"), Some(4));
    assert_eq!(root("ore_nickel_laterite_ore_rich"), Some(2));
    assert_eq!(root("ore_layered_intrusion_chromite_and_platinum_reef_ore_rich_50_m"), Some(2));
    assert_eq!(C.good_name[r.roots[0].good], "ore_natural_gas_field_ore_rich_54_m");
    // what the start knows of its ground is no more than the ground holds
    let known = can_make::region_known(st, C);
    assert!(known.count <= r.count);
    assert!((0..C.G).all(|g| !known.can[g] || r.can[g]));
    // the land alone, before a start is built, reads the same (the start page's and the globe's)
    let land = isostate_core::landcells::generate_land(g.sim.params.seed, g.sim.params.W, g.sim.params.H, g.sim.params.n_towns, &g.sim.params.land);
    assert_eq!(can_make::of_world(&land, C), r, "the land laid and the start built read alike");
    // the card's words: each ground once, the most first
    let lacks = can_make::lacks(&r, C);
    let t = std::time::Instant::now();
    let said = can_make::of_kept(7, &Default::default()).expect("planet 7 reads").expect("planet 7's region is kept");
    println!("of_kept read planet 7 in {:.1} s", t.elapsed().as_secs_f64());
    assert_eq!(said, can_make::Said { can: 145, of: 237, lacks: lacks.clone() });
    println!("planet 7 lacks {lacks:?}");
    assert_eq!(lacks.first().map(|(w, n)| (w.as_str(), *n)), Some(("gas", 26)));
    let words: Vec<&str> = lacks.iter().map(|(w, _)| w.as_str()).collect();
    assert_eq!(words.iter().filter(|&&w| w == "tin").count(), 1, "tin is named once: {words:?}");
    // a good the region cannot make says which ground it waits on
    let wanting = can_make::wanting(&r, C);
    assert!((0..C.G).all(|x| !r.can[x] || wanting[x].is_none()));
    let tin = (0..C.G).find(|&x| C.good_name[x] == "el_sn").or_else(|| (0..C.G).find(|&x| C.good_label[x].eq_ignore_ascii_case("tin")));
    if let Some(tin) = tin {
        assert_eq!(wanting[tin].as_deref(), Some("tin"));
    }
}
