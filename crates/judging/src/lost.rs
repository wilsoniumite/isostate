//! How likely a loss is.
//!
//! Everybody begins with what one hears: attorneys say that of a hundred pounds lent on a farm eight
//! shillings are lost in a year. What he lives through himself weighs beside that, pound for pound: what
//! he had out, for how long, and what of it he never saw again. One sum for all:
//!
//! ```text
//! (what he believed at first x its weight + what he lost) / (its weight + what he risked)
//! ```
//!
//! What was lived through fades, and what he believed at first does not. So after a crash loans are dear
//! for some years, and in calm times they are cheap, though never for nothing.
//!
//! How much the first belief weighs is written nowhere. It counts for as much as having had out all he
//! owned before the loss, for as long as he remembers anything. So ten pounds lost frighten a widow with two hundred and
//! not a banker with ten thousand.

use crate::{Lacks, Of, Outcome, REMEMBERS, Short, hope};
use base::*;
use serde::{Deserialize, Serialize};

/// What coin was put out on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum On {
    /// Lent on something that is there: ground, houses, goods.
    Safe,
    /// Lent on something that has yet to be built and to earn.
    Venture,
    /// Put into a works, a bank or a line, for a share of what is left over.
    Share,
    /// Goods that somebody has and has not paid for. Whoever sells writes that down in the books (`Books::with_such`).
    Trust,
    /// Kept with a bank, or had as its notes, so that whoever it belongs to may come for it on any day. When the doors shut nobody gets at any of
    /// it, so all of it is lost on that day, and what is shared out later has come back after all.
    Bank,
}

pub const ON: [On; 5] = [On::Safe, On::Venture, On::Share, On::Trust, On::Bank];

/// So much was risked in one way, and so much lost by it: pounds out for a year, and pounds. Both fade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Risked {
    risked: f64,
    lost: f64,
    /// When it was last thought of.
    day: Day,
}

impl Risked {
    fn left(&self, day: Day, years: f64) -> f64 { maths::exp(-day.years_since(self.day).max(0.0) / years.max(0.1)) }

    /// Pounds that were out for a year, and pounds of them lost.
    pub fn of(day: Day, risked: f64, lost: f64) -> Risked { Risked { risked: risked.max(0.0), lost: lost.max(0.0), day } }
    pub(crate) fn out(&self) -> f64 { self.risked }
    pub(crate) fn gone(&self) -> f64 { self.lost }
    pub(crate) fn is_none(&self) -> bool { self.risked <= 0.0 && self.lost <= 0.0 }
    /// Without what is one's own in it, both as of the same day.
    pub(crate) fn but(&self, mine: &Risked) -> Risked { Risked { risked: (self.risked - mine.risked).max(0.0), lost: (self.lost - mine.lost).max(0.0), day: self.day } }

    /// As he sees it today who remembers for so many years.
    pub(crate) fn on(&self, day: Day, years: f64) -> Risked {
        let left = self.left(day, years);
        Risked { risked: self.risked * left, lost: self.lost * left, day }
    }

    /// So much more was out for so long (pounds times years), and so many pounds of it are lost. Below
    /// nothing: some that had been given up came back after all. That takes away from what was lost, and
    /// teaches nobody to expect a gain.
    pub fn adds(&mut self, day: Day, years: f64, risked: f64, lost: f64) {
        *self = self.on(day, years);
        self.risked += risked.max(0.0);
        self.lost = (self.lost + lost).max(0.0);
    }

    /// Of every pound that is out for a year, what he reckons to lose. `believed` is what he thought before he had
    /// seen anything, and `weight` what that counts for, in pounds out for a year.
    pub fn expects(&self, day: Day, years: f64, believed: f64, weight: f64) -> f64 {
        let now = self.on(day, years);
        expects_to_lose(believed, weight, now.risked, now.lost)
    }

    /// With what somebody else has been through: whoever joins a household, or whoever one hears, as far as one
    /// hears him ([`crate::Heard`]).
    pub fn and(&self, other: &Risked, years: f64) -> Risked {
        let day = self.day.max(other.day);
        let (mine, theirs) = (self.on(day, years), other.on(day, years));
        Risked { risked: mine.risked + theirs.risked, lost: mine.lost + theirs.lost, day }
    }

    pub fn part(&self, share: f64) -> Risked { Risked { risked: self.risked * share, lost: self.lost * share, day: self.day } }
}

/// The one sum. All four in the same measure: pounds out for a year, or bills, or sales of a year.
pub fn expects_to_lose(believed: f64, weight: f64, risked: f64, lost: f64) -> f64 {
    let (weight, risked) = (weight.max(0.0), risked.max(0.0));
    if weight + risked <= 0.0 { return believed; }
    ((believed * weight + lost) / (weight + risked)).max(0.0)
}

/// What somebody asks for a year without his coin: his patience, which is given, and beside it the fear
/// of not seeing it again, which is learnt. Stella, 24 December 2026: "fixed patience plus learned fear."
/// Whoever asks so much of a thing that may be lost any year gets his patience on the mean.
pub fn asks(patience: f64, fear: f64) -> f64 { patience + fear }

/// What somebody has been through, in the one form that everybody keeps: a few figures that fade, and
/// no diary.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lived {
    lost: [Risked; ON.len()],
    /// What came of the things that he began, by the kind of thing, beside what his sums had promised him.
    came: Vec<(Key, Outcome)>,
    /// What he has had an eye on lest it run short, in the order of [`Of`].
    short: Vec<(Of, Short)>,
}

impl Lived {
    /// He had so much out for so long (pounds times years), and has lost so many pounds of it.
    pub fn risks(&mut self, givens: &Givens, day: Day, on: On, risked: f64, lost: f64) { self.lost[on as usize].adds(day, givens.get(&REMEMBERS), risked, lost); }

    /// How much of a pound he reckons to lose in a year. `had` is all he owned before any of it was lost: whoever measured
    /// a loss by what it has left him would count it twice, and somebody who lost nearly all would never get over it.
    pub fn loses(&self, givens: &Givens, day: Day, on: On, believed: f64, had: f64) -> f64 {
        let years = givens.get(&REMEMBERS);
        self.lost[on as usize].expects(day, years, believed, had.max(1.0) * years)
    }

    /// All that he has lost, in whatever way, as far as he still remembers it: in pounds.
    pub fn lost_in_all(&self, givens: &Givens, day: Day) -> f64 { ON.iter().map(|on| self.lost(givens, day, *on)).sum() }

    /// What he has lost so, as far as he still remembers it: in pounds.
    pub fn lost(&self, givens: &Givens, day: Day, on: On) -> f64 { self.lost[on as usize].on(day, givens.get(&REMEMBERS)).lost }

    /// Of what he had been through so large a part goes with those who leave, with their coin.
    pub fn parts(&mut self, share: f64) -> Lived {
        let share = share.clamp(0.0, 1.0);
        // A hunger is no smaller for whoever stays because somebody has left with his coin.
        let goes = Lived { lost: self.lost.map(|r| r.part(share)), came: self.came.iter().map(|(k, o)| (*k, o.part(share))).collect(), short: Vec::new() };
        self.lost = self.lost.map(|r| r.part(1.0 - share));
        self.came.iter_mut().for_each(|c| c.1 = c.1.part(1.0 - share));
        goes
    }

    pub fn joins(&mut self, givens: &Givens, other: &Lived) {
        for (mine, theirs) in self.lost.iter_mut().zip(&other.lost) { *mine = mine.and(theirs, givens.get(&REMEMBERS)); }
        for (kind, theirs) in &other.came { hope::adds(&mut self.came, givens, *kind, theirs); }
    }

    /// Something of this kind that he began had so many pounds in it for so long (pounds times years), and brought so much more than his sums had said, or
    /// less, as a part of the price that he had reckoned with ([`Outcome`]).
    pub fn sees(&mut self, givens: &Givens, day: Day, kind: Key, out: f64, beside: f64) { if out > 0.0 { hope::adds(&mut self.came, givens, kind, &Outcome::of(day, out, beside)); } }
    pub fn came(&self) -> &[(Key, Outcome)] { &self.came }

    /// One more week with a thing: the part of what he needed that the market alone would have given him, and
    /// how many times the usual it cost ([`Short::week`]). `years` is how long he goes by it.
    pub fn lives(&mut self, givens: &Givens, day: Day, years: f64, of: Of, had: f64, dear: f64) {
        let n = match self.short.binary_search_by_key(&of, |s| s.0) { Ok(n) => n, Err(n) => { self.short.insert(n, (of, Short::default())); n } };
        self.short[n].1.week(givens, day, years, had, dear);
    }

    pub fn short_of(&self, of: Of) -> Option<&Short> { self.short.binary_search_by_key(&of, |s| s.0).ok().map(|n| &self.short[n].1) }

    /// How often he reckons that a thing will run short, for how long and at what price. `heard` is what he thought of it
    /// before he had seen anything.
    pub fn reckons(&self, givens: &Givens, of: Of, heard: &Lacks) -> Lacks { self.short_of(of).map_or(*heard, |s| s.expects(givens, heard)) }

    /// What others have run short of, as so large a part of all he has in mind: of those who join a household by
    /// their heads, and of the parents for those who set up for themselves.
    pub fn hears(&mut self, other: &Lived, part: f64) {
        for (of, theirs) in &other.short {
            match self.short.binary_search_by_key(of, |s| s.0) {
                Ok(n) => self.short[n].1.hears(theirs, part),
                Err(n) => self.short.insert(n, (*of, theirs.part(part))),
            }
        }
        // And of what they never had an eye on he knows a little less than before.
        if part >= 1.0 { self.short.retain(|s| other.short_of(s.0).is_some()); }
        for (_, mine) in self.short.iter_mut().filter(|s| other.short_of(s.0).is_none()) { mine.dims(1.0 - part.clamp(0.0, 1.0)); }
    }

    /// So much of what he ran short of is told to his children.
    pub fn told(&self, share: f64) -> Lived { Lived { lost: Default::default(), came: Vec::new(), short: self.short.iter().map(|(of, s)| (*of, s.part(share))).collect() } }

    /// For whoever adds up what many have been through ([`crate::Tells`]).
    pub fn shorts(&self) -> &[(Of, Short)] { &self.short }
    pub fn risked(&self, on: On) -> Risked { self.lost[on as usize] }

    /// What he no longer has any use for he forgets.
    pub fn forgets(&mut self, keeps: impl Fn(Of) -> bool) { self.short.retain(|s| keeps(s.0)); }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten people who have run short of yarn and ninety who never had an eye on it are the same hundred, whoever moves in with whom.
    #[test]
    fn who_moves_in_with_whom_does_not_matter() {
        let givens = Givens::default();
        let (yarn, mut ten) = (Of::Good(GoodId(3)), Lived::default());
        for week in 0..30 { ten.lives(&givens, Day(7 * week), 10.0, yarn, if week % 10 < 3 { 0.0 } else { 1.0 }, 2.0); }
        let ninety = Lived::default();
        let (mut stay, mut come) = (ten.clone(), ninety.clone());
        stay.hears(&ninety, 0.9);
        come.hears(&ten, 0.1);
        let seen = |l: &Lived| l.short_of(yarn).map(|s| s.seen().map(|x| (x * 1e4).round()));
        assert!(seen(&stay).is_some_and(|s| s[1] > 0.0));
        assert_eq!(seen(&stay), seen(&come));
    }
}
