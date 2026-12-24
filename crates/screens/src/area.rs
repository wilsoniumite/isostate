//! A piece of country that somebody drew a line round. It counts as a place: what lies in it is added
//! up for the panel and over all years for a line.
//!
//! It is known by the ground it is made of. A field that was cut in two since counts for the part that
//! lies inside, so the line has no step where that was done.

use crate::figures::Points;
use base::*;
use record::{At, MeasureId, Record, Sight};
use std::collections::BTreeMap;

pub(crate) struct Area {
    /// Tells one from another, for whatever was worked out of it.
    pub number: u64,
    pub edge: Ring,
    /// The ground whose middle lies in it, without open water.
    pub tracts: Vec<TractId>,
}

/// What is added up, by the words for each, and what it is counted in.
pub(crate) const SUMS: [(&str, Unit); 9] = [
    ("area.people", Unit::Count),
    ("area.in_towns", Unit::Count),
    ("area.fields", Unit::Hectares),
    ("area.grass", Unit::Hectares),
    ("area.woods", Unit::Hectares),
    ("area.hands", Unit::Count),
    ("area.works_hands", Unit::Count),
    ("area.herds", Unit::Count),
    ("area.rent", Unit::PoundsAHectare),
];

impl Area {
    /// None where the line shuts nothing in.
    pub fn of(points: &[Spot], sight: &Sight) -> Option<Area> {
        let mut edge: Vec<Spot> = Vec::new();
        for p in points { if edge.last().is_none_or(|l| l.far(*p) > 20.0) { edge.push(*p); } }
        if edge.len() < 3 { return None; }
        let edge = Ring(edge);
        if edge.area_m2() < 10_000.0 { return None; }
        let bounds = edge.bounds();
        let tracts: Vec<TractId> = sight.land.in_use().filter(|(_, t)| !t.is_water() && bounds.holds(t.middle) && edge.holds(t.middle)).map(|t| t.0).collect();
        if tracts.is_empty() { return None; }
        let number = edge.0.iter().fold(key_of("area"), |k, s| k.and(s.x as u32 as u64).and(s.y as u32 as u64)).0;
        Some(Area { number, edge, tracts })
    }

    pub fn holds(&self, at: Spot) -> bool { self.edge.holds(at) }

    /// All sums on a day, in the order of [`SUMS`].
    pub fn sums(&self, sight: &Sight, record: &Record, day: Day) -> [f64; SUMS.len()] {
        let every = |key: &str| -> BTreeMap<At, f64> { MeasureId::of(key).map(|id| record.everywhere(id, At::Region, day).into_iter().map(|(at, v)| (at, f64::from(v))).collect()).unwrap_or_default() };
        let km2 = every("area");
        // What was one piece of ground then, and how much of it lies inside.
        let mut then: BTreeMap<TractId, f64> = BTreeMap::new();
        for t in &self.tracts { *then.entry(sight.land.as_of(*t, day)).or_default() += sight.land.tracts[*t].area_m2 as f64 / 1.0e6; }
        let parts: Vec<(At, f64, f64)> = then
            .into_iter()
            .map(|(t, inside)| {
                let whole = km2.get(&At::Tract(t)).copied().unwrap_or(inside).max(1e-9);
                (At::Tract(t), (inside / whole).min(1.0), inside)
            })
            .collect();
        let add = |key: &str| { let all = every(key); parts.iter().map(|(at, share, _)| all.get(at).copied().unwrap_or(0.0) * share).sum::<f64>() };
        let hectares = |key: &str| { let all = every(key); parts.iter().map(|(at, _, km2)| all.get(at).copied().unwrap_or(0.0) * km2 * 100.0).sum::<f64>() };
        let mean = |key: &str| {
            let all = every(key);
            let (sum, weight) = parts.iter().filter_map(|(at, _, km2)| all.get(at).map(|v| (v * km2, km2))).fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
            if weight > 0.0 { sum / weight } else { 0.0 }
        };
        let towns = every("people");
        let in_towns: f64 = towns.iter().filter(|(at, _)| if let At::Town(t) = at { sight.board.towns.get(*t).is_some_and(|l| self.holds(l.middle)) } else { false }).map(|t| t.1).sum();
        let hands = every("hands");
        let works_hands: f64 = hands
            .iter()
            .filter(|(at, _)| {
                let At::Works(w) = at else { return false };
                // The small ones without a gate of their own stand in their town.
                let Some(w) = sight.board.works.get(*w) else { return false };
                w.site.and_then(|s| sight.land.sites.get(s)).map(|s| s.gate).or(sight.board.towns.get(w.town).map(|t| t.middle)).is_some_and(|at| self.holds(at))
            })
            .map(|h| h.1)
            .sum();
        [add("country_people") + in_towns, in_towns, hectares("fields"), hectares("grass"), hectares("woods"), add("field_hands"), works_hands, add("herds"), mean("rent")]
    }

    /// The same over all that is written down. Reads every page, so it is for a thread of its own.
    pub fn lines(&self, sight: &Sight, record: &Record) -> Vec<Points> {
        let days: Vec<Day> = record::Figure::of("all_people", At::Region).map_or(Vec::new(), |f| record.line(f).into_iter().map(|p| p.0).collect());
        let mut out: Vec<Points> = vec![Vec::with_capacity(days.len()); SUMS.len()];
        for day in days { for (line, v) in out.iter_mut().zip(self.sums(sight, record, day)) { line.push((day, Some(v as f32))); } }
        out
    }
}
