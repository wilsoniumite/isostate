//! Where water goes. Finds the way down from every point, over the rim of every hollow,
//! to wherever water ends.
//!
//! The water is let in from below. Starting at the sea, the lowest point on the edge of
//! what is already flooded is taken next, again and again (priority flood: Barnes, Lehman
//! and Mulla 2014). A point lower than the one it is reached from lies in a hollow, and
//! the level at which it was reached is the level of the hollow's rim. Every point gets
//! one neighbour to flow to, and the list of all points is laid out so that each comes
//! after the one it flows into, catchment by catchment (Braun and Willett 2013). Walking
//! that list forwards goes from the sea to the ridges; walking it backwards follows the
//! rain down.

use crate::Net;
use crate::place::far_km;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::ops::Range;

pub(crate) const NONE: u32 = u32::MAX;

/// A river stays in its bed unless another way is steeper by more than this.
const STAYS: f64 = 1.25;

/// The ways of water over a piece of ground.
pub(crate) struct Drains {
    /// The point each one flows into; itself where water ends.
    pub down: Vec<u32>,
    /// The height water stands at: the ground, or the rim of the hollow over it.
    pub level: Vec<f64>,
    /// Every point that is not an end, after the one it flows into. Whole catchments
    /// stand together.
    pub order: Vec<u32>,
    /// Where each point stands in `order`; `NONE` for the ends.
    pub at: Vec<u32>,
    /// Where each catchment begins in `order`, and one more for the end of the last.
    trees: Vec<u32>,
    /// For each place in `order`, the hollow it lies in, or `NONE`. Hollows are numbered
    /// in the order of their catchments.
    pub pool: Vec<u32>,
    pub pools: Vec<Pool>,
    /// How many hollows stand before each catchment, and one more.
    tree_pools: Vec<u32>,
}

/// A hollow, filled to its rim.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pool {
    pub level: f64,
    /// Where it runs over: a place in `order`, or `NONE` if straight into an end.
    pub mouth: u32,
}

/// A stretch of `order` holding whole catchments, and the hollows in them.
#[derive(Clone, Debug)]
pub(crate) struct Stretch {
    pub cells: Range<usize>,
    pub pools: Range<usize>,
}

/// Heights as whole numbers, a hundredth of a millimetre each, so that they can be put in
/// order quickly and the same everywhere. The number of the point settles a tie.
fn rank(height_m: f64) -> u32 {
    ((height_m + 20_000.0) * 1.0e5) as u32
}
pub(crate) fn key(height_m: f64, p: usize) -> u64 {
    (rank(height_m) as u64) << 32 | p as u64
}
pub(crate) fn point_of(key: u64) -> usize {
    (key & 0xffff_ffff) as usize
}

/// Floods the ground from its ends. `out` marks the ends (the sea, or any other place where
/// water goes no further), and `top` gives heights, for an end the height water stands at
/// there. `keeps` are the ways of before, which a river leaves only for a clearly steeper
/// one. `bias` makes a way from one point to a neighbour more or less inviting.
pub(crate) fn flood(
    net: &Net,
    radius_km: f64,
    top: &[f64],
    out: &[bool],
    keeps: Option<&[u32]>,
    bias: impl Fn(usize, usize) -> f64 + Sync,
) -> Drains {
    let n = net.len();
    // Ground without any end, a planet with no sea, drains to its lowest point.
    let lone = if out.iter().any(|o| *o) { None } else { (0..n).min_by_key(|p| key(top[*p], *p)) };
    let ends = |p: usize| out[p] || lone == Some(p);

    let mut level = top.to_vec();
    let mut from = vec![NONE; n];
    let mut seen: Vec<bool> = (0..n).map(&ends).collect();
    let mut edge: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
    let mut hollow: VecDeque<u32> = VecDeque::new();
    for p in 0..n {
        if ends(p) && net.around(p).iter().any(|o| !ends(*o as usize)) {
            edge.push(Reverse(key(top[p], p)));
        }
    }
    loop {
        let c = match hollow.pop_front() {
            Some(c) => c as usize,
            None => match edge.pop() {
                Some(Reverse(k)) => point_of(k),
                None => break,
            },
        };
        for o in net.around(c) {
            let q = *o as usize;
            if seen[q] {
                continue;
            }
            seen[q] = true;
            from[q] = c as u32;
            if top[q] <= level[c] {
                level[q] = level[c];
                hollow.push_back(q as u32);
            } else {
                edge.push(Reverse(key(top[q], q)));
            }
        }
    }

    // On a slope water takes the steepest way; in a hollow it goes back the way the flood
    // came, which leads over the rim. A step always goes to a lower level, or at the same
    // level to a point flooded earlier, so no water goes round in a ring.
    let down: Vec<u32> = (0..n)
        .into_par_iter()
        .map(|p| {
            if ends(p) || from[p] == NONE {
                return p as u32;
            }
            if level[p] > top[p] {
                return from[p];
            }
            let mine = rank(level[p]);
            let (mut best, mut steepest) = (from[p], 0.0);
            for o in net.around(p) {
                let q = *o as usize;
                if rank(level[q]) >= mine {
                    continue;
                }
                let mut fall = (level[p] - level[q]) / far_km(net, radius_km, p, q) * bias(p, q);
                if keeps.is_some_and(|k| k[p] == *o) {
                    fall *= STAYS;
                }
                if fall > steepest {
                    steepest = fall;
                    best = *o;
                }
            }
            best
        })
        .collect();

    lay_in_order(n, ends, top, level, down)
}

fn lay_in_order(n: usize, ends: impl Fn(usize) -> bool, top: &[f64], level: Vec<f64>, down: Vec<u32>) -> Drains {
    // Who flows into each point, listed one after the other.
    let mut starts = vec![0u32; n + 1];
    for p in 0..n {
        if down[p] as usize != p {
            starts[down[p] as usize + 1] += 1;
        }
    }
    for p in 0..n {
        starts[p + 1] += starts[p];
    }
    let mut next = starts.clone();
    let mut comes = vec![0u32; starts[n] as usize];
    for p in 0..n {
        let d = down[p] as usize;
        if d != p {
            comes[next[d] as usize] = p as u32;
            next[d] += 1;
        }
    }
    drop(next);

    let mut order: Vec<u32> = Vec::with_capacity(comes.len());
    let mut at = vec![NONE; n];
    let mut trees: Vec<u32> = Vec::new();
    let mut stack: Vec<u32> = Vec::new();
    for p in 0..n {
        // The foot of a catchment: whatever flows straight into an end.
        if ends(p) || !(down[p] as usize == p || ends(down[p] as usize)) {
            continue;
        }
        trees.push(order.len() as u32);
        stack.push(p as u32);
        while let Some(q) = stack.pop() {
            let q = q as usize;
            at[q] = order.len() as u32;
            order.push(q as u32);
            stack.extend_from_slice(&comes[starts[q] as usize..starts[q + 1] as usize]);
        }
    }
    trees.push(order.len() as u32);

    let mut pool = vec![NONE; order.len()];
    let mut spills = vec![NONE; order.len()];
    let mut pools: Vec<Pool> = Vec::new();
    let mut tree_pools: Vec<u32> = Vec::with_capacity(trees.len());
    for t in 0..trees.len() - 1 {
        tree_pools.push(pools.len() as u32);
        for i in trees[t] as usize..trees[t + 1] as usize {
            let p = order[i] as usize;
            if level[p] <= top[p] {
                continue;
            }
            let mouth = at[down[p] as usize];
            pool[i] = if mouth != NONE && pool[mouth as usize] != NONE {
                pool[mouth as usize]
            } else if mouth != NONE && spills[mouth as usize] != NONE {
                spills[mouth as usize]
            } else {
                let id = pools.len() as u32;
                pools.push(Pool { level: level[p], mouth });
                if mouth != NONE {
                    spills[mouth as usize] = id;
                }
                id
            };
        }
    }
    tree_pools.push(pools.len() as u32);
    Drains { down, level, order, at, trees, pool, pools, tree_pools }
}

impl Drains {
    /// Parts the list into stretches of whole catchments, each large enough to be worth
    /// a hand of its own. No water passes between two stretches.
    pub fn stretches(&self) -> Vec<Stretch> {
        const LEAST: usize = 8192;
        let mut all = Vec::new();
        let mut from = 0;
        for t in 1..self.trees.len() {
            let cells = self.trees[from] as usize..self.trees[t] as usize;
            if cells.len() >= LEAST || (t + 1 == self.trees.len() && !cells.is_empty()) {
                let pools = self.tree_pools[from] as usize..self.tree_pools[t] as usize;
                all.push(Stretch { cells, pools });
                from = t;
            }
        }
        all
    }

    /// The ends first, then everything else, each after the one it flows into.
    pub fn whole_order(&self) -> Vec<u32> {
        let ends = (0..self.down.len() as u32).filter(|p| self.at[*p as usize] == NONE);
        ends.chain(self.order.iter().copied()).collect()
    }
}

/// Which points are sea: ground below its level that is joined to open water. A small
/// hollow below the level of the sea, cut off from it, is a dry basin or a lake and no
/// sea; a large one is an inland sea.
pub(crate) fn sea_of(net: &Net, height: &[f64], sea_m: f64, least_km2: f64) -> Vec<bool> {
    let n = net.len();
    let mut sea = vec![false; n];
    let mut seen: Vec<bool> = height.iter().map(|h| *h >= sea_m).collect();
    let mut largest: (f64, Vec<u32>) = (0.0, Vec::new());
    for p in 0..n {
        if seen[p] {
            continue;
        }
        seen[p] = true;
        let mut water = vec![p as u32];
        let mut km2 = 0.0;
        let mut i = 0;
        while i < water.len() {
            let c = water[i] as usize;
            i += 1;
            km2 += net.area_km2[c] as f64;
            for o in net.around(c) {
                if !seen[*o as usize] {
                    seen[*o as usize] = true;
                    water.push(*o);
                }
            }
        }
        if km2 >= least_km2 {
            for c in &water {
                sea[*c as usize] = true;
            }
        }
        if km2 > largest.0 {
            largest = (km2, water);
        }
    }
    // The largest water there is counts as sea however small it is.
    for c in &largest.1 {
        sea[*c as usize] = true;
    }
    sea
}

/// Parts a list along ranges that follow one another without gaps, so that each part can
/// be worked on at the same time as the others.
pub(crate) fn part<'a, T>(mut list: &'a mut [T], ranges: impl Iterator<Item = Range<usize>>) -> Vec<&'a mut [T]> {
    let mut parts = Vec::new();
    let mut done = 0;
    for r in ranges {
        let (_, rest) = std::mem::take(&mut list).split_at_mut(r.start - done);
        let (mine, rest) = rest.split_at_mut(r.len());
        parts.push(mine);
        list = rest;
        done = r.end;
    }
    parts
}
