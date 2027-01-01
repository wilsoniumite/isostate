//! How a works ends, passes to somebody else, or comes under another town.

use crate::Works;
use crate::begin::{Backer, Stage, own_deal, weight};
use crate::given::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::{Lean, Line, Workplace};
use crate::sums::{day_hours, if_kept, may_run};
use crate::{road, water, week};
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use books::{BookAct, Why};
use market::Ask;
use serde::{Deserialize, Serialize};

/// A firm that has failed and looks for somebody who brings coin to go on with, or a sound one that asks for more.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Adrift {
    pub firm: FirmId,
    /// Who has what is left of it if nobody comes. The firm itself, if it has not failed and only asks for more ([`Works::ask_for_more`]).
    pub to: Party,
    pub needs: f64,
    pub until: Day,
    /// So many parts of the firm are to be had for so many pounds, and who has paid in.
    pub parts: u32,
    pub asks: f64,
    pub backers: Vec<Backer>,
    /// Those of its works for which a sound firm asks. One that has failed asks for all that burn there.
    pub works: Vec<WorksId>,
}

impl Works {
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
            // Something may be on its way to it, or it means to begin again, or coin lies there that is still to go back.
            if self.leaving.iter().any(|w| self.works[*w].firm == id) || self.adrift.iter().any(|a| a.firm == id) { continue; }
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
    /// has written the debts down to what it all can bear. Where nothing burned any more when
    /// they were given it, it does not go on to somebody else again, and is taken to pieces.
    pub(crate) fn failed(&mut self, who: Party, to: Party, look: &Look, tray: &mut Tray) {
        let id = match who {
            Party::Works(w) if self.works.get(w).is_some() => self.works[w].firm,
            Party::Firm(f) if self.firms.get(f).is_some() => f,
            _ => return,
        };
        // Nobody takes over a firm that is no more.
        if to == who || to == Party::Firm(id) || self.firms[id].gone.is_some() { return; }
        if self.some_of_them_fail(id, look, tray) { return; }
        // Every list that it has out is taken in before new owners are looked for. Nobody builds on for a firm that is not theirs any more, and whoever was about to leave it has lost his part with the others.
        while let Some(at) = self.begun.iter().position(|b| b.firm == id && b.stage != Stage::Digs) {
            let b = self.begun.remove(at);
            self.abandon(b, look, tray);
        }
        while let Some(at) = self.adrift.iter().position(|a| a.firm == id) {
            let a = self.adrift.remove(at);
            self.gives_back(id, &a.backers, a.parts, a.asks, look, tray);
        }
        self.firms[id].sells = None;
        let ids = self.firms[id].works.clone();
        // It has nothing left to run, and is being sold out already ([`Self::see_off`]).
        if ids.is_empty() { return; }
        let hands: f64 = ids.iter().map(|w| self.works[*w].hours()).sum::<f64>() / day_hours(look, self.firms[id].home);
        for w in &ids { if let Some(o) = &mut self.works[*w].origin { o.ruined.get_or_insert(look.day); } }
        let f = &mut self.firms[id];
        f.saving = 0.0;
        f.touched = look.day;
        let of = Party::Firm(id);
        let owners = look.books.owners(of);
        if !owners.is_empty() && ids.iter().all(|w| self.is_dead(*w, look) && owners.iter().all(|o| look.books.deal(o.0).since >= self.works[*w].since())) {
            // They were handed walls in which no fire burned any more, with as much of the debt as those bear, and nobody has bought them off them. Nothing comes in there, so each who had them failed with them a quarter later, and somebody
            // else had them next. Now they go in pieces, as the judge has reckoned with them (`banks::worth`), and what those fetch is for the lenders first and then for those who own the firm.
            for w in &ids { self.fold(*w, None, look, tray); }
        } else {
            // Owners come last, and there was nothing left for them.
            for (deal, owner, ..) in owners {
                if owner != to { tray.book(of, 0, BookAct::End { deal }); }
            }
            self.ask_for_owners(id, to, look, tray);
            self.firms[id].owners.clear();
            for w in &ids {
                self.is_a_new_face(*w, look, tray);
                let w = &mut self.works[*w];
                w.short = 0;
                w.touched = look.day;
            }
        }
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

    /// Does no fire burn in it, nor will one: nothing is being built there, and no run would pay for which somebody might bring the coin? Not so where the player has shut it: that stands until he opens it.
    fn is_dead(&self, id: WorksId, look: &Look) -> bool {
        let w = &self.works[id];
        w.stands_empty() && !w.is_shut() && !self.still_comes(id, look) && self.could_begin_again(id, true, look).is_none()
    }

    /// So many of a row of small shops shut as owe what the row has not ([`judging::how_many_fail`]), and the others go on, with what the lenders have let go off their books too. False where it was the only shop, or a works.
    fn some_of_them_fail(&mut self, id: FirmId, look: &Look, tray: &mut Tray) -> bool {
        let f = &self.firms[id];
        let rows: Vec<WorksId> = f.works.iter().copied().filter(|w| self.works[*w].has_masters()).collect();
        let shops = |w: &crate::memory::Workplace| w.lines.iter().filter(|l| l.is_lit()).map(|l| l.count).sum::<u32>();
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
    /// the trade; for a works, whoever in the town would come in on it, as when it was founded. If too little has come by the day the list closes it goes back, the fires go out, and the walls are
    /// for whoever has them now (`to`) to sell.
    fn ask_for_owners(&mut self, id: FirmId, to: Party, look: &Look, tray: &mut Tray) {
        let f = &self.firms[id];
        let (needs, earns) = f.works.iter().map(|w| first_weeks(&self.works[*w], look)).fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
        let until = look.day + look.given(&LIST_OPEN) as i32;
        let small = !f.works.is_empty() && f.works.iter().all(|w| self.works[*w].small);
        let whose = if small { self.who_would_sit(id, needs, look) } else { None };
        let asks = f.purse.filter(|_| needs >= 1.0 && earns > 0.0 && (!small || whose.is_some()));
        if let Some(purse) = asks {
            let why = Said::new("works.stake.taken_over").with(Arg::Firm(id));
            tray.call(board::Call::Stake { by: Party::Firm(id), purse, town: self.where_it_sits(id), coin: Coin::from_f64(needs), earns: earns / needs, parts: 1000, until, why, gains: None, whose });
        }
        self.adrift.push(Adrift { firm: id, to, needs, until: if asks.is_some() { until + 2 } else { look.day }, parts: 1000, asks: needs, backers: Vec::new(), works: Vec::new() });
    }

    /// Who would have a small shop that has lost its master: a family that lives by the trade and has as much put by as it takes, the likelier the more there are of them.
    fn who_would_sit(&self, id: FirmId, needs: f64, look: &Look) -> Option<GroupId> {
        let f = &self.firms[id];
        let craft = crate::masters::craft_of(&self.works[*f.works.first()?], look)?;
        let had: Vec<Party> = f.owners.iter().map(|o| o.0).collect();
        let some: Vec<(GroupId, f64)> = look.board.groups_in(self.where_it_sits(id)).filter(|(id, g)| g.trade == Some(craft) && g.one_home as f64 >= needs && !had.contains(&Party::Group(*id))).map(|(id, g)| (id, (g.women + g.men) as f64)).collect();
        look.luck(f.key, "who takes the shop over").pick(&some.iter().map(|s| s.1).collect::<Vec<_>>()).map(|n| some[n].0)
    }

    /// The lists for what has failed, or has no coin, close. With enough it goes on under those who brought it. If too little has come, or nothing is left there that could run, everybody has his coin back.
    pub(crate) fn settle_adrift(&mut self, look: &Look, tray: &mut Tray) {
        let due: Vec<Adrift> = self.adrift.extract_if(.., |a| look.day >= a.until).collect();
        for a in due {
            let Some(f) = self.firms.get(a.firm).filter(|f| f.gone.is_none()) else { continue };
            let who = Party::Firm(a.firm);
            let ids = f.works.clone();
            // One that stood cold may have been sold while the list lay open.
            let asked: Vec<WorksId> = ids.iter().copied().filter(|w| a.works.contains(w)).collect();
            // What has come for this, and what it has itself that is not put by for a plan.
            let had: Coin = a.backers.iter().map(|x| x.paid).sum();
            let has = f.free(look) + had.to_f64();
            let enough = has >= a.needs * look.given(&PROMISED) * 0.5;
            // Whose it is now is asked of the list and not of the books: where none was laid out it closes on the morning after, and there those who have lost it are still written down.
            let goes = enough && if a.to == who { self.begins_again(a.firm, has, self.ready(&asked, false, look), look, tray) } else { !a.backers.is_empty() && self.goes_on(a.firm, has, look, tray) };
            if goes {
                let f = &mut self.firms[a.firm];
                f.pledged = (f.pledged - had).at_least_none();
                continue;
            }
            self.gives_back(a.firm, &a.backers, a.parts, a.asks, look, tray);
            if a.to == who { continue; }
            // Also where he had paid in himself: those parts he has just given back.
            self.owned_by.push((a.firm, a.to));
            for w in ids {
                if self.works[w].stands() && !self.works[w].is_cold() { self.close(w, Said::new("works.closed.nobody_takes_it"), look, tray); }
            }
        }
    }

    /// A firm that had failed goes on with so much coin: each works in which something may be made has a part of it, by what its first weeks take, and nothing goes to walls that stand cold. What is more than that stays with the firm. False where nothing can go on.
    fn goes_on(&mut self, id: FirmId, has: f64, look: &Look, tray: &mut Tray) -> bool {
        let f = &self.firms[id];
        let Some(from) = f.purse else { return false };
        let needs: Vec<(WorksId, f64)> = f.works.iter().map(|w| (*w, first_weeks(&self.works[*w], look).0)).filter(|n| n.1 > 0.0).collect();
        if needs.is_empty() { return false; }
        let all: f64 = needs.iter().map(|n| n.1).sum();
        // Whoever has it now begins with a clear head, and keeps what he has brought for the first years as with a new one.
        for w in f.works.clone() { self.works[w].lines.iter_mut().for_each(Line::clear_head); }
        for (w, needs) in needs {
            let (w, gets) = (&mut self.works[w], needs * (has / all).min(1.0));
            let Some(to) = w.purse else { continue };
            tray.book(Party::Firm(id), 0, BookAct::Pay { from, to, most: Coin::from_f64(gets), why: Why::Moved });
            w.lean = Some(Lean { coin: gets, years: look.given(&GIVEN_TIME), since: Some(look.day) });
        }
        true
    }

    /// The first weeks of a works that stands still though a run of it would pay, for want of the coin for the first cart of stuff and the first Saturday's wages: its best plant, what it takes to begin, and what it would leave in a year.
    ///
    /// Whoever `asks` others for it has to see a good price, and that it stands still with next to nothing in its purse. When the coin has come it is enough that a run still pays and that the works has not got as much together by itself, whoever
    /// may sit in it by then. As long as all of it was asked a second time, 20 of 74 lists that had filled in four years lit nothing: a run brought a seventh more than it cost and no longer a sixth, or the mill turned for four hours a week and no longer for three.
    fn could_begin_again(&self, id: WorksId, asks: bool, look: &Look) -> Option<(usize, f64, f64)> {
        let w = &self.works[id];
        if !w.stands() || w.has_homes() || w.is_shut() || asks && w.has_masters() || w.is_half_done() || w.lode.is_some() && crate::mine::is_spent(w, &self.dug, look) { return None; }
        // At the pace of a usual year, and not at the one at which it stands still.
        let costs = |l: &Line| l.costs_at(look.given(&USE), look.facts).max(1e-9);
        let pays = |l: &Line| crate::sums::brings(l, w, look) / costs(l);
        // Nor is a cold one lit that cannot get at its ore any more, or where those that run have the market filled: the same questions as once a year (`year`). As long as nobody asked for the ore a mine that had closed for its depth was
        // lit every quarter with new coin, and closed within the month.
        // And none for which there is no leave: a mill that a law had stopped hired hands again and again, and made nothing.
        let in_vain = |l: &Line| !may_run(look, w.town, l.recipe) || !l.is_lit() && (!crate::mine::gets_at_it(w, l, look) || crate::year::for_nobody(w, l, look, self, id));
        let (n, l) = w.lines.iter().enumerate().filter(|(_, l)| l.fit() > look.given(&LIT_WITH) && !in_vain(l) && pays(l) > if asks { 1.0 + look.given(&EITHER_WAY) } else { 1.0 } * if !l.is_lit() { look.given(&LIGHT_AGAIN) } else { 1.0 }).max_by(|a, b| pays(a.1).total_cmp(&pays(b.1)).then(b.0.cmp(&a.0)))?;
        let sells = l.most(look.facts) * look.given(&FIRST_SALES);
        let needs = (l.costs_at(look.given(&FIRST_SALES), look.facts) - l.sum.own) * sells * look.given(&FIRST_STOCK);
        if asks && l.runs > 0.05 * l.most(look.facts) || w.spare(look) > needs * if asks { look.given(&HELPED_FROM) } else { 1.0 } { return None; }
        Some((n, needs, (pays(l) - 1.0) * costs(l) * sells * rate::WEEKS_IN_YEAR))
    }

    /// Those of some works that could, each with that.
    fn ready(&self, works: &[WorksId], asks: bool, look: &Look) -> Vec<(WorksId, (usize, f64, f64))> { works.iter().filter_map(|w| Some((*w, self.could_begin_again(*w, asks, look)?))).collect() }

    /// A sound firm whose purse is empty asks its town for more. In a country of 1839 more than four in ten of all larger works that could have run at a profit stood still, and six in ten of those for want of a first few pounds, though five in six of them owed
    /// nobody anything: who has no coin buys no stuff, who has no stuff sells nothing, and who sells nothing has no coin. Whoever had failed could lay out a list for new owners, and whoever had not could not.
    pub(crate) fn ask_for_more(&mut self, look: &Look, tray: &mut Tray) {
        for n in 0..self.firms.len() {
            let id = FirmId(n as u32);
            let f = &self.firms[id];
            if f.gone.is_some() || f.works.is_empty() || !look.turn(f.key, 91, "asks its town for more") { continue; }
            let Some(purse) = f.purse.filter(|_| !self.begun.iter().any(|b| b.firm == id) && !self.has_a_list_out(id)) else { continue };
            let ready = self.ready(&f.works, true, look);
            let (needs, earns) = ready.iter().fold((0.0, 0.0), |s, (_, x)| (s.0 + x.1, s.1 + x.2));
            if needs <= 0.0 || earns <= 0.0 { continue; }
            let lacks = needs - f.free(look);
            if lacks <= needs * look.given(&HELPED_FROM) { self.begins_again(id, needs, ready, look, tray); continue; }
            let (home, until) = (f.home, look.day + look.given(&LIST_OPEN) as i32);
            let parts = self.parts_for(id, lacks, None, look);
            tray.call(board::Call::Stake { by: Party::Firm(id), purse, town: home, coin: Coin::from_f64(lacks), earns: earns / needs, parts, until, why: Said::new("works.stake.begins_again").with(Arg::Firm(id)), gains: None, whose: None });
            self.adrift.push(Adrift { firm: id, to: Party::Firm(id), needs, until: until + 2, parts, asks: lacks, backers: Vec::new(), works: ready.iter().map(|r| r.0).collect() });
        }
    }

    /// The coin is there: each of its works that is ready has its part of it, keeps it for the first years as a new one does, and the fire is lit. False where none is.
    fn begins_again(&mut self, id: FirmId, has: f64, ready: Vec<(WorksId, (usize, f64, f64))>, look: &Look, tray: &mut Tray) -> bool {
        let Some(from) = self.firms[id].purse else { return false };
        let all: f64 = ready.iter().map(|r| r.1.1).sum();
        let some = !ready.is_empty();
        for (works, (line, needs, _)) in ready {
            let gets = needs * (has / all.max(1e-9)).min(1.0);
            let w = &mut self.works[works];
            let Some(to) = w.purse else { continue };
            tray.book(Party::Firm(id), 0, BookAct::Pay { from, to, most: Coin::from_f64(gets), why: Why::Moved });
            w.lean = Some(Lean { coin: gets, years: look.given(&GIVEN_TIME), since: Some(look.day) });
            // By the one rule by which any fire is lit again. As long as only the plant was warmed here, the works went on being called cold and stood for sale while it ran: founders bought it, landlords made flats of it, and it was cleared away as a ruin.
            self.light(works, line, look, tray);
        }
        some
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

/// What a works lays out in its first weeks with the plants that burn there and may run, as a founder reckons it, and what it would leave in a year. Nothing where no fire burns. Each run costs what it does at the pace of those weeks and of a
/// usual year ([`Line::costs_at`]), and not at the one to which a works has come down that could not pay its hands.
fn first_weeks(w: &Workplace, look: &Look) -> (f64, f64) {
    if !w.stands() || w.is_shut() { return (0.0, 0.0); }
    let burn = || w.lines.iter().filter(|l| l.is_lit() && may_run(look, w.town, l.recipe)).map(|l| (l, l.most(look.facts) * look.given(&FIRST_SALES)));
    let needs: f64 = burn().map(|(l, sells)| (l.costs_at(look.given(&FIRST_SALES), look.facts) - l.sum.own) * sells).sum();
    let earns: f64 = burn().map(|(l, sells)| (crate::sums::brings(l, w, look) - l.costs_at(look.given(&USE), look.facts)) * sells).sum();
    (needs * w.purse_weeks.max(look.given(&FIRST_STOCK)), earns * rate::WEEKS_IN_YEAR)
}
