//! What others owe to somebody who was wrong.
//!
//! Somebody opens a pit against all sums. It sells too little at too low a price and ruins him, and goes on under somebody who had it for
//! nothing. Now coal is cheap, and a furnace pays that nobody would have built before. Nothing here makes that happen. It only notices it
//! once, a year or more after the second works was begun, and tells it. Cheap is what sells for less than it would cost to make, plant and
//! all, by the sum of whoever built it: nobody would build it for that. And it has to make as much as the other uses, or that one lives on
//! somebody else.

use crate::Works;
use crate::begin::weight;
use crate::demand::reach;
use crate::given::*;
use crate::memory::{Origin, Workplace};
use crate::page::hands;
use base::*;
use board::{Happening, Look, Thing, Tray, What};

impl Works {
    /// A works that does well, on the day of its large decisions: is one of the things that cost it most sold near by from a
    /// folly that ruined whoever built it?
    pub(crate) fn lives_on_a_folly(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        let w = &self.works[id];
        if !w.stands() || w.is_cold() || look.day - w.founded < base::calendar::DAYS_IN_YEAR || w.accounts.earns() <= w.standing() * w.mind.patience { return; }
        // Pounds a week, and measures.
        let (mut buys, mut uses): (Vec<(GoodId, f64)>, Vec<(GoodId, f64)>) = Default::default();
        for l in w.lines.iter().filter(|l| l.cold.is_none()) {
            for (good, much) in &l.sum.takes {
                crate::memory::put(&mut buys, *good, l.runs * much * crate::memory::of(&l.sum.at, *good));
                crate::memory::put(&mut uses, *good, l.runs * much);
            }
        }
        buys.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        buys.truncate(look.given(&MAKES_ITSELF).max(1.0) as usize);
        let paid = |good: GoodId| { let l = &look.board.wares[(w.town, look.facts.find.good_ware[good])]; l.price.and(l.going).or(l.price).map(Price::to_f64) };
        let sells_cheaply = |f: &Workplace, o: &Origin| paid(f.good).is_some_and(|p| p < o.costs) && f.makes_a_week(f.good, look.facts) >= crate::memory::of(&uses, f.good).max(1e-9);
        let is_one = |o: &WorksId| {
            let f = &self.works[*o];
            f.stands() && !f.is_cold() && f.founded < w.founded && buys.iter().any(|b| b.0 == f.good) && f.origin.is_some_and(|x| x.daring.against_the_sums() && x.ruined.is_some() && !x.thanked && sells_cheaply(f, &x))
        };
        let Some(folly) = reach(look, w.town).into_iter().flat_map(|t| self.works_in(t).iter().copied()).find(is_one) else { return };
        let (town, large) = (w.town, hands(w, look));
        let f = &mut self.works[folly];
        let Some(o) = &mut f.origin else { return };
        o.thanked = true;
        let by = match o.by { Party::Firm(x) => Arg::Firm(x), Party::Group(x) => Arg::Group(x), _ => return };
        tray.tell(Happening {
            day: look.day,
            what: What::FollyFed,
            of: vec![Thing::Works(folly), Thing::Town(f.town), Thing::Works(id), Thing::Good(f.good)],
            at: Some(f.at),
            said: Said::new("works.folly_feeds").with(Arg::Works(folly)).with(Arg::Good(f.good)).with(Arg::Works(id)).with(Arg::Town(town)),
            because: Some(Said::new("works.why.folly").with(by).with(Arg::Day(o.on)).with(Arg::Coin(Coin::from_f64(o.outlay)))),
            weight: weight(large).max(1.0),
        });
    }
}
