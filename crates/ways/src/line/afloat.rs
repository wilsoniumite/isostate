//! Lines that are not laid on the ground: over water, through the air, and down a river that
//! is to be made fit for boats.

use super::bill::locks_for;
use crate::given::*;
use crate::kept::in_cm;
use crate::lanes::sail;
use crate::net::alongs;
use crate::relief::{LAKE, SEA};
use crate::water::thinned;
use crate::{LineAsk, LinePlan, LinePrices, Piece, PieceWhat, Ways};
use base::geo::Bounds;
use base::*;
use facts::WayKind;
use land::{GroundWork, Land};

fn plain(ask: &LineAsk, line: Vec<Spot>, level: Vec<f32>) -> LinePlan {
    let line = Line(line);
    let long = line.length_m();
    LinePlan {
        kind: ask.kind,
        level_m: level,
        pieces: vec![Piece { what: PieceWhat::Level, from_m: 0.0, to_m: long as f32, high_m: 0.0, material: None, by: None }],
        length_m: long,
        climb_m: [0.0; 2],
        work: GroundWork::default(),
        on: Vec::new(),
        in_place: false,
        via: Vec::new(),
        guess: 0.0,
        line,
    }
}

/// Straight. An airfield at each end costs something, the air between them nothing.
pub(crate) fn by_air(land: &Land, ask: &LineAsk) -> Option<LinePlan> {
    if ask.from == ask.to { return None; }
    let level = [ask.from, ask.to].map(|s| in_cm(land.height(s) as f64));
    Some(plain(ask, vec![ask.from, ask.to], level.to_vec()))
}

/// Over the sea or a lake, round whatever stands in the way.
pub(crate) fn by_lane(w: &Ways, land: &Land, ask: &LineAsk) -> Option<LinePlan> {
    if ask.from == ask.to { return None; }
    let relief = w.relief(land);
    let line = sail(relief, ask.from, ask.to, SEA | LAKE)?;
    let middle = line[line.len() / 2];
    let level = vec![in_cm(relief.high_at(middle)); line.len()];
    Some(plain(ask, line, level))
}

/// Along a river, with a lock wherever it falls faster than a boat can go. The river itself
/// is there already; what is built are the weirs and locks at its rapids.
pub(crate) fn by_river(w: &Ways, land: &Land, kind: &WayKind, ask: &LineAsk, prices: &dyn LinePrices) -> Option<LinePlan> {
    const NEAR_M: f64 = 3_000.0;
    let bank = |s: Spot| land.river_from(s).filter(|r| r.1 <= NEAR_M).map(|r| r.0);
    let (a, b) = (bank(ask.from)?, bank(ask.to)?);
    // Down from each end until one river has both. They part or meet there.
    let down = |from: ReachId| {
        let mut out = vec![from];
        while let Some(next) = land.reaches[out[out.len() - 1]].down {
            if out.contains(&next) { break; }
            out.push(next);
        }
        out
    };
    let (from_a, from_b) = (down(a), down(b));
    let (i, j) = from_a.iter().enumerate().find_map(|(i, r)| from_b.iter().position(|x| x == r).map(|j| (i, j)))?;
    let mut line: Vec<Spot> = Vec::new();
    let mut push = |s: Spot| if line.last() != Some(&s) { line.push(s) };
    push(ask.from);
    let place = |r: ReachId, s: Spot| land.reaches[r].line.nearest(s).map_or(0.0, |n| n.1);
    if i == 0 && j == 0 {
        // Both on one stretch
        let r = &land.reaches[a].line;
        for s in part(r, place(a, ask.from), place(a, ask.to)) { push(s); }
    } else {
        for (k, r) in from_a[..=i].iter().enumerate() {
            let l = &land.reaches[*r].line;
            let begin = if k == 0 { place(*r, ask.from) } else { 0.0 };
            let end = if k < i { l.length_m() } else if j == 0 { place(*r, ask.to) } else { 0.0 };
            for s in part(l, begin, end) { push(s); }
        }
        // And up the other river, from its mouth to the place meant.
        for (k, r) in from_b[..j].iter().enumerate().rev() {
            let l = &land.reaches[*r].line;
            let end = if k == 0 { place(*r, ask.to) } else { 0.0 };
            for s in part(l, l.length_m(), end) { push(s); }
        }
    }
    push(ask.to);
    if line.len() < 2 { return None; }

    let along = alongs(&line);
    let long = along[along.len() - 1];
    // The water stands no higher than anywhere above it, seen from the higher end.
    let ground: Vec<f64> = line.iter().map(|s| land.terrain.height_at(*s).unwrap_or(0.0)).collect();
    let lowest = (0..line.len()).min_by(|x, y| ground[*x].total_cmp(&ground[*y]).then(x.cmp(y)))?;
    let mut level = ground.clone();
    for k in 1..=lowest { level[k] = level[k].min(level[k - 1]); }
    for k in (lowest..line.len() - 1).rev() { level[k] = level[k].min(level[k + 1]); }

    let mut plan = plain(ask, Vec::new(), Vec::new());
    let mut pieces: Vec<Piece> = Vec::new();
    let mut begun = 0.0;
    // Fall that no boat can go against, gathered until it fills a lock.
    let (mut steep, mut locks) = (0.0, 0.0);
    let price = kind.lock.filter(|b| ask.known.contains(b)).map(|b| prices.crossing(b, LOCK_RISE_M.value)).filter(|p| p.is_finite() && *p > 0.0);
    let (mut up, mut down_m) = (0.0, 0.0);
    for k in 1..line.len() {
        let step = along[k] - along[k - 1];
        let rise = level[k] - level[k - 1];
        if rise > 0.0 { up += rise } else { down_m -= rise }
        steep += (rise.abs() - step * kind.steepest).max(0.0);
        let last = k == line.len() - 1;
        if steep >= LOCK_RISE_M.value || last && steep > 0.5 {
            let count = locks_for(steep);
            let (to, half) = (along[k], LOCK_LONG_M.value * count / 2.0);
            let from = (to - 2.0 * half).max(begun);
            if from > begun { pieces.push(Piece { what: PieceWhat::Level, from_m: begun as f32, to_m: from as f32, high_m: 0.0, material: None, by: None }); }
            if to > from { pieces.push(Piece { what: PieceWhat::Lock, from_m: from as f32, to_m: to as f32, high_m: steep as f32, material: None, by: None }); }
            begun = to;
            locks += count;
            steep = 0.0;
        }
    }
    if long > begun { pieces.push(Piece { what: PieceWhat::Level, from_m: begun as f32, to_m: long as f32, high_m: 0.0, material: None, by: None }); }
    // Boats go there already.
    if locks == 0.0 { return None; }
    let strip = thinned(&line, &level);
    plan.guess = locks * price?;
    plan.level_m = strip.level.iter().map(|z| in_cm(*z as f64)).collect();
    plan.line = Line(strip.line);
    plan.length_m = plan.line.length_m();
    // Thinning takes a little off its length, and so off every piece.
    let shorter = (plan.length_m / long.max(1.0)) as f32;
    for p in &mut pieces { (p.from_m, p.to_m) = (p.from_m * shorter, p.to_m * shorter); }
    plan.pieces = pieces;
    plan.climb_m = [up as f32, down_m as f32];
    // Where boats go already nothing is laid.
    plan.on = w
        .near()
        .links
        .meeting(&Bounds::of(&plan.line.0))
        .into_iter()
        .filter(|l| w.stands(*l) && w.links[*l].kind == ask.kind && w.links[*l].line.bounds().meets(&plan.line.bounds()))
        .collect();
    Some(plan)
}

/// The spots of a line from one place on it to another, in the order one passes them.
fn part(line: &Line, from: f64, to: f64) -> Vec<Spot> {
    let strip = crate::net::Strip { line: line.0.clone(), level: vec![0.0; line.0.len()], pieces: Vec::new() };
    let mut out = strip.part(from.min(to), from.max(to)).line;
    if from > to { out.reverse(); }
    out
}
