//! A tunnel's cover (docs/designs/matter-cover.md): the rock's heat and weight under a depth of cover, the
//! cooling and the lining they ask for, how the hours rise in a hot heading, how long a tunnel takes to build,
//! and how its spoil leaves the heading. The figures are data/cover.toml's, each with its source or marked as
//! an estimate; the forms are physics, each stated beside its function.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// One figure of data/cover.toml: its value and unit, and either its source and what it says or why it is
/// estimated.
#[derive(Clone, Debug, Deserialize)]
pub struct Figure {
    pub value: f64,
    pub unit: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub says: String,
    #[serde(default)]
    pub estimated: String,
}

/// How the spoil leaves the heading for one way of digging: the good its haul takes.
#[derive(Clone, Debug, Deserialize)]
pub struct Haul {
    pub way: String,
    pub mover: String,
    pub source: String,
    pub says: String,
}

/// A deep tunnel of history, set beside the card: a ruler, never a rate.
#[derive(Clone, Debug, Deserialize)]
pub struct Ruler {
    pub name: String,
    pub source: String,
    pub rock: String,
    pub cover_m: f64,
    pub length_km: f64,
    pub year: i32,
    pub years: f64,
    pub says: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub id: String,
    pub author: String,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct File {
    pub source: Vec<Source>,
    pub figure: BTreeMap<String, Figure>,
    pub haul: Vec<Haul>,
    pub ruler: Vec<Ruler>,
}

pub fn file() -> &'static File {
    static F: OnceLock<File> = OnceLock::new();
    F.get_or_init(|| toml::from_str(include_str!("../data/cover.toml")).expect("data/cover.toml"))
}

/// A figure's value by its name.
pub fn fig(name: &str) -> f64 {
    file().figure.get(name).unwrap_or_else(|| panic!("data/cover.toml has no figure {name}")).value
}

/// The good the spoil's haul takes for a way of digging, by the way's name as the tunnels write it (its words
/// before any comma: "blasted, drilled by hand" is blasted).
pub fn mover(how: &str) -> &'static str {
    let way = how.split(',').next().unwrap_or(how);
    file().haul.iter().find(|h| h.way == way).map(|h| h.mover.as_str()).unwrap_or_else(|| panic!("data/cover.toml has no haul for {way}"))
}
