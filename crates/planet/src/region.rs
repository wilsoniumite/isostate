//! Picking a piece of the planet (design page 3, "Picking a region").
//!
//! A region is laid out on a flat sheet that touches the ball in its middle. The sheet
//! keeps areas true (Lambert 1772): a field of a hectare on the ball is a hectare on the
//! sheet wherever it lies, so ground, harvests and people per square kilometre never have
//! to be put right. What gives way is length, and little: in the corners of the usual
//! region a road is four in a hundred longer one way and shorter the other. The further
//! from the middle, the more, and where that is too much a region ends.
//!
//! [`offer`] finds the region that a new game suggests, [`card`] says what one gets, and [`shores`] finds two
//! lands with a sea between them.

pub(crate) mod card;
pub(crate) mod offer;
pub(crate) mod shores;

use crate::place::{V3, dot, east_north, v3, way};
use crate::{LatLon, Planet, Region, Size, Water, Way};
use base::*;
pub(crate) use card::card;
pub(crate) use offer::offer;

base::givens! { pub(crate) GIVENS:
    /// Longest and shortest length on the sheet, one beside the other on the ball, that a
    /// region still bears at its corners.
    STRETCHES = 1.15, "ratio", Chosen, "a sixth more or less is not seen on a map";
    /// With less dry land than this there are few towns and many goods nobody can make.
    LAND_LEAST_KM2 = 15000.0, "km²", Chosen, "a little over a third of the usual region";
    /// With more, the late years run slowly.
    LAND_MOST_KM2 = 60000.0, "km²", Chosen, "twice the land of a usual region, and as much as a large one has where three quarters of it are dry";
}

/// Kilometres from west to east and from south to north. The usual one was as large as the large one until
/// 28 December 2026, before anybody knew what a town costs a day: about the area of Scotland. Half of it opens
/// with some ten towns and has some twenty a hundred years later, which is as many as a person can know by name.
pub(crate) fn size_km(size: Size) -> [f64; 2] {
    match size {
        Size::Small => [120.0, 160.0],
        Size::Usual => [170.0, 238.0],
        Size::Large => [240.0, 336.0],
    }
}

/// The same on a ball of this size: smaller where the sheet does not reach to the corners, which for the
/// large one is so below some 210 km of radius.
pub(crate) fn fitting_km(size: Size, radius_km: f64) -> [f64; 2] {
    let km = size_km(size);
    let fits = (reaches_km(radius_km) / (maths::hypot(km[0], km[1]) / 2.0) * 0.999).min(1.0);
    km.map(|km| km * fits)
}

/// A click asks for as large a part of a region to be land, whatever its size.
fn least_land_km2(size: Size) -> f64 {
    let area = |s: Size| size_km(s).iter().product::<f64>();
    LAND_LEAST_KM2.value * area(size) / area(Size::Usual)
}

/// How far from its middle a region may reach on a ball of this size.
fn reaches_km(radius_km: f64) -> f64 {
    let k = STRETCHES.value;
    2.0 * radius_km * maths::sqrt(1.0 - 1.0 / (k * k))
}

/// The sheet: where it touches, and which way is east and north on it.
#[derive(Clone, Copy)]
pub(crate) struct Sheet {
    middle: V3,
    east: V3,
    north: V3,
    radius_km: f64,
}

impl Sheet {
    pub fn at(middle: LatLon, radius_km: f64) -> Sheet {
        let m = v3(way(middle));
        // The way is kept in short numbers; made exactly one long again, a spot goes to the
        // ball and comes back to itself.
        let long = maths::sqrt(dot(m, m));
        let middle = [m[0] / long, m[1] / long, m[2] / long];
        let (east, north) = east_north(middle);
        Sheet { middle, east, north, radius_km }
    }

    /// Kilometres east and north of the middle. None on the far half of the ball.
    #[inline]
    pub fn km(&self, w: V3) -> Option<(f64, f64)> {
        let up = dot(w, self.middle);
        if up <= 0.0 {
            return None;
        }
        let k = maths::sqrt(2.0 / (1.0 + up)) * self.radius_km;
        Some((k * dot(w, self.east), k * dot(w, self.north)))
    }

    /// How far a way leans to the middle's, as `dot` has it, that ends so many kilometres from it on the sheet.
    pub fn near(&self, far_km: f64) -> f64 {
        let half = (far_km / self.radius_km / 2.0).min(1.0);
        // A hair less, so that a corner is not lost by a rounding.
        1.0 - 2.0 * half * half - 1e-9
    }

    pub fn way(&self, x_km: f64, y_km: f64) -> Way {
        let (x, y) = (x_km / self.radius_km, y_km / self.radius_km);
        let long = maths::hypot(x, y);
        // Beyond the far side of the ball there is no more sheet; its edge stands for it.
        let short = long.min(2.0);
        let angle = 2.0 * maths::asin(short / 2.0);
        let (c, s) = (maths::cos(angle), if long > 0.0 { maths::sin(angle) / long } else { 0.0 });
        let at = |i: usize| (c * self.middle[i] + s * (x * self.east[i] + y * self.north[i])) as f32;
        Way([at(0), at(1), at(2)])
    }

    /// How much longer a length can be on the ball than on the sheet, so far from the
    /// middle, or the other way about.
    pub fn stretch(&self, far_km: f64) -> f64 {
        let half = (far_km / self.radius_km / 2.0).min(1.0);
        1.0 / maths::sqrt((1.0 - half * half).max(1e-6))
    }

    /// How far from the middle a region may reach.
    pub fn reaches_km(&self) -> f64 { reaches_km(self.radius_km) }
}

pub(crate) fn rectangle(middle: LatLon, wide_km: f64, tall_km: f64) -> Region {
    let long = |km: f64| if km.is_finite() { km.abs().clamp(1.0, 20_000.0) * 1000.0 } else { 1000.0 };
    Region { middle, outline: Ring::rectangle(Spot::new(0, 0), long(wide_km), long(tall_km), 0.0) }
}

pub(crate) fn to_spot(region: &Region, way: Way, radius_km: f64) -> Option<Spot> {
    let (x, y) = Sheet::at(region.middle, radius_km).km(v3(way))?;
    Some(Spot::from_m(x * 1000.0, y * 1000.0))
}

pub(crate) fn to_way(region: &Region, spot: Spot, radius_km: f64) -> Way {
    let (x, y) = spot.km();
    Sheet::at(region.middle, radius_km).way(x, y)
}

/// A region of this size round a click, grown until it holds enough land or the sheet ends.
/// A click near a pole gets the nearest region that does not cover it.
pub(crate) fn region_at(planet: &Planet, at: LatLon, size: Size) -> Region {
    let radius_km = planet.settings.radius_km;
    let usual = fitting_km(size, radius_km);
    let least_km2 = least_land_km2(size);
    let middle = off_the_poles(at, radius_km, usual);
    let sheet = Sheet::at(middle, radius_km);
    // Every point near enough to matter, once, with its land.
    let reach = sheet.reaches_km();
    let mut land: Vec<(f64, f64)> = Vec::new();
    for (p, w) in planet.net.points.iter().enumerate() {
        if matches!(planet.skin.water[p], Water::Sea | Water::Lake(_)) {
            continue;
        }
        if let Some((x, y)) = sheet.km(v3(*w)) {
            // How many times as large a rectangle of this shape first holds the point.
            let size = (2.0 * x.abs() / usual[0]).max(2.0 * y.abs() / usual[1]);
            if maths::hypot(x, y) <= reach {
                land.push((size, planet.net.area_km2[p] as f64));
            }
        }
    }
    land.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut held, mut size) = (0.0f64, 1.0f64);
    for (at, km2) in &land {
        held += km2;
        size = *at;
        if held >= least_km2 {
            break;
        }
    }
    let corner = maths::hypot(usual[0], usual[1]) / 2.0;
    let pole = pole_km(&sheet) * 2.0 / usual[1];
    let most = (reach / corner * 0.999).min(pole * 0.999);
    let size = if held >= least_km2 { size.clamp(1.0, most.max(1.0)) } else { most.max(1.0) };
    rectangle(middle, usual[0] * size, usual[1] * size)
}

/// Kilometres on the sheet from its middle to the nearer pole, straight north or south.
pub(crate) fn pole_km(sheet: &Sheet) -> f64 {
    // The angle from the middle to the pole, as a length on a sheet that keeps areas.
    let angle = maths::acos(sheet.middle[2].abs());
    2.0 * sheet.radius_km * maths::sin(angle / 2.0)
}

/// Moves a middle toward the equator until a region of this size leaves the pole out.
pub(crate) fn off_the_poles(at: LatLon, radius_km: f64, size_km: [f64; 2]) -> LatLon {
    let half = (size_km[1] / 2.0 + 5.0) / (2.0 * radius_km);
    let least = (2.0 * maths::asin(half)).to_degrees();
    let most = (90.0 - least).max(0.0);
    let lat = if at.lat.is_finite() { at.lat.clamp(-most, most) } else { 0.0 };
    LatLon { lat, lon: if at.lon.is_finite() { at.lon } else { 0.0 } }
}
