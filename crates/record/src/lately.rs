//! What was asked lately, so that it need not be unpacked again.
//!
//! Screens ask the same questions for every picture, and a map asks for the same good in
//! one month after another while the timeline is pulled. All copies of a record share this,
//! also the copies of its other histories. That is safe because a page is known by a name
//! made from what is in it, and never by its day.

use crate::{Figure, Item};
use base::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// Tiles, lines and samples of pages that are kept at most. A tile takes sixteen thousand
/// bytes, a line of three hundred years six thousand.
pub(crate) const TILES: usize = 1200;
pub(crate) const LINES: usize = 800;
pub(crate) const SAMPLES: usize = 6000;
pub(crate) const PAPERS: usize = 12;

#[derive(Clone, Default)]
pub(crate) struct Lately(Arc<Mutex<Desk>>);

/// The figures of a tile, by page, column and tile.
type TileName = (u64, u32, u32);
/// A stretch of news: the days, how much had happened, and the last page.
type PaperName = (Day, Day, usize, u64);

#[derive(Default)]
pub(crate) struct Desk {
    pub tiles: Shelf<TileName, Arc<Vec<f32>>>,
    /// The figure in each page, by the names of the pages, sorted.
    pub lines: Shelf<Figure, Arc<Vec<(u64, f32)>>>,
    /// By page and what was asked for everywhere on it.
    pub samples: Shelf<(u64, Figure), Arc<Sample>>,
    pub papers: Shelf<PaperName, Arc<Vec<Item>>>,
}

/// Figures of one page picked evenly from the smallest to the largest, and how many they
/// stand for.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sample { pub sorted: Vec<f32>, pub many: usize }

impl Lately {
    /// Held only while something is taken or put, never while anything is worked out.
    pub fn desk(&self) -> MutexGuard<'_, Desk> { self.0.lock().unwrap_or_else(|broken| broken.into_inner()) }
}

/// A shelf that throws away what nobody has asked for longest.
pub(crate) struct Shelf<K, V> { clock: u64, at: BTreeMap<K, (u64, V)> }

impl<K, V> Default for Shelf<K, V> {
    fn default() -> Self { Self { clock: 0, at: BTreeMap::new() } }
}

impl<K: Ord + Copy, V: Clone> Shelf<K, V> {
    pub fn get(&mut self, key: K) -> Option<V> {
        self.clock += 1;
        let found = self.at.get_mut(&key)?;
        found.0 = self.clock;
        Some(found.1.clone())
    }
    pub fn put(&mut self, key: K, value: V, most: usize) {
        self.clock += 1;
        self.at.insert(key, (self.clock, value));
        if self.at.len() <= most { return; }
        // A third goes at once, so that this happens seldom.
        let mut asked: Vec<u64> = self.at.values().map(|v| v.0).collect();
        asked.sort_unstable();
        let old = asked[asked.len() / 3];
        self.at.retain(|_, v| v.0 > old);
    }
}
