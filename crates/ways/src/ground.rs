//! What the ways remember of the ground for when no land is at hand.
//!
//! Traders ask for routes every day, and in the woods beyond the last road the answer goes
//! over open ground. So once, when the net is made, the tracts are walked over from spots
//! strewn some kilometres apart, and what it takes to get from each spot to those round it
//! is noted: how far, how high, and what lies in the way. With it stand the ice of every
//! month and the streams that could feed a canal. It is small, and never changes.

use crate::boxes::Boxes;
use crate::given::*;
use crate::ice::{Still, open_months};
use crate::queue::Queue;
use crate::relief::{BEYOND, Relief, WET};
use base::*;
use land::{Land, Reach};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// About how far apart the spots are strewn.
const APART_M: f64 = 3200.0;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Ground {
    pub spots: Vec<Spot>,
    /// Which part of each month the water of a canal is open there, in 255ths.
    pub open: Vec<[u8; 12]>,
    pub walks: Vec<Walk>,
    pub springs: Vec<Spring>,
    #[serde(skip)]
    near: OnceLock<Nearby>,
}

/// Open ground between two of the spots. All in metres; what a river costs to cross is
/// in `along`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Walk { pub ends: [u32; 2], pub along: u32, pub up: u32, pub down: u32 }

/// Where a stretch of river begins, how high, and what it carries in its driest month.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Spring { pub at: Spot, pub high_m: f32, pub m3_s: f32 }

#[derive(Clone, Debug)]
pub(crate) struct Nearby {
    spots: Boxes<u32>,
    starts: Vec<u32>,
    steps: Vec<Step>,
}

/// One way out of a spot.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Step { pub to: u32, pub along: f32, pub up: f32, pub down: f32 }

impl Nearby {
    pub fn from(&self, spot: u32) -> &[Step] {
        &self.steps[self.starts[spot as usize] as usize..self.starts[spot as usize + 1] as usize]
    }
}

impl Ground {
    pub fn of(land: &Land, relief: &Relief) -> Ground {
        let mut g = Ground::default();
        let tracts = land.tracts.rows();
        let dry: Vec<bool> = tracts
            .iter()
            .map(|t| t.into.is_empty() && relief.what(t.middle.x as f64, t.middle.y as f64) & (WET | BEYOND) == 0 && !t.is_water())
            .collect();
        let mut strewn: Boxes<u32> = Boxes::new(APART_M);
        let mut seeds: Vec<usize> = Vec::new();
        for (i, t) in tracts.iter().enumerate() {
            if !dry[i] || strewn.nearest(t.middle, APART_M, |s| Some(g.spots[s as usize].far(t.middle))).is_some() { continue; }
            strewn.put(t.middle, g.spots.len() as u32);
            g.spots.push(t.middle);
            g.open.push(open_months(&t.warmth_c, Still::Canal.deep_m(), false));
            seeds.push(i);
        }
        let wades: Vec<f32> = land.reaches.rows().iter().map(|r| wade_km(r) as f32 * 1000.0).collect();
        g.walk_out(land, &dry, &seeds, &wades);
        for (_, r) in land.reaches.iter() {
            let Some(at) = r.line.0.first() else { continue };
            let least = r.flow.iter().copied().fold(f32::MAX, f32::min);
            g.springs.push(Spring { at: *at, high_m: relief.high_at(*at) as f32, m3_s: least.max(0.0) });
        }
        g
    }

    /// Walks outward from all spots at once. Where two walks meet lies a way between the
    /// spots they came from.
    fn walk_out(&mut self, land: &Land, dry: &[bool], seeds: &[usize], wades: &[f32]) {
        const NOBODY: u32 = u32::MAX;
        #[derive(Clone, Copy)]
        struct Been { from: u32, cost: u64, along: f32, up: f32, down: f32 }
        let tracts = land.tracts.rows();
        let mut been = vec![Been { from: NOBODY, cost: u64::MAX, along: 0.0, up: 0.0, down: 0.0 }; tracts.len()];
        let mut queue: Queue<u32> = Queue::new();
        for (k, i) in seeds.iter().enumerate() {
            been[*i] = Been { from: k as u32, cost: 0, along: 0.0, up: 0.0, down: 0.0 };
            queue.put(0, *i as u32);
        }
        let step = |a: usize, b: &land::Beside| {
            let (t, o) = (&tracts[a], &tracts[b.tract.index()]);
            let over = b.over.map_or(0.0, |r| wades.get(r.index()).copied().unwrap_or(0.0));
            let along = (t.middle.far(o.middle) * WINDS.value) as f32 + over;
            (along, o.height_m - t.height_m)
        };
        let worth = |along: f32, up: f32, down: f32| ((along as f64 + OPEN_CLIMB.value * (up + down) as f64 / 2.0) * 100.0) as u64;
        while let Some((cost, i)) = queue.take() {
            let here = been[i as usize];
            if here.cost != cost { continue; }
            for b in &tracts[i as usize].beside {
                let o = b.tract.index();
                if !dry[o] { continue; }
                let (along, rise) = step(i as usize, b);
                let next = Been { from: here.from, cost: 0, along: here.along + along, up: here.up + rise.max(0.0), down: here.down + (-rise).max(0.0) };
                let next = Been { cost: worth(next.along, next.up, next.down).max(cost), ..next };
                if next.cost < been[o].cost {
                    been[o] = next;
                    queue.put(next.cost, o as u32);
                }
            }
        }
        let mut best: BTreeMap<(u32, u32), (u64, Walk)> = BTreeMap::new();
        for i in 0..tracts.len() {
            let a = been[i];
            if a.from == NOBODY { continue; }
            for b in &tracts[i].beside {
                let o = been[b.tract.index()];
                if o.from == NOBODY || o.from <= a.from { continue; }
                let (along, rise) = step(i, b);
                // From the meeting on, the second walk is gone the other way.
                let (up, down) = (a.up + rise.max(0.0) + o.down, a.down + (-rise).max(0.0) + o.up);
                let along = a.along + along + o.along;
                let walk = Walk { ends: [a.from, o.from], along: along as u32, up: up as u32, down: down as u32 };
                let cost = worth(along, up, down);
                let known = best.entry((a.from, o.from)).or_insert((cost, walk));
                if cost < known.0 { *known = (cost, walk); }
            }
        }
        self.walks = best.into_values().map(|w| w.1).collect();
    }

    pub fn nearby(&self) -> &Nearby {
        self.near.get_or_init(|| {
            let mut spots = Boxes::new(APART_M);
            for (i, s) in self.spots.iter().enumerate() { spots.put(*s, i as u32); }
            let mut starts = vec![0u32; self.spots.len() + 1];
            for w in &self.walks { for e in w.ends { starts[e as usize + 1] += 1; } }
            for i in 1..starts.len() { starts[i] += starts[i - 1]; }
            let mut next = starts.clone();
            let mut steps = vec![Step { to: 0, along: 0.0, up: 0.0, down: 0.0 }; self.walks.len() * 2];
            for w in &self.walks {
                let [a, b] = w.ends;
                let (along, up, down) = (w.along as f32, w.up as f32, w.down as f32);
                steps[next[a as usize] as usize] = Step { to: b, along, up, down };
                next[a as usize] += 1;
                steps[next[b as usize] as usize] = Step { to: a, along, up: down, down: up };
                next[b as usize] += 1;
            }
            Nearby { spots, starts, steps }
        })
    }

    /// The nearest of the strewn spots, and metres to it as one walks.
    pub fn spot_near(&self, at: Spot) -> Option<(u32, f64)> {
        let (s, far) = self.nearby().spots.nearest(at, 60_000.0, |s| Some(self.spots[s as usize].far(at)))?;
        Some((s, far * WINDS.value))
    }

    /// The spots that one comes by on the best walk from one of them to another.
    pub fn walk(&self, from: u32, to: u32) -> Option<Vec<u32>> {
        let near = self.nearby();
        let mut been: BTreeMap<u32, (u64, u32)> = BTreeMap::from([(from, (0, from))]);
        let mut queue: Queue<u32> = Queue::new();
        queue.put(0, from);
        while let Some((cost, at)) = queue.take() {
            if been.get(&at).is_none_or(|b| b.0 != cost) { continue; }
            if at == to { break; }
            for s in near.from(at) {
                let next = cost + ((s.along as f64 + OPEN_CLIMB.value * (s.up + s.down) as f64 / 2.0) * 100.0) as u64;
                if been.get(&s.to).is_none_or(|b| next < b.0) {
                    been.insert(s.to, (next, at));
                    queue.put(next, s.to);
                }
            }
        }
        let mut out = vec![to];
        let mut at = to;
        while at != from {
            at = been.get(&at)?.1;
            out.push(at);
        }
        out.reverse();
        Some(out)
    }

    /// Which part of each month water is open here.
    pub fn open_at(&self, at: Spot) -> [u8; 12] {
        self.spot_near(at).map_or([255; 12], |s| self.open[s.0 as usize])
    }

    /// Cubic metres a second that could be led to a spot at this height, in the driest
    /// month: half of the best stream above it that is near enough.
    pub fn water_for(&self, at: Spot, high_m: f64) -> f64 {
        let best = self.springs.iter()
            .filter(|s| s.high_m as f64 >= high_m && s.at.far(at) <= FEED_KM.value * 1000.0)
            .map(|s| s.m3_s as f64)
            .fold(0.0, f64::max);
        (best * FEED_SHARE.value).max(TRICKLE_M3_S.value)
    }
}

/// How deep a river is when it carries so much of what it does at its highest. A wide bed
/// fills with the flow to the power of three fifths (Manning).
pub(crate) fn deep_at(r: &Reach, flow: f64) -> f64 {
    let high = r.flow.iter().copied().fold(0.0f32, f32::max) as f64;
    if high <= 0.0 { return 0.0; }
    r.deep_m as f64 * maths::pow((flow / high).clamp(0.0, 1.0), 0.6)
}

/// Metres of water in an ordinary month.
pub(crate) fn usual_deep(r: &Reach) -> f64 {
    deep_at(r, r.flow.iter().map(|f| *f as f64).sum::<f64>() / 12.0)
}

/// What crossing a river without a bridge is worth, as kilometres of the same ground. Whoever
/// asks how far it is, by the ways or over open ground, asks this.
pub fn wade_km(r: &Reach) -> f64 {
    if usual_deep(r) <= FORD_M.value { FORD_KM.value } else { FERRY_KM.value + r.wide_m as f64 / 1000.0 }
}
