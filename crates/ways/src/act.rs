//! Everything that can be done to the ways. Each act is looked at first and carried out
//! only if it can be. A refusal has moved nothing, though an old way may have got a junction
//! where the new one was to join it.

use crate::given::*;
use crate::kinds::is_water;
use crate::net::{Strip, share_climb};
use crate::{LinePlan, Link, NodeWhat, Piece, PieceWhat, WayAct, WayDone, WayRefused, Ways};
use base::geo::{Bounds, Boxed};
use base::*;
use facts::Medium;

type Answer = Result<WayDone, WayRefused>;

/// A place put so near to a node or a way is on it.
const ON_IT_M: f64 = 5.0;
/// A town founded so near to a road stands on that road.
const TOWN_ON_IT_M: f64 = 60.0;
/// Nobody cuts a link so near to its end; the end will do.
const END_M: f64 = 20.0;
/// A new way that keeps so close to an old one follows it, if its plan says so.
const FOLLOWS_M: f64 = 12.0;
/// Carters who break a track fall in with the old one that runs so close beside theirs, for
/// so many metres.
const FALLS_IN_M: f64 = 60.0;
const FALLS_IN_FOR_M: f64 = 150.0;
/// An end of a plan may lie so far from the node it was meant for and still be led there.
const LED_M: f64 = 60.0;

pub(crate) fn act(w: &mut Ways, act: WayAct, day: Day) -> Answer {
    w.turn_to(day);
    match act {
        WayAct::Node { at, what } => Ok(WayDone::Node(node(w, at, what, day))),
        WayAct::Open { plan, ends, owner, lanes } => open(w, *plan, ends, owner, lanes, day),
        WayAct::Branch { link, at } => {
            let id = standing(w, link)?;
            let (_, along, _) = w.links[id].line.nearest(at).ok_or(WayRefused::NoSuch)?;
            Ok(match forks(w, id, along, day) {
                (node, None) => WayDone::Node(node),
                (_, Some(second)) => WayDone::Two(id, second),
            })
        }
        WayAct::Better { link, kind } => {
            let id = standing(w, link)?;
            let old = w.links[id].kind;
            if old == kind { return Err(WayRefused::Same); }
            if w.kinds.get(kind).is_none_or(|k| !k.betters.contains(&old)) { return Err(WayRefused::NoSuch); }
            let l = &mut w.links[id];
            l.was.push((day, old));
            l.kind = kind;
            l.sound = 1.0;
            // Other loads will go on it than did.
            l.counted = 0;
            let feels = w.feels(&w.links[id]);
            (w.links[id].felt, w.links[id].now) = (feels[0], feels[1]);
            w.joined_anew();
            Ok(WayDone::Done)
        }
        WayAct::Widen { link, lanes } => {
            let id = standing(w, link)?;
            if w.links[id].lanes == lanes || lanes == 0 { return Err(WayRefused::Same); }
            w.links[id].lanes = lanes;
            w.note_feeling(id);
            Ok(WayDone::Done)
        }
        WayAct::Toll { link, toll } => {
            let id = standing(w, link)?;
            if w.links[id].toll == toll { return Err(WayRefused::Same); }
            w.links[id].toll = toll;
            w.weigh_anew(id);
            Ok(WayDone::Done)
        }
        WayAct::Hand { link, to } => {
            let id = standing(w, link)?;
            w.links[id].owner = to;
            Ok(WayDone::Done)
        }
        WayAct::PassOn { from, to } => {
            if from == to { return Err(WayRefused::Same); }
            // What nobody owns, rivers among it, is nobody's to pass on.
            if from == Party::Nobody { return Err(WayRefused::NoSuch); }
            for (_, l) in w.links.iter_mut() {
                if l.closed.is_none() && l.owner == from { l.owner = to; }
            }
            Ok(WayDone::Done)
        }
        WayAct::Pass { link, forth, tonnes, people, near } => {
            let id = standing(w, link)?;
            let l = &mut w.links[id];
            let i = if forth { 0 } else { 1 };
            if tonnes.is_finite() { l.passed[i] += tonnes.max(0.0); }
            if people.is_finite() { l.passed[2 + i] += people.max(0.0); }
            for (sum, n) in l.passed_near.iter_mut().zip([tonnes, people]) { if near && n.is_finite() { *sum += n.max(0.0); } }
            Ok(WayDone::Done)
        }
        WayAct::Mend { link, by } => {
            let id = standing(w, link)?;
            if by.is_finite() { w.links[id].sound = (w.links[id].sound + by.max(0.0)).min(1.0); }
            w.note_feeling(id);
            Ok(WayDone::Done)
        }
        WayAct::Hurt { link, by } => {
            let id = standing(w, link)?;
            // Whatever the river takes, the stumps of the piers are there, and the road on either side. So a flood alone never brings a way so low that the next
            // week's rain ends all of it before a mender has come: that takes some years in which nobody looks after it.
            let left = 2.0 * GONE.value as f32;
            if by.is_finite() { w.links[id].sound = (w.links[id].sound - by.max(0.0)).max(left.min(w.links[id].sound)); }
            w.note_feeling(id);
            Ok(WayDone::Done)
        }
        WayAct::Water { on } => {
            for (link, today) in on {
                let Ok(id) = standing(w, link) else { continue };
                let Some(water) = w.links[id].water.as_mut() else { continue };
                if today == 0 && water.today > 0 { water.shut = Some(day); }
                if today > 0 { water.shut = None; }
                water.today = today;
                w.note_feeling(id);
            }
            Ok(WayDone::Done)
        }
        WayAct::Weather { days } => {
            weather(w, days, day);
            Ok(WayDone::Done)
        }
        WayAct::Close { link } => {
            let id = standing(w, link)?;
            w.shut(id, None, day);
            Ok(WayDone::Done)
        }
        WayAct::Leave { link } => {
            let id = standing(w, link)?;
            leave(w, id, day);
            Ok(WayDone::Done)
        }
        WayAct::Carriers { on } => {
            let known = w.carriers.clone();
            w.carriers.grow_to(w.kinds.len(), 0);
            for id in w.carriers.ids() {
                if known.get(id).is_none() { w.carriers[id] = w.kinds[id].first; }
            }
            for (kind, carrier) in on {
                if let Some(c) = w.carriers.get_mut(kind) { *c = carrier; }
            }
            if w.carriers == known { return Err(WayRefused::Same); }
            let all: Vec<LinkId> = w.links.ids().collect();
            for id in all { w.note_feeling(id); }
            Ok(WayDone::Done)
        }
        WayAct::Among { link, parts } => {
            let id = standing(w, link)?;
            if w.links[id].among == parts { return Err(WayRefused::Same); }
            w.links[id].among = parts;
            w.weigh_anew(id);
            Ok(WayDone::Done)
        }
        WayAct::Feed { link, m3_s } => {
            let id = standing(w, link)?;
            let Some(water) = w.links[id].top_water.as_mut() else { return Err(WayRefused::NoSuch) };
            if m3_s.is_finite() { *water += m3_s.max(0.0); }
            w.note_feeling(id);
            Ok(WayDone::Done)
        }
        WayAct::LoseQuay { site } => {
            let (id, _) = w.nodes.iter().find(|(_, n)| n.gone.is_none() && n.what == NodeWhat::Quay(site)).ok_or(WayRefused::NoSuch)?;
            w.nodes[id].what = NodeWhat::Landing;
            w.joined_anew();
            Ok(WayDone::Done)
        }
    }
}

/// The link meant, or what took its place since the asker last looked.
fn standing(w: &Ways, link: LinkId) -> Result<LinkId, WayRefused> {
    if w.links.get(link).is_none() { return Err(WayRefused::NoSuch); }
    w.now(link).ok_or(WayRefused::Closed)
}

// ---------------------------------------------------------------- days

impl Ways {
    /// What passed on the days before today goes into the month's gliding mean. Done by the
    /// first act of a day, whichever that is.
    fn turn_to(&mut self, day: Day) {
        let Some(last) = self.today.replace(day) else { return };
        let days = day - last;
        if days <= 0 {
            self.today = Some(last);
            return;
        }
        let keeps = maths::pow(1.0 - 1.0 / GLIDE_DAYS.value, days as f64) as f32;
        for i in 0..self.links.len() {
            let id = LinkId::new(i);
            let l = &mut self.links[id];
            if l.closed.is_some() { continue; }
            let [a, b, c, d] = std::mem::take(&mut l.passed);
            let near = std::mem::take(&mut l.passed_near);
            l.counted = (l.counted as i32 + days).min(calendar::DAYS_IN_YEAR) as u16;
            let new = (days as f32 / l.counted as f32).min(1.0);
            for (mean, n) in l.year.iter_mut().zip([a + b, c + d, near[0], near[1]]) {
                *mean += (n / days as f32 - *mean) * new;
                if *mean < 1.0e-6 { *mean = 0.0; }
            }
            let glide = |mean: &mut f32, passed: f32| {
                *mean = *mean * keeps + passed / days as f32 * (1.0 - keeps);
                // Less than a gram a day is nothing.
                if *mean < 1.0e-6 { *mean = 0.0; }
            };
            glide(&mut l.tonnes[0], a);
            glide(&mut l.tonnes[1], b);
            glide(&mut l.people[0], c);
            glide(&mut l.people[1], d);
            for (mean, n) in l.near.iter_mut().zip(near) { glide(mean, n); }
            self.note_feeling(id);
        }
    }
}

/// Frost, rain, weeds and wheels.
///
/// A path and an earth road are made by what goes on them: used, they stay open, and left
/// alone they grow over. What was built wears whether it is used or not, faster when it is
/// full, and is mended by its owner or falls in.
fn weather(w: &mut Ways, days: i32, day: Day) {
    let years = days.max(0) as f64 / rate::YEAR;
    if years <= 0.0 { return; }
    for i in 0..w.links.len() {
        let id = LinkId::new(i);
        let l = &w.links[id];
        if l.closed.is_some() { continue; }
        let Some(k) = w.kinds.get(l.kind) else { continue };
        if k.natural() || k.fades_years <= 0.0 { continue; }
        let sound = l.sound as f64;
        let now = if k.worn {
            let load = (l.tonnes[0] + l.tonnes[1]) as f64 + PERSON_T.value * (l.people[0] + l.people[1]) as f64;
            let trodden = load / (load + TREAD_T.value);
            if sound > trodden { (sound - years / k.fades_years).max(trodden) } else { (sound + years / HEALS_YEARS.value).min(trodden) }
        } else {
            let full = w.fullness(l, None).min(1.0e3);
            sound - years / k.fades_years * (1.0 + FULL_WEARS.value * full)
        };
        if now <= GONE.value {
            w.links[id].sound = 0.0;
            leave(w, id, day);
        } else {
            w.links[id].sound = now as f32;
            w.note_feeling(id);
        }
    }
}

/// Closes a way that nobody keeps any more. If it had a bed of its own, that is there for whoever goes on
/// foot, and has easier slopes than any path: along the ballast of a dead line, on the towpath beside a
/// dead canal. Of a road that was made the carts keep as much open as they need. From then on it is like
/// any other track: it stays as long as somebody goes there, and grows over when nobody does.
///
/// The old way is not said to have become this one, for its cuttings and banks still lie there for
/// whoever wants to lay rails on them again.
fn leave(w: &mut Ways, id: LinkId, day: Day) {
    let l = w.links[id].clone();
    // From now on nobody falls in with it. As long as it stood until its track was laid, the track of a made road lay on something better, so none was laid, and the
    // road was gone the next moment and all that led to it. Its ends go with [`Ways::shut`], when the track has them.
    w.links[id].closed = Some(day);
    let what = w.kinds.get(l.kind).filter(|k| k.bed).cloned();
    // The least that feet wear, or the best that carts do.
    let is_road = what.as_ref().is_some_and(|k| k.medium == Medium::Road);
    let trodden = |k: &crate::kinds::KindOf| k.worn && k.medium == Medium::Road && k.betters.is_empty() != is_road;
    let kind = w.kinds.iter().find(|(_, k)| trodden(k)).map(|k| k.0);
    if let (Some(what), Some(kind)) = (what, kind) {
        let mut strip = l.strip();
        // A lock is a wall with a plank over it, and one walks round it. Up a slope where wagons went on a
        // rope one walks as well, and nobody waits there for the engine any more.
        for p in &mut strip.pieces { if matches!(p.what, PieceWhat::Lock | PieceWhat::Rope) { p.what = PieceWhat::Level; } }
        if what.locks { strip = beside(strip, what.wide_m / 2.0 + 2.0); }
        let first = w.links.len();
        let length_m = strip.long();
        let plan = LinePlan { kind, line: Line(strip.line), level_m: strip.level, pieces: strip.pieces, length_m, climb_m: if what.locks { [0.0; 2] } else { l.climb_m }, work: Default::default(), on: Vec::new(), in_place: false, via: Vec::new(), guess: 0.0 };
        if open(w, plan, l.ends, Party::Nobody, 1, day).is_ok() {
            for new in (first..w.links.len()).map(LinkId::new) {
                let n = &mut w.links[new];
                if n.kind != kind || n.opened != day || n.owner != Party::Nobody { continue; }
                n.sound = HALF_OPEN;
                // Whoever went on a road goes on.
                if is_road { (n.tonnes, n.people, n.near, n.year) = (l.tonnes, l.people, l.near, l.year); }
                w.note_feeling(new);
            }
        }
    }
    w.shut(id, None, day);
}

/// How much of a track can be told from the grass on the day on which nobody looks after it any more.
const HALF_OPEN: f32 = 0.5;

/// The same course so many metres to its left, from the same beginning to the same end.
fn beside(mut strip: Strip, metres: f64) -> Strip {
    let n = strip.line.len();
    let was = strip.line.clone();
    for i in 1..n.saturating_sub(1) {
        let along = maths::atan2(was[i + 1].y as f64 - was[i - 1].y as f64, was[i + 1].x as f64 - was[i - 1].x as f64);
        strip.line[i] = was[i].step(along + maths::PI / 2.0, metres);
    }
    strip
}

// ---------------------------------------------------------------- nodes

fn node(w: &mut Ways, at: Spot, what: NodeWhat, day: Day) -> NodeId {
    // A town, a gate and a station have one node each, however often they are asked for.
    let one = matches!(what, NodeWhat::Town(_) | NodeWhat::Gate(_) | NodeWhat::Quay(_) | NodeWhat::Station(_) | NodeWhat::Farmland(_));
    if one {
        if let Some((id, _)) = w.nodes.iter().find(|(_, n)| n.gone.is_none() && n.what == what) { return id; }
    }
    let within = if matches!(what, NodeWhat::Town(_)) { TOWN_ON_IT_M } else { ON_IT_M };
    // A crossroads or a ford that is there already becomes the place that stands at it. A
    // landing stays one: a town on a beach has no quay yet.
    let there = w.near().nodes.nearest(at, within, |n| {
        let n = &w.nodes[n];
        let gives = n.what == what || match n.what {
            NodeWhat::Junction | NodeWhat::Ford => true,
            // A village that is given a market, or given one again after the last has ended: that was another town, and all roads lead to where it stood. No two that live
            // are so near to one another.
            NodeWhat::Village(_) | NodeWhat::Town(_) => matches!(what, NodeWhat::Town(_)),
            NodeWhat::Landing => matches!(what, NodeWhat::Quay(_)),
            _ => false,
        };
        // Whoever only wants a place to join takes whatever stands there.
        let gives = gives || matches!(what, NodeWhat::Junction);
        (n.gone.is_none() && gives).then(|| n.at.far(at))
    });
    if let Some((id, _)) = there {
        if !matches!(what, NodeWhat::Junction) && w.nodes[id].what != what {
            w.nodes[id].what = what;
            w.joined_anew();
        }
        // Another road that runs past this one's crossroads is joined to it as well. As long as it was not, a bridge beside its ford led
        // from the crossroads to the other bank, the ford stayed, and every year or two the parish laid one more bridge in the same place.
        if !matches!(what, NodeWhat::Junction) { return id; }
    }
    let id = there.map_or_else(|| w.add_node(at, what, day), |t| t.0);
    // Where a way runs past, it is part of that way from now on. A town beside a river is not
    // on it: whoever wants to load there has to come down to the bank, or build a quay.
    let passing = way_at(w, at, within, |k| match what {
        NodeWhat::Town(_) => w.kinds.get(k).is_none_or(|k| k.medium == Medium::Road),
        NodeWhat::Village(_) | NodeWhat::Gate(_) | NodeWhat::Station(_) | NodeWhat::Farmland(_) => !w.is_wild(k),
        _ => true,
    });
    if let Some((link, along)) = passing {
        let (long, joined) = (w.links[link].length_m, w.links[link].ends.contains(&id));
        if !joined && along > ON_IT_M && along < long - ON_IT_M { w.cut(link, along, Some(id), day); }
    }
    if matches!(what, NodeWhat::Quay(_)) { onto_water(w, id, day); }
    if matches!(what, NodeWhat::Town(_)) { w.joined_anew(); }
    id
}

/// The nearest standing way of a sort that can be come upon anywhere, and how far along.
fn way_at(w: &Ways, at: Spot, within: f64, wanted: impl Fn(WayKindId) -> bool) -> Option<(LinkId, f64)> {
    let around = Bounds::of(&[at]).grown(within);
    w.near()
        .links
        .meeting(&around)
        .into_iter()
        .filter(|l| {
            let l = &w.links[*l];
            l.closed.is_none() && wanted(l.kind) && w.kinds.get(l.kind).is_none_or(|k| !matches!(k.medium, Medium::Sea | Medium::Air | Medium::Wire))
        })
        .filter_map(|l| w.links[l].line.nearest(at).map(|n| (l, n.1, n.2)))
        .filter(|n| n.2 <= within)
        .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))
        .map(|n| (n.0, n.1))
}

/// A quay opens on to the water beside it: to the river that runs past, or to the nearest
/// landing or lane of the lake or the sea.
fn onto_water(w: &mut Ways, quay: NodeId, day: Day) {
    let at = w.nodes[quay].at;
    let already = w.nodes[quay].links.iter().any(|l| w.stands(*l) && w.kinds.get(w.links[*l].kind).is_some_and(|k| is_water(k.medium)));
    if already { return; }
    let Some(link) = w.water_beside(at) else { return };
    let l = &w.links[link];
    let (kind, boats, lanes) = (l.kind, l.boats, l.lanes);
    let Some((_, along, _)) = l.line.nearest(at) else { return };
    let meets = if along <= END_M { l.ends[0] } else if along >= l.length_m - END_M { l.ends[1] } else { w.cut(link, along, None, day).1 };
    let to = w.nodes[meets].at;
    if meets == quay || to == at { return; }
    let high = w.links[link].level_m.first().copied().unwrap_or(0.0);
    let strip = Strip { line: vec![at, to], level: vec![high; 2], pieces: Vec::new() };
    let mut stub = w.new_link(kind, [quay, meets], strip, [0.0; 2], Party::Nobody, lanes, day);
    stub.boats = boats;
    w.add_link(stub);
}

// ---------------------------------------------------------------- opening a way

/// A place along the new way at which something else joins it.
#[derive(Clone, Copy)]
struct Mark { along: f64, node: NodeId }

/// A stretch of the new way that lies on an old link.
struct On { from: f64, to: f64, link: LinkId, stays: bool }

/// Lays out a plan as links. Where it follows a way that is as good already, nothing is
/// laid; where it follows a lesser one, it takes its place; and wherever something else
/// joined the old way, or a way of its own sort crosses it, there is a node. So one plan
/// may become several links in a row. The answer names the first; the others have the
/// numbers after it.
fn open(w: &mut Ways, plan: LinePlan, ends: [NodeId; 2], owner: Party, lanes: u8, day: Day) -> Answer {
    if w.kinds.get(plan.kind).is_none() && !w.kinds.is_empty() { return Err(WayRefused::NoSuch); }
    for e in ends {
        let n = w.nodes.get(e).ok_or(WayRefused::NoSuch)?;
        if n.gone.is_some() { return Err(WayRefused::Closed); }
    }
    if plan.line.0.len() < 2 || plan.level_m.len() != plan.line.0.len() { return Err(WayRefused::NoSuch); }
    if ends[0] == ends[1] { return Err(WayRefused::Same); }
    let kind = plan.kind;
    let mut climb = plan.climb_m;
    let mut strip = Strip { line: plan.line.0, level: plan.level_m, pieces: plan.pieces };

    // Which way round
    let at = ends.map(|e| w.nodes[e].at);
    let (first, last) = (strip.line[0], strip.line[strip.line.len() - 1]);
    if first.far(at[0]) + last.far(at[1]) > first.far(at[1]) + last.far(at[0]) {
        strip = strip.turned();
        climb.reverse();
    }
    // A plan may end at a way that was there already and leads on to the place meant. Then
    // it is joined to that way and not to the place.
    let mut ends = ends;
    for i in 0..2 {
        let spot = if i == 0 { strip.line[0] } else { strip.line[strip.line.len() - 1] };
        if at[i].far(spot) <= LED_M { continue; }
        if let Some(n) = joint(w, spot, kind, day) { ends[i] = n; }
    }
    if ends[0] == ends[1] { return Err(WayRefused::Same); }
    strip.reach(w.nodes[ends[0]].at, true);
    strip.reach(w.nodes[ends[1]].at, false);
    let long = strip.long();
    if long < 0.5 { return Err(WayRefused::Same); }

    let mut marks = vec![Mark { along: 0.0, node: ends[0] }, Mark { along: long, node: ends[1] }];
    let mut on: Vec<On> = Vec::new();
    let steps = Steps::of(&strip, 25.0);
    let mut olds = plan.on.clone();
    olds.sort_unstable();
    olds.dedup();
    // What is cut off an old way where the two part may lie under the new one again further on.
    while let Some(old) = olds.pop() {
        if let Some(old) = w.now(old) { olds.extend(follow(w, old, kind, &strip, &steps, FOLLOWS_M, 50.0, &mut on, &mut marks, day)); }
    }
    // Nobody plans where feet and wheels go. Two tracks laid down on one day in one valley
    // are one track after a week.
    let falls_in = w.kinds.get(kind).is_some_and(|k| k.worn).then_some((&steps, FALLS_IN_M, FALLS_IN_FOR_M));
    // And what lies on the very line of another way is that way, for however short a while. Whoever drew the plan went by an old lane for
    // its last steps into a village and did not say so: it was cut into pieces there, and a second one laid on top of each.
    let closely = Steps::of(&strip, 10.0);
    for (steps, close_m, least_m) in falls_in.into_iter().chain([(&closely, 1.0, END_M)]) {
        let around = Bounds::of(&strip.line).grown(close_m);
        let mut near = w.near().links.meeting(&around);
        while let Some(old) = near.pop() {
            let new = w.stands(old) && w.joins(kind, w.links[old].kind) && !on.iter().any(|o| o.link == old);
            if new && w.links[old].line.bounds().meets(&around) { near.extend(follow(w, old, kind, &strip, steps, close_m, least_m, &mut on, &mut marks, day)); }
        }
    }
    cross(w, kind, &strip, &on, &mut marks, day);
    // A dead line has its bridges still.
    let dead = |l: &LinkId| { let l = &w.links[*l]; l.closed.is_some() && l.became.is_none() && w.kinds.get(l.kind).is_some_and(|k| k.bed) };
    let on_ground = w.kinds.get(kind).is_some_and(|k| matches!(k.medium, Medium::Road | Medium::Rail));
    let beds = if on_ground { w.near().links.meeting(&Bounds::of(&strip.line)) } else { Vec::new() };
    let olds: Vec<LinkId> = on.iter().filter(|o| !o.stays).map(|o| o.link).chain(beds.into_iter().filter(dead).rev()).collect();
    let planned = strip.pieces.clone();
    for old in olds { takes_over(&w.links[old], &mut strip, &planned); }
    if w.kinds.get(kind).is_some_and(|k| k.bed && k.medium != Medium::Road) { off_the_line(w, &strip, day); }

    marks.sort_by(|a, b| a.along.total_cmp(&b.along).then(a.node.cmp(&b.node)));
    // Two marks on one spot: the ends of the plan stay, and of the others the first.
    let mut kept: Vec<Mark> = Vec::with_capacity(marks.len());
    // An old road may run by the very door of the place at the end, and yet not come to it.
    let mut doors: Vec<(NodeId, NodeId)> = Vec::new();
    for m in marks {
        match kept.last_mut() {
            Some(k) if m.node == k.node => {}
            Some(k) if m.along - k.along < 1.0 => {
                if ends.contains(&m.node) != ends.contains(&k.node) { doors.push((m.node, k.node)); }
                if m.node == ends[1] && k.node != ends[0] { *k = m }
            }
            _ => kept.push(m),
        }
    }
    let along = strip.alongs();
    let parts: Vec<Strip> = kept
        .windows(2)
        .map(|m| {
            let mut s = strip.part_of(&along, m[0].along, m[1].along);
            s.reach(w.nodes[m[0].node].at, true);
            s.reach(w.nodes[m[1].node].at, false);
            s
        })
        .collect();
    let climbs = share_climb(climb, &parts.iter().collect::<Vec<_>>());
    let mut first = None;
    for (m, (part, climb)) in kept.windows(2).zip(parts.into_iter().zip(climbs)) {
        let middle = (m[0].along + m[1].along) / 2.0;
        let under = on.iter().find(|o| o.from <= middle && middle <= o.to);
        // From the place at the end to where the old road begins to be the way there is no road yet, though
        // it runs close by.
        let to_the_door = |o: &On| m[1].along - m[0].along <= LED_M && m.iter().any(|m| ends.contains(&m.node) && !w.links[o.link].ends.contains(&m.node));
        if under.is_some_and(|o| o.stays && !to_the_door(o)) || m[0].node == m[1].node { continue; }
        let mut link = w.new_link(kind, [m[0].node, m[1].node], part, climb, owner, lanes, day);
        let old = under.filter(|o| !o.stays).map(|o| o.link).filter(|l| w.stands(*l));
        if let Some(old) = old {
            // Whoever went on the old way goes on the new one.
            let o = &w.links[old];
            let same = o.ends[0] == m[0].node;
            let turn = |x: [f32; 2]| if same { x } else { [x[1], x[0]] };
            (link.tonnes, link.people, link.near, link.year) = (turn(o.tonnes), turn(o.people), o.near, o.year);
        }
        let id = w.add_link(link);
        if let Some(old) = old { w.shut(old, Some(id), day); }
        first = first.or(Some(id));
    }
    for (a, b) in doors {
        let there = |l: &LinkId| { let l = &w.links[*l]; l.closed.is_none() && w.joins(kind, l.kind) && l.ends.contains(&a) && l.ends.contains(&b) };
        if w.nodes[a].gone.is_some() || w.nodes[b].gone.is_some() || w.nodes[a].links.iter().any(there) { continue; }
        let [from, to] = [a, b].map(|n| w.nodes[n].at);
        if from.far(to) < 0.5 || from.far(to) > LED_M { continue; }
        let along = strip.alongs();
        let high = [from, to].map(|s| strip.at(&along, strip_nearest(&strip, s).unwrap_or(0.0)).1);
        let stub = w.new_link(kind, [a, b], Strip { line: vec![from, to], level: high.to_vec(), pieces: Vec::new() }, [(high[1] - high[0]).max(0.0), (high[0] - high[1]).max(0.0)], owner, lanes, day);
        let id = w.add_link(stub);
        first = first.or(Some(id));
    }
    first.map(WayDone::Link).ok_or(WayRefused::Same)
}

/// What carries an old way over a river or through a hill carries the new one too that lies on its course, and where its carts went over a lake on a boat they still do. Whoever
/// drew the new one took that for given (`line/search.rs`), so it stands in no plan and on no bill: without this a road that was laid along an old one went through the river
/// as if it were dry land. Not where the plan has something of its own there, nor where another old one has given it something; but a ford and the ferry behind it are two
/// things, though they touch.
fn takes_over(old: &Link, strip: &mut Strip, planned: &[Piece]) {
    let over = |what: PieceWhat| matches!(what, PieceWhat::Bridge | PieceWhat::Viaduct | PieceWhat::Tunnel | PieceWhat::Ford | PieceWhat::Ferry);
    if !old.pieces.iter().any(|p| over(p.what)) { return; }
    let course = Line(strip.line.clone());
    for p in old.pieces.iter().filter(|p| over(p.what)) {
        let on_it = |metres: f32| old.line.at(metres as f64).and_then(|s| course.nearest_within(s.0, ON_IT_M)).map(|n| n.1 as f32);
        let (Some(a), Some(b)) = (on_it(p.from_m), on_it(p.to_m)) else { continue };
        let (from_m, to_m) = (a.min(b), a.max(b));
        // Along it, and not across.
        if to_m - from_m < (p.to_m - p.from_m) / 2.0 { continue; }
        let meets = |q: &Piece, by: f64| over(q.what) && (q.from_m as f64) < to_m as f64 + by && q.to_m as f64 + by > from_m as f64;
        let own = planned.iter().any(|q| meets(q, END_M)) || strip.pieces.iter().any(|q| meets(q, -1.0));
        if !own { strip.lay_over(Piece { from_m, to_m, ..*p }); }
    }
}

/// Where rails are laid again on a dead line, or a canal is filled, nobody walks there any more.
fn off_the_line(w: &mut Ways, strip: &Strip, day: Day) {
    let course = Line(strip.line.clone());
    let line = Boxed::of(&course);
    let near = w.near().links.meeting(&course.bounds());
    for id in near {
        let l = &w.links[id];
        if l.closed.is_some() || !w.kinds.get(l.kind).is_some_and(|k| k.worn && k.betters.is_empty()) { continue; }
        let on = [0.1, 0.3, 0.5, 0.7, 0.9].into_iter().all(|t| l.line.at(l.length_m * t).is_some_and(|s| line.nearest_within(s.0, FOLLOWS_M).is_some()));
        if on { w.shut(id, None, day); }
    }
}

/// A node at a spot where a way of the same sort runs or ends.
fn joint(w: &mut Ways, spot: Spot, kind: WayKindId, day: Day) -> Option<NodeId> {
    let (link, along) = way_at(w, spot, FOLLOWS_M * 2.0, |k| w.joins(k, kind) || k == kind)?;
    Some(forks(w, link, along, day).0)
}

/// The node at which one turns off a link so far along, and what was cut off behind it if it is new: at the end of the link if that is near, and on its bank where the
/// place lies in the water, if that is not too far to go.
fn forks(w: &mut Ways, id: LinkId, along: f64, day: Day) -> (NodeId, Option<LinkId>) {
    let l = &w.links[id];
    let far = |m: &f64| (m - along).abs();
    let bank = water_at(&l.pieces, l.length_m, along, true).and_then(|w| w.into_iter().flatten().min_by(|a, b| far(a).total_cmp(&far(b))));
    let along = bank.filter(|m| far(m) <= LED_M).unwrap_or(along);
    if along <= END_M.min(l.length_m / 2.0) { return (l.ends[0], None); }
    if along >= l.length_m - END_M { return (l.ends[1], None); }
    let (second, node) = w.cut(id, along, None, day);
    (node, Some(second))
}

/// Spots along a new way at which one looks whether it keeps to an old one, and how far along
/// each lies. The same for every old link that is asked about.
struct Steps { spots: Vec<(f64, Spot)>, apart_m: f64 }

impl Steps {
    fn of(strip: &Strip, apart_m: f64) -> Steps {
        let along = strip.alongs();
        let long = along.last().copied().unwrap_or(0.0);
        let n = (long / apart_m).ceil().max(1.0) as usize;
        let spot = |i: usize| {
            let here = long * i as f64 / n as f64;
            (here, strip.at(&along, here).0)
        };
        // Each is moved to a whole centimetre.
        Steps { spots: (0..=n).map(spot).collect(), apart_m: long / n as f64 + 0.02 }
    }
}

/// Finds the longest stretch on which the new way keeps to an old link, and cuts the old one
/// where they meet and part. Gives the parts that are cut off: the two may meet again there.
///
/// Of an old link that is hardly longer than `least_m` it is enough that the new way goes along it from end to end. A road
/// that lanes have joined lies there in pieces of twenty to fifty metres: as long as nobody knew those again, a second road
/// was laid on top of each and paid for.
#[allow(clippy::too_many_arguments)]
fn follow(w: &mut Ways, old: LinkId, kind: WayKindId, strip: &Strip, steps: &Steps, close_m: f64, least_m: f64, on: &mut Vec<On>, marks: &mut Vec<Mark>, day: Day) -> Vec<LinkId> {
    let mut rest = Vec::new();
    let line = Boxed::of(&w.links[old].line);
    let mut run: Option<[(f64, f64); 2]> = None;
    let whole = w.links[old].length_m;
    let mut best: Option<[(f64, f64); 2]> = (whole < least_m + 2.0 * steps.apart_m).then(|| all_along(&w.links[old], strip, close_m.min(FOLLOWS_M))).flatten().filter(|b| {
        let middle = (b[0].0 + b[1].0) / 2.0;
        !on.iter().any(|o| o.from <= middle && middle <= o.to)
    });
    let is_all_of_it = best.is_some();
    let mut next = if is_all_of_it { steps.spots.len() } else { 0 };
    while let Some((here, spot)) = steps.spots.get(next).copied() {
        // Most of a long way lies nowhere near a short link. As far as one is from it, so far
        // one can go on without looking again.
        let spare = line.at_least(spot) - close_m - 0.05;
        if spare > 0.0 {
            run = None;
            next += (spare / steps.apart_m) as usize + 1;
            continue;
        }
        next += 1;
        // What another old way carries already is not carried twice.
        let carried = on.iter().any(|o| o.from <= here && here <= o.to);
        let near = if carried { None } else { line.nearest_within(spot, close_m) };
        run = match (near, run) {
            (Some(x), None) => Some([(here, x.1); 2]),
            (Some(x), Some([a, _])) => Some([a, (here, x.1)]),
            (None, _) => None,
        };
        if let Some(r) = run {
            if best.is_none_or(|b| r[1].0 - r[0].0 > b[1].0 - b[0].0) { best = Some(r); }
        }
    }
    let Some([a, b]) = best else { return rest };
    // Crossing it is not following it, and neither is touching it at an end.
    if !is_all_of_it && (b.0 - a.0 < least_m || (b.1 - a.1).abs() < least_m / 2.0) { return rest; }
    // A bridge beside a ford is not the ford.
    let held = |p: &crate::Piece| matches!(p.what, PieceWhat::Bridge | PieceWhat::Viaduct | PieceWhat::Tunnel);
    let bridged = strip.pieces.iter().any(|p| held(p) && (p.to_m as f64) > a.0 && (p.from_m as f64) < b.0);
    let waded = w.links[old].pieces.iter().any(|p| matches!(p.what, PieceWhat::Ford | PieceWhat::Ferry));
    let stays = w.as_good(w.links[old].kind, kind);
    if stays && bridged && waded { return rest; }
    if !stays && !w.kinds.get(kind).is_some_and(|k| k.betters.contains(&w.links[old].kind)) { return rest; }
    // In the order of the old link: where on it, and where on the new way.
    let (mut lo, mut hi) = if a.1 <= b.1 { (a, b) } else { (b, a) };
    // Who leaves it in the water has left it on the bank before. If they have been together on no land two boats went side by side for a while, and neither follows the other.
    let water = |m: f64, banks: bool| if m > END_M && whole - m > END_M { water_at(&w.links[old].pieces, whole, m, banks) } else { None };
    let bank = |m: f64, k: usize| water(m, true).and_then(|w| w[k]).unwrap_or(m);
    let (begins, ends) = (bank(lo.1, 1), bank(hi.1, 0));
    if ends - begins >= least_m / 2.0 {
        (lo.1, hi.1) = (begins, ends);
    } else if water(lo.1, false).or(water(hi.1, false)).is_some() {
        return rest;
    }
    let mut covered = old;
    let mut cut_off = 0.0;
    if lo.1 > END_M && whole - lo.1 > END_M {
        let (second, _) = w.cut(old, lo.1, None, day);
        covered = second;
        cut_off = lo.1;
        rest.push(old);
    }
    if whole - hi.1 > END_M && hi.1 - cut_off > END_M { rest.push(w.cut(covered, hi.1 - cut_off, None, day).0); }
    let ends = w.links[covered].ends;
    let places = [(lo.0, ends[0]), (hi.0, ends[1])].map(|(place, node)| {
        // The end of the old link may lie a little farther on.
        let place = strip_nearest(strip, w.nodes[node].at).unwrap_or(place);
        marks.push(Mark { along: place, node });
        place
    });
    // From node to node, and not from where the new way first came near: else what leads up to the node would
    // be taken for a part of the old way, and be missing.
    on.push(On { from: places[0].min(places[1]), to: places[0].max(places[1]), link: covered, stays });
    rest
}

/// Where a short link begins and ends on a new way that goes along all of it: how far along the new one, and along the old,
/// in the order of the new one. None if it does not.
fn all_along(old: &Link, strip: &Strip, close_m: f64) -> Option<[(f64, f64); 2]> {
    let whole = old.length_m;
    let new = Line(strip.line.clone());
    let place = |m: f64| Some((new.nearest_within(old.line.at(m)?.0, close_m)?.1, m));
    let (a, _, b) = (place(0.0)?, place(whole / 2.0)?, place(whole)?);
    // And not across it, nor round by a hairpin whose two legs it joins.
    (whole * 0.8..=whole * 1.25).contains(&(b.0 - a.0).abs()).then_some(if a.0 <= b.0 { [a, b] } else { [b, a] })
}

fn strip_nearest(strip: &Strip, at: Spot) -> Option<f64> {
    Line(strip.line.clone()).nearest(at).filter(|n| n.2 <= LED_M).map(|n| n.1)
}

/// Where a way of its own sort crosses the new one at about the same height, the two are
/// joined. Anything else goes over or under.
fn cross(w: &mut Ways, kind: WayKindId, strip: &Strip, on: &[On], marks: &mut Vec<Mark>, day: Day) {
    let along = strip.alongs();
    let long = along.last().copied().unwrap_or(0.0);
    let line = Line(strip.line.clone());
    let around = line.bounds();
    let boxes = Boxed::of(&line);
    let mut others = w.near().links.meeting(&around);
    others.retain(|l| {
        let o = &w.links[*l];
        o.closed.is_none() && w.joins(kind, o.kind) && !on.iter().any(|x| x.link == *l) && o.line.bounds().meets(&around)
    });
    for other in others {
        // Farthest along the other first, so that what lies before it keeps its place when
        // the link is cut.
        let mut meets = crossings(&line, &along, &boxes, &w.links[other].line);
        meets.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (here, there) in meets {
            let taken = marks.iter().any(|m| (m.along - here).abs() < END_M);
            let followed = on.iter().any(|o| o.from <= here && here <= o.to);
            let o = &w.links[other];
            if taken || followed || here < END_M || here > long - END_M { continue; }
            let high = strip.at(&along, here).1;
            let theirs = o.strip();
            let level = theirs.at(&theirs.alongs(), there).1;
            if (high - level).abs() as f64 > SAME_LEVEL_M.value { continue; }
            // No train turns off where wagons hang on a rope. Whatever meets such a slope goes over or under it.
            let on_a_rope = |pieces: &[crate::Piece], m: f64| pieces.iter().any(|p| p.what == PieceWhat::Rope && (p.from_m as f64) < m && m < p.to_m as f64);
            if on_a_rope(&strip.pieces, here) || on_a_rope(&theirs.pieces, there) { continue; }
            // Two tracks that meet in a river meet on its bank: nobody turns off in the middle of a ford or of a bridge.
            let Some((here, there)) = on_the_bank((&line, &strip.pieces, here), (&o.line, &theirs.pieces, there)) else { continue };
            if here < END_M || here > long - END_M || marks.iter().any(|m| (m.along - here).abs() < END_M) { continue; }
            let node = if there <= END_M.min(o.length_m / 2.0) {
                o.ends[0]
            } else if there >= o.length_m - END_M {
                o.ends[1]
            } else {
                w.cut(other, there, None, day).1
            };
            marks.push(Mark { along: here, node });
        }
    }
}

/// If a way is over water there, or in it, or with `banks` on the bank itself: where it comes out of that on either side. None for the one where it ends in the water. A bridge has its feet on the land,
/// and a link that is nothing but that has its two ends there.
fn water_at(pieces: &[Piece], long: f64, m: f64, banks: bool) -> Option<[Option<f64>; 2]> {
    /// The books have a river as wide as it runs, and its banks stand under water in winter: on either side up to half as much again, and never more than six metres of
    /// them (`land::bed_of`), or three times that where the road goes down them aslant. Beside that a step of dry ground.
    const BANK_M: f64 = 18.0;
    const STEP_M: f64 = 2.0;
    let bank = |p: &Piece| ((p.to_m - p.from_m) as f64 / 2.0).min(BANK_M) + STEP_M;
    let p = pieces.iter().find(|p| { let by = if banks { bank(p) } else { 0.0 }; p.is_over_water() && p.from_m as f64 - by <= m && m <= p.to_m as f64 + by })?;
    let comes_out = |rest: f64| p.what == PieceWhat::Bridge || rest > 1.0;
    let (from, to) = (p.from_m as f64, p.to_m as f64);
    Some([comes_out(from).then(|| (from - bank(p)).max(0.0)), comes_out(long - to).then(|| (to + bank(p)).min(long))])
}

/// The place on either of two ways at which they join that cross at so many metres along each: there, or where both come out of the
/// water in which they cross, on that bank on which they are nearer to each other. None where one of them is all water, and where they have no bank in common, as two boats
/// that pass each other out at sea.
fn on_the_bank(a: (&Line, &[Piece], f64), b: (&Line, &[Piece], f64)) -> Option<(f64, f64)> {
    let over = |(line, pieces, m): (&Line, &[Piece], f64)| -> Vec<(f64, Spot)> {
        let places = water_at(pieces, line.length_m(), m, false).map_or(vec![m], |w| w.into_iter().flatten().collect());
        places.into_iter().filter_map(|m| line.at(m).map(|s| (m, s.0))).collect()
    };
    let (on_a, on_b) = (over(a), over(b));
    let pairs = on_a.iter().flat_map(|p| on_b.iter().map(move |q| (p.1.far(q.1), p.0, q.0)));
    pairs.min_by(|x, y| x.0.total_cmp(&y.0)).filter(|p| p.0 <= LED_M).map(|p| (p.1, p.2))
}

/// Where two lines cross: metres along the one and along the other. `boxes` are those of the first.
pub(crate) fn crossings(a: &Line, along_a: &[f64], boxes: &Boxed, b: &Line) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    // Most lines that lie in the same country come nowhere near each other.
    let near = boxes.meeting(b.bounds());
    if near.is_empty() { return out; }
    let mut along_b: Vec<f64> = Vec::new();
    for (j, q) in b.0.windows(2).enumerate() {
        let box_q = Bounds::of(q);
        for i in near.iter().filter(|(b, _)| b.meets(&box_q)).flat_map(|(_, i)| i.clone()) {
            let p = &a.0[i..i + 2];
            if !Bounds::of(p).meets(&box_q) || !base::geo::cross(p[0], p[1], q[0], q[1]) { continue; }
            if along_b.is_empty() { along_b = crate::net::alongs(&b.0); }
            let part = |x: Spot, y: Spot, s: Spot, t: Spot| {
                let (d, e) = (x.side(s, t) as f64, y.side(s, t) as f64);
                if d == e { 0.5 } else { (d / (d - e)).clamp(0.0, 1.0) }
            };
            let here = along_a[i] + part(p[0], p[1], q[0], q[1]) * p[0].far(p[1]);
            let there = along_b[j] + part(q[0], q[1], p[0], p[1]) * q[0].far(q[1]);
            if out.iter().all(|o| (o.0 - here).abs() > 1.0) { out.push((here, there)); }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metres(x: f64, y: f64) -> Spot { Spot::from_m(x, y) }
    fn piece(what: PieceWhat, from_m: f32, to_m: f32) -> Piece { Piece { what, from_m, to_m, high_m: 1.0, material: None, by: None } }
    fn road(w: &mut Ways, line: [Spot; 2], pieces: Vec<Piece>) -> LinkId {
        let ends = line.map(|s| w.add_node(s, NodeWhat::Junction, Day(0)));
        let link = w.new_link(WayKindId(0), ends, Strip { line: line.to_vec(), level: vec![0.0; 2], pieces }, [0.0; 2], Party::Nobody, 1, Day(0));
        w.add_link(link)
    }

    /// Whoever asks for a place on a road beside which another has its crossroads gets that, and the road comes to it. Without it a bridge was laid beside a ford that stayed.
    #[test]
    fn a_road_is_joined_to_the_crossroads_it_runs_past() {
        let mut w = Ways::new();
        let mine = road(&mut w, [metres(0.0, 0.0), metres(1000.0, 0.0)], vec![piece(PieceWhat::Ford, 410.0, 430.0)]);
        let other = road(&mut w, [metres(500.0, 3.0), metres(500.0, 900.0)], Vec::new());
        let there = w.links[other].ends[0];
        assert_eq!(act(&mut w, WayAct::Node { at: metres(500.0, 0.0), what: NodeWhat::Junction }, Day(1)), Ok(WayDone::Node(there)));
        assert_eq!(w.links[mine].ends[1], there);
        assert_eq!(w.nodes[there].links.iter().filter(|l| w.links[**l].closed.is_none()).count(), 3);
    }

    /// A lane that comes to a road where that is in the water forks from it on the bank.
    #[test]
    fn a_branch_in_a_ford_is_on_the_bank() {
        let mut w = Ways::new();
        let link = road(&mut w, [metres(0.0, 0.0), metres(1000.0, 0.0)], vec![piece(PieceWhat::Ford, 410.0, 430.0)]);
        let Ok(WayDone::Two(_, second)) = act(&mut w, WayAct::Branch { link, at: metres(425.0, 3.0) }, Day(1)) else { panic!("it is cut") };
        assert_eq!(w.nodes[w.links[second].ends[0]].at, metres(442.0, 0.0));
    }

    /// A road laid over an old one has the boat of that and the ford before it, though the one begins where the other ends.
    #[test]
    fn a_new_road_keeps_the_ford_and_the_ferry_of_the_old() {
        let mut w = Ways::new();
        let line = [metres(0.0, 0.0), metres(5000.0, 0.0)];
        let old = road(&mut w, line, vec![piece(PieceWhat::Level, 0.0, 1000.0), piece(PieceWhat::Ford, 1000.0, 1060.0), piece(PieceWhat::Ferry, 1060.0, 4000.0), piece(PieceWhat::Level, 4000.0, 5000.0)]);
        let mut strip = Strip { line: line.to_vec(), level: vec![0.0; 2], pieces: vec![piece(PieceWhat::Level, 0.0, 5000.0)] };
        let planned = strip.pieces.clone();
        takes_over(&w.links[old], &mut strip, &planned);
        assert_eq!(strip.pieces.iter().map(|p| p.what).collect::<Vec<_>>(), [PieceWhat::Level, PieceWhat::Ford, PieceWhat::Ferry, PieceWhat::Level]);
    }

    /// A road that goes the whole way of another, most of which is a ferry, is no second road beside it.
    #[test]
    fn a_road_that_is_all_ferry_is_followed() {
        let mut w = Ways::new();
        let line = [metres(0.0, 0.0), metres(5000.0, 0.0)];
        let old = road(&mut w, line, vec![piece(PieceWhat::Ferry, 4.0, 4990.0), piece(PieceWhat::Level, 4990.0, 5000.0)]);
        let strip = Strip { line: vec![metres(10.0, 1.0), metres(4980.0, 1.0)], level: vec![0.0; 2], pieces: vec![piece(PieceWhat::Level, 0.0, 4970.0)] };
        let (mut on, mut marks) = (Vec::new(), Vec::new());
        follow(&mut w, old, WayKindId(0), &strip, &Steps::of(&strip, 25.0), FOLLOWS_M, 50.0, &mut on, &mut marks, Day(1));
        assert_eq!(on.iter().map(|o| (o.link, o.stays)).collect::<Vec<_>>(), [(old, true)]);
    }

    /// Two tracks that cross in a river meet on one of its banks.
    #[test]
    fn nobody_turns_off_in_the_middle_of_a_ford() {
        let (a, b) = (Line(vec![metres(0.0, 0.0), metres(1000.0, 0.0)]), Line(vec![metres(480.0, -400.0), metres(520.0, 400.0)]));
        let (on_a, on_b) = ([piece(PieceWhat::Ford, 490.0, 510.0)], [piece(PieceWhat::Ford, 390.0, 411.0)]);
        let (here, there) = on_the_bank((&a, &on_a, 500.0), (&b, &on_b, 400.5)).expect("there are banks");
        assert!(water_at(&on_a, 1000.0, here, false).is_none() && water_at(&on_b, 801.0, there, false).is_none(), "{here} {there}");
        // The bank is there as well where somebody has turned off on it before and the road is cut just there, and at the foot of a bridge that is a link of its own.
        assert_eq!(on_the_bank((&a, &[piece(PieceWhat::Ford, 500.0, 992.0)], 980.0), (&Line(vec![metres(980.0, -5.0), metres(980.0, 5.0)]), &[], 5.0)), Some((1000.0, 5.0)));
        assert_eq!(on_the_bank((&a, &[piece(PieceWhat::Bridge, 0.0, 1000.0)], 30.0), (&Line(vec![metres(30.0, -5.0), metres(30.0, 5.0)]), &[], 5.0)), Some((0.0, 5.0)));
        assert_eq!(on_the_bank((&a, &[], 500.0), (&b, &[], 400.5)), Some((500.0, 400.5)));
        assert_eq!(on_the_bank((&a, &[piece(PieceWhat::Bridge, 0.0, 1000.0)], 500.0), (&b, &[], 400.0)), None);
        assert_eq!(on_the_bank((&a, &[piece(PieceWhat::Ferry, 100.0, 900.0)], 500.0), (&b, &[piece(PieceWhat::Ferry, 50.0, 750.0)], 400.0)), None);
    }
}
