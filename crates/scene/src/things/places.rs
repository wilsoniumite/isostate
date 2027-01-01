//! Where each house stands.
//!
//! The books say how many houses of which kind, year and height stand in a street, and how far
//! its plots reach back. Where along it each of them stands is decided here, for all streets
//! that lie together at once, by these rules:
//!
//! * **The oldest choose first,** in the whole place and not street by street, but for the great
//!   blocks: where one of those was built its owner had pulled down what stood there, so it
//!   takes its ground before anybody and the others close up round it. Every few houses
//!   that were built together have a spot they would like best, drawn from their own name, and
//!   take the nearest that is free. So a new row never moves an old house, a corner belongs to
//!   whoever built on it first, and a street looks the same after ten years but for what was
//!   built in them.
//! * **A row keeps its name** from the first pole of its scaffold until its walls lie in the grass, and with it its spot: it
//!   is that of the work that put it up (`groups`). And what it asks for hangs on nothing that happens to other rows.
//! * **Every house has its own ground.** It is held against every other by its true corners, and
//!   against paving, yards, roads, rails and water. What finds no room is not drawn.
//! * **Rows are rows.** Terraces are put up by the dozen, wall to wall; a villa stands alone.
//! * **A street fills from its beginning,** which is where it leaves an older one.
//! * What finds no room at the front stands behind, in a court, on the same plots.
//! * **One drawn house stands for two and a half.** What is over of a row is a roof more or none, by its own luck: sixteen
//!   houses built in four goes are six roofs or so and not four. Reckoned for the whole street, one house fewer in an
//!   old row took a roof from a young one.
//!
//! From far off the same houses are there, fewer and larger (`afar`).

use super::afar::{Reach, Seen};
use super::around::Runs;
use super::houses::{Body, body, joins};
use super::index::Here;
use super::put::*;
use super::seen;
use crate::ground::near::{Near, off_stretch};
use base::geo::Bounds;
use base::*;
use board::ProjectWhat;
use land::{SiteUse, StreetPlan, Wet};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Metres from one try along the frontage to the next.
const TRY_M: f64 = 2.5;
/// Between the back of a house and the front of the one in the court behind it.
const COURT_M: f64 = 5.0;
/// Rows of houses one behind the other: the front, and two courts.
const ROWS: usize = 3;

/// One house where it will stand. Whatever may change from month to month without its moving,
/// whether it is empty or a shop and how far it has risen, is asked when it is put up.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plot {
    pub key: Key,
    /// Of the few that were built together, wall to wall.
    pub row: Key,
    pub street: StreetId,
    pub build: BuildId,
    pub material: Option<MaterialId>,
    pub built: i32,
    pub storeys: u8,
    pub body: Body,
    /// The middle of its front at the edge of the paving, the way the street runs there, and
    /// on which side of it: 1 to the left, -1 to the right.
    pub at: Spot,
    pub angle: f64,
    pub side: f64,
    /// Metres behind the first row.
    pub behind: f64,
    /// Has neighbours wall to wall towards the beginning of the street, and towards its end.
    pub joined: [bool; 2],
    /// Metres along the street, and from its wall back to the end of its plot.
    pub along: f64,
    pub deep: f64,
    /// Which of the houses of its street that have a front it is, counted from the market.
    pub from_market: u32,
    pub rising: Option<ProjectId>,
    /// Walls in the grass, and the year they fell.
    pub fell: Option<i32>,
}

impl Plot {
    pub fn frame(&self) -> Frame { Frame::new(self.at, self.angle) }
    /// The middle of the house.
    pub fn stands(&self) -> Spot { self.frame().spot(0.0, self.side * (self.behind + (self.body.back + self.body.reach) / 2.0)) }
    pub fn ground(&self) -> Oblong {
        let (a, b) = (self.behind + self.body.back, self.behind + self.body.reach);
        let across = if self.body.endways { self.body.deep } else { self.body.wide } * LARGE;
        Oblong { u0: -across / 2.0, u1: across / 2.0, v0: (self.side * a).min(self.side * b), v1: (self.side * a).max(self.side * b) }
    }
}

/// Ground between the streets of a town that no plot, street or yard has. In a town nothing lies
/// about with no use: what its people made of it is told where it is drawn (`streets`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Open { pub key: Key, pub street: StreetId, pub frame: Frame, pub ground: Oblong }

/// Streets that lie together, and the houses along them.
pub(super) struct Place { pub plots: Vec<Plot>, near: Near, pub open: Vec<Open>, pub around: Bounds, pub reach: Reach, pub afar: Mutex<BTreeMap<u8, (u64, Arc<Seen>)>> }

impl Place {
    /// Does a house stand there, or so near? But for the one that asks.
    pub fn is_built(&self, at: Spot, room_m: f64, own: Key) -> bool {
        let (x, y) = at.m();
        self.near.meeting([x - room_m, y - room_m, x + room_m, y + room_m]).into_iter().map(|i| &self.plots[i as usize]).any(|p| {
            let ([u, v], g) = (p.frame().uv(at), p.ground());
            p.key != own && p.fell.is_none() && u > g.u0 - room_m && u < g.u1 + room_m && v > g.v0 - room_m && v < g.v1 + room_m
        })
    }
}

/// Places as they were last worked out, by the name of their first street, with the number of all
/// that decided them. Most of them stay the same from one sight to the next.
///
/// Whoever is first to ask for one works it out, and everybody else who wants it waits: a city is
/// looked at by many patches at once.
static KEPT: Mutex<BTreeMap<Key, (u64, Arc<OnceLock<Arc<Place>>>)>> = Mutex::new(BTreeMap::new());
/// More than this and they are begun afresh: another game has been opened.
const MOST_KEPT: usize = 6000;

/// Streets that lie so near to one another that their houses might meet.
pub(super) fn together(here: &land::Land, day: Day) -> Vec<(Vec<StreetId>, Bounds)> {
    let all: Vec<(StreetId, Bounds)> = here
        .streets
        .iter()
        .filter(|(_, s)| s.laid <= day && s.gone.is_none_or(|g| g > day) && s.line.0.len() > 1)
        .map(|(id, s)| (id, s.line.bounds().grown((s.half_m + s.deep_m) as f64 + 4.0)))
        .collect();
    let Some(whole) = all.iter().map(|a| a.1).reduce(|a, b| Bounds { lo: Spot::new(a.lo.x.min(b.lo.x), a.lo.y.min(b.lo.y)), hi: Spot::new(a.hi.x.max(b.hi.x), a.hi.y.max(b.hi.y)) }) else { return Vec::new() };
    let mut near = Near::over(box4(&whole), 400.0);
    for (i, (_, b)) in all.iter().enumerate() { near.put(box4(b), i as u32); }
    let mut of: Vec<usize> = (0..all.len()).collect();
    fn root(of: &mut [usize], mut i: usize) -> usize {
        while of[i] != i { of[i] = of[of[i]]; i = of[i]; }
        i
    }
    for (i, (_, b)) in all.iter().enumerate() {
        for j in near.meeting(box4(b)) {
            let j = j as usize;
            if j <= i || !all[j].1.meets(b) { continue; }
            let (x, y) = (root(&mut of, i), root(&mut of, j));
            of[x.max(y)] = x.min(y);
        }
    }
    let mut out: BTreeMap<usize, (Vec<StreetId>, Bounds)> = BTreeMap::new();
    for i in 0..all.len() {
        let r = root(&mut of, i);
        let e = out.entry(r).or_insert((Vec::new(), all[i].1));
        e.0.push(all[i].0);
        let b = all[i].1;
        e.1 = Bounds { lo: Spot::new(e.1.lo.x.min(b.lo.x), e.1.lo.y.min(b.lo.y)), hi: Spot::new(e.1.hi.x.max(b.hi.x), e.1.hi.y.max(b.hi.y)) };
    }
    out.into_values().collect()
}

pub(super) fn box4(b: &Bounds) -> [f64; 4] { let ((w, s), (e, n)) = (b.lo.m(), b.hi.m()); [w, s, e, n] }

/// Houses that were built together: so many, of which the first `stand`. The others have fallen and keep their ground until
/// somebody builds there, each with the year in which it fell.
struct Group { street: usize, key: Key, build: BuildId, material: Option<MaterialId>, built: i32, storeys: u8, count: u32, stand: u32, fell: Vec<i32>, rising: Option<ProjectId>, since: Day, first: bool }

/// The place with these streets, as it stands.
pub(super) fn place(here: &Here, streets: &[StreetId], around: &Bounds) -> Arc<Place> {
    let land = &here.sight.land;
    let name = streets.first().map_or(Key(0), |s| land.streets[*s].key);
    let groups = groups(here, streets);
    let mark = mark(here, streets, around, &groups);
    let own = streets.first().and_then(|s| here.sight.board.towns.get(land.streets[*s].town).map(|t| (land.streets[*s].town, t))).filter(|(_, t)| around.grown(60.0).holds(t.middle)).map(|(id, t)| (id, t.middle));
    let work_out = || {
        let mut filling = Filling::of(here, streets, around);
        let plots = filling.fill(&groups);
        let open = if own.is_some() { filling.left_open(&plots) } else { Vec::new() };
        let mut near = Near::over(box4(around), 24.0);
        for (i, p) in plots.iter().enumerate() { near.put(box4(&p.frame().ring(p.ground()).bounds()), i as u32); }
        Arc::new(Place { reach: Reach::of(&plots, own, around), plots, near, open, around: *around, afar: Mutex::default() })
    };
    let Ok(mut kept) = KEPT.lock() else { return work_out() };
    let slot = match kept.get(&name) {
        Some((m, slot)) if *m == mark => slot.clone(),
        _ => {
            if kept.len() > MOST_KEPT { kept.clear(); }
            let slot = Arc::new(OnceLock::new());
            kept.insert(name, (mark, slot.clone()));
            slot
        }
    };
    drop(kept);
    slot.get_or_init(work_out).clone()
}

/// One number for all that decides where the houses of a place stand.
fn mark(here: &Here, streets: &[StreetId], around: &Bounds, groups: &[Group]) -> u64 {
    let sight = here.sight;
    let mut k = Key(0x9ace);
    for s in streets { let s = &sight.land.streets[*s]; k = k.and(s.key.0).and(s.half_m.to_bits() as u64).and(s.deep_m.to_bits() as u64); }
    for g in groups { k = g.fell.iter().fold(k.and(g.key.0).and(g.since.0 as i64 as u64).and(g.built as i64 as u64).and(g.count as u64).and(g.stand as u64).and(g.rising.map_or(0, |p| p.0 as u64 + 1)), |k, y| k.and(*y as i64 as u64)); }
    for id in sight.land.sites_in(around, sight.day) {
        let s = &sight.land.sites[id];
        if !matches!(s.what, SiteUse::Way(_)) { k = k.and(s.key.0).and(s.edge.twice_area() as u64); }
        k = here.ix.parts_on(&sight.board, id).fold(k, |k, p| k.and(p.2.to_bits() as u64));
    }
    for id in sight.ways.links_in(around, sight.day) {
        if sight.ways.is_natural(id) { continue; }
        let l = &sight.ways.links[id];
        k = k.and(l.key.0).and(l.kind.0 as u64).and(l.lanes as u64);
    }
    for (id, ..) in super::around::rising(here, around) { k = k.and(sight.board.projects[id].key.0); }
    k.0
}

/// The rows of the books put together, for who owns a house does not show, and parted again by the works that put them up.
/// A row is then the same one while it rises, when it stands and when its walls lie in the grass.
fn groups(here: &Here, streets: &[StreetId]) -> Vec<Group> {
    let (all, board, today) = (&here.sight.facts, &here.sight.board, here.sight.day);
    let mut out: Vec<Group> = Vec::new();
    for (street, id) in streets.iter().enumerate() {
        let s = &here.sight.land.streets[*id];
        let first = out.len();
        // Flats in an old mill are seen where the mill stands.
        let mut sorts: Vec<Group> = Vec::new();
        let of = |sorts: &mut Vec<Group>, build: BuildId, material: Option<MaterialId>, built: i32, storeys: u8| {
            sorts.iter().position(|g| g.build == build && g.built == built && g.storeys == storeys).unwrap_or_else(|| {
                let key = s.key.and(all.builds[build].key.0).and(built as i64 as u64).and(storeys as u64);
                sorts.push(Group { street, key, build, material, built, storeys, count: 0, stand: 0, fell: Vec::new(), rising: None, since: Day::of(built, Month(12), 31), first: false });
                sorts.len() - 1
            })
        };
        for h in s.houses.iter().filter(|h| h.count > 0 && !all.builds[h.build].within) {
            let n = of(&mut sorts, h.build, h.material, h.built, h.storeys);
            sorts[n].stand += h.count;
        }
        // What fell last lies next to what still stands: so the next one falls where it stood, and it is the oldest walls that go into a new house.
        for f in s.fallen.iter().rev() {
            let n = of(&mut sorts, f.build, f.material, f.built, f.storeys);
            sorts[n].fell.extend(std::iter::repeat_n(f.fell.year(), f.count as usize));
        }
        // Whoever ordered them hears that they are done on the day after, and enters them in their street.
        let orders: Vec<(ProjectId, BuildId, u8, u32, i32)> = here.ix.built_in.get(id).into_iter().flatten().filter_map(|p| {
            let line = &board.projects[*p];
            let ProjectWhat::Homes { build, storeys, count, .. } = &line.what else { return None };
            (!all.builds[*build].within).then(|| (*p, *build, *storeys, *count, (line.ready + 1).year()))
        }).collect();
        let begun = |p: ProjectId| { let line = &board.projects[p]; line.risen.unwrap_or(line.since) };
        for mut g in sorts {
            for (p, _, _, count, _) in orders.iter().filter(|o| (o.1, o.2, o.4) == (g.build, g.storeys, g.built)) {
                let count = (*count).min(g.stand + g.fell.len() as u32);
                if count == 0 { break; }
                let stand = count.min(g.stand);
                let fell: Vec<i32> = g.fell.drain(..(count - stand) as usize).collect();
                g.stand -= stand;
                out.push(Group { key: board.projects[*p].key, count, stand, fell, since: begun(*p), rising: None, ..g });
            }
            g.count = g.stand + g.fell.len() as u32;
            if g.count > 0 { out.push(g); }
        }
        // The same material as its youngest neighbours, until the books say.
        let material = s.houses.iter().max_by_key(|h| h.built).and_then(|h| h.material);
        // Those that are done and not entered yet stand in their poles for another day.
        let done = orders.iter().filter(|o| today - board.projects[o.0].ready <= 1 && !out[first..].iter().any(|g| g.key == board.projects[o.0].key)).map(|o| (o.0, o.3));
        let rising: Vec<(ProjectId, u32)> = here.ix.rising_in.get(id).into_iter().flatten().copied().chain(done).collect();
        for (p, count) in rising {
            let line = &board.projects[p];
            let ProjectWhat::Homes { build, storeys, .. } = &line.what else { continue };
            if all.builds[*build].within { continue; }
            out.push(Group { street, key: line.key, build: *build, material, built: line.ready.year(), storeys: *storeys, count, stand: count, fell: Vec::new(), rising: Some(p), since: begun(p), first: false });
        }
        // No street is without a house in the picture that has one in the books.
        if let Some(g) = out[first..].iter_mut().min_by_key(|g| (g.since, g.key)) { g.first = true; }
    }
    // A block takes the ground of five houses or more.
    const BLOCK_M: f64 = 40.0;
    out.sort_by_cached_key(|g| (body(all, g.build).front < BLOCK_M, g.since, g.key));
    out
}

// ---------------------------------------------------------------- what is in the way

/// Something no house may stand on.
enum Shut {
    /// A stretch of paving, road, rail or water, half so wide.
    Stretch { a: [f64; 2], b: [f64; 2], half: f64, of: Runs },
    Yard(Ring),
    House(Frame, Oblong),
}

struct Lane<'a> {
    id: StreetId,
    line: &'a Line,
    long: f64,
    half: f64,
    deep: f64,
    sides: Vec<f64>,
    /// Roads that run along it, whose paving is the street's own.
    along: Vec<Runs>,
    /// Stretches that houses have taken, by side and row, with how far they reach back.
    used: [[Vec<(f64, f64, f64)>; ROWS]; 2],
    /// Fronts and depths for which there was no room left. There will be none again.
    full: Vec<(f64, f64)>,
}

struct Filling<'a, 'b> {
    here: &'a Here<'b>,
    lanes: Vec<Lane<'a>>,
    shut: Vec<Shut>,
    near: Near,
    from: [f64; 2],
    /// Is there open water anywhere about? Then every corner has to be asked for.
    shore: bool,
    market: Option<Spot>,
}

fn m2(s: Spot) -> [f64; 2] { let (x, y) = s.m(); [x, y] }

impl<'a, 'b> Filling<'a, 'b> {
    fn of(here: &'a Here<'b>, streets: &[StreetId], around: &Bounds) -> Filling<'a, 'b> {
        let sight = here.sight;
        let land = &sight.land;
        let wide = around.grown(60.0);
        let mut f = Filling { here, lanes: Vec::new(), shut: Vec::new(), near: Near::over(box4(&wide), 24.0), from: [0.0; 2], shore: false, market: None };
        f.from = m2(wide.lo);
        let stretch = |f: &mut Filling, line: &[Spot], half: f64, of: Runs| {
            for w in line.windows(2) {
                let b = Bounds::of(w).grown(half);
                if !b.meets(&wide) { continue; }
                f.near.put(box4(&b), f.shut.len() as u32);
                f.shut.push(Shut::Stretch { a: m2(w[0]), b: m2(w[1]), half, of });
            }
        };
        for id in streets {
            let s = &land.streets[*id];
            stretch(&mut f, &s.line.0, s.half_m as f64, Runs::Street(*id));
        }
        // Those along which a street may run.
        let mut roads: Vec<(Runs, &Line)> = Vec::new();
        for id in sight.ways.links_in(&wide, sight.day) {
            let half = super::around::half_way(sight, id);
            if half <= 0.0 || sight.ways.is_natural(id) { continue; }
            let l = &sight.ways.links[id];
            if !sight.facts.way_kinds.get(l.kind).is_some_and(is_railway) { roads.push((Runs::Link(id), &l.line)); }
            for line in super::around::above_ground(&sight.ways.links[id]) { stretch(&mut f, &line, half + 1.0, Runs::Link(id)); }
        }
        for (id, kind, plan, half) in super::around::rising(here, &wide) {
            if half <= 0.0 { continue; }
            for line in super::around::over_ground(&plan.line, &plan.pieces) { stretch(&mut f, &line, half + 1.0, Runs::Rising(id)); }
            if !is_railway(kind) { roads.push((Runs::Rising(id), &plan.line)); }
        }
        for (id, _) in here.ix.reaches_in(&wide.grown(400.0)) {
            let r = &land.reaches[id];
            stretch(&mut f, &r.line.0, r.bed_m() as f64 / 2.0 + 2.0, Runs::Reach(id));
        }
        for id in land.sites_in(&wide, sight.day) {
            let s = &land.sites[id];
            if matches!(s.what, SiteUse::Way(_)) { continue; }
            f.near.put(box4(&s.edge.bounds()), f.shut.len() as u32);
            f.shut.push(Shut::Yard(s.edge.clone()));
        }
        for (_, p) in land.lakes.iter().filter(|(_, p)| p.since <= sight.day) {
            let b = p.edge.bounds();
            if !b.meets(&wide) { continue; }
            f.near.put(box4(&b), f.shut.len() as u32);
            f.shut.push(Shut::Yard(p.edge.clone()));
        }
        let looks = 6;
        f.shore = (0..=looks).any(|i| (0..=looks).any(|j| {
            let at = Spot::new(wide.lo.x + ((wide.hi.x as i64 - wide.lo.x as i64) * i / looks) as i32, wide.lo.y + ((wide.hi.y as i64 - wide.lo.y as i64) * j / looks) as i32);
            land.under(at).is_none_or(|u| matches!(u.wet, Wet::Sea | Wet::Lake(_)))
        }));
        for id in streets {
            let s = &land.streets[*id];
            let sides = if s.plan == StreetPlan::Quay { vec![dry_side(here, &s.line)] } else { vec![1.0, -1.0] };
            f.lanes.push(Lane { id: *id, line: &s.line, long: s.line.length_m(), half: s.half_m as f64, deep: s.deep_m as f64, sides, along: along(&roads, &s.line, s.half_m as f64), used: Default::default(), full: Vec::new() });
        }
        f.market = streets.iter().map(|s| &land.streets[*s]).find(|s| s.plan == StreetPlan::Market).and_then(|s| s.line.at(s.line.length_m() / 2.0)).map(|a| a.0).or_else(|| here.face(land.streets[*streets.first()?].town).map(|f| f.middle));
        f
    }

    fn fill(&mut self, groups: &[Group]) -> Vec<Plot> {
        let mut plots: Vec<Plot> = Vec::new();
        for g in groups { self.put(g, &mut plots); }
        // Neighbours whose walls touch, though they were built a hundred years apart.
        let mut by_front: BTreeMap<(StreetId, bool, i64), Vec<usize>> = BTreeMap::new();
        for (i, p) in plots.iter().enumerate() { by_front.entry((p.street, p.side > 0.0, (p.behind * 10.0) as i64)).or_default().push(i); }
        for list in by_front.values_mut() {
            list.sort_by(|a, b| plots[*a].along.total_cmp(&plots[*b].along));
            for w in list.windows(2) {
                let (a, b) = (w[0], w[1]);
                let gap = plots[b].along - plots[b].body.front / 2.0 - plots[a].along - plots[a].body.front / 2.0;
                // Where one of them has fallen the other has an end wall again.
                let stand = plots[a].fell.is_none() && plots[b].fell.is_none();
                if gap < 0.4 && joins(plots[a].body.style) && joins(plots[b].body.style) { (plots[a].joined[1], plots[b].joined[0]) = (stand, stand); }
            }
        }
        let Some(market) = self.market else { return plots };
        let mut fronts: BTreeMap<StreetId, Vec<(i64, usize)>> = BTreeMap::new();
        for (i, p) in plots.iter().enumerate().filter(|(_, p)| p.behind == 0.0) { fronts.entry(p.street).or_default().push(((p.at.far(market) * 10.0) as i64, i)); }
        for mut list in fronts.into_values() {
            list.sort_unstable();
            for (n, (_, i)) in list.into_iter().enumerate() { plots[i].from_market = n as u32; }
        }
        plots
    }

    /// What is left between the streets once every house has its plot: the largest pieces first, each
    /// lying as the street in front of it does.
    fn left_open(&mut self, plots: &[Plot]) -> Vec<Open> {
        const SIZES: [[f64; 2]; 4] = [[62.0, 40.0], [40.0, 28.0], [26.0, 19.0], [16.0, 13.0]];
        // The gardens are somebody's.
        for p in plots.iter().filter(|p| p.behind == 0.0) {
            let (half, deep) = (p.body.front / 2.0, p.deep.max(p.body.reach) + 0.5);
            let (frame, ground) = (p.frame(), Oblong { u0: -half, u1: half, v0: (p.side * 0.5).min(p.side * deep), v1: (p.side * 0.5).max(p.side * deep) });
            self.near.put(box4(&frame.ring(ground).bounds()), self.shut.len() as u32);
            self.shut.push(Shut::House(frame, ground));
        }
        let mut out: Vec<Open> = Vec::new();
        for (n, [wide, deep]) in SIZES.into_iter().enumerate() {
            // Whoever is free of all that stands there is looked for side by side, and then they are
            // taken one after the other, for two of them may want the same ground.
            let look = |i: usize| {
                let l = &self.lanes[i];
                let mut found = Vec::new();
                if l.long < 30.0 { return found; }
                let mut m = wide.min(l.long) / 2.0;
                while m <= l.long - wide.min(l.long) / 2.0 + 0.1 {
                    let Some((at, angle)) = l.line.at(m) else { break };
                    for turn in l.sides.iter().copied() {
                        let frame = Frame::new(at.step(angle + turn * QUARTER, l.half), angle);
                        for back in [1.0, l.deep * 0.55, l.deep + 1.0, l.deep + 1.0 + deep, l.deep + 2.0 + 2.0 * deep] {
                            let (a, b) = (turn * back, turn * (back + deep));
                            let ground = Oblong { u0: -wide / 2.0, u1: wide / 2.0, v0: a.min(b), v1: a.max(b) };
                            // Its middle says at once of most that they are taken.
                            let heart = Oblong::about(0.0, ground.middle()[1], 5.0, 5.0);
                            if !self.is_free(&frame, &heart, l, 1) || !self.is_free(&frame, &ground, l, 1) { continue; }
                            // Behind it something of the town has to stand as well. Else it is a field.
                            const BEYOND_M: f64 = 42.0;
                            let (c, d) = (turn * (back + deep + 2.0), turn * (back + deep + BEYOND_M));
                            let beyond = Oblong { u0: -wide / 2.0, u1: wide / 2.0, v0: c.min(d), v1: c.max(d) };
                            if self.is_free(&frame, &beyond, l, 1) { continue; }
                            // Its name is where it lies, so that it is the same one whatever becomes of others.
                            let name = self.here.sight.land.streets[l.id].key.and(0x09e4).and(n as u64).and(m as u64).and((turn * back).to_bits());
                            found.push((i, name, frame, ground));
                        }
                    }
                    m += (wide * 0.5).max(10.0);
                }
                found
            };
            // Threads of its own: one of the pool that waited here for another might be handed a patch
            // that waits for this very place.
            let each = self.lanes.len().div_ceil(8).max(200);
            let all: Vec<usize> = (0..self.lanes.len()).collect();
            let look = &look;
            let found: Vec<(usize, Key, Frame, Oblong)> = std::thread::scope(|s| {
                let parts: Vec<_> = all.chunks(each).map(|part| s.spawn(move || part.iter().flat_map(|i| look(*i)).collect::<Vec<_>>())).collect();
                parts.into_iter().flat_map(|p| p.join().unwrap_or_default()).collect()
            });
            for (i, key, frame, ground) in found {
                if !self.is_free(&frame, &ground, &self.lanes[i], 1) { continue; }
                self.near.put(box4(&frame.ring(ground).bounds()), self.shut.len() as u32);
                self.shut.push(Shut::House(frame, ground));
                out.push(Open { key, street: self.lanes[i].id, frame, ground });
            }
        }
        out
    }

    /// Finds room for the houses of one go.
    fn put(&mut self, g: &Group, plots: &mut Vec<Plot>) {
        let all = &*self.here.sight.facts;
        let shape = body(all, g.build);
        let lane = &mut self.lanes[g.street];
        if lane.full.iter().any(|f| shape.front >= f.0 && shape.reach >= f.1) { return; }
        // How many roofs that makes, and how many of them are still on.
        let over = luck(g.key, "a roof more").unit();
        let roofs = |houses: u32| ((houses as f64 * shape.homes / LARGE + over).floor() as u32).max((g.first && houses > 0) as u32);
        let (mut left, stand) = (roofs(g.count), roofs(g.stand));
        let (long, sides) = (lane.long, lane.sides.len() as u64);
        let mut number = 0u64;
        let mut run = 0i64;
        while left > 0 && run < 600 {
            let own = luck(g.key, "a few of them").nth(run);
            let most = if joins(shape.style) && shape.style != kit::Style::CourtBlock { if g.built >= 1830 { 5 + own.why("how many wall to wall").below(9) as u32 } else { 1 + own.why("how many wall to wall").below(4) as u32 } } else { 1 };
            let mut n = most.min(left);
            // It begins where it began as long as there is anything of it, whether its last house still stands or not.
            let best = long * maths::pow(own.why("how far along").unit(), 1.35) - most as f64 * shape.front / 2.0;
            let first = own.why("which side").below(sides) as usize;
            let found = loop {
                if let Some(f) = self.find(g.street, first, best, n, &shape) { break Some(f); }
                if n == 1 { break None; }
                n = n.div_ceil(2).min(n - 1);
            };
            // Not even one more of them has room anywhere along the street.
            let Some((side, row, from)) = found else {
                self.lanes[g.street].full.push((shape.front, shape.reach));
                break;
            };
            left -= n;
            run += 1;
            let row_key = g.key.and(0x40e).and(run as u64);
            for k in 0..n {
                let key = g.key.and(number);
                number += 1;
                let m = from + shape.front * (k as f64 + 0.5);
                let plot = self.plot(g, &shape, side, row, m, key, row_key, [k > 0, k + 1 < n]);
                let Some(mut plot) = plot else { continue };
                // The last of them fell first.
                if number > stand as u64 { plot.fell = g.fell.get((((number - 1 - stand as u64) as f64 * LARGE) as usize).min(g.fell.len().saturating_sub(1))).copied(); }
                let (frame, ground) = (plot.frame(), plot.ground());
                let b = frame.ring(ground).bounds();
                self.near.put(box4(&b), self.shut.len() as u32);
                self.shut.push(Shut::House(frame, ground));
                plots.push(plot);
            }
            let lane = &mut self.lanes[g.street];
            let behind = lane.behind(side, row, from, from + n as f64 * shape.front);
            let used = &mut lane.used[side][row];
            used.push((from, from + n as f64 * shape.front, behind + shape.reach));
            used.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn plot(&self, g: &Group, shape: &Body, side: usize, row: usize, m: f64, key: Key, row_key: Key, joined: [bool; 2]) -> Option<Plot> {
        let l = &self.lanes[g.street];
        let (at, angle) = l.line.at(m)?;
        let turn = l.sides[side];
        let joined = if joins(shape.style) { joined } else { [false; 2] };
        let behind = l.behind(side, row, m - shape.front / 2.0, m + shape.front / 2.0);
        Some(Plot { fell: None, key, row: row_key, street: l.id, build: g.build, material: g.material, built: g.built, storeys: g.storeys, body: *shape, at: at.step(angle + turn * QUARTER, l.half), angle, side: turn, behind, joined, along: m, deep: l.deep, from_market: 0, rising: g.rising })
    }

    /// A stretch for so many houses side by side, where they would like best to begin: which side, which row, and where it does.
    fn find(&self, street: usize, first_side: usize, best: f64, n: u32, shape: &Body) -> Option<(usize, usize, f64)> {
        let lane = &self.lanes[street];
        let need = n as f64 * shape.front;
        if need > lane.long { return None; }
        for row in 0..ROWS {
            for k in 0..lane.sides.len() {
                let side = (first_side + k) % lane.sides.len();
                // Every free stretch, the nearest to where they would like to be first.
                let mut free: Vec<(f64, f64, f64)> = without(lane.long, &lane.used[side][row])
                    .into_iter()
                    .filter(|(a, b)| b - a >= need)
                    .map(|(a, b)| ((best.min(b - need).max(a) - best).abs(), a, b))
                    .collect();
                free.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
                for (_, a, b) in free {
                    if let Some(from) = self.within(street, side, row, a, b, best, n, shape) { return Some((side, row, from)); }
                }
            }
        }
        None
    }

    /// The spot in a free stretch nearest to a wish at which all of them can stand.
    #[allow(clippy::too_many_arguments)]
    fn within(&self, street: usize, side: usize, row: usize, a: f64, b: f64, wish: f64, n: u32, shape: &Body) -> Option<f64> {
        let need = n as f64 * shape.front;
        // What just fits may miss it by a hair when it is taken off again.
        let hi = (b - need).max(a);
        let mut start = wish.clamp(a, hi);
        // No gap is left in which nobody could build.
        if start - a < shape.front * 0.7 { start = a; } else if hi - start < shape.front * 0.7 { start = hi; }
        let ok = |from: f64| (0..n).all(|k| self.stands(street, side, row, from + shape.front * (k as f64 + 0.5), shape));
        if ok(start) { return Some(start); }
        let tries = (((hi - a) / TRY_M).ceil() as i32).min(160);
        for i in 1..=tries {
            for way in [1.0, -1.0] {
                let from = start + way * TRY_M * i as f64;
                if from < a - 1e-9 || from > hi + 1e-9 { continue; }
                if ok(from) { return Some(from); }
            }
        }
        None
    }

    /// Can a house stand so far along a street, in this row?
    fn stands(&self, street: usize, side: usize, row: usize, m: f64, shape: &Body) -> bool {
        let l = &self.lanes[street];
        let Some((at, angle)) = l.line.at(m) else { return false };
        let turn = l.sides[side];
        let behind = l.behind(side, row, m - shape.front / 2.0, m + shape.front / 2.0);
        // Nobody builds beyond the end of his plot. In front a deep house on a shallow plot has
        // no yard, and that is all.
        if row > 0 && behind + shape.reach > l.deep + 2.0 { return false; }
        let frame = Frame::new(at.step(angle + turn * QUARTER, l.half), angle);
        let across = if shape.endways { shape.deep } else { shape.wide } * LARGE;
        let (v0, v1) = (behind + shape.back, behind + shape.reach);
        let ground = Oblong { u0: -across / 2.0, u1: across / 2.0, v0: (turn * v0).min(turn * v1), v1: (turn * v0).max(turn * v1) };
        self.is_free(&frame, &ground, l, row)
    }

    fn is_free(&self, frame: &Frame, o: &Oblong, own: &Lane, row: usize) -> bool {
        let ring = frame.ring(*o);
        let around = box4(&ring.bounds());
        for i in self.near.meeting(around) {
            let hit = match &self.shut[i as usize] {
                Shut::Stretch { a, b, half, of } => {
                    let keep = match of {
                        // At the front it stands at its own paving; in the bend of a street that
                        // is as near as it may come.
                        Runs::Street(s) if *s == own.id => (half - if row == 0 { 0.6 } else { 0.0 }).max(0.0),
                        of if own.along.contains(of) => half.min(own.half) - 0.6,
                        Runs::Street(_) => half + 0.3,
                        _ => *half,
                    };
                    meets_stretch(frame, o, *a, *b, keep)
                }
                Shut::Yard(edge) => edge.overlaps(&ring),
                Shut::House(f, p) => meets_house(frame, o, f, p),
            };
            if hit { return false; }
        }
        let land = &self.here.sight.land;
        if self.shore && ring.0.iter().any(|s| land.under(*s).is_none_or(|u| matches!(u.wet, Wet::Sea | Wet::Lake(_)))) { return false; }
        // Nobody puts a house over a cliff.
        let (p, q) = (ring.0[0].toward(ring.0[1], 0.5), ring.0[2].toward(ring.0[3], 0.5));
        (land.height(p) - land.height(q)).abs() < (o.deep() * 0.45) as f32
    }
}

impl Lane<'_> {
    /// How far behind the front a row begins: behind the backs of those in front of it.
    fn behind(&self, side: usize, row: usize, a: f64, b: f64) -> f64 {
        if row == 0 { return 0.0; }
        /// Where the front is open a court begins no nearer than this to the paving.
        const DEFAULT_M: f64 = 18.0;
        let before = self.used[side][row - 1].iter().filter(|u| u.0 < b && u.1 > a).map(|u| u.2).fold(0.0, f64::max);
        if before > 0.0 { before + COURT_M } else { DEFAULT_M * row as f64 + COURT_M }
    }
}

/// What is left of a street when some stretches of it are taken.
fn without(long: f64, used: &[(f64, f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let mut from = 0.0f64;
    for (a, b, _) in used {
        if *a > from + 0.01 { out.push((from, *a)); }
        from = from.max(*b);
    }
    if long > from + 0.01 { out.push((from, long)); }
    out
}

/// Does a stretch come nearer than so much to a piece of ground?
fn meets_stretch(f: &Frame, o: &Oblong, a: [f64; 2], b: [f64; 2], keep: f64) -> bool {
    if keep <= 0.0 { return false; }
    let (p, q) = (f.local(a), f.local(b));
    let (lo, hi) = ([o.u0 - keep, o.v0 - keep], [o.u1 + keep, o.v1 + keep]);
    // Clipped at the four sides of the ground grown by so much; then its corners are rounded.
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for k in 0..2 {
        let d = q[k] - p[k];
        if d.abs() < 1e-9 {
            if p[k] < lo[k] || p[k] > hi[k] { return false; }
            continue;
        }
        let (x, y) = ((lo[k] - p[k]) / d, (hi[k] - p[k]) / d);
        (t0, t1) = (t0.max(x.min(y)), t1.min(x.max(y)));
    }
    if t0 > t1 { return false; }
    let at = |t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
    let inside = |s: [f64; 2]| (s[0] >= o.u0 && s[0] <= o.u1) || (s[1] >= o.v0 && s[1] <= o.v1);
    let middle = at((t0 + t1) / 2.0);
    if inside(middle) || inside(at(t0)) || inside(at(t1)) { return true; }
    [[o.u0, o.v0], [o.u1, o.v0], [o.u1, o.v1], [o.u0, o.v1]].into_iter().any(|c| off_stretch(p, q, c).0 < keep)
}

/// Do two houses share ground? A hand's breadth is no matter: they lean on each other.
pub(super) fn meets_house(f: &Frame, o: &Oblong, g: &Frame, p: &Oblong) -> bool {
    const LEANS_M: f64 = 0.25;
    let apart = |f: &Frame, o: &Oblong, g: &Frame, p: &Oblong| {
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for (u, v) in [(p.u0, p.v0), (p.u1, p.v0), (p.u1, p.v1), (p.u0, p.v1)] {
            let s = f.local(g.metres(u, v));
            for k in 0..2 { (lo[k], hi[k]) = (lo[k].min(s[k]), hi[k].max(s[k])); }
        }
        hi[0] <= o.u0 + LEANS_M || lo[0] >= o.u1 - LEANS_M || hi[1] <= o.v0 + LEANS_M || lo[1] >= o.v1 - LEANS_M
    };
    !apart(f, o, g, p) && !apart(g, p, f, o)
}

fn is_railway(k: &facts::WayKind) -> bool { k.medium == facts::Medium::Rail && k.wide_m > 5.0 }

/// Roads that follow the street: somebody going through the town drives along it.
fn along(roads: &[(Runs, &Line)], line: &Line, half: f64) -> Vec<Runs> {
    let long = line.length_m();
    let looks: Vec<Spot> = [0.1, 0.3, 0.5, 0.7, 0.9].iter().filter_map(|t| line.at(long * t)).map(|a| a.0).collect();
    let around = Bounds::of(&looks).grown(half);
    let follows = |road: &Line| road.bounds().meets(&around) && looks.iter().filter(|p| road.nearest_within(**p, half * 0.7).is_some()).count() >= 2;
    roads.iter().filter(|r| follows(r.1)).map(|r| r.0).collect()
}

pub(super) fn dry_side(here: &Here, line: &Line) -> f64 {
    let Some((at, angle)) = line.at(line.length_m() / 2.0) else { return 1.0 };
    let wet = |side: f64| (1..=4).filter(|k| here.sight.land.under(at.step(angle + side * QUARTER, 9.0 * *k as f64)).is_none_or(|u| u.wet != Wet::Dry)).count();
    if wet(1.0) <= wet(-1.0) { 1.0 } else { -1.0 }
}

/// Share of the front of a street that is built on, for how far its lamps go.
pub(super) fn full(s: &land::Street) -> f64 { seen::share(s.built_m / s.front_m.max(1.0)) as f64 }
