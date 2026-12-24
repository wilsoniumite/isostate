//! Once a year every plan is read again, by what is still to be paid and not by what has
//! been spent. Bricks that were dear are laid and gone; the question is only whether the
//! rest is worth its cost. So a work that is nearly done is nearly always finished, and
//! one that has hardly begun stops first when coin gets dear.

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
        let pays = self.worth_to_owners(look) >= rest;
        match (self.phase, pays) {
            (Phase::Gathering, false) => {
                self.over = Some(Over::GivenUp(Said::new("building.why.too_dear").with(Arg::Coin(Coin::from_f64(rest)))));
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
        if self.phase == Phase::Stopped && look.day.years_since(self.moved) > look.given(&given::HOPES) {
            let why = self.why.clone().unwrap_or_else(|| Said::new("building.why.no_hope"));
            self.over = Some(Over::GivenUp(why));
        }
    }

    /// Somebody who has a say wants it stopped, or taken up again, or given up. What they
    /// want stands in `how`; the words are for people.
    pub fn halt(&mut self, look: &Look, tray: &mut Tray, how: Halt, why: Said) {
        if matches!(self.phase, Phase::Ending(_)) { return; }
        match (how, self.phase) {
            (Halt::GoOn, _) => {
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
