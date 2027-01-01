//! From one node to every town, for loads and for people.

use crate::fares::Fares;
use crate::sweep::{Swept, from_node};
use crate::{Rates, Route, RoutesFrom, Ways, When};
use base::*;
use facts::{Catalogue, Travels};

pub(crate) fn routes_from(w: &Ways, from: NodeId, towns: &[NodeId], rates: &Rates, travels: Travels, hour: f64, when: When, all: &Catalogue) -> RoutesFrom {
    RoutesFrom {
        loads: every(w, from, towns, &Fares::for_loads(rates, travels, all).at(when)),
        people: every(w, from, towns, &Fares::for_people(rates, hour.max(0.0), all).at(when)),
    }
}

pub(crate) fn every(w: &Ways, from: NodeId, towns: &[NodeId], fares: &Fares) -> Table<TownId, Option<Route>> {
    let pack = w.pack();
    let joins = from_node(w, pack, fares, from, false);
    let corners: Vec<Option<u32>> = towns.iter().map(|n| pack.corner(*n)).collect();
    let to: Vec<u32> = corners.iter().flatten().copied().collect();
    if to.is_empty() || joins.is_empty() {
        return Table::from_vec(towns.iter().map(|n| (*n == from).then(Route::default)).collect());
    }
    let swept = Swept::from(pack, fares, &joins, &to, u64::MAX);
    Table::from_vec(
        towns
            .iter()
            .zip(&corners)
            .map(|(node, corner)| if *node == from { Some(Route::default()) } else { swept.route((*corner)?, None, &joins).map(|r| r.0) })
            .collect(),
    )
}
