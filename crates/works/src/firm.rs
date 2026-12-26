//! Firms: who owns them, what they share out, what they keep for a plan.

use crate::Works;
use crate::begin::own_deal;
use crate::given::*;
use crate::market_day::{owed, unpaid};
use crate::memory::{Sells, WEEKS_IN_YEAR, Workplace};
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{LivesOn, Look, Tray, WorksState};
use books::{BookAct, Terms, Why};
use cost::Hope;
use judging::On;
use market::Habit;

/// Leases, partnerships, yearly accounts.
const LAW: &str = "law_accounts";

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
            let week = (large as f64 * look.given(&PAPERS_A_WORKS) + f.owners.len() as f64 * look.given(&PAPERS_AN_OWNER)) / WEEKS_IN_YEAR;
            // An hour of somebody who knows the law is worth no less than an overseer's.
            let line = &look.board.wares[(f.home, ware)];
            let worth = line.price.or(line.slow).unwrap_or_else(|| Price::from_f64(cost::wage(look, f.home, manager)));
            let spend = (worth.to_f64() * 2.0 * week).min((look.books.can_pay(purse) - f.pledged).to_f64() / WEEKS_IN_YEAR);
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

    /// Once a quarter, each on its own day: the owners are looked up, a part of what came
    /// in is kept for plans and for lenders who wait, and the rest is shared out. Lenders come
    /// before owners (design page 11): a firm that has nothing more to run pays them off with
    /// all it has before anybody gets a share.
    pub(crate) fn share_out(&mut self, id: FirmId, look: &Look, tray: &mut Tray) {
        let who = Party::Firm(id);
        if self.firms[id].purse.is_none() { return; }
        let owners = look.books.owners(who);
        let (worth, owes) = self.worth(id, look);
        let f = &mut self.firms[id];
        f.touched = look.day;
        f.worth = worth;
        f.owes = owes;
        f.earned = f.earned * 0.75 + f.quarter;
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
        let coin = self.firms[id].free(look);
        let ends = self.firms[id].works.is_empty();
        // Wages and rents that were never paid come before the lenders, and fall due by
        // themselves.
        let first = unpaid(look, who);
        let (keep, share) = if ends { (first + self.pay_lenders(id, (coin - first).max(0.0), look, tray), 1.0) } else { (first + self.waited_for(id, look), look.given(&SHARED_OUT)) };
        let f = &mut self.firms[id];
        let plans = if ends { 0.0 } else { (f.quarter.max(0.0) * look.given(&SAVES)).max(f.saving) };
        f.quarter = 0.0;
        // What was kept and no plan came for goes to the owners too, by and by.
        f.saving *= 0.75;
        let out = (coin - keep - plans).max(0.0) * share;
        let shares = share_out(Coin::from_f64(out).0, &owners.iter().map(|o| o.3 as f64).collect::<Vec<_>>());
        // Paid on the share itself, so that the books know what for. What its last things have fetched is no
        // earning: it is what the owners put in, or what is left of it.
        for ((deal, _, to, _), part) in owners.iter().zip(shares) {
            if part <= 0 { continue; }
            tray.book(who, 0, if ends { BookAct::Pay { from: look.books.deal(*deal).from_purse, to: *to, most: Coin(part), why: Why::WoundUp } } else { BookAct::Settle { deal: *deal, coin: Coin(part) } });
        }
    }

    /// What it has put into its works was at risk for another quarter. Of one that was let go cold it gives up all that
    /// still stood, as a banker does with a debt that is not paid (`banks::ledger`); if somebody lights it again it is back.
    fn goes_through(&mut self, id: FirmId, look: &Look) {
        let f = &self.firms[id];
        let (mut risked, mut lost, mut given_up) = (0.0, 0.0, Vec::new());
        for w in &f.works {
            let had = f.given_up.iter().find(|g| g.0 == *w).map_or(0.0, |g| g.1);
            let works = &self.works[*w];
            if matches!(works.state, WorksState::Cold | WorksState::Derelict) {
                let gone = if had > 0.0 { had } else { works.standing() };
                lost += gone - had;
                given_up.push((*w, gone));
            } else {
                risked += works.standing() / 4.0;
                lost -= had;
            }
        }
        let f = &mut self.firms[id];
        f.given_up = given_up;
        f.lived.risks(look.givens, look.day, On::Share, risked, lost);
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

    /// Once a year a keeper of a small shop may want to be out of it: he is old, or has seen a better living.
    /// The shop stays and he goes. His part is offered to whoever in the town has the coin, at what the firm
    /// is worth by its books, and whoever takes some of it pays him. What nobody wants he keeps.
    pub(crate) fn hand_on(&mut self, look: &Look, tray: &mut Tray) {
        for id in self.firms.ids().collect::<Vec<_>>() {
            let f = &self.firms[id];
            if f.gone.is_some() || !look.turn(f.key, 365, "who wants to be out of it") || self.begun.iter().any(|b| b.firm == id) { continue; }
            // Shops with masters in them are handed on at home (`people/shop.rs`).
            let small = !f.works.is_empty() && f.works.iter().all(|w| self.works[*w].small && !self.works[*w].has_masters());
            let Some(purse) = f.purse.filter(|_| small && f.sells.is_none() && f.worth > f.owes) else { continue };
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
            tray.call(board::Call::Stake { by: who, purse, town: f.home, coin, earns: f.earned / worth, parts, until, why, gains: None, whose: None });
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

    /// Pays off as much of them as so many pounds will. Tells how much that was.
    fn pay_lenders(&self, id: FirmId, most: f64, look: &Look, tray: &mut Tray) -> f64 {
        let mut left = most;
        for id_ in self.loans_of(id, look) {
            if left <= 0.0 { break; }
            let deal = look.books.deal(id_);
            let (owed, rate) = match &deal.terms {
                Terms::Loan { owed, rate, .. } => (*owed, *rate),
                Terms::Trust { owed, .. } => (*owed, Price(0)),
                _ => continue,
            };
            // With the interest since the last payment, which the books add on the day.
            let all = owed.to_f64() * (1.0 + rate.to_f64() * deal.every as f64 / DAYS_IN_YEAR as f64);
            let act = if left >= all { BookAct::End { deal: id_ } } else { BookAct::Settle { deal: id_, coin: Coin::from_f64(left) } };
            tray.book(Party::Firm(id), 0, act);
            left -= all.min(left);
        }
        most - left
    }

    /// Pounds that the hands of its works and the lenders of both should have had already, and
    /// what the firm itself has to pay its lenders until it shares out again.
    fn waited_for(&self, id: FirmId, look: &Look) -> f64 {
        let hands: f64 = self.firms[id].works.iter().map(|w| unpaid(look, Party::Works(*w))).sum();
        let works: f64 = self.firms[id].works.iter().flat_map(|w| self.works[*w].loans.iter()).map(|d| look.books.deal(*d)).filter(|d| d.ended.is_none()).map(|d| d.behind.to_f64()).sum();
        let own: f64 = self.loans_of(id, look).into_iter().map(|d| look.books.deal(d)).map(|d| d.behind.to_f64() + d.a_year() / 4.0).sum();
        hands + works + own
    }

    /// What nobody owns falls to people of the place who live on such things: so it was in
    /// the old country before anybody counted, and so it is when an owner leaves no heir.
    fn find_owners(&mut self, id: FirmId, look: &Look, tray: &mut Tray) {
        let f = &self.firms[id];
        let Some(purse) = f.purse else { return };
        let mut here: Vec<(GroupId, f64)> = look
            .board
            .groups
            .iter()
            .filter(|(_, g)| g.town == f.home && g.gone.is_none() && g.women + g.men > 0)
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
            let hope = Hope { a_year: w.accounts.earns(), grows: 0.0, years: look.given(&HORIZON), wait: 0.0, scrap: 0.0, patience: f.temper.patience() };
            let worn = if paid > 0.0 { 1.0 - stands / paid } else { 0.0 };
            worth += cost::pledge_worth(paid, paid, worn, &hope).max(0.0) + w.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()) + w.tab.stock + w.tab.owed;
            owes += w.loans.iter().map(|d| owed(look, *d)).sum::<f64>() + w.tab.owes;
        }
        (worth, owes)
    }
}
