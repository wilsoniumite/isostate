//! A stock sold down is not a shortage (docs/rules/prices.md). Under
//! `prices.flow_stock` the flow term of a town's price rule counts what the
//! shelves gave in place of the works' make the merchants turned away as come
//! to market, so a market selling from a long stock while its works stand idle is
//! no longer read as short, and the glut lock (the anchor climbing to its
//! ceiling while the merchants refuse the works) does not form. The switch is
//! off under the game's rules; with it off tests/golden_game.rs holds that
//! nothing moved. These tests hold that it is off and unwritten, what it
//! counts, and the lock on a landfall case: played under the game's rules from
//! landfall on area 7 with six families, the switch set by name in each case.
#![allow(non_snake_case)]

use isostate_core::*;

#[test]
fn off_by_default_and_not_written_while_off() {
    assert!(!default_params().prices.flow_stock);
    let j = serde_json::to_string(&default_params()).unwrap();
    assert!(!j.contains("flow_stock"), "the parameters name the switch while it is off");
    let mut P = default_params();
    P.prices.flow_stock = true;
    let j = serde_json::to_string(&P).unwrap();
    assert!(j.contains("\"flow_stock\":true"));
    let back: Params = serde_json::from_str(&j).unwrap();
    assert!(back.prices.flow_stock);
}

#[test]
fn what_is_offered_counts_the_draw_in_place_of_what_the_brake_turned_away() {
    let mut p = prices::PriceParams::game();
    // off: what arrived, whatever the shelves gave
    assert_eq!(prices::offered(&p, 0.0, 10.0, 1.0), 0.0);
    p.flow_stock = true;
    // the works all turned away, nothing made: all that was sold was on offer
    assert_eq!(prices::offered(&p, 0.0, 10.0, 1.0), 10.0);
    // nobody turned away (or no works makes it): a draw on the shelves is still short
    assert_eq!(prices::offered(&p, 4.0, 10.0, 0.0), 4.0);
    // half the capacity turned away: half the draw
    assert_eq!(prices::offered(&p, 4.0, 10.0, 0.5), 7.0);
    // more arrived than was sold: as before
    assert_eq!(prices::offered(&p, 12.0, 10.0, 1.0), 12.0);
    // the share turned away, by capacity: town 0 good 1 half its 4 turned away, town 1 none
    let t = prices::turned_away(&p, 2, 2, &[0, 0, 1], &[1, 1, 1], &[1.0, 3.0, 5.0], &[1.0, 1.0 / 3.0, 1.0]);
    assert!((t[(0, 1)] - 0.5).abs() < 1e-12 && t[(1, 1)] == 0.0 && t[(0, 0)] == 0.0);
}

/// The landfall colony of area 7 in 1752, with its bricks put
/// into the lock by hand: thirty months of sales on the shelves, the anchor
/// and the price at the ceiling. Twelve months stepped from the same state,
/// the switch off and on. Off, nothing is made, the flow term reads the
/// market as short and the anchor stays at its ceiling; on, the anchor comes
/// down month by month and the price with it.
#[test]
fn the_lock_on_a_landfall_case_holds_off_and_breaks_on() {
    let mut P = default_params();
    landfall::landfall(&mut P);
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(1751);
    P.prices.flow_stock = false;
    assert!(P.prices.enabled && P.longrun.enabled);
    let r = sim::run_with(&P, default_content(), false, true).expect("the run finishes");
    let (mut st0, C) = (r.state, r.content);
    // bricks, which the lock held on three areas from landfall in the 1750s
    // (switch-trace), in the town of a brickworks
    let g = C.good_name.iter().position(|n| n == "bricks").expect("bricks");
    let t = (0..st0.F_count)
        .find(|&f| st0.f_alive[f] && st0.f_K[f] > 1e-9 && C.method_out[st0.f_method[f]] == g && st0.town_active[st0.f_town[f]])
        .map(|f| st0.f_town[f])
        .expect("a brickworks");
    assert!(tree::stock_target(&C, &P, g, 1.0).is_some() && st0.outflow[(t, g)] > 1e-6, "bricks are stocked and sold");
    let hi = longrun::ceiling(&st0, &P, &C, g);
    st0.inv[(t, g)] = 30.0 * st0.outflow[(t, g)];
    st0.price_anchor[(t, g)] = hi;
    st0.price[(t, g)] = hi;
    let mut Pon = P.clone();
    Pon.prices.flow_stock = true;
    let (mut off, mut on) = (st0.clone(), st0.clone());
    let mut last_on = hi;
    for month in 0..12 {
        econ::step_month(&mut off, &C, &P);
        econ::step_month(&mut on, &C, &Pon);
        let hi = longrun::ceiling(&off, &P, &C, g);
        assert!(off.price_anchor[(t, g)] >= 0.98 * hi, "month {month}: off, the anchor left its ceiling ({} of {hi}): no lock to break", off.price_anchor[(t, g)]);
        let a = on.price_anchor[(t, g)];
        assert!(a < last_on, "month {month}: on, the anchor did not fall ({last_on} to {a})");
        last_on = a;
    }
    let hi = longrun::ceiling(&on, &P, &C, g);
    assert!(last_on < 0.85 * hi, "on, the anchor is still {} of its ceiling after a year", last_on / hi);
    assert!(on.price[(t, g)] < off.price[(t, g)], "on, the price is no lower than off");
}
