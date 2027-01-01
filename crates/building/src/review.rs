//! Once a year every plan is read again, by what is still to be paid and not by what has
//! been spent. Bricks that were dear are laid and gone; the question is only whether the
//! rest is worth its cost. So a work that is nearly done is nearly always finished, and
//! one that has hardly begun stops first when coin gets dear.
//!
//! What a law has ordered is not weighed so (`Halt::Must`). When it turns out dearer it is drawn up again
//! of whatever is cheapest now, and what that still costs more is set aside for it by whoever pays.
//!
//! A row of houses can be sold as it stands. So whoever builds one goes on only while he gains more by it than the
//! walls would fetch, and he counts for how long the joiner will keep him waiting. An owner who has had no coin for
//! it for a year sells as well. Then the walls stand in the street for whoever builds such houses next (`ruins`).

use crate::bill::{CRUMB, UNIT, put};
use crate::project::{Over, Phase, Project};
use crate::{begin, given};
use base::*;
use board::{Halt, Look, ProjectWhat, Tray};

impl Project {
    pub fn read_again(&mut self, look: &Look, tray: &mut Tray) {
        let begun = matches!(self.phase, Phase::Rising | Phase::Stopped);
        if !begun {
            // Still on paper: anybody would begin with the prices of today.
            self.draw_again(look);
            if let Some((pays, court)) = begin::asks(look, &self.plan, &self.ground.works) {
                self.ground.pays = pays;
                self.ground.needs_court = court;
            }
            if look.day - self.since > look.given(&given::WAITS) as i32 {
                self.over = Some(Over::GivenUp(Said::new("building.why.no_lender")));
                return;
            }
        }
        let rest = self.still_to_pay(look);
        self.bill = self.spent.to_f64() + rest;
        self.fresh = true;
        // What he gains by going on he has only when the doors have come, for until then he lays out nothing more. The
        // walls he could sell today.
        let gains = (self.worth_to_owners() - rest) * maths::pow(1.0 + self.patience(), -self.late_years(look));
        let sells = if begun && self.can_be_sold() { self.spent.to_f64() * look.given(&given::RUIN_PRICE) } else { 0.0 };
        let pays = gains >= sells || self.is_ordered(look) && self.costs_more(look);
        match (self.phase, pays) {
            (Phase::Gathering, false) => {
                self.over = Some(Over::GivenUp(Said::new("building.why.too_dear").with(Arg::Coin(Coin::from_f64(rest)))));
            }
            (Phase::Rising | Phase::Stopped, false) if self.can_be_sold() => {
                self.over = Some(Over::GivenUp(Said::new("building.why.sold_as_it_stands").with(Arg::Coin(Coin::from_f64(rest)))));
            }
            (Phase::Rising, false) => {
                self.halted = true;
                self.stop(look, tray, Said::new("building.stopped.not_worth_the_rest").with(Arg::Coin(Coin::from_f64(rest))));
            }
            (Phase::Stopped, true) if self.halted && self.why.as_ref().is_some_and(|w| w.word == Word::new("building.stopped.not_worth_the_rest")) => {
                // What stopped it was the price of the rest, and that has come down.
                self.halted = false;
                self.moved = look.day;
                self.phase = Phase::Rising;
                self.why = None;
            }
            _ => {}
        }
        // Neither he nor any lender has had coin for it since it stopped. Somebody else may.
        if self.over.is_none() && self.can_be_sold() && self.has_run_dry(look) { self.over = Some(Over::GivenUp(Said::new("building.stopped.no_coin"))); }
        if self.over.is_none() && self.phase == Phase::Stopped && look.day.years_since(self.moved) > look.given(&given::HOPES) {
            let why = self.why.clone().unwrap_or_else(|| Said::new("building.why.no_hope"));
            self.over = Some(Over::GivenUp(why));
        }
    }

    /// What the work still takes of each good beyond what lies in its yard.
    pub(crate) fn still_lacks(&self, look: &Look) -> Vec<(GoodId, f64)> {
        let mut all: Vec<(GoodId, f64)> = Vec::new();
        for s in self.stages.iter().filter(|s| !s.is_done()) { for (g, n) in &s.goods { put(&mut all, *g, n * (1.0 - s.done)); } }
        all.retain_mut(|(g, n)| {
            let whole = *n;
            *n -= self.yard.map_or(0.0, |y| look.books.has(y, *g).to_f64());
            *n > UNIT.max(whole * CRUMB)
        });
        all
    }

    /// Years by which the work will be later than its own weeks, as far as the joiner and the glazier can say:
    /// until the last of what it lacks has come. Nobody reckons further than he would go on hoping.
    fn late_years(&self, look: &Look) -> f64 {
        let wait = self.still_lacks(look).into_iter().map(|(g, n)| cost::months_to_have(look, self.town, g, n, 0.0)).fold(0.0, f64::max) / 12.0;
        (wait - self.weeks_left() / rate::WEEKS_IN_YEAR).clamp(0.0, look.given(&given::HOPES))
    }

    /// Houses can be sold as they stand, to somebody who builds such houses. A mine or half a bridge finds nobody.
    fn can_be_sold(&self) -> bool { matches!(self.plan.what, ProjectWhat::Homes { street: Some(_), .. }) }

    /// It has stood still for long because nobody has any coin for it: not its lender and not its owner, who has
    /// been asked each month.
    fn has_run_dry(&self, look: &Look) -> bool {
        self.phase == Phase::Stopped && look.day.years_since(self.moved.max(self.asked)) > look.given(&given::RUN_DRY) && self.why.as_ref().is_some_and(|w| w.word == Word::new("building.stopped.no_coin"))
    }

    /// Does a law want it? Whoever pays for it says so every month for as long as that law stands.
    pub(crate) fn is_ordered(&self, look: &Look) -> bool {
        const TWO_MONTHS: i32 = 62;
        self.must.is_some_and(|day| look.day - day <= TWO_MONTHS)
    }

    /// Of what a law wants: the cheapest plan of today, and a larger sum for it each year if that is not
    /// enough. Lenders read there what stands behind their loan.
    fn costs_more(&mut self, look: &Look) -> bool {
        self.draw_again(look);
        self.sets_aside(self.still_to_pay(look) / self.worth_to_owners().max(1e-9));
        self.bill = self.spent.to_f64() + self.still_to_pay(look);
        true
    }

    /// So many times what was meant to be laid by for it a year, if that is more.
    pub(crate) fn sets_aside(&mut self, times: f64) {
        if times > 1.0 && times.is_finite() { self.plan.a_year = (self.plan.a_year.to_f64() * times).kept().max(self.plan.a_year); }
    }

    /// Somebody who has a say wants it stopped, or taken up again, or given up. What they
    /// want stands in `how`; the words are for people.
    pub fn halt(&mut self, look: &Look, tray: &mut Tray, how: Halt, why: Said) {
        if matches!(self.phase, Phase::Ending(_)) { return; }
        if how == Halt::Must { self.must = Some(look.day); }
        match (how, self.phase) {
            // It may wait for nails or for coin. It does not wait for being worth it.
            (Halt::Must, _) if !self.halted => {}
            (Halt::GoOn | Halt::Must, _) => {
                self.halted = false;
                self.moved = look.day;
                if self.phase == Phase::Stopped { self.phase = Phase::Rising; }
                self.why = None;
                self.fresh = true;
            }
            (Halt::Stop, Phase::Rising) => {
                self.halted = true;
                self.stop(look, tray, why);
            }
            // It stands still already. From now on it does so because somebody said so.
            (Halt::Stop, Phase::Stopped) => {
                self.halted = true;
                self.why = Some(why);
                self.fresh = true;
            }
            // What is only a plan is not stopped but dropped.
            (Halt::GiveUp | Halt::Stop, _) => self.over = Some(Over::GivenUp(why)),
        }
    }
}
