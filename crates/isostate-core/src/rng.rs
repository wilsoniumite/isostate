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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    pcg: Pcg64,
}

impl Rng {
    pub fn from_seed(seed: [u8; 32]) -> Rng {
        Rng { pcg: Pcg64::from_seed(seed) }
    }
}

/// The seven streams' names by their numbers. Stream 5, "rail", and stream 6,
/// "misc" (since 19 December 2026), are drawn from by nothing now and are not
/// made; their numbers stay their own, so that every other stream is the same.
pub const RNG_STREAMS: [&str; 7] = ["world", "names", "firms", "tech", "people", "rail", "misc"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rngs {
    pub world: Rng,
    pub names: Rng,
    pub firms: Rng,
    pub tech: Rng,
    pub people: Rng,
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
/// on (`tasks::Use::idea`, docs/rules/tasks.md): made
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
    let (nonzero, plain) = census(p);
    if plain {
        choice_by_sums(rng, size, p, nonzero, None)
    } else {
        choice_as_numpy(rng, size, p, nonzero)
    }
}

/// How many of `p` are above nothing, and whether every one is a number no
/// less than nothing (so that its running sums never fall).
fn census(p: &[f64]) -> (usize, bool) {
    let nonzero = p.iter().filter(|&&v| v > 0.0).count();
    (nonzero, p.iter().all(|&v| v >= 0.0 && v.is_finite()))
}

/// A population drawn from many times without replacement (entry draws each
/// town's sites once for every method it knows): its shares `p`, how many of
/// them are above nothing, and the first round's cumulative shares, worked
/// out once.
pub struct Drawn {
    pub p: Vec<f64>,
    nonzero: usize,
    plain: bool,
    /// The running sums of `p` and the cumulative shares (`normalised_cdf`).
    sums: Vec<f64>,
    cdf: Vec<f64>,
}

impl Drawn {
    pub fn new(p: Vec<f64>) -> Drawn {
        let (nonzero, plain) = census(&p);
        let cdf = normalised_cdf(&p);
        let mut acc = 0.0;
        let sums = p.iter().map(|&v| {
            acc += v;
            acc
        }).collect();
        Drawn { p, nonzero, plain, sums, cdf }
    }

    /// `choice_without_replacement(rng, size, &self.p)`, the same draws to the
    /// bit, without working out the first round's cumulative shares, or the
    /// running sums before the first site found, again.
    pub fn choose(&self, rng: &mut Rng, size: usize) -> Vec<usize> {
        if self.plain {
            choice_by_sums(rng, size, &self.p, self.nonzero, Some((&self.cdf, &self.sums)))
        } else {
            choice_as_numpy(rng, size, &self.p, self.nonzero)
        }
    }
}

/// numpy's algorithm as it is written: each round the found entries zeroed
/// and the cumulative shares worked out whole.
fn choice_as_numpy(rng: &mut Rng, size: usize, p: &[f64], nonzero: usize) -> Vec<usize> {
    assert!(nonzero >= size, "Fewer non-zero entries in p than size");
    let n = p.len();
    let mut p = p.to_vec();
    let mut found: Vec<usize> = Vec::with_capacity(size);
    while found.len() < size {
        let x = random_n(rng, size - found.len());
        for &f in &found {
            p[f] = 0.0;
        }
        let cdf = normalised_cdf(&p);
        // np.unique(new, return_index=True), then the hits sorted by first position
        let mut first: Vec<(usize, usize)> = Vec::new(); // (index drawn, position of its first draw)
        for (pos, &xi) in x.iter().enumerate() {
            let idx = searchsorted_right(&cdf, xi).min(n - 1);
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

/// `choice_as_numpy` for shares that are all numbers no less than nothing,
/// the same draws to the bit, with less work in the later rounds. The running
/// sums never fall, so the cumulative share of entry k, its running sum over
/// the last, rises with k too, and the first share above a draw can be found
/// by halving without dividing every sum; and a round's running sums are the
/// last round's up to the first entry it zeroed (adding a zero changes
/// nothing), so only those after it are added again, leaving out the entries
/// found. `first` is the first round's cumulative shares and the running sums
/// of `p`, if they are known.
fn choice_by_sums(rng: &mut Rng, size: usize, p: &[f64], nonzero: usize, first: Option<(&[f64], &[f64])>) -> Vec<usize> {
    assert!(nonzero >= size, "Fewer non-zero entries in p than size");
    let n = p.len();
    assert!(n > 0, "choice from an empty population");
    let mut found: Vec<usize> = Vec::with_capacity(size);
    // the running sums of the shares with the found entries zeroed, good up to `sums_to`
    SUMS.with_borrow_mut(|sums| {
        let mut sums_to = 0;
        let mut zeroed = 0; // how many of `found` the sums leave out
        let mut round = 0;
        while found.len() < size {
            round += 1;
            let x = random_n(rng, size - found.len());
            let before = found.len();
            let cdf = match first {
                Some((c, _)) if round == 1 => Some(c),
                _ => None,
            };
            if cdf.is_none() {
                if sums.len() < n {
                    sums.resize(n, 0.0);
                }
                // the running sums of `p` itself hold up to the first site found
                if let (Some((_, s0)), 0) = (first, sums_to) {
                    let upto = found.iter().copied().min().unwrap_or(n);
                    sums[..upto].copy_from_slice(&s0[..upto]);
                    sums_to = upto;
                }
                // from the first entry found since the sums were last added
                let from = found[zeroed..].iter().copied().min().unwrap_or(n).min(sums_to);
                zeroed = found.len();
                let mut out: Vec<usize> = found.iter().copied().filter(|&f| f >= from).collect();
                out.sort_unstable();
                let mut acc = if from == 0 { 0.0 } else { sums[from - 1] };
                let mut next = out.iter().copied().peekable();
                for k in from..n {
                    if next.peek() == Some(&k) {
                        while next.peek() == Some(&k) {
                            next.next();
                        }
                        acc += 0.0;
                    } else {
                        acc += p[k];
                    }
                    sums[k] = acc;
                }
                sums_to = n;
            }
            let last = sums.get(n - 1).copied().unwrap_or(f64::NAN);
            for &xi in &x {
                let idx = match cdf {
                    Some(c) => searchsorted_right(c, xi),
                    None => {
                        // searchsorted_right on `sums[k] / last`, as `normalised_cdf` divides them
                        let (mut lo, mut hi) = (0, n);
                        while lo < hi {
                            let mid = lo + (hi - lo) / 2;
                            if sums[mid] / last <= xi {
                                lo = mid + 1;
                            } else {
                                hi = mid;
                            }
                        }
                        lo
                    }
                }
                .min(n - 1);
                // np.unique: the round's distinct hits in the order first drawn
                if !found[before..].contains(&idx) {
                    found.push(idx);
                }
            }
        }
    });
    found
}

thread_local! {
    /// `choice_by_sums`'s running sums, kept between calls.
    static SUMS: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pcg64's Debug hides the state. Compare the generators themselves,
    /// including the weather stream kept beside the named streams.
    #[test]
    fn one_extra_draw_changes_the_stream() {
        let mut a = make_rngs(7);
        let mut b = a.clone();
        assert_eq!(a, b);
        let first = random(&mut a.firms);
        assert_ne!(a.firms, b.firms);
        assert_ne!(a, b);
        assert_eq!(first, random(&mut b.firms));
        assert_eq!(a, b);
        random(&mut a.harvest);
        assert_ne!(a, b);
    }

    /// The quicker draw is numpy's to the bit: the same entries in the same
    /// order, and the stream left in the same state, for shares flat and
    /// steep, with zeros among them, drawing few or nearly all, with the first
    /// round's cumulative shares given or not.
    #[test]
    fn the_draw_by_running_sums_is_numpys() {
        let mut make = make_rngs(11).people;
        for case in 0..3000 {
            let n = 1 + integers(&mut make, 300);
            let steep = random(&mut make) * 6.0;
            let p: Vec<f64> = (0..n)
                .map(|k| if case % 3 == 0 && k % 7 == 3 { 0.0 } else { isostate_globe::m::exp(-steep * random(&mut make)) * if k % 11 == 0 { 50.0 } else { 1.0 } + 1e-12 })
                .collect();
            let total: f64 = p.iter().sum();
            let p: Vec<f64> = p.iter().map(|&v| v / total).collect();
            let nonzero = p.iter().filter(|&&v| v > 0.0).count();
            let size = 1 + integers(&mut make, nonzero.min(40));
            let mut a = make_rngs(case as u64).firms;
            let mut b = a.clone();
            let mut c = a.clone();
            let want = choice_as_numpy(&mut a, size, &p, nonzero);
            assert_eq!(choice_without_replacement(&mut b, size, &p), want, "case {case}");
            assert_eq!(Drawn::new(p.clone()).choose(&mut c, size), want, "case {case}, the first round's sums given");
            assert!(a == b, "case {case}, the draw left the stream elsewhere");
            assert!(a == c, "case {case}, the draw with the first round's sums given left the stream elsewhere");
        }
    }
}

/// A stream is kept in a saved game by its state, the generator's two 128-bit
/// numbers, as `rand_pcg` writes them (state_file.rs).
impl crate::state_file::Keep for Rng {
    fn put(&self, w: &mut crate::state_file::Writer) {
        let text = serde_json::to_string(&self.pcg).expect("a stream's state");
        crate::state_file::Keep::put(&text, w);
    }
    fn get(r: &mut crate::state_file::Reader) -> Result<Self, String> {
        let text: String = crate::state_file::Keep::get(r)?;
        Ok(Rng { pcg: serde_json::from_str(&text).map_err(|e| format!("a random stream: {e}"))? })
    }
}
