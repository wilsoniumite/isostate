//! What stands at a price that nobody could make anything by: the dearest goods beside what they cost to make, what a horse,
//! an ox, hay and a cart go for, what it costs to bring a tonne to the next town, and how much of the works runs. One line for every year of
//! `iso-run coin`, and the alarm of `iso-run check`.
//!
//! On the evening before Christmas 2026 a country stood still in which a horse cost 618,791 pounds and forty to rear.
//! By that price every carrier reckoned, so nothing could be moved, and no page and no check had said a word of it.

use base::*;
use board::WorksState;
use facts::{Catalogue, Ware};
use std::fmt::Write;
use world::World;

/// So many times what it costs to make is no price of anything. In a hungry spring corn was four or five times as dear as in other years.
pub(crate) const MAD: f64 = 100.0;

/// One good, as it was sold all over a country.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stands {
    pub good: GoodId,
    /// Measures sold in a month, and pounds for one on the mean; and in the dearest town.
    pub sold: f64,
    pub each: f64,
    pub most: f64,
    /// What it costs to make where that is in the middle of all towns, or what it cost on the first day if that is more.
    pub costs: f64,
    /// How much of it lies there.
    pub lies: f64,
}
impl Stands { pub fn times(&self) -> f64 { self.each / self.costs.max(1e-12) } }

/// Every good that was sold in the last month and whose cost is known.
pub(crate) fn stands(world: &World, facts: &Catalogue, first: &[f64]) -> Vec<Stands> {
    let board = world.board();
    let towns: Vec<TownId> = board.towns_alive().map(|t| t.0).filter(|t| t.index() < board.wares.rows()).collect();
    let mut out = Vec::new();
    for good in facts.goods.ids() {
        let costs = costs(world, &towns, good, first);
        let (mut sold, mut paid, mut most, mut lies) = (0.0, 0.0, 0.0f64, 0.0);
        for line in towns.iter().map(|t| &board.wares[(*t, facts.ware(Ware::Good(good)))]) {
            lies += line.stored.to_f64();
            let Some(each) = line.going.map(Price::to_f64) else { continue };
            (sold, paid, most) = (sold + line.sold.to_f64().0, paid + line.sold.to_f64().0 * each, most.max(each));
        }
        if sold > 0.0 && costs > 0.0 { out.push(Stands { good, sold, each: paid / sold, most, costs, lies }); }
    }
    out.sort_by(|a, b| b.times().total_cmp(&a.times()).then(a.good.cmp(&b.good)));
    out
}

/// What costs so much to make in the middle of all towns, or on the first day if that is more.
fn costs(world: &World, towns: &[TownId], good: GoodId, first: &[f64]) -> f64 {
    let board = world.board();
    let mut costs: Vec<f64> = towns.iter().filter(|t| t.index() < board.costs.rows()).filter_map(|t| board.costs[(*t, good)].cost).map(Price::to_f64).filter(|p| *p > 0.0).collect();
    costs.sort_by(f64::total_cmp);
    costs.get(costs.len() / 2).copied().unwrap_or(0.0).max(first.get(good.index()).copied().unwrap_or(0.0))
}

/// For how many months running each good has stood in each town at more than [`MAD`] times its cost, while next to nothing of it was sold there:
/// less than a hundredth of what lies there, or less than one whole one.
#[derive(Default)]
pub(crate) struct Alarm { months: std::collections::BTreeMap<(TownId, GoodId), u32>, pub longest: Vec<(u32, TownId, GoodId, f64)> }

impl Alarm {
    /// On the last evening of a month.
    pub fn month(&mut self, world: &World, facts: &Catalogue, first: &[f64]) {
        let board = world.board();
        let towns: Vec<TownId> = board.towns_alive().map(|t| t.0).filter(|t| t.index() < board.wares.rows()).collect();
        let was = std::mem::take(&mut self.months);
        for good in facts.goods.ids() {
            let costs = costs(world, &towns, good, first);
            if costs <= 0.0 { continue; }
            for town in &towns {
                let line = &board.wares[(*town, facts.ware(Ware::Good(good)))];
                let Some(each) = line.going.map(Price::to_f64).filter(|p| *p > MAD * costs) else { continue };
                if line.sold.to_f64().0 >= cost::a_whole_one(facts, world.givens(), good).max(0.01 * line.stored.to_f64()) { continue; }
                let n = was.get(&(*town, good)).map_or(1, |n| n + 1);
                self.months.insert((*town, good), n);
                match self.longest.iter_mut().find(|l| l.1 == *town && l.2 == good) {
                    Some(l) => if n >= l.0 { *l = (n, *town, good, each / costs) },
                    None => self.longest.push((n, *town, good, each / costs)),
                }
            }
        }
    }
    /// Those that stood so for that many months or longer, in words.
    pub fn since(&self, world: &World, facts: &Catalogue, months: u32) -> Vec<String> {
        let mut all: Vec<_> = self.longest.iter().filter(|l| l.0 >= months).collect();
        all.sort_by(|a, b| b.0.cmp(&a.0).then(b.3.total_cmp(&a.3)));
        all.into_iter().map(|(n, town, good, times)| format!("{} in {} for {n} months, at {times:.0} times its cost", facts.goods[*good].name, world.board().towns.get(*town).map_or("a town that is gone", |t| t.name.as_str()))).collect()
    }
}

/// Pounds for a tonne to the next town, in the middle of all towns and in the dearest.
pub(crate) fn next_town(world: &World) -> [f64; 2] {
    let board = world.board();
    let mut all: Vec<f64> = board.towns_alive().filter_map(|(id, _)| {
        let routes = board.routes.get(id)?;
        routes.loads.iter().filter(|(there, _)| *there != id && board.towns.get(*there).is_some_and(|t| t.gone.is_none())).filter_map(|(_, r)| r.as_ref()).min_by(|a, b| a.km.total_cmp(&b.km)).map(|r| r.tonne)
    }).collect();
    all.sort_by(f64::total_cmp);
    [all.get(all.len() / 2).copied().unwrap_or(0.0), all.last().copied().unwrap_or(0.0)]
}

/// A line for a year.
pub(crate) fn line(world: &World, facts: &Catalogue, first: &[f64]) -> String {
    let all = stands(world, facts, first);
    let mut out = String::from("  dearest beside their cost:");
    for s in all.iter().take(5) { let _ = write!(out, " {} {:.0} times ({:.0}, to {:.0}; {:.2} sold a month);", facts.goods[s.good].name, s.times(), s.each, s.most, s.sold); }
    out += "\n ";
    for name in ["horses", "oxen", "hay", "cart"] {
        let one = facts.good(name).and_then(|g| all.iter().find(|s| s.good == g));
        let _ = match one { Some(s) => write!(out, " {name} {:.1} (to {:.0}, costs {:.1}, {:.1} sold of {:.0});", s.each, s.most, s.costs, s.sold, s.lies), None => write!(out, " {name}: none sold;") };
    }
    let [middle, most] = next_town(world);
    let (mut there, mut run, mut hands) = (0.0, 0.0, 0.0);
    for (_, w) in world.board().works.iter().filter(|w| !matches!(w.1.state, WorksState::Rising | WorksState::Derelict | WorksState::Gone | WorksState::Homes)) {
        there += w.how_many.max(1) as f64;
        hands += w.hands as f64;
        if matches!(w.state, WorksState::Running | WorksState::Slack) { run += w.how_many.max(1) as f64; }
    }
    let _ = write!(out, " a tonne to the next town {middle:.2} (to {most:.0}); {run:.0} of {there:.0} works run, with {hands:.0} hands");
    out
}
