//! Making a patch ready for the card: its ground laid out by clean zones of ink, equal pieces
//! put together, everything that moves measured, and the heights that others stand on.

use crate::patches::CELLS as SQUARES;
use crate::pieces::{self, AT_WORK_ALL_NIGHT, CLIMBS, CLIMBS_ALONG, GROWS_WITH_HILLS, LIT_BY, Measures, NO_TOP, OF_A_WOOD, SOMEBODY_IN, Thing, snorm};
use board::Thing as Of;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use kit::{Detail, Kit, Piece};
use scene::{GroundMesh, LARGER, Lit, Mover, Patch};
use std::collections::BTreeSet;
use std::sync::Arc;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub(crate) struct GroundPoint { at: [f32; 3], /// And which corner it is, with [`LIFTS`] if it goes up with what stands there, and [`WOODED`] if its tone says how much wood there is.
    up: [i8; 4], wears: [u16; 3], tone: [u8; 2], tract: u32 }
const LIFTS: u8 = 4;
const WOODED: u8 = 8;

/// Equal pieces in one corner of a patch, which are seen or left out together.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Group {
    /// Among the pieces on the card; among the stage's own until the patch is put down.
    pub row: u32,
    pub first: u32,
    pub many: u32,
    /// Measured from the corner of the patch, as tall as life.
    pub middle: Vec3,
    pub round: f32,
    /// How large one of them is, and how large it counts where it is asked how finely it is drawn.
    pub own: f32,
    pub looks: f32,
    pub small_life: bool,
    /// In which quarter of the patch across and down, row by row.
    pub quarter: u8,
    /// Of plants that stand there with all their year: do they shed their leaves, and the month in which they flower.
    pub year: Option<(bool, Option<u8>)>,
    /// Which parts of them are there in these weeks ([`pieces::Shape::part`]).
    pub wears: u8,
}

/// Something that moves, with the sums that say where it is.
pub(crate) struct Going {
    pub rows: Vec<u32>,
    /// What each of them is on its way back, or nothing.
    pub home: Vec<u32>,
    longs: Vec<f32>,
    line: Arc<Vec<[f32; 3]>>,
    /// Metres along the line at each of its points.
    sums: Vec<f32>,
    pace: f32,
    size: f32,
    begins: f32,
    back: bool,
    fades: [bool; 2],
    /// How much dust it raises, and how fast it goes.
    pub dust: f32,
    more: u32,
    pub of: Of,
}

/// Heights of the ground on an even net, for whatever has to stand on it.
pub(crate) struct Tall { cells: Vec<f32> }
const KNOTS: usize = 49;

/// A patch as the card wants it.
pub(crate) struct Ready {
    pub patch: Arc<Patch>,
    pub points: Vec<GroundPoint>,
    pub corners: Vec<u32>,
    pub ground: u32,
    pub things: Vec<Thing>,
    pub groups: Vec<Group>,
    pub owners: Vec<(Of, u32, u8)>,
    pub movers: Vec<Going>,
    pub pools: Vec<Pool>,
    pub tall: Tall,
}

/// Light on the ground round a lamp.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pool { pub at: [f32; 3], pub wide: f32, pub ink: [f32; 3], /// It is what shines out of windows, for whoever is too far off to see those.
    pub windows: bool }

/// On a thread of its own: works out everything about a patch that does not need the card.
pub(crate) fn make_ready(patch: Arc<Patch>, rows: &[Piece], kit: &dyn Kit, measures: &Measures) -> Ready {
    let wide = patch.wide_m.max(1.0);
    let mut ground = Ground::default();
    ground.lay(&patch.ground);
    ground.hem(&patch.ground, wide);
    let land = ground.corners.len() as u32;
    ground.lay(&patch.water);

    let sizes: Vec<pieces::Measure> = used(&patch, rows.len()).into_iter().map(|used| if used.1 { measures.of(kit, &rows[used.0]) } else { Default::default() }).collect();
    let (things, groups, owners) = arrange(&patch, rows, &sizes, wide);
    let movers = patch.movers.iter().filter_map(|m| Going::of(m, rows, &sizes)).collect();
    // From further off no window can be told any more, and a patch that is seen from afar has no lamps of its own. There one house in so
    // many has the light of a lamp over its roof, as large as the house is drawn, so that a town does not go dark.
    const HOUSES_A_LAMP: u32 = 4;
    const WINDOWS_M: f32 = 4.5;
    let from_afar = patch.key.detail == Detail::Far;
    let pools = patch
        .placed
        .iter()
        .filter_map(|p| {
            let piece = rows.get(p.piece as usize)?;
            if let Some((w, ink)) = pieces::lamp(piece) { return Some(Pool { at: p.at, wide: w * p.size[0], ink, windows: false }); }
            if !(p.risen >= 1.0 && pieces::is_lived_in(piece) && chance_at(p.at).is_multiple_of(HOUSES_A_LAMP)) { return None; }
            // Behind the windows of a town that has only candles there is a little light as well, and far up one sees that somebody lives there. What
            // shines is the house: by electric light it is brighter and whiter, and no larger.
            let ink = match p.lit { Lit::Candles => [0.95, 0.58, 0.27], Lit::Oil => pieces::lamp_light(0).1, Lit::Gas => pieces::lamp_light(1).1, Lit::Electric => pieces::lamp_light(2).1 };
            Some(Pool { at: p.at, wide: WINDOWS_M * p.size[0], ink, windows: !from_afar })
        })
        .collect();
    let tall = Tall::of([&patch.ground, &patch.water], wide);
    Ready { points: ground.points, corners: ground.corners, ground: land, things, groups, owners, movers, pools, tall, patch }
}

/// Which of the stage's pieces stand or move in this patch.
fn used(patch: &Patch, rows: usize) -> Vec<(usize, bool)> {
    let mut out: Vec<(usize, bool)> = (0..rows).map(|n| (n, false)).collect();
    for n in patch.placed.iter().map(|p| p.piece).chain(patch.movers.iter().flat_map(|m| m.pieces.iter().chain(&m.home).copied())) {
        if let Some(o) = out.get_mut(n as usize) { o.1 = true; }
    }
    out
}

/// Chance that belongs to a place, so that a house keeps its shade when its patch is made anew.
pub(crate) fn chance_at(at: [f32; 3]) -> u32 {
    let h = (at[0].to_bits().wrapping_mul(0x9E37_79B1)) ^ (at[2].to_bits().wrapping_mul(0x85EB_CA77));
    (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D) >> 24
}

fn arrange(patch: &Patch, rows: &[Piece], sizes: &[pieces::Measure], wide: f32) -> (Vec<Thing>, Vec<Group>, Vec<(Of, u32, u8)>) {
    // A quarter of a patch each way is small enough to leave out what is not in view.
    const CELLS: f32 = 4.0;
    let cell = |at: [f32; 3]| {
        let k = |v: f32| (v / wide * CELLS).clamp(0.0, CELLS - 1.0) as u32;
        k(at[2]) * CELLS as u32 + k(at[0])
    };
    let mut order: Vec<(u32, u32, usize)> =
        patch.placed.iter().enumerate().filter(|(_, p)| (p.piece as usize) < rows.len()).map(|(n, p)| (p.piece, cell(p.at), n)).collect();
    order.sort_unstable();

    // Where one oven of a works is kept hot the men about it are awake as well.
    let all_night: BTreeSet<Of> = patch.placed.iter().filter(|p| rows.get(p.piece as usize).is_some_and(pieces::never_rests)).map(|p| p.of).collect();

    let mut things = Vec::with_capacity(order.len());
    let mut groups: Vec<Group> = Vec::new();
    let mut owners = Vec::with_capacity(order.len());
    let mut last = None;
    for (row, cell, n) in order {
        let p = &patch.placed[n];
        let size = sizes[row as usize];
        let most = p.size[0].max(p.size[1]).max(p.size[2]).max(1e-3);
        let own = size.round.max(size.high) * most;
        let looks = own * pieces::how_fine(&rows[row as usize]);
        let at = Vec3::from_array(p.at);
        if last != Some((row, cell)) {
            last = Some((row, cell));
            groups.push(Group { row, first: things.len() as u32, many: 0, middle: at, round: 0.0, own: 0.0, looks: 0.0, small_life: pieces::is_small_life(&rows[row as usize]), quarter: cell as u8, year: pieces::year(&rows[row as usize]), wears: pieces::ALL });
        }
        if let Some(g) = groups.last_mut() {
            g.many += 1;
            // The lowest and the highest are not known yet; the ball is made whole below.
            g.own = g.own.max(own);
            g.looks = g.looks.max(looks);
        }
        let mut more = chance_at(p.at) << 16;
        if pieces::grows_with_hills(&rows[row as usize]) { more |= GROWS_WITH_HILLS; }
        if p.climbs != 0.0 { more |= if pieces::is_fence(&rows[row as usize]) { CLIMBS_ALONG } else { CLIMBS }; }
        if pieces::is_tree(&rows[row as usize]) { more |= OF_A_WOOD; }
        if pieces::is_lived_in(&rows[row as usize]) && p.risen >= 1.0 { more |= SOMEBODY_IN | (p.lit as u32) << LIT_BY | if all_night.contains(&p.of) { AT_WORK_ALL_NIGHT } else { 0 }; }
        let top = if p.risen >= 1.0 { NO_TOP } else { (size.high * p.size[1] * p.risen.max(0.0)).max(0.05) };
        let k = |v: f32| ((v / wide * SQUARES as f32) as usize).min(SQUARES - 1);
        owners.push((p.of, things.len() as u32, (k(p.at[2]) * SQUARES + k(p.at[0])) as u8));
        things.push(Thing { at: p.at, turn: p.turn, size: p.size, top, slot: 0, tip: p.climbs, more, spare: pieces::year(&rows[row as usize]).and_then(|y| y.1).map_or(0, |m| m as u32 + 1) });
    }
    for g in &mut groups {
        let own = &things[g.first as usize..(g.first + g.many) as usize];
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for t in own { lo = lo.min(Vec3::from_array(t.at)); hi = hi.max(Vec3::from_array(t.at)); }
        g.middle = (lo + hi) * 0.5;
        g.round = (hi - lo).length() * 0.5 + g.own;
    }
    owners.sort_unstable();
    (things, groups, owners)
}

impl Going {
    fn of(m: &Mover, rows: &[Piece], sizes: &[pieces::Measure]) -> Option<Going> {
        let mut sums = Vec::with_capacity(m.line.len());
        let mut long = 0.0;
        for (n, p) in m.line.iter().enumerate() {
            if n > 0 { long += Vec3::from_array(*p).distance(Vec3::from_array(m.line[n - 1])); }
            sums.push(long);
        }
        let used: Vec<u32> = m.pieces.iter().copied().filter(|r| (*r as usize) < rows.len()).collect();
        if long <= 1.0 || used.is_empty() { return None; }
        Some(Going {
            longs: used.iter().map(|r| sizes[*r as usize].long * LARGER * m.larger).collect(),
            home: if m.home.len() == used.len() && m.home.iter().all(|r| (*r as usize) < rows.len()) { m.home.clone() } else { Vec::new() },
            rows: used,
            line: m.line.clone(),
            sums,
            pace: m.metres_a_second,
            size: LARGER * m.larger,
            begins: m.begins,
            back: m.back,
            fades: m.fades,
            dust: m.dust,
            // A carriage carries its own light, brighter than a candle and fainter than a street.
            more: chance_at(m.line[0]) << 16 | SOMEBODY_IN | (Lit::Gas as u32) << LIT_BY,
            of: m.of,
        })
    }

    fn long(&self) -> f32 { self.sums.last().copied().unwrap_or(0.0) }

    fn spot(&self, metres: f32) -> Vec3 {
        let k = self.sums.partition_point(|s| *s <= metres).clamp(1, self.sums.len() - 1);
        let (a, b) = (Vec3::from_array(self.line[k - 1]), Vec3::from_array(self.line[k]));
        let step = (self.sums[k] - self.sums[k - 1]).max(1e-4);
        a.lerp(b, ((metres - self.sums[k - 1]) / step).clamp(0.0, 1.0))
    }

    /// Where each of its pieces is after so many seconds, measured from the corner of the
    /// patch. The first leads and the others follow at their own lengths.
    ///
    /// A long way is cut into stretches with the same train on each. While its engine is
    /// already on the next stretch, its last wagons are still at the end of this one: so
    /// whatever would stand before the beginning stands at the end instead.
    pub fn pace(&self) -> f32 { self.pace.abs() }

    pub fn now(&self, seconds: f64, hills: f32, slot: u32, mut each: impl FnMut(usize, u32, Thing)) {
        let long = self.long() as f64;
        let gone = self.begins as f64 * long + self.pace as f64 * seconds;
        let round = if self.back { 2.0 * long } else { long };
        let head = gone.rem_euclid(round) as f32;
        let (long, round) = (long as f32, round as f32);
        let ahead = if self.pace < 0.0 { -1.0 } else { 1.0 };
        let mut behind = 0.0;
        for (n, row) in self.rows.iter().enumerate() {
            let own = self.longs[n];
            let along = head - ahead * (behind + if n == 0 { 0.0 } else { own * 0.5 });
            behind += if n == 0 { own * 0.5 } else { own };
            let (metres, way) = if self.back {
                let on = along.rem_euclid(round);
                if on <= long { (on, ahead) } else { (round - on, -ahead) }
            } else {
                (along.rem_euclid(long), ahead)
            };
            // Both ends of it stand on the line, so it swings round a bend and leans up a hill.
            let reach = (own * 0.4).min(long * 0.45);
            let (nose, tail) = (self.spot((metres + way * reach).clamp(0.0, long)), self.spot((metres - way * reach).clamp(0.0, long)));
            let mut to = nose - tail;
            if to.x.abs() + to.z.abs() < 1e-3 { to = Vec3::X; }
            let level = (to.x * to.x + to.z * to.z).sqrt();
            // At an end of the way it is as large as it has come out of it, or not yet gone into it.
            let off = [metres, long - metres].into_iter().zip(self.fades).filter(|e| e.1).fold(f32::INFINITY, |a, e| a.min(e.0));
            let there = (off / (own * 0.5).max(1.0)).min(1.0);
            let row = if way == ahead { row } else { self.home.get(n).unwrap_or(row) };
            each(n, *row, Thing {
                at: ((nose + tail) * 0.5).to_array(),
                // Its front looks toward -z, a quarter further round than its x.
                turn: (-to.z).atan2(to.x) - std::f32::consts::FRAC_PI_2,
                size: [self.size * there; 3],
                top: NO_TOP,
                slot,
                tip: (to.y * hills).atan2(level),
                more: self.more,
                spare: 0,
            });
        }
    }
}

// ---------------------------------------------------------------- ground

/// Corners and faces of ground as the card wants them.
#[derive(Default)]
pub(crate) struct Ground { points: Vec<GroundPoint>, pub corners: Vec<u32> }

/// Ground that belongs to no patch, such as the face of a cut.
pub(crate) fn lay_plain(mesh: &GroundMesh) -> Ground {
    let mut out = Ground::default();
    out.lay(mesh);
    out
}

impl Ground {
    pub fn bytes(&self) -> &[u8] { bytemuck::cast_slice(&self.points) }
    pub fn join(&mut self, other: Ground) {
        let first = self.points.len() as u32;
        self.points.extend(other.points);
        self.corners.extend(other.corners.into_iter().map(|c| c + first));
    }

    fn point(mesh: &GroundMesh, n: usize, wears: [u16; 3], corner: u8) -> GroundPoint {
        let face = mesh.faces.get(n).copied().unwrap_or([0.0, 1.0, 0.0]);
        let is = |mark: u16, as_this: u8| if mesh.wears.get(n).is_some_and(|w| w & mark != 0) { as_this } else { 0 };
        GroundPoint {
            at: mesh.points[n],
            up: [snorm(face[0]), snorm(face[1]), snorm(face[2]), (corner | is(GroundMesh::LIFTED, LIFTS) | is(GroundMesh::WOODED, WOODED)) as i8],
            wears,
            tone: mesh.tone.get(n).copied().unwrap_or_default(),
            tract: mesh.tract.get(n).copied().unwrap_or(u32::MAX),
        }
    }

    /// What a point wears: its ink, or the place in the list of its patch.
    fn wear(mesh: &GroundMesh, n: usize) -> u16 {
        mesh.wears.get(n).map_or_else(|| mesh.inks.get(n).copied().unwrap_or_default() as u16, |w| w & !(GroundMesh::LIFTED | GroundMesh::WOODED))
    }

    /// Triangles that wear one thing share their corners. Where two meet, each corner has to know
    /// the other two, so such a triangle gets three of its own.
    fn lay(&mut self, mesh: &GroundMesh) {
        let mut mine = vec![u32::MAX; mesh.points.len()];
        self.corners.reserve(mesh.corners.len());
        for t in mesh.corners.chunks_exact(3) {
            let t = [t[0] as usize, t[1] as usize, t[2] as usize];
            if t.iter().any(|n| *n >= mesh.points.len()) { continue; }
            let wears = t.map(|n| Self::wear(mesh, n));
            if wears[0] == wears[1] && wears[1] == wears[2] {
                for n in t {
                    if mine[n] == u32::MAX {
                        mine[n] = self.points.len() as u32;
                        self.points.push(Self::point(mesh, n, wears, 0));
                    }
                    self.corners.push(mine[n]);
                }
            } else {
                for (k, n) in t.into_iter().enumerate() {
                    self.corners.push(self.points.len() as u32);
                    self.points.push(Self::point(mesh, n, wears, k as u8));
                }
            }
        }
    }

    /// Lets the ground hang down a little along the edge of the patch. A near patch and a far
    /// one do not follow the land equally closely, and through the cracks between them one
    /// would see the sea.
    fn hem(&mut self, mesh: &GroundMesh, wide: f32) {
        let near = 0.02 + wide * 1e-6;
        let edge = |n: usize| {
            let [x, _, z] = mesh.points[n];
            [x.abs() < near, (x - wide).abs() < near, z.abs() < near, (z - wide).abs() < near]
        };
        let down = (wide * 0.012).max(3.0);
        for t in mesh.corners.chunks_exact(3) {
            for k in 0..3 {
                let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
                if a.max(b) >= mesh.points.len() { continue; }
                let (ea, eb) = (edge(a), edge(b));
                if !(0..4).any(|i| ea[i] && eb[i]) { continue; }
                let wears = [a, b, b].map(|n| Self::wear(mesh, n));
                let first = self.points.len() as u32;
                for (n, corner, low) in [(a, 0, false), (b, 1, false), (b, 1, true), (a, 0, true)] {
                    let mut p = Self::point(mesh, n, wears, corner);
                    if low { p.at[1] -= down; }
                    self.points.push(p);
                }
                self.corners.extend([first, first + 3, first + 1, first + 1, first + 3, first + 2]);
            }
        }
    }
}

impl Tall {
    /// The surface one sees, land or water.
    fn of(meshes: [&GroundMesh; 2], wide: f32) -> Tall {
        let step = wide / (KNOTS - 1) as f32;
        let mut cells = vec![f32::MIN; KNOTS * KNOTS];
        for (mesh, t) in meshes.into_iter().flat_map(|m| m.corners.chunks_exact(3).map(move |t| (m, t))) {
            let at = |k: usize| mesh.points.get(t[k] as usize).map(|p| Vec3::new(p[0] / step, p[1], p[2] / step));
            let (Some(a), Some(b), Some(c)) = (at(0), at(1), at(2)) else { continue };
            let whole = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
            if whole.abs() < 1e-9 { continue; }
            let last = (KNOTS - 1) as f32;
            let (x0, x1) = (a.x.min(b.x).min(c.x).ceil().max(0.0), a.x.max(b.x).max(c.x).floor().min(last));
            let (z0, z1) = (a.z.min(b.z).min(c.z).ceil().max(0.0), a.z.max(b.z).max(c.z).floor().min(last));
            let mut z = z0;
            while z <= z1 {
                let mut x = x0;
                while x <= x1 {
                    let u = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / whole;
                    let v = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / whole;
                    if u >= -1e-3 && v >= -1e-3 && u + v <= 1.002 {
                        let y = a.y + (b.y - a.y) * u + (c.y - a.y) * v;
                        let cell = &mut cells[z as usize * KNOTS + x as usize];
                        *cell = cell.max(y);
                    }
                    x += 1.0;
                }
                z += 1.0;
            }
        }
        for c in &mut cells { if *c == f32::MIN { *c = 0.0; } }
        Tall { cells }
    }
    /// The lowest and the highest of a part of the patch, from one corner to the other.
    pub fn of_part(&self, from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
        let last = (KNOTS - 1) as f32;
        let over = |i: usize| (from[i].clamp(0.0, 1.0) * last).floor() as usize..=(to[i].clamp(0.0, 1.0) * last).ceil() as usize;
        over(1).flat_map(|j| over(0).map(move |i| self.cells[j * KNOTS + i])).fold([f32::MAX, f32::MIN], |h, c| [h[0].min(c), h[1].max(c)])
    }
    /// By shares of the way across the patch and down it.
    pub fn at(&self, u: f32, v: f32) -> f32 {
        let last = (KNOTS - 1) as f32;
        let (x, z) = (u.clamp(0.0, 1.0) * last, v.clamp(0.0, 1.0) * last);
        let (i, j) = ((x as usize).min(KNOTS - 2), (z as usize).min(KNOTS - 2));
        let (s, t) = (x - i as f32, z - j as f32);
        let c = |i: usize, j: usize| self.cells[j * KNOTS + i];
        (c(i, j) * (1.0 - s) + c(i + 1, j) * s) * (1.0 - t) + (c(i, j + 1) * (1.0 - s) + c(i + 1, j + 1) * s) * t
    }
}
