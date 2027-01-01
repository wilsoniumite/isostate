//! From figures of towns and tracts to a figure for every piece of ground. What belongs to
//! a town (a price, a wage) lies on the land that sells there. The rent of towns is laid
//! over that of the fields.

use crate::numbers::{Numbers, fetch, measure_of, town_of};
use crate::Asked;
use base::*;
use land::{Tract, Use};
use record::{At, Empty, MeasureId, Over, Scale};

/// Metres over which a colour passes into the next one across a border: little between
/// tracts, more between market areas, where no farm changes its mind for a penny.
pub(crate) const SOFT_TRACTS_M: f32 = 250.0;
pub(crate) const SOFT_TOWNS_M: f32 = 900.0;

pub(crate) fn soft(over: Over) -> f32 { if over == Over::Tracts { SOFT_TRACTS_M } else { SOFT_TOWNS_M } }

/// Is the day asked about the one the sight shows? Then the board tells what no measure
/// does. An earlier year in a small picture is drawn from the record alone.
pub(crate) fn of_now(asked: &Asked) -> bool { (asked.sight.day - asked.day).abs() <= 62 }

/// A measure over tracts on the day asked about, by the number of the tract, with what was
/// written down before a tract was split standing for its parts.
pub(crate) fn tracts_then(asked: &Asked, measure: &str) -> Vec<f32> {
    let mut all = Numbers::none(Over::Tracts);
    if let Some(id) = MeasureId::of(measure) { all.at = fetch(asked.sight, asked.record, id, At::Region, asked.day); }
    by_tract(asked, &all)
}

/// The town each tract sells in, on the day that is asked about.
pub(crate) fn markets(asked: &Asked) -> Vec<Option<TownId>> {
    let sight = asked.sight;
    if of_now(asked) {
        let now = |id: TractId, t: &Tract| if t.into.is_empty() { sight.board.tracts.get(id)?.market } else { None };
        return sight.land.tracts.iter().map(|(id, t)| now(id, t)).collect();
    }
    let towns = sight.board.towns.len();
    tracts_then(asked, "market").into_iter().map(|v| (v >= 0.0 && (v as usize) < towns).then(|| TownId::new(v as usize))).collect()
}

/// A figure for every tract by its number, not a number where there is none.
pub(crate) fn by_tract(asked: &Asked, numbers: &Numbers) -> Vec<f32> {
    let land = &asked.sight.land;
    let mut out = vec![f32::NAN; land.tracts.len()];
    match numbers.over {
        Over::Tracts => {
            for (at, v) in &numbers.at {
                if let At::Tract(t) = at { if let Some(o) = out.get_mut(t.index()) { *o = *v; } }
            }
            // What was written down before a tract was split holds for its parts as well.
            for (id, t) in land.tracts.iter() {
                if let (true, Some(from)) = (out[id.index()].is_nan(), t.from) { out[id.index()] = out[from.index()]; }
            }
        }
        Over::Region => {
            if let Some((_, v)) = numbers.at.first() { out.fill(*v); }
        }
        _ => {
            let mut town = vec![f32::NAN; asked.sight.board.towns.len()];
            for (at, v) in &numbers.at {
                if let Some(o) = town_of(*at).and_then(|t| town.get_mut(t.index())) { *o = *v; }
            }
            for (o, market) in out.iter_mut().zip(markets(asked)) {
                if let Some(t) = market { *o = town.get(t.index()).copied().unwrap_or(f32::NAN); }
            }
        }
    }
    for (id, t) in land.tracts.iter() {
        if !t.into.is_empty() || t.is_water() { out[id.index()] = f32::NAN; }
    }
    out
}

/// Figures of tracts as they are to be coloured from far away. One tract in three has a farm on
/// it, and with it people, hands and a rent, so that a map of any of them is all spots; from where a
/// tract is a few points wide each takes the colour of the land round it. From near by every
/// tract has its own, and the number under the pointer is always its own.
pub(crate) fn from_afar(asked: &Asked, values: &[f32]) -> Vec<f32> {
    let land = &asked.sight.land;
    let much = ((asked.metres_a_point as f32 - 15.0) / 60.0).clamp(0.0, 1.0);
    let mut now = values.to_vec();
    if much <= 0.0 { return now; }
    for _ in 0..3 {
        let before = now.clone();
        for (id, t) in land.tracts.iter() {
            let own = before[id.index()];
            if !own.is_finite() { continue; }
            let (mut sum, mut area) = (own as f64 * t.area_m2 as f64, t.area_m2 as f64);
            for b in &t.beside {
                let Some(v) = before.get(b.tract.index()).filter(|v| v.is_finite()) else { continue };
                let there = land.tracts.get(b.tract).map_or(0.0, |x| x.area_m2 as f64);
                sum += *v as f64 * there;
                area += there;
            }
            now[id.index()] = own + ((sum / area.max(1.0)) as f32 - own) * much;
        }
    }
    now
}

/// The same figures by town: a town's own, or the mean over the land that sells there.
///
/// Of what is none where nothing is written down (snow, timber, beasts, and whatever is counted on the ground) the bare land counts as well. The mean
/// of the white tracts alone said 60 in a hundred of a town without a flake near it. A share of itself has no such nought, and stays with the land that has one.
pub(crate) fn by_town(asked: &Asked, numbers: &Numbers) -> Vec<(TownId, f32)> {
    if numbers.over != Over::Tracts { return numbers.towns().filter(|(_, v)| v.is_finite()).collect(); }
    let by_ratio = asked.since().is_some() && asked.view().hooks.scale.or(measure_of(asked.view()).map(|m| m.1.scale)) == Some(Scale::Ratio);
    let none_is_nought = matches!(numbers.unit, Unit::PerSquareKm | Unit::PerHectare) || measure_of(asked.view()).is_some_and(|m| m.1.empty == Empty::Nought);
    let bare_too = none_is_nought && !by_ratio && !asked.chosen.against;
    let mut sums = vec![(0.0f64, 0.0f64); asked.sight.board.towns.len()];
    let values = by_tract(asked, numbers);
    for ((id, tract), market) in asked.sight.land.tracts.iter().zip(markets(asked)) {
        let v = values[id.index()];
        let Some(s) = market.and_then(|t| sums.get_mut(t.index())) else { continue };
        if v.is_finite() { s.0 += v as f64 * tract.area_m2 as f64; } else if !bare_too || tract.is_water() { continue; }
        s.1 += tract.area_m2 as f64;
    }
    sums.iter().enumerate().filter(|(_, s)| s.1 > 0.0 && !(bare_too && s.0 == 0.0)).map(|(i, s)| (TownId::new(i), (s.0 / s.1) as f32)).collect()
}

/// Is this mostly streets, houses and yards?
pub(crate) fn town_share(tract: &Tract) -> f32 {
    let built = tract.m2_of(Use::Town) + tract.m2_of(Use::Site);
    built as f32 / tract.area_m2.max(1) as f32
}

/// Rent in town and country: the farm's rent for the fields of a tract, and for what is
/// built over the rent of town ground, which falls from the middle to the edge by the same
/// share with each step. All of it by the hectare.
pub(crate) fn town_rent(asked: &Asked, day: Day, all: &mut Numbers) {
    let sight = asked.sight;
    let told = |key: &str| MeasureId::of(key).map(|id| fetch(sight, asked.record, id, At::Region, day)).unwrap_or_default();
    let (middles, edges) = (told("town_rent"), told("town_rent_edge"));
    let of = |list: &[(At, f32)], t: TownId| list.binary_search_by_key(&At::Town(t), |a| a.0).ok().map(|i| list[i].1);
    let mut rents = by_tract(asked, all);
    for ((id, tract), market) in sight.land.tracts.iter().zip(markets(asked)) {
        let share = town_share(tract);
        if share < 0.02 || !tract.into.is_empty() { continue; }
        let Some((t, town)) = market.and_then(|t| sight.board.towns.get(t).map(|l| (t, l))) else { continue };
        let Some(middle) = of(&middles, t).filter(|m| *m > 0.0) else { continue };
        let edge = of(&edges, t).unwrap_or(middle * 0.1).clamp(middle * 1e-3, middle);
        // The town as if it were round, to know how far out this tract lies.
        let radius = (town.built_m2.max(1) as f32 / std::f32::consts::PI).sqrt().max(100.0);
        let out = (town.middle.far(tract.middle) as f32 / radius).min(1.0);
        let here = middle * (edge / middle).powf(out);
        let farm = rents[id.index()];
        rents[id.index()] = share * here + (1.0 - share) * if farm.is_finite() { farm } else { 0.0 };
    }
    all.over = Over::Tracts;
    all.at = rents.into_iter().enumerate().filter(|r| r.1.is_finite()).map(|(i, v)| (At::Tract(TractId::new(i)), v)).collect();
}
