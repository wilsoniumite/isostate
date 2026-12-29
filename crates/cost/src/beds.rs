//! Where somebody sleeps: one answer for whoever counts who lives in a street, in a village or on a farm (`towns`), and for whoever asks who goes along
//! when a piece of land gets another market (`people`).
//!
//! It goes by rooms and never by work. For a long time a new market was given as many people as the fields round it asked for, ten heads to a hand. In
//! eleven of fifteen towns that were watched not half of them, and in most not a sixth, had a room there: they came on paper, went on living where
//! they had always lived, and when their leases ran out all of them bid for the few rooms that there were.

use crate::rooms_in;
use base::*;
use board::{GroupLine, Look};
use books::{Leased, Terms};

/// Where somebody has his bed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
pub fn beds(look: &Look, id: GroupId) -> Vec<(Bed, f64)> {
    let Some(line) = look.board.groups.get(id) else { return Vec::new() };
    let mut out = Vec::new();
    let lives_in = line.serves.clamp(0.0, 1.0) as f64;
    in_their_own(look, id, line, 1.0 - lives_in, &mut out);
    if lives_in <= 0.0 { return out; }
    let houses: Vec<(GroupId, f64)> = look.books.is_owed(Party::Group(id)).into_iter().map(|d| look.books.deal(d)).filter(|d| d.ended.is_none()).filter_map(|d| match (d.from, &d.terms) {
        (Party::Group(of), Terms::Job { hours_a_day, .. }) => Some((of, hours_a_day.to_f64())),
        _ => None,
    }).collect();
    let hours: f64 = houses.iter().map(|h| h.1).sum();
    if hours <= 0.0 { put(&mut out, Bed::Lodged, lives_in); }
    for (of, h) in houses.into_iter().filter(|h| h.1 > 0.0) { if let Some(line) = look.board.groups.get(of) { in_their_own(look, of, line, lives_in * h / hours, &mut out); } }
    out
}

/// Those of a group who do not live in, who are so large a part of whoever is asked about.
fn in_their_own(look: &Look, id: GroupId, line: &GroupLine, part: f64, out: &mut Vec<(Bed, f64)>) {
    let who = Party::Group(id);
    let n = (line.women + line.men + line.children) as f64 * (1.0 - line.serves.clamp(0.0, 1.0) as f64);
    if part <= 0.0 { return; }
    // Never more in a room than can lie in one: `people` say who has no roof (`GroupLine::roofless`).
    let open = if n > 0.0 { (line.roofless as f64 / n).min(1.0) } else { 0.0 };
    put(out, Bed::Open, part * open);
    let mut rooms: Vec<(Bed, f64)> = Vec::new();
    for id in look.books.owes(who) {
        let deal = look.books.deal(id);
        // Families rent rooms to live in and nothing else: a shop is its firm's.
        if let (None, Terms::Lease { what: Leased::Rooms { street, rooms: n }, .. }) = (deal.ended, &deal.terms) { put(&mut rooms, Bed::Street(*street), *n as f64); }
    }
    for id in look.land.houses_of(who) {
        let Some(street) = look.land.streets.get(id).filter(|s| s.gone.is_none()) else { continue };
        for h in street.houses.iter().filter(|h| h.own > 0 && h.owner == who) { put(&mut rooms, Bed::Street(id), rooms_in(look.facts, h.build, h.storeys) * h.own as f64); }
    }
    put(&mut rooms, Bed::Farm, line.farm_rooms.max(0.0) as f64);
    let (all, roofed): (f64, f64) = (rooms.iter().map(|r| r.1).sum(), part * (1.0 - open));
    if all <= 0.0 { put(out, Bed::Lodged, roofed); }
    for (bed, n) in rooms { put(out, bed, roofed * n / all); }
}

fn put(list: &mut Vec<(Bed, f64)>, bed: Bed, n: f64) {
    if n <= 0.0 { return; }
    match list.iter_mut().find(|x| x.0 == bed) { Some(x) => x.1 += n, None => list.push((bed, n)) }
}
