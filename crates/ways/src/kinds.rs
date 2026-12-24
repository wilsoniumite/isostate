//! What acts have to know of the kinds of way. The facts are not at hand when an act is
//! carried out, so the little that is needed is noted once, when the net is made.

use crate::Ways;
use base::*;
use facts::{Catalogue, Medium, WayKind};
use serde::{Deserialize, Serialize};

/// Years without use after which even stone would be gone: nobody built it.
const FOR_EVER: f64 = 100_000.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct KindOf {
    pub medium: Medium,
    pub worn: bool,
    pub fades_years: f64,
    pub betters: Vec<WayKindId>,
    /// Tonnes a day that a lane passes, by carrier, and the first of them that hauls goods.
    pub fills: Vec<f32>,
    pub carries: Vec<f32>,
    pub first: u8,
    /// People go on it on foot: it can be joined and left anywhere, and crossed.
    pub feet: bool,
    /// Climbs by locks and not by a slope.
    pub locks: bool,
    /// Somebody made a bed for it over the open country, which is there when nothing goes on it any more.
    pub bed: bool,
    pub wide_m: f64,
}

pub(crate) fn note(all: &Catalogue) -> Table<WayKindId, KindOf> {
    Table::from_vec(all.way_kinds.rows().iter().map(of).collect())
}

fn of(k: &WayKind) -> KindOf {
    KindOf {
        medium: k.medium,
        worn: k.worn,
        fades_years: k.fades_years,
        betters: k.betters.clone(),
        fills: k.carriers.iter().map(|c| c.fills_t_day as f32).collect(),
        carries: k.carriers.iter().map(|c| c.carries_t as f32).collect(),
        first: k.carriers.iter().position(|c| c.carries_t > 0.0).unwrap_or(0) as u8,
        feet: goes_on_foot(k),
        locks: by_locks(k),
        // A tram lies in the street, a pipe under the grass and a wire over it.
        bed: !k.worn && !k.metre.is_empty() && match k.medium { Medium::Rail => k.wide_m >= 5.0, Medium::Canal | Medium::Road => true, _ => false },
        wide_m: k.wide_m,
    }
}

/// Somebody without any vehicle has a place on it.
pub(crate) fn goes_on_foot(k: &WayKind) -> bool {
    k.medium == Medium::Road && k.carriers.iter().any(|c| c.vehicle.is_none() && c.seats > 0.0)
}

pub(crate) fn by_locks(k: &WayKind) -> bool {
    k.medium == Medium::Canal
}

pub(crate) fn is_water(m: Medium) -> bool { matches!(m, Medium::Canal | Medium::River | Medium::Sea) }

impl KindOf {
    pub fn natural(&self) -> bool { self.fades_years >= FOR_EVER }
}

impl Ways {
    /// Is a way of the one kind as good as one of the other that somebody wants?
    pub(crate) fn as_good(&self, there: WayKindId, wanted: WayKindId) -> bool {
        there == wanted || self.kinds.get(there).is_some_and(|k| k.betters.contains(&wanted))
    }
    /// Do two ways that cross at one height join, so that a load can turn from one into
    /// the other? A motorway lets lanes and paths pass over it.
    pub(crate) fn joins(&self, a: WayKindId, b: WayKindId) -> bool {
        let (Some(x), Some(y)) = (self.kinds.get(a), self.kinds.get(b)) else { return a == b };
        x.medium == y.medium
            && matches!(x.medium, Medium::Road | Medium::Rail | Medium::Canal | Medium::Pipe | Medium::Wire)
            && !(x.medium == Medium::Road && (!x.feet && y.worn || !y.feet && x.worn))
    }
    pub(crate) fn is_wild(&self, kind: WayKindId) -> bool { self.kinds.get(kind).is_some_and(KindOf::natural) }
}
