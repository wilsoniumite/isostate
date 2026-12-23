//! The small pictures on the pages: planets that come with the game, what a setting of a planet
//! does, and how a kept planet or game looked when it was left. Each is read on a thread of its
//! own the first time a page shows it, and until it is there its place is an empty slip.

use crate::later::{Come, Later};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;
use ui::{PictureId, Ui};

/// Pictures that the game carries inside itself. The planets were taken with `iso-run look
/// --bare`; the strips are made anew by `tools/strips.sh` when the making of planets changes.
pub(crate) const STRIPS: &[u8] = include_bytes!("../../../assets/strips/strips.png");
/// The settings on the sheet of strips, from its top row to its last.
pub(crate) const STRIP_ROWS: &str = include_str!("../../../assets/strips/rows.txt");
pub(crate) const STEPS: usize = 5;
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
    /// What a planet looks like with a setting at one of five steps from its lowest value to its
    /// highest. All of them stand on one sheet, which is cut up once.
    pub fn strip(&self, knob: &str, step: usize) -> Option<PictureId> {
        STRIP_ROWS.lines().position(|r| r == knob)?;
        self.ask(number("strips"), || {
            let Some(sheet) = draw::small(STRIPS, 0, [4096, 4096]) else { return Vec::new() };
            let rows: Vec<&str> = STRIP_ROWS.lines().filter(|r| !r.is_empty()).collect();
            let (wide, high) = (sheet.wide / STEPS as u32, sheet.high / rows.len().max(1) as u32);
            let mut out = Vec::new();
            for (y, row) in rows.iter().enumerate() {
                for x in 0..STEPS { out.push(sheet.part(of_strip(row, x), [x as u32 * wide, y as u32 * high], [wide, high])); }
            }
            out
        });
        Some(PictureId(of_strip(knob, step.min(STEPS - 1))))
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

fn of_strip(knob: &str, step: usize) -> u32 { number(&format!("strip {knob} {step}")) }
