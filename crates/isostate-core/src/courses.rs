//! Courses: which ways the carts wore, where each passes through its cells
//! and the course it runs between them, kept by the simulation
//! (`docs/rules/courses.md`). The highways price a trunk road on its course
//! (`price_trunk`, `trunk_floor`); the squares (`squares.rs`) turn to it, and
//! the record keeps it.
//!
//! - **Which ways exist.** The viewer has drawn a road between two cells only
//!   where carts wore one since 26 November 2026 (its `network::drawn_links`).
//!   The same rule runs here, on the same numbers at the same moment of the
//!   year: a link between two squares of made road is worn when it has carried
//!   `WORN_WEIGHT` or more by cart in `WORN_YEARS` of the last `WORN_WINDOW`
//!   years (a year of `WORN_HEAVY` counting `HEAVY_COUNTS`; in the record's
//!   first years, in every year so far), goes back to grass after
//!   `WORN_WINDOW` years in which it never did, and a trunk road's or a
//!   bypass's link stands while `road_segments`' rule joins it. A link once
//!   drawn stays drawn, as a quiet road, while its road stays made (both
//!   its cells level 2 or 3), until the economy unmakes it: the railway takes
//!   the carting, not the road. Only what is drawn moves: the courses are
//!   found, and the squares worn, by the carts' rule alone. The weight is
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

use isostate_globe::m;
use std::collections::BTreeMap;


use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::crossings::{self, Fine, OnLand};
use crate::finder::{grade, pull, seek, BuildStep, Card, Field, Graded, LandBox, Sought, Water};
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
}

impl crate::params::Rule for CourseParams {}

impl Default for CourseParams {
    /// Off: the game without this rule.
    fn default() -> CourseParams {
        CourseParams { enabled: false }
    }
}

impl CourseParams {
    /// The game's courses.
    pub fn game() -> CourseParams {
        CourseParams { enabled: true }
    }
}

/// The builder's way's numbers (their sources are on docs/rules/courses.md,
/// "The builder's way"). Hand-months to loosen and
/// load a cubic metre of common earth by hand: 5 m3 a man-day (Gillespie
/// 1847 and the FAO's manual), 22 working days a month.
pub(crate) const EARTH: f32 = 1.0 / 110.0;
/// A cutting's and a bank's side slope, across to up (Gillespie 1847: common
/// earth "1 1/2 to 1", the safer of his two for cuttings, the first of his two for banks).
pub(crate) const SIDE: f32 = 1.5;
/// A built way's formation width, metres, by kind: a turnpike's 22 feet of
/// stone (Gillespie 1847), a trunk road's 40 feet of carriageway (Hansard, 1929).
pub(crate) const WIDTH: [f32; 3] = [0.0, 6.7, 12.2];
/// The levels the grader tries lie this far apart, metres: a grid, not a price.
pub(crate) const RES: f32 = 0.25;

/// The carter's way's four numbers (their sources are on docs/rules/courses.md,
/// "The carter's way"). Rolling resistance as a share
/// of the load: a worn way (the middle of the earth road's 50 to 200 lb a
/// ton, Byrne 1917, Table I), open ground (its worst end), and wet ground
/// (twice open: Baker's muddy road against a spongy one).
pub(crate) const R_WAY: f32 = 1.0 / 20.0;
pub(crate) const R_OPEN: f32 = 1.0 / 10.0;
const R_WET: f32 = 1.0 / 5.0;
/// Where a link's two places lie across standing water with no way round in
/// its box (a ferry), each square of water costs this: not a price, but
/// enough to outweigh any way over the land of a box, so that the course
/// crosses as little water as it can.
pub(crate) const FERRY: f32 = 1000.0;
/// The steepest a cart takes, rise over run: a horse on a grade of 15 per
/// cent "is less strong than three" men (Byrne 1917). Refused, not priced.
pub(crate) const CART_LIMIT: f32 = 0.15;

/// A square's ground as the carter's way reads it (`Patch::ground`).
pub(crate) const OPEN: u8 = 0;
pub(crate) const WET: u8 = 1;
pub(crate) const WATER_SQ: u8 = 2;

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
pub(crate) const FINE: usize = 16;

/// The kinds of road a course is found for (the viewer's `road_ground::Kind`).
pub const LANE: u8 = 0;
pub const TURNPIKE: u8 = 1;
pub const TRUNK: u8 = 2;
pub const KINDS: [&str; 3] = ["lane", "turnpike", "trunk"];

/// The steepest a built road climbs, as 1 in this (the viewer's ruling
/// grades): a turnpike 1 in 20, a trunk road 1 in 25.
pub(crate) fn ruling(kind: u8) -> f32 {
    if kind == TRUNK { 25.0 } else { 20.0 }
}

/// A town's ground that is neither of the link's own cells, for each cell of length.
pub(crate) const TOWN: f32 = 6.0;
/// How far round the straight line between its places a way may stray, in cells.
pub(crate) const PAD: f32 = 0.4;
/// Metres to a cell's side.
pub(crate) const CELL_M: f32 = 2000.0;
/// Below this a spot is too low to build on (`crossings::DRY_M`).
pub(crate) const DRY_M: f32 = 1.8;

/// The sixteen steps a way may take from a square (the viewer's `road_ground::STEPS`).
pub(crate) const STEPS: [(isize, isize); 16] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (2, 1), (2, -1), (-2, 1), (-2, -1), (1, 2), (1, -2), (-1, 2), (-1, -2)];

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
    /// By link: drawn this year (worn, or a state's road `road_segments` joins,
    /// or drawn last year and still made road).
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
    /// The squares take the sea from the land's nodes (on a piece of a globe: a
    /// square is standing water where the node nearest it is under the sea, which
    /// is where the picture draws the shore; the island maker's land is frozen):
    /// set as the book is started, before any ground is read.
    pub(crate) nodes_sea: bool,
    /// By cell: the river lengths within reach of it, with their half widths, in cells.
    rivers: Vec<Vec<[f32; 5]>>,
    /// What the log has told: each link drawn, the places and courses told.
    told_drawn: Vec<bool>,
    new_places: Vec<u32>,
    pub(crate) new_courses: Vec<u32>,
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
    pub(crate) worn_sq: Vec<bool>,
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
    /// sets it but a test, which prices a short game's ways both ways and
    /// finds the same courses (tests/courses.rs).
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

fn start_book(st: &mut State) {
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
        nodes_sea: true,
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

pub(crate) fn seg_dist(px: f32, py: f32, s: &[f32]) -> f32 {
    let (dx, dy) = (s[2] - s[0], s[3] - s[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((px - s[0]) * dx + (py - s[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    m::hypotf(px - s[0] - t * dx, py - s[1] - t * dy)
}

/// For each square of the box `(x0, y0, x1, y1)` (in squares of the map), the
/// pieces of `made` that come within `ON_WAY` of some spot of it.
pub(crate) fn index_made(made: &[[f32; 6]], (x0, y0, x1, y1): (isize, isize, isize, isize)) -> Vec<Vec<u32>> {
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
pub(crate) fn made_level(made: &[[f32; 6]], near: &[u32], x: f32, y: f32) -> Option<f32> {
    let mut best: Option<(f32, f32)> = None;
    for &k in near {
        let s = &made[k as usize];
        let (dx, dy) = (s[3] - s[0], s[4] - s[1]);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 { (((x - s[0]) * dx + (y - s[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let d = m::hypotf(x - s[0] - t * dx, y - s[1] - t * dy);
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
        // (the sea's squares by the nodes: the node nearest is under the sea)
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
pub(crate) fn know(st: &mut State, lo: (f32, f32), hi: (f32, f32)) {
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
pub(crate) fn square_at(b: &CourseBook, w: usize, sx: usize, sy: usize) -> (f32, bool, usize) {
    let c = (sy / FINE) * w + sx / FINE;
    let k = (sy % FINE) * FINE + sx % FINE;
    let p = b.patches[c].as_deref().expect("the ground is known");
    (p.metres[k], p.river[k], c)
}

/// The ground of a square of the whole map as a way reads it
/// (`OPEN`, `WET`, `WATER_SQ`; a river's band is wet). The cell's ground must be known.
pub(crate) fn ground_at(b: &CourseBook, w: usize, sx: usize, sy: usize) -> u8 {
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

// ---------------------------------------------------------------- the roads' card

/// The roads' numbers on a card (`finder::Card`), before it is fitted to a
/// box: the carter's resistances (worn 1, open 2, wet 4, as `resistance`),
/// the cart's limit, and standing water refused; where `lift` is 1 the cart's
/// limit is lifted, and where it is 2 standing water is ferried too. A
/// town's square at `TOWN`, a ferry's at `FERRY`. Nothing worn, no built
/// way and no formation: `road_card` adds those.
pub(crate) fn road_numbers(lift: u8) -> Card {
    Card {
        open: R_OPEN / R_WAY,
        wet: R_WET / R_WAY,
        worn: 1.0,
        worn_sq: Vec::new(),
        segs: Vec::new(),
        r_way: R_WAY,
        limit: (lift == 0).then_some(CART_LIMIT),
        build: None,
        made: Vec::new(),
        town: TOWN,
        water: if lift < 2 { Water::Refused } else { Water::Ferried },
        ferry: FERRY,
        plain: false,
        corridor: None,
        flank: None,
        radius: None,
        round_water: false,
    }
}

/// The roads' card for the box `bx` and a road of `kind` (the finder reads
/// it in place of this book): the roads' numbers (`road_numbers`, `lift` the
/// refusals lifted), the squares kept courses wear and their straight
/// lengths about the box (the carter's way), and for a turnpike or a trunk
/// road its prices this year for a link that carried `weight` last year,
/// its width and ruling grade, and every kept road's formation about the
/// box, which it rides (the builder's way). The worn squares must be laid
/// (`ensure_worn`).
///
/// The formations are every road's, a lane's course having none: a road
/// rides any road's earthworks. This is the seam for a railway, which would
/// ride only railways' formations: its card would hand in those alone, kept
/// in a book of its own.
pub(crate) fn road_card(st: &State, bx: &LandBox, kind: u8, lift: u8, weight: f32) -> Card {
    let (w, f) = (st.world.W, FINE as f32);
    let (x0, y0, x1, y1, nx) = (bx.x0, bx.y0, bx.x1, bx.y1, bx.nx);
    let mut card = road_numbers(lift);
    card.plain = st.wc.plain;
    let fw = w * FINE;
    card.worn_sq = (0..nx * bx.ny).map(|i| st.wc.worn_sq.get((y0 + (i / nx) as isize) as usize * fw + (x0 + (i % nx) as isize) as usize).copied().unwrap_or(false)).collect();
    // the kept courses' straight lengths near the box: last year's end's (`near`) and
    // those found since
    let (lo, hi) = ((x0 as f32 / f - ON_WAY, y0 as f32 / f - ON_WAY), ((x1 + 1) as f32 / f + ON_WAY, (y1 + 1) as f32 / f + ON_WAY));
    let meets = |s: &[f32; 4]| s[0].max(s[2]) >= lo.0 && s[0].min(s[2]) <= hi.0 && s[1].max(s[3]) >= lo.1 && s[1].min(s[3]) <= hi.1;
    for cy in (y0 as usize / FINE)..=(y1 as usize / FINE) {
        for cx in (x0 as usize / FINE)..=(x1 as usize / FINE) {
            card.segs.extend(st.wc.near.get(cy * w + cx).into_iter().flatten().filter(|s| meets(s)));
        }
    }
    for l in &st.wc.new_courses {
        for pair in st.wc.courses[l].pts.windows(2) {
            let (p, q) = (CourseBook::at(pair[0]), CourseBook::at(pair[1]));
            let s = [p.0, p.1, q.0, q.1];
            if meets(&s) {
                card.segs.push(s);
            }
        }
    }
    card.segs.sort_by(|x, y| x.iter().zip(y).fold(std::cmp::Ordering::Equal, |o, (a, b)| o.then(a.total_cmp(b))));
    card.segs.dedup();
    if kind != LANE {
        // the builder's way: the kept built courses' formations about the box
        for samples in st.wc.made.values() {
            for pair in samples.windows(2) {
                let (p, q) = (pair[0], pair[1]);
                if p[0].max(q[0]) >= lo.0 && p[0].min(q[0]) <= hi.0 && p[1].max(q[1]) >= lo.1 && p[1].min(q[1]) <= hi.1 {
                    card.made.push([p[0], p[1], p[2], q[0], q[1], q[2]]);
                }
            }
        }
        let bp = &st.wc.prices;
        let k = kind as usize;
        card.build = Some(BuildStep { lp: 2.0 * (bp.surface[k] + weight.max(0.0) * bp.haul[k]), surface: 2.0 * bp.surface[k], b: WIDTH[k], g: 1.0 / ruling(kind), tunnel: f32::INFINITY, cover: 0.0, viaduct: f32::INFINITY });
    }
    // what the card read of the book held to the box, in a debug build or where a test asks:
    // the rule that lets links far apart be sought at once (`find`)
    if crate::threads::checked() {
        reads_held((x0, y0, x1, y1), &card);
    }
    card
}

/// The box round `a` and `b` priced by the roads' card for a road of `kind`
/// (`road_card`); `own` are the link's own cells, `town` tells a town's
/// cell. The ground must be known (`know`) and the worn squares laid (`ensure_worn`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn priced(st: &State, a: (f32, f32), b: (f32, f32), kind: u8, own: [usize; 2], town: &[bool], lift: u8, weight: f32) -> Field {
    let bx = LandBox::laid(st, a, b, own, town);
    let card = road_card(st, &bx, kind, lift, weight);
    Field::of(bx, card)
}

/// How far from a kept course's line a spot is on it, in cells: half a
/// square, so that a square is worn where its middle lies no further from
/// the line than from its own edge.
pub(crate) const ON_WAY: f32 = 0.5 / FINE as f32;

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

/// What the straight way between two spots costs a lane, read every square:
/// how a cell's place is chosen (`place`). The ground must be known. Each
/// square's resistance, standing water refused, and half the rise and fall
/// read on the line; the cart's limit is not read here, since a straight
/// line is not the course.
fn straight_cost(st: &State, p: (f32, f32), q: (f32, f32)) -> f32 {
    let w = st.world.W;
    let (fw, fh) = (st.world.W * FINE, st.world.H * FINE);
    let f = FINE as f32;
    let dist = m::hypotf(q.0 - p.0, q.1 - p.1);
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
pub(crate) const TRY: usize = 9;
pub(crate) const INSET: f32 = 0.15;
/// What each cell of distance from the meeting place costs a place, against
/// the ways' costs: it keeps a dead end's place from sliding to its cell's edge.
pub(crate) const LEAN: f32 = 0.5;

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
        let grade = m::hypotf(crossings::metres_at(&l, p.0 + d, p.1) - crossings::metres_at(&l, p.0 - d, p.1), crossings::metres_at(&l, p.0, p.1 + d) - crossings::metres_at(&l, p.0, p.1 - d)) / 125.0;
        if grade > CART_LIMIT {
            continue;
        }
        let ways: f32 = others.iter().map(|&o| straight_cost(st, p, o)).sum();
        let cost = ways + LEAN * m::hypotf(p.0 - meet.0, p.1 - meet.1);
        if cost < best.0 {
            best = (cost, p);
        }
    }
    best.1
}

pub(crate) fn meeting(st: &State, c: usize) -> (f32, f32) {
    let w = st.world.W;
    match st.xs.table.middles.get(c) {
        Some(&m) => m,
        None => ((c % w) as f32 + 0.5, (c / w) as f32 + 0.5),
    }
}

pub(crate) fn quant(p: (f32, f32)) -> [u16; 2] {
    [(p.0 * UNIT).round().clamp(0.0, u16::MAX as f32) as u16, (p.1 * UNIT).round().clamp(0.0, u16::MAX as f32) as u16]
}

// ---------------------------------------------------------------- the line as it runs

/// A course as it runs over the ground, and as the viewer draws it: through
/// every point the book keeps, with points put in along each straight length
/// longer than twice `SPACING`, every `SPACING` or closer, and `CORNER`
/// either side of each corner where the length has room; a chain of the
/// railways' curves through them (Hermite's, its handles 0.9 of the chord),
/// each running from the point before toward the point after, and leaving
/// and reaching the two places along the course's own first and last lengths.
/// Every 0.04 of a cell or closer. A course of two points is its straight line.
///
/// The crossings read a link's water on this line (`crossings::read_course`),
/// and the viewer draws it (`road_course::eased`), so the water a road is
/// drawn over is the water the run holds a crossing for, to the bit. The
/// arithmetic is glam's, step for step, so the viewer's line did not move.
pub fn eased(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let n = pts.len();
    if n <= 2 {
        return pts.to_vec();
    }
    let all = spaced(pts);
    let last = all.len() - 1;
    let (a, b) = (all[0], all[last]);
    let da = unit_or(sub(pts[1], pts[0]), (1.0, 0.0));
    let db = unit_or(sub(pts[n - 1], pts[n - 2]), (1.0, 0.0));
    let mut stops: Vec<((f32, f32), (f32, f32))> = vec![(a, da)];
    for i in 1..last {
        stops.push((all[i], unit_or(sub(all[i + 1], all[i - 1]), da)));
    }
    stops.push((b, db));
    let mut out = vec![a];
    for w in stops.windows(2) {
        let k = ((dist(w[0].0, w[1].0) / 0.04).ceil() as usize).max(2);
        out.extend((1..=k).map(|i| hermite(w[0].0, w[0].1, w[1].0, w[1].1, i as f32 / k as f32)));
    }
    // (the last point is the place itself, to the bit)
    if let Some(p) = out.last_mut() {
        *p = b;
    }
    out
}

/// How far apart `eased` puts the points along a long straight length, and
/// how far from a corner the point either side of it stands, in cells.
pub const SPACING: f32 = 0.15;
pub const CORNER: f32 = 0.04;

fn sub(p: (f32, f32), q: (f32, f32)) -> (f32, f32) {
    (p.0 - q.0, p.1 - q.1)
}

fn dist(p: (f32, f32), q: (f32, f32)) -> f32 {
    let d = sub(p, q);
    (d.0 * d.0 + d.1 * d.1).sqrt()
}

/// `d` made of length one, or `or` where it has none (glam's `normalize_or`).
fn unit_or(d: (f32, f32), or: (f32, f32)) -> (f32, f32) {
    let rcp = 1.0 / (d.0 * d.0 + d.1 * d.1).sqrt();
    if rcp.is_finite() && rcp > 0.0 {
        (d.0 * rcp, d.1 * rcp)
    } else {
        or
    }
}

/// The point `t` (0 to 1) of the railways' curve from `a`, leaving along
/// `da`, to `b`, arriving along `db` (the viewer's `course::Ends::point`).
fn hermite(a: (f32, f32), da: (f32, f32), b: (f32, f32), db: (f32, f32), t: f32) -> (f32, f32) {
    let chord = dist(a, b);
    let (ta, tb) = ((da.0 * chord * 0.9, da.1 * chord * 0.9), (db.0 * chord * 0.9, db.1 * chord * 0.9));
    let (t2, t3) = (t * t, t * t * t);
    let (h0, h1, h2, h3) = (2.0 * t3 - 3.0 * t2 + 1.0, t3 - 2.0 * t2 + t, -2.0 * t3 + 3.0 * t2, t3 - t2);
    (a.0 * h0 + ta.0 * h1 + b.0 * h2 + tb.0 * h3, a.1 * h0 + ta.1 * h1 + b.1 * h2 + tb.1 * h3)
}

/// The points of `eased`'s curve before the curve: the course's own, with
/// points put in along its straight lengths. A canal's levels are kept at these.
pub fn spaced(taut: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let n = taut.len();
    let mut out = vec![taut[0]];
    for (i, w) in taut.windows(2).enumerate() {
        let len = dist(w[0], w[1]);
        let k = if len > 2.0 * SPACING { (len / SPACING).ceil() as usize } else { 1 };
        let mut at: Vec<f32> = (1..=k).map(|j| len * j as f32 / k as f32).collect();
        // (a corner at either end of the length: a point CORNER from it, where there is room)
        if len > 3.0 * CORNER {
            if i > 0 {
                at.push(CORNER);
            }
            if i + 2 < n {
                at.push(len - CORNER);
            }
        }
        at.sort_by(f32::total_cmp);
        at.dedup_by(|x, y| (*x - *y).abs() < 0.5 * CORNER);
        // (the end itself is last, to the bit)
        if let Some(t) = at.last_mut() {
            *t = len;
        }
        out.extend(at.into_iter().map(|t| {
            if t >= len {
                w[1]
            } else {
                // (glam's `lerp`: the one end times 1 - s and the other times s)
                let s = t / len;
                (w[0].0 * (1.0 - s) + w[1].0 * s, w[0].1 * (1.0 - s) + w[1].1 * s)
            }
        }));
    }
    out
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

/// Stone to make a cell of road into a turnpike, on lowland; the wages paid on
/// every shilling of it (road making is mostly labour); and what a turnpike's
/// builders want a year on what it costs. They were the settings
/// `roads.turnpike_stone`, `roads.wages` and `roads.hurdle` of the paid roads,
/// a probe deleted on 17 December 2026, and are kept at the numbers they had.
pub const TURNPIKE_STONE: f64 = 110.0;
pub const TURNPIKE_WAGES: f64 = 2.0;
pub const TURNPIKE_HURDLE: f64 = 0.05;

/// The builder's way's prices for the year (`BuildPrices`), in hand-months
/// a km: a trunk road's surface its `highways::SURFACE`, a turnpike's
/// `TURNPIKE_STONE` a cell with its wages (`TURNPIKE_WAGES`) at the
/// island's price of stone; and each kind's haul for a unit of weight
/// carried a year, the island's carting price for a unit of path
/// (`longrun::freight`) times the kind's units of path a cell (a turnpike's
/// `lorry::road_mult`, a trunk road's `highways::trunk_mult`), over its
/// hurdle (`TURNPIKE_HURDLE`, `highways::HURDLE`). Money is turned to hand-months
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
    bp.surface[TURNPIKE as usize] = (TURNPIKE_STONE * stone * (1.0 + TURNPIKE_WAGES) / wage / km) as f32;
    bp.surface[TRUNK as usize] = crate::highways::SURFACE as f32;
    bp.haul[TURNPIKE as usize] = (freight * mult[3] / TURNPIKE_HURDLE / wage / km) as f32;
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
    start_book(st);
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
    find(st, P, &links, y16);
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
        start_book(st);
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
            // drawn by the carts' rule; and a link drawn last year stays drawn
            // while its road stays made, as a quiet road. Only the first finds courses, so the
            // courses and the worn squares are the carts' alone
            let worn = lv >= 2 && ((state && joined(st, c, s)) || st.wc.worn[l]);
            st.wc.drawn[l] = worn || (lv >= 2 && st.wc.drawn[l]);
            if worn {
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
    crate::turn_times::time(crate::turn_times::Step::CoursesFind, || find(st, P, &new, year.clamp(i16::MIN as i64, i16::MAX as i64) as i16));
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
    st.wc.prices.surface[TRUNK as usize] as f64 * m::hypot((b.0 - a.0) as f64, (b.1 - a.1) as f64) * CELL_M as f64 / 1000.0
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

/// How near two links' boxes may come, in squares, before the second's search
/// may read what the first laid: a course and its formation lie in their own
/// box, the squares it wears within half a square of it, and a search reads
/// the formations and worn ways within half a square of its box. Two squares
/// each way are more than that.
const APART: isize = 2;

/// A box of squares of the map, `(x0, y0, x1, y1)`, the last column and row in it.
type Squares = (isize, isize, isize, isize);

/// The squares a link's search may read of the book, and its laying write
/// there: its box (`finder::box_squares`) and `APART` squares about it. A
/// link waits on every link before it whose reach shares a square with its
/// own (`find`).
fn reach(bx: Squares) -> Squares {
    (bx.0 - APART, bx.1 - APART, bx.2 + APART, bx.3 + APART)
}

/// The squares from `p` to `q` (in cells), `more` squares wider each way.
fn squares_of(p: (f32, f32), q: (f32, f32), more: isize) -> Squares {
    let sq = |v: f32| (v * FINE as f32).floor() as isize;
    (sq(p.0.min(q.0)) - more, sq(p.1.min(q.1)) - more, sq(p.0.max(q.0)) + more, sq(p.1.max(q.1)) + more)
}

/// Whether two boxes of squares share a square.
fn share(a: Squares, b: Squares) -> bool {
    a.0 <= b.2 && b.0 <= a.2 && a.1 <= b.3 && b.1 <= a.3
}

/// Whether box `a` lies within box `r`.
fn within(a: Squares, r: Squares) -> bool {
    a.0 >= r.0 && a.1 >= r.1 && a.2 <= r.2 && a.3 <= r.3
}

/// The rule that lets links be sought at once, held where it is read
/// (`threads::checked`): everything the roads' card hands a search from the
/// book, the kept courses' straight lengths and the formations, comes within
/// `APART` squares of its box `bx`, and its worn squares are the box's own.
/// A card that came to read anything else of the book would want it held here.
fn reads_held(bx: Squares, card: &Card) {
    let r = reach(bx);
    for s in &card.segs {
        assert!(share(squares_of((s[0], s[1]), (s[2], s[3]), 0), r), "a search of the box {bx:?} reads a course's length {s:?}, further than {APART} squares from its box: links far apart would find other courses on other numbers of threads (courses::find)");
    }
    for p in &card.made {
        assert!(share(squares_of((p[0], p[1]), (p[3], p[4]), 0), r), "a search of the box {bx:?} reads a formation {p:?}, further than {APART} squares from its box: links far apart would find other courses on other numbers of threads (courses::find)");
    }
    assert_eq!(card.worn_sq.len(), ((bx.2 - bx.0 + 1) * (bx.3 - bx.1 + 1)) as usize, "a search reads the worn squares of its box alone");
}

/// The rule's other half, held where a link is laid (`threads::checked`):
/// what it writes in the book, its course, the squares that wears (within
/// half a square of it, `wear_course`) and its formation, lies within `APART`
/// squares of its box `bx`.
fn writes_held(l: usize, bx: Squares, course: &Course, samples: Option<&[[f32; 3]]>) {
    let r = reach(bx);
    for pair in course.pts.windows(2) {
        let (p, q) = (CourseBook::at(pair[0]), CourseBook::at(pair[1]));
        assert!(within(squares_of(p, q, 1), r), "link {l}'s course runs from {p:?} to {q:?}, further than {APART} squares from its box {bx:?}: links far apart would find other courses on other numbers of threads (courses::find)");
    }
    for s in samples.into_iter().flatten() {
        assert!(within(squares_of((s[0], s[1]), (s[0], s[1]), 0), r), "link {l}'s formation stands at {s:?}, further than {APART} squares from its box {bx:?} (courses::find)");
    }
}

/// Places for the cells of `links` that have none, then a course for each link.
///
/// The links are laid heaviest first, each on the roads the ones before it
/// left: a search reads the formations, the courses and the worn squares in
/// and about its box (`road_card`), and nothing else that a link before it
/// changes. So a link whose box keeps `APART` from the boxes of every link
/// before it reads nothing they lay, and needs only those that come nearer
/// laid before it is sought. Each link's box is priced on the year's own
/// thread once those are laid, its search worked out on the core's threads
/// (`threads::pool`) while others are, and what it lays for the searches
/// after it laid by the year's thread as each search comes back; the rest
/// (the bills, the crossings and the counts) is laid in the links' order at
/// the end. Every search reads the book its search would have read in turn,
/// so the courses are the same to the bit on any number of threads, and as
/// they were when they were found one after another (the roads' courses at
/// speed, 20 December 2026).
fn find(st: &mut State, P: &Params, links: &[usize], year: i16) {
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
    // the rivers, to read each course's water on (`crossings::read_course`)
    let rivers = match st.world.landform.as_deref() {
        Some(lf) if crossings::active(st, P) => crossings::river_index(&OnLand { lf, w, h }),
        _ => Vec::new(),
    };
    // each link's kind, and the course the treasury paid for where it is laid on that: a trunk
    // road's link put in hand is laid on the course it was priced on (`plan`)
    let mut jobs: Vec<(usize, u8)> = Vec::with_capacity(links.len());
    let mut planned: Vec<Option<Planned>> = Vec::with_capacity(links.len());
    for &l in links {
        let (c, m) = (l / 4, other(l));
        let lv = st.road[c].min(3).min(st.road[m].min(3));
        let kind = kind_of(st, c, m, lv);
        jobs.push((l, kind));
        planned.push(st.wc.planned.remove(&(l as u32)).filter(|p| kind == TRUNK && p.course.pts.first() == Some(&st.wc.place[c]) && p.course.pts.last() == Some(&st.wc.place[m])));
    }
    let n = jobs.len();
    // the ground of every box searched, read before the searches share the book
    let ends = |st: &State, l: usize| (CourseBook::at(st.wc.place[l / 4]), CourseBook::at(st.wc.place[other(l)]));
    for (&(l, _), p) in jobs.iter().zip(&planned) {
        if p.is_none() {
            let (a, b) = ends(st, l);
            know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
        }
    }
    // which links before each it waits on: those whose boxes come within `APART` of its own
    // (whose reaches share a square), or, where a test asks for the links sought in turn
    // (`threads::in_turn`), the one before it
    let boxes: Vec<Squares> = jobs.iter().map(|&(l, _)| {
        let (a, b) = ends(st, l);
        crate::finder::box_squares(st, a, b)
    }).collect();
    let in_turn = crate::threads::sought_in_turn();
    let mut waits = vec![0usize; n];
    let mut after: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in 0..n {
        for j in 0..i {
            if if in_turn { j + 1 == i } else { share(reach(boxes[i]), reach(boxes[j])) } {
                waits[i] += 1;
                after[j].push(i);
            }
        }
    }
    // the rule held as it goes, in a debug build or where a test asks (`threads::checked`)
    let checked = crate::threads::checked();
    // what each link leaves for the order's pass: its bill, and its corners dropped and edge
    let mut left: Vec<Option<(Option<Bill>, usize, bool)>> = vec![None; n];
    let before = st.wc.new_courses.len();
    {
        // a link laid: what the searches after it read (its formation, the squares it wears
        // and its course), and the links that waited on it and wait on nothing else now
        let mut lay_down = |st: &mut CourseBook, i: usize, laid: Laid, ready: &mut std::collections::VecDeque<usize>, waits: &mut [usize]| {
            let l = jobs[i].0;
            if checked {
                writes_held(l, boxes[i], &laid.course, laid.built.as_ref().map(|b| &b.1[..]));
            }
            let bill = laid.built.map(|(bill, samples)| {
                st.made.insert(l as u32, samples);
                bill
            });
            wear_course(st, w, h, &laid.course.pts);
            st.courses.insert(l as u32, laid.course);
            st.new_courses.push(l as u32);
            left[i] = Some((bill, laid.dropped, laid.edge));
            for &d in &after[i] {
                waits[d] -= 1;
                if waits[d] == 0 {
                    ready.push_back(d);
                }
            }
        };
        type Back = (usize, std::thread::Result<(Sought, Field)>, f64);
        let (tx, rx) = std::sync::mpsc::channel::<Back>();
        crate::threads::pool().in_place_scope(|scope| {
            let lf = st.world.landform.as_deref().expect("the new land");
            let mut ready: std::collections::VecDeque<usize> = (0..n).filter(|&i| waits[i] == 0).collect();
            let mut pending: Vec<Option<Pending>> = (0..n).map(|_| None).collect();
            let mut out = 0usize;
            loop {
                while let Some(i) = ready.pop_front() {
                    let (l, kind) = jobs[i];
                    if let Some(p) = planned[i].take() {
                        let laid = Laid { course: Course { year, ..p.course }, built: Some((Bill { year, ..p.bill }, p.samples)), dropped: 0, edge: false };
                        lay_down(&mut st.wc, i, laid, &mut ready, &mut waits);
                        continue;
                    }
                    match prepare(st, l, kind, year, &town) {
                        Prepared::Done(found) => {
                            let laid = book(&mut st.wc, kind, found);
                            lay_down(&mut st.wc, i, laid, &mut ready, &mut waits);
                        }
                        Prepared::Seek(p, fd) => {
                            // (the box searched is the one it waits by, and its card is held to it: `road_card`)
                            assert!(!checked || (fd.x0, fd.y0, fd.x1, fd.y1) == boxes[i], "link {l} is searched over the box {:?} and waits by the box {:?} (courses::find)", (fd.x0, fd.y0, fd.x1, fd.y1), boxes[i]);
                            let (a, b, old) = (p.a, p.b, p.old.clone());
                            pending[i] = Some(p);
                            let tx = tx.clone();
                            out += 1;
                            scope.spawn(move |_| {
                                let t = std::time::Instant::now();
                                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::finder::seek_on(&OnLand { lf, w, h }, fd, a, b, old.as_deref())));
                                let _ = tx.send((i, got, t.elapsed().as_secs_f64()));
                            });
                        }
                    }
                }
                if out == 0 {
                    break;
                }
                let (i, got, secs) = rx.recv().expect("a search comes back");
                let (got, fd) = got.unwrap_or_else(|e| std::panic::resume_unwind(e));
                out -= 1;
                let p = pending[i].take().expect("a search was sent for it");
                let kind = jobs[i].1;
                let found = finish(st, p, got, fd, secs, &town);
                let laid = book(&mut st.wc, kind, found);
                lay_down(&mut st.wc, i, laid, &mut ready, &mut waits);
            }
        });
    }
    // the rest in the links' order: the bills, the water each course crosses and the counts
    st.wc.new_courses.truncate(before);
    for (i, &(l, _)) in jobs.iter().enumerate() {
        let (bill, dropped, edge) = left[i].take().expect("every link laid");
        let (c, m) = (l / 4, other(l));
        st.wc.dropped += dropped;
        st.wc.edge += edge as usize;
        if let Some(bill) = bill {
            st.wc.bills.push(bill);
        }
        // the water the course crosses, as it runs: the link's crossings from now on
        if !rivers.is_empty() {
            let line = eased(&st.wc.courses[&(l as u32)].pts.iter().map(|&p| CourseBook::at(p)).collect::<Vec<_>>());
            crossings::read_course(st, P, &rivers, c, m, &line);
        }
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

/// What one link's search found, and what it leaves in the book beside the
/// course (`book`): the trunk road's memo, the refusals it lifted, the
/// measure of its kind, and the timer's seconds.
struct LinkSearch {
    laid: Laid,
    /// The trunk road's memo for the link, where the search leaves a new one.
    memo: Option<(u32, Remembered)>,
    lifted: (usize, usize),
    /// What it adds to its kind's `Searched`.
    searched: Searched,
    /// `courses: box`, `courses: seek` and `courses: grade`: seconds and calls.
    clock: [(f64, u32); 3],
}

/// A link's search between its box and its way (`prepare`, then `seek_on`
/// on a thread of its own, then `finish`).
struct Pending {
    l: usize,
    kind: u8,
    year: i16,
    a: (f32, f32),
    b: (f32, f32),
    weight: f32,
    old: Option<Vec<(f32, f32)>>,
    key: Option<Vec<u32>>,
    seen: Vec<(f32, Option<Vec<(u32, i32)>>)>,
    lp: f32,
    searched: Searched,
    clock: [(f64, u32); 3],
    /// the seconds `prepare` took
    secs: f64,
}

/// A link's box laid and priced: its course found already (the trunk road's
/// memo or a bracket of its prices), or a search to make.
enum Prepared {
    Done(LinkSearch),
    Seek(Pending, Field),
}

/// The course of link `l` (`c * 4 + slot`) for a road of `kind`, found in the
/// year `year` between its two cells' places, which must be chosen: the
/// search and its book-keeping at once, for a link sought alone (`price_trunk`).
fn lay(st: &mut State, l: usize, kind: u8, year: i16, town: &[bool]) -> Laid {
    let (w, h) = (st.world.W, st.world.H);
    let (c, m) = (l / 4, traffic::other_end(w, h, l / 4, l % 4).expect("a link on the map"));
    let (a, b) = (CourseBook::at(st.wc.place[c]), CourseBook::at(st.wc.place[m]));
    know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
    ensure_worn(st);
    let found = match prepare(st, l, kind, year, town) {
        Prepared::Done(found) => found,
        Prepared::Seek(p, fd) => {
            let t = std::time::Instant::now();
            let (got, fd) = seek(st, fd, p.a, p.b, p.old.as_deref());
            let secs = t.elapsed().as_secs_f64();
            finish(st, p, got, fd, secs, town)
        }
    };
    book(&mut st.wc, kind, found)
}

/// What a link's search leaves in the book beside its course: the trunk
/// road's memo, the refusals lifted, the measure and the timer. The course.
fn book(wc: &mut CourseBook, kind: u8, found: LinkSearch) -> Laid {
    let LinkSearch { laid, memo, lifted, searched, clock } = found;
    wc.lifted.0 += lifted.0;
    wc.lifted.1 += lifted.1;
    let s = &mut wc.searched[(kind as usize).min(2)];
    s.links += searched.links;
    s.states += searched.states;
    s.secs += searched.secs;
    s.remembered += searched.remembered;
    s.bracketed += searched.bracketed;
    if let Some((l, e)) = memo {
        wc.memo.0.insert(l, e);
    }
    use crate::turn_times::{add_calls, Step};
    for (step, (secs, calls)) in [Step::CoursesBox, Step::CoursesSeek, Step::CoursesGrade].into_iter().zip(clock) {
        add_calls(step, secs, calls);
    }
    laid
}

/// The box of link `l` (`c * 4 + slot`) for a road of `kind`, in the year
/// `year`, laid between its two cells' places (which must be chosen) and
/// priced on the book as it stands, on the ground read for it (`know`) and the
/// worn squares laid (`ensure_worn`); and its course where the trunk road's
/// memo or a bracket of its prices has it unsought. Reads the book and
/// changes nothing: what the search leaves there is `book`'s.
fn prepare(st: &State, l: usize, kind: u8, year: i16, town: &[bool]) -> Prepared {
    let (w, h) = (st.world.W, st.world.H);
    let (c, m) = (l / 4, traffic::other_end(w, h, l / 4, l % 4).expect("a link on the map"));
    let (a, b) = (CourseBook::at(st.wc.place[c]), CourseBook::at(st.wc.place[m]));
    let weight = st.tf.goods.get(l).copied().unwrap_or(0.0);
    let t0 = std::time::Instant::now();
    // the turn's timer, read here and added on the year's thread (`book`)
    let timed = crate::turn_times::on();
    let mut clock = [(0.0f64, 0u32); 3];
    let mut searched = Searched::default();
    let at = |p: &[[u16; 2]]| p.iter().map(|&q| CourseBook::at(q)).collect::<Vec<(f32, f32)>>();
    let old = st.wc.courses.get(&(l as u32)).map(|old| at(&old.pts));
    let mut fd = priced(st, a, b, kind, [c, m], town, 0, weight);
    if timed {
        clock[0] = (t0.elapsed().as_secs_f64(), 1);
    }
    // a trunk road's link priced again with nothing its search reads changed is laid on
    // the course it was found before (`Memo`)
    let key = (kind == TRUNK && !st.wc.plain).then(|| memo_key(&fd, a, b, old.as_deref(), weight));
    let entry = st.wc.memo.0.get(&(l as u32));
    if let Some(k) = &key {
        if let Some(e) = entry.filter(|e| &e.key == k) {
            let mut laid = e.laid.clone();
            laid.course.year = year;
            if let Some((bill, _)) = &mut laid.built {
                bill.year = year;
            }
            searched.remembered = 1;
            return Prepared::Done(LinkSearch { laid, memo: None, lifted: e.lifted, searched, clock });
        }
        if let Some(e) = entry {
            fd.along = e.along.clone();
        }
    }
    // the ways found for the link at other prices, all else as now (`Remembered::seen`)
    let seen = match (&key, entry) {
        (Some(k), Some(e)) if same_but_price(k, &e.key) => e.seen.clone(),
        _ => Vec::new(),
    };
    let lp = fd.card.build.map_or(f32::NAN, |bs| bs.lp);
    let p = Pending { l, kind, year, a, b, weight, old, key, seen, lp, searched, clock, secs: 0.0 };
    match bracket(&p.seen, lp) {
        Some(path) => {
            // the way found at the nearest price below and the nearest above is the way at
            // every price between: it is laid unsought, pulled taut at this year's
            let lf = st.world.landform.as_deref().expect("the new land");
            let land = OnLand { lf, w, h };
            let path: Vec<(usize, i32)> = path.iter().map(|&(i, k)| (i as usize, k)).collect();
            let got = pull(&fd, &land, a, b, &path, fd.card.build.expect("a built way's box").g, false, 0);
            let mut p = p;
            p.searched.bracketed = 1;
            p.secs = t0.elapsed().as_secs_f64();
            Prepared::Done(finish(st, p, got, fd, 0.0, town))
        }
        None => {
            let mut p = p;
            p.secs = t0.elapsed().as_secs_f64();
            Prepared::Seek(p, fd)
        }
    }
}

/// The rest of a link's search once its way is sought (`prepare`, `seek_on`,
/// which took `secs`): sought again with the refusals lifted where none was
/// found, the course graded, and the memo the search leaves. Reads the book
/// and changes nothing.
#[allow(clippy::too_many_arguments)]
fn finish(st: &State, p: Pending, mut got: Sought, mut fd: Field, secs: f64, town: &[bool]) -> LinkSearch {
    let Pending { l, kind, year, a, b, weight, old, key, mut seen, lp, mut searched, mut clock, secs: before } = p;
    let (w, h) = (st.world.W, st.world.H);
    let (c, m) = (l / 4, traffic::other_end(w, h, l / 4, l % 4).expect("a link on the map"));
    let timed = crate::turn_times::on();
    if timed && searched.bracketed == 0 {
        clock[1] = (secs, 1);
    }
    let t0 = std::time::Instant::now();
    let at = |p: &[[u16; 2]]| p.iter().map(|&q| CourseBook::at(q)).collect::<Vec<(f32, f32)>>();
    if key.is_some() {
        let way = (got.found && !got.steep && !got.path.is_empty()).then(|| got.path.clone());
        let at = seen.partition_point(|x| x.0 < lp);
        seen.insert(at, (lp, way));
    }
    let along = std::mem::take(&mut got.squares);
    let mut lifted = (0, 0);
    if !got.found {
        // no way within the carter's refusals: sought again over ground steeper than
        // the cart takes (a built way's search knows no cart), and then across water,
        // crossing as little of it as can be
        if kind == LANE {
            (got, fd) = seek(st, priced(st, a, b, kind, [c, m], town, 1, weight), a, b, None);
            lifted.0 += 1;
        }
        if !got.found {
            let states = got.states;
            (got, fd) = seek(st, priced(st, a, b, kind, [c, m], town, 2, weight), a, b, None);
            got.states += states;
            lifted.1 += 1;
        }
    }
    searched.links = 1;
    searched.states = got.states;
    let mut pts = vec![st.wc.place[c]];
    pts.extend(got.mid.into_iter().map(quant));
    pts.push(st.wc.place[m]);
    pts.dedup();
    let mut levels = Vec::new();
    let mut built = None;
    if fd.card.build.is_some() {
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
                let t = std::time::Instant::now();
                graded[i] = grade(&fd, &land, p, got.g, pins);
                if timed {
                    clock[2].0 += t.elapsed().as_secs_f64();
                    clock[2].1 += 1;
                }
                bill[i] = graded[i].as_ref().map_or(f32::NAN, |g| g.bill);
            }
        }
        let sum = [got.sum, bill[1], bill[2]];
        let kept = if bill[2] < bill[0] || (bill[0].is_nan() && !bill[2].is_nan()) { 2 } else if bill[0].is_nan() && !bill[1].is_nan() { 1 } else { 0 };
        if let (Some(g), Some(p)) = (graded[kept].take(), &cands[kept]) {
            pts = p.iter().map(|&q| quant(q)).collect();
            pts.dedup();
            levels = g.levels.iter().map(|&z| (z * 10.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16).collect();
            let km = p.windows(2).map(|q| m::hypotf(q[1].0 - q[0].0, q[1].1 - q[0].1)).sum::<f32>() * CELL_M / 1000.0;
            built = Some((Bill { link: l as u32, year, kind, km, weight, sum, bill, earth: g.earth, kept: kept as u8, steep_ends: got.steep, build: g.build }, g.samples));
        }
    }
    if levels.len() != pts.len() {
        levels.clear();
    }
    searched.secs = before + secs + t0.elapsed().as_secs_f64();
    let laid = Laid { course: Course { year, kind, pts, levels }, built, dropped: got.dropped, edge: got.edge };
    let memo = key.map(|key| (l as u32, Remembered { key, laid: laid.clone(), lifted, along, seen }));
    LinkSearch { laid, memo, lifted, searched, clock }
}

/// Everything a built way's search and its grader read, as bits: the two
/// places, the weight and the prices, the box, the course kept before, the
/// formations made about the box, and the box's ground, town's price and
/// heights as earth moved has left them (the land itself, which the rest is
/// read from, never changes). Two searches that read the same find the same.
fn memo_key(fd: &Field, a: (f32, f32), b: (f32, f32), old: Option<&[(f32, f32)]>, weight: f32) -> Vec<u32> {
    let bs = fd.card.build.expect("a built way's box");
    let cw = &fd.carter;
    let mut k = Vec::with_capacity(16 + 6 * fd.card.made.len() + cw.open.len() + cw.town.len() + cw.h2.len());
    k.extend([a.0, a.1, b.0, b.1, weight, bs.lp, bs.surface, bs.b, bs.g].map(f32::to_bits));
    k.extend([fd.x0, fd.y0, fd.x1, fd.y1].map(|v| v as u32));
    match old {
        Some(p) => {
            k.push(p.len() as u32);
            k.extend(p.iter().flat_map(|q| [q.0.to_bits(), q.1.to_bits()]));
        }
        None => k.push(u32::MAX),
    }
    k.push(fd.card.made.len() as u32);
    k.extend(fd.card.made.iter().flatten().map(|v| v.to_bits()));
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
pub(crate) fn encode(places: &[(u32, [u16; 2], i16)], links: &[(u32, bool, Option<Course>)]) -> Vec<u8> {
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
    let dist = m::hypotf(q.0 - p.0, q.1 - p.1);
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
    m::hypotf(m(x + d, y) - m(x - d, y), m(x, y + d) - m(x, y - d)) / (CELL_M / FINE as f32)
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
    let fd = priced(st, a, b, kind, [c, m], &st.urban, 0, st.tf.goods.get(l as usize).copied().unwrap_or(0.0));
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    let range = fd.levels();
    let line = |i: usize, j: usize| {
        if fd.card.build.is_some() {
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
            let run = m::hypotf(p[1][0] - p[0][0], p[1][1] - p[0][1]) * CELL_M;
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
    let mut fd = priced(st, a, b, kind, [c, m], &st.urban, 2, st.tf.goods.get(l as usize).copied().unwrap_or(0.0));
    if let Some(samples) = st.wc.made.get(&l) {
        // each sample first, so a spot of the formation reads its own sample where a leg of a
        // hairpin passes near it
        fd.card.made = samples.iter().map(|s| [s[0], s[1], s[2], s[0], s[1], s[2]]).chain(samples.windows(2).map(|p| [p[0][0], p[0][1], p[0][2], p[1][0], p[1][1], p[1][2]])).collect();
        fd.made_at = index_made(&fd.card.made, (fd.x0, fd.y0, fd.x0 + fd.nx as isize - 1, fd.y0 + fd.ny as isize - 1));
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
/// about water (docs/designs/globe.md at the tag v0.6.0, "Before 0.3.0").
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
            let dist = m::hypotf(q.0 - p.0, q.1 - p.1);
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
                let dist = m::hypotf(q.0 - p.0, q.1 - p.1);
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
                    let mid = m::hypotf(x - a.0, y - a.1) * f > 1.0 && m::hypotf(x - b.0, y - b.1) * f > 1.0;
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

// kept in a saved game (state_file.rs)
crate::state_file::keep!(CourseBook { bits, heavy, worn, drawn, first, through, place, placed, courses, near, patches, nodes_sea, rivers, told_drawn, new_places, new_courses, log, told, found, dropped, worn_sq, edge, lifted, prices, made, bills, priced, priced_year, planned, searched, memo, plain });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Patch { metres, river, ground });

impl crate::state_file::Keep for Memo {
    fn put(&self, w: &mut crate::state_file::Writer) {
        crate::state_file::Keep::put(&self.0, w);
    }
    fn get(r: &mut crate::state_file::Reader) -> Result<Self, String> {
        Ok(Memo(crate::state_file::Keep::get(r)?))
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Remembered { key, laid, lifted, along, seen });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Laid { course, built, dropped, edge });
