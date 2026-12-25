//! Once a year every plan is read again, by what is still to be paid and not by what has
//! been spent. Bricks that were dear are laid and gone; the question is only whether the
//! rest is worth its cost. So a work that is nearly done is nearly always finished, and
//! one that has hardly begun stops first when coin gets dear.
//!
//! What a law has ordered is not weighed so (`Halt::Must`). When it turns out dearer it is drawn up again
//! of whatever is cheapest now, and what that still costs more is set aside for it by whoever pays.

use crate::project::{Over, Phase, Project};
use crate::{begin, given};
use base::*;
use board::{Halt, Look, Tray};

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
        // The house is worth less the longer its doors keep it waiting, and he lays out the rest only to have
        // more of it than the walls would fetch as they stand.
        let late = maths::pow(1.0 + self.patience(), -self.late_years(look));
        let sells = if begun { self.walls_bring(look) } else { 0.0 };
        let pays = self.worth_to_owners(look) * late >= rest + sells || self.is_ordered(look) && self.costs_more(look);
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
                self.sends_home(look, tray, false);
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
        if self.over.is_none() && self.can_be_sold() && self.has_run_dry() { self.over = Some(Over::GivenUp(Said::new("building.stopped.no_coin"))); }
        if self.over.is_none() && self.phase == Phase::Stopped && look.day.years_since(self.moved) > look.given(&given::HOPES) {
            let why = self.why.clone().unwrap_or_else(|| Said::new("building.why.no_hope"));
            self.over = Some(Over::GivenUp(why));
        }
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
        self.sets_aside(self.still_to_pay(look) / self.worth_to_owners(look).max(1e-9));
        self.bill = self.spent.to_f64() + self.still_to_pay(look);
        true
    }

    /// So many times what was meant to be laid by for it a year, if that is more.
    pub(crate) fn sets_aside(&mut self, times: f64) {
        if times > 1.0 && times.is_finite() { self.plan.a_year = Coin::from_f64(self.plan.a_year.to_f64() * times).max(self.plan.a_year); }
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
