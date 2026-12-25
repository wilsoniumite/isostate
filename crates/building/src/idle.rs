//! A site that waits for something nobody has. Its coin does not wait with it.
//!
//! Most of what lies in the purse of a row without doors is the pay of masons who will not come before the doors
//! do. A builder of 1750 did not keep that in the chest on the site: he paid as the work went on, and until
//! then the coin was at home or out with a neighbour. So whoever cannot go on within the season pays back what
//! he was lent, takes home the rest, and keeps on the site only what the thing itself will cost, so that he
//! still stands in the line for it. When it is to be had he puts in what is wanting, like any owner whose purse
//! on the site runs low (`Project::ask_the_owner`).
//!
//! And the longer the line, the less the walls are worth to him ([`Project::late_years`]). Whoever would get more
//! for them as they stand sells, and so does an owner of houses who has run out of coin. They stand in the
//! street for whoever builds such houses next (`ruins`).

use crate::bill::{CRUMB, UNIT, put};
use crate::project::{Phase, Project, Today, tag};
use crate::{given, prices};
use base::*;
use board::{Look, ProjectWhat, Tray};
use books::{BookAct, Terms, Why};

impl Project {
    /// What the work still takes of each good beyond what lies in its yard.
    fn still_lacks(&self, look: &Look) -> Vec<(GoodId, f64)> {
        let mut all: Vec<(GoodId, f64)> = Vec::new();
        for s in self.stages.iter().filter(|s| !s.is_done()) { for (g, n) in &s.goods { put(&mut all, *g, n * (1.0 - s.done)); } }
        all.retain_mut(|(g, n)| {
            let whole = *n;
            *n -= self.yard.map_or(0.0, |y| look.books.has(y, *g).to_f64());
            *n > UNIT.max(whole * CRUMB)
        });
        all
    }

    /// Goods without which the work would stop, which it has not got and nobody here sells, brings or could make in
    /// time: how much of each, and what one would cost.
    pub(crate) fn nowhere(&self, look: &Look, today: &Today) -> Vec<(GoodId, f64, f64)> {
        let far = self.still_lacks(look).into_iter().filter(|(g, _)| !today.has(look, self.town, *g));
        far.filter_map(|(g, n)| Some((g, n, prices::good(look, self.town, g)? * (1.0 + look.given(&given::HAGGLES))))).collect()
    }

    /// Lenders are paid first, and what is left goes to whoever put it in. That is a family, the farms, or whoever
    /// builds houses. A works that is only being built has no other use for its coin, and what a hall has set aside
    /// for something is paid out for nothing else.
    pub(crate) fn sends_home(&mut self, look: &Look, tray: &mut Tray, nowhere: &[(GoodId, f64, f64)]) {
        // Less than that is not worth the walk.
        const A_POUND: f64 = 1.0;
        let Some(purse) = self.purse else { return };
        let has_a_home = matches!(self.plan.for_whom, Party::Group(_) | Party::Farms(_)) || self.can_be_sold() && !self.for_all();
        if purse == self.plan.purse || !has_a_home || self.is_ordered(look) { return; }
        let keeps = nowhere.iter().map(|(_, n, each)| n * each).sum::<f64>() + self.arrears(look);
        let mut goes = Coin::from_f64((look.books.can_pay(purse).to_f64() - keeps).max(0.0));
        if goes.to_f64() < A_POUND { return; }
        for deal in look.books.owes(self.party()) {
            let Terms::Loan { owed, .. } = look.books.deal(deal).terms else { continue };
            let pays = goes.min(owed);
            if !pays.is_some() { continue; }
            tray.book(self.party(), tag::OTHER, BookAct::Settle { deal, coin: pays });
            goes -= pays;
        }
        if !goes.is_some() { return; }
        tray.book(self.party(), tag::OTHER, BookAct::Pay { from: purse, to: self.plan.purse, most: goes, why: Why::Founded });
        self.paid_in = (self.paid_in - goes).at_least_none();
        self.fresh = true;
    }

    /// Years by which the work will be later than its own weeks, as far as the joiner and the glazier can say:
    /// until the last of what it lacks has come. Nobody reckons further than he would go on hoping.
    pub(crate) fn late_years(&self, look: &Look) -> f64 {
        let wait = self.still_lacks(look).into_iter().map(|(g, n)| cost::months_to_have(look, self.town, g, n, 0.0)).fold(0.0, f64::max) / 12.0;
        (wait - self.weeks_left() / 52.0).clamp(0.0, look.given(&given::HOPES))
    }

    /// Houses can be sold as they stand, to somebody who builds such houses. A mine or half a bridge finds nobody.
    pub(crate) fn can_be_sold(&self) -> bool { matches!(self.plan.what, ProjectWhat::Homes { street: Some(_), .. }) }

    /// Pounds that somebody would give for the walls as they are.
    pub(crate) fn walls_bring(&self, look: &Look) -> f64 { if self.can_be_sold() { self.spent.to_f64() * look.given(&given::RUIN_PRICE) } else { 0.0 } }

    /// It stands still because nobody has any coin for it: not its lender and not its owner, who has been
    /// asked since.
    pub(crate) fn has_run_dry(&self) -> bool { self.phase == Phase::Stopped && self.why.as_ref().is_some_and(|w| w.word == Word::new("building.stopped.no_coin")) }
}
