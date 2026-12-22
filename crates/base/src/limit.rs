//! A limit hides the fault it was put in for (design page 20). Where one is still
//! needed it goes through here, and the game counts how often it decides something.

use std::collections::BTreeMap;
use std::sync::Mutex;

static HITS: Mutex<BTreeMap<&'static str, u64>> = Mutex::new(BTreeMap::new());

/// Holds a number between two bounds, and counts it when a bound was what decided.
pub fn hold(name: &'static str, x: f64, lo: f64, hi: f64) -> f64 {
    if x < lo || x > hi {
        *HITS.lock().unwrap().entry(name).or_default() += 1;
    }
    x.clamp(lo, hi)
}

/// Every limit that has ever decided anything, and how often. The diary of a run
/// ends with this list.
pub fn hits() -> Vec<(&'static str, u64)> {
    HITS.lock().unwrap().iter().map(|(k, v)| (*k, *v)).collect()
}
