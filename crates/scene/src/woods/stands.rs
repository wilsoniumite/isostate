//! Which plants stand where (design page 5, "What grows where").
//!
//! A wood is made of stands, a few hundred metres each, and a stand has one kind of tree,
//! with a few of a second among them. The kind is the one that does best under that sky,
//! on that rock and with its feet that wet: the same sum by which the land's own farmers
//! find their timber, so the picture shows the trees the card of a tract names.

use super::come_up;
use crate::ground::grain::{sway, unit};
use base::*;
use board::TractLine;
use facts::{Catalogue, Limits, Plant};
use land::{Tract, Use};

/// Metres from one stand to the next, about.
pub(crate) const STAND_M: f64 = 520.0;
/// Shrubs and flowers grow in smaller drifts.
const DRIFT_M: f64 = 130.0;
/// What a plant loses on a rock it does not like. The same figure as `fields` has.
const UNLIKED: f64 = 0.75;

/// What a plant feels of the sky of a place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Clime { pub hot: f64, pub cold: f64, pub rain: f64, warm_months: f64, dry_months: f64 }

impl Clime {
    pub fn of(warmth: &[f32; 12], rain: &[f32; 12]) -> Clime {
        Clime {
            hot: warmth.iter().copied().fold(f32::MIN, f32::max) as f64,
            cold: warmth.iter().copied().fold(f32::MAX, f32::min) as f64,
            rain: rain.iter().sum::<f32>() as f64,
            warm_months: warmth.iter().filter(|c| **c >= 10.0).count() as f64,
            dry_months: (0..12).filter(|m| rain[*m] < 2.0 * warmth[*m]).count() as f64,
        }
    }
    /// How well it suits something that lives, 0 to 1.
    pub fn suits(&self, l: &Limits) -> f64 {
        let cold = within(self.cold, l.coldest_month_c[0] - 1.0, l.coldest_month_c[1] + 1.0, 2.0, 2.0);
        if cold <= 0.0 { return 0.0; }
        let hot = within(self.hot, l.warmest_month_c[0] - 1.0, l.warmest_month_c[1] + 1.0, 3.0, 3.0);
        let rain = within(self.rain, l.rain_mm[0] * 0.85, l.rain_mm[1] * 1.15, l.rain_mm[0] * 0.5 + 10.0, l.rain_mm[1] * 0.3);
        let long = maths::ease(l.warm_months - 2.0, l.warm_months, self.warm_months);
        let dry = maths::ease(l.driest_months + 2.5, l.driest_months, self.dry_months);
        cold * hot * rain * long * dry
    }
}

fn within(x: f64, lo: f64, hi: f64, soft_lo: f64, soft_hi: f64) -> f64 {
    if x <= lo || x >= hi { return 0.0; }
    maths::ease(lo, lo + soft_lo.max(0.01), x) * maths::ease(hi, hi - soft_hi.max(0.01), x)
}

/// How well a plant does on a spot of ground: its rock, how wet it is and how steep.
fn on_ground(p: &Plant, rock: RockId, wet: f64, slope: f64) -> f64 {
    let l = &p.limits;
    let wet = within(wet, l.wetness[0] - 0.12, l.wetness[1] + 0.12, 0.15, 0.15);
    let steep = if l.steepest <= 0.0 { 1.0 } else { maths::ease(l.steepest * 1.2, l.steepest * 0.5, slope) };
    wet * steep * if p.likes.is_empty() || p.likes.contains(&rock) { 1.0 } else { UNLIKED }
}

fn is_at_home(p: &Plant, t: &Tract) -> bool { p.home.is_empty() || p.home.contains(&t.old_land) }

/// The tree that makes most timber on a tract, and the cubic metres of it on a hectare.
fn timber_tree(all: &Catalogue, t: &Tract) -> Option<(PlantId, f64)> {
    let sky = Clime::of(&t.warmth_c, &t.rain_mm);
    let mut best: Option<(PlantId, f64, f64)> = None;
    for (id, p) in all.plants.iter() {
        if p.timber_m3_ha <= 0.0 || !is_at_home(p, t) { continue; }
        let worth = sky.suits(&p.limits) * on_ground(p, t.rock, t.wet as f64, t.slope as f64) * p.timber_m3_ha / p.grown_years.max(5.0);
        if worth > 0.0 && best.is_none_or(|b| worth > b.1) { best = Some((id, worth, p.timber_m3_ha)); }
    }
    best.map(|b| (b.0, b.2))
}

/// How much of the ground of a tract its timber covers, if it stands as thick as a grown
/// wood and the rest is bare. That is how it is drawn: less timber is a smaller wood with
/// gaps in it, and not a thin one.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Stock {
    /// Share of the open ground that nobody farms. What was given up counts for as much as has come up on it.
    pub open: f32,
    /// How tall the trees on what was given up are beside grown ones ([`come_up`]).
    pub come_up: f32,
    /// Share of the woods that somebody keeps.
    pub held: f32,
    /// Share of all the land that is wood, planted or not.
    pub share: f32,
    /// Share of the open ground whose trees were felled in the last month, gliding. The books fell for a
    /// week at once, and what is seen of it goes bit by bit.
    pub cut: f32,
}

/// A wood is of all ages, and holds so much of what a grown one would.
const MIXED: f64 = 0.62;

/// Seedlings are set in grass, and it is so many years before they shade it out. Until then nobody would call it a wood.
pub(crate) const SHADE_YEARS: f64 = 9.0;

/// Years since trees were planted in rows on a tract: the mean of its hectares.
pub(crate) fn planted_years(t: &Tract, day: Day) -> f64 { super::years(t, Use::Planted, day) }

/// `felled_ha` is what was felled here in the last month, in planted rows or out of them: of that so much is told off as there are rows beside the
/// trees that came by themselves.
pub(crate) fn stock(all: &Catalogue, t: &Tract, line: Option<&TractLine>, felled_ha: f64, day: Day) -> Stock {
    let ha = |of: &[Use]| t.held.iter().filter(|h| of.contains(&h.what)).map(|h| h.m2 as f64).sum::<f64>() / 10_000.0;
    let up = come_up(t, day);
    let (kept, open, rows) = (ha(&[Use::Wood]), ha(&[Use::Wild, Use::Common]) + up * ha(&[Use::Idle]), ha(&[Use::Planted]));
    let shaded = if planted_years(t, day) < SHADE_YEARS { 0.0 } else { rows };
    let Some((_, m3)) = line.filter(|l| l.timber_m3 > 0.0).and_then(|_| timber_tree(all, t)) else { return Stock { share: share_of(shaded, t), come_up: up as f32, ..Stock::default() } };
    let full = m3 * MIXED;
    // Hectares it would cover, less what stands in planted rows.
    let mut covers = (line.map_or(0.0, |l| l.timber_m3 as f64) / full - rows * 0.6).max(0.0);
    // Woods that are kept are where the timber is; the rest stands on open ground.
    let held = if kept > 0.0 { (covers / kept).min(1.0) } else { 0.0 };
    covers -= held * kept;
    // Young trees cover the ground long before they are worth much.
    let on_open = |covers: f64| if open > 0.0 { maths::pow((covers / open).clamp(0.0, 1.0), 0.8) } else { 0.0 };
    let of_open = on_open(covers);
    let cut = if held < 1.0 && kept > 0.0 { 0.0 } else { on_open(covers + felled_ha * if rows > 0.0 { covers / (covers + rows) } else { 1.0 }) - of_open };
    Stock { come_up: up as f32, open: of_open as f32, held: held as f32, share: share_of(held * kept + of_open * open + shaded, t), cut: cut as f32 }
}

fn share_of(ha: f64, t: &Tract) -> f32 { (ha * 10_000.0 / (t.area_m2 as f64).max(1.0)).clamp(0.0, 1.0) as f32 }

/// One stand of trees, or one drift of shrubs: its kinds, the common one first.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Stand { pub kinds: [Option<PlantId>; 2] }

impl Stand {
    /// The kind of one plant in it. Few are of the second.
    pub fn kind(&self, key: Key) -> Option<PlantId> { if unit(key, 71) < 0.16 { self.kinds[1].or(self.kinds[0]) } else { self.kinds[0] } }
}

/// By what a stand is known: the nearest of a net of middles strewn over the land. Its edge
/// is ragged.
pub(crate) fn stand_of(at: [f64; 2], small: bool) -> ((i64, i64), [f64; 2]) {
    let (wide, of) = if small { (DRIFT_M, key_of("drift")) } else { (STAND_M, key_of("stand")) };
    let p = [at[0] + wide * 0.16 * sway(at, wide * 0.4, of.and(8)), at[1] + wide * 0.16 * sway(at, wide * 0.4, of.and(9))];
    let (i, j) = ((p[0] / wide).floor() as i64, (p[1] / wide).floor() as i64);
    let mut best = (f64::MAX, (0, 0), [0.0; 2]);
    for y in j - 1..=j + 1 {
        for x in i - 1..=i + 1 {
            let k = of.and(x as u64).and(y as u64);
            let m = [(x as f64 + unit(k, 1)) * wide, (y as f64 + unit(k, 2)) * wide];
            let far = maths::hypot(m[0] - p[0], m[1] - p[1]);
            if far < best.0 { best = (far, (x, y), m); }
        }
    }
    (best.1, best.2)
}

/// A plant that does worse than this is not there.
const HARDLY: f64 = 0.04;

/// Everything that could grow under the sky of a tract, trees or what is none, and how well.
pub(crate) fn likes_it(all: &Catalogue, t: &Tract, trees: bool) -> Vec<(PlantId, f64)> {
    let sky = Clime::of(&t.warmth_c, &t.rain_mm);
    all.plants.iter().filter(|(_, p)| (p.timber_m3_ha > 0.0) == trees && is_at_home(p, t)).map(|(id, p)| (id, sky.suits(&p.limits))).filter(|l| l.1 >= HARDLY).collect()
}

/// Chooses the kinds of a stand, among those that like the sky, by the ground in its middle.
#[allow(clippy::too_many_arguments)]
pub(crate) fn choose(all: &Catalogue, t: &Tract, likes: &[(PlantId, f64)], id: (i64, i64), rock: RockId, wet: f64, slope: f64, trees: bool) -> Stand {
    let own = key_of(if trees { "trees of a stand" } else { "plants of a drift" }).and(id.0 as u64).and(id.1 as u64);
    let mut best: [(f64, Option<PlantId>); 2] = [(0.0, None); 2];
    for (id, sky) in likes {
        let p = &all.plants[*id];
        let fit = sky * on_ground(p, rock, wet, slope);
        if fit < HARDLY { continue; }
        let much = if trees { p.timber_m3_ha / p.grown_years.max(5.0) } else { 1.0 };
        // A little luck decides between kinds that do nearly as well as each other.
        let luck = if trees { 0.75 + 0.5 * unit(own, p.key.0) } else { 0.2 + unit(own, p.key.0) };
        let worth = fit * much * luck;
        if worth > best[0].0 {
            best[1] = best[0];
            best[0] = (worth, Some(*id));
        } else if worth > best[1].0 {
            best[1] = (worth, Some(*id));
        }
    }
    // The books have counted timber here by the ground of the whole tract. Where its trees would
    // not do on just this spot, they stand here all the same, or there would be a wood without any.
    if trees && best[0].1.is_none() { return Stand { kinds: [timber_tree(all, t).map(|b| b.0), None] }; }
    // A second that does far worse is not there.
    let second = if best[1].0 > best[0].0 * 0.35 { best[1].1 } else { None };
    Stand { kinds: [best[0].1, second] }
}
