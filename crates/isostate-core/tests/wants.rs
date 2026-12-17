//! The households' choice over the needs (`wants::choose`): with no end it is
//! the linear expenditure system (and Engel's lean on it, by one set or a set
//! for each town) to the bit; with ends the money is spent exactly, nothing
//! falls as the budget rises, and no need reaches its end; the content refuses
//! a set whose every need with a share has an end.
#![allow(non_snake_case)]

use isostate_core::content::{DEFAULT_CONTENT_TOML, default_content_of};
use isostate_core::econ;
use isostate_core::engel::{self, EngelParams};
use isostate_core::mat::Mat;
use isostate_core::wants::{self, Rich};
use isostate_core::*;

// ---------------------------------------------------------------- the ends

/// A small generator of numbers, so that the cases are the same every time.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// The game's content at the game's stage of the tree.
fn game_content() -> Content {
    tree::lay(&test_content(), DEFAULT_CONTENT_TOML, tree::GAME_STAGE).unwrap()
}

/// Random budgets a head and unit prices for `T` towns of the content's needs.
fn cases(C: &Content, T: usize, seed: u64) -> (Vec<f64>, Mat) {
    let mut r = Lcg(seed);
    let unit = Mat::from_vec(T, C.S, (0..T * C.S).map(|_| 0.2 + 3.0 * r.next()).collect());
    let sub: Vec<f64> = (0..T).map(|t| (0..C.S).map(|s| C.subsistence[s] * unit[(t, s)]).sum()).collect();
    let pc = (0..T).map(|t| sub[t] * (0.3 + 30.0 * r.next())).collect();
    (pc, unit)
}

fn bits(a: &Mat, b: &Mat) -> bool {
    a.data.iter().zip(&b.data).all(|(x, y)| x.to_bits() == y.to_bits())
}

#[test]
fn service_lists_follow_the_goods_in_the_content_as_played() {
    for C in [test_content(), game_content()] {
        assert_eq!(C.servers.len(), C.S);
        for s in 0..C.S {
            let dense: Vec<_> = (0..C.G).filter_map(|g| (C.props[(g, s)] > 0.0).then_some((g, C.props[(g, s)]))).collect();
            assert_eq!(C.servers[s], dense);
        }
    }
}

#[test]
fn with_no_end_the_choice_is_the_linear_expenditure_system_to_the_bit() {
    let C = game_content();
    let E = EngelParams::game();
    let none = vec![f64::INFINITY; C.S];
    let rich = C.shares_rich.clone();
    let rows = Mat::from_vec(5, C.S, (0..5).flat_map(|_| C.shares_lean.clone()).collect());
    for seed in 1..20 {
        let (pc, unit) = cases(&C, 5, seed);
        let les = econ::les(&pc, &unit, &C.subsistence, &C.shares);
        let got = wants::choose(&pc, &unit, &C.subsistence, &C.shares, Rich::Off, &E, Some(&none));
        assert!(bits(&les.0, &got.0) && les.1 == got.1, "econ::les");
        let les = engel::les(&pc, &unit, &C.subsistence, &C.shares, &rich, &E);
        let got = wants::choose(&pc, &unit, &C.subsistence, &C.shares, Rich::One(&rich), &E, None);
        assert!(bits(&les.0, &got.0), "engel::les");
        let les = engel::les_rows(&pc, &unit, &C.subsistence, &C.shares, &rows, &E);
        let got = wants::choose(&pc, &unit, &C.subsistence, &C.shares, Rich::Rows(&rows), &E, Some(&none));
        assert!(bits(&les.0, &got.0), "engel::les_rows");
    }
}

#[test]
fn with_ends_the_money_is_spent_exactly_nothing_falls_and_no_need_reaches_its_end() {
    let C = game_content();
    let E = EngelParams::game();
    let food = C.service_name.iter().position(|n| n == "food").unwrap();
    let mut ends = vec![f64::INFINITY; C.S];
    ends[food] = 1.7;
    let rich = C.shares_rich.clone();
    for seed in 1..30 {
        let (pc, unit) = cases(&C, 4, seed);
        for rich in [Rich::Off, Rich::One(&rich)] {
            let (q, sub) = wants::choose(&pc, &unit, &C.subsistence, &C.shares, rich, &E, Some(&ends));
            for t in 0..4 {
                let spent: f64 = (0..C.S).map(|s| q[(t, s)] * unit[(t, s)]).sum();
                assert!(((spent - pc[t]) / pc[t]).abs() < 1e-12, "spent {spent} of {}", pc[t]);
                assert!(q[(t, food)] < 1.7, "food {} at its end", q[(t, food)]);
                assert!(sub[t] > 0.0);
            }
        }
        // a grid of budgets: no need's quantity falls as the budget rises
        let (_, unit) = cases(&C, 1, seed);
        let sub: f64 = (0..C.S).map(|s| C.subsistence[s] * unit[(0, s)]).sum();
        let mut last: Option<Mat> = None;
        for k in 0..200 {
            let pc = vec![sub * (0.2 + 0.25 * k as f64)];
            let (q, _) = wants::choose(&pc, &unit, &C.subsistence, &C.shares, Rich::One(&rich), &E, Some(&ends));
            if let Some(l) = &last {
                for s in 0..C.S {
                    assert!(q[(0, s)] >= l[(0, s)] * (1.0 - 1e-12), "need {s} fell from {} to {}", l[(0, s)], q[(0, s)]);
                }
            }
            last = Some(q);
        }
    }
    // the bracket: lambda lies between the open needs' shares and all the shares over the money
    let b = [0.3, 0.5, 0.2];
    let c = [2.0, 0.0, 0.0];
    let mut e = [0.0; 3];
    wants::spend(&b, &c, 1.0, &mut e);
    let lam = b[1] / e[1];
    assert!(lam >= 0.7 * (1.0 - 1e-12) && lam <= 1.0 * (1.0 + 1e-12), "lambda {lam}");
    assert!((e.iter().sum::<f64>() - 1.0).abs() < 1e-14);
}

#[test]
fn the_content_refuses_a_set_whose_every_need_with_a_share_has_an_end() {
    let text = DEFAULT_CONTENT_TOML.replace("ends = { food = 1.7 }", "ends = { food = 1.7, warmth = 1.0, shelter = 1.0, clothing = 1.0, implements = 1.0, comfort = 1.0, table = 1.0, wares = 1.0 }");
    assert!(text != DEFAULT_CONTENT_TOML, "the content's ends were found");
    let e = tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).err().expect("refused");
    assert!(e.contains("has an end"), "{e}");
    let text = DEFAULT_CONTENT_TOML.replace("ends = { food = 1.7 }", "ends = { food = 0.5 }");
    let e = tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).err().expect("an end under its floor is refused");
    assert!(e.contains("above its floor"), "{e}");
}
