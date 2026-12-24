//! The roads and lanes of the old country. On the first day there are towns and people who have
//! traded for centuries, and their carts have worn dirt roads between them. Nobody ever
//! paid for these, and nobody keeps them but the wheels.

use crate::joins::{Place, track};
use crate::project::tag;
use crate::{Building, SELF, prices};
use base::geo::Bounds;
use base::*;
use board::{Look, Tray};
use facts::Medium;
use rayon::prelude::*;
use std::collections::BTreeMap;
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

impl Building {
    /// Lays them from the first day on which every town of the plan stands on the board, some of
    /// them each day for about a week. A region whose towns are tied to the net already has its
    /// roads from elsewhere.
    ///
    /// Not all at once, because carts go where carts have gone before. Were every road looked for
    /// on the same morning, two that lead out of one town by one valley would lie beside each
    /// other for ever, crossing at every bend.
    pub(crate) fn old_roads(&mut self, look: &Look, tray: &mut Tray) {
        if self.old_towns > 0 { self.plan_old_roads(look); }
        if self.old_pairs.is_empty() { return; }
        // Each town has one of its roads laid today. The short ones come first, since a long one
        // goes by them.
        let mut busy: Vec<TownId> = Vec::new();
        let (mut today, mut later) = (Vec::new(), Vec::new());
        for (a, b) in std::mem::take(&mut self.old_pairs) {
            if busy.contains(&a) || busy.contains(&b) { later.push((a, b)); } else { today.push((a, b)); }
            busy.extend([a, b]);
        }
        self.old_pairs = later;
        let at = |t: TownId| look.board.towns.get(t).filter(|_| prices::stands(look, t)).map(|t| (t.middle, t.node));
        // Each looks for its line apart; they are laid in the order of the towns.
        let lines: Vec<Option<ways::LinePlan>> = today.par_iter().map(|(a, b)| track(look, at(*a)?.0, at(*b)?.0)).collect();
        for ((a, b), line) in today.iter().zip(lines) {
            let (Some(plan), Some(a), Some(b)) = (line, at(*a), at(*b)) else { continue };
            if a.1 == b.1 || is_afloat(&plan) { continue; }
            tray.way(SELF, tag::OTHER, WayAct::Open { plan: Box::new(plan), ends: [a.1, b.1], owner: Party::Nobody, lanes: 1 });
        }
        if self.old_pairs.is_empty() { self.down_to_the_water(look); }
    }

    /// Which towns of the old country have a road to which.
    fn plan_old_roads(&mut self, look: &Look) {
        let towns: Vec<(TownId, Spot, NodeId)> = look.board.towns_alive().map(|(id, t)| (id, t.middle, t.node)).collect();
        if (towns.len() as u32) < self.old_towns { return; }
        self.old_towns = 0;
        // The lanes come when these roads lie there and can be joined.
        self.lanes_from = look.day + 2;
        let is_road = |l: &LinkId| {
            let l = &look.ways.links[*l];
            l.closed.is_none() && look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Road)
        };
        let tied = towns.iter().filter(|t| look.ways.nodes.get(t.2).is_some_and(|n| n.links.iter().any(is_road))).count();
        if tied * 2 > towns.len() { return; }

        // Two towns have a road between them if no third lies nearer to both than they do to
        // each other. That ties all of them together, and leaves out what one would reach
        // through a neighbour.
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
        self.old_pairs = pairs.into_iter().map(|p| (p.1, p.2)).collect();
        // Inside a town a bridge joins its streets on either side of a river.
        for b in std::mem::take(&mut self.old_bridges) {
            if let (Some(a), Some(c)) = (b.0.first(), b.0.last()) { self.join_by_bridge(look.day, *a, *c); }
        }
        if self.old_pairs.is_empty() { self.down_to_the_water(look); }
    }

    /// From every town by the water a track to where boats land.
    fn down_to_the_water(&mut self, look: &Look) {
        let towns: Vec<(TownId, Spot)> = look.board.towns_alive().map(|(id, t)| (id, t.middle)).collect();
        for (id, middle) in towns {
            let around = Bounds::of(&[middle]).grown(4000.0);
            let landing = look
                .ways
                .links_in(&around, look.day)
                .into_iter()
                .flat_map(|l| look.ways.links[l].ends)
                .filter_map(|n| look.ways.nodes.get(n).map(|x| (x.at.far(middle), n, x.what)))
                .filter(|n| matches!(n.2, NodeWhat::Landing | NodeWhat::Quay(_)) && n.0 > 2.0 && n.0 < 5000.0)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if let Some((_, node, _)) = landing { self.join(look.day, Place::Town(id), Place::Node(node), 1.0); }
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
        if self.old_towns > 0 || look.day < self.lanes_from || self.lanes_to as usize >= villages.len() { return Vec::new(); }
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
