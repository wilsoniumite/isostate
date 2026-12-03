//! Which of the simulation's marsh is drawn as marsh (Lexi, 3 December 2026: "make it so marsh
//! doesn't show up in cases it shouldn't (like every beach)").
//!
//! The core marks a node marsh where it is level and within 0.9 m of the water it drains to
//! (`landwater::wet_ground`). By the sea that is every flat node less than 0.9 m above the tide:
//! the strip behind an open beach as much as the head of a sheltered estuary. Saltmarsh grows only
//! where the sea is quiet, in estuaries and tideways, behind spits and in the lee of islands; an
//! open coast's waves make a beach of the same ground. So marsh low by the sea is drawn only as
//! far as the sea beside it is sheltered: as far as the open water seen from that sea (its fetch)
//! is short, the way across the water to the nearest land, every way round. Marsh above that, a
//! fen of a river's floor or by a lake, is drawn wherever the simulation has it.
//!
//! What the simulation knows is not changed: the marsh is still marsh to it, for its meeting
//! places and its fields. Only the drawing leaves it out.

use super::NewLand;
use super::WET_MARSH;

/// Marsh no higher than this above the tide, metres, with the sea within `COAST`, is the sea's.
pub const LOW: f32 = 1.0;
/// How near the sea marsh must lie to be the sea's, in nodes (500 m each).
pub const COAST: i32 = 6;
/// The ways round a spot of sea in which its fetch is measured.
const WAYS: usize = 16;
/// The longest fetch that counts, in nodes: 40 km. Off the map's edge is open ocean.
const FETCH_CAP: f32 = 80.0;
/// A sea's exposure (the mean fetch every way round, over the longest that counts) at which marsh
/// beside it begins to go, and at which none is left. A straight open coast's sea is about a half
/// (half the ways are open ocean); a tideway's is a tenth or less.
pub const EXPOSED_FROM: f32 = 0.16;
pub const EXPOSED: f32 = 0.3;

/// Whether node `n` is the sea's: under the tide and no lake's.
fn sea(l: &NewLand, n: usize) -> bool {
    l.height[n] < 0.0 && l.lake[n] == 0
}

/// How open the sea at node `n` is: its fetch every way round, each up to 40 km, over 40 km,
/// averaged; 0 for water closed in on every side, about a half by a straight open coast.
pub fn exposure(l: &NewLand, n: usize) -> f32 {
    let (x, y) = ((n % l.fw) as f32, (n / l.fw) as f32);
    let mut sum = 0.0;
    for k in 0..WAYS {
        let a = k as f32 / WAYS as f32 * std::f32::consts::TAU;
        let (dx, dy) = (a.cos(), a.sin());
        let mut fetch = FETCH_CAP;
        let mut t = 1.0;
        while t < FETCH_CAP {
            let (u, v) = ((x + dx * t).round(), (y + dy * t).round());
            if u < 0.0 || v < 0.0 || u >= l.fw as f32 || v >= l.fh as f32 {
                break;
            }
            if !sea(l, v as usize * l.fw + u as usize) {
                fetch = t;
                break;
            }
            t += 1.0;
        }
        sum += fetch / FETCH_CAP;
    }
    sum / WAYS as f32
}

/// What marsh is like at each node, as the drawing has it.
#[derive(Clone, Debug, Default)]
pub struct Marsh {
    /// per node: how far it is drawn as marsh, 0 to 1 (0 off the simulation's marsh)
    pub drawn: Vec<f32>,
    /// per node: whether it is the simulation's marsh low by the sea
    pub by_sea: Vec<bool>,
    /// per node: the exposure of the sea beside marsh low by the sea (0 elsewhere)
    pub exposure: Vec<f32>,
}

/// Which marsh is drawn, node by node.
pub fn marsh(l: &NewLand) -> Marsh {
    use rayon::prelude::*;
    let n = l.fw * l.fh;
    let (fw, fh) = (l.fw as i32, l.fh as i32);
    // the sea within reach of each node of marsh low by the sea, nearest first: (node, distance)
    let reach = |m: usize| -> Vec<(usize, f32)> {
        let (x, y) = ((m % l.fw) as i32, (m / l.fw) as i32);
        let mut near = Vec::new();
        for b in -COAST..=COAST {
            for a in -COAST..=COAST {
                let (u, v) = (x + a, y + b);
                let d = ((a * a + b * b) as f32).sqrt();
                if u >= 0 && v >= 0 && u < fw && v < fh && d <= COAST as f32 {
                    let s = v as usize * l.fw + u as usize;
                    if sea(l, s) {
                        near.push((s, d));
                    }
                }
            }
        }
        near
    };
    let low = |m: usize| l.wet[m] == WET_MARSH && l.lake[m] == 0 && l.height[m] <= LOW;
    let seas: Vec<Vec<(usize, f32)>> = (0..n).into_par_iter().map(|m| if low(m) { reach(m) } else { Vec::new() }).collect();
    // the exposure of every sea that some such marsh looks onto, worked out once each
    let mut wanted = vec![false; n];
    for near in &seas {
        let dmin = near.iter().map(|s| s.1).fold(f32::MAX, f32::min);
        for &(s, d) in near {
            if d <= dmin + 2.0 {
                wanted[s] = true;
            }
        }
    }
    let open: Vec<f32> = (0..n).into_par_iter().map(|s| if wanted[s] { exposure(l, s) } else { 0.0 }).collect();
    let mut out = Marsh { drawn: vec![0.0; n], by_sea: vec![false; n], exposure: vec![0.0; n] };
    for m in 0..n {
        if l.wet[m] != WET_MARSH {
            continue;
        }
        let near = &seas[m];
        if near.is_empty() {
            out.drawn[m] = 1.0;
            continue;
        }
        // the sea it faces: the nearest, and what lies little further, the nearer the more
        let dmin = near.iter().map(|s| s.1).fold(f32::MAX, f32::min);
        let (mut sum, mut wsum) = (0.0, 0.0);
        for &(s, d) in near.iter().filter(|s| s.1 <= dmin + 2.0) {
            let w = 1.0 / (1.0 + d * d);
            sum += w * open[s];
            wsum += w;
        }
        let e = sum / wsum;
        out.by_sea[m] = true;
        out.exposure[m] = e;
        out.drawn[m] = 1.0 - smoothstep(EXPOSED_FROM, EXPOSED, e);
    }
    out
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map of the sea along the top and land below, with marsh along its open coast and along a
    /// creek one node wide that runs inland from it.
    fn coast_and_creek() -> String {
        let (w, h) = (48, 32);
        let mut g = vec![vec!['x'; w]; h];
        for row in g.iter_mut().take(12) {
            row.fill('o');
        }
        for y in 12..28 {
            g[y][36] = 'o';
        }
        for x in 4..20 {
            g[12][x] = 'f';
            g[13][x] = 'f';
        }
        for y in 18..26 {
            g[y][35] = 'f';
            g[y][37] = 'f';
        }
        g.iter().map(|r| r.iter().collect::<String>() + "\n").collect()
    }

    #[test]
    fn marsh_by_an_open_coast_is_left_out_and_marsh_by_a_creek_is_drawn() {
        let m = crate::showcase::parse(&coast_and_creek()).unwrap();
        let r = crate::showcase::replay(&m, &crate::showcase::fair::Fair::default());
        let l = r.land.as_deref().expect("the showcase makes new land");
        let mm = marsh(l);
        let node = |x: usize, y: usize| y * l.fw + x;
        eprintln!("the open sea's exposure {:.2}, the creek's {:.2}", exposure(l, node(10, 11)), exposure(l, node(36, 22)));
        // the open sea is about a half open; the creek's sea is closed in but along its length
        assert!(exposure(l, node(10, 11)) > EXPOSED, "{}", exposure(l, node(10, 11)));
        assert!(exposure(l, node(36, 22)) < EXPOSED_FROM, "{}", exposure(l, node(36, 22)));
        for x in 6..18 {
            assert!(mm.by_sea[node(x, 12)] && mm.drawn[node(x, 12)] == 0.0, "the open coast at {x}: {} drawn, the sea's exposure {}", mm.drawn[node(x, 12)], mm.exposure[node(x, 12)]);
        }
        for y in 19..25 {
            for x in [35, 37] {
                assert!(mm.by_sea[node(x, y)] && mm.drawn[node(x, y)] == 1.0, "the creek at {x},{y}: {} drawn, the sea's exposure {}", mm.drawn[node(x, y)], mm.exposure[node(x, y)]);
            }
        }
        // and nothing that is not marsh is drawn as marsh
        assert!((0..l.fw * l.fh).all(|n| l.wet[n] == WET_MARSH || mm.drawn[n] == 0.0));
    }
}
