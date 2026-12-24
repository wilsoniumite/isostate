//! What a measuring run writes down of single people. Nothing of it is asked in a game, and nobody who decides reads
//! it: the list stays empty until somebody opens it (`iso-run hungry`).

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};

static OPEN: AtomicBool = AtomicBool::new(false);
static LIST: Mutex<Vec<(&'static str, u32, Vec<f64>)>> = Mutex::new(Vec::new());

pub fn open() { OPEN.store(true, Relaxed); }
/// Of whom (a number that whoever reads it knows) what is written down.
pub fn note(what: &'static str, of: u32, figures: impl FnOnce() -> Vec<f64>) {
    if OPEN.load(Relaxed) { LIST.lock().unwrap_or_else(PoisonError::into_inner).push((what, of, figures())); }
}
/// Everything since this was last asked, in an order that does not hang on the threads.
pub fn take() -> Vec<(&'static str, u32, Vec<f64>)> {
    let mut all = std::mem::take(&mut *LIST.lock().unwrap_or_else(PoisonError::into_inner));
    all.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then_with(|| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal)));
    all
}
