//! Random streams and the handful of numpy `Generator` methods the simulation uses.
//!
//! A run draws from independent PCG64 streams, one for each part of the
//! simulation. Each stream is a `rand_pcg::Pcg64` whose 256-bit seed is derived
//! from (seed, stream index) by SplitMix64; the sampling algorithms below follow
//! numpy's.

use rand::{RngExt, SeedableRng};
use rand_pcg::Pcg64;

/// One random stream: a PCG64 generator. (Until 3 December 2026 it could also
/// replay a recorded list of draws, for the tests that held the port's draws;
/// they went with the port.)
#[derive(Clone, Debug)]
pub struct Rng {
    pcg: Pcg64,
}

impl Rng {
    pub fn from_seed(seed: [u8; 32]) -> Rng {
        Rng { pcg: Pcg64::from_seed(seed) }
    }
}

/// Python: `RNG_STREAMS = ["world", "names", "firms", "tech", "people", "rail", "misc"]`.
pub const RNG_STREAMS: [&str; 7] = ["world", "names", "firms", "tech", "people", "rail", "misc"];

#[derive(Clone, Debug)]
pub struct Rngs {
    pub world: Rng,
    pub names: Rng,
    pub firms: Rng,
    pub tech: Rng,
    pub people: Rng,
    pub rail: Rng,
    pub misc: Rng,
    /// The weather (`harvest`, stream 7).
    pub harvest: Rng,
}

fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One independent stream per name, like `SeedSequence(seed).spawn(7)`.
pub fn make_rngs(seed: u64) -> Rngs {
    let stream = |k: u64| -> Rng {
        let mut x = seed ^ k.wrapping_add(1).wrapping_mul(0xD1B5_4A32_D192_ED03);
        let mut bytes = [0u8; 32];
        for chunk in bytes.chunks_exact_mut(8) {
            chunk.copy_from_slice(&splitmix64(&mut x).to_le_bytes());
        }
        Rng::from_seed(bytes)
    };
    Rngs {
        world: stream(0),
        names: stream(1),
        firms: stream(2),
        tech: stream(3),
        people: stream(4),
        rail: stream(5),
        misc: stream(6),
        harvest: stream(7),
    }
}

/// Stream 8, for `peopling`: made from the seed and its own
/// number exactly as the seven above are, so it disturbs none of them.
pub fn people_stream(seed: u64) -> Rng {
    let mut x = seed ^ 9u64.wrapping_mul(0xD1B5_4A32_D192_ED03);
    let mut bytes = [0u8; 32];
    for chunk in bytes.chunks_exact_mut(8) {
        chunk.copy_from_slice(&splitmix64(&mut x).to_le_bytes());
    }
    Rng::from_seed(bytes)
}

/// Stream 9, for `canals`: made as the others are, so it
/// disturbs none of them.
pub fn canal_stream(seed: u64) -> Rng {
    let mut x = seed ^ 10u64.wrapping_mul(0xD1B5_4A32_D192_ED03);
    let mut bytes = [0u8; 32];
    for chunk in bytes.chunks_exact_mut(8) {
        chunk.copy_from_slice(&splitmix64(&mut x).to_le_bytes());
    }
    Rng::from_seed(bytes)
}

/// Stream 11, for `landform`: the island made by water draws
/// every number it needs from here, made from the seed and its own number as the
/// others are, so the port's world stream is never touched.
pub fn land_stream(seed: u64) -> Rng {
    let mut x = seed ^ 12u64.wrapping_mul(0xD1B5_4A32_D192_ED03);
    let mut bytes = [0u8; 32];
    for chunk in bytes.chunks_exact_mut(8) {
        chunk.copy_from_slice(&splitmix64(&mut x).to_le_bytes());
    }
    Rng::from_seed(bytes)
}

/// The draws of one year's search for one idea that a machine for tasks waits
/// on (`tasks::Use::idea`, docs/rules/tending.md): made
/// afresh from the seed, the idea's name and the year, so that they keep no
/// state to save and take nothing from the tree's own stream, whose draws for
/// every other idea stand as they were.
pub fn idea_stream(seed: u64, idea: &str, year: i64) -> Rng {
    let mut x = seed ^ 13u64.wrapping_mul(0xD1B5_4A32_D192_ED03);
    for b in idea.bytes().chain(year.to_le_bytes()) {
        x = splitmix64(&mut x) ^ b as u64;
    }
    let mut bytes = [0u8; 32];
    for chunk in bytes.chunks_exact_mut(8) {
        chunk.copy_from_slice(&splitmix64(&mut x).to_le_bytes());
    }
    Rng::from_seed(bytes)
}

/// `rng.random()`: uniform on [0, 1) with 53 random bits, as numpy.
pub fn random(rng: &mut Rng) -> f64 {
    rng.pcg.random::<f64>()
}

/// `rng.random(n)`.
pub fn random_n(rng: &mut Rng, n: usize) -> Vec<f64> {
    (0..n).map(|_| random(rng)).collect()
}

/// `rng.uniform(lo, hi)`: numpy computes `lo + (hi - lo) * random()`.
pub fn uniform(rng: &mut Rng, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * random(rng)
}

/// `rng.integers(0, n)`: uniform on 0..n.
pub fn integers(rng: &mut Rng, n: usize) -> usize {
    assert!(n > 0, "integers(0, 0)");
    rng.pcg.random_range(0..n)
}

/// `rng.choice(seq)` for a sequence of length n: numpy draws `integers(0, n)`.
pub fn choice_index(rng: &mut Rng, n: usize) -> usize {
    integers(rng, n)
}

/// `cdf.searchsorted(x, side="right")`: the first index whose value is > x.
fn searchsorted_right(cdf: &[f64], x: f64) -> usize {
    cdf.partition_point(|&v| v <= x)
}

/// Cumulative sum normalised by its last value, as numpy's `choice` builds it.
fn normalised_cdf(p: &[f64]) -> Vec<f64> {
    let mut cdf = Vec::with_capacity(p.len());
    let mut acc = 0.0;
    for &v in p {
        acc += v;
        cdf.push(acc);
    }
    let last = *cdf.last().expect("choice from an empty population");
    for v in cdf.iter_mut() {
        *v /= last;
    }
    cdf
}

/// `rng.choice(len(p), p=p)`: one draw with replacement.
pub fn choice_p(rng: &mut Rng, p: &[f64]) -> usize {
    let cdf = normalised_cdf(p);
    let x = random(rng);
    searchsorted_right(&cdf, x).min(p.len() - 1)
}

/// `rng.choice(len(p), size, replace=False, p=p)`, numpy's algorithm: draw `size`
/// points against the cdf, keep the distinct hits in the order first drawn, zero
/// the found entries and repeat for the rest.
pub fn choice_without_replacement(rng: &mut Rng, size: usize, p: &[f64]) -> Vec<usize> {
    let nonzero = p.iter().filter(|&&v| v > 0.0).count();
    choice_without_replacement_from(rng, size, p, nonzero, None)
}

/// A population drawn from many times without replacement (entry draws each
/// town's sites once for every method it knows): its shares `p`, how many of
/// them are above nothing, and the first round's cumulative shares, worked
/// out once.
pub struct Drawn {
    pub p: Vec<f64>,
    nonzero: usize,
    cdf: Vec<f64>,
}

impl Drawn {
    pub fn new(p: Vec<f64>) -> Drawn {
        let nonzero = p.iter().filter(|&&v| v > 0.0).count();
        let cdf = normalised_cdf(&p);
        Drawn { p, nonzero, cdf }
    }

    /// `choice_without_replacement(rng, size, &self.p)`, the same draws to the
    /// bit, without working out the first round's cumulative shares again.
    pub fn choose(&self, rng: &mut Rng, size: usize) -> Vec<usize> {
        choice_without_replacement_from(rng, size, &self.p, self.nonzero, Some(&self.cdf))
    }
}

/// `choice_without_replacement`, told how many entries of `p` are above
/// nothing and, if it is known, the first round's cdf (`normalised_cdf(p)`).
fn choice_without_replacement_from(rng: &mut Rng, size: usize, p: &[f64], nonzero: usize, cdf0: Option<&[f64]>) -> Vec<usize> {
    assert!(nonzero >= size, "Fewer non-zero entries in p than size");
    let n = p.len();
    // the shares with the found entries zeroed, copied once a round needs them
    let mut zeroed: Option<Vec<f64>> = None;
    let mut found: Vec<usize> = Vec::with_capacity(size);
    while found.len() < size {
        let x = random_n(rng, size - found.len());
        // nothing is zeroed in the first round, so its cdf is `cdf0`'s where that is given
        let fresh;
        let cdf: &[f64] = match cdf0 {
            Some(c) if found.is_empty() => c,
            _ => {
                let q = zeroed.get_or_insert_with(|| p.to_vec());
                for &f in &found {
                    q[f] = 0.0;
                }
                fresh = normalised_cdf(q);
                &fresh
            }
        };
        // np.unique(new, return_index=True), then the hits sorted by first position
        let mut first: Vec<(usize, usize)> = Vec::new(); // (index drawn, position of its first draw)
        for (pos, &xi) in x.iter().enumerate() {
            let idx = searchsorted_right(cdf, xi).min(n - 1);
            if !first.iter().any(|&(i, _)| i == idx) {
                first.push((idx, pos));
            }
        }
        // `first` is already in order of first position
        for (idx, _) in first {
            found.push(idx);
        }
    }
    found
}
