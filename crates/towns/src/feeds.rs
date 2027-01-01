//! What a piece of land can feed with what everybody knows in some year, and what goods cost in
//! hours before anybody has named a price. Both are only needed for the first day.

use crate::given::*;
use base::*;
use facts::Catalogue;
use land::{Land, Sky, Tract};

/// Food crops that keep until the next harvest: a country lives on what lies in its barns
/// in March, and on what a kitchen can make of it. Each with the food of a hectare of good ground, seed taken off.
pub(crate) fn staples(all: &Catalogue, year: &Harvest) -> Vec<(CropId, f64)> {
    let food = cost::eaten_at_home(all);
    let keeps = |g: GoodId| maths::pow(1.0 - all.goods[g].spoils_a_day.clamp(0.0, 1.0), 300.0) > 0.6;
    all.crops
        .iter()
        .filter(|(id, _)| year.crops[*id].is_some())
        .filter_map(|(id, c)| {
            let ha: f64 = c.leaves(c.yields_t_ha * year.crops[id].unwrap_or(0.0)).iter().filter(|g| keeps(g.0)).map(|g| food[g.0.index()] * g.1).sum();
            (ha > 0.0).then_some((id, ha))
        })
        .collect()
}

/// What farmers know in a year, beside those of the first year of the calendar.
#[derive(Clone, Debug, PartialEq)]
pub struct Harvest {
    /// How many times what the facts say a hectare bears of each crop; None for one that nobody
    /// knows.
    pub crops: Table<CropId, Option<f64>>,
    /// How much of the land that had to rest still has to, and how many times as much a beast gives.
    pub rests: f64,
    pub gives: f64,
}

impl Harvest {
    /// As the calendar begins.
    pub fn of_old(all: &Catalogue) -> Harvest { Harvest { crops: Table::from_vec(all.crops.rows().iter().map(|c| c.knows.is_empty().then_some(1.0)).collect()), rests: 1.0, gives: 1.0 } }
}

/// How many people a tract feeds in an old country, and what its sky alone would let grow
/// on a hectare: million kilocalories, whatever the ground.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Feeds { pub people: f64, pub sky: f64 }

pub(crate) fn feeds(t: &Tract, all: &Catalogue, staples: &[(CropId, f64)], year: &Harvest) -> Feeds {
    if t.is_water() { return Feeds::default(); }
    // As the farmers will find it: near its edge a crop thins out, and does not end at a line.
    let sky = Sky::over(t);
    let (mut corn, mut under_sky) = (0.0f64, 0.0f64);
    for (id, ha) in staples {
        let limits = &all.crops[*id].limits;
        let grows = ha * land::climate_fit(limits, &sky);
        under_sky = under_sky.max(grows);
        corn = corn.max(grows * land::wet_fit(limits, t.wet as f64) * land::steep_fit(limits, t.slope as f64));
    }
    let grass = maths::ease(200.0, 650.0, sky.rain_mm) * maths::ease(3.0, 13.0, sky.warmest) * (1.0 - maths::ease(0.25, 0.6, t.slope as f64));
    let ha = t.area_m2 as f64 / 10_000.0;
    let soil = t.soil as f64;
    let ploughed = PLOUGHED.value * (1.0 - maths::ease(0.06, 0.28, t.slope as f64));
    let from_corn = ha * ploughed * (1.0 - (1.0 - SOWN.value) * year.rests) * soil * corn;
    let from_grass = ha * (1.0 - ploughed) * GRASS_FEEDS.value * year.gives * grass * (0.3 + 0.7 * soil);
    Feeds { people: (from_corn + from_grass) / cost::EATS.value, sky: under_sky + GRASS_FEEDS.value * grass }
}

/// All tracts of a land, by their ids.
pub(crate) fn whole_land(land: &Land, all: &Catalogue, year: &Harvest) -> Vec<Feeds> {
    use rayon::prelude::*;
    let staples = staples(all, year);
    land.tracts.rows().par_iter().map(|t| if t.into.is_empty() { feeds(t, all, &staples, year) } else { Feeds::default() }).collect()
}

/// Hours of work in one measure of each good, everything followed to the ground, by the
/// ways that somebody knows: for choosing among houses where nothing has a price, and for what a cart
/// takes ([`crate::carting`]).
pub(crate) fn hours_in(all: &Catalogue, knew: &dyn Fn(IdeaId) -> bool) -> Vec<f64> {
    let knows = |ideas: &[IdeaId]| ideas.iter().all(|i| knew(*i));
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
            // Not the hammer: everything is made with one, so nothing would have a cost here before tools have, and half of the steps were gone by then.
            let goods: f64 = all.begins_with(r).map(|t| before[t.0.index()] * t.1).sum();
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
