//! People on their way, and people at work in the open, outside the fields (design pages 16 and 17):
//! the shift that goes in at the gate of a works or a pit, porters on a quay, builders where something
//! is going up, and children on the way to school.
//!
//! How many there are follows from what the board says of the hands of each works, of each building
//! that rises, from the size of a school, and for the quays from the size of their town, as the boats
//! that lie there do (`quays`). They are seen from near by only, and one drawn figure stands for
//! several.

use super::course::Course;
use super::index::Here;
use super::people::{self, dress};
use super::put::*;
use super::{seen, traffic};
use crate::Mover;
use crate::inner::Bench;
use base::*;
use board::{ProjectState, Thing};
use facts::Medium;
use kit::{Detail, PersonState, Piece, PieceWhat};
use land::{SiteUse, StreetPlan, Wet};
use std::sync::Arc;

/// Hands of a works or a pit for whom one is drawn on the way, and the most that are.
const HANDS_EACH: f64 = 14.0;
const SHIFT: usize = 9;
/// Metres a second, as drawn: larger than life they take larger steps.
const WALKS: f64 = 2.1;
/// No further than this from the gate is the street or the road from which they come.
const NEAR_M: f64 = 240.0;

pub(super) fn put(b: &mut Bench, here: &Here) {
    if b.detail != Detail::Near { return; }
    let sight = here.sight;
    let (land, board) = (&sight.land, &sight.board);
    for id in land.sites_in(&b.bounds, sight.day) {
        let site = &land.sites[id];
        if !b.mine(site.gate) { continue; }
        let of = Thing::Site(id);
        // Whoever builds is at the edge of the ground, where the carts stop.
        for p in here.ix.rising_on.get(&id).into_iter().flatten() {
            let p = &board.projects[*p];
            if p.state != ProjectState::Rising { continue; }
            let hands = seen::steps(p.hands as f64);
            let many = (hands / 3.0).ceil().clamp(1.0, 10.0) as usize;
            let spot = site.gate.toward(site.edge.middle(), 0.22);
            for (n, state) in [PersonState::Carrying, PersonState::Working, PersonState::Barrow, PersonState::Digging].into_iter().enumerate() {
                let some = (many + 3 - n) / 4;
                if some > 0 { people::about(b, spot, 2.5, 11.0, some, state, p.key.and(n as u64), Some(site.level_m), of); }
            }
        }
        match site.what {
            SiteUse::Works | SiteUse::Mine | SiteUse::Pit => {
                let hands: f64 = here.ix.works_on.get(&id).into_iter().flatten().map(|w| &board.works[*w]).filter(|w| matches!(w.state, board::WorksState::Running | board::WorksState::Slack)).map(|w| seen::steps(w.hands as f64)).sum();
                let many = ((hands / HANDS_EACH).round() as usize).min(SHIFT);
                file(b, here, site.gate, many, PersonState::Walking, 5.5, site.key, of);
            }
            SiteUse::Public(build) if sight.facts.builds.get(build).is_some_and(|x| x.name == "school") && here.ix.rising_on.get(&id).is_none() => {
                let many = (site.edge.area_m2() / 220.0).clamp(3.0, 8.0) as usize;
                file(b, here, site.gate, many, PersonState::Playing, 4.2, site.key, of);
            }
            _ => {}
        }
    }
    porters(b, here);
}

/// The street or the road by which people come to a gate: how near it is, where it is nearest and how far
/// along that is, how long all of it is, and how far from its middle one walks.
struct Comes { far: f64, at: Spot, along: f64, long: f64, side: f64, by: By }
enum By { Street(StreetId), Road(Arc<Course>) }

impl Comes {
    /// A pit lies out on the land, where there is a road and no street.
    fn to(here: &Here, gate: Spot) -> Option<Comes> {
        let (land, ways, day) = (&here.sight.land, &here.sight.ways, here.sight.day);
        let around = base::geo::Bounds::of(&[gate]).grown(NEAR_M);
        let street = land.streets_in(&around, day).into_iter().filter_map(|s| land.streets[s].line.nearest_within(gate, NEAR_M).map(|n| (n, s))).min_by(|a, b| a.0.2.total_cmp(&b.0.2));
        if let Some(((at, along, far), s)) = street {
            let of = &land.streets[s];
            return Some(Comes { far, at, along, long: of.line.length_m(), side: of.half_m as f64 - 1.2, by: By::Street(s) });
        }
        let wide = |l: LinkId| here.sight.facts.way_kinds.get(ways.links[l].kind).filter(|k| k.medium == Medium::Road && k.wide_m <= 20.0).map(|k| k.wide_m);
        let road = ways.links_in(&around, day).into_iter().filter_map(|l| Some((ways.links[l].line.nearest_within(gate, NEAR_M)?, l, wide(l)?))).min_by(|a, b| a.0.2.total_cmp(&b.0.2));
        let ((at, along, far), l, wide) = road?;
        let course = Course::of(here, l)?;
        Some(Comes { far, at, along, long: course.long, side: (wide * 0.22).clamp(1.2, 3.3), by: By::Road(course) })
    }
    /// So many metres along it, at the side on which they walk.
    fn beside(&self, b: &Bench, here: &Here, m: f64, side: f64) -> Option<(Spot, [f32; 3])> {
        let m = m.clamp(0.0, self.long);
        match &self.by {
            By::Street(s) => here.sight.land.streets[*s].line.at(m).map(|(p, a)| { let p = p.step(a + QUARTER * side, self.side); (p, b.place(p, 0.06)) }),
            By::Road(course) => { let (p, a) = course.at(m); let p = p.step(a + QUARTER * side, self.side); Some((p, traffic::stands(b, course, m, p))) }
        }
    }
}

/// One behind the other from the nearest street or road to a gate and back.
#[allow(clippy::too_many_arguments)]
fn file(b: &mut Bench, here: &Here, gate: Spot, many: usize, state: PersonState, apart: f64, key: Key, of: Thing) {
    if many == 0 { return; }
    let land = &here.sight.land;
    let Some(from) = Comes::to(here, gate) else { return };
    let own = luck(key, "on the way there");
    // Some way along it, then across to the gate, if nobody's yard or water lies between.
    let on = if from.along > from.long / 2.0 { -1.0 } else { 1.0 };
    let reach = (from.long * 0.8).min(150.0);
    let side = if own.why("which side").happens(0.5) { 1.0 } else { -1.0 };
    let mut path: Vec<(Spot, [f32; 3])> = (0..=10).rev().filter_map(|k| from.beside(b, here, from.along + on * reach * k as f64 / 10.0, side)).collect();
    let steps = (from.far / 12.0).ceil().max(1.0) as usize;
    path.extend((1..=steps).map(|k| from.at.toward(gate, k as f64 / steps as f64)).map(|p| (p, b.place(p, 0.06))));
    let blocked = path.iter().any(|(p, _)| {
        land.under(*p).is_none_or(|u| u.wet != Wet::Dry)
            || land.sites_in(&base::geo::Bounds::of(&[*p]), here.sight.day).into_iter().any(|i| { let i = &land.sites[i]; !matches!(i.what, SiteUse::Way(_)) && i.gate != gate && i.edge.holds(*p) })
    });
    if blocked || path.len() < 2 { return; }
    let line: Arc<Vec<[f32; 3]>> = Arc::new(path.iter().map(|p| p.1).collect());
    let whole: f64 = path.windows(2).map(|w| w[0].0.far(w[1].0)).sum::<f64>().max(1.0);
    let begins = own.why("where they are").unit();
    let dress = dress(seen::year(&b.bounds, b.when.day));
    for i in 0..many {
        let own = own.nth(i as i64);
        let state = if state == PersonState::Walking && own.why("carries something").happens(0.2) { PersonState::Carrying } else { state };
        let piece = b.pieces.row(Piece { what: PieceWhat::Person { dress, state }, turn: turn_of(own) });
        // They go there and back, so whoever has not set out yet is on the last of his way home.
        let begins = begins - (i as f64 * apart + own.why("a little behind").between(-1.0, 1.0)) / whole;
        b.movers.push(Mover { pieces: vec![piece], line: line.clone(), metres_a_second: WALKS as f32, begins: begins.rem_euclid(2.0) as f32, back: true, fades: [false; 2], larger: 1.0, home: Vec::new(), dust: 0.0, of });
    }
}

/// Porters with sacks and barrows along the quays of a town that lives by its harbour.
fn porters(b: &mut Bench, here: &Here) {
    let sight = here.sight;
    let land = &sight.land;
    for id in land.streets_in(&b.bounds, sight.day) {
        let s = &land.streets[id];
        if s.plan != StreetPlan::Quay { continue; }
        let Some(town) = here.face(s.town) else { continue };
        let long = s.line.length_m();
        let many = ((town.people as f64 / 700.0).sqrt() * 3.0 * (long / 160.0).min(1.5)).round().clamp(2.0, 14.0) as usize;
        let dress = dress(seen::year(&b.bounds, b.when.day));
        for i in 0..many {
            let own = luck(s.key, "a porter").nth(i as i64);
            let from = own.why("where").between(0.08, 0.82) * long;
            // Each carries between two places on the quay, some steps from the houses.
            let to = (from + own.why("how far").between(22.0, 60.0)).min(long);
            let off = own.why("how near the edge").between(-0.4, 0.4) * s.half_m as f64;
            let line: Vec<Spot> = [from, (from + to) / 2.0, to].into_iter().filter_map(|m| s.line.at(m)).map(|(p, a)| p.step(a + QUARTER, off)).collect();
            let Some(first) = line.first().copied() else { continue };
            if !b.mine(first) || line.iter().any(|p| land.under(*p).is_none_or(|u| u.wet != Wet::Dry)) { continue; }
            let state = if own.why("has a barrow").happens(0.35) { PersonState::Barrow } else { PersonState::Carrying };
            let (full, empty) = (Piece { what: PieceWhat::Person { dress, state }, turn: turn_of(own) }, Piece { what: PieceWhat::Person { dress, state: PersonState::Walking }, turn: turn_of(own) });
            let (full, empty) = (b.pieces.row(full), b.pieces.row(empty));
            let line = Arc::new(line.into_iter().map(|p| b.place(p, 0.1)).collect());
            let home = if state == PersonState::Barrow { Vec::new() } else { vec![empty] };
            b.movers.push(Mover { pieces: vec![full], line, metres_a_second: WALKS as f32 * 0.8, begins: own.why("when").unit() as f32, back: true, fades: [false; 2], larger: 1.0, home, dust: 0.0, of: Thing::Street(id) });
        }
    }
}
