//! The plates through the eras: a toy that moves plates, not a model of the mantle.
//!
//! The planet begins with its continental crust gathered in one supercontinent
//! or two, cut by plates with ragged edges. Each plate turns about a pole of its
//! own. In each step of each era every cell asks where its crust came from: it
//! turns its own middle back by each plate's motion, and each plate whose crust
//! was there then is a candidate.
//!
//! - One candidate: the crust moves on with its plate.
//! - Two or more: plates meet, and what meets what decides who stays on top.
//!   Continental crust floats and is never pushed under; between two oceans the
//!   older, colder and heavier floor goes down. Ocean going down under anything
//!   is subduction: the cell is marked as the trench's edge, and behind it, on
//!   the plate that stays up, an arc of volcanoes is fed with crust. Continent
//!   meeting continent is a collision: the crust that would have gone down is
//!   spread as thickening over a belt on both sides of the suture, and two
//!   plates that have pushed `weld_km2` of continent into each other are
//!   welded into one.
//! - None: the plates part there. The gap is filled from its edges inward, one
//!   ring of cells at a time. Continental crust beside it is stretched and
//!   thinned (a rift); thinned below 22 km, or beside ocean, the gap is new
//!   ocean floor (a ridge).
//!
//! Hotspots sit still beneath the moving plates and thicken the crust that
//! passes over them, leaving chains of volcanic islands. Thickened crust settles
//! back slowly, so old belts wear low. At the start of an era the plates' motions
//! drift a little, and now and then the plate with the most continent splits
//! along a rift; tiny plates are taken in by a neighbour.
//!
//! Each cell keeps its crust's past (`Era`, five bytes an era): the latitude
//! the crust sat at, what happened to it, how high it stood against that
//! era's sea, its climate (stage 2) and how much crust the era added there
//! (stage 3). Stage 3 lays down rock from it (`rock`).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use rayon::prelude::*;

use crate::m;
use crate::Settings;
use crate::climate::{self, Climate, Glacial, Past};
use crate::rock::{self, Columns};
use crate::grid::{Grid, V3, add, angle, cross, dot, norm, scale, unit};
use crate::noise::{Stream, fbm, stream, warp};

/// What kind of crust a cell carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    /// Ocean floor: thin, heavy, and pushed under at a trench.
    Ocean = 0,
    /// The continental crust the planet began with.
    Continent = 1,
    /// Crust made since from the ocean by an arc of volcanoes, light enough to
    /// float as continent does.
    Arc = 2,
}

impl Kind {
    pub fn floats(self) -> bool {
        self != Kind::Ocean
    }
}

/// What was happening to a cell's crust in an era.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum What {
    Nothing = 0,
    /// A continent stretched and thinned where plates part.
    Rift = 1,
    /// New ocean floor made where plates part.
    Ridge = 2,
    /// Continental crust under shallow sea (less than 600 m) at the era's end.
    Shelf = 3,
    /// The edge of the plate that stays up at a subduction, within 40 km of it.
    Trench = 4,
    /// An arc of volcanoes, fed by the ocean floor going down behind it.
    Arc = 5,
    /// Continent against continent: a mountain belt.
    Collision = 6,
    /// Passing over a hotspot.
    Hotspot = 7,
    /// The crust was not made yet.
    Unmade = 8,
}

impl What {
    /// Which of two happenings an era keeps: the more telling.
    fn rank(self) -> u8 {
        match self {
            What::Unmade => 0,
            What::Nothing => 1,
            What::Shelf => 2,
            What::Ridge => 3,
            What::Rift => 4,
            What::Hotspot => 5,
            What::Trench => 6,
            What::Arc => 7,
            What::Collision => 8,
        }
    }
    fn over(self, other: What) -> What {
        if other.rank() > self.rank() { other } else { self }
    }
    pub const ALL: [What; 9] = [What::Nothing, What::Rift, What::Ridge, What::Shelf, What::Trench, What::Arc, What::Collision, What::Hotspot, What::Unmade];
    pub fn name(self) -> &'static str {
        match self {
            What::Nothing => "nothing",
            What::Rift => "rift",
            What::Ridge => "ridge",
            What::Shelf => "shelf",
            What::Trench => "trench",
            What::Arc => "arc",
            What::Collision => "collision",
            What::Hotspot => "hotspot",
            What::Unmade => "unmade",
        }
    }
}

/// One era of a cell's past: five bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Era {
    /// Latitude the crust sat at by the era's end, whole degrees; `UNSET` if
    /// never written (which a finished planet never has).
    pub lat: i8,
    pub what: What,
    /// Height against that era's sea at its end, hundreds of metres.
    pub height_hm: i8,
    /// The climate the crust sat in at the era's end (`climate::Past`): its
    /// Köppen group, a dry mark, ice, and whether it lay under the sea. Crust
    /// not made yet has the open sea's at the latitude it was made at.
    pub climate: Past,
    /// Crust the era added here, by arcs, collisions and hotspots, in quarter
    /// km (at most 63.75 km): how much an era's mark weighs (stage 3).
    pub gain_qkm: u8,
}

pub const UNSET: i8 = i8::MIN;

/// A record not written yet.
const BLANK: Era = Era { lat: UNSET, what: What::Nothing, height_hm: 0, climate: Past::UNSET, gain_qkm: 0 };

/// What kind of boundary a cell stands on today, by the plates' motions there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Boundary {
    None = 0,
    /// Ocean floor parting.
    Ridge = 1,
    /// Continent parting.
    Rift = 2,
    /// Converging, with ocean on at least one side.
    Subduction = 3,
    /// Converging, continent on both sides.
    Collision = 4,
    /// Sliding past.
    Transform = 5,
}

#[derive(Clone, Debug)]
pub struct Plate {
    /// Angular velocity: the axis it turns about, as long as the angle it
    /// turns through in an era, radians.
    pub spin: V3,
    pub alive: bool,
}

/// What an era did, for the record and the report.
#[derive(Clone, Debug, Default)]
pub struct EraLog {
    pub plates: usize,
    pub splits: usize,
    pub welds: usize,
    pub absorbed: usize,
    /// Areas of crust consumed or made in the era, km².
    pub collision_km2: f64,
    pub subducted_km2: f64,
    pub new_ocean_km2: f64,
    pub rift_km2: f64,
    /// Share of the surface carrying floating crust at the era's end.
    pub floating_share: f64,
    /// The sea's level at the era's end against the planet's mean radius, m.
    pub sea_m: f64,
    /// Crust added in the era by the collision belts and by the arcs, km³
    /// (after their caps), for the report.
    pub belt_km3: f64,
    pub arc_km3: f64,
    /// The arcs' crust laid within 40 km of the trench's edge, km³ (the
    /// trench's own edge, not under the volcanoes 110 km behind it).
    pub arc_edge_km3: f64,
    /// With `shorten`: the ocean floor gone down under floating crust, km²;
    /// the part of it under riding plates moving toward their trench; the
    /// crust the margins' folding added, km³ (after the cap); and the volume
    /// of trenches whose crust behind did not reach the bell's middle, which
    /// folded nothing.
    pub riding_km2: f64,
    pub advancing_km2: f64,
    pub folded_km3: f64,
    pub fold_lost_km3: f64,
    /// With `shorten`: the volume the trenches that reached the bell's middle
    /// asked to fold, km³ (`folded_km3` is what the 70 km cap let in).
    pub fold_asked_km3: f64,
}

/// A picture of the planet at the end of an era (and one at the start), on a
/// grid of at most 256 cells a side, for the film.
#[derive(Clone, Debug)]
pub struct Frame {
    /// Metres against the era's sea.
    pub height_m: Vec<i16>,
    pub plate: Vec<u16>,
}

/// How the crust moved from one picture of the film to the next (`Planet::turns`
/// from era to era, a watched step's `progress::Shot` from step to step): each
/// plate's turn, as the axis it turns about as long as the angle it turns
/// through, radians (none for a plate gone), by the plates' numbers as they
/// moved; the plates the picture before's became as the era began (`from`,
/// where one split or a tiny one was taken in: the picture before's number,
/// then the moving plate's), and those the moving plates became as it ended
/// (`to`, in order: a plate welded to another in a step, or a tiny one taken in
/// as the era ended). A plate in neither keeps its number.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turn {
    pub spin: Vec<Option<[f32; 3]>>,
    pub from: Vec<(u16, u16)>,
    pub to: Vec<(u16, u16)>,
}

impl Turn {
    /// The land on a grid a share `f` (0 to 1) of the way from one picture of
    /// the film (`a`: its heights and plates) to the next (`b`), by the rule a
    /// step of the plates moves the crust by (`World::step`): a cell's crust is
    /// where a plate's turn, taken back that share of the way, finds crust of
    /// that plate, or of the plate it came of (`from`); of two that come to one
    /// cell, the one the next picture has there, else the higher; where none
    /// comes, the next picture's (the floor a parting makes, or what the move
    /// uncovered). Its heights are the picture before's: what the move did to
    /// them comes with the next picture.
    pub fn part(&self, grid: &Grid, f: f64, a: (&[i16], &[u16]), b: (&[i16], &[u16])) -> (Vec<i16>, Vec<u16>) {
        let back: Vec<Option<M3>> = self.spin.iter().map(|w| w.map(|w| rotation(d3(w), -f))).collect();
        // where each plate's crust can be come to: its cap (`caps`) turned on with it, so that a
        // cell outside it is not looked back from, which finds nothing on that plate
        let near: Vec<Option<(V3, f64)>> = self.caps(grid, a.1).into_iter().zip(&self.spin).map(|(cap, w)| Some((apply(&rotation(d3((*w)?), f), cap?.0), cap?.1))).collect();
        (0..grid.cells())
            .into_par_iter()
            .map(|c| {
                let p = grid.centre(c);
                let kept = b.1[c];
                let mut best: Option<(u16, usize)> = None;
                for (k, m) in back.iter().enumerate() {
                    let (Some(m), Some((mid, least))) = (m, near.get(k).copied().flatten()) else { continue };
                    if dot(p, mid) < least {
                        continue;
                    }
                    let src = grid.cell_of(apply(m, p));
                    let (was, k) = (a.1[src], k as u16);
                    if was != k && !self.from.contains(&(was, k)) {
                        continue;
                    }
                    let label = self.label(k);
                    best = match best {
                        Some((bl, bs)) if (bl == kept) != (label == kept) => if label == kept { Some((label, src)) } else { Some((bl, bs)) },
                        Some((bl, bs)) => if a.0[src] > a.0[bs] { Some((label, src)) } else { Some((bl, bs)) },
                        None => Some((label, src)),
                    };
                }
                match best {
                    Some((label, src)) => (a.0[src], label),
                    None => (b.0[c], kept),
                }
            })
            .unzip()
    }

    /// The cap of the sphere each moving plate's crust lies in, in the picture
    /// before (`plates`), with the crust it came of (`from`): its middle, and
    /// the least `dot` a point in it has with the middle, two cells' widths
    /// past its farthest cell's centre, so that every point of its cells is in
    /// it; none for a plate gone or with no crust there.
    fn caps(&self, grid: &Grid, plates: &[u16]) -> Vec<Option<(V3, f64)>> {
        let ids = self.spin.len();
        // the plates a cell of plate `q` before is crust of, as they move
        let of = |q: u16| std::iter::once(q).chain(self.from.iter().filter(move |&&(was, _)| was == q).map(|&(_, k)| k)).map(|k| k as usize).filter(|&k| self.spin.get(k).is_some_and(|w| w.is_some()));
        let sums = (0..grid.cells())
            .into_par_iter()
            .fold(
                || vec![[0.0; 3]; ids],
                |mut s, c| {
                    for k in of(plates[c]) {
                        s[k] = add(s[k], grid.centre(c));
                    }
                    s
                },
            )
            .reduce(|| vec![[0.0; 3]; ids], |a, b| a.iter().zip(&b).map(|(&x, &y)| add(x, y)).collect());
        let mid: Vec<Option<V3>> = sums.iter().map(|&s| (norm(s) > 0.0).then(|| unit(s))).collect();
        let least = (0..grid.cells())
            .into_par_iter()
            .fold(
                || vec![1.0f64; ids],
                |mut l, c| {
                    for k in of(plates[c]) {
                        if let Some(m) = mid[k] {
                            l[k] = l[k].min(dot(m, grid.centre(c)));
                        }
                    }
                    l
                },
            )
            .reduce(|| vec![1.0; ids], |a, b| a.iter().zip(&b).map(|(&x, &y)| x.min(y)).collect());
        let cell = std::f64::consts::PI / grid.n as f64;
        mid.iter().zip(&least).map(|(m, &l)| m.map(|m| (m, m::cos((m::acos(l.clamp(-1.0, 1.0)) + cell).min(std::f64::consts::PI))))).collect()
    }

    /// The number a moving plate's crust has in the next picture (`to`,
    /// followed through one plate welded to another and that to a third).
    pub fn label(&self, mut k: u16) -> u16 {
        for _ in 0..self.to.len() {
            match self.to.iter().find(|&&(gone, _)| gone == k) {
                Some(&(_, keep)) => k = keep,
                None => break,
            }
        }
        k
    }
}

/// The plates that cells of one numbering became in another, where they
/// differ: a plate split (part of its crust another's) or a tiny one taken in
/// (`World::absorb_tiny`).
fn relabelled(before: &[u16], after: &[u16]) -> Vec<(u16, u16)> {
    let pairs: BTreeSet<(u16, u16)> = before.iter().zip(after).filter(|(a, b)| a != b).map(|(&a, &b)| (a, b)).collect();
    pairs.into_iter().collect()
}

/// The crust, cell by cell. Everything here moves with the crust.
#[derive(Clone)]
struct Crust {
    plate: Vec<u16>,
    kind: Vec<Kind>,
    /// When the crust was made, Myr after the planet's start (before it, negative).
    born: Vec<f32>,
    thick: Vec<f32>,
    /// What has happened to it so far this era.
    what: Vec<What>,
    /// Crust added so far this era by arcs, collisions and hotspots, km.
    gain: Vec<f32>,
    /// Where the crust was made or stood at the start: the noise that roughens
    /// the land is read there, so that it moves with the crust.
    origin: Vec<[f32; 3]>,
    /// `eras` records a cell.
    past: Vec<Era>,
    /// `eras` records a cell: the land it was part of at each era's end
    /// (`landmasses`), `NONE` where it lay deeper under the sea.
    mass: Vec<u32>,
    /// Deep time (`deep`, a study), each empty with it off: the worn
    /// surface's departure from the plates' height, m; the volcanoes' peaks
    /// already put into it, m; the rock worn off and laid on so far this era,
    /// m; and `eras` records a cell of both, m. Part B (`deep.rise`): the
    /// thickening this era that has risen through a wear so far, km, and the
    /// rise the last era leaves to the 500 m wear, m.
    relief: Vec<f32>,
    baked: Vec<f32>,
    worn: Vec<f32>,
    laid: Vec<f32>,
    deep: Vec<[u16; 2]>,
    risen: Vec<f32>,
    held: Vec<f32>,
    /// With `deep.rock`: the sediment over the basement, m, which wears
    /// faster than the basement does (`Deep::cover`).
    cover: Vec<f32>,
    /// With `shorten`, each empty without it: the crust a margin's folding
    /// added so far this era, km, and the most the folded belt's bell
    /// weighed here. Booked into the era's record at its end, apart from the
    /// arcs' gain (`book_folding`), so that an arc's record keeps its magma
    /// alone.
    fold: Vec<f32>,
    fold_w: Vec<f32>,
}

#[derive(Clone, Debug)]
pub struct Planet {
    pub seed: u64,
    pub settings: Settings,
    pub grid: Grid,
    pub plate: Vec<u16>,
    pub kind: Vec<Kind>,
    /// Age of the crust today, Myr.
    pub age_myr: Vec<f32>,
    pub thickness_km: Vec<f32>,
    /// `settings.eras` records for each cell: cell c's are `past[c * eras..(c + 1) * eras]`.
    pub past: Vec<Era>,
    /// `settings.eras` records for each cell, as `past`: the land its crust was
    /// part of at each era's end, each piece numbered by the era (`landmasses`,
    /// joined where the sea between is shallower than `JOINED_M`), `NONE` where
    /// it lay deeper under the sea. What the living things' history is worked
    /// out from (`lineage::History`); nothing else reads it, and the planet is
    /// the same without it.
    pub mass: Vec<u32>,
    /// Height today against today's sea, metres.
    pub height_m: Vec<f32>,
    pub boundary: Vec<Boundary>,
    pub plates: Vec<Plate>,
    pub hotspots: Vec<V3>,
    /// The film: the start, then the end of each era; and how the crust moved
    /// in each era, from one era's end to the next (`Turn`).
    pub frame_grid: Grid,
    pub frames: Vec<Frame>,
    pub turns: Vec<Turn>,
    pub log: Vec<EraLog>,
    /// Each era's warmth against today's at the equator, °C (the last is today, 0).
    pub era_warmth_c: Vec<f32>,
    /// Each era's climate at its end, on that era's geography (the last is today's).
    pub era_climates: Vec<EraClimate>,
    /// Today's climate, on a grid of its own (`Sky::n`).
    pub climate: Climate,
    /// The glacial maximum's climate and ice, on the same grid.
    pub glacial: Glacial,
    /// Every cell's column of rock, laid era by era (stage 3).
    pub rock: Columns,
    /// Deep time (`deep`, part A), each empty with it off: for each cell and
    /// era, the rock worn off and laid on, m (cell c's are
    /// `deep[c * eras..(c + 1) * eras]`); each stretch's report; and each
    /// era's heights after the plates moved and before the rivers wore it,
    /// against the sea, on the film's grid.
    pub deep: Vec<[u16; 2]>,
    pub deep_log: Vec<crate::deep::Stretch>,
    pub deep_before: Vec<Frame>,
    /// Part B (`deep.rise`), empty otherwise: the rise the last era's
    /// thickening still owes the ground, m, which the 500 m wear raises
    /// through its years; `height_m` is the land as that wear starts.
    pub rise_m: Vec<f32>,
}

/// A rotation as a matrix: by angle `t * |w|` about `w`.
type M3 = [[f64; 3]; 3];

fn rotation(w: V3, t: f64) -> M3 {
    let th = norm(w) * t;
    if th == 0.0 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let k = unit(w);
    let (s, c) = m::sin_cos(th);
    let v = 1.0 - c;
    [
        [c + k[0] * k[0] * v, k[0] * k[1] * v - k[2] * s, k[0] * k[2] * v + k[1] * s],
        [k[1] * k[0] * v + k[2] * s, c + k[1] * k[1] * v, k[1] * k[2] * v - k[0] * s],
        [k[2] * k[0] * v - k[1] * s, k[2] * k[1] * v + k[0] * s, c + k[2] * k[2] * v],
    ]
}

fn apply(m: &M3, p: V3) -> V3 {
    [dot(m[0], p), dot(m[1], p), dot(m[2], p)]
}

fn f3(p: V3) -> [f32; 3] {
    [p[0] as f32, p[1] as f32, p[2] as f32]
}

fn d3(p: [f32; 3]) -> V3 {
    [p[0] as f64, p[1] as f64, p[2] as f64]
}

/// The usual thickness each kind settles back to, km.
fn settled(kind: Kind) -> f32 {
    match kind {
        Kind::Ocean => 7.0,
        Kind::Continent => 35.0,
        Kind::Arc => 30.0,
    }
}

/// How high crust stands before the sea is put on it, metres: continents float
/// high and thicker crust higher (about 150 m for each km above 35 km, as ice
/// floats); the ocean floor sinks as it ages and cools (2,600 m at the ridge,
/// 330 m more for each square root of a million years, to 6,000 m), and is
/// raised where volcanoes have built on it (350 m for each km above 7, up to
/// 28 km).
pub fn raw_height(kind: Kind, age_myr: f32, thick: f32) -> f32 {
    let ocean = -(2600.0 + 330.0 * age_myr.max(0.0).sqrt()).min(6000.0) + (thick - 7.0).clamp(0.0, 21.0) * 350.0;
    let land = 250.0 + (thick - 35.0) * 150.0;
    match kind {
        Kind::Ocean => ocean,
        Kind::Continent => land,
        Kind::Arc => ocean.max(land),
    }
}

/// Distances over the grid from a set of sources, out to a limit: Dijkstra's
/// way, with ties broken by cell, so that the answer is one and the same.
struct Reach {
    dist: Vec<f32>,
    from: Vec<u32>,
    seen: Vec<u32>,
}

impl Reach {
    fn new(cells: usize) -> Reach {
        Reach { dist: vec![f32::INFINITY; cells], from: vec![u32::MAX; cells], seen: Vec::new() }
    }

    /// Fills `seen` with the cells reached (in the order reached), and for each
    /// its distance (km) and the index of its nearest source.
    fn run(&mut self, grid: &Grid, sources: &[u32], max_km: f32, allowed: impl Fn(usize, usize) -> bool) {
        for &c in &self.seen {
            self.dist[c as usize] = f32::INFINITY;
            self.from[c as usize] = u32::MAX;
        }
        self.seen.clear();
        let mut heap: BinaryHeap<Reverse<(u32, u32, u32)>> = BinaryHeap::new();
        for (s, &c) in sources.iter().enumerate() {
            if allowed(c as usize, s) {
                heap.push(Reverse((0f32.to_bits(), c, s as u32)));
            }
        }
        while let Some(Reverse((db, c, s))) = heap.pop() {
            let d = f32::from_bits(db);
            let cu = c as usize;
            if self.from[cu] != u32::MAX {
                continue;
            }
            self.dist[cu] = d;
            self.from[cu] = s;
            self.seen.push(c);
            let pc = grid.centre(cu);
            for &nb in grid.neighbours(cu).all() {
                let nu = nb as usize;
                if self.from[nu] != u32::MAX {
                    continue;
                }
                let nd = d + (angle(pc, grid.centre(nu)) * grid.radius_km) as f32;
                if nd <= max_km && nd < self.dist[nu] && allowed(nu, s as usize) {
                    self.dist[nu] = nd;
                    heap.push(Reverse((nd.to_bits(), nb, s)));
                }
            }
        }
    }
}

/// What a cell found when it asked where its crust came from.
#[derive(Clone, Copy)]
struct Found {
    /// The cell the crust came from (u32::MAX: none, a gap).
    src: u32,
    plate: u16,
    /// The crust that met it there and went under or into a belt.
    lose_src: u32,
    lose_plate: u16,
}

const NONE: u32 = u32::MAX;

/// How deep the sea between two pieces of land may be for them to count as one
/// (`Planet::mass`), m: about as far as the sea falls in an ice age, when the
/// shelves between are dry land and the living things go over, as between Asia
/// and Borneo or Australia and New Guinea.
pub const JOINED_M: f32 = 100.0;

/// The pieces of land on the grid (`land`, a cell each), each numbered by its
/// first cell, and `NONE` where there is none: cells that share a side are one
/// piece.
fn landmasses(grid: &Grid, land: &[bool]) -> Vec<u32> {
    let mut out = vec![NONE; land.len()];
    let mut stack = Vec::new();
    for c in 0..land.len() {
        if !land[c] || out[c] != NONE {
            continue;
        }
        out[c] = c as u32;
        stack.push(c as u32);
        while let Some(a) = stack.pop() {
            for &b in grid.neighbours(a as usize).sides() {
                if land[b as usize] && out[b as usize] == NONE {
                    out[b as usize] = c as u32;
                    stack.push(b);
                }
            }
        }
    }
    out
}

struct World<'a> {
    s: &'a Settings,
    grid: Grid,
    crust: Crust,
    plates: Vec<Plate>,
    hotspots: Vec<V3>,
    reach: Reach,
    /// Which plate rides over the other, by the pair (smaller id first),
    /// settled the first step they meet by the side that stayed up in most cells.
    over: BTreeMap<(u16, u16), u16>,
    /// Continent met in collision between two plates so far, km², by the pair
    /// (smaller id first).
    together: BTreeMap<(u16, u16), f64>,
    /// Every plate that became part of another, and that one, in order
    /// (`merge`): for the film, which follows the crust's numbers (`Turn::to`).
    merged: Vec<(u16, u16)>,
    /// The last step's subduction: the cells at the trench's edge and the plate
    /// that stays up there, and the arc's strength by cell (for today's volcanoes).
    trench_cells: Vec<u32>,
    trench_plate: Vec<u16>,
    arc_now: Vec<f32>,
    /// The volcanoes' peaks the last heights left out, m (empty at `volcano` 0).
    peaks: Vec<f32>,
    noise_seed: u64,
    split_seed: u64,
    log: Vec<EraLog>,
    /// For each era finished so far, the open sea's climate by whole degree of
    /// latitude from -90: what crust made later is given for that era.
    sea_climate: Vec<[Past; 181]>,
    /// Deep time with `deep.water`: the sea's water, km³, held from the first
    /// time it is set (0 until then).
    water_km3: f64,
    /// Deep time's spreads on the plates' grid, worked out once (`None` with
    /// it off).
    deep_sp: Option<crate::wear::DeepSpreads>,
}

impl<'a> World<'a> {
    fn cells(&self) -> usize {
        self.grid.cells()
    }

    fn eras(&self) -> usize {
        self.s.eras
    }

    fn plate_areas(&self) -> Vec<f64> {
        let mut a = vec![0.0; self.plates.len()];
        for c in 0..self.cells() {
            a[self.crust.plate[c] as usize] += self.grid.area_km2(c);
        }
        a
    }

    fn continent_areas(&self) -> Vec<f64> {
        let mut a = vec![0.0; self.plates.len()];
        for c in 0..self.cells() {
            if self.crust.kind[c].floats() {
                a[self.crust.plate[c] as usize] += self.grid.area_km2(c);
            }
        }
        a
    }

    fn alive(&self) -> usize {
        self.plates.iter().filter(|p| p.alive).count()
    }

    /// The middle of a plate (area-weighted), as a unit vector; with `floats`,
    /// the middle of its continents, if it has any.
    fn centroid(&self, k: u16, floats: bool) -> V3 {
        let mut m = [0.0; 3];
        for c in 0..self.cells() {
            if self.crust.plate[c] == k && (!floats || self.crust.kind[c].floats()) {
                m = add(m, scale(self.grid.centre(c), self.grid.area_km2(c)));
            }
        }
        if floats && norm(m) == 0.0 { self.centroid(k, false) } else { unit(m) }
    }

    /// Who stays on top where two crusts meet: floating crust over ocean
    /// floor; else the plate that rode over the other when the two first met
    /// (`over`), so that one boundary keeps one side up along its length;
    /// else, at a first meeting, the thicker floating crust or the younger
    /// ocean floor; else the lower plate.
    fn above(&self, a: (u16, u32), b: (u16, u32)) -> bool {
        let (ka, kb) = (self.crust.kind[a.1 as usize], self.crust.kind[b.1 as usize]);
        if ka.floats() != kb.floats() {
            return ka.floats();
        }
        if a.0 != b.0 {
            if let Some(&w) = self.over.get(&(a.0.min(b.0), a.0.max(b.0))) {
                return w == a.0;
            }
        }
        let (va, vb) = if ka.floats() {
            (self.crust.thick[a.1 as usize], self.crust.thick[b.1 as usize])
        } else {
            (self.crust.born[a.1 as usize], self.crust.born[b.1 as usize])
        };
        if va != vb { va > vb } else { a.0 < b.0 }
    }

    fn step(&mut self, era: usize, dt: f64, t_now: f64) {
        let n = self.cells();
        let e = self.eras();
        let back: Vec<Option<M3>> = self.plates.iter().map(|p| if p.alive { Some(rotation(p.spin, -dt)) } else { None }).collect();
        // 1. where did each cell's crust come from?
        let found: Vec<Found> = {
            let w = &*self;
            (0..n)
                .into_par_iter()
                .map(|c| {
                    let p = w.grid.centre(c);
                    let mut best: Option<(u16, u32)> = None;
                    let mut second: Option<(u16, u32)> = None;
                    for (k, m) in back.iter().enumerate() {
                        let Some(m) = m else { continue };
                        let src = w.grid.cell_of(apply(m, p)) as u32;
                        if w.crust.plate[src as usize] as usize != k {
                            continue;
                        }
                        let cand = (k as u16, src);
                        match best {
                            None => best = Some(cand),
                            Some(b) if w.above(cand, b) => {
                                second = Some(b);
                                best = Some(cand);
                            }
                            Some(_) => {
                                if second.is_none_or(|s| w.above(cand, s)) {
                                    second = Some(cand);
                                }
                            }
                        }
                    }
                    let (plate, src) = best.unwrap_or((u16::MAX, NONE));
                    let (lose_plate, lose_src) = second.unwrap_or((u16::MAX, NONE));
                    Found { src, plate, lose_src, lose_plate }
                })
                .collect()
        };
        // 2. move the crust
        let old = &self.crust;
        let pick = |c: usize| if found[c].src == NONE { c } else { found[c].src as usize };
        let mut new = Crust {
            plate: (0..n).into_par_iter().map(|c| if found[c].src == NONE { u16::MAX } else { found[c].plate }).collect(),
            kind: (0..n).into_par_iter().map(|c| old.kind[pick(c)]).collect(),
            born: (0..n).into_par_iter().map(|c| old.born[pick(c)]).collect(),
            thick: (0..n).into_par_iter().map(|c| old.thick[pick(c)]).collect(),
            what: (0..n).into_par_iter().map(|c| old.what[pick(c)]).collect(),
            gain: (0..n).into_par_iter().map(|c| old.gain[pick(c)]).collect(),
            origin: (0..n).into_par_iter().map(|c| old.origin[pick(c)]).collect(),
            past: vec![BLANK; n * e],
            mass: vec![NONE; n * e],
            relief: if old.relief.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.relief[pick(c)]).collect() },
            baked: if old.baked.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.baked[pick(c)]).collect() },
            worn: if old.worn.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.worn[pick(c)]).collect() },
            laid: if old.laid.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.laid[pick(c)]).collect() },
            deep: if old.deep.is_empty() { Vec::new() } else { vec![[0u16; 2]; n * e] },
            risen: if old.risen.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.risen[pick(c)]).collect() },
            held: if old.held.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.held[pick(c)]).collect() },
            cover: if old.cover.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.cover[pick(c)]).collect() },
            fold: if old.fold.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.fold[pick(c)]).collect() },
            fold_w: if old.fold_w.is_empty() { Vec::new() } else { (0..n).into_par_iter().map(|c| old.fold_w[pick(c)]).collect() },
        };
        new.past.par_chunks_mut(e).enumerate().for_each(|(c, out)| {
            let s = pick(c);
            out.copy_from_slice(&old.past[s * e..(s + 1) * e]);
        });
        new.mass.par_chunks_mut(e).enumerate().for_each(|(c, out)| {
            let s = pick(c);
            out.copy_from_slice(&old.mass[s * e..(s + 1) * e]);
        });
        if !new.deep.is_empty() {
            new.deep.par_chunks_mut(e).enumerate().for_each(|(c, out)| {
                let s = pick(c);
                out.copy_from_slice(&old.deep[s * e..(s + 1) * e]);
            });
        }
        // 3. where plates meet
        let mut log = std::mem::take(&mut self.log[era]);
        let mut belt_src: Vec<u32> = Vec::new();
        let mut belt_vol: Vec<f64> = Vec::new();
        let mut trench_src: Vec<u32> = Vec::new();
        let mut trench_plate: Vec<u16> = Vec::new();
        let mut trench_down: Vec<u16> = Vec::new();
        let mut trench_area: Vec<f64> = Vec::new();
        // with `shorten`: the trench cells whose riding plate folds its
        // margin, that plate, and the volume folded, km³
        let mut fold_src: Vec<u32> = Vec::new();
        let mut fold_plate: Vec<u16> = Vec::new();
        let mut fold_down: Vec<u16> = Vec::new();
        let mut fold_vol: Vec<f64> = Vec::new();
        let rk = self.s.radius_km;
        let mut met: BTreeMap<(u16, u16), f64> = BTreeMap::new();
        let mut first: BTreeMap<(u16, u16), (usize, usize)> = BTreeMap::new();
        for c in 0..n {
            let f = found[c];
            if f.src == NONE || f.lose_src == NONE {
                continue;
            }
            if f.plate != f.lose_plate {
                let pair = (f.plate.min(f.lose_plate), f.plate.max(f.lose_plate));
                if !self.over.contains_key(&pair) {
                    let e = first.entry(pair).or_insert((0, 0));
                    if f.plate == pair.0 { e.0 += 1 } else { e.1 += 1 }
                }
            }
            let a = self.grid.area_km2(c);
            let lose_kind = old.kind[f.lose_src as usize];
            if lose_kind.floats() {
                // a collision: the crust that would go down thickens a belt
                belt_src.push(c as u32);
                belt_vol.push(old.thick[f.lose_src as usize] as f64 * a * self.s.belt_keep);
                new.what[c] = new.what[c].over(What::Collision);
                let pair = (f.plate.min(f.lose_plate), f.plate.max(f.lose_plate));
                *met.entry(pair).or_insert(0.0) += a;
                log.collision_km2 += a;
            } else {
                trench_src.push(c as u32);
                trench_plate.push(f.plate);
                trench_down.push(f.lose_plate);
                trench_area.push(a);
                if self.s.shorten && new.kind[c].floats() {
                    // the riding plate's motion toward the trench in the
                    // plates' own frame, against the convergence: the share
                    // of the floor going down here that the margin's
                    // shortening matches (Vd = 0.14 Vup, the central Andes)
                    let p = self.grid.centre(c);
                    let v_up = scale(cross(self.plates[f.plate as usize].spin, p), rk);
                    let v_down = scale(cross(self.plates[f.lose_plate as usize].spin, p), rk);
                    let conv = add(v_down, scale(v_up, -1.0));
                    let speed = norm(conv);
                    let toward = -dot(v_up, conv) / speed.max(1e-12);
                    log.riding_km2 += a;
                    if speed > 1e-9 && toward > 0.0 {
                        log.advancing_km2 += a;
                        let share = (self.s.shorten_share * toward / speed).min(1.0);
                        fold_src.push(c as u32);
                        fold_plate.push(f.plate);
                        fold_down.push(f.lose_plate);
                        fold_vol.push(share * a * new.thick[c] as f64);
                    }
                }
                new.what[c] = new.what[c].over(What::Trench);
                log.subducted_km2 += a;
            }
        }
        for (pair, (lo, hi)) in first {
            self.over.insert(pair, if lo >= hi { pair.0 } else { pair.1 });
        }
        // 4. where plates part: fill the gaps from their edges inward
        let mut gaps: Vec<u32> = (0..n as u32).filter(|&c| found[c as usize].src == NONE).collect();
        let thin_per_km = 1.0 / self.s.rift_km;
        while !gaps.is_empty() {
            let mut ring: Vec<(u32, Option<(u32, f32)>, u16)> = Vec::new();
            let mut rest: Vec<u32> = Vec::new();
            for &g in &gaps {
                let gu = g as usize;
                let nb = self.grid.neighbours(gu);
                let mut count = 0usize;
                let mut floats = 0usize;
                let mut thickest: Option<u32> = None;
                let mut votes: BTreeMap<u16, usize> = BTreeMap::new();
                for &d in nb.all() {
                    let du = d as usize;
                    if new.plate[du] == u16::MAX {
                        continue;
                    }
                    count += 1;
                    *votes.entry(new.plate[du]).or_insert(0) += 1;
                    if new.kind[du].floats() {
                        floats += 1;
                        if thickest.is_none_or(|t| new.thick[du] > new.thick[t as usize]) {
                            thickest = Some(d);
                        }
                    }
                }
                if count == 0 {
                    rest.push(g);
                    continue;
                }
                let plate = votes.iter().fold((u16::MAX, 0usize), |b, (&k, &v)| if v > b.1 { (k, v) } else { b }).0;
                let stretch = if floats * 2 > count {
                    let t = thickest.unwrap();
                    let thin = m::exp(-(self.grid.distance_km(gu, t as usize) * thin_per_km)) as f32;
                    let th = new.thick[t as usize] * thin;
                    if th >= 22.0 { Some((t, th)) } else { None }
                } else {
                    None
                };
                ring.push((g, stretch, plate));
            }
            if ring.is_empty() {
                break;
            }
            for &(g, stretch, plate) in &ring {
                let gu = g as usize;
                let a = self.grid.area_km2(gu);
                new.plate[gu] = plate;
                match stretch {
                    Some((t, th)) => {
                        let tu = t as usize;
                        new.kind[gu] = new.kind[tu];
                        new.born[gu] = new.born[tu];
                        new.thick[gu] = th;
                        new.what[gu] = new.what[tu].over(What::Rift);
                        new.gain[gu] = new.gain[tu];
                        new.origin[gu] = new.origin[tu];
                        let (src, dst) = (tu * e, gu * e);
                        new.past.copy_within(src..src + e, dst);
                        new.mass.copy_within(src..src + e, dst);
                        if !new.deep.is_empty() {
                            new.deep.copy_within(src..src + e, dst);
                            new.relief[gu] = new.relief[tu];
                            new.baked[gu] = new.baked[tu];
                            new.worn[gu] = new.worn[tu];
                            new.laid[gu] = new.laid[tu];
                        }
                        if !new.risen.is_empty() {
                            new.risen[gu] = new.risen[tu];
                            new.held[gu] = new.held[tu];
                        }
                        if !new.cover.is_empty() {
                            new.cover[gu] = new.cover[tu];
                        }
                        if !new.fold.is_empty() {
                            new.fold[gu] = new.fold[tu];
                            new.fold_w[gu] = new.fold_w[tu];
                        }
                        log.rift_km2 += a;
                    }
                    None => {
                        let p = self.grid.centre(gu);
                        let lat = (m::asin(p[2]).to_degrees().round()) as i8;
                        new.kind[gu] = Kind::Ocean;
                        new.born[gu] = t_now as f32;
                        new.thick[gu] = 7.0;
                        new.what[gu] = What::Ridge;
                        new.gain[gu] = 0.0;
                        new.origin[gu] = f3(p);
                        if !new.deep.is_empty() {
                            // new floor: the ridge's own height, nothing worn or laid
                            new.relief[gu] = 0.0;
                            new.baked[gu] = 0.0;
                            new.worn[gu] = 0.0;
                            new.laid[gu] = 0.0;
                            for k in 0..e {
                                new.deep[gu * e + k] = [0, 0];
                            }
                        }
                        if !new.risen.is_empty() {
                            new.risen[gu] = 0.0;
                            new.held[gu] = 0.0;
                        }
                        if !new.cover.is_empty() {
                            new.cover[gu] = 0.0;
                        }
                        if !new.fold.is_empty() {
                            new.fold[gu] = 0.0;
                            new.fold_w[gu] = 0.0;
                        }
                        for k in 0..e {
                            new.mass[gu * e + k] = NONE;
                            new.past[gu * e + k] = if k < era {
                                Era { lat, what: What::Unmade, height_hm: -40, climate: self.sea_climate[k][(lat as i32 + 90).clamp(0, 180) as usize], gain_qkm: 0 }
                            } else {
                                BLANK
                            };
                        }
                        log.new_ocean_km2 += a;
                    }
                }
            }
            gaps = rest;
        }
        // a lone cell of one plate inside another (a speck left where two
        // plates were sampled side by side) joins the plate round it
        let specks: Vec<(usize, u16)> = {
            let pl = &new.plate;
            (0..n)
                .into_par_iter()
                .filter_map(|c| {
                    let nb = self.grid.neighbours(c);
                    let sides = nb.sides();
                    if sides.iter().any(|&d| pl[d as usize] == pl[c]) {
                        return None;
                    }
                    let mut best = (u16::MAX, 0usize);
                    for &d in sides {
                        let k = pl[d as usize];
                        let count = sides.iter().filter(|&&x| pl[x as usize] == k).count();
                        if count > best.1 || (count == best.1 && k < best.0) {
                            best = (k, count);
                        }
                    }
                    if best.1 >= 3 { Some((c, best.0)) } else { None }
                })
                .collect()
        };
        for (c, k) in specks {
            new.plate[c] = k;
        }
        self.crust = new;
        // 5. collision belts: the thickening spread over a bell on both sides of the suture
        if !belt_src.is_empty() {
            let max_km = (2.5 * self.s.belt_km) as f32;
            let kind = &self.crust.kind;
            self.reach.run(&self.grid, &belt_src, max_km, |c, _| kind[c].floats());
            let bw = |d: f32| m::exp(-m::powi(d as f64 / self.s.belt_km, 2));
            let mut wsum = vec![0.0f64; belt_src.len()];
            for &c in &self.reach.seen {
                let cu = c as usize;
                wsum[self.reach.from[cu] as usize] += bw(self.reach.dist[cu]) * self.grid.area_km2(cu);
            }
            for &c in &self.reach.seen {
                let cu = c as usize;
                let s = self.reach.from[cu] as usize;
                let w = bw(self.reach.dist[cu]);
                let add = belt_vol[s] * w / wsum[s].max(1e-9);
                let was = self.crust.thick[cu];
                self.crust.thick[cu] = (was + add as f32).min(65.0);
                self.crust.gain[cu] += (self.crust.thick[cu] - was).max(0.0);
                log.belt_km3 += (self.crust.thick[cu] - was).max(0.0) as f64 * self.grid.area_km2(cu);
                if w > 0.3 {
                    self.crust.what[cu] = self.crust.what[cu].over(What::Collision);
                }
            }
        }
        // 6. arcs behind the trenches, fed by the ocean floor going down.
        // Off `arc_whole`, each trench cell's yield is laid over the cells
        // nearest it, so that a front-row trench cell's falls on itself; with
        // it, each trench's (its pair of plates) is pooled and laid over the
        // bell behind the whole trench, as the margins' folding is (6b).
        self.arc_now = vec![0.0; n];
        if !trench_src.is_empty() {
            let (arc_km, arc_w) = (self.s.arc_km, self.s.arc_width_km);
            let max_km = (arc_km + 2.5 * arc_w) as f32;
            let plate = &self.crust.plate;
            self.reach.run(&self.grid, &trench_src, max_km, |c, s| plate[c] == trench_plate[s]);
            let aw = |d: f32| m::exp(-m::powi((d as f64 - arc_km) / arc_w, 2));
            // the pool each trench cell's floor goes into, and each pool's floor, km²
            let (pool, floor): (Vec<usize>, Vec<f64>) = if self.s.arc_whole {
                let pairs: BTreeMap<(u16, u16), usize> = trench_plate.iter().zip(&trench_down).map(|(&a, &b)| (a, b)).collect::<std::collections::BTreeSet<_>>().into_iter().enumerate().map(|(i, k)| (k, i)).collect();
                let pool: Vec<usize> = trench_plate.iter().zip(&trench_down).map(|(&a, &b)| pairs[&(a, b)]).collect();
                let mut floor = vec![0.0f64; pairs.len()];
                for (s, &a) in trench_area.iter().enumerate() {
                    floor[pool[s]] += a;
                }
                (pool, floor)
            } else {
                ((0..trench_src.len()).collect(), trench_area.clone())
            };
            let mut wsum = vec![0.0f64; floor.len()];
            for &c in &self.reach.seen {
                let cu = c as usize;
                wsum[pool[self.reach.from[cu] as usize]] += aw(self.reach.dist[cu]) * self.grid.area_km2(cu);
            }
            for &c in &self.reach.seen {
                let cu = c as usize;
                let s = pool[self.reach.from[cu] as usize];
                let d = self.reach.dist[cu];
                let w = aw(d);
                let add = (floor[s] * self.s.arc_yield_km * w / wsum[s].max(1e-9)) as f32;
                let cap: f32 = if self.crust.kind[cu] == Kind::Ocean { 28.0 } else { 70.0 };
                let was = self.crust.thick[cu];
                self.crust.thick[cu] = (was + add).min(cap.max(was));
                self.crust.gain[cu] += self.crust.thick[cu] - was;
                log.arc_km3 += (self.crust.thick[cu] - was) as f64 * self.grid.area_km2(cu);
                if d < 40.0 {
                    log.arc_edge_km3 += (self.crust.thick[cu] - was) as f64 * self.grid.area_km2(cu);
                }
                self.arc_now[cu] = self.arc_now[cu].max(w as f32);
                if w > 0.5 {
                    self.crust.what[cu] = self.crust.what[cu].over(What::Arc);
                    if self.crust.kind[cu] == Kind::Ocean && self.crust.thick[cu] > 20.0 {
                        self.crust.kind[cu] = Kind::Arc;
                        self.crust.born[cu] = t_now as f32;
                    }
                } else if d < 40.0 {
                    self.crust.what[cu] = self.crust.what[cu].over(What::Trench);
                }
            }
        }
        // 6b. with `shorten`: a riding continent's margin folded behind its
        // arc, the volume spread over a bell `shorten_km` behind the trench
        // on the riding plate's floating crust. The volume of each trench
        // (the riding plate and the plate going down under it) is spread
        // over the bell behind the whole trench, each cell by its distance
        // from the nearest of the trench's cells: the trench is several cells
        // deep in a step, and the cells behind it are all nearest its back
        // row, so a cell's own share of the bell would leave the front rows'
        // volume nowhere to go. A trench whose crust behind does not reach
        // the bell's middle folds nothing.
        if !fold_src.is_empty() {
            let (mid, wid) = (self.s.shorten_km, self.s.shorten_width_km);
            let max_km = (mid + 2.5 * wid) as f32;
            let (plate, kind) = (&self.crust.plate, &self.crust.kind);
            self.reach.run(&self.grid, &fold_src, max_km, |c, s| plate[c] == fold_plate[s] && kind[c].floats());
            let bw = |d: f32| m::exp(-m::powi((d as f64 - mid) / wid, 2));
            // the trenches, numbered in the order of their pairs of plates
            let pairs: BTreeMap<(u16, u16), usize> = fold_plate.iter().zip(&fold_down).map(|(&a, &b)| (a, b)).collect::<std::collections::BTreeSet<_>>().into_iter().enumerate().map(|(i, k)| (k, i)).collect();
            let trench: Vec<usize> = fold_plate.iter().zip(&fold_down).map(|(&a, &b)| pairs[&(a, b)]).collect();
            let mut vol = vec![0.0f64; pairs.len()];
            for (s, &v) in fold_vol.iter().enumerate() {
                vol[trench[s]] += v;
            }
            let mut wsum = vec![0.0f64; pairs.len()];
            let mut far = vec![0.0f32; pairs.len()];
            for &c in &self.reach.seen {
                let cu = c as usize;
                let t = trench[self.reach.from[cu] as usize];
                wsum[t] += bw(self.reach.dist[cu]) * self.grid.area_km2(cu);
                far[t] = far[t].max(self.reach.dist[cu]);
            }
            log.fold_lost_km3 += (0..pairs.len()).filter(|&t| (far[t] as f64) < mid).map(|t| vol[t]).sum::<f64>();
            log.fold_asked_km3 += (0..pairs.len()).filter(|&t| (far[t] as f64) >= mid).map(|t| vol[t]).sum::<f64>();
            for &c in &self.reach.seen {
                let cu = c as usize;
                let t = trench[self.reach.from[cu] as usize];
                if (far[t] as f64) < mid {
                    continue;
                }
                let w = bw(self.reach.dist[cu]);
                let add = (vol[t] * w / wsum[t].max(1e-9)) as f32;
                let was = self.crust.thick[cu];
                self.crust.thick[cu] = (was + add).min(70.0f32.max(was));
                self.crust.fold[cu] += self.crust.thick[cu] - was;
                log.folded_km3 += (self.crust.thick[cu] - was) as f64 * self.grid.area_km2(cu);
                self.crust.fold_w[cu] = self.crust.fold_w[cu].max(w as f32);
            }
        }
        self.trench_cells = trench_src;
        self.trench_plate = trench_plate;
        // 7. hotspots
        for h in 0..self.hotspots.len() {
            let hc = self.grid.cell_of(self.hotspots[h]) as u32;
            let width = self.s.hotspot_width_km;
            self.reach.run(&self.grid, &[hc], (2.5 * width) as f32, |_, _| true);
            for &c in &self.reach.seen {
                let cu = c as usize;
                let w = m::exp(-m::powi(self.reach.dist[cu] as f64 / width, 2));
                let cap = if self.crust.kind[cu] == Kind::Ocean { 25.0 } else { 70.0 };
                let t = self.crust.thick[cu];
                if t < cap {
                    self.crust.thick[cu] = (t + (self.s.hotspot_km_per_era * dt * w) as f32).min(cap);
                    self.crust.gain[cu] += self.crust.thick[cu] - t;
                }
                if w > 0.3 {
                    self.crust.what[cu] = self.crust.what[cu].over(What::Hotspot);
                }
            }
        }
        // 8. thickened crust settles back
        let years = dt * self.s.era_myr;
        // with deep time the wear does the land's settling: by rule only for
        // the share of the era its wear does not last
        let by_rule = if self.s.deep.on { (1.0 - self.s.deep.time).max(0.0) } else { 1.0 };
        let keep_land = m::exp(-years * by_rule / self.s.relax_myr) as f32;
        let keep_sea = m::exp(-years / (0.5 * self.s.relax_myr)) as f32;
        let crust = &mut self.crust;
        crust.thick.par_iter_mut().zip(crust.kind.par_iter()).for_each(|(t, &k)| {
            let s = settled(k);
            if *t > s {
                *t = s + (*t - s) * if k == Kind::Ocean { keep_sea } else { keep_land };
            }
        });
        // 9. plates long in collision are welded into one
        for (&pair, &area) in &met {
            if area >= self.s.weld_step_km2 {
                *self.together.entry(pair).or_insert(0.0) += area;
            }
        }
        let ripe: Vec<(u16, u16)> = self.together.iter().filter(|&(_, &t)| t >= self.s.weld_km2).map(|(&p, _)| p).collect();
        if !ripe.is_empty() {
            let areas = self.plate_areas();
            for (a, b) in ripe {
                self.together.remove(&(a, b));
                if !self.plates[a as usize].alive || !self.plates[b as usize].alive {
                    continue;
                }
                let (keep, gone) = if areas[a as usize] >= areas[b as usize] { (a, b) } else { (b, a) };
                self.merge(gone, keep);
                log.welds += 1;
            }
        }
        self.log[era] = log;
    }

    /// The era's folding booked into its record (with `shorten`): shortening
    /// is folding, not magma, so where the era's mark is not an arc's its
    /// fold joins the era's gain and the cell is marked a belt's where the
    /// folded bell weighed more than 0.3 (as the collision belts are marked),
    /// so that the rock folds and bakes there; where the mark is an arc's,
    /// the record keeps the arc's magma alone, so that the arc's granite,
    /// copper and gold (`rock::What::Arc`) do not move with the folding.
    fn book_folding(&mut self) {
        if self.crust.fold.is_empty() {
            return;
        }
        let c = &mut self.crust;
        for i in 0..c.fold.len() {
            if c.what[i] == What::Arc {
                continue;
            }
            c.gain[i] += c.fold[i];
            if c.fold_w[i] > 0.3 {
                c.what[i] = c.what[i].over(What::Collision);
            }
        }
    }

    /// Plate `gone` becomes part of plate `keep`.
    fn merge(&mut self, gone: u16, keep: u16) {
        self.merged.push((gone, keep));
        for p in self.crust.plate.iter_mut() {
            if *p == gone {
                *p = keep;
            }
        }
        self.plates[gone as usize].alive = false;
        self.over.retain(|&(a, b), _| a != gone && b != gone);
        let old: Vec<((u16, u16), f64)> = std::mem::take(&mut self.together).into_iter().collect();
        for ((a, b), t) in old {
            let a = if a == gone { keep } else { a };
            let b = if b == gone { keep } else { b };
            if a != b {
                let pair = (a.min(b), a.max(b));
                *self.together.entry(pair).or_insert(0.0) += t;
            }
        }
    }

    /// The plate splits along a ragged line through the middle of its
    /// continents, and the two halves part.
    fn split(&mut self, k: u16, rng: &mut Stream) {
        let c = self.centroid(k, true);
        let r = rng.on_sphere();
        let nrm = unit(add(r, scale(c, -dot(r, c))));
        let m = self.plates.len() as u16;
        let seed = self.split_seed.wrapping_add(m as u64 * 0x9E37);
        let rk = self.s.radius_km;
        let side: Vec<bool> = (0..self.cells())
            .into_par_iter()
            .map(|cell| {
                if self.crust.plate[cell] != k {
                    return false;
                }
                let p = self.grid.centre(cell);
                dot(p, nrm) + 0.12 * fbm(p, rk, 150.0, seed, 3, 0.5) > 0.0
            })
            .collect();
        for (cell, &s) in side.iter().enumerate() {
            if s {
                self.crust.plate[cell] = m;
            }
        }
        let a = unit(cross(c, nrm));
        let sp = rng.uniform(self.s.speed_min_km, self.s.speed_max_km) / rk;
        let spin = self.plates[k as usize].spin;
        self.plates.push(Plate { spin: add(spin, scale(a, 0.5 * sp)), alive: true });
        self.plates[k as usize].spin = add(spin, scale(a, -0.5 * sp));
    }

    /// Plates smaller than one per cent of the surface are taken in by the
    /// neighbour they share the longest edge with.
    fn absorb_tiny(&mut self) -> usize {
        let mut absorbed = 0;
        loop {
            let areas = self.plate_areas();
            let total = self.grid.total_area_km2();
            let tiny = (0..self.plates.len()).find(|&k| self.plates[k].alive && areas[k] < 0.01 * total);
            let Some(k) = tiny else { break };
            if self.alive() <= 2 {
                break;
            }
            let mut edge: BTreeMap<u16, usize> = BTreeMap::new();
            for c in 0..self.cells() {
                if self.crust.plate[c] as usize != k {
                    continue;
                }
                for &d in self.grid.neighbours(c).sides() {
                    let p = self.crust.plate[d as usize];
                    if p as usize != k {
                        *edge.entry(p).or_insert(0) += 1;
                    }
                }
            }
            let keep = edge.iter().fold((u16::MAX, 0usize), |b, (&p, &v)| if v > b.1 { (p, v) } else { b }).0;
            if keep == u16::MAX {
                self.plates[k].alive = false;
            } else {
                self.merge(k as u16, keep);
            }
            absorbed += 1;
        }
        absorbed
    }

    /// Height of every cell before the sea is put on it, metres: from the
    /// crust (`raw_height`), with today's trenches and volcanoes, smoothed over
    /// about 12 km so that a continent's edge falls as a slope, and roughened by
    /// noise read where the crust was made, so that it moves with the crust.
    /// Broad swells and basins of the mantle beneath (`swell_m`), some 300 km
    /// across, stay put as the crust passes over them, so that the sea floods
    /// a continent's low middle in one era and leaves it in the next.
    fn heights(&mut self, t_now: f64) -> Vec<f32> {
        let n = self.cells();
        let raw: Vec<f32> = {
            let c = &self.crust;
            let arc = &self.arc_now;
            // today's arcs stand `arc_bump_m` above what their crust holds up (1,200 m as the game comes)
            let bump = self.s.arc_bump_m as f32;
            (0..n)
                .into_par_iter()
                .map(|i| raw_height(c.kind[i], (t_now as f32 - c.born[i]).max(0.0), c.thick[i]) + bump * arc[i])
                .collect()
        };
        let mut raw = raw;
        // forelands (deep time B, with `deep.rock`): the rule above floats
        // each column on its own; a thickened belt's root is borne more
        // widely, as the mean of the thickening round it, so the crust
        // beside a belt bows down by that mean less its own, times the
        // rebound (0.85 of a metre for each metre of crust). Worked out from
        // the crust as it is, so a basin lasts while its range stands thick
        // and comes back up as the range wears. Only the bowing down is
        // taken: a narrow belt held up by the plate's strength alone would
        // stand far higher than any range does.
        if let Some(f) = self.deep_sp.as_ref().and_then(|sp| sp.foreland.as_ref()) {
            let c = &self.crust;
            let m: Vec<f32> = (0..n).map(|i| if c.kind[i] == Kind::Continent { 1000.0 * (c.thick[i] - 35.0).max(0.0) } else { 0.0 }).collect();
            let wide = f.apply(&self.grid, &[&m]).remove(0);
            let r = self.s.deep.rebound as f32;
            for i in 0..n {
                if wide[i] > m[i] {
                    raw[i] -= r * (wide[i] - m[i]);
                }
            }
        }
        if !self.trench_cells.is_empty() {
            let plate = &self.crust.plate;
            let tp = &self.trench_plate;
            self.reach.run(&self.grid, &self.trench_cells, 60.0, |c, s| plate[c] != tp[s] || c == self.trench_cells[s] as usize);
            for &c in &self.reach.seen {
                let cu = c as usize;
                let d = self.reach.dist[cu] as f64;
                if self.crust.plate[cu] != self.trench_plate[self.reach.from[cu] as usize] {
                    raw[cu] -= (2500.0 * m::exp(-m::powi(d / 25.0, 2))) as f32;
                }
            }
        }
        let smooth = blur(&self.grid, &raw, 12.0);
        // volcanoes on the ocean floor: the smoothing spreads a pile of
        // volcanic crust (a hotspot's chain, an island arc) into a low swell;
        // `volcano` gives it back its peaks (`peaks`), clumped by noise that
        // moves with the crust, so that a chain stands up as islands with gaps
        self.peaks = if self.s.volcano > 0.0 {
            let c = &self.crust;
            let pile: Vec<f32> = (0..n).into_par_iter().map(|i| if c.kind[i] == Kind::Continent { 0.0 } else { (c.thick[i] - 7.0).clamp(0.0, 21.0) * 350.0 }).collect();
            let spread = blur(&self.grid, &pile, 12.0);
            let (rk, seed, volcano) = (self.s.radius_km, self.noise_seed, self.s.volcano);
            let origin = &c.origin;
            (0..n)
                .into_par_iter()
                .map(|i| {
                    let sharp = (pile[i] - spread[i]).clamp(0.0, PEAK_M);
                    if sharp <= 0.0 {
                        return 0.0;
                    }
                    let clump = 0.5 + 0.5 * fbm(d3(origin[i]), rk, 45.0, seed ^ 0x5EA, 3, 0.5);
                    (volcano * 2.0 * smoothstep(0.35, 0.75, clump)) as f32 * sharp
                })
                .collect()
        } else {
            Vec::new()
        };
        let rk = self.s.radius_km;
        let seed = self.noise_seed;
        let swell = self.s.swell_m;
        let rough_m = self.s.rough_m;
        let origin = &self.crust.origin;
        let grid = &self.grid;
        (0..n)
            .into_par_iter()
            .map(|i| {
                let rough = rough_m * fbm(d3(origin[i]), rk, 90.0, seed, 5, 0.55);
                // the mantle's swells and basins stay where they are as the crust passes over
                let lift = swell * fbm(grid.centre(i), rk, 300.0, seed ^ 0xD7, 3, 0.5) * 2.0;
                smooth[i] + (rough + lift) as f32
            })
            .collect()
    }

    /// The trench's trough: the cells of the plate riding over a trench that
    /// `heights` pulls down for it (within 60 km of the trench's edge), held
    /// there by the plate going down and not by their own crust.
    fn trough(&mut self) -> Vec<bool> {
        let mut out = vec![false; self.cells()];
        if !self.trench_cells.is_empty() {
            let plate = &self.crust.plate;
            let tp = &self.trench_plate;
            self.reach.run(&self.grid, &self.trench_cells, 60.0, |c, s| plate[c] != tp[s] || c == self.trench_cells[s] as usize);
            for &c in &self.reach.seen {
                let cu = c as usize;
                out[cu] = self.crust.plate[cu] != self.trench_plate[self.reach.from[cu] as usize];
            }
        }
        out
    }

    /// The sea's level for this era's heights, set before the volcanoes'
    /// peaks are put on, and the heights with the peaks put on the sea floor:
    /// the islands stand up out of the sea and the continents keep their
    /// coasts, so the land is a little more than `land_share`.
    fn sea_and_peaks(&self, h: &mut [f32]) -> f32 {
        let sea = sea_level(&self.grid, h, self.s.land_share);
        if !self.peaks.is_empty() {
            h.par_iter_mut().zip(self.peaks.par_iter()).for_each(|(v, &p)| {
                if *v < sea {
                    *v = (*v + p).min(sea + ISLAND_TOP_M);
                }
            });
        }
        sea
    }

    /// Deep time: the plates' heights as `heights` gives them, the same with
    /// the worn relief on them (the volcanoes' new growth put into the relief
    /// first, where the ground lies below the sea, as `sea_and_peaks` puts it),
    /// and the sea's level, set on the heights with the relief.
    fn deep_heights(&mut self, t_now: f64) -> (Vec<f32>, Vec<f32>, f32) {
        let plain = self.heights(t_now);
        let mut h: Vec<f32> = plain.iter().zip(&self.crust.relief).map(|(&a, &r)| a + r).collect();
        let mut sea = sea_level(&self.grid, &h, self.s.land_share);
        if self.s.deep.water {
            // the sea holds the same water every era: worn land may drown,
            // and old cold ocean floor, lying deeper, draws it off the
            // continents (with `ocean`, more or less water than the first
            // era's sea at `land_share` holds)
            let first = self.water_km3 <= 0.0;
            if first {
                self.water_km3 = water_below(&self.grid, &h, sea) * self.s.deep.ocean.max(0.0);
            }
            if !first || self.s.deep.ocean != 1.0 {
                sea = held_sea(&self.grid, &h, self.water_km3);
            }
        }
        if !self.peaks.is_empty() {
            for c in 0..h.len() {
                let grow = self.peaks[c] - self.crust.baked[c];
                if grow > 0.0 && h[c] < sea {
                    let add = grow.min((sea + ISLAND_TOP_M - h[c]).max(0.0));
                    self.crust.relief[c] += add;
                    h[c] += add;
                    self.crust.baked[c] = self.peaks[c];
                }
            }
        }
        (plain, h, sea)
    }

    /// Deep time: the rivers wear the land for `myr` of era `era` on the
    /// plates' grid, in the climate of the land as it stands (`cg`, as warm as
    /// the era); the rock they take off thins the floating crust and what they
    /// lay thickens it, and the worn surface's departure from the plates'
    /// heights goes into the relief. First the pits the carrying of the relief
    /// broke into the land are filled (`Deep::pit_m`). With `before`, the
    /// heights the wear starts from are kept on the film's grid. With
    /// `Deep::rise`, the stretch's thickening rises through the wear's steps
    /// (`share` of it; the rest is held for the 500 m wear).
    #[allow(clippy::too_many_arguments)]
    fn deep_stretch(&mut self, era: usize, t_now: f64, myr: f64, warmth_c: f64, cg: &Grid, rough: Option<u64>, wander_seed: u64, before: Option<(&Grid, &mut Vec<Frame>)>, share: f64) -> (crate::deep::Stretch, climate::Climate) {
        let n = self.cells();
        let t0 = std::time::Instant::now();
        let (plain, abs, sea) = self.deep_heights(t_now);
        let tf = std::time::Instant::now();
        let mut z0: Vec<f64> = abs.iter().map(|&v| (v - sea) as f64).collect();
        let (hollow_carried, hollow_before) = if self.s.deep.pit_m > 0.0 {
            let (a, b, raise) = crate::wear::fill_pits(&self.grid, &mut z0, self.s.deep.pit_m);
            for c in 0..n {
                self.crust.relief[c] += raise[c];
            }
            (a, b)
        } else {
            let h = crate::wear::hollow_share(&self.grid, &z0);
            (h, h)
        };
        let mut flood_s = tf.elapsed().as_secs_f64();
        if let Some((fg, frames)) = before {
            let h: Vec<f32> = z0.iter().map(|&v| v as f32).collect();
            frames.push(self.frame(fg, &h, 0.0));
        }
        let rel: Vec<f32> = z0.iter().map(|&v| v as f32).collect();
        let clim = climate::run(cg, &self.grid.resample(&rel, cg), &self.s.climate, warmth_c);
        let (run, ev) = crate::wear::water_mm(&clim, self.s.climate.tilt_deg);
        let climate_s = t0.elapsed().as_secs_f64();
        // with the delta, its front ends where the crust that does not float
        // lies deeper than the ice age's fall of the sea, as in the 500 m wear,
        // and where a trench holds the sea floor down that deep: what reaches
        // a trench goes down with the plate (laid there, it would be kept as
        // relief and stand kilometres high once the trench had moved on)
        let ocean: Vec<bool> = if self.s.deep.delta {
            let trough = self.trough();
            (0..n).map(|c| !self.crust.kind[c].floats() || trough[c]).collect()
        } else {
            Vec::new()
        };
        let d = &self.s.deep;
        // with the cover (part B) the basement wears as gneiss does, 0.5 of
        // sandstone's, and the cover `Deep::cover` times faster
        let cover_on = !self.crust.cover.is_empty();
        let base = if cover_on { 0.5 } else { 1.0 };
        let erod: Vec<f32> = (0..n).map(|c| (base * d.soft * if self.crust.kind[c].floats() && self.crust.thick[c] > 45.0 { 0.6 } else { 1.0 }) as f32).collect();
        let steps = ((d.steps as f64 * myr / (self.s.era_myr * d.time.max(1e-9))).round() as usize).max(1);
        let wander = crate::wear::Wander { amount: self.s.wear.wander.max(0.0), seed: wander_seed };
        let t1 = std::time::Instant::now();
        let sp = self.deep_sp.as_ref().expect("deep time's spreads");
        // the ranges rise while they wear: the continents' thickening not yet
        // risen is taken off the land the wear starts from, at the plates'
        // own 150 m a km, and given back through its steps; what the last
        // era's wear does not last to raise waits for the 500 m wear
        let mut start = z0.clone();
        let mut rise: Vec<f32> = Vec::new();
        if d.rise && !self.crust.risen.is_empty() {
            rise = vec![0.0; n];
            // the continents' thickening this stretch, km
            // (with `shorten`, the margins' folding too)
            let gained = |crust: &Crust, c: usize| if crust.fold.is_empty() { crust.gain[c] } else { crust.gain[c] + crust.fold[c] };
            let pend: Vec<f32> = (0..n).map(|c| if self.crust.kind[c] == Kind::Continent { (gained(&self.crust, c) - self.crust.risen[c]).max(0.0) } else { 0.0 }).collect();
            let crust = &mut self.crust;
            for c in 0..n {
                crust.risen[c] = crust.risen[c].max(gained(crust, c));
                let g = pend[c];
                if g <= 0.0 {
                    continue;
                }
                let lift = 150.0 * g;
                start[c] -= lift as f64;
                rise[c] = lift * share as f32;
                crust.held[c] += lift * (1.0 - share as f32);
            }
        }
        let cover: &[f32] = &self.crust.cover;
        let out = crate::wear::deep_wear(&self.grid, start, cg, &run, &ev, &erod, d, sp, &self.s.wear, myr, steps, wander, rough, &rise, cover, &ocean, self.s.climate.glacial_sea_m.max(0.0));
        let th = std::time::Instant::now();
        let hollow_after = crate::wear::hollow_share(&self.grid, &out.z);
        flood_s += th.elapsed().as_secs_f64();
        let wear_s = t1.elapsed().as_secs_f64();
        let stats = |z: &[f64]| -> (f64, f64) {
            let mut v: Vec<(f64, f64)> = (0..n).filter(|&c| z[c] > 0.0).map(|c| (z[c], self.grid.area_km2(c))).collect();
            let total: f64 = v.iter().map(|x| x.1).sum();
            let mean = v.iter().map(|x| x.0 * x.1).sum::<f64>() / total.max(1e-9);
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut got = 0.0;
            let median = v.iter().find(|x| {
                got += x.1;
                got >= total / 2.0
            }).map_or(0.0, |x| x.0);
            (mean, median)
        };
        let (mean_before, median_before) = stats(&z0);
        let (mean_after, median_after) = stats(&out.z);
        // the crust: thinned by what was worn off it, thickened by what was laid
        let t2 = std::time::Instant::now();
        for c in 0..n {
            if self.crust.kind[c].floats() {
                self.crust.thick[c] = (self.crust.thick[c] + (out.laid[c] - out.worn[c]) / 1000.0).max(1.0);
            }
            self.crust.worn[c] += out.worn[c];
            self.crust.laid[c] += out.laid[c];
            if cover_on {
                self.crust.cover[c] = (self.crust.cover[c] - out.worn[c]).max(0.0) + out.laid[c];
            }
        }
        let plain2 = self.heights(t_now);
        for c in 0..n {
            self.crust.relief[c] += (out.z[c] - z0[c]) as f32 - (plain2[c] - plain[c]);
        }
        let heights_s = t2.elapsed().as_secs_f64();
        let log = crate::deep::Stretch {
            era,
            myr,
            steps,
            climate_s,
            wear_s,
            heights_s,
            parts_s: [out.times[0], out.times[1], out.times[2], out.times[3], flood_s],
            worn_km3: out.worn_km3,
            land_km3: out.land_km3,
            shelf_km3: out.shelf_km3,
            deep_km3: out.deep_km3,
            dust_km3: out.dust_km3,
            spill_km3: out.spill_km3,
            loess_km3: out.loess_km3,
            mean_before,
            mean_after,
            median_before,
            median_after,
            hollow_carried,
            hollow_before,
            hollow_after,
            ice: clim.ice_share(),
        };
        (log, clim)
    }

    /// The plates as they stand within an era, for a screen that watches the
    /// planet being made (`progress::watch`): the heights as the era's end
    /// works them out (`heights`, and with deep time the worn relief on them,
    /// the sea's level and a volcano's new growth as `deep_heights` puts them),
    /// nothing of the crust or the relief changed, so that a planet watched is
    /// the same to the bit as one that is not (`heights` rewrites the peaks it
    /// hands on, which each of their readers works out afresh first).
    fn shot_frame(&mut self, fg: &Grid, t_now: f64) -> Frame {
        let mut h = self.heights(t_now);
        if self.crust.relief.is_empty() {
            let sea = self.sea_and_peaks(&mut h);
            return self.frame(fg, &h, sea);
        }
        for (v, r) in h.iter_mut().zip(&self.crust.relief) {
            *v += r;
        }
        let sea = if self.s.deep.water && self.water_km3 > 0.0 { held_sea(&self.grid, &h, self.water_km3) } else { sea_level(&self.grid, &h, self.s.land_share) };
        if !self.peaks.is_empty() {
            for c in 0..h.len() {
                let grow = self.peaks[c] - self.crust.baked[c];
                if grow > 0.0 && h[c] < sea {
                    h[c] += grow.min((sea + ISLAND_TOP_M - h[c]).max(0.0));
                }
            }
        }
        self.frame(fg, &h, sea)
    }

    fn frame(&self, fg: &Grid, h: &[f32], sea: f32) -> Frame {
        let rel: Vec<f32> = h.iter().map(|&v| v - sea).collect();
        let (height_m, plate) = if fg.n == self.grid.n {
            (rel.iter().map(|&v| v.round().clamp(-32000.0, 32000.0) as i16).collect(), self.crust.plate.clone())
        } else {
            let hs = self.grid.resample(&rel, fg);
            let pl: Vec<u16> = (0..fg.cells()).into_par_iter().map(|c| self.crust.plate[self.grid.cell_of(fg.centre(c))]).collect();
            (hs.iter().map(|&v| v.round().clamp(-32000.0, 32000.0) as i16).collect(), pl)
        };
        Frame { height_m, plate }
    }
}

/// The most a volcano's peak stands above the smoothed sea floor, m (before the
/// clumping, which may double it), and the highest an island so made stands
/// above the sea.
const PEAK_M: f32 = 3000.0;
const ISLAND_TOP_M: f32 = 2500.0;

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The sea's level at which it holds `water_km3` over the heights `h`
/// (`Deep::water`: the sea holds the same water every era).
fn held_sea(grid: &Grid, h: &[f32], water_km3: f64) -> f32 {
    let top = h.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
    let low = h.iter().fold(f32::INFINITY, |a, &b| a.min(b));
    let (mut lo, mut hi) = (low - 1.0, top + 1.0);
    for _ in 0..48 {
        let mid = 0.5 * (lo + hi);
        if water_below(grid, h, mid) < water_km3 { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}

/// The water a sea at `sea` holds over the heights `h`, km³.
fn water_below(grid: &Grid, h: &[f32], sea: f32) -> f64 {
    // summed in the cells' order, so the same in any number of threads
    (0..h.len()).map(|c| ((sea - h[c]).max(0.0) as f64) * grid.area_km2(c) * 1e-3).sum()
}

/// The sea's level that leaves `share` of the surface dry.
pub fn sea_level(grid: &Grid, h: &[f32], share: f64) -> f32 {
    let mut order: Vec<u32> = (0..h.len() as u32).collect();
    order.sort_by(|&a, &b| h[b as usize].total_cmp(&h[a as usize]).then(a.cmp(&b)));
    let want = share * grid.total_area_km2();
    let mut got = 0.0;
    for (k, &c) in order.iter().enumerate() {
        got += grid.area_km2(c as usize);
        if got >= want {
            let next = order.get(k + 1).map_or(h[c as usize] - 1.0, |&d| h[d as usize]);
            return 0.5 * (h[c as usize] + next);
        }
    }
    f32::NEG_INFINITY
}

/// A field smoothed over about `sigma_km`: gathered onto a coarser grid of
/// cells about that size, averaged there with its neighbours twice, and read
/// back. Its cost does not grow with the width of the smoothing.
pub fn blur(grid: &Grid, field: &[f32], sigma_km: f64) -> Vec<f32> {
    let face_km = std::f64::consts::FRAC_PI_2 * grid.radius_km;
    let nc = ((face_km / sigma_km).round() as usize).max(4);
    if nc >= grid.n {
        return field.to_vec();
    }
    let coarse = Grid::new(nc, grid.radius_km);
    let mut sum = vec![0.0f64; coarse.cells()];
    let mut wt = vec![0.0f64; coarse.cells()];
    for c in 0..grid.cells() {
        let k = coarse.cell_of(grid.centre(c));
        let a = grid.area_km2(c);
        sum[k] += field[c] as f64 * a;
        wt[k] += a;
    }
    let mut v: Vec<f64> = (0..coarse.cells()).map(|k| if wt[k] > 0.0 { sum[k] / wt[k] } else { 0.0 }).collect();
    for _ in 0..2 {
        v = (0..coarse.cells())
            .into_par_iter()
            .map(|k| {
                let nb = coarse.neighbours(k);
                let mut s = 2.0 * v[k];
                for &d in nb.all() {
                    s += v[d as usize];
                }
                s / (2.0 + nb.len as f64)
            })
            .collect();
    }
    let vf: Vec<f32> = v.iter().map(|&x| x as f32).collect();
    coarse.resample(&vf, grid)
}

/// Makes a planet.
pub fn make(seed: u64, s: &Settings) -> Planet {
    let grid = Grid::new(s.n, s.radius_km);
    let n = grid.cells();
    let e = s.eras;
    let rk = s.radius_km;
    let total_myr = e as f64 * s.era_myr;

    // the plates: a warped and weighted Voronoi of points spread over the ball
    let mut rp = stream(seed, 1);
    let warp_seed = rp.seed();
    let mut sites: Vec<V3> = Vec::new();
    for _ in 0..s.plates {
        // the best of eight candidates, the one farthest from the sites so far
        let mut best = rp.on_sphere();
        let mut far = sites.iter().map(|&q| angle(best, q)).fold(f64::INFINITY, f64::min);
        for _ in 0..7 {
            let p = rp.on_sphere();
            let d = sites.iter().map(|&q| angle(p, q)).fold(f64::INFINITY, f64::min);
            if d > far {
                best = p;
                far = d;
            }
        }
        sites.push(best);
    }
    let weights: Vec<f64> = (0..s.plates).map(|_| rp.uniform(0.7, 1.3)).collect();
    let plate: Vec<u16> = (0..n)
        .into_par_iter()
        .map(|c| {
            let p = warp(grid.centre(c), rk, 300.0, warp_seed, 0.35);
            (0..sites.len()).map(|k| (angle(p, sites[k]) / weights[k], k)).fold((f64::INFINITY, 0), |b, x| if x.0 < b.0 { x } else { b }).1 as u16
        })
        .collect();

    // the continents: one or two ragged caps holding the continental share
    let mut rc = stream(seed, 2);
    let supers = match s.supercontinents {
        0 => {
            if rc.random() < 0.6 {
                1
            } else {
                2
            }
        }
        k => k.min(2),
    };
    let mut centres = vec![rc.on_sphere()];
    if supers == 2 {
        loop {
            let q = rc.on_sphere();
            if angle(q, centres[0]) > 100f64.to_radians() {
                centres.push(q);
                break;
            }
        }
    }
    let cseed = rc.seed();
    let score: Vec<f32> = (0..n)
        .into_par_iter()
        .map(|c| {
            let p = warp(grid.centre(c), rk, 220.0, cseed, 0.45);
            centres.iter().enumerate().map(|(k, &q)| angle(p, q) * if k == 0 { 1.0 } else { 1.25 }).fold(f64::INFINITY, f64::min) as f32
        })
        .collect();
    let cut = {
        let neg: Vec<f32> = score.iter().map(|&v| -v).collect();
        -sea_level(&grid, &neg, s.continental_share)
    };
    let tseed = rc.seed();
    let crust = Crust {
        plate,
        kind: score.iter().map(|&v| if v < cut { Kind::Continent } else { Kind::Ocean }).collect(),
        born: (0..n)
            .into_par_iter()
            .map(|c| {
                let p = grid.centre(c);
                if score[c] < cut {
                    // shields 300 Myr to 2,000 Myr older than the record
                    -(300.0 + 1700.0 * (0.5 + 0.5 * fbm(p, rk, 400.0, tseed, 3, 0.5)).clamp(0.0, 1.0)) as f32
                } else {
                    -(10.0 + 140.0 * (0.5 + 0.5 * fbm(p, rk, 500.0, tseed ^ 1, 3, 0.5)).clamp(0.0, 1.0)) as f32
                }
            })
            .collect(),
        thick: (0..n)
            .into_par_iter()
            .map(|c| if score[c] < cut { (34.0 + s.crust_noise_km * fbm(grid.centre(c), rk, 250.0, tseed ^ 2, 3, 0.5)) as f32 } else { 7.0 })
            .collect(),
        what: vec![What::Nothing; n],
        gain: vec![0.0; n],
        origin: (0..n).map(|c| f3(grid.centre(c))).collect(),
        past: vec![BLANK; n * e],
        mass: vec![NONE; n * e],
        relief: if s.deep.on { vec![0.0; n] } else { Vec::new() },
        baked: if s.deep.on { vec![0.0; n] } else { Vec::new() },
        worn: if s.deep.on { vec![0.0; n] } else { Vec::new() },
        laid: if s.deep.on { vec![0.0; n] } else { Vec::new() },
        deep: if s.deep.on { vec![[0u16; 2]; n * e] } else { Vec::new() },
        risen: if s.deep.on { vec![0.0; n] } else { Vec::new() },
        held: if s.deep.on { vec![0.0; n] } else { Vec::new() },
        cover: if s.deep.on && s.deep.rock && s.deep.cover > 0.0 { vec![0.0; n] } else { Vec::new() },
        fold: if s.shorten { vec![0.0; n] } else { Vec::new() },
        fold_w: if s.shorten { vec![0.0; n] } else { Vec::new() },
    };

    // the motions: mostly away from the supercontinent the plate is nearest
    let mut rm = stream(seed, 3);
    let mut plates: Vec<Plate> = Vec::new();
    let mut rh = stream(seed, 4);
    let hotspots: Vec<V3> = (0..s.hotspots).map(|_| rh.on_sphere()).collect();
    let mut rn = stream(seed, 5);
    let noise_seed = rn.seed();
    let split_seed = rn.seed();
    let mut w = World {
        s,
        grid: grid.clone(),
        crust,
        plates: Vec::new(),
        hotspots,
        reach: Reach::new(n),
        together: BTreeMap::new(),
        over: BTreeMap::new(),
        trench_cells: Vec::new(),
        trench_plate: Vec::new(),
        arc_now: vec![0.0; n],
        peaks: Vec::new(),
        noise_seed,
        split_seed,
        log: vec![EraLog::default(); e],
        sea_climate: Vec::new(),
        water_km3: 0.0,
        deep_sp: if s.deep.on { Some(crate::wear::DeepSpreads::new(&grid, &s.deep)) } else { None },
        merged: Vec::new(),
    };
    w.plates = (0..s.plates).map(|_| Plate { spin: [0.0; 3], alive: true }).collect();
    for k in 0..s.plates {
        let ck = w.centroid(k as u16, false);
        let cs = *centres.iter().min_by(|a, b| angle(**a, ck).total_cmp(&angle(**b, ck))).unwrap();
        let away = cross(cs, ck);
        let away = if norm(away) < 1e-6 { rm.on_sphere() } else { unit(away) };
        let dir = unit(add(scale(away, 0.65), scale(rm.on_sphere(), 0.35)));
        let speed = rm.uniform(s.speed_min_km, s.speed_max_km) / rk;
        plates.push(Plate { spin: scale(dir, speed), alive: true });
    }
    w.plates = plates;

    let fg = Grid::new(s.n.min(256), rk);
    let mut frames = Vec::new();
    {
        let mut h = w.heights(0.0);
        let sea = w.sea_and_peaks(&mut h);
        frames.push(w.frame(&fg, &h, sea));
    }
    // a screen that watches the planet form has a picture after every step (`progress::watch`)
    let watched = crate::progress::watched();
    let shot = |era: usize, step: usize, frame: Frame, turn: Option<Turn>| crate::progress::show(crate::progress::Shot { era, step, eras: e, steps: s.steps, era_myr: s.era_myr, frame, turn });
    if watched {
        shot(0, 0, frames[0].clone(), None);
    }
    let mut turns: Vec<Turn> = Vec::new();

    let mut rs = stream(seed, 6);
    let mut h_today = Vec::new();
    let mut sea_today = 0.0;
    // the climate: today's on a grid of its own, each past era's on a coarser
    // one, each era as warm as the seed draws it
    let warmth = era_warmth(seed, s);
    let today_grid = Grid::new(s.climate.n.min(s.n), rk);
    let era_grid = Grid::new(s.climate.era_n.min(s.n), rk);
    let to_today: Vec<u32> = (0..n).into_par_iter().map(|c| today_grid.cell_of(grid.centre(c)) as u32).collect();
    let to_era: Vec<u32> = (0..n).into_par_iter().map(|c| era_grid.cell_of(grid.centre(c)) as u32).collect();
    let mut era_climates: Vec<EraClimate> = Vec::new();
    let mut climate_today = None;
    // deep time: the era's stretches end after these steps of the plates
    let stretches = s.deep.stretches.clamp(1, s.steps.max(1));
    let ends: Vec<usize> = (1..=stretches).map(|j| ((j * s.steps) as f64 / stretches as f64).round() as usize).collect();
    let mut deep_log: Vec<crate::deep::Stretch> = Vec::new();
    let mut deep_before: Vec<Frame> = Vec::new();
    let rough_seed = stream(seed, 9).seed();
    let wander_seed = stream(seed, 12).seed();
    for era in 0..e {
        crate::progress::say(format!("the plates, era {} of {e}", era + 1));
        let ids_before = w.crust.plate.clone();
        // the start of an era: motions drift, a plate may split, tiny ones go
        if era > 0 {
            // the continents' gathering: the mean of their crust's positions, as
            // long as 1 when all of it is in one place and near 0 when spread
            let mut lump = [0.0; 3];
            let mut fl = 0.0;
            for c in 0..w.cells() {
                if w.crust.kind[c].floats() {
                    let a = w.grid.area_km2(c);
                    lump = add(lump, scale(w.grid.centre(c), a));
                    fl += a;
                }
            }
            let lump = scale(lump, 1.0 / fl.max(1.0));
            let gathered = norm(lump);
            for k in 0..w.plates.len() {
                if !w.plates[k].alive {
                    continue;
                }
                let ck = w.centroid(k as u16, false);
                let p = &mut w.plates[k];
                let sp = norm(p.spin) * rk * rm.uniform(0.85, 1.15);
                let sp = sp.clamp(s.speed_min_km, s.speed_max_km) / rk;
                let mut dir = unit(add(unit(p.spin), scale(rm.on_sphere(), 0.4)));
                // gathered continents warm the mantle under them, which rises and
                // pushes the plates apart: the more gathered, the stronger the push
                let away = cross(unit(lump), ck);
                if gathered > 1e-6 && norm(away) > 1e-6 {
                    let b = (s.disperse * gathered).min(1.0);
                    dir = unit(add(scale(dir, 1.0 - b), scale(unit(away), b)));
                }
                p.spin = scale(dir, sp);
            }
        }
        let mut want_split = era == 0 || rs.random() < s.split_chance;
        while w.alive() < s.plates + 3 && (want_split || w.alive() + 1 < s.plates) {
            let ca = w.continent_areas();
            let k = (0..w.plates.len()).filter(|&k| w.plates[k].alive).fold((0usize, -1.0f64), |b, k| if ca[k] > b.1 { (k, ca[k]) } else { b }).0;
            w.split(k as u16, &mut rs);
            w.log[era].splits += 1;
            want_split = false;
        }
        w.log[era].absorbed += w.absorb_tiny();
        // how the crust moves this era, for the film: each plate's turn, and the
        // plates the last picture's became as the era began
        let spins = |w: &World| -> Vec<Option<[f32; 3]>> { w.plates.iter().map(|p| p.alive.then(|| f3(p.spin))).collect() };
        let spin = spins(&w);
        let from_ids = relabelled(&ids_before, &w.crust.plate);
        let merged_from = w.merged.len();
        // a step's turn: the plates moving as it began, a step's share of their era's turn, and
        // those welded to another in it (or taken in as the era ended)
        let a_step = |st: usize, spin: &[Option<[f32; 3]>], to: &[(u16, u16)]| Turn { spin: spin.iter().map(|v| v.map(|v| v.map(|x| x / s.steps as f32))).collect(), from: if st == 0 { from_ids.clone() } else { Vec::new() }, to: to.to_vec() };
        let mut last_step = (merged_from, spin.clone());
        let mut from = 0;
        let mut era_clim: Option<climate::Climate> = None;
        for st in 0..s.steps {
            let t_now = (era as f64 + (st + 1) as f64 / s.steps as f64) * s.era_myr;
            last_step = (w.merged.len(), spins(&w));
            w.step(era, 1.0 / s.steps as f64, t_now);
            if s.deep.on && ends.contains(&(st + 1)) {
                // the stretch's share of the era's wear; the last era's stops
                // short of today by the 500 m wear's years (`Deep::leave_fine`)
                let last = era + 1 == e;
                let fine = s.wear.myr_coarse + s.wear.myr_mid + s.wear.myr_fine;
                let span = if last && s.deep.leave_fine { (s.era_myr - fine).max(0.0) } else { s.era_myr };
                let myr = (st + 1 - from) as f64 / s.steps as f64 * span * s.deep.time.max(0.0);
                let rough = if era == 0 && from == 0 { Some(rough_seed) } else { None };
                let before = if from == 0 { Some((&fg, &mut deep_before)) } else { None };
                let share = if last && s.deep.leave_fine { span / s.era_myr } else { 1.0 };
                let (log, clim) = w.deep_stretch(era, t_now, myr, warmth[era] + s.climate.warmth_c, &era_grid, rough, wander_seed ^ (era * 8 + st) as u64, before, share);
                deep_log.push(log);
                // the era's last stretch ends at the era's end: its climate
                // may stand for the era's (`Deep::one_climate`)
                if st + 1 == s.steps && s.deep.one_climate && !last {
                    era_clim = Some(clim);
                }
                from = st + 1;
            }
            if watched && st + 1 < s.steps {
                let frame = w.shot_frame(&fg, t_now);
                shot(era, st + 1, frame, Some(a_step(st, &last_step.1, &w.merged[last_step.0..])));
            }
        }
        w.log[era].absorbed += w.absorb_tiny();
        w.log[era].plates = w.alive();
        w.log[era].floating_share = w.continent_areas().iter().sum::<f64>() / w.grid.total_area_km2();
        // the end of an era: write it into every cell's past
        let t_end = (era + 1) as f64 * s.era_myr;
        let (h, sea) = if s.deep.on {
            let (_, h, sea) = w.deep_heights(t_end);
            // the era's wear and fill go into every cell's past
            let crust = &mut w.crust;
            let (worn, laid) = (&mut crust.worn, &mut crust.laid);
            crust.deep.par_chunks_mut(e).zip(worn.par_iter_mut().zip(laid.par_iter_mut())).for_each(|(rec, (wo, la))| {
                rec[era] = [wo.round().clamp(0.0, 65535.0) as u16, la.round().clamp(0.0, 65535.0) as u16];
                *wo = 0.0;
                *la = 0.0;
            });
            (h, sea)
        } else {
            let mut h = w.heights(t_end);
            let sea = w.sea_and_peaks(&mut h);
            (h, sea)
        };
        w.log[era].sea_m = sea as f64;
        let last = era + 1 == e;
        let (cg, map) = if last { (&today_grid, &to_today) } else { (&era_grid, &to_era) };
        let rel: Vec<f32> = h.iter().map(|&v| v - sea).collect();
        let clim = match era_clim.take() {
            Some(c) => c,
            None => climate::run(cg, &w.grid.resample(&rel, cg), &s.climate, warmth[era] + s.climate.warmth_c),
        };
        w.sea_climate.push(sea_by_latitude(&clim));
        w.book_folding();
        {
            let grid = &w.grid;
            let crust = &mut w.crust;
            let whats = &crust.what;
            let gains = &crust.gain;
            let kinds = &crust.kind;
            let clim = &clim;
            crust.past.par_chunks_mut(e).enumerate().for_each(|(c, past)| {
                let rel = h[c] - sea;
                let mut what = whats[c];
                if what == What::Nothing && kinds[c].floats() && rel < 0.0 && rel > -600.0 {
                    what = What::Shelf;
                }
                let p = grid.centre(c);
                let k = map[c] as usize;
                let climate = Past::new(clim.koppen[k], clim.ice[k] && rel > 0.0, rel <= 0.0);
                let gain_qkm = (gains[c] * 4.0).round().clamp(0.0, 255.0) as u8;
                past[era] = Era { lat: m::asin(p[2].clamp(-1.0, 1.0)).to_degrees().round() as i8, what, height_hm: (rel / 100.0).round().clamp(-127.0, 127.0) as i8, climate, gain_qkm };
            });
            // the land at the era's end, each piece numbered, joined where the
            // sea between is shallow
            let joined: Vec<bool> = h.iter().map(|&v| v - sea > -JOINED_M).collect();
            let masses = landmasses(grid, &joined);
            crust.mass.par_chunks_mut(e).zip(masses.par_iter()).for_each(|(out, &m)| out[era] = m);
            if !crust.cover.is_empty() {
                // the cover baked by a collision, or buried by an arc's or a
                // hotspot's lava, wears as the basement does; a rift's floor
                // gathers its fill (stage 3's rules for which and how much)
                let rift = s.rock.rift_m * 0.75 * s.era_myr / 50.0;
                for c in 0..crust.cover.len() {
                    let g = crust.gain[c] as f64;
                    match crust.what[c] {
                        What::Collision if g >= s.rock.slate_km => crust.cover[c] = 0.0,
                        What::Arc | What::Hotspot if g >= s.rock.arc_km => crust.cover[c] = 0.0,
                        What::Rift => crust.cover[c] += rift as f32,
                        _ => {}
                    }
                }
            }
            crust.what.iter_mut().for_each(|v| *v = What::Nothing);
            crust.gain.iter_mut().for_each(|v| *v = 0.0);
            crust.fold.iter_mut().for_each(|v| *v = 0.0);
            crust.fold_w.iter_mut().for_each(|v| *v = 0.0);
            crust.risen.iter_mut().for_each(|v| *v = 0.0);
        }
        frames.push(w.frame(&fg, &h, sea));
        turns.push(Turn { spin: spin.clone(), from: from_ids.clone(), to: w.merged[merged_from..].to_vec() });
        if watched {
            shot(era, s.steps, frames[frames.len() - 1].clone(), Some(a_step(s.steps.saturating_sub(1), &last_step.1, &w.merged[last_step.0..])));
        }
        era_climates.push(EraClimate::of(&clim));
        if last {
            h_today = h;
            sea_today = sea;
            climate_today = Some(clim);
        }
    }
    let mut climate = climate_today.expect("a planet has at least one era");
    let glacial = climate::glacial(&climate.grid, &climate.height_m, &s.climate);
    climate::linger(&mut climate, &glacial, &s.climate);
    // today's record keeps the ice that lingers
    {
        let e1 = e - 1;
        let clim = &climate;
        let h = &h_today;
        w.crust.past.par_chunks_mut(e).enumerate().for_each(|(c, past)| {
            let k = to_today[c] as usize;
            if clim.ice[k] && h[c] - sea_today > 0.0 {
                past[e1].climate = Past::new(clim.koppen[k], true, false);
            }
        });
    }
    if let Some(last) = era_climates.last_mut() {
        last.ice = climate.ice.clone();
    }

    // today
    let height_m: Vec<f32> = h_today.iter().map(|&v| v - sea_today).collect();
    let boundary = boundaries(&w);
    let age_myr: Vec<f32> = w.crust.born.iter().map(|&b| total_myr as f32 - b).collect();
    // the rock, laid era by era from every cell's past
    let warmth_c: Vec<f32> = warmth.iter().map(|&v| (v + s.climate.warmth_c) as f32).collect();
    let rock_seed = stream(seed, 8).seed();
    // with deep time the rock is stage 3's still (part A), unless it is to be
    // laid from each era's wear and fill (`Deep::rock`, part B)
    let record: &[[u16; 2]] = if s.deep.on && s.deep.rock { &w.crust.deep } else { &[] };
    let rock = rock::columns_deep(&grid, &w.crust.past, e, &w.crust.kind, &w.crust.born, &w.crust.origin, &height_m, &warmth_c, s.era_myr, rock_seed, &s.rock, record);
    Planet {
        seed,
        settings: s.clone(),
        grid,
        plate: w.crust.plate.clone(),
        kind: w.crust.kind.clone(),
        age_myr,
        thickness_km: w.crust.thick.clone(),
        past: std::mem::take(&mut w.crust.past),
        mass: std::mem::take(&mut w.crust.mass),
        height_m,
        boundary,
        plates: w.plates.clone(),
        hotspots: w.hotspots.clone(),
        frame_grid: fg,
        frames,
        turns,
        log: w.log.clone(),
        era_warmth_c: warmth.iter().map(|&v| v as f32).collect(),
        era_climates,
        climate,
        glacial,
        rock,
        deep: std::mem::take(&mut w.crust.deep),
        deep_log,
        deep_before,
        rise_m: if s.deep.on && s.deep.rise { std::mem::take(&mut w.crust.held) } else { Vec::new() },
    }
}

/// Each era's warmth against today's at the equator, °C: drawn between a
/// little cooler than today and `hothouse_c` warmer, then one era of the past
/// (two, half the time) made an icehouse, `icehouse_c` colder or a little less.
/// The last era is today.
pub fn era_warmth(seed: u64, s: &Settings) -> Vec<f64> {
    let e = s.eras;
    let sky = &s.climate;
    let mut r = stream(seed, 7);
    let mut out: Vec<f64> = (0..e).map(|_| r.uniform(-0.25 * sky.hothouse_c, sky.hothouse_c)).collect();
    let ices = if r.random() < 0.5 { 1 } else { 2 };
    if e > 1 {
        for _ in 0..ices {
            let k = r.below(e - 1);
            out[k] = -r.uniform(0.5 * sky.icehouse_c, sky.icehouse_c);
        }
    }
    out[e - 1] = 0.0;
    out
}

/// The open sea's climate by whole degree of latitude from -90: the commonest
/// over the sea cells of each degree, a degree with none taking its nearest.
fn sea_by_latitude(clim: &Climate) -> [Past; 181] {
    let g = &clim.grid;
    let mut count = vec![[0u32; 64]; 181];
    for c in 0..g.cells() {
        if clim.land[c] {
            continue;
        }
        let lat = m::asin(g.centre(c)[2].clamp(-1.0, 1.0)).to_degrees().round() as i32;
        count[(lat + 90) as usize][clim.past(c).0 as usize & 63] += 1;
    }
    let mut out = [Past::UNSET; 181];
    for k in 0..181 {
        if let Some((b, _)) = count[k].iter().enumerate().filter(|x| *x.1 > 0).max_by_key(|x| (*x.1, std::cmp::Reverse(x.0))) {
            out[k] = Past(b as u8);
        }
    }
    for k in 0..181 {
        if out[k] == Past::UNSET {
            let near = (1..181).find_map(|d| {
                let a = k.checked_sub(d).map(|i| out[i]).filter(|v| *v != Past::UNSET);
                let b = out.get(k + d).cloned().filter(|v| *v != Past::UNSET);
                a.or(b)
            });
            // a planet with no sea at all: the sea's mark alone, the group of the
            // zonal temperature
            out[k] = near.unwrap_or(Past(32 | if (k as f64 - 90.0).abs() < 25.0 { 1 } else { 3 }));
        }
    }
    out
}

/// An era's climate, kept small for the pictures and the numbers.
#[derive(Clone, Debug)]
pub struct EraClimate {
    pub grid: Grid,
    pub warmth_c: f32,
    pub land: Vec<bool>,
    pub koppen: Vec<climate::Koppen>,
    pub t_ann: Vec<f32>,
    pub rain_ann: Vec<f32>,
    pub ice: Vec<bool>,
}

impl EraClimate {
    fn of(c: &Climate) -> EraClimate {
        EraClimate { grid: c.grid.clone(), warmth_c: c.warmth_c, land: c.land.clone(), koppen: c.koppen.clone(), t_ann: c.t_ann.clone(), rain_ann: c.rain_ann.clone(), ice: c.ice.clone() }
    }
}

/// Today's boundaries, by the plates' motions across each cell's sides.
fn boundaries(w: &World) -> Vec<Boundary> {
    let n = w.cells();
    (0..n)
        .into_par_iter()
        .map(|c| {
            let pa = w.crust.plate[c];
            let pc = w.grid.centre(c);
            let mut out = Boundary::None;
            let mut strongest = 0.0;
            for &d in w.grid.neighbours(c).sides() {
                let du = d as usize;
                let pb = w.crust.plate[du];
                if pb == pa {
                    continue;
                }
                let pd = w.grid.centre(du);
                let mid = unit(add(pc, pd));
                // velocities at the boundary, and the direction from this side to the other
                let va = cross(w.plates[pa as usize].spin, mid);
                let vb = cross(w.plates[pb as usize].spin, mid);
                let rel = [vb[0] - va[0], vb[1] - va[1], vb[2] - va[2]];
                let dir = [pd[0] - pc[0], pd[1] - pc[1], pd[2] - pc[2]];
                let dir = unit(add(dir, scale(mid, -dot(dir, mid))));
                let r = norm(rel);
                let along = dot(rel, dir);
                let b = if r < 1e-12 || along.abs() < 0.4 * r {
                    Boundary::Transform
                } else if along > 0.0 {
                    if w.crust.kind[c].floats() && w.crust.kind[du].floats() { Boundary::Rift } else { Boundary::Ridge }
                } else if w.crust.kind[c].floats() && w.crust.kind[du].floats() {
                    Boundary::Collision
                } else {
                    Boundary::Subduction
                };
                if r >= strongest {
                    strongest = r;
                    out = b;
                }
            }
            out
        })
        .collect()
}

impl Planet {
    pub fn eras(&self) -> usize {
        self.settings.eras
    }

    pub fn past_of(&self, c: usize) -> &[Era] {
        let e = self.eras();
        &self.past[c * e..(c + 1) * e]
    }

    pub fn is_land(&self, c: usize) -> bool {
        self.height_m[c] > 0.0
    }

    /// Share of the surface above the sea today.
    pub fn land_share(&self) -> f64 {
        let land: f64 = (0..self.grid.cells()).filter(|&c| self.is_land(c)).map(|c| self.grid.area_km2(c)).sum();
        land / self.grid.total_area_km2()
    }

    /// The landmasses today (land joined across cells' sides), largest first, km².
    pub fn landmasses(&self) -> Vec<f64> {
        let n = self.grid.cells();
        let mut seen = vec![false; n];
        let mut out = Vec::new();
        for start in 0..n {
            if seen[start] || !self.is_land(start) {
                continue;
            }
            seen[start] = true;
            let mut stack = vec![start];
            let mut area = 0.0;
            while let Some(c) = stack.pop() {
                area += self.grid.area_km2(c);
                for &d in self.grid.neighbours(c).sides() {
                    let du = d as usize;
                    if !seen[du] && self.is_land(du) {
                        seen[du] = true;
                        stack.push(du);
                    }
                }
            }
            out.push(area);
        }
        out.sort_by(|a, b| b.total_cmp(a));
        out
    }

    /// Area of today's crust whose past holds `what` in some era, km².
    pub fn area_with(&self, what: What) -> f64 {
        (0..self.grid.cells()).filter(|&c| self.past_of(c).iter().any(|r| r.what == what)).map(|c| self.grid.area_km2(c)).sum()
    }

    /// Share of today's land whose past holds `what` in some era.
    pub fn land_with(&self, what: What) -> f64 {
        let (mut yes, mut all) = (0.0, 0.0);
        for c in 0..self.grid.cells() {
            if self.is_land(c) {
                let a = self.grid.area_km2(c);
                all += a;
                if self.past_of(c).iter().any(|r| r.what == what) {
                    yes += a;
                }
            }
        }
        if all > 0.0 { yes / all } else { 0.0 }
    }

    /// Share of today's land that sat within `deg` degrees of the equator in
    /// some era.
    pub fn land_once_within(&self, deg: i8) -> f64 {
        let (mut yes, mut all) = (0.0, 0.0);
        for c in 0..self.grid.cells() {
            if !self.is_land(c) {
                continue;
            }
            let a = self.grid.area_km2(c);
            all += a;
            if self.past_of(c).iter().any(|r| r.what != What::Unmade && r.lat != UNSET && r.lat.abs() <= deg) {
                yes += a;
            }
        }
        if all > 0.0 { yes / all } else { 0.0 }
    }

    /// Records of the past never written: none on a finished planet.
    pub fn unset_records(&self) -> usize {
        self.past.iter().filter(|r| r.lat == UNSET).count()
    }

    /// Records of the past with no climate: none on a finished planet.
    pub fn unset_climates(&self) -> usize {
        self.past.iter().filter(|r| r.climate.group().is_none()).count()
    }

    /// Share of today's land whose past holds, in some era, a climate for which
    /// `test` is true.
    pub fn land_once(&self, test: impl Fn(Past) -> bool) -> f64 {
        let (mut yes, mut all) = (0.0, 0.0);
        for c in 0..self.grid.cells() {
            if !self.is_land(c) {
                continue;
            }
            let a = self.grid.area_km2(c);
            all += a;
            if self.past_of(c).iter().any(|r| test(r.climate)) {
                yes += a;
            }
        }
        if all > 0.0 { yes / all } else { 0.0 }
    }

    /// The height today at any point of the sphere, metres against the sea.
    pub fn height_at(&self, p: V3) -> f32 {
        self.grid.sample(&self.height_m, p)
    }

    /// A fingerprint of stage 3: the crust each era added, and every column.
    pub fn rock_fingerprint(&self) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        let mut eat = |bytes: &[u8]| {
            for &b in bytes {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01B3);
            }
        };
        for r in &self.past {
            eat(&[r.gain_qkm]);
        }
        self.rock.eat(&mut eat);
        h
    }

    /// A fingerprint of everything stages 1 and 2 hold, to tell two planets
    /// apart (`rock_fingerprint` holds stage 3's).
    pub fn fingerprint(&self) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        let mut eat = |bytes: &[u8]| {
            for &b in bytes {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01B3);
            }
        };
        for c in 0..self.grid.cells() {
            eat(&self.plate[c].to_le_bytes());
            eat(&[self.kind[c] as u8, self.boundary[c] as u8]);
            eat(&self.age_myr[c].to_bits().to_le_bytes());
            eat(&self.thickness_km[c].to_bits().to_le_bytes());
            eat(&self.height_m[c].to_bits().to_le_bytes());
        }
        for r in &self.past {
            eat(&[r.lat as u8, r.what as u8, r.height_hm as u8, r.climate.0]);
        }
        self.climate.eat(&mut eat);
        self.glacial.climate.eat(&mut eat);
        for &v in &self.glacial.ice {
            eat(&[v as u8]);
        }
        for &v in &self.era_warmth_c {
            eat(&v.to_bits().to_le_bytes());
        }
        for ec in &self.era_climates {
            for c in 0..ec.grid.cells() {
                eat(&[ec.koppen[c] as u8, ec.land[c] as u8, ec.ice[c] as u8]);
                eat(&ec.t_ann[c].to_bits().to_le_bytes());
                eat(&ec.rain_ann[c].to_bits().to_le_bytes());
            }
        }
        for f in &self.frames {
            for &v in &f.height_m {
                eat(&v.to_le_bytes());
            }
        }
        // deep time's record of each era's wear and fill (empty with it off,
        // so that the fingerprint of a planet without it is as it was)
        for r in &self.deep {
            eat(&r[0].to_le_bytes());
            eat(&r[1].to_le_bytes());
        }
        for v in &self.rise_m {
            eat(&v.to_bits().to_le_bytes());
        }
        h
    }
}
