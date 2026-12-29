//! Where somebody sleeps: one answer for whoever counts who lives in a street, in a village or on a farm (`towns`), and for whoever asks who goes along
//! when a piece of land gets another market (`people`).
//!
//! It goes by rooms and never by work. For a long time a new market was given as many people as the fields round it asked for, ten heads to a hand. In
//! eleven of fifteen towns that were watched not half of them, and in most not a sixth, had a room there: they came on paper, went on living where
//! they had always lived, and when their leases ran out all of them bid for the few rooms that there were.

use rayon::prelude::*;
use crate::rooms_in;
use base::*;
use board::{GroupLine, Look};
use books::{Leased, Terms};
use std::collections::BTreeMap;

/// Where somebody has his bed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bed {
    /// In a street or a lane, in rooms that they rent there or in a house of their own.
    Street(StreetId),
    /// In a house on the farms of their town.
    Farm,
    /// With others who live as they do: they have a roof, and no room.
    Lodged,
    /// They have no roof at all.
    Open,
}

/// Where the people of a group sleep, and how large a part of all of them does so there. Whoever lives in is with the houses in which he serves, by the hours for
/// which each of them keeps him.
pub fn beds(look: &Look, id: GroupId) -> Vec<(Bed, f64)> { Sleeps::of(look).beds(id) }

/// The same for whoever asks for many groups on one evening: half a town may keep the same maids, and nobody goes through its leases twice.
pub struct Sleeps<'a> { look: &'a Look<'a>, own: BTreeMap<GroupId, Own> }

/// Of those of a group who do not live in, the part without a roof, and in how many rooms the others live where and in all.
struct Own { open: f64, rooms: Vec<(Bed, f64)>, all: f64 }

impl<'a> Sleeps<'a> {
    pub fn of(look: &'a Look<'a>) -> Sleeps<'a> { Sleeps { look, own: BTreeMap::new() } }

    /// Whoever will ask for all of a town has them looked up side by side: each goes through leases of its own.
    pub fn look_up(&mut self, ids: &[GroupId]) {
        let look = self.look;
        self.own.extend(ids.par_iter().filter_map(|id| Some((*id, Own::of(look, *id, look.board.groups.get(*id)?)))).collect::<Vec<_>>());
    }

    pub fn beds(&mut self, id: GroupId) -> Vec<(Bed, f64)> {
        let look = self.look;
        let Some(line) = look.board.groups.get(id) else { return Vec::new() };
        let mut out = List::default();
        let lives_in = line.serves.clamp(0.0, 1.0) as f64;
        self.in_their_own(id, line, 1.0 - lives_in, &mut out);
        if lives_in <= 0.0 { return out.beds; }
        let houses: Vec<(GroupId, f64)> = look.books.is_owed(Party::Group(id)).into_iter().map(|d| look.books.deal(d)).filter(|d| d.ended.is_none()).filter_map(|d| match (d.from, &d.terms) {
            (Party::Group(of), Terms::Job { hours_a_day, .. }) => Some((of, hours_a_day.to_f64())),
            _ => None,
        }).collect();
        let hours: f64 = houses.iter().map(|h| h.1).sum();
        if hours <= 0.0 { out.put(Bed::Lodged, lives_in); }
        for (of, h) in houses.into_iter().filter(|h| h.1 > 0.0) { if let Some(line) = look.board.groups.get(of) { self.in_their_own(of, line, lives_in * h / hours, &mut out); } }
        out.beds
    }

    /// Those of a group who do not live in, who are so large a part of whoever is asked about.
    fn in_their_own(&mut self, id: GroupId, line: &GroupLine, part: f64, out: &mut List) {
        if part <= 0.0 { return; }
        let look = self.look;
        let own = self.own.entry(id).or_insert_with(|| Own::of(look, id, line));
        out.put(Bed::Open, part * own.open);
        let roofed = part * (1.0 - own.open);
        if own.all <= 0.0 { out.put(Bed::Lodged, roofed); }
        for (bed, n) in &own.rooms { out.put(*bed, roofed * n / own.all); }
    }
}

impl Own {
    fn of(look: &Look, id: GroupId, line: &GroupLine) -> Own {
        let who = Party::Group(id);
        let n = (line.women + line.men + line.children) as f64 * (1.0 - line.serves.clamp(0.0, 1.0) as f64);
        // Never more in a room than can lie in one: `people` say who has no roof (`GroupLine::roofless`).
        let open = if n > 0.0 { (line.roofless as f64 / n).min(1.0) } else { 0.0 };
        let mut rooms = List::default();
        for id in look.books.owes(who) {
            let deal = look.books.deal(id);
            // Families rent rooms to live in and nothing else: a shop is its firm's.
            if let (None, Terms::Lease { what: Leased::Rooms { street, rooms: n }, .. }) = (deal.ended, &deal.terms) { rooms.put(Bed::Street(*street), *n as f64); }
        }
        for id in look.land.houses_of(who) {
            let Some(street) = look.land.streets.get(id).filter(|s| s.gone.is_none()) else { continue };
            for h in street.houses.iter().filter(|h| h.own > 0 && h.owner == who) { rooms.put(Bed::Street(id), rooms_in(look.facts, h.build, h.storeys) * h.own as f64); }
        }
        rooms.put(Bed::Farm, line.farm_rooms.max(0.0) as f64);
        Own { open, all: rooms.beds.iter().map(|r| r.1).sum(), rooms: rooms.beds }
    }
}

/// Beds in the order in which they were found, each once. A group rents in hundreds of lanes, so each knows its place in the list.
#[derive(Default)]
struct List { beds: Vec<(Bed, f64)>, at: BTreeMap<Bed, usize> }

impl List {
    fn put(&mut self, bed: Bed, n: f64) {
        if n <= 0.0 { return; }
        let i = *self.at.entry(bed).or_insert(self.beds.len());
        if i == self.beds.len() { self.beds.push((bed, 0.0)); }
        self.beds[i].1 += n;
    }
}
