//! What it is worth to be near, and what ground is therefore worth.
//!
//! A family at the edge of a town spends hours every day on the way. One in the middle does
//! not, and can pay so much more for its rooms. The whole of that difference goes to the
//! ground, because rooms can be built anywhere and nearness cannot. So the rent of a square
//! metre is what the best house on it would bring in there, less what that house costs a
//! year. At the edge that is no more than a field pays. Inward it rises, and where it has
//! risen far enough a house of five storeys leaves more than one of two: the middle grows
//! upwards without a rule for it (Alonso, Muth and Mills worked this out in the 1960s; von
//! Thünen had begun it).
//!
//! The curve is reckoned at the rent at which building at the edge just pays, and not at
//! the rent of the day. Otherwise a year short of rooms would make ground dear, dear ground
//! would keep builders away, and the shortage would hold itself up.

use crate::given::*;
use crate::homes::Home;
use crate::memory::{Pole, SECTORS, Town};
use base::*;
use serde::{Deserialize, Serialize};

const STEPS: usize = 16;

/// Rent of ground by what a room there saves its people in journeys.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Curve {
    /// Pounds a year that a room in the very middle saves beside one at the edge.
    pub far: f32,
    /// Rent of a room a year at which a house at the edge just pays.
    pub edge_room: f32,
    /// Pounds a year for a square metre, from the edge inward.
    pub rows: Vec<f32>,
    /// From here inward ground floors are shops, and the ground is worth so much more.
    pub shops_from: f32,
    pub shops_add: f32,
}

impl Curve {
    /// Pounds a year for a square metre where a room saves so much.
    pub fn ground(&self, saves: f64) -> f64 {
        let (Some(first), Some(last)) = (self.rows.first(), self.rows.last()) else { return 0.0 };
        let shops = if self.shops_add > 0.0 && saves >= self.shops_from as f64 { self.shops_add as f64 } else { 0.0 };
        if saves <= 0.0 || self.far <= 0.0 { return *first as f64 + shops; }
        let k = saves / self.far as f64 * STEPS as f64;
        if k >= STEPS as f64 { return *last as f64 + shops; }
        let i = k as usize;
        maths::lerp(self.rows[i] as f64, self.rows[i + 1] as f64, k - i as f64) + shops
    }
    pub fn edge(&self) -> f64 { self.rows.first().map_or(0.0, |r| *r as f64) }
    pub fn middle(&self) -> f64 { self.ground(self.far as f64) }

    /// `rate` is what is asked for waiting, `field` what a square metre of farmland pays.
    pub fn of(homes: &[Home], rate: f64, far: f64, field: f64, g: &Givens) -> Curve {
        let let_out = 1.0 - g.get(&EMPTY_USUAL);
        // Rent of a room at which this house pays, on ground of that price.
        let asks = |h: &Home, ground: f64| (h.a_year(rate) + ground * h.plot_m2 as f64 / h.rooms as f64) / let_out;
        let edge_room = homes.iter().map(|h| asks(h, field)).fold(f64::INFINITY, f64::min);
        if !edge_room.is_finite() { return Curve { far: far as f32, rows: vec![field as f32; STEPS + 1], ..Curve::default() }; }
        let rows = (0..=STEPS)
            .map(|k| {
                let room = (edge_room + far * k as f64 / STEPS as f64) * let_out;
                let leaves = |h: &Home| (room - h.a_year(rate)) * h.rooms as f64 / h.plot_m2 as f64;
                homes.iter().map(leaves).fold(field, f64::max) as f32
            })
            .collect();
        Curve { far: far as f32, edge_room: edge_room as f32, rows, shops_from: 0.0, shops_add: 0.0 }
    }
}

pub(crate) fn sector(from: Spot, to: Spot) -> usize {
    if from == to { return 0; }
    let angle = maths::atan2(to.y as f64 - from.y as f64, to.x as f64 - from.x as f64) + maths::PI;
    ((angle / maths::TAU * SECTORS as f64) as usize).min(SECTORS - 1)
}

/// Kilometres of walking a day's journey from a spot is worth, one way: to the places where
/// a town works and buys, by how many go to each.
pub(crate) fn walks_km(at: Spot, middle: Spot, poles: &[Pole], pace: &[f32; SECTORS], winds: f64) -> f64 {
    let pace = pace[sector(middle, at)].max(0.01) as f64;
    poles.iter().map(|p| p.share as f64 * p.at.far(at)).sum::<f64>() / 1000.0 * winds * pace
}

impl Town {
    /// Pounds a year that a room at a spot costs its people in journeys.
    pub fn journeys(&self, at: Spot, winds: f64) -> f64 { self.a_km as f64 * walks_km(at, self.at, &self.poles, &self.pace, winds) }
    /// Pounds a year that a room at a spot saves them beside one at the edge. Beyond the
    /// edge it saves nothing; nobody pays less for a room than building it costs.
    pub fn saves(&self, at: Spot, winds: f64) -> f64 { (self.curve.far as f64 - (self.journeys(at, winds) - self.journeys(self.at, winds))).max(0.0) }
    /// What ground is worth to be let for, a square metre a year.
    pub fn ground_at(&self, at: Spot, winds: f64) -> f64 { self.curve.ground(self.saves(at, winds)) }
}
