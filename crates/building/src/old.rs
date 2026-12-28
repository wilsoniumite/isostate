//! The roads and lanes of the old country. On the first day there are towns and people who have
//! traded for centuries, and their carts have worn dirt roads between them. Nobody ever
//! paid for these, and nobody keeps them but the wheels.
//!
//! All of them lie there before the first morning: `first_day` lays them on the evening on which the country is
//! laid out, round by round ([`Building::next_of_old`]). A village that begins later wears its lane likewise,
//! a day or two after it has begun.

use crate::joins::{bridge, track};
use crate::{Building, prices};
use base::geo::Bounds;
use base::*;
use board::Look;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use ways::{LinePlan, NodeWhat, WayAct};

/// What a village lane leads to at the most, in metres. Whoever lives further from anybody goes
/// over the open country.
const LANE_M: f64 = 15_000.0;

/// Neighbours further apart than this, in metres, had no road of their own.
const FAR_M: f64 = 90_000.0;

/// Is a road on the water for longer than on land? Between two such towns go ships, and nobody has
/// ever called that a road.
fn is_afloat(plan: &LinePlan) -> bool {
    let ferried: f64 = plan.pieces.iter().filter(|p| p.what == ways::PieceWhat::Ferry).map(|p| (p.to_m - p.from_m) as f64).sum();
    ferried > plan.length_m / 2.0
}

/// A way that has always been there: its course, and what it ties to what.
pub struct Worn { pub plan: LinePlan, pub ends: [Tie; 2] }

/// A place that stands on the net already, or a spot that needs a junction.
#[derive(Clone, Copy, Debug)]
pub enum Tie { Node(NodeId), Spot(Spot) }

/// What is still to be laid of the ways of an old country, and what comes next.
#[derive(Default)]
pub struct OldWays { next: Next, roads: Vec<(TownId, TownId)>, lanes: Vec<Lane> }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Next { #[default] Bridges, Roads, Water, Lanes, Over }

impl OldWays { pub fn is_over(&self) -> bool { self.next == Next::Over } }

impl Building {
    /// The ways that lie in an old country before its first morning, one round of them: the bridges inside its
    /// towns, the roads from town to town, the tracks down to the water, and the lanes from village to village.
    /// Whoever asks lays what he is given and asks again, until it is over ([`OldWays::is_over`]).
    ///
    /// Not all at once, because carts go where carts have gone before. Were every road looked for in one
    /// round, two that lead out of one town by one valley would lie beside each other for ever, crossing at
    /// every bend. In one round no two begin or end at the same place, and all of them are looked for at
    /// the same time.
    pub fn next_of_old(&mut self, look: &Look, old: &mut OldWays) -> Vec<Worn> {
        let node = |t: TownId| look.board.towns.get(t).filter(|_| prices::stands(look, t)).map(|t| t.node);
        let track = |a: NodeId, b: NodeId| {
            let _step = watch!("laying out/roads and lanes of old/one of them");
            let [from, to] = [a, b].map(|n| look.ways.nodes[n].at);
            Some(Worn { plan: track(look, from, to)?, ends: [a, b].map(Tie::Node) })
        };
        match old.next {
            Next::Bridges => {
                old.next = Next::Roads;
                old.roads = neighbours_of_old(look);
                // Inside a town a bridge joins its streets on either side of a river, and the roads go over it.
                let spans = std::mem::take(&mut self.old_bridges);
                let one = |l: &Line| { let (a, b) = (*l.0.first()?, *l.0.last()?); Some(Worn { plan: bridge(look, a, b)?, ends: [Tie::Spot(a), Tie::Spot(b)] }) };
                spans.par_iter().filter_map(one).collect()
            }
            Next::Roads => {
                // Each town has one of its roads laid in a round. The short ones come first, since a long one
                // goes by them.
                let mut busy: Vec<TownId> = Vec::new();
                let (mut now, mut later) = (Vec::new(), Vec::new());
                for (a, b) in std::mem::take(&mut old.roads) {
                    if busy.contains(&a) || busy.contains(&b) { later.push((a, b)); } else { now.push((a, b)); }
                    busy.extend([a, b]);
                }
                if later.is_empty() { old.next = Next::Water; }
                old.roads = later;
                now.par_iter().filter_map(|(a, b)| track(node(*a)?, node(*b)?)).filter(|w| !is_afloat(&w.plan)).collect()
            }
            Next::Water => {
                old.next = Next::Lanes;
                let towns: Vec<TownId> = look.board.towns_alive().map(|t| t.0).collect();
                towns.par_iter().filter_map(|t| track(node(*t)?, landing_of(look, *t)?)).collect()
            }
            Next::Lanes => {
                if old.lanes.is_empty() {
                    old.lanes = self.village_lanes(look);
                    old.lanes.sort_by(|a, b| a.from.far(a.to).total_cmp(&b.from.far(b.to)).then(a.ends.cmp(&b.ends)));
                }
                // A lane that leads to another village is looked for when the one from there on lies. And as with
                // the roads each place has one of its lanes laid in a round, the shortest first: whoever comes later
                // from the same side turns into it.
                let waits: BTreeSet<NodeId> = old.lanes.iter().map(|l| l.ends[0]).collect();
                let mut busy: BTreeSet<NodeId> = BTreeSet::new();
                let (now, later): (Vec<Lane>, Vec<Lane>) = std::mem::take(&mut old.lanes).into_iter().partition(|l| !waits.contains(&l.ends[1]) && busy.insert(l.ends[1]));
                // Each leads nearer to its town, so there is always one that waits for nobody.
                debug_assert!(!now.is_empty() || later.is_empty());
                if later.is_empty() || now.is_empty() { old.next = Next::Over; }
                old.lanes = later;
                now.par_iter().filter_map(|l| track(l.ends[0], l.ends[1])).collect()
            }
            Next::Over => Vec::new(),
        }
    }

    /// The lane from each village to the next one on its way to market, or to the town itself.
    /// All of them together are a tree that has its root in the market place, so every farm
    /// cart comes along where others go too. A village that begins later wears one likewise.
    ///
    /// Nobody pays for a lane, and it lasts as long as somebody goes there.
    ///
    /// Gives what has to be looked for. That takes a while, and nothing else that builders do on a day
    /// has to wait for it.
    pub(crate) fn village_lanes(&mut self, look: &Look) -> Vec<Lane> {
        let villages = &look.board.villages;
        if self.lanes_to as usize >= villages.len() { return Vec::new(); }
        let mut node: BTreeMap<VillageId, NodeId> = BTreeMap::new();
        for (id, n) in look.ways.nodes.iter() { if let (NodeWhat::Village(v), None) = (n.what, n.gone) { node.insert(v, id); } }
        // The villages of each town by how far they are from it, the town before them all.
        let mut of_town: BTreeMap<TownId, Vec<(f64, Spot, NodeId)>> = BTreeMap::new();
        for (id, t) in look.board.towns_alive() { of_town.insert(id, vec![(0.0, t.middle, t.node)]); }
        for (id, v) in look.board.villages_alive() {
            let (Some(n), Some(t)) = (node.get(&id), v.town) else { continue };
            if let Some(list) = of_town.get_mut(&t) { let far = v.at.far(list[0].1); list.push((far, v.at, *n)); }
        }
        let new: Vec<(VillageId, NodeId)> = (self.lanes_to as usize..villages.len()).map(VillageId::new).filter_map(|v| Some((v, *node.get(&v)?))).collect();
        // One whose place on the ways is asked for today gets its lane tomorrow.
        let waits = (self.lanes_to as usize..villages.len()).map(VillageId::new).find(|v| villages[*v].stands() && !node.contains_key(v) && look.day - villages[*v].began < 7 && look.day > villages[*v].began);
        self.lanes_to = waits.map_or(villages.len() as u32, |v| v.0);
        new.iter()
            .filter(|(v, _)| v.0 < self.lanes_to && villages[*v].stands())
            .filter_map(|(v, n)| {
                let v = &villages[*v];
                let list = of_town.get(&v.town?)?;
                let own = v.at.far(list[0].1);
                // The nearest that brings one on: at least half of the way there is a way less.
                let next = list
                    .iter()
                    .filter(|(far, at, _)| *at != v.at && own - far >= 0.5 * v.at.far(*at))
                    .map(|(_, at, n)| (v.at.far(*at), *n, *at))
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?;
                (next.0 <= LANE_M && next.1 != *n).then_some(Lane { from: v.at, to: next.2, ends: [*n, next.1] })
            })
            .collect()
    }
}

/// Which towns of the old country have a road to which, the nearest first.
fn neighbours_of_old(look: &Look) -> Vec<(TownId, TownId)> {
    // Two towns have a road between them if no third lies nearer to both than they do to
    // each other. That ties all of them together, and leaves out what one would reach
    // through a neighbour.
    let towns: Vec<(TownId, Spot)> = look.board.towns_alive().map(|(id, t)| (id, t.middle)).collect();
    let mut pairs: Vec<(f64, TownId, TownId)> = Vec::new();
    for i in 0..towns.len() {
        for j in i + 1..towns.len() {
            let far = towns[i].1.far(towns[j].1);
            if far > FAR_M { continue; }
            let between = towns.iter().enumerate().any(|(k, t)| k != i && k != j && t.1.far(towns[i].1) < far && t.1.far(towns[j].1) < far);
            if !between { pairs.push((far, towns[i].0, towns[j].0)); }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    pairs.into_iter().map(|p| (p.1, p.2)).collect()
}

/// Where boats land beside a town that lies by the water.
fn landing_of(look: &Look, town: TownId) -> Option<NodeId> {
    let middle = look.board.towns.get(town)?.middle;
    look.ways
        .links_in(&Bounds::of(&[middle]).grown(4000.0), look.day)
        .into_iter()
        .flat_map(|l| look.ways.links[l].ends)
        .filter_map(|n| look.ways.nodes.get(n).map(|x| (x.at.far(middle), n, x.what)))
        .filter(|n| matches!(n.2, NodeWhat::Landing | NodeWhat::Quay(_)) && n.0 > 2.0 && n.0 < 5000.0)
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|n| n.1)
}

/// A lane that a village wants, and the nodes it would tie.
pub(crate) struct Lane { from: Spot, to: Spot, ends: [NodeId; 2] }

/// Looks for all of them, each for itself. In their order, those that were found.
pub(crate) fn find_lanes(look: &Look, lanes: &[Lane]) -> Vec<WayAct> {
    let found: Vec<Option<LinePlan>> = lanes
        .par_iter()
        .map(|l| {
            let _step = watch!("act/building/lanes to the villages/one of them");
            track(look, l.from, l.to)
        })
        .collect();
    let open = |(l, plan): (&Lane, Option<LinePlan>)| Some(WayAct::Open { plan: Box::new(plan?), ends: l.ends, owner: Party::Nobody, lanes: 1 });
    lanes.iter().zip(found).filter_map(open).collect()
}
