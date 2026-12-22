//! The facts that the game carries inside itself: every file under `facts/`, put here by
//! `build.rs` when the program is made.

/// Name and text, sorted by name.
static FACTS: &[(&str, &str)] = &include!(concat!(env!("OUT_DIR"), "/facts.rs"));

pub(crate) fn texts() -> Vec<(String, String)> {
    FACTS.iter().map(|(name, text)| (name.to_string(), text.to_string())).collect()
}
