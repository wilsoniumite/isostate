//! Which face the letters are cut from.
//!
//! The game wants a friendly, rounded face, and carries one inside it: Fredoka, as the earlier
//! version did. Whatever other face lies in the folder `fonts` beside the program goes before
//! it. Should the card or the system refuse both, the roundest the computer has is used, and
//! in the last resort whatever the system calls its plain face.

use crate::look::Weigh;
use cosmic_text::{FontSystem, Weight, fontdb};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A face, and how it has to be handled to look like the others.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Face {
    /// None: whatever the system takes for a plain face.
    pub name: Option<String>,
    /// Some faces are drawn small in their box.
    pub grows: f32,
    text: u16,
    head: u16,
}

impl Face {
    pub(crate) fn weight(&self, weigh: Weigh) -> Weight {
        Weight(match weigh {
            Weigh::Text => self.text,
            Weigh::Head => self.head,
        })
    }
}

/// From the one that suits best to the one that only does. Name, growth, and the weights
/// of running text and of heads: thin rounded faces want a little more ink on cream.
const FRIENDLY: &[(&str, f32, u16, u16)] = &[
    ("Nunito", 1.02, 500, 600),
    ("Quicksand", 1.03, 500, 600),
    ("Varela Round", 0.98, 400, 400),
    ("M PLUS Rounded 1c", 1.0, 400, 500),
    ("Fredoka", 1.0, 400, 500),
    ("Comfortaa", 0.95, 400, 500),
    ("SF Pro Rounded", 1.0, 400, 500),
    // Soft, open letters; their old figures are turned into even ones by the letters module.
    ("Corbel", 1.05, 400, 400),
    ("Candara", 1.06, 400, 400),
    ("Avenir Next", 1.0, 400, 500),
    ("Ubuntu", 0.98, 400, 500),
    ("Cantarell", 1.0, 400, 500),
    ("Trebuchet MS", 0.98, 400, 400),
    ("Segoe UI", 1.0, 400, 600),
    ("Helvetica Neue", 0.98, 400, 500),
    ("Noto Sans", 0.97, 400, 500),
    ("DejaVu Sans", 0.92, 400, 400),
    ("Liberation Sans", 0.98, 400, 400),
    ("Arial", 0.97, 400, 400),
];

/// The face the game comes with. Its licence (SIL OFL 1.1) lies beside it in `fonts`, and the
/// page of credits names it.
pub(crate) const FREDOKA: &[u8] = include_bytes!("../../../fonts/Fredoka.ttf");

/// The faces that were put beside the program, for whoever wants another than the game's own.
pub(crate) fn own_files() -> Vec<PathBuf> {
    let mut places = Vec::new();
    if let Ok(here) = std::env::current_dir() {
        places.push(here.join("fonts"));
    }
    if let Ok(program) = std::env::current_exe() {
        // Beside the program; in a Mac's bundle; and above `target/debug` while it is built.
        for up in ["fonts", "../fonts", "../Resources/fonts", "../../fonts"] {
            if let Some(folder) = program.parent() {
                places.push(folder.join(up));
            }
        }
    }
    let mut files = Vec::new();
    for place in places {
        let Ok(inside) = std::fs::read_dir(&place) else { continue };
        let mut some: Vec<PathBuf> = inside
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc")))
            .collect();
        some.sort();
        if !some.is_empty() {
            files = some;
            break;
        }
    }
    files
}

pub(crate) fn choose(fonts: &FontSystem, own: &[PathBuf]) -> Face {
    let usual = |name: &str| {
        FRIENDLY.iter().find(|f| f.0.eq_ignore_ascii_case(name)).map_or((1.0, 400, 500), |f| (f.1, f.2, f.3))
    };
    let made = |name: &str| {
        let (grows, text, head) = usual(name);
        Face { name: Some(name.to_string()), grows, text, head }
    };
    let mut there = BTreeSet::new();
    let mut ours: Option<String> = None;
    for face in fonts.db().faces() {
        let Some((name, _)) = face.families.first() else { continue };
        if ours.is_none() {
            if let fontdb::Source::File(path) = &face.source {
                if own.contains(path) {
                    ours = Some(name.clone());
                }
            }
        }
        there.extend(face.families.iter().map(|(n, _)| n.to_lowercase()));
    }
    if let Some(name) = ours {
        return made(&name);
    }
    if own.is_empty() && there.contains("fredoka") {
        return made("Fredoka");
    }
    FRIENDLY
        .iter()
        .find(|f| there.contains(&f.0.to_lowercase()))
        .map_or(Face { name: None, grows: 1.0, text: 400, head: 500 }, |f| made(f.0))
}
