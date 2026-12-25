//! Where the eye stands before the ball, what lies under the pointer, and the frame round a
//! region.

use super::shape::{on_globe, on_sheet};
use super::state::State;
use super::{BallEye, LENS, Stand};
use glam::{DVec3, dvec3};
use planet::{LatLon, Region, Way};

/// The same turn of the axes as in `shape::on_globe`, there and back.
fn seen(way: Way) -> DVec3 { dvec3(way.0[0] as f64, way.0[2] as f64, -way.0[1] as f64) }
fn way(seen: DVec3) -> Way { Way([seen.x as f32, -seen.z as f32, seen.y as f32]) }

pub(super) fn stand(eye: &BallEye, radius_km: f64) -> Stand {
    let (from, to, up) = looks(eye, radius_km);
    Stand { eye: from.as_vec3().to_array(), to: to.as_vec3().to_array(), up: up.as_vec3().to_array() }
}

fn looks(eye: &BallEye, radius_km: f64) -> (DVec3, DVec3, DVec3) {
    let far = eye.far_km.max(0.001);
    if eye.flat {
        let to = dvec3(eye.at.lon.to_radians() * radius_km, 0.0, -eye.at.lat.to_radians() * radius_km);
        return (to + DVec3::Y * far, to, DVec3::NEG_Z);
    }
    let out = seen(eye.at.way()).normalize_or_zero();
    // Towards the pole, along the ground. Over a pole any way will do, so long as it is the
    // one that is come to by going there.
    let north = DVec3::Y - out * out.y;
    let up = if north.length() > 1e-6 {
        north.normalize()
    } else {
        let lon = eye.at.lon.to_radians();
        dvec3(-lon.cos(), 0.0, lon.sin()) * out.y.signum()
    };
    (out * (radius_km + far), out * radius_km, up)
}

pub(super) fn pick(eye: &BallEye, radius_km: f64, shape: f32, screen: [f32; 2]) -> Option<LatLon> {
    let (from, to, up) = looks(eye, radius_km);
    let ahead = (to - from).normalize_or_zero();
    let right = ahead.cross(up).normalize_or_zero();
    let half = (LENS as f64 / 2.0).tan();
    let (x, y) = ((screen[0] as f64 * 2.0 - 1.0) * half * shape as f64, (1.0 - screen[1] as f64 * 2.0) * half);
    let ray = (ahead + right * x + up * y).normalize_or_zero();
    if eye.flat {
        if ray.y >= -1e-9 { return None; }
        let at = from + ray * (-from.y / ray.y);
        let (lon, lat) = ((at.x / radius_km).to_degrees(), (-at.z / radius_km).to_degrees());
        // Beyond its end the map goes on with its beginning.
        return (lat.abs() <= 90.0).then_some(LatLon { lat, lon: (lon + 180.0).rem_euclid(360.0) - 180.0 });
    }
    // The nearer of the two places where the ray goes through the ball.
    let along = -from.dot(ray);
    let off = from.length_squared() - along * along;
    let r2 = radius_km * radius_km;
    if along <= 0.0 || off > r2 { return None; }
    let at = from + ray * (along - (r2 - off).sqrt());
    Some(way(at / radius_km).lat_lon())
}

/// The border of a region, laid over the hills it crosses.
pub(super) fn frame(state: &State, region: &Region, heights: f32, flat: bool) -> Vec<[f32; 3]> {
    const EACH_SIDE: usize = 48;
    let ring = &region.outline.0;
    let mut out = Vec::with_capacity(ring.len() * EACH_SIDE + 1);
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        for k in 0..EACH_SIDE {
            let w = region.to_way(a.toward(b, k as f64 / EACH_SIDE as f64), state.radius_km);
            let up = state.surface_m(state.net.nearest(w)) / 1000.0 * heights + 0.4 + 0.1 * heights;
            out.push(if flat {
                let mut at = w.lat_lon();
                // A frame over the edge of the map goes on beyond it in one piece.
                while at.lon - region.middle.lon > 180.0 { at.lon -= 360.0; }
                while at.lon - region.middle.lon < -180.0 { at.lon += 360.0; }
                on_sheet(at.lat as f32, at.lon as f32, state.radius_km, up)
            } else {
                on_globe(w.0, state.radius_km, up)
            });
        }
    }
    if let Some(first) = out.first().copied() { out.push(first); }
    out
}
