//! Who would buy, and what a price would be once everything that is rising stands.
//!
//! This is what keeps five mills from being founded for one mill's worth of cloth, and
//! works from multiplying while people starve. Whoever thinks of founding something counts
//!
//! * what is bought now in the towns within reach, and what was lacking there;
//! * what the works there have lately been **able** to make, for as long as the price still
//!   pays them a run: an old mill with its plant paid for is a stubborn rival, and one that
//!   gets no wheat or cannot pay its hands is none;
//! * what is being built, for as much of it as will come within a year;
//!
//! and only then what is left for them. The same sum serves a founder, a works that thinks
//! of growing, and one that thinks of making for itself what it buys.
//!
//! **Of the other towns he knows what has been heard where he stands** (design page 22): what a thing fetched there when
//! the news left, and none of the mills that were begun since. So one shortage may be answered
//! in several towns at once, and the more often the slower news is.
//!
//! # What only works together
//!
//! Nobody buys a telephone where there is no line, and nobody a line without a telephone. If each
//! half waited to see the other sold, neither would ever begin. So whoever thinks of one half has
//! the other in the same sum. The rule is one for all of them, and knows none by name:
//!
//! 1. **The whole has a worth.** Homes say what they would give for a thing with everything it
//!    runs on, by the year, and how many of them (`Board::wishes`, written by `people`). What a
//!    works would give for power by another way is reckoned here from what its power costs it.
//! 2. **Each part takes of it what it costs;** what is left is what the missing part could fetch.
//!    A station can ask for current what the light of candles costs less the lamp.
//! 3. **If two parts are missing, one founder does both,** as the first ones did: whoever lit the
//!    first streets made lamps as well. The second part goes on the same bill, as a step of the
//!    same works ([`Buyers::with`]). Three parts at once nobody dares: the wireless waits until
//!    there is current in the house.
//! 4. **How many have to join** comes of the sum: the plant has a least size and a crew, the
//!    dearer it asks the fewer homes come, and where no price brings enough of them nothing is
//!    founded. A larger or a richer town is first.
//! 5. **They come round one after another,** over some years ([`FILLS`]), and until then the
//!    plant earns less. That is waited for like the building of it.
//! 6. **It spreads by itself.** Once a thing is there its parts are bought and sold like any
//!    other, so the second founder needs only one half, and whatever else runs on the same wire
//!    finds the wire there.

use crate::Works;
use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::*;
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{Look, ProjectState, WISH_STEPS, WareLine};
use market::Habit;

/// A town where a good could be sold.
#[derive(Clone, Debug)]
pub struct Outlet {
    pub town: TownId,
    /// What it fetches there, and what it costs to bring a measure there.
    pub price: f64,
    pub way: f64,
    /// Measures a month that are used there now, and the price at which.
    pub wants: f64,
    pub at: f64,
    /// Where nobody sells it there are no more of those at any price.
    pub all: f64,
    /// Works there, and those on the way: pounds a run costs them for a measure, and
    /// measures a month they could make.
    pub makers: Vec<(f64, f64)>,
    /// Measures a month from kitchens, fields and far away.
    pub others: f64,
    /// What would be bought beside that: by those who go without today, from what it costs to make up to what the keenest of them would give, and by whoever cannot have it yet.
    pub wishes: Vec<Curve>,
}

impl Outlet {
    /// Measures a month that would be bought if one cost so much there.
    fn wanted(&self, there: f64, bends: f64) -> f64 {
        let now = if self.wants > 0.0 { self.wants * maths::pow(there / self.at.max(1e-9), -bends) } else { 0.0 };
        now.min(self.all) + self.wishes.iter().map(|c| c.at(there)).sum::<f64>()
    }
}

/// Prices, each lower than the one before, and how many measures a month would be bought at each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve(pub Vec<(f64, f64)>);

impl Curve {
    /// Measures a month at a price. Between two steps on a straight line; nothing above the first
    /// step, and below the last no more than there.
    pub fn at(&self, price: f64) -> f64 {
        let Some(n) = self.0.iter().position(|s| s.0 <= price) else { return self.0.last().map_or(0.0, |s| s.1) };
        if n == 0 { return if self.0[0].0 >= price { self.0[0].1 } else { 0.0 }; }
        let ((dear, few), (cheap, many)) = (self.0[n - 1], self.0[n]);
        maths::lerp(few, many, ((dear - price) / (dear - cheap).max(1e-12)).clamp(0.0, 1.0))
    }
    /// The step at which most coin comes in.
    fn best(&self) -> (f64, f64) { self.0.iter().copied().fold((0.0, 0.0), |best, s| if s.0 * s.1 > best.0 * best.1 { s } else { best }) }
    fn coin(&self) -> f64 { let (price, month) = self.best(); price * month }
}

/// One of the wholes that a good is a part of, as somebody sees it who thinks of making that good.
#[derive(Clone, Debug)]
struct Whole {
    /// What it is good for: a want of the homes, or none for power in the works.
    want: Option<WantId>,
    /// The thing that people would see of it: the lamp, the telephone, the motor.
    thing: GoodId,
    curve: Curve,
    /// Homes that would have it, where most coin comes in.
    homes: f64,
    /// A part that is not to be had either, and how many measures of it go with a measure of
    /// the good.
    lacks: Option<(GoodId, f64)>,
}

/// Every outlet that somebody in one town thinks of, their own first.
#[derive(Clone, Debug, Default)]
pub struct Buyers {
    pub outlets: Vec<Outlet>,
    /// Something that has to be made along with it, because nobody would have the one without the
    /// other, and how many measures of that for a measure of this.
    pub with: Option<(GoodId, f64)>,
    /// Months until those have come round who have never had it, on the mean.
    pub waits: f64,
    /// What most of them would have it for, and how many homes that is.
    pub for_the_sake: Option<(GoodId, f64)>,
    bends: f64,
    others_bend: f64,
    /// How many times as much they would give as they do, in the eyes of whoever looks. Nought: he sees them as they are.
    seen: f64,
}

impl Buyers {
    /// The same people as somebody sees them who thinks better of such things than the market does, or worse:
    /// they would give so many times as much (`judging::Temper::hopes_of`). What others make he sees as it is.
    pub fn hoped(mut self, times: f64) -> Buyers {
        self.seen = self.hopes() * times;
        for o in &mut self.outlets {
            o.price *= times;
            o.at *= times;
            for step in o.wishes.iter_mut().flat_map(|c| &mut c.0) { step.0 *= times; }
        }
        self
    }

    /// Everybody who buys at these outlets, for a trial without a board.
    pub fn of(givens: &Givens, outlets: Vec<Outlet>) -> Buyers { Buyers { outlets, bends: givens.get(&BENDS), others_bend: givens.get(&OTHERS_BEND), ..Buyers::default() } }

    /// Buyers who are not there yet, and who will come when it is to be had for less: so many measures a month in one town
    /// at a price. They come one after another, as to anything new.
    pub fn waits_for(&mut self, town: TownId, price: f64, way: f64, month: f64, givens: &Givens) {
        let coin: f64 = self.outlets.iter().map(|o| o.at * o.wants).sum();
        self.waits = givens.get(&FILLS) * 12.0 / 2.0 * price * month / (price * month + coin).max(1e-12);
        match self.outlets.iter_mut().find(|o| o.town == town) {
            Some(o) => {
                o.price = o.price.max(price);
                o.wishes.push(Curve(vec![(price, month)]));
            }
            None => self.outlets.push(Outlet { town, price, way, wants: 0.0, at: price, all: 0.0, makers: Vec::new(), others: 0.0, wishes: vec![Curve(vec![(price, month)])] }),
        }
    }
    pub fn hopes(&self) -> f64 { if self.seen > 0.0 { self.seen } else { 1.0 } }

    /// The best that is paid now, less the way there.
    pub fn best(&self) -> f64 {
        self.outlets.iter().filter(|o| o.wants > 0.0 || !o.wishes.is_empty()).map(|o| o.price - o.way).fold(0.0, f64::max)
    }

    /// The same as it really is, whatever the one who looks hopes.
    pub fn best_today(&self) -> f64 {
        self.outlets.iter().filter(|o| o.wants > 0.0 || !o.wishes.is_empty()).map(|o| o.price / self.hopes() - o.way).fold(0.0, f64::max)
    }

    /// Measures a month that nobody would bring to market if a measure cost so much here.
    pub fn room(&self, at: f64) -> f64 {
        let mut room = 0.0;
        for (n, o) in self.outlets.iter().enumerate() {
            if o.price <= 0.0 { continue; }
            let there = (at + o.way).max(1e-9);
            // Nobody sends goods where they cost more than what is there.
            if n > 0 && there >= o.price { continue; }
            let wants = o.wanted(there, self.bends);
            let others = o.others * maths::pow(there / o.price, self.others_bend);
            let makers: f64 = o
                .makers
                .iter()
                .map(|(cost, most)| if *cost <= 0.0 { *most } else { most * maths::ease(cost * 0.97, cost * 1.03, there) })
                .sum();
            let left = wants - others - makers;
            // What the makers at home have too much goes the same ways.
            room += if n == 0 { left } else { left.max(0.0) };
        }
        room
    }

    /// What a measure would still fetch here if so many more came each month. Never more
    /// than now: nobody counts on a price rising.
    pub fn left(&self, more: f64) -> f64 {
        let now = self.best();
        if now <= 0.0 || self.room(now) >= more { return now; }
        let (mut lo, mut hi) = (0.0, now);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if self.room(mid) >= more { lo = mid } else { hi = mid }
        }
        lo
    }
}

/// The towns a maker in one town thinks of, the nearest first, itself at the head.
pub fn reach(look: &Look, town: TownId) -> Vec<TownId> {
    let mut near: Vec<(f64, TownId)> = look
        .board
        .routes
        .get(town)
        .map(|r| {
            r.loads
                .iter()
                .filter(|(id, _)| *id != town && look.board.towns.get(*id).is_some_and(|t| t.gone.is_none()))
                .filter_map(|(id, way)| way.as_ref().map(|w| (w.tonne, id)))
                .collect()
        })
        .unwrap_or_default();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    near.truncate(look.given(&BUYERS_SEEN) as usize);
    std::iter::once(town).chain(near.into_iter().map(|n| n.1)).collect()
}

/// The towns in which a good made here can be bought, this one first. What is sent out to
/// everybody is heard everywhere, and what is used where it is made only here.
fn hears(look: &Look, towns: &[TownId], good: GoodId) -> Vec<TownId> {
    match look.facts.goods[good].travels {
        facts::Travels::Never => towns[..1].to_vec(),
        facts::Travels::Signal => std::iter::once(towns[0]).chain(look.board.towns_alive().map(|t| t.0).filter(|t| *t != towns[0])).collect(),
        _ => towns.to_vec(),
    }
}

/// Everybody who would buy a good made in the first of these towns. `but` is a works that
/// is not to be counted as a rival, since it is the one that asks.
///
/// Where it is not sold at all, those are counted who would have it for something that lacks
/// nothing else.
pub fn buyers(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], good: GoodId, but: Option<WorksId>) -> Buyers { buyers_with(all, look, mind, towns, good, but, None) }

fn buyers_with(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], good: GoodId, but: Option<WorksId>, with: Option<GoodId>) -> Buyers {
    let mut out = Buyers { outlets: Vec::with_capacity(towns.len()), bends: look.given(&BENDS), others_bend: look.given(&OTHERS_BEND), ..Buyers::default() };
    let home = towns[0];
    // Coin a month from those who have never had it, and from everybody else; what goes with it;
    // and for the sake of what, in how many homes.
    let (mut new_coin, mut coin, mut goes_with) = (0.0, 0.0, (0.0, 0.0));
    let mut sakes: Vec<(GoodId, f64, f64)> = Vec::new();
    for (n, town) in hears(look, towns, good).iter().enumerate() {
        let line = heard_line(look, home, *town, good);
        let lacking = lacking(look, &line, good);
        // What is paid these weeks, and not at the last stall of the last market: a mill stands for
        // thirty years.
        let going = market::Seen { last: line.going.or(line.price), ..line.seen() };
        let asked = match mind.expects(&going, None).map(Price::to_f64).filter(|p| *p > 0.0) {
            Some(p) if line.price.is_some() => p,
            // Nobody sells it, but somebody stood there and asked for it. Not all of them would give what the
            // keenest offered.
            _ if lacking > 0.0 => line.would_pay().unwrap_or(0.0),
            _ => 0.0,
        };
        let mut wishes: Vec<Curve> = Vec::new();
        // Where it is on the shelf nobody has to guess.
        if line.price.is_none() && line.next.is_none() {
            for w in wholes(all, look, mind, towns, *town, good, with) {
                let (at, month) = w.curve.best();
                let here = at * month;
                new_coin += here;
                if let Some((_, each)) = w.lacks { goes_with = (goes_with.0 + each * month, goes_with.1 + month); }
                match sakes.iter_mut().find(|s| s.0 == w.thing) {
                    Some(s) => (s.1, s.2) = (s.1 + here, s.2 + w.homes),
                    None => sakes.push((w.thing, here, w.homes)),
                }
                wishes.push(w.curve);
            }
        }
        let price = wishes.iter().filter_map(|c| c.0.first()).map(|s| s.0).fold(asked, f64::max);
        // Those who go without would buy at the price at which they were counted, and as many fewer above that as say so themselves
        // ([`WareLine::would_buy`]). Set beside the high price of a shortage it would count the same want twice.
        let (at, most) = (line.short_at.map(Price::to_f64), line.keenest());
        if lacking > 0.0 && let (Some(least), Some(most)) = (at.or(most), most.or(at)) {
            wishes.push(Curve(falls(least, most).map(|p| (p, lacking * line.would_buy(p))).to_vec()));
        }
        let way = if n == 0 { 0.0 } else { cost::carriage(look, home, *town, good).unwrap_or(f64::INFINITY) };
        let makers = makers(all, look, home, *town, good, but);
        if n > 0 && (price <= 0.0 || !way.is_finite() || way >= price) { continue; }
        let made: f64 = made_there(all, look, home, *town, good);
        let from_home = if n == 0 { 0.0 } else { sent(look, good, home, *town) };
        let used = (line.sold - line.went).to_f64().max(0.0);
        coin += asked * (used + lacking * line.would_buy(asked));
        let all = if line.price.is_some() { f64::INFINITY } else { used };
        out.outlets.push(Outlet { town: *town, price, way, wants: used, at: asked, all, makers, others: (used - made - from_home).max(0.0), wishes });
    }
    if new_coin > 0.0 { out.waits = look.given(&FILLS) * 12.0 / 2.0 * new_coin / (new_coin + coin); }
    out.for_the_sake = sakes.into_iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|s| (s.0, s.2));
    out.with = with.filter(|_| goes_with.1 > 0.0).map(|good| (good, goes_with.0 / goes_with.1));
    out
}

/// Everybody who would buy a good that nobody sells here yet, seen by somebody who thinks of being
/// the first: as it is, and with each of the things that would have to be made along with it.
pub fn first_buyers(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], good: GoodId) -> Vec<Buyers> {
    let mut beside: Vec<GoodId> = Vec::new();
    for town in hears(look, towns, good) {
        for w in all_wholes(all, look, mind, towns, town, good) {
            if let Some((lacks, _)) = w.lacks && !beside.contains(&lacks) { beside.push(lacks); }
        }
    }
    let ways = std::iter::once(None).chain(beside.into_iter().map(Some));
    ways.map(|with| buyers_with(all, look, mind, towns, good, None, with)).filter(|b| b.best() > 0.0).collect()
}

/// The wholes a founder counts on: those that lack nothing beside the good, and those that lack
/// what is to be made along with it. Of several things for one want homes have one or the other,
/// so only that is counted for which most would be paid.
fn wholes(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], town: TownId, good: GoodId, with: Option<GoodId>) -> Vec<Whole> {
    let mut out: Vec<Whole> = Vec::new();
    for w in all_wholes(all, look, mind, towns, town, good) {
        if w.lacks.is_some_and(|l| Some(l.0) != with) { continue; }
        match out.iter_mut().find(|o| o.want == w.want) {
            Some(o) => if w.curve.coin() > o.curve.coin() { *o = w },
            None => out.push(w),
        }
    }
    out
}

/// What a part of a whole costs, and whether somebody would have to begin making it first.
fn part_costs(all: &Works, look: &Look, towns: &[TownId], town: TownId, good: GoodId) -> Option<(f64, bool)> {
    let line = heard_line(look, towns[0], town, good);
    if let Some(p) = line.price.and(line.going).or(line.price).or(line.next) { return Some((p.to_f64(), false)); }
    let each = cost::to_have(look, town, good)?;
    // Kitchens and yards make it as soon as somebody asks.
    let by_hand = || look.facts.find.made_by[good].iter().any(|r| { let r = &look.facts.recipes[*r]; r.at_home && r.main() == good && r.digs.is_none() && known(look, town, &r.knows) });
    // What is sold in this founder's own towns could be brought to that one.
    let near = [town];
    let there = to_be_had(look, &near, good) || (look.facts.goods[good].travels != facts::Travels::Never && to_be_had(look, towns, good));
    Some((each, !(there || is_coming(all, look, &near, good) || by_hand())))
}

/// Every whole in a town that a good is a part of, and what is left for the good when the other
/// parts are paid. Those of which more than one other part is missing nobody thinks of.
fn all_wholes(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], town: TownId, good: GoodId) -> Vec<Whole> {
    let facts = look.facts;
    let (waiting, horizon, fills) = (look.given(&WAITING), look.given(&HORIZON), look.given(&FILLS).max(0.1));
    let mut out = Vec::new();
    for wish in look.board.wishes(town) {
        let g = &facts.goods[wish.good];
        if wish.good != good && !g.uses.iter().any(|u| u.0 == good) && !g.needs_at_home.contains(&good) { continue; }
        // Each part with what a home pays for it in a year, in times of its price, and how many
        // measures of it are made and sold for that: what lasts is bought once and wears.
        let lasting = |g: &facts::Good, n: f64| (n * (1.0 / g.lasts_years + waiting), n * (1.0 / g.lasts_years + 1.0 / horizon));
        let itself = if g.lasts_years > 0.0 { lasting(g, 1.0) } else { (1.0, 1.0) };
        let opener = |step: &board::WishStep, o: GoodId| lasting(&facts.goods[o], step.homes as f64 / (step.many as f64).max(1e-12));
        let mut missing: Option<GoodId> = None;
        let mut costs: Vec<(GoodId, f64)> = Vec::new();
        let others = std::iter::once(wish.good).chain(g.uses.iter().map(|u| u.0)).chain(g.needs_at_home.iter().copied()).filter(|p| *p != good);
        let seen = others.map(|p| {
            let (each, lacks) = part_costs(all, look, towns, town, p)?;
            costs.push((p, each));
            if lacks && missing.replace(p).is_some() { None } else { Some(()) }
        });
        if seen.collect::<Option<Vec<()>>>().is_none() { continue; }
        let price_of = |p: GoodId| costs.iter().find(|c| c.0 == p).map_or(0.0, |c| c.1);
        let takes = |step: &board::WishStep, p: GoodId| -> (f64, f64) {
            if p == wish.good { return itself; }
            match g.uses.iter().find(|u| u.0 == p) { Some(u) => (u.1, u.1), None => opener(step, p) }
        };
        let mut curve = Curve::default();
        let mut best = (0.0, 0.0);
        for step in wish.steps.iter().filter(|s| s.many > 0.0) {
            let rest: f64 = costs.iter().map(|(p, _)| takes(step, *p).0 * price_of(*p)).sum();
            let (share, flow) = takes(step, good);
            let left = (step.pounds as f64 - rest) / share.max(1e-12);
            if left <= 0.0 { break; }
            let month = step.many as f64 * flow / 12.0;
            // Nobody buys less of it because it is cheaper.
            let month = curve.0.last().map_or(month, |l| f64::max(l.1, month));
            if left * month > best.0 { best = (left * month, step.homes as f64); }
            curve.0.push((left, month));
        }
        if curve.0.is_empty() { continue; }
        // The part that is missing too has to be made for everybody who joins in the first years,
        // and not only for what wears out.
        let lacks = missing.map(|p| {
            let step = &wish.steps[WISH_STEPS / 2];
            let lasts = |g: &facts::Good, n: f64| n * (1.0 / g.lasts_years + 1.0 / fills);
            let its = if p == wish.good && g.lasts_years > 0.0 {
                lasts(g, 1.0)
            } else if g.needs_at_home.contains(&p) {
                lasts(&facts.goods[p], step.homes as f64 / (step.many as f64).max(1e-12))
            } else {
                takes(step, p).1
            };
            (p, its / takes(step, good).1.max(1e-12))
        });
        out.push(Whole { want: Some(wish.want), thing: wish.good, curve, homes: best.1, lacks });
    }
    out.extend(power_wholes(all, look, mind, towns, town, good));
    out
}

/// Kilowatt hours a month at the shaft that the works of a town turn by something else than water
/// or a wire. Those by the river would not change.
fn shafts(all: &Works, look: &Look, town: TownId) -> f64 {
    let lines = all.works_in(town).iter().flat_map(|w| &all.works[*w].lines);
    let turned = lines.filter(|l| l.cold.is_none() && !matches!(l.sum.power, board::Power::Water | board::Power::Wire));
    turned.map(|l| look.facts.recipes[l.recipe].power_kwh * l.wished.max(l.runs)).sum::<f64>() * WEEKS_IN_MONTH
}

/// What the works of a town would give for a fuel that nobody sells there yet, where their fires could burn it: as much as the heat costs
/// them now. Nobody lays a grate for what is not to be had (`cost::run`), so nobody asks for it either, and whoever thinks of the
/// first gas works or the first oil well has to see for himself whose chimneys smoke. In pounds for a measure, and measures a month at
/// that or less.
fn fire_curve(all: &Works, look: &Look, town: TownId, good: GoodId) -> Curve {
    let facts = look.facts;
    let Some(mj) = facts.goods[good].burns.as_ref().map(|b| b.mj).filter(|mj| *mj > 0.0 && facts.goods[good].travels != facts::Travels::Wire) else { return Curve::default() };
    let lines = all.works_in(town).iter().flat_map(|w| &all.works[*w].lines).filter(|l| l.cold.is_none());
    let mut would: Vec<(f64, f64)> = lines
        .filter_map(|l| {
            let now = l.fuel.filter(|f| *f != good && facts.recipes[l.recipe].fuels.contains(&good))?;
            let heat = of(&l.sum.takes, now) * facts.goods[now].burns.as_ref()?.mj;
            let each = of(&l.sum.at, now) / facts.goods[now].burns.as_ref()?.mj;
            // Nobody has his grate torn out to pay the same.
            let gives = each * mj * (1.0 - look.given(&EITHER_WAY));
            let month = l.wished.max(l.runs) * WEEKS_IN_MONTH * heat / mj;
            (gives > 0.0 && month > 0.0).then_some((gives, month))
        })
        .collect();
    would.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
    let mut sum = 0.0;
    let mut steps: Vec<(f64, f64)> = Vec::new();
    for (gives, month) in would {
        sum += month;
        match steps.last_mut().filter(|s| s.0 <= gives) { Some(s) => s.1 = sum, None => steps.push((gives, sum)) }
    }
    Curve(steps)
}

/// The motor and the current that turns it, as one whole, for the works of a town: what they would
/// give for either is what their power costs them now, less the other. And so with an engine and its oil, as long as nobody
/// sells that here. Under a boiler anything burns, and whoever would have one asks for coal by himself.
fn power_wholes(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], town: TownId, good: GoodId) -> Vec<Whole> {
    let facts = look.facts;
    let is_current = |g: GoodId| facts.goods[g].travels == facts::Travels::Wire;
    let mut out = Vec::new();
    let heat = fire_curve(all, look, town, good);
    if !heat.0.is_empty() { out.push(Whole { want: None, thing: good, curve: heat, homes: 0.0, lacks: None }); }
    for (engine, turns) in facts.goods.iter().filter_map(|(id, g)| Some((id, g.turns.as_ref().filter(|t| t.by != facts::TurnsBy::Beast && t.uses > 0.0 && t.kw > 0.0)?))) {
        let by_wire = turns.by == facts::TurnsBy::Wire;
        let feeds = |g: GoodId| if by_wire { is_current(g) } else { turns.feed.contains(&g) };
        let feed = if feeds(good) {
            good
        } else if engine == good {
            // Of several oils the one that would cost least.
            let cheapest = |list: &mut dyn Iterator<Item = GoodId>| list.filter_map(|g| Some((cost::to_have(look, town, g)?, g))).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.1);
            match if by_wire { facts.goods.ids().find(|g| is_current(*g)) } else { cheapest(&mut turns.feed.iter().copied()) } { Some(g) => g, None => continue }
        } else {
            continue;
        };
        let kwh = shafts(all, look, town);
        let Some((_, now)) = cost::power(look, town, false, 0.0, mind.patience).filter(|_| kwh > 0.0) else { continue };
        // For a kilowatt hour: the part of an engine that it wears out, and the waiting for it;
        // and the current, in megawatt hours.
        let (life, year) = (turns.life_hours.max(1.0) * turns.kw, turns.year_hours.max(1.0) * turns.kw);
        // Measures of the feed for a kilowatt hour: megawatt hours, or tonnes of oil by what is in them.
        let holds = if by_wire { 1000.0 } else { facts.goods[feed].burns.as_ref().map_or(0.0, |b| b.mj) / 3.6 };
        if holds <= 0.0 { continue; }
        let (wear, waits, burns) = ((1.0 + turns.upkeep_share) / life, mind.patience / year, 1.0 / turns.uses / holds);
        let minding = facts.trades.iter().find(|t| t.1.usual_for.contains(&facts::Task::Tending)).map_or(0.0, |(t, _)| turns.minding * cost::wage(look, town, t) / turns.kw);
        let other = if good == engine { feed } else { engine };
        let Some((each, lacks)) = part_costs(all, look, towns, town, other) else { continue };
        let fills = look.given(&FILLS).max(0.1);
        // As many as wear out, and those that have to be there first.
        let engines = wear + 1.0 / year / fills;
        let (share, rest, flow, its) = if good == engine { (wear + waits, burns * each, wear + 1.0 / year / look.given(&HORIZON), burns) } else { (burns, (wear + waits) * each, burns, engines) };
        let worth = (now - minding - rest) / share;
        if worth <= 0.0 { continue; }
        // They do not all pay the same for their power, nor all change in one year.
        let either = look.given(&EITHER_WAY);
        let month = kwh * flow;
        let curve = Curve([(1.0 + either, 0.2), (1.0, 0.5), (1.0 - either, 0.8), (1.0 - 2.0 * either, 1.0)].iter().map(|(p, n)| (worth * p, month * n)).collect());
        out.push(Whole { want: None, thing: engine, curve, homes: 0.0, lacks: lacks.then_some((other, its / flow)) });
    }
    out
}

/// What the people of a town dream of, in pounds a year that they would lay out for it: every thing
/// they wish for and do not have, and each part of what goes with it; and for the works what
/// they lay out for power. It only says what comes to mind first; what a part would fetch is
/// for the sum to say.
pub fn dreamt_of(all: &Works, look: &Look, mind: &Habit, town: TownId) -> Vec<(GoodId, f64)> {
    let facts = look.facts;
    let mut out: Vec<(GoodId, f64)> = Vec::new();
    for wish in look.board.wishes(town) {
        let coin = wish.steps.iter().map(|s| s.pounds as f64 * s.many as f64).fold(0.0, f64::max);
        let g = &facts.goods[wish.good];
        for part in std::iter::once(wish.good).chain(g.uses.iter().map(|u| u.0)).chain(g.needs_at_home.iter().copied()) { put(&mut out, part, coin); }
    }
    for m in look.board.would_have.get(town).into_iter().flatten() { put(&mut out, m.good, a_year_of(look, town, m) * m.pounds as f64); }
    let kwh = shafts(all, look, town) * 12.0;
    if let Some((_, each)) = cost::power(look, town, false, 0.0, mind.patience).filter(|_| kwh > 0.0) {
        let by_wire = facts.goods.iter().filter(|(_, g)| g.travels == facts::Travels::Wire || g.turns.as_ref().is_some_and(|t| t.by == facts::TurnsBy::Wire));
        for (id, _) in by_wire { put(&mut out, id, kwh * each); }
        for (_, g) in facts.goods.iter() { for feed in g.turns.iter().flat_map(|t| &t.feed) { if good_line(look, town, *feed).price.is_none() { put(&mut out, *feed, kwh * each); } } }
    }
    // And the heat under their pans, by whatever could give it that nobody sells here.
    for l in all.works_in(town).iter().flat_map(|w| &all.works[*w].lines).filter(|l| l.cold.is_none()) {
        let Some(now) = l.fuel else { continue };
        let coin = l.wished.max(l.runs) * WEEKS_IN_YEAR * of(&l.sum.takes, now) * of(&l.sum.at, now);
        if coin <= 0.0 { continue; }
        for g in facts.recipes[l.recipe].fuels.iter().filter(|g| **g != now && good_line(look, town, **g).price.is_none()) { put(&mut out, *g, coin); }
    }
    out
}

/// Is somebody building a works in one of these towns that will sell a good within the next years?
pub fn is_coming(all: &Works, look: &Look, towns: &[TownId], good: GoodId) -> bool {
    let makes = |r: RecipeId| look.facts.recipes[r].main() == good;
    towns.iter().any(|t| {
        let until = if *t == towns[0] { look.day } else { heard_until(look, towns[0], *t) };
        let comes = |c: &Coming| makes(c.recipe) && c.since <= until && !c.halted && c.project.is_none_or(|p| within_a_year(look, p) > 0.0);
        all.works_in(*t).iter().any(|w| all.works[*w].coming.iter().any(comes)) || all.others_rising.iter().any(|o| o.town == *t && o.since <= until && makes(o.recipe))
    })
}

/// Measures a month that another maker could sell, for years, because they were lacking, at the price at which the board counts them.
///
/// What is eaten or used up is wanted again every week. What lasts is wanted once: somebody
/// who waits for fifteen looms asks for the same fifteen every week, and an order that was
/// not filled is not added to the next (design page 10). So such a want is taken for one
/// order that is filled in the course of a year, and for the few that will wear out. And so is whatever is only to lie in a larder or a yard.
///
/// **Nobody builds for thirty years on words.** What was asked for in vain counts for no more than as much again as is bought here now, for a market can double, and whoever comes when it has can double it once more; and
/// where none is bought for one order. A bid costs nothing as long as nobody comes with any: a family that has never worked up iron asks for a week's worth to see what comes of it, ten merchants each ask for all that lacks
/// in the next town, and those who would work it up for these ask for coal. In a country of 1836 five sixths of all that founders laid out was for such wishes, for a works that was to make fifty times what its towns
/// had ever used, and half of all works had no orders.
pub fn lacking(look: &Look, line: &WareLine, good: GoodId) -> f64 {
    // What merchants would carry off is wanted in another town, and is counted there.
    let once = line.once_a_year(line.lacking_here());
    lasts(look, good).map_or_else(|| line.needed_for_years().min((line.sold - line.went).to_f64()).max(once), |years| once * (1.0 + 1.0 / years))
}

/// Four prices from the highest down to the least, each by the same ratio below the last.
fn falls(least: f64, most: f64) -> [f64; 4] { std::array::from_fn(|n| most.max(least) * maths::pow((least / most.max(least)).max(1e-9), n as f64 / 3.0)) }

/// How many years a good serves, if it is something that is bought once and kept: what a
/// home keeps, and what goes into walls, machines and carriages and into nothing else.
fn lasts(look: &Look, good: GoodId) -> Option<f64> {
    let g = &look.facts.goods[good];
    if g.lasts_years >= 1.0 { return Some(g.lasts_years); }
    let used_up = quick(g) || g.burns.is_some() || !g.serves.is_empty() || look.facts.find.used_by[good].iter().any(|r| of(&look.facts.recipes[*r].takes, good) > 0.0);
    (!used_up).then(|| look.given(&HORIZON))
}

/// Works in a town that make a good, and plants on their way, as far as anybody has heard of them `here`: what
/// a run costs them, and measures a month beyond what they use themselves.
fn makers(all: &Works, look: &Look, here: TownId, town: TownId, good: GoodId, but: Option<WorksId>) -> Vec<(f64, f64)> {
    let facts = look.facts;
    let mut out = Vec::new();
    let use_ = look.given(&USE);
    let until = if here == town { look.day } else { heard_until(look, here, town) };
    for id in all.makers_in(town, good) {
        if Some(*id) == but { continue; }
        let w = &all.works[*id];
        if w.founded > until { continue; }
        // What of it they need themselves. Looked up where somebody makes it: that is one works in fifty.
        let mut inside: Option<f64> = None;
        for l in &w.lines {
            let amount = of(&facts.recipes[l.recipe].makes, good);
            if amount <= 0.0 { continue; }
            // Not its size, but what its inputs, its hands and its coin have let it do of late.
            let most = l.most(facts) * amount * WEEKS_IN_MONTH * use_ * l.able * lit_again(look, w, l, until);
            let inside = inside.get_or_insert_with(|| w.shelf(good).map_or(0.0, |s| w.shelves[s].need) * WEEKS_IN_MONTH);
            let own = inside.min(most);
            *inside -= own;
            // Whoever makes it beside something else makes it whatever it fetches, but no
            // more of it than of the other.
            let main = l.main(facts) == good;
            let could = if main { most - own } else { l.runs * amount * WEEKS_IN_MONTH };
            // A plant that stands cold is lit again a little later than another stops.
            let cost = if !main { 0.0 } else { l.sum.each * if l.cold.is_some_and(|d| d <= until) { look.given(&LIGHT_AGAIN) } else { 1.0 } };
            if could > 0.0 { out.push((cost, could)); }
        }
        for c in w.coming.iter().filter(|c| c.since <= until) {
            let r = &facts.recipes[c.recipe];
            let comes = match c.project {
                Some(p) => within_a_year(look, p),
                // Still on paper: as long as it takes to build, from the day it was thought of.
                None => {
                    let b = &facts.builds[c.build];
                    let left = b.months * facts::Grows::Edge.at(c.size) * DAYS_IN_YEAR as f64 / 12.0 - (look.day - c.since) as f64;
                    in_a_year(left)
                }
            };
            out.push((0.0, of(&r.makes, good) * r.runs_a_year * c.size / 12.0 * use_ * comes));
        }
    }
    for o in all.others_rising.iter().filter(|o| o.town == town && o.since <= until) {
        let r = &facts.recipes[o.recipe];
        out.push((0.0, of(&r.makes, good) * r.runs_a_year * o.size / 12.0 * use_));
    }
    out.retain(|m| m.1 > 0.0);
    out
}

/// How much of a rival a cold plant still is. Its owner may light it any year, but the hands
/// have gone and the coin with them, and every year it is less likely. One that the player
/// has closed is none.
fn lit_again(look: &Look, w: &Workplace, l: &Line, until: Day) -> f64 {
    // Nor is one that the law has stopped.
    if !may_run(look, w.town, l.recipe) { return 0.0; }
    // Of one that has gone cold since the news left, elsewhere they still think that it is at work.
    match l.cold.filter(|d| *d <= until) {
        None => 1.0,
        Some(_) if w.shut => 0.0,
        Some(since) => (1.0 - look.day.years_since(since) / look.given(&RUIN_YEARS).max(1.0)).clamp(0.0, 1.0),
    }
}

/// Which part of a building will come within a year, as far as anybody can see. One that has
/// stopped brings nothing until it goes on.
pub fn within_a_year(look: &Look, project: ProjectId) -> f64 {
    match look.board.projects.get(project) {
        Some(p) if matches!(p.state, ProjectState::Waiting | ProjectState::Rising) => in_a_year((p.ready - look.day) as f64),
        Some(p) if p.state == ProjectState::Finished => 1.0,
        _ => 0.0,
    }
}

/// Of something that will be ready in so many days, the part that is done within a year.
fn in_a_year(days: f64) -> f64 { (DAYS_IN_YEAR as f64 / days.max(1.0)).min(1.0) }

/// Measures a month that the works of a town really make of a good, as far as anybody has heard of them `here`.
fn made_there(all: &Works, look: &Look, here: TownId, town: TownId, good: GoodId) -> f64 {
    let until = if here == town { look.day } else { heard_until(look, here, town) };
    all.makers_in(town, good)
        .iter()
        .map(|id| &all.works[*id])
        .filter(|w| w.founded <= until)
        .map(|w| {
            let makes = w.makes_a_week(good, look.facts);
            if makes <= 0.0 { return 0.0; }
            let need = w.shelf(good).map_or(0.0, |s| w.shelves[s].need);
            (makes - need).max(0.0)
        })
        .sum::<f64>()
        * WEEKS_IN_MONTH
}

/// Measures a month that go from one town to another now.
fn sent(look: &Look, good: GoodId, from: TownId, to: TownId) -> f64 {
    let flows = &look.board.flows;
    let at = flows.partition_point(|f| (f.good, f.from, f.to) < (good, from, to));
    flows.get(at).filter(|f| f.good == good && f.from == from && f.to == to).map_or(0.0, |f| f.a_month.to_f64())
}

/// Is a good to be had by somebody who works here: for sale in the town, or in one that
/// merchants would fetch it from? Current that is sold in the next town is of no use without a
/// wire between the two.
pub fn to_be_had(look: &Look, towns: &[TownId], good: GoodId) -> bool {
    let led = matches!(look.facts.goods[good].travels, facts::Travels::Wire | facts::Travels::Pipe);
    hears(look, towns, good).iter().enumerate().any(|(n, t)| {
        let w = heard_line(look, towns[0], *t, good);
        (w.price.is_some() || w.offered.is_some() || (n == 0 && w.stored.is_some())) && (n == 0 || !led || cost::carriage(look, *t, towns[0], good).is_some())
    })
}

/// Is as much of a good sold in a year in one of these towns, or in all of them together, as somebody would want who works in the first? What
/// is only to be had by the cartload has a price for a cartload.
pub fn is_enough(look: &Look, towns: &[TownId], good: GoodId, a_year: f64) -> bool {
    hears(look, towns, good).iter().map(|t| heard_line(look, towns[0], *t, good).sold.to_f64()).sum::<f64>() * 12.0 >= a_year
}

/// What a good that nobody sells yet might fetch as something that goes into other things, and how
/// much of it in a month: what a run could pay for it that would use it.
///
/// Nobody can ask buyers about something they have never seen. A founder looks at what works do now
/// without it, and supposes that a small part of them will try it (design page 10, "How a new good
/// begins"). What homes would give for it they say themselves (`Board::wishes`).
fn goes_into(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], good: GoodId, deep: u8) -> Option<(f64, f64)> {
    let facts = look.facts;
    let town = towns[0];
    let share = look.given(&NEW_SHARE);
    let mut best: Option<(f64, f64)> = None;
    let mut better = |price: f64, month: f64| {
        if price > 0.0 && month > 0.0 && best.is_none_or(|b| price * month > b.0 * b.1) { best = Some((price, month)); }
    };
    // A dozen things that it goes into, one after another by name. Of each way of making them that
    // is written with this and without that only the first that can be reckoned.
    let mut told: Option<&str> = None;
    let mut reckoned = 0;
    for recipe in &facts.find.used_by[good] {
        let r = &facts.recipes[*recipe];
        let way = facts::load::plain_name(&r.name);
        if told == Some(way) { continue; }
        if reckoned >= 12 { break; }
        let Some(_) = plant_for(look, town, *recipe) else { continue };
        let amount = of(&r.takes, good);
        if amount <= 0.0 { continue; }
        let main = r.main();
        let (price, month) = match expects(look, mind, town, main, None) {
            Some(p) => (p, towns.iter().map(|t| heard_line(look, town, *t, main).sold.to_f64()).sum::<f64>() * share),
            None => match instead_of(all, look, mind, towns, main, deep) {
                Some(x) => x,
                None => continue,
            },
        };
        let Some(run) = run_of(look, town, *recipe, 1.0, r.runs_a_year, None, None, mind.patience, 0.0, false) else { continue };
        (told, reckoned) = (Some(way), reckoned + 1);
        let own = cost::to_have(look, town, good).unwrap_or(0.0) * amount;
        let could = (price * r.makes[0].1 - (run.whole - own)) / amount;
        better(could, month * amount / r.makes[0].1);
    }
    best
}

/// What a good that nobody sells yet might fetch, and how much of it in a month: in the homes, or
/// as something that goes into other things.
fn instead_of(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], good: GoodId, deep: u8) -> Option<(f64, f64)> {
    let homes = wholes(all, look, mind, towns, towns[0], good, None).into_iter().map(|w| w.curve.best()).fold((0.0, 0.0), |a: (f64, f64), b| if b.0 * b.1 > a.0 * a.1 { b } else { a });
    let works = if deep > 0 { goes_into(all, look, mind, towns, good, deep - 1) } else { None };
    std::iter::once(homes).chain(works).filter(|x| x.0 * x.1 > 0.0).max_by(|a, b| (a.0 * a.1).total_cmp(&(b.0 * b.1)))
}

/// Buyers of a good that nobody here sells yet, for somebody who thinks of being the first: homes
/// and works that would have it, each with what else they would need; or else the works that could
/// use it in what they make.
pub fn who_would(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], good: GoodId) -> Vec<Buyers> {
    let mut out = first_buyers(all, look, mind, towns, good);
    if let Some((price, month)) = goes_into(all, look, mind, towns, good, 1) { out.push(new_buyers(look, towns[0], price, month)); }
    out.extend(takes_work(look, towns, good));
    out
}

/// How many of a machine those who would have it would buy in a year, for whoever is the first to
/// sell it. They have not seen one yet, and come to it one after another (`cost::share_after`); so he
/// counts on those of the first years, and on what has been asked for in vain.
fn a_year_of(look: &Look, town: TownId, m: &board::WouldHave) -> f64 {
    let facts = look.facts;
    let idea = facts.helpers.iter().filter(|h| h.good == m.good && known(look, town, &h.knows)).filter_map(|h| cost::newest(facts, &h.knows)).next();
    let Some(idea) = idea else { return 0.0 };
    let years = look.given(&FILLS).max(1.0);
    m.many as f64 * cost::share_after(look.givens, cost::usual_pace(look, Some(town), &facts.ideas[idea].branch), years) / years
}

/// Works and farms that would have a machine which takes work from hands, in every town within
/// reach (`Board::would_have`).
fn takes_work(look: &Look, towns: &[TownId], good: GoodId) -> Option<Buyers> {
    let mut out = Buyers { bends: look.given(&BENDS), others_bend: look.given(&OTHERS_BEND), ..Buyers::default() };
    for (n, t) in towns.iter().enumerate() {
        let lines = || look.board.would_have.get(*t).into_iter().flatten().filter(|m| m.good == good && m.many > 0.0);
        let many: f64 = lines().map(|m| m.many as f64).sum();
        if many <= 0.0 { continue; }
        let price = lines().map(|m| m.many as f64 * m.pounds as f64).sum::<f64>() / many;
        let way = if n == 0 { 0.0 } else { let Some(way) = cost::carriage(look, towns[0], *t, good) else { continue }; way };
        let month = lines().map(|m| a_year_of(look, *t, m)).sum::<f64>() / 12.0 + { let l = heard_line(look, towns[0], *t, good); lacking(look, &l, good) * l.would_buy(price) };
        if price > way && month > 0.0 { out.outlets.push(Outlet { town: *t, price, way, wants: month, at: price, all: f64::INFINITY, makers: Vec::new(), others: 0.0, wishes: Vec::new() }); }
    }
    (!out.outlets.is_empty()).then_some(out)
}

/// Buyers by a guess of one's own: so many measures a month at a price.
pub fn new_buyers(look: &Look, town: TownId, price: f64, month: f64) -> Buyers {
    Buyers {
        outlets: vec![Outlet { town, price, way: 0.0, wants: month, at: price, all: f64::INFINITY, makers: Vec::new(), others: 0.0, wishes: Vec::new() }],
        bends: look.given(&BENDS),
        others_bend: look.given(&OTHERS_BEND),
        ..Buyers::default()
    }
}
