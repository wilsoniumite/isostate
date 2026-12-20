//! Kinds of process (docs/designs/matter-era.md at v0.6.0): every row the three stages write has exactly one kind,
//! read from `data/kinds.toml`. A kind holds rows by their class, refined where one class holds different
//! work (mine rows by their deposit's method, dressing rows by their method, material rows by what they
//! make, one class name used by nature's rules and the templates for different work by the layer that
//! wrote it, and a single row worked unlike the rest of its class by its name). Each kind names its nearest kind or land sector of the game's `data/tasks.toml`, and is
//! flagged `schedule` (machines will take its hours through the copied tasks rule) or `keyed` (its rows
//! already come in hand and machine variants). The task margin is keyed to these kinds, not to the names
//! of rows.
//!
//! The reader passes over fields it does not know, at the file's head and in each kind, so that the
//! tending piece can write its rates beside these fields and read them with a reader of its own.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::menu::{Kind, Menu};
use crate::principles::Principles;
use crate::Data;

/// Whether machines take a kind's hours through the tasks rule, or its rows already come in hand and
/// machine variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Flag {
    Schedule,
    Keyed,
}

/// One kind of process.
#[derive(Clone, Debug, Deserialize)]
pub struct ProcessKind {
    pub name: String,
    /// the row classes it holds (a template's rows have the template's name for their class)
    #[serde(default)]
    pub classes: Vec<String>,
    /// refines mine rows by their deposit's method, dressing rows by their method (see `method_of`)
    #[serde(default)]
    pub methods: Vec<String>,
    /// refines material rows by what they make: a material's key (ending in `*`, a prefix) or its family
    #[serde(default)]
    pub makes: Vec<String>,
    /// refines a class that both layers write: "rules" (nature's rules) or "templates" (the templates and
    /// the inventions); empty for either
    #[serde(default)]
    pub layer: String,
    /// refines its classes to the rows of these exact names, where one row of a class is worked unlike the
    /// rest (the bloomery among the ironworks, the colliers' heaps beside the coke oven); a kind that names a
    /// row wins over every kind that holds it by class
    #[serde(default)]
    pub rows: Vec<String>,
    /// its nearest kind or land sector of the game's `data/tasks.toml`
    pub neighbour: String,
    pub flag: Flag,
    #[serde(default)]
    pub note: String,
    /// the share of its hours that only a person may do, from 0 to 1: the tending piece's to fill
    #[serde(default)]
    pub presence: Option<f64>,
    /// a split by class name for a class that cannot be read from a row: the tending piece's to fill
    #[serde(default)]
    pub fallback: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    kind: Vec<ProcessKind>,
}

/// The kinds, as `data/kinds.toml` gives them, in its order.
pub fn all() -> &'static [ProcessKind] {
    static KINDS: OnceLock<Vec<ProcessKind>> = OnceLock::new();
    KINDS.get_or_init(|| parse(include_str!("../data/kinds.toml")))
}

/// Kinds from a file's text.
pub fn parse(text: &str) -> Vec<ProcessKind> {
    let f: File = toml::from_str(text).expect("kinds.toml");
    f.kind
}

/// A kind's index by its name.
pub fn by_name(name: &str) -> Option<usize> {
    all().iter().position(|k| k.name == name)
}

/// A row's method, where its class is refined by one: a mine row's deposit method (`data/deposits.toml`),
/// a dressing row's method (the head of its name, before " of "). None for every other row.
pub fn method_of(m: &Menu, d: &Data, r: usize) -> Option<String> {
    let row = &m.rows[r];
    match row.class {
        "mine" => match m.goods[row.main].kind {
            Kind::Ore(i) => d.ores.get(i).map(|o| d.deposits[o.deposit].method.clone()),
            _ => None,
        },
        "concentrate" => row.name.split(" of ").next().map(|s| s.to_string()),
        _ => None,
    }
}

/// What a row of the templates makes, where it makes a material: (the material's key, its family).
pub fn makes_of<'p>(pr: &'p Principles, r: usize) -> Option<(&'p str, &'p str)> {
    let mi = pr.info.get(&r)?.mat?;
    let mt = &pr.mats[mi];
    Some((&mt.key, &mt.family))
}

fn class_ok(k: &ProcessKind, m: &Menu, d: &Data, pr: &Principles, r: usize) -> bool {
    let row = &m.rows[r];
    if !k.classes.iter().any(|c| c == row.class) {
        return false;
    }
    if !k.rows.is_empty() && !k.rows.iter().any(|n| *n == row.name) {
        return false;
    }
    if !k.methods.is_empty() {
        if let Some(mm) = method_of(m, d, r) {
            if !k.methods.contains(&mm) {
                return false;
            }
        }
    }
    match k.layer.as_str() {
        "rules" if pr.info.contains_key(&r) => false,
        "templates" if !pr.info.contains_key(&r) => false,
        _ => true,
    }
}

/// Does a `makes` entry name this key (exactly, or as a prefix ending in `*`)?
fn names_key(e: &str, key: &str) -> bool {
    match e.strip_suffix('*') {
        Some(p) => key.starts_with(p),
        None => e == key,
    }
}

/// Every kind a row fits. A kind that names the row (`rows`) fits it before any other. A kind with `makes`
/// fits a material row by key before any fits it by family: where some kind names the row's material by
/// key, only those count. A correct file gives one.
pub fn candidates(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Vec<usize> {
    let ks = all();
    let base: Vec<usize> = (0..ks.len()).filter(|&i| class_ok(&ks[i], m, d, pr, r)).collect();
    let named: Vec<usize> = base.iter().copied().filter(|&i| !ks[i].rows.is_empty()).collect();
    if !named.is_empty() {
        return named;
    }
    let Some((key, fam)) = makes_of(pr, r) else {
        return base;
    };
    let refined: Vec<usize> = base.iter().copied().filter(|&i| !ks[i].makes.is_empty()).collect();
    if refined.is_empty() {
        return base;
    }
    let by_key: Vec<usize> = refined.iter().copied().filter(|&i| ks[i].makes.iter().any(|e| names_key(e, key))).collect();
    if !by_key.is_empty() {
        return by_key;
    }
    refined.into_iter().filter(|&i| ks[i].makes.iter().any(|e| e == fam)).collect()
}

/// A row's kind (an index into `all()`), or None where it fits none or more than one.
pub fn kind_of(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Option<usize> {
    let c = candidates(m, d, pr, r);
    if c.len() == 1 { Some(c[0]) } else { None }
}

/// Every row's kind, a side table beside `m.rows`.
pub fn of_menu(m: &Menu, d: &Data, pr: &Principles) -> Vec<Option<usize>> {
    (0..m.rows.len()).map(|r| kind_of(m, d, pr, r)).collect()
}
