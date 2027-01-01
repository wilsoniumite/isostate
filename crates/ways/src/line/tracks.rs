//! What is there already and can be followed: ways as good as the one wanted, ways it can
//! better, the beds of dead ones, and the streets of a town.

use super::bill::Bill;
use super::level::River;
use crate::net::{Strip, alongs};
use crate::{Link, LineAsk, PieceWhat, Ways};
use base::geo::Bounds;
use base::*;
use facts::{Catalogue, Medium};
use land::Land;

/// What following it saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum How {
    /// As good as what is wanted. Nothing has to be built.
    There,
    /// Its cuttings, banks and bridges serve, and its ground is had already.
    Better,
    /// The same, but its ground has to be bought again.
    Dead,
    /// The same, but only wheels have worn it, so its ground was never anybody's to sell
    /// (treaty 41): the fields under it have to be bought like any others, and a yard that was
    /// built across it since is in the way.
    Worn,
    /// Free ground between the houses. The way itself has to be laid.
    Street,
}

impl How {
    /// Does ground have to be bought where a line follows this, or nothing that is there?
    pub fn is_bought(on: Option<How>) -> bool { matches!(on, None | Some(How::Dead | How::Worn)) }
}

pub(crate) struct Track {
    pub line: Vec<Spot>,
    /// Heights of its bed. Empty for a street, which lies on the ground.
    pub level: Vec<f32>,
    pub along: Vec<f64>,
    pub link: Option<LinkId>,
    pub how: How,
    /// The rivers that its own carts wade or cross on a boat. Whoever makes something better of it has to come over them as anywhere; over all others it has a bridge, which
    /// the new way takes over (`act.rs`, `takes_over`).
    pub rivers: Vec<River>,
    /// From where to where it is in the water or over it. Nobody turns off there.
    waters: Vec<[f32; 2]>,
}

/// Where a way goes through a river. A ferry over a lake or along a coast has no depth.
fn waded(l: &Link) -> Vec<River> {
    let through = l.pieces.iter().filter(|p| matches!(p.what, PieceWhat::Ford | PieceWhat::Ferry) && p.high_m > 0.0);
    through.map(|p| River { along: (p.from_m + p.to_m) as f64 / 2.0, wide: (p.to_m - p.from_m) as f64, deep: p.high_m as f64, wades: p.what == PieceWhat::Ford }).collect()
}

impl Track {
    pub fn long(&self) -> f64 { self.along.last().copied().unwrap_or(0.0) }

    /// The spot so far along, and the height of the bed if it has one.
    pub fn at(&self, metres: f64) -> (Spot, Option<f64>) {
        let n = self.line.len();
        let k = self.along.partition_point(|a| *a <= metres).clamp(1, n - 1);
        let step = self.along[k] - self.along[k - 1];
        let t = if step > 0.0 { ((metres - self.along[k - 1]) / step).clamp(0.0, 1.0) } else { 0.0 };
        let level = (self.level.len() == n).then(|| maths::lerp(self.level[k - 1] as f64, self.level[k] as f64, t));
        (self.line[k - 1].toward(self.line[k], t), level)
    }

    /// Its rivers between one place on it and another, each with how large a part of the way there lies before it.
    pub fn rivers_between(&self, from: f64, to: f64) -> impl Iterator<Item = (f64, River)> + '_ {
        self.rivers.iter().filter(move |r| from.min(to) <= r.along && r.along < from.max(to)).map(move |r| ((r.along - from) / (to - from), *r))
    }

    /// Is it in the water there, or on a bridge? Its own ends may be: who comes to one of them is where he wanted to go.
    pub fn in_water(&self, metres: f64) -> bool { self.waters.iter().any(|w| (w[0] as f64) < metres && metres < w[1] as f64) }

    /// The spots from one place on it to another, in the order one passes them.
    pub fn between(&self, from: f64, to: f64) -> Vec<Spot> {
        let strip = Strip { line: self.line.clone(), level: vec![0.0; self.line.len()], pieces: Vec::new() };
        let mut out = strip.part(from.min(to), from.max(to)).line;
        if from > to { out.reverse(); }
        out
    }

    fn of(line: Vec<Spot>, level: Vec<f32>, link: Option<LinkId>, how: How) -> Option<Track> {
        let along = alongs(&line);
        (line.len() > 1 && along.last().is_some_and(|l| *l > 1.0)).then_some(Track { line, level, along, link, how, rivers: Vec::new(), waters: Vec::new() })
    }
}

/// Everything in a box that such a way could follow.
pub(crate) fn near(w: &Ways, land: &Land, all: &Catalogue, ask: &LineAsk, bill: &Bill, around: &Bounds) -> Vec<Track> {
    let mut out = Vec::new();
    if ask.reuse {
        for id in w.near().links.meeting(around) {
            let l = &w.links[id];
            let Some(k) = all.way_kinds.get(l.kind) else { continue };
            if ask.shuns.contains(&id) || w.is_wild(l.kind) || !l.line.0.windows(2).any(|s| Bounds::of(s).meets(around)) { continue; }
            let how = if l.closed.is_none() {
                if w.as_good(l.kind, ask.kind) {
                    How::There
                } else if bill.kind.betters.contains(&l.kind) {
                    if k.worn { How::Worn } else { How::Better }
                } else {
                    continue
                }
            } else {
                // A dead way that something else was laid on is dead twice. Of the others a bed
                // that was gentle enough for this way still is.
                let ground = |m: Medium| matches!(m, Medium::Road | Medium::Rail);
                let serves = l.became.is_none() && !k.worn && ground(k.medium) && ground(bill.kind.medium) && k.steepest <= bill.kind.steepest && k.tightest_m >= bill.kind.tightest_m;
                if serves { How::Dead } else { continue }
            };
            // On a way that serves as it is nobody has to come over anything.
            let rivers = if how == How::There { Vec::new() } else { waded(l) };
            out.extend(Track::of(l.line.0.clone(), l.level_m.clone(), Some(id), how).map(|t| Track { rivers, waters: l.pieces.iter().filter(|p| p.is_over_water()).map(|p| [p.from_m, p.to_m]).collect(), ..t }));
        }
    }
    // Rails and roads can lie in a street if they get round its corners.
    let in_streets = matches!(bill.kind.medium, Medium::Road | Medium::Rail | Medium::Pipe | Medium::Wire) && bill.tightest <= 60.0;
    if in_streets {
        // The streets that still stand on whatever day this is.
        for id in land.streets_in(around, Day(i32::MAX)) {
            out.extend(Track::of(land.streets[id].line.0.clone(), Vec::new(), None, How::Street));
        }
    }
    out
}
