//! What the screens remember from one evening to the next beside the settings: starred
//! goods, sets of map views, and which version somebody has read about.

use base::keep;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Kept {
    /// By their keys, because their numbers can change with the facts.
    pub stars: BTreeSet<String>,
    pub sets: Vec<views::Set>,
    /// How many of the items of "What's new" have been read.
    pub read: usize,
}

fn file(folder: &Path) -> PathBuf { folder.join("screens.keep") }

impl Kept {
    /// Whatever cannot be read is begun afresh: none of it is worth a question.
    pub fn fetch(folder: &Path) -> Kept {
        std::fs::read(file(folder)).ok().and_then(|bytes| keep::from_bytes(&bytes).ok()).unwrap_or_default()
    }
    pub fn keep(&self, folder: &Path) {
        // A disc that is full is told of by the game, which has more to lose.
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(file(folder), keep::to_bytes(self));
    }
}
