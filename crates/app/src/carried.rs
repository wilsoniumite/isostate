//! The words the game carries inside itself, put here by `build.rs`, and the folder in
//! which recorded sounds would lie.

use std::path::PathBuf;
use ui::Words;

/// Language, file, text; sorted.
static WORDS: &[(&str, &str, &str)] = &include!(concat!(env!("OUT_DIR"), "/words.rs"));

/// Every phrase is written in this one first.
const FIRST: &str = "en";

pub fn languages() -> Vec<&'static str> {
    let mut all: Vec<&str> = WORDS.iter().map(|w| w.0).collect();
    all.dedup();
    all
}

/// The words of a language. What nobody has put into it yet stands there in English.
pub fn words(language: &str) -> Result<Words, String> {
    let of = |l: &str| -> Vec<(String, String)> { WORDS.iter().filter(|w| w.0 == l).map(|w| (format!("{}/{}", w.0, w.1), w.2.to_string())).collect() };
    let mut texts = of(FIRST);
    // The later of two phrases with one key is the one that counts.
    if language != FIRST { texts.extend(of(language)); }
    Words::load(&texts, language)
}

/// Where recorded sounds would lie: beside the program, or in the project while it is being
/// worked on. There are none, and the folder need not be there: every sound is put together
/// by rules when it is first wanted, and one that is recorded later takes its place.
pub fn sounds() -> PathBuf {
    let program = std::env::current_exe().ok();
    let beside = program.as_ref().and_then(|p| p.parent()).map(|f| f.join("sounds"));
    let in_project = program.iter().flat_map(|p| p.ancestors()).map(|f| f.join("assets").join("sounds"));
    beside.iter().cloned().chain(in_project).find(|f| f.is_dir()).or(beside).unwrap_or_else(|| PathBuf::from("sounds"))
}
