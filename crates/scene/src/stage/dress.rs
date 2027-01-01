//! What a patch wears in a month: inks and heights for its fields and rivers, and what goes on upon it, hands at work and
//! stooks, beasts and boats. The patch itself keeps what it is, and is not made anew for any of it.
//!
//! Snow, drought, ice on lakes and the sea, leaves and blossom are not told here but for the whole region (`season`).

use crate::fields::On;
use crate::fields::crops::{self, Year, is_today};
use crate::fields::work::{self, Work};
use crate::ground::lay::{Cloth, Laid};
use crate::inner::Made;
use crate::season::snow;
use crate::water::{by_month, dry, frozen};
use crate::woods::flowers;
use crate::{GroundInk, GroundMesh, Patch, When, Worn};
use base::*;
use record::Sight;
use std::collections::BTreeMap;

/// What a patch wears, and a mark that is another as soon as anything else goes on upon it. Where that is as it was there is no
/// patch for it.
pub(crate) struct Dressed { pub worn: Vec<Worn>, pub doing: Option<Made>, pub look: u64 }

/// Adds something to a mark.
pub(crate) fn stir(mark: u64, with: u64) -> u64 { Key(mark).and(with).0 }

/// So much ice is seen from afar, though a boat may still break it.
const WHITE_CM: f32 = 2.0;

/// The land is drawn taller than life and people larger, and corn has to reach up to their chests.
/// This is what is left to do where the hills are drawn as they usually are.
const CORN_TALLER: f32 = crate::LARGER / crate::HILLS;

/// The fields of the tracts of a patch on a day.
type Years<'a> = BTreeMap<TractId, Option<Year<'a>>>;

/// What a field or a river wears. None where that belonged to a tract that has been cut up since: until the patch is laid anew it
/// keeps what it had.
fn wears(sight: &Sight, cloth: &Cloth, when: When, years: &Years, white: &mut dyn FnMut(TractId) -> bool) -> Option<Worn> {
    let of = |t: TractId| years.get(&t).and_then(|y| y.as_ref());
    let is_gone = |t: TractId| sight.land.tracts.get(t).is_none_or(|t| !t.into.is_empty());
    let (tract, field) = match *cloth {
        Cloth::Plough { tract, .. } | Cloth::Meadow { tract, .. } if is_gone(tract) => return None,
        Cloth::Plough { tract, place, within } => (tract, of(tract).map_or(crops::Field { ink: GroundInk::Fallow, high: 0.0 }, |y| y.ploughland(place, within as f64 / 255.0))),
        Cloth::Meadow { tract, place, within } => (tract, of(tract).map_or(crops::Field { ink: GroundInk::Meadow, high: 0.0 }, |y| y.grass(place, within as f64 / 255.0))),
        _ => return Some(Worn { ink: water(sight, cloth, when), high: 0.0 }),
    };
    // Short blades lie under the snow, and only what is tall looks out.
    Some(Worn { ink: field.ink, high: if field.high < 0.45 && white(tract) { 0.0 } else { field.high * CORN_TALLER } })
}

fn water(sight: &Sight, cloth: &Cloth, when: When) -> GroundInk {
    // Water follows the air by some weeks.
    let warmth = |t: TractId| sight.land.tracts.get(t).map_or(10.0, |t| by_month(&t.warmth_c, when.season * 12.0 - 0.6));
    match *cloth {
        Cloth::Plain(ink) => ink,
        Cloth::Plough { .. } | Cloth::Meadow { .. } => GroundInk::Meadow,
        Cloth::River { reach, tract } => match sight.land.reaches.get(reach) {
            // The ice that stops the boats, on its own day; in a season held still, what a usual year has.
            Some(r) if match sight.board.ice.get(reach.index()).filter(|_| is_today(sight, when)) {
                Some(cm) => *cm >= WHITE_CM,
                None => frozen(warmth(tract), r.wide_m, false),
            } => GroundInk::Ice,
            Some(r) if dry(r, when.season * 12.0) => GroundInk::Sand,
            _ => GroundInk::River,
        },
        Cloth::Lake { tract } => if frozen(warmth(tract), 80.0, false) { GroundInk::Ice } else { GroundInk::Lake },
        Cloth::Sea { tract } => if frozen(warmth(tract), 0.0, true) { GroundInk::Ice } else { GroundInk::Deep },
    }
}

fn is_out(sight: &Sight, on: On, when: When) -> bool {
    match on {
        On::Always => true,
        On::Open(cloth) => water(sight, &cloth, when) != GroundInk::Ice,
        On::Out { tract, month } => sight.day.month().0 == month && sight.land.tracts.get(tract).is_some_and(|t| snow(sight, tract, t, when) < 0.4),
        On::Blooms { tract, month } => {
            const HALF: f32 = 0.9;
            sight.land.tracts.get(tract).and_then(|t| flowers(t, month, HALF)).is_some_and(|m| { let off = (when.season * 12.0 - m).rem_euclid(12.0); off.min(12.0 - off) < HALF })
        }
    }
}

/// Many things in a row stand and fall together, and are asked about once.
fn all_out(sight: &Sight, list: impl Iterator<Item = On>, when: When) -> Vec<bool> {
    let mut last: Option<(On, bool)> = None;
    list.map(|on| match last {
        Some((o, out)) if o == on => out,
        _ => {
            let out = is_out(sight, on, when);
            last = Some((on, out));
            out
        }
    })
    .collect()
}

/// `was` is what the same patch wore until now, and its mark.
pub(crate) fn dress(laid: &Laid, sight: &Sight, when: When, was: Option<(&[Worn], u64)>) -> Dressed {
    // The crops go by a year of their own where time flies.
    let crops = When { season: when.fields, held: when.held || when.fields != when.season, ..when };
    let mut years: Years = BTreeMap::new();
    for t in laid.worn.iter().filter_map(|c| match c { Cloth::Plough { tract, .. } | Cloth::Meadow { tract, .. } => Some(*tract), _ => None }).chain(laid.acres.iter().map(|a| a.tract)) {
        years.entry(t).or_insert_with(|| Year::of(sight, t, crops, laid.order.get(&t)).map(|y| y.won(laid.newest.get(&t).copied())));
    }
    let snows = |id: TractId| sight.land.tracts.get(id).map_or(0.0, |t| snow(sight, id, t, when));
    let mut whites: BTreeMap<TractId, bool> = BTreeMap::new();
    let mut white = |t: TractId| *whites.entry(t).or_insert_with(|| snows(t) > 0.3);
    let worn: Vec<Worn> = laid
        .worn
        .iter()
        .enumerate()
        .map(|(n, c)| wears(sight, c, when, &years, &mut white).or_else(|| was.and_then(|w| w.0.get(n).copied())).unwrap_or(Worn { ink: GroundInk::Meadow, high: 0.0 }))
        .collect();

    let seasonal = all_out(sight, laid.seasonal.iter().map(|s| s.on), when);
    let roaming = all_out(sight, laid.roaming.iter().map(|r| r.1), when);
    let Work { mut placed, mut movers, smoke, mut pieces } = work::hands(laid, sight, when, &years, &snows);
    // Pieces of the patch that are wanted here are numbered after those of the work.
    let mut found: BTreeMap<u32, u32> = BTreeMap::new();
    let mut number = |n: u32| *found.entry(n).or_insert_with(|| { pieces.push(laid.pieces[n as usize].on(sight, when)); pieces.len() as u32 - 1 });
    for (s, _) in laid.seasonal.iter().zip(&seasonal).filter(|s| *s.1) { placed.push(crate::Placed { piece: number(s.placed.piece), ..s.placed }); }
    for (r, _) in laid.roaming.iter().zip(&roaming).filter(|r| *r.1) {
        let mut m = r.0.clone();
        for n in m.pieces.iter_mut().chain(&mut m.home) { *n = number(*n); }
        movers.push(m);
    }
    let work = Work { placed, movers, smoke, pieces };
    let look = work.mark();
    if was.is_some_and(|w| w.1 == look) { return Dressed { worn, doing: None, look }; }
    let (p, Work { placed, movers, smoke, pieces }) = (&laid.patch, work);
    let patch = Patch { key: p.key, from: p.from, ground: GroundMesh::default(), water: GroundMesh::default(), placed, movers, smoke, wide_m: p.wide_m, tall_m: p.tall_m };
    Dressed { worn, doing: Some(Made { patch, pieces }), look }
}
