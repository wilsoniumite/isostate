//! The kinds of plant behind matter's processes as bills of goods with a life and a least size
//! (docs/designs/matter-plant-bills.md), read from `data/plant.toml`, where every number carries its source
//! or the reason it is estimated. Nothing reads a bill until `p.era.plant` is on.
//!
//! A bill is the works of one kind of process (`data/kinds.toml`), refined below the kind where one kind
//! holds works of different make (the blast furnace by its fuel and blast, wrought iron, coke, brick, the
//! lead chamber, alkali, cloth spun on the mule). Its goods and hours are divided here by the works'
//! capacity, so that a bill is for each unit of the row's own good made a year and the plant pass converts
//! nothing. A part that lasts less (or more) than the works is provided its life over the part's life times
//! over the works' life, after the pattern of `Mat::renewals`, so that each part wears at its own rate.
//!
//! Beside the stub's `Bill`, `bills()` and `bill_for()`, whose shape the plant piece builds against: the
//! file as read (`file()`), a bill's own record (`data_of`), how a bill's good is found in a menu (`good_of`,
//! with a stand-in for machinery on a menu that has none yet), and the check that every line carries a
//! source or a reason (`unsourced`).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::menu::Menu;
use crate::principles::Principles;
use crate::Data;

/// One kind of plant's bill. Its unit: everything is for each unit of the row's own good made a year,
/// that is, the works' goods (renewals within its life included) and building hours over its capacity
/// in the row's own unit, so that `plant.rs` converts nothing.
#[derive(Clone, Debug, Default)]
pub struct Bill {
    /// the kind's name (`data/kinds.toml`), or `<kind>:<template>` where a bill is refined below a kind;
    /// matter-plant names its product `prod:plant:<key>`
    pub key: String,
    /// goods by key (as `data/inventions.toml` names them: `mat:KEY`, `prod:KEY`, `el:SYM` ...) and
    /// amount, for each unit of the row's good made a year
    pub goods: Vec<(String, f64)>,
    /// hours to build and erect, for each unit of the row's good made a year
    pub build_hours: f64,
    /// years the works stands
    pub life_years: f64,
    /// the least works at work in its time, units of the row's good a year
    pub least: f64,
    /// true where the bill is estimated rather than read from a source
    pub estimated: bool,
}

/// A number with what the source says, its source and page, a conversion, and what of it is estimated.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Field {
    pub value: f64,
    #[serde(default)]
    pub says: String,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub page: String,
    #[serde(default)]
    pub factor: String,
    #[serde(default)]
    pub est: String,
}

/// A good of a works: its amount for the whole works, and its own life where it differs from the works'.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Line {
    pub good: String,
    pub amount: f64,
    #[serde(default)]
    pub life: Option<f64>,
    #[serde(default)]
    pub says: String,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub page: String,
    #[serde(default)]
    pub factor: String,
    #[serde(default)]
    pub est: String,
}

/// Hours to build a works, or a part of them.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Hours {
    pub hours: f64,
    #[serde(default)]
    pub says: String,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub page: String,
    #[serde(default)]
    pub factor: String,
    #[serde(default)]
    pub est: String,
}

/// What narrows a bill below its kind: every field given must hold for a row.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Refine {
    /// the row's template (principles' `Info`)
    #[serde(default)]
    pub template: Option<String>,
    /// the material the row makes, by key
    #[serde(default)]
    pub makes: Option<String>,
    /// the row's class
    #[serde(default)]
    pub class: Option<String>,
    /// a piece of the row's name
    #[serde(default)]
    pub name: Option<String>,
    /// a key the row needs
    #[serde(default)]
    pub key: Option<String>,
    /// the deepest the row digs, metres: a works whose make reaches no deeper (a horse whim's shaft) fits only
    /// rows at that depth or above
    #[serde(default)]
    pub deepest_m: Option<f64>,
}

impl Refine {
    /// How many fields narrow it.
    pub fn count(&self) -> usize {
        [&self.template, &self.makes, &self.class, &self.name, &self.key].iter().filter(|x| x.is_some()).count() + usize::from(self.deepest_m.is_some())
    }
}

/// A bill as the file gives it.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct BillData {
    pub key: String,
    pub kind: String,
    #[serde(default)]
    pub refine: Refine,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub works: String,
    #[serde(default)]
    pub left_out: String,
    /// parts whose goods and hours a unit are added
    #[serde(default)]
    pub with: Vec<String>,
    /// the bill whose goods, hours, life and least a unit this one copies
    #[serde(default)]
    pub from: Option<String>,
    /// a copy's unit of good against the copied bill's, by throughput (1 where each is its own throughput)
    #[serde(default)]
    pub scale: Option<f64>,
    /// why the whole bill is estimated, where it is
    #[serde(default)]
    pub est: String,
    #[serde(default)]
    pub capacity: Option<Field>,
    #[serde(default)]
    pub life: Option<Field>,
    #[serde(default)]
    pub least: Option<Field>,
    #[serde(default)]
    pub line: Vec<Line>,
    #[serde(default)]
    pub hours: Vec<Hours>,
}

/// A part of a works with its own capacity (the stoves of hot blast).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct PartData {
    pub key: String,
    #[serde(default)]
    pub works: String,
    pub capacity: Field,
    #[serde(default)]
    pub line: Vec<Line>,
    #[serde(default)]
    pub hours: Vec<Hours>,
}

/// A source opened.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Source {
    pub id: String,
    pub cite: String,
    pub address: String,
    pub read: String,
}

/// `data/plant.toml` as read.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct File {
    #[serde(default)]
    pub source: Vec<Source>,
    #[serde(default)]
    pub bill: Vec<BillData>,
    #[serde(default)]
    pub part: Vec<PartData>,
}

/// The crate's own file of plant bills.
pub fn file() -> &'static File {
    static F: OnceLock<File> = OnceLock::new();
    F.get_or_init(|| parse(include_str!("../data/plant.toml")))
}

/// A file of bills from its text.
pub fn parse(text: &str) -> File {
    toml::from_str(text).expect("plant.toml")
}

/// A bill's own record in the file.
pub fn data_of(key: &str) -> Option<&'static BillData> {
    file().bill.iter().find(|b| b.key == key)
}

/// The works' goods and hours a unit of capacity, each good provided its works' life over its own life.
fn per_unit(lines: &[Line], hours: &[Hours], cap: f64, life: f64, goods: &mut BTreeMap<String, f64>) -> f64 {
    for l in lines {
        let times = l.life.map(|x| life / x).unwrap_or(1.0);
        *goods.entry(l.good.clone()).or_insert(0.0) += l.amount * times / cap;
    }
    hours.iter().map(|h| h.hours).sum::<f64>() / cap
}

/// The line that carries most of a works' mass (amounts of machinery are kilograms too).
fn largest(lines: &[Line]) -> Option<&Line> {
    lines.iter().max_by(|a, b| a.amount.partial_cmp(&b.amount).unwrap_or(std::cmp::Ordering::Equal))
}

fn sourced(f: &Option<Field>) -> bool {
    f.as_ref().map(|x| !x.src.is_empty()).unwrap_or(false)
}

/// A bill worked out from the file: its goods and hours a unit, its life and least. A bill that copies
/// another (`from`) takes that one's, a unit, times its `scale` (its least over the scale); its parts
/// (`with`) are added a unit at the bill's life. It is estimated where it says so, where it copies an
/// estimated bill, where its capacity has no source, or where the line that carries most of its mass has
/// no source or is estimated in any part.
pub fn compute(f: &File, key: &str) -> Option<Bill> {
    compute_depth(f, key, 0)
}

fn compute_depth(f: &File, key: &str, depth: usize) -> Option<Bill> {
    if depth > 8 {
        return None;
    }
    let b = f.bill.iter().find(|b| b.key == key)?;
    let mut goods: BTreeMap<String, f64> = BTreeMap::new();
    let (mut hours, life, least, mut estimated);
    if let Some(from) = &b.from {
        let base = compute_depth(f, from, depth + 1)?;
        let k = b.scale.unwrap_or(1.0);
        for (g, q) in &base.goods {
            *goods.entry(g.clone()).or_insert(0.0) += q * k;
        }
        hours = base.build_hours * k;
        life = base.life_years;
        least = base.least / k;
        estimated = base.estimated;
    } else {
        let cap = b.capacity.as_ref()?.value;
        life = b.life.as_ref()?.value;
        least = b.least.as_ref()?.value;
        hours = per_unit(&b.line, &b.hours, cap, life, &mut goods);
        // the line that carries most of the works' mass is read whole, or the bill is estimated
        estimated = !sourced(&b.capacity) || largest(&b.line).map(|l| l.src.is_empty() || !l.est.is_empty()).unwrap_or(true);
    }
    for pk in &b.with {
        let p = f.part.iter().find(|p| &p.key == pk)?;
        hours += per_unit(&p.line, &p.hours, p.capacity.value, life, &mut goods);
    }
    if !b.est.is_empty() {
        estimated = true;
    }
    Some(Bill { key: b.key.clone(), goods: goods.into_iter().collect(), build_hours: hours, life_years: life, least, estimated })
}

/// Every bill there is, in the file's order.
pub fn bills() -> Vec<Bill> {
    static B: OnceLock<Vec<Bill>> = OnceLock::new();
    B.get_or_init(|| {
        let f = file();
        f.bill.iter().filter_map(|b| compute(f, &b.key)).collect()
    })
    .clone()
}

/// Does a bill's refinement hold for row `r`?
pub fn fits(rf: &Refine, m: &Menu, pr: &Principles, r: usize) -> bool {
    let row = &m.rows[r];
    if let Some(t) = &rf.template {
        if pr.info.get(&r).map(|i| i.template) != Some(t.as_str()) {
            return false;
        }
    }
    if let Some(k) = &rf.makes {
        if crate::kinds::makes_of(pr, r).map(|x| x.0) != Some(k.as_str()) {
            return false;
        }
    }
    if let Some(c) = &rf.class {
        if row.class != c.as_str() {
            return false;
        }
    }
    if let Some(n) = &rf.name {
        if !row.name.contains(n.as_str()) {
            return false;
        }
    }
    if let Some(k) = &rf.key {
        if !row.req.keys.iter().any(|x| *x == k.as_str()) {
            return false;
        }
    }
    if let Some(d) = rf.deepest_m {
        if row.req.depth_m > d {
            return false;
        }
    }
    true
}

/// The bills of row `r`'s kind whose refinement holds, the most narrowly refined first (the file's order among
/// equals).
pub fn candidates(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Vec<&'static BillData> {
    let Some(k) = crate::kinds::kind_of(m, d, pr, r) else { return Vec::new() };
    let kind = &crate::kinds::all()[k].name;
    let bills = file().bill.iter().chain(pr.extra_bills.iter().flat_map(|f| f.bill.iter()));
    let mut out: Vec<&'static BillData> = bills.filter(|b| &b.kind == kind && fits(&b.refine, m, pr, r)).collect();
    out.sort_by_key(|b| std::cmp::Reverse(b.refine.count()));
    out
}

/// A bill by its key, the crate's or an extra file's.
fn computed(pr: &Principles, key: &str) -> Option<Bill> {
    bills().into_iter().find(|b| b.key == key).or_else(|| pr.extra_bills.iter().find_map(|f| compute(f, key)))
}

/// Row `r`'s bill for a works put up at a given time: of the bills that fit the row, those that can be built
/// then, that is, for which `cost` gives a cost (`None` where a good of the bill has no maker yet: a stamp's
/// concrete block before Portland cement), the most narrowly refined, and of those the cheapest. A works is
/// put up with what can be had, and of what can be had, with what costs least.
pub fn bill_at(m: &Menu, d: &Data, pr: &Principles, r: usize, cost: &dyn Fn(&Bill) -> Option<f64>) -> Option<Bill> {
    let mut best: Option<(Bill, usize, f64)> = None;
    for b in candidates(m, d, pr, r) {
        let Some(bill) = computed(pr, &b.key) else { continue };
        let Some(c) = cost(&bill) else { continue };
        let n = b.refine.count();
        let better = match &best {
            None => true,
            Some((_, bn, bc)) => n > *bn || (n == *bn && c < *bc),
        };
        if better {
            best = Some((bill, n, c));
        }
    }
    best.map(|(b, _, _)| b)
}

/// The key of row `r`'s bill: of the bills of its kind whose refinement holds, the most narrowly refined
/// (the first in the file among equals).
pub fn key_for(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Option<&'static str> {
    candidates(m, d, pr, r).first().map(|b| b.key.as_str())
}

/// Row `r`'s bill, by its kind (`kinds.rs`), refined by template or class where one kind holds works
/// of different make.
pub fn bill_for(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Option<Bill> {
    computed(pr, key_for(m, d, pr, r)?)
}

/// The machinery kinds a bill may name, as matter-machines first wrote them (`prod:machinery:<kind>`, a
/// kilogram of finished machinery).
pub const MACHINERY: [&str; 5] = ["mill_gearing", "textile_frame", "machine_tool", "winding_set", "general"];

/// A bill's good in a menu: a menu key, or `mat:KEY` through `Principles::mat` (a pure metal's material is
/// its element's good), as inventions.rs resolves a name. On a menu written before machinery was (matter-
/// machines' template), a `prod:machinery:<kind>` stands as cast iron, kilogram for kilogram, and says so:
/// the second of the pair is true where the stand-in was taken.
pub fn good_of(m: &Menu, pr: &Principles, key: &str) -> Option<(usize, bool)> {
    let direct = m.good(key).or_else(|| key.strip_prefix("mat:").and_then(|k| pr.mat(k)).map(|mt| mt.good));
    if let Some(g) = direct {
        return Some((g, false));
    }
    let kind = key.strip_prefix("prod:machinery:")?;
    if !MACHINERY.contains(&kind) {
        return None;
    }
    pr.mat("cast_iron").map(|mt| (mt.good, true))
}

/// Every line, hour and number of the file that carries neither a source (with its page) nor a reason
/// beginning "estimated, because": each as a line saying where. Empty for a sound file.
pub fn unsourced(f: &File) -> Vec<String> {
    let ok = |src: &str, page: &str, est: &str| (!src.is_empty() && !page.is_empty()) || est.starts_with("estimated, because");
    let ids: Vec<&str> = f.source.iter().map(|s| s.id.as_str()).collect();
    let mut out = Vec::new();
    let mut check = |what: String, src: &str, page: &str, est: &str| {
        if !ok(src, page, est) {
            out.push(format!("{what}: no source and page, and no \"estimated, because\""));
        }
        if !src.is_empty() && !ids.contains(&src) {
            out.push(format!("{what}: source {src} is not listed"));
        }
    };
    for b in &f.bill {
        if b.from.is_some() {
            if !b.est.is_empty() && !b.est.starts_with("estimated, because") {
                check(format!("{} (copied)", b.key), "", "", &b.est);
            }
            if b.est.is_empty() && b.with.is_empty() {
                check(format!("{} (copied, no reason)", b.key), "", "", "");
            }
        }
        for (name, fld) in [("capacity", &b.capacity), ("life", &b.life), ("least", &b.least)] {
            if let Some(x) = fld {
                check(format!("{} {name}", b.key), &x.src, &x.page, &x.est);
            }
        }
        for l in &b.line {
            check(format!("{} {}", b.key, l.good), &l.src, &l.page, &l.est);
        }
        for h in &b.hours {
            check(format!("{} hours", b.key), &h.src, &h.page, &h.est);
        }
    }
    for p in &f.part {
        check(format!("part {} capacity", p.key), &p.capacity.src, &p.capacity.page, &p.capacity.est);
        for l in &p.line {
            check(format!("part {} {}", p.key, l.good), &l.src, &l.page, &l.est);
        }
        for h in &p.hours {
            check(format!("part {} hours", p.key), &h.src, &h.page, &h.est);
        }
    }
    out
}
