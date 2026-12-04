//! What the generators built, by kind (Lexi, 4 December 2026: "Run the simulation to 2050 five
//! times and mark the buildings (on the test island) that never show up once").
//!
//! Each generator of a building or a structure notes what it builds as it builds it: the name its
//! registry entry has ("cottage", "works: rolling mill", "church"), and that name with each of the
//! few things that change its look most ("cottage, three storeys", "works: rolling mill,
//! derelict"). Nothing is kept unless asked for, and then in one of two ways:
//!
//! - `counting`: every note, from every thread, counted, for a whole game's scenery (the viewer's
//!   census, which plays games to 2050 and builds each year);
//! - `held`: the notes this thread makes while it builds one thing, for the lab's cells, so that
//!   each cell of a sheet knows the kinds it shows (`sheets::Cell::kinds`).
//!
//! Off, a note costs a load and a look at a thread's own slot.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static COUNTING: AtomicBool = AtomicBool::new(false);
static COUNTS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

thread_local! {
    static HELD: RefCell<Option<BTreeSet<String>>> = const { RefCell::new(None) };
}

/// Whether anything listens: only then are the words made.
fn listening() -> bool {
    COUNTING.load(Ordering::Relaxed) || HELD.with(|h| h.borrow().is_some())
}

/// A thing built: the kind its registry entry names, and the words that narrow it, each noted
/// as the kind followed by the word ("cottage" and "cottage, three storeys").
pub fn note(kind: &str, words: impl FnOnce() -> Vec<String>) {
    if !listening() {
        return;
    }
    let mut keys = vec![kind.to_string()];
    keys.extend(words().into_iter().filter(|w| !w.is_empty()).map(|w| format!("{kind}, {w}")));
    HELD.with(|h| {
        if let Some(held) = h.borrow_mut().as_mut() {
            held.extend(keys.iter().cloned());
        }
    });
    if COUNTING.load(Ordering::Relaxed) {
        let mut counts = COUNTS.lock().unwrap_or_else(|e| e.into_inner());
        for k in keys {
            *counts.entry(k).or_insert(0) += 1;
        }
    }
}

/// Count every note from now on, from every thread, starting from nought.
pub fn start_counting() {
    COUNTS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    COUNTING.store(true, Ordering::Relaxed);
}

/// Stop counting, and what was counted: each kind and how many were built of it.
pub fn stop_counting() -> BTreeMap<String, u64> {
    COUNTING.store(false, Ordering::Relaxed);
    std::mem::take(&mut *COUNTS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// What `build` notes on this thread, as it builds, with what it returns.
pub fn held<T>(build: impl FnOnce() -> T) -> (T, BTreeSet<String>) {
    let before = HELD.with(|h| h.borrow_mut().replace(BTreeSet::new()));
    let out = build();
    let mine = HELD.with(|h| std::mem::replace(&mut *h.borrow_mut(), before)).unwrap_or_default();
    // an outer holder hears it all too
    HELD.with(|h| {
        if let Some(outer) = h.borrow_mut().as_mut() {
            outer.extend(mine.iter().cloned());
        }
    });
    (out, mine)
}

/// How many storeys, in words.
pub fn storeys(n: u8) -> String {
    match n {
        1 => "one storey".into(),
        2 => "two storeys".into(),
        3 => "three storeys".into(),
        4 => "four storeys".into(),
        n => format!("{n} storeys"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_is_heard_only_where_it_is_listened_for() {
        // nobody listening: nothing is kept, and the words are not even made
        note("cottage", || panic!("the words of a note nobody hears"));
        let ((), kinds) = held(|| {
            note("cottage", || vec![storeys(2), String::new()]);
            let ((), inner) = held(|| note("church", || vec!["a big town's".into()]));
            assert_eq!(inner.into_iter().collect::<Vec<_>>(), ["church", "church, a big town's"]);
        });
        assert_eq!(kinds.into_iter().collect::<Vec<_>>(), ["church", "church, a big town's", "cottage", "cottage, two storeys"]);
    }
}
