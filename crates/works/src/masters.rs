//! A small shop and those whose own it is.
//!
//! Nearly every shop of 1750 was a master with his family, a journeyman and a boy, and he lived on what it sold. So a
//! works that is small ([`SEEN_FROM`]) belongs to families that work in it themselves, and no trade is named for that. They say once a
//! week how many hours they give and for how much they would sooner do something else (`Call::Sits`, by `people/shop.rs`). Their hours go
//! where they save most: he sees to the books and cuts the leather, and the journeyman sweeps. What is left to do is done by hands who are
//! paid ([`crate::market_day::hands`]).
//!
//! **An hour of his costs the shop what it is worth to him, and nobody is paid for it** ([`RunSum::own`]). So when hides are dear and shoes
//! are cheap a shop with a master in it goes on where one with hired hands would stop, and he lives thinly; and in a week without thread
//! it stands still and costs nothing, for he is digging his garden. A bench at home reckons in just the same way (`people/making.rs`), and that is why
//! the two can stand in one market.
//!
//! **House and shop have one purse.** What is not needed for the stuff and the hands of the weeks that come he takes home every week
//! ([`takes_home`]), and what is lacking he brings from there, as far as his family can spare it.
//!
//! Whether to keep the shop, to hand it on or to shut it is a question for his family and stands there. A works without anybody
//! who sits in it, because it is large or because it is some landlord's, decides for itself as before (`year`).

use crate::Works;
use crate::given::*;
use crate::market_day::{owed, unpaid};
use crate::memory::*;
use crate::{machine, week};
use base::*;
use board::{Look, OwnShop, Tray};
use books::{BookAct, Terms, Why};
use serde::{Deserialize, Serialize};

/// Those of one group who have a shop here, as they last said.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sits {
    pub by: GroupId,
    /// Hours of a working day, of somebody who knows the trade, and pounds for which they would sooner do something else in one.
    pub hours: f64,
    pub worth: f64,
    pub on: Day,
    /// Pounds that the hours they have given were worth to them and that they have not taken home yet.
    pub due: f64,
}

/// Whoever has not been heard of for so many days has gone: everybody says it once a week.
const SILENT: i32 = 20;

impl Workplace {
    /// Is it a shop with somebody of its own in it?
    pub fn has_masters(&self) -> bool { self.small && !self.sits.is_empty() }
    /// Hours a day that its masters give.
    pub fn own_hours(&self) -> f64 { self.sits.iter().map(|s| s.hours).sum() }
    /// Pounds that an hour of theirs is worth to them. Where none of them has anything to do there today, what the first of them would come for.
    pub fn own_worth(&self) -> f64 {
        let hours = self.own_hours();
        if hours > 1e-9 { self.sits.iter().map(|s| s.hours * s.worth).sum::<f64>() / hours } else { self.sits.iter().map(|s| s.worth).fold(f64::INFINITY, f64::min) }
    }
    /// The part of the work of a trade that its masters do. One that stands still would begin with their own hours.
    pub fn own_part(&self, trade: TradeId) -> f64 {
        if !self.has_masters() { return 0.0; }
        self.post(trade).map(|p| &self.posts[p]).map_or(1.0, |p| if p.want > 1e-9 { (p.own / p.want).min(1.0) } else { 1.0 })
    }
}

/// Puts the hours of the masters where they save most, when it is known how many hours each trade has work for.
pub fn spread(w: &mut Workplace) {
    let mut left = if w.small { w.own_hours() } else { 0.0 };
    for p in &mut w.posts { p.own = 0.0; }
    if left <= 0.0 { return; }
    let mut order: Vec<usize> = (0..w.posts.len()).collect();
    order.sort_by(|a, b| w.posts[*b].usual.total_cmp(&w.posts[*a].usual).then(a.cmp(b)));
    for n in order {
        let p = &mut w.posts[n];
        p.own = left.min(p.want);
        p.have += p.own;
        left -= p.own;
    }
}

/// Some families say how they mean to go on.
pub fn sits(w: &mut Workplace, by: GroupId, hours: f64, worth: f64, look: &Look) {
    if !w.small { return; }
    let first = w.sits.is_empty();
    match w.sits.iter_mut().find(|s| s.by == by) {
        Some(s) => (s.hours, s.worth, s.on) = (hours, worth, look.day),
        None => w.sits.push(Sits { by, hours, worth, on: look.day, due: 0.0 }),
    }
    w.sits.sort_by_key(|s| s.by);
    week::count(w, look);
    w.touched = look.day;
    if !first { return; }
    // From today on nobody is paid for a part of the work.
    for n in 0..w.lines.len() {
        if let Some((sum, fuel)) = crate::sums::reckon(&w.lines[n], w, look) { (w.lines[n].sum, w.lines[n].fuel) = (sum, fuel); }
    }
}

/// Pounds in the purse beyond what the weeks that come take, wages and debts that wait, mending and machines.
pub fn over(id: WorksId, w: &Workplace, look: &Look) -> f64 {
    let mending: f64 = w.mends.iter().flat_map(|m| m.goods.iter()).map(|(g, a)| a * w.shelf(*g).map_or(0.0, |s| w.shelves[s].usual)).sum();
    // Wages that were never paid come before lenders and owners, also those of hands who have been sent home since. Nor is it the owners' as
    // long as somebody waits for the price of what was worked up.
    w.free(look) - w.keeps(look) - unpaid(look, Party::Works(id)) - mending - machine::to_pay(w, look) - w.tab.net()
}

/// Half of what is over goes to the lenders, the dearest first, while there are any. Where no fire burns nothing more will come in, and lenders
/// come before owners. Tells how much that was.
pub fn pays_lenders(id: WorksId, w: &mut Workplace, over: f64, look: &Look, tray: &mut Tray) -> f64 {
    let mut loans: Vec<(Price, DealId)> = w.loans.iter().filter_map(|d| match look.books.deal(*d).terms { Terms::Loan { rate, .. } => Some((rate, *d)), _ => None }).collect();
    loans.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let owes: f64 = loans.iter().map(|l| owed(look, l.1)).sum();
    let paid = if w.is_cold() { over.min(owes) } else { (over * look.given(&TO_LENDERS)).min(owes) };
    let mut back = paid;
    for (_, deal) in loans {
        if back < 1.0 { break; }
        let part = back.min(owed(look, deal));
        tray.book(Party::Works(id), 0, BookAct::Settle { deal, coin: Coin::from_f64(part) });
        w.accounts.month.lenders += part;
        back -= part;
    }
    paid
}

impl Works {
    /// Once a week a master takes home what the shop does not need: first what the hours of each family were worth, and what is over after that by their
    /// parts in it. What belongs to somebody who does not sit there goes to the firm, and is shared out like the earnings of any other.
    pub(crate) fn takes_home(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        w.sits.retain(|s| look.day - s.on <= SILENT);
        let Some(purse) = w.purse.filter(|_| w.has_masters() && w.stands()) else { return };
        for s in &mut w.sits {
            let week = s.hours * DAYS * s.worth;
            s.due += week;
            w.accounts.month.own += week;
        }
        let over = over(id, w, look);
        if over <= w.keeps(look) * look.given(&OVER_FROM) { return; }
        let mut rest = over - pays_lenders(id, w, over, look, tray);
        let who = Party::Works(id);
        let owners = look.books.owners(Party::Firm(w.firm));
        let purse_of = |by: GroupId| look.books.purse_at(Party::Group(by), w.town).or_else(|| look.books.purses_of(Party::Group(by)).first().copied());
        let due: f64 = w.sits.iter().map(|s| s.due).sum();
        let part = if due > 0.0 { (rest / due).min(1.0) } else { 0.0 };
        rest -= due * part;
        let whole: f64 = owners.iter().map(|o| o.3 as f64).sum::<f64>().max(1.0);
        let mut home = 0.0;
        for s in &mut w.sits {
            let parts = owners.iter().filter(|o| o.1 == Party::Group(s.by)).map(|o| o.3 as f64).sum::<f64>();
            let theirs = s.due * part + rest * parts / whole;
            let Some(to) = purse_of(s.by).filter(|_| theirs > 0.0) else { continue };
            s.due *= 1.0 - part;
            home += theirs;
            tray.book(who, 0, BookAct::Pay { from: purse, to, most: Coin::from_f64(theirs), why: Why::OwnShop });
        }
        w.accounts.month.home += home;
        let others = over.min(rest + due * part) - home;
        let up = self.firms.get(w.firm).and_then(|f| f.purse).filter(|_| others > 1.0);
        if let Some(up) = up {
            tray.book(who, 0, BookAct::Pay { from: purse, to: up, most: Coin::from_f64(others), why: Why::Moved });
            self.firms[w.firm].quarter += others;
        }
    }

    /// Who the masters of the first day are: whoever lives by the trade of a shop in its town and is of an age for it, or, where nobody lives by that
    /// alone, somebody who works for his living. Every row of small shops belongs to some of them, by how many they are.
    pub(crate) fn first_masters(&mut self, look: &Look, tray: &mut Tray) {
        for (id, f) in self.firms.iter() {
            let Some(purse) = f.purse.filter(|_| f.gone.is_none() && !f.works.is_empty() && f.works.iter().all(|w| self.works[*w].small)) else { continue };
            if !look.books.owners(Party::Firm(id)).is_empty() { continue; }
            let shops: u32 = f.works.iter().flat_map(|w| &self.works[*w].lines).map(|l| l.count).sum();
            for (n, (group, parts)) in could_be_masters(&self.works[f.works[0]], f.home, shops, look).into_iter().enumerate() {
                let to = Party::Group(group);
                let Some(theirs) = look.books.purses_of(to).first().copied() else { continue };
                tray.book(Party::Firm(id), 0, BookAct::Agree(crate::begin::own_deal(f.key.and(n as u64), Party::Firm(id), purse, to, theirs, parts, look.day)));
            }
        }
    }
}

impl Works {
    /// Some of the shops in a row have changed hands, or nobody wanted them and they are shut.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn shops_pass(&mut self, id: WorksId, from: GroupId, to: Option<GroupId>, shops: u32, why: &Word, look: &Look, tray: &mut Tray) {
        let Some(w) = self.works.get_mut(id).filter(|w| w.state != board::WorksState::Gone) else { return };
        w.touched = look.day;
        if to.is_some() {
            // Whoever has it now is a new face to those who let the last one have goods, but the shop is the same.
            self.handed_on(look.day, shops);
            return;
        }
        w.sits.retain(|s| s.by != from || s.hours > 0.0);
        self.fewer_by(id, shops, why, look, tray);
    }
}

/// The trade that has most of the hours in what a works makes.
pub fn craft_of(w: &Workplace, look: &Look) -> Option<TradeId> {
    let mut hours: Vec<(TradeId, f64)> = Vec::new();
    for l in &w.lines {
        for h in &look.facts.recipes[l.recipe].hours { put(&mut hours, h.trade, h.hours * l.full(look.facts)); }
    }
    hours.into_iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|h| h.0)
}

/// Ages at which people have a shop of their own: from when a journeyman has saved enough until his strength goes. How likely one of so many years is a
/// master beside another at the best age for it.
fn of_an_age(years: f64) -> f64 { maths::ease(22.0, 35.0, years) * (1.0 - maths::ease(58.0, 72.0, years)) }

/// Which groups of a town would have so many shops of a kind, and how many parts in a thousand each.
fn could_be_masters(w: &Workplace, town: TownId, shops: u32, look: &Look) -> Vec<(GroupId, u32)> {
    let craft = craft_of(w, look);
    let year = look.day.year() as f64;
    let here = || look.board.groups_alive().filter(|(_, g)| g.town == town && g.gone.is_none() && g.women + g.men > 0);
    let many = |g: &board::GroupLine| (g.women + g.men) as f64 * of_an_age(year - g.born as f64 - 5.0);
    let mut some: Vec<(GroupId, f64)> = here().filter(|(_, g)| g.trade.is_some() && g.trade == craft).map(|(id, g)| (id, many(g))).filter(|g| g.1 > 0.0).collect();
    // He mends clocks, and the town has one of him: he is counted with those who live as he does.
    if some.is_empty() { some = here().filter(|(_, g)| g.lives_on == board::LivesOn::Shopwork).map(|(id, g)| (id, many(g))).filter(|g| g.1 > 0.0).collect(); }
    if some.is_empty() { some = here().filter(|(_, g)| matches!(g.lives_on, board::LivesOn::Land | board::LivesOn::Business)).map(|(id, g)| (id, many(g))).filter(|g| g.1 > 0.0).collect(); }
    // Of one shop there is one master, and of ten there are ten, each with luck of his own.
    let luck = look.luck(w.key, "whose the shops are");
    let mut parts: Vec<(GroupId, u32)> = Vec::new();
    let weights: Vec<f64> = some.iter().map(|s| s.1).collect();
    let draws = shops.clamp(1, 1000);
    for n in 0..draws {
        let Some(k) = luck.nth(n as i64).pick(&weights) else { break };
        let more = 1000 / draws + u32::from(n < 1000 % draws);
        match parts.iter_mut().find(|p| p.0 == some[k].0) { Some(p) => p.1 += more, None => parts.push((some[k].0, more)) }
    }
    parts
}

/// What the board says of a small shop to those whose it is.
pub fn line(id: WorksId, w: &Workplace, look: &Look) -> OwnShop {
    let shops: u32 = w.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.count).sum();
    if !w.small || shops == 0 || !w.stands() || w.shut { return OwnShop::default(); }
    let wants: f64 = w.posts.iter().map(|p| p.want).sum();
    // What an hour of paid hands costs: of all of them, since his go into the dearest first and in the end into all.
    let paid: f64 = w.posts.iter().map(|p| p.want * p.usual).sum();
    let usual = if wants > 1e-9 { paid / wants } else { w.posts.iter().map(|p| p.usual).fold(0.0, f64::max) };
    // A year that has only begun says as much of the whole as has passed of it.
    let months = ((look.day - w.founded.max(Day::FIRST)) as f64 / 365.0 * 12.0).max(1.0);
    let of_a_year = 1.0 - maths::pow(11.0 / 12.0, months);
    let lacks = if w.outlay() > 0.0 { (w.keeps(look) - w.spare(look)).max(0.0) + unpaid(look, Party::Works(id)) } else { 0.0 };
    OwnShop {
        shops: shops as f32,
        wants: wants as f32,
        saves: usual as f32,
        sits: w.posts.iter().map(|p| p.own).sum::<f64>() as f32,
        hired: w.hours() as f32,
        lacks: lacks as f32,
        fetches: (w.standing() * look.given(&PLANT_SEEN)) as f32,
        leaves: ((w.accounts.year.home + w.accounts.month.home) / of_a_year) as f32,
    }
}
