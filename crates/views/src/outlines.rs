//! The outline of many tracts together: the land that sells in one town, or that one kind
//! of owner holds. Neighbours have the very same corners along the border they share, so an
//! edge that is there twice, once each way, lies inside; the others are the outline.

use base::*;
use land::{Land, Tract};
use rayon::prelude::*;
use scene::Colour;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// A tract that belongs to no area.
pub(crate) const NO_AREA: u32 = u32::MAX;

type Edge = (u32, Spot, Spot);
/// From corner to corner.
type Side = (Spot, Spot);

/// The sides of each tract that no other shares, along the end of the region, and for which land that is.
static ENDS: Mutex<Option<(u64, Arc<Vec<Vec<Side>>>)>> = Mutex::new(None);

/// They stay as they are until a tract is cut in two.
fn ends(land: &Land) -> Arc<Vec<Vec<Side>>> {
    let name = land.tracts.rows().iter().fold(land.tracts.len() as u64, |n, t| n.rotate_left(5).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ t.key.0 ^ ((t.area_m2 as u64) << 1) ^ t.into.len() as u64);
    if let Ok(last) = ENDS.lock()
        && let Some((n, ends)) = last.as_ref()
        && *n == name
    {
        return ends.clone();
    }
    let ends = Arc::new(land.tracts.rows().par_iter().map(|t| if t.into.is_empty() { rim(land, t, &|_| true) } else { Vec::new() }).collect());
    if let Ok(mut last) = ENDS.lock() { *last = Some((name, Arc::clone(&ends))); }
    ends
}

/// Rings round every area. `area` says for each tract, by its number, which area it belongs
/// to. Only edges between two areas are followed, and those along the sea and the end of the
/// region: the outlines are closed.
///
/// While the years run this is done again for every month that is shown, over sixty thousand
/// tracts of some seventy corners. So the tracts are shared out among the threads, and none
/// of it looks anything up twice.
pub(crate) fn rings(land: &Land, area: &[u32], ink: &dyn Fn(u32) -> Colour) -> Vec<(Ring, Colour)> {
    let of = |t: TractId| area.get(t.index()).copied().unwrap_or(NO_AREA);
    let tracts: Vec<(u32, TractId, &Tract)> = land.in_use().map(|(id, t)| (of(id), id, t)).filter(|t| t.0 != NO_AREA && t.2.edge.0.len() >= 3).collect();
    let ends = ends(land);
    let sides = |mine: u32, id: TractId, t: &Tract| -> Vec<Edge> {
        // Mostly every neighbour is in the same area, and what none of them shares is known from the last time.
        let own = |s: &Side| (mine, s.0, s.1);
        if t.beside.iter().all(|b| of(b.tract) == mine) { ends[id.index()].iter().map(own).collect() } else { rim(land, t, &|o| of(o) == mine).iter().map(own).collect() }
    };
    let mut edges: Vec<Edge> = tracts.par_iter().map(|(mine, id, t)| sides(*mine, *id, t)).collect::<Vec<_>>().concat();
    edges.par_sort_unstable();
    // Each edge goes on from where another ends, inside the same area.
    let next: Vec<u32> = edges.par_iter().map(|e| edges.partition_point(|o| (o.0, o.1) < (e.0, e.2)) as u32).collect();
    let mut used = vec![false; edges.len()];
    let mut out = Vec::new();
    for first in 0..edges.len() {
        if used[first] { continue; }
        let mine = edges[first].0;
        let mut ring = vec![edges[first].1];
        let mut at = first;
        loop {
            used[at] = true;
            let end = edges[at].2;
            if end == ring[0] { break; }
            ring.push(end);
            // Two rings can touch in one corner; either way out closes in the end.
            let from = next[at] as usize;
            match (from..edges.len()).take_while(|i| edges[*i].0 == mine && edges[*i].1 == end).find(|i| !used[*i]) {
                Some(n) => at = n,
                // No ring: closed as one it would be a straight stroke across the land.
                None => { ring.clear(); break }
            }
        }
        if ring.len() >= 3 { out.push((Ring(ring), ink(mine))); }
    }
    out
}

/// The sides of a tract that none of these neighbours shares. Each is looked at: by how long the borders are it
/// cannot be told whether any is left, for they were measured on the crooked net, and a short side at the end of the
/// region was lost.
fn rim(land: &Land, tract: &Tract, with: &dyn Fn(TractId) -> bool) -> Vec<Side> {
    let p = &tract.edge.0;
    // The tract's own edges in small drawers, so that an edge of a neighbour finds its twin
    // at the first look or the second.
    let size = (p.len() * 2).next_power_of_two();
    let drawer = |a: Spot, b: Spot| ((a.x as u32).wrapping_mul(0x9e37_79b1) ^ (a.y as u32).wrapping_mul(0x85eb_ca77) ^ (b.x as u32).wrapping_mul(0xc2b2_ae3d) ^ b.y as u32) as usize & (size - 1);
    let mut drawers = vec![u32::MAX; size];
    let edge = |i: usize| (p[i], p[(i + 1) % p.len()]);
    for i in 0..p.len() {
        let (a, b) = edge(i);
        let mut at = drawer(a, b);
        while drawers[at] != u32::MAX { at = (at + 1) & (size - 1); }
        drawers[at] = i as u32;
    }
    let mut inside = vec![false; p.len()];
    for b in tract.beside.iter().filter(|b| with(b.tract)) {
        let q = &land.tracts[b.tract].edge.0;
        for i in 0..q.len() {
            // A neighbour goes along the shared border the other way.
            let (to, from) = (q[i], q[(i + 1) % q.len()]);
            let mut at = drawer(from, to);
            while drawers[at] != u32::MAX {
                let k = drawers[at] as usize;
                if edge(k) == (from, to) { inside[k] = true; }
                at = (at + 1) & (size - 1);
            }
        }
    }
    (0..p.len()).filter(|i| !inside[*i]).map(edge).filter(|e| e.0 != e.1).collect()
}

/// A tint for each area so that no two that touch have the same, the older one choosing
/// first. A town keeps its tint while its neighbours come and go, unless an older one moves
/// in beside it.
pub(crate) fn tints(land: &Land, area: &[u32]) -> BTreeMap<u32, usize> {
    let of = |t: TractId| area.get(t.index()).copied().unwrap_or(NO_AREA);
    let mut touch: Vec<(u32, u32)> = Vec::new();
    let mut all: Vec<u32> = Vec::new();
    for (id, tract) in land.in_use() {
        let mine = of(id);
        if mine == NO_AREA { continue; }
        all.push(mine);
        touch.extend(tract.beside.iter().map(|b| of(b.tract)).filter(|o| *o != NO_AREA && *o < mine).map(|o| (mine, o)));
    }
    all.sort_unstable();
    all.dedup();
    touch.sort_unstable();
    touch.dedup();
    let mut tint: BTreeMap<u32, usize> = BTreeMap::new();
    for a in all {
        let begins = touch.partition_point(|t| t.0 < a);
        let mut taken = [false; crate::colour::TINTS_THERE_ARE];
        for (_, o) in touch[begins..].iter().take_while(|t| t.0 == a) {
            if let Some(n) = tint.get(o) { taken[*n] = true; }
        }
        let own = (Key(11).and(a as u64).0 % taken.len() as u64) as usize;
        let free = (0..taken.len()).map(|i| (own + i) % taken.len()).find(|i| !taken[*i]).unwrap_or(own);
        tint.insert(a, free);
    }
    tint
}

/// A figure drawn as a ring: two strokes that cross, for a hole that found nothing.
pub(crate) fn cross(at: Spot, across_m: f64) -> Ring {
    let (a, b) = (across_m / 2.0, across_m / 9.0);
    let (x, y) = at.m();
    // The outline of a plus, turned by an eighth.
    let plus = [(b, b), (b, a), (-b, a), (-b, b), (-a, b), (-a, -b), (-b, -b), (-b, -a), (b, -a), (b, -b), (a, -b), (a, b)];
    let turn = std::f64::consts::FRAC_1_SQRT_2;
    Ring(plus.iter().map(|(u, v)| Spot::from_m(x + (u - v) * turn, y + (u + v) * turn)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use land::Beside;

    /// Two fields at the end of the region that sell in one town. Their common border was measured on the crooked net, and is longer than all that is left of the smooth outline of either:
    /// the outline goes round both all the same, and comes back to where it began.
    #[test]
    fn an_outline_has_its_side_at_the_end_of_the_region() {
        let mut land = Land::default();
        for (n, other) in [(0, 1), (1, 0)] {
            let edge = Ring::rectangle(Spot::from_m(4000.0 * n as f64, 0.0), 4000.0, 4000.0, 0.0);
            land.tracts.add(Tract {
                key: Key(n as u64), middle: edge.middle(), edge, area_m2: 16_000_000, beside: vec![Beside { tract: TractId(other), border_m: 20_000.0, over: None }], rock: RockId(0), soil: 0.0, slope: 0.0,
                height_m: 0.0, wet: 0.0, warmth_c: [0.0; 12], rain_mm: [0.0; 12], river: None, by_sea: false, old_land: 0, held: Vec::new(), homes: Vec::new(), from: None, since: Day(0), into: Vec::new(),
            });
        }
        let round = |area: &[u32]| rings(&land, area, &|_| [0.0; 4]).into_iter().map(|r| (r.0.0.len(), r.0.round_m().round())).collect::<Vec<_>>();
        assert_eq!(round(&[7, 7]), [(6, 24_000.0)]);
        assert_eq!(round(&[7, 8]), [(4, 16_000.0); 2]);
    }
}
