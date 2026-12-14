//! The far cost (docs/rules/far-cost.md), read: with `people.far_cost` on, as
//! it is in the game's rules since 4 December 2026, a hand on a land square
//! does `1/(1 + c)` of a hand's work there, the money check holds every month,
//! and `c` is reckoned at or above nothing and taken apart by good sums to it.
//! With it off its state stays empty.
//!
//! The runs are played under the game's rules with six families, with the
//! switch set by name, and seed 3. The tests lean on no island's history:
//! each sets one island against itself, or a reading against its own sum.
#![allow(non_snake_case)]

use isostate_core::*;

fn params(seed: u64, start: &str, on: bool) -> Params {
    let mut P = default_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(1752);
    landfall::set_start(&mut P, start).unwrap();
    P.people.far_cost = on;
    P
}

/// A year played a month at a time, the money checked every month.
fn play_year(sim: &mut sim::Sim) {
    assert!(sim.check_money);
    for month in 0..12 {
        sim::run_month(sim, month).unwrap_or_else(|e| panic!("{}-{month}: {e}", sim.year));
    }
    sim::end_year(sim);
}

#[test]
fn the_switch_is_on_in_the_games_rules_on_both_starts() {
    let P = default_params();
    assert!(P.people.far_cost);
    let mut L = default_params();
    landfall::set_start(&mut L, "landfall").unwrap();
    assert!(L.people.far_cost, "landfall leaves it on");
    let off = sweep::set_field(&P, "people.far_cost", &sweep::parse_value("false")).unwrap();
    assert!(!off.people.far_cost);
    assert!(serde_json::to_string(&off).unwrap().contains("\"far_cost\":false"));
}

/// The month's hiring, read: from one state, a month with `c` as reckoned and
/// the same month with `c` nothing everywhere. Prices, wages of the month
/// before and the land are the same in both, so each land unit's output over
/// its share of land differs only by the work its hands did: where a hand does
/// `1/(1 + c)` of a hand's work, `Y_c / Y_0 = ((H_c / (1 + c)) / H_0)^(1 - alpha)`,
/// `H` its hands and `alpha` its sector's share of land. Played before 1900,
/// where no machine holds any land work (which the far cost does not charge).
fn a_hand_does_less_work(start: &str) {
    let mut sim = sim::start(&params(3, start, true), default_content());
    play_year(&mut sim);
    let c = sim.st.far.c.clone();
    assert_eq!(c.len(), sim.st.N);
    let mut zero = sim.clone();
    zero.st.far.c = vec![0.0; sim.st.N];
    sim::run_month(&mut sim, 0).unwrap();
    sim::run_month(&mut zero, 0).unwrap();
    let (a, b) = (&sim.st, &zero.st);
    assert_eq!(a.ex_cell, b.ex_cell, "{start}: the same land units");
    let C = &sim.content;
    let (mut seen, mut far) = (0, 0);
    for u in 0..a.ex_cell.len() {
        let (h1, h0, y1, y0) = (a.ex_labor[u], b.ex_labor[u], a.ex_out[u], b.ex_out[u]);
        // (a working being sunk counts its sinkers among its hands, `mines::add_crews`)
        if !(h1 > 1e-6 && h0 > 1e-6 && y0 > 1e-9) || mines::crew(a, u) > 0.0 || mines::crew(b, u) > 0.0 {
            continue;
        }
        let f = 1.0 + c[a.ex_cell[u]];
        let alpha = C.sector_alpha[a.ex_sector[u]];
        let want = ((h1 / f) / h0).powf(1.0 - alpha);
        assert!((y1 / y0 - want).abs() <= 1e-9 * want, "{start}: unit {u} on square {} (c {}), sector {}: output {} for work {} (hands {h1} and {h0}, output {y1} and {y0})", a.ex_cell[u], f - 1.0, a.ex_sector[u], y1 / y0, want);
        seen += 1;
        far += (f > 1.01) as usize;
    }
    assert!(seen > 1000 && far > 100, "{start}: {seen} units seen, {far} of them where c is over a hundredth");
}

#[test]
fn a_hand_does_one_over_one_plus_c_of_a_hands_work_on_the_settled_island() {
    a_hand_does_less_work("settled");
}

#[test]
fn a_hand_does_one_over_one_plus_c_of_a_hands_work_at_landfall() {
    a_hand_does_less_work("landfall");
}

/// `c`, read: reckoned on the land the towns work, never below nothing, and
/// its parts sum to it; the money check holds every month of three years.
fn the_reading(start: &str) {
    let mut off = sim::start(&params(3, start, false), default_content());
    assert!(off.st.far.c.is_empty() && off.st.far.need_acc.data.is_empty());
    let mut on = sim::start(&params(3, start, true), default_content());
    assert_eq!(on.st.far.c.len(), on.st.N);
    while on.year <= on.end_year {
        play_year(&mut on);
        assert_eq!(on.st.far.year, on.year - 1);
    }
    play_year(&mut off);
    assert!(off.st.far.c.is_empty(), "{start}: the switch off left the far cost's state empty");

    let (st, C, P) = (&on.st, &on.content, &on.params);
    let land: Vec<usize> = (0..st.N).filter(|&c| st.world.land[c] && st.catch[c] >= 0 && st.dcatch[c].is_finite()).collect();
    assert!(land.len() > 1000, "{start}: {} squares", land.len());
    assert!(st.far.c.iter().all(|&c| c.is_finite() && c >= 0.0));
    let far: Vec<usize> = land.iter().copied().filter(|&c| st.dcatch[c] > 10.0).collect();
    assert!(!far.is_empty() && far.iter().all(|&c| st.far.c[c] > 0.0), "{start}: a square ten path units out costs nothing more");
    for t in 0..st.T_max {
        let s: f64 = st.far.shares.row(t).iter().sum();
        assert!((s - 1.0).abs() < 1e-9, "{start}: town {t}'s budget shares sum to {s}");
    }
    for &c in land.iter().step_by(7) {
        let y = far::yields(st, C, c);
        let (carts, remix) = far::parts(st, C, P, c, &y);
        assert!(remix >= -1e-12, "{start}: square {c}: re-mix {remix}");
        let sum: f64 = carts.iter().sum::<f64>() + remix;
        let want = st.far.c[c];
        assert!((sum - want).abs() <= 1e-9 * want.max(1.0), "{start}: square {c}: parts {sum} for c {want}");
        assert_eq!(far::at(st, C, P, c, &y).to_bits(), want.to_bits());
    }

    // the facts: the far cost at 20 path units, taken apart by good, sums to its
    // mean; the far hands' share is a share, and none of the switch off
    let y = st.far.year;
    let r = sim::finish(on.clone());
    let facts = far::facts(&r);
    let get = |n: &str| facts.iter().find(|f| f.0 == n).map(|f| f.2);
    let c20 = get(&format!("far_cost_20_{y}")).unwrap_or_else(|| panic!("{start}: no far_cost_20_{y}"));
    let parts: f64 = facts.iter().filter(|f| f.0 != format!("far_cost_20_{y}")).map(|f| f.2).sum();
    assert!(c20 > 0.0 && (parts - c20).abs() <= 1e-9 * c20.max(1.0), "{start}: parts {parts} for {c20}");
    let k = r.state.series.index["far_hands_share"];
    let xs = &r.state.series.data[k];
    assert!(xs.iter().all(|&x| (0.0..=1.0).contains(&x)), "{start}: far hands' share out of bounds");
    let off = sim::finish(off);
    assert!(far::facts(&off).is_empty() && !off.state.series.index.contains_key("far_hands_share"));
}

#[test]
fn the_reading_on_the_settled_island() {
    the_reading("settled");
}

#[test]
fn the_reading_at_landfall() {
    the_reading("landfall");
}

/// The journey's path (`far::journey_paths`): before the motor it is the
/// carting's path, at a walk, on every square; with the motor everywhere (each
/// town's lorries given the whole of its hauling, here by hand and not by the
/// rules) it is never longer than the walk nor shorter than `MOTOR` of it, and
/// a step from a made road to a made road beside it, off river and rail, takes
/// `MOTOR` of the walk's time to the bit, which shows the steps are read off
/// the cost graph's own edges.
fn the_journeys_path(start: &str) {
    // played with the port's freight costs on the water, as before 11 December 2026: with
    // `carting.sourced` on, a journey's step on the water takes the port's time, not the
    // freight's cost, so the journey is no longer the carting's path before the motor
    // (tests/modes.rs holds the journey under the switch)
    // island 3 settled, island 7 at landfall (3 for both until 14 December 2026: on the planet
    // with the lowland, planet 3's landfall harbour lies on a delta, and a year after landfall its
    // made roads give only 14 steps from a made road to a made road off the rivers, where planet
    // 7's give 89, and 2,242 of its 6,126 squares are reached sooner by the motor)
    let mut P = params(if start == "landfall" { 7 } else { 3 }, start, true);
    P.carting.sourced = false;
    let mut sim = sim::start(&P, default_content());
    play_year(&mut sim);
    let P = sim.params.clone();
    let st = &mut sim.st;
    let land: Vec<usize> = (0..st.N).filter(|&c| st.world.land[c] && st.catch[c] >= 0 && st.dcatch[c].is_finite()).collect();
    assert!(land.len() > 1000, "{start}: {} squares", land.len());
    for &c in &land {
        let (go, walk, d) = (st.far.go[c], st.far.walk[c], st.dcatch[c]);
        assert!((go - d).abs() <= 1e-9 * d.max(1.0) && (walk - d).abs() <= 1e-9 * d.max(1.0), "{start}: square {c}: journey {go}, walk {walk}, path {d} before the motor");
    }
    st.tasks.cart_held = vec![[1.0; tasks::K]; st.T_max];
    let (go, walk) = far::journey_paths(st, &P);
    let W = st.world.W as isize;
    let (mut shorter, mut exact) = (0, 0);
    for &c in &land {
        assert!(go[c] <= walk[c] + 1e-9 && go[c] >= far::MOTOR * walk[c] - 1e-9, "{start}: square {c}: journey {} against a walk of {}", go[c], walk[c]);
        assert!((walk[c] - st.dcatch[c]).abs() <= 1e-9 * walk[c].max(1.0), "{start}: square {c}: the walk moved with the motor");
        shorter += (go[c] < 0.99 * walk[c]) as usize;
        let t = st.catch[c] as usize;
        let p = st.pred[t][c];
        if p < 0 {
            continue;
        }
        let p = p as usize;
        let beside = ((c as isize) / W - (p as isize) / W).abs() <= 1 && ((c as isize) % W - (p as isize) % W).abs() <= 1;
        let made = st.road[p] >= 2 && st.road[c] >= 2 && st.rail[p] == 0 && st.rail[c] == 0;
        let river = st.world.navigable[p] && st.world.navigable[c];
        if beside && made && !river && st.catch[p] == t as i64 && walk[c] > walk[p] {
            let ratio = (go[c] - go[p]) / (walk[c] - walk[p]);
            assert!((ratio - far::MOTOR).abs() < 1e-9, "{start}: square {c} from {p} on made road: the motor's step {ratio} of the walk's");
            exact += 1;
        }
    }
    assert!(shorter > 50 && exact > 20, "{start}: {shorter} squares a journey shorter by the motor, {exact} steps on made road read");
}

#[test]
fn the_journeys_path_on_the_settled_island() {
    the_journeys_path("settled");
}

#[test]
fn the_journeys_path_at_landfall() {
    the_journeys_path("landfall");
}
