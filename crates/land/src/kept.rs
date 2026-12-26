//! Keeping a year of a history in little room.
//!
//! The surface, the outlines of the first day's tracts, their sky and the rivers never
//! change, and they are nearly all there is of a land. So a year is kept as what is
//! different from the land as it was cut: who holds what, what was split, and everything
//! that people have put there.

use crate::{Beside, Heap, Holding, Houses, Land, Lode, Pond, Shaping, Site, Street, Tract};
use base::keep::{Unreadable, from_bytes, to_bytes};
use base::*;
use serde::{Deserialize, Serialize};

/// What can change about a tract that was there before.
#[derive(Serialize, Deserialize)]
struct Changed { tract: TractId, held: Vec<Holding>, beside: Vec<Beside>, into: Vec<TractId>, homes: Vec<Houses> }

#[derive(Serialize, Deserialize)]
struct Kept {
    /// How many tracts, lakes and beds the first land had, to see that it is the right one.
    first: [u32; 3],
    changed: Vec<Changed>,
    tracts: Vec<Tract>,
    sites: Table<SiteId, Site>,
    streets: Table<StreetId, Street>,
    lakes: Vec<Pond>,
    left: Vec<[Amount; 3]>,
    beds: Vec<Lode>,
    heaps: Table<HeapId, Heap>,
    shaped: Vec<Shaping>,
}

fn sizes(land: &Land) -> [u32; 3] { [land.tracts.len() as u32, land.lakes.len() as u32, land.beds.len() as u32] }

pub(crate) fn keep(land: &Land, first: &Land) -> Vec<u8> {
    let changed = first
        .tracts
        .iter()
        .filter_map(|(id, was)| {
            let t = &land.tracts[id];
            let same = t.held == was.held && t.beside == was.beside && t.into == was.into && t.homes == was.homes;
            (!same).then(|| Changed { tract: id, held: t.held.clone(), beside: t.beside.clone(), into: t.into.clone(), homes: t.homes.clone() })
        })
        .collect();
    to_bytes(&Kept {
        first: sizes(first),
        changed,
        tracts: land.tracts.rows()[first.tracts.len()..].to_vec(),
        sites: land.sites.clone(),
        streets: land.streets.clone(),
        lakes: land.lakes.rows()[first.lakes.len()..].to_vec(),
        left: land.beds.rows()[..first.beds.len()].iter().map(|b| b.left).collect(),
        beds: land.beds.rows()[first.beds.len()..].to_vec(),
        heaps: land.heaps.clone(),
        shaped: land.shaped.clone(),
    })
}

pub(crate) fn fetch(first: &Land, bytes: &[u8]) -> Result<Land, Unreadable> {
    let kept: Kept = from_bytes(bytes)?;
    if kept.first != sizes(first) || kept.left.len() != first.beds.len() {
        return Err(Unreadable("this land was cut from another planet or region".to_string()));
    }
    // Named as it was cut, before a dam or a cutting has changed any of it.
    first.names();
    let mut land = first.clone();
    for c in kept.changed {
        let t = land.tracts.get_mut(c.tract).ok_or_else(|| Unreadable("a tract that is not there".to_string()))?;
        (t.held, t.beside, t.into, t.homes) = (c.held, c.beside, c.into, c.homes);
    }
    for t in kept.tracts { land.tracts.add(t); }
    for l in kept.lakes { land.lakes.add(l); }
    for (b, left) in land.beds.rows_mut().iter_mut().zip(kept.left) { b.left = left; }
    for b in kept.beds { land.beds.add(b); }
    land.sites = kept.sites;
    land.streets = kept.streets;
    land.heaps = kept.heaps;
    land.shaped = kept.shaped;
    land.wake();
    Ok(land)
}
