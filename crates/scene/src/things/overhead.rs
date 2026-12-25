//! Masts and wires over a line on which trains take their current as they go.
//!
//! Nobody says on the board that a line has wires; it follows from who can go there. Where nothing runs
//! but what burns something that comes by wire, the wire is over the rails.

use super::course::Course;
use super::given::MASTS_M;
use super::index::Here;
use super::put::*;
use super::traffic;
use crate::inner::Bench;
use crate::{LARGER, Lit, Placed};
use board::Thing;
use facts::{Medium, Travels, WayKind};
use kit::{Detail, OVERHEAD_M, Piece, PieceWhat, WayPart};
use ways::{Link, PieceWhat as Holds};

/// Does whatever goes there take its current from a wire over it?
pub(super) fn is_wired(here: &Here, kind: &WayKind) -> bool {
    let all = &here.sight.facts;
    kind.medium == Medium::Rail && !kind.carriers.is_empty() && kind.carriers.iter().all(|c| c.burns.iter().any(|x| all.goods.get(x.0).is_some_and(|g| g.travels == Travels::Wire)))
}

/// Puts up the masts of a line, each with the wires that hang from it to the next. Every patch works
/// out all of them from the beginning of the line and puts up its own.
pub(super) fn put(b: &mut Bench, here: &Here, link: &Link, course: &Course, half: f64, of: Thing) {
    if b.detail == Detail::Far || !is_wired(here, &here.sight.facts.way_kinds[link.kind]) { return; }
    let tracks = link.lanes.clamp(1, 4);
    let tram = here.sight.facts.way_kinds[link.kind].wide_m < 5.0;
    // The older ones are laced of iron. They stand for as long as the line does.
    let ten = decade(link.opened.year());
    let own = luck(link.key, "on which side the masts stand");
    let turn = own.happens(0.5) as u8;
    let whole = MASTS_M.value * LARGE;
    let mut m = 0.0;
    while m < course.long - 1.0 {
        // The wire runs straight from mast to mast and the track does not: the sharper the bend, the nearer
        // they stand, so that the wire stays over the middle of the train.
        const OFF_M: f64 = 1.6;
        let mut long = whole.min(course.long - m);
        while long > 18.0 && long * off(course.at((m + long).min(course.long)).1, course.at(m).1).abs() / 8.0 > OFF_M { long *= 0.8; }
        // No stump at the end.
        if course.long - (m + long) < 14.0 { long = course.long - m; }
        let (from, to) = (m, m + long);
        m = to;
        if course.span((from + to) / 2.0) == Some(Holds::Tunnel) { continue; }
        let ((p, along), (q, _)) = (course.at(from), course.at(to));
        let middle = p.toward(q, 0.5);
        if !b.mine(middle) { continue; }
        // In a street its poles stand at the edge of the paving.
        let street = if tram { super::ways::in_a_street(here, p).map(|s| s.0 - 0.7) } else { None };
        let reach = street.unwrap_or(half + 1.2).max(half * 0.6);
        let what = WayPart::Overhead { half: dm(half / LARGE, 0.1), reach: dm(reach / LARGE, 0.1), tracks, decade: ten };
        let [a, z] = [(from, p), (to, q)].map(|(m, at)| traffic::stands(b, course, m, at)[1]);
        let far = p.far(q).max(1.0);
        let at = at_level(b, middle, (a + z) / 2.0);
        let piece = b.pieces.row(Piece { what: PieceWhat::Way(what), turn });
        let way = if p.far(q) > 0.5 { toward(p, q) } else { along };
        b.placed.push(Placed { piece, at, turn: (way - QUARTER) as f32, size: [LARGER, LARGER, far as f32 / OVERHEAD_M], of, risen: 1.0, lit: Lit::default(), climbs: (z - a) / far as f32 });
    }
}
