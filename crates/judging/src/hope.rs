//! What comes of things that somebody begins, beside what their founders promised themselves of them (design page 22, "Fear and hope").
//!
//! Whoever founds something does a sum: so much it will fetch, so much it will cost, so much is left. Some years later it is there
//! for all to see what is left in truth. What it brought beyond the sum, or short of it, is told and heard as losses are ([`crate::Told`]), and
//! whoever thinks of such a thing next reckons with so much more, or less ([`crate::Temper::hopes_of`]).
//!
//! **In what it is told.** Hope is about a price: 1.1 says that a thing will fetch a tenth more than the sums say. So what came is told in the
//! same measure. If a works was to take a thousand pounds in a year and to keep two hundred of them, and keeps three hundred, then
//! that is as much as if all it sold had fetched a tenth more than its founder thought. It is held against the plain sum, without
//! what he hoped himself: what one can learn from it is how far sums can be believed, and not how far he can.
//!
//! **Lost coin is another matter.** Whoever loses his works has lost what was in it, and asks more of the next ([`crate::On::Share`]). Here
//! only what was earned from year to year is held against what was to be earned. A works that stands cold earns nothing and has
//! promised something, so it goes on disappointing for as long as it stands there: if only those were told of who still work, everybody would hear of nothing but
//! success.
//!
//! **By kind, and all together.** What came of ironworks says most about ironworks, and something about works. So
//! the first belief is that sums are right. Beside that weighs what came of all that was begun, whatever it was; and beside
//! that what came of this kind. It is the one sum of [`crate::expects_to_lose`] both times, with the same weight.

use crate::REMEMBERS;
use base::*;
use serde::{Deserialize, Serialize};

/// So much was in things that somebody began, in pounds times years; and those pounds times the part of its price by which each brought more
/// than its founder's sum, or less. Both fade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Outcome { out: f64, beside: f64, day: Day }

impl Outcome {
    pub fn of(day: Day, out: f64, beside: f64) -> Outcome { Outcome { out: out.max(0.0), beside, day } }

    pub(crate) fn on(&self, day: Day, years: f64) -> Outcome {
        let left = maths::exp(-day.years_since(self.day).max(0.0) / years.max(0.1));
        Outcome { out: self.out * left, beside: self.beside * left, day }
    }
    pub fn part(&self, share: f64) -> Outcome { Outcome { out: self.out * share, beside: self.beside * share, day: self.day } }
    fn and(&self, other: &Outcome, years: f64) -> Outcome {
        let day = self.day.max(other.day);
        let (mine, theirs) = (self.on(day, years), other.on(day, years));
        Outcome { out: mine.out + theirs.out, beside: mine.beside + theirs.beside, day }
    }
    /// Pounds times years, and by how much of its price it came out better on the mean.
    pub fn seen(&self) -> (f64, f64) { (self.out, if self.out > 0.0 { self.beside / self.out } else { 0.0 }) }
}

/// Into a list by the kind of thing.
pub(crate) fn adds(list: &mut Vec<(Key, Outcome)>, givens: &Givens, kind: Key, what: &Outcome) {
    match list.binary_search_by_key(&kind, |c| c.0) {
        Ok(n) => list[n].1 = list[n].1.and(what, givens.get(&REMEMBERS)),
        Err(n) => list.insert(n, (kind, *what)),
    }
}

/// Of one kind and of all together, as somebody thinks of it on a day.
pub(crate) fn of_all(list: &[(Key, Outcome)], givens: &Givens, day: Day, kind: Key) -> [Outcome; 2] {
    let mut out = [Outcome { day, ..Outcome::default() }; 2];
    for (k, o) in list {
        let o = o.on(day, givens.get(&REMEMBERS));
        out[0] = Outcome { out: out[0].out + o.out, beside: out[0].beside + o.beside, day };
        if *k == kind { out[1] = o; }
    }
    out
}

/// What is told by others, without what was his own among it.
pub(crate) fn but(all: [Outcome; 2], mine: [Outcome; 2]) -> [Outcome; 2] {
    std::array::from_fn(|n| {
        let out = (all[n].out - mine[n].out).max(0.0);
        // Where nobody else has anything to say there is no news in what is left over by the rounding.
        if out <= 1e-9 * all[n].out { Outcome { day: all[n].day, ..Outcome::default() } } else { Outcome { out, beside: all[n].beside - mine[n].beside, day: all[n].day } }
    })
}

/// The one sum: what he believed, times what it weighs, with what came, over that weight and what was out.
pub(crate) fn weighs(believed: f64, weight: f64, came: &Outcome) -> f64 {
    let all = weight.max(0.0) + came.out;
    if all > 0.0 { (believed * weight.max(0.0) + came.beside) / all } else { believed }
}
