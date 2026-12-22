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
    /// Lays them on the first day on which every town of the plan stands on the board. A
    /// region whose towns are tied to the net already has its roads from elsewhere.
    pub(crate) fn old_roads(&mut self, look: &Look, tray: &mut Tray) {
        if self.old_towns == 0 { return; }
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
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        for i in 0..towns.len() {
            for j in i + 1..towns.len() {
                let far = towns[i].1.far(towns[j].1);
                if far > FAR_M { continue; }
                let between = towns.iter().enumerate().any(|(k, t)| k != i && k != j && t.1.far(towns[i].1) < far && t.1.far(towns[j].1) < far);
                if !between { pairs.push((i, j)); }
            }
        }
        // Each looks for its line apart; they are laid in the order of the towns.
        let lines: Vec<Option<ways::LinePlan>> = pairs.par_iter().map(|(i, j)| track(look, towns[*i].1, towns[*j].1)).collect();
        for ((i, j), line) in pairs.iter().zip(lines) {
            let Some(plan) = line else { continue };
            if towns[*i].2 == towns[*j].2 { continue; }
            tray.way(SELF, tag::OTHER, WayAct::Open { plan: Box::new(plan), ends: [towns[*i].2, towns[*j].2], owner: Party::Nobody, lanes: 1 });
        }
        // And from every town by the water down to where boats land.
        for (id, middle, _) in &towns {
            let around = Bounds::of(&[*middle]).grown(4000.0);
            let landing = look
                .ways
                .links_in(&around, look.day)
                .into_iter()
                .flat_map(|l| look.ways.links[l].ends)
                .filter_map(|n| look.ways.nodes.get(n).map(|x| (x.at.far(*middle), n, x.what)))
                .filter(|n| matches!(n.2, NodeWhat::Landing | NodeWhat::Quay(_)) && n.0 > 2.0 && n.0 < 5000.0)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if let Some((_, node, _)) = landing {
                if prices::stands(look, *id) { self.join(look.day, Place::Town(*id), Place::Node(node), 1.0); }
            }
        }
    }
}
