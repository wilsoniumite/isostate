//! Who works, by age: school, the university and the pension take hands out of
//! work. `docs/rules/hands.md`, "Who works, by age", is the account.
//!
//! A town's hands for hire are counted from its people by single years of age
//! (`ages.rs`), from the first month of the warm-up, by the same rule in 1750
//! as in 2050: where its rows are made, again as the first year opens, and at
//! every year's end, for the year to come:
//!
//! **A hand is a man's year of work.** Men, women and children work at
//! history's rates by age and sex, and each counts as much of a hand as their
//! pay is of a man's (`women_pay`, `child_pay`): a woman's year at half a man's
//! pay is half a hand. Each group of age is half men and half women.
//!
//! - **Children** under ten do not work. Of those aged ten to fourteen, those
//!   still at school do not work; of the rest, `boys` of the boys and `girls`
//!   of the girls work, at `child_pay`. A child is at school from five for the
//!   years its town gives it: what the families' income buys
//!   (`ages::births::school_line`, the one line a cohort's schooling is read
//!   on) or what the treasury pays for this year (`purse`), whichever is more.
//! - **The working ages**, fifteen to 64, less those still at school past
//!   fifteen and the university's students: the men a full year (`men`), the
//!   women the share of a year their stage of life gives (`women`: before
//!   marriage, while the children are young, once they are older), at
//!   `women_pay`.
//! - **The old**, 65 and over: the men `old_men` of a year, the women
//!   `old_women`. Those a pension reaches (over the pension's age, while one is
//!   paid, as far as the programmes are paid in full) leave work, all but
//!   `pensioned` of them. A pension's age set under 65 by hand reaches the
//!   working ages too.
//!
//! The rates are those of the life cycle Horrell, Humphries and Weisdorf (2020)
//! read for working families of 1260 to 1850, and the census of 1851 for the
//! children; they are the same in 2050 until households choose their hours
//! (docs/designs/hours.md, piece 2). docs/rules/hands.md has the sources.
//!
//! **The hours at home** are counted with them: of each person's working year,
//! what the market does not take and the house does not take is the
//! household's own (`home`). The house's own work falls on the women and the
//! girls (`house`, a share of a working year). Those hours make at home what
//! the month's line asks of the hands (`line.rs`), outside the market, each
//! at its pay over a man's: a married woman's, a child's, an old man's. The
//! vast majority of hand spinners were women and children, "whose husbands
//! and fathers worked in other jobs and sectors" (Humphries and Schneider
//! 2018), and spinning was "readily combined with domestic responsibilities".
//!
//! It is read in the labour supply (`econ::step_month`, [`supply`]) and in the
//! two places that turn the works' hands into townsfolk (`towns::update_urban`
//! and `land::update_urban`, [`hands`]). Every run keeps its people by age
//! from its first month (`sim::init_before_firms`); only a bare state made by
//! a test has no count, and its towns' hands are those of an old country, the
//! stationary people at a bare living ([`old_country`], about 0.4 hands a head).

use serde::{Deserialize, Serialize};

use crate::ages::{GROUPS, OLD, WORKING};
use crate::observer::Series;
use crate::params::Params;
use crate::state::State;

/// The group of ten to fourteen, the only children who work.
const CHILDREN: usize = 2;
/// The groups of fifteen to 24, from which the students are counted out.
const YOUNG_ADULTS: std::ops::Range<usize> = 3..5;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WhoWorksParams {
    /// A woman's pay over a man's, so the share of a hand a woman's year is.
    pub women_pay: f64,
    /// A child's pay over a man's.
    pub child_pay: f64,
    /// Of the boys aged ten to fourteen and not at school, the share at work.
    pub boys: f64,
    /// Of the girls aged ten to fourteen and not at school, the share at work.
    pub girls: f64,
    /// The share of a full year a man of fifteen to 64 works, when not at
    /// school or the university.
    pub men: f64,
    /// The share of a full year a woman works: fifteen to 24, 25 to 44 and 45 to 64.
    pub women: [f64; 3],
    /// The share of a full year a man of 65 and over whom no pension reaches works.
    pub old_men: f64,
    /// The share of a full year a woman of 65 and over whom no pension reaches works.
    pub old_women: f64,
    /// Of those a pension reaches, the share who work on.
    pub pensioned: f64,
    /// The house's own work (fetching, cooking, washing, minding), a share of
    /// a working year, done by the women and the girls: what of a woman's year
    /// the market does not take, less this, is the household's own to make
    /// with at home (`home_rate`).
    pub house: f64,
}

impl crate::params::Rule for WhoWorksParams {}

impl Default for WhoWorksParams {
    /// The game's (docs/rules/hands.md, "Its numbers").
    fn default() -> WhoWorksParams {
        WhoWorksParams {
            women_pay: 0.5,
            child_pay: 0.25,
            boys: 0.42,
            girls: 0.24,
            men: 1.0,
            women: [1.0, 1.0 / 6.0, 1.0 / 3.0],
            old_men: 0.5,
            old_women: 1.0 / 6.0,
            pensioned: 0.08,
            // London women's unpaid work, 1,086 hours a year in 1748 to 1761 (Sheng 2023,
            // Continuity and Change 38, Table 13, all cases), over a working year of 2,496
            // hours (a hand-month is 26 days of 8, matter's `HOURS_A_MONTH`)
            house: 1086.0 / 2496.0,
        }
    }
}

/// The first group of each of the women's three stages: 15, 25 and 45.
const WOMEN_FROM: [usize; 3] = [3, 5, 9];

impl WhoWorksParams {
    /// The hands a head of a group of age `g` not at school, half of them men
    /// and half women, each counted at their pay over a man's.
    pub fn rate(&self, g: usize) -> f64 {
        let (men, women, pay) = if g < CHILDREN {
            return 0.0;
        } else if g == CHILDREN {
            (self.boys * self.child_pay, self.girls * self.child_pay, 1.0)
        } else if g < OLD.start {
            let stage = WOMEN_FROM.iter().rposition(|&from| g >= from).unwrap_or(0);
            (self.men, self.women[stage], self.women_pay)
        } else {
            (self.old_men, self.old_women, self.women_pay)
        };
        0.5 * (men + pay * women)
    }

    /// The hands a head of those a pension reaches: `pensioned` of the men and
    /// of the women, each at their pay.
    pub fn pensioned_rate(&self) -> f64 {
        0.5 * self.pensioned * (1.0 + self.women_pay)
    }

    /// The hours at home a head of a group of age `g` not at school, half men
    /// and half women: each one's working year less what the market takes,
    /// and for the women and the girls less the house's own work too. In
    /// working years a head, and in a man's pay (hands) a head.
    pub fn home_rate(&self, g: usize) -> (f64, f64) {
        let (men, women, men_pay, women_pay) = if g < CHILDREN {
            return (0.0, 0.0);
        } else if g == CHILDREN {
            (self.boys, self.girls, self.child_pay, self.child_pay)
        } else if g < OLD.start {
            let stage = WOMEN_FROM.iter().rposition(|&from| g >= from).unwrap_or(0);
            (self.men, self.women[stage], 1.0, self.women_pay)
        } else {
            (self.old_men, self.old_women, 1.0, self.women_pay)
        };
        self.home_of(men, women, men_pay, women_pay)
    }

    /// The same for those a pension reaches, who work `pensioned` of a year.
    pub fn home_pensioned(&self) -> (f64, f64) {
        self.home_of(self.pensioned, self.pensioned, 1.0, self.women_pay)
    }

    fn home_of(&self, men: f64, women: f64, men_pay: f64, women_pay: f64) -> (f64, f64) {
        let m = (1.0 - men).max(0.0);
        let w = (1.0 - women - self.house).max(0.0);
        (0.5 * (m + w), 0.5 * (m * men_pay + w * women_pay))
    }
}

impl WhoWorksParams {
    /// The game's rule.
    pub fn game() -> WhoWorksParams {
        WhoWorksParams::default()
    }
}

/// One year of the reckoning, for the island, as the year before it closed
/// counted it for this year.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct WhoYear {
    pub year: i64,
    pub people: f64,
    /// people in work by the count by age
    pub hands: f64,
    /// people in work by age, and the people of each age: under 15, 15 to 24,
    /// 25 to 64, 65 and over
    pub at_work: [f64; 4],
    pub of_age: [f64; 4],
    /// the hands each takes out of work: school (those of ten and over at
    /// school), the university (its students), the pension (those it reaches)
    pub cost_school: f64,
    pub cost_university: f64,
    pub cost_pension: f64,
    /// those aged ten to fourteen at school, the students, those a pension reaches
    pub at_school: f64,
    pub students: f64,
    pub pensioned: f64,
    /// the working ages' people free to work: not at school, the university
    /// or on a pension
    pub working_free: f64,
    /// the hours at home, in working years and in hands (`Count::home`)
    pub home: f64,
    pub home_hands: f64,
}

/// What the rule keeps (`st.who_works`). Empty while the game's people are off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WhoState {
    /// Each town's share of its people in work this year, by the count by age:
    /// below nothing for a town with no count (a town founded since, which
    /// takes the island's).
    pub share: Vec<f64>,
    /// The island's share in work this year.
    pub island: f64,
    pub years: Vec<WhoYear>,
    /// Each town's hours at home a head this year (`Count::home`), in working
    /// years, and in hands: below nothing for a town with no count (the
    /// island's is read).
    pub home: Vec<f64>,
    pub home_hands: Vec<f64>,
    /// The island's hours at home a head, in working years and in hands.
    pub home_island: [f64; 2],
}

/// Whether the count acts this year: each town's share is set.
pub fn acting(st: &State, _P: &Params) -> bool {
    !st.who_works.share.is_empty()
}

/// Town `t`'s share of its people in work this year (the island's for a town
/// with no count of its own).
fn share_of(st: &State, t: usize) -> f64 {
    match st.who_works.share.get(t) {
        Some(&s) if s >= 0.0 => s,
        _ => st.who_works.island,
    }
}

/// The labour supply (`econ::step_month`, before the carters and the others
/// are taken out): each town's people in work.
pub fn supply(st: &State, P: &Params) -> Vec<f64> {
    if !acting(st, P) {
        let old = old_country(P);
        return st.pop.iter().map(|&p| old * p).collect();
    }
    (0..st.pop.len()).map(|t| share_of(st, t) * st.pop[t]).collect()
}

/// Town `t`'s hands, its people in work, as the places that turn works' hands
/// into townsfolk read them (`towns::update_urban`, `land::update_urban`) and
/// every reader of a town's hands.
pub fn hands(st: &State, P: &Params, t: usize) -> f64 {
    if !acting(st, P) {
        return old_country(P) * st.pop[t];
    }
    share_of(st, t) * st.pop[t]
}

/// Town `t`'s hours at home this month: its people's working months that the
/// market and the house leave them (`Count::home`), and the same in hands,
/// each at their pay over a man's. Nothing while the count does not act.
pub fn home(st: &State, P: &Params, t: usize) -> (f64, f64) {
    if !acting(st, P) || t >= st.pop.len() {
        return (0.0, 0.0);
    }
    let w = &st.who_works;
    let of = |v: &[f64], island: f64| match v.get(t) {
        Some(&x) if x >= 0.0 => x,
        _ => island,
    };
    (of(&w.home, w.home_island[0]) * st.pop[t], of(&w.home_hands, w.home_island[1]) * st.pop[t])
}

/// The share of a single year of age `a` at school, with `years` of school from five.
fn at_school(years: f64, a: usize) -> f64 {
    (years - (a as f64 - crate::purse::SCHOOL_FROM)).clamp(0.0, 1.0)
}

/// One town's count: its people in work by group, and what school, the
/// university and the pension take. `years` is the years of school a child
/// gets this year, `students` the university's students living there,
/// `reach` the share of those over `pension_age` a pension reaches (nothing
/// with no pension).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Count {
    pub at_work: [f64; GROUPS],
    pub school: f64,
    pub university: f64,
    pub pension: f64,
    pub at_school: f64,
    pub students: f64,
    pub pensioned: f64,
    pub working_free: f64,
    /// the hours at home by group, in working years, and in hands (each at
    /// their pay over a man's): what the market and the house leave
    pub home: [f64; GROUPS],
    pub home_hands: [f64; GROUPS],
}

pub fn count(wp: &WhoWorksParams, row: &[f64; GROUPS], years: f64, students: f64, pension_age: f64, reach: f64) -> Count {
    let mut c = Count::default();
    let mut students_left = students.max(0.0);
    for g in 0..GROUPS {
        let n = row[g].max(0.0);
        if n <= 0.0 {
            continue;
        }
        // at school: each single year of age of the group, a fifth of it
        let schooled: f64 = (5 * g..5 * g + 5).map(|a| at_school(years, a)).sum::<f64>() * n / 5.0;
        let rate = wp.rate(g);
        let mut free = if g < CHILDREN {
            0.0
        } else if g < OLD.start {
            if g == CHILDREN {
                c.at_school += schooled;
            }
            c.school += rate * schooled;
            (n - schooled).max(0.0)
        } else {
            n
        };
        // the university's students, out of the youngest adults first
        if YOUNG_ADULTS.contains(&g) && students_left > 0.0 {
            let s = students_left.min(free);
            free -= s;
            students_left -= s;
            c.students += s;
            c.university += rate * s;
        }
        // those a pension reaches leave work, all but `pensioned` of them
        let covered = if reach > 0.0 { free * crate::purse::above(g, pension_age) * reach } else { 0.0 };
        let work = rate * (free - covered) + wp.pensioned_rate() * covered;
        let ((h, hh), (hp, hhp)) = (wp.home_rate(g), wp.home_pensioned());
        c.home[g] = h * (free - covered) + hp * covered;
        c.home_hands[g] = hh * (free - covered) + hhp * covered;
        if covered > 0.0 {
            c.pensioned += covered;
            c.pension += (rate - wp.pensioned_rate()) * covered;
        }
        if WORKING.contains(&g) {
            c.working_free += free - covered;
        }
        c.at_work[g] = work;
    }
    c
}

/// The hands a head of an old country: the stationary people at a bare
/// living (`ages::bare_shape`, the shape the first people of both starts are
/// made at), counted by [`count`] with the years of school a bare living
/// buys, no university and no pension. About 0.4 hands a head, so the settlers'
/// pull reads like for like with the living abroad it was set against
/// (`immigration::year`, docs/rules/immigration.md, "Like for like").
pub fn old_country(P: &Params) -> f64 {
    let shape = crate::ages::bare_shape(P);
    let n = shape.len();
    let row = crate::ages::Cohorts::from_groups(1, shape, vec![crate::ages::Carried::default(); n]).row();
    let c = count(&P.who_works, &row, crate::ages::births::school_line(P.people.y_still), 0.0, 0.0, 0.0);
    c.at_work.iter().sum::<f64>() / row.iter().sum::<f64>()
}

/// The four bands the facts and the chart read: under 15, 15 to 24, 25 to 64, 65 and over.
pub const BANDS: [std::ops::Range<usize>; 4] = [0..3, 3..5, 5..13, 13..17];

/// Every town counted on its ages as they stand, for `year`: each town's
/// share of its people in work (below nothing for a town with no people or
/// no row), and the island's sums.
fn count_towns(st: &State, P: &Params, year: i64) -> (Vec<f64>, WhoYear, [Vec<f64>; 2]) {
    let T = st.T_max;
    let wp = &P.who_works;
    let purse = &st.purse;
    let level = if P.state.enabled { purse.school_level * purse.cut } else { 0.0 };
    let (pension_age, reach) = if P.state.enabled && purse.pension_share > 0.0 { (purse.pension_age, purse.cut.clamp(0.0, 1.0)) } else { (0.0, 0.0) };
    let mut row_y = WhoYear { year, ..WhoYear::default() };
    let mut counted = vec![-1.0; T];
    let mut home = [vec![-1.0; T], vec![-1.0; T]];
    for t in 0..T {
        if !st.town_active[t] {
            continue;
        }
        let Some(r) = st.ages.row(t) else { continue };
        let n: f64 = r.iter().sum();
        if !(n > 0.0) {
            continue;
        }
        let years = crate::ages::births::school_line(st.ages.ybar.get(t).copied().unwrap_or(0.0)).max(level);
        let students = crate::university::living(st, P, t);
        let c = count(wp, &r, years, students, pension_age, reach);
        let work: f64 = c.at_work.iter().sum();
        counted[t] = work / n;
        home[0][t] = c.home.iter().sum::<f64>() / n;
        home[1][t] = c.home_hands.iter().sum::<f64>() / n;
        row_y.home += c.home.iter().sum::<f64>();
        row_y.home_hands += c.home_hands.iter().sum::<f64>();
        row_y.people += n;
        row_y.hands += work;
        for (k, band) in BANDS.iter().enumerate() {
            row_y.at_work[k] += c.at_work[band.clone()].iter().sum::<f64>();
            row_y.of_age[k] += r[band.clone()].iter().sum::<f64>();
        }
        row_y.cost_school += c.school;
        row_y.cost_university += c.university;
        row_y.cost_pension += c.pension;
        row_y.at_school += c.at_school;
        row_y.students += c.students;
        row_y.pensioned += c.pensioned;
        row_y.working_free += c.working_free;
    }
    (counted, row_y, home)
}

/// The count set: each town's share in work its count. The island's is its
/// count, or what it was where it has nobody to count.
fn set_counted(st: &mut State, counted: Vec<f64>, row_y: WhoYear, home: [Vec<f64>; 2]) {
    let w = &mut st.who_works;
    let island = if row_y.people > 0.0 { row_y.hands / row_y.people } else { w.island };
    if row_y.people > 0.0 {
        w.home_island = [row_y.home / row_y.people, row_y.home_hands / row_y.people];
    }
    w.share = counted;
    w.island = island;
    let [home, home_hands] = home;
    w.home = home;
    w.home_hands = home_hands;
    w.years.push(row_y);
}

/// Every town counted where its rows are first made, before the warm-up
/// (`sim::init_before_firms`, `year` the warm-up's first), and again as the
/// first year opens (`sim::start_from`, after `ages::start`, `year` the
/// start's), each time for the months to come. The years kept begin again
/// with the second, so that the first year the facts read is the run's own.
/// The ages are made just before (`ages::make`), a row for every town.
pub fn start(st: &mut State, P: &Params, year: i64) {
    let (counted, row_y, home) = count_towns(st, P, year);
    st.who_works.years.clear();
    set_counted(st, counted, row_y, home);
}

/// At a year's end (`sim::end_year`, after the purse has set next year's laws
/// and the university its students): each town counted for the year to come.
pub fn close_year(st: &mut State, P: &Params, year: i64) {
    let (counted, row_y, home) = count_towns(st, P, year + 1);
    set_counted(st, counted, row_y, home);
}

/// The rule's series, after the others: the hands a head (a man's year of work
/// each), and by age; the hands, and those at work. Nothing (nought) until the
/// count acts.
pub fn add_series(reg: &mut Series, _P: &Params, n_months: usize) {
    reg.add("work_share", "Workers per person, in men's years", "people", "share", n_months);
    reg.add("work_under15", "Workers per person, under 15", "people", "share", n_months);
    reg.add("work_15_24", "Workers per person, 15 to 24", "people", "share", n_months);
    reg.add("work_25_64", "Workers per person, 25 to 64", "people", "share", n_months);
    reg.add("work_over64", "Workers per person, 65 and over", "people", "share", n_months);
    reg.add("work_hands", "Workers, in men's years", "people", "people", n_months);
    reg.add("work_employed", "At work, in men's years", "people", "people", n_months);
}

/// The month's figures (`observer::record_month`): nought until the rule acts,
/// and none in a run begun with the game's people off, which made no series
/// for them (thrown on later, the hands are counted but not recorded).
pub fn record_month(st: &State, P: &Params, s: &mut Series, t: usize) {
    if !s.index.contains_key("work_share") {
        return;
    }
    let names = ["work_share", "work_under15", "work_15_24", "work_25_64", "work_over64", "work_hands", "work_employed"];
    let v = match st.who_works.years.last() {
        Some(v) if acting(st, P) => v,
        _ => {
            for n in names {
                s.set(n, t, 0.0);
            }
            return;
        }
    };
    let (mut people, mut hands) = (0.0, 0.0);
    for i in 0..st.T_max {
        if st.town_active[i] {
            people += st.pop[i];
            hands += share_of(st, i) * st.pop[i];
        }
    }
    s.set("work_share", t, if people > 0.0 { hands / people } else { 0.0 });
    for (k, n) in names[1..5].iter().enumerate() {
        s.set(n, t, if v.of_age[k] > 0.0 { v.at_work[k] / v.of_age[k] } else { 0.0 });
    }
    s.set("work_hands", t, hands);
    s.set("work_employed", t, st.month_stats.employment.iter().sum());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_is_counted_twice_and_nobody_works_more_than_once() {
        let wp = WhoWorksParams::game();
        let row = [100.0; GROUPS];
        // eleven years of school, 30 students, a pension at 65 paid in full
        let c = count(&wp, &row, 11.0, 30.0, 65.0, 1.0);
        // no group has more at work than it has people
        assert!(c.at_work.iter().zip(&row).all(|(w, n)| *w >= 0.0 && *w <= *n), "{:?}", c.at_work);
        // under ten nobody works; ten to fourteen all at school
        assert_eq!(c.at_work[0] + c.at_work[1] + c.at_work[2], 0.0);
        assert!((c.at_school - 100.0).abs() < 1e-12);
        // the fifteen-year-olds at school (a fifth of 15 to 19), then the students out of the rest
        let free_15_19 = 80.0 - 30.0;
        assert!((c.at_work[3] - wp.rate(3) * free_15_19).abs() < 1e-9, "{}", c.at_work[3]);
        assert!((c.students - 30.0).abs() < 1e-12);
        // the old: all reached, `pensioned` of them at work
        for g in OLD {
            assert!((c.at_work[g] - wp.pensioned_rate() * 100.0).abs() < 1e-9);
        }
        // what each takes, added back, is what would work with none of them
        let none = count(&wp, &row, 0.0, 0.0, 0.0, 0.0);
        let at = |c: &Count| c.at_work.iter().sum::<f64>();
        assert!((at(&none) - at(&c) - c.school - c.university - c.pension).abs() < 1e-9, "{} {} {} {} {}", at(&none), at(&c), c.school, c.university, c.pension);
    }

    #[test]
    fn a_pension_at_seventy_leaves_the_sixty_fives_at_work_and_a_cut_pension_reaches_fewer() {
        let wp = WhoWorksParams::game();
        let row = [100.0; GROUPS];
        let c = count(&wp, &row, 5.0, 0.0, 70.0, 1.0);
        assert!((c.at_work[13] - wp.rate(13) * 100.0).abs() < 1e-9);
        assert!((c.at_work[14] - wp.pensioned_rate() * 100.0).abs() < 1e-9);
        let half = count(&wp, &row, 5.0, 0.0, 70.0, 0.5);
        assert!(half.at_work[14] > c.at_work[14] && half.pension < c.pension);
    }

    #[test]
    fn a_hand_is_a_mans_year_and_each_counts_at_their_pay() {
        let wp = WhoWorksParams::game();
        // a man of 30 is a whole hand and his wife, one day a week at half his pay, a twelfth of one
        assert!((wp.rate(6) - 0.5 * (1.0 + 0.5 / 6.0)).abs() < 1e-12);
        // before marriage she works the year through; once the children are older, two days
        assert!((wp.rate(3) - 0.75).abs() < 1e-12 && (wp.rate(10) - 0.5 * (1.0 + 0.5 / 3.0)).abs() < 1e-12);
        // the children of ten to fourteen at a quarter of a man's pay, more boys than girls
        assert!((wp.rate(2) - 0.5 * 0.25 * (0.42 + 0.24)).abs() < 1e-12);
        // nobody under ten, and the old men half a year
        assert_eq!(wp.rate(0) + wp.rate(1), 0.0);
        assert!((wp.rate(16) - 0.5 * (0.5 + 0.5 / 6.0)).abs() < 1e-12);
    }

}
