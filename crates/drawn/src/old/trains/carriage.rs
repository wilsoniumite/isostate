//! The passenger carriage, from the viewer's `stock.rs` ("give the passenger one some nice vintage
//! colour and look, like burgundy", Lexi): burgundy lined in gold, a row of windows, a raised
//! clerestory along the roof and an open platform at each end. It points along +x, its middle at
//! the origin and the rail's top at y = 0, half its length `HALF`.

use glam::Vec3;

use crate::old::colour::{shade, Rgba};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;

pub const HALF: f32 = 0.021;

/// A round prism with its axis across the track (along z): a wheel, `r` round and `thick` thick.
fn wheel(b: &mut MeshBuf, at: Vec3, r: f32, thick: f32, seg: usize, col: Rgba) {
    let ring = |i: usize, z: f32| {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU;
        at + Vec3::new(a.cos() * r, a.sin() * r, z)
    };
    let (z0, z1) = (-thick * 0.5, thick * 0.5);
    for i in 0..seg {
        b.quad(ring(i, z0), ring(i + 1, z0), ring(i + 1, z1), ring(i, z1), shade(col, 0.8));
        b.tri(at + Vec3::new(0.0, 0.0, z1), ring(i, z1), ring(i + 1, z1), col);
        b.tri(at + Vec3::new(0.0, 0.0, z0), ring(i + 1, z0), ring(i, z0), col);
    }
}

/// A flat panel on a vehicle's side, a hair proud of it and facing out: `z` is the side (its sign
/// says which), the panel from `x0` to `x1` and `y0` to `y1`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn panel(b: &mut MeshBuf, z: f32, x0: f32, x1: f32, y0: f32, y1: f32, col: Rgba) {
    let n = z.signum();
    let p = |x: f32, y: f32| Vec3::new(x, y, z + n * 0.0001);
    if n > 0.0 {
        b.quad(p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1), col);
    } else {
        b.quad(p(x1, y0), p(x0, y0), p(x0, y1), p(x1, y1), col);
    }
}

/// A bogie or a truck: its frame and four wheels, two axles `apart` either side of `x`.
pub(crate) fn truck(b: &mut MeshBuf, x: f32, apart: f32, r: f32, half_gauge: f32, near: bool, pal: &Palette) {
    let dark = *pal.vehicles.engine_black;
    b.block(Vec3::new(x, r * 0.7, 0.0), apart * 2.0 + r * 1.6, half_gauge * 2.0 - 0.001, r * 0.8, 0.0, dark, Some(dark), 0.0);
    for dx in [-apart, apart] {
        for z in [half_gauge, -half_gauge] {
            wheel(b, Vec3::new(x + dx, r, z), r, 0.0016, if near { 8 } else { 5 }, shade(dark, 1.25));
        }
    }
}

pub fn carriage(b: &mut MeshBuf, near: bool, pal: &Palette) {
    let v = &pal.vehicles;
    let (black, body, gold, roof, glass) = (*v.engine_black, *v.carriage, *v.carriage_lining, *v.carriage_roof, *v.window);
    truck(b, 0.0145, 0.0035, 0.0034, 0.0066, near, pal);
    truck(b, -0.0145, 0.0035, 0.0034, 0.0066, near, pal);
    b.block(Vec3::new(0.0, 0.0064, 0.0), 0.042, 0.0165, 0.0016, 0.0, black, Some(black), 0.0);
    // the body, in burgundy
    b.block(Vec3::new(0.0, 0.008, 0.0), 0.036, 0.0182, 0.0128, 0.0, body, None, 0.0);
    // a row of windows down each side between two gold lines
    for z in [0.0091f32, -0.0091] {
        for (y0, y1) in [(0.0121, 0.0128), (0.0185, 0.0191)] {
            panel(b, z, -0.0178, 0.0178, y0, y1, gold);
        }
        for i in 0..9 {
            let x = -0.0152 + i as f32 * 0.0038;
            panel(b, z, x - 0.0012, x + 0.0012, 0.0134, 0.0179, glass);
        }
    }
    // the roof, and the raised clerestory along it with its little lights
    b.block(Vec3::new(0.0, 0.0208, 0.0), 0.0375, 0.0196, 0.0014, 0.0, roof, Some(shade(roof, 1.1)), 0.0);
    b.block(Vec3::new(0.0, 0.0222, 0.0), 0.029, 0.0092, 0.0026, 0.0, shade(body, 0.85), None, 0.0);
    for z in [0.0046f32, -0.0046] {
        panel(b, z, -0.0135, 0.0135, 0.0228, 0.0241, shade(glass, 1.3));
    }
    b.block(Vec3::new(0.0, 0.0248, 0.0), 0.0305, 0.0112, 0.0009, 0.0, roof, Some(shade(roof, 1.15)), 0.0);
    // an open platform at each end, with its rails
    for s in [1.0f32, -1.0] {
        b.block(Vec3::new(s * 0.0195, 0.0075, 0.0), 0.003, 0.016, 0.001, 0.0, black, Some(shade(black, 1.2)), 0.0);
        for z in [0.0068, -0.0068] {
            b.beam(Vec3::new(s * 0.0205, 0.0085, z), Vec3::new(s * 0.0205, 0.0138, z), 0.0007, gold);
        }
        b.beam(Vec3::new(s * 0.0205, 0.0138, 0.0068), Vec3::new(s * 0.0205, 0.0138, -0.0068), 0.0007, gold);
    }
}
