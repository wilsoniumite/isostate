//! A ladder of generations: the form a machine's ceiling takes when it rises
//! as its later generations become known, and the one sum that reads it
//! (docs/designs/ladders.md, "What a ceiling is, and how each was read";
//! docs/rules/machines.md, "The land's rungs").
//!
//! A *rung* is one generation. It carries an idea of the content, a ceiling
//! and the source the ceiling was read from. A town's ceiling moves from one
//! rung's ceiling to the next as the town comes to know the rung's idea:
//!
//! ```text
//! ceiling(t) = 1 + Σ over the rungs r: (ceiling_r − ceiling_(r−1)) × know(t, r),   ceiling_0 = 1
//! ```
//!
//! A rung with no idea is known everywhere from the first month (the land
//! machines' first ceiling, 4, is one). A rung whose idea the content does
//! not have (yet: a later stage of the tree brings it) is known nowhere.
//!
//! The land machines' ladder (`[land_machines]` in data/content.toml, read
//! under `machines.rungs`) is the form's first user. Step 4's stage 3 reads
//! the same form and the same sum for the machines for tasks.

use serde::{Deserialize, Serialize};

/// One rung, resolved against a content.
#[derive(Clone, Debug, PartialEq)]
pub struct Rung {
    /// How a town comes to know it.
    pub known: Known,
    /// The idea's name as the content writes it ("" for a rung with none).
    pub idea: String,
    /// The ceiling once the rung is known in full.
    pub ceiling: f64,
    /// Where the ceiling was read: a work and its page, or the page of the
    /// rules that gives them.
    pub source: String,
}

/// How a rung is known in a town.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Known {
    /// Everywhere, from the first month: a rung with no idea.
    Always,
    /// As the town knows this idea (an index into `tech_name` and a column
    /// of `State::know`).
    Idea(usize),
    /// Nowhere: its idea is not in the content.
    Never,
}

/// A rung as the content writes it.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RawRung {
    /// The idea that carries it; left out for a rung known from the start.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub idea: String,
    pub ceiling: f64,
    pub source: String,
}

/// The rungs as written, resolved against the content's ideas
/// (`tech_name`). Refused where a ceiling is below 1 or below the rung
/// before it: a later generation never does less than an earlier one, so
/// that a town's ceiling never falls while its know rises.
pub fn resolve(raw: &[RawRung], tech_name: &[String], what: &str) -> Result<Vec<Rung>, String> {
    let mut out = Vec::with_capacity(raw.len());
    let mut below = 1.0;
    for r in raw {
        if !(r.ceiling >= below) {
            return Err(format!("content: {what}: the rung {:?} has a ceiling of {}, below the {} under it", r.idea, r.ceiling, below));
        }
        below = r.ceiling;
        let known = if r.idea.is_empty() {
            Known::Always
        } else {
            tech_name.iter().position(|n| n == &r.idea).map_or(Known::Never, Known::Idea)
        };
        out.push(Rung { known, idea: r.idea.clone(), ceiling: r.ceiling, source: r.source.clone() });
    }
    Ok(out)
}

/// The ceiling a town has on a ladder, given its know of each idea (a
/// column of `State::know`): `1 + Σ (ceiling_r − ceiling_(r−1)) × know(r)`.
/// 1 on a ladder with no rungs.
pub fn ceiling(rungs: &[Rung], know: impl Fn(usize) -> f64) -> f64 {
    let (mut c, mut below) = (1.0, 1.0);
    for r in rungs {
        let k = match r.known {
            Known::Always => 1.0,
            Known::Idea(i) => know(i).clamp(0.0, 1.0),
            Known::Never => 0.0,
        };
        c += (r.ceiling - below) * k;
        below = r.ceiling;
    }
    c
}

/// The know past which a town counts an idea as known: 0.02, the know at
/// which a works may first take a method (`firms::review`, `families`).
pub const USE: f64 = 0.02;

/// The rungs a town knows on a ladder: those with no idea, and those whose
/// idea it knows past [`USE`] (0.02), the know at which an idea counts
/// as found and a works may first take a method.
pub fn known(rungs: &[Rung], know: impl Fn(usize) -> f64) -> usize {
    rungs.iter().filter(|r| rung_know(r, &know) > USE).count()
}

/// A town's know of one rung: 1 for a rung with no idea, nothing for one whose
/// idea the content lacks.
pub fn rung_know(r: &Rung, know: &impl Fn(usize) -> f64) -> f64 {
    match r.known {
        Known::Always => 1.0,
        Known::Idea(i) => know(i).clamp(0.0, 1.0),
        Known::Never => 0.0,
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep_variants!(Known { Always, Idea(i), Never });
