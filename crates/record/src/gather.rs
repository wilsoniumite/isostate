//! Everything on the board at the end of a month, read once, and added up by town and for
//! the whole region.

use crate::pack::is_pairs;
use crate::place::{self, Level};
use crate::{At, Empty, Measure, Over, Sight, Sum, measures, pairs};
use base::*;
use rayon::prelude::*;

/// The figures of one measure. "Not a number" stands where there is none.
#[derive(Default)]
pub(crate) struct Figures {
    pub places: Vec<f32>,
    pub towns: Vec<f32>,
    pub whole: Vec<f32>,
    pub pairs: Vec<(u64, f32)>,
}

impl Figures {
    pub fn level(&self, level: Level) -> &[f32] {
        match level {
            Level::Place => &self.places,
            Level::Town => &self.towns,
            Level::Whole => &self.whole,
        }
    }
}

/// In the order of the measures. Those made of two others stay empty.
pub(crate) fn gather(s: &Sight) -> Vec<Figures> {
    let list = measures();
    let mut all: Vec<Figures> = list.par_iter().map(|m| if m.two.is_some() { Figures::default() } else { read(m, s) }).collect();
    let homes = Homes::of(s);
    let sums: Vec<(Vec<f32>, Vec<f32>)> = list.par_iter().enumerate().map(|(i, m)| {
        if m.two.is_some() { return Default::default(); }
        let weights = match m.places {
            Sum::WeighedBy(key) => list.iter().position(|w| w.key == key && w.over == m.over && w.two.is_none()).map(|w| &all[w].places[..]),
            _ => None,
        };
        let towns = homes.of_places(m.over).map_or(Vec::new(), |home| {
            sum(m, &all[i].places, weights, place::size(m.over, Level::Town, s).1, |i| home.get(i).copied().unwrap_or(NOWHERE) as usize)
        });
        // What was read for the whole region at once is not added up again.
        let whole = if !all[i].whole.is_empty() { Vec::new() } else {
            // A ware of all towns stands in one row; tracts and works stand in one row all of
            // them.
            let by_row = matches!(m.over, Over::TownWares | Over::TownIdeas | Over::Livings);
            let cols = place::size(m.over, Level::Place, s).1.max(1);
            sum(m, &all[i].places, weights, place::size(m.over, Level::Whole, s).1, |i| if by_row { i / cols } else { 0 })
        };
        (towns, whole)
    }).collect();
    for (figures, (towns, whole)) in all.iter_mut().zip(sums) {
        figures.towns = towns;
        if !whole.is_empty() { figures.whole = whole; }
    }
    all
}

fn read(m: &Measure, s: &Sight) -> Figures {
    let mut out = Figures::default();
    if is_pairs(m, Level::Place) {
        (m.read)(s, &mut |at, v| {
            let At::Between(from, to, ware) = at else { return };
            if let Some(key) = pairs::key(from, to, ware).filter(|_| v.is_finite() && v != 0.0) { out.pairs.push((key, v)); }
        });
        out.pairs.sort_unstable_by_key(|p| p.0);
        // Two loads on one road are one flow.
        out.pairs.dedup_by(|later, first| later.0 == first.0 && { first.1 += later.1; true });
        return out;
    }
    let (rows, cols) = place::size(m.over, Level::Place, s);
    out.places = vec![f32::NAN; rows * cols];
    (m.read)(s, &mut |at, v| {
        if !v.is_finite() { return; }
        let Some(cell) = place::find(m.over, at) else { return };
        match cell.level {
            Level::Place if cell.row < rows && cell.col < cols => out.places[cell.row * cols + cell.col] = v,
            Level::Whole => {
                let many = place::size(m.over, Level::Whole, s).1;
                if out.whole.is_empty() { out.whole = vec![f32::NAN; many]; }
                if let Some(w) = out.whole.get_mut(cell.col) { *w = v; }
            }
            _ => {}
        }
    });
    out
}

const NOWHERE: u32 = u32::MAX;

/// The town each tract, works, group and bank belongs to.
struct Homes { tracts: Vec<u32>, works: Vec<u32>, groups: Vec<u32>, banks: Vec<u32> }

impl Homes {
    fn of(s: &Sight) -> Homes {
        Homes {
            tracts: s.board.tracts.rows().iter().map(|t| t.market.map_or(NOWHERE, |m| m.0)).collect(),
            works: s.board.works.rows().iter().map(|w| w.town.0).collect(),
            groups: s.board.groups.rows().iter().map(|g| g.town.0).collect(),
            banks: s.board.banks.rows().iter().map(|b| b.town.0).collect(),
        }
    }
    fn of_places(&self, over: Over) -> Option<&[u32]> {
        match over {
            Over::Tracts => Some(&self.tracts),
            Over::Works => Some(&self.works),
            Over::Groups => Some(&self.groups),
            Over::Banks => Some(&self.banks),
            _ => None,
        }
    }
}

/// What has come together so far for one town or ware.
#[derive(Clone, Copy, Default)]
pub(crate) struct Heap { sum: f64, weighed: f64, weight: f64, many: u32 }

impl Heap {
    /// `weight` is what the figure counts for. Where there is none of something the figure
    /// is nought and counts as well: a town in which nobody has pipes lowers the mean.
    pub fn add(&mut self, m: &Measure, v: f32, weight: f32) {
        let weight = if weight.is_finite() { weight.max(0.0) as f64 } else { 0.0 };
        if v.is_nan() {
            if m.empty == Empty::Nought { self.weight += weight; }
            return;
        }
        self.sum += v as f64;
        self.weighed += v as f64 * weight;
        self.weight += weight;
        self.many += 1;
    }
    pub fn end(&self, rule: Sum) -> f32 {
        if self.many == 0 { return f32::NAN; }
        (match rule {
            Sum::Add => self.sum,
            Sum::WeighedBy(_) if self.weight > 0.0 => self.weighed / self.weight,
            // With nothing to weigh by, everybody counts the same.
            Sum::Mean | Sum::WeighedBy(_) => self.sum / self.many as f64,
            Sum::Last => return f32::NAN,
        }) as f32
    }
}

/// Adds places up into so many heaps; `of` says into which each of them goes.
fn sum(m: &Measure, v: &[f32], weights: Option<&[f32]>, many: usize, of: impl Fn(usize) -> usize) -> Vec<f32> {
    if m.places == Sum::Last || many == 0 { return vec![f32::NAN; many]; }
    let mut heaps = vec![Heap::default(); many];
    for (i, v) in v.iter().enumerate() {
        let weight = weights.and_then(|w| w.get(i)).copied().unwrap_or(f32::NAN);
        if v.is_nan() && weight.is_nan() { continue; }
        if let Some(h) = heaps.get_mut(of(i)) { h.add(m, *v, weight); }
    }
    heaps.iter().map(|h| h.end(m.places)).collect()
}
