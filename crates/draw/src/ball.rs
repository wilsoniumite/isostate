//! The planet on the card: the ball in the dark, or the flat map, with its rivers and the
//! frame round the region.

use crate::card::Card;
use crate::eye::View;
use crate::pieces::snorm;
use crate::pipes::{Layouts, Pipes, bound};
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Vec3, vec3};
use rayon::prelude::*;
use scene::ball::{BallEye, LENS, stand};
use scene::{Ball, GroundInk};
use std::sync::Arc;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BallPoint { at: [f32; 3], up: [i8; 4], ink: [u8; 4] }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Thread { a: [f32; 4], b: [f32; 4], ink: [f32; 4] }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GlobeRow { to_window: [[f32; 4]; 4], middle: [f32; 4], sun: [f32; 4], ahead: [f32; 4], right: [f32; 4], up: [f32; 4], dots: [f32; 4] }

/// The flat map, and the same once more beyond each of its ends (`ball.wgsl`).
const COPIES: u32 = 3;

const RIVER: [f32; 3] = [0.36, 0.60, 0.80];
const FRAME: [f32; 3] = [0.93, 0.72, 0.36];

struct OnCard { ball: Arc<Ball>, points: wgpu::Buffer, corners: wgpu::Buffer, many: u32, threads: wgpu::Buffer, rivers: u32, all: u32 }

pub(crate) struct Globe {
    kept: Option<OnCard>,
    row: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Globe {
    pub fn new(card: &Card, layouts: &Layouts) -> Globe {
        let row = card.room("globe", size_of::<GlobeRow>() as u64, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let group = bound(card, "globe", &layouts.ball, &[row.as_entire_binding()]);
        Globe { kept: None, row, group }
    }

    /// The memory of a planet nobody looks at any more is given back.
    pub fn leave(&mut self) { self.kept = None; }

    pub fn follow(&mut self, card: &Card, ball: &Arc<Ball>, eye: &BallEye, dots: [f32; 2], scale: f32) {
        if self.kept.as_ref().is_none_or(|k| !Arc::ptr_eq(&k.ball, ball)) { self.kept = Some(put_down(card, ball)); }
        let s = stand(eye, ball.radius_km as f64);
        let (from, to, up) = (Vec3::from_array(s.eye), Vec3::from_array(s.to), Vec3::from_array(s.up));
        let ahead = (to - from).normalize_or(Vec3::NEG_Y);
        let right = ahead.cross(up).normalize_or(Vec3::X);
        let up = right.cross(ahead);
        let v = View::standing(LENS, DVec3::ZERO, right, up, ahead, from.distance(to).max(0.01), 1.0, dots);
        // The light comes from over the player's left shoulder, whichever way the ball is
        // turned, so the side one looks at is never in the dark.
        let sun = if ball.flat { vec3(-0.50, 0.75, -0.43) } else { -right * 0.52 + up * 0.46 - ahead * 0.78 }.normalize();
        let four = |v: Vec3, w: f32| [v.x, v.y, v.z, w];
        let row = GlobeRow {
            to_window: v.to_window.to_cols_array_2d(),
            middle: four(-from, ball.radius_km),
            sun: four(sun, if ball.flat { 1.0 } else { 0.0 }),
            ahead: four(v.ahead, v.near),
            right: four(v.right * v.half[0], 0.0),
            up: four(v.up * v.half[1], 0.0),
            dots: [dots[0], dots[1], scale.max(0.5), v.dots_a_metre(v.near) * v.near],
        };
        card.queue.write_buffer(&self.row, 0, bytemuck::bytes_of(&row));
    }

    pub fn draw(&self, run: &mut wgpu::RenderPass, pipes: &Pipes) {
        run.set_bind_group(0, &self.group, &[]);
        run.set_pipeline(&pipes.ball_dark);
        run.draw(0..3, 0..1);
        let Some(k) = &self.kept else { return };
        if k.many > 0 {
            run.set_pipeline(&pipes.ball);
            run.set_vertex_buffer(0, k.points.slice(..));
            run.set_index_buffer(k.corners.slice(..), wgpu::IndexFormat::Uint32);
            run.draw_indexed(0..k.many, 0, 0..if k.ball.flat { COPIES } else { 1 });
        }
        if k.all > 0 {
            run.set_pipeline(&pipes.thread);
            run.set_vertex_buffer(0, k.threads.slice(..));
            run.draw(0..6, 0..k.rivers);
            run.draw(0..6, k.rivers..k.all);
        }
    }
}

fn put_down(card: &Card, ball: &Arc<Ball>) -> OnCard {
    let mesh = &ball.mesh;
    let points: Vec<BallPoint> = (0..mesh.points.len())
        .into_par_iter()
        .map(|n| {
            let f = mesh.faces.get(n).copied().unwrap_or([0.0, 1.0, 0.0]);
            let c = ball.colours.get(n).copied().unwrap_or([0.5; 3]);
            let wet = matches!(mesh.inks.get(n), Some(GroundInk::Shallow | GroundInk::Deep | GroundInk::Lake | GroundInk::River));
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            BallPoint { at: mesh.points[n], up: [snorm(f[0]), snorm(f[1]), snorm(f[2]), 0], ink: [byte(c[0]), byte(c[1]), byte(c[2]), if wet { 255 } else { 0 }] }
        })
        .collect();
    let last = points.len() as u32;
    let whole = mesh.corners.len() / 3 * 3;
    let corners = if mesh.corners[..whole].iter().all(|c| *c < last) { &mesh.corners[..whole] } else { &[] };

    // Along the flat map each stands once in every copy of it.
    let round = ball.radius_km * std::f32::consts::TAU;
    let beyond: &[f32] = if ball.flat { &[-round, 0.0, round] } else { &[0.0] };
    let mut threads: Vec<Thread> = Vec::new();
    for (east, (line, wide)) in beyond.iter().flat_map(|e| ball.rivers.iter().map(move |r| (e, r))) {
        // A spring is thinner than a mouth.
        let n = line.len().saturating_sub(1).max(1) as f32;
        for (k, w) in line.windows(2).enumerate() {
            let at = |p: [f32; 3], t: f32| [p[0] + east, p[1], p[2], wide * (0.45 + 0.55 * t)];
            threads.push(Thread { a: at(w[0], k as f32 / n), b: at(w[1], (k + 1) as f32 / n), ink: [RIVER[0], RIVER[1], RIVER[2], 0.7] });
        }
    }
    let rivers = threads.len() as u32;
    for (east, w) in beyond.iter().flat_map(|e| ball.frame.windows(2).map(move |w| (e, w))) {
        let at = |p: [f32; 3]| [p[0] + east, p[1], p[2], 0.0];
        threads.push(Thread { a: at(w[0]), b: at(w[1]), ink: [FRAME[0], FRAME[1], FRAME[2], 1.8] });
    }
    OnCard {
        ball: ball.clone(),
        points: card.buffer("ball", bytemuck::cast_slice(&points), wgpu::BufferUsages::VERTEX),
        corners: card.buffer("faces of the ball", bytemuck::cast_slice(corners), wgpu::BufferUsages::INDEX),
        many: corners.len() as u32,
        rivers,
        all: threads.len() as u32,
        threads: card.buffer("rivers", bytemuck::cast_slice(&threads), wgpu::BufferUsages::VERTEX),
    }
}
