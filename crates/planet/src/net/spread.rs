//! How something spreads from where it is over the net: nearness, and evening out.

use super::LOT;
use super::arrow::far;
use crate::Net;
use rayon::prelude::*;

/// The nearest of many places, and how far it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Near {
    /// Which of the places that were given; `Near::NONE` where none is in reach.
    pub from: u32,
    pub km: f32,
}

impl Near {
    pub const NONE: u32 = u32::MAX;
    pub fn is_some(self) -> bool { self.from != Near::NONE }
}

/// For every point the nearest of some places within a reach. `goes` says from which
/// point to which neighbour the search may step.
pub(crate) fn nearness(net: &Net, radius_km: f64, places: &[u32], reach_km: f64, goes: impl Fn(usize, usize) -> bool) -> Vec<Near> {
    let mut near = vec![Near { from: Near::NONE, km: f32::INFINITY }; net.len()];
    let mut front: Vec<u32> = Vec::with_capacity(places.len());
    for (i, p) in places.iter().enumerate() {
        if !near[*p as usize].is_some() {
            near[*p as usize] = Near { from: i as u32, km: 0.0 };
            front.push(*p);
        }
    }
    let mut next = Vec::new();
    while !front.is_empty() {
        for p in &front {
            let from = near[*p as usize].from;
            let place = net.arrow(places[from as usize] as usize);
            for q in net.around(*p as usize) {
                let q = *q as usize;
                let km = (far(place, net.arrow(q)) * radius_km) as f32;
                if km as f64 <= reach_km && km < near[q].km && goes(*p as usize, q) {
                    near[q] = Near { from, km };
                    next.push(q as u32);
                }
            }
        }
        front.clear();
        std::mem::swap(&mut front, &mut next);
    }
    near
}

/// Evens values out between neighbours, so many times. The sum over the ball stays
/// nearly the same, because all points stand for nearly the same area.
pub(crate) fn even_out(net: &Net, mut values: Vec<f64>, rounds: usize) -> Vec<f64> {
    for _ in 0..rounds {
        values = (0..values.len())
            .into_par_iter()
            .with_min_len(LOT)
            .map(|p| {
                let ring = net.around(p);
                (values[p] + ring.iter().map(|q| values[*q as usize]).sum::<f64>()) / (ring.len() + 1) as f64
            })
            .collect();
    }
    values
}

/// Which points hang together. Gives every point that `counts` a number for its patch,
/// `u32::MAX` for the rest, and the area of each patch in km².
pub(crate) fn patches(net: &Net, counts: impl Fn(usize) -> bool) -> (Vec<u32>, Vec<f64>) {
    let mut of = vec![u32::MAX; net.len()];
    let mut areas = Vec::new();
    let mut open = Vec::new();
    for p in 0..net.len() {
        if of[p] != u32::MAX || !counts(p) { continue; }
        let patch = areas.len() as u32;
        let mut area = 0.0;
        of[p] = patch;
        open.push(p as u32);
        while let Some(q) = open.pop() {
            area += net.area_km2[q as usize] as f64;
            for r in net.around(q as usize) {
                if of[*r as usize] == u32::MAX && counts(*r as usize) {
                    of[*r as usize] = patch;
                    open.push(*r);
                }
            }
        }
        areas.push(area);
    }
    (of, areas)
}

/// The points within a distance of one, and how far each is.
pub(crate) fn round_about(net: &Net, radius_km: f64, place: u32, reach_km: f64) -> Vec<(usize, f64)> {
    let at = net.arrow(place as usize);
    let mut seen = std::collections::BTreeSet::from([place]);
    let mut found = vec![(place as usize, 0.0)];
    let mut next = 0;
    while next < found.len() {
        for q in net.around(found[next].0) {
            let km = far(at, net.arrow(*q as usize)) * radius_km;
            if km <= reach_km && seen.insert(*q) { found.push((*q as usize, km)); }
        }
        next += 1;
    }
    found
}
