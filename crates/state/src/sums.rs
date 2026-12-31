//! What is known of everybody's means: who lives how, on how much, and how many are old,
//! at school or hungry. Counted in rounds of a month, a few groups each day, so that no day
//! is tax day.

use crate::{given::*, hall, laws::InForce, services::KINDS};
use base::*;
use board::{GroupLine, LivesOn, Look};
use facts::Task;
use serde::{Deserialize, Serialize};

/// Days in a round for people, and for firms.
pub(crate) const MONTH: i32 = 30;
pub(crate) const QUARTER: i32 = 91;

/// Who has a turn on which day of a round, drawn afresh for each round. The same as
/// `Look::turn`, asked once a round for all instead of every day for each.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Round<I> { days: Vec<Vec<I>> }
impl<I> Default for Round<I> { fn default() -> Self { Self { days: Vec::new() } } }

impl<I: Id> Round<I> {
    pub fn today(&mut self, look: &Look, every: i32, why: &str, all: impl Iterator<Item = (I, Key)>) -> Vec<I> {
        let at = look.day.0.rem_euclid(every);
        if at == 0 || self.days.is_empty() {
            self.days = vec![Vec::new(); every as usize];
            let round = look.day.0.div_euclid(every) as i64;
            for (id, key) in all { self.days[look.chance.who(key).why(why).nth(round).below(every as u64) as usize].push(id); }
        }
        self.days.get_mut(at as usize).map(std::mem::take).unwrap_or_default()
    }
}

/// All who live in one way, in pounds a year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Kind {
    pub heads: f64,
    pub children: f64,
    pub wages: f64,
    /// Of the wages, what is above a bare living and so can be taxed.
    pub taxed_wages: f64,
    pub rents: f64,
    /// Shares in firms, as they were paid out.
    pub shares: f64,
    pub bought: f64,
    pub care: f64,
    /// Grown people by age, in steps of five years.
    pub ages: [f64; 20],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct TownSum {
    pub heads: f64,
    pub income: f64,
    /// In its streets, and in its villages and on its farms.
    pub rooms: [f64; 2],
    pub hungry: f64,
    pub learned: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Sums {
    pub kinds: [Kind; KINDS],
    pub towns: Table<TownId, TownSum>,
    /// Grown people of each town who live by each trade.
    pub knows: Table<TownId, Vec<f32>>,
    /// What firms earned in a year, as far as it was above nought.
    pub earned: f64,
    /// Rent of the farmland that sells in each town, pounds a year.
    pub farms: Table<TownId, f64>,
    /// Hectares of it.
    pub hectares: Table<TownId, f64>,
    /// Hectares of the commons.
    pub commons: f64,
    /// Begun on the first day of a round, so that everybody is in it.
    pub whole: bool,
}

/// What everybody reckons with, renewed each month.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Wide {
    /// A labourer's pay in a year, what a grown person needs to live in one, and what the usual room is let for: means of
    /// the region.
    pub labourer: f64,
    pub bare: f64,
    pub room: f64,
    /// How much of what is paid as rent is for ground and not for walls.
    pub ground: f64,
}

/// Of people counted by age in steps of five years, those who are at least so old.
fn at_least(ages: impl Iterator<Item = f64>, old: f64) -> f64 { ages.enumerate().map(|(i, n)| n * ((i as f64 * 5.0 + 5.0 - old) / 5.0).clamp(0.0, 1.0)).sum() }

/// The grown people of a group who are at least so old.
pub(crate) fn older(g: &board::GroupNow, age: f64) -> f64 { at_least(g.ages.iter().map(|n| *n as f64), age) }

impl Kind {
    pub fn older(&self, age: f64) -> f64 { at_least(self.ages.iter().copied(), age) }
}

impl Sums {
    pub fn heads(&self) -> f64 { self.kinds.iter().map(|k| k.heads).sum() }
    /// How many grown people of a town live by a trade, at the last count.
    pub fn living_by(&self, t: TownId, trade: TradeId) -> f64 { self.knows.get(t).and_then(|l| l.get(trade.index())).map_or(0.0, |n| *n as f64) }
    pub fn town(&self, t: TownId) -> TownSum { self.towns.get(t).copied().unwrap_or_default() }

    /// Puts one group's year into the count.
    pub fn count(&mut self, look: &Look, g: &GroupLine, due: &Due, bought_year: [f64; 2]) {
        let heads = heads(g);
        let k = &mut self.kinds[g.lives_on as usize];
        k.heads += heads;
        k.children += g.children as f64;
        let wages = g.income[0].at_least_none().to_f64().0 * heads;
        k.wages += wages;
        k.taxed_wages += due.taxed_wages;
        k.rents += g.income[2].at_least_none().to_f64().0 * heads;
        k.shares += g.income[3].at_least_none().to_f64().0 * heads;
        k.bought += bought_year[0];
        k.care += bought_year[1];
        for (all, n) in k.ages.iter_mut().zip(g.ages) { *all += n as f64; }
        self.towns.grow_to(look.board.towns.len(), TownSum::default());
        if let Some(trade) = g.trade {
            self.knows.grow_to(look.board.towns.len(), Vec::new());
            if let Some(list) = self.knows.get_mut(g.town) {
                if list.len() <= trade.index() { list.resize(look.facts.trades.len().max(trade.index() + 1), 0.0); }
                list[trade.index()] += (g.women + g.men) as f32;
            }
        }
        let Some(t) = self.towns.get_mut(g.town) else { return };
        t.heads += heads;
        t.income += g.income.iter().map(|i| i.at_least_none().to_f64().0).sum::<f64>() * heads;
        for (sum, n) in t.rooms.iter_mut().zip(rooms_at(g)) { *sum += n; }
        if g.hungry_months > 0.0 { t.hungry += heads; }
        if g.trade.and_then(|x| look.facts.trades.get(x)).is_some_and(|x| x.school_years >= look.given(&LEARNED_YEARS)) {
            t.learned += (g.at_work + g.looking) as f64;
        }
    }
}

pub(crate) fn heads(g: &GroupLine) -> f64 { (g.women + g.men + g.children) as f64 }

/// The rooms of a group in the streets of its town, and those in the villages and on the farms.
pub(crate) fn rooms_at(g: &GroupLine) -> [f64; 2] {
    let (rooms, inside) = (g.rooms.max(0.0) as f64, (g.inside as f64).clamp(0.0, 1.0));
    [rooms * inside, rooms * (1.0 - inside)]
}

/// Pounds a year for which rooms in the one and in the other are let.
pub(crate) fn worth_of(rooms: [f64; 2], rents: [f64; 2]) -> f64 { rooms[0] * rents[0] + rooms[1] * rents[1] }

/// What a rate really brings in, for a pound it is laid on. At twice the rate a little less
/// than twice as much, and from some height on less with every step.
pub(crate) fn brings(look: &Look, rate: f64) -> f64 { comes_in(look.givens, rate) }
/// The same for whoever writes the board.
pub(crate) fn comes_in(givens: &Givens, rate: f64) -> f64 { (rate * (1.0 - hides(givens) * rate)).max(0.0) }

/// Never quite nothing, or no rate would be the best.
fn hides(givens: &Givens) -> f64 { givens.get(&HIDES).max(1e-3) }

/// What a tax is laid on, in pounds a year, and at what rate.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Laid {
    pub base: f64,
    pub rate: f64,
    /// It lies open to everybody: nobody can hide a field, or work less of it because its rent is taxed. So a higher rate brings in more up to all of it.
    pub open: bool,
}

impl Laid {
    pub fn new(base: f64, rate: f64) -> Laid { Laid { base: base.max(0.0), rate, open: false } }
    /// What it brings in with all rates so much higher.
    pub fn brings(&self, look: &Look, level: f64) -> f64 { self.base * if self.open { (self.rate * level).clamp(0.0, 1.0) } else { brings(look, self.rate * level) } }
    /// The same tax where only a part of what is asked for comes in.
    pub fn comes(self, part: f64) -> Laid { Laid { base: self.base * part, ..self } }
}

/// By how much rates have to be raised or lowered in step to bring in `need`, given what
/// each is laid on. Where nothing would bring in enough, the height that brings in most.
pub(crate) fn level(look: &Look, laid: &[Laid], need: f64) -> f64 {
    // The sum of base times rate times level, less what hides: a level less b times its square.
    let solve = |some: &dyn Fn(&&Laid) -> bool, need: f64| {
        let a: f64 = laid.iter().filter(some).map(|l| l.base * l.rate).sum();
        let b: f64 = laid.iter().filter(some).filter(|l| !l.open).map(|l| l.base * l.rate * l.rate).sum::<f64>() * hides(look.givens);
        if a <= 0.0 || need <= 0.0 { return 0.0; }
        if b <= 0.0 { return need / a; }
        let inside = a * a - 4.0 * b * need;
        if inside <= 0.0 { a / (2.0 * b) } else { (a - maths::sqrt(inside)) / (2.0 * b) }
    };
    let all = solve(&|_| true, need);
    // Nobody can take more than all of what lies open. What is still wanted then the others bring.
    let Some(open) = laid.iter().find(|l| l.open && l.rate * all > 1.0) else { return all };
    solve(&|l| !l.open, need - open.base).max(1.0 / open.rate)
}

/// The most that rates in this proportion can bring in.
pub(crate) fn most(look: &Look, laid: &[Laid]) -> f64 {
    let top = level(look, laid, f64::MAX);
    laid.iter().map(|l| l.brings(look, top)).sum()
}

/// What one group owes and is owed for a month, in pounds. None is below nought.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Due {
    pub to_state: f64,
    /// Of that, what goes to everybody by head.
    pub for_all: f64,
    pub to_town: f64,
    pub pension: f64,
    /// From the government: care paid back, and a living by head.
    pub from_state: f64,
    /// For the count, by the year.
    pub taxed_wages: f64,
}

/// What a group's town adds to the reckoning.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct There {
    /// What a grown person needs to live here for a year, and a room costs.
    pub bare: f64,
    pub room: f64,
    /// One in the streets, and one in a village.
    pub rents: [f64; 2],
    /// Rent of a hectare of the farmland here for a year.
    pub hectare: f64,
    pub rate: f64,
}

/// `holds` is how many hectares of fields and grass it works for itself.
#[allow(clippy::too_many_arguments)]
pub(crate) fn due(look: &Look, g: &GroupLine, holds: f64, force: &InForce, level: f64, wide: &Wide, there: &There, bought: [f64; 2]) -> Due {
    let mut out = Due::default();
    let heads = heads(g);
    if heads <= 0.0 { return out; }
    let month = MONTH as f64 / calendar::DAYS_IN_YEAR as f64;
    let hungry = g.hungry_months > 0.0;
    // Pay is taxed above a bare living, by whoever earns it for however many.
    out.taxed_wages = (g.income[0].at_least_none().to_f64().0 - there.bare).max(0.0) * heads;

    // The collector passes by a door behind which people starve.
    if !hungry {
        let rents = g.income[2].at_least_none().to_f64().0 * heads * wide.ground;
        let by_all = rents * force.rent_to_all.clamp(0.0, 1.0);
        let taxes = brings(look, force.tax_pay * level) * out.taxed_wages + (force.tax_rent * level).clamp(0.0, 1.0) * (rents - by_all);
        out.for_all = by_all * month;
        out.to_state = (taxes + by_all) * month + brings(look, force.tax_sales * level) * bought[0];
        // Whoever lives in a room and works a field pays the rate on both.
        out.to_town = brings(look, there.rate) * (worth_of(rooms_at(g), there.rents) + holds * there.hectare) * month;
    }
    if force.pension > 0.0 && force.pension_age > 0.0 {
        out.pension = older(g, force.pension_age) * force.pension * wide.labourer * month;
    }
    out.from_state = force.care_paid.clamp(0.0, 1.0) * bought[1];
    // Whom the law sends to a university it feeds there as well.
    if g.lives_on == LivesOn::Study { out.from_state += force.university_paid.clamp(0.0, 1.0) * student_lives(look, there.bare, there.room) * heads * month; }
    // The parish and the workhouse go by the week and by what is in the purse ([`crate::relief`]).
    if force.relief_to == 3 { out.from_state += force.relief * wide.bare * heads * month; }
    out
}

/// What a student lives on for a year ([`cost::student_lives`]), where a grown person needs `bare` and a room costs `room`. He has a larger part of a
/// room than the least, so that is taken out of `bare` first, as his family does.
fn student_lives(look: &Look, bare: f64, room: f64) -> f64 {
    let least = look.facts.want(crate::services::ROOM).map_or(0.0, |w| look.facts.wants[w].least);
    cost::student_lives(look, ByYear::of((bare - least * room).max(0.0)), ByYear::of(room)).0
}

/// What a grown person needs to live in a town for a year, in its cheapest form: the least
/// of every want, each by the good that gives most of it for a pound.
pub(crate) fn bare_living(look: &Look, t: TownId) -> Option<f64> {
    let mut sum = 0.0;
    for (id, want) in look.facts.wants.iter() {
        if want.least <= 0.0 { continue; }
        let each = if want.name == crate::services::ROOM {
            room(look, t)
        } else {
            look.facts.find.serves[id]
                .iter()
                .filter_map(|g| {
                    let good = &look.facts.goods[*g];
                    // Somebody who has nothing has no stove and no lamp either.
                    if !good.needs_at_home.is_empty() { return None; }
                    let gives = good.serves.iter().find(|s| s.0 == id)?.1;
                    let a_year = if good.lasts_years > 0.0 { good.lasts_years } else { 1.0 };
                    crate::ware(look, t, look.facts.find.good_ware[*g])?.price.map(|p| p.to_f64() / (gives * a_year))
                })
                .min_by(f64::total_cmp)
        };
        // What nobody sells here is made at home or done without, and is no matter of coin.
        sum += want.least * each.unwrap_or(0.0);
    }
    (sum > 0.0).then_some(sum)
}

/// What the usual room of a town and its villages costs for a year.
pub(crate) fn room(look: &Look, t: TownId) -> Option<f64> { look.board.rent(look.facts, t, |w| w.price.or(w.slow)).map(|p| p.a_year().0) }

/// The same in its streets and in its villages. Nobody pays a rate on more than his own rooms are let for.
pub(crate) fn rents(look: &Look, t: TownId) -> [f64; 2] { look.board.rents(look.facts, t, |w| w.price.or(w.slow)).map_or([0.0; 2], |r| r.map(|p| p.a_year().0)) }

pub(crate) fn wide(look: &Look, bare: &Table<TownId, f64>, sums: &Sums, old: &Wide) -> Wide {
    let (mut people, mut wages, mut living, mut lets) = (0.0, 0.0, 0.0, 0.0);
    let (mut rooms, mut ground) = (0.0, 0.0);
    for (t, line) in look.board.towns_alive() {
        let n = line.everybody() as f64;
        let room = room(look, t).unwrap_or(0.0);
        if let Some(year) = hall::a_year_of(look, t, Task::Hauling) {
            people += n;
            wages += n * year;
            living += n * bare.get(t).copied().unwrap_or(0.0);
            lets += n * room;
        }
        rooms += room * line.rooms.saturating_sub(line.rooms_empty) as f64;
        // Ground under houses is let at some mean of the middle and the edge.
        ground += line.built_m2 as f64 * (line.ground[0].to_f64() + line.ground[1].to_f64()).0 / 2.0;
        ground += sums.farms.get(t).copied().unwrap_or(0.0);
    }
    let farms: f64 = sums.farms.rows().iter().sum();
    let all = rooms + farms;
    Wide {
        labourer: if people > 0.0 { wages / people } else { old.labourer },
        bare: if people > 0.0 && living > 0.0 { living / people } else { old.bare },
        room: if people > 0.0 { lets / people } else { old.room },
        // The assessor takes the region's usual share: nobody writes walls and ground apart.
        ground: if all > 0.0 { (ground / all).min(1.0) } else { 1.0 },
    }
}

/// What everything the laws promise would cost in a year.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Promised { pub pensions: f64, pub relief: f64, pub care: f64, pub grants: f64 }

pub(crate) fn promised(look: &Look, sums: &Sums, force: &InForce, wide: &Wide) -> Promised {
    let old: f64 = if force.pension > 0.0 && force.pension_age > 0.0 { sums.kinds.iter().map(|k| k.older(force.pension_age)).sum() } else { 0.0 };
    Promised {
        pensions: old * force.pension * wide.labourer,
        relief: if force.relief_to == 3 { sums.heads() * force.relief * wide.bare } else { 0.0 },
        care: sums.kinds.iter().map(|k| k.care).sum::<f64>() * force.care_paid.clamp(0.0, 1.0),
        grants: sums.kinds[LivesOn::Study as usize].heads * force.university_paid.clamp(0.0, 1.0) * student_lives(look, wide.bare, wide.room),
    }
}

/// What the four taxes are laid on, and their rates as the law has them.
pub(crate) fn laid(sums: &Sums, force: &InForce, wide: &Wide) -> [Laid; 4] {
    let of = |f: fn(&Kind) -> f64| sums.kinds.iter().map(f).sum::<f64>();
    [
        Laid::new(of(|k| k.taxed_wages), force.tax_pay),
        Laid { open: true, ..Laid::new(of(|k| k.rents) * wide.ground * (1.0 - force.rent_to_all.clamp(0.0, 1.0)), force.tax_rent) },
        Laid::new(of(|k| k.bought), force.tax_sales),
        Laid::new(sums.earned, force.tax_works),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small trade has one group for all its generations, called by the years in which they were born on the mean. Its old have their pension
    /// all the same, and whoever is young beside them has none.
    #[test]
    fn the_old_of_a_small_trade_are_counted() {
        let mut coopers = board::GroupNow { women: 100, men: 100, ..Default::default() };
        (coopers.ages[6], coopers.ages[14], coopers.ages[19]) = (150, 40, 10);
        assert_eq!(older(&coopers, 70.0), 50.0);
        assert_eq!(older(&coopers, 72.5), 30.0);
        assert_eq!(older(&coopers, 30.0), 200.0);
    }
}
