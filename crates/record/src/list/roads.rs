//! Ways and what passes on them, and what goes from town to town.

use super::*;
use crate::{ALL, Grain, Over::*, Scale, Sum::*};
use facts::Medium;
use std::collections::BTreeMap;
use ways::Link;

pub(super) const LIST: &[Measure] = &[
    // Tonnes a year, both ways together and each by itself, from the first end of the way
    // to the second and back. Over the region: past the mean kilometre.
    Measure::passes("traffic", Unit::Tonnes, Links, Scale::Ratio, Mean, WeighedBy("way_km"), |s, put| links(s, put, |l| a_day(l.tonnes[0] + l.tonnes[1]))),
    Measure::passes("traffic_forth", Unit::Tonnes, Links, Scale::Ratio, Mean, WeighedBy("way_km"), |s, put| links(s, put, |l| a_day(l.tonnes[0]))),
    Measure::passes("traffic_back", Unit::Tonnes, Links, Scale::Ratio, Mean, WeighedBy("way_km"), |s, put| links(s, put, |l| a_day(l.tonnes[1]))),
    // Travellers a year, both ways.
    Measure::passes("travellers", Unit::Count, Links, Scale::Ratio, Mean, WeighedBy("way_km"), |s, put| links(s, put, |l| a_day(l.people[0] + l.people[1]))),
    // Load beside what it can carry: 1 is full.
    Measure::new("full", Unit::Share, Links, Scale::Even, Mean, WeighedBy("traffic"), |s, put| {
        for (id, _) in standing(s) { put(At::Link(id), s.ways.full_by(id, &s.board.rates) as f32); }
    }),
    Measure::new("toll", Unit::PoundsATonneKm, Links, Scale::Ratio, Mean, WeighedBy("traffic"), |s, put| {
        for (id, l) in standing(s).filter(|(_, l)| l.toll[0].0 > 0) { put(At::Link(id), l.toll[0].to_f64() as f32); }
    })
    .nought(),
    Measure::new("way_km", Unit::Kilometres, Links, Scale::Ratio, Last, Last, |s, put| links(s, put, |l| l.length_m / 1000.0)),
    // The year it was opened.
    Measure::new("way_year", Unit::Year, Links, Scale::Even, Last, Last, |s, put| {
        for (id, l) in standing(s).filter(|(id, _)| !s.ways.is_natural(*id)) { put(At::Link(id), l.opened.year() as f32); }
    })
    .grain(Grain::Whole),
    // ------------------------------------------------------------ the region's ways
    // Kilometres that people laid or wore.
    Measure::new("km_paths", Unit::Kilometres, Region, Scale::Ratio, Last, Last, |s, put| laid(s, put, |m, worn| m == Medium::Road && worn)),
    Measure::new("km_roads", Unit::Kilometres, Region, Scale::Ratio, Last, Last, |s, put| laid(s, put, |m, worn| m == Medium::Road && !worn)),
    Measure::new("km_canals", Unit::Kilometres, Region, Scale::Ratio, Last, Last, |s, put| laid(s, put, |m, _| m == Medium::Canal)),
    Measure::new("km_rails", Unit::Kilometres, Region, Scale::Ratio, Last, Last, |s, put| laid(s, put, |m, _| m == Medium::Rail)),
    Measure::new("km_pipes", Unit::Kilometres, Region, Scale::Ratio, Last, Last, |s, put| laid(s, put, |m, _| m == Medium::Pipe)),
    Measure::new("km_wires", Unit::Kilometres, Region, Scale::Ratio, Last, Last, |s, put| laid(s, put, |m, _| m == Medium::Wire)),
    // Tonne-kilometres a year.
    Measure::passes("carried_road", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| carried(s, put, |m| m == Medium::Road)),
    Measure::passes("carried_canal", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| carried(s, put, |m| m == Medium::Canal)),
    Measure::passes("carried_river", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| carried(s, put, |m| m == Medium::River)),
    Measure::passes("carried_sea", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| carried(s, put, |m| m == Medium::Sea)),
    Measure::passes("carried_rail", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| carried(s, put, |m| m == Medium::Rail)),
    // Kilometres travelled in a year, by all travellers together.
    Measure::passes("ridden_road", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| ridden(s, put, |m| m == Medium::Road)),
    Measure::passes("ridden_rail", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| ridden(s, put, |m| m == Medium::Rail)),
    Measure::passes("ridden_water", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| ridden(s, put, |m| matches!(m, Medium::Canal | Medium::River | Medium::Sea))),
    Measure::passes("ridden_air", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| ridden(s, put, |m| m == Medium::Air)),
    // Pounds for a tonne and a kilometre, by the cheapest carrier that goes there.
    Measure::new("rate_road", Unit::PoundsATonneKm, Region, Scale::Ratio, Mean, Last, |s, put| rate(s, put, |m| m == Medium::Road)),
    Measure::new("rate_boat", Unit::PoundsATonneKm, Region, Scale::Ratio, Mean, Last, |s, put| rate(s, put, |m| matches!(m, Medium::Canal | Medium::River | Medium::Sea))),
    Measure::new("rate_rail", Unit::PoundsATonneKm, Region, Scale::Ratio, Mean, Last, |s, put| rate(s, put, |m| m == Medium::Rail)),
    // ------------------------------------------------------------ from town to town
    // What a tonne costs for each kilometre on the way to every other town, all together.
    Measure::new("carriage", Unit::PoundsATonneKm, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| {
        towns(s, put, |t, _| {
            let routes = s.board.routes.get(t)?;
            let (mut pounds, mut km) = (0.0, 0.0);
            for (to, r) in routes.loads.iter() {
                let Some(r) = r else { continue };
                if to == t || s.board.towns.get(to).is_none_or(|l| l.gone.is_some()) { continue; }
                pounds += r.tonne;
                km += r.km as f64;
            }
            (km > 0.0).then(|| pounds / km)
        });
    }),
    // So much of a good a year, and what it is worth.
    Measure::passes("sent", Unit::OfGood, Pairs, Scale::Ratio, Mean, Add, |s, put| {
        for f in &s.board.flows { put(At::Between(f.from, f.to, s.facts.find.good_ware[f.good]), f.a_month.a_year_of_thirties().kept()); }
    })
    .nought(),
    Measure::passes("sent_value", Unit::Pounds, Pairs, Scale::Ratio, Mean, Add, |s, put| {
        for f in &s.board.flows { put(At::Between(f.from, f.to, s.facts.find.good_ware[f.good]), f.coin.a_year_of_thirties().kept()); }
    })
    .nought(),
    // All goods together, by value.
    Measure::passes("trade", Unit::Pounds, Pairs, Scale::Ratio, Mean, Add, |s, put| {
        let mut sums: BTreeMap<(TownId, TownId), ByYear<f64>> = BTreeMap::new();
        for f in &s.board.flows { *sums.entry((f.from, f.to)).or_default() += f.coin.a_year_of_thirties(); }
        for ((from, to), v) in sums { put(At::Between(from, to, ALL), v.kept()); }
    })
    .nought(),
    // People who move, by the year.
    Measure::passes("moved", Unit::Count, Pairs, Scale::Ratio, Mean, Add, |s, put| {
        for (t, line) in s.board.living.iter() {
            for (to, n) in line.moved_to.iter().filter(|m| m.1.is_some()) { put(At::Between(t, *to, ALL), n.a_year_of_thirties().kept()); }
        }
    })
    .nought(),
];

fn standing(s: &Sight) -> impl Iterator<Item = (LinkId, &Link)> + '_ { s.ways.links.iter().filter(|(_, l)| l.closed.is_none()) }

fn links<T: Told>(s: &Sight, put: Put<T::Kept>, of: impl Fn(&Link) -> T) {
    for (id, l) in standing(s) { put(At::Link(id), of(l).told()); }
}
/// The net counts what passes on each way by the day.
fn a_day(much: f32) -> ByYear<f64> { ByDay::of(much).a_year() }

fn laid(s: &Sight, put: Put, counts: impl Fn(Medium, bool) -> bool) {
    let mut km = 0.0;
    for (id, l) in standing(s) {
        let Some(kind) = s.facts.way_kinds.get(l.kind) else { continue };
        if counts(kind.medium, kind.worn) && !s.ways.is_natural(id) { km += l.length_m / 1000.0; }
    }
    put(At::Region, km as f32);
}

fn over_links(s: &Sight, put: Put<ByYear<f32>>, counts: impl Fn(Medium) -> bool, passes: impl Fn(&Link) -> f32) {
    let mut sum = ByYear::NONE;
    for (_, l) in standing(s) {
        if s.facts.way_kinds.get(l.kind).is_some_and(|k| counts(k.medium)) { sum += (ByDay::of(passes(l)).to_f64() * l.to_go_m() / 1000.0).a_year(); }
    }
    put(At::Region, sum.kept());
}
fn carried(s: &Sight, put: Put<ByYear<f32>>, counts: impl Fn(Medium) -> bool) { over_links(s, put, counts, |l| l.tonnes[0] + l.tonnes[1]); }
fn ridden(s: &Sight, put: Put<ByYear<f32>>, counts: impl Fn(Medium) -> bool) { over_links(s, put, counts, |l| l.people[0] + l.people[1]); }

/// Only of kinds that lie somewhere: a railway nobody has built carries for no price.
fn rate(s: &Sight, put: Put, counts: impl Fn(Medium) -> bool) {
    let mut there = vec![false; s.facts.way_kinds.len()];
    for (_, l) in standing(s) { if let Some(t) = there.get_mut(l.kind.index()) { *t = true; } }
    let least = s
        .board
        .rates
        .by_kind
        .iter()
        .filter(|(k, r)| there.get(k.index()) == Some(&true) && r.tonne_km > 0.0 && s.facts.way_kinds.get(*k).is_some_and(|k| counts(k.medium)))
        .map(|(_, r)| r.tonne_km)
        .min_by(f64::total_cmp);
    if let Some(v) = least { put(At::Region, v as f32); }
}
