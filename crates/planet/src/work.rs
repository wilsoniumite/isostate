//! The planet on the bench: what the hands that make it pass to one another.
//!
//! `making` holds the order of the work. In each age `crust` moves the plates and says
//! where land rises; `sky` gives warmth and rain; `wear` lets rivers cut, carry and fill,
//! and `ice` scours; `strata` writes down what was laid where. After the last age the
//! work moves to the fine net, `ice` closes with its cold spells, and `soil`, `beds` and
//! `rivers` finish it.

use crate::{Net, Settings, Water};
use base::LakeId;
use base::{Chance, RockId, Table};
use std::sync::Arc;

pub(crate) struct Work {
    pub settings: Settings,
    pub chance: Chance,
    pub net: Arc<Net>,
    pub age: usize,
    /// Metres above the sea of the first age; what counts as sea is `sea_m`.
    pub height: Vec<f64>,
    pub sea_m: f64,
    /// How far below that the river of a point runs, where its valley is narrower than what
    /// the point stands for.
    pub gorge_m: Vec<f32>,
    /// Metres a million years: by the plates, and by the crust floating up again as it
    /// is worn thin.
    pub rises: Vec<f64>,
    /// Kilometres of crust, and whether it is a continent's.
    pub crust_km: Vec<f64>,
    pub land_crust: Vec<bool>,
    pub crust_age: Vec<f32>,
    pub plate: Vec<u8>,
    /// What rivers find at the surface, and how readily it wears (`Rock::wears`).
    pub rock: Vec<RockId>,
    pub wears: Vec<f64>,
    /// Share of the water that sinks into it and runs on underground.
    pub sinks: Vec<f32>,
    /// Metres of loose stuff that rivers and ice have laid down.
    pub loose_m: Vec<f64>,
    pub ice_m: Vec<f64>,
    pub iced: Vec<f32>,
    /// °C and mm for each month.
    pub warmth: Vec<[f32; 12]>,
    pub rain: Vec<[f32; 12]>,
    /// Where water goes next, how much passes (m³ a second), and from the sea upward an
    /// order in which every point comes after the one it flows into.
    pub down: Vec<u32>,
    pub flow: Vec<f64>,
    pub order: Vec<u32>,
    pub water: Vec<Water>,
    pub lakes: Table<LakeId, crate::Lake>,
    /// What this age did at each point: the marks from which rock and ore are told.
    pub marks: Vec<Marks>,
    /// Layers under each point of the coarse net, from the surface down.
    pub layers: Vec<Vec<crate::Layer>>,
}

/// What happened at a place in one age. Several can be true at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Marks(pub u32);
impl Marks {
    pub const ARC: u32 = 1; // volcanoes over a sinking floor
    pub const COLLISION: u32 = 2; // two continents met
    pub const RIFT: u32 = 4;
    pub const HOTSPOT: u32 = 8;
    pub const SEA_FLOOR_PUSHED_UP: u32 = 16;
    pub const SHALLOW_SEA: u32 = 32;
    pub const SHUT_IN_SEA: u32 = 64;
    pub const SWAMP: u32 = 128;
    pub const DESERT: u32 = 256;
    pub const DELTA: u32 = 512;
    pub const REEF: u32 = 1024;
    pub const UPWELLING: u32 = 2048;
    pub const ICE: u32 = 4096;
    pub const FIRST_SEA: u32 = 8192;
    pub const TROPICAL_SOIL: u32 = 16384;
    pub const SALT_LAKE: u32 = 32768;
    pub fn has(self, mark: u32) -> bool { self.0 & mark != 0 }
    pub fn set(&mut self, mark: u32) { self.0 |= mark }
}
