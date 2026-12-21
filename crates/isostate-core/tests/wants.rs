//! The bench of the one rule for every need (docs/rules/wants.md).
//!
//! First single households of the game's own needs and goods: poor, middling
//! and rich, each in a good year and a dear one. Then one town of three goods
//! and two groups, cleared together within one budget: a dear harvest cuts meat
//! before bread, and a loaf that is not there leaves its shilling in the purse.
#![allow(non_snake_case)]

use isostate_core::content::DEFAULT_CONTENT_TOML;
use isostate_core::wants::{self, Buyer, Market, Need, Shop};
use isostate_core::*;

/// The game's own content: the Matter world the game plays, with its foods.
fn game_content() -> Content {
    tree::content(&default_params(), default_content()).unwrap()
}

/// One household's choice: what it buys of each good a head, and what it pays for each need.
fn household(C: &Content, P: &Params, price: &[f64], x: f64) -> (Vec<f64>, Vec<f64>) {
    let needs = wants::needs(C, P);
    let servers = C.household_servers(&vec![-1; C.NT]).into_owned();
    let shop = Shop::at(price, &servers, &needs);
    let (mut low, mut more, mut each) = (vec![0.0; C.S], vec![0.0; C.S], Vec::new());
    wants::choose(x, &needs, &C.weights, &shop, &vec![0.0; C.S], &mut low, &mut more);
    wants::goods_of(&shop, &low, &more, &mut each);
    let (mut q, mut paid) = (vec![0.0; C.G], vec![0.0; C.S]);
    for &(s, g, n, _) in &each {
        q[g] += n;
        paid[s] += n * price[g];
    }
    (q, paid)
}

/// The cost of the floors a head, the cheapest way, at `price`.
fn floors(C: &Content, P: &Params, price: &[f64]) -> f64 {
    let needs = wants::needs(C, P);
    let servers = C.household_servers(&vec![-1; C.NT]).into_owned();
    let shop = Shop::at(price, &servers, &needs);
    (0..C.S).filter(|&s| shop.least[s].is_finite()).map(|s| needs[s].floor * shop.least[s]).sum()
}

#[test]
fn poor_middling_and_rich_in_a_good_year_and_a_dear_one() {
    let C = game_content();
    let P = default_params();
    let (grain, food) = (C.gi("grain"), 0);
    let table = C.service_name.iter().position(|n| n == "table").unwrap();
    let good: Vec<f64> = C.base_price.clone();
    let foods: Vec<usize> = C.servers[food].iter().map(|&(g, _)| g).collect();
    // a dear year: a harvest short of grain takes its price up by three tenths, and
    // the other foods of the land by a quarter, so bread stays the cheapest a ration
    // (checked: at 1750's hours a tonne grain costs 0.88 of milk a ration, and a dearth
    // of half would move the floor to milk, which this bench is not about)
    let mut dear = good.clone();
    for &g in &foods {
        dear[g] *= if g == grain { 1.3 } else { 1.25 };
    }
    let a_ration = |p: &[f64], g: usize| p[g] / C.props[(g, food)];
    for &g in &foods {
        assert!(g == grain || a_ration(&dear, grain) < a_ration(&dear, g), "in the dear year {} is cheaper a ration than bread", C.good_name[g]);
    }
    // the staple is the floor's mix (docs/rules/wants.md, "Floors first, the cheapest ways",
    // 21 December 2026): bread and the foods that cost nearly the same a ration, milk at these
    // prices, and the dearer foods are the rest. (Bread alone until then, with every other food
    // counted dearer: a dear year in which grain rises more than milk moves part of the floor
    // from bread to milk, which read as the poor eating 1.23 times the dearer foods.)
    let needs = wants::needs(&C, &P);
    let servers = C.household_servers(&vec![-1; C.NT]).into_owned();
    let staple: Vec<usize> = Shop::at(&good, &servers, &needs).floor[food].iter().map(|&(g, _)| g).collect();
    assert!(staple.contains(&grain) && staple.len() < foods.len(), "the floor's foods: {:?}", staple.iter().map(|&g| &C.good_name[g]).collect::<Vec<_>>());
    let dearer: Vec<usize> = foods.iter().copied().filter(|g| !staple.contains(g)).collect();
    let base = floors(&C, &P, &good);
    let mut last_share = [f64::INFINITY; 2];
    for (who, times) in [("poor", 1.3), ("middling", 3.0), ("rich", 15.0)] {
        let x = base * times;
        let (q_good, paid_good) = household(&C, &P, &good, x);
        let (q_dear, paid_dear) = household(&C, &P, &dear, x);
        for (year, q, paid, price) in [("good", &q_good, &paid_good, &good), ("dear", &q_dear, &paid_dear, &dear)] {
            // the money is spent exactly
            let spent: f64 = paid.iter().sum();
            assert!((spent - x).abs() < 1e-9 * x, "{who}, {year}: spent {spent} of {x}");
            // the floors first: the bare living of food is had whoever can buy it
            let fed: f64 = foods.iter().map(|&g| q[g] * C.props[(g, food)]).sum();
            if x >= floors(&C, &P, price) {
                assert!(fed >= C.subsistence[food] - 1e-9, "{who}, {year}: {fed} of food");
            } else {
                // below the bare living every floor is cut alike: hunger
                assert!(fed < C.subsistence[food], "{who}, {year}: {fed} of food");
            }
            // and the ends hold
            assert!(fed <= C.ends[food] + 1e-9, "{who}, {year}: {fed} past food's end");
            let drunk: f64 = (0..C.G).map(|g| q[g] * C.props[(g, table)]).sum();
            assert!(drunk <= C.ends[table] + 1e-9, "{who}, {year}: {drunk} past drink's end");
        }
        // a smaller share for food as people grow richer, in both years
        for (i, paid) in [&paid_good, &paid_dear].into_iter().enumerate() {
            let share = paid[food] / x;
            assert!(share < last_share[i], "{who}: food's share {share} is not below the poorer household's {}", last_share[i]);
            last_share[i] = share;
        }
        // a dear year cuts the dearer foods before bread: the staple falls by
        // less than they do (and is not cut at all at the floor)
        let fell = |q: &[f64], set: &[usize]| set.iter().map(|&g| q[g] * C.props[(g, food)]).sum::<f64>();
        let (b0, b1) = (fell(&q_good, &staple), fell(&q_dear, &staple));
        let (m0, m1) = (fell(&q_good, &dearer), fell(&q_dear, &dearer));
        if times >= 10.0 {
            // near food's end a dear year only changes the mix a little: the rich eat as before
            assert!((m1 / m0 - 1.0).abs() < 0.1 && (b1 / b0 - 1.0).abs() < 0.1, "{who}: {} and {}", m1 / m0, b1 / b0);
        } else if m0 > 0.0 {
            assert!(m1 / m0 < b1 / b0, "{who}: the dearer foods fell to {} of a good year's, the staple to {}", m1 / m0, b1 / b0);
        }
        eprintln!(
            "{who:9} x {x:.4}: food {:.1}% good, {:.1}% dear; the staple {:.3} -> {:.3} rations, other food {:.4} -> {:.4}",
            100.0 * paid_good[food] / x, 100.0 * paid_dear[food] / x, b0, b1, m0, m1
        );
    }
}

#[test]
fn a_family_with_two_cheap_foods_eats_both() {
    let C = game_content();
    let P = default_params();
    let (grain, meat) = (C.gi("grain"), C.gi("meat"));
    let mut price = C.base_price.clone();
    // meat as cheap a ration as bread
    price[meat] = price[grain] / C.props[(grain, 0)] * C.props[(meat, 0)];
    let x = floors(&C, &P, &price) * 5.0;
    let (q, _) = household(&C, &P, &price, x);
    assert!(q[grain] > 0.0 && q[meat] > 0.0, "bread {} and meat {}", q[grain], q[meat]);
    // above the floor the two share alike
    let above = |g: usize| q[g] * C.props[(g, 0)] - if g == grain { C.subsistence[0] } else { 0.0 };
    assert!(above(meat) > 0.5 * above(grain), "meat {} against bread {}", above(meat), above(grain));
}

#[test]
fn below_the_bare_living_every_floor_is_cut_alike_and_nothing_else_is_bought() {
    let C = game_content();
    let P = default_params();
    let price = C.base_price.clone();
    let x = floors(&C, &P, &price) * 0.6;
    let (q, paid) = household(&C, &P, &price, x);
    let spent: f64 = paid.iter().sum();
    assert!((spent - x).abs() < 1e-9 * x);
    let fed: f64 = C.servers[0].iter().map(|&(g, p)| q[g] * p).sum();
    assert!((fed - 0.6 * C.subsistence[0]).abs() < 1e-9, "{fed}");
}

// ---------------------------------------------------------------- one town

/// Bread, meat and cloth: two foods and a need with no end.
fn town_needs() -> (Vec<Need>, Vec<Vec<(usize, f64)>>) {
    let needs = vec![Need { floor: 1.0, end: 1.7, width: 2.0 }, Need { floor: 0.05, end: f64::INFINITY, width: 0.25 }];
    let servers = vec![vec![(0, 1.0), (1, 1.0)], vec![(2, 1.0)]];
    (needs, servers)
}

const BREAD: usize = 0;
const MEAT: usize = 1;
const CLOTH: usize = 2;

/// One town: 90 hands at 2 a head and 10 owners at 20, plenty of everything
/// but what `stock` says, at `price`.
fn town(price: &[f64; 3], stock: &[f64; 3]) -> wants::Cleared {
    let (needs, servers) = town_needs();
    let weights = [0.4, 0.6];
    let held = [0.0, 0.0];
    let buyers = [
        Buyer { heads: 90.0, money: 90.0 * 2.0, held: &held, weights: &weights },
        Buyer { heads: 10.0, money: 10.0 * 20.0, held: &held, weights: &weights },
    ];
    let none = [0.0; 3];
    let mk = Market { price, stock, others: &none, plant: &none, plant_waits: true };
    wants::clear_town(&mk, &buyers, &needs, &servers)
}

fn total(c: &wants::Cleared, g: usize) -> f64 {
    c.got.iter().map(|row| row[g]).sum()
}

#[test]
fn a_dear_harvest_cuts_meat_before_bread() {
    let plenty = [1e9; 3];
    let good = town(&[1.0, 2.5, 1.0], &plenty);
    // the harvest is a third short, and the price step has taken bread up by half
    let dear = town(&[1.5, 2.5, 1.0], &plenty);
    let (b, m) = (total(&dear, BREAD) / total(&good, BREAD), total(&dear, MEAT) / total(&good, MEAT));
    assert!(m < b, "meat fell to {m} of a good year's, bread to {b}");
    // the hands keep their floor of bread and give up their meat first
    assert!(dear.got[0][BREAD] >= 90.0);
    assert!(dear.got[0][MEAT] / good.got[0][MEAT] < dear.got[0][BREAD] / good.got[0][BREAD]);
    // every group spends what it has: one budget
    for (k, money) in [(0, 180.0), (1, 200.0)] {
        for c in [&good, &dear] {
            let spent: f64 = c.spend[k].iter().sum();
            assert!((spent - money).abs() < 1e-9 * money, "group {k} spent {spent} of {money}");
        }
    }
    eprintln!("bread {b:.3}, meat {m:.3}; the hands' meat {:.2} -> {:.2}", good.got[0][MEAT], dear.got[0][MEAT]);
}

#[test]
fn a_loaf_that_is_not_there_is_sought_of_the_other_foods_on_the_shelf() {
    let price = [1.0, 2.5, 1.0];
    let plenty = town(&price, &[1e9; 3]);
    // half the bread the town would buy is on the shelves
    let want = total(&plenty, BREAD);
    let short = town(&price, &[0.5 * want, 1e9, 1e9]);
    // the shelves are emptied of bread and no more is sold than there was
    assert!((total(&short, BREAD) - 0.5 * want).abs() < 1e-9 * want);
    // the hands' shilling for the bread not there buys meat, the food still on
    // the shelf, as far as it goes and no further than the food left unmet;
    // cloth, another need, gets no more, and what is left stays in the purse.
    // (Until 20 December 2026 it all stayed in the purse: no more meat than
    // with plenty. The supply turn's round four found towns hungry beside
    // shelves of other foods: rules/wants.md.)
    let meant = 0.5 * plenty.got[0][BREAD] * price[BREAD];
    let more_meat = short.got[0][MEAT] - plenty.got[0][MEAT];
    assert!(more_meat > 0.0 && more_meat * price[MEAT] <= meant * (1.0 + 1e-9), "meat {more_meat}");
    assert!((short.got[0][CLOTH] - plenty.got[0][CLOTH]).abs() < 1e-9 * plenty.got[0][CLOTH], "cloth");
    let held = 180.0 - short.spend[0].iter().sum::<f64>();
    assert!((held - (meant - more_meat * price[MEAT])).abs() < 1e-9 * 180.0, "held {held}");
    // with no food at all on the shelves, the food money is held, not spent on cloth
    let bare = town(&price, &[0.0, 0.0, 1e9]);
    assert!((bare.got[0][CLOTH] - plenty.got[0][CLOTH]).abs() < 1e-9 * plenty.got[0][CLOTH]);
    assert!(bare.spend[0].iter().sum::<f64>() < 0.9 * 180.0);
    // nobody spends more than it holds, and what is spent is what the goods cost
    for (k, money) in [(0, 180.0), (1, 200.0)] {
        let spent: f64 = short.spend[k].iter().sum();
        let cost: f64 = (0..3).map(|g| short.got[k][g] * price[g]).sum();
        assert!(spent <= money * (1.0 + 1e-12) && (spent - cost).abs() < 1e-9 * money);
    }
    // every group and the other buyers of the day's trade get one share
    assert!((short.fill[BREAD] - total(&short, BREAD) / short.ask.iter().map(|r| r[BREAD]).sum::<f64>()).abs() < 1e-9);
}

#[test]
fn others_and_plant_are_served_as_the_market_always_served_them() {
    let (needs, servers) = town_needs();
    let weights = [0.4, 0.6];
    let held = [0.0, 0.0];
    let buyers = [Buyer { heads: 100.0, money: 200.0, held: &held, weights: &weights }];
    let price = [1.0, 1.6, 1.0];
    let others = [60.0, 0.0, 0.0];
    let plant = [0.0, 0.0, 50.0];
    let stock = [100.0, 1e9, 1e9];
    let mk = Market { price: &price, stock: &stock, others: &others, plant: &plant, plant_waits: true };
    let c = wants::clear_town(&mk, &buyers, &needs, &servers);
    // bread: the households and the works share it alike
    let first: f64 = c.ask[0][BREAD];
    assert!((c.fill[BREAD] - 100.0 / (first + 60.0)).abs() < 1e-12);
    // cloth: plant waits for the day's trade, and there is plenty
    assert_eq!(c.fill_plant[CLOTH], 1.0);
}

#[test]
fn the_content_refuses_weights_whose_every_need_has_an_end() {
    let text = DEFAULT_CONTENT_TOML.replace(
        "ends = { food = 1.7, table = 1.0 }",
        "ends = { food = 1.7, table = 1.0, warmth = 9, shelter = 9, clothing = 9, implements = 9, comfort = 9, wares = 9 }",
    );
    assert!(tree::lay(&default_content(), DEFAULT_CONTENT_TOML, tree::GAME_STAGE).is_ok());
    assert!(tree::lay(&default_content(), &text, tree::GAME_STAGE).is_err());
}
