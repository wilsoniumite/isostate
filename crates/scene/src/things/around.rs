//! What already stands or runs near a place. Whatever was there first keeps its ground
//! (design page 16, "Nothing overlaps"), and everybody in `things` asks here before putting
//! anything down.
//!
//! It is gathered round the thing that asks and never round the patch being made, so two
//! patches that both hold a piece of one street come to the same houses.

use super::index::Here;
use crate::WIDER;
use base::geo::{Bounds, cross};
use base::*;
use board::ProjectWhat;
use facts::{Medium, WayKind};
use land::{SiteUse, Wet};
use record::Sight;
use ways::PieceWhat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Runs { Street(StreetId), Link(LinkId), Rising(ProjectId), Reach(ReachId) }

/// Something long: a street, a road, a river.
pub(super) struct Strip {
    pub line: Vec<Spot>,
    pub half_m: f64,
    /// For a street, how far its plots reach beyond its paving.
    pub built_m: f64,
    pub of: Runs,
    around: Bounds,
}

pub(super) struct Around {
    pub yards: Vec<(SiteId, Ring, Bounds)>,
    pub strips: Vec<Strip>,
    ponds: Vec<(Ring, Bounds)>,
    /// The sea or a great lake may be near, and then every spot has to be asked for.
    shore: bool,
}

/// Half the width of a way, as drawn.
pub(super) fn half_way(sight: &Sight, link: LinkId) -> f64 {
    let l = &sight.ways.links[link];
    sight.facts.way_kinds.get(l.kind).map_or(3.0, |k| half_of(k, l.lanes))
}

/// The same for a kind of way with so many lanes or tracks. More of them take more ground.
pub(super) fn half_of(k: &WayKind, lanes: u8) -> f64 {
    let lanes = lanes.max(1) as f64;
    match k.medium {
        // The kind's width is that of two tracks.
        Medium::Rail => k.wide_m * WIDER as f64 / 2.0 * if lanes < 2.0 { 0.55 } else { 0.5 + 0.25 * lanes },
        Medium::Road => k.wide_m * WIDER as f64 / 2.0 * if lanes > 2.0 { 1.0 + (lanes - 2.0) * 0.25 } else { 1.0 },
        // Nothing lies on the ground but a mark in the grass.
        Medium::Pipe => 2.0,
        Medium::Wire | Medium::Air | Medium::Sea => 0.0,
        Medium::Canal | Medium::River => k.wide_m * WIDER as f64 / 2.0,
    }
}

impl Around {
    pub fn of(here: &Here, box_: &Bounds) -> Around {
        let mut a = Around::bare(here, box_);
        // Slip roads and roundabouts are no lines of the ways, and take ground all the same.
        for (line, half_m, of) in here.ix.junctions(here).strips(box_) { a.strips.push(Strip { around: Bounds::of(&line), line, half_m, built_m: 0.0, of: Runs::Link(of) }); }
        a
    }

    /// The same without them, for whoever looks for their place.
    pub fn bare(here: &Here, box_: &Bounds) -> Around {
        let sight = here.sight;
        let (land, day) = (&sight.land, sight.day);
        let mut a = Around { yards: Vec::new(), strips: Vec::new(), ponds: Vec::new(), shore: false };
        for id in land.sites_in(box_, day) {
            let s = &land.sites[id];
            // Rails and roads are asked for as they are drawn, which is wider.
            if matches!(s.what, SiteUse::Way(_)) { continue; }
            a.yards.push((id, s.edge.clone(), s.edge.bounds()));
        }
        for id in land.streets_in(&box_.grown(60.0), day) {
            let s = &land.streets[id];
            // The plots behind the houses are somebody's as well.
            let (half_m, built_m) = (s.half_m as f64, s.deep_m as f64);
            a.strips.push(Strip { around: s.line.bounds(), line: s.line.0.clone(), half_m, built_m, of: Runs::Street(id) });
        }
        for id in sight.ways.links_in(&box_.grown(40.0), day) {
            let half_m = half_way(sight, id);
            if half_m <= 0.0 || sight.ways.is_natural(id) { continue; }
            let l = &sight.ways.links[id];
            for line in above_ground(l) {
                a.strips.push(Strip { around: Bounds::of(&line), line, half_m, built_m: 0.0, of: Runs::Link(id) });
            }
        }
        for (id, kind, plan, half_m) in rising(here, &box_.grown(40.0)) {
            if kind.medium == Medium::Wire { continue; }
            for line in over_ground(&plan.line, &plan.pieces) { a.strips.push(Strip { around: Bounds::of(&line), line, half_m, built_m: 0.0, of: Runs::Rising(id) }); }
        }
        // A river's own half width is at most some hundreds of metres.
        for (id, around) in here.ix.reaches_in(&box_.grown(400.0)) {
            let r = &land.reaches[id];
            let half_m = r.bed_m() as f64 / 2.0;
            if !around.grown(half_m + 5.0).meets(box_) { continue; }
            a.strips.push(Strip { around, line: r.line.0.clone(), half_m, built_m: 0.0, of: Runs::Reach(id) });
        }
        for (_, p) in land.lakes.iter() {
            let around = p.edge.bounds();
            if p.since <= day && around.meets(box_) { a.ponds.push((p.edge.clone(), around)); }
        }
        let corners = [box_.lo, box_.hi, Spot::new(box_.lo.x, box_.hi.y), Spot::new(box_.hi.x, box_.lo.y), box_.lo.toward(box_.hi, 0.5)];
        a.shore = corners.iter().any(|s| match land.tract_at(*s) {
            Some(t) => land.tracts[t].by_sea || land.tracts[t].is_water(),
            None => true,
        });
        a
    }

    /// How much of a strip somebody has to keep off, or nought if it is their own.
    fn hits_strips(&self, p: Spot, q: Spot, wide: &dyn Fn(&Strip) -> f64) -> bool {
        let here = Bounds::of(&[p, q]);
        self.strips.iter().any(|s| {
            let keep = wide(s);
            if keep <= 0.0 || !s.around.grown(keep).meets(&here) { return false; }
            s.line.windows(2).any(|w| Bounds::of(w).grown(keep).meets(&here) && apart(p, q, w[0], w[1]) < keep)
        })
    }

    /// May something stand all along the stretch from one spot to another?
    pub fn is_free(&self, sight: &Sight, p: Spot, q: Spot, wide: &dyn Fn(&Strip) -> f64) -> bool {
        let here = Bounds::of(&[p, q]);
        for (_, ring, around) in &self.yards {
            if !around.meets(&here) { continue; }
            if ring.holds(p) || ring.holds(q) { return false; }
            if (0..ring.0.len()).any(|i| cross(p, q, ring.0[i], ring.0[(i + 1) % ring.0.len()])) { return false; }
        }
        for (ring, around) in &self.ponds {
            if around.meets(&here) && (ring.holds(p) || ring.holds(q)) { return false; }
        }
        if self.shore && [p, q].iter().any(|s| sight.land.under(*s).is_none_or(|u| !matches!(u.wet, Wet::Dry | Wet::River(_)))) { return false; }
        !self.hits_strips(p, q, wide)
    }

    /// Is an outline free all round and in its middle?
    pub fn is_free_ring(&self, sight: &Sight, ring: &Ring, wide: &dyn Fn(&Strip) -> f64) -> bool {
        let n = ring.0.len();
        let middle = ring.middle();
        self.yards.iter().all(|y| !ring.holds(y.1.middle()))
            && (0..n).all(|i| self.is_free(sight, ring.0[i], ring.0[(i + 1) % n], wide))
            && self.is_free(sight, middle, middle, wide)
    }
}

/// Ways that are being built where there was none, with half the width that each will have. Their ground was bought before
/// the first spade, and what stood on it was pulled down.
pub(super) fn rising<'a>(here: &'a Here, box_: &Bounds) -> impl Iterator<Item = (ProjectId, &'a WayKind, &'a ways::LinePlan, f64)> {
    let box_ = *box_;
    here.ix.rising_ways.iter().filter_map(move |id| {
        let project = &here.sight.board.projects[*id];
        let ProjectWhat::Way { line, lanes, .. } = &project.what else { return None };
        if line.in_place || !line.line.bounds().meets(&box_) { return None; }
        // One that is done stands on the board for some days more, beside the way that it has become.
        let ways = &here.sight.ways;
        let is_open = || line.line.at(line.length_m / 2.0).is_some_and(|(s, _)| ways.links_in(&Bounds::of(&[s]).grown(2.0), here.sight.day).into_iter().any(|l| ways.links[l].kind == line.kind));
        if project.share_done >= 1.0 && is_open() { return None; }
        let kind = here.sight.facts.way_kinds.get(line.kind)?;
        Some((*id, kind, &**line, half_of(kind, *lanes)))
    })
}

/// The parts of a way that do not run under ground.
pub(super) fn above_ground(l: &ways::Link) -> Vec<Vec<Spot>> { over_ground(&l.line, &l.pieces) }

/// The same of any line with its pieces.
pub(super) fn over_ground(line: &Line, pieces: &[ways::Piece]) -> Vec<Vec<Spot>> {
    let under: Vec<(f64, f64)> = pieces.iter().filter(|p| p.what == PieceWhat::Tunnel).map(|p| (p.from_m as f64, p.to_m as f64)).collect();
    if under.is_empty() { return vec![line.0.clone()]; }
    let mut out = Vec::new();
    let mut from = 0.0;
    for (a, b) in under.into_iter().chain([(line.length_m(), f64::INFINITY)]) {
        let part = part(line, from, a);
        if part.len() > 1 { out.push(part); }
        from = b;
    }
    out
}

/// So much of a line, from one distance along it to another.
pub(super) fn part(line: &Line, from: f64, to: f64) -> Vec<Spot> {
    if to - from < 0.5 { return Vec::new(); }
    let mut out: Vec<Spot> = line.at(from).map(|a| a.0).into_iter().collect();
    let mut along = 0.0;
    for w in line.0.windows(2) {
        along += w[0].far(w[1]);
        if along > from + 0.1 && along < to - 0.1 { out.push(w[1]); }
        if along >= to { break; }
    }
    out.extend(line.at(to).map(|a| a.0));
    out.dedup();
    out
}

/// Metres from a spot to a stretch.
pub(super) fn off_stretch(a: Spot, b: Spot, s: Spot) -> f64 {
    let ((ax, ay), (bx, by), (px, py)) = (a.m(), b.m(), s.m());
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    maths::hypot(px - ax - dx * t, py - ay - dy * t)
}

/// Metres between two stretches where they come nearest; nought where they cross.
fn apart(p: Spot, q: Spot, a: Spot, b: Spot) -> f64 {
    if cross(p, q, a, b) { return 0.0; }
    off_stretch(a, b, p).min(off_stretch(a, b, q)).min(off_stretch(p, q, a)).min(off_stretch(p, q, b))
}

/// What everybody keeps off who has no business there: the paving, the rails, the water,
/// and the houses along a street.
pub(super) fn all_of(s: &Strip) -> f64 { s.half_m + s.built_m + if matches!(s.of, Runs::Reach(_)) { 3.0 } else { 1.0 } }

/// Steeper ground than this, rise over run, is left to mines and goats.
pub(super) const STEEP: f32 = 0.22;
