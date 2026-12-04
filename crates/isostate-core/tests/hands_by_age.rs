//! Hands counted by age from 1750 (docs/rules/who-works.md, "From 1750, with
//! the people played"): with `people.played` on, each town's hands are its
//! people in work counted by age from the first month of the warm-up, by the
//! same rule in 1750 as in 2050, and the half of the people (`participation`)
//! is read nowhere; with the seam kept (`who_works.keep_seam`) the half stands
//! to 1900, as without the rows.
//!
//! The runs are played on island 7 under the game's rules with six families,
//! with `people.played`, `who_works.keep_seam` and `people.medicine` (off,
//! the calendar's) set by name. They lean on
//! no island's history: whatever the island does, a number that is never read
//! cannot change it.
#![allow(non_snake_case)]

use isostate_core::*;

fn params(start: &str, end_year: i64) -> Params {
    let mut P = default_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end_year);
    landfall::set_start(&mut P, start).unwrap();
    P.people.played = true;
    P.who_works.keep_seam = false;
    // played with the calendar's medicine (docs/rules/medicine.md), as these
    // runs were before medicine came as ideas
    P.people.medicine = false;
    P
}

/// Two runs the same to the bit: every series in every month, and every
/// town's people at the end.
fn same(a: &sim::Sim, b: &sim::Sim, what: &str) {
    let (sa, sb) = (&a.st.series, &b.st.series);
    assert_eq!(sa.names, sb.names, "{what}: the same series");
    for (k, name) in sa.names.iter().enumerate() {
        for (m, (x, y)) in sa.data[k].iter().zip(&sb.data[k]).enumerate() {
            assert!(x.to_bits() == y.to_bits(), "{what}: {name} in month {m}: {x} against {y}");
        }
    }
    for t in 0..a.st.T_max {
        assert_eq!(a.st.pop[t].to_bits(), b.st.pop[t].to_bits(), "{what}: town {t}'s people");
    }
}

fn read_nowhere(start: &str, end_year: i64) {
    let P = params(start, end_year);
    let mut nan = P.clone();
    nan.participation = f64::NAN;
    let mut a = sim::start(&P, default_content());
    let mut b = sim::start(&nan, default_content());
    same(&a, &b, &format!("{start}, after the warm-up"));
    while a.year <= a.end_year {
        sim::run_year(&mut a).unwrap_or_else(|e| panic!("{start}, {}: {e}", a.year));
        sim::run_year(&mut b).unwrap_or_else(|e| panic!("{start} with no half, {}: {e}", b.year));
    }
    same(&a, &b, &format!("{start}, at the end of {end_year}"));
    // the run passed the schools acts and the university, whose students were
    // taken out of the hands by the half before (the university reads the half
    // when the hands are not counted). The pension is not asked for: on the
    // bare living of a people that stood still (England about 1681, piece
    // "the hazards read again") island 7 is poorer and has none by these years,
    // and the pension reads no half
    let w = a.st.who_works.years.iter().find(|v| v.year == end_year).expect("a count for the last year");
    assert!(w.at_school > 0.0 && w.students > 0.0, "{start}: {w:?}");
}

#[test]
fn with_the_people_played_the_half_is_read_nowhere_on_the_settled_island() {
    read_nowhere("settled", 1930);
}

#[test]
fn with_the_people_played_the_half_is_read_nowhere_from_landfall() {
    // to 1950, as when the colony's pension came in the 1940s (S1b): the
    // university has students by then
    read_nowhere("landfall", 1950);
}

#[test]
fn the_hands_are_counted_from_the_first_month_of_the_warm_up() {
    let P = params("settled", 1751);
    // where the rows are made, before the warm-up: every town counted, its
    // share in work its count, and the first hands read from it
    let (st, _) = sim::init_state(&P, &default_content());
    let w = &st.who_works;
    assert_eq!(w.blend, 1.0);
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        assert!(w.share[t] > 0.3 && w.share[t] < 0.6, "town {t}: {}", w.share[t]);
        assert_eq!(w.share[t].to_bits(), w.count[t].to_bits());
        let hands = w.share[t] * st.pop[t];
        assert!((st.ag_labor[t] - 0.7 * hands).abs() <= 1e-9 * hands, "town {t}");
    }
    // as the first year opens the count is taken again, and the series hold it from January 1750
    let mut sim = sim::start(&P, default_content());
    let ys = &sim.st.who_works.years;
    assert_eq!((ys.len(), ys[0].year), (1, 1750));
    sim::run_year(&mut sim).unwrap();
    let s = &sim.st.series;
    let share = &s.data[s.index["work_share"]];
    assert!(share[0] > 0.3 && share[0] < 0.6, "{}", share[0]);
    assert_eq!(sim.st.who_works.years.last().unwrap().year, 1751);
    // the same rule as after 1900: ten to fourteen work, the old with no pension work at `old`
    let v = &sim.st.who_works.years[0];
    assert!(v.at_work[0] > 0.0 && v.pensioned == 0.0 && v.students == 0.0, "{v:?}");
    assert!((v.at_work[3] / v.of_age[3] - P.who_works.old).abs() < 1e-12);
    assert!(edits::fixed_at_start("who_works.keep_seam"));
}

#[test]
fn the_old_country_is_the_first_people_of_both_starts_counted() {
    // the settlers' pull reads an old country's hands a head (docs/rules/immigration.md,
    // "Like for like"): the stationary people at a bare living, counted by the same rule,
    // which is what every town of both starts is where its rows are made
    let old = who_works::old_country(&params("settled", 1750));
    println!("the old country's hands a head: {old:.4}");
    assert!(old > 0.45 && old < 0.55, "{old}");
    for start in ["settled", "landfall"] {
        let (st, _) = sim::init_state(&params(start, 1750), &default_content());
        for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
            assert!((st.who_works.share[t] - old).abs() < 1e-12, "{start}, town {t}: {} against {old}", st.who_works.share[t]);
        }
    }
}

#[test]
fn with_the_seam_kept_the_hands_are_half_the_people_to_1900() {
    let mut P = params("settled", 1752);
    P.who_works.keep_seam = true;
    let mut sim = sim::start(&P, default_content());
    assert!(sim.st.who_works.share.is_empty());
    while sim.year <= sim.end_year {
        sim::run_year(&mut sim).unwrap();
        assert!(sim.st.who_works.share.is_empty(), "{}", sim.year);
    }
    let s = &sim.st.series;
    assert!(s.data[s.index["work_share"]].iter().all(|&v| v == 0.0));
}
