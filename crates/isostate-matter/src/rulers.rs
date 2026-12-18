//! History's rulers for matter (docs/designs/matter-rulers.md at v0.6.0): the table `data/rulers.toml`, each line
//! read from a source opened on 11 December 2026 or marked unchecked or estimated, and the measures of a
//! run that each line is set against.
//!
//! Rulers are never targets. A ratio of matter's figure to history's says how far the two are apart,
//! and a gap with a cause one can name is a finding, not a fault to be closed by a rule.
//!
//! Only lines whose status is "read" are ever set beside matter. Estimated and unchecked lines are
//! printed as such. The lines of working time ("working time") are rulers of their own: every
//! conversion of a source's days into hours names one, and `working_month_britain` is the one reader
//! of Britain's working month (matter's own month is 208 hours, `haul::HOURS_A_MONTH`).
//!
//! The measures (`Measures`) copy the arithmetic of the history example's `summarise` without changing
//! it (iron, steel, copper and aluminium a head, the charcoal and hull shares, the energy shares and GJ
//! a head), so that the report and `examples/rulers.rs` print the same numbers; the example checks the
//! two agree at every decade it reports.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::history::{self, Solve};
use crate::menu::Menu;
use crate::principles::{self, Principles};
use crate::solve::Prices;
use crate::worlds::Setup;

/// A source that gives rulers. No mend reads a rate from one of these (the route's rule 5).
#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub id: String,
    pub author: String,
    pub title: String,
    pub year: String,
    #[serde(default)]
    pub place: String,
    pub url: String,
    /// the date it was opened and read, YYYY-MM-DD
    pub read: String,
}

/// One point of a ruler: its year, its value in the ruler's `unit`, and where it was read.
#[derive(Clone, Debug, Deserialize)]
pub struct Point {
    pub year: i32,
    pub value: f64,
    /// the source's id
    pub source: String,
    /// further sources the point's arithmetic takes a number from (the people, for a figure a head)
    #[serde(default)]
    pub also: Vec<String>,
    /// the table, page or row
    pub at: String,
    /// the arithmetic from the source's numbers to `value`, where there is any
    #[serde(default)]
    pub note: String,
    /// the year of the working-day line the conversion uses, where it is not the point's own
    #[serde(default)]
    pub day_year: Option<i32>,
}

/// A line of history.
#[derive(Clone, Debug, Deserialize)]
pub struct Ruler {
    pub key: String,
    pub name: String,
    /// its family: coal, working time, metals, ships, energy, energy mix, prices, bridge
    pub kind: String,
    pub unit: String,
    pub compared_unit: String,
    /// from `unit` to `compared_unit`, by definition (a long or short ton to the tonne)
    #[serde(default = "one")]
    pub factor: f64,
    #[serde(default)]
    pub factor_note: String,
    /// a line of working time whose hours (at the point's year or `day_year`) turn days into hours
    #[serde(default)]
    pub working_day: String,
    pub region: String,
    pub definition: String,
    /// matter's measure it is set against (`Measures::get`); empty for working time
    #[serde(default)]
    pub measure: String,
    /// the difference between history's definition and matter's measure
    #[serde(default)]
    pub difference: String,
    /// read, estimated or unchecked
    pub status: String,
    /// for estimated and unchecked lines: because ...
    #[serde(default)]
    pub why: String,
    /// the bridge's good (examples/core_bridge.rs) this line gives history's hours a unit for, if any
    #[serde(default)]
    pub bridge_good: String,
    #[serde(default)]
    pub point: Vec<Point>,
}

fn one() -> f64 {
    1.0
}

/// The whole table.
#[derive(Clone, Debug, Deserialize)]
pub struct Table {
    pub source: Vec<Source>,
    pub ruler: Vec<Ruler>,
}

impl Table {
    pub fn parse(text: &str) -> Result<Table, String> {
        toml::from_str(text).map_err(|e| format!("rulers.toml: {e}"))
    }
    pub fn source(&self, id: &str) -> Option<&Source> {
        self.source.iter().find(|s| s.id == id)
    }
    pub fn ruler(&self, key: &str) -> Option<&Ruler> {
        self.ruler.iter().find(|r| r.key == key)
    }
    /// The lines that are read, in the table's order.
    pub fn read(&self) -> Vec<&Ruler> {
        self.ruler.iter().filter(|r| r.is_read()).collect()
    }
}

/// The table, read at compile time as the crate's other tables are.
pub fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| Table::parse(include_str!("../data/rulers.toml")).unwrap_or_else(|e| panic!("{e}")))
}

impl Ruler {
    pub fn is_read(&self) -> bool {
        self.status == "read"
    }
    /// Set beside one of matter's measures (read, with a measure).
    pub fn is_compared(&self) -> bool {
        self.is_read() && !self.measure.is_empty()
    }
    /// A point in `compared_unit`: its value times the factor and, where the ruler names a line of
    /// working time, that line's hours at the point's year (or `day_year`).
    pub fn compared(&self, p: &Point) -> f64 {
        let mut v = p.value * self.factor;
        if !self.working_day.is_empty() {
            let y = p.day_year.unwrap_or(p.year);
            v *= hours_on(&self.working_day, y as f64).unwrap_or(f64::NAN);
        }
        v
    }
    /// Every point as (year, value in `compared_unit`).
    pub fn points(&self) -> Vec<(i32, f64)> {
        self.point.iter().map(|p| (p.year, self.compared(p))).collect()
    }
    /// The points' source ids, each once, in order.
    pub fn source_ids(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for p in &self.point {
            for s in std::iter::once(&p.source).chain(p.also.iter()) {
                if !v.contains(s) {
                    v.push(s.clone());
                }
            }
        }
        v
    }
}

/// A line's value at a year, straight between its points and flat past its ends (its own unit times
/// its factor; a line of working time names no further line).
pub fn hours_on(key: &str, year: f64) -> Option<f64> {
    let r = table().ruler(key)?;
    let pts: Vec<(f64, f64)> = r.point.iter().map(|p| (p.year as f64, p.value * r.factor)).collect();
    if pts.is_empty() {
        return None;
    }
    if year <= pts[0].0 {
        return Some(pts[0].1);
    }
    for w in pts.windows(2) {
        if year <= w[1].0 {
            let t = (year - w[0].0) / (w[1].0 - w[0].0);
            return Some(w[0].1 + t * (w[1].1 - w[0].1));
        }
    }
    Some(pts[pts.len() - 1].1)
}

/// Britain's working month, hours: a twelfth of a man's working year in England (`year_england`,
/// witnesses' accounts, 1760 to 1830) and of a full-time worker's year in the United Kingdom
/// (`year_uk`, 1870 to 2000), straight between 1830 and 1870 where neither has a point, flat before
/// 1760 and after 2000. The stable reader for matter-labour; matter's own month is 208 hours.
pub fn working_month_britain(year: i32) -> f64 {
    let y = year as f64;
    let a = if year <= 1830 {
        hours_on("year_england", y)
    } else if year >= 1870 {
        hours_on("year_uk", y)
    } else {
        let (h0, h1) = (hours_on("year_england", 1830.0), hours_on("year_uk", 1870.0));
        match (h0, h1) {
            (Some(a), Some(b)) => Some(a + (y - 1830.0) / 40.0 * (b - a)),
            _ => None,
        }
    };
    a.map(|h| h / 12.0).unwrap_or(f64::NAN)
}

/// History's hours a tonne for one of the bridge's goods near a year: of the read lines marked with
/// that `bridge_good`, the point nearest the year within fifteen years (a tie goes to the line first in
/// the table). (hours a tonne, the line's key, the point's year); None where no line is near.
pub fn bridge_hours(good: &str, year: i32) -> Option<(f64, String, i32)> {
    let mut best: Option<(i32, f64, String, i32)> = None;
    for r in table().ruler.iter().filter(|r| r.is_read() && r.bridge_good == good && r.compared_unit == "h/t") {
        for p in &r.point {
            let gap = (p.year - year).abs();
            if gap <= 15 && best.as_ref().is_none_or(|b| gap < b.0) {
                best = Some((gap, r.compared(p), r.key.clone(), p.year));
            }
        }
    }
    best.map(|b| (b.1, b.2, b.3))
}

/// The decade of a run nearest a ruler's year, within ten years (a tie goes to the earlier decade).
pub fn nearest(years: &[i32], y: i32) -> Option<usize> {
    let mut best: Option<(usize, i32)> = None;
    for (j, &d) in years.iter().enumerate() {
        let gap = (d - y).abs();
        if gap <= 10 && best.is_none_or(|b| gap < b.1) {
            best = Some((j, gap));
        }
    }
    best.map(|b| b.0)
}

// ------------------------------------------------------------------------------------------ matter's measures

/// Matter's measures in one decade of a run, each set against the rulers that name it.
#[derive(Clone, Debug, Default)]
pub struct Measures {
    pub year: i32,
    /// steel, copper, aluminium, iron (cast and wrought), kg a head, as the history example's `metals`
    pub steel_kg: f64,
    pub copper_kg: f64,
    pub aluminium_kg: f64,
    pub iron_kg: f64,
    pub charcoal_iron_share: f64,
    pub iron_hull_share: f64,
    /// energy at its first conversion, GJ a head, and each source's share of it
    pub energy_gj: f64,
    pub energy: BTreeMap<&'static str, f64>,
    /// bituminous coal as mined: the chosen row's own hours a tonne, and the whole chain's (the price,
    /// rents in), h/t
    pub coal_hours_row: f64,
    pub coal_hours_chain: f64,
    /// energy as history counts it (`history::energy_as_history`, docs/designs/matter-energy-count.md at v0.6.0), GJ a head: the primary
    /// fuels drawn at their heating value, food and fodder at their heat, water and wind at their input, primary electricity;
    /// and each carrier's share of it (coal, wood and peat, oil, gas, food, fodder, water, wind, primary electricity)
    pub energy_hist_gj: f64,
    pub hist: BTreeMap<&'static str, f64>,
    /// the primary fuels drawn and the fuel burnt (`history::fuel_by_source`), at their heating value, GJ a head, and each
    /// source's share of each (coal, wood and peat, oil, gas; burnt also hydrogen and other fuel)
    pub fuel_drawn_gj: f64,
    pub drawn: BTreeMap<&'static str, f64>,
    pub fuel_burnt_gj: f64,
    pub burnt: BTreeMap<&'static str, f64>,
    /// the horses' hay, kg a head (in the fodder at its heat)
    pub hay_kg: f64,
}

impl Measures {
    /// A measure by the name a ruler gives it.
    pub fn get(&self, name: &str) -> Option<f64> {
        let e = |k: &str| self.energy.get(k).copied().unwrap_or(0.0);
        let fuels = e("coal") + e("wood and peat") + e("oil") + e("gas");
        let of_fuels = |k: &str| if fuels > 0.0 { e(k) / fuels } else { f64::NAN };
        let share = |m: &BTreeMap<&'static str, f64>, k: &str| if m.is_empty() { f64::NAN } else { m.get(k).copied().unwrap_or(0.0) };
        let h = |k: &str| share(&self.hist, k);
        let dr = |k: &str| share(&self.drawn, k);
        let bu = |k: &str| share(&self.burnt, k);
        Some(match name {
            "steel_kg" => self.steel_kg,
            "iron_steel_kg" => self.steel_kg + self.iron_kg,
            "copper_kg" => self.copper_kg,
            "aluminium_kg" => self.aluminium_kg,
            "charcoal_iron_share" => self.charcoal_iron_share,
            "iron_hull_share" => self.iron_hull_share,
            "energy_gj" => self.energy_gj,
            "coal_share" => e("coal"),
            "oil_share" => e("oil"),
            "muscle_share" => e("muscle"),
            "coal_share_of_fuels" => of_fuels("coal"),
            "wood_share_of_fuels" => of_fuels("wood and peat"),
            "oil_share_of_fuels" => of_fuels("oil"),
            "coal_hours_row" => self.coal_hours_row,
            "coal_hours_chain" => self.coal_hours_chain,
            "energy_hist_gj" => self.energy_hist_gj,
            "coal_share_hist" => h("coal"),
            "wood_share_hist" => h("wood and peat"),
            "oil_share_hist" => h("oil"),
            "gas_share_hist" => h("gas"),
            "food_share_hist" => h("food"),
            "fodder_share_hist" => h("fodder"),
            "muscle_share_hist" => h("food") + h("fodder"),
            "water_share_hist" => h("water"),
            "wind_share_hist" => h("wind"),
            "elec_share_hist" => h("primary electricity"),
            "fuel_drawn_gj" => self.fuel_drawn_gj,
            "coal_share_of_drawn" => dr("coal"),
            "wood_share_of_drawn" => dr("wood and peat"),
            "oil_share_of_drawn" => dr("oil"),
            "gas_share_of_drawn" => dr("gas"),
            "fuel_burnt_gj" => self.fuel_burnt_gj,
            "coal_share_of_burnt" => bu("coal"),
            "wood_share_of_burnt" => bu("wood and peat"),
            "oil_share_of_burnt" => bu("oil"),
            "gas_share_of_burnt" => bu("gas"),
            "hay_kg" => self.hay_kg,
            _ => return None,
        })
    }
}

/// The measures every ruler can name, for the tests.
pub const MEASURES: [&str; 37] = ["steel_kg", "iron_steel_kg", "copper_kg", "aluminium_kg", "charcoal_iron_share", "iron_hull_share", "energy_gj",
    "coal_share", "oil_share", "muscle_share", "coal_share_of_fuels", "wood_share_of_fuels", "oil_share_of_fuels", "coal_hours_row", "coal_hours_chain",
    "energy_hist_gj", "coal_share_hist", "wood_share_hist", "oil_share_hist", "gas_share_hist", "food_share_hist", "fodder_share_hist", "muscle_share_hist",
    "water_share_hist", "wind_share_hist", "elec_share_hist", "fuel_drawn_gj", "coal_share_of_drawn", "wood_share_of_drawn", "oil_share_of_drawn",
    "gas_share_of_drawn", "fuel_burnt_gj", "coal_share_of_burnt", "wood_share_of_burnt", "oil_share_of_burnt", "gas_share_of_burnt", "hay_kg"];

/// The shares of a map of MJ by key: each over the map's total (empty where the total is nothing).
fn shares_of(m: &BTreeMap<&'static str, f64>) -> BTreeMap<&'static str, f64> {
    let t: f64 = m.values().sum();
    if t > 0.0 { m.iter().map(|(k, v)| (*k, v / t)).collect() } else { BTreeMap::new() }
}

/// Matter's good for coal: bituminous coal as mined, the ore the bridge's `counterpart` reads through
/// `shallow_typical` (the shallowest typical ore of the bituminous coal field).
pub fn coal_good(e: &Setup) -> Option<usize> {
    principles::shallow_typical(&e.d, "bituminous coal field").and_then(|i| e.m.good(&format!("ore:{i}")))
}

/// A good's hours a tonne at prices `p`: the chosen row's own hours over what it nets of the good, and
/// the whole chain's (the price). NaN where nothing makes it.
pub fn hours_a_tonne(m: &Menu, p: &Prices, g: usize) -> (f64, f64) {
    let chain = p.p[g] * 1000.0;
    let own = match p.best[g] {
        Some(r) => {
            let row = &m.rows[r];
            let net = row.out_of(g) - row.in_of(g);
            if net > 0.0 { row.hours() / net * 1000.0 } else { f64::NAN }
        }
        None => f64::NAN,
    };
    (own, if chain.is_finite() { chain } else { f64::NAN })
}

/// The measures of one decade's solve on a set-up world.
pub fn measures(e: &Setup, v: &Solve) -> Measures {
    let (m, pr) = (&e.m, &e.pr);
    let n = history::people(v.year);
    let used = history::materials_used(m, pr, &v.x);
    // the history example's summarise, :187-192, copied unchanged
    let g = |k: &str| used.get(k).copied().unwrap_or(0.0);
    let steel: f64 = used.iter().filter(|(k, _)| k.starts_with("steel_") || k.starts_with("wire_steel") || *k == "stainless" || *k == "tool_steel" || *k == "hss").map(|x| x.1).sum();
    let iron = g("cast_iron") + g("wrought_iron") + g("iron") + g("wire_iron") + g("wire_wrought_iron");
    let copper = g("copper") + g("wire_copper") + 0.65 * (g("brass") + g("wire_brass")) + 0.88 * (g("bronze") + g("wire_bronze"));
    let al = g("aluminium") + g("wire_aluminium") + 0.95 * (g("duralumin") + g("wire_duralumin"));
    let en = history::energy_by_source(m, &v.p, &v.x);
    let tot: f64 = en.values().sum();
    let (coal_row, coal_chain) = coal_good(e).map(|c| hours_a_tonne(m, &v.p, c)).unwrap_or((f64::NAN, f64::NAN));
    let hc = history::energy_as_history(m, &e.d, &v.p, &v.x);
    Measures {
        year: v.year,
        steel_kg: steel / n,
        copper_kg: copper / n,
        aluminium_kg: al / n,
        iron_kg: iron / n,
        charcoal_iron_share: charcoal_share(m, &v.x),
        iron_hull_share: hull_share(m, pr, &v.x),
        energy_gj: tot / n / 1000.0,
        energy: en.iter().map(|(k, x)| (*k, x / tot.max(1e-300))).collect(),
        coal_hours_row: coal_row,
        coal_hours_chain: coal_chain,
        energy_hist_gj: hc.total() / n / 1000.0,
        hist: shares_of(&hc.parts),
        fuel_drawn_gj: hc.fuel.drawn_total() / n / 1000.0,
        drawn: shares_of(&hc.fuel.drawn),
        fuel_burnt_gj: hc.fuel.burnt_total() / n / 1000.0,
        burnt: shares_of(&hc.fuel.burnt),
        hay_kg: hc.hay_kg / n,
    }
}

/// Of the carbon made for the furnaces (charcoal burnt from wood, coke from coal), the share that is
/// charcoal: the history example's `charcoal_share`, copied unchanged.
pub fn charcoal_share(m: &Menu, x: &[f64]) -> f64 {
    let Some(c) = m.good("el:C") else { return f64::NAN };
    let (mut charcoal, mut all) = (0.0, 0.0);
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 || (row.class != "charcoal" && row.class != "coke") {
            continue;
        }
        let q = row.out_of(c) * x[r];
        all += q;
        if row.class == "charcoal" {
            charcoal += q;
        }
    }
    if all > 0.0 { charcoal / all } else { f64::NAN }
}

/// Of the ships' hulls built (rows of the ship template), the share by mass of iron and steel: the
/// history example's `hull_share`, copied unchanged.
pub fn hull_share(m: &Menu, pr: &Principles, x: &[f64]) -> f64 {
    let (mut metal, mut all) = (0.0, 0.0);
    for (r, info) in &pr.info {
        if info.template != "ship" || x[*r] <= 0.0 {
            continue;
        }
        let Some(mi) = info.mat else { continue };
        let k = &pr.mats[mi].key;
        let q: f64 = m.rows[*r].ins.iter().filter(|i| i.0 == pr.mats[mi].good).map(|i| i.1).sum::<f64>() * x[*r];
        all += q;
        if k.contains("iron") || k.starts_with("steel") {
            metal += q;
        }
    }
    if all > 0.0 { metal / all } else { f64::NAN }
}
