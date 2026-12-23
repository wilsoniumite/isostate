//! Life on the land: trees, town houses, farmsteads, mines and the works
//! that firms build.
//!
//! The economy only knows shares and densities per 2 km cell. Here every
//! possible tree or house has a fixed spot and a fixed threshold, and it is
//! drawn once its cell's share or density passes that threshold. Growth is
//! therefore smooth and stable: nothing reshuffles from one year to the next,
//! towns thicken in place, and woods thin out tree by tree.
//!
//! This file decides where things stand and which of them stand this year.
//! What each looks like is a generator's business: those are plain functions
//! in the isostate-gen crate, called from here with the spot, the slot's
//! fixed numbers and the look's palette.

use bevy::math::{Vec2, Vec3};

pub mod pits;
pub mod towns;

use isostate_gen::bridge::road_bridge;
use isostate_gen::farm::{farmstead, Farmstead};
use isostate_gen::houses::Detail;
use isostate_gen::trees::{bush, hedge_tree, tree, Greenery, Species, Tree, LEAF_GROUPS};
use isostate_gen::works::site::{self, Edge, Plot};
use isostate_gen::works::{self, pit, Kind, Pit, PitKind, State};
use isostate_gen::{Seed, Site};

use crate::look::Look;
use crate::meshkit::Builder;
use crate::showcase::biomes::{under_at, UNDER};
use crate::conditions::LeafYear;
use crate::showcase::wilds::{Goes, Stood, Thicket};
use crate::wildlife::WildLand;
use crate::replay::{self, Replay};
use crate::woods::{in_year, year_at, Grows, TYPICAL};
use crate::world::{self, Ground};

#[derive(Clone, Copy)]
pub struct Slot {
    pub x: f32,
    pub z: f32,
    /// the warped cell whose mix decides what grows here
    pub wcell: u32,
    /// patch-noise value at the spot, 0..255, so the slot agrees with the painted ground
    pub sub: f32,
    /// where the spot lies in the field system (`world::place_at`), for asking
    /// the year's land what it stands on
    pub place: world::Place,
    /// fixed thresholds and variety
    pub u: f32,
    pub v: f32,
    pub yaw: f32,
}

#[derive(Clone)]
pub struct Slots {
    pub trees: Vec<Slot>,
    pub houses: Vec<Slot>,
    pub farms: Vec<Slot>,
    /// the four spots of a cell a pit stands on where the run keeps no workings (an older record, or the mines' rule off)
    pub mines: Vec<Slot>,
    /// the spots a working's pit may take, sixteen a cell at random, sorted by
    /// the warped cell they lie on (`pits::ground_spots`)
    pub pit_ground: Vec<Slot>,
    /// where each working's pit was placed, kept for the run (`pits::Places`)
    pub pits: std::sync::Arc<pits::Places>,
    /// where every firm's works stands: the middle of its yard, and the way it faces
    pub firm_pos: Vec<(f32, f32, f32)>,
    /// the largest size each works may be drawn at where it stands: less than
    /// its own size only in a cell too full to hold it
    pub firm_cap: Vec<f32>,
    /// a river runs by the works
    pub firm_water: Vec<bool>,
    /// the ground of each works in its own frame (x along its front, z out to
    /// its gate): its outline, and what each side of it faces and since when
    pub firm_plot: Vec<Plot>,
    /// the height each works' yard is levelled at: the highest land under its plot
    pub firm_level: Vec<f32>,
    /// the plans of the run's works that have been made (`PlanCache`): shared by every copy of
    /// the slots, which are copied when a live game's new year arrives while scenery is being built
    pub plans: std::sync::Arc<std::sync::Mutex<PlanCache>>,
    /// the towns' layout in the year last laid out (`towns::KeptLayout`), shared as the plans are
    pub(crate) layout: std::sync::Arc<towns::KeptLayout>,
    /// the rung of the size each works' ground was set aside for
    firm_rung: Vec<i32>,
    /// how much room each works was given when it was found its ground: one that outgrows it
    /// may stay where it stands at the last room (`Room::Any`) only if it was found it so
    firm_room: Vec<Room>,
    /// the churchyards the works' ground was taken clear of (`towns::Churchyard::mark`, together)
    churchyards: u64,
    /// spots on the hedges between fields, for hedgerow trees
    pub hedge: Vec<Slot>,
    /// the year the fields of each hedge spot and each farm spot are enclosed
    /// (0 if they always were), as there are no hedges round open fields and the
    /// farms stand in the village until enclosure
    pub hedge_open: Vec<i32>,
    pub farm_open: Vec<i32>,
}

/// A jittered grid of n by n spots in every land cell. `placed` finds each
/// spot's place in the field system too, for the things that go by the open
/// land's classes (trees, farms); houses and pits go by the cell rule alone.
fn grid_slots(r: &Replay, g: &Ground, n: usize, seed: i32, jitter: f32, placed: bool) -> Vec<Slot> {
    use rayon::prelude::*;
    (0..r.n)
        .into_par_iter()
        .flat_map_iter(|c| {
            let mut out = Vec::new();
            // (on the new land a cell of water may hold dry shore: `world::has_land`)
            if !world::has_land(r, g, c) {
                return out;
            }
            let (cx, cy) = ((c % r.w) as f32, (c / r.w) as f32);
            for j in 0..n {
                for i in 0..n {
                    let id = (c * n * n + j * n + i) as i32;
                    let x = cx + (i as f32 + 0.5 + jitter * (world::hash2(id, 1, seed) - 0.5)) / n as f32;
                    let z = cy + (j as f32 + 0.5 + jitter * (world::hash2(id, 2, seed) - 0.5)) / n as f32;
                    // nothing on the beach or in a river
                    if world::height_at(g, x, z) < 0.05 || world::water_dist(g, x, z) < 0.025 {
                        continue;
                    }
                    let (wc, sub) = world::class_key(g, x, z);
                    out.push(Slot {
                        x,
                        z,
                        wcell: wc as u32,
                        sub,
                        place: if placed { world::place_at(g, x, z) } else { world::Place::default() },
                        u: world::hash2(id, 3, seed),
                        v: world::hash2(id, 4, seed),
                        yaw: world::hash2(id, 5, seed) * std::f32::consts::TAU,
                    });
                }
            }
            out
        })
        .collect()
}

// ------------------------------------------------------------------ where the works stand
//
// Every works has a plot of its own, as wide and as deep as its kind needs at
// its size with room for its stores and yards (`site::ground`), and the plots of a cell must not overlap one
// another, the market place, a churchyard (in any year the church stands
// there: `towns::churchyards`), the roads, the railway, a canal or the river. So the
// ground of a cell is handed out: each works, in the order they were founded,
// is given the free spot it likes best that holds the plot it will need at
// the largest size it reaches in the record (`site::ground`). What it likes:
// to stand by what it was founded for (the stream, if a wheel is to turn it;
// the railway, if the line was there and its stuff is heavy; otherwise the
// road), and by the works already there, nearest of all one that makes what
// it uses or uses what it makes. So the works of a cell gather into a
// district along its road, with lanes between them, and a chain of trades
// stands wall to wall. Its gate faces the road. A works that has closed
// keeps its ground while its buildings stand (`STANDS_CLOSED` years: cold,
// then derelict) and then gives it up to those founded after. Nothing moves from year to
// year, and a works founded later never moves one that stands. In a live game the future is not known: when a works
// is new, or outgrows the ground set aside for it, its cell is laid out
// again. The works that still fit their ground keep it as it is; the one
// that outgrew its ground takes in the ground behind and beside its plot,
// its front on the road where it was, and builds its new stages there, what
// it built before standing where it stood (`site::Plot::grown_from`); with
// no ground to be had about it, it keeps its plot and is drawn no bigger
// than that holds. Only a works whose ground a church has come to is found
// another spot (`lay_out`, `Held`).
//
// A yard is level (`works::site`), so a plot is not given ground that rises
// more than a storey and a half across it (`Room::rise`), and each works
// stands at the height of the highest land under its plot
// (`Slots::firm_level`), behind a retaining wall where the land falls away.
//
// A cell with more works than it has room for, or none level enough: a works that finds no spot is
// tried at seven tenths of the size, and again, down to the smallest; it is then
// drawn no bigger than fits (`Slots::firm_cap`). If the smallest finds no
// spot either (a cell that is nearly all shore, river or road), it is tried
// on a finer grid with less room to the water and none to the roads, on
// steeper ground; then
// anywhere above the tide that no other yard has taken, wall to wall with
// its neighbours; and only if that fails too does it stand on the cell's
// highest land and overlap them. ISOSTATE_TIMING says how many of each
// there were, and ISOSTATE_PLOTS names the cells.

/// The two fixed numbers of a firm's works, and the phase of its size ladder.
fn firm_seed(f: usize) -> Seed {
    Seed::new(world::hash2(f as i32, 1, 41), world::hash2(f as i32, 2, 41))
}

fn firm_phase(f: usize) -> f32 {
    world::hash2(f as i32, 3, 41)
}

fn firm_kind(r: &Replay, f: usize) -> Kind {
    Kind::of_method(&r.header.methods[r.header.firms[f].method].name)
}

/// What method `m` does, as the run itself has it: its goods in with the bulk
/// and the price of each, its heat, its labour, its good out and what its
/// plant costs. A works is laid out from this and from nothing else that is
/// said of its trade, so a method the art has never heard of (a run with a
/// content of its own: the deeper production tree's brewers, glassmakers and
/// gasworks) has its own stores, stock yards and tip, a chimney if it burns
/// and kilns if it burns much (`works::site`, `Kind::Other`).
///
/// A recorded run says all of it in its header, and a live game is asked for
/// its content (`live::shell`). Where an old record leaves something out
/// (the price of a good, the cost of the plant) the content shipped with the
/// program answers for a good or a method of the same name, and failing that
/// a plain default; a record that says nothing of a method's inputs at all
/// is answered for by the shipped content whole.
pub fn process_of(h: &replay::Header, m: usize) -> site::Process {
    let method = &h.methods[m];
    let good = |g: usize| {
        let said = h.goods.get(g);
        let name = said.map_or("goods", |g| g.name.as_str());
        let shipped = site::Process::good(name);
        site::Good::new(name, said.and_then(|g| g.weight).unwrap_or(shipped.weight), said.and_then(|g| g.price).unwrap_or(shipped.price))
    };
    let shipped = site::Process::standard(&method.name);
    match &method.inputs {
        Some(inputs) => site::Process {
            inputs: inputs.iter().map(|&(g, amount)| (good(g), amount)).collect(),
            heat: method.heat.unwrap_or(0.0),
            labour: method.labor.unwrap_or(1.0),
            capital: method.capital.or(shipped.map(|p| p.capital)).unwrap_or(10.0),
            output: good(method.out),
        },
        None => shipped.unwrap_or_else(|| site::Process::of(Kind::Other)),
    }
}

/// A firm's capacity over the standard capacity of its method.
fn firm_ratio(r: &Replay, f: usize, kk: f32) -> f32 {
    kk / r.header.methods[r.header.firms[f].method].k0.max(1e-6)
}

/// The hands a works must have had before it has a building of its own: the
/// twenty of docs/designs/works.md, under which a step is counted. Under it a
/// trade is worked in its makers' houses, and the town shows houses.
pub const BUILT_HANDS: f32 = 20.0;

/// The first year (its index) works `f` stands as a building of its own, if
/// it has by the last year known: the year its hands at its capacity (its
/// step's `Method::hands` at its least size, in proportion) first reach
/// `BUILT_HANDS`. A counted record, a town's shops of one step on one cell,
/// is one works by the same line: a smith or two work in their houses, a
/// street of forges with sixty hands is the trade's works. A works once built
/// stands until it closes, though it shrink: a building is not taken down for
/// a bad year. A university stands from its first year, as does every works
/// of a record that does not say its steps' hands (made before 20 December
/// 2026).
///
/// ISOSTATE_WORKS=all draws every works from its first year, shops and all,
/// as before 20 December 2026: to set the two side by side on one history.
pub fn built_from(r: &Replay, f: usize) -> Option<usize> {
    let (Some(firm), Some(&first), Some(&len), Some(&off)) = (r.header.firms.get(f), r.firm_first.get(f), r.firm_len.get(f), r.firm_off.get(f)) else { return None };
    let method = r.header.methods.get(firm.method)?;
    // the capacity at which its hands reach the line (none: any)
    let line = match method.hands {
        Some(hands) if hands > 0.0 && !replay::is_university(r, f) && !every_works() => BUILT_HANDS * method.k0.max(1e-6) / hands,
        _ => 0.0,
    };
    let (first, len, off) = (first.max(0) as usize, len.max(0) as usize, off.max(0) as usize);
    r.firm_k.get(off..off + len)?.iter().position(|&kk| kk > 0.0 && kk >= line).map(|i| first + i)
}

/// ISOSTATE_WORKS=all: every works drawn, shops and all (`built_from`).
fn every_works() -> bool {
    static ALL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALL.get_or_init(|| std::env::var("ISOSTATE_WORKS").is_ok_and(|v| v == "all"))
}

/// Whether works `f` stands as a building in year `k` (`built_from`), at work
/// or closed and not yet cleared.
pub fn stands(r: &Replay, f: usize, k: usize) -> bool {
    built_from(r, f).is_some_and(|from| from <= k) && (k.saturating_sub(STANDS_CLOSED)..=k).any(|i| replay::firm_k(r, f, i) > 0.0)
}

/// How long the buildings of a works that has closed are left standing: cold,
/// with the gate shut, for the first years, then derelict, and then cleared.
/// (The record says the year a works' capacity went to nothing and no more:
/// how long a ruin stands is the viewer's rule, the same for every works.)
const STANDS_COLD: usize = 2;
const STANDS_CLOSED: usize = 6;

/// What a works is doing that has had no capacity for `years`, while it stands.
fn closed_state(years: usize) -> Option<State> {
    match years {
        0 => None,
        y if y <= STANDS_COLD => Some(State::Idle),
        y if y <= STANDS_CLOSED => Some(State::Derelict),
        _ => None,
    }
}

/// The years a works keeps its ground (the first year index it stands as a
/// building, `built_from`, and one past the last year its buildings stand, which is `STANDS_CLOSED`
/// years after it last had any; or no end if it is at work in the last year
/// known), and the most capacity it reaches.
fn firm_life(r: &Replay, f: usize) -> (usize, usize, f32) {
    let (first, len, off) = (r.firm_first[f].max(0) as usize, r.firm_len[f].max(0) as usize, r.firm_off[f].max(0) as usize);
    // (its life as a building: from the year it is first built, `built_from`)
    let built = built_from(r, f).unwrap_or(usize::MAX);
    let (mut from, mut to, mut top) = (None, 0, 0.0f32);
    for (i, &kk) in r.firm_k[off..off + len].iter().enumerate() {
        if kk > 0.0 && first + i >= built {
            from.get_or_insert(first + i);
            to = first + i + 1;
            top = top.max(kk);
        }
    }
    match from {
        Some(from) => (from, if to >= r.filled.min(r.ny) { usize::MAX } else { to + STANDS_CLOSED }, top),
        None => ((r.header.firms[f].born - r.y0).max(0) as usize, usize::MAX, 0.0),
    }
}

/// What a point that works keep clear of lies on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Along {
    Road,
    Rail,
    /// the ground of a station, an engine house or a shed: a works' gate may face it, as a road
    Station,
    Canal,
}

/// A point of a road, a railway or a canal that works keep clear of: where it
/// is, the room to leave either side of it, the room to leave even where
/// ground is short (none for a road; a railway's own bed and a canal's cut,
/// which no yard can stand on), and what it lies on.
#[derive(Clone, Copy, Debug)]
struct Way {
    x: f32,
    z: f32,
    clear: f32,
    at_least: f32,
    on: Along,
}

/// How much room a works leaves a canal's middle: its cut and towpaths (`CANAL_CLEAR`)
/// and a lane's width where ground is not short, and the cut itself where it is.
const CANAL_ROOM: f32 = 0.036;

/// The roads, railways and canals of year `k` as points along them, by the
/// cell each point lies in: works keep clear of them. The railway is taken
/// where it runs (`rails.rs`), not as straight lines between the middles of
/// its cells, and a canal where it is drawn (`network::canal_lines`), dug or
/// being dug.
fn ways(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> std::collections::HashMap<usize, Vec<Way>> {
    let mut out: std::collections::HashMap<usize, Vec<Way>> = Default::default();
    let mut lay = |a: (f32, f32), b: (f32, f32), clear: f32| {
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let n = ((len / 0.03).ceil() as usize).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let (x, z) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let c = (z.floor() as usize).min(r.h - 1) * r.w + (x.floor() as usize).min(r.w - 1);
            out.entry(c).or_default().push(Way { x, z, clear, at_least: 0.0, on: Along::Road });
        }
    };
    // (every road between road squares, drawn or not (`network::drawn_links`): a works placed
    // where a road the carts did not wear runs would take the ground of houses a town lays
    // along that road, so the works stand where they stood before the roads were thinned)
    for (c, m, lv) in crate::network::road_segments(r, k) {
        lay(cen[c], cen[m], if lv == 3 { 0.03 } else { 0.024 });
    }
    // the railway where it really runs, with room for its banks: every point of every line that
    // is not under the ground, told to the cell it lies in and to a neighbour it lies close by
    let rails = crate::rails::year(r, g, cen, k);
    let mut tell = |x: f32, z: f32, clear: f32, at_least: f32, on: Along| {
        let cell = |x: f32, z: f32| (z.floor().max(0.0) as usize).min(r.h - 1) * r.w + (x.floor().max(0.0) as usize).min(r.w - 1);
        let mut told: Vec<usize> = Vec::with_capacity(3);
        for (dx, dz) in [(0.0f32, 0.0f32), (0.12, 0.0), (-0.12, 0.0), (0.0, 0.12), (0.0, -0.12)] {
            let c = cell(x + dx, z + dz);
            if !told.contains(&c) {
                told.push(c);
                out.entry(c).or_default().push(Way { x, z, clear, at_least, on });
            }
        }
    };
    for line in &rails.lines {
        for (i, p) in line.pts.iter().enumerate() {
            if line.kind[i] != crate::rails::Kind::Tunnel {
                tell(p.x, p.z, 0.05 + crate::rails::bank_reach(p.y - line.ground[i]), 0.03, Along::Rail);
            }
        }
    }
    // and the ground of its stations, engine houses and sheds
    for (at, clear) in rails.grounds() {
        tell(at.x, at.y, clear, 0.0, Along::Station);
    }
    // the canals, dug or being dug, every 0.03 along them
    for (line, _) in crate::network::canal_lines(r, cen, k) {
        for s in line.windows(2) {
            let n = ((s[0].distance(s[1]) / 0.03).ceil() as usize).max(1);
            for i in 0..n {
                let p = s[0].lerp(s[1], i as f32 / n as f32);
                tell(p.x, p.y, CANAL_ROOM, CANAL_CLEAR, Along::Canal);
            }
        }
        if let Some(p) = line.last() {
            tell(p.x, p.y, CANAL_ROOM, CANAL_CLEAR, Along::Canal);
        }
    }
    out
}

/// A length of the railway in the open, for leading a works' siding out to:
/// its points on the map, each with how high the line stands above the
/// ground there, and the box round them.
struct Track {
    pts: Vec<(f32, f32, f32)>,
    lo: (f32, f32),
    hi: (f32, f32),
}

/// The railway of year `k` where it runs in the open, as lengths of track (a tunnel parts a line in two).
fn tracks(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> Vec<Track> {
    let rails = crate::rails::year(r, g, cen, k);
    let mut out: Vec<Track> = Vec::new();
    for line in &rails.lines {
        let mut run: Vec<(f32, f32, f32)> = Vec::new();
        for (i, p) in line.pts.iter().enumerate() {
            if line.kind[i] != crate::rails::Kind::Tunnel {
                run.push((p.x, p.z, p.y - line.ground[i]));
            }
            if (line.kind[i] == crate::rails::Kind::Tunnel || i + 1 == line.pts.len()) && !run.is_empty() {
                let pts = std::mem::take(&mut run);
                if pts.len() >= 2 {
                    let (lo, hi) = pts.iter().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |b, p| ((b.0 .0.min(p.0), b.0 .1.min(p.1)), (b.1 .0.max(p.0), b.1 .1.max(p.1))));
                    out.push(Track { pts, lo, hi });
                }
            }
        }
    }
    out
}

/// A siding is led out to the line only where the line stands no higher
/// than this above the ground (24 m as the relief is drawn): none climbs a
/// bank or joins a viaduct. Drawn taller (`newland::relief`), a bank of 24 m
/// stands taller, and so may this (`level_with`).
const LEVEL_WITH: f32 = 0.012;

/// `LEVEL_WITH` at the relief drawn.
fn level_with() -> f32 {
    crate::newland::steeper(LEVEL_WITH)
}

/// How much room a yard is given when a spot is tried for it, from the most to the least.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Room {
    /// well back from the shore, the rivers, the roads, the railway and the cell's edge
    Proper,
    /// nearer the water, and with no care for the roads (but off the railway's bed)
    Tight,
    /// anywhere above the tide that no other yard has taken and no line runs over, close up to its neighbours
    Any,
}

impl Room {
    /// The lowest land a yard may stand on.
    fn dry(self) -> f32 {
        match self {
            Room::Proper => 0.07,
            Room::Tight => 0.045,
            Room::Any => 0.015,
        }
    }

    /// How far a yard keeps from a river.
    fn shore(self) -> f32 {
        match self {
            Room::Proper => 0.045,
            Room::Tight => 0.02,
            Room::Any => 0.008,
        }
    }

    /// How much the land may rise across a yard. A yard is level, built up
    /// to the height of the highest land under it, so this is how high its
    /// retaining wall may stand: a storey and a half (a storey is 0.0205),
    /// two and a half where ground is short, and at the last whatever the
    /// land is.
    fn rise(self) -> f32 {
        match self {
            Room::Proper => 0.03,
            Room::Tight => 0.05,
            Room::Any => f32::MAX,
        }
    }
}

/// How much the land rises across a box of ground: its highest point less its lowest, at
/// points no more than a tenth of a cell apart.
fn rise_across(g: &Ground, x: f32, z: f32, hx: f32, hz: f32) -> f32 {
    let (nx, nz) = (((2.0 * hx / 0.05).ceil() as usize).max(1), ((2.0 * hz / 0.05).ceil() as usize).max(1));
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for jz in 0..=nz {
        for ix in 0..=nx {
            let h = crate::newland::ruled(world::height_at(g, x - hx + 2.0 * hx * ix as f32 / nx as f32, z - hz + 2.0 * hz * jz as f32 / nz as f32));
            (lo, hi) = (lo.min(h), hi.max(h));
        }
    }
    hi - lo
}

/// The highest land under a works' plot, `w` along its front and `d` deep about its middle, as it is turned.
fn highest_under(g: &Ground, (x, z, yaw): (f32, f32, f32), (w, d): (f32, f32)) -> f32 {
    let (sin, cos) = yaw.sin_cos();
    let (nx, nz) = (((w / 0.04).ceil() as usize).max(1), ((d / 0.04).ceil() as usize).max(1));
    let mut top = f32::MIN;
    for jz in 0..=nz {
        for ix in 0..=nx {
            let (px, pz) = (w * (ix as f32 / nx as f32 - 0.5), d * (jz as f32 / nz as f32 - 0.5));
            top = top.max(world::height_at(g, x + px * cos + pz * sin, z - px * sin + pz * cos));
        }
    }
    top
}

/// Ground set aside for a works: the box round its yard, and the years it stands.
#[derive(Clone, Copy)]
struct Lot {
    x: f32,
    z: f32,
    hx: f32,
    hz: f32,
    from: usize,
    to: usize,
}

/// The ground set aside in a cell, in buckets by where each lot's middle
/// is, so that the lots near a point are found without looking at all of
/// them: a town's cell has had thousands of works by 1900, and a game opened
/// from a save lays every one of them out at once. It holds the lots' places
/// in the cell's list (`lay_out`'s `lots`), and grows with it. What it finds
/// is what looking at every lot finds, to the bit.
struct LotGrid {
    x0: f32,
    z0: f32,
    side: f32,
    n: usize,
    buckets: Vec<Vec<u32>>,
    /// the lots by the buckets their ground reaches into: those that meet a box
    cover: Vec<Vec<u32>>,
    /// the largest half side of any lot
    half: f32,
}

impl LotGrid {
    /// A grid over cell (cx, cy), for about `works` lots.
    fn new(cx: f32, cy: f32, works: usize) -> LotGrid {
        // (about four lots to a bucket, and never more buckets than 64 a side)
        let n = ((works as f32 / 4.0).sqrt().ceil() as usize).clamp(1, 64);
        LotGrid { x0: cx, z0: cy, side: 1.0 / n as f32, n, buckets: vec![Vec::new(); n * n], cover: vec![Vec::new(); n * n], half: 0.0 }
    }

    fn bucket(&self, x: f32, z: f32) -> (usize, usize) {
        let at = |v: f32, o: f32| (((v - o) / self.side).floor().max(0.0) as usize).min(self.n - 1);
        (at(x, self.x0), at(z, self.z0))
    }

    /// The lot at place `i` in the cell's list.
    fn add(&mut self, i: usize, l: &Lot) {
        let (bx, bz) = self.bucket(l.x, l.z);
        self.buckets[bz * self.n + bx].push(i as u32);
        self.half = self.half.max(l.hx).max(l.hz);
        let (a, b) = (self.bucket(l.x - l.hx, l.z - l.hz), self.bucket(l.x + l.hx, l.z + l.hz));
        for jz in a.1..=b.1 {
            for jx in a.0..=b.0 {
                self.cover[jz * self.n + jx].push(i as u32);
            }
        }
    }

    /// Every lot whose middle is within `reach` of (x, z) along x and along z, and some further,
    /// each once.
    fn middles(&self, x: f32, z: f32, reach: f32) -> impl Iterator<Item = usize> + '_ {
        let (a, b) = (self.bucket(x - reach, z - reach), self.bucket(x + reach, z + reach));
        (a.1..=b.1).flat_map(move |jz| (a.0..=b.0).flat_map(move |jx| self.buckets[jz * self.n + jx].iter().map(|&i| i as usize)))
    }

    /// Every lot whose ground meets the box of half sides (hx, hz) at (x, z), and some that
    /// do not, some more than once: those whose ground reaches into a bucket the box does.
    fn around(&self, x: f32, z: f32, hx: f32, hz: f32) -> impl Iterator<Item = usize> + '_ {
        let (a, b) = (self.bucket(x - hx, z - hz), self.bucket(x + hx, z + hz));
        (a.1..=b.1).flat_map(move |jz| (a.0..=b.0).flat_map(move |jx| self.cover[jz * self.n + jx].iter().map(|&i| i as usize)))
    }

    /// The least of `dist` over every lot, where `dist` of a lot is never less than `least` of
    /// how far its middle is from (x, z) along x or along z: the buckets are looked at ring by
    /// ring outwards from the point's own, until no lot further out could come nearer. (A
    /// point and the middles of the lots are in the cell: a lot outside it would be counted
    /// in the bucket at the cell's edge, and might be passed over.)
    fn least(&self, lots: &[Lot], x: f32, z: f32, dist: impl Fn(usize, &Lot) -> f32, least: impl Fn(f32) -> f32) -> f32 {
        let mut best = f32::MAX;
        let (bx, bz) = self.bucket(x, z);
        for k in 0..self.n {
            // (a lot in ring k or further out is at least k - 1 buckets' sides away along x or
            // z, the point being anywhere in its own bucket)
            if best <= least(k.saturating_sub(1) as f32 * self.side) {
                break;
            }
            let (lo_x, hi_x, lo_z, hi_z) = (bx as isize - k as isize, bx + k, bz as isize - k as isize, bz + k);
            for jz in lo_z.max(0) as usize..=hi_z.min(self.n - 1) {
                for jx in lo_x.max(0) as usize..=hi_x.min(self.n - 1) {
                    // the ring only: the buckets inside it were looked at before
                    if jx as isize != lo_x && jx != hi_x && jz as isize != lo_z && jz != hi_z {
                        continue;
                    }
                    for &i in &self.buckets[jz * self.n + jx] {
                        best = best.min(dist(i as usize, &lots[i as usize]));
                    }
                }
            }
        }
        best
    }

    /// Whether any lot for which `counts` says so meets the box of half sides (hx, hz) at (x,
    /// z), `apart` kept between them.
    fn meets(&self, lots: &[Lot], x: f32, z: f32, hx: f32, hz: f32, apart: f32, counts: impl Fn(usize, &Lot) -> bool) -> bool {
        self.around(x, z, hx + apart, hz + apart).any(|i| {
            let l = &lots[i];
            (l.x - x).abs() < l.hx + hx + apart && (l.z - z).abs() < l.hz + hz + apart && counts(i, l)
        })
    }
}

/// How a works stands when its cell is laid out: with no ground yet; with
/// ground that it is to be found again (it has outgrown it, or a church has
/// come that it may stand in the way of: it takes in the ground about it, or
/// keeps its plot, and moves only off a church's ground); or with ground that
/// it keeps as it is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    New,
    Again,
    Kept,
}

/// Lay out the works of one cell: `firms` in the order they were founded.
/// It gives back how many found no room at their own size, and how many none at all.
///
/// A cell is laid out again, in a live game, when a works in it is new or
/// has outgrown the ground set aside for it. The works that have ground and
/// still fit it keep it, where it is and as it is (`Held::Kept`); only the
/// new are found ground, among those that stand, and an outgrown works
/// takes in the ground about its plot, keeping what it built where it stands.
/// So nothing in a cell moves but what has to. A cell laid out for the first time has nothing to keep,
/// so a recorded run is laid out as it always was.
#[allow(clippy::too_many_arguments)]
fn lay_out(r: &Replay, g: &Ground, cen: &[(f32, f32)], ways: &[Way], tracks: &[Track], yards: &[towns::Churchyard], cell: usize, firms: &[usize], lives: &[(usize, usize, f32)], rungs: &[i32], was: &[f32], held: &[Held], slots: &mut CellGround) -> (usize, usize) {
    let (cx, cy) = ((cell % r.w) as f32, (cell / r.w) as f32);
    // the churchyards that reach into this cell, or near it
    let yards: Vec<&towns::Churchyard> = yards.iter().filter(|y| y.meets_box(cx + 0.5, cy + 0.5, 0.55, 0.55)).collect();
    let town = r.header.towns.iter().any(|t| t.node == cell).then(|| cen[cell]);
    // the spots a yard may be centred on: a 14 x 14 grid on dry land (in a shuffled order,
    // which settles a choice between spots a works likes equally)
    const N: usize = 14;
    let mut spots: Vec<(f32, f32, usize, f32, f32)> = Vec::new();
    for j in 0..N {
        for i in 0..N {
            let (x, z) = (cx + (i as f32 + 0.5) / N as f32, cy + (j as f32 + 0.5) / N as f32);
            if crate::newland::ruled(world::height_at(g, x, z)) >= 0.07 {
                let (wc, sub) = world::class_key(g, x, z);
                spots.push((x, z, wc, sub, world::hash2(i as i32, j as i32, cell as i32)));
            }
        }
    }
    spots.sort_by(|a, b| a.4.total_cmp(&b.4));
    // how far each spot is from a road, from the railway and from water
    let off = |x: f32, z: f32, rail: bool| ways.iter().filter(|w| if rail { w.on == Along::Rail } else { matches!(w.on, Along::Road | Along::Station) }).map(|w| (w.x - x).hypot(w.z - z)).fold(f32::MAX, f32::min);
    let near: Vec<(f32, f32)> = spots.iter().map(|s| (off(s.0, s.1, false), off(s.0, s.1, true))).collect();
    // (how far from water is asked only where a works to be placed might have a wheel to turn:
    // it is the dearest of the three, and a live game lays cells out as a year arrives)
    let wheeled = |f: usize| r.header.firms[f].born < 1790 && matches!(firm_kind(r, f), Kind::TextileMill | Kind::ForgeRails | Kind::CharcoalFurnace | Kind::Bloomery | Kind::Millwright);
    let water: Vec<f32> = if firms.iter().any(|&f| held[f] != Held::Kept && wheeled(f)) { spots.iter().map(|s| world::water_dist(g, s.0, s.1)).collect() } else { Vec::new() };
    let stream = water.iter().any(|&w| w < 0.16);
    // the year the railway came to the cell, if it has
    let railed_at = |cell: usize| (0..r.ny.min(r.filled.max(1))).find(|&k| r.trans[k * r.n + cell] & 4 != 0);
    let railed = railed_at(cell);
    // the year the line that runs through a point of the map was laid there
    let rail_year = |x: f32, z: f32| railed_at((z.floor().max(0.0) as usize).min(r.h - 1) * r.w + (x.floor().max(0.0) as usize).min(r.w - 1)).map(|k| r.y0 + k as i32);
    let process: Vec<site::Process> = firms.iter().map(|&f| process_of(&r.header, r.header.firms[f].method)).collect();
    // (each works' place in the cell's list, looked up and not searched for: a cell of a town in
    // 1900 has had thousands of works, and a game opened lays all of them out at once)
    let place: std::collections::HashMap<usize, usize> = firms.iter().enumerate().map(|(i, &f)| (f, i)).collect();
    let process_of = |f: usize| &process[place[&f]];
    // one works makes what another uses (asked of their ways of working, once for each two)
    let chain_of = std::cell::RefCell::new(std::collections::HashMap::<(usize, usize), bool>::new());
    let chained = |a: usize, b: usize| {
        let key = (r.header.firms[a].method, r.header.firms[b].method);
        *chain_of.borrow_mut().entry(key).or_insert_with(|| {
            let (pa, pb) = (process_of(a), process_of(b));
            pb.inputs.iter().any(|(good, _)| good.name == pa.output.name) || pa.inputs.iter().any(|(good, _)| good.name == pb.output.name)
        })
    };
    let mut placed: Vec<usize> = Vec::new();
    // where the land is nearly all shore, river or road, the smallest works make do with less:
    // a finer grid of spots, highest first, nearer the water and with no care for the roads
    // (`Room::Tight`), and at the last anywhere above the tide (`Room::Any`)
    // (worked out only for a cell where some works needs it)
    const FINE: usize = 18;
    let fine = || {
        let mut tight: Vec<(f32, f32, f32)> = Vec::new();
        for j in 0..FINE {
            for i in 0..FINE {
                let (x, z) = (cx + (i as f32 + 0.5) / FINE as f32, cy + (j as f32 + 0.5) / FINE as f32);
                let h = world::height_at(g, x, z);
                if h >= Room::Any.dry() {
                    tight.push((x, z, h));
                }
            }
        }
        tight.sort_by(|a, b| b.2.total_cmp(&a.2));
        tight
    };
    let mut tight: Option<Vec<(f32, f32, f32)>> = None;
    let mut lots: Vec<Lot> = Vec::new();
    let mut grid = LotGrid::new(cx, cy, firms.len());
    let (mut squeezed, mut homeless) = (0, 0);
    let quarter_of = |yaw: f32| (yaw / std::f32::consts::FRAC_PI_2).round() as i32;
    // the works that keep their ground: it is set aside before any other is found a spot
    for &f in firms.iter().filter(|&&f| held[f] == Held::Kept) {
        let ((x, z, yaw), (from, to, _)) = (slots.firm_pos[f], lives[f]);
        let (x0, x1, z0, z1) = slots.firm_plot[f].bounds();
        let (w, d) = (x1 - x0, z1 - z0);
        let (hx, hz) = if quarter_of(yaw) % 2 == 0 { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
        lots.push(Lot { x, z, hx, hz, from, to });
        grid.add(lots.len() - 1, &lots[lots.len() - 1]);
        placed.push(f);
        // (what its sides face is looked at again, since the railway may have come by it; its
        // outline is not, and if a road has come to press on a corner the plot stays as it was)
        let mut again = plot_of(g, ways, tracks, &rail_year, (x, z, yaw), (w, d), slots.firm_water[f], slots.firm_level[f], true);
        if again.outline == slots.firm_plot[f].outline {
            // (and what it grew out of, if it took in more ground)
            again.before = slots.firm_plot[f].before.take();
            slots.firm_plot[f] = again;
        }
    }
    for &f in firms.iter().filter(|&&f| held[f] != Held::Kept) {
        let kind = firm_kind(r, f);
        // the ground it wants at a size: a university's is its campus's (`town::campus`)
        let uni = replay::is_university(r, f);
        // (its town's middle, which a university keeps near)
        let home = usize::try_from(r.header.firms[f].town).ok().and_then(|t| r.header.towns.get(t)).map(|t| cen[t.node]);
        let ground_of = |size: f32| if uni { isostate_gen::town::campus::ground(size * replay::STUDENTS_A_SIZE) } else { site::ground(kind, size) };
        let (from, to, _) = lives[f];
        // (a university's: the town's ground about its cell the year it was founded, which it
        // stands against, the core having put it beside the town's built edge, `university::site`)
        let against: Vec<(f32, f32)> = if uni {
            let (x, y) = ((cell % r.w) as isize, (cell / r.w) as isize);
            (-1..=1isize)
                .flat_map(|dy| (-1..=1isize).map(move |dx| (x + dx, y + dy)))
                .filter(|&(a, b)| (a, b) != (x, y) && a >= 0 && b >= 0 && (a as usize) < r.w && (b as usize) < r.h)
                .filter(|&(a, b)| crate::network::town_ground(r, from.min(r.ny - 1), b as usize * r.w + a as usize))
                .map(|(a, b)| (a as f32, b as f32))
                .collect()
        } else {
            Vec::new()
        };
        let quarter = (world::hash2(f as i32, 9, 3) * 4.0).floor() as i32;
        // what it was founded for (a STAND-IN: the record's reason gives the sums that chose the
        // cell, not what within the cell drew it): the stream, the railway or the road
        let p = process_of(f);
        let heavy = p.inputs.iter().any(|(good, _)| good.weight >= 1.5) || p.output.weight >= 1.2;
        let wheel = stream && wheeled(f);
        let by_rail = heavy && railed.map_or(false, |k| k <= from);
        // the ground set aside for the works that stand in any of its years: the only ones it can
        // meet (gathered once, and not looked for again at every spot and size it is tried at)
        // the works it can meet: those that stand in any of its years
        let theirs = |l: &Lot| from < l.to && l.from < to;
        // (a works already there that makes what this one uses, or uses what it makes, draws it nearer)
        let pull = |i: usize| if chained(f, placed[i]) { 0.6 } else { 1.0 };
        let half = grid.half;
        // the spots in the order it likes them: by what it was founded for, and by the works already there
        let mut order: Vec<(f32, usize)> = (0..spots.len())
            .map(|i| {
                let (s, n) = (&spots[i], near[i]);
                let drawn = if wheel { water[i].max(0.05) } else if by_rail { n.1.min(1.0) } else { n.0.min(1.0) };
                // (the box's distance, never less than the middle's along x or z less the largest half
                // side, and drawn nearer by a pull of 0.6 at the most)
                let by = grid.least(&lots, s.0, s.1, |i, l| if theirs(l) { (((l.x - s.0).abs() - l.hx).max(0.0).hypot(((l.z - s.1).abs() - l.hz).max(0.0))) * pull(i) } else { f32::MAX }, |d| 0.6 * (d - half).max(0.0));
                // the fire trades and the mills keep out past the edge of the town: it is the
                // town's own trades that stand among its houses
                // a university stands in the field next the town (the core gives it the cell against
                // the town's built edge, `university::site`): on the side of its cell against the
                // town's ground, by its last street, and of that side nearest the town's middle
                let to_town = |x: f32, z: f32| against.iter().map(|&(a, b)| ((a - x).max(x - a - 1.0).max(0.0)).hypot((b - z).max(z - b - 1.0).max(0.0))).fold(f32::MAX, f32::min);
                let in_town = if uni {
                    let middle = home.map_or(0.0, |(tx, tz)| (tx - s.0).hypot(tz - s.1));
                    if against.is_empty() { middle * 3.0 } else { to_town(s.0, s.1) * 6.0 + middle * 0.5 }
                } else if matches!(kind, Kind::HandLoom | Kind::Smithy | Kind::Millwright | Kind::Shops) { 0.0 } else { town.map_or(0.0, |(tx, tz)| (0.34 - (tx - s.0).hypot(tz - s.1)).max(0.0) * 2.5) };
                (drawn + in_town + if by < f32::MAX { 0.8 * by } else { 0.0 } + 0.01 * s.4, i)
            })
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        // its gate faces the nearest road (or, with none, where its own number says)
        let facing = |x: f32, z: f32| -> i32 {
            let to = ways.iter().filter(|w| matches!(w.on, Along::Road | Along::Station)).map(|w| (w.x - x, w.z - z)).min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
            match to {
                Some((dx, dz)) if dx.hypot(dz) < 0.6 => (0..4).max_by(|&a, &b| { let f = |q: i32| { let (s, c) = (q as f32 * std::f32::consts::FRAC_PI_2).sin_cos(); s * dx + c * dz }; f(a).total_cmp(&f(b)) }).unwrap_or(quarter),
                _ => quarter,
            }
        };
        let own = works::rung_size(rungs[f], firm_phase(f));
        // does a yard with these half sizes fit at this spot?
        let fits = |x: f32, z: f32, hx: f32, hz: f32, grid: &LotGrid, lots: &[Lot], room: Room| -> bool {
            let strict = room == Room::Proper;
            let edge = if strict { 0.04 } else { 0.01 };
            if x - hx < cx + edge || x + hx > cx + 1.0 - edge || z - hz < cy + edge || z + hz > cy + 1.0 - edge {
                return false;
            }
            let apart = if room == Room::Any { 0.004 } else { 0.012 };
            // (the lots of the works that stand in any of its years)
            if grid.meets(lots, x, z, hx, hz, apart, |_, l| theirs(l)) {
                return false;
            }
            if let Some((tx, tz)) = town {
                // the market place, the church and the houses round them
                let (dx, dz) = (((tx - x).abs() - hx).max(0.0), ((tz - z).abs() - hz).max(0.0));
                if dx.hypot(dz) < 0.17 {
                    return false;
                }
            }
            // a churchyard and the way to its gate, in any year the two both stand: a works
            // keeps as far from the wall as a tree does, or a wall's width where room is short
            let wall = if strict { 0.03 } else { 0.008 };
            if yards.iter().any(|y| from < y.to && y.from < to && y.meets_box(x, z, hx + wall, hz + wall)) {
                return false;
            }
            // the roads, the railway and the canals; where room is short, only the railway's own
            // bed and the canal's cut
            if ways.iter().any(|w| {
                let clear = if strict { w.clear } else { w.at_least };
                clear > 0.0 && (w.x - x).abs() < hx + clear && (w.z - z).abs() < hz + clear
            }) {
                return false;
            }
            let (dry, shore) = (room.dry(), room.shore());
            // dry land under all of it, and no river through it; and not on ground too steep to
            // level (`Room::rise`, at the points `rise_across` looks at): a works that finds none
            // level enough stands elsewhere, or is built smaller, since a smaller plot rises less
            let (nx, nz) = (((2.0 * hx / 0.05).ceil() as usize).max(1), ((2.0 * hz / 0.05).ceil() as usize).max(1));
            let (mut lowest, mut highest) = (f32::MAX, f32::MIN);
            for jz in 0..=nz {
                for ix in 0..=nx {
                    let (px, pz) = (x - hx + 2.0 * hx * ix as f32 / nx as f32, z - hz + 2.0 * hz * jz as f32 / nz as f32);
                    // (as the rules read it, `newland::ruled`: drawn taller, a yard keeps its spot,
                    // and its wall stands as much taller as the ground)
                    let h = crate::newland::ruled(world::height_at(g, px, pz));
                    (lowest, highest) = (lowest.min(h), highest.max(h));
                    if h < dry || highest - lowest > room.rise() || world::water_dist(g, px, pz) < shore {
                        return false;
                    }
                }
            }
            true
        };
        // the town trades take town ground first, then works ground; the rest take works ground first
        let year = from.min(r.ny - 1);
        let liked: &[u8] = if matches!(kind, Kind::HandLoom | Kind::Smithy | Kind::Millwright | Kind::Shops) { &[world::URBAN, world::WORKS] } else { &[world::WORKS] };
        let mut size = own;
        // a works that has ground, and has outgrown it or has a church come near it, keeps what it
        // built where it stands: it takes in the ground behind and beside its plot, its front where
        // it was (`Plot::grown_from`), as much as is to be had there down to what it had; with none
        // to be had it keeps its plot as it is and is drawn no bigger than that holds. Only one
        // whose ground a church has come to is found other ground.
        if held[f] == Held::Again {
            let (x0, z0, yaw) = slots.firm_pos[f];
            let old = slots.firm_plot[f].clone();
            let (bx0, bx1, bz0, bz1) = old.bounds();
            let (w0, d0) = (bx1 - bx0, bz1 - bz0);
            let q = quarter_of(yaw);
            let (sin, cos) = yaw.sin_cos();
            let half = |w: f32, d: f32| if q % 2 == 0 { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
            // (with the room ground gives where it is short, if need be; but at the last, anywhere
            // above the tide and on any slope, only a works that was found its ground so: one that
            // was given ground fit for a yard is not let grow over a steep bank or to the water's edge)
            let first = slots.firm_room.get(f).copied().unwrap_or(Room::Proper).max(Room::Tight);
            let rooms: Vec<Room> = [Room::Proper, Room::Tight, Room::Any].into_iter().filter(|&room| room <= first).collect();
            let level = slots.firm_level[f];
            let mut took: Option<(f32, f32, f32, f32, (f32, f32), Room, f32)> = None;
            let mut size = own;
            'grow: loop {
                let (gw, gd) = ground_of(size);
                let (w, d) = (gw.max(w0), gd.max(d0));
                if w > w0 + 1e-4 || d > d0 + 1e-4 {
                    let (back, spare) = ((d - d0) * 0.5, (w - w0) * 0.5);
                    // its middle in its own frame, behind where it was and as far to either side
                    for sx in [0.0, -spare, spare, -0.5 * spare, 0.5 * spare] {
                        let (x, z) = (x0 + sx * cos - back * sin, z0 - sx * sin - back * cos);
                        let (hx, hz) = half(w, d);
                        // (onto ground no higher than its yard, which is levelled where it stands)
                        if highest_under(g, (x, z, yaw), (w, d)) + 0.002 > level + 1e-4 {
                            continue;
                        }
                        if let Some(&room) = rooms.iter().find(|&&room| fits(x, z, hx, hz, &grid, &lots, room)) {
                            took = Some((x, z, w, d, (-sx, back), room, size));
                            break 'grow;
                        }
                    }
                }
                if size <= was[f] * 1.0001 {
                    break;
                }
                size = (size * 0.7).max(was[f]);
            }
            if let Some((x, z, w, d, at, room, size)) = took {
                let (hx, hz) = half(w, d);
                slots.firm_pos[f] = (x, z, yaw);
                slots.firm_room[f] = room;
                slots.firm_cap[f] = if size < own { size } else { f32::MAX };
                slots.firm_water[f] = world::water_dist(g, x, z) < hx.hypot(hz) + 0.09;
                // (the year it took the ground in: the year just come)
                let year = r.y0 + (r.filled.clamp(1, r.ny) - 1) as i32;
                let cut = plot_of(g, ways, tracks, &rail_year, (x, z, yaw), (w, d), slots.firm_water[f], level, true);
                let plot = if holds(&cut, &old, at) { cut } else { plot_of(g, ways, tracks, &rail_year, (x, z, yaw), (w, d), slots.firm_water[f], level, false) };
                slots.firm_plot[f] = plot.grown_from(old, at, year);
                lots.push(Lot { x, z, hx, hz, from, to });
                grid.add(lots.len() - 1, &lots[lots.len() - 1]);
                placed.push(f);
                continue;
            }
            let (hx, hz) = half(w0, d0);
            if rooms.iter().any(|&room| fits(x0, z0, hx, hz, &grid, &lots, room)) {
                slots.firm_cap[f] = slots.firm_cap[f].min(was[f]);
                lots.push(Lot { x: x0, z: z0, hx, hz, from, to });
                grid.add(lots.len() - 1, &lots[lots.len() - 1]);
                placed.push(f);
                continue;
            }
        }
        let mut found: Option<(f32, f32, i32)> = None;
        // (how much room it was given where it was found its ground)
        let mut given = Room::Proper;
        // (the class of ground at each spot and the way a works there would face, worked out once
        // for this works as it is tried at one size after another: a live game lays its cells
        // out on the main thread as a year arrives)
        let (mut class, mut faces): (Vec<Option<u8>>, Vec<Option<i32>>) = (vec![None; spots.len()], vec![None; spots.len()]);
        'search: loop {
            if found.is_some() {
                break;
            }
            let (w, d) = ground_of(size);
            for pass in 0..=liked.len() {
                for &(_, i) in &order {
                    let (x, z, wc, sub, _) = spots[i];
                    if pass < liked.len() && *class[i].get_or_insert_with(|| world::pick_class(r, year, wc, sub)) != liked[pass] {
                        continue;
                    }
                    let q0 = *faces[i].get_or_insert_with(|| facing(x, z));
                    for q in [q0, q0 + 1] {
                        let (hx, hz) = if q % 2 == 0 { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
                        if fits(x, z, hx, hz, &grid, &lots, Room::Proper) {
                            found = Some((x, z, q));
                            break 'search;
                        }
                    }
                }
            }
            if size <= 0.4 {
                break;
            }
            // (task B2: by smaller steps than halves, so that a works is drawn as near its size as its cell has room for)
            size = (size * 0.7).max(0.4);
        }
        if found.is_none() {
            let (w, d) = ground_of(size);
            let tight = tight.get_or_insert_with(fine);
            'tight: for room in [Room::Tight, Room::Any] {
                for q in [quarter, quarter + 1] {
                    let (hx, hz) = if q % 2 == 0 { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
                    for &(x, z, _) in tight.iter() {
                        if fits(x, z, hx, hz, &grid, &lots, room) {
                            (found, given) = (Some((x, z, q)), room);
                            break 'tight;
                        }
                    }
                }
            }
        }
        if found.is_some() && size < own {
            squeezed += 1;
        }
        let (w, d) = ground_of(size);
        if found.is_none() {
            given = Room::Any;
        }
        let (x, z, q) = found.unwrap_or_else(|| {
            homeless += 1;
            let tight = &*tight.get_or_insert_with(fine);
            // no ground at all: it overlaps its neighbours, as little as may be. Of the spots
            // where its yard would stand on land (or of them all, if there is none), the one
            // furthest from the yards already there; the higher, of two as far
            let (hx, hz) = if quarter % 2 == 0 { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
            let ashore = |s: &&(f32, f32, f32)| [(-hx, -hz), (hx, -hz), (hx, hz), (-hx, hz)].iter().all(|&(dx, dz)| world::height_at(g, s.0 + dx, s.1 + dz) >= 0.004) && !yards.iter().any(|y| from < y.to && y.from < to && y.meets_box(s.0, s.1, hx, hz));
            let off_the_line = |s: &&(f32, f32, f32)| !ways.iter().any(|w| w.at_least > 0.0 && (w.x - s.0).abs() < hx + w.at_least && (w.z - s.1).abs() < hz + w.at_least);
            let apart = |s: &(f32, f32, f32)| grid.least(&lots, s.0, s.1, |_, l| if theirs(l) { (l.x - s.0).hypot(l.z - s.1) } else { f32::MAX }, |d| d);
            let furthest = |spots: Vec<&(f32, f32, f32)>| spots.into_iter().rev().map(|s| (apart(s), s)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, s)| (s.0, s.1));
            // (and off a river, where there is such a spot: a yard is not drawn over running water)
            let off_the_water = |s: &&(f32, f32, f32)| world::water_dist(g, s.0, s.1) > hx.hypot(hz) * 0.7;
            let at = furthest(tight.iter().filter(ashore).filter(off_the_line).filter(off_the_water).collect())
                .or_else(|| furthest(tight.iter().filter(ashore).filter(off_the_line).collect()))
                .or_else(|| furthest(tight.iter().filter(ashore).collect()))
                .or_else(|| furthest(tight.iter().collect()))
                .unwrap_or((cx + 0.5, cy + 0.5));
            (at.0, at.1, quarter)
        });
        let (hx, hz) = if q % 2 == 0 { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
        // a little out of square, less for a big yard so that it keeps to its ground
        let askew = (world::hash2(f as i32, 10, 3) - 0.5) * 0.12 * (0.08 / hx.max(hz)).min(1.0);
        slots.firm_pos[f] = (x, z, q as f32 * std::f32::consts::FRAC_PI_2 + askew);
        slots.firm_room[f] = given;
        slots.firm_cap[f] = if size < own { size } else { f32::MAX };
        slots.firm_water[f] = world::water_dist(g, x, z) < hx.hypot(hz) + 0.09;
        // its yard is level, at the height of the highest land under its plot (and a hair, for
        // the swells between the points looked at)
        let level = highest_under(g, slots.firm_pos[f], (w, d)) + 0.002;
        slots.firm_level[f] = level;
        slots.firm_plot[f] = plot_of(g, ways, tracks, &rail_year, (x, z, slots.firm_pos[f].2), (w, d), slots.firm_water[f], level, true);
        lots.push(Lot { x, z, hx, hz, from, to });
        grid.add(lots.len() - 1, &lots[lots.len() - 1]);
        placed.push(f);
    }
    // (whether one works makes what the other uses, asked of their ways of working once for each two)
    let mut fed = std::collections::HashMap::<(usize, usize), bool>::new();
    let mut feeds = |a: usize, b: usize| *fed.entry((r.header.firms[a].method, r.header.firms[b].method)).or_insert_with(|| process_of(b).inputs.iter().any(|(good, _)| good.name == process_of(a).output.name));
    // the works that stand together: where one makes what its neighbour uses and their plots
    // lie side by side, each has the other over its wall from the year both stand
    for (i, &a) in placed.iter().enumerate() {
        // (only the lots near enough to lie side by side, a lane's width apart, are looked at; in
        // the order of the list, as looking at them all would)
        let la = &lots[i];
        let mut beside: Vec<usize> = grid
            .middles(la.x, la.z, la.hx.max(la.hz) + grid.half + 0.05)
            .filter(|&j| {
                let lb = &lots[j];
                let (gx, gz) = ((lb.x - la.x).abs() - la.hx - lb.hx, (lb.z - la.z).abs() - la.hz - lb.hz);
                // side by side: a lane's width apart one way, and overlapping the other
                i != j && ((gx < 0.05 && gz < -0.02) || (gz < 0.05 && gx < -0.02)) && la.from < lb.to && lb.from < la.to && feeds(a, placed[j])
            })
            .collect();
        beside.sort_unstable();
        for j in beside {
            let b = placed[j];
            let lb = &lots[j];
            let (dx, dz) = (lb.x - la.x, lb.z - la.z);
            let since = r.y0 + la.from.max(lb.from) as i32;
            for (f, edge, to) in [(a, Edge::Feeds, (dx, dz)), (b, Edge::Fed, (-dx, -dz))] {
                // in the works' own frame
                let (sin, cos) = slots.firm_pos[f].2.sin_cos();
                let own = (to.0 * cos - to.1 * sin, to.0 * sin + to.1 * cos);
                let plot = &mut slots.firm_plot[f];
                let side = plot.side_toward(own);
                if side != 0 && plot.edges[side] == Edge::Wall {
                    plot.edges[side] = edge;
                    plot.since[side] = since;
                }
            }
        }
    }
    // a siding's way out to the line does not lie across a neighbour's ground, nor across a
    // river or the sea (there is no bridge for it): where the way from the side that faces the
    // railway to the line crosses the plot of another works that stands in any of the same
    // years, or water, that side is a wall and the works carts to the station
    for (i, &f) in placed.iter().enumerate() {
        let plot = &slots.firm_plot[f];
        let Some(side) = (0..plot.edges.len()).find(|&s| plot.edges[s] == Edge::Rail) else { continue };
        let (px, pz, yaw) = slots.firm_pos[f];
        let (sin, cos) = yaw.sin_cos();
        let (a, b) = (plot.outline[side], plot.outline[(side + 1) % plot.outline.len()]);
        let mid = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
        let Some(to) = plot.line.iter().copied().min_by(|p, q| (p.0 - mid.0).hypot(p.1 - mid.1).total_cmp(&(q.0 - mid.0).hypot(q.1 - mid.1))) else { continue };
        let crossed = (1..=10).any(|s| {
            let t = s as f32 / 10.0;
            let (ox, oz) = (mid.0 + (to.0 - mid.0) * t, mid.1 + (to.1 - mid.1) * t);
            let (mx, mz) = (px + ox * cos + oz * sin, pz - ox * sin + oz * cos);
            let wet = world::water_dist(g, mx, mz) < 0.008 || world::height_at(g, mx, mz) < Room::Any.dry();
            wet || grid.meets(&lots, mx, mz, 0.0, 0.0, 0.006, |j, l| j != i && lots[i].from < l.to && l.from < lots[i].to)
        });
        if crossed {
            let plot = &mut slots.firm_plot[f];
            plot.edges[side] = Edge::Wall;
            plot.line.clear();
        }
    }
    if homeless > 0 && std::env::var_os("ISOSTATE_PLOTS").is_some() {
        let most = (0..r.ny).map(|k| lots.iter().filter(|l| l.from <= k && k < l.to).count()).max().unwrap_or(0);
        eprintln!("cell {cell}: {} works over the years, {most} at once at most, {} spots, town {}, {} points of road, rail and canal, {homeless} with no ground", firms.len(), spots.len(), town.is_some(), ways.len());
    }
    (squeezed, homeless)
}

/// The plot of a works whose yard's middle, facing and size are settled: a
/// rectangle with one of its far corners cut off where a road, the railway
/// or water presses on it (unless `cut_corner` is false), and what each side faces. `tracks` is the railway
/// where it runs in the open, `rail_year` the year the line through a point
/// of the map was laid there, and `level` the height the works' yard is
/// levelled at.
#[allow(clippy::too_many_arguments)]
fn plot_of(g: &Ground, ways: &[Way], tracks: &[Track], rail_year: &dyn Fn(f32, f32) -> Option<i32>, (x, z, yaw): (f32, f32, f32), (w, d): (f32, f32), water: bool, level: f32, cut_corner: bool) -> Plot {
    let (hw, hd) = (w * 0.5, d * 0.5);
    let (sin, cos) = yaw.sin_cos();
    // a point of the works' own frame on the map, and a map direction in the works' frame
    let map = |px: f32, pz: f32| (x + px * cos + pz * sin, z - px * sin + pz * cos);
    let own = |dx: f32, dz: f32| (dx * cos - dz * sin, dx * sin + dz * cos);
    // how hard the land presses on a far corner: how near a road, the railway or water comes to it
    let press = |px: f32, pz: f32| {
        let (mx, mz) = map(px, pz);
        let way = ways.iter().map(|w| (w.x - mx).hypot(w.z - mz) - w.clear).fold(f32::MAX, f32::min);
        way.min(world::water_dist(g, mx, mz) - 0.045)
    };
    let (left, right) = (press(-hw, -hd), press(hw, -hd));
    let cut = |p: f32| (0.42 - p * 5.0).clamp(0.0, 0.4);
    let mut plot = if !cut_corner {
        Plot::rect(w, d)
    } else if left <= right && cut(left) >= 0.12 {
        let k = cut(left);
        Plot::new(vec![(-hw, hd), (hw, hd), (hw, -hd), (-hw + w * k, -hd), (-hw, -hd + d * k)])
    } else if cut(right) >= 0.12 {
        let k = cut(right);
        Plot::new(vec![(-hw, hd), (hw, hd), (hw, -hd + d * k), (hw - w * k, -hd), (-hw, -hd)])
    } else {
        Plot::rect(w, d)
    };
    // the side nearest the railway, with the line as it runs by the plot: the planner lays a
    // siding only where it can lead it out to that line (`site::JOIN`). The line is taken where
    // it runs at the level of the ground and of the works' yard (`LEVEL_WITH`: a spur runs
    // from the one to the other), from the year it was laid there
    let reach = hw.hypot(hd) + 0.3;
    let mut nearest: Option<(f32, usize, usize)> = None;
    for (ti, t) in tracks.iter().enumerate() {
        if x < t.lo.0 - reach || x > t.hi.0 + reach || z < t.lo.1 - reach || z > t.hi.1 + reach {
            continue;
        }
        for (pi, p) in t.pts.iter().enumerate() {
            let away = (p.0 - x).hypot(p.1 - z);
            if p.2.abs() <= level_with() && (level - world::height_at(g, p.0, p.1)).abs() <= level_with() && away < nearest.map_or(reach, |n| n.0) {
                nearest = Some((away, ti, pi));
            }
        }
    }
    if let Some((_, ti, pi)) = nearest {
        let pts = &tracks[ti].pts;
        let meets = |p: &(f32, f32, f32)| p.2.abs() <= level_with() && (level - world::height_at(g, p.0, p.1)).abs() <= level_with() && (p.0 - x).hypot(p.1 - z) < reach;
        let (mut a, mut b) = (pi, pi);
        while a > 0 && meets(&pts[a - 1]) {
            a -= 1;
        }
        while b + 1 < pts.len() && meets(&pts[b + 1]) {
            b += 1;
        }
        let side = plot.side_toward(own(pts[pi].0 - x, pts[pi].1 - z));
        if let (true, Some(year)) = (b > a && side != 0, rail_year(pts[pi].0, pts[pi].1)) {
            plot = plot.with_line(pts[a..=b].iter().map(|p| own(p.0 - x, p.1 - z)).collect()).facing_from(side, Edge::Rail, year);
        }
    }
    // the side nearest the water: a stream, or a river broad enough to carry boats
    if water {
        let step = hw.hypot(hd) + 0.03;
        let to = (0..8).map(|i| { let a = i as f32 * std::f32::consts::FRAC_PI_4; (a.cos(), a.sin()) }).min_by(|a, b| world::water_dist(g, x + a.0 * step, z + a.1 * step).total_cmp(&world::water_dist(g, x + b.0 * step, z + b.1 * step)));
        if let Some((dx, dz)) = to {
            let side = plot.side_toward(own(dx, dz));
            let broad = g.rivers.iter().flat_map(|rv| rv.pts.iter().zip(&rv.half)).map(|(p, half)| ((p.x - x).hypot(p.y - z), *half)).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(false, |(_, half)| half >= 0.03);
            // (a quay stands on the water: a plot whose side lies a field back from the bank has none)
            let (a, b) = (plot.outline[side], plot.outline[(side + 1) % plot.outline.len()]);
            let (mx, mz) = map((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
            let on_the_bank = world::water_dist(g, mx, mz) < 0.06;
            if side != 0 && plot.edges[side] == Edge::Wall {
                plot = plot.facing(side, Edge::Water { navigable: broad && on_the_bank });
            }
        }
    }
    plot
}

/// University `f` as it stands in year `k`: a quad for every so many students
/// it has had at the most, each built the year they first called for it
/// (`town::campus`), on its plot at the height its yard is levelled to.
#[allow(clippy::too_many_arguments)]
fn campus(r: &Replay, slots: &Slots, f: usize, k: usize, lod: &Lod, lk: &Look, solid: &mut Builder, height: &dyn Fn(f32, f32) -> f32) {
    use isostate_gen::town::campus;
    let (Some(&(x, z, yaw)), Some(plot)) = (slots.firm_pos.get(f), slots.firm_plot.get(f)) else { return };
    let k0 = r.header.methods[r.header.firms[f].method].k0.max(1e-6);
    let first = r.firm_first.get(f).copied().unwrap_or(0).max(0) as usize;
    let students: Vec<(i32, f32)> = (first..=k).filter_map(|y| { let kk = replay::firm_k(r, f, y); (kk > 0.0).then(|| (r.y0 + y as i32, kk / k0 * replay::STUDENTS_A_SIZE)) }).collect();
    if students.is_empty() {
        return;
    }
    let laid = campus::lay(plot, &campus::built(&students), firm_seed(f));
    let site_ = Site::on(Vec3::new(x, slots.firm_level[f], z), yaw, height);
    campus::campus(solid, &site_, &laid, r.y0 + k as i32, lod.at(x, z), lk);
}

/// Whether plot `outer` holds all of plot `inner`, whose origin lies at `at` in `outer`'s frame.
fn holds(outer: &Plot, inner: &Plot, at: (f32, f32)) -> bool {
    let n = outer.outline.len();
    inner.outline.iter().all(|p| {
        let p = (p.0 + at.0, p.1 + at.1);
        (0..n).all(|i| {
            let (a, o) = (outer.outline[i], outer.outward(i));
            (p.0 - a.0) * o.0 + (p.1 - a.1) * o.1 <= 1e-4
        })
    })
}

/// A works as the planner takes it in year `k`: its plan, and how it stands that year.
pub struct FirmSite {
    pub plan: std::sync::Arc<site::Plan>,
    pub now: site::Now,
}

/// The plans already made, by firm and the mark of what each was made from
/// (its plot, the stages of its growth so far, what its plot's sides face
/// that year): a plan depends on a works' whole history, so it is made once
/// and kept, and a year looked at again finds it.
///
/// They are kept with the run's slots (`Slots::plans`), so another game or
/// another recorded run begins with none, and they do not grow without end:
/// each plan remembers the last building of a year's scenery that asked for
/// it, and when there are more than `PlanCache::room` allows, those that the
/// last `KEPT_FOR` buildings did not ask for are let go (a year looked at
/// again long after makes its plans again, which is all it costs).
#[derive(Default)]
pub struct PlanCache {
    plans: std::collections::HashMap<(usize, u64), (std::sync::Arc<site::Plan>, u32)>,
    /// how many years' scenery has been built with it
    built: u32,
}

impl PlanCache {
    /// How many buildings of a year's scenery a plan is kept for after the last that asked for it, when room is short.
    const KEPT_FOR: u32 = 8;

    /// How many plans are kept before any is let go: four to each works that stands, and a thousand.
    fn room(standing: usize) -> usize {
        4 * standing + 1000
    }

    fn get(&mut self, key: (usize, u64)) -> Option<std::sync::Arc<site::Plan>> {
        let built = self.built;
        self.plans.get_mut(&key).map(|(plan, asked)| {
            *asked = built;
            plan.clone()
        })
    }

    fn has(&self, key: (usize, u64)) -> bool {
        self.plans.contains_key(&key)
    }

    /// A plan already made, looked at without its being counted as asked for.
    fn peek(&self, key: (usize, u64)) -> Option<std::sync::Arc<site::Plan>> {
        self.plans.get(&key).map(|(plan, _)| plan.clone())
    }

    fn keep(&mut self, key: (usize, u64), plan: std::sync::Arc<site::Plan>) {
        self.plans.insert(key, (plan, self.built));
    }

    /// A year's scenery has been built, with `standing` works in it: let go what has not been asked for of late, if there is too much.
    fn built_a_year(&mut self, standing: usize) {
        if self.plans.len() > PlanCache::room(standing) {
            let built = self.built;
            self.plans.retain(|_, (_, asked)| built - *asked < PlanCache::KEPT_FOR);
        }
        self.built += 1;
    }

    pub fn len(&self) -> usize {
        self.plans.len()
    }
}

/// The ground works `f` has taken in by year `k` (`site::Plan::enclosed`), in
/// its own frame, where the year's scenery has already made its plan: for the
/// click and the pointer (pick.rs), which never make one.
pub fn firm_yard(r: &Replay, slots: &Slots, f: usize, k: usize) -> Option<Plot> {
    let facts = firm_facts(r, slots, f, k)?;
    let plan = slots.plans.lock().ok()?.peek((f, facts.mark))?;
    Some(plan.enclosed.clone())
}

/// The plan of a works whose facts are in hand (found among those already made, or made and kept), and how it stands in year `k`.
fn planned(r: &Replay, slots: &Slots, f: usize, k: usize, lk: &Look, facts: &Facts) -> FirmSite {
    let firm = &r.header.firms[f];
    let year = r.y0 + k as i32;
    let kept = slots.plans.lock().unwrap().get((f, facts.mark));
    let plan = kept.unwrap_or_else(|| {
        let kind = firm_kind(r, f);
        let process = process_of(&r.header, firm.method);
        let plan = std::sync::Arc::new(site::plan(kind, &process, &facts.stages, &slots.firm_plot[f], year, firm_seed(f), lk));
        slots.plans.lock().unwrap().keep((f, facts.mark), plan.clone());
        plan
    });
    let history = &facts.history;
    let size = history.last().map_or(0.4, |h| h.1);
    let top = history.iter().map(|h| h.1).fold(0.0f32, f32::max);
    let shrunk_for = history.iter().rev().take_while(|h| h.1 < top * 0.8).count() as i32;
    if let Some(state) = closed_state(facts.closed_for) {
        // closed: cold, with what it could not sell about it, and then derelict
        return FirmSite { plan, now: site::Now { year, size, state, busy: 0.0, stock_in: 0.1, stock_out: 0.3, shrunk_for, detail: Detail::Near } };
    }
    let kk = replay::firm_k(r, f, k);
    let before = if k > 0 { replay::firm_k(r, f, k - 1) } else { kk };
    // (scaffolding the year it is first built, unless it stood when the run began)
    let state = if history.len() == 1 && history[0].0 > r.y0 { State::GoingUp } else { State::Working };
    let (rose, fell) = (kk > before * 1.02 && history.len() > 1, kk < before * 0.98);
    let busy = if rose { 0.9 } else if fell { 0.45 } else { 0.75 };
    // (a works keeps a little more or less about it than its neighbour, by a number of its own that never changes)
    let own = |n: i32| 0.12 * (world::hash2(f as i32, n, 53) - 0.5);
    let stock_in = (if rose { 0.8 } else if fell { 0.35 } else { 0.6 }) + own(1);
    let stock_out = (if rose { 0.3 } else if fell { 0.85 } else { 0.5 }) + own(2);
    FirmSite { plan, now: site::Now { year, size, state, busy, stock_in, stock_out, shrunk_for, detail: Detail::Near } }
}

/// What the plan of a works is made from in a year: its size in every year it
/// has stood so far, the stages of its growth, and a mark of those and of its
/// plot as its sides face that year, by which a plan already made is found.
struct Facts {
    history: Vec<(i32, f32)>,
    stages: Vec<site::Stage>,
    mark: u64,
    /// how many years it has had no capacity: nought while it is at work
    closed_for: usize,
}

/// The facts of a works that is at work in year `k`, or that was within the
/// last `STANDS_CLOSED` years and still stands.
fn firm_facts(r: &Replay, slots: &Slots, f: usize, k: usize) -> Option<Facts> {
    // (a works stands from the year it is built: the shops before that, and a counted
    // step's always, are in their makers' houses)
    let first = built_from(r, f).filter(|&from| from <= k)?;
    // the last year it had any capacity
    let last = (k.saturating_sub(STANDS_CLOSED).max(first)..=k).rev().find(|&i| replay::firm_k(r, f, i) > 0.0)?;
    let closed_for = k - last;
    let (phase, cap) = (firm_phase(f), slots.firm_cap.get(f).copied().unwrap_or(f32::MAX));
    let size_of = |kk: f32| works::rung_size(works::rung(firm_ratio(r, f, kk), phase), phase).min(cap);
    let history: Vec<(i32, f32)> = (first..=last).filter_map(|i| { let kk = replay::firm_k(r, f, i); (kk > 0.0).then(|| (r.y0 + i as i32, size_of(kk))) }).collect();
    let stages = site::stages(&history);
    let year = r.y0 + k as i32;
    let plot = slots.firm_plot.get(f)?;
    let mark = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for s in &stages {
            (s.year, s.size.to_bits()).hash(&mut h);
        }
        for p in &plot.outline {
            (p.0.to_bits(), p.1.to_bits()).hash(&mut h);
        }
        for i in 0..plot.edges.len() {
            plot.edge(i, year).hash(&mut h);
        }
        for p in &plot.line {
            (p.0.to_bits(), p.1.to_bits()).hash(&mut h);
        }
        // (and the plots it grew out of)
        let mut before = plot.before.as_deref();
        while let Some(b) = before {
            (b.at.0.to_bits(), b.at.1.to_bits(), b.from).hash(&mut h);
            for p in &b.plot.outline {
                (p.0.to_bits(), p.1.to_bits()).hash(&mut h);
            }
            before = b.plot.before.as_deref();
        }
        // (and which fuel lies in its yards: `site::Process::fuel`'s year)
        (year >= site::COAL_FROM).hash(&mut h);
        (r.header.firms[f].method, r.header.meta.seed).hash(&mut h);
        h.finish()
    };
    Some(Facts { history, stages, mark, closed_for })
}

/// What the plans of year `k` hold, in a line, for ISOSTATE_TIMING: how many
/// works have the railway running by their plot (and of those, how many
/// a siding that is led out to it), a wharf, a neighbour over the wall, parts out of use,
/// and how many were built smaller than they are for want of room on their
/// plot. With ISOSTATE_PLOTS, where the first few of each stand, for pointing
/// a camera at them.
fn plans_said(r: &Replay, slots: &Slots, k: usize, sites: &[Option<FirmSite>]) -> String {
    let year = r.y0 + k as i32;
    let names = ["the line by its plot", "a siding", "a wharf", "a works that feeds it over the wall", "one it feeds", "parts out of use", "a stage built smaller for want of room", "a stage that found no room at all", "its gate shut", "its roofs falling in"];
    let mut count = [0usize; 10];
    let mut places: [Vec<String>; 10] = Default::default();
    let mut all = 0;
    // the capacity the works have and what their stages come to; and the ground the process
    // buildings of those stages want (`site::stage_size`) and what of it they were given
    let (mut have, mut staged, mut wanted, mut built) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let ground = |size: f32| size.powf(0.64);
    for (f, fs) in sites.iter().enumerate() {
        let Some(fs) = fs else { continue };
        all += 1;
        let plan = &fs.plan;
        if !matches!(fs.now.state, State::Idle | State::Derelict) {
            have += fs.now.size;
            staged += plan.stages.last().map_or(0.0, |s| s.size);
            wanted += plan.stages.iter().enumerate().map(|(i, st)| ground(site::stage_size(st.size, if i == 0 { 0.0 } else { plan.stages[i - 1].size }))).sum::<f32>();
            built += plan.parts.iter().filter(|p| p.role == site::Role::Core).map(|p| ground(p.size)).sum::<f32>();
        }
        let faces = |want: Edge| (0..plan.plot.edges.len()).any(|i| plan.plot.edge(i, year) == want);
        let top = plan.stages.last().map_or(0.0, |s| s.size);
        let has = [faces(Edge::Rail), plan.siding.is_some(), plan.wharf.is_some(), faces(Edge::Fed), faces(Edge::Feeds), fs.now.shrunk_for > 0 && plan.stages.len() > 1 && fs.now.size < top, plan.squeezed > 0, plan.dropped > 0, fs.now.state == State::Idle, fs.now.state == State::Derelict];
        for (i, _) in has.iter().enumerate().filter(|(_, h)| **h) {
            count[i] += 1;
            if places[i].len() < 6 {
                let (x, z, _) = slots.firm_pos[f];
                places[i].push(format!("{} at {x:.2},{z:.2}", firm_kind(r, f).label()));
            }
        }
    }
    let mut out = format!("works standing in {year}: {all}; {}; of the capacity of those at work {:.0}% is in the stages they were built in, and the process buildings of those stages have {:.0}% of the ground they want", names.iter().zip(count).map(|(n, c)| format!("{c} with {n}")).collect::<Vec<_>>().join(", "), 100.0 * staged / have.max(1e-6), 100.0 * built / wanted.max(1e-6));
    if std::env::var_os("ISOSTATE_PLOTS").is_some() {
        for (n, p) in names.iter().zip(&places).filter(|(_, p)| !p.is_empty()) {
            out.push_str(&format!("\n  with {n}: {}", p.join("; ")));
        }
    }
    // the works standing in the towns ISOSTATE_TOWNS names (by the start of their names, with
    // commas between), against the works and counted shops at work there (`built_from`)
    if let Ok(names) = std::env::var("ISOSTATE_TOWNS") {
        let k = (year - r.y0).max(0) as usize;
        for name in names.split(',').map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty()) {
            let Some(t) = r.header.towns.iter().position(|t| t.name.to_lowercase().starts_with(&name)) else { continue };
            let ours = |f: usize| r.header.firms[f].town == t as i32;
            let at_work = (0..r.header.firms.len()).filter(|&f| ours(f) && replay::firm_k(r, f, k) > 0.0).count();
            let standing = sites.iter().enumerate().filter(|(f, s)| s.is_some() && ours(*f)).count();
            let people = r.town_pop.get(k * r.n_towns + t).copied().unwrap_or(0.0);
            out.push_str(&format!("\n  {} in {year}: {people:.0} people, {standing} works standing, of {at_work} works and counted shops at work", r.header.towns[t].name));
        }
    }
    out
}

/// The works of firm `f` as it is drawn in year `k`, if it stands then: the
/// size from its ladder, the state from what the year did to it.
pub fn firm_works(r: &Replay, slots: &Slots, f: usize, k: usize) -> Option<works::Works> {
    let kk = replay::firm_k(r, f, k);
    let built = built_from(r, f)?;
    if kk <= 0.0 || k < built {
        return None;
    }
    let firm = &r.header.firms[f];
    let phase = firm_phase(f);
    let rung = works::rung(firm_ratio(r, f, kk), phase);
    let before = if k > built { replay::firm_k(r, f, k - 1) } else if k > 0 { 0.0 } else { kk };
    // scaffolding the first year a works stands, and the year it grows a size
    let state = if before <= 0.0 && (firm.born > r.y0 || k > 0) {
        State::GoingUp
    } else if before > 0.0 && rung > works::rung(firm_ratio(r, f, before), phase) {
        State::Extending
    } else {
        State::Working
    };
    Some(works::Works {
        kind: firm_kind(r, f),
        size: works::rung_size(rung, phase).min(slots.firm_cap.get(f).copied().unwrap_or(f32::MAX)),
        founded: firm.born,
        state,
        water: slots.firm_water.get(f).copied().unwrap_or(false),
        rail: r.trans[k * r.n + firm.cell] & 4 != 0,
        // the level is the camera's to choose: `build_year` sets it for each works
        detail: Detail::Near,
        seed: firm_seed(f),
    })
}

impl Slots {
    /// An edit taken back (back.rs): the works from `firms` on are forgotten,
    /// and give up their ground and their plans. A works kept that was found
    /// new ground in a year now forgotten (it outgrew its own, or a church came
    /// to it) keeps the new ground: what it stood on before is not kept.
    pub fn forget(&mut self, firms: usize) {
        self.firm_pos.truncate(firms);
        self.firm_cap.truncate(firms);
        self.firm_water.truncate(firms);
        self.firm_plot.truncate(firms);
        self.firm_level.truncate(firms);
        self.firm_rung.truncate(firms);
        self.firm_room.truncate(firms);
        if let Ok(mut plans) = self.plans.lock() {
            plans.plans.retain(|&(f, _), _| f < firms);
        }
    }

    /// An edit taken back with universities standing after the works
    /// (`replay::stand_universities`): the `n` that stood from place `from` in
    /// the list stand from place `to` now, with fewer works before them, and
    /// keep the ground they had; every works after them is forgotten, as by
    /// `forget`. (Their plans are let go, and made again for their new places.)
    pub fn keep_after(&mut self, from: usize, to: usize, n: usize) {
        fn down<T: Clone>(v: &mut Vec<T>, from: usize, to: usize, n: usize) {
            if from + n <= v.len() && to <= from {
                for i in 0..n {
                    v[to + i] = v[from + i].clone();
                }
            }
            v.truncate(to + n);
        }
        down(&mut self.firm_pos, from, to, n);
        down(&mut self.firm_cap, from, to, n);
        down(&mut self.firm_water, from, to, n);
        down(&mut self.firm_plot, from, to, n);
        down(&mut self.firm_level, from, to, n);
        down(&mut self.firm_rung, from, to, n);
        down(&mut self.firm_room, from, to, n);
        if let Ok(mut plans) = self.plans.lock() {
            plans.plans.retain(|&(f, _), _| f < to);
        }
    }

    /// A live game's year has put `by` new works before the universities that
    /// stand after the works from place `from` (`game::take_year`): their
    /// ground moves along with them, and the new works' places are left to be
    /// laid out (`UNLAID`), so that a university stands where it stood.
    pub fn shift_after(&mut self, from: usize, by: usize) {
        fn open<T: Clone>(v: &mut Vec<T>, from: usize, by: usize, blank: T) {
            let at = from.min(v.len());
            v.splice(at..at, std::iter::repeat_n(blank, by));
        }
        open(&mut self.firm_pos, from, by, (0.0, 0.0, 0.0));
        open(&mut self.firm_cap, from, by, f32::MAX);
        open(&mut self.firm_water, from, by, false);
        open(&mut self.firm_plot, from, by, Plot::rect(0.1, 0.08));
        open(&mut self.firm_level, from, by, 0.0);
        open(&mut self.firm_rung, from, by, UNLAID);
        open(&mut self.firm_room, from, by, Room::Proper);
        if let Ok(mut plans) = self.plans.lock() {
            plans.plans.retain(|&(f, _), _| f < from);
        }
    }
}

/// One field of the slots' works (`Slots::firm_pos` and the rest) for the
/// works of one cell only, looked up by the works' number as the whole list
/// is: so that the cells can be laid out side by side, each with its own.
struct Local<T> {
    at: std::sync::Arc<std::collections::HashMap<usize, usize>>,
    v: Vec<T>,
}

impl<T> Local<T> {
    fn get(&self, f: usize) -> Option<&T> {
        self.at.get(&f).and_then(|&i| self.v.get(i))
    }
}

impl<T> std::ops::Index<usize> for Local<T> {
    type Output = T;
    fn index(&self, f: usize) -> &T {
        &self.v[self.at[&f]]
    }
}

impl<T> std::ops::IndexMut<usize> for Local<T> {
    fn index_mut(&mut self, f: usize) -> &mut T {
        &mut self.v[self.at[&f]]
    }
}

/// The ground of the works of one cell, taken out of the slots to be laid out
/// (`lay_out`) and put back after.
struct CellGround {
    firms: Vec<usize>,
    firm_pos: Local<(f32, f32, f32)>,
    firm_cap: Local<f32>,
    firm_water: Local<bool>,
    firm_plot: Local<Plot>,
    firm_level: Local<f32>,
    firm_room: Local<Room>,
}

impl CellGround {
    fn of(slots: &Slots, firms: &[usize]) -> CellGround {
        let at = std::sync::Arc::new(firms.iter().enumerate().map(|(i, &f)| (f, i)).collect::<std::collections::HashMap<usize, usize>>());
        fn take<T: Clone>(at: &std::sync::Arc<std::collections::HashMap<usize, usize>>, all: &[T], firms: &[usize]) -> Local<T> {
            Local { at: at.clone(), v: firms.iter().map(|&f| all[f].clone()).collect() }
        }
        CellGround {
            firms: firms.to_vec(),
            firm_pos: take(&at, &slots.firm_pos, firms),
            firm_cap: take(&at, &slots.firm_cap, firms),
            firm_water: take(&at, &slots.firm_water, firms),
            firm_plot: take(&at, &slots.firm_plot, firms),
            firm_level: take(&at, &slots.firm_level, firms),
            firm_room: take(&at, &slots.firm_room, firms),
        }
    }

    fn put_back(self, slots: &mut Slots) {
        let CellGround { firms, firm_pos, firm_cap, firm_water, firm_plot, firm_level, firm_room } = self;
        for (i, ((((pos, cap), water), plot), (level, room))) in firm_pos.v.into_iter().zip(firm_cap.v).zip(firm_water.v).zip(firm_plot.v).zip(firm_level.v.into_iter().zip(firm_room.v)).enumerate() {
            let f = firms[i];
            (slots.firm_pos[f], slots.firm_cap[f], slots.firm_water[f], slots.firm_plot[f], slots.firm_level[f], slots.firm_room[f]) = (pos, cap, water, plot, level, room);
        }
    }
}

/// The rung of a works' place in the slots that has not been laid out yet
/// (`Slots::shift_after`): it is new to `place_new_firms`.
const UNLAID: i32 = i32::MIN;

/// Give every works its ground. A live game calls this each year as firms are
/// founded and grow: only the cells where a works is new, or has outgrown
/// the ground set aside for it, are laid out again, and in those every works
/// that has ground enough keeps it (`lay_out`). A year in which no works is
/// new and none has outgrown its ground touches nothing.
pub fn place_new_firms(r: &Replay, g: &Ground, slots: &mut Slots) {
    let n = r.header.firms.len();
    let lives: Vec<(usize, usize, f32)> = (0..n).map(|f| firm_life(r, f)).collect();
    // the works that stand as buildings by now (`built_from`): the rest are shops in houses,
    // and are given no ground, until one grows to be a works
    let built: Vec<bool> = (0..n).map(|f| built_from(r, f).is_some()).collect();
    let rungs: Vec<i32> = (0..n).map(|f| if built[f] { works::rung(firm_ratio(r, f, lives[f].2), firm_phase(f)) } else { UNLAID }).collect();
    // which works have no ground yet, which have outgrown theirs, and which keep it
    let mut held: Vec<Held> = (0..n).map(|f| match slots.firm_rung.get(f) { _ if !built[f] => Held::Kept, None | Some(&UNLAID) => Held::New, Some(&set) if rungs[f] > set => Held::Again, Some(_) => Held::Kept }).collect();
    let mut dirty: std::collections::HashSet<usize> = (0..n).filter(|&f| held[f] != Held::Kept).map(|f| r.header.firms[f].cell).collect();
    // the size each works that has ground was drawn at
    let was: Vec<f32> = (0..n).map(|f| match slots.firm_rung.get(f) { Some(&set) if set != UNLAID => works::rung_size(set, firm_phase(f)).min(slots.firm_cap.get(f).copied().unwrap_or(f32::MAX)), _ => 0.4 }).collect();
    slots.firm_pos.resize(n, (0.0, 0.0, 0.0));
    slots.firm_cap.resize(n, f32::MAX);
    slots.firm_water.resize(n, false);
    slots.firm_plot.resize(n, Plot::rect(0.1, 0.08));
    slots.firm_level.resize(n, 0.0);
    slots.firm_room.resize(n, Room::Proper);
    let cen = crate::network::centres(r);
    // the churchyards of every year so far. When one is new (a town founded, a church rebuilt
    // bigger, or moved by a road), the cells it reaches are laid out again,
    // so that a works standing where the church has come to gives way to it
    let yards = world::timed("churchyards", || towns::churchyards(r, g, &cen));
    let marks = yards.iter().fold(0u64, |all, y| all ^ y.mark());
    if marks != slots.churchyards {
        slots.churchyards = marks;
        for y in &yards {
            let reach = |c: usize| y.meets_box((c % r.w) as f32 + 0.5, (c / r.w) as f32 + 0.5, 0.5, 0.5);
            for (f, firm) in r.header.firms.iter().enumerate().filter(|&(f, firm)| built[f] && reach(firm.cell)) {
                dirty.insert(firm.cell);
                // (every works of such a cell is looked at again, and one that stands where the
                // church has come to is found other ground)
                if held[f] == Held::Kept {
                    held[f] = Held::Again;
                }
            }
        }
    }
    if dirty.is_empty() {
        return;
    }
    let ways = world::timed("works' ways", || ways(r, g, &cen, r.filled.clamp(1, r.ny) - 1));
    let tracks = world::timed("works' tracks", || tracks(r, g, &cen, r.filled.clamp(1, r.ny) - 1));
    let mut by_cell: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for f in (0..n).filter(|&f| built[f]) {
        if dirty.contains(&r.header.firms[f].cell) {
            by_cell.entry(r.header.firms[f].cell).or_default().push(f);
        }
    }
    let (mut squeezed, mut homeless) = (0, 0);
    let stood: Vec<(f32, f32, f32)> = slots.firm_pos.clone();
    world::timed("works' lay-out", || {
        // each cell is laid out on its own, so the cells are laid out side by side, each with its
        // works' ground taken out of the slots and put back after: a game opened from a save lays
        // out every works there ever was at once (the same ground as one by one, in any order)
        use rayon::prelude::*;
        let cells: Vec<(usize, Vec<usize>)> = by_cell.into_iter().collect();
        let laid: Vec<(CellGround, usize, usize)> = cells
            .into_par_iter()
            .map(|(cell, mut firms)| {
                firms.sort_by_key(|&f| (r.header.firms[f].born, f));
                let mut own = CellGround::of(slots, &firms);
                let (a, b) = lay_out(r, g, &cen, ways.get(&cell).map_or(&[][..], |v| v), &tracks, &yards, cell, &firms, &lives, &rungs, &was, &held, &mut own);
                (own, a, b)
            })
            .collect();
        for (own, a, b) in laid {
            own.put_back(slots);
            squeezed += a;
            homeless += b;
        }
    });    if std::env::var_os("ISOSTATE_TIMING").is_some() {
        // the works whose ground, as it was set aside, meets a churchyard or the way to its gate in a year both stand
        let in_churchyard = (0..n)
            .filter(|&f| built[f])
            .filter(|&f| {
                let ((x, z, yaw), (from, to, _)) = (slots.firm_pos[f], lives[f]);
                let (w, d) = site::ground(firm_kind(r, f), works::rung_size(rungs[f], firm_phase(f)).min(slots.firm_cap[f]));
                let (hx, hz) = if (yaw / std::f32::consts::FRAC_PI_2).round() as i32 % 2 == 0 { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
                yards.iter().any(|y| from < y.to && y.from < to && y.meets_box(x, z, hx, hz))
            })
            .count();
        if std::env::var_os("ISOSTATE_PLOTS").is_some() {
            for y in &yards {
                eprintln!("the church of town {} stands at {:.2}, {:.2} from {}{}", y.town, y.at.x, y.at.y, r.y0 + y.from as i32, if y.to == usize::MAX { String::new() } else { format!(" to {}", r.y0 + y.to as i32) });
            }
            // and the universities, which stand as works (`replay::stand_universities`)
            for f in (0..n).filter(|&f| r.header.firms[f].name.starts_with("The University of")) {
                let (x, z, _) = slots.firm_pos[f];
                eprintln!("{} stands at {x:.2}, {z:.2}, drawn no bigger than {:.1} times the standard size", r.header.firms[f].name, slots.firm_cap.get(f).copied().unwrap_or(f32::MAX));
            }
        }
        eprintln!("works laid out in {} cells: {} of {} drawn smaller than they are for want of room, {} with no ground of their own, {} on the ground of a church ({} churchyards over the years)", dirty.len(), squeezed, built.iter().filter(|&&b| b).count(), homeless, in_churchyard, yards.len());
        // in those cells: how many were new, how many were found ground again (and stayed where they stood), how many kept theirs
        let (dirty, held, built) = (&dirty, &held, &built);
        let there = |want: Held| (0..n).filter(move |&f| built[f] && dirty.contains(&r.header.firms[f].cell) && held[f] == want);
        // (a works that took in the ground about it has its middle moved, and what it built stands where it stood)
        let grew = |f: &usize| slots.firm_plot[*f].before.as_ref().is_some_and(|b| b.from == r.y0 + (r.filled.clamp(1, r.ny) - 1) as i32);
        eprintln!("  {} works were new; {} were found ground again, {} of them where they stood and {} on more ground about it; {} kept their ground as it was", there(Held::New).count(), there(Held::Again).count(), there(Held::Again).filter(|&f| (stood[f].0, stood[f].1) == (slots.firm_pos[f].0, slots.firm_pos[f].1)).count(), there(Held::Again).filter(grew).count(), there(Held::Kept).count());
        if std::env::var_os("ISOSTATE_PLOTS").is_some() {
            for f in there(Held::Again).filter(grew).take(8) {
                eprintln!("  {} grew at {:.2},{:.2}", firm_kind(r, f).label(), slots.firm_pos[f].0, slots.firm_pos[f].1);
            }
        }
        // how much the land rises across each works' plot: a yard is levelled, so this is how
        // high its retaining wall stands at the most
        let mut rises: Vec<(f32, usize)> = (0..n)
            .filter(|&f| built[f])
            .map(|f| {
                let (x, z, yaw) = slots.firm_pos[f];
                let (x0, x1, z0, z1) = slots.firm_plot[f].bounds();
                let (w, d) = (x1 - x0, z1 - z0);
                let (hx, hz) = if (yaw / std::f32::consts::FRAC_PI_2).round() as i32 % 2 == 0 { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
                (rise_across(g, x, z, hx, hz), f)
            })
            .collect();
        rises.sort_by(|a, b| a.0.total_cmp(&b.0));
        if !rises.is_empty() {
            let at = |q: f32| rises[((rises.len() - 1) as f32 * q) as usize].0;
            let over = |h: f32| rises.iter().filter(|r| r.0 > h).count();
            eprintln!("the land across a works' plot rises {:.3} at the middle works, {:.3} at nine in ten, {:.3} at ninety-nine in a hundred and {:.3} at the most; {} of {} rise more than {} (the most a yard is given while ground is not short; a storey is 0.0205), {} more than {}", at(0.5), at(0.9), at(0.99), at(1.0), over(Room::Proper.rise()), n, Room::Proper.rise(), over(Room::Tight.rise()), Room::Tight.rise());
            if std::env::var_os("ISOSTATE_PLOTS").is_some() {
                let steepest: Vec<String> = rises.iter().rev().take(8).map(|&(rise, f)| format!("{} at {:.2},{:.2} (from {}, {rise:.3})", firm_kind(r, f).label(), slots.firm_pos[f].0, slots.firm_pos[f].1, r.header.firms[f].born)).collect();
                eprintln!("  the steepest: {}", steepest.join("; "));
            }
        }
    }
    if std::env::var_os("ISOSTATE_PLOTS").is_some() {
        // the cells with the most works at the end, and what stands in each, for pointing a camera
        let last = r.filled.clamp(1, r.ny) - 1;
        let mut cells: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
        for f in (0..n).filter(|&f| replay::firm_k(r, f, last) > 0.0 && stands(r, f, last)) {
            cells.entry(r.header.firms[f].cell).or_default().push(f);
        }
        let mut busiest: Vec<(usize, Vec<usize>)> = cells.into_iter().collect();
        busiest.sort_by_key(|c| std::cmp::Reverse(c.1.len()));
        for (cell, firms) in busiest.iter().take(24) {
            let mut kinds: std::collections::BTreeMap<&str, (usize, f32, i32)> = Default::default();
            for &f in firms {
                let e = kinds.entry(firm_kind(r, f).label()).or_insert((0, 0.0, i32::MAX));
                *e = (e.0 + 1, e.1.max(firm_ratio(r, f, replay::firm_k(r, f, last))), e.2.min(r.header.firms[f].born));
            }
            let (x, z, _) = slots.firm_pos[firms[0]];
            eprintln!("works in cell {},{} (one at {:.2},{:.2}): {}", cell % r.w, cell / r.w, x, z, kinds.iter().map(|(k, v)| format!("{} {k} (to size {:.1}, from {})", v.0, v.1, v.2)).collect::<Vec<_>>().join("; "));
        }
    }
    slots.firm_rung = rungs;
}

/// The churchyards the railway of year `k` goes round (`towns::kept_from_rails`).
pub(crate) fn kept_from_rails(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize) -> Vec<crate::rails::KeepOut> {
    towns::kept_from_rails(r, g, cen, k)
}

pub fn make_slots(r: &Replay, g: &Ground) -> Slots {
    world::timed("slots", || make_slots_inner(r, g))
}

fn make_slots_inner(r: &Replay, g: &Ground) -> Slots {
    let mut slots = Slots {
        trees: grid_slots(r, g, TREE_SLOTS, 11, 0.9, true),
        houses: grid_slots(r, g, 7, 12, 0.7, false),
        farms: Vec::new(),
        mines: grid_slots(r, g, 2, 14, 0.7, false),
        pit_ground: pits::ground_spots(r, g),
        pits: Default::default(),
        firm_pos: Vec::new(),
        firm_cap: Vec::new(),
        firm_water: Vec::new(),
        firm_plot: Vec::new(),
        firm_level: Vec::new(),
        plans: Default::default(),
        layout: Default::default(),
        firm_rung: Vec::new(),
        firm_room: Vec::new(),
        churchyards: 0,
        hedge: Vec::new(),
        hedge_open: Vec::new(),
        farm_open: Vec::new(),
    };
    (slots.hedge, slots.hedge_open) = hedge_slots(r, g).into_iter().unzip();
    slots.farms = grid_slots(r, g, 2, 13, 0.5, true).into_iter().map(|s| farm_spot(g, s)).collect();
    slots.farm_open = slots.farms.iter().map(|s| g.land.open_until[s.place.parcel as usize]).collect();
    // every works gets ground in its cell, first come first served
    place_new_firms(r, g, &mut slots);
    slots
}

/// The measuring tools that environment variables ask for, in this order:
/// ISOSTATE_AREAS (plan.rs), ISOSTATE_RAIL_CHECK (rails.rs), ISOSTATE_PLAN
/// (plan.rs), ISOSTATE_TOWNS=years, ISOSTATE_BENCH_LAND and ISOSTATE_BENCH (plan.rs). The first one asked for does its
/// work and prints what it found, and the answer is whether one did, for the
/// program to stop. Called where the options are read, and not from
/// `make_slots`, so that nothing else that makes the slots can end the program.
pub fn measure(r: &Replay, g: &Ground, slots: &Slots, cen: &[(f32, f32)]) -> bool {
    if crate::plan::maybe_areas(r, g) || crate::rails::maybe_check(r, g) || crate::plan::maybe_write(r, g, slots) || crate::carts::maybe_check(r, g, cen) {
        return true;
    }
    // (task A) ISOSTATE_TOWNS=years: every year's towns laid out in turn and counted (it stops the program itself)
    towns::maybe_years(r, g, slots);
    crate::plan::maybe_bench_land(r, g, slots, cen) || crate::plan::maybe_bench(r, g, slots, cen)
}

/// Spots on the hedges: a grid of candidates in every land cell, each moved
/// onto the nearest edge of its field. The spot keeps the class of the field it
/// started in, so a tree only grows on the hedges of farm and pasture.
fn hedge_slots(r: &Replay, g: &Ground) -> Vec<(Slot, i32)> {
    use rayon::prelude::*;
    let n = 7usize;
    (0..r.n)
        .into_par_iter()
        .flat_map_iter(|c| {
            let mut out = Vec::new();
            if !world::has_land(r, g, c) {
                return out;
            }
            let (cx, cy) = ((c % r.w) as f32, (c / r.w) as f32);
            for j in 0..n {
                for i in 0..n {
                    let id = (c * n * n + j * n + i) as i32;
                    let x = cx + (i as f32 + 0.5 + 0.9 * (world::hash2(id, 1, 17) - 0.5)) / n as f32;
                    let z = cy + (j as f32 + 0.5 + 0.9 * (world::hash2(id, 2, 17) - 0.5)) / n as f32;
                    if world::height_at(g, x, z) < 0.05 {
                        continue;
                    }
                    let f = world::field_at(g, x, z);
                    if f.edge > 0.08 {
                        continue;
                    }
                    // step onto the edge, twice, as the gentle warp of the fields
                    // makes the first step fall a little short
                    let (mut hx, mut hz) = (x + f.toward.x * f.edge, z + f.toward.y * f.edge);
                    let f2 = world::field_at(g, hx - f.toward.x * 0.004, hz - f.toward.y * 0.004);
                    if f2.cut.id == f.cut.id && f2.block.i == f.block.i && f2.block.j == f.block.j {
                        hx += f2.toward.x * (f2.edge - 0.004).max(0.0);
                        hz += f2.toward.y * (f2.edge - 0.004).max(0.0);
                    }
                    if world::height_at(g, hx, hz) < 0.05 || world::water_dist(g, hx, hz) < 0.03 {
                        continue;
                    }
                    // trees stand thicker in some districts than others
                    let u = world::hash2(id, 3, 17);
                    if u > 0.05 + 0.12 * (0.5 + 0.5 * world::vnoise(hx * 0.45, hz * 0.45, 181)) {
                        continue;
                    }
                    let (wc, sub) = world::class_key(g, x, z);
                    let slot = Slot {
                        x: hx,
                        z: hz,
                        wcell: wc as u32,
                        sub,
                        place: world::place_at(g, x, z),
                        u,
                        v: world::hash2(id, 4, 17),
                        yaw: world::hash2(id, 5, 17) * std::f32::consts::TAU,
                    };
                    out.push((slot, g.land.open_until[slot.place.parcel as usize]));
                }
            }
            out
        })
        .collect()
}

/// The share of a square's farm sites that have a farmstead on them (Lexi 20: "Areas outside of
/// the cities are slightly too populated, there should be sparser bits of the map. Houses should
/// take into account availability of resources and access to towns / congregate into small
/// communities"). Until 29 November 2026 it was 0.32 everywhere. Now it is less where the way to
/// market is long (the square's cost of the way, `Replay::dist`, the Reach view's figure), and it
/// swells and fades over the land on a scale of a few squares, so farms gather into clusters with
/// open fields between them. Over a whole island it comes to about four fifths of what it was.
fn farm_share(r: &Replay, k: usize, c: usize, x: f32, z: f32) -> f32 {
    // the way to market: a cost of 0 to 12 or so (a quarter unit a step of the byte, 255 for none)
    let cost = r.dist.get(k * r.n + c).map_or(3.0, |&d| if d == 255 { 12.0 } else { d as f32 / 4.0 });
    let reach = 1.0 - 0.6 * (cost / 10.0).clamp(0.0, 1.0);
    // clusters: a field over the land a few squares across, from almost none to half again as many
    let gather = 0.45 + 2.1 * (0.5 + 0.5 * world::vnoise(x * 0.9, z * 0.9, 731)).powf(1.3);
    0.32 * reach * gather
}

/// How many of the farmsteads its grass would have stand on open range (`world::YearLand::range`).
/// Picked by hand.
const RANGE_FARMS: f32 = 0.15;

/// A farmstead stands just inside a hedge of its field, square to it.
fn farm_spot(g: &Ground, s: Slot) -> Slot {
    let f = world::field_at(g, s.x, s.z);
    let mut out = s;
    if f.edge > 0.045 {
        let (x, z) = (s.x + f.toward.x * (f.edge - 0.04), s.z + f.toward.y * (f.edge - 0.04));
        // on the new land a field's hedge may run along a tideway or a lake's shore, and the
        // spot by it lie in the water: the farm then stays where its spot was found dry
        if g.laid.is_none() || (world::height_at(g, x, z) >= 0.05 && world::water_dist(g, x, z) >= 0.03) {
            (out.x, out.z) = (x, z);
        }
    }
    // the house's back to the hedge, its front to the yard
    out.yaw = (-f.toward.y).atan2(f.toward.x) + std::f32::consts::FRAC_PI_2;
    out
}

use crate::fields::smoothstep as fields_smooth;

fn ground(g: &Ground, x: f32, z: f32) -> Vec3 {
    Vec3::new(x, world::height_at(g, x, z), z)
}

// ------------------------------------------------------------------ how much of each house is drawn
//
// A big town has ten thousand houses, and a house drawn in full (windows let
// into the wall, a yard with its wall and its privy) is some hundreds of
// triangles. So the houses of a year are built at three levels
// (`houses::Detail`), chosen by where the camera was looking and from how
// far when the year's scenery was begun: in full within sight of a camera
// that is close, with openings, stacks and back wings within sight of one
// at the distance the game is played from, and as shells and roofs
// elsewhere. When the camera has moved or zoomed so far that what it sees is
// no longer covered, the year's scenery is built again (`stale`), off the
// main thread, as it is for a new year; nothing but the houses and their
// smoke differs by the camera, so nothing else is put on screen again
// (`rebuild_year`).

/// Where the camera was looking and from how far when a year's scenery was
/// begun, which settles how much of each house is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lod {
    /// where the camera looks, on the map
    pub focus: (f32, f32),
    /// how far it is from there
    pub dist: f32,
    /// every house at this level, wherever the camera is
    all: Option<Detail>,
}

impl Lod {
    /// A camera this close or closer has the houses it sees drawn in full.
    pub const NEAR: f32 = 4.0;
    /// One this close or closer has them drawn with their openings and stacks.
    pub const PLAY: f32 = 40.0;

    pub fn of_camera(focus: (f32, f32), dist: f32) -> Lod {
        Lod { focus, dist, all: None }
    }

    /// Every house of the island at one level.
    pub fn all(detail: Detail) -> Lod {
        Lod { focus: (0.0, 0.0), dist: 0.0, all: Some(detail) }
    }

    /// The level the houses in the middle of the view are drawn at from a distance.
    fn band(dist: f32) -> Detail {
        if dist <= Lod::NEAR {
            Detail::Near
        } else if dist <= Lod::PLAY {
            Detail::Play
        } else {
            Detail::Far
        }
    }

    /// How far from the middle of the view the houses must be at the level
    /// its distance asks for, and how far out they are built at it, which
    /// leaves room to pan and to draw back before they must be built again.
    /// (At the game's tilt the ground at the top corners of the picture is
    /// a third as far again from the middle as the camera is. What stands
    /// out there is further from the camera, so smaller, and the lens
    /// softens it: the level below serves.)
    fn sight(dist: f32) -> f32 {
        dist + 0.25
    }

    fn reach(dist: f32) -> f32 {
        1.6 * dist + 1.2
    }

    /// The level a house at a point of the map is drawn at.
    pub fn at(&self, x: f32, z: f32) -> Detail {
        if let Some(detail) = self.all {
            return detail;
        }
        let band = Lod::band(self.dist);
        let away = (x - self.focus.0).hypot(z - self.focus.1);
        if band == Detail::Far || away <= Lod::reach(self.dist) {
            band
        } else if band == Detail::Near && away <= Lod::reach(Lod::NEAR * 2.0) {
            // beyond what a close camera sees, the middle distance: the haze and the lens soften it
            Detail::Play
        } else {
            Detail::Far
        }
    }

    /// Whether scenery built for this camera will not do for the camera as
    /// it is `now`: some house it sees is drawn with less than it should
    /// be, or it has drawn far enough back that all are drawn with more.
    pub fn stale(&self, now: &Lod) -> bool {
        if self.all.is_some() || now.all.is_some() {
            return self.all != now.all;
        }
        let want = Lod::band(now.dist);
        let sight = Lod::sight(now.dist);
        let short = (0..8).any(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            self.at(now.focus.0 + a.cos() * sight, now.focus.1 + a.sin() * sight) < want
        });
        short || self.at(now.focus.0, now.focus.1) < want || (Lod::band(self.dist) > want && now.dist > self.dist * 1.3)
    }
}

// ------------------------------------------------------------------ the year's meshes

pub struct YearMeshes {
    /// the trees and bushes, the broadleaves in the groups that come into
    /// leaf and shed together (each group is three meshes: what is green all
    /// year, the leaves, and the bare limbs shown when the leaves are down)
    pub trees: [Greenery; LEAF_GROUPS],
    pub houses: Builder,
    pub works: Builder,
    pub smoke: Builder,
    /// what lies flat on the ground: farm lanes, and the yards of the works
    pub lanes: Builder,
    /// for a game's animals on a planet's land (`build_year_wild`), where its trees stand and its
    /// wild land (wildlife.rs)
    pub wild: Option<(Thicket, WildLand)>,
    /// and its sheep and cattle, on its pastures (flocks.rs)
    pub flocks: Option<crate::flocks::Flocks>,
    /// and there, how far each spot of the year's wild land is the woods' floor and how far the
    /// open ground, over their means, on the kinds of ground's grid (sites.rs `SiteGrid::floors`,
    /// `lay_floors`): the woods' floor and its flowers under the trees, the open ground and its
    /// flowers in the glades and the heaths, and the pastures' grass, which is grazed and has none
    /// (terrain.wesl `conditions_ground`)
    pub floors: Option<Vec<[f32; 2]>>,
    /// and each of the catalogue's plants drawn there, by its place among the field's, as it is
    /// drawn (`Clickable`), for a click to say what it is (what_here.rs)
    pub stood: Option<Vec<(u32, Stood)>>,
}

/// A game's year's plants of the catalogue's as they are drawn (`wild`), for a click to say what
/// each is (what_here.rs): where each stands, how tall it stands and how far round it it reaches
/// in each band of its height, at its size (`showcase::wilds::shape`, each plant's worked out the
/// first time it is drawn, `shapes`), which it is and the tree it stands under, and the year its
/// leaves go by (`Goes`: of the land's years, `conditions::LeafYears::years`), each by its place
/// among the field's (`Shape::stood`). A game's trees are drawn without their flowers (year.rs
/// `MESHES`), so it keeps no spot's cold for them.
#[derive(Default)]
struct Clickable {
    shapes: Vec<Option<crate::showcase::wilds::Shape>>,
    stood: Vec<(u32, Stood)>,
}

impl Clickable {
    #[allow(clippy::too_many_arguments)]
    fn add(&mut self, place: usize, at: Vec3, which: usize, one: &isostate_gen::flora::Plant, over: Option<usize>, leaf: LeafYear, lk: &Look) {
        if self.shapes.len() <= which {
            self.shapes.resize(which + 1, None);
        }
        let shape = *self.shapes[which].get_or_insert_with(|| crate::showcase::wilds::shape(one.form, lk));
        // (green the year round where it keeps its leaves, or is not of those that shed them)
        let year = match leaf {
            _ if !one.form.sheds() => Goes::Kept,
            LeafYear::Always => Goes::Kept,
            LeafYear::Group(k) => Goes::Own(k as u16),
            LeafYear::Never => Goes::Bare,
        };
        self.stood.push((place as u32, shape.stood(at, one.size, which, over, None, year)));
    }
}

pub fn build_year(r: &Replay, g: &Ground, slots: &Slots, cen: &[(f32, f32)], k: usize, lk: &Look, lod: &Lod) -> YearMeshes {
    build_year_on(r, g, slots, cen, k, lk, lod, &world::year_land(r, g, k))
}

/// (task C, the land) The year's scenery on a year's land already worked out
/// (`world::year_land`), so that one reckoning of it serves the ground's
/// textures and the scenery.
#[allow(clippy::too_many_arguments)]
pub fn build_year_on(r: &Replay, g: &Ground, slots: &Slots, cen: &[(f32, f32)], k: usize, lk: &Look, lod: &Lod, land: &world::YearLand) -> YearMeshes {
    world::timed("year scatter", || build_year_inner(r, g, slots, cen, k, lk, lod, land, false, false))
}

/// The same year built again for the camera alone (year.rs), of which only the houses, the works
/// and their smoke go on screen: no trees or hedges are grown for it, whose meshes are let go of,
/// and the towns' layout is the one the year was built on before (`towns::KeptLayout`).
#[allow(clippy::too_many_arguments)]
pub fn build_year_again(r: &Replay, g: &Ground, slots: &Slots, cen: &[(f32, f32)], k: usize, lk: &Look, lod: &Lod, land: &world::YearLand) -> YearMeshes {
    world::timed("year scatter", || build_year_inner(r, g, slots, cen, k, lk, lod, land, false, true))
}

/// `build_year_on`, and on a planet's land where its trees stand and its wild land, for its animals
/// (`YearMeshes::wild`), and its woods' floor (`YearMeshes::floors`): a whole year's, not the
/// houses' built again for the camera (year.rs).
#[allow(clippy::too_many_arguments)]
pub fn build_year_wild(r: &Replay, g: &Ground, slots: &Slots, cen: &[(f32, f32)], k: usize, lk: &Look, lod: &Lod, land: &world::YearLand) -> YearMeshes {
    world::timed("year scatter", || build_year_inner(r, g, slots, cen, k, lk, lod, land, true, false))
}

#[allow(clippy::too_many_arguments)]
fn build_year_inner(r: &Replay, g: &Ground, slots: &Slots, cen: &[(f32, f32)], k: usize, lk: &Look, lod: &Lod, land: &world::YearLand, whole: bool, camera: bool) -> YearMeshes {
    let mut laps = world::Laps::new("the works");
    let mut trees: [Greenery; LEAF_GROUPS] = Default::default();
    let mut houses = Builder::default();
    let mut works_b = Builder::default();
    let mut smoke = Builder::default();

    // the generators ask this for the ground under the parts of a thing that stand apart
    let height = |x: f32, z: f32| world::height_at(g, x, z);

    // the works of the year, each in its own yard; houses, trees and farms keep clear of the yards
    let mut lanes = Builder::default();
    let mut plots: std::collections::HashMap<usize, Vec<(f32, f32, f32, f32)>> = Default::default();
    // ISOSTATE_WORKS=old draws every works the way it was drawn before the planner (one fixed
    // arrangement for its kind in the middle of its plot), to set the two side by side and to
    // time one against the other on the same machine in the same minute
    let old = std::env::var("ISOSTATE_WORKS").map_or(false, |v| v == "old");
    let begun = std::time::Instant::now();
    // (office works drawn as buildings of the forms, for ISOSTATE_TIMING)
    let mut offices = 0usize;
    // the year's roads, which an office building turns to face (`towns::lots::facing`)
    // (every road between road squares, as the works' ground keeps clear of them: see `ways`)
    let road_lines = towns::lots::road_lines(r, cen, k);
    // what each works' plan is made from this year, and the plans themselves. Where many are
    // not made yet (a game just opened, a replay opened on a late year or moved a long way)
    // they are made on every core; most years want a handful
    let sites: Vec<Option<FirmSite>> = if old {
        Vec::new()
    } else {
        use rayon::prelude::*;
        let facts: Vec<Option<Facts>> = (0..r.header.firms.len()).into_par_iter().map(|f| firm_facts(r, slots, f, k)).collect();
        let wanting = {
            let plans = slots.plans.lock().unwrap();
            facts.iter().enumerate().filter(|(f, facts)| facts.as_ref().map_or(false, |facts| !plans.has((*f, facts.mark)))).count()
        };
        let site_of = |(f, facts): (usize, &Option<Facts>)| facts.as_ref().map(|facts| planned(r, slots, f, k, lk, facts));
        let sites: Vec<Option<FirmSite>> = if wanting >= 24 { facts.par_iter().enumerate().map(site_of).collect() } else { facts.iter().enumerate().map(site_of).collect() };
        slots.plans.lock().unwrap().built_a_year(sites.iter().flatten().count());
        sites
    };
    for (f, firm) in r.header.firms.iter().enumerate() {
        if old {
            let Some(w) = firm_works(r, slots, f, k) else { continue };
            let p = slots.firm_pos[f];
            let (fw, fd) = works::footprint(w.kind, w.size);
            let (sin, cos) = p.2.sin_cos();
            let (hx, hz) = ((fw * cos.abs() + fd * sin.abs()) * 0.5 + 0.02, (fw * sin.abs() + fd * cos.abs()) * 0.5 + 0.02);
            plots.entry(firm.cell).or_default().push((p.0, p.1, hx, hz));
            let w = works::Works { detail: lod.at(p.0, p.1), ..w };
            works::works(&mut works_b, &mut smoke, &mut lanes, &Site::on(ground(g, p.0, p.1), p.2, &height), &w, lk);
            continue;
        }
        let Some(fs) = &sites[f] else { continue };
        let p = slots.firm_pos[f];
        // the box round the ground it has taken in so far as it lies on the map, and a little
        // room (the rest of its plot is kept for it, and is field or wood until it is wanted)
        let (x0, x1, z0, z1) = if replay::is_university(r, f) { fs.plan.plot.bounds() } else { fs.plan.enclosed.bounds() };
        let (fw, fd, mx, mz) = (x1 - x0, z1 - z0, (x0 + x1) * 0.5, (z0 + z1) * 0.5);
        let (sin, cos) = p.2.sin_cos();
        let (hx, hz) = ((fw * cos.abs() + fd * sin.abs()) * 0.5 + 0.02, (fw * sin.abs() + fd * cos.abs()) * 0.5 + 0.02);
        plots.entry(firm.cell).or_default().push((p.0 + mx * cos + mz * sin, p.1 - mx * sin + mz * cos, hx, hz));
        // and the track that leads its siding out to the line, length by length, in whichever
        // cells it lies: no house or tree stands on it
        for s in fs.plan.spur.windows(2) {
            let on_map = |q: (f32, f32)| (p.0 + q.0 * cos + q.1 * sin, p.1 - q.0 * sin + q.1 * cos);
            let (a, b) = (on_map(s[0]), on_map(s[1]));
            let lot = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, (a.0 - b.0).abs() * 0.5 + 0.012, (a.1 - b.1).abs() * 0.5 + 0.012);
            let cell_at = |x: f32, z: f32| (z.floor().max(0.0) as usize).min(r.h - 1) * r.w + (x.floor().max(0.0) as usize).min(r.w - 1);
            let (c0, c1) = (cell_at(lot.0 - lot.2, lot.1 - lot.3), cell_at(lot.0 + lot.2, lot.1 + lot.3));
            plots.entry(c0).or_default().push(lot);
            if c1 != c0 {
                plots.entry(c1).or_default().push(lot);
            }
        }
        // a university is a campus of quads about a street (`town::campus`), on all its plot
        if replay::is_university(r, f) {
            campus(r, slots, f, k, lod, lk, &mut works_b, &height);
            continue;
        }
        // an office works after 1900 stands in a building of the forms, by its hands, its year
        // and its square's land value (`towns::lots::office`); every other works as the planner lays it
        if let Some(b) = towns::lots::office(r, f, k) {
            // its front to the street it stands on, not to the planner's grid
            let yaw = towns::lots::facing(bevy::math::Vec2::new(p.0, p.1), p.2, &road_lines);
            towns::lots::draw_office(g, (p.0, p.1, yaw), &b, f, lod, lk, &mut works_b, &mut smoke);
            towns::lots::note_tall(bevy::math::Vec2::new(p.0, p.1), yaw, b.storeys, firm.cell as u32);
            offices += 1;
            continue;
        }
        // (its yard level, at the height of the highest land under its plot)
        let site_ = Site::on(Vec3::new(p.0, slots.firm_level[f], p.1), p.2, &height);
        // as much of it as the camera can see, as for a house
        let now = site::Now { detail: lod.at(p.0, p.1), ..fs.now };
        site::site(&mut works_b, &mut smoke, &mut lanes, &site_, &fs.plan, &now, lk);
    }
    if std::env::var_os("ISOSTATE_TIMING").is_some() || std::env::var_os("ISOSTATE_BENCH").is_some() {
        eprintln!("timing year works: {:.1} ms for {} vertices of works and {} of their ground; {} plans are kept; {offices} offices in buildings of the forms", begun.elapsed().as_secs_f64() * 1000.0, works_b.pos.len(), lanes.pos.len(), slots.plans.lock().unwrap().len());
        if !old {
            eprintln!("{}", plans_said(r, slots, k, &sites));
        }
    }
    // the railway's banks, viaducts, portals and bridges and what stands by it, and a
    // bridge wherever a road crosses a river
    laps.at("the railway, the bridges");
    let rail_year = crate::rails::year(r, g, cen, k);
    works_b.append(crate::rails::structures(&rail_year, g, lk));
    crate::rails::standing(&rail_year, lod, lk, &mut works_b, &mut smoke);
    // (both found in network.rs, where a cart on the road reads them too)
    let canal_lines = crate::network::canal_lines(r, cen, k);
    let canals = RoadIndex::of_lines(r.w, r.h, canal_lines.iter().map(|(line, _)| line.as_slice()));
    let open_canals = crate::network::OpenCanals::of(&canal_lines, r.w, r.h);
    // (for ISOSTATE_TIMING: the links, and the clock in each part of their crossings)
    let mut parts = [std::time::Duration::ZERO; 6];
    let mut lap = |i: usize, t: &mut std::time::Instant| {
        let now = std::time::Instant::now();
        parts[i] += now - *t;
        *t = now;
    };
    let links = crate::network::drawn_links(r, &g.worn, k);
    for &(c, m, lv) in &links {
        let mut t = std::time::Instant::now();
        // crossings (the core's docs/rules/crossings.md): a bridge only where the run built one, else a
        // ford or a ferry, on the road's course where it crosses the water (`network::course`)
        let crossed = r.crossed(c, m, k);
        let way = crate::network::course(r, g, cen, c, m, k);
        lap(0, &mut t);
        crate::network::ferry_landings(&mut works_b, lk, g, &way, lv == 3);
        lap(1, &mut t);
        for bridge in crate::network::bridges_of(&way, lv == 3, crossed, |at| lod.at(at.x, at.y)) {
            road_bridge(&mut works_b, &bridge, &height, lk);
        }
        lap(2, &mut t);
        // a bridge wherever the road crosses an open canal, and a footbridge where a path does: the
        // run bills none of these (the river's above are the parish's own, paid for and kept)
        let over = if lv == crate::network::PATH { isostate_gen::bridge::foot_bridge } else { road_bridge };
        for bridge in crate::network::canal_bridges(g, &way, &open_canals, lv == 3, |at| lod.at(at.x, at.y)) {
            over(&mut works_b, &bridge, &height, lk);
        }
        lap(3, &mut t);
        for ford in crate::network::fords_of(&way, lv == 3, crossed) {
            isostate_gen::bridge::road_ford(&mut works_b, &ford, lk);
        }
        lap(4, &mut t);
        causeway(&mut works_b, lk, g, &way, lv == 3, lod);
        lap(5, &mut t);
    }
    if std::env::var_os("ISOSTATE_TIMING").is_some() {
        let ms = |i: usize| parts[i].as_secs_f64() * 1e3;
        eprintln!(
            "timing year crossings: {} links, {} canal lines of {} lengths; ms: the ways {:.0}, ferries {:.0}, bridges {:.0}, canal bridges {:.0}, fords {:.0}, causeways {:.0}",
            links.len(),
            canal_lines.len(),
            canal_lines.iter().map(|l| l.0.len().saturating_sub(1)).sum::<usize>(),
            ms(0), ms(1), ms(2), ms(3), ms(4), ms(5)
        );
    }
    laps.at("the landmarks");
    let parishes = towns::landmarks(r, g, cen, k, lk, lod, &mut houses, &mut plots);
    // near a works or a market place, in a churchyard, or on the railway or its banks
    let near_plot = |x: f32, z: f32| -> bool {
        let c = (z.floor() as usize).min(r.h - 1) * r.w + (x.floor() as usize).min(r.w - 1);
        plots.get(&c).map(|v| v.iter().any(|&(px, pz, hx, hz)| (px - x).abs() < hx && (pz - z).abs() < hz)).unwrap_or(false)
            || parishes.iter().any(|p| p.holds(bevy::math::Vec2::new(x, z), 0.03))
            || rail_year.near(x, z, 0.016)
            || canals.nearest(x, z, CANAL_CLEAR).is_some()
    };
    // the town houses are placed afresh each year, so they also keep out of the rivers
    let near_plot_or_water = |x: f32, z: f32| -> bool { near_plot(x, z) || world::water_dist(g, x, z) < 0.03 };

    // Woods with a shape of their own. A wood is thick and tall in its depths
    // and thinner and lower toward its edge (`YearLand::wooded`), with glades
    // and rides the trees keep out of (`world::glade`, which the ground paints
    // too); the country next to a wood carries clumps and lone trees that thin
    // out away from it; and the ground just outside a wood or a heath is scrub.
    // Trees stand in stands, taller in one and lower in the next, and the
    // conifers gather on high and poor ground, the broadleaves on the low.
    // ISOSTATE_TREES=1 counts them, and their vertices, by kind (`TreeCensus`).
    // On a planet's land each is one of the catalogue's that grow on its ground at its place
    // (woods.rs), its leaves by its place's year.
    laps.at("the trees");
    let mut tally = TreeCensus::new(std::env::var_os("ISOSTATE_TREES").is_some());
    let mut woods = crate::woods::Woods::of(&g.conditions, crate::living::Catalogue::standard(), lk);
    // and where each stands and how far round its lower parts reach, for the animals
    let mut thicket = (whole && woods.is_some()).then(|| Thicket::over(Vec2::ZERO, Vec2::new(r.w as f32, r.h as f32)));
    // and each of the catalogue's plants as it is drawn, for a click to say what it is
    let mut clickable = (whole && woods.is_some()).then(Clickable::default);
    // and how far each slot is the woods' floor and how far the open ground, by what stands on it,
    // where a plant of the catalogue's does (`woods::Woods::floor_at`; `YearMeshes::floors`)
    let mut laid: Vec<Option<[f32; 2]>> = if whole && woods.is_some() { vec![None; slots.trees.len()] } else { Vec::new() };
    // where the year's trees stand, in the order they were drawn, for the thicket (below)
    let mut stands: Option<Vec<(Vec2, f32)>> = thicket.as_ref().map(|_| Vec::new());
    // The trees' slots are worked out in pieces side by side, each piece of so many slots in
    // the slots' own order with its own copy of the woods' knowledge, and the pieces joined in
    // that order: the same trees, corners and clicks as one after another, on any number of
    // threads (docs/DEVLOG.md, 21 December 2026)
    let (counting, clicking, laying) = (tally.on, clickable.is_some(), !laid.is_empty());
    let pieces: Vec<Grown> = {
        use rayon::prelude::*;
        let base = &woods;
        // (none for the camera alone: `build_year_again`)
        (0..if camera { 0 } else { slots.trees.len().div_ceil(tree_piece()) })
            .into_par_iter()
            .map(|piece| {
                let a = piece * tree_piece();
                let n = tree_piece().min(slots.trees.len() - a);
                let mut woods = base.clone();
                let mut thicket: Option<Vec<(Vec2, f32)>> = stands.as_ref().map(|_| Vec::new());
                let mut clickable = clicking.then(Clickable::default);
                let mut tally = TreeCensus::new(counting);
                let mut trees: [Greenery; LEAF_GROUPS] = Default::default();
                let mut laid: Vec<Option<[f32; 2]>> = if laying { vec![None; n] } else { Vec::new() };
    for (i, s) in slots.trees[a..a + n].iter().enumerate() {
        let (cls, margin) = land.at(s.place);
        if cls == world::URBAN && land.town.park.get(s.place.parcel as usize).is_some_and(|&m| m != 0) {
            // a filled square's park: trees in clumps and along its walks, none in its pond
            let (parcel, sub) = world::close_at(g, s.x, s.z);
            let clump = fields_smooth(0.5, 0.75, 0.5 + 0.5 * world::vnoise(s.x * 9.0, s.z * 9.0, 459));
            if land.town.park_at(parcel, sub) && s.u < 0.15 + 0.45 * clump && !near_plot(s.x, s.z) && world::water_dist(g, s.x, s.z) > 0.02 {
                let (p, size) = (ground(g, s.x, s.z), 0.38 + 0.14 * s.v);
                wild(&mut woods, &mut thicket, &mut clickable, g, s, p, Wild::Tree(size), TreeKind::Field, &mut tally, &mut trees, lk, |t| tree(t, &Site::level(p, 0.0), &Tree { species: Species::Broadleaf, size, tint: s.u, turn: s.yaw }, lk));
            }
            continue;
        }
        if !(world::FARM..=world::HEATH).contains(&cls) {
            continue;
        }
        // no tree or bush where the marsh is painted, its reeds and pools (terrain.wesl)
        if world::marsh_at(g, s.x, s.z) > 0.5 {
            continue;
        }
        // the tree line: fewer and lower trees and bushes up to the summer snow, none on it
        let p = ground(g, s.x, s.z);
        let bare = world::above_tree_line(s.x, s.z, p.y);
        if (s.v * 13.37).fract() < bare {
            continue;
        }
        let wooded = land.wooded(s.place);
        // 0 far from any wood, 1 at a wood's edge
        let by_wood = (wooded * 2.0).min(1.0);
        // a second and a third number of the slot's own
        let (u2, u3) = ((s.v * 7.13).fract(), (s.u * 11.7).fract());
        let clump = fields_smooth(0.6, 0.78, 0.5 + 0.5 * world::vnoise(s.x * 5.1, s.z * 5.1, 451));
        let stand = 0.5 + 0.5 * world::vnoise(s.x * 2.9 + 3.1, s.z * 2.9 + 8.7, 457);
        // a bush: the island's gorse or broom, or on a planet's land a low plant of the place's
        let mut bush_at = |kind: TreeKind, tally: &mut TreeCensus, trees: &mut [Greenery; LEAF_GROUPS]| wild(&mut woods, &mut thicket, &mut clickable, g, s, p, Wild::Bush, kind, tally, trees, lk, |t| bush(t, &Site::level(p, 0.0), s.v, s.yaw, lk));
        let (grow, scale) = match cls {
            _ if margin => {
                // scrub just outside a wood or a heath: bushes, and a low tree here and there
                if u2 < 0.3 && !near_plot(s.x, s.z) {
                    lay(&mut laid, i, bush_at(TreeKind::ScrubBush, &mut tally, &mut trees));
                }
                (s.u < 0.1, 0.5 + 0.25 * s.v)
            }
            world::WOOD => {
                let deep = (wooded * 2.0 - 1.0).clamp(0.0, 1.0);
                let open = world::glade(s.x, s.z, deep);
                ((1.0 - s.u) < (0.7 + 0.26 * deep) * (1.0 - open), (0.62 + 0.3 * deep) * (0.78 + 0.44 * stand) + 0.3 * s.v)
            }
            // the odd tree out in a field, and clumps and lone trees near a wood;
            // most of a field's trees stand in its hedges
            world::FARM | world::PASTURE => (s.u < 0.012 + by_wood * (0.03 + 0.5 * clump), 0.7 + 0.2 * stand + 0.25 * s.v),
            world::HEATH => {
                // gorse and broom: low bushes, and the odd tree, more of them by a wood
                if u2 < 0.16 && !near_plot(s.x, s.z) {
                    lay(&mut laid, i, bush_at(TreeKind::HeathBush, &mut tally, &mut trees));
                }
                (s.u < 0.025 + by_wood * (0.03 + 0.3 * clump), 0.55 + 0.15 * stand + 0.25 * s.v)
            }
            _ => (false, 1.0),
        };
        if !grow || near_plot(s.x, s.z) {
            continue;
        }
        let scale = scale * (1.0 - 0.45 * bare);
        // conifers in stands, on high ground and on the poor tops
        let high = fields_smooth(0.34, 0.8, crate::newland::ruled(p.y) + 0.12 * world::vnoise(s.x * 0.9, s.z * 0.9, 453));
        let poor = fields_smooth(0.55, 0.95, g.land.moor[s.place.parcel as usize]);
        let share = (0.05 + 0.75 * high + 0.2 * poor).min(0.92);
        let conifer = 0.65 * (0.5 + 0.5 * world::vnoise(s.x * 2.3 + 6.1, s.z * 2.3 + 1.9, 455)) + 0.35 * u3 < 0.2 + 0.6 * share;
        let species = if conifer { Species::Conifer } else { Species::Broadleaf };
        let kind = match cls {
            _ if margin => TreeKind::Scrub,
            world::WOOD if conifer => TreeKind::WoodConifer,
            world::WOOD => TreeKind::Wood,
            world::HEATH => TreeKind::Heath,
            _ if s.u < 0.012 => TreeKind::Field,
            _ => TreeKind::ByWood,
        };
        let drew = wild(&mut woods, &mut thicket, &mut clickable, g, s, p, Wild::Tree(scale), kind, &mut tally, &mut trees, lk, |t| tree(t, &Site::level(p, 0.0), &Tree { species, size: scale, tint: s.u, turn: s.yaw }, lk));
        lay(&mut laid, i, drew);
    }
                Grown { trees, tally, stands: thicket, clickable, laid }
            })
            .collect()
    };
    for (piece, grown) in pieces.into_iter().enumerate() {
        for (all, own) in trees.iter_mut().zip(grown.trees) {
            for (to, from) in all.parts_mut().into_iter().zip([own.evergreen, own.leaves, own.bare, own.blossom]) {
                to.append(from);
            }
        }
        tally.join(grown.tally);
        if let (Some(all), Some(own)) = (stands.as_mut(), grown.stands) {
            all.extend(own);
        }
        if let (Some(all), Some(own)) = (clickable.as_mut(), grown.clickable) {
            all.stood.extend(own.stood);
        }
        if !grown.laid.is_empty() {
            let a = piece * tree_piece();
            laid[a..a + grown.laid.len()].copy_from_slice(&grown.laid);
        }
    }
    // the woods' floor and the open ground over the year's wild land, whose ground is worked out
    // from its conditions (its woods, its heaths and its pastures: terrain.wesl), each slot as what
    // stands on it makes it, or as a gap
    laps.at("the woods' floor");
    let floors = woods.as_mut().filter(|_| !laid.is_empty()).map(|w| {
        let at: Vec<(Vec2, [f32; 2])> = slots
            .trees
            .iter()
            .zip(&laid)
            .filter(|(s, _)| matches!(land.at(s.place).0, world::WOOD | world::HEATH | world::PASTURE))
            .filter_map(|(s, l)| Some((Vec2::new(s.x, s.z), l.or_else(|| w.gap_at(g, (s.x, s.z), place_coins(s)))?)))
            .collect();
        world::timed("year woods' floor", || crate::sites::lay_floors(&at, g.sites.w, g.sites.h, FLOOR_REACH))
    });

    // (task A) the towns are handed the year's land, which says what town ground is built up
    laps.at("the towns");
    let census = towns::houses(r, g, slots, cen, k, lk, &parishes, &near_plot_or_water, &land, camera, &mut towns::Into { houses: &mut houses, smoke: &mut smoke, trees: &mut trees, lod });
    if let Some(c) = census.filter(|_| std::env::var_os("ISOSTATE_TOWNS").is_some()) {
        eprintln!(
            "towns {}: {} cells of town ground, {:.0} residents, {} houses wanted and {} drawn ({:.1} people to a house): {} cottages, {} townhouses, {} in terraces, {} villas; {} of one storey, {} of two, {} of three or more ({} of those with no neighbour on one side); {} houses short on cells with open ground left and {} on cells built up whole; {} filled squares with {} closes of park and {} built over by themselves; {} squares laid out as estates with streets of their own, {} plots and blocks on them, {} closes on them built over by themselves",
            r.y0 + k as i32, c.cells, c.residents, c.wanted, c.drawn, c.residents / c.drawn.max(1) as f32, c.cottages, c.townhouses, c.terraced, c.villas, c.storeys[0], c.storeys[1], c.storeys[2], c.tall_alone, c.short, c.short_full, c.filled, c.park, c.infill, c.estates, c.estate_lots, c.infill_estates
        );
    }

    // hedgerow trees, once the fields are enclosed, and never in a road
    let year = r.y0 + k as i32;
    laps.at("the hedgerows");
    // (clear of every way the carts wore, drawn or not: those stand for twenty years, where a
    // link's load crosses a bound any year, and no tree or farm may come and go with it)
    let roads = RoadIndex::new(r, g, cen, k, &crate::network::worn_links(r, &g.worn, k));
    // (a farm's lane runs to a road that is drawn)
    let drawn = RoadIndex::new(r, g, cen, k, &crate::network::drawn_links(r, &g.worn, k));
    for (s, &open) in slots.hedge.iter().zip(&slots.hedge_open).take(if camera { 0 } else { usize::MAX }) {
        if year < open {
            continue;
        }
        let (cls, _) = land.at(s.place);
        // (nor on open range: nobody has fenced it, `YearLand::range`)
        let range = land.range.get(s.place.parcel as usize).is_some_and(|&x| x);
        if range || !(cls == world::FARM || cls == world::PASTURE) || near_plot(s.x, s.z) || roads.nearest(s.x, s.z, 0.03).is_some() {
            continue;
        }
        // the hedges are fuller of trees near a wood than out on the open plain
        if (s.v * 5.77).fract() > 0.6 + 0.8 * land.wooded(s.place) {
            continue;
        }
        let p = ground(g, s.x, s.z);
        if (s.u * 13.37).fract() < world::above_tree_line(s.x, s.z, p.y) {
            continue;
        }
        let size = 0.55 + 0.3 * s.v;
        wild(&mut woods, &mut stands, &mut clickable, g, s, p, Wild::Tree(size), TreeKind::Hedgerow, &mut tally, &mut trees, lk, |t| hedge_tree(t, &Site::level(p, 0.0), size, s.u * 7.3, s.yaw, lk));
    }

    // farmsteads among the fields, each with a lane to the nearest road (and for ISOSTATE_TIMING,
    // how many stand, how many have a lane, and how many more would at 0.8 of a square)
    laps.at("the farms");
    let mut farms = (0usize, 0usize, 0usize);
    for (s, &open) in slots.farms.iter().zip(&slots.farm_open) {
        let c = s.wcell as usize;
        // the farm is of the land it stands on
        let (main, _) = land.at(s.place);
        // (a lonely holding now and then on open range, `YearLand::range`)
        let lonely = if land.range.get(s.place.parcel as usize).is_some_and(|&x| x) { RANGE_FARMS } else { 1.0 };
        if year < open || !(main == world::FARM || main == world::PASTURE) || s.u > lonely * farm_share(r, k, c, s.x, s.z) || near_plot(s.x, s.z) {
            continue;
        }
        if roads.nearest(s.x, s.z, 0.075).is_some() {
            continue;
        }
        // nobody farms from a house above the tree line: the mountain's grass is grazed from below
        let p = ground(g, s.x, s.z);
        if world::above_tree_line(s.x, s.z, p.y) > 0.0 {
            continue;
        }
        // nor from one in a marsh, wherever the field it would farm runs into one
        if world::marsh_at(g, s.x, s.z) > 0.0 {
            continue;
        }
        // stone and slate in the hills
        let upland = r.terrain[c] >= 2;
        let site = Site::on(p, s.yaw, &height);
        in_year(&mut trees, year_at(g, s.x, s.z, s.v), |t| farmstead(&mut houses, &mut smoke, t, &site, &Farmstead { arable: main == world::FARM, upland, detail: lod.at(s.x, s.z), seed: Seed::new(s.u, s.v) }, lk));
        let q = bevy::math::Quat::from_rotation_y(s.yaw);
        let gate = Vec3::new(s.x, 0.0, s.z) + q * Vec3::new(0.0, 0.0, -0.05);
        // (its yard kept clear of the flocks, as the trees are)
        if let Some(stands) = stands.as_mut() {
            stands.push((Vec2::new(s.x, s.z), crate::flocks::FARMSTEAD));
        }
        farms.0 += 1;
        if let Some(to) = drawn.nearest(gate.x, gate.z, 0.55) {
            lane(&mut lanes, lk, g, (gate.x, gate.z), to, s.v);
            farms.1 += 1;
        } else if drawn.nearest(gate.x, gate.z, 0.8).is_some() {
            farms.2 += 1;
        }
    }
    if std::env::var_os("ISOSTATE_TIMING").is_some() {
        eprintln!("timing year farms {year}: {} farmsteads, {} with a lane to a road within 0.55 of a square, {} more with one within 0.8", farms.0, farms.1, farms.2);
    }

    let pit_kind = |cls: u8| match cls {
        world::COALMINE => Some(PitKind::Coal),
        world::IRONMINE => Some(PitKind::Ironstone),
        world::QUARRY => Some(PitKind::Stone),
        world::CLAYPIT => Some(PitKind::Clay),
        _ => None,
    };
    // Where the run keeps its quarries, pits and mines as workings (a pit head on
    // one cell, with its hands; the core's docs/rules/mines.md), each working at
    // work gets one pit, where its working and the ground put it the year it
    // opened (`pits.rs`), a stand-in until the pit heads and spoil heaps are
    // drawn to their size; one a works' yard covers this year is not drawn.
    // Otherwise the pits are read off the land mix, a pit on every spot the mix
    // paints as diggings.
    laps.at("the pits");
    let year_workings = r.workings.get(k).filter(|w| !w.is_empty());
    if year_workings.is_some() {
        for p in pits::standing(r, slots, k) {
            let Some(kind) = pit_kind(p.class) else { continue };
            if near_plot(p.at.x, p.at.z) {
                continue;
            }
            pit(&mut works_b, &Site::level(ground(g, p.at.x, p.at.z), p.at.yaw), &Pit { kind, v: p.at.v, detail: lod.at(p.at.x, p.at.z) }, lk);
        }
    } else {
        for s in &slots.mines {
            let c = s.wcell as usize;
            let cls = world::pick_class(r, k, c, s.sub);
            let Some(kind) = pit_kind(cls) else { continue };
            if s.u > 0.7 || near_plot(s.x, s.z) {
                continue;
            }
            pit(&mut works_b, &Site::level(ground(g, s.x, s.z), s.yaw), &Pit { kind, v: s.v, detail: lod.at(s.x, s.z) }, lk);
        }
    }

    laps.at("the wild land");
    tally.report(r.y0 + k as i32, &trees);
    // the thicket, from where the trees stood in the order they were drawn
    if let (Some(th), Some(stands)) = (thicket.as_mut(), stands) {
        for (at, reach) in stands {
            th.add(at, reach);
        }
    }
    // the year's sheep and cattle, in their folds on its pastures (flocks.rs)
    let flocks = thicket.as_ref().map(|t| {
        let road = |p: Vec2, reach: f32| drawn.nearest(p.x, p.y, reach).map(|(x, z)| p.distance(Vec2::new(x, z)));
        let open = |p: Vec2| !near_plot(p.x, p.y) && !rail_year.near(p.x, p.y, 0.036) && canals.nearest(p.x, p.y, 2.0 * CANAL_CLEAR).is_none();
        let flocks = world::timed("year flocks", || crate::flocks::set_down(&crate::flocks::Country { r, g, k, land, thicket: t, road: &road, open: &open }));
        if std::env::var_os("ISOSTATE_TIMING").is_some() {
            eprintln!("{}", flocks.said());
        }
        flocks
    });
    // the year's wild land, for the animals: its woods and its heaths, off the works' yards, the
    // churchyards and the railway, and away from the rivers (wildlife.rs)
    let wild = thicket.map(|t| {
        let open = |x: f32, z: f32| matches!(land.at(world::place_at(g, x, z)).0, world::WOOD | world::HEATH) && !near_plot(x, z) && world::water_dist(g, x, z) > crate::wildlife::RIVER;
        (t, world::timed("year wild land", || WildLand::of(r.w, r.h, &open)))
    });
    laps.said("year scatter");
    YearMeshes { trees, houses, works: works_b, smoke, lanes, wild, flocks, floors, stood: clickable.map(|c| c.stood) }
}

/// How many of the trees' slots a piece of them has, worked out beside the others
/// (`build_year_inner`): some 120 pieces on a region of 120 by 168 squares.
/// `ISOSTATE_TREE_PIECE` sets another, to show that the trees are the same in any pieces
/// (`ISOSTATE_MESH_SUMS`: 100000000 makes them one piece, one after another as before).
fn tree_piece() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("ISOSTATE_TREE_PIECE").ok().and_then(|v| v.parse().ok()).filter(|&n| n > 0).unwrap_or(8192))
}

/// A piece of the year's trees: their meshes, their count, where they stand, their clicks and
/// the woods' floor under them, by slot from the piece's first.
struct Grown {
    trees: [Greenery; LEAF_GROUPS],
    tally: TreeCensus,
    stands: Option<Vec<(Vec2, f32)>>,
    clickable: Option<Clickable>,
    laid: Vec<Option<[f32; 2]>>,
}

/// How many slots for trees a cell has along each side (`Slots::trees`).
const TREE_SLOTS: usize = 7;

/// How far from a spot of a game's wild land the slot nearest it is looked for, for its woods'
/// floor (`YearMeshes::floors`), in cells: half as far again as from one slot to the next, as on
/// the showcase's real places (showcase/wilds.rs `FLOOR_REACH`).
const FLOOR_REACH: f32 = 1.5 / TREE_SLOTS as f32;

/// What a slot of the trees' says of the woods' floor, kept where a plant of the catalogue's was
/// drawn on it (`wild`): a tree's over the bush under it.
fn lay(laid: &mut [Option<[f32; 2]>], i: usize, drew: Option<[f32; 2]>) {
    if let (Some(d), Some(l)) = (drew, laid.get_mut(i)) {
        *l = Some(d);
    }
}

/// The slot's own numbers for which place along a cell's ragged edge it is of (`woods::Woods::place_at`).
fn place_coins(s: &Slot) -> (f32, f32) {
    ((s.v * 3.17).fract(), (s.u * 5.31).fract())
}

/// The kinds of tree and bush the land puts out, for counting them
/// (`TreeCensus`). The trees of gardens, churchyards and farmsteads are not
/// told apart: they are what is left of the total.
#[derive(Clone, Copy)]
enum TreeKind {
    /// a broadleaf in a wood, and a conifer
    Wood,
    WoodConifer,
    /// the odd tree out in a field, and the clumps and lone trees near a wood
    Field,
    ByWood,
    /// the odd tree on the heath
    Heath,
    /// the low trees of the scrub just outside a wood or a heath, and its bushes
    Scrub,
    ScrubBush,
    /// gorse and broom on the heath
    HeathBush,
    /// on the hedges between fields
    Hedgerow,
}

const TREE_KINDS: [&str; 9] = ["wood", "wood conifer", "field", "by a wood", "heath", "scrub", "scrub bush", "heath bush", "hedgerow"];

/// What stands on a slot of the land that grows by itself (`wild`): a tree, at a size of the
/// island's (scatter's own: 1 the woods' middling tree, `woods::TYPICAL`), or a bush.
#[derive(Clone, Copy)]
enum Wild {
    Tree(f32),
    Bush,
}

/// A tree or a bush on a slot at `p`: on a planet's land one of the catalogue's plants that grows
/// on the slot's ground at its place (woods.rs), each as often as it grows there, a tree as much
/// larger or smaller than its own middle size as the island's at the slot would be, by its place's
/// year of the leaves; nothing where the place grows nothing of the kind on that ground; and the
/// island's own (`island`, by the island's years or its place's) where the catalogue has nothing
/// for the place, and on the island of old. The slot's own numbers say which place along a cell's
/// ragged edge, which plant and how large. Under a wood's tree (`TreeKind::Wood`,
/// `TreeKind::WoodConifer`) stands a plant of the woods' floor where its place grows one there
/// (`woods::Woods::under`), beside its trunk as on the showcase's real places
/// (`showcase::biomes::under_at`), by the slot's own numbers too. Where the catalogue has plants
/// for the place, how far the slot is the woods' floor and how far the open ground, by what stands
/// on it (`woods::Woods::floor_at`: nothing, where the place grows nothing of the kind there).
#[allow(clippy::too_many_arguments)]
fn wild(woods: &mut Option<crate::woods::Woods>, thicket: &mut Option<Vec<(Vec2, f32)>>, clickable: &mut Option<Clickable>, g: &Ground, s: &Slot, p: Vec3, what: Wild, kind: TreeKind, tally: &mut TreeCensus, trees: &mut [Greenery; LEAF_GROUPS], lk: &Look, island: impl FnOnce(&mut Greenery)) -> Option<[f32; 2]> {
    // (how many corners the year's trees had before it, for where it stands: below)
    let before = thicket.as_ref().map(|_| trees.each_ref().map(|t| t.parts().map(|b| b.pos.len())));
    // (more of the slot's own numbers, for what stands under a wood's tree)
    let coin = |k: u32| crate::fields::hash_at(s.x, s.z, k);
    let (grows, under, laid) = woods.as_mut().map_or((Grows::Island, None, None), |w| {
        let Some(place) = w.place_at(s.x, s.z, place_coins(s)) else { return (Grows::Island, None, None) };
        let Some((site, sea)) = w.spot(g, s.x, s.z, place) else { return (Grows::Island, None, None) };
        let grows = match what {
            Wild::Tree(_) => w.tree(|a, b| crate::woods::of_a_piece(g, a, b), place, site, sea, (s.x, s.z), (s.u * 11.7).fract()),
            Wild::Bush => w.bush(place, site, sea, (s.u * 17.3).fract()),
        };
        let under = match grows {
            Grows::Plant { plant, place } if matches!(kind, TreeKind::Wood | TreeKind::WoodConifer) => w.under(place, site, sea, plant, |u| coin((UNDER + u as i32) as u32)),
            _ => None,
        };
        let laid = match grows {
            Grows::Plant { plant, place } => Some(w.floor_at(place, site, sea, Some(plant))),
            Grows::Bare => Some(w.floor_at(place, site, sea, None)),
            Grows::Island => None,
        };
        (grows, under, laid)
    });
    match (grows, woods.as_ref()) {
        (Grows::Plant { plant: which, place }, Some(w)) => {
            let (scale, coin_size) = match what {
                Wild::Tree(scale) => (scale, (s.v * 3.7).fract()),
                Wild::Bush => (TYPICAL, s.v),
            };
            // (in its own year: `Woods::year_of`, in leaf the year round where its row keeps its
            // leaves by the slot's sixth number, else its place's trees' year by its eighth; the
            // plant under it by its seventh and ninth; each kept as it is drawn, for a click,
            // `Clickable`)
            let mut put = |at: Vec3, which: usize, one: isostate_gen::flora::Plant, keep: f32, year: f32, over: Option<usize>| {
                let leaf = w.year_of(which, keep, place, year);
                if let Some(c) = clickable.as_mut() {
                    c.add(place, at, which, &one, over, leaf, lk);
                }
                tally.add_form(kind, one.form, trees, |t| in_year(t, leaf, |t| w.draw(t, at, which, &one, lk)))
            };
            put(p, which, w.drawn(which, coin_size, scale, s.u, s.yaw), coin(6), coin(8), None);
            // the woods' second layer, beside the trunk, at its own size, turned any way round
            if let Some(u) = under {
                let at = under_at(Vec2::new(p.x, p.z), coin(1), coin(2));
                put(ground(g, at.x, at.y), u, w.drawn(u, coin(3), TYPICAL, coin(4), coin(5) * std::f32::consts::TAU), coin(7), coin(9), Some(which));
            }
        }
        (Grows::Bare, _) => {}
        // (the island's bushes are green the year round, and go with the first group's evergreens)
        _ if matches!(what, Wild::Bush) => tally.add(kind, trees, |t| island(&mut t[0])),
        _ => tally.add(kind, trees, |t| in_year(t, year_at(g, s.x, s.z, s.v), island)),
    }
    // where it stands and how far round its parts reach that are below an animal's back, from the
    // corners it was drawn with (`wilds::reach_of`), for a game's animals to keep out of
    if let (Some(th), Some(before)) = (thicket.as_mut(), before) {
        let corners = trees.iter().zip(before).flat_map(|(t, n)| t.parts().into_iter().zip(n).flat_map(|(b, n)| &b.pos[n..])).map(|&q| Vec3::from(q) - p);
        th.push((bevy::math::Vec2::new(p.x, p.z), crate::showcase::wilds::reach_of(corners)));
    }
    laid
}

/// With ISOSTATE_TREES set, the year's trees and bushes counted by kind, with
/// the vertices each kind adds (all three of a tree's buffers: its trunk, its
/// crown and its bare limbs), and on a planet's land the catalogue's by form,
/// printed as each year's scenery is built. Off, it counts nothing.
struct TreeCensus {
    on: bool,
    count: [usize; 9],
    verts: [usize; 9],
    forms: std::collections::BTreeMap<&'static str, (usize, usize)>,
}

impl TreeCensus {
    fn new(on: bool) -> TreeCensus {
        TreeCensus { on, count: [0; 9], verts: [0; 9], forms: Default::default() }
    }

    /// Put out one of the catalogue's plants as a tree or bush of a kind, and count it by its form too.
    fn add_form(&mut self, kind: TreeKind, form: isostate_gen::flora::Form, trees: &mut [Greenery; LEAF_GROUPS], put: impl FnOnce(&mut [Greenery; LEAF_GROUPS])) {
        let before = self.verts[kind as usize];
        self.add(kind, trees, put);
        if self.on {
            let f = self.forms.entry(form.name()).or_default();
            f.0 += 1;
            f.1 += self.verts[kind as usize] - before;
        }
    }

    fn total(trees: &[Greenery; LEAF_GROUPS]) -> usize {
        trees.iter().flat_map(|t| t.parts()).map(|b| b.pos.len()).sum()
    }

    /// Put out one tree or bush of a kind, and count it.
    fn add(&mut self, kind: TreeKind, trees: &mut [Greenery; LEAF_GROUPS], put: impl FnOnce(&mut [Greenery; LEAF_GROUPS])) {
        if !self.on {
            return put(trees);
        }
        let before = Self::total(trees);
        put(trees);
        self.count[kind as usize] += 1;
        self.verts[kind as usize] += Self::total(trees) - before;
    }

    /// Another piece's count, added to this one.
    fn join(&mut self, o: TreeCensus) {
        if !self.on {
            return;
        }
        for k in 0..self.count.len() {
            self.count[k] += o.count[k];
            self.verts[k] += o.verts[k];
        }
        for (form, (n, v)) in o.forms {
            let f = self.forms.entry(form).or_default();
            f.0 += n;
            f.1 += v;
        }
    }

    fn report(&self, year: i32, trees: &[Greenery; LEAF_GROUPS]) {
        if !self.on {
            return;
        }
        let all = Self::total(trees);
        let bare: usize = trees.iter().map(|t| t.bare.pos.len()).sum();
        let rest = all - self.verts.iter().sum::<usize>();
        let kinds: Vec<String> = (0..9).map(|k| format!("{} {} ({} vertices)", TREE_KINDS[k], self.count[k], self.verts[k])).collect();
        eprintln!("trees {year}: {all} vertices, {bare} of them bare limbs; {}; gardens, churchyards and farmsteads {rest} vertices", kinds.join(", "));
        if !self.forms.is_empty() {
            let mut forms: Vec<_> = self.forms.iter().collect();
            forms.sort_by_key(|f| std::cmp::Reverse(f.1 .1));
            let forms: Vec<String> = forms.iter().map(|(f, (n, v))| format!("{f} {n} ({v})")).collect();
            eprintln!("trees {year} by the catalogue's forms: {}", forms.join(", "));
        }
    }
}

/// A bridge of stone on low arches wherever a road runs over water (the drowned mouth of a
/// river, a creek, and on the new land a lake or a tideway the road cannot get round), so the road
/// does not lie on the water: `isostate_gen::bridge::water_bridge` (Lexi 117; it was a plain bank
/// of stone). Where it runs and how high is found in network.rs (`causeways`), which a cart reads
/// too; the runs of one crossing, a straight length of the road's way each, are one bridge that
/// bends where the road does (`water_crossings`).
fn causeway(b: &mut Builder, lk: &Look, g: &Ground, way: &crate::network::Way, main: bool, lod: &Lod) {
    for (path, top) in water_crossings(&crate::network::causeways(g, way)) {
        let mid = path[path.len() / 2];
        let level = top - crate::network::CAUSEWAY_TOP;
        let bridge = isostate_gen::bridge::WaterBridge { path, top, level, main, detail: lod.at(mid.x, mid.y) };
        isostate_gen::bridge::water_bridge(b, &bridge, lk);
    }
}

/// The runs of a road over water (`network::causeways`, each from where to where along one
/// straight length of its way, and its top) joined where one ends where the next begins at the
/// same height: each crossing as its line, from one end to the other, and its top.
fn water_crossings(runs: &[(bevy::math::Vec2, bevy::math::Vec2, f32)]) -> Vec<(Vec<bevy::math::Vec2>, f32)> {
    let mut out: Vec<(Vec<bevy::math::Vec2>, f32)> = Vec::new();
    for &(p, q, top) in runs {
        match out.last_mut() {
            Some((path, t)) if (*t - top).abs() < 1e-5 && path.last().is_some_and(|e| e.distance(p) < 1e-4) => path.push(q),
            _ => out.push((vec![p, q], top)),
        }
    }
    out
}

/// The year's roads, as the straight lengths of their courses
/// (`network::course`), bucketed by cell, for finding the nearest road.
struct RoadIndex {
    w: usize,
    h: usize,
    cells: std::collections::HashMap<usize, Vec<((f32, f32), (f32, f32))>>,
}

/// How far a tree, a bush or a house keeps from a canal's middle, in cells: its cut and
/// towpaths (`network::CANAL_CUT`) and a little over.
const CANAL_CLEAR: f32 = 0.024;

impl RoadIndex {
    /// The straight lengths of `lines` (the canals', `network::canal_lines`), bucketed so.
    fn of_lines<'a>(w: usize, h: usize, lines: impl Iterator<Item = &'a [bevy::math::Vec2]>) -> RoadIndex {
        let mut cells: std::collections::HashMap<usize, Vec<((f32, f32), (f32, f32))>> = Default::default();
        let cell = |p: bevy::math::Vec2| (p.y.floor().clamp(0.0, h as f32 - 1.0) as usize) * w + p.x.floor().clamp(0.0, w as f32 - 1.0) as usize;
        for line in lines {
            for s in line.windows(2) {
                let seg = ((s[0].x, s[0].y), (s[1].x, s[1].y));
                let (ca, cb) = (cell(s[0]), cell(s[1]));
                cells.entry(ca).or_default().push(seg);
                if cb != ca {
                    cells.entry(cb).or_default().push(seg);
                }
            }
        }
        RoadIndex { w, h, cells }
    }

    fn new(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, links: &[(usize, usize, u8)]) -> RoadIndex {
        let mut cells: std::collections::HashMap<usize, Vec<((f32, f32), (f32, f32))>> = Default::default();
        let cell = |p: bevy::math::Vec2| (p.y.floor().clamp(0.0, r.h as f32 - 1.0) as usize) * r.w + p.x.floor().clamp(0.0, r.w as f32 - 1.0) as usize;
        for &(c, m, _) in links {
            let way = crate::network::course(r, g, cen, c, m, k);
            for w in way.pts.windows(2) {
                let seg = ((w[0].x, w[0].y), (w[1].x, w[1].y));
                let (ca, cb) = (cell(w[0]), cell(w[1]));
                cells.entry(ca).or_default().push(seg);
                if cb != ca {
                    cells.entry(cb).or_default().push(seg);
                }
            }
        }
        RoadIndex { w: r.w, h: r.h, cells }
    }

    /// The nearest point on a road within `reach`, if any.
    fn nearest(&self, x: f32, z: f32, reach: f32) -> Option<(f32, f32)> {
        let (cx, cy) = (x.floor() as isize, z.floor() as isize);
        let mut best: Option<(f32, (f32, f32))> = None;
        for dy in -1..=1isize {
            for dx in -1..=1isize {
                let (xx, yy) = (cx + dx, cy + dy);
                if xx < 0 || yy < 0 || xx as usize >= self.w || yy as usize >= self.h {
                    continue;
                }
                let Some(v) = self.cells.get(&(yy as usize * self.w + xx as usize)) else { continue };
                for &(a, b) in v {
                    let (abx, abz) = (b.0 - a.0, b.1 - a.1);
                    let t = (((x - a.0) * abx + (z - a.1) * abz) / (abx * abx + abz * abz).max(1e-9)).clamp(0.0, 1.0);
                    let (px, pz) = (a.0 + abx * t, a.1 + abz * t);
                    let d = ((px - x).powi(2) + (pz - z).powi(2)).sqrt();
                    if d < reach && best.map_or(true, |b| d < b.0) {
                        best = Some((d, (px, pz)));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }
}

/// A farm lane: a pale track from the yard gate to the road, bending a little.
fn lane(b: &mut Builder, lk: &Look, g: &Ground, from: (f32, f32), to: (f32, f32), v: f32) {
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let len = (dx * dx + dz * dz).sqrt();
    if len < 0.03 {
        return;
    }
    // a lane does not ford a river
    if !crate::rivers::crossings(&g.rivers, &g.water, bevy::math::Vec2::new(from.0, from.1), bevy::math::Vec2::new(to.0, to.1)).is_empty() {
        return;
    }
    let bend = (v - 0.5) * 0.3 * len;
    let (mx, mz) = (from.0 + dx * 0.5 - dz / len * bend, from.1 + dz * 0.5 + dx / len * bend);
    let n = ((len / 0.03).ceil() as usize).max(2);
    let pts: Vec<Vec3> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let (x, z) = (u * u * from.0 + 2.0 * u * t * mx + t * t * to.0, u * u * from.1 + 2.0 * u * t * mz + t * t * to.1);
            Vec3::new(x, world::height_at(g, x, z).max(0.0) + 0.006, z)
        })
        .collect();
    b.ribbon(&pts, 0.011, *lk.ground.farm_lane);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A road's runs over water, a straight length of its way each, are one bridge where each
    /// begins where the last ended at the same height (Lexi 117), and two where they do not.
    #[test]
    fn a_crossings_runs_are_one_bridge_that_bends() {
        use bevy::math::Vec2;
        let (a, b, c, d) = (Vec2::new(1.0, 1.0), Vec2::new(1.2, 1.0), Vec2::new(1.3, 1.1), Vec2::new(1.3, 1.4));
        assert_eq!(water_crossings(&[(a, b, 0.016), (b, c, 0.016), (c, d, 0.016)]), vec![(vec![a, b, c, d], 0.016)]);
        // a gap between two runs, or a lake's water higher than the sea's
        assert_eq!(water_crossings(&[(a, b, 0.016), (c, d, 0.016)]).len(), 2);
        assert_eq!(water_crossings(&[(a, b, 0.016), (b, c, 0.05)]).len(), 2);
        assert!(water_crossings(&[]).is_empty());
    }

    #[test]
    fn the_plans_kept_do_not_grow_without_end() {
        let plan = std::sync::Arc::new(site::plan(Kind::Smithy, &site::Process::of(Kind::Smithy), &[site::Stage { year: 1800, size: 1.0 }], &Plot::rect(0.1, 0.08), 1810, Seed::of(1), &isostate_gen::palette::Palette::standard()));
        let mut kept = PlanCache::default();
        // a hundred works stand; every year's scenery asks for their plans, and (as when a live
        // game lays a cell out again and again) makes a hundred more that nobody asks for twice
        let mut most = 0;
        for year in 0..200u64 {
            for f in 0..100usize {
                if kept.get((f, 0)).is_none() {
                    kept.keep((f, 0), plan.clone());
                }
                assert!(kept.get((f, 1000 + year)).is_none());
                kept.keep((f, 1000 + year), plan.clone());
            }
            kept.built_a_year(100);
            most = most.max(kept.len());
        }
        // never more than its room and a year's making over it; the plans in use are all still there
        assert!(most <= PlanCache::room(100) + 100, "{most} plans were kept at once");
        assert!((0..100).all(|f| kept.has((f, 0))));
        // and one made once is found again, the same plan
        assert!(std::sync::Arc::ptr_eq(&kept.get((7, 0)).unwrap(), &plan));
    }

    #[test]
    fn small_making_is_done_in_houses_and_a_works_is_built_once_it_has_twenty_hands() {
        // (docs/designs/works.md: a shop is a step too small to name, and at home it has no building)
        let mut r = crate::overlay::tests::strip_years(8);
        // a smithy has 5 hands at its least size, of capacity 1, so twenty hands at a capacity of 4;
        // a step of a record made before its hands were written draws every works, as before
        r.header.methods = serde_json::from_value(serde_json::json!([
            {"name": "smithy", "label": "Smithy", "out": 0, "K0": 1.0, "hands": 5.0},
            {"name": "brewery", "label": "Brewery", "out": 0, "K0": 1.0}
        ]))
        .unwrap();
        let firm = |method: usize| serde_json::json!({"name": "a works", "method": method, "cell": 1, "born": 1750});
        r.header.firms = serde_json::from_value(serde_json::json!([firm(0), firm(0), firm(1)])).unwrap();
        // the first street of forges grows past twenty hands in its fourth year, shrinks, and
        // closes after its sixth; the second stays a smith or two; the brewery is as before
        let years: [&[f32]; 3] = [&[1.0, 2.0, 3.0, 5.0, 2.0, 1.0, 0.0, 0.0], &[1.0; 8], &[0.5; 8]];
        (r.firm_first, r.firm_len, r.firm_off, r.firm_k) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for k in years {
            r.firm_first.push(0);
            r.firm_len.push(k.len() as i32);
            r.firm_off.push(r.firm_k.len() as i32);
            r.firm_k.extend_from_slice(k);
        }
        assert_eq!(built_from(&r, 0), Some(3), "built the year its hands reach twenty");
        assert_eq!(built_from(&r, 1), None, "a smith or two work in their houses");
        assert_eq!(built_from(&r, 2), Some(0), "a record that does not say draws every works");
        // it stands from the year it is built, though it shrinks, and while it is closed and not cleared
        assert_eq!((0..8).map(|k| stands(&r, 0, k)).collect::<Vec<_>>(), [false, false, false, true, true, true, true, true]);
        assert!((0..8).all(|k| !stands(&r, 1, k)));
        // and it has no plan or yard before then, nor ground (`firm_life`)
        let slots = Slots { trees: Vec::new(), houses: Vec::new(), farms: Vec::new(), mines: Vec::new(), pit_ground: Vec::new(), pits: Default::default(), firm_pos: Vec::new(), firm_cap: Vec::new(), firm_water: Vec::new(), firm_plot: Vec::new(), firm_level: Vec::new(), plans: Default::default(), layout: Default::default(), firm_rung: Vec::new(), firm_room: Vec::new(), churchyards: 0, hedge: Vec::new(), hedge_open: Vec::new(), farm_open: Vec::new() };
        assert!(firm_works(&r, &slots, 0, 2).is_none() && firm_works(&r, &slots, 1, 5).is_none());
        let built = firm_works(&r, &slots, 0, 3).expect("it stands");
        assert_eq!(built.state, State::GoingUp, "scaffolding the year it is built");
        assert_eq!(firm_works(&r, &slots, 0, 4).unwrap().state, State::Working);
        assert_eq!(firm_life(&r, 0).0, 3);
    }

    #[test]
    fn a_works_that_has_closed_stands_cold_then_derelict_and_is_then_cleared() {
        assert_eq!(closed_state(0), None, "a works at work is not closed");
        assert_eq!(closed_state(1), Some(State::Idle));
        assert_eq!(closed_state(STANDS_COLD), Some(State::Idle));
        assert_eq!(closed_state(STANDS_COLD + 1), Some(State::Derelict));
        assert_eq!(closed_state(STANDS_CLOSED), Some(State::Derelict));
        assert_eq!(closed_state(STANDS_CLOSED + 1), None, "its ground is given up");
    }

    /// A record's header as the core writes it (`record.rs`), for a content: goods and methods and nothing else.
    fn header_of(c: &isostate_core::Content, with_prices: bool) -> replay::Header {
        let goods: Vec<serde_json::Value> = (0..c.G).map(|g| if with_prices { serde_json::json!({"name": c.good_name[g], "label": c.good_label[g], "weight": c.weight[g], "price": c.base_price[g]}) } else { serde_json::json!({"name": c.good_name[g], "label": c.good_label[g], "weight": c.weight[g]}) }).collect();
        let methods: Vec<serde_json::Value> = (0..c.M)
            .map(|m| {
                let inputs: Vec<serde_json::Value> = (0..c.G).filter(|&g| c.m_in[(m, g)] != 0.0).map(|g| serde_json::json!([g, c.m_in[(m, g)]])).collect();
                let capital: f64 = (0..c.G).map(|g| c.base_price[g] * c.m_cap[(m, g)]).sum();
                let mut said = serde_json::json!({"name": c.method_name[m], "label": c.method_label[m], "out": c.method_out[m], "inputs": inputs, "heat": c.m_heat[m], "labor": c.m_labor[m], "K0": c.m_K0[m]});
                if with_prices {
                    said["capital"] = capital.into();
                }
                said
            })
            .collect();
        serde_json::from_value(serde_json::json!({"meta": {"W": 2, "H": 1, "start_year": 1750, "n_years": 1, "seed": 7}, "goods": goods, "methods": methods, "towns": [], "firms": [], "events": [], "uses": [], "series": {"names": [], "start_year": 1750}, "arrays": []})).unwrap()
    }

    #[test]
    fn a_works_process_is_read_from_the_run_and_not_from_the_shipped_content() {
        let near = |a: f32, b: f32| (a - b).abs() <= 1e-4 * a.abs().max(b.abs()).max(1.0);
        let same = |a: &site::Process, b: &site::Process| {
            let goods = |p: &site::Process| { let mut v: Vec<(String, f32, f32, f32)> = p.inputs.iter().map(|(g, n)| (g.name.clone(), g.weight, g.price, *n)).collect(); v.sort_by(|x, y| x.0.cmp(&y.0)); v };
            let (ga, gb) = (goods(a), goods(b));
            ga.len() == gb.len() && ga.iter().zip(&gb).all(|(x, y)| x.0 == y.0 && near(x.1, y.1) && near(x.2, y.2) && near(x.3, y.3)) && near(a.heat, b.heat) && near(a.labour, b.labour) && near(a.capital, b.capital) && a.output.name == b.output.name && near(a.output.weight, b.output.weight) && near(a.output.price, b.output.price)
        };
        // the port's content, as a record of today says it and as an older record says it
        // (no prices, no cost of plant): the same process as the shipped file gives, for every method
        // (the file as shipped, without the machines' changes default_content makes since 3 December 2026)
        let c = isostate_core::content::content_from_str(isostate_core::content::DEFAULT_CONTENT_TOML).unwrap();
        for with_prices in [true, false] {
            let h = header_of(&c, with_prices);
            for (m, method) in h.methods.iter().enumerate() {
                let (run, shipped) = (process_of(&h, m), site::Process::standard(&method.name).unwrap());
                assert!(same(&run, &shipped), "{}: the run says {run:?}, the shipped content {shipped:?}", method.name);
            }
        }
        // a run with a content of its own: a method changed, and one that nobody ships, with a
        // good nobody ships. The works are laid out by what the run says
        let mut own = isostate_core::default_content();
        let coke = own.method_name.iter().position(|n| n == "coke_furnace").unwrap();
        let (ore, stone) = (own.good_index["iron_ore"], own.good_index["stone"]);
        own.m_in[(coke, ore)] = 1.1;
        own.m_in[(coke, stone)] = 0.4;
        let h = header_of(&own, true);
        let p = process_of(&h, coke);
        assert!(p.inputs.iter().any(|(g, n)| g.name == "stone" && near(*n, 0.4)) && p.inputs.iter().any(|(g, n)| g.name == "iron_ore" && near(*n, 1.1)), "{p:?}");
        assert!(!same(&p, &site::Process::standard("coke_furnace").unwrap()));
        let mut h = h;
        h.goods.push(serde_json::from_value(serde_json::json!({"name": "glass", "label": "Glass", "weight": 1.1, "price": 9.0})).unwrap());
        h.methods.push(serde_json::from_value(serde_json::json!({"name": "glasshouse", "label": "Glasshouse", "out": h.goods.len() - 1, "inputs": [[stone, 1.0]], "heat": 6.0, "labor": 1.2, "K0": 3.0, "capital": 15.6})).unwrap());
        let glass = process_of(&h, h.methods.len() - 1);
        assert_eq!((glass.output.name.as_str(), glass.output.weight, glass.output.price, glass.heat, glass.capital), ("glass", 1.1, 9.0, 6.0, 15.6));
        assert_eq!(Kind::of_method("glasshouse"), Kind::Other);
        assert_eq!(site::Keep::of(&glass.output), site::Keep::Stack);
        // and a record that says nothing of what its methods take in is answered for by the shipped content
        let mut bare = header_of(&c, false);
        for m in &mut bare.methods {
            (m.inputs, m.heat, m.labor) = (None, None, None);
        }
        assert!(same(&process_of(&bare, coke), &site::Process::standard("coke_furnace").unwrap()));
    }

    #[test]
    fn houses_are_drawn_in_full_near_a_close_camera_and_as_shells_far_off() {
        let close = Lod::of_camera((10.0, 10.0), 1.5);
        assert_eq!(close.at(10.0, 10.0), Detail::Near);
        assert_eq!(close.at(12.5, 10.0), Detail::Near);
        assert_eq!(close.at(16.0, 10.0), Detail::Play);
        assert_eq!(close.at(40.0, 10.0), Detail::Far);
        let play = Lod::of_camera((10.0, 10.0), 14.0);
        assert_eq!(play.at(10.0, 10.0), Detail::Play);
        assert_eq!(play.at(10.0, 27.0), Detail::Play);
        assert_eq!(play.at(10.0, 35.0), Detail::Far);
        let far = Lod::of_camera((10.0, 10.0), 70.0);
        assert_eq!(far.at(10.0, 10.0), Detail::Far);
        assert_eq!(Lod::all(Detail::Near).at(99.0, 0.0), Detail::Near);
    }

    #[test]
    fn scenery_is_built_again_when_the_camera_sees_past_what_was_built_for_it() {
        let built = Lod::of_camera((10.0, 10.0), 1.5);
        // looking about a little, or drawing back a little, what was built still covers the view
        assert!(!built.stale(&Lod::of_camera((10.5, 10.3), 1.5)));
        assert!(!built.stale(&Lod::of_camera((10.0, 10.0), 2.2)));
        assert!(!built.stale(&built));
        // panned a few cells off, or drawn back to see more than was built in full
        assert!(built.stale(&Lod::of_camera((13.0, 10.0), 1.5)));
        assert!(built.stale(&Lod::of_camera((10.0, 10.0), 4.5)));
        // drawn right back, the island is built again as shells
        assert!(built.stale(&Lod::of_camera((10.0, 10.0), 70.0)));
        // and coming in again from far off, in full
        let far = Lod::of_camera((10.0, 10.0), 70.0);
        assert!(!far.stale(&Lod::of_camera((30.0, 10.0), 120.0)));
        assert!(far.stale(&Lod::of_camera((10.0, 10.0), 14.0)));
        assert!(Lod::of_camera((10.0, 10.0), 14.0).stale(&built));
        // the play distance covers a good pan before it must be built again
        let play = Lod::of_camera((10.0, 10.0), 14.0);
        assert!(!play.stale(&Lod::of_camera((16.0, 12.0), 14.0)));
        assert!(play.stale(&Lod::of_camera((22.0, 10.0), 14.0)));
        // just past the distance at which houses are drawn in full, what was built in full is kept
        let nearish = Lod::of_camera((10.0, 10.0), 3.8);
        assert!(!nearish.stale(&Lod::of_camera((10.0, 10.0), 4.4)));
        assert!(nearish.stale(&Lod::of_camera((10.0, 10.0), 5.5)));
    }

    #[test]
    fn each_try_for_a_yard_asks_for_less_room_than_the_last() {
        let tries = [Room::Proper, Room::Tight, Room::Any];
        for pair in tries.windows(2) {
            assert!(pair[1].dry() < pair[0].dry() && pair[1].shore() < pair[0].shore());
        }
        // and the last still keeps a yard out of the sea and out of a river
        assert!(Room::Any.dry() > 0.0 && Room::Any.shore() > 0.0);
    }
}
