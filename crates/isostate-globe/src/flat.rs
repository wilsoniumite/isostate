//! Stage 5a: the played area handed over. The area of a worn planet
//! (`area::Area`, `wear::Worn`) laid flat onto a regular grid of the core's
//! size and cell size (`Frame::CORE`: `AREA_H` by `AREA_W` cells of 2 km, four nodes of
//! 500 m to a cell's side), as plain data the core can take in: heights and
//! the sea, the core's seven rocks, the riches within a mine's reach, the
//! water's ways and discharge, rivers as lines, lakes with their level and
//! outlet, and each cell's climate. docs/designs/globe.md at the tag v0.6.0, stage 5a, has the
//! table of which plain field becomes which of the core's.
//!
//! The crate depends on no crate of ours, so nothing here names the core's
//! types: every field is a plain number or a plain struct of this file.
//!
//! How each thing is read across:
//!
//! - **Ground and the sea.** Whether a node is sea or lake, and its rock,
//!   cover and ice, are those of the planet's cell its middle lies in
//!   (`Flat::cell`), so that a lake's water and the sea are level. Its dry
//!   ground is the planet's water surface read smoothly between the four
//!   cell middles round it (`Ground::Smooth`, stage 5a3): read from the one
//!   cell, as stages 5a and 5a2 did, the ground stepped in diagonal stripes,
//!   since the planet's cells lie at an angle to the nodes. A river's cell
//!   keeps its own floor. The ground stands at the water's surface wherever
//!   there is no lake, as on the planet.
//! - **The water** is routed again on the flat grid, by a priority flood from
//!   the sea, the closed lakes and basins, and the frame's edge where the
//!   planet's water leaves it; each node's way down is the planet's own where
//!   one of its neighbours lies on the planet's way down from its cell, so the
//!   rivers keep their courses. Before the flood, the planet's ways are cut
//!   in (`Cuts`): from each planet cell a node is read at, down the planet's
//!   chain to the next such cell, the path of nodes near the chain that needs
//!   the shallowest cut is found, and its nodes are read at a lower cell of
//!   the planet under them or cut, by 50 m at the most (`Flat::reread_m`,
//!   `Flat::cut_m`): a planet cell's way down can run corner to corner across
//!   the grid, and without the cut its neighbours dam it. The discharge is the planet's runoff gathered
//!   again down those ways, with what flows in across the frame's edge, so no
//!   water is lost or counted twice.
//! - **Riches** are each node's mean over sixteen points spread across it, each
//!   point taking the planet's cell it lies in, so that every cell of the
//!   planet in the area is read by at least one point and the amount over the
//!   area is kept (a node is 0.25 km², a cell of the planet at 500 m about 0.21).
//! - **Climate** is read at each cell's middle and brought to the cell's mean
//!   ground, as the area search reads it.
//!
//! The area is `AREA_NS_KM` north to south by `AREA_EW_KM` east to west (336
//! by 240 km since 20 December 2026; 240 by 168 before). Stage 5a laid it on
//! the core's map turned a quarter, its north to
//! the frame's left (`Frame::CORE`); since stage 5a2 the hand-over's own frame
//! is the core's map stood on its side, `AREA_W` cells across by `AREA_H` down, so that
//! north is up (`Frame::CORE_GLOBE`, the default). Both are laid the same way
//! (`Flat::north` says which).
//!
//! Stage 5a2 also chose the area on the worn land (`played`), cut the
//! planet's ways in no deeper than 50 m (`Cuts`), and carries the frame's
//! edge as a frontier (`Frontier`): which of its nodes are land, sea or lake,
//! and the water that runs in and out across it.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use rayon::prelude::*;

use crate::m;
use crate::area::{Area, Holds, LOW_M, months_here};
use crate::climate::{Group, Koppen, thornthwaite};
use crate::grid::{V3, angle, cross, dot, from_lat_lon, unit};
use crate::plates::Planet;
use crate::rock::{DRILL_M, NEAR_M, Rich, Rock};
use crate::wear::{NONE, Strat, Wear, Worn, flow_months, shares, water_mm};

const YEAR_S: f64 = 365.25 * 86400.0;

/// The regular grid the area is laid onto: `w` by `h` cells of `cell_m`,
/// each `fine` nodes to a side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub cell_m: f64,
    pub fine: usize,
}

impl Frame {
    /// The core's frame laid landscape (stage 5a): `AREA_H` cells across by
    /// `AREA_W` down, `landform::CELL_M` 2,000 m, `LandParams::fine` 4; the area
    /// is laid on it turned a quarter, its north to the left. Kept for the
    /// tests that draw what stage 5a did.
    pub const CORE: Frame = Frame { w: AREA_H, h: AREA_W, cell_m: 2000.0, fine: 4 };
    /// The hand-over's own (stage 5a2): the core's cells and nodes, `AREA_W`
    /// cells across by `AREA_H` down, so that the area lies on it north up.
    /// The core's W and H are settings; the globe sets them so.
    pub const CORE_GLOBE: Frame = Frame { w: AREA_W, h: AREA_H, cell_m: 2000.0, fine: 4 };

    pub fn nodes_w(&self) -> usize {
        self.w * self.fine
    }
    pub fn nodes_h(&self) -> usize {
        self.h * self.fine
    }
    /// A node's side, m.
    pub fn dx_m(&self) -> f64 {
        self.cell_m / self.fine as f64
    }
    pub fn w_km(&self) -> f64 {
        self.w as f64 * self.cell_m / 1000.0
    }
    pub fn h_km(&self) -> f64 {
        self.h as f64 * self.cell_m / 1000.0
    }
}

/// Where a node's water ends when it goes nowhere (`Flat::rcv` is `NONE`).
pub const END_NONE: u8 = 0;
/// A closed lake, or a closed basin's lowest point (a playa).
pub const END_BASIN: u8 = 1;
/// The frame's edge: the planet's water leaves the area here.
pub const END_EDGE: u8 = 2;

/// What a river runs into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiverEnd {
    Sea,
    /// A lake, by its place in `Flat::lakes`.
    Lake(usize),
    /// A bigger river, by its place in `Flat::rivers`.
    River(usize),
    /// A closed basin's lowest point, where its water dries away (a playa).
    Basin,
    /// Out of the area, across the frame's edge.
    Edge,
}

/// A river's course as a line of node middles from its source down, in cell
/// units (cell (x, y) covers x..x+1 by y..y+1), as the core's `River` has it.
#[derive(Clone, Debug, PartialEq)]
pub struct River {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    /// Mean discharge, m³/s.
    pub q: Vec<f32>,
    /// The water's width and depth, m: the planet's hydraulic geometry
    /// (`Wear::width_a` Q^`width_b`, `depth_c` Q^`depth_f`).
    pub width_m: Vec<f32>,
    pub depth_m: Vec<f32>,
    /// The water's surface, m against the sea: it never rises downstream.
    pub level_m: Vec<f32>,
    pub end: RiverEnd,
}

/// What a node of the frame's edge is: the sea, a lake, or land.
pub const EDGE_SEA: u8 = 0;
pub const EDGE_LAKE: u8 = 1;
pub const EDGE_LAND: u8 = 2;

/// Water crossing the frame's edge.
#[derive(Clone, Debug, PartialEq)]
pub struct Crossing {
    /// The node where it comes in (where the planet's cell it runs into lies,
    /// a node or three in from the edge) or goes out (a node of the edge).
    pub node: u32,
    /// The nearest node of the edge, by its place in `Frontier::nodes`.
    pub edge: u32,
    /// Its mean discharge, m³/s.
    pub q: f32,
    /// Each month's discharge as a share of the mean, January first: the
    /// planet's runoff by months gathered down its drainage (`wear::flow_months`)
    /// to the cells it comes from, or to the cell it leaves by.
    pub year: [f32; 12],
    /// The river line it runs in or out along, if it is one (`Flat::rivers`).
    pub river: Option<usize>,
}

/// The frame's edge, where the played area meets the rest of the planet: a
/// frontier the game does not go past, as von Thünen's isolated state was a
/// plain ringed by wilderness (stage 5a2).
#[derive(Clone, Debug, PartialEq)]
pub struct Frontier {
    /// The nodes of the edge, once each, clockwise from the top-left corner.
    pub nodes: Vec<u32>,
    /// What each is: `EDGE_SEA`, `EDGE_LAKE` or `EDGE_LAND`.
    pub kind: Vec<u8>,
    /// Water that runs in from beyond the edge, by node (the planet's
    /// discharge of the cells outside that drain to cells inside).
    pub inflow: Vec<Crossing>,
    /// Water that runs out across the edge: each node of the edge whose water
    /// leaves the area (`END_EDGE`), with what it carries.
    pub outflow: Vec<Crossing>,
}

impl Frontier {
    /// The share of the edge's length that is land (lakes counted as land).
    pub fn land_share(&self) -> f64 {
        self.kind.iter().filter(|&&k| k != EDGE_SEA).count() as f64 / self.kind.len().max(1) as f64
    }
}

/// A lake on the flat grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Lake {
    /// The planet's lake it is (its place in `Worn::water.lakes`).
    pub globe: u32,
    /// Its water's surface, m, and the planet's.
    pub level_m: f64,
    pub globe_level_m: f64,
    /// The lowest point of its rim on the flat grid, m.
    pub rim_m: f64,
    pub area_km2: f64,
    /// Its deepest, m.
    pub depth_m: f64,
    /// Its middle, cell units.
    pub x: f32,
    pub y: f32,
    /// The node it spills through, or `NONE` for a closed lake and for a lake
    /// whose water leaves across the frame's edge (its node there `END_EDGE`).
    /// Dry land, but the sea or another lake where the planet's dry outlet
    /// fell between the turned grid's nodes.
    pub outlet: u32,
    /// What flows out, m³/s (0 for a closed lake).
    pub outflow: f64,
    /// A closed lake with water in it, as the planet has it.
    pub salt: bool,
}

/// The area laid flat. Node arrays are row-major, `fh` rows of `fw` nodes;
/// node (i, j) has its middle at ((i + 0.5) / fine, (j + 0.5) / fine) in cell
/// units. Cell arrays are row-major, `h` rows of `w`.
#[derive(Clone, Debug)]
pub struct Flat {
    pub frame: Frame,
    pub area: Area,
    /// The area's north as a unit vector on the frame (x across, y down):
    /// (-1, 0) when it is turned, its north to the left.
    pub north: (f64, f64),
    pub fw: usize,
    pub fh: usize,
    /// Node: the planet's cell its middle lies in.
    pub cell: Vec<u32>,
    /// Node: the sea.
    pub sea: Vec<bool>,
    /// Node: the ground, m against the sea (the sea's floor under the sea, a
    /// lake's bed under a lake, the ice's surface on the ice).
    pub ground_m: Vec<f32>,
    /// Node: today's ice, m thick.
    pub ice_m: Vec<f32>,
    /// Node: the loose cover the rivers, the ice and the wind laid, m (the
    /// core's `Relief::sed`: alluvium where more than a metre).
    pub laid_m: Vec<f32>,
    /// Node: the rock at the surface (`Rock as u8`; 255 under the sea), and
    /// as the core's seven (`Rock::core_rock`; 255 under the sea).
    pub rock: Vec<u8>,
    pub core_rock: Vec<u8>,
    /// Node: each of `Rich::ALL` within a mine's reach (`NEAR_M`, oil and gas
    /// `DRILL_M`), 0 to 255 as the column's amounts, the mean over the node.
    pub riches: Vec<[f32; 9]>,
    /// Node: for each of `Rich::ALL`, the depth below the ground to the top
    /// of the first layer holding it within reach, m: the least over the
    /// node's sixteen points that hold any, so where the deposit under the
    /// node begins. Infinite where no point holds any (prospecting's stage 1,
    /// docs/designs/prospecting.md).
    pub top_m: Vec<[f32; 9]>,
    /// Node: for each, the part of `riches` read at points where it shows
    /// (its first layer is the one at the worn rock surface, under `SHOW_M`
    /// of loose cover or less): from 0, where nothing shows, to `riches`,
    /// where every point holding it shows.
    pub shown: Vec<[f32; 9]>,
    /// Node: where its water goes (a node), or `NONE` (the sea, a closed
    /// lake, a basin's lowest point, the frame's edge: `end` says which).
    pub rcv: Vec<u32>,
    pub end: Vec<u8>,
    /// Land nodes, each after the node its water goes to.
    pub order: Vec<u32>,
    /// Node: the water's surface, m (a lake's level in a lake, the ground elsewhere).
    pub surface_m: Vec<f64>,
    /// Node: mean discharge, m³/s, and the area draining through it in the frame, km².
    pub q: Vec<f32>,
    pub area_km2: Vec<f32>,
    /// Node: the lake it lies under (its place in `lakes`), or `NONE`.
    pub lake: Vec<u32>,
    pub lakes: Vec<Lake>,
    pub rivers: Vec<River>,
    /// The least discharge of a river, m³/s (`Wear::river_q`).
    pub river_q: f32,
    /// The frame's edge and the water that crosses it.
    pub frontier: Frontier,
    /// Cell: each month's mean temperature, °C, and rain, mm, at the cell's
    /// mean ground; the runoff, mm (rain less Thornthwaite's evaporation,
    /// where more); the Köppen class.
    pub temp_c: Vec<[f32; 12]>,
    pub rain_mm: Vec<[f32; 12]>,
    pub runoff_mm: Vec<[f32; 12]>,
    pub koppen: Vec<Koppen>,
    /// Cell: the height its months are reckoned at, m: its dry ground's mean
    /// (nought where it has none), above which its ground is colder than
    /// they say by the planet's lapse (`climate.lapse_c_km`).
    pub station_m: Vec<f32>,
    /// What the hand-over changed to make the water line up: dry nodes the
    /// planet's ways cut down (how many cuts, the deepest, m), and dry nodes
    /// raised to the water's surface by the flood (how many, the most, m).
    pub cut: (usize, f64),
    pub raised: (usize, f64),
    /// Node: how far the flood raised it, m (0 off the dry land).
    pub raised_m: Vec<f32>,
    /// Node: how deep the planet's ways cut it, m.
    pub cut_m: Vec<f32>,
    /// Dry nodes on the planet's ways read at another of the planet's cells
    /// under them, lower than the one under their middle (`Cuts::reread`):
    /// how many, and the most one was lowered, m; and each node's, m.
    pub reread: (usize, f64),
    pub reread_m: Vec<f32>,
    /// Dry nodes read at a lake's cell to join the lake's pieces across a
    /// neck the nodes had parted (stage 5a3).
    pub joined: usize,
    /// The planet's cells read by the riches' points, sorted, and each one's
    /// riches (for the checks, `kept`).
    pub globe_cells: Vec<u32>,
    pub globe_riches: Vec<[u8; 9]>,
    /// What each part took, s on the clock.
    pub times: Vec<(String, f64)>,
}

impl Area {
    /// A point of the sphere laid flat: km east and north of the middle (the
    /// inverse of `point`).
    pub fn flat(&self, p: V3) -> (f64, f64) {
        let c = from_lat_lon(self.lat, self.lon);
        let e = unit(cross([0.0, 0.0, 1.0], c));
        let n = cross(c, e);
        let d = angle(c, p) * self.radius_km;
        let (ex, ny) = (dot(p, e), dot(p, n));
        let l = m::hypot(ex, ny);
        if l == 0.0 { (0.0, 0.0) } else { (d * ex / l, d * ny / l) }
    }
}

/// How the frame lies on the area: km on the frame (x across, y down, from
/// the top-left corner) to km east and north of the area's middle, and back.
#[derive(Clone, Copy, Debug)]
struct Lay {
    turned: bool,
    w_km: f64,
    h_km: f64,
}

impl Lay {
    fn new(area: &Area, frame: &Frame) -> Lay {
        // turned when the frame's long side runs across and the area's north to south
        let turned = (frame.w_km() > frame.h_km()) != (area.ew_km > area.ns_km) && area.ns_km != area.ew_km;
        Lay { turned, w_km: frame.w_km(), h_km: frame.h_km() }
    }
    fn to_area(&self, fx: f64, fy: f64) -> (f64, f64) {
        if self.turned { (self.h_km / 2.0 - fy, self.w_km / 2.0 - fx) } else { (fx - self.w_km / 2.0, self.h_km / 2.0 - fy) }
    }
    fn to_frame(&self, ax: f64, ay: f64) -> (f64, f64) {
        if self.turned { (self.w_km / 2.0 - ay, self.h_km / 2.0 - ax) } else { (ax + self.w_km / 2.0, self.h_km / 2.0 - ay) }
    }
    fn north(&self) -> (f64, f64) {
        if self.turned { (-1.0, 0.0) } else { (0.0, -1.0) }
    }
}

fn key(x: f64) -> u64 {
    let b = x.to_bits();
    if b >> 63 == 1 { !b } else { b | (1 << 63) }
}

/// The most loose cover through which a deposit at the worn rock surface
/// shows, m: a stream's bank, a ditch or a well dug by hand bares the rock
/// under a few metres (docs/designs/prospecting.md, "What shows at the
/// surface"). One number chosen by hand; prospecting's stage 0 read 2, 5 and
/// 10 m, and the share of coal concealed moved by 3 points at most between
/// them on any planet, so 5 stands.
pub const SHOW_M: f32 = 5.0;

/// Points to a node's side at which its riches are read (`hand_over`): sixteen points to a node, each
/// reading the worn planet's cell under it. Matter's crust reads its deposits at the same points
/// (`Flat::read_points`), so that the two agree node by node.
pub const READ_SIDE: usize = 4;

/// What one reading of a planet's cell's column gives of each of `Rich::ALL`
/// within reach of its worn surface (`cell_riches`).
#[derive(Clone, Copy)]
struct Reading {
    /// The most in any layer reaching within reach, 0 to 255, as `Worn::within` reads it.
    riches: [u8; 9],
    /// The depth below the ground of the top of the first layer holding it
    /// within reach, m: the loose cover and the rock above that layer.
    /// Infinite where none holds any.
    top_m: [f32; 9],
    /// That first layer is the one at the worn rock surface, and the loose
    /// cover over it is `SHOW_M` or less: it shows.
    shows: [bool; 9],
}

const NO_READING: Reading = Reading { riches: [0; 9], top_m: [f32::INFINITY; 9], shows: [false; 9] };

/// The riches of a planet's cell within reach of its worn surface, as
/// `Worn::within` reads them, all nine from one reading of its column, with
/// the depth to each one's top and whether it shows (prospecting's stage 1).
fn cell_riches(strat: &Strat, w: &Worn, c: usize) -> Reading {
    let st = strat.stack(w.grid.centre(c));
    let depth = w.worn_m[c];
    let laid = w.laid_m[c].max(0.0);
    let mut out = NO_READING;
    for (k, &r) in Rich::ALL.iter().enumerate() {
        let reach = if matches!(r, Rich::Oil | Rich::Gas) { DRILL_M } else { NEAR_M } as f32 - laid;
        if reach > 0.0 {
            out.riches[k] = st.within(depth, r, reach);
            if let Some((top, surface)) = st.first(depth, r, reach) {
                out.top_m[k] = laid + (top - depth);
                out.shows[k] = surface && laid <= SHOW_M;
            }
        }
    }
    out
}

impl Default for Frame {
    fn default() -> Frame {
        Frame::CORE_GLOBE
    }
}

/// The played area's cells of 2 km, across (west to east) and down (north to
/// south). 120 by 168 since 20 December 2026, twice the area of the 84 by 120
/// before it, so that a region holds more of the crust's grounds (the
/// big-region piece; docs/rules/land.md, "The region's size").
pub const AREA_W: usize = 120;
pub const AREA_H: usize = 168;

/// The played area's size, km north to south and east to west: `AREA_H` and
/// `AREA_W` cells of 2 km.
pub const AREA_NS_KM: f64 = AREA_H as f64 * 2.0;
pub const AREA_EW_KM: f64 = AREA_W as f64 * 2.0;

/// The played area of a worn planet, as the game should choose it: the area
/// search (`area::best`) run on the worn land, the ice on it, and the climate
/// the wear ran on that land, so that the climates it promises are those the
/// hand-over lays flat. Stage 5a chose it on the planet before the wear, whose
/// lowland jungle the wear then moved (seed 7: 6.7 per cent promised, 0.5 there).
pub fn played(p: &Planet, w: &Worn) -> Option<(Area, Holds)> {
    let height = |q: V3| {
        let c = w.grid.cell_of(q);
        w.height_m[c] + w.ice(c)
    };
    crate::area::best(&w.climate, &height, p.settings.climate.lapse_c_km, AREA_NS_KM, AREA_EW_KM)
}

/// How the planet's ways are cut into the flat grid where a step of its water
/// runs between two cells that no two neighbouring nodes join (stage 5a2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cuts {
    /// How far the water's path from one cell to the next may stray from the
    /// straight line between their middles, in nodes. 0 is stage 5a's rule:
    /// the nodes on the line, each the water could not step past cut to the
    /// upper cell's water.
    pub stray: f64,
    /// Whether a node on the path may be read at another of the planet's cells
    /// that lies under it (one of its sixteen points, as the riches read them)
    /// before it is cut: the highest that lets the water pass, else the lowest.
    pub reread: bool,
    /// The deepest a node is cut, m: where the water's path needs more, its
    /// nodes are cut this far and the flood fills the hollow left behind them
    /// to the spill (`Flat::raised`). Infinite in stage 5a's rule.
    pub deepest_m: f64,
}

impl Cuts {
    /// Stage 5a's rule, kept to draw what it did.
    pub const STAGE_5A: Cuts = Cuts { stray: 0.0, reread: false, deepest_m: f64::INFINITY };
    /// Stage 5a2's: from each cell a node is read at to the next such cell
    /// down the planet's chain, the path within a node and a half of the
    /// chain that needs the shallowest cut; each node on it read at a lower
    /// cell of the planet under it where one lets the water pass, else cut;
    /// no node lowered by more than 50 m in all.
    pub const DEFAULT: Cuts = Cuts { stray: 1.5, reread: true, deepest_m: 50.0 };
}

/// How a dry node's ground is read from the planet (stage 5a3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// The planet's cell under the node's middle (stages 5a and 5a2). The
    /// planet's cells (about 460 m) lie at an angle to the nodes (500 m), so
    /// the ground steps from cell to cell in diagonal stripes and a chequer.
    Nearest,
    /// The planet's water surface read bilinearly between the four cell
    /// middles round the node's middle, on the cube face's own grid
    /// (`Grid::stencil`): a lake's cell gives its level, a sea cell the sea's
    /// (0 m), a dry cell its ground. A node under a lake or the sea keeps its
    /// nearest cell, so that a level stays flat; so does a node on a river's
    /// cell (`Wear::river_q` or more), so that the river keeps its valley's
    /// floor and its course.
    Smooth,
}

/// The rules of a hand-over: how the ground is read and how the planet's
/// ways are cut into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    pub ground: Ground,
    pub cuts: Cuts,
}

impl Rules {
    /// Stage 5a2's: the nearest cell, its cuts.
    pub const STAGE_5A2: Rules = Rules { ground: Ground::Nearest, cuts: Cuts::DEFAULT };
    /// Stage 5a3's: the ground smooth, 5a2's cuts run on it.
    pub const DEFAULT: Rules = Rules { ground: Ground::Smooth, cuts: Cuts::DEFAULT };
}

/// Lays the area `a` of the worn planet `w` (of the planet `p`) flat onto `frame`.
pub fn hand_over(p: &Planet, w: &Worn, a: &Area, frame: &Frame) -> Flat {
    hand_over_by(p, w, a, frame, Rules::DEFAULT)
}

/// `hand_over`, the ground smooth, with the planet's ways cut in by the rule `cuts`.
pub fn hand_over_with(p: &Planet, w: &Worn, a: &Area, frame: &Frame, cuts: Cuts) -> Flat {
    hand_over_by(p, w, a, frame, Rules { cuts, ..Rules::DEFAULT })
}

/// `hand_over` by the rules `rules`.
pub fn hand_over_by(p: &Planet, w: &Worn, a: &Area, frame: &Frame, rules: Rules) -> Flat {
    let cuts = rules.cuts;
    let t0 = std::time::Instant::now();
    let mut times = Vec::new();
    let lay = Lay::new(a, frame);
    let (fw, fh) = (frame.nodes_w(), frame.nodes_h());
    let n = fw * fh;
    let dx_km = frame.dx_m() / 1000.0;
    let g = &w.grid;
    let wt = &w.water;
    let point = |fx: f64, fy: f64| {
        let (ax, ay) = lay.to_area(fx, fy);
        a.point(ax, ay)
    };
    let inside = |q: V3| {
        let (ax, ay) = a.flat(q);
        let (fx, fy) = lay.to_frame(ax, ay);
        fx >= 0.0 && fy >= 0.0 && fx < lay.w_km && fy < lay.h_km
    };
    // the node holding a point of the sphere, if the frame does
    let node_of = |q: V3| -> Option<usize> {
        let (ax, ay) = a.flat(q);
        let (fx, fy) = lay.to_frame(ax, ay);
        if fx >= 0.0 && fy >= 0.0 && fx < lay.w_km && fy < lay.h_km {
            Some(((fy / dx_km) as usize).min(fh - 1) * fw + ((fx / dx_km) as usize).min(fw - 1))
        } else {
            None
        }
    };

    // each node's middle and the planet's cell it lies in
    let pts: Vec<V3> = (0..n).into_par_iter().map(|k| point(((k % fw) as f64 + 0.5) * dx_km, ((k / fw) as f64 + 0.5) * dx_km)).collect();
    let mut cell: Vec<u32> = pts.par_iter().map(|&q| g.cell_of(q) as u32).collect();
    let sea: Vec<bool> = cell.iter().map(|&c| w.sea[c as usize]).collect();
    times.push(("nodes".to_string(), t0.elapsed().as_secs_f64()));

    // the riches: sixteen points to a node, each reading its cell's column
    let tr = std::time::Instant::now();
    const S: usize = READ_SIDE;
    let sub: Vec<[u32; S * S]> = (0..n)
        .into_par_iter()
        .map(|k| {
            let (i, j) = ((k % fw) as f64, (k / fw) as f64);
            let mut out = [0u32; S * S];
            for (s, o) in out.iter_mut().enumerate() {
                let (si, sj) = ((s % S) as f64, (s / S) as f64);
                *o = g.cell_of(point((i + (si + 0.5) / S as f64) * dx_km, (j + (sj + 0.5) / S as f64) * dx_km)) as u32;
            }
            out
        })
        .collect();
    let mut globe_cells: Vec<u32> = sub.iter().flat_map(|s| s.iter().copied()).collect();
    globe_cells.par_sort_unstable();
    globe_cells.dedup();
    let strat = Strat::new(p);
    let readings: Vec<Reading> = globe_cells.par_iter().map(|&c| if w.sea[c as usize] { NO_READING } else { cell_riches(&strat, w, c as usize) }).collect();
    let globe_riches: Vec<[u8; 9]> = readings.iter().map(|r| r.riches).collect();
    let riches: Vec<[f32; 9]> = sub
        .par_iter()
        .map(|s| {
            let mut sum = [0f32; 9];
            for &c in s {
                let k = globe_cells.binary_search(&c).unwrap();
                for r in 0..9 {
                    sum[r] += globe_riches[k][r] as f32;
                }
            }
            sum.map(|v| v / (S * S) as f32)
        })
        .collect();
    // and each rich's depth to its top and what of it shows, from the same points
    let (top_m, shown): (Vec<[f32; 9]>, Vec<[f32; 9]>) = sub
        .par_iter()
        .map(|s| {
            let (mut top, mut sum) = ([f32::INFINITY; 9], [0f32; 9]);
            for &c in s {
                let g = &readings[globe_cells.binary_search(&c).unwrap()];
                for r in 0..9 {
                    if g.riches[r] > 0 {
                        top[r] = top[r].min(g.top_m[r]);
                        if g.shows[r] {
                            sum[r] += g.riches[r] as f32;
                        }
                    }
                }
            }
            (top, sum.map(|v| v / (S * S) as f32))
        })
        .unzip();
    drop(readings);
    times.push(("riches".to_string(), tr.elapsed().as_secs_f64()));

    // a lake's necks (stage 5a3, on smooth ground): where a lake narrows to a
    // cell on the planet's diagonal, the nodes can read the dry cells either
    // side and part it in two, each piece a lake of its own. A dry node one of
    // whose sixteen points lies in the lake, and that the lake's nodes about
    // it touch in two or more runs round it, is read at the lake's cell; a
    // few passes join a neck a few nodes long.
    let mut joined = 0usize;
    if rules.ground == Ground::Smooth {
        let wt = &w.water;
        let ring: [(isize, isize); 8] = [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)];
        for _ in 0..4 {
            // the pieces: each 8-connected run of a lake's nodes
            let mut piece = vec![u32::MAX; n];
            let mut pieces = 0u32;
            let mut stack: Vec<usize> = Vec::new();
            for s in 0..n {
                let l = wt.lake[cell[s] as usize];
                if piece[s] != u32::MAX || sea[s] || l == NONE {
                    continue;
                }
                piece[s] = pieces;
                stack.push(s);
                while let Some(k) = stack.pop() {
                    let (i, j) = ((k % fw) as isize, (k / fw) as isize);
                    for &(di, dj) in &ring {
                        let (x, y) = (i + di, j + dj);
                        if x < 0 || y < 0 || x as usize >= fw || y as usize >= fh {
                            continue;
                        }
                        let d = y as usize * fw + x as usize;
                        if piece[d] == u32::MAX && !sea[d] && wt.lake[cell[d] as usize] == l {
                            piece[d] = pieces;
                            stack.push(d);
                        }
                    }
                }
                pieces += 1;
            }
            let found: Vec<(usize, u32)> = (0..n)
                .into_par_iter()
                .filter_map(|k| {
                    let c = cell[k] as usize;
                    if sea[k] || wt.lake[c] != NONE {
                        return None;
                    }
                    let (i, j) = ((k % fw) as isize, (k / fw) as isize);
                    for &d in &sub[k] {
                        let l = wt.lake[d as usize];
                        if l == NONE || w.sea[d as usize] {
                            continue;
                        }
                        // the pieces of this lake round the node: two or more, a neck
                        let mut seen = [u32::MAX; 8];
                        let mut m = 0;
                        for &(di, dj) in &ring {
                            let (x, y) = (i + di, j + dj);
                            if x < 0 || y < 0 || x as usize >= fw || y as usize >= fh {
                                continue;
                            }
                            let e = y as usize * fw + x as usize;
                            if !sea[e] && wt.lake[cell[e] as usize] == l && !seen[..m].contains(&piece[e]) {
                                seen[m] = piece[e];
                                m += 1;
                            }
                        }
                        if m >= 2 {
                            return Some((k, d));
                        }
                    }
                    None
                })
                .collect();
            if found.is_empty() {
                break;
            }
            for &(k, d) in &found {
                cell[k] = d;
                joined += 1;
            }
        }
    }

    // the water: a priority flood on the flat grid
    let tw = std::time::Instant::now();
    let lakes_g = &wt.lakes;
    let closed = |c: usize| wt.lake[c] != NONE && lakes_g[wt.lake[c] as usize].outlet == NONE;
    // the ground the water runs over: the sea's floor and a lake's level from
    // the nearest cell, dry ground by the rule `rules.ground`
    let z: Vec<f64> = (0..n)
        .into_par_iter()
        .map(|k| {
            let c = cell[k] as usize;
            if sea[k] {
                return w.height_m[c] as f64;
            }
            // a river's own cell keeps its floor, so the river keeps its valley
            if rules.ground == Ground::Nearest || wt.lake[c] != NONE || wt.q[c] >= w.river_q {
                return wt.surface[c];
            }
            let (cs, ws) = g.stencil(pts[k]);
            let mut v = 0.0;
            for i in 0..4 {
                let d = cs[i] as usize;
                v += ws[i] as f64 * if w.sea[d] { 0.0 } else { wt.surface[d] };
            }
            v
        })
        .collect();
    // the planet's ways down cut into the flat grid: each step of the
    // planet's water, from a cell to the next, is laid on the frame as a line.
    // Without it, a valley running across the frame's grid on the planet's
    // diagonal, a cell wide, was dammed where the two cells it passes between
    // touch only at a corner and a higher cell's node sits there on the flat
    // grid: the flood then filled it, tens of metres deep (stage 5a).
    let mut z = z;
    let mut cut = (0usize, 0.0f64);
    let mut cut_m = vec![0f32; n];
    let mut reread = (0usize, 0.0f64);
    let mut reread_m = vec![0f32; n];
    {
        let to_frame = |q: V3| {
            let (ax, ay) = a.flat(q);
            lay.to_frame(ax, ay)
        };
        let mut lines: Vec<(f64, u32, u32, (f64, f64), (f64, f64))> = globe_cells
            .iter()
            .filter_map(|&c| {
                let cu = c as usize;
                let r = wt.rcv[cu];
                if w.sea[cu] || r == NONE {
                    return None;
                }
                Some((wt.surface[cu], c, r, to_frame(g.centre(cu)), to_frame(g.centre(r as usize))))
            })
            .collect();
        if rules.ground == Ground::Smooth {
            // on smooth ground a way passes at the level its upper cell's
            // nodes stand at, which the ways above it may have cut: so the
            // ways are laid from upstream down, in the planet's own order
            let mut pos = vec![u32::MAX; g.cells()];
            for (i, &c) in wt.order.iter().enumerate() {
                pos[c as usize] = i as u32;
            }
            lines.sort_by_key(|l| (Reverse(pos[l.1 as usize]), l.1));
        }
        let touch = |a: usize, b: usize| (a % fw).abs_diff(b % fw) <= 1 && (a / fw).abs_diff(b / fw) <= 1;
        let node_at = |fx: f64, fy: f64| -> Option<usize> {
            if fx < 0.0 || fy < 0.0 || fx >= lay.w_km || fy >= lay.h_km {
                return None;
            }
            Some(((fy / dx_km) as usize).min(fh - 1) * fw + ((fx / dx_km) as usize).min(fw - 1))
        };
        if cuts.stray <= 0.0 {
            // stage 5a's rule: every node on the line the water could not step
            // past, a node to its eight neighbours, cut to the upper cell's water
            let mut path: Vec<usize> = Vec::new();
            for &(top, _, _, (x0, y0), (x1, y1)) in &lines {
                path.clear();
                let steps = (((x1 - x0).abs().max((y1 - y0).abs()) / dx_km * 3.0).ceil() as usize).max(1);
                for s in 0..=steps {
                    let t = s as f64 / steps as f64;
                    if let Some(k) = node_at(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t)
                        && path.last() != Some(&k)
                    {
                        path.push(k);
                    }
                }
                let mut last = match path.first() {
                    Some(&k) => k,
                    None => continue,
                };
                for i in 1..path.len() {
                    let k = path[i];
                    if i + 1 < path.len() && touch(last, path[i + 1]) {
                        continue;
                    }
                    if !sea[k] && wt.lake[cell[k] as usize] == NONE && z[k] > top {
                        cut.0 += 1;
                        cut.1 = cut.1.max(z[k] - top);
                        cut_m[k] += (z[k] - top) as f32;
                        z[k] = top;
                    }
                    last = k;
                }
            }
        } else {
            // stage 5a2's: the water's path from a node of the upper cell to a
            // node of the lower, within `stray` nodes of the line between their
            // middles, that needs the shallowest cut, then the least lowering
            // in all, then the fewest steps. A node on it may first be read at
            // another of the planet's cells under it (`reread`): the highest
            // whose water lets the water pass, else the lowest; what is left
            // is cut.
            let dry = |d: usize| !w.sea[d] && wt.lake[d] == NONE;
            let z_orig = z.clone();
            // what node k takes to pass water at `top`: the cut left, the
            // lowering in all, and the cell it is read at instead (or NONE)
            let need = |k: usize, top: f64, z: &[f64], cell: &[u32]| -> (f64, f64, u32) {
                if sea[k] || z[k] <= top {
                    return (0.0, 0.0, NONE);
                }
                if wt.lake[cell[k] as usize] != NONE {
                    return (f64::INFINITY, f64::INFINITY, NONE);
                }
                if cuts.reread {
                    let (mut under, mut low) = ((f64::NEG_INFINITY, NONE), (f64::INFINITY, NONE));
                    for &d in &sub[k] {
                        let du = d as usize;
                        // on smooth ground the cell under the node's middle
                        // may be read too: its own water, not the mean's
                        if (d == cell[k] && rules.ground == Ground::Nearest) || !dry(du) {
                            continue;
                        }
                        let s = wt.surface[du];
                        // never lowered by more than the deepest cut in all
                        if z_orig[k] - s > cuts.deepest_m {
                            continue;
                        }
                        if s <= top && (s > under.0 || (s == under.0 && d < under.1)) {
                            under = (s, d);
                        }
                        if s < low.0 || (s == low.0 && d < low.1) {
                            low = (s, d);
                        }
                    }
                    if under.1 != NONE {
                        return (0.0, z[k] - under.0, under.1);
                    }
                    if low.1 != NONE && low.0 < z[k] {
                        return (low.0 - top, z[k] - top, low.1);
                    }
                }
                (z[k] - top, z[k] - top, NONE)
            };
            let r2 = cuts.stray * cuts.stray;
            // the planet's cells some node is read at: a way is laid from one
            // such cell to the next such down the planet's chain, over the
            // cells between that no node holds
            let mut held: Vec<u32> = cell.clone();
            held.par_sort_unstable();
            held.dedup();
            let is_held = |c: u32| held.binary_search(&c).is_ok();
            let mut local: Vec<usize> = Vec::new();
            let mut at_local: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
            let mut poly: Vec<(f64, f64)> = Vec::new();
            // on smooth ground, the nodes each cell's water came in at from
            // the ways above it, and at what level
            let mut arrived: std::collections::HashMap<u32, Vec<(usize, f64)>> = std::collections::HashMap::new();
            for &(top, c, r0, (x0, y0), _) in &lines {
                if !is_held(c) {
                    continue;
                }
                // down the chain to the next held cell, the sea, or out of the
                // frame (then to any node of its edge)
                poly.clear();
                poly.push((x0 / dx_km, y0 / dx_km));
                let mut r = r0;
                let mut ok = false;
                let mut out = false;
                for _ in 0..8 {
                    let (fx, fy) = to_frame(g.centre(r as usize));
                    poly.push((fx / dx_km, fy / dx_km));
                    if node_at(fx, fy).is_none() {
                        (ok, out) = (true, true);
                        break;
                    }
                    if w.sea[r as usize] || is_held(r) {
                        ok = true;
                        break;
                    }
                    let nx = wt.rcv[r as usize];
                    if nx == NONE {
                        break;
                    }
                    r = nx;
                }
                if !ok {
                    continue;
                }
                let to_sea = !out && w.sea[r as usize];
                let smooth = rules.ground == Ground::Smooth;
                let on_edge = |k: usize| k % fw == 0 || k / fw == 0 || k % fw + 1 == fw || k / fw + 1 == fh;
                // the lower cell's nodes: on smooth ground also those any of whose
                // sixteen points lie in it (its nodes under the middle may have
                // been read again at other cells by the ways laid before)
                let goal = |k: usize, cell: &[u32]| cell[k] == r || (smooth && sub[k].contains(&r)) || (to_sea && sea[k]) || (out && on_edge(k));
                // where the water comes in: on smooth ground, each node a way
                // from above arrived at, at the level it stands at now, since
                // the ground between one node of a cell and another need not
                // be low; else every node of the cell. And on smooth ground,
                // the level of the lowest lake the water has come through,
                // which no node on its way out may stand above (the lake would
                // rise behind it), however deep it must be cut
                let lake_here = if smooth && wt.lake[c as usize] != NONE { top } else { f64::INFINITY };
                let sources: Vec<(Option<usize>, f64, f64)> = match arrived.get(&c) {
                    Some(v) if smooth => v.iter().map(|&(k, keep)| (Some(k), z[k], keep.min(lake_here))).collect(),
                    _ => vec![(None, top, lake_here)],
                };
                for (src, top, keep) in sources {
                    let start = |k: usize, cell: &[u32]| match src {
                        Some(a) => k == a,
                        None => cell[k] == c,
                    };
                    // the corridor: nodes whose middles lie within `stray` of
                    // the chain (from the node the water came in at, if one)
                    let mut pl: Vec<(f64, f64)> = Vec::with_capacity(poly.len() + 1);
                    if let Some(a) = src {
                        pl.push(((a % fw) as f64 + 0.5, (a / fw) as f64 + 0.5));
                    }
                    pl.extend_from_slice(&poly);
                    let (mut bx0, mut by0, mut bx1, mut by1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                    for &(x, y) in &pl {
                        (bx0, by0, bx1, by1) = (bx0.min(x), by0.min(y), bx1.max(x), by1.max(y));
                    }
                    let (i0, i1) = ((bx0 - cuts.stray - 1.0).floor().max(0.0) as usize, ((bx1 + cuts.stray + 1.0).ceil() as usize).min(fw - 1));
                    let (j0, j1) = ((by0 - cuts.stray - 1.0).floor().max(0.0) as usize, ((by1 + cuts.stray + 1.0).ceil() as usize).min(fh - 1));
                    local.clear();
                    at_local.clear();
                    for j in j0..=j1 {
                        for i in i0..=i1 {
                            let k = j * fw + i;
                            let (px, py) = (i as f64 + 0.5, j as f64 + 0.5);
                            let near = pl.windows(2).any(|s| {
                                let ((ax, ay), (bx, by)) = (s[0], s[1]);
                                let (vx, vy) = (bx - ax, by - ay);
                                let t = (((px - ax) * vx + (py - ay) * vy) / (vx * vx + vy * vy).max(1e-12)).clamp(0.0, 1.0);
                                let (ex, ey) = (px - ax - t * vx, py - ay - t * vy);
                                ex * ex + ey * ey <= r2
                            });
                            if near || start(k, &cell) || (goal(k, &cell) && !to_sea) {
                                at_local.insert(k, local.len());
                                local.push(k);
                            }
                        }
                    }
                    // on smooth ground the upper cell's nodes need not stand at
                    // its water: the water passes at the lowest of them, if higher
                    let lowest = local.iter().filter(|&&k| start(k, &cell)).map(|&k| z[k]).fold(f64::INFINITY, f64::min);
                    if !lowest.is_finite() {
                        continue;
                    }
                    let top = if src.is_some() { top } else { lowest.max(top) };
                    // the way's end on the lower cell, where its water comes in
                    let mut arrive = |k: usize| {
                        if smooth && !to_sea && !out && !sea[k] {
                            let e = arrived.entry(r).or_default();
                            match e.iter_mut().find(|v| v.0 == k) {
                                Some(v) => v.1 = v.1.min(keep),
                                None => e.push((k, keep)),
                            }
                        }
                    };
                    // nothing to do where a node of the upper cell already
                    // touches one of the lower no higher than the water (on the
                    // nearest cells always so, but at the frame's edge, as stage
                    // 5a2 had it)
                    let low = |k: usize| rules.ground == Ground::Nearest || sea[k] || z[k] <= top;
                    let mut touching: Option<usize> = None;
                    for &k in local.iter().filter(|&&k| start(k, &cell) && low(k)) {
                        for &d in local.iter().filter(|&&d| goal(d, &cell) && touch(k, d) && low(d)) {
                            if touching.is_none_or(|t| (key(z[d]), d) < (key(z[t]), t)) {
                                touching = Some(d);
                            }
                        }
                    }
                    if let Some(d) = touching {
                        arrive(d);
                        continue;
                    }
                    let goal = |k: usize| goal(k, &cell);
                    let start = |k: usize| start(k, &cell);
                    let m = local.len();
                    let mut best: Vec<(u64, u64, u32)> = vec![(u64::MAX, u64::MAX, u32::MAX); m];
                    let mut val: Vec<(f64, f64)> = vec![(0.0, 0.0); m];
                    let mut from = vec![usize::MAX; m];
                    let mut heap: BinaryHeap<Reverse<(u64, u64, u32, usize)>> = BinaryHeap::new();
                    for (li, &k) in local.iter().enumerate() {
                        if start(k) {
                            let (ck, lk, _) = need(k, top, &z, &cell);
                            if ck.is_finite() {
                                best[li] = (key(ck), key(lk), 0);
                                val[li] = (ck, lk);
                                heap.push(Reverse((key(ck), key(lk), 0, li)));
                            }
                        }
                    }
                    let mut found = None;
                    while let Some(Reverse((mc, sl, st, li))) = heap.pop() {
                        if (mc, sl, st) > best[li] {
                            continue;
                        }
                        let k = local[li];
                        if goal(k) {
                            found = Some(li);
                            break;
                        }
                        let (ki, kj) = ((k % fw) as isize, (k / fw) as isize);
                        for dj in -1..=1isize {
                            for di in -1..=1isize {
                                let (x, y) = (ki + di, kj + dj);
                                if (di == 0 && dj == 0) || x < 0 || y < 0 || x as usize >= fw || y as usize >= fh {
                                    continue;
                                }
                                let Some(&ld) = at_local.get(&(y as usize * fw + x as usize)) else { continue };
                                let (cd, lowd, _) = need(local[ld], top, &z, &cell);
                                if !cd.is_finite() {
                                    continue;
                                }
                                let v = (val[li].0.max(cd), val[li].1 + lowd);
                                let cand = (key(v.0), key(v.1), st + 1);
                                if cand < best[ld] {
                                    best[ld] = cand;
                                    val[ld] = v;
                                    from[ld] = li;
                                    heap.push(Reverse((cand.0, cand.1, cand.2, ld)));
                                }
                            }
                        }
                    }
                    // along the path found, each node read again or cut as it needs
                    let Some(mut li) = found else { continue };
                    let end = local[li];
                    loop {
                        let k = local[li];
                        let (ck, _, d) = need(k, top, &z, &cell);
                        if d != NONE {
                            let s = wt.surface[d as usize];
                            reread.0 += 1;
                            reread.1 = reread.1.max(z[k] - s);
                            reread_m[k] += (z[k] - s) as f32;
                            cell[k] = d;
                            z[k] = s;
                        }
                        if ck > 0.0 && z[k] > top {
                            // what a node has been cut by every way through it counts
                            let by = (z[k] - top).min((cuts.deepest_m - (z_orig[k] - z[k])).max(z[k] - keep).max(0.0));
                            if by > 0.0 {
                                if cut_m[k] == 0.0 {
                                    cut.0 += 1;
                                }
                                cut_m[k] += by as f32;
                                cut.1 = cut.1.max(cut_m[k] as f64);
                                z[k] -= by;
                            }
                        }
                        if from[li] == usize::MAX {
                            break;
                        }
                        li = from[li];
                    }
                    arrive(end);
                }
            }
        }
    }
    drop(sub);
    // each node's ground, ice, cover and rock: those of the planet's cell it is read at
    let ground_m: Vec<f32> = cell.iter().map(|&c| w.height_m[c as usize] + w.ice(c as usize)).collect();
    let ice_m: Vec<f32> = cell.iter().map(|&c| w.ice(c as usize)).collect();
    let laid_m: Vec<f32> = cell.iter().map(|&c| w.laid_m[c as usize].max(0.0)).collect();
    let rock: Vec<u8> = cell.iter().map(|&c| w.rock[c as usize]).collect();
    let core_rock: Vec<u8> = rock.iter().map(|&r| Rock::ALL.get(r as usize).map_or(255, |k| k.core_rock())).collect();
    let mut rcv = vec![NONE; n];
    let mut end = vec![END_NONE; n];
    let mut seed = vec![false; n];
    for k in 0..n {
        let c = cell[k] as usize;
        if sea[k] {
            seed[k] = true;
        } else if closed(c) || (wt.lake[c] == NONE && wt.rcv[c] == NONE) {
            seed[k] = true;
            end[k] = END_BASIN;
        }
    }
    // the frame's edge, where the planet's water leaves the area
    let border = |k: usize| {
        let (i, j) = (k % fw, k / fw);
        i == 0 || j == 0 || i + 1 == fw || j + 1 == fh
    };
    for k in 0..n {
        if seed[k] || !border(k) {
            continue;
        }
        let mut c = cell[k] as usize;
        for _ in 0..64 {
            let r = wt.rcv[c];
            if r == NONE {
                break;
            }
            if w.sea[r as usize] {
                // a sea beyond the frame: the water leaves the area here
                // (since stage 5a3; before, a valley running out to such a
                // sea at the frame's edge was flooded to its walls' height)
                if !inside(g.centre(r as usize)) {
                    seed[k] = true;
                    end[k] = END_EDGE;
                }
                break;
            }
            c = r as usize;
            if !inside(g.centre(c)) {
                seed[k] = true;
                end[k] = END_EDGE;
                break;
            }
        }
    }
    let nb8 = |k: usize, out: &mut [usize; 8]| -> usize {
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        let mut m = 0;
        for dj in -1..=1isize {
            for di in -1..=1isize {
                if di == 0 && dj == 0 {
                    continue;
                }
                let (x, y) = (i + di, j + dj);
                if x >= 0 && y >= 0 && (x as usize) < fw && (y as usize) < fh {
                    out[m] = y as usize * fw + x as usize;
                    m += 1;
                }
            }
        }
        m
    };
    let mut fill = z.clone();
    let mut popped = vec![u32::MAX; n];
    let mut queued = vec![false; n];
    let mut heap: BinaryHeap<Reverse<(u64, u32)>> = BinaryHeap::new();
    for k in 0..n {
        if seed[k] {
            queued[k] = true;
            heap.push(Reverse((key(fill[k]), k as u32)));
        }
    }
    let mut count = 0u32;
    let mut nb = [0usize; 8];
    while let Some(Reverse((_, k))) = heap.pop() {
        let k = k as usize;
        popped[k] = count;
        count += 1;
        let m = nb8(k, &mut nb);
        for &d in &nb[..m] {
            if !queued[d] {
                queued[d] = true;
                fill[d] = z[d].max(fill[k]);
                heap.push(Reverse((key(fill[d]), d as u32)));
            }
        }
    }
    // each node's way down: the planet's, where a neighbour reached before it
    // lies on the planet's way down from its cell; else the steepest
    let pick: Vec<u32> = (0..n)
        .into_par_iter()
        .map(|k| {
            if seed[k] {
                return NONE;
            }
            let mut nb = [0usize; 8];
            let m = nb8(k, &mut nb);
            let before: Vec<usize> = nb[..m].iter().copied().filter(|&d| popped[d] < popped[k]).collect();
            let mut c = cell[k];
            for _ in 0..8 {
                let r = wt.rcv[c as usize];
                if r == NONE {
                    break;
                }
                c = r;
                let mut best: Option<usize> = None;
                for &d in &before {
                    if cell[d] == c && best.is_none_or(|b| (fill[d], d) < (fill[b], b)) {
                        best = Some(d);
                    }
                }
                if let Some(b) = best {
                    return b as u32;
                }
                if w.sea[c as usize] {
                    break;
                }
            }
            let (ki, kj) = ((k % fw) as f64, (k / fw) as f64);
            let mut best = (f64::NEG_INFINITY, u32::MAX, NONE);
            for &d in &before {
                let dist = m::hypot((d % fw) as f64 - ki, (d / fw) as f64 - kj);
                let s = (fill[k] - fill[d]) / dist;
                if (s, Reverse(popped[d])) > (best.0, Reverse(best.1)) {
                    best = (s, popped[d], d as u32);
                }
            }
            best.2
        })
        .collect();
    rcv.copy_from_slice(&pick);
    // the lakes: each piece of a planet's lake on the flat grid, its level the
    // flood's, spilling through the rim node the flood reached first, its
    // water led there across the lake
    let mut lake = vec![NONE; n];
    let mut lakes: Vec<Lake> = Vec::new();
    {
        let mut seen = vec![false; n];
        for s in 0..n {
            let gl = wt.lake[cell[s] as usize];
            if seen[s] || sea[s] || gl == NONE {
                continue;
            }
            let mut part = vec![s];
            seen[s] = true;
            let mut at = 0;
            while at < part.len() {
                let k = part[at];
                at += 1;
                let m = nb8(k, &mut nb);
                for &d in &nb[..m] {
                    if !seen[d] && !sea[d] && wt.lake[cell[d] as usize] == gl {
                        seen[d] = true;
                        part.push(d);
                    }
                }
            }
            let id = lakes.len() as u32;
            let gk = &lakes_g[gl as usize];
            let level = part.iter().map(|&k| fill[k]).fold(f64::NEG_INFINITY, f64::max);
            let (mut sx, mut sy, mut deep) = (0.0, 0.0, 0.0f64);
            for &k in &part {
                lake[k] = id;
                sx += (k % fw) as f64 + 0.5;
                sy += (k / fw) as f64 + 0.5;
                deep = deep.max(level - w.height_m[cell[k] as usize] as f64);
            }
            // the rim: the nodes beside it that are not of it; the first the
            // flood reached of its dry land, and of any kind
            let mut rim_low = f64::INFINITY;
            let (mut first_dry, mut first): (Option<usize>, Option<usize>) = (None, None);
            for &k in &part {
                let m = nb8(k, &mut nb);
                for &d in &nb[..m] {
                    if lake[d] == id {
                        continue;
                    }
                    if !sea[d] {
                        rim_low = rim_low.min(fill[d]);
                        if wt.lake[cell[d] as usize] == NONE && first_dry.is_none_or(|f| popped[d] < popped[f]) {
                            first_dry = Some(d);
                        }
                    }
                    if first.is_none_or(|f| popped[d] < popped[f]) {
                        first = Some(d);
                    }
                }
            }
            let is_closed = gk.outlet == NONE;
            let mut outlet = NONE;
            if !is_closed {
                let top = part.iter().map(|&k| popped[k]).min().unwrap();
                // it spills over dry land where the flood came in over its
                // rim, else straight into the sea or a lake beside it (its dry
                // outlet on the planet lost between the turned grid's nodes);
                // a piece the flood came into from within holds a node where
                // the water leaves the frame, and its water is led there
                let o = first_dry.filter(|&o| popped[o] < top).or(first.filter(|&o| popped[o] < top));
                let mut sorted = part.clone();
                sorted.sort_unstable();
                let mut dist = vec![u32::MAX; sorted.len()];
                let mut q: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
                for (pi, &k) in sorted.iter().enumerate() {
                    match o {
                        Some(o) => {
                            let m = nb8(k, &mut nb);
                            if nb[..m].contains(&o) {
                                dist[pi] = 0;
                                rcv[k] = o as u32;
                                end[k] = END_NONE;
                                q.push_back(pi);
                            }
                        }
                        None => {
                            if seed[k] {
                                dist[pi] = 0;
                                q.push_back(pi);
                            }
                        }
                    }
                }
                if let Some(o) = o {
                    outlet = o as u32;
                }
                // across the lake from the outlet, nearest first
                {
                    while let Some(pi) = q.pop_front() {
                        let k = sorted[pi];
                        let m = nb8(k, &mut nb);
                        for &d in &nb[..m] {
                            if lake[d] != id {
                                continue;
                            }
                            let pd = sorted.binary_search(&d).unwrap();
                            if dist[pd] == u32::MAX {
                                dist[pd] = dist[pi] + 1;
                                rcv[d] = k as u32;
                                end[d] = END_NONE;
                                q.push_back(pd);
                            }
                        }
                    }
                }
            }
            for &k in &part {
                fill[k] = level;
            }
            let area_km2 = part.len() as f64 * dx_km * dx_km;
            lakes.push(Lake {
                globe: gl,
                level_m: level,
                globe_level_m: gk.level_m,
                rim_m: rim_low,
                area_km2,
                depth_m: deep,
                x: (sx / part.len() as f64 / frame.fine as f64) as f32,
                y: (sy / part.len() as f64 / frame.fine as f64) as f32,
                outlet,
                outflow: 0.0,
                salt: gk.salt,
            });
        }
    }
    // the ground is the water's surface wherever there is no lake: a dry node
    // the flood raised is filled to it, as the planet's flats are
    // (and a node the planet's ways cut is cut, its ice first)
    let mut raised = (0usize, 0.0f64);
    let mut raised_m = vec![0f32; n];
    let mut ground_m = ground_m;
    let mut ice_m = ice_m;
    for k in 0..n {
        if sea[k] || lake[k] != NONE {
            continue;
        }
        if fill[k] > z[k] {
            raised.0 += 1;
            raised.1 = raised.1.max(fill[k] - z[k]);
            raised_m[k] = (fill[k] - z[k]) as f32;
        }
        let fall = ground_m[k] - fill[k] as f32;
        if fall > 0.0 {
            ice_m[k] = (ice_m[k] - fall).max(0.0);
        }
        ground_m[k] = fill[k] as f32;
    }
    // the order: each land node after the node its water goes to
    let mut donors_n = vec![0u32; n + 1];
    for k in 0..n {
        if !sea[k] && rcv[k] != NONE {
            donors_n[rcv[k] as usize + 1] += 1;
        }
    }
    for k in 0..n {
        donors_n[k + 1] += donors_n[k];
    }
    let mut donors = vec![0u32; donors_n[n] as usize];
    {
        let mut at = donors_n.clone();
        for k in 0..n {
            if !sea[k] && rcv[k] != NONE {
                let r = rcv[k] as usize;
                donors[at[r] as usize] = k as u32;
                at[r] += 1;
            }
        }
    }
    let mut order: Vec<u32> = (0..n).filter(|&k| !sea[k] && (rcv[k] == NONE || sea[rcv[k] as usize])).map(|k| k as u32).collect();
    let mut at = 0;
    while at < order.len() {
        let k = order[at] as usize;
        order.extend_from_slice(&donors[donors_n[k] as usize..donors_n[k + 1] as usize]);
        at += 1;
    }
    // the discharge: the planet's runoff on each node, less a lake's
    // evaporation, with what flows in across the frame's edge, gathered down
    let (run_mm, ev_mm) = water_mm(&w.climate, p.settings.climate.tilt_deg);
    let cg = &w.climate.grid;
    let node_m2 = frame.dx_m() * frame.dx_m();
    let own: Vec<f64> = (0..n)
        .into_par_iter()
        .map(|k| {
            if sea[k] {
                0.0
            } else if lake[k] != NONE {
                -(cg.sample(&ev_mm, pts[k]) as f64) / 1000.0 * node_m2 / YEAR_S
            } else {
                cg.sample(&run_mm, pts[k]) as f64 / 1000.0 * node_m2 / YEAR_S
            }
        })
        .collect();
    let mut qf = own;
    // what flows in: the planet's cells near the edge that lie in the frame,
    // and their neighbours outside it whose water comes in to them
    let mut near_edge: Vec<u32> = (0..n).filter(|&k| border(k) || { let (i, j) = (k % fw, k / fw); i <= 2 || j <= 2 || i + 3 >= fw || j + 3 >= fh }).map(|k| cell[k]).collect();
    near_edge.sort_unstable();
    near_edge.dedup();
    let mut ring: Vec<u32> = near_edge.iter().flat_map(|&c| g.neighbours(c as usize).all().to_vec()).chain(near_edge.iter().copied()).collect();
    ring.sort_unstable();
    ring.dedup();
    // and each month's share of it, from the planet's months
    let months = flow_months(&w.climate, p.settings.climate.tilt_deg, g, &w.sea, wt);
    let mut came_in: std::collections::BTreeMap<usize, (f64, [f64; 12])> = std::collections::BTreeMap::new();
    for &c in &ring {
        let cu = c as usize;
        let Some(k) = node_of(g.centre(cu)) else { continue };
        for &d in g.neighbours(cu).all() {
            let du = d as usize;
            if wt.rcv[du] == c && !w.sea[du] && !inside(g.centre(du)) {
                qf[k] += wt.q[du] as f64;
                let e = came_in.entry(k).or_insert((0.0, [0.0; 12]));
                e.0 += wt.q[du] as f64;
                for (a, b) in e.1.iter_mut().zip(months[du]) {
                    *a += b;
                }
            }
        }
    }
    let mut area_km2 = vec![0.0f64; n];
    for &k in &order {
        area_km2[k as usize] = dx_km * dx_km;
    }
    for &k in order.iter().rev() {
        let k = k as usize;
        let r = rcv[k];
        if r != NONE && !sea[r as usize] {
            qf[r as usize] += qf[k];
            area_km2[r as usize] += area_km2[k];
        }
    }
    // what leaves a lake: the flow of its nodes that drain to its outlet
    for k in 0..n {
        let r = rcv[k];
        if lake[k] != NONE && r != NONE && lake[r as usize] != lake[k] {
            lakes[lake[k] as usize].outflow += qf[k].max(0.0);
        }
    }
    let q: Vec<f32> = qf.iter().map(|&v| v.max(0.0) as f32).collect();
    times.push(("water".to_string(), tw.elapsed().as_secs_f64()));

    // the rivers as lines, as the core traces its own
    let tv = std::time::Instant::now();
    let river_q = w.river_q;
    let (rivers, owner) = trace(fw, frame.fine, &sea, &lake, &q, &order, &rcv, &end, &fill, river_q, &p.settings.wear);
    times.push(("rivers".to_string(), tv.elapsed().as_secs_f64()));

    // the frontier: the frame's edge, and the water that crosses it
    let frontier = {
        let mut nodes: Vec<u32> = Vec::with_capacity(2 * (fw + fh));
        nodes.extend((0..fw).map(|i| i as u32));
        nodes.extend((1..fh).map(|j| (j * fw + fw - 1) as u32));
        nodes.extend((0..fw - 1).rev().map(|i| ((fh - 1) * fw + i) as u32));
        nodes.extend((1..fh - 1).rev().map(|j| (j * fw) as u32));
        let kind: Vec<u8> = nodes.iter().map(|&k| if sea[k as usize] { EDGE_SEA } else if lake[k as usize] != NONE { EDGE_LAKE } else { EDGE_LAND }).collect();
        let mut inflow: Vec<(u32, f64, [f64; 12])> = Vec::new();
        for (&k, &(v, ref m)) in &came_in {
            if v > 0.0 {
                inflow.push((k as u32, v, *m));
            }
        }
        inflow.sort_unstable_by_key(|v| v.0);
        let place = |k: usize| -> u32 {
            // the nearest node of the edge, by its place along it
            let (i, j) = (k % fw, k / fw);
            let (di, dj) = (i.min(fw - 1 - i), j.min(fh - 1 - j));
            let e = if di <= dj { if i <= fw - 1 - i { j * fw } else { j * fw + fw - 1 } } else if j <= fh - 1 - j { i } else { (fh - 1) * fw + i };
            nodes.iter().position(|&n| n as usize == e).unwrap_or(0) as u32
        };
        let line = |k: usize| if owner[k] == NONE { None } else { Some(owner[k] as usize) };
        let inflow: Vec<Crossing> = inflow.iter().map(|(k, v, m)| Crossing { node: *k, edge: place(*k as usize), q: *v as f32, year: shares(m), river: line(*k as usize) }).collect();
        let outflow: Vec<Crossing> = (0..n).filter(|&k| !sea[k] && end[k] == END_EDGE && rcv[k] == NONE && q[k] > 0.0).map(|k| Crossing { node: k as u32, edge: place(k), q: q[k], year: shares(&months[cell[k] as usize]), river: line(k) }).collect();
        Frontier { nodes, kind, inflow, outflow }
    };

    // each cell's climate, at its mean ground
    let tc = std::time::Instant::now();
    let (cw, ch) = (frame.w, frame.h);
    let tilt = p.settings.climate.tilt_deg.to_radians();
    let lapse = p.settings.climate.lapse_c_km;
    let cl: Vec<([f32; 12], [f32; 12], [f32; 12], Koppen, f32)> = (0..cw * ch)
        .into_par_iter()
        .map(|c| {
            let (x, y) = (c % cw, c / cw);
            let (mut sum, mut dry) = (0.0f64, 0usize);
            for j in 0..frame.fine {
                for i in 0..frame.fine {
                    let k = (y * frame.fine + j) * fw + x * frame.fine + i;
                    if !sea[k] {
                        sum += ground_m[k].max(0.0) as f64;
                        dry += 1;
                    }
                }
            }
            let h = if dry > 0 { (sum / dry as f64) as f32 } else { 0.0 };
            let mid = point((x as f64 + 0.5) * frame.cell_m / 1000.0, (y as f64 + 0.5) * frame.cell_m / 1000.0);
            let (t, r, k) = months_here(&w.climate, mid, h, lapse);
            let pet = thornthwaite(&t, m::asin(mid[2].clamp(-1.0, 1.0)), tilt);
            let mut run = [0f32; 12];
            for m in 0..12 {
                run[m] = (r[m] as f64 - pet[m]).max(0.0) as f32;
            }
            (t, r, run, k, h)
        })
        .collect();
    times.push(("climate".to_string(), tc.elapsed().as_secs_f64()));
    times.push(("all".to_string(), t0.elapsed().as_secs_f64()));

    Flat {
        frame: *frame,
        area: *a,
        north: lay.north(),
        fw,
        fh,
        cell,
        sea,
        ground_m,
        ice_m,
        laid_m,
        rock,
        core_rock,
        riches,
        top_m,
        shown,
        rcv,
        end,
        order,
        surface_m: fill,
        q,
        area_km2: area_km2.iter().map(|&v| v as f32).collect(),
        lake,
        lakes,
        rivers,
        river_q,
        frontier,
        temp_c: cl.iter().map(|v| v.0).collect(),
        rain_mm: cl.iter().map(|v| v.1).collect(),
        runoff_mm: cl.iter().map(|v| v.2).collect(),
        koppen: cl.iter().map(|v| v.3).collect(),
        station_m: cl.iter().map(|v| v.4).collect(),
        cut,
        raised,
        raised_m,
        cut_m,
        reread,
        reread_m,
        joined,
        globe_cells,
        globe_riches,
        times,
    }
}

/// The rivers as lines, as the core traces its own (`landwater::make_water`):
/// every node of at least `q_min` m³/s off the sea and the lakes is a river;
/// each line runs from a source down the largest donor's way, and ends at the
/// sea, a lake, a bigger river, a closed basin or the frame's edge. Gives the
/// lines and each node's line (or `NONE`).
#[allow(clippy::too_many_arguments)]
fn trace(fw: usize, fine: usize, sea: &[bool], lake: &[u32], q: &[f32], order: &[u32], rcv: &[u32], end: &[u8], fill: &[f64], q_min: f32, ws: &Wear) -> (Vec<River>, Vec<u32>) {
    let n = sea.len();
    let is_river = |k: usize| !sea[k] && lake[k] == NONE && q[k] >= q_min;
    let mut main_up = vec![NONE; n];
    for &k in order {
        let k = k as usize;
        let r = rcv[k];
        if r != NONE && is_river(k) && is_river(r as usize) {
            let ru = r as usize;
            if main_up[ru] == NONE || (q[k], Reverse(k)) > (q[main_up[ru] as usize], Reverse(main_up[ru] as usize)) {
                main_up[ru] = k as u32;
            }
        }
    }
    let mut owner = vec![NONE; n];
    let mut traced: Vec<(Vec<usize>, RiverEnd, usize)> = Vec::new();
    for &k in order.iter().rev() {
        let k = k as usize;
        if !is_river(k) || main_up[k] != NONE {
            continue;
        }
        let id = traced.len() as u32;
        let mut nodes = vec![k];
        owner[k] = id;
        let mut cur = k;
        let (e, on) = loop {
            let r = rcv[cur];
            if r == NONE {
                break (if end[cur] == END_EDGE { RiverEnd::Edge } else { RiverEnd::Basin }, cur);
            }
            let r = r as usize;
            if sea[r] {
                break (RiverEnd::Sea, r);
            }
            if lake[r] != NONE {
                break (RiverEnd::Lake(lake[r] as usize), r);
            }
            if main_up[r] as usize != cur {
                break (RiverEnd::River(usize::MAX), r);
            }
            nodes.push(r);
            owner[r] = id;
            cur = r;
        };
        traced.push((nodes, e, on));
    }
    let fine = fine as f32;
    let xy = |k: usize| (((k % fw) as f32 + 0.5) / fine, ((k / fw) as f32 + 0.5) / fine);
    let mut rivers = Vec::with_capacity(traced.len());
    for (nodes, e, on) in &traced {
        let e = match e {
            RiverEnd::River(_) => RiverEnd::River(owner[*on] as usize),
            other => *other,
        };
        let mut rv = River { x: Vec::new(), y: Vec::new(), q: Vec::new(), width_m: Vec::new(), depth_m: Vec::new(), level_m: Vec::new(), end: e };
        let mut push = |k: usize, lev: f64, qq: f32| {
            let (x, y) = xy(k);
            rv.x.push(x);
            rv.y.push(y);
            rv.q.push(qq);
            rv.width_m.push((ws.width_a * m::powf(qq as f64, ws.width_b)) as f32);
            rv.depth_m.push((ws.depth_c * m::powf(qq as f64, ws.depth_f)) as f32);
            rv.level_m.push(lev as f32);
        };
        for &k in nodes {
            push(k, fill[k], q[k]);
        }
        let last = *nodes.last().unwrap();
        if *on != last {
            let lev = if sea[*on] { 0.0f64.min(fill[last]) } else { fill[*on].min(fill[last]) };
            push(*on, lev, q[last]);
        }
        rivers.push(rv);
    }
    (rivers, owner)
}

/// How rough the ground is at the scale of a node (`Flat::speckle`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Speckle {
    /// Dry nodes measured on the land the planet has gentle; their departure from their four
    /// side neighbours' mean, root mean square, m; the share of them more
    /// than the given metres off.
    pub gentle: usize,
    pub gentle_rms_m: f64,
    pub gentle_off: f64,
    /// The same over all the dry land measured.
    pub land: usize,
    pub land_rms_m: f64,
    pub land_off: f64,
    /// The planet's own departure on the gentle cells measured, each cell
    /// against its four side neighbours' mean, root mean square, m.
    pub planet_rms_m: f64,
}

/// What the hand-over kept of the planet's area, for the checks (`kept`).
#[derive(Clone, Debug, Default)]
pub struct Kept {
    /// Share of the area that is land: on the flat grid, and on the planet's
    /// cells whose middles lie in the frame, by area.
    pub land: (f64, f64),
    /// The coast's length, km, traced along the nodes' sides and along the
    /// planet's cells' sides.
    pub coast_km: (f64, f64),
    /// Each rich of `Rich::ALL`: its amount over the area (amount times km²,
    /// summed), on the flat grid and on the planet's cells whose middles lie
    /// in the frame.
    pub riches: [(f64, f64); 9],
    /// Each rich: the share of the land that has any, flat and planet.
    pub near: [(f64, f64); 9],
    /// The planet's cells whose middles lie in the frame and that no point
    /// read, and the cells in all.
    pub lost: (usize, usize),
    /// River nodes, and of them the shares whose discharge is within 10 and
    /// 25 per cent of the planet's at its cell; the median of flat over planet.
    pub rivers: (usize, f64, f64, f64),
    /// Share of the river nodes whose way down follows the planet's.
    pub follows: f64,
    /// What flows in across the frame's edge, m³/s, and what leaves: to the
    /// sea, across the edge, into closed lakes and basins.
    pub inflow: f64,
    pub outflow: (f64, f64, f64),
    /// What the area holds on the flat grid, as the area search counts it.
    pub holds: Option<Holds>,
    /// Lakes on the flat grid; the planet's lakes in the frame; flat lakes
    /// whose level moved by more than 1 cm; the most one moved, m.
    pub lakes: (usize, usize, usize, f64),
}

impl Flat {
    fn lay(&self) -> Lay {
        Lay::new(&self.area, &self.frame)
    }

    /// Whether a point of the sphere lies in the frame.
    pub fn holds_point(&self, q: V3) -> bool {
        let lay = self.lay();
        let (ax, ay) = self.area.flat(q);
        let (fx, fy) = lay.to_frame(ax, ay);
        fx >= 0.0 && fy >= 0.0 && fx < lay.w_km && fy < lay.h_km
    }

    /// The point of the sphere at a place on the frame, km across and down.
    pub fn point(&self, fx: f64, fy: f64) -> V3 {
        let (ax, ay) = self.lay().to_area(fx, fy);
        self.area.point(ax, ay)
    }

    /// The points node `k`'s riches are read at, `READ_SIDE` to a side, as `hand_over` reads them.
    pub fn read_points(&self, k: usize) -> [V3; READ_SIDE * READ_SIDE] {
        let dx_km = self.frame.dx_m() / 1000.0;
        let (i, j) = ((k % self.fw) as f64, (k / self.fw) as f64);
        let s = READ_SIDE as f64;
        std::array::from_fn(|n| {
            let (si, sj) = ((n % READ_SIDE) as f64, (n / READ_SIDE) as f64);
            self.point((i + (si + 0.5) / s) * dx_km, (j + (sj + 0.5) / s) * dx_km)
        })
    }

    /// The rivers traced again from `q_min` m³/s, as the core would trace
    /// them at its own threshold (`LandParams::stream_flow`, 0.3), with the
    /// planet's hydraulic geometry `wear`.
    pub fn rivers_at(&self, q_min: f32, wear: &Wear) -> Vec<River> {
        trace(self.fw, self.frame.fine, &self.sea, &self.lake, &self.q, &self.order, &self.rcv, &self.end, &self.surface_m, q_min, wear).0
    }

    pub fn is_land(&self, k: usize) -> bool {
        !self.sea[k]
    }

    pub fn is_lake(&self, k: usize) -> bool {
        self.lake[k] != NONE
    }

    /// A river: land not under a lake, with at least `river_q`.
    pub fn is_river(&self, k: usize) -> bool {
        self.is_land(k) && !self.is_lake(k) && self.q[k] >= self.river_q
    }

    /// What is wrong with the water on the flat grid, by the rules the
    /// planet's water keeps (`Worn::faults`, docs/designs/globe.md at the tag v0.6.0 stage 4a),
    /// with the frame's edge as a place water may leave; empty when all is well.
    pub fn faults(&self) -> Vec<String> {
        let n = self.fw * self.fh;
        let mut out = Vec::new();
        // every land node drains, with no loop, to the sea, a closed lake or
        // basin, or the frame's edge
        let mut pos = vec![NONE; n];
        for (k, &c) in self.order.iter().enumerate() {
            pos[c as usize] = k as u32;
        }
        let (mut lost, mut back, mut stuck) = (0, 0, 0);
        for k in 0..n {
            if !self.is_land(k) {
                continue;
            }
            if pos[k] == NONE {
                lost += 1;
                continue;
            }
            let r = self.rcv[k];
            if r != NONE && self.is_land(r as usize) && pos[r as usize] >= pos[k] {
                back += 1;
            }
            if r == NONE {
                let l = self.lake[k];
                let closed = l != NONE && self.lakes[l as usize].outlet == NONE;
                if !closed && self.end[k] == END_NONE {
                    stuck += 1;
                }
            }
        }
        if lost > 0 {
            out.push(format!("{lost} land nodes drain nowhere"));
        }
        if back > 0 {
            out.push(format!("{back} land nodes drain to a node not before them in the order (a loop)"));
        }
        if stuck > 0 {
            out.push(format!("{stuck} land nodes end their water where there is no closed lake, basin or edge"));
        }
        // a lake that spills has one outlet, the lowest point of its rim; a
        // closed lake, or one whose water leaves across the frame's edge, has
        // none and sends no water out
        let nl = self.lakes.len();
        let mut wrong = vec![0u32; nl];
        let mut exits = vec![0u32; nl];
        for k in 0..n {
            let l = self.lake[k];
            if l == NONE {
                continue;
            }
            let r = self.rcv[k];
            if r != NONE && self.lake[r as usize] != l {
                exits[l as usize] += 1;
                if r != self.lakes[l as usize].outlet {
                    wrong[l as usize] += 1;
                }
            }
        }
        let (mut many, mut bad_outlet, mut bad_rim, mut closed_exit) = (0, 0, 0, 0);
        for (l, lk) in self.lakes.iter().enumerate() {
            if lk.outlet == NONE {
                if exits[l] > 0 {
                    closed_exit += 1;
                }
                continue;
            }
            if wrong[l] > 0 {
                many += 1;
            }
            // dry land, or the sea or a lake beside it where the planet's dry
            // outlet fell between the turned grid's nodes; never its own water
            let o = lk.outlet as usize;
            if self.lake[o] == l as u32 {
                bad_outlet += 1;
            }
            if lk.rim_m.is_finite() && self.surface_m[o] > lk.rim_m + 0.01 {
                bad_rim += 1;
            }
        }
        if many > 0 {
            out.push(format!("{many} lakes spill through more than their one outlet"));
        }
        if bad_outlet > 0 {
            out.push(format!("{bad_outlet} lakes spill through a node of their own"));
        }
        if bad_rim > 0 {
            out.push(format!("{bad_rim} lakes spill above the lowest point of their rim"));
        }
        if closed_exit > 0 {
            out.push(format!("{closed_exit} lakes with no outlet send water out"));
        }
        // the water's surface never rises downstream, and stands on the ground off the lakes
        let (mut rises, mut hidden) = (0, 0);
        for k in 0..n {
            if !self.is_land(k) {
                continue;
            }
            if !self.is_lake(k) && (self.surface_m[k] - self.ground_m[k] as f64).abs() > 0.01 {
                hidden += 1;
            }
            let r = self.rcv[k];
            if r == NONE {
                continue;
            }
            let below = if self.is_land(r as usize) { self.surface_m[r as usize] } else { 0.0 };
            if below > self.surface_m[k] + 1e-6 {
                rises += 1;
            }
        }
        if rises > 0 {
            out.push(format!("{rises} nodes where the water's surface rises downstream"));
        }
        if hidden > 0 {
            out.push(format!("{hidden} dry nodes whose water stands above or below the ground"));
        }
        // every river goes on into a river, a lake or the sea, or ends where
        // its water ends; and its mouth meets the sea at or above its level
        let (mut vanish, mut sunk) = (0, 0);
        for k in 0..n {
            if !self.is_river(k) {
                continue;
            }
            let r = self.rcv[k];
            if r == NONE {
                continue;
            }
            let ru = r as usize;
            if !(self.is_river(ru) || self.is_lake(ru) || !self.is_land(ru) || self.rcv[ru] == NONE) {
                vanish += 1;
            }
            if !self.is_land(ru) && self.surface_m[k] < 0.0 {
                sunk += 1;
            }
        }
        if vanish > 0 {
            out.push(format!("{vanish} rivers stop on dry land"));
        }
        if sunk > 0 {
            out.push(format!("{sunk} river mouths below the sea"));
        }
        // a river's line never rises downstream
        let mut line_rises = 0;
        for r in &self.rivers {
            for i in 1..r.level_m.len() {
                if r.level_m[i] > r.level_m[i - 1] + 1e-3 {
                    line_rises += 1;
                }
            }
        }
        if line_rises > 0 {
            out.push(format!("{line_rises} points where a river's line rises downstream"));
        }
        out
    }

    /// A fingerprint of every field handed over, to tell two apart.
    pub fn fingerprint(&self) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        let mut eat = |bytes: &[u8]| {
            for &b in bytes {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01B3);
            }
        };
        for k in 0..self.fw * self.fh {
            eat(&self.cell[k].to_le_bytes());
            eat(&self.ground_m[k].to_bits().to_le_bytes());
            eat(&self.ice_m[k].to_bits().to_le_bytes());
            eat(&self.laid_m[k].to_bits().to_le_bytes());
            eat(&self.cut_m[k].to_bits().to_le_bytes());
            eat(&self.reread_m[k].to_bits().to_le_bytes());
            eat(&self.surface_m[k].to_bits().to_le_bytes());
            eat(&self.q[k].to_bits().to_le_bytes());
            eat(&self.area_km2[k].to_bits().to_le_bytes());
            eat(&self.rcv[k].to_le_bytes());
            eat(&self.lake[k].to_le_bytes());
            eat(&[self.sea[k] as u8, self.end[k], self.rock[k], self.core_rock[k]]);
            for v in self.riches[k] {
                eat(&v.to_bits().to_le_bytes());
            }
        }
        for &k in &self.order {
            eat(&k.to_le_bytes());
        }
        for l in &self.lakes {
            eat(&l.globe.to_le_bytes());
            eat(&l.level_m.to_bits().to_le_bytes());
            eat(&l.rim_m.to_bits().to_le_bytes());
            eat(&l.outlet.to_le_bytes());
            eat(&l.outflow.to_bits().to_le_bytes());
        }
        for r in &self.rivers {
            for i in 0..r.x.len() {
                for v in [r.x[i], r.y[i], r.q[i], r.width_m[i], r.level_m[i]] {
                    eat(&v.to_bits().to_le_bytes());
                }
            }
            eat(format!("{:?}", r.end).as_bytes());
        }
        let fr = &self.frontier;
        eat(&fr.kind);
        for x in fr.inflow.iter().chain(&fr.outflow) {
            eat(&x.node.to_le_bytes());
            eat(&x.edge.to_le_bytes());
            eat(&x.q.to_bits().to_le_bytes());
            eat(&x.river.map_or(u64::MAX, |v| v as u64).to_le_bytes());
        }
        for c in 0..self.frame.w * self.frame.h {
            for m in 0..12 {
                eat(&self.temp_c[c][m].to_bits().to_le_bytes());
                eat(&self.rain_mm[c][m].to_bits().to_le_bytes());
                eat(&self.runoff_mm[c][m].to_bits().to_le_bytes());
            }
            eat(&[self.koppen[c] as u8]);
        }
        h
    }

    /// How rough the ground is at the scale of a node (stage 5a3): each dry
    /// node's departure from the mean of its four side neighbours, on the dry
    /// land the hand-over neither cut, read again nor raised, off the
    /// planet's rivers, whose cells keep their floor (nor any node beside
    /// such a one); and apart on the land the planet itself has gentle, where
    /// the water's surface of the node's cell and its eight neighbours spans
    /// less than `relief_m` (all of them dry). There the planet is smooth at
    /// the scale of its cells, so whatever roughness a node shows is the
    /// reading's: read from the one cell under it, the ground steps from cell
    /// to cell in the beat of the two lattices, and a node departs by a share
    /// of a step; read smoothly, by the land's curvature only.
    pub fn speckle(&self, w: &Worn, relief_m: f64, off_m: f64) -> Speckle {
        let (fw, fh) = (self.fw, self.fh);
        let wt = &w.water;
        let plain = |k: usize| !self.sea[k] && self.lake[k] == NONE && self.cut_m[k] == 0.0 && self.reread_m[k] == 0.0 && self.raised_m[k] <= 0.01 && wt.q[self.cell[k] as usize] < w.river_q;
        let gentle = |c: usize| {
            let (mut lo, mut hi) = (wt.surface[c], wt.surface[c]);
            for &d in w.grid.neighbours(c).all().iter().chain(std::iter::once(&(c as u32))) {
                let d = d as usize;
                if w.sea[d] || wt.lake[d] != NONE {
                    return false;
                }
                (lo, hi) = (lo.min(wt.surface[d]), hi.max(wt.surface[d]));
            }
            hi - lo < relief_m
        };
        let mut out = Speckle::default();
        let (mut ss_g, mut ss_l) = (0.0f64, 0.0f64);
        let (mut off_g, mut off_l) = (0usize, 0usize);
        let mut cells: Vec<u32> = Vec::new();
        for j in 1..fh.saturating_sub(1) {
            for i in 1..fw.saturating_sub(1) {
                let k = j * fw + i;
                if !(j - 1..=j + 1).all(|y| (i - 1..=i + 1).all(|x| plain(y * fw + x))) {
                    continue;
                }
                let g = |k: usize| self.ground_m[k] as f64;
                let (e, wv, s, nv) = (g(k + 1), g(k - 1), g(k + fw), g(k - fw));
                let r = g(k) - (e + wv + s + nv) / 4.0;
                out.land += 1;
                ss_l += r * r;
                off_l += (r.abs() > off_m) as usize;
                if gentle(self.cell[k] as usize) {
                    out.gentle += 1;
                    ss_g += r * r;
                    off_g += (r.abs() > off_m) as usize;
                    cells.push(self.cell[k]);
                }
            }
        }
        let m = |a: f64, b: usize| if b > 0 { a / b as f64 } else { 0.0 };
        out.gentle_rms_m = m(ss_g, out.gentle).sqrt();
        out.gentle_off = m(off_g as f64, out.gentle);
        out.land_rms_m = m(ss_l, out.land).sqrt();
        out.land_off = m(off_l as f64, out.land);
        // the planet's own, at its own scale: each gentle cell measured against
        // its four side neighbours' mean, once a cell
        cells.sort_unstable();
        cells.dedup();
        let own: Vec<f64> = cells
            .iter()
            .map(|&c| {
                let nb = w.grid.neighbours(c as usize);
                let sides = nb.sides();
                wt.surface[c as usize] - sides.iter().map(|&d| wt.surface[d as usize]).sum::<f64>() / sides.len().max(1) as f64
            })
            .collect();
        out.planet_rms_m = (own.iter().map(|v| v * v).sum::<f64>() / own.len().max(1) as f64).sqrt();
        out
    }

    /// Each cell's mean ground over its land nodes, m, and its share of land.
    pub fn cell_ground(&self) -> Vec<(f32, f32)> {
        let f = self.frame.fine;
        (0..self.frame.w * self.frame.h)
            .map(|c| {
                let (x, y) = (c % self.frame.w, c / self.frame.w);
                let (mut sum, mut dry) = (0.0f64, 0usize);
                for j in 0..f {
                    for i in 0..f {
                        let k = (y * f + j) * self.fw + x * f + i;
                        if !self.sea[k] {
                            sum += self.ground_m[k].max(0.0) as f64;
                            dry += 1;
                        }
                    }
                }
                (if dry > 0 { (sum / dry as f64) as f32 } else { 0.0 }, dry as f32 / (f * f) as f32)
            })
            .collect()
    }

    /// What the area holds on the flat grid, as the area search counts it:
    /// its cells at least half land, each by its class and whether it is lowland.
    pub fn holds(&self) -> Holds {
        let ground = self.cell_ground();
        let mut classes = [0.0; 30];
        let mut low = [0.0; 30];
        let mut land = 0usize;
        for (c, &(h, share)) in ground.iter().enumerate() {
            if share < 0.5 {
                continue;
            }
            land += 1;
            let k = self.koppen[c] as usize;
            classes[k] += 1.0;
            if h < LOW_M {
                low[k] += 1.0;
            }
        }
        if land > 0 {
            for v in classes.iter_mut().chain(low.iter_mut()) {
                *v /= land as f64;
            }
        }
        Holds { land: land as f64 / ground.len() as f64, classes, low }
    }
}

/// Lowland of group A, land of group B and lowland of group C.
pub fn abc(h: &Holds) -> (f64, f64, f64) {
    (h.low_group(Group::A), h.group(Group::B), h.low_group(Group::C))
}

/// What the hand-over kept of the planet's area: the land, the coast, the
/// riches, the water and the climates, flat against the planet.
pub fn kept(w: &Worn, f: &Flat) -> Kept {
    let g = &w.grid;
    let wt = &w.water;
    let n = f.fw * f.fh;
    let node_km2 = m::powi(f.frame.dx_m() / 1000.0, 2);
    let mut out = Kept::default();
    // the planet's cells whose middles lie in the frame: the cells the points
    // read, and their neighbours
    let mut cand: Vec<u32> = f.globe_cells.iter().flat_map(|&c| g.neighbours(c as usize).all().to_vec()).chain(f.globe_cells.iter().copied()).collect();
    cand.par_sort_unstable();
    cand.dedup();
    let inside: Vec<bool> = cand.par_iter().map(|&c| f.holds_point(g.centre(c as usize))).collect();
    let cells: Vec<u32> = cand.iter().zip(&inside).filter(|v| *v.1).map(|v| *v.0).collect();
    // land and coast
    let (mut gl, mut ga) = (0.0, 0.0);
    let mut gcoast = 0usize;
    for &c in &cells {
        let cu = c as usize;
        let a = g.area_km2(cu);
        ga += a;
        if !w.sea[cu] {
            gl += a;
        }
        for &d in g.neighbours(cu).sides() {
            if w.sea[cu] != w.sea[d as usize] && d > c && cells.binary_search(&d).is_ok() {
                gcoast += 1;
            }
        }
    }
    let fl = (0..n).filter(|&k| !f.sea[k]).count();
    out.land = (fl as f64 / n as f64, gl / ga.max(1e-9));
    let mut fcoast = 0usize;
    for k in 0..n {
        let (i, j) = (k % f.fw, k / f.fw);
        if i + 1 < f.fw && f.sea[k] != f.sea[k + 1] {
            fcoast += 1;
        }
        if j + 1 < f.fh && f.sea[k] != f.sea[k + f.fw] {
            fcoast += 1;
        }
    }
    out.coast_km = (fcoast as f64 * f.frame.dx_m() / 1000.0, gcoast as f64 * g.cell_km());
    // the riches
    let (mut gland, mut fland) = (0.0f64, 0.0f64);
    let mut gnear = [0.0f64; 9];
    let mut fnear = [0.0f64; 9];
    for &c in &cells {
        let cu = c as usize;
        let a = g.area_km2(cu);
        if !w.sea[cu] {
            gland += a;
        }
        match f.globe_cells.binary_search(&c) {
            Ok(i) => {
                let r = f.globe_riches[i];
                for k in 0..9 {
                    out.riches[k].1 += r[k] as f64 * a;
                    if !w.sea[cu] && r[k] > 0 {
                        gnear[k] += a;
                    }
                }
            }
            Err(_) => out.lost.0 += 1,
        }
    }
    out.lost.1 = cells.len();
    for k in 0..n {
        if !f.sea[k] {
            fland += node_km2;
        }
        for r in 0..9 {
            out.riches[r].0 += f.riches[k][r] as f64 * node_km2;
            if !f.sea[k] && f.riches[k][r] > 0.0 {
                fnear[r] += node_km2;
            }
        }
    }
    for r in 0..9 {
        out.near[r] = (fnear[r] / fland.max(1e-9), gnear[r] / gland.max(1e-9));
    }
    // the rivers: the flat discharge against the planet's, and the courses
    let (mut nr, mut w10, mut w25, mut follow) = (0usize, 0usize, 0usize, 0usize);
    let mut ratios = Vec::new();
    for k in 0..n {
        if !f.is_river(k) {
            continue;
        }
        nr += 1;
        let gq = wt.q[f.cell[k] as usize] as f64;
        if gq > 0.0 {
            let rt = f.q[k] as f64 / gq;
            ratios.push(rt);
            if (rt - 1.0).abs() <= 0.10 {
                w10 += 1;
            }
            if (rt - 1.0).abs() <= 0.25 {
                w25 += 1;
            }
        }
        let r = f.rcv[k];
        if r == NONE {
            follow += 1;
            continue;
        }
        let rc = f.cell[r as usize];
        let mut cc = f.cell[k];
        let mut ok = rc == cc;
        for _ in 0..8 {
            if ok {
                break;
            }
            let nx = wt.rcv[cc as usize];
            if nx == NONE {
                break;
            }
            cc = nx;
            ok = cc == rc;
        }
        let to_sea = f.sea[r as usize] && wt.rcv[f.cell[k] as usize] != NONE && w.sea[wt.rcv[f.cell[k] as usize] as usize];
        if ok || to_sea {
            follow += 1;
        }
    }
    ratios.sort_by(|a, b| a.total_cmp(b));
    let med = if ratios.is_empty() { 0.0 } else { ratios[ratios.len() / 2] };
    out.rivers = (nr, w10 as f64 / nr.max(1) as f64, w25 as f64 / nr.max(1) as f64, med);
    out.follows = follow as f64 / nr.max(1) as f64;
    // what flows out of the frame's land, and in across its edge
    for k in 0..n {
        if f.sea[k] {
            continue;
        }
        let r = f.rcv[k];
        if r != NONE && f.sea[r as usize] {
            out.outflow.0 += f.q[k] as f64;
        } else if r == NONE && f.end[k] == END_EDGE {
            out.outflow.1 += f.q[k] as f64;
        } else if r == NONE {
            out.outflow.2 += f.q[k] as f64;
        }
    }
    for &c in &cells {
        let cu = c as usize;
        for &d in g.neighbours(cu).all() {
            let du = d as usize;
            if wt.rcv[du] == c && !w.sea[du] && cells.binary_search(&d).is_err() {
                out.inflow += wt.q[du] as f64;
            }
        }
    }
    out.holds = Some(f.holds());
    // the lakes
    let mut globe_lakes: Vec<u32> = cells.iter().filter_map(|&c| (wt.lake[c as usize] != NONE).then_some(wt.lake[c as usize])).collect();
    globe_lakes.sort_unstable();
    globe_lakes.dedup();
    let moved: Vec<f64> = f.lakes.iter().map(|l| (l.level_m - l.globe_level_m).abs()).collect();
    out.lakes = (f.lakes.len(), globe_lakes.len(), moved.iter().filter(|&&m| m > 0.01).count(), moved.iter().cloned().fold(0.0, f64::max));
    out
}
