//! Things made at home, with hours that are left.
//!
//! A kitchen table is a source like any other: it stands in the town's market with what it
//! has made, and asks what the stuff and the hours in it are worth. So nothing that hands
//! can make costs more for long than making it by hand, and whoever could make it cheaper
//! in a works sees that price (design page 10).
//!
//! What cannot be bought, or costs far more than making it, is made too, and what an hour is worth in that is what it would bring at the bench itself
//! ([`RUNGS`]): a weaver whom nobody sells
//! yarn spins his own, and a street in which all sew and nobody weaves would soon go in rags. So somebody who sets out to make a knife where nobody
//! sells iron smelts the iron first. And now and then somebody tries a thing that nobody
//! here sells at all. That is how a new good gets its first price. Whoever has learnt a trade
//! and finds no place in it tries first what that trade makes: weavers weave.
//!
//! What lies in the ground is dug in the same way, where the villages of the town have their
//! pits (`board::CommonLine`). A tonne of clay costs the spade work, the cart to the market for as
//! much of it as goes there, and what whoever holds the ground asks for it. The family goes with
//! the cart, so no carrier is paid for it as well.
//!
//! Against everybody spinning at once: whoever sits at a bench looks at what else he
//! might make a few times a year, sees how much of a good is wanted beside what is offered
//! already, starts small, and makes more only as it sells; but where people stand before the door
//! he need not try out first whether it will.
//!
//! A group is some hundreds of people, and they sit at several benches ([`Bench::seats`]). Whoever finds
//! something better takes some of them along, and the others go on as before. If all of them had one bench
//! together, a town would have nobody left who mends shoes on the day on which a group of spinners and
//! cobblers took to weaving.
//!
//! Work at home comes and goes: the yarn is late, or nobody came for the cloth. The hours of such a week are lent to whatever else they
//! have to do ([`shares_out`]), and the loom stays where it stands. A seat at which next to nothing was done for months is given up, and
//! one that is always short of hands gets hands of its own ([`Bench::weigh`]).

use crate::given::*;
use crate::group::{Group, Worked};
use crate::kit::Kit;
use crate::lying::Lying;
use crate::shelf::{costs_here, price_of, price_on, would_cost};
use crate::town::{Ctx, Town};
use crate::working::{common_hour, grade, rest};
use crate::{TAG_MAKE, TAG_USE};
use base::*;
use board::{Look, Tray};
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
    /// Of the weeks in which somebody makes it, the part in which he has all the stuff that is bought for it.
    pub had: f64,
}

/// Whoever sews coats may weave the cloth for them, and spin for the cloth, or buy either. What he saves by an hour at the wheel he holds against what that hour would
/// bring him with the needle: so nobody spins for himself who can sew for three times as much, and whoever has nothing better to do does. The
/// worth of an hour by which he chooses goes up on so many rungs, from what an hour at home is worth here, each so much above the last; of the ways that
/// come of them he takes the one by which an hour brings most ([`reckon`]).
///
/// By what an hour at home is worth alone everybody went the whole way from the fleece to the coat. Then nobody sold yarn and nobody missed any, sewing
/// brought six times a day's wage to the few who could buy cloth, a coat cost what the slowest hands made of it, and an engine that spins had nobody to spare hours for.
pub(crate) const RUNGS: usize = 6;
const RUNG: f64 = 1.6;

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
    /// By which worth of an hour he decides what of the stuff to make himself ([`RUNGS`]), and the part of the weeks in which he has all the rest.
    pub rung: u8,
    pub had: f64,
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
    /// How much of each of these lies there beyond the week that comes, in the same order.
    pub lays: Vec<Lays>,
    /// What lies there for its work: what was bought for it, and what its later steps have made for the earlier ones, the yarn for the cloth and the wood that was split for the oven.
    /// What the family has of the same kind for itself is not the bench's, nor is this the kitchen's.
    pub for_work: Vec<(GoodId, f64)>,
    pub outs: Vec<Made>,
    /// Hours a week that those who sit there have for it, and that went into it lately.
    pub seats: f64,
    pub hours: f64,
    /// Hours that it has this week ([`shares_out`]), those that it would have had if there had been hours enough for all their benches,
    /// and those of its seats that are not needed in the harvest or elsewhere.
    pub week: f64,
    full: f64,
    pub meant: f64,
    /// Whoever has just sat down knows of it only what he hoped: hours a week that he means to work there, and pounds a week
    /// that he thought they would bring. Week by week what comes of it takes their place ([`Bench::weigh`]).
    pub means: f64,
    hopes: f64,
    /// Hours a week that a first lot would take of them now: by this the week was shared out, and then so much stuff is bought.
    lot: f64,
    /// Hours for one run of the first step, with everything that has to be made for it.
    pub run_hours: f64,
    /// Pounds a week, lately, after the stuff is paid, and hours a week that they had for it in the same weeks, whether or not anything
    /// was done in them.
    brought: f64,
    sat: f64,
    /// Since the last week was added up: hours that were worked, pounds of stuff that went into it, and coin that came for
    /// what it made.
    spent: f64,
    used: f64,
    pub took: Coin,
    /// Pounds of stuff in one run of the first step, when they last set to work.
    in_a_run: f64,
    /// Nobody sold this here when it was begun.
    pub trial: bool,
    /// What held it up this week: the part of the runs that it meant to make and could not, and for want of which
    /// stuff, if it was not for want of hours.
    pub held_up: f32,
    pub lacks: Option<GoodId>,
    /// Which goods it has to do with, for whoever goes through all that lies in the house. Counted once a week. Whoever adds a good to its needs, its
    /// steps or its outs counts it at once ([`Bench::counts`]), or nobody will ask this bench about it until then.
    #[serde(skip)]
    pub goods: Worked,
}

/// Weeks' use of some stuff beyond the week that comes: as many as they would have at the price of today
/// ([`crate::stores`]), and as many as have lain there lately.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Lays { pub weeks: f32, pub lay: f32 }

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
    /// More hands that do the same. What a run takes and gives, and what holds it up, is as those say who were there before.
    fn adds(&mut self, theirs: &Bench) {
        let Bench { seats, hours, week, full, meant, means, hopes, lot, brought, sat, spent, used, took, steps: _, trade: _, needs: _, lays: _, for_work: _, outs: _, run_hours: _, in_a_run: _, trial: _, held_up: _, lacks: _, goods: _ } = self;
        let t = theirs;
        *took += t.took;
        for (x, y) in [(seats, t.seats), (hours, t.hours), (week, t.week), (full, t.full), (meant, t.meant), (means, t.means), (hopes, t.hopes), (lot, t.lot), (brought, t.brought), (sat, t.sat), (spent, t.spent), (used, t.used)] { *x += y; }
    }

    /// So large a part of the hands that sit at it, and of what they have made.
    pub fn keeps_part(&mut self, share: f64) {
        let share = share.clamp(0.0, 1.0);
        let Bench { seats, hours, week, full, meant, means, hopes, lot, brought, sat, spent, used, took, for_work, outs, steps: _, trade: _, needs: _, lays: _, run_hours: _, in_a_run: _, trial: _, held_up: _, lacks: _, goods: _ } = self;
        for x in [seats, hours, week, full, meant, means, hopes, lot, brought, sat, spent, used] { *x *= share; }
        *took = took.share(share);
        for h in for_work { h.1 *= share; }
        for o in outs {
            let Made { stock, ready, sold, pace, good: _, ask: _, floor: _ } = o;
            for x in [stock, ready, sold] { *x = x.share(share); }
            *pace *= share;
        }
    }
    /// What can be counted at it, for whoever holds two groups against one ([`crate::memory::Sums::counts`]).
    pub fn counts_up(&self) -> [f64; 18] {
        let sum = |of: fn(&Made) -> f64| self.outs.iter().map(of).sum::<f64>();
        [self.seats, self.hours, self.week, self.full, self.meant, self.means, self.hopes, self.lot, self.brought, self.sat, self.spent, self.used, self.took.to_f64(), sum(|o| o.stock.to_f64()), sum(|o| o.ready.to_f64()), sum(|o| o.sold.to_f64()), sum(|o| o.pace), self.for_work.iter().map(|h| h.1).sum()]
    }
    /// Answers to what was begun at it go to those who began it, and these have left them.
    pub fn leaves_what_is_begun(&mut self) { for s in &mut self.steps { s.pending = 0.0; } }

    /// Whoever does the same as another sits down beside him. (Others have brought their benches, and too many of them are cleared up when somebody
    /// next looks round.) Not on the day on which a small group moves in: what it set to work on that morning is told of the bench by its place
    /// ([`crate::People::at_bench_now`]). But at once where people come along with their land: in some months a field goes from one town to another every day and
    /// the next one back, and each time both sides have the whole list.
    pub fn as_one(benches: Vec<Bench>) -> Vec<Bench> {
        let what = |b: &Bench| b.steps.first().map(|s| s.recipe);
        let mut out: Vec<Bench> = Vec::with_capacity(benches.len());
        for b in benches {
            match out.iter_mut().find(|m| what(m) == what(&b)) { Some(m) => m.takes_in(b), None => out.push(b) }
        }
        out
    }

    /// Theirs does the same, or both have stopped and sell what is left. What they had made of something else is sold here too.
    fn takes_in(&mut self, theirs: Bench) {
        self.adds(&theirs);
        self.goods = self.goods.or(&theirs.goods);
        // They may spin for the cloth that he buys yarn for. Their wool is of no use to him.
        let uses = self.lies_there();
        for (good, n) in theirs.for_work { if uses.contains(&good) { self.lays_by(good, n); } }
        for o in theirs.outs {
            match self.outs.iter_mut().find(|x| x.good == o.good) {
                Some(x) => {
                    let Made { stock, ready, sold, pace, good: _, ask: _, floor: _ } = x;
                    for (x, y) in [(stock, o.stock), (ready, o.ready), (sold, o.sold)] { *x += y; }
                    *pace += o.pace;
                }
                None => self.outs.push(o),
            }
        }
    }

    /// How much of a good in the store belongs to the bench and not to the kitchen: of what was bought for it no more than it means to have beside it. What is over of that the family may burn.
    pub fn holds(&self, good: GoodId, there: f64) -> f64 {
        let out = self.outs.iter().find(|o| o.good == good).map_or(0.0, |o| o.stock.to_f64());
        let stuff = self.lies_for_work(good);
        (out + if stuff > 0.0 && self.works_up(good) { stuff.min(self.keeps_of(good)) } else { stuff }).min(there)
    }
    pub fn lies_for_work(&self, good: GoodId) -> f64 { self.for_work.iter().find(|h| h.0 == good).map_or(0.0, |h| h.1) }
    pub fn lays_by(&mut self, good: GoodId, n: f64) {
        match self.for_work.iter_mut().find(|h| h.0 == good) { Some(h) => h.1 += n, None => self.for_work.push((good, n)) }
    }
    /// Of something that it takes, as much as it can work up: what lies there for its work, and of what no home has a use for all that is in the house, the wool of their own sheep too.
    pub fn has(&self, ctx: &Ctx, store: StoreId, good: GoodId) -> f64 { self.of_it(ctx.kit, good, ctx.look.books.has(store, good).to_f64()) }
    fn of_it(&self, kit: &Kit, good: GoodId, there: f64) -> f64 { if kit.place(good).is_some() { self.lies_for_work(good).min(there) } else { there } }
    /// How much of some stuff it means to have beside what lies there for its work.
    pub fn lacks_of(&self, kit: &Kit, good: GoodId) -> f64 {
        let fresh = kit.place(good).is_some_and(|h| kit.goods[h].fresh);
        let means = if fresh { self.needs.iter().find(|n| n.0 == good).map_or(0.0, |n| n.1 * self.runs_a_week() * LAY_IN_FRESH) } else { self.keeps_of(good) };
        (means - self.lies_for_work(good)).max(0.0)
    }
    /// Counts the goods of which it could hold or sell anything, or that it digs.
    pub fn counts(&mut self) {
        self.goods = Worked::NONE;
        self.outs.iter().for_each(|o| self.goods.puts(o.good));
        self.needs.iter().for_each(|n| self.goods.puts(n.0));
        self.steps.iter().flat_map(|s| &s.gives).for_each(|g| self.goods.puts(g.0));
    }
    /// What may lie beside it that is not for sale: the wool that was bought for it, and the yarn that was spun of it.
    fn lies_there(&self) -> Vec<GoodId> { self.needs.iter().map(|n| n.0).chain(self.steps.iter().skip(1).flat_map(|s| s.gives.iter().map(|g| g.0))).collect() }
    /// Does it take this for what it makes?
    pub fn works_up(&self, good: GoodId) -> bool { !self.steps.is_empty() && self.needs.iter().any(|n| n.0 == good) }
    /// Of a good that it takes for a run of the first step, the measures that go into what it sells, and all of them. What goes into its own fire does not, by whatever steps it comes
    /// there: timber that is split for the oven, or black coal that is laid on the forge as coal.
    pub fn sells_on(&self, all: &facts::Catalogue, good: GoodId) -> [f64; 2] {
        self.steps.iter().enumerate().fold([0.0; 2], |[into, takes], (at, s)| {
            let much: f64 = s.takes.iter().filter(|t| t.0 == good).map(|t| t.1).sum();
            if much <= 0.0 { return [into, takes]; }
            let sold = if at == 0 { 1.0 } else { let [sold, used] = self.sells_on(all, s.gives[0].0); if used > 0.0 { sold / used } else { 1.0 } };
            [into + s.per * crate::goes_in(all, &all.recipes[s.recipe], good) * sold, takes + s.per * much]
        })
    }
    /// Stuff of a kind that it means to have beside it: until the next market day, and what it keeps beyond that.
    pub fn keeps_of(&self, good: GoodId) -> f64 {
        // Asked of every bench for every good, and nearly always of one that it has no use for.
        self.needs.iter().zip(&self.lays).find(|n| n.0.0 == good).map_or(0.0, |(n, l)| n.1 * self.runs_a_week() * (1.0 + l.weeks as f64))
    }
    /// Pounds that a run brings over all the stuff in it, by what the things in it will fetch ([`fetches`]).
    fn earns(&self, ctx: &Ctx, town: &Town) -> f64 {
        let Some(first) = self.steps.first() else { return 0.0 };
        let asks = |good: GoodId| self.outs.iter().find(|o| o.good == good).map(|o| o.ask.to_f64());
        first.gives.iter().map(|&(good, much)| much * fetches(ctx, town.id, good, asks(good)).unwrap_or(0.0)).sum::<f64>() - self.stuff(ctx, town)
    }
    /// The same less what the hours in it are worth for rest: the last hour of a day.
    fn leaves_over(&self, town: &Town, g: &Group, earns: f64) -> f64 { earns - self.run_hours * rest(town.times.rest, g) }
    /// And less what a week without any work at all would be worth. Whoever sits idle has far more rest than he asks for: of
    /// all the hours of a day the last is the dearest, and the first costs him next to nothing
    /// ([`crate::hours::rest_worth`]).
    fn loses(&self, ctx: &Ctx, town: &Town, g: &Group, earns: f64) -> f64 { (earns - self.run_hours * rest(town.times.rest, g) / (1.0 + ctx.given(&REST_BENDS))).max(0.0) }
    /// What it keeps of its stuff, for whoever shares out the purse: each good, pounds of it in a week, what a week
    /// without it costs beside that, and what of it goes to waste in a year.
    pub fn asks_for(&self, ctx: &Ctx, town: &Town, g: &Group, mut tell: impl FnMut(GoodId, f64, f64, f64)) {
        if self.steps.is_empty() { return; }
        let (runs, over) = (self.runs_a_week(), self.loses(ctx, town, g, self.earns(ctx, town)));
        for &(good, per) in &self.needs {
            let Some(price) = crate::stores::usual(ctx, town.id, g, good).filter(|_| per > 0.0) else { continue };
            if ctx.kit.place(good).is_some_and(|h| ctx.kit.goods[h].fresh) { continue; }
            tell(good, per * runs * price, 1.0 + over / (per * price), cost::wastes(&ctx.look, town.id, good, price));
        }
    }
    /// Once a week: how much of everything it would have beside it at the prices of today, and how much has lain
    /// there lately.
    fn lays_in(&mut self, ctx: &Ctx, town: &Town, g: &Group, store: StoreId) {
        if self.steps.is_empty() { return; }
        let (runs, over) = (self.runs_a_week(), self.loses(ctx, town, g, self.earns(ctx, town)));
        let there: Vec<f64> = self.needs.iter().map(|n| self.has(ctx, store, n.0)).collect();
        for ((&(good, per), there), l) in self.needs.iter().zip(there).zip(&mut self.lays) {
            let Some(usual) = crate::stores::usual(ctx, town.id, g, good) else { continue };
            let now = costs_here(ctx, town.id, good).unwrap_or(usual);
            l.weeks = keeps_beside(ctx, town, g, (good, per), over, usual).weeks(now / usual) as f32;
            let lies = there / (per * runs).max(1e-12) - 1.0;
            Group::glide(&mut l.lay, lies.clamp(0.0, l.weeks as f64), 8.0);
        }
    }
    /// What came of the runs that they meant to do at one step: so large a `part` of them. Hours, stuff and finished things are
    /// booked by this answer and not by the wish: of what two benches take from one shelf the second may find too little.
    pub fn did(&mut self, all: &facts::Catalogue, at: usize, part: f64) {
        let Some(step) = self.steps.get_mut(at) else { return };
        let runs = std::mem::take(&mut step.pending) * part;
        self.spent += runs * step.hours;
        if at == 0 { self.used += runs * self.in_a_run; }
        // For sale is what the first step makes, and of the others only what falls off beside them and goes into none: the hide of the pig whose meat is cooked for guests. What it is
        // to cost he thinks of when he next clears his bench ([`clear`]).
        let steps = &self.steps;
        for &(good, much) in steps[at].takes.iter().chain(&steps[at].wears) {
            if let Some(h) = self.for_work.iter_mut().find(|h| h.0 == good) { h.1 = (h.1 - much * runs).max(0.0); }
        }
        for (good, much) in steps[at].gives.clone() {
            if at > 0 && self.steps.iter().any(|s| s.takes.iter().chain(&s.wears).any(|t| t.0 == good)) { self.lays_by(good, much * runs); continue; }
            let made = Amount::from_f64(much * runs * 0.999);
            if !made.is_some() { continue; }
            let n = self.outs.iter().position(|o| o.good == good).unwrap_or(self.outs.len());
            if n == self.outs.len() { self.outs.push(Made { good, stock: Amount::NONE, ready: Amount::NONE, ask: Price::default(), floor: 0.0, pace: 0.0, sold: Amount::NONE }); }
            let o = &mut self.outs[n];
            o.stock += made;
            if gone_by_morning(all, good) { o.ready += made; }
        }
    }
    /// Adds up a week: the hours that were worked, and what was sold less the stuff that was worked up.
    ///
    /// The seat follows what is done at it, over as many `weeks` as people go before they think of other work. So a weaver whose
    /// yarn is late keeps his loom, and has it no more when he has seen for months that none comes; and a bench that has borrowed the
    /// hours of others all the time has people of its own in the end.
    pub fn weigh(&mut self, weeks: f64) {
        let (worked, used, sold) = (std::mem::take(&mut self.spent), std::mem::take(&mut self.used), std::mem::take(&mut self.took));
        // Whoever has come under another market sits down over his affairs again only when he has unpacked, after some weeks.
        let worked = worked.min(self.week);
        // Where nobody had an hour for it nothing is said by that.
        let done = if self.week > 0.0 { self.full * worked / self.week } else if self.full > 0.0 { self.seats } else { 0.0 };
        self.seats += (done - self.seats) / weeks;
        self.hours += (worked - self.hours) / 4.0;
        self.brought += (sold.to_f64() - used - self.brought) / 8.0;
        self.sat += (self.meant.max(worked) - self.sat) / 8.0;
        for x in [&mut self.means, &mut self.hopes] { *x -= *x / 8.0; }
    }
    /// Pounds a week that it has brought.
    pub fn brings(&self) -> f64 { self.brought.max(0.0) }
    /// Pounds that they reckon with for an hour that is meant for it, whether or not there is something to do in it: what it has
    /// brought, and what is left of what they hoped.
    fn expects(&self) -> f64 { ((self.brought + self.hopes) / (self.sat + self.means).max(1.0)).max(0.0) }
    /// Hours a week that are taken up by it.
    pub fn busy(&self) -> f64 { self.hours.max(self.means) }
    /// Pounds that an hour at it leaves when the stuff is paid.
    pub fn pays(&self, ctx: &Ctx, town: &Town) -> f64 { self.earns(ctx, town) / self.run_hours.max(1e-9) }
    /// Pounds a week that it takes for what it makes, before the stuff is paid.
    /// Measures of some stuff that a week there works up.
    pub fn a_week_of(&self, good: GoodId) -> f64 { self.needs.iter().find(|n| n.0 == good).map_or(0.0, |n| n.1) * self.week / self.run_hours.max(1e-9) }
    pub fn a_week(&self) -> f64 { self.outs.iter().map(|o| o.pace * o.ask.to_f64()).sum() }
    /// What it sold in the week before the first morning, of all goods but those whose market day is still
    /// to `come` before it adds up its first week. Tells what that brought.
    pub fn sold_last_week(&mut self, come: impl Fn(GoodId) -> bool) -> Coin {
        let mut sum = 0.0;
        for o in self.outs.iter_mut().filter(|o| !come(o.good)) {
            o.sold = Amount::from_f64(o.pace);
            sum += o.pace * o.ask.to_f64();
        }
        self.took = Coin::from_f64(sum);
        self.took
    }
    /// Pounds a week that it pays for its stuff at its pace, but for what meets on a day that is still to `come`.
    pub fn pays_for_stuff(&self, ctx: &Ctx, town: &Town, come: impl Fn(GoodId) -> bool) -> f64 {
        self.runs_a_week() * self.needs.iter().filter(|n| !come(n.0)).map(|&(good, much)| much * costs_here(ctx, town.id, good).unwrap_or(0.0)).sum::<f64>()
    }
    /// Runs of the first step in a week as it has worked or as it sells, whichever is more, and at first a small lot. In a
    /// week in which the shelf is full nothing is made, and next week again as much as ever: whoever bought no
    /// yarn because of that one week would leave the spinner sitting there for three.
    pub fn runs_a_week(&self) -> f64 {
        let Some(first) = self.steps.first().filter(|_| self.run_hours > 0.0) else { return 0.0 };
        let sells = self.outs.iter().find(|o| o.good == first.gives[0].0).map_or(0.0, |o| o.pace / first.gives[0].1.max(1e-12));
        (self.hours.max(self.lot) / self.run_hours).max(sells)
    }
    /// Pounds that the stuff for one run of the first step costs in the town now.
    fn stuff(&self, ctx: &Ctx, town: &Town) -> f64 {
        self.needs.iter().map(|&(good, much)| much * costs_here(ctx, town.id, good).unwrap_or(0.0)).sum()
    }
    /// Measures of each stuff that it takes in a month at its pace.
    pub fn uses_a_month(&self) -> impl Iterator<Item = (GoodId, f64)> + '_ {
        let runs = self.runs_a_week();
        self.needs.iter().map(move |n| (n.0, n.1 * runs * rate::WEEKS_IN_YEAR / 12.0))
    }
    /// Is this what they dig for sale?
    pub fn digs(&self, good: GoodId) -> bool { self.steps.first().is_some_and(|s| s.digs.is_some() && s.gives.iter().any(|g| g.0 == good)) }
    /// Pounds that an hour of it has brought.
    pub fn an_hour(&self) -> f64 {
        if self.hours > 0.5 { (self.brought / self.hours).max(0.0) } else { 0.0 }
    }
}

/// What stuff has cost that lay at the benches at other times, as yarn or in the cloth, and does not now: it was
/// worked up and sold, and the coin for it is there to buy the next. A family that took it for its income would
/// eat its yarn. Whoever strains lamp oil turns over ten times as much as he earns by it, and one
/// good week in January cost him his trade.
pub(crate) fn turns_over(ctx: &Ctx, g: &Group, store: StoreId) -> f64 {
    let price = |good: GoodId| costs_here(ctx, g.kind.town, good).unwrap_or(0.0);
    let one = |b: &Bench| {
        let Some(first) = b.steps.first().filter(|_| b.run_hours > 0.0) else { return 0.0 };
        let main = first.gives[0];
        let out = b.outs.iter().find(|o| o.good == main.0);
        // Runs a week, as it works or as it sells, and runs in what lies there finished.
        let runs = b.runs_a_week();
        let made = out.map_or(0.0, |o| o.stock.to_f64()) / main.1;
        // As much as has lain there lately, and not what he only means to have.
        let weeks = |l: &Lays| 1.0 + l.lay as f64;
        let lies = |n: &(GoodId, f64), l: &Lays| (b.has(ctx, store, n.0) / n.1.max(1e-12)).min(runs * weeks(l));
        b.needs.iter().zip(&b.lays).map(|(n, l)| n.1 * price(n.0) * (runs * (weeks(l) + WEEKS_WANTED) - lies(n, l) - made).max(0.0)).sum::<f64>()
    };
    g.sums.benches.iter().map(one).sum()
}

/// Pounds of stuff that all benches of a family take in a month at their pace, and what stuff and finished things lie there
/// now. Yarn that two of them work up lies there once.
pub(crate) fn in_trade(ctx: &Ctx, g: &Group, store: StoreId) -> (f64, f64) {
    let has = |good: GoodId| ctx.look.books.has(store, good).to_f64();
    let price = |good: GoodId| costs_here(ctx, g.kind.town, good).unwrap_or(0.0);
    let a_month: f64 = g.sums.benches.iter().flat_map(|b| b.uses_a_month()).map(|(good, n)| n * price(good)).sum();
    let mut goods: Vec<GoodId> = g.sums.benches.iter().flat_map(|b| b.needs.iter().map(|n| n.0)).collect();
    goods.sort();
    goods.dedup();
    // Of what the kitchen uses too only what lies there for the work.
    let theirs = |good: GoodId| if ctx.kit.place(good).is_some() { g.sums.benches.iter().map(|b| b.lies_for_work(good)).sum::<f64>().min(has(good)) } else { has(good) };
    let stuff: f64 = goods.iter().map(|good| theirs(*good) * price(*good)).sum();
    let made: f64 = g.sums.benches.iter().flat_map(|b| &b.outs).filter(|o| goods.binary_search(&o.good).is_err()).map(|o| o.stock.to_f64().min(has(o.good)) * o.ask.to_f64()).sum();
    (a_month, stuff + made)
}

/// How somebody at a bench thinks of one kind of stuff, so much of which goes into a run without which he loses so much.
fn keeps_beside(ctx: &Ctx, town: &Town, g: &Group, (good, per): (GoodId, f64), loses: f64, usual: f64) -> crate::stores::Stands {
    let mut how = crate::stores::at_the_bench(ctx, town.id, g, good, 1.0 + loses / (per * usual).max(1e-12), usual);
    // What is sour within days is bought for the week, whatever a week without it costs.
    if ctx.kit.place(good).is_some_and(|h| ctx.kit.goods[h].fresh) { how.hurt = 1.0; }
    how
}
/// Of what spoils within days, a week's use and what goes bad meanwhile.
const LAY_IN_FRESH: f64 = 1.5;
/// Weeks of what one step makes for the next that lie between them.
const STEPS_AHEAD: f64 = 2.0;
/// So many benches at the most does a group keep going at a time.
pub(crate) const BENCHES: usize = 8;
/// Places on the tray for the steps of one bench.
const STEPS_OF_ONE: u32 = 8;
/// Pounds that a measure of something will fetch for whoever makes it at home: what it fetched here last, or what he `asks` for it
/// himself if that is more. By this one judgement he thinks of a bench, sits down to it on Monday and buys the stuff for it. A
/// joiner knows on Monday what he will ask on Saturday: by last week's price alone he took up doors because they were wanted at
/// three times their cost, found every Monday that they did not pay, and bought no boards; and whoever strains oil for
/// lamps, with an hour's work in twenty pounds of it, sat idle beside a full mill for every penny that the oil had gone up.
fn fetches(ctx: &Ctx, town: TownId, good: GoodId, asks: Option<f64>) -> Option<f64> {
    match (costs_here(ctx, town, good), asks.filter(|a| *a > 0.0)) { (Some(last), Some(asks)) => Some(last.max(asks)), (last, asks) => last.or(asks) }
}

/// What those would give who go without ([`judging::would_pay`]), where more people go without the thing than get it: from what it goes for up to what the keenest of them offered. None
/// where most who ask for it have it.
///
/// Not from what it costs, at which all of them would buy: whoever stood before an empty shelf would have paid what was on the door. By the middle between the cost and the keenest offer
/// a woman who thought of teaching reckoned with less than lessons fetched already, and a third fewer were given.
fn asked_in_vain(line: &board::WareLine) -> Option<f64> { if line.lacking() > line.sold { judging::would_pay(line.keenest(), line.went_for().or(line.short_at).map(Price::to_f64)) } else { None } }

/// Whether anybody in a town may work so: nobody has forbidden it, and it is known there.
pub(crate) fn may_make(ctx: &Ctx, town: TownId, recipe: RecipeId) -> bool {
    let (r, board) = (&ctx.look.facts.recipes[recipe], ctx.look.board);
    !r.forbidden && r.knows.iter().all(|i| town.index() < board.known.rows() && board.knows(town, *i))
}

/// What the hands of this town could make, once a week.
pub(crate) fn reckon(ctx: &Ctx, town: &mut Town, groups: &[Group]) {
    let all = ctx.look.facts;
    let board = ctx.look.board;
    let prices: Vec<Option<f64>> = all.goods.ids().map(|g| price_of(ctx, town.id, g)).collect();
    let an_hour = common_hour(ctx, town) * ctx.given(&HOME_HOUR);
    let can = |r: &RecipeId| may_make(ctx, town.id, *r);
    let mut known: Vec<RecipeId> = ctx.kit.crafts.iter().copied().filter(can).collect();
    town.digs = places(ctx, town.id).filter(|d| can(&d.recipe)).collect();
    known.extend(town.digs.iter().map(|d| d.recipe));
    let digs = std::mem::take(&mut town.digs);

    // Of those who ask for a thing here, the part that gets it. What nobody has offered for a month nobody
    // gets, though its price still stands on the board and nobody else has asked: a tenth of a town used to
    // sit down to slaughter buffaloes of which there was not one.
    let sure: Vec<f64> = all.goods.ids().map(|g| board.wares[(town.id, all.ware(facts::Ware::Good(g)))].to_be_had()).collect();
    let dearer = 1.0 + ctx.given(&BEARS);
    // Whoever needs it for his bench makes it himself: it costs him clearly less than it is sold for here, or hardly anybody who asks for it gets any.
    let own = |hand: &HandWay, good: GoodId| hand.recipe.is_some() && prices[good.index()].is_none_or(|p| p / sure[good.index()].max(0.05) > hand.cost * dearer);
    let cheapest = |hand: &[HandWay], good: GoodId| {
        let h = &hand[good.index()];
        if own(h, good) { Some(Each { pounds: h.stuff, hours: h.hours }) } else { prices[good.index()].map(|p| Each { pounds: p, hours: 0.0 }) }
    };
    let had = |hand: &[HandWay], r: &facts::Recipe| r.takes.iter().map(|t| { let h = &hand[t.0.index()]; if own(h, t.0) { h.had } else { sure[t.0.index()] } }).fold(1.0, f64::min);
    // By hand, from what is for sale or from what hands can make in turn, where an hour is worth so much. A few rounds
    // carry it from the ore to the knife.
    let by_hand = |worth: f64| {
        let mut hand = vec![HandWay::default(); all.goods.len()];
        for _ in 0..5 {
            for &id in &known {
                let r = &all.recipes[id];
                let Some((stuff, hours)) = one_run(ctx, id, &digs, [an_hour, worth], &|g| cheapest(&hand, g)) else { continue };
                let beside: f64 = r.makes[1..].iter().map(|&(g, n)| n * prices[g.index()].unwrap_or(0.0)).sum();
                let cost = ((stuff + hours * worth - beside) / r.makes[0].1).max(0.0);
                let (each, had) = (r.makes[0].1, had(&hand, r));
                let h = &mut hand[r.main().index()];
                // A thing is not made of itself: its own way only ever gets cheaper.
                if h.recipe.is_none() || cost < h.cost {
                    *h = HandWay { cost, recipe: Some(id), stuff: ((stuff - beside) / each).max(0.0), hours: hours / each, had };
                }
            }
        }
        hand
    };
    let rungs: Vec<Vec<HandWay>> = (0..RUNGS).map(|k| by_hand(an_hour * maths::pow(RUNG, k as f64))).collect();
    // Of all the ways to go about a recipe the one by which an hour brings most, if a run of it brings so much: pounds for an hour, hours, the rung and the weeks with stuff.
    let best = |id: RecipeId, brings: f64| {
        let one = |(k, hand): (usize, &Vec<HandWay>)| {
            let (stuff, hours) = one_run(ctx, id, &digs, [an_hour, an_hour * maths::pow(RUNG, k as f64)], &|g| cheapest(hand, g))?;
            let had = had(hand, &all.recipes[id]);
            Some(((brings - stuff) / hours * had, hours, k as u8, had))
        };
        rungs.iter().enumerate().filter_map(one).fold(None, |a: Option<(f64, f64, u8, f64)>, b| if a.is_none_or(|a| b.0 > a.0) { Some(b) } else { a })
    };

    // Measures a week that those make who sit at a bench for something already. The board tells of a month of markets,
    // and whoever has begun since is not in it: ten who hear of one want would all sit down to it. Counted in what comes of their hours and not
    // in these: beside a street that knits its coats in 75 hours, or spins for each of them, whoever can sew one in 32 took himself for the last who was needed.
    let mut sits = vec![0.0f64; all.goods.len()];
    for b in groups.iter().flat_map(|g| &g.sums.benches) {
        if let Some(first) = b.steps.first() { sits[first.gives[0].0.index()] += b.busy().max(b.lot) / b.run_hours.max(1e-9) * first.gives[0].1; }
    }

    town.crafts.clear();
    town.untried.clear();
    for &id in &known {
        let r = &all.recipes[id];
        let good = r.main();
        let trade = whose(r);
        if one_run(ctx, id, &digs, [an_hour, an_hour], &|g| cheapest(&rungs[0], g)).is_none() { continue; }
        let line = &board.wares[(town.id, all.ware(facts::Ware::Good(good)))];
        let a_week = |much: ByMonth<Amount>, hours: f64| much.a_week().0 * hours / r.makes[0].1;
        let beside: f64 = r.makes[1..].iter().map(|&(g, n)| n * prices[g.index()].unwrap_or(0.0)).sum();
        let vain = asked_in_vain(line);
        if prices[good.index()].is_none() {
            // What people would pay who go without is as good as a price. A bench that is asked for in vain
            // stands in the line of all others, by what it would bring.
            if let Some(pays) = vain && let Some((an_hour, hours, rung, had)) = best(id, r.makes[0].1 * pays + beside) {
                let (wanted, offered) = (a_week(line.lacking(), hours) * line.would_buy(pays), sits[good.index()] * hours / r.makes[0].1);
                if an_hour > 0.0 { town.crafts.push(Craft { recipe: id, trade, an_hour, wanted, offered, in_vain: (wanted - offered).max(0.0), rung, had }); }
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
        // Where most go home without he would ask what they would have given ([`planned`]).
        let pays = fetches(ctx, town.id, good, vain).unwrap_or(0.0);
        // Whoever cannot get the stuff sits idle beside the best paid bench.
        let Some((an_hour, hours, rung, had)) = best(id, r.makes[0].1 * pays + beside).filter(|b| b.0 > 0.0) else { continue };
        let (wanted, offered) = (a_week(line.sold, hours) + a_week(line.lacking(), hours) * line.would_buy(pays), a_week(line.offered, hours).max(sits[good.index()] * hours / r.makes[0].1));
        let in_vain = if vain.is_some() { (wanted - offered).max(0.0) } else { 0.0 };
        town.crafts.push(Craft { recipe: id, trade, an_hour, wanted, offered, in_vain, rung, had });
    }
    town.own = all.goods.ids().map(|g| std::array::from_fn(|k| rungs[k][g.index()].recipe.filter(|_| own(&rungs[k][g.index()], g)))).collect();
    town.hand = rungs.into_iter().next().unwrap_or_default();
    town.digs = digs;
}

/// Where the people of a town dig, with the way that suits what lies there.
fn places<'a>(ctx: &'a Ctx, town: TownId) -> impl Iterator<Item = Dig> + 'a {
    let all = ctx.look.facts;
    let commons = &ctx.look.board.commons;
    let from = commons.partition_point(|c| c.town < town);
    commons[from..].iter().take_while(move |c| c.town == town).filter_map(move |c| {
        // The board says four times a year which part of the bed is dug there. That may be gone since, and whoever stands in the pit takes the next.
        let lode = ctx.look.land.beds.get(c.bed)?;
        let (class, grade) = lode.next()?;
        let recipe = ctx.kit.digs.iter().copied().find(|r| all.recipes[*r].digs == Some(lode.bed.ore) && facts::load::suits(&all.recipes[*r], lode.bed.origin, c.depth_m as f64, grade))?;
        let r = &all.recipes[recipe];
        let sent = ctx.look.board.towns.get(town).filter(|t| t.is_out(c.at)).map_or(1.0, |t| t.sent_in(&all.goods[r.main()]));
        Some(Dig { recipe, bed: c.bed, class: class as u8, cart: c.cart as f64 * r.makes[0].1 * all.goods[r.main()].weight_t, sent, owner: c.owner })
    })
}

/// Hours for bringing so large a part of what is dug to the town: the family goes with it.
fn carting(dig: &Dig, part: f64, an_hour: f64) -> f64 { dig.cart * part / an_hour.max(1e-9) }

/// The trade that has most of the hours in it.
pub(crate) fn whose(r: &facts::Recipe) -> Option<TradeId> {
    r.hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours).then(b.trade.cmp(&a.trade))).map(|h| h.trade)
}

/// Pounds of stuff and hours in one run, at these prices, where an hour at home is worth `an_hour`, and one at this work so much. None if something cannot be had.
fn one_run(ctx: &Ctx, recipe: RecipeId, digs: &[Dig], [an_hour, worth]: [f64; 2], each: &dyn Fn(GoodId) -> Option<Each>) -> Option<(f64, f64)> {
    let r = &ctx.look.facts.recipes[recipe];
    let (mut stuff, mut before) = (0.0, 0.0);
    let cost = |good: GoodId| each(good).map(|e| e.pounds + e.hours * worth);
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
        stuff += dues(&ctx.look, dig, r.makes[0].1, cost(r.main()));
    }
    Some((stuff, hours))
}

/// Pounds that whoever holds the ground has for so much of what is dug from under it. Nothing
/// where nobody holds it, or nobody knows yet what the stuff is worth.
fn dues(look: &Look, dig: &Dig, much: f64, price: Option<f64>) -> f64 {
    let Some(bed) = look.land.beds.get(dig.bed).filter(|_| dig.owner != Party::Nobody) else { return 0.0 };
    much * price.unwrap_or(0.0) * cost::royalty(look, bed.bed.ore)
}

/// He has it when something has been found, and for no more than that.
pub(crate) fn pays_dues(look: &Look, who: GroupId, purse: Option<PurseId>, town: TownId, s: &Step, tray: &mut Tray) {
    let (Some(dig), Some(from)) = (&s.digs, purse) else { return };
    let most = Coin::from_f64(dues(look, dig, s.gives[0].1 * s.pending, price_on(look, town, s.gives[0].0)));
    if most.is_some() && dig.owner != Party::Group(who)
        && let Some(to) = look.books.purse_at(dig.owner, town).or_else(|| look.books.purses_of(dig.owner).first().copied())
    {
        tray.book(Party::Group(who), 0, BookAct::Pay { from, to, most, why: Why::Rent });
    }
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
/// at school that nobody here has had. Where that is only a part of the work and not what the thing is
/// ([`whose`]) they do it themselves as well as they can: no dairymaid sends for a manager to say when the cheese
/// is ripe, and nobody could make butter, pots or carry letters while she had to.
fn slowness(ctx: &Ctx, g: &Group, trade: TradeId) -> Option<f64> {
    let t = ctx.kit.trade(trade);
    if g.kind.trade == Some(trade) {
        return Some(1.0 / grade(ctx, g.means.skill as f64));
    }
    if t.quick || t.at_home {
        return Some(1.0 + t.work * 0.5);
    }
    if t.school > g.means.school as f64 + 1.0 {
        return None;
    }
    Some(1.0 + t.work)
}

pub(crate) fn hours_of(ctx: &Ctx, g: &Group, recipe: RecipeId) -> Option<f64> {
    let r = &ctx.look.facts.recipes[recipe];
    let main = whose(r);
    r.hours.iter().map(|h| slowness(ctx, g, h.trade).or_else(|| (Some(h.trade) != main).then(|| 1.0 + ctx.kit.trade(h.trade).work)).map(|s| s * h.hours)).sum()
}

/// The tag of the same step of the same bench, when so many others stand before it.
pub(crate) fn behind(tag: u32, benches: usize) -> u32 { tag + benches as u32 * STEPS_OF_ONE }

/// Which bench a tag on the tray is about, and which step of it.
pub(crate) fn step_of(benches: &mut [Bench], tag: u32) -> Option<(&mut Bench, usize)> {
    let at = tag.checked_sub(TAG_MAKE)?;
    Some((benches.get_mut((at / STEPS_OF_ONE) as usize)?, (at % STEPS_OF_ONE) as usize))
}

/// Once a week: clear the benches, look for something better now and then, and work.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let Some(store) = g.store else { return };
    let rest_hour = f64::max(rest(town.times.rest, g), 1e-9);
    let all = ctx.look.facts;
    for n in 0..g.sums.benches.len() {
        let b = &mut g.sums.benches[n];
        // The village may have begun a new pit since last week, or have none any more. Without one, and with what has been forbidden since, nobody goes on.
        for s in b.steps.iter_mut().filter(|s| s.digs.is_some()) { s.digs = town.digs.iter().find(|d| d.recipe == s.recipe).copied(); }
        if b.steps.iter().any(|s| all.recipes[s.recipe].forbidden || s.digs.is_none() && all.recipes[s.recipe].digs.is_some()) { close(ctx, town, g, n); }
    }
    let mut benches = std::mem::take(&mut g.sums.benches);
    for b in &mut benches {
        clear(ctx, town, g, b, store, rest_hour);
        b.lays_in(ctx, town, g, store);
    }
    benches.retain(|b| !b.steps.is_empty() || !b.outs.is_empty());
    g.sums.benches = Bench::as_one(benches);

    look_round(ctx, town, g);

    let mut benches = std::mem::take(&mut g.sums.benches);
    shares_out(ctx, town, g, &mut benches, store);
    for (n, b) in benches.iter_mut().enumerate() {
        b.counts();
        work(ctx, town, g, b, store, TAG_MAKE + n as u32 * STEPS_OF_ONE, tray);
    }
    g.sums.benches = benches;
}

/// Shares out the hours of a week. Each bench has first what those who sit at it can do there; if that is more than the
/// hours there are, as in the harvest, each has so much less.
///
/// What is left over, since the yarn is late or nobody has come for the cloth, is lent for the week to whatever else of theirs has more to
/// do, the best paid first. The loom is still theirs, and next week they may sit at it again.
fn shares_out(ctx: &Ctx, town: &Town, g: &Group, benches: &mut [Bench], store: StoreId) {
    let spare = spare_hours(g);
    // What an hour at each of them pays, and the part of the evenings that is worth it.
    let worth: Vec<(f64, f64)> = benches.iter().map(|b| b.pays(ctx, town)).map(|pays| (pays, evenings(ctx, town, g, pays))).collect();
    // Hours that a bench would work of so many, and those that a first lot would take of them.
    let would = |b: &Bench, hours: f64, evenings: f64| {
        let lot = b.first_lot(ctx, town, g, hours, evenings);
        (b.plan(ctx, store, hours * evenings, lot).hours, lot)
    };
    let mut does = Vec::with_capacity(benches.len());
    for (b, w) in benches.iter_mut().zip(&worth) {
        let (hours, lot) = would(b, b.seats, w.1);
        b.lot = lot;
        does.push(hours);
    }
    let all: f64 = does.iter().sum();
    let part = |of: f64| if of > spare { spare / of } else { 1.0 };
    // Those who sit there may be wanted elsewhere this week, whether or not there would have been anything for them to do here: nobody
    // reckons an hour in the harvest as one that the loom has brought him nothing for.
    let (part, there) = (part(all), part(benches.iter().map(|b| b.seats).sum()));
    for (b, does) in benches.iter_mut().zip(&mut does) { (b.full, *does, b.meant) = (*does, *does * part, b.seats * there); }
    let mut left = spare - does.iter().sum::<f64>();
    if left > 1.0 {
        let mut order: Vec<usize> = (0..benches.len()).filter(|n| !benches[*n].steps.is_empty()).collect();
        order.sort_by(|a, b| worth[*b].0.total_cmp(&worth[*a].0).then(a.cmp(b)));
        for n in order {
            let (hours, lot) = would(&benches[n], benches[n].seats + left, worth[n].1);
            let more = (hours - does[n]).clamp(0.0, left);
            does[n] += more;
            benches[n].full += more;
            benches[n].lot = lot;
            left -= more;
        }
    }
    for (b, does) in benches.iter_mut().zip(does) { b.week = does; }
}

/// What was sold since last week, what is left, and what it is to cost now.
fn clear(ctx: &Ctx, town: &Town, g: &Group, b: &mut Bench, store: StoreId, rest_hour: f64) {
    let books = ctx.look.books;
    // Some of it has gone bad, and who had nothing else to eat has taken it from the bench.
    for h in &mut b.for_work { h.1 = h.1.min(books.has(store, h.0).to_f64()); }
    // What the stuff for one run costs this week.
    let stuff = b.stuff(ctx, town);
    let mut stuff_each = 0.0;
    if let Some(first) = b.steps.first() {
        let floor = (stuff + b.run_hours * rest_hour) / first.gives[0].1;
        let main = first.gives[0].0;
        stuff_each = stuff / first.gives[0].1;
        if let Some(o) = b.outs.iter_mut().find(|o| o.good == main) {
            o.floor = floor;
        }
    }
    let main = b.steps.first().map(|s| s.gives[0].0);
    for o in &mut b.outs {
        // Of a service nothing is ever left the next day. How full the day was says what a
        // full shelf says of other things.
        let full = o.ready.is_some().then(|| 2.0 * WEEKS_WANTED * o.stock.to_f64() / o.ready.to_f64());
        o.ready = Amount::NONE;
        o.stock = o.stock.min(books.has(store, o.good));
        let sold = o.sold.to_f64();
        o.sold = Amount::NONE;
        o.pace += (sold - o.pace) / 4.0;
        let line = &ctx.look.board.wares[(town.id, ctx.look.facts.ware(facts::Ware::Good(o.good)))];
        let weeks = if let Some(full) = full {
            full
        } else if served(ctx, o.good) {
            WEEKS_WANTED
        } else if o.pace > 0.0 && (o.stock.is_some() || sold > 0.0) { o.stock.to_f64() / o.pace } else if o.stock.is_some() { WEEKS_WANTED * 3.0 } else if line.in_vain() > 0.0 {
            // His last piece has gone long ago, and since then he has had no yarn for another. Those who found every shelf bare tell him as much as one of his own would that has just been emptied. So it is in every shop (`had_none` of `works`). That more would go if it were cheaper is no
            // reason to begin dearer.
            0.0
        } else { WEEKS_WANTED };
        // Every week it begins again from what the thing is worth here, and the shelf only
        // shades that. An ask that remembered itself would drift away from its cost.
        let seen = ctx.look.board.seen(town.id, ctx.look.facts.ware(facts::Ware::Good(o.good)));
        let floor = Price::from_f64(o.floor);
        let worth = if seen.last.is_none() && seen.slow.is_none() { o.ask } else { g.temper.habit.expects(&seen, Some(floor)).unwrap_or(o.ask) };
        // What is woven has cost its evenings already. With too much of it in the town he sells it for less than those, for what it is worth to keep it until another has to be woven
        // ([`cost::if_kept`]); whether he weaves another at that price is a question of its own ([`work`]). What falls off beside it goes by what it fetches. And an hour that is
        // served or lost is worth no more than what goes into it.
        let own = Some(o.floor).filter(|c| Some(o.good) == main && *c > 0.0);
        let ahead = own.map(|c| judging::Ahead { now: c, usual: c }).or_else(|| judging::Ahead::of(&g.temper.habit, &seen, None));
        let kept = || ahead.map_or(0.0, |a| cost::if_kept(&ctx.look, town.id, o.good, a, g.temper.patience().max(0.0) + g.habits.tight as f64, cost::lies(&ctx.look, town.id, o.good)));
        let least = Price::from_f64(if served(ctx, o.good) { stuff_each } else { own.map_or_else(kept, |c| kept().min(c)) });
        let stood = o.ask;
        o.ask = if seen.raw { g.temper.habit.of_the_day(worth, least, weeks, WEEKS_WANTED) } else { g.temper.habit.next_ask(worth, least, weeks, WEEKS_WANTED) };
        // While his shelf is all but empty he does not begin again from what a coat was worth in other years, but goes on
        // from his own last price, week by week: as far as the next door, where some are left, and beyond that in the measure
        // in which people go home without, up to what those would have given. So does every workshop. Else a town
        // could stand before empty shelves for a year with coats at the old price, and nobody in it could
        // pay for the yarn.
        let vain = line.in_vain();
        let most = if vain > 0.0 { line.keenest().map(Price::from_f64).or(line.next) } else { line.next };
        if !seen.raw && weeks < WEEKS_WANTED && stood.0 > 0 && let Some(most) = most {
            let up = g.temper.habit.next_among(stood, least, weeks, WEEKS_WANTED, line.next.or(line.price), vain);
            o.ask = o.ask.max(up.min(most));
        }
    }
    // What was sold off is gone with the last of it, also beside a bench that goes on ([`thinks_over`]): only what is made there has a place on the shelf for good.
    let steps = &b.steps;
    b.outs.retain(|o| o.stock.is_some() || steps.first().is_some_and(|s| s.gives.iter().any(|g| g.0 == o.good)));
    if b.steps.is_empty() {
        (b.seats, b.hours, b.week, b.full, b.means, b.hopes) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    }
}

/// The part of the hours that goes into a first lot: how sure it is that the thing will sell. A quarter goes into what nobody here
/// asks for, for that may be left on the shelf. Where most who come for it go home without, whoever sits there works till dark.
pub(crate) fn first_lot(ctx: &Ctx, town: &Town, good: GoodId) -> f64 {
    let line = &ctx.look.board.wares[(town.id, ctx.look.facts.ware(facts::Ware::Good(good)))];
    if line.lacking() > line.sold { 1.0 } else { ctx.given(&FIRST_LOT) }
}

/// The part of a day that is worth working where an hour `pays` so much. As long as it pays for the evening all of it is, and at less than
/// that as much less as rest is dear: the last hour of a long day is given up first, and who works half a day less for it asks a
/// good deal less for the others ([`crate::hours::rest_worth`]).
pub(crate) fn evenings(ctx: &Ctx, town: &Town, g: &Group, pays: f64) -> f64 {
    let asks = rest(town.times.rest, g);
    if pays < asks { maths::pow((pays / asks).max(0.0), 1.0 / ctx.given(&REST_BENDS)) } else { 1.0 }
}

/// What a bench would do in a week: runs of each step, the hours in them, and what holds it up.
struct Plan { runs: [f64; STEPS_OF_ONE as usize], hours: f64, held_up: f32, lacks: Option<GoodId> }

impl Bench {
    /// Of so many `hours` in a week, of whose `evenings` ([`evenings`]) so large a part is worth working, those that would go into a first
    /// lot. Nobody borrows hours for what may not sell, and nobody lets him have the stuff on trust: it is no larger than what lies there and what he has the coin for. To sell coal under another name is two
    /// minutes of work with a sack of it. So families with two hundred pounds asked for as much as they could have sold in all their hours, for a thousand, at one market after another; and whoever thought of a
    /// pit heard that so much of it was wanted every week.
    fn first_lot(&self, ctx: &Ctx, town: &Town, g: &Group, hours: f64, evenings: f64) -> f64 {
        let Some(first) = self.steps.first() else { return 0.0 };
        let sure = first_lot(ctx, town, first.gives[0].0);
        let hours = if sure > ctx.given(&FIRST_LOT) { hours } else { hours.min(self.seats) };
        let lot = hours * sure * evenings;
        let (each, Some(purse), Some(store)) = (self.stuff(ctx, town), g.purse, g.store) else { return lot };
        if lot <= 0.0 || each <= 0.0 { return lot; }
        let books = ctx.look.books;
        let buys = (books.can_pay(purse).to_f64() - g.holds.bound as f64).max(0.0) / each;
        // A loom that nobody has here to sell holds up nothing.
        let worked_up = |good: GoodId| self.steps.iter().any(|s| s.takes.iter().any(|t| t.0 == good));
        let there = self.needs.iter().filter(|n| n.1 > 0.0 && worked_up(n.0)).map(|(good, much)| self.has(ctx, store, *good) / much).fold(f64::INFINITY, f64::min);
        lot.min((buys + if there.is_finite() { there } else { 0.0 }) * self.run_hours)
    }
    /// Runs of the first step until as much lies there finished as a month of buyers take, and at first no more than a small lot of so many hours.
    fn short_of(&self, lot: f64) -> f64 {
        let Some(first) = self.steps.first() else { return 0.0 };
        let main = first.gives[0];
        let (pace, stock) = self.outs.iter().find(|o| o.good == main.0).map_or((0.0, 0.0), |o| (o.pace, o.stock.to_f64()));
        ((pace * (WEEKS_WANTED + 1.0)).max(lot / self.run_hours * main.1) - stock).max(0.0) / main.1
    }
    /// What those who sit there would do in a week in which they had so many `hours`, of which a first lot would take `lot`
    /// ([`Bench::first_lot`]), with the stuff that lies there.
    fn plan(&self, ctx: &Ctx, store: StoreId, hours: f64, lot: f64) -> Plan {
        let mut plan = Plan { runs: [0.0; STEPS_OF_ONE as usize], hours: 0.0, held_up: 0.0, lacks: None };
        let Some(first) = self.steps.first().filter(|_| hours > 0.0) else { return plan };
        let main = first.gives[0];
        let out = self.outs.iter().find(|o| o.good == main.0);
        let pace = out.map_or(0.0, |o| o.pace);
        let service = served(ctx, main.0);
        if service {
            // As many as came last week and a few more. If there was no stuff for them, less is kept free for it than was meant.
            let would = (pace * 1.25 / main.1 * self.run_hours).max(lot).min(hours);
            plan.hours = would * (1.0 - self.held_up as f64).max(ctx.given(&FIRST_LOT));
        }
        // Enough to fill what a month of buyers take, and at first no more than a small lot. A service is done on its market day, for as many as there are hours for, and what goes into
        // it on the same morning, for as many ([`offer`]).
        let mut runs = if service { hours / self.run_hours } else { self.short_of(lot) };
        let mut left = if service { hours - runs * first.hours } else { hours };
        let sells = if service { runs } else { (lot / self.run_hours * main.1).max(pace * WEEKS_WANTED) / main.1 };
        for (n, s) in self.steps.iter().enumerate().skip(service as usize) {
            if left <= 0.0 { break; }
            if n > 0 {
                // What the bench lacks of this for the runs that are planned.
                let (good, gives) = s.gives[0];
                // Yarn that he spins himself he need not lay in: enough for the week, and for the next. What spoils within days is made for the week alone, and for guests on the day.
                let ahead = match ctx.kit.place(good).is_some_and(|h| ctx.kit.goods[h].fresh) { true if service => 1.0, true => LAY_IN_FRESH, false => STEPS_AHEAD };
                let wanted = s.per * gives * runs * ahead;
                runs = (wanted - self.has(ctx, store, good)).max(0.0) / gives;
            }
            let there = s.takes.iter().map(|&(good, much)| if much > 0.0 { self.has(ctx, store, good) * 0.98 / much } else { f64::MAX }).fold(f64::MAX, f64::min);
            // Nor does anybody dig longer in a heap than there is something in it.
            let lies = s.digs.as_ref().and_then(|d| Some(ctx.look.land.beds.get(d.bed)?.left[d.class.min(2) as usize])).map_or(f64::MAX, |left| left.to_f64() / s.tonnes.max(1e-12));
            let can = runs.min(left / s.hours).min(there).min(lies);
            if n == 0 { (plan.held_up, plan.lacks) = held_up(|good| self.has(ctx, store, good), s, runs, can, there); }
            if can > 0.0 && can.is_finite() {
                left -= can * s.hours;
                plan.runs[n] = can;
                if !service { plan.hours += can * s.hours; }
            }
            // The steps before it work towards the same number of finished things.
            runs = if n == 0 { runs.max(lot / self.run_hours) } else { sells };
        }
        plan
    }
}

/// A week's work at one bench, in the hours that it has.
fn work(ctx: &Ctx, town: &Town, g: &Group, b: &mut Bench, store: StoreId, tag: u32, tray: &mut Tray) {
    // For the same first lot by which it was given its hours: counted anew from those hours, it would be a quarter of a quarter,
    // and what lies there finished would come off it twice.
    let plan = b.plan(ctx, store, b.week, b.lot);
    // Stuff is bought for a first lot also when nothing can be done this week: whoever has no yarn has to buy some before he can
    // weave again.
    let worth = evenings(ctx, town, g, b.pays(ctx, town));
    b.lot = f64::max(b.first_lot(ctx, town, g, b.week, 1.0), b.first_lot(ctx, town, g, b.meant, worth));
    if b.steps.is_empty() || served(ctx, b.steps[0].gives[0].0) { return; }
    // But what lies there finished is a first lot already.
    let main = b.steps[0].gives[0];
    let lies = b.outs.iter().find(|o| o.good == main.0).map_or(0.0, |o| o.stock.to_f64()) / main.1 * b.run_hours;
    // And whoever sells more than he can lay on the shelf buys for all that he would make of it in his hours, as every shop does. By what he made
    // last week alone the weaver who had yarn for two days bought yarn for two days: three in four hours at the needle stood still for want of
    // linen of which some lay unsold in the same town, no shelf was ever full, and so every step from the fleece to the coat went on asking more.
    b.lot = (b.lot - lies).max(b.short_of(0.0).min(b.meant * worth / b.run_hours.max(1e-9)) * b.run_hours).max(0.0);
    b.in_a_run = b.stuff(ctx, town);
    (b.held_up, b.lacks) = (plan.held_up, plan.lacks);
    does(ctx, g.id, b, store, plan.runs, tag, tray);
}

/// So many runs of each step.
fn does(ctx: &Ctx, who: GroupId, b: &mut Bench, store: StoreId, runs: [f64; STEPS_OF_ONE as usize], tag: u32, tray: &mut Tray) {
    for (at, runs) in runs.into_iter().enumerate().take(b.steps.len()).filter(|x| x.1 > 0.0) { run(ctx, who, store, b, at, runs, tag, tray); }
}

pub(crate) const WEEKS_WANTED: f64 = 3.0;

/// Of so many runs that were meant, the part that was not made, and what lacked if it was stuff.
fn held_up(has: impl Fn(GoodId) -> f64, s: &Step, runs: f64, can: f64, there: f64) -> (f32, Option<GoodId>) {
    let short = if runs > 0.0 { (1.0 - can / runs).clamp(0.0, 1.0) } else { 0.0 };
    let first = s.takes.iter().filter(|t| t.1 > 0.0).min_by(|a, b| (has(a.0) / a.1).total_cmp(&(has(b.0) / b.1))).map(|t| t.0);
    (short as f32, first.filter(|_| short > 0.0 && there <= can))
}

#[allow(clippy::too_many_arguments)]
fn run(ctx: &Ctx, who: GroupId, store: StoreId, b: &mut Bench, at: usize, runs: f64, tag: u32, tray: &mut Tray) {
    let times = |list: &[(GoodId, f64)]| list.iter().map(|&(g, n)| (g, Amount::from_f64(n * runs))).filter(|x| x.1.is_some()).collect::<Vec<_>>();
    let (s, tag) = (&mut b.steps[at], tag + at as u32);
    s.pending = runs;
    if let Some(dig) = &s.digs {
        // First the ground has to give it. What is found is brought home tomorrow.
        let mut tonnes = [Amount::NONE; 3];
        tonnes[dig.class.min(2) as usize] = Amount::from_f64(s.tonnes * runs);
        tray.ground(Party::Group(who), tag, land::GroundAct::Dig { bed: dig.bed, tonnes });
        return;
    }
    tray.book(Party::Group(who), tag, BookAct::Run { store, takes: times(&s.takes), gives: times(&s.gives), why: Why::Made, rest: books::Rest::Usual });
    wears(&ctx.look, ctx.kit, who, store, b, at, runs, tray);
}

/// What wears at the work is used up when it is done, each thing by itself and as far as any of it lies there for that (treaty 39). In one
/// run with the yarn it held up the loom: the family drank the milk in the morning, and the linen that was to be bleached in
/// what was left of it was not woven.
#[allow(clippy::too_many_arguments)]
pub(crate) fn wears(look: &Look, kit: &Kit, who: GroupId, store: StoreId, b: &Bench, at: usize, runs: f64, tray: &mut Tray) {
    for &(good, much) in &b.steps[at].wears {
        let much = Amount::from_f64((much * runs).min(b.of_it(kit, good, look.books.has(store, good).to_f64())));
        if much.is_some() { tray.book(Party::Group(who), TAG_USE, BookAct::Run { store, takes: vec![(good, much)], gives: Vec::new(), why: Why::Made, rest: books::Rest::Usual }); }
    }
}

/// What somebody has dug comes home by itself, whatever is left in the house. What it was heated with is burnt beside it.
pub(crate) fn burns(who: GroupId, store: StoreId, s: &Step, runs: f64, tray: &mut Tray) {
    for &(good, much) in &s.takes {
        let much = Amount::from_f64(much * runs);
        if much.is_some() { tray.book(Party::Group(who), TAG_USE, BookAct::Run { store, takes: vec![(good, much)], gives: Vec::new(), why: Why::Burnt, rest: books::Rest::Usual }); }
    }
}

/// Hours a week that nobody pays for and the house does not take, nor the ground or the roof that they are putting up.
pub(crate) fn spare_hours(g: &Group) -> f64 {
    let free = g.free();
    ((g.between_meals() + free[0] + free[1] - g.sums.roofs.raises) as f64 - g.on_ground().iter().sum::<f64>()).max(0.0) * DAYS_AT_WORK
}

/// A service is made while the buyer waits, so it is made on its market day.
pub(crate) fn served(ctx: &Ctx, good: GoodId) -> bool { gone_by_morning(ctx.look.facts, good) }
fn gone_by_morning(all: &facts::Catalogue, good: GoodId) -> bool { all.goods[good].spoils_a_day > 0.5 }

/// Whoever has nothing to do looks round for work at home about once a month, whether he has no bench or sits at one at which
/// nothing is done; and those at work a few times a year. They do not all go: those of a group who hear of something better take as many along as there is
/// a living in it for, and no more than a part of the bench at a time.
fn look_round(ctx: &Ctx, town: &Town, g: &mut Group) {
    let spare = spare_hours(g);
    let free = spare - g.sums.benches.iter().map(|b| b.busy()).sum::<f64>();
    if free > 1.0 && free > 0.02 * spare && ctx.luck(g.key, "work at home").happens(1.0 / 4.0) {
        // Half of the idle, or all of them if they are few.
        choose(ctx, town, g, None, if free > 0.1 * spare { free * 0.5 } else { free });
    }
    let every = ctx.given(&BENCH_WEEKS);
    let goes = ctx.given(&LEAVE_A_BENCH);
    for n in 0..g.sums.benches.len() {
        if g.sums.benches[n].steps.is_empty() || !ctx.luck(g.key, "other bench").nth(n as i64).happens(1.0 / every) { continue; }
        thinks_over(ctx, town, g, n);
        let b = &g.sums.benches[n];
        let hours = if b.seats < 0.1 * spare { b.seats } else { b.seats * goes };
        choose(ctx, town, g, Some(n), hours);
    }
    // As many live benches as somebody can keep an eye on. The one that brings least is given up.
    loop {
        let live = g.sums.benches.iter().filter(|b| !b.steps.is_empty()).count() as f64;
        if limit::hold("people: benches of a group", live, 0.0, BENCHES as f64) >= live { break; }
        let brings = |n: &usize| g.sums.benches[*n].brought + g.sums.benches[*n].hopes;
        let Some(least) = (0..g.sums.benches.len()).filter(|n| !g.sums.benches[*n].steps.is_empty()).min_by(|a, b| brings(a).total_cmp(&brings(b))) else { break };
        // The stuff that lay there goes to market, like that of any bench that nobody sits at.
        close(ctx, town, g, least);
    }
}

/// Whether they go on making for a bench what they made for it, and buying what they bought. Who spun for her own needle because there was no yarn
/// buys it when it comes to market, if an hour then brings her clearly more; and she whose cloth has not come for months takes up the wheel.
fn thinks_over(ctx: &Ctx, town: &Town, g: &mut Group, n: usize) {
    let b = &g.sums.benches[n];
    let recipe = b.steps[0].recipe;
    let Some(craft) = town.crafts.iter().find(|c| c.recipe == recipe) else { return };
    let Some(new) = set_up(ctx, town, g, recipe) else { return };
    let ways = |b: &Bench| b.steps.iter().map(|s| s.recipe).collect::<Vec<_>>();
    if ways(&new) == ways(b) || new.pays(ctx, town) * craft.had <= b.expects().max(rest(town.times.rest, g)) * (1.0 + ctx.given(&BEARS)) { return; }
    let b = &mut g.sums.benches[n];
    let had = b.lies_there();
    (b.steps, b.needs, b.lays, b.run_hours, b.in_a_run) = (new.steps, new.needs, new.lays, new.run_hours, new.in_a_run);
    // What they have bought so far of something that they make from now on is stuff for them still, and so is what they have made of something that they buy.
    let uses = b.lies_there();
    let over = b.for_work.extract_if(.., |x| !uses.contains(&x.0)).collect();
    sells_off(ctx, town, g, n, had, over);
}

/// What those who have so many `hours` a week would do best with them, among what somebody here sells already; or,
/// rarely, something nobody here has made yet. They come from the bench `from`, or sat idle.
fn choose(ctx: &Ctx, town: &Town, g: &mut Group, from: Option<usize>, hours: f64) {
    if hours < 1.0 { return; }
    let floor = f64::max(rest(town.times.rest, g), 0.0);
    let luck = ctx.luck(g.key, "what to make").nth(16 * (from.map_or(0, |n| n as i64 + 1)));
    let mut trial = false;
    let mut found: Option<RecipeId> = None;
    // What the hours where they sit now bring, by all that there are, and by those that find work.
    let now = from.map(|n| { let b = &g.sums.benches[n]; (b.expects(), b.an_hour()) });
    // What he makes already he need not guess at: he knows what an hour brings that is meant for it, and how much of what the prices promise that
    // is. Of another way to the same thing he has learnt as much: who knits coats knows how many of them are sold, and not what an hour with the needle would bring.
    let makes = |recipe: RecipeId| { let main = ctx.look.facts.recipes[recipe].main(); g.sums.benches.iter().find(|b| b.steps.first().is_some_and(|s| s.gives[0].0 == main)) };
    let learnt = |recipe: RecipeId, an_hour: f64| makes(recipe).map_or(an_hour, |b| {
        an_hour.min(if b.steps[0].recipe == recipe { b.expects() } else { an_hour * b.expects() / b.pays(ctx, town).max(1e-12) })
    });
    let ours = |trade: Option<TradeId>| g.kind.trade.is_some() && trade == g.kind.trade;
    let try_one = |only_ours: bool, luck: Chance| {
        let comes = |u: &Untried| if (!only_ours || ours(u.trade)) && hours_of(ctx, g, u.recipe).is_some() && makes(u.recipe).is_none() { u.likely } else { 0.0 };
        let likely: Vec<f64> = town.untried.iter().map(comes).collect();
        luck.pick(&likely).map(|n| town.untried[n].recipe)
    };
    // Whoever has learnt a trade, finds no place in it and could not live by anything it
    // makes that is sold here, makes something of that trade that nobody sells yet. What
    // was begun lately is given its time first.
    let begun = from.is_some_and(|n| g.sums.benches[n].means > 0.5 * g.sums.benches[n].seats);
    let no_place = g.free()[0] > 0.5 * g.sums.able.own && !town.crafts.iter().any(|c| ours(c.trade) && c.brings(hours) > floor);
    if no_place && !begun {
        found = try_one(true, luck.nth(2));
    }
    // Others now and then for the sake of it; and always where nothing is made for sale yet.
    if found.is_none() && (town.crafts.is_empty() || luck.nth(1).happens(ctx.given(&TRIES))) {
        found = try_one(false, luck.nth(4));
    }
    trial |= found.is_some();
    // Of what more hours are asked for than anybody gives to it he hears who has hours that bring him less: the neighbours
    // come and ask whether she would teach their children. So he holds it against what those hours have
    // really brought him, and not against the best that he might hope for beside others who make the
    // same, and takes the first that pays him better. By what pays best alone everybody in a country without
    // coats would sew, and nobody teach, or dip candles. And he hears of each the oftener the more hours of it are lacking: when
    // all were heard alike, and only what more people went without than had it, a town short of five thousand hours of sewing a week went to forge
    // the three spades that it lacked, and never heard of the coats.
    if found.is_none() {
        let now = now.map_or(0.0, |n| n.0) * (1.0 + ctx.given(&BEARS));
        let loud = |c: &Craft| -> f64 {
            let r = &ctx.look.facts.recipes[c.recipe];
            let lacks = c.wanted - c.offered;
            if lacks <= 0.0 || r.knows.iter().any(|i| !cost::has_thought_of(&ctx.look, town.id, *i, ctx.look.chance.who(g.key))) { return 0.0; }
            let Some(theirs) = hours_of(ctx, g, c.recipe) else { return 0.0 };
            let slow = theirs / r.hours.iter().map(|h| h.hours).sum::<f64>();
            let an_hour = learnt(c.recipe, c.an_hour / slow);
            if an_hour > floor && an_hour * (lacks * slow / hours).min(1.0) > now { lacks } else { 0.0 }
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
            let Some(slow) = hours_of(ctx, g, c.recipe) else { continue };
            let an_hour = learnt(c.recipe, c.an_hour * r.hours.iter().map(|h| h.hours).sum::<f64>() / slow);
            if an_hour > floor {
                // What it takes away from others who offer the same is no gain to be had for
                // long, so everybody reckons with their own hours beside those.
                good.push((c.recipe, an_hour, c.brings(hours) / c.an_hour));
            }
        }
        let best = good.iter().map(|x| x.1 * x.2).fold(0.0, f64::max);
        // Whoever sits idle, and could not live by anything that is made here already, hears what
        // people ask for in vain and makes that. So a chain begins at its far end, with somebody who
        // wants a spade, and is followed back to the iron and the ore.
        let feeds = now.is_some_and(|n| n.0 > floor);
        if best <= floor && !feeds {
            let in_vain: Vec<f64> = town.untried.iter().map(|u| if u.asked && hours_of(ctx, g, u.recipe).is_some() && makes(u.recipe).is_none() { 1.0 } else { 0.0 }).collect();
            found = luck.nth(5).pick(&in_vain).map(|n| town.untried[n].recipe);
            trial = found.is_some();
        }
        // Staying at what one does is worth something: the wheel stands there already.
        // It is weighed by all the hours there are to spare, like the others: a bench that
        // sells a little very dearly leaves most hands idle.
        let bears = 1.0 + ctx.given(&BEARS);
        if best > floor && now.is_none_or(|(brings, _)| best > brings * bears) {
            let weights: Vec<f64> = good.iter().map(|x| crate::shelf::cube(x.1 * x.2 / best)).collect();
            found = luck.nth(3).pick(&weights).map(|n| good[n].0);
        } else if found.is_none() && (feeds || now.is_some_and(|(_, brings)| brings > floor)) {
            return;
        }
    }
    let new = found.and_then(|r| set_up(ctx, town, g, r));
    if new.is_none() && now.is_none() { return; }
    // They leave where they sat. Whatever is left there from before is still to be sold, and brings nothing to those who have gone.
    if let Some(n) = from {
        let b = &mut g.sums.benches[n];
        let part = (hours / b.seats.max(1e-9)).min(1.0);
        for x in [&mut b.seats, &mut b.hours, &mut b.means, &mut b.hopes, &mut b.brought, &mut b.sat] { *x *= 1.0 - part; }
        if part > 0.99 { close(ctx, town, g, n); }
    }
    let Some(mut new) = new else { return };
    let (recipe, main) = (new.steps[0].recipe, new.steps[0].gives[0].0);
    // They mean to work, and hope that it will bring what they took it up for: as much of it as is wanted here beside what others offer.
    let sells = town.crafts.iter().find(|c| c.recipe == recipe).map_or(1.0, |c| c.brings(hours) / c.an_hour);
    let hopes = hours * f64::max(new.pays(ctx, town) * sells, floor);
    if let Some(b) = g.sums.benches.iter_mut().find(|b| b.steps.first().is_some_and(|s| s.recipe == recipe)) {
        (b.seats, b.means, b.hopes) = (b.seats + hours, b.means + hours, b.hopes + hopes);
        return;
    }
    (new.seats, new.means, new.hopes, new.trial) = (hours, hours, hopes, trial);
    // Whoever makes the same another way from now on sells what is there of it.
    for b in &mut g.sums.benches {
        for n in &mut new.outs {
            if let Some(at) = b.outs.iter().position(|o| o.good == n.good && (n.good == main || b.steps.is_empty())) {
                let o = if b.steps.is_empty() { b.outs.swap_remove(at) } else { b.outs[at] };
                (n.pace, n.ask) = (if b.steps.is_empty() { o.pace } else { 0.0 }, o.ask);
                if b.steps.is_empty() { n.stock = o.stock; }
            }
        }
    }
    g.sums.benches.push(new);
}

/// The last of them have left a bench, or it cannot go on. What lies there is still to be sold, and stuff that was laid in for it and
/// is of no use now, neither at another bench nor in the house.
fn close(ctx: &Ctx, town: &Town, g: &mut Group, n: usize) {
    let b = &mut g.sums.benches[n];
    let (had, over) = (b.lies_there(), std::mem::take(&mut b.for_work));
    (b.steps, b.needs, b.lays) = (Vec::new(), Vec::new(), Vec::new());
    b.outs.retain(|o| o.stock.is_some());
    sells_off(ctx, town, g, n, had, over);
}

/// Offers what lies there of these for sale that is of no use to anybody in the house. Of what is `over` another bench has what it takes too, and the family the rest.
fn sells_off(ctx: &Ctx, town: &Town, g: &mut Group, n: usize, goods: Vec<GoodId>, over: Vec<(GoodId, f64)>) {
    for (good, much) in over { if let Some(b) = g.sums.benches.iter_mut().find(|b| b.works_up(good)) { b.lays_by(good, much); } }
    let Some(store) = g.store else { return };
    for good in goods {
        let there = ctx.look.books.has(store, good);
        if there.is_some() && ctx.kit.place(good).is_none() && g.sums.benches.iter().all(|b| b.needs.iter().all(|n| n.0 != good) && b.outs.iter().all(|o| o.good != good) && b.steps.iter().all(|s| s.gives.iter().all(|g| g.0 != good)))
            && let Some(price) = price_of(ctx, town.id, good)
        {
            g.sums.benches[n].outs.push(Made { good, stock: there, ready: Amount::NONE, ask: Price::from_f64(price), floor: 0.0, pace: 0.0, sold: Amount::NONE });
        }
    }
}

/// A bench at which a group has sat for as long as anybody remembers, so many hours a week, and
/// what lies beside it: stuff until the next market day, and what was made and is not sold yet.
pub(crate) fn as_ever(ctx: &Ctx, town: &Town, g: &Group, recipe: RecipeId, hours: f64) -> Option<(Bench, Vec<(GoodId, Amount)>)> {
    let mut b = set_up(ctx, town, g, recipe)?;
    let runs = hours / b.run_hours.max(1e-9);
    (b.seats, b.hours, b.week, b.full, b.meant, b.sat) = (hours, hours, hours, hours, hours, hours);
    b.brought = runs * (b.steps[0].gives.iter().map(|&(good, n)| n * price_of(ctx, town.id, good).unwrap_or(0.0)).sum::<f64>() - b.stuff(ctx, town)).max(0.0);
    // What was done and worked up last week.
    (b.spent, b.used) = (hours, runs * b.stuff(ctx, town));
    // Stuff is bought on its market day and a week of it is worked up on their own day. So as much lies there as after
    // whichever of the two came last: if everybody had just been to market, nobody would buy any in the first week,
    // and the spinners would have sold nothing. With what was made it is the other way round.
    let been_to_market = |good: GoodId| !(1..days_to(ctx, g)).any(|n| Look { day: ctx.day + n, ..ctx.look }.meets(town.id, ctx.look.facts.ware(facts::Ware::Good(good))));
    let lays = |good: GoodId| b.needs.iter().zip(&b.lays).find(|x| x.0.0 == good).map_or(0.0, |x| x.1.lay as f64);
    let mut beside: Vec<(GoodId, Amount)> = b.needs.iter().map(|&(good, n)| (good, Amount::from_f64(n * runs * if been_to_market(good) { 1.0 } else { 0.0 } + n * runs * lays(good)))).filter(|x| x.1.is_some()).collect();
    for (o, (_, n)) in b.outs.iter_mut().zip(&b.steps[0].gives) {
        o.pace = n * runs;
        if served(ctx, o.good) { continue; }
        o.stock = Amount::from_f64(o.pace * if been_to_market(o.good) { WEEKS_WANTED } else { WEEKS_WANTED + 1.0 });
        if o.stock.is_some() { beside.push((o.good, o.stock)); }
    }
    Some((b, beside))
}

/// Days until a group next sits down over its own affairs, 1 to 7.
pub(crate) fn days_to(ctx: &Ctx, g: &Group) -> i32 { (1..=7).find(|n| (ctx.day.0 + n + (g.phase % 7) as i32).rem_euclid(7) == 0).unwrap_or(7) }

/// Plans a thing from what can be bought here, and whatever has to be made for it first.
fn set_up(ctx: &Ctx, town: &Town, g: &Group, recipe: RecipeId) -> Option<Bench> {
    // From the fleece to the coat, if that pays; and if it is too much for one table, from the cloth.
    planned(ctx, town, g, recipe, true).or_else(|| planned(ctx, town, g, recipe, false))
}

fn planned(ctx: &Ctx, town: &Town, g: &Group, recipe: RecipeId, makes_own: bool) -> Option<Bench> {
    let all = ctx.look.facts;
    let price = |good: GoodId| price_of(ctx, town.id, good);
    let asked = |good: GoodId| asked_in_vain(&ctx.look.board.wares[(town.id, all.ware(facts::Ware::Good(good)))]);
    let had = |good: GoodId| price(good).or_else(|| town.hand.get(good.index()).filter(|h| h.recipe.is_some()).map(|h| h.cost));
    let mut steps: Vec<Step> = Vec::new();
    let mut needs: Vec<(GoodId, f64)> = Vec::new();
    // To be planned: a recipe, and runs of it for one run of the first.
    let mut open: Vec<(RecipeId, f64)> = vec![(recipe, 1.0)];
    let mut stuff = 0.0;
    // What of its stuff whoever makes this makes himself, by what an hour of it brings here.
    let rung = town.crafts.iter().find(|c| c.recipe == recipe).map_or(0, |c| c.rung as usize);
    let own = |good: GoodId| town.own.get(good.index()).and_then(|o| o[rung]).filter(|_| makes_own);
    // A smith burns charcoal for his iron and for his tools, so one step is met by several ways, and each time all that goes into it is wanted once more.
    // Six steps cannot be met by more ways than this unless something is needed to make itself.
    const WAYS: usize = 32;
    let mut met = 0;
    while let Some((id, per)) = open.pop() {
        // A chain longer than this is a trade for several works and not for one table.
        if steps.len() >= 6 || met >= WAYS {
            return None;
        }
        met += 1;
        let r = &all.recipes[id];
        let mut takes: Vec<(GoodId, f64)> = r.takes.clone();
        if r.heat_mj > 0.0 {
            takes.push(fuel_for(ctx, id, &had)?.0);
        }
        takes.sort_by_key(|t| t.0);
        takes.dedup_by(|a, b| if a.0 == b.0 { b.1 += a.1; true } else { false });
        for (n, &(good, much)) in takes.iter().chain(&r.wears).enumerate() {
            // What wears is bought, or made do without until somebody has one to sell: then he asks for it like anybody who began later.
            let wears = n >= takes.len();
            if let Some(p) = price(good).or(wears.then_some(0.0)).filter(|_| wears || own(good).is_none()) {
                stuff += p * much * per;
                match needs.iter_mut().find(|n| n.0 == good) {
                    Some(n) => n.1 += much * per,
                    None => needs.push((good, much * per)),
                }
            } else {
                let way = own(good).or(town.hand.get(good.index())?.recipe)?;
                open.push((way, much * per / all.recipes[way].makes[0].1));
            }
        }
        let digs = town.digs.iter().find(|d| d.recipe == id).copied();
        // Without a place for it nobody digs.
        if r.digs.is_some() && digs.is_none() { return None; }
        stuff += per * digs.map_or(0.0, |d| dues(&ctx.look, &d, r.makes[0].1, price(r.main())));
        if let Some(s) = steps.iter_mut().find(|s| s.recipe == id) {
            s.per += per;
            continue;
        }
        let an_hour = common_hour(ctx, town) * ctx.given(&HOME_HOUR);
        // What a villager digs for his own bench never leaves the village.
        let at_home = g.means.inside as f64;
        let hours = hours_of(ctx, g, id)? + digs.map_or(0.0, |d| carting(&d, if id == recipe { d.sent } else { at_home }, an_hour));
        steps.push(Step { recipe: id, per, hours: hours.max(1e-9), takes, wears: r.wears.clone(), gives: r.makes.clone(), tonnes: r.makes[0].1 * all.goods[r.main()].weight_t, pending: 0.0, digs });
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
            let ask = fetches(ctx, town.id, good, asked(good)).unwrap_or(f64::max(floor, had(good).unwrap_or(0.0)));
            Made { good, stock: Amount::NONE, ready: Amount::NONE, ask: Price::from_f64(f64::max(ask, floor)), floor, pace: 0.0, sold: Amount::NONE }
        })
        .collect();
    let mut b = Bench { trade: whose(first), steps, lays: vec![Lays { weeks: 0.0, lay: 0.0 }; needs.len()], needs, for_work: Vec::new(), outs, seats: 0.0, hours: 0.0, week: 0.0, full: 0.0, meant: 0.0, means: 0.0, hopes: 0.0, lot: 0.0, run_hours, brought: 0.0, sat: 0.0, spent: 0.0, used: 0.0, took: Coin::NONE, in_a_run: stuff, trial: false, held_up: 0.0, lacks: None, goods: Worked::NONE };
    b.counts();
    // He begins with what others at such a bench have beside them.
    let over = b.loses(ctx, town, g, b.earns(ctx, town));
    let weeks: Vec<f64> = b.needs.iter().map(|&n| crate::stores::usual(ctx, town.id, g, n.0).map_or(0.0, |usual| keeps_beside(ctx, town, g, n, over, usual).weeks(1.0))).collect();
    for (l, w) in b.lays.iter_mut().zip(weeks) { *l = Lays { weeks: w as f32, lay: w as f32 }; }
    Some(b)
}

/// On its market day, what was made is offered. Services are made there and then.
pub(crate) fn sell(ctx: &Ctx, town: &Town, groups: &mut [Group], lying: &Lying, tray: &mut Tray) {
    let today = lying.today();
    for (n, g) in groups.iter_mut().enumerate() {
        let (Some(purse), Some(store)) = (g.purse, g.store) else { continue };
        if !lying.worked(n).meets(today) { continue; }
        let mut benches = std::mem::take(&mut g.sums.benches);
        for (n, b) in benches.iter_mut().enumerate().filter(|x| x.1.goods.meets(today)) { offer(ctx, town, g, b, (purse, store), TAG_MAKE + n as u32 * STEPS_OF_ONE, tray); }
        g.sums.benches = benches;
    }
}

/// What comes off one bench today.
fn offer(ctx: &Ctx, town: &Town, g: &Group, b: &mut Bench, (purse, store): (PurseId, StoreId), tag: u32, tray: &mut Tray) {
    for n in 0..b.outs.len() {
        let mut o = b.outs[n];
        let ware = ctx.look.facts.ware(facts::Ware::Good(o.good));
        if !town.shelf.meets_today(ctx, ware) { continue; }
        let mut amount = o.stock;
        if n == 0 && !b.steps.is_empty() && b.steps[0].gives[0].0 == o.good && served(ctx, o.good) {
            let gives = b.steps[0].gives[0].1;
            // In the hours that were kept free for it on Monday ([`Bench::plan`]). Those that nobody buys are lost.
            let much = b.week / b.run_hours * gives;
            // What she makes for it herself she makes this morning: the meat of a pig that was killed on Monday was bad when the guests came ([`books::Books::sour`]). What is dug for it
            // comes home tomorrow.
            let mut makes = b.plan(ctx, store, b.week, b.lot).runs;
            let made = |good: GoodId| b.steps.iter().zip(makes).skip(1).filter(|(s, _)| s.digs.is_none()).flat_map(|(s, runs)| s.gives.iter().filter(|g| g.0 == good).map(move |g| g.1 * runs)).sum::<f64>();
            let has = |good: GoodId| b.has(ctx, store, good) + made(good);
            let s = &b.steps[0];
            let there = s.takes.iter().map(|&(good, m)| if m > 0.0 { has(good) * 0.98 / m } else { f64::MAX }).fold(f64::MAX, f64::min);
            let runs = (much / gives).min(there);
            (b.held_up, b.lacks) = held_up(has, s, much / gives, runs, there);
            // And of what does not keep no more than for those who can be served: nobody kills a pig for guests for whom there is no beer.
            let few = b.plan(ctx, store, runs * b.run_hours, b.lot).runs;
            for ((makes, few), s) in makes.iter_mut().zip(few).zip(&b.steps) { if ctx.kit.place(s.gives[0].0).is_some_and(|h| ctx.kit.goods[h].fresh) { *makes = few; } }
            does(ctx, g.id, b, store, makes, tag, tray);
            // Nothing is left of the last market day. What is held ready today they hear when it is done ([`Bench::did`]).
            (o.stock, o.ready) = (Amount::NONE, Amount::NONE);
            b.outs[n] = o;
            if runs <= 0.0 || !runs.is_finite() { continue; }
            run(ctx, g.id, store, b, 0, runs, tag, tray);
            b.in_a_run = b.stuff(ctx, town);
            amount = Amount::from_f64(runs * gives);
        }
        if amount.is_some() && o.ask.0 > 0 {
            tray.ask(town.id, ware, Ask { who: g.party(), purse, store: Some(store), amount, least: o.ask, each: None, what: None });
        }
    }
}

/// So much was bought today for the benches of a group. If two of them take it, each has as large a part as it lacks.
pub(crate) fn lays_in(kit: &Kit, g: &mut Group, good: GoodId, bought: f64) {
    let lacks: Vec<f64> = g.sums.benches.iter().map(|b| if b.works_up(good) { b.lacks_of(kit, good).max(1e-9) } else { 0.0 }).collect();
    let all: f64 = lacks.iter().sum();
    for (b, lacks) in g.sums.benches.iter_mut().zip(lacks).filter(|x| x.1 > 0.0) { b.lays_by(good, bought * lacks / all); }
}

/// Stuff for the benches: enough for some weeks, for as much as leaves something for the work.
pub(crate) fn stuff(ctx: &Ctx, town: &Town, groups: &[Group], lying: &Lying, purses: &mut [Option<f64>], tray: &mut Tray) {
    let today = lying.today();
    for ((n, g), left) in groups.iter().enumerate().zip(purses) {
        let (Some(purse), Some(store)) = (g.purse, g.store) else { continue };
        if !lying.worked(n).meets(today) { continue; }
        // Stuff that two of them work up is parted between them. Few are, and each bench would be asked for all that the others need.
        let shared = g.shared();
        for b in g.sums.benches.iter().filter(|b| !b.steps.is_empty() && b.goods.meets(today)) { stuff_for(ctx, town, g, &shared, b, (purse, store), |good| lying.has(n, good), left, tray); }
    }
}

#[allow(clippy::too_many_arguments)]
fn stuff_for(ctx: &Ctx, town: &Town, g: &Group, shared: &crate::group::Worked, b: &Bench, (purse, store): (PurseId, StoreId), lies: impl Fn(GoodId) -> f64, left: &mut Option<f64>, tray: &mut Tray) {
    let meets = |good: GoodId| town.shelf.meets_today(ctx, ctx.look.facts.ware(facts::Ware::Good(good)));
    if !b.needs.iter().any(|n| meets(n.0)) { return; }
    // What the bench cannot pay for today it may have on trust. Bread comes first, so its coin stays in the purse as long
    // as somebody trusts it. Whoever has neither coin nor trust need not reckon what he would take.
    let trusted = g.holds.trust.a_month.is_some() && g.holds.trust.slate > 0;
    let left = left.get_or_insert_with(|| ctx.look.books.can_pay(purse).to_f64());
    if !trusted && *left <= g.holds.bound as f64 { return; }
    let runs = b.runs_a_week();
    // What a run brings, less all the stuff in it and the hours at what they are worth for
    // rest: so much dearer than now any one thing in it may be, and no more. Without that
    // end the stuff and the thing would chase each other up without anybody gaining by it.
    let earns = b.earns(ctx, town);
    let (over, loses) = (b.leaves_over(town, g, earns), b.loses(ctx, town, g, earns));
    for &(good, per) in &b.needs {
        if !meets(good) { continue; }
        let ware = ctx.look.facts.ware(facts::Ware::Good(good));
        // What nobody has ever sold here he asks for all the same, for what it would cost, or nobody would hear that looms are wanted.
        let Some(price) = costs_here(ctx, town.id, good).or_else(|| would_cost(ctx, town.id, good)) else { continue };
        let fresh = ctx.kit.place(good).is_some_and(|h| ctx.kit.goods[h].fresh);
        // What the other benches have for themselves is not there for this one, and what the family has is not either.
        let others: f64 = if shared.has(good) && ctx.kit.place(good).is_none() { g.sums.benches.iter().filter(|o| o.goods.has(good) && !std::ptr::eq(*o, b)).map(|o| o.keeps_of(good)).sum() } else { 0.0 };
        let has = (b.of_it(ctx.kit, good, lies(good)) - others).max(0.0);
        let usual = crate::stores::usual(ctx, town.id, g, good).unwrap_or(price);
        let how = keeps_beside(ctx, town, g, (good, per), loses, usual);
        // For the week that comes at any price that leaves something, and beyond that at each price what it is worth to
        // have lying at that price.
        const TIMES: [f64; 4] = [1.7, 1.4, 1.19, 0.8];
        let wants = TIMES.map(|times| (per * runs * if fresh { LAY_IN_FRESH } else { 1.0 + how.weeks(price * times / 1.19 / usual) } - has).max(0.0));
        let want = wants[3];
        if want <= 0.0 { continue; }
        let free = (*left - g.holds.bound as f64).max(0.0);
        // What the benches have turned over, and of all else in the purse half at the most: the family eats first.
        let turns = free.min(g.holds.turns as f64);
        let dearest = (0..4).map(|n| wants[n] * price * TIMES[n]).fold(0.0, f64::max);
        let spend = f64::min(turns + (free - turns) * 0.5, dearest);
        if spend <= 0.0 && !trusted { continue; }
        *left -= f64::min(spend, wants[2] * price);
        let stair = crate::kit::haggles(g.phase, good.0, ctx.day);
        let most = price + over / per.max(1e-12);
        if most <= 0.0 { continue; }
        // Those at a bench are many, and not all of them go up as far as they could for the week's yarn.
        let week = (per * runs - has).clamp(0.0, want);
        let how = market::TO_WORK_UP | if trusted { market::TRUST_FIRST } else { market::NO_TRUST };
        let mut bid = |upto: &dyn Fn(usize) -> f64, spend: f64, days: i32| {
            let step = |n: usize| {
                let before = (0..n).map(upto).fold(0.0, f64::max);
                (Price::from_f64((price * TIMES[n] * stair).min(most)), Amount::from_f64((upto(n) - before).max(0.0)))
            };
            let steps = [step(0), step(1), step(2), step(3)];
            if steps.iter().any(|s| s.1.is_some()) && (spend > 0.0 || trusted) { tray.bid(town.id, ware, Bid { who: g.party(), purse, store: Some(store), steps, spend: Coin::from_f64(spend), days, pledge: None }); }
        };
        // The week that comes, and on a slip of its own what is to lie there beyond that.
        let first = spend.min(week * price * TIMES[2]);
        bid(&|n| week * [0.3, 0.6, 1.0, 1.0][n], first, how);
        bid(&|n| (wants[n] - week).max(0.0), spend - first, how | market::TO_KEEP);
    }
}

/// How a good stands with the benches of a town, for `iso-run wanted`: what stops them in a word, and the rest in a line. None
/// where hands at home have no way of making it at all.
pub(crate) fn at_home(ctx: &Ctx, town: &Town, good: GoodId) -> Option<(String, String)> {
    let all = ctx.look.facts;
    let ways: Vec<RecipeId> = ctx.kit.crafts.iter().chain(&ctx.kit.digs).copied().filter(|r| all.recipes[*r].main() == good && !all.recipes[*r].forbidden).collect();
    if ways.is_empty() { return None; }
    let known: Vec<RecipeId> = ways.iter().copied().filter(|r| all.recipes[*r].knows.iter().all(|i| ctx.look.board.knows(town.id, *i))).collect();
    let (mut seats, mut hours, mut held, mut stock) = (0.0, 0.0, 0.0, 0.0);
    let mut lacks: Vec<(GoodId, f64)> = Vec::new();
    for b in town.groups.iter().flat_map(|g| &g.sums.benches).filter(|b| b.steps.first().is_some_and(|s| s.gives[0].0 == good)) {
        (seats, hours, held) = (seats + b.seats, hours + b.hours, held + b.seats * b.held_up as f64);
        stock += b.outs.iter().find(|o| o.good == good).map_or(0.0, |o| o.stock.to_f64());
        if let Some(l) = b.lacks { match lacks.iter_mut().find(|x| x.0 == l) { Some(x) => x.1 += b.seats * b.held_up as f64, None => lacks.push((l, b.seats * b.held_up as f64)) } }
    }
    lacks.sort_by(|a, b| b.1.total_cmp(&a.1));
    let best = town.crafts.iter().filter(|c| known.contains(&c.recipe)).max_by(|a, b| a.an_hour.total_cmp(&b.an_hour));
    let hand = town.hand.get(good.index()).filter(|h| h.recipe.is_some());
    let untried = town.untried.iter().find(|u| known.contains(&u.recipe));
    let common = common_hour(ctx, town);
    let spare: f64 = town.groups.iter().map(|g| (spare_hours(g) - g.sums.benches.iter().map(|b| b.busy()).sum::<f64>()).max(0.0)).sum();
    let name = |g: GoodId| all.goods[g].name.as_str();
    let stops = if known.is_empty() { "not known".to_string() }
        else if hand.is_none() { let r = &all.recipes[known[0]]; format!("no stuff: {}", r.takes.iter().filter(|t| price_of(ctx, town.id, t.0).is_none() && town.hand.get(t.0.index()).is_none_or(|h| h.recipe.is_none())).map(|t| name(t.0)).collect::<Vec<_>>().join(", ")) }
        else if seats > 0.0 && held > 0.3 * seats { format!("no stuff: {}", lacks.first().map_or("hours", |l| name(l.0))) }
        else if best.is_none() && untried.is_none() { "does not pay an hour at all".to_string() }
        else if best.is_some_and(|c| c.an_hour < 0.3 * common) { "pays too little an hour".to_string() }
        else if seats <= 0.0 { "nobody sits down to it".to_string() }
        else { "is made".to_string() };
    let says = format!(
        "{:.0} hours a week meant for it, {:.0} worked, {:.0} held up{}; {:.2} lie there; an hour brings {:.4} beside {:.4} for hire; wanted {:.0} hours a week, offered {:.0}, in vain {:.0}; by hand from the ground up it costs {:.4}; {:.0} hours a week are spare in the town",
        seats, hours, held, lacks.first().map_or(String::new(), |l| format!(" for want of {}", name(l.0))), stock, best.map_or(0.0, |c| c.an_hour), common, best.map_or(0.0, |c| c.wanted), best.map_or(0.0, |c| c.offered), best.map_or(0.0, |c| c.in_vain), hand.map_or(0.0, |h| h.cost), spare
    );
    Some((stops, says))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// He has split three measures of wood for his oven and bought two of flour for it, and the hundred of each beside them are the family's. He would have flour for five weeks lie there.
    #[test]
    fn a_bench_leaves_the_kitchen_its_own() {
        let (bread, wood, flour) = (GoodId(0), GoodId(1), GoodId(2));
        let step = |takes: Vec<(GoodId, f64)>, gives: GoodId| Step { recipe: RecipeId(0), per: 1.0, hours: 1.0, takes, wears: Vec::new(), gives: vec![(gives, 1.0)], tonnes: 1.0, pending: 0.0, digs: None };
        let steps = vec![step(vec![(wood, 1.0), (flour, 1.0)], bread), step(Vec::new(), wood)];
        let mut oven = Bench { steps, needs: vec![(flour, 1.0)], lays: vec![Lays { weeks: 4.0, lay: 4.0 }], hours: 10.0, run_hours: 1.0, ..Bench::default() };
        oven.lays_by(wood, 3.0);
        oven.lays_by(flour, 2.0);
        assert_eq!([wood, flour].map(|good| oven.holds(good, 103.0)), [3.0, 2.0]);
        assert_eq!(oven.keeps_of(flour), 50.0);
        oven.keeps_part(0.5);
        assert_eq!(oven.holds(wood, 103.0), 1.5);
        assert_eq!(oven.holds(wood, 1.0), 1.0);
    }
}
