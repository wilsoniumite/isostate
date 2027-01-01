//! What a room lets for beside what one costs to build, as whoever walks along a street reckons it: the
//! figures from which every row of houses begins, for whoever asks why so many are begun or so few.

use crate::homes::Home;
use crate::today::{self, Today};
use crate::{Towns, streets};
use base::*;
use board::{Look, ProjectState, ProjectWhat};

/// Rooms and pounds of the streets of one town, today. Pounds of rent and of upkeep are by the year.
#[derive(Clone, Copy, Debug, Default)]
pub struct RoomsPay {
    /// Rooms, those of them in which nobody lives, and rooms that somebody would take at the old rents and
    /// has not got.
    pub rooms: f64,
    pub empty: f64,
    pub lacking: f64,
    /// Rooms in houses that are being built: those that go forward, those at a stand, and those that wait for
    /// coin, for goods or for ground; those in rows that were given up; and how many of all these a builder
    /// counts with.
    pub rising: f64,
    pub still: f64,
    pub waiting: f64,
    pub given_up: f64,
    pub counted: f64,
    /// What a room is let for, as a builder counts with it; the mean of three years; and what it would have to be let for, the usual one of these streets,
    /// so that a house at the edge pays. The tenant's fire is in none of the three.
    pub rent: f64,
    pub slow: f64,
    pub pays_from: f64,
    /// Of the house that costs least a year at the edge: its kind, its rooms, pounds to build one room of it,
    /// to keep that room, what a tenant gives more for it than for the usual room, months until it stands,
    /// and what one more such room is worth to its builder on the day he begins.
    pub best: Option<BuildId>,
    pub each: f64,
    pub costs: f64,
    pub keep: f64,
    pub better: f64,
    pub months: f64,
    pub worth: f64,
    /// What he would wait for longer than he is content to, and for how many months.
    pub waits: Option<(GoodId, f64)>,
}

impl Towns {
    /// What building a room to let would bring in each town that stands, for `iso-run housing`.
    pub fn rooms_pay(&self, look: &Look) -> Vec<(TownId, RoomsPay)> {
        let today = Today::of(self, look);
        let mut all: Vec<(TownId, RoomsPay)> = Vec::new();
        for (id, t) in self.towns.iter().filter(|(id, t)| t.stands() && today::posted(look, *id)) {
            let rate = today.rate(look, id);
            let seen = today::seen(look, id, today.wares.home);
            let rent = streets::rent_of_a_room(look, &today, id, t, false).unwrap_or(0.0);
            let [rooms, empty] = t.stock(false);
            let mut x = RoomsPay {
                rooms: rooms as f64,
                empty: empty as f64,
                lacking: streets::lacking(look, id, &today, false),
                counted: today.rising.get(id.index()).map_or(0.0, |r| r[0]),
                rent,
                slow: seen.slow.map_or(0.0, |p| p.to_f64() * 12.0),
                // The curve has his fire in it, and is of a room at the edge, from which the ways are longer.
                pays_from: (t.curve.edge_room - t.usual_warm + t.usual_saves) as f64,
                ..RoomsPay::default()
            };
            let least = |a: &&Home, b: &&Home| a.a_year(rate).total_cmp(&b.a_year(rate));
            if let Some(h) = t.homes.iter().min_by(least) {
                let better = t.better(false, h.warm as f64, 0.0);
                let room = streets::rooms_after(look, &today, id, t, false, rent, h.rooms as f64);
                let months = today.takes_months(id, h);
                let hope = streets::hope(look.givens, h, months, room + better, 0.0, 0.0, rate);
                (x.best, x.each, x.costs, x.keep) = (Some(h.build), h.rooms as f64, h.cost as f64 / h.rooms as f64, h.keep as f64 / h.rooms as f64);
                (x.better, x.months, x.worth) = (better, months, hope.worth() / h.rooms as f64);
                x.waits = streets::waits_for(look, &today, id, h, false);
            }
            all.push((id, x));
        }
        let lane = |s: StreetId| self.streets.get(s).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_some());
        let rooms = |build: BuildId, storeys: u8, count: u32| cost::rooms_in(look.facts, build, storeys) * count as f64;
        for (_, p) in look.board.projects_alive() {
            let ProjectWhat::Homes { build, count, storeys, street, .. } = p.what else { continue };
            if street.is_some_and(lane) { continue; }
            let Some((_, x)) = all.iter_mut().find(|x| x.0 == p.town) else { continue };
            let n = rooms(build, storeys, count);
            match p.state {
                ProjectState::Rising => x.rising += n,
                ProjectState::Stopped => x.still += n,
                ProjectState::Waiting => x.waiting += n,
                ProjectState::Finished | ProjectState::GivenUp => {}
            }
        }
        for w in look.board.half_built.iter().filter(|w| !lane(w.street)) {
            let Some(town) = look.land.streets.get(w.street).map(|s| s.town) else { continue };
            if let Some((_, x)) = all.iter_mut().find(|x| x.0 == town) { x.given_up += rooms(w.build, w.storeys, w.count); }
        }
        all
    }
}
