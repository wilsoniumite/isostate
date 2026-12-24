//! Things made at home, with hours that are left.
//!
//! A kitchen table is a source like any other: it stands in the town's market with what it
//! has made, and asks what the stuff and the hours in it are worth. So nothing that hands
//! can make costs more for long than making it by hand, and whoever could make it cheaper
//! in a works sees that price (design page 10).
//!
//! What cannot be bought, or costs far more than making it, is made too: a weaver whom nobody sells
//! yarn spins his own, and a street in which all sew and nobody weaves would soon wear skins. So somebody who sets out to make a knife where nobody
//! sells iron smelts the iron first. And now and then somebody tries a thing that nobody
//! here sells at all. That is how a new good gets its first price. Whoever has learnt a trade
//! and finds no place in it tries first what that trade makes: weavers weave.
//!
//! What lies in the ground is dug in the same way, where the villages of the town have their
//! pits (`board::CommonLine`). A tonne of clay costs the spade work, the cart to the market for as
//! much of it as goes there, and what whoever holds the ground asks for it. The family goes with
//! the cart, so no carrier is paid for it as well.
//!
//! Against everybody spinning at once: a group keeps to one bench, looks at what else it
//! might make a few times a year, sees how much of a good is wanted beside what is offered
//! already, starts small, and makes more only as it sells.

use crate::given::*;
use crate::group::Group;
use crate::shelf::price_of;
use crate::town::{Ctx, Town};
use crate::working::{common_hour, grade, rest};
use crate::{TAG_MAKE, TAG_SERVE};
use base::*;
use board::Tray;
use books::{BookAct, Why};
use market::{Ask, Bid};
use serde::{Deserialize, Serialize};

/// Working days in a week.
const DAYS_AT_WORK: f64 = books::WORKING_DAYS as f64;

/// What one measure of a good costs when hands make it here, from the ground up if need be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct HandWay {
    /// Pounds. Nought: cannot be made by hand here.
    pub cost: f64,
    pub recipe: Option<RecipeId>,
    /// Of that, pounds for what is bought for it, and hours of one's own, with those of everything
    /// that has to be made for it first.
    pub stuff: f64,
    pub hours: f64,
    /// Whoever needs it for his bench makes it himself: it costs him clearly less than it is sold for
    /// here, or hardly anybody who asks for it gets any.
    pub own: bool,
}

/// What a measure of some stuff takes of whoever needs it at his bench: pounds for what is bought, and
/// hours of his own.
#[derive(Clone, Copy, Debug, Default)]
struct Each { pounds: f64, hours: f64 }

/// A way of digging, and the place for it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Dig {
    pub recipe: RecipeId,
    pub bed: BedId,
    /// Which part of the bed is dug there now.
    pub class: u8,
    /// Pounds to bring one run of it to the market, for whoever has to hire a cart, and the part
    /// of what is sold that goes there.
    pub cart: f64,
    pub sent: f64,
    pub owner: Party,
}

/// Something that somebody could make at home here and sell.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Craft {
    pub recipe: RecipeId,
    /// Whose work it is.
    pub trade: Option<TradeId>,
    /// Pounds that an hour of practised hands would bring at today's prices.
    pub an_hour: f64,
    /// Hours a week of practised hands in all of it that is bought or asked for here, and in all
    /// that is offered.
    pub wanted: f64,
    pub offered: f64,
    /// Of the hours wanted, those for which nobody is found and nobody has sat down yet, where more people go
    /// without the thing than get it. Nought where most who ask for it have it.
    pub in_vain: f64,
}

impl Craft {
    /// Pounds that an hour would bring somebody who puts so many hours a week into it. A dear
    /// thing of which the town buys a handful feeds one pair of hands and not a street of them.
    pub fn brings(&self, hours: f64) -> f64 {
        self.an_hour * (self.wanted / (self.offered + hours).max(1e-9)).min(1.0)
    }
}

/// Something that hands could make here and nobody sells.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Untried {
    pub recipe: RecipeId,
    pub trade: Option<TradeId>,
    /// How readily it comes to mind, beside the others.
    pub likely: f64,
    /// Somebody here asks for it, in vain.
    pub asked: bool,
}

/// What a group makes at home.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Bench {
    /// Whose work it is.
    pub trade: Option<TradeId>,
    /// The thing itself first, then whatever has to be made for it. Empty when the group has
    /// stopped and is selling what is left.
    pub steps: Vec<Step>,
    /// Bought for each run of the first step, everything together.
    pub needs: Vec<(GoodId, f64)>,
    pub outs: Vec<Made>,
    /// Hours a week that went into it lately.
    pub hours: f64,
    /// Hours a week that a first lot would take of them now.
    lot: f64,
    /// Hours for one run of the first step, with everything that has to be made for it.
    pub run_hours: f64,
    /// Pounds a week, lately, after the stuff is paid.
    brought: f64,
    /// Pounds of stuff that went into it since the last week was added up.
    used: f64,
    pub since: Day,
    /// Nobody sold this here when it was begun.
    pub trial: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Step {
    pub recipe: RecipeId,
    /// Runs of it for one run of the first.
    pub per: f64,
    /// Hours that these hands need for a run.
    pub hours: f64,
    pub takes: Vec<(GoodId, f64)>,
    /// What wears in a run: a hundredth of a loom, the milk in which linen is bleached. It is bought and
    /// used up as far as it is to be had, and holds up nothing (treaty 39): the old one is mended once more.
    pub wears: Vec<(GoodId, f64)>,
    pub gives: Vec<(GoodId, f64)>,
    /// Tonnes of what it is there to make, in one run.
    pub tonnes: f64,
    /// Runs asked for and not yet heard of.
    pub pending: f64,
    /// Where it is dug, if it is.
    pub digs: Option<Dig>,
}

/// Something made to be sold.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Made {
    pub good: GoodId,
    pub stock: Amount,
    /// Of a service: how much was held ready on the last market day.
    pub ready: Amount,
    pub ask: Price,
    /// Pounds it cost to make one measure. By-products cost nothing.
    pub floor: f64,
    /// Measures sold a week, lately, and since the last week was added up.
    pub pace: f64,
    pub sold: Amount,
}

impl Bench {
    /// So large a part of the hands sits at it from now on. Answers to what was begun go to those who
    /// began it.
    pub fn goes_by(&mut self, share: f64) {
        for x in [&mut self.hours, &mut self.lot, &mut self.brought, &mut self.used] { *x *= share; }
        for s in &mut self.steps { s.pending = 0.0; }
    }
    /// More hands that do the same.
    pub fn adds(&mut self, others: &Bench) {
        for (x, y) in [(&mut self.hours, others.hours), (&mut self.lot, others.lot), (&mut self.brought, others.brought), (&mut self.used, others.used)] { *x += y; }
    }

    /// How much of a good in the store belongs to the bench and not to the kitchen.
    pub fn holds(&self, good: GoodId, there: f64) -> f64 {
        let out = self.outs.iter().find(|o| o.good == good).map_or(0.0, |o| o.stock.to_f64());
        let runs = if self.run_hours > 0.0 { self.hours.max(self.lot) / self.run_hours } else { 0.0 };
        let stuff = self.needs.iter().find(|n| n.0 == good).map_or(0.0, |n| n.1 * runs * LAY_IN);
        // Something made here and used here again, such as yarn, belongs to the bench whole.
        let between = if self.steps.iter().skip(1).any(|s| s.gives.iter().any(|g| g.0 == good)) { there } else { 0.0 };
        (out + stuff + between).min(there)
    }
    /// Of so much that was bought today of something that spoils within days, the part that is stuff for
    /// the bench until the next market: the cook's meat, and not her family's dinner. `before` lay
    /// there already.
    pub fn keeps_fresh(&self, good: GoodId, before: f64, bought: f64) -> f64 {
        let runs = if self.run_hours > 0.0 { self.hours.max(self.lot) / self.run_hours } else { 0.0 };
        let week = self.needs.iter().find(|n| n.0 == good).map_or(0.0, |n| n.1 * runs * LAY_IN_FRESH);
        (week - before).clamp(0.0, bought)
    }
    /// Adds up a week: what was sold, less the stuff that was worked up.
    pub fn weigh(&mut self, sold: Coin) {
        let used = std::mem::take(&mut self.used);
        self.brought += (sold.to_f64() - used - self.brought) / 8.0;
    }
    /// Pounds that the stuff for one run of the first step costs in the town now.
    fn stuff(&self, ctx: &Ctx, town: &Town) -> f64 {
        self.needs.iter().map(|&(good, much)| much * price_of(ctx, town.id, good).unwrap_or(0.0)).sum()
    }
    /// Measures of each stuff that it takes in a month at its pace.
    pub fn uses_a_month(&self) -> impl Iterator<Item = (GoodId, f64)> + '_ {
        let runs = if self.run_hours > 0.0 { self.hours.max(self.lot) / self.run_hours } else { 0.0 };
        self.needs.iter().map(move |n| (n.0, n.1 * runs * 365.0 / 7.0 / 12.0))
    }
    /// Pounds of stuff that it takes in a month at its pace, and what stuff and finished things lie there now.
    pub fn in_trade(&self, ctx: &Ctx, town: TownId, store: StoreId) -> (f64, f64) {
        let runs = if self.run_hours > 0.0 { self.hours.max(self.lot) / self.run_hours } else { 0.0 };
        let has = |good: GoodId| ctx.look.books.has(store, good).to_f64();
        let price = |good: GoodId| price_of(ctx, town, good).unwrap_or(0.0);
        let a_week: f64 = self.needs.iter().map(|n| n.1 * runs * price(n.0)).sum();
        let stuff: f64 = self.needs.iter().map(|n| has(n.0) * price(n.0)).sum();
        let made: f64 = self.outs.iter().map(|o| o.stock.to_f64().min(has(o.good)) * o.ask.to_f64()).sum();
        (a_week * 365.0 / 7.0 / 12.0, stuff + made)
    }
    /// Is this what they dig for sale?
    pub fn digs(&self, good: GoodId) -> bool { self.steps.first().is_some_and(|s| s.digs.is_some() && s.gives.iter().any(|g| g.0 == good)) }
    /// Pounds that an hour of it has brought.
    pub fn an_hour(&self) -> f64 {
        if self.hours > 0.5 { (self.brought / self.hours).max(0.0) } else { 0.0 }
    }
}

/// Weeks of stuff kept beside the bench: until the next market day and a little over.
const LAY_IN: f64 = 2.5;
/// The same of what spoils within days: a week of it and what goes bad meanwhile.
const LAY_IN_FRESH: f64 = 1.5;
/// Days in which a new bench cannot be judged yet: four months, as many market days as it
/// takes to be known.
const NEW_BENCH: i32 = 120;

/// What those would give who go without something here: pounds for a measure, and the part of them that would
/// take it at that.
///
/// Their offers run from what a tenth of them would give (`WareLine::turned_away`) down to what it costs here,
/// or has cost, at which all of them would buy. Whoever thinks of making it reckons with the middle of that.
/// Where it has never been sold only the first of the two is known, and only a tenth is sure to buy.
fn would_pay(line: &board::WareLine) -> Option<(f64, f64)> {
    const SURE: f64 = market::IN_EARNEST;
    let pounds = |p: Option<Price>| p.map(Price::to_f64).filter(|p| *p > 0.0);
    let was = pounds(line.price.or(line.next)).or(pounds(line.slow));
    match (pounds(line.turned_away), was) {
        (Some(most), Some(was)) if was < most => Some((maths::sqrt(was * most), (SURE + 1.0) / 2.0)),
        (most, was) => most.or(was).map(|p| (p, SURE)),
    }
}

/// The same, where more people go without the thing than get it. None where most who ask for it have it.
fn asked_in_vain(line: &board::WareLine) -> Option<(f64, f64)> { if line.lacking() > line.sold { would_pay(line) } else { None } }

/// What the hands of this town could make, once a week.
pub(crate) fn reckon(ctx: &Ctx, town: &mut Town, groups: &[Group]) {
    let all = ctx.look.facts;
    let board = ctx.look.board;
    let prices: Vec<Option<f64>> = all.goods.ids().map(|g| price_of(ctx, town.id, g)).collect();
    let an_hour = common_hour(ctx, town) * ctx.given(&HOME_HOUR);
    let row = town.id.index() < board.known.rows();
    let can = |r: &RecipeId| {
        let r = &all.recipes[*r];
        !r.forbidden && r.knows.iter().all(|i| row && board.knows(town.id, *i))
    };
    let mut known: Vec<RecipeId> = ctx.kit.crafts.iter().copied().filter(can).collect();
    town.digs = places(ctx, town.id).filter(|d| can(&d.recipe)).collect();
    known.extend(town.digs.iter().map(|d| d.recipe));
    let digs = std::mem::take(&mut town.digs);

    // By hand, from what is for sale or from what hands can make in turn. A few rounds
    // carry it from the ore to the knife.
    let mut hand = vec![HandWay::default(); all.goods.len()];
    // Of those who ask for a thing here, the part that gets it.
    let sure: Vec<f64> = all.goods.ids().map(|g| {
        let line = &board.wares[(town.id, all.ware(facts::Ware::Good(g)))];
        let (sold, short) = (line.sold.to_f64(), line.lacking().to_f64());
        if short > 0.0 { sold / (sold + short) } else { 1.0 }
    }).collect();
    let dearer = 1.0 + ctx.given(&BEARS);
    let own = |hand: &HandWay, good: GoodId| hand.recipe.is_some() && prices[good.index()].is_none_or(|p| p / sure[good.index()].max(0.05) > hand.cost * dearer);
    let cheapest = |hand: &[HandWay], good: GoodId| {
        let h = &hand[good.index()];
        if own(h, good) { Some(Each { pounds: h.stuff, hours: h.hours }) } else { prices[good.index()].map(|p| Each { pounds: p, hours: 0.0 }) }
    };
    for _ in 0..5 {
        for &id in &known {
            let r = &all.recipes[id];
            let Some((stuff, hours)) = one_run(ctx, id, &digs, an_hour, &|g| cheapest(&hand, g)) else { continue };
            let beside: f64 = r.makes[1..].iter().map(|&(g, n)| n * prices[g.index()].unwrap_or(0.0)).sum();
            let cost = ((stuff + hours * an_hour - beside) / r.makes[0].1).max(0.0);
            let each = r.makes[0].1;
            let h = &mut hand[r.main().index()];
            // A thing is not made of itself: its own way only ever gets cheaper.
            if h.recipe.is_none() || cost < h.cost {
                *h = HandWay { cost, recipe: Some(id), stuff: ((stuff - beside) / each).max(0.0), hours: hours / each, own: false };
            }
        }
    }
    for good in all.goods.ids() { hand[good.index()].own = own(&hand[good.index()], good); }

    // Hours a week of those who sit at a bench for something already. The board tells of a month of markets,
    // and whoever has begun since is not in it: ten who hear of one want would all sit down to it.
    let mut sits = vec![0.0f64; all.goods.len()];
    for b in groups.iter().filter_map(|g| g.bench.as_ref()) {
        if let Some(first) = b.steps.first() { sits[first.gives[0].0.index()] += b.hours.max(b.lot); }
    }

    town.crafts.clear();
    town.untried.clear();
    for &id in &known {
        let r = &all.recipes[id];
        let good = r.main();
        let trade = whose(r);
        let Some((stuff, hours)) = one_run(ctx, id, &digs, an_hour, &|g| cheapest(&hand, g)) else { continue };
        let line = &board.wares[(town.id, all.ware(facts::Ware::Good(good)))];
        // The board counts by the month.
        let a_week = |much: Amount| much.to_f64() * 7.0 / 30.0 * hours / r.makes[0].1;
        // Whoever cannot get the stuff sits idle beside the best paid bench.
        let had = r.takes.iter().filter(|t| !hand[t.0.index()].own).map(|t| sure[t.0.index()]).fold(1.0, f64::min);
        let beside: f64 = r.makes[1..].iter().map(|&(g, n)| n * prices[g.index()].unwrap_or(0.0)).sum();
        let vain = asked_in_vain(line);
        if prices[good.index()].is_none() {
            // What people would pay who go without is as good as a price. A bench that is asked for in vain
            // stands in the line of all others, by what it would bring.
            if let Some((pays, part)) = vain {
                let an_hour = (r.makes[0].1 * pays + beside - stuff) / hours * had;
                let (wanted, offered) = (a_week(line.lacking()) * part, sits[good.index()]);
                if an_hour > 0.0 { town.crafts.push(Craft { recipe: id, trade, an_hour, wanted, offered, in_vain: (wanted - offered).max(0.0) }); }
            }
            // Nobody sells it. Is there anybody who could want it? What is asked for in vain
            // comes to mind first, and then what a home cannot do without.
            let asked = line.lacking().is_some();
            let serves = &all.goods[good].serves;
            if asked || !serves.is_empty() || all.find.used_by.get(good).is_some_and(|u| !u.is_empty()) {
                let needed = serves.iter().any(|(w, _)| all.wants[*w].least > 0.0);
                let likely = if asked { 10.0 } else if needed { 4.0 } else if !serves.is_empty() { 2.0 } else { 1.0 };
                town.untried.push(Untried { recipe: id, trade, likely, asked });
            }
            continue;
        }
        let (pays, part) = vain.unwrap_or((prices[good.index()].unwrap_or(0.0), 1.0));
        let value = r.makes[0].1 * pays + beside;
        let an_hour = (value - stuff) / hours * had;
        if an_hour <= 0.0 {
            continue;
        }
        let (wanted, offered) = (a_week(line.sold) + a_week(line.lacking()) * part, a_week(line.offered).max(sits[good.index()]));
        let in_vain = if vain.is_some() { (wanted - offered).max(0.0) } else { 0.0 };
        town.crafts.push(Craft { recipe: id, trade, an_hour, wanted, offered, in_vain });
    }
    town.hand = hand;
    town.digs = digs;
}

/// Where the people of a town dig, with the way that suits what lies there.
fn places<'a>(ctx: &'a Ctx, town: TownId) -> impl Iterator<Item = Dig> + 'a {
    let all = ctx.look.facts;
    let commons = &ctx.look.board.commons;
    let from = commons.partition_point(|c| c.town < town);
    commons[from..].iter().take_while(move |c| c.town == town).filter_map(move |c| {
        let ore = ctx.look.land.beds.get(c.bed)?.bed.ore;
        let recipe = ctx.kit.digs.iter().copied().find(|r| all.recipes[*r].digs == Some(ore) && facts::load::suits(&all.recipes[*r], c.depth_m as f64, c.grade as f64))?;
        let r = &all.recipes[recipe];
        let sent = ctx.look.board.towns.get(town).filter(|t| t.is_out(c.at)).map_or(1.0, |t| t.sent_in(&all.goods[r.main()]));
        Some(Dig { recipe, bed: c.bed, class: c.class, cart: c.cart as f64 * r.makes[0].1 * all.goods[r.main()].weight_t, sent, owner: c.owner })
    })
}

/// Hours for bringing so large a part of what is dug to the town: the family goes with it.
fn carting(dig: &Dig, part: f64, an_hour: f64) -> f64 { dig.cart * part / an_hour.max(1e-9) }

/// The trade that has most of the hours in it.
pub(crate) fn whose(r: &facts::Recipe) -> Option<TradeId> {
    r.hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours).then(b.trade.cmp(&a.trade))).map(|h| h.trade)
}

/// Pounds of stuff and hours in one run, at these prices. None if something cannot be had.
fn one_run(ctx: &Ctx, recipe: RecipeId, digs: &[Dig], an_hour: f64, each: &dyn Fn(GoodId) -> Option<Each>) -> Option<(f64, f64)> {
    let r = &ctx.look.facts.recipes[recipe];
    let (mut stuff, mut before) = (0.0, 0.0);
    let cost = |good: GoodId| each(good).map(|e| e.pounds + e.hours * an_hour);
    for &(good, much) in &r.takes {
        let e = each(good)?;
        stuff += much * e.pounds;
        before += much * e.hours;
    }
    for &(good, much) in &r.wears {
        // Tools that nobody sells are eked out until somebody does.
        stuff += much * cost(good).unwrap_or(0.0);
    }
    if r.heat_mj > 0.0 {
        let ((fuel, much), _) = fuel_for(ctx, recipe, &cost)?;
        let e = each(fuel)?;
        stuff += much * e.pounds;
        before += much * e.hours;
    }
    let mut hours: f64 = before + r.hours.iter().map(|h| h.hours).sum::<f64>();
    if let Some(dig) = digs.iter().find(|d| d.recipe == recipe) {
        hours += carting(dig, dig.sent, an_hour);
        stuff += dues(ctx, dig, r.makes[0].1, cost(r.main()));
    }
    Some((stuff, hours))
}

/// Pounds that whoever holds the ground has for so much of what is dug from under it. Nothing
/// where nobody holds it, or nobody knows yet what the stuff is worth.
fn dues(ctx: &Ctx, dig: &Dig, much: f64, price: Option<f64>) -> f64 {
    let Some(bed) = ctx.look.land.beds.get(dig.bed).filter(|_| dig.owner != Party::Nobody) else { return 0.0 };
    much * price.unwrap_or(0.0) * cost::royalty(&ctx.look, bed.bed.ore)
}

/// The cheapest fuel that is hot enough, and pounds for a run. The amount follows from what
/// a measure of it burns.
fn fuel_for(ctx: &Ctx, recipe: RecipeId, cost: &dyn Fn(GoodId) -> Option<f64>) -> Option<((GoodId, f64), f64)> {
    let r = &ctx.look.facts.recipes[recipe];
    r.fuels
        .iter()
        .filter_map(|&f| {
            let burns = ctx.look.facts.goods[f].burns?;
            let much = r.heat_mj / burns.mj.max(1e-9);
            Some(((f, much), much * cost(f)?))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.0.cmp(&b.0.0)))
}

/// Hours of these hands for an hour of practised ones. None where the work asks for years
/// at school that nobody here has had.
fn slowness(ctx: &Ctx, g: &Group, trade: TradeId) -> Option<f64> {
    let t = ctx.kit.trade(trade);
    if g.kind.trade == Some(trade) {
        return Some(1.0 / grade(ctx, g.skill as f64));
    }
    if t.quick || t.at_home {
        return Some(1.0 + t.work * 0.5);
    }
    if t.school > g.school as f64 + 1.0 {
        return None;
    }
    Some(1.0 + t.work)
}

pub(crate) fn hours_of(ctx: &Ctx, g: &Group, recipe: RecipeId) -> Option<f64> {
    ctx.look.facts.recipes[recipe].hours.iter().map(|h| slowness(ctx, g, h.trade).map(|s| s * h.hours)).sum()
}

/// Once a week: clear the bench, look for something better now and then, and work.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let Some(store) = g.store else { return };
    let books = ctx.look.books;
    let rest_hour = f64::max(rest(town.times.rest, g), 1e-9);
    if let Some(b) = &mut g.bench {
        // The village may have begun a new pit since last week, or have none any more.
        for s in b.steps.iter_mut().filter(|s| s.digs.is_some()) { s.digs = town.digs.iter().find(|d| d.recipe == s.recipe).copied(); }
        if b.steps.iter().any(|s| s.digs.is_none() && ctx.look.facts.recipes[s.recipe].digs.is_some()) { b.steps.clear(); }
        // What the stuff for one run costs this week.
        let stuff = b.stuff(ctx, town);
        if let Some(first) = b.steps.first() {
            let floor = (stuff + b.run_hours * rest_hour) / first.gives[0].1;
            let main = first.gives[0].0;
            if let Some(o) = b.outs.iter_mut().find(|o| o.good == main) {
                o.floor = floor;
            }
        }
        for o in &mut b.outs {
            // Of a service nothing is ever left the next day. How full the day was says what a
            // full shelf says of other things.
            let full = o.ready.is_some().then(|| 2.0 * WEEKS_WANTED * o.stock.to_f64() / o.ready.to_f64());
            o.ready = Amount::NONE;
            o.stock = o.stock.min(books.has(store, o.good));
            let sold = o.sold.to_f64();
            o.sold = Amount::NONE;
            o.pace += (sold - o.pace) / 4.0;
            let weeks = if let Some(full) = full {
                full
            } else if served(ctx, o.good) {
                WEEKS_WANTED
            } else if o.pace > 0.0 { o.stock.to_f64() / o.pace } else if o.stock.is_some() { WEEKS_WANTED * 3.0 } else { WEEKS_WANTED };
            // Every week it begins again from what the thing is worth here, and the shelf only
            // shades that. An ask that remembered itself would drift away from its cost.
            let seen = ctx.look.board.seen(town.id, ctx.look.facts.ware(facts::Ware::Good(o.good)));
            let floor = Price::from_f64(o.floor);
            let usual = if seen.last.is_none() && seen.slow.is_none() { o.ask } else { g.habit.expects(&seen, Some(floor)).unwrap_or(o.ask) };
            // The more of those who come for it go home without, the less it matters what it costs her to make: she
            // begins from what she asked last, and goes up from there like any maker whose shelf is empty. A widow
            // who teaches for next to nothing, and sends nine of ten away, leaves everybody else
            // thinking that there is nothing to be had by it.
            let line = &ctx.look.board.wares[(town.id, ctx.look.facts.ware(facts::Ware::Good(o.good)))];
            let (sold, vain) = (line.sold.to_f64(), line.lacking().to_f64());
            let worth = if vain > 0.0 && o.ask > usual { usual.times(maths::exp(maths::ln(o.ask.to_f64() / usual.to_f64().max(1e-9)) * vain / (vain + sold))) } else { usual };
            o.ask = if seen.raw { g.habit.of_the_day(worth, floor, weeks, WEEKS_WANTED) } else { g.habit.next_ask(worth, floor, weeks, WEEKS_WANTED) };
        }
        if b.steps.is_empty() {
            b.outs.retain(|o| o.stock.is_some());
            b.hours *= 0.5;
        }
    }

    // Looking round for other work at home: a few times a year, sooner for idle hands.
    let every = if g.bench.as_ref().is_none_or(|b| b.steps.is_empty()) { 4.0 } else { ctx.given(&BENCH_WEEKS) };
    if ctx.luck(g.key, "other bench").happens(1.0 / every) {
        choose(ctx, town, g);
    }

    let spare = spare_hours(g);
    let Some(b) = &mut g.bench else { return };
    b.lot = spare * ctx.given(&FIRST_LOT);
    if b.steps.is_empty() || served(ctx, b.steps[0].gives[0].0) {
        return;
    }
    // Enough to fill what a month of buyers take, and at first no more than a small lot.
    let stuff = b.stuff(ctx, town);
    let main = b.steps[0].gives[0];
    let lot = b.lot / b.run_hours * main.1;
    let out = b.outs.iter().find(|o| o.good == main.0).copied();
    let (pace, stock) = out.map_or((0.0, 0.0), |o| (o.pace, o.stock.to_f64()));
    let mut runs = ((pace * (WEEKS_WANTED + 1.0)).max(lot) - stock).max(0.0) / main.1;
    let mut left = spare;
    let mut used = 0.0;
    for n in 0..b.steps.len() {
        if left <= 0.0 {
            break;
        }
        if n > 0 {
            // What the bench lacks of this for the runs that are planned.
            let (good, gives) = b.steps[n].gives[0];
            let wanted = b.steps[n].per * gives * runs * LAY_IN;
            runs = (wanted - books.has(store, good).to_f64()).max(0.0) / gives;
        }
        let s = &mut b.steps[n];
        let there = s.takes.iter().map(|&(good, much)| if much > 0.0 { books.has(store, good).to_f64() * 0.98 / much } else { f64::MAX }).fold(f64::MAX, f64::min);
        let can = runs.min(left / s.hours).min(there);
        if can > 0.0 && can.is_finite() {
            left -= can * s.hours;
            used += can * s.hours;
            let price = price_of(ctx, town.id, s.gives[0].0);
            run(books, g.id, store, s, can, TAG_MAKE + n as u32, tray);
            if let (Some(dig), Some(purse)) = (&s.digs, g.purse) {
                let due = Coin::from_f64(dues(ctx, dig, s.gives[0].1 * can, price));
                if due.is_some() && dig.owner != Party::Group(g.id)
                    && let Some(to) = books.purse_at(dig.owner, town.id).or_else(|| books.purses_of(dig.owner).first().copied())
                {
                    tray.book(Party::Group(g.id), 0, BookAct::Pay { from: purse, to, most: due, why: Why::Rent });
                }
            }
            if n == 0 {
                b.used += can * stuff;
            }
        }
        // The steps before it work towards the same number of finished things.
        runs = if n == 0 { runs.max(lot / main.1) } else { (lot.max(pace * WEEKS_WANTED)) / main.1 };
    }
    b.hours += (used - b.hours) / 4.0;
}

const WEEKS_WANTED: f64 = 3.0;

fn run(books: &books::Books, who: GroupId, store: StoreId, s: &mut Step, runs: f64, tag: u32, tray: &mut Tray) {
    let times = |list: &[(GoodId, f64)]| list.iter().map(|&(g, n)| (g, Amount::from_f64(n * runs))).filter(|x| x.1.is_some()).collect::<Vec<_>>();
    s.pending = runs;
    if let Some(dig) = &s.digs {
        // First the ground has to give it. What is found is brought home tomorrow.
        let mut tonnes = [Amount::NONE; 3];
        tonnes[dig.class.min(2) as usize] = Amount::from_f64(s.tonnes * runs);
        tray.ground(Party::Group(who), tag, land::GroundAct::Dig { bed: dig.bed, tonnes });
        return;
    }
    let mut takes = times(&s.takes);
    for (good, much) in times(&s.wears) {
        // What the same thing is taken for besides comes first.
        let there = books.has(store, good) - takes.iter().filter(|t| t.0 == good).map(|t| t.1).sum::<Amount>();
        let much = much.min(there.at_least_none());
        if much.is_none() { continue; }
        match takes.iter_mut().find(|t| t.0 == good) { Some(t) => t.1 += much, None => takes.push((good, much)) }
    }
    takes.sort_by_key(|t| t.0);
    tray.book(Party::Group(who), tag, BookAct::Run { store, takes, gives: times(&s.gives), why: Why::Made });
}

/// Hours a week that nobody pays for and the house does not take.
fn spare_hours(g: &Group) -> f64 {
    let free = g.free();
    ((g.able.kitchen + free[0] + free[1]) as f64 - g.on_ground().iter().sum::<f64>()).max(0.0) * DAYS_AT_WORK
}

/// A service is made while the buyer waits, so it is made on its market day.
fn served(ctx: &Ctx, good: GoodId) -> bool {
    // Gone by the next morning.
    ctx.look.facts.goods[good].spoils_a_day > 0.5
}

/// What this group would do best with its hours, among what somebody here sells already; or,
/// rarely, something nobody here has made yet.
fn choose(ctx: &Ctx, town: &Town, g: &mut Group) {
    let spare = spare_hours(g);
    let floor = f64::max(rest(town.times.rest, g), 0.0);
    let luck = ctx.luck(g.key, "what to make");
    let mut trial = false;
    let mut found: Option<RecipeId> = None;
    if spare >= 1.0 {
        let ours = |trade: Option<TradeId>| g.kind.trade.is_some() && trade == g.kind.trade;
        let try_one = |only_ours: bool, luck: Chance| {
            let comes = |u: &Untried| if (!only_ours || ours(u.trade)) && hours_of(ctx, g, u.recipe).is_some() { u.likely } else { 0.0 };
            let likely: Vec<f64> = town.untried.iter().map(comes).collect();
            luck.pick(&likely).map(|n| town.untried[n].recipe)
        };
        // Whoever has learnt a trade, finds no place in it and could not live by anything it
        // makes that is sold here, makes something of that trade that nobody sells yet. What
        // was begun lately is given its time first.
        let begun = g.bench.as_ref().is_some_and(|b| !b.steps.is_empty() && ctx.day - b.since < NEW_BENCH);
        let no_place = g.free()[0] > 0.5 * g.able.own && !town.crafts.iter().any(|c| ours(c.trade) && c.brings(spare) > floor);
        if no_place && !begun {
            found = try_one(true, luck.nth(2));
        }
        // Others now and then for the sake of it; and always where nothing is made for sale yet.
        if found.is_none() && (town.crafts.is_empty() || luck.nth(1).happens(ctx.given(&TRIES))) {
            found = try_one(false, luck.nth(4));
        }
        trial = found.is_some();
        // What most people ask for in vain is heard of by whoever has hours that bring him less: the neighbours
        // come and ask whether she would teach their children. So he holds it against what his bench has
        // really brought him, and not against the best that he might hope for beside others who make the
        // same, and takes the first that pays him better. By what pays best alone everybody in a country without
        // coats would sew, and nobody teach, or dip candles: a whole group sits at one bench, and what is
        // wanted of those would keep a few of them.
        if found.is_none() && !begun {
            let now = g.bench.as_ref().filter(|b| !b.steps.is_empty()).map_or(0.0, |b| b.brought / spare) * (1.0 + ctx.given(&BEARS));
            let loud = |c: &Craft| -> f64 {
                let r = &ctx.look.facts.recipes[c.recipe];
                if c.in_vain <= 0.0 || r.knows.iter().any(|i| !cost::has_thought_of(&ctx.look, town.id, *i, ctx.look.chance.who(g.key))) { return 0.0; }
                let Some(hours) = hours_of(ctx, g, c.recipe) else { return 0.0 };
                let slow = hours / r.hours.iter().map(|h| h.hours).sum::<f64>();
                let an_hour = c.an_hour / slow;
                if an_hour > floor && an_hour * (c.in_vain * slow / spare).min(1.0) > now { 1.0 } else { 0.0 }
            };
            let mut asked: Vec<f64> = town.crafts.iter().map(loud).collect();
            // Whoever has learnt a trade hears first what is asked for of that trade: the midwife is sent for and
            // the clerk is brought letters, whatever else would pay.
            if town.crafts.iter().zip(&asked).any(|(c, a)| *a > 0.0 && ours(c.trade)) {
                for (a, c) in asked.iter_mut().zip(&town.crafts) { if !ours(c.trade) { *a = 0.0; } }
            }
            found = luck.nth(6).pick(&asked).map(|n| town.crafts[n].recipe);
        }
        if found.is_none() {
            // Better paid work is likelier to be taken up, and nobody is sure to find the best.
            let mut good: Vec<(RecipeId, f64, f64)> = Vec::new();
            for c in &town.crafts {
                let r = &ctx.look.facts.recipes[c.recipe];
                // What is new comes to those at home one after another, as to everybody.
                if r.knows.iter().any(|i| !cost::has_thought_of(&ctx.look, town.id, *i, ctx.look.chance.who(g.key))) { continue; }
                let Some(hours) = hours_of(ctx, g, c.recipe) else { continue };
                let an_hour = c.an_hour * r.hours.iter().map(|h| h.hours).sum::<f64>() / hours;
                if an_hour > floor {
                    // What it takes away from others who offer the same is no gain to be had for
                    // long, so everybody reckons with their own hours beside those.
                    good.push((c.recipe, an_hour, c.brings(spare) / c.an_hour));
                }
            }
            let best = good.iter().map(|x| x.1 * x.2).fold(0.0, f64::max);
            // Whoever sits idle, and could not live by anything that is made here already, hears what
            // people ask for in vain and makes that. So a chain begins at its far end, with somebody who
            // wants a spade, and is followed back to the iron and the ore.
            let feeds = g.bench.as_ref().is_some_and(|b| !b.steps.is_empty() && b.brought / spare > floor);
            if best <= floor && !begun && !feeds {
                let in_vain: Vec<f64> = town.untried.iter().map(|u| if u.asked && hours_of(ctx, g, u.recipe).is_some() { 1.0 } else { 0.0 }).collect();
                found = luck.nth(5).pick(&in_vain).map(|n| town.untried[n].recipe);
                trial = found.is_some();
            }
            // Staying at what one does is worth something: the wheel stands there already.
            // It is weighed by all the hours there are to spare, like the others: a bench that
            // sells a little very dearly leaves most hands idle.
            let now = g.bench.as_ref().filter(|b| found.is_none() && !b.steps.is_empty()).map(|b| (b.brought / spare, b.an_hour()));
            let bears = 1.0 + ctx.given(&BEARS);
            if best > floor && now.is_none_or(|(brings, _)| best > brings * bears) {
                let weights: Vec<f64> = good.iter().map(|x| crate::shelf::cube(x.1 * x.2 / best)).collect();
                found = luck.nth(3).pick(&weights).map(|n| good[n].0);
            } else if now.is_some_and(|(_, brings)| brings > floor) || g.bench.as_ref().is_some_and(|b| ctx.day - b.since < NEW_BENCH) {
                return;
            }
        }
    }
    let old = g.bench.take();
    let mut new = found.and_then(|r| set_up(ctx, town, g, r)).unwrap_or(Bench { since: ctx.day, ..Bench::default() });
    new.trial = trial;
    // Whatever is left from before is still to be sold.
    if let Some(old) = old {
        for o in old.outs {
            if o.stock.is_some() && new.outs.iter().all(|n| n.good != o.good) {
                new.outs.push(o);
            } else if let Some(n) = new.outs.iter_mut().find(|n| n.good == o.good) {
                (n.stock, n.pace, n.ask) = (o.stock, o.pace, o.ask);
            }
        }
        // And stuff that was laid in for it and is of no use now, neither here nor in the house.
        if let Some(store) = g.store {
            for (good, _) in &old.needs {
                let there = ctx.look.books.has(store, *good);
                if there.is_some() && ctx.kit.place(*good).is_none() && new.needs.iter().all(|n| n.0 != *good) && new.outs.iter().all(|o| o.good != *good)
                    && let Some(price) = price_of(ctx, town.id, *good)
                {
                    new.outs.push(Made { good: *good, stock: there, ready: Amount::NONE, ask: Price::from_f64(price), floor: 0.0, pace: 0.0, sold: Amount::NONE });
                }
            }
        }
        new.hours = old.hours;
        new.brought = old.brought;
    }
    g.bench = if new.steps.is_empty() && new.outs.is_empty() { None } else { Some(new) };
}

/// A bench at which a group has sat for as long as anybody remembers, so many hours a week, and
/// what lies beside it: stuff until the next market day, and what was made and is not sold yet.
pub(crate) fn as_ever(ctx: &Ctx, town: &Town, g: &Group, recipe: RecipeId, hours: f64) -> Option<(Bench, Vec<(GoodId, Amount)>)> {
    let mut b = set_up(ctx, town, g, recipe)?;
    let runs = hours / b.run_hours.max(1e-9);
    b.hours = hours;
    b.brought = runs * (b.steps[0].gives.iter().map(|&(good, n)| n * price_of(ctx, town.id, good).unwrap_or(0.0)).sum::<f64>() - b.stuff(ctx, town)).max(0.0);
    b.since = ctx.day - 2 * NEW_BENCH;
    let mut beside: Vec<(GoodId, Amount)> = b.needs.iter().map(|&(good, n)| (good, Amount::from_f64(n * runs * LAY_IN))).filter(|x| x.1.is_some()).collect();
    for (o, (_, n)) in b.outs.iter_mut().zip(&b.steps[0].gives) {
        o.pace = n * runs;
        if served(ctx, o.good) { continue; }
        o.stock = Amount::from_f64(o.pace * WEEKS_WANTED);
        if o.stock.is_some() { beside.push((o.good, o.stock)); }
    }
    Some((b, beside))
}

/// Plans a thing from what can be bought here, and whatever has to be made for it first.
fn set_up(ctx: &Ctx, town: &Town, g: &Group, recipe: RecipeId) -> Option<Bench> {
    // From the fleece to the coat, if that pays; and if it is too much for one table, from the cloth.
    planned(ctx, town, g, recipe, true).or_else(|| planned(ctx, town, g, recipe, false))
}

fn planned(ctx: &Ctx, town: &Town, g: &Group, recipe: RecipeId, makes_own: bool) -> Option<Bench> {
    let all = ctx.look.facts;
    let price = |good: GoodId| price_of(ctx, town.id, good);
    let asked = |good: GoodId| asked_in_vain(&ctx.look.board.wares[(town.id, all.ware(facts::Ware::Good(good)))]).map(|a| a.0);
    let had = |good: GoodId| price(good).or_else(|| town.hand.get(good.index()).filter(|h| h.recipe.is_some()).map(|h| h.cost));
    let mut steps: Vec<Step> = Vec::new();
    let mut needs: Vec<(GoodId, f64)> = Vec::new();
    // To be planned: a recipe, and runs of it for one run of the first.
    let mut open: Vec<(RecipeId, f64)> = vec![(recipe, 1.0)];
    let mut stuff = 0.0;
    while let Some((id, per)) = open.pop() {
        // A chain longer than this is a trade for several works and not for one table.
        if steps.len() >= 6 {
            return None;
        }
        if let Some(s) = steps.iter_mut().find(|s| s.recipe == id) {
            s.per += per;
            continue;
        }
        let r = &all.recipes[id];
        let mut takes: Vec<(GoodId, f64)> = r.takes.clone();
        let wears: Vec<(GoodId, f64)> = r.wears.iter().copied().filter(|(good, _)| price(*good).is_some()).collect();
        if r.heat_mj > 0.0 {
            takes.push(fuel_for(ctx, id, &had)?.0);
        }
        takes.sort_by_key(|t| t.0);
        takes.dedup_by(|a, b| if a.0 == b.0 { b.1 += a.1; true } else { false });
        let own = |good: GoodId| makes_own && town.hand.get(good.index()).is_some_and(|h| h.own);
        for (n, &(good, much)) in takes.iter().chain(&wears).enumerate() {
            if let Some(p) = price(good).filter(|_| n >= takes.len() || !own(good)) {
                stuff += p * much * per;
                match needs.iter_mut().find(|n| n.0 == good) {
                    Some(n) => n.1 += much * per,
                    None => needs.push((good, much * per)),
                }
            } else {
                let way = town.hand.get(good.index())?.recipe?;
                open.push((way, much * per / all.recipes[way].makes[0].1));
            }
        }
        let digs = town.digs.iter().find(|d| d.recipe == id).copied();
        // Without a place for it nobody digs.
        if r.digs.is_some() && digs.is_none() { return None; }
        let an_hour = common_hour(ctx, town) * ctx.given(&HOME_HOUR);
        // What a villager digs for his own bench never leaves the village.
        let at_home = ctx.look.board.towns.get(town.id).map_or(0.0, |t| 1.0 - t.out[g.kind.lives as usize] as f64);
        let hours = hours_of(ctx, g, id)? + digs.map_or(0.0, |d| carting(&d, if id == recipe { d.sent } else { at_home }, an_hour));
        stuff += per * digs.map_or(0.0, |d| dues(ctx, &d, r.makes[0].1, price(r.main())));
        steps.push(Step { recipe: id, per, hours: hours.max(1e-9), takes, wears, gives: r.makes.clone(), tonnes: r.makes[0].1 * all.goods[r.main()].weight_t, pending: 0.0, digs });
    }
    let run_hours: f64 = steps.iter().map(|s| s.per * s.hours).sum();
    let first = &all.recipes[recipe];
    let hour = f64::max(rest(town.times.rest, g), 1e-9);
    let floor = (stuff + run_hours * hour) / first.makes[0].1;
    let outs = first
        .makes
        .iter()
        .enumerate()
        .map(|(n, &(good, _))| {
            let floor = if n == 0 { floor } else { 0.0 };
            // Whoever is first with a thing asks what the hours in it would bring elsewhere; and where people
            // have asked for it in vain, what he took it up for.
            let ask = asked(good).or(price(good)).unwrap_or(f64::max(floor, had(good).unwrap_or(0.0)));
            Made { good, stock: Amount::NONE, ready: Amount::NONE, ask: Price::from_f64(f64::max(ask, floor)), floor, pace: 0.0, sold: Amount::NONE }
        })
        .collect();
    Some(Bench { trade: whose(first), steps, needs, outs, hours: 0.0, lot: 0.0, run_hours, brought: 0.0, used: 0.0, since: ctx.day, trial: false })
}

/// On its market day, what was made is offered. Services are made there and then.
pub(crate) fn sell(ctx: &Ctx, town: &Town, groups: &mut [Group], tray: &mut Tray) {
    let all = ctx.look.facts;
    for g in groups {
        let (Some(purse), Some(store)) = (g.purse, g.store) else { continue };
        let who = g.party();
        let spare = spare_hours(g);
        let Some(b) = &mut g.bench else { continue };
        let stuff = b.stuff(ctx, town);
        for n in 0..b.outs.len() {
            let mut o = b.outs[n];
            let ware = all.ware(facts::Ware::Good(o.good));
            if !town.shelf.meets_today(ctx, ware) {
                continue;
            }
            let mut amount = o.stock;
            if n == 0 && !b.steps.is_empty() && b.steps[0].gives[0].0 == o.good && served(ctx, o.good) {
                let gives = b.steps[0].gives[0].1;
                let most = spare / b.run_hours * gives;
                // As many as came last week and a few more. Hours nobody buys are lost.
                let much = (o.pace * 1.25).max(most * ctx.given(&FIRST_LOT)).min(most);
                let s = &mut b.steps[0];
                let there = s.takes.iter().map(|&(good, m)| if m > 0.0 { ctx.look.books.has(store, good).to_f64() * 0.98 / m } else { f64::MAX }).fold(f64::MAX, f64::min);
                let runs = (much / gives).min(there);
                if runs <= 0.0 || !runs.is_finite() {
                    continue;
                }
                run(ctx.look.books, g.id, store, s, runs, TAG_SERVE, tray);
                b.used += runs * stuff;
                b.hours += (runs * b.run_hours - b.hours) / 4.0;
                amount = Amount::from_f64(runs * gives);
                (o.stock, o.ready) = (amount, amount);
                b.outs[n] = o;
            }
            if amount.is_some() && o.ask.0 > 0 {
                tray.ask(town.id, ware, Ask { who, purse, store: Some(store), amount, least: o.ask, each: None, what: None });
            }
        }
    }
}

/// Stuff for the bench: enough for some weeks, for as much as leaves something for the work.
pub(crate) fn stuff(ctx: &Ctx, town: &Town, groups: &[Group], purses: &mut [Option<f64>], tray: &mut Tray) {
    let all = ctx.look.facts;
    for (g, left) in groups.iter().zip(purses) {
        let (Some(purse), Some(store), Some(b)) = (g.purse, g.store, &g.bench) else { continue };
        if b.steps.is_empty() {
            continue;
        }
        let hours = f64::max(b.hours, b.lot);
        let runs = hours / b.run_hours;
        // What a run brings, less all the stuff in it and the hours at what they are worth for
        // rest: so much dearer than now any one thing in it may be, and no more. Without that
        // end the stuff and the thing would chase each other up without anybody gaining by it.
        let brings: f64 = b.steps[0].gives.iter().map(|&(made, much)| {
            let ask = b.outs.iter().find(|o| o.good == made).map_or(0.0, |o| o.ask.to_f64());
            much * price_of(ctx, town.id, made).unwrap_or(ask)
        }).sum();
        let over = brings - b.stuff(ctx, town) - b.run_hours * rest(town.times.rest, g);
        for &(good, per) in &b.needs {
            let ware = all.ware(facts::Ware::Good(good));
            if !town.shelf.meets_today(ctx, ware) {
                continue;
            }
            let Some(price) = price_of(ctx, town.id, good) else { continue };
            let fresh = ctx.kit.place(good).is_some_and(|h| ctx.kit.goods[h].fresh);
            let want = per * runs * if fresh { LAY_IN_FRESH } else { LAY_IN } - ctx.look.books.has(store, good).to_f64();
            if want <= 0.0 {
                continue;
            }
            let left = left.get_or_insert_with(|| ctx.look.books.coin(purse).to_f64());
            // What the bench cannot pay for today it may have on trust. Bread comes first, so its coin stays in the purse as long
            // as somebody trusts it.
            let trusted = g.trust.a_month.is_some() && g.trust.slate > 0;
            let free = (*left - g.bound as f64).max(0.0);
            // Half of what is in the purse at the most: the family eats first.
            let spend = f64::min(free * 0.5, want * price * 1.7);
            if spend <= 0.0 && !trusted {
                continue;
            }
            *left -= f64::min(spend, want * price);
            let stair = crate::kit::haggles(g.phase, good.0, ctx.day);
            let most = price + over / per.max(1e-12);
            if most <= 0.0 {
                continue;
            }
            let step = |times: f64, share: f64| (Price::from_f64((price * times * stair).min(most)), Amount::from_f64(want * share));
            let steps = [step(1.7, 0.3), step(1.4, 0.3), step(1.19, 0.4), step(0.8, 0.3)];
            tray.bid(town.id, ware, Bid { who: g.party(), purse, store: Some(store), steps, spend: Coin::from_f64(spend), days: if trusted { market::TRUST_FIRST } else { market::NO_TRUST }, pledge: None });
        }
    }
}
