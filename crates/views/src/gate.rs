//! What goes in and out at the gate of a works in a year. The map of works and the list of them both ask here, so that the greatest
//! on the one is the greatest on the other.

use base::*;
use board::{Board, WorksLine};
use facts::raw::Travels;
use facts::{Catalogue, Recipe};
use std::collections::BTreeMap;

const MONTHS: f64 = 12.0;

/// Tonnes and pounds a year.
#[derive(Clone, Debug, Default)]
pub struct Gate {
    /// Tonnes that come in, and what of them is burnt for heat.
    pub comes: f64,
    pub burns: f64,
    pub goes: f64,
    /// Everything it makes, that for its own next step as well: measures of each good.
    pub makes: BTreeMap<GoodId, f64>,
    /// What leaves it: how much of each good, and what that fetches in its town today.
    pub sells: Vec<(GoodId, f64, f64)>,
    /// What all that it makes would fetch, that for its own next step as well.
    pub worth_of_all: f64,
}

impl Gate {
    pub fn tonnes(&self) -> f64 { self.comes + self.goes }
    pub fn pounds(&self) -> f64 { self.sells.iter().map(|s| s.2).sum() }
}

/// Tonnes in a measure of it, if it is brought on wheels, on a back or in a boat. What comes by pipe or wire never sees the gate.
fn hauled(all: &Catalogue, good: GoodId) -> f64 {
    let g = &all.goods[good];
    if matches!(g.travels, Travels::Pipe | Travels::Wire | Travels::Signal) { 0.0 } else { g.weight_t }
}

/// What a good went for in a town, and else what it usually costs there.
fn price(all: &Catalogue, board: &Board, town: TownId, good: GoodId) -> Option<f64> {
    let ware = *all.find.good_ware.get(good)?;
    if town.index() >= board.wares.rows() { return None; }
    let l = &board.wares[(town, ware)];
    l.went_for().or(l.slow).map(|p| p.to_f64())
}

/// The fuel that gives heat cheapest in a town, of those that a way of making can burn, and how much of it so much heat takes.
fn fired(all: &Catalogue, board: &Board, town: TownId, r: &Recipe, mj: f64) -> Option<(GoodId, f64)> {
    let hot = |g: GoodId| all.goods[g].burns.filter(|x| x.mj > 0.0 && (!r.fuels.is_empty() || x.reaches_c >= r.heat_c));
    let list: Vec<GoodId> = if r.fuels.is_empty() { all.goods.ids().collect() } else { r.fuels.clone() };
    let best = list.into_iter().filter_map(|g| Some((price(all, board, town, g)? / hot(g)?.mj, g))).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?.1;
    Some((best, mj / hot(best)?.mj))
}

pub fn gate(all: &Catalogue, board: &Board, w: &WorksLine) -> Gate {
    let mut out = Gate::default();
    let mut takes: BTreeMap<GoodId, f64> = BTreeMap::new();
    for o in &w.makes {
        let Some(r) = all.recipes.get(o.recipe).filter(|r| !r.makes.is_empty()) else { continue };
        let runs = f64::from(o.a_month) * MONTHS / r.makes[0].1.max(1e-9);
        for (g, n) in &r.makes { *out.makes.entry(*g).or_default() += runs * n; }
        for (g, n) in &r.takes { *takes.entry(*g).or_default() += runs * n; }
        if r.heat_mj > 0.0 && let Some((g, n)) = fired(all, board, w.town, r, runs * r.heat_mj) {
            out.burns += n * hauled(all, g);
            *takes.entry(g).or_default() += n;
        }
    }
    // What it makes for its own next step goes from one hall to the other, and not through the gate.
    let within = |g: &GoodId| out.makes.get(g).copied().unwrap_or(0.0).min(takes.get(g).copied().unwrap_or(0.0));
    let through = |list: &BTreeMap<GoodId, f64>| list.iter().map(|(g, n)| (n - within(g)) * hauled(all, *g)).sum::<f64>();
    let fetches = |g: GoodId, n: f64| price(all, board, w.town, g).map_or(0.0, |p| p * n);
    let sells = out.makes.iter().map(|(g, n)| (*g, n - within(g), fetches(*g, n - within(g)))).collect();
    let (comes, goes, worth) = (through(&takes), through(&out.makes), out.makes.iter().map(|(g, n)| fetches(*g, *n)).sum());
    // A furnace may burn what it makes itself, and that has not come in.
    Gate { comes, goes, burns: out.burns.min(comes), sells, worth_of_all: worth, ..out }
}
