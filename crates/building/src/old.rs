//! The roads of the old country. On the first day there are towns and people who have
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
use ways::{NodeWhat, WayAct};

/// Neighbours further apart than this, in metres, had no road of their own.
const FAR_M: f64 = 90_000.0;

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
            if a.1 == b.1 { continue; }
            tray.way(SELF, tag::OTHER, WayAct::Open { plan: Box::new(plan), ends: [a.1, b.1], owner: Party::Nobody, lanes: 1 });
        }
        if self.old_pairs.is_empty() { self.down_to_the_water(look); }
    }

    /// Which towns of the old country have a road to which.
    fn plan_old_roads(&mut self, look: &Look) {
        let towns: Vec<(TownId, Spot, NodeId)> = look.board.towns_alive().map(|(id, t)| (id, t.middle, t.node)).collect();
        if (towns.len() as u32) < self.old_towns { return; }
        self.old_towns = 0;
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
}
