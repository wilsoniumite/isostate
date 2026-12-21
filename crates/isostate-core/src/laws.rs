//! The laws: the questions a region has settled, the answer in force, who
//! put it there, and for each other answer who would have paid and who would
//! have got, read from last year's books. `docs/rules/laws.md` is the account;
//! `docs/designs/politics.md`, pieces 1 and 2, the design.
//!
//! - **The laws** are the rules of `rulebook::LAWS`: who receives the land's
//!   rent (`rent_by_head`, read in `econ::pay_rent`), and the state's school,
//!   pension and university (`purse`, `university`). An edit sets each, as it
//!   sets any rule.
//! - **Who changed it.** The year a law last changed and whether the book of
//!   acts (`purse::Act`, with the condition it met and its numbers as they
//!   stood) or an edit in the game's list of orders put it there.
//! - **Who pays and who gets** (a [`Sheet`] for each answer not in force):
//!   last year's books read as if that answer had been in force, the flows
//!   moved at last year's wages and numbers and nothing played again. The
//!   groups are the workers (the town's households) and the owners (the
//!   landlords, `lord_share` of the people); the treasury stands between.
//!   The lines of a sheet add up to nothing. What workers would no longer
//!   earn (children at school, the old on a pension, students) is no one's
//!   gain, and stands apart from the lines.
//!
//! It reads; it changes nothing. It is worked out on the game's thread when
//! the view asks for the rules (`live::Cmd::Rules`), from what a game keeps
//! already: the books' last year, the people by age, the purse and the record.
//! A game saved before it opens and plays the same.

use crate::ages::GROUPS;
use crate::params::Params;
use crate::purse::{self, book};
use crate::rulebook::{FIGURES, LAWS};
use crate::save::Given;
use crate::sim::Sim;
use crate::state::State;

/// A side in a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Workers,
    Owners,
    Treasury,
}

impl Who {
    pub fn word(self) -> &'static str {
        match self {
            Who::Workers => "Workers",
            Who::Owners => "Owners",
            Who::Treasury => "Treasury",
        }
    }
}

/// One flow of a sheet: what one side would have got (above nothing) or paid
/// (below) in the year, in money.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub who: Who,
    /// the flow, a term: "Rate on pay", "Land rent"
    pub what: &'static str,
    pub total: f64,
}

/// Last year's books read as if one answer had been in force.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// the year whose books are read
    pub year: i64,
    /// the flows between the sides; they add up to nothing
    pub lines: Vec<Line>,
    /// wages the workers would have earned and no longer would (below nothing:
    /// wages earned again), which no side gets; and what they are
    pub given_up: f64,
    pub given_up_what: &'static str,
    /// the people of each group: workers, owners
    pub people: [f64; 2],
    /// each group's income in the year: the workers' pay, dividends, the fund's
    /// dividend, new money, pensions and relief; the owners' rents and dividends
    pub income: [f64; 2],
    /// why nothing would have moved, where nothing would have
    pub idle: Option<&'static str>,
    /// the years a programme takes to grow to what the sheet reads, where it
    /// does not come all at once (schools grow by `year_room` of the law a year:
    /// the sheet reads the law at its full reach, the first year a part of it)
    pub reach: Option<u32>,
}

impl Sheet {
    /// What a side would have got in all, its given-up wages counted.
    pub fn net(&self, who: Who) -> f64 {
        let flows: f64 = self.lines.iter().filter(|l| l.who == who).map(|l| l.total).sum();
        if who == Who::Workers { flows - self.given_up } else { flows }
    }

    /// The same a head of the group (the treasury's whole).
    pub fn per_head(&self, who: Who) -> f64 {
        let n = match who {
            Who::Workers => self.people[0],
            Who::Owners => self.people[1],
            Who::Treasury => 1.0,
        };
        if n > 0.0 { self.net(who) / n } else { 0.0 }
    }

    /// For (1), against (-1) or neither (0): a group is for what would have left
    /// it better off, by a farthing a head or more.
    pub fn stand(&self, who: Who) -> i8 {
        let x = self.per_head(who);
        if x >= FARTHING {
            1
        } else if x <= -FARTHING {
            -1
        } else {
            0
        }
    }

    /// What the answer would have moved of a group's income, a share: its net
    /// a head over its income a head (nothing for a group a farthing a head
    /// leaves neither for nor against, or with no income).
    pub fn share(&self, who: Who) -> f64 {
        let k = match who {
            Who::Workers => 0,
            Who::Owners => 1,
            Who::Treasury => return 0.0,
        };
        if self.stand(who) == 0 || !(self.income[k] > 0.0) {
            return 0.0;
        }
        self.net(who) / self.income[k]
    }

    /// The money the answer would have moved between hands in the year: half of
    /// every flow to or from the workers and the owners, the treasury's left out
    /// (it passes on what it takes). A group can pay and be paid the same sum, as
    /// the workers are for a pension under the rate on pay: its net is then
    /// nothing while this is not.
    pub fn moved(&self) -> f64 {
        0.5 * self.lines.iter().filter(|l| l.who != Who::Treasury).map(|l| l.total.abs()).sum::<f64>()
    }

    /// The flows added up: nothing, to rounding.
    pub fn sum(&self) -> f64 {
        self.lines.iter().map(|l| l.total).sum()
    }
}

/// A quarter of a penny: less a head than this is neither for nor against.
pub const FARTHING: f64 = 1.0 / 960.0;

/// Who put the answer in force.
#[derive(Clone, Debug, PartialEq)]
pub enum By {
    /// it has stood since the game began
    Start,
    /// the book of acts, meeting a condition: the condition in a sentence, with its numbers
    Book(String),
    /// an edit
    Edit,
    /// the voice (docs/rules/voice.md): who carried it, against whom, in a sentence
    Voice(String),
}

/// One law as it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Law {
    /// the rule's name an edit sets (`rent_by_head`, `state.school_years`)
    pub name: String,
    /// the answer in force, as a label ("50%", "6 years", "None")
    pub now: String,
    /// the chip's value in force: the rule's own (-1 where the book decides)
    pub value: f64,
    /// the year the answer in force took force, and who put it there
    pub since: i64,
    pub by: By,
    /// an answer set by an edit that takes force on 1 January of a year to come:
    /// the answer as a label, and the year
    pub pending: Option<(String, i64)>,
    /// for each of the law's answers (`rulebook::FIGURES`, in order) its value and,
    /// for one not in force, its sheet (none before a year has closed)
    pub answers: Vec<(f64, Option<Sheet>)>,
    /// under laws by voice, for a law left to Automatic: each group's voice
    /// (workers, owners), and for each answer (as `answers`) the years its
    /// support has held above nothing (docs/rules/voice.md)
    pub weigh: Option<Weigh>,
    /// the figures shown beside the law, each with the series that holds its past:
    /// coverage beside the rent dividend, the two rates beside the tax base, the
    /// relief paid beside poor relief
    pub figures: Vec<Figure>,
}

/// How a law left to Automatic is weighed under laws by voice.
#[derive(Clone, Debug, PartialEq)]
pub struct Weigh {
    /// each group's voice, nothing to one: workers, owners
    pub voices: [f64; 2],
    /// the years each answer's support has held above nothing, as `Law::answers`:
    /// None for an answer that is not one step from the voice's, which is not weighed
    pub held: Vec<Option<u32>>,
    /// the years a step must hold its support to be made
    pub span: u32,
}

/// A figure beside a law: a share, now, and the series of its past.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    /// the term: "Coverage", "Rate on rent"
    pub label: &'static str,
    /// its value, a share: the last closed year's, or the rate in force
    pub value: f64,
    /// the year it is of
    pub year: i64,
    /// the series of its past (`observer::Series`)
    pub series: &'static str,
}

/// Every law, in the order of `rulebook::LAWS`. Empty while the state's purse is off.
pub fn laws(sim: &Sim, orders: &[Given]) -> Vec<Law> {
    if !sim.params.state.enabled {
        return Vec::new();
    }
    let books = Books::read(&sim.st, &sim.params);
    LAWS.iter().filter(|&&(name, _)| name != "state.voice").map(|&(name, _)| law(sim, orders, books.as_ref(), name)).collect()
}

/// The figures a sheet is reckoned from: last year's books, and the people by
/// age as they are now.
pub(crate) struct Books {
    year: i64,
    /// each town's people and mean monthly wage in that year, its people by age now
    towns: Vec<(f64, f64, [f64; GROUPS])>,
    /// the land's rent paid in the year: farms, pits, sites and town houses
    rent: f64,
    pub(crate) people: [f64; 2],
    /// the university: what a student cost the treasury, and the students
    per_student: f64,
    students: f64,
    /// the part of the rent paid by head (`Params::rent_part`)
    part: f64,
    /// the purse's last year: the rent the rate on rent is taken of, the rate on
    /// rent's take and the rate on pay's, what the state taxes in force (rent or
    /// not), and the relief paid and the relief the parish would have paid
    purse_rent: f64,
    took_rent: f64,
    took_pay: f64,
    on_rent: bool,
    relief: f64,
    relief_want: f64,
    /// each group's income in the year (`Sheet::income`)
    pub(crate) income: [f64; 2],
}

impl Books {
    pub(crate) fn read(st: &State, P: &Params) -> Option<Books> {
        let iy = crate::accounts::island_year(st)?;
        let k = st.acct.hist.n.checked_sub(1)?;
        let rec = st.acct.year(k)?;
        let kt = crate::accounts::KT;
        let col = |name: &str| crate::accounts::TOWN_FIELDS.iter().position(|f| *f == name);
        let (cp, cw) = (col("pop")?, col("wage")?);
        let T = rec.towns.len() / kt;
        let mut towns = Vec::new();
        for t in 0..T.min(st.T_max) {
            let (pop, wage) = (rec.towns[t * kt + cp] as f64, rec.towns[t * kt + cw] as f64);
            if !(pop > 0.0) || !st.town_active[t] {
                continue;
            }
            let Some(row) = st.ages.row(t) else { continue };
            towns.push((pop, wage.max(0.0), row));
        }
        let all: f64 = towns.iter().map(|x| x.0).sum();
        let owners = P.lord_share * all;
        let rent = iy.rent_farm + iy.rent_pits + iy.rent_sites + iy.rent_town;
        // the university's last year: what the treasury paid a student
        let uy = st.purse.uni.years.last();
        let wage_mean = if all > 0.0 { towns.iter().map(|x| x.0 * x.1).sum::<f64>() / all } else { 0.0 };
        let (per_student, students) = match uy {
            Some(u) if u.students > 0.0 => ((u.staff_pay + u.rooms_paid) / u.students, u.students),
            _ => (P.state.university_hands * 12.0 * wage_mean, 0.0),
        };
        let py = st.purse.years.iter().rev().find(|y| y.year == iy.year);
        let (purse_rent, took_rent, took_pay, relief, relief_want) = py.map_or((0.0, 0.0, 0.0, 0.0, 0.0), |y| (y.rent, y.rent_tax, y.tax, y.relief, y.relief_want));
        Some(Books {
            year: iy.year,
            towns,
            rent,
            people: [all - owners, owners],
            per_student,
            students,
            part: P.rent_part(),
            purse_rent,
            took_rent,
            took_pay,
            on_rent: st.purse.tax >= 1.0,
            relief,
            relief_want,
            income: [iy.to_households + iy.pensions + iy.relief, iy.to_landlords],
        })
    }

    /// How the treasury's take moves by `more` a year under the tax in force: all
    /// on pay, or under rent on the rent as far as it bears and the rest on pay.
    /// Gives the moves on rent and on pay; they add up to `more`.
    fn levy(&self, more: f64) -> (f64, f64) {
        if !self.on_rent {
            return (0.0, more);
        }
        let total = self.took_rent + self.took_pay + more;
        let on_rent = total.clamp(0.0, self.purse_rent.max(0.0));
        (on_rent - self.took_rent, total - on_rent - self.took_pay)
    }

    /// A move of the rate on rent's take: the owners pay their part of the rent's,
    /// the workers through the common fund the part paid by head.
    fn rent_lines(&self, s: &mut Sheet, what: &'static str, to_treasury: bool, total: f64) {
        if total == 0.0 {
            return;
        }
        let by_head = self.part * total;
        // (with all the rent by head the owners bear none of it: no line of nothing)
        if by_head != total {
            s.lines.push(Line { who: Who::Owners, what, total: -(total - by_head) });
        }
        if by_head != 0.0 {
            s.lines.push(Line { who: Who::Workers, what, total: -by_head });
        }
        if to_treasury {
            s.lines.push(Line { who: Who::Treasury, what, total });
        }
    }

    fn sheet(&self) -> Sheet {
        Sheet { year: self.year, lines: Vec::new(), given_up: 0.0, given_up_what: "", people: self.people, income: self.income, idle: None, reach: None }
    }

    /// The wage-weighted sum over the towns of `f(row)` a month, for a year.
    fn year_of(&self, f: impl Fn(&[f64; GROUPS]) -> f64) -> f64 {
        self.towns.iter().map(|(_, w, row)| 12.0 * w * f(row)).sum()
    }
}

/// A programme of the state's moved by `cost` a year: the tax in force takes it
/// (`Books::levy`: the rate on pay from the workers, or under rent the rate on
/// rent from the owners and the fund first), the treasury passes it on, and `to`
/// is what it buys, paid to workers (teachers, pensioners, the university's staff).
fn programme(s: &mut Sheet, b: &Books, cost: f64, to: &'static str) {
    if cost == 0.0 {
        return;
    }
    let (on_rent, on_pay) = b.levy(cost);
    if on_pay != 0.0 {
        s.lines.push(Line { who: Who::Workers, what: "Rate on pay", total: -on_pay });
        s.lines.push(Line { who: Who::Treasury, what: "Rate on pay", total: on_pay });
    }
    b.rent_lines(s, "Rate on rent", true, on_rent);
    s.lines.push(Line { who: Who::Treasury, what: to, total: -cost });
    s.lines.push(Line { who: Who::Workers, what: to, total: cost });
}

/// What the state taxes, read as the other answer: last year's take laid on rent
/// as far as it bears and the rest on pay, or all of it on pay.
fn tax_sheet(b: &Books, alt: f64) -> Sheet {
    let mut s = b.sheet();
    let take = b.took_rent + b.took_pay;
    if !(take > 0.0) {
        s.idle = Some("The treasury took nothing last year. A tax base sets nothing until the state spends.");
        return s;
    }
    let on_rent = if alt >= 1.0 { take.min(b.purse_rent.max(0.0)) } else { 0.0 };
    let (d_rent, d_pay) = (on_rent - b.took_rent, take - on_rent - b.took_pay);
    if d_pay != 0.0 {
        s.lines.push(Line { who: Who::Workers, what: "Rate on pay", total: -d_pay });
        s.lines.push(Line { who: Who::Treasury, what: "Rate on pay", total: d_pay });
    }
    b.rent_lines(&mut s, "Rate on rent", true, d_rent);
    s
}

/// Poor relief read as the other answer: under the parish, the relief it would
/// have paid, raised by a rate on each town's rent; under none, the relief paid
/// last year undone.
fn relief_sheet(b: &Books, alt: f64) -> Sheet {
    let mut s = b.sheet();
    let moved = if alt >= 1.0 { b.relief_want - b.relief } else { -b.relief };
    if moved == 0.0 {
        s.idle = Some("No workers went short of food last year. The parish would have paid nothing.");
        return s;
    }
    b.rent_lines(&mut s, "Poor rate", false, moved);
    s.lines.push(Line { who: Who::Workers, what: "Poor relief", total: moved });
    s
}

/// The share of age `a` at school under `years` of it from five.
fn at_school(years: f64, a: usize) -> f64 {
    (years - (a as f64 - purse::SCHOOL_FROM)).clamp(0.0, 1.0)
}

/// The book's laws now: years of school, and the pension's age and share.
fn book_now(st: &State) -> (f64, (f64, f64)) {
    let p = &st.purse;
    let years = if p.schools_step > 0 { book::SCHOOL_STEPS[p.schools_step - 1] } else { 0.0 };
    let pension = match p.pension_step {
        0 => (0.0, 0.0),
        1 => book::PENSION_FIRST,
        _ => book::PENSION_LATER,
    };
    (years, pension)
}

/// A chip's value as the law it would make: below nothing, the book's.
fn as_law(v: f64, book: f64) -> f64 {
    if v < 0.0 { book } else { v }
}

/// What Automatic makes of a law in `year`: the voice's answer under laws by
/// voice (docs/rules/voice.md), else the book's.
fn automatic(st: &State, P: &Params, year: i64, name: &str) -> f64 {
    if crate::voice::on(P) {
        return crate::voice::answer(st, name);
    }
    let (years, pension) = book_now(st);
    match name {
        "state.school_years" => years,
        "state.pension_age" => pension.0,
        "state.pension_share" => pension.1,
        "state.university_share" => crate::university::book_share(year),
        _ => 0.0,
    }
}

/// Last year's books read as if law `name` had answer `v` (below nothing,
/// Automatic's), against the laws in force: the Laws tab's sheet, and what the
/// voice weighs (`voice::weigh`).
pub(crate) fn sheet_for(b: &Books, st: &State, P: &Params, year: i64, name: &str, v: f64) -> Sheet {
    let p = &st.purse;
    let sp = &P.state;
    let v = as_law(v, automatic(st, P, year, name));
    match name {
        "rent_by_head" => rent_sheet(b, P.rent_part(), v),
        "state.tax" => tax_sheet(b, v),
        "state.relief" => relief_sheet(b, v),
        "state.school_years" => school_sheet(b, P, p.school_law, v),
        "state.pension_age" => pension_sheet(b, P, (p.pension_age, p.pension_share), (v, p.pension_share)),
        "state.pension_share" => {
            // a pension with no age in force is paid from the age Automatic or the chip gives
            let age = if p.pension_age > 0.0 { p.pension_age } else { as_law(sp.pension_age, automatic(st, P, year, "state.pension_age")) };
            pension_sheet(b, P, (p.pension_age, p.pension_share), (age, v))
        }
        _ => university_sheet(b, st, P, p.uni.share, v),
    }
}

fn school_sheet(b: &Books, P: &Params, now: f64, alt: f64) -> Sheet {
    let mut s = b.sheet();
    let hands = P.state.school_hands;
    let cost = b.year_of(|r| (purse::pupils(r, alt) - purse::pupils(r, now)) * hands);
    programme(&mut s, b, cost, "Teachers' pay");
    // more school comes by `year_room` of the new law a year (`purse::close_year`), less at once
    if cost > 0.0 && alt > now && P.state.year_room > 0.0 {
        let n = ((alt - now) / (P.state.year_room * alt)).ceil() as u32;
        s.reach = (n > 1).then_some(n);
    }
    // children and the young at school earn nothing: ten to nineteen, at their ages' rates
    s.given_up = b.year_of(|r| (10..20).map(|a| (at_school(alt, a) - at_school(now, a)) * r[a / 5] / 5.0 * P.who_works.rate(a / 5)).sum());
    s.given_up_what = "Children's wages";
    s
}

/// What a pension costs a year, and the wages it takes out of work.
fn pension_cost(b: &Books, P: &Params, age: f64, share: f64) -> (f64, f64) {
    if !(share > 0.0) {
        return (0.0, 0.0);
    }
    let age = if age > 0.0 { age } else { book::PENSION_FIRST.0 };
    let paid = b.year_of(|r| purse::over(r, age) * share);
    let left = P.who_works.pensioned_rate();
    let work = b.year_of(|r| (0..GROUPS).map(|g| r[g] * purse::above(g, age) * (P.who_works.rate(g) - left).max(0.0)).sum());
    (paid, work)
}

fn pension_sheet(b: &Books, P: &Params, now: (f64, f64), alt: (f64, f64)) -> Sheet {
    let mut s = b.sheet();
    let (c0, w0) = pension_cost(b, P, now.0, now.1);
    let (c1, w1) = pension_cost(b, P, alt.0, alt.1);
    if !(now.1 > 0.0) && !(alt.1 > 0.0) {
        s.idle = Some("No pension is paid. An age sets nothing until a pension is.");
    }
    programme(&mut s, b, c1 - c0, "Pensions");
    s.given_up = w1 - w0;
    s.given_up_what = "Wages of the old";
    s
}

fn university_sheet(b: &Books, st: &State, P: &Params, now: f64, alt: f64) -> Sheet {
    let mut s = b.sheet();
    if !st.purse.uni.unis.iter().any(|u| u.open() && st.town_active.get(u.town).copied().unwrap_or(false)) {
        s.idle = Some("No university is open. A share of places sets nothing until one is founded.");
        return s;
    }
    // students as last year's, at the other share; or a cohort of eighteen-year-olds for each year taught
    let years = P.state.university_years.round().max(1.0);
    let cohort: f64 = b.towns.iter().map(|(_, _, r)| r[3] / 5.0).sum();
    let at = |share: f64| if now > 0.0 && b.students > 0.0 { b.students * share / now } else { share * cohort * years };
    let more = at(alt) - at(now);
    programme(&mut s, b, more * b.per_student, "University");
    let wage = b.year_of(|r| r[3] / 5.0) / cohort.max(1e-9);
    s.given_up = more * wage * P.who_works.rate(3);
    s.given_up_what = "Students' wages";
    s
}

fn rent_sheet(b: &Books, now: f64, alt: f64) -> Sheet {
    let mut s = b.sheet();
    let moved = (alt - now) * b.rent;
    if moved != 0.0 {
        s.lines.push(Line { who: Who::Owners, what: "Land rent", total: -moved });
        s.lines.push(Line { who: Who::Workers, what: "Rent dividend", total: moved });
    }
    s
}

/// The edits that set one of `names`, each with the calendar year it was given in, in order.
fn edits_of<'a>(orders: &'a [Given], names: &'a [&'a str]) -> impl DoubleEndedIterator<Item = (i64, &'a serde_json::Value)> + 'a {
    orders.iter().filter_map(move |g| match g.order.edit() {
        crate::edits::Edit::Rule { name, value } if names.contains(&name.as_str()) => Some((g.year + 1, value)),
        _ => None,
    })
}

/// The share of the people in towns, and spending a head in baskets, as the year `year` closed.
fn towns_and_baskets(sim: &Sim, year: i64) -> Option<(f64, f64)> {
    let rec = &sim.rec;
    let T = sim.st.T_max;
    let k = usize::try_from(year - sim.content.start_year).ok()?;
    let at = |v: &Vec<f32>, t: usize| v.get(k * T + t).copied().unwrap_or(0.0) as f64;
    let (mut pop, mut urban, mut y) = (0.0, 0.0, 0.0);
    for t in 0..T {
        let p = at(&rec.town_pop, t);
        pop += p;
        urban += at(&rec.town_urban, t);
        y += p * at(&rec.town_y, t);
    }
    (pop > 0.0).then(|| (urban / pop, y / pop))
}

/// The book's last act on `what` ("schools" or "pension"), with the condition it met.
fn book_act(sim: &Sim, what: &str) -> Option<(i64, String)> {
    let acts = &sim.st.purse.acts;
    let (i, act) = acts.iter().enumerate().filter(|(_, a)| a.what == what).last()?;
    let nth = acts[..i].iter().filter(|a| a.what == what).count();
    let y = act.year;
    let pct = |x: f64| format!("{:.0}%", 100.0 * x);
    let why = match (what, nth) {
        ("schools", 0) => match towns_and_baskets(sim, y) {
            Some((towns, _)) => format!("Towns held {} of the people in {y}, past the book's {}.", pct(towns), pct(book::SCHOOLS_TOWNS)),
            None => format!("Towns held more than {} of the people in {y}.", pct(book::SCHOOLS_TOWNS)),
        },
        ("schools", _) => {
            let before = acts[..i].iter().filter(|a| a.what == what).map(|a| a.year).next_back().unwrap_or(y);
            format!("A generation, {} years, had passed since the schools act of {before}.", y - before)
        }
        (_, 0) => {
            let old = sim.st.ages.years.iter().find(|a| a.year == y).map(|a| a.over64);
            match old {
                Some(o) => format!("People over 64 were {:.1}% of all in {y}, past the book's {:.1}%.", 100.0 * o, 100.0 * book::PENSION_OLD),
                None => format!("People over 64 passed {:.1}% of all in {y}.", 100.0 * book::PENSION_OLD),
            }
        }
        _ => match towns_and_baskets(sim, y) {
            Some((_, baskets)) => format!("Spending reached {baskets:.1} baskets per head in {y}, past the book's {}.", book::PENSION_RICH),
            None => format!("Spending passed {} baskets per head in {y}.", book::PENSION_RICH),
        },
    };
    // an act met as a year closes takes force on 1 January after it
    Some((y + 1, why))
}

/// A share as a label: "None", "All" or "25%".
fn share_word(x: f64) -> String {
    if x <= 0.0 {
        "None".to_string()
    } else if x >= 1.0 {
        "All".to_string()
    } else {
        format!("{}%", (1000.0 * x).round() / 10.0)
    }
}

fn law(sim: &Sim, orders: &[Given], books: Option<&Books>, name: &str) -> Law {
    let (st, P) = (&sim.st, &sim.params);
    let p = &st.purse;
    let sp = &P.state;
    let start = sim.content.start_year;
    let table = FIGURES.iter().find(|f| f.0 == name).map_or(&[][..], |f| f.1);
    let voiced = crate::voice::on(P);
    // the chip in force, the answer in force as a label, and the year and who of it
    let (value, now) = match name {
        "state.vote" => (sp.vote, crate::voice::word(name, crate::voice::vote(st, P))),
        // the chip: all under the old commons, else the rule's own (below nothing, Automatic)
        "rent_by_head" => (if P.rent_regime == crate::params::RentRegime::Commons { 1.0 } else { P.rent_by_head }, share_word(P.rent_part())),
        "state.school_years" => (sp.school_years, if p.school_law > 0.0 { format!("{} years", p.school_law) } else { "None".to_string() }),
        "state.pension_age" => (sp.pension_age, if p.pension_share > 0.0 { format!("{}", p.pension_age) } else { "None".to_string() }),
        "state.pension_share" => (sp.pension_share, share_word(p.pension_share)),
        "state.tax" => (sp.tax, if p.tax >= 1.0 { "Rent".to_string() } else { "Pay".to_string() }),
        "state.relief" => (sp.relief, if p.relief >= 1.0 { "Parish".to_string() } else { "None".to_string() }),
        _ => (sp.university_share, share_word(p.uni.share)),
    };
    // the year each edit takes force: the rent's in the month it is given, the state's on
    // 1 January after, as the year closes; one still to come is pending
    let rent_names = ["rent_by_head", "rent_regime"];
    let names: &[&str] = if name == "rent_by_head" { &rent_names } else { std::slice::from_ref(&name) };
    let lag = if name == "rent_by_head" { 0 } else { 1 };
    let edited = edits_of(orders, names).map(|(y, _)| y + lag).filter(|&y| y <= sim.year).next_back();
    let pending = edits_of(orders, names).next_back().filter(|(y, _)| y + lag > sim.year).map(|(y, v)| {
        let word = table.iter().find(|f| v.as_f64() == Some(f.1)).map_or_else(|| crate::rulebook::display_value(name, v), |f| if f.0 == "The book" { "Automatic".to_string() } else { f.0.to_string() });
        (word, y + lag)
    });
    // the chip in force until a pending edit takes force: the edit before it, or the game's
    // own, the book's (below nothing)
    let held = match &pending {
        Some(_) => edits_of(orders, names).rev().nth(1).and_then(|(_, v)| v.as_f64()).unwrap_or(-1.0),
        None => value,
    };
    let booked = match name {
        _ if held >= 0.0 => None,
        _ if voiced || name == "state.vote" => crate::voice::last_act(st, name).map(|(y, why)| (y, By::Voice(why))),
        "state.school_years" => book_act(sim, "schools").map(|(y, why)| (y, By::Book(why))),
        "state.pension_age" | "state.pension_share" => book_act(sim, "pension").map(|(y, why)| (y, By::Book(why))),
        "state.university_share" => p.uni.unis.iter().filter(|u| !u.by_hand).map(|u| u.founded + 1).min().map(|y| {
            let at = sim.year.max(y);
            (y, By::Book(format!("The book follows history's share of each age group at university, {} in {at}.", share_word(crate::university::book_share(at)))))
        }),
        _ => None,
    };
    let (since, by) = match (edited, booked) {
        (Some(e), Some((b, by))) if b > e => (b, by),
        (Some(e), _) => (e, By::Edit),
        (None, Some((b, by))) => (b, by),
        (None, None) => (start, By::Start),
    };
    // each answer's sheet, against the law in force (the vote moves no money: it has none)
    let answers = table
        .iter()
        .map(|&(_, v)| {
            let sheet = books.filter(|_| v != value && name != "state.vote").map(|b| {
                let mut s = sheet_for(b, st, P, sim.year, name, v);
                // a chip that names the answer Automatic has put in force reads nothing: say so
                if s.idle.is_none() && v >= 0.0 && Some(v) == in_force(st, P, name) {
                    s.idle = Some("This is the answer in force now, so nothing would move.");
                }
                s
            });
            (v, sheet)
        })
        .collect();
    // under laws by voice, how a law left to Automatic is weighed
    let weigh = (voiced && held < 0.0 && name != "state.vote").then(|| {
        let i = crate::voice::WEIGHED.iter().position(|n| *n == name);
        let list = crate::voice::steps(name);
        let at = crate::voice::answer(st, name);
        let k = list.iter().position(|&x| x == at);
        let held_of = |v: f64| -> Option<u32> {
            let (Some(i), Some(k), Some(j)) = (i, k, list.iter().position(|&x| x == v)) else { return None };
            let dir = if j + 1 == k { 0 } else if j == k + 1 { 1 } else { return None };
            Some(st.voice.held.get(i).map_or(0, |h| h[dir]))
        };
        Weigh { voices: crate::voice::voices_now(st, P), held: table.iter().map(|&(_, v)| held_of(v)).collect(), span: crate::voice::SPAN }
    });
    Law { name: name.to_string(), now, value, since, by, pending, answers, weigh, figures: figures(sim, name) }
}

/// The answer in force of law `name`, as its chip's value (None where the
/// answers cannot be told apart by it).
fn in_force(st: &State, P: &Params, name: &str) -> Option<f64> {
    let p = &st.purse;
    match name {
        "rent_by_head" => Some(P.rent_part()),
        "state.school_years" => Some(p.school_law),
        "state.pension_age" if p.pension_share > 0.0 => Some(p.pension_age),
        "state.pension_share" => Some(p.pension_share),
        "state.university_share" => Some(p.uni.share),
        "state.tax" => Some(if p.tax >= 1.0 { 1.0 } else { 0.0 }),
        "state.relief" => Some(if p.relief >= 1.0 { 1.0 } else { 0.0 }),
        _ => None,
    }
}

/// The figures beside a law (`Figure`).
fn figures(sim: &Sim, name: &str) -> Vec<Figure> {
    let p = &sim.st.purse;
    let last = p.years.last();
    let year = last.map_or(sim.year, |y| y.year);
    let fig = |label, value, series| Figure { label, value, year, series };
    match name {
        "rent_by_head" => last.map(|y| fig("Coverage", y.coverage, "state_coverage")).into_iter().collect(),
        // the rates in force this year
        "state.tax" => vec![
            Figure { label: "Rate on rent", value: p.rent_rate, year: sim.year, series: "state_rent_rate" },
            Figure { label: "Rate on pay", value: p.rate, year: sim.year, series: "state_rate" },
        ],
        "state.relief" => last.map(|y| fig("Relief", if y.income > 0.0 { y.relief / y.income } else { 0.0 }, "state_relief_share")).into_iter().collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn books() -> Books {
        let mut row = [0.0; GROUPS];
        row.iter_mut().enumerate().for_each(|(g, v)| *v = 100.0 - 5.0 * g as f64);
        Books {
            year: 1900,
            towns: vec![(1000.0, 2.0, row), (500.0, 3.0, row)],
            rent: 4800.0,
            people: [1485.0, 15.0],
            per_student: 30.0,
            students: 0.0,
            part: 0.0,
            purse_rent: 4800.0,
            took_rent: 0.0,
            took_pay: 600.0,
            on_rent: false,
            relief: 0.0,
            relief_want: 250.0,
            income: [3000.0, 6000.0],
        }
    }

    /// The same books under the rate on rent, a quarter of the rent paid by head.
    fn books_on_rent() -> Books {
        Books { on_rent: true, part: 0.25, took_rent: 600.0, took_pay: 0.0, ..books() }
    }

    #[test]
    fn the_flows_of_every_sheet_add_up_to_nothing() {
        let b = books();
        let P = crate::params::default_params();
        let r = books_on_rent();
        for s in [
            rent_sheet(&b, 0.0, 0.5),
            rent_sheet(&b, 1.0, 0.25),
            school_sheet(&b, &P, 0.0, 9.0),
            school_sheet(&b, &P, 11.0, 6.0),
            pension_sheet(&b, &P, (0.0, 0.0), (65.0, 0.25)),
            pension_sheet(&b, &P, (70.0, 0.2), (60.0, 0.2)),
            tax_sheet(&b, 1.0),
            tax_sheet(&r, 0.0),
            relief_sheet(&b, 1.0),
            relief_sheet(&r, 1.0),
            school_sheet(&r, &P, 0.0, 9.0),
            school_sheet(&r, &P, 11.0, 0.0),
            pension_sheet(&r, &P, (0.0, 0.0), (65.0, 0.25)),
        ] {
            assert!(s.sum().abs() < 1e-9 * s.lines.iter().map(|l| l.total.abs()).sum::<f64>().max(1.0), "{s:?}");
        }
    }

    #[test]
    fn all_the_rent_by_head_takes_the_years_rent_from_the_owners() {
        let b = books();
        let s = rent_sheet(&b, 0.0, 1.0);
        assert_eq!(s.net(Who::Owners), -b.rent);
        assert_eq!(s.net(Who::Workers), b.rent);
        assert_eq!((s.stand(Who::Owners), s.stand(Who::Workers)), (-1, 1));
    }

    #[test]
    fn a_longer_school_shows_the_rate_on_pay_and_the_childrens_wages() {
        let b = books();
        let P = crate::params::default_params();
        let s = school_sheet(&b, &P, 6.0, 9.0);
        let rate: f64 = s.lines.iter().filter(|l| l.who == Who::Workers && l.what == "Rate on pay").map(|l| l.total).sum();
        // three more years of pupils, at a tenth of a hand a pupil, at each town's wage
        let pupils = |r: &[f64; GROUPS]| purse::pupils(r, 9.0) - purse::pupils(r, 6.0);
        let want: f64 = b.towns.iter().map(|(_, w, r)| 12.0 * w * pupils(r) * P.state.school_hands).sum();
        assert!(rate < 0.0 && (rate + want).abs() < 1e-9, "{rate} {want}");
        // ages eleven to thirteen leave work, at a child's rate
        let kids: f64 = b.towns.iter().map(|(_, w, r)| 12.0 * w * 3.0 * r[2] / 5.0 * P.who_works.rate(2)).sum();
        assert!(s.given_up > 0.0 && (s.given_up - kids).abs() < 1e-9, "{} {kids}", s.given_up);
        // the owners pay nothing toward it: the rate is on pay
        assert_eq!(s.net(Who::Owners), 0.0);
        // and it is the law at its full reach, which schools grow to by `year_room` of it a year
        // (laws-truth: six years read £543k in 1850, and the books paid £88k the year after)
        assert_eq!(s.reach, Some((3.0 / (9.0 * P.state.year_room)).ceil() as u32));
        assert_eq!(s.stand(Who::Workers), -1);
    }

    #[test]
    fn under_the_rate_on_rent_the_owners_pay_for_school_until_the_rent_runs_out() {
        let P = crate::params::default_params();
        let r = books_on_rent();
        let s = school_sheet(&r, &P, 6.0, 9.0);
        let cost: f64 = s.lines.iter().filter(|l| l.who == Who::Treasury && l.what == "Teachers' pay").map(|l| -l.total).sum();
        assert!(cost > 0.0);
        let on_rent: f64 = s.lines.iter().filter(|l| l.what == "Rate on rent" && l.who != Who::Treasury).map(|l| -l.total).sum();
        let on_pay: f64 = s.lines.iter().filter(|l| l.what == "Rate on pay" && l.who == Who::Workers).map(|l| -l.total).sum();
        // the rent had 4,200 of room left; what it cannot bear falls on pay
        assert!((on_rent - cost.min(4200.0)).abs() < 1e-9 && (on_pay - (cost - 4200.0).max(0.0)).abs() < 1e-9, "{cost} {on_rent} {on_pay}");
        assert_eq!(s.stand(Who::Owners), -1);
        // the owners' part is three quarters of what the rent bore
        let owners: f64 = s.lines.iter().filter(|l| l.who == Who::Owners).map(|l| l.total).sum();
        assert!((owners + 0.75 * on_rent).abs() < 1e-9);
    }

    /// Under the rate on pay the workers pay their own pension: their net is the
    /// wages of the old at every share, and what moves is the pension's cost
    /// (laws-truth, fault 1: 20%, 25% and 40% read the same).
    #[test]
    fn a_pensions_share_moves_its_cost_though_the_workers_net_stands() {
        let b = books();
        let P = crate::params::default_params();
        let s: Vec<Sheet> = [0.2, 0.25, 0.4].iter().map(|&x| pension_sheet(&b, &P, (0.0, 0.0), (65.0, x))).collect();
        assert!((s[0].net(Who::Workers) - s[2].net(Who::Workers)).abs() < 1e-9);
        let cost = |x: f64| pension_cost(&b, &P, 65.0, x).0;
        for (k, x) in [0.2, 0.25, 0.4].into_iter().enumerate() {
            assert!((s[k].moved() - cost(x)).abs() < 1e-9 * cost(x), "{} {}", s[k].moved(), cost(x));
        }
        assert!(s[2].moved() > s[1].moved() && s[1].moved() > s[0].moved());
        // the rent dividend moves the rent it pays
        assert_eq!(rent_sheet(&b, 0.0, 0.5).moved(), 0.5 * b.rent);
    }

    /// With all the rent paid by head a tax on rent falls on the common fund: the
    /// workers are spared the rate on pay and pay it of their dividend, and both
    /// sides net nothing while the take moves (laws-truth, fault 2).
    #[test]
    fn a_tax_on_rent_paid_by_head_moves_the_take_and_nets_nothing() {
        let b = Books { part: 1.0, ..books() };
        let s = tax_sheet(&b, 1.0);
        assert_eq!((s.net(Who::Workers), s.net(Who::Owners)), (0.0, 0.0));
        assert_eq!(s.moved(), 600.0);
    }

    #[test]
    fn the_tax_on_rent_moves_last_years_take_from_pay_to_the_owners() {
        let b = books();
        let s = tax_sheet(&b, 1.0);
        assert_eq!(s.net(Who::Owners), -600.0);
        assert_eq!(s.net(Who::Workers), 600.0);
        assert_eq!(s.net(Who::Treasury), 0.0);
        // and the parish: the relief it would have paid, raised of the owners' rent
        let p = relief_sheet(&b, 1.0);
        assert_eq!((p.net(Who::Owners), p.net(Who::Workers), p.net(Who::Treasury)), (-250.0, 250.0, 0.0));
    }
}
