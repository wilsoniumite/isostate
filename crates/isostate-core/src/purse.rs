//! The state's purse: a treasury that balances by rule, a tax on pay or rent, and
//! two programmes, schools and pensions, under a book of acts the island meets
//! by itself. `docs/rules/state.md` is the longer account.
//!
//! - **The treasury** is a purse like any other: `econ::money_total` counts it,
//!   and every flow in or out of it is a transfer with a household purse in the
//!   same month, so the monthly money check holds.
//! - **The rate on pay** is taken where pay is banked (`econ::step_month`, where
//!   `hh_inc` holds the month's pay and nothing else until the dividends are
//!   added): works' and the land's wages, the sinkers, every kind of carting,
//!   the navvies, the hired managers, and the teachers' own pay.
//! - **It balances by rule.** At each year's end the rate for the next year is
//!   set so that the next year's revenue covers the programmes and brings the
//!   treasury to `reserve_months` of its spending; what it holds above that
//!   lowers the rate. No debt: the treasury never pays out more than it holds.
//!   If the rate would pass `rate_cap`, every programme is cut in proportion
//!   and the news says so.
//! - **Schools.** The treasury hires each town's teachers, `school_hands` a
//!   pupil, as the canals hire navvies: taken out of the town's hands for hire
//!   before the wage is sought, counted at work, and paid the town's wage. The
//!   years of school a cohort gets are the years the treasury paid for while it
//!   was at school, where that is more than its families' income bought
//!   (`ages::births::school_line`). A programme grows toward its law by at most
//!   `year_room` of the law a year, what a trade may add.
//! - **Pensions.** A share of the town's wage to each person over the pension's
//!   age, paid into the household purse of the town they live in.
//! - **The book** (`StateParams::book`): the acts the island meets by itself,
//!   none before 1900. Three chips (`school_years`, `pension_age`,
//!   `pension_share`) override it from the year they are set.
//!
//! - **What it taxes** (`state.tax`, docs/rules/state.md "The rate on rent"):
//!   pay, or the land's rent first and pay for what the rent cannot bear. The
//!   rent is noted town by town as `econ::pay_rent` pays it out (`note_rent`)
//!   and the rate taken of it in `month`.
//! - **The parish** (`state.relief`, docs/rules/relief.md): after the month
//!   (`rents`), workers short of food are given the money to buy it, out of a
//!   rate on their town's rent. And coverage, the year's rent over a
//!   respectable living for everybody, and beside it the rent over everybody's
//!   floors (docs/rules/gauges.md, "Coverage").
//!
//! Not built, and where each will hang: the tax on spending (as households
//! and landlords settle, beside `hh_spend` in `econ::step_month`); the
//! tax on returns with expensing and the fund's stake (`firms::entry`,
//! `works::review`, the works' dividend line); the tax on rent's growth
//! (beside the rate on rent, `month`); the fund and its dividend (beside
//! `fund_div`); health and public works (programmes in `Law`, bought as
//! the schools are); statutes as orders (`edits`, replayed as the player's).
//!
//! With `state.enabled` off every hook returns at once and nothing is drawn:
//! a run is the same to the byte. With it on and the book at `none`, every rate
//! and programme stays at nothing, and nothing is paid or taken.

use isostate_globe::m;
use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::observer::Series;
use crate::params::Params;
use crate::state::{Event, State};

/// Which book of acts the island runs. It is chosen as the run begins and
/// fixed then (`StateParams`'s `AT_START`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Book {
    /// No act: every rate and programme stays at nothing unless a chip sets it.
    None,
    /// The design's default book for schools and pensions: nothing before 1900.
    Default,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StateParams {
    /// The treasury, its tax and its programmes.
    pub enabled: bool,
    /// The book of acts the island meets by itself.
    pub book: Book,
    /// Months of its own spending the treasury means to hold.
    pub reserve_months: f64,
    /// The highest rate on pay; past it the programmes are cut.
    pub rate_cap: f64,
    /// How far a programme may grow toward its law in a year, as a share of
    /// the law (what a trade may add, `works.year_room`).
    pub year_room: f64,
    /// Hands a pupil: a teacher to fourteen, and those who keep the rooms.
    pub school_hands: f64,
    /// Years of school by hand, overriding the book from the year it is set;
    /// below nothing, the book's.
    pub school_years: f64,
    /// The pension's age by hand; below nothing, the book's.
    pub pension_age: f64,
    /// The pension as a share of the wage, by hand; below nothing, the book's.
    pub pension_share: f64,
    /// The share of each cohort the university takes, by hand; below nothing,
    /// the book's (history's, `university::book::SHARE`).
    pub university_share: f64,
    /// Years a student is taught.
    pub university_years: f64,
    /// Hands a student: its teachers (judging) and its clerks.
    pub university_hands: f64,
    /// Rooms a student: units of building work standing.
    pub university_rooms: f64,
    /// The default book meets no act before this year (`book::FROM`, 1900).
    pub book_from: i64,
    /// What the state taxes (docs/rules/state.md, "The rate on rent"): 0 pay, 1 the
    /// land's rent first and pay for what the rent cannot bear; below nothing
    /// Automatic (pay under the book, the voice's under laws by voice). Read as
    /// the year closes, for the next. Left out of the written rules while it is
    /// Automatic.
    #[serde(skip_serializing_if = "crate::params::is_automatic")]
    pub tax: f64,
    /// Who is fed when they cannot buy (docs/rules/relief.md): 0 nobody, 1 the
    /// parish, out of a rate on the town's rent; below nothing Automatic (nobody
    /// under the book). Read as the year closes, for the next. Left out of the
    /// written rules while it is Automatic.
    #[serde(skip_serializing_if = "crate::params::is_automatic")]
    pub relief: f64,
    /// How the laws left to Automatic come (docs/rules/voice.md): 0 by the book
    /// of acts, 1 by voice. Read as the year closes. Left out of the written
    /// rules while it is the book.
    #[serde(skip_serializing_if = "is_nothing")]
    pub voice: f64,
    /// Who has a voice (docs/rules/voice.md): 0 the owners, 1 and the town
    /// householders, 2 every householder, 3 everybody; below nothing Automatic
    /// (the owners, until those with a voice widen it). Read only by voice.
    /// Left out of the written rules while it is Automatic.
    #[serde(skip_serializing_if = "crate::params::is_automatic")]
    pub vote: f64,
}

fn is_nothing(v: &f64) -> bool {
    *v == 0.0
}

/// The state's purse: its treasury and its book are kept from the start, so
/// its switch is fixed when the island is made, and so is the book, chosen as
/// the run begins; its chips may be set.
impl crate::params::Rule for StateParams {
    const AT_START: crate::params::AtStart = crate::params::AtStart::These(&["enabled", "book"]);
}

impl Default for StateParams {
    /// Off: the game without this rule.
    fn default() -> StateParams {
        StateParams {
            enabled: false,
            book: Book::Default,
            reserve_months: 2.0,
            rate_cap: 0.5,
            year_room: 0.15,
            school_hands: 0.1,
            school_years: -1.0,
            pension_age: -1.0,
            pension_share: -1.0,
            university_share: -1.0,
            university_years: 3.0,
            university_hands: 0.15,
            university_rooms: 60.0,
            book_from: book::FROM,
            tax: -1.0,
            relief: -1.0,
            voice: 0.0,
            vote: -1.0,
        }
    }
}

impl StateParams {
    /// The game's purse, on the default book.
    pub fn game() -> StateParams {
        StateParams { enabled: true, ..StateParams::default() }
    }
}

/// The book's acts, as the design dates and conditions them.
pub mod book {
    /// No act is met before this year, unless `state.book_from` says otherwise.
    pub const FROM: i64 = 1900;
    /// Schools: the towns hold this share of the people.
    pub const SCHOOLS_TOWNS: f64 = 0.30;
    /// The years of school of the three school acts.
    pub const SCHOOL_STEPS: [f64; 3] = [6.0, 9.0, 11.0];
    /// Each longer schooling a generation after the last.
    pub const GENERATION: i64 = 25;
    /// The first pension: over-64s more than this share of the people.
    pub const PENSION_OLD: f64 = 0.055;
    /// The first pension's age and share of the wage.
    pub const PENSION_FIRST: (f64, f64) = (70.0, 0.2);
    /// The later pension: baskets a head over this.
    pub const PENSION_RICH: f64 = 12.0;
    /// The later pension's age and share of the wage.
    pub const PENSION_LATER: (f64, f64) = (65.0, 0.25);
}

/// Children start school at five.
pub const SCHOOL_FROM: f64 = 5.0;
/// The years over which the budget reckons how fast pay grows.
pub const GROWTH_YEARS: usize = 10;
/// The most hands for hire a town gives to its schools in a month.
pub const TEACHERS_MOST: f64 = 0.25;

/// One act of the book, as it was met.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Act {
    pub year: i64,
    /// `schools` or `pension`
    pub what: String,
    /// years of school, or the pension's age
    pub at: f64,
    /// the pension's share of the wage (nothing for schools)
    pub share: f64,
}

/// The month's flows, for the observer and the books.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Month {
    pub tax: f64,
    pub schools: f64,
    pub pensions: f64,
    pub teachers: f64,
    pub pensioners: f64,
    /// pay the rate was taken on
    pub base: f64,
    /// the university's staff's pay (docs/rules/state.md, "The university")
    pub university: f64,
    /// the land's rent of the month (its towns' above nothing), the rate on rent
    /// taken of it, and the owners' part of that
    pub rent: f64,
    pub rent_tax: f64,
    pub rent_tax_owners: f64,
    /// the parish's relief paid, the owners' part of the poor rate that paid it,
    /// and what it would have paid under the parish whatever the law
    pub relief: f64,
    pub relief_owners: f64,
    pub relief_want: f64,
}

/// The year's sums, from January to the year's close.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct YearSums {
    pub tax: f64,
    pub schools: f64,
    pub pensions: f64,
    pub base: f64,
    /// teachers' pay (and the university's staff's) within `base`
    pub base_schools: f64,
    /// the university's staff's pay
    pub university: f64,
    pub teachers: f64,
    pub teachers_want: f64,
    pub pensioners: f64,
    pub pupils: f64,
    pub hands: f64,
    pub months: usize,
    /// months the treasury could not pay all it owed
    pub short_months: usize,
    /// each town's households' income before the state's flows, and the state's net flow to them
    pub town_before: Vec<f64>,
    pub town_net: Vec<f64>,
    /// the land's rent, the rate on rent taken and the owners' part of it, the
    /// relief and the owners' part of it, and the relief the parish would have
    /// paid (`Month`'s)
    pub rent: f64,
    pub rent_tax: f64,
    pub rent_tax_owners: f64,
    pub relief: f64,
    pub relief_owners: f64,
    pub relief_want: f64,
    /// everybody's floors: each month's cost of the floors a head
    /// (`State::subcost`) times the people, summed
    pub floors: f64,
    /// a respectable living for everybody: each month's
    /// `basket::respectable_living`, summed (coverage's denominator)
    pub living: f64,
    /// months in which some town's workers were given relief
    pub relief_months: usize,
}

/// One year of the purse.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PurseYear {
    pub year: i64,
    /// the rate on pay in force through the year
    pub rate: f64,
    pub tax: f64,
    pub schools: f64,
    pub pensions: f64,
    /// pay the rate was taken on
    pub base: f64,
    /// the treasury at the year's end
    pub treasury: f64,
    /// the treasury at the year's end in months of the year's spending
    pub months_held: f64,
    /// what the island earned in the year (twelve months of `gdp_nom`)
    pub income: f64,
    /// teachers (hands, mean of the months) and all hands at work
    pub teachers: f64,
    pub teachers_want: f64,
    pub hands: f64,
    pub pensioners: f64,
    pub pupils: f64,
    /// the years of school the law gives, and the programme's reach this year
    pub school_law: f64,
    pub school_level: f64,
    pub pension_age: f64,
    pub pension_share: f64,
    /// the share of the programmes paid (1 unless the rate passed its cap)
    pub cut: f64,
    pub short_months: usize,
    /// the university: its staff's pay and its rooms over the year
    pub university: f64,
    /// the state's net flow (teachers' pay and pensions less the tax) over the
    /// households' income before it, in the towns holding the older half of
    /// the people and the younger half, and the half with more pupils and fewer
    pub net_old_many: f64,
    pub net_old_few: f64,
    pub net_pupils_many: f64,
    pub net_pupils_few: f64,
    /// hands making services (shops, trades and offices) over all hands at
    /// work, in December: beside the teachers, the other services
    pub services_share: f64,
    /// the rate on rent in force through the year, what it took, and the owners'
    /// part of that (docs/rules/state.md, "The rate on rent")
    pub rent_rate: f64,
    pub rent_tax: f64,
    pub rent_tax_owners: f64,
    /// the land's rent of the year, its towns' above nothing
    pub rent: f64,
    /// coverage: the year's rent over a respectable living for everybody for
    /// the year, Allen's respectable basket a head of a family of four
    /// (docs/rules/gauges.md, "Coverage")
    pub coverage: f64,
    /// the year's rent over everybody's floors for the year, the least a head
    /// needs bought the cheapest way
    pub over_floors: f64,
    /// the parish's relief (docs/rules/relief.md): the law in force, what it
    /// paid, the owners' part of the poor rate, what it would have paid under the
    /// parish, and the months it paid in
    pub relief_law: f64,
    pub relief: f64,
    pub relief_owners: f64,
    pub relief_want: f64,
    pub relief_months: usize,
}

/// What the purse keeps (`st.purse`). Empty while it is off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PurseState {
    pub treasury: f64,
    /// the rate on pay in force
    pub rate: f64,
    pub school_law: f64,
    /// the years of school the programme reaches this year
    pub school_level: f64,
    pub pension_age: f64,
    pub pension_share: f64,
    /// the share of the programmes paid this year
    pub cut: f64,
    /// the book's steps met: schools 0 to 3, pensions 0 to 2
    pub schools_step: usize,
    pub schools_year: i64,
    pub pension_step: usize,
    pub acts: Vec<Act>,
    /// each town's teachers wanted this year, and hired this month
    pub teachers_want: Vec<f64>,
    pub teachers: Vec<f64>,
    pub pupils: Vec<f64>,
    pub pensioners: Vec<f64>,
    /// the school level paid in each of the last ten years, oldest first
    pub level_hist: Vec<f64>,
    pub month: Month,
    pub now: YearSums,
    /// last year's pay base, and the last few years' (oldest first), for the
    /// growth the budget reckons on
    pub base_last: f64,
    pub base_hist: Vec<f64>,
    /// what the news will say of the year's acts and cuts, as they come into
    /// force the next January (`announce`): weight, title and text
    pub news: Vec<(f64, String, String)>,
    pub years: Vec<PurseYear>,
    /// the seat and the university (docs/rules/state.md, "The university")
    pub uni: crate::university::UniState,
    /// what the state taxes in force (0 pay, 1 rent) and the rate on rent in
    /// force (docs/rules/state.md, "The rate on rent"), and the parish's relief
    /// in force (1) or not (0), each set as the year closes
    pub tax: f64,
    pub rent_rate: f64,
    pub relief: f64,
    /// each town's land rent so far this month, as `econ::pay_rent` paid it out;
    /// taken and emptied by `month`
    pub rent_town: Vec<f64>,
}

fn on(P: &Params) -> bool {
    P.state.enabled
}

/// Whether anything is paid or taken this year.
fn acting(st: &State) -> bool {
    st.purse.rate > 0.0 || st.purse.school_level > 0.0 || st.purse.pension_share > 0.0 || st.purse.treasury != 0.0
}

/// The share of the people of one five-year group `g` aged `from` or more.
pub fn above(g: usize, from: f64) -> f64 {
    let lo = 5.0 * g as f64;
    if g + 1 == crate::ages::GROUPS {
        return if from <= lo { 1.0 } else { ((lo + 5.0 - from) / 5.0).clamp(0.0, 1.0) };
    }
    ((lo + 5.0 - from) / 5.0).clamp(0.0, 1.0)
}

/// Pupils in a row of the ages at `level` years of school from five: each age
/// from five on is at school as far as the level reaches it.
pub fn pupils(row: &[f64; crate::ages::GROUPS], level: f64) -> f64 {
    let mut n = 0.0;
    for a in 5..20 {
        let at = (level - (a as f64 - SCHOOL_FROM)).clamp(0.0, 1.0);
        if at > 0.0 {
            n += at * row[a / 5] / 5.0;
        }
    }
    n
}

/// People in a row aged `age` or more.
pub fn over(row: &[f64; crate::ages::GROUPS], age: f64) -> f64 {
    (0..crate::ages::GROUPS).map(|g| row[g] * above(g, age)).sum()
}

/// The years of school the treasury paid for the cohort turning fifteen this
/// year, from what it paid at each age from five (`ages::year` takes the more
/// of this and what its families bought). Nothing while the purse is off or
/// has paid for none.
pub fn cohort_years(st: &State) -> f64 {
    let h = &st.purse.level_hist;
    if h.is_empty() {
        return 0.0;
    }
    // h holds the last ten years, this year last; the cohort was 14 this year,
    // 13 the year before, and five nine years ago
    let n = h.len();
    let mut years = 0.0;
    for a in 5..15usize {
        let back = 14 - a;
        let level = if back < n { h[n - 1 - back] } else { 0.0 };
        years += (level - (a as f64 - SCHOOL_FROM)).clamp(0.0, 1.0);
    }
    // the years past fifteen at this year's level
    years + (h[n - 1] - 10.0).max(0.0)
}

/// The teachers are not for hire: each town's teachers this month are taken out
/// of its hands before the wage is sought (`econ::step_month`, after the
/// navvies and the menders), at most `TEACHERS_MOST` of them.
pub fn take_teachers(st: &mut State, P: &Params, supply: &mut [f64]) {
    if !on(P) {
        return;
    }
    if st.purse.teachers_want.is_empty() {
        st.purse.teachers.iter_mut().for_each(|v| *v = 0.0);
        return;
    }
    let T = supply.len();
    st.purse.teachers.resize(T, 0.0);
    for t in 0..T {
        let want = st.purse.teachers_want.get(t).copied().unwrap_or(0.0);
        let most = (TEACHERS_MOST * supply[t]).max(0.0);
        let hands = want.min(most).max(0.0);
        #[cfg(feature = "caps-count")]
        if want > 0.0 {
            crate::caps!(TeacherCap, t, supply[t], want, hands);
        }
        supply[t] -= hands;
        st.purse.teachers[t] = hands;
    }
}

/// The teachers are at work (`econ::step_month`, beside the navvies); and the
/// month's hands, for the teachers' share.
pub fn count_teachers(st: &mut State, P: &Params, employment: &mut [f64]) {
    if !on(P) {
        return;
    }
    for (e, n) in employment.iter_mut().zip(&st.purse.teachers) {
        *e += n;
    }
    // and the university's staff (docs/rules/state.md, "The university")
    crate::university::count_staff(st, P, employment);
    st.purse.now.hands += employment.iter().sum::<f64>();
}

/// The month's flows (`econ::step_month`, once the books have taken the month's
/// incomes and before the purses are credited): the teachers paid at the
/// town's wage, the rate taken on all pay with theirs, the pensions paid; each
/// a transfer between the treasury and the town's households' income `hh_inc`.
/// `pay` is each town's pay as it was banked, before the dividends.
pub fn month(st: &mut State, P: &Params, w: &[f64], pay: &[f64], hh_inc: &mut [f64]) {
    if !on(P) {
        return;
    }
    let T = hh_inc.len();
    let p = &mut st.purse;
    if p.now.town_before.len() != T {
        p.now.town_before.resize(T, 0.0);
        p.now.town_net.resize(T, 0.0);
    }
    p.teachers.resize(T, 0.0);
    // what pay was banked, before anything of the state's: the base of next
    // year's budget, whatever this year's rate
    let mut m = Month::default();
    let teach: Vec<f64> = (0..T).map(|t| p.teachers[t] * w[t].max(0.0)).collect();
    // the university's staff, paid as the teachers are (nothing while it is off)
    let uni = crate::university::staff_pay(st, P, w);
    let p = &mut st.purse;
    let pens: Vec<f64> = (0..T)
        .map(|t| {
            let n = p.pensioners.get(t).copied().unwrap_or(0.0);
            if p.pension_share > 0.0 && n > 0.0 { n * p.pension_share * p.cut * w[t].max(0.0) } else { 0.0 }
        })
        .collect();
    let base: Vec<f64> = (0..T).map(|t| if uni[t] != 0.0 { pay[t].max(0.0) + teach[t] + uni[t] } else { pay[t].max(0.0) + teach[t] }).collect();
    let tax: Vec<f64> = base.iter().map(|b| p.rate * b).collect();
    // the rate on rent (docs/rules/state.md, "The rate on rent"): the year's rate
    // taken of each town's rent of the month above nothing, as the rent went, the
    // owners' part out of their income and the part paid by head out of the fund
    let part = P.rent_part();
    let (mut rent_all, mut rent_owners) = (0.0, 0.0);
    if p.rent_rate > 0.0 {
        for t in 0..T.min(p.rent_town.len()) {
            let r = p.rent_town[t];
            if !(r > 0.0) || !st.town_active[t] {
                continue;
            }
            let x = p.rent_rate * r;
            let by_head = part * x;
            st.lord_income[t] -= x - by_head;
            st.fund_cash -= by_head;
            rent_all += x;
            rent_owners += x - by_head;
        }
    }
    m.rent_tax = rent_all;
    m.rent_tax_owners = rent_owners;
    let (all_teach, all_pens, all_tax): (f64, f64, f64) = (teach.iter().sum(), pens.iter().sum(), tax.iter().sum());
    let all_tax = if rent_all != 0.0 { all_tax + rent_all } else { all_tax };
    let all_uni: f64 = uni.iter().sum();
    let all_teach = if all_uni != 0.0 { all_teach + all_uni } else { all_teach };
    // no debt: the treasury pays what it holds, the teachers first
    let cash = p.treasury + all_tax;
    let (kt, kp) = if all_teach + all_pens <= cash {
        (1.0, 1.0)
    } else if all_teach <= cash {
        (1.0, if all_pens > 0.0 { ((cash - all_teach) / all_pens).clamp(0.0, 1.0) } else { 1.0 })
    } else {
        (if all_teach > 0.0 { (cash / all_teach).clamp(0.0, 1.0) } else { 1.0 }, 0.0)
    };
    if kt < 1.0 || kp < 1.0 {
        p.now.short_months += 1;
    }
    for t in 0..T {
        p.now.town_before[t] += hh_inc[t];
        let net = if uni[t] != 0.0 { kt * (teach[t] + uni[t]) - tax[t] + kp * pens[t] } else { kt * teach[t] - tax[t] + kp * pens[t] };
        // (nothing is added where nothing flows, so a purse with nothing in it
        // leaves every income as it was, to the bit)
        if net != 0.0 {
            p.now.town_net[t] += net;
            hh_inc[t] += net;
        }
        m.schools += kt * teach[t];
        m.university += kt * uni[t];
        m.pensions += kp * pens[t];
        m.tax += tax[t];
        m.base += base[t];
        m.teachers += p.teachers[t];
        m.pensioners += p.pensioners.get(t).copied().unwrap_or(0.0);
    }
    if !(m.pensions > 0.0) {
        m.pensioners = 0.0;
    }
    p.treasury += m.tax + m.rent_tax - m.schools - m.pensions - m.university;
    if p.treasury < 0.0 && p.treasury > -1e-9 * cash.abs().max(1.0) {
        p.treasury = 0.0;
    }
    let s = &mut p.now;
    s.tax += m.tax;
    s.schools += m.schools;
    s.pensions += m.pensions;
    s.base += m.base;
    s.base_schools += all_teach;
    s.university += m.university;
    s.rent_tax += m.rent_tax;
    s.rent_tax_owners += m.rent_tax_owners;
    s.teachers += m.teachers;
    s.teachers_want += p.teachers_want.iter().sum::<f64>();
    s.pensioners += m.pensioners;
    s.pupils += p.pupils.iter().sum::<f64>();
    s.months += 1;
    p.month = m;
    let paid = st.purse.month.university;
    crate::university::note_month(st, P, paid);
    // accounts (docs/rules/accounts.md): the teachers' pay among the wage bill
    // and the state's buying, the pensions and the tax among the transfers
    let (sch, pen, tx) = (st.purse.month.schools, st.purse.month.pensions, st.purse.month.tax);
    let sch = if paid != 0.0 { sch + paid } else { sch };
    crate::accounts::note_state(st, sch, pen, tx);
    let (rt, ro) = (st.purse.month.rent_tax, st.purse.month.rent_tax_owners);
    if rt != 0.0 {
        crate::accounts::note_rent_flows(st, [ro, rt - ro], [0.0; 2]);
    }
}

/// Each town's rent as `econ::pay_rent` pays it out, summed over the month
/// (`purse::rents` takes it).
pub fn note_rent(st: &mut State, P: &Params, amount: &[f64]) {
    if !on(P) {
        return;
    }
    let r = &mut st.purse.rent_town;
    if r.len() < amount.len() {
        r.resize(amount.len(), 0.0);
    }
    for (x, a) in r.iter_mut().zip(amount) {
        *x += a;
    }
}

/// What a ration costs in each town at the prices its households will meet
/// next month: the food that gives a ration for least (nothing where no food
/// has a price).
fn ration_prices(st: &State, C: &Content) -> Vec<f64> {
    let offered = crate::prices::offered(st);
    let ration = C.subsistence[0];
    (0..offered.rows)
        .map(|t| {
            let least = C.servers[0]
                .iter()
                .filter(|&&(_, prop)| prop > 0.0)
                .map(|&(g, prop)| offered[(t, g)] * ration / prop)
                .filter(|v| v.is_finite() && *v >= 0.0)
                .fold(f64::INFINITY, f64::min);
            if least.is_finite() { least } else { 0.0 }
        })
        .collect()
}

/// The month's rates on the land's rent, after the month (`sim::run_month`,
/// once the economy's month is played and before the money is checked):
///
/// - **the rate on rent** (docs/rules/state.md, "The rate on rent"): the year's
///   rate, taken of each town's rent above nothing, into the treasury;
/// - **the poor rate** (docs/rules/relief.md): where the parish's relief is in
///   force, each town whose workers ate short of a full ration is given what
///   they lacked to buy it at the next month's prices, out of a rate on that
///   town's rent, as far as what the rate on rent leaves of the rent bears it.
///
/// Both fall on the rent where it went: the owners' part out of the owners'
/// purse, the part paid by head out of the common fund. The relief goes into
/// the workers' purse and counts as the month's income, as a pension does. And
/// everybody's floors and a respectable living for everybody this month, for
/// coverage.
pub fn rents(st: &mut State, C: &Content, P: &Params) {
    if !on(P) {
        return;
    }
    let rent = std::mem::take(&mut st.purse.rent_town);
    let T = st.T_max.min(st.hh_cash.len()).min(st.lord_cash.len());
    let part = P.rent_part();
    let floors: f64 = (0..T).filter(|&t| st.town_active[t]).map(|t| st.subcost.get(t).copied().unwrap_or(0.0) * st.pop[t]).sum();
    let living = crate::basket::respectable_living(st, C, P);
    let short = std::mem::take(&mut st.engel.meals.month.hands_short);
    let price = if short.iter().any(|&x| x > 0.0) { ration_prices(st, C) } else { Vec::new() };
    let (rate, relieve) = (st.purse.rent_rate, st.purse.relief > 0.0);
    let mut m = Month::default();
    let mut relief_fund = 0.0;
    for t in 0..T {
        let r = rent.get(t).copied().unwrap_or(0.0);
        if !(r > 0.0) || !st.town_active[t] {
            continue;
        }
        m.rent += r;
        // (the rate on rent was taken in the month, `month`)
        let tax = rate * r;
        let lack = short.get(t).copied().unwrap_or(0.0) * price.get(t).copied().unwrap_or(0.0);
        // the parish's rate bears what the rate on rent leaves of the rent, and no more
        let want = lack.min(r - tax).max(0.0);
        let relief = if relieve { want } else { 0.0 };
        m.relief_want += want;
        if relief > 0.0 {
            let fund = part * relief;
            let owners = relief - fund;
            st.lord_cash[t] -= owners;
            st.lord_income_prev[t] -= owners;
            st.fund_cash -= fund;
            st.hh_cash[t] += relief;
            st.hh_income_prev[t] += relief;
            m.relief += relief;
            m.relief_owners += owners;
            relief_fund += fund;
        }
    }
    if m.relief != 0.0 {
        crate::accounts::note_rent_flows(st, [0.0; 2], [m.relief_owners, relief_fund]);
    }
    let p = &mut st.purse;
    let s = &mut p.now;
    s.rent += m.rent;
    s.relief += m.relief;
    s.relief_owners += m.relief_owners;
    s.relief_want += m.relief_want;
    s.floors += floors;
    s.living += living;
    if m.relief > 0.0 {
        s.relief_months += 1;
    }
    p.month.rent = m.rent;
    (p.month.relief, p.month.relief_owners, p.month.relief_want) = (m.relief, m.relief_owners, m.relief_want);
}

/// Coverage and the rent over everybody's floors in a closed year, as (place
/// in the series registry, the year's figure), for the viewer
/// (`live::LiveYear::year_series`).
pub fn year_series(st: &State, year: i64) -> Vec<(usize, f64)> {
    let Some(y) = st.purse.years.iter().rev().find(|y| y.year == year) else { return Vec::new() };
    [("state_coverage", y.coverage), ("state_rent_over_floors", y.over_floors)]
        .into_iter()
        .filter_map(|(name, v)| st.series.index.get(name).map(|&s| (s, v)))
        .collect()
}

/// What the state bought this month (the teachers, and the university's staff
/// and rooms), for the observer's output.
pub fn month_buying(st: &State) -> f64 {
    let u = st.purse.month.university + st.purse.uni.month_rooms;
    if u != 0.0 { st.purse.month.schools + u } else { st.purse.month.schools }
}

/// The purse's series, after the others: the rate on pay, tax, schools and
/// pensions over the month's income, the treasury in months of its spending,
/// the teachers and the pensioners.
pub fn add_series(reg: &mut Series, P: &Params, n_months: usize) {
    if !on(P) {
        return;
    }
    reg.add("state_rate", "The rate on pay", "state", "share", n_months);
    reg.add("state_tax_share", "Tax over income", "state", "share", n_months);
    reg.add("state_schools_share", "Schools over income", "state", "share", n_months);
    reg.add("state_pensions_share", "Pensions over income", "state", "share", n_months);
    reg.add("state_months_held", "The treasury, in months of its spending", "state", "months", n_months);
    reg.add("state_teachers", "Teachers", "state", "hands", n_months);
    reg.add("state_pensioners", "Pensioners", "state", "people", n_months);
    reg.add("state_university_share", "The university over income", "state", "share", n_months);
    reg.add("state_students", "Students at the university", "state", "people", n_months);
    reg.add("state_rent_rate", "The rate on rent", "state", "share", n_months);
    reg.add("state_relief_share", "Poor relief over income", "state", "share", n_months);
    // coverage (docs/rules/gauges.md, "Coverage"): the year's figure in its twelve
    // months, written as the year closes, as the gauges' are
    reg.add("state_coverage", "Coverage: rent over a respectable living for everybody", "distribution", "share", n_months);
    reg.add("state_rent_over_floors", "Rent over everybody's floors", "distribution", "share", n_months);
}

/// The month's figures (`observer::record_month`), with `gdp` the month's output.
pub fn record_month(st: &State, P: &Params, s: &mut Series, t: usize, gdp: f64) {
    if !on(P) {
        return;
    }
    let p = &st.purse;
    let m = &p.month;
    let share = |x: f64| if x != 0.0 && gdp > 0.0 { x / gdp } else { 0.0 };
    s.set("state_rate", t, p.rate);
    s.set("state_tax_share", t, share(m.tax));
    s.set("state_schools_share", t, share(m.schools));
    s.set("state_pensions_share", t, share(m.pensions));
    let spend = m.schools + m.pensions + m.university + p.uni.month_rooms;
    s.set("state_months_held", t, if spend > 0.0 { p.treasury / spend } else { 0.0 });
    s.set("state_teachers", t, m.teachers);
    s.set("state_pensioners", t, m.pensioners);
    s.set("state_university_share", t, share(m.university + p.uni.month_rooms));
    s.set("state_students", t, p.uni.students.iter().sum());
    s.set("state_rent_rate", t, p.rent_rate);
    s.set("state_relief_share", t, share(m.relief));
}

/// The island's people's share in towns, its share over 64 and its baskets a
/// head, as the year closes.
fn island_now(st: &State) -> (f64, f64, f64) {
    let (mut pop, mut urban, mut y) = (0.0, 0.0, 0.0);
    for t in 0..st.T_max {
        if st.town_active[t] {
            pop += st.pop[t];
            urban += st.urban_pop[t];
            y += st.pop[t] * st.y_ratio.get(t).copied().unwrap_or(0.0);
        }
    }
    let old = st.ages.years.last().map_or(0.0, |a| a.over64);
    if pop > 0.0 { (urban / pop, old, y / pop) } else { (0.0, old, 0.0) }
}

/// At a year's end (`sim::end_year`, after the ages close): the year put away,
/// the book read, next year's laws and their reach, each town's pupils,
/// teachers and pensioners, and the rate that balances next year's budget.
pub fn close_year(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !on(P) {
        return;
    }
    let T = st.T_max;
    let sp = &P.state;
    if st.purse.years.is_empty() && st.purse.cut == 0.0 {
        st.purse.cut = 1.0;
    }
    // ---- the year put away
    let sums = std::mem::take(&mut st.purse.now);
    let n = sums.months.max(1) as f64;
    let income = st.series.index.get("gdp_nom").map_or(f64::NAN, |&s| {
        let first = ((year - C.start_year) * 12).max(0) as usize;
        st.series.data[s].iter().skip(first).take(12).sum::<f64>()
    });
    // (and the university's staff and rooms)
    let uni_year = sums.university + st.purse.uni.sum_rooms;
    let spend = sums.schools + sums.pensions + uni_year;
    // (and the state's road-making, docs/rules/highways.md; nothing while it is off)
    let works_year = crate::highways::paid_in(st, year);
    let spend = if works_year != 0.0 { spend + works_year } else { spend };
    let halves = |key: &dyn Fn(usize) -> f64| -> (f64, f64) {
        // towns ranked by `key`, split where half the people are reached
        let mut ts: Vec<usize> = (0..T).filter(|&t| st.town_active[t] && st.pop[t] > 0.0 && t < sums.town_before.len()).collect();
        ts.sort_by(|&a, &b| key(b).total_cmp(&key(a)).then(a.cmp(&b)));
        let all: f64 = ts.iter().map(|&t| st.pop[t]).sum();
        let (mut seen, mut hi, mut lo) = (0.0, (0.0, 0.0), (0.0, 0.0));
        for &t in &ts {
            let side = if seen < 0.5 * all { &mut hi } else { &mut lo };
            side.0 += sums.town_net[t];
            side.1 += sums.town_before[t];
            seen += st.pop[t];
        }
        let r = |x: (f64, f64)| if x.1 > 0.0 { x.0 / x.1 } else { f64::NAN };
        (r(hi), r(lo))
    };
    let share_of = |t: usize, f: &dyn Fn(&[f64; crate::ages::GROUPS]) -> f64| -> f64 {
        st.ages.row(t).map_or(0.0, |r| {
            let all: f64 = r.iter().sum();
            if all > 0.0 { f(&r) / all } else { 0.0 }
        })
    };
    let (old_many, old_few) = halves(&|t| share_of(t, &|r| over(r, 65.0)));
    let (pupils_many, pupils_few) = halves(&|t| share_of(t, &|r| r[1] + r[2]));
    // the hands of the works that make services, against all at work, in December
    let services_share = match C.good_index.get("services") {
        Some(&g) => {
            let hands: f64 = (0..st.F_count).filter(|&f| st.f_alive[f] && C.method_makes(st.method(f), g)).map(|f| st.f_labor[f]).sum();
            let all: f64 = st.month_stats.employment.iter().sum();
            if all > 0.0 { hands / all } else { f64::NAN }
        }
        None => f64::NAN,
    };
    let p = &st.purse;
    let row = PurseYear {
        year,
        rate: p.rate,
        tax: sums.tax,
        schools: sums.schools,
        pensions: sums.pensions,
        base: sums.base,
        treasury: p.treasury,
        months_held: if spend > 0.0 { p.treasury / (spend / n) } else { 0.0 },
        income,
        teachers: sums.teachers / n,
        teachers_want: sums.teachers_want / n,
        hands: sums.hands / n,
        pensioners: sums.pensioners / n,
        pupils: sums.pupils / n,
        school_law: p.school_law,
        school_level: p.school_level,
        pension_age: p.pension_age,
        pension_share: p.pension_share,
        cut: p.cut,
        short_months: sums.short_months,
        net_old_many: old_many,
        net_old_few: old_few,
        net_pupils_many: pupils_many,
        net_pupils_few: pupils_few,
        services_share,
        university: uni_year,
        rent_rate: p.rent_rate,
        rent_tax: sums.rent_tax,
        rent_tax_owners: sums.rent_tax_owners,
        rent: sums.rent,
        coverage: if sums.living > 0.0 { sums.rent / sums.living } else { f64::NAN },
        over_floors: if sums.floors > 0.0 { sums.rent / sums.floors } else { f64::NAN },
        relief_law: p.relief,
        relief: sums.relief,
        relief_owners: sums.relief_owners,
        relief_want: sums.relief_want,
        relief_months: sums.relief_months,
    };
    // coverage and the rent over the floors, the year's figures in its twelve months
    for (name, v) in [("state_coverage", row.coverage), ("state_rent_over_floors", row.over_floors)] {
        if let Some(&k) = st.series.index.get(name) {
            let k0 = ((year - C.start_year).max(0) as usize) * 12;
            for d in st.series.data[k].iter_mut().skip(k0).take(12) {
                *d = v;
            }
        }
    }
    st.purse.years.push(row);
    // laws by voice (docs/rules/voice.md): the laws left to Automatic weighed on the
    // year just put away, before the laws are read; nothing while laws come by the book
    let mut voiced = Vec::new();
    crate::voice::weigh(st, P, year, &mut voiced);
    st.purse.news.extend(voiced);
    let voice = crate::voice::on(P);
    let base_now = sums.base - sums.base_schools;
    st.purse.base_last = base_now;
    st.purse.base_hist.push(base_now);
    if st.purse.base_hist.len() > GROWTH_YEARS + 1 {
        st.purse.base_hist.remove(0);
    }
    // what this year's programmes cost a month at December's wages, as they
    // were paid (cut and all): next year's are set against it, so that the
    // season's wage and the year's noise cancel
    let wages: Vec<f64> = (0..T).map(|t| st.wage.get(t).copied().unwrap_or(0.0).max(0.0)).collect();
    let wage = |t: usize| wages[t];
    let cost_now: f64 = {
        let p = &st.purse;
        (0..T)
            .map(|t| {
                let teach = p.teachers_want.get(t).copied().unwrap_or(0.0);
                let pens = p.pensioners.get(t).copied().unwrap_or(0.0) * p.pension_share * p.cut;
                (teach + pens) * wage(t)
            })
            .sum()
    };

    // ---- the book: the acts met this year
    // the default's: on the island's facts, from `book_from`
    let now = (sp.book == Book::Default && year >= sp.book_from && !voice).then(|| island_now(st));
    let p = &mut st.purse;
    if let Some((towns, old, baskets)) = now {
        let mut said: Vec<(String, String)> = Vec::new();
        if p.schools_step == 0 && towns > book::SCHOOLS_TOWNS
            || (1..3).contains(&p.schools_step) && year >= p.schools_year + book::GENERATION
        {
            let y = book::SCHOOL_STEPS[p.schools_step];
            p.schools_step += 1;
            p.schools_year = year;
            p.acts.push(Act { year, what: "schools".into(), at: y, share: 0.0 });
            said.push((
                format!("A schools act: {y} years of school for every child"),
                if p.schools_step == 1 {
                    format!("With {:.0} in a hundred of the region's people in its towns, the treasury is to pay for every child's schooling from five, {y} years of it, a teacher to fourteen pupils, out of a rate on pay. The schools are to grow to it as fast as a trade can.", 100.0 * towns)
                } else {
                    format!("A generation after the last schools act, the years of school the treasury pays for every child are raised to {y}.")
                },
            ));
        }
        if p.pension_step == 0 && old > book::PENSION_OLD {
            p.pension_step = 1;
            let (age, share) = book::PENSION_FIRST;
            p.acts.push(Act { year, what: "pension".into(), at: age, share });
            said.push((
                format!("A pension at {age}"),
                format!("With {:.1} in a hundred of the people over 64, everyone of {age} or more is to be paid {:.0} in a hundred of their town's wage out of the treasury.", 100.0 * old, 100.0 * share),
            ));
        }
        if p.pension_step == 1 && baskets > book::PENSION_RICH {
            p.pension_step = 2;
            let (age, share) = book::PENSION_LATER;
            p.acts.push(Act { year, what: "pension".into(), at: age, share });
            said.push((
                format!("The pension paid from {age}"),
                format!("The region's households spend {baskets:.1} baskets a head: the pension is paid from {age}, at a quarter of the town's wage."),
            ));
        }
        for (title, text) in said {
            p.news.push((0.7, title, text));
        }
    }
    // the laws: the book's (or the voice's), or a chip's from the year it is set
    let book_years = if p.schools_step > 0 { book::SCHOOL_STEPS[p.schools_step - 1] } else { 0.0 };
    let (book_age, book_share) = match p.pension_step {
        0 => (0.0, 0.0),
        1 => book::PENSION_FIRST,
        _ => book::PENSION_LATER,
    };
    let (book_years, book_age, book_share) = if voice {
        let share = crate::voice::answer(st, "state.pension_share");
        (crate::voice::answer(st, "state.school_years"), if share > 0.0 { crate::voice::answer(st, "state.pension_age") } else { 0.0 }, share)
    } else {
        (book_years, book_age, book_share)
    };
    // what the state taxes and the parish's relief: a chip's, or Automatic's (the book's
    // pay and nobody, or the voice's)
    let auto = |name: &str| if voice { crate::voice::answer(st, name) } else { 0.0 };
    let (tax_law, relief_law) = (if sp.tax >= 0.0 { sp.tax } else { auto("state.tax") }, if sp.relief >= 0.0 { sp.relief } else { auto("state.relief") });
    let p = &mut st.purse;
    p.school_law = if sp.school_years >= 0.0 { sp.school_years } else { book_years };
    p.pension_age = if sp.pension_age >= 0.0 { sp.pension_age } else { book_age };
    p.pension_share = if sp.pension_share >= 0.0 { sp.pension_share } else { book_share };
    if p.pension_age <= 0.0 && p.pension_share > 0.0 {
        // a share by hand with no age from the book: the book's first age
        p.pension_age = book::PENSION_FIRST.0;
    }
    // the programme grows toward its law by what a trade may add in a year
    let step = sp.year_room * p.school_law;
    #[cfg(feature = "caps-count")]
    if p.school_law > 0.0 {
        crate::caps!(SchoolPace, 0, 1.0, p.school_law, p.school_law.min(p.school_level + step));
    }
    p.school_level = if p.school_level < p.school_law { (p.school_level + step).min(p.school_law) } else { p.school_law };

    // ---- next year's pupils, teachers and pensioners, town by town
    p.pupils.resize(T, 0.0);
    p.pensioners.resize(T, 0.0);
    p.teachers_want.resize(T, 0.0);
    for t in 0..T {
        let row = if st.town_active[t] { st.ages.row(t) } else { None };
        let (pu, pe) = match row {
            Some(r) => (pupils(&r, p.school_level), if p.pension_share > 0.0 { over(&r, p.pension_age) } else { 0.0 }),
            None => (0.0, 0.0),
        };
        p.pupils[t] = pu;
        p.pensioners[t] = pe;
    }

    // ---- the seat, and the university (docs/rules/state.md, "The university"):
    // the year put away, its foundings, the year's students moved, next year's staff
    crate::university::choose_seat(st, year);
    // highways (docs/rules/highways.md): what the works in hand will want next year
    let works_next = crate::highways::spend_next(st);
    let mut uni_news = Vec::new();
    let uc = crate::university::close_year(st, C, P, year, &mut uni_news);
    let p = &mut st.purse;
    p.news.extend(uni_news);

    // ---- the budget: next year's rate, so that its revenue covers the
    // programmes and brings the treasury to `reserve_months` of its spending
    // pay grows as it has grown over the last `GROWTH_YEARS` (a single year's
    // growth runs back the next)
    let h = &p.base_hist;
    let g = match (h.first(), h.last()) {
        (Some(&a), Some(&z)) if h.len() > 1 && a > 0.0 && z > 0.0 => {
            let grown = m::powf(z / a, 1.0 / (h.len() - 1) as f64) - 1.0;
            crate::caps!(PayGrowth, 0, 1.0, 1.0 + grown, 1.0 + grown.clamp(-0.05, 0.1));
            grown.clamp(-0.05, 0.1)
        }
        _ => 0.0,
    };
    // next year's programmes at December's wages, at their whole law
    let teach_dec: f64 = (0..T).map(|t| p.pupils[t] * sp.school_hands * wage(t)).sum();
    // (and the university's staff, as the teachers; nothing while it has none)
    let teach_dec = if uc.staff_next != 0.0 { teach_dec + uc.staff_next } else { teach_dec };
    let cost_now = if uc.staff_now != 0.0 { cost_now + uc.staff_now } else { cost_now };
    let pens_dec: f64 = (0..T).map(|t| p.pensioners[t] * p.pension_share * wage(t)).sum();
    // scaled to what this year's cost at December's wages was really paid over the
    // year; the first year of a programme has nothing to scale on, and takes twelve
    // months at December's wages
    let spent_now = sums.schools + sums.pensions;
    let spent_now = if uc.paid != 0.0 { spent_now + uc.paid } else { spent_now };
    let scale = if cost_now > 0.0 && spent_now > 0.0 { spent_now / cost_now } else { 12.0 };
    let teach_next = teach_dec * scale * (1.0 + g);
    let spend_next = (teach_dec + pens_dec) * scale * (1.0 + g);
    // the university's rooms, ordered at December's prices
    let spend_next = if uc.rooms_next != 0.0 { spend_next + uc.rooms_next * (1.0 + g) } else { spend_next };
    // and the state's road-making in hand, at December's prices
    let spend_next = if works_next != 0.0 { spend_next + works_next * (1.0 + g) } else { spend_next };
    let base_next = base_now * (1.0 + g) + teach_next;
    let keep = sp.reserve_months / 12.0;
    // what the state taxes (docs/rules/state.md, "The rate on rent"): under rent,
    // the land's rent bears what it can at a rate up to all of it, grown as pay
    // grows, and pay the rest
    let rent_room = if tax_law >= 1.0 { sums.rent.max(0.0) * (1.0 + g) } else { 0.0 };
    let (mut rate, mut cut, mut rent_rate) = (0.0, 1.0, 0.0);
    if spend_next > 0.0 && base_next > 0.0 {
        let need = spend_next * (1.0 + keep) - p.treasury;
        let on_rent = need.clamp(0.0, rent_room);
        if rent_room > 0.0 {
            rent_rate = on_rent / rent_room;
        }
        rate = (need - on_rent) / base_next;
        crate::caps!(RateCap, 0, 1.0, rate, rate.min(sp.rate_cap));
        if rate > sp.rate_cap {
            // the programmes cut in proportion, so that the cap covers them and the reserve
            cut = ((sp.rate_cap * base_next + rent_room + p.treasury) / (spend_next * (1.0 + keep))).clamp(0.0, 1.0);
            rate = sp.rate_cap;
            p.news.push((
                0.8,
                "The programmes are cut".to_string(),
                format!(
                    "Paying for the schools and pensions in full would want a rate of {:.0} in a hundred on pay, more than the {:.0} the treasury may take. Every programme is cut to {:.0} in a hundred of its law for the coming year.",
                    100.0 * (spend_next * (1.0 + keep) - rent_room - p.treasury) / base_next,
                    100.0 * sp.rate_cap,
                    100.0 * cut
                ),
            ));
        }
        rate = rate.max(0.0);
    }
    p.rate = rate;
    p.cut = cut;
    p.rent_rate = rent_rate;
    p.tax = if tax_law >= 1.0 { 1.0 } else { 0.0 };
    // the parish's relief, as the law stands at the year's close (docs/rules/relief.md)
    p.relief = if relief_law >= 1.0 { 1.0 } else { 0.0 };
    for t in 0..T {
        p.teachers_want[t] = p.pupils[t] * sp.school_hands * cut;
    }
    // the years of school paid this coming year, for the cohorts at school
    if p.school_level > 0.0 || !p.level_hist.is_empty() {
        p.level_hist.push(p.school_level * cut);
        if p.level_hist.len() > 10 {
            p.level_hist.remove(0);
        }
    }
    if !acting(st) {
        st.purse.teachers_want.clear();
    }
}

/// The news of last year's acts and cuts, in January as they come into force
/// (`sim::run_month`, in a year's first month), so that a year's news is what
/// was done in it whether or not the run goes on: an act met at the end of 1900
/// is news in January 1901, and a run that ends in 1900 has none of it.
pub fn announce(st: &mut State, P: &Params, year: i64, events: &mut Vec<Event>) {
    if !on(P) || st.purse.news.is_empty() {
        return;
    }
    for (weight, title, text) in std::mem::take(&mut st.purse.news) {
        events.push(Event::new(year as f64 + 0.02, "state", weight, title, text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pupils_and_pensioners_are_counted_by_age() {
        let row = [10.0; crate::ages::GROUPS];
        // six years from five: ages 5 to 10, two a year of each group's ten
        assert!((pupils(&row, 6.0) - 12.0).abs() < 1e-12);
        assert!((pupils(&row, 0.0)).abs() < 1e-12);
        // eleven years reach 15
        assert!((pupils(&row, 11.0) - 22.0).abs() < 1e-12);
        // 70 and over: 70-74, 75-79 and 80+
        assert!((over(&row, 70.0) - 30.0).abs() < 1e-12);
        assert!((over(&row, 67.5) - 35.0).abs() < 1e-12);
    }

    #[test]
    fn a_cohort_is_given_the_years_paid_while_it_was_at_school() {
        let mut st = State::default();
        assert_eq!(cohort_years(&st), 0.0);
        st.purse.level_hist = vec![6.0; 10];
        assert!((cohort_years(&st) - 6.0).abs() < 1e-12);
        // a law of six two years ago: the cohort was 12 then, past six years from five
        st.purse.level_hist = vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 6.0, 6.0];
        assert!(cohort_years(&st).abs() < 1e-12);
        st.purse.level_hist = vec![11.0; 10];
        assert!((cohort_years(&st) - 11.0).abs() < 1e-12);
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Month { tax, schools, pensions, teachers, pensioners, base, university, rent, rent_tax, rent_tax_owners, relief, relief_owners, relief_want });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(YearSums { tax, schools, pensions, base, base_schools, university, teachers, teachers_want, pensioners, pupils, hands, months, short_months, town_before, town_net, rent, rent_tax, rent_tax_owners, relief, relief_owners, relief_want, floors, living, relief_months });
