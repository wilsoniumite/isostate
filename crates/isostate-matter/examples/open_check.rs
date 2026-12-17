//! The source check against open data: matter's tables, as they stand, set beside the
//! snapshots of open data in `data/open/` (fetched by `tools/open_fetch.py`), row by row and
//! property by property (docs/designs/matter-sources.md, "The second check: open data, run by anyone").
//!
//!   cargo run --profile work -p isostate-matter --example open_check -- [--out DIR] [--shots DIR]
//!   cargo test --profile work -p isostate-matter --test open_check -- --nocapture
//!
//! A report, never a gate: a row that disagrees is a lead, not a verdict, since an open source can
//! be the one in error. It reads files only, needs no network, and writes nothing unless given
//! `--out` (the text and the disagreeing rows as CSV) or `--shots` (one picture).
//!
//! **What is read.** The five tables in scope, read at run time from the crate's `data/` by
//! column name: `elements.csv`, `compounds.csv`, `minerals.csv`, `prices.csv` and `deposits.toml`.
//! The snapshots: `wd_elements.csv` and `wd_minerals.csv` (Wikidata), `nbs.csv` (NIST's open release
//! of the NBS tables), `ds140.csv` (USGS Data Series 140) and `ofr93_280.csv` (USGS Open-File Report
//! 93-280). The matches from matter's names to the sources' lines were fixed in the snapshots by
//! the fetch, from names, formulas and phases only; this check adds none.
//!
//! **The rules of comparison**, fixed before the check was first run:
//!
//! - Every property of every row in scope is one cell. A cell is compared, not comparable (with
//!   the reason), or not covered (no snapshot holds it). A row is covered if any of its cells is.
//! - A compared cell is within 1 per cent, within 5 per cent, or beyond, by its difference over
//!   the source's value. The bins are exclusive: "within 5" means between 1 and 5 per cent.
//! - Near nought a per cent means little, so an absolute band stands beside it: an enthalpy of
//!   formation agrees within 1 per cent or 1 kJ/mol, within 5 per cent or 5 kJ/mol; an entropy
//!   within 1 per cent or 0.1 J/(mol K), within 5 per cent or 0.5 J/(mol K).
//! - Where a source gives several values (statements, crystal forms, models), the rule that picks
//!   one was fixed in the snapshot's head: for Wikidata, statements of the best rank; a statement
//!   whose state of matter is not the table's phase at 25 C is set aside ("state differs"); of the
//!   rest those with no applies-to-part qualifier, if any; of those the lower median. For the NBS
//!   tables, the line marked pick=yes.
//! - Units are mended to the table's own: temperatures compared in kelvin (the table's degrees C
//!   plus 273.15; Wikidata's degrees F and C converted); densities in g/cm3; heats of vaporisation
//!   in kJ/mol, per mole of molecules where the table says so (Wikidata's are per mole of the
//!   substance, so no change); resistivity in nano-ohm metres; masses in g/mol, read from
//!   Wikidata's value in daltons (its value normalised to kilograms is written as nought by the
//!   query service and is not read).
//! - Entropy is per mole of atoms in the table: the NBS line of an element's reference state is
//!   divided by the atoms in its formula (O2's by two), and Wikidata's entropy of a diatomic element
//!   (H, N, O, F, Cl, Br, I) is halved.
//! - A gas's density is compared only where the states agree: a density of the source above
//!   0.1 g/cm3 for an element the table holds a gas (or below it for a solid or a liquid) is "not
//!   comparable: state differs".
//! - Carbon and arsenic sublime: the table's `boil_c` is its sublimation point, set against the
//!   source's sublimation temperature where the source files one, else against its boiling point.
//! - A Mohs value inside the source's range (its lower and upper bounds) counts as within 1 per cent;
//!   otherwise it is compared with the source's value as any other number.
//! - A mineral's formula is compared by its major elements, those with 0.1 moles or more in one
//!   formula unit of the table's formula, against every element the source's formula names: the
//!   same or not. It is reported apart, never in a rate.
//! - A price is compared as a multiple of pig iron's, both in the same dollars a tonne. Iron's own
//!   row is the unit, 1 by definition, and is not comparable. The 1750 column is not covered.
//! - A deposit's tonnage is set against the median tonnage of its matched type(s); its grade is
//!   computed from its valuable minerals' weight fractions and their formulas (`formula::parse`,
//!   `Elements::mass_kg`; the gangue left out) and set against the median grade of the chief
//!   element's column, turned from an oxide into the element by the snapshot's factor.
//! - For a corrected row the old value (in the note as "was ...", in the mark as was=P:V, or in a
//!   deposit's comment) is compared too, and its rate printed beside the new one. For a held row
//!   both the table's value and the held reading (value= in the mark) are compared.
//!
//! A mend found after a run is allowed only for a named reason of units or state, and each is
//! listed with the rows it moved and the rates before and after it. One was made after the first
//! run (14 December 2026): Wikidata's standard entropy on the items of the diatomic gases (H, N,
//! O, F) is the monatomic gas's, each equal to the NBS release's line for the atom in the gas, and
//! so not the table's quantity even halved: those cells are not comparable (mend 1, below).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use isostate_matter::csv::Table;
use isostate_matter::elements::Elements;
use isostate_matter::formula;
use isostate_matter::picture::Image;
use serde::Deserialize;

/// The five tables in scope, and the snapshots.
pub const FILES: [&str; 5] = ["elements.csv", "compounds.csv", "minerals.csv", "prices.csv", "deposits.toml"];
pub const SNAPSHOTS: [&str; 5] = ["wd_elements.csv", "wd_minerals.csv", "nbs.csv", "ds140.csv", "ofr93_280.csv"];
/// The tables this check does not cover, with the reason.
const NOT_IN_SCOPE: [(&str, &str); 4] = [
    ("potentials.csv", "the electrode potentials; they could later be derived from the NBS release's ions"),
    ("history.csv", "the years each element was first got (its 1900 prices are read through prices.csv)"),
    ("inventions.toml", "years, masses and hours of inventions; no open snapshot is kept for them"),
    ("materials.toml", "the materials' properties, from handbooks no open table holds"),
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Class {
    Within1,
    Within5,
    Beyond,
    NotComparable,
    NotCovered,
}

/// One cell: a property of a row of a table.
#[derive(Clone, Debug)]
pub struct Item {
    pub file: &'static str,
    pub row: String,
    pub prop: String,
    pub src: Vec<String>,
    pub read: String,
    pub matter: Option<f64>,
    pub source: Option<f64>,
    pub class: Class,
    pub why: String,
    /// the snapshot and its line
    pub snap: String,
    /// for a corrected or held row: the old value (or the held reading) and its class
    pub old: Option<(f64, Class)>,
    /// where a mend made after the first run moved the cell: its class before the mend
    pub pre_mend: Option<Class>,
}

/// A mineral's formula, compared by its major elements.
#[derive(Clone, Debug)]
pub struct FormulaItem {
    pub row: String,
    pub read: String,
    pub matter: String,
    pub source: Option<String>,
    pub same: Option<bool>,
    pub old_same: Option<(String, bool)>,
    pub snap: String,
}

pub struct Check {
    pub text: String,
    pub items: Vec<Item>,
    pub formulas: Vec<FormulaItem>,
    /// rows in each table, and rows covered
    pub rows: BTreeMap<&'static str, (usize, usize)>,
    /// each snapshot's head lines, key and value
    pub heads: BTreeMap<String, Vec<(String, String)>>,
    pub disagree_csv: String,
}

fn classify(m: f64, s: f64, a1: f64, a5: f64) -> Class {
    let d = (m - s).abs();
    let r = if s != 0.0 { d / s.abs() } else { f64::INFINITY };
    if r <= 0.01 || d <= a1 {
        Class::Within1
    } else if r <= 0.05 || d <= a5 {
        Class::Within5
    } else {
        Class::Beyond
    }
}

fn bands(prop: &str) -> (f64, f64) {
    match prop {
        "dhf" => (1.0, 5.0),
        "s" | "s298 (NBS)" | "s298 (WD)" => (0.1, 0.5),
        _ => (0.0, 0.0),
    }
}

/// A snapshot: its head lines and its rows, each with its line number in the file.
pub struct Snap {
    pub name: String,
    pub head: Vec<(String, String)>,
    pub cols: HashMap<String, usize>,
    pub rows: Vec<(usize, Vec<String>)>,
}

impl Snap {
    pub fn read(dir: &Path, name: &str) -> Result<Snap, String> {
        let text = std::fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"))?;
        let mut head = Vec::new();
        let mut cols = None;
        let mut rows = Vec::new();
        for (i, l) in text.lines().enumerate() {
            if l.trim().is_empty() {
                continue;
            }
            if let Some(h) = l.strip_prefix('#') {
                if let Some((k, v)) = h.trim().split_once(": ") {
                    head.push((k.trim().to_string(), v.trim().to_string()));
                }
                continue;
            }
            let f: Vec<String> = l.split(',').map(|s| s.trim().to_string()).collect();
            if cols.is_none() {
                cols = Some(f.iter().enumerate().map(|(i, c)| (c.clone(), i)).collect::<HashMap<_, _>>());
            } else {
                rows.push((i + 1, f));
            }
        }
        let cols = cols.ok_or_else(|| format!("{name}: no header"))?;
        Ok(Snap { name: name.to_string(), head, cols, rows })
    }

    pub fn get<'a>(&self, row: &'a [String], col: &str) -> &'a str {
        let i = *self.cols.get(col).unwrap_or_else(|| panic!("{}: no column {col}", self.name));
        row.get(i).map(|s| s.as_str()).unwrap_or("")
    }
}

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn first_word(mark: &str) -> String {
    mark.split_whitespace().next().unwrap_or("").to_string()
}

/// A field of a read mark, such as fixed= or value=.
fn mark_field<'a>(mark: &'a str, key: &str) -> Option<&'a str> {
    mark.split_whitespace().find_map(|t| t.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
}

/// The old values of a corrected or held row's properties: from the note ("was P V", or "was V"
/// where one property was fixed) and from the mark (was=P:V).
fn old_values(note: &str, mark: &str, cols: &HashMap<String, usize>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let w = first_word(mark);
    if w != "corrected" && w != "held" {
        return out;
    }
    let fixed: Vec<&str> = mark_field(mark, "fixed").map(|f| f.split('+').collect()).unwrap_or_default();
    let mut rest = note;
    while let Some(i) = rest.find("was ") {
        let after = &rest[i + 4..];
        let end = after.find(';').into_iter().chain(after.find(" (")).min().unwrap_or(after.len());
        let toks: Vec<&str> = after[..end].split_whitespace().collect();
        if toks.len() >= 2 && cols.contains_key(toks[0]) {
            out.insert(toks[0].to_string(), toks[1].to_string());
        } else if toks.len() == 1 && fixed.len() == 1 {
            out.insert(fixed[0].to_string(), toks[0].to_string());
        }
        rest = &after[end..];
    }
    for t in mark.split_whitespace() {
        if let Some(pv) = t.strip_prefix("was=") {
            if let Some((p, v)) = pv.split_once(':') {
                out.insert(p.to_string(), v.to_string());
            }
        }
    }
    out
}

fn src_codes(s: &str) -> Vec<String> {
    s.split(';').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect()
}

const DALTON_KG: f64 = 1.660_539_066_60e-27;

/// A Wikidata value in its own unit, into the table's unit (kelvin for temperatures).
fn convert(col: &str, v: f64, unit: &str) -> Option<f64> {
    match (col, unit) {
        ("mass", "Q483261") => Some(v),
        ("mass", "Q11570") if v != 0.0 => Some(v / DALTON_KG),
        ("melt_c" | "boil_c" | "sublimation", "Q11579") => Some(v),
        ("melt_c" | "boil_c" | "sublimation", "Q25267") => Some(v + 273.15),
        ("melt_c" | "boil_c" | "sublimation", "Q42289") => Some((v - 32.0) * 5.0 / 9.0 + 273.15),
        ("density", "Q844211") => Some(v / 1000.0),
        ("density", "Q13147228") => Some(v),
        ("k_w_mk", "Q1463969") => Some(v),
        ("h_vap", "Q13035094") => Some(v / 1000.0),
        ("h_vap", "Q752197") => Some(v),
        ("s298", "Q20966455") => Some(v),
        ("rho_nohm_m", "Q1441459") => Some(v * 1e9),
        _ => None,
    }
}

const DIATOMIC: [&str; 7] = ["H", "N", "O", "F", "Cl", "Br", "I"];

fn state_q(phase: &str) -> &'static str {
    match phase {
        "g" => "Q11432",
        "l" => "Q11435",
        _ => "Q11438",
    }
}

/// Wikidata's statements of one property, picked by the fixed rule: the value in the table's unit
/// and the snapshot's line, or the reason it is not comparable.
fn pick_wd(st: &[(usize, Vec<String>)], snap: &Snap, col: &str, phase: &str) -> Result<(f64, usize), String> {
    let ours = state_q(phase);
    let kept: Vec<&(usize, Vec<String>)> = st.iter().filter(|(_, r)| {
        let s = snap.get(r, "state");
        s.is_empty() || s == ours
    }).collect();
    if kept.is_empty() {
        return Err("state differs".into());
    }
    let whole: Vec<&&(usize, Vec<String>)> = kept.iter().filter(|(_, r)| snap.get(r, "part").is_empty()).collect();
    let pool: Vec<&(usize, Vec<String>)> = if whole.is_empty() { kept.clone() } else { whole.into_iter().copied().collect() };
    let mut vals: Vec<(f64, usize)> = pool.iter().filter_map(|(l, r)| {
        let v: f64 = snap.get(r, "value").parse().ok()?;
        convert(col, v, snap.get(r, "unit")).map(|x| (x, *l))
    }).collect();
    if vals.is_empty() {
        return Err("unit not known".into());
    }
    vals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    Ok(vals[(vals.len() - 1) / 2])
}

fn major_elements(f: &str, el: &Elements) -> Option<BTreeSet<String>> {
    let atoms = formula::parse(f, el).ok()?;
    Some(atoms.iter().enumerate().filter(|(_, a)| **a >= 0.1).map(|(i, _)| el.list[i].sym.clone()).collect())
}

/// The elements a source's formula names: every symbol of an element in it, charges and counts
/// ignored.
fn named_elements(f: &str, el: &Elements) -> BTreeSet<String> {
    let c: Vec<char> = f.chars().collect();
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_uppercase() {
            let mut s = c[i].to_string();
            if i + 1 < c.len() && c[i + 1].is_ascii_lowercase() {
                let two = format!("{}{}", c[i], c[i + 1]);
                if el.by_sym.contains_key(&two) {
                    s = two;
                    i += 1;
                }
            }
            if el.by_sym.contains_key(&s) {
                out.insert(s);
            }
        }
        i += 1;
    }
    out
}

/// The share by weight of an element in a deposit's valuable minerals, from their formulas.
fn grade_of(minerals: &[(String, f64)], formulas: &HashMap<String, String>, el: &Elements, sym: &str) -> Option<f64> {
    let k = *el.by_sym.get(sym)?;
    let mut g = 0.0;
    for (name, w) in minerals {
        let atoms = formula::parse(formulas.get(name)?, el).ok()?;
        let molar = formula::molar_kg(&atoms, el);
        g += w * atoms[k] * el.list[k].mass / 1000.0 / molar;
    }
    Some(g)
}

#[derive(Deserialize)]
struct DepFile {
    deposit: Vec<Dep>,
}

#[derive(Deserialize)]
struct Dep {
    name: String,
    tonnage_mt: f64,
    element: String,
    minerals: Vec<(String, f64)>,
    #[serde(default)]
    src: String,
    #[serde(default)]
    read: String,
}

/// A number written right after a phrase in a text.
fn num_after(text: &str, key: &str) -> Option<f64> {
    let i = text.find(key)? + key.len();
    let s: String = text[i..].trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    s.parse().ok()
}

fn pct(n: usize, d: usize) -> String {
    if d == 0 { "-".into() } else { format!("{:.0}%", 100.0 * n as f64 / d as f64) }
}

/// The counts of a set of cells: compared within 1, within 5 (1 to 5), beyond; not comparable;
/// not covered.
#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub cells: usize,
    pub w1: usize,
    pub w5: usize,
    pub beyond: usize,
    pub nc: usize,
    pub uncovered: usize,
}

impl Counts {
    fn add(&mut self, c: Class) {
        self.cells += 1;
        match c {
            Class::Within1 => self.w1 += 1,
            Class::Within5 => self.w5 += 1,
            Class::Beyond => self.beyond += 1,
            Class::NotComparable => self.nc += 1,
            Class::NotCovered => self.uncovered += 1,
        }
    }
    pub fn compared(&self) -> usize {
        self.w1 + self.w5 + self.beyond
    }
    fn line(&self, label: &str) -> String {
        let c = self.compared();
        format!("| {label} | {} | {} | {} ({}) | {} ({}) | {} | {} | {} |", self.cells, self.cells - self.uncovered, self.w1, pct(self.w1, c),
            self.w5, pct(self.w1 + self.w5, c), self.beyond, self.nc, self.uncovered)
    }
}

const TABLE_HEAD: &str = "| {k} | cells | covered | within 1% (share) | 1 to 5% (share within 5%) | beyond 5% | not comparable | not covered |\n|---|---|---|---|---|---|---|---|";

fn table_head(k: &str) -> String {
    TABLE_HEAD.replace("{k}", k)
}

pub fn run(args: &[String]) -> Result<Check, String> {
    let arg = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).map(PathBuf::from);
    let out_dir = arg("--out");
    let shots = arg("--shots");
    let data = data_dir();
    let open = data.join("open");
    let read = |f: &str| std::fs::read_to_string(data.join(f)).map_err(|e| format!("{f}: {e}"));

    let mut heads = BTreeMap::new();
    let mut snaps = HashMap::new();
    for s in SNAPSHOTS {
        let sn = Snap::read(&open, s)?;
        heads.insert(s.to_string(), sn.head.clone());
        snaps.insert(s, sn);
    }
    let el_text = read("elements.csv")?;
    let el = Elements::parse(&el_text);
    let mut items: Vec<Item> = Vec::new();
    let mut formulas_out: Vec<FormulaItem> = Vec::new();
    let mut rows_count: BTreeMap<&'static str, (usize, usize)> = BTreeMap::new();

    // ---- elements
    {
        let t = Table::parse(&el_text);
        let wd = &snaps["wd_elements.csv"];
        let nbs = &snaps["nbs.csv"];
        let mut by: HashMap<(String, String), Vec<(usize, Vec<String>)>> = HashMap::new();
        for (l, r) in &wd.rows {
            by.entry((wd.get(r, "sym").to_string(), wd.get(r, "col").to_string())).or_default().push((*l, r.clone()));
        }
        let mut nbs_el: HashMap<String, (usize, Vec<String>)> = HashMap::new();
        for (l, r) in &nbs.rows {
            if nbs.get(r, "kind") == "element" && nbs.get(r, "pick") == "yes" {
                nbs_el.insert(nbs.get(r, "matter").to_string(), (*l, r.clone()));
            }
        }
        let props = ["mass", "melt_c", "boil_c", "density", "k_w_mk", "h_vap", "s298 (WD)", "rho_nohm_m", "s298 (NBS)"];
        for r in &t.rows {
            let sym = t.get(r, "sym").to_string();
            let phase = t.get(r, "phase").to_string();
            let mark = t.get(r, "read").to_string();
            let olds = old_values(t.get(r, "note"), &mark, &t.cols);
            for p in props {
                let col = p.split(' ').next().unwrap();
                let mut m = t.num(r, col);
                if (col == "melt_c" || col == "boil_c") && m.is_some() {
                    m = m.map(|v| v + 273.15);
                }
                let conv_old = |v: f64| if col == "melt_c" || col == "boil_c" { v + 273.15 } else { v };
                let mut it = Item { file: "elements.csv", row: sym.clone(), prop: p.to_string(), src: src_codes(t.get(r, "src")), read: first_word(&mark),
                    matter: m, source: None, class: Class::NotCovered, why: String::new(), snap: String::new(), old: None, pre_mend: None };
                let res: Option<Result<(f64, String), String>> = if p == "s298 (NBS)" {
                    nbs_el.get(&sym).map(|(l, nr)| {
                        let s: Option<f64> = nbs.get(nr, "s").parse().ok();
                        let atoms = formula::parse(nbs.get(nr, "formula"), &el).map(|a| a.iter().sum::<f64>()).unwrap_or(1.0);
                        s.map(|s| (s / atoms, format!("nbs.csv:{l}"))).ok_or_else(|| "the source gives none".to_string())
                    })
                } else {
                    let key = if (sym == "C" || sym == "As") && col == "boil_c" && by.contains_key(&(sym.clone(), "sublimation".into())) {
                        "sublimation".to_string()
                    } else {
                        col.to_string()
                    };
                    by.get(&(sym.clone(), key.clone())).map(|st| {
                        pick_wd(st, wd, &key, &phase).and_then(|(v, l)| {
                            let v = if col == "s298" && DIATOMIC.contains(&sym.as_str()) { v / 2.0 } else { v };
                            if col == "density" && ((phase == "g") != (v < 0.1)) {
                                Err("state differs".to_string())
                            } else {
                                Ok((v, format!("wd_elements.csv:{l}")))
                            }
                        })
                    })
                };
                match res {
                    None => {}
                    Some(Err(why)) => {
                        it.class = Class::NotComparable;
                        it.why = why;
                    }
                    Some(Ok((s, snap))) => {
                        it.source = Some(s);
                        it.snap = snap;
                        let (a1, a5) = bands(p);
                        match m {
                            Some(mv) => it.class = classify(mv, s, a1, a5),
                            None => {
                                it.class = Class::NotComparable;
                                it.why = "the table has no value".into();
                            }
                        }
                        if let Some(o) = olds.get(col).and_then(|v| v.parse::<f64>().ok()) {
                            it.old = Some((o, classify(conv_old(o), s, a1, a5)));
                        }
                    }
                }
                // Mend 1, made after the first run, for a named reason of state: Wikidata's
                // standard entropy on the items of the diatomic gases (H, N, O, F), qualified as a
                // gas, is the monatomic gas's, not the molecule's: each equals the NBS release's
                // line for the atom in the gas (114.71, 153.30, 161.06, 158.75 J/(mol K)). Halved,
                // it is not the table's quantity, so the cell is not comparable.
                if p == "s298 (WD)" && phase == "g" && DIATOMIC.contains(&sym.as_str()) && it.source.is_some() {
                    let st = by.get(&(sym.clone(), "s298".to_string())).cloned().unwrap_or_default();
                    if !st.is_empty() && st.iter().all(|(_, r)| wd.get(r, "state") == "Q11432") {
                        it.pre_mend = Some(it.class);
                        it.class = Class::NotComparable;
                        it.why = "mend 1: the atom's gas, not the molecule's".into();
                    }
                }
                items.push(it);
            }
        }
    }

    // ---- compounds
    {
        let t = Table::parse(&read("compounds.csv")?);
        let nbs = &snaps["nbs.csv"];
        let mut pick: HashMap<String, (usize, Vec<String>)> = HashMap::new();
        for (l, r) in &nbs.rows {
            if nbs.get(r, "kind") == "compound" && nbs.get(r, "pick") == "yes" {
                pick.insert(nbs.get(r, "matter").to_string(), (*l, r.clone()));
            }
        }
        for r in &t.rows {
            let name = t.get(r, "name").to_string();
            let mark = t.get(r, "read").to_string();
            let olds = old_values(t.get(r, "note"), &mark, &t.cols);
            for p in ["dhf", "s"] {
                let m = t.num(r, p);
                let mut it = Item { file: "compounds.csv", row: name.clone(), prop: p.into(), src: src_codes(t.get(r, "src")), read: first_word(&mark),
                    matter: m, source: None, class: Class::NotCovered, why: String::new(), snap: String::new(), old: None, pre_mend: None };
                if let Some((l, nr)) = pick.get(&name) {
                    it.snap = format!("nbs.csv:{l}");
                    match nbs.get(nr, p).parse::<f64>() {
                        Ok(s) => {
                            it.source = Some(s);
                            let (a1, a5) = bands(p);
                            it.class = m.map(|mv| classify(mv, s, a1, a5)).unwrap_or(Class::NotComparable);
                            if let Some(o) = olds.get(p).and_then(|v| v.parse::<f64>().ok()) {
                                it.old = Some((o, classify(o, s, a1, a5)));
                            }
                        }
                        Err(_) => {
                            it.class = Class::NotComparable;
                            it.why = "the source gives none".into();
                        }
                    }
                }
                items.push(it);
            }
        }
    }

    // ---- minerals
    let min_text = read("minerals.csv")?;
    let mt = Table::parse(&min_text);
    let min_formula: HashMap<String, String> = mt.rows.iter().map(|r| (mt.get(r, "name").to_string(), mt.get(r, "formula").to_string())).collect();
    {
        let wd = &snaps["wd_minerals.csv"];
        let mut by: HashMap<(String, String), Vec<(usize, Vec<String>)>> = HashMap::new();
        for (l, r) in &wd.rows {
            by.entry((wd.get(r, "matter").to_string(), wd.get(r, "prop").to_string())).or_default().push((*l, r.clone()));
        }
        for r in &mt.rows {
            let name = mt.get(r, "name").to_string();
            let mark = mt.get(r, "read").to_string();
            let olds = old_values(mt.get(r, "note"), &mark, &mt.cols);
            for p in ["density", "mohs"] {
                let m = mt.num(r, p);
                let mut it = Item { file: "minerals.csv", row: name.clone(), prop: p.into(), src: src_codes(mt.get(r, "src")), read: first_word(&mark),
                    matter: m, source: None, class: Class::NotCovered, why: String::new(), snap: String::new(), old: None, pre_mend: None };
                if let Some(st) = by.get(&(name.clone(), p.to_string())) {
                    let mut vals: Vec<(f64, usize, Option<(f64, f64)>)> = st.iter().filter_map(|(l, x)| {
                        let v: f64 = wd.get(x, "value").parse().ok()?;
                        let v = if p == "density" {
                            match wd.get(x, "unit_si") { "Q844211" => v / 1000.0, "Q13147228" => v, _ => return None }
                        } else { v };
                        let range = match (wd.get(x, "lower").parse::<f64>(), wd.get(x, "upper").parse::<f64>()) {
                            (Ok(a), Ok(b)) => Some((a, b)),
                            _ => None,
                        };
                        Some((v, *l, range))
                    }).collect();
                    vals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                    if vals.is_empty() {
                        it.class = Class::NotComparable;
                        it.why = "unit not known".into();
                    } else {
                        let (s, l, range) = vals[(vals.len() - 1) / 2];
                        it.source = Some(s);
                        it.snap = format!("wd_minerals.csv:{l}");
                        let cls = |mv: f64| match range {
                            Some((a, b)) if p == "mohs" && mv >= a && mv <= b => Class::Within1,
                            _ => classify(mv, s, 0.0, 0.0),
                        };
                        it.class = m.map(cls).unwrap_or(Class::NotComparable);
                        if m.is_none() {
                            it.why = "the table has no value".into();
                        }
                        if let Some(o) = olds.get(p).and_then(|v| v.parse::<f64>().ok()) {
                            it.old = Some((o, cls(o)));
                        }
                    }
                }
                items.push(it);
            }
            // the formula, apart
            let mf = mt.get(r, "formula").to_string();
            let mut fi = FormulaItem { row: name.clone(), read: first_word(&mark), matter: mf.clone(), source: None, same: None, old_same: None, snap: String::new() };
            if let Some(st) = by.get(&(name.clone(), "formula".to_string())) {
                let mut fs: Vec<(String, usize)> = st.iter().map(|(l, x)| (wd.get(x, "value").to_string(), *l)).collect();
                fs.sort();
                let (sf, l) = fs[0].clone();
                let named = named_elements(&sf, &el);
                fi.same = major_elements(&mf, &el).map(|m| m == named);
                fi.snap = format!("wd_minerals.csv:{l}");
                let old = olds.get("formula").cloned().or_else(|| mark_field(&mark, "value").and_then(|v| v.strip_prefix("formula:")).map(|s| s.to_string()));
                if let Some(of) = old {
                    if let Some(om) = major_elements(&of, &el) {
                        fi.old_same = Some((of, om == named));
                    }
                }
                fi.source = Some(sf);
            }
            formulas_out.push(fi);
        }
    }

    // ---- prices
    let mut dollar_lines = Vec::new();
    {
        let t = Table::parse(&read("prices.csv")?);
        let ds = &snaps["ds140.csv"];
        let mut val: HashMap<String, (f64, usize)> = HashMap::new();
        for (l, r) in &ds.rows {
            if let Ok(v) = ds.get(r, "unit_value").parse::<f64>() {
                val.insert(ds.get(r, "sym").to_string(), (v, *l));
            }
        }
        let pig = val.get("Fe").map(|x| x.0);
        for r in &t.rows {
            let sym = t.get(r, "sym").to_string();
            let mark = t.get(r, "read").to_string();
            let olds = old_values("", &mark, &t.cols);
            let src = src_codes(t.get(r, "src"));
            items.push(Item { file: "prices.csv", row: sym.clone(), prop: "p1750".into(), src: src.clone(), read: first_word(&mark),
                matter: t.num(r, "p1750"), source: None, class: Class::NotCovered, why: "1750 is not in DS 140".into(), snap: String::new(), old: None, pre_mend: None });
            let m = t.num(r, "p1900");
            let mut it = Item { file: "prices.csv", row: sym.clone(), prop: "p1900".into(), src, read: first_word(&mark),
                matter: m, source: None, class: Class::NotCovered, why: String::new(), snap: String::new(), old: None, pre_mend: None };
            if let (Some((v, l)), Some(pig)) = (val.get(&sym), pig) {
                it.snap = format!("ds140.csv:{l}");
                let s = v / pig;
                it.source = Some(s);
                if sym == "Fe" {
                    it.class = Class::NotComparable;
                    it.why = "pig iron is the unit".into();
                } else {
                    it.class = m.map(|mv| classify(mv, s, 0.0, 0.0)).unwrap_or(Class::NotComparable);
                    if let Some(o) = olds.get("p1900").and_then(|v| v.parse::<f64>().ok()) {
                        it.old = Some((o, classify(o, s, 0.0, 0.0)));
                    }
                }
            }
            items.push(it);
        }
        // history.csv's head: its 1900 dollar figures, beside DS 140's, as lines and not a rate
        let h = read("history.csv")?;
        let head: String = h.lines().filter(|l| l.starts_with('#')).map(|l| l.trim_start_matches('#').trim()).collect::<Vec<_>>().join(" ");
        let p1900 = head.find("P1900").map(|i| &head[i..]).unwrap_or("");
        // the head's unit, a tonne of it: a long ton 1.0160469 t; a pound 0.45359237 kg; a troy ounce 31.1034768 g
        let figures = [
            ("Fe", "pig iron", num_after(p1900, "pig iron"), 1.0 / 1.016_046_9, "dollars a long ton"),
            ("Cu", "copper", num_after(p1900, "copper").map(|c| c / 100.0), 1000.0 / 0.453_592_37, "cents a pound"),
            ("Sn", "tin", num_after(p1900, "tin").map(|c| c / 100.0), 1000.0 / 0.453_592_37, "cents a pound"),
            ("Ag", "silver", num_after(p1900, "silver").map(|c| c / 100.0), 1.0e6 / 31.103_476_8, "cents a troy ounce"),
            ("Au", "gold", num_after(p1900, "gold"), 1.0e6 / 31.103_476_8, "dollars a troy ounce"),
        ];
        for (sym, name, v, per_t, unit) in figures {
            let ds = val.get(sym).map(|x| x.0);
            let raw = v.map(|x| if unit.starts_with("cents") { x * 100.0 } else { x });
            dollar_lines.push(match (v, ds) {
                (Some(v), Some(d)) => format!("- {name}: history.csv's head {} {unit} = {:.1} $/t; DS 140 {d} $/t; ratio {:.3}",
                    raw.unwrap(), v * per_t, v * per_t / d),
                _ => format!("- {name}: not found in history.csv's head or in DS 140"),
            });
        }
    }

    // ---- deposits
    {
        let text = read("deposits.toml")?;
        let df: DepFile = toml::from_str(&text).map_err(|e| format!("deposits.toml: {e}"))?;
        // the old values, from each entry's comments ("# was ...")
        let mut old_ton: HashMap<String, f64> = HashMap::new();
        let mut old_min: HashMap<String, Vec<(String, f64)>> = HashMap::new();
        for chunk in text.split("[[deposit]]").skip(1) {
            let name = chunk.lines().find_map(|l| l.trim().strip_prefix("name = \"").and_then(|s| s.strip_suffix('"'))).unwrap_or("").to_string();
            for l in chunk.lines() {
                if let Some((field, c)) = l.split_once("# was ") {
                    if field.trim_start().starts_with("tonnage_mt") {
                        if let Ok(v) = c.trim().parse() {
                            old_ton.insert(name.clone(), v);
                        }
                    } else if field.trim_start().starts_with("minerals") {
                        let pairs = c.split(',').filter_map(|p| {
                            let t: Vec<&str> = p.split_whitespace().collect();
                            if t.len() == 2 { t[1].parse().ok().map(|v| (t[0].to_string(), v)) } else { None }
                        }).collect();
                        old_min.insert(name.clone(), pairs);
                    }
                }
            }
        }
        let ofr = &snaps["ofr93_280.csv"];
        let mut by: HashMap<String, (usize, Vec<String>)> = HashMap::new();
        for (l, r) in &ofr.rows {
            by.insert(ofr.get(r, "matter").to_string(), (*l, r.clone()));
        }
        for d in &df.deposit {
            let mark = d.read.clone();
            let src = vec![d.src.clone()];
            let key = d.name.replace(',', ";");
            let hit = by.get(&key);
            let mut ton = Item { file: "deposits.toml", row: d.name.clone(), prop: "tonnage_mt".into(), src: src.clone(), read: first_word(&mark),
                matter: Some(d.tonnage_mt), source: None, class: Class::NotCovered, why: String::new(), snap: String::new(), old: None, pre_mend: None };
            let grade_m = grade_of(&d.minerals, &min_formula, &el, &d.element);
            let mut gr = Item { file: "deposits.toml", row: d.name.clone(), prop: "grade".into(), src, read: first_word(&mark),
                matter: None, source: None, class: Class::NotCovered, why: String::new(), snap: String::new(), old: None, pre_mend: None };
            if let Some((l, r)) = hit {
                let snap = format!("ofr93_280.csv:{l}");
                ton.snap = snap.clone();
                gr.snap = snap;
                if let Ok(s) = ofr.get(r, "tonnage_mt").parse::<f64>() {
                    ton.source = Some(s);
                    ton.class = classify(d.tonnage_mt, s, 0.0, 0.0);
                    if let Some(&o) = old_ton.get(&d.name) {
                        ton.old = Some((o, classify(o, s, 0.0, 0.0)));
                    }
                } else {
                    ton.class = Class::NotComparable;
                    ton.why = "unfetched".into();
                }
                let unit = ofr.get(r, "unit");
                let scale = if unit == "g/t" { 1.0e6 } else { 100.0 };
                let to_unit = |g: f64| g * scale;
                match (ofr.get(r, "grade").parse::<f64>(), ofr.get(r, "factor").parse::<f64>(), grade_m) {
                    (Ok(g), Ok(f), Some(gm)) => {
                        let s = g * f;
                        gr.source = Some(s);
                        gr.matter = Some(to_unit(gm));
                        gr.class = classify(to_unit(gm), s, 0.0, 0.0);
                        let old = if first_word(&mark) == "held" {
                            // the held reading: value=minerals:NAME:FRACTION
                            mark_field(&mark, "value").and_then(|v| v.strip_prefix("minerals:")).and_then(|v| v.split_once(':'))
                                .and_then(|(n, w)| w.parse::<f64>().ok().map(|w| vec![(n.to_string(), w)]))
                        } else {
                            old_min.get(&d.name).cloned()
                        };
                        if let Some(changes) = old {
                            let mut mins = d.minerals.clone();
                            for (n, w) in changes {
                                if let Some(x) = mins.iter_mut().find(|x| x.0 == n) {
                                    x.1 = w;
                                }
                            }
                            if let Some(og) = grade_of(&mins, &min_formula, &el, &d.element) {
                                gr.old = Some((to_unit(og), classify(to_unit(og), s, 0.0, 0.0)));
                            }
                        }
                    }
                    _ => {
                        gr.class = Class::NotComparable;
                        gr.why = "the source's grade is not of the chief element".into();
                    }
                }
            }
            items.push(ton);
            items.push(gr);
        }
    }

    // ---- rows in each table, and rows covered
    for f in FILES {
        let mut rows: BTreeMap<&str, bool> = BTreeMap::new();
        for it in items.iter().filter(|i| i.file == f) {
            *rows.entry(it.row.as_str()).or_insert(false) |= it.class != Class::NotCovered;
        }
        if f == "minerals.csv" {
            for fi in &formulas_out {
                *rows.entry(fi.row.as_str()).or_insert(false) |= fi.source.is_some();
            }
        }
        rows_count.insert(f, (rows.len(), rows.values().filter(|&&c| c).count()));
    }

    // ---- the text
    let mut t = String::new();
    let _ = writeln!(t, "# Matter's tables against open data\n");
    let _ = writeln!(t, "Snapshots (data/open/), each with its source, licence and the day fetched:\n");
    for (s, h) in &heads {
        let get = |k: &str| h.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.as_str()).unwrap_or("MISSING");
        let src = get("source");
        let short: String = src.chars().take(90).collect();
        let _ = writeln!(t, "- {s}: fetched {}; {}{}", get("fetched"), short, if src.chars().count() > 90 { "..." } else { "" });
    }
    let _ = writeln!(t, "\n## Rows covered\n\n| table | rows | covered | not covered |\n|---|---|---|---|");
    for (f, (n, c)) in &rows_count {
        let _ = writeln!(t, "| {f} | {n} | {c} | {} |", n - c);
    }
    for (f, why) in NOT_IN_SCOPE {
        let n = read(f).map(|x| if f.ends_with(".csv") {
            Table::parse(&x).rows.len()
        } else {
            x.lines().filter(|l| l.trim_start().starts_with("[[")).count()
        }).unwrap_or(0);
        let _ = writeln!(t, "| {f} | {n} | not in scope: {why} | |");
    }

    let _ = writeln!(t, "\n## By table and property\n\n{}", table_head("table, property"));
    let mut by_prop: BTreeMap<(usize, String), Counts> = BTreeMap::new();
    for it in &items {
        let fi = FILES.iter().position(|f| *f == it.file).unwrap();
        by_prop.entry((fi, it.prop.clone())).or_default().add(it.class);
    }
    for ((fi, p), c) in &by_prop {
        let _ = writeln!(t, "{}", c.line(&format!("{} {p}", FILES[*fi])));
    }
    let mut by_file: BTreeMap<usize, Counts> = BTreeMap::new();
    for it in &items {
        by_file.entry(FILES.iter().position(|f| *f == it.file).unwrap()).or_default().add(it.class);
    }
    let mut all = Counts::default();
    for it in &items {
        all.add(it.class);
    }
    let _ = writeln!(t, "\n## By table\n\n{}", table_head("table"));
    for (fi, c) in &by_file {
        let _ = writeln!(t, "{}", c.line(FILES[*fi]));
    }
    let _ = writeln!(t, "{}", all.line("all five"));

    let _ = writeln!(t, "\n## By source code (a row with several codes counts under each; ~ kept apart)\n\n{}", table_head("table, code"));
    let mut by_code: BTreeMap<(usize, String), Counts> = BTreeMap::new();
    for it in &items {
        let fi = FILES.iter().position(|f| *f == it.file).unwrap();
        for c in &it.src {
            by_code.entry((fi, c.clone())).or_default().add(it.class);
        }
    }
    for ((fi, c), n) in &by_code {
        let _ = writeln!(t, "{}", n.line(&format!("{} {c}", FILES[*fi])));
    }

    let _ = writeln!(t, "\n## By read mark (the sceptics' sample against a second witness)\n\n{}", table_head("read mark"));
    let mut by_mark: BTreeMap<String, Counts> = BTreeMap::new();
    let mut by_file_mark: BTreeMap<(usize, String), Counts> = BTreeMap::new();
    for it in &items {
        let fi = FILES.iter().position(|f| *f == it.file).unwrap();
        by_mark.entry(it.read.clone()).or_default().add(it.class);
        by_file_mark.entry((fi, it.read.clone())).or_default().add(it.class);
    }
    for (m, c) in &by_mark {
        let _ = writeln!(t, "{}", c.line(m));
    }
    let _ = writeln!(t, "\n{}", table_head("table, read mark"));
    for ((fi, m), c) in &by_file_mark {
        let _ = writeln!(t, "{}", c.line(&format!("{} {m}", FILES[*fi])));
    }

    // corrected and held: the old value beside the new
    let _ = writeln!(t, "\n## Corrected and held cells: the table's value and the old one (or the held reading), against the same source\n");
    let mut new_c = Counts::default();
    let mut old_c = Counts::default();
    let _ = writeln!(t, "| table | row | property | mark | source | table now | class | old or held | class |\n|---|---|---|---|---|---|---|---|---|");
    for it in items.iter().filter(|i| i.old.is_some()) {
        let (o, oc) = it.old.unwrap();
        new_c.add(it.class);
        old_c.add(oc);
        let _ = writeln!(t, "| {} | {} | {} | {} | {} | {} | {:?} | {} | {:?} |", it.file, it.row, it.prop, it.read, g(it.source), g(it.matter), it.class, g(Some(o)), oc);
    }
    let _ = writeln!(t, "\nOn the table's values now: {} within 1%, {} within 1 to 5%, {} beyond, of {}. On the old values: {} within 1%, {} within 1 to 5%, {} beyond.",
        new_c.w1, new_c.w5, new_c.beyond, new_c.compared(), old_c.w1, old_c.w5, old_c.beyond);
    let held: Vec<&Item> = items.iter().filter(|i| i.read == "held").collect();
    let _ = writeln!(t, "\nThe held rows: {}.", if held.is_empty() { "none".to_string() } else {
        let mut v: Vec<String> = held.iter().map(|i| format!("{} {} {}: {:?}{}", i.file, i.row, i.prop, i.class,
            if i.class == Class::NotCovered { " (no snapshot holds it)" } else { "" })).collect();
        v.dedup();
        v.join("; ")
    });
    for fi in formulas_out.iter().filter(|f| f.read == "held" || f.read == "corrected") {
        let _ = writeln!(t, "- formula of {} ({}): table {} -> {}; old or held {}",
            fi.row, fi.read, fi.matter, match fi.same { Some(true) => "same major elements", Some(false) => "major elements differ", None => "not covered" },
            match &fi.old_same { Some((f, true)) => format!("{f}: same"), Some((f, false)) => format!("{f}: differ"), None => "not compared".into() });
    }

    // formulas, apart
    let fs = formulas_out.iter().filter(|f| f.same == Some(true)).count();
    let fd = formulas_out.iter().filter(|f| f.same == Some(false)).count();
    let fc = formulas_out.iter().filter(|f| f.source.is_some()).count();
    let _ = writeln!(t, "\n## Minerals' formulas, by major elements (apart, not in a rate)\n\n{} rows; covered {}; same major elements {}; differ {}; not parsed {}.",
        formulas_out.len(), fc, fs, fd, fc - fs - fd);
    let _ = writeln!(t, "\nThose that differ (the table's formula; Wikidata's):");
    for f in formulas_out.iter().filter(|f| f.same == Some(false)) {
        let _ = writeln!(t, "- {} [{}]: {} ; {} ({})", f.row, f.read, f.matter, f.source.as_deref().unwrap_or(""), f.snap);
    }

    // prices' dollars
    let _ = writeln!(t, "\n## The 1900 dollar figures of history.csv's head, beside DS 140's (lines, not a rate)\n");
    for l in &dollar_lines {
        let _ = writeln!(t, "{l}");
    }

    // disagreements
    let mut bad: Vec<&Item> = items.iter().filter(|i| i.class == Class::Beyond).collect();
    let dev = |i: &Item| (i.matter.unwrap() - i.source.unwrap()).abs() / i.source.unwrap().abs().max(1e-300);
    bad.sort_by(|a, b| dev(b).partial_cmp(&dev(a)).unwrap().then(a.file.cmp(b.file)).then(a.row.cmp(&b.row)));
    let _ = writeln!(t, "\n## Cells beyond 5 per cent: {} (worst first)\n", bad.len());
    let _ = writeln!(t, "| table | row | property | table's value | source's | off by | read mark | snapshot line |\n|---|---|---|---|---|---|---|---|");
    let mut csv = String::from("file,row,property,matter,source,off_by,read,snapshot\n");
    for i in &bad {
        let _ = writeln!(t, "| {} | {} | {} | {} | {} | {:.0}% | {} | {} |", i.file, i.row, i.prop, g(i.matter), g(i.source), 100.0 * dev(i), i.read, i.snap);
        let _ = writeln!(csv, "{},{},{},{},{},{:.4},{},{}", i.file, i.row.replace(',', ";"), i.prop, g(i.matter), g(i.source), dev(i), i.read, i.snap);
    }
    let mut nc: BTreeMap<(String, String), usize> = BTreeMap::new();
    for i in items.iter().filter(|i| i.class == Class::NotComparable) {
        *nc.entry((format!("{} {}", i.file, i.prop), i.why.clone())).or_default() += 1;
    }
    let _ = writeln!(t, "\n## Not comparable, by reason\n");
    for ((k, why), n) in &nc {
        let _ = writeln!(t, "- {k}: {why}: {n}");
    }
    let _ = writeln!(t, "\n## Mends made after the first run\n");
    let moved: Vec<&Item> = items.iter().filter(|i| i.pre_mend.is_some()).collect();
    if moved.is_empty() {
        let _ = writeln!(t, "None.");
    } else {
        let _ = writeln!(t, "Mend 1 (a reason of state): Wikidata's entropy of the diatomic gases is the atom's gas's, so those cells are not comparable. The cells it moved:\n");
        for i in &moved {
            let _ = writeln!(t, "- {} {} {}: table {} (per atom), Wikidata halved {}: {:?} before, {:?} after", i.file, i.row, i.prop, g(i.matter), g(i.source), i.pre_mend.unwrap(), i.class);
        }
        let props: BTreeSet<(&str, &str)> = moved.iter().map(|i| (i.file, i.prop.as_str())).collect();
        for (f, p) in props {
            let mut before = Counts::default();
            let mut after = Counts::default();
            for i in items.iter().filter(|i| i.file == f && i.prop == p) {
                before.add(i.pre_mend.unwrap_or(i.class));
                after.add(i.class);
            }
            let _ = writeln!(t, "\n{}\n{}\n{}", table_head("before and after"), before.line(&format!("{f} {p}, before")), after.line(&format!("{f} {p}, after")));
        }
        let mut before = Counts::default();
        for i in &items {
            before.add(i.pre_mend.unwrap_or(i.class));
        }
        let _ = writeln!(t, "{}\n{}", before.line("all five, before"), all.line("all five, after"));
    }

    if let Some(dir) = &out_dir {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("open_check.md"), &t).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("open_check_disagree.csv"), &csv).map_err(|e| e.to_string())?;
    }
    if let Some(dir) = &shots {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        picture(&by_prop).save(&dir.join("open_check.png")).map_err(|e| e.to_string())?;
    }
    Ok(Check { text: t, items, formulas: formulas_out, rows: rows_count, heads, disagree_csv: csv })
}

fn g(v: Option<f64>) -> String {
    match v {
        None => "-".into(),
        Some(x) if x != 0.0 && (x.abs() >= 1e6 || x.abs() < 1e-3) => format!("{x:.3e}"),
        Some(x) => format!("{}", (x * 1e4).round() / 1e4),
    }
}

/// For each table and property, a bar split into within 1 per cent, 1 to 5, beyond, not
/// comparable and not covered.
fn picture(by: &BTreeMap<(usize, String), Counts>) -> Image {
    let (lw, bw, rowh, top) = (380usize, 760usize, 30usize, 90usize);
    let w = lw + bw + 40;
    let h = top + by.len() * rowh + 70;
    let mut im = Image::new(w, h, [252, 250, 245]);
    let ink = [40, 40, 40];
    im.text(16, 16, "MATTER'S TABLES AGAINST OPEN DATA: CELLS BY TABLE AND PROPERTY", 3, ink);
    let cols: [([u8; 3], &str); 5] = [([46, 139, 87], "WITHIN 1%"), ([160, 205, 120], "1 TO 5%"), ([214, 69, 65], "BEYOND 5%"),
        ([150, 160, 185], "NOT COMPARABLE"), ([222, 220, 214], "NOT COVERED")];
    let mut x = 16usize;
    for (c, l) in cols {
        im.rect(x as i64, 50, x as i64 + 18, 68, c);
        im.text(x + 24, 55, l, 2, ink);
        x += 24 + Image::text_w(l, 2) + 30;
    }
    for (k, ((fi, p), c)) in by.iter().enumerate() {
        let y = top + k * rowh;
        let label = format!("{} {}", FILES[*fi].split('.').next().unwrap(), p);
        im.text(16, y + 8, &label, 2, ink);
        let parts = [c.w1, c.w5, c.beyond, c.nc, c.uncovered];
        let mut x0 = lw as f64;
        for (i, n) in parts.iter().enumerate() {
            let x1 = x0 + bw as f64 * *n as f64 / c.cells.max(1) as f64;
            im.rect(x0.round() as i64, (y + 3) as i64, x1.round() as i64, (y + rowh - 5) as i64, cols[i].0);
            x0 = x1;
        }
        im.text(lw + bw + 6, y + 8, &format!("{}", c.cells), 2, ink);
    }
    im.text(16, h - 40, "EACH BAR IS ONE PROPERTY OF ONE TABLE - THE NUMBER AT ITS END IS THE TABLE'S ROWS", 2, ink);
    im
}

#[allow(dead_code)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(c) => print!("{}", c.text),
        Err(e) => {
            eprintln!("open_check: {e}");
            std::process::exit(1);
        }
    }
}
