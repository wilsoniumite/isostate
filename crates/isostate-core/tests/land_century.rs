//! The land's twentieth century: oil made from coal, the tractor and the cutter
//! (docs/rules/tasks.md), nitrogen and breeding (docs/rules/machines.md,
//! "Nitrogen and breeding"). All of it is stage 6 of the game's overlay, and
//! with `tree.stage = 1` none of it is laid: tests/power.rs holds the island at
//! stage 1 to its fingerprint from before this stage, and the port's golden
//! test that nothing reaches the port.
#![allow(non_snake_case)]

use isostate_core::machines;
use isostate_core::mat::Mat;
use isostate_core::sim::{self, Sim};
use isostate_core::*;

fn game(stage: u32, seed: u64, end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end_year);
    P.tree.stage = stage;
    P
}

/// January 1750 at a stage of the tree, and its first active town.
fn at_start(stage: u32) -> (Sim, usize) {
    let P = game(stage, 3, 1751);
    let s = sim::start(&P, tree::content(&P, test_content()).unwrap());
    let town = (0..s.st.T_max).find(|&t| s.st.town_active[t]).expect("a town");
    (s, town)
}

fn sector(C: &Content, name: &str) -> usize {
    C.sector_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no sector {name}"))
}

/// The land machines' table: with `tree.stage = 1` its old rows only, however
/// much every town knows; with the content after 1900 nitrogen on the farms
/// and breeding on the farms and pastures, known as the nitrogen works and the
/// invention are known, with fixed boosts that do not grow with the machines'
/// quality.
/// The content's line named `name` (data/content.toml, `[[improvement]]`):
/// its idea, its lift on the farm, and the first good it buys with the
/// amount a unit of output.
fn line(C: &Content, P: &Params, name: &str) -> (usize, f64, usize, f64) {
    let l = C.improvements.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("no line {name}"));
    let farm = sector(C, "farm");
    let (g, x) = l.buys[0];
    (l.known_by, l.lift_on(farm, P, 1.0).expect("it lifts the farm"), g, x.of(P))
}

/// Nitrogen multiplies what the farm makes with its machines, and the farms
/// that keep it buy fertiliser, the nitrogen works' own good, for their whole
/// output.
#[test]
fn nitrogen_multiplies_the_crop_and_is_paid_for_in_fertiliser() {
    let (mut s, town) = at_start(6);
    let (C, P) = (s.content.clone(), s.params.clone());
    let farm = sector(&C, "farm");
    let (nitrogen, lift, gc, input) = line(&C, &P, "nitrogen");
    assert_eq!((C.tech_name[nitrogen].as_str(), C.good_name[gc].as_str()), ("nitrogen_works", "fertiliser"));
    // and only the nitrogen works makes it
    let makers: Vec<&str> = (0..C.M).filter(|&m| C.method_out[m] == gc).map(|m| C.method_name[m].as_str()).collect();
    assert_eq!(makers, [C.tech_name[nitrogen].as_str()]);
    s.st.machine_stock = Mat::default(); // no month counted yet: the improvements standing are those kept up
    // chemicals for nothing: every farm that knows keeps it
    let mut price = s.st.price.clone();
    price[(town, gc)] = 1e-9;
    let without = econ::sector_tfp(&s.st, &C, &P, farm, town, &price, &s.st.fill).0;
    s.st.know[(town, nitrogen)] = 0.5;
    let u = machines::uses(&s.st, &C, &P, farm, town, &price).into_iter().find(|u| u.kind == "nitrogen").expect("nitrogen is known");
    assert!((u.kept() - 0.5).abs() < 1e-12);
    let with = econ::sector_tfp(&s.st, &C, &P, farm, town, &price, &s.st.fill).0;
    assert!((with / without - (1.0 + lift * 0.5)).abs() < 1e-12, "{} over {}", with, without);
    // half the farms keep it, each buying for its own output (1.6 times an
    // unimproved farm's) while the town's average farm makes 1.3 times
    let more = machines::bought_more(&s.st, &C, &P, farm, town, &price);
    assert_eq!(more.len(), 1);
    assert_eq!(more[0].0, gc);
    let own = (1.0 + lift) / (1.0 + 0.5 * lift);
    assert!((more[0].1 - input * 0.5 * own).abs() < 1e-12);
    // dearer than it earns, nobody keeps it and nothing is bought
    price[(town, gc)] = 1e9;
    assert!(machines::bought_more(&s.st, &C, &P, farm, town, &price).is_empty() || machines::bought_more(&s.st, &C, &P, farm, town, &price)[0].1 == 0.0);
}
