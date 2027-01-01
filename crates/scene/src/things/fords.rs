//! Where a road goes through a river: shallow water over gravel, the banks worn down by wheels and hooves, and stones on one side for
//! whoever goes on foot. The ground itself lays the water (`ground::lay`), and is told here where it is shallow.

use super::course::{Course, Span};
use super::put::*;
use crate::GroundInk;
use crate::inner::{Bench, Ford};
use base::*;
use glam::Vec3;
use kit::Detail;

/// A wider water has no stones: whoever goes on foot takes his shoes off.
const STONES_OVER_M: f64 = 34.0;
/// How far up a bank the wheels have worn it, and how much wider than the road.
const WORN_M: f64 = 15.0;
const SPLAYS: f64 = 1.9;

pub(super) fn put(b: &mut Bench, course: &Course, s: &Span, half: f64) {
    if b.detail == Detail::Far { return; }
    // From where to where it is under water as that is drawn, which is wider than life.
    const STEP_M: f64 = 1.0;
    const LOOKS_M: f64 = 30.0;
    let is_wet = |m: f64| { let (x, y) = course.at(m).0.m(); b.courses.bank([x, y]).is_some_and(|k| k.off < 0.0) };
    let (lo, hi) = ((s.from - LOOKS_M).max(0.0), (s.to + LOOKS_M).min(course.long));
    let middle = (s.from + s.to) / 2.0;
    let steps = ((hi - lo) / STEP_M) as usize;
    let Some(first) = (0..=steps).map(|k| lo + k as f64 * STEP_M).filter(|m| is_wet(*m)).min_by(|p, q| (p - middle).abs().total_cmp(&(q - middle).abs())) else { return };
    let (mut from, mut to) = (first, first);
    while from > lo && is_wet(from - STEP_M) { from -= STEP_M; }
    while to < hi && is_wet(to + STEP_M) { to += STEP_M; }
    let (p, q) = (course.at(from), course.at(to));
    if !touches(b, &[p.0.step(p.1, -WORN_M), q.0.step(q.1, WORN_M)]) { return; }
    let (px, py) = p.0.m();
    let (qx, qy) = q.0.m();
    b.fords.push(Ford { ends: [[px, py], [qx, qy]], half: half * SPLAYS });
    // The ramps: as wide as the road where they begin, and wider at the water.
    for ((at, angle), out) in [(p, -1.0), (q, 1.0)] {
        let side = |along: f64, by: f64| at.step(angle, along * out).step(angle + QUARTER, by);
        let wide = half * SPLAYS;
        b.taken.push((Ring(vec![side(-2.0, -wide), side(-2.0, wide), side(WORN_M * 0.45, half * 1.35), side(WORN_M, half), side(WORN_M, -half), side(WORN_M * 0.45, -half * 1.35)]), GroundInk::Gravel));
    }
    if b.detail == Detail::Near && to - from < STONES_OVER_M { stones(b, course, from, to, half); }
}

/// Flat stones, a large step from one to the next, for people who are drawn larger than life.
fn stones(b: &mut Bench, course: &Course, from: f64, to: f64, half: f64) {
    const EACH_M: f64 = 2.7;
    const OVER_WATER_M: f64 = 0.28;
    let many = ((to - from + 1.0) / EACH_M).round().max(1.0) as usize;
    for k in 0..=many {
        let m = maths::lerp(from - 0.5, to + 0.5, k as f64 / many as f64);
        let (on, angle) = course.at(m.clamp(0.0, course.long));
        let own = luck(key_of("stepping stone"), "how it lies").nth(on.x as i64 * 31 + on.y as i64);
        let at = on.step(angle + QUARTER, half * SPLAYS + 1.6 + own.why("off").between(-0.3, 0.3));
        if !b.mine(at) { continue; }
        let (x, y) = at.m();
        let Some(bank) = b.courses.bank([x, y]).filter(|k| k.off < 0.6) else { continue };
        let (level, turn) = ((bank.level + OVER_WATER_M) as f32, own.why("turned").between(0.0, maths::TAU));
        const CORNERS: usize = 6;
        let ring = |wide: f64| -> Vec<Spot> { (0..CORNERS).map(|c| at.step(turn + maths::TAU * c as f64 / CORNERS as f64, wide * if c % 2 == 0 { 1.0 } else { 0.84 })).collect() };
        let (top, foot) = (ring(0.85), ring(1.05));
        let tract = tract_of(b, at);
        let above: Vec<[f32; 3]> = top.iter().map(|s| at_level(b, *s, level)).collect();
        face(&mut b.shaped, &above, GroundInk::Rock3, tract, Vec3::Y);
        for c in 0..CORNERS {
            let d = (c + 1) % CORNERS;
            let corners = [at_level(b, foot[c], level - 0.9), at_level(b, foot[d], level - 0.9), above[d], above[c]];
            let out = turn + maths::TAU * (c as f64 + 0.5) / CORNERS as f64;
            face(&mut b.shaped, &corners, GroundInk::Rock3, tract, Vec3::new(maths::cos(out) as f32, 0.2, -maths::sin(out) as f32));
        }
    }
}
