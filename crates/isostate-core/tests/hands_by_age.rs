//! Hands counted by age from 1750 (docs/rules/who-works.md): each town's
//! hands are its people in work counted by age from the first month of the
//! warm-up, by the same rule in 1750 as in 2050, and the first count of both
//! starts is an old country's, the stationary people at a bare living.
//!
//! The runs are played on island 7 under the game's rules with six families.
//! They lean on no island's history beyond its first year.
#![allow(non_snake_case)]

use isostate_core::*;

fn params(start: &str, end_year: i64) -> Params {
    let mut P = default_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end_year);
    landfall::set_start(&mut P, start).unwrap();
    P
}

#[test]
fn the_hands_are_counted_from_the_first_month_of_the_warm_up() {
    let P = params("settled", 1751);
    // where the rows are made, before the warm-up: every town counted, its
    // share in work its count, and the first hands read from it
    let (st, _) = sim::init_state(&P, &default_content());
    let w = &st.who_works;
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        assert!(w.share[t] > 0.3 && w.share[t] < 0.6, "town {t}: {}", w.share[t]);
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
fn with_the_games_people_off_a_town_works_as_an_old_country() {
    // no ages are kept, and a town's hands are an old country's share of its people
    let mut P = params("settled", 1751);
    P.people.enabled = false;
    let (st, _) = sim::init_state(&P, &default_content());
    assert!(st.ages.is_empty() && st.who_works.share.is_empty());
    let old = who_works::old_country(&P);
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        assert_eq!(who_works::hands(&st, &P, t).to_bits(), (old * st.pop[t]).to_bits());
    }
}
