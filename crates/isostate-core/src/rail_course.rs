//! The railway's course (`docs/rules/rail-course.md`), laid by the
//! simulation and kept: roads stage 5b, behind `ways.rail_course`, on in the
//! game since roads stage 5c (11 December 2026), when the viewer began to
//! draw it. Nothing in the economy reads it.
//!
//! - **The railway's point in a cell.** The lines through a cell pass at one
//!   point, chosen the year the first of them reaches it and never moved
//!   (`place_points`): the spot of the cell where the straight lengths to the
//!   points on either side cost the railway least, a town's built squares
//!   priced at the road card's town price, so that a station stands at the
//!   edge of an old town, leaning a little toward the town's meeting place.
//!   Each point keeps its level, chosen with it (`point_levels`), so lines
//!   meet at one level and a branch added later moves nothing.
//! - **The railway's card** (`rail_card`), in this book, laid on the same box
//!   as a road's (`finder::LandBox`): its length's price (a cell of line's
//!   rails, timber and stone with their navvies, in hand-months), its
//!   formation's width (`WIDTH_M`), its ruling grade (1 in 100) and its bank
//!   (1 in 37.7), only railways' formations ridden, and standing water
//!   refused. Each sample of a course costs the least of its earth, a tunnel
//!   at its depth and a viaduct at its height, at prices read from the
//!   engineers' books of 1835 to 1875 (`TUNNEL_HM`, `COVER_HM`, `VIADUCT_HM`),
//!   and is a tunnel or a viaduct where that is the cheapest: from about
//!   37 m of cutting and 60 m of bank.
//! - **A link's course** is found the year its line is promoted, between its
//!   two cells' points, by the builder's search with its two ends pinned to
//!   the points' kept levels (`finder::Field::ends`), at the least grade
//!   the two points need (`need_grade`: the ruling grade where that is
//!   enough, steeper up to the bank where it is not), and graded (`lay_link`).
//! - **Quantities apart from prices** (`Quantities`): its length, the metres
//!   climbed and fallen, the earth cut and banked, and its structures, each
//!   by kind, length and height. The card prices them; it does not compute them.
//!
//! What it writes for the record is a log of each year's points and courses
//! in the ways' log's layout (`courses::encode_year`), each course its
//! formation sample by sample, and a table of every course's quantities and
//! one of its structures. A live game hands the same log over a year at a
//! time (`live::LiveYear::rails`).

use isostate_globe::m;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::courses::{self, Course, CourseBook, CART_LIMIT, CELL_M, DRY_M, FINE, INSET, LEAN, PAD, RES, SIDE, TRY, WATER_SQ, WET};
use crate::crossings::{self, Fine, OnLand};
use crate::finder::{grade, seek, BuildStep, Field, LandBox, Leave};
use crate::params::Params;
use crate::squares::Tenant;
use crate::state::State;

/// The switch: the ways' switches that are not one way's own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WaysParams {
    /// The railway's course is laid by the simulation and kept, link by link
    /// between each cell's railway point, the year a line is promoted, with
    /// its levels, its quantities and its structures, and the record keeps it
    /// (`rail_course`, docs/rules/rail-course.md). Read by no rule.
    pub rail_course: bool,
    /// The railway's course turns no more sharply than its least radius
    /// (`RADIUS_M`): the builder's search refuses any step that turns from
    /// the step a level came by more than a curve of that radius turns
    /// between the two steps' middles (docs/rules/rail-course.md, "The least
    /// radius"). Read by no rule; only the rail log moves.
    pub rail_radius: bool,
    /// Working a grade has a price, and a tunnel's depth an interim one: a
    /// link's ruling grade is priced once a link (banking engines, `E_KM`),
    /// its rise and fall gap by gap (`F_KM`), a tunnel beyond the year's
    /// deepest shaft pays interest on its years of building (`SHAFT`,
    /// `PACE`), and the points are levelled by the grader's sum
    /// (docs/rules/rail-course.md, "Working a grade"). Read by no rule; only
    /// the rail log moves.
    pub rail_bank_price: bool,
    /// The railway's route reads the course's card: each link between two
    /// cells is priced once a run by grading the straight piece between their
    /// points (meeting places where a cell has none yet), and again when a
    /// cell at either end gets its point and level, in place of the cells'
    /// prices of `railways::build_cost` (docs/rules/rail-course.md, "The
    /// route"). Acts only where `rail_course` acts.
    pub rail_route: bool,
    /// The railway's course goes round standing water within its grade: a
    /// railway is never ferried, so the water it refuses does not free its
    /// levels from the grade's climb to the link's far point, as a ferry's
    /// crossing frees a road's (docs/rules/rail-course.md, "Round the
    /// water"). Read by no rule; only the rail log moves.
    pub rail_round_water: bool,
}

/// No switch of its own for the Rules tab and nothing fixed at the start, as
/// the courses' (`params::RULES`, where it is listed by its field).
impl crate::params::Rule for WaysParams {}

impl Default for WaysParams {
    /// Off.
    fn default() -> WaysParams {
        WaysParams { rail_course: false, rail_radius: false, rail_bank_price: false, rail_route: false, rail_round_water: false }
    }
}

impl WaysParams {
    /// The game's: the railway's course laid and kept, which the viewer
    /// draws (roads stage 5c, 11 December 2026), round the water (15
    /// December 2026) and its least radius (16 December 2026).
    pub fn game() -> WaysParams {
        WaysParams { rail_course: true, rail_radius: true, rail_bank_price: false, rail_route: false, rail_round_water: true }
    }
}

/// A double line's formation, metres: 30 feet, the width a Great Western
/// line kept between the walls of its bridges and tunnels and on its banks,
/// as a modellers' forum recalls it (rmweb.co.uk, "1820 embankment dimensions
/// GWR", read 10 December 2026). Estimated: no engineer's book was found
/// that gives it.
pub const WIDTH_M: f32 = 9.1;
/// A metre of double line in tunnel, hand-months: the median of six
/// tunnels of 1835 to 1875 (Blechingley and Saltwood in Simms's *Practical
/// Tunnelling*, 1844; Kilsby, Woodhead, Standedge and Blea Moor), each its
/// cost a metre over 22 days of an ordinary hand's wage of its year
/// (docs/rules/rail-course.md, "The price list").
pub const TUNNEL_HM: f32 = 20.9;
/// What each metre of cover adds to a metre of tunnel, hand-months: Simms's
/// working shafts, 2.03 hand-months a metre down, one each 200 yards.
pub const COVER_HM: f32 = 0.0111;
/// A metre of viaduct for each metre of its height, hand-months: the median
/// of four of 1839 to 1850 (Stockport, Ouse Valley, Digswell, Lockwood), each
/// its cost over its length times its height.
pub const VIADUCT_HM: f32 = 0.90;
/// A cutting or bank deeper or higher than this is listed among a course's
/// structures, metres: a threshold of the list, not a price (every cubic
/// metre is in the earth cut and banked).
pub const LISTED_M: f32 = 2.0;

/// How far either side of the straight line between its two points a
/// link's course is sought, in squares of 125 m: chosen by hand for the time
/// a run takes (2 squares, not 3, kept the eight areas' runs to 2050 at 1.07
/// times main's processor time, not 1.09, and moved the measure by about
/// 2 per cent; docs/rules/rail-course.md, "The corridor").
pub const CORRIDOR: f32 = 2.0;

/// The railway's least radius, metres, where `ways.rail_radius` is on: a
/// floor set by the rolling stock (its rigid wheelbase, its flanges' wear,
/// its drag in a curve), not by speed. The median of the least radii of three
/// standard-gauge main lines laid on a bank near the card's: the Semmering
/// 190 m (1854), the Brenner 264 m (1867) and the Gotthard's ramps 300 m
/// (1882), each read from its own article on Wikipedia (docs/rules/rail-course.md,
/// "The least radius"). One floor for every year: later lines were laid
/// wider, and the speed's term waits for line speeds read by year.
pub const RADIUS_M: f32 = 264.0;

/// The wider corridors, in squares of 125 m either side of the straight
/// line and beside it alone (`finder::Card::flank`), in which a link is
/// sought again, in turn, where `ways.rail_radius` is on and the search in
/// `CORRIDOR` lays it straight or finds no way: 362 m. Under the radius a
/// curve that leaves the straight line round a spur needs more room than
/// 250 m; but a ring of the radius, some 750 m across, must not fit, or the
/// course coils again, so the flank stays under 375 m and does not reach
/// round the points (docs/rules/rail-course.md, "The corridor under the
/// least radius"). The box round the two points (`courses::PAD`, 800 m) holds it.
pub const WIDER: [f32; 1] = [2.9];

/// The free grade, a train's resistance on the level as a share of its
/// weight: 6 lb a ton, the median of Wellington's usual 4 (*The Economic
/// Theory of the Location of Railways*, 1887, ch. XIII), Webb's 6 (*The
/// Economics of Railroad Construction*, §204) and Vose's 8.6 at 10 mph
/// (*Handbook of Railroad Construction*, 1857, §54). A descent steeper than
/// it needs its brakes, so rise and fall within it is free (`ways.rail_bank_price`).
pub const FREE: f32 = 0.003;
/// The ruling grade's price, km of a link's traffic's running for each
/// metre a link held at grade G climbs beyond the ruling grade R if all of it
/// climbed at G (`ways.rail_bank_price`): the banking engines a train loaded
/// for R needs on G, up with it and back light, 2k / (r + R) engine-km a
/// metre, k a banker's mile-run against a train-mile: Webb's 0.4505 (§206)
/// with r = 6 lb a ton. Wellington's own figure (76.6 ct a mile of incline a
/// round trip on a $1.00 train-mile, ch. XVI) gives 0.0589, within 1.2.
pub const E_KM: f32 = 0.0693;
/// Rise and fall's price, km of a link's traffic's running for each metre a
/// gap climbs beyond what the free grade climbs over it, the other way's
/// descent and its brakes included (`ways.rail_bank_price`): Wellington's
/// Class C, $2.67 a year a foot a daily train, round trip, on a $1.00
/// train-mile (1887, ch. IX, Table 124).
pub const F_KM: f32 = 0.0386;
/// Curvature's price, km of running for each degree a course turns, both
/// ways: Wellington's 0.0593 ct a degree a train on a $1.00 train-mile
/// (1887, ch. VIII, Table 115). Measured and printed, never charged.
pub const C_KM: f32 = 0.00191;
/// The deepest shaft sunk by each year, metres, a row holding until the
/// next (`ways.rail_bank_price`, the interim cover term): Dolcoath, Cornwall,
/// about 300 feet in 1746 and 600 in 1778 (Wikipedia, "Dolcoath mine"); the
/// Vojtech shaft at Pribram, 1800 to 1935 (Czech Wikipedia, "Dul Vojtech",
/// its table); Western Deep Levels' No. 3 shaft, 2 km, 1961 (Wikipedia,
/// "TauTona Mine"). Deeper mines since were reached by shafts sunk from inside them.
pub const SHAFT: [(i64, f32); 10] = [(i64::MIN, 91.0), (1778, 180.0), (1800, 284.0), (1820, 317.0), (1840, 478.0), (1875, 1001.0), (1890, 1108.0), (1920, 1206.0), (1935, 1263.0), (1961, 2000.0)];
/// A tunnel face's pace by year, metres a calendar year (the interim cover
/// term): by hand, 1.27 m a day (the Mont Cenis to 1863); compressed-air
/// drills, 2.24 m a day (the Mont Cenis from 1863; both German Wikipedia,
/// "Mont-Cenis-Eisenbahntunnel"); dynamite, the Gotthard's 15.0 km from two
/// faces in 7.4 years (1872 to 1880); hydraulic drills, the Simplon's 19.8 km
/// in 6.3 years (1898 to 1905); boring machines, the Channel Tunnel's 50.5 km
/// in 2.75 years (1988 to 1990).
pub const PACE: [(i64, f32); 5] = [(i64::MIN, 464.0), (1863, 818.0), (1872, 1010.0), (1898, 1582.0), (1988, 9180.0)];

/// A tunnel's end, hand-months, charged where a run of tunnel begins and
/// where it ends (`ways.rail_bank_price`): its portal, Saltwood's "Tunnel
/// Entrances", excavation and brickwork, £1,628 8s 9d for the two (F. W.
/// Simms, *Practical Tunnelling*, 1844, ch. I), at its labourers' 3s 3d a day
/// over 22 days. Its approach cutting is the earth of the samples before it,
/// priced already; no cost of setting out a tunnel was found, so none is added.
pub const END_HM: f32 = 228.0;

/// A metre of water a railway's bridge spans, hand-months (`ways.rail_route`):
/// the median of three bridges over rivers, each its cost over the metres of
/// water it spans and 22 days of a London builder's labourer's wage of its
/// years (A. L. Bowley, *Wages in the United Kingdom in the Nineteenth
/// Century*, 1900, section XII: 3s a day from 1847, 3s 4d from 1853): the High
/// Level Bridge at Newcastle, £243,000 with its immediate approaches over four
/// river spans of 38.1 m (1847-49), 483; the Royal Border Bridge, £253,000
/// over thirteen river arches of 18.6 m (1847-50), 317; the Royal Albert
/// Bridge, the contractor's £162,000 over the Tamar's 340 m (1854-59), 130.
/// All three high over large rivers: a ceiling for a small one
/// (docs/rules/rail-course.md, "The route").
pub const BRIDGE_HM: f32 = 317.0;

/// A table's value for a year (the last row at or before it).
fn by_year(table: &[(i64, f32)], year: i64) -> f32 {
    table.iter().rev().find(|r| r.0 <= year).map_or(table[0].1, |r| r.1)
}

/// What a km of link `l`'s traffic's running is worth to build against,
/// hand-months (`ways.rail_bank_price`): a km of line's running
/// (`transport::RAIL_COST` a cell, half of it a km) at the island's carting
/// price (`longrun::freight`), for the weight the link carried last year one
/// way (`TrafficState::goods`, both ways together, halved: a gap climbed one
/// way is the other's descent), times the traffic the promoters reckon on
/// (`rail_induced`), capitalised over the railway's hurdle (`rail_hurdle`), at
/// the island's wage. Nought where the link carried nothing.
pub(crate) fn working(st: &State, P: &Params, l: usize) -> f32 {
    let wage = crate::carriage::island_wage(st);
    let wage = if wage > 0.0 && wage.is_finite() { wage } else { 1.0 };
    let weight = st.tf.goods.get(l).copied().unwrap_or(0.0).max(0.0) as f64;
    let w = crate::transport::RAIL_COST / 2.0 * crate::longrun::freight(st, P) * 0.5 * weight * P.rail_induced / P.rail_hurdle / wage;
    if w.is_finite() { w as f32 } else { 0.0 }
}

/// A link's ruling price, hand-months: `working` times `E_KM` for each metre
/// it would climb beyond the ruling grade held at grade `g` over `len_m`
/// metres; nought at or under the ruling grade.
pub(crate) fn ruling_price(working: f32, g: f32, len_m: f32) -> f32 {
    working * E_KM * (g - crate::railways::RULING as f32).max(0.0) * len_m
}

/// The grades a railway's link may be held to under `ways.rail_bank_price`:
/// from `from` up by 5 per cent at a time to the bank, the bank last.
fn ladder(from: f32) -> Vec<f32> {
    let bank = crate::railways::BANK as f32;
    let mut out = Vec::new();
    let mut g = from;
    while g < bank {
        out.push(g);
        g *= 1.05;
    }
    out.push(bank);
    out
}

/// What working a grade costs a link in its year (`ways.rail_bank_price`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bank {
    /// `working`, hand-months a km of running
    pub working: f32,
    /// the year's deepest shaft (`SHAFT`), a face's pace (`PACE`), the railway's hurdle
    pub deep: f32,
    pub pace: f32,
    pub hurdle: f32,
}

impl Bank {
    fn of(st: &State, P: &Params, l: usize, year: i64) -> Bank {
        Bank { working: working(st, P, l), deep: by_year(&SHAFT, year), pace: by_year(&PACE, year), hurdle: P.rail_hurdle as f32 }
    }

    /// Prices the box `fd` of a link from `a` to `b` by it: rise and fall,
    /// and the cover term's ground where any of the box lies deeper than D.
    fn price(&self, fd: &mut Field, a: (f32, f32), b: (f32, f32)) {
        if let Some(bs) = fd.card.build.as_mut() {
            bs.rise = self.working * F_KM;
            bs.free = FREE;
            bs.deep = self.deep;
            bs.end = END_HM;
        }
        let top = fd.carter.h2.iter().fold(f32::NEG_INFINITY, |m, &z| m.max(z));
        fd.deep = (top > self.deep).then(|| crate::finder::Deep::of(fd, a, b, self.pace, self.hurdle));
    }
}

/// The kinds of structure (`Structure::kind`).
pub const STRUCTURES: [&str; 5] = ["bridge", "viaduct", "tunnel", "bank", "cutting"];
const BRIDGE: u8 = 0;
pub const VIADUCT: u8 = 1;
pub const TUNNEL: u8 = 2;
const BANK: u8 = 3;
const CUTTING: u8 = 4;

/// What a sample of a railway's formation lying `d` metres under the ground
/// (over it where `d` is negative) is by the price list: a tunnel or a viaduct
/// where that is cheaper than its earth (`TUNNEL`, `VIADUCT`), and its own
/// earth, a cutting or a bank, where not (None). The rule a course's
/// structures are classed by (`quantities`), for the viewer, which draws each
/// structure as it was priced.
pub fn class(d: f32) -> Option<u8> {
    match build_step(0.0, 0.0).class(d) {
        Leave::Tunnel => Some(TUNNEL),
        Leave::Viaduct => Some(VIADUCT),
        Leave::Earth => None,
    }
}

/// One structure of a course: its kind (`STRUCTURES`), where it begins along
/// the course and its length, metres, and its height (a bridge's, a
/// viaduct's or a bank's, over the ground) or depth (a tunnel's or a
/// cutting's, under it), the most along it, metres.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Structure {
    pub kind: u8,
    pub from: f32,
    pub length: f32,
    pub height: f32,
}

/// What a course is, apart from what it costs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quantities {
    /// Metres of line; metres climbed and fallen from its first point to its last.
    pub length: f32,
    pub climbed: f32,
    pub fallen: f32,
    /// Earth cut and banked, m3, where it is cheaper than a tunnel or a
    /// viaduct (none is counted for either: their price is their own).
    pub cut: f32,
    pub banked: f32,
    /// The steepest of its samples' grades, rise over length.
    pub steepest: f32,
    /// The grade the search held (the ruling grade, or the least the
    /// straight line climbs where no way in the box climbs at it).
    pub held: f32,
    pub structures: Vec<Structure>,
    /// What the card prices it at, hand-months: the bill (length and earth,
    /// a town's ground at its price), and what building it costs (length
    /// over land and earth).
    pub bill: f32,
    pub build: f32,
    /// A way was found and graded; where not, the course is the straight
    /// line between its points and its quantities are nought.
    pub found: bool,
    /// Under `ways.rail_bank_price`, for the measure (printed with
    /// `ISOSTATE_RAIL_TIMES`, never written to the record): the metres
    /// climbed and fallen beyond the free grade and rise and fall's price;
    /// the ruling price at its steepest grade as graded (no gentler than the
    /// ruling grade); the cover term's price, the metres of tunnel beyond the
    /// year's deepest shaft, the longest drive to one in years, and the
    /// samples beyond it no square of the corridor lay within D of; the
    /// degrees it turns and curvature's price, measured and never charged.
    pub beyond: f32,
    pub rise: f32,
    pub ruling: f32,
    pub cover: f32,
    pub deep_m: f32,
    pub drive: f32,
    pub unreached: u32,
    pub turned: f32,
    pub curve: f32,
    /// A tunnel's ends: how many, and their price, hand-months (in the bill
    /// and in what building costs).
    pub portals: u32,
    pub ends: f32,
    /// The search's sum along the course, hand-months (`finder::Sought::sum`;
    /// for the tests and the measure, never recorded).
    pub sum: f32,
}

/// One link's course: from the point of the link's own cell (`c` of `c * 4 + slot`) to its neighbour's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RailCourse {
    /// The year its line was promoted.
    pub year: i16,
    /// Its points, the two cells' points first and last, `[x, y]` in `courses::UNIT`s,
    /// and the formation's level at each, decimetres above the sea: where a way
    /// was found, the formation as graded, sample by sample (at most 140 m
    /// apart, the course's corners among them); where none was, the two points.
    pub pts: Vec<[u16; 2]>,
    pub levels: Vec<i16>,
    pub q: Quantities,
}

/// A line promoted: what the promoters reckoned to pay for its new cells,
/// in hand-months at the year's wage, and the links laid for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Promoted {
    pub year: i16,
    pub new_cells: usize,
    pub paid: f32,
    pub links: Vec<u32>,
}

/// Everything the railway's courses keep. Empty while the switch is off.
#[derive(Clone, Debug, Default)]
pub struct RailBook {
    /// By cell: its railway point in `UNIT`s, the year it was chosen (0: none
    /// yet), and its formation's level in the search's steps (`RES`).
    pub point: Vec<[u16; 2]>,
    pub pointed: Vec<i16>,
    pub level: Vec<i32>,
    /// By link: its course.
    pub courses: BTreeMap<u32, RailCourse>,
    /// By link: the formation at the grader's samples, `[x, y, level]`
    /// (cells and metres): the railways' earthworks, which a railway rides.
    pub made: BTreeMap<u32, Vec<[f32; 3]>>,
    /// Every line promoted, in order.
    pub lines: Vec<Promoted>,
    new_points: Vec<u32>,
    new_courses: Vec<u32>,
    /// The log of the last year's end (`courses::encode_year`'s layout), and
    /// how many years' ends have written one (a live game's cursor reads it,
    /// as `CourseBook::told`).
    pub log: Vec<u8>,
    pub told: u64,
    /// Links sought, and the levels the search carried (for the measure);
    /// of the links, those whose search began steeper than the ruling grade
    /// (`need_grade`), and those whose search found no way at the grade it
    /// began at and ran again steeper (`finder::Sought::steep`).
    pub sought: usize,
    pub steeper: usize,
    pub again: usize,
    pub states: u64,
    /// The steps the search refused for the least radius
    /// (`finder::Sought::refused`; for the measure, printed with
    /// `ISOSTATE_RAIL_TIMES` and never written to the record).
    pub refused: u64,
    /// The searches run again in a wider corridor (`WIDER`; for the measure,
    /// printed with `ISOSTATE_RAIL_TIMES` and never written to the record).
    pub wider: usize,
    /// Seconds spent laying them (for the measure, printed with
    /// `ISOSTATE_RAIL_TIMES`; never written to the record).
    pub secs: f64,
    /// The route's prices (`ways.rail_route`; empty while off), by link
    /// (`c * 4 + slot`): its length in cells of open line, a town's square at
    /// its multiple; its works, hand-months (its earth, tunnels and viaducts,
    /// with working a grade, rise and fall, a tunnel's ends and the cover term
    /// where `ways.rail_bank_price` is on; infinite where the straight piece
    /// crosses standing water, NaN where not priced); its bridges, hand-months;
    /// and how its ends stood (`HELD_A`, `HELD_B`, `PAST_BANK`, `PRICED`).
    pub route_len: Vec<f32>,
    pub route_works: Vec<f32>,
    pub route_bridge: Vec<f32>,
    pub route_ends: Vec<u8>,
    /// A cell of line's price this year, hand-months (`cell_price`): the
    /// route's unit, the graph made from it each time.
    pub route_lp: f32,
    /// The drawn rivers by the cells their lengths touch (`crossings::river_index`).
    route_rivers: Vec<Vec<(u32, u32)>>,
    /// For the measure (printed with `ISOSTATE_RAIL_TIMES`, never recorded):
    /// links priced the first time, priced again, refused for standing water,
    /// held past the bank, and the seconds it took.
    pub route_priced: usize,
    pub route_again: usize,
    pub route_wet: usize,
    pub route_past: usize,
    pub route_secs: f64,
}

/// `RailBook::route_ends`: the link's first cell's end held at its point's
/// kept level, its other's, priced past the bank between two held ends, and
/// priced at all.
pub const HELD_A: u8 = 1;
pub const HELD_B: u8 = 2;
pub const PAST_BANK: u8 = 4;
pub const PRICED: u8 = 8;

impl RailBook {
    /// Whether the book is kept in this run.
    pub fn kept(&self) -> bool {
        !self.point.is_empty()
    }
}

/// Whether the rule acts in this run: it is on and the roads' courses are
/// kept (their ground is the railway's too).
pub fn active(st: &State, P: &Params) -> bool {
    P.ways.rail_course && courses::active(st, P) && st.wc.kept()
}

/// What a cell of line costs to build, hand-months: its rails, timber and
/// stone (the railway's `Way::materials`) at the island's prices, the
/// people's mean of the towns' (as a turnpike's stone is priced,
/// `courses::ways_year`), with the navvies' wages on top (`Way::wages`), at
/// the island's wage.
fn cell_price(st: &State, C: &Content, P: &Params) -> f32 {
    let way = crate::railways::way(st, C, P);
    let wage = crate::carriage::island_wage(st);
    let wage = if wage > 0.0 && wage.is_finite() { wage } else { 1.0 };
    let mut people = 0.0f64;
    let mut money = 0.0f64;
    for t in 0..st.T_max.min(st.pop.len()).min(st.pbar.rows) {
        if st.town_active.get(t).copied().unwrap_or(false) {
            people += st.pop[t];
            money += st.pop[t] * C.sum_goods(|g| way.materials[g] * st.pbar[(t, g)]);
        }
    }
    let money = if people > 0.0 { money / people } else { 0.0 };
    (money * (1.0 + way.wages) / wage) as f32
}

/// The railway's prices on the builder's way: `lp` a cell of length, the
/// formation `WIDTH_M` wide at grade `g`, and each sample the least of its
/// earth, a tunnel and a viaduct at the price list's (`TUNNEL_HM`,
/// `COVER_HM`, `VIADUCT_HM`).
pub(crate) fn build_step(lp: f32, g: f32) -> BuildStep {
    BuildStep { lp, surface: lp, b: WIDTH_M, g, tunnel: TUNNEL_HM, cover: COVER_HM, viaduct: VIADUCT_HM, rise: 0.0, free: 0.0, deep: f32::INFINITY, end: 0.0 }
}

/// The railway's card for the box `bx` (`finder::Card`): the roads' numbers
/// for what a square is (open, wet, standing water, a town's square at the
/// roads' price), standing water refused and no cart's limit; the builder's
/// way at `lp` a cell of length, the formation `WIDTH_M` wide at a ruling
/// grade of 1 in 100, each sample priced as the least of its earth, a tunnel
/// and a viaduct (`build_step`); and the railways' formations about the box,
/// which it rides.
pub(crate) fn rail_card(st: &State, bx: &LandBox, lp: f32) -> crate::finder::Card {
    let f = FINE as f32;
    let mut card = courses::road_numbers(1);
    card.plain = st.wc.plain;
    card.corridor = Some(CORRIDOR);
    card.build = Some(build_step(lp, crate::railways::RULING as f32));
    let (lo, hi) = ((bx.x0 as f32 / f - courses::ON_WAY, bx.y0 as f32 / f - courses::ON_WAY), ((bx.x1 + 1) as f32 / f + courses::ON_WAY, (bx.y1 + 1) as f32 / f + courses::ON_WAY));
    for samples in st.rc.made.values() {
        for pair in samples.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            if p[0].max(q[0]) >= lo.0 && p[0].min(q[0]) <= hi.0 && p[1].max(q[1]) >= lo.1 && p[1].min(q[1]) <= hi.1 {
                card.made.push([p[0], p[1], p[2], q[0], q[1], q[2]]);
            }
        }
    }
    card
}

/// A town's ground as the railway sees it, square by square: in a town's
/// cell (its own two cells too), the house blocks and parks the squares hold
/// (`squares`), or every square of the cell where the squares are not kept.
fn rail_town(st: &State, bx: &mut LandBox) {
    let w = st.world.W;
    for i in 0..bx.lie.len() {
        let (sx, sy) = ((bx.x0 + (i % bx.nx) as isize) as usize, (bx.y0 + (i / bx.nx) as isize) as usize);
        let c = (sy / FINE) * w + sx / FINE;
        bx.town[i] = st.urban.get(c).copied().unwrap_or(false)
            && (!st.sq.kept() || matches!(st.sq.at(c, (sy % FINE) * FINE + sx % FINE).0, Tenant::Houses(_) | Tenant::Park(_)));
    }
}

/// The box round `a` and `b` priced by the railway's card, the ground known;
/// `flat`, without its heights (enough to price a straight length).
fn priced(st: &mut State, a: (f32, f32), b: (f32, f32), own: [usize; 2], lp: f32, flat: bool) -> Field {
    courses::know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
    let mut bx = if flat { LandBox::flat(st, a, b, own, &st.urban) } else { LandBox::laid(st, a, b, own, &st.urban) };
    rail_town(st, &mut bx);
    let card = rail_card(st, &bx, lp);
    Field::of(bx, card)
}

/// The railway's point in cell c: of the cell's meeting place and the spots
/// `courses::choose_place` tries, those that are dry, off a river's band, not
/// on a town's square and no steeper than a cart takes, the one where the
/// straight lengths to `far` (the points on either side of it on the line)
/// cost the railway least, each cell of distance from the meeting place
/// costing `LEAN` cells of open line. The meeting place where none is fit.
fn choose_point(st: &mut State, c: usize, far: &[(f32, f32)]) -> (f32, f32) {
    let w = st.world.W;
    let meet = courses::meeting(st, c);
    let (cx, cy) = ((c % w) as f32, (c / w) as f32);
    let (mut lo, mut hi) = ((cx, cy), (cx + 1.0, cy + 1.0));
    for o in far {
        (lo, hi) = ((lo.0.min(o.0), lo.1.min(o.1)), (hi.0.max(o.0), hi.1.max(o.1)));
    }
    let fd = priced(st, lo, hi, [usize::MAX; 2], 1.0, true);
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w, h: st.world.H };
    let f = FINE as f32;
    let mut spots = vec![meet];
    for j in 0..TRY {
        for i in 0..TRY {
            let at = |k: usize| INSET + (1.0 - 2.0 * INSET) * k as f32 / (TRY - 1) as f32;
            spots.push((cx + at(i), cy + at(j)));
        }
    }
    let mut best = (f32::INFINITY, meet);
    for &p in &spots {
        let (sx, sy) = (((p.0 * f) as isize).clamp(fd.x0, fd.x1), ((p.1 * f) as isize).clamp(fd.y0, fd.y1));
        let (fx, fy) = (sx as usize, sy as usize);
        let k = (sy - fd.y0) as usize * fd.nx + (sx - fd.x0) as usize;
        let lie = courses::ground_at(&st.wc, w, fx, fy);
        if lie == WATER_SQ || lie == WET || fd.carter.town[k] > 0.0 || courses::square_at(&st.wc, w, fx, fy).0 < DRY_M {
            continue;
        }
        let d = 0.5 / f;
        let grade = m::hypotf(crossings::metres_at(&land, p.0 + d, p.1) - crossings::metres_at(&land, p.0 - d, p.1), crossings::metres_at(&land, p.0, p.1 + d) - crossings::metres_at(&land, p.0, p.1 - d)) / 125.0;
        if grade > CART_LIMIT {
            continue;
        }
        let ways: f32 = far.iter().map(|&o| fd.length_price(p, o).unwrap_or(f32::INFINITY)).sum();
        let cost = ways + LEAN * m::hypotf(p.0 - meet.0, p.1 - meet.1);
        if cost < best.0 {
            best = (cost, p);
        }
    }
    best.1
}

/// The points of a line's cells that have none, in the line's order, each
/// facing the points (or meeting places) on either side of it.
fn place_points(st: &mut State, path: &[usize], year: i16) {
    for i in 0..path.len() {
        let c = path[i];
        if st.rc.pointed[c] != 0 {
            continue;
        }
        let far: Vec<(f32, f32)> = [i.checked_sub(1), Some(i + 1).filter(|&j| j < path.len())]
            .into_iter()
            .flatten()
            .map(|j| if st.rc.pointed[path[j]] != 0 { CourseBook::at(st.rc.point[path[j]]) } else { courses::meeting(st, path[j]) })
            .collect();
        let p = choose_point(st, c, &far);
        st.rc.point[c] = courses::quant(p);
        st.rc.pointed[c] = year;
        st.rc.level[c] = i32::MIN;
        st.rc.new_points.push(c as u32);
    }
}

/// The levels of the new points of a line (`level` of `i32::MIN`), in the
/// search's steps: those that move least earth at the points themselves
/// (`BuildStep::earth` on a sample a metre long: the least of its earth, a
/// tunnel and a viaduct) while no two points on the line lie further apart in
/// level than the bank (1 in 37.7) climbs over the straight line between
/// them, the points kept before held at their levels. Where two kept points
/// lie further apart than that, the step between them is left free.
fn point_levels(st: &mut State, P: &Params, path: &[usize], year: i64, lp: f32) {
    if P.ways.rail_bank_price {
        return point_levels_priced(st, P, path, year, lp);
    }
    let n = path.len();
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    let at: Vec<(f32, f32)> = path.iter().map(|&c| CourseBook::at(st.rc.point[c])).collect();
    let ground: Vec<f32> = at.iter().map(|p| crossings::metres_at(&land, p.0, p.1)).collect();
    let pin: Vec<Option<i32>> = path.iter().map(|&c| (st.rc.level[c] != i32::MIN).then_some(st.rc.level[c])).collect();
    if pin.iter().all(|p| p.is_some()) {
        return;
    }
    let kof = |z: f32| (z / RES).round() as i32;
    let lo = (0..n).map(|i| pin[i].unwrap_or(kof(ground[i].max(0.0)))).min().unwrap();
    let hi = (0..n).map(|i| pin[i].unwrap_or(kof(ground[i]))).max().unwrap();
    let width = (hi - lo + 1) as usize;
    let bs = build_step(0.0, 0.0);
    let own = |i: usize, k: i32| match pin[i] {
        Some(p) if p != k => f32::INFINITY,
        Some(_) => 0.0,
        None => bs.earth(ground[i] - k as f32 * RES, 1.0),
    };
    let grades = [crate::railways::BANK as f32, f32::INFINITY];
    // a row of least costs by level at each point, and the level at the one before each came from
    let mut row: Vec<f32> = (0..width).map(|j| own(0, lo + j as i32)).collect();
    let mut from: Vec<Vec<i32>> = Vec::with_capacity(n);
    for i in 1..n {
        let dist = m::hypotf(at[i].0 - at[i - 1].0, at[i].1 - at[i - 1].1) * CELL_M;
        // within the bank; where two kept points lie further apart than it climbs, free
        let (mut next, mut arg) = (Vec::new(), Vec::new());
        for &g in &grades {
            let r = if g.is_finite() { crate::finder::straight_reach(g, dist / CELL_M) } else { width as i32 };
            (next, arg) = window(&row, r);
            if next.iter().enumerate().any(|(j, &c)| (c + own(i, lo + j as i32)).is_finite()) {
                break;
            }
        }
        for (j, c) in next.iter_mut().enumerate() {
            *c += own(i, lo + j as i32);
        }
        row = next;
        from.push(arg.iter().map(|&a| lo + a).collect());
    }
    let mut j = (0..width).fold(0, |b, j| if row[j] < row[b] { j } else { b });
    let mut k = lo + j as i32;
    for i in (0..n).rev() {
        if pin[i].is_none() {
            st.rc.level[path[i]] = k;
        }
        if i > 0 {
            k = from[i - 1][j];
            j = (k - lo) as usize;
        }
    }
}

/// The levels of the new points of a line under `ways.rail_bank_price`: graded
/// by the builder's sum along the straight pieces between the line's points
/// (`finder::level_line`), each link held at the grade of the ladder that
/// costs it least with its ruling price in the sum (`ruling_price`), its rise
/// and fall and the cover term in the sum too (`Bank::price`); the points kept
/// before held, past the bank only between two of them.
fn point_levels_priced(st: &mut State, P: &Params, path: &[usize], year: i64, lp: f32) {
    let n = path.len();
    let at: Vec<(f32, f32)> = path.iter().map(|&c| CourseBook::at(st.rc.point[c])).collect();
    let pins: Vec<Option<i32>> = path.iter().map(|&c| (st.rc.level[c] != i32::MIN).then_some(st.rc.level[c])).collect();
    if n < 2 || pins.iter().all(|p| p.is_some()) {
        if n == 1 && pins[0].is_none() {
            // a line of one cell: its point at its ground
            let lf = st.world.landform.as_deref().expect("the new land");
            let land = OnLand { lf, w: st.world.W, h: st.world.H };
            st.rc.level[path[0]] = (crossings::metres_at(&land, at[0].0, at[0].1).max(0.0) / RES).round() as i32;
        }
        return;
    }
    let w = st.world.W;
    let (mut fds, mut rul) = (Vec::with_capacity(n - 1), Vec::with_capacity(n - 1));
    for i in 0..n - 1 {
        let (c, m) = (path[i], path[i + 1]);
        let mut fd = priced(st, at[i], at[i + 1], [c, m], lp, false);
        let bank = match crate::traffic::link(w, c, m) {
            Some((owner, slot)) => Bank::of(st, P, owner * 4 + slot, year),
            None => Bank { working: 0.0, ..Bank::of(st, P, usize::MAX, year) },
        };
        bank.price(&mut fd, at[i], at[i + 1]);
        rul.push((bank.working, m::hypotf(at[i + 1].0 - at[i].0, at[i + 1].1 - at[i].1) * CELL_M));
        fds.push(fd);
    }
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w, h: st.world.H };
    let ks = crate::finder::level_line(&fds, &land, &at, &pins, &ladder(crate::railways::RULING as f32), &|i, g| ruling_price(rul[i].0, g, rul[i].1));
    for i in 0..n {
        if pins[i].is_none() {
            st.rc.level[path[i]] = ks[i];
        }
    }
}

/// The grade a link's search begins at: the least at which the straight line
/// between its two points, at their kept levels, climbs from one to the
/// other (`Field::straight_grade`, from the ruling grade up by 5 per cent at
/// a time), and the bank where that is steeper than the bank but the bank
/// climbs it. So the search keeps to the ruling grade where the points allow
/// it, and runs once: it does not first try the ruling grade where the
/// straight line cannot climb at it. Past the bank only where two points kept
/// by earlier lines lie further apart than the bank climbs.
///
/// Under `ways.rail_bank_price` (`bank`), from that grade up by 5 per cent at
/// a time to the bank (`ladder`), the grade at which the straight piece pinned
/// at the two points' levels (`Field::pinned`) and the link's ruling price
/// (`ruling_price`) cost least (`finder::ladder_grade`); past the bank as without it.
fn need_grade(st: &State, fd: &Field, a: (f32, f32), ka: i32, b: (f32, f32), kb: i32, bank: Option<&Bank>) -> f32 {
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    let (ruling, bank_g) = (crate::railways::RULING as f32, crate::railways::BANK as f32);
    let g = fd.straight_grade(&land, a, ka, b, kb, ruling);
    let g = if g > bank_g { fd.straight_grade(&land, a, ka, b, kb, bank_g) } else { g };
    let Some(bk) = bank.filter(|_| g <= bank_g) else { return g };
    let len = m::hypotf(b.0 - a.0, b.1 - a.1) * CELL_M;
    crate::finder::ladder_grade(fd, &land, a, ka, b, kb, &ladder(g), &|x| ruling_price(bk.working, x, len)).map_or(g, |x| x.0)
}

/// For each index of `src`, the least of `src` within `r` of it and its index (the lowest of equals).
fn window(src: &[f32], r: i32) -> (Vec<f32>, Vec<i32>) {
    let n = src.len() as i32;
    let (mut out, mut arg) = (Vec::with_capacity(src.len()), Vec::with_capacity(src.len()));
    let mut q: std::collections::VecDeque<(f32, i32)> = std::collections::VecDeque::new();
    let mut fed = 0;
    for k in 0..n {
        while fed < n && fed <= k + r {
            let c = src[fed as usize];
            while q.back().is_some_and(|b| b.0 > c) {
                q.pop_back();
            }
            q.push_back((c, fed));
            fed += 1;
        }
        while q.front().is_some_and(|f| f.1 < k - r) {
            q.pop_front();
        }
        let &(c, j) = q.front().expect("the window holds its own index");
        out.push(c);
        arg.push(j);
    }
    (out, arg)
}

/// The course of link `l` (`c * 4 + slot`) between its two cells' points,
/// which must be placed and levelled, found in `year` and kept (turning no
/// more sharply than `radius`, metres, where given), its formation
/// kept for the railways that follow, and its quantities read from it.
fn lay_link(st: &mut State, l: usize, year: i16, lp: f32, radius: Option<f32>, bank: Option<Bank>, round_water: bool) {
    let (w, h) = (st.world.W, st.world.H);
    let (c, m) = (l / 4, crate::traffic::other_end(w, h, l / 4, l % 4).expect("a link on the map"));
    let (a, b) = (CourseBook::at(st.rc.point[c]), CourseBook::at(st.rc.point[m]));
    let (ka, kb) = (st.rc.level[c], st.rc.level[m]);
    let t0 = std::time::Instant::now();
    let mut fd = priced(st, a, b, [c, m], lp, false);
    fd.ends = Some([ka, kb]);
    fd.card.radius = radius;
    fd.card.round_water = round_water;
    if let Some(bk) = &bank {
        bk.price(&mut fd, a, b);
    }
    let g = need_grade(st, &fd, a, ka, b, kb, bank.as_ref());
    if let (Some(bk), Some(_)) = (&bank, std::env::var_os("ISOSTATE_RAIL_LADDER")) {
        // the trade, for the measure: the straight piece pinned at the ruling grade and at the
        // grade chosen, and the ruling price at each
        let lf = st.world.landform.as_deref().expect("the new land");
        let land = OnLand { lf, w: st.world.W, h: st.world.H };
        let range = fd.levels();
        let range = (range.0.min(ka).min(kb), range.1.max(ka).max(kb));
        let ruling = crate::railways::RULING as f32;
        let len = m::hypotf(b.0 - a.0, b.1 - a.1) * CELL_M;
        let (at_r, at_g) = (fd.pinned(&land, a, ka, b, kb, ruling, range, f32::INFINITY), fd.pinned(&land, a, ka, b, kb, g, range, f32::INFINITY));
        eprintln!("rail_ladder {l} {year} working {:.4} g {g:.5} pinned_ruling {at_r:.1} pinned_g {at_g:.1} price_g {:.2}", bk.working, ruling_price(bk.working, g, len));
    }
    if let Some(bs) = fd.card.build.as_mut() {
        bs.g = g;
    }
    // (where standing water parts the two points within the corridor, no search is run)
    let parted = !fd.reachable(a, b);
    let (mut got, mut fd) = if !parted { seek(st, fd, a, b, None) } else { (crate::finder::Sought::default(), fd) };
    if radius.is_some() {
        // with a least radius, a link the search lays straight or not at all is sought again
        // in a wider corridor (`WIDER`), where a curve that the radius allows may fit
        for &wide in &WIDER {
            if got.found && !got.mid.is_empty() {
                break;
            }
            fd.card.flank = Some(wide);
            if let Some(bk) = &bank {
                // (the cover term's corridor widened with it)
                bk.price(&mut fd, a, b);
            }
            let (more, back) = if fd.reachable(a, b) { seek(st, fd, a, b, None) } else { (crate::finder::Sought::default(), fd) };
            fd = back;
            st.rc.wider += 1;
            let (states, refused) = (got.states + more.states, got.refused + more.refused);
            if more.found && (!more.mid.is_empty() || !got.found) {
                got = more;
            }
            (got.states, got.refused) = (states, refused);
        }
    }
    st.rc.sought += 1;
    st.rc.steeper += (g > crate::railways::RULING as f32) as usize;
    st.rc.again += got.steep as usize;
    st.rc.states += got.states;
    st.rc.refused += got.refused;
    st.rc.secs += t0.elapsed().as_secs_f64();
    if std::env::var_os("ISOSTATE_RAIL_LINKS").is_some() {
        eprintln!("rail_link {l} {:.4} s {} states g {:.4} steep {} found {} parted {} dk {} dist {:.3} sq {} a {:.3},{:.3} b {:.3},{:.3}", t0.elapsed().as_secs_f64(), got.states, got.g, got.steep, got.found, parted, kb - ka, m::hypotf(b.0 - a.0, b.1 - a.1), fd.nx * fd.ny, a.0, a.1, b.0, b.1);
    }
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w, h };
    let mut pts = vec![a];
    pts.extend(got.mid.iter().copied());
    pts.push(b);
    let pins = (got.ks.len() == pts.len()).then_some(&got.ks[..]);
    let graded = if got.found { grade(&fd, &land, &pts, got.g, pins) } else { None };
    let z = |k: i32| (k as f32 * RES * 10.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
    let course = match graded {
        Some(g) => {
            let mut q = quantities(st, &g, got.g);
            q.sum = got.sum;
            if let Some(bk) = &bank {
                bank_quantities(&mut q, &g, bk);
                if std::env::var_os("ISOSTATE_RAIL_TIMES").is_some() {
                    eprintln!("rail_price {l} {year} working {:.4} held {:.5} steepest {:.5} length {:.0} ruling {:.2} beyond {:.1} rise {:.2} cover {:.2} deep_m {:.0} drive {:.2} unreached {} turned {:.1} curve {:.2} portals {} ends {:.1} bill {:.1} build {:.1}", bk.working, q.held, q.steepest, q.length, q.ruling, q.beyond, q.rise, q.cover, q.deep_m, q.drive, q.unreached, q.turned, q.curve, q.portals, q.ends, q.bill, q.build);
                }
            }
            // the formation sample by sample (its corners among them), so that the course is
            // drawn as it was graded and not straight between its corners (roads stage 5c)
            let mut pts: Vec<[u16; 2]> = g.samples.iter().map(|s| courses::quant((s[0], s[1]))).collect();
            let mut levels: Vec<i16> = g.samples.iter().map(|s| (s[2] * 10.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16).collect();
            // (two points that round to one are kept once, with the first's level, but the
            // last point, the neighbour's, is always kept with its own)
            let mut keep = vec![true; pts.len()];
            for i in 1..pts.len() {
                keep[i] = pts[i] != pts[i - 1];
            }
            let last = pts.len() - 1;
            if !keep[last] {
                keep[last] = true;
                if let Some(j) = (1..last).rev().find(|&j| keep[j]) {
                    keep[j] = false;
                }
            }
            let mut i = 0;
            pts.retain(|_| (keep[i], i += 1).0);
            let mut i = 0;
            levels.retain(|_| (keep[i], i += 1).0);
            st.rc.made.insert(l as u32, g.samples);
            RailCourse { year, pts, levels, q }
        }
        None => RailCourse { year, pts: vec![st.rc.point[c], st.rc.point[m]], levels: vec![z(ka), z(kb)], q: Quantities { held: got.g, ..Quantities::default() } },
    };
    st.rc.courses.insert(l as u32, course);
    st.rc.new_courses.push(l as u32);
}

/// A course's quantities, read from its formation (`Graded`): the search
/// held grade `g`, and each sample is classed by the cheapest of its earth, a
/// tunnel and a viaduct (`BuildStep::class`).
fn quantities(st: &State, gr: &crate::finder::Graded, g: f32) -> Quantities {
    let bs = build_step(0.0, g);
    let w = st.world.W;
    let (fw, fh) = (w * FINE, st.world.H * FINE);
    let f = FINE as f32;
    let s = &gr.samples;
    let n = s.len();
    let gap = |i: usize| m::hypotf(s[i + 1][0] - s[i][0], s[i + 1][1] - s[i][1]) * CELL_M;
    let mut q = Quantities { bill: gr.bill, build: gr.build, found: true, held: g, ..Quantities::default() };
    let mut along = vec![0.0f32; n];
    for i in 0..n.saturating_sub(1) {
        let (len, dz) = (gap(i), s[i + 1][2] - s[i][2]);
        along[i + 1] = along[i] + len;
        q.length += len;
        if dz > 0.0 { q.climbed += dz } else { q.fallen -= dz }
        if len > 0.0 {
            q.steepest = q.steepest.max(dz.abs() / len);
        }
    }
    // each sample's kind and its depth (a cutting's or a tunnel's) or height
    let mut kinds: Vec<Option<(u8, f32)>> = Vec::with_capacity(n);
    for i in 0..n {
        let wgt = 0.5 * (if i > 0 { gap(i - 1) } else { 0.0 } + if i + 1 < n { gap(i) } else { 0.0 });
        let d = gr.ground[i] - s[i][2];
        let (sx, sy) = (((s[i][0] * f) as usize).min(fw - 1), ((s[i][1] * f) as usize).min(fh - 1));
        let river = courses::square_at(&st.wc, w, sx, sy).1;
        // (a tunnel or a viaduct where it is cheaper than the earth, `BuildStep::class`; over
        // standing water the formation is the ferry's or the bridge's, never a tunnel)
        let leave = if gr.water[i] { Leave::Earth } else { bs.class(d) };
        if !gr.water[i] && leave == Leave::Earth {
            let e = wgt * (WIDTH_M * d.abs() + SIDE * d * d);
            if d > 0.0 { q.cut += e } else { q.banked += e }
        }
        kinds.push(if leave == Leave::Tunnel {
            Some((TUNNEL, d))
        } else if leave == Leave::Viaduct {
            Some((VIADUCT, -d))
        } else if gr.water[i] || river {
            Some((BRIDGE, (-d).max(0.0)))
        } else if d > LISTED_M {
            Some((CUTTING, d))
        } else if -d > LISTED_M {
            Some((BANK, -d))
        } else {
            None
        });
    }
    // runs of one kind, each a structure from the middle of its first gap to the middle of its last
    let mid = |i: usize| if i == 0 { 0.0 } else { 0.5 * (along[i - 1] + along[i]) };
    let end = |i: usize| if i + 1 >= n { along[n - 1] } else { 0.5 * (along[i] + along[i + 1]) };
    let mut i = 0;
    while i < n {
        let Some((kind, _)) = kinds[i] else {
            i += 1;
            continue;
        };
        let mut j = i;
        let mut most = 0.0f32;
        while j < n && kinds[j].is_some_and(|x| x.0 == kind) {
            most = most.max(kinds[j].unwrap().1);
            j += 1;
        }
        q.structures.push(Structure { kind, from: mid(i), length: end(j - 1) - mid(i), height: most });
        i = j;
    }
    q
}

/// The quantities of working a grade (`ways.rail_bank_price`): the bill
/// gains the ruling price at the course's steepest grade as graded (the
/// grader's bill holds rise and fall and the cover term already, and what
/// building costs the cover term).
fn bank_quantities(q: &mut Quantities, gr: &crate::finder::Graded, bk: &Bank) {
    q.beyond = gr.beyond;
    q.rise = gr.rise;
    q.cover = gr.cover;
    q.deep_m = gr.deep_m;
    q.drive = gr.drive;
    q.unreached = gr.unreached;
    q.portals = gr.portals;
    q.ends = gr.ends;
    q.ruling = ruling_price(bk.working, q.steepest.max(crate::railways::RULING as f32), q.length);
    q.bill += q.ruling;
    // the degrees the course turns, its samples' corners summed
    let s = &gr.samples;
    let mut last: Option<(f32, f32)> = None;
    for i in 1..s.len() {
        let d = (s[i][0] - s[i - 1][0], s[i][1] - s[i - 1][1]);
        if m::hypotf(d.0, d.1) * CELL_M < 1.0 {
            continue;
        }
        if let Some(p) = last {
            q.turned += m::atan2f(p.0 * d.1 - p.1 * d.0, p.0 * d.0 + p.1 * d.1).abs().to_degrees();
        }
        last = Some(d);
    }
    q.curve = bk.working * C_KM * q.turned;
}

/// A railway line just promoted (`ways::promote`, the last of `st.projects`):
/// its cells given points and levels where they have none, and a course laid
/// for each link of its route that has none. Returns at once while off.
pub fn promoted(st: &mut State, C: &Content, P: &Params, way: u8, year: i64) {
    if way != crate::ways::RAILWAY || !active(st, P) {
        return;
    }
    let Some(pr) = st.projects.last() else { return };
    let (path, new_cells, cost) = (pr.cells.clone(), pr.new.len(), pr.cost);
    let N = st.N;
    if !st.rc.kept() {
        // (the route's prices, where kept already, stay)
        (st.rc.point, st.rc.pointed, st.rc.level) = (vec![[0, 0]; N], vec![0; N], vec![i32::MIN; N]);
    }
    let y16 = year.clamp(i16::MIN as i64, i16::MAX as i64) as i16;
    let lp = cell_price(st, C, P);
    let wage = crate::carriage::island_wage(st);
    let wage = if wage > 0.0 && wage.is_finite() { wage } else { 1.0 };
    let fresh: Vec<usize> = path.iter().copied().filter(|&c| st.rc.pointed[c] == 0).collect();
    place_points(st, &path, y16);
    point_levels(st, P, &path, year, lp);
    let check = std::env::var_os("ISOSTATE_RAIL_ROUTE").is_some();
    let mut links = Vec::new();
    for pair in path.windows(2) {
        let Some((owner, slot)) = crate::traffic::link(st.world.W, pair[0], pair[1]) else { continue };
        let l = owner * 4 + slot;
        if st.rc.courses.contains_key(&(l as u32)) {
            continue;
        }
        let bank = P.ways.rail_bank_price.then(|| Bank::of(st, P, l, year));
        lay_link(st, l, y16, lp, P.ways.rail_radius.then_some(RADIUS_M), bank, P.ways.rail_round_water);
        if check {
            route_check(st, P, l, year, lp);
        }
        links.push(l as u32);
    }
    if check {
        // the line: its cells, how many new, its course's metres along all its links and the
        // straight metres between its two end points
        let at = |c: usize| CourseBook::at(st.rc.point[c]);
        let course: f32 = path.windows(2).filter_map(|p| crate::traffic::link(st.world.W, p[0], p[1])).filter_map(|(o, k)| st.rc.courses.get(&((o * 4 + k) as u32))).map(|c| c.q.length).sum();
        let (a, b) = (at(path[0]), at(path[path.len() - 1]));
        let serves = st.projects.last().map_or(0, |pr| pr.serves);
        eprintln!("rail_route_line {year} serves {serves} cells {} new {new_cells} course_m {course:.0} straight_m {:.0}", path.len(), m::hypotf(b.0 - a.0, b.1 - a.1) * CELL_M);
    }
    st.rc.lines.push(Promoted { year: y16, new_cells, paid: (cost / wage) as f32, links });
    // the route: the links of the cells that got their points and levels priced again
    if route_on(st, P) && !st.rc.route_works.is_empty() {
        reprice(st, C, P, &fresh, year);
    }
}

/// Whether the route reads the course's card in this run (`ways.rail_route`,
/// acting only where the course is laid).
pub fn route_on(st: &State, P: &Params) -> bool {
    P.ways.rail_route && active(st, P)
}

/// The railway's route's prices (`ways.rail_route`), as the promoters reckon
/// with them in `year` (`ways::promote`, before its graphs are made): the
/// year's price of a cell of line, the route's unit; and the first time,
/// every link between two land cells priced (`price_link`). Nothing while off.
pub fn route_prices(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !route_on(st, P) {
        return;
    }
    let lp = cell_price(st, C, P);
    st.rc.route_lp = if lp > 0.0 && lp.is_finite() { lp } else { 1.0 };
    if !st.rc.route_works.is_empty() {
        return;
    }
    let (w, h, N) = (st.world.W, st.world.H, st.N);
    let t0 = std::time::Instant::now();
    st.rc.route_len = vec![0.0; N * 4];
    st.rc.route_works = vec![f32::NAN; N * 4];
    st.rc.route_bridge = vec![0.0; N * 4];
    st.rc.route_ends = vec![0; N * 4];
    {
        let lf = st.world.landform.as_deref().expect("the new land");
        st.rc.route_rivers = crossings::river_index(&OnLand { lf, w, h });
    }
    let lp = st.rc.route_lp;
    for c in 0..N {
        for k in 0..4 {
            if let Some(m) = crate::traffic::other_end(w, h, c, k) {
                if st.world.land[c] && st.world.land[m] {
                    price_link(st, P, c * 4 + k, year, lp);
                    st.rc.route_priced += 1;
                }
            }
        }
    }
    st.rc.route_secs += t0.elapsed().as_secs_f64();
}

/// The links of `cells` priced again, in `year` (each cell just got its point and level).
fn reprice(st: &mut State, C: &Content, P: &Params, cells: &[usize], year: i64) {
    let t0 = std::time::Instant::now();
    let lp = cell_price(st, C, P);
    let lp = if lp > 0.0 && lp.is_finite() { lp } else { 1.0 };
    let (w, h) = (st.world.W, st.world.H);
    let mut links: Vec<usize> = Vec::new();
    for &c in cells {
        for k in 0..8 {
            let Some(m) = crate::transport::neighbour(h, w, c, k) else { continue };
            if let Some((o, s)) = crate::traffic::link(w, c, m) {
                if st.world.land[c] && st.world.land[m] {
                    links.push(o * 4 + s);
                }
            }
        }
    }
    links.sort_unstable();
    links.dedup();
    for l in links {
        price_link(st, P, l, year, lp);
        st.rc.route_again += 1;
    }
    st.rc.route_secs += t0.elapsed().as_secs_f64();
}

/// A cell's place for the route: its railway point and the level it keeps
/// (`point_levels`) where it has one, its meeting place and no level where not.
fn route_end(st: &State, c: usize) -> ((f32, f32), Option<i32>) {
    if st.rc.pointed.get(c).is_some_and(|&y| y != 0) {
        let k = st.rc.level[c];
        (CourseBook::at(st.rc.point[c]), (k != i32::MIN).then_some(k))
    } else {
        (courses::meeting(st, c), None)
    }
}

/// The straight piece of link `l` as the route reads it: each sample's spot
/// and ground (`crossings::metres_at`, no box), its gap in metres, whether a
/// sample other than at the two places' own squares lies on standing water
/// (the course's card refuses it: the sea, a lake, or ground at or under the
/// sea, read at the square's middle as the roads' ground is), and each gap's
/// length in cells of open line, a town's built square at its multiple (the
/// railway's town ground, `rail_town`, at the card's price, `courses::TOWN`).
fn route_piece(st: &State, a: (f32, f32), b: (f32, f32)) -> (Vec<f32>, f32, bool, f32) {
    let (w, h) = (st.world.W, st.world.H);
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w, h };
    let f = FINE as f32;
    let (fw, fh) = ((w * FINE) as isize, (h * FINE) as isize);
    let (spots, gap) = crate::finder::piece_spots(a, b);
    let sq = |p: (f32, f32)| (((p.0 * f).floor() as isize).clamp(0, fw - 1) as usize, ((p.1 * f).floor() as isize).clamp(0, fh - 1) as usize);
    let (sa, sb) = (sq(a), sq(b));
    let numbers = courses::road_numbers(1);
    let mut ground = Vec::with_capacity(spots.len());
    let mut town = Vec::with_capacity(spots.len());
    let mut wet = false;
    for (i, &p) in spots.iter().enumerate() {
        ground.push(crossings::metres_at(&land, p.0, p.1));
        let (sx, sy) = sq(p);
        let c = (sy / FINE) * w + sx / FINE;
        town.push(st.urban.get(c).copied().unwrap_or(false) && (!st.sq.kept() || matches!(st.sq.at(c, (sy % FINE) * FINE + sx % FINE).0, Tenant::Houses(_) | Tenant::Park(_))));
        if i > 0 && i + 1 < spots.len() && (sx, sy) != sa && (sx, sy) != sb {
            let (mx, my) = ((sx as f32 + 0.5) / f, (sy as f32 + 0.5) / f);
            let n = crossings::node_at(&land, mx, my);
            let m = crossings::metres_at(&land, mx, my);
            wet |= m <= 0.0 || (st.wc.nodes_sea && lf.height[n] <= 0.0) || land.lake(n) > 0;
        }
    }
    let cells = gap / CELL_M;
    let len: f32 = (1..spots.len()).map(|i| cells * (1.0 + 0.5 * (town[i - 1] as u8 as f32 + town[i] as u8 as f32) * numbers.town / numbers.open)).sum();
    (ground, gap, wet, len)
}

/// Prices link `l` for the route in `year`, the year's cell of line at `lp`
/// hand-months (`RailBook::route_len`, `route_works`, `route_bridge`,
/// `route_ends`): the straight piece between its two cells' places
/// (`route_end`), graded with no box (`finder::grade_ends`) on the course's
/// card (`build_step`) at the bank, or, where `ways.rail_bank_price` is on,
/// at the grade of the ladder that costs it least with the link's ruling
/// price, rise and fall, a tunnel's ends and the cover term in the sum (its
/// heading's ground read along the line itself, `finder::Deep::on_line`),
/// each at the year's prices for the link's weight last year; an end with a
/// kept level stands at it, the other is free; and each river it crosses
/// (`crossings::river_metres`) at `BRIDGE_HM` a metre. Standing water on it
/// is refused, as the card refuses it.
fn price_link(st: &mut State, P: &Params, l: usize, year: i64, lp: f32) {
    let (w, h) = (st.world.W, st.world.H);
    let (c, m) = (l / 4, crate::traffic::other_end(w, h, l / 4, l % 4).expect("a link on the map"));
    let ((a, ka), (b, kb)) = (route_end(st, c), route_end(st, m));
    let (ground, gap, wet, len) = route_piece(st, a, b);
    st.rc.route_len[l] = len;
    let mut ends = PRICED | if ka.is_some() { HELD_A } else { 0 } | if kb.is_some() { HELD_B } else { 0 };
    let bridge = {
        let lf = st.world.landform.as_deref().expect("the new land");
        crossings::river_metres(&OnLand { lf, w, h }, &st.rc.route_rivers, a, b) * BRIDGE_HM
    };
    st.rc.route_bridge[l] = bridge;
    if wet {
        st.rc.route_works[l] = f32::INFINITY;
        st.rc.route_ends[l] = ends;
        st.rc.route_wet += 1;
        return;
    }
    let bank = crate::railways::BANK as f32;
    let mut bs = build_step(lp, bank);
    let gaps = vec![gap; ground.len() - 1];
    let len_m = m::hypotf(b.0 - a.0, b.1 - a.1) * CELL_M;
    let (deep, ladder, working) = if P.ways.rail_bank_price {
        let bk = Bank::of(st, P, l, year);
        (bs.rise, bs.free, bs.deep, bs.end) = (bk.working * F_KM, FREE, bk.deep, END_HM);
        // (the cover term's ground where any sample could lie deeper than the year's deepest shaft)
        let lo = ground.iter().fold(f32::INFINITY, |m, &z| m.min(z)).max(0.0).min(ka.map_or(f32::INFINITY, |k| k as f32 * RES)).min(kb.map_or(f32::INFINITY, |k| k as f32 * RES));
        let hi = ground.iter().fold(f32::NEG_INFINITY, |m, &z| m.max(z));
        let deep = (hi - lo > bk.deep).then(|| crate::finder::Deep::on_line(&ground, gap, bk.pace, bk.hurdle));
        (deep, ladder(crate::railways::RULING as f32), bk.working)
    } else {
        (None, vec![bank], 0.0)
    };
    let ruling = |g: f32| ruling_price(working, g, len_m);
    let got = crate::finder::grade_ends(&ground, &gaps, deep.as_ref(), bs, [ka, kb], &ladder, &ruling)
        // (two held ends no level joins: free, so that no link is refused for its grade)
        .or_else(|| crate::finder::grade_ends(&ground, &gaps, deep.as_ref(), bs, [None, None], &ladder, &ruling));
    match got {
        Some((works, _, past)) => {
            st.rc.route_works[l] = works;
            if past {
                ends |= PAST_BANK;
                st.rc.route_past += 1;
            }
        }
        None => st.rc.route_works[l] = f32::INFINITY,
    }
    st.rc.route_ends[l] = ends;
}

/// The railway's route graph where `ways.rail_route` acts (`ways::Net::new`),
/// in cells of open line at this year's price of a cell (`RailBook::route_lp`):
/// a link with a kept course costs its length; any other its length and its
/// works and bridges over that price; one over standing water, or off the
/// land, `ways::REFUSED`. In place of `ways::build_graph`'s cells.
pub fn route_graph(st: &State) -> crate::transport::Graph {
    let (H, W, N) = (st.world.H, st.world.W, st.N);
    let lp = st.rc.route_lp;
    let mut wt = vec![f32::INFINITY as f64; N * 8];
    for a in 0..N {
        for k in 0..8 {
            let Some(n) = crate::transport::neighbour(H, W, a, k) else { continue };
            let cost = if !(st.world.land[a] && st.world.land[n]) {
                crate::ways::REFUSED
            } else {
                let (o, s) = crate::traffic::link(W, a, n).expect("neighbours");
                let l = o * 4 + s;
                let len = st.rc.route_len[l] as f64;
                let works = st.rc.route_works[l] + st.rc.route_bridge[l];
                if st.rc.courses.contains_key(&(l as u32)) {
                    len
                } else if works.is_finite() {
                    len + (works / lp) as f64
                } else {
                    crate::ways::REFUSED
                }
            };
            wt[a * 8 + k] = cost.max(1e-3);
        }
    }
    crate::transport::Graph::new(N, W, H, wt, vec![false; N * 8])
}

/// The per-link check (`ways.rail_route`, printed with `ISOSTATE_RAIL_ROUTE`,
/// never recorded): link `l` just laid in `year`, its price as the route
/// guessed it (its length at the year's price of a cell `lp`, its works, its
/// bridges apart) against its course's bill; where its ends were free or held;
/// and its middle. With the switch off, only whether the straight piece
/// between its points crosses standing water and whether its course was found.
fn route_check(st: &State, P: &Params, l: usize, year: i64, lp: f32) {
    let (w, h) = (st.world.W, st.world.H);
    let m = crate::traffic::other_end(w, h, l / 4, l % 4).expect("a link on the map");
    let (a, b) = (CourseBook::at(st.rc.point[l / 4]), CourseBook::at(st.rc.point[m]));
    let Some(course) = st.rc.courses.get(&(l as u32)) else { return };
    let (x, y) = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
    if !route_on(st, P) || st.rc.route_works.is_empty() {
        let (_, _, wet, _) = route_piece(st, a, b);
        eprintln!("rail_route_wet {l} {year} wet {} found {} at {x:.2} {y:.2}", wet as u8, course.q.found as u8);
        return;
    }
    let e = st.rc.route_ends[l];
    eprintln!(
        "rail_route_check {l} {year} len_hm {:.1} works {:.1} bridge {:.1} bill {:.1} found {} held {}{} past {} at {x:.2} {y:.2}",
        st.rc.route_len[l] * lp,
        st.rc.route_works[l],
        st.rc.route_bridge[l],
        course.q.bill,
        course.q.found as u8,
        (e & HELD_A != 0) as u8,
        (e & HELD_B != 0) as u8,
        (e & PAST_BANK != 0) as u8
    );
}

/// The year's end: the log of the points chosen and the courses laid since the last.
pub fn close_year(st: &mut State, P: &Params, year: i64) {
    if !P.ways.rail_course || !st.rc.kept() {
        return;
    }
    let b = &mut st.rc;
    b.new_points.sort_unstable();
    b.new_points.dedup();
    let places: Vec<(u32, [u16; 2], i16)> = b.new_points.iter().map(|&c| (c, b.point[c as usize], b.pointed[c as usize])).collect();
    b.new_courses.sort_unstable();
    let links: Vec<(u32, bool, Option<Course>)> =
        b.new_courses.iter().map(|&l| (l, true, b.courses.get(&l).map(|c| Course { year: c.year, kind: 0, pts: c.pts.clone(), levels: c.levels.clone() }))).collect();
    b.log = courses::encode(&places, &links);
    b.new_points.clear();
    b.new_courses.clear();
    b.told += 1;
    if std::env::var_os("ISOSTATE_RAIL_TIMES").is_some() {
        eprintln!("rail_course {year}: {} links sought ({} begun steeper than the ruling grade, {} sought again steeper), {} levels carried, steps refused for the radius {}, sought again wider {}, {:.2} s", b.sought, b.steeper, b.again, b.states, b.refused, b.wider, b.secs);
        if P.ways.rail_route {
            eprintln!("rail_route {year}: {} links priced, {} again, {} over standing water, {} held past the bank, a cell of line {:.2} hand-months, {:.2} s", b.route_priced, b.route_again, b.route_wet, b.route_past, b.route_lp, b.route_secs);
        }
    }
}

/// Everything the book holds, as one year's log from nothing: every point
/// and every course, for a live game that has missed a year's end (as
/// `courses::whole` is for the ways).
pub fn whole(b: &RailBook) -> Vec<u8> {
    let places: Vec<(u32, [u16; 2], i16)> = (0..b.pointed.len()).filter(|&c| b.pointed[c] != 0).map(|c| (c as u32, b.point[c], b.pointed[c])).collect();
    let links: Vec<(u32, bool, Option<Course>)> = b.courses.iter().map(|(&l, c)| (l, true, Some(Course { year: c.year, kind: 0, pts: c.pts.clone(), levels: c.levels.clone() }))).collect();
    courses::encode(&places, &links)
}

/// The columns of the record's table of courses (`quant_table`).
pub const QUANT: [&str; 14] = ["link", "year", "length_m", "climbed_m", "fallen_m", "cut_m3", "banked_m3", "steepest", "held", "bill", "build", "found", "points", "line"];

/// Every course's quantities as a table, a row a course by link, the columns
/// `QUANT` (the bill and what building costs in hand-months; `line` the
/// index of the line in `RailBook::lines` it was laid for); and every
/// structure, a row each: link, kind (`STRUCTURES`), from, length, height (metres).
pub fn quant_table(b: &RailBook) -> (Vec<f32>, Vec<f32>) {
    let mut line_of: BTreeMap<u32, usize> = BTreeMap::new();
    for (i, ln) in b.lines.iter().enumerate() {
        for &l in &ln.links {
            line_of.insert(l, i);
        }
    }
    let (mut rows, mut works) = (Vec::new(), Vec::new());
    for (&l, c) in &b.courses {
        let q = &c.q;
        rows.extend([l as f32, c.year as f32, q.length, q.climbed, q.fallen, q.cut, q.banked, q.steepest, q.held, q.bill, q.build, q.found as u8 as f32, c.pts.len() as f32, line_of.get(&l).map_or(-1.0, |&i| i as f32)]);
        for s in &q.structures {
            works.extend([l as f32, s.kind as f32, s.from, s.length, s.height]);
        }
    }
    (rows, works)
}

/// The lines promoted as a table, a row each: year, new cells, what the promoters reckoned to pay (hand-months), links laid.
pub fn lines_table(b: &RailBook) -> Vec<f32> {
    b.lines.iter().flat_map(|l| [l.year as f32, l.new_cells as f32, l.paid, l.links.len() as f32]).collect()
}
