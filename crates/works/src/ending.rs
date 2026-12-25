//! How a works ends, passes to somebody else, or comes under another town.

use crate::Works;
use crate::begin::{own_deal, weight};
use crate::given::*;
use crate::sums::day_hours;
use crate::{road, water, week};
use base::*;
use board::{Happening, Look, Thing, Tray, What, WorksState};
use books::{BookAct, Terms, Why};
use land::{GroundAct, Use};
use market::Ask;

impl Works {
    /// The end of a works: whoever builds for it is called off, the ground is given back, what
    /// is in its store and its purse and what it owes goes to its firm, and a firm without any
    /// works is wound up.
    pub(crate) fn fold(&mut self, id: WorksId, to: Option<Party>, look: &Look, tray: &mut Tray) {
        let who = Party::Works(id);
        if self.works[id].state == WorksState::Gone { return; }
        // Builders who are called off bring back what they have left, and that takes them some
        // days.
        let waits = if self.works[id].coming.iter().any(|c| c.project.is_some()) { 10 } else { 2 };
        self.call_off(id, &Said::new("works.why.gone"), look, tray);
        let w = &mut self.works[id];
        crate::market_day::let_all_go(id, w, tray);
        crate::mend::sell_worn(id, w, look, tray);
        for line in std::mem::take(&mut w.lines) {
            let goods = crate::mend::all_of(look, w.town, &line, w.mind.patience);
            crate::mend::sell_old(id, w, &goods, look, tray);
        }
        w.mends.clear();
        w.for_sale = None;
        if let Some(site) = w.site.take() {
            tray.ground(who, 0, GroundAct::Leave { site, to: (Use::Idle, to.unwrap_or(Party::Nobody)) });
        }
        let was = w.state;
        w.change(WorksState::Gone, look.day);
        let (firm, town, at, small, good) = (w.firm, w.town, w.at, w.small, w.good);
        // Scrap and coin take their last way in some days, when everything that was asked
        // for until now has been done.
        self.leaving.push((look.day + waits, id));
        if let Some(list) = self.by_town.get_mut(town.index()) { list.retain(|x| *x != id); }
        let f = &mut self.firms[firm];
        f.works.retain(|x| *x != id);
        f.touched = look.day;
        if was == WorksState::Derelict && !small {
            tray.tell(Happening {
                day: look.day,
                what: What::WorksClosed,
                of: vec![Thing::Works(id), Thing::Town(town), Thing::Good(good)],
                at: Some(at),
                said: Said::new("works.cleared").with(Arg::Works(id)),
                because: None,
                weight: 0.3,
            });
        }
    }

    /// The last errands of works and firms that are no more.
    pub(crate) fn see_off(&mut self, look: &Look, tray: &mut Tray) {
        let due: Vec<WorksId> = self.leaving.iter().filter(|l| l.0 <= look.day).map(|l| l.1).collect();
        self.leaving.retain(|l| l.0 > look.day);
        for id in due {
            let who = Party::Works(id);
            // When the books hold nothing of it any more it is really gone. Until then a
            // project that was given up late may still have brought something back.
            if look.books.purses_of(who).is_empty() && look.books.stores_of(who).is_empty() { continue; }
            let (firm, town) = (self.works[id].firm, self.works[id].town);
            tray.book(who, 0, BookAct::PassOn { from: who, to: Party::Firm(firm), home: town });
            tray.book(who, 0, BookAct::Close { owner: who });
            self.works[id].purse = None;
            self.works[id].store = None;
            self.leaving.push((look.day + 7, id));
        }
        for n in 0..self.firms.len() {
            let id = FirmId(n as u32);
            let f = &self.firms[id];
            if f.gone.is_some() || !f.works.is_empty() || look.day - f.founded < 60 { continue; }
            // Something may be on its way to it, or it means to begin again.
            if self.leaving.iter().any(|l| self.works[l.1].firm == id) { continue; }
            if self.begun.iter().any(|b| b.firm == id || b.means.partner.is_some_and(|p| p.0 == id)) { continue; }
            self.wind_up(id, look, tray);
        }
    }

    /// A firm with nothing left to run. Its shelves are sold off on their market days. What
    /// they bring goes to the lenders first and what is over to the owners
    /// ([`Works::share_out`]), who owe no more than they put in. It shuts its book when nothing
    /// is owed and nothing left; while a loan stands it stays, until the coin is found or the
    /// bank lets go of it.
    fn wind_up(&mut self, id: FirmId, look: &Look, tray: &mut Tray) {
        let who = Party::Firm(id);
        let f = &self.firms[id];
        let mut goods = false;
        for store in look.books.stores_of(who) {
            let s = look.books.store(store);
            if s.goods.is_empty() { continue; }
            goods = true;
            // A market serves only purses of its own town.
            let Some(purse) = look.books.purse_at(who, s.town) else {
                tray.book(who, 0, BookAct::Open { owner: who, town: s.town });
                continue;
            };
            for (good, amount) in &s.goods {
                let ware = look.facts.find.good_ware[*good];
                if !look.meets(s.town, ware) { continue; }
                let least = Price::from_f64(cost::to_have(look, s.town, *good).unwrap_or(0.0) * look.given(&SOLD_OFF)).max(Price(1));
                tray.ask(s.town, ware, Ask { who, purse, store: Some(store), amount: *amount, least, each: None, what: None });
            }
        }
        let Some(home) = f.purse else { return };
        let mut coin = look.books.coin(home);
        for p in look.books.purses_of(who) {
            let there = look.books.coin(p);
            if p == home || !there.is_some() { continue; }
            coin += there;
            tray.book(who, 0, BookAct::Pay { from: p, to: home, most: there, why: Why::Moved });
        }
        if !look.turn(f.key, 30, "anything left") || coin.is_some() { return; }
        let stands = |d: &DealId| {
            let deal = look.books.deal(*d);
            deal.behind.is_some() || matches!(deal.terms, Terms::Loan { owed, .. } | Terms::Trust { owed, .. } if owed.is_some())
        };
        if look.books.owes(who).iter().any(stands) { return; }
        // And customers who have still to pay for what they had.
        if look.books.is_owed(who).iter().any(|d| matches!(look.books.deal(*d).terms, Terms::Trust { owed, .. } if owed.is_some())) { return; }
        if goods {
            // Nobody wants it at half its price, and nobody has a claim on it. Whoever owns most
            // of the firm may keep it. Where nobody does, owners are found first.
            if let Some((_, party, _, _)) = look.books.owners(who).into_iter().max_by_key(|o| (o.3, std::cmp::Reverse(o.1))) {
                tray.book(who, 0, BookAct::PassOn { from: who, to: party, home: f.home });
            }
            return;
        }
        tray.book(who, 0, BookAct::Close { owner: who });
        self.firms[id].gone = Some(look.day);
        self.firms[id].touched = look.day;
    }

    /// Somebody who could not pay has lost what they had. The thing itself goes on under
    /// whoever has it now: a shop opens the next day, a works worth running runs, and one
    /// that nobody needs stands cold for want of orders, and not for old debts. The bank
    /// has written the debts down to what it all can bear.
    pub(crate) fn failed(&mut self, who: Party, to: Party, look: &Look, tray: &mut Tray) {
        let id = match who {
            Party::Works(w) if self.works.get(w).is_some() => self.works[w].firm,
            Party::Firm(f) if self.firms.get(f).is_some() => f,
            _ => return,
        };
        if to == who || to == Party::Firm(id) { return; }
        let of = Party::Firm(id);
        // Owners come last, and there was nothing left for them.
        for (deal, owner, ..) in look.books.owners(of) {
            if owner != to { tray.book(of, 0, BookAct::End { deal }); }
        }
        self.owned_by.push((id, to));
        let ids = self.firms[id].works.clone();
        for w in &ids {
            // Whoever has it now is a new face to those who let the last one have goods.
            tray.book(Party::Works(*w), 0, BookAct::Anew { who: Party::Works(*w) });
            let w = &mut self.works[*w];
            if let Some(o) = &mut w.origin { o.ruined.get_or_insert(look.day); }
            w.tab.line.since = look.day;
            w.short = 0;
            w.touched = look.day;
        }
        let f = &mut self.firms[id];
        f.saving = 0.0;
        f.owners.clear();
        f.touched = look.day;
        let hands: f64 = ids.iter().map(|w| self.works[*w].hours()).sum::<f64>() / day_hours(look, self.firms[id].home);
        let mut concerns: Vec<Thing> = vec![Thing::Firm(id), Thing::Town(self.firms[id].home)];
        concerns.extend(ids.iter().map(|w| Thing::Works(*w)));
        tray.tell(Happening {
            day: look.day,
            what: What::FirmFailed,
            of: concerns,
            at: ids.first().map(|w| self.works[*w].at),
            said: Said::new("works.firm_failed").with(Arg::Firm(id)),
            because: Some(Said::new("works.why.could_not_pay")),
            weight: weight(hands),
        });
    }

    /// Whoever took something over gets all of it, as soon as there is a purse to pay from.
    pub(crate) fn settle_owners(&mut self, look: &Look, tray: &mut Tray) {
        let firms = &self.firms;
        self.owned_by.retain(|(id, to)| {
            let Some(purse) = firms[*id].purse else { return true };
            if let Some(theirs) = look.books.purses_of(*to).first() {
                let key = firms[*id].key.and(look.day.0 as i64 as u64).and(3);
                tray.book(Party::Firm(*id), 0, BookAct::Agree(own_deal(key, Party::Firm(*id), purse, *to, *theirs, 1000, look.day)));
            }
            false
        });
    }

    /// The tract that a works stands on sells in another town now, and it goes along.
    pub(crate) fn district(&mut self, id: WorksId, to: TownId, look: &Look, tray: &mut Tray) {
        if self.works[id].town != to { self.goes_to(id, to, look, tray); }
    }

    /// A town is no more. Its works trade in the next one, and small ones with them, or
    /// they are gone with their customers.
    pub(crate) fn town_gone(&mut self, town: TownId, into: Option<TownId>, look: &Look, tray: &mut Tray) {
        for id in self.works_in(town).to_vec() {
            match into {
                Some(to) => self.goes_to(id, to, look, tray),
                None => self.fold(id, None, look, tray),
            }
        }
        for (id, f) in self.firms.iter_mut() {
            if f.home != town || f.gone.is_some() { continue; }
            if let Some(to) = into {
                f.home = to;
                f.touched = look.day;
                tray.book(Party::Firm(id), 0, BookAct::Rehome { owner: Party::Firm(id), home: to });
            }
        }
    }

    fn goes_to(&mut self, id: WorksId, to: TownId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        let from = w.town;
        w.town = to;
        tray.book(Party::Works(id), 0, BookAct::Rehome { owner: Party::Works(id), home: to });
        if w.has_ground() {
            w.road = road::look_up(look, w.at, to, w.good);
        } else {
            if let Some(t) = look.board.towns.get(to) { w.at = t.middle; }
            if w.river.is_some() { w.river = water::streams_of(look, to, w.lines.iter().map(|l| l.count).sum()); }
        }
        week::other_days(w, look);
        w.touched = look.day;
        if let Some(list) = self.by_town.get_mut(from.index()) { list.retain(|x| *x != id); }
        if self.by_town.len() <= to.index() { self.by_town.resize(to.index() + 1, Vec::new()); }
        self.by_town[to.index()].push(id);
        self.by_town[to.index()].sort_unstable();
    }
}
