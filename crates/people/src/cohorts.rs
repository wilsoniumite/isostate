//! The people of a country as one crowd, a year at a time: for the years before a game that opens
//! later than the calendar begins, which nobody has lived.
//!
//! Deaths go by the dangers of each age (`life`), and what medicine comes to know takes its part of
//! them away. Births go by how many children parents would see grow up, by what they have seen of
//! children dying, and by what a child costs them; when fewer die, that habit changes only over a
//! generation, and in between a country fills. Whether there is food for all of them is asked by
//! whoever calls (`world`, between).

use crate::given::*;
use crate::town::Ages;
use base::*;

/// How much more dangerous life is in a usual country as the calendar begins than in the best
/// conditions of its time: for the young, for everybody and for the old. Thin food, crowded rooms and
/// foul water.
const USUAL: [f64; 3] = [1.35, 1.2, 1.3];

/// By how much a country grows in a year as the calendar begins.
const GROWS: f64 = 0.003;

/// What changes from year to year for all of them, 1 being as it was when the calendar began.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    /// What ideas take off the dangers of the young, the grown, the old and of crowding.
    pub deaths: [f64; 4],
    pub births: f64,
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
    /// The part of the children that parents expect to live, and the children a woman would see grow
    /// up while all is as it was.
    expect: f64,
    wish: f64,
    most: f64,
    weighs: f64,
    earns: f64,
    slow: f64,
    land_calls: f64,
}

impl Cohorts {
    /// As the calendar begins: as many of each age as the dangers of the time leave alive, and a few
    /// more births than deaths.
    pub fn begin(givens: &Givens) -> Cohorts {
        let ages = Ages::new(givens);
        let mut alive = 1.0;
        let mut by_age = Vec::with_capacity(ages.young.len());
        for age in 0..ages.young.len() {
            by_age.push(alive * maths::exp(-GROWS * age as f64));
            alive *= stays(risk(&ages, age, USUAL));
        }
        let most = givens.get(&CHILDREN_AT_MOST);
        let mut c = Cohorts { by_age, expect: 0.0, wish: 0.0, most, weighs: givens.get(&CHILD_WEIGHS), earns: givens.get(&CHILD_EARNS), slow: 1.0 / givens.get(&GENERATION).max(1.0), land_calls: givens.get(&LAND_CALLS), ages };
        c.expect = c.grow_up(USUAL);
        // So many children each woman has if there are to be just as many newborn next year.
        let each = (c.by_age[0] * maths::exp(GROWS) / c.bearing()).min(0.98 * most);
        c.wish = each / maths::sqrt(1.0 - (each / most) * (each / most)) * c.expect;
        c
    }

    /// Women at an age to bear children, each counted by how likely she is to in a year.
    fn bearing(&self) -> f64 { self.by_age.iter().zip(&self.ages.bears).map(|(n, b)| 0.5 * n * b).sum() }

    fn grow_up(&self, danger: [f64; 3]) -> f64 { (0..15).map(|age| stays(risk(&self.ages, age, danger))).product() }

    /// What a child earns for its parents before it leaves them, as a share of what a couple has.
    /// The mother's hours for pay are taken to come to a third of the father's.
    fn earned(&self, from: f64) -> f64 { self.earns * (20.0 - from.max(9.0)).max(0.0) / 20.0 / (4.0 / 3.0) }

    /// One year later.
    pub fn year(&mut self, t: &Times) {
        let danger = [0, 1, 2].map(|k| (1.0 + (USUAL[k] - 1.0) * t.deaths[3]) * t.deaths[k]);
        self.expect += (self.grow_up(danger) - self.expect) * self.slow;
        // A child that goes to school earns nothing for so long, and what it costs takes from the wish.
        let dearer = self.earned(0.0) - self.earned(t.work_from.max(t.school_to));
        // Where hardly anybody more can be fed there is no farm and no room to marry on.
        let room = (1.0 - maths::ease(0.8, 1.0, t.full)).max(0.0);
        let land = 1.0 + self.land_calls * (1.0 - t.full).clamp(0.0, 1.0);
        let wish = self.wish * maths::exp(-dearer / self.weighs) * land / self.expect.max(1e-3);
        let each = wish / maths::sqrt(1.0 + (wish / self.most) * (wish / self.most)) * t.births;
        let mut born = self.bearing() * each;
        let mut next = Vec::with_capacity(self.by_age.len());
        next.push(0.0);
        for age in 0..self.by_age.len() - 1 { next.push(self.by_age[age] * stays(risk(&self.ages, age, danger))); }
        let died = self.heads() - next.iter().sum::<f64>();
        if born > died { born = died + (born - died) * room.max(0.0); }
        next[0] = born;
        self.by_age = next;
    }

    pub fn heads(&self) -> f64 { self.by_age.iter().sum() }
    pub fn ages(&self) -> Vec<f64> { self.by_age.clone() }
    /// The part of the children that parents expect to live.
    pub fn expect(&self) -> f64 { self.expect }
}

fn risk(ages: &Ages, age: usize, danger: [f64; 3]) -> f64 { ages.young[age] * danger[0] + ages.grown * danger[1] + ages.old[age] * danger[2] }

/// The part of those of an age who are alive a year later.
fn stays(risk: f64) -> f64 { (1.0 - risk / (1.0 + 0.5 * risk)).max(0.0) }
