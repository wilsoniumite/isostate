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
use crate::{Carted, NodeWhat, Rates, Reaching, Ways};
use base::*;
use facts::{Catalogue, Medium, Travels};
use land::Land;
use rayon::prelude::*;

/// One town that a place can sell in, and the next step on the way there.
#[derive(Clone, Copy, Debug)]
struct Market { town: u32, cost: u64, km: f32, step: Step }

/// How a load goes on from a place towards its market. Followed step by step it leads there,
/// always by what is remembered of the same town.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// It is there.
    There,
    /// At a node: over a link, or over open ground, or from one vehicle to the next, to another
    /// standing at a node (by its place among them).
    Node { to: u32, by: u32 },
    /// From a tract to where a link passes, and along so large a part of it to one of its ends.
    Link { to: u32, by: u32, part: f32 },
    /// From a tract to the next.
    Tract(u32),
}

/// No link: over open ground, or on the spot.
const NO_LINK: u32 = u32::MAX;

const NONE: Market = Market { town: u32::MAX, cost: u64::MAX, km: 0.0, step: Step::There };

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

/// Where a tract sells, tonnes that go there from it in a day, tonnes that come back, and
/// people who go there and home again.
pub type Sends<'a> = &'a (dyn Fn(TractId) -> Option<(TownId, [f64; 3])> + Sync);

/// The two nearest markets of every tract, and what the loads between them and the farms and
/// villages come to on every link that they use.
pub(crate) fn reaching(w: &Ways, land: &Land, towns: &[(TownId, NodeId)], rates: &Rates, all: &Catalogue, sends: Sends) -> (Table<TractId, Reaching>, Vec<Carted>) {
    let fares = Fares::for_loads(rates, Travels::Sacks, all);
    let relief = w.relief(land);
    let (at_nodes, order) = over_ways(w, towns, &fares);
    let mut at_tracts = beside_ways(w, land, relief, &at_nodes, &fares);
    let across = over_ground(land, relief, &mut at_tracts, &fares);
    let carted = poured(w, towns, &at_nodes, &order, &at_tracts, &across, sends);
    let of = |m: Market| (m.town != u32::MAX).then(|| (towns[m.town as usize].0, (m.cost as f64 / 1.0e6) as f32));
    // What nobody reaches is no kilometres away: that is how `NONE` stands.
    (Table::from_vec(at_tracts.into_iter().map(|two| Reaching { near: of(two[0]), next: of(two[1]), km: two[0].km, next_km: two[1].km }).collect()), carted)
}

/// Lets every load run down to its market, like water down a valley: each place hands on what
/// came to it and its own, the furthest first. So it takes no longer than the sweep outward.
fn poured(w: &Ways, towns: &[(TownId, NodeId)], at: &AtNodes, order: &[(u32, u8)], tracts: &[Two], across: &[(u32, u8)], sends: Sends) -> Vec<Carted> {
    // Which of the two markets of a place a load is for.
    let of = |two: &Two, town: u32| two.iter().position(|m| m.town == town);
    let mut from_tracts = vec![[[0.0f64; 3]; 2]; tracts.len()];
    for (i, two) in tracts.iter().enumerate() {
        let Some((town, much)) = sends(TractId::new(i)).filter(|s| s.1.iter().any(|x| *x > 0.0)) else { continue };
        // Where it does not go by what lies nearest it goes there all the same.
        let n = (0..2).find(|n| two[*n].town != u32::MAX && towns[two[*n].town as usize].0 == town).unwrap_or(0);
        if two[n].town != u32::MAX { from_tracts[i][n] = much; }
    }
    let mut at_nodes = vec![[[0.0f64; 3]; 2]; at.two.len()];
    // By link: tonnes forth and back, people forth and back.
    let mut on = vec![[0.0f64; 4]; w.links.len()];
    let add = |a: &mut [f64; 3], b: [f64; 3]| for k in 0..3 { a[k] += b[k]; };
    let passes = |on: &mut Vec<[f64; 4]>, by: u32, to: u32, part: f64, much: [f64; 3]| {
        if by == NO_LINK { return; }
        // Towards the market is towards the end that lies at `to`.
        let forth = w.links.rows()[by as usize].ends[1].index() == to as usize / at.wide;
        let (go, home) = if forth { (0, 1) } else { (1, 0) };
        let l = &mut on[by as usize];
        l[go] += much[0] * part;
        l[home] += much[1] * part;
        for side in 2..4 { l[side] += much[2] * part; }
    };
    for (i, n) in across.iter().rev() {
        let (i, n) = (*i as usize, *n as usize);
        let much = std::mem::take(&mut from_tracts[i][n]);
        if much == [0.0; 3] { continue; }
        let m = tracts[i][n];
        match m.step {
            Step::Tract(next) => if let Some(k) = of(&tracts[next as usize], m.town) { add(&mut from_tracts[next as usize][k], much); },
            Step::Link { to, by, part } => {
                passes(&mut on, by, to, part as f64, much);
                if let Some(k) = of(&at.two[to as usize], m.town) { add(&mut at_nodes[to as usize][k], much); }
            }
            Step::Node { .. } | Step::There => {}
        }
    }
    for (i, n) in order.iter().rev() {
        let (i, n) = (*i as usize, *n as usize);
        let much = at_nodes[i][n];
        if much == [0.0; 3] { continue; }
        let m = at.two[i][n];
        let Step::Node { to, by } = m.step else { continue };
        passes(&mut on, by, to, 1.0, much);
        if let Some(k) = of(&at.two[to as usize], m.town) { add(&mut at_nodes[to as usize][k], much); }
    }
    let mut out = Vec::new();
    for (i, l) in on.iter().enumerate() {
        let id = LinkId::new(i);
        for (side, forth) in [(0, true), (1, false)] {
            let (tonnes, people) = (l[side] as f32, l[2 + side] as f32);
            if tonnes > 0.0 || people > 0.0 { out.push(Carted { link: id, forth, tonnes, people }); }
        }
    }
    out
}

/// What is known at every node after the first part: for each family of vehicle and for
/// the ground, by node and then by standing.
struct AtNodes { wide: usize, two: Vec<Two> }

/// Also gives the order in which they were reached, and as which of the two of each place.
fn over_ways(w: &Ways, towns: &[(TownId, NodeId)], fares: &Fares) -> (AtNodes, Vec<(u32, u8)>) {
    let wide = fares.families + 1;
    let ground = wide - 1;
    let pack = w.pack();
    let mut two = vec![[NONE; 2]; w.nodes.len() * wide];
    let mut settled = vec![0u8; two.len()];
    let mut order: Vec<(u32, u8)> = Vec::new();
    let mut queue: Queue<(u32, u32, f32, [u32; 2])> = Queue::new();
    const START: [u32; 2] = [u32::MAX; 2];
    for (i, (_, node)) in towns.iter().enumerate() {
        if w.nodes.get(*node).is_some_and(|n| n.gone.is_none()) { queue.put(0, ((node.index() * wide + ground) as u32, i as u32, 0.0, START)); }
    }
    // Each link weighed once for whoever goes towards its first end, and towards its second.
    let weights: Vec<[Weight; 2]> = w.links.rows().iter().map(|l| if l.closed.is_none() { [weigh_link(l, false), weigh_link(l, true)] } else { [Weight::default(); 2] }).collect();
    while let Some((cost, (at, town, km, from))) = queue.take() {
        let i = at as usize;
        let known = &mut two[i];
        if settled[i] == 2 || (settled[i] == 1 && known[0].town == town) { continue; }
        known[settled[i] as usize] = Market { town, cost, km, step: if from == START { Step::There } else { Step::Node { to: from[0], by: from[1] } } };
        order.push((at, settled[i]));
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
                queue.put(cost + whole(fares.load(kind, bare)), ((node * wide + family) as u32, town, km, [at, NO_LINK]));
            } else if standing == family {
                off = off.min(fares.load(kind, bare));
                // The load comes from the other end to this one.
                let weight = &weights[l.index()][usize::from(link.ends[1].index() == node)];
                let to = link.other_end(NodeId::new(node)).index() * wide + family;
                if settled[to] < 2 { queue.put(cost + whole(fares.along(kind, weight)), (to as u32, town, km + weight.km, [at, l.0])); }
            }
        }
        if let Some(c) = pack.corner(NodeId::new(node)).filter(|_| fares.of(OPEN).runs) {
            let family = fares.family(OPEN);
            for k in pack.from(c) {
                let s = pack.stretch(k);
                if s.kind != OPEN { continue; }
                if standing == ground {
                    queue.put(cost + whole(fares.load(OPEN, false)), ((node * wide + family) as u32, town, km, [at, NO_LINK]));
                    break;
                }
                if standing != family { break; }
                off = off.min(fares.load(OPEN, false));
                let to = pack.corners[s.to as usize].node.index() * wide + family;
                if settled[to] < 2 { queue.put(cost + whole(fares.along(OPEN, &s.weight.back())), (to as u32, town, km + s.weight.km, [at, NO_LINK])); }
            }
        }
        if standing != ground && off.is_finite() { queue.put(cost + whole(off), ((node * wide + ground) as u32, town, km, [at, NO_LINK])); }
    }
    (AtNodes { wide, two }, order)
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
    let offer = |tract: TractId, from: Spot, m: Market, extra: f64, per_km: f64| {
        let km = land.tracts[tract].middle.far(from) * WINDS.value / 1000.0;
        (tract, Market { town: m.town, cost: m.cost.saturating_add(whole(extra + km * per_km)), km: m.km + km as f32, step: m.step })
    };
    // Each way goes along by itself and says what it offers to whom; it is entered way after way. On the day of this sweep everybody else has long been done, and to go along fifteen thousand
    // of them one after another took half of the time for which all the others waited.
    let along = |(link, l): (usize, &crate::Link)| {
        let (link, mut offers) = (LinkId::new(link), Vec::new());
        let kind = l.kind.0 as u16;
        if l.closed.is_some() || !fares.of(kind).runs { return offers; }
        let Some(k) = w.kinds.get(l.kind) else { return offers };
        let by_boat = k.medium == Medium::River && k.natural();
        if !k.feet && !by_boat { return offers; }
        let family = fares.family(kind);
        let ends = l.ends.map(|e| at.two[e.index() * at.wide + family]);
        if ends[0][0].town == u32::MAX && ends[1][0].town == u32::MAX { return offers; }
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
                    let to = (l.ends[end].index() * at.wide + family) as u32;
                    let m = Market { km: m.km + (l.length_m / 1000.0 * part) as f32, step: Step::Link { to, by: link.0, part: part as f32 }, ..m };
                    offers.push(offer(tract, spot, m, load + whole_link[end] * part, field_km(kind)));
                }
            }
        }
        offers
    };
    let told: Vec<Vec<(TractId, Market)>> = w.links.rows().par_iter().enumerate().with_min_len(32).map(along).collect();
    for (tract, m) in told.into_iter().flatten() { put_in(&mut out[tract.index()], m); }
    // And what can be brought to a node on somebody's back.
    if open.runs {
        for (i, n) in w.nodes.rows().iter().enumerate() {
            let two = at.two[i * at.wide + at.wide - 1];
            if n.gone.is_some() || two[0].town == u32::MAX { continue; }
            let Some(tract) = tract_now(land, relief, n.at) else { continue };
            for m in two {
                let m = Market { step: Step::Link { to: (i * at.wide + at.wide - 1) as u32, by: NO_LINK, part: 0.0 }, ..m };
                if m.town != u32::MAX { let (tract, m) = offer(tract, n.at, m, 2.0 * open.load, open.km); put_in(&mut out[tract.index()], m); }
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

/// Gives the order in which the tracts were reached, and as which of the two of each.
fn over_ground(land: &Land, relief: &Relief, two: &mut [Two], fares: &Fares) -> Vec<(u32, u8)> {
    let mut order: Vec<(u32, u8)> = Vec::new();
    let open = *fares.of(OPEN);
    if !open.runs { return order; }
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
    let mut queue: Queue<(u32, u32, f32, Step)> = Queue::new();
    let mut settled = vec![0u8; two.len()];
    for (i, known) in two.iter_mut().enumerate() {
        for m in std::mem::replace(known, [NONE; 2]) {
            if m.town != u32::MAX { queue.put(m.cost, (i as u32, m.town, m.km, m.step)); }
        }
    }
    while let Some((cost, (at, town, km, step))) = queue.take() {
        let i = at as usize;
        if settled[i] == 2 || (settled[i] == 1 && two[i][0].town == town) { continue; }
        two[i][settled[i] as usize] = Market { town, cost, km, step };
        order.push((at, settled[i]));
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
            queue.put(cost + whole(far * open.km + up * open.up), (o as u32, town, km + far as f32, Step::Tract(at)));
        }
    }
    order
}
