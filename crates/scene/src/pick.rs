//! What lies under the pointer.
//!
//! A ray goes from the eye through the window. The first thing it meets is what was meant: a
//! house, an engine, a tree. If it meets none it comes down on the ground, and there the
//! narrower thing goes before the wider: a yard, a street, a road, a river, a town, and
//! last the piece of land itself. From high up a road is thinner than the pointer, so there
//! it is enough to come near one.

pub(crate) mod aim;

use crate::ground::near::off_stretch;
use crate::ground::relief::basin;
use crate::{Eye, LARGER, Stage, WIDER};
use aim::Aim;
use base::geo::Bounds;
use base::*;
use board::{ProjectState, ProjectWhat, Thing, WorksState};
use facts::Medium;
use glam::{DVec3, dvec3};
use kit::Detail;
use land::{Land, SiteUse};
use record::Sight;

/// The pointer's reach beside the distance to the ground, about four dots of a window.
const REACH: f64 = 0.0032;

/// The surface at a spot, land or water, in metres as tall as life. Beyond the edge of the region lies the sea: the net
/// of the land goes on there for some kilometres, but nobody sees it.
pub(crate) fn ground_m(land: &Land, at: [f64; 2]) -> f64 { if is_in(land, at) { net_m(land, at) } else { 0.0 } }

fn is_in(land: &Land, at: [f64; 2]) -> bool { let edge = &land.region.outline; edge.0.is_empty() || edge.holds(Spot::from_m(at[0], at[1])) }

/// The same by the net alone.
fn net_m(land: &Land, at: [f64; 2]) -> f64 {
    let s = Spot::from_m(at[0], at[1]);
    let high = land.height(s) as f64;
    match land.terrain.triangle_at(s) {
        None => high.max(0.0),
        Some(t) => basin(land, t as u32).map_or(high, |b| high.max(b.level)),
    }
}

/// The height by which an eye goes that looks at a spot. Beyond the edge of the region it is that of the rim: else an eye
/// that glides out over the edge fell as far as the land is high.
pub(crate) fn looked_at_m(land: &Land, at: [f64; 2]) -> f64 {
    if is_in(land, at) { return net_m(land, at); }
    let edge = &land.region.outline.0;
    let side = |n: usize| [edge[n], edge[(n + 1) % edge.len()]].map(|s| { let (x, y) = s.m(); [x, y] });
    let near = (0..edge.len()).map(|n| { let [a, b] = side(n); (off_stretch(a, b, at), n) }).min_by(|a, b| a.0.0.total_cmp(&b.0.0));
    near.map_or(0.0, |((_, t), n)| { let [a, b] = side(n); net_m(land, [0, 1].map(|i| maths::lerp(a[i], b[i], t))) })
}

/// So much of its way over the land an eye stands at the least. The picture begins a thirtieth of the way off from it,
/// and what is nearer is not drawn.
const CLEAR: f64 = 0.05;

/// How steeply an eye has to look down at the least, so that it stands over the land and not within a hill, from where
/// one saw the country from beneath.
///
/// What lies close behind the spot it looks at may hide that spot, as in life. And a hill behind the eye has a say
/// before the eye comes to it, or it would leap up where the hill begins.
pub(crate) fn least_tip(land: &Land, eye: &Eye, hills: f64) -> f32 {
    const STEPS: usize = 20;
    // All of the land round the eye counts, and less of it toward these shares of the way, from the spot on.
    const COUNTS: [f64; 4] = [0.1, 0.35, 1.05, 1.4];
    let back = eye.far * maths::cos(eye.tip as f64);
    let (s, c) = (maths::sin(eye.turn as f64), maths::cos(eye.turn as f64));
    let stands_m = looked_at_m(land, eye.at);
    let rises = |n: usize| {
        let way = maths::lerp(COUNTS[0], COUNTS[3], n as f64 / STEPS as f64);
        let counts = maths::ease(COUNTS[0], COUNTS[1], way) * (1.0 - maths::ease(COUNTS[2], COUNTS[3], way));
        let off = (back * way).max(1.0);
        (ground_m(land, [eye.at[0] - s * off, eye.at[1] - c * off]) - stands_m) * hills / off * counts
    };
    (maths::atan2((1..=STEPS).map(rises).fold(f64::MIN, f64::max), 1.0) + CLEAR).min(std::f64::consts::FRAC_PI_2) as f32
}

/// The same for an eye on its way, whose tilt is not there yet or whose ground is still that of the valley it comes from:
/// from what height it has to be reckoned at the least, in metres as tall as life, so that it is over the land.
pub(crate) fn least_height(land: &Land, eye: &Eye, hills: f64) -> f64 {
    let (up, back) = (eye.far * maths::sin(eye.tip as f64), eye.far * maths::cos(eye.tip as f64));
    let (s, c) = (maths::sin(eye.turn as f64), maths::cos(eye.turn as f64));
    // A little less than where it rests, so that there it has no say.
    let clear = eye.far * CLEAR * 0.8;
    let over = |way: f64| ground_m(land, [eye.at[0] - s * back * way, eye.at[1] - c * back * way]) + (clear - up * way) / hills;
    [0.95, 1.0, 1.05].map(over).into_iter().fold(f64::MIN, f64::max)
}

/// Does land stand clearly before a place, as an eye sees it? `is_there` says where there is land, for some of it may be
/// cut away.
pub(crate) fn is_behind_land(land: &Land, aim: &Aim, place: DVec3, hills: f64, is_there: &dyn Fn([f64; 2]) -> bool) -> bool {
    const STEPS: usize = 24;
    let way = place - aim.stands;
    // A knoll that covers it by a hair does not count, or names would come and go with each of them.
    let clearly = way.length() * 0.01;
    (1..STEPS).any(|n| { let p = aim.stands + way * (n as f64 / STEPS as f64); is_there([p.x, p.z]) && ground_m(land, [p.x, p.z]) * hills > p.y + clearly })
}

/// Where a ray from the eye comes down on the land: metres along it, and the spot.
fn comes_down(land: &Land, aim: &Aim, way: DVec3, hills: f64) -> Option<(f64, [f64; 2])> {
    let over = |t: f64| {
        let p = aim.stands + way * t;
        (p.y - ground_m(land, [p.x, p.z]) * hills, [p.x, p.z])
    };
    let mut t = 0.5;
    let mut last = 0.0;
    for _ in 0..700 {
        let (gap, _) = over(t);
        if gap <= 0.0 {
            // It went under between here and the last step: close in on where.
            let (mut lo, mut hi) = (last, t);
            for _ in 0..24 {
                let m = (lo + hi) / 2.0;
                if over(m).0 > 0.0 { lo = m; } else { hi = m; }
            }
            return Some((hi, over(hi).1));
        }
        last = t;
        // No slope is so steep that the land would rise to meet the ray within this step.
        t += (gap * 0.4 / (way.y.abs() + 0.6)).max(1.0 + t * 0.002);
        if t > 2.0e6 { break; }
    }
    None
}

pub(crate) fn pick(stage: &Stage, sight: &Sight, eye: &Eye, screen: [f32; 2]) -> Option<(Thing, Spot)> {
    let hills = stage.inside.hills as f64;
    let land = &sight.land;
    let aim = Aim::of(eye, stage.stands_on(sight, eye) * hills);
    let way = aim.toward(screen);
    let ground = comes_down(land, &aim, way, hills);
    let most = ground.map_or(2.0e6, |g| g.0);
    if let Some((far, of, at)) = stands_there(stage, &aim, way, hills, most) { return Some((whole(sight, of, far), at)); }
    let (far, at) = ground?;
    let spot = Spot::from_m(at[0], at[1]);
    Some((whole(sight, lies_there(sight, spot, far * REACH)?, far), spot))
}

/// From this far a village is a few roofs, and none of its lanes can be told from the next.
const LANES_FROM_M: f64 = 1500.0;
/// From this far the pointer is wider than a street of a town.
const STREETS_FROM_M: f64 = 18.0 / REACH;

/// From high up a roof is a roof of its village or its town, and not of one street in it.
fn whole(sight: &Sight, of: Thing, far: f64) -> Thing {
    let Thing::Street(s) = of else { return of };
    match sight.board.lane_of.get(s) {
        Some(Some(village)) if far > LANES_FROM_M => Thing::Village(*village),
        Some(None) if far > STREETS_FROM_M => sight.land.streets.get(s).map_or(of, |s| Thing::Town(s.town)),
        _ => of,
    }
}

/// The nearest piece the ray goes through, before it comes to the ground.
fn stands_there(stage: &Stage, aim: &Aim, way: DVec3, hills: f64, most: f64) -> Option<(f64, Thing, Spot)> {
    let mut best: Option<(f64, Thing, Spot)> = None;
    for part in stage.parts.iter().chain(&stage.doings) {
        let p = &part.patch;
        // Nothing that is built reaches further from its own spot, and from afar all of it is
        // larger.
        let round_m = 60.0 * LARGER as f64 * crate::things::larger(p.key.size);
        // Seen from above, does the ray pass over this patch at all?
        let (w, side) = (p.wide_m as f64, p.wide_m as f64 / 2.0);
        let middle = dvec3(p.from[0] + side, (p.tall_m[0] + p.tall_m[1]) as f64 / 2.0 * hills, p.from[1] - side);
        let to = middle - aim.stands;
        let along = to.dot(way).max(0.0);
        let round = w * 0.71 + (p.tall_m[1] - p.tall_m[0]) as f64 / 2.0 * hills + round_m;
        if (to - way * along).length() > round || along - round > best.map_or(most, |b| b.0) { continue; }
        for o in &p.placed {
            if o.of == Thing::Region { continue; }
            let foot = dvec3(p.from[0] + o.at[0] as f64, o.at[1] as f64 * hills, p.from[1] - o.at[2] as f64);
            if !part.holds([foot.x, foot.z]) { continue; }
            let to = foot - aim.stands;
            let along = to.dot(way);
            if along < -round_m || along - round_m > best.map_or(most, |b| b.0) { continue; }
            if (to - way * along).length_squared() > round_m * round_m { continue; }
            let Some(size) = size_of(stage, o.piece) else { continue };
            let half = [size[0] as f64 * o.size[0] as f64 / 2.0, size[2] as f64 * o.size[2] as f64 / 2.0];
            let tall = size[1] as f64 * o.size[1] as f64 * o.risen.clamp(0.05, 1.0) as f64;
            // In the piece's own directions: along it, up, and across.
            let (c, s) = (maths::cos(o.turn as f64), maths::sin(o.turn as f64));
            let turned = |v: DVec3| dvec3(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
            let (from, dir) = (turned(-to), turned(way));
            let (mut near, mut far) = (0.0f64, f64::MAX);
            for (a, d, lo, hi) in [(from.x, dir.x, -half[0], half[0]), (from.y, dir.y, 0.0, tall), (from.z, dir.z, -half[1], half[1])] {
                if d.abs() < 1.0e-9 {
                    if a < lo || a > hi { far = -1.0; }
                    continue;
                }
                let (t0, t1) = ((lo - a) / d, (hi - a) / d);
                near = near.max(t0.min(t1));
                far = far.min(t0.max(t1));
            }
            // What stands on a slope may lie a little under it.
            if near <= far && near < most + 4.0 && best.is_none_or(|b| near < b.0) { best = Some((near, o.of, Spot::from_m(foot.x, foot.z))); }
        }
    }
    best
}

/// How wide, tall and deep a piece is as tall as life. Measured once from its simplest
/// shape and remembered.
fn size_of(stage: &Stage, piece: u32) -> Option<[f32; 3]> {
    let mut known = stage.inside.sizes.lock().ok()?;
    if let Some(s) = known.get(&piece) { return Some(*s); }
    let mesh = stage.kit.make(stage.pieces.get(piece as usize)?, Detail::Far);
    let mut size = [0.3f32; 3];
    for p in &mesh.points {
        size = [size[0].max(p[0].abs() * 2.0), size[1].max(p[1]), size[2].max(p[2].abs() * 2.0)];
    }
    known.insert(piece, size);
    Some(size)
}

/// Which works answers for a yard: whose own it is, also when it has closed, and whoever had to build there because round its first there was no room.
pub(crate) fn works_of(sight: &Sight, yard: SiteId) -> Option<WorksId> {
    let board = &sight.board;
    let works = board.works.iter().filter(|(_, w)| w.site == Some(yard)).min_by_key(|(id, w)| (w.state == WorksState::Gone, std::cmp::Reverse(*id)));
    works.map(|w| w.0).or_else(|| {
        let Party::Works(w) = sight.land.sites.get(yard)?.holder else { return None };
        let built = board.projects.rows().iter().any(|p| p.site == Some(yard) && p.state == ProjectState::Finished);
        board.works.get(w).filter(|w| built && w.state != WorksState::Gone).map(|_| w)
    })
}

/// What a spot of ground belongs to. `reach` is how near the pointer has to come, in metres.
pub(crate) fn lies_there(sight: &Sight, at: Spot, reach: f64) -> Option<Thing> {
    let (land, board, day) = (&sight.land, &sight.board, sight.day);
    // From high up a town is a patch of roofs, and nothing in it can be told apart.
    let town = |more: f64| {
        board
            .towns_alive()
            .map(|(id, t)| (t.middle.far(at) - maths::sqrt(t.built_m2.max(0) as f64 / maths::PI) * 1.1 - more, id))
            .filter(|t| t.0 < 0.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|t| Thing::Town(t.1))
    };
    if reach > 60.0 { if let Some(t) = town(reach * 2.0) { return Some(t); } }

    let close = Bounds::of(&[at]).grown(reach + 1.0);
    if reach < 80.0 {
        // A road or a railway has a site of its own, but it is narrower than it is drawn: it is
        // looked for further down, by its line.
        let mut sites = land.sites_in(&close, day);
        sites.retain(|id| !matches!(land.sites[*id].what, SiteUse::Way(_)));
        let holds = |id: &&SiteId| land.sites[**id].edge.holds(at);
        if let Some(id) = sites.iter().find(holds).or_else(|| sites.iter().find(|_| reach > 8.0)) { return Some(works_of(sight, *id).map_or(Thing::Site(*id), Thing::Works)); }
        let streets = land.streets_in(&Bounds::of(&[at]).grown(8.0 + reach), day);
        let street = streets.into_iter().filter_map(|s| land.streets[s].line.nearest(at).map(|n| (n.2, s))).filter(|s| s.0 < 7.0 + reach).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, s)) = street { return Some(Thing::Street(s)); }
    }
    // Roads and rails, then rivers, as wide as they are drawn.
    let mut way: Option<(f64, LinkId)> = None;
    for id in sight.ways.links_in(&Bounds::of(&[at]).grown(40.0 + reach), day) {
        if sight.ways.is_natural(id) { continue; }
        let l = &sight.ways.links[id];
        let Some(k) = sight.facts.way_kinds.get(l.kind) else { continue };
        let half = if matches!(k.medium, Medium::Air) { continue } else { k.wide_m * WIDER as f64 / 2.0 };
        let Some((_, _, far)) = l.line.nearest(at) else { continue };
        let off = far - half.min(40.0);
        if off < reach && way.is_none_or(|w| off < w.0) { way = Some((off, id)); }
    }
    if let Some((_, id)) = way { return Some(Thing::Link(id)); }
    // One that was given up still has its ground.
    let bed = land.sites_in(&Bounds::of(&[at]), day).into_iter().filter(|id| land.sites[*id].edge.holds(at)).find_map(|id| if let SiteUse::Way(link) = land.sites[id].what { Some(link) } else { None });
    if let Some(link) = bed { return Some(Thing::Link(link)); }
    if let Some((r, off)) = land.river_from(at) {
        // From high up only the large ones can be seen.
        let wide = land.reaches[r].bed_m() as f64;
        if off <= if wide > reach * 0.4 { reach } else { 0.0 } { return Some(Thing::Reach(r)); }
    }
    if let Some(t) = land.terrain.triangle_at(at) {
        if let Some(b) = basin(land, t as u32).filter(|b| (land.height(at) as f64) < b.level) { if let Some(l) = b.lake { return Some(Thing::Lake(l)); } }
    }
    if let Some((id, _)) = land.lakes.iter().find(|(_, p)| p.dam.is_some() && p.edge.bounds().holds(at) && p.edge.holds(at)) { return Some(Thing::Lake(id)); }
    town(0.0).or_else(|| land.tract_at(at).map(Thing::Tract))
}

/// The tightest line without a dent round the plots of a town's streets, some steps outside them.
fn round_streets(sight: &Sight, id: TownId) -> Option<Ring> {
    const STEPS_M: f64 = 25.0;
    let (land, board) = (&sight.land, &sight.board);
    let own = land.streets.iter().filter(|(s, l)| l.town == id && l.gone.is_none() && !l.houses.is_empty() && board.lane_of.get(*s).copied().flatten().is_none());
    let mut all: Vec<Spot> = own.flat_map(|(_, l)| l.ground().0).collect();
    all.sort_unstable();
    all.dedup();
    if all.len() < 3 { return None; }
    // From left to right along the foot, and back along the top; whoever makes a dent goes.
    let half = |spots: &mut dyn Iterator<Item = Spot>| {
        let mut out: Vec<Spot> = Vec::new();
        for s in spots {
            while out.len() > 1 && s.side(out[out.len() - 2], out[out.len() - 1]) <= 0 { out.pop(); }
            out.push(s);
        }
        out.pop();
        out
    };
    let mut ring = half(&mut all.iter().copied());
    ring.extend(half(&mut all.iter().rev().copied()));
    let middle = Ring(ring.clone()).middle();
    let (mx, my) = middle.m();
    let out = ring.iter().map(|s| {
        let (x, y) = s.m();
        let far = middle.far(*s).max(1.0);
        Spot::from_m(x + (x - mx) / far * STEPS_M, y + (y - my) / far * STEPS_M)
    });
    Some(Ring(out.collect())).filter(|r| r.0.len() >= 3)
}

/// The way back: from a thing that has no piece of its own to the ground that belongs to it. A
/// road and a river are as wide as they are drawn. Empty for what lies nowhere, and for a piece
/// of land as well, because nobody is to see how the country is divided.
pub(crate) fn outline(sight: &Sight, of: Thing) -> Vec<Ring> {
    let (land, board) = (&sight.land, &sight.board);
    let site = |s: SiteId| land.sites.get(s).map(|s| s.edge.clone());
    let way = |kind: WayKindId, line: &Line| {
        let wide = sight.facts.way_kinds.get(kind).map_or(0.0, |k| k.wide_m) * WIDER as f64;
        line.strip(wide.max(6.0))
    };
    let ring = match of {
        Thing::Site(s) => site(s),
        Thing::Works(w) => board.works.get(w).and_then(|w| w.site).and_then(site),
        Thing::Project(p) => board.projects.get(p).and_then(|p| match &p.what {
            ProjectWhat::Way { line, .. } => Some(way(line.kind, &line.line)),
            _ => p.site.and_then(site),
        }),
        Thing::Link(l) => sight.ways.links.get(l).map(|l| way(l.kind, &l.line)),
        Thing::Street(s) => land.streets.get(s).map(|s| s.line.strip(14.0)),
        Thing::Reach(r) => land.reaches.get(r).map(|r| r.line.strip(r.bed_m().max(6.0) as f64)),
        Thing::Lake(l) => land.lakes.get(l).map(|l| l.edge.clone()),
        Thing::Bed(b) => land.beds.get(b).map(|b| b.edge.clone()),
        // Round everything that stands along its own streets, and not those of its villages.
        Thing::Town(id) if let Some(round) = round_streets(sight, id) => Some(round),
        Thing::Town(t) => board.towns.get(t).map(|t| {
            let round = (maths::sqrt(t.built_m2.max(0) as f64 / maths::PI) * 1.1).max(60.0);
            Ring((0..48).map(|i| t.middle.step(maths::TAU * i as f64 / 48.0, round)).collect())
        }),
        Thing::Village(id) => board.villages.get(id).map(|v| {
            // As far as its lanes go.
            let round = land
                .streets_in(&Bounds::of(&[v.at]).grown(1500.0), sight.day)
                .into_iter()
                .filter(|s| board.lane_of.get(*s).copied().flatten() == Some(id))
                .flat_map(|s| land.streets[s].line.0.iter())
                .map(|p| p.far(v.at))
                .fold(120.0, f64::max);
            Ring((0..48).map(|i| v.at.step(maths::TAU * i as f64 / 48.0, round * 1.1)).collect())
        }),
        _ => None,
    };
    ring.into_iter().filter(|r| r.0.len() >= 3).collect()
}
