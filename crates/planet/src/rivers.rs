//! The rivers and lakes of today, month by month (design page 4).
//!
//! The valleys are already cut. What is left is to let one ordinary year of rain and snow
//! run through them: snow that waits for spring, ground that soaks and dries, springs that
//! keep a stream alive, sun that drinks from every river it shines on. A lake that gets
//! more than the sun takes runs over at the lowest point of its rim. One that does not
//! shrinks until the two are equal, keeps its salt, and is where its rivers end. A stream
//! too small to reach even that ends in the sand.

use crate::wear::flood::{Drains, NONE, Stretch, flood, part, sea_of};
use crate::wear::INLAND_SEA_KM2;
use crate::work::Work;
use crate::{Lake, Net, Water};
use base::*;
use rayon::prelude::*;
use std::sync::Arc;

base::givens! { pub(crate) GIVENS:
    /// Snow that melts in a month for each degree above freezing.
    SNOW_MELTS_MM = 110.0, "mm a month and °C", Unchecked, "degree-day factors for snow, 3 to 4 mm a day";
    /// Water the ground holds within reach of roots.
    GROUND_HOLDS_MM = 130.0, "mm", Unchecked, "available water of ordinary soils";
    /// Share of rain that never soaks in.
    RUNS_AT_ONCE = 0.12, "share", Unchecked, "storm run-off of small catchments";
    /// Share of the water in springs that comes out within a month.
    SPRINGS_GIVE = 0.35, "share a month", Unchecked, "recession of rivers in dry weather";
    /// Width of a river beside the root of its flow in m³ a second.
    WIDE_M = 5.0, "m", Unchecked, "Leopold and Maddock 1953";
    /// How many times its own width of ground a river waters in dry country: its banks,
    /// its gravel and the trees along it, which all drink from it.
    DRINKERS = 25.0, "ratio", Chosen, "losses of desert rivers along their way";
    /// A hollow shallower than this has silted up since the last ice.
    SILTED_M = 3.0, "m", Chosen, "small lakes turn to bog and meadow within ten thousand years";
    /// Metres a lake rises and falls through the year between its wet and dry months.
    LAKE_SWINGS_M = 0.5, "m", Unchecked, "yearly swing of natural lakes";
}

/// Seconds in a month: millimetres on a square kilometre, a thousand m³ each, become m³ a
/// second.
const TO_FLOW: f64 = 1000.0 / 2_628_000.0;

pub(crate) struct Today {
    pub flow: Vec<f32>,
    pub high_water: Vec<Month>,
    pub lakes: Table<LakeId, Lake>,
}

/// One place through the months of an ordinary year.
#[derive(Clone, Copy, Default)]
struct Months {
    /// What runs off, and what the sun would take from open water beyond the rain on it.
    /// Millimetres.
    runs: [f32; 12],
    drinks: [f32; 12],
}

/// The months of every point of dry land.
struct Year {
    slot: Vec<u32>,
    months: Vec<Months>,
}

impl Year {
    fn over(work: &Work, sea: &[bool]) -> Year {
        let dry: Vec<u32> = (0..sea.len() as u32).filter(|p| !sea[*p as usize]).collect();
        let mut slot = vec![NONE; sea.len()];
        for (i, p) in dry.iter().enumerate() {
            slot[*p as usize] = i as u32;
        }
        let months = dry.par_iter().map(|p| year_of(&work.warmth[*p as usize], &work.rain[*p as usize])).collect();
        Year { slot, months }
    }
    fn at(&self, p: usize) -> &Months {
        &self.months[self.slot[p] as usize]
    }
}

/// What a sunny month draws from wet ground, in millimetres. Close to Thornthwaite's
/// (1948) rule for days of twelve hours.
pub(crate) fn thirst(warm: f64) -> f64 {
    if warm > 0.0 { 2.6 * warm + 0.11 * warm * warm } else { 0.0 }
}

/// Lets four years pass over one place, so that the last begins as it ends.
fn year_of(warmth: &[f32; 12], rain: &[f32; 12]) -> Months {
    let mut out = Months::default();
    let (mut snow, mut ground, mut springs) = (0.0f64, GROUND_HOLDS_MM.value * 0.5, 0.0f64);
    for _ in 0..4 {
        for m in 0..12 {
            let (warm, falls) = (warmth[m] as f64, rain[m] as f64);
            let as_snow = falls * ((2.0 - warm) / 4.0).clamp(0.0, 1.0);
            snow += as_snow;
            let melts = (SNOW_MELTS_MM.value * (warm + 1.0).max(0.0)).min(snow);
            snow -= melts;
            let wet = falls - as_snow + melts;
            let at_once = wet * RUNS_AT_ONCE.value;
            ground += wet - at_once;
            // Dry ground gives its water up less readily.
            let drinks = thirst(warm) * (ground / (GROUND_HOLDS_MM.value * 0.6)).min(1.0);
            ground -= drinks.min(ground);
            let over = (ground - GROUND_HOLDS_MM.value).max(0.0);
            ground -= over;
            springs += over;
            let gives = springs * SPRINGS_GIVE.value;
            springs -= gives;
            out.runs[m] = (at_once + gives) as f32;
            out.drinks[m] = (thirst(warm) * 1.15 - falls) as f32;
        }
        // Snow that no summer melts is ice and moves on: it does not pile up for ever.
        snow = snow.min(3000.0);
    }
    out
}

/// What passes a place in each month, in m³ a second.
type Flow = [f64; 12];

/// A hollow through the year.
#[derive(Clone, Copy, Default)]
struct Pond {
    comes: Flow,
    wants: Flow,
    km2: f64,
}

impl Pond {
    fn is_shut(&self) -> bool {
        self.comes.iter().sum::<f64>() <= self.wants.iter().sum::<f64>()
    }
    /// What runs over the rim. A wide lake gives in dry months what it took in wet ones.
    fn over(&self) -> Flow {
        let (comes, wants) = (self.comes.iter().sum::<f64>(), self.wants.iter().sum::<f64>());
        if comes <= wants {
            return [0.0; 12];
        }
        let mean = (comes - wants) / 12.0;
        // Millions of m³ the lake can hold back, beside what comes in a month.
        let month = (comes / 12.0 * 2.628).max(1e-9);
        let evens = (self.km2 * LAKE_SWINGS_M.value / month).min(1.0);
        let mut out: Flow = std::array::from_fn(|m| maths::lerp((self.comes[m] - self.wants[m]).max(0.0), mean, evens));
        let sum: f64 = out.iter().sum();
        if sum > 0.0 {
            out.iter_mut().for_each(|f| *f *= mean * 12.0 / sum);
        }
        out
    }
}

/// Works out today's rivers and lakes. Silts up shallow hollows, and leaves the ways of
/// water, their order and what stands where in the work.
pub(crate) fn today(work: &mut Work) -> Today {
    let net = Arc::clone(&work.net);
    let n = net.len();
    if n == 0 || work.height.len() != n || work.rain.len() != n || work.warmth.len() != n {
        return Today { flow: vec![0.0; n], high_water: vec![Month(0); n], lakes: Table::new() };
    }
    work.loose_m.resize(n, 0.0);
    let radius_km = work.settings.radius_km;
    let sea = sea_of(&net, &work.height, work.sea_m, INLAND_SEA_KM2.value);
    let year = Year::over(work, &sea);

    // Where water ends: the sea, and as they are found, the lakes the sun keeps shut.
    let mut ends = sea.clone();
    let mut top: Vec<f64> = (0..n).map(|p| if sea[p] { work.sea_m } else { work.height[p] }).collect();
    let mut shut: Vec<(f64, Vec<u32>)> = Vec::new();
    let find = |top: &[f64], ends: &[bool], down: &[u32]| {
        let keeps = (down.len() == n).then_some(down);
        flood(&net, radius_km, top, ends, keeps, |_, _| 1.0)
    };
    let mut drains = find(&top, &ends, &work.down);
    silt_up(work, &net, &mut drains, &mut top);
    let mut round = 0;
    let (flows, ponds) = loop {
        let stretches = drains.stretches();
        let (flows, ponds) = follow(&net, radius_km, &drains, &stretches, &year);
        // A wide dry basin holds smaller ones, which are found only once the sun has kept
        // the wide one from filling. They lie inside each other a few deep and no more.
        round += 1;
        let found = dry_lakes(&net, &drains, &ponds, &year, &top);
        if found.is_empty() || round > 6 {
            break (flows, ponds);
        }
        for (level, points) in found {
            for p in &points {
                ends[*p as usize] = true;
                top[*p as usize] = level;
            }
            shut.push((level, points));
        }
        drains = find(&top, &ends, &work.down);
        silt_up(work, &net, &mut drains, &mut top);
    };

    // Every step up a river is a step up, if only by a centimetre.
    for p in &drains.order {
        let p = *p as usize;
        if drains.level[p] > top[p] {
            continue;
        }
        let d = drains.down[p] as usize;
        let below = if drains.at[d] == NONE { top[d] } else { drains.level[d].max(top[d]) };
        let least = below + 0.01;
        if top[p] < least {
            work.loose_m[p] += least - top[p];
            work.height[p] += least - top[p];
            top[p] = least;
        }
    }

    let mut lakes: Table<LakeId, Lake> = Table::new();
    let mut water: Vec<Water> = sea.iter().map(|s| if *s { Water::Sea } else { Water::Dry }).collect();
    let names: Vec<Option<LakeId>> = drains
        .pools
        .iter()
        .zip(&ponds)
        .map(|(pool, pond)| {
            // A hollow that has silted up covers nothing any more.
            if pond.km2 <= 0.0 {
                return None;
            }
            let salt = pond.is_shut();
            let outlet = (pool.mouth != NONE && !salt).then(|| drains.order[pool.mouth as usize]);
            // The ground at the outlet may just have been raised by a hair.
            let level = outlet.map_or(pool.level, |p| pool.level.max(top[p as usize]));
            Some(lakes.add(Lake { level_m: (level - work.sea_m) as f32, salt, outlet }))
        })
        .collect();
    let mut flow = vec![0f32; n];
    let mut high_water = vec![Month(0); n];
    for (i, p) in drains.order.iter().enumerate() {
        let p = *p as usize;
        if let Some(name) = names.get(drains.pool[i] as usize).copied().flatten() {
            water[p] = Water::Lake(name);
        }
        flow[p] = (flows[i].iter().sum::<f64>() / 12.0) as f32;
        high_water[p] = highest(&flows[i], &work.rain[p]);
    }
    for (level, points) in &shut {
        // One wet point that the sun dries in most months is a stream's end in the sand,
        // and keeps the name of land.
        let area: f64 = points.iter().map(|p| net.area_km2[*p as usize] as f64).sum();
        let deep = points.iter().any(|p| level - work.height[*p as usize] > 0.3);
        if points.len() < 2 && (area < 0.2 || !deep) {
            continue;
        }
        let name = lakes.add(Lake { level_m: (level - work.sea_m) as f32, salt: true, outlet: None });
        for p in points {
            water[*p as usize] = Water::Lake(name);
        }
    }
    if work.ice_m.len() == n {
        for p in 0..n {
            if water[p] == Water::Dry && work.ice_m[p] > 10.0 {
                water[p] = Water::Ice;
            }
        }
    }
    work.flow = flow.iter().map(|f| *f as f64).collect();
    work.water = water;
    work.lakes = lakes.clone();
    work.order = drains.whole_order();
    work.down = drains.down;
    Today { flow, high_water, lakes }
}

/// The month a river stands highest; for a bed that never holds water, the wettest month.
fn highest(flow: &Flow, rain: &[f32; 12]) -> Month {
    let mut best = 0;
    if flow.iter().any(|f| *f > 0.0) {
        for m in 1..12 {
            if flow[m] > flow[best] {
                best = m;
            }
        }
    } else {
        for m in 1..12 {
            if rain[m] > rain[best] {
                best = m;
            }
        }
    }
    Month(best as u8)
}

/// Hollows that are shallow everywhere have become meadows: their floors are raised to the
/// rim, a little higher with each step away from it, and the stream runs through.
fn silt_up(work: &mut Work, net: &Net, drains: &mut Drains, top: &mut [f64]) {
    let mut deepest = vec![0f64; drains.pools.len()];
    let mut km2 = vec![0f64; drains.pools.len()];
    for (i, p) in drains.order.iter().enumerate() {
        if drains.pool[i] != NONE {
            let k = drains.pool[i] as usize;
            deepest[k] = deepest[k].max(drains.level[*p as usize] - top[*p as usize]);
            km2[k] += net.area_km2[*p as usize] as f64;
        }
    }
    for i in 0..drains.order.len() {
        let k = drains.pool[i];
        // A wide sheet of water stays, however shallow it is: waves keep it open.
        if k == NONE || deepest[k as usize] >= SILTED_M.value || km2[k as usize] > 60.0 {
            continue;
        }
        let p = drains.order[i] as usize;
        let to = drains.level[p].max(top[drains.down[p] as usize]) + 0.01;
        work.loose_m[p] += to - top[p];
        work.height[p] += to - top[p];
        top[p] = to;
        drains.level[p] = to;
        drains.pool[i] = NONE;
    }
}

/// Follows the water of all twelve months down every river. Gives the flow at each place
/// of the order and what each hollow gets and loses.
fn follow(net: &Net, radius_km: f64, drains: &Drains, stretches: &[Stretch], year: &Year) -> (Vec<Flow>, Vec<Pond>) {
    let mut flows: Vec<Flow> = vec![[0.0; 12]; drains.order.len()];
    let mut ponds: Vec<Pond> = vec![Pond::default(); drains.pools.len()];
    let mut spills = vec![NONE; drains.order.len()];
    for (k, pool) in drains.pools.iter().enumerate() {
        if pool.mouth != NONE {
            spills[pool.mouth as usize] = k as u32;
        }
    }
    let rivers = part(&mut flows, stretches.iter().map(|s| s.cells.clone()));
    let waters = part(&mut ponds, stretches.iter().map(|s| s.pools.clone()));
    stretches.par_iter().zip(rivers).zip(waters).for_each(|((s, flows), ponds)| {
        let (first, first_pool) = (s.cells.start, s.pools.start);
        for i in s.cells.clone().rev() {
            let p = drains.order[i] as usize;
            let mine = year.at(p);
            let to_flow = net.area_km2[p] as f64 * TO_FLOW;
            let mut flow = flows[i - first];
            if spills[i] != NONE {
                let over = ponds[spills[i] as usize - first_pool].over();
                for m in 0..12 {
                    flow[m] += over[m];
                }
            }
            let next = drains.at[drains.down[p] as usize];
            let pool = drains.pool[i];
            if pool == NONE {
                let far_m = crate::place::far_km(net, radius_km, p, drains.down[p] as usize) * 1000.0;
                for m in 0..12 {
                    flow[m] += mine.runs[m] as f64 * to_flow;
                    // In dry country the sun and the banks drink from the river.
                    if mine.drinks[m] > 0.0 && flow[m] > 0.0 {
                        let strip_km2 = WIDE_M.value * maths::sqrt(flow[m]) * DRINKERS.value * far_m / 1.0e6;
                        flow[m] = (flow[m] - mine.drinks[m] as f64 * strip_km2 * TO_FLOW).max(0.0);
                    }
                }
            } else {
                let pond = &mut ponds[pool as usize - first_pool];
                pond.km2 += net.area_km2[p] as f64;
                for m in 0..12 {
                    pond.wants[m] += mine.drinks[m] as f64 * to_flow;
                }
            }
            flows[i - first] = flow;
            if pool != NONE && (next == NONE || drains.pool[next as usize] != pool) {
                let pond = &mut ponds[pool as usize - first_pool];
                for m in 0..12 {
                    pond.comes[m] += flow[m];
                }
            } else if next != NONE {
                let to = &mut flows[next as usize - first];
                for m in 0..12 {
                    to[m] += flow[m];
                }
            }
        }
    });
    (flows, ponds)
}

/// The hollows whose water the sun takes before they are full, with the level at which
/// the two come out even and the points that are then under water: at the least the
/// deepest one, where the last of the water sinks away.
fn dry_lakes(net: &Net, drains: &Drains, ponds: &[Pond], year: &Year, top: &[f64]) -> Vec<(f64, Vec<u32>)> {
    let mut inside: Vec<(u32, u32)> = drains
        .order
        .iter()
        .enumerate()
        .filter(|(i, _)| drains.pool[*i] != NONE && ponds[drains.pool[*i] as usize].is_shut())
        .map(|(i, p)| (drains.pool[i], *p))
        .collect();
    inside.par_sort_unstable_by(|a, b| {
        let (x, y) = (top[a.1 as usize], top[b.1 as usize]);
        a.0.cmp(&b.0).then(x.total_cmp(&y)).then(a.1.cmp(&b.1))
    });
    inside
        .chunk_by(|a, b| a.0 == b.0)
        .map(|pool| {
            let comes: f64 = ponds[pool[0].0 as usize].comes.iter().sum();
            let mut wants = 0.0;
            let mut under: Vec<u32> = Vec::new();
            for (_, p) in pool {
                let q = *p as usize;
                wants += year.at(q).drinks.iter().map(|d| *d as f64).sum::<f64>() * net.area_km2[q] as f64 * TO_FLOW;
                if !under.is_empty() && wants > comes {
                    break;
                }
                under.push(*p);
            }
            // The water stands a little over the highest ground it covers, by as much as
            // the last of it would fill.
            let highest = top[under[under.len() - 1] as usize];
            let rim = drains.level[under[0] as usize];
            let next = pool.get(under.len()).map_or(rim, |(_, p)| top[*p as usize]);
            let level = maths::lerp(highest, next.min(rim), 0.5);
            // Ground this deep that does not touch the deepest point stays apart, as a
            // hollow of its own, and is found in the next round.
            (level, touching(net, under))
        })
        .collect()
}

/// Of these points, the ones joined to the first through others of them.
fn touching(net: &Net, points: Vec<u32>) -> Vec<u32> {
    let mut sorted = points.clone();
    sorted.sort_unstable();
    let mut taken = vec![false; sorted.len()];
    let mut out = vec![points[0]];
    if let Ok(i) = sorted.binary_search(&points[0]) {
        taken[i] = true;
    }
    let mut i = 0;
    while i < out.len() {
        for o in net.around(out[i] as usize) {
            if let Ok(j) = sorted.binary_search(o) {
                if !taken[j] {
                    taken[j] = true;
                    out.push(*o);
                }
            }
        }
        i += 1;
    }
    out
}
