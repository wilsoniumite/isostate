//! What a field looks like in a month: ploughed, sown, green, ripe, stubble (design page
//! 17, "A field through the year").
//!
//! Which crop stands on a field follows from the field's place among the ploughland of its
//! tract, from what the tract grows, and from the year: each autumn the crops move on. They
//! move when the ground is bare anyway, so nothing changes under standing corn.

use crate::{GroundInk, When};
use base::*;
use board::TractLine;
use facts::{Catalogue, Crop, FieldWork};
use land::{Tract, Use};
use record::Sight;

/// The kind of ground a crop stands on, as the farms have it.
pub(crate) fn stands_on(all: &Catalogue, c: &Crop) -> Use {
    let wood = c.gives.first().and_then(|g| all.goods.get(g.0)).is_some_and(|g| g.family == "wood");
    if wood {
        Use::Planted
    } else if c.hours.iter().all(|(w, _)| *w == FieldWork::Hay) {
        Use::Meadow
    } else if c.waits_years > 0.0 {
        Use::Orchard
    } else {
        Use::Plough
    }
}

/// What ripens dry and yellow, and not what is dug or cut green.
fn turns_gold(c: &Crop) -> bool { c.yields_t_ha < 6.0 && !c.hours.iter().any(|(w, _)| *w == FieldWork::Hay) }

/// Is this the other half of the world, where August is winter?
pub(crate) fn is_south(t: &Tract) -> bool {
    let warmest = (0..12).max_by(|a, b| t.warmth_c[*a].total_cmp(&t.warmth_c[*b])).unwrap_or(6);
    !(3..=9).contains(&warmest)
}

/// One field on one day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Field {
    pub ink: GroundInk,
    pub crop: Option<CropId>,
    /// Months since it was reaped, if it has not been touched since.
    pub reaped: Option<f32>,
}

/// Where in its year a crop is: how far grown, or how long since it was reaped and how long
/// until it is sown again.
enum Grows { Stands(f32), Bare { since: f32, until: f32 } }

fn grows(c: &Crop, month: f32) -> Grows {
    let (sown, reaped) = (c.sown.0 as f32 + 0.5, c.reaped.0 as f32 + 0.5);
    let long = match (reaped - sown).rem_euclid(12.0) { n if n < 0.5 => 12.0, n => n };
    let since = (month - sown).rem_euclid(12.0);
    if since < long { Grows::Stands(since / long) } else { Grows::Bare { since: since - long, until: 12.0 - since } }
}

/// What stands on the piece of ploughland that has this place in its tract.
pub(crate) fn plough(sight: &Sight, tract: TractId, place: f64, when: When) -> Field {
    let bare = Field { ink: GroundInk::Ploughed, crop: None, reaped: None };
    let all = &*sight.facts;
    let (Some(t), Some(line)) = (sight.land.tracts.get(tract), sight.board.tracts.get(tract)) else { return bare };
    // Months as they are in the north, where the facts were written down.
    let month = (when.season * 12.0 + if is_south(t) { 6.0 } else { 0.0 }).rem_euclid(12.0);
    // The farmer's year turns in the middle of October.
    let year = when.day.year() + (when.season * 12.0 >= if is_south(t) { 3.5 } else { 9.5 }) as i32;
    let on = (place + year as f64 * 0.381_966).rem_euclid(1.0);

    let crops: Vec<(CropId, f64)> = line.crops.iter().filter(|c| all.crops.get(c.0).is_some_and(|k| stands_on(all, k) == Use::Plough)).map(|c| (c.0, c.1 as f64)).collect();
    let sown: f64 = crops.iter().map(|c| c.1).sum();
    let there = (t.m2_of(Use::Plough) as f64 / 10_000.0).max(sown).max(0.01);
    let mut upto = 0.0;
    let crop = crops.iter().find(|c| { upto += c.1 / there; on < upto }).map(|c| c.0);
    let Some(id) = crop else {
        // It rests this year: ploughed in early summer to kill the weeds, else grazed. That is
        // done to one field for every two that are sown. What nobody means to sow at all has
        // grass on it before long.
        if on > upto + upto * 0.5 { return Field { ink: GroundInk::Meadow, crop: None, reaped: None }; }
        let ink = if (4.5..9.5).contains(&month) { GroundInk::Ploughed } else { GroundInk::Stubble };
        return Field { ink, crop: None, reaped: None };
    };
    let c = &all.crops[id];
    // Neighbours are never quite on the same day.
    let own = ((place * 7.31).rem_euclid(1.0) as f32 - 0.5) * 0.7;
    let mut state = grows(c, (month + own).rem_euclid(12.0));
    // Of the largest crop the farms say themselves how far it is, by this year's weather.
    let largest = crops.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|c| c.0);
    let today = (sight.day.of_year() as f32 / 365.0 - when.season).abs() < 0.04;
    if largest == Some(id) && today && line.season > 0.0 { state = Grows::Stands((line.season + own * 0.04).clamp(0.0, 1.0)); }
    let gold = turns_gold(c);
    match state {
        Grows::Stands(g) => {
            let ink = if g < 0.09 { GroundInk::Sown } else if g > 0.82 && gold { GroundInk::Ripe } else { GroundInk::Green };
            Field { ink, crop, reaped: None }
        }
        Grows::Bare { since, until } => {
            let ploughed = until < 1.2 || since > 2.8 || !gold;
            Field { ink: if ploughed { GroundInk::Ploughed } else { GroundInk::Stubble }, crop, reaped: (!ploughed).then_some(since) }
        }
    }
}

/// A meadow is mown once the hay is ready, and pale for some weeks.
pub(crate) fn meadow(sight: &Sight, tract: TractId, when: When) -> Field {
    let all = &*sight.facts;
    let grass = Field { ink: GroundInk::Meadow, crop: None, reaped: None };
    let Some(t) = sight.land.tracts.get(tract) else { return grass };
    let hay = |l: &TractLine| l.crops.iter().find(|c| all.crops.get(c.0).is_some_and(|k| stands_on(all, k) == Use::Meadow)).map(|c| c.0);
    let Some(id) = sight.board.tracts.get(tract).and_then(hay) else { return grass };
    let month = (when.season * 12.0 + if is_south(t) { 6.0 } else { 0.0 }).rem_euclid(12.0);
    match grows(&all.crops[id], month) {
        Grows::Bare { since, .. } if since < 1.0 => Field { ink: GroundInk::Stubble, crop: Some(id), reaped: Some(since) },
        _ => Field { crop: Some(id), ..grass },
    }
}
