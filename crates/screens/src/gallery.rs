//! The pictures on the pages that were taken and not drawn: planets that come with the game, and how
//! a kept planet or game looked when it was left. Each is read on a thread of its own the first time a page shows it, and until it is there its place is an empty slip.

use crate::later::{Come, Later};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;
use ui::{PictureId, Ui};

/// No place on a page is larger, in the dots of a fine screen.
const MOST: [u32; 2] = [480, 400];

type Read = Vec<draw::Picture>;

#[derive(Default)]
pub(crate) struct Gallery {
    asked: RefCell<BTreeSet<u32>>,
    coming: RefCell<Vec<Later<Read>>>,
}

fn number(name: &str) -> u32 { base::key_of(name).0 as u32 }

impl Gallery {
    /// One that the game carries.
    pub fn carried(&self, name: &str, png: &'static [u8]) -> PictureId {
        let id = number(name);
        self.ask(id, move || draw::small(png, id, MOST).into_iter().collect());
        PictureId(id)
    }
    /// One that lies on the disc. `of` tells one state of the file from a later one.
    pub fn file(&self, path: &Path, of: u64) -> PictureId {
        let id = number(&format!("{} {of}", path.display()));
        let path = path.to_path_buf();
        self.ask(id, move || std::fs::read(&path).ok().and_then(|png| draw::small(&png, id, MOST)).into_iter().collect());
        PictureId(id)
    }
    fn ask(&self, id: u32, read: impl FnOnce() -> Read + Send + 'static) {
        if self.asked.borrow_mut().insert(id) { self.coming.borrow_mut().push(Later::start(read)); }
    }
    /// Hands over what has been read. True if there is something new to see.
    pub fn take_in(&self, ui: &mut Ui) -> bool {
        let mut new = false;
        self.coming.borrow_mut().retain(|later| match later.come() {
            Come::NotYet => true,
            Come::Here(all) => { for p in all { ui.keep_picture(p); new = true; } false }
            Come::Never => false,
        });
        new
    }
    pub fn waits(&self) -> bool { !self.coming.borrow().is_empty() }
}
