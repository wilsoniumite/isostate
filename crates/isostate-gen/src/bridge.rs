//! Bridges that carry roads over rivers.
//!
//! A bridge is placed by its crossing, not by a `Site`: the point where the
//! road meets the middle of the river, the way the road runs, the river's
//! half-width there and its water level. The ground is asked for the height
//! of the bank at each end.

use glam::{Vec2, Vec3};

use crate::colour::{shade, Rgba};
use crate::kit::Detail;
use crate::mesh::MeshBuf;
use crate::palette::Palette;

/// A road's crossing of a river.
#[derive(Clone, Copy, Debug)]
pub struct RoadBridge {
    /// where the road meets the middle of the river, on the map (x, z)
    pub at: Vec2,
    /// the way the road runs, a unit vector on the map
    pub along: Vec2,
    /// half the river's width at the crossing, as the road crosses it: more
    /// than the river's own where the road runs aslant
    pub half: f32,
    /// the height of the water
    pub level: f32,
    /// a main road, which is wider and built in paler stone, rather than a lane
    pub main: bool,
    /// how much of it to draw: from far off the roadway on its arches, each
    /// in three flat lengths; at the distance the game is played from its
    /// parapets and cutwaters, the arches in six; close to a coping on the
    /// parapets and a string course under them
    pub detail: Detail,
}

impl RoadBridge {
    /// How long the bridge is, bank to bank.
    pub fn span(&self) -> f32 {
        2.0 * self.half + 0.035
    }

    /// How many arches carry it: two over a wide river, three over the widest.
    pub fn arches(&self) -> usize {
        if self.span() > 0.2 {
            3
        } else if self.span() > 0.11 {
            2
        } else {
            1
        }
    }

    /// How wide it is over its parapets: a little wider than its road.
    pub fn width(&self) -> f32 {
        if self.main { 0.042 } else { 0.03 }
    }

    /// Half the width of the roadway between the parapets' inner faces.
    pub fn inner_half(&self) -> f32 {
        self.width() * 0.5 - PARAPET.1
    }

    /// How far a ramp runs, as a share of the bridge's length bank to bank.
    pub fn ramp(&self) -> f32 {
        APPROACH / self.span()
    }

    /// The point of the map `t` of the way along the bridge's middle line: 0
    /// at one bank and 1 at the other, below 0 and above 1 on the ramps.
    pub fn point(&self, t: f32) -> Vec2 {
        self.at + self.along * (self.span() * (t - 0.5))
    }

    /// How far along the bridge (as for `point`) a point of the map lies,
    /// measured along its middle line.
    pub fn t_of(&self, p: Vec2) -> f32 {
        (p - self.at).dot(self.along) / self.span() + 0.5
    }

    /// Whether a point of the map lies under the bridge or its ramps, seen from above.
    pub fn holds(&self, p: Vec2) -> bool {
        let t = self.t_of(p);
        (-self.ramp()..=1.0 + self.ramp()).contains(&t) && (p - self.point(t)).length() <= self.width() * 0.5
    }

    /// The height of the roadway as drawn at `t` of the way along the bridge
    /// (`roadway`, straight between its points), or none off its ends.
    pub fn roadway_at(&self, t: f32, ground: &dyn Fn(f32, f32) -> f32) -> Option<f32> {
        let way = self.roadway(ground);
        let (first, last) = (way.first()?, way.last()?);
        if t < first.0 || t > last.0 {
            return None;
        }
        let i = way.partition_point(|p| p.0 < t).clamp(1, way.len() - 1);
        let ((t0, h0), (t1, h1)) = (way[i - 1], way[i]);
        Some(h0 + (h1 - h0) * ((t - t0) / (t1 - t0).max(1e-9)).clamp(0.0, 1.0))
    }

    /// The roadway as it is drawn, from the foot of one ramp to the foot of
    /// the other: the points where its flat lengths meet, in order, each as
    /// how far along the bridge it is (`point`) and the roadway's height
    /// there. Between two of them the roadway is flat from side to side and
    /// straight from one to the next. A cart on the bridge rides this.
    pub fn roadway(&self, ground: &dyn Fn(f32, f32) -> f32) -> Vec<(f32, f32)> {
        let deck = deck(self, ground);
        let mut ts: Vec<f32> = lengths(self, &deck).iter().flat_map(|l| [l.0, l.2]).collect();
        ts.sort_by(f32::total_cmp);
        ts.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        ts.into_iter().map(|t| (t, deck(t))).collect()
    }
}

/// The height of the roadway at `t` of the way along the bridge (as for
/// `RoadBridge::point`): it meets the road on each bank, rises over the
/// water in a hump, and comes down a ramp at each end to just under the
/// road's own surface.
fn deck<'a>(b: &'a RoadBridge, ground: &'a dyn Fn(f32, f32) -> f32) -> impl Fn(f32) -> f32 + 'a {
    let (half, level, along) = (b.half, b.level, b.along);
    let span = b.span();
    let dir = Vec3::new(along.x, 0.0, along.y);
    let centre = Vec3::new(b.at.x, 0.0, b.at.y);
    // the roadway meets the road on each bank and rises over the water
    let road = move |t: f32| {
        let p = centre + dir * (span * (t - 0.5));
        ground(p.x, p.z).max(level) + 0.012
    };
    let ends = (road(0.0).max(level + 0.02), road(1.0).max(level + 0.02));
    let hump = 0.007 + 0.09 * half;
    move |t: f32| {
        if t < 0.0 {
            // the foot of a ramp, just under the road's own surface
            (road(t) - 0.006).min(ends.0)
        } else if t > 1.0 {
            (road(t) - 0.006).min(ends.1)
        } else {
            ends.0 + (ends.1 - ends.0) * t + hump * (std::f32::consts::PI * t).sin()
        }
    }
}

/// How high an arch rises over the water from its springing, given the roadway.
fn rise(b: &RoadBridge, deck: &dyn Fn(f32) -> f32, a: usize) -> f32 {
    let bay = 1.0 / b.arches() as f32;
    let spring = b.level - 0.003;
    (deck((a as f32 + 0.5) * bay) - 0.009 - spring).max(0.006)
}

/// The bridge in lengths along it, each with the height of its underside at
/// either end and whether it is the underside of an arch: a short ramp on
/// each bank, then for each arch an abutment or half a pier, the arch in flat
/// lengths, and half a pier or an abutment. The roadway is drawn over the
/// same lengths, so these are where it bends.
fn lengths(b: &RoadBridge, deck: &dyn Fn(f32) -> f32) -> Vec<(f32, f32, f32, f32, bool)> {
    // the stone goes down below the water, and the arches spring from just under its surface
    let (foot, spring) = (b.level - 0.01, b.level - 0.003);
    let arches = b.arches();
    let arc = if b.detail == Detail::Far { ARC_FAR } else { ARC };
    let bay = 1.0 / arches as f32;
    let reach = 0.4 * bay;
    let mut lengths: Vec<(f32, f32, f32, f32, bool)> = Vec::new();
    // a short ramp on each bank brings the roadway down to the road
    let ramp = b.ramp();
    lengths.push((-ramp, foot, 0.0, foot, false));
    lengths.push((1.0, foot, 1.0 + ramp, foot, false));
    for a in 0..arches {
        let mid = (a as f32 + 0.5) * bay;
        lengths.push((a as f32 * bay, foot, mid - reach, foot, false));
        for k in 0..arc {
            let (u0, u1) = (k as f32 / arc as f32 * std::f32::consts::PI, (k + 1) as f32 / arc as f32 * std::f32::consts::PI);
            lengths.push((mid - reach * u0.cos(), spring + rise(b, deck, a) * u0.sin(), mid - reach * u1.cos(), spring + rise(b, deck, a) * u1.sin(), true));
        }
        lengths.push((mid + reach, foot, (a + 1) as f32 * bay, foot, false));
    }
    lengths
}

/// How high a parapet stands above the roadway, and how thick it is.
const PARAPET: (f32, f32) = (0.007, 0.0035);
/// How many flat lengths an arch is drawn in: from the play distance and nearer, and from far off.
const ARC: usize = 6;
const ARC_FAR: usize = 3;
/// How far the ramp at each end runs back along the road from the bank.
pub const APPROACH: f32 = 0.02;

/// A stone bridge carrying a road over a river: a hump-backed roadway
/// between parapets, on a round arch (two or three over a wide river) that
/// is open from face to face, so the water shows through it; where there is
/// more than one arch the piers between them have cutwaters. `ground` gives
/// the height of the land at a map point (x, z).
pub fn road_bridge(solid: &mut MeshBuf, b: &RoadBridge, ground: &dyn Fn(f32, f32) -> f32, pal: &Palette) {
    crate::tally::note("road bridge", || vec![if b.main { "a main road's".into() } else { "a lane's".into() }]);
    let (level, along) = (b.level, b.along);
    let stone = if b.main { *pal.bridges.road_stone } else { *pal.bridges.lane_stone };
    let under = *pal.bridges.arch_shadow;
    let roadway = if b.main { *pal.ground.road_gravel } else { *pal.ground.lane_dust };
    let span = b.span();
    let dir = Vec3::new(along.x, 0.0, along.y);
    let side = Vec3::new(-along.y, 0.0, along.x);
    let centre = Vec3::new(b.at.x, 0.0, b.at.y);
    // a point of the bridge: `t` of the way along it, `out` to one side of its middle line, at a height
    let at = |t: f32, out: f32, y: f32| {
        let p = centre + dir * (span * (t - 0.5)) + side * out;
        Vec3::new(p.x, y, p.z)
    };
    // the roadway's height along it (`deck`, which a cart on the bridge reads too)
    let deck = deck(b, ground);
    // the stone goes down below the water, and the arches spring from just under its surface
    let (foot, spring) = (level - 0.01, level - 0.003);

    // the bridge in lengths along it, each with the height of its underside at either end (`lengths`)
    let arches = b.arches();
    let (far, near) = (b.detail == Detail::Far, b.detail == Detail::Near);
    let bay = 1.0 / arches as f32;
    let rise = |a: usize| rise(b, &deck, a);
    let lengths = lengths(b, &deck);
    let ramp = b.ramp();

    let (edge, inner) = (b.width() * 0.5, b.inner_half());
    for &(t0, low0, t1, low1, arch) in &lengths {
        let (d0, d1) = (deck(t0), deck(t1));
        // the parapets run down to nothing at the foot of each ramp
        let parapet = |t: f32| if (0.0..=1.0).contains(&t) && !far { PARAPET.0 } else { 0.0 };
        let (top0, top1) = (d0 + parapet(t0), d1 + parapet(t1));
        // the roadway, in the road's own gravel or dust
        solid.quad(at(t0, inner, d0), at(t1, inner, d1), at(t1, -inner, d1), at(t0, -inner, d0), roadway);
        // each face from the underside to the top of the parapet, then the parapet's top and its inner side
        let lit = shade(stone, 1.0);
        let shaded = shade(stone, 0.94);
        solid.quad(at(t0, edge, low0), at(t1, edge, low1), at(t1, edge, top1), at(t0, edge, top0), lit);
        solid.quad(at(t1, -edge, low1), at(t0, -edge, low0), at(t0, -edge, top0), at(t1, -edge, top1), shaded);
        if !far {
            solid.quad(at(t0, inner, top0), at(t0, edge, top0), at(t1, edge, top1), at(t1, inner, top1), shade(stone, 1.06));
            solid.quad(at(t0, -edge, top0), at(t0, -inner, top0), at(t1, -inner, top1), at(t1, -edge, top1), shade(stone, 1.06));
            upright(solid, at(t1, inner, d1), at(t0, inner, d0), at(t0, inner, top0), at(t1, inner, top1), shaded);
            upright(solid, at(t0, -inner, d0), at(t1, -inner, d1), at(t1, -inner, top1), at(t0, -inner, top0), lit);
        }
        if near && (0.0..=1.0).contains(&t0) && (0.0..=1.0).contains(&t1) {
            // the coping that oversails each parapet, and the string course at the roadway's height
            let (lip, out) = (0.0009, edge + 0.0007);
            let cope = shade(stone, 1.12);
            solid.quad(at(t0, out, top0), at(t1, out, top1), at(t1, out, top1 + lip), at(t0, out, top0 + lip), shade(cope, 0.9));
            solid.quad(at(t1, -out, top1), at(t0, -out, top0), at(t0, -out, top0 + lip), at(t1, -out, top1 + lip), shade(cope, 0.86));
            solid.quad(at(t0, out, d0 - 0.0008), at(t1, out, d1 - 0.0008), at(t1, out, d1 + 0.0006), at(t0, out, d0 + 0.0006), shade(cope, 0.94));
            solid.quad(at(t1, -out, d1 - 0.0008), at(t0, -out, d0 - 0.0008), at(t0, -out, d0 + 0.0006), at(t1, -out, d1 + 0.0006), shade(cope, 0.9));
            solid.quad(at(t0, inner - 0.0006, top0 + lip), at(t0, out, top0 + lip), at(t1, out, top1 + lip), at(t1, inner - 0.0006, top1 + lip), cope);
            solid.quad(at(t0, -out, top0 + lip), at(t0, -inner + 0.0006, top0 + lip), at(t1, -inner + 0.0006, top1 + lip), at(t1, -out, top1 + lip), cope);
        }
        if arch {
            // the underside of the arch, in shadow
            solid.quad(at(t0, edge, low0), at(t0, -edge, low0), at(t1, -edge, low1), at(t1, edge, low1), under);
        }
    }
    // the two ends, under the feet of the ramps
    let (t0, t1) = (-ramp, 1.0 + ramp);
    let (d0, d1) = (deck(t0), deck(t1));
    solid.quad(at(t0, -edge, foot), at(t0, edge, foot), at(t0, edge, d0), at(t0, -edge, d0), shade(stone, 0.9));
    solid.quad(at(t1, edge, foot), at(t1, -edge, foot), at(t1, -edge, d1), at(t1, edge, d1), shade(stone, 0.9));
    // a cutwater on each face of every pier between two arches: a wedge of stone with a sloping top
    let nose = if b.main { 0.008 } else { 0.006 };
    for a in 1..if far { 1 } else { arches } {
        let t = a as f32 * bay;
        let w = 0.085 * bay;
        let top = spring + 0.5 * rise(a).min(rise(a - 1));
        for s in [-1.0f32, 1.0] {
            let (l, r, tip) = (if s > 0.0 { t - w } else { t + w }, if s > 0.0 { t + w } else { t - w }, s * (edge + nose));
            // seen from outside its face: the left flank, the right flank and the cap
            solid.quad(at(l, s * edge, foot), at(t, tip, foot), at(t, tip, top), at(l, s * edge, top + 0.006), stone);
            solid.quad(at(t, tip, foot), at(r, s * edge, foot), at(r, s * edge, top + 0.006), at(t, tip, top), shade(stone, 0.92));
            solid.tri(at(l, s * edge, top + 0.006), at(t, tip, top), at(r, s * edge, top + 0.006), shade(stone, 1.05));
        }
    }
}

/// A footbridge's planks: how wide they lie, and how thick; how high its middle stands over the
/// water, and how high its handrails over the planks.
const FOOT_WIDE: f32 = 0.013;
const FOOT_THICK: f32 = 0.0018;
const FOOT_CLEAR: f32 = 0.013;
const FOOT_RAIL: f32 = 0.005;

/// A timber footbridge carrying a path over a canal, where `road_bridge` would carry a road: planks
/// from bank to bank in a low bow a boat passes under, with a handrail either side from the play
/// distance and nearer. Of `b` it reads all but `main`.
pub fn foot_bridge(solid: &mut MeshBuf, b: &RoadBridge, ground: &dyn Fn(f32, f32) -> f32, pal: &Palette) {
    crate::tally::note("footbridge", Vec::new);
    let wood = *pal.timber.planks;
    // (from a little way back on either bank)
    let reach = b.half + 0.01;
    let side = Vec3::new(-b.along.y, 0.0, b.along.x);
    let bank = |s: f32| {
        let p = b.at + b.along * (reach * s);
        ground(p.x, p.y).max(b.level) + 0.0015
    };
    let (h0, h1) = (bank(-1.0), bank(1.0));
    let bow = (b.level + FOOT_CLEAR - 0.5 * (h0 + h1)).max(0.004);
    let at = |t: f32, out: f32, up: f32| {
        let p = b.at + b.along * (reach * (2.0 * t - 1.0));
        Vec3::new(p.x, h0 + (h1 - h0) * t + bow * 4.0 * t * (1.0 - t) + up, p.y) + side * out
    };
    let e = 0.5 * FOOT_WIDE;
    // (no finer than the play level's grain, `scale::faults`)
    let rail = if b.detail == Detail::Near { 0.0011 } else { 0.0013 };
    let n = if b.detail == Detail::Far { 2 } else { 6 };
    for i in 0..n {
        let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        solid.quad(at(t0, e, 0.0), at(t1, e, 0.0), at(t1, -e, 0.0), at(t0, -e, 0.0), shade(wood, if i % 2 == 0 { 1.0 } else { 0.95 }));
        solid.quad(at(t0, e, -FOOT_THICK), at(t1, e, -FOOT_THICK), at(t1, e, 0.0), at(t0, e, 0.0), shade(wood, 0.85));
        solid.quad(at(t1, -e, -FOOT_THICK), at(t0, -e, -FOOT_THICK), at(t0, -e, 0.0), at(t1, -e, 0.0), shade(wood, 0.8));
        if b.detail != Detail::Far {
            for s in [e, -e] {
                solid.beam(at(t0, s, FOOT_RAIL), at(t1, s, FOOT_RAIL), rail, shade(wood, 0.9));
                if i > 0 {
                    solid.beam(at(t0, s, -FOOT_THICK), at(t0, s, FOOT_RAIL), rail, shade(wood, 0.8));
                }
            }
        }
    }
}

/// A road carried over standing water where it cannot go round (the drowned
/// mouth of a river, a creek, and on the new land a lake or a tideway): a
/// long, low bridge of stone from one dry bank to the other (Lexi 117,
/// "Bridges in water don't seem to grab an actual bridge model"). Where it
/// runs and how high is found by the viewer (`network::causeways`), which a
/// cart on it rides too: its roadway is level, at `top`, the whole way. It
/// may bend where the road does, at a mitre.
#[derive(Clone, Debug)]
pub struct WaterBridge {
    /// the line it runs along on the map (x, z), from one end to the other: a little onto the dry
    /// ground at each, and straight between two points
    pub path: Vec<Vec2>,
    /// the height of its roadway
    pub top: f32,
    /// the height of the water under it
    pub level: f32,
    /// a main road, which is wider, rather than a lane
    pub main: bool,
    /// how much of it to draw: from far off its faces and arches, the arches
    /// in three flat lengths; nearer its parapets and the cutwaters of its piers
    pub detail: Detail,
}

/// How long each bay of a bridge over water is, pier to pier, near enough
/// (`WaterBridge::arches` makes them even), and the length of solid stone at
/// each end, where it stands on the bank.
pub const WATER_BAY: f32 = 0.05;
pub const WATER_ABUTMENT: f32 = 0.012;
/// The least length a bridge over water is cut into where its line bends (`WaterBridge::lengths`).
const SLIVER: f32 = 0.0015;

impl WaterBridge {
    /// How long it is, end to end along its line.
    pub fn length(&self) -> f32 {
        self.path.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// How wide it is over its parapets: the width the road's causeway had.
    pub fn width(&self) -> f32 {
        if self.main { 0.046 } else { 0.034 }
    }

    /// How many arches carry it between its two ends: one to a bay, and none
    /// where it is too short for one, a solid length of stone.
    pub fn arches(&self) -> usize {
        let open = self.length() - 2.0 * WATER_ABUTMENT;
        if open < 0.6 * WATER_BAY { 0 } else { (open / WATER_BAY).round().max(1.0) as usize }
    }

    /// How long each bay is, pier to pier.
    fn bay(&self) -> f32 {
        (self.length() - 2.0 * WATER_ABUTMENT) / self.arches().max(1) as f32
    }

    /// The bridge in lengths along it, each as how far along its line it
    /// starts and ends, the height of its underside at either end, and
    /// whether it is the underside of an arch: an abutment at each end, then
    /// for each arch half a pier, the arch, and half a pier. Each is cut
    /// again where the line bends, so that every length is straight.
    fn lengths(&self) -> Vec<(f32, f32, f32, f32, bool)> {
        let (len, arches) = (self.length(), self.arches());
        let foot = self.level - 0.02;
        let mut out = Vec::new();
        if arches == 0 {
            out.push((0.0, foot, len, foot, false));
        } else {
            let spring = self.level - 0.003;
            let rise = (self.top - 0.005 - spring).max(0.004);
            let arc = if self.detail == Detail::Far { ARC_FAR } else { ARC };
            let bay = self.bay();
            let reach = 0.4 * bay;
            out.push((0.0, foot, WATER_ABUTMENT, foot, false));
            for a in 0..arches {
                let mid = WATER_ABUTMENT + (a as f32 + 0.5) * bay;
                out.push((mid - 0.5 * bay, foot, mid - reach, foot, false));
                for k in 0..arc {
                    let (u0, u1) = (k as f32 / arc as f32 * std::f32::consts::PI, (k + 1) as f32 / arc as f32 * std::f32::consts::PI);
                    out.push((mid - reach * u0.cos(), spring + rise * u0.sin(), mid - reach * u1.cos(), spring + rise * u1.sin(), true));
                }
                out.push((mid + reach, foot, mid + 0.5 * bay, foot, false));
            }
            out.push((len - WATER_ABUTMENT, foot, len, foot, false));
        }
        // cut where the line bends, but for a bend just beside a joint already, which would leave a
        // sliver finer than the game draws (the length crosses the bend by a hair, and is straight)
        let bends: Vec<f32> = self.path.windows(2).scan(0.0, |s, w| { *s += w[0].distance(w[1]); Some(*s) }).collect();
        let mut cut = Vec::new();
        for (s0, l0, s1, l1, arch) in out {
            let mut from = (s0, l0);
            for &b in bends.iter().filter(|&&b| b > s0 + SLIVER && b < s1 - SLIVER) {
                let l = l0 + (l1 - l0) * (b - s0) / (s1 - s0);
                cut.push((from.0, from.1, b, l, arch));
                from = (b, l);
            }
            cut.push((from.0, from.1, s1, l1, arch));
        }
        cut
    }

    /// A point of the bridge: `s` along its line from its start, `out` to its left (its side's
    /// mitre where the line bends, so that the faces of two straight lengths meet), at a height.
    fn at(&self, s: f32, out: f32, y: f32) -> Vec3 {
        let p = &self.path;
        let normal = |i: usize| {
            let d = (p[i + 1] - p[i]).normalize_or(Vec2::X);
            Vec2::new(-d.y, d.x)
        };
        // the side at a point of the line: the mitre of the two lengths that meet there
        let mitre = |i: usize| {
            if i == 0 {
                return normal(0);
            }
            if i + 1 == p.len() {
                return normal(i - 1);
            }
            let (n0, n1) = (normal(i - 1), normal(i));
            (n0 + n1) / (1.0 + n0.dot(n1)).max(0.2)
        };
        let mut s = s;
        for i in 0..p.len() - 1 {
            let l = p[i].distance(p[i + 1]);
            if s <= l + 1e-6 || i + 2 == p.len() {
                let u = if l > 1e-9 { (s / l).clamp(0.0, 1.0) } else { 0.0 };
                let q = (p[i] + mitre(i) * out).lerp(p[i + 1] + mitre(i + 1) * out, u);
                return Vec3::new(q.x, y, q.y);
            }
            s -= l;
        }
        Vec3::new(p[0].x, y, p[0].y)
    }
}

/// A bridge over standing water (`WaterBridge`): a level roadway between low
/// parapets on a row of low arches, open from face to face so that the water
/// shows through, on piers with a cutwater on each face; solid stone at each
/// end, where it meets the bank. In the causeway's own stone, a little darker
/// than a river bridge's.
pub fn water_bridge(solid: &mut MeshBuf, b: &WaterBridge, pal: &Palette) {
    crate::tally::note("bridge over water", || vec![if b.main { "a main road's".into() } else { "a lane's".into() }]);
    let len = b.length();
    if b.path.len() < 2 || len < 1e-4 {
        return;
    }
    let at = |s: f32, out: f32, y: f32| b.at(s, out, y);
    let stone = *pal.bridges.causeway;
    let under = *pal.bridges.arch_shadow;
    let roadway = if b.main { *pal.ground.road_gravel } else { *pal.ground.lane_dust };
    let far = b.detail == Detail::Far;
    let (edge, top) = (b.width() * 0.5, b.top);
    let inner = if far { edge } else { edge - PARAPET.1 };
    let crest = if far { top } else { top + PARAPET.0 };
    // the roadway, level from end to end, and the parapets' tops and inner sides, a straight length at a time
    let mut ends = vec![0.0];
    ends.extend(b.path.windows(2).scan(0.0, |s, w| { *s += w[0].distance(w[1]); Some(*s) }));
    for w in ends.windows(2) {
        let (s0, s1) = (w[0], w[1]);
        if s1 - s0 < 1e-6 {
            continue;
        }
        solid.quad(at(s0, inner, top), at(s1, inner, top), at(s1, -inner, top), at(s0, -inner, top), roadway);
        if !far {
            solid.quad(at(s0, inner, crest), at(s0, edge, crest), at(s1, edge, crest), at(s1, inner, crest), shade(stone, 1.06));
            solid.quad(at(s0, -edge, crest), at(s0, -inner, crest), at(s1, -inner, crest), at(s1, -edge, crest), shade(stone, 1.06));
            solid.quad(at(s1, inner, top), at(s0, inner, top), at(s0, inner, crest), at(s1, inner, crest), shade(stone, 0.94));
            solid.quad(at(s0, -inner, top), at(s1, -inner, top), at(s1, -inner, crest), at(s0, -inner, crest), stone);
        }
    }
    // each face from the underside to the top of the parapet, length by length, and the underside of each arch
    for &(s0, low0, s1, low1, arch) in &b.lengths() {
        solid.quad(at(s0, edge, low0), at(s1, edge, low1), at(s1, edge, crest), at(s0, edge, crest), stone);
        solid.quad(at(s1, -edge, low1), at(s0, -edge, low0), at(s0, -edge, crest), at(s1, -edge, crest), shade(stone, 0.9));
        if arch {
            solid.quad(at(s0, edge, low0), at(s0, -edge, low0), at(s1, -edge, low1), at(s1, edge, low1), under);
        }
    }
    // the two ends, from below the water to the roadway, and the parapets' ends over it
    let foot = b.level - 0.02;
    solid.quad(at(0.0, -edge, foot), at(0.0, edge, foot), at(0.0, edge, top), at(0.0, -edge, top), shade(stone, 0.88));
    solid.quad(at(len, edge, foot), at(len, -edge, foot), at(len, -edge, top), at(len, edge, top), shade(stone, 0.88));
    if !far {
        for (o, i) in [(edge, inner), (-inner, -edge)] {
            solid.quad(at(0.0, i, top), at(0.0, o, top), at(0.0, o, crest), at(0.0, i, crest), shade(stone, 0.88));
            solid.quad(at(len, o, top), at(len, i, top), at(len, i, crest), at(len, o, crest), shade(stone, 0.88));
        }
    }
    // a cutwater on each face of every pier: a wedge of stone with a sloping top
    let arches = b.arches();
    if far || arches < 2 {
        return;
    }
    let bay = b.bay();
    let (nose, w) = (if b.main { 0.008 } else { 0.006 }, 0.085 * bay);
    let cap = b.level + 0.5 * (top - 0.005 - b.level);
    for a in 1..arches {
        let s = WATER_ABUTMENT + a as f32 * bay;
        for k in [-1.0f32, 1.0] {
            let (l, r, tip) = (if k > 0.0 { s - w } else { s + w }, if k > 0.0 { s + w } else { s - w }, k * (edge + nose));
            solid.quad(at(l, k * edge, foot), at(s, tip, foot), at(s, tip, cap), at(l, k * edge, cap + 0.004), stone);
            solid.quad(at(s, tip, foot), at(r, k * edge, foot), at(r, k * edge, cap + 0.004), at(s, tip, cap), shade(stone, 0.92));
            solid.tri(at(l, k * edge, cap + 0.004), at(s, tip, cap), at(r, k * edge, cap + 0.004), shade(stone, 1.05));
        }
    }
}

/// Where a road with no bridge meets a river: a ford, or the landings of a
/// ferry where the river is too wide to ford.
#[derive(Clone, Copy, Debug)]
pub struct RoadFord {
    /// where the road meets the middle of the river, on the map (x, z)
    pub at: Vec2,
    /// the way the road runs, a unit vector on the map
    pub along: Vec2,
    /// how far the water reaches along the road either side of `at`
    pub reach: f32,
    /// the height of the water's surface
    pub surface: f32,
    /// a main road, which is wider, rather than a lane
    pub main: bool,
    /// too wide to ford: crossed by a ferry
    pub ferry: bool,
}

impl RoadFord {
    /// How high a cart wading the ford rides: a hair over the water, on the
    /// gravel of the ford's bar (none for a ferry, which carries it).
    pub fn wade(&self) -> f32 {
        self.surface + 0.0016
    }

    /// The point of the map `t` of the way across, 0 at one bank and 1 at the other.
    pub fn point(&self, t: f32) -> Vec2 {
        self.at + self.along * (self.reach * (2.0 * t - 1.0))
    }
}

/// How far under the water's surface a ford's bar of gravel lies (`road_ford`), some 13 cm drawn.
pub const FORD_UNDER: f32 = 0.0002;

/// A ford: the road's gravel laid as a bar across the water at the road's
/// width, just under the surface where the stream runs thin over it, with a
/// line of stepping stones beside it for whoever is on foot; or, for a
/// ferry, a landing of timber on each bank and the ferry's flat boat moored
/// at one.
pub fn road_ford(solid: &mut MeshBuf, f: &RoadFord, pal: &Palette) {
    crate::tally::note("road ford", Vec::new);
    let side = Vec3::new(-f.along.y, 0.0, f.along.x);
    let at = |t: f32, out: f32, y: f32| {
        let p = f.point(t);
        Vec3::new(p.x, y, p.y) + side * out
    };
    let half = if f.main { 0.017 } else { 0.011 };
    if f.ferry {
        // a landing stage of planks on each bank, out into the water, and the boat at the first
        let deck = *pal.timber.planks;
        let top = f.surface + 0.0025;
        for (t0, t1) in [(-0.02, 0.12), (0.88, 1.02)] {
            solid.quad(at(t0, half, top), at(t1, half, top), at(t1, -half, top), at(t0, -half, top), deck);
            solid.quad(at(t0, half, f.surface - 0.004), at(t1, half, f.surface - 0.004), at(t1, half, top), at(t0, half, top), shade(deck, 0.8));
            solid.quad(at(t1, -half, f.surface - 0.004), at(t0, -half, f.surface - 0.004), at(t0, -half, top), at(t1, -half, top), shade(deck, 0.7));
        }
        let hull = *pal.vehicles.boat_hull;
        let mid = at(0.2, 0.0, f.surface - 0.001);
        let yaw = -f.along.y.atan2(f.along.x);
        solid.block(mid, 0.024, 2.0 * half, 0.004, yaw, hull, Some(shade(*pal.timber.planks, 0.9)), 0.0);
        return;
    }
    // the bar of gravel, a shade paler than the road where the water has washed it, a hair under
    // the water's surface: the river runs over it, so the road goes down into the water and comes
    // out of it on the far bank. Laid a hair over the water, the bar was the road's own colour
    // from bank to bank, and a road at a ford read as one that crossed the river on nothing.
    let gravel = shade(if f.main { *pal.ground.road_gravel } else { *pal.ground.lane_dust }, 1.08);
    let y = f.surface - FORD_UNDER;
    solid.quad(at(0.0, half, y), at(1.0, half, y), at(1.0, -half, y), at(0.0, -half, y), gravel);
    // the stepping stones, one every so far along its downstream side
    let stone = *pal.bridges.lane_stone;
    let n = ((2.0 * f.reach / 0.007).round() as usize).max(2);
    let yaw = -f.along.y.atan2(f.along.x);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        solid.block(at(t, half + 0.004, f.surface - 0.002), 0.0035, 0.003, 0.0035, yaw, stone, Some(shade(stone, 1.1)), 0.0);
    }
}

/// An upright face low0-low1-high1-high0 that may have no height at one
/// end, as the inner side of a parapet has at the foot of a ramp. A quad
/// takes its facing from its first corner, so the corners are given from the
/// end that has height: begun at the other, the face would have no facing
/// and be drawn unlit.
fn upright(solid: &mut MeshBuf, low0: Vec3, low1: Vec3, high1: Vec3, high0: Vec3, col: Rgba) {
    if high0.y - low0.y > 1e-6 {
        solid.quad(low0, low1, high1, high0, col);
    } else {
        solid.quad(low1, high1, high0, low0, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Detail;

    fn bridge(half: f32, main: bool) -> RoadBridge {
        RoadBridge { at: Vec2::ZERO, along: Vec2::X, half, level: 0.0, main, detail: Detail::Play }
    }

    fn build(half: f32, main: bool) -> MeshBuf {
        let mut m = MeshBuf::default();
        road_bridge(&mut m, &bridge(half, main), &|_, _| 0.01, &Palette::standard());
        assert!(m.is_sound());
        m
    }

    #[test]
    fn a_footbridge_is_smaller_than_a_lanes_bridge_and_clears_the_water() {
        for detail in [Detail::Far, Detail::Play, Detail::Near] {
            let b = RoadBridge { detail, ..bridge(0.015, false) };
            let mut m = MeshBuf::default();
            foot_bridge(&mut m, &b, &|_, _| 0.002, &Palette::standard());
            assert!(m.is_sound());
            let wide = m.pos.iter().map(|p| p[2].abs()).fold(0.0, f32::max);
            assert!(wide < 0.35 * b.width(), "{wide}");
            let top = m.pos.iter().map(|p| p[1]).fold(0.0, f32::max);
            assert!((0.012..0.03).contains(&top), "{top}");
            // (its planks over the middle of the water)
            assert!(m.pos.iter().filter(|p| p[0].abs() < 0.001).all(|p| p[1] > 0.009));
        }
    }

    /// Whether any triangle of the bridge's +z face covers the point (x, y) of that face.
    fn face_covers(m: &MeshBuf, z: f32, x: f32, y: f32) -> bool {
        m.idx.chunks(3).any(|t| {
            let p: Vec<[f32; 3]> = t.iter().map(|&i| m.pos[i as usize]).collect();
            if p.iter().any(|q| (q[2] - z).abs() > 1e-5) {
                return false;
            }
            let edge = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
            let (e0, e1, e2) = (edge(p[0], p[1]), edge(p[1], p[2]), edge(p[2], p[0]));
            (e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0) || (e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0)
        })
    }

    fn over_water(len: f32, main: bool, detail: Detail) -> (WaterBridge, MeshBuf) {
        let b = WaterBridge { path: vec![Vec2::new(1.0, 2.0), Vec2::new(1.0 + 0.4 * len, 2.0), Vec2::new(1.0 + len, 2.0)], top: 0.016, level: 0.0, main, detail };
        let mut m = MeshBuf::default();
        water_bridge(&mut m, &b, &Palette::standard());
        assert!(m.is_sound());
        (b, m)
    }

    /// Lexi 117: a road over standing water goes on a bridge, its arches open over the water
    /// and its piers and ends of stone, its roadway level at the height a cart rides it, and
    /// every face looking out.
    #[test]
    fn a_bridge_over_water_stands_on_open_arches_with_a_level_roadway() {
        let pal = Palette::standard();
        for detail in [Detail::Far, Detail::Play, Detail::Near] {
            for main in [false, true] {
                for len in [0.03, 0.08, 0.3, 1.4] {
                    let (b, m) = over_water(len, main, detail);
                    let z = 2.0 + b.width() * 0.5;
                    let arches = b.arches();
                    assert_eq!(arches == 0, len < 0.06, "{len}");
                    let bay = (len - 2.0 * WATER_ABUTMENT) / arches.max(1) as f32;
                    for a in 0..arches {
                        // the middle of each arch, a little above the water, is open; the crown over it is stone
                        let mid = 1.0 + WATER_ABUTMENT + (a as f32 + 0.5) * bay;
                        assert!(!face_covers(&m, z, mid, 0.004), "an arch of a bridge {len} long is filled in");
                        assert!(face_covers(&m, z, mid, 0.013), "no crown over an arch of a bridge {len} long");
                        // and so is each pier, and each end
                        let pier = 1.0 + WATER_ABUTMENT + a as f32 * bay;
                        assert!(face_covers(&m, z, pier + 0.001, 0.004), "no pier at {pier}");
                    }
                    assert!(face_covers(&m, z, 1.0 + len - 0.002, 0.004));
                    // the roadway is level at the top the cart rides, from end to end
                    let road = if main { *pal.ground.road_gravel } else { *pal.ground.lane_dust };
                    let ys: Vec<f32> = m.pos.iter().zip(&m.col).filter(|(_, c)| **c == road).map(|(p, _)| p[1]).collect();
                    assert!(!ys.is_empty() && ys.iter().all(|y| (y - 0.016).abs() < 1e-6));
                    let (lo, hi) = m.bounds().unwrap();
                    assert!((lo.x - 1.0).abs() < 1e-5 && (hi.x - 1.0 - len).abs() < 1e-5);
                    assert!(hi.y <= 0.016 + PARAPET.0 + 1e-5);
                    // every face looks outward
                    for t in m.idx.chunks(3) {
                        let (p, n) = (Vec3::from_array(m.pos[t[0] as usize]), Vec3::from_array(m.nrm[t[0] as usize]));
                        let col = m.col[t[0] as usize];
                        assert!((n.length() - 1.0).abs() < 1e-4);
                        if col == road {
                            assert!(n.y > 0.99);
                        } else if col == *pal.bridges.arch_shadow {
                            assert!(n.y < 0.0, "the underside of an arch looks {n}");
                        } else if (p.z - 2.0).abs() > b.width() * 0.5 - 1e-5 && n.z.abs() > 0.5 {
                            assert!(n.z * (p.z - 2.0) > 0.0, "a face looks inward at {p}");
                        }
                    }
                }
            }
        }
    }

    /// Where the road bends over the water the bridge bends with it, its roadway whole round the
    /// corner (to the outer corner of its mitre) and its faces looking out on each length, and its
    /// arches go on round the bend.
    #[test]
    fn a_bridge_over_water_bends_with_its_road() {
        let pal = Palette::standard();
        let path = vec![Vec2::new(0.0, 0.0), Vec2::new(0.2, 0.0), Vec2::new(0.3, 0.1), Vec2::new(0.3, 0.3)];
        for detail in [Detail::Far, Detail::Play] {
            let b = WaterBridge { path: path.clone(), top: 0.016, level: 0.0, main: true, detail };
            let mut m = MeshBuf::default();
            water_bridge(&mut m, &b, &pal);
            assert!(m.is_sound());
            assert!((b.length() - (0.2 + 0.02f32.sqrt() + 0.2)).abs() < 1e-5);
            assert_eq!(b.arches(), 10);
            let road = *pal.ground.road_gravel;
            let tris: Vec<[Vec3; 3]> = m.idx.chunks(3).filter(|t| m.col[t[0] as usize] == road).map(|t| [0, 1, 2].map(|k| Vec3::from_array(m.pos[t[k] as usize]))).collect();
            let covered = |x: f32, z: f32| tris.iter().any(|t| {
                let e = |a: Vec3, c: Vec3| (c.x - a.x) * (z - a.z) - (c.z - a.z) * (x - a.x);
                let (e0, e1, e2) = (e(t[0], t[1]), e(t[1], t[2]), e(t[2], t[0]));
                (e0 >= -1e-7 && e1 >= -1e-7 && e2 >= -1e-7) || (e0 <= 1e-7 && e1 <= 1e-7 && e2 <= 1e-7)
            });
            // along the middle line, and out to the edge of the roadway at either side of each bend
            let mut s = 0.0;
            while s < b.length() {
                let p = b.at(s, 0.0, 0.0);
                assert!(covered(p.x, p.z), "no roadway at {s} along");
                for out in [-0.9, 0.9] {
                    let q = b.at(s, out * (b.width() * 0.5 - PARAPET.1), 0.0);
                    assert!(covered(q.x, q.z), "no roadway at {s} along, {out} across");
                }
                s += 0.0037;
            }
            // each face looks away from the middle line of its own length
            for t in m.idx.chunks(3) {
                let (p, n) = (Vec3::from_array(m.pos[t[0] as usize]), Vec3::from_array(m.nrm[t[0] as usize]));
                if n.y.abs() > 0.3 || m.col[t[0] as usize] == *pal.bridges.arch_shadow {
                    continue;
                }
                let c = Vec3::from_array(m.pos[t[1] as usize]).lerp(Vec3::from_array(m.pos[t[2] as usize]), 0.5).lerp(p, 1.0 / 3.0);
                // the nearest point of the line to the face's middle
                let near = path.windows(2).map(|w| {
                    let (a, d) = (w[0], w[1] - w[0]);
                    let u = ((Vec2::new(c.x, c.z) - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
                    a + d * u
                }).min_by(|x, y| x.distance(Vec2::new(c.x, c.z)).total_cmp(&y.distance(Vec2::new(c.x, c.z)))).unwrap();
                let away = Vec2::new(c.x, c.z) - near;
                if away.length() > b.width() * 0.5 - 1e-4 && away.length() < b.width() * 0.5 + 1e-4 {
                    assert!(Vec2::new(n.x, n.z).dot(away) > 0.0, "a face looks inward at {c}");
                }
            }
        }
    }

    #[test]
    fn a_wider_river_gets_more_arches() {
        let pal = Palette::standard();
        let under = |m: &MeshBuf| m.col.iter().filter(|c| **c == *pal.bridges.arch_shadow).count() / 4;
        for (half, arches) in [(0.012, 1), (0.02, 1), (0.06, 2), (0.1, 3)] {
            assert_eq!(bridge(half, false).arches(), arches);
            // the underside of each arch is drawn in its flat lengths
            assert_eq!(under(&build(half, false)), arches * ARC, "a river {} wide", half * 2.0);
        }
    }

    #[test]
    fn the_arches_are_open_and_the_piers_are_stone() {
        for main in [false, true] {
            for half in [0.012, 0.025, 0.04, 0.06, 0.1, 0.15] {
                let (b, m) = (bridge(half, main), build(half, main));
                let z = b.width() * 0.5;
                let x_of = |t: f32| b.span() * (t - 0.5);
                let arches = b.arches();
                for a in 0..arches {
                    // the middle of each arch, a little above the water, is open; the crown over it is stone
                    let mid = x_of((a as f32 + 0.5) / arches as f32);
                    assert!(!face_covers(&m, z, mid, 0.004), "the arch of a bridge over {} is filled in", half * 2.0);
                    let crown = m.pos.iter().filter(|p| (p[0] - mid).abs() < 1e-4).map(|p| p[1]).fold(f32::MIN, f32::max);
                    assert!(face_covers(&m, z, mid, crown - 0.004));
                }
                // the abutments and the piers stand in the water
                for a in 0..=arches {
                    let x = x_of((a as f32 / arches as f32).clamp(0.01, 0.99));
                    assert!(face_covers(&m, z, x, 0.004), "no stone at {x} of a bridge over {}", half * 2.0);
                }
            }
        }
    }

    #[test]
    fn it_spans_the_river_and_humps_over_it() {
        let m = build(0.04, true);
        let (lo, hi) = m.bounds().unwrap();
        // bank to bank, and a ramp at each end
        assert!((hi.x - lo.x - 0.115 - 2.0 * APPROACH).abs() < 1e-5);
        // the crown is above the ends, which meet the road on the banks
        assert!(hi.y > 0.022 + 0.012);
        // a main road's bridge is wider than a lane's
        let lane = build(0.04, false).bounds().unwrap();
        assert!(hi.z - lo.z > lane.1.z - lane.0.z);
        // the roadway is the road's own colour, between two parapets that stand above it
        let pal = Palette::standard();
        let top_of = |col: crate::colour::Rgba| m.pos.iter().zip(&m.col).filter(|(_, c)| **c == col).map(|(p, _)| p[1]).fold(f32::MIN, f32::max);
        let roadway = top_of(*pal.ground.road_gravel);
        assert!(roadway > 0.03 && (hi.y - roadway - PARAPET.0).abs() < 1e-5);
    }

    #[test]
    fn its_faces_look_outward() {
        for half in [0.02, 0.06, 0.1, 0.15] {
            let b = bridge(half, true);
            let m = build(half, true);
            let pal = Palette::standard();
            // every face has a facing, the parapets' inner sides on the ramps too, where they run down to nothing
            assert!(m.nrm.iter().all(|n| (Vec3::from_array(*n).length() - 1.0).abs() < 1e-4), "a face of a bridge over {} has no facing", half * 2.0);
            for t in m.idx.chunks(3) {
                let (p, n) = (Vec3::from_array(m.pos[t[0] as usize]), Vec3::from_array(m.nrm[t[0] as usize]));
                let col = m.col[t[0] as usize];
                if col == *pal.ground.road_gravel {
                    // up, and never steeper than a cart can climb
                    assert!(n.y > 0.9, "the roadway looks {n}");
                } else if col == *pal.bridges.arch_shadow {
                    assert!(n.y < 0.0, "the underside of an arch looks {n}");
                } else if p.z.abs() > b.width() * 0.5 - 1e-5 && n.z.abs() > 0.5 {
                    assert!(n.z * p.z > 0.0, "a face looks inward at {p}");
                }
            }
        }
    }

    #[test]
    fn the_roadway_a_cart_reads_is_the_roadway_drawn() {
        // over a flat bank and a sloping one, at each level of detail, every corner of the
        // drawn roadway lies on the roadway the bridge gives out, between its parapets
        let pal = Palette::standard();
        let slope = |x: f32, _: f32| 0.1 + 0.08 * (x - 3.0).max(0.0);
        for detail in [Detail::Far, Detail::Play, Detail::Near] {
            for half in [0.012, 0.04, 0.1] {
                let b = RoadBridge { at: Vec2::new(3.0, 4.0), along: Vec2::new(0.6, 0.8), half, level: 0.09, main: true, detail };
                let mut m = MeshBuf::default();
                road_bridge(&mut m, &b, &slope, &pal);
                let way = b.roadway(&slope);
                assert!(way.windows(2).all(|w| w[0].0 < w[1].0));
                assert!((way[0].0 + b.ramp()).abs() < 1e-6 && (way[way.len() - 1].0 - 1.0 - b.ramp()).abs() < 1e-6);
                let height = |t: f32| {
                    let i = way.partition_point(|p| p.0 < t).clamp(1, way.len() - 1);
                    let ((t0, h0), (t1, h1)) = (way[i - 1], way[i]);
                    h0 + (h1 - h0) * ((t - t0) / (t1 - t0)).clamp(0.0, 1.0)
                };
                let mut corners = 0;
                for (p, c) in m.pos.iter().zip(&m.col) {
                    if *c != *pal.ground.road_gravel {
                        continue;
                    }
                    let p = Vec3::from_array(*p);
                    let t = b.t_of(Vec2::new(p.x, p.z));
                    let out = (Vec2::new(p.x, p.z) - b.point(t)).length();
                    assert!((p.y - height(t)).abs() < 1e-5, "{detail:?} over {half}: a corner of the roadway at {t} is at {} and the roadway gives {}", p.y, height(t));
                    assert!((out - b.inner_half()).abs() < 1e-5);
                    corners += 1;
                }
                assert!(corners >= 4 * (way.len() - 1));
            }
        }
    }

    #[test]
    fn it_follows_its_road_and_its_banks() {
        // the same bridge on a road running another way is the same bridge turned
        let pal = Palette::standard();
        let mut a = MeshBuf::default();
        let mut c = MeshBuf::default();
        road_bridge(&mut a, &RoadBridge { at: Vec2::new(3.0, 4.0), along: Vec2::X, half: 0.03, level: 0.1, main: false, detail: Detail::Play }, &|_, _| 0.12, &pal);
        road_bridge(&mut c, &RoadBridge { at: Vec2::new(3.0, 4.0), along: Vec2::Y, half: 0.03, level: 0.1, main: false, detail: Detail::Play }, &|_, _| 0.12, &pal);
        let (la, ha) = a.bounds().unwrap();
        let (lc, hc) = c.bounds().unwrap();
        assert!(((ha.x - la.x) - (hc.z - lc.z)).abs() < 1e-5 && ((ha.z - la.z) - (hc.x - lc.x)).abs() < 1e-5);
        assert!((ha.y - hc.y).abs() < 1e-6 && la.y < 0.1 && ha.y > 0.13);
        // a higher bank lifts that end of the roadway, and the bridge climbs to it
        let mut high = MeshBuf::default();
        road_bridge(&mut high, &RoadBridge { at: Vec2::new(3.0, 4.0), along: Vec2::X, half: 0.03, level: 0.1, main: false, detail: Detail::Play }, &|x, _| if x > 3.0 { 0.2 } else { 0.12 }, &pal);
        assert!(high.is_sound() && high.bounds().unwrap().1.y > ha.y + 0.05);
        let top_at = |x: f32| high.pos.iter().filter(|p| (p[0] - x).abs() < 1e-4).map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!(top_at(3.0 - 0.0475) < 0.15 && top_at(3.0 + 0.0475) > 0.21);
    }

    #[test]
    fn a_ford_lies_on_the_water_and_a_ferry_has_its_landings_and_its_boat() {
        let pal = Palette::standard();
        let f = RoadFord { at: Vec2::new(3.0, 4.0), along: Vec2::X, reach: 0.02, surface: 0.1, main: false, ferry: false };
        let mut m = MeshBuf::default();
        road_ford(&mut m, &f, &pal);
        let (lo, hi) = m.bounds().unwrap();
        // the bar of gravel a hair under the water, the stepping stones standing out of it
        assert!(m.is_sound() && lo.y >= 0.097 && hi.y < 0.103 && hi.y > 0.1, "{lo} {hi}");
        let bar = m.pos.iter().filter(|p| (p[2] - 4.0).abs() < 0.0111).map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!(bar < 0.1 && bar > 0.0995, "the bar lies under the surface: {bar}");
        assert!((hi.x - lo.x - 0.04).abs() < 0.004, "it reaches as far as the water does: {lo} {hi}");
        assert!((f.wade() - 0.1016).abs() < 1e-6);
        let mut ferry = MeshBuf::default();
        road_ford(&mut ferry, &RoadFord { ferry: true, ..f }, &pal);
        assert!(ferry.is_sound() && ferry.triangles() > m.triangles() / 4 && ferry.triangles() > 10);
    }
}
