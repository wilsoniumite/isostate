//! What one gets with a region, said before one starts: how much land, which climates,
//! which grounds, and what will never be made there.

use super::{LAND_MOST_KM2, Sheet, STRETCHES, least_land_km2, pole_km};
use crate::place::{climate, east_north, rain_of, v3, warmth_of};
use crate::{Bed, Climate, Planet, Region, RegionCard, Size, Water};
use base::geo::Bounds;
use base::*;
use facts::{Catalogue, Limits, Travels};
use rayon::prelude::*;
use std::collections::BTreeMap;

base::givens! { pub(crate) GIVENS:
    /// Ground deeper than this is out of reach of any pit; only wells go further.
    PITS_REACH_M = 1500.0, "m", Unchecked, "design page 3, the table of ores";
    /// A crop is named on the card if this share of the land would bear it.
    CROP_SHARE = 0.01, "share of the land", Chosen, "less than a tenth of a usual county";
    /// A month at least this warm lets things grow.
    GROWS_C = 10.0, "°C", Unchecked, "growing season of the temperate crops";
}

/// Goods named for each ground that is missing.
const NAMED: usize = 3;

pub(crate) fn card(planet: &Planet, region: &Region, all: &Catalogue) -> RegionCard {
    let radius_km = planet.settings.radius_km;
    let sheet = Sheet::at(region.middle, radius_km);
    let bounds = region.outline.bounds();
    let refused = refusal(region, &sheet);
    // Every point inside the outline, with its place on the sheet.
    let inside: Vec<(u32, Spot)> = (0..planet.net.len())
        .into_par_iter()
        .filter_map(|p| {
            let (x, y) = sheet.km(v3(planet.net.points[p]))?;
            let at = Spot::from_m(x * 1000.0, y * 1000.0);
            (bounds.holds(at) && region.outline.holds(at)).then_some((p as u32, at))
        })
        .collect();

    let area_of = |p: u32| planet.net.area_km2[p as usize] as f64;
    let is_land = |p: u32| !matches!(planet.skin.water[p as usize], Water::Sea | Water::Lake(_));
    let land: Vec<(u32, Spot)> = inside.iter().copied().filter(|(p, _)| is_land(*p)).collect();
    let all_km2: f64 = inside.iter().map(|(p, _)| area_of(*p)).sum();
    let land_km2: f64 = land.iter().map(|(p, _)| area_of(*p)).sum();
    let (mut highest_m, mut metres) = (0.0f64, 0.0);
    let mut climates: BTreeMap<Climate, f64> = BTreeMap::new();
    for (p, _) in &land {
        let high = planet.skin.height[*p as usize] as f64;
        highest_m = highest_m.max(high);
        metres += high * area_of(*p);
        *climates.entry(climate(&warmth_of(planet, *p as usize), &rain_of(planet, *p as usize))).or_default() += area_of(*p);
    }
    let share = |km2: f64| if land_km2 > 0.0 { km2 / land_km2 } else { 0.0 };
    let mut climates: Vec<(Climate, f64)> = climates.into_iter().map(|(c, km2)| (c, share(km2))).collect();
    climates.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));

    let ores = grounds(planet, &sheet, &land, all, land_km2);
    let area_km2 = region.outline.area_m2() / 1.0e6;
    // The sum of nothing is less than nought by a hair, and would be shown so.
    let land_share = if all_km2 > 0.0 { (land_km2 / all_km2).max(0.0) + 0.0 } else { 0.0 };
    // Told as the card tells it. The points of the net inside the outline come to a thousandth more or less than what is inside it.
    let told = Arg::Number(area_km2 * land_share, Unit::SquareKm);
    let mut warnings = Vec::new();
    // Whoever takes a small one knows that it is small, and is warned when even for that it is little.
    if land_km2 < least_land_km2(Size::Small) {
        warnings.push(Said::new("planet.card.little_land").with(told));
    } else if land_km2 > LAND_MOST_KM2.value {
        warnings.push(Said::new("planet.card.much_land").with(told));
    }
    if refused.is_none() {
        warnings.extend(lacks(all, &ores));
    }
    RegionCard {
        area_km2,
        land_share,
        highest_m,
        mean_m: share(metres),
        climates,
        ores,
        crops: crops(planet, &land, all, land_km2),
        warnings,
        refused,
    }
}

/// Too long for one flat sheet, or round a pole, where no way is north.
pub(super) fn refusal(region: &Region, sheet: &Sheet) -> Option<Said> {
    if region.outline.0.len() < 3 {
        return Some(Said::new("planet.card.refused.no_outline"));
    }
    let middle = Spot::new(0, 0);
    let far_km = region.outline.0.iter().map(|s| middle.far(*s) / 1000.0).fold(0.0, f64::max);
    if sheet.stretch(far_km) > STRETCHES.value + 1e-9 {
        return Some(Said::new("planet.card.refused.too_long").with(Arg::Number(2.0 * sheet.reaches_km(), Unit::Kilometres)));
    }
    let pole = pole_km(sheet) * 1000.0;
    let covers = [Spot::from_m(0.0, pole), Spot::from_m(0.0, -pole)]
        .iter()
        .zip([region.middle.lat >= 0.0, region.middle.lat <= 0.0])
        .any(|(at, there)| there && region.outline.holds(*at));
    covers.then(|| Said::new("planet.card.refused.pole"))
}

/// Each kind of ground and the share of the land that has it in reach, the key ones first
/// and then by how much there is.
fn grounds(planet: &Planet, sheet: &Sheet, land: &[(u32, Spot)], all: &Catalogue, land_km2: f64) -> Vec<(OreId, f64)> {
    let wide = Bounds::of(&land.iter().map(|(_, s)| *s).collect::<Vec<_>>());
    let mut found: Vec<Vec<(OreId, u32)>> = Vec::new();
    planet
        .beds
        .rows()
        .par_iter()
        .map(|bed| if in_reach(bed, all) { under(bed, sheet, &wide, land) } else { Vec::new() })
        .collect_into_vec(&mut found);
    // A place with two beds of one ore over each other counts once.
    let mut places: Vec<(OreId, u32)> = found.into_iter().flatten().collect();
    places.par_sort_unstable();
    places.dedup();
    let mut km2: Table<OreId, f64> = Table::filled(all.ores.len(), 0.0);
    for (ore, p) in places {
        if let Some(sum) = km2.get_mut(ore) {
            *sum += planet.net.area_km2[p as usize] as f64;
        }
    }
    let mut ores: Vec<(OreId, f64)> = km2.iter().filter(|(_, sum)| **sum > 0.0).map(|(ore, sum)| (ore, sum / land_km2.max(1e-9))).collect();
    ores.sort_by(|a, b| {
        let first = |ore: OreId| !all.ores[ore].key_ground;
        first(a.0).cmp(&first(b.0)).then(b.1.total_cmp(&a.1)).then(a.0.cmp(&b.0))
    });
    ores
}

/// Could anybody get at a bed: with a pit, or with a well where what lies there flows, however it was formed?
pub(crate) fn in_reach(bed: &Bed, all: &Catalogue) -> bool {
    let flows = all.ores.get(bed.ore).is_some_and(|o| o.hardness <= 0.0 && matches!(all.goods[o.good].travels, Travels::Tank | Travels::Pipe));
    flows || bed.top_m as f64 <= PITS_REACH_M.value
}

/// The points of land that have a bed under them.
pub(super) fn under(bed: &Bed, sheet: &Sheet, wide: &Bounds, land: &[(u32, Spot)]) -> Vec<(OreId, u32)> {
    let mut edge = Vec::with_capacity(bed.edge.len());
    for w in &bed.edge {
        let Some((x, y)) = sheet.km(v3(*w)) else { return Vec::new() };
        edge.push(Spot::from_m(x * 1000.0, y * 1000.0));
    }
    let edge = Ring(edge);
    let bounds = edge.bounds();
    if edge.0.len() < 3 || !bounds.meets(wide) {
        return Vec::new();
    }
    let mut points: Vec<(OreId, u32)> = land.iter().filter(|(_, at)| bounds.holds(*at) && edge.holds(*at)).map(|(p, _)| (bed.ore, *p)).collect();
    if points.is_empty() {
        // A bed smaller than the space between two points lies under the nearest one.
        let Some((x, y)) = sheet.km(v3(bed.middle)) else { return points };
        let middle = Spot::from_m(x * 1000.0, y * 1000.0);
        let near = land.iter().map(|(p, at)| (at.far(middle), *p)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        if let Some((far, p)) = near {
            if far < 1500.0 {
                points.push((bed.ore, p));
            }
        }
    }
    points
}

/// For every key ground that is missing, the goods that cannot be made without it.
fn lacks(all: &Catalogue, held: &[(OreId, f64)]) -> Vec<Said> {
    let mut has = Table::<OreId, bool>::filled(all.ores.len(), false);
    for (ore, _) in held {
        if let Some(h) = has.get_mut(*ore) {
            *h = true;
        }
    }
    // What the sky denies has a line of its own on the page.
    let here = can_be_made(all, &has, |_| true);
    let mut said = Vec::new();
    for (ore, what) in all.ores.iter().filter(|(id, o)| o.key_ground && !has[*id]) {
        // Another mineral may give the same good: hematite does where magnetite is missing.
        if here[what.good] {
            continue;
        }
        let mut with = has.clone();
        with[ore] = true;
        let then = can_be_made(all, &with, |_| true);
        // Those that people use themselves say more than what is only made into others.
        let mut lost: Vec<GoodId> = then.iter().filter(|(g, can)| **can && !here[*g] && *g != what.good).map(|(g, _)| g).collect();
        lost.sort_by_key(|g| (all.goods[*g].serves.is_empty(), all.goods[*g].common.unwrap_or(i32::MAX), *g));
        let more = lost.len().saturating_sub(NAMED);
        let mut one = Said::new(match lost.len() {
            0 => "planet.card.lacks.0",
            1 => "planet.card.lacks.1",
            2 => "planet.card.lacks.2",
            3 => "planet.card.lacks.3",
            _ => "planet.card.lacks.more",
        })
        .with(Arg::Ore(ore));
        for g in lost.iter().take(NAMED) {
            one = one.with(Arg::Good(*g));
        }
        if more > 0 {
            one = one.with(Arg::Number(more as f64, Unit::Count));
        }
        said.push(one);
    }
    said
}

/// Every good that can be made from these ores by any way there is, whoever comes to know
/// it and whenever. Gone over until nothing new comes. It asks what `matter` asks of a
/// region: a recipe wants its plant raised, its tools replaced and its fire or current
/// too. What herds and woods give is taken for granted, and of the fields whatever grows there.
pub(super) fn can_be_made(all: &Catalogue, ores: &Table<OreId, bool>, grows: impl Fn(CropId) -> bool) -> Table<GoodId, bool> {
    let mut can: Table<GoodId, bool> = Table::filled(all.goods.len(), false);
    for (ore, has) in ores.iter() {
        if *has {
            can[all.ores[ore].good] = true;
        }
    }
    let grown = all.crops.iter().filter(|(c, _)| grows(*c)).flat_map(|(_, c)| c.gives.iter().map(|g| g.0));
    let kept = all.herds.rows().iter().flat_map(|h| h.leaves().chain([h.good]));
    for good in grown.chain(kept).chain(all.good(facts::load::TIMBER)) {
        can[good] = true;
    }
    // A good that no recipe makes is not what is missing here: the facts are.
    for (g, ways) in all.find.made_by.iter() {
        if ways.is_empty() && !all.ores.iter().any(|(_, o)| o.good == g && !o.is_old()) {
            can[g] = true;
        }
    }
    let current: Vec<GoodId> = all.goods.iter().filter(|(_, g)| g.is_current()).map(|(id, _)| id).collect();
    let mut raised: Table<BuildId, bool> = Table::filled(all.builds.len(), false);
    let mut waiting: Vec<RecipeId> = all.recipes.iter().filter(|(_, r)| !r.forbidden).map(|(id, _)| id).collect();
    loop {
        let mut more = false;
        for (id, b) in all.builds.iter() {
            if !raised[id] && b.parts.iter().all(|part| part.ways.iter().any(|w| w.goods.iter().all(|(g, _)| can[*g]))) {
                raised[id] = true;
                more = true;
            }
        }
        waiting.retain(|id| {
            let r = &all.recipes[*id];
            let dug = r.digs.is_none_or(|ore| ores.get(ore).copied().unwrap_or(false));
            let fed = all.begins_with(r).all(|(g, _)| can[*g]);
            let housed = r.plant.is_none_or(|b| raised.get(b).copied().unwrap_or(false));
            let hot = r.heat_mj <= 0.0 || r.fuels.iter().any(|g| can[*g]);
            let wired = r.electric_kwh <= 0.0 || current.iter().any(|g| can[*g]);
            if !(dug && fed && housed && hot && wired) {
                return true;
            }
            for (g, _) in &r.makes {
                can[*g] = true;
            }
            more = true;
            false
        });
        if !more {
            return can;
        }
    }
}

/// The crops that some part of the land would bear.
fn crops(planet: &Planet, land: &[(u32, Spot)], all: &Catalogue, land_km2: f64) -> Vec<CropId> {
    // A sample is enough to tell a hundredth of the land.
    let every = (land.len() / 20_000).max(1);
    let sample: Vec<u32> = land.iter().step_by(every).map(|(p, _)| *p).collect();
    all.crops
        .iter()
        .filter(|(_, crop)| {
            let km2: f64 = sample.iter().filter(|p| bears(planet, **p as usize, &crop.limits)).map(|p| planet.net.area_km2[*p as usize] as f64).sum();
            km2 * every as f64 >= CROP_SHARE.value * land_km2 && land_km2 > 0.0
        })
        .map(|(id, _)| id)
        .collect()
}

/// Is a place within what a plant bears? A pair of noughts in the facts says nothing.
pub(super) fn bears(planet: &Planet, p: usize, limits: &Limits) -> bool {
    let within = |x: f64, pair: [f64; 2]| pair == [0.0, 0.0] || (x >= pair[0] && x <= pair[1]);
    let (warmth, rain) = (warmth_of(planet, p), rain_of(planet, p));
    let coldest = warmth.iter().fold(f64::MAX, |m, c| m.min(*c as f64));
    let warmest = warmth.iter().fold(f64::MIN, |m, c| m.max(*c as f64));
    let warm_months = warmth.iter().filter(|c| **c as f64 >= GROWS_C.value).count() as f64;
    // A month is dry when less rain falls, in millimetres, than twice its warmth
    // (Gaussen). The longest run of them counts, across the turn of the year too.
    let (mut longest, mut run) = (0u32, 0u32);
    for m in 0..24 {
        run = if (rain[m % 12] as f64) < 2.0 * warmth[m % 12] as f64 { run + 1 } else { 0 };
        longest = longest.max(run.min(12));
    }
    let skin = &planet.skin;
    within(coldest, limits.coldest_month_c)
        && within(warmest, limits.warmest_month_c)
        && warm_months >= limits.warm_months
        && within(rain.iter().map(|r| *r as f64).sum(), limits.rain_mm)
        && (limits.driest_months <= 0.0 || longest as f64 <= limits.driest_months)
        && within(skin.wet[p] as f64, limits.wetness)
        && (limits.steepest <= 0.0 || slope(planet, p) <= limits.steepest)
        && skin.soil[p] > 0.05
}

/// How good the soil of a point is under a plough, 0 to 1, whatever sky is over it.
pub(super) fn ploughs(planet: &Planet, p: usize) -> f64 { planet.skin.soil[p] as f64 * (1.0 - maths::ease(0.06, 0.28, slope(planet, p))) }

/// How the ground leans round a point, rise over run: the plane that fits its neighbours.
pub(super) fn slope(planet: &Planet, p: usize) -> f64 {
    let here = v3(planet.net.points[p]);
    let (east, north) = east_north(here);
    let (mut xx, mut xy, mut yy, mut xh, mut yh) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for o in planet.net.around(p) {
        let w = v3(planet.net.points[*o as usize]);
        let metres = planet.settings.radius_km * 1000.0;
        let x = crate::place::dot(w, east) * metres;
        let y = crate::place::dot(w, north) * metres;
        let h = (planet.skin.height[*o as usize] - planet.skin.height[p]) as f64;
        xx += x * x;
        xy += x * y;
        yy += y * y;
        xh += x * h;
        yh += y * h;
    }
    let whole = xx * yy - xy * xy;
    if whole <= 0.0 {
        return 0.0;
    }
    maths::hypot((xh * yy - yh * xy) / whole, (yh * xx - xh * xy) / whole)
}
