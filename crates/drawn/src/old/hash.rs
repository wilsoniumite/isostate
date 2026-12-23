//! The hash every fixed choice hangs on: a slot's place, its thresholds and
//! its variety all come from it, so the same island always looks the same.
//! The ground shader (the viewer's terrain.wesl) repeats it on the GPU; change
//! one side and you must change the other.

/// A number from 0 to 1 fixed by two whole numbers and a seed.
pub fn hash2(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ (s as u32).wrapping_mul(1_442_695_041);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    h as f32 / 4_294_967_295.0
}

/// The two fixed numbers a slot carries for variety, each from 0 to 1. A
/// generator reads its choices off them (which wash, how wide, whether there
/// is a chimney), so the same slot always gives the same building. In the
/// game they are the slot's own hashes; in the lab and in tests `Seed::of(n)`
/// makes a pair from a whole number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seed {
    pub u: f32,
    pub v: f32,
}

impl Seed {
    pub fn new(u: f32, v: f32) -> Seed {
        Seed { u, v }
    }

    /// A further number from 0 to 1 that follows from the pair: the `n`th
    /// of as many as a thing needs, each unlike the others, for the choices
    /// it must not make all alike (a house with a rear wing need not be the
    /// one with a dormer).
    pub fn pick(&self, n: i32) -> f32 {
        hash2((self.u * 65_521.0) as i32, (self.v * 65_521.0) as i32, 1_000 + n)
    }

    /// The pair for the `n`th of anything.
    pub fn of(n: u32) -> Seed {
        Seed { u: hash2(n as i32, 1, 77), v: hash2(n as i32, 2, 77) }
    }
}
