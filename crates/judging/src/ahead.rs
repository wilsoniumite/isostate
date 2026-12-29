//! What a thing will fetch later, and what it is therefore worth to keep it.
//!
//! A farmer with a full barn, a merchant beside a cheap stall and a man who thinks of planting an orchard ask
//! the same question, for another day each. What each of them knows is what it goes for these weeks and what it
//! has cost for as long as he remembers. A dear summer passes and so does a cheap one, so the further off the
//! day is the less he goes by this spring:
//!
//! ```text
//! usual x (now / usual) ^ e^(-years / SPELL)
//! ```
//!
//! `now` is what he makes of today's prices ([`market::Habit::expects`]), and `usual` the mean of the years that he has
//! seen, in the money of today: who remembers that wheat was two pounds remembers what all the rest cost then, and the board tells it so
//! (`WareLine::long`). Neither knows what the others are sowing. So when many of them see the same dear year they all plant for it and are
//! all wrong together, which is the cobweb of the textbooks and their own mistake.
//!
//! **What a sack is worth that is kept** is what it will fetch on the day on which it is sold, less the waiting, the rot
//! and the room until then:
//!
//! ```text
//! expected in T weeks x e^(-(waits + wastes) x T / 52)
//! ```
//!
//! The last sack is sold when all that lies there has been used, or, where that is sooner, when new corn is in; until then
//! all of them wait. Whoever sells one of the first gives up the same as whoever sells the last, so all are worth the same
//! today. That is why corn grows dearer from the harvest to the spring by what it costs to keep it, why a cheap year fills
//! the barns, and why a barn that is too full sells after all: more lies there, the last of it waits longer, and each
//! sack is worth less. And in a dear year `usual` is below `now`: whoever waits gets less for it, and the barns open.
//!
//! **Of what people live on everybody can see how much there is** ([`Lies::lacks`]): the ricks and barns of the town beside what it eats until there is more. If that is just
//! enough the last sack will cost what it usually does, however cheaply those have sold who needed coin for the rent. If there is less somebody will have to do without,
//! and it will be as dear as makes people and beasts eat so much less ([`crate::DO_WITHOUT`]): so the price rises in the autumn, when the harvest is seen to be
//! poor, and not when the barns are empty; pigs are killed while there is still bread, and what there is lasts. And if there is more it will be cheap by the same measure, or lies
//! until the next year.

use crate::{Costs, SPELL};
use base::*;
use market::{Habit, Seen};
use serde::{Deserialize, Serialize};

const WEEKS: f64 = calendar::DAYS_IN_YEAR as f64 / 7.0;

/// What somebody goes by who thinks of a later day: pounds that a thing fetches these weeks, as he sees it, and pounds that
/// it has cost for as long as he remembers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ahead { pub now: f64, pub usual: f64 }

impl Ahead {
    /// Out of what he can see of its price, in his own way. `cost` is what it costs him to make, for whoever makes it. None where
    /// there is nothing to go by.
    pub fn of(habit: &Habit, seen: &Seen, cost: Option<Price>) -> Option<Ahead> {
        let now = habit.expects(seen, cost)?.to_f64();
        // He has seen what is made cost more or less as the way of making it changed, so there he goes by that as well.
        let by = if seen.raw { &habit.raw } else { &habit.made };
        let (mut sum, mut weight) = (0.0, 0.0);
        for (price, w) in [(seen.long.or(seen.slow), by.slow), (cost, by.cost)] {
            if let Some(p) = price.map(Price::to_f64).filter(|p| *p > 0.0 && w > 0.0) { (sum, weight) = (sum + w * maths::ln(p), weight + w); }
        }
        Some(Ahead { now, usual: if weight > 0.0 { maths::exp(sum / weight) } else { now } })
    }

    fn at(&self, now_weighs: f64) -> f64 {
        if self.now <= 0.0 || self.usual <= 0.0 { return self.now.max(self.usual); }
        self.usual * maths::pow(self.now / self.usual, now_weighs)
    }

    /// What it will cost in so many years.
    pub fn in_years(&self, givens: &Givens, years: f64) -> f64 { self.at(maths::exp(-years.max(0.0) / givens.get(&SPELL).max(0.01))) }

    /// What it will cost on the mean from then on, for somebody who has the ground or the plant for good and counts what is
    /// far off for less, by what he asks for a year of waiting.
    pub fn from_then_on(&self, givens: &Givens, years: f64, waits: f64) -> f64 {
        let spell = givens.get(&SPELL).max(0.01);
        let waits = waits.max(1e-3);
        self.at(maths::exp(-years.max(0.0) / spell) * waits / (waits + 1.0 / spell))
    }

    /// What a measure of it is worth today to somebody who could keep it ([`Lies`]): pounds.
    ///
    /// With as much lying there as lasts until there is more, corn is dearest just before the harvest and cheapest after it, by what it
    /// costs to keep it for the year between, and what it usually costs is the mean of that. Everybody knows it. So only what it goes
    /// for beside the usual price of the season says whether the times are dear or cheap.
    pub fn to_keep(&self, givens: &Givens, costs: Costs, lies: Lies) -> f64 {
        let kept_for = |years: f64| maths::exp(-(costs.waits + costs.wastes).max(0.0) * years);
        let (until, years) = (lies.until.max(0.0) / WEEKS, lies.sold_in() / WEEKS);
        if !years.is_finite() { return 0.0; }
        let in_season = kept_for(until);
        // What spoils before there is more has no season.
        if in_season < 1e-3 { return self.now * kept_for(years); }
        // What it costs on the day before there is more.
        let last = self.usual / kept_for(0.5 * lies.every.max(0.0) / WEEKS);
        // Of what people live on everybody sees how much there is.
        let then = if lies.lacks > 0.0 { last * maths::pow(lies.lacks, 1.0 / givens.get(&crate::DO_WITHOUT).max(0.05)) } else { Ahead { now: self.now / in_season, usual: last }.in_years(givens, years) };
        let season = then * kept_for(years);
        // Or he keeps it for the next year, in the middle of which it fetches the usual price, and more where he sees that his neighbours have sown less
        // than is used.
        let next = until + 0.5 * lies.every.max(0.0) / WEEKS;
        let after = if lies.every > 0.0 && lies.grows > 0.0 { self.in_years(givens, next) / lies.grows * kept_for(next) } else { 0.0 };
        season.max(after)
    }
}

/// How much of a thing lies in a town, all barns together: so many weeks' use; weeks until more comes; and weeks from one time that
/// more comes to the next, nought for what comes in all the year round. And what the fields round it are to bear until then with what
/// will be left over, beside what goes in a year: 1 is as much as is used. And how many times what lies there, with what the carts will bring, would be used until
/// there is more, of all together that does as well: over 1 there is too little.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lies { pub weeks: f64, pub until: f64, pub every: f64, pub grows: f64, pub lacks: f64 }

impl Lies {
    /// Weeks until the last of it is sold.
    fn sold_in(&self) -> f64 { self.weeks.max(self.until).max(0.0) }
    /// The part of it that would still lie there when more comes.
    pub fn over(&self) -> f64 { if self.weeks > self.until { 1.0 - self.until.max(0.0) / self.weeks } else { 0.0 } }
}

/// What somebody brings to the market of a week out of a store that has to last.
#[derive(Clone, Copy, Debug)]
pub struct Store {
    /// What he could sell of it, and what all of it is that has to last, in measures.
    pub spare: Amount,
    pub all: f64,
    /// So much of it goes in a week if it is to last just until there is more.
    pub a_week: Amount,
    /// The part of all that lies in the town that will be over by then ([`Lies::over`]).
    pub over: f64,
    /// Pounds that a measure is worth to him if he keeps it ([`Ahead::to_keep`]), and what it goes for as he sees it.
    pub kept: f64,
    pub going: f64,
    /// For less than this he does not bring it at all.
    pub least: f64,
    /// The part of it that he has to turn into coin now, whatever it fetches: wages and rent are due.
    pub pressed: f64,
}

impl Store {
    /// What he asks for each part of it: measures, and pounds for one, the cheapest first.
    ///
    /// Nobody sells by the calendar. What would still lie there when more comes, and what a week takes before that, goes to
    /// whoever gives what it is worth to keep it. The rest is there as well, for more: with so much of it gone the weeks to
    /// come have as much less, and it grows dearer by that, by what people are known to pay when there is less
    /// ([`crate::DO_WITHOUT`]). So in a hungry month a barn opens by degrees.
    pub fn asks(&self, givens: &Givens) -> [(Amount, f64); 9] {
        let mut out = [(Amount::NONE, 0.0); 9];
        if !self.spare.is_some() { return out; }
        let over = self.over.clamp(0.0, 1.0);
        let pressed = self.spare.share(self.pressed.clamp(0.0, 1.0));
        out[0] = (pressed, (self.kept * givens.get(&crate::IN_A_HURRY)).max(self.least));
        let spare = self.spare - pressed;
        let going = self.going * givens.get(&crate::KEPT_WORTH);
        let brings = (spare.share(over) + self.a_week.share(1.0 - over)).min(spare);
        let mut left = brings;
        for (n, (share, of_going, kept)) in ALIKE.iter().enumerate() {
            let amount = if n + 1 == ALIKE.len() { left } else { brings.share(*share).min(left) };
            left -= amount;
            out[n + 1] = (amount, (going * of_going).max(self.kept * kept).max(self.least));
        }
        let rest = spare - brings;
        let bends = 1.0 / givens.get(&crate::DO_WITHOUT).max(0.05);
        let worth = self.kept.max(going);
        let (mut left, mut gone) = (rest, 0.0);
        for (n, share) in LATER.iter().enumerate() {
            let amount = if n + 1 == LATER.len() { left } else { rest.share(*share).min(left) };
            left -= amount;
            let missing = (gone + 0.5 * amount.to_f64()) / self.all.max(1e-9);
            gone += amount.to_f64();
            out[n + 5] = (amount, (worth * maths::pow((1.0 - missing).max(1e-3), -bends)).max(self.least));
        }
        out
    }
}

/// How unlike they are who stand behind one barn or one stall: shares of what is brought, the part of what he expects
/// today for which each lets it go, and the part of what it is worth if it is kept.
const ALIKE: [(f64, f64, f64); 4] = [(0.4, 0.6, 0.9), (0.3, 0.85, 1.0), (0.2, 1.0, 1.1), (0.1, 1.2, 1.2)];
/// Shares of what would be kept back, each dearer than the one before.
const LATER: [f64; 4] = [0.15, 0.25, 0.3, 0.3];
