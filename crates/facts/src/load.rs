//! Reading the files, and finding every fault in them at once.
//!
//! Only what cannot be read is a fault and stops the loading: a bracket that is missing, a
//! field that is not there, a key that stands twice. An entry that names something nobody
//! has written, or that makes no sense, is no fault: `standing.rs` takes it out, or the
//! piece of it that is lost, and `matter` puts that into its report (`TREATIES.md`, 22).
//!
//! At the end stand a few small questions about names that several parts ask.

use crate::catalogue::{Catalogue, Find, Recipe, Ware};
use crate::raw::{self, Bill, File};
use base::{GoodId, Id, IdeaId, Mark, Table, WareId};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use toml::Value;

/// Something in the facts that cannot be read: which file, which entry, and what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    pub file: String,
    pub entry: String,
    pub what: String,
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}: {}", self.file, self.entry, self.what)
    }
}

/// Reads every `.toml` under a folder, in the order of their names, into one. Gives back
/// all troubles found and not only the first.
pub fn load(folder: &Path) -> Result<File, Vec<Trouble>> {
    let mut names = Vec::new();
    let mut troubles = Vec::new();
    gather(folder, "", &mut names, &mut troubles);
    // By the whole path, as the game's own copy is sorted, so that both read alike.
    names.sort();
    let mut texts = Vec::with_capacity(names.len());
    for name in names {
        match std::fs::read_to_string(folder.join(&name)) {
            Ok(text) => texts.push((name, text)),
            Err(e) => troubles.push(unread(&name, &e)),
        }
    }
    match load_from(&texts) {
        Ok(file) if troubles.is_empty() => Ok(file),
        Ok(_) => Err(troubles),
        Err(more) => {
            troubles.extend(more);
            Err(troubles)
        }
    }
}

fn gather(folder: &Path, under: &str, names: &mut Vec<String>, troubles: &mut Vec<Trouble>) {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) => {
            troubles.push(unread(if under.is_empty() { "." } else { under }, &e));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                troubles.push(unread(under, &e));
                continue;
            }
        };
        let own = entry.file_name().to_string_lossy().into_owned();
        let name = if under.is_empty() { own } else { format!("{under}/{own}") };
        let path = entry.path();
        if path.is_dir() {
            gather(&path, &name, names, troubles);
        } else if name.ends_with(".toml") {
            names.push(name);
        }
    }
}

fn unread(name: &str, error: &std::io::Error) -> Trouble {
    Trouble { file: name.to_string(), entry: "the file".to_string(), what: format!("cannot be read: {error}") }
}

/// The same from texts already in hand (the game carries its facts inside itself).
pub fn load_from(texts: &[(String, String)]) -> Result<File, Vec<Trouble>> {
    let mut reading = Reading::default();
    for (name, text) in texts {
        reading.read(name, text);
    }
    let Reading { all, troubles, .. } = reading;
    if troubles.is_empty() { Ok(all) } else { Err(troubles) }
}

// ---------------------------------------------------------------- reading

#[derive(Default)]
struct Reading {
    all: File,
    /// Which file each entry stands in, by its kind and its key.
    places: BTreeMap<&'static str, BTreeMap<String, String>>,
    troubles: Vec<Trouble>,
}

/// One kind of entry: the name of its list in [`File`], and the key of one of them.
pub(crate) trait Entry: DeserializeOwned {
    const KIND: &'static str;
    fn key(&self) -> &str;
}

macro_rules! kinds {
    ($($list:ident $shape:ident),* $(,)?) => {
        const KINDS: &[&str] = &[$(stringify!($list)),*];
        $(impl Entry for raw::$shape {
            const KIND: &'static str = stringify!($list);
            fn key(&self) -> &str { &self.key }
        })*
        impl Reading {
            /// Puts all entries of one kind into their list.
            fn take(&mut self, file: &str, kind: &str, value: Value) {
                $(if kind == stringify!($list) {
                    let found = self.entries::<raw::$shape>(file, value);
                    self.all.$list.extend(found);
                    return;
                })*
                self.trouble(file, kind, format!("there is no such kind of entry; there are {}", KINDS.join(", ")));
            }
        }
    };
}

kinds! {
    element Element, mineral Mineral, ore Ore, rock Rock, stuff Stuff, material Material, process Process,
    good Good, recipe Recipe, ask PropertyRecipe, build Build, helper Helper, trade Trade,
    want Want, sickness Sickness, idea Idea, law Law, way WayKind, crop Crop, herd Herd, plant Plant, animal Animal,
    rot Rot, food Food, vessel Vessel, bench Bench, keeping Keeping,
}

impl Reading {
    fn trouble(&mut self, file: &str, entry: &str, what: String) {
        self.troubles.push(Trouble { file: file.to_string(), entry: entry.to_string(), what });
    }

    fn read(&mut self, file: &str, text: &str) {
        let (_, faults) = toml::de::DeTable::parse_recoverable(text);
        if !faults.is_empty() {
            for fault in &faults {
                let at = fault.span().map_or(0, |span| span.start);
                let line = 1 + text.as_bytes()[..at.min(text.len())].iter().filter(|b| **b == b'\n').count();
                self.trouble(file, &format!("line {line}"), fault.message().to_string());
            }
            return;
        }
        let table = match toml::from_str::<toml::Table>(text) {
            Ok(table) => table,
            Err(e) => {
                self.trouble(file, "the file", e.message().to_string());
                return;
            }
        };
        for (kind, value) in table {
            self.take(file, &kind, value);
        }
    }

    fn entries<T: Entry>(&mut self, file: &str, value: Value) -> Vec<T> {
        let kind = T::KIND;
        let Value::Array(list) = value else {
            self.trouble(file, kind, format!("is written [[{kind}]], with two brackets"));
            return Vec::new();
        };
        let mut read = Vec::with_capacity(list.len());
        for (n, item) in list.into_iter().enumerate() {
            let key = item.get("key").and_then(Value::as_str).unwrap_or("").to_string();
            let entry = if key.is_empty() { format!("{kind} number {}", n + 1) } else { format!("{kind} {key}") };
            if key.is_empty() {
                self.trouble(file, &entry, "has no key".to_string());
            } else {
                let before = self.places.entry(kind).or_default().insert(key.clone(), file.to_string());
                if let Some(other) = before {
                    self.trouble(file, &entry, format!("stands twice; the other is in {other}"));
                }
            }
            let mut stray = Vec::new();
            stray_marks(&item, "", &mut stray);
            for fault in stray { self.trouble(file, &entry, fault); }
            let mut odd = Vec::new();
            odd_numbers(&item, "", &mut odd);
            for place in odd {
                self.trouble(file, &entry, format!("{place} is not a number that anything can be reckoned with"));
            }
            match item.clone().try_into::<T>() {
                Ok(one) => {
                    debug_assert_eq!(one.key(), key);
                    read.push(one);
                }
                Err(e) => {
                    let faults = wrong_fields::<T>(&item);
                    if faults.is_empty() {
                        self.trouble(file, &entry, e.message().to_string());
                    }
                    for fault in faults {
                        self.trouble(file, &entry, fault);
                    }
                }
            }
        }
        read
    }
}

/// Every field of an entry has a value of its own if it is left out, so each can be tried
/// alone. That finds all the wrong ones and not only the first.
fn wrong_fields<T: Entry>(item: &Value) -> Vec<String> {
    let Some(table) = item.as_table() else {
        return Vec::new();
    };
    let mut faults = Vec::new();
    for (field, value) in table {
        let mut alone = toml::Table::new();
        alone.insert(field.clone(), value.clone());
        if let Err(e) = Value::Table(alone).try_into::<T>() {
            faults.push(format!("{field}: {}", e.message()));
        }
    }
    faults
}

fn odd_numbers(value: &Value, at: &str, found: &mut Vec<String>) {
    match value {
        Value::Float(x) if !x.is_finite() => found.push(at.to_string()),
        Value::Array(list) => list.iter().for_each(|v| odd_numbers(v, at, found)),
        Value::Table(table) => {
            for (key, v) in table {
                let inner = if at.is_empty() { key.clone() } else { format!("{at}.{key}") };
                odd_numbers(v, &inner, found);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- names

/// The good that forests give, by the cubic metre. [`raw::Plant::timber_m3_ha`] is so
/// much of it.
pub const TIMBER: &str = "timber";

/// The good that is the hand tools of all trades: `kit_g_h` of a trade is so much of it.
pub const KIT: &str = "tools";

/// Air and water, which a recipe may name among what it takes, in tonnes, so that its
/// weights come out. Nobody sells either by the tonne.
pub fn is_free(key: &str) -> bool {
    key == "air" || key == "water"
}

/// What a recipe is there to make: what stands before the dot in its key, or the only
/// thing it makes. None when neither tells.
pub fn main_product<'a>(key: &'a str, makes: &'a Bill) -> Option<&'a str> {
    let first = key.split('.').next().unwrap_or(key);
    if makes.contains_key(first) {
        return Some(first);
    }
    if makes.len() == 1 { makes.keys().next().map(String::as_str) } else { None }
}

/// The name of a recipe as it was written in the files. `matter` writes one recipe for
/// each material that serves (`steam_engine.beam+copper`) and one for each depth and
/// richness at which an ore may lie (`hematite.shaft@150-400m@0.2-0.6`). The words for the
/// player are kept by the written name.
pub fn plain_name(name: &str) -> &str {
    name.split(['+', '@']).next().unwrap_or(name)
}

/// The same but for what a way can do without: `pvc.ethylene+without_stainless_steel` and `pvc.ethylene`
/// are one way of making, by somebody who has the thing to buy and by somebody who has not. What a family makes at home and what a master has made so by hired hands are two.
pub fn kind_name(name: &str) -> String {
    let mut parts = name.split('+');
    let mut out = parts.next().unwrap_or(name).to_string();
    for p in parts.filter(|p| !p.starts_with("without_")) {
        out.push('+');
        out.push_str(p);
    }
    out
}

/// The same with what was chosen on the way still in it, and only the place left out. Two
/// recipes with one such name are one way of digging, at two depths.
pub fn way_name(name: &str) -> &str {
    name.split('@').next().unwrap_or(name)
}

/// Where a way of digging belongs: from and to how deep, how rich, and whether only to what lies loose.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lies {
    pub from_m: f64,
    pub to_m: f64,
    /// Share of clean ore in the rock.
    pub from_grade: f64,
    pub to_grade: f64,
    /// Written for gravel: a sluice and a dredge win nothing out of rock, however lean it is.
    pub loose: bool,
}

impl Lies {
    /// As it stands in a recipe's name, to tell it from its sisters.
    pub fn written(&self) -> String {
        format!("@{}-{}m@{}-{}", self.from_m, self.to_m, self.from_grade, self.to_grade)
    }
    pub fn holds(&self, origin: crate::Origin, depth_m: f64, grade: f64) -> bool {
        (origin.is_loose() || !self.loose) && depth_m >= self.from_m && depth_m < self.to_m && grade > self.from_grade && grade <= self.to_grade
    }
}

/// For a recipe that digs, the depth and richness it was reckoned for. Of all recipes
/// that differ in nothing else, exactly one suits any lode ([`suits`]). None for a recipe
/// that is no digging.
pub fn lies(recipe: &Recipe) -> Option<Lies> {
    recipe.lies
}

/// Is this the recipe for ore that was formed like this, lies so deep and is so rich? True for whatever does
/// not dig.
pub fn suits(recipe: &Recipe, origin: crate::Origin, depth_m: f64, grade: f64) -> bool {
    lies(recipe).is_none_or(|l| l.holds(origin, depth_m, grade))
}

/// The share of clean ore in all the rock that is broken for it, where the bed itself is so rich and so thick.
///
/// A vein as thin as a hand is not dug by a man as thin as a hand. He makes room for himself and breaks the wall beside it, and what he sends
/// up or leaves behind him is as lean as that makes it. So a thin rich vein is worked like a thick lean one, by the recipe for that
/// richness, and no recipe has to know how thick anything is.
pub fn broken(grade: f64, thick_m: f64, origin: crate::Origin) -> f64 {
    if origin.is_loose() { grade } else { grade * (thick_m / crate::ROOM.value).clamp(0.0, 1.0) }
}

/// A number that says it was read, and not where, counts as not yet checked.
pub fn honest(mark: Mark, source: &str) -> Mark {
    if matches!(mark, Mark::Read | Mark::ReadBefore) && source.trim().is_empty() { Mark::Unchecked } else { mark }
}

/// What stands in an entry at `takes.charcoal` or `formed.0.grade.1`: the way through tables by
/// name and through lists by number, from nought.
pub fn at_path<'a>(entry: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(entry, |at, step| match at {
        Value::Table(table) => table.get(step),
        Value::Array(list) => list.get(step.parse::<usize>().ok()?),
        _ => None,
    })
}

/// Marks that belong to no number of what they stand in: an entry, or a part of one that has
/// marks of its own, as each answer of a law has.
fn stray_marks(value: &Value, at: &str, found: &mut Vec<String>) {
    match value {
        Value::Array(list) => list.iter().enumerate().for_each(|(n, v)| stray_marks(v, &format!("{at}{n}."), found)),
        Value::Table(table) => {
            let marks = table.get("marks").and_then(Value::as_table).into_iter().flatten();
            found.extend(marks.filter(|(path, _)| !at_path(value, path).is_some_and(has_number)).map(|(path, _)| format!("marks {at}{path}, and has no such number")));
            for (key, v) in table.iter().filter(|(key, _)| *key != "marks") { stray_marks(v, &format!("{at}{key}."), found); }
        }
        _ => {}
    }
}

fn has_number(value: &Value) -> bool {
    match value {
        Value::Float(_) | Value::Integer(_) => true,
        Value::Array(list) => list.iter().any(has_number),
        Value::Table(table) => table.iter().any(|(_, v)| has_number(v)),
        _ => false,
    }
}

// ---------------------------------------------------------------- finding

pub(crate) fn index(all: &mut Catalogue) {
    let mut find = Find::default();
    find.good = all.goods.iter().map(|(id, g)| (g.name.clone(), id)).collect();
    find.build = all.builds.iter().map(|(id, b)| (b.name.clone(), id)).collect();
    find.trade = all.trades.iter().map(|(id, t)| (t.name.clone(), id)).collect();
    find.want = all.wants.iter().map(|(id, w)| (w.name.clone(), id)).collect();
    find.idea = all.ideas.iter().map(|(id, i)| (i.name.clone(), id)).collect();
    find.law = all.laws.iter().map(|(id, l)| (l.name.clone(), id)).collect();
    find.way_kind = all.way_kinds.iter().map(|(id, w)| (w.name.clone(), id)).collect();
    find.crop = all.crops.iter().map(|(id, c)| (c.name.clone(), id)).collect();
    find.ore = all.ores.iter().map(|(id, o)| (o.name.clone(), id)).collect();

    // Whoever makes a good stands under it: first those that are there to make it, then
    // those that make it beside something else. Whoever uses a good stands under it once,
    // whether the good goes in, wears out or is burnt.
    let goods = all.goods.len();
    find.made_by = Table::filled(goods, Vec::new());
    find.used_by = Table::filled(goods, Vec::new());
    for (id, recipe) in all.recipes.iter() {
        if let Some((main, _)) = recipe.makes.first() {
            find.made_by[*main].push(id);
        }
    }
    for (id, recipe) in all.recipes.iter() {
        for (good, _) in recipe.makes.iter().skip(1) {
            if find.made_by[*good].last() != Some(&id) {
                find.made_by[*good].push(id);
            }
        }
        let fuels: &[GoodId] = if recipe.heat_mj > 0.0 { &recipe.fuels } else { &[] };
        let used = recipe.takes.iter().chain(&recipe.wears).map(|(good, _)| good).chain(fuels);
        for good in used {
            if find.used_by[*good].last() != Some(&id) {
                find.used_by[*good].push(id);
            }
        }
    }

    find.serves = Table::filled(all.wants.len(), Vec::new());
    for (id, good) in all.goods.iter() {
        for (want, _) in good.serves.iter().filter(|(_, much)| *much > 0.0) {
            find.serves[*want].push(id);
        }
    }

    find.kit = all.goods.iter().find(|(_, g)| g.name == KIT).map(|(id, _)| id);
    find.is_kit = Table::filled(goods, false);
    for good in find.kit.into_iter().chain(all.goods.rows().iter().flat_map(|g| &g.uses_up).map(|g| g.0)) { find.is_kit[good] = true; }
    find.raw = Table::filled(goods, false);
    for good in all.crops.rows().iter().flat_map(|c| &c.gives).map(|g| g.0) { find.raw[good] = true; }
    for herd in all.herds.rows() {
        find.raw[herd.good] = true;
        for (good, _) in herd.gives.iter().chain(&herd.killed) { find.raw[*good] = true; }
    }
    for recipe in all.recipes.rows() {
        // Dug out of the ground; worked up on the farm itself; or caught and cut by whoever goes out
        // for it: food for which nobody had to buy anything first.
        let on_the_farm = recipe.plant.is_some_and(|b| all.builds[b].kind == crate::raw::BuildKind::Farm);
        let caught = recipe.takes.is_empty() && recipe.makes.first().is_some_and(|m| all.goods[m.0].family == "food");
        if recipe.digs.is_some_and(|o| !all.ores[o].is_old()) || on_the_farm || caught {
            for (good, _) in &recipe.makes { find.raw[*good] = true; }
        }
    }
    for (id, good) in all.goods.iter() {
        if good.left_of.is_some() || good.name == TIMBER { find.raw[id] = true; }
    }

    // Rooms, grounds and loans stand at the end, where `Catalogue::ware` looks for them.
    let mut wares: Vec<Ware> = Vec::with_capacity(goods + all.trades.len() + 8);
    find.good_ware = Table::from_vec((0..goods).map(WareId::new).collect());
    wares.extend(all.goods.ids().map(Ware::Good));
    find.trade_ware = Table::from_vec((0..all.trades.len()).map(|n| WareId::new(goods + n)).collect());
    wares.extend(all.trades.ids().map(Ware::Hours));
    wares.extend(Ware::ROOMS.map(Ware::Room));
    wares.extend(Ware::GROUNDS.map(Ware::Ground));
    wares.extend(Ware::LOANS.map(Ware::Loan));
    all.wares = Table::from_vec(wares);

    let ideas = all.ideas.len();
    let mut recipes: Table<IdeaId, Vec<_>> = Table::filled(ideas, Vec::new());
    for (id, recipe) in all.recipes.iter() {
        recipe.knows.iter().for_each(|idea| recipes[*idea].push(id));
    }
    let mut builds: Table<IdeaId, Vec<_>> = Table::filled(ideas, Vec::new());
    for (id, build) in all.builds.iter() {
        build.knows.iter().for_each(|idea| builds[*idea].push(id));
    }
    for (id, idea) in all.ideas.iter_mut() {
        idea.opens_recipes = std::mem::take(&mut recipes[id]);
        idea.opens_builds = std::mem::take(&mut builds[id]);
    }
    all.find = find;
}
