//! An hour of work, by hands and by the machines that take a part of it from them.
//!
//! Within each kind of work the tasks run from the easiest for a machine to the hardest
//! (design page 6). A machine that costs less than the wage takes the easiest, as far as
//! it can. The next takes what is left that it can do and the first could not. What no
//! machine does for less than the wage stays with hands. So the wage for a piece of work
//! cannot stay over the cost of a machine that does it, and nobody had to write that down.
//!
//! Machines are bought whole. In a small place they stand idle most of the day, and every
//! hour of theirs is dear. So the same loom that is too much for a cottage pays in a
//! mill, and the mill grows before the loom comes and more once it is there.
//!
//! A machine is as good as those who run it. Where it was only just heard of it does half as
//! much in an hour as it will, for the same minder, coal and wear, and pays only where hands
//! are dearest. So the first looms are slow and wasteful, and a town of masters has an
//! advantage that nobody gave it.
//!
//! Whoever builds hires a machine for the days it is wanted, and pays for what it costs to
//! have it there. That holds up nothing: where there is none, hands do the same work.
//!
//! What keeps this calm: at the wage where a machine begins to pay it costs just what
//! hands cost, so a cost never jumps, only its slope changes. And everybody who decides
//! brings a patience of their own, so they do not all cross that line in one month.

use crate::Hired;
use crate::power::Wheels;
use crate::run::Practice;
use crate::sum::{Sum, gather};
use crate::taking::{Gain, newest};
use crate::town::{Reckon, Shelf as _};
use base::*;

/// An hour's worth of one kind of work, the best mixture.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Mix {
    pub cost: Sum,
    /// Hours of hands still in it, those who mind the machines among them.
    pub hands: f64,
    /// Of an hour's worth, what is left to hands alone.
    pub left: f64,
    /// Which helper does most.
    pub helper: Option<u32>,
    /// The wage at which the next one would pay.
    pub next: Option<f64>,
    /// Power for the machines.
    pub kwh: f64,
}

/// What one machine costs for each hour of hands' work that it takes over, if there is
/// so much of that work in a year. None where it, or what drives it, cannot be had.
fn machine(by: &Reckon, n: u16, work: f64, wheels: Option<&Wheels>) -> Option<Sum> { machine_at(by, n, by.town.sheet.does[n as usize], work, wheels) }

fn machine_at(by: &Reckon, n: u16, does: f64, work: f64, wheels: Option<&Wheels>) -> Option<Sum> {
    let h = &by.town.facts().helpers[n as usize];
    // Nor does anybody help himself with what he only means to make: a data hall whose own clerks waited for its
    // programs never wrote any.
    if by.makes == Some(h.good) { return None; }
    let price = by.town.had(h.good).each;
    if !price.is_finite() || does <= 0.0 || h.life_hours <= 0.0 {
        return None;
    }
    let year = by.town.year;
    // Hours that each of the machines runs in a year, and machines for an hour of work.
    let (runs, machines) = if work.is_finite() {
        let hours = work / does;
        let many = (hours / year - 1e-9).ceil().max(1.0);
        (hours / many, many / work)
    } else {
        (year, 1.0 / (year * does))
    };
    let mut cost = Sum {
        wear: price * (1.0 + h.upkeep_share) / (h.life_hours * does),
        waiting: price * by.patience.waits(h.life_hours / runs.max(1e-6)) * machines,
        ..Sum::default()
    };
    for (good, amount) in &h.burns {
        // A horse without shoes goes a little slower, and is no reason to dig.
        if by.town.facts().is_kit(*good) {
            let had = by.town.had(*good);
            if had.can() { cost.wear += amount * had.each / does; }
            continue;
        }
        // What runs on current does nothing where none is sold. Whoever counted on it would wait
        // for a wire with the hands standing by (the same rule as for a motor, `power`).
        let by_wire = by.town.facts().goods[*good].travels == facts::Travels::Wire;
        if by.makes == Some(*good) { return None; }
        let each = if by_wire { by.town.price(*good)? } else if by.town.can_burn(*good) { by.town.had(*good).each } else { return None };
        cost.fuel += amount * each / does;
    }
    if h.power_kwh > 0.0 {
        cost += wheels?.cost.times(h.power_kwh / does);
    }
    cost.wages += h.minding.iter().map(|m| m.hours * by.town.wage(m.trade)).sum::<f64>() / does;
    cost.total().is_finite().then_some(cost)
}

/// How many times over a helper pays for itself, beside the best way in which its work is done
/// here without it: [`crate::machine_pays`].
pub(crate) fn pays(by: &Reckon, n: usize, skill: f64, a_year: f64, wheels: Option<&Wheels>) -> Option<f64> {
    let town = by.town;
    let h = town.facts().helpers.get(n)?;
    let does = h.does_hours / Practice::of(&town.look, skill).hours;
    let cost = machine_at(by, n as u16, does, a_year * h.share, wheels)?;
    let its: Vec<IdeaId> = newest(town.facts(), &h.knows).into_iter().collect();
    let without = town.reckon_but(by.patience, &its);
    town.packed
        .kinds
        .iter()
        .enumerate()
        .filter(|(k, kind)| kind.helps.contains(&(n as u16)) && !town.sheet.kept[*k])
        .map(|(k, _)| {
            let now = mix(&without, k as u32, a_year, wheels, |_, _, _| {}).cost.total();
            Gain::of(town.look.givens, now, cost.total(), cost.waiting + cost.wear / (1.0 + h.upkeep_share), 0.0).pays
        })
        .max_by(f64::total_cmp)
}

/// The wage at which a machine would cost no more than hands. Its minders are paid by the
/// hour too, and their pay goes up with everybody's.
fn gives_way(cost: &Sum, wage: f64) -> Option<f64> {
    let minders = cost.wages / wage;
    (minders < 1.0).then(|| (cost.total() - cost.wages) / (1.0 - minders))
}

/// The best mixture where so many hours of this work are done in a year. `used` hears of
/// each machine, the share it takes, and what an hour's worth of it costs.
pub(crate) fn mix(by: &Reckon, kind: u32, a_year: f64, wheels: Option<&Wheels>, mut used: impl FnMut(u16, f64, &Sum)) -> Mix {
    let sheet = by.town.sheet;
    let barred = sheet.kept[kind as usize];
    let kind = &by.town.packed.kinds[kind as usize];
    let wage = by.town.wage(kind.trade);
    let mut mix = Mix { left: 1.0, ..Mix::default() };
    if !barred && kind.helps.iter().any(|n| sheet.does[*n as usize] > 0.0) {
        let helpers = &by.town.facts().helpers;
        // What this one has not taken to yet does nothing for him, though the town knows of it.
        let his = |n: &u16| by.but.is_empty() || !newest(by.town.facts(), &helpers[*n as usize].knows).is_some_and(|i| by.but.contains(&i));
        let known = kind.helps.iter().copied().filter(|n| sheet.does[*n as usize] > 0.0 && helpers[*n as usize].share > 0.0).filter(his);
        let mut asks: Vec<(f64, u16, Sum)> = known
            .filter_map(|n| {
                let cost = machine(by, n, a_year * helpers[n as usize].share, wheels)?;
                Some((cost.total(), n, cost))
            })
            .collect();
        asks.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));

        let (mut done, mut most) = (0.0, 0.0);
        for (each, n, whole) in &asks {
            let h = &helpers[*n as usize];
            let does = sheet.does[*n as usize];
            let more = h.share - done;
            if more <= 0.0 {
                continue;
            }
            // Another has taken the easy work, and this one would be bought for the rest.
            let cost = if done > 0.0 && a_year.is_finite() { machine(by, *n, a_year * more, wheels) } else { Some(*whole) };
            let Some(cost) = cost.filter(|c| c.total() < wage) else {
                let at = gives_way(if *each < wage { cost.as_ref().unwrap_or(whole) } else { whole }, wage);
                mix.next = match (mix.next, at) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                continue;
            };
            mix.cost += cost.times(more);
            mix.hands += more * h.minding.iter().map(|m| m.hours).sum::<f64>() / does;
            mix.kwh += more * h.power_kwh / does;
            used(*n, more, &cost);
            if more > most {
                most = more;
                mix.helper = Some(*n as u32);
            }
            done = h.share;
        }
        mix.left = (1.0 - done).max(0.0);
    }
    mix.cost.wages += mix.left * wage;
    mix.hands += mix.left;
    mix
}

/// An hour of a kind of work where a machine is only paid for while it is wanted.
pub(crate) fn hired(by: &Reckon, kind: u32) -> f64 {
    let town = by.town;
    let mix = mix(by, kind, f64::INFINITY, town.wheels(), |_, _, _| {});
    mix.cost.total() + mix.left * town.kit(town.packed.kinds[kind as usize].trade)
}

/// All the work of one run or one building, done as it would be here: what it costs, whose
/// hours it takes, and what the machines use up.
#[derive(Clone, Debug, Default)]
pub(crate) struct Crew {
    pub cost: Sum,
    pub hands: Vec<(TradeId, f64)>,
    pub goods: Vec<(GoodId, f64)>,
    /// Machines that are only there for a while, for whoever builds. Their wear stands among
    /// `goods` as well.
    pub hired: Vec<Hired>,
    pub kwh: f64,
}

impl Crew {
    /// `times` is how often a year the work comes round. Endless is for whoever builds: then
    /// every machine is hired.
    pub fn set(by: &Reckon, work: &[(u32, f64)], times: f64, wheels: Option<&Wheels>) -> Crew {
        let town = by.town;
        let helpers = &town.facts().helpers;
        let mut crew = Crew::default();
        for (kind, hours) in work.iter().filter(|w| w.1 > 0.0) {
            let trade = town.packed.kinds[*kind as usize].trade;
            let (goods, hands, hired) = (&mut crew.goods, &mut crew.hands, &mut crew.hired);
            let mix = mix(by, *kind, hours * times, wheels, |n, share, cost| {
                let h = &helpers[n as usize];
                let does = town.sheet.does[n as usize];
                let runs = hours * share / does;
                let worn = runs * (1.0 + h.upkeep_share) / h.life_hours;
                goods.push((h.good, worn));
                goods.extend(h.burns.iter().map(|(g, amount)| (*g, runs * amount)));
                hands.extend(h.minding.iter().map(|m| (m.trade, runs * m.hours)));
                if !times.is_finite() {
                    // What drives it is hired as well, and stands on a line of its own.
                    let driven = wheels.map_or(0.0, |w| (w.cost.wear + w.cost.waiting) * h.power_kwh / does);
                    let coin = hours * share * (cost.wear + cost.waiting - driven).max(0.0);
                    hired.push(Hired { machine: h.good, worn, coin, instead: (trade, hours * share) });
                }
            });
            crew.cost += mix.cost.times(*hours);
            // No recipe says what a builder wears of his trowel. How much that is of it follows from his hours ([`facts::Catalogue::kit_worn`]).
            if !times.is_finite() { crew.cost.wear += hours * mix.left * town.kit(trade); }
            crew.hands.push((trade, hours * mix.left));
            crew.kwh += hours * mix.kwh;
        }
        crew
    }

    pub fn put_in_order(&mut self) {
        gather(&mut self.goods);
        gather(&mut self.hands);
    }
}
