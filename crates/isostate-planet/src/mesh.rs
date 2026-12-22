//! The globe's meshes: each of the cube's six faces blown up onto the ball
//! as a mesh of its own, its points on the globe's grid (`globe::vertex`),
//! each drawn out from the middle by the height of what is there, the
//! heights taller than they are by a stated factor (`Relief`).
//!
//! The planet is drawn one unit across from its middle to its sea. Its own
//! axes are turned into Bevy's (`to_bevy`): its north is Bevy's up, and the
//! point at 0° north 0° east faces the camera as it starts.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;
use isostate_globe::grid::V3;
use rayon::prelude::*;
use std::sync::LazyLock;

use crate::globe;

/// A point of the planet in Bevy's axes: the planet's north (its z) is up.
/// A turn of the axes, so a mesh's sides face the way they did.
pub fn to_bevy(p: V3) -> Vec3 {
    Vec3::new(p[1] as f32, p[2] as f32, p[0] as f32)
}

/// A point in Bevy's axes back in the planet's.
pub fn from_bevy(v: Vec3) -> V3 {
    [v.z as f64, v.x as f64, v.y as f64]
}

/// How much taller than they are the heights are drawn. The planet is 350 km
/// to its middle and its highest ground some 4 km, a ninetieth of that:
/// drawn true, the globe is a smooth ball. Her rule of 10 December: the
/// view may exaggerate, by a factor it states.
pub const FACTOR_DEFAULT: f32 = 4.0;
pub const FACTORS: [f32; 7] = [1.0, 2.0, 4.0, 6.0, 10.0, 16.0, 25.0];

/// How far from the middle a point is drawn: the sea and lakes at their
/// water, the land at its top, in planet radii.
pub fn drawn(top_m: f32, water: u8, radius_km: f64, factor: f32) -> f32 {
    let h = if water == globe::SEA { 0.0 } else { top_m.max(0.0) };
    1.0 + h / (radius_km as f32 * 1000.0) * factor
}

/// An sRGB colour as the linear colour a mesh's points carry.
pub fn linear(c: [u8; 3]) -> [f32; 4] {
    // (worked out once for each of a byte's values: the film lays some 400,000 points a frame)
    static OF: LazyLock<[f32; 256]> = LazyLock::new(|| {
        std::array::from_fn(|x| {
            let s = x as f32 / 255.0;
            if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
        })
    });
    let of = &*OF;
    [of[c[0] as usize], of[c[1] as usize], of[c[2] as usize], 1.0]
}

/// The order a face's triangles are wound in so that they face out: the
/// faces are not all turned the same way on the cube.
fn outward(n: usize, f: usize) -> bool {
    let a = globe::vertex(n, f, 0, 0);
    let b = globe::vertex(n, f, 1, 0);
    let c = globe::vertex(n, f, 0, 1);
    let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    let x = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    x[0] * a[0] + x[1] * a[1] + x[2] * a[2] > 0.0
}

/// A face's triangles over its `n` by `n` squares.
pub fn indices(n: usize, f: usize) -> Vec<u32> {
    let s = globe::side(n);
    let out = outward(n, f);
    let mut idx = Vec::with_capacity(6 * n * n);
    for j in 0..n {
        for i in 0..n {
            let a = (j * s + i) as u32;
            let (b, c, d) = (a + 1, a + s as u32, a + s as u32 + 1);
            if out {
                idx.extend_from_slice(&[a, b, d, a, d, c]);
            } else {
                idx.extend_from_slice(&[a, d, b, a, c, d]);
            }
        }
    }
    idx
}

/// A face's points, each drawn out to its radius (`radius(v)`, `v` the point's
/// index in the whole globe's grid).
pub fn positions(n: usize, f: usize, radius: &(dyn Fn(usize) -> f32 + Sync)) -> Vec<[f32; 3]> {
    let s = globe::side(n);
    (0..s * s)
        .into_par_iter()
        .map(|k| {
            let (i, j) = (k % s, k / s);
            let p = to_bevy(globe::vertex(n, f, i, j)) * radius(globe::index(n, f, i, j));
            p.to_array()
        })
        .collect()
}

/// Each point's normal from its neighbours on the face (one-sided at the
/// face's edges), pointing out.
pub fn normals(n: usize, pos: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let s = globe::side(n);
    (0..s * s)
        .into_par_iter()
        .map(|k| {
            let (i, j) = (k % s, k / s);
            let at = |i: usize, j: usize| Vec3::from_array(pos[j * s + i]);
            let dx = at((i + 1).min(n), j) - at(i.saturating_sub(1), j);
            let dy = at(i, (j + 1).min(n)) - at(i, j.saturating_sub(1));
            let mut nrm = dx.cross(dy).normalize_or_zero();
            let p = at(i, j);
            if nrm.dot(p) < 0.0 {
                nrm = -nrm;
            }
            if nrm == Vec3::ZERO { p.normalize_or_zero().to_array() } else { nrm.to_array() }
        })
        .collect()
}

/// A face's mesh.
pub fn face(n: usize, f: usize, pos: Vec<[f32; 3]>, col: Vec<[f32; 4]>) -> Mesh {
    let nrm = normals(n, &pos);
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    m.insert_indices(Indices::U32(indices(n, f)));
    m
}

/// Lay new points and colours on a face's mesh, its triangles kept.
pub fn relay(m: &mut Mesh, n: usize, pos: Vec<[f32; 3]>, col: Option<Vec<[f32; 4]>>) {
    let nrm = normals(n, &pos);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    if let Some(col) = col {
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    }
}

/// Lines between pairs of points, each its colour (a line list).
pub fn lines(mut pts: Vec<[f32; 3]>, mut col: Vec<[f32; 4]>) -> Mesh {
    // (a mesh with no points is refused by the renderer: an empty one is a line of no length at the middle)
    if pts.is_empty() {
        pts = vec![[0.0; 3]; 2];
        col = vec![[0.0; 4]; 2];
    }
    let mut m = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pts);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_face_turns_its_triangles_out() {
        let n = 8;
        for f in 0..6 {
            let pos = positions(n, f, &|_| 1.0);
            let idx = indices(n, f);
            for t in idx.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from_array(pos[k as usize]));
                assert!((b - a).cross(c - a).dot(a) > 0.0, "face {f}: a triangle faces in");
            }
        }
    }

    #[test]
    fn the_axes_turn_and_turn_back() {
        let p = [0.2, -0.5, 0.84];
        let q = from_bevy(to_bevy(p));
        assert!((0..3).all(|k| (p[k] - q[k]).abs() < 1e-6));
        // the planet's north is up
        assert_eq!(to_bevy([0.0, 0.0, 1.0]), Vec3::Y);
    }
}
