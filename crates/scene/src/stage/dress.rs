//! Dressing a patch for a month: inks for its fields and waters, leaves for its trees, snow
//! and drought. Everything keeps its place.

use crate::fields::On;
use crate::fields::crops::{self, Year, is_today};
use crate::fields::work::{self, Work};
use crate::ground::lay::{Cloth, Laid};
use crate::ground::sky::blend;
use crate::inner::Made;
use crate::water::{by_month, dry, frozen};
use crate::woods::flowers;
use crate::{GroundInk, GroundMesh, Patch, Weather, When};
use base::*;
use kit::{Ink, Piece};
use land::Tract;
use record::Sight;
use std::collections::BTreeMap;

/// What a patch wears in a month. Two that are alike have the same mark.
pub(crate) struct Clothes {
    inks: Vec<GroundInk>,
    /// How high each of them stands over the ground, as drawn.
    highs: Vec<f32>,
    pieces: Vec<Piece>,
    work: Work,
    seasonal: Vec<bool>,
    roaming: Vec<bool>,
    weather: Weather,
    /// How dry the roads are, 0 to 1.
    dusty: f32,
    pub mark: u64,
}

/// Adds something to a mark.
pub(crate) fn stir(mark: u64, with: u64) -> u64 { Key(mark).and(with).0 }

/// Snow on a tract, 0 to 1. The land's own figure on its own day; in a season held still
/// what a usual year has then.
fn snow(sight: &Sight, id: TractId, t: &Tract, when: When) -> f32 {
    if is_today(sight, when) { if let Some(l) = sight.board.tracts.get(id) { return l.snow.clamp(0.0, 1.0); } }
    let month = when.season * 12.0;
    let (warm, wet) = (by_month(&t.warmth_c, month - 0.6), by_month(&t.rain_mm, month - 0.6));
    ((1.0 - warm) / 4.5).clamp(0.0, 1.0) * (wet / 25.0).clamp(0.0, 1.0)
}

/// So much ice is seen from afar, though a boat may still break it.
const WHITE_CM: f32 = 2.0;

/// How bleached the grass is, 0 to 1: rain of the last two months beside what the sun takes. It bleaches
/// and greens over weeks, and where one sees it rain it is green.
fn drought(t: &Tract, when: When) -> f32 {
    let month = when.season * 12.0;
    let warm = by_month(&t.warmth_c, month - 0.3);
    if warm < 6.0 { return 0.0; }
    let wet = [0.2, 0.8, 1.4, 2.0].map(|ago| by_month(&t.rain_mm, month - ago)).iter().sum::<f32>() / 4.0;
    (1.25 - (wet + 30.0 * t.wet) / (2.2 * warm)).clamp(0.0, 1.0) * (1.0 - 4.0 * crate::falls(by_month(&t.rain_mm, month))).max(0.0)
}

/// How dusty a dirt road is, 0 to 1: what the sun takes in a month beside the rain that fell in it. Where the
/// two are even there is a shower every few days, and the road never dries. And where one sees it rain nobody
/// raises any.
fn dust(t: &Tract, when: When) -> f32 {
    let month = when.season * 12.0;
    let (warm, wet) = (by_month(&t.warmth_c, month), by_month(&t.rain_mm, month - 0.2));
    if warm < 5.0 { return 0.0; }
    ((4.4 * warm - wet) / 60.0).clamp(0.0, 1.0) * (1.0 - 10.0 * crate::falls(wet)).max(0.0)
}

/// In steps, so that a patch is not dressed anew for a snowflake.
fn stepped(x: f32) -> f32 { (x * 24.0).round() / 24.0 }

/// The land is drawn taller than life and people larger, and corn has to reach up to their chests.
/// This is what is left to do where the hills are drawn as they usually are.
const CORN_TALLER: f32 = crate::LARGER / crate::HILLS;

/// The fields of the tracts of a patch on a day.
type Years<'a> = BTreeMap<TractId, Option<Year<'a>>>;

fn ink_of(sight: &Sight, cloth: &Cloth, when: When, years: &Years) -> crops::Field {
    let of = |t: TractId| years.get(&t).and_then(|y| y.as_ref());
    let ink = match *cloth {
        Cloth::Plough { tract, place, within } => return of(tract).map_or(crops::Field { ink: GroundInk::Fallow, high: 0.0 }, |y| y.ploughland(place, within as f64 / 255.0)),
        Cloth::Meadow { tract, place, within } => return of(tract).map_or(crops::Field { ink: GroundInk::Meadow, high: 0.0 }, |y| y.grass(place, within as f64 / 255.0)),
        _ => plain(sight, cloth, when),
    };
    crops::Field { ink, high: 0.0 }
}

fn plain(sight: &Sight, cloth: &Cloth, when: When) -> GroundInk {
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
        Cloth::Sea { tract, open } => if frozen(warmth(tract) + if open { 6.0 } else { 0.0 }, 0.0, true) { GroundInk::Ice } else { GroundInk::Deep },
    }
}

fn is_out(sight: &Sight, on: On, when: When) -> bool {
    match on {
        On::Always => true,
        On::Open(water) => plain(sight, &water, when) != GroundInk::Ice,
        On::Out { tract } => sight.land.tracts.get(tract).is_some_and(|t| snow(sight, tract, t, when) < 0.4),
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
    let mut years: Years = BTreeMap::new();
    for t in laid.cloths.iter().filter_map(|c| match c { Cloth::Plough { tract, .. } | Cloth::Meadow { tract, .. } => Some(*tract), _ => None }).chain(laid.acres.iter().map(|a| a.tract)) {
        years.entry(t).or_insert_with(|| Year::of(sight, t, when, laid.order.get(&t)).map(|y| y.won(laid.newest.get(&t).copied())));
    }
    let fields: Vec<crops::Field> = laid.cloths.iter().map(|c| ink_of(sight, c, when, &years)).collect();
    // Short blades lie under the snow, and only what is tall looks out.
    let mut white: BTreeMap<TractId, bool> = BTreeMap::new();
    let mut under_snow = |c: &Cloth| match c {
        Cloth::Plough { tract, .. } | Cloth::Meadow { tract, .. } => *white.entry(*tract).or_insert_with(|| sight.land.tracts.get(*tract).is_some_and(|t| snow(sight, *tract, t, when) > 0.3)),
        _ => false,
    };
    let (inks, highs): (Vec<GroundInk>, Vec<f32>) = fields.into_iter().zip(&laid.cloths).map(|(f, c)| (f.ink, if f.high < 0.45 && under_snow(c) { 0.0 } else { f.high * CORN_TALLER })).unzip();
    let pieces: Vec<Piece> = laid.pieces.iter().map(|c| c.on(sight, when)).collect();
    let seasonal = all_out(sight, laid.seasonal.iter().map(|s| s.on), when);
    let roaming = all_out(sight, laid.roaming.iter().map(|r| r.1), when);
    let weather = weather(laid, sight, when);
    let dry: Vec<f32> = if laid.patch.movers.iter().any(|m| m.dust > 0.0) || laid.patch.smoke.iter().any(|s| s.ink == Ink::Dust) {
        laid.tracts.iter().filter_map(|id| sight.land.tracts.get(*id)).filter(|t| !t.is_water()).map(|t| dust(t, when)).collect()
    } else { Vec::new() };
    let dusty = (dry.iter().sum::<f32>() / dry.len().max(1) as f32 * 8.0).round() / 8.0;
    let snows = |id: TractId| sight.land.tracts.get(id).map_or(0.0, |t| snow(sight, id, t, when));
    let work = work::hands(laid, sight, when, &years, &snows);
    let mut mark = stir(0x5ce2e, work.mark());
    if dusty > 0.0 { mark = stir(mark, dusty.to_bits() as u64); }
    for (i, h) in inks.iter().zip(&highs) { mark = stir(mark, *i as u64 | (h.to_bits() as u64) << 8); }
    for (p, c) in pieces.iter().zip(&laid.pieces) { mark = stir(mark, state_of(p, c)); }
    for s in seasonal.iter().chain(&roaming) { mark = stir(mark, *s as u64); }
    for w in weather.snow.iter().chain(&weather.dry) { mark = stir(mark, w.to_bits() as u64); }
    Clothes { inks, highs, pieces, work, seasonal, roaming, weather, dusty, mark }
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
    let placed = p.placed.iter().copied().chain(laid.seasonal.iter().zip(&c.seasonal).filter(|s| *s.1).map(|s| s.0.placed)).chain(c.work.placed).collect();
    let movers = p.movers.iter().cloned().map(|m| crate::Mover { dust: m.dust * c.dusty, ..m }).chain(laid.roaming.iter().zip(&c.roaming).filter(|r| *r.1).map(|r| r.0.0.clone())).chain(c.work.movers).collect();
    let mut ground = mesh(&p.ground, &laid.ground_cloth, &c.inks);
    for ((at, cloth), lift) in ground.points.iter_mut().zip(&laid.ground_cloth).zip(&laid.lifts) { if *lift > 0 { at[1] += c.highs[*cloth as usize]; } }
    let mut pieces = c.pieces;
    pieces.extend(c.work.pieces);
    let patch = Patch {
        key: p.key,
        from: p.from,
        ground,
        water: mesh(&p.water, &laid.water_cloth, &c.inks),
        placed,
        movers,
        smoke: p.smoke.iter().copied().filter_map(|s| if s.ink != Ink::Dust { Some(s) } else { (c.dusty > 0.0).then_some(crate::Smoke { much: s.much * c.dusty, ..s }) }).chain(c.work.smoke).collect(),
        wide_m: p.wide_m,
        tall_m: p.tall_m,
        weather: c.weather,
    };
    Made { patch, pieces }
}
