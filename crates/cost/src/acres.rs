//! What the land round a town would give, and at what cost, where nobody sells it yet.
//!
//! Whoever holds a field does this sum for that very field (`fields`). Here it is done once
//! for the town, on the ground it stands on, so that bread has a cost before the first
//! sack of wheat was ever sold: a hectare's hours, its rent and its harvest.

use crate::given::*;
use crate::sum::{NEVER, Sum};
use crate::town::{HECTARE_M2, Shelf};
use crate::whole::Closing;
use base::*;
use facts::{Crop, FarmWork, FieldWork, GroundKind, Limits};
use land::Tract;

/// A farm with a handful of hands (the second of `packed::SCALES`): a team of horses, and
/// no more machines than it can keep at work.
const FARM: u8 = 1;

pub(crate) fn reap(closing: &mut Closing) {
    let town = closing.town;
    let look = &town.look;
    let facts = town.facts();
    let packed = town.packed;
    let effects = &look.board.effects;
    if packed.farmhand.is_none() {
        return;
    }
    let tract = look.board.towns.get(town.id).and_then(|t| look.land.tract_at(t.middle)).and_then(|t| look.land.tracts.get(t));
    let Some(tract) = tract else { return };
    let grows = look.given(&GROWS_C);
    let (straw, heavy) = (facts.good("straw"), look.given(&HEAVY_T_HA));

    let ground = |hectares: f64| Sum { ground: hectares * HECTARE_M2 * town.rent(GroundKind::Farm), ..Sum::default() };
    // Everything is laid out in spring and comes back after the harvest, or years later.
    let waits = |mut sum: Sum, years: f64| {
        sum.waiting += sum.paid() * town.waiting.rate * years;
        sum
    };

    for crop in facts.crops.rows().iter().filter(|c| town.knows(&c.knows) && bears(tract, &c.limits, grows)) {
        let mut sum = ground(1.0);
        for (work, hours) in &crop.hours {
            sum += hands(closing, on_farm(*work, crop, straw, heavy), *hours);
        }
        let harvest = crop.yields_t_ha * effects.times(Some(town.id), "crop.yield", Some(&crop.name));
        let gives: Vec<(GoodId, f64)> = crop
            .gives
            .iter()
            .enumerate()
            .map(|(n, (good, each))| (*good, harvest * each * if n == 0 { (1.0 - crop.seed).max(0.0) } else { 1.0 }))
            .collect();
        if !gives.is_empty() {
            closing.offer(&gives, true, waits(sum, crop.waits_years + 0.5), None);
        }
    }

    // Of all trees that would stand here, the one that gives most for its ground. A wood of
    // every age is cut a little each year, so nobody waits eighty years for a beam.
    let rough = look.given(&ROUGH);
    let years_m3 = facts
        .plants
        .rows()
        .iter()
        .filter(|p| p.timber_m3_ha > 0.0 && bears(tract, &p.limits, grows))
        .map(|p| p.grown_years.max(1.0) / p.timber_m3_ha)
        .fold(NEVER, f64::min);
    if let Some(timber) = facts.good(facts::load::TIMBER).filter(|_| years_m3.is_finite()) {
        let mut sum = ground(years_m3 * rough / effects.times(Some(town.id), "wood.grows", None).max(0.01));
        sum += hands(closing, FarmWork::Fell, look.given(&FELL));
        closing.offer(&[(timber, 1.0)], true, sum, None);
    }

    for herd in facts.herds.rows().iter().filter(|h| town.knows(&h.knows) && bears(tract, &h.limits, grows)) {
        let eats = herd.eats_t * herd.mouths(herd.reared, look.given(&YOUNG));
        let mut sum = ground(eats * herd.grass / look.given(&PASTURE).max(0.01) * rough);
        let bought = eats * (1.0 - herd.grass);
        if bought > 1e-6 {
            let tonne = packed.fodder.iter().map(|(good, measures)| closing.had(*good).each * measures).fold(NEVER, f64::min);
            sum.goods += bought * tonne;
        }
        sum += hands(closing, FarmWork::Beasts, herd.hours_a_year);
        let better = effects.times(Some(town.id), "herd.gives", Some(&herd.name));
        let mut gives: Vec<(GoodId, f64)> = herd.gives.iter().map(|(g, n)| (*g, n * better)).collect();
        // A heavier beast counts for more than one of 1750.
        let meat = effects.times(Some(town.id), "herd.meat", Some(&herd.name));
        gives.push((herd.good, herd.young_a_year * herd.reared * meat));
        for (good, n) in &herd.calf {
            let n = n * herd.young_a_year * (1.0 - herd.reared) * meat;
            match gives.iter_mut().find(|g| g.0 == *good) {
                Some(g) => g.1 += n,
                None => gives.push((*good, n)),
            }
        }
        closing.offer(&gives, false, waits(sum, herd.grown_years * 0.5), None);

        let beast = closing.had(herd.good);
        if beast.can() && !herd.killed.is_empty() {
            let meat_t: f64 = herd.killed.iter().map(|(g, n)| n * facts.goods[*g].weight_t).sum();
            let mut sum = Sum { goods: beast.each - beast.way, carriage: beast.way, ..Sum::default() };
            sum += hands(closing, FarmWork::Other, look.given(&KILL) * meat_t);
            closing.offer(&herd.killed, false, sum, None);
        }
    }
}

/// So many hours of one part of a farm's work, with the team or the machine that takes its
/// share of that part and of no other.
fn hands(closing: &Closing, work: FarmWork, hours: f64) -> Sum {
    closing.town.packed.on_farm(work).map_or(Sum::default(), |kind| closing.hour(kind, FARM).times(hours))
}

/// Which part of a farm's work something is that a crop asks for. Whatever leaves straw is
/// cut as corn is, what weighs many tonnes is lifted, and the rest is picked. As in `fields`.
fn on_farm(work: FieldWork, crop: &Crop, straw: Option<GoodId>, heavy: f64) -> FarmWork {
    match work {
        FieldWork::Plough => FarmWork::Plough,
        FieldWork::Sow => FarmWork::Sow,
        FieldWork::Weed => FarmWork::Weed,
        FieldWork::Thresh => FarmWork::Thresh,
        FieldWork::Hay => FarmWork::Hay,
        FieldWork::Water => FarmWork::Water,
        FieldWork::Reap if crop.gives.iter().any(|g| Some(g.0) == straw) => FarmWork::Reap,
        FieldWork::Reap if crop.yields_t_ha > heavy && crop.waits_years <= 0.0 => FarmWork::Lift,
        FieldWork::Reap => FarmWork::Pick,
    }
}

/// Is a tract within what a plant or a beast bears? A pair of noughts in the facts says
/// nothing.
fn bears(tract: &Tract, limits: &Limits, grows_c: f64) -> bool {
    let within = |x: f64, pair: [f64; 2]| pair == [0.0, 0.0] || (x >= pair[0] && x <= pair[1]);
    let coldest = tract.warmth_c.iter().fold(f64::MAX, |m, c| m.min(*c as f64));
    let warmest = tract.warmth_c.iter().fold(f64::MIN, |m, c| m.max(*c as f64));
    let warm_months = tract.warmth_c.iter().filter(|c| **c as f64 >= grows_c).count() as f64;
    let rain: f64 = tract.rain_mm.iter().map(|r| *r as f64).sum();
    // A month is dry when less rain falls, in millimetres, than twice its warmth (Gaussen).
    // The longest run of them counts, across the turn of the year too.
    let (mut longest, mut run) = (0u32, 0u32);
    for m in 0..24 {
        run = if (tract.rain_mm[m % 12] as f64) < 2.0 * tract.warmth_c[m % 12] as f64 { run + 1 } else { 0 };
        longest = longest.max(run.min(12));
    }
    within(coldest, limits.coldest_month_c)
        && within(warmest, limits.warmest_month_c)
        && warm_months >= limits.warm_months
        && within(rain, limits.rain_mm)
        && (limits.driest_months <= 0.0 || longest as f64 <= limits.driest_months)
}
