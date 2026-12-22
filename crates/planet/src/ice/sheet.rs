//! Where ice lies, how thick it is and how fast it moves.
//!
//! Snow that a summer does not melt turns to ice and flows down until it has reached a
//! place warm enough to melt all of it. So the ice is followed like water, with a rain
//! that is above nought on cold ground and below nought on warm ground, and it reaches as
//! far as something of it is left. How thick it lies follows from what ice is: it gives
//! way when the weight pressing it down the slope is more than it can bear (Nye 1951), so
//! thickness times slope is the same length everywhere, some eleven metres. From the edge
//! inward the surface is built up by that rule, a kilometre high after fifty kilometres on
//! level ground, a hundred metres in a steep valley.

use crate::Net;
use crate::place::far_km;
use crate::sky::{LAPSE_C_KM, by_pole};
use crate::wear::flood::{Drains, NONE, flood, key, point_of};
use crate::work::Work;
use base::maths;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

base::givens! { pub(crate) GIVENS:
    /// What a day a degree above freezing melts of ice.
    MELTS_MM = 6.0, "mm a day and °C", Unchecked, "Braithwaite 1995, between snow and bare ice";
    /// Thickness of ice times the slope of its surface, on Earth: what it bears before it
    /// gives way, a hundred thousand pascals, over its weight.
    ICE_BEARS_M = 11.3, "m", WorkedOut, "1e5 Pa / (900 kg/m³ x 9.8 m/s²)";
    /// Rain and snow lost for each degree that a cold spell is colder.
    COLD_IS_DRY = 0.025, "share a °C", Unchecked, "ice cores of the last cold spell";
    /// How far below the sea ground can lie and still carry ice that rests on it.
    ICE_WADES_M = 250.0, "m", Unchecked, "beds of the ice sheets that lay over shelves";
}

/// Ice at rest in its shape, and on the move inside it.
pub(crate) struct Sheet {
    /// Metres, for every point.
    pub ice_m: Vec<f32>,
    /// The ways the ice takes over the ground where it could lie, and for each place in
    /// their order what passes, in m³ a year, and what of that melts there.
    pub drains: Option<Drains>,
    pub passes: Vec<f64>,
    pub melts: Vec<f64>,
}

impl Sheet {
    pub fn lies(&self, p: usize) -> bool {
        self.ice_m[p] > 0.0
    }
}

/// Metres of ice that a year adds at a place, or takes.
fn grows(warmth: &[f32; 12], rain: &[f32; 12], colder: f64, dry: f64) -> f64 {
    let (mut snow, mut melt) = (0.0, 0.0);
    for m in 0..12 {
        let warm = warmth[m] as f64 - colder;
        // Between -2 and 2 degrees some days bring snow and some rain.
        snow += rain[m] as f64 * dry * ((2.0 - warm) / 4.0).clamp(0.0, 1.0);
        // Within a month warm days come among cold ones.
        let above = if warm > 5.0 { warm } else if warm > -5.0 { (warm + 5.0) * (warm + 5.0) / 20.0 } else { 0.0 };
        melt += above * 30.4 * MELTS_MM.value;
    }
    (snow - melt) / 1000.0 / 0.9
}

/// The ice there would be with the planet so much colder than the sky says, and the sea
/// standing at a height.
pub(crate) fn grow(work: &Work, colder_c: f64, sea_m: f64) -> Sheet {
    let net: &Net = &work.net;
    let n = net.len();
    let radius_km = work.settings.radius_km;
    let none = Sheet { ice_m: vec![0.0; n], drains: None, passes: Vec::new(), melts: Vec::new() };
    if work.warmth.len() != n || work.rain.len() != n {
        return none;
    }
    let colder: Vec<f64> = net.points.par_iter().map(|w| colder_c * by_pole(crate::place::lat_lon(*w).lat)).collect();
    let dry = (1.0 - COLD_IS_DRY.value * colder_c).max(0.3);
    // Ice is looked for only where the year is cold enough for a tongue of it to arrive.
    let too_warm: Vec<bool> = (0..n)
        .into_par_iter()
        .map(|p| {
            let year = work.warmth[p].iter().map(|c| *c as f64).sum::<f64>() / 12.0 - colder[p];
            year > 6.0 || work.height[p] < sea_m - ICE_WADES_M.value
        })
        .collect();
    if too_warm.iter().all(|w| *w) {
        return none;
    }

    let mut ice = vec![0f64; n];
    let mut sheet = none;
    // Twice: ice that has grown thick lies higher, and there it is colder.
    for _ in 0..2 {
        let top: Vec<f64> = (0..n).into_par_iter().map(|p| work.height[p].max(sea_m) + ice[p]).collect();
        let drains = flood(net, radius_km, &top, &too_warm, None, |_, _| 1.0);
        let adds: Vec<f64> = drains
            .order
            .par_iter()
            .map(|p| {
                let p = *p as usize;
                let up = LAPSE_C_KM.value * ice[p] / 1000.0;
                grows(&work.warmth[p], &work.rain[p], colder[p] + up, dry) * net.area_km2[p] as f64 * 1.0e6
            })
            .collect();
        let mut passes = vec![0f64; adds.len()];
        let mut melts = vec![0f64; adds.len()];
        for i in (0..adds.len()).rev() {
            let comes = passes[i];
            if adds[i] >= 0.0 {
                passes[i] = comes + adds[i];
            } else {
                melts[i] = comes.min(-adds[i]);
                passes[i] = comes - melts[i];
            }
            let to = drains.at[drains.down[drains.order[i] as usize] as usize];
            if to != NONE {
                passes[to as usize] += passes[i];
            }
        }
        // Ice lies where some passes, or where the last of it has just melted.
        let mut lies = vec![false; n];
        for (i, p) in drains.order.iter().enumerate() {
            lies[*p as usize] = passes[i] > 0.0 || melts[i] > 0.0;
        }
        close_gaps(net, &too_warm, &mut lies);
        ice = shape(net, radius_km, work, &lies, sea_m);
        sheet = Sheet { ice_m: ice.iter().map(|m| *m as f32).collect(), drains: Some(drains), passes, melts };
    }
    sheet
}

/// Ice spreads sideways and leaves no lanes between its tongues: a point with ice on most
/// sides has ice.
fn close_gaps(net: &Net, too_warm: &[bool], lies: &mut Vec<bool>) {
    for _ in 0..2 {
        let next: Vec<bool> = (0..lies.len())
            .into_par_iter()
            .map(|p| {
                let around = net.around(p);
                lies[p] || !too_warm[p] && around.iter().filter(|o| lies[**o as usize]).count() * 2 > around.len()
            })
            .collect();
        *lies = next;
    }
}

/// Builds the surface up from the edge of the ice inward, the lowest place first.
fn shape(net: &Net, radius_km: f64, work: &Work, lies: &[bool], sea_m: f64) -> Vec<f64> {
    let n = lies.len();
    let mut surface = vec![f64::INFINITY; n];
    let mut done = vec![false; n];
    let mut edge: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
    // Over a stretch d from a surface s to a bed b the new surface s + x has a thickness
    // of s + x - b, and thickness times slope is what ice bears: (s - b + x) x = bears d.
    let next = |s: f64, bed: f64, far_m: f64| {
        let over = s - bed;
        s + (maths::sqrt(over * over + 4.0 * ICE_BEARS_M.value * far_m) - over) / 2.0
    };
    for p in 0..n {
        if !lies[p] {
            continue;
        }
        for o in net.around(p) {
            let q = *o as usize;
            if !lies[q] {
                let from = work.height[q].max(sea_m);
                surface[p] = surface[p].min(next(from, work.height[p], 1000.0 * far_km(net, radius_km, p, q)));
            }
        }
        if surface[p].is_finite() {
            edge.push(Reverse(key(surface[p], p)));
        }
    }
    while let Some(Reverse(k)) = edge.pop() {
        let p = point_of(k);
        if done[p] {
            continue;
        }
        done[p] = true;
        for o in net.around(p) {
            let q = *o as usize;
            if !lies[q] || done[q] {
                continue;
            }
            let s = next(surface[p], work.height[q], 1000.0 * far_km(net, radius_km, p, q));
            if s < surface[q] {
                surface[q] = s;
                edge.push(Reverse(key(s, q)));
            }
        }
    }
    (0..n).map(|p| if done[p] { (surface[p] - work.height[p]).max(0.0) } else { 0.0 }).collect()
}
