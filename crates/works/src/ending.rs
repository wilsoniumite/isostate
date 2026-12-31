//! How a works ends, passes to somebody else, or comes under another town.

use crate::Works;
use crate::begin::{own_deal, weight};
use crate::given::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::{Lean, Line};
use crate::sums::{day_hours, if_kept};
use crate::{road, water, week};
use base::*;
use board::{Happening, Look, Thing, Tray, What, WorksState};
use books::{BookAct, Why};
use land::{GroundAct, Use};
use market::Ask;
use serde::{Deserialize, Serialize};

/// A firm that has failed and looks for somebody who brings coin to go on with.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Adrift {
    pub firm: FirmId,
    /// Who has what is left of it if nobody comes. The firm itself, if it has not failed and only asks for more ([`Works::ask_for_more`]).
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
        self.call_off(id, &Said::new("works.why.gone"), look, tray);
        let w = &mut self.works[id];
        crate::market_day::let_all_go(id, w, tray);
        crate::premises::gives_back(id, w, look, tray);
        crate::mend::sell_worn(id, w, look, tray);
        for line in std::mem::take(&mut w.lines) {
            crate::mend::take_down(id, w, &line, false, look, tray);
        }
        w.mends.clear();
        w.for_sale = None;
        // One that has grown over its first yard has a second beside it, and a mill its pond, and it knows by heart only the first. Every other was once left to its firm and then to the council, fence and all: in a country
        // of 1836 nine hundred yards stood in and about the towns with nothing in them, 640 hectares, and nobody could build there.
        let first = w.site.take();
        let mut others: Vec<SiteId> = look.land.sites.iter().filter(|(id, s)| s.gone.is_none() && s.holder == who && Some(*id) != first).map(|(id, _)| id).collect();
        // Where somebody else is at work in halls of his, the ground goes with them to whoever has them now.
        if !others.is_empty() { for w in self.works.rows().iter().filter(|w| w.stands_or_rises()) { others.retain(|s| w.site != Some(*s)); } }
        for site in first.into_iter().chain(others) { tray.ground(who, 0, GroundAct::Leave { site, to: (Use::Idle, to.unwrap_or(Party::Nobody)) }); }
        let w = &mut self.works[id];
        let was = w.state;
        w.change(WorksState::Gone, look.day);
        (w.purse, w.store) = (None, None);
        let (firm, town, at, small, good) = (w.firm, w.town, w.at, w.small, w.good);
        // Scrap and coin take their last way in some days, when everything that was asked
        // for until now has been done and the builders have brought back what they have left.
        self.leaving.push(id);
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

    /// Firms that have nothing left to run. What a works leaves that is no more goes to its firm, and whatever comes to it later (`world::over`).
    pub(crate) fn see_off(&mut self, look: &Look, tray: &mut Tray) {
        self.leaving.retain(|id| !look.books.purses_of(Party::Works(*id)).is_empty());
        for n in 0..self.firms.len() {
            let id = FirmId(n as u32);
            let f = &mut self.firms[id];
            if f.gone.is_some() { continue; }
            if !f.works.is_empty() {
                f.idle = None;
                continue;
            }
            if look.day - f.founded < 60 { continue; }
            // Something may be on its way to it, or it means to begin again.
            if self.leaving.iter().any(|w| self.works[*w].firm == id) { continue; }
            if self.begun.iter().any(|b| b.firm == id || b.means.partner.is_some_and(|p| p.0 == id)) { continue; }
            self.sells_out(id, look, tray);
        }
    }

    /// A firm with nothing left to run sells what still lies on its shelves, each thing on its market day, for what goods bring in a hurry. When that is gone, or nobody has wanted it for a year at that,
    /// the firm is no more: its lenders are paid, those who owned it have what is over, and who has most of it may keep what nobody wanted (`world::over`).
    fn sells_out(&mut self, id: FirmId, look: &Look, tray: &mut Tray) {
        let who = Party::Firm(id);
        let since = *self.firms[id].idle.get_or_insert(look.day);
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
                let least = if_kept(look, &self.firms[id].temper.habit, s.town, *good, None) * look.given(&judging::IN_A_HURRY);
                tray.ask(s.town, ware, Ask { who, purse, store: Some(store), amount: *amount, least: Price::from_f64(least).max(Price(1)), each: None, what: None });
            }
        }
        if goods && look.day - since < base::calendar::DAYS_IN_YEAR { return; }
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
        // Nobody takes over a firm that is no more.
        if to == who || to == Party::Firm(id) || self.firms[id].gone.is_some() { return; }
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

    /// So many of a row of small shops shut as owe what the row has not ([`judging::how_many_fail`]), and the others go on, with what the lenders have let go off their books too. False where it was the only shop, or a works.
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
            self.fewer_by(id, judging::how_many_fail(shops(w), owes, has), &Word::new("works.closed.could_not_pay"), look, tray);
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
        let earns: f64 = runs().map(|(w, l)| (crate::sums::brings(l, w, look) - l.sum.gross) * l.most(look.facts) * look.given(&FIRST_SALES) * rate::WEEKS_IN_YEAR).sum();
        let until = look.day + look.given(&LIST_OPEN) as i32;
        let small = !f.works.is_empty() && f.works.iter().all(|w| self.works[*w].small);
        let whose = if small { self.who_would_sit(id, needs, look) } else { None };
        let asks = f.purse.filter(|_| needs >= 1.0 && earns > 0.0 && (!small || whose.is_some()));
        if let Some(purse) = asks {
            let why = Said::new("works.stake.taken_over").with(Arg::Firm(id));
            tray.call(board::Call::Stake { by: Party::Firm(id), purse, town: self.where_it_sits(id), coin: Coin::from_f64(needs), earns: earns / needs, parts: 1000, until, why, gains: None, whose });
        }
        self.adrift.push(Adrift { firm: id, to, needs, until: if asks.is_some() { until + 2 } else { look.day } });
    }

    /// Who would have a small shop that has lost its master: a family that lives by the trade and has as much put by as it takes, the likelier the more there are of them.
    fn who_would_sit(&self, id: FirmId, needs: f64, look: &Look) -> Option<GroupId> {
        let f = &self.firms[id];
        let craft = crate::masters::craft_of(&self.works[*f.works.first()?], look)?;
        let had: Vec<Party> = f.owners.iter().map(|o| o.0).collect();
        let some: Vec<(GroupId, f64)> = look.board.groups_in(self.where_it_sits(id)).filter(|(id, g)| g.trade == Some(craft) && g.one_home as f64 >= needs && !had.contains(&Party::Group(*id))).map(|(id, g)| (id, (g.women + g.men) as f64)).collect();
        look.luck(f.key, "who takes the shop over").pick(&some.iter().map(|s| s.1).collect::<Vec<_>>()).map(|n| some[n].0)
    }

    /// The lists for what has failed close. With enough coin it goes on under those who brought it.
    pub(crate) fn settle_adrift(&mut self, look: &Look, tray: &mut Tray) {
        let due: Vec<Adrift> = self.adrift.extract_if(.., |a| look.day >= a.until).collect();
        for a in due {
            let Some(f) = self.firms.get(a.firm).filter(|f| f.gone.is_none()) else { continue };
            let who = Party::Firm(a.firm);
            let (ids, has) = (f.works.clone(), f.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()));
            if a.to == who {
                if has >= a.needs * look.given(&PROMISED) * 0.5 { self.begins_again(a.firm, has, look, tray); }
                continue;
            }
            let came = !look.books.owners(who).is_empty();
            if came && has >= a.needs * look.given(&PROMISED) * 0.5 {
                let to: Vec<PurseId> = ids.iter().filter_map(|w| self.works[*w].purse).collect();
                let each = has / to.len().max(1) as f64;
                if let Some(from) = f.purse { for t in &to { tray.book(who, 0, BookAct::Pay { from, to: *t, most: Coin::from_f64(each), why: Why::Moved }); } }
                // Whoever has it now begins with a clear head, and keeps what he has brought for the first years as with a new one.
                for w in &ids {
                    let w = &mut self.works[*w];
                    w.lines.iter_mut().for_each(Line::clear_head);
                    if w.stands() && !w.is_cold() { w.lean = Some(Lean { coin: each, years: look.given(&GIVEN_TIME), since: Some(look.day) }); }
                }
                continue;
            }
            if !came { self.owned_by.push((a.firm, a.to)); }
            for w in ids {
                if self.works[w].stands() && !self.works[w].is_cold() { self.close(w, Said::new("works.closed.nobody_takes_it"), look, tray); }
            }
        }
    }

    /// The first weeks of a works that stands still though a run of it would pay, for want of the coin for the first cart of stuff and the first Saturday's wages: its best plant, what it takes to begin, and what it would leave in a year.
    fn could_begin_again(&self, id: WorksId, look: &Look) -> Option<(usize, f64, f64)> {
        let w = &self.works[id];
        if !w.stands() || w.homes || w.shut || w.has_masters() || w.is_half_done() || w.lode.is_some() && crate::mine::is_spent(w, &self.dug, look) { return None; }
        let pays = |l: &Line| crate::sums::brings(l, w, look) / l.sum.gross.max(1e-9);
        // Nor is a cold one lit where those that run have the market filled: the same question as once a year (`year`).
        let (n, l) = w.lines.iter().enumerate().filter(|(_, l)| l.fit() > look.given(&LIT_WITH) && !(l.cold.is_some() && crate::year::for_nobody(w, l, look, self, id)) && pays(l) > (1.0 + look.given(&EITHER_WAY)) * if l.cold.is_some() { look.given(&LIGHT_AGAIN) } else { 1.0 }).max_by(|a, b| pays(a.1).total_cmp(&pays(b.1)).then(b.0.cmp(&a.0)))?;
        let sells = l.most(look.facts) * look.given(&FIRST_SALES);
        let needs = (l.sum.gross - l.sum.own) * sells * look.given(&FIRST_STOCK);
        if l.runs > 0.05 * l.most(look.facts) || w.spare(look) > needs * look.given(&HELPED_FROM) { return None; }
        Some((n, needs, (pays(l) - 1.0) * l.sum.gross * sells * rate::WEEKS_IN_YEAR))
    }

    /// A sound firm whose purse is empty asks its town for more. In a country of 1839 more than four in ten of all larger works that could have run at a profit stood still, and six in ten of those for want of a first few pounds, though five in six of them owed
    /// nobody anything: who has no coin buys no stuff, who has no stuff sells nothing, and who sells nothing has no coin. Whoever had failed could lay out a list for new owners, and whoever had not could not.
    pub(crate) fn ask_for_more(&mut self, look: &Look, tray: &mut Tray) {
        for n in 0..self.firms.len() {
            let id = FirmId(n as u32);
            let f = &self.firms[id];
            if f.gone.is_some() || f.works.is_empty() || !look.turn(f.key, 91, "asks its town for more") { continue; }
            let Some(purse) = f.purse.filter(|_| !self.begun.iter().any(|b| b.firm == id) && !self.adrift.iter().any(|a| a.firm == id)) else { continue };
            let (needs, earns) = f.works.iter().filter_map(|w| self.could_begin_again(*w, look)).fold((0.0, 0.0), |s, x| (s.0 + x.1, s.1 + x.2));
            if needs <= 0.0 || earns <= 0.0 { continue; }
            let lacks = needs - f.free(look);
            if lacks <= needs * look.given(&HELPED_FROM) { self.begins_again(id, needs, look, tray); continue; }
            let (home, until) = (f.home, look.day + look.given(&LIST_OPEN) as i32);
            let parts = self.parts_for(id, lacks, None, look);
            tray.call(board::Call::Stake { by: Party::Firm(id), purse, town: home, coin: Coin::from_f64(lacks), earns: earns / needs, parts, until, why: Said::new("works.stake.begins_again").with(Arg::Firm(id)), gains: None, whose: None });
            self.adrift.push(Adrift { firm: id, to: Party::Firm(id), needs, until: until + 2 });
        }
    }

    /// The coin is there: each of its works that could run has its part of it, keeps it for the first years as a new one does, and the fire is lit.
    fn begins_again(&mut self, id: FirmId, has: f64, look: &Look, tray: &mut Tray) {
        let f = &self.firms[id];
        let Some(from) = f.purse else { return };
        let ready: Vec<(WorksId, usize, f64)> = f.works.iter().filter_map(|w| self.could_begin_again(*w, look).map(|x| (*w, x.0, x.1))).collect();
        let all: f64 = ready.iter().map(|r| r.2).sum();
        for (works, line, needs) in ready {
            let gets = needs * (has / all.max(1e-9)).min(1.0);
            let w = &mut self.works[works];
            let Some(to) = w.purse else { continue };
            tray.book(Party::Firm(id), 0, BookAct::Pay { from, to, most: Coin::from_f64(gets), why: Why::Moved });
            w.lean = Some(Lean { coin: gets, years: look.given(&GIVEN_TIME), since: Some(look.day) });
            // By the one rule by which any fire is lit again. As long as only the plant was warmed here, the works went on being called cold and stood for sale while it ran: founders bought it, landlords made flats of it, and it was cleared away as a ruin.
            self.light(works, line, look, tray);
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
        self.pits_go_to(town, into, look);
        // What somebody has in mind for this town he will sell in the next one. The plans of works that are given up with it are off already.
        if let Some(to) = into {
            let here = |t: &mut TownId| if *t == town { *t = to; };
            for b in &mut self.begun {
                for p in std::iter::once(&mut b.prospect).chain(&mut b.next) {
                    here(&mut p.town);
                    p.before.iter_mut().for_each(|s| here(&mut s.town));
                }
                b.mines.iter_mut().for_each(|m| here(&mut m.1.town));
            }
            for w in self.works.rows_mut() { w.later.iter_mut().for_each(|l| here(&mut l.step.town)); }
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
