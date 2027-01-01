//! Firms: who owns them, what they share out, what they keep for a plan.

use crate::Works;
use crate::begin::own_deal;
use crate::given::*;
use crate::market_day::{owed, unpaid};
use crate::memory::{Firm, Sells, Workplace};
use base::*;
use board::{LivesOn, Look, Tray};
use books::{After, BookAct, Terms, Why};
use cost::Hope;
use judging::On;
use market::Habit;

/// Leases, partnerships, yearly accounts.
const LAW: &str = "law_accounts";

/// How many have a part in a firm. A group of people is some hundreds of homes, and stands in the books as one owner: those of them have a part who
/// put in for such things at all ([`board::GroupNow::partners`]), or as many of them as make up what the group has in the firm, each with the part that
/// one of them puts into a usual thing.
fn homes_with_a_part(look: &Look, f: &Firm) -> f64 {
    let whole: u32 = f.owners.iter().map(|o| o.1).sum();
    let homes = |g: &board::GroupLine, parts: u32| {
        let each = g.stakes as f64 * cost::parts::HALF_JOINS / (g.partners as f64).max(1.0);
        (f.worth.max(0.0) * parts as f64 / f64::from(whole.max(1)) / each.max(1e-9)).min(g.partners as f64)
    };
    f.owners.iter().map(|&(who, parts)| if let Party::Group(g) = who { look.board.groups.get(g).map_or(1.0, |g| homes(g, parts)).max(1.0) } else { 1.0 }).sum()
}

impl Works {
    /// Firms have their papers written: so many hours for each works and each partner, bought in the
    /// town where the firm sits from whoever keeps chambers there. A small shop has none. Nothing
    /// waits for it: a firm that finds no lawyer writes its lease itself.
    pub(crate) fn have_papers_written(&self, look: &Look, tray: &mut Tray) {
        let (Some(good), Some(manager)) = (look.facts.good(LAW), look.facts.trade("manager")) else { return };
        let ware = look.facts.ware(facts::Ware::Good(good));
        let open: Vec<bool> = look.board.towns.ids().map(|t| look.meets(t, ware)).collect();
        for (id, f) in self.firms.iter().filter(|(_, f)| f.gone.is_none() && open.get(f.home.index()).copied().unwrap_or(false)) {
            let large = f.works.iter().filter(|w| self.works.get(**w).is_some_and(|w| w.has_ground() && w.stands())).count();
            let Some(purse) = f.purse.filter(|_| large > 0) else { continue };
            let Some(store) = look.books.store_at(Party::Firm(id), f.home) else { continue };
            let week = (large as f64 * look.given(&PAPERS_A_WORKS) + homes_with_a_part(look, f) * cost::parts::papers_a_part(look, f.home)) / rate::WEEKS_IN_YEAR;
            // An hour of somebody who knows the law is worth no less than an overseer's.
            let line = &look.board.wares[(f.home, ware)];
            let worth = line.price.or(line.slow).unwrap_or_else(|| Price::from_f64(cost::wage(look, f.home, manager)));
            let spend = (worth.to_f64() * 2.0 * week).min((look.books.can_pay(purse) - f.pledged).to_f64() / rate::WEEKS_IN_YEAR);
            if spend <= 0.0 { continue; }
            tray.bid(f.home, ware, market::Bid {
                who: Party::Firm(id),
                purse,
                store: Some(store),
                steps: market::steps(worth, Amount::from_f64(week), 0.5),
                spend: Coin::from_f64(spend),
                days: 0,
                pledge: None,
            });
        }
    }

    /// Once a week: an owner who has moved in with others is written down under their name, and not under his own until the firm looks its owners up on its day of the quarter.
    /// So is whoever has put his coin into a list that lies open: it comes back to those who have his other coin now, if nothing comes of it.
    pub(crate) fn owners_follow(&mut self, look: &Look) {
        if look.day.of_week() != 4 { return; }
        for x in self.begun.iter_mut().flat_map(|b| &mut b.backers).chain(self.adrift.iter_mut().flat_map(|a| &mut a.backers)).filter(|x| look.board.gone_since(x.who).is_some()) {
            let Some(who) = look.who_now(x.who) else { continue };
            let Some(purse) = look.books.purses_of(who).first().copied() else { continue };
            (x.who, x.purse) = (who, purse);
        }
        for b in &mut self.begun {
            if let Some(Party::Group(g)) = b.means.whose.and_then(|g| look.who_now(Party::Group(g))) { b.means.whose = Some(g); }
            for p in std::iter::once(&mut b.prospect).chain(&mut b.next) { p.by = look.last_of(p.by); }
        }
        for (_, f) in self.firms.iter_mut().filter(|(_, f)| f.gone.is_none()) {
            if !f.owners.iter().any(|o| look.board.gone_since(o.0).is_some()) { continue; }
            let mut now: Vec<(Party, u32)> = Vec::with_capacity(f.owners.len());
            for (who, parts) in f.owners.drain(..) {
                let Some(who) = look.who_now(who) else { continue };
                match now.iter_mut().find(|o| o.0 == who) { Some(o) => o.1 += parts, None => now.push((who, parts)) }
            }
            now.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            f.owners = now;
            f.touched = look.day;
        }
    }

    /// Once a quarter, each on its own day: the owners are looked up, a part of what came
    /// in is kept for plans and for lenders who wait, and the rest is shared out. A firm that has nothing more to
    /// run pays off its lenders with what its last things fetch, and then its owners, as everybody does who ends.
    pub(crate) fn share_out(&mut self, id: FirmId, look: &Look, tray: &mut Tray) {
        let who = Party::Firm(id);
        if self.firms[id].purse.is_none() { return; }
        let owners = look.books.owners(who);
        let (worth, owes) = self.worth(id, look);
        let f = &mut self.firms[id];
        f.touched = look.day;
        f.worth = worth;
        f.owes = owes;
        // Entered once, also where nobody owns it yet or nothing is left to run.
        let quarter = std::mem::take(&mut f.quarter);
        f.earned = f.earned * 0.75 + quarter;
        let whole: u32 = owners.iter().map(|o| o.3).sum();
        f.owners.clear();
        for (_, party, _, parts) in &owners { f.owners.push((*party, *parts)); }
        f.owners.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        if whole == 0 {
            // While its list lies open a new firm waits for those who will pay for their parts,
            // and nobody else is given any.
            if self.begun.iter().any(|b| b.firm == id) || self.adrift.iter().any(|a| a.firm == id) { return; }
            return self.find_owners(id, look, tray);
        }

        self.goes_through(id, look);
        self.looks_back(id, look);
        if self.firms[id].works.is_empty() && self.firms[id].pledged.is_none() {
            for act in look.books.winds_up(who, After::Nobody(None), false, look.day) { if !matches!(act, BookAct::Close { .. } | BookAct::PassOn { .. }) { tray.book(who, 0, act); } }
            return;
        }
        let coin = self.firms[id].free(look);
        // Wages and rents that were never paid come before the lenders, and fall due by
        // themselves.
        let keep = unpaid(look, who) + self.waited_for(id, look);
        let parts = |takes: &dyn Fn(Party) -> bool| -> Vec<f64> { owners.iter().map(|o| if takes(o.1) { o.3 as f64 } else { 0.0 }).collect() };
        let sits = |who: Party| self.firms[id].works.iter().all(|w| self.works[*w].sits.iter().any(|s| Party::Group(s.by) == who));
        let (all, others) = (parts(&|_| true), parts(&|who| !sits(who)));
        let f = &mut self.firms[id];
        let came = quarter.max(0.0);
        let plans = (came * look.given(&SAVES)).max(f.saving);
        // What was kept and no plan came for goes to the owners too, by and by.
        f.saving *= 0.75;
        let out = (coin - keep - plans).max(0.0) * look.given(&SHARED_OUT);
        // Whoever sits in every shop that it has took his part of what they left over home week by week ([`Works::takes_home`]). So as much as has come up since the last quarter day belongs to the others, and only what is paid out beyond that to all.
        let theirs = if others != all && others.iter().any(|p| *p > 0.0) { out.min(came) } else { 0.0 };
        let shares = share_out(Coin::from_f64(theirs).0, &others).into_iter().zip(share_out(Coin::from_f64(out - theirs).0, &all));
        // Paid on the share itself, so that the books know what for.
        for ((deal, ..), part) in owners.iter().zip(shares.map(|s| s.0 + s.1)) {
            if part > 0 { tray.book(who, 0, BookAct::Settle { deal: *deal, coin: Coin(part) }); }
        }
    }

    /// What it has put into those of its works that do not stand empty was at risk for another quarter. What it loses with one is written down on the day on which that goes cold ([`Works::gives_up`]).
    fn goes_through(&mut self, id: FirmId, look: &Look) {
        let risked = self.firms[id].works.iter().map(|w| &self.works[*w]).filter(|w| !w.stands_empty()).map(|w| w.standing() / 4.0).sum();
        self.firms[id].lived.risks(look.givens, look.day, On::Share, risked, 0.0);
    }

    /// One of its works goes cold, and it gives up all that still stood there, as a banker does with a debt that is not paid (`banks::ledger`).
    pub(crate) fn gives_up(&mut self, works: WorksId, look: &Look) {
        let w = &self.works[works];
        let (f, stood) = (&mut self.firms[w.firm], w.standing());
        if stood <= 0.0 || f.given_up.iter().any(|g| g.0 == works) { return; }
        f.given_up.push((works, stood));
        f.lived.risks(look.givens, look.day, On::Share, 0.0, stood);
        f.touched = look.day;
    }

    /// It burns there again under the same firm, and what that had given up is back.
    pub(crate) fn is_back(&mut self, works: WorksId, look: &Look) {
        let f = &mut self.firms[self.works[works].firm];
        let Some(n) = f.given_up.iter().position(|g| g.0 == works) else { return };
        let gone = f.given_up.remove(n).1;
        f.lived.risks(look.givens, look.day, On::Share, 0.0, -gone);
        f.touched = look.day;
    }

    /// Somebody has paid for one of its works. Of one that it had given up for lost so much has come back after all.
    pub(crate) fn has_back(&mut self, id: FirmId, works: WorksId, coin: Coin, look: &Look) {
        let f = &mut self.firms[id];
        let Some(n) = f.given_up.iter().position(|g| g.0 == works) else { return };
        let gone = f.given_up.remove(n).1;
        f.lived.risks(look.givens, look.day, On::Share, 0.0, -gone.min(coin.to_f64()));
    }

    /// How a works reckons when more coin is to go into it: it has to earn back what its firm has seen lost by such plans as well.
    pub(crate) fn wary(&self, w: &Workplace, look: &Look) -> Habit { Habit { patience: judging::asks(w.mind.patience, self.firms[w.firm].fears(look)), ..w.mind } }

    /// The town in which its owners are looked for. Whoever has a small shop sits in it, so that is where the shop stands: a pit that somebody of one town has dug under the next, or whose ground sells there now, has a firm that is at home elsewhere.
    pub(crate) fn where_it_sits(&self, id: FirmId) -> TownId {
        let f = &self.firms[id];
        let mut works = f.works.iter().map(|w| &self.works[*w]);
        works.next().filter(|w| w.small && works.all(|o| o.small)).map_or(f.home, |w| w.town)
    }

    /// Once a year a keeper of a small shop may want to be out of it: he is old, or has seen a better living.
    /// The shop stays and he goes. His part is offered to whoever in the town has the coin, at what the firm
    /// is worth by its books, and whoever takes some of it pays him. What nobody wants he keeps.
    pub(crate) fn hand_on(&mut self, look: &Look, tray: &mut Tray) {
        for id in self.firms.ids().collect::<Vec<_>>() {
            let f = &self.firms[id];
            if f.gone.is_some() || !look.turn(f.key, 365, "who wants to be out of it") || self.begun.iter().any(|b| b.firm == id) || self.has_a_list_out(id) { continue; }
            // Shops with masters in them are handed on at home (`people/shop.rs`).
            let small = !f.works.is_empty() && f.works.iter().all(|w| self.works[*w].small && !self.works[*w].has_masters());
            let Some(purse) = f.purse.filter(|_| small && f.worth > f.owes) else { continue };
            let who = Party::Firm(id);
            let owners = look.books.owners(who);
            let whole: u32 = owners.iter().map(|o| o.3).sum();
            let luck = look.luck(f.key, "an owner hands it on");
            let Some((_, (deal, _, to, parts))) = owners.into_iter().enumerate().find(|(n, _)| luck.nth(*n as i64).happens(look.given(&HANDS_ON))) else { continue };
            let worth = f.worth - f.owes;
            let coin = Coin::from_f64(worth * parts as f64 / whole.max(1) as f64);
            if coin < Coin(ONE) { continue; }
            let until = look.day + look.given(&LIST_OPEN) as i32;
            let why = Said::new("works.stake.handed_on").with(Arg::Firm(id));
            tray.call(board::Call::Stake { by: who, purse, town: self.where_it_sits(id), coin, earns: f.earned / worth, parts, until, why, gains: None, whose: None });
            self.firms[id].sells = Some(Sells { deal, to, whole, until });
        }
    }

    /// Whoever buys into a shop pays its firm, and that hands it to whoever goes. True if it was such coin.
    pub(crate) fn bought_in(&mut self, id: FirmId, coin: Coin, tray: &mut Tray) -> bool {
        let (Some(s), Some(purse)) = (self.firms[id].sells, self.firms[id].purse) else { return false };
        tray.book(Party::Firm(id), 0, BookAct::Pay { from: purse, to: s.to, most: coin, why: Why::Moved });
        true
    }

    /// When the list closes, as many parts as others have bought are his no more.
    pub(crate) fn sold_out_of_it(&mut self, look: &Look, tray: &mut Tray) {
        for (id, f) in self.firms.iter_mut() {
            let Some(s) = f.sells.filter(|s| look.day > s.until + 2) else { continue };
            f.sells = None;
            let owners = look.books.owners(Party::Firm(id));
            let Some(his) = owners.iter().find(|o| o.0 == s.deal).map(|o| o.3) else { continue };
            let sold = owners.iter().map(|o| o.3).sum::<u32>().saturating_sub(s.whole);
            if sold == 0 { continue; }
            let act = if sold >= his { BookAct::End { deal: s.deal } } else { BookAct::Alter { deal: s.deal, terms: Terms::Owned { of: Party::Firm(id), parts: his - sold }, until: None } };
            tray.book(Party::Firm(id), 0, act);
        }
    }

    /// The loans of a firm itself, the dearest first: those of works that are no more.
    fn loans_of(&self, id: FirmId, look: &Look) -> Vec<DealId> {
        let mut loans: Vec<(Price, DealId)> = look
            .books
            .owes(Party::Firm(id))
            .into_iter()
            .filter_map(|d| match look.books.deal(d).terms {
                Terms::Loan { rate, .. } => Some((rate, d)),
                // Whoever sold something on trust to one of its works.
                Terms::Trust { .. } => Some((Price(0), d)),
                _ => None,
            })
            .collect();
        loans.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        loans.into_iter().map(|l| l.1).collect()
    }

    /// Pounds that the hands of its works and the lenders of both should have had already, and
    /// what the firm itself has to pay its lenders until it shares out again.
    fn waited_for(&self, id: FirmId, look: &Look) -> f64 {
        let hands: f64 = self.firms[id].works.iter().map(|w| unpaid(look, Party::Works(*w))).sum();
        let works: f64 = self.firms[id].works.iter().flat_map(|w| self.works[*w].loans.iter()).map(|d| look.books.deal(*d)).filter(|d| d.ended.is_none()).map(|d| d.behind.to_f64()).sum();
        let own: f64 = self.loans_of(id, look).into_iter().map(|d| look.books.deal(d)).map(|d| d.behind.to_f64() + d.a_year().0 / 4.0).sum();
        hands + works + own
    }

    /// What nobody owns falls to people of the place who live on such things: so it was in
    /// the old country before anybody counted, and so it is when an owner leaves no heir.
    fn find_owners(&mut self, id: FirmId, look: &Look, tray: &mut Tray) {
        let f = &self.firms[id];
        let Some(purse) = f.purse else { return };
        let mut here: Vec<(GroupId, f64)> = look
            .board
            .groups_in(self.where_it_sits(id))
            .filter(|(_, g)| g.women + g.men > 0)
            .map(|(id, g)| {
                let near = match g.lives_on {
                    LivesOn::Business => 4.0,
                    LivesOn::Property => 2.0,
                    LivesOn::Shopwork | LivesOn::Office | LivesOn::Savings => 0.5,
                    LivesOn::Land => 0.2,
                    LivesOn::Study => 0.0,
                };
                (id, near * (g.women + g.men) as f64)
            })
            .collect();
        let luck = look.luck(f.key, "who comes into it");
        let mut parts = Vec::new();
        // Two or three of them, never the whole town.
        for n in 0..3 {
            let weights: Vec<f64> = here.iter().map(|h| h.1).collect();
            let Some(k) = luck.nth(n).pick(&weights) else { break };
            parts.push(here.remove(k).0);
        }
        let of = Party::Firm(id);
        for ((n, group), part) in parts.iter().enumerate().zip([500u32, 300, 200]) {
            let to = Party::Group(*group);
            let Some(theirs) = look.books.purses_of(to).first().copied() else { continue };
            tray.book(of, 0, BookAct::Agree(own_deal(f.key.and(look.day.0 as i64 as u64).and(n as u64), of, purse, to, theirs, part, look.day)));
        }
    }

    /// What a firm is worth, all its works by what they will earn and what they cost, and
    /// what they owe.
    fn worth(&self, id: FirmId, look: &Look) -> (f64, f64) {
        let f = &self.firms[id];
        let mut worth = f.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64());
        let mut owes: f64 = self.loans_of(id, look).into_iter().map(|d| owed(look, d)).sum();
        for w in &f.works {
            let w = &self.works[*w];
            let stands = w.standing();
            let paid: f64 = w.lines.iter().map(|l| l.paid).sum();
            let hope = Hope { a_year: ByYear::of(w.accounts.earns()), grows: 0.0, years: look.given(&HORIZON), wait: 0.0, scrap: 0.0, patience: f.temper.patience() };
            let worn = if paid > 0.0 { 1.0 - stands / paid } else { 0.0 };
            worth += cost::pledge_worth(paid, paid, worn, &hope).max(0.0) + w.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()) + w.tab.stock + w.tab.owed;
            owes += w.loans.iter().map(|d| owed(look, *d)).sum::<f64>() + w.tab.owes;
        }
        (worth, owes)
    }
}
