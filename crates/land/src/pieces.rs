//! Cutting the net into pieces of land.
//!
//! 1. **Hillsides.** A stream has two banks and a spring. Every triangle belongs to the
//!    bank its water comes to, so pieces end at streams and at the ridges between them.
//!    They also end where the rock changes, and where a valley floor turns into a slope
//!    and a slope into a hill too steep to plough.
//! 2. **Large ones are parted,** from seeds strewn about them. Each spot goes to the seed
//!    it is easiest to walk from, so the new borders fall on rises and breaks.
//! 3. **Small ones are joined,** the smallest first, each to the neighbour most like it,
//!    until every piece has a sensible size: small in broken country, large on plains.
//!    A river is never joined over.
//!
//! Every piece has one outline without holes. A piece with an island or a lake inside is
//! parted until none has.

use crate::drain::{Along, Drain};
use crate::given::*;
use crate::mesh::Mesh;
use crate::sheet::{NONE, Sheet};
use base::*;
use planet::Water;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub(crate) struct Pieces {
    /// The piece of each triangle; [`NONE`] beyond the region.
    pub of: Vec<u32>,
    pub lists: Vec<Vec<u32>>,
}

/// What a triangle is, as far as joining goes: which bank, which rock, how steep, and
/// which water.
type Sort = (u32, u32, u8, u32);

const LEFT: u32 = 0;
const RIGHT: u32 = 1;
const SPRING: u32 = 2;
/// Banks of the sea and the lakes, and of what leaves the sheet, in place of a stream.
const SHORE: u32 = u32::MAX - 1;
const RIM: u32 = u32::MAX - 2;
/// Hollows without an outlet are known by their lowest point.
const HOLLOW: u32 = 1 << 31;

/// Which water covers most of a triangle: 0 none, 1 the sea, 2 and up a lake.
pub(crate) fn water_of(s: &Sheet, t: usize) -> u32 {
    let c = s.triangles[t];
    let Some(wet) = c.iter().map(|v| s.water[*v as usize]).find(|w| *w != Water::Dry) else { return 0 };
    let Some(level) = s.level(wet) else { return 0 };
    let mean = c.iter().map(|v| s.height[*v as usize]).sum::<f64>() / 3.0;
    if mean >= level { return 0; }
    match wet {
        Water::Lake(l) => 2 + l.0,
        _ => 1,
    }
}

pub(crate) fn cut(s: &Sheet, mesh: &Mesh, drain: &Drain, inside: &[bool], chance: Chance) -> Pieces {
    let sorts = sorts(s, mesh, drain);
    let mut c = Cutter {
        s,
        mesh,
        of: vec![NONE; s.triangles.len()],
        lists: Vec::new(),
        marks: vec![0; s.at.len()],
        mark: 0,
        cost: vec![u64::MAX; s.triangles.len()],
        chance,
    };
    c.hillsides(drain, &sorts, inside);
    drop(sorts);
    let first = c.lists.len();
    for p in 0..first { c.settle(p as u32); }
    let (of, lists) = (std::mem::take(&mut c.of), std::mem::take(&mut c.lists));
    let mut j = Joiner::new(s, mesh, drain, of, lists, std::mem::take(&mut c.marks));
    j.run();
    j.done()
}

// ---------------------------------------------------------------- hillsides

fn sorts(s: &Sheet, mesh: &Mesh, d: &Drain) -> Vec<Sort> {
    let n = s.at.len();
    // Streams in stretches between meetings. `stretch` is the one that leaves a point.
    let mut stretch = vec![NONE; n];
    let mut ups = vec![0u8; n];
    let mut main = vec![NONE; n];
    let mut count = 0u32;
    for v in d.order.iter().rev() {
        let v = *v as usize;
        if !d.stream[v] { continue; }
        stretch[v] = if ups[v] == 1 { stretch[main[v] as usize] } else { count += 1; count - 1 };
        let to = d.down[v] as usize;
        ups[to] = ups[to].saturating_add(1);
        if main[to] == NONE || d.m2[v] > d.m2[main[to] as usize] { main[to] = v as u32; }
    }

    // The bank at which the water of each point comes to a stream.
    let mut bank = vec![RIM; n];
    for v in &d.order {
        let v = *v as usize;
        let to = d.down[v];
        bank[v] = if s.is_wet(v) {
            SHORE
        } else if to == NONE {
            if s.ends[v] && !mesh.rim[v] { HOLLOW | v as u32 } else { RIM }
        } else if d.stream[v] {
            stretch[v] * 3 + SPRING
        } else if d.stream[to as usize] {
            stretch[to as usize] * 3 + side_at(s, d, main[to as usize], to as usize, v)
        } else if ups[to as usize] > 0 && !s.is_wet(to as usize) {
            // At the very end of a stream that sinks away.
            stretch[main[to as usize] as usize] * 3 + SPRING
        } else {
            bank[to as usize]
        };
    }

    let mut rank = vec![0u32; n];
    for (i, v) in d.order.iter().enumerate() { rank[*v as usize] = i as u32; }
    (0..s.triangles.len())
        .into_par_iter()
        .map(|t| {
            let water = water_of(s, t);
            if water > 0 { return (0, 0, 0, water); }
            let c = s.triangles[t];
            let side = |k: usize| (c[k], c[(k + 1) % 3]);
            // A triangle turns left, so a stream along one of its sides has it on the left
            // when it runs the same way round.
            let by_side = |river_only: bool| {
                (0..3).find_map(|k| {
                    let (a, b) = side(k);
                    let up = match d.along(s, a, b) {
                        Along::River(up) => up,
                        Along::Stream(up) if !river_only => up,
                        _ => return None,
                    };
                    let st = stretch[up as usize];
                    (st != NONE).then_some(st * 3 + if up == a { LEFT } else { RIGHT })
                })
            };
            let by_point = || {
                c.iter()
                    .filter(|v| !d.stream[**v as usize] && !s.is_wet(**v as usize))
                    .min_by_key(|v| rank[**v as usize])
                    .map(|v| bank[*v as usize])
            };
            let bank = by_side(true).or_else(by_point).or_else(|| by_side(false)).unwrap_or(bank[c[0] as usize]);
            let r = c.map(|v| s.rock[v as usize]);
            let rock = if r[1] == r[2] { r[1] } else { r[0] };
            let slope = mesh.broad_slope[t] as f64;
            let steep = if slope < FLOOR_SLOPE.value { 0 } else if slope < HILL_SLOPE.value { 1 } else { 2 };
            (bank, rock.0, steep, 0)
        })
        .collect()
}

/// On which side of a stream does a point lie that drains into it at `at`?
fn side_at(s: &Sheet, d: &Drain, up: u32, at: usize, point: usize) -> u32 {
    if up == NONE { return SPRING; }
    let c = s.at[at];
    let to = s.at[d.down[at] as usize];
    let from = s.at[up as usize];
    let cross = |a: (i64, i64), b: (i64, i64)| a.0 * b.1 - a.1 * b.0;
    let v = |a: Spot, b: Spot| (b.x as i64 - a.x as i64, b.y as i64 - a.y as i64);
    let (comes, goes, x) = (v(from, c), v(c, to), v(c, s.at[point]));
    let (l1, l2) = (cross(comes, x) > 0, cross(goes, x) > 0);
    // In a bend to the left the left bank is the narrow one.
    let left = if cross(comes, goes) >= 0 { l1 && l2 } else { l1 || l2 };
    if left { LEFT } else { RIGHT }
}

// ---------------------------------------------------------------- cutting

struct Cutter<'a> {
    s: &'a Sheet,
    mesh: &'a Mesh,
    of: Vec<u32>,
    lists: Vec<Vec<u32>>,
    marks: Vec<u32>,
    mark: u32,
    /// Cheapest walk from a seed, while a piece is parted.
    cost: Vec<u64>,
    chance: Chance,
}

/// About how large a piece of such ground should be.
fn wanted_m2(slope: f64, water: u32) -> f64 {
    if water > 0 { return SEA_M2.value; }
    maths::lerp(PLAIN_M2.value, BROKEN_M2.value, maths::ease(FLOOR_SLOPE.value / 2.0, HILL_SLOPE.value * 1.5, slope))
}

/// A piece may grow to so many times the size wanted, and is joined to another while it
/// is smaller than this part of it.
const LARGEST: f64 = 1.7;
const SMALLEST: f64 = 0.6;
/// Slivers below this part of the size wanted go to a neighbour however large that is.
const SLIVER: f64 = 0.08;

impl Cutter<'_> {
    /// Gathers triangles of one sort that lie side by side.
    fn hillsides(&mut self, drain: &Drain, sorts: &[Sort], inside: &[bool]) {
        let mut stack = Vec::new();
        for first in 0..self.of.len() {
            if self.of[first] != NONE || !inside[first] { continue; }
            let p = self.lists.len() as u32;
            let mut list = vec![first as u32];
            self.of[first] = p;
            stack.push(first as u32);
            while let Some(t) = stack.pop() {
                let c = self.s.triangles[t as usize];
                for k in 0..3 {
                    let o = self.mesh.across[t as usize][k];
                    if o == NONE || self.of[o as usize] != NONE || !inside[o as usize] || sorts[o as usize] != sorts[first] { continue; }
                    if sorts[first].3 == 0 && drain.along(self.s, c[k], c[(k + 1) % 3]) != Along::Nothing { continue; }
                    self.of[o as usize] = p;
                    list.push(o);
                    stack.push(o);
                }
            }
            self.lists.push(list);
        }
    }

    fn m2(&self, list: &[u32]) -> f64 { list.iter().map(|t| self.mesh.m2[*t as usize]).sum() }

    /// Parts a piece until each part has a sensible size and no hole.
    fn settle(&mut self, piece: u32) {
        let mut open = vec![piece];
        while let Some(p) = open.pop() {
            let list = std::mem::take(&mut self.lists[p as usize]);
            let m2 = self.m2(&list);
            let water = water_of(self.s, list[0] as usize);
            let slope = list.iter().map(|t| self.mesh.broad_slope[*t as usize] as f64 * self.mesh.m2[*t as usize]).sum::<f64>() / m2.max(1.0);
            let want = wanted_m2(slope, water);
            let seeds = if list.len() > 1 && m2 > want * LARGEST {
                self.seeds(&list, want)
            } else if list.len() > 1 && !self.whole(&list, p) {
                self.far_ends(&list, p)
            } else {
                self.lists[p as usize] = list;
                continue;
            };
            self.part(p, list, &seeds, &mut open);
        }
    }

    /// Has the piece one outline and no hole? Points less sides plus faces is 1 for a disc
    /// and less for every hole.
    fn whole(&mut self, list: &[u32], piece: u32) -> bool {
        self.mark += 1;
        let (mut points, mut half_sides) = (0i64, 0i64);
        for t in list {
            for k in 0..3 {
                let v = self.s.triangles[*t as usize][k] as usize;
                if self.marks[v] != self.mark {
                    self.marks[v] = self.mark;
                    points += 1;
                }
                let o = self.mesh.across[*t as usize][k];
                half_sides += if o != NONE && self.of[o as usize] == piece { 1 } else { 2 };
            }
        }
        2 * points - half_sides + 2 * list.len() as i64 == 2
    }

    /// One triangle in each of some large boxes laid over the piece, whichever luck picks
    /// there. The boxes are forgotten at once, and the seeds are uneven enough that nobody
    /// could draw the boxes from them.
    fn seeds(&mut self, list: &[u32], want: f64) -> Vec<u32> {
        let side_cm = (maths::sqrt(want) * geo::CM_IN_M).max(1.0) as i64;
        let luck = self.chance.why("seed");
        let mut drawn: Vec<(i64, i64, u64, u32)> = list
            .iter()
            .map(|t| {
                let m = self.mesh.middle[*t as usize];
                let key = self.triangle_key(*t);
                ((m.x as i64).div_euclid(side_cm), (m.y as i64).div_euclid(side_cm), luck.who(key).draw(), *t)
            })
            .collect();
        drawn.sort_unstable();
        drawn.dedup_by_key(|d| (d.0, d.1));
        if drawn.len() < 2 { return self.far_ends(list, self.of[list[0] as usize]); }
        drawn.into_iter().map(|d| d.3).collect()
    }

    fn triangle_key(&self, t: u32) -> Key { triangle_key(self.s, t) }

    /// Two triangles about as far from each other as the piece is long, going inside it.
    fn far_ends(&mut self, list: &[u32], piece: u32) -> Vec<u32> {
        let mut end = list[0];
        let mut other = end;
        for _ in 0..2 {
            other = end;
            let reached = self.walk(&[end], piece, None);
            end = reached;
            for t in list { self.cost[*t as usize] = u64::MAX; }
        }
        if end == other { other = if list[0] == end { list[1] } else { list[0] }; }
        let mut ends = vec![end, other];
        ends.sort_unstable();
        ends
    }

    /// Walks outward from seeds over one piece, going over rises at a price. Gives the
    /// triangle reached last. With `owner`, notes for each triangle whose seed came first.
    fn walk(&mut self, seeds: &[u32], piece: u32, mut owner: Option<&mut Vec<(u32, u32)>>) -> u32 {
        let mut heap: BinaryHeap<Reverse<(u64, u32, u32)>> = BinaryHeap::new();
        for (i, t) in seeds.iter().enumerate() {
            self.cost[*t as usize] = 0;
            heap.push(Reverse((0, *t, i as u32)));
        }
        let mut last = seeds[0];
        while let Some(Reverse((far, t, seed))) = heap.pop() {
            // Reached before by a cheaper walk, or taken by another seed.
            if self.cost[t as usize] != far || self.of[t as usize] != piece { continue; }
            last = t;
            if let Some(o) = owner.as_deref_mut() {
                o.push((t, seed));
                // Out of the piece, so that no other seed takes it again.
                self.of[t as usize] = NONE - 1;
            }
            for k in 0..3 {
                let o = self.mesh.across[t as usize][k];
                if o == NONE || self.of[o as usize] != piece { continue; }
                let level = self.mesh.middle[t as usize].far(self.mesh.middle[o as usize]) * geo::CM_IN_M;
                let rise = (self.mean_height(t) - self.mean_height(o)).abs() * geo::CM_IN_M;
                // A metre up or down is worth eight along: borders come to lie on rises.
                let next = far + (level + 8.0 * rise).round().max(1.0) as u64;
                if next < self.cost[o as usize] {
                    self.cost[o as usize] = next;
                    heap.push(Reverse((next, o, seed)));
                }
            }
        }
        last
    }

    fn mean_height(&self, t: u32) -> f64 {
        self.s.triangles[t as usize].iter().map(|v| self.s.height[*v as usize]).sum::<f64>() / 3.0
    }

    /// Gives every triangle of a piece to one of the seeds. The first keeps the number.
    fn part(&mut self, piece: u32, list: Vec<u32>, seeds: &[u32], open: &mut Vec<u32>) {
        let mut owners = Vec::with_capacity(list.len());
        self.walk(seeds, piece, Some(&mut owners));
        let numbers: Vec<u32> = (0..seeds.len()).map(|i| if i == 0 { piece } else { (self.lists.len() + i - 1) as u32 }).collect();
        for _ in 1..seeds.len() { self.lists.push(Vec::new()); }
        for (t, seed) in owners {
            let p = numbers[seed as usize];
            self.of[t as usize] = p;
            self.lists[p as usize].push(t);
        }
        for t in &list { self.cost[*t as usize] = u64::MAX; }
        open.extend(numbers.iter().rev());
    }
}

pub(crate) fn triangle_key(s: &Sheet, t: u32) -> Key {
    let mut k = s.triangles[t as usize].map(|v| s.key[v as usize].0);
    k.sort_unstable();
    Key(k[0]).and(k[1]).and(k[2])
}

// ---------------------------------------------------------------- joining

struct Piece {
    list: Vec<u32>,
    m2: f64,
    /// Sums over the square metres of the piece.
    soil: f64,
    damp: f64,
    slope: f64,
    height: f64,
    rock: u32,
    rock_m2: f64,
    water: u32,
    touch: Vec<Touch>,
}

#[derive(Clone, Copy)]
struct Touch {
    other: u32,
    m: f64,
    stream_m: f64,
    sides: u32,
    river: bool,
}

struct Joiner<'a> {
    s: &'a Sheet,
    of: Vec<u32>,
    pieces: Vec<Piece>,
    /// Itself, or the piece it was joined to.
    into: Vec<u32>,
    marks: Vec<u32>,
    mark: u32,
}

impl<'a> Joiner<'a> {
    fn new(s: &'a Sheet, mesh: &'a Mesh, drain: &Drain, of: Vec<u32>, lists: Vec<Vec<u32>>, mut marks: Vec<u32>) -> Self {
        let pieces: Vec<Piece> = lists
            .into_par_iter()
            .enumerate()
            .map(|(p, list)| {
                let mut a = Piece { list, m2: 0.0, soil: 0.0, damp: 0.0, slope: 0.0, height: 0.0, rock: 0, rock_m2: 0.0, water: 0, touch: Vec::new() };
                a.water = water_of(s, a.list[0] as usize);
                let mut rocks: Vec<(u32, f64)> = Vec::new();
                for t in &a.list {
                    let t = *t as usize;
                    let c = s.triangles[t];
                    let m2 = mesh.m2[t];
                    a.m2 += m2;
                    a.slope += mesh.slope[t] as f64 * m2;
                    for v in c {
                        let v = v as usize;
                        a.soil += s.soil[v] as f64 * m2 / 3.0;
                        a.damp += s.damp[v] as f64 * m2 / 3.0;
                        a.height += s.height[v] * m2 / 3.0;
                        match rocks.iter_mut().find(|r| r.0 == s.rock[v].0) {
                            Some(r) => r.1 += m2 / 3.0,
                            None => rocks.push((s.rock[v].0, m2 / 3.0)),
                        }
                    }
                    for k in 0..3 {
                        let o = mesh.across[t][k];
                        if o == NONE { continue; }
                        let other = of[o as usize];
                        if other == NONE || other == p as u32 { continue; }
                        let (x, y) = (c[k], c[(k + 1) % 3]);
                        let m = s.at[x as usize].far(s.at[y as usize]);
                        let along = drain.along(s, x, y);
                        a.touch.push(Touch {
                            other,
                            m,
                            stream_m: if along == Along::Nothing { 0.0 } else { m },
                            sides: 1,
                            river: matches!(along, Along::River(_)),
                        });
                    }
                }
                rocks.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.cmp(&y.0)));
                if let Some(r) = rocks.first() { (a.rock, a.rock_m2) = *r; }
                gather(&mut a.touch, p as u32);
                a
            })
            .collect();
        marks.fill(0);
        Joiner { s, of, into: (0..pieces.len() as u32).collect(), pieces, marks, mark: 0 }
    }

    fn now(&mut self, p: u32) -> u32 {
        let mut q = p;
        while self.into[q as usize] != q {
            // Halve the way for whoever asks next.
            self.into[q as usize] = self.into[self.into[q as usize] as usize];
            q = self.into[q as usize];
        }
        q
    }

    fn run(&mut self) {
        let mut heap: BinaryHeap<Reverse<(u64, u32)>> =
            self.pieces.iter().enumerate().map(|(i, p)| Reverse((p.m2 as u64, i as u32))).collect();
        while let Some(Reverse((m2, p))) = heap.pop() {
            // Joined to another, or grown since it was put here.
            if self.into[p as usize] != p || self.pieces[p as usize].m2 as u64 != m2 { continue; }
            let want = self.want(p);
            if self.pieces[p as usize].m2 >= want * SMALLEST { continue; }
            let mut touch = std::mem::take(&mut self.pieces[p as usize].touch);
            for t in &mut touch { t.other = self.now(t.other); }
            gather(&mut touch, p);
            let sliver = self.pieces[p as usize].m2 < want * SLIVER;
            let mut likely: Vec<(f64, u32, u32)> = touch
                .iter()
                .filter(|t| !t.river)
                .filter_map(|t| {
                    let (a, b) = (&self.pieces[p as usize], &self.pieces[t.other as usize]);
                    if a.water != b.water { return None; }
                    let both = a.m2 + b.m2;
                    let slope = (a.slope + b.slope) / both;
                    if !sliver && both > wanted_m2(slope, a.water) * LARGEST { return None; }
                    Some((unlike(a, b, t), t.other, t.sides))
                })
                .collect();
            likely.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            self.pieces[p as usize].touch = touch;
            let found = likely.into_iter().find(|(_, o, sides)| self.fits(p, *o, *sides));
            if let Some((_, o, _)) = found {
                let kept = self.join(p, o);
                heap.push(Reverse((self.pieces[kept as usize].m2 as u64, kept)));
            }
        }
    }

    fn want(&self, p: u32) -> f64 {
        let a = &self.pieces[p as usize];
        wanted_m2(a.slope / a.m2.max(1.0), a.water)
    }

    /// Would the two together still have one outline without a hole? They do when they
    /// touch along one unbroken stretch: one more point than sides.
    fn fits(&mut self, a: u32, b: u32, sides: u32) -> bool {
        self.mark += 2;
        let (one, both) = (self.mark - 1, self.mark);
        for t in &self.pieces[a as usize].list {
            for v in self.s.triangles[*t as usize] { self.marks[v as usize] = one; }
        }
        let mut points = 0;
        for t in &self.pieces[b as usize].list {
            for v in self.s.triangles[*t as usize] {
                if self.marks[v as usize] == one {
                    self.marks[v as usize] = both;
                    points += 1;
                }
            }
        }
        points == sides + 1
    }

    fn join(&mut self, a: u32, b: u32) -> u32 {
        let (kept, gone) = if self.pieces[a as usize].list.len() >= self.pieces[b as usize].list.len() { (a, b) } else { (b, a) };
        let empty = Piece { list: Vec::new(), m2: 0.0, soil: 0.0, damp: 0.0, slope: 0.0, height: 0.0, rock: 0, rock_m2: 0.0, water: 0, touch: Vec::new() };
        let g = std::mem::replace(&mut self.pieces[gone as usize], empty);
        self.into[gone as usize] = kept;
        let k = &mut self.pieces[kept as usize];
        k.list.extend(g.list);
        k.m2 += g.m2;
        k.soil += g.soil;
        k.damp += g.damp;
        k.slope += g.slope;
        k.height += g.height;
        if g.rock == k.rock { k.rock_m2 += g.rock_m2 } else if g.rock_m2 > k.rock_m2 { (k.rock, k.rock_m2) = (g.rock, g.rock_m2) }
        k.touch.extend(g.touch);
        let mut touch = std::mem::take(&mut k.touch);
        for t in &mut touch { t.other = self.now(t.other); }
        gather(&mut touch, kept);
        self.pieces[kept as usize].touch = touch;
        kept
    }

    fn done(self) -> Pieces {
        let s = self.s;
        let mut of = self.of;
        let mut lists: Vec<Vec<u32>> = self.pieces.into_iter().map(|p| p.list).filter(|l| !l.is_empty()).collect();
        // Tracts are numbered so that neighbours stand near each other in every table.
        let mut order: Vec<(u64, u32)> = lists
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let n = l.len() as i64;
                let (x, y) = l.iter().fold((0i64, 0i64), |(x, y), t| {
                    let c = s.at[s.triangles[*t as usize][0] as usize];
                    (x + c.x as i64, y + c.y as i64)
                });
                (winding(x / n, y / n), i as u32)
            })
            .collect();
        order.sort_unstable();
        let lists: Vec<Vec<u32>> = order
            .iter()
            .map(|(_, i)| {
                let mut l = std::mem::take(&mut lists[*i as usize]);
                l.sort_unstable();
                l
            })
            .collect();
        for (p, l) in lists.iter().enumerate() {
            for t in l { of[*t as usize] = p as u32; }
        }
        Pieces { of, lists }
    }
}

/// Adds up touches with the same neighbour, and drops those with itself.
fn gather(touch: &mut Vec<Touch>, itself: u32) {
    touch.retain(|t| t.other != itself);
    touch.sort_by_key(|t| t.other);
    touch.dedup_by(|next, first| {
        if next.other != first.other { return false; }
        first.m += next.m;
        first.stream_m += next.stream_m;
        first.sides += next.sides;
        first.river |= next.river;
        true
    });
}

/// How little two neighbours belong together. A long common border speaks for joining, a
/// stream between them against it.
fn unlike(a: &Piece, b: &Piece, t: &Touch) -> f64 {
    let mean = |x: f64, p: &Piece| x / p.m2.max(1.0);
    let far = |x: f64, y: f64| (mean(x, a) - mean(y, b)).abs();
    let round = 4.0 * maths::sqrt(a.m2.min(b.m2)).max(1.0);
    UNLIKE_SOIL.value * (far(a.soil, b.soil) + far(a.damp, b.damp) / 2.0)
        + if a.rock == b.rock { 0.0 } else { UNLIKE_ROCK.value }
        + UNLIKE_SLOPE.value * far(a.slope, b.slope)
        + UNLIKE_HEIGHT.value * far(a.height, b.height) / 1000.0
        + UNLIKE_STREAM.value * t.stream_m / t.m.max(1.0)
        - (t.m / round).min(1.0)
}

/// A number that is near for places that are near: the digits of both, taken in turn.
fn winding(x: i64, y: i64) -> u64 {
    let spread = |v: i64| {
        let mut v = (v + (1 << 31)).clamp(0, u32::MAX as i64) as u64;
        v = (v | (v << 16)) & 0x0000_ffff_0000_ffff;
        v = (v | (v << 8)) & 0x00ff_00ff_00ff_00ff;
        v = (v | (v << 4)) & 0x0f0f_0f0f_0f0f_0f0f;
        v = (v | (v << 2)) & 0x3333_3333_3333_3333;
        (v | (v << 1)) & 0x5555_5555_5555_5555
    };
    spread(x) | (spread(y) << 1)
}
