//! The net a ball is drawn on: which points of the planet's own net, and how they are joined.

use super::state::State;
use planet::{Net, Way};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Points that a card of some years ago turns smoothly.
const CARD_POINTS: usize = 600_000;
/// Fewer drawn points than this many of the net to each would let two of them fall on one.
const THINNED: usize = 5;
/// Beyond this latitude the flat map stretches so much that a point pulled to one of the
/// net's would leave its place in the row.
const PULLED_TO: f64 = 66.0;

pub(super) struct Spread {
    /// The point of the planet's net that each drawn point stands on.
    pub near: Vec<u32>,
    /// Degrees north and east, for the flat map only.
    pub at: Vec<[f32; 2]>,
    /// Three for each triangle, turning left as seen from outside.
    pub corners: Vec<u32>,
}

/// The last few nets. They are the same for every layer and month of one planet, and
/// finding them again would make the turning of a month stutter.
static KEPT: Mutex<Vec<(u64, Arc<Spread>)>> = Mutex::new(Vec::new());
const KEPT_MOST: usize = 4;

pub(super) fn spread(net: &Net, flat: bool) -> Arc<Spread> {
    let key = name_of(net) ^ if flat { 0x5a5a_0000 } else { 0 };
    if let Ok(list) = KEPT.lock() {
        if let Some(found) = list.iter().find(|k| k.0 == key) { return found.1.clone(); }
    }
    let new = Arc::new(if flat {
        sheet(net)
    } else if net.len() <= CARD_POINTS {
        itself(net)
    } else {
        fewer(net)
    });
    if let Ok(mut list) = KEPT.lock() {
        if list.len() >= KEPT_MOST { list.remove(0); }
        list.push((key, new.clone()));
    }
    new
}

/// Two nets with the same number of points and a dozen of them in the same places are one.
fn name_of(net: &Net) -> u64 {
    let n = net.len();
    let mut h = 0x9e37_79b9_7f4a_7c15u64 ^ n as u64;
    for i in 0..12 {
        for x in net.points[(n - 1) * i / 11].0 { h = (h ^ x.to_bits() as u64).wrapping_mul(0xff51_afd7_ed55_8ccd).rotate_left(29); }
    }
    h
}

/// The net as it is. The neighbours of a point turn left round it, so two that follow each
/// other make a triangle with it; each triangle is taken by the first of its points.
fn itself(net: &Net) -> Spread {
    let corners = (0..net.len())
        .into_par_iter()
        .flat_map_iter(|p| {
            let around = net.around(p);
            let n = around.len();
            (0..n).filter_map(move |i| {
                let (q, r) = (around[i], around[(i + 1) % n]);
                (n > 2 && p < q as usize && p < r as usize).then_some([p as u32, q, r])
            })
        })
        .flatten_iter()
        .collect();
    Spread { near: (0..net.len() as u32).collect(), at: Vec::new(), corners }
}

/// The twenty faces of an icosahedron, each cut into so many small ones, and every corner
/// moved to the nearest point of the planet's own net.
fn fewer(net: &Net) -> Spread {
    let most = CARD_POINTS.min(net.len() / THINNED).max(200);
    let f = (((most - 2) as f64 / 10.0).sqrt() as usize).max(2);
    let (corners12, faces) = icosahedron();

    let mut edges: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for [a, b, c] in &faces {
        for (u, v) in [(*a, *b), (*b, *c), (*c, *a)] {
            let n = edges.len();
            edges.entry((u.min(v), u.max(v))).or_insert(n);
        }
    }
    let on_edge = |u: usize, v: usize, t: usize| {
        let base = 12 + edges[&(u.min(v), u.max(v))] * (f - 1);
        if u < v { base + t - 1 } else { base + f - t - 1 }
    };
    let inner_from = 12 + edges.len() * (f - 1);
    let inner_each = (f - 1) * (f - 2) / 2;
    // The weights of the three corners of a face are f-i-j, i and j.
    let number = |face: usize, i: usize, j: usize| {
        let [a, b, c] = faces[face];
        let k = f - i - j;
        if k == f { return a; }
        if i == f { return b; }
        if j == f { return c; }
        if j == 0 { return on_edge(a, b, i); }
        if i == 0 { return on_edge(a, c, j); }
        if k == 0 { return on_edge(b, c, j); }
        inner_from + face * inner_each + (i - 1) * (f - 1) - (i - 1) * i / 2 + (j - 1)
    };

    let mut ways = vec![[0f64; 3]; inner_from + faces.len() * inner_each];
    let mut corners = Vec::with_capacity(faces.len() * f * f * 3);
    for (n, face) in faces.iter().enumerate() {
        let [a, b, c] = face.map(|v| corners12[v]);
        for i in 0..=f {
            for j in 0..=f - i {
                let k = f - i - j;
                ways[number(n, i, j)] = std::array::from_fn(|x| a[x] * k as f64 + b[x] * i as f64 + c[x] * j as f64);
                if k == 0 { continue; }
                corners.extend([number(n, i, j) as u32, number(n, i + 1, j) as u32, number(n, i, j + 1) as u32]);
                if k > 1 { corners.extend([number(n, i + 1, j) as u32, number(n, i + 1, j + 1) as u32, number(n, i, j + 1) as u32]); }
            }
        }
    }
    let near = ways
        .par_iter()
        .map(|w| {
            let long = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt().max(1e-12);
            net.nearest(Way(w.map(|x| (x / long) as f32))) as u32
        })
        .collect();
    Spread { near, at: Vec::new(), corners }
}

/// Twelve corners and twenty faces that turn left as seen from outside.
fn icosahedron() -> ([[f64; 3]; 12], Vec<[usize; 3]>) {
    let g = (1.0 + 5f64.sqrt()) / 2.0;
    let raw = [
        [-1.0, g, 0.0], [1.0, g, 0.0], [-1.0, -g, 0.0], [1.0, -g, 0.0], [0.0, -1.0, g], [0.0, 1.0, g],
        [0.0, -1.0, -g], [0.0, 1.0, -g], [g, 0.0, -1.0], [g, 0.0, 1.0], [-g, 0.0, -1.0], [-g, 0.0, 1.0],
    ];
    let long = (1.0 + g * g).sqrt();
    let corners = raw.map(|c| c.map(|x| x / long));
    // Any three corners that lie two apart from each other make a face.
    let apart = |a: usize, b: usize| (0..3).map(|k| (raw[a][k] - raw[b][k]).powi(2)).sum::<f64>().sqrt();
    let beside = |a: usize, b: usize| (apart(a, b) - 2.0).abs() < 1e-6;
    let mut faces = Vec::with_capacity(20);
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                if !(beside(a, b) && beside(b, c) && beside(a, c)) { continue; }
                let (p, q, r) = (corners[a], corners[b], corners[c]);
                let (u, v): ([f64; 3], [f64; 3]) = (std::array::from_fn(|k| q[k] - p[k]), std::array::from_fn(|k| r[k] - p[k]));
                let out = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                let left = out[0] * p[0] + out[1] * p[1] + out[2] * p[2] > 0.0;
                faces.push(if left { [a, b, c] } else { [a, c, b] });
            }
        }
    }
    (corners, faces)
}

/// Rows from pole to pole, each point pulled to the net's own where the map does not
/// stretch too much for it, so that a coast is a coast and not a stair.
fn sheet(net: &Net) -> Spread {
    let most = CARD_POINTS.min(net.len()).max(2_000);
    let tall = ((most as f64 / 2.0).sqrt() as usize).max(24);
    let wide = tall * 2;
    let each = 180.0 / tall as f64;
    let made: Vec<(u32, [f32; 2])> = (0..(tall + 1) * (wide + 1))
        .into_par_iter()
        .map(|n| {
            let (j, i) = (n / (wide + 1), n % (wide + 1));
            let (lat, lon) = (90.0 - each * j as f64, -180.0 + each * i as f64);
            let p = net.nearest(planet::LatLon { lat, lon }.way());
            let mut at = [lat as f32, lon as f32];
            if lat.abs() < PULLED_TO && i > 0 && i < wide {
                let there = net.points[p].lat_lon();
                let off = [there.lat - lat, there.lon - lon];
                if off.iter().all(|o| o.abs() < each * 0.45) { at = [there.lat as f32, there.lon as f32]; }
            }
            (p as u32, at)
        })
        .collect();
    let mut corners = Vec::with_capacity(tall * wide * 6);
    for j in 0..tall {
        for i in 0..wide {
            let a = (j * (wide + 1) + i) as u32;
            let (b, c, d) = (a + 1, a + wide as u32 + 1, a + wide as u32 + 2);
            // North is up, so the row below lies to the south.
            corners.extend([a, c, b, b, c, d]);
        }
    }
    Spread { near: made.iter().map(|m| m.0).collect(), at: made.iter().map(|m| m.1).collect(), corners }
}

/// Where a point of the globe goes when it stands so many kilometres above the sea: the
/// planet's axis, which its makers call z, is the drawing's y.
pub(super) fn on_globe(way: [f32; 3], radius_km: f64, up_km: f32) -> [f32; 3] {
    let r = radius_km as f32 + up_km;
    [way[0] * r, way[2] * r, -way[1] * r]
}

pub(super) fn on_sheet(lat: f32, lon: f32, radius_km: f64, up_km: f32) -> [f32; 3] {
    let r = radius_km as f32;
    [lon.to_radians() * r, up_km, -lat.to_radians() * r]
}

/// The points in their places and the way each of them faces.
pub(super) fn raise(state: &State, net: &Spread, heights: f32, flat: bool) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    let points: Vec<[f32; 3]> = net
        .near
        .par_iter()
        .enumerate()
        .map(|(i, p)| {
            let up_km = state.surface_m(*p as usize) / 1000.0 * heights;
            if flat { on_sheet(net.at[i][0], net.at[i][1], state.radius_km, up_km) } else { on_globe(state.net.points[*p as usize].0, state.radius_km, up_km) }
        })
        .collect();
    let mut faces = vec![glam::Vec3::ZERO; points.len()];
    for t in net.corners.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| glam::Vec3::from_array(points[i as usize]));
        // As long as the triangle is large, so that a sliver does not decide.
        let out = (b - a).cross(c - a);
        for i in t { faces[*i as usize] += out; }
    }
    let faces = faces
        .iter()
        .zip(&points)
        .map(|(f, at)| {
            let n = f.normalize_or_zero();
            if n != glam::Vec3::ZERO { return n.to_array(); }
            // Two points that fell on one leave a triangle without a side to it.
            if flat { [0.0, 1.0, 0.0] } else { glam::Vec3::from_array(*at).normalize_or_zero().to_array() }
        })
        .collect();
    (points, faces)
}
