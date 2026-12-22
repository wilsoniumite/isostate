//! The two nearest markets of every tract.
//!
//! Everything is swept outward from all towns at once: first over the ways, from node to
//! node, then from every place along a road or a river out over the ground, from tract to
//! tract. Each place keeps the two cheapest towns that come to it and passes both on, so
//! one sweep is enough for a border between markets and for what lies behind it.
//!
//! The load goes the other way, from the farm to the town. So every climb here is the
//! climb of somebody who comes towards the town.

use crate::fares::Fares;
use crate::given::*;
use crate::ground::wade_km;
use crate::pack::{OPEN, Weight, weigh_link};
use crate::queue::{FAR, Queue, whole};
use crate::relief::{BEYOND, Relief, WET};
use crate::{NodeWhat, Rates, Reaching, Ways};
use base::*;
use facts::{Catalogue, Medium, Travels};
use land::Land;

/// One town that a place can sell in.
#[derive(Clone, Copy, Debug)]
struct Market { town: u32, cost: u64, km: f32 }

const NONE: Market = Market { town: u32::MAX, cost: u64::MAX, km: 0.0 };

/// The two cheapest, the cheaper first, never the same town twice.
type Two = [Market; 2];

fn put_in(two: &mut Two, m: Market) -> bool {
    if m.cost >= FAR { return false; }
    if m.town == two[0].town {
        if m.cost >= two[0].cost { return false; }
        two[0] = m;
        return true;
    }
    if m.cost < two[0].cost {
        two[1] = two[0];
        two[0] = m;
        return true;
    }
    if m.cost < two[1].cost {
        two[1] = m;
        return true;
    }
    false
}

pub(crate) fn reaching(w: &Ways, land: &Land, towns: &[(TownId, NodeId)], rates: &Rates, all: &Catalogue) -> Table<TractId, Reaching> {
    let fares = Fares::for_loads(rates, Travels::Sacks, all);
    let relief = w.relief(land);
    let at_nodes = over_ways(w, towns, &fares);
    let mut at_tracts = beside_ways(w, land, relief, &at_nodes, &fares);
    over_ground(land, relief, &mut at_tracts, &fares);
    let of = |m: Market| (m.town != u32::MAX).then(|| (towns[m.town as usize].0, (m.cost as f64 / 1.0e6) as f32));
    // What nobody reaches is no kilometres away: that is how `NONE` stands.
    Table::from_vec(at_tracts.into_iter().map(|two| Reaching { near: of(two[0]), next: of(two[1]), km: two[0].km, next_km: two[1].km }).collect())
}

/// What is known at every node after the first part: for each family of vehicle and for
/// the ground, by node and then by standing.
struct AtNodes { wide: usize, two: Vec<Two> }

fn over_ways(w: &Ways, towns: &[(TownId, NodeId)], fares: &Fares) -> AtNodes {
    let wide = fares.families + 1;
    let ground = wide - 1;
    let pack = w.pack();
    let mut two = vec![[NONE; 2]; w.nodes.len() * wide];
    let mut settled = vec![0u8; two.len()];
    let mut queue: Queue<(u32, u32, f32)> = Queue::new();
    for (i, (_, node)) in towns.iter().enumerate() {
        if w.nodes.get(*node).is_some_and(|n| n.gone.is_none()) { queue.put(0, ((node.index() * wide + ground) as u32, i as u32, 0.0)); }
    }
    // Each link weighed once for whoever goes towards its first end, and towards its second.
    let weights: Vec<[Weight; 2]> = w.links.rows().iter().map(|l| if l.closed.is_none() { [weigh_link(l, false), weigh_link(l, true)] } else { [Weight::default(); 2] }).collect();
    while let Some((cost, (at, town, km))) = queue.take() {
        let i = at as usize;
        let known = &mut two[i];
        if settled[i] == 2 || (settled[i] == 1 && known[0].town == town) { continue; }
        known[settled[i] as usize] = Market { town, cost, km };
        settled[i] += 1;
        let (node, standing) = (i / wide, i % wide);
        let row = &w.nodes.rows()[node];
        let bare = matches!(row.what, NodeWhat::Landing);
        let mut off = f64::INFINITY;
        for l in &row.links {
            let link = &w.links[*l];
            let kind = link.kind.0 as u16;
            if link.closed.is_some() || !fares.of(kind).runs { continue; }
            let family = fares.family(kind);
            if standing == ground {
                queue.put(cost + whole(fares.load(kind, bare)), ((node * wide + family) as u32, town, km));
            } else if standing == family {
                off = off.min(fares.load(kind, bare));
                // The load comes from the other end to this one.
                let weight = &weights[l.index()][usize::from(link.ends[1].index() == node)];
                let to = link.other_end(NodeId::new(node)).index() * wide + family;
                if settled[to] < 2 { queue.put(cost + whole(fares.along(kind, weight)), (to as u32, town, km + weight.km)); }
            }
        }
        if let Some(c) = pack.corner(NodeId::new(node)).filter(|_| fares.of(OPEN).runs) {
            let family = fares.family(OPEN);
            for k in pack.from(c) {
                let s = pack.stretch(k);
                if s.kind != OPEN { continue; }
                if standing == ground {
                    queue.put(cost + whole(fares.load(OPEN, false)), ((node * wide + family) as u32, town, km));
                    break;
                }
                if standing != family { break; }
                off = off.min(fares.load(OPEN, false));
                let to = pack.corners[s.to as usize].node.index() * wide + family;
                if settled[to] < 2 { queue.put(cost + whole(fares.along(OPEN, &s.weight.back())), (to as u32, town, km + s.weight.km)); }
            }
        }
        if standing != ground && off.is_finite() { queue.put(cost + whole(off), ((node * wide + ground) as u32, town, km)); }
    }
    AtNodes { wide, two }
}

/// The tract in use at a spot. The sheet knows those of the first day.
fn tract_now(land: &Land, relief: &Relief, s: Spot) -> Option<TractId> {
    let id = relief.tract(s)?;
    if land.tracts[id].into.is_empty() { Some(id) } else { land.tract_at(s) }
}

/// Every tract that a road or a river passes can sell by it, wherever the farm's own track
/// comes out.
fn beside_ways(w: &Ways, land: &Land, relief: &Relief, at: &AtNodes, fares: &Fares) -> Vec<Two> {
    const STEP_M: f64 = 250.0;
    let mut out = vec![[NONE; 2]; land.tracts.len()];
    let open = *fares.of(OPEN);
    // A cart goes over its own fields at the pace of the pack horse.
    let field_km = |kind: u16| if open.runs { open.km } else { fares.of(kind).km };
    let mut offer = |tract: TractId, from: Spot, m: Market, extra: f64, per_km: f64| {
        let km = land.tracts[tract].middle.far(from) * WINDS.value / 1000.0;
        put_in(&mut out[tract.index()], Market { town: m.town, cost: m.cost.saturating_add(whole(extra + km * per_km)), km: m.km + km as f32 });
    };
    for (_, l) in w.links.iter() {
        let kind = l.kind.0 as u16;
        if l.closed.is_some() || !fares.of(kind).runs { continue; }
        let Some(k) = w.kinds.get(l.kind) else { continue };
        let by_boat = k.medium == Medium::River && k.natural();
        if !k.feet && !by_boat { continue; }
        let family = fares.family(kind);
        let ends = l.ends.map(|e| at.two[e.index() * at.wide + family]);
        if ends[0][0].town == u32::MAX && ends[1][0].town == u32::MAX { continue; }
        // To the first end the load goes back along the link, to the second forth.
        let weights = [weigh_link(l, false), weigh_link(l, true)];
        let whole_link = weights.map(|x| fares.along(kind, &x));
        let load = fares.load(kind, by_boat);
        let n = (l.length_m / STEP_M).ceil().max(1.0) as usize;
        let mut walk = Walker::new(&l.line.0);
        for i in 0..=n {
            let share = i as f64 / n as f64;
            let spot = walk.at(l.length_m * share);
            let Some(tract) = tract_now(land, relief, spot) else { continue };
            for end in 0..2 {
                let part = if end == 0 { share } else { 1.0 - share };
                for m in ends[end] {
                    if m.town == u32::MAX { continue; }
                    let m = Market { km: m.km + (l.length_m / 1000.0 * part) as f32, ..m };
                    offer(tract, spot, m, load + whole_link[end] * part, field_km(kind));
                }
            }
        }
    }
    // And what can be brought to a node on somebody's back.
    if open.runs {
        for (i, n) in w.nodes.rows().iter().enumerate() {
            let two = at.two[i * at.wide + at.wide - 1];
            if n.gone.is_some() || two[0].town == u32::MAX { continue; }
            let Some(tract) = tract_now(land, relief, n.at) else { continue };
            for m in two {
                if m.town != u32::MAX { offer(tract, n.at, m, 2.0 * open.load, open.km); }
            }
        }
    }
    out
}

/// Goes along a line once, from its beginning to its end.
struct Walker<'a> { line: &'a [Spot], next: usize, passed: f64, step: f64 }

impl<'a> Walker<'a> {
    fn new(line: &'a [Spot]) -> Self {
        let step = if line.len() > 1 { line[0].far(line[1]) } else { 0.0 };
        Self { line, next: 1, passed: 0.0, step }
    }
    /// The spot so far along. Asked for farther ones each time.
    fn at(&mut self, metres: f64) -> Spot {
        while self.next + 1 < self.line.len() && self.passed + self.step < metres {
            self.passed += self.step;
            self.next += 1;
            self.step = self.line[self.next - 1].far(self.line[self.next]);
        }
        let Some(to) = self.line.get(self.next) else { return self.line.first().copied().unwrap_or_default() };
        let t = if self.step > 0.0 { ((metres - self.passed) / self.step).clamp(0.0, 1.0) } else { 1.0 };
        self.line[self.next - 1].toward(*to, t)
    }
}

fn over_ground(land: &Land, relief: &Relief, two: &mut [Two], fares: &Fares) {
    let open = *fares.of(OPEN);
    if !open.runs { return; }
    // Only what is asked of every neighbour, close together.
    #[derive(Clone, Copy)]
    struct Here { x: f32, y: f32, high: f32, dry: bool }
    let here: Vec<Here> = land
        .tracts
        .rows()
        .iter()
        .map(|t| {
            let (x, y) = t.middle.m();
            let dry = t.into.is_empty() && relief.what(t.middle.x as f64, t.middle.y as f64) & (WET | BEYOND) == 0;
            Here { x: x as f32, y: y as f32, high: t.height_m, dry }
        })
        .collect();
    let wades: Vec<f32> = land.reaches.rows().iter().map(|r| wade_km(r) as f32).collect();
    let mut queue: Queue<(u32, u32, f32)> = Queue::new();
    let mut settled = vec![0u8; two.len()];
    for (i, known) in two.iter_mut().enumerate() {
        for m in std::mem::replace(known, [NONE; 2]) {
            if m.town != u32::MAX { queue.put(m.cost, (i as u32, m.town, m.km)); }
        }
    }
    while let Some((cost, (at, town, km))) = queue.take() {
        let i = at as usize;
        if settled[i] == 2 || (settled[i] == 1 && two[i][0].town == town) { continue; }
        two[i][settled[i] as usize] = Market { town, cost, km };
        settled[i] += 1;
        let a = here[i];
        for b in &land.tracts.rows()[i].beside {
            let o = b.tract.index();
            if settled[o] == 2 { continue; }
            let to = here[o];
            if !to.dry { continue; }
            let (dx, dy) = ((to.x - a.x) as f64, (to.y - a.y) as f64);
            let wade = b.over.map_or(0.0, |r| wades.get(r.index()).copied().unwrap_or(0.0)) as f64;
            let far = maths::sqrt(dx * dx + dy * dy) * WINDS.value / 1000.0 + wade;
            // Somebody comes from there to here.
            let up = (a.high - to.high).max(0.0) as f64;
            queue.put(cost + whole(far * open.km + up * open.up), (o as u32, town, km + far as f32));
        }
    }
}
