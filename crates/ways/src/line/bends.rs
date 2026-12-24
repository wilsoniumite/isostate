//! Pulling a line straight and rounding its corners.
//!
//! The search goes from place to place and so in short straight steps. Here each corner is
//! shifted a little to either side, or left out, whenever that makes the whole cheaper: the
//! ground it crosses, the length, and what the bends cost those who go round them. Those who
//! pay for a straight line are the many who use it, so a busy way loses more of its corners.

use super::search::{Between, Mark, Pounds, corner, straight};
use super::{Case, beyond};
use crate::relief::{CELL_M, WET};
use base::*;

/// The finished course on the map, before its heights are settled.
pub(crate) struct Course {
    pub line: Vec<Spot>,
    pub along: Vec<f64>,
    /// How far along each mark lies, and the height the search gave it.
    pub guide: Vec<(f64, f64)>,
    /// Stretches on old ways and in streets.
    pub ridden: Vec<Ridden>,
    /// Stretches on a ferry.
    pub afloat: Vec<(f64, f64)>,
}

/// From where to where the course follows a track, and which part of the track that is.
pub(crate) struct Ridden { pub from: f64, pub to: f64, pub track: u32, pub part: [f64; 2] }

impl Course {
    pub fn long(&self) -> f64 { self.along.last().copied().unwrap_or(0.0) }

    /// The track that is followed at a place, and how far along it.
    pub fn track_at(&self, along: f64) -> Option<(u32, f64)> {
        let r = self.ridden.iter().find(|r| r.from <= along && along <= r.to)?;
        let share = if r.to > r.from { (along - r.from) / (r.to - r.from) } else { 0.0 };
        Some((r.track, maths::lerp(r.part[0], r.part[1], share)))
    }
}

/// May the corner here be shifted or left out? Not on an old way, not on a ferry, and not where
/// one goes on board: what lies behind a landing is land, and has to be built on. And not where
/// whoever asked wants the line to go by.
fn free(c: &Case, marks: &[Mark], i: usize) -> bool { marks[i].on.is_none() && !marks[i - 1..=i + 1].iter().any(|m| m.afloat) && !c.via.contains(&marks[i].at) }

/// A boat goes straight across. Leaves out what the search went by on the water, but for one
/// place between two landings.
fn straight_across(c: &Case, marks: &mut Vec<Mark>) {
    let mut i = 1;
    while i + 1 < marks.len() {
        let (a, b) = (marks[i - 1], marks[i + 1]);
        // A landing lies on the bank, and the water begins somewhere before it.
        let bank = if a.afloat && b.afloat { 0.0 } else { CELL_M };
        if marks[i].afloat && (a.afloat || b.afloat) && c.relief.afloat(a.at, b.at, WET, bank) { marks.remove(i); } else { i += 1; }
    }
}

/// Shifts and drops corners as long as it pays.
pub(crate) fn settle(c: &Case, mut marks: Vec<Mark>, step: f64) -> Vec<Mark> {
    let mut between = Between::default();
    straight_across(c, &mut marks);
    // A straighter line may be worth more to those who will use it than it costs, and still
    // take coin that is not there. So what is left to be spent is counted along.
    let spent: f64 = marks.windows(2).filter_map(|m| straight(c, &m[0], &m[1], &mut between)).map(|p| p.build).sum();
    let mut spare = c.bill.ask.most - spent;
    let better = |new: &Pounds, old: &Pounds, spare: f64| new.all <= old.all && new.build - old.build <= spare.max(0.0);
    // Two corners on one spot, where an old way ends and the next begins, are kept: they
    // tell which way is followed.
    for round in 0..3 {
        let shift = step * [0.4, 0.2, 0.1][round];
        let mut i = 1;
        while i + 1 < marks.len() {
            if !free(c, &marks, i) {
                i += 1;
                continue;
            }
            let now = around(c, &marks, i, Some(marks[i]), &mut between);
            // Without it
            let without = around(c, &marks, i, None, &mut between);
            let mut best = now.unwrap_or(Pounds::NO_WAY);
            if let Some(w) = without.filter(|w| better(w, &best, spare)) {
                spare += best.build - w.build;
                marks.remove(i);
                continue;
            }
            let (a, b) = (marks[i - 1].at, marks[i + 1].at);
            let angle = maths::atan2(b.y as f64 - a.y as f64, b.x as f64 - a.x as f64) + maths::PI / 2.0;
            let old = marks[i];
            let on_ground = (old.high - old.ground).abs() < 2.0;
            for side in [-1.0, 1.0] {
                let at = old.at.step(angle, side * shift);
                if beyond(c.relief, at.x as f64, at.y as f64) { continue; }
                let ground = c.relief.high_at(at);
                // It keeps its height, or lies on the ground there if it did here.
                let on_it = (on_ground || c.bill.drapes).then_some(ground).filter(|g| *g != old.high);
                for high in [Some(old.high), on_it].into_iter().flatten() {
                    let moved = Mark { at, high, ground, ..old };
                    let Some(cost) = around(c, &marks, i, Some(moved), &mut between) else { continue };
                    if cost.all < best.all && better(&cost, &best, spare) {
                        spare += best.build - cost.build;
                        best = cost;
                        marks[i] = moved;
                    }
                }
            }
            i += 1;
        }
    }
    marks
}

/// What the two stretches and the three corners at a mark cost, with this in its place, or
/// with nothing there. None where the line cannot go so.
fn around(c: &Case, marks: &[Mark], i: usize, put: Option<Mark>, between: &mut Between) -> Option<Pounds> {
    let mut line: [Option<Mark>; 5] = [None; 5];
    let mut n = 0;
    let mut add = |m: Option<Mark>| {
        if m.is_some() {
            line[n] = m;
            n += 1;
        }
    };
    add(i.checked_sub(2).map(|k| marks[k]));
    let first = usize::from(i >= 2);
    add(Some(marks[i - 1]));
    add(put);
    add(Some(marks[i + 1]));
    add(marks.get(i + 2).copied());
    let line: Vec<Mark> = line.into_iter().flatten().collect();
    let last = first + if put.is_some() { 2 } else { 1 };
    let mut sum = Pounds::used(0.0);
    for k in first..last {
        let one = straight(c, &line[k], &line[k + 1], between)?;
        sum = Pounds { build: sum.build + one.build, all: sum.all + one.all };
    }
    for k in 1..line.len() - 1 { sum.all += corner(c, &line[k - 1], &line[k], &line[k + 1])?; }
    Some(sum)
}

/// Rounds the corners: each with a curve so many times the tightest there may be, or as
/// wide as the stretches beside it leave room for.
pub(crate) fn round(c: &Case, marks: &[Mark], easy: f64) -> Course {
    let mut out = Course { line: vec![marks[0].at], along: vec![0.0], guide: vec![(0.0, marks[0].high)], ridden: Vec::new(), afloat: Vec::new() };
    let one_track = |a: &Mark, b: &Mark| match (a.on, b.on) {
        (Some((t, x)), Some((u, y))) if t == u => Some((t, x as f64, y as f64)),
        _ => None,
    };
    for k in 1..marks.len() {
        let (a, b) = (&marks[k - 1], &marks[k]);
        let begins = out.guide[k - 1].0;
        if let Some((track, x, y)) = one_track(a, b) {
            for s in c.tracks[track as usize].between(x, y) { put(&mut out, s); }
            put(&mut out, b.at);
            let at = out.long();
            out.guide.push((at, b.high));
            out.ridden.push(Ridden { from: begins, to: at, track, part: [x, y] });
            continue;
        }
        let next = marks.get(k + 1).filter(|d| one_track(b, d).is_none());
        match next {
            Some(d) => curve(c, &mut out, a.at, b, d.at, easy),
            None => {
                put(&mut out, b.at);
                let at = out.long();
                out.guide.push((at, b.high));
            }
        }
        if a.afloat || b.afloat { out.afloat.push((begins, out.guide[k].0)); }
    }
    out
}

/// Two spots nearer to each other than this are one. An old way is left and joined at places
/// that were rounded to centimetres, and beside a corner of its own the line would go back by
/// one.
const ONE_SPOT_M: f64 = 0.05;

fn put(out: &mut Course, s: Spot) {
    let n = out.line.len();
    let last = out.line[n - 1];
    if last == s { return; }
    if n > 1 && last.far(s) < ONE_SPOT_M {
        out.line[n - 1] = s;
        out.along[n - 1] = out.along[n - 2] + out.line[n - 2].far(s);
        return;
    }
    out.along.push(out.long() + last.far(s));
    out.line.push(s);
}

/// Goes round the corner at b on the arc of a circle that touches both stretches.
fn curve(c: &Case, out: &mut Course, a: Spot, b: &Mark, d: Spot, easy: f64) {
    let ((ax, ay), (bx, by), (dx, dy)) = (a.m(), b.at.m(), d.m());
    let (l1, l2) = (a.far(b.at), b.at.far(d));
    let done = |out: &mut Course, middle: Option<f64>| {
        let at = middle.unwrap_or(out.long());
        out.guide.push((at, b.high));
    };
    if l1 < 1.0 || l2 < 1.0 {
        put(out, b.at);
        return done(out, None);
    }
    let (u, v) = ([(bx - ax) / l1, (by - ay) / l1], [(dx - bx) / l2, (dy - by) / l2]);
    let (dot, cross) = (u[0] * v[0] + u[1] * v[1], u[0] * v[1] - u[1] * v[0]);
    let half = maths::sqrt(((1.0 - dot) / (1.0 + dot).max(1.0e-6)).max(0.0));
    if half < 0.005 {
        put(out, b.at);
        return done(out, None);
    }
    // Half of each stretch belongs to the corner at its other end.
    let touch = (c.bill.tightest * easy * half).min(0.5 * l1.min(l2));
    let radius = touch / half;
    let angle = 2.0 * maths::atan2(half, 1.0);
    // So many straight pieces that none turns by more than some eight degrees, or is
    // shorter than a cart.
    let pieces = (angle / 0.14).ceil().min((radius * angle / 5.0).ceil()).max(1.0) as usize;
    let side = if cross >= 0.0 { 1.0 } else { -1.0 };
    let begin = [bx - u[0] * touch, by - u[1] * touch];
    let middle = [begin[0] - u[1] * radius * side, begin[1] + u[0] * radius * side];
    let arm = [begin[0] - middle[0], begin[1] - middle[1]];
    let mut half_way = None;
    for k in 0..=pieces {
        let turn = angle * side * k as f64 / pieces as f64;
        let (cos, sin) = (maths::cos(turn), maths::sin(turn));
        put(out, Spot::from_m(middle[0] + arm[0] * cos - arm[1] * sin, middle[1] + arm[0] * sin + arm[1] * cos));
        if half_way.is_none() && 2 * k >= pieces { half_way = Some(out.long()); }
    }
    done(out, half_way);
}
