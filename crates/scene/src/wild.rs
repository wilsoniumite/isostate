//! Animals, wild and kept (design pages 5 and 17).
//!
//! Wild ones live where their sky, their ground and enough room are left to them, by the
//! same sum by which the card of a tract names them. So the great herds go first as a
//! region fills, and foxes stay among the fields. Kept ones stand on the grass of whoever
//! keeps them. One drawn beast stands for several, and they are as much larger than life as
//! the trees beside them.
//!
//! Some stand and some wander along a short line, there and back, for ever.

use crate::fields::plan::Plan;
use crate::fields::{On, Seasonal};
use crate::ground::grain::unit;
use crate::ground::lay::Laid;
use crate::ground::relief::basin;
use crate::ground::sky::{FARMS, share};
use crate::ground::zones::{Footing, footing};
use crate::ground::Scope;
use crate::woods::Costume;
use crate::woods::stands::Clime;
use crate::{LARGER, Lit, Mover, Placed};
use base::*;
use board::{Thing, TractLine};
use facts::Animal;
use kit::{AnimalState, Piece, PieceWhat};
use land::{Tract, Use};
use std::sync::Arc;

/// Metres from one place where wild animals may be met to the next.
const HAUNT_M: f64 = 760.0;
/// Below so many kilograms nobody sees it in the grass.
const SEEN_KG: f64 = 2.5;
/// A beast is drawn so long that nearer than this to a fence it would stand in it.
const BEAST_M: f64 = 4.0;
/// Metres of water in which whatever lives in it still has ground under its feet. None is met further out.
const WADES_M: f64 = 1.5;
/// So much of its height is under water at most: one that could not stand there any more swims.
const SINKS: f64 = 0.35;

pub(crate) fn animals(scope: &Scope, out: &mut Laid) {
    if scope.size > 1 { return; }
    kept(scope, out);
    haunts(scope, out);
    if scope.size == 0 { overhead(scope, out); }
}

/// One beast about to be put down.
struct Beast { key: Key, of: Thing, at: [f64; 2], own: Key, tract: TractId, wanders: bool, wades: bool, /// In which month it is there, for one of a herd that somebody keeps.
    month: Option<u8> }

/// How high a beast of a height stands that is in the water, where it can be: on the ground, or as deep as it swims.
fn wading(scope: &Scope, at: [f64; 2], tall_m: f64) -> Option<f64> {
    let w = Water::at(scope, at).filter(|w| w.deep_m <= WADES_M && !scope.taken.near(scope.local(at), BEAST_M))?;
    Some(w.level - w.deep_m.min(SINKS * tall_m * (LARGER / 1.6) as f64))
}

fn put(scope: &Scope, b: Beast, out: &mut Laid) {
    let on = b.month.map_or(On::Always, |month| On::Out { tract: b.tract, month });
    let tall_m = if b.wades { drawn::tall(b.key) as f64 } else { 0.0 };
    // Where its feet are at a spot, if it can be there.
    let stand = |p: [f64; 2]| if b.wades {
        wading(scope, p, tall_m).map(|up| { let l = scope.local(p); [l[0] as f32, up as f32, -l[1] as f32] })
    } else {
        (scope.is_free(p, 2.0) && !scope.by_a_fence(p, BEAST_M)).then(|| scope.stand(p, 0.0))
    };
    let Some(at) = stand(b.at) else { return };
    let turn = (unit(b.own, 1) * 8.0) as u8;
    let state = match unit(b.own, 2) { u if b.wanders || u < 0.12 => AnimalState::Walking, u if u < 0.68 => AnimalState::Grazing, _ => AnimalState::Standing };
    let piece = out.piece(Costume::Beast { key: b.key, male: unit(b.own, 7) < if b.month.is_some() { 0.04 } else { 0.3 }, state, tract: b.tract, turn });
    let facing = unit(b.own, 3) * maths::TAU;
    if b.wanders {
        // A few steps this way and that, and back again.
        let mut line = Vec::with_capacity(6);
        let (mut p, mut angle) = (b.at, facing);
        for k in 0..6 {
            let Some(feet) = stand(p) else { break };
            line.push(feet);
            angle += (unit(b.own, 10 + k) - 0.5) * 1.6;
            p = [p[0] + maths::cos(angle) * 9.0, p[1] + maths::sin(angle) * 9.0];
        }
        if line.len() > 1 {
            let mover = Mover { pieces: vec![piece], line: Arc::new(line), metres_a_second: 0.25 + 0.35 * unit(b.own, 4) as f32, begins: unit(b.own, 5) as f32, back: true, fades: [false; 2], larger: 1.0, home: Vec::new(), dust: 0.0, of: b.of };
            return out.roaming.push((mover, on));
        }
    }
    let size = LARGER * (0.9 + 0.2 * unit(b.own, 6) as f32);
    let placed = Placed { piece, at, turn: facing as f32, size: [size; 3], of: b.of, risen: 1.0, lit: Lit::default(), climbs: 0.0 };
    out.seasonal.push(Seasonal { placed, on });
}

// ---------------------------------------------------------------- kept

fn kept(scope: &Scope, out: &mut Laid) {
    let all = &scope.sight.facts;
    for (id, plan) in &scope.plans {
        let Some(line) = scope.line(*id) else { continue };
        if line.herds.is_empty() { continue; }
        // They stand on the pasture and the common, and on the meadow where there is neither.
        let grass = |u: &[Use]| plan.lots.iter().filter(|l| u.contains(&l.what)).map(|l| l.m2).sum::<f64>();
        let on: &[Use] = if grass(&[Use::Pasture, Use::Common]) > 2000.0 { &[Use::Pasture, Use::Common] } else { &[Use::Meadow] };
        let whole = grass(on);
        if whole < 1000.0 { continue; }
        // Some of the small ones are out on the ploughland that rests (`fields::work`).
        let ploughed = scope.sight.land.tracts.get(*id).map_or(0.0, |t| t.m2_of(Use::Plough) as f64);
        let rests = crate::fields::work::REST_GRASS * ploughed * crate::fields::work::resting_eighths(scope.sight, *id) as f64 / 8.0;
        for (h, (herd, heads)) in line.herds.iter().enumerate() {
            let Some(kind) = all.herds.get(*herd) else { continue };
            let weight = all.goods.get(kind.good).map_or(0.2, |g| g.weight_t);
            // Hens and what lives in sheds are not out on the grass, and a hive has no legs.
            if weight < 0.01 || kind.grass < 0.4 || kind.walks_km <= 0.0 { continue; }
            let stands_for = if weight > 0.2 { 5.0 } else { 11.0 };
            let here = if weight > 0.2 { 1.0 } else { whole / (whole + rests) };
            let many = *heads as f64 * here / stands_for;
            let all_of_them = (many.floor() + (unit(plan.lots[0].key.and(700 + h as u64), 0) < many.fract()) as i32 as f64) as u64;
            // Where they are in each month of the year is known now, and the land is not laid anew because they have gone to the next field.
            for month in 0..12u8 {
                let mut left = all_of_them;
                for lot in grazed(plan, on, kind.key, month) {
                    if left == 0 { break; }
                    let n = left.min(((lot.m2 / 600.0) as u64).clamp(1, 14));
                    left -= n;
                    herd_of(scope, *id, plan, lot.key, lot.middle, (maths::sqrt(lot.m2) * 0.33).min(12.0 + 9.0 * maths::sqrt(n as f64)), n, kind.key, lot.key.and(700 + h as u64), month, out);
                }
            }
        }
    }
}

/// The fields on which the beasts of one kind are in a month, the first of them first. A herd is
/// together, in one field or a few of them, and the next month in others: the grass has to rest. A cow
/// in every field would be nobody's herd.
pub(crate) fn grazed<'a>(plan: &'a Plan, on: &[Use], kind: Key, month: u8) -> Vec<&'a crate::fields::plan::Lot> {
    let key = kind.and(month as u64);
    let mut lots: Vec<_> = plan.lots.iter().filter(|l| on.contains(&l.what)).collect();
    lots.sort_by(|a, b| unit(a.key.and(key.0), 0).total_cmp(&unit(b.key.and(key.0), 0)));
    lots
}

#[allow(clippy::too_many_arguments)]
fn herd_of(scope: &Scope, tract: TractId, plan: &Plan, lot: Key, middle: [f64; 2], wide: f64, n: u64, kind: Key, key: Key, month: u8, out: &mut Laid) {
    for i in 0..n {
        let own = key.and(i);
        // Near each other, but not in rows.
        let (angle, far) = (unit(own, 20) * maths::TAU, maths::sqrt(unit(own, 21)) * wide);
        let at = [middle[0] + maths::cos(angle) * far, middle[1] + maths::sin(angle) * far];
        if !scope.is_mine(at) || !scope.is_free(at, 3.0) || !scope.is_of(at, tract) { continue; }
        let Some((_, natural)) = scope.natural(at) else { continue };
        if plan.lot(plan.uv(at, natural)).is_none_or(|l| l.key != lot) { continue; }
        let wanders = scope.size == 0 && unit(own, 22) < 0.35;
        put(scope, Beast { key: kind, of: Thing::Tract(tract), at, own, tract, wanders, wades: false, month: Some(month) }, out);
    }
}

// ---------------------------------------------------------------- wild

/// How well a tract does for a wild animal, 0 for not at all. Those that need most room or
/// bear people least are gone first, and nothing here names them.
fn lives_here(a: &Animal, t: &Tract, line: Option<&TractLine>, sky: &Clime) -> f64 {
    if !a.home.is_empty() && !a.home.contains(&t.old_land) { return 0.0; }
    let suits = sky.suits(&a.limits);
    if suits < 0.15 { return 0.0; }
    let left = line.map_or(1.0, |l| l.wild as f64);
    let wild = left + (1.0 - left) * a.bears_people;
    let used = share(t, &FARMS) as f64 * (1.0 - a.bears_people);
    let room = maths::ln(1.0 + a.room_km2) / maths::ln(1001.0);
    if wild * (1.0 - used) > 0.1 + 0.8 * room * (1.0 - a.bears_people) { suits } else { 0.0 }
}

fn haunts(scope: &Scope, out: &mut Laid) {
    let all = &scope.sight.facts;
    let land = &scope.sight.land;
    // No herd is wider than this, and none is met further than this from where it was looked for.
    let (margin, moves) = (120.0, HAUNT_M / 2.0);
    let [w, s, e, n] = scope.area;
    let cell = |v: f64| (v / HAUNT_M).floor() as i64;
    for j in cell(s - margin - moves)..=cell(n + margin + moves) {
        for i in cell(w - margin - moves)..=cell(e + margin + moves) {
            let key = key_of("haunt").and(i as u64).and(j as u64);
            let middle = [(i as f64 + unit(key, 1)) * HAUNT_M, (j as f64 + unit(key, 2)) * HAUNT_M];
            let Some(middle) = met(scope, middle, moves) else { continue };
            if middle[0] < w - margin || middle[0] > e + margin || middle[1] < s - margin || middle[1] > n + margin { continue; }
            let ground = Ground::at(scope, middle);
            let Some(tract) = land.tract_at(Spot::from_m(middle[0], middle[1])) else { continue };
            let Some(t) = land.tracts.get(tract) else { continue };
            let sky = Clime::of(&t.warmth_c, &t.rain_mm);
            // One draw for each kind that could be met here; the luckiest shows itself.
            let mut best: Option<(f64, AnimalId)> = None;
            for (id, a) in all.animals.iter() {
                if a.weight_kg < SEEN_KG || !ground.suits(a, t) { continue; }
                let suits = lives_here(a, t, scope.line(tract), &sky);
                // Whatever ranges far is met seldom.
                let seldom = maths::pow(1.0 + a.room_km2, -0.35);
                let luck = unit(key, a.key.0) / (suits * seldom).max(1.0e-6);
                if suits > 0.0 && luck < 1.6 && best.is_none_or(|b| luck < b.0) { best = Some((luck, id)); }
            }
            let Some((_, id)) = best else { continue };
            let a = &all.animals[id];
            let many = (a.together.max(1) as f64 * (0.5 + 0.6 * unit(key, 3))).clamp(1.0, 16.0) as u64;
            let wide = (6.0 * maths::sqrt(many as f64) * maths::cbrt(a.weight_kg / 60.0).clamp(0.6, 2.5) * LARGER as f64).min(110.0);
            for k in 0..many {
                let own = key.and(30 + k);
                let (angle, far) = (unit(own, 20) * maths::TAU, maths::sqrt(unit(own, 21)) * wide);
                let at = [middle[0] + maths::cos(angle) * far, middle[1] + maths::sin(angle) * far];
                if !scope.is_mine(at) { continue; }
                // The herd keeps to its ground: none in the water unless it lives there, none on a road or
                // in a hedge.
                let wades = ground.water.is_some();
                if !wades && !scope.is_free(at, 3.0) { continue; }
                let wanders = scope.size == 0 && unit(own, 22) < 0.5;
                put(scope, Beast { key: a.key, of: Thing::Animal(id), at, own, tract, wanders, wades, month: None }, out);
            }
        }
    }
}

/// Metres from one place over which birds may be seen to pass to the next, and how high they go. Up
/// there they are larger still than what stands on the ground, or nobody would notice them.
const SKY_M: f64 = 1700.0;
const UP_M: f64 = 75.0;
const ALOFT: f64 = 1.8;

/// Geese, cranes and storks in the air, one behind the other to both sides of the first. They fly
/// round in a wide ring over the ground they live on, so nobody sees them come from nowhere.
fn overhead(scope: &Scope, out: &mut Laid) {
    let all = &scope.sight.facts;
    let land = &scope.sight.land;
    let [w, s, e, n] = scope.area;
    let cell = |v: f64| (v / SKY_M).floor() as i64;
    for j in cell(s)..=cell(n) {
        for i in cell(w)..=cell(e) {
            let key = key_of("birds overhead").and(i as u64).and(j as u64);
            let middle = [(i as f64 + unit(key, 1)) * SKY_M, (j as f64 + unit(key, 2)) * SKY_M];
            if !scope.is_mine(middle) { continue; }
            let Some(tract) = land.tract_at(Spot::from_m(middle[0], middle[1])) else { continue };
            let Some(t) = land.tracts.get(tract) else { continue };
            let sky = Clime::of(&t.warmth_c, &t.rain_mm);
            let best = all.animals.iter().filter(|(_, a)| drawn::flies(a.key)).filter_map(|(id, a)| {
                let suits = lives_here(a, t, scope.line(tract), &sky);
                (suits > 0.0).then(|| (unit(key, a.key.0) / suits, id))
            }).min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((luck, id)) = best else { continue };
            if luck > 0.8 { continue; }
            let a = &all.animals[id];
            let Some((_, level)) = scope.natural(middle) else { continue };
            let many = (a.together as f64 * (0.3 + 0.6 * unit(key, 3))).clamp(3.0, 11.0) as i32;
            let wide = 170.0 + 130.0 * unit(key, 4);
            for k in 0..many {
                let own = key.and(60 + k as u64);
                // The first in the middle, the next to its left and its right, each a little behind.
                let rank = (k + 1) / 2;
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let far = wide + side * rank as f64 * 2.0 * ALOFT * LARGER as f64;
                let up = (level + UP_M + 30.0 * unit(key, 5) - rank as f64 * 0.4) as f32;
                let line: Vec<[f32; 3]> = (0..=32).map(|p| {
                    let angle = maths::TAU * p as f64 / 32.0;
                    let l = scope.local([middle[0] + maths::cos(angle) * far, middle[1] + maths::sin(angle) * far]);
                    [l[0] as f32, up, -l[1] as f32]
                }).collect();
                let turn = (unit(own, 1) * 8.0) as u8;
                let piece = out.piece(Costume::Same(Piece { what: PieceWhat::Animal { key: a.key, male: false, state: AnimalState::Flying }, turn }));
                let behind = rank as f64 * 2.6 * ALOFT * LARGER as f64 / (maths::TAU * far);
                let mover = Mover { pieces: vec![piece], line: Arc::new(line), metres_a_second: 12.0 * (far / wide) as f32, begins: (unit(key, 6) + 1.0 - behind).rem_euclid(1.0) as f32, back: false, fades: [false; 2], larger: ALOFT as f32, home: Vec::new(), dust: 0.0, of: Thing::Animal(id) };
                out.roaming.push((mover, On::Always));
            }
        }
    }
}

/// What kind of ground a spot is to an animal.
struct Ground { water: Option<Water>, foot: Option<Footing> }

/// A lake or the sea: how high it stands, and how deep it is here.
struct Water { level: f64, deep_m: f64, salt: bool }

impl Water {
    fn at(scope: &Scope, p: [f64; 2]) -> Option<Water> {
        let (t, natural) = scope.natural(p)?;
        basin(&scope.sight.land, t).map(|b| Water { level: b.level, deep_m: b.level - natural, salt: b.lake.is_none() }).filter(|w| w.deep_m > 0.3)
    }
}

/// Where whoever lives about here is met. In deep water that is on the nearest flat by the shore, if there is one so near.
fn met(scope: &Scope, p: [f64; 2], within_m: f64) -> Option<[f64; 2]> {
    let flat = |p: [f64; 2]| Water::at(scope, p).map(|w| w.deep_m <= WADES_M);
    if flat(p) != Some(false) { return Some(p); }
    (1..=4).flat_map(|far| (0..8).map(move |way| (far as f64 * within_m / 4.0, way as f64 * maths::TAU / 8.0)))
        .map(|(far, way)| [p[0] + far * maths::cos(way), p[1] + far * maths::sin(way)])
        .find(|q| flat(*q) == Some(true))
}

impl Ground {
    fn at(scope: &Scope, p: [f64; 2]) -> Ground {
        let water = Water::at(scope, p);
        Ground { foot: if water.is_none() { footing(scope, p) } else { None }, water }
    }
    fn suits(&self, a: &Animal, t: &Tract) -> bool {
        let wooded = self.foot.as_ref().is_some_and(|f| f.grain < f.cover);
        let damp = self.foot.as_ref().map_or(1.0, |f| f.damp);
        a.lives.iter().any(|l| match l.as_str() {
            "water" => self.water.as_ref().is_some_and(|w| !w.salt || a.limits.bears_salt),
            "woods" => self.water.is_none() && wooded,
            "open" => self.water.is_none() && !wooded,
            "shore" => self.water.is_none() && t.by_sea,
            "marsh" => self.water.is_none() && damp > 0.7,
            _ => false,
        })
    }
}
