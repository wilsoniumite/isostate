//! The ground of a region, and the one book that says who holds each piece of it
//! (design pages 8 and 14, "What has to be one thing").
//!
//! Knows: height, rock, water, sky and ore at every spot; the pieces the land is
//! reckoned in; every outline with walls, rails or a hole; every street and its houses.
//! Does not know: what anything costs in coin, or why anybody wants a place.
//! Promises: no two sites overlap, but that ways cross each other and come up to gates.
//! The shares of a tract add up to its area. Earth moved stays moved. Every change goes
//! through [`Land::act`].
//!
//! # How the land is divided
//!
//! A [`Tract`] is a piece of about a square kilometre, cut along streams, ridges and
//! changes of rock and soil, so that everything in it is much alike and no straight
//! edge shows. Fields, woods and gardens are reckoned by how much of a tract they take.
//!
//! **The net gets denser where people crowd it** (Stella, 22 Dec 2026). When a works, a
//! street or a railway makes one half of a tract unlike the other, the tract is split
//! along that line. A tract never moves and never joins again: its children fill it
//! exactly and remember it, so a history from before the split can still be read, and
//! two histories of one region can be laid side by side.
//!
//! What has walls, rails or a hole is a [`Site`]: an exact outline with a gate. Sites
//! are points of their own on the net of ways, so a railway can end at a works.
//!
//! When and why a tract is split is written at the top of `split.rs`. Whoever minds a
//! piece of land asks [`Land::split_wanted`] on that tract's day. Nobody is asked to do
//! it here: a land splits nothing by itself.
//!
//! # What is exact
//!
//! Outlines are whole centimetres, and neighbours have the very same corners along the
//! border they share. So two tracts never overlap and never leave a gap, a child's
//! outline and its brother's add up to their parent's to the square centimetre, and
//! `Tract::area_m2` and every share of it are whole square metres that add up.
//!
//! # Reading a land back
//!
//! The surface, the first day's outlines and the rivers never change, and they are nearly
//! all there is: some hundreds of millions of bytes, against a few million for who holds
//! what. So whoever keeps a land every year keeps it whole once, as it was cut, and the
//! years with [`Land::keep_year`] and [`Land::fetch_year`]. A land read back whole has to
//! be woken with [`Land::wake`]: until then nothing can be found by place.

mod act;
mod ask;
mod border;
mod cells;
mod check;
mod cut;
mod drain;
mod finder;
mod fit;
mod power;
mod given;
mod kept;
mod mesh;
pub mod name;
mod pieces;
mod plots;
mod rivers;
mod shapes;
mod sheet;
mod split;
mod work;

pub use cut::LONG_AGO;
pub use fit::{Sky, climate_fit, rain_fit, steep_fit, warm_fit, wet_fit};
pub use given::GIVENS;
/// Numbers of the ground that others have to reckon with too, so that each is settled once.
pub use given::{
    BATTER, BOATS_DEEP_M, BOATS_WIDE_M, DRAIN_FROM, DRAIN_HOURS, FILL_HOURS, FILL_T_M3, OVER_HOURS_T, PILE_HOURS_M, PILE_T, PILE_T_M,
    SINK_HOURS_M, STREET_DEEP_M, WALL_FROM_M, WALL_HOURS_M2,
};
pub use given::{bed_of, plot_of, PlotOf};
pub use split::{SplitWhy, SplitWish};
pub use work::carry_hours;

use base::geo::Bounds;
use base::*;
use facts::Catalogue;
use planet::{Bed, Layer, Planet, Region};
use serde::{Deserialize, Serialize};

/// Whoever can hold ground, coin, goods or a promise.
#[doc(inline)]
pub use base::Party;
pub use planet::SHOWS_TO_M;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Land {
    pub region: Region,
    pub radius_km: f64,
    /// Never changed after the first day, so every copy of the land shares it.
    pub terrain: std::sync::Arc<Terrain>,
    pub tracts: Table<TractId, Tract>,
    pub sites: Table<SiteId, Site>,
    pub streets: Table<StreetId, Street>,
    pub reaches: Table<ReachId, Reach>,
    pub lakes: Table<LakeId, Pond>,
    /// The ore under the region, with what is left of it.
    pub beds: Table<BedId, Lode>,
    /// What people left lying. The world weighs it and writes it; nobody else does.
    pub heaps: Table<HeapId, Heap>,
    /// What people have cut, filled and flooded, in the order it was done.
    pub shaped: Vec<Shaping>,
    /// For finding things by place. Kept up by every act; built again by [`Land::wake`].
    #[serde(skip)]
    pub(crate) near: cells::Near,
    /// What the rivers and hills are called. Worked out when somebody first asks.
    #[serde(skip)]
    pub(crate) named: std::sync::Arc<std::sync::OnceLock<name::Named>>,
}

/// The surface as the planet left it: a net of points joined into triangles, finer
/// than the planet's own and agreeing with it. Goes on a little beyond the region.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Terrain {
    pub points: Vec<Spot>,
    pub height_m: Vec<f32>,
    pub rock: Vec<RockId>,
    pub cover_m: Vec<f32>,
    pub water: Vec<Wet>,
    /// Goodness of the soil on the first day, and how near the water in the ground is,
    /// both in 255ths.
    pub soil: Vec<u8>,
    pub damp: Vec<u8>,
    /// Corners of each triangle, turning left. They stand in the order of the finder's boxes;
    /// [`Land::wake`] puts them so.
    pub triangles: Vec<[u32; 3]>,
    /// The tract each triangle lies in, as cut on the first day. [`Terrain::NOWHERE`]
    /// beyond the region: look it up with `Table::get`.
    pub tract: Vec<TractId>,
    /// The rock deeper down, on a wider net of its own.
    pub strata: Strata,
    pub outer: Option<Bounds>,
    /// For finding a triangle quickly. Built after reading; not kept.
    #[serde(skip)]
    pub finder: Finder,
}

impl Terrain {
    /// Does ice lie on this point all year? The planet leaves nothing under a glacier, neither loose ground nor
    /// soil nor water in it (`planet`, `soil`), and nowhere else is dry land without all three.
    pub fn under_ice(&self, v: usize) -> bool { self.water[v] == Wet::Dry && self.cover_m[v] <= 0.0 && self.soil[v] == 0 && self.damp[v] == 0 }
}

/// Whatever the terrain needs to find a triangle under a spot. Its insides are nobody
/// else's business.
///
/// The triangles of a net are kept in the order of the boxes their middles lie in, row
/// by row, so all that has to be remembered is where each box begins.
#[derive(Clone, Debug, Default)]
pub struct Finder {
    pub(crate) lo: Spot,
    pub(crate) wide: usize,
    pub(crate) tall: usize,
    pub(crate) step_cm: i32,
    pub(crate) starts: Vec<u32>,
    /// How many boxes away from a spot the middle of its triangle can lie.
    pub(crate) reach: i64,
}

/// Columns of rock under the region, from the planet's older and wider net.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Strata {
    pub points: Vec<Spot>,
    /// The layers under each point, from the surface down.
    pub layers: Vec<Vec<Layer>>,
    pub triangles: Vec<[u32; 3]>,
    #[serde(skip)]
    pub finder: Finder,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Wet { #[default] Dry, Sea, Lake(LakeId), River(ReachId) }

/// One piece of land.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tract {
    pub key: Key,
    pub edge: Ring,
    pub area_m2: i64,
    pub middle: Spot,
    /// Whoever lies next to it, how long the shared border is, and what it takes to
    /// cross. When a neighbour splits, its children stand here instead.
    pub beside: Vec<Beside>,
    pub rock: RockId,
    /// Goodness of the ground on the first day, 0 to 1.
    pub soil: f32,
    /// Rise over run, the usual of it, and height of its middle.
    pub slope: f32,
    pub height_m: f32,
    pub wet: f32,
    pub warmth_c: [f32; 12],
    pub rain_mm: [f32; 12],
    /// The river that runs past it, if one does.
    pub river: Option<ReachId>,
    pub by_sea: bool,
    pub old_land: u8,
    /// Who holds how much of it, for what. Adds up to `area_m2`.
    pub held: Vec<Holding>,
    /// Farmhouses and cabins that stand among its fields and in no street. They go with the ground:
    /// their owner is whoever holds the fields, and the ground they stand on is counted with those.
    pub homes: Vec<Houses>,
    /// The piece this was cut from, and the day; and the pieces it was cut into. Only a
    /// tract without children is in use.
    pub from: Option<TractId>,
    pub since: Day,
    pub into: Vec<TractId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beside {
    pub tract: TractId,
    pub border_m: f32,
    /// A stream or river between, by its reach.
    pub over: Option<ReachId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holding {
    pub what: Use,
    pub m2: i64,
    pub holder: Party,
    /// Since when it is used so, whoever has held it. Of what is planted or idle, and grows, it is the mean of its hectares.
    pub since: Day,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Use {
    /// Nobody's yet.
    Wild,
    /// Was used once and is growing over.
    Idle,
    Plough,
    Meadow,
    Pasture,
    /// Vines, olives, fruit, rubber, tea.
    Orchard,
    Wood,
    /// Trees planted in rows to be felled.
    Planted,
    Common,
    /// Streets, houses, gardens, parks.
    Town,
    /// Works, mines, farms' yards: the outlines in `sites`.
    Site,
    Way,
    Water,
}

/// Ground with walls, rails or a hole on it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Site {
    pub key: Key,
    pub holder: Party,
    pub what: SiteUse,
    pub edge: Ring,
    /// Where loads and people go in and out. A node of the ways stands here.
    pub gate: Spot,
    /// The level it was dug and filled to.
    pub level_m: f32,
    pub tract: TractId,
    /// How many square metres it takes of which tract in use. Kept when it is gone, as it
    /// was on its last day.
    pub on: Vec<(TractId, i64)>,
    pub town: Option<TownId>,
    pub since: Day,
    pub gone: Option<Day>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SiteUse {
    Works, Mine,
    /// An open hole, which grows.
    Pit,
    Tip, Public(BuildId), Farm, Station, Harbour, Park, Reservoir,
    Way(LinkId),
}

/// A street and the houses along it, counted by kind and year. The picture decides
/// where in the street each one stands.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Street {
    pub key: Key,
    pub town: TownId,
    pub line: Line,
    pub plan: StreetPlan,
    /// Metres from the middle of its paving to the walls on either side, and from there to the
    /// far end of the plots. This is all the ground that the street and its houses have:
    /// nobody else may stake out a yard on it, and no house of it stands beyond.
    pub half_m: f32,
    pub deep_m: f32,
    pub laid: Day,
    pub gone: Option<Day>,
    /// Metres of frontage, both sides together, and how much of it is built on.
    pub front_m: f32,
    pub built_m: f32,
    pub houses: Vec<Houses>,
    /// Houses that have fallen, as walls in the grass, until somebody builds there again.
    pub fallen: Vec<Fallen>,
}

/// Years for which one can see where a fallen house stood.
pub fn walls_stand() -> f64 { given::WALLS_STAND.value }

/// Houses of which the walls still stand to a man's height.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fallen { pub build: BuildId, pub material: Option<MaterialId>, pub built: i32, pub storeys: u8, pub count: u32, pub fell: Day }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StreetPlan {
    OldRoad, Lane, Row, Grid, Curve, Close, Quay,
    /// The market place: the old road where it widens until stalls can stand in it.
    Market,
}

impl StreetPlan {
    /// Metres of front that one house takes in such a street. [`Street::built_m`] is
    /// reckoned with it, so whoever asks how many more will fit asks here.
    pub fn front_m(self) -> f32 { given::front_m(self) }
    /// Metres from the middle of such a street to the walls, where nobody says otherwise.
    pub fn half_m(self) -> f32 { given::half_m(self) }
    /// On how many sides houses stand: the other side of a quay is water.
    pub fn sides(self) -> u32 { if self == StreetPlan::Quay { 1 } else { 2 } }
}

impl Street {
    /// The ground of the street with all its plots.
    pub fn ground(&self) -> Ring { self.line.strip(2.0 * (self.half_m + self.deep_m) as f64) }
}

impl Reach {
    /// Metres from the top of one bank to the top of the other. Nobody builds between them,
    /// and the picture fills them with water. The banks of a brook are as wide as the brook;
    /// those of a river that carries boats are nothing beside it.
    pub fn bed_m(&self) -> f32 { given::bed_of(self.wide_m) }
    /// Is it so narrow from bank to bank that a street goes over it without a bridge? It is led under the paving there.
    pub fn is_led_under(&self) -> bool {
        const WIDEST_M: f32 = 9.0;
        self.bed_m() <= WIDEST_M
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Houses {
    pub build: BuildId,
    pub material: Option<MaterialId>,
    pub built: i32,
    pub storeys: u8,
    pub count: u32,
    pub empty: u32,
    /// And so many in which whoever owns them lives himself. Nobody looks for a tenant for those. The
    /// rest, which is neither, is let.
    pub own: u32,
    pub owner: Party,
    /// How far gone they are for want of mending, in thousandths, in the middle of the row:
    /// those that are lived in, and those that stand empty. At nought all is as it was built, and at
    /// a thousand the roof has come down and the house falls.
    pub worn: [u16; 2],
}

/// By what one row of houses is told from another in the same street.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row { pub build: BuildId, pub material: Option<MaterialId>, pub built: i32, pub storeys: u8, pub owner: Party }

impl Houses {
    /// Those that are neither empty nor lived in by whoever owns them.
    pub fn let_out(&self) -> u32 { self.count.saturating_sub(self.empty).saturating_sub(self.own) }
    /// Those in which somebody else than their owner could live.
    pub fn for_others(&self) -> u32 { self.count.saturating_sub(self.own) }
    pub fn row(&self) -> Row { Row { build: self.build, material: self.material, built: self.built, storeys: self.storeys, owner: self.owner } }
    /// Houses of a row are not all alike. The best of those that are lived in, or empty, is less
    /// far gone than the middle of them by so much, and the worst as much further.
    pub const UNLIKE: f64 = 250.0;
    /// What share of those that are lived in (0) or empty (1) is further gone than `past`.
    pub fn past(&self, which: usize, past: f64) -> f64 { ((self.worn[which] as f64 + Self::UNLIKE - past) / (2.0 * Self::UNLIKE)).clamp(0.0, 1.0) }
}

/// A stretch of river between two meetings.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reach {
    pub key: Key,
    pub line: Line,
    pub down: Option<ReachId>,
    pub ends: ReachEnd,
    /// Cubic metres a second in each month of a usual year.
    pub flow: [f32; 12],
    pub wide_m: f32,
    pub deep_m: f32,
    pub fall_m: f32,
    /// The last stretch, where the tide comes in.
    pub tidal: bool,
    pub salt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReachEnd { River, Sea, Lake(LakeId), Sinks, LeavesRegion }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pond {
    pub key: Key,
    pub edge: Ring,
    pub level_m: f32,
    pub salt: bool,
    /// Made by people: the site of its dam.
    pub dam: Option<SiteId>,
    pub since: Day,
}

/// A bed of ore as the region has it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lode {
    pub bed: Bed,
    pub edge: Ring,
    /// Metres above the sea of its top at its middle, which may lie far beyond the border.
    pub level_m: f64,
    /// Tonnes of clean ore that the region had of it before anybody dug here: of a bed that reaches over the border its part of it.
    pub had_t: f64,
    /// Tonnes of clean ore left: rich, ordinary, lean.
    pub left: [Amount; 3],
    /// It is no bed but what lies in a heap that people left.
    pub heap: Option<HeapId>,
}

impl Lode {
    /// A bed of the ground of which so large a share lies in the region. `ground` says how high the land is above its middle.
    pub(crate) fn lying(bed: Bed, edge: Ring, share: f64, region: &Region, radius_km: f64, ground: impl Fn(Spot) -> f64) -> Lode {
        let left = bed.tonnes.map(|t| Amount::from_f64(t.max(0.0) * share));
        let level_m = ground(ask::middle_of(&bed, &edge, region, radius_km)) - bed.top_m as f64;
        Lode { level_m, had_t: left.iter().map(|a| a.to_f64()).sum(), left, bed, edge, heap: None }
    }
    /// What whoever digs takes next, the richest part that is left, and the share of clean ore in all the rock that he breaks for it.
    pub fn next(&self) -> Option<(usize, f64)> {
        // The last tonne of a bed is nobody's, and of a heap the last ounce is.
        let least = if self.heap.is_some() { 0.0 } else { 1.0 };
        let part = (0..3).find(|c| self.left[*c].to_f64() > least && self.bed.grade[*c] > 0.0)?;
        Some((part, self.rock(part)))
    }
    /// The share of clean ore in all the rock that is broken for one of its three parts.
    pub fn rock(&self, part: usize) -> f64 { facts::load::broken(self.bed.grade[part] as f64, self.bed.thick_m as f64, self.bed.origin) }
    /// Metres from where a mine that reaches so far begins in this bed down to where it has all of it: down the bed as far as the workings go, and
    /// through its thickness.
    pub fn span_m(&self, reach_m: f64) -> f64 {
        let across = maths::sqrt(self.edge.area_m2().max(1.0) / maths::PI).min(reach_m) / 1000.0;
        self.bed.thick_m.max(0.0) as f64 + self.bed.dips_m_km.abs() as f64 * across
    }
    /// How far down it has been dug, on the mean of the bed. What lay above that is gone, and a heap is no deeper for having been dug.
    pub fn dug_to_m(&self, reach_m: f64) -> f64 {
        if self.heap.is_some() { return 0.0; }
        let gone = 1.0 - self.left.iter().map(|a| a.to_f64()).sum::<f64>() / self.had_t.max(1e-9);
        // Most beds nobody has touched, and every town asks all of its own each night.
        if gone < 1e-9 { 0.0 } else { self.span_m(reach_m) * gone.min(1.0) }
    }
}

/// What was left by people, and lies somewhere: a ruin, a town's rubbish, the tip of a works, the bank of a mine.
/// Kept by what it is made of and not by what it was; only what still hangs whole in its walls has its name.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Heap {
    pub key: Key,
    pub place: HeapPlace,
    pub at: Spot,
    pub town: Option<TownId>,
    pub owner: Party,
    pub since: Day,
    /// Tonnes of each stuff.
    pub stuffs: Vec<f64>,
    /// Measures of goods that could be taken out as they are.
    pub whole: Vec<(GoodId, f64)>,
}

/// One heap for each of these, so that they can be found again and stay few.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HeapPlace {
    /// Outside its last houses, with the rubble of those that came down.
    Town(TownId),
    /// Behind a works.
    Works(WorksId),
    /// Barren rock and washings beside the holes in a bed.
    Bank(BedId),
    /// What was given up half built, or stood on a site and fell.
    Ruin(ProjectId),
    Site(SiteId),
}

/// A good and how sound it was when it came down: the share of its life that it had not yet lived.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Down { pub good: GoodId, pub measures: f64, pub sound: f32 }

impl Heap {
    /// What one of these goods weighs has to be said by whoever knows the facts.
    pub fn tonnes(&self, weighs: &dyn Fn(GoodId) -> f64) -> f64 { self.stuffs.iter().sum::<f64>() + self.whole.iter().map(|(g, n)| weighs(*g) * n).sum::<f64>() }
    pub fn whole_of(&self, good: GoodId) -> f64 { self.whole.iter().find(|w| w.0 == good).map_or(0.0, |w| w.1) }
}

/// Ground moved by people.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shaping {
    pub day: Day,
    pub edge: Ring,
    /// Made level at this height, or raised and lowered by so much.
    pub to: Shape,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape { Level(f32), Raise(f32), Smooth }

// ---------------------------------------------------------------- asking

/// What a spot is like now.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Under {
    pub tract: TractId,
    pub height_m: f32,
    /// Rise over run, and the direction it falls in.
    pub slope: f32,
    pub falls_to: f32,
    pub rock: RockId,
    pub cover_m: f32,
    pub wet: Wet,
}

/// What it takes to make ground ready for something: amounts, no prices. `cost` turns
/// it into a bill.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GroundWork {
    /// Cubic metres cut, by rock, and filled; the mean metres each is carried.
    pub cut_m3: Vec<(RockId, f64)>,
    pub fill_m3: f64,
    pub carried_m: f64,
    /// Tonnes brought in, or taken to a tip, when cut and fill do not meet.
    pub over_t: f64,
    /// Metres of pile, of retaining wall (by its height) and square metres drained. A wall
    /// is (metres high, metres long).
    pub piles_m: f64,
    pub walls_m: Vec<(f64, f64)>,
    pub drained_m2: f64,
    pub level_m: f32,
    /// Who stands there now and has to be bought out.
    pub clears: Vec<Clears>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Clears {
    Field { tract: TractId, what: Use, m2: i64, holder: Party },
    Houses { street: StreetId, count: u32 },
    Site(SiteId),
}

/// A plot somebody might take.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plot {
    pub edge: Ring,
    pub gate: Spot,
    pub tract: TractId,
    pub work: GroundWork,
    /// Metres to the nearest water that carries boats, and to any river.
    pub to_boats_m: Option<f64>,
    pub to_river_m: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct PlotWant {
    pub floor_m2: f64,
    pub yard_m2: f64,
    pub steepest: f64,
    pub weighs_t_m2: f64,
    pub on_water: Option<Waterside>,
    /// Must lie over this lode.
    pub over: Option<BedId>,
    /// Metres round the starting spot to look in.
    pub within_m: f64,
}

/// What water a plot has to lie on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Waterside {
    /// Water on which boats go: a river, a lake or the sea.
    Any,
    /// One of these stretches of river, for whoever has wheels to turn. He knows which of them have power enough.
    Rivers(Vec<ReachId>),
}

impl Land {
    /// Cuts a region out of a planet: lays it flat, makes the net finer, follows the
    /// streams and ridges and parts it into tracts. Nobody lives there yet; every tract
    /// is `Wild` or `Water`.
    pub fn cut(planet: &Planet, region: &Region, all: &Catalogue) -> Land { cut::cut(planet, region, all) }
    /// Builds again what was not kept. Call after reading a kept land.
    pub fn wake(&mut self) { cells::wake(self) }
    /// What has changed since the land was cut. `first` is the land as [`Land::cut`] gave
    /// it, kept by whoever keeps the game.
    pub fn keep_year(&self, first: &Land) -> Vec<u8> { kept::keep(self, first) }
    /// The land of a year, from the land as it was cut and what was kept. Awake.
    pub fn fetch_year(first: &Land, bytes: &[u8]) -> Result<Land, base::keep::Unreadable> { kept::fetch(first, bytes) }

    /// What the rivers, hills, bays and woods are called, and the region itself. The first
    /// question takes a second or less, and every later one nothing: it is the same for every
    /// year and every copy of a land.
    pub fn names(&self) -> &name::Named { self.named.get_or_init(|| name::all(self)) }

    pub fn under(&self, at: Spot) -> Option<Under> { ask::under(self, at) }
    /// Only whether it is dry, and what water lies there if it is not: a quarter of the trouble,
    /// for whoever asks of every few metres of a line. None beyond the region.
    pub fn wet(&self, at: Spot) -> Option<Wet> { ask::wet(self, at) }
    /// The surface with all shaping done, for the picture and the ways alike. The sea's
    /// level where the land is not known.
    pub fn height(&self, at: Spot) -> f32 { ask::height(self, at) as f32 }
    /// The tract in use at a spot.
    pub fn tract_at(&self, at: Spot) -> Option<TractId> { ask::tract_at(self, at) }
    /// The same for whoever knows in which tract the spot once lay. A tract is only ever cut into smaller ones, so it lies in one of those that came of it.
    pub fn tract_within(&self, tract: TractId, at: Spot) -> TractId { ask::youngest(self, tract, at) }
    /// The tracts in use that touch a box or an outline.
    pub fn tracts_in(&self, edge: &Ring) -> Vec<TractId> { ask::tracts_in(self, edge) }
    /// The pieces in use that a piece of land has come to, in the order of their ids: itself, as long as nobody has cut it.
    pub fn pieces(&self, tract: TractId) -> Vec<TractId> { let mut out = Vec::new(); ask::in_use_of(self, tract, &mut out); out.sort_unstable(); out }
    /// And the largest of them, for whoever can have only one.
    pub fn largest_piece(&self, tract: TractId) -> Option<TractId> { self.pieces(tract).into_iter().max_by_key(|t| self.tracts[*t].area_m2) }
    /// All tracts in use, in the order of their ids.
    pub fn in_use(&self) -> impl Iterator<Item = (TractId, &Tract)> + '_ {
        self.tracts.iter().filter(|(_, t)| t.into.is_empty())
    }
    /// Each land of the region by the first of its tracts: all to which one can walk from there, over rivers too. None for water.
    pub fn lands(&self) -> Vec<Option<TractId>> { ask::lands(self) }
    /// The same for the large ones. None for the islands as well, each of them no more than a twentieth of all the land: they
    /// belong to whatever coast they lie off.
    pub fn large_lands(&self) -> Vec<Option<TractId>> { ask::large_lands(self) }
    /// The tract or the forebear of it that was in use on a day.
    pub fn as_of(&self, tract: TractId, day: Day) -> TractId { ask::as_of(self, tract, day) }
    /// The rock under a spot from the surface down. Between two known columns the layers
    /// swell, thin and pinch out evenly.
    pub fn layers(&self, at: Spot) -> Vec<Layer> { ask::layers(self, at) }
    /// Sites standing on a day whose outlines meet a box.
    pub fn sites_in(&self, around: &Bounds, day: Day) -> Vec<SiteId> { ask::sites_in(self, around, day) }
    /// Streets there on a day that come through a box.
    pub fn streets_in(&self, around: &Bounds, day: Day) -> Vec<StreetId> { ask::streets_in(self, around, day) }
    /// Every street in which somebody may have houses, without going through all of them. Whoever
    /// had some once may still be on the list, so look at the houses.
    pub fn houses_of(&self, who: Party) -> Vec<StreetId> { cells::Near::all_of(&self.near.houses, who) }
    /// Metres from the surface down to the top of a bed at a spot.
    pub fn lode_top_m(&self, bed: BedId, at: Spot) -> Option<f64> { ask::lode_top_m(self, bed, at) }
    /// The nearest water that carries a barge: river, lake or sea, and metres to it.
    pub fn boats_from(&self, at: Spot) -> Option<(Wet, f64)> { ask::boats_within(self, at, f64::INFINITY) }
    /// The same, or None where it lies farther than so many metres. Far from any water this is
    /// much the shorter question.
    pub fn boats_within(&self, at: Spot, most_m: f64) -> Option<(Wet, f64)> { ask::boats_within(self, at, most_m) }
    /// The nearest river of any size, and metres to it.
    pub fn river_from(&self, at: Spot) -> Option<(ReachId, f64)> { ask::river_from(self, at) }
    /// The river to whose bank a yard comes down, as one does that was sought there.
    pub fn river_along(&self, edge: &Ring) -> Option<ReachId> { plots::river_along(self, edge, |_| true) }

    /// An outline that stops at the water, for whoever puts a fence round a spot within it. None if that spot lies in water itself.
    pub fn up_to_the_water(&self, from: Spot, edge: &Ring) -> Option<Ring> { ask::up_to_the_water(self, from, edge) }
    /// The same outline moved outward until it holds so many square metres, as far as the water lets it. None where it gains nothing by that.
    pub fn widened(&self, edge: &Ring, m2: f64) -> Option<Ring> { ask::widened(self, edge, m2) }

    /// What it would take to make this outline ready, at the best level.
    pub fn ground_work(&self, edge: &Ring, weighs_t_m2: f64, all: &Catalogue) -> GroundWork {
        work::ground_work(self, edge, weighs_t_m2, all)
    }
    /// Only who would have to go from it, as [`GroundWork::clears`] tells it.
    pub fn clears(&self, edge: &Ring) -> Vec<Clears> { work::only_clears(self, edge) }
    /// Only whose fields it would take.
    pub fn fields_under(&self, edge: &Ring) -> Vec<Clears> { work::only_fields(self, edge) }
    /// The likeliest plots round a spot, the easiest ground first. A handful, not all.
    pub fn plots(&self, near: Spot, want: &PlotWant, all: &Catalogue, chance: Chance) -> Vec<Plot> {
        plots::plots(self, near, want, all, chance)
    }

    /// Has one half of a tract become unlike the other, and along which line? Cheap where
    /// nothing is built, dear at the edge of a town. Whoever minds the land asks this of
    /// each tract once in some years, each on a day of its own, and puts a
    /// [`GroundAct::Split`] along the line on the tray.
    pub fn split_wanted(&self, tract: TractId) -> Option<SplitWish> { split::wanted(self, tract) }

    /// The only door through which the ground changes hands or shape. What names a tract
    /// that was split earlier the same day is done to its children.
    pub fn act(&mut self, act: GroundAct, day: Day) -> Result<GroundDone, Refused> { act::act(self, act, day) }
    /// Do the shares add up, and does nothing overlap?
    pub fn check(&self) -> Vec<String> { check::check(self) }
}

impl Tract {
    /// How much of it is held for a use, by anybody.
    pub fn m2_of(&self, what: Use) -> i64 { self.held.iter().filter(|h| h.what == what).map(|h| h.m2).sum() }
    /// How much of it is farmed: ploughed, mown, grazed, planted with fruit.
    pub fn farmed_m2(&self) -> i64 { self.held.iter().filter(|h| matches!(h.what, Use::Plough | Use::Meadow | Use::Pasture | Use::Orchard | Use::Common)).map(|h| h.m2).sum() }
    /// Sea or lake, whatever quay, yard or road has taken a corner of it. A dry piece never has so much water in it, however wide the river
    /// that runs past.
    pub fn is_water(&self) -> bool { self.m2_of(Use::Water) > Tract::most_river(self.area_m2) }
    /// As much of a dry piece as a river on its border can have.
    pub(crate) fn most_river(area_m2: i64) -> i64 { area_m2 * 9 / 10 }
}

/// Something done to the ground.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum GroundAct {
    /// So much of a tract goes from one use and holder to another.
    Turn { tract: TractId, from: (Use, Party), to: (Use, Party), m2: i64 },
    /// Stakes out an outline. Refused where another site stands. A way may come up to a
    /// gate, and may cross another way or lie on its bed: the ground they share is counted
    /// for whichever was there first, and passes to the other when that one leaves.
    Take { holder: Party, what: SiteUse, edge: Ring, gate: Spot, level_m: f32, town: Option<TownId> },
    /// A site gets a new holder, or a new outline round the old one.
    Hand { site: SiteId, to: Party },
    Grow { site: SiteId, edge: Ring },
    /// Everything somebody held passes to somebody else: tracts, sites and houses.
    PassOn { from: Party, to: Party },
    /// Walls down, ground given back.
    Leave { site: SiteId, to: (Use, Party) },
    /// Cuts a tract along a line because its halves have become unlike.
    Split { tract: TractId, along: Line },
    /// Half its width and the depth of its plots as in [`Street`].
    LayStreet { town: TownId, line: Line, plan: StreetPlan, half_m: f32, deep_m: f32 },
    House { street: StreetId, houses: Houses },
    /// So many houses of a row are pulled down, the empty ones first.
    Unhouse { street: StreetId, row: Row, count: u32 },
    /// The houses of a row are further gone by so many thousandths, those that are lived in and
    /// those that stand empty; or less far, where somebody has mended them.
    Wear { street: StreetId, row: Row, by: [i32; 2] },
    /// The worst of the empty ones fall down, and their walls are left in the grass.
    Fall { street: StreetId, row: Row, count: u32 },
    /// How many houses of a row stand empty.
    Empty { street: StreetId, row: Row, empty: u32 },
    /// In how many houses of a row its owner lives himself.
    LivesIn { street: StreetId, row: Row, own: u32 },
    /// Something becomes of the farmhouses and cabins on a tract.
    OnFarm { tract: TractId, what: OnFarm },
    EndStreet { street: StreetId },
    /// So many houses of a row in which their owner lives himself become those of somebody else who lives there from
    /// now on: an heir, or those of a group who go another way and keep their roof.
    HomesPass { street: StreetId, row: Row, count: u32, to: Party },
    /// So many houses of a row get another owner, and with them their share of those that stand empty. As many as
    /// there are in it, if that is fewer. Those in which whoever had them lives himself go last.
    HandHouses { street: StreetId, row: Row, count: u32, to: Party },
    /// A street comes under another town, with everything along it: its houses, and the sites
    /// whose gate stands there.
    StreetTo { street: StreetId, town: TownId },
    Shape { edge: Ring, to: Shape },
    /// Ore taken out: rich, ordinary, lean.
    Dig { bed: BedId, tonnes: [Amount; 3] },
    /// By the player's hand.
    Lay { bed: Box<Bed>, edge: Ring },
    /// Something was taken down or given up, and all of it stays where it stood. The world puts it on the heap.
    Pile { place: HeapPlace, at: Spot, town: Option<TownId>, owner: Party, goods: Vec<Down> },
    /// Somebody goes on building where such a heap lies, and so large a share of what is left of it goes back into the walls.
    TakeUp { place: HeapPlace, share: f32 },
    Flood { dam: SiteId, edge: Ring, level_m: f32 },
}

/// What becomes of the houses that stand among the fields of a tract ([`Tract::homes`]).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum OnFarm {
    Put(Houses),
    /// Further gone, or mended: those that are lived in and those that stand empty.
    Wear { row: Row, by: [i32; 2] },
    /// The worst of the empty ones fall down.
    Fall { row: Row, count: u32 },
    Empty { row: Row, empty: u32 },
    /// Whoever holds the fields now has the houses on them.
    To(Party),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum GroundDone {
    Done,
    Site(SiteId),
    Street(StreetId),
    Split(Vec<TractId>),
    Lake(LakeId),
    Bed(BedId),
    /// How much was really there to turn or dig, and how many houses to hand over.
    M2(i64),
    Tonnes([Amount; 3]),
    Houses(u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Refused {
    Stands(SiteId),
    NotHeld,
    OutsideRegion,
    UnderWater,
    Gone,
}
