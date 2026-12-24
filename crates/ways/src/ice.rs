//! Ice (design page 4: "In a hard winter the rivers, lakes, canals and shallow harbours of a cold
//! country freeze. Boats lie still until the thaw").
//!
//! Water cools and warms after the air, a brook within days and an open sea over months. Once it is as
//! cold as water can be, ice forms, thick ice more slowly than thin, because the warmth that is left
//! has to come up through what lies there already. In a thaw it goes by so much for each degree of a
//! day. So a week of frost shuts a canal, a wide river takes a hard month, and what was shut in
//! December may lie under ice until April, though March is mild.
//!
//! One rule serves twice: for the usual year, by which everybody plans ([`crate::Water::open`]), and
//! for the winter that really comes, which `fields` follows from day to day because it knows the sky
//! ([`crate::WayAct::Water`]).

use crate::given::*;
use base::*;
use land::Land;
use serde::{Deserialize, Serialize};

/// Degrees by which open water is warmer than ice; below nought, centimetres of ice on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cold(pub f32);

impl Cold {
    /// What becomes of it in a day of air so warm, over water so deep.
    pub fn after(self, air_c: f64, deep_m: f64, salt: bool) -> Cold {
        let share = 1.0 - maths::exp(-1.0 / (COOLS_DAYS.value * deep_m.max(0.3)));
        self.goes_on(air_c + if salt { SALT_FREEZES_C.value } else { 0.0 }, share)
    }

    fn goes_on(self, air: f64, share: f64) -> Cold {
        let x = self.0 as f64;
        if x > 0.0 || (x == 0.0 && air > 0.0) { return Cold((x + (air - x) * share).max(0.0) as f32); }
        let cm = if air < 0.0 { maths::sqrt(x * x - ICE_GROWS_CM.value * ICE_GROWS_CM.value * air) } else { (-x - ICE_MELTS_CM.value * air).max(0.0) };
        Cold(-cm as f32)
    }

    /// Does it stop a boat?
    pub fn stops(self) -> bool { -self.0 as f64 >= ICE_STOPS_CM.value }
}

/// The tract whose sky lies over a stretch of water, as near its middle as there is one. Tracts end at
/// the river, so a spot of its line lies on their edge and in none of them.
pub fn sky_over(land: &Land, line: &[Spot]) -> Option<TractId> {
    const ASIDE_M: f64 = 120.0;
    let beside = |at: Spot| land.tract_at(at).or_else(|| (0..4).find_map(|k| land.tract_at(at.step(maths::TAU * k as f64 / 4.0, ASIDE_M))));
    let n = line.len();
    (0..n).map(|i| n / 2 + (i + 1) / 2 * (i % 2) - i / 2 * (1 - i % 2)).filter_map(|i| line.get(i)).find_map(|s| beside(*s))
}

/// A figure given by months, on one day of them, from the middle of one month to that of the next.
fn on(by_month: &[f32; 12], month: usize, through: f64) -> f64 {
    let (a, b, t) = if through < 0.5 { ((month + 11) % 12, month, through + 0.5) } else { (month, (month + 1) % 12, through - 0.5) };
    maths::lerp(by_month[a] as f64, by_month[b] as f64, t)
}

/// How far some winters stray from the usual one, in spreads: the mean of each quarter of them.
const WINTERS: [f64; 4] = [-1.27, -0.32, 0.32, 1.27];

/// Which part of each month boats can go in the mean of many winters, in 255ths.
pub(crate) fn open_months(warmth_c: &[f32; 12], deep_m: f64, salt: bool) -> [u8; 12] {
    // Hard winters have to be cold enough for ice at all.
    let coldest = warmth_c.iter().copied().fold(f32::INFINITY, f32::min) as f64;
    if coldest + WINTERS[0] * WINTERS_STRAY_C.value > if salt { -SALT_FREEZES_C.value } else { 0.0 } { return [255; 12]; }
    const DAYS: usize = 30;
    let share = 1.0 - maths::exp(-1.0 / (COOLS_DAYS.value * deep_m.max(0.3)));
    let salt_c = if salt { SALT_FREEZES_C.value } else { 0.0 };
    let mut open = [0u32; 12];
    for winter in WINTERS {
        let strays = winter * WINTERS_STRAY_C.value;
        let mut cold = Cold(20.0);
        // The first year is there for the second to begin with.
        for year in 0..2 {
            for (m, days) in open.iter_mut().enumerate() {
                for d in 0..DAYS {
                    cold = cold.goes_on(on(warmth_c, m, (d as f64 + 0.5) / DAYS as f64) + strays + salt_c, share);
                    if year == 1 && !cold.stops() { *days += 1; }
                }
            }
        }
    }
    open.map(|days| (days as f64 * 255.0 / (DAYS * WINTERS.len()) as f64).round() as u8)
}

/// How deep the water of a canal, a lake and the sea outside a harbour is taken to be.
pub(crate) enum Still { Canal, Lake, Sea }

impl Still {
    pub fn deep_m(&self) -> f64 {
        match self {
            Still::Canal => land::BOATS_DEEP_M.value,
            Still::Lake => LAKE_DEEP_M.value,
            Still::Sea => SHORE_DEEP_M.value,
        }
    }
}
