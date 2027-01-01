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
    strung(route.links.iter().filter_map(|(id, forth)| Some((*id, *forth, ways.links.get(*id)?.ends))), from, to)
}

/// Links in the order in which they are gone along, with what lies between where one ends and the next begins.
fn strung(links: impl Iterator<Item = (LinkId, bool, [NodeId; 2])>, from: NodeId, to: NodeId) -> Vec<Leg> {
    let mut out = Vec::new();
    let mut at = from;
    for (id, forth, ends) in links {
        let [a, b] = if forth { ends } else { [ends[1], ends[0]] };
        if a != at { out.push(Leg::Open(at, a)); }
        out.push(Leg::Link(id, forth));
        at = b;
    }
    if at != to { out.push(Leg::Open(at, to)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// He walks to the first road, over a pass to the second, goes down that from its second end, and is there.
    #[test]
    fn a_journey_has_its_walks() {
        let n = NodeId;
        let links = [(LinkId(5), true, [n(1), n(2)]), (LinkId(7), false, [n(4), n(3)])];
        let way = [Leg::Open(n(0), n(1)), Leg::Link(LinkId(5), true), Leg::Open(n(2), n(3)), Leg::Link(LinkId(7), false)];
        assert_eq!(strung(links.into_iter(), n(0), n(4)), way);
        assert_eq!(strung(std::iter::empty(), n(0), n(4)), [Leg::Open(n(0), n(4))]);
    }
}
