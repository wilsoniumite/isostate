//! The old country as it stood on the first day: which half is settled, where its towns
//! are and why, and how many live in and round each. Everything here is reckoned in food
//! and in hours, because nothing has a price yet.

use crate::feeds::{self, Feeds};
use crate::given::*;
use crate::markets::{self, Chosen};
use crate::place::{self, Cause, Place};
use crate::{halves, name};
use base::*;
use board::{Beginning, FirstTown, Market, Opening, Start};
use facts::Catalogue;
use land::{Land, Wet};
use rayon::prelude::*;
use std::collections::BTreeSet;

/// Hands of a full market in the first year.
fn first_full(all: &Catalogue, g: &Givens) -> f64 {
    markets::full_hands(markets::goods_traded(all, &|i| all.ideas[i].year <= calendar::FIRST_YEAR), g)
}

pub(crate) fn plan(land: &Land, all: &Catalogue, g: &Givens, beginning: &Beginning, chance: Chance) -> Opening {
    let chance = chance.why("the old country");
    let feeds = feeds::whole_land(land, all);
    let mut opening = Opening { beginning: beginning.clone(), ..Opening::default() };
    let old = match beginning.start {
        Start::HalfSettled => halves::old_half(land, &feeds, g, chance),
        Start::Settled => land.tracts.rows().iter().map(|t| t.into.is_empty() && !t.is_water()).collect(),
        Start::NewLand => {
            land_in_a_corner(land, &feeds, all, beginning.full, g, chance, &mut opening);
            return opening;
        }
    };
    let tracts: Vec<TractId> = land.in_use().filter(|(id, _)| old[id.index()]).map(|t| t.0).collect();
    let full = beginning.full.max(0.0);
    let people: Vec<f64> = tracts.iter().map(|t| feeds[t.index()].people * full).collect();
    let offers = place::offers(land, all);
    let places: Vec<Place> = tracts
        .par_iter()
        .map(|id| {
            let mut p = offers.get(id).copied().unwrap_or_default();
            if land.tracts[*id].by_sea { p.harbour = place::harbour(land, land.tracts[*id].middle); }
            p
        })
        .collect();

    // Those who live in towns eat from the same fields, and walk to no market.
    let in_towns = g.get(&IN_TOWNS);
    let country: Vec<f64> = people.iter().map(|p| p * (1.0 - in_towns)).collect();
    let full = first_full(all, g);
    let markets = markets::choose(land, &tracts, &country, &places, full, g, chance);
    if markets.is_empty() {
        // Too poor even for a post by the sum: its people still meet somewhere.
        let best = (0..tracts.len()).max_by(|a, b| people[*a].total_cmp(&people[*b]).then(b.cmp(a)));
        if let Some(i) = best { settle(land, &tracts, &country, &places, &[Chosen { tract: tracts[i], what: Market::Post, next_km: g.get(&FAR_KM) }], full, in_towns, g, chance, &mut opening); }
        return opening;
    }
    settle(land, &tracts, &country, &places, &markets, full, in_towns, g, chance, &mut opening);
    opening
}

/// Gives every market its land, its people, its reason and its name.
#[allow(clippy::too_many_arguments)]
fn settle(land: &Land, tracts: &[TractId], country: &[f64], places: &[Place], markets: &[Chosen], full: f64, in_towns: f64, g: &Givens, chance: Chance, opening: &mut Opening) {
    let mut at = vec![usize::MAX; land.tracts.len()];
    for (i, t) in tracts.iter().enumerate() { at[t.index()] = i; }
    let first: Vec<TractId> = markets.iter().map(|m| m.tract).collect();
    let near = markets::areas(land, &first, &|t| at[t.index()] != usize::MAX);
    let mut areas: Vec<Vec<TractId>> = vec![Vec::new(); markets.len()];
    for t in tracts {
        // Land that no road can reach from any market is no part of the old country.
        if let Some((m, _)) = near[t.index()] {
            areas[m as usize].push(*t);
            opening.old_country.push(*t);
        }
    }
    let round: Vec<f64> = areas.iter().map(|a| a.iter().map(|t| country[at[t.index()]]).sum()).collect();
    let soil = |a: &[TractId]| {
        let m2: f64 = a.iter().map(|t| land.tracts[*t].area_m2 as f64).sum();
        a.iter().map(|t| land.tracts[*t].soil as f64 * land.tracts[*t].area_m2 as f64).sum::<f64>() / m2.max(1.0)
    };
    let usual = soil(&opening.old_country);

    // Who lives in towns goes where trade is, and trade goes where trade is.
    let draws: Vec<f64> = markets
        .iter()
        .zip(&round)
        .map(|(m, people)| {
            let pull = 1.0 + places[at[m.tract.index()]].pull(g);
            let luck = chance.who(land.tracts[m.tract].key).why("how a town has fared").around(1.0, 0.25);
            maths::pow(people.max(1.0) * pull * luck, g.get(&LARGE_DRAWS))
        })
        .collect();
    let whole = round.iter().sum::<f64>() * in_towns / (1.0 - in_towns).max(0.01);
    let all_draws: f64 = draws.iter().sum::<f64>().max(1e-9);
    // Out of reach of all others two dozen hands were enough to begin with. Where a whole
    // country came to them since, they are a full market by now (`life::stays`).
    let whats: Vec<Market> = markets
        .iter()
        .zip(&round)
        .map(|(m, people)| if people / (1.0 - in_towns).max(0.01) >= g.get(&FEEDS_A_MARKET) { Market::Town } else { m.what })
        .collect();
    // First the hands without whom there is no market, with those they feed: they live there,
    // however small the place. The others are shared out by what draws them.
    let keepers: Vec<f64> = whats.iter().map(|w| if *w == Market::Town { full } else { g.get(&FIRST_HANDS) } * g.get(&HEADS_A_HAND)).collect();
    let others = (whole - keepers.iter().sum::<f64>()).max(0.0);

    let mut names: BTreeSet<String> = BTreeSet::new();
    for (i, m) in markets.iter().enumerate() {
        let here = &land.tracts[m.tract];
        let cause = markets::why(&places[at[m.tract.index()]], soil(&areas[i]), usual, m.next_km, g);
        let spot = place::stand(land, m.tract, cause);
        let name = name::name(land, spot, &|n| names.contains(n), chance.who(here.key));
        names.insert(name.clone());
        opening.towns.push(FirstTown {
            at: spot,
            name,
            why: cause.said(),
            what: whats[i],
            people: (keepers[i] + others * draws[i] / all_draws) as u32,
            country_people: round[i] as u32,
            tracts: std::mem::take(&mut areas[i]),
        });
    }
}

/// New land: some thousands of people have come ashore at one harbour in a corner, and
/// hold no more ground than will feed them.
fn land_in_a_corner(land: &Land, feeds: &[Feeds], all: &Catalogue, full: f64, g: &Givens, chance: Chance, opening: &mut Opening) {
    let around = land.region.outline.bounds();
    let middle = around.lo.toward(around.hi, 0.5);
    let half = around.lo.far(around.hi).max(1.0) / 2.0;
    let offers = place::offers(land, all);
    let wide = markets::Around::new(land.tracts.rows().iter().map(|t| t.middle.km()).collect(), 5.0);
    let dry = |id: TractId| land.tracts[id].into.is_empty() && !land.tracts[id].is_water();
    // They look for shelter, for land that will feed them, and they come from outside.
    let judge = |id: TractId, by_water: bool| -> f64 {
        let t = &land.tracts[id];
        let mut p = offers.get(&id).copied().unwrap_or_default();
        if by_water { p.harbour = place::harbour(land, t.middle); }
        let (x, y) = t.middle.km();
        let mut fed = 0.0;
        wide.within(x, y, 12.0, |i, _| fed += feeds[i].people);
        let corner = t.middle.far(middle) / half;
        maths::sqrt(fed.max(0.0)) * (0.3 + p.pull(g)) * (0.4 + corner) * chance.who(t.key).why("where they land").around(1.0, 0.15)
    };
    let best_of = |list: Vec<(TractId, bool)>| -> Option<TractId> {
        let judged: Vec<(f64, TractId)> = list.into_par_iter().map(|(id, w)| (judge(id, w), id)).collect();
        judged.into_iter().filter(|j| j.0 > 0.0).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))).map(|j| j.1)
    };
    let by_sea: Vec<(TractId, bool)> = land.in_use().filter(|(id, t)| t.by_sea && dry(*id)).map(|(id, _)| (id, true)).collect();
    let inland = || land.in_use().filter(|(id, _)| dry(*id)).map(|(id, _)| (id, false)).collect::<Vec<_>>();
    let Some(first) = best_of(by_sea).or_else(|| best_of(inland())) else { return };

    // As much land as feeds them, the nearest first.
    let people = g.get(&LANDED) * full.max(0.05);
    let near = markets::areas(land, &[first], &dry);
    let mut list: Vec<(f32, TractId)> = near.iter().enumerate().filter_map(|(i, n)| n.map(|n| (n.1, TractId::new(i)))).collect();
    list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut fed = 0.0;
    for (km, id) in list {
        if fed >= people || km as f64 > g.get(&FAR_KM) { break; }
        fed += feeds[id.index()].people;
        opening.old_country.push(id);
    }
    opening.old_country.sort_unstable();
    let on_water = land.tracts[first].by_sea || land.boats_within(land.tracts[first].middle, 500.0).is_some_and(|b| b.1 < 500.0 && b.0 != Wet::Dry);
    let cause = if on_water { Cause::Landing } else { Cause::Soil };
    let spot = place::stand(land, first, cause);
    opening.towns.push(FirstTown {
        at: spot,
        name: name::name(land, spot, &|_| false, chance.who(land.tracts[first].key)),
        why: cause.said(),
        // They can go nowhere else, so what little there is of a market is enough for them.
        what: if people >= g.get(&FEEDS_A_MARKET) { Market::Town } else { Market::Post },
        people: (people * g.get(&BY_THE_LANDING)) as u32,
        country_people: (people * (1.0 - g.get(&BY_THE_LANDING))) as u32,
        tracts: opening.old_country.clone(),
    });
}
