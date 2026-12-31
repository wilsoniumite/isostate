//! Building looks like work (design page 16): poles or tubes round whatever is rising, a
//! crane where it is large, heaps of what is being used, and hands. All of it stands as long
//! as the work takes, because it is drawn from how far the work has come.

use super::put::*;
use crate::inner::Bench;
use base::*;
use board::Thing;
use kit::{Detail, Ink, PersonState, PieceWhat};

/// Tubes of steel came into use between the wars; before that, poles and rope.
pub(super) fn steel(year: i32) -> bool { year >= 1925 }

/// A scaffold round a building of this size in life. It rises a little ahead of the walls.
#[allow(clippy::too_many_arguments)]
pub(super) fn round(b: &mut Bench, at: Spot, faces: f64, size: [f64; 3], level: f32, done: f32, year: i32, of: Thing) {
    let [wide, deep, tall] = size;
    // Once the roof is on, the scaffold comes down.
    if done < 0.04 || done > 0.97 { return heaps(b, at, faces, size, level, of); }
    let high = (tall * (done as f64 + 0.15).min(1.0)).max(2.5);
    let what = PieceWhat::Scaffold { wide: dm(wide + 1.6, 1.0), deep: dm(deep + 1.6, 1.0), tall: dm(high, 2.0), steel: steel(year) };
    Item::new(what, at, faces, of).level(level).put(b);
    heaps(b, at, faces, size, level, of);
}

/// Brick, sand and somebody with a barrow, in front of the work.
pub(super) fn heaps(b: &mut Bench, at: Spot, faces: f64, size: [f64; 3], level: f32, of: Thing) {
    if b.detail != Detail::Near { return; }
    // Between the scaffold and the paving there is a strip a barrow wide.
    let f = Frame::new(at, faces);
    let front = size[1] / 2.0 * LARGE + 2.2;
    for (i, (ink, wide)) in [(Ink::RedBrick, 1.0), (Ink::Sand, 1.4)].into_iter().enumerate() {
        let v = size[0] * LARGE * (0.28 - 0.5 * i as f64);
        Item::new(PieceWhat::Heap { ink, wide: dm(wide, 0.2) }, f.spot(front, v), faces, of).level(level).put(b);
    }
    let dress = super::people::dress(super::seen::year(&b.bounds, b.when.day));
    Item::new(PieceWhat::Person { dress, state: PersonState::Working }, f.spot(front, 0.6), faces + maths::PI, of).level(level).put(b);
    Item::new(PieceWhat::Person { dress, state: PersonState::Barrow }, f.spot(front + 2.4, size[0] * LARGE * 0.12), faces + QUARTER, of).turn(2).level(level).put(b);
}

/// A crane for whatever is larger than a house: sheers of timber, then steam, then a tower.
pub(super) fn crane(b: &mut Bench, at: Spot, faces: f64, tall_m: f64, level: f32, year: i32, of: Thing) {
    if tall_m < 9.0 { return; }
    let kind = crane_kind(year);
    let tall = if kind >= 2 { tall_m + 12.0 } else { (tall_m * 1.2).min(18.0) };
    Item::new(PieceWhat::Crane { tall: dm(tall, 3.0), kind }, at, faces, of).level(level).put(b);
}
/// 0 is worked by hand, 1 by steam, 2 is a tower with a long arm.
pub(super) fn crane_kind(year: i32) -> u8 { if year < 1850 { 0 } else if year < 1935 { 1 } else { 2 } }
