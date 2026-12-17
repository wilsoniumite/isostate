//! Stage 3: rock by era. Every cell keeps a column of rock, a stack of layers
//! from the basement up, laid era by era from the cell's own past (`Era`):
//! where the crust then sat, what happened to it, how high it stood against
//! that era's sea, the era's climate there, and how much crust the era added.
//!
//! - **The basement.** Continental crust begins as gneiss, with banded iron in
//!   the oldest shields; ocean floor and the arc crust grown from it begin as
//!   basalt, laid in the era it was made.
//! - **Sediment** is laid where there was room: on shelves and in basins under
//!   the sea, on land low enough to gather it, and deep in a rift. What it is
//!   comes from the sea's warmth and the land round it, or from the climate on
//!   land: limestone in warm shallow seas far from rivers' mud, chalk in a
//!   hothouse era's deeper shelf, salt where a warm sea was shut in by land
//!   under a dry sky, black shale (the source of oil) where a warm sea was shut
//!   in under a wet one, coal measures in the swamps of the wet tropics, red
//!   beds on dry low land, tillite under ice.
//! - **Land high in an era** loses its top to that era's wear, leaving an
//!   unconformity on the layer below.
//! - **A collision** folds what lies in its path and, by how much crust it
//!   added, bakes it: shale to slate and then schist, limestone to marble,
//!   sandstone to quartzite. Where it added much, granite with tin intrudes.
//! - **An arc** piles andesite and intrudes granite with copper and gold, by
//!   how much crust it added; **hotspots** and **rifts** pour basalt.
//! - **Oil and gas** come at the end: black shale buried 1.5 to 4 km deep
//!   gives oil, deeper gas, held in the first sandstone or limestone above it
//!   that something seals.
//!
//! The marks of stage 1 are weighed by the crust the era added
//! (`Era::gain_qkm`), not by the mark alone: on a planet this small most land
//! has been in an arc's or a belt's reach some time, but few places got much.
//! A pluton or an ore body stands where noise read at the crust's origin is
//! high enough, so that they come as blobs that move with the crust.
//!
//! Stage 4 will wear the land and bare what is under it. Until then a rough
//! stripping (`Columns::strip_m`) takes off what high and old ground and young
//! belts would have lost, for the pictures and the numbers.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::m;
use crate::climate::{Group, zonal_c};
use crate::grid::{Grid, V3};
use crate::noise::fbm;
use crate::plates::{Era, Kind, What};

/// The rocks. Sixteen kinds, alluvium, and the four that ice leaves (stage 4b).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Rock {
    /// The old basement of the continents: gneiss and granite older than the record.
    Gneiss = 0,
    /// Granite intruded in an era: over subduction (with copper and gold) or in a belt (with tin).
    Granite = 1,
    /// Lava of ocean floor, hotspots and rifts.
    Basalt = 2,
    /// Lava of an arc of volcanoes.
    Andesite = 3,
    Sandstone = 4,
    Shale = 5,
    Limestone = 6,
    Chalk = 7,
    /// Sandstone, shale and seams of coal laid in a swamp.
    CoalMeasures = 8,
    /// Salt and gypsum, from a warm sea shut in under a dry sky.
    Evaporite = 9,
    /// Sandstone and mudstone of dry low land, red with rust.
    RedBeds = 10,
    /// What ice left: boulders in clay, turned to stone.
    Tillite = 11,
    /// Shale a collision folded and baked a little.
    Slate = 12,
    /// Shale, lava or tillite a collision baked hard.
    Schist = 13,
    /// Limestone or chalk baked.
    Marble = 14,
    /// Sandstone baked.
    Quartzite = 15,
    /// Today's river and coastal sands and muds.
    Alluvium = 16,
    /// Boulder clay that ice laid under itself (stage 4b).
    Till = 17,
    /// Boulders and gravel piled in a ridge along the ice's furthest line.
    Moraine = 18,
    /// Sand and gravel the meltwater rivers spread below the ice.
    Outwash = 19,
    /// Silt the wind blew off the outwash in the cold dry belts: light and very fertile.
    Loess = 20,
}

/// What kind of rock, for the map's colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Basement,
    Intrusive,
    Volcanic,
    Sedimentary,
    Metamorphic,
}

impl Rock {
    pub const ALL: [Rock; 21] = [
        Rock::Gneiss, Rock::Granite, Rock::Basalt, Rock::Andesite, Rock::Sandstone, Rock::Shale, Rock::Limestone, Rock::Chalk,
        Rock::CoalMeasures, Rock::Evaporite, Rock::RedBeds, Rock::Tillite, Rock::Slate, Rock::Schist, Rock::Marble, Rock::Quartzite,
        Rock::Alluvium, Rock::Till, Rock::Moraine, Rock::Outwash, Rock::Loess,
    ];

    /// How many rocks there are.
    pub const COUNT: usize = 21;

    pub fn name(self) -> &'static str {
        const N: [&str; 21] = [
            "gneiss", "granite", "basalt", "andesite", "sandstone", "shale", "limestone", "chalk", "coal measures", "evaporite", "red beds",
            "tillite", "slate", "schist", "marble", "quartzite", "alluvium", "till", "moraine", "outwash", "loess",
        ];
        N[self as usize]
    }

    pub fn class(self) -> Class {
        use Rock::*;
        match self {
            Gneiss => Class::Basement,
            Granite => Class::Intrusive,
            Basalt | Andesite => Class::Volcanic,
            Slate | Schist | Marble | Quartzite => Class::Metamorphic,
            _ => Class::Sedimentary,
        }
    }

    /// The bulk goods it gives where it lies at the surface, each 0 to 1: building
    /// stone, clay, and limestone (for lime and cement, and as flux for iron).
    pub fn bulk(self) -> [f32; 3] {
        use Rock::*;
        match self {
            Gneiss => [0.5, 0.0, 0.0],
            Granite => [1.0, 0.1, 0.0],
            Basalt => [0.6, 0.0, 0.0],
            Andesite => [0.5, 0.0, 0.0],
            Sandstone => [0.9, 0.1, 0.0],
            Shale => [0.1, 0.9, 0.0],
            Limestone => [0.8, 0.0, 1.0],
            Chalk => [0.2, 0.1, 0.9],
            CoalMeasures => [0.4, 0.6, 0.0],
            Evaporite => [0.0, 0.1, 0.1],
            RedBeds => [0.6, 0.4, 0.0],
            Tillite => [0.3, 0.4, 0.0],
            Slate => [0.8, 0.1, 0.0],
            Schist => [0.3, 0.0, 0.0],
            Marble => [1.0, 0.0, 0.8],
            Quartzite => [0.7, 0.0, 0.0],
            Alluvium => [0.0, 0.8, 0.0],
            Till => [0.2, 0.5, 0.0],
            Moraine => [0.4, 0.1, 0.0],
            Outwash => [0.3, 0.1, 0.0],
            Loess => [0.0, 0.6, 0.1],
        }
    }

    /// The core's seven rocks (`isostate-core`'s `landform::ROCK_NAMES`: basement,
    /// cap, soft, band, vale, coal measures, alluvium) that this rock would be
    /// read as, by its index there. docs/designs/globe.md at the tag v0.6.0 has the table.
    pub fn core_rock(self) -> u8 {
        use Rock::*;
        match self {
            Gneiss | Granite | Schist | Andesite => 0,
            Basalt | Quartzite | Marble => 1,
            Chalk | RedBeds | Evaporite => 2,
            Sandstone | Limestone | Slate => 3,
            Shale | Tillite | Till => 4,
            CoalMeasures => 5,
            Alluvium | Loess => 6,
            Moraine | Outwash => 3,
        }
    }
}

/// The riches a layer may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Rich {
    None = 0,
    Coal = 1,
    /// Banded iron in the old shields, ironstone in shales and coal measures.
    Iron = 2,
    Copper = 3,
    Gold = 4,
    LeadZinc = 5,
    Tin = 6,
    Salt = 7,
    Oil = 8,
    Gas = 9,
}

impl Rich {
    pub const ALL: [Rich; 9] = [Rich::Coal, Rich::Iron, Rich::Copper, Rich::Gold, Rich::LeadZinc, Rich::Tin, Rich::Salt, Rich::Oil, Rich::Gas];
    pub fn name(self) -> &'static str {
        const N: [&str; 10] = ["none", "coal", "iron", "copper", "gold", "lead and zinc", "tin", "salt", "oil", "gas"];
        N[self as usize]
    }
}

/// How a layer lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Fold {
    Flat = 0,
    Tilted = 1,
    Folded = 2,
}

/// One layer of a column: ten bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Layer {
    /// Thickness, m.
    pub thick_m: u16,
    pub rock: Rock,
    /// The era it was laid in, 1 to `eras`; 0 for what was there before the record.
    pub era: u8,
    pub fold: Fold,
    /// `ERODED`: its top was worn away in some era, an unconformity above it.
    pub marks: u8,
    /// Up to two riches and their amounts, 1 to 255 (0 none): 255 is as rich as
    /// a layer of its kind comes.
    pub rich: [Rich; 2],
    pub amount: [u8; 2],
}

/// `Layer::marks`: its top was worn away, and what lies on it is younger by a gap.
pub const ERODED: u8 = 1;

impl Layer {
    fn new(rock: Rock, era: u8, thick_m: f64) -> Layer {
        Layer { thick_m: thick_m.round().clamp(0.0, 65_000.0) as u16, rock, era, fold: Fold::Flat, marks: 0, rich: [Rich::None; 2], amount: [0; 2] }
    }

    /// The amount of a rich this layer holds, 0 if none.
    pub fn holds(&self, r: Rich) -> u8 {
        (0..2).filter(|&k| self.rich[k] == r).map(|k| self.amount[k]).max().unwrap_or(0)
    }

    /// Gives the layer a rich, in a free slot or in place of a smaller one.
    fn enrich(&mut self, r: Rich, amount: f64) {
        let a = amount.round().clamp(0.0, 255.0) as u8;
        if a == 0 {
            return;
        }
        if let Some(k) = (0..2).find(|&k| self.rich[k] == r) {
            self.amount[k] = self.amount[k].max(a);
            return;
        }
        let k = if self.rich[0] == Rich::None { 0 } else if self.rich[1] == Rich::None { 1 } else if self.amount[0] <= self.amount[1] { 0 } else { 1 };
        if self.rich[k] == Rich::None || self.amount[k] < a {
            self.rich[k] = r;
            self.amount[k] = a;
        }
    }
}

/// The rock's settings. Thicknesses are for an era of 50 Myr and scale with
/// the era's length.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Strata {
    /// Sediment an era lays on a shelf (under 0 to 600 m of sea), m.
    pub shelf_m: f64,
    /// In deeper sea over continental crust, m.
    pub basin_m: f64,
    /// In a rift, m, whatever the height.
    pub rift_m: f64,
    /// In a foreland basin beside a belt, m, at its deepest.
    pub foreland_m: f64,
    /// On land up to `low_top_m` high, m at the shore, falling to none there.
    pub low_m: f64,
    pub low_top_m: f64,
    /// Land this far below the mean round it, m, is a basin that gathers as
    /// much as the shore.
    pub basin_deep_m: f64,
    /// On the deep ocean floor, m.
    pub pelagic_m: f64,
    /// Share of an era's height above `wear_above_m` that the era wears away.
    pub wear: f64,
    pub wear_above_m: f64,
    /// Crust a collision added, km, at which what lay in its path is folded
    /// (less tilts it), baked a little (slate), and baked hard (schist, marble,
    /// quartzite).
    pub fold_km: f64,
    pub slate_km: f64,
    pub bake_km: f64,
    /// Crust an arc added, km, from which it piles andesite and intrudes granite.
    pub arc_km: f64,
    /// Lava an arc, hotspot or rift lays for each km of crust it added, m.
    pub lava_m_per_km: f64,
    /// The share of a sea's or land's neighbourhood that is land, above which a
    /// sea is shut in (salt, black shale) and below which rivers' mud does not
    /// reach it (limestone).
    pub shut_in: f64,
    /// The share of land round a warm sea above which rivers' mud keeps
    /// limestone from forming, and shale is laid instead.
    pub muddy: f64,
    /// A warm sea, °C at the surface, for limestone, salt and black shale.
    pub warm_sea_c: f64,
    /// An era this much warmer than today lays chalk on its deeper shelves.
    pub chalk_c: f64,
    /// Thin layers are merged into a neighbour, m; a column keeps at most `MAX_LAYERS`.
    pub merge_m: f64,
    /// The players' knobs: how much coal, metal ore and oil the column holds,
    /// times the default (0 none), and how deep the rough stripping cuts.
    pub coal: f64,
    pub riches: f64,
    pub oil: f64,
    pub strip: f64,
}

impl Default for Strata {
    fn default() -> Strata {
        Strata {
            shelf_m: 500.0,
            basin_m: 300.0,
            rift_m: 1500.0,
            foreland_m: 1500.0,
            low_m: 200.0,
            low_top_m: 250.0,
            basin_deep_m: 250.0,
            pelagic_m: 60.0,
            wear: 0.3,
            wear_above_m: 500.0,
            fold_km: 1.5,
            slate_km: 3.0,
            bake_km: 8.0,
            arc_km: 2.0,
            lava_m_per_km: 150.0,
            shut_in: 0.65,
            muddy: 0.6,
            warm_sea_c: 18.0,
            chalk_c: 4.0,
            merge_m: 15.0,
            coal: 1.0,
            riches: 1.0,
            oil: 1.0,
            strip: 1.0,
        }
    }
}

/// Within this many metres of the surface a rich is near enough to be won
/// (a mine of the 1800s), and oil and gas within `DRILL_M`.
pub const NEAR_M: f64 = 300.0;
pub const DRILL_M: f64 = 2000.0;

/// The most layers a column keeps.
pub const MAX_LAYERS: usize = 16;

/// Earth's median height of land, about, m. The plates' land has not been
/// worn (stage 4 wears it) and stands about twice as high, so the rock reads
/// each era's land heights scaled to it: low ground is low against that era's
/// land, as Earth's is against Earth's.
pub const EARTH_LAND_M: f64 = 450.0;

/// The basement's thickness as a column keeps it, m: what lies below is not kept.
pub const BASEMENT_M: f64 = 12_000.0;

/// What one cell's column is laid from.
pub struct Ground<'a> {
    pub past: &'a [Era],
    /// Today's kind and when the crust was made (Myr after the planet's start).
    pub kind: Kind,
    pub born_myr: f32,
    /// Each era's warmth against today's at the equator, °C (the world's own included).
    pub warmth_c: &'a [f32],
    /// For each era: the share of land round the cell (about 60 km), and the
    /// crust collisions near it added (about 100 km), km.
    pub around: &'a [f32],
    pub belt_near: &'a [f32],
    /// For each era, how far the cell lay below the mean height round it
    /// (about 120 km), m: a basin, which gathers sediment even well above the sea.
    pub hollow: &'a [f32],
    /// For each era, what the land's heights are multiplied by before they
    /// are read: Earth's median land height over that era's (`EARTH_LAND_M`).
    pub land_scale: &'a [f32],
    /// For each era, two numbers of noise from 0 to 1, read at the crust's
    /// origin (so they move with it): where plutons and swamps stand, and
    /// where ore lies in them.
    pub noise: &'a [[f32; 2]],
    /// Today's height against the sea, m.
    pub height_m: f32,
    pub era_myr: f64,
}

/// A layer while the column is laid: with its deepest burial so far, and whether
/// it is black shale that may give oil.
#[derive(Clone, Copy)]
struct Work {
    l: Layer,
    deepest_m: f32,
    organic: f32,
}

fn work(l: Layer) -> Work {
    Work { l, deepest_m: 0.0, organic: 0.0 }
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Lays `m` metres (for an era of 50 Myr; times `dt`) of a rock on top of the
/// column; nothing if under a metre. Returns its index.
fn put(col: &mut Vec<Work>, era: u8, dt: f64, rock: Rock, m: f64) -> Option<usize> {
    if m * dt < 1.0 {
        return None;
    }
    col.push(work(Layer::new(rock, era, m * dt)));
    Some(col.len() - 1)
}

/// Inserts a layer `depth_m` below the top of the column, splitting the layer
/// there, but never into the basement: at most on top of it.
fn intrude(col: &mut Vec<Work>, l: Layer, depth_m: f64) {
    let mut d = 0.0;
    let mut k = col.len();
    while k > 1 {
        let t = col[k - 1].l.thick_m as f64;
        if d + t > depth_m {
            // split this layer: the part below the intrusion keeps its place
            let below = d + t - depth_m;
            let mut lower = col[k - 1];
            lower.l.thick_m = below.round() as u16;
            col[k - 1].l.thick_m = (t - below).round() as u16;
            col.insert(k - 1, lower);
            col.insert(k, work(l));
            return;
        }
        d += t;
        k -= 1;
    }
    col.insert(1.min(col.len()), work(l));
}

/// Wears `depth_m` off the top of the column, the basement kept at least 1 km;
/// marks what is left at the top as worn.
fn wear(col: &mut Vec<Work>, depth_m: f64) {
    let mut left = depth_m;
    while left > 0.5 && !col.is_empty() {
        let k = col.len() - 1;
        let t = col[k].l.thick_m as f64;
        let floor = if k == 0 { 1000.0 } else { 0.0 };
        let take = left.min(t - floor);
        if take <= 0.0 {
            break;
        }
        col[k].l.thick_m = (t - take).round() as u16;
        left -= take;
        if col[k].l.thick_m == 0 && k > 0 {
            col.pop();
        }
    }
    if depth_m > 1.0 {
        if let Some(top) = col.last_mut() {
            top.l.marks |= ERODED;
        }
    }
}

/// Lays one cell's column from its past.
pub fn lay(g: &Ground, s: &Strata) -> Vec<Layer> {
    lay_deep(g, s, &[])
}

/// Lays one cell's column from its past and, with deep time (a study,
/// `deep`), from what each era's rivers wore off it and laid on it, m
/// (`deep`, one pair an era, or empty): the wear and the clastic fill are
/// then the rivers' own, in place of the rules' (the shelf's limestone and
/// salt, the deep sea's ooze and the rifts' fill are still the rules').
pub fn lay_deep(g: &Ground, s: &Strata, deep: &[[u16; 2]]) -> Vec<Layer> {
    let e = g.past.len();
    let dt = g.era_myr / 50.0;
    let mut col: Vec<Work> = Vec::new();
    let first = g.past.iter().position(|r| r.what != What::Unmade).unwrap_or(e);
    // the basement
    if g.kind == Kind::Continent {
        let mut b = Layer::new(Rock::Gneiss, 0, BASEMENT_M);
        // banded iron in the oldest shields (older than 1,200 Myr before the record)
        let n = g.noise.first().map_or(0.0, |v| v[1] as f64);
        let n = if s.riches > 0.0 { 1.0 - (1.0 - n) / s.riches } else { -1.0 };
        let old = smooth(1200.0, 1900.0, -g.born_myr as f64);
        if old > 0.0 && n > 0.65 {
            b.enrich(Rich::Iron, 255.0 * s.riches.min(1.5) * old * smooth(0.65, 0.85, n));
        }
        col.push(work(b));
    } else if first < e {
        col.push(work(Layer::new(Rock::Basalt, if g.born_myr < 0.0 && first == 0 { 0 } else { first as u8 + 1 }, BASEMENT_M)));
    } else {
        return Vec::new();
    }
    for k in first..e {
        let r = g.past[k];
        let era = k as u8 + 1;
        let h = r.height_hm as f64 * 100.0;
        let gain = r.gain_qkm as f64 / 4.0;
        let lat = (r.lat as f64).to_radians();
        let sea_c = zonal_c(lat) + g.warmth_c[k] as f64 * (1.0 + m::powi(m::sin(lat), 2));
        let around = g.around[k] as f64;
        let [n_place, n_ore] = g.noise[k].map(|v| v as f64);
        // the knobs: more riches or coal lay ore and swamps over more of the
        // noise's range (none at 0), and richer
        let n_ore = if s.riches > 0.0 { 1.0 - (1.0 - n_ore) / s.riches } else { -1.0 };
        let n_swamp = if s.coal > 0.0 { 1.0 - (1.0 - n_place) / s.coal } else { -1.0 };
        // 1. what happened: collisions fold and bake, arcs and hotspots build
        match r.what {
            What::Collision if gain > 0.0 => {
                let fold = if gain >= s.fold_km { Fold::Folded } else { Fold::Tilted };
                for w in col.iter_mut().skip(1) {
                    w.l.fold = w.l.fold.max(fold);
                    if gain >= s.slate_km {
                        w.organic = 0.0;
                    }
                    let hard = gain >= s.bake_km;
                    w.l.rock = match w.l.rock {
                        Rock::Shale if hard => Rock::Schist,
                        Rock::Shale if gain >= s.slate_km => Rock::Slate,
                        Rock::Slate | Rock::Basalt | Rock::Andesite | Rock::Tillite if hard => Rock::Schist,
                        Rock::Limestone | Rock::Chalk if hard => Rock::Marble,
                        Rock::Sandstone | Rock::RedBeds if hard => Rock::Quartzite,
                        o => o,
                    };
                }
                // granite with tin, where the belt was thickened most
                let share = 0.5 * smooth(s.bake_km * 0.5, s.bake_km * 1.5, gain);
                if n_place > 1.0 - share {
                    let mut gr = Layer::new(Rock::Granite, era, 3000.0);
                    gr.fold = Fold::Flat;
                    if n_ore > 0.5 {
                        gr.enrich(Rich::Tin, 255.0 * s.riches.min(1.5) * smooth(0.5, 0.9, n_ore));
                    }
                    intrude(&mut col, gr, 2000.0);
                }
            }
            What::Arc if gain >= s.arc_km => {
                // granite with copper and gold under the volcanoes, where much was added
                let share = 0.6 * smooth(s.arc_km, s.arc_km * 4.0, gain);
                if n_place > 1.0 - share {
                    let mut gr = Layer::new(Rock::Granite, era, 3000.0);
                    if n_ore > 0.35 {
                        gr.enrich(Rich::Copper, 255.0 * s.riches.min(1.5) * smooth(0.35, 0.8, n_ore));
                    }
                    if n_ore > 0.7 {
                        gr.enrich(Rich::Gold, 255.0 * s.riches.min(1.5) * smooth(0.7, 0.95, n_ore));
                    }
                    intrude(&mut col, gr, 800.0);
                }
                let mut an = Layer::new(Rock::Andesite, era, (s.lava_m_per_km * gain).min(3000.0));
                // copper and gold in the volcanoes' own rock, from their hot springs
                if n_ore > 0.7 {
                    an.enrich(Rich::Copper, 160.0 * s.riches.min(1.5) * smooth(0.7, 0.95, n_ore));
                    an.enrich(Rich::Gold, 120.0 * s.riches.min(1.5) * smooth(0.8, 1.0, n_ore));
                }
                col.push(work(an));
            }
            What::Hotspot if gain >= 0.5 => {
                col.push(work(Layer::new(Rock::Basalt, era, (s.lava_m_per_km * gain).min(3000.0))));
            }
            What::Rift => {
                col.push(work(Layer::new(Rock::Basalt, era, 100.0 + s.lava_m_per_km * gain.min(10.0))));
            }
            _ => {}
        }
        // lead and zinc in the limestone of a belt's foreland: brines driven out
        // of the belt, where the belt itself added little here
        if g.belt_near[k] as f64 >= 0.5 * s.fold_km && !(r.what == What::Collision && gain >= s.fold_km) && n_ore > 0.6 {
            if let Some(w) = col.iter_mut().rev().find(|w| matches!(w.l.rock, Rock::Limestone | Rock::Chalk | Rock::Marble)) {
                w.l.enrich(Rich::LeadZinc, 255.0 * s.riches.min(1.5) * smooth(0.6, 0.9, n_ore) * smooth(0.5, 2.0, g.belt_near[k] as f64 / s.fold_km));
            }
        }
        // 2. deep time: what the rivers wore off and laid on, as they did it
        if let Some(&[worn, laid]) = deep.get(k) {
            let (worn, laid) = (worn as f64, laid as f64);
            let clim = r.climate;
            let dry = clim.group() == Some(Group::B);
            // a foreland: beside a belt of the era, not in it, where the
            // crust bowed down and the range's waste lay thick; its swamps
            // spread wider than a lowland's, as the coal fields of Britain
            // and the Ruhr lay along the foot of the Variscan ranges
            let foreland = g.belt_near[k] as f64 >= 0.5 * s.fold_km && !(r.what == What::Collision && gain >= s.fold_km) && laid >= 100.0;
            let (tropic_swamp, temperate_swamp) = if foreland { (0.2, 0.5) } else { (0.35, 0.7) };
            if worn >= 1.0 {
                wear(&mut col, worn);
            }
            if r.what == What::Rift && h < 1500.0 {
                // a rift's floor: the rule's fill, the rivers' on top
                let m = s.rift_m * (0.5 + 0.5 * around.max(0.3));
                put(&mut col, era, dt, if dry { Rock::RedBeds } else { Rock::Sandstone }, 0.6 * m);
                put(&mut col, era, dt, Rock::Shale, 0.4 * m);
            }
            if h > 0.0 {
                if laid >= 1.0 {
                    if clim.ice() {
                        put(&mut col, era, 1.0, Rock::Tillite, laid);
                    } else if (clim.wet_tropical() && n_swamp > tropic_swamp) || (clim.group() == Some(Group::C) && !clim.dry() && n_swamp > temperate_swamp) {
                        let tropic = if clim.wet_tropical() { 1.0 } else { 0.5 };
                        if let Some(i) = put(&mut col, era, 1.0, Rock::CoalMeasures, laid) {
                            col[i].l.enrich(Rich::Coal, 255.0 * s.coal.min(1.5) * tropic * smooth(20.0, 300.0, laid).max(0.3) * (0.45 + 0.55 * n_place));
                            if n_ore > 0.65 {
                                col[i].l.enrich(Rich::Iron, 120.0 * s.riches.min(1.5) * smooth(0.65, 0.9, n_ore));
                            }
                        }
                    } else if dry {
                        put(&mut col, era, 1.0, Rock::RedBeds, laid);
                        if around > 0.9 && h <= 150.0 {
                            if let Some(i) = put(&mut col, era, dt, Rock::Evaporite, 60.0) {
                                col[i].l.enrich(Rich::Salt, 140.0);
                            }
                        }
                    } else {
                        put(&mut col, era, 1.0, if laid > 300.0 { Rock::Shale } else { Rock::Sandstone }, laid);
                    }
                }
            } else {
                let warm = sea_c >= s.warm_sea_c;
                let shut = around >= s.shut_in;
                // rivers' mud: more than 100 m an era keeps the limestone away
                let muddy = laid >= 100.0;
                if h > -600.0 {
                    if warm && shut && dry {
                        put(&mut col, era, dt, Rock::Limestone, 0.6 * s.shelf_m);
                        if let Some(i) = put(&mut col, era, dt, Rock::Evaporite, 0.4 * s.shelf_m) {
                            col[i].l.enrich(Rich::Salt, 255.0 * smooth(0.0, 0.3, around - s.shut_in));
                        }
                    } else if warm && !muddy {
                        let chalk = g.warmth_c[k] as f64 >= s.chalk_c && h < -150.0;
                        put(&mut col, era, dt, if chalk { Rock::Chalk } else { Rock::Limestone }, s.shelf_m);
                    }
                    // a delta's top, filled to the sea's level in a wet warm
                    // climate: the coastal swamps of coal, over the delta's sands
                    let swamp = (clim.wet_tropical() && n_swamp > tropic_swamp) || (clim.group() == Some(Group::C) && !clim.dry() && n_swamp > temperate_swamp);
                    if laid >= 50.0 && h >= -50.0 && swamp {
                        put(&mut col, era, 1.0, Rock::Sandstone, 0.6 * laid);
                        if let Some(i) = put(&mut col, era, 1.0, Rock::CoalMeasures, 0.4 * laid) {
                            let tropic = if clim.wet_tropical() { 1.0 } else { 0.5 };
                            col[i].l.enrich(Rich::Coal, 255.0 * s.coal.min(1.5) * tropic * (0.45 + 0.55 * n_place));
                            if n_ore > 0.65 {
                                col[i].l.enrich(Rich::Iron, 120.0 * s.riches.min(1.5) * smooth(0.65, 0.9, n_ore));
                            }
                        }
                    } else if laid >= 1.0 {
                        let rock = if h > -150.0 && !(warm && muddy) { Rock::Sandstone } else { Rock::Shale };
                        if let Some(i) = put(&mut col, era, 1.0, rock, laid) {
                            if rock == Rock::Shale && (warm || shut) {
                                col[i].organic = if shut { 1.0 } else { 0.5 };
                            }
                            if rock == Rock::Shale && warm && n_ore > 0.75 {
                                col[i].l.enrich(Rich::Iron, 180.0 * s.riches.min(1.5) * smooth(0.75, 0.95, n_ore));
                            }
                        }
                    }
                } else {
                    put(&mut col, era, 1.0, Rock::Shale, laid);
                    let floats = g.kind == Kind::Continent || (g.kind == Kind::Arc && h > -2000.0);
                    if !floats {
                        put(&mut col, era, dt, if sea_c >= s.warm_sea_c - 4.0 && h > -4500.0 { Rock::Chalk } else { Rock::Shale }, s.pelagic_m);
                    }
                }
            }
            let mut d = 0.0f32;
            for w in col.iter_mut().rev() {
                w.deepest_m = w.deepest_m.max(d);
                d += w.l.thick_m as f32;
            }
            continue;
        }
        // 2. sediment where there was room, or wear where the land stood high
        let rift = r.what == What::Rift;
        // a foreland: the crust beside a belt bowed down under its weight,
        // and filled with what the belt sheds
        let foreland = if !(r.what == What::Collision && gain >= s.fold_km) && h < 1500.0 { smooth(0.5, 2.0, g.belt_near[k] as f64 / s.fold_km) } else { 0.0 };
        let floats = g.kind == Kind::Continent || (g.kind == Kind::Arc && h > -2000.0);
        let clim = r.climate;
        let dry = clim.group() == Some(Group::B);
        if rift && h < 1500.0 {
            // a rift's floor gathers deep fill: salt in a dry belt, lake shales in a wet one
            let m = s.rift_m * (0.5 + 0.5 * around.max(0.3));
            if dry && sea_c >= s.warm_sea_c - 5.0 {
                put(&mut col, era, dt, Rock::RedBeds, 0.6 * m);
                if let Some(i) = put(&mut col, era, dt, Rock::Evaporite, 0.4 * m) {
                    col[i].l.enrich(Rich::Salt, 255.0 * smooth(100.0, 500.0, 0.4 * m * dt));
                }
            } else if clim.wet_tropical() {
                put(&mut col, era, dt, Rock::Sandstone, 0.5 * m);
                if let Some(i) = put(&mut col, era, dt, Rock::Shale, 0.5 * m) {
                    col[i].organic = 1.0;
                }
            } else {
                put(&mut col, era, dt, Rock::Sandstone, 0.6 * m);
                put(&mut col, era, dt, Rock::Shale, 0.4 * m);
            }
        } else if foreland > 0.0 && g.kind == Kind::Continent {
            let m = s.foreland_m * foreland;
            if h > 0.0 && r.climate.wet_tropical() && n_swamp > 0.3 {
                if let Some(i) = put(&mut col, era, dt, Rock::CoalMeasures, m) {
                    col[i].l.enrich(Rich::Coal, 255.0 * s.coal.min(1.5) * (0.5 + 0.5 * n_place));
                    if n_ore > 0.65 {
                        col[i].l.enrich(Rich::Iron, 120.0 * s.riches.min(1.5) * smooth(0.65, 0.9, n_ore));
                    }
                }
            } else {
                if h <= 0.0 && sea_c >= s.warm_sea_c {
                    if let Some(i) = put(&mut col, era, dt, Rock::Shale, 0.4 * m) {
                        col[i].organic = 1.0;
                    }
                } else {
                    put(&mut col, era, dt, Rock::Shale, 0.4 * m);
                }
                put(&mut col, era, dt, if r.climate.group() == Some(Group::B) { Rock::RedBeds } else { Rock::Sandstone }, 0.6 * m);
            }
        } else if h <= -600.0 {
            if floats {
                if let Some(i) = put(&mut col, era, dt, Rock::Shale, s.basin_m) {
                    if around >= s.shut_in && sea_c >= s.warm_sea_c {
                        col[i].organic = 0.5;
                    }
                }
            } else if sea_c >= s.warm_sea_c - 4.0 && h > -4500.0 {
                put(&mut col, era, dt, Rock::Chalk, s.pelagic_m);
            } else {
                put(&mut col, era, dt, Rock::Shale, s.pelagic_m);
            }
        } else if h <= 0.0 {
            // a shelf, or the shallows of an arc or a hotspot's chain
            let m = s.shelf_m * if floats { 1.0 } else { 0.4 };
            let warm = sea_c >= s.warm_sea_c;
            let shut = around >= s.shut_in;
            if warm && shut && dry {
                put(&mut col, era, dt, Rock::Limestone, 0.6 * m);
                if let Some(i) = put(&mut col, era, dt, Rock::Evaporite, 0.4 * m) {
                    col[i].l.enrich(Rich::Salt, 255.0 * smooth(0.0, 0.3, around - s.shut_in));
                }
            } else if warm && around >= s.muddy {
                // a warm sea with rivers' mud in it: black shale where it was
                // shut in, a little less rich where it was open
                if let Some(i) = put(&mut col, era, dt, Rock::Shale, m) {
                    col[i].organic = if shut { 1.0 } else { 0.5 };
                    if n_ore > 0.75 {
                        col[i].l.enrich(Rich::Iron, 180.0 * s.riches.min(1.5) * smooth(0.75, 0.95, n_ore));
                    }
                }
            } else if warm {
                let chalk = g.warmth_c[k] as f64 >= s.chalk_c && h < -150.0;
                put(&mut col, era, dt, if chalk { Rock::Chalk } else { Rock::Limestone }, m);
            } else if h > -150.0 {
                put(&mut col, era, dt, Rock::Sandstone, m);
            } else if let Some(i) = put(&mut col, era, dt, Rock::Shale, m) {
                // a cool sea shut in goes stagnant at depth, as the Black Sea has
                if shut {
                    col[i].organic = 0.5;
                }
                if sea_c >= 10.0 && n_ore > 0.8 {
                    col[i].l.enrich(Rich::Iron, 150.0 * s.riches.min(1.5) * smooth(0.8, 0.95, n_ore));
                }
            }
        } else {
            // land: low ground and basins gather; ground standing proud wears
            let h = h * g.land_scale[k] as f64;
            let hollow = g.hollow[k] as f64 * g.land_scale[k] as f64;
            let room = (1.0 - smooth(0.0, s.low_top_m, h)).max(smooth(0.0, s.basin_deep_m, hollow));
            if h > s.wear_above_m && room < 1.0 {
                wear(&mut col, s.wear * (h - s.wear_above_m) * (1.0 - room) * dt);
            }
            let m = s.low_m * room;
            if clim.ice() {
                put(&mut col, era, dt, Rock::Tillite, 60.0 * room.max(0.3));
            } else if (clim.wet_tropical() && n_swamp > 0.35) || (clim.group() == Some(Group::C) && !clim.dry() && n_swamp > 0.7) {
                // a swamp: the wet tropics, and now and then a wet temperate lowland
                let tropic = if clim.wet_tropical() { 1.0 } else { 0.5 };
                if let Some(i) = put(&mut col, era, dt, Rock::CoalMeasures, m) {
                    col[i].l.enrich(Rich::Coal, 255.0 * s.coal.min(1.5) * tropic * room.max(0.3) * (0.45 + 0.55 * n_place));
                    if n_ore > 0.65 {
                        col[i].l.enrich(Rich::Iron, 120.0 * s.riches.min(1.5) * smooth(0.65, 0.9, n_ore));
                    }
                }
            } else if dry {
                put(&mut col, era, dt, Rock::RedBeds, 0.7 * m);
                // an inland basin shut in by land: a salt flat
                if around > 0.9 && h <= 150.0 {
                    if let Some(i) = put(&mut col, era, dt, Rock::Evaporite, 60.0) {
                        col[i].l.enrich(Rich::Salt, 140.0);
                    }
                }
            } else {
                // rivers: sands in the channels, muds where the basin is deepest
                put(&mut col, era, dt, if room > 0.6 { Rock::Shale } else { Rock::Sandstone }, 0.6 * m);
            }
        }
        // how deep each layer lies now
        let mut d = 0.0f32;
        for w in col.iter_mut().rev() {
            w.deepest_m = w.deepest_m.max(d);
            d += w.l.thick_m as f32;
        }
    }
    // today's rivers and coasts leave alluvium on low, wet land
    let last = g.past[e - 1].climate;
    if g.height_m > 0.0 && g.height_m < 150.0 && last.group() != Some(Group::B) && !last.ice() {
        col.push(work(Layer::new(Rock::Alluvium, e as u8, 20.0)));
    }
    oil(&mut col, s);
    compact(col, s)
}

/// Oil and gas: black shale that has been buried 1.5 to 4 km gives oil, 4 to
/// 6.5 km gas (the window of a crust a little warmer than the average); it rises into the first sandstone, limestone or chalk above it
/// within three layers, if some layer still lies on that one to seal it.
fn oil(col: &mut [Work], s: &Strata) {
    // the oil knob: at 1 a source of either richness, rising through three
    // layers; at less only the richest sources; at more, further up
    let reach = (1.0 + 2.0 * s.oil).round() as usize;
    for i in 0..col.len() {
        if col[i].organic <= 0.0 || (col[i].organic as f64) * s.oil < 0.5 {
            continue;
        }
        let d = col[i].deepest_m as f64;
        let what = if (1500.0..4000.0).contains(&d) {
            Rich::Oil
        } else if (4000.0..6500.0).contains(&d) {
            Rich::Gas
        } else {
            continue;
        };
        let much = 255.0 * s.oil.min(1.5) * col[i].organic as f64 * smooth(50.0, 400.0, col[i].l.thick_m as f64);
        for j in i + 1..(i + 1 + reach).min(col.len()) {
            if matches!(col[j].l.rock, Rock::Sandstone | Rock::Limestone | Rock::Chalk) {
                if j + 1 < col.len() {
                    col[j].l.enrich(what, much);
                }
                break;
            }
        }
    }
}

/// Merges thin layers into a neighbour and like layers together, and keeps at
/// most `MAX_LAYERS`, merging the thinnest first.
fn compact(col: Vec<Work>, s: &Strata) -> Vec<Layer> {
    let mut out: Vec<Layer> = col.into_iter().map(|w| w.l).filter(|l| l.thick_m > 0).collect();
    let join = |a: &Layer, b: &Layer| -> Layer {
        // the thicker gives its rock, era and fold; riches are kept, the larger first
        let (big, small) = if a.thick_m >= b.thick_m { (a, b) } else { (b, a) };
        let mut l = *big;
        l.thick_m = a.thick_m.saturating_add(b.thick_m);
        l.marks = a.marks | b.marks;
        for k in 0..2 {
            if small.rich[k] != Rich::None {
                l.enrich(small.rich[k], small.amount[k] as f64);
            }
        }
        l
    };
    // like layers lying together become one
    let mut k = 1;
    while k < out.len() {
        let (a, b) = (out[k - 1], out[k]);
        if a.rock == b.rock && a.fold == b.fold && a.era == b.era && (b.rich[0] == Rich::None || a.rich[0] == Rich::None || a.rich == b.rich) {
            out[k - 1] = join(&a, &b);
            out.remove(k);
        } else {
            k += 1;
        }
    }
    // thin layers with no riches go into the neighbour below (above, for the lowest)
    let mut k = 1;
    while k < out.len() {
        if (out[k].thick_m as f64) < s.merge_m && out[k].rich[0] == Rich::None && out.len() > 2 {
            let b = out.remove(k);
            let mut below = out[k - 1];
            below.thick_m = below.thick_m.saturating_add(b.thick_m);
            below.marks |= b.marks;
            out[k - 1] = below;
        } else {
            k += 1;
        }
    }
    while out.len() > MAX_LAYERS {
        let k = (1..out.len()).min_by_key(|&k| (out[k].thick_m, k)).unwrap();
        let j = if k + 1 < out.len() && out[k + 1].thick_m < out[k - 1].thick_m { k + 1 } else { k - 1 };
        let (lo, hi) = (k.min(j), k.max(j));
        let m = join(&out[lo], &out[hi]);
        out[lo] = m;
        out.remove(hi);
    }
    out
}

/// Every cell's column, and the rough stripping.
#[derive(Clone, Debug, Default)]
pub struct Columns {
    /// Cell c's layers, from the basement up, are `layers[start[c]..start[c + 1]]`.
    pub start: Vec<u32>,
    pub layers: Vec<Layer>,
    /// The rough stripping, m: what high and old ground and young belts would
    /// have lost to wear, until stage 4 wears the land itself.
    pub strip_m: Vec<f32>,
}

impl Columns {
    pub fn of(&self, c: usize) -> &[Layer] {
        &self.layers[self.start[c] as usize..self.start[c + 1] as usize]
    }

    /// The column's thickness as laid, m.
    pub fn total_m(&self, c: usize) -> f64 {
        self.of(c).iter().map(|l| l.thick_m as f64).sum()
    }

    /// The layers with their tops and bottoms in m below today's surface
    /// after the rough stripping, the top layer first; layers stripped away
    /// are left out.
    pub fn below_surface(&self, c: usize) -> impl Iterator<Item = (f64, f64, &Layer)> {
        let strip = self.strip_m.get(c).copied().unwrap_or(0.0) as f64;
        let mut d = -strip;
        self.of(c).iter().rev().filter_map(move |l| {
            let top = d;
            d += l.thick_m as f64;
            if d <= 0.0 { None } else { Some((top.max(0.0), d, l)) }
        })
    }

    /// The layer at the surface after the rough stripping.
    pub fn surface(&self, c: usize) -> Option<&Layer> {
        self.below_surface(c).next().map(|v| v.2)
    }

    /// The most of a rich in any layer that reaches within `depth_m` of the
    /// surface after the rough stripping.
    pub fn within(&self, c: usize, r: Rich, depth_m: f64) -> u8 {
        self.below_surface(c).take_while(|v| v.0 < depth_m).map(|v| v.2.holds(r)).max().unwrap_or(0)
    }

    /// Whether a cell has this rich near enough to be won: within `NEAR_M`
    /// of the surface, or oil and gas (either counts for both) within
    /// `DRILL_M`, as a well of the early 1900s reached.
    pub fn near(&self, c: usize, r: Rich) -> bool {
        if matches!(r, Rich::Oil | Rich::Gas) {
            self.within(c, Rich::Oil, DRILL_M) > 0 || self.within(c, Rich::Gas, DRILL_M) > 0
        } else {
            self.within(c, r, NEAR_M) > 0
        }
    }

    /// The number of layers in a column.
    pub fn count(&self, c: usize) -> usize {
        (self.start[c + 1] - self.start[c]) as usize
    }

    pub fn eat(&self, eat: &mut impl FnMut(&[u8])) {
        for &s in &self.start {
            eat(&s.to_le_bytes());
        }
        for l in &self.layers {
            eat(&l.thick_m.to_le_bytes());
            eat(&[l.rock as u8, l.era, l.fold as u8, l.marks, l.rich[0] as u8, l.rich[1] as u8, l.amount[0], l.amount[1]]);
        }
        for &v in &self.strip_m {
            eat(&v.to_bits().to_le_bytes());
        }
    }
}

/// The rough stripping of one cell, m: ground standing proud loses a fifth of
/// its height, 0.3 more of its height over `wear_above_m` and, if it has stood
/// that high through many eras, 40 m more for each; a belt of the last three eras loses its cover
/// down to the first schist, marble, quartzite, granite or basement (up to
/// 2.5 km). Lowland and basins (`hollow`, m below the mean round them) keep
/// their young sediment.
pub fn strip(col: &[Layer], past: &[Era], height_m: f32, hollow: f32, land_scale: &[f32], s: &Strata) -> f32 {
    if height_m <= 0.0 || col.is_empty() {
        return 0.0;
    }
    let e = past.len();
    let h = height_m as f64 * land_scale[e - 1] as f64;
    let high_eras = past.iter().zip(land_scale).filter(|(r, f)| r.what != What::Unmade && r.height_hm as f64 * 100.0 * **f as f64 > s.wear_above_m).count() as f64;
    let proud = 1.0 - smooth(0.0, s.basin_deep_m, hollow as f64 * land_scale[e - 1] as f64);
    let over = (h - s.wear_above_m).max(0.0);
    let mut d = s.strip * proud * (0.2 * h + 0.3 * over + if over > 0.0 { 40.0 * high_eras } else { 0.0 });
    let belt = past[e.saturating_sub(3)..].iter().any(|r| r.what == What::Collision && r.gain_qkm as f64 / 4.0 >= s.slate_km);
    if belt && s.strip > 0.0 {
        let mut top = 0.0;
        for l in col.iter().rev() {
            if matches!(l.rock.class(), Class::Metamorphic | Class::Intrusive | Class::Basement) {
                break;
            }
            top += l.thick_m as f64;
        }
        d = d.max(top.min(2500.0 * s.strip));
    }
    // never through the column's foot
    let total: f64 = col.iter().map(|l| l.thick_m as f64).sum();
    d.min(total - 500.0).max(0.0) as f32
}

/// Every cell's column. `past` holds `eras` records a cell; `origin` is where
/// each cell's crust was made, for the noise.
#[allow(clippy::too_many_arguments)]
pub fn columns(grid: &Grid, past: &[Era], eras: usize, kind: &[Kind], born: &[f32], origin: &[[f32; 3]], height_m: &[f32], warmth_c: &[f32], era_myr: f64, seed: u64, s: &Strata) -> Columns {
    columns_deep(grid, past, eras, kind, born, origin, height_m, warmth_c, era_myr, seed, s, &[])
}

/// Every cell's column, with deep time's record of each era's wear and fill
/// (`deep`, `eras` pairs a cell, or empty): with it, no rough stripping, the
/// wear having done it.
#[allow(clippy::too_many_arguments)]
pub fn columns_deep(grid: &Grid, past: &[Era], eras: usize, kind: &[Kind], born: &[f32], origin: &[[f32; 3]], height_m: &[f32], warmth_c: &[f32], era_myr: f64, seed: u64, s: &Strata, deep: &[[u16; 2]]) -> Columns {
    let n = grid.cells();
    let rk = grid.radius_km;
    // each era's neighbourhood: the share of land round a cell, and the crust
    // collisions near it added; read from today's neighbours' records, since
    // crust that lies together today mostly lay together then
    let mut around: Vec<Vec<f32>> = Vec::with_capacity(eras);
    let mut belt: Vec<Vec<f32>> = Vec::with_capacity(eras);
    let mut hollow: Vec<Vec<f32>> = Vec::with_capacity(eras);
    for k in 0..eras {
        let land: Vec<f32> = (0..n).into_par_iter().map(|c| { let r = past[c * eras + k]; if r.what != What::Unmade && r.height_hm > 0 { 1.0 } else { 0.0 } }).collect();
        around.push(crate::plates::blur(grid, &land, 60.0));
        let coll: Vec<f32> = (0..n).into_par_iter().map(|c| { let r = past[c * eras + k]; if r.what == What::Collision { r.gain_qkm as f32 / 4.0 } else { 0.0 } }).collect();
        belt.push(crate::plates::blur(grid, &coll, 100.0));
        let hk: Vec<f32> = (0..n).into_par_iter().map(|c| { let r = past[c * eras + k]; if r.what == What::Unmade { -4000.0 } else { r.height_hm as f32 * 100.0 } }).collect();
        let mean = crate::plates::blur(grid, &hk, 120.0);
        hollow.push((0..n).into_par_iter().map(|c| mean[c] - hk[c]).collect());
    }
    // each era's median land height, against Earth's
    let scale: Vec<f32> = (0..eras)
        .map(|k| {
            let mut hs: Vec<(f32, f64)> = (0..n).filter_map(|c| { let r = past[c * eras + k]; (r.what != What::Unmade && r.height_hm > 0).then(|| (r.height_hm as f32 * 100.0, grid.area_km2(c))) }).collect();
            hs.sort_by(|a, b| a.0.total_cmp(&b.0));
            let half = hs.iter().map(|v| v.1).sum::<f64>() / 2.0;
            let mut got = 0.0;
            let median = hs.iter().find(|v| { got += v.1; got >= half }).map_or(EARTH_LAND_M, |v| v.0 as f64);
            (EARTH_LAND_M / median.max(100.0)).clamp(0.25, 2.0) as f32
        })
        .collect();
    let seeds: Vec<u64> = (0..eras as u64).map(|k| seed ^ 0x5EED_0F_0C4B ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15)).collect();
    let cols: Vec<(Vec<Layer>, f32)> = (0..n)
        .into_par_iter()
        .map(|c| {
            let p: V3 = [origin[c][0] as f64, origin[c][1] as f64, origin[c][2] as f64];
            let noise: Vec<[f32; 2]> = seeds
                .iter()
                .map(|&sd| {
                    let a = (0.5 + 0.9 * fbm(p, rk, 35.0, sd, 3, 0.5)).clamp(0.0, 1.0) as f32;
                    let b = (0.5 + 0.9 * fbm(p, rk, 15.0, sd ^ 0xA5A5, 2, 0.5)).clamp(0.0, 1.0) as f32;
                    [a, b]
                })
                .collect();
            let ar: Vec<f32> = (0..eras).map(|k| around[k][c]).collect();
            let be: Vec<f32> = (0..eras).map(|k| belt[k][c]).collect();
            let ho: Vec<f32> = (0..eras).map(|k| hollow[k][c]).collect();
            let rec = &past[c * eras..(c + 1) * eras];
            let g = Ground { past: rec, kind: kind[c], born_myr: born[c], warmth_c, around: &ar, belt_near: &be, hollow: &ho, land_scale: &scale, noise: &noise, height_m: height_m[c], era_myr };
            let dp: &[[u16; 2]] = if deep.is_empty() { &[] } else { &deep[c * eras..(c + 1) * eras] };
            let col = lay_deep(&g, s, dp);
            let st = if deep.is_empty() { strip(&col, rec, height_m[c], ho[eras - 1], &scale, s) } else { 0.0 };
            (col, st)
        })
        .collect();
    let mut out = Columns { start: Vec::with_capacity(n + 1), layers: Vec::new(), strip_m: Vec::with_capacity(n) };
    for (col, st) in cols {
        out.start.push(out.layers.len() as u32);
        out.layers.extend_from_slice(&col);
        out.strip_m.push(st);
    }
    out.start.push(out.layers.len() as u32);
    out
}
