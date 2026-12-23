//! The works that firms build: one generator for each kind, by the method
//! the firm works by, at any size from a workshop to a great works.
//!
//! A works is a compound in a yard of its own. Its size is its capacity over
//! the standard capacity of its method (K over K0), from about 0.4 to 100,
//! and it grows by adding parts: bays, storeys, furnaces, chimneys, kilns,
//! and a yard that widens to hold them (`footprint`). The year it was
//! founded sets its style (stone, timber and water early; brick, then iron
//! and glass), and its state says whether it is going up, working, standing
//! idle or derelict. Each kind is a function in a file here that places
//! parts from `kit` in the yard; `pit` draws the heaps and headframes of
//! the mines, which are not firms.

// (asset-factories, 22 December 2026: a works of any trade in the look of its years)
pub mod ages;
pub mod furnaces;
pub mod kit;
pub mod diggers;
pub mod plant;
pub mod steel;
pub mod trades;
pub mod woodland;

pub use kit::{plume, WIND};

use crate::old::hash::Seed;
use crate::old::kit::Detail;

/// What a works is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// newly founded and not yet at work: walls part of the way up under
    /// scaffolding, no roofs, no smoke
    GoingUp,
    /// at work, and being enlarged this year: scaffolding round its newest part
    Extending,
    /// at work
    Working,
    /// standing whole with its fires out and its gate shut
    Idle,
    /// closed for good: roofs falling in, chimneys broken, weeds in the yard
    Derelict,
}

impl State {
    pub const ALL: [State; 5] = [State::GoingUp, State::Extending, State::Working, State::Idle, State::Derelict];

    pub fn label(self) -> &'static str {
        match self {
            State::GoingUp => "going up",
            State::Extending => "being enlarged",
            State::Working => "working",
            State::Idle => "standing idle",
            State::Derelict => "derelict",
        }
    }
}

/// A works to draw.
#[derive(Clone, Copy, Debug)]
pub struct Works {
    /// its size: its capacity over the standard capacity of its method (K
    /// over K0), from a workshop of 0.4 to a great works of 100. The game
    /// hands it a size from a ladder (`rung`, `rung_size`) so that a works
    /// changes in steps that can be seen.
    pub size: f32,
    /// the year it was founded, which sets its style
    pub founded: i32,
    pub state: State,
    /// a river runs by the site (an early works then takes its power from a wheel)
    pub water: bool,
    /// a railway runs by the site
    pub rail: bool,
    /// how much of it to draw (`Detail`): the viewer chooses by where the
    /// camera is, as it does for a house. Far: walls, roofs and the tall
    /// chimneys. Play: openings as flat panels, stacks, the yard's wall and
    /// what stands in it. Near: everything. The yard's ground and water
    /// (what goes into `flat`) and where the flag flies are the same at all three.
    pub detail: Detail,
    /// the works' own two numbers, which settle every choice it makes for itself
    pub seed: Seed,
}

impl Works {
    /// A working works of the middle of the period, away from water and rail, drawn in full.
    pub fn new(size: f32) -> Works {
        Works { size, founded: 1820, state: State::Working, water: false, rail: false, detail: Detail::Near, seed: Seed::of(0) }
    }
}

/// How much bigger than at the standard size a works' buildings are drawn.
pub(crate) fn grain(size: f32) -> f32 {
    size.clamp(0.4, 120.0).powf(0.10)
}
