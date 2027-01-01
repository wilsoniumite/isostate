//! What stands round a field: a hedge, a wall of stones picked off it, rails, a wire, or
//! nothing (design page 17, "Farms and fields").

use crate::GroundInk;
use crate::When;
use crate::ground::grain::unit;
use base::*;
use kit::FieldPart;
use land::{Tract, Use};
use record::Sight;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Fence { None, Hedge, Wall, Rails, Wire }

impl Fence {
    pub fn part(self) -> Option<FieldPart> {
        match self {
            Fence::None => None,
            Fence::Hedge => Some(FieldPart::Hedge),
            Fence::Wall => Some(FieldPart::StoneWall),
            Fence::Rails => Some(FieldPart::Rails),
            Fence::Wire => Some(FieldPart::Wire),
        }
    }
    /// The strip of rough ground at its foot, on each side: its ink, and metres.
    pub fn foot(self) -> Option<(GroundInk, f64)> {
        match self {
            Fence::Hedge => Some((GroundInk::HedgeFoot, 3.2)),
            Fence::Wall => Some((GroundInk::Heath, 1.3)),
            Fence::None | Fence::Rails | Fence::Wire => None,
        }
    }
}

/// How likely each kind is on one tract. Which field has which is up to the field, so
/// that a country goes over from one to another a field at a time.
pub(crate) struct Fences { wall: f64, rails: f64, wire: f64, hedge: f64, wide: f64 }

impl Fences {
    /// `trees` is the share of the open ground round about that is wooded, or was until last month.
    pub fn of(sight: &Sight, t: &Tract, size_ha: f64, farmed: f64, trees: f32, when: When) -> Fences {
        let land = &sight.land;
        let cover = land.terrain.triangle_at(t.middle).map_or(5.0, |k| land.terrain.triangles[k].iter().map(|c| land.terrain.cover_m[*c as usize] as f64).sum::<f64>() / 3.0);
        let hard = sight.facts.rocks.get(t.rock).is_some_and(|r| r.needs_powder);
        // Stones lie about where hard rock is near and the slope sheds its soil.
        let stony = if hard { (1.0 - maths::ease(0.6, 2.5, cover)).max(maths::ease(0.12, 0.25, t.slope as f64) * 0.8) } else { 0.0 };
        let mean = t.warmth_c.iter().sum::<f32>() as f64 / 12.0;
        let moist = t.rain_mm.iter().sum::<f32>() as f64 / (mean + 10.0).max(2.0);
        // A hedge takes twenty years to grow, and rails take a wood close by.
        // What was farmed on the first day had been for generations.
        let years = |h: &land::Holding| when.day.years_since(h.since) + if h.since <= Day::FIRST { 80.0 } else { 0.0 };
        let old = t.held.iter().filter(|h| matches!(h.what, Use::Plough | Use::Pasture | Use::Meadow)).map(years).fold(0.0, f64::max);
        let young = 1.0 - maths::ease(15.0, 45.0, old);
        let thin = 1.0 - maths::ease(0.25, 0.6, farmed);
        let rails = (thin.max(young)) * maths::ease(0.02, 0.2, trees as f64);
        Fences {
            wall: stony,
            rails,
            // One pair of hands on so much ground has no time for hedges, and wire is cheap
            // by the time there are such farms.
            wire: maths::ease(5.0, 14.0, size_ha),
            hedge: maths::ease(13.0, 19.0, moist) * (1.0 - young * 0.7),
            wide: maths::ease(7.0, 20.0, size_ha),
        }
    }

    pub fn round(&self, what: Use, strips: bool, key: Key) -> Fence {
        // Open fields are open. Nor does anybody fence a wood or a common.
        if strips || !matches!(what, Use::Plough | Use::Meadow | Use::Pasture | Use::Orchard) { return Fence::None; }
        let draw = |why: u64| unit(key, 50 + why);
        let grazed = what != Use::Plough;
        if grazed && draw(0) < self.wire { return Fence::Wire; }
        // Under the plough the hedges go where the machines grow large.
        if !grazed && draw(1) < self.wide * 0.85 { return Fence::None; }
        if draw(2) < self.rails { return Fence::Rails; }
        if draw(3) < self.wall { return Fence::Wall; }
        if draw(4) < self.hedge { return Fence::Hedge; }
        if grazed && draw(5) < 0.5 { Fence::Rails } else { Fence::None }
    }
}
