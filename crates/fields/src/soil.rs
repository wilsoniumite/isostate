//! Plant food in the ground (design page 5, "Soil").
//!
//! Three things are counted: nitrogen, phosphorus and potassium, in kilograms a hectare
//! that roots can reach. The ground gives a little back every day out of its rock and out of
//! the air, rain washes a little away, and every harvest takes what it holds. So ground that
//! is cropped hard sinks to what it can give back by itself, which is about half a ton of
//! corn a hectare, and ground that rests fills up again. Nobody has to be told to leave a
//! third of it fallow.
//!
//! Dung is a savings bank and not a wage. A third of its nitrogen feeds the next crop; the rest goes
//! into the mould of the field, and the mould gives back a little of it each year. Of what either sets
//! free more than half is gone with the rain before a root has it. So a field that is dunged better
//! bears hardly more next year and a great deal more in thirty, and one that is not dunged any more
//! lives on what was done for it by the last generation. At Rothamsted two plots have the same 35 t a
//! year: the one that has had it since 1852 bears a third more than the one that has had it since 2001.
//! What clover leaves in its roots is not of that kind: it rots in a summer, and feeds the corn that
//! comes after it.
//!
//! What a crop bears follows the law of the minimum (Sprengel, Liebig): it is held back by
//! whatever is shortest.

use crate::given::*;
use crate::lay::*;
use crate::plot::*;
use base::*;
use board::Look;

/// Numbers used many thousand times a day, read once.
#[derive(Clone, Copy, Debug)]
pub struct SoilRules {
    pub reach: f64,
    pub fed: f64,
    pub back: [f64; 3],
    pub lost: [f64; 3],
    pub sour: f64,
    /// How wet drained and watered ground is, and the slope that is felt on a terrace.
    pub drained_wet: f64,
    pub watered_wet: f64,
    pub stepped_slope: f64,
    /// What weeds, and the same crop again, take off a harvest.
    pub weeds: f64,
    pub again: f64,
    pub rest: f64,
    pub fouls_years: f64,
    /// The part of dung's nitrogen that comes free at once, the part of the mould that does in a year,
    /// and the part of either that no root ever gets.
    pub quick: f64,
    pub frees: f64,
    pub gone: f64,
}

impl SoilRules {
    pub fn of(given: &Givens) -> Self {
        Self {
            reach: given.get(&ROOTS_REACH),
            fed: given.get(&FED),
            back: [given.get(&BACK_N), given.get(&BACK_P), given.get(&BACK_K)],
            lost: [given.get(&LOST_N), given.get(&LOST_P), given.get(&LOST_K)],
            sour: given.get(&SOUR_COSTS),
            drained_wet: given.get(&DRAINED_WET),
            watered_wet: given.get(&WATERED_WET),
            stepped_slope: given.get(&STEPPED_SLOPE),
            weeds: given.get(&WEEDS_COST),
            again: given.get(&SAME_AGAIN),
            rest: given.get(&REST_SHARE),
            fouls_years: given.get(&FOULS_YEARS),
            quick: given.get(&DUNG_QUICK),
            frees: given.get(&MOULD_FREES),
            gone: given.get(&FREED_LOST),
        }
    }
}

/// The part of the ploughland that has to lie bare for a year, where so much of it bears corn and so
/// much something that is hoed or that shades the ground. Corn after corn fills with weeds, and that
/// and nothing else is what a fallow is for: what it puts into the ground is little in a wet country.
/// `helps` is what ideas have made of it.
pub fn lies_fallow(r: &SoilRules, helps: f64, rests: f64, sown: f64) -> f64 { (r.rest * helps * (1.0 - rests / sown.max(1e-9)) - rests * 0.5).max(0.0) }

/// So many years pass over ploughland of which this share is sown, `rests` of it with what cleans it.
pub fn weeds(r: &SoilRules, helps: f64, soil: &mut Soil, rests: f64, sown: f64, years: f64) {
    let needs = lies_fallow(r, helps, rests, sown);
    let has = (1.0 - sown).max(0.0) * soil.stirred as f64;
    let aims = if needs > 0.01 { (1.0 - has / needs).clamp(0.0, 1.0) } else { 0.0 };
    soil.foul += ((aims - soil.foul as f64) * (years / r.fouls_years.max(0.1)).min(1.0)) as f32;
}

/// Dung with so many kilograms a hectare of each food comes onto a field.
pub fn dungs(r: &SoilRules, soil: &mut Soil, kg: [f64; 3]) {
    soil.food[0] += (kg[0] * r.quick * (1.0 - r.gone)) as f32;
    soil.mould += (kg[0] * (1.0 - r.quick)) as f32;
    for j in 1..3 { soil.food[j] += kg[j] as f32; }
}
/// The mould gives back so many years' worth of itself.
pub fn frees(r: &SoilRules, soil: &mut Soil, years: f64) {
    let free = soil.mould as f64 * r.frees * years;
    soil.mould -= free as f32;
    soil.food[0] += (free * (1.0 - r.gone)) as f32;
}
/// What a kilogram of the nitrogen in dung is worth to somebody who waits like this, beside one
/// that roots can reach today: a part of it at once, and the rest over a lifetime.
pub fn dung_counts(r: &SoilRules, patience: f64) -> f64 { (1.0 - r.gone) * (r.quick + (1.0 - r.quick) * r.frees / (r.frees + patience).max(1e-6)) }

/// How well fed a crop is that would take `need` kilograms a hectare at its best: the share
/// of its best it reaches, and what one kilogram more of each would add to that share.
pub fn feeds(rules: &SoilRules, pool: [f64; 3], need: [f64; 3]) -> (f64, [f64; 3]) {
    // A smooth way of taking the least of three numbers and 1.
    let mut sum = 1.0;
    let mut x = [f64::INFINITY; 3];
    for j in 0..3 {
        if need[j] <= 1e-6 { continue; }
        x[j] = (pool[j].max(0.1) * rules.reach / need[j]).max(1e-3);
        let two = x[j] * x[j];
        sum += 1.0 / (two * two);
    }
    let fed = 1.0 / maths::sqrt(maths::sqrt(sum));
    let mut more = [0.0; 3];
    for j in 0..3 {
        if !x[j].is_finite() { continue; }
        let two = fed * fed;
        // The slope of the line above, by the chain rule.
        more[j] = two * two * fed / (x[j] * x[j] * x[j] * x[j] * x[j]) * rules.reach / need[j];
    }
    (fed, more)
}

/// Kilograms of nitrogen, phosphorus and potassium in a tonne of farmyard dung.
pub fn dung(look: &Look) -> [f64; 3] { [look.given(&DUNG_N), look.given(&DUNG_P), look.given(&DUNG_K)] }

/// All that is spread on fields. What a sack does to a field is what the facts say is in it (`plant_food`), and nothing else: while
/// all sacks were one good with a little of everything, 80 kg of nitrogen came out of a tonne of ground rock, and no field was ever
/// short of what nobody could make.
pub fn dressings(look: &Look) -> Vec<DressingLay> {
    let all = look.facts;
    let one = |key: &str, does, holds: [f64; 3]| all.good(key).map(|good| DressingLay { good, does, holds: holds.map(|x| x as f32) });
    let sacks = all.goods.iter().filter_map(|(good, g)| {
        let f = g.plant_food?;
        let a_tonne = g.weight_t.max(1e-6);
        Some(DressingLay { good, does: Dresses::Feeds, holds: [f.nitrogen, f.phosphorus, f.potassium].map(|x| (x / a_tonne) as f32) })
    });
    one("lime", Dresses::Sweetens, [0.0; 3]).into_iter().chain(one("manure", Dresses::Dungs, dung(look))).chain(sacks).collect()
}

/// What a hectare of a tract would bear of a crop in a usual year, well tended, sown on
/// ground it has not just stood on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bears {
    /// Tonnes of the main good, seed not taken off.
    pub tonnes: f64,
    /// What one kilogram more of each food in the ground would add, in tonnes.
    pub more: [f64; 3],
}

/// How well a tract's ground suits something, with its drains, ditches and terraces.
pub fn ground_fit(rules: &SoilRules, p: &Place, l: &facts::Limits, fits: [u8; 2], [drained, watered, stepped]: [f64; 3]) -> f64 {
    let climate = maths::lerp(fits[0] as f64, fits[1] as f64, watered) / 255.0;
    if climate <= 0.0 { return 0.0; }
    let wet = p.wet as f64;
    let dry = wet_fit(l, wet.min(rules.drained_wet));
    let led = wet_fit(l, wet.max(rules.watered_wet));
    let as_is = wet_fit(l, wet);
    let damp = as_is + (dry - as_is).max(0.0) * drained + (led - as_is).max(0.0) * watered * (1.0 - drained);
    let slope = p.slope as f64;
    let steep = maths::lerp(steep_fit(l, slope), steep_fit(l, slope * rules.stepped_slope), stepped);
    climate * damp.clamp(0.0, 1.0) * steep
}

/// `works` are the shares of it with drains, ditches and terraces ([`Farm::works`]).
pub fn bears(rules: &SoilRules, lay: &Lay, tract: usize, works: [f64; 3], soil: &Soil, crop: usize, ideas: f64) -> Bears {
    let c = &lay.crops[crop];
    let p = &lay.place[tract];
    let (fits, _) = lay.crop_at(tract, crop);
    let fit = ground_fit(rules, p, &c.limits, fits, works);
    if fit <= 0.0 { return Bears::default(); }
    let sour = 1.0 - soil.sweet as f64;
    let body = (0.7 + 0.5 * p.good as f64) * (1.0 - rules.sour * sour * sour);
    let at_best = c.yields as f64 * rules.fed * fit * body * ideas;
    let need = [0, 1, 2].map(|j| (c.npk[j] as f64 * at_best).max(0.0));
    // Corn in a field that has had no rest from it fights the weeds of all the years before. What is
    // hoed, and what stands thick enough to smother them, does not mind.
    let at_best = if c.cover == PLOUGH && !c.rests { at_best * (1.0 - rules.weeds * soil.foul as f64) } else { at_best };
    let (fed, more) = feeds(rules, soil.food.map(|x| x as f64), need);
    Bears { tonnes: at_best * fed, more: more.map(|m| m * at_best) }
}
