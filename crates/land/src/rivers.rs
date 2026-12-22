//! Rivers and lakes of the region: from fall lines and flows to reaches with a width, a
//! depth and water in every month.

use crate::border::{Borders, loops};
use crate::given::*;
use crate::mesh::Mesh;
use crate::pieces::water_of;
use crate::sheet::{NONE, Sheet};
use crate::{Pond, Reach, ReachEnd, Wet};
use base::*;
use planet::{Planet, Water};
use std::collections::BTreeMap;

/// Where rivers run on the net, before they have a shape.
pub(crate) struct Runs {
    /// Does a river of this region leave this point along its fall line?
    pub leaves: Vec<bool>,
    /// How many rivers come to a point, and the largest of them.
    ups: Vec<u8>,
    main: Vec<u32>,
    chains: Vec<Chain>,
}

struct Chain { points: Vec<u32>, ends: Ends, tidal: bool }

#[derive(Clone, Copy)]
enum Ends { AtPoint(u32), Sea, Lake(u32), Sinks, Leaves }

impl Runs {
    /// `in_region` says of a triangle whether it belongs to the region.
    pub fn find(s: &Sheet, mesh: &Mesh, in_region: &[bool]) -> Runs {
        let n = s.at.len();
        let leaves: Vec<bool> = (0..n)
            .map(|v| {
                s.runs(v) && {
                    let d = s.down[v];
                    mesh.round(v as u32).iter().any(|t| in_region[*t as usize] && s.triangles[*t as usize].contains(&d))
                }
            })
            .collect();
        let mut ups = vec![0u8; n];
        let mut main = vec![NONE; n];
        for v in 0..n {
            if !leaves[v] { continue; }
            let d = s.down[v] as usize;
            ups[d] = ups[d].saturating_add(1);
            let better = main[d] == NONE || {
                let m = main[d] as usize;
                s.flow[v] > s.flow[m] || (s.flow[v] == s.flow[m] && s.key[v] < s.key[m])
            };
            if better { main[d] = v as u32; }
        }
        let mut chains = Vec::new();
        for v in 0..n {
            // One begins at a spring, where a river comes into the region, below a lake and
            // at every meeting.
            if !leaves[v] || (ups[v] == 1 && !s.is_wet(v)) { continue; }
            let mut points = vec![v as u32];
            let mut at = v;
            let ends = loop {
                let to = s.down[at] as usize;
                points.push(to as u32);
                match s.water[to] {
                    Water::Sea => break Ends::Sea,
                    Water::Lake(l) => break Ends::Lake(l.0),
                    _ => {}
                }
                if ups[to] >= 2 && leaves[to] { break Ends::AtPoint(to as u32); }
                if !leaves[to] {
                    // Out over the border, or into the sand.
                    let goes_on = mesh.rim[to] || s.runs(to);
                    break if goes_on { Ends::Leaves } else { Ends::Sinks };
                }
                at = to;
            };
            // The tide comes up as far as the bed is low enough.
            let tide = matches!(ends, Ends::Sea)
                .then(|| points.iter().position(|p| s.surface(*p as usize) <= TIDE_M.value))
                .flatten();
            match tide {
                Some(i) if i > 0 && i + 1 < points.len() => {
                    let lower = points.split_off(i);
                    points.push(lower[0]);
                    chains.push(Chain { points, ends: Ends::AtPoint(lower[0]), tidal: false });
                    chains.push(Chain { points: lower, ends, tidal: true });
                }
                _ => chains.push(Chain { tidal: tide == Some(0), points, ends }),
            }
        }
        Runs { leaves, ups, main, chains }
    }

    /// The points before and after a point on a river, along the larger one.
    pub fn through(&self, s: &Sheet, v: u32) -> Option<[u32; 2]> {
        let i = v as usize;
        (self.ups[i] > 0 && self.leaves[i] && !s.is_wet(i)).then(|| [self.main[i], s.down[i]])
    }
}

/// Gives the rivers their shape. The second list holds, for each point a river leaves,
/// which reach that is.
pub(crate) fn reaches(s: &Sheet, runs: &Runs, borders: &Borders, planet: &Planet, lakes: &BTreeMap<u32, LakeId>) -> (Table<ReachId, Reach>, Vec<Option<ReachId>>) {
    let mut of = vec![None; s.at.len()];
    let mut begins: BTreeMap<u32, ReachId> = BTreeMap::new();
    for (i, c) in runs.chains.iter().enumerate() {
        let id = ReachId::new(i);
        begins.insert(c.points[0], id);
        for p in &c.points[..c.points.len() - 1] { of[*p as usize] = Some(id); }
    }
    let mut out = Table::new();
    for c in &runs.chains {
        let (first, last) = (c.points[0] as usize, c.points[c.points.len() - 1] as usize);
        let line = borders.line(&c.points);
        // Water a stretch carries on the mean of its length.
        let lower = c.points[c.points.len() - 2] as usize;
        let mean = (s.flow[first] as f64 + s.flow[lower] as f64) / 2.0;
        let sky = s.sky[lower] as usize;
        let flow = by_month(mean, planet.skin.high_water[sky], &planet.skin.rain[sky]);
        let fall = (s.surface(first) - s.surface(last)).max(0.0);
        let long = line.length_m().max(1.0);
        let high = flow.iter().copied().fold(0.0f32, f32::max) as f64;
        let mut wide = WIDE.value * maths::sqrt(high);
        // Manning: how deep so much water stands in a bed so wide, so steep and so rough.
        let steep = (fall / long).max(1.0e-5);
        let deep = maths::pow(high / wide.max(0.1) * BED_ROUGH.value / maths::sqrt(steep), 0.6);
        if c.tidal { wide *= ESTUARY.value; }
        out.add(Reach {
            key: key_of("reach").and(s.key[first].0).and(s.key[last].0),
            line,
            down: match c.ends { Ends::AtPoint(p) => begins.get(&p).copied(), _ => None },
            ends: match c.ends {
                Ends::AtPoint(_) => ReachEnd::River,
                Ends::Sea => ReachEnd::Sea,
                Ends::Lake(l) => lakes.get(&l).map_or(ReachEnd::LeavesRegion, |l| ReachEnd::Lake(*l)),
                Ends::Sinks => ReachEnd::Sinks,
                Ends::Leaves => ReachEnd::LeavesRegion,
            },
            flow,
            wide_m: wide as f32,
            deep_m: deep as f32,
            fall_m: fall as f32,
            tidal: c.tidal,
            salt: c.tidal,
        });
    }
    (out, of)
}

/// Spreads a mean flow over the year: a wave round the month of high water, as strong as
/// the rain is uneven. Snow keeps its water back until its month and needs no more.
fn by_month(mean: f64, high: Month, rain: &[u8; 12]) -> [f32; 12] {
    let (lo, hi) = rain.iter().fold((u8::MAX, 0u8), |(lo, hi), r| (lo.min(*r), hi.max(*r)));
    let uneven = if hi == 0 { 0.9 } else { (hi - lo) as f64 / (hi as f64 + lo as f64) };
    // Water in the ground evens out a steady rain a little less than fully; no river
    // turns round, however dry the season.
    let swing = 0.15 + 0.8 * uneven;
    let mut out = [0.0f32; 12];
    for (m, f) in out.iter_mut().enumerate() {
        let turn = maths::TAU * (m as f64 - high.0 as f64) / 12.0;
        *f = (mean * (1.0 + swing * maths::cos(turn))) as f32;
    }
    out
}

/// The lakes on the sheet, and the first of them for each of the planet's.
pub(crate) fn lakes(s: &Sheet, mesh: &Mesh, borders: &Borders, planet: &Planet) -> (Table<LakeId, Pond>, BTreeMap<u32, LakeId>, Vec<Option<LakeId>>) {
    let kind: Vec<u32> = (0..s.triangles.len()).map(|t| water_of(s, t)).collect();
    let mut lake_of = vec![None; s.triangles.len()];
    let mut out: Table<LakeId, Pond> = Table::new();
    let mut first_of = BTreeMap::new();
    let mut met = vec![false; s.triangles.len()];
    for first in 0..kind.len() {
        if met[first] || kind[first] < 2 { continue; }
        met[first] = true;
        let mut list = vec![first as u32];
        let mut i = 0;
        while i < list.len() {
            let t = list[i] as usize;
            i += 1;
            for o in mesh.across[t] {
                if o != NONE && !met[o as usize] && kind[o as usize] == kind[first] {
                    met[o as usize] = true;
                    list.push(o);
                }
            }
        }
        let id = out.next_id();
        for t in &list { lake_of[*t as usize] = Some(id); }
        let round = loops(s, mesh, &list, |o| lake_of[o as usize] == Some(id));
        let l = kind[first] - 2;
        let lake = &planet.lakes[LakeId(l)];
        first_of.entry(l).or_insert(id);
        out.add(Pond {
            key: key_of("lake").and(crate::pieces::triangle_key(s, first as u32).0),
            // An island in it is not told of by the outline. Its ground is a tract like any.
            edge: borders.ring(&round[0]),
            level_m: lake.level_m,
            salt: lake.salt,
            dam: None,
            since: crate::cut::LONG_AGO,
        });
    }
    (out, first_of, lake_of)
}

/// What each point of the net lies under.
pub(crate) fn wet(s: &Sheet, mesh: &Mesh, lake_of: &[Option<LakeId>], reach_of: &[Option<ReachId>]) -> Vec<Wet> {
    (0..s.at.len())
        .map(|v| match s.water[v] {
            Water::Sea => Wet::Sea,
            Water::Lake(_) => mesh.round(v as u32).iter().find_map(|t| lake_of[*t as usize]).map_or(Wet::Dry, Wet::Lake),
            _ => reach_of[v].map_or(Wet::Dry, Wet::River),
        })
        .collect()
}
