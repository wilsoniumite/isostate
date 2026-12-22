//! The face of a cut through the land. What lies nearer than the line has been taken away
//! by the shaders; here is the wall of earth that then stands toward the player.

use crate::card::Card;
use crate::digest::Digest;
use crate::eye::View;
use crate::making::lay_plain;
use glam::Vec3;
use scene::{GroundInk, GroundMesh, SliceFace};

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
    const BINS: usize = 48;
    let along = [(face.ends[1][0] - face.ends[0][0]) as f32, -(face.ends[1][1] - face.ends[0][1]) as f32];
    let long = (along[0] * along[0] + along[1] * along[1]).sqrt().max(1.0);
    // The lowest place of the turf: the earth behind must not look over it.
    let mut turf = [f32::MIN; BINS];
    for p in &face.ground.points {
        let t = (p[0] * along[0] + p[2] * along[1]) / (long * long);
        let bin = &mut turf[((t * BINS as f32) as usize).min(BINS - 1)];
        *bin = bin.max(p[1]);
    }
    let top = turf.iter().copied().filter(|t| *t > f32::MIN).fold(f32::MAX, f32::min);
    if top == f32::MAX { return GroundMesh::default(); }
    let away = ahead_of(face, view);
    let at = |t: f32, y: f32| [along[0] * t + away[0] * 0.4, y, along[1] * t + away[1] * 0.4];
    let (top, foot) = (top - 1.0, top - 80_000.0);
    GroundMesh {
        points: vec![at(-3.0, foot), at(4.0, foot), at(4.0, top), at(-3.0, top)],
        faces: vec![[-away[0], 0.0, -away[1]]; 4],
        inks: vec![GroundInk::Ballast; 4],
        tract: vec![u32::MAX; 4],
        tone: Vec::new(),
        corners: vec![0, 1, 2, 0, 2, 3],
    }
}
