//! Tunnel mouths, each with the cutting that brings its way down to it.
//!
//! A mouth is not a thing that stands on a hill: it is the end of a groove
//! cut into one. So what is built here is the whole of the groove: the floor
//! the track lies on; its two sides, of battered earth, or of wall below and
//! earth above where the groove is deeper than a bank will stand; the face
//! with the opening in it; the dark a little way in; and the hill closed over
//! the top. Its edge (`outline`) lies on the ground all the way round, so
//! that ground left undrawn inside that edge is filled by what is built here,
//! and no gap shows.
//!
//! It is placed by its course and not by a `Site`, as a bridge is placed by
//! its crossing: the points of the way from the mouth outward, each at the
//! level of the bed the track lies on. The ground is asked for its height.
//!
//! The face follows the year the line was laid: dressed stone in the hills
//! and brick below until 1930, as the viaducts of the same line are; plain
//! concrete until 1980; and after that no face at all, but the tunnel's own
//! tube cut back aslant where it comes out of a green slope.
//!
//! In a mouth's own frame z runs out of the hill along the way, x to the
//! right of one who stands outside and looks in, and y up from the bed.

use glam::Vec3;

use crate::old::colour::{lerp, shade, Rgba};
use crate::old::hash::Seed;
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;

/// What runs through the tunnel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// a railway of two tracks, the only line the simulation lays (`rail_course::WIDTH_M`)
    Rail,
    /// a canal, with a towpath through the tunnel or without. The simulation tunnels no canal
    /// yet (`canals::MAX_CUT_M`), so nothing in the game may draw this until it does.
    Canal { towpath: bool },
}

/// How a mouth is built, by the year its line was laid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// to 1929: a ring of dressed stones under a string course and a parapet, between two piers
    Dressed,
    /// 1930 to 1979: a plain face of poured concrete
    Concrete,
    /// from 1980: no face, the tube cut back aslant where it leaves the slope
    Hood,
}

impl Style {
    pub fn of(built: i32) -> Style {
        match built {
            i32::MIN..=1929 => Style::Dressed,
            1930..=1979 => Style::Concrete,
            _ => Style::Hood,
        }
    }
}

/// A tunnel's mouth and the cutting before it.
#[derive(Clone, Copy, Debug)]
pub struct TunnelMouth<'a> {
    pub way: Way,
    /// the year the line was laid (the simulation keeps it for each link: `rail_course::RailCourse::year`)
    pub built: i32,
    /// it lies in the hills, where they build in stone; brick below (the viewer's `Line::upland`)
    pub upland: bool,
    /// how far the ground is broken rock and not grass, 0 to 1 (as a bank on the high fells is)
    pub fell: f32,
    /// how many times taller than usual the hills are drawn (the viewer's setting `relief`): the
    /// cutting is as much deeper and takes no more ground, as the viewer's banks do
    pub relief: f32,
    /// the way from the mouth outward, each point on the map at the level of the track's bed (a
    /// canal's: of its water). At least two points; the cutting ends where they reach the surface.
    pub course: &'a [Vec3],
    pub detail: Detail,
    pub seed: Seed,
}

/// How far the ground must stand over the bed for a railway's mouth to sit wholly in the hill.
/// (The simulation tunnels under some 37 m of ground, which is drawn 0.055 tall.) Under less, the
/// earth is banked up behind the face to its top.
pub const COVER: f32 = 0.055;

/// How far a side of earth runs out for each unit it climbs, as the viewer's banks do.
pub(crate) const BATTER: f32 = 1.2;
/// The same for the earth over the mouth, which stands steeper: it is short, and a hill that rises
/// behind it would else be scooped out far up.
pub(crate) const BATTER_OVER: f32 = 0.6;
/// The furthest a side of earth runs out: past that a wall at its foot takes what is left.
pub(crate) const REACH: f32 = 0.1;
/// The least a side runs out, where the ground lies at its foot.
pub(crate) const LEAST: f32 = 0.004;
/// How thick a wall is, seen from above.
pub(crate) const THICK: f32 = 0.008;
/// How far apart the points of the cutting are. (The same at every level of detail: its edge is
/// the edge of the hole in the ground, which does not move with the camera.)
pub(crate) const STEP: f32 = 0.03;
/// The cutting ends where the ground lies this little over the bed on both sides.
pub(crate) const DAYLIGHT: f32 = 0.0025;
/// How far in the dark begins. (Near the face: the game looks down into the hill at some 50
/// degrees, and sees through the opening only the ground a little way in. That must be dark, or
/// the track is seen to run on in daylight and nothing says tunnel.)
pub(crate) const DEEP: f32 = 0.007;
/// How far the middle of each of the two tracks lies from the middle of the line.
pub const TRACK: f32 = 0.0115;
/// How far one flat thing stands off another it lies on.
pub(crate) const LAYER: f32 = 0.0007;

/// The measures of a way's opening and of the cutting it stands in.
#[derive(Clone, Copy)]
pub(crate) struct Gauge {
    /// half the floor of the cutting
    floor: f32,
    /// half the opening at its widest, and how high its arch springs from there
    half: f32,
    spring: f32,
    /// the rise of the arch over that
    rise: f32,
    /// how far the foot of the opening is drawn in under its widest (a horseshoe)
    tuck: f32,
    /// the ring of stones round it
    ring: f32,
    /// the top of the face, under its parapet
    face: f32,
    /// how far the wing walls run out as they come down
    wing: f32,
}

impl TunnelMouth<'_> {
    pub(crate) fn style(&self) -> Style {
        match self.way {
            Way::Rail => Style::of(self.built),
            Way::Canal { .. } => Style::Dressed,
        }
    }

    pub(crate) fn gauge(&self) -> Gauge {
        match (self.way, self.style()) {
            (Way::Canal { towpath }, _) => {
                let half = if towpath { 0.0145 } else { 0.0105 };
                Gauge { floor: 0.02, half, spring: 0.005, rise: half * 0.95, tuck: 0.0, ring: 0.0035, face: 0.0275, wing: 0.036 }
            }
            (_, Style::Dressed) => Gauge { floor: 0.036, half: 0.024, spring: 0.02, rise: 0.024, tuck: 0.0022, ring: 0.005, face: 0.054, wing: 0.066 },
            (_, Style::Concrete) => Gauge { floor: 0.036, half: 0.026, spring: 0.028, rise: 0.014, tuck: 0.0, ring: 0.0035, face: 0.051, wing: 0.072 },
            (_, Style::Hood) => Gauge { floor: 0.036, half: 0.025, spring: 0.019, rise: 0.025, tuck: 0.0025, ring: 0.004, face: 0.0, wing: 0.0 },
        }
    }
}

/// One side of the cutting at one of its points.
#[derive(Clone, Copy)]
pub(crate) struct Flank {
    /// how high the wall at its foot stands; none where it is all earth
    wall: f32,
    /// the wall's top at its inner edge and at its outer, where the earth begins
    inner: Vec3,
    outer: Vec3,
    /// where the side meets the ground
    rim: Vec3,
}

/// The cutting at one point of its course.
pub(crate) struct Station {
    at: Vec3,
    /// to the right, looking in
    right: Vec3,
    /// how far from the mouth
    s: f32,
    /// left and right
    sides: [Flank; 2],
}

/// The whole groove: its points from the mouth outward, and the edge of the
/// earth over the mouth, from the left side round to the right.
pub(crate) struct Plan {
    stations: Vec<Station>,
    /// the way out of the hill at the mouth
    out: Vec3,
    /// the top of the face the hill behind leans on
    crest: f32,
    back: [Vec3; 5],
}

/// Climb from `from` along `dir` (a level unit vector) as steeply as earth stands, up or down,
/// until the ground is met: how far that is. No further than `REACH`.
pub(crate) fn climb(from: Vec3, dir: Vec3, batter: f32, ground: &dyn Fn(f32, f32) -> f32) -> f32 {
    // how far the earth is still under the ground (over it, where it runs down to it)
    let short = |d: f32| ground(from.x + dir.x * d, from.z + dir.z * d) - from.y;
    let up = short(0.0) >= 0.0;
    let left = |d: f32| if up { short(d) - d / batter } else { -short(d) - d / batter };
    const PARTS: usize = 40;
    let mut last = (0.0, left(0.0));
    for i in 1..=PARTS {
        let d = REACH * i as f32 / PARTS as f32;
        let now = left(d);
        if now <= 0.0 {
            let t = last.1 / (last.1 - now).max(1e-9);
            return (last.0 + (d - last.0) * t).max(LEAST);
        }
        last = (d, now);
    }
    REACH
}

/// The course's point `s` along it, and the way it runs there.
pub(crate) fn along(course: &[Vec3], s: f32) -> (Vec3, Vec3) {
    let mut gone = 0.0;
    for (i, w) in course.windows(2).enumerate() {
        let flat = Vec3::new(w[1].x - w[0].x, 0.0, w[1].z - w[0].z);
        let len = flat.length();
        if gone + len >= s || i + 2 == course.len() {
            return (w[0].lerp(w[1], ((s - gone) / len.max(1e-6)).clamp(0.0, 1.0)), flat.normalize_or(Vec3::Z));
        }
        gone += len;
    }
    (course[0], Vec3::Z)
}

pub(crate) fn plan(m: &TunnelMouth, ground: &dyn Fn(f32, f32) -> f32) -> Plan {
    let g = m.gauge();
    let batter = BATTER / m.relief.max(1.0);
    // a wall lower than this is no wall: the earth's own slope has climbed as much over its thickness
    let nil = THICK / batter;
    let len: f32 = m.course.windows(2).map(|w| Vec3::new(w[1].x - w[0].x, 0.0, w[1].z - w[0].z).length()).sum();
    // the points: the mouth, the wings' ends, and every STEP
    let mut ss = vec![0.0];
    if g.wing > 0.0 && g.wing < len {
        let n = (g.wing / STEP).ceil();
        ss.extend((1..=n as usize).map(|i| g.wing * i as f32 / n));
    }
    let from = *ss.last().unwrap_or(&0.0);
    let n = ((len - from) / STEP).ceil().max(1.0);
    ss.extend((1..=n as usize).map(|i| from + (len - from) * i as f32 / n));
    let mut stations: Vec<Station> = Vec::with_capacity(ss.len());
    for (i, &s) in ss.iter().enumerate() {
        let (at, d0) = along(m.course, (s - 0.4 * STEP).max(0.0));
        let (_, d1) = along(m.course, (s + 0.4 * STEP).min(len));
        let at = if s > 0.0 { along(m.course, s).0 } else { at };
        let dir = if i == 0 { along(m.course, 0.0).1 } else { (d0 + d1).normalize_or(d0) };
        let right = Vec3::new(dir.z, 0.0, -dir.x);
        // a wing comes down in a straight line; a concrete one stands its full height a little way first
        let t = if g.wing > 0.0 { s / g.wing } else { 1.0 };
        let wing = if m.style() == Style::Concrete { g.face * ((1.0 - t) / 0.72).clamp(0.0, 1.0) } else { g.face * (1.0 - t).max(0.0) };
        let mut open = 0.0f32;
        let sides = [-1.0f32, 1.0].map(|side| {
            let over = right * side;
            let foot = at + over * (g.floor + THICK);
            let deep = ground(foot.x, foot.z) - at.y;
            open = open.max(deep);
            let mut wall = wing.min(deep + 0.004);
            let mut reach = climb(foot + Vec3::Y * wall.max(nil), over, batter, ground);
            if reach >= REACH && m.style() != Style::Hood {
                // deeper than the earth will stand: the wall takes the rest
                let top = foot + over * REACH;
                wall = wall.max(ground(top.x, top.z) - at.y - REACH / batter);
                reach = REACH;
            }
            if wall <= nil {
                wall = 0.0;
            }
            let edge = foot + over * reach;
            Flank { wall, inner: at + over * g.floor + Vec3::Y * wall, outer: foot + Vec3::Y * if wall > 0.0 { wall } else { nil }, rim: Vec3::new(edge.x, ground(edge.x, edge.z), edge.z) }
        });
        stations.push(Station { at, right, s, sides });
        if i > 0 && open <= DAYLIGHT {
            break;
        }
    }
    // where the ground stands well over the face, the edge does not draw in again toward the mouth
    // because the wings are tall there: the earth over them lies back as far as it does further out
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let foot = stations[0].at + stations[0].right * (side * (g.floor + THICK));
        if ground(foot.x, foot.z) - foot.y <= 1.1 * COVER {
            continue;
        }
        let mut wide = 0.0f32;
        for s in stations.iter_mut().rev() {
            wide = wide.max((s.sides[k].rim - s.at).dot(s.right).abs());
            let p = s.at + s.right * (side * wide);
            s.sides[k].rim = Vec3::new(p.x, ground(p.x, p.z), p.z);
        }
    }
    // the hill over the mouth
    let (at, out) = (stations[0].at, along(m.course, 0.0).1);
    let right = stations[0].right;
    let crest = if g.face > 0.0 { g.face } else { nil };
    // (behind the face's thickness; where there is no face, the slope begins at the mouth itself)
    let behind = at - out * if g.face > 0.0 { THICK } else { 0.0 } + Vec3::Y * crest;
    let over = BATTER_OVER / m.relief.max(1.0);
    let met = |x: f32, dir: Vec3| {
        let from = behind + right * x;
        let p = from + dir * climb(from, dir, over, ground);
        Vec3::new(p.x, ground(p.x, p.z), p.z)
    };
    let half = g.floor + THICK;
    // a corner lies as far back as the earth runs there, and no further aside than the cutting's own
    // edge at the mouth, so that the hole narrows as it goes round behind
    let corner = |side: f32| {
        let rim = stations[0].sides[if side < 0.0 { 0 } else { 1 }].rim;
        let edge = (rim - at).dot(right).abs() - half;
        let dir = (right * side - out).normalize();
        let k = climb(behind + right * (half * side), dir, over, ground) * std::f32::consts::FRAC_1_SQRT_2;
        // (where the hill climbs that way too it is not followed up to a point)
        let k = k.min(0.85 * (met(half * side, -out) - behind).dot(-out)).max(0.7 * LEAST);
        let p = behind + right * (side * (half + k.min(0.8 * edge))) - out * k;
        Vec3::new(p.x, ground(p.x, p.z), p.z)
    };
    let back = [corner(-1.0), met(-half, -out), met(0.0, -out), met(half, -out), corner(1.0)];
    Plan { stations, out, crest, back }
}

/// The edge of the hole a mouth and its cutting stand in, on the ground: from the cutting's far
/// end up its left side, round behind the mouth, and down its right side to the far end again.
/// Its first point and its last are joined by the line where the track comes out on the surface.
/// The ground must not be drawn inside it. It is the same at every level of detail.
pub fn outline(m: &TunnelMouth, ground: &dyn Fn(f32, f32) -> f32) -> Vec<Vec3> {
    edge(&plan(m, ground))
}

pub(crate) fn edge(p: &Plan) -> Vec<Vec3> {
    let left = p.stations.iter().rev().map(|s| s.sides[0].rim);
    let right = p.stations.iter().map(|s| s.sides[1].rim);
    left.chain(p.back).chain(right).collect()
}

/// The opening's edge from its right foot over the crown to its left foot, drawn out by `out`.
pub(crate) fn opening(g: &Gauge, segs: usize, out: f32) -> Vec<(f32, f32)> {
    let mut v = vec![(g.half - g.tuck + out, 0.0)];
    for i in 0..=segs {
        let a = std::f32::consts::PI * i as f32 / segs as f32;
        v.push(((g.half + out) * a.cos(), g.spring + (g.rise + out) * a.sin()));
    }
    v.push((-(g.half - g.tuck + out), 0.0));
    v
}

/// A hill for a sheet or a test to put a mouth in: plain ground that rises from a level valley.
#[derive(Clone, Copy, Debug)]
pub struct Hill {
    /// how high the ground stands over the bed at the mouth
    pub depth: f32,
    /// how steeply it rises into the hill, and toward the right, looking in
    pub along: f32,
    pub across: f32,
    /// how high the valley's floor stands over the bed at the mouth
    pub foot: f32,
}

impl Hill {
    /// The height of the ground `x` to the right of the mouth and `z` out from it, over its bed.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        (self.depth - self.along * z + self.across * x).max(self.foot)
    }

    /// The way from the mouth to where it comes out in the valley, straight, over the bed at the mouth.
    pub fn course(&self) -> [Vec3; 2] {
        // (as far as the ground's higher side comes down to the valley)
        let far = ((self.depth - self.foot + self.across.abs() * 0.05) / self.along.max(1e-3)).min(0.6) + 0.01;
        [Vec3::ZERO, Vec3::new(0.0, self.foot, far)]
    }
}

/// The colours a mouth is built in. The game looks down on it, so that what is seen of it from the
/// distance it is played from is the tops of its walls: they are of the wall's own stuff, and it is
/// by them that brick, stone and concrete are told apart.
pub(crate) struct Fabric {
    wall: Rgba,
    /// the tops of the walls, the parapet's and the piers'
    trim: Rgba,
    ring: Rgba,
    /// the keystone and the string course
    key: Rgba,
}

/// A tunnel's mouth at the end of its cutting (see the head of this file).
///
/// From far off: the groove, its walls, the pale face and the dark opening.
/// At the distance the game is played from: the ring round the opening, the
/// parapet, the piers, the coping of the walls, and bare earth low on the
/// sides where grass has not taken. Close to: the ring's stones one by one
/// with their keystone, drains beside the track, the walls' buttresses, and a
/// fence along the top.
pub fn tunnel_mouth(solid: &mut MeshBuf, flat: &mut MeshBuf, m: &TunnelMouth, ground: &dyn Fn(f32, f32) -> f32, pal: &Palette) {
    let (far, near) = (m.detail == Detail::Far, m.detail == Detail::Near);
    let (g, p, style) = (m.gauge(), plan(m, ground), m.style());
    let (stone, brick, concrete) = (*pal.rail.stone, *pal.rail.viaduct_brick, *pal.modern.concrete);
    let f = match style {
        // (the hills' stone goes dark with the smoke)
        Style::Dressed if m.upland => Fabric { wall: shade(stone, 0.5), trim: shade(stone, 0.32), ring: shade(stone, 0.78), key: stone },
        Style::Dressed => Fabric { wall: brick, trim: shade(brick, 0.94), ring: shade(brick, 0.86), key: stone },
        _ => Fabric { wall: shade(concrete, 1.08), trim: shade(concrete, 1.24), ring: shade(concrete, 0.94), key: concrete },
    };
    floor(flat, m, &g, &p, pal);
    for w in p.stations.windows(2) {
        for side in 0..2 {
            flank(solid, m, &f, &w[0], &w[1], side, pal);
        }
    }
    tail(solid, m, &g, &p, pal);
    hill(solid, m, &g, &f, &p, pal);
    let (o, right, out) = (p.stations[0].at, p.stations[0].right, p.out);
    let at = |x: f32, y: f32, z: f32| o + right * x + Vec3::Y * y + out * z;
    if style == Style::Hood {
        hood(solid, m, &g, &f, &at, right, out, pal);
    } else {
        face(solid, m, &g, &f, &p, &at, pal);
    }
    if far {
        return;
    }
    // the turf laps over the edge of the ground
    let rim = edge(&p);
    let mid = rim.iter().sum::<Vec3>() / rim.len() as f32;
    let turf = shade(earth(m, pal, Vec3::Y, 0.0), 0.97);
    let away: Vec<Vec3> = (0..rim.len())
        .map(|i| {
            let d = rim[(i + 1).min(rim.len() - 1)] - rim[i.saturating_sub(1)];
            let n = Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::X);
            if n.dot(rim[i] - mid) < 0.0 { -n } else { n }
        })
        .collect();
    let lap = |i: usize| {
        let q = rim[i] + away[i] * 0.005;
        Vec3::new(q.x, ground(q.x, q.z) - 0.0012, q.z)
    };
    for i in 0..rim.len() - 1 {
        let up = Vec3::Y * 0.0009;
        solid.quad_toward([rim[i] + up, rim[i + 1] + up, lap(i + 1), lap(i)], [turf; 4], Vec3::Y);
    }
    if near {
        // a fence along the top, as every railway's cutting has: posts and a rail
        let timber = *pal.timber.fence;
        let post = |i: usize| rim[i] + away[i] * 0.0015;
        for i in 0..rim.len() {
            solid.beam(post(i) - Vec3::Y * 0.002, post(i) + Vec3::Y * 0.0065, 0.0012, timber);
            if i > 0 {
                solid.beam(post(i - 1) + Vec3::Y * 0.0052, post(i) + Vec3::Y * 0.0052, 0.0008, timber);
            }
        }
    }
}

/// The earth of a side that faces `n`, `bare` of the way from grass to broken ground.
pub(crate) fn earth(m: &TunnelMouth, pal: &Palette, n: Vec3, bare: f32) -> Rgba {
    // (one side in shade, as the viewer has the sides of its banks)
    let dark = n.x - n.z > 0.05;
    let r = &pal.rail;
    let (grass, scree) = if dark { (*r.bank_grass_shade, shade(*r.bank_scree, 0.86)) } else { (*r.bank_grass, *r.bank_scree) };
    lerp(grass, scree, bare.max(m.fell.clamp(0.0, 1.0)))
}

/// What the way lies on between the sides.
pub(crate) fn floor(flat: &mut MeshBuf, m: &TunnelMouth, g: &Gauge, p: &Plan, pal: &Palette) {
    let mut strip = |x0: f32, x1: f32, y: f32, col: Rgba| {
        for w in p.stations.windows(2) {
            let q = |s: &Station, x: f32| s.at + s.right * x + Vec3::Y * y;
            flat.quad_toward([q(&w[0], x0), q(&w[0], x1), q(&w[1], x1), q(&w[1], x0)], [col; 4], Vec3::Y);
        }
    };
    let bed = *pal.rail.bank_top;
    match m.way {
        Way::Rail => {
            strip(-g.floor, g.floor, 0.0, bed);
            if m.detail == Detail::Near {
                for x in [-g.floor + 0.0035, g.floor - 0.0035] {
                    strip(x - 0.0012, x + 0.0012, LAYER, shade(bed, 0.72));
                }
            }
        }
        Way::Canal { .. } => {
            // its water as wide as the viewer draws a canal's, and a towpath either side
            strip(-0.0085, 0.0085, 0.0, *pal.water.river);
            strip(-g.floor, -0.0082, 0.0015, *pal.ground.garden_path);
            strip(0.0082, g.floor, 0.0015, *pal.ground.garden_path);
        }
    }
}

/// One side of the cutting between two of its points: the wall at its foot, if any, and the earth over it.
pub(crate) fn flank(b: &mut MeshBuf, m: &TunnelMouth, f: &Fabric, s0: &Station, s1: &Station, side: usize, pal: &Palette) {
    let (a, c) = (&s0.sides[side], &s1.sides[side]);
    let sign = if side == 0 { -1.0 } else { 1.0 };
    let inward = -s0.right * sign;
    let (far, near) = (m.detail == Detail::Far, m.detail == Detail::Near);
    let walled = a.wall > 0.0 || c.wall > 0.0;
    let foot = |k: &Flank| k.inner - Vec3::Y * k.wall;
    if walled {
        // a little darker at the foot, as a house's wall is
        let low = shade(f.wall, 0.84);
        b.quad_toward([foot(a), foot(c), c.inner, a.inner], [low, low, f.wall, f.wall], inward);
    }
    let bare = 0.7;
    let top = if walled { f.trim } else { earth(m, pal, inward, bare) };
    b.quad_toward([a.inner, c.inner, c.outer, a.outer], [top; 4], inward * 0.3 + Vec3::Y);
    let toward = inward + Vec3::Y;
    if far {
        b.quad_toward([a.outer, c.outer, c.rim, a.rim], [earth(m, pal, inward, 0.4); 4], toward);
    } else {
        // bare below, where the rain washes it, and grass above, the line between them uneven
        let split = |k: &Flank, s: &Station| k.outer.lerp(k.rim, 0.36 + 0.2 * m.seed.pick((s.s * 200.0) as i32 * 2 + side as i32));
        let (q0, q1) = (split(a, s0), split(c, s1));
        b.quad_toward([a.outer, c.outer, q1, q0], [earth(m, pal, inward, bare); 4], toward);
        b.quad_toward([q0, q1, c.rim, a.rim], [earth(m, pal, inward, 0.12); 4], toward);
    }
    if !walled || far {
        return;
    }
    if near && a.wall > 0.004 {
        // the coping stands a little proud of the wall
        let (p0, p1) = (a.inner + inward * 0.0012, c.inner + inward * 0.0012);
        let (l0, l1) = (p0 - Vec3::Y * 0.0022f32.min(a.wall), p1 - Vec3::Y * 0.0022f32.min(c.wall));
        b.quad_toward([l0, l1, p1, p0], [shade(f.trim, 0.94); 4], inward);
        b.quad_toward([a.inner, c.inner, p1, p0], [f.trim; 4], Vec3::Y);
    }
    // a buttress where a tall wall runs on, or the joint between two pours of concrete
    if c.wall > 0.022 {
        let along = (s1.at - s0.at).normalize_or(Vec3::Z);
        let (half, proud, col) = if m.style() == Style::Dressed { (0.0026, 0.003, shade(f.wall, 0.96)) } else { (0.0007, LAYER, shade(f.wall, 0.74)) };
        if m.style() == Style::Dressed || near {
            let h = c.wall - 0.003;
            let (l, r) = (foot(c) - along * half, foot(c) + along * half);
            let (pl, pr) = (l + inward * proud, r + inward * proud);
            let up = Vec3::Y * h;
            b.quad_toward([pl, pr, pr + up, pl + up], [shade(col, 0.88), shade(col, 0.88), col, col], inward);
            if m.style() == Style::Dressed {
                b.quad_toward([l, pl, pl + up, l + up], [shade(col, 0.86); 4], -along);
                b.quad_toward([r, pr, pr + up, r + up], [shade(col, 0.95); 4], along);
                b.quad_toward([pl + up, pr + up, r + up + Vec3::Y * 0.002, l + up + Vec3::Y * 0.002], [f.trim; 4], inward + Vec3::Y);
            }
        }
    }
}

/// The cutting's far end closed, from its floor and sides down into the ground: the land falls
/// away there on one side or the other, and the hole's edge runs straight across, so the end of
/// a side stands over the ground beyond it, or under it.
pub(crate) fn tail(b: &mut MeshBuf, m: &TunnelMouth, g: &Gauge, p: &Plan, pal: &Palette) {
    let Some(s) = p.stations.last() else { return };
    let out = Vec3::new(-s.right.z, 0.0, s.right.x);
    let [l, r] = &s.sides;
    let foot = |x: f32| s.at + s.right * x;
    let line = [l.rim, l.outer, l.inner, foot(-g.floor), foot(g.floor), r.inner, r.outer, r.rim];
    for w in line.windows(2).filter(|w| (w[1] - w[0]).dot(s.right).abs() > 1e-5) {
        for toward in [out, -out] {
            let col = earth(m, pal, toward, 0.3);
            b.quad_toward([w[0] - Vec3::Y * 0.03, w[1] - Vec3::Y * 0.03, w[1], w[0]], [col; 4], toward);
        }
    }
}

/// The hill closed over the mouth, from the top of the face to the ground behind and at both corners.
pub(crate) fn hill(b: &mut MeshBuf, m: &TunnelMouth, g: &Gauge, f: &Fabric, p: &Plan, pal: &Palette) {
    let s = &p.stations[0];
    let half = g.floor + THICK;
    let at = |x: f32, y: f32, z: f32| s.at + s.right * x + Vec3::Y * y + p.out * z;
    let toward = p.out * 0.4 + Vec3::Y;
    let grass = earth(m, pal, p.out, 0.08);
    // the strip from the face's top edge to where the earth begins
    let (y0, z0, z1, col) = if g.face > 0.0 { (g.face, 0.0, -THICK, f.trim) } else { (0.0, THICK, 0.0, grass) };
    b.quad_toward([at(-half, y0, z0), at(half, y0, z0), at(half, p.crest, z1), at(-half, p.crest, z1)], [col; 4], toward);
    let (l, c, r) = (at(-half, p.crest, z1), at(0.0, p.crest, z1), at(half, p.crest, z1));
    for (side, k, from) in [(0usize, 0usize, l), (1, 4, r)] {
        let k0 = &s.sides[side];
        let col = [earth(m, pal, (p.out - s.right * if side == 0 { -1.0 } else { 1.0 }).normalize(), 0.12); 3];
        b.tri_toward([k0.outer, k0.rim, p.back[k]], col, toward);
        if g.face > 0.0 {
            b.tri_toward([k0.outer, p.back[k], from], col, toward);
        }
        b.tri_toward([from, p.back[k], p.back[if side == 0 { 1 } else { 3 }]], col, toward);
    }
    b.quad_toward([l, c, p.back[2], p.back[1]], [grass; 4], toward);
    b.quad_toward([c, r, p.back[3], p.back[2]], [grass; 4], toward);
}

/// How many lengths the arch is drawn in (odd, near enough to see its stones: one is the keystone).
/// A canal's is half the size, and has fewer.
pub(crate) fn arch_segs(way: Way, d: Detail) -> usize {
    match (d, way) {
        (Detail::Far, _) => 4,
        (Detail::Play, Way::Canal { .. }) => 5,
        (Detail::Play, _) => 7,
        (Detail::Near, _) => 11,
    }
}

type At<'a> = &'a dyn Fn(f32, f32, f32) -> Vec3;

/// The tunnel as far as it can be seen into, from `z` of each of the opening's points to `DEEP`
/// behind it, where the dark begins.
pub(crate) fn bore(b: &mut MeshBuf, pts: &[(f32, f32)], z: &dyn Fn(f32) -> f32, mid: f32, at: At, pal: &Palette) {
    let dark = *pal.rail.tunnel_mouth;
    let light = shade(dark, 2.4);
    let centre = at(0.0, mid, 0.0);
    // its floor
    let (r, l) = (pts[0].0, pts[pts.len() - 1].0);
    b.quad_toward([at(l, 0.0, z(0.0)), at(r, 0.0, z(0.0)), at(r, 0.0, z(0.0) - DEEP), at(l, 0.0, z(0.0) - DEEP)], [light, light, dark, dark], Vec3::Y);
    for w in pts.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        let q = [at(x0, y0, z(y0)), at(x1, y1, z(y1)), at(x1, y1, z(y1) - DEEP), at(x0, y0, z(y0) - DEEP)];
        b.quad_toward(q, [light, light, dark, dark], centre - at(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.0));
        b.tri_toward([at(x0, y0, z(y0) - DEEP), at(x1, y1, z(y1) - DEEP), at(0.0, 0.0, z(0.0) - DEEP)], [dark; 3], at(0.0, 0.0, 1.0) - at(0.0, 0.0, 0.0));
    }
}

/// The face across the end of the cutting, with the opening in it.
pub(crate) fn face(b: &mut MeshBuf, m: &TunnelMouth, g: &Gauge, f: &Fabric, p: &Plan, at: At, pal: &Palette) {
    let (far, near) = (m.detail == Detail::Far, m.detail == Detail::Near);
    let dressed = m.style() == Style::Dressed;
    let segs = arch_segs(m.way, m.detail);
    let pts = opening(g, segs, 0.0);
    let n = pts.len();
    let (h, w) = (g.face, g.floor);
    let out = p.out;
    let right = p.stations[0].right;
    let yaw = out.x.atan2(out.z);
    let c = f.wall;
    // the wall: either side of the opening, over its shoulders, and over the arch itself
    for (s, foot, shoulder) in [(1.0f32, pts[0], pts[1]), (-1.0, pts[n - 1], pts[n - 2])] {
        let low = shade(c, 0.84);
        b.quad_toward([at(foot.0, 0.0, 0.0), at(w * s, 0.0, 0.0), at(w * s, g.spring, 0.0), at(shoulder.0, g.spring, 0.0)], [low, low, c, c], out);
        b.quad_toward([at(shoulder.0, g.spring, 0.0), at(w * s, g.spring, 0.0), at(w * s, h, 0.0), at(shoulder.0, h, 0.0)], [c; 4], out);
    }
    for q in pts[1..n - 1].windows(2) {
        b.quad_toward([at(q[0].0, q[0].1, 0.0), at(q[1].0, q[1].1, 0.0), at(q[1].0, h, 0.0), at(q[0].0, h, 0.0)], [c; 4], out);
    }
    if far {
        // from far off the opening is a dark panel
        let dark = *pal.rail.tunnel_mouth;
        for q in pts.windows(2) {
            b.tri_toward([at(q[0].0, q[0].1, 0.0), at(q[1].0, q[1].1, 0.0), at(0.0, 0.0, 0.0)], [dark; 3], out);
        }
        b.block(at(0.0, h, -0.5 * THICK), 2.0 * (w + THICK), THICK, 0.007, yaw, f.trim, Some(f.trim), 0.0);
        return;
    }
    bore(b, &pts, &|_| 0.0, g.spring, at, pal);
    // the ring: cut stones, or a plain band of brick or concrete
    let outer = opening(g, segs, g.ring);
    let proud = if near { 0.0016 } else { 0.0013 };
    for i in 0..n - 1 {
        // (the crown's own stone is the keystone, taller than its neighbours)
        let key = dressed && i == n / 2 - 1;
        let grow = if key { 1.35 } else { 1.0 };
        let (a0, a1) = (pts[i], pts[i + 1]);
        let far_of = |j: usize, a: (f32, f32)| (a.0 + (outer[j].0 - a.0) * grow, a.1 + (outer[j].1 - a.1) * grow);
        let (o0, o1) = (far_of(i, a0), far_of(i + 1, a1));
        let col = if key {
            f.key
        } else if near && dressed {
            shade(f.ring, if i % 2 == 0 { 1.05 } else { 0.93 } + 0.05 * (m.seed.pick(40 + i as i32) - 0.5))
        } else {
            f.ring
        };
        let z = if key { proud + 0.0012 } else { proud };
        b.quad_toward([at(a0.0, a0.1, z), at(a1.0, a1.1, z), at(o1.0, o1.1, z), at(o0.0, o0.1, z)], [col; 4], out);
        // its outer edge and its inner, which catch the light
        let away = right * (o0.0 + o1.0) + Vec3::Y * (o0.1 + o1.1 - 2.0 * g.spring);
        b.quad_toward([at(o0.0, o0.1, 0.0), at(o1.0, o1.1, 0.0), at(o1.0, o1.1, z), at(o0.0, o0.1, z)], [shade(col, 0.9); 4], away);
        b.quad_toward([at(a0.0, a0.1, 0.0), at(a1.0, a1.1, 0.0), at(a1.0, a1.1, z), at(a0.0, a0.1, z)], [shade(col, 0.7); 4], -away);
        if key && near {
            for (a, o) in [(a0, o0), (a1, o1)] {
                b.quad_toward([at(a.0, a.1, proud), at(o.0, o.1, proud), at(o.0, o.1, z), at(a.0, a.1, z)], [shade(col, 0.85); 4], right * a.0);
            }
        }
    }
    let wide = 2.0 * (w + THICK) + 0.003;
    let small = matches!(m.way, Way::Canal { .. });
    let up = if small { 0.0045 } else { 0.007 };
    // the parapet and its coping
    b.block(at(0.0, h, -0.5 * THICK), wide - 0.003, THICK, up, yaw, c, None, 0.0);
    b.block(at(0.0, h + up, -0.5 * THICK), wide, THICK + 0.0028, 0.0019, yaw, f.trim, Some(shade(f.trim, 1.04)), 0.0);
    if !dressed {
        return;
    }
    // the string course under it
    b.block(at(0.0, h - 0.0012, 0.0), 2.0 * w, 0.0032, 0.0022, yaw, f.key, Some(f.key), 0.0);
    if small {
        return;
    }
    // the piers either side, up through the parapet to caps of their own
    for s in [-1.0f32, 1.0] {
        let x = (w - 0.0028) * s;
        b.block(at(x, 0.0, 0.0), 0.0056, 0.0064, h + up + 0.0022, yaw, shade(c, 0.97), None, 0.0);
        b.block(at(x, h + up + 0.0022, 0.0), 0.0078, 0.0084, 0.0024, yaw, f.trim, Some(shade(f.trim, 1.04)), 0.0);
    }
    // some of the first railways' engineers gave a mouth a castle's battlements
    if battlements(m) {
        let step = (2.0 * w - 0.018) / 5.0;
        for i in 0..5 {
            b.block(at((i as f32 - 2.0) * step, h + up + 0.0019, -0.5 * THICK), step * 0.56, THICK, 0.0046, yaw, c, Some(f.trim), 0.0);
        }
    }
}

/// Whether a mouth of the first railways has a castle's battlements: one in three to 1855.
pub(crate) fn battlements(m: &TunnelMouth) -> bool {
    m.way == Way::Rail && m.built <= 1855 && m.seed.pick(9) < 0.34
}

/// The tube of a tunnel of the new century, cut back aslant where it comes out of the slope.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hood(b: &mut MeshBuf, m: &TunnelMouth, g: &Gauge, f: &Fabric, at: At, right: Vec3, out: Vec3, pal: &Palette) {
    let segs = arch_segs(m.way, m.detail);
    let batter = BATTER_OVER / m.relief.max(1.0);
    let (inner, outer) = (opening(g, segs, 0.0), opening(g, segs, g.ring));
    let crown = g.spring + g.rise;
    // its lip leans back from the foot to the crown
    let lip = |y: f32| 0.05 - 0.036 * (y / crown);
    bore(b, &inner, &lip, g.spring, at, pal);
    for i in 0..inner.len() - 1 {
        let (a0, a1, o0, o1) = (inner[i], inner[i + 1], outer[i], outer[i + 1]);
        b.quad_toward([at(a0.0, a0.1, lip(a0.1)), at(a1.0, a1.1, lip(a1.1)), at(o1.0, o1.1, lip(o1.1)), at(o0.0, o0.1, lip(o0.1))], [f.trim; 4], out + Vec3::Y * 0.5);
        // the outside of the tube, back until the slope has covered it
        let root = |y: f32| -(y * batter) - 0.006;
        let mid = (0.5 * (o0.0 + o1.0), 0.5 * (o0.1 + o1.1));
        let away = right * mid.0 + Vec3::Y * (mid.1 - 0.5 * g.spring);
        let k = 0.86 + 0.14 * (mid.1 / crown).clamp(0.0, 1.0);
        b.quad_toward([at(o0.0, o0.1, lip(o0.1)), at(o1.0, o1.1, lip(o1.1)), at(o1.0, o1.1, root(o1.1)), at(o0.0, o0.1, root(o0.1))], [shade(f.wall, k); 4], away);
    }
}
