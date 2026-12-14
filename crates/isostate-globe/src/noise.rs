//! Random streams and smooth noise on the ball.
//!
//! Every draw comes from a stream made from the seed and the stream's own
//! number (SplitMix64 into a PCG64, as the core makes its streams), so that a
//! stage added later takes nothing from the streams before it. Noise is read in
//! three dimensions at a point of the sphere scaled to kilometres, so that its
//! features keep their size whatever the planet's radius.

use rand::{RngExt, SeedableRng};
use rand_pcg::Pcg64;

use crate::m;
use crate::grid::{V3, unit};

fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One random stream.
pub struct Stream(Pcg64);

/// The globe's streams, by number: 1 the plates, 2 the continents, 3 the
/// motions of each era, 4 the hotspots, 5 the seeds of the noise, 6 the
/// splits, 7 the eras' warmth, 8 the seed of the rock's noise; the wear's
/// are 9 (its noise), 10 (the columns read smoothly) and 11 (the water's
/// wander, stage 4c).
pub fn stream(seed: u64, k: u64) -> Stream {
    let mut x = seed ^ (k + 0x61).wrapping_mul(0xD1B5_4A32_D192_ED03);
    let mut bytes = [0u8; 32];
    for chunk in bytes.chunks_exact_mut(8) {
        chunk.copy_from_slice(&splitmix64(&mut x).to_le_bytes());
    }
    Stream(Pcg64::from_seed(bytes))
}

impl Stream {
    /// Uniform on [0, 1).
    pub fn random(&mut self) -> f64 {
        self.0.random::<f64>()
    }
    pub fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.random()
    }
    pub fn below(&mut self, n: usize) -> usize {
        self.0.random_range(0..n)
    }
    pub fn seed(&mut self) -> u64 {
        self.0.random::<u64>()
    }
    /// A point drawn evenly over the sphere.
    pub fn on_sphere(&mut self) -> V3 {
        let z = self.uniform(-1.0, 1.0);
        let phi = self.uniform(0.0, std::f64::consts::TAU);
        let r = (1.0 - z * z).max(0.0).sqrt();
        unit([r * m::cos(phi), r * m::sin(phi), z])
    }
}

fn hash3(ix: i64, iy: i64, iz: i64, seed: u64) -> f64 {
    let mut x = seed ^ (ix as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= (iy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= (iz as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    (splitmix64(&mut x) >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Value noise in three dimensions, in [0, 1], with features about 1 apart.
pub fn value3(p: V3, seed: u64) -> f64 {
    let (fx, fy, fz) = (p[0].floor(), p[1].floor(), p[2].floor());
    let (ix, iy, iz) = (fx as i64, fy as i64, fz as i64);
    let (tx, ty, tz) = (smooth(p[0] - fx), smooth(p[1] - fy), smooth(p[2] - fz));
    let mut v = 0.0;
    for dz in 0..2 {
        for dy in 0..2 {
            for dx in 0..2 {
                let w = (if dx == 1 { tx } else { 1.0 - tx }) * (if dy == 1 { ty } else { 1.0 - ty }) * (if dz == 1 { tz } else { 1.0 - tz });
                v += w * hash3(ix + dx, iy + dy, iz + dz, seed);
            }
        }
    }
    v
}

/// Fractal noise in [-1, 1] at a point of the unit sphere: `octaves` layers,
/// the first with features about `km` across on a planet of `radius_km`, each
/// next one half the size and `pers` times as strong.
pub fn fbm(p: V3, radius_km: f64, km: f64, seed: u64, octaves: u32, pers: f64) -> f64 {
    let s = radius_km / km;
    let mut q = [p[0] * s, p[1] * s, p[2] * s];
    let (mut amp, mut sum, mut norm) = (1.0, 0.0, 0.0);
    for o in 0..octaves {
        sum += amp * (2.0 * value3(q, seed.wrapping_add(o as u64 * 0x51ED_2701)) - 1.0);
        norm += amp;
        amp *= pers;
        q = [q[0] * 2.03 + 17.1, q[1] * 2.03 - 5.3, q[2] * 2.03 + 9.7];
    }
    sum / norm
}

/// A point of the sphere pushed sideways by noise, `amp` radians at most:
/// what makes the plates' and the continents' edges ragged.
pub fn warp(p: V3, radius_km: f64, km: f64, seed: u64, amp: f64) -> V3 {
    let d = [
        fbm(p, radius_km, km, seed, 4, 0.5),
        fbm(p, radius_km, km, seed ^ 0xA5A5, 4, 0.5),
        fbm(p, radius_km, km, seed ^ 0x5A5A_0000, 4, 0.5),
    ];
    unit([p[0] + amp * d[0], p[1] + amp * d[1], p[2] + amp * d[2]])
}
