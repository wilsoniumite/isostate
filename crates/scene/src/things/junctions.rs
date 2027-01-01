//! Where one gets on to a motorway and off it again (design page 17, "motorway with junctions").
//!
//! The ways know that lines meet at a node, and that one can go on there from any to any other. How that is
//! built is worked out here, once for a whole sight, from the lines alone:
//!
//! | What meets | What is drawn |
//! |---|---|
//! | A motorway ends, and a road goes on into the town | a roundabout, outside the last houses |
//! | Three motorways | one great roundabout |
//! | A road and a motorway that goes on | the road goes over it on a bridge. On either side is a small roundabout on the road, and from there slip roads go down to the motorway |
//! | A third road that comes to the same place | it ends at a roundabout of its own beside the motorway, with slip roads like the others |
//! | A road or a railway that only crosses it, and nobody can turn | one of them goes over the other on a bridge |
//! | A road that goes over rails on a bank, through a gate | it comes up to them, or down from a bank of its own |
//! | A track that carts have worn across a deep cutting | it goes over on a small bridge |
//!
//! Whatever finds no room between houses, yards and water is left out, and a crossing among houses stays level.
//! No road is moved for any of it: its line stays where the ways have it, and only its height changes
//! ([`Over`], which `course` asks for).

use super::around::{Around, Runs, all_of, half_way};
use super::course::Course;
use super::index::Here;
use super::put::*;
use super::ways::in_a_street;
use crate::GroundInk;
use crate::inner::{Bench, Tree};
use base::geo::Bounds;
use base::*;
use board::Thing;
use facts::{Medium, WayKind};
use glam::Vec3;
use kit::{Detail, PieceWhat, WayPart};
use record::Sight;
use std::collections::BTreeMap;

/// Metres as tall as life from one road up to the one that goes over it: a lorry has to pass under it as large as
/// it is drawn. Over a railway there are wires as well.
const OVER_M: f32 = 8.0;
const OVER_RAILS_M: f32 = 9.5;
/// The ring where a motorway ends, where several meet, and on a road beside a motorway: to its outer edge, and
/// how wide its paving is.
const ENDS: [f64; 2] = [46.0, 16.0];
const MEET: [f64; 2] = [82.0, 22.0];
const BESIDE: [f64; 2] = [21.0, 10.5];
/// Half the width of a slip road as drawn.
pub(super) const SLIP_M: f64 = 5.5;
/// Half the width of what goes on from a motorway's roundabout into the town.
pub(super) const GOES_ON_M: f64 = 9.0;

/// A road goes over something at so many metres along: held by a bridge so far to either side, as high as that
/// for a while longer, and then down again. `small`: a few beams over a cutting, and not a bridge over a motorway.
#[derive(Clone, Copy, Debug)]
pub(super) struct Over { pub at: f64, pub half: f64, pub flat: f64, pub level: f32, pub small: bool }

/// `leaves` says in which directions roads leave it, and half of how wide each is.
/// `lies`: it lies on the ground as that is, and is not cut into it or banked up.
/// `roads`: all that come to its height.
struct Round { middle: Spot, radius: f64, wide: f64, level: f32, lies: bool, key: Key, of: LinkId, leaves: Vec<(f64, f64)>, roads: Vec<LinkId> }

/// A round on a link: how far along that is nearest its middle, and between where and where the link is not drawn,
/// because the island lies there. `rim`: between where and where it is on the paving of the round.
#[derive(Clone, Copy)]
struct On { round: usize, at: f64, shut: [f64; 2], rim: [f64; 2] }

/// A road crosses rails through a gate, and comes up or down to them for that: where, how far to either side they and their
/// stones reach, how high they lie, and between where and where of the road they are and not the road.
struct Gate { at: Spot, half: f64, level: f32, shut: [f64; 2] }

struct Slip { line: Vec<(Spot, f32)>, of: LinkId }
struct Board { at: Spot, faces: f64, level: f32, wide: f64, of: LinkId }

#[derive(Default)]
pub(super) struct Junctions {
    over: BTreeMap<LinkId, Vec<Over>>,
    rounds: Vec<Round>,
    /// Which of the rounds lie on a link.
    on: BTreeMap<LinkId, Vec<On>>,
    /// And which are so near one that is joined to them, if only by a short piece, that it comes to their height.
    near: BTreeMap<LinkId, Vec<usize>>,
    /// Metres from either end of a motorway in which it is an ordinary road.
    ends: BTreeMap<LinkId, [f64; 2]>,
    /// Between where and where a road is not there, because it ends at a roundabout before it comes to its node.
    gone: BTreeMap<LinkId, Vec<[f64; 2]>>,
    gates: BTreeMap<LinkId, Vec<Gate>>,
    slips: Vec<Slip>,
    boards: Vec<Board>,
}

/// A line as one leaves a node along it.
struct Arm { id: LinkId, course: Course, from_end: bool }
impl Arm {
    fn m(&self, out: f64) -> f64 { if self.from_end { self.course.long - out } else { out } }
    fn at(&self, out: f64) -> (Spot, f64) { let (at, a) = self.course.at(self.m(out).clamp(0.0, self.course.long)); (at, if self.from_end { a + maths::PI } else { a }) }
    fn level(&self, out: f64) -> f32 { self.course.level(self.m(out).clamp(0.0, self.course.long)) }
    fn held(&self, out: f64) -> bool { self.course.span(self.m(out)).is_some() }
}

impl Junctions {
    pub fn find(here: &Here) -> Junctions {
        let sight = here.sight;
        let ways = &sight.ways;
        let mut j = Junctions::default();
        let kind = |id: LinkId| sight.facts.way_kinds.get(ways.links[id].kind);
        let alive = |id: LinkId| { let l = &ways.links[id]; l.opened <= sight.day && l.closed.is_none_or(|c| c > sight.day) };
        let is_great = |id: LinkId| kind(id).is_some_and(|k| k.medium == Medium::Road && k.wide_m > 20.0);
        let mut great: Vec<LinkId> = ways.links.iter().map(|l| l.0).filter(|id| alive(*id) && is_great(*id)).collect();
        // The last stump of one, from the last crossing into the town, is a road like any other.
        const STUMP_M: f64 = 420.0;
        loop {
            let stands_alone = |n: NodeId, id: LinkId| !great.iter().any(|g| *g != id && ways.links[*g].ends.contains(&n));
            let Some(stump) = great.iter().position(|id| { let l = &ways.links[*id]; l.length_m < STUMP_M && l.ends.iter().any(|n| stands_alone(*n, *id)) }) else { break };
            let id = great.remove(stump);
            j.ends.insert(id, [f64::INFINITY, 0.0]);
        }
        let is_great = |id: LinkId| great.contains(&id);
        let mut nodes: Vec<NodeId> = great.iter().flat_map(|id| ways.links[*id].ends).collect();
        nodes.sort_unstable();
        nodes.dedup();
        for n in nodes {
            let at = ways.nodes[n].at;
            let arms: Vec<Arm> = ways.nodes[n].links.iter().copied().filter(|id| alive(*id) && kind(*id).is_some_and(|k| k.medium == Medium::Road)).filter_map(|id| {
                let l = &ways.links[id];
                Some(Arm { id, course: Course::plain(sight, id)?, from_end: l.line.0.first()?.far(at) > l.line.0.last()?.far(at) })
            }).collect();
            let (wide, roads): (Vec<Arm>, Vec<Arm>) = arms.into_iter().partition(|a| is_great(a.id));
            let goes_on = wide.len() == 2 && off(wide[0].at(60.0).1, wide[1].at(60.0).1).abs() > 1.7;
            match wide.len() {
                1 => j.where_it_ends(here, &wide[0], &roads),
                _ if goes_on => j.beside(here, &wide, &roads),
                _ => j.where_they_meet(here, at, &wide, &roads),
            }
        }
        for id in &great { j.only_crosses(here, *id); }
        for id in ways.links.ids().filter(|id| alive(*id) && kind(*id).is_some_and(is_railway)) { j.through_gates(here, id); }
        j
    }

    /// Where a road goes over the rails of a line on the level. They often lie a little over the land, and their bank would stand
    /// across the road, or that of the road across them.
    fn through_gates(&mut self, here: &Here, rails: LinkId) {
        let sight = here.sight;
        let Some(own) = Course::plain(sight, rails) else { return };
        for c in crosses(sight, rails, &|k| k.medium == Medium::Road && k.wide_m <= 20.0) {
            if own.span(c.on).is_some() { continue; }
            let Some(course) = Course::plain(sight, c.other) else { continue };
            let level = own.level(c.on);
            let apart = (level - course.level(c.along)) as f64;
            // Within a hand's breadth nobody sees a step. Where they lie further apart than a gate is laid out for one of the two has a bridge, but
            // for a track that carts have worn across the rails since.
            if apart.abs() < 0.3 || course.span(c.along).is_some() { continue; }
            let half = half_way(sight, rails);
            let aslant = maths::sin(c.angle).abs().max(0.2);
            let deep = (sight.land.height(c.at) - level) as f64;
            if apart < 0.0 && deep > 0.3 {
                // The rails lie in a cutting. Into a shallow one the gate goes down; over a deep one a track goes on a few beams.
                if deep > ::ways::GATE_M.value {
                    let over = (half + deep * super::given::LEANS.value) / aslant;
                    self.over.entry(c.other).or_default().push(Over { at: c.along, half: over, flat: over, level: course.level(c.along), small: true });
                }
                continue;
            }
            let wide = half / aslant;
            self.gates.entry(c.other).or_default().push(Gate { at: c.at, half, level, shut: [c.along - wide, c.along + wide] });
        }
    }

    /// The middle of a round often lies off a road that comes to it, since it stands where there is room. So whatever a
    /// road has to do there goes by how far a spot of it is from that middle, and not by metres along the road.
    fn put_round(&mut self, here: &Here, mut r: Round, on: &[LinkId], beside: bool) {
        let round = self.rounds.len();
        let inner = r.radius - r.wide * 0.7;
        for id in on {
            let Some(course) = Course::plain(here.sight, *id) else { continue };
            let at = course.nearest(r.middle);
            let within = |far_m: f64| course.within(r.middle, far_m).unwrap_or([at; 2]);
            self.on.entry(*id).or_default().push(On { round, at, shut: within(inner), rim: within(r.radius) });
        }
        // Whoever comes to it comes to its height, also by a piece of road that is shorter than the slope it needs. Beside a
        // motorway it lies on one road only, and the motorway itself passes below.
        let mut found: Vec<LinkId> = on.to_vec();
        let mut n = 0;
        while !beside && n < found.len() {
            let ways = &here.sight.ways;
            for node in ways.links[found[n]].ends {
                if ways.nodes[node].at.far(r.middle) >= r.radius + EVENS_M { continue; }
                for id in &ways.nodes[node].links {
                    let l = &ways.links[*id];
                    let road = here.sight.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Road) && l.opened <= here.sight.day && l.closed.is_none_or(|c| c > here.sight.day);
                    if road && !found.contains(id) { found.push(*id); }
                }
            }
            n += 1;
        }
        for id in &found { self.near.entry(*id).or_default().push(round); }
        r.roads = found;
        self.rounds.push(r);
    }
    /// Is there one so near already?
    fn is_round_near(&self, at: Spot, radius: f64) -> bool { self.rounds.iter().any(|r| r.middle.far(at) < r.radius + radius) }

    /// A motorway ends. Its roundabout lies where the first is room for one as one comes from the town, and
    /// from there on it is an ordinary road.
    fn where_it_ends(&mut self, here: &Here, a: &Arm, roads: &[Arm]) {
        let [radius, wide] = ENDS;
        let mine: Vec<LinkId> = roads.iter().map(|r| r.id).chain([a.id]).collect();
        let most = (a.course.long * 0.4).min(420.0);
        let mut out = 0.0;
        while out <= most && a.course.long > radius {
            let at = a.at(out).0;
            // No bridge ends in it.
            let bridged = (0..=12).any(|k| { let m = out + (k as f64 / 6.0 - 1.0) * (radius + 6.0); m >= 0.0 && a.held(m) });
            if !bridged && has_room(here, at, radius + 5.0, &mine) && !self.is_round_near(at, radius) {
                let mut leaves = vec![(a.at(out + radius).1, HALF_M)];
                if out > radius { leaves.push((a.at((out - radius).max(0.0)).1 + maths::PI, GOES_ON_M)); } else { leaves.extend(roads.iter().map(|r| (toward(at, r.at(radius * 1.2).0), GOES_ON_M))); }
                let mut on = vec![a.id];
                if out < radius { on.extend(roads.iter().map(|r| r.id)); }
                self.put_round(here, Round { middle: at, radius, wide, level: a.level(out), lies: lies(here, at, radius, wide, a.level(out)), key: here.sight.ways.links[a.id].key.and(a.from_end as u64), of: a.id, leaves, roads: Vec::new() }, &on, false);
                if out > 0.0 { self.ends.entry(a.id).or_default()[a.from_end as usize] = out; }
                self.board(a, out + radius + 120.0);
                return;
            }
            out += 20.0;
        }
    }

    fn where_they_meet(&mut self, here: &Here, at: Spot, wide: &[Arm], roads: &[Arm]) {
        let [radius, paved] = MEET;
        let mine: Vec<LinkId> = roads.iter().chain(wide).map(|r| r.id).collect();
        if wide.iter().filter(|a| a.course.long > radius * 2.0).count() < 2 || wide.iter().any(|a| (0..=8).any(|k| a.held(k as f64 / 8.0 * (radius + 6.0)))) || !has_room(here, at, radius + 4.0, &mine) || self.is_round_near(at, radius) { return; }
        let leaves = wide.iter().map(|a| (a, HALF_M)).chain(roads.iter().map(|a| (a, GOES_ON_M))).filter(|a| a.0.course.long > radius).map(|(a, half)| (toward(at, a.at(radius).0), half)).collect();
        let on: Vec<LinkId> = wide.iter().chain(roads).map(|a| a.id).collect();
        self.put_round(here, Round { middle: at, radius, wide: paved, level: wide[0].level(0.0), lies: lies(here, at, radius, paved, wide[0].level(0.0)), key: here.sight.ways.links[wide[0].id].key.and(7), of: wide[0].id, leaves, roads: Vec::new() }, &on, false);
        for a in wide { self.board(a, radius + 130.0); }
    }

    /// A board over the motorway for whoever comes toward the node, if there is a stretch for it.
    fn board(&mut self, a: &Arm, out: f64) {
        if out > a.course.long * 0.6 || a.held(out) { return; }
        let (at, faces) = a.at(out);
        self.boards.push(Board { at, faces, level: a.level(out), wide: HALF_M * 2.0 + 5.0, of: a.id });
    }

    /// Roads that meet a motorway which goes on. They go over it from both sides or not at all, or a bridge would
    /// end in the middle of it. So of three that come there the two go over that run straight on into one another.
    fn beside(&mut self, here: &Here, wide: &[Arm], roads: &[Arm]) {
        let before = (self.rounds.len(), self.slips.len(), self.boards.len());
        let bent = |a: &Arm, b: &Arm| off(a.at(40.0).1, b.at(40.0).1 + maths::PI).abs();
        let goes_on = |a: &Arm| roads.iter().filter(|b| b.id != a.id).min_by(|x, y| bent(a, x).total_cmp(&bent(a, y)).then(x.id.cmp(&y.id))).map(|b| b.id);
        let over = |r: &Arm| roads.iter().any(|b| goes_on(r) == Some(b.id) && goes_on(b) == Some(r.id));
        if roads.len() > 1 && roads.iter().all(|r| self.goes_over(here, wide, roads, r, over(r))) { return; }
        for r in roads {
            // Of an earlier crossing of the same road nothing is lost: a node lies at one of its ends.
            let end = r.m(0.0);
            if let Some(list) = self.over.get_mut(&r.id) { list.retain(|o| (o.at - end).abs() > 1.0); }
            if let Some(list) = self.on.get_mut(&r.id) { list.retain(|o| o.round < before.0); }
            if let Some(list) = self.near.get_mut(&r.id) { list.retain(|o| *o < before.0); }
            if let Some(list) = self.gone.get_mut(&r.id) { list.retain(|g| !g.contains(&end)); }
        }
        self.rounds.truncate(before.0);
        self.slips.truncate(before.1);
        self.boards.truncate(before.2);
    }

    /// One of them: over the motorway, and slip roads down to it on this road's own side. One that does not go
    /// `over` it ends at its roundabout.
    fn goes_over(&mut self, here: &Here, wide: &[Arm], roads: &[Arm], r: &Arm, over: bool) -> bool {
        let sight = here.sight;
        // How far off the middle of the motorway a spot of this road lies.
        let lines: Vec<&Line> = wide.iter().map(|a| &sight.ways.links[a.id].line).collect();
        let away = |out: f64| { let at = r.at(out).0; lines.iter().filter_map(|l| l.nearest(at)).map(|n| n.2).fold(f64::INFINITY, f64::min) };
        let reaches = |off_m: f64| (1..=90).map(|k| k as f64 * 4.0).take_while(|m| *m < r.course.long).find(|m| away(*m) >= off_m);
        // One that runs along beside it for a while would need a bridge without end.
        // The bank on which it comes up may not stand on the motorway either: the flatter the angle, the longer the bridge.
        let slant = maths::cos(off(r.at(40.0).1, wide[0].at(40.0).1)).abs();
        let bridge = if over { reaches(HALF_M + 5.0 + BANK_M * slant).filter(|m| *m <= LONGEST_M) } else { Some(0.0) };
        let Some(half) = bridge else { return false };
        let level = wide[0].level(0.0) + OVER_M;
        let mine: Vec<LinkId> = roads.iter().chain(wide).map(|r| r.id).collect();

        // The small roundabout, and the slip roads that go down from it.
        let [radius, paved] = BESIDE;
        let place = reaches(HALF_M + 9.0 + radius).filter(|m| m + radius + 75.0 < r.course.long && !r.held(*m)).filter(|m| { let at = r.at(*m).0; has_room(here, at, radius + 10.0, &mine) && !self.is_round_near(at, radius) });
        let flat = place.map_or(half + 6.0, |m| m + radius + 3.0);
        if !over && place.is_none() || !self.lift(here, r, 0.0, half, flat, level) { return false; }
        let Some(out) = place else { return true };
        let middle = r.at(out).0;
        let mut slips = Vec::new();
        for a in wide {
            let long = (a.course.long * 0.42).min(250.0);
            if long < 105.0 || a.held(long) { continue; }
            let (on, runs) = a.at(long);
            // On which side of the motorway the roundabout lies, as one goes out along it.
            let side = if off(toward(on, middle), runs + maths::PI) < 0.0 { 1.0 } else { -1.0 };
            let foot = on.step(runs + side * QUARTER, HALF_M - SLIP_M - 1.0);
            // It leaves the roundabout the way the motorway runs.
            let from = middle.step(runs + side * 0.35, radius - 3.0);
            let far = from.far(foot);
            let (p1, p2) = (from.step(runs + side * 0.35, far * 0.3), foot.step(runs + maths::PI, far * 0.4));
            let n = (far / 13.0).ceil().max(4.0) as usize;
            let line: Vec<(Spot, f32)> = (0..=n).map(|k| {
                let t = k as f64 / n as f64;
                let (x, y, z) = (from.toward(p1, t), p1.toward(p2, t), p2.toward(foot, t));
                let (x, y) = (x.toward(y, t), y.toward(z, t));
                let down = maths::ease(0.05, 0.95, t) as f32;
                (x.toward(y, t), level + (a.level(long) - level) * down)
            }).collect();
            let around = Around::bare(here, &Bounds::of(&line.iter().map(|s| s.0).collect::<Vec<_>>()).grown(30.0));
            let keeps = |s: &super::around::Strip| match s.of { Runs::Link(l) if mine.contains(&l) || is_buried(here, l) => 0.0, Runs::Rising(_) => 0.0, _ => all_of(s) + SLIP_M + 3.0 };
            if !line.windows(2).all(|w| around.is_free(sight, w[0].0, w[1].0, &keeps)) { continue; }
            slips.push(Slip { line, of: a.id });
            self.board(a, long + 110.0);
        }
        if slips.is_empty() { return over; }
        let mut leaves = vec![(r.at(out + radius).1, GOES_ON_M)];
        if over {
            leaves.push((r.at(out - radius).1 + maths::PI, GOES_ON_M));
        } else {
            let (node, round) = (r.m(0.0), r.m(out));
            self.gone.entry(r.id).or_default().push([node.min(round), node.max(round)]);
        }
        self.put_round(here, Round { middle, radius, wide: paved, level, lies: false, key: sight.ways.links[r.id].key.and(r.from_end as u64), of: r.id, leaves, roads: Vec::new() }, &[r.id], true);
        self.slips.extend(slips);
        true
    }

    /// Lets a road go over something, if it can come down again before its other end and no house stands
    /// beside the bank it would need.
    fn lift(&mut self, here: &Here, a: &Arm, at_out: f64, half: f64, flat: f64, level: f32) -> bool {
        let long = a.course.long;
        for side in [-1.0, 1.0] {
            let end = at_out + side * flat;
            // At a node the road of the other side goes on with it.
            if side < 0.0 && at_out < 1.0 { continue; }
            if end < 45.0 && side < 0.0 || end > long - 45.0 { return false; }
        }
        let (from, to) = (if at_out < 1.0 { 0.0 } else { at_out - flat - 30.0 }, (at_out + flat + 60.0).min(long));
        let mut m = from.max(0.0);
        while m <= to {
            let (at, _) = a.at(m);
            if in_a_street(here, at).is_some() { return false; }
            // The bank is as wide as it is high and half as much again.
            let around = Around::bare(here, &Bounds::of(&[at]).grown(40.0));
            if !around.is_free(here.sight, at, at, &|s| if matches!(s.of, Runs::Street(_)) { all_of(s) + 10.0 } else { 0.0 }) { return false; }
            m += 22.0;
        }
        self.over.entry(a.id).or_default().push(Over { at: a.m(at_out), half, flat, level, small: false });
        true
    }

    /// Whatever crosses a motorway away from its nodes: a road goes over it, and it goes over a railway.
    fn only_crosses(&mut self, here: &Here, great: LinkId) {
        let sight = here.sight;
        let Some(own) = Course::plain(sight, great) else { return };
        for Crosses { other, on, along, angle, .. } in crosses(sight, great, &|k| is_railway(k) || k.medium == Medium::Road && k.wide_m <= 20.0) {
            let rails = sight.facts.way_kinds.get(sight.ways.links[other].kind).is_some_and(is_railway);
            let Some(course) = Course::plain(sight, other) else { continue };
            // At a node they meet, and that is seen to already.
            if along < 15.0 || along > course.long - 15.0 || on < 15.0 || on > own.long - 15.0 { continue; }
            if own.span(on).is_some() || course.span(along).is_some() || (own.level(on) - course.level(along)).abs() > 3.0 { continue; }
            let bridge = |half: f64| (half + 5.0 + BANK_M * maths::cos(angle).abs()) / maths::sin(angle).abs().max(0.01);
            let half = bridge(if rails { half_way(sight, other) } else { HALF_M });
            // Nor beside a roundabout, where everything has to be level.
            if half > LONGEST_M || self.on.get(&great).is_some_and(|l| l.iter().any(|o| (o.at - on).abs() < self.rounds[o.round].radius + 90.0 + half)) { continue; }
            if rails {
                let a = Arm { id: great, course: Course::plain(sight, great).unwrap_or(course), from_end: false };
                self.lift(here, &a, on, half, half + 6.0, own.level(on) + OVER_RAILS_M);
            } else {
                let level = own.level(on) + OVER_M;
                self.lift(here, &Arm { id: other, course, from_end: false }, along, half, half + 6.0, level);
            }
        }
    }

    // ------------------------------------------------------------ what others ask

    pub fn over(&self, id: LinkId) -> &[Over] { self.over.get(&id).map_or(&[], |v| v) }

    /// The rings to whose height a link comes: the middle of each, how far its paving reaches and how high it lies.
    /// The last: does it lie on the ground as that is?
    pub fn rings(&self, id: LinkId) -> impl Iterator<Item = (Spot, f64, f32, bool)> + '_ {
        self.near.get(&id).into_iter().flatten().map(|n| { let r = &self.rounds[*n]; (r.middle, r.radius, r.level, r.lies) })
    }

    /// Does a spot beside one of the roads that come to some rounds lie on the paving of one of those, or on another of
    /// their roads? There that road has no bank.
    pub fn is_paved(&self, here: &Here, id: LinkId, spot: Spot) -> bool {
        self.near.get(&id).into_iter().flatten().map(|n| &self.rounds[*n]).any(|r| {
            let far = r.middle.far(spot);
            far < r.radius || far < r.radius + EVENS_M && r.roads.iter().filter(|o| **o != id).any(|o| {
                let line = &here.sight.ways.links[*o].line;
                let [a, z] = self.ends.get(o).copied().unwrap_or_default();
                line.nearest_within(spot, HALF_M).is_some_and(|(_, along, off)| off < half_way(here.sight, *o).min(if along < a || along > line.length_m() - z { GOES_ON_M } else { HALF_M }))
            })
        })
    }

    /// Where a link goes through a gate over rails: the spot, how far the rails reach from it and how high they lie.
    pub fn gates(&self, id: LinkId) -> impl Iterator<Item = (Spot, f64, f32)> + '_ { self.gates.get(&id).into_iter().flatten().map(|g| (g.at, g.half, g.level)) }

    /// Between where and where a road is not there at all.
    pub fn gone(&self, id: LinkId) -> &[[f64; 2]] { self.gone.get(&id).map_or(&[], |v| v) }

    /// The stretches in which a link is drawn as what it is, and those in which a motorway is an ordinary road: from
    /// there, to there. It ends within the paving of a ring and does not go on over the island. One stretch ends where
    /// that paving begins, for there its banks do.
    pub fn parts(&self, id: LinkId, long: f64) -> [Vec<[f64; 2]>; 2] {
        let [a, z] = self.ends.get(&id).copied().unwrap_or_default().map(|m| m.min(long));
        let mut shut: Vec<[f64; 2]> = self.on.get(&id).into_iter().flatten().map(|o| o.shut).chain(self.gone(id).iter().copied()).chain(self.gates.get(&id).into_iter().flatten().map(|g| g.shut)).collect();
        shut.sort_by(|x, y| x[0].total_cmp(&y[0]));
        let open = |from: f64, to: f64| {
            let mut out = Vec::new();
            let mut at = from;
            for s in &shut {
                if s[0] > at { out.push([at, s[0].min(to)]); }
                at = at.max(s[1]);
            }
            out.push([at, to]);
            out.retain(|p| p[1] - p[0] > 1.0);
            out
        };
        let mut rest = open(0.0, a);
        rest.extend(open(long - z, long));
        let rims: Vec<f64> = self.on.get(&id).into_iter().flatten().flat_map(|o| o.rim).collect();
        let cut = |parts: Vec<[f64; 2]>| parts.into_iter().flat_map(|[from, to]| {
            let mut at: Vec<f64> = rims.iter().copied().filter(|m| *m > from + 1.0 && *m < to - 1.0).chain([from, to]).collect();
            at.sort_by(f64::total_cmp);
            at.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>()
        }).collect();
        [cut(open(a, long - z)), cut(rest)]
    }

    /// Where whoever goes along a line is, so many metres along and so far to the left of its middle: round the
    /// island of a roundabout and not over it, by the left, and nearer to the middle where a motorway has become a road.
    pub fn goes(&self, id: LinkId, course: &Course, m: f64, off_m: f64, forth: bool) -> Spot {
        let near = |off_m: f64| {
            let [a, z] = self.ends.get(&id).copied().unwrap_or_default();
            if m < a || m > course.long - z { off_m.signum() * off_m.abs().min(GOES_ON_M * 0.45) } else { off_m }
        };
        let (at, angle) = course.at(m);
        let own = at.step(angle + QUARTER, near(off_m));
        for On { round, at: centre, .. } in self.on.get(&id).into_iter().flatten() {
            let r = &self.rounds[*round];
            let ring = r.radius - r.wide / 2.0;
            let far = at.far(r.middle);
            if far >= ring * 1.05 { continue; }
            // Before the middle of the island it is on its way in, behind it on its way out.
            let out = if m < *centre { angle + maths::PI } else { angle };
            let comes_in = (m < *centre) == forth;
            let gap = r.gap(out, comes_in);
            let round = maths::ease(0.0, 1.0, 1.0 - far / (ring * 1.05)) * gap / 2.0;
            // On the left one goes round with the clock.
            let to = if comes_in { out - round } else { out + round };
            let ringed = r.middle.step(to, ring);
            let weigh = maths::ease(ring * 1.05, ring * 0.8, far);
            return own.toward(ringed, weigh);
        }
        own
    }

    /// Ground that these take, for whoever looks for a place near by: a line, half its width, and whose it is.
    pub fn strips(&self, box_: &Bounds) -> Vec<(Vec<Spot>, f64, LinkId)> {
        let mut out = Vec::new();
        for s in &self.slips {
            let line: Vec<Spot> = s.line.iter().map(|x| x.0).collect();
            if Bounds::of(&line).grown(20.0).meets(box_) { out.push((line, SLIP_M + 6.0, s.of)); }
        }
        for r in &self.rounds {
            if Bounds::of(&[r.middle]).grown(r.radius + 14.0).meets(box_) { out.push((vec![r.middle, r.middle.step(0.0, 0.5)], r.radius + 5.0, r.of)); }
        }
        out
    }

    /// Numbers for what a patch reads of these: how its roads rise and where they end, and what of them stands near it.
    /// A house put up half a kilometre off can move a roundabout, and the road beside this patch rises then as well as
    /// the one beyond its edge.
    pub fn marks(&self, near: &Bounds, links: &[LinkId]) -> Vec<u64> {
        let mut out = Vec::new();
        let spot = |s: Spot, level: f32| (s.x as u32 as u64 | (s.y as u32 as u64) << 32).rotate_left(7) ^ level.to_bits() as u64;
        for id in links {
            for o in self.over(*id) { out.extend([o.at.to_bits(), o.half.to_bits(), o.flat.to_bits(), o.level.to_bits() as u64]); }
            for (middle, radius, level, lies) in self.rings(*id) { out.extend([spot(middle, level), radius.to_bits() | lies as u64]); }
            if let Some(e) = self.ends.get(id) { out.extend(e.map(f64::to_bits)); }
            for (at, _, level) in self.gates(*id) { out.push(spot(at, level)); }
        }
        for s in self.slips.iter().filter(|s| s.line.iter().any(|x| near.holds(x.0))) { for x in &s.line { out.push(spot(x.0, x.1)); } }
        for r in self.rounds.iter().filter(|r| near.holds(r.middle)) {
            out.push(spot(r.middle, r.level));
            for (way, half) in &r.leaves { out.extend([way.to_bits(), half.to_bits()]); }
        }
        for g in self.boards.iter().filter(|g| near.holds(g.at)) { out.push(spot(g.at, g.level)); }
        out
    }

    // ------------------------------------------------------------ what is drawn

    /// Slip roads, rings and boards. `lay` puts down a stretch of road.
    pub fn put(&self, b: &mut Bench, here: &Here, lay: &mut dyn FnMut(&mut Bench, &Course)) {
        let near = b.bounds.grown(300.0);
        if b.size > 5 { return; }
        for s in self.slips.iter().filter(|s| s.line.iter().any(|x| near.holds(x.0))) {
            if b.size > 3 { continue; }
            if let Some(course) = Course::drawn(&s.line) { lay(b, &course); }
        }
        for r in self.rounds.iter().filter(|r| near.holds(r.middle)) { r.put(b, here); }
        if b.detail == Detail::Far { return; }
        for g in &self.boards {
            let what = PieceWhat::Way(WayPart::SignGantry { wide: dm(g.wide / LARGE, 0.5) });
            let item = Item::new(what, g.at, g.faces, Thing::Link(g.of)).turn(turn_of(luck(here.sight.ways.links[g.of].key, "what a board says")));
            if (g.level - here.sight.land.height(g.at)).abs() > 0.8 { item.level(g.level).put(b); } else { item.put(b); }
        }
    }
}

/// Metres beyond a round within which a road comes to its height.
pub(super) const EVENS_M: f64 = 80.0;
/// Half the width of a motorway as drawn, and how far the foot of a bank as high as a bridge lies from its top.
const HALF_M: f64 = 32.0;
const BANK_M: f64 = 13.0;
/// Half of the longest bridge over one.
const LONGEST_M: f64 = 90.0;

fn is_railway(k: &WayKind) -> bool { k.medium == Medium::Rail && k.wide_m > 5.0 }

/// Where another way crosses a line: how far along each of them, and the angle between the two.
struct Crosses { other: LinkId, at: Spot, on: f64, along: f64, angle: f64 }

fn crosses(sight: &Sight, id: LinkId, wanted: &dyn Fn(&WayKind) -> bool) -> Vec<Crosses> {
    let ways = &sight.ways;
    let line = &ways.links[id].line;
    let mut out = Vec::new();
    // Piece by piece: in the box round a long line lies half the country.
    const PIECE: usize = 16;
    for k in (0..line.0.len().saturating_sub(1)).step_by(PIECE) {
        let piece = &line.0[k..(k + PIECE + 1).min(line.0.len())];
        let round = Bounds::of(piece);
        for other in ways.links_in(&round, sight.day) {
            if other == id || !sight.facts.way_kinds.get(ways.links[other].kind).is_some_and(wanted) { continue; }
            let its = &ways.links[other].line;
            for w in its.0.windows(2) {
                let near = Bounds::of(w);
                if !near.meets(&round) { continue; }
                for v in piece.windows(2) {
                    if !near.meets(&Bounds::of(v)) || !geo::cross(w[0], w[1], v[0], v[1]) { continue; }
                    let (d0, d1) = (w[0].side(v[0], v[1]) as f64, w[1].side(v[0], v[1]) as f64);
                    let at = w[0].toward(w[1], if (d0 - d1).abs() > 1.0 { (d0 / (d0 - d1)).clamp(0.0, 1.0) } else { 0.5 });
                    let (on, along) = (line.nearest(at).map_or(0.0, |n| n.1), its.nearest(at).map_or(0.0, |n| n.1));
                    out.push(Crosses { other, at, on, along, angle: off(toward(v[0], v[1]), toward(w[0], w[1])) });
                }
            }
        }
    }
    out
}

/// Is the ground under a ring as good as level, and as high as the ring?
fn lies(here: &Here, middle: Spot, radius: f64, wide: f64, level: f32) -> bool {
    [radius, radius - wide].iter().all(|r| (0..16).all(|k| (here.sight.land.height(middle.step(maths::TAU * k as f64 / 16.0, *r)) - level).abs() < super::given::LIES_M.value as f32))
}

/// A pipe lies in the ground, often beside a road for all its length, and a road may be laid over it.
fn is_buried(here: &Here, id: LinkId) -> bool { here.sight.facts.way_kinds.get(here.sight.ways.links[id].kind).is_some_and(|k| k.medium == Medium::Pipe) }

/// Is there room for a ring, but for the roads that end there? Fields give way to it, and other roads as well.
fn has_room(here: &Here, at: Spot, radius: f64, mine: &[LinkId]) -> bool {
    let around = Around::bare(here, &Bounds::of(&[at]).grown(radius + 60.0));
    let ring = Ring((0..12).map(|k| at.step(maths::TAU * k as f64 / 12.0, radius)).collect());
    let own = |s: &super::around::Strip| match s.of {
        Runs::Link(l) if mine.contains(&l) || is_buried(here, l) => 0.0,
        // It may be one that is to end there, and is laid out with the rest when it is open.
        Runs::Rising(_) => 0.0,
        // The banks of a river, and all else as it stands.
        _ => all_of(s),
    };
    // No street may run through it either.
    around.is_free_ring(here.sight, &ring, &own) && (0..12).all(|k| around.is_free(here.sight, at, ring.0[k], &own))
}

impl Round {
    /// From one road to the next, with the clock for whoever comes in and against it for whoever goes out.
    fn gap(&self, from: f64, with_the_clock: bool) -> f64 {
        self.leaves.iter().map(|(a, _)| if with_the_clock { (from - a).rem_euclid(maths::TAU) } else { (a - from).rem_euclid(maths::TAU) }).filter(|g| *g > 0.25).fold(maths::TAU, f64::min)
    }

    fn put(&self, b: &mut Bench, here: &Here) {
        let land = &here.sight.land;
        const CORNERS: usize = 32;
        let of = Thing::Link(self.of);
        let ring = |r: f64| -> Vec<Spot> { (0..CORNERS).map(|k| self.middle.step(maths::TAU * k as f64 / CORNERS as f64, r)).collect() };
        let (outer, inner) = (ring(self.radius), ring(self.radius - self.wide));
        let far = b.detail == Detail::Far;
        let lies = far || self.lies;
        let island = if lies { 0.0 } else { self.level };
        if lies {
            b.taken.push((Ring(outer.clone()), GroundInk::Tar));
            b.taken.push((Ring(inner.clone()), GroundInk::Grass));
        } else {
            // Where a road goes on there is no bank, or it would stand across the road.
            let goes_on = |k: usize| { let a = maths::TAU * k as f64 / CORNERS as f64; self.leaves.iter().any(|(l, half)| off(*l, a).abs() * self.radius < half + 1.0) };
            let feet: Vec<(Spot, f32)> = (0..CORNERS).map(|k| {
                let a = maths::TAU * k as f64 / CORNERS as f64;
                // Beside such a road the bank begins at the height of the ring, or it would stand there like a wall.
                if goes_on(k) { return (self.middle.step(a, self.radius + 0.5), self.level + 0.08); }
                let mut out = self.radius + 0.5;
                for _ in 0..3 { out = self.radius + 0.5 + ((self.level - land.height(self.middle.step(a, out))).abs() as f64 * super::given::LEANS.value).min(60.0); }
                let s = self.middle.step(a, out);
                (s, land.height(s))
            }).collect();
            let foot: Vec<Spot> = feet.iter().map(|f| f.0).collect();
            b.taken.push((Ring(foot.clone()), GroundInk::Grass));
            if touches(b, &foot) {
                let tract = tract_of(b, self.middle);
                let up = self.level + 0.08;
                for k in 0..CORNERS {
                    let n = (k + 1) % CORNERS;
                    if goes_on(k) && goes_on(n) { continue; }
                    let bank = [at_level(b, outer[k], up), at_level(b, outer[n], up), at_level(b, feet[n].0, feet[n].1), at_level(b, feet[k].0, feet[k].1)];
                    face(&mut b.shaped, &[bank[0], bank[1], bank[2]], GroundInk::Grass, tract, Vec3::Y);
                    face(&mut b.shaped, &[bank[0], bank[2], bank[3]], GroundInk::Grass, tract, Vec3::Y);
                }
                between(b, &outer, up, &inner, up, GroundInk::Tar, tract);
                between(b, &inner, up, &ring(self.radius - self.wide - 0.6), up + 0.35, GroundInk::Masonry, tract);
                floor(b, &Ring(ring(self.radius - self.wide - 0.6)), up + 0.35, GroundInk::Grass, tract);
            }
        }
        if far { return; }
        let own = luck(self.key, "what stands on the island");
        let room = self.radius - self.wide - 3.0;
        // Its middle is planted, and lamps stand round it.
        if lies && room > 12.0 {
            for k in 0..(room * room / 60.0) as i64 {
                let own = own.why("a tree").nth(k);
                let at = self.middle.step(own.why("which way").between(0.0, maths::TAU), room * 0.72 * own.why("how far out").unit().sqrt());
                b.trees.push(Tree { at, key: self.key.and(0x7ee).and(k as u64), tall_m: own.why("how tall").between(3.5, 8.0), larger: 1.0 });
            }
        }
        let lamps = if self.radius > 30.0 { 8 } else { 3 };
        for k in 0..lamps {
            let a = maths::TAU * (k as f64 + 0.5) / lamps as f64;
            let at = self.middle.step(a, if self.radius > 30.0 { self.radius + 1.5 } else { room - 2.0 });
            // On the outer side none stands before a road.
            if self.radius > 30.0 && self.leaves.iter().any(|(l, half)| off(*l, a).abs() * self.radius < half + 3.0) { continue; }
            let item = Item::new(PieceWhat::Way(WayPart::Lamp { kind: 2 }), at, if self.radius > 30.0 { a + maths::PI } else { a }, of);
            if lies { item.put(b); } else { item.level(if self.radius > 30.0 { island } else { island + 0.4 }).put(b); }
        }
    }
}
