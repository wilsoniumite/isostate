//! Railways as engineering, drawn from the simulation's own line.
//!
//! Since roads stage 5c (11 December 2026) the simulation lays each railway's
//! course itself, the year its line is promoted (the core's rail_course.rs,
//! docs/rules/railways.md): a point in each cell the line passes, kept with
//! its level so that lines meet at one level and a branch added later moves
//! nothing, and between two cells' points the formation sample by sample, at
//! most 140 m apart, each with its level in metres. The record keeps them in
//! its rail log, and a live game hands them over a year at a time
//! (`traffic::Ways`, `r.traffic.rails`). The viewer finds no course and no
//! level of its own. It draws the core's line in three steps:
//!
//! 1. **The line.** The links whose two cells have track laid in the year are
//!    strung into lines between junctions and ends (`course::chains`); each
//!    link runs on its formation, its corners on the core's squares of 125 m
//!    eased into curves (`ease`), with points put in every 40 m and their
//!    levels read straight between the core's. (Where the core's course
//!    coils, doubling back over its own squares to lose height, the eased
//!    line is a knot: the core's fault, docs/rules/railways.md.)
//! 2. **What it stands on**, by the core's own rule (`rail_course::class`):
//!    the formation's level against the core's ground priced as the cheapest
//!    of its earth, a tunnel and a viaduct, so that each structure is the one
//!    the course was priced as. The formation is drawn at the height the
//!    ground's own heights are drawn by (`newland::units`), so when the player
//!    draws the hills taller (`relief`) the formation stands as much taller
//!    with them and no structure changes its class. A line in a cutting is
//!    drawn on the ground, its cut faces either side: the ground's mesh is of
//!    squares 250 m across, made once a run, and a cutting is 9 to 120 m wide,
//!    so the mesh cannot be cut for it here, and under the mesh the line would
//!    not be seen.
//! 3. **Structures from the difference between level and ground**: a bank
//!    where the ground falls away, a viaduct of arches where the core put one
//!    (stone in the hills, brick below), a girder bridge over a river, a
//!    tunnel with a portal at each end; and a banking engine's shed at the foot
//!    of a long steep bank (a winding engine's house at the head of one laid
//!    before 1850).
//!
//! A record with no rail log (made before 11 December 2026, or by a run with
//! the course's rule off) has each line drawn straight between the cells'
//! places, on the ground, with no structure, and the terminal says so once.
//!
//! Until roads stage 5c the viewer invented the course and its levels itself
//! (a course through the cells by the ground, `newland/passing.rs`, and one
//! level a cell under the viewer's own rules, `profile.rs`); on planet 6 a
//! fifth of that line stood on viaducts up to 1.2 km tall, with inclines of
//! 1 in 2. Those are gone.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

use bevy::math::{Quat, Vec2, Vec3};

use crate::course;
use crate::look::Look;
use crate::meshkit::{shade, Builder};
use crate::replay::Replay;
use crate::trains::TrainPath;
use crate::world::{self, Ground};

/// How far out a bank's slope reaches from the edge of the bed, where the bed stands `drop` over
/// the ground (none under it): 1.2 times the drop, at most 0.12. Drawn taller
/// (`newland::relief`), a bank stands as much taller on the ground it took and no wider, so its
/// sides are as much steeper. A cutting's faces reach as far for its depth.
pub(crate) fn bank_reach(drop: f32) -> f32 {
    (1.2 * drop / crate::newland::relief()).clamp(0.0, 0.12)
}

/// Height of the rails above their bed.
const LIFT: f32 = 0.016;
/// How far apart the points of a line are drawn, in cells (40 m).
const STEP: f32 = 0.02;
/// Half the width of the bed.
const HALF: f32 = 0.026;

/// A depth or a height written in the viewer's heights at three times the relief, as it is
/// drawn now (`newland::steeper`).
fn tall(d: f32) -> f32 {
    crate::newland::steeper(d)
}
/// The first year a steep bank is worked by a banking engine and not a rope.
const BANKING_FROM: i32 = 1850;
/// A stretch of line climbing steeper than this (1 in 45, near the steepest
/// bank the core lays, 1 in 37.7) for at least `BANKED_RUN` is worked as a
/// bank: a banking engine's shed at its foot, or a winding engine's house at
/// its head before 1850. The Lickey incline, 1 in 37.7 for some 3 km, was so
/// worked. A rule of the drawing, not of the course: the core prices no
/// grade's working yet.
const BANKED: f32 = 1.0 / 45.0;
/// The shortest such stretch, in cells (3 km).
const BANKED_RUN: f32 = 1.5;
/// How many points of a tunnel at each mouth the trains' level eases down
/// from the mouth's to the formation's: inside the hill, so that a train does
/// not drop to the formation in one step at the portal.
const MOUTH_EASE: usize = 3;
/// A curve of less than this radius is tighter than a train can take: the
/// trains are some 0.15 to 0.24 long (stock.rs).
const TIGHT: f32 = 0.05;
/// The length of line a curve's radius is measured over.
const CURVE_OVER: f32 = 0.08;
/// Sidings lie beside a line that curves no tighter than this.
const SIDING_CURVE: f32 = 0.3;
/// How far the ground under an engine house or a shed may rise over the
/// rails beside it (its walls stand that deep in the hillside), and how far
/// it may fall below them (it stands on a stone footing that high).
const STAND_SUNK: f32 = 0.012;
const STAND_FOOTING: f32 = 0.045;

/// How steeply a line may climb, in the viewer's height for each cell of
/// length: the steepest bank the core lays (1 in 37.7, `railways::BANK`), as
/// drawn at the setting `relief`.
pub fn bank_rise() -> f32 {
    crate::newland::rise(crate::newland::CELL_M * isostate_core::railways::BANK as f32)
}

/// A height drawn, as metres of the land (above the shore's stretch).
fn as_metres(d: f32) -> f32 {
    d / crate::newland::rise(1.0)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Grade,
    Embankment,
    /// in a cutting, which is drawn on the ground with its faces either side (the module's comment says why)
    Cutting,
    Viaduct,
    /// over a river
    Bridge,
    Tunnel,
}

/// How a length of line is worked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Worked {
    Plain,
    /// a steep bank, with a banking engine's shed at its foot
    Bank,
    /// an inclined plane, with a winding engine at its head
    Rope,
}

pub struct Line {
    /// along the line: the map position and the level of the rail bed
    pub pts: Vec<Vec3>,
    /// the ground under each point
    pub ground: Vec<f32>,
    pub kind: Vec<Kind>,
    pub worked: Vec<Worked>,
    /// whether each point lies in the hills, where they build in stone
    pub upland: Vec<bool>,
    /// how far the line is drawn over the simulation's level, where it is drawn on the ground
    /// over a cutting (nought elsewhere): the depth of the cutting as drawn
    pub lifted: Vec<f32>,
}

/// The line at a cell: where it passes, the way it runs there, and its level.
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    pub at: Vec2,
    pub dir: Vec2,
    pub level: f32,
    /// how many lengths of line meet here
    pub ways: usize,
    /// a town's cell (whether or not the town is there yet)
    pub town: bool,
}

/// Something that stands by the line: where (the level of the rails beside
/// it for its height), and the way it faces.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub what: Standing,
    pub at: Vec3,
    pub yaw: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    WindingHouse,
    BankerShed,
    BufferStop,
}

pub struct RailYear {
    pub lines: Vec<Line>,
    /// track being laid, as dashes: along its course where the simulation has laid one
    pub building: Vec<(Vec2, Vec2)>,
    /// the line at each cell that has track
    pub stops: HashMap<usize, Stop>,
    /// what stands by the line: winding engine houses, banking engines' sheds, buffer stops
    pub stands: Vec<Stand>,
    /// the solid works along the line, made once, the first time they are asked for
    works: OnceLock<Builder>,
    /// the ground the railway takes
    room: OnceLock<Room>,
}

/// The ground the railway takes: the points of the lines above ground, the
/// stations and what stands by the line, each with the room it takes, in
/// squares a tenth of a cell across; and the cells of the map that hold any
/// of it, so that most of the island is answered at once.
struct Room {
    cells: HashSet<(i32, i32)>,
    spots: HashMap<(i32, i32), Vec<(f32, f32, f32)>>,
}

/// The furthest a spot of the railway's ground reaches.
const ROOM_REACH: f32 = 0.2;

impl RailYear {
    /// Whether a spot is on the railway or its banks, or within `extra` of them.
    pub fn near(&self, x: f32, z: f32, extra: f32) -> bool {
        let room = self.room.get_or_init(|| {
            let mut room = Room { cells: HashSet::new(), spots: HashMap::new() };
            let mut take = |x: f32, z: f32, reach: f32| {
                for (dx, dz) in [(-ROOM_REACH, -ROOM_REACH), (ROOM_REACH, -ROOM_REACH), (-ROOM_REACH, ROOM_REACH), (ROOM_REACH, ROOM_REACH)] {
                    room.cells.insert(((x + dx).floor() as i32, (z + dz).floor() as i32));
                }
                room.spots.entry(((x * 10.0).floor() as i32, (z * 10.0).floor() as i32)).or_default().push((x, z, reach));
            };
            for line in &self.lines {
                for (i, p) in line.pts.iter().enumerate() {
                    if line.kind[i] != Kind::Tunnel {
                        take(p.x, p.z, HALF + 0.01 + bank_reach((p.y - line.ground[i]).max(line.lifted[i])));
                    }
                }
            }
            // a station and its sidings
            for stop in self.stops.values().filter(|stop| stop.town) {
                take(stop.at.x, stop.at.y, 0.1);
            }
            for st in self.stands.iter().filter(|st| st.what != Standing::BufferStop) {
                take(st.at.x, st.at.z, 0.075);
            }
            room
        });
        debug_assert!(extra < ROOM_REACH - 0.16);
        if !room.cells.contains(&(x.floor() as i32, z.floor() as i32)) {
            return false;
        }
        let (bx, bz) = ((x * 10.0).floor() as i32, (z * 10.0).floor() as i32);
        for dz in -2..=2 {
            for dx in -2..=2 {
                if let Some(v) = room.spots.get(&(bx + dx, bz + dz)) {
                    if v.iter().any(|&(px, pz, reach)| (px - x).hypot(pz - z) < reach + extra) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// What a works' yard must keep clear of besides the track itself: the
    /// middle of each town's station ground and of each engine house and shed,
    /// and how far to keep from it.
    pub fn grounds(&self) -> Vec<(Vec2, f32)> {
        let stations = self.stops.values().filter(|stop| stop.town).map(|stop| (stop.at, 0.14));
        let stands = self.stands.iter().filter(|st| st.what != Standing::BufferStop).map(|st| (Vec2::new(st.at.x, st.at.z), 0.085));
        stations.chain(stands).collect()
    }
}
// ------------------------------------------------------------------ what the simulation keeps

/// A link's course as the simulation laid it: from the point of the link's
/// own cell to its neighbour's, in cells; the formation's level at each
/// point in metres (none where a log carries none: drawn on the ground); and
/// the year its line was promoted.
struct Laid {
    pts: Vec<Vec2>,
    level: Option<Vec<f32>>,
    year: i32,
}

/// The rail log as far as it has been read: each cell's point and each
/// link's course, as the simulation laid them, never moved once laid.
#[derive(Default)]
struct Net {
    /// which island and run this is of
    ident: u64,
    /// a number for each year's log read so far (`traffic::Ways::stamp`)
    keys: Vec<u64>,
    points: HashMap<usize, Vec2>,
    /// by link (`c * 4 + slot`)
    courses: BTreeMap<u32, Arc<Laid>>,
}

static NET: Mutex<Option<Net>> = Mutex::new(None);

fn ident(r: &Replay, g: &Ground) -> u64 {
    let mut h = 1469598103934665603u64;
    let mut eat = |v: u64| h = (h ^ v).wrapping_mul(1099511628211);
    eat(r.w as u64);
    eat(r.h as u64);
    eat(r.y0 as u64);
    for i in (0..g.hgt.len()).step_by((g.hgt.len() / 97).max(1)) {
        eat(g.hgt[i].to_bits() as u64);
    }
    h
}

impl Net {
    /// Read the rail log up to year `k`. A year whose log is not what was
    /// read before (a take back, another run) starts it again from nothing,
    /// and a year whose log is the whole book (a live game that missed a
    /// year) starts from it.
    fn extend(&mut self, r: &Replay, g: &Ground, k: usize) {
        let me = ident(r, g);
        let upto = k.min(r.ny.saturating_sub(1));
        if self.ident != me || (0..self.keys.len().min(upto + 1)).any(|y| self.keys[y] != r.traffic.rails.stamp(y)) {
            *self = Net { ident: me, ..Net::default() };
        }
        let unit = isostate_core::courses::UNIT;
        let at = |p: [u16; 2]| Vec2::new(p[0] as f32 / unit, p[1] as f32 / unit);
        for y in self.keys.len()..=upto {
            self.keys.push(r.traffic.rails.stamp(y));
            let Some((whole, year)) = r.traffic.rails.year(y) else { continue };
            if whole {
                self.points.clear();
                self.courses.clear();
            }
            for (c, p, _) in year.places {
                self.points.insert(c as usize, at(p));
            }
            for (l, _, course) in year.links {
                let Some(c) = course else { continue };
                let pts: Vec<Vec2> = c.pts.iter().map(|&p| at(p)).collect();
                // (where no way was found the course is the straight line between the two points
                // at their kept levels, `rail_course::lay_link`, and is drawn so)
                let level = (c.levels.len() == pts.len()).then(|| c.levels.iter().map(|&v| v as f32 / 10.0).collect());
                self.courses.insert(l, Arc::new(Laid { pts, level, year: c.year as i32 }));
            }
        }
    }
}

/// The ground as a line finds it at a spot: the ground itself, and the
/// water's surface where water stands over it. Over the sea that is nought.
/// On the new land a lake's water stands at the lake's own level, and
/// `world::height_at` tells its depth as a height under nought, which is
/// right for keeping a house out of it and wrong for a line that must clear
/// its water: here it is the height the lake's sheet is drawn at.
pub(crate) fn lie(g: &Ground, x: f32, z: f32) -> f32 {
    match &g.laid {
        None => world::height_at(g, x, z).max(0.0),
        Some(laid) => {
            // (on the one ground, newland/one_ground.rs, the mesh as drawn and its lakes' water)
            if let Some(one) = &g.one {
                return one.lake_top(x, z).unwrap_or_else(|| one.height(x, z)).max(0.0);
            }
            let h = world::grid_at(&g.hgt, g.gw, g.gh, x, z);
            laid.lake_over(h, x, z).unwrap_or(h).max(0.0)
        }
    }
}

/// The ground in metres as the simulation reads it at a spot (`crossings::metres_at` on the
/// run's land); on a land the record does not carry, the drawn ground read back.
fn core_metres(r: &Replay, g: &Ground, p: Vec2) -> f32 {
    match &r.land {
        Some(land) => land.metres_at(p.x, p.y),
        None => crate::newland::metres(world::height_at(g, p.x, p.y)),
    }
}

/// The way a line runs through a cell, from the ways to the cells it is
/// linked to: on from the one before where it ends, and elsewhere the
/// straightest way through that any two of them make.
fn through(dirs: &[Vec2]) -> Vec2 {
    match dirs {
        [] => Vec2::X,
        [only] => -*only,
        _ => {
            let mut best = (f32::MAX, dirs[0]);
            for i in 0..dirs.len() {
                for j in i + 1..dirs.len() {
                    let d = dirs[i].dot(dirs[j]);
                    if d < best.0 {
                        best = (d, (dirs[i] - dirs[j]).normalize_or(dirs[i]));
                    }
                }
            }
            best.1
        }
    }
}

/// Whether the railways of this run are drawn from the simulation's rail
/// log: wherever the run keeps one (`traffic::Ways::kept`).
pub fn logged(r: &Replay) -> bool {
    r.traffic.rails.kept()
}

/// The way from cell `a` to its neighbour `b` as year `k`'s line is drawn
/// on it: the simulation's course from the one's point to the other's with
/// its levels in metres and its line's year, or, where the run keeps no rail
/// log (or none for this link), straight between the cells' places with no
/// levels.
fn link_way(r: &Replay, g: &Ground, cen: &[(f32, f32)], net: &Net, k: usize, a: usize, b: usize) -> (Vec<Vec2>, Option<Vec<f32>>, i32) {
    if let Some((o, s)) = isostate_core::traffic::link(r.w, a.min(b), a.max(b)) {
        if let Some(laid) = net.courses.get(&((o * 4 + s) as u32)) {
            let forward = o == a;
            let mut pts = laid.pts.clone();
            let mut level = laid.level.clone();
            if !forward {
                pts.reverse();
                if let Some(l) = level.as_mut() {
                    l.reverse();
                }
            }
            return (pts, level, laid.year);
        }
    }
    let place = |c: usize| net.points.get(&c).copied().unwrap_or_else(|| crate::network::ways_meet(r, g, cen, k, c));
    (vec![place(a), place(b)], None, r.y0 + k as i32)
}

/// The points of a way every `STEP` or closer, its levels read straight between its own (and
/// its years, a point's the one's before it).
fn densify(pts: &[Vec2], level: &[f32], year: &[i32]) -> (Vec<Vec2>, Vec<f32>, Vec<i32>) {
    let (mut out, mut lev, mut yr) = (vec![pts[0]], vec![level[0]], vec![year[0]]);
    for i in 1..pts.len() {
        let (a, b) = (pts[i - 1], pts[i]);
        let n = ((a.distance(b) / STEP).ceil() as usize).max(1);
        for q in 1..=n {
            let t = q as f32 / n as f32;
            out.push(a.lerp(b, t));
            lev.push(level[i - 1] + (level[i] - level[i - 1]) * t);
            yr.push(if q == n { year[i] } else { year[i - 1] });
        }
    }
    (out, lev, yr)
}

/// How many times a line's corners are cut (`ease`).
const EASE_ROUNDS: usize = 2;

/// A line's corners eased: each corner cut a quarter of the way along the
/// lengths either side of it, `EASE_ROUNDS` times over (Chaikin's way), its
/// two ends kept and its levels and years cut with it. The simulation's course
/// turns on its squares of 125 m, by 18 to 45 degrees a corner and more where
/// two links meet at a cell's point; eased, a corner of 45 degrees between two
/// samples 140 m apart is a curve of about 100 m radius, the tightest a train
/// takes (`TIGHT`), and the line passes within some 30 m of the corner.
fn ease(pts: &[Vec2], level: &[f32], year: &[i32]) -> (Vec<Vec2>, Vec<f32>, Vec<i32>) {
    let (mut p, mut l, mut y) = (pts.to_vec(), level.to_vec(), year.to_vec());
    for _ in 0..EASE_ROUNDS {
        let n = p.len();
        if n < 3 {
            break;
        }
        let (mut np, mut nl, mut ny) = (vec![p[0]], vec![l[0]], vec![y[0]]);
        for i in 0..n - 1 {
            // (not the quarter by the first point, nor the three quarters by the last: the ends stay)
            for t in [0.25f32, 0.75] {
                if (t < 0.5 && i == 0) || (t > 0.5 && i + 2 == n) {
                    continue;
                }
                np.push(p[i].lerp(p[i + 1], t));
                nl.push(l[i] + (l[i + 1] - l[i]) * t);
                ny.push(if t < 0.5 { y[i] } else { y[i + 1] });
            }
        }
        np.push(p[n - 1]);
        nl.push(l[n - 1]);
        ny.push(y[n - 1]);
        (p, l, y) = (np, nl, ny);
    }
    (p, l, y)
}

/// The simulation's courses of the links whose lines were promoted by year
/// `k` (laid by then, or being laid), as it laid them: where the railway had
/// run through a town before its church first stood there, which the church
/// takes its spot clear of (`scatter::towns`). Read off the rail log alone,
/// so that it does not wait on the churches the lines of year `k` keep clear of.
pub fn courses_by(r: &Replay, g: &Ground, k: usize) -> Vec<Arc<Vec<Vec2>>> {
    if !logged(r) {
        return Vec::new();
    }
    let mut guard = NET.lock().unwrap();
    let net = guard.get_or_insert_with(Net::default);
    net.extend(r, g, k);
    let year = r.y0 + k as i32;
    net.courses.values().filter(|laid| laid.year <= year).map(|laid| Arc::new(laid.pts.clone())).collect()
}

/// Ground the railway goes round: a churchyard and the way from its gate to
/// its market place (`scatter::towns::kept_from_rails`), as a box in its own
/// frame: its middle, the way it is turned (as `Church::yard_holds` takes it),
/// half its width, and how far it reaches behind its middle and before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeepOut {
    pub at: Vec2,
    pub yaw: f32,
    pub half: f32,
    pub back: f32,
    pub front: f32,
}

impl KeepOut {
    /// Its four corners on the map, `m` out from its sides.
    fn corners(&self, m: f32) -> [Vec2; 4] {
        let (sin, cos) = self.yaw.sin_cos();
        // the yard's own x and z on the map (`yard_meets_box` in scatter/towns.rs)
        let (ex, ez) = (Vec2::new(cos, -sin), Vec2::new(sin, cos));
        [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(sx, sz)| self.at + ex * (sx * (self.half + m)) + ez * if sz < 0.0 { -(self.back + m) } else { self.front + m })
    }

    /// Whether a point is within it, or within `m` of it.
    pub fn holds(&self, p: Vec2, m: f32) -> bool {
        let d = p - self.at;
        let (sin, cos) = self.yaw.sin_cos();
        let (x, z) = (d.x * cos - d.y * sin, d.x * sin + d.y * cos);
        x.abs() < self.half + m && z > -(self.back + m) && z < self.front + m
    }
}

/// How far the middle of the line keeps from a churchyard's wall: its bed and a little more.
const YARD_CLEAR: f32 = HALF + 0.014;
/// The most a line is moved aside for a churchyard: the yards of the biggest
/// church are 0.12 across, so a line through the middle of one moves some
/// 0.1. One that would have to move further (it runs along the length of the
/// yard) is left where the simulation laid it.
const ROUND_MOST: f32 = 0.16;

/// A line moved aside round the churchyards in its way, as a navvy's
/// engineer took it round a church: where the simulation's course runs
/// through a churchyard (its course is known to its squares of 125 m, and
/// the churches are the viewer's), the line is pushed out sideways, past the
/// yard's wall on the side it mostly ran, by as much as it must, and eased
/// back onto its course either side over a length that a train takes at
/// speed. Its two ends never move: they are where it meets other lines, or ends.
/// Gives back how many runs through a yard it could not take round.
fn round_yards(pts: &mut [Vec2], yards: &[KeepOut]) -> usize {
    let n = pts.len();
    if n < 3 || yards.is_empty() {
        return 0;
    }
    let (lo, hi) = pts.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let mut left = 0;
    for y in yards {
        if y.at.x < lo.x - 0.4 || y.at.y < lo.y - 0.4 || y.at.x > hi.x + 0.4 || y.at.y > hi.y + 0.4 {
            continue;
        }
        // (a few passes: a line pushed aside along one wall may still clip a corner)
        for _ in 0..3 {
            let Some(i0) = (0..n).find(|&i| y.holds(pts[i], YARD_CLEAR)) else { break };
            let i1 = (i0..n).take_while(|&i| y.holds(pts[i], YARD_CLEAR)).last().unwrap_or(i0);
            let (a, b) = (pts[i0.saturating_sub(1)], pts[(i1 + 1).min(n - 1)]);
            let along = (b - a).normalize_or(Vec2::X);
            let mut across = Vec2::new(-along.y, along.x);
            // the side the line mostly ran, of the yard's middle
            let mean = pts[i0..=i1].iter().fold(Vec2::ZERO, |s, p| s + *p) / (i1 - i0 + 1) as f32;
            if (mean - y.at).dot(across) < 0.0 {
                across = -across;
            }
            let reach = y.corners(YARD_CLEAR).iter().map(|c| (*c - y.at).dot(across)).fold(f32::MIN, f32::max);
            let push = pts[i0..=i1].iter().map(|p| reach - (*p - y.at).dot(across)).fold(0.0f32, f32::max) + 0.002;
            // the length it is eased over either side, by which no curve is tighter than a
            // train takes (a smoothstep's bend is at most six times its push over the square of it)
            let ease = 0.15 + 1.5 * push;
            let s = course::along(pts);
            let (s0, s1) = (s[i0], s[i1]);
            if push > ROUND_MOST || s0 < ease || s[n - 1] - s1 < ease {
                left += 1;
                break;
            }
            for i in 0..n {
                let off = if s[i] < s0 { s0 - s[i] } else if s[i] > s1 { s[i] - s1 } else { 0.0 };
                if off < ease {
                    pts[i] += across * (push * crate::fields::smoothstep(0.0, 1.0, 1.0 - off / ease));
                }
            }
        }
    }
    left
}

/// Said once a program: a record that keeps no rail log is drawn straight.
static SAID_UNLOGGED: std::sync::Once = std::sync::Once::new();

fn build_year(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> RailYear {
    let (w, h, n) = (r.w, r.h, r.n);
    let tr = &r.trans[k * n..(k + 1) * n];
    let towns: HashSet<usize> = r.header.towns.iter().map(|t| t.node).collect();
    let logged = logged(r);
    // the churchyards of the year, which the lines go round (worked out before the log is
    // locked: the churches read it too)
    let yards = crate::scatter::kept_from_rails(r, g, cen, k);
    let mut guard = NET.lock().unwrap();
    let net = guard.get_or_insert_with(Net::default);
    // which cells are joined: the links with a course whose two cells have track laid; or, with
    // no rail log, the cells with track and their neighbours (a diagonal only where no pair of
    // straight links joins the two)
    let adj = if logged {
        net.extend(r, g, k);
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
        for &l in net.courses.keys() {
            let (c, slot) = ((l / 4) as usize, (l % 4) as usize);
            let Some(m) = isostate_core::traffic::other_end(w, h, c, slot) else { continue };
            if tr[c] & 4 != 0 && tr[m] & 4 != 0 {
                adj[c].push(m);
                adj[m].push(c);
            }
        }
        adj
    } else {
        // (no course of another record's log is read for this one)
        *net = Net::default();
        let adj = course::graph(r, k, |v| v & 4 != 0);
        if adj.iter().any(|a| !a.is_empty()) {
            SAID_UNLOGGED.call_once(|| {
                eprintln!("this record keeps no rail log (the simulation has laid the railway's course since 11 December 2026): its railways are drawn straight between the cells' places, on the ground, with no structure");
            });
        }
        adj
    };
    let mut lines = Vec::new();
    // the line at each cell it passes: where, its level as drawn, and the ways it leaves by
    let mut at_cell: HashMap<usize, (Vec2, f32, Vec<Vec2>)> = HashMap::new();
    for cells in course::chains(&adj) {
        if cells.len() < 2 {
            continue;
        }
        // the ways from cell to cell, one after another, the end of one the start of the next
        let (mut pts, mut level, mut opened, mut joints) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for pair in cells.windows(2) {
            let (way, lev, year) = link_way(r, g, cen, net, k, pair[0], pair[1]);
            let lev = lev.unwrap_or_else(|| vec![f32::NAN; way.len()]);
            let skip = if pts.is_empty() { 0 } else { 1 };
            joints.push(*way.first().unwrap_or(&Vec2::ZERO));
            pts.extend_from_slice(&way[skip..]);
            level.extend_from_slice(&lev[skip..]);
            opened.extend(std::iter::repeat_n(year, way.len() - skip));
        }
        joints.push(*pts.last().unwrap_or(&Vec2::ZERO));
        // the course's corners on its squares of 125 m eased into curves a train takes (a line
        // drawn with no log runs straight from place to place, and is not)
        let (pts, level, opened) = if logged { ease(&pts, &level, &opened) } else { (pts, level, opened) };
        let (mut pts, level, opened) = densify(&pts, &level, &opened);
        let left = round_yards(&mut pts, &yards);
        if left > 0 && std::env::var_os("ISOSTATE_TIMING").is_some() {
            eprintln!("year {}: a line runs through {left} churchyards it could not be taken round", r.y0 + k as i32);
        }
        let line = stand_on(r, g, &pts, &level, &opened);
        // each cell where the line passes nearest its point (its ends at their points)
        let mut from = 0;
        for (j, &at) in joints.iter().enumerate() {
            let c = cells[j];
            let near = from..(from + 800).min(pts.len());
            let i = if j + 1 == joints.len() { pts.len() - 1 } else { near.min_by(|&a, &b| pts[a].distance_squared(at).total_cmp(&pts[b].distance_squared(at))).unwrap_or(from) };
            from = i;
            let p = Vec2::new(line.pts[i].x, line.pts[i].z);
            let entry = at_cell.entry(c).or_insert((p, line.pts[i].y, Vec::new()));
            for q in [i.checked_sub(1), Some(i + 1).filter(|&q| q < line.pts.len())].into_iter().flatten() {
                entry.2.push((Vec2::new(line.pts[q].x, line.pts[q].z) - p).normalize_or(Vec2::X));
            }
        }
        lines.push(line);
    }
    let stops = at_cell
        .into_iter()
        .filter(|(c, _)| tr[*c] & 4 != 0)
        .map(|(c, (at, level, dirs))| (c, Stop { at, dir: through(&dirs), level, ways: adj[c].len(), town: towns.contains(&c) }))
        .collect();
    // track being laid: dashed, along its course where the simulation has laid one, straight
    // between the cells' middles where not
    let bit = |x: isize, y: isize, m: u8| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && tr[y as usize * w + x as usize] & m != 0;
    let mut building = Vec::new();
    for c in 0..n {
        let v = tr[c];
        if v & 12 == 0 {
            continue;
        }
        let (x, y) = ((c % w) as isize, (c / w) as isize);
        for (dx, dy) in [(1isize, 0isize), (0, 1), (1, 1), (-1, 1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let m = ny as usize * w + nx as usize;
            let u = tr[m];
            let diag = dx != 0 && dy != 0;
            let skip = diag && (bit(x + dx, y, 12) || bit(x, y + dy, 12));
            let laid = v & 4 != 0 && u & 4 != 0;
            if !laid && ((v & 8 != 0 && u & 12 != 0) || (u & 8 != 0 && v & 12 != 0)) && !skip {
                let course = isostate_core::traffic::link(w, c.min(m), c.max(m)).and_then(|(o, s)| net.courses.get(&((o * 4 + s) as u32)));
                let mut way: Vec<Vec2> = match course {
                    Some(laid) if logged => laid.pts.clone(),
                    _ => vec![Vec2::new(cen[c].0, cen[c].1), Vec2::new(cen[m].0, cen[m].1)],
                };
                if way.len() >= 2 {
                    // (the dashes go round the churchyards as the line will)
                    let (dense, _, _) = densify(&way, &vec![0.0; way.len()], &vec![0; way.len()]);
                    way = dense;
                    round_yards(&mut way, &yards);
                }
                building.extend(dashes(&way));
            }
        }
    }
    drop(guard);
    let stands = stands(&lines, &stops, g);
    RailYear { lines, building, stops, stands, works: OnceLock::new(), room: OnceLock::new() }
}

/// A way cut into pieces of no more than 0.08 of a cell, every other one kept: the dashes
/// track being laid is drawn in.
fn dashes(way: &[Vec2]) -> Vec<(Vec2, Vec2)> {
    let s = course::along(way);
    let len = *s.last().unwrap_or(&0.0);
    let point = |t: f32| -> Vec2 {
        let q = s.partition_point(|&x| x < t).clamp(1, way.len() - 1);
        let f = ((t - s[q - 1]) / (s[q] - s[q - 1]).max(1e-6)).clamp(0.0, 1.0);
        way[q - 1].lerp(way[q], f)
    };
    let m = ((len / 0.08).ceil() as usize).max(1);
    (0..m).filter(|q| q % 2 == 0).map(|q| (point(len * q as f32 / m as f32), point(len * (q + 1) as f32 / m as f32))).collect()
}

/// A line drawn from its points and the simulation's levels there (in
/// metres; not a number where it has none): what it stands on at each point
/// by the core's own rule, and the level it is drawn at.
fn stand_on(r: &Replay, g: &Ground, flat: &[Vec2], level: &[f32], opened: &[i32]) -> Line {
    use isostate_core::rail_course;
    let n = flat.len();
    let (mut pts, mut ground, mut kind, mut lifted) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
    let listed = crate::newland::rise(rail_course::LISTED_M);
    for i in 0..n {
        let p = flat[i];
        let gd = lie(g, p.x, p.y);
        ground.push(gd);
        if !level[i].is_finite() {
            // no level kept: on the ground, with no structure
            pts.push(Vec3::new(p.x, gd, p.y));
            kind.push(Kind::Grade);
            lifted.push(0.0);
            continue;
        }
        let core = crate::newland::units(level[i]);
        let class = rail_course::class(core_metres(r, g, p) - level[i]);
        if class == Some(rail_course::TUNNEL) {
            pts.push(Vec3::new(p.x, core, p.y));
            kind.push(Kind::Tunnel);
            lifted.push(0.0);
            continue;
        }
        // on the ground or over it: a cutting is drawn on the ground (the module's comment says why)
        let y = core.max(gd);
        pts.push(Vec3::new(p.x, y, p.y));
        lifted.push(y - core);
        kind.push(if class == Some(rail_course::VIADUCT) {
            Kind::Viaduct
        } else if g.water.dist(p) < 0.012 {
            Kind::Bridge
        } else if gd - core > listed {
            Kind::Cutting
        } else if y - gd > tall(0.006) {
            Kind::Embankment
        } else {
            Kind::Grade
        });
    }
    // a viaduct that comes to a river carries on over it
    for (i, j) in runs_of(n, |q| kind[q] == Kind::Bridge) {
        if (i > 0 && kind[i - 1] == Kind::Viaduct) || (j + 1 < n && kind[j + 1] == Kind::Viaduct) {
            kind[i..=j].fill(Kind::Viaduct);
        }
    }
    // the trains' level eases from a tunnel's mouth down to the formation, inside the hill
    for (i, j) in runs_of(n, |q| kind[q] == Kind::Tunnel) {
        for (mouth, inward) in [(i.checked_sub(1), true), ((j + 1 < n).then_some(j + 1), false)] {
            let Some(mouth) = mouth else { continue };
            let top = pts[mouth].y;
            for e in 0..MOUTH_EASE.min(j - i + 1) {
                let q = if inward { i + e } else { j - e };
                let t = (e + 1) as f32 / (MOUTH_EASE + 1) as f32;
                let eased = pts[q].y.max(top + (pts[q].y - top) * t);
                // (what the trains are lifted by over the simulation's level, as over a cutting)
                lifted[q] += eased - pts[q].y;
                pts[q].y = eased;
            }
        }
    }
    // a long steep bank, worked by a banking engine (or before 1850 a rope)
    let mut worked = vec![Worked::Plain; n];
    let steep: Vec<bool> = (0..n)
        .map(|q| {
            let (a, b) = (q.saturating_sub(1), (q + 1).min(n - 1));
            let run = flat[a].distance(flat[b]) * crate::newland::CELL_M;
            b > a && level[a].is_finite() && level[b].is_finite() && run > 0.0 && (level[b] - level[a]).abs() / run > BANKED
        })
        .collect();
    for (i, j) in runs_of(n, |q| steep[q]) {
        if course::length(&flat[i..=j]) >= BANKED_RUN {
            worked[i..=j].fill(if opened[(i + j) / 2] < BANKING_FROM { Worked::Rope } else { Worked::Bank });
        }
    }
    let upland = flat.iter().map(|p| r.terrain[(p.y.floor().max(0.0) as usize).min(r.h - 1) * r.w + (p.x.floor().max(0.0) as usize).min(r.w - 1)] >= 2).collect();
    Line { pts, ground, kind, worked, upland, lifted }
}
/// What stands by the lines: a winding engine house by the head of each
/// inclined plane, a banking engine's shed by the foot of each steep bank,
/// and a buffer stop at each dead end. A house or a shed stands on ground of
/// its own beside the line: clear of every line, dry, where the line runs on
/// the ground or a low bank and the ground lies near the level of the rails
/// (a little under it is made up with a stone footing). It goes to the
/// first such place, working along the incline from that end, on whichever
/// side the ground lies nearer; an incline with no such place has none.
fn stands(lines: &[Line], stops: &HashMap<usize, Stop>, g: &Ground) -> Vec<Stand> {
    use isostate_gen::rail;
    // the track above ground, in squares a tenth of a cell across
    let square = |p: Vec2| ((p.x * 10.0).floor() as i32, (p.y * 10.0).floor() as i32);
    let mut track: HashMap<(i32, i32), Vec<Vec2>> = HashMap::new();
    for line in lines {
        for (p, _) in line.pts.iter().zip(&line.kind).filter(|(_, k)| **k != Kind::Tunnel) {
            let p = Vec2::new(p.x, p.z);
            track.entry(square(p)).or_default().push(p);
        }
    }
    let fits = |st: &Stand| -> bool {
        let (bx, bz) = square(Vec2::new(st.at.x, st.at.z));
        let on_track = (-1..=1).any(|dz| (-1..=1).any(|dx| track.get(&(bx + dx, bz + dz)).is_some_and(|v| v.iter().any(|&p| stand_holds(st, p, 0.8 * HALF)))));
        let (lo, hi) = stand_ground(g, st);
        !on_track && lo > 0.03 && hi - st.at.y <= tall(STAND_SUNK) && st.at.y - lo <= tall(STAND_FOOTING) && world::water_dist(g, st.at.x, st.at.z) > 0.06
    };
    let mut out = Vec::new();
    for line in lines {
        let n = line.pts.len();
        for (i, j) in runs_of(n, |q| line.worked[q] != Worked::Plain) {
            if j - i < 12 {
                continue;
            }
            let rope = line.worked[i] == Worked::Rope;
            let what = if rope { Standing::WindingHouse } else { Standing::BankerShed };
            let back = stand_size(what).1 * 0.5 + rail::TRACK_CLEAR;
            // from a little way in from the head of an incline, or from the foot of a bank
            let up = line.pts[j].y > line.pts[i].y;
            let from_end = rope == up;
            let found = (6..(j - i) / 2 + 6).map(|d| if from_end { j - d } else { i + d }).filter(|&q| q > i && q < j).find_map(|q| {
                if !matches!(line.kind[q], Kind::Grade | Kind::Embankment) {
                    return None;
                }
                let p = line.pts[q];
                let across = side_of(line.pts[q - 1], line.pts[q + 1]);
                // its front to the track
                let stand = |side: f32| Stand { what, at: p + across * (back * side), yaw: (-across.x * side).atan2(-across.z * side) };
                let lie = |st: &Stand| (world::height_at(g, st.at.x, st.at.z) - p.y).abs();
                let (a, b) = (stand(1.0), stand(-1.0));
                let (first, second) = if lie(&a) <= lie(&b) { (a, b) } else { (b, a) };
                [first, second].into_iter().find(|st| fits(st))
            });
            out.extend(found);
        }
        for end in [0, n - 1] {
            let p = line.pts[end];
            let dead = stops.values().any(|s| s.ways == 1 && s.at.distance(Vec2::new(p.x, p.z)) < 1e-3);
            if dead && n > 2 && line.kind[end] != Kind::Tunnel {
                let inner = line.pts[if end == 0 { 1 } else { n - 2 }];
                let dir = Vec3::new(p.x - inner.x, 0.0, p.z - inner.z).normalize_or(Vec3::X);
                out.push(Stand { what: Standing::BufferStop, at: p + Vec3::Y * LIFT, yaw: (-dir.z).atan2(dir.x) });
            }
        }
    }
    out
}

/// The ground an engine house or a shed keeps: along the track, and back from it.
fn stand_size(what: Standing) -> (f32, f32) {
    use isostate_gen::rail;
    match what {
        Standing::WindingHouse => rail::WINDING_HOUSE,
        Standing::BankerShed => rail::BANKER_SHED,
        Standing::BufferStop => (0.0, 0.0),
    }
}

/// Whether a spot lies on the ground of something that stands by the line, or within `extra` of it.
fn stand_holds(st: &Stand, p: Vec2, extra: f32) -> bool {
    let (w, d) = stand_size(st.what);
    let rel = Quat::from_rotation_y(-st.yaw) * Vec3::new(p.x - st.at.x, 0.0, p.y - st.at.z);
    rel.x.abs() < 0.5 * w + extra && rel.z.abs() < 0.5 * d + extra
}

/// The lowest and the highest ground under the four corners and the middle of what stands by the line.
fn stand_ground(g: &Ground, st: &Stand) -> (f32, f32) {
    let (w, d) = stand_size(st.what);
    let q = Quat::from_rotation_y(st.yaw);
    [(0.0, 0.0), (0.5, 0.5), (0.5, -0.5), (-0.5, 0.5), (-0.5, -0.5)].into_iter().fold((f32::MAX, f32::MIN), |(lo, hi), (fx, fz)| {
        let p = st.at + q * Vec3::new(fx * w, 0.0, fz * d);
        let h = world::height_at(g, p.x, p.z);
        (lo.min(h), hi.max(h))
    })
}

static CACHE: Mutex<Option<(u64, Arc<RailYear>)>> = Mutex::new(None);

/// A number for the railways of year k that is the same in two years with the
/// same network: the track laid and being laid, cell by cell (so a live
/// game's new year is noticed too).
pub fn key(r: &Replay, k: usize) -> u64 {
    let laid = r.trans[k * r.n..(k + 1) * r.n].iter().fold(1469598103934665603u64, |h, &b| (h ^ (b & 12) as u64).wrapping_mul(1099511628211));
    // (and whether it is drawn from the simulation's rail log: a course is laid the year its
    // line is promoted, which the track being laid shows, so the network says when it changes)
    (laid ^ logged(r) as u64).wrapping_mul(1099511628211)
}

/// The railways of year k. They are strung together once and kept for as
/// long as the network stays the same, which it does for most years.
pub fn year(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> Arc<RailYear> {
    // (and the churchyards the lines go round, which a town founded or a church moved by a road changes)
    let yards = crate::scatter::kept_from_rails(r, g, cen, k).iter().fold(1469598103934665603u64, |h, y| [y.at.x, y.at.y, y.yaw, y.half, y.back, y.front].iter().fold(h, |h, v| (h ^ v.to_bits() as u64).wrapping_mul(1099511628211)));
    let key = (key(r, k) ^ ident(r, g)).wrapping_mul(1099511628211) ^ yards;
    let mut c = CACHE.lock().unwrap();
    if let Some((ckey, ry)) = c.as_ref() {
        if *ckey == key {
            return ry.clone();
        }
    }
    let ry = Arc::new(world::timed("year rails", || build_year(r, g, cen, k)));
    *c = Some((key, ry.clone()));
    ry
}

/// A place for sidings: the cell, how many, and the middle of the cell, which
/// they lie on the far side of the line from (a station stands on the near side).
pub type Sidings = (usize, usize, Vec2);

/// The track: a bed of ballast and a pair of dark rails, on the line's own
/// level everywhere it can be seen; a rope between the rails of an inclined
/// plane; a siding or two beside the line where `sidings` asks, each leaving
/// the line and coming back to it; dashed earthworks where track is being laid.
pub fn track(ry: &RailYear, g: &Ground, lk: &Look, sidings: &[Sidings]) -> Builder {
    let mut b = Builder::default();
    let (ballast, iron, build) = (*lk.rail.ballast, *lk.rail.rails, *lk.rail.earthworks);
    for &(cell, count, middle) in sidings {
        let Some(stop) = ry.stops.get(&cell) else { continue };
        // the line through the cell, and a length of it either side of where it passes
        let Some((line, i)) = ry.lines.iter().find_map(|l| l.pts.iter().position(|p| Vec2::new(p.x, p.z).distance(stop.at) < 1e-3).map(|i| (l, i))) else { continue };
        let n = line.pts.len();
        // only where the line is on the ground the whole way and runs straight enough for a
        // loop beside it: there, or a little way along from there
        let stretch = [0isize, -5, 5, -10, 10].into_iter().find_map(|shift| {
            let at = (i as isize + shift).clamp(0, n as isize - 1) as usize;
            let (lo, hi) = (at.saturating_sub(9), (at + 9).min(n - 1));
            let on_the_ground = (lo..=hi).all(|q| matches!(line.kind[q], Kind::Grade | Kind::Embankment) && line.pts[q].y - line.ground[q] <= tall(0.012));
            let flat: Vec<Vec2> = line.pts[lo..=hi].iter().map(|p| Vec2::new(p.x, p.z)).collect();
            (hi - lo >= 9 && on_the_ground && course::tightest(&flat, 2.0 * CURVE_OVER) >= SIDING_CURVE).then_some((lo, hi))
        });
        let Some((lo, hi)) = stretch else { continue };
        let across = |q: usize| side_of(line.pts[q.saturating_sub(1)], line.pts[(q + 1).min(n - 1)]);
        let a = across(i);
        let side = if Vec2::new(a.x, a.z).dot(middle - stop.at) > 0.0 { -1.0 } else { 1.0 };
        for j in 1..=count {
            let bed: Vec<Vec3> = (lo..=hi)
                .map(|q| {
                    let u = (q - lo) as f32 / (hi - lo) as f32;
                    let ease = crate::fields::smoothstep(0.0, 0.3, u) * crate::fields::smoothstep(0.0, 0.3, 1.0 - u);
                    line.pts[q] + across(q) * (side * 0.034 * j as f32 * ease) + Vec3::Y * LIFT
                })
                .collect();
            b.ribbon(&bed, 0.04, ballast);
            let top: Vec<Vec3> = bed.iter().map(|p| *p + Vec3::Y * 0.004).collect();
            b.ribbon(&top, 0.016, iron);
        }
    }
    for line in &ry.lines {
        let n = line.pts.len();
        let mut i = 0;
        while i < n {
            if line.kind[i] == Kind::Tunnel {
                i += 1;
                continue;
            }
            let mut j = i;
            while j + 1 < n && line.kind[j + 1] != Kind::Tunnel {
                j += 1;
            }
            // a step into the tunnel mouth, so that the track does not stop short of it
            let (from, to) = (i.saturating_sub(1), (j + 1).min(n - 1));
            if to > from {
                let bed: Vec<Vec3> = (from..=to).map(|q| line.pts[q] + Vec3::Y * LIFT).collect();
                b.ribbon(&bed, 0.04, ballast);
                let top: Vec<Vec3> = bed.iter().map(|p| *p + Vec3::Y * 0.004).collect();
                b.ribbon(&top, 0.016, iron);
            }
            i = j + 1;
        }
        // the rope of an inclined plane, on its rollers between the rails
        let mut i = 0;
        while i < n {
            let mut j = i;
            while j + 1 < n && line.worked[j + 1] == line.worked[i] {
                j += 1;
            }
            if line.worked[i] == Worked::Rope && j > i {
                let rope: Vec<Vec3> = (i..=j).filter(|&q| line.kind[q] != Kind::Tunnel).map(|q| line.pts[q] + Vec3::Y * (LIFT + 0.0055)).collect();
                b.ribbon(&rope, 0.005, *lk.rail.rope);
            }
            i = j + 1;
        }
    }
    // (cut into dashes already, `dashes`)
    for &(a, c) in &ry.building {
        let pts = [a, c].map(|p| Vec3::new(p.x, world::height_at(g, p.x, p.y).max(0.0) + 0.014, p.y));
        b.ribbon(&pts, 0.03, build);
    }
    b
}

/// Paths for the trains, along the track at its own level (through the
/// tunnels too, where the hill hides them).
pub fn train_paths(ry: &RailYear) -> Vec<TrainPath> {
    let mut out = Vec::new();
    for line in &ry.lines {
        let pts: Vec<Vec3> = line.pts.iter().map(|p| *p + Vec3::Y * (LIFT + 0.004)).collect();
        let mut cum = vec![0.0];
        for i in 1..pts.len() {
            cum.push(cum[i - 1] + pts[i].distance(pts[i - 1]));
        }
        let len = *cum.last().unwrap_or(&0.0);
        if len > 2.0 {
            out.push(TrainPath { pts, cum, len, cells: Vec::new() });
        }
    }
    out
}

fn side_of(a: Vec3, b: Vec3) -> Vec3 {
    let d = Vec3::new(b.x - a.x, 0.0, b.z - a.z).normalize_or(Vec3::X);
    Vec3::new(-d.z, 0.0, d.x)
}

/// The solid works along the line: banks, viaducts and bridges, the portals
/// of the tunnels and the footings of what stands by the line. They are kept
/// with the lines, in the look they were first asked for in: the look does
/// not change in a run.
pub fn structures(ry: &RailYear, g: &Ground, lk: &Look) -> Builder {
    ry.works.get_or_init(|| world::timed("year rail works", || build_structures(ry, g, lk))).clone()
}

/// What stands by the line (the winding engine houses, the banking engines'
/// sheds, the buffer stops), and the smoke of the winding engines.
// (task B, one scale of detail: these are buildings of the generators' kit and take their
// level from the camera as every building does, so they are built with the year's scenery
// and not kept with the line's own works)
pub fn standing(ry: &RailYear, lod: &crate::scatter::Lod, lk: &Look, solid: &mut Builder, smoke: &mut Builder) {
    use isostate_gen::{rail, Site};
    for st in &ry.stands {
        let (site, detail) = (Site::level(st.at, st.yaw), lod.at(st.at.x, st.at.z));
        match st.what {
            Standing::WindingHouse => rail::winding_house(solid, smoke, &site, detail, lk),
            Standing::BankerShed => rail::banker_shed(solid, &site, detail, lk),
            Standing::BufferStop => rail::buffer_stop(solid, &site, detail, lk),
        }
    }
}

/// The runs of points along a line that `pick` holds for.
pub(crate) fn runs_of(n: usize, pick: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        if !pick(i) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < n && pick(j + 1) {
            j += 1;
        }
        out.push((i, j));
        i = j + 1;
    }
    out
}

fn build_structures(ry: &RailYear, g: &Ground, lk: &Look) -> Builder {
    let mut b = Builder::default();
    let grass = *lk.rail.bank_grass;
    let grass_dark = *lk.rail.bank_grass_shade;
    let stone = *lk.rail.stone;
    let brick = *lk.rail.viaduct_brick;
    let height = |x: f32, z: f32| world::height_at(g, x, z);
    for line in &ry.lines {
        let n = line.pts.len();
        if n < 2 {
            continue;
        }
        let dir_at = |i: usize| -> Vec3 { side_of(line.pts[i.saturating_sub(1)], line.pts[(i + 1).min(n - 1)]) };
        // banks: earth under the bed wherever the ground falls away from it, on either side,
        // sloping down to the ground. Each side of each point: the foot of the slope, and how
        // far the ground there lies under the bed.
        let feet: Vec<[(Vec3, f32); 2]> = (0..n)
            .map(|i| {
                let (p, s) = (line.pts[i], dir_at(i));
                [1.0f32, -1.0].map(|side| {
                    let near = p + s * ((HALF + 0.01) * side);
                    let mut drop = (p.y - height(near.x, near.z)).max(0.0);
                    let mut foot = near;
                    // on a hillside the foot is further down than the edge of the bed is
                    for _ in 0..2 {
                        foot = p + s * ((HALF + bank_reach(drop) + 0.01) * side);
                        drop = (p.y - height(foot.x, foot.z)).max(0.0);
                    }
                    (Vec3::new(foot.x, height(foot.x, foot.z) - 0.006, foot.z), drop)
                })
            })
            .collect();
        for i in 0..n - 1 {
            let (k0, k1) = (line.kind[i], line.kind[i + 1]);
            // (a cutting along a hillside is a bank on its low side)
            let open = |k: Kind| k == Kind::Grade || k == Kind::Embankment || k == Kind::Cutting;
            if !(open(k0) || open(k1)) || k0 == Kind::Tunnel || k1 == Kind::Tunnel || k0 == Kind::Bridge || k1 == Kind::Bridge {
                continue;
            }
            let (p0, p1) = (line.pts[i], line.pts[i + 1]);
            let (s0, s1) = (dir_at(i), dir_at(i + 1));
            let mut any = false;
            for (j, side) in [1.0f32, -1.0].into_iter().enumerate() {
                let ((g0, d0), (g1, d1)) = (feet[i][j], feet[i + 1][j]);
                if d0 <= tall(0.006) && d1 <= tall(0.006) {
                    continue;
                }
                any = true;
                let t0 = p0 + s0 * (HALF * side);
                let t1 = p1 + s1 * (HALF * side);
                // by the sea the bank is faced with stone (task D: in a token of its own, which
                // winter frosts as it does the grass banks; in the viaducts' stone it took snow,
                // a white slab along the shore)
                let sea_wall = g0.y < 0.03;
                let pitching = *lk.rail.sea_wall;
                // and on the high fells it is of broken rock, where no grass grows
                let high = ((crate::newland::ruled(p0.y) - 1.2) / 0.5).clamp(0.0, 1.0);
                let lit = (side > 0.0) == ((s0.x - s0.z) > 0.0);
                let col = if sea_wall {
                    if side > 0.0 { pitching } else { shade(pitching, 0.85) }
                } else {
                    crate::meshkit::lerp(if lit { grass } else { grass_dark }, if lit { *lk.rail.bank_scree } else { shade(*lk.rail.bank_scree, 0.86) }, high)
                };
                if side > 0.0 {
                    b.quad(t0, g0, g1, t1, col);
                } else {
                    b.quad(t1, g1, g0, t0, col);
                }
            }
            if any {
                // the top of the bank, under the ballast
                let (a0, a1) = (p0 + s0 * HALF, p1 + s1 * HALF);
                let (c0, c1) = (p0 - s0 * HALF, p1 - s1 * HALF);
                b.quad(a0, a1, c1, c0, *lk.rail.bank_top);
            }
        }
        // cuttings: the line is drawn on the ground, and its cut faces either side of it, bare
        // earth going to grass, from the edge of the bed out as far as a bank of the cutting's
        // depth would reach
        for i in 0..n - 1 {
            if line.kind[i] != Kind::Cutting && line.kind[i + 1] != Kind::Cutting {
                continue;
            }
            let (p0, p1) = (line.pts[i], line.pts[i + 1]);
            let (s0, s1) = (dir_at(i), dir_at(i + 1));
            let (r0, r1) = (bank_reach(line.lifted[i]), bank_reach(line.lifted[i + 1]));
            for side in [1.0f32, -1.0] {
                let (t0, t1) = (p0 + s0 * (HALF * side) + Vec3::Y * 0.003, p1 + s1 * (HALF * side) + Vec3::Y * 0.003);
                let (e0, e1) = (p0 + s0 * ((HALF + r0) * side), p1 + s1 * ((HALF + r1) * side));
                let (e0, e1) = (Vec3::new(e0.x, height(e0.x, e0.z).max(t0.y) + 0.004, e0.z), Vec3::new(e1.x, height(e1.x, e1.z).max(t1.y) + 0.004, e1.z));
                let lit = (side > 0.0) == ((s0.x - s0.z) > 0.0);
                let face = crate::meshkit::lerp(if lit { grass } else { grass_dark }, if lit { *lk.rail.bank_scree } else { shade(*lk.rail.bank_scree, 0.86) }, 0.55);
                if side > 0.0 {
                    b.quad(t0, e0, e1, t1, face);
                } else {
                    b.quad(t1, e1, e0, t0, face);
                }
            }
        }
        // viaducts: piers and arches, a parapet along the top, an abutment at each end; of stone
        // in the hills and of brick in the low country, as the houses there are
        for (i, j) in runs_of(n, |q| line.kind[q] == Kind::Viaduct) {
            viaduct(&mut b, line, i, j, g, if line.upland[(i + j) / 2] { stone } else { brick });
        }
        // an iron girder bridge over each river, from bank to bank
        for (i, j) in runs_of(n, |q| line.kind[q] == Kind::Bridge) {
            let (a, c) = (line.pts[i.saturating_sub(1)], line.pts[(j + 1).min(n - 1)]);
            girder_bridge(&mut b, lk, a, c, g);
        }
        // tunnels: a portal at each mouth, half a step into the hill from the last point
        // outside it and at that point's level, facing out along the line. (The core tunnels
        // only under some 37 m of ground or more, so no tunnel is roofed over as the viewer's
        // own shallow ones were.)
        for (i, j) in runs_of(n, |q| line.kind[q] == Kind::Tunnel) {
            for (inside, outside) in [(i, i.checked_sub(1)), (j, (j + 1 < n).then_some(j + 1))] {
                let Some(outside) = outside else { continue };
                let (p, q) = (line.pts[outside], line.pts[inside]);
                let out_dir = Vec3::new(p.x - q.x, 0.0, p.z - q.z).normalize_or(Vec3::X);
                let mouth = Vec3::new(0.5 * (p.x + q.x), p.y, 0.5 * (p.z + q.z));
                portal(&mut b, mouth, out_dir, stone, *lk.rail.tunnel_mouth, true);
            }
        }
    }
    // an engine house or a shed by the line, on ground that falls away, stands on a stone footing
    for st in ry.stands.iter().filter(|st| st.what != Standing::BufferStop) {
        let (w, d) = stand_size(st.what);
        let low = stand_ground(g, st).0;
        if st.at.y - low > 0.004 {
            b.block(Vec3::new(st.at.x, low - 0.01, st.at.z), w + 0.006, d + 0.006, st.at.y - low + 0.01, st.yaw, shade(stone, 0.92), Some(*lk.rail.bank_top), 0.0);
        }
    }
    b
}

/// A run of arches carrying the line from point i to point j, with an
/// abutment at each end where it meets the bank or the ground.
fn viaduct(b: &mut Builder, line: &Line, i: usize, j: usize, g: &Ground, col: [f32; 4]) {
    let dark = shade(col, 0.7);
    let span = 0.055;
    // spread the piers evenly along the run
    let mut s = vec![0f32];
    for q in i..j {
        s.push(s[s.len() - 1] + line.pts[q].distance(line.pts[q + 1]));
    }
    let total = *s.last().unwrap();
    if total < 1e-4 {
        return;
    }
    let count = ((total / span).round() as usize).max(1);
    let at = |t: f32| -> (Vec3, Vec3) {
        let q = s.partition_point(|&x| x < t).clamp(1, s.len() - 1);
        let f = ((t - s[q - 1]) / (s[q] - s[q - 1]).max(1e-6)).clamp(0.0, 1.0);
        let (a, c) = (line.pts[i + q - 1], line.pts[i + q]);
        (a + (c - a) * f, Vec3::new(c.x - a.x, 0.0, c.z - a.z).normalize_or(Vec3::X))
    };
    let width = 0.05;
    for p in 0..=count {
        let (pt, dir) = at(total * p as f32 / count as f32);
        let ground = world::height_at(g, pt.x, pt.z).min(pt.y) - 0.02;
        let yaw = (-dir.z).atan2(dir.x);
        let h = pt.y - ground;
        if p == 0 || p == count {
            // an abutment: a solid block as wide as the bank's top, into which the bank runs
            b.block(Vec3::new(pt.x, ground, pt.z), 0.03, width + 0.014, h + 0.006, yaw, col, Some(shade(col, 1.06)), 0.0);
            continue;
        }
        // a pier, a little wider at the foot
        b.block(Vec3::new(pt.x, ground, pt.z), 0.014, width + 0.006, h - 0.012, yaw, col, None, 0.0);
        b.block(Vec3::new(pt.x, ground, pt.z), 0.02, width + 0.012, (0.25 * h).min(0.03), yaw, dark, Some(dark), 0.0);
    }
    // the deck, its parapets, and an arch between each pair of piers
    for p in 0..count {
        let (a, da) = at(total * p as f32 / count as f32);
        let (c, dc) = at(total * (p + 1) as f32 / count as f32);
        let (sa, sc) = (Vec3::new(-da.z, 0.0, da.x), Vec3::new(-dc.z, 0.0, dc.x));
        let hw = width * 0.5;
        // deck slab
        let (a0, a1, c0, c1) = (a + sa * hw, a - sa * hw, c + sc * hw, c - sc * hw);
        b.quad(a0, c0, c1, a1, col);
        // the face of the arch on each side: the spandrel over a round opening
        let rise = 0.6 * (a.distance(c) * 0.5).min((a.y - world::height_at(g, a.x, a.z)).max(0.01));
        let segs = 6;
        for (side, s_a, s_c) in [(1.0f32, sa, sc), (-1.0, -sa, -sc)] {
            let fa = a + s_a * hw;
            let fc = c + s_c * hw;
            let spring_y = fa.y.min(fc.y) - 0.012 - rise;
            for k in 0..segs {
                let (t0, t1) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32);
                let arch = |t: f32| -> Vec3 {
                    let x = fa + (fc - fa) * t;
                    let curve = (std::f32::consts::PI * t).sin();
                    Vec3::new(x.x, spring_y + rise * curve, x.z)
                };
                let (u0, u1) = (fa + (fc - fa) * t0, fa + (fc - fa) * t1);
                let (l0, l1) = (arch(t0), arch(t1));
                let c_side = if side > 0.0 { col } else { shade(col, 0.88) };
                if side > 0.0 {
                    b.quad(u0, l0, l1, u1, c_side);
                } else {
                    b.quad(u1, l1, l0, u0, c_side);
                }
            }
            // the parapet
            if side > 0.0 {
                b.quad(fa, fc, fc + Vec3::Y * 0.01, fa + Vec3::Y * 0.01, shade(col, 1.06));
            } else {
                b.quad(fc, fa, fa + Vec3::Y * 0.01, fc + Vec3::Y * 0.01, shade(col, 1.06));
            }
        }
        // the soffit, the underside of the arch
        for k in 0..segs {
            let (t0, t1) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32);
            let point = |t: f32, s: f32| -> Vec3 {
                let fa = a + sa * (hw * s);
                let fc = c + sc * (hw * s);
                let x = fa + (fc - fa) * t;
                let spring_y = (a.y.min(c.y)) - 0.012 - rise;
                Vec3::new(x.x, spring_y + rise * (std::f32::consts::PI * t).sin(), x.z)
            };
            b.quad(point(t0, -1.0), point(t1, -1.0), point(t1, 1.0), point(t0, 1.0), dark);
        }
    }
}

/// A tunnel portal: a stone face across the line with a dark arch, and (with
/// `wings`) wing walls stepping back into the hillside.
fn portal(b: &mut Builder, p: Vec3, out: Vec3, stone: [f32; 4], dark: [f32; 4], wings: bool) {
    let yaw = (-out.z).atan2(out.x);
    let q = Quat::from_rotation_y(yaw);
    let at = |x: f32, y: f32, z: f32| p + q * Vec3::new(x, y, z);
    // the face, a slab standing across the line
    b.block(at(0.0, -0.02, 0.0), 0.016, 0.085, 0.095, yaw, stone, Some(shade(stone, 1.05)), 0.0);
    // the dark mouth of the tunnel on the outer face
    let (w, h) = (0.022, 0.056);
    let face = 0.0081;
    let segs = 6;
    for k in 0..segs {
        let (a0, a1) = (k as f32 / segs as f32 * std::f32::consts::PI, (k + 1) as f32 / segs as f32 * std::f32::consts::PI);
        let pt = |a: f32| at(face, h - w + w * a.sin(), w * a.cos());
        b.tri(at(face, 0.0, 0.0), pt(a1), pt(a0), dark);
    }
    b.quad(at(face, 0.0, w), at(face, 0.0, -w), at(face, h - w, -w), at(face, h - w, w), dark);
    // a coping along the top and wing walls either side
    b.block(at(0.0, 0.075, 0.0), 0.024, 0.095, 0.008, yaw, shade(stone, 0.9), Some(shade(stone, 1.1)), 0.0);
    for side in [-1.0f32, 1.0].into_iter().filter(|_| wings) {
        b.block(at(0.012, -0.02, 0.05 * side), 0.03, 0.012, 0.062, yaw + 0.5 * side, stone, Some(stone), 0.0);
    }
}

/// An iron girder bridge carrying the line over a river from `a` to `c`, on
/// stone abutments that stand on the banks, with a pier in the water where
/// the river is wide.
fn girder_bridge(b: &mut Builder, lk: &Look, a: Vec3, c: Vec3, g: &Ground) {
    let along = Vec3::new(c.x - a.x, 0.0, c.z - a.z);
    let span = along.length() + 0.012;
    let along = along.normalize_or(Vec3::X);
    let centre = (a + c) * 0.5 + Vec3::Y * 0.006;
    let yaw = (-along.z).atan2(along.x);
    let q = Quat::from_rotation_y(yaw);
    let at = |x: f32, y: f32, z: f32| centre + q * Vec3::new(x, y, z);
    let iron = *lk.rail.girder;
    let stone = *lk.rail.stone;
    let half = span * 0.5;
    // the deck and two plate girders either side
    b.block(at(0.0, -0.008, 0.0), span, 0.048, 0.008, yaw, iron, Some(shade(iron, 1.2)), 0.0);
    for side in [-1.0f32, 1.0] {
        b.block(at(0.0, -0.008, 0.026 * side), span, 0.005, 0.022, yaw, iron, Some(iron), 0.0);
    }
    // abutments down to the banks, and a pier in the middle of a long span
    let mut stands = vec![-1.0f32, 1.0];
    if span > 0.14 {
        stands.push(0.0);
    }
    for end in stands {
        let e = at(end * half, 0.0, 0.0);
        let ground = world::height_at(g, e.x, e.z) - 0.02;
        let h = (centre.y - 0.008 - ground).max(0.01);
        b.block(Vec3::new(e.x, ground, e.z), if end == 0.0 { 0.014 } else { 0.024 }, 0.062, h, yaw, stone, Some(stone), 0.0);
    }
}

// ------------------------------------------------------------------ the check

/// What the check found in one year's railway.
#[derive(Default, Debug)]
pub struct Checked {
    pub lines: usize,
    pub km: f32,
    /// the largest change of level from one point to the next beyond what the gradient allows
    pub step: (f32, f32, f32),
    /// the largest difference of level between lines where they meet
    pub meet: (f32, f32, f32),
    /// the steepest ordinary track, and the steepest incline or bank
    pub steepest: (f32, f32, f32),
    pub steepest_incline: (f32, f32, f32),
    /// the highest the line stands over the ground
    pub tallest: (f32, f32, f32),
    /// the deepest the line lies under the ground outside a tunnel
    pub buried: (f32, f32, f32),
    /// the furthest a train's path lies from the level of the drawn track
    pub train_off: (f32, f32, f32),
    /// how far over the ground the highest dead end of a line is
    pub end_off: (f32, f32, f32),
    pub viaducts: usize,
    pub viaduct_cells: f32,
    pub tunnels: usize,
    pub tunnel_cells: f32,
    pub longest_tunnel: (f32, f32, f32),
    /// line in a cutting, drawn on the ground over the simulation's level, and the most it is
    /// drawn over it there
    pub cutting_cells: f32,
    pub lifted: (f32, f32, f32),
    /// the steepest the simulation's own formation climbs from one point to the next, where the
    /// line is drawn from its levels
    pub steepest_core: (f32, f32, f32),
    pub inclines: usize,
    pub incline_cells: f32,
    /// the tightest curve of any line, as one over its radius, and how many curves are
    /// tighter than a train can take (`TIGHT`)
    pub curve: (f32, f32, f32),
    pub hooks: usize,
    /// the furthest the track stands over the ground where it is drawn as a tunnel
    pub tunnel_in_air: (f32, f32, f32),
    /// what stands by the line (engine houses and sheds): how many, the furthest the ground
    /// under one lies from the rails beside it, and how many stand on a line
    pub stands: usize,
    pub stand_off: (f32, f32, f32),
    pub stands_on_track: usize,
}

/// Walk every line of a year and measure how well it holds together.
pub fn check(ry: &RailYear, g: &Ground) -> Checked {
    let bank = bank_rise();
    let mut c = Checked { lines: ry.lines.len(), ..Checked::default() };
    let worst = |slot: &mut (f32, f32, f32), v: f32, p: Vec3| {
        if v > slot.0 {
            *slot = (v, p.x, p.z);
        }
    };
    let trains: HashMap<(i32, i32), f32> = train_paths(ry).iter().flat_map(|t| t.pts.iter().map(|p| (((p.x * 1000.0).round() as i32, (p.z * 1000.0).round() as i32), p.y))).collect();
    let mut ends: HashMap<(i32, i32), Vec<(f32, Vec3, f32)>> = HashMap::new();
    for line in &ry.lines {
        let n = line.pts.len();
        for i in 0..n {
            let p = line.pts[i];
            if line.kind[i] != Kind::Tunnel {
                worst(&mut c.tallest, p.y - line.ground[i], p);
                worst(&mut c.buried, line.ground[i] - p.y, p);
            } else {
                worst(&mut c.tunnel_in_air, p.y - line.ground[i], p);
            }
            if let Some(&y) = trains.get(&((p.x * 1000.0).round() as i32, (p.z * 1000.0).round() as i32)) {
                worst(&mut c.train_off, (y - (p.y + LIFT + 0.004)).abs(), p);
            }
            if i == 0 {
                continue;
            }
            let q = line.pts[i - 1];
            let ds = Vec2::new(p.x - q.x, p.z - q.z).length().max(1e-6);
            c.km += ds * 2.0;
            let plain = line.worked[i] == Worked::Plain && line.worked[i - 1] == Worked::Plain;
            // (the drawn track where it can be seen; a tunnel's is the trains' level, hidden)
            let seen = line.kind[i] != Kind::Tunnel && line.kind[i - 1] != Kind::Tunnel;
            let grad = (p.y - q.y).abs() / ds;
            if seen {
                worst(if plain { &mut c.steepest } else { &mut c.steepest_incline }, grad, p);
            }
            // the level it is laid at, under what is drawn over a cutting
            let (zp, zq) = (p.y - line.lifted[i], q.y - line.lifted[i - 1]);
            worst(&mut c.steepest_core, (zp - zq).abs() / ds, p);
            worst(&mut c.step, (zp - zq).abs() - bank * ds, p);
            if !plain {
                c.incline_cells += ds;
            }
            match line.kind[i] {
                Kind::Viaduct => c.viaduct_cells += ds,
                Kind::Tunnel => c.tunnel_cells += ds,
                Kind::Cutting => {
                    c.cutting_cells += ds;
                    worst(&mut c.lifted, line.lifted[i], p);
                }
                _ => {}
            }
        }
        c.viaducts += runs_of(n, |q| line.kind[q] == Kind::Viaduct).len();
        for (i, j) in runs_of(n, |q| line.kind[q] == Kind::Tunnel) {
            c.tunnels += 1;
            let len: f32 = (i..j).map(|q| line.pts[q].distance(line.pts[q + 1])).sum();
            worst(&mut c.longest_tunnel, len, line.pts[i]);
        }
        c.inclines += runs_of(n, |q| line.worked[q] != Worked::Plain).len();
        let flat: Vec<Vec2> = line.pts.iter().map(|p| Vec2::new(p.x, p.z)).collect();
        let radii = course::radii(&flat, CURVE_OVER);
        for (i, &r) in radii.iter().enumerate() {
            worst(&mut c.curve, 1.0 / r, line.pts[i]);
        }
        c.hooks += runs_of(n, |q| radii[q] < TIGHT).len();
        for i in [0, n - 1] {
            let p = line.pts[i];
            ends.entry(((p.x * 1000.0).round() as i32, (p.z * 1000.0).round() as i32)).or_default().push((p.y, p, line.ground[i]));
        }
    }
    for v in ends.values() {
        let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(lo, hi), e| (lo.min(e.0), hi.max(e.0)));
        worst(&mut c.meet, hi - lo, v[0].1);
        if v.len() == 1 {
            worst(&mut c.end_off, (v[0].0 - v[0].2).abs(), v[0].1);
        }
    }
    for st in ry.stands.iter().filter(|st| st.what != Standing::BufferStop) {
        c.stands += 1;
        let (lo, hi) = stand_ground(g, st);
        worst(&mut c.stand_off, (st.at.y - lo).max(hi - st.at.y), st.at);
        if ry.lines.iter().any(|line| line.pts.iter().zip(&line.kind).any(|(p, k)| *k != Kind::Tunnel && stand_holds(st, Vec2::new(p.x, p.z), 0.8 * HALF))) {
            c.stands_on_track += 1;
        }
    }
    c
}

/// How much the ground under the year's lines rises and falls beyond what
/// the steepest bank climbs (1 in 37.7), in all (in the viewer's heights), and
/// the length of line over ground that steep, in cells. It is what the
/// viaducts, tunnels, banks and cuttings have to make up between them, so it
/// says how hard a country the lines were given to cross, whatever the
/// formation then made of it. The ground is looked at every tenth of a cell
/// along each line (200 m).
pub fn beyond_the_gradient(ry: &RailYear, _g: &Ground) -> (f32, f32) {
    let ruling = bank_rise();
    let (mut beyond, mut over) = (0.0, 0.0);
    for line in &ry.lines {
        let every = (0.1 / STEP).round() as usize;
        let mut q = 0;
        while q + every < line.pts.len() {
            let run: f32 = (q..q + every).map(|i| Vec2::new(line.pts[i + 1].x - line.pts[i].x, line.pts[i + 1].z - line.pts[i].z).length()).sum();
            let more = (line.ground[q + every] - line.ground[q]).abs() - ruling * run;
            if more > 0.0 {
                beyond += more;
                over += run;
            }
            q += every;
        }
    }
    (beyond, over)
}

/// A stretch of line that stands over the sea, a tideway or a lake.
#[derive(Clone, Copy, Debug)]
pub struct OverWater {
    /// which of the year's lines
    pub line: usize,
    pub from: Vec3,
    pub to: Vec3,
    /// its length, in cells
    pub cells: f32,
    /// whether the cells it lies in have dry ground between its two ends, so that it need not have been
    pub way_round: bool,
}

/// Every stretch of the year's lines that stands over standing water (the
/// sea, a tideway, a lake; not a river, which a line must cross somewhere)
/// outside a tunnel, and whether each need have: whether a way lies from its
/// one dry end to its other over dry ground, inside the cells of the map the
/// stretch and its two ends lie in, and within the room a line has about the
/// cells it passes (four squares, 500 m: a way round further out is none the
/// line could have taken). Ground is dry here above the tide's beach, looked
/// at every sixteenth of a cell (125 m), which is room for a line.
pub fn over_water(ry: &RailYear, g: &Ground) -> Vec<OverWater> {
    const FINE: i32 = 16;
    const MARGIN: i32 = 4;
    let square = |p: Vec3| ((p.x * FINE as f32).floor() as i32, (p.z * FINE as f32).floor() as i32);
    let dry = |s: (i32, i32)| world::height_at(g, (s.0 as f32 + 0.5) / FINE as f32, (s.1 as f32 + 0.5) / FINE as f32) >= 0.022;
    // the cells the lines pass, and the room about them (where no cell is told, the cells alone)
    let own: HashSet<(i32, i32)> = ry.stops.keys().map(|&c| ((c % g.w) as i32, (c / g.w) as i32)).collect();
    let margin = MARGIN;
    let in_room = |s: (i32, i32)| {
        let c = (s.0.div_euclid(FINE), s.1.div_euclid(FINE));
        own.is_empty()
            || (-1..=1).any(|dz| {
                (-1..=1).any(|dx| {
                    let o = (c.0 + dx, c.1 + dz);
                    own.contains(&o) && s.0 >= o.0 * FINE - margin && s.0 < (o.0 + 1) * FINE + margin && s.1 >= o.1 * FINE - margin && s.1 < (o.1 + 1) * FINE + margin
                })
            })
    };
    let mut out = Vec::new();
    for (li, line) in ry.lines.iter().enumerate() {
        let n = line.pts.len();
        let wet: Vec<bool> = (0..n).map(|q| line.kind[q] != Kind::Tunnel && world::height_at(g, line.pts[q].x, line.pts[q].z) < 0.0).collect();
        for (i, j) in runs_of(n, |q| wet[q]) {
            let (a, b) = (i.saturating_sub(1), (j + 1).min(n - 1));
            let cells: f32 = (a..b).map(|q| Vec2::new(line.pts[q + 1].x - line.pts[q].x, line.pts[q + 1].z - line.pts[q].z).length()).sum();
            // the cells of the map it lies in, and a way over dry squares within them from the
            // dry ground by its one end to the dry ground by its other
            let within: HashSet<(i32, i32)> = (a..=b).map(|q| (line.pts[q].x.floor() as i32, line.pts[q].z.floor() as i32)).collect();
            let open = |s: (i32, i32)| within.contains(&(s.0.div_euclid(FINE), s.1.div_euclid(FINE))) && in_room(s) && dry(s);
            let about = |p: Vec3| -> Vec<(i32, i32)> {
                let s = square(p);
                (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (s.0 + dx, s.1 + dz))).filter(|&s| open(s)).collect()
            };
            let goal: HashSet<(i32, i32)> = about(line.pts[b]).into_iter().collect();
            let mut queue: VecDeque<(i32, i32)> = about(line.pts[a]).into();
            let mut seen: HashSet<(i32, i32)> = queue.iter().copied().collect();
            let mut way_round = false;
            while let Some(s) = queue.pop_front() {
                if goal.contains(&s) {
                    way_round = true;
                    break;
                }
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let next = (s.0 + dx, s.1 + dz);
                    if open(next) && seen.insert(next) {
                        queue.push_back(next);
                    }
                }
            }
            out.push(OverWater { line: li, from: line.pts[i], to: line.pts[j], cells, way_round });
        }
    }
    out
}

/// `ISOSTATE_RAIL_SECTION=FILE.png,X,Z` (beside `ISOSTATE_RAIL_CHECK=list`):
/// draw the long section of the line that passes nearest the spot X,Z of the
/// map: the ground under it in green, with the line over it in the colour of
/// what it stands on (black on the ground, brown on a bank, grey in a cutting
/// (drawn on the ground), red on a viaduct, blue on a girder bridge, white in
/// a tunnel, yellow where it is worked as a bank), with the simulation's level
/// in a thin dark line under a cutting, a tick where it passes each cell, and a grey rule every 0.1 of
/// height. A point of the line is a pixel across, and heights are drawn four
/// times their length, so a slope looks four times as steep as it is.
fn section(ry: &RailYear) {
    let Ok(asked) = std::env::var("ISOSTATE_RAIL_SECTION") else { return };
    let parts: Vec<&str> = asked.split(',').collect();
    let (Some(path), Some(x), Some(z)) = (parts.first(), parts.get(1).and_then(|v| v.parse::<f32>().ok()), parts.get(2).and_then(|v| v.parse::<f32>().ok())) else {
        eprintln!("ISOSTATE_RAIL_SECTION wants FILE.png,X,Z");
        return;
    };
    let near = |line: &Line| line.pts.iter().map(|p| (p.x - x).hypot(p.z - z)).fold(f32::MAX, f32::min);
    let Some((li, line)) = ry.lines.iter().enumerate().min_by(|a, b| near(a.1).total_cmp(&near(b.1))) else { return };
    let n = line.pts.len();
    let (lo, hi) = (0..n).fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(line.ground[q]).min(line.pts[q].y - line.lifted[q]), hi.max(line.ground[q]).max(line.pts[q].y)));
    // a point is STEP of a cell long and a pixel wide: heights at four times that
    let scale = 4.0 / STEP;
    let (w, h) = (n, (((hi - lo) + 0.1) * scale) as usize + 1);
    let row = |v: f32| (((hi + 0.05 - v) * scale) as usize).min(h - 1);
    let mut rgb = vec![235u8; w * h * 3];
    let mut put = |x: usize, y: usize, c: [u8; 3]| rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&c);
    for q in 0..n {
        for y in 0..h {
            let v = hi + 0.05 - y as f32 / scale;
            if y >= row(line.ground[q]) {
                put(q, y, [120, 170, 95]);
            } else if (v / 0.1).floor() != ((v - 1.0 / scale) / 0.1).floor() {
                put(q, y, [200, 200, 200]);
            }
        }
        let c = match line.kind[q] {
            _ if line.worked[q] != Worked::Plain && line.kind[q] != Kind::Tunnel => [240, 215, 25],
            Kind::Grade => [15, 15, 15],
            Kind::Embankment => [115, 70, 30],
            Kind::Cutting => [150, 150, 150],
            Kind::Viaduct => [230, 25, 25],
            Kind::Bridge => [25, 65, 240],
            Kind::Tunnel => [255, 255, 255],
        };
        let y = row(line.pts[q].y);
        for dy in 0..3 {
            put(q, (y + dy).saturating_sub(1).min(h - 1), c);
        }
        if line.lifted[q] > 0.0 {
            put(q, row(line.pts[q].y - line.lifted[q]), [60, 60, 60]);
        }
        if ry.stops.values().any(|s| s.at.distance(Vec2::new(line.pts[q].x, line.pts[q].z)) < 1e-3) {
            for y in 0..8 {
                put(q, y, [30, 30, 200]);
            }
        }
    }
    // three pixels to each, so that it can be read
    let big: Vec<u8> = (0..h * 3).flat_map(|y| (0..w * 3).map(move |x| (x / 3, y / 3))).flat_map(|(x, y)| rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].to_vec()).collect();
    match crate::plan::write_picture(path, w * 3, h * 3, &big) {
        Ok(()) => eprintln!("wrote the section of line {li}, from {:.1},{:.1} to {:.1},{:.1}, {n} points, heights {lo:.3} to {hi:.3}, to {path}", line.pts[0].x, line.pts[0].z, line.pts[n - 1].x, line.pts[n - 1].z),
        Err(e) => eprintln!("cannot write {path}: {e}"),
    }
}

/// With ISOSTATE_RAIL_CHECK set, walk every line of every tenth year (and the
/// last) and say how well the railway holds together (`check`). Then stop.
/// ISOSTATE_RAIL_CHECK=list also names the inclines, the viaducts and the
/// tunnels of the last year, for pointing a camera at them.
pub fn maybe_check(r: &Replay, g: &Ground) -> bool {
    let Some(how) = std::env::var_os("ISOSTATE_RAIL_CHECK") else { return false };
    let cen = crate::network::centres(r);
    let last = r.filled.clamp(1, r.ny) - 1;
    let mut years: Vec<usize> = (0..=last).filter(|k| (r.y0 + *k as i32) % 10 == 0).collect();
    if years.last() != Some(&last) {
        years.push(last);
    }
    let t0 = std::time::Instant::now();
    for &k in &years {
        let ry = year(r, g, &cen, k);
        if ry.lines.is_empty() {
            continue;
        }
        let c = check(&ry, g);
        let at = |s: (f32, f32, f32)| format!("{:.3} at {:.1},{:.1}", s.0, s.1, s.2);
        eprintln!(
            "rail check {}: {} lines, {:.0} km; step along a line {}; step where lines meet {}; steepest {}; steepest incline {}; highest over the ground {}; deepest under it outside a tunnel {}; trains off the track's level {}; a dead end off the ground {}; {} viaducts ({:.1} cells), {} tunnels ({:.1} cells, the longest {}; in a tunnel yet over the ground {}), {} inclines and banks ({:.1} cells); the tightest curve has a radius of {:.3} at {:.1},{:.1}, {} curves tighter than {TIGHT}; {} engine houses and sheds, {} of them on a line, the ground furthest from the rails {}",
            r.y0 + k as i32, c.lines, c.km, at(c.step), at(c.meet), at(c.steepest), at(c.steepest_incline), at(c.tallest), at(c.buried), at(c.train_off), at(c.end_off), c.viaducts, c.viaduct_cells, c.tunnels, c.tunnel_cells, at(c.longest_tunnel), at(c.tunnel_in_air), c.inclines, c.incline_cells, 1.0 / c.curve.0.max(1e-6), c.curve.1, c.curve.2, c.hooks, c.stands, c.stands_on_track, at(c.stand_off)
        );
        // the same in metres and km, as the simulation's measure is read (docs/rules/railways.md)
        let one_in = |rise: f32| crate::newland::CELL_M / as_metres(rise).max(1e-3);
        eprintln!(
            "rail check {}, in metres: {:.0} km on viaducts, the tallest {:.0} m over the ground at {:.1},{:.1}; {:.0} km in tunnels; {:.0} km in cuttings drawn on the ground, up to {:.0} m over the simulation's level at {:.1},{:.1}; the steepest track drawn 1 in {:.1} at {:.1},{:.1} (where it can be seen), the steepest of the level it is laid at 1 in {:.1} at {:.1},{:.1}",
            r.y0 + k as i32,
            c.viaduct_cells * 2.0,
            as_metres(c.tallest.0),
            c.tallest.1,
            c.tallest.2,
            c.tunnel_cells * 2.0,
            c.cutting_cells * 2.0,
            as_metres(c.lifted.0),
            c.lifted.1,
            c.lifted.2,
            one_in(c.steepest.0.max(c.steepest_incline.0)),
            if c.steepest.0 >= c.steepest_incline.0 { c.steepest.1 } else { c.steepest_incline.1 },
            if c.steepest.0 >= c.steepest_incline.0 { c.steepest.2 } else { c.steepest_incline.2 },
            one_in(c.steepest_core.0),
            c.steepest_core.1,
            c.steepest_core.2
        );
        // (lines of their own, so that the line above stays as it has always been printed)
        let wet = over_water(&ry, g);
        eprintln!(
            "rail check {}, standing water: {} stretches of line stand over the sea, a tideway or a lake ({:.1} cells), {} of them ({:.1} cells) where their cells have dry ground to go round by",
            r.y0 + k as i32,
            wet.len(),
            wet.iter().map(|w| w.cells).sum::<f32>() + 0.0,
            wet.iter().filter(|w| w.way_round).count(),
            // (an empty sum is -0.0, which would print as "-0.0 cells")
            wet.iter().filter(|w| w.way_round).map(|w| w.cells).sum::<f32>() + 0.0
        );
        let (beyond, over) = beyond_the_gradient(&ry, g);
        eprintln!(
            "rail check {}, the ground: along the lines as they run the ground rises and falls {:.1} in all beyond what the steepest bank climbs (some {:.1} m for each km of line), and {:.1} cells of line run over ground that steep",
            r.y0 + k as i32,
            beyond,
            as_metres(beyond) / c.km.max(1e-3),
            over
        );
    }
    match NET.lock().unwrap().as_ref() {
        Some(net) if logged(r) => eprintln!("rail check: {} cells' points and {} links' courses read from the record's rail log; every year drawn in {:.0} ms", net.points.len(), net.courses.len(), t0.elapsed().as_secs_f64() * 1000.0),
        _ => eprintln!("rail check: the record keeps no rail log, so its lines are drawn straight between the cells' places; every year drawn in {:.0} ms", t0.elapsed().as_secs_f64() * 1000.0),
    }
    if how == "list" {
        let ry = year(r, g, &cen, last);
        for st in ry.stands.iter().filter(|st| st.what != Standing::BufferStop) {
            eprintln!("{:?} at {:.2},{:.2}, the ground {:.3} to {:.3} under its floor", st.what, st.at.x, st.at.z, st.at.y - stand_ground(g, st).1, st.at.y - stand_ground(g, st).0);
        }
        for (li, line) in ry.lines.iter().enumerate() {
            let n = line.pts.len();
            for (what, runs) in [
                ("incline", runs_of(n, |q| line.worked[q] != Worked::Plain)),
                ("viaduct", runs_of(n, |q| line.kind[q] == Kind::Viaduct)),
                ("tunnel", runs_of(n, |q| line.kind[q] == Kind::Tunnel)),
                ("cutting", runs_of(n, |q| line.kind[q] == Kind::Cutting)),
                ("bridge", runs_of(n, |q| line.kind[q] == Kind::Bridge)),
            ] {
                for (i, j) in runs {
                    let (a, b) = (line.pts[i], line.pts[j]);
                    let len: f32 = (i..j).map(|q| line.pts[q].distance(line.pts[q + 1])).sum();
                    let over = (i..=j).map(|q| line.pts[q].y - line.ground[q]).fold(f32::MIN, f32::max);
                    eprintln!("line {li}: {what} from {:.2},{:.2} to {:.2},{:.2}, {:.2} long, levels {:.3} to {:.3}, at most {:.3} over the ground", a.x, a.z, b.x, b.z, len, a.y, b.y, over);
                }
            }
            let flat: Vec<Vec2> = line.pts.iter().map(|p| Vec2::new(p.x, p.z)).collect();
            let radii = course::radii(&flat, CURVE_OVER);
            for (i, j) in runs_of(n, |q| radii[q] < TIGHT) {
                let q = (i..=j).min_by(|&a, &b| radii[a].total_cmp(&radii[b])).unwrap_or(i);
                eprintln!("line {li}: tight curve at {:.2},{:.2}, radius {:.3}", line.pts[q].x, line.pts[q].z, radii[q]);
            }
        }
        section(&ry);
        // the lines over the hardest ground, the hardest first: the ten that have most to make up
        let mut hard: Vec<(f32, f32, usize)> = ry
            .lines
            .iter()
            .enumerate()
            .map(|(li, line)| {
                let one = RailYear {
                    lines: vec![Line { pts: line.pts.clone(), ground: line.ground.clone(), kind: line.kind.clone(), worked: line.worked.clone(), upland: line.upland.clone(), lifted: line.lifted.clone() }],
                    building: Vec::new(),
                    stops: HashMap::new(),
                    stands: Vec::new(),
                    works: OnceLock::new(),
                    room: OnceLock::new(),
                };
                let (beyond, over) = beyond_the_gradient(&one, g);
                (beyond, over, li)
            })
            .collect();
        hard.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(beyond, over, li) in hard.iter().take(10) {
            let line = &ry.lines[li];
            let (a, b) = (line.pts[0], line.pts[line.pts.len() - 1]);
            let count = |k: Kind| runs_of(line.pts.len(), |q| line.kind[q] == k).len();
            eprintln!(
                "line {li}: from {:.2},{:.2} to {:.2},{:.2}, the ground along it rises and falls {beyond:.2} beyond the steepest bank over {over:.1} cells of its way; it has {} viaducts, {} tunnels and {} inclines",
                a.x,
                a.z,
                b.x,
                b.z,
                count(Kind::Viaduct),
                count(Kind::Tunnel),
                runs_of(line.pts.len(), |q| line.worked[q] != Worked::Plain).len()
            );
        }
        for w in over_water(&ry, g) {
            eprintln!(
                "line {}: over standing water from {:.2},{:.2} to {:.2},{:.2}, {:.2} long, {}",
                w.line,
                w.from.x,
                w.from.z,
                w.to.x,
                w.to.z,
                w.cells,
                if w.way_round { "with dry ground to go round by in its cells" } else { "its cells having no dry way round" }
            );
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A year's railway of one straight line along x at these heights over ground at nought.
    fn one_line(over: &[f32]) -> RailYear {
        let pts: Vec<Vec3> = over.iter().enumerate().map(|(i, &h)| Vec3::new(3.0 + i as f32 * 0.02, h, 5.5)).collect();
        let n = pts.len();
        let kind = over.iter().map(|&h| if h > tall(0.006) { Kind::Embankment } else { Kind::Grade }).collect();
        let line = Line { pts, ground: vec![0.0; n], kind, worked: vec![Worked::Plain; n], upland: vec![false; n], lifted: vec![0.0; n] };
        RailYear { lines: vec![line], building: Vec::new(), stops: HashMap::new(), stands: Vec::new(), works: OnceLock::new(), room: OnceLock::new() }
    }

    #[test]
    fn the_railway_takes_the_ground_it_runs_on_and_its_banks() {
        // on the ground: the bed and a little beside it
        let ry = one_line(&[0.0; 40]);
        assert!(ry.near(3.4, 5.5, 0.0) && ry.near(3.4, 5.5 + HALF, 0.0));
        assert!(!ry.near(3.4, 5.56, 0.0) && ry.near(3.4, 5.56, 0.03));
        // nowhere else on the island, in the same cell or far from it
        assert!(!ry.near(3.4, 5.9, 0.016) && !ry.near(40.2, 17.5, 0.016) && !ry.near(3.4, 4.5, 0.016));
        // on a bank it takes the bank's slopes too
        let ry = one_line(&[0.06; 40]);
        assert!(ry.near(3.4, 5.58, 0.0) && !ry.near(3.4, 5.7, 0.0));
        // and in a cutting its faces
        let mut ry = one_line(&[0.0; 40]);
        ry.lines[0].lifted.iter_mut().for_each(|d| *d = 0.06);
        assert!(ry.near(3.4, 5.58, 0.0) && !ry.near(3.4, 5.7, 0.0));
        // just across the edge of a cell from the line is still by the line
        let ry = one_line(&[0.0; 40]);
        let mut edge = one_line(&[0.0; 40]);
        edge.lines[0].pts.iter_mut().for_each(|p| p.z = 6.01);
        assert!(edge.near(3.4, 5.99, 0.0) && !ry.near(3.4, 5.99, 0.0));
    }

    #[test]
    fn what_stands_by_the_line_holds_its_own_ground_and_no_more() {
        use isostate_gen::rail;
        // a shed whose front faces +z, its middle at the origin
        let st = Stand { what: Standing::BankerShed, at: Vec3::new(10.0, 0.3, 20.0), yaw: 0.0 };
        let (w, d) = rail::BANKER_SHED;
        assert!(stand_holds(&st, Vec2::new(10.0 + 0.49 * w, 20.0 - 0.49 * d), 0.0));
        assert!(!stand_holds(&st, Vec2::new(10.0 + 0.51 * w, 20.0), 0.0) && !stand_holds(&st, Vec2::new(10.0, 20.0 + 0.51 * d), 0.0));
        // the track it faces runs clear of it, with the room a bed takes
        let track = Vec2::new(10.0, 20.0 + 0.5 * d + rail::TRACK_CLEAR);
        assert!(!stand_holds(&st, track, 0.8 * HALF));
        // turned a quarter, its length lies along z
        let turned = Stand { yaw: std::f32::consts::FRAC_PI_2, ..st };
        assert!(stand_holds(&turned, Vec2::new(10.0, 20.0 + 0.45 * w), 0.0) && !stand_holds(&turned, Vec2::new(10.0 + 0.45 * w, 20.0), 0.0));
        // and what the yards are told to keep off covers it
        let mut ry = one_line(&[0.0; 4]);
        ry.stands.push(st);
        let grounds = ry.grounds();
        assert_eq!(grounds.len(), 1);
        assert!(grounds[0].1 >= 0.5 * w.hypot(d));
    }

    #[test]
    fn a_way_is_drawn_through_its_own_points_every_forty_metres_and_dashed_while_it_is_laid() {
        let pts = [Vec2::new(1.0, 1.0), Vec2::new(1.1, 1.0), Vec2::new(1.1, 1.25)];
        let (out, lev, _) = densify(&pts, &[10.0, 12.0, 4.0], &[1830, 1830, 1840]);
        assert!(out.windows(2).all(|w| w[0].distance(w[1]) <= STEP + 1e-6));
        // through each of its own points at its own level, and straight between them
        let i = out.iter().position(|&p| p == pts[1]).expect("its corner");
        assert_eq!(lev[i], 12.0);
        assert!((0..=i).all(|j| (lev[j] - (10.0 + 2.0 * (out[j].x - 1.0) / 0.1)).abs() < 1e-3), "{lev:?}");
        assert!(*out.last().unwrap() == pts[2] && *lev.last().unwrap() == 4.0);
        // dashes every other piece of no more than 0.08 along the way, from its start
        let d = dashes(&pts);
        assert!(d.len() == 3 && d[0].0 == pts[0], "{d:?}");
        assert!(d.iter().all(|&(a, b)| a.distance(b) <= 0.0801));
        assert_eq!(runs_of(6, |i| i == 1 || i == 2 || i == 5), vec![(1, 2), (5, 5)]);
    }
}
