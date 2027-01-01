//! A way as a line one can go along: bent where it bends, at its own height at every metre.
//!
//! The ways keep a line as corners joined by straight stretches. Here each corner is rounded
//! as far as a way of that kind turns, and a canal gets its steps: the few large locks that
//! are drawn stand for all there are, and between them the water is level.
//!
//! A railway goes on where one of its lines ends and the next begins, and there it bends as well:
//! both are drawn out of their straight line toward one direction, so that a train runs through a
//! station and past a junction on one curve.

use super::given;
use super::index::Here;
use super::junctions::EVENS_M;
use super::put::{QUARTER, toward};
use base::*;
use facts::{Medium, WayKind};
use record::Sight;
use std::sync::Arc;
use ways::{LinePlan, Piece, PieceWhat};

/// Metres that a bridge goes on over each bank, as the ways reckon it.
const ABUT_M: f64 = 5.0;
/// Locks nearer to each other than this belong to one slope.
const FLIGHT_M: f64 = 700.0;
/// At its two ends a canal has room for a basin, and no lock.
const BASIN_M: f64 = 40.0;

pub(super) struct Course {
    pub long: f64,
    pub medium: Medium,
    /// The rounded line. Each spot knows how far along the true one it lies.
    spots: Vec<(Spot, f64)>,
    /// How high it lies at each corner of the true line, by how far along that is.
    levels: Vec<(f64, f32)>,
    /// Locks as drawn: middle, half their length, and the levels before and behind.
    pub locks: Vec<Lock>,
    /// Stretches held up or going under, as long as they are drawn.
    pub spans: Vec<Span>,
    /// Where it has a bed at its own height, however near that is to the ground: it ends on something that has.
    pub formed: Vec<[f64; 2]>,
    /// Which link it is, if it is one that the ways have.
    pub of: Option<LinkId>,
    /// Bridges over it, where it is a river.
    pub low: Vec<Low>,
}

/// A bridge for whoever goes on the water below: from where to where it lies over that, and how many metres there are under it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Low { pub from: f64, pub to: f64, pub clear: f32 }

#[derive(Clone, Copy, Debug)]
pub(super) struct Lock { pub at: f64, pub half: f64, pub from: f32, pub to: f32 }

#[derive(Clone, Copy, Debug)]
pub(super) struct Span {
    pub what: PieceWhat,
    pub from: f64,
    pub to: f64,
    /// Over another way and no water, or under one and no hill.
    pub by_a_way: bool,
    /// In how many straight pieces a bridge lies, each as long as the others. Nought until that is settled ([`Course::in_bays`]).
    pub bays: usize,
    /// It lies on the bridge of another way, and none of its own is built.
    pub on_another: bool,
}

impl Course {
    /// A way as it is drawn: over a motorway that it meets it goes on a bridge (`junctions`), and where another way has a bridge
    /// already it goes over that.
    pub fn of(here: &Here, id: LinkId) -> Option<Arc<Course>> { here.ix.course(id, true, || Course::made(here, id, true)) }

    /// The same for a patch in which all ways of a region are threads: nobody has looked where it goes through water.
    pub fn from_afar(here: &Here, id: LinkId) -> Option<Arc<Course>> { here.ix.course(id, false, || Course::made(here, id, false)) }

    fn made(here: &Here, id: LinkId, near: bool) -> Option<Course> {
        let mut course = Course::plain(here.sight, id)?;
        if near && here.sight.ways.links.get(id).and_then(|l| here.sight.facts.way_kinds.get(l.kind)).is_some_and(|k| k.worn) { course.wades(here); }
        course.shares(here.sight, id);
        if course.medium == Medium::Road {
            let junctions = here.ix.junctions(here);
            for o in junctions.over(id) { course.goes_over(o); }
            for (middle, radius, level, lies) in junctions.rings(id) {
                course.evens_out(&here.sight.land, middle, radius, level);
                if !lies { course.formed.extend(course.within(middle, radius + EVENS_M)); }
            }
            for (at, half, level) in junctions.gates(id) {
                course.evens_out(&here.sight.land, at, half, level);
                course.formed.extend(course.within(at, half + EVENS_M));
            }
        }
        course.in_bays();
        if course.medium == Medium::River { course.goes_under(here); }
        Some(course)
    }

    /// Finds the bridges under which a river runs.
    fn goes_under(&mut self, here: &Here) {
        /// What a deck and its beams take off the height under it, and how far the water stands below the banks.
        const THICK_M: f32 = 0.7;
        let sight = here.sight;
        let spots: Vec<Spot> = self.spots.iter().map(|s| s.0).collect();
        for id in sight.ways.links_in(&base::geo::Bounds::of(&spots), sight.day) {
            let l = &sight.ways.links[id];
            if !l.pieces.iter().any(|p| matches!(p.what, PieceWhat::Bridge | PieceWhat::Viaduct)) { continue; }
            let Some(over) = Course::of(here, id) else { continue };
            let half = super::around::half_way(sight, id) + 1.0;
            for s in over.spans.iter().filter(|s| matches!(s.what, PieceWhat::Bridge | PieceWhat::Viaduct) && !s.by_a_way && !s.on_another) {
                for k in 0..s.bays.max(1) {
                    let m = |k: usize| maths::lerp(s.from, s.to, k as f64 / s.bays.max(1) as f64);
                    let (p, q) = (over.at(m(k)).0, over.at(m(k + 1)).0);
                    let around = base::geo::Bounds::of(&[p, q]);
                    for w in self.spots.windows(2).filter(|w| base::geo::Bounds::of(&[w[0].0, w[1].0]).meets(&around) && base::geo::cross(w[0].0, w[1].0, p, q)) {
                        let (a, b) = (w[0].0.side(p, q) as f64, w[1].0.side(p, q) as f64);
                        let at = maths::lerp(w[0].1, w[1].1, if a == b { 0.5 } else { (a / (a - b)).clamp(0.0, 1.0) });
                        let water = (self.natural_level(at) - super::traffic::BELOW_BANKS_M).max(0.0);
                        self.low.push(Low { from: at - half, to: at + half, clear: over.level(m(k)).min(over.level(m(k + 1))) - THICK_M - water });
                    }
                }
            }
        }
    }

    /// Where whoever goes along it is carried over water on a boat.
    pub fn ferries(&self) -> impl Iterator<Item = (f64, f64)> + '_ { self.spans.iter().filter(|s| s.what == PieceWhat::Ferry).map(|s| (s.from, s.to)) }

    /// A road that nobody but the picture knows: spots, and how high it is at each.
    pub fn drawn(line: &[(Spot, f32)]) -> Option<Course> {
        if line.len() < 2 { return None; }
        let mut sum = 0.0;
        let mut spots = Vec::with_capacity(line.len());
        for (i, s) in line.iter().enumerate() {
            if i > 0 { sum += line[i - 1].0.far(s.0); }
            spots.push((s.0, sum));
        }
        let levels = spots.iter().zip(line).map(|(s, l)| (s.1, l.1)).collect();
        (sum > 1.0).then_some(Course { long: sum, medium: Medium::Road, spots, levels, locks: Vec::new(), spans: Vec::new(), formed: Vec::new(), of: None, low: Vec::new() })
    }

    /// How far along it comes nearest to a spot.
    pub fn nearest(&self, spot: Spot) -> f64 {
        let off = |m: f64| self.at(m).0.far(spot);
        let on = |w: &[(Spot, f64)]| {
            let ((ax, ay), (bx, by), (x, y)) = (w[0].0.m(), w[1].0.m(), spot.m());
            let (dx, dy) = (bx - ax, by - ay);
            maths::lerp(w[0].1, w[1].1, (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0))
        };
        self.spots.windows(2).map(on).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(0.0)
    }

    /// From where to where it runs within so many metres of a spot, where it comes nearest to that. None if it stays
    /// further off.
    pub fn within(&self, spot: Spot, far_m: f64) -> Option<[f64; 2]> {
        const STEP_M: f64 = 1.0;
        let m = self.nearest(spot);
        let is_near = |m: f64| self.at(m).0.far(spot) < far_m;
        if !is_near(m) { return None; }
        let (mut lo, mut hi) = (m, m);
        while lo > 0.0 && is_near(lo) { lo = (lo - STEP_M).max(0.0); }
        while hi < self.long && is_near(hi) { hi = (hi + STEP_M).min(self.long); }
        Some([lo, hi])
    }

    /// A roundabout is level, on whatever slope it lies: a road comes to its height before it. How near a spot is to
    /// that height goes by where it lies and not by the road, so where two roads meet they are as high as one another.
    /// Where it lies on the land it leaves it from the height of the land, or there would be a step across the road.
    fn evens_out(&mut self, land: &land::Land, middle: Spot, radius: f64, level: f32) {
        const STEP_M: f64 = 10.0;
        let Some([lo, hi]) = self.within(middle, radius + EVENS_M) else { return };
        let steps = ((hi - lo) / STEP_M).ceil().max(1.0) as usize;
        let new: Vec<(f64, f32)> = (0..=steps).map(|k| {
            let m = lo + (hi - lo) * k as f64 / steps as f64;
            let (own, at) = (self.natural_level(m), self.at(m).0);
            let ground = land.height(at);
            let own = if (own - ground).abs() < given::LIES_M.value as f32 { ground } else { own };
            (m, own + (level - own) * (1.0 - maths::ease(0.0, EVENS_M, at.far(middle) - radius)) as f32)
        }).collect();
        self.levels.retain(|l| l.0 < lo || l.0 > hi);
        self.levels.extend(new);
        self.levels.sort_by(|x, y| x.0.total_cmp(&y.0));
        self.levels.dedup_by(|b, a| b.0 - a.0 < 0.01);
    }

    /// Lifts it over something: level on its bridge and a little beyond, and from there down again at one in
    /// twenty-five to wherever it lay.
    fn goes_over(&mut self, o: &super::junctions::Over) {
        let (from, to) = ((o.at - o.half).max(0.0), (o.at + o.half).min(self.long));
        let lies = |c: &Course, m: f64| c.natural_level(m.clamp(0.0, c.long));
        let ramp = |c: &Course, m: f64| ((o.level - lies(c, m)).max(0.0) as f64 * 25.0).clamp(60.0, 260.0);
        let (a, z) = (o.at - o.flat, o.at + o.flat);
        let (left, right) = (ramp(self, a).min((a - 5.0).max(1.0)), ramp(self, z).min((self.long - z - 5.0).max(1.0)));
        const STEPS: usize = 8;
        let mut new: Vec<(f64, f32)> = vec![(a, o.level), (z, o.level)];
        for k in 1..=STEPS {
            let t = k as f64 / STEPS as f64;
            for m in [a - left * t, z + right * t] {
                let low = lies(self, m);
                new.push((m, low + (o.level - low).max(0.0) * (1.0 - maths::ease(0.0, 1.0, t)) as f32));
            }
        }
        let (lo, hi) = (a - left, z + right);
        // Where two of them are near each other the higher holds.
        let new: Vec<(f64, f32)> = new.into_iter().filter(|l| (0.0..=self.long).contains(&l.0)).map(|l| (l.0, l.1.max(lies(self, l.0)))).chain([0.0, self.long].into_iter().filter(|m| (a..=z).contains(m)).map(|m| (m, o.level))).collect();
        self.levels.retain(|l| l.0 < lo || l.0 > hi);
        self.levels.extend(new);
        self.levels.sort_by(|x, y| x.0.total_cmp(&y.0));
        self.levels.dedup_by(|b, a| b.0 - a.0 < 0.01);
        // One that ends at its roundabout beside a motorway is as high as the others, and has no bridge.
        if o.half > 0.0 {
            self.spans.push(Span { what: PieceWhat::Bridge, from, to, by_a_way: !o.small, bays: 0, on_another: false });
            self.spans.sort_by(|x, y| x.from.total_cmp(&y.from));
        }
    }

    /// The same as the ways have it, crossing whatever it crosses on the level.
    pub fn plain(sight: &Sight, id: LinkId) -> Option<Course> {
        let link = sight.ways.links.get(id)?;
        let kind = sight.facts.way_kinds.get(link.kind)?;
        let mut course = Course::along(&link.line, &link.level_m, &link.pieces, kind)?;
        course.of = Some(id);
        if kind.medium == Medium::Canal { course.locks = course.drawn_locks(&link.pieces); }
        if kind.medium == Medium::Rail { for end in [0, 1] { if let Some(way) = goes_on(sight, id, end) { course.lean(end, way, kind.tightest_m); } } }
        // Where a road is paved nobody drives through a brook any more: it is led under the road, or goes under a small bridge.
        if kind.medium == Medium::Road && matches!(super::inks::surface(&sight.facts, kind), crate::GroundInk::Tar | crate::GroundInk::Paving) {
            const LED_UNDER_M: f64 = 30.0;
            for s in course.spans.iter_mut().filter(|s| s.what == PieceWhat::Ford && s.to - s.from <= LED_UNDER_M) { s.what = PieceWhat::Bridge; }
        }
        course.to_the_banks(&sight.land, super::around::half_way(sight, id));
        course.under_others(&sight.land);
        course.in_bays();
        Some(course)
    }

    /// Where a line in a cutting comes to a road, the bridge among its pieces is that of the road. So it goes through under that.
    fn under_others(&mut self, land: &land::Land) {
        for i in 0..self.spans.len() {
            let Span { what, from, to, .. } = self.spans[i];
            let middle = (from + to) / 2.0;
            if what == PieceWhat::Bridge && (land.height(self.at(middle).0) - self.level(middle)) as f64 > ways::GATE_M.value { self.spans[i] = Span { what: PieceWhat::Tunnel, from, to, by_a_way: true, bays: 0, on_another: false }; }
        }
    }

    /// Draws one end out of its direction until it runs the way that is wanted there, outward from
    /// this line and over its end.
    fn lean(&mut self, end: usize, way: f64, tightest_m: f64) {
        let n = self.spots.len();
        let (tip, before) = if end == 0 { (self.spots[0].0, self.spots[1].0) } else { (self.spots[n - 1].0, self.spots[n - 2].0) };
        let turn = super::put::off(way, toward(before, tip)).abs();
        if turn < 0.02 { return; }
        // A line of less than a hundred metres bends as far as it can. With a least of forty that was more than its most, and
        // whoever laid the patch gave up: a railway of 30 metres took a quarter of the country out of the picture.
        let long = (tightest_m.clamp(150.0, 420.0) * turn * 1.2).max(40.0).min(self.long * 0.42);
        // Where the bend begins, and how the line runs there, both as one goes toward the tip.
        let m = if end == 0 { long } else { self.long - long };
        let (from, runs) = self.at(m);
        let runs = if end == 0 { runs + maths::PI } else { runs };
        let (a, b) = (from.step(runs, long * 0.42), tip.step(way, -long * 0.42));
        const STEPS: usize = 12;
        let bend: Vec<(Spot, f64)> = (0..=STEPS).map(|k| {
            let t = k as f64 / STEPS as f64;
            let (p, q, r) = (from.toward(a, t), a.toward(b, t), b.toward(tip, t));
            (p.toward(q, t).toward(q.toward(r, t), t), if end == 0 { long * (1.0 - t) } else { m + long * t })
        }).collect();
        if end == 0 {
            self.spots.retain(|s| s.1 > long + 0.1);
            self.spots.splice(0..0, bend.into_iter().rev());
        } else {
            self.spots.retain(|s| s.1 < m - 0.1);
            self.spots.extend(bend);
        }
    }

    /// A line that is still being built, from its plan. Its locks come last and are not there
    /// yet.
    pub fn planned(sight: &Sight, plan: &LinePlan) -> Option<Course> {
        let kind = sight.facts.way_kinds.get(plan.kind)?;
        let mut course = Course::along(&plan.line, &plan.level_m, &plan.pieces, kind)?;
        // Nobody knows yet how wide it will be: at least a cart's width to either side.
        const HALF_M: f64 = 4.0;
        course.to_the_banks(&sight.land, HALF_M);
        course.under_others(&sight.land);
        course.in_bays();
        Some(course)
    }

    /// Where it meets water. A road that comes to a river aslant is over it for longer than the river is wide. So every
    /// crossing goes on until both edges of the road lie on dry land, or its bank would run out into the
    /// stream; and a bridge stays as high as it is over the river until it is over all of it. But the ways look at
    /// a line every so many metres, and a ferry or a ford of theirs may begin some way up the beach: it is drawn
    /// from where the water is.
    fn to_the_banks(&mut self, land: &land::Land, half: f64) {
        const STEP_M: f64 = 2.0;
        const MOST_M: f64 = 200.0;
        const RAMP_M: f64 = 14.0;
        let is_wet = |at: Spot| land.wet(at).is_some_and(|w| w != land::Wet::Dry);
        let afloat = |c: &Course, m: f64| is_wet(c.at(m).0);
        let wet = |c: &Course, m: f64| { let (at, angle) = c.at(m); [-half, 0.0, half].iter().any(|off| is_wet(at.step(angle + QUARTER, *off))) };
        for i in 0..self.spans.len() {
            let Span { what, mut from, mut to, .. } = self.spans[i];
            if !matches!(what, PieceWhat::Bridge | PieceWhat::Ford | PieceWhat::Ferry) { continue; }
            if what != PieceWhat::Bridge {
                while to - from > STEP_M && !afloat(self, from) { from += STEP_M; }
                while to - from > STEP_M && !afloat(self, to) { to -= STEP_M; }
            }
            let least = if i > 0 { self.spans[i - 1].to } else { 0.0 }.max(from - MOST_M);
            let most = self.spans.get(i + 1).map_or(self.long, |n| n.from).min(to + MOST_M);
            let (mut a, mut b) = (from, to);
            while a - STEP_M > least && wet(self, a) { a -= STEP_M; }
            while b + STEP_M < most && wet(self, b) { b += STEP_M; }
            // A bridge has its foot on the land and not on the edge of it.
            if what == PieceWhat::Bridge { (a, b) = ((a - STEP_M).max(least), (b + STEP_M).min(most)); }
            (self.spans[i].from, self.spans[i].to) = (a, b);
            if what != PieceWhat::Bridge { continue; }
            for (inner, outer, beyond) in [(from, a, (a - RAMP_M).max(0.0)), (to, b, (b + RAMP_M).min(self.long))] {
                if inner == outer { continue; }
                let (deck, foot) = (self.natural_level(inner), self.natural_level(beyond));
                let ends = [(inner, deck), (outer, deck.max(self.natural_level(outer))), (beyond, foot)];
                let (lo, hi) = (inner.min(beyond), inner.max(beyond));
                self.levels.retain(|l| l.0 < lo || l.0 > hi);
                self.levels.extend(ends);
                self.levels.sort_by(|x, y| x.0.total_cmp(&y.0));
            }
        }
        // Nobody builds a bridge from one boat to the next: what ends in the water where a ferry goes on is crossed by the ferry.
        let by_boat = |c: &Course, i: usize| {
            let (s, near) = (c.spans[i], 2.0 * STEP_M);
            let goes_on = |n: Option<&Span>, m: f64| n.is_some_and(|n| n.what == PieceWhat::Ferry && (n.from - m).abs().min((n.to - m).abs()) <= near) && afloat(c, m);
            matches!(s.what, PieceWhat::Bridge | PieceWhat::Ford) && (goes_on(i.checked_sub(1).and_then(|k| c.spans.get(k)), s.from) || goes_on(c.spans.get(i + 1), s.to))
        };
        for i in 0..self.spans.len() { if by_boat(self, i) { self.spans[i].what = PieceWhat::Ferry; } }
        self.spans.dedup_by(|b, a| { let one = a.what == PieceWhat::Ferry && b.what == a.what && b.from - a.to <= 2.0 * STEP_M; if one { a.to = b.to; } one });
        self.spans.retain(|s| s.to - s.from > 1.0);
    }

    /// A track that only wheels have made goes through whatever shallow water lies on it, along the edge of a stream or
    /// across a bay, whether the ways have a ford there or not. Nobody has banked it up there, so nothing of it is seen.
    pub fn wades(&mut self, here: &Here) {
        /// Lakes and bays narrower than the one are not looked for. Where a river or the sea is near one looks at every so many metres of the other.
        const COARSE_M: f64 = 48.0;
        const FINE_M: f64 = 6.0;
        const BY_THE_SEA_M: f32 = 1.5;
        let land = &here.sight.land;
        if self.medium != Medium::Road { return; }
        let wades = |c: &Course, m: f64| !c.spans.iter().any(|s| s.from <= m && m <= s.to) && land.wet(c.at(m).0).is_some_and(|w| w != land::Wet::Dry);
        let n = (self.long / COARSE_M).ceil().max(1.0) as usize;
        let each = self.long / n as f64;
        let mut places = vec![0.0];
        for k in 0..n {
            let (from, to) = (each * k as f64, each * (k + 1) as f64);
            let (middle, _) = self.at((from + to) / 2.0);
            let by_a_river = || here.ix.reaches_in(&base::geo::Bounds::of(&[middle]).grown(each)).into_iter().any(|(r, _)| { let r = &land.reaches[r]; r.line.nearest(middle).is_some_and(|x| x.2 < each / 2.0 + r.bed_m() as f64) });
            if self.natural_level(from).min(self.natural_level(to)) < BY_THE_SEA_M || by_a_river() {
                let fine = (each / FINE_M).ceil() as usize;
                places.extend((1..fine).map(|i| from + each * i as f64 / fine as f64));
            }
            places.push(to);
        }
        // To half a metre: where the water begins between a spot on dry land and one in it.
        let shore = |c: &Course, mut dry: f64, mut wet: f64| { while (wet - dry).abs() > 0.5 { let m = (dry + wet) / 2.0; if wades(c, m) { wet = m } else { dry = m } } wet };
        let ford = |from: f64, to: f64| Span { what: PieceWhat::Ford, from, to, by_a_way: false, bays: 0, on_another: false };
        let mut found: Vec<Span> = Vec::new();
        let (mut begun, mut before): (Option<f64>, f64) = (None, 0.0);
        for m in places {
            match (begun, wades(self, m)) {
                (None, true) => begun = Some(if m == 0.0 { 0.0 } else { shore(self, before, m) }),
                (Some(from), false) => { found.push(ford(from, shore(self, m, before))); begun = None; }
                _ => {}
            }
            before = m;
        }
        if let Some(from) = begun { found.push(ford(from, self.long)); }
        if found.is_empty() { return; }
        self.spans.extend(found);
        self.spans.sort_by(|x, y| x.from.total_cmp(&y.from));
    }

    /// Nobody builds a second bridge inside one that stands there: where two ways of a sort come over the same water in the same place, the
    /// wider bridge carries both, and of two that are alike the older.
    fn shares(&mut self, sight: &Sight, id: LinkId) {
        const STEP_M: f64 = 3.0;
        if !matches!(self.medium, Medium::Road | Medium::Rail) { return; }
        let half = super::around::half_way(sight, id);
        for i in 0..self.spans.len() {
            let s = self.spans[i];
            if s.what != PieceWhat::Bridge || s.by_a_way || s.on_another { continue; }
            let around = base::geo::Bounds::of(&[self.at(s.from).0, self.at(s.to).0]).grown(half);
            for other in sight.ways.links_in(&around, sight.day) {
                let l = &sight.ways.links[other];
                let alike = other != id && sight.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == self.medium) && l.pieces.iter().any(|p| matches!(p.what, PieceWhat::Bridge | PieceWhat::Viaduct));
                if !alike { continue; }
                let wide = super::around::half_way(sight, other);
                if wide < half || (wide == half && other > id) { continue; }
                let Some(o) = Course::plain(sight, other) else { continue };
                // Where on the other's bridge it lies, if it does.
                let on = |m: f64| {
                    let at = self.at(m).0;
                    let k = o.nearest(at);
                    (o.at(k).0.far(at) < wide && o.spans.iter().any(|s| matches!(s.what, PieceWhat::Bridge | PieceWhat::Viaduct) && s.from <= k && k <= s.to)).then(|| o.level(k))
                };
                let n = ((s.to - s.from) / STEP_M).ceil().max(2.0) as usize;
                let place = |k: usize| maths::lerp(s.from, s.to, k as f64 / n as f64);
                let all: Vec<Option<f32>> = (0..=n).map(|k| on(place(k))).collect();
                let first = all.iter().take_while(|x| x.is_some()).count();
                let last = all.iter().rev().take_while(|x| x.is_some()).count();
                // So little of its own that it would be a stump.
                let whole = (first + last) as f64 > 0.75 * all.len() as f64;
                let (first, last) = if whole { (all.len(), 0) } else { (first, last) };
                if first.max(last) < 2 { continue; }
                let (a, z) = (if first > 1 { place(first - 1) } else { s.from }, if last > 1 { place(all.len() - last) } else { s.to });
                // As high as the deck on which it lies.
                let on_it = |m: f64| (first > 1 && m <= a) || (last > 1 && m >= z);
                self.levels.retain(|l| l.0 < s.from || l.0 > s.to || !on_it(l.0));
                self.levels.extend(all.iter().enumerate().map(|(k, x)| (place(k), *x)).filter(|(m, _)| on_it(*m)).filter_map(|(m, x)| x.map(|x| (m, x))));
                self.levels.sort_by(|x, y| x.0.total_cmp(&y.0));
                let part = |from: f64, to: f64, on_another: bool| Span { from, to, bays: 0, on_another, ..s };
                let parts = if whole { vec![part(s.from, s.to, true)] } else { [part(s.from, a, true), part(a, z, false), part(z, s.to, true)].into_iter().filter(|s| s.to - s.from > 0.5).collect() };
                self.spans.splice(i..=i, parts);
                return self.shares(sight, id);
            }
        }
    }

    /// Lays every bridge out in straight pieces, and the way itself goes from joint to joint with it, or the one would bend under the
    /// other. One over a river is straight from bank to bank, however the track came down to the water that was there before it. A long one
    /// on a bend takes so many pieces that none of them leaves the bend by much.
    fn in_bays(&mut self) {
        const STRAIGHT_M: f64 = 120.0;
        const BAY_M: f64 = 48.0;
        for i in 0..self.spans.len() {
            let Span { what, from, to, bays, .. } = self.spans[i];
            if bays > 0 || !matches!(what, PieceWhat::Bridge | PieceWhat::Viaduct) { continue; }
            let long = to - from;
            let (p, q) = (self.at(from).0, self.at(to).0);
            let (low, high) = (self.natural_level(from), self.natural_level(to));
            let strays = self.spots.iter().filter(|s| from < s.1 && s.1 < to).map(|s| super::around::off_stretch(p, q, s.0)).fold(0.0, f64::max);
            let rises = self.levels.iter().filter(|l| from < l.0 && l.0 < to).map(|l| (l.1 - maths::lerp(low as f64, high as f64, (l.0 - from) / long) as f32).abs()).fold(0.0, f32::max);
            let bays = if what == PieceWhat::Bridge && (long <= STRAIGHT_M || (strays < 0.05 * long.min(400.0) && rises < 1.0)) { 1 } else { (long / BAY_M).ceil().max(1.0) as usize };
            self.spans[i].bays = bays;
            let joints: Vec<(f64, Spot, f32)> = (0..=bays).map(|k| { let m = maths::lerp(from, to, k as f64 / bays as f64); (m, self.at(m).0, self.natural_level(m)) }).collect();
            self.spots.retain(|s| s.1 < from - 0.01 || s.1 > to + 0.01);
            self.spots.extend(joints.iter().map(|j| (j.1, j.0)));
            self.spots.sort_by(|a, b| a.1.total_cmp(&b.1));
            self.levels.retain(|l| l.0 < from - 0.01 || l.0 > to + 0.01);
            self.levels.extend(joints.iter().map(|j| (j.0, j.2)));
            self.levels.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }

    fn along(line: &Line, level_m: &[f32], pieces: &[Piece], kind: &WayKind) -> Option<Course> {
        if line.0.len() < 2 { return None; }
        let mut along = Vec::with_capacity(line.0.len());
        let mut sum = 0.0;
        for (i, s) in line.0.iter().enumerate() {
            if i > 0 { sum += line.0[i - 1].far(*s); }
            along.push(sum);
        }
        if sum < 1.0 { return None; }
        let levels = along.iter().enumerate().map(|(i, m)| (*m, level_m.get(i).or(level_m.last()).copied().unwrap_or(0.0))).collect();
        Some(Course { long: sum, medium: kind.medium, spots: rounded(&line.0, &along, kind.tightest_m.max(4.0)), levels, locks: Vec::new(), spans: spans(pieces, sum), formed: Vec::new(), of: None, low: Vec::new() })
    }

    /// The spot so many metres along, and the direction there.
    pub fn at(&self, m: f64) -> (Spot, f64) {
        let i = self.spots.partition_point(|s| s.1 <= m).clamp(1, self.spots.len() - 1);
        let (a, b) = (self.spots[i - 1], self.spots[i]);
        let t = if b.1 > a.1 { ((m - a.1) / (b.1 - a.1)).clamp(0.0, 1.0) } else { 0.0 };
        (a.0.toward(b.0, t), toward(a.0, b.0))
    }

    fn natural_level(&self, m: f64) -> f32 {
        let i = self.levels.partition_point(|l| l.0 <= m).clamp(1, self.levels.len() - 1);
        let (a, b) = (self.levels[i - 1], self.levels[i]);
        let t = if b.0 > a.0 { ((m - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
        a.1 + (b.1 - a.1) * t as f32
    }

    /// Metres above the sea of the way itself.
    pub fn level(&self, m: f64) -> f32 {
        // Within a slope with locks the water stands as the lock before it left it.
        let k = self.locks.partition_point(|l| l.at <= m);
        let before = k.checked_sub(1).map(|i| self.locks[i]);
        let after = self.locks.get(k);
        match (before, after) {
            (Some(l), Some(n)) if (l.to - n.from).abs() < 0.05 => l.to,
            (Some(l), _) if m - l.at < l.half + 60.0 => l.to,
            (_, Some(n)) if n.at - m < n.half + 60.0 => n.from,
            _ => self.natural_level(m),
        }
    }

    /// What holds it at a place, if it is not the ground.
    pub fn span(&self, m: f64) -> Option<PieceWhat> { self.spans.iter().find(|s| m > s.from && m < s.to).map(|s| s.what) }

    /// Is the end of a tunnel so near?
    pub fn by_a_mouth(&self, m: f64, within: f64) -> bool {
        self.spans.iter().filter(|s| s.what == PieceWhat::Tunnel).any(|s| (m <= s.from && s.from - m < within) || (m >= s.to && m - s.to < within))
    }

    fn drawn_locks(&self, pieces: &[Piece]) -> Vec<Lock> {
        let real: Vec<&Piece> = pieces.iter().filter(|p| p.what == PieceWhat::Lock).collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i < real.len() {
            let mut j = i;
            while j + 1 < real.len() && (real[j + 1].from_m - real[j].to_m) as f64 <= FLIGHT_M { j += 1; }
            let (a, b) = (real[i].from_m as f64, real[j].to_m as f64);
            let (from, to) = (self.natural_level((a - 5.0).max(0.0)), self.natural_level((b + 5.0).min(self.long)));
            let count = ((j - i + 1) as f64).min(given::LOCKS.value.max(((to - from).abs() as f64 / given::LOCK_LIFTS_M.value).ceil())).max(1.0) as usize;
            let room = (b - a).max(50.0) / count as f64;
            let half = (room * 0.42).clamp(14.0, 34.0);
            let middle = (a + b) / 2.0;
            for k in 0..count {
                let t = |k: usize| from + (to - from) * k as f32 / count as f32;
                out.push(Lock { at: (middle + room * (k as f64 + 0.5 - count as f64 / 2.0)).clamp((half + BASIN_M).min(self.long / 2.0), (self.long - half - BASIN_M).max(self.long / 2.0)), half, from: t(k), to: t(k + 1) });
            }
            i = j + 1;
        }
        // A level stretch may not be left between two slopes at two heights.
        for k in 1..out.len() {
            if (out[k].from - out[k - 1].to).abs() < 0.6 { out[k].from = out[k - 1].to; }
        }
        out
    }
}

/// Which way a railway goes on over one of its ends, if another goes on from there: between the two
/// directions if each is the other's, and along the main line for one that only joins it.
fn goes_on(sight: &Sight, id: LinkId, end: usize) -> Option<f64> {
    let ways = &sight.ways;
    let node = ways.links[id].ends[end];
    let at = ways.nodes.get(node)?.at;
    // Out from the node along each line, and how long that is.
    let lines: Vec<(LinkId, f64, f64)> = ways.nodes[node]
        .links
        .iter()
        .copied()
        .filter(|l| ways.links[*l].closed.is_none_or(|c| c > sight.day) && sight.facts.way_kinds.get(ways.links[*l].kind).is_some_and(|k| k.medium == Medium::Rail && k.wide_m > 5.0))
        .filter_map(|l| {
            let line = &ways.links[l].line;
            let long = line.length_m();
            let from_here = line.0.first()?.far(at) <= line.0.last()?.far(at);
            let look = 30.0f64.min(long * 0.5);
            Some((l, toward(at, line.at(if from_here { look } else { long - look })?.0), long))
        })
        .collect();
    let own = lines.iter().find(|l| l.0 == id)?;
    // How far from straight on it is from one to the other.
    let bent = |a: &(LinkId, f64, f64), b: &(LinkId, f64, f64)| super::put::off(b.1, a.1 + maths::PI).abs();
    let best = |a: &(LinkId, f64, f64)| lines.iter().filter(|b| b.0 != a.0).min_by(|x, y| bent(a, x).total_cmp(&bent(a, y)).then(x.0.cmp(&y.0))).copied();
    let on = best(own)?;
    if bent(own, &on) > 1.4 { return None; }
    let back = best(&on)?;
    if back.0 != id {
        // It joins a line that goes through: along that one, whichever way is nearer.
        let through = [on.1, on.1 + maths::PI];
        return through.into_iter().min_by(|a, b| super::put::off(*a, own.1 + maths::PI).abs().total_cmp(&super::put::off(*b, own.1 + maths::PI).abs()));
    }
    // A short piece is the platforms of a station, and does not bend for the line that comes to it.
    let weigh = |l: &(LinkId, f64, f64)| if l.2 < 700.0 { 5.0 } else { 1.0 };
    let (out, turn) = (own.1 + maths::PI, super::put::off(on.1, own.1 + maths::PI));
    Some(out + turn * weigh(&on) / (weigh(&on) + weigh(own)))
}

/// Metres of bank on either side of a water so wide, which the picture fills with water too.
fn banks_m(wide_m: f64) -> f64 { land::bed_of(wide_m as f32) as f64 / 2.0 - wide_m / 2.0 }

/// What does not lie on the ground, as long as the picture has it: a bridge spans the river
/// from bank to bank, as it is drawn.
fn spans(pieces: &[Piece], long: f64) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    for p in pieces {
        let (a, b) = (p.from_m as f64, p.to_m as f64);
        let more = match p.what {
            PieceWhat::Bridge => banks_m(((b - a) - 2.0 * ABUT_M).max(2.0)),
            PieceWhat::Ford | PieceWhat::Ferry => banks_m(b - a),
            PieceWhat::Viaduct | PieceWhat::Tunnel => 0.0,
            PieceWhat::Level | PieceWhat::Cutting | PieceWhat::Bank | PieceWhat::Lock | PieceWhat::Rope | PieceWhat::OpenSea => continue,
        };
        let new = Span { what: p.what, from: (a - more).max(0.0), to: (b + more).min(long), by_a_way: false, bays: 0, on_another: false };
        match out.last_mut() {
            // Two stretches of a viaduct on either side of a pier are one.
            Some(last) if last.what == new.what && new.from - last.to < 1.0 => last.to = new.to,
            // A bridge that grew into a viaduct gives way to it.
            Some(last) if new.from < last.to => {
                let from = last.to;
                out.push(Span { from, ..new });
            }
            _ => out.push(new),
        }
    }
    out.retain(|s| s.to - s.from > 1.0);
    out
}

/// Each corner taken off by a bend, as wide as the kind of way turns and the stretches on
/// either side allow.
fn rounded(line: &[Spot], along: &[f64], tightest_m: f64) -> Vec<(Spot, f64)> {
    let n = line.len();
    let mut out = Vec::with_capacity(n * 3);
    out.push((line[0], along[0]));
    for i in 1..n - 1 {
        let (a, b, c) = (line[i - 1], line[i], line[i + 1]);
        let turn = super::put::off(toward(b, c), toward(a, b)).abs();
        let (before, after) = (along[i] - along[i - 1], along[i + 1] - along[i]);
        if turn < 0.03 || before < 0.5 || after < 0.5 {
            out.push((b, along[i]));
            continue;
        }
        let cut = (tightest_m * maths::tan((turn / 2.0).min(1.3))).max(3.0).min(before * 0.48).min(after * 0.48);
        let (p, q) = (b.toward(a, cut / before), b.toward(c, cut / after));
        let steps = ((turn / 0.12).ceil() as usize).clamp(2, 8);
        for k in 0..=steps {
            let t = k as f64 / steps as f64;
            out.push((p.toward(b, t).toward(b.toward(q, t), t), along[i] - cut + 2.0 * cut * t));
        }
    }
    out.push((line[n - 1], along[n - 1]));
    out.dedup_by(|b, a| b.0 == a.0);
    if out.len() < 2 { out = vec![(line[0], along[0]), (line[n - 1], along[n - 1])]; }
    out
}
