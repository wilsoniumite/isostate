//! Little trains running on the railway lines. A line runs from one junction
//! or end of the track to the next; a train that comes to a junction goes on
//! along one of the other lines that meet there, chosen at random, and turns
//! back only at the end of the track, a terminus, where it waits a little first
//! (Lexi's note 76, on her branch `contrib/lexi`: "give them nodes … and
//! randomly go between them rather than just bouncing back and forth between
//! the same two intersections").
//!
//! A train is an engine, its tender and a few vehicles behind them, each its
//! own (stock.rs; Lexi 104). Its vehicles stand on the track behind its nose,
//! which it lays as it goes, across junctions (`Trail`); at a terminus the
//! engine runs round its train and leads it back the other way.

use std::collections::VecDeque;

use bevy::math::Vec3;

use crate::look::Look;
use crate::meshkit::Builder;
use crate::network;
use crate::replay::{Crossed, Replay};
use crate::world::{self, Ground};

pub struct TrainPath {
    pub pts: Vec<Vec3>,
    pub cum: Vec<f32>,
    pub len: f32,
    /// a carters' round's cells, in order (`road_routes`), whose links it
    /// runs along: its curves may pass through a corner of a third cell
    pub cells: Vec<usize>,
}

impl TrainPath {
    /// Position and heading (radians about Y) at distance s along the line.
    pub fn at(&self, s: f32) -> (Vec3, f32) {
        let s = s.clamp(0.0, self.len);
        let i = self.cum.partition_point(|&c| c < s).clamp(1, self.pts.len() - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let seg = (self.cum[i] - self.cum[i - 1]).max(1e-6);
        let t = ((s - self.cum[i - 1]) / seg).clamp(0.0, 1.0);
        let d = b - a;
        (a + d * t, (-d.z).atan2(d.x))
    }
}

/// Where the lines meet: for each line's start (`[0]`) and end (`[1]`), the
/// other lines' ends at the same place, as (line, which end).
pub type Joins = Vec<[Vec<(usize, usize)>; 2]>;

/// How near two lines' ends are to be taken for the same junction, in cells.
const MEET: f32 = 0.05;

/// The junctions of a year's lines (`Joins`).
pub fn joins(paths: &[TrainPath]) -> Joins {
    let end = |p: &TrainPath, e: usize| {
        let v = if e == 0 { p.pts[0] } else { p.pts[p.pts.len() - 1] };
        bevy::math::Vec2::new(v.x, v.z)
    };
    (0..paths.len())
        .map(|a| {
            [0, 1].map(|ea| {
                let here = end(&paths[a], ea);
                (0..paths.len()).flat_map(|b| [0, 1].map(move |eb| (b, eb))).filter(|&(b, eb)| (b, eb) != (a, ea) && end(&paths[b], eb).distance(here) < MEET).collect()
            })
        })
        .collect()
}

/// Where a train goes on to at the `end` of line `path`: one of the other
/// lines that meet there, the `pick`th of them round, as (line, the end it
/// comes in at). Never one that would send it back the way it came, turning by
/// more than a right angle and a little. None at the
/// end of the track, or where every line that meets it there doubles back: there it stops
/// and its engine runs round to the other end. (Until 21 December 2026 it took a line that
/// doubled back where there was no other, and the train turned about on the spot, engine first.)
pub fn onward(paths: &[TrainPath], joins: &Joins, path: usize, end: usize, pick: u32) -> Option<(usize, usize)> {
    let ways = joins.get(path)?.get(end)?;
    if ways.is_empty() {
        return None;
    }
    // the way the train heads, coming in at an end and going out from one, over the last or first stretch of a line
    let flat = |v: Vec3| bevy::math::Vec2::new(v.x, v.z).normalize_or_zero();
    let reach = |p: &TrainPath| p.len.min(0.15);
    let p = paths.get(path)?;
    let coming = if end == 1 { flat(p.at(p.len).0 - p.at(p.len - reach(p)).0) } else { flat(p.at(0.0).0 - p.at(reach(p)).0) };
    let going = |&(q, e): &(usize, usize)| {
        let q = &paths[q];
        if e == 0 { flat(q.at(reach(q)).0 - q.at(0.0).0) } else { flat(q.at(q.len - reach(q)).0 - q.at(q.len).0) }
    };
    let ahead: Vec<(usize, usize)> = ways.iter().copied().filter(|w| going(w).dot(coming) > -0.2).collect();
    (!ahead.is_empty()).then(|| ahead[pick as usize % ahead.len()])
}

/// `ISOSTATE_TRAINS_AT=X,Z;X,Z`: for pictures of trains on the line. Each
/// spot of the map named is answered with the line that passes nearest it
/// and how far along that line the spot is, so that a train can be put
/// there; and with the variable set every train is held still. None when it
/// is not set, and the trains run as they always do. (As `ISOSTATE_CARTS_AT`
/// does for the carts; a line under 4 km long has no train to put anywhere.)
pub fn pinned(paths: &[TrainPath]) -> Option<Vec<(usize, f32)>> {
    let asked = std::env::var("ISOSTATE_TRAINS_AT").ok()?;
    let mut out = Vec::new();
    for spot in asked.split(';') {
        let mut it = spot.split(',').map(|v| v.trim().parse::<f32>());
        let (Some(Ok(x)), Some(Ok(z))) = (it.next(), it.next()) else { continue };
        let at = bevy::math::Vec2::new(x, z);
        // the nearest place on any line: which line, and how far along it
        let mut best: Option<(f32, usize, f32)> = None;
        for (pi, p) in paths.iter().enumerate() {
            for i in 1..p.pts.len() {
                let (a, b) = (bevy::math::Vec2::new(p.pts[i - 1].x, p.pts[i - 1].z), bevy::math::Vec2::new(p.pts[i].x, p.pts[i].z));
                let ab = b - a;
                let u = ((at - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
                let d = at.distance(a + ab * u);
                if best.is_none_or(|known| d < known.0) {
                    best = Some((d, pi, p.cum[i - 1] + (p.cum[i] - p.cum[i - 1]) * u));
                }
            }
        }
        out.extend(best.map(|b| (b.1, b.2)));
    }
    Some(out)
}

/// The trains' lines of a year's railway (`rails::train_paths`), for the tests.
#[cfg(test)]
pub fn rail_paths_of(ry: &crate::rails::RailYear) -> Vec<TrainPath> {
    crate::rails::train_paths(ry)
}

/// Railway lines for year k, along the graded track of rails.rs, so the trains
/// run on the embankments and viaducts and vanish into the tunnels.
pub fn rail_paths(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> Vec<TrainPath> {
    world::timed("year trains", || crate::rails::train_paths(&crate::rails::year(r, g, cen, k)))
}

/// Routes along the main roads for year k: carters' rounds of a dozen cells,
/// starting from a few cells picked by hash and turning by hash at junctions.
/// The rounds keep to the main roads as they are drawn (`network::drawn_links`),
/// and each runs along its road's surface on its course (`network::course`,
/// `network::driven_on`): the ribbon,
/// over a river the bridge, and over a lake or the tide the causeway. Three
/// kinds of link are left out, where the
/// map shows no way a cart could go and a carter turns back: one whose road
/// goes under a river's water with nothing to carry it, one where a bridge's
/// ramp ends in a step above the road (`steps`), and one that ends in
/// a cell whose middle, where the roads meet, has a bridge's roadway standing
/// above the road there (a river running through the middle of the cell, so
/// that the other roads come out from under the bridge, and a cart going on
/// from the bridge would drop through it).
pub fn road_routes(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, memo: &mut RoadMemo) -> Vec<TrainPath> {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); r.n];
    let mut links: Vec<Vec<(usize, usize, u8)>> = vec![Vec::new(); r.n];
    for (c, m, lv) in network::drawn_links(r, &g.worn, k) {
        if lv == 3 {
            adj[c].push(m);
            adj[m].push(c);
        }
        links[c].push((c, m, lv));
        links[m].push((c, m, lv));
    }
    let RoadMemo { waters, ways, dry, bridges, ferried } = memo;
    // (what a road is carried over standing water on is the year's: `network::water_span`)
    let span = network::water_span(r.y0 + k as i32).to_bits();
    // a link's surface, from the lower-numbered cell (the way it is drawn)
    fn surface<'a>(ways: &'a mut std::collections::HashMap<(usize, usize, Crossed), Vec<Vec3>>, r: &Replay, k: usize, g: &Ground, cen: &[(f32, f32)], lo: usize, hi: usize) -> &'a Vec<Vec3> {
        let crossed = r.crossed(lo, hi, k);
        ways.entry((lo, hi, crossed)).or_insert_with(|| network::driven_on(g, &network::course(r, g, cen, lo, hi, k), true, crossed, r.round()))
    }
    let mut covered: std::collections::HashMap<usize, bool> = Default::default();
    // a link a cart may take: worked out when a round first comes to it (its surface is only
    // needed for that where a river is near)
    let mut way = |u: usize, v: usize| -> bool {
        let (lo, hi) = (u.min(v), u.max(v));
        let mut under_bridge = |cell: usize| *covered.entry(cell).or_insert_with(|| middle_under_bridge(r, k, g, cen, &links[cell], cell, bridges));
        if under_bridge(lo) || under_bridge(hi) {
            return false;
        }
        // a road a ferry carries over its water this year is not a cart's to take: the boat has
        // the load, and a cart on the water with no boat under it is no sight (`network::ferries`)
        if *ferried.entry((lo, hi, span)).or_insert_with(|| {
            let course = network::course(r, g, cen, lo, hi, k);
            course.water == network::OnWater::Causeway && !network::ferries(g, &course).is_empty()
        }) {
            return false;
        }
        *dry.entry((lo, hi, r.crossed(lo, hi, k))).or_insert_with(|| {
            // (a way that bends, on a curve, round a meander or a lake, is looked along wherever it is)
            let course = network::course(r, g, cen, lo, hi, k);
            (course.straight() && !waters.near(course.pts[0], course.pts[1])) || {
                let way = surface(ways, r, k, g, cen, lo, hi);
                !waters.drowns(g, way) && !steps(way)
            }
        })
    };
    let mut rounds = Vec::new();
    for start in 0..r.n {
        if adj[start].is_empty() || world::hash2(start as i32, 5, 44) > 0.03 {
            continue;
        }
        let mut cells = vec![start];
        let (mut prev, mut cur) = (usize::MAX, start);
        for step in 0..12 {
            let options: Vec<usize> = adj[cur].iter().copied().filter(|&m| m != prev && !cells.contains(&m) && way(cur, m)).collect();
            if options.is_empty() {
                break;
            }
            let pick = (world::hash2(start as i32, step, 45) * options.len() as f32) as usize;
            prev = cur;
            cur = options[pick.min(options.len() - 1)];
            cells.push(cur);
        }
        rounds.push(cells);
    }
    let mut out = Vec::new();
    for cells in rounds {
        let mut pts: Vec<Vec3> = Vec::new();
        for w in cells.windows(2) {
            let mut link = surface(ways, r, k, g, cen, w[0].min(w[1]), w[0].max(w[1])).clone();
            if w[0] > w[1] {
                link.reverse();
            }
            // the cart's wheels stand a little above the surface
            for p in &mut link {
                p.y += crate::carts::LIFT;
            }
            // the link begins where the last ended, at the middle of the cell between them
            if pts.last().is_some_and(|q| q.distance(link[0]) < 1e-6) {
                link.remove(0);
            }
            pts.extend(link);
        }
        if let Some(p) = TrainPath::new(pts) {
            if p.len > 1.5 {
                out.push(TrainPath { cells, ..p });
            }
        }
    }
    out
}

/// The carters' rounds of year `k` (`road_routes`), found with the year's
/// scenery off the main thread (`year::build_scenery`, after the year's
/// roads, so that every course they follow is found and kept already), and
/// handed over with it to the carts (`carts::Roads`). What is the same in
/// every year is kept with the ground's courses (`road_course::Courses`).
pub fn year_rounds(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> Vec<TrainPath> {
    world::timed("year carts", || {
        let mut memo = g.courses.carts.lock().unwrap_or_else(|e| e.into_inner());
        let memo = memo.get_or_insert_with(|| RoadMemo::new(r, g));
        road_routes(r, g, cen, k, memo)
    })
}

/// Whether a road's line from `network::driven` has a step in it taller than
/// the ribbon's lift: the foot of a bridge's ramp standing that far above the
/// road it comes down to (where the river's level is well above the bank's
/// ground; up to 0.09 of a cell on island 7), which a cart could not go down
/// and so turns back at, as at a drowned road.
fn steps(pts: &[Vec3]) -> bool {
    pts.windows(2).any(|w| (w[1].y - w[0].y).abs() > network::ROAD_LIFT && bevy::math::Vec2::new(w[1].x - w[0].x, w[1].z - w[0].z).length() < 1e-3)
}

/// What the carters' rounds need to know of the roads that is the same in
/// every year, kept from one year to the next so that a year's rounds are
/// quick to find (the ground and the rivers never change,
/// so neither does the way a road between two cells is drawn): the water on
/// the map, each main-road link's surface, whether it keeps out of the water,
/// and each link's bridges.
pub struct RoadMemo {
    waters: network::Waters,
    // (by link, and how the run says it crosses its water that year: a ford may become a bridge)
    ways: std::collections::HashMap<(usize, usize, Crossed), Vec<Vec3>>,
    dry: std::collections::HashMap<(usize, usize, Crossed), bool>,
    bridges: std::collections::HashMap<(usize, usize, bool, Crossed), Vec<isostate_gen::bridge::RoadBridge>>,
    // (by link and the year's span over standing water, as bits: whether a ferry carries it that year)
    ferried: std::collections::HashMap<(usize, usize, u32), bool>,
}

impl RoadMemo {
    pub fn new(r: &Replay, g: &Ground) -> RoadMemo {
        RoadMemo { waters: network::Waters::new(r, g), ways: Default::default(), dry: Default::default(), bridges: Default::default(), ferried: Default::default() }
    }
}

/// Whether, at a cell's middle, the roadway of one of the bridges of the
/// roads that meet there (`links`, as from `network::drawn_links`) stands
/// above the road's ribbon, by more than a cart's lift: the foot of a ramp
/// lies a little under the ribbon, and does not count. `bridges` keeps each
/// link's bridges once found.
#[allow(clippy::type_complexity)]
pub fn middle_under_bridge(r: &Replay, k: usize, g: &Ground, cen: &[(f32, f32)], links: &[(usize, usize, u8)], cell: usize, bridges: &mut std::collections::HashMap<(usize, usize, bool, Crossed), Vec<isostate_gen::bridge::RoadBridge>>) -> bool {
    let height = |x: f32, z: f32| world::height_at(g, x, z);
    // (where the roads meet: the simulation's place for the cell, where the run keeps one)
    let p = network::ways_meet(r, g, cen, k, cell);
    let ribbon = height(p.x, p.y).max(0.0) + network::ROAD_LIFT;
    links.iter().any(|&(c, m, lv)| {
        let crossed = r.crossed(c, m, k);
        bridges
            .entry((c, m, lv == 3, crossed))
            .or_insert_with(|| network::bridges_of(&network::course(r, g, cen, c, m, k), lv == 3, crossed, |_| isostate_gen::houses::Detail::Play))
            .iter()
            .any(|b| b.holds(p) && b.roadway_at(b.t_of(p), &height).is_some_and(|h| h > ribbon + crate::carts::LIFT))
    })
}

impl TrainPath {
    /// A path along a line of points (none if it has fewer than two).
    pub fn new(pts: Vec<Vec3>) -> Option<TrainPath> {
        if pts.len() < 2 {
            return None;
        }
        let mut cum = vec![0.0];
        for i in 1..pts.len() {
            let d = pts[i].distance(pts[i - 1]);
            cum.push(cum[i - 1] + d);
        }
        let len = *cum.last()?;
        Some(TrainPath { pts, cum, len, cells: Vec::new() })
    }
}

/// A point of the track a train has gone over: where it is, on which line and how far along it,
/// and which way along that line the train went.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub at: Vec3,
    pub path: usize,
    pub s: f32,
    pub dir: f32,
}

/// The track behind a train's nose, the nose first: what its vehicles stand on (Lexi 104: "make it
/// so a train puts these together with bendable connections ... and that the trains handle curves
/// of the track well"). It is laid as the nose goes, the line's own corners and the nose's place,
/// on across a junction to the next line, and kept a little longer than the train.
#[derive(Clone, Debug, Default)]
pub struct Trail {
    pub marks: VecDeque<Mark>,
}

impl Trail {
    fn push(&mut self, m: Mark) {
        match self.marks.front_mut() {
            Some(f) if f.at.distance(m.at) < 1e-6 => *f = m,
            _ => self.marks.push_front(m),
        }
    }

    /// Lay the track the nose has gone over on line `path` (`p`), from `s0` to `s1`, going along
    /// the line by `dir`: the line's corners passed, in the order passed, and the nose's place.
    pub fn lay(&mut self, p: &TrainPath, path: usize, s0: f32, s1: f32, dir: f32) {
        let mark = |s: f32, at: Vec3| Mark { at, path, s, dir };
        if s1 >= s0 {
            for i in 0..p.pts.len() {
                if p.cum[i] > s0 && p.cum[i] < s1 {
                    self.push(mark(p.cum[i], p.pts[i]));
                }
            }
        } else {
            for i in (0..p.pts.len()).rev() {
                if p.cum[i] < s0 && p.cum[i] > s1 {
                    self.push(mark(p.cum[i], p.pts[i]));
                }
            }
        }
        self.push(mark(s1, p.at(s1).0));
    }

    /// Keep the trail `keep` long behind the nose, and no longer.
    pub fn trim(&mut self, keep: f32) {
        let mut along = 0.0;
        for i in 1..self.marks.len() {
            along += self.marks[i - 1].at.distance(self.marks[i].at);
            if along >= keep {
                self.marks.truncate(i + 1);
                return;
            }
        }
    }

    /// The mark `d` behind the nose, its place along its line found between the two marks about it
    /// when they are on one line (else the nearer of them); past the trail's end, its last.
    pub fn mark_back(&self, d: f32) -> Mark {
        let mut along = 0.0;
        for i in 1..self.marks.len() {
            let (a, b) = (self.marks[i - 1], self.marks[i]);
            let seg = a.at.distance(b.at);
            if along + seg >= d && seg > 0.0 {
                let t = ((d - along) / seg).clamp(0.0, 1.0);
                if a.path == b.path {
                    return Mark { at: a.at.lerp(b.at, t), path: b.path, s: a.s + (b.s - a.s) * t, dir: b.dir };
                }
                return if t < 0.5 { a } else { b };
            }
            along += seg;
        }
        self.marks.back().copied().unwrap_or(Mark { at: Vec3::ZERO, path: 0, s: 0.0, dir: 1.0 })
    }

    /// The point of the track `d` behind the nose; past the trail's end, straight on along its
    /// last stretch.
    pub fn back(&self, d: f32) -> Vec3 {
        let mut along = 0.0;
        for i in 1..self.marks.len() {
            let (a, b) = (self.marks[i - 1].at, self.marks[i].at);
            let seg = a.distance(b);
            if along + seg >= d && seg > 0.0 {
                return a.lerp(b, ((d - along) / seg).clamp(0.0, 1.0));
            }
            along += seg;
        }
        match (self.marks.len(), self.marks.back()) {
            (n, Some(last)) if n >= 2 => {
                let before = self.marks[n - 2].at;
                last.at + (last.at - before).normalize_or_zero() * (d - along).max(0.0)
            }
            (_, Some(last)) => last.at,
            _ => Vec3::ZERO,
        }
    }

    /// The trail turned about `d` behind the nose, as a train turns at a terminus with its engine
    /// at the other end: the track from there to the nose, the other way, gone over the other way.
    pub fn turned(&self, d: f32) -> Trail {
        let tail = self.mark_back(d);
        let mut kept = vec![];
        let mut along = 0.0;
        for i in 0..self.marks.len() {
            if i > 0 {
                along += self.marks[i - 1].at.distance(self.marks[i].at);
            }
            if along >= d {
                break;
            }
            kept.push(self.marks[i]);
        }
        kept.push(tail);
        Trail { marks: kept.into_iter().rev().map(|m| Mark { dir: -m.dir, ..m }).collect() }
    }

    /// A trail laid back from a train's nose at `s` along line `path`, going along it by `dir`,
    /// `length` long: back along the line, and at a junction on along the line that goes on
    /// straightest from it, as the train would have come.
    pub fn behind(paths: &[TrainPath], joins: &Joins, path: usize, s: f32, dir: f32, length: f32) -> Trail {
        let mut out = Trail::default();
        let (mut p, mut s, mut dir) = (path, s, dir);
        let mut along = 0.0;
        let mut last: Option<Vec3> = None;
        for _ in 0..32 {
            let Some(line) = paths.get(p) else { break };
            // back along the line, toward its start if the train goes up it
            let end = if dir > 0.0 { 0.0 } else { line.len };
            let mut pts: Vec<(f32, Vec3)> = vec![(s, line.at(s).0)];
            if dir > 0.0 {
                pts.extend((0..line.pts.len()).rev().filter(|&i| line.cum[i] < s).map(|i| (line.cum[i], line.pts[i])));
            } else {
                pts.extend((0..line.pts.len()).filter(|&i| line.cum[i] > s).map(|i| (line.cum[i], line.pts[i])));
            }
            for (ps, at) in pts {
                if let Some(l) = last {
                    along += l.distance(at);
                }
                if last.is_none_or(|l| l.distance(at) > 1e-6) {
                    out.marks.push_back(Mark { at, path: p, s: ps, dir });
                }
                last = Some(at);
                if along >= length {
                    return out;
                }
            }
            // on at the junction behind, along the line that goes on straightest
            let e = if end == 0.0 { 0 } else { 1 };
            let n = line.pts.len();
            if n < 2 {
                break;
            }
            let into = if e == 0 { line.pts[0] - line.pts[1] } else { line.pts[n - 1] - line.pts[n - 2] }.normalize_or_zero();
            let next = joins.get(p).map(|j| &j[e]).and_then(|cands| {
                cands.iter().copied().max_by(|&(a, ae), &(b, be)| {
                    let out_of = |q: usize, qe: usize| {
                        let l = &paths[q];
                        let m = l.pts.len();
                        if m < 2 {
                            return -2.0;
                        }
                        if qe == 0 { l.pts[1] - l.pts[0] } else { l.pts[m - 2] - l.pts[m - 1] }.normalize_or_zero().dot(into)
                    };
                    out_of(a, ae).total_cmp(&out_of(b, be))
                })
            });
            let Some((q, qe)) = next else { break };
            // (the train came along that line toward the junction)
            (p, s, dir) = if qe == 0 { (q, 0.0, -1.0) } else { (q, paths[q].len, 1.0) };
        }
        out
    }
}

/// How many pixels long a train is drawn at the least: further off it is not drawn, nor are its
/// vehicles placed (it is then a fifth of a pixel wide). A train of the shortest make-up, some 0.14
/// of a cell, goes some 85 cells off with the game's camera on a picture 1000 pixels high, beyond
/// where the trees have gone into the woods (`tree_fade::FADE_TO`).
pub const SEEN_PIXELS: f32 = 3.0;

/// What a train must be in to be drawn: the main camera's view, where it stands, and how wide a
/// pixel is on the map for each cell of distance from it (`tree_fade::pixel_per_cell`).
pub struct View<'a> {
    pub frustum: &'a bevy::camera::primitives::Frustum,
    pub at: Vec3,
    pub per_cell: f32,
}

impl View<'_> {
    /// Whether a train of this `length` whose nose is `at` is worth drawing (Lexi, 3 December
    /// 2026: "could you simply avoid drawing them when they're far enough away?"): some of it, or
    /// of its shadow, may be in the view, and it is `SEEN_PIXELS` long or more. A train that is not
    /// goes on along its lines all the same; only its vehicles are neither placed nor drawn.
    pub fn sees(&self, at: Vec3, length: f32) -> bool {
        let far = self.at.distance(at);
        if length < SEEN_PIXELS * far * self.per_cell {
            return false;
        }
        // (the nose, and room for the rest of the train behind it and its shadow; and the view is
        // the one last drawn, the camera having maybe moved since, so a little more round it the
        // further off it is)
        let round = bevy::camera::primitives::Sphere { center: at.into(), radius: length + 0.1 + VIEW_MARGIN * far };
        self.frustum.intersects_sphere(&round, true)
    }
}

/// How far round the view a train is drawn all the same, for each cell it is from the camera (some
/// six degrees): the view `View` has is the one last drawn.
pub const VIEW_MARGIN: f32 = 0.1;

/// A covered cart and its horse, pointing along +x.
pub fn cart_mesh(lk: &Look) -> Builder {
    let mut b = Builder::default();
    let wood = *lk.vehicles.cart_wood;
    let canvas = *lk.vehicles.cart_canvas;
    let horse = *lk.vehicles.horse;
    let dark = *lk.vehicles.cart_wheels;
    // the cart: a bed, a canvas tilt and two wheels' worth of dark below
    b.block(Vec3::new(-0.012, 0.006, 0.0), 0.03, 0.016, 0.006, 0.0, wood, Some(wood), 0.0);
    b.ball(Vec3::new(-0.012, 0.014, 0.0), 0.016, 0.009, 6, 3, canvas, 0.2);
    b.block(Vec3::new(-0.012, 0.0, 0.0), 0.012, 0.019, 0.007, 0.0, dark, None, 0.0);
    // shafts and the horse
    b.beam(Vec3::new(0.003, 0.008, 0.005), Vec3::new(0.02, 0.01, 0.004), 0.002, wood);
    b.beam(Vec3::new(0.003, 0.008, -0.005), Vec3::new(0.02, 0.01, -0.004), 0.002, wood);
    b.block(Vec3::new(0.022, 0.008, 0.0), 0.018, 0.007, 0.008, 0.0, horse, Some(horse), 0.0);
    b.block(Vec3::new(0.033, 0.013, 0.0), 0.007, 0.005, 0.008, 0.0, horse, Some(horse), 0.0);
    for (dx, dz) in [(0.016, 0.0025), (0.016, -0.0025), (0.028, 0.0025), (0.028, -0.0025)] {
        b.beam(Vec3::new(dx, 0.0, dz), Vec3::new(dx, 0.009, dz), 0.002, dark);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(pts: &[(f32, f32)]) -> TrainPath {
        TrainPath::new(pts.iter().map(|&(x, z)| Vec3::new(x, 0.0, z)).collect()).unwrap()
    }

    #[test]
    fn a_train_s_trail_follows_it_round_a_junction_and_turns_about_at_a_terminus() {
        // two lines meeting at a right angle at (1, 0): along x, then along z
        let paths = [line(&[(0.0, 0.0), (0.5, 0.0), (1.0, 0.0)]), line(&[(1.0, 0.0), (1.0, 0.5), (1.0, 1.0)])];
        let mut t = Trail::default();
        t.lay(&paths[0], 0, 0.2, 1.0, 1.0);
        t.lay(&paths[1], 1, 0.0, 0.3, 1.0);
        // the nose at (1, 0.3): 0.3 back is the corner, 0.5 back is (0.8, 0) on the first line
        let near = |a: Vec3, x: f32, z: f32| a.distance(Vec3::new(x, 0.0, z)) < 1e-4;
        assert!(near(t.back(0.0), 1.0, 0.3) && near(t.back(0.3), 1.0, 0.0) && near(t.back(0.5), 0.8, 0.0));
        let m = t.mark_back(0.5);
        assert!(m.path == 0 && (m.s - 0.8).abs() < 1e-4, "{m:?}");
        // turned about 0.5 back, as at a terminus: the nose is there now, going back down the first
        // line, and the trail runs on to where the nose was
        let u = t.turned(0.5);
        assert!(near(u.back(0.0), 0.8, 0.0) && near(u.back(0.5), 1.0, 0.3));
        assert_eq!(u.marks[0].dir, -1.0);
        // laid back from a nose: across the junction behind it, as the train came
        let b = Trail::behind(&paths, &joins(&paths), 1, 0.3, 1.0, 0.5);
        assert!(near(b.back(0.5), 0.8, 0.0), "{:?}", b.back(0.5));
        // and kept no longer than it is asked to be
        t.trim(0.2);
        assert_eq!(t.marks.len(), 2);
    }

    #[test]
    fn a_train_goes_on_at_a_junction_and_turns_back_only_at_the_end_of_the_track() {
        // three lines meeting at (5,5): from the west, to the north and to the east, the last on to a terminus
        let paths = [line(&[(0.0, 5.0), (5.0, 5.0)]), line(&[(5.0, 5.0), (5.0, 0.0)]), line(&[(9.0, 5.0), (5.02, 5.0)])];
        let j = joins(&paths);
        // the west line's far end meets the other two, never itself
        assert_eq!(j[0][1], vec![(1, 0), (2, 1)]);
        assert_eq!(j[1][0], vec![(0, 1), (2, 1)]);
        // and every pick goes on along one of them
        let picked: std::collections::HashSet<_> = (0..6).map(|n| onward(&paths, &j, 0, 1, n).unwrap()).collect();
        assert_eq!(picked.len(), 2);
        // the ends of the track: a train turns back there
        assert_eq!(onward(&paths, &j, 0, 0, 3), None);
        assert_eq!(onward(&paths, &j, 2, 0, 3), None);
        // a fourth line leaving the junction back to the south-west, sharply: one coming in from
        // the west does not double back along it, though one coming down from the north may
        let paths = [line(&[(0.0, 5.0), (5.0, 5.0)]), line(&[(5.0, 5.0), (5.0, 0.0)]), line(&[(9.0, 5.0), (5.02, 5.0)]), line(&[(5.0, 5.0), (0.0, 6.0)])];
        let j = joins(&paths);
        assert!((0..12).all(|n| onward(&paths, &j, 0, 1, n) != Some((3, 0))));
        assert!((0..12).any(|n| onward(&paths, &j, 1, 0, n) == Some((3, 0))));
        // and where the only line that meets it doubles back, it turns back as at a terminus
        let paths = [line(&[(0.0, 5.0), (5.0, 5.0)]), line(&[(5.0, 5.0), (0.0, 6.0)])];
        let j = joins(&paths);
        assert_eq!(j[0][1], vec![(1, 0)]);
        assert!((0..12).all(|n| onward(&paths, &j, 0, 1, n).is_none()));
    }

    #[test]
    fn a_train_is_drawn_only_in_the_view_and_while_it_is_some_pixels_long() {
        use bevy::camera::{CameraProjection, PerspectiveProjection};
        use bevy::prelude::{default, GlobalTransform, Transform};
        // the game's camera: 30 degrees, a picture 1000 high, at (0,10,10) looking at the origin
        let cam = Transform::from_xyz(0.0, 10.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y);
        let proj = PerspectiveProjection { fov: 30f32.to_radians(), aspect_ratio: 1.7, near: 0.1, far: 1000.0, ..default() };
        let frustum = proj.compute_frustum(&GlobalTransform::from(cam));
        let view = View { frustum: &frustum, at: cam.translation, per_cell: crate::tree_fade::pixel_per_cell(proj.fov, 1000.0) };
        let length = 0.14;
        // in the middle of the view, and off to the side but near enough to its edge
        assert!(view.sees(Vec3::ZERO, length));
        assert!(view.sees(Vec3::new(4.0, 0.0, 0.0), length));
        // well off to the side, and behind the camera
        assert!(!view.sees(Vec3::new(30.0, 0.0, 0.0), length));
        assert!(!view.sees(Vec3::new(0.0, 0.0, 30.0), length));
        // straight ahead: drawn some 80 cells off, not 100 (less than three pixels long)
        let ahead = |d: f32| cam.translation + cam.forward() * d;
        assert!(view.sees(ahead(80.0), length));
        assert!(!view.sees(ahead(100.0), length));
    }
}
