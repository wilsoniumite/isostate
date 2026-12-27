//! Lanes over open water: where boats land on lakes and coasts, and how they go from one
//! landing to another.
//!
//! Along a shore the best places come first, sheltered and with level ground behind, and no
//! two are close to each other. Between landings a lane is looked for over the water, and
//! drawn only when the way round by the others is a good deal longer. So the sea has a net
//! as spare as that of the roads.

use crate::boxes::Boxes;
use crate::given::*;
use crate::net::Strip;
use crate::queue::Queue;
use crate::relief::{BEYOND, CELL_M, Relief, WET};
use crate::water::LONG_AGO;
use crate::{Link, NodeWhat, Piece, PieceWhat, Water, Ways};
use base::geo::Bounds;
use base::*;
use facts::Medium;
use land::{Land, Pond};
use rayon::prelude::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Port { pub node: NodeId, pub at: Spot }

pub(crate) fn landings_on_coast(w: &mut Ways, relief: &Relief, ports: &mut Vec<Port>) {
    let mut shore: Vec<(u64, Spot)> = relief.shore().into_par_iter().map(|s| ((shelter(relief, s) * 1.0e6) as u64, s)).collect();
    // The best first; between equals the one farther south and west, for want of a reason.
    shore.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    settle(w, shore.into_iter().map(|s| s.1), ports);
}

pub(crate) fn landings_on_lake(w: &mut Ways, relief: &Relief, pond: &Pond, ports: &mut Vec<Port>) {
    // A pond one can walk round has no boats that carry anything, unless a river runs
    // through it.
    let km2 = pond.edge.area_m2() / 1.0e6;
    if km2 < 4.0 { return; }
    let line = Line(pond.edge.0.iter().copied().chain(pond.edge.0.first().copied()).collect());
    let n = (line.length_m() / 500.0).ceil().max(1.0) as usize;
    let mut shore: Vec<(u64, Spot)> = (0..n)
        .filter_map(|i| line.at(line.length_m() * i as f64 / n as f64))
        .map(|(s, _)| ((shelter(relief, s) * 1.0e6) as u64, s))
        .collect();
    shore.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    settle(w, shore.into_iter().map(|s| s.1), ports);
}

/// How good a place is to land: land on many sides keeps the wind off, and level ground
/// behind the beach lets a cart come down. 0 to 1.
fn shelter(relief: &Relief, s: Spot) -> f64 {
    let mut land = 0;
    for k in 0..16 {
        for far in [1_000.0, 2_000.0, 4_000.0] {
            let p = s.step(maths::TAU * k as f64 / 16.0, far);
            if relief.what(p.x as f64, p.y as f64) & (WET | BEYOND) == 0 { land += 1; }
        }
    }
    let look = relief.look(s.x as f64, s.y as f64);
    let steep = maths::hypot(look.leans[0], look.leans[1]);
    // Land on all sides is a pond; half of it is a straight coast.
    let kept = (land as f64 / 48.0).min(0.9) / 0.9;
    0.6 * kept + 0.4 * (1.0 - (steep / 0.1).min(1.0))
}

fn settle(w: &mut Ways, best_first: impl Iterator<Item = Spot>, ports: &mut Vec<Port>) {
    let apart = LANDING_KM.value * 1000.0;
    let mut taken: crate::boxes::Boxes<u32> = crate::boxes::Boxes::new(apart);
    for (i, p) in ports.iter().enumerate() { taken.put(p.at, i as u32); }
    for s in best_first {
        if taken.nearest(s, apart, |p| Some(ports[p as usize].at.far(s))).is_some() { continue; }
        taken.put(s, ports.len() as u32);
        ports.push(Port { node: w.add_node(s, NodeWhat::Landing, LONG_AGO), at: s });
    }
}

/// Draws lanes between landings on one sort of water. `boats` says of a spot what water lies there, and which part of
/// each month it is open there.
pub(crate) fn lay_lanes(w: &mut Ways, relief: &Relief, kind: WayKindId, ports: &[Port], water: u8, boats: impl Fn(Spot) -> Water) {
    if ports.len() < 2 { return; }
    const FARTHEST_M: f64 = 150_000.0;
    // From each to its nearest few, and to the nearest on every side.
    let mut pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
    for (i, p) in ports.iter().enumerate() {
        let mut others: Vec<(f64, usize)> = ports.iter().enumerate().filter(|(j, _)| *j != i).map(|(j, q)| (p.at.far(q.at), j)).filter(|o| o.0 <= FARTHEST_M).collect();
        others.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut sides = [false; 8];
        for (n, (_, j)) in others.iter().enumerate() {
            let q = ports[*j].at;
            let angle = maths::atan2(q.y as f64 - p.at.y as f64, q.x as f64 - p.at.x as f64) + maths::PI;
            let side = ((angle / maths::TAU * 8.0) as usize).min(7);
            if n < 4 || !sides[side] { pairs.insert((i.min(*j), i.max(*j))); }
            sides[side] = true;
        }
    }
    let pairs: Vec<(usize, usize)> = pairs.into_iter().collect();
    let mut sailed: Vec<(f64, usize, usize, Vec<Spot>)> = pairs
        .par_iter()
        .filter_map(|(a, b)| {
            let line = sail(relief, ports[*a].at, ports[*b].at, water)?;
            Some((Line(line.clone()).length_m(), *a, *b, line))
        })
        .collect();
    // The shortest first. A longer one is drawn only where the short ones make a detour.
    sailed.sort_by(|x, y| x.0.total_cmp(&y.0).then((x.1, x.2).cmp(&(y.1, y.2))));
    let mut net: Vec<Vec<(usize, f64)>> = vec![Vec::new(); ports.len()];
    for (long, a, b, line) in sailed {
        if within(&net, a, b, long * LANE_ROUND.value) { continue; }
        net[a].push((b, long));
        net[b].push((a, long));
        let level = vec![relief.high_at(line[line.len() / 2]) as f32; line.len()];
        let (ice, other) = (boats(ports[a].at), boats(ports[b].at));
        let strip = Strip { line, level, pieces: Vec::new() };
        let mut link = w.new_link(kind, [ports[a].node, ports[b].node], strip, [0.0; 2], Party::Nobody, u8::MAX, LONG_AGO);
        link.lies_on(Water { open: std::array::from_fn(|m| ice.open[m].min(other.open[m])), ..ice });
        // Shut all year: no lane.
        if link.boats.iter().all(|b| *b == 0) { continue; }
        w.add_link(link);
    }
}

/// Makes the open sea wider or narrower than the map has it ([`Ways::widen_sea`]): every lane is told which part of it runs
/// farther than [`OFFSHORE_KM`] from land. Over to an islet or across a bay it is as far as before.
pub(crate) fn widen(w: &mut Ways, land: &Land, times: f64) {
    if times == 1.0 || !times.is_finite() || times <= 0.0 { return; }
    const STEP_M: f64 = 500.0;
    let off = OFFSHORE_KM.value * 1000.0;
    let mut shore: Boxes<Spot> = Boxes::new(2_000.0);
    for s in w.relief(land).shore() { shore.put(s, s); }
    let at_sea = |w: &Ways, l: &Link| w.is_wild(l.kind) && w.kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Sea);
    let lanes: Vec<LinkId> = w.links.iter().filter(|(_, l)| at_sea(w, l)).map(|l| l.0).collect();
    for id in lanes {
        let l = &w.links[id];
        let n = (l.length_m / STEP_M).ceil().max(1.0) as usize;
        let is_open = |k: usize| l.line.at((k as f64 + 0.5) / n as f64 * l.length_m).is_some_and(|(s, _)| shore.nearest(s, off, |c| Some(c.far(s))).is_none());
        let open: Vec<bool> = (0..n).map(is_open).collect();
        if !open.contains(&true) { continue; }
        // From one end to the other, so that whatever cuts the lane in two later finds each piece in its place.
        let mut pieces: Vec<Piece> = Vec::new();
        let mut k = 0;
        while k < n {
            let to = (k..n).find(|j| open[*j] != open[k]).unwrap_or(n);
            let along = |k: usize| (k as f64 / n as f64 * l.length_m) as f32;
            let (what, high_m) = if open[k] { (PieceWhat::OpenSea, times as f32) } else { (PieceWhat::Level, 0.0) };
            pieces.push(Piece { what, from_m: along(k), to_m: along(to), high_m, material: None, by: None });
            k = to;
        }
        w.links[id].pieces = pieces;
    }
    w.joined_anew();
}

/// Can one come from a to b on the net in no more than so many metres?
fn within(net: &[Vec<(usize, f64)>], a: usize, b: usize, most: f64) -> bool {
    let mut best = vec![f64::INFINITY; net.len()];
    let mut queue: Queue<u32> = Queue::new();
    best[a] = 0.0;
    queue.put(0, a as u32);
    while let Some((cost, i)) = queue.take() {
        let i = i as usize;
        if i == b { return best[b] <= most; }
        if (best[i] * 100.0) as u64 != cost { continue; }
        for (o, long) in &net[i] {
            let far = best[i] + long;
            if far <= most && far < best[*o] {
                best[*o] = far;
                queue.put((far * 100.0) as u64, *o as u32);
            }
        }
    }
    false
}

/// A way over the water from one bank to another, straight where nothing stands between.
pub(crate) fn sail(relief: &Relief, from: Spot, to: Spot, water: u8) -> Option<Vec<Spot>> {
    // The water in front of a landing may be a little way off.
    const BANK_M: f64 = 1_200.0;
    if relief.afloat(from, to, water, BANK_M) { return Some(vec![from, to]); }
    let step = 3.0 * CELL_M;
    let far = from.far(to);
    let around = Bounds::of(&[from, to]).grown(far * 0.5 + 20_000.0);
    let (lo_x, lo_y) = (around.lo.x as f64, around.lo.y as f64);
    let count = |lo: i32, hi: i32| (((hi as f64 - lo as f64) / geo::CM_IN_M / step) as usize + 1).max(1);
    let (wide, tall) = (count(around.lo.x, around.hi.x), count(around.lo.y, around.hi.y));
    let step_cm = step * geo::CM_IN_M;
    let middle = |i: usize| (lo_x + ((i % wide) as f64 + 0.5) * step_cm, lo_y + ((i / wide) as f64 + 0.5) * step_cm);
    let is_open = |i: usize| {
        let (x, y) = middle(i);
        let what = relief.what(x, y);
        what & water != 0 && what & BEYOND == 0
    };
    // The nearest open water to a landing.
    let launch = |s: Spot| {
        let (cx, cy) = (((s.x as f64 - lo_x) / step_cm) as i64, ((s.y as f64 - lo_y) / step_cm) as i64);
        let mut best: Option<(f64, usize)> = None;
        for y in (cy - 6).max(0)..=(cy + 6).min(tall as i64 - 1) {
            for x in (cx - 6).max(0)..=(cx + 6).min(wide as i64 - 1) {
                let i = y as usize * wide + x as usize;
                if !is_open(i) { continue; }
                let (mx, my) = middle(i);
                let d = maths::hypot(mx - s.x as f64, my - s.y as f64);
                if best.is_none_or(|b| d < b.0) { best = Some((d, i)); }
            }
        }
        best.map(|b| b.1)
    };
    let (start, goal) = (launch(from)?, launch(to)?);
    let (gx, gy) = middle(goal);
    let left = |i: usize| {
        let (x, y) = middle(i);
        maths::hypot(x - gx, y - gy) as u64
    };
    let mut cost = vec![u64::MAX; wide * tall];
    let mut came = vec![u32::MAX; wide * tall];
    let mut queue: Queue<u32> = Queue::new();
    cost[start] = 0;
    queue.put(left(start), start as u32);
    let mut done = vec![false; wide * tall];
    while let Some((_, i)) = queue.take() {
        let i = i as usize;
        if std::mem::replace(&mut done[i], true) { continue; }
        if i == goal { break; }
        let (x, y) = ((i % wide) as i64, (i / wide) as i64);
        for (dx, dy) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= wide as i64 || ny >= tall as i64 { continue; }
            let o = ny as usize * wide + nx as usize;
            if done[o] || !is_open(o) { continue; }
            let long = if dx != 0 && dy != 0 { step_cm * std::f64::consts::SQRT_2 } else { step_cm };
            let next = cost[i] + long as u64;
            if next < cost[o] {
                cost[o] = next;
                came[o] = i as u32;
                queue.put(next + left(o), o as u32);
            }
        }
    }
    if cost[goal] == u64::MAX { return None; }
    let mut path = vec![to];
    let mut i = goal;
    loop {
        let (x, y) = middle(i);
        path.push(Spot::new(x as i32, y as i32));
        if came[i] == u32::MAX { break; }
        i = came[i] as usize;
    }
    path.push(from);
    path.reverse();
    // Pulled tight: from each spot straight to the farthest one in open sight.
    let mut out = vec![from];
    let mut at = 0;
    let last = path.len() - 1;
    while at < last {
        let mut to = last;
        while to > at + 1 {
            let ends = if at == 0 || to == last { BANK_M } else { 0.0 };
            if relief.afloat(path[at], path[to], water, ends) { break; }
            to = at + ((to - at) * 2 / 3).max(1);
        }
        out.push(path[to]);
        at = to;
    }
    Some(out)
}
