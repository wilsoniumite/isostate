//! What living costs in a town, linked from year to year.
//!
//! "Do we live better than we did as children?" asks for a measure that outlasts prices. The
//! cost of the barest living is none: three quarters of it is the cheapest loaf, and when
//! bread halves nobody lives half as well again. So every want counts here by what the town
//! spends on it. What that is changes over the centuries, and a basket of 1750 would miss
//! nearly everything a household of 1950 pays for, so once a year it is looked at afresh and
//! the new year is linked to the old one. Within a year prices are held against those of the
//! last link. A price that goes up and comes down again then leaves no trace.
//!
//! One unit is what the barest living bought in the town's first year of markets. During that
//! year it is only being found out: prices are guesses at first and jump about.

use base::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Living {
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
}

impl Living {
    /// Once a week. `bare` is what the least of everything costs in a year; `now` holds for
    /// each want pounds for a unit and its part of all spending.
    pub fn week(&mut self, day: Day, bare: f64, now: &[(f64, f64)]) {
        let Some(linked) = self.linked else {
            if bare > 0.0 {
                let begun = *self.begun.get_or_insert(day);
                self.weeks += 1.0;
                self.ln += (maths::ln(bare) - self.ln) / self.weeks;
                if day.years_since(begun) >= 1.0 {
                    self.link(day, now);
                }
            }
            return;
        };
        self.wants.resize(now.len(), Link::default());
        let mut moved = 0.0;
        for (w, &(price, part)) in self.wants.iter_mut().zip(now) {
            if price > 0.0 {
                w.last = price;
                // Something that could not be had at the last link counts from here on.
                if w.price <= 0.0 {
                    (w.price, w.part) = (price, part);
                }
            }
            if w.price > 0.0 {
                moved += 0.5 * (w.part + part) * maths::ln(w.last / w.price);
            }
        }
        self.ln = self.ln_linked + moved;
        if day.years_since(linked) >= 1.0 {
            self.link(day, now);
        }
    }

    fn link(&mut self, day: Day, now: &[(f64, f64)]) {
        (self.ln_linked, self.linked) = (self.ln, Some(day));
        self.wants.resize(now.len(), Link::default());
        for (w, &(price, part)) in self.wants.iter_mut().zip(now) {
            if price > 0.0 {
                w.last = price;
            }
            (w.price, w.part) = (w.last, part);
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
