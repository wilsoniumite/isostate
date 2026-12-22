//! Where land and sea meet: waves eat the coast, and what they and the rivers bring is
//! laid down on the floor of the sea.
//!
//! A shelf is built from the shore outward. Near the land the floor is raised until the
//! waves stir it, a few metres down; further out it lies deeper. At its outer edge it
//! ends in a slope that mud can just stand at, and grows seaward as long as mud comes.
//! When the sea falls, a shelf is a coastal plain. Where a river brings more than the
//! waves can carry off, it builds land of its own, a delta.

use super::flood::{key, point_of};
use crate::Net;
use crate::place::far_km;
use base::maths;
use rayon::prelude::*;
use std::collections::BinaryHeap;

base::givens! { pub(crate) GIVENS:
    /// How fast waves of an open sea cut back a coast of shale.
    WAVES_EAT_KM = 0.4, "km a million years", Unchecked, "cliffs go back 1 to 100 mm a year, less behind their own platform";
    /// How far down the waves plane the rock off.
    WAVES_REACH_M = 8.0, "m", Unchecked, "shore platforms";
    /// Water this deep before a coast lets the waves arrive with all their strength.
    WAVES_NEED_M = 30.0, "m", Unchecked, "half the length of a storm wave";
    /// What waves and currents along a coast take from the mouth of a river.
    DRIFT_M3 = 100000.0, "m³ a year", Unchecked, "sand carried along open coasts";
    /// How deep a shelf lies far from any shore, below what it has beside it.
    SHELF_M = 60.0, "m", Unchecked, "shelves of the Earth before the ice ages lowered them";
    /// And how far out it takes to get two thirds of the way there.
    SHELF_KM = 25.0, "km", Unchecked, "slope of the Earth's shelves, 2 m in a km";
    /// The slope at which mud rests on the edge of a shelf.
    MUD_RESTS = 0.07, "rise over run", Unchecked, "continental slopes, 4 degrees";
    /// Metres of mud it takes to raise the floor of the sea by one: the crust sinks under
    /// the weight. Mud of 2.4 on rock that gives way of 3.3, in place of water of 1.03.
    FLOOR_SINKS = 2.5, "ratio", WorkedOut, "(3.3 - 1.03) / (3.3 - 2.4)";
}

/// The ground as the shore works on it.
pub(crate) struct Shore<'a> {
    pub net: &'a Net,
    pub radius_km: f64,
    pub sea: &'a [bool],
    pub sea_m: f64,
    /// Million years.
    pub step: f64,
}

/// What is under way over the floor of the sea.
pub(crate) struct Bringing {
    /// Metres on a square kilometre at each point, and that times the kilometres it has
    /// come from the shore.
    load: Vec<f64>,
    came: Vec<f64>,
    mouth: Vec<bool>,
}

impl Bringing {
    pub fn nothing(points: usize) -> Bringing {
        Bringing { load: vec![0.0; points], came: vec![0.0; points], mouth: vec![false; points] }
    }
    /// A river ends here.
    pub fn by_river(&mut self, p: usize, load: f64) {
        if load > 0.0 {
            self.load[p] += load;
            self.mouth[p] = true;
        }
    }
    pub fn by_waves(&mut self, p: usize, load: f64) {
        self.load[p] += load.max(0.0);
    }
}

impl Shore<'_> {
    /// Waves cut back what stands beside the sea: soft rock into bays, while hard rock
    /// stays as headlands. Shallow water before a coast takes their strength, so a delta
    /// with its shelf is safe where a cliff over deep water is not. Gives the new height
    /// of each point that lost any.
    pub fn waves(&self, height: &[f64], loose_m: &[f64], wears: &[f64], loose_wears: f64, bringing: &mut Bringing) -> Vec<(u32, f64)> {
        let low = self.sea_m - WAVES_REACH_M.value;
        let cut: Vec<(u32, f64, u32)> = (0..self.net.len())
            .into_par_iter()
            .filter_map(|p| {
                if self.sea[p] || height[p] <= low {
                    return None;
                }
                let around = self.net.around(p);
                let (mut open, mut far, mut wet) = (0.0f64, 0.0f64, 0.0f64);
                let mut deepest: Option<usize> = None;
                for o in around {
                    let q = *o as usize;
                    if !self.sea[q] {
                        continue;
                    }
                    wet += 1.0;
                    open += ((self.sea_m - height[q]) / WAVES_NEED_M.value).clamp(0.0, 1.0);
                    far += far_km(self.net, self.radius_km, p, q);
                    if deepest.is_none_or(|d| (height[q], q) < (height[d], d)) {
                        deepest = Some(q);
                    }
                }
                let to = deepest?;
                let power = open / around.len() as f64;
                let soft = if loose_m[p] > WAVES_REACH_M.value { loose_wears } else { wears[p] };
                let goes = WAVES_EAT_KM.value * soft * power * self.step / (far / wet);
                let mut now = low + (height[p] - low) * maths::exp(-goes);
                if now < self.sea_m + 1.0 && power > 0.1 {
                    now = low;
                }
                Some((p as u32, now, to as u32))
            })
            .collect();
        for (p, now, to) in &cut {
            let p = *p as usize;
            bringing.by_waves(*to as usize, (height[p] - now) * self.net.area_km2[p] as f64);
        }
        cut.into_iter().map(|(p, now, _)| (p, now)).collect()
    }

    /// Lays down what was brought, from the shallowest place to the deepest, each passing
    /// on what it has no room for. Returns the metres of mud laid at each point that got
    /// any; the floor is raised in `height`.
    pub fn settle(&self, height: &mut [f64], mut b: Bringing) -> Vec<(u32, f64)> {
        let mut laid = Vec::new();
        let mut waiting: BinaryHeap<u64> = BinaryHeap::new();
        // 0 not come to yet, 1 waiting, 2 done.
        let mut state = vec![0u8; b.load.len()];
        for p in 0..b.load.len() {
            if b.load[p] > 0.0 && self.sea[p] {
                waiting.push(key(height[p], p));
                state[p] = 1;
            }
        }
        // A million m³ is a metre on a square kilometre, and the step is in millions of
        // years, so the two millions cancel.
        let drift = DRIFT_M3.value * self.step;
        let mut lower: Vec<(usize, f64, f64)> = Vec::new();
        while let Some(k) = waiting.pop() {
            let p = point_of(k);
            state[p] = 2;
            let load = b.load[p];
            if load <= 1e-9 {
                continue;
            }
            let km2 = self.net.area_km2[p] as f64;
            let went = b.came[p] / load;
            let builds = if b.mouth[p] { (load - drift).max(0.0) } else { 0.0 };
            let foot = self
                .net
                .around(p)
                .iter()
                .map(|o| *o as usize)
                .filter(|q| self.sea[*q])
                .map(|q| height[q] + MUD_RESTS.value * 1000.0 * far_km(self.net, self.radius_km, p, q))
                .fold(f64::MAX, f64::min);
            let deep = WAVES_REACH_M.value + SHELF_M.value * (1.0 - maths::exp(-went / SHELF_KM.value));
            let shelf = (self.sea_m - deep).min(foot);
            let costs = km2 * FLOOR_SINKS.value;
            let mut takes = load.min((shelf - height[p]).max(0.0) * costs);
            if builds > takes {
                // The delta comes out of the water, a little above it.
                takes = builds.min((self.sea_m + 2.0 - height[p]).max(0.0) * costs).max(takes);
            }
            if takes > 0.0 {
                height[p] += takes / costs;
                laid.push((p as u32, takes / km2));
            }
            let left = load - takes;
            if left <= 1e-9 {
                continue;
            }
            lower.clear();
            let mut falls = 0.0;
            for o in self.net.around(p) {
                let q = *o as usize;
                if self.sea[q] && state[q] != 2 {
                    let far = far_km(self.net, self.radius_km, p, q);
                    let fall = (height[p] - height[q]).max(0.0) / far + 1e-4;
                    falls += fall;
                    lower.push((q, fall, far));
                }
            }
            // With nowhere lower to go, the rest is a film of mud over the deep.
            for (q, fall, far) in &lower {
                let share = left * fall / falls;
                b.load[*q] += share;
                b.came[*q] += share * (went + far);
                if state[*q] == 0 {
                    state[*q] = 1;
                    waiting.push(key(height[*q], *q));
                }
            }
        }
        laid
    }
}
