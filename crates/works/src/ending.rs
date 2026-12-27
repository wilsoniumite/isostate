//! How a works ends, passes to somebody else, or comes under another town.

use crate::Works;
use crate::begin::{own_deal, weight};
use crate::given::*;
use crate::memory::WEEKS_IN_YEAR;
use crate::sums::day_hours;
use crate::{road, water, week};
use base::*;
use board::{Happening, Look, Thing, Tray, What, WorksState};
use books::{BookAct, Terms, Why};
use land::{GroundAct, Use};
use market::Ask;
use serde::{Deserialize, Serialize};

/// A firm that has failed and looks for somebody who brings coin to go on with.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Adrift {
    pub firm: FirmId,
    /// Who has what is left of it if nobody comes.
    pub to: Party,
    pub needs: f64,
    pub until: Day,
}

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
        crate::premises::gives_back(id, w, tray);
        crate::mend::sell_worn(id, w, look, tray);
        for line in std::mem::take(&mut w.lines) {
            crate::mend::take_down(id, w, &line, false, look, tray);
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
        let mut coin = look.books.can_pay(home);
        for p in look.books.purses_of(who) {
            let there = look.books.can_pay(p);
            if p == home || !there.is_some() { continue; }
            coin += there;
            tray.book(who, 0, BookAct::Pay { from: p, to: home, most: there, why: Why::Moved });
        }
        if !look.turn(f.key, 30, "anything left") || coin.is_some() { return; }
        let stands = |d: &DealId| {
            let deal = look.books.deal(*d);
            // A landlord does not keep a firm alive that has nothing left: his rent is lost to him, as whenever a lease ends.
            (deal.behind.is_some() && !matches!(deal.terms, Terms::Lease { .. })) || matches!(deal.terms, Terms::Loan { owed, .. } | Terms::Trust { owed, .. } if owed.is_some())
        };
        if look.books.owes(who).iter().any(stands) { return; }
        // And customers who have still to pay for what they had, or a bank that has not all of it in the till.
        if look.books.is_owed(who).iter().any(|d| matches!(look.books.deal(*d).terms, Terms::Trust { owed, .. } | Terms::Savings { owed } if owed.is_some())) { return; }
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
        if self.some_of_them_fail(id, look, tray) { return; }
        let of = Party::Firm(id);
        // Owners come last, and there was nothing left for them.
        for (deal, owner, ..) in look.books.owners(of) {
            if owner != to { tray.book(of, 0, BookAct::End { deal }); }
        }
        let ids = self.firms[id].works.clone();
        self.ask_for_owners(id, to, look, tray);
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

    /// The books of a row of small shops are kept as one, but it is one master who cannot pay and not all of them. As many shut as owe what the row has not, and the others
    /// go on, with what the lenders have let go off their books too. False where it was the only shop, or a works.
    fn some_of_them_fail(&mut self, id: FirmId, look: &Look, tray: &mut Tray) -> bool {
        let f = &self.firms[id];
        let rows: Vec<WorksId> = f.works.iter().copied().filter(|w| self.works[*w].has_masters()).collect();
        let shops = |w: &crate::memory::Workplace| w.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.count).sum::<u32>();
        let all: u32 = rows.iter().map(|w| shops(&self.works[*w])).sum();
        if rows.len() != f.works.len() || all < 2 { return false; }
        for id in rows {
            let w = &self.works[id];
            let owes = w.tab.owes + w.loans.iter().map(|d| crate::market_day::owed(look, *d)).sum::<f64>();
            let has = w.free(look) + w.tab.stock + w.tab.owed;
            let part = if owes > 0.0 { ((owes - has) / owes).clamp(0.0, 1.0) } else { 0.0 };
            let many = ((shops(w) as f64 * part).round() as u32).max(1);
            self.fewer_by(id, many, &Word::new("works.closed.could_not_pay"), look, tray);
        }
        true
    }

    /// What has failed is empty: its purse, and often its shelves. Whoever takes it over without a penny fails with it again next month, and so did one
    /// works fourteen times in five years. So somebody is looked for who thinks that it pays and brings what its first weeks take: for a shop, a family that knows
    /// the trade; for a works, whoever in the town would come in on it, as when it was founded. If nobody does by the day the list closes, the fires go out, and the walls are
    /// for whoever has them now (`to`) to sell.
    fn ask_for_owners(&mut self, id: FirmId, to: Party, look: &Look, tray: &mut Tray) {
        let f = &self.firms[id];
        let runs = || f.works.iter().map(|w| &self.works[*w]).filter(|w| w.stands() && !w.is_cold() && !w.shut).flat_map(|w| w.lines.iter().filter(|l| l.cold.is_none()).map(move |l| (w, l)));
        // What it lays out in its first weeks, as a founder reckons it, and what it would leave in a year.
        let needs: f64 = runs().map(|(w, l)| (l.sum.gross - l.sum.own) * l.most(look.facts) * look.given(&FIRST_SALES) * w.purse_weeks.max(look.given(&FIRST_STOCK))).sum();
        let earns: f64 = runs().map(|(w, l)| (crate::sums::brings(l, w, look) - l.sum.gross) * l.most(look.facts) * look.given(&FIRST_SALES) * WEEKS_IN_YEAR).sum();
        let until = look.day + look.given(&LIST_OPEN) as i32;
        let small = !f.works.is_empty() && f.works.iter().all(|w| self.works[*w].small);
        let whose = if small { self.who_would_sit(id, needs, look) } else { None };
        let asks = f.purse.filter(|_| needs >= 1.0 && earns > 0.0 && (!small || whose.is_some()));
        if let Some(purse) = asks {
            let why = Said::new("works.stake.taken_over").with(Arg::Firm(id));
            tray.call(board::Call::Stake { by: Party::Firm(id), purse, town: f.home, coin: Coin::from_f64(needs), earns: earns / needs, parts: 1000, until, why, gains: None, whose });
        }
        self.adrift.push(Adrift { firm: id, to, needs, until: if asks.is_some() { until + 2 } else { look.day } });
    }

    /// Who would have a small shop that has lost its master: a family that lives by the trade and has as much put by as it takes, the likelier the more there are of them.
    fn who_would_sit(&self, id: FirmId, needs: f64, look: &Look) -> Option<GroupId> {
        let f = &self.firms[id];
        let craft = crate::masters::craft_of(&self.works[*f.works.first()?], look)?;
        let had: Vec<Party> = f.owners.iter().map(|o| o.0).collect();
        let some: Vec<(GroupId, f64)> = look.board.groups_alive().filter(|(id, g)| g.town == f.home && g.gone.is_none() && g.trade == Some(craft) && g.one_home as f64 >= needs && !had.contains(&Party::Group(*id))).map(|(id, g)| (id, (g.women + g.men) as f64)).collect();
        look.luck(f.key, "who takes the shop over").pick(&some.iter().map(|s| s.1).collect::<Vec<_>>()).map(|n| some[n].0)
    }

    /// The lists for what has failed close. With enough coin it goes on under those who brought it.
    pub(crate) fn settle_adrift(&mut self, look: &Look, tray: &mut Tray) {
        let due: Vec<Adrift> = self.adrift.extract_if(.., |a| look.day >= a.until).collect();
        for a in due {
            let Some(f) = self.firms.get(a.firm).filter(|f| f.gone.is_none()) else { continue };
            let who = Party::Firm(a.firm);
            let (ids, has) = (f.works.clone(), f.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()));
            let came = !look.books.owners(who).is_empty();
            if came && has >= a.needs * look.given(&PROMISED) * 0.5 {
                let to: Vec<PurseId> = ids.iter().filter_map(|w| self.works[*w].purse).collect();
                if let Some(from) = f.purse { for t in &to { tray.book(who, 0, BookAct::Pay { from, to: *t, most: Coin::from_f64(has / to.len() as f64), why: Why::Moved }); } }
                // Whoever has it now begins with a clear head.
                for w in &ids { for l in &mut self.works[*w].lines { (l.poor, l.fed, l.able) = (0, 1.0, 1.0); } }
                continue;
            }
            if !came { self.owned_by.push((a.firm, a.to)); }
            for w in ids {
                if self.works[w].stands() && !self.works[w].is_cold() { self.close(w, Said::new("works.closed.nobody_takes_it"), look, tray); }
            }
        }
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
