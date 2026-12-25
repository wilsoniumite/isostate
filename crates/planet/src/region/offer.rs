//! The region a new game suggests.
//!
//! Some two thousand middles are tried all over the ball, and each region is judged by a
//! sample of its points. What counts is what page 3 asks for: snow at one end and palms
//! at the other with dry country between, many climates, the grounds that most goods
//! need, enough land and a coast, level ground to farm and a river to carry things.
//!
//! Page 3 warns that of eight planets made on 20 December every region offered was warm.
//! Why is not written down. Our guess is that climates were added up, and then three warm
//! ones weigh as much as a cold and a warm one. Here snow and palms are multiplied, so a
//! region without one of them gets nothing for the other.

use super::{Sheet, off_the_poles, rectangle, region_at, usual_km};
use crate::place::{PALMS_ASK_C, SNOW_LIES_C, climate, lat_lon, rain_of, v3, warmth_of};
use crate::{Climate, LatLon, Planet, Region, Water, Way};
use base::*;
use facts::Catalogue;
use rayon::prelude::*;

base::givens! { pub(crate) GIVENS:
    /// What a region is worth, in points, for having snow at one end and palms at the other.
    SNOW_AND_PALMS = 4.0, "points", Chosen, "design page 3: snow and palms both where it can";
    /// For every climate beyond the first, up to five of them, if all had an equal share.
    EACH_CLIMATE = 0.5, "points", Chosen, "design page 3: many climates";
    /// For dry country between them, as long as it is not most of the land.
    DRY_COUNTRY = 0.7, "points", Chosen, "by hand";
    /// For having all the grounds that most goods need.
    KEY_GROUNDS = 2.5, "points", Chosen, "design page 3: the main ores";
    /// For level ground to farm.
    LEVEL_GROUND = 1.0, "points", Chosen, "by hand";
    /// For a river to carry things.
    A_RIVER = 0.6, "points", Chosen, "by hand";
}

/// Points looked at on the whole ball, and middles tried in the first round.
const SAMPLE: usize = 120_000;
const TRIES: usize = 2_000;

/// What the judge has to know of one point.
struct Seen {
    at: [f64; 3],
    land: bool,
    climate: Climate,
    snow: bool,
    palms: bool,
    level: bool,
    river: bool,
}

pub(crate) fn offer(planet: &Planet, all: &Catalogue) -> Region {
    let n = planet.net.len();
    let radius_km = planet.settings.radius_km;
    let usual = usual_km(radius_km);
    if n == 0 {
        return rectangle(LatLon { lat: 40.0, lon: 0.0 }, usual[0], usual[1]);
    }
    let every = (n / SAMPLE).max(1);
    let seen: Vec<Seen> = (0..n / every).into_par_iter().map(|i| look(planet, i * every)).collect();
    // The grounds most goods need, each by the middles of its beds within reach of a pit.
    let mut key: Vec<(OreId, Vec<[f64; 3]>)> = all.ores.iter().filter(|(_, o)| o.key_ground).map(|(id, _)| (id, Vec::new())).collect();
    for (_, bed) in planet.beds.iter() {
        if let Some((_, places)) = key.iter_mut().find(|(ore, _)| *ore == bed.ore) {
            if bed.top_m < 1000.0 {
                places.push(v3(bed.middle));
            }
        }
    }
    let judge = |middle: LatLon| worth(middle, radius_km, &seen, &key, every);

    // Middles strewn evenly: a spiral that turns by the golden angle.
    let golden = maths::PI * (3.0 - maths::sqrt(5.0));
    let first: Vec<(f64, LatLon)> = (0..TRIES)
        .into_par_iter()
        .map(|i| {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / TRIES as f64;
            let r = maths::sqrt(1.0 - z * z);
            let turn = golden * i as f64;
            let at = lat_lon(Way([(r * maths::cos(turn)) as f32, (r * maths::sin(turn)) as f32, z as f32]));
            let at = off_the_poles(at, radius_km, usual);
            (judge(at), at)
        })
        .collect();
    let mut order: Vec<usize> = (0..first.len()).collect();
    order.sort_by(|a, b| first[*b].0.total_cmp(&first[*a].0).then(a.cmp(b)));

    // The best few are pushed about in ever smaller steps for as long as they get better.
    let best = order
        .par_iter()
        .take(12)
        .map(|i| {
            let (mut worth, mut at) = first[*i];
            let mut step = 40.0;
            while step > 4.0 {
                let sheet = Sheet::at(at, radius_km);
                let mut better = None;
                for (x, y) in [(step, 0.0), (0.0, step), (-step, 0.0), (0.0, -step)] {
                    let to = off_the_poles(lat_lon(sheet.way(x, y)), radius_km, usual);
                    let w = judge(to);
                    if w > worth + 1e-9 {
                        worth = w;
                        better = Some(to);
                    }
                }
                match better {
                    Some(to) => at = to,
                    None => step /= 2.0,
                }
            }
            (worth, *i, at)
        })
        .collect::<Vec<_>>()
        .into_iter()
        .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    match best {
        // On a planet that is nearly all sea the usual size holds too little; there the
        // region grows as it does under a click.
        Some((_, _, at)) => region_at(planet, at),
        None => region_at(planet, LatLon { lat: 40.0, lon: 0.0 }),
    }
}

fn look(planet: &Planet, p: usize) -> Seen {
    let skin = &planet.skin;
    let land = !matches!(skin.water[p], Water::Sea | Water::Lake(_));
    let (warmth, rain) = (warmth_of(planet, p), rain_of(planet, p));
    let coldest = warmth.iter().fold(f64::MAX, |m, c| m.min(*c as f64));
    let around = planet.net.around(p);
    let steepest = around
        .iter()
        .map(|o| {
            let far = crate::place::far_km(&planet.net, planet.settings.radius_km, p, *o as usize) * 1000.0;
            (skin.height[*o as usize].max(0.0) - skin.height[p].max(0.0)).abs() as f64 / far
        })
        .fold(0.0, f64::max);
    let climate = climate(&warmth, &rain);
    Seen {
        at: v3(planet.net.points[p]),
        land,
        climate,
        // Snow that comes and goes, on ground where people can live.
        snow: land && coldest < SNOW_LIES_C.value && climate != Climate::Ice,
        palms: land && coldest >= PALMS_ASK_C.value - 2.0,
        level: land && steepest < 0.03,
        river: land && skin.flow[p] > 100.0,
    }
}

/// How good a region of the usual size round a middle would be, up to a little over 10.
fn worth(middle: LatLon, radius_km: f64, seen: &[Seen], key: &[(OreId, Vec<[f64; 3]>)], every: usize) -> f64 {
    let sheet = Sheet::at(middle, radius_km);
    let usual = usual_km(radius_km);
    let inside = |w: [f64; 3]| sheet.km(w).is_some_and(|(x, y)| x.abs() * 2.0 <= usual[0] && y.abs() * 2.0 <= usual[1]);
    let mut climates = [0u32; 11];
    let (mut points, mut land, mut snow, mut palms, mut level, mut rivers) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    for s in seen {
        if !inside(s.at) {
            continue;
        }
        points += 1;
        if s.land {
            land += 1;
            climates[s.climate as usize] += 1;
            snow += s.snow as u32;
            palms += s.palms as u32;
            level += s.level as u32;
            rivers += s.river as u32;
        }
    }
    if points == 0 || land == 0 {
        return 0.0;
    }
    let share = |of: u32| of as f64 / land as f64;
    let enough = |x: f64, of: f64| (x / of).clamp(0.0, 1.0);
    let land_share = land as f64 / points as f64;

    // As the ecologists count: how many climates there would be if all had an equal share.
    let mixed: f64 = climates.iter().filter(|c| **c > 0).map(|c| share(*c)).map(|s| -s * maths::ln(s)).sum();
    let many = maths::exp(mixed);
    let both = maths::sqrt(enough(share(snow), 0.15) * enough(share(palms), 0.15));
    let dry = [Climate::Steppe, Climate::ColdDesert, Climate::HotDesert, Climate::DrySummer].iter().map(|c| share(climates[*c as usize])).sum::<f64>();
    let held = key.iter().filter(|(_, places)| places.iter().any(|w| inside(*w))).count();
    let grounds = if key.is_empty() { 1.0 } else { held as f64 / key.len() as f64 };
    // A coast is worth having, but not at the price of the land.
    let settled = enough(land_share, 0.6) * if land_share > 0.95 { 0.85 } else { 1.0 };
    let carried = enough(rivers as f64 * every as f64, 120.0);
    let good = SNOW_AND_PALMS.value * both
        + EACH_CLIMATE.value * (many - 1.0).min(5.0)
        + DRY_COUNTRY.value * enough(dry, 0.12) * (1.0 - enough(dry - 0.5, 0.4))
        + KEY_GROUNDS.value * grounds
        + LEVEL_GROUND.value * enough(share(level), 0.35)
        + A_RIVER.value * carried;
    // Under ice nobody lives.
    good * settled * (1.0 - share(climates[Climate::Ice as usize]))
}
