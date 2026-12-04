//! The far cost (docs/rules/far-cost.md): a reading that nothing reads. With
//! `people.far_cost` on, every array of the simulation equals off's after the
//! warm-up and after every month of a short run, from both starts; `c` is
//! reckoned, held at nothing or above, and taken apart by good sums to it; and
//! with it off its state stays empty.
//!
//! The runs are played under the game's rules with six families, with the
//! switch set by name. They lean on no island's history: whatever the island
//! does, the run with the reading must do the same.
#![allow(non_snake_case)]

use std::fmt::Write as _;

use isostate_core::*;

fn params(seed: u64, start: &str, on: bool) -> Params {
    let mut P = default_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(1751);
    landfall::set_start(&mut P, start).unwrap();
    P.people.far_cost = on;
    P
}

/// 64-bit FNV-1a over what is written to it.
struct Fnv(u64);

impl std::fmt::Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.bytes() {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
        Ok(())
    }
}

/// Every array of the state but the far cost's own, hashed as `Debug` writes
/// it (every number to the digit that tells it from its neighbours). The
/// series are hashed by their names and numbers in the order they were added,
/// since their index is a map whose order `Debug` does not keep; and the
/// books' note of the seconds spent keeping them, a reading of the clock, is
/// left out.
fn hash(st: &mut state::State) -> u64 {
    let far = std::mem::take(&mut st.far);
    let series = std::mem::take(&mut st.series);
    let seconds = std::mem::take(&mut st.acct.seconds);
    let mut h = Fnv(0xcbf29ce484222325);
    write!(h, "{st:?}").unwrap();
    for (name, data) in series.names.iter().zip(&series.data) {
        write!(h, "{name}{data:?}").unwrap();
    }
    st.series = series;
    st.far = far;
    st.acct.seconds = seconds;
    h.0
}

fn same_island(seed: u64, start: &str) {
    let content = default_content();
    let mut off = sim::start(&params(seed, start, false), content.clone());
    let mut on = sim::start(&params(seed, start, true), content);
    assert_eq!(hash(&mut off.st), hash(&mut on.st), "{start}: the state differs after the warm-up");
    // the warm-up's turns reckoned it, and the switch off left it empty
    assert!(off.st.far.c.is_empty() && off.st.far.need_acc.data.is_empty());
    assert_eq!(on.st.far.c.len(), on.st.N);
    let mut months = 0;
    while on.year <= on.end_year {
        for month in 0..12 {
            sim::run_month(&mut off, month).unwrap();
            sim::run_month(&mut on, month).unwrap();
            months += 1;
            assert_eq!(hash(&mut off.st), hash(&mut on.st), "{start}: the state differs in {}-{month}", on.year);
        }
        sim::end_year(&mut off);
        sim::end_year(&mut on);
        assert_eq!(hash(&mut off.st), hash(&mut on.st), "{start}: the state differs at the turn of {}", on.year - 1);
        assert_eq!(on.events.len(), off.events.len());
        assert_eq!(on.st.far.year, on.year - 1);
    }
    assert_eq!(months, 24);

    // c is reckoned on the land the towns work, never below nothing, and the
    // parts sum to it where it is above nothing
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
        let sum: f64 = carts.iter().sum::<f64>() + remix;
        let want = st.far.c[c];
        assert!(want == 0.0 && sum <= 1e-12 || (sum - want).abs() <= 1e-9 * want.max(1.0), "{start}: square {c}: parts {sum} for c {want}");
        assert_eq!(far::at(st, C, P, c, &y).to_bits(), want.to_bits());
    }
}

#[test]
fn the_switch_is_off_and_unnamed_in_the_games_rules() {
    let P = default_params();
    assert!(!P.people.far_cost);
    let mut L = default_params();
    landfall::set_start(&mut L, "landfall").unwrap();
    assert!(!L.people.far_cost, "landfall leaves it off");
    for p in [&P, &L] {
        let j = serde_json::to_string(p).unwrap();
        assert!(!j.contains("far_cost"), "the parameters name the switch while it is off");
    }
    let on = sweep::set_field(&P, "people.far_cost", &sweep::parse_value("true")).unwrap();
    assert!(on.people.far_cost);
    assert!(serde_json::to_string(&on).unwrap().contains("\"far_cost\":true"));
}

#[test]
fn the_far_cost_moves_nothing_on_the_settled_island() {
    same_island(3, "settled");
}

#[test]
fn the_far_cost_moves_nothing_at_landfall() {
    same_island(3, "landfall");
}
