//! The winds, and a way to follow them over a net without any squares.
//!
//! Air is passed from point to point. Each point takes what it gets from the neighbours
//! that lie upwind, the more the straighter they lie. Taking the points in the order of
//! their longitude, once from west to east for the winds that blow that way and once
//! back for the others, brings air from any shore to the far side of any land in one
//! walk, so nothing has to be repeated until it settles.

use crate::Net;
use crate::place::{self, dot, east_north, v3};
use base::maths;
use rayon::prelude::*;

pub(crate) struct Air<'a> {
    net: &'a Net,
    radius_km: f64,
    /// Degrees.
    pub lat: Vec<f32>,
    /// All points from west to east.
    round: Vec<u32>,
}

impl<'a> Air<'a> {
    pub fn over(net: &'a Net, radius_km: f64) -> Air<'a> {
        let at: Vec<(f32, f32)> = net
            .points
            .par_iter()
            .map(|w| {
                let at = place::lat_lon(*w);
                (at.lat as f32, at.lon as f32)
            })
            .collect();
        let mut round: Vec<u32> = (0..net.len() as u32).collect();
        round.par_sort_unstable_by(|a, b| at[*a as usize].1.total_cmp(&at[*b as usize].1).then(a.cmp(b)));
        Air { net, radius_km, lat: at.into_iter().map(|a| a.0).collect(), round }
    }

    /// Follows a wind over the whole ball. `wind` says how it blows at a point, in metres
    /// a second to the east and to the north. `at` is called for each point after those
    /// upwind of it, with them and their shares, the kilometres the air has come from
    /// them, and its speed.
    pub fn blow(
        &self,
        rounds: usize,
        wind: impl Fn(usize) -> [f64; 2],
        mut at: impl FnMut(usize, &[(usize, f64)], f64, f64),
    ) {
        let mut up: Vec<(usize, f64)> = Vec::with_capacity(16);
        for _ in 0..rounds {
            for p in &self.round {
                self.step(*p as usize, true, &wind, &mut up, &mut at);
            }
            for p in self.round.iter().rev() {
                self.step(*p as usize, false, &wind, &mut up, &mut at);
            }
        }
    }

    #[inline]
    fn step(
        &self,
        p: usize,
        eastward: bool,
        wind: &impl Fn(usize) -> [f64; 2],
        up: &mut Vec<(usize, f64)>,
        at: &mut impl FnMut(usize, &[(usize, f64)], f64, f64),
    ) {
        let [u, v] = wind(p);
        if (u > 0.0) != eastward {
            return;
        }
        let speed = maths::hypot(u, v);
        if speed < 1e-6 {
            return;
        }
        let here = v3(self.net.points[p]);
        let (east, north) = east_north(here);
        let goes = [
            (u * east[0] + v * north[0]) / speed,
            (u * east[1] + v * north[1]) / speed,
            (u * east[2] + v * north[2]) / speed,
        ];
        up.clear();
        let (mut sum, mut far) = (0.0f64, 0.0f64);
        for o in self.net.around(p) {
            let there = v3(self.net.points[*o as usize]);
            let way = [here[0] - there[0], here[1] - there[1], here[2] - there[2]];
            let along = dot(goes, way);
            if along <= 0.0 {
                continue;
            }
            let share = along * along / dot(way, way).max(1e-18);
            up.push((*o as usize, share));
            sum += share;
            far += share * along;
        }
        if sum <= 0.0 {
            return;
        }
        for u in up.iter_mut() {
            u.1 /= sum;
        }
        at(p, up.as_slice(), far / sum * self.radius_km, speed);
    }

    /// Dust or anything else that the usual wind of the year picks up in some places and
    /// lets fall over the next so many kilometres. 1 is the air over a wide source.
    pub fn carry(&self, source: &[f32], keeps_km: f64) -> Vec<f32> {
        let mut held = source.to_vec();
        self.blow(
            2,
            |p| belt_wind(self.lat[p] as f64),
            |p, up, far, _| {
                let came: f64 = up.iter().map(|(o, share)| held[*o] as f64 * share).sum();
                let keeps = maths::exp(-far / keeps_km);
                held[p] = (came * keeps + source[p] as f64 * (1.0 - keeps)) as f32;
            },
        );
        held
    }
}

base::givens! { pub(crate) GIVENS:
    /// The trade winds at their strongest.
    TRADES_M_S = 6.0, "m a second", Unchecked, "surface winds of the Earth";
    /// The west winds of the middle latitudes.
    WESTERLIES_M_S = 8.0, "m a second", Unchecked, "surface winds of the Earth";
    /// The east winds near the poles.
    POLAR_M_S = 4.0, "m a second", Unchecked, "surface winds of the Earth";
    /// How strongly air rises where the trade winds meet, beside ordinary weather.
    MEETING_LIFTS = 2.1, "ratio", Unchecked, "rain of the equator beside that of the west winds";
    /// And how little it rises where it sinks between the belts.
    SINKING_LIFTS = 0.1, "ratio", Unchecked, "rain of the dry latitudes";
}

/// The wind so many degrees from where the trade winds meet: from the east and towards
/// the middle, then from the west and towards the pole, then from the east again.
pub(crate) fn belt_wind(off: f64) -> [f64; 2] {
    let side = if off < 0.0 { -1.0 } else { 1.0 };
    let a = off.abs();
    if a < 30.0 {
        let s = maths::sin(maths::PI * a / 30.0);
        [-TRADES_M_S.value * (0.35 * (1.0 - a / 30.0) + s).min(1.0) - 0.2, -side * 2.5 * s]
    } else if a < 60.0 {
        let s = maths::sin(maths::PI * (a - 30.0) / 30.0);
        [WESTERLIES_M_S.value * s + 0.3, side * (0.3 + 1.5 * s)]
    } else {
        let s = maths::sin(maths::PI * ((a - 60.0) / 60.0).min(0.9));
        [-POLAR_M_S.value * s - 0.3, -side * (0.2 + s)]
    }
}

/// How readily the sky lifts air: much where the trades meet, hardly at all where it
/// sinks again some 25 degrees away, well under the storms of the west winds. The first two
/// numbers are the degrees from the middle of the belts, as the one and the other have
/// followed the sun; the last is how strong the storms are.
pub(crate) fn lift(from_meeting: f64, from_middle: f64, storms: f64) -> f64 {
    let bell = |t: f64| maths::exp(-t * t);
    let from_storms = from_middle.abs() - 50.0;
    let wide = if from_storms < 0.0 { 14.0 } else { 20.0 };
    SINKING_LIFTS.value + MEETING_LIFTS.value * bell(from_meeting / 10.0) + 1.1 * storms * bell(from_storms / wide)
}
