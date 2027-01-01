//! A journey from town to town in its parts. A route names the links that it goes along and says nothing of what lies
//! between them: where no way leads one goes over open ground. Whoever draws a journey or shares out its hours needs
//! both. With the links alone a line lay in pieces in the middle of the land, and the town at the far end of a walk of
//! thirty hours was no hour away.

use base::*;
use ways::{Route, Ways};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leg {
    /// Along a link, and whether from its first end to its second.
    Link(LinkId, bool),
    Open(NodeId, NodeId),
}

pub(crate) fn legs(ways: &Ways, route: &Route, from: NodeId, to: NodeId) -> Vec<Leg> {
    let mut out = Vec::with_capacity(route.links.len() + 2);
    let mut at = from;
    for (id, forth) in &route.links {
        let Some(l) = ways.links.get(*id) else { continue };
        let [a, b] = if *forth { l.ends } else { [l.ends[1], l.ends[0]] };
        if a != at { out.push(Leg::Open(at, a)); }
        out.push(Leg::Link(*id, *forth));
        at = b;
    }
    if at != to { out.push(Leg::Open(at, to)); }
    out
}
