//! What is the same in two histories.
//!
//! Numbers are given in the order in which things happen. So once two histories have parted
//! the fortieth town of one is not the fortieth of the other, though everything older than
//! the parting has one number in both. Their keys tell what is the same. Whoever lays the
//! records of two histories side by side asks here first.

use crate::{At, Figure, Sight, WHOLE};
use base::*;

/// The row over there with the same key: at the same number, or else anywhere.
pub fn same<I: Id, T, K: PartialEq>(here: &Table<I, T>, there: &Table<I, T>, id: I, key: impl Fn(&T) -> K) -> Option<I> {
    let of = key(here.get(id)?);
    if there.get(id).is_some_and(|t| key(t) == of) { return Some(id); }
    there.iter().find(|(_, t)| key(t) == of).map(|(id, _)| id)
}

/// A figure of one history as the other one numbers it. None if the other has no such town,
/// works or field. What is gone still stands in its table, so the latest sight of each
/// history answers for all the years before it.
pub fn figure(here: &Sight, there: &Sight, figure: Figure) -> Option<Figure> {
    let town = |t: TownId| if t == WHOLE { Some(t) } else { same(&here.board.towns, &there.board.towns, t, |l| l.key) };
    let group = |g: GroupId| same(&here.board.groups, &there.board.groups, g, |l| l.key);
    let at = match figure.at {
        At::Region | At::Ware(_) | At::Idea(_) => figure.at,
        At::Town(t) => At::Town(town(t)?),
        At::TownWare(t, w) => At::TownWare(town(t)?, w),
        At::TownIdea(t, i) => At::TownIdea(town(t)?, i),
        At::Between(from, to, w) => At::Between(town(from)?, town(to)?, w),
        At::Living(t, on) => At::Living(town(t)?, on),
        At::Works(w) => At::Works(same(&here.board.works, &there.board.works, w, |l| l.key)?),
        At::Group(g) => At::Group(group(g)?),
        At::GroupWant(g, w) => At::GroupWant(group(g)?, w),
        At::Bank(b) => At::Bank(same(&here.board.banks, &there.board.banks, b, |l| l.key)?),
        At::Link(l) => At::Link(same(&here.ways.links, &there.ways.links, l, |l| l.key)?),
        At::Bed(b) => At::Bed(same(&here.land.beds, &there.land.beds, b, |l| l.bed.key)?),
        // Half a field has the key of its parent and the half, wherever the hedge runs. So it
        // has to have been parted on the same day as well.
        At::Tract(t) => At::Tract(same(&here.land.tracts, &there.land.tracts, t, |l| (l.key, l.since))?),
    };
    Some(Figure { at, ..figure })
}
