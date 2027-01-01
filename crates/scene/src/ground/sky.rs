//! What the sky and the people have made of the land round a spot, without a step at the
//! edge of a tract.
//!
//! The economy reckons rain, warmth, timber and fields by the tract. On the ground these
//! run into each other. So whatever is drawn on open land asks here, and gets the mean of
//! the tracts round about, the nearer the more.

use super::near::Near;
use crate::woods::stands::{Clime, Stock, stock};
use base::*;
use facts::Catalogue;
use land::{Tract, Use};
use record::Sight;
use std::collections::BTreeMap;

/// How far round a spot the land has a say in it.
const REACH_M: f64 = 2500.0;

/// Warmth of the warmest month, °C.
pub(crate) const HOT: usize = 0;
/// Rain of a year beside the warmth that dries it up: below 6 a desert, over 20 green.
pub(crate) const RAINY: usize = 1;
/// Share of the open ground nobody farms that stands under trees.
pub(crate) const TREES: usize = 2;
const HOW_MANY: usize = 3;
pub(crate) type Sky = [f32; HOW_MANY];

/// Far out at sea, where nobody can say.
pub(crate) const OPEN_SEA: Sky = [18.0, 30.0, 0.0];

struct Piece { at: [f64; 2], m2: f64, sky: Sky }

pub(crate) struct Skies {
    list: Vec<Piece>,
    near: Option<Near>,
    /// The timber of each tract on which something can stand.
    pub stocks: BTreeMap<TractId, Stock>,
}

/// How much of a tract is held for a use, as a share of its dry ground.
pub(crate) fn share(t: &Tract, of: &[Use]) -> f32 {
    let dry: i64 = t.held.iter().filter(|h| h.what != Use::Water).map(|h| h.m2).sum();
    let these: i64 = t.held.iter().filter(|h| of.contains(&h.what)).map(|h| h.m2).sum();
    if dry <= 0 { 0.0 } else { (these as f64 / dry as f64) as f32 }
}

pub(crate) const FARMS: [Use; 4] = [Use::Plough, Use::Meadow, Use::Pasture, Use::Orchard];

fn sky_of(t: &Tract, timber: &Stock) -> Sky {
    let c = Clime::of(&t.warmth_c, &t.rain_mm);
    let mean = t.warmth_c.iter().sum::<f32>() / 12.0;
    [c.hot as f32, c.rain as f32 / (mean + 10.0).max(2.0), timber.open]
}

impl Skies {
    /// `tracts` are those in use that come within reach of the box.
    pub fn over(sight: &Sight, tracts: &[TractId], area: [f64; 4]) -> Skies {
        let dry = || tracts.iter().filter_map(|id| sight.land.tracts.get(*id).map(|t| (*id, t))).filter(|(_, t)| !t.is_water());
        let stocks: BTreeMap<TractId, Stock> = dry().map(|(id, t)| (id, stock(&sight.facts, t, sight.board.tracts.get(id), sight.board.afield.get(id).map_or(0.0, |a| a.felled.0 as f64), sight.day))).collect();
        let list: Vec<Piece> = dry().map(|(id, t)| { let (x, y) = t.middle.m(); Piece { at: [x, y], m2: t.area_m2 as f64, sky: sky_of(t, &stocks[&id]) } }).collect();
        let near = (!list.is_empty()).then(|| {
            let mut near = Near::over(area, REACH_M);
            for (i, p) in list.iter().enumerate() {
                near.put([p.at[0] - REACH_M, p.at[1] - REACH_M, p.at[0] + REACH_M, p.at[1] + REACH_M], i as u32);
            }
            near
        });
        Skies { list, near, stocks }
    }
    /// How far beyond a patch tracts have to be known.
    pub fn margin_m() -> f64 { REACH_M }

    /// None far out at sea.
    pub fn at(&self, p: [f64; 2]) -> Option<Sky> {
        let mut sum = [0.0f64; HOW_MANY];
        let mut all = 0.0f64;
        for i in self.near.as_ref()?.at(p) {
            let o = &self.list[*i as usize];
            let (dx, dy) = (o.at[0] - p[0], o.at[1] - p[1]);
            let near = 1.0 - (dx * dx + dy * dy) / (REACH_M * REACH_M);
            if near <= 0.0 { continue; }
            let w = near * near * near * o.m2;
            for k in 0..HOW_MANY { sum[k] += o.sky[k] as f64 * w; }
            all += w;
        }
        (all > 0.0).then(|| sum.map(|s| (s / all) as f32))
    }
}

/// Snow and drought by tract, blended the same way. These change from day to day.
pub(crate) fn blend(list: &[([f64; 2], f32, f32)], p: [f64; 2]) -> [f32; 2] {
    let (mut snow, mut dry, mut all) = (0.0f64, 0.0f64, 0.0f64);
    for (at, s, d) in list {
        let (dx, dy) = (at[0] - p[0], at[1] - p[1]);
        let near = 1.0 - (dx * dx + dy * dy) / (REACH_M * REACH_M);
        if near <= 0.0 { continue; }
        let w = near * near;
        snow += *s as f64 * w;
        dry += *d as f64 * w;
        all += w;
    }
    if all > 0.0 { [(snow / all) as f32, (dry / all) as f32] } else { [0.0, 0.0] }
}

/// The family of a rock, by its colour in the facts. See [`crate::GroundInk`].
pub(crate) fn rock_inks(all: &Catalogue) -> Vec<crate::GroundInk> {
    use crate::GroundInk::*;
    const LIKE: [([i32; 3], crate::GroundInk); 7] = [
        ([0xc9, 0xb8, 0xaa], Rock1), ([0x5b, 0x58, 0x52], Rock2), ([0x8c, 0x8a, 0x7d], Rock3), ([0x5f, 0x68, 0x73], Rock4),
        ([0xec, 0xe7, 0xdd], Rock5), ([0xd6, 0xbe, 0x8c], Rock6), ([0xb8, 0x69, 0x4a], Rock7),
    ];
    all.rocks
        .iter()
        .map(|(_, r)| {
            let of = |at: usize| r.ink.get(at..at + 2).and_then(|s| i32::from_str_radix(s, 16).ok()).unwrap_or(0x99);
            let rgb = [of(1), of(3), of(5)];
            let off = |like: &[i32; 3]| (0..3).map(|k| (rgb[k] - like[k]) * (rgb[k] - like[k])).sum::<i32>();
            LIKE.iter().min_by_key(|l| off(&l.0)).map_or(Rock3, |l| l.1)
        })
        .collect()
}
