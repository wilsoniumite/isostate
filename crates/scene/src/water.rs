//! Rivers, lakes and the sea as they are drawn (design pages 4 and 16).
//!
//! A river runs where the land has it. The picture gives it its width, a level that never
//! climbs on its way down, and banks: the ground beside it is brought up or down to the
//! water by a slope that no house notices a stone's throw away. River, lake and sea are one
//! surface. Where one runs into the other they stand equally high, and each piece of the
//! ground lies under one of them only.

mod springs;

pub(crate) use springs::{Run, runs};

use crate::ground::near::{Near, off_stretch, round};
use crate::ground::relief::{Basin, Relief, basin};
use base::geo::Bounds;
use base::*;
use land::{Land, Reach, ReachEnd};

/// How far below its banks a river stands, in metres.
const FREEBOARD_M: f64 = 0.5;

/// So high above the sea or a lake the land has to be for a river in it to be all its own.
pub(crate) const SHELVES_M: f64 = 4.0;
/// A river keeps its mouth open to this depth at the least.
const BAR_M: f64 = 1.1;

/// By the size of a patch: how wide a river has to be at its widest to be worth drawing in it; half the width
/// that every river has there at least, or it would be too thin to see; and how fine the
/// ground beside it has to be, so that a corner of it lies in the water at every turn.
const LEAST_WIDE_M: [f32; 8] = [0.0, 0.0, 1.5, 5.0, 10.0, 24.0, 40.0, 60.0];
const LEAST_HALF_M: [f64; 8] = [3.0, 5.0, 9.0, 17.0, 34.0, 64.0, 128.0, 256.0];
pub(crate) const FINE_M: [f64; 8] = [3.5, 6.0, 11.0, 20.0, 40.0, 76.0, 152.0, 304.0];

pub(crate) struct Course {
    pub reach: ReachId,
    /// Half its width as it is drawn where all of it is there, and at each spot of its line: a stream begins as a hairline ([`springs`]).
    pub half: f64,
    halves: Vec<f64>,
    pub line: Vec<[f64; 2]>,
    /// How high the water stands at each spot of the line.
    pub level: Vec<f64>,
    /// The level of the sea or the lake under which a spot of the line lies. A river may end in one, begin in one, and meet another in the middle of it.
    still: Vec<Option<f64>>,
    /// Half of what lies between its banks. From afar it is drawn wider than that.
    bed: f64,
    deep: f64,
    /// The level of the lake or sea it runs into, and whether that is a lake.
    pub into: Option<f64>,
    pub into_lake: bool,
    /// It lies out in that water from its first turn on, and none of it is a river's any more.
    pub out_there: bool,
}

impl Course {
    /// It is drawn so much wider than it is that nothing is left of its own banks.
    pub fn is_a_line(&self) -> bool { self.half >= 2.0 * self.bed }
    /// Half its width at a place on the stretch from one spot of its line to the next.
    pub fn half_at(&self, k: usize, t: f64) -> f64 { maths::lerp(self.halves[k], self.halves[k + 1], t) }
}

/// What a spot is to the nearest river.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bank {
    /// Metres from the water's edge; below nought in the river.
    pub off: f64,
    pub level: f64,
    pub course: usize,
    /// Half the width of the river there.
    pub half: f64,
    /// The level of the sea or the lake in which the river lies here.
    still: Option<f64>,
}

pub(crate) struct Courses {
    pub list: Vec<Course>,
    stretches: Vec<(u32, u32)>,
    near: Option<Near>,
}

/// Half the width of a river as it is drawn in a patch of a size: from bank to bank, which is
/// where the land says that nobody can build.
pub(crate) fn half_m(r: &Reach, size: u8) -> f64 {
    (r.bed_m() as f64 / 2.0).max(LEAST_HALF_M[size.min(7) as usize])
}

/// Is it seen at all in a patch of a size? All of a river is, or nothing of it: as long as each stretch went by its own
/// width a river lost its upper course or its middle as one went away from it, and pieces of it lay in the fields.
pub(crate) fn is_drawn(land: &Land, id: ReachId, size: u8) -> bool {
    land.reaches.get(id).is_some_and(|r| r.line.0.len() >= 2) && land.names().widest_m(id) >= LEAST_WIDE_M[size.min(7) as usize]
}

impl Courses {
    /// The rivers that come within `reach_m` of a box.
    pub fn find(land: &Land, relief: &Relief, around: &Bounds, size: u8, reach_m: f64) -> Courses {
        let wanted = around.grown(reach_m);
        let mut list = Vec::new();
        for (i, b) in relief.rivers.iter().enumerate() {
            let id = ReachId::new(i);
            if !b.meets(&wanted) || !is_drawn(land, id, size) { continue; }
            list.push(course(land, id, &land.reaches[id], size, &relief.runs[i]));
        }
        let mut stretches = Vec::new();
        let mut near = None;
        if !list.is_empty() {
            let ((w, s), (e, n)) = (wanted.lo.m(), wanted.hi.m());
            let mut drawer = Near::over([w, s, e, n], (reach_m / 2.0).max(40.0));
            for (c, course) in list.iter().enumerate() {
                for (k, w) in course.line.windows(2).enumerate() {
                    if course.halves[k].max(course.halves[k + 1]) <= 0.0 { continue; }
                    drawer.put(round(w[0], w[1], course.half + reach_m), stretches.len() as u32);
                    stretches.push((c as u32, k as u32));
                }
            }
            near = Some(drawer);
        }
        Courses { list, stretches, near }
    }

    /// The river nearest to a spot by its banks. None further away than was asked for.
    pub fn bank(&self, at: [f64; 2]) -> Option<Bank> {
        let mut best: Option<Bank> = None;
        for s in self.near.as_ref()?.at(at) {
            let (c, k) = self.stretches[*s as usize];
            let course = &self.list[c as usize];
            let k = k as usize;
            let (far, t) = off_stretch(course.line[k], course.line[k + 1], at);
            let half = course.half_at(k, t);
            // Thinner than any net can show.
            if half < course.half * HAIR / 2.0 { continue; }
            let off = far - half;
            if best.is_none_or(|b| off < b.off) {
                let still = course.still[if t < 0.5 { k } else { k + 1 }];
                best = Some(Bank { off, level: maths::lerp(course.level[k], course.level[k + 1], t), course: c as usize, half, still });
            }
        }
        best
    }

    /// How high the water of a river is drawn at a spot. Between its own banks it is level; what is drawn beyond them so that one sees it from afar lies on
    /// the slope as the ground does. As long as all of it was level a brook on a mountainside was a notch as wide as it was drawn, and whoever looked down the
    /// slope saw its upper wall and no water.
    pub fn surface(&self, b: &Bank, natural: f64) -> f64 {
        let c = &self.list[b.course];
        let beyond = ((b.off.min(0.0) + b.half - c.bed) / c.bed.max(0.1)).clamp(0.0, 1.0);
        let lies = maths::lerp(b.level, natural - FREEBOARD_M, beyond);
        b.still.or(c.into).map_or(lies, |l| lies.max(l))
    }

    /// The height of the ground once the rivers have been let into it.
    pub fn shape(&self, at: [f64; 2], natural: f64) -> f64 { self.bank(at).map_or(natural, |b| self.beside(&b, natural)) }

    /// The same as one sees it: a river is as high as its water, and nobody sees its bed.
    pub fn seen(&self, at: [f64; 2], natural: f64) -> f64 { self.bank(at).map_or(natural, |b| if b.off <= 0.0 { self.surface(&b, natural) } else { self.beside(&b, natural) }) }

    fn beside(&self, b: &Bank, natural: f64) -> f64 {
        const BANKS_M: f64 = 60.0;
        if b.off >= BANKS_M { return natural; }
        let c = &self.list[b.course];
        let water = self.surface(b, natural);
        // Out in the sea or a lake, and where it comes to one.
        let still = b.still.or(c.into);
        if b.off <= 0.0 {
            let toward_middle = (-b.off / b.half).min(1.0);
            // Inland its banks are steep under the water. Out in the bay it runs in a shallow bowl, or
            // one would see the line of its bank go on across the sea.
            let inland = still.map_or(1.0, |l| maths::ease(0.0, SHELVES_M, natural - l));
            return natural.min(water - maths::lerp(BAR_M, 0.1, inland) - c.deep * maths::lerp(maths::ease(0.0, 1.0, toward_middle), maths::sqrt(toward_middle), inland));
        }
        // Beside its mouth the bed of the sea or the lake is as it was. The river has scoured a way
        // through the old shore, and none of that is left before it.
        // But for the bar that would lie just under the water on either side, with surf on it.
        if let Some(l) = still.filter(|l| natural < *l) { return natural.min(l - BAR_M * (1.0 - b.off / (b.half * 0.7 + 15.0)).max(0.0)); }
        let wide = 0.02 * b.off * b.off;
        natural.clamp(water + 0.2 - 0.12 * b.off - wide, water + 0.35 + 0.45 * b.off + wide)
    }
}

/// The part of its width with which a stream begins.
const HAIR: f64 = 0.14;

/// Which part of its width a river has where so much of it is above and so much below.
fn part_of(above: f64, below: f64, half: f64) -> f64 {
    /// So long it takes to come to all of it, and at the least. It ends at a cliff in less.
    const WIDENS: f64 = 24.0;
    const LEAST_M: f64 = 500.0;
    const ENDS_IN: f64 = 0.35;
    if above <= 0.0 || below <= 0.0 { return 0.0; }
    let long = (half * WIDENS).max(LEAST_M);
    (HAIR + (1.0 - HAIR) * (above / long).min(below / (long * ENDS_IN))).min(1.0)
}

fn course(land: &Land, id: ReachId, r: &Reach, size: u8, run: &Run) -> Course {
    // Each spot with the river above and below it, so that corners are taken off both alike.
    let mut whole: Vec<[f64; 4]> = r.line.0.iter().enumerate().map(|(k, s)| { let (x, y) = s.m(); [x, y, f64::from(run.above[k]), f64::from(run.below[k])] }).collect();
    whole.dedup_by(|a, b| a[..2] == b[..2]);
    // From near by one more round is taken off its corners.
    if size <= 2 && whole.len() > 2 { whole = rounder(&whole); }
    let line: Vec<[f64; 2]> = whole.iter().map(|p| [p[0], p[1]]).collect();
    let half = half_m(r, size);
    let halves = whole.iter().map(|p| half * part_of(p[2], p[3], half)).collect();
    // How high the water may stand at a spot: a little below the ground, or level with the
    // lake that lies over it.
    let (still, mut level): (Vec<Option<f64>>, Vec<f64>) = line
        .iter()
        .map(|p| match lies_in(land, Spot::from_m(p[0], p[1])) {
            Some((_, Some(b))) => (Some(b.level), b.level),
            Some((high, None)) => (None, high - FREEBOARD_M),
            None => (None, 0.0),
        })
        .unzip();
    let into = into(land, r);
    let last = into.map_or_else(|| level.last().copied().unwrap_or(0.0), |i| i.0);
    // Out there it is as high as what it lies in from the start, or one would look under its edge.
    let out_there = into.is_some_and(|i| lies_under(land, r, i.0));
    let first = if out_there { last } else { level.first().copied().unwrap_or(0.0) };
    // It never climbs, and begins and ends as high as the stretches above and below it.
    let (lo, hi) = (last.min(first), first.max(last));
    let mut lowest = hi;
    for l in &mut level {
        lowest = lowest.min(*l).max(lo);
        *l = lowest;
    }
    if let Some(l) = level.last_mut() { *l = last; }
    Course { reach: id, half, halves, bed: r.bed_m() as f64 / 2.0, line, level, still, deep: (r.deep_m as f64).clamp(0.5, 4.0), into: into.map(|i| i.0), into_lake: into.is_some_and(|i| i.1), out_there }
}

/// How high a spot of the land is, and the sea or the lake under which it lies.
fn lies_in(land: &Land, at: Spot) -> Option<(f64, Option<Basin>)> {
    let t = land.terrain.triangle_at(at)?;
    let high = land.terrain.height_on(t, at);
    Some((high, basin(land, t as u32).filter(|b| high < b.level)))
}

/// The level of the sea or the lake that a stretch runs into, and whether it is a lake. One that meets another out there, or is
/// followed by a stretch which lies under the water from its first turn on, has come to its mouth, though the
/// books say that it ends in a river.
fn into(land: &Land, r: &Reach) -> Option<(f64, bool)> {
    match r.ends {
        ReachEnd::Sea => Some((0.0, false)),
        ReachEnd::Lake(l) => land.lakes.get(l).map(|l| (l.level_m as f64, true)),
        ReachEnd::River => {
            if let Some(b) = r.line.0.last().and_then(|s| lies_in(land, *s)?.1) { return Some((b.level, b.lake.is_some())); }
            let next = land.reaches.get(r.down?)?;
            let (level, lake) = into(land, next)?;
            lies_under(land, next, level).then_some((level, lake))
        }
        _ => None,
    }
}

/// Whether a stretch lies under the water of a sea or a lake from its first turn on.
fn lies_under(land: &Land, r: &Reach, level: f64) -> bool { r.line.0.iter().skip(1).all(|s| land.terrain.height_at(*s).is_some_and(|h| h < level)) }

/// Every corner taken off once.
fn rounder(line: &[[f64; 4]]) -> Vec<[f64; 4]> {
    let mut out = Vec::with_capacity(line.len() * 2);
    out.push(line[0]);
    for (i, w) in line.windows(2).enumerate() {
        let at = |t: f64| [0, 1, 2, 3].map(|k| maths::lerp(w[0][k], w[1][k], t));
        if i > 0 { out.push(at(0.25)); }
        if i + 2 < line.len() { out.push(at(0.75)); }
    }
    out.push(line[line.len() - 1]);
    out
}

/// The sea begins to freeze along the shore when the weeks are this cold. Boats lie still there from
/// about then on (`ways::Cold`).
const FREEZES_C: f32 = -4.0;

/// Is a river, lake or shore covered with ice? Large and moving water freezes last, the sea
/// last of all. `warmth` is the mean of the last weeks. The drawing has the same figures for lakes and for the sea
/// (`iced` in `ground.wgsl`).
pub(crate) fn frozen(warmth: f32, wide_m: f32, sea: bool) -> bool {
    warmth < if sea { FREEZES_C } else { -2.0 - (wide_m / 60.0).min(4.0) }
}

/// Has a stream stopped? In the dry months a small one leaves its bed bare.
pub(crate) fn dry(r: &Reach, month: f32) -> bool {
    let now = by_month(&r.flow, month);
    let mean = r.flow.iter().sum::<f32>() / 12.0;
    now < 0.03 || (now < 0.12 * mean && now < 0.6)
}

/// A figure given by months at a time of the year: 0 is the first of January, 12 the last
/// of December. It glides from the middle of one month to the middle of the next.
pub(crate) fn by_month(of: &[f32; 12], month: f32) -> f32 {
    let m = (month - 0.5).rem_euclid(12.0);
    let i = (m as usize).min(11);
    let t = m - i as f32;
    of[i] * (1.0 - t) + of[(i + 1) % 12] * t
}
