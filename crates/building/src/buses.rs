//! Buses along the streets of a town.
//!
//! No rails and nobody's leave are needed for them: the road is there, and the town's carriers have
//! vehicles with seats. Once a month they look along the roads that run out from the middle: who lives
//! near them and too far out to walk, and would a seat cost him less than his feet do? Where that fills
//! a good part of one vehicle that goes up and down all day, one does; and where there are more, more.
//! That is all there is to a bus. So the first goes where people are paid enough for an hour to be worth
//! a fare, on whatever wheels there are by then, and where a tram runs it finds nobody.
//!
//! **What it changes.** `trade` sends the vehicles out, hires who drives them and buys what they burn
//! (`Board::buses`). Whoever rides pays for his seat, by the week. `towns` reckons a kilometre along such
//! a road by the seat and not on foot, so homes are built further out along it. Without a bus a road
//! brings nobody faster to work who has nothing to ride on.

use crate::trams::{Rides, Tram, lives};
use crate::{Building, given, prices, roads};
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use facts::Medium;
use std::collections::{BTreeMap, BTreeSet};

impl Building {
    pub(crate) fn run_buses(&mut self, look: &Look, tray: &mut Tray) {
        for (town, line) in look.board.towns_alive().filter(|(_, t)| t.is_town()) {
            if !look.turn(line.key, 30, "who rides on the bus") { continue; }
            let new = self.count_buses(look, town);
            let had = self.buses.iter().any(|b| b.town == town);
            self.buses.retain(|b| b.town != town);
            if !had && let Some(first) = new.iter().max_by(|a, b| a.km.total_cmp(&b.km)) {
                let riders: f64 = new.iter().map(|b| b.riders as f64).sum();
                tray.tell(Happening {
                    day: look.day,
                    what: What::WayOpened,
                    of: first.links.iter().map(|l| Thing::Link(*l)).chain([Thing::Town(town)]).collect(),
                    at: Some(line.middle),
                    said: Said::new("building.told.buses").with(Arg::Town(town)).with(Arg::Number(riders, Unit::Count)),
                    because: None,
                    weight: 2.0,
                });
            }
            self.buses.extend(new);
        }
        // A town that is gone has none, nor has a road that is closed.
        self.buses.retain(|b| prices::stands(look, b.town) && b.links.iter().all(|l| look.ways.links.get(*l).is_some_and(|l| l.closed.is_none())));
        // Each road pays on a weekday of its own, whichever other town has just counted its riders anew.
        for b in &self.buses {
            if b.links.first().is_some_and(|l| (l.0 % 7) as i32 == look.day.of_week()) { self.fares(look, tray, b); }
        }
    }

    /// The roads of a town on which it pays to run a bus today, and who rides.
    fn count_buses(&self, look: &Look, town: TownId) -> Vec<Tram> {
        let Some(here) = look.board.towns.get(town) else { return Vec::new() };
        let (near, winds) = (look.given(&given::TRAM_NEAR_M), look.given(&given::WINDS));
        let mut homes = lives(look, town);
        let heads = here.people as f64 / homes.iter().map(|l| l.homes).sum::<f64>().max(1.0);
        for l in self.trams.iter().filter(|t| t.town == town).flat_map(|t| &t.links).filter_map(|l| look.ways.links.get(*l)) { homes.retain(|h| l.line.nearest_within(h.at, near).is_none()); }
        let far = homes.iter().map(|h| h.at.far(here.middle)).fold(0.0, f64::max);
        if far < look.given(&given::TRAM_FROM_KM) * 1000.0 { return Vec::new(); }

        // The roads on which a seat costs less than one's feet, from the middle outward, as far as the
        // town goes.
        let (hour, feet) = (roads::travellers_hour(look, town), cost::about_km(look, town, prices::common(look, town).map_or(0.0, |c| c.1)));
        let rides_by = |kind: WayKindId| {
            let k = look.facts.way_kinds.get(kind).filter(|k| k.medium == Medium::Road)?;
            let rate = roads::rate(look, town, kind).filter(|r| r.hours_km > 0.0 && r.person(hour) < feet)?;
            // What one vehicle does in a day, half of it at the stops.
            let day = k.carriers.iter().filter(|c| c.seats > 0.0 && prices::knows(look, town, &c.knows)).map(|c| c.seats * c.km_an_hour * c.hours_a_day / 2.0).fold(0.0, f64::max);
            Some((rate, day)).filter(|r| r.1 > 0.0)
        };
        let box_ = base::geo::Bounds::of(&[here.middle]).grown(far + near);
        let roads: Vec<(LinkId, &ways::Link, f64)> = look.ways.links_in(&box_, look.day).into_iter().filter_map(|id| { let l = &look.ways.links[id]; Some((id, l, rides_by(l.kind)?.1)) }).collect();
        let mut nodes: BTreeSet<NodeId> = BTreeSet::new();
        let mut on: BTreeMap<LinkId, usize> = BTreeMap::new();
        loop {
            let before = on.len();
            for (i, (id, l, _)) in roads.iter().enumerate() {
                let joins = l.line.nearest_within(here.middle, near).is_some() || l.ends.iter().any(|n| nodes.contains(n));
                if !joins || on.contains_key(id) { continue; }
                on.insert(*id, i);
                nodes.extend(l.ends.iter().filter(|n| look.ways.nodes.get(**n).is_some_and(|n| n.at.far(here.middle) < far)));
            }
            if on.len() == before { break; }
        }

        let a_day = 2.0 * look.given(&given::TOWN_TRIPS) / calendar::DAYS_IN_YEAR as f64;
        let mut by_road: BTreeMap<LinkId, Rides> = BTreeMap::new();
        for h in &homes {
            let Some((id, _)) = on.iter().filter_map(|(id, i)| Some((*id, roads[*i].1.line.nearest_within(h.at, near)?.2))).min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))) else { continue };
            let km = h.at.far(here.middle) / 1000.0 * winds;
            let n = h.homes * heads * a_day * crate::trams::would_ride(look, km);
            let r = by_road.entry(id).or_default();
            (r.a_day, r.km) = (r.a_day + n, r.km + n * km);
        }
        // One vehicle for the whole town is the least there can be.
        let all: f64 = by_road.values().map(|r| r.km).sum();
        let one = by_road.keys().map(|id| roads[on[id]].2).fold(0.0, f64::max);
        if one <= 0.0 || all < one * look.given(&given::BUS_FILLS) { return Vec::new(); }
        by_road.into_iter().filter(|r| r.1.km > 0.0).map(|(id, r)| Tram { town, links: vec![id], since: look.day, riders: r.a_day as f32, km: r.km as f32, lean: 0 }).collect()
    }
}
