//! A piece of country that somebody drew a line round. It counts as a place: what lies in it is added
//! up for the panel and over all years for a line.
//!
//! It is known by the ground it is made of, as that was cut up when the line was drawn. Before that a
//! field may have been part of a larger one, and then it counts for its share; and it may be cut again
//! afterwards. The record knows both (`Record::value` of a tract), so the line has no step where that
//! was done, and no land of another day has to know a piece that was not there yet.

use crate::figures::Points;
use base::*;
use record::{At, Figure, MeasureId, Record, Sight};
use std::collections::BTreeMap;

pub(crate) struct Area {
    /// Tells one from another, for whatever was worked out of it.
    pub number: u64,
    pub edge: Ring,
    /// The ground whose middle lies in it, without open water, and the km² of each piece.
    tracts: Vec<(TractId, f64)>,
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
    /// Out of the present, which knows every cut that was ever made. None where the line shuts nothing in.
    pub fn of(points: &[Spot], present: &Sight) -> Option<Area> {
        let mut edge: Vec<Spot> = Vec::new();
        for p in points { if edge.last().is_none_or(|l| l.far(*p) > 20.0) { edge.push(*p); } }
        if edge.len() < 3 { return None; }
        let edge = Ring(edge);
        if edge.area_m2() < 10_000.0 { return None; }
        let bounds = edge.bounds();
        let tracts: Vec<(TractId, f64)> = present.land.in_use().filter(|(_, t)| !t.is_water() && bounds.holds(t.middle) && edge.holds(t.middle)).map(|(id, t)| (id, t.area_m2 as f64 / 1.0e6)).collect();
        if tracts.is_empty() { return None; }
        let number = edge.0.iter().fold(key_of("area"), |k, s| k.and(s.x as u32 as u64).and(s.y as u32 as u64)).0;
        Some(Area { number, edge, tracts })
    }

    pub fn holds(&self, at: Spot) -> bool { self.edge.holds(at) }

    pub fn km2(&self) -> f64 { self.tracts.iter().map(|t| t.1).sum() }

    /// All sums on a day, in the order of [`SUMS`]. Where towns and works stand is read from the present.
    pub fn sums(&self, present: &Sight, record: &Record, day: Day) -> [f64; SUMS.len()] {
        let every = |key: &str| -> BTreeMap<At, f64> { MeasureId::of(key).map(|id| record.everywhere(id, At::Region, day).into_iter().map(|(at, v)| (at, f64::from(v))).collect()).unwrap_or_default() };
        let of = |key: &str, t: TractId| Figure::of(key, At::Tract(t)).and_then(|f| record.value(f, day)).map(f64::from);
        // What was one piece of ground then, and how much of it lies inside.
        let parts: Vec<(TractId, f64, f64)> = self.tracts.iter().map(|(t, km2)| (*t, (km2 / of("area", *t).unwrap_or(*km2).max(1e-9)).min(1.0), *km2)).collect();
        let add = |key: &str| parts.iter().map(|(t, share, _)| of(key, *t).unwrap_or(0.0) * share).sum::<f64>();
        let hectares = |key: &str| parts.iter().map(|(t, _, km2)| of(key, *t).unwrap_or(0.0) * km2 * 100.0).sum::<f64>();
        let mean = |key: &str| {
            let (sum, weight) = parts.iter().filter_map(|(t, _, km2)| of(key, *t).map(|v| (v * km2, km2))).fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
            if weight > 0.0 { sum / weight } else { 0.0 }
        };
        let towns = every("people");
        let in_towns: f64 = towns.iter().filter(|(at, _)| if let At::Town(t) = at { present.board.towns.get(*t).is_some_and(|l| self.holds(l.middle)) } else { false }).map(|t| t.1).sum();
        let hands = every("hands");
        let works_hands: f64 = hands
            .iter()
            .filter(|(at, _)| {
                let At::Works(w) = at else { return false };
                // The small ones without a gate of their own stand in their town.
                let Some(w) = present.board.works.get(*w) else { return false };
                w.site.and_then(|s| present.land.sites.get(s)).map(|s| s.gate).or(present.board.towns.get(w.town).map(|t| t.middle)).is_some_and(|at| self.holds(at))
            })
            .map(|h| h.1)
            .sum();
        [add("country_people") + in_towns, in_towns, hectares("fields"), hectares("grass"), hectares("woods"), add("field_hands"), works_hands, add("herds"), mean("rent")]
    }

    /// The same over all that is written down. Reads every page, so it is for a thread of its own.
    pub fn lines(&self, present: &Sight, record: &Record) -> Vec<Points> {
        let days: Vec<Day> = record::Figure::of("all_people", At::Region).map_or(Vec::new(), |f| record.line(f).into_iter().map(|p| p.0).collect());
        let mut out: Vec<Points> = vec![Vec::with_capacity(days.len()); SUMS.len()];
        for day in days { for (line, v) in out.iter_mut().zip(self.sums(present, record, day)) { line.push((day, Some(v as f32))); } }
        out
    }
}
