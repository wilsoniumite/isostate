//! A way as those who go on it know it: from one town or fork to the next. Every gate, lane and
//! ford has cut it into links, some of them only a few metres long, and nobody paves a road from
//! one gate to the next. So whoever betters a way takes all of it that carries about the same.

use crate::links;
use base::*;
use board::Look;
use land::GroundWork;
use ways::{LinePlan, Link, NodeWhat, Piece, PieceWhat};

/// Links one after another, each with whether it is gone along from its first end.
pub type Chain = Vec<(LinkId, bool)>;

/// What passes on a link in a day, ten travellers for a tonne, as the ways count them.
fn load(l: &Link) -> f32 { let [tonnes, people] = l.a_day(); (tonnes + people * 0.1) as f32 }

/// The way that a link is a part of: on both sides as far as the next town, or until less than
/// half as much goes on, or more than twice as much. All of it is of one kind and one owner's.
pub fn along(look: &Look, id: LinkId) -> Chain {
    let ways = look.ways;
    let Some(first) = ways.links.get(id) else { return Vec::new() };
    let base = load(first);
    // No road has more gates than this between two towns, and a ring has no end.
    const MOST: usize = 400;
    let on_from = |at: NodeId, seen: &[(LinkId, bool)]| -> Option<(LinkId, bool)> {
        let node = &ways.nodes[at];
        if matches!(node.what, NodeWhat::Town(_)) { return None; }
        node.links
            .iter()
            .filter(|l| !seen.iter().any(|s| s.0 == **l))
            .map(|l| (*l, &ways.links[*l]))
            .filter(|(_, l)| l.closed.is_none() && l.kind == first.kind && l.owner == first.owner && l.lanes == first.lanes)
            .filter(|(_, l)| { let x = load(l); x >= base * 0.5 && x <= base * 2.0 })
            .max_by(|a, b| load(a.1).total_cmp(&load(b.1)).then(b.0.cmp(&a.0)))
            .map(|(id, l)| (id, l.ends[0] == at))
    };
    let mut out: Chain = vec![(id, true)];
    let mut at = first.ends[1];
    while out.len() < MOST {
        let Some((next, forth)) = on_from(at, &out) else { break };
        out.push((next, forth));
        at = ways.links[next].ends[if forth { 1 } else { 0 }];
    }
    let mut at = first.ends[0];
    while out.len() < MOST {
        let Some((next, forth)) = on_from(at, &out) else { break };
        // It is gone along towards the link asked for.
        out.insert(0, (next, !forth));
        at = ways.links[next].ends[if forth { 1 } else { 0 }];
    }
    out
}

/// The part of a route that such a kind of way would better, where it lies: the longest piece of
/// it without a break. None where none of it goes by what this kind can take the place of. What somebody
/// else takes a toll on is for him to better: until 1 January 2027 the whole of it was paid for and built, and on the last day he was found to own it.
pub fn of_route(look: &Look, route: &[(LinkId, bool)], kind: WayKindId) -> Option<Chain> {
    let new = look.facts.way_kinds.get(kind)?;
    let lesser = |id: LinkId| look.ways.links.get(id).is_some_and(|l| l.closed.is_none() && new.betters.contains(&l.kind) && !links::is_private(l.owner));
    let long = |c: &[(LinkId, bool)]| c.iter().map(|(l, _)| look.ways.links[*l].length_m).sum::<f64>();
    route.split(|(l, _)| !lesser(*l)).filter(|c| !c.is_empty()).max_by(|a, b| long(a).total_cmp(&long(b))).map(<[_]>::to_vec)
}

/// The steepest that any of its links is on the whole.
pub fn steepest(look: &Look, chain: &[(LinkId, bool)]) -> f64 {
    chain.iter().map(|(l, _)| &look.ways.links[*l]).filter(|l| l.length_m > 100.0).map(|l| l.climb_m[0].max(l.climb_m[1]) as f64 / l.length_m).fold(0.0, f64::max)
}

/// A plan to lay another surface, or another lane, on all of these where they lie.
pub fn in_place(look: &Look, chain: &[(LinkId, bool)], kind: WayKindId) -> Option<LinePlan> {
    let (mut line, mut level_m): (Vec<Spot>, Vec<f32>) = (Vec::new(), Vec::new());
    let mut climb_m = [0.0f32; 2];
    for (id, forth) in chain {
        let l = look.ways.links.get(*id)?;
        let mut spots: Vec<(Spot, f32)> = l.line.0.iter().copied().zip(l.level_m.iter().copied()).collect();
        let mut climb = l.climb_m;
        if !forth {
            spots.reverse();
            climb.reverse();
        }
        if line.last() == spots.first().map(|s| &s.0) { spots.remove(0); }
        line.extend(spots.iter().map(|s| s.0));
        level_m.extend(spots.iter().map(|s| s.1));
        for i in 0..2 { climb_m[i] += climb[i]; }
    }
    if line.len() < 2 { return None; }
    let line = Line(line);
    let length_m = line.length_m();
    Some(LinePlan {
        kind,
        line,
        level_m,
        pieces: vec![Piece { what: PieceWhat::Level, from_m: 0.0, to_m: length_m as f32, high_m: 0.0, material: None, by: None }],
        length_m,
        climb_m,
        work: GroundWork::default(),
        on: chain.iter().map(|c| c.0).collect(),
        in_place: true,
        via: Vec::new(),
        guess: 0.0,
    })
}

/// The links that lie today where such a plan was drawn up. Since then a gate may have cut one in
/// two, and a flood may have closed another. Empty for a plan that goes its own way.
pub fn lies_under(look: &Look, plan: &LinePlan) -> Vec<LinkId> {
    if !plan.in_place { return Vec::new(); }
    let boxes = geo::Boxed::of(&plan.line);
    let mut out = look.ways.links_in(&plan.line.bounds(), look.day);
    out.retain(|id| is_like(look, plan, *id) && is_on(look, &boxes, *id));
    out.sort_unstable();
    out
}

/// Is this link one of them? Asked of one link and hundreds of plans, most of which lie elsewhere.
pub fn is_under(look: &Look, plan: &LinePlan, id: LinkId) -> bool {
    if !plan.in_place || !is_like(look, plan, id) { return false; }
    let (l, around) = (&look.ways.links[id], plan.line.bounds());
    let stands = l.opened <= look.day && l.closed.is_none_or(|c| c > look.day);
    stands && l.line.0.windows(2).any(|w| geo::Bounds::of(w).meets(&around)) && is_on(look, &geo::Boxed::of(&plan.line), id)
}

/// Of the same medium, and no longer than the plan.
fn is_like(look: &Look, plan: &LinePlan, id: LinkId) -> bool {
    let medium = |k: WayKindId| look.facts.way_kinds.get(k).map(|k| k.medium);
    let l = &look.ways.links[id];
    medium(l.kind) == medium(plan.kind) && l.length_m <= plan.length_m * 1.01 + 5.0
}

/// Does it lie on such a line from its one end to the other?
fn is_on(look: &Look, line: &geo::Boxed, id: LinkId) -> bool {
    let l = &look.ways.links[id];
    [0.02, 0.3, 0.5, 0.7, 0.98].into_iter().all(|t| l.line.at(l.length_m * t).is_some_and(|s| line.nearest_within(s.0, 2.0).is_some()))
}
