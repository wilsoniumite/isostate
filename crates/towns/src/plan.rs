//! The old country as it stood on the first day: which half is settled, where its towns
//! are and why, and how many live in and round each. Everything here is reckoned in food
//! and in hours, because nothing has a price yet.

use crate::ages::{Ages, Heart, Known, Past, Where, Yard};
use crate::feeds::{self, Feeds, Harvest};
use crate::given::*;
use crate::markets::{self, Chosen};
use crate::place::{self, Cause, Place};
use crate::{halves, name, sample};
use base::*;
use board::{Beginning, FirstTown, Market, Opening, Start};
use facts::Catalogue;
use land::{Land, Wet};
use rayon::prelude::*;
use std::collections::BTreeSet;

/// Hands of a full market in the first year.
fn first_full(all: &Catalogue, g: &Givens) -> f64 {
    markets::full_hands(markets::trades_kept(all, &|i| all.ideas[i].year <= calendar::FIRST_YEAR), g)
}

pub(crate) fn plan(land: &Land, all: &Catalogue, g: &Givens, beginning: &Beginning, chance: Chance) -> Opening {
    let chance = chance.why("the old country");
    let feeds = feeds::whole_land(land, all, &Harvest::of_old(all));
    let mut opening = Opening { beginning: beginning.clone(), ..Opening::default() };
    let old = match beginning.start {
        Start::HalfSettled => match beginning.old_land {
            Some(at) => halves::from_sea_to_sea(land, at),
            None => halves::old_half(land, &feeds, g, chance),
        },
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
    let markets = markets::choose(land, all, &tracts, &country, &places, full, g, chance);
    if markets.is_empty() {
        // Too poor even for a post by the sum: its people still meet somewhere.
        let best = (0..tracts.len()).max_by(|a, b| people[*a].total_cmp(&people[*b]).then(b.cmp(a)));
        if let Some(i) = best { settle(land, &tracts, &country, &places, &[Chosen { tract: tracts[i], what: Market::Post, next_km: g.get(&FAR_KM) }], full, in_towns, g, chance, &mut opening); }
        return opening;
    }
    settle(land, &tracts, &country, &places, &markets, full, in_towns, g, chance, &mut opening);
    opening
}

/// Draws the streets of every town and the houses along them, and keeps ground among them for
/// what a town has in common. In a later year than the first of the calendar they have grown since as
/// the whole country did, and more and more of its people came to live in them.
pub(crate) fn streets(land: &Land, all: &Catalogue, g: &Givens, chance: Chance, opening: &mut Opening) {
    let chance = chance.why("the old country");
    let new_land = opening.beginning.start == Start::NewLand;
    let day = opening.beginning.eve();
    let to = day.year();
    let later = opening.beginning.is_later() && !new_land;
    // Nobody wrote down what was known before the calendar begins.
    let known = if later { Known::here(all, opening, crate::ages::steps(calendar::FIRST_YEAR - 1, to).into_iter().map(|y| y - sample::behind(y) as i32)) } else { Known::here(all, opening, std::iter::once(to)) };
    let spots: Vec<Spot> = opening.towns.iter().map(|t| t.at).collect();
    let past = &opening.past;
    let whole: f64 = opening.towns.iter().map(|t| (t.people + t.country_people) as f64).sum();
    let in_towns = opening.towns.iter().map(|t| t.people as f64).sum::<f64>() / whole.max(1.0);
    // Of all that a town has now, the part it had in a year since the calendar began.
    let had = |y: i32| {
        let through = ((y - calendar::FIRST_YEAR) as f64 / (to - calendar::FIRST_YEAR).max(1) as f64).clamp(0.0, 1.0);
        let moved = maths::lerp(g.get(&IN_TOWNS).min(in_towns), in_towns, through) / in_towns.max(1e-9);
        let of_all = past.people.get((y - calendar::FIRST_YEAR).max(0) as usize).copied().unwrap_or(1.0) / past.people.last().copied().unwrap_or(1.0).max(1e-9);
        (moved * of_all).min(1.0)
    };
    let grown: Vec<_> = opening
        .towns
        .par_iter()
        .map(|t| {
            let luck = chance.who(crate::first::key_of_town(land, t.at)).why("its past");
            // Nobody remembers when the old ones began; their market charters say so.
            let from = if new_land { to - 1 } else { to.min(calendar::FIRST_YEAR) - luck.why("how old it is").between(250.0, 700.0) as i32 };
            let people = t.people as f64;
            let a_head = g.get(&ROOMS_A_HEAD);
            let old = to.min(calendar::FIRST_YEAR);
            // Slowly at first, and with the setbacks of centuries left out.
            let slowly = |y: i32| 0.12 + 0.88 * maths::pow(((y - from) as f64 / (old - from).max(1) as f64).clamp(0.0, 1.0), 1.5);
            let lived = |y: i32| people * slowly(y) * if later { had(y) } else { 1.0 };
            let past = Past {
                from,
                to,
                people: &lived,
                rooms_a_head: &|y| a_head * sample::rooms(y),
                pace: &sample::pace,
                at_once: &|y| sample::at_once(y).max(2.6),
                behind: &|y| if later { sample::behind(y) } else { 0.0 },
            };
            let ages = Ages { all, g, land, day, known: &known, luck, surveyed: new_land };
            let heart = Heart::new(t.at, roads_out(t.at, &spots, luck), true, place::has_landing(land, t.at));
            ages.grow(&heart, &past, &if new_land { Vec::new() } else { in_common(all, people, from, to, luck, &|part| later.then(|| (from..=to).find(|y| lived(*y) >= people * part)).flatten()).into_iter().chain(since(all, &t.public, to, luck)).collect() })
        })
        .collect();
    for (t, grown) in opening.towns.iter_mut().zip(grown) {
        t.streets = grown.streets;
        t.kept = grown.kept.into_iter().map(|k| k.1).collect();
        t.reach_m = grown.reach_m;
        t.bridges = grown.bridges;
    }
}

/// The roads go to the nearest towns, and one goes on where it came from.
pub(crate) fn roads_out(at: Spot, towns: &[Spot], luck: Chance) -> Vec<f64> {
    let mut others: Vec<Spot> = towns.iter().copied().filter(|s| *s != at).collect();
    others.sort_by(|a, b| a.far(at).total_cmp(&b.far(at)).then(a.cmp(b)));
    let mut roads: Vec<f64> = Vec::new();
    let apart = |a: f64, b: f64| { let d = (a - b).rem_euclid(maths::TAU); d.min(maths::TAU - d) };
    for o in others.iter().take(6) {
        let h = crate::layout::angle_to(at, *o);
        if roads.len() < 4 && roads.iter().all(|a| apart(*a, h) > 0.8) { roads.push(h); }
    }
    if roads.is_empty() { roads.push(luck.why("which way the road runs").between(0.0, maths::TAU)); }
    if roads.len() == 1 { roads.push(roads[0] + maths::PI); }
    // The lane to the next village, in the widest gap between two roads.
    while roads.len() < 4 {
        roads.sort_by(|a, b| a.rem_euclid(maths::TAU).total_cmp(&b.rem_euclid(maths::TAU)));
        let n = roads.len();
        let gap = |i: usize| (roads[(i + 1) % n] - roads[i]).rem_euclid(maths::TAU);
        let widest = (0..n).max_by(|a, b| gap(*a).total_cmp(&gap(*b)).then(b.cmp(a))).unwrap_or(0);
        if gap(widest) < 1.7 { break; }
        roads.push(roads[widest] + gap(widest) * luck.why("where the lane goes").nth(n as i64).between(0.42, 0.58));
    }
    roads
}

/// What an old town had in common: a church by the market place and one in each quarter that
/// could pay for it, a hall for the corn and the cloth, and a house for its council.
/// `reached` tells for a town that has gone on growing the year in which it had come to such a part of
/// its people: a quarter has its church when people live there, and not all of them stand round the old
/// market.
fn in_common(all: &Catalogue, people: f64, from: i32, to: i32, luck: Chance, reached: &dyn Fn(f64) -> Option<i32>) -> Vec<Yard> {
    let mut out = Vec::new();
    let mut put = |key: &str, size: f64, year: f64, where_: Where, reached: Option<i32>| {
        let Some(what) = all.build(key) else { return };
        let b = &all.builds[what];
        let size = size.clamp(b.sizes[0], b.sizes[1]);
        out.push(Yard { year: reached.unwrap_or(from + ((to - from) as f64 * year) as i32), what, m2: (b.floor_m2 + b.yard_m2) * size, where_ });
    };
    let churches = (people / HEADS_A_CHURCH.value).round().max(1.0);
    let seats = (people / churches / 700.0).clamp(0.5, 1.8);
    put("church", seats, 0.02, Where::Middle, None);
    put("market_hall", (people / 7000.0).clamp(0.2, 1.2), 0.45, Where::Middle, None);
    if people > 3500.0 { put("town_hall", (people / 12_000.0).clamp(0.3, 1.2), 0.6, Where::Middle, None); }
    for i in 1..churches as i64 { put("church", seats, luck.why("a church more").nth(i).between(0.35, 0.95), Where::Quarter, reached((i as f64 + 0.5) / churches)); }
    out
}

/// What a town of a later year keeps beside that, each built in some year since it could be.
fn since(all: &Catalogue, public: &[board::PublicHouse], to: i32, luck: Chance) -> Vec<Yard> {
    let one = |(n, p): (usize, &board::PublicHouse)| {
        let b = &all.builds[p.what];
        let where_ = match p.stands { board::Stands::Middle => Where::Middle, board::Stands::Quarter => Where::Quarter, board::Stands::Edge => Where::Edge, board::Stands::Water => Where::Water };
        // The sooner the likelier: a town does not wait a century for its first school.
        let part = luck.why("a public house").nth(n as i64).unit();
        Yard { year: p.since + ((to - p.since).max(0) as f64 * part * part) as i32, what: p.what, m2: (b.floor_m2 + b.yard_m2) * p.size, where_ }
    };
    public.iter().enumerate().map(one).collect()
}

/// Gives every market its land, its people, its reason and its name.
#[allow(clippy::too_many_arguments)]
fn settle(land: &Land, tracts: &[TractId], country: &[f64], places: &[Place], markets: &[Chosen], full: f64, in_towns: f64, g: &Givens, chance: Chance, opening: &mut Opening) {
    let mut at = vec![usize::MAX; land.tracts.len()];
    for (i, t) in tracts.iter().enumerate() { at[t.index()] = i; }
    let first: Vec<TractId> = markets.iter().map(|m| m.tract).collect();
    let near = markets::areas(land, &first, &|t| land.tracts[t].into.is_empty());
    let mut areas: Vec<Vec<TractId>> = vec![Vec::new(); markets.len()];
    for t in tracts {
        // Where not even a boat goes nobody has settled.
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
            why: cause.said_at(land, spot),
            what: whats[i],
            people: (keepers[i] + others * draws[i] / all_draws) as u32,
            country_people: round[i] as u32,
            tracts: std::mem::take(&mut areas[i]),
            streets: Vec::new(),
            kept: Vec::new(),
            public: Vec::new(),
            nets: Vec::new(),
            reach_m: 0.0,
            bridges: Vec::new(),
        });
    }
}

/// Tracts between which one can go over dry ground have the same number, and what is no ground has none. As long as a landing was judged by all the
/// land that lies round it as the crow flies an islet of two hectares was as good as the shore across the water, and with one kind of luck in six
/// four thousand people went ashore on one (planet 7, 120 by 160 km), had not a single field, and starved.
pub(crate) fn isles(land: &Land, dry: &dyn Fn(TractId) -> bool) -> Vec<Option<TractId>> {
    let mut isle = vec![None; land.tracts.len()];
    for (first, _) in land.in_use().filter(|(id, _)| dry(*id)) {
        if isle[first.index()].is_some() { continue; }
        isle[first.index()] = Some(first);
        let mut goes_on = vec![first];
        while let Some(id) = goes_on.pop() {
            for b in &land.tracts[id].beside {
                if isle.get(b.tract.index()).is_none_or(|n| n.is_some()) || !dry(b.tract) { continue; }
                isle[b.tract.index()] = Some(first);
                goes_on.push(b.tract);
            }
        }
    }
    isle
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
    let isles = isles(land, &dry);
    // They look for shelter, for land that will feed them and to which they can walk, and they come from outside.
    let judge = |id: TractId, by_water: bool| -> f64 {
        let t = &land.tracts[id];
        let mut p = offers.get(&id).copied().unwrap_or_default();
        if by_water { p.harbour = place::harbour(land, t.middle); }
        let (x, y) = t.middle.km();
        let mut fed = 0.0;
        wide.within(x, y, 12.0, |i, _| if isles[i] == isles[id.index()] { fed += feeds[i].people });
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
        why: cause.said_at(land, spot),
        // They can go nowhere else, so what little there is of a market is enough for them.
        what: if people >= g.get(&FEEDS_A_MARKET) { Market::Town } else { Market::Post },
        people: (people * g.get(&BY_THE_LANDING)) as u32,
        country_people: (people * (1.0 - g.get(&BY_THE_LANDING))) as u32,
        tracts: opening.old_country.clone(),
        streets: Vec::new(),
        kept: Vec::new(),
        public: Vec::new(),
        nets: Vec::new(),
        reach_m: 0.0,
        bridges: Vec::new(),
    });
}

/// People that so many tracts feed in a year.
pub(crate) fn fed(land: &Land, all: &Catalogue, year: &Harvest, tracts: &[TractId]) -> f64 {
    let feeds = feeds::whole_land(land, all, year);
    tracts.iter().map(|t| feeds[t.index()].people).sum()
}

/// Land beyond the old country to which its people can go, the nearest to one of its markets first.
/// Where they landed yesterday there is nobody yet who could. With each stands how many kilometres of
/// ground lie between.
pub(crate) fn beyond(land: &Land, opening: &Opening) -> Vec<(TractId, f32)> {
    if opening.beginning.start != Start::HalfSettled { return Vec::new(); }
    let mut old = vec![false; land.tracts.len()];
    for t in &opening.old_country { old[t.index()] = true; }
    let dry = |t: TractId| land.tracts[t].into.is_empty() && !land.tracts[t].is_water();
    let mut list: Vec<(f32, TractId)> = markets::areas(land, &hearts(land, opening), &|t| land.tracts[t].into.is_empty()).into_iter().enumerate().filter_map(|(i, n)| n.map(|n| (n.1, TractId::new(i)))).filter(|x| !old[x.1.index()] && dry(x.1)).collect();
    list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    list.into_iter().map(|x| (x.1, x.0)).collect()
}

/// The tracts on which the towns stand.
fn hearts(land: &Land, opening: &Opening) -> Vec<TractId> { opening.towns.iter().map(|t| land.tract_at(t.at).or(t.tracts.first().copied()).unwrap_or(TractId(0))).collect() }

/// The old country in the year in which the game opens. Its towns stand where they always stood. Its
/// younger sons have gone on to the empty land, a little farther every year, and have founded markets
/// there.
pub(crate) fn later(land: &Land, all: &Catalogue, g: &Givens, chance: Chance, opening: &mut Opening) {
    let chance = chance.why("the old country");
    let full = opening.beginning.full.max(0.05);
    let far = (opening.beginning.as_of() - calendar::FIRST_YEAR) as f64 * g.get(&FRONTIER_KM);
    let taken: Vec<(TractId, f32)> = beyond(land, opening).into_iter().take_while(|b| b.1 as f64 <= far).collect();
    opening.past.settled = taken.iter().map(|(t, km)| (*t, calendar::FIRST_YEAR + (*km as f64 / g.get(&FRONTIER_KM).max(1e-6)).ceil() as i32)).collect();
    let mut new: Vec<TractId> = taken.into_iter().map(|b| b.0).collect();
    if new.is_empty() { return; }
    new.sort_unstable();
    // They found markets by the same sum as those who came before them.
    let offers = place::offers(land, all);
    let places: Vec<Place> = new
        .par_iter()
        .map(|id| {
            let mut p = offers.get(id).copied().unwrap_or_default();
            if land.tracts[*id].by_sea { p.harbour = place::harbour(land, land.tracts[*id].middle); }
            p
        })
        .collect();
    let old = feeds::whole_land(land, all, &Harvest::of_old(all));
    let country: Vec<f64> = new.iter().map(|t| old[t.index()].people * full * (1.0 - g.get(&IN_TOWNS))).collect();
    let mut names: BTreeSet<String> = opening.towns.iter().map(|t| t.name.clone()).collect();
    let there: Vec<Spot> = opening.towns.iter().map(|t| t.at).collect();
    for m in markets::choose(land, all, &new, &country, &places, first_full(all, g), g, chance) {
        let here = &land.tracts[m.tract];
        // None beside one that stands: people there have gone to that one all the time.
        if there.iter().any(|t| t.far(here.middle) < g.get(&AT_THE_DOOR_KM) * 2000.0) { continue; }
        let at = new.binary_search(&m.tract).unwrap_or(0);
        let cause = markets::why(&places[at], here.soil as f64, here.soil as f64, m.next_km, g);
        let spot = place::stand(land, m.tract, cause);
        let name = name::name(land, spot, &|n| names.contains(n), chance.who(here.key));
        names.insert(name.clone());
        opening.towns.push(FirstTown { at: spot, name, why: cause.said_at(land, spot), what: m.what, people: 0, country_people: 0, tracts: Vec::new(), streets: Vec::new(), kept: Vec::new(), public: Vec::new(), nets: Vec::new(), reach_m: 0.0, bridges: Vec::new() });
    }
    opening.old_country.extend(new);
}

/// Shares the people of a later year out between the country and its towns. `in_towns` is the part of
/// them that lives in towns, and `pits` says how many of these have to live in each because ore is dug
/// there. The rest go where trade is, as on the first day of the calendar.
pub(crate) fn settle_later(land: &Land, all: &Catalogue, g: &Givens, year: &Harvest, chance: Chance, in_towns: f64, pits: &[f64], opening: &mut Opening) {
    let chance = chance.why("the old country");
    let people = opening.past.people.last().copied().unwrap_or(0.0);
    let feeds = feeds::whole_land(land, all, year);
    let mut settled = vec![false; land.tracts.len()];
    for t in &opening.old_country { settled[t.index()] = true; }
    let hearts = hearts(land, opening);
    let near = markets::areas(land, &hearts, &|t| land.tracts[t].into.is_empty());
    for t in &mut opening.towns { t.tracts.clear(); }
    let all_fed: f64 = opening.old_country.iter().map(|t| feeds[t.index()].people).sum::<f64>().max(1e-9);
    let mut round = vec![0.0f64; opening.towns.len()];
    let tracts = opening.old_country.clone();
    for t in &tracts {
        let Some((m, _)) = near[t.index()] else { continue };
        opening.towns[m as usize].tracts.push(*t);
        round[m as usize] += people * (1.0 - in_towns) * feeds[t.index()].people / all_fed;
    }
    let offers = place::offers(land, all);
    let draws: Vec<f64> = hearts
        .iter()
        .zip(&round)
        .map(|(t, n)| {
            let mut p = offers.get(t).copied().unwrap_or_default();
            if land.tracts[*t].by_sea { p.harbour = place::harbour(land, land.tracts[*t].middle); }
            let luck = chance.who(land.tracts[*t].key).why("how a town has fared").around(1.0, 0.25);
            maths::pow(n.max(1.0) * (1.0 + p.pull(g)) * luck, g.get(&LARGE_DRAWS))
        })
        .collect();
    let all_draws: f64 = draws.iter().sum::<f64>().max(1e-9);
    let whole = people * in_towns;
    let dug = pits.iter().sum::<f64>().min(whole * 0.5);
    let dug = dug / pits.iter().sum::<f64>().max(1e-9);
    let left = whole - pits.iter().sum::<f64>() * dug;
    for (i, t) in opening.towns.iter_mut().enumerate() {
        t.country_people = round[i] as u32;
        t.people = (left * draws[i] / all_draws + pits.get(i).copied().unwrap_or(0.0) * dug) as u32;
        if (t.people + t.country_people) as f64 >= g.get(&FEEDS_A_MARKET) { t.what = Market::Town; }
    }
}
