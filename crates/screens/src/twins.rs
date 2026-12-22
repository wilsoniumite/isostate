//! What is the same in two histories.
//!
//! Numbers are given in the order in which things happen. So once two histories have parted
//! the fortieth town of one is not the fortieth of the other, though everything older than
//! the parting has one number in both. Their keys tell what is the same.

use base::*;
use board::Thing;
use record::{At, Figure, Sight, WHOLE};

/// The row over there with the same key: at the same number, or else anywhere.
fn same<I: Id, T, K: PartialEq>(here: &Table<I, T>, there: &Table<I, T>, id: I, key: impl Fn(&T) -> K) -> Option<I> {
    let of = key(here.get(id)?);
    if there.get(id).is_some_and(|t| key(t) == of) { return Some(id); }
    there.iter().find(|(_, t)| key(t) == of).map(|(id, _)| id)
}

/// A figure of one history as the other one numbers it.
pub(crate) fn figure(here: &Sight, there: &Sight, figure: Figure) -> Option<Figure> {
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
        At::Tract(t) => At::Tract(same(&here.land.tracts, &there.land.tracts, t, |l| (l.key, l.since))?),
    };
    Some(Figure { at, ..figure })
}

/// A thing of one history as the other one numbers it. What the facts name has one number
/// everywhere.
pub(crate) fn thing(here: &Sight, there: &Sight, thing: Thing) -> Option<Thing> {
    let (b, o) = (&here.board, &there.board);
    let (l, m) = (&here.land, &there.land);
    Some(match thing {
        Thing::Town(t) => Thing::Town(same(&b.towns, &o.towns, t, |x| x.key)?),
        Thing::Works(w) => Thing::Works(same(&b.works, &o.works, w, |x| x.key)?),
        Thing::Firm(f) => Thing::Firm(same(&b.firms, &o.firms, f, |x| x.key)?),
        Thing::Group(g) => Thing::Group(same(&b.groups, &o.groups, g, |x| x.key)?),
        Thing::Bank(k) => Thing::Bank(same(&b.banks, &o.banks, k, |x| x.key)?),
        Thing::Project(p) => Thing::Project(same(&b.projects, &o.projects, p, |x| x.key)?),
        // Half a field has the key of its parent and the half, wherever the hedge runs. So it
        // has to have been parted on the same day as well.
        Thing::Tract(t) => Thing::Tract(same(&l.tracts, &m.tracts, t, |x| (x.key, x.since))?),
        Thing::Site(s) => Thing::Site(same(&l.sites, &m.sites, s, |x| x.key)?),
        Thing::Street(s) => Thing::Street(same(&l.streets, &m.streets, s, |x| x.key)?),
        Thing::Bed(d) => Thing::Bed(same(&l.beds, &m.beds, d, |x| x.bed.key)?),
        Thing::Reach(r) => Thing::Reach(same(&l.reaches, &m.reaches, r, |x| x.key)?),
        Thing::Lake(k) => Thing::Lake(same(&l.lakes, &m.lakes, k, |x| x.key)?),
        Thing::Link(w) => Thing::Link(same(&here.ways.links, &there.ways.links, w, |x| x.key)?),
        _ => thing,
    })
}

/// Has nothing that number yet? In a history that is lived again it will be given again.
pub(crate) fn is_to_come(sight: &Sight, thing: Thing) -> bool {
    let (b, l) = (&sight.board, &sight.land);
    match thing {
        Thing::Town(t) => b.towns.get(t).is_none(),
        Thing::Works(w) => b.works.get(w).is_none(),
        Thing::Firm(f) => b.firms.get(f).is_none(),
        Thing::Group(g) => b.groups.get(g).is_none(),
        Thing::Bank(k) => b.banks.get(k).is_none(),
        Thing::Project(p) => b.projects.get(p).is_none(),
        Thing::Tract(t) => l.tracts.get(t).is_none(),
        Thing::Site(s) => l.sites.get(s).is_none(),
        Thing::Street(s) => l.streets.get(s).is_none(),
        Thing::Link(w) => sight.ways.links.get(w).is_none(),
        _ => false,
    }
}
