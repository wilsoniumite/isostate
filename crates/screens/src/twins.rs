//! What is the same in two histories.
//!
//! Numbers are given in the order in which things happen. So once two histories have parted
//! the fortieth town of one is not the fortieth of the other, though everything older than
//! the parting has one number in both. Their keys tell what is the same. The rule itself, and
//! what it says of figures, stands in `record::twins`; here is what can be chosen.

use board::Thing;
use record::Sight;
use record::twins::same;

/// A thing of one history as the other one numbers it. What the facts name has one number
/// everywhere.
pub(crate) fn thing(here: &Sight, there: &Sight, thing: Thing) -> Option<Thing> {
    let (b, o) = (&here.board, &there.board);
    let (l, m) = (&here.land, &there.land);
    Some(match thing {
        Thing::Town(t) => Thing::Town(same(&b.towns, &o.towns, t, |x| x.key)?),
        Thing::Village(v) => Thing::Village(same(&b.villages, &o.villages, v, |x| x.key)?),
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
        Thing::Heap(h) => Thing::Heap(same(&l.heaps, &m.heaps, h, |x| x.key)?),
        Thing::Reach(r) => Thing::Reach(same(&l.reaches, &m.reaches, r, |x| x.key)?),
        Thing::Lake(k) => Thing::Lake(same(&l.lakes, &m.lakes, k, |x| x.key)?),
        Thing::Link(w) => Thing::Link(same(&here.ways.links, &there.ways.links, w, |x| x.key)?),
        Thing::Region | Thing::State | Thing::Good(_) | Thing::Recipe(_) | Thing::Idea(_) | Thing::Law(_) | Thing::Trade(_) | Thing::Want(_) | Thing::WayKind(_) | Thing::Plant(_) | Thing::Animal(_) => thing,
    })
}

/// Has nothing that number yet? In a history that is lived again it will be given again.
pub(crate) fn is_to_come(sight: &Sight, thing: Thing) -> bool {
    let (b, l) = (&sight.board, &sight.land);
    match thing {
        Thing::Town(t) => b.towns.get(t).is_none(),
        Thing::Village(v) => b.villages.get(v).is_none(),
        Thing::Works(w) => b.works.get(w).is_none(),
        Thing::Firm(f) => b.firms.get(f).is_none(),
        Thing::Group(g) => b.groups.get(g).is_none(),
        Thing::Bank(k) => b.banks.get(k).is_none(),
        Thing::Project(p) => b.projects.get(p).is_none(),
        Thing::Tract(t) => l.tracts.get(t).is_none(),
        Thing::Site(s) => l.sites.get(s).is_none(),
        Thing::Street(s) => l.streets.get(s).is_none(),
        Thing::Bed(d) => l.beds.get(d).is_none(),
        Thing::Heap(h) => l.heaps.get(h).is_none(),
        Thing::Lake(k) => l.lakes.get(k).is_none(),
        Thing::Link(w) => sight.ways.links.get(w).is_none(),
        _ => false,
    }
}
