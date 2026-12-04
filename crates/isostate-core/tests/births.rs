//! Births by cohort (docs/rules/births.md), with the people kept by age
//! (`people.enabled`, the game's): a year's births in every town are the formula's, read
//! from its women of 15 to 44 and their schooling, to rounding; and with
//! `people.school_cut` off, children a woman never fall below `R0`, the
//! number that replaces a people at a bare living.
//!
//! The runs are played on island 7 under the game's rules with six families,
//! with the people kept by age as the game has them and `people.school_cut`
//! set by name. The first test
//! leans on no island's history: whatever the island has become, its births
//! must be the formula's. The second leans on one: that the island's income
//! stays above a bare living (1.3 baskets a head) from 1750 to 1950, where it
//! is 1.5 in 1750 and rises; below a bare living fewer marry, and births may
//! then fall under `R0` by the rule's own design.
#![allow(non_snake_case)]

use isostate_core::ages::{self, births, Cohorts};
use isostate_core::*;

fn params(start: &str, cut: bool, end_year: i64) -> Params {
    let mut P = default_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end_year);
    landfall::set_start(&mut P, start).unwrap();
    P.people.school_cut = cut;
    P
}

/// `R0` from the re-read hazards at a bare living, reckoned here as a life
/// table: one birth's survivors to each age, each single year of age dying at
/// its five-year group's hazard; the women of 15 to 44 (half of them) must
/// have one birth among them over their thirty years.
fn r0(P: &Params) -> f64 {
    let ap = P.ages.clone();
    let h = ages::hazards(&ap, P.people.y_still, P.people.y_still, 0.0, ages::NOTHING);
    let mut l = 1.0;
    let mut mothers = 0.0;
    for a in 0..45 {
        if a >= 15 {
            mothers += l;
        }
        l *= 1.0 - h[a / 5];
    }
    2.0 * 30.0 / mothers
}

/// The formula, written out: `sum over ages 15 to 44 of half the age's
/// people x tfr_a / 30`, `tfr_a = max(0, (1 - k_a) R0 (1 + rise inc) lift +
/// k_a tfr_low)`, `k_a = ramp(school_a, 3, 9)`, `inc = 1 - (y_still / y)^ease`.
fn formula(c: &Cohorts, P: &Params, R0: f64, y: f64, lifted: f64) -> f64 {
    let inc = 1.0 - (P.people.y_still / y).powf(P.people.ease);
    let lift = 1.0 + P.frontier.births * lifted;
    let mut b = 0.0;
    for (age, years, n, carried) in c.each() {
        assert_eq!(years, 1, "single years");
        if !(15..45).contains(&age) {
            continue;
        }
        let k = if P.people.school_cut { ((carried.school - births::RAMP.0) / (births::RAMP.1 - births::RAMP.0)).clamp(0.0, 1.0) } else { 0.0 };
        let tfr = ((1.0 - k) * R0 * (1.0 + births::RISE * inc) * lift + k * births::TFR_LOW).max(0.0);
        b += 0.5 * n * tfr / 30.0;
    }
    b
}

/// Plays `start` to the start of `upto`, then plays that year's step on a copy
/// at the island's last incomes times `scale`, and holds every town's births
/// (those aged nought after it) to the formula over its rows as the year began.
/// Gives how many towns had women part way down the ramp and how many had free
/// land, so that a caller can say the test saw what it means to.
fn births_are_the_formula(start: &str, upto: i64, scale: f64) -> (usize, usize) {
    let P = params(start, true, upto);
    let mut sim = sim::start(&P, default_content());
    while sim.year < upto {
        sim::run_year(&mut sim).unwrap_or_else(|e| panic!("{start}, {}: {e}", sim.year));
    }
    let mut st = sim.st.clone();
    let year = sim.year;
    let y: Vec<f64> = st.y_ratio.iter().map(|v| v * scale).collect();
    let was: Vec<Option<Cohorts>> = (0..st.T_max).map(|t| st.ages.cohorts(t).cloned()).collect();
    let lifted: Vec<f64> = (0..st.T_max).map(|t| if P.frontier.enabled { st.frontier.lifted.get(t).copied().unwrap_or(0.0) } else { 0.0 }).collect();
    ages::year(&mut st, &sim.content, &P, &y, year);
    let R0 = r0(&P);
    let (mut towns, mut ramped, mut free) = (0, 0, 0);
    for t in 0..st.T_max {
        let Some(c) = &was[t] else { continue };
        if !st.town_active[t] || c.people() <= 0.0 {
            continue;
        }
        let want = formula(c, &P, R0, y[t], lifted[t]);
        let (got, _) = st.ages.cohorts(t).unwrap().group_at(0);
        assert!((got - want).abs() <= 1e-12 * want.max(1.0), "{start} {year}, town {t}: {got} born, the formula {want}");
        towns += 1;
        if c.each().any(|(a, _, n, x)| (15..45).contains(&a) && n > 0.0 && x.school > births::RAMP.0 && x.school < births::RAMP.1) {
            ramped += 1;
        }
        if lifted[t] > 0.0 {
            free += 1;
        }
    }
    assert!(towns >= 2, "{start}: {towns} towns");
    (ramped, free)
}

#[test]
fn births_are_the_formula_in_every_town_of_a_year_on_the_settled_island() {
    // by 1880 the young women have passed three years of school, part way down the ramp
    let (ramped, _) = births_are_the_formula("settled", 1880, 1.0);
    assert!(ramped > 0, "no town has women part way down the ramp");
    // and at a quarter of the incomes, where fewer marry
    births_are_the_formula("settled", 1880, 0.25);
}

#[test]
fn births_are_the_formula_in_every_town_of_a_year_from_landfall() {
    // the colony's towns have free land, which lifts their births
    let (_, free) = births_are_the_formula("landfall", 1790, 1.0);
    assert!(free > 0, "no town has free land");
}

#[test]
fn without_the_cut_children_a_woman_never_fall_below_r0() {
    let mut sim = sim::start(&params("settled", false, 1950), default_content());
    while sim.year <= sim.end_year {
        sim::run_year(&mut sim).unwrap_or_else(|e| panic!("{}: {e}", sim.year));
    }
    let P = sim.params.clone();
    let R0 = r0(&P);
    let mut schooled = 0.0;
    for v in &sim.st.ages.years {
        assert!(v.children >= R0 - 1e-12, "{}: {} children a woman, under R0 {R0}", v.year, v.children);
        schooled = v.school;
    }
    // the schooling that would have cut them: the working ages hold more than the ramp's middle
    assert!(schooled > 6.0, "the working ages have {schooled} years of school in 1950");
    // with the cut, the same island's next births are fewer
    let mut on = sim.st.clone();
    let mut off = sim.st.clone();
    let y = sim.st.y_ratio.clone();
    ages::year(&mut off, &sim.content, &P, &y, 1951);
    ages::year(&mut on, &sim.content, &Params { people: isostate_core::peopling::PeopleParams { school_cut: true, ..P.people.clone() }, ..P.clone() }, &y, 1951);
    let born = |st: &state::State| (0..st.T_max).filter_map(|t| st.ages.cohorts(t)).map(|c| c.group_at(0).0).sum::<f64>();
    assert!(born(&on) < 0.8 * born(&off), "with the cut {} born, without {}", born(&on), born(&off));
    // and no remainder is reckoned while the people are played
    let facts = ages::facts(&sim::finish(sim));
    assert!(facts.iter().all(|(name, ..)| !name.starts_with("ages_short")), "{facts:?}");
    assert!(facts.iter().any(|(name, _, v)| name == "ages_children_1900" && *v >= R0));
}

/// The study of what births compare a wage to (docs/designs/births-compare.md):
/// the still people's reading is a parameters file, and `R0` computes from it
/// to 4.15, and to 3.82 without it; it reads today's `RISE` as 0.40, and the
/// rule as today's.
#[test]
fn the_still_peoples_file_gives_r0_4_15_and_the_game_3_82() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/designs/still.toml");
    let still = default_params().load_over(&path).unwrap();
    let game = default_params();
    assert!((r0(&still) - 4.15).abs() < 0.005, "{}", r0(&still));
    assert!((r0(&game) - 3.82).abs() < 0.005, "{}", r0(&game));
    assert_eq!((still.births.rise, game.births.rise), (0.40, births::RISE));
    assert_eq!((still.births.compare, game.births.compare), (births::Compare::Today, births::Compare::Today));
    let relative = still.with_json_overrides(r#"{"births": {"compare": "relative"}}"#).unwrap();
    assert_eq!((relative.births.compare, relative.births.rise), (births::Compare::Relative, 0.40));
}
