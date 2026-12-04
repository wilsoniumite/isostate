//! The people's ages, reckoned under the totals the island plays.
//! It only watches. `docs/rules/ages.md` is the longer account.
//!
//! A town's people are one number in the game, and that number is what the
//! game's rules of births, crowding, dearth, sailings, migrants and districts
//! make it. This keeps beneath it seventeen five-year groups (0 to 4, 5 to 9,
//! and so on to 80 and over) whose sum is that number in every town at every
//! year's end, so that a pension, a school or a hand can be counted by age:
//!
//! - **Deaths** by group come from yearly hazards by age that fall with food
//!   (the town's baskets a head) and with medicine. For the watcher medicine
//!   is a stand-in: known by the year, as history found it, and reached by a
//!   town as far as its food is full (`MEDICINE`). With the people played it is
//!   three ideas of the tree, each town reading what it knows of them
//!   (`medicine`, docs/rules/medicine.md). Crowding's deaths are the played rule's, shared out by
//!   `toll`; a dearth's are the played rule's, twice as heavy under five and
//!   over 64.
//! - **A fifth of each group moves up** a year; the last group is open.
//! - **Births are the remainder**: what the played total needs once the
//!   deaths, the leavers and the moves are counted, into the youngest group.
//!   Where that would be less than nothing, the shortfall is taken as more
//!   people leaving, drawn as movers are, if the played rule says people took
//!   ship from the town that year, and as more deaths otherwise (`short_*`).
//! - **People who move take their ages**: emigrants and migrants between towns
//!   are drawn `movers` times as heavily from ages 15 to 34; a new town's first
//!   people likewise; a district that changes market goes whole, as it is.
//! - **Schooling** is carried by cohort: those who turn fifteen take the years
//!   of school their town's income (about the last ten years') bought, and keep
//!   them as they age and move.
//!
//! At the start each town's row is the stable shape of the first year's
//! hazards and of its played rate, scaled to its people.
//!
//! A town's row is one value, a `Cohorts` (`ages/cohorts.rs`): its groups,
//! what each carries (today its mean years of school), and every way people
//! come, go, age and die as a method on it. The rows here are kept in
//! five-year groups (`WIDTH`); the type keeps single years too. Readers see a
//! town's ages in fifths through `AgesState::row` and nothing else.
//!
//! Nothing in the economy reads `State::ages` and no random number is drawn:
//! a run with it on is the same run as one with it off. Its series are counted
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

/// Medicine known by the calendar, the watcher's, and the played rows' while
/// `people.medicine` is off: three waves, each `(the year half the island
/// knows it, the years it takes to spread, how far it lowers the hazard of
/// children, working ages and the old)`. Sanitary reform and vaccines;
/// antisepsis and antibiotics; modern medicine. A town reaches a wave as far
/// as its food is full, so a poor town gains less of it. With the people
/// played and `people.medicine` on, medicine is three ideas of the tree
/// instead and this is read nowhere (docs/rules/medicine.md).
pub const MEDICINE: [(f64, f64, [f64; 3]); 3] =
    [(1900.0, 50.0, [1.25, 0.45, 0.05]), (1945.0, 20.0, [1.2, 0.55, 0.15]), (1990.0, 60.0, [0.6, 0.7, 0.85])];

/// How much of a wave of medicine the island knows in a year, 0 to 1.
pub fn known(year: i64, mid: f64, width: f64) -> f64 {
    1.0 / (1.0 + (-4.0 * (year as f64 - mid) / width).exp())
}

/// Medicine as a town knows it: each wave or idea's strengths (how far it
/// lowers the hazard of children, the working ages and the old where a town
/// knows it whole and its food is full) with how much of it the town knows,
/// 0 to 1.
pub type Known = Vec<([f64; 3], f64)>;

/// Nothing known of medicine, for `R0` and the rows made at the start.
pub const NOTHING: &[([f64; 3], f64)] = &[];

/// The calendar's medicine in `year` (`MEDICINE`).
pub fn calendar(year: i64) -> Known {
    MEDICINE.iter().map(|&(mid, width, k)| (k, known(year, mid, width))).collect()
}

/// Whether medicine is three ideas of the tree, sought and read (docs/rules/medicine.md):
/// the people played and `people.medicine` on.
pub fn by_ideas(P: &Params) -> bool {
    played(P) && P.people.medicine
}

/// Whether idea `t` is one of medicine's (it has a `medicine` line in the content).
pub fn is_cure(C: &Content, t: usize) -> bool {
    C.tech_medicine.get(t).is_some_and(|m| m.iter().any(|&v| v != 0.0))
}

/// The medicine town `t` knows in `year`. By the ideas, each of the content's
/// ideas of medicine with how much the town knows of it (`State::know`), and
/// nothing of the year; otherwise the calendar's.
pub fn medicine(st: &State, C: &Content, P: &Params, t: usize, year: i64) -> Known {
    if !by_ideas(P) {
        return calendar(year);
    }
    (0..C.NT).filter(|&k| is_cure(C, k)).map(|k| (C.tech_medicine[k], st.know[(t, k)])).collect()
}

/// Years of school a child gets at `y` baskets a head: two at a bare living,
/// five where eight baskets a head buy three more (until a state pays for schools).
pub fn school_years(y: f64) -> f64 {
    2.0 + 3.0 * ((y - 3.0) / 5.0).clamp(0.0, 1.0)
}

/// The years over which a town's income is averaged for its children's school.
pub const SCHOOL_YEARS_BACK: f64 = 10.0;

/// The age the university takes its students at: one year's cohort.
pub const INTAKE_AGE: usize = 18;

/// The yearly hazard of children, the working ages and the old at a bare
/// living with nothing known of medicine, re-read from a life table (Coale and
/// Demeny's West, both sexes, at life 32: England about 1681, a people that
/// stood still, Wrigley 1985), for the rows played (`people.played`;
/// docs/rules/played.md, "The bare living"). The watched rows keep
/// `AgesParams::hazard`, fitted, until the rows played are the game's.
pub const READ_HAZARD: [f64; 3] = [0.0349, 0.0222, 0.1095];

/// How far full food lowers each broad group's hazard, re-read with
/// `READ_HAZARD`: the log of the ratio of the table at a bare living to the
/// table at life 49 (Farr's healthy districts, 1849 to 1853).
pub const READ_FOOD: [f64; 3] = [0.77, 0.57, 0.32];

/// Whether the people are played by age (`people.played`, with the game's
/// people on): each town's people the sum of its rows by single years.
pub fn played(P: &Params) -> bool {
    P.people.enabled && P.people.played
}

/// Whether the rows are kept at all: watched, or played.
fn kept(P: &Params) -> bool {
    P.ages.watch || played(P)
}

/// The years of age in a group of the rows: single years when played.
fn width(P: &Params) -> usize {
    if played(P) { 1 } else { WIDTH }
}

/// The numbers the rows die by: the watcher's, with the hazards re-read when
/// they are played.
fn hazard_params(P: &Params) -> AgesParams {
    if played(P) { AgesParams { hazard: READ_HAZARD, food: READ_FOOD, ..P.ages.clone() } } else { P.ages.clone() }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AgesParams {
    /// Reckon the people's ages beneath the played totals and keep them as
    /// series and facts. It never touches the economy.
    pub watch: bool,
    /// Yearly hazard of the children, the working ages and the old at a bare
    /// living with nothing known of medicine (times `PROFILE` by group).
    pub hazard: [f64; 3],
    /// How far full food lowers each broad group's hazard: by `exp(-food * this)`.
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
    /// Off: what the port runs with.
    fn default() -> AgesParams {
        AgesParams { watch: false, hazard: [0.033, 0.0165, 0.105], food: [0.75, 0.40, 0.05], food_full: 6.0, toll: [1.6, 0.7, 1.0], movers: 3.0, dearth: 2.0 }
    }
}

impl AgesParams {
    /// The game's watcher.
    pub fn game() -> AgesParams {
        AgesParams { watch: true, ..AgesParams::default() }
    }
}

/// The year's sums, from the year's step to its close.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct YearSums {
    /// People in each group as the year's step began.
    pub people: [f64; GROUPS],
    /// Deaths in each group (by hazard, dearth and a shortfall taken as deaths).
    pub deaths: [f64; GROUPS],
    pub births: f64,
    /// Those who took ship, and a shortfall taken as more of them.
    pub left: f64,
    /// Settlers from abroad.
    pub came: f64,
    /// The women of 15 to 44 the births were read from (played only).
    pub women: f64,
    /// The island's people after the year's step.
    pub after: f64,
    /// Towns whose remainder was less than nothing, and the people it lacked;
    /// how many of them were taken as leavers.
    pub short_towns: usize,
    pub short: f64,
    pub short_left: f64,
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
    /// 44, times thirty (played only; not a number while watched).
    pub children: f64,
    /// Life at birth at the year's hazards (deaths over people, group by group).
    pub life: f64,
    pub under15: f64,
    pub working: f64,
    pub over64: f64,
    /// Mean years of school of the people aged 15 to 64.
    pub school: f64,
    pub short_towns: usize,
    pub short: f64,
    pub short_left: f64,
}

/// What the reckoning keeps between years (`st.ages`). Empty while it is off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgesState {
    /// Each town's people by age and what they carry, in the seventeen groups
    /// (`WIDTH`); read through `row`.
    rows: Vec<Cohorts>,
    /// Each town's baskets a head, averaged over about `SCHOOL_YEARS_BACK` years.
    pub ybar: Vec<f64>,
    /// This year's emigrants from each town (`peopling::growth`).
    pub left: Vec<f64>,
    /// This year's settlers to each town from abroad (`immigration::year`), and
    /// the years of school they bring.
    pub came: Vec<f64>,
    pub came_school: f64,
    /// The year in hand.
    pub now: Option<YearSums>,
    pub years: Vec<AgesYear>,
    /// The worst mismatch between a row and its town's people found at a year's
    /// end before the rows were put right, relative: nought to rounding when
    /// every way people go has been followed.
    pub drift: f64,
    /// Rows given the island's shape at a year's end because their town had
    /// people and the row had none (a way people came that is not followed).
    pub filled: usize,
}

impl AgesState {
    /// Town `t`'s people in fifths (0 to 4, ..., 75 to 79, and 80 and over)
    /// as the last year's end left them, whatever the width they are kept at:
    /// the one way a reader sees the ages. None while they are not kept.
    pub fn row(&self, t: usize) -> Option<[f64; GROUPS]> {
        self.rows.get(t).map(Cohorts::row)
    }

    /// How many towns the ages are kept for: every town's once the watcher
    /// has started, none before.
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
    stationary(&hazards(&hazard_params(P), y_still, y_still, 0.0, NOTHING))
}

/// Every town's rows played, made where the island's people are first set
/// (`sim::init_before_firms`, before the warm-up), and the people written
/// from them. On both starts each town's row is the stationary shape at a
/// bare living (births equal deaths by construction, so no rate is solved).
/// From fifteen they carry the two years of school a bare living buys on the
/// settled island, and at landfall, whose 5,000 came from abroad, what a
/// living abroad buys (docs/rules/landfall.md, "Their ages, with the people
/// played"). Nothing unless the people are played.
pub fn make(st: &mut State, P: &Params, year: i64) {
    if !played(P) {
        return;
    }
    let T = st.T_max;
    let y_still = P.people.y_still;
    let shape = bare_shape(P);
    let bought = if P.start.landfall { crate::immigration::abroad(P, year) } else { y_still };
    let schooled = Carried { school: births::school_line(bought) };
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

/// Each group's yearly hazard in a town with `y` baskets a head, played
/// crowding deaths a head `crowd`, knowing medicine `med` (`medicine`,
/// `calendar`, or `NOTHING`). A town reaches its medicine as far as its food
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

/// The stable shape of hazards `h` for a people growing `rate` a year, one in all.
pub fn stable(h: &[f64; GROUPS], rate: f64) -> [f64; GROUPS] {
    let lam = 1.0 + rate;
    let mut n = [0.0; GROUPS];
    n[0] = 1.0;
    for a in 1..GROUPS {
        let stay = if a < GROUPS - 1 { 0.8 * (1.0 - h[a]) } else { 1.0 - h[a] };
        n[a] = n[a - 1] * 0.2 * (1.0 - h[a - 1]) / (lam - stay).max(1e-3);
    }
    let s: f64 = n.iter().sum();
    n.map(|v| v / s)
}

fn sum(r: &[f64; GROUPS]) -> f64 {
    r.iter().sum()
}

/// The played crowding deaths a head in town `t` (the game's people, less
/// what drains and clean water save under the transition).
fn crowd(st: &State, P: &Params, t: usize, y: f64) -> f64 {
    let c = crate::peopling::crowding_term(&P.people, st.urban_pop[t].max(0.0), st.pop[t].max(1e-9));
    let s = if P.transition.enabled { crate::transition::drains(&P.transition, y) } else { 0.0 };
    c * (1.0 - s)
}

/// The rate a town's stable shape at the start is made for: the played
/// income term (births less deaths from income alone).
fn start_rate(P: &Params, y: f64) -> f64 {
    if P.people.enabled { crate::peopling::income_term(&P.people, y) } else { 0.005 }
}

/// Every town's row at the start: the stable shape of its first hazards,
/// scaled to its people (`sim::start_from`, after the warm-up, with each town's
/// baskets a head). Nothing while the watcher is off.
pub fn start(st: &mut State, P: &Params, y: &[f64], year: i64) {
    if !kept(P) {
        return;
    }
    let T = st.T_max;
    let a = &mut st.ages;
    a.ybar = (0..T).map(|t| y.get(t).copied().unwrap_or(0.0)).collect();
    a.left = vec![0.0; T];
    if played(P) {
        // played: the rows were made before the warm-up (`make`), which moved nobody
        return;
    }
    a.rows = vec![Cohorts::empty(WIDTH); T];
    for t in 0..T {
        let n = if st.town_active[t] { st.pop[t].max(0.0) } else { 0.0 };
        if n <= 0.0 {
            continue;
        }
        let yt = y.get(t).copied().unwrap_or(1.0);
        let h = hazards(&P.ages, P.people.y_still, yt, crowd(st, P, t, yt), &calendar(year));
        let shape = stable(&h, start_rate(P, yt));
        let sch = Carried { school: school_years(yt) };
        let carried: [Carried; GROUPS] = std::array::from_fn(|g| if g >= WORKING.start { sch } else { Carried::default() });
        st.ages.rows[t] = Cohorts::from_fifths(WIDTH, &shape.map(|v| v * n), &carried);
    }
}

/// The emigrants of the year from each town, as `peopling::growth` reckons them.
pub fn sailed(st: &mut State, P: &Params, left: &[f64]) {
    if kept(P) {
        st.ages.left = left.to_vec();
    }
}

/// The settlers of the year to each town from abroad (`immigration::year`),
/// and the years of school a living of `abroad_y` baskets a head buys, which
/// those past fifteen bring.
pub fn came(st: &mut State, P: &Params, came: &[f64], abroad_y: f64) {
    if kept(P) {
        st.ages.came = came.to_vec();
        // (played: on the families' line, as a cohort's, docs/rules/births.md)
        st.ages.came_school = if played(P) { births::school_line(abroad_y) } else { school_years(abroad_y) };
    }
}

/// The year, town by town (`people::growth`, once the played rate has met
/// `st.pop`, before the year's food and income are cleared): the leavers,
/// the deaths, a fifth of each group up, and the births that make the played
/// total. `y` is each town's baskets a head.
pub fn year(st: &mut State, C: &Content, P: &Params, y: &[f64], year: i64) {
    if !kept(P) {
        return;
    }
    if played(P) {
        return year_played(st, C, P, y, year);
    }
    let T = st.T_max;
    if st.ages.rows.len() != T {
        start(st, P, y, year);
    }
    let ap = &P.ages;
    let mut sums = YearSums::default();
    let left_now = std::mem::take(&mut st.ages.left);
    let came_now = std::mem::take(&mut st.ages.came);
    let came_school = st.ages.came_school;
    for t in 0..T {
        let n1 = if st.town_active[t] { st.pop[t].max(0.0) } else { 0.0 };
        let yt = y.get(t).copied().unwrap_or(0.0);
        if st.town_active[t] {
            let yb = &mut st.ages.ybar[t];
            *yb += (yt - *yb) / SCHOOL_YEARS_BACK;
        }
        let mut c = st.ages.rows[t].clone();
        let n0 = c.people();
        sums.after += n1;
        if n0 <= 0.0 {
            // nobody to reckon from (a town that gained its first people some way not
            // followed): its year's end gives it the island's shape
            continue;
        }
        let row = c.row();
        for a in 0..GROUPS {
            sums.people[a] += row[a];
        }
        // those who took ship
        let left = left_now.get(t).copied().unwrap_or(0.0).clamp(0.0, n0);
        if left > 0.0 {
            c.sail(left, ap.movers, moving);
            sums.left += left;
        }
        // settlers from abroad (docs/rules/immigration.md), at their ages, as the year begins
        let came = came_now.get(t).copied().unwrap_or(0.0).max(0.0);
        if came > 0.0 {
            c.settle(came, &crate::immigration::AGES, Carried { school: came_school });
            sums.came += came;
        }
        // deaths by hazard, and the played dearth's, heavier on the frail
        let h = hazards(ap, P.people.y_still, yt, crowd(st, P, t, yt), &calendar(year));
        let mut dead = c.deaths(&h);
        if P.people.enabled {
            let x = P.people.dearth * crate::peopling::dearth_depth(&P.people, st.food_min_acc[t]) * n0;
            let more = c.more_deaths(&dead, x, ap.dearth, frail);
            for (d, m) in dead.iter_mut().zip(&more) {
                *d += m;
            }
        }
        // a year up; those turning fifteen take their schooling:
        // what their families bought, or what the treasury paid for while they
        // were at school (docs/rules/state.md), whichever is more
        // (and the years at the university this year's share of the cohort is offered)
        let sch = school_years(st.ages.ybar[t]).max(crate::purse::cohort_years(st)) + crate::university::cohort_years(st, P);
        let mut new = c.aged(&dead, Carried { school: sch });
        // births are the remainder
        let b = n1 - new.people();
        if b >= 0.0 {
            new.born(b);
            sums.births += b;
        } else {
            let lack = (-b).min(new.people());
            sums.short_towns += 1;
            sums.short += lack;
            let took = if left > 0.0 {
                sums.short_left += lack;
                sums.left += lack;
                new.draw(lack, ap.movers, moving)
            } else {
                let took = new.draw(lack, ap.dearth, frail);
                took.add_into(&mut dead);
                took
            };
            new.remove(&took);
        }
        let dead = c.in_fifths(&dead);
        for a in 0..GROUPS {
            sums.deaths[a] += dead[a];
        }
        // held to the played total exactly (the steps above lose only rounding)
        new.hold_to(n1);
        st.ages.rows[t] = new;
    }
    st.ages.left = vec![0.0; T];
    st.ages.came = vec![0.0; T];
    st.ages.now = Some(sums);
}

/// The year played on the rows, town by town (`people::growth`, in place of
/// the played rate on `st.pop`): those who took ship leave, the settlers come
/// at their ages, each year of age dies at its hazard (the re-read hazards,
/// food, the medicine the town knows (`medicine`), crowding's toll) and a dearth's deaths fall
/// on the frail, everyone left is a year older, and the year's births, read
/// from the women of 15 to 44 and their schooling (`births`,
/// docs/rules/births.md), are put in at nought. Then the people are written
/// from the rows, and each town's rate of increase from them.
///
/// Those turning fifteen take the years of school their families give at the
/// town's income (the log line), or that the treasury paid for, whichever is
/// more, and the university's; and never fewer than their parents had.
fn year_played(st: &mut State, C: &Content, P: &Params, y: &[f64], year: i64) {
    let T = st.T_max;
    let ap = hazard_params(P);
    let mut sums = YearSums::default();
    let left_now = std::mem::take(&mut st.ages.left);
    let came_now = std::mem::take(&mut st.ages.came);
    let came_school = st.ages.came_school;
    // the children a woman that replace a people at a bare living, from the hazards there
    // with nothing known of medicine, whatever the island knows (docs/rules/medicine.md)
    let r0 = births::r0(&hazards(&ap, P.people.y_still, P.people.y_still, 0.0, NOTHING));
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
            c.settle(came, &crate::immigration::AGES, Carried { school: came_school });
            sums.came += came;
        }
        // the year's births, from the women as the year begins
        let lifted = if P.frontier.enabled { st.frontier.lifted.get(t).copied().unwrap_or(0.0) } else { 0.0 };
        let f = births::Fertility { r0, inc: births::inc(P.people.y_still, P.people.ease, yt), lift: 1.0 + births::FRONTIER * lifted, cut: P.people.school_cut };
        let (b, women) = births::births(&c, &f);
        sums.women += women;
        let h = hazards(&ap, P.people.y_still, yt, crowd(st, P, t, yt), &medicine(st, C, P, t, year));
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
        let mut new = c.aged(&dead, Carried { school: sch });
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
    if !kept(P) || st.ages.rows.len() != st.T_max {
        return;
    }
    let n = act.len();
    let was: Vec<Cohorts> = act.iter().map(|&t| st.ages.rows[t].clone()).collect();
    // each town's movers, by age, one in all
    let mut shape = vec![Cohorts::empty(width(P)); n];
    for k in 0..n {
        let out: f64 = (0..n).map(|j| flow[(k, j)]).sum();
        if out <= 0.0 {
            continue;
        }
        let took = was[k].draw(out, P.ages.movers, moving);
        shape[k] = took.per_head();
        st.ages.rows[act[k]].remove(&took);
    }
    for j in 0..n {
        for i in 0..n {
            let m = flow[(i, j)];
            if i == j || m <= 0.0 {
                continue;
            }
            st.ages.rows[act[j]].put(&shape[i].times(m));
        }
    }
}

/// Students going to a university take their ages and schooling
/// (`university::close_year`, after the rows are closed, as the people move):
/// `n` of the fifteen-to-nineteen group from town `i` to town `j`, for each
/// `(i, j, n)`; of those aged eighteen (`INTAKE_AGE`) while the rows are
/// single years. (A town that takes students in is a university's seat, which
/// sends none, so the students carry their own town's schooling as the year
/// left it.)
pub fn students(st: &mut State, P: &Params, moves: &[(usize, usize, f64)]) {
    if !kept(P) || st.ages.rows.len() != st.T_max {
        return;
    }
    let ages = if played(P) { INTAKE_AGE..INTAKE_AGE + 1 } else { 15..20 };
    for &(i, j, n) in moves {
        let movers = st.ages.rows[i].draw_ages(ages.clone(), n);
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
    if !kept(P) || st.ages.rows.len() != st.T_max {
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

/// Town `t`'s ages as the last year's end left them (None while the watcher
/// is off or the town has nobody).
pub fn town(st: &State, t: usize) -> Option<TownAges> {
    let c = st.ages.rows.get(t)?;
    if c.people() <= 0.0 {
        return None;
    }
    let r = c.row();
    Some(TownAges { under15: r[YOUNG].iter().sum(), working: r[WORKING].iter().sum(), over64: r[OLD].iter().sum(), school: c.school_of(15..65) })
}

/// The rule's series, after the others so that theirs keep their places: the
/// island's people in each group, births and deaths a thousand, life at birth,
/// the three shares and the working ages' schooling, a year's figure in its
/// twelve months.
pub fn add_series(reg: &mut Series, P: &Params, n_months: usize) {
    if !P.ages.watch {
        return;
    }
    for a in 0..GROUPS {
        let label = if a + 1 < GROUPS { format!("People aged {} to {}, reckoned", 5 * a, 5 * a + 4) } else { format!("People aged {} and over, reckoned", 5 * a) };
        reg.add(&group_name(a), &label, "ages", "people", n_months);
    }
    reg.add("ages_births_k", "Births a thousand people, reckoned", "ages", "a thousand", n_months);
    reg.add("ages_deaths_k", "Deaths a thousand people, reckoned", "ages", "a thousand", n_months);
    reg.add("ages_life", "Life at birth, reckoned", "ages", "years", n_months);
    reg.add("ages_under15", "Under 15, reckoned", "ages", "share", n_months);
    reg.add("ages_working", "Aged 15 to 64, reckoned", "ages", "share", n_months);
    reg.add("ages_over64", "Over 64, reckoned", "ages", "share", n_months);
    reg.add("ages_school", "Years of school, aged 15 to 64, reckoned", "ages", "years", n_months);
    // played: children a woman at the year's rates (docs/rules/births.md), after the
    // watcher's own so that theirs keep their places and their count
    if played(P) {
        reg.add("ages_children", "Children a woman", "ages", "children", n_months);
    }
}

/// How many series the watcher keeps: the seventeen groups and seven more.
pub const N_SERIES: usize = GROUPS + 7;

/// `ages_g00` to `ages_g16`: the series of the island's people in group `a`.
pub fn group_name(a: usize) -> String {
    format!("ages_g{a:02}")
}

/// At a year's end (`sim::end_year`): every row held to its town's people,
/// and the year's figures kept and written into their twelve months.
pub fn close_year(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !kept(P) {
        return;
    }
    if played(P) {
        // played: the people are the rows' sum, so nothing is held; the check
        // reads how far they stand apart, which is nothing
        let mut worst: f64 = 0.0;
        for t in 0..st.T_max {
            let (n, s) = (st.pop[t], st.ages.rows[t].people());
            worst = worst.max(if n > 0.0 { (s / n - 1.0).abs() } else { s.abs() });
        }
        st.ages.drift = st.ages.drift.max(worst);
        return figures(st, C, year);
    }
    let T = st.T_max;
    if st.ages.rows.len() != T {
        let y = st.y_ratio.clone();
        start(st, P, &y, year);
    }
    let (shape, shape_school) = {
        let (n, s) = island(st);
        let all = sum(&n);
        (if all > 0.0 { n.map(|v| v / all) } else { [1.0 / GROUPS as f64; GROUPS] }, s)
    };
    let mut worst: f64 = 0.0;
    for t in 0..T {
        let n = if st.town_active[t] { st.pop[t].max(0.0) } else { 0.0 };
        let s = st.ages.rows[t].people();
        if n <= 0.0 {
            worst = worst.max(s / st.pop.iter().sum::<f64>().max(1.0));
            st.ages.rows[t] = Cohorts::empty(WIDTH);
        } else if s <= 0.0 {
            st.ages.filled += 1;
            st.ages.rows[t] = Cohorts::from_fifths(WIDTH, &shape.map(|v| v * n), &shape_school.map(|school| Carried { school }));
        } else {
            worst = worst.max((s / n - 1.0).abs());
            st.ages.rows[t].hold_to(n);
        }
    }
    st.ages.drift = st.ages.drift.max(worst);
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
        short_towns: sums.short_towns,
        short: sums.short,
        short_left: sums.short_left,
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
        }
        if st.series.index.contains_key("ages_children") {
            for t in first..(first + 12).min(n_months) {
                st.series.set("ages_children", t, row.children);
            }
        }
    }
    st.ages.years.push(row);
}

/// The year's figures of the rule's series, by their places, for a live
/// game's year (`live::LiveYear::year_series`); none while it is off.
pub fn year_series(st: &State, C: &Content, year: i64) -> Vec<(usize, f64)> {
    let Some(&last) = st.series.index.get("ages_school") else { return Vec::new() };
    let t = ((year - C.start_year) * 12).max(0) as usize;
    let first = st.series.index["ages_g00"];
    (first..=last).filter_map(|i| st.series.data[i].get(t).map(|&v| (i, v))).collect()
}

/// The years the facts are read at, with the run's last.
pub const MARKS: [i64; 5] = [1800, 1850, 1900, 1950, 2000];

/// The facts (docs/rules/ages.md), under "People and towns": at `MARKS` inside
/// the run and its last year, `ages_births_k_Y`, `ages_deaths_k_Y` and
/// `ages_life_Y`, each the mean of the nine years round Y (`linked::nine_years`),
/// and that year's `ages_under15_Y`, `ages_over64_Y` and `ages_school_Y`;
/// over the whole run `ages_short_town_years` (towns whose remainder was less
/// than nothing, counted once a year each), `ages_short_people` (what they
/// lacked), `ages_short_left_share` (the part of it taken as leavers) and
/// `ages_drift` (the worst mismatch found at a year's end). While the people
/// are played, `ages_children_Y` too (children a woman, the nine years' mean)
/// and none of the remainder's four but `ages_drift`. Nothing in a run that
/// did not keep them.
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
        if played(&r.params) {
            out.push((format!("ages_children_{y}"), Kind::Real, mean(y, &|v| v.children)));
        }
    }
    // played, births are read from the women and are never less than nothing, so there is
    // no remainder and nothing of it is counted
    if played(&r.params) {
        out.push(("ages_drift".to_string(), Kind::Real, st.ages.drift));
        return out;
    }
    let short: f64 = ys.iter().map(|v| v.short).sum();
    let short_left: f64 = ys.iter().map(|v| v.short_left).sum();
    out.push(("ages_short_town_years".to_string(), Kind::Count, ys.iter().map(|v| v.short_towns).sum::<usize>() as f64));
    out.push(("ages_short_people".to_string(), Kind::Count, short));
    out.push(("ages_short_left_share".to_string(), Kind::Share, if short > 0.0 { short_left / short } else { f64::NAN }));
    out.push(("ages_drift".to_string(), Kind::Real, st.ages.drift));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stable_shape_is_its_own_next_year() {
        // a people growing one per cent a year at its stable shape is the same shape a year on
        let ap = AgesParams::game();
        let h = hazards(&ap, 1.3, 2.0, 0.002, &calendar(1750));
        let rate = 0.01;
        let n = stable(&h, rate);
        let mut new = [0.0; GROUPS];
        for a in 0..GROUPS {
            let stay = n[a] * (1.0 - h[a]);
            let up = if a < GROUPS - 1 { stay / 5.0 } else { 0.0 };
            new[a] += stay - up;
            if a < GROUPS - 1 {
                new[a + 1] += up;
            }
        }
        // the births that keep it growing at the rate
        new[0] += (1.0 + rate) - sum(&new);
        for a in 0..GROUPS {
            assert!((new[a] / (1.0 + rate) - n[a]).abs() < 1e-12, "{a}: {} {}", new[a] / (1.0 + rate), n[a]);
        }
    }

    #[test]
    fn the_stationary_shape_at_single_years_is_its_own_next_year_with_births_equal_to_deaths() {
        let ap = AgesParams { hazard: READ_HAZARD, food: READ_FOOD, ..AgesParams::game() };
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
        // and the life it gives is England's about 1681, about 32 years (32.3
        // counted at the year's start, as the rows are; 31.8 with the half year
        // of the year one dies in, as the life table counts it)
        assert!((1.0 / deaths - 32.3).abs() < 0.1, "life at birth {}", 1.0 / deaths);
    }

    #[test]
    fn plenty_and_medicine_lengthen_life() {
        let ap = AgesParams::game();
        let poor = life_at_birth(&hazards(&ap, 1.3, 1.4, 0.0, &calendar(1750)));
        let fed = life_at_birth(&hazards(&ap, 1.3, 8.0, 0.0, &calendar(1750)));
        let cured = life_at_birth(&hazards(&ap, 1.3, 8.0, 0.0, &calendar(2050)));
        assert!(poor < fed && fed < cured, "{poor} {fed} {cured}");
        assert!(poor > 25.0 && poor < 40.0 && cured > 70.0, "{poor} {cured}");
    }
}
