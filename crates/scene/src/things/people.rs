//! People, seen only from close by: walkers in the streets, hands at a gate, buyers round
//! the stalls. Each age has its own dress.

use super::{houses, seen};
use super::index::Here;
use super::put::*;
use crate::Mover;
use crate::inner::Bench;
use base::*;
use board::Thing;
use kit::{PersonState, Piece, PieceWhat};
use std::sync::Arc;

/// Which of the four ages of dress a year belongs to.
pub(crate) fn dress(year: i32) -> u8 { match year { ..1815 => 0, 1815..1914 => 1, 1914..1965 => 2, _ => 3 } }

/// Metres a second that people are drawn to walk: larger than life they take larger steps.
const WALKS: f32 = 1.35 * 1.6;

/// How somebody goes along: one in four carries something, and one in four is still out at night.
pub(super) fn on_foot(own: Chance) -> PersonState {
    match (own.why("carries something").happens(0.25), own.why("out late").happens(0.25)) {
        (true, true) => PersonState::Carrying,
        (false, true) => PersonState::Walking,
        (true, false) => PersonState::Buying,
        (false, false) => PersonState::Passing,
    }
}

/// Walkers along both sides of a street, going to its end and back.
pub(super) fn in_the_street(b: &mut Bench, here: &Here, id: StreetId, houses: usize) {
    let s = &here.sight.land.streets[id];
    let half = s.half_m as f64;
    let many = houses::walkers(houses).min(24);
    if many == 0 { return; }
    let long = s.line.length_m();
    let steps = ((long / 14.0).ceil() as usize).max(1);
    // A river is drawn wider than life, and along a quay one side of the street may lie under it.
    let dry = |at: Spot| { let (x, y) = at.m(); b.courses.bank([x, y]).is_none_or(|k| k.off > 0.8) };
    let lines: Vec<Arc<Vec<[f32; 3]>>> = [1.0, -1.0]
        .iter()
        .map(|side| {
            let walk = (0..=steps).filter_map(|i| s.line.at(long * i as f64 / steps as f64)).filter_map(|(at, angle)| {
                let beside = |by: f64| at.step(angle + side * QUARTER, by);
                [half - 1.3, 0.0, 1.3 - half, -half - 3.0].into_iter().map(beside).find(|s| dry(*s)).map(|s| b.place(s, 0.06))
            });
            Arc::new(walk.collect())
        })
        .collect();
    for i in 0..many {
        let own = luck(s.key, "somebody in the street").nth(i as i64);
        let begins = own.why("where").unit();
        // The patch in which a walker sets out has the whole walk.
        let Some((from, _)) = s.line.at(long * begins) else { continue };
        if !b.mine(from) || lines[i % 2].len() < 2 { continue; }
        let piece = b.pieces.row(Piece { what: PieceWhat::Person { dress: dress(seen::year(&b.bounds, b.when.day)), state: on_foot(own) }, turn: turn_of(own) });
        b.movers.push(Mover {
            pieces: vec![piece],
            line: lines[i % 2].clone(),
            metres_a_second: WALKS * own.why("how fast").between(0.8, 1.2) as f32,
            begins: begins as f32,
            back: true,
            fades: [false; 2],
            larger: 1.0,
            home: Vec::new(),
            dust: 0.0,
            of: Thing::Street(id),
        });
    }
}

/// So many people standing about a spot, each looking at it.
pub(super) fn about(b: &mut Bench, middle: Spot, from_m: f64, to_m: f64, many: usize, state: PersonState, key: Key, level: Option<f32>, of: Thing) {
    about_where(b, middle, [from_m, to_m], many, state, key, level, of, &|_| true);
}

/// The same where not every spot will do. Whoever finds none in a few tries stays at home.
#[allow(clippy::too_many_arguments)]
pub(super) fn about_where(b: &mut Bench, middle: Spot, reach: [f64; 2], many: usize, state: PersonState, key: Key, level: Option<f32>, of: Thing, will_do: &dyn Fn(Spot) -> bool) {
    let dress = dress(seen::year(&b.bounds, b.when.day));
    for i in 0..many {
        let own = luck(key, "somebody standing there").nth(i as i64);
        let spot = |own: Chance| {
            let angle = maths::TAU * (i as f64 + own.why("where").unit() * 0.7) / many as f64;
            (angle, middle.step(angle, own.why("how far").between(reach[0], reach[1])))
        };
        let Some((angle, at)) = std::iter::once(own).chain((1..5).map(|k| own.nth(k))).map(spot).find(|s| will_do(s.1)) else { continue };
        let mut item = Item::new(PieceWhat::Person { dress, state }, at, angle + maths::PI, of).turn(turn_of(own));
        if let Some(z) = level { item = item.level(z); }
        item.put(b);
    }
}
