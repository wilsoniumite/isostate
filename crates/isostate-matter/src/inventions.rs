//! Inventions, the top layer (stage 3, docs/designs/matter-inventions.md): rows
//! written by hand for our own history's path, laid on the menu stages 1 and 2
//! grew from nature and principles. One solver prices them all, whoever wrote
//! them.
//!
//! An invention (`data/inventions.toml`) is one thing, made of template
//! products, materials and other inventions, with its hours; it makes the good
//! `prod:inv:KEY` and needs the know-how `inv:KEY`, known from its year (the
//! year of `data/abroad.toml` where the game's tree has the idea). A way is a
//! row by which inventions meet a need (`prod:svc:NAME`: a passenger-km, a
//! message, a thousand sums, an hour of news, a kilogram washed) or make a good
//! the lower layers also make (electricity, heat, carriage).

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use serde::Deserialize;

use crate::capability::Req;
use crate::menu::Menu;
use crate::principles::{Ctx, Principles, Settings};
use crate::rules::Builder;
use crate::Data;

#[derive(Clone, Debug, Deserialize)]
pub struct InventionData {
    pub key: String,
    pub name: String,
    pub year: i32,
    #[serde(default)]
    pub abroad: String,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub ins: Vec<(String, f64)>,
    #[serde(default)]
    pub hours: f64,
    #[serde(default)]
    pub plant: Option<f64>,
    #[serde(default)]
    pub keys: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WayData {
    #[serde(default)]
    pub service: String,
    #[serde(default)]
    pub makes: String,
    pub name: String,
    #[serde(default)]
    pub ins: Vec<(String, f64)>,
    #[serde(default)]
    pub hours: f64,
    #[serde(default)]
    pub sites: Vec<(String, f64)>,
    /// m2 swept a year a unit, at Earth's air (scaled by the world's)
    #[serde(default)]
    pub wind: f64,
    /// tonne-metres of falling water a year a unit, at Earth's gravity (scaled by the world's)
    #[serde(default)]
    pub fall: f64,
    #[serde(default)]
    pub src: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct File {
    #[serde(default)]
    pub invention: Vec<InventionData>,
    #[serde(default)]
    pub way: Vec<WayData>,
}

/// The crate's own file of inventions and ways.
pub fn file() -> File {
    toml::from_str(include_str!("../data/inventions.toml")).expect("inventions.toml")
}

/// The year abroad knows each idea of the game's tree and each use (this crate's `data/abroad.toml`, the game's own until 17 December 2026,
/// file, read as it is in the repository).
pub fn abroad_years() -> HashMap<String, i32> {
    #[derive(Deserialize)]
    struct Abroad {
        #[serde(default)]
        idea: HashMap<String, i32>,
        #[serde(rename = "use", default)]
        uses: HashMap<String, i32>,
    }
    let a: Abroad = toml::from_str(include_str!("../data/abroad.toml")).expect("abroad.toml");
    let mut out = a.idea;
    for (k, v) in a.uses {
        out.insert(format!("use:{k}"), v);
    }
    out
}

/// A key's name as the static string a row's requirements hold. Each name is made static once and
/// kept, so that building a menu many times (the Monte Carlo) leaks nothing more.
pub fn intern(s: &str) -> &'static str {
    static NAMES: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let mut g = NAMES.lock().unwrap();
    let set = g.get_or_insert_with(HashSet::new);
    if let Some(&k) = set.get(s) {
        return k;
    }
    let k: &'static str = Box::leak(s.to_string().into_boxed_str());
    set.insert(k);
    k
}

/// A key of stage 1 or 2 by name, if there is one.
fn lower_key(name: &str) -> Option<&'static str> {
    crate::capability::KEYS.iter().chain(crate::principles::KEYS.iter()).find(|k| k.0 == name).map(|k| k.0)
}

/// An invention as written into a menu.
#[derive(Clone, Debug)]
pub struct Invention {
    pub key: String,
    pub name: String,
    /// the year used: abroad's where the game's tree has the idea, else history's
    pub year: i32,
    /// history's year as the file gives it
    pub history_year: i32,
    pub abroad: String,
    pub good: usize,
    pub row: Option<usize>,
}

/// A way as written into a menu.
#[derive(Clone, Debug)]
pub struct Way {
    /// the service it meets, or the good it makes
    pub service: String,
    pub name: String,
    pub good: usize,
    pub row: Option<usize>,
    /// the inventions it takes
    pub inventions: Vec<String>,
}

/// The top layer as written into a menu.
#[derive(Clone, Debug, Default)]
pub struct Top {
    pub inventions: Vec<Invention>,
    pub ways: Vec<Way>,
    /// each service's product good, by name
    pub services: Vec<(String, usize)>,
    /// rows meant and not written: an input that is not there, a key no stage knows
    pub failed: Vec<String>,
}

impl Top {
    pub fn invention(&self, key: &str) -> Option<&Invention> {
        self.inventions.iter().find(|i| i.key == key)
    }
    pub fn service(&self, name: &str) -> Option<usize> {
        self.services.iter().find(|s| s.0 == name).map(|s| s.1)
    }
    /// The know-how keys of every invention known by a year.
    pub fn keys_by(&self, year: i32) -> Vec<String> {
        self.inventions.iter().filter(|i| i.year <= year).map(|i| format!("inv:{}", i.key)).collect()
    }
}

/// The menu with all three layers: nature's, principles' and the inventions'.
pub fn build(d: &Data, s: &Settings) -> (Menu, Principles, Top) {
    let (m, pr) = crate::principles::build(d, s);
    extend(d, m, pr, &file())
}

/// Lay a file of inventions and ways on a menu stages 1 and 2 built.
pub fn extend(d: &Data, m: Menu, pr: Principles, f: &File) -> (Menu, Principles, Top) {
    let mut b = Builder::new(d);
    b.m = m;
    let mut c = Ctx { b, p: pr };
    let mut top = Top::default();
    let abroad = abroad_years();
    // inventions: in passes, since one may take another written below it
    let mut done: HashMap<String, usize> = HashMap::new();
    let mut left: Vec<&InventionData> = f.invention.iter().collect();
    loop {
        let before = left.len();
        let mut next = Vec::new();
        for inv in left {
            if inv.ins.iter().any(|(k, _)| k.strip_prefix("inv:").is_some_and(|x| !done.contains_key(x))) {
                next.push(inv);
                continue;
            }
            write_invention(&mut c, &mut top, &mut done, inv, &abroad);
        }
        left = next;
        if left.is_empty() || left.len() == before {
            break;
        }
    }
    for inv in left {
        top.failed.push(format!("invention {}: it takes an invention that is not there or a loop of them", inv.key));
    }
    for w in &f.way {
        write_way(&mut c, &mut top, &done, w);
    }
    (c.b.m, c.p, top)
}

fn resolve(c: &mut Ctx, done: &HashMap<String, usize>, ins: &[(String, f64)]) -> Result<(Vec<(usize, f64)>, Vec<String>), String> {
    let mut out = Vec::new();
    let mut invs = Vec::new();
    for (k, q) in ins {
        if *q == 0.0 {
            continue;
        }
        if let Some(x) = k.strip_prefix("inv:") {
            let g = *done.get(x).ok_or_else(|| format!("no invention {x}"))?;
            out.push((g, *q));
            invs.push(x.to_string());
        } else {
            // a pure metal's material is its element's good, under no key of its own
            let g = c.good(k).or_else(|| k.strip_prefix("mat:").and_then(|m| c.p.mat(m)).map(|m| m.good)).ok_or_else(|| format!("no good {k}"))?;
            out.push((g, *q));
        }
    }
    Ok((out, invs))
}

fn write_invention(c: &mut Ctx, top: &mut Top, done: &mut HashMap<String, usize>, inv: &InventionData, abroad: &HashMap<String, i32>) {
    let year = if inv.abroad.is_empty() { inv.year } else { abroad.get(&inv.abroad).copied().unwrap_or(inv.year) };
    let good = c.product("invention", format!("inv:{}", inv.key), inv.name.clone(), vec![("year", year as f64)]);
    done.insert(inv.key.clone(), good);
    let mut row = None;
    match resolve(c, done, &inv.ins) {
        Ok((ins, _)) => {
            let mut keys: Vec<&'static str> = vec![intern(&format!("inv:{}", inv.key))];
            let mut ok = true;
            for k in &inv.keys {
                match lower_key(k) {
                    Some(s) => keys.push(s),
                    None => {
                        top.failed.push(format!("invention {}: no key {k}", inv.key));
                        ok = false;
                    }
                }
            }
            if ok {
                let plant = inv.plant.unwrap_or(0.5 * inv.hours);
                row = c.row("invention", good, ins, 0.0, (inv.hours, plant), vec![], Req { t_c: 0.0, keys, engine: 0.0, ..Req::default() }, None, None, inv.name.clone());
                if row.is_none() {
                    top.failed.push(format!("invention {}: the row could not be written", inv.key));
                }
            }
        }
        Err(e) => top.failed.push(format!("invention {}: {e}", inv.key)),
    }
    top.inventions.push(Invention { key: inv.key.clone(), name: inv.name.clone(), year, history_year: inv.year, abroad: inv.abroad.clone(), good, row });
}

fn write_way(c: &mut Ctx, top: &mut Top, done: &HashMap<String, usize>, w: &WayData) {
    let (label, good) = if !w.service.is_empty() {
        let g = match top.service(&w.service) {
            Some(g) => g,
            None => {
                let g = c.product("service", format!("svc:{}", w.service), format!("{}, a unit", w.service), vec![]);
                top.services.push((w.service.clone(), g));
                g
            }
        };
        (w.service.clone(), g)
    } else {
        match c.good(&w.makes) {
            Some(g) => (w.makes.clone(), g),
            None => {
                top.failed.push(format!("way {}: no good {}", w.name, w.makes));
                return;
            }
        }
    };
    let (ins, invs) = match resolve(c, done, &w.ins) {
        Ok(x) => x,
        Err(e) => {
            top.failed.push(format!("way {}: {e}", w.name));
            return;
        }
    };
    let mut sites = Vec::new();
    for (s, q) in &w.sites {
        match c.b.m.site_index.get(s) {
            Some(&i) => sites.push((i, *q)),
            None => top.failed.push(format!("way {}: no site {s}", w.name)),
        }
    }
    if w.wind > 0.0 {
        if let Some(&i) = c.b.m.site_index.get("wind") {
            // the wind's work through a square metre goes as the air's density
            sites.push((i, w.wind * 1.225 / c.d().world.air_density));
        }
    }
    if w.fall > 0.0 {
        if let Some(&i) = c.b.m.site_index.get("falling water") {
            // a tonne falling a metre gives g x 1,000 J
            sites.push((i, w.fall * 9.81 / c.d().world.g));
        }
    }
    let keys: Vec<&'static str> = invs.iter().map(|k| intern(&format!("inv:{k}"))).collect();
    let row = c.row("way", good, ins, 0.0, (w.hours, 0.0), sites, Req { t_c: 0.0, keys, engine: 0.0, ..Req::default() }, None, None, w.name.clone());
    if row.is_none() {
        top.failed.push(format!("way {}: the row could not be written", w.name));
    }
    top.ways.push(Way { service: label, name: w.name.clone(), good, row, inventions: invs });
}
