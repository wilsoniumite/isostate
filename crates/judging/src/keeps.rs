//! What one runs short of, and how much of it one keeps for that.
//!
//! One more week's use is kept as long as the harm it is likely to prevent is more than what it costs to
//! have it lying:
//!
//! ```text
//! times a year it runs short  x  chance that a shortage outlasts the store  x  (hurt - 1)   >   waits + wastes
//! ```
//!
//! Everything is reckoned in what a week's use of the thing usually costs. `hurt` is what a week's use is
//! worth to him in the middle of a shortage; the 1 that comes off it is its price, for what was eaten has to
//! be bought again. `waits` is what he asks a year for coin that lies still, and `wastes` what rots, what is
//! stolen and what the room costs. Shortages that last so many weeks on the mean outlast a store of n weeks
//! once in e^(n / weeks). So of a thing one keeps
//!
//! ```text
//! weeks x ln( times x (hurt - 1) / (waits + wastes) )      weeks, and none where that is below nothing.
//! ```
//!
//! Thread is a fiftieth of a coat and stops all of it, so a tailor has thread for months. Leather is most of a
//! shoe, so it lies there for some weeks. Milk costs its own price in rot every week, and nobody keeps any.
//!
//! **Corn or coin.** Coin does not rot, and it buys anything. But in the middle of a shortage it buys only as
//! much as the price of that day lets it. Whoever ran out alone, for want of work, finds bread at the usual
//! price and is helped by coin; where everybody ran out coin buys little, and he had better have corn
//! ([`keeps`] says how many weeks of either).
//!
//! **Fear says how much, and the price says when** ([`Costs::at`]). What is dear today will be cheaper when the
//! shortage is over, which it is after so many weeks on the mean; buying now costs that difference. So nobody
//! fills his barn in the middle of a dearth, but whoever has next to nothing left pays for some all the same.
//! And what is cheap today is laid in for as long as lying costs less than the price will rise, or until it is
//! likely to be cheap again.
//!
//! **A short purse.** Whoever cannot have all of it puts the next pound where it prevents the most, coin in
//! the drawer among the rest. That is the same rule with one more thing in it: what a pound could do
//! elsewhere, which is the same for all he keeps ([`divides`]).

use crate::{ENOUGH, HEARD_FOR, IN_A_HURRY, SHORT_DEAR, SHORT_TIMES, SHORT_WEEKS, expects_to_lose};
use base::*;
use serde::{Deserialize, Serialize};


/// What somebody runs short of. At home nobody asks which corn it is that fills them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Of { Coin, Want(WantId), Good(GoodId) }

/// What somebody reckons with: so many times a year it runs short, for so many weeks on the mean, and
/// meanwhile it is to be had for so many times its usual price.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lacks { pub times: f64, pub weeks: f64, pub dear: f64 }

impl Lacks {
    /// What everybody has heard of anything that is sold, before he has lived through it himself.
    pub fn of_anything(givens: &Givens) -> Lacks { Lacks { times: givens.get(&SHORT_TIMES), weeks: givens.get(&SHORT_WEEKS), dear: givens.get(&SHORT_DEAR) } }

    /// The same when somebody weighs beside it so many years in which it ran short so often, for so many weeks that cost so much.
    pub(crate) fn beside(&self, givens: &Givens, [years, times, weeks, paid]: [f64; 4]) -> Lacks {
        let weight = givens.get(&HEARD_FOR);
        let short = weight * self.a_year();
        let (often, long, dear) = ((weight * self.times + times).max(0.0), (short + weeks).max(0.0), (short * self.dear + paid).max(0.0));
        Lacks { times: expects_to_lose(self.times, weight, years, times), weeks: if often > 0.0 { (long / often).max(1.0) } else { self.weeks }, dear: if long > 0.0 { (dear / long).max(1.0) } else { self.dear } }
    }

    /// Weeks in a year for which it is short.
    pub fn a_year(&self) -> f64 { self.times * self.weeks }

    /// All that stands behind one store, for whoever holds what people have against what the sum gives (`iso-run stores`):
    /// pounds of it in a week, weeks that lie there and that they would have, and why.
    pub fn told(&self, what: &str, a_week: f64, has: f64, would: f64, hurt: f64, costs: Costs) -> Vec<(String, f64)> {
        let figures = [("week", a_week), ("has", has), ("would", would), ("hurt", hurt), ("times", self.times), ("weeks", self.weeks), ("dear", self.dear), ("waits", costs.waits), ("wastes", costs.wastes)];
        figures.into_iter().map(|(k, x)| (format!("{what}.{k}"), x)).collect()
    }
}

/// How often one ran short of a thing, for how long and at what price: a few figures that fade, and no diary.
///
/// It is a memory of shortages and not of low levels. A milk jug is empty every morning and nobody minds,
/// and a barn that was full while others went hungry has not made the hunger any smaller. So what counts is
/// what the market alone would have given him that week.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Short {
    /// Years for which he has had an eye on it, how often it ran short, weeks of that together, and what a
    /// week's use cost in each of them beside the usual, added up.
    years: f32,
    times: f32,
    weeks: f32,
    paid: f32,
    day: Day,
    /// Weeks short in the shortage of today, weeks of enough since the last of them, and the day on which it began. One good
    /// market does not end a hunger: it is over when there has been enough for as long as there was too little.
    now: f32,
    well: f32,
    began: Day,
    /// The worst that he remembers: weeks, and the day on which that began.
    worst: f32,
    since: Day,
}

impl Short {
    fn fades(&mut self, day: Day, years: f64) {
        self.dims(maths::exp(-day.years_since(self.day).max(0.0) / years.max(0.1)));
        self.day = day;
    }

    /// What he still has of it on a day, and how large a part that is, if he has had no eye on it since the last time.
    pub fn on(&self, day: Day, years: f64) -> (Short, f64) {
        let mut now = *self;
        now.fades(day, years);
        (now, if self.years > 0.0 { f64::from(now.years / self.years) } else { 0.0 })
    }

    /// So much of it is left. A shortage that goes on today goes on.
    pub(crate) fn dims(&mut self, left: f64) { for x in [&mut self.years, &mut self.times, &mut self.weeks, &mut self.paid, &mut self.worst] { *x *= left as f32; } }

    /// One more week has gone by. `had` is the part of what he needed that the market alone would have given him for
    /// the coin he usually has for it, and `dear` how many times the usual it cost there: at three times the price the same
    /// coin buys a third. He remembers for so many `years`.
    pub fn week(&mut self, givens: &Givens, day: Day, years: f64, had: f64, dear: f64) {
        if self.years <= 0.0 { self.day = day; }
        self.fades(day, years);
        self.years += (1.0 / rate::WEEKS_IN_YEAR) as f32;
        let dear = if dear.is_finite() { dear.max(1.0) } else { 1.0 };
        if had >= givens.get(&ENOUGH) {
            self.well += 1.0;
            if self.well >= self.now { (self.now, self.well) = (0.0, 0.0); }
            return;
        }
        if self.now <= 0.0 { (self.times, self.began) = (self.times + 1.0, day); }
        (self.now, self.well) = (self.now + 1.0, 0.0);
        self.weeks += 1.0;
        self.paid += dear as f32;
        if self.now > self.worst { (self.worst, self.since) = (self.now, self.began); }
    }

    /// What he reckons with, by what he had `heard` and by what he has lived through.
    pub fn expects(&self, givens: &Givens, heard: &Lacks) -> Lacks { heard.beside(givens, self.all()) }

    /// Years, times, weeks, and what those cost: all that the sum goes by.
    pub(crate) fn all(&self) -> [f64; 4] { [self.years as f64, self.times as f64, self.weeks as f64, self.paid as f64] }

    /// With so large a part of what somebody else has been through: of those who join a household by their heads,
    /// of parents for their children, or of whoever one hears.
    pub fn hears(&mut self, other: &Short, part: f64) {
        let part = part.clamp(0.0, 1.0) as f32;
        let day = self.day.max(other.day);
        // The day on which a shortage began goes along with its weeks: that of today as well as the worst.
        if other.now * part > self.now * (1.0 - part) { self.began = other.began; }
        for (mine, theirs) in [(&mut self.years, other.years), (&mut self.times, other.times), (&mut self.weeks, other.weeks), (&mut self.paid, other.paid), (&mut self.now, other.now)] {
            *mine += (theirs - *mine) * part;
        }
        if other.worst * part > self.worst * (1.0 - part) { self.since = other.since; }
        self.worst += (other.worst - self.worst) * part;
        self.day = day;
    }

    /// Beside what stands here already what others have been through, as far as one hears them: every year of theirs is
    /// that part of a year more. Which of them had it worst is asked of what they tell and not of this sum.
    pub(crate) fn and(&mut self, other: &Short, part: f64) {
        let part = part.max(0.0) as f32;
        for (mine, theirs) in [(&mut self.years, other.years), (&mut self.times, other.times), (&mut self.weeks, other.weeks), (&mut self.paid, other.paid)] { *mine += theirs * part; }
        self.day = self.day.max(other.day);
    }

    /// Years for which there was an eye on it, how often it ran short, and for how many weeks in all.
    pub fn seen(&self) -> [f64; 3] { [self.years as f64, self.times as f64, self.weeks as f64] }

    /// So much of it is told to those who have not lived through it.
    pub fn part(&self, share: f64) -> Short {
        let s = share as f32;
        Short { years: self.years * s, times: self.times * s, weeks: self.weeks * s, paid: self.paid * s, worst: self.worst * s, now: 0.0, well: 0.0, ..*self }
    }

    /// Weeks of the longest shortage that he still thinks of, and the day on which it began; None if there never was one.
    pub fn worst(&self) -> f64 { self.worst as f64 }
    pub fn began(&self) -> Option<Day> { (self.worst > 0.0).then_some(self.since) }

    /// The day on which the longest shortage began that he still thinks of, if it is one to be spoken of: a month of it, at
    /// the least.
    pub fn since(&self) -> Option<Day> { (self.worst >= 4.0).then_some(self.since) }
}

/// What it costs for a year to have a thing lying, as a part of what it usually costs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Costs {
    /// What he asks for a year without his coin, and what a pound could do elsewhere if there are not enough of them.
    pub waits: f64,
    /// What rots in a year, is stolen, and what the room costs.
    pub wastes: f64,
}

/// So many weeks' use of a thing itself, and so many more that coin is kept for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kept { pub weeks: f64, pub coin: f64 }

/// How many times more it saves in a year to have the first week's use of something lying than it costs. `worth` is what each
/// week of it saves whoever is caught by a shortage, over what he pays for it. Whatever is over 1 is worth keeping, and
/// each week more a little less so.
fn pays(l: &Lacks, worth: f64, costs: f64) -> f64 { l.times.max(0.0) * worth.max(0.0) / costs.max(1e-3) }

/// So many weeks until the next is no longer worth it. What costs nothing to keep is kept for as long as anybody looks ahead.
fn until(l: &Lacks, pays: f64) -> f64 { if pays > 1.0 { l.weeks * maths::ln(pays) } else { 0.0 } }

/// What pays of each of the three, for the first week: the thing itself beside nothing, coin beside nothing, and the thing itself
/// beside the coin for it.
fn three(l: &Lacks, hurt: f64, costs: Costs) -> [f64; 3] {
    // A pound buys so much less in the middle of a shortage, but it does not rot.
    let buys = 1.0 / l.dear.max(1.0);
    [pays(l, hurt - 1.0, costs.waits + costs.wastes), pays(l, hurt * buys - 1.0, costs.waits), pays(l, hurt * (1.0 - buys), costs.wastes)]
}

/// How much of a thing to keep, and how much coin for the rest: the one sum.
pub fn keeps(l: &Lacks, hurt: f64, costs: Costs) -> Kept {
    let [whole, coin, better] = three(l, hurt, costs);
    let weeks = until(l, if better >= coin { whole } else { whole.min(better) });
    Kept { weeks, coin: if better >= coin { 0.0 } else { (until(l, coin) - weeks).max(0.0) } }
}

/// The same at a price that stands so many times over or under the usual today: how many weeks' use it pays to
/// have when tonight is over.
pub fn keeps_at(l: &Lacks, hurt: f64, costs: Costs, price: f64) -> f64 {
    let price = price.max(1e-3);
    if price >= 1.0 {
        // It will cost the usual again when the shortage is over.
        let dearer = (price - 1.0) * rate::WEEKS_IN_YEAR / l.weeks.max(1.0);
        return weeks(l, hurt, Costs { waits: costs.waits, wastes: costs.wastes + dearer });
    }
    // What is used in n weeks could be bought then at the usual price. So long as what is left of it by then, when
    // the waiting and the waste have had their part, is worth more than it costs today. As often as a thing runs
    // short it is to be had cheaply again, and he need not lay in for longer than until then.
    let cheap = rate::WEEKS_IN_YEAR * maths::ln(1.0 / price) / (costs.waits + costs.wastes + l.times).max(1e-3);
    // And nobody looks much further ahead than a year.
    weeks(l, hurt, costs).max(cheap * rate::WEEKS_IN_YEAR / (cheap + rate::WEEKS_IN_YEAR))
}

/// The weeks alone, for whoever asks it ten thousand times a day.
fn weeks(l: &Lacks, hurt: f64, costs: Costs) -> f64 {
    let [whole, coin, better] = three(l, hurt, costs);
    until(l, if better >= coin { whole } else { whole.min(better) })
}

/// One of the things that somebody keeps, for [`divides`].
#[derive(Clone, Copy, Debug)]
pub struct Need {
    pub lacks: Lacks,
    pub hurt: f64,
    pub wastes: f64,
    /// Pounds that a week's use of it usually costs.
    pub a_week: f64,
}

/// Pounds for all that he would keep if a pound could earn so much elsewhere: in things, and in coin. One purse
/// serves for whatever comes first. And what lies there can be sold when the rent is due: he need not have in the
/// drawer what the goods that he has would bring in a hurry. What he only means to have brings nothing.
fn takes(needs: &[Need], waits: f64, brings: f64) -> (f64, f64) {
    let (things, coin) = needs.iter().fold((0.0, 0.0f64), |(things, coin), n| {
        let k = keeps(&n.lacks, n.hurt, Costs { waits, wastes: n.wastes });
        (things + k.weeks * n.a_week, coin.max(k.coin * n.a_week * n.lacks.dear))
    });
    (things, (coin - brings).max(0.0))
}

/// Whoever has only so many pounds, in `coin` and in `goods` that lie there already, puts each where it prevents the most.
/// What a pound more would then save him in a year, beside his patience: nought for whoever has plenty. And
/// pounds of coin that he keeps in the drawer.
pub fn divides(givens: &Givens, needs: &[Need], patience: f64, coin: f64, goods: f64) -> (f64, f64) {
    let (has, brings) = (coin.max(0.0) + goods.max(0.0), givens.get(&IN_A_HURRY).clamp(0.0, 1.0) * goods.max(0.0));
    let (things, coin) = takes(needs, patience, brings);
    if things + coin <= has { return (0.0, coin); }
    // By steps of the logarithm, to a fiftieth: between a hundredth and what nobody ever made of a pound.
    let (mut lo, mut hi) = (0.01f64, 1000.0f64);
    for _ in 0..9 {
        let mid = maths::sqrt(lo * hi);
        let (things, coin) = takes(needs, patience + mid, brings);
        if things + coin > has { lo = mid } else { hi = mid }
    }
    (hi, takes(needs, patience + hi, brings).1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Eight weeks without coin, in a household of three that seven people take in who never were without, and two weeks more for all ten.
    #[test]
    fn a_shortage_began_when_it_began_whoever_joins() {
        let givens = Givens::default();
        let (mut seven, mut three) = (Short::default(), Short::default());
        for week in 1000..1008 {
            seven.week(&givens, Day(7 * week), 20.0, 1.0, 1.0);
            three.week(&givens, Day(7 * week), 20.0, 0.0, 1.0);
        }
        seven.hears(&three, 0.3);
        for week in 1008..1010 { seven.week(&givens, Day(7 * week), 20.0, 0.0, 1.0); }
        assert_eq!(seven.since(), Some(Day(7000)));
    }
}
