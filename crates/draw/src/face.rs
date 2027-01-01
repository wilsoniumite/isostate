//! The face of a cut through the land. What lies nearer than the line has been taken away
//! by the shaders; here is the wall of earth that then stands toward the player.

use crate::card::Card;
use crate::digest::Digest;
use crate::eye::View;
use crate::making::lay_plain;
use glam::Vec3;
use scene::{GroundInk, GroundMesh, SliceFace};
use std::collections::BTreeMap;

pub(crate) struct Face {
    digest: u64,
    pub points: wgpu::Buffer,
    pub corners: wgpu::Buffer,
    pub ground: u32,
    /// Shafts, galleries and tunnels come after the ground.
    pub all: u32,
    ends: [[f64; 2]; 2],
}

pub(crate) fn digest(face: &SliceFace) -> u64 {
    let mut d = Digest::new();
    for e in face.ends.as_flattened() { d.long(*e); }
    for mesh in std::iter::once(&face.ground).chain(&face.tunnels) {
        d.numbers(mesh.points.as_flattened());
        d.add(mesh.corners.len() as u64);
    }
    d.done()
}

impl Face {
    /// Keeps the one on the card if it is still the same.
    pub fn follow(kept: Option<Face>, card: &Card, face: &SliceFace, view: &View) -> Option<Face> {
        let digest = digest(face) ^ u64::from(ahead_of(face, view)[0] > 0.0);
        if let Some(k) = kept && k.digest == digest { return Some(k); }
        let mut ground = lay_plain(&face.ground);
        let deep = depths(face, view);
        ground.join(lay_plain(&deep));
        let earth = ground.corners.len() as u32;
        for t in &face.tunnels { ground.join(lay_plain(t)); }
        if ground.corners.is_empty() { return None; }
        Some(Face {
            digest,
            points: card.buffer("face of the cut", ground.bytes(), wgpu::BufferUsages::VERTEX),
            corners: card.buffer("faces of the cut", bytemuck::cast_slice(&ground.corners), wgpu::BufferUsages::INDEX),
            ground: earth,
            all: ground.corners.len() as u32,
            ends: face.ends,
        })
    }

    /// Its first end, measured from the eye: from there its points are counted.
    pub fn corner(&self, view: &View) -> Vec3 { view.from_eye(self.ends[0][0], 0.0, self.ends[0][1]) }
}

/// The direction over the ground, east and south, in which the land stays.
fn ahead_of(face: &SliceFace, view: &View) -> [f32; 2] {
    let [x, z, ..] = crate::told::cut_row(view, face.ends);
    [x, z]
}

/// Below what is known, and beyond both ends, the earth goes on. Without it one would look
/// under the wall into nothing.
fn depths(face: &SliceFace, view: &View) -> GroundMesh {
    let along = [(face.ends[1][0] - face.ends[0][0]) as f32, -(face.ends[1][1] - face.ends[0][1]) as f32];
    let long = (along[0] * along[0] + along[1] * along[1]).sqrt().max(1.0);
    // The turf and the foot of the wall at each of its columns. Behind it the earth reaches up to between the two: a
    // mountain may be higher than the wall is deep, so no one height would do for all of it.
    let mut columns: BTreeMap<i64, [f32; 2]> = BTreeMap::new();
    for p in &face.ground.points {
        let t = (p[0] * along[0] + p[2] * along[1]) / (long * long);
        let own = columns.entry((t as f64 * 1.0e5).round() as i64).or_insert([f32::MAX, f32::MIN]);
        *own = [own[0].min(p[1]), own[1].max(p[1])];
    }
    let mut tops: Vec<(f32, f32)> = columns.iter().map(|(t, y)| ((*t as f64 / 1.0e5) as f32, (y[0] + y[1]) * 0.5)).collect();
    // Where the wall ends before the line does, the region ends, and beyond it lies the sea.
    const SEA: f32 = -0.5;
    let left = tops.first().map_or((0.0, SEA), |(t, top)| (*t, if *t > 1.0e-3 { SEA } else { *top }));
    let right = tops.last().map_or((1.0, SEA), |(t, top)| (*t, if *t < 1.0 - 1.0e-3 { SEA } else { *top }));
    tops.insert(0, left);
    tops.insert(0, (-3.0, left.1));
    tops.push(right);
    tops.push((4.0, right.1));
    let away = ahead_of(face, view);
    let at = |t: f32, y: f32| [along[0] * t + away[0] * 0.4, y, along[1] * t + away[1] * 0.4];
    let foot = tops.iter().map(|t| t.1).fold(f32::MAX, f32::min) - 80_000.0;
    let many = tops.len() * 2;
    GroundMesh {
        points: tops.iter().flat_map(|(t, top)| [at(*t, foot), at(*t, *top)]).collect(),
        faces: vec![[-away[0], 0.0, -away[1]]; many],
        inks: vec![GroundInk::Ballast; many],
        tract: vec![u32::MAX; many],
        wears: Vec::new(),
        tone: Vec::new(),
        corners: (0..tops.len() as u32 - 1).map(|n| n * 2).flat_map(|n| [n, n + 2, n + 3, n, n + 3, n + 1]).collect(),
    }
}
