//! One route, from any spot to any other, for a question with one answer: a works that
//! looks for its place, settlers on their way, a player who points at two spots.
//!
//! Off the ways it goes over open ground. A road, a path and a river can be come upon
//! anywhere; a railway, a pipe and a wire only where they have a node.

use crate::fares::Fares;
use crate::given::*;
use crate::ground::wade_km;
use crate::pack::{OPEN, Weight, weigh_link};
use crate::queue::whole;
use crate::relief::{BEYOND, Over, Relief, WET};
use crate::sweep::{Join, Swept, on_foot, onto_net};
use crate::{Rates, Route, Trip, Ways};
use base::geo::Bounds;
use base::*;
use facts::{Catalogue, Travels};
use land::Land;

/// A place on a link that a load can be brought to, or taken from.
struct Upon { link: LinkId, along: f64, join: Join }

struct Beside { corners: Vec<Join>, between: Vec<Join>, upon: Vec<Upon> }

pub(crate) fn trip(w: &Ways, land: &Land, from: Spot, to: Spot, rates: &Rates, travels: Travels, all: &Catalogue) -> Option<Trip> {
    if from == to { return Some(Trip::default()); }
    let fares = Fares::for_loads(rates, travels, all);
    let relief = w.relief(land);
    let begin = beside(w, land, relief, &fares, from, false);
    let end = beside(w, land, relief, &fares, to, true);

    let mut best = straight(land, relief, &fares, from, to).map(|r| (r, [1.0; 2]));
    let mut take = |r: Route, parts: [f64; 2]| if best.as_ref().is_none_or(|b| r.tonne < b.0.tonne) { best = Some((r, parts)); };
    // Both beside one way, or on the same stretch between two corners
    for a in &begin.upon {
        for b in end.upon.iter().filter(|b| b.link == a.link) {
            let l = &w.links[a.link];
            let forth = a.along <= b.along;
            let part = l.part_to_go(a.along, b.along);
            let weight = weigh_link(l, forth).times(part);
            let mut links = a.join.links.clone();
            links.push((a.link, forth));
            take(whole_way(&a.join, &b.join, l.kind, &weight, links, &fares), [part, 1.0]);
        }
    }
    for a in &begin.between {
        for b in end.between.iter().filter(|b| b.node == a.node && b.family == a.family) {
            let mut links = a.links.clone();
            links.extend(b.links.iter().rev().copied());
            take(Route {
                tonne: a.cost + b.cost,
                km: (a.km + b.km) as f32,
                hours: (a.hours + b.hours) as f32,
                changes: (a.loads + b.loads).saturating_sub(1).min(255) as u8,
                links,
            }, [a.part, b.part]);
        }
    }
    let whole_trip = |best: Option<(Route, [f64; 2])>| best.map(|(r, parts)| Trip::of(r, parts));
    let pack = w.pack();
    let mut to: Vec<u32> = end.corners.iter().filter_map(|j| pack.corner(j.node)).collect();
    to.sort_unstable();
    to.dedup();
    if to.is_empty() || begin.corners.is_empty() { return whole_trip(best); }
    let most = best.as_ref().map_or(u64::MAX, |b| whole(b.0.tonne));
    let swept = Swept::from(pack, &fares, &begin.corners, &to, most);
    // In the vehicle that goes on to the place, or put down at the corner and loaded once more.
    let found = end
        .corners
        .iter()
        .flat_map(|j| {
            let corner = pack.corner(j.node);
            let stays = corner.and_then(|c| swept.cost(c, j.family)).map(|cost| (cost + j.cost, j, j.family));
            let anew = j.family.and_then(|f| Some((swept.cost(corner?, None)? + fares.handling(f as usize) + j.cost, j, None)));
            [stays, anew]
        })
        .flatten()
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.node.cmp(&b.1.node)));
    let Some((cost, j, standing)) = found else { return whole_trip(best) };
    if best.as_ref().is_some_and(|b| b.0.tonne <= cost) { return whole_trip(best); }
    let Some((mut r, part)) = pack.corner(j.node).and_then(|c| swept.route(c, standing, &begin.corners)) else { return whole_trip(best) };
    r.tonne = cost;
    r.km += j.km as f32;
    r.hours += j.hours as f32;
    let loaded = j.loads + u32::from(standing.is_none() && j.family.is_some());
    r.changes = r.changes.saturating_add(loaded.min(255) as u8);
    r.links.extend(j.links.iter().rev().copied());
    whole_trip(Some((r, [part, j.part])))
}

fn whole_way(a: &Join, b: &Join, kind: WayKindId, weight: &Weight, links: Vec<(LinkId, bool)>, fares: &Fares) -> Route {
    let kind = kind.0 as u16;
    Route {
        tonne: a.cost + b.cost + fares.along(kind, weight),
        km: (a.km + b.km) as f32 + weight.km,
        hours: (a.hours + b.hours + fares.hours(kind, weight)) as f32,
        changes: (a.loads + b.loads).saturating_sub(1).min(255) as u8,
        links,
    }
}

/// Straight over open ground. None where water lies between that nobody can wade.
fn straight(land: &Land, relief: &Relief, fares: &Fares, from: Spot, to: Spot) -> Option<Route> {
    let fare = fares.of(OPEN);
    if !fare.runs { return None; }
    let weight = over_open(land, relief, from, to)?;
    Some(Route {
        tonne: fares.along(OPEN, &weight) + 2.0 * fares.load(OPEN, false),
        km: weight.km,
        hours: (fares.far(&weight) * fare.hours_km + 2.0 * fare.hours_load) as f32,
        changes: 0,
        links: Vec::new(),
    })
}

/// What a walk takes: its climbs, and the rivers to be crossed.
pub(crate) fn over_open(land: &Land, relief: &Relief, from: Spot, to: Spot) -> Option<Weight> {
    const STEP_M: f64 = 300.0;
    let far = from.far(to);
    let n = (far / STEP_M).ceil().max(1.0) as usize;
    let (mut up, mut down) = (0.0, 0.0);
    let mut last = relief.high_at(from);
    for k in 1..=n {
        let s = from.toward(to, k as f64 / n as f64);
        if k < n && relief.what(s.x as f64, s.y as f64) & (WET | BEYOND) != 0 { return None; }
        let high = relief.high_at(s);
        if high > last { up += high - last } else { down += last - high }
        last = high;
    }
    let mut over: Vec<Over> = Vec::new();
    relief.rivers(land, from, to, &mut over);
    // Coming down to a river is not crossing it.
    over.retain(|o| o.at * far > 5.0 && (1.0 - o.at) * far > 5.0);
    let wades: f64 = over.iter().map(|o| wade_km(&land.reaches[o.reach])).sum();
    Some(Weight::walk(far * WINDS.value + wades * 1000.0, up, down))
}

/// Everything beside a spot by which a load can get on to the net, or with `back` come off
/// it.
fn beside(w: &Ways, land: &Land, relief: &Relief, fares: &Fares, at: Spot, back: bool) -> Beside {
    let mut upon = Vec::new();
    for within in [1_500.0, 6_000.0, 25_000.0] {
        upon = ways_near(w, land, relief, fares, at, within, back);
        if upon.len() >= 2 { break; }
    }
    let mut seeds: Vec<Join> = Vec::new();
    for u in &upon {
        let l = &w.links[u.link];
        let share = l.part_to_go(0.0, u.along);
        for end in 0..2 {
            // Towards the second end goes forth, and so does whatever comes from the first.
            let forth = (end == 1) != back;
            let part = if end == 1 { 1.0 - share } else { share };
            let weight = weigh_link(l, forth).times(part);
            let kind = l.kind.0 as u16;
            let mut j = u.join.clone();
            j.node = l.ends[end];
            j.cost += fares.along(kind, &weight);
            j.km += weight.km as f64;
            j.hours += fares.hours(kind, &weight);
            j.links.push((u.link, forth));
            j.part = part;
            seeds.push(j);
        }
    }
    let nodes = &w.near().nodes;
    if let Some((node, _)) = nodes.nearest(at, 60.0, |n| w.nodes[n].gone.is_none().then(|| w.nodes[n].at.far(at))) { seeds.push(Join::at(node)); }
    let pack = w.pack();
    seeds.extend(on_foot(w, pack, fares, at, back));
    let (corners, between) = onto_net(w, pack, fares, seeds, back);
    Beside { corners, between, upon }
}

/// The two nearest ways of each family that can be come upon anywhere.
fn ways_near(w: &Ways, land: &Land, relief: &Relief, fares: &Fares, at: Spot, within: f64, back: bool) -> Vec<Upon> {
    let open = *fares.of(OPEN);
    let mut near: Vec<(f64, LinkId, f64, Spot)> = w
        .near()
        .links
        .meeting(&Bounds::of(&[at]).grown(within))
        .into_iter()
        .filter(|l| {
            let l = &w.links[*l];
            l.closed.is_none() && fares.of(l.kind.0 as u16).runs && w.kinds.get(l.kind).is_some_and(|k| k.feet || k.natural() && l.boats_a_year() > 0.0)
        })
        .filter_map(|l| {
            let (spot, along, far) = w.links[l].line.nearest_within(at, within)?;
            Some((far, l, along, spot))
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut taken = vec![0u8; fares.families];
    let mut out = Vec::new();
    for (far, link, along, spot) in near {
        let kind = w.links[link].kind.0 as u16;
        let family = fares.family(kind);
        if taken[family] == 2 { continue; }
        let door = far <= DOOR_M.value;
        if !door && !open.runs { continue; }
        let Some(walk) = over_open(land, relief, at, spot) else { continue };
        let walk = if back { walk.back() } else { walk };
        taken[family] += 1;
        let same = family == fares.family(OPEN);
        // To the door the cart comes itself. Farther off a pack animal brings the load to the
        // way, and there it is loaded once more.
        let packs = if door || same { 0.0 } else { 2.0 };
        let bare = w.is_wild(w.links[link].kind);
        let fare = *fares.of(kind);
        let mut join = Join::at(w.links[link].ends[0]);
        join.family = Some(family as u8);
        let by_ground = if open.runs { fares.along(OPEN, &walk) } else { fares.far(&walk) * fare.km };
        join.cost = by_ground + packs * fares.load(OPEN, false) + fares.load(kind, bare);
        join.km = walk.km as f64;
        join.hours = fares.far(&walk) * open.hours_km + packs * open.hours_load + fare.hours_load;
        join.loads = u32::from(packs > 0.0) + u32::from(!back);
        out.push(Upon { link, along, join });
    }
    out
}
