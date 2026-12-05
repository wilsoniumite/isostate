//! Courses: which ways the carts wore, where each passes through its cells
//! and the course it runs between them, kept by the simulation
//! (`docs/rules/courses.md`). It only watches: nothing in the economy
//! reads it. The squares (`squares.rs`) turn to it, and the record keeps it.
//!
//! - **Which ways exist.** The viewer has drawn a road between two cells only
//!   where carts wore one since 26 November 2026 (its `network::drawn_links`).
//!   The same rule runs here, on the same numbers at the same moment of the
//!   year: a link between two squares of made road is worn when it has carried
//!   `WORN_WEIGHT` or more by cart in `WORN_YEARS` of the last `WORN_WINDOW`
//!   years (a year of `WORN_HEAVY` counting `HEAVY_COUNTS`; in the record's
//!   first years, in every year so far), goes back to grass after
//!   `WORN_WINDOW` years in which it never did, and a trunk road's or a
//!   bypass's link stands while `road_segments`' rule joins it. The weight is
//!   read as the record's byte keeps it (`traffic::goods_byte`), so that the
//!   two agree to the link.
//! - **A cell's place.** The ways through a cell pass at one place, chosen the
//!   year the first of them reaches it and never moved after (`place`). A
//!   town's cell keeps its meeting place, where its market and its streets are
//!   drawn. Elsewhere the ground chooses: a spot of the cell that is dry, not
//!   on a river's band, not steep, where the ways that meet there that year run
//!   cheapest to the places at their other ends, leaning a little toward the
//!   meeting place.
//! - **A link's course.** Found the year the link is first drawn, over the
//!   ground between its two places (`seek`), over squares of 125 m, pulled
//!   taut: a lane by what hauling over it costs a carter (the carter's way), a
//!   turnpike or trunk road by what building it and hauling over it cost (the
//!   builder's way), its formation graded and kept. A road that rises a level
//!   seeks its course again, and a trunk road the treasury paid for is laid on
//!   the course it paid for (`price_trunk`, `plan`); a road that went back to
//!   grass and is worn again comes back on its course.
//!
//! The island's roads are older than the record: as the run opens (`open`)
//! the made roads that stand are given their places and courses, so that the
//! squares of 1750 line them; the years after go by the carts.
//!
//! What it writes for the record and a live game is a log of each year's
//! changes (`tell`, `encode_year`): the places chosen, the courses found and
//! the links drawn and no longer drawn.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::crossings::{self, Fine, OnLand};
use crate::params::Params;
use crate::state::State;
use crate::traffic;

/// The switch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CourseParams {
    /// The simulation keeps which ways the carts wore, each cell's place and
    /// each way's course, and the squares face them.
    pub enabled: bool,
    /// The squares a way is found over take the sea from the land's nodes: a
    /// square is standing water where the node nearest it is under the sea,
    /// which is where the picture draws the shore (halfway from a node of the
    /// sea to one of the land), as a lake's squares always were. Off, a
    /// square is the sea's only where the smooth surface through the nodes
    /// is under it, which beside a steep coast is a strip far narrower than
    /// the sea drawn, and a way is laid across a bay as over low ground
    /// (docs/rules/courses.md, "The sea's squares"). Read on a piece of a
    /// globe only: the island maker's land is frozen.
    pub nodes_sea: bool,
}

impl Default for CourseParams {
    /// Off: what the port runs with.
    fn default() -> CourseParams {
        CourseParams { enabled: false, nodes_sea: false }
    }
}

impl CourseParams {
    /// The game's courses.
    pub fn game() -> CourseParams {
        CourseParams { enabled: true, nodes_sea: true }
    }
}

/// The builder's way's numbers (their sources are on docs/rules/courses.md,
/// "The builder's way"). Hand-months to loosen and
/// load a cubic metre of common earth by hand: 5 m3 a man-day (Gillespie
/// 1847 and the FAO's manual), 22 working days a month.
const EARTH: f32 = 1.0 / 110.0;
/// A cutting's and a bank's side slope, across to up (Gillespie 1847: common
/// earth "1 1/2 to 1", the safer of his two for cuttings, the first of his two for banks).
const SIDE: f32 = 1.5;
/// A built way's formation width, metres, by kind: a turnpike's 22 feet of
/// stone (Gillespie 1847), a trunk road's 40 feet of carriageway (Hansard, 1929).
const WIDTH: [f32; 3] = [0.0, 6.7, 12.2];
/// The levels the grader tries lie this far apart, metres: a grid, not a price.
const RES: f32 = 0.25;

/// The carter's way's four numbers (their sources are on docs/rules/courses.md,
/// "The carter's way"). Rolling resistance as a share
/// of the load: a worn way (the middle of the earth road's 50 to 200 lb a
/// ton, Byrne 1917, Table I), open ground (its worst end), and wet ground
/// (twice open: Baker's muddy road against a spongy one).
const R_WAY: f32 = 1.0 / 20.0;
const R_OPEN: f32 = 1.0 / 10.0;
const R_WET: f32 = 1.0 / 5.0;
/// Where a link's two places lie across standing water with no way round in
/// its box (a ferry), each square of water costs this: not a price, but
/// enough to outweigh any way over the land of a box, so that the course
/// crosses as little water as it can.
const FERRY: f32 = 1000.0;
/// The steepest a cart takes, rise over run: a horse on a grade of 15 per
/// cent "is less strong than three" men (Byrne 1917). Refused, not priced.
const CART_LIMIT: f32 = 0.15;

/// A square's ground as the carter's way reads it (`Patch::ground`).
const OPEN: u8 = 0;
const WET: u8 = 1;
const WATER_SQ: u8 = 2;

// ---------------------------------------------------------------- the viewer's numbers

/// What a link must carry by cart in a year for that year to wear it (the
/// viewer's `network::WORN_WEIGHT`).
pub const WORN_WEIGHT: f32 = 1500.0;
/// In how many years of the last `WORN_WINDOW` (`network::WORN_YEARS`, `WORN_WINDOW`).
pub const WORN_YEARS: u32 = 10;
pub const WORN_WINDOW: u32 = 20;
/// A worn link goes back to grass once fewer than this many of the last
/// `WORN_WINDOW` years wore it (`network::WORN_FADE`).
pub const WORN_FADE: u32 = 1;
/// A year of this much counts `HEAVY_COUNTS` (`network::WORN_HEAVY`, `HEAVY_COUNTS`).
pub const WORN_HEAVY: f32 = 40_000.0;
pub const HEAVY_COUNTS: u32 = 5;

/// A point's unit: 1/256 of a cell (7.8 m). Places and courses are kept in it,
/// so the state, the record and a live game hold the same numbers.
pub const UNIT: f32 = 256.0;
/// Squares to a cell's side, as the squares and the viewer's search have them.
const FINE: usize = 16;

/// The kinds of road a course is found for (the viewer's `road_ground::Kind`).
pub const LANE: u8 = 0;
pub const TURNPIKE: u8 = 1;
pub const TRUNK: u8 = 2;
pub const KINDS: [&str; 3] = ["lane", "turnpike", "trunk"];

/// The steepest a built road climbs, as 1 in this (the viewer's ruling
/// grades): a turnpike 1 in 20, a trunk road 1 in 25.
fn ruling(kind: u8) -> f32 {
    if kind == TRUNK { 25.0 } else { 20.0 }
}

/// A town's ground that is neither of the link's own cells, for each cell of length.
const TOWN: f32 = 6.0;
/// How far round the straight line between its places a way may stray, in cells.
const PAD: f32 = 0.4;
/// Metres to a cell's side.
const CELL_M: f32 = 2000.0;
/// Below this a spot is too low to build on (`crossings::DRY_M`).
const DRY_M: f32 = 1.8;

/// The sixteen steps a way may take from a square (the viewer's `road_ground::STEPS`).
const STEPS: [(isize, isize); 16] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (2, 1), (2, -1), (-2, 1), (-2, -1), (1, 2), (1, -2), (-1, 2), (-1, -2)];

// ---------------------------------------------------------------- the book

/// One link's course: from the place of the link's own cell (`c` of `c * 4 + slot`)
/// to the place of its neighbour, in `UNIT`s.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Course {
    /// The year it was found (the year before the record's first for a road of the opening).
    pub year: i16,
    /// The kind it was found for (`LANE`, `TURNPIKE`, `TRUNK`), the link's that year.
    pub kind: u8,
    /// Its points, the two places first and last, `[x, y]` in `UNIT`s.
    pub pts: Vec<[u16; 2]>,
    /// A turnpike's or trunk road's formation's level at each point, in
    /// decimetres above the sea (the builder's way). Empty for a lane.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<i16>,
}

/// What the builder's way found for one built course: the
/// search's sum beside the grader's bill, for the course kept and the two it
/// was weighed against.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bill {
    pub link: u32,
    pub year: i16,
    pub kind: u8,
    /// Its length, km; the weight its link carried last year.
    pub km: f32,
    pub weight: f32,
    /// The search's sum and the grader's bill, hand-months: of the course the
    /// search found (its sum, and its bill read back at the levels the search
    /// carried to its corners: the same, but for the order of the adding), of
    /// the straight line, and of the course the link kept before (a lane's,
    /// or a turnpike's where a trunk road is sought) regraded (NaN where there
    /// is none, or the line is refused); for the last two the sum is the
    /// bill, read by the same rule.
    pub sum: [f32; 3],
    pub bill: [f32; 3],
    /// The earth the kept course moves, m3, and the part of its bill that is earth, hand-months.
    pub earth: f32,
    /// Which of the three was kept (0 the found, 2 the course kept before
    /// where it bills less: the search is bound by its bill; 1 the straight
    /// line only where the found is not graded).
    pub kept: u8,
    /// What building the kept course costs, hand-months: its surface for its
    /// length over land and its earth (the bill less the haul, the town's
    /// price and the ferry's, which choose a course and are not paid to build one).
    pub build: f32,
    /// No way in the box climbs from one end to the other at the ruling
    /// grade, and the course was found at the least grade at which the straight
    /// line climbs it.
    pub steep_ends: bool,
}

/// The builder's way's prices for the year, in hand-months
/// a km, by kind: the surface, and the haul for each unit of weight carried a year.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BuildPrices {
    pub surface: [f32; 3],
    pub haul: [f32; 3],
}

/// One cell's ground as a way finds it, square by square.
#[derive(Clone, Debug)]
struct Patch {
    /// metres above the sea at the square's middle
    metres: [f32; FINE * FINE],
    /// a river's water within reach
    river: [bool; FINE * FINE],
    /// open, wet (marsh, or under `DRY_M`) or standing water (`OPEN`, `WET`, `WATER_SQ`)
    ground: [u8; FINE * FINE],
}

/// Everything the courses keep. Empty while the switch is off.
#[derive(Clone, Debug, Default)]
pub struct CourseBook {
    /// By link (`c * 4 + slot`): the last 32 years, worn and worn heavily, the latest lowest.
    bits: Vec<u32>,
    heavy: Vec<u32>,
    /// By link: worn now.
    pub worn: Vec<bool>,
    /// By link: drawn this year (worn, or a state's road `road_segments` joins).
    pub drawn: Vec<bool>,
    /// By link: the year it was first drawn, 0 never.
    pub first: Vec<i16>,
    /// Years gone through, from the record's first.
    pub through: usize,
    /// By cell: its place in `UNIT`s, and the year it was chosen (0: none yet).
    pub place: Vec<[u16; 2]>,
    pub placed: Vec<i16>,
    /// By link: its course, once found.
    pub courses: BTreeMap<u32, Course>,
    /// By cell: the straight lengths of the kept courses that come within half
    /// a cell of it, in cells (what the squares face).
    pub near: Vec<Vec<[f32; 4]>>,
    /// By cell: the ground, read the first time a way needs it.
    patches: Vec<Option<Box<Patch>>>,
    /// The squares take the sea from the land's nodes (`CourseParams::nodes_sea`,
    /// on a piece of a globe): set as the book is started, before any ground is read.
    nodes_sea: bool,
    /// By cell: the river lengths within reach of it, with their half widths, in cells.
    rivers: Vec<Vec<[f32; 5]>>,
    /// What the log has told: each link drawn, the places and courses told.
    told_drawn: Vec<bool>,
    new_places: Vec<u32>,
    new_courses: Vec<u32>,
    /// The log of the last year's end (`encode_year`).
    pub log: Vec<u8>,
    /// Year's ends logged so far.
    pub told: u64,
    /// Seconds spent finding places and courses, and how many were found (for the measure).
    pub found: (usize, usize),
    /// Corners the true line dropped from the courses found (for the measure).
    pub dropped: usize,
    /// By square of the whole map (`FINE` to a cell's side, row by row):
    /// worn, a kept course passes over it (the carter's way).
    worn_sq: Vec<bool>,
    /// Courses found whose way over the squares touched the edge of its box
    /// (for the measure), and courses for which the carter's way found no way
    /// within its refusals: sought again with the cart's limit lifted
    /// (`lifted.0`), and with standing water crossed as little as can be (`lifted.1`).
    pub edge: usize,
    pub lifted: (usize, usize),
    /// The builder's way's prices this year.
    pub prices: BuildPrices,
    /// By link: the kept built course's formation,
    /// `[x, y, level]` (cells, cells, metres) at each of the grader's samples:
    /// the earth moved that stays moved.
    pub made: BTreeMap<u32, Vec<[f32; 3]>>,
    /// Every built course found, its search's sum beside its bill.
    pub bills: Vec<Bill>,
    /// The trunk road's bill: by link, the trunk road's course
    /// priced this year (`priced_year`) for the treasury's reckoning
    /// (`price_trunk`), and the courses it put in hand, laid as they were
    /// paid for when their links open (`plan`).
    pub priced: BTreeMap<u32, Planned>,
    pub priced_year: i64,
    pub planned: BTreeMap<u32, Planned>,
    /// By kind (`LANE`, `TURNPIKE`, `TRUNK`), what finding courses took (for the measure).
    pub searched: [Searched; 3],
    /// The trunk road's searches, kept for the next reckoning.
    pub memo: Memo,
    /// Every built way searched in full each time, as the search was before
    /// it was made quicker: no memo, no price bracket, no quick search's guess, and each step
    /// carried on its own (`carry`, not `carry_step`'s shared rows). Nothing
    /// sets it but a test, which plays an island both ways and finds the same
    /// courses (tests/courses.rs).
    pub plain: bool,
}

/// What finding the courses of one kind took: the links sought, the levels
/// the builder's search carried from its squares, and the seconds on the clock.
/// Its print leaves the seconds out, so two plays of one island print alike.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Searched {
    pub links: usize,
    pub states: u64,
    pub secs: f64,
    /// Links laid again from the trunk road's memo, unsought (`Memo`).
    pub remembered: usize,
    /// Links laid on the way found at the prices on either side of this
    /// year's, unsought (`Remembered::seen`).
    pub bracketed: usize,
}

impl std::fmt::Debug for Searched {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Searched").field("links", &self.links).field("states", &self.states).field("remembered", &self.remembered).field("bracketed", &self.bracketed).finish()
    }
}

/// A trunk road's course found and billed before it is built.
#[derive(Clone, Debug)]
pub struct Planned {
    pub course: Course,
    /// Its formation at the grader's samples (`CourseBook::made`), and its bill.
    pub samples: Vec<[f32; 3]>,
    pub bill: Bill,
}

impl CourseBook {
    /// Whether the book is kept in this run.
    pub fn kept(&self) -> bool {
        !self.place.is_empty()
    }

    /// A place or a course's point in cells.
    pub fn at(p: [u16; 2]) -> (f32, f32) {
        (p[0] as f32 / UNIT, p[1] as f32 / UNIT)
    }

    /// The place of cell c in cells, if it has one.
    pub fn place_of(&self, c: usize) -> Option<(f32, f32)> {
        (self.placed.get(c).copied().unwrap_or(0) != 0).then(|| CourseBook::at(self.place[c]))
    }
}

fn start_book(st: &mut State, P: &Params) {
    let (N, W, H) = (st.N, st.world.W, st.world.H);
    let mut rivers: Vec<Vec<[f32; 5]>> = vec![Vec::new(); N];
    if let Some(lf) = st.world.landform.as_deref() {
        for r in &lf.rivers {
            for i in 1..r.x.len() {
                // drawn from a cubic metre a second, and above the tide (below it the tideway is water)
                if r.flow[i] < crossings::MIN_FLOW || r.level[i] <= 0.0 {
                    continue;
                }
                let half = 0.5 * r.width[i] / CELL_M + 0.05;
                let s = [r.x[i - 1], r.y[i - 1], r.x[i], r.y[i], half];
                let (x0, x1) = ((s[0].min(s[2]) - half).floor() as isize, (s[0].max(s[2]) + half).floor() as isize);
                let (y0, y1) = ((s[1].min(s[3]) - half).floor() as isize, (s[1].max(s[3]) + half).floor() as isize);
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
                            rivers[y as usize * W + x as usize].push(s);
                        }
                    }
                }
            }
        }
    }
    st.wc = CourseBook {
        bits: vec![0; N * 4],
        heavy: vec![0; N * 4],
        worn: vec![false; N * 4],
        drawn: vec![false; N * 4],
        first: vec![0; N * 4],
        place: vec![[0, 0]; N],
        placed: vec![0; N],
        near: vec![Vec::new(); N],
        patches: vec![None; N],
        nodes_sea: P.courses.nodes_sea && P.land.globe.enabled,
        rivers,
        told_drawn: vec![false; N * 4],
        ..CourseBook::default()
    };
}

/// Whether the rule acts in this run: it is on, the run keeps its traffic, and
/// the island is the new land (whose heights and rivers the courses read).
pub fn active(st: &State, P: &Params) -> bool {
    P.courses.enabled && P.traffic.enabled && st.world.landform.is_some()
}

// ---------------------------------------------------------------- the ground

fn seg_dist(px: f32, py: f32, s: &[f32]) -> f32 {
    let (dx, dy) = (s[2] - s[0], s[3] - s[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((px - s[0]) * dx + (py - s[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (px - s[0] - t * dx).hypot(py - s[1] - t * dy)
}

/// For each square of the box `(x0, y0, x1, y1)` (in squares of the map), the
/// pieces of `made` that come within `ON_WAY` of some spot of it.
fn index_made(made: &[[f32; 6]], (x0, y0, x1, y1): (isize, isize, isize, isize)) -> Vec<Vec<u32>> {
    let f = FINE as f32;
    let nx = (x1 - x0 + 1) as usize;
    let mut at = vec![Vec::new(); nx * (y1 - y0 + 1) as usize];
    let reach = ON_WAY + 0.75 / f;
    for (k, s) in made.iter().enumerate() {
        let sx0 = (((s[0].min(s[3]) - reach) * f).floor() as isize).max(x0);
        let sx1 = (((s[0].max(s[3]) + reach) * f).floor() as isize).min(x1);
        let sy0 = (((s[1].min(s[4]) - reach) * f).floor() as isize).max(y0);
        let sy1 = (((s[1].max(s[4]) + reach) * f).floor() as isize).min(y1);
        for sy in sy0..=sy1 {
            for sx in sx0..=sx1 {
                let (px, py) = ((sx as f32 + 0.5) / f, (sy as f32 + 0.5) / f);
                if seg_dist(px, py, &[s[0], s[1], s[3], s[4]]) <= reach {
                    at[(sy - y0) as usize * nx + (sx - x0) as usize].push(k as u32);
                }
            }
        }
    }
    at
}

/// The level of a kept built course's formation at a spot in cells, where
/// the nearest of the pieces `near` (of `made`, `[x0, y0, z0, x1, y1, z1]`)
/// passes within `ON_WAY` of it: read on that piece, straight between its
/// two samples. The first of equally near pieces.
fn made_level(made: &[[f32; 6]], near: &[u32], x: f32, y: f32) -> Option<f32> {
    let mut best: Option<(f32, f32)> = None;
    for &k in near {
        let s = &made[k as usize];
        let (dx, dy) = (s[3] - s[0], s[4] - s[1]);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 { (((x - s[0]) * dx + (y - s[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let d = (x - s[0] - t * dx).hypot(y - s[1] - t * dy);
        if d <= ON_WAY && best.map_or(true, |b| d < b.0) {
            best = Some((d, (1.0 - t) * s[2] + t * s[5]));
        }
    }
    best.map(|b| b.1)
}

fn patch(st: &State, rivers: &[[f32; 5]], c: usize) -> Patch {
    let w = st.world.W;
    let lf = st.world.landform.as_deref().expect("the new land");
    let l = OnLand { lf, w, h: st.world.H };
    let (cx, cy) = ((c % w) as f32, (c / w) as f32);
    let mut p = Patch { metres: [0.0; FINE * FINE], river: [false; FINE * FINE], ground: [OPEN; FINE * FINE] };
    for k in 0..FINE * FINE {
        let (x, y) = (cx + ((k % FINE) as f32 + 0.5) / FINE as f32, cy + ((k / FINE) as f32 + 0.5) / FINE as f32);
        let m = crossings::metres_at(&l, x, y);
        let n = crossings::node_at(&l, x, y);
        // (the sea's squares by the nodes, `CourseParams::nodes_sea`: the node nearest is under the sea)
        let sea = st.wc.nodes_sea && lf.height[n] <= 0.0;
        p.ground[k] = if m <= 0.0 || sea || l.lake(n) > 0 {
            WATER_SQ
        } else if m < DRY_M || l.wet(n) >= 2 {
            WET
        } else {
            OPEN
        };
        p.metres[k] = m;
        p.river[k] = rivers.iter().any(|s| seg_dist(x, y, s) <= s[4]);
    }
    p
}

/// The ground of every cell a box of the map touches, read if it has not been.
fn know(st: &mut State, lo: (f32, f32), hi: (f32, f32)) {
    let (w, h) = (st.world.W, st.world.H);
    let (x0, x1) = (lo.0.floor().max(0.0) as usize, (hi.0.floor().max(0.0) as usize).min(w - 1));
    let (y0, y1) = (lo.1.floor().max(0.0) as usize, (hi.1.floor().max(0.0) as usize).min(h - 1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let c = y * w + x;
            if st.wc.patches[c].is_none() {
                let p = patch(st, &st.wc.rivers[c], c);
                st.wc.patches[c] = Some(Box::new(p));
            }
        }
    }
}

/// The ground at a square of the whole map (`FINE` to a cell's side): its
/// metres, whether a river is there, and its cell. The cell's ground must be
/// known (`know`).
fn square_at(b: &CourseBook, w: usize, sx: usize, sy: usize) -> (f32, bool, usize) {
    let c = (sy / FINE) * w + sx / FINE;
    let k = (sy % FINE) * FINE + sx % FINE;
    let p = b.patches[c].as_deref().expect("the ground is known");
    (p.metres[k], p.river[k], c)
}

/// The ground of a square of the whole map as a way reads it
/// (`OPEN`, `WET`, `WATER_SQ`; a river's band is wet). The cell's ground must be known.
fn ground_at(b: &CourseBook, w: usize, sx: usize, sy: usize) -> u8 {
    let c = (sy / FINE) * w + sx / FINE;
    let k = (sy % FINE) * FINE + sx % FINE;
    let p = b.patches[c].as_deref().expect("the ground is known");
    if p.ground[k] == OPEN && p.river[k] { WET } else { p.ground[k] }
}

/// A square's rolling resistance against a worn way's (the carter's way):
/// worn 1, open 2, wet 4, standing water refused (infinite); where the way
/// must cross water (`lift` 2), water is `FERRY`.
fn resistance(ground: u8, worn: bool, lift: u8) -> f32 {
    match ground {
        WATER_SQ if lift < 2 => f32::INFINITY,
        WATER_SQ => FERRY,
        WET => R_WET / R_WAY,
        _ if worn => 1.0,
        _ => R_OPEN / R_WAY,
    }
}

/// How far from a kept course's line a spot is on it, in cells: half a
/// square, so that a square is worn where its middle lies no further from
/// the line than from its own edge.
const ON_WAY: f32 = 0.5 / FINE as f32;

/// Marks as worn the squares whose middles lie on a course's straight
/// lengths (within `ON_WAY`).
fn wear_course(b: &mut CourseBook, w: usize, h: usize, pts: &[[u16; 2]]) {
    let (fw, fh) = (w * FINE, h * FINE);
    if b.worn_sq.len() != fw * fh {
        return;
    }
    let f = FINE as f32;
    for pair in pts.windows(2) {
        let (p, q) = (CourseBook::at(pair[0]), CourseBook::at(pair[1]));
        let seg = [p.0, p.1, q.0, q.1];
        let (x0, x1) = (((p.0.min(q.0) * f) as usize).saturating_sub(1), (((p.0.max(q.0) * f) as usize) + 1).min(fw - 1));
        let (y0, y1) = (((p.1.min(q.1) * f) as usize).saturating_sub(1), (((p.1.max(q.1) * f) as usize) + 1).min(fh - 1));
        for sy in y0..=y1 {
            for sx in x0..=x1 {
                if seg_dist((sx as f32 + 0.5) / f, (sy as f32 + 0.5) / f, &seg) <= ON_WAY {
                    b.worn_sq[sy * fw + sx] = true;
                }
            }
        }
    }
}

/// The worn squares of every kept course, laid the first time they are needed.
fn ensure_worn(st: &mut State) {
    let (w, h) = (st.world.W, st.world.H);
    if st.wc.worn_sq.len() == w * FINE * h * FINE {
        return;
    }
    st.wc.worn_sq = vec![false; w * FINE * h * FINE];
    let all: Vec<Vec<[u16; 2]>> = st.wc.courses.values().map(|c| c.pts.clone()).collect();
    for pts in &all {
        wear_course(&mut st.wc, w, h, pts);
    }
}

#[derive(PartialEq)]
struct Reach(f32, u32);
impl Eq for Reach {}
impl Ord for Reach {
    fn cmp(&self, other: &Reach) -> std::cmp::Ordering {
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}
impl PartialOrd for Reach {
    fn partial_cmp(&self, other: &Reach) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The squares round two places as a way of one kind finds them (`seek`):
/// in a box `PAD` round the two, and what hauling and building over them cost.
struct Field {
    x0: isize,
    y0: isize,
    x1: isize,
    y1: isize,
    nx: usize,
    ny: usize,
    /// What hauling over the box costs (the carter's way).
    carter: Carter,
    /// What building a turnpike or a trunk road costs (the builder's way); None for a lane.
    build: Option<BuildStep>,
    /// The kept built courses' formations about the box, `[x0, y0, z0, x1, y1, z1]`
    /// between two of their samples (cells and metres), and for each square
    /// of the box those that come within `ON_WAY` of it (`Field::ground_at`).
    made: Vec<[f32; 6]>,
    made_at: Vec<Vec<u32>>,
    /// Searched in full, as `CourseBook::plain` asks.
    plain: bool,
    /// A trunk road's link: the squares of the way its last search found
    /// (`Memo`), to guess the bound by; empty where there is none.
    along: Vec<(isize, isize)>,
}

/// A built way's prices in the box (the builder's way), in hand-months.
#[derive(Clone, Copy, Debug)]
struct BuildStep {
    /// a cell of length: its surface and its haul, and its surface alone
    lp: f32,
    surface: f32,
    /// its formation's width, metres, and the rise a metre of length its ruling grade allows
    b: f32,
    g: f32,
}

/// The box as the carter's way prices it.
struct Carter {
    /// each square's rolling resistance against a worn way's (`resistance`),
    /// and the same as though no way were worn there
    rr: Vec<f32>,
    open: Vec<f32>,
    /// the kept courses' straight lengths about the box, in cells: a spot
    /// within `ON_WAY` of one is on a worn way (the straight lines read it so)
    segs: Vec<[f32; 4]>,
    /// a town's ground that is neither of the link's own cells, for each cell of length
    town: Vec<f32>,
    /// the ground's metres on the lattice of half squares over the box, `2 nx + 1`
    /// to a row: a square's middle at odd and odd, and the middle of every step
    /// the search takes on it
    h2: Vec<f32>,
    /// the refusals lifted, where no way was found within them: 1 the cart's
    /// limit, 2 that and standing water
    lift: u8,
}

impl Field {
    /// The box round `a` and `b` for a road of `kind`; `own` are the link's
    /// own cells, `town` tells a town's cell, `lift` the carter's refusals
    /// lifted (`Carter::lift`). The ground must be known (`know`) and the
    /// worn squares laid (`ensure_worn`).
    #[allow(clippy::too_many_arguments)]
    fn priced(st: &State, a: (f32, f32), b: (f32, f32), kind: u8, own: [usize; 2], town: &[bool], lift: u8, weight: f32) -> Field {
        let built = kind != LANE;
        let (w, h) = (st.world.W, st.world.H);
        let f = FINE as f32;
        let (fw, fh) = ((w * FINE) as isize, (h * FINE) as isize);
        let (x0, y0) = ((((a.0.min(b.0) - PAD) * f).floor() as isize).max(0), (((a.1.min(b.1) - PAD) * f).floor() as isize).max(0));
        let (x1, y1) = ((((a.0.max(b.0) + PAD) * f).floor() as isize).min(fw - 1), (((a.1.max(b.1) + PAD) * f).floor() as isize).min(fh - 1));
        let (nx, ny) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
        let n = nx * ny;
        let ground: Vec<f32> = (0..n).map(|i| square_at(&st.wc, w, (x0 + (i % nx) as isize) as usize, (y0 + (i / nx) as isize) as usize).0).collect();
        // the builder's way: the kept built courses' formations about the box, and for each
        // square the pieces of them that come within `ON_WAY` of some spot of it
        let (mut made, mut made_at) = (Vec::new(), Vec::new());
        if built {
            let (lo, hi) = ((x0 as f32 / f - ON_WAY, y0 as f32 / f - ON_WAY), ((x1 + 1) as f32 / f + ON_WAY, (y1 + 1) as f32 / f + ON_WAY));
            for samples in st.wc.made.values() {
                for pair in samples.windows(2) {
                    let (p, q) = (pair[0], pair[1]);
                    if p[0].max(q[0]) >= lo.0 && p[0].min(q[0]) <= hi.0 && p[1].max(q[1]) >= lo.1 && p[1].min(q[1]) <= hi.1 {
                        made.push([p[0], p[1], p[2], q[0], q[1], q[2]]);
                    }
                }
            }
            made_at = index_made(&made, (x0, y0, x1, y1));
        }
        let build = built.then(|| {
            let bp = &st.wc.prices;
            let k = kind as usize;
            BuildStep { lp: 2.0 * (bp.surface[k] + weight.max(0.0) * bp.haul[k]), surface: 2.0 * bp.surface[k], b: WIDTH[k], g: 1.0 / ruling(kind) }
        });
        let carter = {
            let fw = w * FINE;
            let worn = |sx: usize, sy: usize| st.wc.worn_sq.get(sy * fw + sx).copied().unwrap_or(false);
            let mut rr = vec![0.0f32; n];
            let mut open = vec![0.0f32; n];
            let mut tw = vec![0.0f32; n];
            for i in 0..n {
                let (sx, sy) = ((x0 + (i % nx) as isize) as usize, (y0 + (i / nx) as isize) as usize);
                let g = ground_at(&st.wc, w, sx, sy);
                rr[i] = resistance(g, worn(sx, sy), lift);
                open[i] = resistance(g, false, lift);
                let c = (sy / FINE) * w + sx / FINE;
                if !own.contains(&c) && town[c] {
                    tw[i] = TOWN;
                }
            }
            // the two ends are never refused: a place stands where it was chosen
            let sq = |p: (f32, f32)| {
                let (sx, sy) = ((p.0 * f).floor() as isize, (p.1 * f).floor() as isize);
                (sx >= x0 && sx <= x1 && sy >= y0 && sy <= y1).then(|| (sy - y0) as usize * nx + (sx - x0) as usize)
            };
            for e in [sq(a), sq(b)].into_iter().flatten() {
                rr[e] = rr[e].min(FERRY);
                open[e] = open[e].min(FERRY);
            }
            // the kept courses' straight lengths near the box: last year's end's (`near`)
            // and those found since
            let (lo, hi) = ((x0 as f32 / f - ON_WAY, y0 as f32 / f - ON_WAY), ((x1 + 1) as f32 / f + ON_WAY, (y1 + 1) as f32 / f + ON_WAY));
            let meets = |s: &[f32; 4]| s[0].max(s[2]) >= lo.0 && s[0].min(s[2]) <= hi.0 && s[1].max(s[3]) >= lo.1 && s[1].min(s[3]) <= hi.1;
            let mut segs: Vec<[f32; 4]> = Vec::new();
            for cy in (y0 as usize / FINE)..=(y1 as usize / FINE) {
                for cx in (x0 as usize / FINE)..=(x1 as usize / FINE) {
                    segs.extend(st.wc.near.get(cy * w + cx).into_iter().flatten().filter(|s| meets(s)));
                }
            }
            for l in &st.wc.new_courses {
                for pair in st.wc.courses[l].pts.windows(2) {
                    let (p, q) = (CourseBook::at(pair[0]), CourseBook::at(pair[1]));
                    let s = [p.0, p.1, q.0, q.1];
                    if meets(&s) {
                        segs.push(s);
                    }
                }
            }
            segs.sort_by(|x, y| x.iter().zip(y).fold(std::cmp::Ordering::Equal, |o, (a, b)| o.then(a.total_cmp(b))));
            segs.dedup();
            let lf = st.world.landform.as_deref().expect("the new land");
            let l = OnLand { lf, w, h };
            let (hx, hy) = (2 * nx + 1, 2 * ny + 1);
            let mut h2 = vec![0.0f32; hx * hy];
            for j in 0..hy {
                for i in 0..hx {
                    let (x, y) = ((x0 as f32 + 0.5 * i as f32) / f, (y0 as f32 + 0.5 * j as f32) / f);
                    // the builder's way reads the ground as earth moved has left it
                    let here = || (((x * f).floor() as isize).clamp(x0, x1) - x0) as usize + (((y * f).floor() as isize).clamp(y0, y1) - y0) as usize * nx;
                    let laid = if built { made_level(&made, &made_at[here()], x, y) } else { None };
                    h2[j * hx + i] = if let Some(z) = laid {
                        z
                    } else if i % 2 == 1 && j % 2 == 1 {
                        ground[(j / 2) * nx + i / 2]
                    } else {
                        crossings::metres_at(&l, x, y)
                    };
                }
            }
            Carter { rr, open, segs, town: tw, h2, lift }
        };
        Field { x0, y0, x1, y1, nx, ny, carter, build, made, made_at, plain: st.wc.plain, along: Vec::new() }
    }

    /// The ground's metres at a spot as a way finds it: the level of a kept
    /// built course's formation where one passes within `ON_WAY` (the builder's
    /// way), the land's own elsewhere.
    fn ground_at<L: Fine + ?Sized>(&self, l: &L, x: f32, y: f32) -> f32 {
        if !self.made.is_empty() {
            if let Some(v) = self.square((x, y)) {
                if let Some(z) = made_level(&self.made, &self.made_at[v], x, y) {
                    return z;
                }
            }
        }
        crossings::metres_at(l, x, y)
    }

    /// What a piece of a lane `len` cells long that climbs or falls `dh`
    /// metres pays for it: half its rise and fall at a worn way's resistance,
    /// in cells of worn way (each metre between its ends is climbed once in
    /// the two journeys of a link hauled both ways), refused beyond the cart's
    /// limit unless lifted. (A built way's climb is its earth, carried with its
    /// level: `carry`.)
    fn climb(&self, dh: f32, len: f32) -> Option<f32> {
        let dh = dh.abs();
        if self.carter.lift == 0 && dh > CART_LIMIT * len * CELL_M {
            return None;
        }
        Some(0.5 * dh / (R_WAY * CELL_M))
    }

    /// What a cell of length costs, where its squares' resistance is `r` and
    /// the town's price `town`: for a lane their sum, in cells of worn way;
    /// for a built way its surface and haul,
    /// in hand-months, standing water crossed at `FERRY` times that, and a
    /// town's ground at as many times more as it is dearer than open ground
    /// for a carter.
    fn per_length(&self, r: f32, town: f32) -> f32 {
        match &self.build {
            Some(bs) => bs.lp * (if r >= 0.5 * FERRY { r } else { 1.0 }) * (1.0 + town / (R_OPEN / R_WAY)),
            None => r + town,
        }
    }

    /// The square of the box a spot in cells lies in.
    fn square(&self, p: (f32, f32)) -> Option<usize> {
        let f = FINE as f32;
        let (sx, sy) = ((p.0 * f).floor() as isize, (p.1 * f).floor() as isize);
        (sx >= self.x0 && sx <= self.x1 && sy >= self.y0 && sy <= self.y1).then(|| (sy - self.y0) as usize * self.nx + (sx - self.x0) as usize)
    }

    /// What the straight line between two spots costs, read every half
    /// square: each piece its length at the resistance of the squares at its
    /// two ends (a worn way's where it lies on a kept course) and the town's
    /// price, and its climb, read on the line itself.
    fn line<L: Fine + ?Sized>(&self, l: &L, p: (f32, f32), q: (f32, f32)) -> Option<f32> {
        let f = FINE as f32;
        let dist = (q.0 - p.0).hypot(q.1 - p.1);
        let k = ((dist * f * 2.0).ceil() as usize).max(1);
        let len = dist / k as f32;
        let cw = &self.carter;
        {
            // a spot's resistance: its square's, and a worn way's where it lies on a kept course
            let r_at = |v: usize, x: f32, y: f32| {
                let r = cw.open[v];
                if r == R_OPEN / R_WAY && cw.segs.iter().any(|s| seg_dist(x, y, s) <= ON_WAY) { 1.0 } else { r }
            };
            let first = self.square(p)?;
            let (mut prev, mut rp, mut h, mut total) = (first, r_at(first, p.0, p.1), self.ground_at(l, p.0, p.1), 0.0f32);
            for s in 1..=k {
                let t = s as f32 / k as f32;
                let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                let v = self.square((x, y))?;
                let rv = r_at(v, x, y);
                let r = 0.5 * (rp + rv);
                if !r.is_finite() {
                    return None;
                }
                let m = self.ground_at(l, x, y);
                total += len * self.per_length(r, 0.5 * (cw.town[prev] + cw.town[v])) + self.climb(m - h, len)?;
                (prev, rp, h) = (v, rv, m);
            }
            Some(total)
        }
    }
}

/// What `seek` found: the points between the two places, the corners the
/// true line dropped, whether the way over the squares touched the box's
/// edge, and whether a way was found at all; for a built way, the search's
/// sum along it at the levels it carried, the grade it held, whether the
/// ends lay further apart than the ruling grade climbs, and the levels the
/// search carried from its squares (for the measure).
#[derive(Default)]
struct Sought {
    mid: Vec<(f32, f32)>,
    /// A built way's levels at `a`, at each of `mid` and at `b`, as the search carried them.
    ks: Vec<i32>,
    dropped: usize,
    edge: bool,
    found: bool,
    sum: f32,
    g: f32,
    steep: bool,
    states: u64,
    /// A built way: the squares its search found the way over (none where it
    /// handed back the straight line).
    squares: Vec<(isize, isize)>,
    /// A built way: the way over the squares its search found, square of the
    /// box and level, before it was pulled taut (`pull`).
    path: Vec<(u32, i32)>,
}

/// The cheapest way from `a` to `b` for a road of `kind`, over the squares in
/// a box `PAD` round them, pulled taut: its points between `a` and `b` (not
/// those two), and how many corners the true line dropped. `own` are the
/// link's own cells, `town` tells a town's cell. Empty where the two are in
/// one square or no way is found. `lift`: the carter's refusals lifted
/// (`Carter::lift`); `weight` the link's last year (the builder's way's
/// haul). A lane is found by the carter's way (`walk`), a turnpike or trunk
/// road by the builder's, which carries the formation's level (`walk_built`),
/// bound by the bill of `old`, the link's course kept before, where given.
/// The box is handed back with it.
#[allow(clippy::too_many_arguments)]
fn seek(st: &State, a: (f32, f32), b: (f32, f32), kind: u8, own: [usize; 2], town: &[bool], lift: u8, weight: f32, old: Option<&[(f32, f32)]>) -> (Sought, Field) {
    let fd = Field::priced(st, a, b, kind, own, town, lift, weight);
    seek_in(st, fd, a, b, old)
}

/// `seek` in a box laid already.
fn seek_in(st: &State, fd: Field, a: (f32, f32), b: (f32, f32), old: Option<&[(f32, f32)]>) -> (Sought, Field) {
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    let got = match &fd.build {
        Some(bs) => {
            // a built way's search is bound by the bill of the course kept before, graded
            let known = old.and_then(|p| grade(&fd, &land, p, bs.g, None)).map_or(f32::INFINITY, |g| g.bill);
            walk_built(&fd, &land, a, b, known)
        }
        None => walk(&fd, &land, a, b),
    };
    (got, fd)
}

// ---------------------------------------------------------------- the builder's level

/// A row of least costs by the formation's level, in hand-months: level `k`
/// lies `k * RES` metres above the sea, and the row holds levels `k0`,
/// `k0 + 1` and on (infinite where none reaches).
#[derive(Clone, Debug, Default)]
struct Row {
    k0: i32,
    c: Vec<f32>,
}

impl Row {
    fn pinned(k: i32) -> Row {
        Row { k0: k, c: vec![0.0] }
    }

    fn at(&self, k: i32) -> f32 {
        let i = k - self.k0;
        if i >= 0 && (i as usize) < self.c.len() { self.c[i as usize] } else { f32::INFINITY }
    }
}

/// A straight piece of built way as it is priced: read at its two ends and at
/// equal spaces between, in as many gaps as leave none longer than half the
/// search's longest step (a knight's move), and never fewer than two, so that
/// a step of the search is read at its two ends and its middle.
#[derive(Clone, Debug, Default)]
struct Piece {
    /// Each sample's spot (cells), the ground's metres there as earth moved
    /// has left it (`Field::ground_at`), and whether it is over standing water.
    at: Vec<(f32, f32)>,
    ground: Vec<f32>,
    water: Vec<bool>,
    /// The gaps between samples, metres.
    gaps: Vec<f32>,
    /// Its length's price (surface and haul, the town's and the ferry's
    /// multiples; infinite where refused), and its surface over land, hand-months.
    price: f32,
    surface: f32,
}

/// Half the search's longest step (a knight's move), in squares: no gap of a
/// piece is longer.
fn half_step() -> f32 {
    STEPS.iter().map(|&(x, y)| (x as f32).hypot(y as f32)).fold(0.0, f32::max) / 2.0
}

/// The earth of a sample whose formation stands `d` metres below the ground
/// (negative: above it, a bank), for `w` metres of way: the formation's
/// width times the depth, and the side slopes' two triangles, at the hands a
/// cubic metre takes (`EARTH`), in hand-months.
fn earth_at(b: f32, d: f32, w: f32) -> f32 {
    w * EARTH * (b * d.abs() + SIDE * d * d)
}

/// How many levels the formation may change by over a gap of `gap` metres
/// at grade `g`; any where either end is over standing water.
fn reach(g: f32, gap: f32, water: bool) -> Option<i32> {
    if water { None } else { Some(((g * gap / RES) + 1e-4).floor() as i32) }
}

/// For each level `k` from `lo` to `hi`, the least of `src` (whose first
/// level is `k0`) over the levels within `r` of `k` (all of them where `r` is
/// None), and the level it lies at, the lowest of equals.
#[allow(clippy::too_many_arguments)]
fn slide(src: &[f32], k0: i32, r: Option<i32>, lo: i32, hi: i32, out: &mut Vec<f32>, arg: &mut Vec<i32>, room: &mut Room) {
    out.clear();
    arg.clear();
    let n = src.len() as i32;
    let Some(r) = r else {
        let mut best = (f32::INFINITY, k0);
        for (i, &c) in src.iter().enumerate() {
            if c < best.0 {
                best = (c, k0 + i as i32);
            }
        }
        out.resize((hi - lo + 1).max(0) as usize, best.0);
        arg.resize((hi - lo + 1).max(0) as usize, best.1);
        return;
    };
    if n <= 2 * r + 1 {
        // src no wider than the window: every window holds a run of src from its first level
        // or one to its last, so the least of each is read from src's least so far from
        // either end
        let (pre, suf) = (&mut room.pre, &mut room.suf);
        pre.clear();
        suf.clear();
        suf.resize(n as usize, (f32::INFINITY, 0i32));
        let mut best = (f32::INFINITY, 0i32);
        for (i, &c) in src.iter().enumerate() {
            if c < best.0 {
                best = (c, i as i32);
            }
            pre.push(best);
        }
        let mut best = (f32::INFINITY, n - 1);
        for i in (0..n as usize).rev() {
            if src[i] <= best.0 {
                best = (src[i], i as i32);
            }
            suf[i] = best;
        }
        for k in lo..=hi {
            let (first, last) = ((k - r - k0).max(0), (k + r - k0).min(n - 1));
            let got = if first > last {
                (f32::INFINITY, k - k0)
            } else if first == 0 {
                pre[last as usize]
            } else {
                // the window runs to src's last level, since src is no wider than it
                suf[first as usize]
            };
            out.push(got.0);
            arg.push(got.1 + k0);
        }
        return;
    }
    // a window sliding up the levels, holding the costs of src and their indices, rising from
    // its front: a queue in a plain vector whose front is at `head` (no more than n are pushed)
    let q = &mut room.window;
    q.clear();
    let mut head = 0;
    let mut fed = (lo - r - k0).max(0);
    for k in lo..=hi {
        while fed < n && fed + k0 <= k + r {
            let c = src[fed as usize];
            while q.len() > head && q[q.len() - 1].0 > c {
                q.pop();
            }
            q.push((c, fed));
            fed += 1;
        }
        while head < q.len() && q[head].1 + k0 < k - r {
            head += 1;
        }
        match q.get(head) {
            Some(&(c, j)) => {
                out.push(c);
                arg.push(j + k0);
            }
            None => {
                out.push(f32::INFINITY);
                arg.push(k);
            }
        }
    }
}

/// Drops a row's costs above `bound` (and the infinite ones) from its two
/// ends, and marks those left between infinite.
fn trim(row: &mut Row, orig: &mut Vec<i32>, bound: f32) {
    let keep = |c: f32| c.is_finite() && c <= bound;
    let Some(first) = row.c.iter().position(|&c| keep(c)) else {
        row.c.clear();
        orig.clear();
        return;
    };
    let last = row.c.iter().rposition(|&c| keep(c)).unwrap();
    row.c.truncate(last + 1);
    orig.truncate(last + 1);
    row.c.drain(..first);
    orig.drain(..first);
    row.k0 += first as i32;
    for c in &mut row.c {
        if *c > bound {
            *c = f32::INFINITY;
        }
    }
}

/// What `carry` works in, kept from one piece to the next: the row it
/// hands back (`row`, and for each of its levels the level at the first
/// sample it came from, `orig`), and room to work.
#[derive(Default)]
struct Carried {
    row: Row,
    orig: Vec<i32>,
    next: Row,
    next_orig: Vec<i32>,
    out: Vec<f32>,
    arg: Vec<i32>,
    room: Room,
}

/// Room for `slide` to work in, kept from one call to the next.
#[derive(Default)]
struct Room {
    window: Vec<(f32, i32)>,
    pre: Vec<(f32, i32)>,
    suf: Vec<(f32, i32)>,
}

/// Carries a row of least costs by level across a piece's samples (`ground`,
/// `water`, `gaps`), the row standing at the first: each sample's earth is
/// added for half the gap on each side of it (the trapezoids' rule), and
/// from sample to sample the level changes by no more than grade `g` allows
/// over their gap (`reach`), within the levels `range` (and, where `last` is
/// given, at the last sample within those levels, and before it within the
/// reach of them). Costs above `bound` are dropped. Leaves in `cr` the row
/// at the last sample and, for each of
/// its levels, the level at the first it came from; `trace`, where given,
/// gets for each sample after the first the level at the one before that
/// each of its levels came from.
#[allow(clippy::too_many_arguments)]
fn carry(cr: &mut Carried, row: &Row, ground: &[f32], water: &[bool], gaps: &[f32], b: f32, g: f32, range: (i32, i32), last: Option<(i32, i32)>, bound: f32, mut trace: Option<&mut Vec<Row>>) {
    let n = ground.len();
    let weight = |i: usize| 0.5 * (if i > 0 { gaps[i - 1] } else { 0.0 } + if i + 1 < n { gaps[i] } else { 0.0 });
    let add = |i: usize, w: f32, k: i32| if water[i] { 0.0 } else { earth_at(b, ground[i] - k as f32 * RES, w) };
    cr.row.k0 = row.k0;
    cr.row.c.clear();
    let w0 = weight(0);
    cr.row.c.extend(row.c.iter().enumerate().map(|(i, &c)| c + add(0, w0, row.k0 + i as i32)));
    cr.orig.clear();
    cr.orig.extend(row.k0..row.k0 + row.c.len() as i32);
    for s in 1..n {
        trim(&mut cr.row, &mut cr.orig, bound);
        if cr.row.c.is_empty() {
            return;
        }
        let r = reach(g, gaps[s - 1], water[s - 1] || water[s]);
        let (mut lo, mut hi) = match r {
            Some(r) => ((cr.row.k0 - r).max(range.0), (cr.row.k0 + cr.row.c.len() as i32 - 1 + r).min(range.1)),
            None => range,
        };
        if let Some(last) = last {
            let left: Option<i32> = (s..n - 1).map(|j| reach(g, gaps[j], water[j] || water[j + 1])).sum();
            if let Some(left) = left {
                (lo, hi) = (lo.max(last.0 - left), hi.min(last.1 + left));
            }
        }
        if lo > hi {
            cr.row.c.clear();
            cr.orig.clear();
            return;
        }
        slide(&cr.row.c, cr.row.k0, r, lo, hi, &mut cr.out, &mut cr.arg, &mut cr.room);
        cr.next.k0 = lo;
        cr.next.c.clear();
        cr.next_orig.clear();
        let ws = weight(s);
        for (j, (&c, &from)) in cr.out.iter().zip(&cr.arg).enumerate() {
            cr.next.c.push(c + add(s, ws, lo + j as i32));
            cr.next_orig.push(cr.orig[(from - cr.row.k0) as usize]);
        }
        if let Some(t) = trace.as_deref_mut() {
            t.push(Row { k0: lo, c: cr.arg.iter().map(|&k| k as f32).collect() });
        }
        std::mem::swap(&mut cr.row, &mut cr.next);
        std::mem::swap(&mut cr.orig, &mut cr.next_orig);
    }
    trim(&mut cr.row, &mut cr.orig, bound);
}

/// What the steps of one length from a square share in `carry_step`, the
/// square's levels the same: the row at the first sample (`c0`, its earth
/// added for the step's first half gap) and the least of it within the
/// grade's reach of each level at the middle (`least`, and the level each came
/// from). Each step reads these through its own bound, as though trimmed by it.
#[derive(Default)]
struct Shared {
    /// how many of `at` hold this square's
    used: usize,
    at: Vec<SharedRow>,
}

#[derive(Default)]
struct SharedRow {
    /// the first gap's bits, and the reach to the middle
    key: (u32, i32),
    c0: Vec<f32>,
    k0: i32,
    least: Vec<f32>,
    from: Vec<i32>,
}

/// `carry` over a step of the search (`Step`: three samples, two gaps), with
/// the last sample's levels within `last` and no trace: the same sums in the
/// same order, without the room a piece of any length takes. With `shared`,
/// the first sample's row and its least within reach of the middle are read
/// from what the steps of the same length from the same square share
/// (`Shared`): a level the bound would have trimmed reads as infinite, as it
/// does in `carry`, and one under it reads the same least from the same level.
#[allow(clippy::too_many_arguments)]
fn carry_step(cr: &mut Carried, row: &Row, st: &Step, b: f32, g: f32, range: (i32, i32), last: (i32, i32), bound: f32, shared: Option<&mut Shared>) {
    let (ground, water, gaps) = (&st.ground, &st.water, &st.gaps);
    let add = |i: usize, w: f32, k: i32| if water[i] { 0.0 } else { earth_at(b, ground[i] - k as f32 * RES, w) };
    let keep = |c: f32| c.is_finite() && c <= bound;
    let ws = [0.5 * (0.0 + gaps[0]), 0.5 * (gaps[0] + gaps[1]), 0.5 * (gaps[1] + 0.0)];
    let r = reach(g, gaps[0], water[0] || water[1]);
    if let (Some(sh), Some(r)) = (shared, r) {
        let key = (gaps[0].to_bits(), r);
        let i = match sh.at[..sh.used].iter().position(|x| x.key == key) {
            Some(i) => i,
            None => {
                if sh.used == sh.at.len() {
                    sh.at.push(SharedRow::default());
                }
                let x = &mut sh.at[sh.used];
                sh.used += 1;
                x.key = key;
                x.c0.clear();
                x.c0.extend(row.c.iter().enumerate().map(|(i, &c)| c + add(0, ws[0], row.k0 + i as i32)));
                let (lo, hi) = ((row.k0 - r).max(range.0), (row.k0 + row.c.len() as i32 - 1 + r).min(range.1));
                x.k0 = lo;
                slide(&x.c0, row.k0, Some(r), lo, hi, &mut x.least, &mut x.from, &mut cr.room);
                sh.used - 1
            }
        };
        let x = &sh.at[i];
        let (Some(f), Some(l)) = (x.c0.iter().position(|&c| keep(c)), x.c0.iter().rposition(|&c| keep(c))) else {
            cr.row.c.clear();
            cr.orig.clear();
            return;
        };
        let k0 = row.k0 + f as i32;
        let (mut lo, mut hi) = ((k0 - r).max(range.0), (k0 + (l - f) as i32 + r).min(range.1));
        if let Some(left) = reach(g, gaps[1], water[1] || water[2]) {
            (lo, hi) = (lo.max(last.0 - left), hi.min(last.1 + left));
        }
        if lo > hi {
            cr.row.c.clear();
            cr.orig.clear();
            return;
        }
        cr.out.clear();
        cr.arg.clear();
        for k in lo..=hi {
            let j = (k - x.k0) as usize;
            let c = x.least[j];
            cr.out.push(if c <= bound { c } else { f32::INFINITY });
            cr.arg.push(x.from[j]);
        }
        return carry_on(cr, ground, water, gaps, ws, b, g, range, last, bound, lo);
    }
    // the first sample, trimmed: each level's own, so where it came from is itself
    let a = &mut cr.row.c;
    a.clear();
    a.extend(row.c.iter().enumerate().map(|(i, &c)| c + add(0, ws[0], row.k0 + i as i32)));
    let (Some(f), Some(l)) = (a.iter().position(|&c| keep(c)), a.iter().rposition(|&c| keep(c))) else {
        a.clear();
        cr.orig.clear();
        return;
    };
    for c in &mut a[f..=l] {
        if *c > bound {
            *c = f32::INFINITY;
        }
    }
    let k0 = row.k0 + f as i32;
    // to the middle
    let (mut lo, mut hi) = match r {
        Some(r) => ((k0 - r).max(range.0), (k0 + (l - f) as i32 + r).min(range.1)),
        None => range,
    };
    if let Some(left) = reach(g, gaps[1], water[1] || water[2]) {
        (lo, hi) = (lo.max(last.0 - left), hi.min(last.1 + left));
    }
    if lo > hi {
        cr.row.c.clear();
        cr.orig.clear();
        return;
    }
    slide(&cr.row.c[f..=l], k0, r, lo, hi, &mut cr.out, &mut cr.arg, &mut cr.room);
    carry_on(cr, ground, water, gaps, ws, b, g, range, last, bound, lo)
}

/// The rest of `carry_step`, from the middle's least (`cr.out` and
/// `cr.arg`, from level `lo` on) to the last sample.
#[allow(clippy::too_many_arguments)]
fn carry_on(cr: &mut Carried, ground: &[f32; 3], water: &[bool; 3], gaps: &[f32; 2], ws: [f32; 3], b: f32, g: f32, range: (i32, i32), last: (i32, i32), bound: f32, lo: i32) {
    let add = |i: usize, w: f32, k: i32| if water[i] { 0.0 } else { earth_at(b, ground[i] - k as f32 * RES, w) };
    let keep = |c: f32| c.is_finite() && c <= bound;
    let mid = &mut cr.next.c;
    mid.clear();
    mid.extend(cr.out.iter().enumerate().map(|(j, &c)| c + add(1, ws[1], lo + j as i32)));
    let (Some(f), Some(l)) = (mid.iter().position(|&c| keep(c)), mid.iter().rposition(|&c| keep(c))) else {
        cr.row.c.clear();
        cr.orig.clear();
        return;
    };
    for c in &mut mid[f..=l] {
        if *c > bound {
            *c = f32::INFINITY;
        }
    }
    // where each level of the middle came from, the trimmed run of `arg`
    cr.next_orig.clear();
    cr.next_orig.extend_from_slice(&cr.arg[f..=l]);
    let k0 = lo + f as i32;
    // to the last sample
    let r = reach(g, gaps[1], water[1] || water[2]);
    let (mut lo, mut hi) = match r {
        Some(r) => ((k0 - r).max(range.0), (k0 + (l - f) as i32 + r).min(range.1)),
        None => range,
    };
    (lo, hi) = (lo.max(last.0), hi.min(last.1));
    if lo > hi {
        cr.row.c.clear();
        cr.orig.clear();
        return;
    }
    slide(&cr.next.c[f..=l], k0, r, lo, hi, &mut cr.out, &mut cr.arg, &mut cr.room);
    cr.row.k0 = lo;
    cr.row.c.clear();
    cr.orig.clear();
    for (j, (&c, &from)) in cr.out.iter().zip(&cr.arg).enumerate() {
        cr.row.c.push(c + add(2, ws[2], lo + j as i32));
        cr.orig.push(cr.next_orig[(from - k0) as usize]);
    }
    trim(&mut cr.row, &mut cr.orig, bound);
}

impl Field {
    /// The straight piece from `p` to `q` as a built way prices it (`Piece`),
    /// the ground at each sample read by `ground` (its index and spot); None
    /// where it leaves the box.
    fn piece_by(&self, p: (f32, f32), q: (f32, f32), ground: impl Fn(usize, (f32, f32)) -> f32) -> Option<Piece> {
        let bs = self.build.as_ref()?;
        let cw = &self.carter;
        let f = FINE as f32;
        let dist = (q.0 - p.0).hypot(q.1 - p.1);
        let n = ((dist * f / half_step() - 1e-3).ceil() as usize).max(2);
        let len = dist / n as f32;
        let mut pc = Piece { gaps: vec![len * CELL_M; n], ..Piece::default() };
        let mut prev = 0;
        for s in 0..=n {
            let t = s as f32 / n as f32;
            let at = if s == 0 { p } else if s == n { q } else { (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t) };
            let v = self.square(at)?;
            if s > 0 {
                let r = 0.5 * (cw.open[prev] + cw.open[v]);
                pc.price += if r.is_finite() { len * self.per_length(r, 0.5 * (cw.town[prev] + cw.town[v])) } else { f32::INFINITY };
                if r < 0.5 * FERRY {
                    pc.surface += len * bs.surface;
                }
            }
            pc.ground.push(ground(s, at));
            pc.water.push(cw.open[v] >= 0.5 * FERRY);
            pc.at.push(at);
            prev = v;
        }
        Some(pc)
    }

    /// A step of the builder's search from `p` to `q` (square `to`), its ground
    /// `hs` at its two ends and its middle: the straight piece `piece_by`
    /// reads, in its two gaps, without the room a piece of any length takes.
    /// None where it leaves the box, is refused, or is read in more than two gaps.
    fn step(&self, p: (f32, f32), q: (f32, f32), to: u32, hs: [f32; 3]) -> Option<Step> {
        let cw = &self.carter;
        let f = FINE as f32;
        let dist = (q.0 - p.0).hypot(q.1 - p.1);
        let n = ((dist * f / half_step() - 1e-3).ceil() as usize).max(2);
        if n != 2 {
            return None;
        }
        let len = dist / n as f32;
        let mut price = 0.0f32;
        let mut water = [false; 3];
        let mut prev = 0;
        for s in 0..=n {
            let t = s as f32 / n as f32;
            let at = if s == 0 { p } else if s == n { q } else { (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t) };
            let v = self.square(at)?;
            if s > 0 {
                let r = 0.5 * (cw.open[prev] + cw.open[v]);
                price += if r.is_finite() { len * self.per_length(r, 0.5 * (cw.town[prev] + cw.town[v])) } else { f32::INFINITY };
            }
            water[s] = cw.open[v] >= 0.5 * FERRY;
            prev = v;
        }
        price.is_finite().then_some(Step { to, price, ground: hs, water, gaps: [len * CELL_M; 2] })
    }

    /// The levels a built way's formation may take in the box: no further
    /// than its ground's least and most on the lattice of half squares, and
    /// none below the sea.
    fn levels(&self) -> (i32, i32) {
        let (lo, hi) = self.carter.h2.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &z| (lo.min(z), hi.max(z)));
        ((lo.max(0.0) / RES).floor() as i32, (hi / RES).ceil() as i32)
    }

    /// The straight piece from `p` to `q`, the ground read on the line.
    fn piece<L: Fine + ?Sized>(&self, l: &L, p: (f32, f32), q: (f32, f32)) -> Option<Piece> {
        self.piece_by(p, q, |_, at| self.ground_at(l, at.0, at.1))
    }

    /// What the straight piece from `p` at level `kp` to `q` at level `kq`
    /// costs a built way at grade `g`, its levels within `range`: its length's
    /// price and the least earth of a formation between those two levels;
    /// infinite where refused or out of reach, or above `bound`.
    #[allow(clippy::too_many_arguments)]
    fn pinned<L: Fine + ?Sized>(&self, l: &L, p: (f32, f32), kp: i32, q: (f32, f32), kq: i32, g: f32, range: (i32, i32), bound: f32) -> f32 {
        let (Some(bs), Some(pc)) = (self.build.as_ref(), self.piece(l, p, q)) else { return f32::INFINITY };
        if !pc.price.is_finite() {
            return f32::INFINITY;
        }
        let range = (range.0.min(kp).min(kq), range.1.max(kp).max(kq));
        let mut cr = Carried::default();
        carry(&mut cr, &Row::pinned(kp), &pc.ground, &pc.water, &pc.gaps, bs.b, g, range, Some((kq, kq)), bound - pc.price, None);
        cr.row.at(kq) + pc.price
    }
}

/// A course's formation as the builder's way grades it (`grade`).
struct Graded {
    /// The bill, hand-months: its length's price (surface and haul, the
    /// town's and the ferry's multiples) and its earth; and what building it
    /// costs: its surface for its length over land, and its earth.
    bill: f32,
    build: f32,
    /// The earth it moves, m3.
    earth: f32,
    /// The formation's `[x, y, level]` at each of its samples, and its level at each point of the course.
    samples: Vec<[f32; 3]>,
    levels: Vec<f32>,
}

/// The grader (the builder's way): the formation of a course of points `pts`
/// (its two places first and last) that moves least earth while it climbs
/// no steeper than grade `g`, meeting the ground (as earth moved has left it)
/// at both places, each straight length read as `Piece` reads it, its levels
/// those the box allows (`Field::levels`) and those at its corners free, or
/// `pins` where given (one for each point); and its bill, read back from that
/// formation. It is the search's own sum (`carry`), so a course the search
/// found, read back at the levels it carried to its corners, bills the
/// search's sum along it. None where a piece is refused (standing water), the
/// ends are out of reach at `g`, or not a built way's box.
fn grade<L: Fine + ?Sized>(fd: &Field, l: &L, pts: &[(f32, f32)], g: f32, pins: Option<&[i32]>) -> Option<Graded> {
    let bs = fd.build.as_ref()?;
    // the whole course's samples, each corner shared by the pieces on either side of it
    let (mut at, mut ground, mut water, mut gaps, mut corner) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), vec![0usize]);
    let (mut price, mut surface) = (0.0f32, 0.0f32);
    for pair in pts.windows(2) {
        let pc = fd.piece(l, pair[0], pair[1])?;
        if !pc.price.is_finite() {
            return None;
        }
        let skip = if at.is_empty() { 0 } else { 1 };
        at.extend_from_slice(&pc.at[skip..]);
        ground.extend_from_slice(&pc.ground[skip..]);
        water.extend_from_slice(&pc.water[skip..]);
        gaps.extend_from_slice(&pc.gaps);
        price += pc.price;
        surface += pc.surface;
        corner.push(at.len() - 1);
    }
    let n = at.len();
    let kof = |z: f32| (z / RES).round() as i32;
    // the levels pinned: the two ends' the ground's, or every corner's as given
    let pins: Vec<i32> = match pins {
        Some(p) if p.len() == corner.len() => p.to_vec(),
        Some(_) => return None,
        None => vec![kof(ground[0]), kof(ground[n - 1])],
    };
    let ends: Vec<usize> = if pins.len() == 2 { vec![0, n - 1] } else { corner.clone() };
    let (lo, hi) = fd.levels();
    let (lo, hi) = (lo.min(*pins.iter().min()?), hi.max(*pins.iter().max()?));
    let (mut trace, mut cr) = (Vec::new(), Carried::default());
    let mut ks = vec![0; n];
    for (j, e) in ends.windows(2).enumerate() {
        let (first, last) = (pins[j], pins[j + 1]);
        trace.clear();
        carry(&mut cr, &Row::pinned(first), &ground[e[0]..=e[1]], &water[e[0]..=e[1]], &gaps[e[0]..e[1]], bs.b, g, (lo, hi), Some((last, last)), f32::INFINITY, Some(&mut trace));
        if !cr.row.at(last).is_finite() {
            return None;
        }
        // the formation, read back from the piece's last sample to its first
        ks[e[1]] = last;
        for i in (e[0] + 1..=e[1]).rev() {
            let t = &trace[i - 1 - e[0]];
            ks[i - 1] = t.c[(ks[i] - t.k0) as usize] as i32;
        }
    }
    let z = |k: i32| k as f32 * RES;
    let mut moved = 0.0f32;
    for i in 0..n {
        if !water[i] {
            let w = 0.5 * (if i > 0 { gaps[i - 1] } else { 0.0 } + if i + 1 < n { gaps[i] } else { 0.0 });
            moved += earth_at(bs.b, ground[i] - z(ks[i]), w);
        }
    }
    let samples = (0..n).map(|i| [at[i].0, at[i].1, z(ks[i])]).collect();
    let levels = corner.iter().map(|&i| z(ks[i])).collect();
    Some(Graded { bill: price + moved, build: surface + moved, earth: moved / EARTH, samples, levels })
}

/// The least grade, from `g` up by 5 per cent at a time, at which the
/// straight piece's two ends at levels `ka` and `kb` lie within reach of
/// each other: `g` itself where they do.
fn least_grade(pc: &Piece, ka: i32, kb: i32, g: f32) -> f32 {
    let water = (0..pc.gaps.len()).any(|i| pc.water[i] || pc.water[i + 1]);
    let mut g = g;
    while !water && pc.gaps.iter().map(|&gap| reach(g, gap, false).unwrap_or(0)).sum::<i32>() < (ka - kb).abs() && g < 1e6 {
        g *= 1.05;
    }
    g
}

/// A step of the builder's search from a square to another (`Piece`, read
/// at its two ends and its middle).
#[derive(Clone, Copy, Debug)]
struct Step {
    to: u32,
    price: f32,
    ground: [f32; 3],
    water: [bool; 3],
    gaps: [f32; 2],
}

/// One square of the builder's search: its row of least costs by level, for
/// each level the square and level it was reached from, and whether it has
/// bettered since it was last carried on.
#[derive(Clone, Default)]
struct Held {
    row: Row,
    from: Vec<(u32, i32)>,
    open: Vec<bool>,
}

/// The builder's search and its taut pull, in a box laid (`Field::priced`),
/// on the ground `land`. Over every square of the box it keeps a row of the
/// least cost to reach the square's middle by the formation's level there,
/// from `a` at the ground's level (its own square's middle and its sixteen
/// neighbours' reached by a straight piece). The levels are carried on in the
/// order of their cost and what no way on from them can undercut (the
/// length's price of the straight distance left to `b`, and the earth of
/// their own sample for the least half gap on the way on): the square of the
/// least is taken, and all its bettered levels are carried together to its
/// sixteen neighbours (`carry`); `b` is reached, at the
/// ground's level, by a straight piece from its own square's middle and its
/// neighbours'. No level is carried straight back over the step it came by
/// (a way that turned on itself would lose height for its length alone).
/// Bound by the straight line from `a` to `b`, or `known` (the bill of a
/// course known already) where less: a level whose cost and the price of
/// the distance left reach the bound is dropped, and so is one further from
/// `b`'s than the grade can climb over the distance left; where no way over
/// the squares comes under it, the straight line is handed back. Where neither the straight line nor any way over the squares climbs
/// from `a` to `b` at the ruling grade, the search runs again at the least
/// grade that lets the straight line climb it. Then pulled taut and its
/// corners dropped, each straight piece priced as the search priced its
/// steps (`Field::pinned`): its sum is the sum of the course's pieces at the
/// levels the search carried.
///
/// The search is the time of a run, and most of it goes on levels whose cost
/// stays under a loose bound (the straight line's) until the end is reached.
/// So a quick search runs first, each square's levels held within what the
/// ruling grade climbs over the shortest half step of its ground
/// (`Quick::Near`), and the cost of the way it finds is the full search's
/// bound, a little raised. A trunk road's link sought before is first sought
/// over the squares of the way found then alone (`Quick::Along`, all levels),
/// and the near search runs only where that finds none. The full search then takes only levels
/// that could undercut it. A bound that no way over the squares undercuts
/// would cut the way the full search finds, so where none comes under it the
/// full search runs again without it. Either way it finds the course it
/// would have found without the guess: the levels the bound drops are those
/// that cost more than the course it finds.
///
/// Three more things spare the search work that could not change the way it
/// finds. A step is not carried to the levels its square holds already for
/// no more than the least the step could bring there. Where the bound is
/// infinite (the straight line cannot climb), the search first asks whether
/// any way climbs at all (`climbs`), and goes straight to the steeper grade
/// where none does. And at the steeper grade the quick searches guess again.
fn walk_built<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), known: f32) -> Sought {
    let bs = *fd.build.as_ref().expect("a built way's box");
    if fd.plain {
        return search_built(fd, land, a, b, known, f32::INFINITY, Quick::Full, bs.g);
    }
    let (guess, states) = quick_guess(fd, land, a, b, known, bs.g);
    let mut got = search_built(fd, land, a, b, known, guess, Quick::Full, bs.g);
    got.states += states;
    got
}

/// The quick searches' guess at the bound of the full search at grade `g`
/// (`walk_built`), a little raised, and the levels they carried: a trunk
/// road's link sought before is first sought over the squares of the way
/// found then (`Quick::Along`), and where that finds none, each square's
/// levels near its ground (`Quick::Near`). Infinite where neither finds a way.
fn quick_guess<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), known: f32, g: f32) -> (f32, u64) {
    let mut quick = Sought::default();
    if !fd.along.is_empty() {
        // a trunk road's link sought before: first over the squares of the way found then
        let mut on = vec![false; fd.nx * fd.ny];
        for &(x, y) in &fd.along {
            let (i, j) = (x - fd.x0, y - fd.y0);
            if i >= 0 && j >= 0 && (i as usize) < fd.nx && (j as usize) < fd.ny {
                on[j as usize * fd.nx + i as usize] = true;
            }
        }
        quick = search_built(fd, land, a, b, known, f32::INFINITY, Quick::Along(&on), g);
    }
    if !quick.found {
        let near = reach(g, 0.5 * CELL_M / FINE as f32, false).unwrap_or(0);
        let states = quick.states;
        quick = search_built(fd, land, a, b, known, f32::INFINITY, Quick::Near(near), g);
        quick.states += states;
    }
    let guess = if quick.found && quick.sum.is_finite() { quick.sum * (1.0 + 1e-4) + 1e-3 } else { f32::INFINITY };
    (guess, quick.states)
}

/// How much of the box the builder's search reads: all of it, or (a quick
/// search, for a guess) each square's levels within so many of its ground's,
/// or only the squares marked.
#[derive(Clone, Copy)]
enum Quick<'a> {
    Full,
    Near(i32),
    Along(&'a [bool]),
}

/// The builder's search (`walk_built`), bound by `guess` where it is the
/// least of the bounds; a quick one (`Quick::Near`, `Quick::Along`) hands back
/// only the cost of the way over the squares it found (`sum`, not found where
/// it found none).
#[allow(clippy::too_many_arguments)]
fn search_built<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), known: f32, guess: f32, quick: Quick, g0: f32) -> Sought {
    let bs = *fd.build.as_ref().expect("a built way's box");
    let none = |found: bool| Sought { found, sum: f32::NAN, g: bs.g, ..Sought::default() };
    let (Some(sa), Some(sb)) = (fd.square(a), fd.square(b)) else { return none(true) };
    let f = FINE as f32;
    let (nx, ny) = (fd.nx, fd.ny);
    let n = nx * ny;
    let cw = &fd.carter;
    let hx = 2 * nx + 1;
    let kof = |p: (f32, f32)| (fd.ground_at(land, p.0, p.1) / RES).round() as i32;
    let (ka, kb) = (kof(a), kof(b));
    let range = fd.levels();
    let range = (range.0.min(ka).min(kb), range.1.max(ka).max(kb));
    let water = cw.open.iter().any(|&r| r >= 0.5 * FERRY);
    let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
    let to_b = |i: usize| {
        let p = mid(i);
        (b.0 - p.0).hypot(b.1 - p.1)
    };
    let near = |s: usize, i: usize| {
        let (dx, dy) = ((i % nx) as isize - (s % nx) as isize, (i / nx) as isize - (s / nx) as isize);
        (dx == 0 && dy == 0) || STEPS.contains(&(dx, dy))
    };
    let Some(straight) = fd.piece(land, a, b) else { return none(true) };
    let mut cr = Carried::default();
    let mut g = g0;
    let mut steep = false;
    let mut states = 0u64;
    // the way over the squares, (square, level), from the first after `a` to the last before `b`
    let path: Vec<(usize, i32)>;
    let mut guess = guess;
    // each square's sixteen steps as `Piece` reads them, the first time it is carried from
    let mut steps: Vec<Option<Box<[Option<Step>; 16]>>> = vec![None; n];
    loop {
        carry(&mut cr, &Row::pinned(ka), &straight.ground, &straight.water, &straight.gaps, bs.b, g, range, Some((kb, kb)), f32::INFINITY, None);
        let open = (cr.row.at(kb) + straight.price).min(known);
        // the guess binds only where it is the least of the bounds
        let guessed = guess < open;
        let mut bound = open.min(guess);
        let ends: Vec<(usize, Piece)> = if sa == sb { Vec::new() } else { (0..n).filter(|&u| near(sb, u)).filter_map(|u| fd.piece(land, mid(u), b).filter(|pc| pc.price.is_finite()).map(|pc| (u, pc))).collect() };
        // what no way on from square i at level k can undercut: the length's price of the
        // straight distance left, and the earth of its own sample for the least of the
        // half gaps a way on from it pays there (a quarter of a step's length, or the
        // piece to `b`'s first half gap)
        let mut half = vec![0.25 * CELL_M / f; n];
        for (u, pc) in &ends {
            half[*u] = half[*u].min(0.5 * pc.gaps[0]);
        }
        // by square: the length's price of the straight distance to `b`, the ground at its
        // middle (none over standing water), and the levels it lies within climbing reach of `b`'s
        let floors: Vec<f32> = (0..n).map(|i| bs.lp * to_b(i)).collect();
        let zs: Vec<Option<f32>> = (0..n).map(|i| (cw.open[i] < 0.5 * FERRY).then(|| cw.h2[(2 * (i / nx) + 1) * hx + 2 * (i % nx) + 1])).collect();
        let lefts: Vec<i32> = (0..n).map(|i| if water { i32::MAX / 4 } else { (g * to_b(i) * CELL_M / RES + 1e-3).floor() as i32 }).collect();
        // with nothing to bound it the search would read every level of the box: first
        // asked whether any way climbs from `a` to `b` at all
        let dead = !fd.plain && !bound.is_finite() && !climbs(fd, land, &mut steps, a, ka, sa, &ends, kb, range, g, &lefts);
        let floor = |i: usize| floors[i];
        let est = |i: usize, k: i32| match zs[i] {
            Some(z) => floors[i] + earth_at(bs.b, z - k as f32 * RES, half[i]),
            None => floors[i],
        };
        let within = |i: usize, k: i32| (k - kb).abs() <= lefts[i];
        // the levels square i may hold under `bound`, reached by a piece whose own cost and
        // the least of the row it was carried from come to `spent` and whose last half gap
        // is `w`: those whose own sample's earth, for that half gap and the least on the way
        // on, leaves the cost and the length's price of the straight distance to `b` under
        // it, and within the grade's climb of `b`'s; None where none may
        let band = |i: usize, bound: f32, spent: f32, w: f32| -> Option<(i32, i32)> {
            let room = bound - spent - floor(i);
            if !(room > 0.0) {
                return None;
            }
            let (mut lo, mut hi) = (range.0.max(kb - lefts[i]), range.1.min(kb + lefts[i]));
            if let Some(z) = zs[i] {
                // the depth d at which its earth takes up the room
                let x = room / (EARTH * (half[i] + w));
                let d = (-bs.b + (bs.b * bs.b + 4.0 * SIDE * x).sqrt()) / (2.0 * SIDE);
                (lo, hi) = (lo.max(((z - d) / RES).floor() as i32), hi.min(((z + d) / RES).ceil() as i32));
                if let Quick::Near(dz) = quick {
                    let k = (z / RES).round() as i32;
                    (lo, hi) = (lo.max(k - dz), hi.min(k + dz));
                }
            }
            (lo <= hi).then_some((lo, hi))
        };
        let mut held: Vec<Held> = vec![Held::default(); n];
        let mut due = vec![f32::INFINITY; n];
        let mut heap = std::collections::BinaryHeap::new();
        let mut goal: Option<(usize, i32)> = None;
        // betters square v's row by the carried row `cr` (each level's cost before the piece's
        // length's price `price`), reached from square `u`
        let better = |v: usize, cr: &Carried, price: f32, u: u32, bound: f32, held: &mut [Held], due: &mut [f32], heap: &mut std::collections::BinaryHeap<Reach>| {
            let got = &cr.row;
            if got.c.is_empty() {
                return;
            }
            let h = &mut held[v];
            let (glo, ghi) = (got.k0, got.k0 + got.c.len() as i32);
            if h.row.c.is_empty() {
                h.row.k0 = glo;
            }
            let (lo, hi) = (h.row.k0.min(glo), (h.row.k0 + h.row.c.len() as i32).max(ghi));
            if lo < h.row.k0 {
                let extra = (h.row.k0 - lo) as usize;
                h.row.c.splice(0..0, std::iter::repeat_n(f32::INFINITY, extra));
                h.from.splice(0..0, std::iter::repeat_n((u32::MAX, 0), extra));
                h.open.splice(0..0, std::iter::repeat_n(false, extra));
                h.row.k0 = lo;
            }
            let len = (hi - lo) as usize;
            h.row.c.resize(len, f32::INFINITY);
            h.from.resize(len, (u32::MAX, 0));
            h.open.resize(len, false);
            let mut least = f32::INFINITY;
            for (j, &c) in got.c.iter().enumerate() {
                let k = glo + j as i32;
                let c = c + price;
                let e = c + est(v, k);
                if !(e < bound) || !within(v, k) {
                    continue;
                }
                let i = (k - h.row.k0) as usize;
                if c < h.row.c[i] {
                    h.row.c[i] = c;
                    h.from[i] = (u, cr.orig[j]);
                    h.open[i] = true;
                    least = least.min(e);
                }
            }
            if least < due[v] {
                due[v] = least;
                heap.push(Reach(least, v as u32));
            }
        };
        if sa != sb && !dead {
            for v in 0..n {
                if !near(sa, v) || matches!(quick, Quick::Along(on) if !on[v]) {
                    continue;
                }
                if let Some(pc) = fd.piece(land, a, mid(v)).filter(|pc| pc.price.is_finite()) {
                    let Some(band) = band(v, bound, pc.price, 0.5 * pc.gaps[pc.gaps.len() - 1]) else { continue };
                    carry(&mut cr, &Row::pinned(ka), &pc.ground, &pc.water, &pc.gaps, bs.b, g, range, Some(band), bound - floor(v) - pc.price, None);
                    better(v, &cr, pc.price, u32::MAX, bound, &mut held, &mut due, &mut heap);
                }
            }
        }
        let (mut sub, mut back, mut came, mut take, mut turned) = (Row::default(), Row::default(), Vec::new(), Vec::new(), Vec::new());
        let mut shared = Shared::default();
        while let Some(Reach(least, u)) = heap.pop() {
            if least >= bound {
                break;
            }
            let u = u as usize;
            if least != due[u] {
                continue;
            }
            // its bettered levels are carried on together, but those the bound has passed
            due[u] = f32::INFINITY;
            let h = &mut held[u];
            take.clear();
            take.extend((0..h.row.c.len()).map(|i| h.open[i] && h.row.c[i] + est(u, h.row.k0 + i as i32) < bound));
            h.open.iter_mut().for_each(|o| *o = false);
            let (Some(lo), Some(hi)) = (take.iter().position(|&t| t), take.iter().rposition(|&t| t)) else { continue };
            sub.k0 = h.row.k0 + lo as i32;
            sub.c.clear();
            came.clear();
            // the squares the levels taken came from (a level not taken is infinite in `sub` already)
            turned.clear();
            let mut low = f32::INFINITY;
            for i in lo..=hi {
                sub.c.push(if take[i] { h.row.c[i] } else { f32::INFINITY });
                came.push(h.from[i].0);
                if take[i] {
                    low = low.min(h.row.c[i]);
                    states += 1;
                    if turned.last() != Some(&h.from[i].0) && !turned.contains(&h.from[i].0) {
                        turned.push(h.from[i].0);
                    }
                }
            }
            shared.used = 0;
            let mine = steps[u].get_or_insert_with(|| steps_from(fd, u));
            for st in mine.iter().flatten() {
                let v = st.to as usize;
                if matches!(quick, Quick::Along(on) if !on[v]) {
                    continue;
                }
                let Some(band) = band(v, bound, low + st.price, 0.5 * st.gaps[1]) else { continue };
                let band = if fd.plain {
                    band
                } else {
                    // the levels at either end of the band that square v holds already for no
                    // more than the least the step can bring there (the least of the row
                    // carried, the earth of v's own sample and the step's price, summed as the
                    // step sums them) are left out: the step cannot better them
                    let h = &held[v].row;
                    let least = |k: i32| (low + if st.water[2] { 0.0 } else { earth_at(bs.b, st.ground[2] - k as f32 * RES, 0.5 * st.gaps[1]) }) + st.price;
                    let (mut lo, mut hi) = band;
                    while lo <= hi && h.at(lo) <= least(lo) {
                        lo += 1;
                    }
                    while lo <= hi && h.at(hi) <= least(hi) {
                        hi -= 1;
                    }
                    if lo > hi {
                        continue;
                    }
                    (lo, hi)
                };
                // no level turns straight back over the step it came by
                let row = if turned.contains(&st.to) {
                    back.k0 = sub.k0;
                    back.c.clear();
                    back.c.extend(sub.c.iter().zip(&came).map(|(&c, &from)| if from == st.to { f32::INFINITY } else { c }));
                    &back
                } else {
                    &sub
                };
                if fd.plain {
                    carry(&mut cr, row, &st.ground, &st.water, &st.gaps, bs.b, g, range, Some(band), bound - floor(v) - st.price, None);
                } else {
                    let sh = if std::ptr::eq(row, &sub) { Some(&mut shared) } else { None };
                    carry_step(&mut cr, row, st, bs.b, g, range, band, bound - floor(v) - st.price, sh);
                }
                better(v, &cr, st.price, u as u32, bound, &mut held, &mut due, &mut heap);
            }
            if let Some((_, pc)) = ends.iter().find(|(e, _)| *e == u) {
                carry(&mut cr, &sub, &pc.ground, &pc.water, &pc.gaps, bs.b, g, range, Some((kb, kb)), bound - pc.price, None);
                let c = cr.row.at(kb) + pc.price;
                if c < bound {
                    bound = c;
                    goal = Some((u, cr.orig[(kb - cr.row.k0) as usize]));
                }
            }
        }
        if let Some((mut u, mut k)) = goal {
            let mut back = Vec::new();
            loop {
                back.push((u, k));
                let (pu, pk) = held[u].from[(k - held[u].row.k0) as usize];
                if pu == u32::MAX {
                    break;
                }
                (u, k) = (pu as usize, pk);
            }
            back.reverse();
            if !matches!(quick, Quick::Full) {
                // a quick search: only the cost of the way it found
                return Sought { found: true, sum: bound, g, states, ..Sought::default() };
            }
            path = back;
            break;
        }
        if !matches!(quick, Quick::Full) {
            return Sought { states, ..none(false) };
        }
        if guessed {
            // no way over the squares came under the guess: searched again as without it
            guess = f32::INFINITY;
            continue;
        }
        if bound.is_finite() {
            // no way over the squares costs less than the straight line
            path = Vec::new();
            break;
        }
        let steeper = least_grade(&straight, ka, kb, g);
        if steeper <= g {
            return Sought { states, ..none(false) };
        }
        g = steeper;
        steep = true;
        if !fd.plain {
            // the quick searches' guess at the steeper grade
            let (gs, more) = quick_guess(fd, land, a, b, known, g);
            guess = gs;
            states += more;
        }
    }
    pull(fd, land, a, b, &path, g, steep, states)
}

/// The way over the squares the builder's search found (`search_built`), at
/// the levels it carried and the grade `g`, pulled taut and its corners
/// dropped: the course, its levels and its sum.
#[allow(clippy::too_many_arguments)]
fn pull<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), path: &[(usize, i32)], g: f32, steep: bool, states: u64) -> Sought {
    let f = FINE as f32;
    let (nx, ny) = (fd.nx, fd.ny);
    let kof = |p: (f32, f32)| (fd.ground_at(land, p.0, p.1) / RES).round() as i32;
    let (ka, kb) = (kof(a), kof(b));
    let range = fd.levels();
    let range = (range.0.min(ka).min(kb), range.1.max(ka).max(kb));
    let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
    let edge = path.iter().any(|&(i, _)| i % nx == 0 || i % nx == nx - 1 || i / nx == 0 || i / nx == ny - 1);
    let squares = path.iter().map(|&(i, _)| (fd.x0 + (i % nx) as isize, fd.y0 + (i / nx) as isize)).collect();
    let mut pts: Vec<(f32, f32)> = vec![a];
    let mut ks = vec![ka];
    for &(i, k) in path {
        pts.push(mid(i));
        ks.push(k);
    }
    pts.push(b);
    ks.push(kb);
    let last = pts.len() - 1;
    let line = |i: usize, j: usize, bound: f32| fd.pinned(land, pts[i], ks[i], pts[j], ks[j], g, range, bound);
    // the sum along the way, piece by piece
    let mut cum = vec![0.0f32; pts.len()];
    for i in 1..=last {
        cum[i] = cum[i - 1] + line(i - 1, i, f32::INFINITY);
    }
    // pulled taut: from each point on, straight to the furthest point that the straight
    // piece reaches for no more than the way over the squares costs between them
    let mut taut = vec![0usize];
    let mut i = 0;
    while i < last {
        let mut j = last;
        while j > i + 1 {
            let allowed = cum[j] - cum[i] + 1e-4 + 1e-6 * cum[j];
            if line(i, j, allowed) <= allowed {
                break;
            }
            j -= 1;
        }
        taut.push(j);
        i = j;
    }
    // the true line: each corner dropped where the straight piece past it costs less than the two through it
    let pinned = |p: ((f32, f32), i32), q: ((f32, f32), i32)| {
        let c = fd.pinned(land, p.0, p.1, q.0, q.1, g, range, f32::INFINITY);
        c.is_finite().then_some(c)
    };
    let mut kept: Vec<((f32, f32), i32)> = taut.iter().map(|&i| (pts[i], ks[i])).collect();
    let dropped = drop_corners(&mut kept, pinned);
    let sum = kept.windows(2).map(|w| pinned(w[0], w[1]).unwrap_or(f32::INFINITY)).sum();
    let path = path.iter().map(|&(i, k)| (i as u32, k)).collect();
    Sought { mid: kept[1..kept.len() - 1].iter().map(|x| x.0).collect(), ks: kept.iter().map(|x| x.1).collect(), dropped, edge, found: true, sum, g, steep, states, squares, path }
}

/// A square's sixteen steps of the builder's search, as `Field::step` reads
/// them on the lattice of half squares (None off the box or refused).
fn steps_from(fd: &Field, u: usize) -> Box<[Option<Step>; 16]> {
    let (nx, ny) = (fd.nx, fd.ny);
    let f = FINE as f32;
    let hx = 2 * nx + 1;
    let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
    let (ux, uy) = ((u % nx) as isize, (u / nx) as isize);
    let p = mid(u);
    Box::new(std::array::from_fn(|d| {
        let (sx, sy) = STEPS[d];
        let (vx, vy) = (ux + sx, uy + sy);
        if vx < 0 || vy < 0 || vx >= nx as isize || vy >= ny as isize {
            return None;
        }
        let v = vy as usize * nx + vx as usize;
        // a step is read at its two ends and its middle, on the lattice of half squares
        let at = |i: isize, j: isize| fd.carter.h2[j as usize * hx + i as usize];
        let hs = [at(2 * ux + 1, 2 * uy + 1), at(2 * ux + 1 + sx, 2 * uy + 1 + sy), at(2 * vx + 1, 2 * vy + 1)];
        fd.step(p, mid(v), v as u32, hs)
    }))
}

/// Ors into `dst` the bits of `src` moved `s` places up (towards higher
/// levels), or down where `up` is false; the two of one length.
fn shift_or(dst: &mut [u64], src: &[u64], s: usize, up: bool) {
    let (ws, bs) = (s / 64, s % 64);
    let w = src.len();
    for i in 0..w {
        let v = if up {
            let lo = if i >= ws { src[i - ws] << bs } else { 0 };
            let hi = if bs > 0 && i > ws { src[i - ws - 1] >> (64 - bs) } else { 0 };
            lo | hi
        } else {
            let lo = if i + ws < w { src[i + ws] >> bs } else { 0 };
            let hi = if bs > 0 && i + ws + 1 < w { src[i + ws + 1] << (64 - bs) } else { 0 };
            lo | hi
        };
        dst[i] |= v;
    }
}

/// The levels within `r` of any level set in `src`, into `out` (of the same
/// words), by doubling: up by 0 to r, then down by 0 to r.
fn widen(src: &[u64], r: usize, out: &mut Vec<u64>, tmp: &mut Vec<u64>) {
    out.clear();
    out.extend_from_slice(src);
    for up in [true, false] {
        let mut k = 1;
        while 2 * k <= r + 1 {
            tmp.clear();
            tmp.extend_from_slice(out);
            shift_or(out, tmp, k, up);
            k *= 2;
        }
        if r + 1 > k {
            tmp.clear();
            tmp.extend_from_slice(out);
            shift_or(out, tmp, r + 1 - k, up);
        }
    }
}

/// Whether any way over the squares could climb from `a` at level `ka` to
/// `b` at level `kb` at grade `g`, its levels within `range`: the levels
/// from which `b` can be reached are spread back from `b` over the steps, a
/// level reaching another over a step where they lie within the two gaps'
/// reach of each other (the middle's level free within `range`), each square
/// holding only the levels the search lets it hold (within `range` and the
/// grade's climb of `b`'s over the straight distance left, `lefts`), and the
/// pieces from `a` asked whether they reach any of them. It reads no cost and
/// lets more ways through than the search does, so where it says no, no way
/// the search can take climbs.
#[allow(clippy::too_many_arguments)]
fn climbs<L: Fine + ?Sized>(fd: &Field, land: &L, steps: &mut [Option<Box<[Option<Step>; 16]>>], a: (f32, f32), ka: i32, sa: usize, ends: &[(usize, Piece)], kb: i32, range: (i32, i32), g: f32, lefts: &[i32]) -> bool {
    let bs = *fd.build.as_ref().expect("a built way's box");
    let (nx, n) = (fd.nx, fd.nx * fd.ny);
    let f = FINE as f32;
    let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
    let nl = (range.1 - range.0 + 1).max(0) as usize;
    let words = nl.div_ceil(64);
    if words == 0 {
        return true;
    }
    // the levels square v may hold: within `range`, and within the grade's climb of `b`'s
    // over the straight distance left (`lefts`), as the search holds them
    let allowed = |v: usize, k: i32| k >= range.0.max(kb - lefts[v]) && k <= range.1.min(kb + lefts[v]);
    let mut cr = Carried::default();
    // the levels the pieces from `a` reach at its own square's middle and its sixteen
    // neighbours'; none, and no way climbs
    let (ax, ay) = ((sa % nx) as isize, (sa / nx) as isize);
    let mut start: Vec<(usize, usize)> = Vec::new();
    for v in 0..n {
        let (dx, dy) = ((v % nx) as isize - ax, (v / nx) as isize - ay);
        if !((dx == 0 && dy == 0) || STEPS.contains(&(dx, dy))) {
            continue;
        }
        let Some(pc) = fd.piece(land, a, mid(v)).filter(|pc| pc.price.is_finite()) else { continue };
        carry(&mut cr, &Row::pinned(ka), &pc.ground, &pc.water, &pc.gaps, bs.b, g, range, None, f32::INFINITY, None);
        for (j, &c) in cr.row.c.iter().enumerate() {
            let k = cr.row.k0 + j as i32;
            if c.is_finite() && allowed(v, k) {
                start.push((v, (k - range.0) as usize));
            }
        }
    }
    if start.is_empty() || ends.is_empty() {
        return false;
    }
    let mut set = vec![0u64; n * words];
    let mut queued = vec![false; n];
    let mut queue = std::collections::VecDeque::new();
    let put = |set: &mut [u64], v: usize, k: i32| {
        let i = (k - range.0) as usize;
        set[v * words + i / 64] |= 1 << (i % 64);
    };
    for (u, pc) in ends {
        let (rg, rw, rgap): (Vec<f32>, Vec<bool>, Vec<f32>) = (pc.ground.iter().rev().copied().collect(), pc.water.iter().rev().copied().collect(), pc.gaps.iter().rev().copied().collect());
        carry(&mut cr, &Row::pinned(kb), &rg, &rw, &rgap, bs.b, g, range, None, f32::INFINITY, None);
        for (j, &c) in cr.row.c.iter().enumerate() {
            let k = cr.row.k0 + j as i32;
            if c.is_finite() && allowed(*u, k) {
                put(&mut set, *u, k);
            }
        }
        if !queued[*u] {
            queued[*u] = true;
            queue.push_back(*u);
        }
    }
    let (mut out, mut tmp) = (Vec::new(), Vec::new());
    while let Some(w) = queue.pop_front() {
        queued[w] = false;
        let here: Vec<u64> = set[w * words..(w + 1) * words].to_vec();
        let mine = steps[w].get_or_insert_with(|| steps_from(fd, w));
        for st in mine.iter().flatten() {
            let v = st.to as usize;
            let r0 = reach(g, st.gaps[0], st.water[0] || st.water[1]);
            let r1 = reach(g, st.gaps[1], st.water[1] || st.water[2]);
            match (r0, r1) {
                (Some(r0), Some(r1)) => widen(&here, (r0 + r1).max(0) as usize, &mut out, &mut tmp),
                _ => {
                    out.clear();
                    out.resize(words, if here.iter().any(|&x| x != 0) { u64::MAX } else { 0 });
                }
            }
            // only the levels v may hold
            let (lo, hi) = (range.0.max(kb - lefts[v]) - range.0, range.1.min(kb + lefts[v]) - range.0);
            if lo > hi {
                continue;
            }
            for (wi, x) in out.iter_mut().enumerate() {
                let (b0, b1) = (64 * wi as i32, 64 * wi as i32 + 63);
                if b1 < lo || b0 > hi {
                    *x = 0;
                    continue;
                }
                if lo > b0 {
                    *x &= u64::MAX << (lo - b0);
                }
                if hi < b1 {
                    *x &= u64::MAX >> (b1 - hi);
                }
            }
            let dst = &mut set[v * words..(v + 1) * words];
            let mut grew = false;
            for (d, &o) in dst.iter_mut().zip(&out) {
                if o & !*d != 0 {
                    *d |= o;
                    grew = true;
                }
            }
            if grew && !queued[v] {
                queued[v] = true;
                queue.push_back(v);
            }
        }
    }
    start.iter().any(|&(v, i)| set[v * words + i / 64] & (1 << (i % 64)) != 0)
}

/// The search and the taut pull of `seek`, in a box laid (`Field::priced`),
/// on the ground `land`.
fn walk<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32)) -> Sought {
    let none = |found: bool| Sought { found, sum: f32::NAN, ..Sought::default() };
    let (Some(start), Some(goal)) = (fd.square(a), fd.square(b)) else { return none(true) };
    if start == goal {
        return none(true);
    }
    let f = FINE as f32;
    let (nx, ny) = (fd.nx, fd.ny);
    let n = nx * ny;
    let cw = &fd.carter;
    let mut best = vec![f32::INFINITY; n];
    let mut came = vec![u32::MAX; n];
    let mut heap = std::collections::BinaryHeap::new();
    best[start] = 0.0;
    heap.push(Reach(0.0, start as u32));
    while let Some(Reach(cost, u)) = heap.pop() {
        let u = u as usize;
        if cost > best[u] {
            continue;
        }
        if u == goal {
            break;
        }
        let (ux, uy) = ((u % nx) as isize, (u / nx) as isize);
        for (sx, sy) in STEPS {
            let (vx, vy) = (ux + sx, uy + sy);
            if vx < 0 || vy < 0 || vx >= nx as isize || vy >= ny as isize {
                continue;
            }
            let v = vy as usize * nx + vx as usize;
            // a knight's move pays for the square between too
            let mid = (vy - sy / 2) as usize * nx + (vx - sx / 2) as usize;
            let len = ((sx * sx + sy * sy) as f32).sqrt() / f;
            let step = {
                // the carter's way: the resistance of the squares the step touches, and
                // its climb read at its two ends and its middle, on the lattice of half squares
                let r = if mid != u && mid != v { (cw.rr[u] + cw.rr[mid] + cw.rr[v]) / 3.0 } else { 0.5 * (cw.rr[u] + cw.rr[v]) };
                if !r.is_finite() {
                    continue;
                }
                let hx = 2 * nx + 1;
                let at = |i: isize, j: isize| cw.h2[j as usize * hx + i as usize];
                let (hu, hm, hv) = (at(2 * ux + 1, 2 * uy + 1), at(2 * ux + 1 + sx, 2 * uy + 1 + sy), at(2 * vx + 1, 2 * vy + 1));
                let (Some(c1), Some(c2)) = (fd.climb(hm - hu, 0.5 * len), fd.climb(hv - hm, 0.5 * len)) else { continue };
                len * fd.per_length(r, 0.5 * (cw.town[u] + cw.town[v])) + c1 + c2
            };
            if cost + step < best[v] {
                best[v] = cost + step;
                came[v] = u as u32;
                heap.push(Reach(cost + step, v as u32));
            }
        }
    }
    if !best[goal].is_finite() {
        return none(false);
    }
    let mut path = vec![goal];
    while *path.last().unwrap() != start {
        path.push(came[*path.last().unwrap()] as usize);
    }
    path.reverse();
    let edge = path.iter().any(|&i| i % nx == 0 || i % nx == nx - 1 || i / nx == 0 || i / nx == ny - 1);
    let (x0, y0) = (fd.x0, fd.y0);
    let spot = |i: usize| ((x0 + (i % nx) as isize) as f32 + 0.5, (y0 + (i / nx) as isize) as f32 + 0.5);
    let mut pts: Vec<(f32, f32)> = path.iter().map(|&i| (spot(i).0 / f, spot(i).1 / f)).collect();
    let last = pts.len() - 1;
    pts[0] = a;
    pts[last] = b;
    let line = |p: (f32, f32), q: (f32, f32)| fd.line(land, p, q);
    // pulled taut: from each point on, straight to the furthest point that the straight
    // line reaches for no more than the way over the squares costs between them
    let mut taut = Vec::new();
    let mut i = 0;
    while i < last {
        let mut j = last;
        while j > i + 1 && !line(pts[i], pts[j]).is_some_and(|c| c <= best[path[j]] - best[path[i]] + 1e-4) {
            j -= 1;
        }
        if j < last {
            taut.push(pts[j]);
        }
        i = j;
    }
    // the true line: the corners as they are kept (in `UNIT`s), and each corner
    // dropped where the straight line past it costs less than the two through it
    let mut kept = vec![a];
    kept.extend(taut.into_iter().map(|p| CourseBook::at(quant(p))));
    kept.push(b);
    let dropped = drop_corners(&mut kept, line);
    Sought { mid: kept[1..kept.len() - 1].to_vec(), dropped, edge, found: true, sum: f32::NAN, ..Sought::default() }
}

/// Drops each corner of `pts` (not the two ends) where the straight line from
/// the corner before it to the corner after costs less than the two lines
/// through it, as `line` prices them, until no corner can be dropped; how many
/// it dropped. A corner whose neighbour went is looked at again.
fn drop_corners<T: Copy>(pts: &mut Vec<T>, line: impl Fn(T, T) -> Option<f32>) -> usize {
    let mut dropped = 0;
    let mut m = 1;
    while m + 1 < pts.len() {
        let (p, c, q) = (pts[m - 1], pts[m], pts[m + 1]);
        let cheaper = match (line(p, q), line(p, c), line(c, q)) {
            (Some(past), Some(x), Some(y)) => past < x + y,
            _ => false,
        };
        if cheaper {
            pts.remove(m);
            dropped += 1;
            m = (m - 1).max(1);
        } else {
            m += 1;
        }
    }
    dropped
}

/// What the straight way between two spots costs a lane, read every square:
/// how a cell's place is chosen (`place`). The ground must be known. Each
/// square's resistance, standing water refused, and half the rise and fall
/// read on the line; the cart's limit is not read here, since a straight
/// line is not the course.
fn straight_cost(st: &State, p: (f32, f32), q: (f32, f32)) -> f32 {
    let w = st.world.W;
    let (fw, fh) = (st.world.W * FINE, st.world.H * FINE);
    let f = FINE as f32;
    let dist = (q.0 - p.0).hypot(q.1 - p.1);
    let k = ((dist * f).ceil() as usize).max(1);
    let len = dist / k as f32;
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w, h: st.world.H };
    let sq = |t: f32| (((p.0 + (q.0 - p.0) * t) * f) as usize).min(fw - 1) + (((p.1 + (q.1 - p.1) * t) * f) as usize).min(fh - 1) * fw;
    let r = |i: usize| resistance(ground_at(&st.wc, w, i % fw, i / fw), st.wc.worn_sq.get(i).copied().unwrap_or(false), 0);
    let (mut prev, mut h) = (r(sq(0.0)), crossings::metres_at(&land, p.0, p.1));
    let mut total = 0.0;
    for s in 1..=k {
        let t = s as f32 / k as f32;
        let here = r(sq(t));
        let m = crossings::metres_at(&land, p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
        total += len * 0.5 * (prev + here) + 0.5 * (m - h).abs() / (R_WAY * CELL_M);
        (prev, h) = (here, m);
    }
    total
}

/// Spots tried along each side of a cell for its place, and how far from its edge they keep.
const TRY: usize = 9;
const INSET: f32 = 0.15;
/// What each cell of distance from the meeting place costs a place, against
/// the ways' costs: it keeps a dead end's place from sliding to its cell's edge.
const LEAN: f32 = 0.5;

/// Where the ways through cell c pass (`CourseBook::place`): a town's meeting
/// place; elsewhere the best spot of the cell for the ways that meet there,
/// `others` the places at their far ends.
fn choose_place(st: &mut State, c: usize, others: &[(f32, f32)]) -> (f32, f32) {
    let w = st.world.W;
    let meet = meeting(st, c);
    if st.urban.get(c).copied().unwrap_or(false) || others.is_empty() {
        return meet;
    }
    let (cx, cy) = ((c % w) as f32, (c / w) as f32);
    let (mut lo, mut hi) = (meet, meet);
    for o in others {
        (lo, hi) = ((lo.0.min(o.0), lo.1.min(o.1)), (hi.0.max(o.0), hi.1.max(o.1)));
    }
    know(st, (lo.0.min(cx), lo.1.min(cy)), (hi.0.max(cx + 1.0), hi.1.max(cy + 1.0)));
    let mut spots = vec![meet];
    for j in 0..TRY {
        for i in 0..TRY {
            let at = |k: usize| INSET + (1.0 - 2.0 * INSET) * k as f32 / (TRY - 1) as f32;
            spots.push((cx + at(i), cy + at(j)));
        }
    }
    let (fw, fh) = (st.world.W * FINE, st.world.H * FINE);
    let f = FINE as f32;
    let mut best = (f32::INFINITY, meet);
    for &p in &spots {
        let (sx, sy) = (((p.0 * f) as usize).min(fw - 1), ((p.1 * f) as usize).min(fh - 1));
        let (m, r, _) = square_at(&st.wc, w, sx, sy);
        // not in water, nor on a river's band, nor on ground too low to build on
        if r || ground_at(&st.wc, w, sx, sy) == WATER_SQ || m < DRY_M {
            continue;
        }
        // nor steeper than the cart's limit
        let lf = st.world.landform.as_deref().unwrap();
        let l = OnLand { lf, w, h: st.world.H };
        let d = 0.5 / f;
        let grade = (crossings::metres_at(&l, p.0 + d, p.1) - crossings::metres_at(&l, p.0 - d, p.1)).hypot(crossings::metres_at(&l, p.0, p.1 + d) - crossings::metres_at(&l, p.0, p.1 - d)) / 125.0;
        if grade > CART_LIMIT {
            continue;
        }
        let ways: f32 = others.iter().map(|&o| straight_cost(st, p, o)).sum();
        let cost = ways + LEAN * (p.0 - meet.0).hypot(p.1 - meet.1);
        if cost < best.0 {
            best = (cost, p);
        }
    }
    best.1
}

fn meeting(st: &State, c: usize) -> (f32, f32) {
    let w = st.world.W;
    match st.xs.table.middles.get(c) {
        Some(&m) => m,
        None => ((c % w) as f32 + 0.5, (c / w) as f32 + 0.5),
    }
}

fn quant(p: (f32, f32)) -> [u16; 2] {
    [(p.0 * UNIT).round().clamp(0.0, u16::MAX as f32) as u16, (p.1 * UNIT).round().clamp(0.0, u16::MAX as f32) as u16]
}

// ---------------------------------------------------------------- the year

/// The link of square c in slot s, its other end, and the level of road on both.
fn ends(st: &State, c: usize, s: usize) -> Option<(usize, u8)> {
    let m = traffic::other_end(st.world.W, st.world.H, c, s)?;
    Some((m, st.road[c].min(3).min(st.road[m].min(3))))
}

/// The kind of road on link (c, m) this year.
fn kind_of(st: &State, c: usize, m: usize, lv: u8) -> u8 {
    let trunk = |x: usize| st.hw.trunk.get(x).is_some_and(|&t| t != crate::highways::NOT);
    if trunk(c) && trunk(m) {
        TRUNK
    } else if lv >= 3 {
        TURNPIKE
    } else {
        LANE
    }
}

/// The links `road_segments` joins (every two neighbouring squares of made
/// road, a diagonal left out where a pair of straight links joins the two).
fn joined(st: &State, c: usize, s: usize) -> bool {
    let (w, h) = (st.world.W as isize, st.world.H as isize);
    let made = |x: isize, y: isize| x >= 0 && y >= 0 && x < w && y < h && st.road[(y * w + x) as usize] >= 2;
    let (x, y) = ((c % st.world.W) as isize, (c / st.world.W) as isize);
    let (dx, dy) = traffic::SLOTS[s];
    !(dx != 0 && dy != 0 && (made(x + dx, y) || made(x, y + dy)))
}

/// The builder's way's prices for the year (`BuildPrices`), in hand-months
/// a km: a trunk road's surface its `highways::SURFACE`, a turnpike's the
/// roads' `turnpike_stone` a cell with its wages (`roads.wages`) at the
/// island's price of stone; and each kind's haul for a unit of weight
/// carried a year, the island's carting price for a unit of path
/// (`longrun::freight`) times the kind's units of path a cell (a turnpike's
/// `lorry::road_mult`, a trunk road's `highways::trunk_mult`), over its
/// hurdle (`roads.hurdle`, `highways::HURDLE`). Money is turned to hand-months
/// at the island's wage (`carriage::island_wage`).
fn ways_year(st: &mut State, C: &Content, P: &Params) {
    let wage = crate::carriage::island_wage(st);
    let wage = if wage > 0.0 && wage.is_finite() { wage } else { 1.0 };
    let gs = C.gi("stone");
    let (mut stone, mut people) = (0.0f64, 0.0f64);
    for t in 0..st.T_max.min(st.pop.len()).min(st.pbar.rows) {
        if st.town_active.get(t).copied().unwrap_or(false) {
            stone += st.pbar[(t, gs)] * st.pop[t];
            people += st.pop[t];
        }
    }
    let stone = if people > 0.0 { stone / people } else { 0.0 };
    let freight = crate::longrun::freight(st, P);
    let mult = crate::lorry::road_mult(st, P);
    let tm = crate::highways::trunk_mult(&mult, crate::highways::motor_share(st));
    let km = CELL_M as f64 / 1000.0;
    let mut bp = BuildPrices::default();
    bp.surface[TURNPIKE as usize] = (P.roads.turnpike_stone * stone * (1.0 + P.roads.wages) / wage / km) as f32;
    bp.surface[TRUNK as usize] = crate::highways::SURFACE as f32;
    bp.haul[TURNPIKE as usize] = (freight * mult[3] / P.roads.hurdle / wage / km) as f32;
    bp.haul[TRUNK as usize] = (freight * tm / crate::highways::HURDLE / wage / km) as f32;
    st.wc.prices = bp;
}

/// As the run opens: the made roads that stand, as `road_segments` joins them,
/// are given their places and courses (dated the year before the first), and
/// the squares of the opening face them.
pub fn open(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !active(st, P) {
        return;
    }
    start_book(st, P);
    ways_year(st, C, P);
    let N = st.N;
    let mut links = Vec::new();
    for c in 0..N {
        for s in 0..4 {
            if let Some((_, lv)) = ends(st, c, s) {
                if lv >= 2 && joined(st, c, s) {
                    links.push(c * 4 + s);
                }
            }
        }
    }
    let y16 = (year - 1).clamp(i16::MIN as i64, i16::MAX as i64) as i16;
    find(st, &links, y16);
    for &l in &links {
        st.wc.drawn[l] = true;
    }
    lay_near(st);
}

/// The year's end, after the year's carting and before the squares: which
/// links are drawn, the places and courses of those drawn for the first time,
/// and what the squares face.
pub fn close_year(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !active(st, P) {
        return;
    }
    if !st.wc.kept() {
        start_book(st, P);
    }
    ways_year(st, C, P);
    wear(st);
    let N = st.N;
    let mut new = Vec::new();
    for c in 0..N {
        for s in 0..4 {
            let l = c * 4 + s;
            let Some((m, lv)) = ends(st, c, s) else {
                st.wc.drawn[l] = false;
                continue;
            };
            let state = {
                let on = |v: &[i32], x: usize| v.get(x).is_some_and(|&t| t != crate::highways::NOT);
                (on(&st.hw.trunk, c) && on(&st.hw.trunk, m)) || (on(&st.hw.bypass, c) && on(&st.hw.bypass, m))
            };
            let drawn = lv >= 2 && ((state && joined(st, c, s)) || st.wc.worn[l]);
            st.wc.drawn[l] = drawn;
            if drawn {
                if st.wc.first[l] == 0 {
                    st.wc.first[l] = year.clamp(i16::MIN as i64, i16::MAX as i64) as i16;
                }
                match st.wc.courses.get(&(l as u32)) {
                    None => new.push(l),
                    // a road that rises a level seeks its course again
                    Some(old) if kind_of(st, c, m, lv) > old.kind => new.push(l),
                    _ => {}
                }
            }
        }
    }
    find(st, &new, year.clamp(i16::MIN as i64, i16::MAX as i64) as i16);
    lay_near(st);
    tell(st);
}

/// The year's wear (the viewer's `network::wear_through`, for one more year).
fn wear(st: &mut State) {
    let n4 = st.N * 4;
    let y = st.wc.through;
    let need = WORN_YEARS.min(y as u32 + 1);
    let full = y + 1 >= WORN_WINDOW as usize;
    let mask = u32::MAX >> (32 - WORN_WINDOW);
    let kept = st.tf.goods.len() == n4;
    for l in 0..n4 {
        // the weight by cart, as the record's byte keeps it
        let w = if kept && st.tf.mode[l] & 3 == traffic::CART { traffic::byte_goods(traffic::goods_byte(st.tf.goods[l] as f64)) } else { 0.0 };
        let (wore, heavy) = (w >= WORN_WEIGHT, w >= WORN_HEAVY);
        let b = &mut st.wc;
        b.bits[l] = (b.bits[l] << 1) | wore as u32;
        b.heavy[l] = (b.heavy[l] << 1) | heavy as u32;
        let count = (b.bits[l] & mask).count_ones() + (HEAVY_COUNTS - 1) * (b.heavy[l] & mask).count_ones();
        if !b.worn[l] && count >= need {
            b.worn[l] = true;
        } else if b.worn[l] && full && count < WORN_FADE {
            b.worn[l] = false;
        }
    }
    st.wc.through += 1;
}

/// Whether the treasury prices its ways by their courses in this run: where
/// the courses are kept (`active`), and so on the new land.
pub fn billed(st: &State, P: &Params) -> bool {
    active(st, P) && st.wc.kept()
}

/// What building link `l` (`c * 4 + slot`) as a trunk road costs, in
/// hand-months, in `year`: the course the builder's way finds
/// for it as `find` would lay it now, at its surface for its length over land
/// and its earth (`Bill::build`). A cell of the link with no place yet is
/// given one, as `find` gives it, facing the other. The course is kept for
/// the year (`CourseBook::priced`), so a link two reckonings share is found
/// once, and laid as priced if it is put in hand (`plan`). None where no
/// course is graded (`billed` is false, or standing water stands between).
pub fn price_trunk(st: &mut State, l: usize, year: i64) -> Option<f64> {
    if st.wc.priced_year != year {
        st.wc.priced.clear();
        st.wc.priced_year = year;
    }
    if let Some(p) = st.wc.priced.get(&(l as u32)) {
        return Some(p.bill.build as f64);
    }
    let (w, h) = (st.world.W, st.world.H);
    let (c, m) = (l / 4, traffic::other_end(w, h, l / 4, l % 4)?);
    let y16 = year.clamp(i16::MIN as i64, i16::MAX as i64) as i16;
    ensure_worn(st);
    for (x, o) in [(c, m), (m, c)] {
        if st.wc.placed[x] == 0 {
            let far = if st.wc.placed[o] != 0 { CourseBook::at(st.wc.place[o]) } else { meeting(st, o) };
            let p = choose_place(st, x, &[far]);
            st.wc.place[x] = quant(p);
            st.wc.placed[x] = y16;
            st.wc.new_places.push(x as u32);
            st.wc.found.0 += 1;
        }
    }
    let town = st.urban.clone();
    let laid = lay(st, l, TRUNK, y16, &town);
    let (bill, samples) = laid.built?;
    let build = bill.build as f64;
    st.wc.priced.insert(l as u32, Planned { course: laid.course, samples, bill });
    Some(build)
}

/// The least that building link `l` as a trunk road can cost in `year`,
/// hand-months: its surface on the straight line between its
/// two places (a cell's meeting place where it has none yet), or its bill
/// where it was priced this year. A course runs from place to place and
/// moves no less than no earth, so a reckoning that fails at this fails at
/// the bill (but for a course that crosses standing water, whose surface is
/// not paid there).
pub fn trunk_floor(st: &State, l: usize, year: i64) -> f64 {
    if st.wc.priced_year == year {
        if let Some(p) = st.wc.priced.get(&(l as u32)) {
            return p.bill.build as f64;
        }
    }
    let (w, h) = (st.world.W, st.world.H);
    let Some(m) = traffic::other_end(w, h, l / 4, l % 4) else { return 0.0 };
    let at = |x: usize| if st.wc.placed[x] != 0 { CourseBook::at(st.wc.place[x]) } else { meeting(st, x) };
    let (a, b) = (at(l / 4), at(m));
    st.wc.prices.surface[TRUNK as usize] as f64 * ((b.0 - a.0) as f64).hypot((b.1 - a.1) as f64) * CELL_M as f64 / 1000.0
}

/// The trunk road's links put in hand: each is laid, when it
/// opens, on the course priced for it this year (`price_trunk`).
pub fn plan(st: &mut State, links: &[usize]) {
    for &l in links {
        if let Some(p) = st.wc.priced.get(&(l as u32)) {
            st.wc.planned.insert(l as u32, p.clone());
        }
    }
}

/// Places for the cells of `links` that have none, then a course for each link.
fn find(st: &mut State, links: &[usize], year: i16) {
    if links.is_empty() {
        return;
    }
    let N = st.N;
    ensure_worn(st);
    // the heaviest link first, by the weight carted over it this year
    let mut order = links.to_vec();
    let weight = |l: usize| st.tf.goods.get(l).copied().unwrap_or(0.0);
    order.sort_by(|&x, &y| weight(y).total_cmp(&weight(x)).then(x.cmp(&y)));
    let links = &order[..];
    // the ways that meet at each cell to be placed: the far ends of these links and of
    // the drawn links already there, at their places, or their meeting places if they have none yet
    let mut meet: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let (w, h) = (st.world.W, st.world.H);
    let other = move |l: usize| traffic::other_end(w, h, l / 4, l % 4).unwrap();
    for &l in links {
        let (c, m) = (l / 4, other(l));
        for (x, y) in [(c, m), (m, c)] {
            if st.wc.placed[x] == 0 {
                meet.entry(x).or_default().push(y);
            }
        }
    }
    let placed_before: Vec<bool> = (0..N).map(|c| st.wc.placed[c] != 0).collect();
    for (&c, far) in &meet {
        let others: Vec<(f32, f32)> = far.iter().map(|&o| if placed_before[o] { CourseBook::at(st.wc.place[o]) } else { meeting(st, o) }).collect();
        let p = choose_place(st, c, &others);
        st.wc.place[c] = quant(p);
        st.wc.placed[c] = year;
        st.wc.new_places.push(c as u32);
        st.wc.found.0 += 1;
    }
    let town: Vec<bool> = st.urban.clone();
    for &l in links {
        let (c, m) = (l / 4, other(l));
        let lv = st.road[c].min(3).min(st.road[m].min(3));
        let kind = kind_of(st, c, m, lv);
        // the trunk road's bill: a link the treasury paid for is laid on the course it paid for
        let laid = match st.wc.planned.remove(&(l as u32)).filter(|p| kind == TRUNK && p.course.pts.first() == Some(&st.wc.place[c]) && p.course.pts.last() == Some(&st.wc.place[m])) {
            Some(p) => Laid { course: Course { year, ..p.course }, built: Some((Bill { year, ..p.bill }, p.samples)), dropped: 0, edge: false },
            None => lay(st, l, kind, year, &town),
        };
        st.wc.dropped += laid.dropped;
        st.wc.edge += laid.edge as usize;
        if let Some((bill, samples)) = laid.built {
            st.wc.bills.push(bill);
            st.wc.made.insert(l as u32, samples);
        }
        wear_course(&mut st.wc, w, h, &laid.course.pts);
        st.wc.courses.insert(l as u32, laid.course);
        st.wc.new_courses.push(l as u32);
        st.wc.found.1 += 1;
    }
}

/// A link's course as `find` lays it: the course, with the builder's way its
/// bill and its formation, and what the search did for the measure.
#[derive(Clone)]
struct Laid {
    course: Course,
    built: Option<(Bill, Vec<[f32; 3]>)>,
    dropped: usize,
    edge: bool,
}

/// The course of link `l` (`c * 4 + slot`) for a road of `kind`, found in the
/// year `year` between its two cells' places, which must be chosen. Touches
/// the book only to read the ground (`know`) and count the refusals lifted.
fn lay(st: &mut State, l: usize, kind: u8, year: i16, town: &[bool]) -> Laid {
    let (w, h) = (st.world.W, st.world.H);
    let (c, m) = (l / 4, traffic::other_end(w, h, l / 4, l % 4).expect("a link on the map"));
    let (a, b) = (CourseBook::at(st.wc.place[c]), CourseBook::at(st.wc.place[m]));
    know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
    ensure_worn(st);
    let weight = st.tf.goods.get(l).copied().unwrap_or(0.0);
    let t0 = std::time::Instant::now();
    let at = |p: &[[u16; 2]]| p.iter().map(|&q| CourseBook::at(q)).collect::<Vec<(f32, f32)>>();
    let old = st.wc.courses.get(&(l as u32)).map(|old| at(&old.pts));
    let mut fd = Field::priced(st, a, b, kind, [c, m], town, 0, weight);
    // a trunk road's link priced again with nothing its search reads changed is laid on
    // the course it was found before (`Memo`)
    let key = (kind == TRUNK && !st.wc.plain).then(|| memo_key(&fd, a, b, old.as_deref(), weight));
    if let Some(k) = &key {
        if let Some(e) = st.wc.memo.0.get(&(l as u32)).filter(|e| &e.key == k) {
            let mut laid = e.laid.clone();
            laid.course.year = year;
            if let Some((bill, _)) = &mut laid.built {
                bill.year = year;
            }
            st.wc.lifted.0 += e.lifted.0;
            st.wc.lifted.1 += e.lifted.1;
            st.wc.searched[TRUNK as usize].remembered += 1;
            return laid;
        }
        if let Some(e) = st.wc.memo.0.get(&(l as u32)) {
            fd.along = e.along.clone();
        }
    }
    // the ways found for the link at other prices, all else as now (`Remembered::seen`)
    let mut seen = match (&key, st.wc.memo.0.get_mut(&(l as u32))) {
        (Some(k), Some(e)) if same_but_price(k, &e.key) => std::mem::take(&mut e.seen),
        _ => Vec::new(),
    };
    let lp = fd.build.map_or(f32::NAN, |bs| bs.lp);
    let lifted = st.wc.lifted;
    let (mut got, mut fd) = match bracket(&seen, lp) {
        Some(path) => {
            // the way found at the nearest price below and the nearest above is the way at
            // every price between: it is laid unsought, pulled taut at this year's
            let lf = st.world.landform.as_deref().expect("the new land");
            let land = OnLand { lf, w, h };
            let path: Vec<(usize, i32)> = path.iter().map(|&(i, k)| (i as usize, k)).collect();
            st.wc.searched[TRUNK as usize].bracketed += 1;
            (pull(&fd, &land, a, b, &path, fd.build.expect("a built way's box").g, false, 0), fd)
        }
        None => seek_in(st, fd, a, b, old.as_deref()),
    };
    if key.is_some() {
        let way = (got.found && !got.steep && !got.path.is_empty()).then(|| got.path.clone());
        let at = seen.partition_point(|x| x.0 < lp);
        seen.insert(at, (lp, way));
    }
    let along = std::mem::take(&mut got.squares);
    if !got.found {
        // no way within the carter's refusals: sought again over ground steeper than
        // the cart takes (a built way's search knows no cart), and then across water,
        // crossing as little of it as can be
        if kind == LANE {
            (got, fd) = seek(st, a, b, kind, [c, m], town, 1, weight, None);
            st.wc.lifted.0 += 1;
        }
        if !got.found {
            let states = got.states;
            (got, fd) = seek(st, a, b, kind, [c, m], town, 2, weight, None);
            got.states += states;
            st.wc.lifted.1 += 1;
        }
    }
    let s = &mut st.wc.searched[(kind as usize).min(2)];
    s.links += 1;
    s.states += got.states;
    s.secs += t0.elapsed().as_secs_f64();
    let mut pts = vec![st.wc.place[c]];
    pts.extend(got.mid.into_iter().map(quant));
    pts.push(st.wc.place[m]);
    pts.dedup();
    let mut levels = Vec::new();
    let mut built = None;
    if fd.build.is_some() {
        // a built way: the course found, its formation read back at the levels the search
        // carried to its corners (its bill, the search's sum), and beside it the straight line
        // and the course kept before, graded at the same grade; the course kept before is
        // kept where it bills less, which the search, bound by its bill, did not undercut
        let lf = st.world.landform.as_deref().expect("the new land");
        let land = OnLand { lf, w, h };
        let cands = [Some(at(&pts)), Some(vec![a, b]), old];
        let mut bill = [f32::NAN; 3];
        let mut graded: [Option<Graded>; 3] = [None, None, None];
        for i in 0..3 {
            if let Some(p) = &cands[i] {
                let pins = (i == 0 && got.ks.len() == p.len()).then_some(&got.ks[..]);
                graded[i] = grade(&fd, &land, p, got.g, pins);
                bill[i] = graded[i].as_ref().map_or(f32::NAN, |g| g.bill);
            }
        }
        let sum = [got.sum, bill[1], bill[2]];
        let kept = if bill[2] < bill[0] || (bill[0].is_nan() && !bill[2].is_nan()) { 2 } else if bill[0].is_nan() && !bill[1].is_nan() { 1 } else { 0 };
        if let (Some(g), Some(p)) = (graded[kept].take(), &cands[kept]) {
            pts = p.iter().map(|&q| quant(q)).collect();
            pts.dedup();
            levels = g.levels.iter().map(|&z| (z * 10.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16).collect();
            let km = p.windows(2).map(|q| (q[1].0 - q[0].0).hypot(q[1].1 - q[0].1)).sum::<f32>() * CELL_M / 1000.0;
            built = Some((Bill { link: l as u32, year, kind, km, weight, sum, bill, earth: g.earth, kept: kept as u8, steep_ends: got.steep, build: g.build }, g.samples));
        }
    }
    if levels.len() != pts.len() {
        levels.clear();
    }
    let laid = Laid { course: Course { year, kind, pts, levels }, built, dropped: got.dropped, edge: got.edge };
    if let Some(key) = key {
        let lifted = (st.wc.lifted.0 - lifted.0, st.wc.lifted.1 - lifted.1);
        st.wc.memo.0.insert(l as u32, Remembered { key, laid: laid.clone(), lifted, along, seen });
    }
    laid
}

/// Everything a built way's search and its grader read, as bits: the two
/// places, the weight and the prices, the box, the course kept before, the
/// formations made about the box, and the box's ground, town's price and
/// heights as earth moved has left them (the land itself, which the rest is
/// read from, never changes). Two searches that read the same find the same.
fn memo_key(fd: &Field, a: (f32, f32), b: (f32, f32), old: Option<&[(f32, f32)]>, weight: f32) -> Vec<u32> {
    let bs = fd.build.expect("a built way's box");
    let cw = &fd.carter;
    let mut k = Vec::with_capacity(16 + 6 * fd.made.len() + cw.open.len() + cw.town.len() + cw.h2.len());
    k.extend([a.0, a.1, b.0, b.1, weight, bs.lp, bs.surface, bs.b, bs.g].map(f32::to_bits));
    k.extend([fd.x0, fd.y0, fd.x1, fd.y1].map(|v| v as u32));
    match old {
        Some(p) => {
            k.push(p.len() as u32);
            k.extend(p.iter().flat_map(|q| [q.0.to_bits(), q.1.to_bits()]));
        }
        None => k.push(u32::MAX),
    }
    k.push(fd.made.len() as u32);
    k.extend(fd.made.iter().flatten().map(|v| v.to_bits()));
    k.extend(cw.open.iter().chain(&cw.town).chain(&cw.h2).map(|v| v.to_bits()));
    k
}

/// The trunk road's searches kept from one reckoning to the next: by link,
/// what its last search read (`memo_key`), the course it laid, the refusals
/// it lifted, and the squares of the way it found (a search of the link that
/// reads something changed is first sought over those alone, and the cost of
/// the way found there bounds it: `walk_built`). The treasury prices the same links year after year,
/// and most years nothing about some of them has changed.
#[derive(Clone, Default)]
pub struct Memo(BTreeMap<u32, Remembered>);

impl std::fmt::Debug for Memo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Memo({} links)", self.0.len())
    }
}

#[derive(Clone)]
struct Remembered {
    key: Vec<u32>,
    laid: Laid,
    lifted: (usize, usize),
    along: Vec<(isize, isize)>,
    /// By the price of a cell of length (`BuildStep::lp`), least first, the
    /// way over the squares each search found at it while all else it reads
    /// stayed as in `key` (None where it found none at the ruling grade).
    seen: Vec<(f32, Option<Vec<(u32, i32)>>)>,
}

/// Whether two of `memo_key`'s keys read the same but for the weight and the
/// price of a cell of length.
fn same_but_price(x: &[u32], y: &[u32]) -> bool {
    x.len() == y.len() && x.iter().zip(y).enumerate().all(|(i, (p, q))| i == 4 || i == 5 || p == q)
}

/// The way a trunk road's link takes at the price of a cell of length `lp`,
/// unsought, where the searches at the nearest price below it and the
/// nearest above (`Remembered::seen`), all else alike, found one and the
/// same way over the squares at the ruling grade. Every way's cost is a line
/// in the price, its earth and its length's: the least of them is concave in
/// it, and a line that is the least at two prices is the least at every
/// price between.
fn bracket(seen: &[(f32, Option<Vec<(u32, i32)>>)], lp: f32) -> Option<&Vec<(u32, i32)>> {
    let at = seen.partition_point(|x| x.0 < lp);
    let above = seen.get(at)?;
    // the nearest at or below: the one at `lp` itself where there is one
    let below = if above.0 == lp { above } else { seen.get(at.checked_sub(1)?)? };
    match (&below.1, &above.1) {
        (Some(p), Some(q)) if p == q => Some(p),
        _ => None,
    }
}

/// What the squares face this year: each cell's straight lengths of the kept
/// courses that come within half a cell of it. A course whose link the carts
/// no longer wear is faced as well: a town draws such a road as its own street.
fn lay_near(st: &mut State) {
    let (w, h) = (st.world.W, st.world.H);
    let b = &mut st.wc;
    b.near.iter_mut().for_each(|v| v.clear());
    for course in b.courses.values() {
        for pair in course.pts.windows(2) {
            let (p, q) = (CourseBook::at(pair[0]), CourseBook::at(pair[1]));
            let (x0, x1) = ((p.0.min(q.0) - 0.5).floor().max(0.0) as usize, ((p.0.max(q.0) + 0.5).floor().max(0.0) as usize).min(w - 1));
            let (y0, y1) = ((p.1.min(q.1) - 0.5).floor().max(0.0) as usize, ((p.1.max(q.1) + 0.5).floor().max(0.0) as usize).min(h - 1));
            for y in y0..=y1 {
                for x in x0..=x1 {
                    b.near[y * w + x].push([p.0, p.1, q.0, q.1]);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- the log

/// The log of the year's end: the places chosen and the courses found since
/// the last, and every link whose drawing changed.
fn tell(st: &mut State) {
    let b = &mut st.wc;
    b.new_places.sort_unstable();
    b.new_places.dedup();
    let places: Vec<(u32, [u16; 2], i16)> = b.new_places.iter().map(|&c| (c, b.place[c as usize], b.placed[c as usize])).collect();
    let mut links: BTreeMap<u32, (bool, Option<&Course>)> = BTreeMap::new();
    for &l in &b.new_courses {
        links.insert(l, (b.drawn[l as usize], b.courses.get(&l)));
    }
    for l in 0..b.drawn.len() {
        if b.drawn[l] != b.told_drawn[l] {
            links.entry(l as u32).or_insert((b.drawn[l], None));
        }
    }
    let year_links: Vec<(u32, bool, Option<Course>)> = links.into_iter().map(|(l, (d, c))| (l, d, c.cloned())).collect();
    b.log = encode(&places, &year_links);
    b.told_drawn.clone_from(&b.drawn);
    b.new_places.clear();
    b.new_courses.clear();
    b.told += 1;
}

/// Everything the book holds, as one year's log from nothing: for a live
/// game that has missed a year's end.
pub fn whole(st: &State) -> Vec<u8> {
    let b = &st.wc;
    let places: Vec<(u32, [u16; 2], i16)> = (0..b.placed.len()).filter(|&c| b.placed[c] != 0).map(|c| (c as u32, b.place[c], b.placed[c])).collect();
    let mut links: BTreeMap<u32, (bool, Option<Course>)> = BTreeMap::new();
    for (&l, c) in &b.courses {
        links.insert(l, (b.told_drawn[l as usize], Some(c.clone())));
    }
    for l in 0..b.told_drawn.len() {
        if b.told_drawn[l] {
            links.entry(l as u32).or_insert((true, None));
        }
    }
    let list: Vec<(u32, bool, Option<Course>)> = links.into_iter().map(|(l, (d, c))| (l, d, c)).collect();
    encode(&places, &list)
}

fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn get_varint(bytes: &[u8], i: &mut usize) -> Result<u64, String> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let Some(&b) = bytes.get(*i) else { return Err("the ways' log ends in the middle of a number".into()) };
        *i += 1;
        v |= ((b & 0x7f) as u64) << shift;
        if b < 0x80 {
            return Ok(v);
        }
    }
    Err("the ways' log has a number too long to be one".into())
}

fn zig(d: i64) -> u64 {
    if d >= 0 { 2 * d as u64 } else { (-2 * d - 1) as u64 }
}

fn zag(z: u64) -> i64 {
    if z % 2 == 0 { (z / 2) as i64 } else { -((z / 2) as i64) - 1 }
}

/// What the record's header says of the ways' log; a later layout gets a higher number.
pub const LOG_LAYOUT: u32 = 1;

/// A year's log in bytes, as `encode_year` lays it out.
fn encode(places: &[(u32, [u16; 2], i16)], links: &[(u32, bool, Option<Course>)]) -> Vec<u8> {
    let mut out = Vec::new();
    put_varint(&mut out, places.len() as u64);
    let mut prev = 0u32;
    for &(c, p, y) in places {
        put_varint(&mut out, (c - prev) as u64);
        prev = c;
        out.extend_from_slice(&p[0].to_le_bytes());
        out.extend_from_slice(&p[1].to_le_bytes());
        put_varint(&mut out, zig(y as i64));
    }
    put_varint(&mut out, links.len() as u64);
    let mut prev = 0u32;
    for (l, drawn, course) in links {
        put_varint(&mut out, (l - prev) as u64);
        prev = *l;
        let levels = course.as_ref().is_some_and(|c| !c.levels.is_empty());
        out.push(*drawn as u8 | (course.is_some() as u8) << 1 | (levels as u8) << 2);
        if let Some(c) = course {
            put_varint(&mut out, zig(c.year as i64));
            out.push(c.kind);
            put_varint(&mut out, c.pts.len() as u64);
            let mut at = [0i64, 0i64];
            for p in &c.pts {
                put_varint(&mut out, zig(p[0] as i64 - at[0]));
                put_varint(&mut out, zig(p[1] as i64 - at[1]));
                at = [p[0] as i64, p[1] as i64];
            }
            // the builder's way: each point's level, the step from the one before in decimetres
            let mut z = 0i64;
            for &v in &c.levels {
                put_varint(&mut out, zig(v as i64 - z));
                z = v as i64;
            }
        }
    }
    out
}

/// One year of the ways' log, read back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaysYear {
    /// The cells placed: (cell, its place in `UNIT`s, the year it was chosen).
    pub places: Vec<(u32, [u16; 2], i16)>,
    /// The links whose drawing changed or whose course was found: (link
    /// `c * 4 + slot`, drawn from this year, its course where it was found).
    pub links: Vec<(u32, bool, Option<Course>)>,
}

/// A year's bytes of the ways' log (`way_log`): the number of cells placed;
/// for each, the cell less the one before (the first less 0), its place as two
/// little-endian `u16`s in `UNIT`s (1/256 of a cell), the year it was chosen,
/// zigzagged; then the number of links; for each, the link (`c * 4 + slot`,
/// the core's `traffic::SLOTS`) less the one before, a byte (1: drawn from this
/// year on; 2: its course follows; 4: its levels follow), and where its course
/// follows: the year it was found, zigzagged, its kind (`KINDS`), its number of
/// points, and each point as the zigzagged step from the one before in `UNIT`s
/// (the first from nought); where its levels follow (a turnpike's or a trunk
/// road's), each point's formation level in decimetres, as the
/// zigzagged step from the one before (the first from nought). A course's first point is the place of the link's own cell `c`,
/// and its last that of its neighbour. Every number but the place's halves and
/// the two single bytes is a varint, seven bits a byte, low first.
pub fn encode_year(year: &WaysYear) -> Vec<u8> {
    encode(&year.places, &year.links)
}

/// A year of the ways' log read back (`encode_year`), or what is wrong with the bytes.
pub fn decode_year(bytes: &[u8]) -> Result<WaysYear, String> {
    let mut out = WaysYear::default();
    if bytes.is_empty() {
        return Ok(out);
    }
    let mut i = 0usize;
    let n = get_varint(bytes, &mut i)?;
    let mut c = 0u64;
    for _ in 0..n {
        c += get_varint(bytes, &mut i)?;
        let Some(b) = bytes.get(i..i + 4) else { return Err("the ways' log ends in the middle of a place".into()) };
        i += 4;
        let p = [u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]])];
        let y = zag(get_varint(bytes, &mut i)?) as i16;
        out.places.push((c as u32, p, y));
    }
    let n = get_varint(bytes, &mut i)?;
    let mut l = 0u64;
    for _ in 0..n {
        l += get_varint(bytes, &mut i)?;
        let Some(&flags) = bytes.get(i) else { return Err("the ways' log ends in the middle of a link".into()) };
        i += 1;
        let course = if flags & 2 != 0 {
            let year = zag(get_varint(bytes, &mut i)?) as i16;
            let Some(&kind) = bytes.get(i) else { return Err("the ways' log ends in the middle of a course".into()) };
            i += 1;
            let k = get_varint(bytes, &mut i)?;
            let mut at = [0i64, 0i64];
            let mut pts = Vec::with_capacity(k as usize);
            for _ in 0..k {
                at[0] += zag(get_varint(bytes, &mut i)?);
                at[1] += zag(get_varint(bytes, &mut i)?);
                pts.push([at[0].clamp(0, u16::MAX as i64) as u16, at[1].clamp(0, u16::MAX as i64) as u16]);
            }
            let mut levels = Vec::new();
            if flags & 4 != 0 {
                let mut z = 0i64;
                for _ in 0..k {
                    z += zag(get_varint(bytes, &mut i)?);
                    levels.push(z.clamp(i16::MIN as i64, i16::MAX as i64) as i16);
                }
            }
            Some(Course { year, kind, pts, levels })
        } else {
            None
        };
        out.links.push((l as u32, flags & 1 != 0, course));
    }
    Ok(out)
}

// ---------------------------------------------------------------- measures

/// The share of the drawn courses' length within `deg` degrees of the eight
/// directions of the map (the measure of the lattice the roads' pieces used).
pub fn share_on_eight(st: &State, deg: f32) -> (f64, f64) {
    let b = &st.wc;
    let (mut on, mut all) = (0.0f64, 0.0f64);
    for (&l, c) in &b.courses {
        if !b.drawn[l as usize] {
            continue;
        }
        for pair in c.pts.windows(2) {
            let (p, q) = (CourseBook::at(pair[0]), CourseBook::at(pair[1]));
            let len = (q.0 - p.0).hypot(q.1 - p.1) as f64;
            if len < 1e-6 {
                continue;
            }
            let a = (q.1 - p.1).atan2(q.0 - p.0).to_degrees().rem_euclid(45.0);
            if a.min(45.0 - a) <= deg {
                on += len;
            }
            all += len;
        }
    }
    (on, all)
}

/// Distance in squares (125 m) from a spot in cells to the nearest kept
/// course about its cell, if any comes within half a cell of it.
pub fn to_course(st: &State, x: f32, y: f32) -> Option<f32> {
    let w = st.world.W;
    let c = (y.floor().max(0.0) as usize).min(st.world.H - 1) * w + (x.floor().max(0.0) as usize).min(w - 1);
    st.wc.near.get(c)?.iter().map(|s| seg_dist(x, y, s) * FINE as f32).reduce(f32::min)
}

/// What the probe of the true line counts over the courses drawn in a year
/// (`probe`; docs/rules/courses.md, "The true line").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineProbe {
    /// The courses drawn.
    pub courses: usize,
    /// Their length, km, and their corners (the points between their two places).
    pub km: f64,
    pub corners: usize,
    /// Their length on ground steeper than their kind's ruling grade, km, and
    /// their corners on such ground.
    pub steep_km: f64,
    pub steep_corners: usize,
    /// Their length within one square (125 m) of another drawn course, km.
    pub near_km: f64,
    /// Their length further than one square from both their own ends, km, and
    /// the part of it within one square of another drawn course.
    pub mid_km: f64,
    pub mid_near_km: f64,
    /// Of their length away from their own ends, the part within a quarter of
    /// a square (31 m) of another drawn course: on the same way, shared, km.
    /// What is near and not shared runs beside another course.
    pub mid_shared_km: f64,
    /// The courses that share some of their length away from their ends.
    pub joining: usize,
    /// Their length over standing water (the sea and the lakes), away from
    /// the squares of their own two places, km.
    pub water_km: f64,
    /// Their corners that could be dropped for a lower price on the true line
    /// (`droppable`).
    pub droppable: usize,
}

/// The length of the straight line from `p` to `q`, in cells, over standing
/// water (the sea and the lakes), read every eighth of a square, leaving out
/// the squares of the course's two ends `a` and `b`. The ground must be known.
fn water_on(st: &State, p: (f32, f32), q: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let f = FINE as f32;
    let (fw, fh) = (st.world.W * FINE, st.world.H * FINE);
    let sq = |x: f32, y: f32| (((x * f).max(0.0) as usize).min(fw - 1), ((y * f).max(0.0) as usize).min(fh - 1));
    let ends = [sq(a.0, a.1), sq(b.0, b.1)];
    let dist = (q.0 - p.0).hypot(q.1 - p.1);
    let k = ((dist * f * 8.0).ceil() as usize).max(1);
    let mut out = 0.0;
    for s in 0..k {
        let t = (s as f32 + 0.5) / k as f32;
        let (sx, sy) = sq(p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
        if !ends.contains(&(sx, sy)) && st.wc.patches[(sy / FINE) * st.world.W + sx / FINE].as_deref().is_some_and(|pa| pa.ground[(sy % FINE) * FINE + sx % FINE] == WATER_SQ) {
            out += dist / k as f32;
        }
    }
    out
}

/// The grade of the ground at a spot in cells, rise over run, read across a
/// square (half a square each way), as a cell's place reads it.
fn grade_at(l: &OnLand, x: f32, y: f32) -> f32 {
    let d = 0.5 / FINE as f32;
    let m = |x: f32, y: f32| crossings::metres_at(l, x, y);
    (m(x + d, y) - m(x - d, y)).hypot(m(x, y + d) - m(x, y - d)) / (CELL_M / FINE as f32)
}

/// How many corners of link `l`'s kept course could be dropped for a lower
/// price: corners where the straight line from the corner before to the
/// corner after costs less, on the true line, than the two lines through it,
/// priced as `seek` prices its kind in the box round its two places, with
/// the towns as they stand now (a built course's pieces between its corners'
/// kept levels, at the grade it was laid at). A course is laid with none, but
/// its own wear and formation, laid with it, may make one droppable when read again.
pub fn droppable(st: &mut State, l: u32) -> usize {
    let Some(course) = st.wc.courses.get(&l) else { return 0 };
    let pts: Vec<(f32, f32)> = course.pts.iter().map(|&p| CourseBook::at(p)).collect();
    let ks: Vec<i32> = course.levels.iter().map(|&dm| (dm as f32 / 10.0 / RES).round() as i32).collect();
    let kind = course.kind;
    if pts.len() < 3 {
        return 0;
    }
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let c = l as usize / 4;
    let Some(m) = traffic::other_end(st.world.W, st.world.H, c, l as usize % 4) else { return 0 };
    know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
    ensure_worn(st);
    let g = laid_grade(st, l, kind);
    let fd = Field::priced(st, a, b, kind, [c, m], &st.urban, 0, st.tf.goods.get(l as usize).copied().unwrap_or(0.0));
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    let range = fd.levels();
    let line = |i: usize, j: usize| {
        if fd.build.is_some() {
            if ks.len() != pts.len() {
                return None;
            }
            let c = fd.pinned(&land, pts[i], ks[i], pts[j], ks[j], g, range, f32::INFINITY);
            c.is_finite().then_some(c)
        } else {
            fd.line(&land, pts[i], pts[j])
        }
    };
    (1..pts.len() - 1)
        .filter(|&i| match (line(i - 1, i + 1), line(i - 1, i), line(i, i + 1)) {
            (Some(past), Some(x), Some(y)) => past < x + y,
            _ => false,
        })
        .count()
}

/// The grade link `l`'s kept built course of `kind` was laid at: its kind's
/// ruling grade, or the steepest of its formation where that is steeper (a
/// course whose ends lay further apart than the ruling climbs): a rise more
/// than half a level beyond the ruling's over its run, read half a level up,
/// so that the spots read back from the formation do not round the climb out
/// of reach.
fn laid_grade(st: &State, l: u32, kind: u8) -> f32 {
    let mut g = 1.0 / ruling(kind);
    if let Some(m) = st.wc.made.get(&l) {
        for p in m.windows(2) {
            let run = (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]) * CELL_M;
            let rise = (p[1][2] - p[0][2]).abs();
            if run > 0.0 && rise - run / ruling(kind) > 0.5 * RES {
                g = g.max((rise + 0.5 * RES) / run);
            }
        }
    }
    g
}

/// The earth link `l`'s kept built course would move if it were graded again
/// now, as `find` grades it, at the grade it was laid at, over its own
/// formation (where another course's crosses it, its own is read there), m3:
/// none where the kept levels still serve. None where the link has no built
/// course or the grader refuses it.
pub fn regraded_earth(st: &mut State, l: u32) -> Option<f32> {
    let course = st.wc.courses.get(&l)?;
    if course.levels.is_empty() {
        return None;
    }
    let pts: Vec<(f32, f32)> = course.pts.iter().map(|&p| CourseBook::at(p)).collect();
    let kind = course.kind;
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let c = l as usize / 4;
    let m = traffic::other_end(st.world.W, st.world.H, c, l as usize % 4)?;
    know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
    ensure_worn(st);
    let g = laid_grade(st, l, kind);
    let mut fd = Field::priced(st, a, b, kind, [c, m], &st.urban, 2, st.tf.goods.get(l as usize).copied().unwrap_or(0.0));
    if let Some(samples) = st.wc.made.get(&l) {
        // each sample first, so a spot of the formation reads its own sample where a leg of a
        // hairpin passes near it
        fd.made = samples.iter().map(|s| [s[0], s[1], s[2], s[0], s[1], s[2]]).chain(samples.windows(2).map(|p| [p[0][0], p[0][1], p[0][2], p[1][0], p[1][1], p[1][2]])).collect();
        fd.made_at = index_made(&fd.made, (fd.x0, fd.y0, fd.x0 + fd.nx as isize - 1, fd.y0 + fd.ny as isize - 1));
    }
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    grade(&fd, &land, &pts, g, None).map(|g| g.earth)
}

/// A stretch of a drawn course over standing water as the land's nodes have
/// it (the node nearest each spot is under the sea or a lake, which is where
/// the picture draws the water's edge: halfway from a node of water to one of
/// land): the link, its road's kind, the year its course was found, the
/// stretch's length in metres, how much of that the search's own squares take
/// for water (`WATER_SQ`), the deepest node under it (metres below the sea;
/// nought under a lake) and its middle, in cells.
#[derive(Clone, Debug)]
pub struct WaterRun {
    pub link: u32,
    pub kind: u8,
    pub year: i16,
    pub metres: f32,
    pub searched: f32,
    pub deepest: f32,
    pub at: (f32, f32),
}

/// Every stretch of the drawn courses that lies over standing water, read
/// every eighth of a square (16 m) along each course. Reads the ground
/// (`know`) and changes nothing else. For the measure of what the roads do
/// about water (docs/designs/globe.md, "Before 0.3.0").
pub fn water_runs(st: &mut State) -> Vec<WaterRun> {
    let mut out = Vec::new();
    if !st.wc.kept() || st.world.landform.is_none() {
        return out;
    }
    let f = FINE as f32;
    let (w, h, fw, fh) = (st.world.W, st.world.H, st.world.W * FINE, st.world.H * FINE);
    let drawn: Vec<u32> = st.wc.courses.keys().copied().filter(|&l| st.wc.drawn[l as usize]).collect();
    for l in drawn {
        let (kind, year) = (st.wc.courses[&l].kind, st.wc.courses[&l].year);
        let pts: Vec<(f32, f32)> = st.wc.courses[&l].pts.iter().map(|&p| CourseBook::at(p)).collect();
        let lo = pts.iter().fold((f32::INFINITY, f32::INFINITY), |a, p| (a.0.min(p.0), a.1.min(p.1)));
        let hi = pts.iter().fold((f32::NEG_INFINITY, f32::NEG_INFINITY), |a, p| (a.0.max(p.0), a.1.max(p.1)));
        know(st, lo, hi);
        let lf = st.world.landform.as_deref().expect("the new land");
        let land = OnLand { lf, w, h };
        // (length so far, of it on the search's water, deepest, where it began) of the stretch being walked
        let mut run: Option<(f32, f32, f32, (f32, f32))> = None;
        let mut last = pts[0];
        let mut close = |run: &mut Option<(f32, f32, f32, (f32, f32))>, last: (f32, f32)| {
            if let Some((metres, searched, deepest, from)) = run.take() {
                out.push(WaterRun { link: l, kind, year, metres, searched, deepest, at: (0.5 * (from.0 + last.0), 0.5 * (from.1 + last.1)) });
            }
        };
        for pair in pts.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let dist = (q.0 - p.0).hypot(q.1 - p.1);
            let k = ((dist * f * 8.0).ceil() as usize).max(1);
            for s in 0..k {
                let t = (s as f32 + 0.5) / k as f32;
                let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                let (sx, sy) = (((x * f).max(0.0) as usize).min(fw - 1), ((y * f).max(0.0) as usize).min(fh - 1));
                let pa = st.wc.patches[(sy / FINE) * w + sx / FINE].as_deref().expect("the ground is known");
                let n = crossings::node_at(&land, x, y);
                if lf.height[n] <= 0.0 || land.lake(n) > 0 {
                    let step = dist / k as f32 * CELL_M;
                    let r = run.get_or_insert((0.0, 0.0, 0.0, (x, y)));
                    r.0 += step;
                    if pa.ground[(sy % FINE) * FINE + sx % FINE] == WATER_SQ {
                        r.1 += step;
                    }
                    r.2 = r.2.max(-lf.height[n].min(0.0));
                } else {
                    close(&mut run, last);
                }
                last = (x, y);
            }
        }
        close(&mut run, last);
    }
    out
}

/// The probe of the true line, over the courses drawn this year: their corners
/// on ground steeper than their kind's ruling grade, how much of their length
/// runs within one square of another drawn course, and their corners that
/// could be dropped for a lower price. Reads the ground (`know`) and changes
/// nothing else.
pub fn probe(st: &mut State) -> LineProbe {
    let mut out = LineProbe::default();
    if !st.wc.kept() || st.world.landform.is_none() {
        return out;
    }
    let (w, h) = (st.world.W, st.world.H);
    let f = FINE as f32;
    let drawn: Vec<u32> = st.wc.courses.keys().copied().filter(|&l| st.wc.drawn[l as usize]).collect();
    // each drawn course's straight lengths, by the cells within a square of them
    let mut cells: Vec<Vec<(u32, [f32; 4])>> = vec![Vec::new(); w * h];
    for &l in &drawn {
        for pair in st.wc.courses[&l].pts.windows(2) {
            let (p, q) = (CourseBook::at(pair[0]), CourseBook::at(pair[1]));
            let r = 1.0 / f;
            let (x0, x1) = ((p.0.min(q.0) - r).floor().max(0.0) as usize, ((p.0.max(q.0) + r).floor().max(0.0) as usize).min(w - 1));
            let (y0, y1) = ((p.1.min(q.1) - r).floor().max(0.0) as usize, ((p.1.max(q.1) + r).floor().max(0.0) as usize).min(h - 1));
            for y in y0..=y1 {
                for x in x0..=x1 {
                    cells[y * w + x].push((l, [p.0, p.1, q.0, q.1]));
                }
            }
        }
    }
    let km = (CELL_M / 1000.0) as f64;
    {
        let lf = st.world.landform.as_deref().unwrap();
        let land = OnLand { lf, w, h };
        for &l in &drawn {
            let course = &st.wc.courses[&l];
            // (a lane at its old ruling, 1 in 12, so that the measure reads as it did)
            let steep = 1.0 / if course.kind == LANE { 12.0 } else { ruling(course.kind) };
            let pts: Vec<(f32, f32)> = course.pts.iter().map(|&p| CourseBook::at(p)).collect();
            let (a, b) = (pts[0], pts[pts.len() - 1]);
            out.courses += 1;
            let mut joins = false;
            for &p in &pts[1..pts.len().saturating_sub(1).max(1)] {
                out.corners += 1;
                if grade_at(&land, p.0, p.1) > steep {
                    out.steep_corners += 1;
                }
            }
            for pair in pts.windows(2) {
                let (p, q) = (pair[0], pair[1]);
                let dist = (q.0 - p.0).hypot(q.1 - p.1);
                // read every half square, at the middle of each piece
                let k = ((dist * f * 2.0).ceil() as usize).max(1);
                let len = (dist / k as f32) as f64 * km;
                for s in 0..k {
                    let t = (s as f32 + 0.5) / k as f32;
                    let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                    out.km += len;
                    if grade_at(&land, x, y) > steep {
                        out.steep_km += len;
                    }
                    let c = (y.floor().max(0.0) as usize).min(h - 1) * w + (x.floor().max(0.0) as usize).min(w - 1);
                    let d = cells[c].iter().filter(|&&(o, _)| o != l).map(|(_, s)| seg_dist(x, y, s) * f).fold(f32::INFINITY, f32::min);
                    let near = d <= 1.0;
                    let mid = (x - a.0).hypot(y - a.1) * f > 1.0 && (x - b.0).hypot(y - b.1) * f > 1.0;
                    if near {
                        out.near_km += len;
                    }
                    if mid {
                        out.mid_km += len;
                        if near {
                            out.mid_near_km += len;
                        }
                        if d <= 0.25 {
                            out.mid_shared_km += len;
                            joins = true;
                        }
                    }
                }
            }
            out.joining += joins as usize;
            out.water_km += pts.windows(2).map(|p| water_on(st, p[0], p[1], a, b)).sum::<f32>() as f64 * km;
        }
    }
    for &l in &drawn {
        out.droppable += droppable(st, l);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A land that is one tilted plane, `gx` and `gy` metres a metre east and
    /// south, 1,000 m high at the corner, nodes 500 m apart as the core's are,
    /// on a map of 12 by 12 cells, with no water.
    struct Plane {
        height: Vec<f32>,
    }

    const NODES: usize = 4;
    const SIDE: usize = 12;

    impl Plane {
        fn new(gx: f32, gy: f32) -> Plane {
            Plane::shaped(|x, y| 1000.0 + gx * x + gy * y)
        }

        /// A land whose height at each node is `h` of its place in metres from the corner.
        fn shaped(h: impl Fn(f32, f32) -> f32) -> Plane {
            let n = NODES * SIDE;
            let at = |i: usize| (i as f32 + 0.5) / NODES as f32 * CELL_M;
            Plane { height: (0..n * n).map(|k| h(at(k % n), at(k / n))).collect() }
        }
    }

    impl Fine for Plane {
        fn cells(&self) -> (usize, usize) {
            (SIDE, SIDE)
        }
        fn grid(&self) -> (usize, usize, usize) {
            (NODES, NODES * SIDE, NODES * SIDE)
        }
        fn height(&self) -> &[f32] {
            &self.height
        }
        fn lake(&self, _: usize) -> u8 {
            0
        }
        fn wet(&self, _: usize) -> u8 {
            0
        }
        fn lake_level(&self, _: u8) -> f32 {
            0.0
        }
        fn rivers(&self) -> usize {
            0
        }
        fn points(&self, _: usize) -> usize {
            0
        }
        fn point(&self, _: usize, _: usize) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn width(&self, _: usize) -> &[f32] {
            &[]
        }
        fn level(&self, _: usize) -> &[f32] {
            &[]
        }
        fn flow(&self, _: usize) -> &[f32] {
            &[]
        }
    }

    /// The box `Field::new` lays round `a` and `b` for a road of `kind`, on
    /// the plane, with its ground at the squares' middles and nothing dear.
    /// The box round `a` and `b` priced as a lane, each square's resistance
    /// against a worn way's given by `rr` from the square's place on the map
    /// (in squares), no town.
    fn carter_field(l: &Plane, a: (f32, f32), b: (f32, f32), rr: impl Fn(isize, isize) -> f32) -> Field {
        let f = FINE as f32;
        let fw = (SIDE * FINE) as isize;
        let (x0, y0) = ((((a.0.min(b.0) - PAD) * f).floor() as isize).max(0), (((a.1.min(b.1) - PAD) * f).floor() as isize).max(0));
        let (x1, y1) = ((((a.0.max(b.0) + PAD) * f).floor() as isize).min(fw - 1), (((a.1.max(b.1) + PAD) * f).floor() as isize).min(fw - 1));
        let (nx, ny) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
        let r: Vec<f32> = (0..nx * ny).map(|i| rr(x0 + (i % nx) as isize, y0 + (i / nx) as isize)).collect();
        let (hx, hy) = (2 * nx + 1, 2 * ny + 1);
        let h2 = (0..hx * hy).map(|k| crossings::metres_at(l, (x0 as f32 + 0.5 * (k % hx) as f32) / f, (y0 as f32 + 0.5 * (k / hx) as f32) / f)).collect();
        let carter = Carter { open: r.clone(), rr: r, segs: Vec::new(), town: vec![0.0; nx * ny], h2, lift: 0 };
        Field { x0, y0, x1, y1, nx, ny, carter, build: None, made: Vec::new(), made_at: Vec::new(), plain: false, along: Vec::new() }
    }

    /// The same box priced as a built way of `kind` (the builder's way), a cell
    /// of its length costing `lp` hand-months, on open ground, with the kept
    /// built formations `made` (pieces between samples, as `Field::priced` lays them).
    fn builder_field(l: &Plane, a: (f32, f32), b: (f32, f32), kind: u8, lp: f32, made: Vec<[f32; 6]>) -> Field {
        let mut fd = carter_field(l, a, b, |_, _| R_OPEN / R_WAY);
        fd.made_at = index_made(&made, (fd.x0, fd.y0, fd.x1, fd.y1));
        fd.made = made;
        fd.build = Some(BuildStep { lp, surface: lp, b: WIDTH[kind as usize], g: 1.0 / ruling(kind) });
        let f = FINE as f32;
        let hx = 2 * fd.nx + 1;
        let h2: Vec<f32> = (0..hx * (2 * fd.ny + 1)).map(|k| fd.ground_at(l, (fd.x0 as f32 + 0.5 * (k % hx) as f32) / f, (fd.y0 as f32 + 0.5 * (k / hx) as f32) / f)).collect();
        fd.carter.h2 = h2;
        fd
    }

    /// A hill 150 m high and about 700 m across, at (5.5, 6.0) cells, on level ground.
    fn hill() -> Plane {
        Plane::shaped(|x, y| 1000.0 + 150.0 * (-((x - 5.5 * CELL_M).powi(2) + (y - 6.0 * CELL_M).powi(2)) / (700.0f32 * 700.0)).exp())
    }

    fn length(pts: &[(f32, f32)]) -> f32 {
        pts.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum()
    }

    #[test]
    fn the_builders_search_sums_what_its_course_bills_and_holds_its_grade() {
        // a sample 4 m deep in a cutting, for 100 m of turnpike: its width times its depth and the two side slopes
        assert!((earth_at(6.7, 4.0, 100.0) / EARTH - 100.0 * (6.7 * 4.0 + 1.5 * 16.0)).abs() < 1e-1);
        assert_eq!(earth_at(6.7, -4.0, 100.0), earth_at(6.7, 4.0, 100.0), "a bank as a cutting");
        // over a hill, for a quiet road and a busy one: the bill of the course found is the
        // search's sum along it, its formation never climbs steeper than 1 in 20, and no
        // course bills more than the straight line
        let l = hill();
        for (a, b) in [((4.6, 6.0), (6.4, 6.0)), ((4.5, 6.2), (6.5, 5.9))] {
            for lp in [2.0, 200.0, 20000.0] {
                let fd = builder_field(&l, a, b, TURNPIKE, lp, Vec::new());
                let got = walk_built(&fd, &l, a, b, f32::INFINITY);
                assert!(got.found && !got.steep);
                let pts = course(&fd, &l, a, b);
                let g = grade(&fd, &l, &pts, got.g, None).unwrap();
                assert!(g.bill <= got.sum * (1.0 + 1e-5) && g.bill >= got.sum * (1.0 - 1e-3), "from {a:?} at {lp}: bill {} against the search's sum {}", g.bill, got.sum);
                let straight = grade(&fd, &l, &[a, b], got.g, None).unwrap();
                assert!(g.bill <= straight.bill * (1.0 + 1e-5), "from {a:?} at {lp}: bill {} against the straight line's {}", g.bill, straight.bill);
                for p in g.samples.windows(2) {
                    let run = (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]) * CELL_M;
                    assert!((p[1][2] - p[0][2]).abs() <= run / 20.0 + 1e-3, "{p:?}");
                }
            }
        }
    }

    #[test]
    fn a_course_regraded_onto_its_own_levels_bills_no_earth() {
        let l = hill();
        let (a, b) = ((4.6, 6.1), (6.4, 5.8));
        let fd = builder_field(&l, a, b, TURNPIKE, 10.0, Vec::new());
        let pts = course(&fd, &l, a, b);
        let first = grade(&fd, &l, &pts, 1.0 / 20.0, None).unwrap();
        assert!(first.earth > 1000.0, "the hill takes earth: {}", first.earth);
        let made: Vec<[f32; 6]> = first.samples.windows(2).map(|p| [p[0][0], p[0][1], p[0][2], p[1][0], p[1][1], p[1][2]]).collect();
        let fd = builder_field(&l, a, b, TURNPIKE, 10.0, made);
        let again = grade(&fd, &l, &pts, 1.0 / 20.0, None).unwrap();
        assert_eq!(again.earth, 0.0, "regraded onto its own levels");
        assert_eq!(again.levels, first.levels);
        // the length is billed as before
        assert!((again.bill - (first.bill - EARTH * first.earth)).abs() < 1e-3 * again.bill);
    }

    #[test]
    fn of_two_links_alike_but_for_traffic_the_busier_is_never_the_longer() {
        let l = hill();
        let mut lengths = Vec::new();
        for (a, b) in [((4.6, 6.0), (6.4, 6.0)), ((4.5, 6.2), (6.5, 5.9)), ((5.5, 5.0), (5.4, 7.0))] {
            let mut prev = f32::INFINITY;
            for lp in [2.0, 20.0, 200.0, 2000.0, 20000.0] {
                let fd = builder_field(&l, a, b, TURNPIKE, lp, Vec::new());
                let len = length(&course(&fd, &l, a, b));
                assert!(len <= prev + 1e-4, "from {a:?} to {b:?}: {len} cells at {lp} a cell, {prev} at less");
                prev = len;
                lengths.push(len);
            }
        }
        // and the quiet ones go round the hill, the busy ones over it
        assert!(lengths[0] > lengths[4] + 0.01, "{lengths:?}");
    }

    /// A course's points, its two ends first and last.
    fn course(fd: &Field, l: &Plane, a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
        let got = if fd.build.is_some() { walk_built(fd, l, a, b, f32::INFINITY) } else { walk(fd, l, a, b) };
        assert!(got.found, "a way is found");
        let mut pts = vec![a];
        pts.extend(got.mid);
        pts.push(b);
        pts
    }

    #[test]
    fn the_carters_way_runs_straight_over_a_slope_gentler_than_the_cart_takes() {
        // 1 in 8 falling to the south-east, and a link up and across it
        let l = Plane::new(0.6 / 8.0, 0.8 / 8.0);
        for (a, b) in [((4.3, 7.6), (5.4, 5.2)), ((4.1, 4.2), (6.0, 6.9)), ((7.7, 4.4), (4.6, 7.1))] {
            let fd = carter_field(&l, a, b, |_, _| R_OPEN / R_WAY);
            let pts = course(&fd, &l, a, b);
            assert_eq!(pts, vec![a, b], "the course from {a:?} to {b:?} is the straight line");
            // and it costs its length on open ground and half its rise and fall
            let (cost, dist) = (fd.line(&l, a, b).unwrap(), (b.0 - a.0).hypot(b.1 - a.1));
            let dh = (crossings::metres_at(&l, b.0, b.1) - crossings::metres_at(&l, a.0, a.1)).abs();
            let want = 2.0 * dist + 0.5 * dh / (R_WAY * CELL_M);
            assert!((cost - want).abs() < 1e-3 * want, "{cost} against {want}");
        }
    }

    #[test]
    fn on_a_slope_steeper_than_the_cart_takes_the_way_winds_within_the_limit() {
        // 1 in 4 rising to the south: straight up it is refused
        let l = Plane::new(0.0, 0.25);
        let (a, b) = ((5.5, 4.2), (5.6, 5.9));
        let fd = carter_field(&l, a, b, |_, _| R_OPEN / R_WAY);
        assert!(fd.line(&l, a, b).is_none(), "the straight line up the slope is refused");
        let pts = course(&fd, &l, a, b);
        assert!(pts.len() > 2, "the way winds");
        // (the first and last pieces join a place to the middle of a square beside its own,
        // as the way over the squares leaves it, and are not read against the limit)
        for p in pts[1..pts.len() - 1].windows(2) {
            let (dist, dh) = ((p[1].0 - p[0].0).hypot(p[1].1 - p[0].1), (crossings::metres_at(&l, p[1].0, p[1].1) - crossings::metres_at(&l, p[0].0, p[0].1)).abs());
            assert!(dh <= CART_LIMIT * dist * CELL_M * 1.001, "a piece of {dist} cells climbs {dh} m: {pts:?}");
        }
    }

    #[test]
    fn a_way_follows_a_worn_way_where_the_way_round_costs_less_than_the_open_ground_saved() {
        let l = Plane::new(0.0, 0.0);
        let f = FINE as f32;
        // a worn way along the squares of row 5 cells + 2 squares, from 3 cells to 9
        let row = (5.0 * f) as isize + 2;
        let worn = move |x: isize, y: isize| if y == row && x >= (3.0 * f) as isize && x < (9.0 * f) as isize { 1.0 } else { R_OPEN / R_WAY };
        let on_way = (row as f32 + 0.5) / f;
        // two squares off it (250 m), over 3.6 cells: the way round is two squares each way,
        // the open ground saved is most of 3.6 cells
        let (a, b) = ((4.2, on_way + 2.0 / f), (7.8, on_way + 2.0 / f));
        let fd = carter_field(&l, a, b, worn);
        let pts = course(&fd, &l, a, b);
        let along: f32 = pts.windows(2).filter(|p| (p[0].1 - on_way).abs() < 0.2 / f && (p[1].1 - on_way).abs() < 0.2 / f).map(|p| (p[1].0 - p[0].0).abs()).sum();
        assert!(along > 3.0, "the way runs {along} cells on the worn way: {pts:?}");
        // a link that runs across the worn way crosses it and does not follow it
        let (c, d) = ((5.0, on_way - 0.5), (5.3, on_way + 0.5));
        let fd = carter_field(&l, c, d, worn);
        assert_eq!(course(&fd, &l, c, d), vec![c, d]);
    }

    #[test]
    fn no_course_crosses_standing_water() {
        let l = Plane::new(0.01, 0.0);
        let f = FINE as f32;
        // a lake of squares across the straight line, with ground round its north end
        let lake = |x: isize, y: isize| x >= (5.5 * f) as isize && x < (6.0 * f) as isize && y >= (4.0 * f) as isize && y < (5.5 * f) as isize;
        let rr = move |x: isize, y: isize| if lake(x, y) { f32::INFINITY } else { R_OPEN / R_WAY };
        let (a, b) = ((4.5, 5.2), (7.0, 5.3));
        let fd = carter_field(&l, a, b, rr);
        assert!(fd.line(&l, a, b).is_none(), "the straight line over the water is refused");
        let pts = course(&fd, &l, a, b);
        for p in pts.windows(2) {
            for s in 0..=64 {
                let t = s as f32 / 64.0;
                let (x, y) = (p[0].0 + (p[1].0 - p[0].0) * t, p[0].1 + (p[1].1 - p[0].1) * t);
                assert!(!lake((x * f).floor() as isize, (y * f).floor() as isize), "the course {pts:?} crosses the water at ({x}, {y})");
            }
        }
    }

    #[test]
    fn on_a_tilted_plane_a_line_along_the_contour_costs_its_length_and_nothing_more() {
        // 1 in 15 falling to the south-east: the contours run south-west to north-east
        let l = Plane::new(1.0 / 15.0 / 2f32.sqrt(), 1.0 / 15.0 / 2f32.sqrt());
        let (a, b): ((f32, f32), (f32, f32)) = ((4.13, 7.71), (7.38, 4.46));
        let dist = (b.0 - a.0).hypot(b.1 - a.1);
        // over worn ground a lane pays its length and nothing for climbing
        let fd = carter_field(&l, a, b, |_, _| 1.0);
        let on = fd.line(&l, a, b).unwrap();
        assert!((on - dist).abs() < 1e-4 * dist, "the line costs {on} for a length of {dist}");
        // and a built way along the contour moves no more earth than its levels' grid of `RES` leaves
        let fd = builder_field(&l, a, b, TURNPIKE, 1.0, Vec::new());
        let g = grade(&fd, &l, &[a, b], 1.0 / 20.0, None).unwrap();
        let half = 0.5 * RES;
        assert!(g.earth <= (WIDTH[TURNPIKE as usize] * half + super::SIDE * half * half) * dist * CELL_M, "a turnpike along the contour moves {} m3", g.earth);
    }

    #[test]
    fn a_corner_is_dropped_where_the_line_past_it_costs_less() {
        // priced by length alone, every corner of a zigzag goes
        let length = |p: (f32, f32), q: (f32, f32)| Some((q.0 - p.0).hypot(q.1 - p.1));
        let mut zig = vec![(0.0, 0.0), (0.1, 0.05), (0.2, -0.04), (0.3, 0.06), (0.4, 0.0)];
        assert_eq!(drop_corners(&mut zig, length), 3);
        assert_eq!(zig, vec![(0.0, 0.0), (0.4, 0.0)]);
        // a lake on the straight line: the corner round it stays
        let wet = |p: (f32, f32), q: (f32, f32)| {
            let crosses = (p.1 < 0.01 && q.1 < 0.01) && p.0.min(q.0) < 0.2 && p.0.max(q.0) > 0.2;
            Some((q.0 - p.0).hypot(q.1 - p.1) + if crosses { 40.0 } else { 0.0 })
        };
        let mut round = vec![(0.0, 0.0), (0.2, 0.3), (0.4, 0.0)];
        assert_eq!(drop_corners(&mut round, wet), 0);
        assert_eq!(round.len(), 3);
    }
}
