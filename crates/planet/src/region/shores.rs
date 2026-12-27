//! Where a region can be laid that holds two lands and a wide sea between them.
//!
//! Design page 3 allows such a region and page 15 wants one: an old country on one shore, and on the
//! other nobody. Hardly any place on a planet is like that, so this goes over all of it.
//! First in squares of a few kilometres: some thousand middles are tried, each with rectangles of
//! every size, and most fall out because they hold too much land or too little. What
//! is left is flooded square by square, to see how many lands it is and how far apart. The best of
//! them are pushed about until they get no better, and only these are looked at point by point.
//!
//! No rule of a game asks for it. `iso-run shores` does, for whoever looks for ground to try things on.

use super::card::{PITS_REACH_M, bears, refusal, slope, under};
use super::{Sheet, off_the_poles, reaches_km, rectangle};
use crate::place::{V3, climate, dot, lat_lon, rain_of, v3, warmth_of};
use crate::{Climate, LatLon, Planet, Region, Water, Way};
use base::geo::Bounds;
use base::*;
use facts::Catalogue;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// What somebody looks for.
#[derive(Clone, Debug)]
pub struct ShoresAsk {
    /// Square kilometres of both lands together, the least and the most.
    pub land_km2: [f64; 2],
    /// The least sea between them, wherever one measures.
    pub apart_km: f64,
    /// What counts as farmland is ground on which one of these grows.
    pub grain: Vec<CropId>,
    /// Kinds of ground, each by all the ores that would do for it, and how much one is worth beside the others.
    pub grounds: Vec<(Vec<OreId>, f64)>,
    /// As many places as this on one planet, none near a better one.
    pub most: usize,
}

/// One of the two lands.
#[derive(Clone, Debug)]
pub struct Shore {
    /// A place on it, as far as any from the sea and from the edge of the region.
    pub at: LatLon,
    pub km2: f64,
    /// So many square kilometres of level ground of the best soil under a sky for grain would bear as much as all of it.
    pub farm_km2: f64,
    pub climates: Vec<(Climate, f64)>,
    /// Ores within reach of a pit: under which part of the land, and tonnes of clean ore in the beds that lie there.
    pub ores: Vec<(OreId, f64, f64)>,
    /// Which of the kinds of ground asked for it has.
    pub has: Vec<bool>,
}

/// Two lands with a sea between them.
#[derive(Clone, Debug)]
pub struct Shores {
    pub region: Region,
    pub wide_km: f64,
    pub tall_km: f64,
    /// The one that is better to live on first: more of the grounds, then more farmland.
    pub lands: [Shore; 2],
    /// Islands and whatever else belongs to neither.
    pub others_km2: f64,
    /// From the one to the other where they come nearest.
    pub apart_km: f64,
    pub worth: f64,
}

/// Middles tried in the first round, and the side of a square.
const TRIES: usize = 3_000;
const SQUARE_KM: f64 = 6.0;
/// Squares from the middle to the farthest edge that is tried, and to the nearest; and so many more each time.
const FAR: usize = 36;
const NEAR: usize = 9;
const STEP: usize = 3;
/// Each land has to be at least so large a part of the two together, and all else no more than so much beside them.
const LEAST_PART: f64 = 0.35;
const OTHERS: f64 = 0.06;

/// What has to be known of a point.
struct Seen { at: V3, sort: u8, farm: f32, grounds: u16 }
const SEA: u8 = 0;
const LAND: u8 = 1;

/// The country round a middle, in squares.
struct Squares { side: usize, land: Vec<bool>, farm: Vec<f32>, grounds: Vec<u16>, sums: Vec<u32> }

#[derive(Clone, Copy, Debug)]
struct Found { worth: f64, half: [usize; 2] }

pub(crate) fn shores(planet: &Planet, all: &Catalogue, ask: &ShoresAsk) -> Vec<Shores> {
    let radius_km = planet.settings.radius_km;
    let n = planet.net.len();
    if n == 0 { return Vec::new(); }
    // As many points as are needed for three or four in each square.
    let every = ((n as f64 / (4.0 * maths::PI * radius_km * radius_km / SQUARE_KM / SQUARE_KM * 4.0)) as usize).max(1);
    let mut seen: Vec<Seen> = (0..n / every).into_par_iter().map(|i| look(planet, all, ask, i * every)).collect();
    let places: Vec<(V3, u16)> = planet.beds.iter().filter(|(_, b)| b.top_m < 1000.0).map(|(_, b)| (v3(b.middle), mask(ask, b.ore))).filter(|b| b.1 != 0).collect();
    mark(&mut seen, &places, radius_km);

    let judge = |at: LatLon| -> Option<Found> { best_window(&Squares::round(at, radius_km, &seen), radius_km, ask) };
    let golden = maths::PI * (3.0 - maths::sqrt(5.0));
    let first: Vec<(Found, LatLon)> = (0..TRIES)
        .into_par_iter()
        .filter_map(|i| {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / TRIES as f64;
            let r = maths::sqrt(1.0 - z * z);
            let turn = golden * i as f64;
            let at = lat_lon(Way([(r * maths::cos(turn)) as f32, (r * maths::sin(turn)) as f32, z as f32]));
            Some((judge(at)?, at))
        })
        .collect();
    let mut order: Vec<usize> = (0..first.len()).collect();
    order.sort_by(|a, b| first[*b].0.worth.total_cmp(&first[*a].0.worth).then(a.cmp(b)));
    // None beside a better one.
    let mut some: Vec<(Found, LatLon)> = Vec::new();
    let far = |a: LatLon, b: LatLon| radius_km * maths::acos(dot(v3(a.way()), v3(b.way())).clamp(-1.0, 1.0));
    for i in order {
        // Some of them turn out to be nearer or more than two when they are looked at closely.
        if some.len() >= (ask.most * 4).max(16) { break; }
        if some.iter().all(|s| far(s.1, first[i].1) > 80.0) { some.push(first[i]); }
    }
    let mut out: Vec<Shores> = some
        .into_par_iter()
        .filter_map(|(mut found, mut at)| {
            let mut step = 24.0;
            while step >= 6.0 {
                let sheet = Sheet::at(at, radius_km);
                let better = [(step, 0.0), (0.0, step), (-step, 0.0), (0.0, -step)].into_iter().filter_map(|(x, y)| { let to = lat_lon(sheet.way(x, y)); Some((judge(to)?, to)) }).max_by(|a, b| a.0.worth.total_cmp(&b.0.worth));
                match better { Some((f, to)) if f.worth > found.worth + 1e-9 => (found, at) = (f, to), _ => step /= 2.0 }
            }
            // As it will be typed: a hundredth of a degree is a hundred metres here.
            let round = |x: f64| (x * 100.0).round() / 100.0;
            closely(planet, all, ask, LatLon { lat: round(at.lat), lon: round(at.lon) }, found.half.map(|h| 2.0 * h as f64 * SQUARE_KM))
        })
        .collect();
    out.sort_by(|a, b| b.worth.total_cmp(&a.worth).then(a.region.middle.lat.total_cmp(&b.region.middle.lat)));
    let mut kept: Vec<Shores> = Vec::new();
    for s in out {
        if kept.len() < ask.most && kept.iter().all(|k| far(k.region.middle, s.region.middle) > 80.0) { kept.push(s); }
    }
    kept
}

/// By which of the kinds of ground an ore would do for, one bit each.
fn mask(ask: &ShoresAsk, ore: OreId) -> u16 { ask.grounds.iter().enumerate().filter(|(_, g)| g.0.contains(&ore)).fold(0, |m, (i, _)| m | 1 << i.min(15)) }

fn look(planet: &Planet, all: &Catalogue, ask: &ShoresAsk, p: usize) -> Seen {
    let sort = match planet.skin.water[p] { Water::Sea => SEA, _ => LAND };
    let farm = if sort == LAND { farm(planet, all, ask, p) as f32 } else { 0.0 };
    Seen { at: v3(planet.net.points[p]), sort, farm, grounds: 0 }
}

/// How good a point is for grain, 0 to 1.
fn farm(planet: &Planet, all: &Catalogue, ask: &ShoresAsk, p: usize) -> f64 {
    if planet.skin.water[p] != Water::Dry || !ask.grain.iter().any(|c| bears(planet, p, &all.crops[*c].limits)) { return 0.0; }
    planet.skin.soil[p] as f64 * (1.0 - maths::ease(0.06, 0.28, slope(planet, p)))
}

/// Writes each bed at the points nearest to its middle.
fn mark(seen: &mut [Seen], places: &[(V3, u16)], radius_km: f64) {
    let near = maths::cos(SQUARE_KM / 2.0 / radius_km);
    seen.par_iter_mut().filter(|s| s.sort == LAND).for_each(|s| s.grounds = places.iter().filter(|(at, _)| dot(*at, s.at) >= near).fold(0, |m, p| m | p.1));
}

impl Squares {
    fn round(at: LatLon, radius_km: f64, seen: &[Seen]) -> Squares {
        let sheet = Sheet::at(at, radius_km);
        let side = 2 * FAR;
        let middle = v3(at.way());
        let reach = FAR as f64 * SQUARE_KM;
        // Nothing farther off than a corner of the largest square is asked for its place on the sheet.
        let near = maths::cos((reach * std::f64::consts::SQRT_2 / radius_km).min(1.5));
        let (mut dry, mut wet) = (vec![0u8; side * side], vec![0u8; side * side]);
        let (mut farm, mut grounds) = (vec![0f32; side * side], vec![0u16; side * side]);
        for s in seen {
            if dot(s.at, middle) < near { continue; }
            let Some((x, y)) = sheet.km(s.at) else { continue };
            let (i, j) = ((x + reach) / SQUARE_KM, (y + reach) / SQUARE_KM);
            if i < 0.0 || j < 0.0 || i >= side as f64 || j >= side as f64 { continue; }
            let c = j as usize * side + i as usize;
            if s.sort == LAND { dry[c] = dry[c].saturating_add(1); } else { wet[c] = wet[c].saturating_add(1); }
            farm[c] += s.farm;
            grounds[c] |= s.grounds;
        }
        let mut land = vec![false; side * side];
        for c in 0..side * side {
            let points = dry[c] as u32 + wet[c] as u32;
            // Between points a square may hold none, and is then what lies beside it.
            land[c] = if points == 0 { c > 0 && land[c - 1] } else { dry[c] > 0 && 2 * dry[c] as u32 >= points };
            farm[c] = if points > 0 { farm[c] / points as f32 } else { 0.0 };
        }
        // Squares of land below and left of each corner.
        let mut sums = vec![0u32; (side + 1) * (side + 1)];
        for y in 0..side {
            for x in 0..side { sums[(y + 1) * (side + 1) + x + 1] = sums[y * (side + 1) + x + 1] + sums[(y + 1) * (side + 1) + x] - sums[y * (side + 1) + x] + land[y * side + x] as u32; }
        }
        Squares { side, land, farm, grounds, sums }
    }

    fn land_in(&self, x: [usize; 2], y: [usize; 2]) -> u32 {
        let at = |x: usize, y: usize| self.sums[y * (self.side + 1) + x];
        at(x[1], y[1]) + at(x[0], y[0]) - at(x[0], y[1]) - at(x[1], y[0])
    }
}

/// The best rectangle round this middle, if any holds two lands.
fn best_window(s: &Squares, radius_km: f64, ask: &ShoresAsk) -> Option<Found> {
    let km2 = SQUARE_KM * SQUARE_KM;
    let mut best: Option<Found> = None;
    let mut room = vec![0u16; s.side * s.side];
    for w in (NEAR..=FAR).step_by(STEP) {
        for h in (NEAR..=FAR).step_by(STEP) {
            if maths::hypot(w as f64, h as f64) * SQUARE_KM > reaches_km(radius_km) { continue; }
            let (x, y) = ([FAR - w, FAR + w], [FAR - h, FAR + h]);
            let land = s.land_in(x, y) as f64 * km2;
            if land < 0.95 * ask.land_km2[0] || land > 1.05 * ask.land_km2[1] { continue; }
            let Some(worth) = two_lands(s, x, y, ask, &mut room) else { continue };
            if best.is_none_or(|b| worth > b.worth) { best = Some(Found { worth, half: [w, h] }); }
        }
    }
    best
}

/// Floods the land of a rectangle and says what it is worth, if it is two lands far enough apart.
fn two_lands(s: &Squares, x: [usize; 2], y: [usize; 2], ask: &ShoresAsk, room: &mut [u16]) -> Option<f64> {
    for j in y[0]..y[1] { room[j * s.side + x[0]..j * s.side + x[1]].fill(0); }
    struct Land { squares: Vec<(i32, i32)>, farm: f64, grounds: u16 }
    let mut lands: Vec<Land> = Vec::new();
    let mut open: Vec<(usize, usize)> = Vec::new();
    for j in y[0]..y[1] {
        for i in x[0]..x[1] {
            if !s.land[j * s.side + i] || room[j * s.side + i] != 0 { continue; }
            let name = (lands.len() + 1).min(u16::MAX as usize) as u16;
            let mut l = Land { squares: Vec::new(), farm: 0.0, grounds: 0 };
            room[j * s.side + i] = name;
            open.push((i, j));
            while let Some((i, j)) = open.pop() {
                let c = j * s.side + i;
                l.squares.push((i as i32, j as i32));
                l.farm += s.farm[c] as f64;
                l.grounds |= s.grounds[c];
                for b in j.max(y[0] + 1) - 1..(j + 2).min(y[1]) {
                    for a in i.max(x[0] + 1) - 1..(i + 2).min(x[1]) {
                        let o = b * s.side + a;
                        if s.land[o] && room[o] == 0 {
                            room[o] = name;
                            open.push((a, b));
                        }
                    }
                }
            }
            lands.push(l);
        }
    }
    if lands.len() < 2 { return None; }
    lands.sort_by(|a, b| b.squares.len().cmp(&a.squares.len()));
    let whole: usize = lands.iter().map(|l| l.squares.len()).sum();
    let (a, b) = (&lands[0], &lands[1]);
    let two = a.squares.len() + b.squares.len();
    if (b.squares.len() as f64) < LEAST_PART * two as f64 || (whole - two) as f64 > OTHERS * whole as f64 { return None; }
    // From square to square, edge to edge.
    let least = (ask.apart_km / SQUARE_KM + 1.0) as i32;
    let edge = |l: &Land| -> Vec<(i32, i32)> { l.squares.iter().copied().filter(|(i, j)| [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(p, q)| { let (i, j) = (i + p, j + q); i >= 0 && j >= 0 && (i as usize) < s.side && (j as usize) < s.side && !s.land[j as usize * s.side + i as usize] })).collect() };
    let (ea, eb) = (edge(a), edge(b));
    if ea.iter().any(|p| eb.iter().any(|q| (p.0 - q.0).pow(2) + (p.1 - q.1).pow(2) < least * least)) { return None; }
    Some(worth([a.farm, b.farm].map(|f| f * SQUARE_KM * SQUARE_KM), [a.grounds, b.grounds], (whole - two) as f64 / whole as f64, ask))
}

/// Both lands should feed people, one of them should have what an industry needs, and it is good if the other has some of it.
fn worth(farm_km2: [f64; 2], grounds: [u16; 2], others: f64, ask: &ShoresAsk) -> f64 {
    let all: f64 = ask.grounds.iter().map(|g| g.1).sum::<f64>().max(1e-9);
    let has = |m: u16| ask.grounds.iter().enumerate().filter(|(i, _)| m & (1 << (*i).min(15)) != 0).map(|(_, g)| g.1).sum::<f64>() / all;
    let (a, b) = (has(grounds[0]), has(grounds[1]));
    maths::sqrt(farm_km2[0] * farm_km2[1]) / 1000.0 * (0.1 + 0.65 * a.max(b) + 0.25 * a.min(b)) * (1.0 - 2.0 * others)
}

/// The same place point by point: how much land, whose, and what lies in it.
fn closely(planet: &Planet, all: &Catalogue, ask: &ShoresAsk, middle: LatLon, [wide_km, tall_km]: [f64; 2]) -> Option<Shores> {
    let radius_km = planet.settings.radius_km;
    let middle = off_the_poles(middle, radius_km, [wide_km, tall_km]);
    let region = rectangle(middle, wide_km, tall_km);
    let sheet = Sheet::at(middle, radius_km);
    if refusal(&region, &sheet).is_some() { return None; }
    let bounds = region.outline.bounds();
    const NONE: u32 = u32::MAX;
    let mut at = vec![NONE; planet.net.len()];
    let mut inside: Vec<(u32, Spot)> = Vec::new();
    for p in 0..planet.net.len() {
        let Some((x, y)) = sheet.km(v3(planet.net.points[p])) else { continue };
        let s = Spot::from_m(x * 1000.0, y * 1000.0);
        if !bounds.holds(s) || !region.outline.holds(s) { continue; }
        at[p] = inside.len() as u32;
        inside.push((p as u32, s));
    }
    let is_sea = |p: u32| planet.skin.water[p as usize] == Water::Sea;
    let area = |p: u32| planet.net.area_km2[p as usize] as f64;
    // One land is all to which one comes from point to point without the sea. A lake is in it, and is no land.
    let mut of = vec![NONE; inside.len()];
    let mut lands: Vec<(f64, Vec<(u32, Spot)>, Vec<Spot>)> = Vec::new();
    for first in 0..inside.len() {
        if of[first] != NONE || is_sea(inside[first].0) { continue; }
        let name = lands.len() as u32;
        of[first] = name;
        let mut list = vec![first];
        let mut k = 0;
        let mut coast = Vec::new();
        while k < list.len() {
            let i = list[k];
            k += 1;
            let mut by_sea = false;
            for o in planet.net.around(inside[i].0 as usize) {
                by_sea |= is_sea(*o);
                let o = at[*o as usize];
                if o != NONE && of[o as usize] == NONE && !is_sea(inside[o as usize].0) {
                    of[o as usize] = name;
                    list.push(o as usize);
                }
            }
            if by_sea { coast.push(inside[i].1); }
        }
        let dry: Vec<(u32, Spot)> = list.into_iter().map(|i| inside[i]).filter(|(p, _)| !matches!(planet.skin.water[*p as usize], Water::Lake(_))).collect();
        lands.push((dry.iter().map(|(p, _)| area(*p)).sum(), dry, coast));
    }
    if lands.len() < 2 { return None; }
    lands.sort_by(|a, b| b.0.total_cmp(&a.0));
    let whole: f64 = lands.iter().map(|l| l.0).sum();
    let two = lands[0].0 + lands[1].0;
    if whole < ask.land_km2[0] || whole > ask.land_km2[1] || lands[1].0 < LEAST_PART * two || whole - two > OTHERS * whole { return None; }
    let apart_km = lands[0].2.par_iter().map(|a| lands[1].2.iter().map(|b| a.far(*b)).fold(f64::INFINITY, f64::min)).reduce(|| f64::INFINITY, f64::min) / 1000.0;
    if apart_km < ask.apart_km || !apart_km.is_finite() { return None; }
    let shore = |(km2, dry, coast): &(f64, Vec<(u32, Spot)>, Vec<Spot>)| -> Shore {
        let edge = |s: &Spot| { let (x, y) = s.m(); (wide_km * 500.0 - x.abs()).min(tall_km * 500.0 - y.abs()) };
        let inland = dry.iter().step_by((dry.len() / 400).max(1)).map(|(p, s)| (coast.iter().map(|c| c.far(*s)).fold(edge(s), f64::min), *p)).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        let mut climates: BTreeMap<Climate, f64> = BTreeMap::new();
        for (p, _) in dry { *climates.entry(climate(&warmth_of(planet, *p as usize), &rain_of(planet, *p as usize))).or_default() += area(*p) / km2; }
        let mut climates: Vec<(Climate, f64)> = climates.into_iter().collect();
        climates.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let round = Bounds::of(&dry.iter().map(|d| d.1).collect::<Vec<_>>());
        let mut beds: BTreeMap<OreId, (Vec<u32>, f64)> = BTreeMap::new();
        for bed in planet.beds.rows().iter().filter(|b| b.top_m as f64 <= PITS_REACH_M.value) {
            let points = under(bed, &sheet, &round, dry);
            if points.is_empty() { continue; }
            let b = beds.entry(bed.ore).or_default();
            b.0.extend(points.iter().map(|p| p.1));
            b.1 += bed.tonnes.iter().sum::<f64>();
        }
        let mut ores: Vec<(OreId, f64, f64)> = beds
            .into_iter()
            .map(|(ore, (mut points, tonnes))| {
                points.sort_unstable();
                points.dedup();
                (ore, points.iter().map(|p| area(*p)).sum::<f64>() / km2, tonnes)
            })
            .collect();
        ores.sort_by(|a, b| all.ores[b.0].key_ground.cmp(&all.ores[a.0].key_ground).then(b.2.total_cmp(&a.2)).then(a.0.cmp(&b.0)));
        let has = ask.grounds.iter().map(|g| ores.iter().any(|o| g.0.contains(&o.0))).collect();
        Shore { at: lat_lon(planet.net.points[inland.map_or(dry[0].0, |i| i.1) as usize]), km2: *km2, farm_km2: dry.iter().map(|(p, _)| farm(planet, all, ask, *p as usize) * area(*p)).sum(), climates, ores, has }
    };
    let mut both = [shore(&lands[0]), shore(&lands[1])];
    let bits = |s: &Shore| s.has.iter().enumerate().fold(0u16, |m, (i, h)| m | (*h as u16) << i.min(15));
    let rich = |s: &Shore| s.has.iter().zip(&ask.grounds).filter(|h| *h.0).map(|h| h.1.1).sum::<f64>();
    let worth = worth([both[0].farm_km2, both[1].farm_km2], [bits(&both[0]), bits(&both[1])], (whole - two) / whole, ask);
    if rich(&both[1]).total_cmp(&rich(&both[0])).then(both[1].farm_km2.total_cmp(&both[0].farm_km2)).is_gt() { both.swap(0, 1); }
    Some(Shores { region, wide_km, tall_km, lands: both, others_km2: whole - two, apart_km, worth })
}
