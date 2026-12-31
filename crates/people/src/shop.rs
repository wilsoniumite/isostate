//! A shop of one's own.
//!
//! Of a hundred families of shoemakers a dozen have a shop, and the others work for them, or at a bench at home. Whoever has one is counted with those who
//! live by the same trade, and what he has is a share in a firm whose works is small (`works/masters.rs`). Here is what his family makes of it.
//!
//! * **Whose hours go there.** As many as there is work for, up to all that the family has: his own, those of his wife between children and meals, and
//!   those of a son who has not learnt it yet ([`Shop::could`]). He stays away in the measure in which an hour of rest is worth more to
//!   him than the journeyman's wage that he saves, by the rule by which anybody sits at a bench in the evening ([`crate::making::evenings`]). So a master who has done well
//!   hires a hand more and is at the bench an hour less, and in the end he is an owner who looks in; and one who does badly comes back to it.
//! * **What an hour is worth to him** he says along with it: what else it would bring. For so much the shop reckons it ([`board::Call::Sits`]).
//! * **One purse.** What the shop leaves over comes home every week. What it lacks for hides goes there from the house, as far as the family can go without it.
//! * **Whether to go on.** What it has brought home over a year is held against what the same hours would have brought elsewhere, and what
//!   the benches would fetch. A shop that stands still costs no hours: the family has them for other things ([`crate::making`]). So a bad month shuts nothing, and
//!   a bad year does.
//! * **Who comes after.** When a master dies or can work no more the shop goes to a child who has learnt it, or to a journeyman, if either would live better by
//!   it than now; and if nobody would, the shutters stay closed ([`crate::People::hands_on`]).
//!
//! A bench at home and a shop are the same work under one rule. What a shop has beside it: rooms and an outfit that were paid for, with which an hour
//! does more and which are of use for nothing else; hands who are hired; a name, so that he has hides on trust; and a door, behind which something lies
//! on every market day. What a bench has beside a shop: it can be another one next month.

use crate::given::*;
use crate::group::{Group, whole};
use crate::hours::grade;
use crate::making::{evenings, whose};
use crate::town::{Ctx, Out, Town};
use crate::working::rest;
use base::*;
use board::{Block, Call, Fact, LivesOn, OwnShop, Tray, Value, WorksLine};
use books::{BookAct, Terms, Why};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Working days in a week, and weeks in a year.
const DAYS: f64 = books::WORKING_DAYS as f64;

/// Shops of one kind that belong to families of one group.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Shop {
    pub works: WorksId,
    /// Their share in the firm, and which part of all shares it is.
    pub deal: DealId,
    pub part: f32,
    pub trade: Option<TradeId>,
    /// So many families of this group have one.
    pub masters: f32,
    /// How well they know the trade, if it is not that of the whole group.
    pub knows: f32,
    /// Hours of a working day that they give: those of the trade of the group, any others, and those between children and meals; and what all of these
    /// come to in hours of somebody who knows the trade.
    pub own: f32,
    pub other: f32,
    pub kitchen: f32,
    pub hours: f32,
    /// Pounds that came home and that went there since the last week was added up.
    pub came: Coin,
    pub put: Coin,
    /// Pounds a week, over a year: what it has brought, and what its hours would have brought elsewhere, with what the outfit would earn if it were sold.
    pub brings: f32,
    pub instead: f32,
    pub since: Day,
}

impl Group {
    /// Hours of a working day that go into shops of its own: of its trade, of any other kind, and between children and meals.
    pub fn in_shops(&self) -> [f32; 3] { self.holds.shops.iter().fold([0.0; 3], |s, x| [s[0] + x.own, s[1] + x.other, s[2] + x.kitchen]) }
    /// Hours between children and meals that are left for the garden and the wheel.
    pub fn between_meals(&self) -> f32 { (self.sums.able.kitchen - self.in_shops()[2]).max(0.0) }
    /// Of its homes, those that live by a shop of their own.
    pub fn masters(&self) -> f64 { self.holds.shops.iter().map(|s| s.masters as f64).sum() }
    /// Pounds a year that these have brought home of late.
    pub fn from_shops(&self) -> f64 { self.holds.shops.iter().map(|s| s.brings as f64).sum::<f64>().max(0.0) * rate::WEEKS_IN_YEAR }
}

impl Shop {
    /// Hours of a working day that so many families have for it, of each kind as in [`Group::in_shops`], and what an hour of each does beside one of
    /// somebody who knows the trade.
    fn could(&self, ctx: &Ctx, g: &Group) -> [(f64, f64); 3] {
        let part = (self.masters as f64 / g.homes().max(1e-9)).min(1.0);
        let raw = grade(ctx, 0.0);
        let knows = grade(ctx, self.knows as f64);
        let theirs = self.trade.is_some() && self.trade == g.kind.trade;
        // What the hours of a trade do is counted in them already.
        [(g.sums.able.own as f64 * part, if theirs { 1.0 } else { knows }), (g.sums.able.other as f64 * part, if theirs || self.trade.is_none() { raw } else { knows }), (g.sums.able.kitchen as f64 * part, raw)]
    }
}

fn line_of<'a>(ctx: &'a Ctx, works: WorksId) -> Option<&'a WorksLine> { ctx.look.board.works.get(works).filter(|w| w.own.shops > 0.0) }

/// Once a week, while a group reads in the books what is its own: the small shops among it.
pub(crate) fn reads(ctx: &Ctx, g: &mut Group, owned: &[(DealId, FirmId, u32)]) {
    let before = std::mem::take(&mut g.holds.shops);
    // Those who have stopped working, and those who study, sit at no bench. What is theirs others look after.
    if matches!(g.kind.lives, LivesOn::Savings | LivesOn::Study) { return; }
    for &(deal, firm, parts) in owned {
        let Some(f) = ctx.look.board.firms.get(firm) else { continue };
        let all: u32 = ctx.look.books.owners(Party::Firm(firm)).iter().map(|o| o.3).sum();
        let part = parts as f64 / all.max(1) as f64;
        for works in &f.works {
            let Some(line) = line_of(ctx, *works).filter(|l| l.town == g.kind.town) else { continue };
            let masters = (line.own.shops as f64 * part) as f32;
            let trade = line.makes.first().and_then(|m| whose(&ctx.look.facts.recipes[m.recipe]));
            g.holds.shops.push(match before.iter().find(|s| s.works == *works) {
                Some(s) => Shop { deal, part: part as f32, masters, trade, ..*s },
                // A country in which shops have always stood has masters who know what they do, and so has one that a journeyman opens. Whoever has bought
                // his way in learns it now.
                None => {
                    let old = ctx.day <= Day::FIRST || ctx.day - line.since > calendar::DAYS_IN_YEAR && line.since < Day::FIRST && ctx.day - g.days.since < 60;
                    Shop { works: *works, deal, part: part as f32, trade, masters, knows: if old || trade == g.kind.trade { 1.0 } else { 0.0 }, own: 0.0, other: 0.0, kitchen: 0.0, hours: 0.0, came: Coin::NONE, put: Coin::NONE, brings: 0.0, instead: 0.0, since: ctx.day }
                }
            });
        }
    }
}

/// Once a week, before the benches are shared out: how many hours the shops have of their masters, what goes there from the purse, and what has come of it.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    if g.holds.shops.is_empty() { return; }
    let mut shops = std::mem::take(&mut g.holds.shops);
    for s in &mut shops {
        let Some(line) = line_of(ctx, s.works).map(|l| l.own) else { continue };
        weigh(g, s, &line);
        sits(ctx, town, g, s, &line);
        // He is there only for hours that save him a wage, so none of them is worth more to him than that.
        let worth = match line.saves { saves if saves > 0.0 => (worth(ctx, town, g, s) as f32).min(saves), _ => worth(ctx, town, g, s) as f32 };
        tray.call(Call::Sits { by: g.id, works: s.works, hours: s.hours, worth });
        puts_in(ctx, g, s, &line, tray);
    }
    g.holds.shops = shops;
}

/// The small shops of an old country have had their masters for as long as anybody remembers. On the evening on which it is laid out these say so, before anybody is
/// hired. True if there were any.
pub(crate) fn as_ever(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) -> bool {
    let books = ctx.look.books;
    let owned: Vec<(DealId, FirmId, u32)> = books.is_owed(g.party()).into_iter().filter_map(|id| match books.deal(id).terms { Terms::Owned { of: Party::Firm(firm), parts } if books.deal(id).ended.is_none() => Some((id, firm, parts)), _ => None }).collect();
    reads(ctx, g, &owned);
    let mut shops = std::mem::take(&mut g.holds.shops);
    for s in &mut shops {
        let Some(line) = line_of(ctx, s.works).map(|l| l.own) else { continue };
        sits(ctx, town, g, s, &line);
        // Nobody has reckoned yet what else his hours would bring. A journeyman's wage, for one who knows the trade.
        tray.call(Call::Sits { by: g.id, works: s.works, hours: s.hours, worth: line.saves });
    }
    g.holds.shops = shops;
    !g.holds.shops.is_empty()
}

/// Children of a town who learn a trade that is not their parents', for which one is bound to a master: by trade, how many, and what each does in a day.
pub(crate) fn who_is_bound(ctx: &Ctx, town: &Town, groups: &[Group]) -> Vec<(TradeId, f32, f32)> {
    let mut all: Vec<(TradeId, f64, f64)> = Vec::new();
    for g in groups {
        for k in &g.kids {
            let Some(t) = k.trade.filter(|t| is_bound(ctx, g, *t)) else { continue };
            let kit = ctx.kit.trade(t);
            let n = (k.n[0] + k.n[1]) as f64;
            let does = ctx.ages.does(ctx.age(k.born), kit.strength) * grade(ctx, (k.learnt as f64 / kit.work.max(0.1)).clamp(0.0, 1.0)) * town.times.day_hours;
            match all.iter_mut().find(|a| a.0 == t) { Some(a) => (a.1, a.2) = (a.1 + n, a.2 + n * does), None => all.push((t, n, n * does)) }
        }
    }
    all.sort_by_key(|a| a.0);
    all.into_iter().filter(|a| a.1 > 0.0).map(|(t, n, does)| (t, n as f32, (does / n) as f32)).collect()
}

/// Pounds a year that one more at the table costs a master: bread, what goes with it, and a warm room, as those have them who live by a trade here.
pub(crate) fn keep(ctx: &Ctx, town: &Town, groups: &[Group]) -> f64 {
    let (mut coin, mut heads) = (0.0, 0.0);
    for g in groups.iter().filter(|g| g.kind.lives == LivesOn::Shopwork && g.habits.ln_worth != 0.0) {
        let bill = crate::purse::bill(ctx, town, g);
        coin += [ctx.kit.food, ctx.kit.table, ctx.kit.warmth].into_iter().flatten().map(|w| bill[w]).sum::<f64>();
        heads += crate::purse::mouths(g);
    }
    if heads > 0.0 { coin / heads } else { 0.0 }
}

/// Which part of the children who learn each trade and might be bound to a master really is, by what the shops of the town said last night.
pub(crate) fn bound(ctx: &Ctx, town: TownId) -> Vec<f32> {
    let mut all = vec![0.0f32; ctx.kit.trades.len()];
    let Some(line) = ctx.look.board.living.get(town).filter(|l| !l.bound.is_empty()) else { return all };
    for c in ctx.look.board.crafts_of(town) { all[c.trade.index()] += c.boys; }
    for (t, n, _) in &line.bound { all[t.index()] = (all[t.index()] / n.max(1e-6)).min(1.0); }
    all
}

/// Heads who eat and sleep in its shops and are none of its own, less those of its own who do so with a master of theirs.
pub(crate) fn at_table(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let day = town.times.day_hours.max(1.0);
    let hands: f64 = g.holds.jobs.iter().map(|j| j.hours as f64 * ctx.look.board.at_table(j.deal).1).sum::<f64>() / day;
    let boys: f64 = g.kids.iter().filter_map(|k| Some((k, k.trade.filter(|t| is_bound(ctx, g, *t))?))).map(|(k, t)| (k.n[0] + k.n[1]) as f64 * town.bound.get(t.index()).map_or(0.0, |b| *b as f64)).sum();
    let theirs: f64 = g.holds.shops.iter().filter_map(|s| Some((ctx.look.board.works.get(s.works)?.own.boards + ctx.look.board.works.get(s.works)?.own.boys) as f64 * s.part as f64)).sum();
    theirs - hands - boys
}

/// Does somebody of this house who learns such a trade go to a master for it? A shoemaker's son learns from his father.
pub(crate) fn is_bound(ctx: &Ctx, g: &Group, trade: TradeId) -> bool { g.kind.trade != Some(trade) && ctx.look.facts.trades[trade].asks_a_master() }

/// Two groups are one from now on, and so are those of them who have shops of a kind.
pub(crate) fn joins(mine: &mut Vec<Shop>, theirs: &[Shop]) {
    for t in theirs {
        let Some(s) = mine.iter_mut().find(|s| s.works == t.works) else { mine.push(*t); continue };
        let Shop { knows, masters, part, own, other, kitchen, hours, brings, instead, came, put, since, works: _, deal: _, trade: _ } = s;
        *knows += (t.knows - *knows) * (t.masters / (*masters + t.masters).max(1e-6));
        for (x, y) in [(masters, t.masters), (part, t.part), (own, t.own), (other, t.other), (kitchen, t.kitchen), (hours, t.hours), (brings, t.brings), (instead, t.instead)] { *x += y; }
        for (x, y) in [(came, t.came), (put, t.put)] { *x += y; }
        *since = t.since.min(*since);
    }
}

/// Pounds for which its masters would sooner do something else in an hour, reckoned as one of somebody who knows the trade.
fn worth(ctx: &Ctx, town: &Town, g: &Group, s: &Shop) -> f64 {
    let an_hour = f64::max(rest(town.times.rest, g), g.sums.own.hour as f64);
    // The hours that they give do so much, all kinds together; and where none is given yet, his own.
    let all = (s.own + s.other + s.kitchen) as f64;
    let does = if all > 1e-6 { s.hours as f64 / all } else { s.could(ctx, g).into_iter().find(|c| c.0 > 0.0).map_or(1.0, |c| c.1) };
    an_hour / does.max(1e-3)
}

/// How many hours they give: as many as there is work for, his own first. An hour of theirs saves the wage of somebody who would have to be hired, so
/// they are there for so much of the day as is worth that to them.
fn sits(ctx: &Ctx, town: &Town, g: &Group, s: &mut Shop, line: &OwnShop) {
    let mut left = line.wants as f64 * s.part as f64;
    let mut gives = [0.0f64; 3];
    s.hours = 0.0;
    for (gives, (hours, does)) in gives.iter_mut().zip(s.could(ctx, g)) {
        if left <= 0.0 || hours <= 0.0 { continue; }
        let would = hours * evenings(ctx, town, g, line.saves as f64 * does);
        *gives = would.min(left / does);
        left -= *gives * does;
        s.hours += (*gives * does) as f32;
    }
    (s.own, s.other, s.kitchen) = (gives[0] as f32, gives[1] as f32, gives[2] as f32);
    // Whoever does it every day knows it in the end.
    if s.knows < 1.0 && let Some(t) = s.trade {
        let day = s.masters as f64 * town.times.day_hours;
        s.knows += (((gives[0] + gives[1]) / day.max(1e-9)).min(1.0) * (1.0 - s.knows as f64) / (ctx.kit.trade(t).work.max(0.1) * rate::WEEKS_IN_YEAR)) as f32;
    }
}

/// What the shop lacks for its stuff and its hands, out of the purse at home. House and shop have one purse, so the family's coin is there for hides, but not all of it: it
/// eats first. Those who have a shop have as large a part of what lies in the purse of their group as they are of its homes or as the shop is of all
/// that comes in, whichever is more. What their benches have to pay for is off that already ([`crate::memory::Sums::last_coin`]).
fn puts_in(ctx: &Ctx, g: &mut Group, s: &mut Shop, line: &OwnShop, tray: &mut Tray) {
    let lacks = line.lacks as f64 * s.part as f64;
    let Some(purse) = g.purse.filter(|_| lacks > 0.0) else { return };
    let part = (s.masters as f64 / g.homes().max(1e-9)).max(s.brings as f64 * rate::WEEKS_IN_YEAR / g.yearly().max(1e-9)).min(1.0);
    let has = g.sums.last_coin.to_f64().max(0.0) * part * EATS_FIRST;
    let pays = Coin::from_f64(lacks.min(has)).min(ctx.look.books.can_pay(purse));
    let Some(to) = ctx.look.books.purses_of(Party::Works(s.works)).first().copied().filter(|_| pays.is_some()) else { return };
    tray.book(g.party(), crate::TAG_STAKE, BookAct::Pay { from: purse, to, most: pays, why: Why::Moved });
    g.sums.last_coin -= pays;
    s.put += pays;
    // It comes off what the shop brings, like the yarn at a bench.
    g.sums.week.stuff += pays;
}
/// Of the coin that lies at home, the part that a family would lay out for stuff: the same as for a bench.
pub(crate) const EATS_FIRST: f64 = 0.5;

/// What a week has brought, and what the same hours would have brought elsewhere, with what the coin would earn that its benches would fetch.
fn weigh(g: &Group, s: &mut Shop, line: &OwnShop) {
    let (came, put) = (std::mem::take(&mut s.came), std::mem::take(&mut s.put));
    let hours = (s.own + s.other + s.kitchen) as f64 * DAYS;
    let instead = hours * g.sums.own.hour as f64 + line.fetches as f64 * s.part as f64 * g.temper.patience() / rate::WEEKS_IN_YEAR;
    // Over a year, and not over some months as at a bench: flax is laid in after the harvest and pigs are killed in November, and whoever judged his shop by the
    // last quarter gave it up in the very weeks in which he had paid for his stuff. Bread for the journeyman and the boy is none for the family.
    Group::glide(&mut s.brings, came.to_f64() - put.to_f64() - line.table.to_f64().0 * s.part as f64 / rate::WEEKS_IN_YEAR, rate::WEEKS_IN_YEAR);
    Group::glide(&mut s.instead, instead, rate::WEEKS_IN_YEAR);
}

/// A few times a year, each on a day of his own, a master asks himself whether he would not live better without the shop, by what the last year has brought. Those give up first
/// for whom it was worst, and a shop that has only just been opened is given its year.
pub(crate) fn whether_to_go_on(ctx: &Ctx, g: &mut Group, out: &mut Out) {
    for n in 0..g.holds.shops.len() {
        let s = g.holds.shops[n];
        let better = s.instead as f64 * (1.0 - ctx.given(&BEARS));
        if ctx.day - s.since < calendar::DAYS_IN_YEAR || s.brings as f64 >= better { continue; }
        let luck = ctx.luck(g.key, "whether to keep the shop").nth(n as i64);
        if !luck.happens(1.0 / ctx.given(&BENCH_WEEKS)) { continue; }
        // Shops of one kind do not all go as badly: where all of them bring nothing half of them go at a time.
        let bad = ((better - s.brings as f64) / better.max(1e-9)).clamp(0.0, 1.0);
        let many = whole(s.masters as f64 * 0.5 * bad, luck.why("how many of them")).min(s.masters.ceil() as u32);
        if many > 0 { out.shops.push(Handed { from: g.id, works: s.works, deal: s.deal, shops: many, of: s.masters, heirs: false, why: Word::new("works.closed.better_elsewhere") }); }
    }
}

/// So large a part of the grown people of a group has died, or rests from now on. The shops of the masters among them are for whoever comes after.
pub(crate) fn left_behind(ctx: &Ctx, g: &Group, part: f64, why: &'static str, out: &mut Out) {
    let luck = ctx.luck(g.key, "a shop without a master").why(why);
    for (n, s) in g.holds.shops.iter().enumerate() {
        let many = whole(s.masters as f64 * part.clamp(0.0, 1.0), luck.nth(n as i64)).min(s.masters.ceil() as u32);
        if many > 0 { out.shops.push(Handed { from: g.id, works: s.works, deal: s.deal, shops: many, of: s.masters, heirs: true, why: Word::new("works.closed.no_heir") }); }
    }
}

/// What the card of a group says: how many of it are masters, of what, and whether that is worth their while.
pub(crate) fn card(ctx: &Ctx, g: &Group) -> Vec<Block> {
    let mut shops: Vec<&Shop> = g.holds.shops.iter().filter(|s| s.masters > 0.05).collect();
    if shops.is_empty() { return Vec::new(); }
    shops.sort_by(|a, b| b.masters.total_cmp(&a.masters).then(a.works.cmp(&b.works)));
    let mut out = vec![Block::Fact(Fact { term: Word::new("people.card.masters"), value: Value::Number(g.masters(), Unit::Count), parts: vec![(Word::new("people.shop.homes"), g.homes().round())], measure: None })];
    for s in shops {
        let Some(good) = ctx.look.board.works.get(s.works).and_then(|w| w.makes.first()).map(|m| ctx.look.facts.recipes[m.recipe].main()) else { continue };
        // Pounds a year for each of them.
        let each = |a_week: f32| a_week as f64 * rate::WEEKS_IN_YEAR / (s.masters as f64).max(0.1);
        out.push(Block::Fact(Fact {
            term: Word::new("people.card.shop"),
            value: Value::Said(Said::new("people.shop.of").with(Arg::Number((s.masters as f64).max(0.1), Unit::Count)).with(Arg::Good(good))),
            parts: vec![(Word::new("people.shop.brings"), each(s.brings)), (Word::new("people.shop.instead"), each(s.instead))],
            measure: None,
        }));
    }
    out
}

/// Shops that their masters leave: to whoever would have them, or to nobody.
#[derive(Clone, Debug)]
pub(crate) struct Handed {
    pub from: GroupId,
    pub works: WorksId,
    pub deal: DealId,
    pub shops: u32,
    /// Of so many that they had.
    pub of: f32,
    /// Children who have learnt the trade have it for nothing. Else whoever takes it on pays for the benches.
    pub heirs: bool,
    pub why: Word,
}

impl crate::People {
    /// When every town has had its day: shops whose masters have died, rest, or live better by something else are taken on by others or shut.
    ///
    /// First a child who has learnt the trade, for nothing. Then a journeyman, who pays what the benches are worth, as far as he has it. Neither takes it unless he
    /// would live better by it: an hour in the shop has to bring more than an hour of his brings now.
    pub(crate) fn hands_on(&mut self, look: &board::Look, handed: Vec<Handed>, tray: &mut Tray) {
        // Some masters of a group may die and others rest on one day, and the books say of their shops what they said last night: what has gone of each share this
        // morning and whether it has another owner now, and how many masters have left each row.
        let (mut gone, mut left): (BTreeMap<DealId, (u32, bool)>, BTreeMap<(DealId, WorksId), u32>) = Default::default();
        for mut h in handed {
            let Some((firm, all)) = self.group(h.from).and_then(|g| {
                let deal = look.books.deal(h.deal);
                let Terms::Owned { of: Party::Firm(firm), parts } = deal.terms else { return None };
                (deal.ended.is_none() && deal.to == g.party()).then_some((firm, parts))
            }) else { continue };
            let Some(line) = look.board.works.get(h.works).filter(|w| w.own.shops > 0.0) else { continue };
            let ((parts, taken), shops) = (gone.get(&h.deal).copied().unwrap_or_default(), left.get(&(h.deal, h.works)).copied().unwrap_or(0));
            h.shops = h.shops.min((h.of.ceil() as u32).saturating_sub(shops));
            let part = all - parts;
            if part == 0 || h.shops == 0 { continue; }
            let gives = ((all as f64 * h.shops as f64 / (h.of as f64).max(1e-9)).round() as u32).clamp(1, part);
            let trade = line.makes.first().and_then(|m| whose(&look.facts.recipes[m.recipe]));
            let own = line.own;
            // What an hour in it has left in the last year to those who work there without a wage. Not beside the hours of this week: in one without leather nobody
            // sits there, and the worst shop would look like a gold mine.
            let an_hour = if own.gave.is_some() { own.leaves.to_f64() / own.gave.to_f64() } else { 0.0 };
            let old = self.group(h.from).map_or(0, |g| g.kind.born);
            let price = own.fetches as f64 / own.shops.max(1.0) as f64 * h.shops as f64;
            let year = crate::town::year_of(look.day);
            let town = &self.towns[line.town.index()];
            // How far somebody would come forward for it: nought where he would not gain, has not learnt it, or is too old to begin.
            let comes = |g: &Group| -> f64 {
                // Where old and young of a trade have one purse a son sits in the same group as his father, and nothing has to be passed on.
                let young = if g.id == h.from { if h.heirs { g.born_from(old + 10) } else { 0.0 } } else { 1.0 };
                if g.id == h.from { return if young >= crate::passing::HAS_HEIRS { (g.homes() * young - g.masters()).max(1.0) * (1.0 + 1.0 / look.given(&FOLLOWS)) } else { 0.0 }; }
                let age = g.mean_age(year);
                if g.purse.is_none() || trade.is_none() || g.kind.trade != trade || !(18.0..look.given(&TIRES_FROM)).contains(&age) || g.kind.lives == LivesOn::Study { return 0.0; }
                // Whoever has a shop already does not need a second.
                let free = (g.homes() - g.masters()).max(0.0);
                if an_hour * (1.0 - look.given(&BEARS)) < g.sums.own.hour as f64 { return 0.0; }
                let child = h.heirs && g.kind.born - old >= 20;
                let pays = (g.sums.last_coin.to_f64() - g.sums.drawer as f64).max(0.0);
                if !child && pays < price { return 0.0; }
                free * if child { 1.0 + 1.0 / look.given(&FOLLOWS) } else { 1.0 }
            };
            let weights: Vec<f64> = town.groups.iter().map(comes).collect();
            let to = look.luck(line.key, "who takes the shop").nth(h.from.0 as i64).pick(&weights).map(|n| town.groups[n].id);
            if to == Some(h.from) { continue; }
            gone.insert(h.deal, (parts + gives, taken || to.is_some()));
            left.insert((h.deal, h.works), shops + h.shops);
            tray.call(Call::ShopsPass { from: h.from, to, works: h.works, shops: h.shops, why: h.why.clone() });
            // The old share grows less, or ends. What was paid for it goes along: it was not lost. But whoever shuts the last shop of a firm has what
            // still lies in it when it is wound up.
            let last = to.is_none() && gives >= part && !taken && look.books.owners(Party::Firm(firm)).len() == 1;
            let act = if last { continue } else if gives >= part { BookAct::End { deal: h.deal } } else { BookAct::Alter { deal: h.deal, terms: Terms::Owned { of: Party::Firm(firm), parts: part - gives }, until: None } };
            tray.book(Party::Group(h.from), crate::TAG_KIN, act);
            let child = to.and_then(|id| self.group(id)).is_some_and(|g| h.heirs && g.kind.born - old >= 20);
            let coin = self.group_mut(h.from).map_or(Coin::NONE, |g| {
                if gives >= part { g.holds.shops.retain(|s| s.deal != h.deal); } else { for s in g.holds.shops.iter_mut().filter(|s| s.deal == h.deal) { s.masters = (s.masters - h.shops as f32).max(0.0); } }
                g.recount = true;
                g.gives_share(h.deal, gives as f64 / part as f64)
            });
            let Some(to) = to else {
                if let Some(g) = self.group_mut(h.from) { g.loses(look, judging::On::Share, coin); }
                continue;
            };
            let theirs = |id: GroupId| self.group(id).and_then(|g| g.purse);
            let (Some(purse), Some(from_purse)) = (theirs(to), look.board.firms.get(firm).and_then(|_| look.books.purses_of(Party::Firm(firm)).first().copied())) else { continue };
            tray.book(
                Party::Group(to),
                crate::TAG_KIN,
                BookAct::Agree(books::Deal {
                    key: look.board.groups[to].key.and(line.key.0).and(look.day.0 as i64 as u64),
                    from: Party::Firm(firm),
                    from_purse,
                    to: Party::Group(to),
                    to_purse: purse,
                    terms: Terms::Owned { of: Party::Firm(firm), parts: gives },
                    since: look.day,
                    until: None,
                    every: 91,
                    behind: Coin::NONE,
                    missed: 0,
                    ended: None,
                }),
            );
            let pays = if child { Coin::NONE } else { Coin::from_f64(price) };
            if let Some(old) = theirs(h.from).filter(|_| pays.is_some()) {
                tray.book(Party::Group(to), crate::TAG_KIN, BookAct::Pay { from: purse, to: old, most: pays, why: Why::Moved });
            }
            if let Some(g) = self.group_mut(to) {
                g.sums.last_coin -= pays;
                g.holds.put_in.push(crate::placed::PutIn { with: Party::Firm(firm), coin: if child { coin } else { pays }, day: look.day });
                g.recount = true;
            }
        }
    }
}

