//! What passes between the two halves of this crate. `stage`, `ground`, `water`, `fields`,
//! `woods`, `wild` and `slice` hold the patches, the land and what grows on it, and the cut;
//! `things` puts up whatever people have built and whatever moves.

use crate::fields::On;
use crate::fields::work::Stead;
use crate::water::Courses;
use crate::{GroundInk, GroundMesh, Mover, Patch, Placed, Smoke, When};
use base::geo::Bounds;
use base::*;
use kit::{Detail, Kit, Piece};
use record::Sight;
use std::collections::BTreeMap;

/// One patch while it is being made. A thing belongs to the patch in which its own spot
/// lies, though it may reach over the edge.
pub(crate) struct Bench<'a> {
    pub sight: &'a Sight,
    pub when: When,
    pub detail: Detail,
    /// How many times doubled it is ([`crate::PatchKey::size`]).
    pub size: u8,
    /// The ground of this patch, and the spot from which its metres are counted.
    pub bounds: Bounds,
    pub from: [f64; 2],
    pub kit: &'a dyn Kit,
    /// The rivers as they are let into the ground of this patch.
    pub courses: &'a Courses,
    pub pieces: PieceBook,
    pub placed: Vec<Placed>,
    pub movers: Vec<Mover>,
    /// Boats, as long as the water on which they go is open.
    pub boats: Vec<(Mover, On)>,
    pub smoke: Vec<Smoke>,
    /// Outlines nothing else may stand in, with the ink their ground has: yards, streets,
    /// beds of rails, roads. `things` fills it first; the country keeps fields, trees and
    /// animals off it and draws the ground of it.
    pub taken: Vec<(Ring, GroundInk)>,
    /// Extra ground of its own height: banks, cuttings, quays, pits, tips.
    pub shaped: GroundMesh,
    /// Trees in gardens and along streets. `woods` plants them, for they have leaves only while
    /// the others have.
    pub trees: Vec<Tree>,
    /// Ground of a town by the water, where the shore is a wall and no beach, and the quays that have
    /// a wall of their own already.
    pub fronts: Vec<Ring>,
    pub quays: Vec<Ring>,
    /// Where roads go through a river, whose water is shallow there.
    pub fords: Vec<Ford>,
    /// Where heaps lie that are no works': nobody has a garden or a green there.
    pub tipped: Vec<Ring>,
    /// Outlines of towns as they are drawn, for whatever keeps its distance from them.
    pub towns: Vec<Ring>,
    /// What is being put down is drawn larger, because it is seen from afar (`things::afar`).
    pub moved: Option<Moved>,
    /// Farmsteads, for `fields::work`, which knows what goes on in their yards in this week.
    pub steads: Vec<Stead>,
}

/// From one bank to the other along a road, metres on the sheet, and so far to either side of that.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ford { pub ends: [[f64; 2]; 2], pub half: f64 }

/// A tree that somebody planted by his house, so many times as large as from near by.
pub(crate) struct Tree { pub at: Spot, pub key: Key, pub tall_m: f64, pub larger: f64 }

/// A yard seen from afar: what stands in it is so many times as far from its middle, and each piece of
/// it so many times as large.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moved { pub from: Spot, pub apart: f64, pub larger: f64 }

impl Moved {
    pub fn of(&self, at: Spot) -> Spot {
        let ((fx, fy), (x, y)) = (self.from.m(), at.m());
        Spot::from_m(fx + (x - fx) * self.apart, fy + (y - fy) * self.apart)
    }
}

/// Pieces asked for in this patch, each once. The stage gives them their final numbers.
#[derive(Default)]
pub(crate) struct PieceBook { pub rows: Vec<Piece>, pub found: BTreeMap<Piece, u32> }
impl PieceBook {
    pub fn row(&mut self, piece: Piece) -> u32 {
        if let Some(n) = self.found.get(&piece) { return *n; }
        let n = self.rows.len() as u32;
        self.found.insert(piece.clone(), n);
        self.rows.push(piece);
        n
    }
}

impl Bench<'_> {
    /// A spot in the patch's own metres: x east, y up (as tall as life; the drawing
    /// stretches heights), z south.
    pub fn place(&self, at: Spot, up_m: f32) -> [f32; 3] {
        let (x, y) = at.m();
        [(x - self.from[0]) as f32, self.ground(at) + up_m, (self.from[1] - y) as f32]
    }
    /// How high the ground is as it is drawn: the land with all that was dug, and beside a river
    /// its bank.
    pub fn ground(&self, at: Spot) -> f32 {
        let (x, y) = at.m();
        self.courses.shape([x, y], self.sight.land.height(at) as f64) as f32
    }
    /// Does this patch have to put up a thing that stands at this spot?
    pub fn mine(&self, at: Spot) -> bool {
        let at = self.moved.map_or(at, |m| m.of(at));
        at.x >= self.bounds.lo.x && at.x < self.bounds.hi.x && at.y >= self.bounds.lo.y && at.y < self.bounds.hi.y
    }
}

/// A patch made, before the stage has numbered its pieces.
pub(crate) struct Made { pub patch: Patch, pub pieces: Vec<Piece> }
