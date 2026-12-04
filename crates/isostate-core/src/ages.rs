//! The people, kept by town and by single years of age. `docs/rules/ages.md`
//! is the longer account, and docs/rules/people.md says how the rows are the
//! island's people.
//!
//! Each town's people are a row of single years, 0 to 79 and 80 and over, and
//! a town's people are the sum of its row (`write_pop`). Once a year, town by
//! town (`year`):
//!
//! - **Those who took ship** leave, drawn `movers` times as heavily from ages
//!   15 to 34, and **settlers** from abroad come at their own ages.
//! - **Births** are read from the women of 15 to 44 and the schooling each of
//!   their cohorts carries (`births`, docs/rules/births.md).
//! - **Deaths**: each year of age dies at a yearly hazard that falls with food
//!   (the town's baskets a head) and with the medicine the town knows, three
//!   ideas of the tree (`medicine`, docs/rules/medicine.md), plus crowding's
//!   toll, less what drains save; a dearth's deaths fall twice as heavily under
//!   five and over 64.
//! - **Everyone left is a year older**, and those turning fifteen take the
//!   years of school their families give at the town's income, or that the
//!   treasury paid for, and never fewer than their parents had.
//! - **People who move take their ages and schooling**: migrants between
//!   towns, students, a district that changes market (whole, as it is) and a
//!   new town's first people (drawn as movers are).
//!
//! At the start each town's row is the stationary people at a bare living
//! (`bare_shape`), made before the warm-up (`make`).
//!
//! A town's row is one value, a `Cohorts` (`ages/cohorts.rs`): its years,
//! what each carries (today its years of school), and every way people come,
//! go, age and die as a method on it. Readers see a town's ages in fifths
//! through `AgesState::row`, or by `Cohorts::each`. Its series are counted
//! among the books' own (`accounts::own_series`).

use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::facts::Kind;
use crate::mat::Mat;
use crate::observer::Series;
use crate::params::Params;
use crate::sim::RunResult;
use crate::state::State;

pub mod births;
mod cohorts;
pub use cohorts::{Carried, Cohorts, SCHOOLED_AT};

/// Five-year groups: 0 to 4, ..., 75 to 79, and 80 and over.
pub const GROUPS: usize = 17;

/// The years of age in a group of the watched rows: five, as `GROUPS`.
pub const WIDTH: usize = 5;

/// Under fifteen; fifteen to 64; 65 and over (as places in a row).
pub const YOUNG: Range<usize> = 0..3;
pub const WORKING: Range<usize> = 3..13;
pub const OLD: Range<usize> = 13..17;

/// The groups movers are drawn from more heavily: 15 to 34.
pub const MOVERS: Range<usize> = 3..7;

/// The ages movers are drawn from more heavily, in years.
fn moving(age: usize) -> bool {
    (15..35).contains(&age)
}

/// The ages a dearth falls on more heavily, in years: under five, and 65 and over.
fn frail(age: usize) -> bool {
    age < 5 || age >= 65
}

/// Each group's hazard over its broad group's (children, working ages, the
/// old): the first five years and the last are the dangerous ones, and the
/// years of middle age more so than youth.
pub const PROFILE: [f64; GROUPS] = [2.4, 0.3, 0.3, 0.6, 0.6, 0.6, 0.6, 0.6, 0.6, 1.6, 1.6, 1.6, 1.6, 0.6, 0.9, 1.5, 2.6];

/// The broad group of a five-year group: 0 children, 1 working ages, 2 the old.
pub fn broad(a: usize) -> usize {
    if a < WORKING.start {
        0
    } else if a < OLD.start {
        1
    } else {
        2
    }
}

/// Medicine as a town knows it: each idea's strengths (how far it lowers the
/// hazard of children, the working ages and the old where a town knows it
/// whole and its food is full) with how much of it the town knows, 0 to 1.
pub type Known = Vec<([f64; 3], f64)>;

/// Nothing known of medicine, for `R0`, the rows made at the start, and every
/// town while `people.medicine` is off.
pub const NOTHING: &[([f64; 3], f64)] = &[];

/// Whether medicine is three ideas of the tree, sought and read (docs/rules/medicine.md):
/// the people kept by age and `people.medicine` on. Off, nothing is known.
pub fn by_ideas(P: &Params) -> bool {
    played(P) && P.people.medicine
}

/// Whether idea `t` is one of medicine's (it has a `medicine` line in the content).
pub fn is_cure(C: &Content, t: usize) -> bool {
    C.tech_medicine.get(t).is_some_and(|m| m.iter().any(|&v| v != 0.0))
}

/// The medicine town `t` knows: each of the content's ideas of medicine with
/// how much the town knows of it (`State::know`); nothing of the year. With
/// `people.medicine` off, nothing.
pub fn medicine(st: &State, C: &Content, P: &Params, t: usize) -> Known {
    if !by_ideas(P) {
        return NOTHING.to_vec();
    }
    (0..C.NT).filter(|&k| is_cure(C, k)).map(|k| (C.tech_medicine[k], st.know[(t, k)])).collect()
}

/// The years over which a town's income is averaged for its children's school.
pub const SCHOOL_YEARS_BACK: f64 = 10.0;

/// The age the university takes its students at: one year's cohort.
pub const INTAKE_AGE: usize = 18;

/// Whether the people are kept by town and age: with the game's people on
/// (`people.enabled`), each town's people the sum of its row by single
/// years. Off, the port's people: one number a town, no ages.
pub fn played(P: &Params) -> bool {
    P.people.enabled
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AgesParams {
    /// Yearly hazard of the children, the working ages and the old at a bare
    /// living with nothing known of medicine (times `PROFILE` by group), read
    /// from a life table (docs/rules/played.md, "The bare living").
    pub hazard: [f64; 3],
    /// How far full food lowers each broad group's hazard: by `exp(-food * this)`,
    /// the log of the ratio of the table at a bare living to the table at life
    /// 49 (Farr's healthy districts, 1849 to 1853).
    pub food: [f64; 3],
    /// Food is `ln(y / y_still) / ln(food_full)`, from nothing at the people's
    /// resting income to full at this many times it.
    pub food_full: f64,
    /// Each broad group's part of crowding's deaths, against the played rule's
    /// toll a head.
    pub toll: [f64; 3],
    /// How many times as heavily movers (emigrants, migrants, a new town's first
    /// people) are drawn from 15 to 34 as from the other ages.
    pub movers: f64,
    /// How many times as heavily a dearth's deaths fall under five and over 64.
    pub dearth: f64,
}

impl Default for AgesParams {
    /// The game's: the hazards at a bare living read from the West table at
    /// life 35 (England in the 1740s, people-1's reading; docs/rules/played.md,
    /// "The bare living").
    fn default() -> AgesParams {
        AgesParams { hazard: [0.0308, 0.0201, 0.1023], food: [0.65, 0.47, 0.26], food_full: 6.0, toll: [1.6, 0.7, 1.0], movers: 3.0, dearth: 2.0 }
    }
}

impl AgesParams {
    /// The game's.
    pub fn game() -> AgesParams {
        AgesParams::default()
    }
}

/// The year's sums, from the year's step to its close.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct YearSums {
    /// People in each group as the year's step began.
    pub people: [f64; GROUPS],
    /// Deaths in each group (by hazard and dearth).
    pub deaths: [f64; GROUPS],
    pub births: f64,
    /// Those who took ship.
    pub left: f64,
    /// Settlers from abroad.
    pub came: f64,
    /// The women of 15 to 44 the births were read from.
    pub women: f64,
    /// The study's watchers (docs/designs/births-compare.md), read by nothing:
    /// under `relative` the women of 15 to 44 who carry a living raised in and
    /// what they hold of `y / raised`; under `needs` the people the child's
    /// cost is weighed by and what they hold of its bread and home parts.
    pub raised_women: f64,
    pub raised_held: f64,
    pub cost_people: f64,
    pub cost_bread: f64,
    pub cost_home: f64,
    /// The island's people after the year's step.
    pub after: f64,
}

/// One year of the reckoning, for the island.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AgesYear {
    pub year: i64,
    pub people: f64,
    /// Each group's people at the year's end.
    pub groups: Vec<f64>,
    pub births_k: f64,
    pub deaths_k: f64,
    /// Children a woman at the year's rates: births over the women of 15 to
    /// 44, times thirty.
    pub children: f64,
    /// Life at birth at the year's hazards (deaths over people, group by group).
    pub life: f64,
    pub under15: f64,
    pub working: f64,
    pub over64: f64,
    /// Mean years of school of the people aged 15 to 64.
    pub school: f64,
}

/// What the people kept by age keep between years (`st.ages`). Empty while
/// the game's people are off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgesState {
    /// Each town's people by single years of age and what they carry; read
    /// through `row` (in fifths) or `cohorts`.
    rows: Vec<Cohorts>,
    /// Each town's baskets a head, averaged over about `SCHOOL_YEARS_BACK` years.
    pub ybar: Vec<f64>,
    /// This year's emigrants from each town (`peopling::growth`).
    pub left: Vec<f64>,
    /// This year's settlers to each town from abroad (`immigration::year`), and
    /// the years of school they bring.
    pub came: Vec<f64>,
    pub came_school: f64,
    /// The living abroad the year's settlers grew up in, which those past
    /// fifteen bring as their `raised` (the study's `relative`).
    pub came_raised: f64,
    /// The study's `needs` (docs/designs/births-compare.md): each town's sums
    /// over the year's months of the subsistence bundle's cost a head and of
    /// house rent a head, and the months summed; empty under the other rules.
    pub sub_acc: Vec<f64>,
    pub rent_acc: Vec<f64>,
    pub acc_months: f64,
    /// `needs`: a child's cost at a bare living, in wages, computed once at the start.
    pub c_still: f64,
    /// The study's watchers by town, the last year's: the women's mean
    /// `y / raised` (`relative`), and a child's cost and its bread and home
    /// parts (`needs`). Read by nothing.
    pub town_y_raised: Vec<f64>,
    pub town_cost: Vec<(f64, f64, f64)>,
    /// The year in hand.
    pub now: Option<YearSums>,
    pub years: Vec<AgesYear>,
}

impl AgesState {
    /// Town `t`'s people in fifths (0 to 4, ..., 75 to 79, and 80 and over)
    /// as the last year's end left them, whatever the width they are kept at:
    /// the one way a reader sees the ages. None while they are not kept.
    pub fn row(&self, t: usize) -> Option<[f64; GROUPS]> {
        self.rows.get(t).map(Cohorts::row)
    }

    /// How many towns the ages are kept for: every town's while the people are
    /// kept by age, none with the game's people off.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Town `t`'s group that holds year of age `age` (below 80), as its
    /// people and its years: one year's people are the one over the other
    /// (the year's own when the rows are single years, the fifth over five
    /// when they are fifths). None while they are not kept.
    pub fn group_at(&self, t: usize, age: usize) -> Option<(f64, f64)> {
        self.rows.get(t).map(|c| c.group_at(age))
    }

    /// Town `t`'s people, the sum of its rows (nought while they are not kept).
    pub fn people(&self, t: usize) -> f64 {
        self.rows.get(t).map_or(0.0, Cohorts::people)
    }

    /// Town `t`'s rows, for a rule that reads them by age (`Cohorts::each`).
    pub fn cohorts(&self, t: usize) -> Option<&Cohorts> {
        self.rows.get(t)
    }
}

/// The stationary shape of hazards `h` at single years, one in all: a people
/// in which each year's births equal its deaths and every age holds what it
/// held, each year of age dying at its fifth's hazard and the open group at
/// its own. (The rows age by `Cohorts::aged`: the deaths go first, then
/// everyone left moves up a year.)
pub fn stationary(h: &[f64; GROUPS]) -> Vec<f64> {
    let n_years = 5 * (GROUPS - 1) + 1;
    let mut n = vec![0.0; n_years];
    n[0] = 1.0;
    for a in 1..n_years - 1 {
        n[a] = n[a - 1] * (1.0 - h[(a - 1) / 5]);
    }
    let last = n_years - 1;
    n[last] = n[last - 1] * (1.0 - h[(last - 1) / 5]) / h[GROUPS - 1].max(1e-6);
    let s: f64 = n.iter().sum();
    n.iter().map(|v| v / s).collect()
}

/// The stationary people at a bare living, by single years, one in all: the
/// shape the first people of both starts are made at (`make`), and the old
/// country whose hands a head the settlers' pull reads
/// (`who_works::old_country`).
pub fn bare_shape(P: &Params) -> Vec<f64> {
    let y_still = P.people.y_still;
    stationary(&hazards(&P.ages, y_still, y_still, 0.0, NOTHING))
}

/// Every town's rows played, made where the island's people are first set
/// (`sim::init_before_firms`, before the warm-up), and the people written
/// from them. On both starts each town's row is the stationary shape at a
/// bare living (births equal deaths by construction, so no rate is solved).
/// From fifteen they carry the two years of school a bare living buys on the
/// settled island, and at landfall, whose 5,000 came from abroad, what a
/// living abroad buys (docs/rules/landfall.md, "Their ages"). Nothing unless
/// the people are kept by age (`people.enabled`).
pub fn make(st: &mut State, P: &Params, year: i64) {
    if !played(P) {
        return;
    }
    let T = st.T_max;
    let y_still = P.people.y_still;
    let shape = bare_shape(P);
    let bought = if P.start.landfall { crate::immigration::abroad(P, year) } else { y_still };
    // the living they grew up in is the one their schooling was bought with (the study's `relative`)
    let schooled = Carried { school: births::school_line(bought), raised: bought };
    let carried: Vec<Carried> = (0..shape.len()).map(|a| if a >= SCHOOLED_AT { schooled } else { Carried::default() }).collect();
    let mut rows = vec![Cohorts::empty(1); T];
    for t in 0..T {
        let n = if st.town_active[t] { st.pop[t].max(0.0) } else { 0.0 };
        if n <= 0.0 {
            continue;
        }
        rows[t] = Cohorts::from_groups(1, shape.iter().map(|v| v * n).collect(), carried.clone());
    }
    st.ages.rows = rows;
    // the income a town's schooling is bought with, from the start (who works
    // counts the hands on it from the warm-up's first month): a bare living,
    // the living the rows were made at, until `start` reads the warm-up's
    st.ages.ybar = vec![y_still; T];
    write_pop(st, P);
}

/// `st.pop` written from the rows: while the people are played, the one
/// writer of a town's people, called at the start and after every flow
/// (the year's, the migrants', the districts', the students', an edit by
/// hand). Nothing while they are not played.
pub fn write_pop(st: &mut State, P: &Params) {
    if !played(P) || st.ages.rows.len() != st.T_max {
        return;
    }
    for t in 0..st.T_max {
        st.pop[t] = st.ages.rows[t].people();
    }
}

/// Town `t`'s people multiplied by hand: every age by `factor`, and the
/// people written from the rows (`edits`, while the people are played).
pub fn by_hand(st: &mut State, P: &Params, t: usize, factor: f64) {
    if !played(P) || t >= st.ages.rows.len() {
        return;
    }
    st.ages.rows[t] = st.ages.rows[t].times(factor);
    write_pop(st, P);
}

/// Each group's yearly hazard in a town with `y` baskets a head, crowding
/// deaths a head `crowd`, knowing medicine `med` (`medicine`, or
/// `NOTHING`). A town reaches its medicine as far as its food
/// is full. Nothing here reads the year: the same knowledge and food give the
/// same hazards.
pub fn hazards(ap: &AgesParams, y_still: f64, y: f64, crowd: f64, med: &[([f64; 3], f64)]) -> [f64; GROUPS] {
    let food = ((y.max(1e-3) / y_still).ln() / ap.food_full.max(1.0001).ln()).clamp(0.0, 1.0);
    let mut hz = [0.0; 3];
    for g in 0..3 {
        let med: f64 = med.iter().map(|&(k, known)| k[g] * known * food).sum();
        hz[g] = ap.hazard[g] * (-(ap.food[g] * food + med)).exp() + ap.toll[g] * crowd.max(0.0);
    }
    let mut h = [0.0; GROUPS];
    for a in 0..GROUPS {
        h[a] = (PROFILE[a] * hz[broad(a)]).min(0.9);
    }
    h
}

/// Life at birth at hazards `h` (a life table of five-year groups, the last open).
pub fn life_at_birth(h: &[f64; GROUPS]) -> f64 {
    let (mut e0, mut alive) = (0.0, 1.0);
    for &ha in &h[..GROUPS - 1] {
        let s = (-5.0 * ha).exp();
        e0 += alive * 5.0 * (1.0 + s) / 2.0;
        alive *= s;
    }
    e0 + alive / h[GROUPS - 1].max(1e-6)
}

fn sum(r: &[f64; GROUPS]) -> f64 {
    r.iter().sum()
}

/// The crowding deaths a head in town `t`, less what drains and clean water
/// save as income rises (`peopling::drains`).
fn crowd(st: &State, P: &Params, t: usize, y: f64) -> f64 {
    let c = crate::peopling::crowding_term(&P.people, st.urban_pop[t].max(0.0), st.pop[t].max(1e-9));
    c * (1.0 - crate::peopling::drains(&P.people, y))
}

/// As the first year opens (`sim::start_from`, after the warm-up, with each
/// town's baskets a head): the income each town's schooling is bought with
/// set to the warm-up's, and nobody yet gone. The rows were made before the
/// warm-up (`make`), which moved nobody. Nothing while the people are not
/// kept by age.
pub fn start(st: &mut State, P: &Params, y: &[f64]) {
    if !played(P) {
        return;
    }
    let T = st.T_max;
    let a = &mut st.ages;
    a.ybar = (0..T).map(|t| y.get(t).copied().unwrap_or(0.0)).collect();
    a.left = vec![0.0; T];
    // the study's `needs` (docs/designs/births-compare.md): its yearly means begun
    // afresh with the first year, and a child's cost at a bare living read once
    if P.births.compare == births::Compare::Needs {
        a.sub_acc = vec![0.0; T];
        a.rent_acc = vec![0.0; T];
        a.acc_months = 0.0;
        a.c_still = births::c_still(P.people.y_still, crate::who_works::old_country(P));
    }
}

/// The study's `needs` (docs/designs/births-compare.md), each month: the cost
/// of the subsistence bundle a head at each town's prices, and its house rent
/// a head (the month's rent bill over its people), added to the year's sums.
/// Nothing under the other rules.
pub fn needs_month(st: &mut State, P: &Params, subcost: &[f64], rent_bill: &[f64]) {
    if !played(P) || P.births.compare != births::Compare::Needs || st.ages.sub_acc.len() != st.T_max {
        return;
    }
    for t in 0..st.T_max {
        st.ages.sub_acc[t] += subcost[t];
        st.ages.rent_acc[t] += if st.pop[t] > 0.0 { rent_bill[t] / st.pop[t] } else { 0.0 };
    }
    st.ages.acc_months += 1.0;
}

/// The rows taken up again where they are not the town's people: in a run
/// begun with the game's people off, or one in which they were off a while
/// (`people.enabled` thrown in a running island, docs/designs/sandbox.md),
/// while the port's rule moved the people and kept no ages. A town with no
/// rows is given the stationary shape at a bare living, as at the start; one
/// whose rows are not its people has every age scaled to them. Where the
/// people were kept by age throughout every town's rows are its people, to
/// the bit, and nothing moves.
fn take_up(st: &mut State, P: &Params) {
    let T = st.T_max;
    st.ages.rows.resize(T, Cohorts::empty(1));
    st.ages.ybar.resize(T, P.people.y_still);
    let mut shape: Option<Vec<f64>> = None;
    for t in 0..T {
        let (n, have) = (st.pop[t].max(0.0), st.ages.rows[t].people());
        if n.to_bits() == have.to_bits() {
            continue;
        }
        st.ages.rows[t] = if have > 0.0 && n > 0.0 {
            st.ages.rows[t].held_to(n)
        } else if n > 0.0 {
            let s = shape.get_or_insert_with(|| bare_shape(P));
            let schooled = Carried { school: births::school_line(P.people.y_still), raised: P.people.y_still };
            let carried = (0..s.len()).map(|a| if a >= SCHOOLED_AT { schooled } else { Carried::default() }).collect();
            Cohorts::from_groups(1, s.iter().map(|v| v * n).collect(), carried)
        } else {
            Cohorts::empty(1)
        };
    }
    write_pop(st, P);
}

/// The emigrants of the year from each town, as `peopling::growth` reckons them.
pub fn sailed(st: &mut State, P: &Params, left: &[f64]) {
    if played(P) {
        st.ages.left = left.to_vec();
    }
}

/// The settlers of the year to each town from abroad (`immigration::year`),
/// and the years of school a living of `abroad_y` baskets a head buys on the
/// families' line, which those past fifteen bring (docs/rules/births.md).
pub fn came(st: &mut State, P: &Params, came: &[f64], abroad_y: f64) {
    if played(P) {
        st.ages.came = came.to_vec();
        st.ages.came_school = births::school_line(abroad_y);
        st.ages.came_raised = abroad_y;
    }
}

/// The year on the rows, town by town (`people::growth`): those who took ship
/// leave, the settlers come at their ages, each year of age dies at its
/// hazard (the bare living's hazards, food, the medicine the town knows
/// (`medicine`), crowding's toll) and a dearth's deaths fall on the frail,
/// everyone left is a year older, and the year's births, read from the women
/// of 15 to 44 and their schooling (`births`, docs/rules/births.md), are put
/// in at nought. Then the people are written from the rows, and each town's
/// rate of increase from them. `y` is each town's baskets a head.
///
/// Those turning fifteen take the years of school their families give at the
/// town's income (the log line), or that the treasury paid for, whichever is
/// more, and the university's; and never fewer than their parents had.
pub fn year(st: &mut State, C: &Content, P: &Params, y: &[f64], _year: i64) {
    if !played(P) {
        return;
    }
    take_up(st, P);
    let T = st.T_max;
    let ap = &P.ages;
    let mut sums = YearSums::default();
    let left_now = std::mem::take(&mut st.ages.left);
    let came_now = std::mem::take(&mut st.ages.came);
    let came_school = st.ages.came_school;
    let came_raised = st.ages.came_raised;
    let compare = P.births.compare;
    // the study's `needs`: the year's means of the bundle's cost and of rent a head
    let months = std::mem::take(&mut st.ages.acc_months);
    let sub_mean: Vec<f64> = st.ages.sub_acc.iter().map(|v| if months > 0.0 { v / months } else { 0.0 }).collect();
    let rent_mean: Vec<f64> = st.ages.rent_acc.iter().map(|v| if months > 0.0 { v / months } else { 0.0 }).collect();
    st.ages.sub_acc.iter_mut().for_each(|v| *v = 0.0);
    st.ages.rent_acc.iter_mut().for_each(|v| *v = 0.0);
    if compare == births::Compare::Needs && st.ages.c_still <= 0.0 {
        st.ages.c_still = births::c_still(P.people.y_still, crate::who_works::old_country(P));
    }
    let c_still = st.ages.c_still;
    // the rate on pay in force, which comes between the wage and what it buys
    let kept = 1.0 - if P.state.enabled { st.purse.rate.clamp(0.0, 1.0) } else { 0.0 };
    if compare != births::Compare::Today {
        st.ages.town_y_raised = vec![f64::NAN; T];
        st.ages.town_cost = vec![(f64::NAN, f64::NAN, f64::NAN); T];
    }
    // the children a woman that replace a people at a bare living, from the hazards there
    // with nothing known of medicine, whatever the island knows (docs/rules/medicine.md)
    let r0 = births::r0(&hazards(ap, P.people.y_still, P.people.y_still, 0.0, NOTHING));
    let mut rate = vec![0.0; T];
    for t in 0..T {
        let yt = y.get(t).copied().unwrap_or(0.0);
        if st.town_active[t] {
            let yb = &mut st.ages.ybar[t];
            *yb += (yt - *yb) / SCHOOL_YEARS_BACK;
        }
        let mut c = st.ages.rows[t].clone();
        let n0 = c.people();
        if n0 <= 0.0 || !st.town_active[t] {
            continue;
        }
        let row = c.row();
        for a in 0..GROUPS {
            sums.people[a] += row[a];
        }
        let left = left_now.get(t).copied().unwrap_or(0.0).clamp(0.0, n0);
        if left > 0.0 {
            c.sail(left, ap.movers, moving);
            sums.left += left;
        }
        let came = came_now.get(t).copied().unwrap_or(0.0).max(0.0);
        if came > 0.0 {
            c.settle(came, &crate::immigration::AGES, Carried { school: came_school, raised: came_raised });
            sums.came += came;
        }
        // the year's births, from the women as the year begins; free land lifts them
        // only where the start gives the frontier its rule (`frontier.enabled`, a seam
        // the start sets: docs/rules/frontier.md)
        let lifted = if P.frontier.enabled { st.frontier.lifted.get(t).copied().unwrap_or(0.0) } else { 0.0 };
        let rule = match compare {
            births::Compare::Today => births::Rule::Today,
            births::Compare::Relative => {
                let (w, held) = births::women_raised(&c, yt);
                sums.raised_women += w;
                sums.raised_held += held;
                st.ages.town_y_raised[t] = if w > 0.0 { held / w } else { f64::NAN };
                births::Rule::Relative { y: yt }
            }
            births::Compare::Needs => {
                let (p, r) = (sub_mean.get(t).copied().unwrap_or(0.0), rent_mean.get(t).copied().unwrap_or(0.0));
                let (bread, home, time) = births::cost(p, r, st.wbar.get(t).copied().unwrap_or(0.0) * kept);
                let cost = bread + home + time;
                sums.cost_people += n0;
                sums.cost_bread += n0 * bread;
                sums.cost_home += n0 * home;
                st.ages.town_cost[t] = (cost, bread, home);
                births::Rule::Needs { old: (c_still / cost).powf(births::E), new: (births::C_REF / cost).powf(births::E) }
            }
        };
        let f = births::Fertility { r0, inc: births::inc(P.people.y_still, P.people.ease, yt), lift: 1.0 + P.frontier.births * lifted, cut: P.people.school_cut, rise: P.births.rise, rule };
        let (b, women) = births::births(&c, &f);
        sums.women += women;
        let h = hazards(ap, P.people.y_still, yt, crowd(st, P, t, yt), &medicine(st, C, P, t));
        let mut dead = c.deaths(&h);
        let x = P.people.dearth * crate::peopling::dearth_depth(&P.people, st.food_min_acc[t]) * n0;
        let more = c.more_deaths(&dead, x, ap.dearth, frail);
        for (d, m) in dead.iter_mut().zip(&more) {
            *d += m;
        }
        // a generation schools its children at least as long as it was schooled (f64::max
        // passes over a town with nobody of the parents' ages)
        let own = births::school_line(st.ages.ybar[t]).max(crate::purse::cohort_years(st)) + crate::university::cohort_years(st, P);
        let sch = own.max(births::parents(&c));
        // and the living they grew up in, the town's of the last ten years or so (the study's `relative`)
        let mut new = c.aged(&dead, Carried { school: sch, raised: st.ages.ybar[t] });
        new.born(b);
        sums.births += b;
        let dead = c.in_fifths(&dead);
        for a in 0..GROUPS {
            sums.deaths[a] += dead[a];
        }
        sums.after += new.people();
        rate[t] = new.people() / n0 - 1.0;
        st.ages.rows[t] = new;
    }
    st.ages.left = vec![0.0; T];
    st.ages.came = vec![0.0; T];
    st.ages.now = Some(sums);
    write_pop(st, P);
    // the year's rate of increase, as the rows made it (the sweep's rates read it)
    st.pp_growth = rate;
}

/// The year's migrants take their ages and schooling (`people::migration`,
/// before the people are moved). `flow[(i, j)]` is from `act[i]` to `act[j]`.
pub fn migrate(st: &mut State, P: &Params, act: &[usize], flow: &Mat) {
    if !played(P) || st.ages.rows.len() != st.T_max {
        return;
    }
    let n = act.len();
    let was: Vec<Cohorts> = act.iter().map(|&t| st.ages.rows[t].clone()).collect();
    // each town's movers, by age, each destination's share held to its flow
    let mut shape = vec![Cohorts::empty(1); n];
    for k in 0..n {
        let out: f64 = (0..n).map(|j| flow[(k, j)]).sum();
        if out <= 0.0 {
            continue;
        }
        let took = was[k].draw(out, P.ages.movers, moving);
        shape[k] = took.clone();
        st.ages.rows[act[k]].remove(&took);
    }
    for j in 0..n {
        for i in 0..n {
            let m = flow[(i, j)];
            if i == j || m <= 0.0 {
                continue;
            }
            st.ages.rows[act[j]].put(&shape[i].held_to(m));
        }
    }
}

/// Students going to a university take their ages and schooling
/// (`university::close_year`, after the rows are closed, as the people move):
/// `n` of those aged eighteen (`INTAKE_AGE`) from town `i` to town `j`, for
/// each `(i, j, n)`. (A town that takes students in is a university's seat, which
/// sends none, so the students carry their own town's schooling as the year
/// left it.)
pub fn students(st: &mut State, P: &Params, moves: &[(usize, usize, f64)]) {
    if !played(P) || st.ages.rows.len() != st.T_max {
        return;
    }
    for &(i, j, n) in moves {
        let movers = st.ages.rows[i].draw_ages(INTAKE_AGE..INTAKE_AGE + 1, n);
        if !(movers.people() > 0.0) {
            continue;
        }
        st.ages.rows[i].remove(&movers);
        st.ages.rows[j].put(&movers);
    }
}

/// The people of the districts that changed market take their ages
/// (`peopling::move_with_cells`, after the people are moved). `pop` is the
/// people before; `share[(i, j)]` the part of town i's people who went to town
/// j. A district goes whole, as it is; a new town's first people are drawn as
/// movers are.
pub fn move_with_cells(st: &mut State, P: &Params, pop: &[f64], share: &Mat) {
    if !played(P) || st.ages.rows.len() != st.T_max {
        return;
    }
    let T = st.T_max;
    let was = st.ages.rows.clone();
    let mut moves: Vec<(usize, usize, Cohorts)> = Vec::new();
    for i in 0..T {
        let n0 = was[i].people();
        if n0 <= 0.0 {
            continue;
        }
        // first the new towns' people, drawn as movers; then the districts, from the rest
        let to_new: f64 = (0..T).filter(|&j| j != i && st.town_new[j]).map(|j| pop[i] * share[(i, j)]).sum();
        let drawn = was[i].draw(to_new.min(n0), P.ages.movers, moving);
        let mut rest = was[i].clone();
        rest.remove(&drawn);
        for j in 0..T {
            let m = pop[i] * share[(i, j)];
            if j == i || m <= 0.0 {
                continue;
            }
            let came = if st.town_new[j] { drawn.held_to(m) } else { rest.held_to(m) };
            moves.push((i, j, came));
        }
    }
    for (i, j, came) in moves {
        st.ages.rows[i].remove(&came);
        st.ages.rows[j].put(&came);
    }
}

/// The island's people by group and their mean schooling by group.
fn island(st: &State) -> ([f64; GROUPS], [f64; GROUPS]) {
    let (mut n, mut ns) = ([0.0; GROUPS], [0.0; GROUPS]);
    for c in &st.ages.rows {
        let (r, held) = (c.row(), c.schooled());
        for a in 0..GROUPS {
            n[a] += r[a];
            ns[a] += held[a];
        }
    }
    let school = std::array::from_fn(|a| if n[a] > 0.0 { ns[a] / n[a] } else { 0.0 });
    (n, school)
}

/// The mean years of school of the people aged 15 to 64 in a row.
pub fn working_school(r: &[f64; GROUPS], s: &[f64; GROUPS]) -> f64 {
    let n: f64 = r[WORKING].iter().sum();
    let ns: f64 = WORKING.map(|a| r[a] * s[a]).sum();
    if n > 0.0 { ns / n } else { f64::NAN }
}

/// A town's people by the three ages, and its working ages' schooling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct TownAges {
    pub under15: f64,
    pub working: f64,
    pub over64: f64,
    /// Mean years of school of those aged 15 to 64.
    pub school: f64,
}

/// Town `t`'s ages as the last year's end left them (None with the game's
/// people off, which keeps no ages, or where the town has nobody).
pub fn town(st: &State, t: usize) -> Option<TownAges> {
    let c = st.ages.rows.get(t)?;
    if c.people() <= 0.0 {
        return None;
    }
    let r = c.row();
    Some(TownAges { under15: r[YOUNG].iter().sum(), working: r[WORKING].iter().sum(), over64: r[OLD].iter().sum(), school: c.school_of(15..65) })
}

/// The series of the people by age, after the others so that theirs keep
/// their places: the island's people in each group, births and deaths a
/// thousand, life at birth, the three shares, the working ages' schooling and
/// children a woman, a year's figure in its twelve months.
pub fn add_series(reg: &mut Series, P: &Params, n_months: usize) {
    if !played(P) {
        return;
    }
    for a in 0..GROUPS {
        let label = if a + 1 < GROUPS { format!("People aged {} to {}", 5 * a, 5 * a + 4) } else { format!("People aged {} and over", 5 * a) };
        reg.add(&group_name(a), &label, "ages", "people", n_months);
    }
    reg.add("ages_births_k", "Births a thousand people", "ages", "a thousand", n_months);
    reg.add("ages_deaths_k", "Deaths a thousand people", "ages", "a thousand", n_months);
    reg.add("ages_life", "Life at birth", "ages", "years", n_months);
    reg.add("ages_under15", "Under 15", "ages", "share", n_months);
    reg.add("ages_working", "Aged 15 to 64", "ages", "share", n_months);
    reg.add("ages_over64", "Over 64", "ages", "share", n_months);
    reg.add("ages_school", "Years of school, aged 15 to 64", "ages", "years", n_months);
    // children a woman at the year's rates (docs/rules/births.md)
    reg.add("ages_children", "Children a woman", "ages", "children", n_months);
}

/// How many series of the ages the record keeps: the seventeen groups and
/// eight more.
pub const N_SERIES: usize = GROUPS + 8;

/// `ages_g00` to `ages_g16`: the series of the island's people in group `a`.
pub fn group_name(a: usize) -> String {
    format!("ages_g{a:02}")
}

/// At a year's end (`sim::end_year`): the year's figures kept and written into
/// their twelve months. (The people are the rows' sum, so nothing is held.)
pub fn close_year(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !played(P) {
        return;
    }
    figures(st, C, year);
}

/// The year's figures kept and written into their twelve months.
fn figures(st: &mut State, C: &Content, year: i64) {
    let sums = st.ages.now.take().unwrap_or_default();
    let (n, sch) = island(st);
    let people = sum(&n);
    let before = sum(&sums.people);
    let mid = 0.5 * (before + sums.after);
    let k = |v: f64| if mid > 0.0 { 1000.0 * v / mid } else { f64::NAN };
    let h: [f64; GROUPS] = std::array::from_fn(|a| if sums.people[a] > 0.0 { sums.deaths[a] / sums.people[a] } else { 0.0 });
    let share = |rg: Range<usize>| if people > 0.0 { n[rg].iter().sum::<f64>() / people } else { f64::NAN };
    let school = working_school(&n, &sch);
    let row = AgesYear {
        year,
        people,
        groups: n.to_vec(),
        births_k: k(sums.births),
        deaths_k: k(sum(&sums.deaths)),
        children: if sums.women > 0.0 { births::MOTHERS.len() as f64 * sums.births / sums.women } else { f64::NAN },
        // no deaths among nobody is no hazard: life is not read while any group holds nobody (docs/rules/ages.md, "Life at birth")
        life: if sums.people.iter().all(|&p| p > 0.0) { life_at_birth(&h) } else { f64::NAN },
        under15: share(YOUNG),
        working: share(WORKING),
        over64: share(OLD),
        school,
    };
    if st.series.index.contains_key("ages_school") {
        let n_months = st.series.data.first().map_or(0, |d| d.len());
        let first = ((year - C.start_year) * 12).max(0) as usize;
        for t in first..(first + 12).min(n_months) {
            for a in 0..GROUPS {
                st.series.set(&group_name(a), t, n[a]);
            }
            st.series.set("ages_births_k", t, row.births_k);
            st.series.set("ages_deaths_k", t, row.deaths_k);
            st.series.set("ages_life", t, row.life);
            st.series.set("ages_under15", t, row.under15);
            st.series.set("ages_working", t, row.working);
            st.series.set("ages_over64", t, row.over64);
            st.series.set("ages_school", t, row.school);
            st.series.set("ages_children", t, row.children);
        }
    }
    births::write_series(st, C, year, &sums);
    st.ages.years.push(row);
}

/// The year's figures of the rule's series, by their places, for a live
/// game's year (`live::LiveYear::year_series`); none while it is off.
pub fn year_series(st: &State, C: &Content, year: i64) -> Vec<(usize, f64)> {
    let Some(&last) = st.series.index.get("ages_children") else { return Vec::new() };
    let t = ((year - C.start_year) * 12).max(0) as usize;
    let first = st.series.index["ages_g00"];
    (first..=last).filter_map(|i| st.series.data[i].get(t).map(|&v| (i, v))).collect()
}

/// The years the facts are read at, with the run's last.
pub const MARKS: [i64; 5] = [1800, 1850, 1900, 1950, 2000];

/// The facts (docs/rules/ages.md), under "People and towns": at `MARKS` inside
/// the run and its last year, `ages_births_k_Y`, `ages_deaths_k_Y`,
/// `ages_life_Y` and `ages_children_Y` (children a woman), each the mean of the
/// nine years round Y (`linked::nine_years`), and that year's
/// `ages_under15_Y`, `ages_over64_Y` and `ages_school_Y`. Nothing in a run
/// that did not keep them.
pub fn facts(r: &RunResult) -> Vec<(String, Kind, f64)> {
    let st = &r.state;
    let mut out = Vec::new();
    let ys = &st.ages.years;
    if ys.is_empty() {
        return out;
    }
    let (y0, y1) = (ys[0].year, ys[ys.len() - 1].year);
    let at = |y: i64| ys.iter().find(|v| v.year == y);
    let mean = |y: i64, f: &dyn Fn(&AgesYear) -> f64| -> f64 {
        let (a, z) = crate::linked::nine_years(y0, y1, y);
        let xs: Vec<f64> = ys.iter().filter(|v| v.year >= a && v.year <= z).map(f).filter(|x| x.is_finite()).collect();
        if xs.is_empty() { f64::NAN } else { xs.iter().sum::<f64>() / xs.len() as f64 }
    };
    let mut marks: Vec<i64> = MARKS.iter().copied().filter(|&y| y > y0 && y < y1).collect();
    marks.push(y1);
    for y in marks {
        out.push((format!("ages_births_k_{y}"), Kind::Real, mean(y, &|v| v.births_k)));
        out.push((format!("ages_deaths_k_{y}"), Kind::Real, mean(y, &|v| v.deaths_k)));
        out.push((format!("ages_life_{y}"), Kind::Real, mean(y, &|v| v.life)));
        let v = at(y);
        out.push((format!("ages_under15_{y}"), Kind::Share, v.map_or(f64::NAN, |v| v.under15)));
        out.push((format!("ages_over64_{y}"), Kind::Share, v.map_or(f64::NAN, |v| v.over64)));
        out.push((format!("ages_school_{y}"), Kind::Real, v.map_or(f64::NAN, |v| v.school)));
        out.push((format!("ages_children_{y}"), Kind::Real, mean(y, &|v| v.children)));
    }
    // the first year from 1900 whose deaths are more than its births: the turn of the
    // people, surer than the year of their peak
    let pass = ys.iter().find(|v| v.year >= 1900 && v.deaths_k > v.births_k).map_or(f64::NAN, |v| v.year as f64);
    out.push(("ages_deaths_pass_births".into(), Kind::Year, pass));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stationary_shape_at_single_years_is_its_own_next_year_with_births_equal_to_deaths() {
        let ap = AgesParams::game();
        let h = hazards(&ap, 1.3, 1.3, 0.0, NOTHING);
        let n = stationary(&h);
        assert_eq!(n.len(), 81);
        assert!((n.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        let carried = vec![Carried::default(); 81];
        let c = Cohorts::from_groups(1, n.clone(), carried);
        let dead = c.deaths(&h);
        let deaths: f64 = dead.iter().sum();
        let mut next = c.aged(&dead, Carried::default());
        next.born(deaths);
        assert!((next.people() - 1.0).abs() < 1e-12);
        for (a, (x, y)) in next.each().map(|(_, _, p, _)| p).zip(&n).enumerate() {
            assert!((x - y).abs() < 1e-14, "age {a}: {x} {y}");
        }
        // and the life it gives is England's in the 1740s, about 35 years (35.2
        // counted at the year's start, as the rows are; 34.7 with the half year
        // of the year one dies in, as the life table counts it)
        assert!((1.0 / deaths - 35.2).abs() < 0.1, "life at birth {}", 1.0 / deaths);
    }

    #[test]
    fn plenty_and_medicine_lengthen_life() {
        let ap = AgesParams::game();
        // the three ideas of medicine as the content has them, known whole
        let ideas: Known = vec![([0.74, 0.43, 0.15], 1.0), ([1.04, 0.34, 0.08], 1.0), ([2.05, 1.01, 0.67], 1.0)];
        let poor = life_at_birth(&hazards(&ap, 1.3, 1.4, 0.0, NOTHING));
        let fed = life_at_birth(&hazards(&ap, 1.3, 8.0, 0.0, NOTHING));
        let cured = life_at_birth(&hazards(&ap, 1.3, 8.0, 0.0, &ideas));
        assert!(poor < fed && fed < cured, "{poor} {fed} {cured}");
        assert!(poor > 25.0 && poor < 40.0 && cured > 70.0, "{poor} {cured}");
    }
}
