//! Heat by the cheapest fuel that is hot enough, and power by whatever turns a wheel here
//! at the least cost.
//!
//! What turns wheels stands among the goods in the facts, each with what it gives at the
//! shaft and what it asks for that (`facts::Turns`). So a new engine is one more entry, and
//! a better boiler is a better engine that somebody who knows how can make. Nothing here
//! knows any of them by name. Bare hands are no good, and stand in front of the list.
//!
//! An engine is bought whole. A forge that wants two kilowatts for an hour a day pays for
//! an engine of fifteen that stands still, and so it keeps its bellows boy, while the mill
//! next door has long had steam. Nothing else has to say how large a works must be before
//! steam pays.
//!
//! The wind blows for a part of the hours, and nobody can say for which. So sails give a part of what a mill with a crew needs, like a stream that is too
//! small, and whatever comes next turns the wheels on a calm day. Or everything waits for the wind, and those who stand there are paid for the
//! calm as well: a miller with one man beside two pairs of stones does that, and a hall of spinners cannot. Which of the two it is follows from how many hands
//! wait for a kilowatt hour, and is said of no way of making by name.
//!
//! Raising a load is power like any other: so many kilowatt hours by its weight, its height
//! and the pull of the planet. A windlass, a horse gin, a wheel or an engine does it,
//! whichever is cheapest there.

use crate::Hired;
use crate::packed::burning;
use crate::sum::{NEVER, Sum};
use crate::town::{Reckon, Shelf};
use base::*;
use board::Power;
use facts::{Catalogue, HAND_KW, Task, Turns, TurnsBy};

/// Megajoules in a kilowatt hour.
pub(crate) const MJ_KWH: f64 = 3.6;

/// Something that turns wheels, as the facts have it.
#[derive(Clone, Debug)]
pub(crate) struct Mover {
    pub by: Power,
    /// The engine, a good. None for bare hands.
    pub good: Option<GoodId>,
    /// At the shaft.
    kw: f64,
    /// Hours until it is worn out, and hours in a year that it can turn.
    life: f64,
    year: f64,
    /// Of the hours of a year, day and night, those in which there is something to turn it whether anybody would like it or not: the wind.
    /// 1 for whatever can be set going.
    blows: f64,
    /// It has a beam and no wheel, and lifts the water out of a pit day and night.
    only_pumps: bool,
    /// Hours of hands for each of its own.
    minding: f64,
    /// Repairs over its life, beside its price.
    upkeep: f64,
    /// Share of what it is fed that reaches the shaft. Nought for what is not fed by the
    /// hour: water, wind, and a beast, which eats whether it works or not.
    uses: f64,
    /// What it can be fed with, and the megajoules in a measure.
    fuels: Vec<(GoodId, f64)>,
    /// What it eats in a year.
    eats: Vec<(GoodId, f64)>,
}

/// Bare hands first, and behind them every good that turns, in the order of the goods.
pub(crate) fn movers(all: &Catalogue, givens: &Givens) -> Vec<Mover> {
    let hands = Mover {
        by: Power::Hands,
        good: None,
        kw: givens.get(&HAND_KW).max(1e-3),
        life: 1.0,
        year: 1.0,
        blows: 1.0,
        only_pumps: false,
        minding: 0.0,
        upkeep: 0.0,
        uses: 0.0,
        fuels: Vec::new(),
        eats: Vec::new(),
    };
    let engines = all.goods.iter().filter_map(|(id, good)| Some((id, good, good.turns.as_ref()?)));
    let engines = engines.filter(|(_, _, t)| t.kw > 0.0).map(|(id, good, t)| Mover {
        by: match t.by {
            TurnsBy::Beast => Power::Horses,
            TurnsBy::Water => Power::Water,
            TurnsBy::Wind => Power::Wind,
            TurnsBy::Steam => Power::Steam,
            TurnsBy::Engine => Power::Engine,
            TurnsBy::Wire => Power::Wire,
        },
        good: Some(id),
        kw: t.kw,
        life: t.life_hours.max(1.0),
        year: t.year_hours.max(1.0),
        blows: if t.by == TurnsBy::Wind { (t.year_hours / (24.0 * calendar::DAYS_IN_YEAR as f64)).clamp(0.01, 1.0) } else { 1.0 },
        only_pumps: t.only_pumps,
        minding: t.minding.max(0.0),
        upkeep: t.upkeep_share.max(0.0),
        uses: t.uses.max(0.0),
        fuels: fuels(all, t),
        eats: if t.by == TurnsBy::Beast && t.uses <= 0.0 { good.uses.clone() } else { Vec::new() },
    });
    std::iter::once(hands).chain(engines).collect()
}

/// What something that turns can be fed with. Where none is named, a wire brings current, and
/// under a boiler anything burns.
fn fuels(all: &Catalogue, t: &Turns) -> Vec<(GoodId, f64)> {
    if t.uses <= 0.0 {
        return Vec::new();
    }
    let current = |g: &GoodId| all.goods.get(*g).is_some_and(facts::Good::is_current);
    if t.by == TurnsBy::Wire {
        let named: Vec<GoodId> = if t.feed.is_empty() { all.goods.ids().collect() } else { t.feed.clone() };
        // A megawatt hour is what it is, whether or not anybody would burn it.
        return named.into_iter().filter(current).map(|g| (g, MJ_KWH * 1000.0)).collect();
    }
    if t.feed.is_empty() { burning(all, all.goods.ids().filter(|g| !current(g))) } else { burning(all, t.feed.iter().copied()) }
}

/// One mover at work: what a kilowatt hour of it costs, and what it takes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Turning {
    pub mover: usize,
    pub cost: Sum,
    /// Measures of the fuel burnt for a kilowatt hour.
    pub burns: Option<(GoodId, f64)>,
    /// Hours of its year in which it is wanted for each kilowatt hour that it gives: more than it turns itself where it has to be large enough for all the
    /// wheels in the hours in which it does. So many of them have to stand there, whole ([`Engine`]).
    pub stands: f64,
    /// How many of them there are for each kilowatt hour that they give in a year, whole ones. A beast among them eats all the year, however few of its hours are wanted.
    many: f64,
    /// What it costs beside the others for whoever has it already, and has to choose what to go on with: the price of what stands there is spent.
    pub again: f64,
}

/// What turns the wheels in one place. A stream or the wind may give a part and something else the
/// rest.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wheels {
    pub by: Power,
    /// For a kilowatt hour.
    pub cost: Sum,
    pub first: (Turning, f64),
    pub second: Option<(Turning, f64)>,
    /// How many times their work the hands are there who stand by it: 1 where the wheels turn when they are wanted. Their pay for the calm is not in
    /// `cost`, and whoever adds up a run puts it in ([`crate::run`]).
    pub waits: f64,
    /// Sails and nothing else, for whoever would have the calm as well: what they cost, and what `waits` would be then.
    pub calm: Option<(Turning, f64)>,
}

/// An engine of a run, for whoever has to buy it whole.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Engine {
    pub good: GoodId,
    /// Hours of its working year that a run takes up. In a year of so many hours ([`crate::year_hours`]) so many of them have to stand there.
    pub hours: f64,
    /// How much of one a run wears out, repairs and all.
    pub wear: f64,
    /// Who would do the same at a crank.
    pub instead: TradeId,
    /// Of all that turns the wheels, the part that comes from it: with sails and horses each does its own hours, and where the one is lacking the other goes on.
    pub part: f64,
    /// It lifts the water of a pit, and something else does the rest.
    pub lifts: bool,
}

/// The cheapest of some fuels: which, what a megajoule costs, and how much of that is the
/// way it came.
pub(crate) fn fire<S: Shelf>(shelf: &S, fuels: &[(GoodId, f64)]) -> Option<(GoodId, f64, f64)> {
    let mut best: Option<(GoodId, f64, f64)> = None;
    for (good, mj) in fuels {
        let had = shelf.had(*good);
        let each = had.each / mj;
        if each < best.map_or(NEVER, |b| b.1) {
            best = Some((*good, each, had.way / mj));
        }
    }
    best
}

/// One mover, for so many kilowatt hours a year; endless hours mean that it is never idle. `part` is the part of the hours of work in which it is to give
/// them.
fn turning(by: &Reckon, number: usize, kwh: f64, part: f64) -> Option<Turning> {
    let packed = by.town.packed;
    let mover = &packed.movers[number];
    let kw = mover.kw;
    let mut cost = Sum::default();

    let Some(engine) = mover.good else {
        // Bare hands at a crank.
        let hauler = packed.usual[Task::Hauling as usize]?;
        cost.wages = by.town.wage(hauler) / kw;
        return Some(Turning { mover: number, cost, burns: None, stands: 0.0, many: 0.0, again: cost.total() });
    };
    let price = by.town.had(engine).each;
    if !price.is_finite() || by.lacks.contains(&engine) {
        return None;
    }
    // Hours that each engine turns in a year, and engines for each kilowatt hour. It turns while people are at work there, however long it could. But the water comes in
    // at night as well.
    let year = if mover.only_pumps { mover.year } else { by.town.year.min(mover.year / mover.blows) } * part;
    let (turns, engines) = if kwh.is_finite() {
        let hours = kwh / kw;
        let many = (hours / year - 1e-9).ceil().max(1.0);
        (hours / many, many / kwh)
    } else {
        (year, 1.0 / (year * kw))
    };
    cost.wear = price * (1.0 + mover.upkeep) / (mover.life * kw);
    cost.waiting = price * by.patience.waits(mover.life / turns.max(1e-6)) * engines;
    if mover.minding > 0.0 {
        let minder = packed.usual[Task::Tending as usize]?;
        cost.wages = mover.minding * by.town.wage(minder) / kw;
    }
    for (good, a_year) in &mover.eats {
        // It eats on Sundays too, and when there is nothing to turn.
        cost.fuel += a_year * by.town.had(*good).each * engines;
    }
    let mut burns = None;
    if mover.uses > 0.0 {
        let mj = MJ_KWH / mover.uses;
        // A motor only where current is sold today, and an engine only on what can be had ([`Town::can_burn`]). Without a wire it
        // turns nothing, and whoever counted on one would build a mill that stands still.
        let costs = |good: GoodId| if by.makes == Some(good) { NEVER } else if mover.by == Power::Wire { by.town.price(good).unwrap_or(NEVER) } else if by.town.can_burn(good) { by.town.had(good).each } else { NEVER };
        let (good, each, heat) =
            mover.fuels.iter().filter(|(g, _)| !by.lacks.contains(g)).map(|(g, heat)| (*g, costs(*g) / heat, *heat)).reduce(|best, one| if one.1 < best.1 { one } else { best })?;
        cost.fuel += mj * each;
        burns = Some((good, mj / heat));
    }
    let there = by.has.iter().find(|h| h.0 == engine).map_or(0.0, |h| h.1);
    let again = cost.total() - (cost.wear + cost.waiting) * there;
    cost.total().is_finite().then_some(Turning { mover: number, cost, burns, stands: by.town.year / (kw * year), many: engines, again })
}

/// What turns so many kilowatt hours a year at the least cost. `river_kw` is the fall and
/// flow at hand; what it cannot give comes from the next best. `pay` is what the hands get who stand by for a kilowatt hour, endless where nobody could
/// wait for the wind or nobody knows. None only in a world where
/// nobody can do any work.
pub(crate) fn wheels(by: &Reckon, kwh: f64, river_kw: f64, pay: f64) -> Option<Wheels> {
    let movers = &by.town.packed.movers;
    let best_of = |which: &dyn Fn(&Mover) -> bool, kwh: f64, part: &dyn Fn(&Mover) -> f64| {
        let mut best: Option<Turning> = None;
        for (number, mover) in movers.iter().enumerate().filter(|m| which(m.1)) {
            let Some(one) = turning(by, number, kwh, part(mover)) else { continue };
            if one.again < best.map_or(NEVER, |b| b.again) { best = Some(one); }
        }
        best
    };
    let whole = |_: &Mover| 1.0;
    let from_river = river_kw.max(0.0) * by.town.year;
    let steady = |m: &Mover| m.by != Power::Water && m.blows >= 1.0 && !m.only_pumps;
    let water = if from_river > 0.0 { best_of(&|m| m.by == Power::Water, kwh.min(from_river), &whole) } else { None };
    // Whatever can be set going, for a part of the hours in which it does all the work there is.
    let rest = |part: f64| best_of(&steady, kwh * part, &|_| part);
    let alone = |t: Turning| Wheels { by: movers[t.mover].by, cost: t.cost, first: (t, 1.0), second: None, waits: 1.0, calm: None };
    let both = |first: Turning, share: f64, other: Turning| {
        let mut cost = first.cost.times(share);
        cost += other.cost.times(1.0 - share);
        let by = if share >= 0.5 { movers[first.mover].by } else { movers[other.mover].by };
        Wheels { by, cost, first: (first, share), second: Some((other, 1.0 - share)), waits: 1.0, calm: None }
    };
    let again = |w: &Wheels| w.again(pay);
    // With the wind: the sails do what they can, and something else the rest; or everything waits for them.
    let blows = movers.iter().map(|m| m.blows).fold(1.0, f64::min);
    let sails = if blows < 1.0 { best_of(&|m| m.blows < 1.0, kwh * blows, &|m| m.blows) } else { None };
    let calm = if blows < 1.0 { best_of(&|m| m.blows < 1.0, kwh, &|m| m.blows) } else { None }.map(|t| (t, 1.0 / movers[t.mover].blows));
    let dry = [
        rest(1.0).map(alone),
        sails.and_then(|s| { let share = movers[s.mover].blows; Some(both(s, share, rest(1.0 - share)?)) }),
        calm.filter(|_| pay.is_finite()).map(|(t, waits)| Wheels { waits, ..alone(t) }),
    ];
    let dry = dry.into_iter().flatten().filter(|w| w.cost.total().is_finite()).reduce(|best, one| if again(&one) < again(&best) { one } else { best });
    let least = dry.as_ref().map_or(NEVER, |w| again(w));
    let done = match water.filter(|w| w.again < least) {
        None => dry,
        Some(water) => {
            // Somebody who only asks what power costs here has as much as the river gives.
            let share = if kwh.is_finite() { (from_river / kwh.max(1e-9)).min(1.0) } else { 1.0 };
            // What a small stream does not give nobody waits for, with half of the wheels turning.
            match if share < 1.0 { rest(1.0 - share) } else { None } { None => Some(alone(water)), Some(other) => Some(both(water, share, other)) }
        }
    };
    done.map(|w| Wheels { calm, ..w })
}

/// What lifts so many kilowatt hours of water a year out of a pit and can do nothing else, the cheapest of its kind.
pub(crate) fn pumps(by: &Reckon, kwh: f64) -> Option<Wheels> {
    let movers = &by.town.packed.movers;
    let known = movers.iter().enumerate().filter(|m| m.1.only_pumps).filter_map(|(n, _)| turning(by, n, kwh, 1.0));
    known.reduce(|best, one| if one.again < best.again { one } else { best }).map(|t| Wheels { by: movers[t.mover].by, cost: t.cost, first: (t, 1.0), second: None, waits: 1.0, calm: None })
}

/// One thing that turns a wheel or lifts water in a town, as it is never idle: pounds for a kilowatt hour and what they are for. For `iso-run wheels`.
#[derive(Clone, Copy, Debug)]
pub struct Turner { pub good: Option<GoodId>, pub by: Power, pub kwh: f64, pub engine: f64, pub fuel: f64, pub wages: f64, pub burns: Option<GoodId>, pub price: f64 }

/// All of them that can be had. Sails stand among them with what they cost for the hours in which there is wind.
pub(crate) fn turners(by: &Reckon) -> Vec<Turner> {
    let one = |(n, m): (usize, &Mover)| {
        let t = turning(by, n, f64::INFINITY, m.blows)?;
        Some(Turner { good: m.good, by: m.by, kwh: t.cost.total(), engine: t.cost.wear + t.cost.waiting, fuel: t.cost.fuel, wages: t.cost.wages, burns: t.burns.map(|b| b.0), price: m.good.map_or(0.0, |g| by.town.had(g).each) })
    };
    by.town.packed.movers.iter().enumerate().filter_map(one).collect()
}

/// What a kilowatt hour costs by bare hands: at a kitchen table nobody has an engine.
pub(crate) fn arms(by: &Reckon) -> Option<Sum> {
    turning(by, 0, f64::INFINITY, 1.0).map(|t| t.cost)
}

impl Wheels {
    /// A kilowatt hour for whoever has to choose, what is spent already left out and the pay of those who wait for the wind put in.
    pub fn again(&self, pay: f64) -> f64 {
        self.first.0.again * self.first.1 + self.second.map_or(0.0, |s| s.0.again * s.1) + if self.waits > 1.0 { pay * (self.waits - 1.0) } else { 0.0 }
    }

    /// For whoever has worked out no more than what power costs here by the hour, and has a crew of which so much pay goes with each kilowatt hour: a kilowatt hour for
    /// him, the pay for the calm in it if he is one of those who wait for the wind.
    pub fn for_a_crew(&self, pay: f64) -> Sum {
        let Some((sails, waits)) = self.calm else { return self.cost };
        let calm = Sum { wages: sails.cost.wages + pay * (waits - 1.0), ..sails.cost };
        if calm.total() < self.cost.total() { calm } else { self.cost }
    }

    /// What so many kilowatt hours take, in goods and in hands. Whoever only hires the
    /// engine gets it on their list of what is `hired`, with the hours of a hand at a crank
    /// that would do instead. Whoever has to own it finds it among the engines.
    pub fn takes(&self, by: &Reckon, kwh: f64, goods: &mut Vec<(GoodId, f64)>, hands: &mut Vec<(TradeId, f64)>, mut hired: Option<&mut Vec<Hired>>, mut engines: Option<&mut Vec<Engine>>) {
        let packed = by.town.packed;
        let usual = &packed.usual;
        for (one, share) in [Some(self.first), self.second].into_iter().flatten() {
            let kwh = kwh * share;
            let mover = &packed.movers[one.mover];
            let Some(engine) = mover.good else {
                hands.extend(usual[Task::Hauling as usize].map(|t| (t, kwh / mover.kw)));
                continue;
            };
            let worn = kwh * (1.0 + mover.upkeep) / (mover.life * mover.kw);
            goods.push((engine, worn));
            let crank = usual[Task::Hauling as usize].map(|hauler| (hauler, kwh / packed.movers[0].kw));
            if let (Some(list), Some(instead)) = (hired.as_deref_mut(), crank) {
                let coin = kwh * (one.cost.wear + one.cost.waiting);
                list.push(Hired { machine: engine, worn, coin, instead });
            }
            if let (Some(list), Some(instead)) = (engines.as_deref_mut(), crank) {
                list.push(Engine { good: engine, hours: kwh * one.stands, wear: worn, instead: instead.0, part: share, lifts: false });
            }
            if let Some(minder) = usual[Task::Tending as usize].filter(|_| mover.minding > 0.0) {
                hands.push((minder, kwh * mover.minding / mover.kw));
            }
            goods.extend(mover.eats.iter().map(|(g, a_year)| (*g, kwh * a_year * one.many)));
            goods.extend(one.burns.map(|(g, n)| (g, n * kwh)));
        }
    }
}
