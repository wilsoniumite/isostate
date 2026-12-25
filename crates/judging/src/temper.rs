//! What somebody is like, drawn once for life.
//!
//! # Hopes
//!
//! Everybody is wrong about what will come of a thing that is not there yet, and each in his own way for as long as he
//! lives: one thinks better of all he touches than it deserves and another worse, and one swears by coal and
//! another by cloth. So whoever founds something reckons with what his sums say, times what he hopes of such things
//! ([`Temper::hopes_of`]). Most of the time that is only a mistake. Now and then it opens a pit that ought not to pay, coal gets
//! cheap, and something can be built of which nobody had thought before.
//!
//! How much people hope on the whole is written nowhere. On the first day it lies round the plain sum. After that failure
//! sorts them: who hopes too much loses his coin, and who hopes too little founds nothing and grows no richer. And what
//! came of the works of others is told, beside what their founders' sums had said ([`crate::Outcome`]): that moves everybody who
//! hears of it, for as long as it is remembered. A temper it moves in nobody.
//!
//! (Until 25 December 2026 the young took after somebody who had done well before their eyes. That was a first bit of the same: hopes that went over
//! from one to another. But a temper is for life, and what was copied into it did not fade, nor did it matter what had been founded or whether
//! it had come out better than the sums or only well.)

use crate::{HOPES_DIFFER, UNLIKE};
use base::*;
use market::Habit;
use serde::{Deserialize, Serialize};

/// One for one person, whether he saves, lets a house or founds a mill. Nothing that happens changes it:
/// what changes with what happens is a memory ([`crate::Lived`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Temper {
    /// How patient, and what somebody goes by when he reckons with a price.
    pub habit: Habit,
    /// How much of what he can spare he puts into one thing, beside what is usual: 1 is the middle.
    pub bold: f64,
    /// How much better than his sums he thinks that things will turn out, or how much worse: 1 believes the sums.
    pub hopes: f64,
    /// From this it is drawn what he thinks of one kind of thing and another beside that.
    pub leans: Key,
}

impl Temper {
    /// `who` is the luck of that person alone, and `waits` what people like him ask for a year of
    /// waiting, on the middle: a council less than a family (`cost::patience_of`).
    pub fn draw(givens: &Givens, who: Chance, waits: f64) -> Temper {
        let unlike = givens.get(&UNLIKE);
        Temper { habit: Habit::draw(givens, who.why("habit"), waits, unlike), bold: who.why("bold").around(1.0, unlike), hopes: half(givens, who.why("hopes")), leans: Key(who.why("leans").draw()) }
    }

    /// What he thinks a thing of some kind will fetch, beside what his sums say: 1.1 is a tenth more. `came` is by how much more, or less, such
    /// things have brought than the sums of their founders said, as far as he has heard and seen ([`crate::Heard::hopes`]).
    pub fn hopes_of(&self, givens: &Givens, kind: Key, came: f64) -> f64 {
        // Whoever was never drawn believes the sums.
        if self.hopes <= 0.0 { return 1.0; }
        self.hopes * half(givens, Chance::new(self.leans.0).who(kind)) * (1.0 + came).max(0.0)
    }

    /// What he asks a year for coin that he is sure to see again.
    pub fn patience(&self) -> f64 { self.habit.patience }
}

/// Half of what people are wrong by they are wrong about everything, and half about the kind of thing.
fn half(givens: &Givens, luck: Chance) -> f64 { luck.around(1.0, givens.get(&HOPES_DIFFER) / maths::sqrt(2.0)) }
