//! What something is worth: what it will earn, against what it would cost to build again.
//! The sum is one, and each who does it puts in what they themselves expect.

use crate::Hope;
use base::*;

/// Steps in which the return on an outlay is closed in on. Each halves what is unknown, so
/// this is far finer than anybody's hopes.
const STEPS: usize = 48;

impl Hope {
    /// The same hope at another patience.
    fn at(&self, rate: f64) -> f64 {
        // Income that grows is the same as income that waits less.
        let grows = self.grows.max(-0.99);
        let less = (1.0 + rate) / (1.0 + grows) - 1.0;
        let income = self.a_year.0 / (1.0 + grows) * maths::annuity(less, self.years.max(0.0));
        let wait = self.wait.max(0.0);
        let scrap = if self.scrap == 0.0 { 0.0 } else { self.scrap * maths::discount(rate, wait + self.years.max(0.0)) };
        income * maths::discount(rate, wait) + scrap
    }

    pub(crate) fn now(&self) -> f64 {
        self.at(self.patience.max(-0.99))
    }

    /// The patience at which it would just be worth what was laid out.
    pub(crate) fn returns(&self, outlay: f64) -> f64 {
        if !self.a_year.is_some() && self.scrap <= 0.0 {
            return -1.0;
        }
        let outlay = outlay.max(1.0 / ONE as f64);
        // Worth falls as the rate climbs. Find a rate that is too high, then close in.
        let (mut low, mut high) = (-0.99, 1.0);
        while self.at(high) > outlay && high < 1e9 {
            low = high;
            high *= 4.0;
        }
        if self.at(low) < outlay {
            // Not even the coin comes back.
            return -1.0;
        }
        for _ in 0..STEPS {
            let middle = 0.5 * (low + high);
            if self.at(middle) > outlay { low = middle } else { high = middle }
        }
        0.5 * (low + high)
    }
}

/// The least of what was paid, what it would cost to build again as worn as it is, and what
/// it will earn.
///
/// Each of the three guards against another: a plant bought at the height of a boom, one
/// that nobody would build again, and one that is dear to build and earns nothing.
pub(crate) fn pledge(paid: f64, again: f64, worn: f64, hope: &Hope) -> f64 {
    let as_worn = again * (1.0 - worn.clamp(0.0, 1.0));
    paid.min(as_worn).min(hope.now()).max(0.0)
}
