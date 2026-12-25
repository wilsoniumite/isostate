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
use board::{Block, Fact, Look, OwnShop, Thing, Tray, Value};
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
    /// Which of its masters has most put by, and how much that is.
    pub fn richest(&self, look: &Look) -> Option<(GroupId, f64)> {
        if !self.has_masters() { return None; }
        self.sits.iter().filter_map(|s| Some((s.by, look.board.groups.get(s.by)?.one_home as f64))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
    }
    /// The part of the work of a trade that its masters do. One that stands still would begin with their own hours.
    pub fn own_part(&self, trade: TradeId) -> f64 {
        if !self.has_masters() { return 0.0; }
        self.post(trade).map(|p| &self.posts[p]).map_or(1.0, |p| if p.want > 1e-9 { (p.own / p.want).min(1.0) } else { 1.0 })
    }
}

/// Puts the hours of the masters where they save most, when it is known how many hours each trade has work for.
pub fn spread(w: &mut Workplace) {
    let (mut left, mut boys) = if w.has_masters() { (w.own_hours(), w.boys * w.boy_does) } else { (0.0, 0.0) };
    for p in &mut w.posts { (p.own, p.boys) = (0.0, 0.0); }
    if left + boys <= 0.0 { return; }
    let mut order: Vec<usize> = (0..w.posts.len()).collect();
    order.sort_by(|a, b| w.posts[*b].usual.total_cmp(&w.posts[*a].usual).then(a.cmp(b)));
    for n in order {
        let p = &mut w.posts[n];
        p.own = left.min(p.want);
        p.boys = boys.min(p.want - p.own);
        p.have += p.own + p.boys;
        (left, boys) = (left - p.own, boys - p.boys);
    }
}

/// Some families say how they mean to go on.
pub fn sits(w: &mut Workplace, by: GroupId, hours: f64, worth: f64, look: &Look) {
    if !w.small { return; }
    let first = w.sits.is_empty();
    // Those of a group that went over into another are counted with that one, which speaks for all of them now.
    let mut due = 0.0;
    w.sits.retain(|s| {
        let gone = s.by != by && look.board.groups.get(s.by).is_none_or(|g| g.gone.is_some());
        if gone { due += s.due; }
        !gone
    });
    match w.sits.iter_mut().find(|s| s.by == by) {
        Some(s) => (s.hours, s.worth, s.on) = (hours, worth, look.day),
        None => w.sits.push(Sits { by, hours, worth, on: look.day, due: 0.0 }),
    }
    if let Some(s) = w.sits.iter_mut().find(|s| s.by == by) { s.due += due; }
    w.sits.sort_by_key(|s| s.by);
    week::count(w, look);
    w.touched = look.day;
    if !first { return; }
    // From today on nobody is paid for a part of the work.
    for n in 0..w.lines.len() {
        if let Some((sum, fuel)) = crate::sums::reckon(&w.lines[n], w, look) { (w.lines[n].sum, w.lines[n].fuel) = (sum, fuel); }
    }
}

/// Once a month: who lives with the masters and eats at their table.
///
/// A journeyman without a family of his own sleeps under the roof of the shop, and what that is worth comes off his wage; and there is a boy, who is paid nothing and
/// learns the trade. Both cost the house what one more at the table costs, and the shop reckons them at that. Whoever earns so much that bed and board are the smaller
/// part of it would sooner have a room of his own ([`BOARDS_FROM`]), so the custom goes as people live better.
pub fn who_lives_in(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    let who = Party::Works(id);
    let town = look.board.living.get(w.town);
    let day = crate::sums::day_hours(look, w.town).max(1.0);
    w.keep = town.map_or(0.0, |t| t.keep as f64);
    let at_home = w.has_masters() && !w.is_cold() && w.keep > 0.0;
    let an_hour = w.keep / (day * cost::WORK_DAYS);
    for job in &mut w.jobs {
        let single = if let Party::Group(g) = look.books.deal(job.deal).to { look.board.groups.get(g).map_or(0.0, |g| g.single as f64) } else { 0.0 };
        let lives_in = if at_home && job.wage > an_hour { single * (an_hour / job.wage / look.given(&BOARDS_FROM)).min(1.0) } else { 0.0 };
        let keep = lives_in * an_hour;
        if (keep - job.keep).abs() <= look.given(&WAGE_TALKED_OF) * job.wage { continue; }
        (job.keep, job.lives_in) = (keep, lives_in);
        let deal = look.books.deal(job.deal);
        let terms = Terms::Job { trade: job.trade, hours_a_day: Amount::from_f64(job.hours), wage: Price::from_f64(job.wage - keep) };
        tray.book(who, 0, BookAct::Alter { deal: job.deal, terms, until: deal.until });
    }

    // A boy is taken where there is more to do than the master does himself, and where what he does is worth his keep over the year.
    let craft = craft_of(w, look).filter(|t| at_home && look.facts.trades[*t].asks_a_master());
    let shops: f64 = w.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.count as f64).sum();
    let there = craft.and_then(|t| town?.bound.iter().find(|b| b.0 == t).map(|b| (b.1 as f64, b.2 as f64)));
    let target = match (craft, there) {
        (Some(t), Some((boys, does))) if does > 0.0 && does * cost::WORK_DAYS * cost::wage(look, w.town, t) > w.keep => {
            w.boy_does = does;
            let all = look.board.crafts_of(w.town).iter().find(|c| c.trade == t).map_or(0.0, |c| c.shops as f64);
            let wants = w.posts.iter().map(|p| p.want).sum::<f64>() - w.own_hours();
            (boys * shops / all.max(shops).max(1e-9)).min(shops * look.given(&BOYS_A_SHOP)).min((wants / does).max(0.0))
        }
        _ => 0.0,
    };
    // He is bound for years, and leaves when he has learnt it.
    let first = w.boys == 0.0 && look.day - w.founded < 60;
    let years = craft.map_or(1.0, |t| look.facts.trades[t].work_years.max(1.0));
    w.boys = if !at_home { 0.0 } else if first { target } else if target > w.boys { w.boys + (target - w.boys) / 4.0 } else { (w.boys * (1.0 - 1.0 / (12.0 * years))).max(target) };
    week::count(w, look);
}

/// The trade that has most of the hours in a way of making something.
pub fn craft_in(facts: &facts::Catalogue, recipe: RecipeId) -> Option<TradeId> { facts.recipes[recipe].hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours).then(b.trade.cmp(&a.trade))).map(|h| h.trade) }

/// Heads at the table of the masters who are none of theirs: hired hands, and boys.
fn at_table(w: &Workplace, look: &Look) -> (f64, f64) { (w.jobs.iter().map(|j| j.hours * j.lives_in).sum::<f64>() / crate::sums::day_hours(look, w.town).max(1.0), w.boys) }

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
        // What the journeyman and the boy have eaten this week their house has paid.
        let (hands, boys) = at_table(w, look);
        let table = (hands + boys) * w.keep / WEEKS_IN_YEAR / w.sits.len().max(1) as f64;
        for s in &mut w.sits {
            let week = s.hours * DAYS * s.worth;
            s.due += week + table;
            w.accounts.month.own += week;
            w.accounts.month.gave += s.hours * DAYS;
            w.accounts.month.table += table;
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
        // Whoever has left a shop is in it no more. What he said last week was said of all that he had then, and whoever has taken it on will say his own.
        let owners = look.books.owners(Party::Firm(w.firm));
        let whole: f64 = owners.iter().map(|o| o.3 as f64).sum::<f64>().max(1.0);
        let stand: f64 = w.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.count as f64).sum();
        let left = owners.iter().filter(|o| o.1 == Party::Group(from)).map(|o| o.3 as f64).sum::<f64>() / whole * if to.is_some() { stand } else { (stand - shops as f64).max(0.0) };
        if let Some(s) = w.sits.iter_mut().find(|s| s.by == from) { s.hours *= left / (left + shops as f64).max(1e-9); }
        if left <= 0.0 { w.sits.retain(|s| s.by != from); }
        week::count(w, look);
        if to.is_some() {
            // Whoever has it now is a new face to those who let the last one have goods, but the shop is the same.
            self.handed_on(look.day, shops);
            return;
        }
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
    let (hands, boys) = at_table(w, look);
    OwnShop {
        shops: shops as f32,
        boards: hands as f32,
        boys: boys as f32,
        table: ((hands + boys) * w.keep) as f32,
        wants: wants as f32,
        saves: usual as f32,
        sits: w.posts.iter().map(|p| p.own).sum::<f64>() as f32,
        hired: w.hours() as f32,
        lacks: lacks as f32,
        fetches: (w.standing() * look.given(&PLANT_SEEN)) as f32,
        leaves: ((w.accounts.year.home + w.accounts.month.home - w.accounts.year.table - w.accounts.month.table) / of_a_year) as f32,
        gave: ((w.accounts.year.gave + w.accounts.month.gave) / of_a_year) as f32,
        elsewhere: ((w.accounts.year.own + w.accounts.month.own) / of_a_year) as f32,
    }
}

/// What the card of a small shop says of those who live from it: whose it is, who sits at the bench, who learns, and what is left to the family.
pub fn card(w: &Workplace, look: &Look) -> Vec<Block> {
    if !w.has_masters() { return Vec::new(); }
    let own = &w.told_own;
    let shops = (own.shops as f64).max(1.0);
    let fact = |term: &'static str, value: f64, unit: Unit, parts: Vec<(Word, f64)>| Block::Fact(Fact { term: Word::new(term), value: Value::Number(value, unit), parts, measure: None });
    let mut out = Vec::new();
    // Of a row of shops, how many belong to families of each group.
    let owners = look.books.owners(Party::Firm(w.firm));
    let whole: f64 = owners.iter().map(|o| o.3 as f64).sum::<f64>().max(1.0);
    let mut whose: Vec<(Thing, Option<Said>, f64)> = owners.iter().filter_map(|(_, who, _, parts)| if let Party::Group(g) = who { Some((*g, *parts as f64 / whole * shops)) } else { None }).map(|(g, n)| {
        let sits = w.sits.iter().any(|s| s.by == g && s.hours > 0.05);
        (Thing::Group(g), Some(Said::new(if sits { "works.own.sits" } else { "works.own.owns" }).with(Arg::Number(n.max(0.1), Unit::Count))), n)
    }).collect();
    whose.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    out.push(Block::Links { term: Word::new("works.own"), to: whose.into_iter().map(|x| (x.0, x.1)).collect() });
    if !w.joined.is_empty() {
        let to = w.joined.iter().rev().filter_map(|(day, who, _)| if let Party::Group(g) = who { Some((Thing::Group(*g), Some(Said::new("works.on_day").with(Arg::Day(*day))))) } else { None }).collect();
        out.push(Block::Links { term: Word::new("works.joined"), to });
    }
    if w.rents >= 1.0 { out.push(fact("works.own.rooms", w.rents.round(), Unit::Count, Vec::new())); }
    // Whose hours are in what is made there.
    let (his, boys): (f64, f64) = w.posts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.own, s.1 + p.boys));
    let in_house: f64 = w.jobs.iter().map(|j| j.hours * j.lives_in).sum();
    let parts: Vec<(Said, f64)> = [("works.own.his", his), ("works.own.boys_do", boys), ("works.own.lives_in", in_house), ("works.own.comes_in", w.hours() - in_house)].into_iter().filter(|p| p.1 > 0.05).map(|(k, n)| (Said::new(k), n)).collect();
    if !parts.is_empty() { out.push(Block::Shares { term: Word::new("works.own.work"), parts }); }
    if own.boards > 0.05 { out.push(fact("works.own.boards", own.boards as f64, Unit::Count, Vec::new())); }
    if own.boys > 0.05 { out.push(fact("works.own.boys", own.boys as f64, Unit::Count, Vec::new())); }
    out.push(fact("works.own.leaves", own.leaves as f64 / shops, Unit::PoundsAYear, vec![(Word::new("works.own.hours_worth"), own.elsewhere as f64 / shops), (Word::new("works.own.table"), own.table as f64 / shops)]));
    out
}

/// How the masters of small shops do beside those they hire, in plain lines: for `iso-run run --works`.
pub fn how_they_live(there: &[&Workplace], look: &Look) -> Vec<String> {
    let mut out = Vec::new();
    let with: Vec<&&Workplace> = there.iter().filter(|w| w.has_masters()).collect();
    let shops = |w: &Workplace| w.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.count).sum::<u32>();
    let sum = |f: &dyn Fn(&Workplace) -> f64| with.iter().map(|w| f(w)).sum::<f64>();
    let all = sum(&|w| shops(w) as f64).max(1.0);
    let own = sum(&|w| w.posts.iter().map(|p| p.own).sum());
    let paid = sum(&|w| w.posts.iter().map(|p| p.own * p.usual).sum());
    let worth = sum(&|w| w.posts.iter().map(|p| p.own).sum::<f64>() * if w.own_hours() > 0.0 { w.own_worth() } else { 0.0 });
    out.push(format!(
        "   {} of them, with {all:.0} shops, have masters: a day {own:.0} hours of theirs ({:.1} a shop) and {:.0} of hands who are paid; an hour is worth {:.5} to them, where a hired one costs {:.5}",
        with.len(), own / all, sum(&|w| w.hours()), worth / own.max(1e-9), paid / own.max(1e-9)
    ));
    let year = |f: &dyn Fn(&OwnShop) -> f32| sum(&|w| f(&w.told_own) as f64);
    out.push(format!("   a shop leaves {:.1} pounds a year to its master, its benches would fetch {:.1}; {:.0} pounds are lacking in all of them; without anybody who sits there: {}", year(&|o| o.leaves) / all, year(&|o| o.fetches) / all, year(&|o| o.lacks), there.len() - with.len()));
    let of = |f: &dyn Fn(&Flows) -> f64| sum(&|w| f(&w.accounts.year));
    out.push(format!(
        "   in the last year they sold for {:.0} and paid {:.0} for goods, {:.0} in wages, {:.0} in rents and dues, {:.0} for mending and {:.0} to lenders; {:.0} went home and not back, {:.0} were eaten at the table, and the hours of the masters were worth {:.0} elsewhere",
        of(&|a| a.sales), of(&|a| a.goods), of(&|a| a.wages), of(&|a| a.dues), of(&|a| a.mending), of(&|a| a.lenders), of(&|a| a.home), of(&|a| a.table), of(&|a| a.own)
    ));
    out.push(format!("   one more at the table costs {:.2} pounds a year, a journeyman's hours of a year {:.2}", sum(&|w| w.keep) / with.len().max(1) as f64, paid / own.max(1e-9) * 2800.0));
    out.push(format!("   {:.0} hired hands and {:.0} boys live with them, for {:.0} pounds a year; hands who are paid have {:.0} in 100 of their wage in bed and board", year(&|o| o.boards), year(&|o| o.boys), year(&|o| o.table), 100.0 * sum(&|w| w.jobs.iter().map(|j| j.hours * j.keep).sum()) / sum(&|w| w.jobs.iter().map(|j| j.hours * j.wage).sum()).max(1e-9)));
    // Those in which hired hands do what others do at home, and those in rooms that are hired.
    let mut bench: Vec<(&str, u32)> = Vec::new();
    for l in there.iter().flat_map(|w| &w.lines).filter(|l| l.cold.is_none()) {
        let r = &look.facts.recipes[l.recipe];
        if !r.name.ends_with("+hired_hands") { continue; }
        let good = look.facts.goods[r.main()].name.as_str();
        match bench.iter_mut().find(|b| b.0 == good) { Some(b) => b.1 += l.count, None => bench.push((good, l.count)) }
    }
    bench.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let many: u32 = bench.iter().map(|b| b.1).sum();
    out.push(format!("   {many} shops have done by hired hands what others do at home: {}", bench.iter().take(14).map(|b| format!("{} {}", b.0, b.1)).collect::<Vec<_>>().join(", ")));
    out.push(format!("   {:.0} rooms are hired by them", there.iter().map(|w| w.rents).sum::<f64>()));
    // Of the shops, those whose masters live by the trade, and what the owners live on.
    let mut lives: Vec<(String, f64)> = Vec::new();
    for w in &with {
        let craft = craft_of(w, look);
        let owners = look.books.owners(Party::Firm(w.firm));
        let whole: f64 = owners.iter().map(|o| o.3 as f64).sum::<f64>().max(1.0);
        for (_, who, _, parts) in owners {
            let name = match who { Party::Group(g) => { let g = &look.board.groups[g]; if g.trade.is_some() && g.trade == craft { "the trade itself".to_string() } else { format!("{:?}", g.lives_on) } } Party::Firm(_) => "a firm".to_string(), _ => "others".to_string() };
            let n = shops(w) as f64 * parts as f64 / whole;
            match lives.iter_mut().find(|l| l.0 == name) { Some(l) => l.1 += n, None => lives.push((name, n)) }
        }
    }
    lives.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.push(format!("   their masters live by: {}", lives.iter().map(|(n, x)| format!("{n} {x:.0}")).collect::<Vec<_>>().join(", ")));
    out
}
