//! A played area: a rectangle of the planet laid flat, its long side north
//! to south, and the search for the one that crosses the most climates.
//!
//! The area is laid flat about its middle as a map of equal distances from
//! the middle (azimuthal equidistant): every point keeps its true distance and
//! bearing from the middle, and the corners of an area of 240 by 168 km on a
//! planet of 350 km are stretched by a few per cent across.

use rayon::prelude::*;

use crate::m;
use crate::climate::{Climate, Group, Koppen, classify};
use crate::grid::{V3, add, cross, from_lat_lon, scale, unit};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    /// The middle's latitude and longitude, radians.
    pub lat: f64,
    pub lon: f64,
    /// North to south and east to west, km.
    pub ns_km: f64,
    pub ew_km: f64,
    pub radius_km: f64,
}

impl Area {
    /// The point `x` km east and `y` km north of the middle, laid flat.
    pub fn point(&self, x: f64, y: f64) -> V3 {
        let c = from_lat_lon(self.lat, self.lon);
        let z = [0.0, 0.0, 1.0];
        let e = unit(cross(z, c));
        let n = cross(c, e);
        let d = (x * x + y * y).sqrt() / self.radius_km;
        if d == 0.0 {
            return c;
        }
        let dir = unit(add(scale(e, x), scale(n, y)));
        unit(add(scale(c, m::cos(d)), scale(dir, m::sin(d))))
    }

    /// The points of a lattice over the area, `step` km apart, row by row from
    /// the north-west corner: (x east, y north, point).
    pub fn lattice(&self, step: f64) -> Vec<(f64, f64, V3)> {
        let (nx, ny) = ((self.ew_km / step).round() as usize, (self.ns_km / step).round() as usize);
        let mut out = Vec::with_capacity(nx * ny);
        for j in 0..ny {
            for i in 0..nx {
                let x = -self.ew_km / 2.0 + (i as f64 + 0.5) * step;
                let y = self.ns_km / 2.0 - (j as f64 + 0.5) * step;
                out.push((x, y, self.point(x, y)));
            }
        }
        out
    }
}

/// What an area holds: its share of land, the share of its land in each
/// Köppen class, and the share of its land both in each class and below
/// `LOW_M` (where towns stand).
#[derive(Clone, Debug)]
pub struct Holds {
    pub land: f64,
    pub classes: [f64; 30],
    pub low: [f64; 30],
}

/// Land below this is lowland, m.
pub const LOW_M: f32 = 800.0;

impl Holds {
    pub fn group(&self, g: Group) -> f64 {
        Koppen::ALL.iter().filter(|k| k.group() == g).map(|&k| self.classes[k as usize]).sum()
    }
    /// Share of the land that is lowland of group `g`.
    pub fn low_group(&self, g: Group) -> f64 {
        Koppen::ALL.iter().filter(|k| k.group() == g).map(|&k| self.low[k as usize]).sum()
    }
    /// The least of: lowland of group A, land of group B, lowland of group C
    /// (a jungle town, a desert town and a temperate town, not a town of the
    /// tropical highlands).
    pub fn least_abc(&self) -> f64 {
        self.low_group(Group::A).min(self.group(Group::B)).min(self.low_group(Group::C))
    }
    /// Classes holding at least `min` of the land.
    pub fn count(&self, min: f64) -> usize {
        self.classes.iter().filter(|&&v| v >= min).count()
    }
    /// Groups A, B and C all hold at least `min` of the land.
    pub fn abc(&self, min: f64) -> bool {
        self.group(Group::A) >= min && self.group(Group::B) >= min && self.group(Group::C) >= min
    }
}

/// The twelve months at a point of a climate, read smoothly and brought to the
/// ground's own height `h` (m against the sea), with its class.
pub fn months_here(clim: &Climate, p: V3, h: f32, lapse_c_km: f64) -> ([f32; 12], [f32; 12], Koppen) {
    let (mut t, r) = clim.months_at(p);
    if h > 0.0 {
        let hc = clim.grid.sample(&clim.height_m, p).max(0.0);
        let dt = (lapse_c_km * (hc - h) as f64 / 1000.0) as f32;
        for v in &mut t {
            *v += dt;
        }
    }
    let k = classify(&t, &r, p[2] >= 0.0);
    (t, r, k)
}

/// What an area holds, read at points `step` km apart; `height` gives the
/// ground at a point, m against the sea.
pub fn holds(area: &Area, clim: &Climate, height: &(dyn Fn(V3) -> f32 + Sync), lapse_c_km: f64, step: f64) -> Holds {
    let pts = area.lattice(step);
    let got: Vec<Option<(Koppen, bool)>> = pts
        .par_iter()
        .map(|&(_, _, p)| {
            let h = height(p);
            if h <= 0.0 { None } else { Some((months_here(clim, p, h, lapse_c_km).2, h < LOW_M)) }
        })
        .collect();
    tally(got.into_iter(), pts.len())
}

fn tally(got: impl Iterator<Item = Option<(Koppen, bool)>>, all: usize) -> Holds {
    let mut classes = [0.0; 30];
    let mut low = [0.0; 30];
    let mut land = 0usize;
    for (k, l) in got.flatten() {
        classes[k as usize] += 1.0;
        if l {
            low[k as usize] += 1.0;
        }
        land += 1;
    }
    if land > 0 {
        for v in classes.iter_mut().chain(low.iter_mut()) {
            *v /= land as f64;
        }
    }
    Holds { land: land as f64 / all as f64, classes, low }
}

/// The area of `ns_km` by `ew_km`, at least half land, that crosses the most
/// climates: the one that holds the most of the least of lowland of group A,
/// land of group B and lowland of group C (`Holds::least_abc`, in whole per
/// cent: a jungle town, a desert town and a temperate one),
/// then the most classes holding 2 per cent of its land each, then the most
/// land. Middles are tried every 2 degrees of latitude and about every 12 km
/// of longitude, and read at points 8 km apart.
pub fn best(clim: &Climate, height: &(dyn Fn(V3) -> f32 + Sync), lapse_c_km: f64, ns_km: f64, ew_km: f64) -> Option<(Area, Holds)> {
    let r = clim.grid.radius_km;
    let half_deg = (ns_km / 2.0 / r).to_degrees();
    let mut tries = Vec::new();
    let mut lat = -90.0 + half_deg + 1.0;
    while lat <= 90.0 - half_deg - 1.0 {
        let around = std::f64::consts::TAU * r * m::cos(lat.to_radians());
        let k = (around / 12.0).round().max(1.0) as usize;
        for i in 0..k {
            tries.push((lat.to_radians(), -std::f64::consts::PI + i as f64 / k as f64 * std::f64::consts::TAU));
        }
        lat += 2.0;
    }
    let scored: Vec<(i64, usize)> = tries
        .par_iter()
        .enumerate()
        .map(|(k, &(la, lo))| {
            let a = Area { lat: la, lon: lo, ns_km, ew_km, radius_km: r };
            let h = holds_coarse(&a, clim, height);
            let least = h.least_abc();
            let score = if h.land < 0.5 { i64::MIN } else { (least * 100.0).floor() as i64 * 1_000_000 + h.count(0.02) as i64 * 1000 + (h.land * 999.0) as i64 };
            (score, k)
        })
        .collect();
    let (score, k) = scored.iter().cloned().max_by_key(|&(s, k)| (s, std::cmp::Reverse(k)))?;
    if score == i64::MIN {
        return None;
    }
    let (la, lo) = tries[k];
    let a = Area { lat: la, lon: lo, ns_km, ew_km, radius_km: r };
    let h = holds(&a, clim, height, lapse_c_km, 2.0);
    Some((a, h))
}

/// A quick reading for the search: the climate's own cells at points 8 km
/// apart, with no correction for height.
fn holds_coarse(area: &Area, clim: &Climate, height: &(dyn Fn(V3) -> f32 + Sync)) -> Holds {
    let pts = area.lattice(8.0);
    let got = pts.iter().map(|&(_, _, p)| {
        let h = height(p);
        if h > 0.0 { Some((clim.koppen[clim.grid.cell_of(p)], h < LOW_M)) } else { None }
    });
    tally(got, pts.len())
}

/// A town chosen in an area for its climate.
#[derive(Clone, Debug)]
pub struct Town {
    pub name: &'static str,
    /// km east and north of the area's middle.
    pub x: f64,
    pub y: f64,
    pub point: V3,
    pub height_m: f32,
    pub koppen: Koppen,
    pub temp_c: [f32; 12],
    pub rain_mm: [f32; 12],
}

/// Three towns in an area: a hot wet one (group A, wet and low), a dry one
/// (group B, dry and low) and a temperate one (group C, near 12 °C a year and
/// low), read at points 2 km apart; a group the area lacks gives no town.
pub fn towns(area: &Area, clim: &Climate, height: &(dyn Fn(V3) -> f32 + Sync), lapse_c_km: f64) -> Vec<Town> {
    let pts = area.lattice(2.0);
    let read: Vec<Option<Town>> = pts
        .par_iter()
        .map(|&(x, y, p)| {
            let h = height(p);
            if h <= 0.0 {
                return None;
            }
            let (t, r, k) = months_here(clim, p, h, lapse_c_km);
            Some(Town { name: "", x, y, point: p, height_m: h, koppen: k, temp_c: t, rain_mm: r })
        })
        .collect();
    let all: Vec<&Town> = read.iter().flatten().collect();
    let sum = |a: &[f32; 12]| a.iter().sum::<f32>();
    let mut out = Vec::new();
    let pick = |g: Group, key: &dyn Fn(&Town) -> f32| -> Option<Town> {
        all.iter().filter(|t| t.koppen.group() == g).min_by(|a, b| key(a).total_cmp(&key(b))).map(|t| (*t).clone())
    };
    // towns stand low: each 100 m of height counts against a place as much as
    // 50 mm of rain short, 20 mm too many in the dry town, or 1 °C off 12
    if let Some(mut t) = pick(Group::A, &|t| -sum(&t.rain_mm).min(2500.0) + t.height_m / 2.0) {
        t.name = "HOT AND WET";
        out.push(t);
    }
    if let Some(mut t) = pick(Group::B, &|t| sum(&t.rain_mm) + t.height_m / 5.0) {
        t.name = "DRY";
        out.push(t);
    }
    if let Some(mut t) = pick(Group::C, &|t| (sum(&t.temp_c) / 12.0 - 12.0).abs() + t.height_m / 100.0) {
        t.name = "TEMPERATE";
        out.push(t);
    }
    out
}
