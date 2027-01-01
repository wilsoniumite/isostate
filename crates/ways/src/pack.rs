//! The net packed for looking for routes.
//!
//! A region has thousands of links, and most of what lies between two towns is junctions at
//! which nobody turns off and lanes that lead to one gate. For somebody on his way from
//! town to town those are nothing. So the net is boiled down once: dead ends are left out,
//! links of one kind that follow each other become one stretch, and only towns, landings
//! and true crossings remain as corners. Beside the ways stand the walks over open ground
//! from each corner to those round it, so that a place without any road can be reached too.
//!
//! What a stretch weighs is kept as amounts (kilometres, metres up, tolls) and not in
//! coin, because what a carter asks changes and is told with every question. The pack holds
//! until links are joined anew; when only the state of a link changes, its stretch is
//! weighed again.

use crate::given::*;
use crate::ground::Ground;
use crate::queue::Queue;
use crate::{Link, NodeWhat, PieceWhat, SHUT, Ways};
use base::*;
use facts::Medium;

/// Stands for open ground where a kind of way is asked for.
pub(crate) const OPEN: u16 = u16::MAX;
pub(crate) const NOWHERE: u32 = u32::MAX;

/// From one corner to the next.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stretch {
    pub to: u32,
    pub kind: u16,
    pub weight: Weight,
    /// Where its links stand in the list, and how many they are. None over open ground.
    pub first: u32,
    pub links: u32,
}

/// What it takes to go along something.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Weight {
    pub km: f32,
    /// Kilometres as a carrier feels them: longer where it is rough, full or shallow. In the mean of a
    /// year, today, and in every month of a year ([`crate::When`]).
    pub felt: [f32; 3],
    pub up: f32,
    pub down: f32,
    /// Kilometres of it between houses.
    pub among: f32,
    /// Pounds for a tonne and for a traveller.
    pub toll: [f32; 2],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Corner {
    pub node: NodeId,
    /// Boats land here on the bare bank.
    pub bare: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Pack {
    pub corners: Vec<Corner>,
    /// The corner of each node, or [`NOWHERE`].
    corner_of: Vec<u32>,
    starts: Vec<u32>,
    stretches: Vec<Stretch>,
    /// The links of every stretch in the order they are passed, and whether from first end
    /// to second.
    chains: Vec<(LinkId, bool)>,
    /// For each link the two stretches it is part of, one for each way.
    parts: Vec<[u32; 2]>,
    /// For each spot strewn over the open ground: the nearest corner, and what it takes to
    /// walk there from it.
    ground: Vec<Walked>,
}

/// How a spot was reached from the corner nearest to it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Walked { pub corner: u32, pub cost: u64, pub along: f32, pub up: f32, pub down: f32 }

const UNSEEN: Walked = Walked { corner: NOWHERE, cost: u64::MAX, along: 0.0, up: 0.0, down: 0.0 };

impl PieceWhat {
    /// Waiting, wading and being wound up, as kilometres of road beside the length of the piece itself: what everybody reckons with who goes there.
    pub fn waits_km(self) -> f64 {
        match self {
            PieceWhat::Ferry => FERRY_KM.value,
            PieceWhat::Ford => FORD_KM.value,
            PieceWhat::Rope => ROPE_KM.value,
            _ => 0.0,
        }
    }
}

/// What a whole link takes, going from its first end to its second or back.
pub(crate) fn weigh_link(l: &Link, forth: bool) -> Weight {
    let km = l.to_go_m() / 1000.0;
    let waits: f64 = l.pieces.iter().map(|p| p.what.waits_km()).sum();
    let (up, down) = if forth { (l.climb_m[0], l.climb_m[1]) } else { (l.climb_m[1], l.climb_m[0]) };
    let always = if l.goes_always() { l.felt } else { SHUT };
    Weight {
        km: km as f32,
        felt: [l.felt, l.now, always].map(|f| (km * f as f64 + waits) as f32),
        up,
        down,
        among: l.among_km() as f32,
        toll: [(l.toll[0].to_f64() * km) as f32, (l.toll[1].to_f64() * km) as f32],
    }
}

impl Weight {
    pub fn add(&mut self, o: Weight) {
        self.km += o.km;
        for i in 0..3 { self.felt[i] += o.felt[i]; }
        self.up += o.up;
        self.down += o.down;
        self.among += o.among;
        for i in 0..2 { self.toll[i] += o.toll[i]; }
    }
    /// This part of a way that is the same all along.
    pub fn times(self, share: f64) -> Weight {
        let s = share as f32;
        Weight { km: self.km * s, felt: self.felt.map(|f| f * s), up: self.up * s, down: self.down * s, among: self.among * s, toll: self.toll.map(|t| t * s) }
    }
    /// The same way gone back.
    pub fn back(self) -> Weight { Weight { up: self.down, down: self.up, ..self } }
    /// Over open ground, in metres.
    pub fn walk(along: f64, up: f64, down: f64) -> Weight {
        let km = (along / 1000.0) as f32;
        Weight { km, felt: [km; 3], up: up as f32, down: down as f32, among: 0.0, toll: [0.0; 2] }
    }
}

impl Pack {
    pub fn of(w: &Ways) -> Pack {
        let mut p = Pack::default();
        let turns = p.find_corners(w);
        let mut from: Vec<(u32, Stretch)> = Vec::new();
        p.follow(w, &turns, &mut from);
        p.walk_out(w, &mut from);
        p.order(from, w.links.len());
        p
    }

    /// Leaves out what leads nowhere, and picks the corners. Says of each link whether it is
    /// still counted.
    fn find_corners(&mut self, w: &Ways) -> Vec<bool> {
        let n = w.nodes.len();
        let mut counted: Vec<bool> = w.links.rows().iter().map(|l| l.closed.is_none()).collect();
        let mut meet = vec![0u32; n];
        let mut wet = vec![false; n];
        for (i, l) in w.links.rows().iter().enumerate() {
            if !counted[i] { continue; }
            for e in l.ends { meet[e.index()] += 1; }
            let m = w.kinds.get(l.kind).map(|k| k.medium);
            if matches!(m, Some(Medium::River | Medium::Sea)) { for e in l.ends { wet[e.index()] = true; } }
        }
        // Places one goes to, and places where one leaves the water for the open ground.
        let stays = |i: usize| {
            let node = &w.nodes.rows()[i];
            node.gone.is_none()
                && match node.what {
                    NodeWhat::Town(_) => true,
                    NodeWhat::Quay(_) | NodeWhat::Station(_) | NodeWhat::Landing | NodeWhat::Edge | NodeWhat::Farmland(_) => meet[i] > 0,
                    NodeWhat::Ford | NodeWhat::Junction | NodeWhat::Village(_) | NodeWhat::Gate(_) => wet[i],
                }
        };
        let stays: Vec<bool> = (0..n).map(stays).collect();
        let mut ends: Vec<usize> = (0..n).filter(|i| meet[*i] == 1 && !stays[*i]).collect();
        while let Some(i) = ends.pop() {
            if meet[i] != 1 { continue; }
            let Some(l) = w.nodes.rows()[i].links.iter().copied().find(|l| counted[l.index()]) else { continue };
            counted[l.index()] = false;
            meet[i] = 0;
            let o = w.links[l].other_end(NodeId::new(i)).index();
            meet[o] = meet[o].saturating_sub(1);
            if meet[o] == 1 && !stays[o] { ends.push(o); }
        }
        self.corner_of = vec![NOWHERE; n];
        for i in 0..n {
            let node = &w.nodes.rows()[i];
            let corner = stays[i] || match meet[i] {
                0 | 1 => false,
                2 => {
                    // One kind of way going on is no corner. Two kinds are: something may
                    // have to be loaded again there.
                    let mut kinds = node.links.iter().filter(|l| counted[l.index()]).map(|l| w.links[*l].kind);
                    let first = kinds.next();
                    kinds.any(|k| Some(k) != first)
                }
                _ => true,
            };
            if !corner { continue; }
            self.corner_of[i] = self.corners.len() as u32;
            self.corners.push(Corner { node: NodeId::new(i), bare: matches!(node.what, NodeWhat::Landing) });
        }
        counted
    }

    /// Goes out from each corner along each link until the next corner.
    fn follow(&mut self, w: &Ways, counted: &[bool], out: &mut Vec<(u32, Stretch)>) {
        for c in 0..self.corners.len() {
            let begin = self.corners[c].node;
            for l in &w.nodes[begin].links {
                if !counted[l.index()] { continue; }
                let first = self.chains.len();
                let (mut link, mut at) = (*l, begin);
                let mut weight = Weight::default();
                let to = loop {
                    let row = &w.links[link];
                    let forth = row.ends[0] == at;
                    self.chains.push((link, forth));
                    weight.add(weigh_link(row, forth));
                    at = row.other_end(at);
                    let corner = self.corner_of[at.index()];
                    if corner != NOWHERE { break corner; }
                    match w.nodes[at].links.iter().copied().find(|o| *o != link && counted[o.index()]) {
                        Some(next) => link = next,
                        // Cannot be: dead ends were left out.
                        None => break NOWHERE,
                    }
                };
                if to == NOWHERE || to == c as u32 {
                    self.chains.truncate(first);
                    continue;
                }
                let kind = w.links[*l].kind.0 as u16;
                out.push((c as u32, Stretch { to, kind, weight, first: first as u32, links: (self.chains.len() - first) as u32 }));
            }
        }
    }

    /// Walks outward over the open ground from every corner at once. Where the walks of two
    /// corners meet, there is a way between them for whoever has a pack horse.
    fn walk_out(&mut self, w: &Ways, out: &mut Vec<(u32, Stretch)>) {
        let g: &Ground = &w.ground;
        self.ground = vec![UNSEEN; g.spots.len()];
        if g.spots.is_empty() { return; }
        // Crossroads are left out: whoever stands at one is on a road already.
        let mut queue: Queue<u32> = Queue::new();
        let cost = |along: f32, up: f32, down: f32| ((along as f64 + OPEN_CLIMB.value * (up + down) as f64 / 2.0) * 100.0) as u64;
        let homes = &w.near().home;
        let mut at_home: Vec<(u32, u32, f32)> = Vec::new();
        for (c, corner) in self.corners.iter().enumerate() {
            let node = &w.nodes[corner.node];
            if matches!(node.what, NodeWhat::Junction | NodeWhat::Village(_) | NodeWhat::Gate(_)) { continue; }
            let Some((spot, along)) = homes.get(corner.node.index()).copied().flatten() else { continue };
            at_home.push((c as u32, spot, along));
            let been = &mut self.ground[spot as usize];
            let c1 = cost(along, 0.0, 0.0);
            if c1 < been.cost {
                *been = Walked { corner: c as u32, cost: c1, along, up: 0.0, down: 0.0 };
                queue.put(c1, spot);
            }
        }
        let near = g.nearby();
        while let Some((c0, spot)) = queue.take() {
            let here = self.ground[spot as usize];
            if here.cost > c0 { continue; }
            for s in near.from(spot) {
                let (along, up, down) = (here.along + s.along, here.up + s.up, here.down + s.down);
                let c1 = cost(along, up, down).max(here.cost);
                let been = &mut self.ground[s.to as usize];
                if c1 < been.cost {
                    *been = Walked { corner: here.corner, cost: c1, along, up, down };
                    queue.put(c1, s.to);
                }
            }
        }
        // The best walk between each two.
        let mut walks: Vec<(u32, u32, u64, Weight)> = Vec::new();
        let mut meet = |a: u32, b: u32, along: f32, up: f32, down: f32| {
            if a == b { return; }
            let weight = Weight::walk(along as f64, up as f64, down as f64);
            let (a, b, weight) = if a < b { (a, b, weight) } else { (b, a, weight.back()) };
            walks.push((a, b, cost(along, up, down), weight));
        };
        for v in &g.walks {
            let (a, b) = (self.ground[v.ends[0] as usize], self.ground[v.ends[1] as usize]);
            if a.corner == NOWHERE || b.corner == NOWHERE { continue; }
            meet(a.corner, b.corner, a.along + v.along as f32 + b.along, a.up + v.up as f32 + b.down, a.down + v.down as f32 + b.up);
        }
        // Two that share a nearest spot, or one whose spot was nearer to another.
        for (c, spot, along) in at_home {
            let there = self.ground[spot as usize];
            if there.corner != NOWHERE { meet(c, there.corner, along + there.along, there.down, there.up); }
        }
        walks.sort_by(|x, y| (x.0, x.1, x.2).cmp(&(y.0, y.1, y.2)));
        walks.dedup_by_key(|x| (x.0, x.1));
        for (a, b, _, weight) in walks {
            let s = |to: u32, weight: Weight| Stretch { to, kind: OPEN, weight, first: 0, links: 0 };
            out.push((a, s(b, weight)));
            out.push((b, s(a, weight.back())));
        }
    }

    /// Puts the stretches in the order of the corners they leave from.
    fn order(&mut self, from: Vec<(u32, Stretch)>, links: usize) {
        self.starts = vec![0u32; self.corners.len() + 1];
        for (c, _) in &from { self.starts[*c as usize + 1] += 1; }
        for i in 1..self.starts.len() { self.starts[i] += self.starts[i - 1]; }
        let mut next = self.starts.clone();
        let empty = Stretch { to: 0, kind: OPEN, weight: Weight::default(), first: 0, links: 0 };
        self.stretches = vec![empty; from.len()];
        self.parts = vec![[NOWHERE; 2]; links];
        for (c, s) in from {
            let at = next[c as usize];
            next[c as usize] += 1;
            self.stretches[at as usize] = s;
            for (l, forth) in &self.chains[s.first as usize..(s.first + s.links) as usize] {
                self.parts[l.index()][if *forth { 0 } else { 1 }] = at;
            }
        }
    }

    /// Weighs again what one link is part of.
    pub fn weigh(&mut self, links: &Table<LinkId, Link>, link: LinkId) {
        for at in self.parts.get(link.index()).copied().unwrap_or([NOWHERE; 2]) {
            if at == NOWHERE { continue; }
            let s = &mut self.stretches[at as usize];
            let mut weight = Weight::default();
            for (l, forth) in &self.chains[s.first as usize..(s.first + s.links) as usize] { weight.add(weigh_link(&links[*l], *forth)); }
            s.weight = weight;
        }
    }

    pub fn corner(&self, node: NodeId) -> Option<u32> {
        self.corner_of.get(node.index()).copied().filter(|c| *c != NOWHERE)
    }
    #[inline]
    pub fn from(&self, corner: u32) -> std::ops::Range<usize> {
        self.starts[corner as usize] as usize..self.starts[corner as usize + 1] as usize
    }
    #[inline]
    pub fn stretch(&self, at: usize) -> &Stretch { &self.stretches[at] }
    pub fn links_of(&self, s: &Stretch) -> &[(LinkId, bool)] { &self.chains[s.first as usize..(s.first + s.links) as usize] }

    /// The nearest corner to a spot over open ground, and what it takes to walk there from
    /// the corner.
    pub fn over_ground(&self, w: &Ways, at: Spot) -> Option<(u32, Weight)> {
        let (spot, along) = w.ground.spot_near(at)?;
        let g = self.ground.get(spot as usize).filter(|g| g.corner != NOWHERE)?;
        Some((g.corner, Weight::walk(g.along as f64 + along, g.up as f64, g.down as f64)))
    }
}

