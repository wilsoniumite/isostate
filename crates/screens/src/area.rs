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
use std::sync::atomic::{AtomicU64, Ordering};

/// So many were made since the program began.
static MADE: AtomicU64 = AtomicU64::new(0);

pub(crate) struct Area {
    /// Tells one from another, for whatever was worked out of it: also from the same edge laid over another history.
    pub number: u64,
    pub edge: Ring,
    /// The ground whose middle lies in it, without open water, and the km² of each piece.
    tracts: Vec<(TractId, f64)>,
    /// The towns that it takes in, and of each the part whose houses stand inside: a line may run
    /// through the middle of one.
    towns: BTreeMap<TownId, f64>,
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
        // Street by street, each by its houses. The lanes of villages are part of the country.
        let mut homes: BTreeMap<TownId, [f64; 2]> = BTreeMap::new();
        for (_, s) in present.land.streets.iter().filter(|(id, s)| s.gone.is_none() && !s.houses.is_empty() && present.board.lane_of.get(*id).copied().flatten().is_none()) {
            let Some((middle, _)) = s.line.at(s.line.length_m() / 2.0) else { continue };
            let houses: f64 = s.houses.iter().map(|h| f64::from(h.count)).sum();
            let of = homes.entry(s.town).or_default();
            of[1] += houses;
            if edge.holds(middle) { of[0] += houses; }
        }
        let part = |(id, t): (TownId, &board::TownLine)| {
            let share = homes.get(&id).filter(|h| h[1] > 0.0).map_or(if edge.holds(t.middle) { 1.0 } else { 0.0 }, |h| h[0] / h[1]);
            (share > 0.0).then_some((id, share))
        };
        let towns = present.board.towns_alive().filter_map(part).collect();
        Some(Area { number: MADE.fetch_add(1, Ordering::Relaxed), edge, tracts, towns })
    }

    pub fn holds(&self, at: Spot) -> bool { self.edge.holds(at) }

    /// The towns in it, each with the part of its houses that stands inside.
    pub fn towns(&self) -> impl Iterator<Item = (TownId, f64)> + '_ { self.towns.iter().map(|t| (*t.0, *t.1)) }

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
        let inside = |t: TownId| self.towns.get(&t).copied().unwrap_or(0.0);
        let in_towns: f64 = towns.iter().map(|(at, n)| if let At::Town(t) = at { n * inside(*t) } else { 0.0 }).sum();
        let hands = every("hands");
        let works_hands: f64 = hands
            .iter()
            .map(|(at, n)| {
                let Some(w) = (if let At::Works(w) = at { present.board.works.get(*w) } else { None }) else { return 0.0 };
                match w.site.and_then(|s| present.land.sites.get(s)) {
                    Some(s) => if self.holds(s.gate) { *n } else { 0.0 },
                    // The small ones without a gate of their own stand all over their town.
                    None => n * inside(w.town),
                }
            })
            .sum();
        [add("country_people") + in_towns, in_towns, hectares("fields"), hectares("grass"), hectares("woods"), add("field_hands"), works_hands, add("herds"), mean("rent")]
    }

    /// The same over all that is written down. Reads every page, so it is for a thread of its own.
    pub fn lines(&self, present: &Sight, record: &Record) -> Vec<Points> {
        // One kind of point from end to end: where the first years have no months left, the years.
        let years = record.drawn_by_years(None).then(|| record.by_years());
        let record = years.as_ref().unwrap_or(record);
        let days: Vec<Day> = record::Figure::of("all_people", At::Region).map_or(Vec::new(), |f| record.line(f).into_iter().map(|p| p.0).collect());
        let mut out: Vec<Points> = vec![Vec::with_capacity(days.len()); SUMS.len()];
        for day in days { for (line, v) in out.iter_mut().zip(self.sums(present, record, day)) { line.push((day, Some(v as f32))); } }
        out
    }
}
