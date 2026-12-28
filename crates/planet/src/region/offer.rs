//! The region a new game suggests.
//!
//! Some two thousand middles are tried all over the ball, and each region is judged by a
//! sample of its points and by the beds under it. What counts most is what can be made there, because no
//! good ever comes in from outside: how many goods want for something in the ground, and whether there is
//! coal, whose want no list of goods shows. Wood does for nearly everything that coal does, only never
//! for so much of it. Then come soil that feeds many, land enough, a coast and a river, and several climates.
//!
//! Until 28 December 2026 snow and palms in one region counted for more than all the ores together. A
//! region of half the size that was chosen so could make fewer goods than one cut blindly out of the middle
//! of the larger one.

use super::card::{CROP_SHARE, bears, can_be_made, ploughs};
use super::{Sheet, fitting_km, off_the_poles, rectangle, region_at};
use crate::place::{PALMS_ASK_C, SNOW_LIES_C, V3, climate, dot, lat_lon, rain_of, v3, warmth_of};
use crate::{Climate, LatLon, Planet, Region, Size, Water, Way};
use base::*;
use facts::Catalogue;
use rayon::prelude::*;

base::givens! { pub(crate) GIVENS:
    /// Points that a region loses for each good that can never be made there.
    EACH_LACK = 0.3, "points", Chosen, "as much as half a climate: what cannot be made is missing for three hundred years";
    /// What it is worth, in points, to have coal of some kind for a hundred years.
    COAL = 2.0, "points", Chosen, "design page 13: without it coke, gas and most steam wait";
    /// As much coal as that is.
    COAL_LASTS_T = 1.0e8, "t", Chosen, "a million people for a hundred years at a tonne a year each, which Britain burned about 1800";
    /// For soil that feeds many, where it is good and level enough for the plough.
    GOOD_SOIL = 2.0, "points", Chosen, "by hand";
    /// For every climate beyond the first, up to five of them, if all had an equal share.
    EACH_CLIMATE = 0.5, "points", Chosen, "design page 3: many climates";
    /// For snow at one end and palms at the other. At this much seven in ten of the usual regions have both, and for that
    /// they lack one good more than if hardly anything were given for it.
    SNOW_AND_PALMS = 2.0, "points", Chosen, "design page 3: snow and palms both where it can. Twice this until 28 December 2026";
    /// Either is there when so much of the land has it.
    ROOM_FOR_A_TOWN = 0.1, "share of the land", Chosen, "one or two of ten to twenty towns";
    /// For dry country between them, as long as it is not most of the land.
    DRY_COUNTRY = 0.5, "points", Chosen, "by hand";
    /// For a river to carry things.
    A_RIVER = 0.6, "points", Chosen, "by hand";
}

/// Points looked at on the whole ball, and middles tried in the first round.
const SAMPLE: usize = 120_000;
const TRIES: usize = 2_000;
/// Beds deeper than this are nothing to choose a place by: nobody comes to them for a hundred years.
const NEAR_M: f32 = 1000.0;

/// What the judge has to know of one point.
struct Seen {
    at: V3,
    land: bool,
    climate: Climate,
    snow: bool,
    palms: bool,
    river: bool,
    /// How good its soil is where corn or roots grow, and which crops do, a bit for each.
    farm: f32,
    crops: u64,
}

/// And of a bed: where its middle lies, whose ore it is, and how much coal.
struct Lies { at: V3, ore: OreId, coal_t: f64 }

struct Judge<'a> { all: &'a Catalogue, radius_km: f64, size: [f64; 2], seen: Vec<Seen>, beds: Vec<Lies>, every: usize, most_goods: usize }

pub(crate) fn offer(planet: &Planet, all: &Catalogue, size: Size) -> Region {
    let n = planet.net.len();
    let radius_km = planet.settings.radius_km;
    let km = fitting_km(size, radius_km);
    if n == 0 { return rectangle(LatLon { lat: 40.0, lon: 0.0 }, km[0], km[1]); }
    let every = (n / SAMPLE).max(1);
    // What is sown again each year of its own harvest: corn, beans, roots. Where none of it grows there is no farmland.
    let sown = all.crops.iter().filter(|(_, c)| c.gives.first().is_some_and(|g| c.seed_t_ha.iter().any(|s| s.0 == g.0))).fold(0, |m, (c, _)| m | bit(c));
    let judge = Judge {
        all,
        radius_km,
        size: km,
        seen: (0..n / every).into_par_iter().map(|i| look(planet, all, sown, i * every)).collect(),
        beds: planet.beds.iter().filter(|(_, b)| b.top_m < NEAR_M).map(|(_, b)| Lies { at: v3(b.middle), ore: b.ore, coal_t: if is_coal(all, b.ore) { b.tonnes.iter().sum() } else { 0.0 } }).collect(),
        every,
        most_goods: goods_from(all, &Table::filled(all.ores.len(), true), !0),
    };

    // Middles strewn evenly: a spiral that turns by the golden angle.
    let golden = maths::PI * (3.0 - maths::sqrt(5.0));
    let first: Vec<(f64, LatLon)> = (0..TRIES)
        .into_par_iter()
        .map(|i| {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / TRIES as f64;
            let r = maths::sqrt(1.0 - z * z);
            let turn = golden * i as f64;
            let at = lat_lon(Way([(r * maths::cos(turn)) as f32, (r * maths::sin(turn)) as f32, z as f32]));
            let at = off_the_poles(at, radius_km, km);
            (judge.worth(at), at)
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
            let mut step = km[0] / 6.0;
            while step > 4.0 {
                let sheet = Sheet::at(at, radius_km);
                let mut better = None;
                for (x, y) in [(step, 0.0), (0.0, step), (-step, 0.0), (0.0, -step)] {
                    let to = off_the_poles(lat_lon(sheet.way(x, y)), radius_km, km);
                    let w = judge.worth(to);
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
    // On a planet that is nearly all sea a region of this size holds too little; there it grows as it
    // does under a click.
    region_at(planet, best.map_or(LatLon { lat: 40.0, lon: 0.0 }, |b| b.2), size)
}

/// Coal is what is dug for its carbon and named first on the card; peat and graphite are not.
fn is_coal(all: &Catalogue, ore: OreId) -> bool { all.ores.get(ore).is_some_and(|o| o.key_ground && o.wanted_for.as_deref() == Some("C")) }

/// A bit for each crop. There are some forty; more than sixty-four would share the last.
fn bit(crop: CropId) -> u64 { 1 << crop.index().min(63) }

/// How many goods can be made of these ores and crops.
fn goods_from(all: &Catalogue, ores: &Table<OreId, bool>, crops: u64) -> usize { can_be_made(all, ores, |c| crops & bit(c) != 0).iter().filter(|g| *g.1).count() }

fn look(planet: &Planet, all: &Catalogue, sown: u64, p: usize) -> Seen {
    let skin = &planet.skin;
    let land = !matches!(skin.water[p], Water::Sea | Water::Lake(_));
    let (warmth, rain) = (warmth_of(planet, p), rain_of(planet, p));
    let coldest = warmth.iter().fold(f64::MAX, |m, c| m.min(*c as f64));
    let climate = climate(&warmth, &rain);
    let crops = if land { all.crops.iter().filter(|(_, c)| bears(planet, p, &c.limits)).fold(0, |m, (c, _)| m | bit(c)) } else { 0 };
    Seen {
        at: v3(planet.net.points[p]),
        land,
        climate,
        // Snow that comes and goes, on ground where people can live.
        snow: land && coldest < SNOW_LIES_C.value && climate != Climate::Ice,
        palms: land && coldest >= PALMS_ASK_C.value - 2.0,
        river: land && skin.flow[p] > 100.0,
        farm: if crops & sown != 0 { ploughs(planet, p) as f32 } else { 0.0 },
        crops,
    }
}

impl Judge<'_> {
    /// How good a region round a middle would be, in points, up to some ten.
    fn worth(&self, middle: LatLon) -> f64 {
        let sheet = Sheet::at(middle, self.radius_km);
        // Most of the ball is farther off than a corner, and need not be laid on the sheet.
        let near = sheet.near(maths::hypot(self.size[0], self.size[1]) / 2.0);
        let inside = |w: V3| dot(w, sheet.middle) >= near && sheet.km(w).is_some_and(|(x, y)| x.abs() * 2.0 <= self.size[0] && y.abs() * 2.0 <= self.size[1]);
        let (mut climates, mut crops) = ([0u32; 11], [0u32; 64]);
        let (mut points, mut land, mut snow, mut palms, mut rivers, mut farm) = (0u32, 0u32, 0u32, 0u32, 0u32, 0.0f64);
        for s in &self.seen {
            if !inside(s.at) { continue; }
            points += 1;
            if s.land {
                land += 1;
                climates[s.climate as usize] += 1;
                snow += s.snow as u32;
                palms += s.palms as u32;
                rivers += s.river as u32;
                farm += s.farm as f64;
                let mut left = s.crops;
                while left != 0 {
                    crops[left.trailing_zeros() as usize] += 1;
                    left &= left - 1;
                }
            }
        }
        if points == 0 || land == 0 { return 0.0; }
        let share = |of: u32| of as f64 / land as f64;
        let enough = |x: f64, of: f64| (x / of).clamp(0.0, 1.0);
        let land_share = land as f64 / points as f64;

        let (mut held, mut coal_t) = (Table::<OreId, bool>::filled(self.all.ores.len(), false), 0.0);
        for bed in &self.beds {
            if !inside(bed.at) { continue; }
            held[bed.ore] = true;
            coal_t += bed.coal_t;
        }
        let grows = crops.iter().enumerate().filter(|(_, n)| **n > 0 && **n as f64 >= CROP_SHARE.value * land as f64).fold(0u64, |m, (i, _)| m | 1 << i);
        let lacks = self.most_goods - goods_from(self.all, &held, grows);

        // As the ecologists count: how many climates there would be if all had an equal share.
        let mixed: f64 = climates.iter().filter(|c| **c > 0).map(|c| share(*c)).map(|s| -s * maths::ln(s)).sum();
        let many = maths::exp(mixed);
        let both = maths::sqrt(enough(share(snow), ROOM_FOR_A_TOWN.value) * enough(share(palms), ROOM_FOR_A_TOWN.value));
        let dry = [Climate::Steppe, Climate::ColdDesert, Climate::HotDesert, Climate::DrySummer].iter().map(|c| share(climates[*c as usize])).sum::<f64>();
        let good = 10.0 - EACH_LACK.value * lacks as f64
            + COAL.value * maths::sqrt(enough(coal_t, COAL_LASTS_T.value))
            + GOOD_SOIL.value * enough(farm / points as f64, 0.25)
            + EACH_CLIMATE.value * (many - 1.0).min(5.0)
            + SNOW_AND_PALMS.value * both
            + DRY_COUNTRY.value * enough(dry, 0.12) * (1.0 - enough(dry - 0.5, 0.4))
            + A_RIVER.value * enough(rivers as f64 * self.every as f64, 120.0);
        // A coast is worth having, but not at the price of the land.
        let settled = enough(land_share, 0.6) * if land_share > 0.95 { 0.85 } else { 1.0 };
        // Under ice nobody lives.
        good.max(0.0) * settled * (1.0 - share(climates[Climate::Ice as usize]))
    }
}
