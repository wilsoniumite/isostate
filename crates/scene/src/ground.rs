//! The ground of a patch: from the land's own surface to pieces of one plain ink each
//! (design page 16, "Ground and water").
//!
//! | | |
//! |---|---|
//! | `relief` | what is worked out once for a region: which triangles lie where, how it leans |
//! | `net` | the triangles of a patch, finer where a river, a bank or a yard asks for it |
//! | `sky` | climate and trees round a spot, without a step at the edge of a tract |
//! | `zones` | which plain material lies where on open land |
//! | `lay` | the cutting: shore, yards, rivers, tracts, fields, zones, one after the other |
//! | `poly`, `grain`, `near` | a piece and its cut; slow chance; finding what is near |
//!
//! What a tract is made of comes from `fields`, trees from `woods`.

pub(crate) mod grain;
pub(crate) mod lay;
pub(crate) mod near;
pub(crate) mod net;
pub(crate) mod poly;
pub(crate) mod relief;
pub(crate) mod sky;
pub(crate) mod zones;

use crate::fields::plan::{Lot, Plan};
use crate::inner::Ford;
use crate::water::Courses;
use crate::{GroundInk, PatchKey, When};
use base::geo::Bounds;
use base::*;
use board::TractLine;
use kit::Detail;
use near::{Box4, Near, off_stretch, round};
use record::Sight;
use relief::Relief;
use sky::Skies;
use std::collections::BTreeMap;

/// Metres a side of the smallest patch.
pub(crate) const PATCH_M: f64 = 512.0;
/// The largest patches are so many times doubled.
pub(crate) const LARGEST: u8 = 7;

/// So near to the edge of the region a patch has to be before anybody in it asks where that is.
const NEAR_RIM_M: f64 = 30.0;

pub(crate) fn side_m(size: u8) -> f64 { PATCH_M * (1u32 << size.min(LARGEST)) as f64 }

/// How closely one looks at a patch of a size.
pub(crate) fn detail_of(size: u8) -> Detail {
    match size {
        0 => Detail::Near,
        1 | 2 => Detail::Usual,
        _ => Detail::Far,
    }
}

pub(crate) fn bounds_of(key: PatchKey) -> Bounds {
    let side = side_m(key.size);
    let (x, y) = (key.x as f64 * side, key.y as f64 * side);
    Bounds { lo: Spot::from_m(x, y), hi: Spot::from_m(x + side, y + side) }
}

/// Everything known about one patch while it is laid.
pub(crate) struct Scope<'a> {
    pub sight: &'a Sight,
    pub relief: &'a Relief,
    pub when: When,
    pub size: u8,
    pub bounds: Bounds,
    /// Its north-west corner, and its four sides: west, south, east, north. Metres.
    pub from: [f64; 2],
    pub area: Box4,
    /// Tracts in use that touch it or lie near it.
    pub tracts: Vec<TractId>,
    pub skies: Skies,
    pub courses: Courses,
    /// How each tract is laid out in fields: from afar in few and large ones.
    pub plans: BTreeMap<TractId, Plan>,
    /// From afar a square of the net is one field: the tract and the lot in the middle of each, row by row from the south-west.
    squares: Vec<Option<(TractId, usize)>>,
    pub taken: Taken,
    /// The outline of the region, in the patch's own metres, where any of the patch lies outside of it or close to it.
    pub rim: Option<TakenRing>,
    /// Towns that are seen from afar, in the patch's own metres. No tree stands so near to one that
    /// it would hide its roofs.
    pub towns: Vec<TakenRing>,
    /// Ground of a town by the water, and its quays ([`crate::inner::Bench::fronts`]).
    pub fronts: Vec<TakenRing>,
    pub quays: Vec<TakenRing>,
    pub fords: Vec<Ford>,
    pub rocks: Vec<GroundInk>,
    /// Where fences stand, once the ground is laid.
    pub fenced: Fenced,
}

/// Stretches along which fences run, in the patch's own metres.
#[derive(Default)]
pub(crate) struct Fenced { runs: Vec<([f64; 2], [f64; 2])>, near: Option<Near> }

impl Fenced {
    /// Nobody asks for more room than this.
    const ROOM_M: f64 = 12.0;
    pub fn new(runs: &[lay::Run], side: f64) -> Fenced {
        let runs: Vec<_> = runs.iter().filter(|r| r.fence.part().is_some()).map(|r| (r.a, r.b)).collect();
        let near = (!runs.is_empty()).then(|| {
            let mut near = Near::over([0.0, -side, side, 0.0], 32.0f64.max(side / 48.0));
            for (i, (a, b)) in runs.iter().enumerate() { near.put(round(*a, *b, Fenced::ROOM_M), i as u32); }
            near
        });
        Fenced { runs, near }
    }
}

impl<'a> Scope<'a> {
    /// Looks up what does not depend on what people have put up.
    pub fn new(sight: &'a Sight, relief: &'a Relief, key: PatchKey, when: When) -> Scope<'a> {
        let bounds = bounds_of(key);
        let ((w, s), (e, n)) = (bounds.lo.m(), bounds.hi.m());
        let area = [w, s, e, n];
        let margin = Skies::margin_m();
        let wide = bounds.grown(margin);
        let ring = Ring(vec![wide.lo, Spot::new(wide.hi.x, wide.lo.y), wide.hi, Spot::new(wide.lo.x, wide.hi.y)]);
        let tracts = sight.land.tracts_in(&ring);
        let skies = Skies::over(sight, &tracts, area);
        let reach = match key.size { 0..=2 => 160.0, 3 | 4 => 400.0, _ => side_m(key.size) / 20.0 };
        let courses = Courses::find(&sight.land, relief, &bounds, key.size, reach);
        let mut scope = Scope {
            sight,
            relief,
            when,
            size: key.size,
            bounds,
            from: [w, n],
            area,
            tracts,
            skies,
            courses,
            plans: BTreeMap::new(),
            squares: Vec::new(),
            taken: Taken::new(&[], [w, n], side_m(key.size)),
            rim: {
                let (rim, side) = (TakenRing::of(&sight.land.region.outline, GroundInk::Rock3, [w, n]), side_m(key.size));
                let near = rim.sides().any(|(a, b)| near::meet(round(a, b, NEAR_RIM_M), [0.0, -side, side, 0.0])) || !rim.holds([side / 2.0, -side / 2.0]);
                near.then_some(rim)
            },
            towns: Vec::new(),
            fronts: Vec::new(),
            quays: Vec::new(),
            fords: Vec::new(),
            rocks: sky::rock_inks(&sight.facts),
            fenced: Fenced::default(),
        };
        // Where a square of the net is the least that one sees, nobody asks for anything much smaller.
        let least_m2 = if key.size <= net::LAST_FINE { 0.0 } else { (side_m(key.size) / net::STREWN as f64).powi(2) / 2.0 };
        let near = bounds.grown(250.0);
        for id in &scope.tracts {
            let t = &sight.land.tracts[*id];
            if t.is_water() || !t.edge.bounds().meets(&near) { continue; }
            let Some(stock) = scope.skies.stocks.get(id) else { continue };
            if let Some(p) = Plan::of(sight, relief, *id, when, *stock, least_m2) { scope.plans.insert(*id, p); }
        }
        if key.size > net::LAST_FINE {
            let step = side_m(key.size) / net::STREWN as f64;
            let middle = |k: i32| (k as f64 + 0.5) * step;
            scope.squares = (0..net::STREWN * net::STREWN).map(|n| scope.number_at([w + middle(n % net::STREWN), s + middle(n / net::STREWN)])).collect();
        }
        scope
    }

    pub fn line(&self, tract: TractId) -> Option<&'a TractLine> { self.sight.board.tracts.get(tract) }

    /// Metres east and north of the patch's own corner; the picture's z is the second of
    /// them turned round.
    pub fn local(&self, at: [f64; 2]) -> [f64; 2] { [at[0] - self.from[0], at[1] - self.from[1]] }
    pub fn sheet(&self, local: [f64; 2]) -> [f64; 2] { [local[0] + self.from[0], local[1] + self.from[1]] }

    /// The triangle of the land under a spot and its height there before anybody dug.
    pub fn natural(&self, at: [f64; 2]) -> Option<(u32, f64)> {
        let s = Spot::from_m(at[0], at[1]);
        let t = self.sight.land.terrain.triangle_at(s)? as u32;
        Some((t, self.height_on(t, s)))
    }
    pub fn height_on(&self, triangle: u32, at: Spot) -> f64 {
        let t = &self.sight.land.terrain;
        let w = relief::weights(t, triangle, at);
        t.triangles[triangle as usize].iter().zip(w).map(|(c, w)| t.height_m[*c as usize] as f64 * w).sum()
    }
    /// The ground as it is drawn: the land with all that was dug, and the rivers let in.
    pub fn height(&self, at: [f64; 2]) -> f64 {
        self.courses.shape(at, self.sight.land.height(Spot::from_m(at[0], at[1])) as f64)
    }
    /// How shallow a river is for a ford that goes through it there: 1 in the ford, and nought some metres off.
    pub fn shallow(&self, at: [f64; 2]) -> f64 {
        const OVER_M: f64 = 6.0;
        self.fords.iter().map(|f| 1.0 - maths::ease(0.0, OVER_M, off_stretch(f.ends[0], f.ends[1], at).0 - f.half)).fold(0.0, f64::max)
    }
    /// Where something stands, in the patch's own metres.
    pub fn stand(&self, at: [f64; 2], up_m: f64) -> [f32; 3] {
        let l = self.local(at);
        [l[0] as f32, (self.height(at) + up_m) as f32, -l[1] as f32]
    }
    /// Does it fall to this patch to put up what stands here?
    pub fn is_mine(&self, at: [f64; 2]) -> bool {
        let s = Spot::from_m(at[0], at[1]);
        s.x >= self.bounds.lo.x && s.x < self.bounds.hi.x && s.y >= self.bounds.lo.y && s.y < self.bounds.hi.y
    }
    /// Does a spot lie in this tract? The cuts of a tract run on beyond its edge, so whoever puts
    /// something on one of its fields asks this as well.
    pub fn is_of(&self, at: [f64; 2], tract: TractId) -> bool { self.sight.land.tract_at(Spot::from_m(at[0], at[1])) == Some(tract) }
    /// The field, wood or open ground a spot lies in.
    pub fn lot_at(&self, at: [f64; 2]) -> Option<(&Plan, &Lot)> { self.lot_of(self.number_at(at)?) }
    fn number_at(&self, at: [f64; 2]) -> Option<(TractId, usize)> {
        let id = self.sight.land.tract_at(Spot::from_m(at[0], at[1]))?;
        let plan = self.plans.get(&id)?;
        let (_, natural) = self.natural(at)?;
        Some((id, plan.number(plan.uv(at, natural))))
    }
    fn lot_of(&self, (tract, n): (TractId, usize)) -> Option<(&Plan, &Lot)> { let plan = self.plans.get(&tract)?; Some((plan, plan.lots.get(n)?)) }
    /// The same as the ground is laid: from afar by the middle of the square of the net that holds the spot. Where that is
    /// water the spot itself tells it.
    pub fn field_at(&self, at: [f64; 2]) -> Option<(&Plan, &Lot)> {
        let of = |m: f64, from: f64| ((m - from) / side_m(self.size) * net::STREWN as f64).clamp(0.0, net::STREWN as f64 - 1.0) as usize;
        let known = self.squares.get(of(at[1], self.area[1]) * net::STREWN as usize + of(at[0], self.area[0]));
        known.copied().flatten().and_then(|k| self.lot_of(k)).or_else(|| self.lot_at(at))
    }
    /// Is this dry ground on which nobody has put anything, so many metres each way?
    pub fn is_free(&self, at: [f64; 2], room_m: f64) -> bool {
        if self.is_beyond(at, room_m) || self.taken.near(self.local(at), room_m) { return false; }
        if self.courses.bank(at).is_some_and(|b| b.off < room_m + 1.0) { return false; }
        !self.is_wet(at)
    }
    /// Does a fence run past within so many metres, 12 at most?
    pub fn by_a_fence(&self, at: [f64; 2], room_m: f64) -> bool {
        let p = self.local(at);
        self.fenced.near.as_ref().is_some_and(|n| n.at(p).iter().any(|i| { let (a, b) = self.fenced.runs[*i as usize]; off_stretch(a, b, p).0 < room_m }))
    }
    /// Does the line along which the region was cut out come so near, or is this beyond it? The net of the land goes on there
    /// a little, and there is no ground any more.
    pub fn is_beyond(&self, at: [f64; 2], room_m: f64) -> bool {
        let p = self.local(at);
        self.rim.as_ref().is_some_and(|r| !r.holds(p) || r.sides().any(|(a, b)| off_stretch(a, b, p).0 < room_m.min(NEAR_RIM_M)))
    }
    /// Does the outline of a town come so near?
    pub fn near_town(&self, at: [f64; 2], room_m: f64) -> bool {
        let p = self.local(at);
        self.towns.iter().any(|t| near::meet(t.around, [p[0] - room_m, p[1] - room_m, p[0] + room_m, p[1] + room_m]) && (holds(&t.corners, p) || t.sides().any(|(a, b)| off_stretch(a, b, p).0 < room_m)))
    }
    /// Under a lake or the sea.
    pub fn is_wet(&self, at: [f64; 2]) -> bool {
        let Some((t, natural)) = self.natural(at) else { return true };
        let land = &self.sight.land;
        if relief::basin(land, t).is_some_and(|b| natural < b.level + 0.2) { return true; }
        let s = Spot::from_m(at[0], at[1]);
        land.lakes.iter().any(|(_, p)| p.dam.is_some() && natural < p.level_m as f64 && p.edge.bounds().holds(s) && p.edge.holds(s))
    }
}

/// Outlines on which nothing else may stand: what people have put up. Where two of them
/// share ground the later one is seen. In the patch's own metres, east and north.
pub(crate) struct Taken { pub rings: Vec<TakenRing>, near: Option<Near> }

pub(crate) struct TakenRing { pub corners: Vec<[f64; 2]>, pub around: Box4, pub ink: GroundInk }

impl TakenRing {
    /// An outline from the sheet, measured from a corner of a patch.
    pub fn of(ring: &Ring, ink: GroundInk, from: [f64; 2]) -> TakenRing {
        let corners: Vec<[f64; 2]> = ring.0.iter().map(|s| { let (x, y) = s.m(); [x - from[0], y - from[1]] }).collect();
        TakenRing { around: around(&corners), corners, ink }
    }
    pub fn holds(&self, p: [f64; 2]) -> bool { near::meet(self.around, [p[0], p[1], p[0], p[1]]) && holds(&self.corners, p) }
    pub fn sides(&self) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
        let n = self.corners.len();
        (0..n).map(move |i| (self.corners[i], self.corners[(i + 1) % n]))
    }
}

/// What lies wholly inside another outline is seen on top of it, whichever was put up first:
/// a siding in its yard, the green down the middle of a motorway. Everything else keeps the
/// order in which it was put up.
fn in_order(rings: Vec<TakenRing>) -> Vec<TakenRing> {
    let inside = |a: &TakenRing, b: &TakenRing| {
        let (p, q) = (a.around, b.around);
        p[0] >= q[0] - 1.0 && p[1] >= q[1] - 1.0 && p[2] <= q[2] + 1.0 && p[3] <= q[3] + 1.0
            && (p[2] - p[0]) * (p[3] - p[1]) <= (q[2] - q[0]) * (q[3] - q[1])
            && a.corners.iter().filter(|c| holds(&b.corners, **c)).count() * 4 >= a.corners.len() * 3
    };
    let mut order: Vec<(usize, usize)> = (0..rings.len())
        .map(|i| ((i + 1..rings.len()).rev().find(|j| inside(&rings[i], &rings[*j])).unwrap_or(i), i))
        .collect();
    // The one that holds it stands at its own place, and it comes right after.
    order.sort_by_key(|(at, i)| (*at, *at != *i, *i));
    let mut rings: Vec<Option<TakenRing>> = rings.into_iter().map(Some).collect();
    order.into_iter().filter_map(|(_, i)| rings[i].take()).collect()
}

impl Taken {
    pub fn new(list: &[(Ring, GroundInk)], from: [f64; 2], side: f64) -> Taken { Taken::over(list, from, [0.0, -side, side, 0.0]) }
    /// The same over another area than that of a patch.
    pub fn over(list: &[(Ring, GroundInk)], from: [f64; 2], area: Box4) -> Taken {
        let side = area[2] - area[0];
        let rings: Vec<TakenRing> = list.iter().filter(|r| r.0.0.len() >= 3).map(|(r, ink)| TakenRing::of(r, *ink, from)).collect();
        let rings = in_order(rings);
        let near = (!rings.is_empty()).then(|| {
            let mut near = Near::over(area, 32.0f64.max(side / 48.0));
            for (i, r) in rings.iter().enumerate() {
                // By its sides and what lies between them, and not by its box, for a road goes
                // a long way.
                for (a, b) in r.sides() { near.put(round(a, b, 24.0), i as u32); }
                near.put_where(r.around, i as u32, |p| holds(&r.corners, p));
            }
            near
        });
        Taken { rings, near }
    }
    /// Those that may touch a box, the last put up first.
    pub fn meeting(&self, around: Box4) -> Vec<&TakenRing> {
        let Some(near) = &self.near else { return Vec::new() };
        near.meeting(around).into_iter().rev().map(|i| &self.rings[i as usize]).filter(|r| near::meet(r.around, around)).collect()
    }
    /// Does anything stand within so many metres, 24 at most?
    pub fn near(&self, p: [f64; 2], room_m: f64) -> bool {
        let Some(near) = &self.near else { return false };
        near.at(p).iter().any(|i| {
            let r = &self.rings[*i as usize];
            let b = r.around;
            near::meet(b, [p[0] - room_m, p[1] - room_m, p[0] + room_m, p[1] + room_m])
                && (holds(&r.corners, p) || r.sides().any(|(a, b)| off_stretch(a, b, p).0 < room_m))
        })
    }
}

pub(crate) fn around(corners: &[[f64; 2]]) -> Box4 {
    corners.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, c| [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[0]), b[3].max(c[1])])
}

/// Is a spot inside an outline?
pub(crate) fn holds(ring: &[[f64; 2]], p: [f64; 2]) -> bool {
    let mut inside = false;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) { inside = !inside; }
    }
    inside
}
