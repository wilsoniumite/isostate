//! Dressing a patch for a month: inks for its fields and waters, leaves for its trees, snow
//! and drought. Everything keeps its place.

use crate::fields::On;
use crate::fields::crops;
use crate::ground::lay::{Cloth, Laid};
use crate::ground::sky::blend;
use crate::inner::Made;
use crate::water::{by_month, dry, frozen};
use crate::{GroundInk, GroundMesh, Patch, Weather, When};
use base::*;
use kit::Piece;
use land::Tract;
use record::Sight;

/// What a patch wears in a month. Two that are alike have the same mark.
pub(crate) struct Clothes {
    inks: Vec<GroundInk>,
    pieces: Vec<Piece>,
    seasonal: Vec<bool>,
    roaming: Vec<bool>,
    weather: Weather,
    pub mark: u64,
}

/// Adds something to a mark.
pub(crate) fn stir(mark: u64, with: u64) -> u64 { Key(mark).and(with).0 }

/// Is the season to be drawn the one of the day itself, and not one held still?
fn is_today(sight: &Sight, when: When) -> bool {
    let off = (sight.day.of_year() as f32 / 365.0 - when.season).abs();
    off.min(1.0 - off) < 0.04
}

/// Snow on a tract, 0 to 1. The land's own figure on its own day; in a season held still
/// what a usual year has then.
fn snow(sight: &Sight, id: TractId, t: &Tract, when: When) -> f32 {
    if is_today(sight, when) { if let Some(l) = sight.board.tracts.get(id) { return l.snow.clamp(0.0, 1.0); } }
    let month = when.season * 12.0;
    let (warm, wet) = (by_month(&t.warmth_c, month - 0.6), by_month(&t.rain_mm, month - 0.6));
    ((1.0 - warm) / 4.5).clamp(0.0, 1.0) * (wet / 25.0).clamp(0.0, 1.0)
}

/// How bleached the grass is, 0 to 1: rain of the last weeks beside what the sun takes.
fn drought(t: &Tract, when: When) -> f32 {
    let month = when.season * 12.0;
    let (warm, wet) = (by_month(&t.warmth_c, month - 0.3), by_month(&t.rain_mm, month - 0.7));
    if warm < 6.0 { return 0.0; }
    (1.25 - (wet + 30.0 * t.wet) / (2.2 * warm)).clamp(0.0, 1.0)
}

/// In steps, so that a patch is not dressed anew for a snowflake.
fn stepped(x: f32) -> f32 { (x * 24.0).round() / 24.0 }

fn ink_of(sight: &Sight, cloth: &Cloth, when: When) -> GroundInk {
    // Water follows the air by some weeks.
    let warmth = |t: TractId| sight.land.tracts.get(t).map_or(10.0, |t| by_month(&t.warmth_c, when.season * 12.0 - 0.6));
    match *cloth {
        Cloth::Plain(ink) => ink,
        Cloth::Plough { tract, place } => crops::plough(sight, tract, place as f64 / 65535.0, when).ink,
        Cloth::Meadow { tract } => crops::meadow(sight, tract, when).ink,
        Cloth::River { reach, tract } => match sight.land.reaches.get(reach) {
            Some(r) if frozen(warmth(tract), r.wide_m, false) => GroundInk::Ice,
            Some(r) if dry(r, when.season * 12.0) => GroundInk::Sand,
            _ => GroundInk::River,
        },
        Cloth::Lake { ink, tract } => if frozen(warmth(tract), 80.0, false) { GroundInk::Ice } else { ink },
        Cloth::Sea { ink, tract } => {
            let w = warmth(tract);
            if frozen(if ink == GroundInk::Deep { w + 6.0 } else { w }, 0.0, true) { GroundInk::Ice } else { ink }
        }
    }
}

fn is_out(sight: &Sight, on: On, when: When) -> bool {
    match on {
        On::Always => true,
        On::Reaped { tract, place, months } => crops::plough(sight, tract, place, when).reaped.is_some_and(|r| r < months),
        On::Mown { tract } => crops::meadow(sight, tract, when).reaped.is_some_and(|r| r < 0.7),
        On::Out { tract } => sight.land.tracts.get(tract).is_some_and(|t| snow(sight, tract, t, when) < 0.4),
        On::Blooms { tract, month } => sight.land.tracts.get(tract).is_some_and(|t| {
            let now = when.season * 12.0 + if crops::is_south(t) { 6.0 } else { 0.0 };
            let off = (now - month).rem_euclid(12.0);
            off.min(12.0 - off) < 0.9
        }),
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

fn weather(laid: &Laid, sight: &Sight, when: When) -> Weather {
    let knots = match laid.patch.key.size { 0..=2 => 3u8, 3 | 4 => 5, _ => 17 };
    let list: Vec<([f64; 2], f32, f32)> = laid
        .tracts
        .iter()
        .filter_map(|id| sight.land.tracts.get(*id).map(|t| (*id, t)))
        .filter(|(_, t)| !t.is_water())
        .map(|(id, t)| { let (x, y) = t.middle.m(); ([x, y], snow(sight, id, t, when), drought(t, when)) })
        .collect();
    let n = knots as usize;
    let (mut snow, mut dry) = (Vec::with_capacity(n * n), Vec::with_capacity(n * n));
    let step = laid.patch.wide_m as f64 / (n - 1) as f64;
    for j in 0..n {
        for i in 0..n {
            let [s, d] = blend(&list, [laid.patch.from[0] + i as f64 * step, laid.patch.from[1] - j as f64 * step]);
            snow.push(stepped(s));
            dry.push(stepped(d));
        }
    }
    Weather { knots, snow, dry }
}

pub(crate) fn clothes(laid: &Laid, sight: &Sight, when: When) -> Clothes {
    let inks: Vec<GroundInk> = laid.cloths.iter().map(|c| ink_of(sight, c, when)).collect();
    let pieces: Vec<Piece> = laid.pieces.iter().map(|c| c.on(sight, when)).collect();
    let seasonal = all_out(sight, laid.seasonal.iter().map(|s| s.on), when);
    let roaming = all_out(sight, laid.roaming.iter().map(|r| r.1), when);
    let weather = weather(laid, sight, when);
    let mut mark = 0x5ce2e;
    for i in &inks { mark = stir(mark, *i as u64); }
    for (p, c) in pieces.iter().zip(&laid.pieces) { mark = stir(mark, state_of(p, c)); }
    for s in seasonal.iter().chain(&roaming) { mark = stir(mark, *s as u64); }
    for w in weather.snow.iter().chain(&weather.dry) { mark = stir(mark, w.to_bits() as u64); }
    Clothes { inks, pieces, seasonal, roaming, weather, mark }
}

/// The part of a piece that a month can change.
fn state_of(p: &Piece, c: &crate::woods::Costume) -> u64 {
    match (&p.what, c) {
        (_, crate::woods::Costume::Same(_)) => 0,
        (kit::PieceWhat::Tree { state, .. }, _) => 1 + *state as u64,
        (kit::PieceWhat::Animal { state, .. }, _) => 20 + *state as u64,
        _ => 0,
    }
}

fn mesh(of: &GroundMesh, cloth: &[u32], inks: &[GroundInk]) -> GroundMesh {
    GroundMesh { inks: cloth.iter().map(|c| inks[*c as usize]).collect(), ..of.clone() }
}

/// The patch as it is drawn. Its pieces are still numbered by their place in the list that
/// goes with it.
pub(crate) fn dress(laid: &Laid, c: Clothes) -> Made {
    let p = &laid.patch;
    let placed = p.placed.iter().copied().chain(laid.seasonal.iter().zip(&c.seasonal).filter(|s| *s.1).map(|s| s.0.placed)).collect();
    let movers = p.movers.iter().cloned().chain(laid.roaming.iter().zip(&c.roaming).filter(|r| *r.1).map(|r| r.0.0.clone())).collect();
    let patch = Patch {
        key: p.key,
        from: p.from,
        ground: mesh(&p.ground, &laid.ground_cloth, &c.inks),
        water: mesh(&p.water, &laid.water_cloth, &c.inks),
        placed,
        movers,
        smoke: p.smoke.clone(),
        wide_m: p.wide_m,
        tall_m: p.tall_m,
        weather: c.weather,
    };
    Made { patch, pieces: c.pieces }
}
