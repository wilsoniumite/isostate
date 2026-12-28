//! What living costs in a town, linked from year to year.
//!
//! "Do we live better than we did as children?" asks for a measure that outlasts prices. The
//! cost of the barest living is none: three quarters of it is the cheapest loaf, and when
//! bread halves nobody lives half as well again. So every want counts here by what the town
//! spends on it. What that is changes over the centuries, and a basket of 1750 would miss
//! nearly everything a household of 1950 pays for, so once a year it is looked at afresh and
//! the new year is linked to the old one. Within a year prices are held against the means of the
//! year before the last link, prices and parts of the purse alike. A price that goes up and comes
//! down again then leaves no trace, and no single week decides what a whole year is held against: a
//! week in which nothing was to be had for pleasure but a gold watch once made living ten times as
//! cheap for the year after.
//!
//! One unit is what the barest living bought in the town's first year of markets. During that
//! year it is only being found out: prices are guesses at first and jump about.

use base::*;
use serde::{Deserialize, Serialize};

/// What a labourer's day bought in the whole country in the first year of a game, which is the 1 that
/// everybody is told of. While that year lasts it is the mean of the days so far.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct First {
    begun: Option<Day>,
    buys: f64,
    days: f64,
}

impl First {
    /// What it buys today in each town, and how many people live there.
    pub fn day(&mut self, day: Day, towns: impl Iterator<Item = (f64, f64)>) {
        if self.begun.is_some_and(|b| day.years_since(b) >= 1.0) { return; }
        let (sum, people) = towns.filter(|t| t.0 > 0.0).fold((0.0, 0.0), |(s, n), (buys, p)| (s + buys * p, n + p));
        if people <= 0.0 { return; }
        self.begun.get_or_insert(day);
        self.days += 1.0;
        self.buys += (sum / people - self.buys) / self.days;
    }
    pub fn beside(&self, buys: f32) -> f32 { if self.buys > 0.0 { (buys as f64 / self.buys) as f32 } else { 0.0 } }
}

/// What an ordinary home has here: bare livings of the middle couple of the country in the first year of a game ([`crate::couples::ordinary`]).
/// Afterwards it stays, and people marry sooner or later by whether they come to live better or worse than that.
///
/// The first evening alone does not tell it. What people have then stands in a plan, and nobody has lived it: a year
/// later the middle home had half as much again on planet 7, and would have counted as rich in all years to come. How
/// their parents lived is told after a year as well.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Ordinary { begun: Option<Day>, ln: f64, days: f64 }

impl Ordinary {
    /// Is it still being found out?
    pub fn asks(&self, day: Day) -> bool { self.begun.is_none_or(|b| day.years_since(b) < 1.0) }
    /// So many couples have so much today, the logarithms of it added up.
    pub fn day(&mut self, day: Day, (sum, couples): (f64, f64)) {
        if couples <= 0.0 { return; }
        self.begun.get_or_insert(day);
        self.days += 1.0;
        self.ln += (sum / couples - self.ln) / self.days;
    }
    /// Bare livings; nought before anybody has said.
    pub fn home(&self) -> f64 { if self.days > 0.0 { maths::exp(self.ln) } else { 0.0 } }
}

/// How the cost of a living moves in the whole region, year on year. People go by what they have seen for a long time, so one dear
/// harvest hardly shows in it, and prices that have risen for ten years do.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Dearer { pub a_year: f64 }

impl Dearer {
    /// Each town adds up its year on a day of its own, and holds it against the year before: so no harvest and no season shows in
    /// it that is not there again the next year. `towns` are those whose year is over today, with how far the cost of a living
    /// has moved and how many people live there; `all` are all people of the region, and `over` the years that people look back on.
    pub fn day(&mut self, towns: impl Iterator<Item = (f64, f64)>, all: f64, over: f64) {
        if all <= 0.0 { return; }
        for (moved, people) in towns { self.a_year += (moved - self.a_year) * people / all / over.max(1.0); }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Living {
    /// How far the logarithm moved from the year before last to the last one, if that was added up this week.
    moved: Option<f64>,
    /// The logarithm of pounds a year for one unit, now and at the last link.
    ln: f64,
    ln_linked: f64,
    /// Weeks of the first year that the unit is the mean of, and when they began.
    weeks: f64,
    begun: Option<Day>,
    /// None while the first year lasts.
    linked: Option<Day>,
    wants: Vec<Link>,
}

/// One want at the last link.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
struct Link {
    /// Pounds for a unit of it, and its part of what was spent.
    price: f64,
    part: f64,
    /// Pounds when it was last to be had, for weeks in which it is not.
    last: f64,
    /// Since the last link: the mean logarithm of the price in the weeks in which it was to be had, how
    /// many those were, and the mean of its part over all weeks.
    ln_mean: f64,
    had: f64,
    part_mean: f64,
    weeks: f64,
}

impl Link {
    fn week(&mut self, price: f64, part: f64) {
        self.weeks += 1.0;
        self.part_mean += (part - self.part_mean) / self.weeks;
        if price > 0.0 {
            self.had += 1.0;
            self.ln_mean += (maths::ln(price) - self.ln_mean) / self.had;
            self.last = price;
        }
    }
    /// How far the cost of a living moves if this want costs and counts so much.
    fn moves(&self, price: f64, part: f64) -> f64 {
        if self.price > 0.0 && price > 0.0 { 0.5 * (self.part + part) * maths::ln(price / self.price) } else { 0.0 }
    }
}

impl Living {
    /// Once a week. `bare` is what the least of everything costs in a year; `now` holds for
    /// each want pounds for a unit and its part of all spending.
    pub fn week(&mut self, day: Day, bare: f64, now: &[(f64, f64)]) {
        self.wants.resize(now.len(), Link::default());
        self.moved = None;
        for (w, &(price, part)) in self.wants.iter_mut().zip(now) { w.week(price, part); }
        let Some(linked) = self.linked else {
            if bare > 0.0 {
                let begun = *self.begun.get_or_insert(day);
                self.weeks += 1.0;
                self.ln += (maths::ln(bare) - self.ln) / self.weeks;
                if day.years_since(begun) >= 1.0 {
                    (self.ln_linked, self.linked) = (self.ln, Some(day));
                    self.link();
                }
            }
            return;
        };
        // Something that could not be had at the last link counts from here on.
        for (w, &(price, part)) in self.wants.iter_mut().zip(now).filter(|(w, now)| w.price <= 0.0 && now.0 > 0.0) { (w.price, w.part) = (price, part); }
        if day.years_since(linked) >= 1.0 {
            // What the year cost as a whole, held against the year before.
            let moved = self.wants.iter().filter(|w| w.had > 0.0).map(|w| w.moves(maths::exp(w.ln_mean), w.part_mean)).sum::<f64>();
            self.ln_linked += moved;
            self.moved = Some(moved);
            self.linked = Some(day);
            self.link();
        }
        self.ln = self.ln_linked + self.wants.iter().zip(now).map(|(w, now)| w.moves(w.last, now.1)).sum::<f64>();
    }
    /// How far the cost of a living moved from one year to the next, in the week in which that is added up.
    pub fn moved(&self) -> Option<f64> { self.moved }

    /// The year that is over is what the next one is held against. What was not to be had in all of it stays
    /// as it was.
    fn link(&mut self) {
        for w in &mut self.wants {
            if w.had > 0.0 { w.price = maths::exp(w.ln_mean); }
            w.part = w.part_mean;
            (w.ln_mean, w.had, w.part_mean, w.weeks) = (0.0, 0.0, 0.0, 0.0);
        }
    }

    /// Pounds a year for one unit. None where nothing has ever been for sale.
    pub fn cost(&self) -> Option<f64> {
        self.begun.map(|_| maths::exp(self.ln))
    }

    /// How many units so many pounds a year buy for each of so many grown people.
    pub fn buys(&self, pounds: f64, mouths: f64) -> Option<f64> {
        self.cost().map(|unit| pounds / (unit * mouths).max(1e-12))
    }
}
