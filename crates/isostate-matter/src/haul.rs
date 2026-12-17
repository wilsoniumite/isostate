//! Stage 2s: haulage between sites, as a price of a course's quantities.
//!
//! The core's ways are moving to a seam (`finder::Card` on the ways' branch)
//! where the way-finder hands over a way's physical quantities and a card
//! prices them. Haulage here has the same shape: a course between two places
//! (`Course`, from `course`, a plain search on the area's 2 km cells that
//! stands in for the core's finder) yields its length, the metres it climbs and
//! falls, its steepest grade, and its structures (the rivers it bridges, each
//! with its span); the price of carrying a tonne along it (`price`) is a
//! function of those quantities alone, by mode, with gravity entering through
//! the climbing and through the traction. What it would cost to build (the
//! earthworks and the bridges) is the seam stage 2's templates will plug into
//! (`build_hours`, None until then).
//!
//! **The numbers are the core's** (cited by name): a load of one unit of weight
//! carried over one unit of the path's cost (a 2 km cell of open lowland with
//! no road) takes `carriage::HANDS` = 0.015 / 4.49 = 0.00334 hand-months; a
//! hand-month is taken as 208 hours (26 days of 8), and a unit of weight as a
//! tonne. So the pack animal on open ground costs 0.347 hours a tonne-km. The
//! other modes are the core's path costs against open ground
//! (`transport.rs`): a road 0.45 (`ROAD_MULT[2]`), a canal 0.13
//! (`canals.cost`), the railway 0.07 (`RAIL_COST`), the sea 0.22 (`SEA_COST`);
//! a port costs 0.6 of a cell (`PORT_COST`) at each end and a railway's
//! station 0.4 (`haulage.handling`) at each end.
//!
//! **Climbing is physics where the core has a penalty.** On the level a load
//! is drawn against a resistance c_r times its weight; lifting it a metre takes
//! its whole weight over that metre. So a metre climbed costs what 1/c_r metres
//! on the level cost. The core's slope penalty (`SLOPE_K`, 8 cells of path a
//! unit of height of 1,500 m) is a metre climbed for 10.7 m of level road: c_r
//! of 0.094, which is taken for the pack animal. A cart on a road rolls with
//! 0.03 (iron tyres on a metalled road, a stated round number), a train with
//! 0.002 (steel on steel). Going down costs a third of going up for a beast
//! (holding the load back), nothing for a train. A canal climbs by locks: a
//! metre of lockage costs as much as 0.079 cells of level canal
//! (`LIFT_CELLS`), whatever the gravity. Ships do not climb.
//!
//! **Gravity.** A beast or an engine is limited by traction: on the level the
//! load it can draw goes as 1/(c_r g), and a climb takes m g h. So the share of a
//! land mode's level price that is traction, and all of its climbing, scale
//! with g; the rest (the driver's time, the loading) does not. The shares are
//! stated: seven tenths for the pack and the cart, half for the train; a boat
//! is drawn against the water's drag, not its weight, and does not scale.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::sites_land::Land;

/// Hours a hand-month, and the core's hands a unit of weight over a unit of the path's cost.
pub const HOURS_A_MONTH: f64 = 208.0;
pub const CORE_HANDS: f64 = 0.015 / 4.49;
/// The core's path costs against open lowland with no road.
pub const ROAD: f64 = 0.45;
pub const CANAL: f64 = 0.13;
pub const RAIL: f64 = 0.07;
pub const SEA: f64 = 0.22;
pub const PORT: f64 = 0.6;
pub const STATION: f64 = 0.4;
/// The core's cell, km, and a metre of lockage as cells of level canal: James
/// Geddes priced the Black River Canal of New York (1825) at $5,000 a mile of
/// canal and $150 a foot of lift (Whitford, "History of the Canal System of
/// the State of New York", 1906, chapter IX), so a metre is 0.0792 cells.
pub const CELL_KM: f64 = 2.0;
pub const LIFT_CELLS: f64 = 0.079;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mode {
    Pack,
    Cart,
    Canal,
    Rail,
    Sea,
}

impl Mode {
    pub const ALL: [Mode; 5] = [Mode::Pack, Mode::Cart, Mode::Canal, Mode::Rail, Mode::Sea];
    pub fn name(self) -> &'static str {
        match self {
            Mode::Pack => "pack",
            Mode::Cart => "cart",
            Mode::Canal => "canal",
            Mode::Rail => "rail",
            Mode::Sea => "sea",
        }
    }
    /// The path cost a km against open ground (the core's), the traction coefficient (None: does not
    /// climb by traction), the share of the level price that is traction, the handling at each end in
    /// cells of path.
    pub fn rates(self) -> (f64, Option<f64>, f64, f64) {
        match self {
            Mode::Pack => (1.0, Some(0.094), 0.7, 0.0),
            Mode::Cart => (ROAD, Some(0.03), 0.7, 0.0),
            Mode::Canal => (CANAL, None, 0.0, 0.0),
            Mode::Rail => (RAIL, Some(0.002), 0.5, STATION),
            Mode::Sea => (SEA, None, 0.0, PORT),
        }
    }
}

/// Hours a tonne over one unit of the core's path cost.
pub fn hours_a_path_unit() -> f64 {
    CORE_HANDS * HOURS_A_MONTH
}

/// A course: what the finder hands over.
#[derive(Clone, Debug, Default)]
pub struct Course {
    pub length_km: f64,
    pub up_m: f64,
    pub down_m: f64,
    /// The steepest step, rise over run.
    pub steepest: f64,
    /// The rivers crossed, each the span of its bridge, m.
    pub bridges: Vec<f32>,
    /// The cells it passes, in order.
    pub cells: Vec<u32>,
    /// By sea (the cells are sea cells and the quantities of climbing nought).
    pub by_sea: bool,
}

/// What hauling costs: the world's gravity, whether climbing is priced (the knob that sets the
/// roughness's share: off, a climb costs nothing), and the modes allowed.
#[derive(Clone, Debug)]
pub struct Haulage {
    pub g: f64,
    pub climb: bool,
    pub modes: Vec<Mode>,
}

impl Haulage {
    /// Hours to carry a tonne along a course by a mode; None if the mode cannot take it.
    pub fn price(&self, c: &Course, mode: Mode) -> Option<f64> {
        if c.by_sea != (mode == Mode::Sea) {
            return None;
        }
        let (rate, cr, traction, handling) = mode.rates();
        let gr = self.g / 9.81;
        let level = rate * c.length_km / CELL_KM * (traction * gr + 1.0 - traction);
        let climb = if !self.climb {
            0.0
        } else if mode == Mode::Canal {
            rate * LIFT_CELLS * (c.up_m + c.down_m)
        } else if let Some(cr) = cr {
            let down = if mode == Mode::Rail { 0.0 } else { c.down_m / 3.0 };
            rate * (c.up_m + down) / 1000.0 / cr / CELL_KM * gr
        } else {
            0.0
        };
        Some((level + climb + 2.0 * handling) * hours_a_path_unit())
    }

    /// The cheapest allowed mode for a course, and its hours a tonne.
    pub fn best(&self, c: &Course) -> Option<(Mode, f64)> {
        self.modes.iter().filter_map(|&m| self.price(c, m).map(|h| (m, h))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// What building the way would cost, hours: the seam where stage 2's templates of earthworks and
/// bridges will plug in. None until then.
pub fn build_hours(_c: &Course, _mode: Mode) -> Option<f64> {
    None
}

/// The eight neighbours of a cell on a w × h grid, with the step's length in cells.
fn neighbours(w: usize, h: usize, c: usize) -> impl Iterator<Item = (usize, f64)> {
    let (x, y) = ((c % w) as i64, (c / w) as i64);
    [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].into_iter().filter_map(move |(dx, dy)| {
        let (nx, ny) = (x + dx, y + dy);
        if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
            None
        } else {
            Some(((ny as usize) * w + nx as usize, if dx != 0 && dy != 0 { std::f64::consts::SQRT_2 } else { 1.0 }))
        }
    })
}

/// The cost the search minimises for a step on land: the course priced as a pack animal's or a
/// cart's (by the traction coefficient `cr`), climbing as the haulage prices it.
fn step_cost(land: &Land, a: usize, b: usize, len_cells: f64, cr: f64, climb: bool) -> f64 {
    let dh = (land.ground_m[b] - land.ground_m[a]) as f64;
    let km = len_cells * land.cell_km;
    let c = if climb { if dh > 0.0 { dh / 1000.0 / cr } else { -dh / 3000.0 / cr } } else { 0.0 };
    km + c
}

/// A search from one cell over the land (or the sea), returning each cell's least cost and the
/// cell it was reached from.
pub fn search(land: &Land, from: usize, by_sea: bool, cr: f64, climb: bool) -> (Vec<f64>, Vec<u32>) {
    let n = land.cells();
    let mut dist = vec![f64::INFINITY; n];
    let mut prev = vec![u32::MAX; n];
    let ok = |c: usize| if by_sea { land.sea[c] >= 0.5 } else { land.is_land(c) };
    let mut heap = BinaryHeap::new();
    dist[from] = 0.0;
    heap.push(Reverse((0u64, from)));
    while let Some(Reverse((dk, a))) = heap.pop() {
        let d = f64::from_bits(dk);
        if d > dist[a] {
            continue;
        }
        for (b, len) in neighbours(land.w, land.h, a) {
            if !ok(b) {
                continue;
            }
            let nd = d + if by_sea { len * land.cell_km } else { step_cost(land, a, b, len, cr, climb) };
            if nd < dist[b] {
                dist[b] = nd;
                prev[b] = a as u32;
                heap.push(Reverse((nd.to_bits(), b)));
            }
        }
    }
    (dist, prev)
}

/// The course to `to` from a search's predecessors, with its quantities.
pub fn trace(land: &Land, prev: &[u32], from: usize, to: usize, by_sea: bool) -> Option<Course> {
    let mut cells = vec![to as u32];
    let mut c = to;
    while c != from {
        let p = prev[c];
        if p == u32::MAX {
            return None;
        }
        c = p as usize;
        cells.push(c as u32);
    }
    cells.reverse();
    let mut out = Course { cells, by_sea, ..Default::default() };
    for w in out.cells.windows(2) {
        let (a, b) = (w[0] as usize, w[1] as usize);
        let (ax, ay) = land.xy(a);
        let (bx, by) = land.xy(b);
        let km = (ax - bx).hypot(ay - by);
        out.length_km += km;
        if !by_sea {
            let dh = (land.ground_m[b] - land.ground_m[a]) as f64;
            if dh > 0.0 {
                out.up_m += dh;
            } else {
                out.down_m -= dh;
            }
            out.steepest = out.steepest.max(dh.abs() / (km * 1000.0));
            if land.river_w_m[b] > 5.0 && land.river_w_m[a] < land.river_w_m[b] {
                out.bridges.push(land.river_w_m[b]);
            }
        }
    }
    Some(out)
}
