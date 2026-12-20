//! The railway's course (`docs/rules/railways.md`), laid by the
//! simulation and kept: roads stage 5b, on in the game since roads stage 5c
//! (11 December 2026), when the viewer began to draw it, and in every run
//! since its switch, `ways.rail_course`, went on 17 December 2026 (it was off
//! only on the island maker's land). Nothing in the economy reads it.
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

use crate::content::Content;
use crate::courses::{self, Course, CourseBook, CART_LIMIT, CELL_M, DRY_M, FINE, INSET, LEAN, PAD, RES, SIDE, TRY, WATER_SQ, WET};
use crate::crossings::{self, OnLand};
use crate::finder::{grade, seek, BuildStep, Field, LandBox, Leave};
use crate::params::Params;
use crate::squares::Tenant;
use crate::state::State;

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
/// (docs/rules/railways.md, "The price list").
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
/// 2 per cent; docs/rules/railways.md, "Its numbers").
pub const CORRIDOR: f32 = 2.0;

/// The railway's least radius, metres: the railway's course turns no more
/// sharply than it (the builder's search refuses any step that turns from the
/// step a level came by more than a curve of that radius turns between the
/// two steps' middles; a switch, `ways.rail_radius`, until 17 December 2026). A
/// floor set by the rolling stock (its rigid wheelbase, its flanges' wear,
/// its drag in a curve), not by speed. The median of the least radii of three
/// standard-gauge main lines laid on a bank near the card's: the Semmering
/// 190 m (1854), the Brenner 264 m (1867) and the Gotthard's ramps 300 m
/// (1882), each read from its own article on Wikipedia (docs/rules/railways.md,
/// "The least radius"). One floor for every year: later lines were laid
/// wider, and the speed's term waits for line speeds read by year.
pub const RADIUS_M: f32 = 264.0;

/// The wider corridors, in squares of 125 m either side of the straight
/// line and beside it alone (`finder::Card::flank`), in which a link is
/// sought again, in turn, where the search in
/// `CORRIDOR` lays it straight or finds no way: 362 m. Under the radius a
/// curve that leaves the straight line round a spur needs more room than
/// 250 m; but a ring of the radius, some 750 m across, must not fit, or the
/// course coils again, so the flank stays under 375 m and does not reach
/// round the points (docs/rules/railways.md, "The least
/// radius"). The box round the two points (`courses::PAD`, 800 m) holds it.
pub const WIDER: [f32; 1] = [2.9];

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
}

impl RailBook {
    /// Whether the book is kept in this run.
    pub fn kept(&self) -> bool {
        !self.point.is_empty()
    }
}

/// Whether the rule acts in this run: it is on and the roads' courses are
/// kept (their ground is the railway's too).
pub fn active(st: &State, P: &Params) -> bool {
    courses::active(st, P) && st.wc.kept()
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
    BuildStep { lp, surface: lp, b: WIDTH_M, g, tunnel: TUNNEL_HM, cover: COVER_HM, viaduct: VIADUCT_HM }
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
pub(crate) fn rail_town(st: &State, bx: &mut LandBox) {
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
    let (cx, cy) = ((c % w) as f32, (c / w) as f32);
    let (mut lo, mut hi) = ((cx, cy), (cx + 1.0, cy + 1.0));
    for o in far {
        (lo, hi) = ((lo.0.min(o.0), lo.1.min(o.1)), (hi.0.max(o.0), hi.1.max(o.1)));
    }
    let fd = priced(st, lo, hi, [usize::MAX; 2], 1.0, true);
    best_spot(st, c, far, &fd, 0.0)
}

/// Of cell `c`'s meeting place and the spots `courses::choose_place` tries,
/// those that are dry, off a river's band, not on a town's square of `fd`'s
/// and no steeper than a cart takes, and no nearer the meeting place than
/// `apart` cells (a spot that is the meeting place itself is never nearer),
/// the one where the straight lengths to `far` cost least on `fd`, each cell
/// of distance from the meeting place costing `LEAN` cells of open way. The
/// meeting place where none is fit. `fd` must hold the cell and `far` (`flat`
/// is enough).
pub(crate) fn best_spot(st: &State, c: usize, far: &[(f32, f32)], fd: &Field, apart: f32) -> (f32, f32) {
    let w = st.world.W;
    let meet = courses::meeting(st, c);
    let (cx, cy) = ((c % w) as f32, (c / w) as f32);
    let mut spots = vec![meet];
    for j in 0..TRY {
        for i in 0..TRY {
            let at = |k: usize| INSET + (1.0 - 2.0 * INSET) * k as f32 / (TRY - 1) as f32;
            spots.push((cx + at(i), cy + at(j)));
        }
    }
    cheapest_spot(st, meet, &spots, far, fd, apart).unwrap_or(meet)
}

/// Of `spots`, those that are dry, off a river's band, not on a town's square
/// of `fd`'s and no steeper than a cart takes, and no nearer `meet` (the
/// cell's meeting place) than `apart` cells, the one where the straight
/// lengths to `far` cost least on `fd`, each cell of distance from `meet`
/// costing `LEAN` cells of open way (`best_spot`). None where none is fit
/// or none costs less than without end.
pub(crate) fn cheapest_spot(st: &State, meet: (f32, f32), spots: &[(f32, f32)], far: &[(f32, f32)], fd: &Field, apart: f32) -> Option<(f32, f32)> {
    let w = st.world.W;
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w, h: st.world.H };
    let f = FINE as f32;
    let mut best: Option<(f32, (f32, f32))> = None;
    for &p in spots {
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
        if apart > 0.0 && m::hypotf(p.0 - meet.0, p.1 - meet.1) < apart {
            continue;
        }
        let ways: f32 = far.iter().map(|&o| fd.length_price(p, o).unwrap_or(f32::INFINITY)).sum();
        let cost = ways + LEAN * m::hypotf(p.0 - meet.0, p.1 - meet.1);
        if cost < best.map_or(f32::INFINITY, |b| b.0) {
            best = Some((cost, p));
        }
    }
    best.map(|b| b.1)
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
fn point_levels(st: &mut State, path: &[usize]) {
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

/// The grade a link's search begins at: the least at which the straight line
/// between its two points, at their kept levels, climbs from one to the
/// other (`Field::straight_grade`, from the ruling grade up by 5 per cent at
/// a time), and the bank where that is steeper than the bank but the bank
/// climbs it. So the search keeps to the ruling grade where the points allow
/// it, and runs once: it does not first try the ruling grade where the
/// straight line cannot climb at it. Past the bank only where two points kept
/// by earlier lines lie further apart than the bank climbs.
fn need_grade(st: &State, fd: &Field, a: (f32, f32), ka: i32, b: (f32, f32), kb: i32) -> f32 {
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    let (ruling, bank_g) = (crate::railways::RULING as f32, crate::railways::BANK as f32);
    let g = fd.straight_grade(&land, a, ka, b, kb, ruling);
    if g > bank_g { fd.straight_grade(&land, a, ka, b, kb, bank_g) } else { g }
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
/// more sharply than `RADIUS_M`, and going round standing water within its
/// grade: a railway is never ferried, so the water it refuses does not free
/// its levels from the grade's climb to the link's far point, as a ferry's
/// crossing frees a road's; each a switch until 17 December 2026,
/// `ways.rail_radius` and `ways.rail_round_water`), its formation kept for
/// the railways that follow, and its quantities read from it.
fn lay_link(st: &mut State, l: usize, year: i16, lp: f32) {
    let (w, h) = (st.world.W, st.world.H);
    let (c, m) = (l / 4, crate::traffic::other_end(w, h, l / 4, l % 4).expect("a link on the map"));
    let (a, b) = (CourseBook::at(st.rc.point[c]), CourseBook::at(st.rc.point[m]));
    let (ka, kb) = (st.rc.level[c], st.rc.level[m]);
    let t0 = std::time::Instant::now();
    let mut fd = priced(st, a, b, [c, m], lp, false);
    fd.ends = Some([ka, kb]);
    fd.card.radius = Some(RADIUS_M);
    fd.card.round_water = true;
    let g = need_grade(st, &fd, a, ka, b, kb);
    if let Some(bs) = fd.card.build.as_mut() {
        bs.g = g;
    }
    // (where standing water parts the two points within the corridor, no search is run)
    let parted = !fd.reachable(a, b);
    let (mut got, mut fd) = if !parted { seek(st, fd, a, b, None) } else { (crate::finder::Sought::default(), fd) };
    // with a least radius, a link the search lays straight or not at all is sought again
    // in a wider corridor (`WIDER`), where a curve that the radius allows may fit
    for &wide in &WIDER {
        if got.found && !got.mid.is_empty() {
            break;
        }
        fd.card.flank = Some(wide);
        let (more, back) = if fd.reachable(a, b) { seek(st, fd, a, b, None) } else { (crate::finder::Sought::default(), fd) };
        fd = back;
        st.rc.wider += 1;
        let (states, refused) = (got.states + more.states, got.refused + more.refused);
        if more.found && (!more.mid.is_empty() || !got.found) {
            got = more;
        }
        (got.states, got.refused) = (states, refused);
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
        (st.rc.point, st.rc.pointed, st.rc.level) = (vec![[0, 0]; N], vec![0; N], vec![i32::MIN; N]);
    }
    let y16 = year.clamp(i16::MIN as i64, i16::MAX as i64) as i16;
    let lp = cell_price(st, C, P);
    let wage = crate::carriage::island_wage(st);
    let wage = if wage > 0.0 && wage.is_finite() { wage } else { 1.0 };
    place_points(st, &path, y16);
    point_levels(st, &path);
    let mut links = Vec::new();
    for pair in path.windows(2) {
        let Some((owner, slot)) = crate::traffic::link(st.world.W, pair[0], pair[1]) else { continue };
        let l = owner * 4 + slot;
        if st.rc.courses.contains_key(&(l as u32)) {
            continue;
        }
        lay_link(st, l, y16, lp);
        links.push(l as u32);
    }
    st.rc.lines.push(Promoted { year: y16, new_cells, paid: (cost / wage) as f32, links });
}

/// The year's end: the log of the points chosen and the courses laid since the last.
pub fn close_year(st: &mut State, year: i64) {
    if !st.rc.kept() {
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

// kept in a saved game (state_file.rs)
crate::state_file::keep!(RailBook { point, pointed, level, courses, made, lines, new_points, new_courses, log, told, sought, steeper, again, states, refused, wider, secs });
