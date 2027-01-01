//! One sweep outward over the packed net, by the cheapest first.
//!
//! At each corner a load can stand in several ways: on the ground, or in a vehicle of each
//! family that comes there. Taking it off or putting it on costs what the carriers ask for
//! it, so a change from cart to barge is paid where it happens, and a load that can stay
//! in its cart stays there.

use crate::Ways;
use crate::fares::Fares;
use crate::pack::{NOWHERE, OPEN, Pack, Weight, weigh_link};
use crate::queue::{FAR, Queue, whole};
use crate::{Route, given::DOOR_M};
use base::*;

/// How a load came to where it stands.
#[derive(Clone, Copy, Debug)]
enum By {
    Unseen,
    /// It began there, or came there with this one of the joins given.
    Join(u32),
    /// Taken off, or put on, at the same corner. The state before.
    Handled(u32),
    /// Along a stretch, from this state.
    Went { from: u32, along: u32 },
}

pub(crate) struct Swept<'a> {
    pack: &'a Pack,
    fares: &'a Fares,
    /// States of one corner: one for each family, and the ground last.
    wide: usize,
    cost: Vec<u64>,
    by: Vec<By>,
}

/// A way on to the packed net from somewhere beside it, or off it.
#[derive(Clone, Debug)]
pub(crate) struct Join {
    pub node: NodeId,
    /// The family of vehicle it is in; None on the ground.
    pub family: Option<u8>,
    pub cost: f64,
    pub km: f64,
    pub hours: f64,
    pub loads: u32,
    pub links: Vec<(LinkId, bool)>,
    /// The part of the first of these that is gone along, where one comes on to it from beside.
    pub part: f64,
}

impl Join {
    /// Standing at a node, on the ground, for nothing.
    pub fn at(node: NodeId) -> Join { Join { node, family: None, cost: 0.0, km: 0.0, hours: 0.0, loads: 0, links: Vec::new(), part: 1.0 } }
}

impl<'a> Swept<'a> {
    /// Sweeps from the joins until every one of the corners in `to` is reached, or until
    /// nothing below `most` is left. `to` may be empty: then only `most` ends it.
    pub fn from(pack: &'a Pack, fares: &'a Fares, joins: &[Join], to: &[u32], most: u64) -> Swept<'a> {
        let wide = fares.families + 1;
        let n = pack.corners.len() * wide;
        let mut s = Swept { pack, fares, wide, cost: vec![u64::MAX; n], by: vec![By::Unseen; n] };
        let mut queue: Queue<u32> = Queue::new();
        for (i, j) in joins.iter().enumerate() {
            let Some(c) = pack.corner(j.node) else { continue };
            s.reach(&mut queue, s.state(c, j.family), whole(j.cost), By::Join(i as u32));
        }
        let mut wanted = vec![false; if to.is_empty() { 0 } else { pack.corners.len() }];
        let mut left = 0usize;
        for c in to {
            if !std::mem::replace(&mut wanted[*c as usize], true) { left += 1; }
        }
        while let Some((cost, at)) = queue.take() {
            if s.cost[at as usize] != cost { continue; }
            if cost >= most { break; }
            let (corner, standing) = (at / wide as u32, at as usize % wide);
            let on_ground = standing == wide - 1;
            if on_ground && !to.is_empty() && std::mem::replace(&mut wanted[corner as usize], false) {
                left -= 1;
                if left == 0 { break; }
            }
            let bare = pack.corners[corner as usize].bare;
            let mut off = f64::INFINITY;
            for k in pack.from(corner) {
                let t = pack.stretch(k);
                let fare = fares.of(t.kind);
                if !fare.runs { continue; }
                let family = fares.family(t.kind);
                if on_ground {
                    let next = cost + whole(fares.load(t.kind, bare));
                    s.reach(&mut queue, s.state(corner, Some(family as u8)), next, By::Handled(at));
                } else if family == standing {
                    off = off.min(fares.load(t.kind, bare));
                    let next = cost + whole(fares.along(t.kind, &t.weight));
                    s.reach(&mut queue, t.to * wide as u32 + standing as u32, next, By::Went { from: at, along: k as u32 });
                }
            }
            // It came by a way that ends here and is not in the pack: a lane from a gate.
            if !on_ground && !off.is_finite() { off = fares.handling(standing); }
            if !on_ground && off.is_finite() {
                s.reach(&mut queue, s.state(corner, None), cost + whole(off), By::Handled(at));
            }
        }
        s
    }

    #[inline]
    fn state(&self, corner: u32, family: Option<u8>) -> u32 {
        corner * self.wide as u32 + family.map_or(self.wide as u32 - 1, |f| f as u32)
    }

    #[inline]
    fn reach(&mut self, queue: &mut Queue<u32>, at: u32, cost: u64, by: By) {
        if cost < self.cost[at as usize] && cost < FAR {
            self.cost[at as usize] = cost;
            self.by[at as usize] = by;
            queue.put(cost, at);
        }
    }

    /// Pounds to have a load standing at a corner; None where it never came.
    pub fn cost(&self, corner: u32, family: Option<u8>) -> Option<f64> {
        let c = self.cost[self.state(corner, family) as usize];
        (c != u64::MAX).then(|| c as f64 / 1.0e6)
    }

    /// The whole way to a corner, told from its beginning, and the part of its first link that is gone along.
    pub fn route(&self, corner: u32, family: Option<u8>, joins: &[Join]) -> Option<(Route, f64)> {
        let mut at = self.state(corner, family);
        let part;
        let mut r = Route { tonne: self.cost(corner, family)?, ..Route::default() };
        let (mut km, mut hours, mut loads) = (0.0f64, 0.0f64, 0u32);
        // Gone back from the end; what each step passes is put in reversed and turned round
        // when the beginning is reached.
        loop {
            match self.by[at as usize] {
                By::Unseen => return None,
                By::Handled(before) => {
                    // Onto a vehicle: one loading more. Off it again belongs to the same.
                    let on = at as usize % self.wide != self.wide - 1;
                    let vehicle = if on { at } else { before };
                    if on { loads += 1; }
                    hours += self.handling(vehicle);
                    at = before;
                }
                By::Went { from, along } => {
                    let t = self.pack.stretch(along as usize);
                    km += t.weight.km as f64;
                    hours += self.fares.hours(t.kind, &t.weight);
                    r.links.extend(self.pack.links_of(t).iter().rev().copied());
                    at = from;
                }
                By::Join(i) => {
                    let j = joins.get(i as usize)?;
                    km += j.km;
                    hours += j.hours;
                    loads += j.loads;
                    r.links.extend(j.links.iter().rev().copied());
                    part = j.part;
                    break;
                }
            }
        }
        r.links.reverse();
        r.km = km as f32;
        r.hours = hours as f32;
        r.changes = loads.saturating_sub(1).min(255) as u8;
        Some((r, part))
    }

    /// Hours to get on or off at a corner, by the quickest of the ways that this vehicle
    /// takes from there.
    fn handling(&self, vehicle: u32) -> f64 {
        let (corner, family) = (vehicle / self.wide as u32, vehicle as usize % self.wide);
        let hours = self.pack.from(corner)
            .map(|k| self.pack.stretch(k).kind)
            .filter(|k| self.fares.of(*k).runs && self.fares.family(*k) == family)
            .map(|k| self.fares.of(k).hours_load)
            .fold(f64::INFINITY, f64::min);
        if hours.is_finite() { hours } else { 0.0 }
    }
}

// ---------------------------------------------------------------- beside the packed net

/// From a node that is no corner, or a spot beside a way, on to the packed net. Goes
/// outward from the seeds along the links that were boiled away, until corners stand all
/// round. With `back` the load comes the other way, from the corners to the seeds.
///
/// Gives the ways to corners first, and after them those to nodes in between.
pub(crate) fn onto_net(w: &Ways, pack: &Pack, fares: &Fares, seeds: Vec<Join>, back: bool) -> (Vec<Join>, Vec<Join>) {
    let mut open = seeds;
    let (mut corners, mut between): (Vec<Join>, Vec<Join>) = (Vec::new(), Vec::new());
    // The gates and junctions between two corners are few; so a plain list will do.
    const MOST: usize = 600;
    while corners.len() + between.len() < MOST {
        let Some(i) = (0..open.len()).min_by(|a, b| {
            let (x, y) = (&open[*a], &open[*b]);
            x.cost.total_cmp(&y.cost).then(x.node.cmp(&y.node)).then(x.family.cmp(&y.family))
        }) else { break };
        let j = open.swap_remove(i);
        let seen = |list: &[Join]| list.iter().any(|o| o.node == j.node && o.family == j.family);
        if seen(&corners) || seen(&between) { continue; }
        if pack.corner(j.node).is_some() {
            corners.push(j);
            continue;
        }
        let Some(node) = w.nodes.get(j.node) else { continue };
        for l in &node.links {
            let link = &w.links[*l];
            let kind = link.kind.0 as u16;
            let fare = *fares.of(kind);
            if link.closed.is_some() || !fare.runs { continue; }
            let family = fares.family(kind) as u8;
            // Off whatever it is in and on to this.
            let handled = if j.family == Some(family) { 0.0 } else if j.family.is_none() { 1.0 } else { 2.0 };
            let out = link.ends[0] == j.node;
            let forth = out != back;
            let weight = weigh_link(link, forth);
            let mut next = j.clone();
            next.node = link.other_end(j.node);
            next.family = Some(family);
            next.cost += handled * fares.load(kind, false) + fares.along(kind, &weight);
            next.km += weight.km as f64;
            next.hours += handled * fare.hours_load + fares.hours(kind, &weight);
            // Coming back, the first of the two is taking off, which is no loading.
            next.loads += u32::from(handled > if back { 1.0 } else { 0.0 });
            next.links.push((*l, forth));
            open.push(next);
        }
        between.push(j);
    }
    (corners, between)
}

/// Ways on to the net from a node.
pub(crate) fn from_node(w: &Ways, pack: &Pack, fares: &Fares, node: NodeId, back: bool) -> Vec<Join> {
    let begin = Join::at(node);
    if pack.corner(node).is_some() { return vec![begin]; }
    let Some(at) = w.nodes.get(node).map(|n| n.at) else { return Vec::new() };
    let mut seeds = vec![begin];
    seeds.extend(on_foot(w, pack, fares, at, back));
    onto_net(w, pack, fares, seeds, back).0
}

/// Over open ground to the nearest corner that lies there.
pub(crate) fn on_foot(w: &Ways, pack: &Pack, fares: &Fares, at: Spot, back: bool) -> Option<Join> {
    let fare = *fares.of(OPEN);
    let (corner, from_corner) = pack.over_ground(w, at)?;
    if !fare.runs || corner == NOWHERE { return None; }
    let weight: Weight = if back { from_corner } else { from_corner.back() };
    // To the door of a place the load is carried without being put down again.
    let near = (weight.km as f64) * 1000.0 <= DOOR_M.value;
    Some(Join {
        node: pack.corners[corner as usize].node,
        family: if near { None } else { Some(fares.family(OPEN) as u8) },
        cost: fares.along(OPEN, &weight) + if near { 0.0 } else { fares.load(OPEN, false) },
        km: weight.km as f64,
        hours: fares.far(&weight) * fare.hours_km + if near { 0.0 } else { fare.hours_load },
        loads: u32::from(!near && !back),
        links: Vec::new(),
        part: 1.0,
    })
}
