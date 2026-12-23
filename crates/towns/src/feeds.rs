//! What a piece of land can feed with what everybody knows in 1750, and what goods cost in
//! hours before anybody has named a price. Both are only needed for the first day.

use crate::given::*;
use base::*;
use facts::{Catalogue, Limits};
use land::{Land, Tract};

/// Million kilocalories that one measure of each good comes to on somebody's table.
pub(crate) fn food_in(all: &Catalogue) -> Vec<f64> {
    let mut food = vec![0.0f64; all.goods.len()];
    let Some(want) = all.want("food") else { return food };
    for (id, g) in all.goods.iter() {
        food[id.index()] = g.serves.iter().filter(|s| s.0 == want).map(|s| s.1).sum();
    }
    // Wheat feeds nobody before it is flour. Whatever a recipe takes most of is worth the
    // food that comes out, less what else went in.
    for _ in 0..3 {
        for (_, r) in all.recipes.iter() {
            if r.forbidden || !r.knows.is_empty() || r.takes.is_empty() { continue; }
            let out: f64 = r.makes.iter().map(|m| food[m.0.index()] * m.1).sum();
            if out <= 0.0 { continue; }
            let weight = |t: &(GoodId, f64)| all.goods[t.0].weight_t * t.1;
            let whole: f64 = r.takes.iter().map(weight).sum();
            let Some(main) = r.takes.iter().max_by(|a, b| weight(a).total_cmp(&weight(b)).then(b.0.cmp(&a.0))) else { continue };
            if main.1 <= 0.0 || weight(main) * 2.0 < whole { continue; }
            let beside: f64 = r.takes.iter().filter(|t| t.0 != main.0).map(|t| food[t.0.index()] * t.1).sum();
            let worth = (out - beside) / main.1;
            let f = &mut food[main.0.index()];
            if worth > *f { *f = worth; }
        }
    }
    food
}

/// Is the sky and the ground of a tract within what a plant bears? A pair of noughts in the
/// facts says nothing.
pub(crate) fn bears(limits: &Limits, t: &Tract) -> bool {
    let within = |x: f64, pair: [f64; 2]| pair == [0.0, 0.0] || (x >= pair[0] && x <= pair[1]);
    let coldest = t.warmth_c.iter().fold(f64::MAX, |m, c| m.min(*c as f64));
    let warmest = t.warmth_c.iter().fold(f64::MIN, |m, c| m.max(*c as f64));
    let warm = t.warmth_c.iter().filter(|c| **c >= 10.0).count() as f64;
    // A month is dry when less rain falls, in millimetres, than twice its warmth (Gaussen).
    let (mut longest, mut run) = (0u32, 0u32);
    for m in 0..24 {
        run = if t.rain_mm[m % 12] < 2.0 * t.warmth_c[m % 12] { run + 1 } else { 0 };
        longest = longest.max(run.min(12));
    }
    let rain: f64 = t.rain_mm.iter().map(|r| *r as f64).sum();
    within(coldest, limits.coldest_month_c)
        && within(warmest, limits.warmest_month_c)
        && warm >= limits.warm_months
        && within(rain, limits.rain_mm)
        && (limits.driest_months <= 0.0 || longest as f64 <= limits.driest_months)
        && within(t.wet as f64, limits.wetness)
        && (limits.steepest <= 0.0 || t.slope as f64 <= limits.steepest)
}

/// Food crops that keep until the next harvest: a country lives on what lies in its barns
/// in March. Each with the food of a hectare of good ground, seed taken off.
pub(crate) fn staples(all: &Catalogue) -> Vec<(CropId, f64)> {
    let food = food_in(all);
    let keeps = |g: GoodId| maths::pow(1.0 - all.goods[g].spoils_a_day.clamp(0.0, 1.0), 300.0) > 0.6;
    all.crops
        .iter()
        .filter(|(_, c)| c.knows.is_empty())
        .filter_map(|(id, c)| {
            let each: f64 = c.gives.iter().filter(|g| keeps(g.0)).map(|g| food[g.0.index()] * g.1).sum();
            let ha = each * (c.yields_t_ha - c.seed).max(0.0);
            (ha > 0.0).then_some((id, ha))
        })
        .collect()
}

/// How many people a tract feeds in an old country, and what its sky alone would let grow
/// on a hectare: million kilocalories, whatever the ground.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Feeds { pub people: f64, pub sky: f64 }

pub(crate) fn feeds(t: &Tract, all: &Catalogue, staples: &[(CropId, f64)]) -> Feeds {
    if t.is_water() { return Feeds::default(); }
    let ground = |id: CropId| bears(&all.crops[id].limits, t);
    let sky = |id: CropId| {
        // The same test with the slope and the wetness left out.
        let l = Limits { wetness: [0.0, 0.0], steepest: 0.0, ..all.crops[id].limits.clone() };
        bears(&l, t)
    };
    let best = |f: &dyn Fn(CropId) -> bool| staples.iter().filter(|s| f(s.0)).map(|s| s.1).fold(0.0, f64::max);
    let (corn, under_sky) = (best(&ground), best(&sky));
    let rain: f64 = t.rain_mm.iter().map(|r| *r as f64).sum();
    let warmest = t.warmth_c.iter().fold(f64::MIN, |m, c| m.max(*c as f64));
    let grass = maths::ease(200.0, 650.0, rain) * maths::ease(3.0, 13.0, warmest) * (1.0 - maths::ease(0.25, 0.6, t.slope as f64));
    let ha = t.area_m2 as f64 / 10_000.0;
    let soil = t.soil as f64;
    let ploughed = PLOUGHED.value * (1.0 - maths::ease(0.06, 0.28, t.slope as f64));
    let from_corn = ha * ploughed * SOWN.value * soil * corn;
    let from_grass = ha * (1.0 - ploughed) * GRASS_FEEDS.value * grass * (0.3 + 0.7 * soil);
    Feeds { people: (from_corn + from_grass) / EATS.value, sky: under_sky + GRASS_FEEDS.value * grass }
}

/// All tracts of a land, by their ids.
pub(crate) fn whole_land(land: &Land, all: &Catalogue) -> Vec<Feeds> {
    use rayon::prelude::*;
    let staples = staples(all);
    land.tracts.rows().par_iter().map(|t| if t.into.is_empty() { feeds(t, all, &staples) } else { Feeds::default() }).collect()
}

/// Hours of work in one measure of each good, everything followed to the ground, by the
/// ways known in a year. Only for choosing among houses where nothing has a price.
pub(crate) fn hours_in(all: &Catalogue, year: i32) -> Vec<f64> {
    let knows = |ideas: &[IdeaId]| ideas.iter().all(|i| all.ideas[*i].year <= year);
    let mut hours = vec![f64::INFINITY; all.goods.len()];
    for (_, c) in all.crops.iter().filter(|(_, c)| knows(&c.knows)) {
        let tonnes: f64 = c.gives.iter().map(|g| g.1).sum::<f64>() * c.yields_t_ha;
        let work: f64 = c.hours.iter().map(|h| h.1).sum();
        for (g, _) in &c.gives {
            if tonnes > 0.0 { hours[g.index()] = hours[g.index()].min(work / tonnes); }
        }
    }
    let known: Vec<RecipeId> = all.recipes.iter().filter(|(_, r)| !r.forbidden && knows(&r.knows) && !r.makes.is_empty()).map(|(id, _)| id).collect();
    // A chain of making is seldom longer than this from the ground to the shelf.
    const STEPS: usize = 14;
    for _ in 0..STEPS {
        let before = hours.clone();
        for id in &known {
            let r = &all.recipes[*id];
            let work: f64 = r.hours.iter().map(|h| h.hours).sum();
            let goods: f64 = r.takes.iter().chain(&r.wears).map(|t| before[t.0.index()] * t.1).sum();
            let fuel = if r.heat_mj > 0.0 && !r.fuels.is_empty() {
                let of = |g: &GoodId| all.goods[*g].burns.filter(|b| b.mj > 0.0).map_or(f64::INFINITY, |b| before[g.index()] / b.mj);
                r.fuels.iter().map(of).fold(f64::INFINITY, f64::min) * r.heat_mj
            } else {
                0.0
            };
            let (main, n) = r.makes[0];
            let each = (work + goods + fuel) / n.max(1e-9);
            let h = &mut hours[main.index()];
            if each < *h { *h = each; }
        }
        if before == hours { break; }
    }
    for (id, g) in all.goods.iter() {
        if !hours[id.index()].is_finite() { hours[id.index()] = PLAIN_HOURS.value * g.weight_t.max(0.001); }
    }
    hours
}
