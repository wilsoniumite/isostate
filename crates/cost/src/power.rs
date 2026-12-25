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
}

/// What turns the wheels in one place. A stream may give a part and something else the
/// rest.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wheels {
    pub by: Power,
    /// For a kilowatt hour.
    pub cost: Sum,
    pub first: (Turning, f64),
    pub second: Option<(Turning, f64)>,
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

/// One mover, for so many kilowatt hours a year; endless hours mean that it is never idle.
fn turning(by: &Reckon, number: usize, kwh: f64) -> Option<Turning> {
    let packed = by.town.packed;
    let mover = &packed.movers[number];
    let kw = mover.kw;
    let mut cost = Sum::default();

    let Some(engine) = mover.good else {
        // Bare hands at a crank.
        let hauler = packed.usual[Task::Hauling as usize]?;
        cost.wages = by.town.wage(hauler) / kw;
        return Some(Turning { mover: number, cost, burns: None });
    };
    let price = by.town.had(engine).each;
    if !price.is_finite() {
        return None;
    }
    // Hours that each engine turns in a year, and engines for each kilowatt hour.
    let (turns, engines) = if kwh.is_finite() {
        let hours = kwh / kw;
        let many = (hours / mover.year - 1e-9).ceil().max(1.0);
        (hours / many, many / kwh)
    } else {
        (mover.year, 1.0 / (mover.year * kw))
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
    cost.total().is_finite().then_some(Turning { mover: number, cost, burns })
}

/// What turns so many kilowatt hours a year at the least cost. `river_kw` is the fall and
/// flow at hand; what it cannot give comes from the next best. None only in a world where
/// nobody can do any work.
pub(crate) fn wheels(by: &Reckon, kwh: f64, river_kw: f64) -> Option<Wheels> {
    let movers = &by.town.packed.movers;
    let mut best: Option<Turning> = None;
    let mut water: Option<Turning> = None;
    let from_river = river_kw.max(0.0) * by.town.year;
    for (number, mover) in movers.iter().enumerate() {
        let wet = mover.by == Power::Water;
        if wet && from_river <= 0.0 {
            continue;
        }
        let Some(one) = turning(by, number, if wet { kwh.min(from_river) } else { kwh }) else { continue };
        let least = if wet { &mut water } else { &mut best };
        if one.cost.total() < least.map_or(NEVER, |b| b.cost.total()) {
            *least = Some(one);
        }
    }
    let alone = |t: Turning| Wheels { by: movers[t.mover].by, cost: t.cost, first: (t, 1.0), second: None };
    let Some(water) = water.filter(|w| w.cost.total() < best.map_or(NEVER, |b| b.cost.total())) else {
        return best.map(alone);
    };
    // Somebody who only asks what power costs here has as much as the river gives.
    let share = if kwh.is_finite() { (from_river / kwh.max(1e-9)).min(1.0) } else { 1.0 };
    match best.filter(|_| share < 1.0) {
        None => Some(alone(water)),
        Some(other) => {
            let mut cost = water.cost.times(share);
            cost += other.cost.times(1.0 - share);
            let by = if share >= 0.5 { Power::Water } else { movers[other.mover].by };
            Some(Wheels { by, cost, first: (water, share), second: Some((other, 1.0 - share)) })
        }
    }
}

/// What a kilowatt hour costs by bare hands: at a kitchen table nobody has an engine.
pub(crate) fn arms(by: &Reckon) -> Option<Sum> {
    turning(by, 0, f64::INFINITY).map(|t| t.cost)
}

impl Wheels {
    /// What so many kilowatt hours take, in goods and in hands. Whoever only hires the
    /// engine gets it on their list of what is `hired`, with the hours of a hand at a crank
    /// that would do instead.
    pub fn takes(&self, by: &Reckon, kwh: f64, goods: &mut Vec<(GoodId, f64)>, hands: &mut Vec<(TradeId, f64)>, mut hired: Option<&mut Vec<Hired>>) {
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
            if let (Some(list), Some(hauler)) = (hired.as_deref_mut(), usual[Task::Hauling as usize]) {
                let coin = kwh * (one.cost.wear + one.cost.waiting);
                list.push(Hired { machine: engine, worn, coin, instead: (hauler, kwh / packed.movers[0].kw) });
            }
            if let Some(minder) = usual[Task::Tending as usize].filter(|_| mover.minding > 0.0) {
                hands.push((minder, kwh * mover.minding / mover.kw));
            }
            goods.extend(mover.eats.iter().map(|(g, a_year)| (*g, kwh * a_year / (mover.year * mover.kw))));
            goods.extend(one.burns.map(|(g, n)| (g, n * kwh)));
        }
    }
}
