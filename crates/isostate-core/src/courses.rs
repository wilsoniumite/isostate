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
//! - **A link's course.** Found once, the year the link is first drawn, over
//!   the ground between its two places (`seek`): the cheapest way over squares
//!   of 125 m by the prices of its kind that year (the viewer's lane, turnpike
//!   and trunk road), pulled taut. Kept for ever: a road that rises a level
//!   keeps the course it was found on, as the game draws it today, and a road
//!   that went back to grass and is worn again comes back on it.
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
}

impl Default for CourseParams {
    /// Off: what the port runs with.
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

/// The ways as data: the stages of One cost of ground (docs/BACKLOG.md), each
/// behind a switch of its own that stays off until its planned move.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WaysParams {
    /// Stage 1, the true line (docs/rules/courses.md, "The true line"): a
    /// straight line between two points of a course is priced on the ground
    /// read on the line itself (`crossings::metres_at` at each of its
    /// samples), not at the middles of the squares it crosses, and a corner
    /// of a course found is dropped where the straight line past it costs
    /// less than the two lines through it. Off: the squares' middles, as
    /// since 27 November 2026.
    pub true_line: bool,
    /// Stage 2, the carter's way (docs/rules/courses.md, "The carter's
    /// way"): a lane is found by hauling alone, its length paid at the
    /// ground's rolling resistance against a worn way's (`R_WAY`, `R_OPEN`,
    /// `R_WET`) and half its rise and fall at a worn way's, a step steeper
    /// than the cart's limit (`CART_LIMIT`) refused, standing water refused;
    /// a square on a kept course is worn; the year's links are found the
    /// heaviest first. Turnpikes and trunk roads pay the same for their
    /// length and keep their own climbing prices. Reads the ground on the
    /// line, as the true line does. Off: the prices of 27 November 2026.
    pub carters: bool,
}

/// The carter's way's four numbers (`ways.carters`; their sources are on
/// docs/rules/courses.md, "The carter's way"). Rolling resistance as a share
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

/// What a road of one kind pays besides its length (a cell of length is 1).
#[derive(Clone, Copy, Debug)]
struct Price {
    /// metres of level road a metre climbed or fallen is worth
    rise: f32,
    /// the steepest its carts take, as 1 in this
    ruling: f32,
    /// metres of level road a metre beyond that is worth
    steep: f32,
    /// for each cell of length, what each cell off the straight line costs
    off_line: f32,
    /// how much of the price of wet ground it pays
    wet: f32,
}

/// The viewer's prices (`road_ground::LANE`, `TURNPIKE`, `TRUNK`).
fn price(kind: u8) -> Price {
    match kind {
        TRUNK => Price { rise: 10.0, ruling: 25.0, steep: 30.0, off_line: 3.0, wet: 0.5 },
        TURNPIKE => Price { rise: 20.0, ruling: 20.0, steep: 60.0, off_line: 1.0, wet: 1.0 },
        _ => Price { rise: 20.0, ruling: 12.0, steep: 60.0, off_line: 0.5, wet: 1.0 },
    }
}

/// Standing water, ground too low to build on, marsh and a valley's floor,
/// for each cell of length (the railways' prices, `newland::passing`).
const WATER: f32 = 40.0;
const LOW: f32 = 3.0;
const MARSH: f32 = 1.5;
const FLOOR: f32 = 0.3;
/// A river's band, for each cell of length: crossing it squarely costs some
/// cell of way round, running along it far more.
const RIVER: f32 = 16.0;
/// A town's ground that is neither of the link's own cells, for each cell of length.
const TOWN: f32 = 6.0;
/// How far round the straight line between its places a way may stray, in cells.
const PAD: f32 = 0.4;
/// How much dearer than the way over the squares a straight line may be and still be taken.
const SLACK: f32 = 0.03;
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
}

/// One cell's ground as a way finds it, square by square.
#[derive(Clone, Debug)]
struct Patch {
    /// metres above the sea at the square's middle
    metres: [f32; FINE * FINE],
    /// what lying there costs besides its length, for each cell of length
    dear: [f32; FINE * FINE],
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
    /// Corners the true line dropped from the courses found (`ways.true_line`; for the measure).
    pub dropped: usize,
    /// The carter's way is on in this run (`ways.carters`).
    pub carters: bool,
    /// With the carter's way, by square of the whole map (`FINE` to a cell's
    /// side, row by row): worn, a kept course passes over it. Empty while off.
    worn_sq: Vec<bool>,
    /// Courses found whose way over the squares touched the edge of its box
    /// (for the measure), and courses for which the carter's way found no way
    /// within its refusals: sought again with the cart's limit lifted
    /// (`lifted.0`), and with standing water crossed as little as can be (`lifted.1`).
    pub edge: usize,
    pub lifted: (usize, usize),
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

fn patch(st: &State, rivers: &[[f32; 5]], c: usize) -> Patch {
    let w = st.world.W;
    let lf = st.world.landform.as_deref().expect("the new land");
    let l = OnLand { lf, w, h: st.world.H };
    let (cx, cy) = ((c % w) as f32, (c / w) as f32);
    let mut p = Patch { metres: [0.0; FINE * FINE], dear: [0.0; FINE * FINE], river: [false; FINE * FINE], ground: [OPEN; FINE * FINE] };
    for k in 0..FINE * FINE {
        let (x, y) = (cx + ((k % FINE) as f32 + 0.5) / FINE as f32, cy + ((k / FINE) as f32 + 0.5) / FINE as f32);
        let m = crossings::metres_at(&l, x, y);
        let n = crossings::node_at(&l, x, y);
        p.ground[k] = if m <= 0.0 || l.lake(n) > 0 {
            WATER_SQ
        } else if m < DRY_M || l.wet(n) >= 2 {
            WET
        } else {
            OPEN
        };
        let mut e = if m <= 0.0 || l.lake(n) > 0 {
            WATER
        } else if m < DRY_M {
            LOW
        } else {
            0.0
        };
        e += match l.wet(n) {
            0 => 0.0,
            1 => FLOOR,
            _ => MARSH,
        };
        p.metres[k] = m;
        p.dear[k] = e;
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
/// metres, its price for wet ground, whether a river is there, and its cell.
/// The cell's ground must be known (`know`).
fn square_at(b: &CourseBook, w: usize, sx: usize, sy: usize) -> (f32, f32, bool, usize) {
    let c = (sy / FINE) * w + sx / FINE;
    let k = (sy % FINE) * FINE + sx % FINE;
    let p = b.patches[c].as_deref().expect("the ground is known");
    (p.metres[k], p.dear[k], p.river[k], c)
}

/// The ground of a square of the whole map as the carter's way reads it
/// (`OPEN`, `WET`, `WATER_SQ`; a river's band is wet). The cell's ground must be known.
fn ground_at(b: &CourseBook, w: usize, sx: usize, sy: usize) -> u8 {
    let c = (sy / FINE) * w + sx / FINE;
    let k = (sy % FINE) * FINE + sx % FINE;
    let p = b.patches[c].as_deref().expect("the ground is known");
    if p.ground[k] == OPEN && p.river[k] { WET } else { p.ground[k] }
}

/// A square's rolling resistance against a worn way's (`ways.carters`):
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
/// the line than from its own edge (`ways.carters`).
const ON_WAY: f32 = 0.5 / FINE as f32;

/// Marks as worn the squares whose middles lie on a course's straight
/// lengths (within `ON_WAY`; `ways.carters`).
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

/// With the carter's way, the worn squares of every kept course, laid the
/// first time they are needed.
fn ensure_worn(st: &mut State) {
    let (w, h) = (st.world.W, st.world.H);
    if !st.wc.carters || st.wc.worn_sq.len() == w * FINE * h * FINE {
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
/// in a box `PAD` round the two, their ground at their middles, what lying on
/// each costs besides its length, and where a river's band is.
struct Field {
    x0: isize,
    y0: isize,
    x1: isize,
    y1: isize,
    nx: usize,
    ny: usize,
    /// metres above the sea at each square's middle
    ground: Vec<f32>,
    /// what lying there costs besides its length, for each cell of length
    dear: Vec<f32>,
    river: Vec<bool>,
    /// what a metre climbed or fallen costs, and a metre beyond the ruling, in
    /// cells of level way; and the metres a cell of length may climb
    rise: f32,
    steep: f32,
    ruling: f32,
    /// The carter's way (`ways.carters`), where it is on.
    carter: Option<Carter>,
}

/// The box as the carter's way prices it (`ways.carters`).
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
    /// a lane, which pays the carter's climb and keeps to the cart's limit; a
    /// turnpike or trunk road pays its own kind's climbing prices
    lane: bool,
    /// the refusals lifted, where no way was found within them: 1 the cart's
    /// limit, 2 that and standing water
    lift: u8,
}

impl Field {
    /// The box round `a` and `b` for a road of `kind`; `own` are the link's
    /// own cells, `town` tells a town's cell. The ground must be known
    /// (`know`). Priced as the carter's way where `carter` is `Some(lift)`
    /// (`ways.carters`; `lift`: its refusals lifted, `Carter::lift`), the worn squares laid (`ensure_worn`).
    fn priced(st: &State, a: (f32, f32), b: (f32, f32), kind: u8, own: [usize; 2], town: &[bool], carter: Option<u8>) -> Field {
        let pr = price(kind);
        let (w, h) = (st.world.W, st.world.H);
        let f = FINE as f32;
        let (fw, fh) = ((w * FINE) as isize, (h * FINE) as isize);
        let (x0, y0) = ((((a.0.min(b.0) - PAD) * f).floor() as isize).max(0), (((a.1.min(b.1) - PAD) * f).floor() as isize).max(0));
        let (x1, y1) = ((((a.0.max(b.0) + PAD) * f).floor() as isize).min(fw - 1), (((a.1.max(b.1) + PAD) * f).floor() as isize).min(fh - 1));
        let (nx, ny) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
        let n = nx * ny;
        let (mut ground, mut dear, mut river) = (vec![0.0f32; n], vec![0.0f32; n], vec![false; n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len_ab = dx.hypot(dy).max(1e-6);
        for i in 0..n {
            let (sx, sy) = ((x0 + (i % nx) as isize) as usize, (y0 + (i / nx) as isize) as usize);
            let (m, e, r, c) = square_at(&st.wc, w, sx, sy);
            ground[i] = m;
            let mut d = e * pr.wet;
            if !own.contains(&c) && town[c] {
                d += TOWN;
            }
            // off the straight line between the places
            let (px, py) = ((sx as f32 + 0.5) / f, (sy as f32 + 0.5) / f);
            d += pr.off_line * ((px - a.0) * dy - (py - a.1) * dx).abs() / len_ab;
            if r {
                d += RIVER;
            }
            dear[i] = d;
            river[i] = r;
        }
        let (rise, steep, ruling) = (pr.rise / CELL_M, pr.steep / CELL_M, CELL_M / pr.ruling);
        let carter = carter.map(|lift| {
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
                    h2[j * hx + i] = if i % 2 == 1 && j % 2 == 1 {
                        ground[(j / 2) * nx + i / 2]
                    } else {
                        crossings::metres_at(&l, (x0 as f32 + 0.5 * i as f32) / f, (y0 as f32 + 0.5 * j as f32) / f)
                    };
                }
            }
            Carter { rr, open, segs, town: tw, h2, lane: kind == LANE, lift }
        });
        Field { x0, y0, x1, y1, nx, ny, ground, dear, river, rise, steep, ruling, carter }
    }

    /// What a piece of way `len` cells long that climbs or falls `dh` metres
    /// pays for it under the carter's way, in cells of worn way: a lane half
    /// its rise and fall at a worn way's resistance (each metre between its
    /// ends is climbed once in the two journeys of a link hauled both ways),
    /// refused beyond the cart's limit unless lifted; a turnpike or trunk
    /// road its kind's rise, and steep beyond its ruling.
    fn climb(&self, cw: &Carter, dh: f32, len: f32) -> Option<f32> {
        let dh = dh.abs();
        if cw.lane {
            if cw.lift == 0 && dh > CART_LIMIT * len * CELL_M {
                return None;
            }
            Some(0.5 * dh / (R_WAY * CELL_M))
        } else {
            Some(self.rise * dh + self.steep * (dh - self.ruling * len).max(0.0))
        }
    }

    /// The square of the box a spot in cells lies in.
    fn square(&self, p: (f32, f32)) -> Option<usize> {
        let f = FINE as f32;
        let (sx, sy) = ((p.0 * f).floor() as isize, (p.1 * f).floor() as isize);
        (sx >= self.x0 && sx <= self.x1 && sy >= self.y0 && sy <= self.y1).then(|| (sy - self.y0) as usize * self.nx + (sx - self.x0) as usize)
    }

    /// What the straight line between two spots costs, read every half
    /// square: its length, the wet and the towns of the squares it lies on,
    /// and its climbs. With the true line (`on`, `ways.true_line`) the climbs
    /// are read on the line itself (`climb_along`); without, between the
    /// middles of the squares it passes, a climb each time it enters another
    /// square, judged steep over the length since it entered the last.
    fn line<L: Fine + ?Sized>(&self, on: Option<&L>, p: (f32, f32), q: (f32, f32)) -> Option<f32> {
        let f = FINE as f32;
        let dist = (q.0 - p.0).hypot(q.1 - p.1);
        let k = ((dist * f * 2.0).ceil() as usize).max(1);
        let len = dist / k as f32;
        if let Some(cw) = &self.carter {
            // the carter's way: the same samples, each piece paying its length at the
            // resistance of the squares at its two ends, and its climb read on the line
            let l = on.expect("the carter's way reads the ground on the line");
            // a spot's resistance: its square's, and a worn way's where it lies on a kept course
            let r_at = |v: usize, x: f32, y: f32| {
                let r = cw.open[v];
                if r == R_OPEN / R_WAY && cw.segs.iter().any(|s| seg_dist(x, y, s) <= ON_WAY) { 1.0 } else { r }
            };
            let first = self.square(p)?;
            let (mut prev, mut rp, mut h, mut total) = (first, r_at(first, p.0, p.1), crossings::metres_at(l, p.0, p.1), 0.0f32);
            for s in 1..=k {
                let t = s as f32 / k as f32;
                let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                let v = self.square((x, y))?;
                let rv = r_at(v, x, y);
                let r = 0.5 * (rp + rv);
                if !r.is_finite() {
                    return None;
                }
                let m = crossings::metres_at(l, x, y);
                total += len * (r + 0.5 * (cw.town[prev] + cw.town[v])) + self.climb(cw, m - h, len)?;
                (prev, rp, h) = (v, rv, m);
            }
            return Some(total);
        }
        let (dear, ground) = (&self.dear, &self.ground);
        let (mut prev, mut run, mut total) = (self.square(p)?, 0.0f32, 0.0f32);
        for s in 1..=k {
            let t = s as f32 / k as f32;
            let v = self.square((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t))?;
            run += len;
            total += len * (1.0 + 0.5 * (dear[prev] + dear[v]));
            if on.is_some() {
                prev = v;
            } else if v != prev {
                let dh = (ground[v] - ground[prev]).abs();
                total += self.rise * dh + self.steep * (dh - self.ruling * run).max(0.0);
                (prev, run) = (v, 0.0);
            }
        }
        if let Some(l) = on {
            total += climb_along(l, (self.rise, self.steep, self.ruling), p, q, k);
        }
        Some(total)
    }
}

/// What a straight line from `p` to `q` pays for its climbs, read on the line
/// itself (`ways.true_line`): the ground's metres (`crossings::metres_at`) at
/// each end of `k` even steps, each step paying `rise` for each metre it
/// climbs or falls and `steep` for each metre beyond `ruling` metres a cell of
/// its length. In cells of level way.
fn climb_along<L: Fine + ?Sized>(l: &L, (rise, steep, ruling): (f32, f32, f32), p: (f32, f32), q: (f32, f32), k: usize) -> f32 {
    let len = (q.0 - p.0).hypot(q.1 - p.1) / k as f32;
    let mut prev = crossings::metres_at(l, p.0, p.1);
    let mut total = 0.0f32;
    for s in 1..=k {
        let t = s as f32 / k as f32;
        let m = crossings::metres_at(l, p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
        let dh = (m - prev).abs();
        total += rise * dh + steep * (dh - ruling * len).max(0.0);
        prev = m;
    }
    total
}

/// What `seek` found: the points between the two places, the corners the
/// true line dropped, whether the way over the squares touched the box's
/// edge, and whether a way was found at all.
struct Sought {
    mid: Vec<(f32, f32)>,
    dropped: usize,
    edge: bool,
    found: bool,
}

/// The cheapest way from `a` to `b` for a road of `kind`, over the squares in
/// a box `PAD` round them, pulled taut: its points between `a` and `b` (not
/// those two), and how many corners the true line dropped. `own` are the
/// link's own cells, `town` tells a town's cell. Empty where the two are in
/// one square or no way is found. `carter`: priced as the carter's way
/// (`ways.carters`), with its refusals lifted as `Carter::lift` says.
fn seek(st: &State, a: (f32, f32), b: (f32, f32), kind: u8, own: [usize; 2], town: &[bool], true_line: bool, carter: Option<u8>) -> Sought {
    let fd = Field::priced(st, a, b, kind, own, town, carter);
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    walk(&fd, &land, a, b, true_line)
}

/// The search and the taut pull of `seek`, in a box laid (`Field::priced`),
/// on the ground `land`.
fn walk<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), true_line: bool) -> Sought {
    let none = |found: bool| Sought { mid: Vec::new(), dropped: 0, edge: false, found };
    let true_line = true_line || fd.carter.is_some();
    let slack = if fd.carter.is_some() { 0.0 } else { SLACK };
    let (Some(start), Some(goal)) = (fd.square(a), fd.square(b)) else { return none(true) };
    if start == goal {
        return none(true);
    }
    let f = FINE as f32;
    let (nx, ny) = (fd.nx, fd.ny);
    let n = nx * ny;
    let (ground, dear, river) = (&fd.ground, &fd.dear, &fd.river);
    let (rise, steep, ruling) = (fd.rise, fd.steep, fd.ruling);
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
            // a knight's move pays for the river between too
            let mid = (vy - sy / 2) as usize * nx + (vx - sx / 2) as usize;
            let len = ((sx * sx + sy * sy) as f32).sqrt() / f;
            let step = if let Some(cw) = &fd.carter {
                // the carter's way: the resistance of the squares the step touches, and
                // its climb read at its two ends and its middle, on the lattice of half squares
                let r = if mid != u && mid != v { (cw.rr[u] + cw.rr[mid] + cw.rr[v]) / 3.0 } else { 0.5 * (cw.rr[u] + cw.rr[v]) };
                if !r.is_finite() {
                    continue;
                }
                let hx = 2 * nx + 1;
                let at = |i: isize, j: isize| cw.h2[j as usize * hx + i as usize];
                let (hu, hm, hv) = (at(2 * ux + 1, 2 * uy + 1), at(2 * ux + 1 + sx, 2 * uy + 1 + sy), at(2 * vx + 1, 2 * vy + 1));
                let (Some(c1), Some(c2)) = (fd.climb(cw, hm - hu, 0.5 * len), fd.climb(cw, hv - hm, 0.5 * len)) else { continue };
                len * (r + 0.5 * (cw.town[u] + cw.town[v])) + c1 + c2
            } else {
                let dh = (ground[v] - ground[u]).abs();
                let over = if mid != u && mid != v && river[mid] { RIVER * len } else { 0.0 };
                len * (1.0 + 0.5 * (dear[u] + dear[v])) + over + rise * dh + steep * (dh - ruling * len).max(0.0)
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
    let on = true_line.then_some(land);
    let line = |p: (f32, f32), q: (f32, f32)| fd.line(on, p, q);
    // pulled taut: from each point on, straight to the furthest point that the straight
    // line reaches for no more than the way over the squares costs between them
    let mut taut = Vec::new();
    let mut i = 0;
    while i < last {
        let mut j = last;
        while j > i + 1 && !line(pts[i], pts[j]).is_some_and(|c| c <= (best[path[j]] - best[path[i]]) * (1.0 + slack) + 1e-4) {
            j -= 1;
        }
        if j < last {
            taut.push(pts[j]);
        }
        i = j;
    }
    if !true_line {
        return Sought { mid: taut, dropped: 0, edge, found: true };
    }
    // the true line: the corners as they are kept (in `UNIT`s), and each corner
    // dropped where the straight line past it costs less than the two through it
    let mut kept = vec![a];
    kept.extend(taut.into_iter().map(|p| CourseBook::at(quant(p))));
    kept.push(b);
    let dropped = drop_corners(&mut kept, line);
    Sought { mid: kept[1..kept.len() - 1].to_vec(), dropped, edge, found: true }
}

/// Drops each corner of `pts` (not the two ends) where the straight line from
/// the corner before it to the corner after costs less than the two lines
/// through it, as `line` prices them, until no corner can be dropped; how many
/// it dropped. A corner whose neighbour went is looked at again.
fn drop_corners(pts: &mut Vec<(f32, f32)>, line: impl Fn((f32, f32), (f32, f32)) -> Option<f32>) -> usize {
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
/// how a cell's place is chosen (`place`). The ground must be known. With the
/// true line (`ways.true_line`) its climbs are read on the line itself
/// (`climb_along`), otherwise between the middles of the squares.
fn straight_cost(st: &State, p: (f32, f32), q: (f32, f32), true_line: bool) -> f32 {
    let pr = price(LANE);
    let w = st.world.W;
    let (fw, fh) = (st.world.W * FINE, st.world.H * FINE);
    let f = FINE as f32;
    let dist = (q.0 - p.0).hypot(q.1 - p.1);
    let k = ((dist * f).ceil() as usize).max(1);
    let len = dist / k as f32;
    if st.wc.carters {
        // the carter's way: each square's resistance, standing water refused, and
        // half the rise and fall read on the line; the cart's limit is not read
        // here, since a straight line is not the course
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
        return total;
    }
    let at = |t: f32| {
        let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
        square_at(&st.wc, w, ((x * f) as usize).min(fw - 1), ((y * f) as usize).min(fh - 1))
    };
    let mut prev = at(0.0);
    let mut total = 0.0;
    for s in 1..=k {
        let here = at(s as f32 / k as f32);
        let dh = (here.0 - prev.0).abs();
        let wet = 0.5 * (prev.1 + here.1) + if here.2 { RIVER } else { 0.0 };
        if true_line {
            total += len * (1.0 + wet);
        } else {
            total += len * (1.0 + wet) + pr.rise / CELL_M * dh + pr.steep / CELL_M * (dh - CELL_M / pr.ruling * len).max(0.0);
        }
        prev = here;
    }
    if true_line {
        let lf = st.world.landform.as_deref().expect("the new land");
        let land = OnLand { lf, w, h: st.world.H };
        total += climb_along(&land, (pr.rise / CELL_M, pr.steep / CELL_M, CELL_M / pr.ruling), p, q, k);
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
fn choose_place(st: &mut State, c: usize, others: &[(f32, f32)], true_line: bool) -> (f32, f32) {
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
        let (m, e, r, _) = square_at(&st.wc, w, sx, sy);
        // not in water, nor on a river's band, nor on ground too low to build on
        let water = if st.wc.carters { ground_at(&st.wc, w, sx, sy) == WATER_SQ } else { e >= LOW };
        if r || water || m < DRY_M {
            continue;
        }
        // nor on a steep slope: above 1 in 12, priced as the squares price ground to build on
        // (the carter's way: no steeper than the cart's limit, and no price for it)
        let lf = st.world.landform.as_deref().unwrap();
        let l = OnLand { lf, w, h: st.world.H };
        let d = 0.5 / f;
        let grade = (crossings::metres_at(&l, p.0 + d, p.1) - crossings::metres_at(&l, p.0 - d, p.1)).hypot(crossings::metres_at(&l, p.0, p.1 + d) - crossings::metres_at(&l, p.0, p.1 - d)) / 125.0;
        if grade > if st.wc.carters { CART_LIMIT } else { 1.0 / 8.0 } {
            continue;
        }
        let ways: f32 = others.iter().map(|&o| straight_cost(st, p, o, true_line)).sum();
        let cost = if st.wc.carters { ways + LEAN * (p.0 - meet.0).hypot(p.1 - meet.1) } else { ways + e + (grade / 0.083).powi(2).min(4.0) * 0.1 + LEAN * (p.0 - meet.0).hypot(p.1 - meet.1) };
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

/// As the run opens: the made roads that stand, as `road_segments` joins them,
/// are given their places and courses (dated the year before the first), and
/// the squares of the opening face them.
pub fn open(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !active(st, P) {
        return;
    }
    let _ = C;
    start_book(st);
    st.wc.carters = P.ways.carters;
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
    find(st, &links, y16, P.ways.true_line);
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
    st.wc.carters = P.ways.carters;
    let _ = C;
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
                if !st.wc.courses.contains_key(&(l as u32)) {
                    new.push(l);
                }
            }
        }
    }
    find(st, &new, year.clamp(i16::MIN as i64, i16::MAX as i64) as i16, P.ways.true_line);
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

/// Places for the cells of `links` that have none, then a course for each link.
fn find(st: &mut State, links: &[usize], year: i16, true_line: bool) {
    if links.is_empty() {
        return;
    }
    let N = st.N;
    ensure_worn(st);
    // the carter's way: the heaviest link first, by the weight carted over it this year
    let mut order = links.to_vec();
    if st.wc.carters {
        let weight = |l: usize| st.tf.goods.get(l).copied().unwrap_or(0.0);
        order.sort_by(|&x, &y| weight(y).total_cmp(&weight(x)).then(x.cmp(&y)));
    }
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
        let p = choose_place(st, c, &others, true_line);
        st.wc.place[c] = quant(p);
        st.wc.placed[c] = year;
        st.wc.new_places.push(c as u32);
        st.wc.found.0 += 1;
    }
    let town: Vec<bool> = st.urban.clone();
    for &l in links {
        let (c, m) = (l / 4, other(l));
        let (a, b) = (CourseBook::at(st.wc.place[c]), CourseBook::at(st.wc.place[m]));
        let lv = st.road[c].min(3).min(st.road[m].min(3));
        let kind = kind_of(st, c, m, lv);
        know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
        let carter = st.wc.carters.then_some(0);
        let mut got = seek(st, a, b, kind, [c, m], &town, true_line, carter);
        if !got.found && carter.is_some() {
            // no way within the carter's refusals: sought again over ground steeper than
            // the cart takes, and then across water, crossing as little of it as can be
            got = seek(st, a, b, kind, [c, m], &town, true_line, Some(1));
            st.wc.lifted.0 += 1;
            if !got.found {
                got = seek(st, a, b, kind, [c, m], &town, true_line, Some(2));
                st.wc.lifted.1 += 1;
            }
        }
        st.wc.dropped += got.dropped;
        st.wc.edge += got.edge as usize;
        let mut pts = vec![st.wc.place[c]];
        pts.extend(got.mid.into_iter().map(quant));
        pts.push(st.wc.place[m]);
        pts.dedup();
        wear_course(&mut st.wc, w, h, &pts);
        st.wc.courses.insert(l as u32, Course { year, kind, pts });
        st.wc.new_courses.push(l as u32);
        st.wc.found.1 += 1;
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
        out.push(*drawn as u8 | (course.is_some() as u8) << 1);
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
/// year on; 2: its course follows), and where its course follows: the year it
/// was found, zigzagged, its kind (`KINDS`), its number of points, and each
/// point as the zigzagged step from the one before in `UNIT`s (the first from
/// nought). A course's first point is the place of the link's own cell `c`,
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
            Some(Course { year, kind, pts })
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
/// the towns as they stand now. A course found this year under
/// `ways.true_line` has none.
pub fn droppable(st: &mut State, l: u32) -> usize {
    let Some(course) = st.wc.courses.get(&l) else { return 0 };
    let pts: Vec<(f32, f32)> = course.pts.iter().map(|&p| CourseBook::at(p)).collect();
    let kind = course.kind;
    if pts.len() < 3 {
        return 0;
    }
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let c = l as usize / 4;
    let Some(m) = traffic::other_end(st.world.W, st.world.H, c, l as usize % 4) else { return 0 };
    know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
    ensure_worn(st);
    let fd = Field::priced(st, a, b, kind, [c, m], &st.urban, st.wc.carters.then_some(0));
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    let line = |p: (f32, f32), q: (f32, f32)| fd.line(Some(&land), p, q);
    (1..pts.len() - 1)
        .filter(|&i| match (line(pts[i - 1], pts[i + 1]), line(pts[i - 1], pts[i]), line(pts[i], pts[i + 1])) {
            (Some(past), Some(x), Some(y)) => past < x + y,
            _ => false,
        })
        .count()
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
            let steep = 1.0 / price(course.kind).ruling;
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
            let n = NODES * SIDE;
            let at = |i: usize| (i as f32 + 0.5) / NODES as f32 * CELL_M;
            Plane { height: (0..n * n).map(|k| 1000.0 + gx * at(k % n) + gy * at(k / n)).collect() }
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
    fn field(l: &Plane, a: (f32, f32), b: (f32, f32), kind: u8) -> Field {
        let pr = price(kind);
        let f = FINE as f32;
        let fw = (SIDE * FINE) as isize;
        let (x0, y0) = ((((a.0.min(b.0) - PAD) * f).floor() as isize).max(0), (((a.1.min(b.1) - PAD) * f).floor() as isize).max(0));
        let (x1, y1) = ((((a.0.max(b.0) + PAD) * f).floor() as isize).min(fw - 1), (((a.1.max(b.1) + PAD) * f).floor() as isize).min(fw - 1));
        let (nx, ny) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
        let ground = (0..nx * ny).map(|i| crossings::metres_at(l, ((x0 + (i % nx) as isize) as f32 + 0.5) / f, ((y0 + (i / nx) as isize) as f32 + 0.5) / f)).collect();
        let (rise, steep, ruling) = (pr.rise / CELL_M, pr.steep / CELL_M, CELL_M / pr.ruling);
        Field { x0, y0, x1, y1, nx, ny, ground, dear: vec![0.0; nx * ny], river: vec![false; nx * ny], rise, steep, ruling, carter: None }
    }

    /// The same box priced as a lane's carter's way (`ways.carters`), each
    /// square's resistance against a worn way's given by `rr` from the
    /// square's place on the map (in squares), no town.
    fn carter_field(l: &Plane, a: (f32, f32), b: (f32, f32), rr: impl Fn(isize, isize) -> f32) -> Field {
        let mut fd = field(l, a, b, LANE);
        let f = FINE as f32;
        let (nx, ny) = (fd.nx, fd.ny);
        let r: Vec<f32> = (0..nx * ny).map(|i| rr(fd.x0 + (i % nx) as isize, fd.y0 + (i / nx) as isize)).collect();
        let (hx, hy) = (2 * nx + 1, 2 * ny + 1);
        let h2 = (0..hx * hy).map(|k| crossings::metres_at(l, (fd.x0 as f32 + 0.5 * (k % hx) as f32) / f, (fd.y0 as f32 + 0.5 * (k / hx) as f32) / f)).collect();
        fd.carter = Some(Carter { open: r.clone(), rr: r, segs: Vec::new(), town: vec![0.0; nx * ny], h2, lane: true, lift: 0 });
        fd
    }

    /// A course's points, its two ends first and last.
    fn course(fd: &Field, l: &Plane, a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
        let got = walk(fd, l, a, b, true);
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
            let (cost, dist) = (fd.line(Some(&l), a, b).unwrap(), (b.0 - a.0).hypot(b.1 - a.1));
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
        assert!(fd.line(Some(&l), a, b).is_none(), "the straight line up the slope is refused");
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
        let lake = |x: isize, y: isize| (x >= (5.5 * f) as isize && x < (6.0 * f) as isize && y >= (4.0 * f) as isize && y < (5.5 * f) as isize);
        let rr = move |x: isize, y: isize| if lake(x, y) { f32::INFINITY } else { R_OPEN / R_WAY };
        let (a, b) = ((4.5, 5.2), (7.0, 5.3));
        let fd = carter_field(&l, a, b, rr);
        assert!(fd.line(Some(&l), a, b).is_none(), "the straight line over the water is refused");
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
        for kind in [LANE, TURNPIKE, TRUNK] {
            let fd = field(&l, a, b, kind);
            let on = fd.line(Some(&l), a, b).unwrap();
            assert!((on - dist).abs() < 1e-4 * dist, "kind {kind}: the true line costs {on} for a length of {dist}");
            // read at the squares' middles it was charged a climb each time it clipped a higher square
            let off = fd.line(None::<&Plane>, a, b).unwrap();            assert!(off > dist * 1.5, "kind {kind}: the squares' middles charged only {off} for {dist}");
        }
        // and a cell's place reads the same line the same way
        let pr = price(LANE);
        let k = ((dist * FINE as f32).ceil() as usize).max(1);
        // (what is left is the rounding of metres near 2,000 m in 32 bits: under a millimetre a step)
        let climb = climb_along(&l, (pr.rise / CELL_M, pr.steep / CELL_M, CELL_M / pr.ruling), a, b, k);
        assert!(climb.abs() < 1e-4 * dist, "a lane's place pays {climb} for its climbs along the contour");
    }

    #[test]
    fn a_line_at_the_ruling_grade_pays_no_steep_term() {
        for kind in [LANE, TURNPIKE, TRUNK] {
            let pr = price(kind);
            let (a, b): ((f32, f32), (f32, f32)) = ((4.2, 5.1), (7.9, 5.1));
            let dist = b.0 - a.0;
            let climb = dist * CELL_M / pr.ruling;
            let k = ((dist * FINE as f32 * 2.0).ceil() as usize).max(1);
            let (rise, steep, ruling) = (pr.rise / CELL_M, pr.steep / CELL_M, CELL_M / pr.ruling);
            // at the ruling grade: its climb at the price of a metre climbed, and no more
            let at = climb_along(&Plane::new(1.0 / pr.ruling, 0.0), (rise, steep, ruling), a, b, k);
            assert!((at - rise * climb).abs() < 1e-4 * rise * climb, "kind {kind}: {at} against {}", rise * climb);
            // a tenth steeper: the tenth beyond pays the steep term
            let over = climb_along(&Plane::new(1.1 / pr.ruling, 0.0), (rise, steep, ruling), a, b, k);
            let want = 1.1 * rise * climb + steep * 0.1 * climb;
            assert!((over - want).abs() < 1e-3 * want, "kind {kind}: {over} against {want}");
        }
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
