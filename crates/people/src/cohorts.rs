//! The people of a country as one crowd, a year at a time: for the years before a game that opens
//! later than the calendar begins, which nobody has lived.
//!
//! Deaths go by the dangers of each age (`dying`), and what medicine comes to know takes its part of
//! them away. Births go by who is married and come as they come, until people hear that a family can be
//! planned; then more and more couples have as many as they would see grow up, by what they have seen of
//! children dying and by what a child costs them (`couples`). When fewer die, that habit changes only
//! over a generation, and in between a country fills. Whether there is food for all of them is asked by
//! whoever calls (`first_day`, between).

use crate::couples::{GROWN, early};
use crate::given::*;
use crate::town::Ages;
use base::*;

/// How much more dangerous life is in a usual country as the calendar begins than in the best
/// conditions of its time: for the young, for everybody and for the old. Thin food, crowded rooms and
/// foul water. A guess, until the plan of a country says what they are there ([`board::Basket::dangers`]).
pub const USUAL: [f64; 3] = [1.35, 1.2, 1.3];

/// What changes from year to year for all of them, 1 being as it was when the calendar began.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    /// What ideas take off the dangers of the young, the grown, the old and of crowding.
    pub deaths: [f64; 4],
    /// How much likelier than in the best conditions the small, the grown and the old die by the way in which people live that year.
    pub hard: [f64; 3],
    /// What ideas leave of all births, and what a medicine leaves of those that nobody planned.
    pub births: [f64; 2],
    /// Has anybody here heard by now that a family can be planned?
    pub planned: bool,
    /// The ages from which children may work and until which they are at school, by law.
    pub work_from: f64,
    pub school_to: f64,
    /// Of those who could be fed, so large a part is there. Where it nears 1 people marry later, and
    /// where there is free land they marry younger.
    pub full: f64,
}

pub struct Cohorts {
    ages: Ages,
    by_age: Vec<f64>,
    /// The part of the children that parents expect to live, and of the couples those who plan.
    expect: f64,
    plans: f64,
    /// Of the newborn, those who do not outlive their first week.
    newborn: f64,
    /// What people wish for, and how things bear on it: by the givens that `couples` goes by.
    wished: f64,
    weighs: f64,
    land_calls: f64,
    wed_at: usize,
    alone: f64,
    slow: f64,
    first: f64,
    spreads: f64,
    costs: f64,
}

impl Cohorts {
    /// As the calendar begins: the children of the same marriages that there will be tomorrow, as many of each age as the
    /// dangers of the country leave alive. People there have always married as readily as they do, so each year has
    /// had so many more children than the one before, and how many more follows from it.
    ///
    /// `danger` is how much likelier than in the best conditions the small, the grown and the old die, and `full` the part of those who could be fed there that is there.
    /// People were laid out here as growing by 0.3 in 100 a year, and bore from the next day on like settlers: there were
    /// a quarter too few children, so a tenth too many hands, and 25 years later twice as many of twenty as of twenty-five.
    pub fn begin(givens: &Givens, danger: [f64; 3], full: f64) -> Cohorts {
        let ages = Ages::new(givens);
        let mut alive = 1.0;
        let mut left = Vec::with_capacity(ages.young.len());
        for age in 0..ages.young.len() {
            left.push(alive);
            alive *= stays(risk(&ages, age, danger));
        }
        let mut c = Cohorts {
            by_age: left.clone(),
            expect: 0.0,
            plans: 0.0,
            newborn: givens.get(&NEWBORN_DIE),
            wished: givens.get(&CHILDREN_WISHED),
            weighs: givens.get(&CHILD_WEIGHS),
            land_calls: givens.get(&LAND_CALLS),
            wed_at: givens.get(&WED_AT) as usize,
            alone: givens.get(&ALONE_BEARS),
            slow: 1.0 / givens.get(&GENERATION).max(1.0),
            first: givens.get(&FIRST_PLANNERS),
            spreads: givens.get(&PLANS_SPREAD),
            costs: givens.get(&COST_IN_1750),
            ages,
        };
        c.expect = c.grow_up(danger);
        // It grows by so much that next year's newborn are again so many more than this year's. Found by halving: the faster
        // it has grown the fewer mothers there are to a child.
        let land = c.land(full);
        let (mut slow, mut fast) = (-0.1, 0.1);
        for _ in 0..40 {
            let grows = 0.5 * (slow + fast);
            for (age, (n, left)) in c.by_age.iter_mut().zip(&left).enumerate() { *n = left * maths::exp(-grows * age as f64); }
            if c.live(c.born(0.0, 1.0) * land, danger) > c.by_age[0] * maths::exp(grows) { slow = grows } else { fast = grows }
        }
        c
    }

    /// How much more readily people marry where there is land for them.
    fn land(&self, full: f64) -> f64 { 1.0 + self.land_calls * (1.0 - full).clamp(0.0, 1.0) }

    /// Of so many who are born, those who outlive their first week (`couples::births`).
    fn live(&self, born: f64, danger: [f64; 3]) -> f64 { born / (1.0 + self.newborn * danger[0]) }

    /// Children of a year, if those who plan have such a part of what would come by itself in the years in
    /// which they have any (`couples::Bears`).
    fn born(&self, part: f64, by_chance: f64) -> f64 {
        let of = |(age, n): (usize, &f64)| {
            let (natural, wed) = (self.ages.natural[age], self.ages.lived[age][0]);
            let planned = (natural * early(age as f64) * part).min(natural) * by_chance;
            0.5 * n * (wed * maths::lerp(natural, planned, self.plans) + (1.0 - wed) * natural * self.alone * maths::lerp(1.0, by_chance, self.plans))
        };
        self.by_age.iter().enumerate().map(of).sum::<f64>()
    }

    fn grow_up(&self, danger: [f64; 3]) -> f64 { (0..15).map(|age| stays(risk(&self.ages, age, danger))).product() }

    /// What a child earns for its parents before it leaves them, as a share of what a couple has.
    /// The mother's hours for pay are taken to come to a third of the father's.
    fn earned(&self, from: f64) -> f64 { (from.max(9.0) as usize..GROWN as usize).map(|a| self.ages.does(a as f64, 0.5)).sum::<f64>() / GROWN / (4.0 / 3.0) }

    /// One year later.
    pub fn year(&mut self, t: &Times) {
        let danger = [0, 1, 2].map(|k| t.hard[k] * t.deaths[k]);
        self.expect += (self.grow_up(danger) - self.expect) * self.slow;
        let land = self.land(t.full);
        let mut part = 0.0;
        if t.planned {
            // A child that goes to school earns nothing for so long.
            let costs = self.costs + self.earned(0.0) - self.earned(t.work_from.max(t.school_to));
            let like = self.wished * land * maths::exp(-costs.clamp(0.0, 1.0) / self.weighs);
            let comes = |weigh: &dyn Fn(f64) -> f64| (self.wed_at..50).map(|a| self.ages.natural[a] * weigh(a as f64)).sum::<f64>();
            let too_many = (1.0 - like / (comes(&|_| 1.0) * self.expect).max(1e-6)).max(0.0);
            let now = self.plans.max(self.first);
            self.plans = (now + now * (1.0 - now) * self.spreads * too_many).clamp(0.0, 1.0);
            part = like / self.expect.max(1e-3) / comes(&early).max(1e-6);
        }
        // Where hardly anybody more can be fed there is no farm and no room to marry on.
        let room = (1.0 - maths::ease(0.8, 1.0, t.full)).max(0.0);
        let mut born = self.live(self.born(part, t.births[1]) * land * t.births[0], danger);
        let mut next = Vec::with_capacity(self.by_age.len());
        next.push(0.0);
        for age in 0..self.by_age.len() - 1 { next.push(self.by_age[age] * stays(risk(&self.ages, age, danger))); }
        let died = self.heads() - next.iter().sum::<f64>();
        if born > died { born = died + (born - died) * room; }
        next[0] = born;
        self.by_age = next;
    }

    pub fn heads(&self) -> f64 { self.by_age.iter().sum() }
    pub fn ages(&self) -> Vec<f64> { self.by_age.clone() }
    /// The part of the children that parents expect to live.
    pub fn expect(&self) -> f64 { self.expect }
    /// Of the couples, those who plan how many children they have.
    pub fn plans(&self) -> f64 { self.plans }
}

fn risk(ages: &Ages, age: usize, danger: [f64; 3]) -> f64 { ages.young[age] * danger[0] + ages.grown * danger[1] + ages.old[age] * danger[2] }

/// The part of those of an age who are alive a year later.
fn stays(risk: f64) -> f64 { (1.0 - risk / (1.0 + 0.5 * risk)).max(0.0) }
