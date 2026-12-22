//! The compile (docs/worlds/matter.md at v0.6.0): matter writes today's goods, land sectors and methods as a world the
//! game plays, in today's keys, beside a sidecar of what those keys cannot hold.
//!
//! Matter is read with its hand pass on and every other switch off, at 1750: each row's hours by class as
//! done by hand about 1750, or in its process's first years where it came later (`tasks::split`), at the
//! fees of matter's own 1750 step (`era::step_prices`, a cost recursion to its fixed point, never the linear
//! programme). Which of matter's rows stands for each of the game's methods and sectors, and which of
//! matter's goods for each of the game's goods, is the hand file's (`data/hand.toml`); where a row takes a
//! good that is none of the world's, that good's row is folded into the card, the one the hand file names or
//! else the cheapest by matter's own cost recursion (`solve::recursion`, Leontief's and Sraffa's sum).
//!
//! Everything here is a pure function of its inputs: matter's data, the hand file and the texts of the
//! game's content and tasks. The same inputs give the same bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Deserialize;

use crate::era::{self, Before, Carry, EraCtx};
use crate::menu::{Kind, Menu};
use crate::principles::Settings;
use crate::solve::{self, Joint};
use crate::tasks::{self, RowSplit};
use crate::{history, kinds, worlds};

// Shared with the small core program that measures the provisional world's sales.
mod fingerprint;
mod trade;
pub use trade::{Separation, Technique, Trade, Wares};

/// A hand-month, hours: 26 days of 8 (`haul::HOURS_A_MONTH`).
pub const HOURS_A_MONTH: f64 = 208.0;

/// The hectares of one of the core's squares, 2 km a side (`haul::CELL_KM`).
pub const SQUARE_HA: f64 = crate::haul::CELL_KM * crate::haul::CELL_KM * 100.0;

/// The hands a whole square is worked by at its row's own yield: the units a square gives a month, from the
/// farmland (hectares a year) a unit of the row takes with its folds, times the row's `h` hours a unit, in
/// hand-months. None where the row takes no farmland: its sector is then set at the game's measured hands
/// (`[measured.*]` in hand.toml). A land sector's A is set here (`land_card`, `export`), so that a hand on a
/// square worked as the row works it makes what the row says, and a hand spread thin over free land makes
/// more than that, by the land's share, not the other way round (first written on the branch crops-climate).
pub fn hands_a_square(acc: &Acc, h: f64) -> Option<f64> {
    let ha = acc.sites.get("farmland").copied().filter(|&ha| ha > 0.0)?;
    Some(SQUARE_HA / ha / 12.0 * h / HOURS_A_MONTH)
}

/// Card coefficient in worker-months. At initial skill A0 and usual
/// capacity K0 the works spends `hours` worker-hours per world unit.
pub fn labour_at_usual_size(hours: f64, a0: f64) -> f64 {
    hours / HOURS_A_MONTH * a0 / 1.8
}

/// Matter as the compile reads it: the world set up with the hand pass on and every other switch off, the
/// 1750 menu with its hand hours, each row's hours by class, and the step's prices.
pub struct Matter {
    pub e: worlds::Setup,
    pub settings: Settings,
    /// the menu at 1750 with the hand pass laid on it (a schedule row's labour is its classes' sum)
    pub hm: Menu,
    /// each row's hours by class at 1750, for one unit of the row's activity, with what they rest on
    pub split: Vec<RowSplit>,
    /// the 1750 step's prices through the year's menu (hours a unit of each good) and their best rows
    pub p: solve::Prices,
    /// pricings after the first, and whether the last moved no price by more than `era::STEP_TOL`
    pub rounds: usize,
    pub settled: bool,
    /// matter's rents, hours a unit of each site (farmland and town land only)
    pub rents: Vec<f64>,
    /// the know-how of 1750
    pub allowed_1750: Vec<bool>,
}

/// The world matter is read on: Earth, its generic endowment (`data/worlds/others/earth.toml`).
pub fn earth() -> worlds::WorldFile {
    worlds::load(&worlds::dir().join("others").join("earth.toml"))
}

impl Matter {
    /// Matter with its hand pass on, every other switch off, at 1750.
    pub fn new() -> Matter {
        let mut s = Settings::default();
        s.set("era.hand", 1.0).expect("the hand pass");
        let e = worlds::setup_with(&earth(), None, &s);
        let cap = history::capability(1750, &e.top);
        let at = era::step_prices(&e.m, &e.d, &e.pr, &cap);
        let (p, rounds, settled) = (at.p, at.rounds, at.settled);
        let rents = crate::principles::rents(&e.m, &s);
        // the year's menu and the split at the step's own prices, so that a schedule row's labour is its
        // classes' sum to the bit (the step's last menu was priced at the round before, within STEP_TOL)
        let before = Before { p: p.p.clone(), rent: rents.clone(), x: None };
        let carry = Carry::default();
        let cx = EraCtx { year: 1750, at_step: true, cap: &cap, d: &e.d, pr: &e.pr, s: &s.era, before: &before, carry: &carry };
        let of = kinds::of_menu(&e.m, &e.d, &e.pr);
        let split = tasks::split_with(&cx, &e.m, &of);
        let hm = era::menu_at(&e.m, &cx).into_owned();
        let allowed_1750 = hm.allowed(&cap);
        Matter { e, settings: s, hm, split, p, rounds, settled, rents, allowed_1750 }
    }

    pub fn m(&self) -> &Menu {
        &self.hm
    }

    /// A good's mass, kilograms a unit of it as the menu counts it (1 for a good counted in kilograms; 0 for
    /// an energy good or a good with no atoms).
    pub fn kg(&self, g: usize) -> f64 {
        let good = &self.hm.goods[g];
        good.atoms.iter().enumerate().map(|(e, n)| n * self.e.d.el.list.get(e).map_or(0.0, |x| x.mass) / 1000.0).sum()
    }

    /// The menu's key of a good (its name where it has no key).
    pub fn key(&self, g: usize) -> String {
        let mut ks: Vec<&String> = self.hm.index.iter().filter(|(_, v)| **v == g).map(|(k, _)| k).collect();
        ks.sort();
        ks.first().map(|k| k.to_string()).unwrap_or_else(|| self.hm.goods[g].name.clone())
    }

    /// A good by a hand file's key: a menu key (`nat:grain`, `prod:cloth`, `electricity`), `mat:KEY` (a
    /// material), `ore:DEPOSIT` (the deposit's shallowest typical ore, as `data/deposits.toml` names it) or
    /// `inv:KEY` (an invention's good).
    pub fn good(&self, key: &str) -> Option<usize> {
        if let Some(d) = key.strip_prefix("ore:") {
            if let Some(i) = crate::principles::shallow_typical(&self.e.d, d) {
                return self.hm.good(&format!("ore:{i}"));
            }
        }
        if let Some(k) = key.strip_prefix("mat:") {
            if let Some(mt) = self.e.pr.mat(k) {
                return Some(mt.good);
            }
        }
        if let Some(k) = key.strip_prefix("inv:") {
            return self.e.top.invention(k).map(|i| i.good);
        }
        self.hm.good(key)
    }

    /// A row by its exact name.
    pub fn row(&self, name: &str) -> Option<usize> {
        self.hm.rows.iter().position(|r| r.name == name)
    }

    /// The rows whose name holds `piece`: class, main good, its kilograms, hand hours a kilogram of the main,
    /// inputs and whether 1750 allows the row.
    pub fn list_rows(&self, piece: &str) -> String {
        let mut s = String::new();
        for (r, row) in self.hm.rows.iter().enumerate() {
            if !row.name.contains(piece) {
                continue;
            }
            let q = row.out_of(row.main);
            let ins: Vec<String> = row.ins.iter().map(|(g, a)| format!("{} {:.4}", self.key(*g), a / q.max(1e-300))).collect();
            let outs: Vec<String> = row.outs.iter().filter(|o| o.0 != row.main).map(|(g, a)| format!("{} {:.4}", self.key(*g), a / q.max(1e-300))).collect();
            let sites: Vec<String> = row.sites.iter().map(|(i, a)| format!("{} {:.3e}", self.hm.sites[*i].name, a / q.max(1e-300))).collect();
            let _ = writeln!(s, "{r:>6} [{}] {:?}\n       main {} ({:.3} kg a unit); a unit of main: hours {:.4} (written {:.4}), plant {:.4}; 1750 {}; price {:.4}{}\n       in: {}\n       also out: {}\n       sites: {}; keys {:?}",
                row.class, row.name, self.key(row.main), self.kg(row.main), row.labour / q.max(1e-300), self.e.m.rows[r].labour / q.max(1e-300), row.plant / q.max(1e-300),
                if self.allowed_1750[r] { "allowed" } else { "not yet" }, self.p.p[row.main], if self.p.best[row.main] == Some(r) { " (the best)" } else { "" },
                ins.join(", "), outs.join(", "), sites.join(", "), row.req.keys);
        }
        s
    }

    /// The goods whose key or name holds `piece`, with their mass a unit, price at 1750 and best row.
    pub fn list_goods(&self, piece: &str) -> String {
        let mut s = String::new();
        for (g, good) in self.hm.goods.iter().enumerate() {
            let k = self.key(g);
            if !k.contains(piece) && !good.name.contains(piece) {
                continue;
            }
            let best = self.p.best[g].map(|r| self.hm.rows[r].name.clone()).unwrap_or_default();
            let _ = writeln!(s, "{g:>6} {k} ({}): {:.3} kg a unit; 1750 price {:.4} h; best: {best}", good.name, self.kg(g), self.p.p[g]);
        }
        s
    }
}

impl Default for Matter {
    fn default() -> Matter {
        Matter::new()
    }
}


// ------------------------------------------------------------------------------------------------ the hand file

/// The hand file (`data/hand.toml`), as read.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hand {
    pub chosen: Chosen,
    #[serde(default)]
    pub good: BTreeMap<String, HandGood>,
    #[serde(default)]
    pub method: BTreeMap<String, HandMethod>,
    #[serde(default)]
    pub sector: BTreeMap<String, HandSector>,
    #[serde(default)]
    pub measured: BTreeMap<String, Measured>,
    #[serde(default)]
    pub trade: Vec<Trade>,
    #[serde(default)]
    pub technique: Vec<Technique>,
    /// Comparisons of the materials needed to build an existing works.
    #[serde(default)]
    pub plant_bill: Vec<PlantBill>,
    /// Matched comparison. Offer the extra trades, but leave the buyers'
    /// own bills as they were, with those processes still inside them.
    #[serde(default)]
    pub keep_folded: bool,
    /// Keep just these goods inside their buyers in a comparison of several trades.
    #[serde(default)]
    pub fold_good: Vec<String>,
    /// Methods whose material inputs stay at the amounts in the physical bill.
    #[serde(default)]
    pub fixed_inputs: Vec<String>,
    /// In an opening comparison, start goods without a known producer
    /// at the core's ceiling. Keep the price from the card as their base.
    #[serde(default)]
    pub open_dear: bool,
    /// Land goods costed by their sector's row alone, not by the diet their [good.NAME] names (the game's
    /// grain, once meat and milk have markets of their own: crates/isostate-matter/data/choices.toml).
    #[serde(default)]
    pub land_alone: Vec<String>,
}

/// An alternative plant for a named method. Weigh the plant in the goods
/// its builder buys. A part used up at each firing can also go into a
/// fixed recipe. Annual output measures capacity, independent of plant life.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantBill {
    pub method: String,
    pub row: String,
    pub annual_kg: f64,
    pub materials_kg: BTreeMap<String, f64>,
    /// Smallest complete first plant, in monthly units of the world's
    /// output good. Only used with works.whole_plant. Neither the usual
    /// size K0 nor the annual output used to price the bill implies it.
    #[serde(default)]
    pub min_capacity: Option<f64>,
    /// Additional material consumed in use, per kilogram of product.
    /// Ordinary wear on installed plant is still paid separately.
    #[serde(default)]
    pub renewal_kg_per_kg: BTreeMap<String, f64>,
    /// Breaking stone with hand tools instead of supplying power to a
    /// stamp mill. An estimate of the full working time per tonne.
    #[serde(default)]
    pub hand_breaking_h_t: Option<f64>,
    pub estimate: String,
    pub left_out: String,
    /// Whether its annual output is from memory, with no source opened: then it is no least works (`sourced_k0`)
    #[serde(default)]
    pub output_from_memory: bool,
}

impl PlantBill {
    fn mass(&self, game: &Game, name: &str) -> Result<f64, String> {
        game.unit_kg(name).filter(|kg| kg.is_finite() && *kg > 0.0)
            .ok_or_else(|| format!("plant_bill: {} needs a mass per unit for {name:?}", self.method))
    }

    fn add_renewal(&self, game: &Game, output: &str, fixed: bool, inputs: &mut BTreeMap<String, f64>) -> Result<(), String> {
        let err = |why: &str| format!("plant_bill: {} {why}", self.method);
        for (g, &kg) in &self.renewal_kg_per_kg {
            if !fixed {
                return Err(err("renewal needs fixed_inputs for this method"));
            }
            if g == output || !self.materials_kg.contains_key(g) {
                return Err(err(&format!("renewal needs a material in the plant other than its own product, got {g:?}")));
            }
            let extra = kg * self.mass(game, output)? / self.mass(game, g)?;
            let total = inputs.entry(g.clone()).or_default();
            if !extra.is_finite() || extra <= 0.0 || !(*total + extra).is_finite() {
                return Err(err(&format!("needs positive finite renewal of {g:?}")));
            }
            *total += extra;
        }
        Ok(())
    }

    fn capital(&self, game: &Game, output: &str) -> Result<BTreeMap<String, f64>, String> {
        let err = |why: &str| format!("plant_bill: {} {why}", self.method);
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if !positive(self.annual_kg) || self.materials_kg.is_empty()
            || [&self.estimate, &self.left_out].iter().any(|s| s.trim().is_empty() || s.chars().any(char::is_control))
        {
            return Err(err("needs annual output, materials, an estimate and its omissions"));
        }
        let annual = 12.0 * self.mass(game, output)?;
        if self.min_capacity.is_some_and(|k| !k.is_finite() || k <= 1e-9) {
            return Err(err("needs a finite min_capacity above 1e-9"));
        }
        let mut bill = BTreeMap::new();
        for (g, kg) in &self.materials_kg {
            let units = kg / self.mass(game, g)? * annual / self.annual_kg;
            if !positive(*kg) || !positive(units) {
                return Err(err(&format!("needs a positive finite amount of {g:?}")));
            }
            if self.min_capacity.is_some_and(|k| !positive(k * sig(units, 4))) {
                return Err(err(&format!("needs a positive finite delivery of {g:?} at min_capacity")));
            }
            bill.insert(g.clone(), units);
        }
        Ok(bill)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chosen {
    pub margin: f64,
    pub wage: f64,
    pub hurdle: f64,
    pub wear: f64,
    /// Air-dry tonnes of timber per hectare of fully stocked woodland.
    pub standing_timber_t_ha: Option<f64>,
    /// Places for all works ever founded in this world, including those since closed.
    pub works_capacity: Option<usize>,
    pub fold_depth: usize,
    #[serde(default)]
    pub decay_classes: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandGood {
    #[serde(default)]
    pub counterpart: Option<String>,
    #[serde(default)]
    pub also: Vec<String>,
    #[serde(default)]
    pub deposits: Vec<String>,
    #[serde(default)]
    pub per_unit: Option<f64>,
    /// a basket of data/diet.toml, by its key: the good's land sector is costed as that basket of matter's
    /// foods, not as its row's good alone
    #[serde(default)]
    pub diet: Option<String>,
    /// Delivered quotation in this world's money per unit, where it buys this good abroad.
    #[serde(default)]
    pub import_price: Option<f64>,
    pub why: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandMethod {
    #[serde(default)]
    pub row: Option<String>,
    /// Work on the kilogram of material made by this same works, before it sells the good.
    #[serde(default)]
    pub finish: Option<String>,
    #[serde(default)]
    pub keep: Option<String>,
    #[serde(default)]
    pub fold: BTreeMap<String, String>,
    #[serde(default)]
    pub count: BTreeMap<String, String>,
    #[serde(default)]
    pub main: Option<String>,
    #[serde(default)]
    pub heat_as: Option<String>,
    #[serde(default)]
    pub why: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandSector {
    pub row: String,
    pub why: String,
    /// Full local value in hours of wages a tonne, including the land and getting the good to a road.
    pub delivered_h_t: Option<f64>,
}

/// The game's own 1750 on one land sector, measured before the compile read it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measured {
    /// hands over the unit's land, the median over worked units
    pub l_over_lam: f64,
    /// the field, the median over worked units
    pub f: f64,
    /// sector_tfp's multiplier times the families' land boost, the median over worked units
    pub mult: f64,
    pub command: String,
    pub commit: String,
}

pub fn read_hand(text: &str) -> Result<Hand, String> {
    toml::from_str(text).map_err(|e| format!("data/hand.toml: {e}"))
}

// ------------------------------------------------------------------------------------------------ the diet

/// The staple food (data/diet.toml): the diet by period, with its sources, and the baskets of matter's foods a
/// unit of a world's food is costed as.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diet {
    pub source: Vec<DietSource>,
    pub period: Vec<Period>,
    pub basket: BTreeMap<String, Basket>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DietSource {
    pub id: String,
    pub author: String,
    pub title: String,
    pub year: String,
    pub place: String,
    pub url: String,
    pub read: String,
}

/// One period's diet: who ate it, its calories a head a day in all, and its parts.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Period {
    pub key: String,
    pub who: String,
    pub kcal: f64,
    pub source: String,
    pub at: String,
    pub parts: Vec<Food>,
}

/// A food or a group of foods of a period, calories a head a day.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Food {
    pub name: String,
    pub group: String,
    pub kcal: f64,
    pub at: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub why: Option<String>,
}

/// A basket: the period it is read from, the Mcal a kilogram of the unit's own food, the foods left out, the
/// rows named for goods met in its folds, and its parts.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Basket {
    pub period: String,
    pub unit_mcal_kg: f64,
    pub unit_why: String,
    #[serde(default)]
    pub left: Vec<Left>,
    #[serde(default)]
    pub fold: BTreeMap<String, String>,
    pub parts: Vec<BasketPart>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Left {
    pub name: String,
    pub why: String,
}

/// A part of a basket: the period's foods it holds, matter's good and row that stand for them, and that good's
/// Mcal a kilogram.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BasketPart {
    pub names: Vec<String>,
    pub good: String,
    pub mcal_kg: f64,
    pub row: String,
    #[serde(default)]
    pub status: Option<String>,
    pub why: String,
}

/// matter's data/diet.toml as it stands.
pub const DIET: &str = include_str!("../data/diet.toml");

pub fn read_diet(text: &str) -> Result<Diet, String> {
    let d: Diet = toml::from_str(text).map_err(|e| format!("data/diet.toml: {e}"))?;
    for b in d.basket.values() {
        if !d.period.iter().any(|p| p.key == b.period) {
            return Err(format!("data/diet.toml: a basket reads period {:?}, which is not there", b.period));
        }
    }
    Ok(d)
}

impl Diet {
    pub fn period(&self, key: &str) -> Option<&Period> {
        self.period.iter().find(|p| p.key == key)
    }

    /// Each part of basket `b` with its share of the basket's calories (the island's own foods among
    /// themselves), in the basket's order.
    pub fn shares(&self, b: &Basket) -> Result<Vec<(BasketPart, f64)>, String> {
        let p = self.period(&b.period).ok_or("no period")?;
        let kcal = |n: &String| p.parts.iter().find(|f| &f.name == n).map(|f| f.kcal).ok_or_else(|| format!("data/diet.toml: no food {n:?} in period {}", p.key));
        let mut out = Vec::new();
        for part in &b.parts {
            let mut k = 0.0;
            for n in &part.names {
                k += kcal(n)?;
            }
            out.push((part.clone(), k));
        }
        let tot: f64 = out.iter().map(|x| x.1).sum();
        if tot <= 0.0 {
            return Err("data/diet.toml: a basket of no calories".into());
        }
        Ok(out.into_iter().map(|(p, k)| (p, k / tot)).collect())
    }

    /// Each period's calories by group, in the order the groups are first met.
    pub fn groups(p: &Period) -> Vec<(String, f64)> {
        let mut out: Vec<(String, f64)> = Vec::new();
        for f in &p.parts {
            match out.iter_mut().find(|g| g.0 == f.group) {
                Some(g) => g.1 += f.kcal,
                None => out.push((f.group.clone(), f.kcal)),
            }
        }
        out
    }
}

// ------------------------------------------------------------------------------------------------ the game's content

/// A good of the game's content as played at stage 6, by name.
#[derive(Clone, Debug, Default)]
pub struct GGood {
    pub name: String,
    pub weight: f64,
    pub price: f64,
    pub unit_t: Option<f64>,
    pub no_mass: bool,
    /// This good already opens at the ceiling under the game's rules.
    pub opens_dear: bool,
    /// units of heat a unit, where it is a fuel (`[heat]`)
    pub heat: f64,
}

/// A method of the game's content as played at stage 6.
#[derive(Clone, Debug, Default)]
pub struct GMethod {
    pub name: String,
    pub output: String,
    pub inputs: BTreeMap<String, f64>,
    pub fixed_inputs: bool,
    pub heat: f64,
    pub labor: f64,
    pub capital: BTreeMap<String, f64>,
    pub min_capacity: f64,
    pub k0: f64,
    pub known: bool,
    pub a0: f64,
    pub target: Option<i64>,
}

/// A land sector of the game's content.
#[derive(Clone, Debug, Default)]
pub struct GSector {
    pub name: String,
    pub good: String,
    pub alpha: f64,
    pub a: f64,
}

/// The game's content as a run plays it at stage 6 under the game's rules: stage 0, the core's
/// `machines_content` (crates/isostate-core/src/content.rs), then stages 1 to 6 laid by name, entries for
/// `tree.causes` and `tasks.rungs` left out.
#[derive(Clone, Debug, Default)]
pub struct Game {
    pub goods: Vec<GGood>,
    pub methods: Vec<GMethod>,
    pub sectors: Vec<GSector>,
}

fn num(v: &toml::Value) -> Option<f64> {
    v.as_float().or(v.as_integer().map(|i| i as f64))
}

fn pairs(v: Option<&toml::Value>) -> Option<BTreeMap<String, f64>> {
    v.and_then(|t| t.as_table()).map(|t| t.iter().filter_map(|(k, x)| num(x).map(|f| (k.clone(), f))).collect())
}

/// The core's `MACHINES_PLANT_SCALE` and `MACHINES_STEEL_RAIL_WORTH` (content.rs), applied to stage 0.
const MACHINES_PLANT_SCALE: f64 = 0.3;
const MACHINES_STEEL_RAIL_WORTH: f64 = 3.0;

pub fn read_game(text: &str) -> Result<Game, String> {
    let v: toml::Value = toml::from_str(text).map_err(|e| format!("data/content.toml: {e}"))?;
    let stage = |t: &toml::Value| t.get("stage").and_then(|s| s.as_integer()).unwrap_or(0);
    let laid = |t: &toml::Value| stage(t) <= 6 && !t.get("causes").and_then(|x| x.as_bool()).unwrap_or(false) && !t.get("rungs").and_then(|x| x.as_bool()).unwrap_or(false);
    let mut g = Game::default();
    let heat: BTreeMap<String, f64> = pairs(v.get("heat")).unwrap_or_default();
    let mut goods: Vec<&toml::Value> = v["meta"]["goods"].as_array().ok_or("no goods")?.iter().filter(|t| laid(t)).collect();
    goods.sort_by_key(|t| stage(t));
    for t in goods {
        let name = t["name"].as_str().ok_or("a good with no name")?.to_string();
        let i = match g.goods.iter().position(|x| x.name == name) {
            Some(i) => i,
            None => {
                g.goods.push(GGood { name: name.clone(), ..GGood::default() });
                g.goods.len() - 1
            }
        };
        let x = &mut g.goods[i];
        if let Some(w) = t.get("weight").and_then(num) {
            x.weight = w;
        }
        if let Some(p) = t.get("price").and_then(num) {
            x.price = p;
        }
        if let Some(u) = t.get("unit_t").and_then(num) {
            x.unit_t = Some(u);
        }
        if t.get("no_mass").is_some() {
            x.no_mass = true;
        }
        if let Some(b) = t.get("opens_dear").and_then(|v| v.as_bool()) {
            x.opens_dear = b;
        }
        x.heat = heat.get(&name).copied().unwrap_or(0.0);
    }
    let mut sectors: Vec<&toml::Value> = v["sector"].as_array().ok_or("no sectors")?.iter().filter(|t| laid(t)).collect();
    sectors.sort_by_key(|t| stage(t));
    for t in sectors {
        let name = t["name"].as_str().ok_or("a sector with no name")?.to_string();
        let i = match g.sectors.iter().position(|x| x.name == name) {
            Some(i) => i,
            None => {
                g.sectors.push(GSector { name, ..GSector::default() });
                g.sectors.len() - 1
            }
        };
        let x = &mut g.sectors[i];
        if let Some(s) = t.get("good").and_then(|x| x.as_str()) {
            x.good = s.to_string();
        }
        if let Some(a) = t.get("alpha").and_then(num) {
            x.alpha = a;
        }
        if let Some(a) = t.get("A").and_then(num) {
            x.a = a;
        }
    }
    let mut methods: Vec<&toml::Value> = v["method"].as_array().ok_or("no methods")?.iter().filter(|t| laid(t)).collect();
    methods.sort_by_key(|t| stage(t));
    let mut machined = false;
    for t in methods {
        if stage(t) >= 1 && !machined {
            machines_content(&mut g);
            machined = true;
        }
        let name = t["name"].as_str().ok_or("a method with no name")?.to_string();
        let i = match g.methods.iter().position(|x| x.name == name) {
            Some(i) => i,
            None => {
                g.methods.push(GMethod { name, a0: 1.0, ..GMethod::default() });
                g.methods.len() - 1
            }
        };
        let x = &mut g.methods[i];
        if let Some(s) = t.get("output").and_then(|x| x.as_str()) {
            x.output = s.to_string();
        }
        if let Some(p) = pairs(t.get("inputs")) {
            x.inputs = p;
        }
        if let Some(b) = t.get("fixed_inputs").and_then(|x| x.as_bool()) {
            x.fixed_inputs = b;
        }
        if let Some(p) = pairs(t.get("capital")) {
            x.capital = p;
        }
        if let Some(k) = t.get("min_capacity").and_then(num) {
            x.min_capacity = k;
        }
        for (k, slot) in [("heat", &mut x.heat), ("labor", &mut x.labor), ("K0", &mut x.k0), ("A0", &mut x.a0)] {
            if let Some(n) = t.get(k).and_then(num) {
                *slot = n;
            }
        }
        if let Some(b) = t.get("known").and_then(|x| x.as_bool()) {
            x.known = b;
        }
        if let Some(y) = t.get("target").and_then(|x| x.as_integer()) {
            x.target = Some(y);
        }
    }
    if !machined {
        machines_content(&mut g);
    }
    // a name of a later stage left out of a table is dropped, as the tree drops it
    let names: BTreeSet<String> = g.goods.iter().map(|x| x.name.clone()).collect();
    for m in &mut g.methods {
        m.inputs.retain(|k, _| names.contains(k));
        m.capital.retain(|k, _| names.contains(k));
    }
    Ok(g)
}

/// The core's `machines_content`, on stage 0: the converter's and the steel rail mill's plant at three
/// tenths of the port's, and the steel rail mill's steel over a steel rail's worth in iron rails.
fn machines_content(g: &mut Game) {
    for m in g.methods.iter_mut().filter(|m| m.name == "bessemer" || m.name == "steel_rolling") {
        for v in m.capital.values_mut() {
            *v *= MACHINES_PLANT_SCALE;
        }
        if m.name == "steel_rolling" {
            if let Some(s) = m.inputs.get_mut("steel") {
                *s /= MACHINES_STEEL_RAIL_WORTH;
            }
        }
    }
}

impl Game {
    pub fn good(&self, name: &str) -> Option<&GGood> {
        self.goods.iter().find(|g| g.name == name)
    }
    /// A good's kilograms a unit, where it has a mass.
    pub fn unit_kg(&self, name: &str) -> Option<f64> {
        self.good(name).and_then(|g| g.unit_t).map(|t| t * 1000.0)
    }
}

// ------------------------------------------------------------------------------------------------ folding

/// What one card of a world gathers from matter's rows, for one unit of the world's good: hours by class,
/// the world's goods, heat in units of the core's heat (timber's at 1.0), the rents of the sites met (in
/// hours, at matter's rents), plant hours, and what was folded, dropped or cut.
#[derive(Clone, Debug, Default)]
pub struct Acc {
    /// hours by class, with the part of each resting on estimates or fallbacks
    pub hours: [f64; 5],
    pub est: [f64; 5],
    pub inputs: BTreeMap<String, f64>,
    pub heat: f64,
    /// rents of the sites met, hours (farmland and town land: matter's recursion charges no other)
    pub rent: f64,
    /// the sites met and what of each, in their own units
    pub sites: BTreeMap<String, f64>,
    /// plant charged as hours by the rows (not written: the core's plant is goods)
    pub plant: f64,
    /// each good of matter's folded, with the row folded and its quantity, in matter's units
    pub folds: BTreeMap<String, (String, f64)>,
    /// what was dropped, and why
    pub dropped: BTreeMap<String, f64>,
    /// kilograms of air and water taken in on the way, which matter's rows take free (docs/designs/units.md):
    /// the export's check that a good weighs no more than its inputs counts them
    pub free_kg: f64,
}

impl Acc {
    pub fn labour_h(&self) -> f64 {
        self.hours.iter().sum()
    }
    pub fn est_h(&self) -> f64 {
        self.est.iter().sum()
    }
    pub fn add_row(&mut self, mx: &Matter, r: usize, x: f64) {
        let sp = &mx.split[r];
        let row = &mx.hm.rows[r];
        let sum: f64 = sp.split.iter().sum();
        if sp.kind.is_some() && sum > 0.0 {
            for k in 0..5 {
                self.hours[k] += x * sp.split[k];
                self.est[k] += x * sp.est[k];
            }
        } else {
            // a row with no kind: its written hours, all of them resting on nothing read, counted as haul
            self.hours[0] += x * row.labour;
            self.est[0] += x * row.labour;
        }
        self.plant += x * row.plant;
        for &(s, a) in &row.sites {
            self.rent += x * a * mx.rents.get(s).copied().unwrap_or(0.0);
            *self.sites.entry(mx.hm.sites[s].name.clone()).or_insert(0.0) += x * a;
        }
    }
}

/// How one world maps matter's goods to its own: each of matter's goods that counts as a world good, with
/// matter's units in one of the world's.
pub struct Map {
    pub of: BTreeMap<usize, (String, f64)>,
    /// the world's goods that are fuels, with their units of heat a unit
    pub fuel: BTreeMap<String, f64>,
}

/// The years at which a row's first know-how is looked for: matter's decades.
fn decades() -> Vec<i32> {
    (1750..=2050).step_by(10).collect()
}

/// The folding of one card: matter, the world's map, the method's own overrides, and the recursion's best
/// rows by year (cached).
pub struct Folder<'a> {
    pub mx: &'a Matter,
    pub map: &'a Map,
    pub fold: BTreeMap<usize, usize>,
    pub count: BTreeMap<usize, (String, f64)>,
    pub depth: usize,
    pub year: i32,
    pub best: &'a std::cell::RefCell<BTreeMap<i32, solve::Prices>>,
    /// fold a good of matter's top layer (`prod:inv:`) through its row, as a component, rather than drop it as
    /// a plant a way row takes a share of (the export's cards of inventions: a ship's engines, a radio's
    /// transistors)
    pub fold_inv: bool,
    /// The soil's nutrients (the export's `nat:N`, `nat:K`, `nat:P`): each, and every good below one of them,
    /// is folded, never bought, since it prices what a farm draws from its soil, and no farm of 1750 bought
    /// Chile nitrate or ore for it (goods.md, piece 4: every ore bought is dug by a mine on its deposit). A
    /// works standing on its ground adds the ground's ores: it digs them itself.
    pub soil: BTreeSet<usize>,
}

impl Matter {
    /// The first of matter's decades whose know-how allows row `r`, or None.
    pub fn first_year(&self, r: usize) -> Option<i32> {
        decades().into_iter().find(|&y| {
            let cap = history::capability(y, &self.e.top);
            cap.allows(&self.hm.rows[r].req) && self.hm.allowed(&cap)[r]
        })
    }

    /// The cost recursion's prices at year `y` (the 1750 menu's hours, the year's know-how), cached.
    pub fn prices_at<'c>(&self, cache: &'c std::cell::RefCell<BTreeMap<i32, solve::Prices>>, y: i32) -> std::cell::Ref<'c, solve::Prices> {
        if !cache.borrow().contains_key(&y) {
            let p = if y == 1750 {
                self.p.clone()
            } else {
                let cap = history::capability(y, &self.e.top);
                let allowed = self.hm.allowed(&cap);
                solve::recursion(&self.hm, &allowed, Joint::Whole, &self.rents, 50_000)
            };
            cache.borrow_mut().insert(y, p);
        }
        std::cell::Ref::map(cache.borrow(), |c| &c[&y])
    }
}

impl<'a> Folder<'a> {
    /// `need` of matter's good `g` into the card: a world good as an input (or, under heat, as heat), a free
    /// good dropped, any other good folded through its row.
    pub fn take(&self, acc: &mut Acc, g: usize, need: f64, in_heat: bool, depth: usize) {
        self.take_on(acc, g, need, in_heat, depth, &mut Vec::new(), false);
    }

    // Each good on the way down keeps a tally of how much of it its own inputs call for.
    #[allow(clippy::too_many_arguments)]
    fn take_on(&self, acc: &mut Acc, g: usize, need: f64, in_heat: bool, depth: usize, path: &mut Vec<(usize, f64)>, soil: bool) {
        if need == 0.0 {
            return;
        }
        let mx = self.mx;
        let good = &mx.hm.goods[g];
        if good.is_free() {
            acc.free_kg += need * mx.kg(g);
            return;
        }
        let key = mx.key(g);
        if key.starts_with("prod:inv:") && !self.fold_inv && !self.map.of.contains_key(&g) {
            // a plant of matter's top layer (a station, a works), which a way row takes a share of: plant, not
            // a flow, and the core's plant is the card's capital
            *acc.dropped.entry(format!("{key} (a plant of the top layer, not a flow)")).or_insert(0.0) += need;
            return;
        }
        let soil = soil || self.soil.contains(&g);
        let world = self.count.get(&g).or_else(|| self.map.of.get(&g)).filter(|_| !soil);
        if let Some((w, per)) = world {
            let units = need / per;
            match self.map.fuel.get(w) {
                Some(&h) if in_heat => acc.heat += units * h,
                _ => *acc.inputs.entry(w.clone()).or_insert(0.0) += units,
            }
            return;
        }
        if depth > self.depth {
            *acc.dropped.entry(format!("{key} (a fold deeper than {}: cut)", self.depth)).or_insert(0.0) += need;
            return;
        }
        if let Some((_, own)) = path.iter_mut().find(|(i, _)| *i == g) {
            *own += need;
            return;
        }
        let r = match self.fold.get(&g) {
            Some(&r) => Some(r),
            None => {
                let first = mx.prices_at(self.best, self.year).best[g];
                // a good not made at the method's year: its first year's best
                first.or_else(|| decades().into_iter().filter(|&y| y > self.year).find_map(|y| mx.prices_at(self.best, y).best[g]))
            }
        };
        let Some(r) = r else {
            *acc.dropped.entry(format!("{} (no row makes it in any decade)", mx.key(g))).or_insert(0.0) += need;
            return;
        };
        let row = &mx.hm.rows[r];
        let q = row.out_of(g) - row.in_of(g);
        if q <= 0.0 {
            *acc.dropped.entry(format!("{} (its row {:?} takes as much as it gives)", mx.key(g), row.name)).or_insert(0.0) += need;
            return;
        }
        let heat = in_heat || matches!(good.kind, Kind::Heat(_));
        let mut make = |amount: f64| {
            let x = amount / q;
            acc.folds.entry(mx.key(g)).or_insert_with(|| (row.name.clone(), 0.0)).1 += amount;
            acc.add_row(mx, r, x);
            path.push((g, 0.0));
            for &(i, a) in &row.ins {
                if i != g {
                    self.take_on(acc, i, a * x, heat, depth + 1, path, soil);
                }
            }
            path.pop().unwrap().1
        };
        // An engine drives the crusher for its own coal. Each further MJ costs the same fraction
        // again, so supply the whole remainder in one pass. No finite amount suffices at or above one.
        let own = make(need);
        if own > 0.0 && own < need {
            make(own / (1.0 - own / need));
        } else if own > 0.0 {
            *acc.dropped.entry(format!("{key} (a loop: its fold takes as much as it gives)")).or_insert(0.0) += own;
        }
    }
}

// ------------------------------------------------------------------------------------------------ the map

impl Matter {
    /// Kilograms in one of matter's units of a good: 1 for a good counted in kilograms (one with atoms);
    /// for a product with none (an implement, cloth, machinery), the kilograms of material its best row
    /// takes for one, down to three products deep; None where it has no row.
    pub fn mass(&self, g: usize, depth: usize) -> Option<f64> {
        if self.kg(g) > 0.0 {
            return Some(1.0);
        }
        if depth > 3 {
            return None;
        }
        let r = self.p.best[g].or_else(|| (0..self.hm.rows.len()).find(|&r| self.hm.rows[r].main == g))?;
        self.row_mass(r, g, depth)
    }

    /// Kilograms in a unit of good `g` as row `r` makes it (see `mass`).
    pub fn row_mass(&self, r: usize, g: usize, depth: usize) -> Option<f64> {
        if self.kg(g) > 0.0 {
            return Some(1.0);
        }
        let row = &self.hm.rows[r];
        let q = row.out_of(g) - row.in_of(g);
        if q <= 0.0 {
            return None;
        }
        if row.class == "forming" {
            // Only the body or melt goes into the finished kilogram. The furnace lining wears out.
            let mi = self.e.pr.info.get(&r)?.mat?;
            return Some(row.in_of(self.e.pr.mats[mi].good) / q);
        }
        let mut kg = 0.0;
        for &(i, a) in &row.ins {
            if i == g || self.hm.goods[i].is_free() || self.hm.goods[i].is_energy() {
                continue;
            }
            kg += a * self.mass(i, depth + 1).unwrap_or(0.0);
        }
        if kg > 0.0 { Some(kg / q) } else { None }
    }
}

/// The world's map of matter's goods: every counterpart, `also` and ore of a deposit named in the hand file.
pub fn build_map(mx: &Matter, game: &Game, hand: &Hand) -> Result<(Map, Vec<String>), String> {
    let mut of: BTreeMap<usize, (String, f64)> = BTreeMap::new();
    let mut notes = Vec::new();
    for gg in &game.goods {
        let hg = hand.good.get(&gg.name).ok_or_else(|| format!("data/hand.toml: no [good.{}]", gg.name))?;
        let keys: Vec<&String> = hg.counterpart.iter().chain(hg.also.iter()).collect();
        for k in keys {
            let g = mx.good(k).ok_or_else(|| format!("data/hand.toml: [good.{}] names {k:?}, which is not a good of matter's menu", gg.name))?;
            let per = match (hg.per_unit, game.unit_kg(&gg.name)) {
                (Some(p), _) => p,
                (None, Some(kg)) => kg / mx.mass(g, 0).ok_or_else(|| format!("[good.{}]: {k:?} has no mass a unit", gg.name))?,
                (None, None) => return Err(format!("data/hand.toml: [good.{}] has no mass and no per_unit", gg.name)),
            };
            if let Some((w, _)) = of.get(&g) {
                notes.push(format!("{k} counts as {w} already, not as {}", gg.name));
                continue;
            }
            of.insert(g, (gg.name.clone(), per));
        }
        if !hg.deposits.is_empty() {
            let kg = game.unit_kg(&gg.name).ok_or_else(|| format!("[good.{}] has deposits and no mass", gg.name))?;
            for dep in &hg.deposits {
                let di = mx.e.d.deposits.iter().position(|d| &d.name == dep).ok_or_else(|| format!("data/hand.toml: [good.{}]: no deposit {dep:?} in data/deposits.toml", gg.name))?;
                for (g, good) in mx.hm.goods.iter().enumerate() {
                    if let Kind::Ore(i) = good.kind {
                        if mx.e.d.ores[i].deposit == di {
                            of.entry(g).or_insert((gg.name.clone(), kg));
                        }
                    }
                }
            }
        }
    }
    let fuel = game.goods.iter().filter(|g| g.heat > 0.0).map(|g| (g.name.clone(), g.heat)).collect();
    Ok((Map { of, fuel }, notes))
}

// ------------------------------------------------------------------------------------------------ the cards

/// A compiled method's card, for one unit of its good, as written (for a new works of the usual size and
/// skill to use matter's numbers), with what it rests on.
#[derive(Clone, Debug, Default)]
pub struct Card {
    pub method: String,
    pub fixed_inputs: bool,
    pub output: String,
    pub row: String,
    pub finish: Option<String>,
    /// the row's first decade (its folds are chosen at 1750, or a good's first decade where 1750 makes none)
    pub year: i32,
    /// matter's units of the row's good in one of the world's
    pub per_unit: f64,
    /// the card's sums, before size and skill: hours by class and the rest (one unit, as matter has it)
    pub acc: Acc,
    /// the share of the row's whole cost its good carries, where its other outputs were split off by value
    pub share: f64,
    /// the other outputs, with how each was taken
    pub others: Vec<String>,
    /// as written: worker-months, units of each good, units of heat
    pub labor: f64,
    pub inputs: BTreeMap<String, f64>,
    pub heat: f64,
    /// the plant bill as goods a unit of monthly capacity, where matter has a bill for the row
    pub capital: Option<BTreeMap<String, f64>>,
    pub min_capacity: Option<f64>,
    pub bill: String,
    /// what the bill's goods and hours left out
    pub bill_left: Vec<String>,
    /// own hours per world unit by class, including forming but excluding folds, and the share estimated
    pub own: [f64; 5],
    pub est_share: f64,
    /// the least works a source names for the row, loads a month, and where it is from (`sourced_k0`)
    pub k0: Option<(f64, String)>,
}

impl Card {
    fn process(&self) -> String {
        match &self.finish {
            Some(name) => format!("{} + {name}", self.row),
            None => self.row.clone(),
        }
    }
}

fn sig(x: f64, n: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let d = n - 1 - x.abs().log10().floor() as i32;
    let f = 10f64.powi(d);
    (x * f).round() / f
}

/// Kilograms a unit of a good the game counts by its method's work (building work: what the game's own card
/// puts in place, its inputs' kilograms).
fn put_in_place(game: &Game, gm: &GMethod) -> f64 {
    gm.inputs.iter().map(|(k, q)| q * game.unit_kg(k).unwrap_or(0.0)).sum()
}

/// A folder for one card, with the method's overrides.
fn folder<'a>(mx: &'a Matter, map: &'a Map, hand: &Hand, hm: Option<&HandMethod>, game: &Game, year: i32, cache: &'a std::cell::RefCell<BTreeMap<i32, solve::Prices>>) -> Result<Folder<'a>, String> {
    let mut fold = BTreeMap::new();
    let mut count = BTreeMap::new();
    if let Some(hm) = hm {
        for (gk, rn) in &hm.fold {
            let g = mx.good(gk).ok_or_else(|| format!("fold: no good {gk:?}"))?;
            let r = mx.row(rn).ok_or_else(|| format!("fold: no row {rn:?}"))?;
            fold.insert(g, r);
        }
        for (gk, w) in &hm.count {
            let g = mx.good(gk).ok_or_else(|| format!("count: no good {gk:?}"))?;
            let kg = game.unit_kg(w).ok_or_else(|| format!("count: {w} has no mass"))?;
            count.insert(g, (w.clone(), kg / mx.mass(g, 0).unwrap_or(1.0)));
        }
    }
    Ok(Folder { mx, map, fold, count, depth: hand.chosen.fold_depth, year, best: cache, fold_inv: false, soil: BTreeSet::new() })
}

/// A method's card from its row (see the module's head and docs/worlds/matter.md at v0.6.0).
pub fn method_card(mx: &Matter, game: &Game, hand: &Hand, map: &Map, cache: &std::cell::RefCell<BTreeMap<i32, solve::Prices>>, gm: &GMethod, hm: &HandMethod) -> Result<Card, String> {
    let rn = hm.row.as_ref().ok_or_else(|| format!("[method.{}] has neither row nor keep", gm.name))?;
    let r = mx.row(rn).ok_or_else(|| format!("[method.{}]: no row {rn:?} in matter's menu", gm.name))?;
    let row = &mx.hm.rows[r];
    let mut year = mx.first_year(r).unwrap_or(1750);
    let main = match &hm.main {
        Some(k) => mx.good(k).ok_or_else(|| format!("[method.{}]: no good {k:?}", gm.name))?,
        None => row.main,
    };
    let q = row.out_of(main) - row.in_of(main);
    if q <= 0.0 {
        return Err(format!("[method.{}]: its row gives no {}", gm.name, mx.key(main)));
    }
    let gg = game.good(&gm.output).ok_or("no output")?;
    let mass = mx.row_mass(r, main, 0).unwrap_or(1.0);
    let per_unit = match (hand.good.get(&gm.output).and_then(|h| h.per_unit), gg.unit_t) {
        (Some(p), _) => p,
        (None, Some(t)) => t * 1000.0 / mass,
        (None, None) => put_in_place(game, gm) / mass,
    };
    let s = per_unit / q;
    let f = folder(mx, map, hand, Some(hm), game, 1750, cache)?;
    let trial = hand.plant_bill.iter().find(|b| b.method == gm.name);
    let fixed_inputs = gm.fixed_inputs || hand.fixed_inputs.contains(&gm.name);
    let mut acc = Acc::default();
    let mut skipped_power = None;
    if let Some(hours) = trial.and_then(|b| b.hand_breaking_h_t) {
        let err = |why: &str| format!("plant_bill: {} hand breaking {why}", gm.name);
        let work = mx.good("work").ok_or_else(|| err("needs the work input"))?;
        if row.class != "crush" || row.main != main || row.outs.len() != 1
            || row.ins.len() != 2 || row.in_of(work) <= 0.0 || !row.sites.is_empty()
            || !fixed_inputs || hm.finish.is_some() || hm.fold.contains_key("work")
        {
            return Err(err("needs a crushing row with stone and power, and fixed_inputs"));
        }
        let kg = game.unit_kg(&gm.output).ok_or_else(|| err("needs a mass per unit"))?;
        let per_load = hours * kg / 1_000.0;
        if !per_load.is_finite() || per_load <= 0.0 {
            return Err(err("needs positive finite hours per tonne"));
        }
        // Hewing belongs to haul. Keep every blow in the hours even
        // though this substitute has neither wheel nor stamp to drive.
        acc.hours[0] = per_load;
        acc.est[0] = per_load;
        skipped_power = Some(work);
    } else {
        acc.add_row(mx, r, s);
    }
    // Both rows are done in the same works. Keep the kiln or furnace bill and take the
    // material straight from it. Only inputs from outside the works go through the map.
    // A finish is one kg for one kg. A joint product would need a separate cost split.
    let mut extra = Vec::new();
    if let Some(name) = &hm.finish {
        let err = |why: &str| format!("[method.{}]: finish {name:?} {why}", gm.name);
        let mut rows = mx.hm.rows.iter().enumerate().filter(|(_, x)| x.name == *name);
        let (i, end) = rows.next().ok_or_else(|| err("is missing"))?;
        if rows.next().is_some() {
            return Err(err("is ambiguous"));
        }
        let out = end.out_of(end.main);
        if end.class != "forming" || end.outs.len() != 1 || row.outs.len() != 1 || main != row.main
            || out <= 0.0 || end.in_of(main) != out || end.in_of(end.main) != 0.0
            || mx.e.pr.info.get(&i).and_then(|x| x.mat).map(|mi| mx.e.pr.mats[mi].good) != Some(main)
            || end.ins.iter().any(|&(g, _)| g != main && !mx.hm.goods[g].is_energy() && !mx.key(g).starts_with("prod:furnace:"))
            || map.of.get(&end.main).map(|(good, _)| good) != Some(&gm.output)
        {
            return Err(err("must form one kilogram of this method's material into one kilogram of its good"));
        }
        year = year.max(mx.first_year(i).ok_or_else(|| err("has no date"))?);
        let scale = per_unit / out;
        acc.add_row(mx, i, scale);
        for &(g, a) in &end.ins {
            if g != main {
                extra.push((g, a * scale));
            }
        }
    }
    let own = acc.hours;
    let est_share = if acc.labour_h() > 0.0 { acc.est_h() / acc.labour_h() } else { 1.0 };
    for (g, a) in extra {
        f.take(&mut acc, g, a, false, 1);
    }
    for &(i, a) in &row.ins {
        if i != main && Some(i) != skipped_power {
            f.take(&mut acc, i, a * s, false, 1);
        }
    }
    // the row's other outputs: against a world good the card takes, by value, or dropped
    let mut others = Vec::new();
    let p = &mx.p.p;
    let mut v_other = 0.0;
    for &(c, a) in &row.outs {
        if c == main {
            continue;
        }
        let x = a * s;
        if let Some((w, per)) = f.count.get(&c).or_else(|| map.of.get(&c)) {
            if let Some(v) = acc.inputs.get_mut(w) {
                let units = x / per;
                *v = (*v - units).max(0.0);
                others.push(format!("{} {x:.4} netted against its input {w} ({units:.4} units)", mx.key(c)));
                continue;
            }
        }
        if p[c].is_finite() && p[c] > 0.0 && p[main].is_finite() {
            v_other += x * p[c];
            others.push(format!("{} {x:.4} split off by its value at 1750 ({:.4} h a unit)", mx.key(c), p[c]));
        } else {
            others.push(format!("{} {x:.4} dropped (no price at 1750)", mx.key(c)));
        }
    }
    let v_main = per_unit * p[main];
    let share = if v_other > 0.0 && v_main.is_finite() && v_main > 0.0 { v_main / (v_main + v_other) } else { 1.0 };
    if share < 1.0 {
        for k in 0..5 {
            acc.hours[k] *= share;
            acc.est[k] *= share;
        }
        acc.inputs.values_mut().for_each(|v| *v *= share);
        acc.heat *= share;
        acc.rent *= share;
        acc.plant *= share;
    }
    // size and skill: a new works of the usual size (K0) at the skill it is found with (A0) uses this
    let a0 = gm.a0;
    if fixed_inputs && (share < 1.0 || hm.heat_as.is_some() || !acc.dropped.is_empty()) {
        return Err(format!("fixed_inputs: {} needs a complete bill without a value split or heat_as", gm.name));
    }
    if let Some(b) = trial {
        // a finish forms each kilogram of the row's material into a kilogram of the good, so a bill a kilogram
        // of the good a year stands for both
        if b.row != *rn || share < 1.0 {
            return Err(format!("plant_bill: {} needs the same unsplit row", gm.name));
        }
        b.add_renewal(game, &gm.output, fixed_inputs, &mut acc.inputs)?;
    }
    let mut inputs: BTreeMap<String, f64> = acc.inputs.iter().filter(|(_, v)| **v > 0.0)
        .map(|(k, v)| (k.clone(), if fixed_inputs { *v } else { v * a0.powf(0.35) / 1.1 })).collect();
    if fixed_inputs && inputs.is_empty() {
        return Err(format!("fixed_inputs: {} has no material inputs", gm.name));
    }
    let mut heat = acc.heat * a0.sqrt() / 1.2;
    if let Some(fuel) = &hm.heat_as {
        let h = map.fuel.get(fuel).copied().ok_or_else(|| format!("[method.{}]: heat_as {fuel:?} is not a fuel", gm.name))?;
        *inputs.entry(fuel.clone()).or_insert(0.0) += heat / h;
        heat = 0.0;
    }
    let labor = labour_at_usual_size(acc.labour_h() + acc.rent, a0);
    // the plant bill, its goods folded to the world's (their hours and heat left out: the core's plant is goods)
    let (mut capital, mut bill, mut bill_left) = (None, String::new(), Vec::new());
    let mut k0 = None;
    if let Some(trial) = trial {
        k0 = sourced_k0(Some(trial), None, per_unit);
        capital = Some(trial.capital(game, &gm.output)?);
        bill = format!("trial at {} kg a year (estimated, {})", trial.annual_kg, trial.estimate);
        if let Some(hours) = trial.hand_breaking_h_t {
            let _ = write!(bill, ", breaking by hand at {hours} hours a tonne");
        }
        for (g, kg) in &trial.renewal_kg_per_kg {
            let _ = write!(bill, ", plus {kg} kg {g} per kg of product for renewal");
        }
        bill_left.push(trial.left_out.clone());
    } else if let Some(b) = crate::plant_bills::bill_for(&mx.e.m, &mx.e.d, &mx.e.pr, r) {
        let rowmain_per_world = s * row.out_of(row.main);
        let mut ca = Acc::default();
        for (k, amt) in &b.goods {
            match crate::plant_bills::good_of(&mx.hm, &mx.e.pr, k) {
                Some((g, standin)) => {
                    if standin {
                        bill_left.push(format!("{k} stood in by cast iron"));
                    }
                    f.take(&mut ca, g, amt * rowmain_per_world * 12.0, false, 1);
                }
                None => bill_left.push(format!("{k} {amt:.4e} a kg a year: no such good")),
            }
        }
        // the hours to build and erect it, and those of its materials, are left out: the core's plant is goods,
        // and its one good of building work is masonry, stone and lime laid, which would turn the hours into
        // stone (docs/designs/goods-choices.md, "Plant")
        if ca.labour_h() > 0.0 {
            bill_left.push(format!("{:.3} hours a unit of monthly capacity in the bill's materials", ca.labour_h()));
        }
        if b.build_hours > 0.0 {
            bill_left.push(format!("{:.3} hours to build and erect a unit of monthly capacity", b.build_hours * rowmain_per_world * 12.0));
        }
        if ca.heat > 0.0 {
            bill_left.push(format!("{:.3} units of heat in the bill's materials", ca.heat));
        }
        for d in ca.dropped.keys() {
            bill_left.push(format!("{d} dropped"));
        }
        capital = Some(ca.inputs.into_iter().filter(|(_, v)| *v > 0.0).collect());
        bill = format!("{} (life {} years, least {:.3e} of the row's good a year{})", b.key, b.life_years, b.least, if b.estimated { ", estimated" } else { "" });
        k0 = sourced_k0(None, Some(&b), per_unit);
    }
    let min_capacity = trial.and_then(|b| b.min_capacity);
    Ok(Card { method: gm.name.clone(), fixed_inputs, output: gm.output.clone(), row: rn.clone(), finish: hm.finish.clone(), year, per_unit, acc, share, others, labor, inputs, heat, capital, min_capacity, bill, bill_left, own, est_share, k0 })
}

/// A land sector's card: matter's hours a unit, the rent a unit, alpha and A.
#[derive(Clone, Debug, Default)]
pub struct Land {
    pub sector: String,
    pub good: String,
    pub row: String,
    pub per_unit: f64,
    pub acc: Acc,
    /// hours a unit (no rent) and the rent a unit, hours
    pub h: f64,
    pub rent: f64,
    /// Value at local delivery, in hours of wages per game unit. This is a price, not a labour input.
    pub delivered_h: Option<f64>,
    pub alpha: f64,
    /// alpha from the rent (farm and pasture) or today's by name
    pub alpha_from_rent: bool,
    pub a: f64,
    /// the hands a whole square is worked by, the density A is set at: the row's own hectares'
    /// (`hands_a_square`), else the game's measured 1750
    pub hands: f64,
    /// whether `hands` is the row's own
    pub hands_of_row: bool,
    pub est_share: f64,
    pub own: [f64; 5],
    /// the world's goods the row takes, which the core's sector cannot take
    pub left: Vec<String>,
    /// where the sector's good is a basket of data/diet.toml: each part as costed, one line a part
    pub basket: Vec<String>,
}

pub fn land_card(mx: &Matter, game: &Game, hand: &Hand, map: &Map, cache: &std::cell::RefCell<BTreeMap<i32, solve::Prices>>, gs: &GSector) -> Result<Land, String> {
    let hs = hand.sector.get(&gs.name).ok_or_else(|| format!("data/hand.toml: no [sector.{}]", gs.name))?;
    let r = mx.row(&hs.row).ok_or_else(|| format!("[sector.{}]: no row {:?}", gs.name, hs.row))?;
    let row = &mx.hm.rows[r];
    let main = row.main;
    let q = row.out_of(main) - row.in_of(main);
    let kg = game.unit_kg(&gs.good).ok_or("a land good with no mass")?;
    let delivered_h = hs.delivered_h_t.map(|v| v * kg / 1000.0);
    if delivered_h.is_some_and(|v| !v.is_finite() || v <= 0.0) {
        return Err(format!("[sector.{}]: delivered_h_t must give a positive finite value", gs.name));
    }
    let mut per_unit = kg / mx.row_mass(r, main, 0).unwrap_or(1.0);
    let mut acc = Acc::default();
    let mut basket = Vec::new();
    match hand.good.get(&gs.good).and_then(|g| g.diet.as_ref()).filter(|_| !hand.land_alone.contains(&gs.good)) {
        // the good is a diet: each part's kilograms of matter's food by its own row, the rest folded
        Some(key) => {
            let diet = read_diet(DIET)?;
            let b = diet.basket.get(key).ok_or_else(|| format!("data/hand.toml: [good.{}] names basket {key:?}, which data/diet.toml has not", gs.good))?;
            let mut f = folder(mx, map, hand, None, game, 1750, cache)?;
            for (gk, rn) in &b.fold {
                let g = mx.good(gk).ok_or_else(|| format!("data/diet.toml: fold: no good {gk:?}"))?;
                let fr = mx.row(rn).ok_or_else(|| format!("data/diet.toml: fold: no row {rn:?}"))?;
                f.fold.insert(g, fr);
            }
            // the unit's food energy: its kilograms as the unit's own food
            let mcal = kg * b.unit_mcal_kg;
            per_unit = 0.0;
            for (part, share) in diet.shares(b)? {
                let g = mx.good(&part.good).ok_or_else(|| format!("data/diet.toml: no good {:?}", part.good))?;
                let pr = mx.row(&part.row).ok_or_else(|| format!("data/diet.toml: no row {:?}", part.row))?;
                let prow = &mx.hm.rows[pr];
                let pq = prow.out_of(g) - prow.in_of(g);
                if pq <= 0.0 {
                    return Err(format!("data/diet.toml: row {:?} gives no {}", part.row, part.good));
                }
                let pkg = share * mcal / part.mcal_kg;
                let x = pkg / mx.row_mass(pr, g, 0).unwrap_or(1.0) / pq;
                let before = (acc.labour_h(), acc.rent);
                acc.add_row(mx, pr, x);
                for &(i, a) in &prow.ins {
                    if i != g {
                        f.take(&mut acc, i, a * x, false, 1);
                    }
                }
                per_unit += pkg;
                basket.push(format!("{}: {:.1} per cent of the calories, {:.3} kg of {} by {:?}, {:.4} hours and rent {:.4} hours{}", part.names.join(", "), 100.0 * share, pkg,
                    part.good, part.row, acc.labour_h() - before.0, acc.rent - before.1, if part.status.is_some() { " (estimated)" } else { "" }));
            }
        }
        None => {
            let s = per_unit / q;
            let f = folder(mx, map, hand, None, game, 1750, cache)?;
            acc.add_row(mx, r, s);
            for &(i, a) in &row.ins {
                if i != main {
                    f.take(&mut acc, i, a * s, false, 1);
                }
            }
        }
    }
    let left: Vec<String> = acc.inputs.iter().map(|(k, v)| format!("{v:.4} {k}")).chain(if acc.heat > 0.0 { Some(format!("{:.4} heat", acc.heat)) } else { None }).collect();
    let h = acc.labour_h();
    let rent = acc.rent;
    let from_rent = gs.name == "farm" || gs.name == "pasture";
    let alpha = if from_rent { rent / (rent + h) } else { gs.alpha };
    // A at the row's own hands a square where its row names its hectares, else at the game's measured 1750;
    // the field and the multiplier are the measured 1750's either way
    let row_hands = hands_a_square(&acc, h).map(|d| sig(d, 4));
    let (a, hands) = match hand.measured.get(&gs.name) {
        Some(m) => {
            let d = row_hands.unwrap_or(m.l_over_lam);
            (HOURS_A_MONTH * d.powf(alpha) / (h * m.f * m.mult), d)
        }
        None => (f64::NAN, f64::NAN),
    };
    // the hours by class: the row's own, or for a basket, the whole basket's with its folds
    let (own, est_share) = if basket.is_empty() {
        let own = mx.split[r].split;
        let own_sum: f64 = own.iter().sum();
        (own, if own_sum > 0.0 { mx.split[r].est.iter().sum::<f64>() / own_sum } else { 1.0 })
    } else {
        (acc.hours, if h > 0.0 { acc.est_h() / h } else { 1.0 })
    };
    Ok(Land { sector: gs.name.clone(), good: gs.good.clone(), row: hs.row.clone(), per_unit, acc, h, rent, delivered_h, alpha, alpha_from_rent: from_rent, a, hands, hands_of_row: row_hands.is_some(), est_share, own, left, basket })
}

// ------------------------------------------------------------------------------------------------ the prices

/// How a recursion over a world's cards prices: the wage a hand-month, the margin a price is grossed up
/// by, and plant's charge a year on its value.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub wage: f64,
    pub margin: f64,
    pub plant: f64,
    pub scale: Scale,
}

/// The two readings of core's unit_factors, both at the method's initial skill.
/// At K0 the size term is one. In an established works it tends to zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    Usual,
    Established,
}

/// Each good's cost a unit by Leontief's and Sraffa's sum over a world's cards (`game.methods` as the world
/// has them), at the given land and import prices: the least over the methods known in 1750 of what a works
/// at the chosen scale spends on a unit (labour, inputs, heat at the cheapest fuel's price a unit of heat, plant
/// at the hurdle and wear), grossed up by the margin, swept to its fixed point; then a good no method known
/// in 1750 makes, by its first method (the least `target`) at those prices. Returns the prices and, for each
/// good, the method that priced it.
pub fn recursion(game: &Game, land: &BTreeMap<String, f64>, rule: Rule) -> (BTreeMap<String, f64>, BTreeMap<String, String>) {
    let mut p: BTreeMap<String, f64> = game.goods.iter().map(|g| (g.name.clone(), land.get(&g.name).copied().unwrap_or(f64::INFINITY))).collect();
    let mut by: BTreeMap<String, String> = land.keys().map(|k| (k.clone(), "land".to_string())).collect();
    let fuels: Vec<(String, f64)> = game.goods.iter().filter(|g| g.heat > 0.0).map(|g| (g.name.clone(), g.heat)).collect();
    let cost = |m: &GMethod, p: &BTreeMap<String, f64>| -> f64 {
        let ph = fuels.iter().map(|(f, h)| p[f] / h).fold(f64::INFINITY, f64::min);
        let a0 = m.a0;
        // The size premium is part of the cost of operating a particular works. A base
        // price also serves large producers and the towns that buy from them. Keep the
        // initial productivity, so no experience is earned before a method is known.
        let r = if rule.scale == Scale::Usual { 1.0 } else { 0.0 };
        let labor = if m.name == "care_homes" { m.labor } else { m.labor * (1.0 + 0.8 * r) / a0 };
        let mut c = labor * rule.wage;
        for (k, q) in &m.inputs {
            let amount = if m.fixed_inputs { *q } else { q * (1.0 + 0.1 * r) / a0.powf(0.35) };
            c += amount * p[k];
        }
        if m.heat > 0.0 {
            c += m.heat * (1.0 + 0.2 * r) / a0.sqrt() * ph;
        }
        if rule.plant > 0.0 {
            // plant not yet priced costs nothing in this sweep; the fixed point prices it
            for (k, q) in &m.capital {
                if p[k].is_finite() {
                    c += q * p[k] * rule.plant / 12.0;
                }
            }
        }
        c / (1.0 - rule.margin)
    };
    // each good's candidates: the methods known in 1750, or where none of them can price it, its first method
    let mut first: BTreeMap<String, usize> = BTreeMap::new();
    let when = |m: &GMethod| if m.known { i64::MIN } else { m.target.unwrap_or(i64::MAX) };
    for (i, m) in game.methods.iter().enumerate() {
        let e = first.entry(m.output.clone()).or_insert(i);
        if when(m) < when(&game.methods[*e]) {
            *e = i;
        }
    }
    for phase in 0..2 {
        let open: BTreeSet<String> = p.iter().filter(|(_, v)| !v.is_finite()).map(|(k, _)| k.clone()).collect();
        for _ in 0..1000 {
            let mut moved = false;
            for g in &game.goods {
                if land.contains_key(&g.name) || (phase == 1 && !open.contains(&g.name)) {
                    continue;
                }
                let mut best: Option<(f64, &str)> = None;
                for (i, m) in game.methods.iter().enumerate() {
                    if m.output != g.name || !(if phase == 0 { m.known } else { first.get(&m.output) == Some(&i) }) {
                        continue;
                    }
                    let c = cost(m, &p);
                    if c.is_finite() && best.is_none_or(|b| c < b.0) {
                        best = Some((c, &m.name));
                    }
                }
                if let Some((c, n)) = best {
                    let old = p[&g.name];
                    if !old.is_finite() || (c - old).abs() > 1e-12 * c.abs() {
                        p.insert(g.name.clone(), c);
                        by.insert(g.name.clone(), n.to_string());
                        moved = true;
                    }
                }
            }
            if !moved {
                break;
            }
        }
    }
    (p, by)
}

// ------------------------------------------------------------------------------------------------ the world

/// What a compile writes, and how.
#[derive(Clone, Debug, PartialEq)]
pub enum Prices {
    /// each good's base price from the cards' own cost recursion
    Compiled,
    /// the size premium of a works at K0, for comparison
    Usual,
    /// today's base prices, by name (the arm)
    Today,
}

/// Which parts a compile writes: the methods, the land, and the prices' rule.
#[derive(Clone, Debug)]
pub struct Arm {
    pub methods: bool,
    pub land: bool,
    pub prices: Prices,
    /// the least works of a row no source sizes, in hands (`Sizes`); none leaves such a row's K0 today's
    pub sizes: Option<Sizes>,
}

impl Default for Arm {
    fn default() -> Arm {
        Arm { methods: true, land: true, prices: Prices::Compiled, sizes: None }
    }
}

/// The least works of a row whose plant no source sizes, in hands at the skill it is found with
/// (data/choices.toml, [load]): a shop of the hand where matter has no plant bill for the row and a person can
/// work it with hand tools and a hearth (`hand_way::marks`), else the least factory.
#[derive(Clone, Debug)]
pub struct Sizes {
    /// by matter's row (`Matter::hm`): whether a hand can work it
    pub by_hand: Vec<bool>,
    pub shop_hands: f64,
    pub factory_hands: f64,
}

impl Sizes {
    /// K0, loads a month, of a row (by index) whose card spends `labor` (as written) at skill `a0`, and the
    /// words that say so; at K0 and skill a0 a works holds the hands named
    pub fn k0(&self, row: Option<usize>, billed: bool, labor: f64, a0: f64) -> Option<(f64, String)> {
        let hand = !billed && row.and_then(|r| self.by_hand.get(r).copied())?;
        let (hands, what) = if hand { (self.shop_hands, "a shop of the hand") } else { (self.factory_hands, "the least factory") };
        let k0 = hands * a0 / (1.8 * labor);
        (k0.is_finite() && k0 > 0.0).then(|| (sig3(k0), format!("{what}, {hands} hands (data/choices.toml, [load])")))
    }
}

/// Three significant figures.
pub fn sig3(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let m = 10f64.powf(2.0 - x.abs().log10().floor());
    (x * m).round() / m
}

/// The least works a source names for a card's row, loads a month, and the words that say so: the trial plant
/// priced for the row (data/plant_trials), or its own bill's least where the bill names an opened source for it
/// (not estimated: one furnace of a copper works taken for a platinum works made a works of 231,000 hands) and
/// copies no other kind's bill.
fn sourced_k0(trial: Option<&PlantBill>, b: Option<&crate::plant_bills::Bill>, per_unit: f64) -> Option<(f64, String)> {
    if let Some(t) = trial.filter(|t| !t.output_from_memory) {
        let k0 = t.annual_kg / (12.0 * per_unit);
        return (k0.is_finite() && k0 > 0.0).then(|| (sig3(k0), format!("the trial plant's size, {} kg a year", t.annual_kg)));
    }
    let b = b?;
    let d = crate::plant_bills::data_of(&b.key)?;
    let l = d.least.as_ref()?;
    if trial.is_some() || d.from.is_some() || l.src.is_empty() || !l.est.is_empty() {
        return None;
    }
    let k0 = b.least / (12.0 * per_unit);
    (k0.is_finite() && k0 > 0.0).then(|| (sig3(k0), format!("the bill's least works ({}{})", l.src, if l.est.is_empty() { String::new() } else { format!("; {}", l.est) })))
}

/// A compiled world: its files by name, the gap table as markdown, and what it rests on.
pub struct Written {
    pub files: Vec<(String, String)>,
    pub gap: String,
    pub cards: Vec<Card>,
    pub land: Vec<Land>,
    pub kept: Vec<(String, String)>,
    /// compiled methods whose output's mass is above their inputs' by more than 2 per cent, and why
    pub mass: Vec<(String, f64, f64, bool)>,
    /// today's weights that do not come back from unit_t
    pub weights: Vec<String>,
    /// the share of the world's hours resting on estimates or fallbacks, at 1750's make of the game
    pub est_share: f64,
}

fn fmt(x: f64) -> String {
    let v = sig(x, 4);
    if v == 0.0 {
        "0.0".into()
    } else if v.abs() >= 1e-3 && v.abs() < 1e7 {
        let s = format!("{v}");
        if s.contains('.') || s.contains('e') { s } else { format!("{s}.0") }
    } else {
        format!("{v:e}")
    }
}

fn table(m: &BTreeMap<String, f64>) -> String {
    if m.is_empty() {
        return "{ }".into();
    }
    format!("{{ {} }}", m.iter().map(|(k, v)| format!("{k} = {}", fmt(*v))).collect::<Vec<_>>().join(", "))
}

/// Today's kinds of `data/tasks.toml`: each method's kind's name and shares.
fn kinds_of(tasks: &str) -> Result<BTreeMap<String, (String, [f64; 5])>, String> {
    let v: toml::Value = toml::from_str(tasks).map_err(|e| format!("data/tasks.toml: {e}"))?;
    let mut out = BTreeMap::new();
    for k in v["kind"].as_array().ok_or("data/tasks.toml: no kinds")? {
        let name = k["name"].as_str().unwrap_or("").to_string();
        let t: Vec<f64> = k["tasks"].as_array().ok_or("a kind with no tasks")?.iter().filter_map(num).collect();
        let t: [f64; 5] = t.try_into().map_err(|_| format!("kind {name}: not five shares"))?;
        for m in k["methods"].as_array().ok_or("a kind with no methods")? {
            out.insert(m.as_str().unwrap_or("").to_string(), (name.clone(), t));
        }
    }
    Ok(out)
}

/// Shares to four figures that add up to one exactly: the largest takes what the others leave.
pub fn shares(h: &[f64; 5]) -> [f64; 5] {
    let tot: f64 = h.iter().sum();
    let mut s = h.map(|x| (x / tot * 1e4).round() / 1e4);
    let big = (0..5).fold(0, |b, i| if s[i] > s[b] { i } else { b });
    let rest: f64 = (0..5).filter(|&i| i != big).map(|i| s[i]).sum();
    s[big] = ((1.0 - rest) * 1e4).round() / 1e4;
    s
}

/// The task table records four decimal places for each class.
pub fn shares_text(s: &[f64; 5]) -> String {
    format!("[{}]", s.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>().join(", "))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Opening {
    fingerprint: String,
    sale: Vec<Sale>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sale {
    good: String,
    per_head: f64,
    target_months: f64,
}

impl Opening {
    fn stocks(&self, game: &Game) -> Result<BTreeMap<String, f64>, String> {
        let mut stocks = BTreeMap::new();
        for s in &self.sale {
            if game.good(&s.good).is_none() {
                return Err(format!("opening sales: unknown good {}", s.good));
            }
            // sim::init_state sets inventory to twice stock0 per resident. For a two-month
            // target, stock0 is one month's sales. A good that cannot be kept has target zero.
            let stock = s.per_head * s.target_months / 2.0;
            if !stock.is_finite() || s.per_head < 0.0 || s.target_months < 0.0 {
                return Err(format!("opening sales: invalid rate or target for {}", s.good));
            }
            if stocks.insert(s.good.clone(), stock).is_some() {
                return Err(format!("opening sales: duplicate good {}", s.good));
            }
        }
        for g in &game.goods {
            if !stocks.contains_key(&g.name) {
                return Err(format!("opening sales: missing good {}", g.name));
            }
        }
        Ok(stocks)
    }
}

/// Compile the provisional world. `tasks_commit` names the commit `data/tasks.toml` was last
/// changed in, for the comment above the uses copied from it.
pub fn compile(mx: &Matter, content: &str, tasks: &str, hand_text: &str, arm: &Arm, tasks_commit: &str) -> Result<Written, String> {
    compile_with_opening(mx, content, tasks, hand_text, arm, tasks_commit, None)
}

/// Compile with the measured opening of this exact world. Omitting the table keeps the
/// game's opening stocks for comparison and for producing a new measurement.
pub fn compile_with_opening(mx: &Matter, content: &str, tasks: &str, hand_text: &str, arm: &Arm, tasks_commit: &str, sales: Option<&str>) -> Result<Written, String> {
    // the same bytes whatever line endings the checkout gave the texts
    let (content, tasks, hand_text) = (&content.replace("\r\n", "\n"), &tasks.replace("\r\n", "\n"), &hand_text.replace("\r\n", "\n"));
    let mut hand = read_hand(hand_text)?;
    let base = read_game(content)?;
    let mut game = base.clone();
    let trades = std::mem::take(&mut hand.trade);
    let techniques = std::mem::take(&mut hand.technique);
    let mut wares = BTreeMap::new();
    if !techniques.is_empty() || !trades.is_empty() {
        // The core numbers discoveries and works in a single list. read_game
        // only carries the methods it prices, so check the other names here.
        let all: toml::Table = toml::from_str(content).map_err(|e| e.to_string())?;
        for t in &trades {
            if let Some(w) = &t.wares {
                wares.insert(&t.good, w.value);
                if let Some(g) = &w.replaces {
                    let mut value = None;
                    let mut stages: Vec<_> = all.get("services").into_iter().collect();
                    while let Some(s) = stages.pop() {
                        if s.get("stage").and_then(|v| v.as_integer()).is_some_and(|v| v > 6) {
                            continue;
                        }
                        if let Some(q) = s.get("props").and_then(|v| v.get(g.as_str())).and_then(|v| v.get("wares")).and_then(num) {
                            value = Some(q);
                        }
                        if let Some(changes) = s.get("change").and_then(|v| v.as_array()) {
                            stages.extend(changes.iter().rev());
                        }
                    }
                    if !value.is_some_and(|v| v > 0.0) || wares.insert(g, 0.0).is_some() {
                        return Err(format!("trade {}: replace an existing supplier of wares only once", t.good));
                    }
                }
            }
        }
        for name in techniques.iter().map(|t| &t.method).chain(trades.iter().map(|t| &t.method)) {
            if ["method", "tech"].into_iter().filter_map(|k| all.get(k).and_then(|v| v.as_array())).flatten()
                .any(|v| v.get("name").and_then(|v| v.as_str()) == Some(name.as_str()))
            {
                return Err(format!("duplicate method or idea {name:?}"));
            }
        }
    }
    if (!trades.is_empty() || !techniques.is_empty()) && (!arm.methods || !arm.land || arm.prices == Prices::Today) {
        return Err("a new trade needs the whole world and prices from the cards".into());
    }
    let mut renamed = BTreeMap::new();
    for t in &trades {
        if let Some(s) = &t.separate_from {
            if !hand.keep_folded && !hand.fold_good.contains(&t.good)
                && renamed.insert(&s.good, &s.label).is_some_and(|label| label != &s.label)
            {
                return Err(format!("separate_from: conflicting names for the remaining {}", s.good));
            }
        }
        t.add(mx, &mut game, &mut hand)?;
    }
    for t in &techniques {
        t.add(mx, &mut game, &mut hand)?;
    }
    let opening = sales.map(toml::from_str::<Opening>).transpose().map_err(|e| format!("opening sales: {e}"))?;
    let stocks = opening.as_ref().map(|o| o.stocks(&game)).transpose()?;
    let (mut map, map_notes) = build_map(mx, &game, &hand)?;
    if hand.keep_folded && (trades.is_empty() || !hand.fold_good.is_empty()) {
        return Err("keep_folded needs at least one new trade and no fold_good".into());
    }
    for (i, good) in hand.fold_good.iter().enumerate() {
        if !trades.iter().any(|t| &t.good == good) || hand.fold_good[..i].contains(good) {
            return Err(format!("fold_good: {good:?} must name one new trade, once"));
        }
    }
    for (i, name) in hand.fixed_inputs.iter().enumerate() {
        if !arm.methods || hand.fixed_inputs[..i].contains(name)
            || !game.methods.iter().any(|m| &m.name == name) || !hand.method.get(name).is_some_and(|h| h.row.is_some())
        {
            return Err(format!("fixed_inputs: {name:?} must name one compiled method, once"));
        }
    }
    for (i, b) in hand.plant_bill.iter().enumerate() {
        if !arm.methods || hand.plant_bill[..i].iter().any(|old| old.method == b.method)
            || !game.methods.iter().any(|m| m.name == b.method) || !hand.method.get(&b.method).is_some_and(|h| h.row.is_some())
        {
            return Err(format!("plant_bill: {:?} must name one existing compiled method, once", b.method));
        }
    }
    if hand.keep_folded || !hand.fold_good.is_empty() {
        map.of.retain(|_, (name, _)| {
            if hand.keep_folded { !trades.iter().any(|t| t.good == *name) } else { !hand.fold_good.contains(name) }
        });
    }
    let cache = std::cell::RefCell::new(BTreeMap::new());
    let ch = &hand.chosen;
    // every method and sector of the game is in the hand file
    for m in &game.methods {
        let hm = hand.method.get(&m.name).ok_or_else(|| format!("data/hand.toml: no [method.{}]", m.name))?;
        if hm.row.is_some() == hm.keep.is_some() {
            return Err(format!("data/hand.toml: [method.{}] must say row or keep, not both nor neither", m.name));
        }
        if hm.keep.is_some() && hm.finish.is_some() {
            return Err(format!("data/hand.toml: [method.{}] cannot finish a kept method", m.name));
        }
    }
    let mut cards = Vec::new();
    let mut kept = Vec::new();
    for m in &game.methods {
        let hm = &hand.method[&m.name];
        match &hm.keep {
            Some(why) => kept.push((m.name.clone(), why.clone())),
            None => cards.push(method_card(mx, &game, &hand, &map, &cache, m, hm)?),
        }
    }
    for t in &techniques {
        let c = cards.iter().find(|c| c.method == t.method).unwrap();
        game.methods.iter_mut().find(|m| m.name == t.method).unwrap().k0 = t.size(mx, c)?;
    }
    let mut land = Vec::new();
    for s in &game.sectors {
        land.push(land_card(mx, &game, &hand, &map, &cache, s)?);
    }
    if arm.land {
        for l in &land {
            if !l.a.is_finite() {
                return Err(format!("data/hand.toml: no [measured.{}]: the land is compiled from the game's measured 1750 (--only methods writes the methods alone)", l.sector));
            }
        }
    }
    // the world's cards, as a run plays them
    let mut world = game.clone();
    if arm.methods {
        for c in &cards {
            let m = world.methods.iter_mut().find(|m| m.name == c.method).unwrap();
            m.inputs = c.inputs.clone();
            m.fixed_inputs = c.fixed_inputs;
            m.heat = c.heat;
            m.labor = c.labor;
            if let Some(k) = &c.capital {
                m.capital = k.clone();
            }
            if let Some(min) = c.min_capacity {
                m.min_capacity = min;
            }
        }
    }
    if arm.land {
        for l in &land {
            let s = world.sectors.iter_mut().find(|s| s.name == l.sector).unwrap();
            s.alpha = l.alpha;
            s.a = l.a;
        }
    }
    let scale = if arm.prices == Prices::Usual { Scale::Usual } else { Scale::Established };
    let rule = Rule { wage: ch.wage, margin: ch.margin, plant: ch.hurdle + ch.wear, scale };
    let land_price = |w: &Game, compiled: bool| -> BTreeMap<String, f64> {
        w.sectors.iter().map(|s| {
            let today = w.good(&s.good).map_or(f64::NAN, |g| g.price);
            let p = match land.iter().find(|l| l.sector == s.name) {
                // A delivered value already includes rent. Otherwise infer it from the labour share.
                Some(l) if compiled => match l.delivered_h {
                    Some(value) => value / HOURS_A_MONTH * ch.wage,
                    None => l.h / HOURS_A_MONTH * ch.wage / (1.0 - l.alpha),
                },
                _ => today,
            };
            (s.good.clone(), p)
        }).collect()
    };
    let mut fixed = land_price(&world, arm.land);
    let mut imports = Vec::new();
    for (good, h) in &hand.good {
        if let Some(price) = h.import_price {
            if world.good(good).is_none() || !price.is_finite() || price <= 0.0 {
                return Err(format!("[good.{good}]: import_price needs a known good and a positive finite price"));
            }
            if fixed.insert(good.clone(), price).is_some() {
                return Err(format!("[good.{good}]: land already prices this good"));
            }
            imports.push(good);
        }
    }
    let (p_world, mut by_world) = recursion(&world, &fixed, rule);
    for g in imports {
        by_world.insert(g.clone(), "delivered import price".into());
    }
    if arm.land {
        for l in &land {
            if let Some(value) = l.delivered_h {
                by_world.insert(l.good.clone(), format!("land, delivered at {value:.4} hours of wages a unit"));
            }
        }
    }
    let (p_game, by_game) = recursion(&base, &land_price(&base, false), rule);
    // hours a unit: the same sum in hours, no margin and no plant; the land at matter's hours (the world)
    // or the labour's share of its base price at the base wage (the game: the bridge's reading)
    let hrule = Rule { wage: HOURS_A_MONTH, margin: 0.0, plant: 0.0, scale: Scale::Usual };
    let h_land_world: BTreeMap<String, f64> = if arm.land {
        land.iter().map(|l| (l.good.clone(), l.h)).collect()
    } else {
        game.sectors.iter().map(|s| (s.good.clone(), (1.0 - s.alpha) * game.good(&s.good).unwrap().price / ch.wage * HOURS_A_MONTH)).collect()
    };
    let h_land_game: BTreeMap<String, f64> = game.sectors.iter().map(|s| (s.good.clone(), (1.0 - s.alpha) * game.good(&s.good).unwrap().price / ch.wage * HOURS_A_MONTH)).collect();
    let (h_world, _) = recursion(&world, &h_land_world, hrule);
    let (h_game, _) = recursion(&base, &h_land_game, hrule);
    // weights and mass
    let mut weights = Vec::new();
    for g in &game.goods {
        if let Some(t) = g.unit_t {
            let w = sig(t / 0.0181, 2);
            if (w - g.weight).abs() > 1e-9 {
                weights.push(format!("{}: {} from its unit_t, {} today", g.name, fmt(w), fmt(g.weight)));
            }
        }
    }
    let mut mass = Vec::new();
    for c in &cards {
        let Some(out) = game.unit_kg(&c.output) else { continue };
        let ins: f64 = c.acc.inputs.iter().map(|(k, v)| v * game.unit_kg(k).unwrap_or(f64::NAN)).sum();
        if !ins.is_finite() {
            continue;
        }
        let row = &mx.hm.rows[mx.row(&c.row).unwrap()];
        let air = row.ins.iter().any(|(g, _)| mx.hm.goods[*g].is_free()) || c.acc.folds.keys().any(|k| k == "air" || k == "water");
        if out > ins * 1.02 {
            mass.push((c.method.clone(), out, ins, air));
        }
    }
    // the share of hours resting on estimates: each compiled card's hours by the game's 1750 make is not at
    // hand here, so it is reckoned card by card, each weighted by its hours a unit (docs/worlds/matter.md at v0.6.0)
    let est_share = {
        let (mut h, mut e) = (0.0, 0.0);
        for c in &cards {
            h += c.acc.labour_h();
            e += c.acc.est_h();
        }
        for l in &land {
            h += l.acc.labour_h();
            e += l.acc.est_h();
        }
        if h > 0.0 { e / h } else { f64::NAN }
    };

    // ---------------------------------------------------------------- content.toml
    let mut ct = String::new();
    let size = format!("{} goods, {} land sectors and {} methods", game.goods.len(), game.sectors.len(), game.methods.len());
    let _ = writeln!(ct, "# THE MATTER WORLD (docs/worlds/matter.md at v0.6.0): {}{size} as matter writes", if trades.is_empty() { "today's " } else { "" });
    let _ = writeln!(ct, "# them, laid over the game's tree by name (`tree.world`). Written by the compile; do not edit it by hand:");
    let _ = writeln!(ct, "#");
    let _ = writeln!(ct, "#   cargo run --profile work -p isostate-matter --example compile -- --out data/worlds/matter{}{}", match (arm.methods, arm.land) {
        (true, false) => " --only methods",
        (false, true) => " --only land",
        _ => "",
    }, match arm.prices { Prices::Compiled => "", Prices::Usual => " --prices usual", Prices::Today => " --prices today" });
    let _ = writeln!(ct, "#");
    let _ = writeln!(ct, "# Matter is read with its hand pass on and every other switch off, at 1750 ({} rounds of the step's prices, {}).", mx.rounds, if mx.settled { "settled" } else { "NOT settled" });
    let _ = writeln!(ct, "# Each card is written for a new works of the usual size (K0) at the skill it is found with (A0): labour is");
    let _ = writeln!(ct, "# matter's worker-months times A0 over 1.8, inputs matter's times A0^0.35 over 1.1, heat matter's times the root");
    let _ = writeln!(ct, "# of A0 over 1.2, so that such a works uses what matter says. Heat is in units of the core's heat (timber's at");
    let _ = writeln!(ct, "# 1.0): the fuel matter's heat rows burn for it, at the core's own heat values. What a card rests on is in the");
    let _ = writeln!(ct, "# comment above it: matter's row, whether its hours are read or rest on estimates and fallbacks (the share), the");
    let _ = writeln!(ct, "# rows folded in for goods that are none of the world's, and its other outputs. \"hand\" marks a number kept by");
    let _ = writeln!(ct, "# hand from data/hand.toml; every key not written is today's, by name. No entry says `stage`: a world's entry");
    let _ = writeln!(ct, "# at stage 0 would be passed over.");
    if arm.methods && cards.iter().any(|c| c.fixed_inputs) {
        let _ = writeln!(ct, "# Exception for fixed_inputs. Materials use the bill directly, whatever the size, skill or management.");
    }
    if arm.prices == Prices::Compiled {
        let _ = writeln!(ct, "# Base prices use established works at A0 without the size premium. The physical cards still use K0.");
    }
    if hand.keep_folded {
        let _ = writeln!(ct, "# Comparison only. The extra trades are known but the buyers still do the work themselves.");
    } else if !hand.fold_good.is_empty() {
        let _ = writeln!(ct, "# Comparison only. The buyers still make these goods themselves: {}.", hand.fold_good.join(", "));
    }
    if hand.open_dear {
        let _ = writeln!(ct, "# Comparison only. Goods with no land sector or known maker open at the ceiling.");
    }
    if let Some(o) = &opening {
        let _ = writeln!(ct, "# Opening stocks from this world's sales on both starts ({}). The core opens with twice stock0 per head.", o.fingerprint);
    } else {
        let _ = writeln!(ct, "# Opening stocks inherited from the game. Use --opening game for this comparison.");
    }
    let _ = writeln!(ct, "\n[meta]\ngoods = [");
    for g in &game.goods {
        let mut keys = vec![format!("name = \"{}\"", g.name)];
        if let Some(label) = renamed.get(&g.name) {
            keys.push(format!("label = {label:?}"));
        }
        if let Some(t) = g.unit_t {
            keys.push(format!("weight = {}", fmt(sig(t / 0.0181, 2))));
        }
        let price = if arm.prices == Prices::Today { g.price } else { p_world[&g.name] };
        keys.push(format!("price = {}", fmt(price)));
        if hand.open_dear && !g.opens_dear
            && !game.sectors.iter().any(|s| s.good == g.name)
            && !game.methods.iter().any(|m| m.known && m.output == g.name)
        {
            keys.push("opens_dear = true".into());
        }
        if let Some(t) = trades.iter().find(|t| t.good == g.name) {
            if !(price.is_finite() && price > 0.0) {
                return Err(format!("trade {} has no positive base price", g.name));
            }
            keys.push(format!("label = {:?}, color = {:?}, unit_t = {}, decay = {}, begins = {:?}",
                t.label, t.color, t.kg / 1000.0, t.decay, t.method));
            if t.wares.as_ref().is_some_and(|w| w.shop_when_known) {
                keys.push("shop_when_known = true".into());
            }
        }
        if let Some(values) = &stocks {
            keys.push(format!("stock0 = {:.12e}", values[&g.name]));
        }
        let why = if arm.prices == Prices::Today { "price today's, by name (hand)".into() } else { format!("price by the cards' recursion ({})", by_world.get(&g.name).map(|s| s.as_str()).unwrap_or("-")) };
        let wt = if g.unit_t.is_some() { "weight its unit_t over grain's" } else { "weight today's (hand: no mass)" };
        let _ = writeln!(ct, "  {{ {} }},  # {why}; {wt}", keys.join(", "));
    }
    let _ = writeln!(ct, "]");
    if !wares.is_empty() {
        let _ = writeln!(ct, "\n[services.props]");
        for (g, value) in wares {
            let _ = writeln!(ct, "{g} = {{ wares = {} }}", fmt(value));
        }
    }
    if arm.land {
        for l in &land {
            if l.basket.is_empty() {
                let _ = writeln!(ct, "\n# {}: matter's {:?} ({} kg a unit); {:.4} hours a unit, {:.1} per cent on estimates or fallbacks; rent {:.4} hours a unit",
                    l.sector, l.row, fmt(l.per_unit), l.h, 100.0 * l.est_share, l.rent);
            } else {
                let _ = writeln!(ct, "\n# {}: the staple food, a basket of matter's foods by the diet (data/diet.toml; {} kg a unit); {:.4} hours a unit, {:.1} per cent on estimates or fallbacks; rent {:.4} hours a unit",
                    l.sector, fmt(l.per_unit), l.h, 100.0 * l.est_share, l.rent);
                for b in &l.basket {
                    let _ = writeln!(ct, "#   {b}");
                }
            }
            let m = &hand.measured[&l.sector];
            let at = if l.hands_of_row {
                format!("the row's own hectares, {} hands a square; f {}, mult {} from the game's 1750 (hand, measured)", fmt(l.hands), fmt(m.f), fmt(m.mult))
            } else {
                format!("the game's 1750 (hand, measured): L/lam {}, f {}, mult {}", fmt(m.l_over_lam), fmt(m.f), fmt(m.mult))
            };
            let _ = writeln!(ct, "# A at {at}; alpha {}", if l.alpha_from_rent { "from matter's rent" } else { "today's, by name (hand: matter charges no rent here)" });
            let _ = writeln!(ct, "[[sector]]\nname = \"{}\"", l.sector);
            if l.alpha_from_rent {
                let _ = writeln!(ct, "alpha = {}", fmt(l.alpha));
            }
            let _ = writeln!(ct, "A = {}", fmt(l.a));
        }
    }
    if arm.methods {
        for c in &cards {
            let gm = game.methods.iter().find(|m| m.name == c.method).unwrap();
            let _ = writeln!(ct, "\n# {}: matter's {:?} (from {}), {} of its units a unit; {:.4} hours a unit, {:.1} per cent on estimates or fallbacks{}",
                c.method, c.process(), c.year, fmt(c.per_unit), c.acc.labour_h(), 100.0 * (c.acc.est_h() / c.acc.labour_h().max(1e-300)),
                if c.acc.rent > 0.0 { format!("; rent of its sites {:.4} hours, in its labour", c.acc.rent) } else { String::new() });
            let folds: Vec<String> = c.acc.folds.iter().map(|(g, (r, q))| format!("{g} {:.4} by {r:?}", q)).collect();
            if !folds.is_empty() {
                let _ = writeln!(ct, "# folded: {}", folds.join("; "));
            }
            if !c.others.is_empty() {
                let _ = writeln!(ct, "# other outputs: {}", c.others.join("; "));
            }
            if !c.acc.dropped.is_empty() {
                let _ = writeln!(ct, "# dropped: {}", c.acc.dropped.keys().cloned().collect::<Vec<_>>().join("; "));
            }
            let trade = trades.iter().find(|t| t.method == c.method);
            let technique = techniques.iter().find(|t| t.method == c.method);
            // the least works of a row of the game's own: what a source names, else the hands of `Sizes`
            let k0 = if trade.is_none() && technique.is_none() {
                c.k0.clone().or_else(|| arm.sizes.as_ref().and_then(|s| s.k0(mx.row(&c.row), c.capital.is_some(), c.labor, gm.a0)))
            } else {
                None
            };
            let size_words = k0.as_ref().map_or("today's (hand)".to_string(), |(_, w)| format!("from {w}"));
            match &c.capital {
                Some(_) => {
                    let size = if trade.is_none() && technique.is_none() {
                        size_words.as_str()
                    } else if hand.plant_bill.iter().any(|b| b.method == c.method) {
                        "from the original plant's least size, per month"
                    } else {
                        "from the least plant, per month"
                    };
                    let _ = writeln!(ct, "# capital: matter's bill {}; K0 {size}{}", c.bill, if c.bill_left.is_empty() { String::new() } else { format!("; left out: {}", c.bill_left.join("; ")) });
                }
                None if k0.is_some() => {
                    let _ = writeln!(ct, "# capital today's (hand: no bill of matter's for this row); K0 {size_words}");
                }
                None => {
                    let _ = writeln!(ct, "# capital and K0 today's (hand: no bill of matter's for this row)");
                }
            }
            if let Some(t) = technique {
                let _ = writeln!(ct, "# Discovery by hand: {} of {}. No date or learning curve.", t.measure(), t.good);
            } else if trade.is_none() {
                let _ = writeln!(ct, "# A0 {}, Q0, b, discover, target and found_after today's (hand)", fmt(gm.a0));
            }
            let _ = writeln!(ct, "[[method]]\nname = \"{}\"\ninputs = {}\nheat = {}\nlabor = {}", c.method, table(&c.inputs), fmt(c.heat), fmt(c.labor));
            if let Some((k, _)) = &k0 {
                let _ = writeln!(ct, "K0 = {}", fmt(*k));
            }
            if c.fixed_inputs {
                let _ = writeln!(ct, "fixed_inputs = true");
            }
            if let Some(t) = trade {
                if !c.acc.dropped.is_empty() || c.capital.as_ref().is_none_or(|k| k.is_empty()) || c.inputs.contains_key(&c.output) {
                    return Err(format!("trade {} needs a complete bill without its own output", t.good));
                }
                for (g, name) in &t.fold {
                    if c.acc.folds.get(g).is_none_or(|(used, _)| used != name) {
                        return Err(format!("trade {}: fold of {g} did not reach the recipe", t.good));
                    }
                }
                let _ = writeln!(ct, "label = {:?}\noutput = {:?}\ngroup = {:?}\nknown = {}\nA0 = 1.0\nK0 = {}", t.works, t.good, t.group, gm.known, fmt(gm.k0));
                if !t.needs.is_empty() {
                    let _ = writeln!(ct, "needs = {:?}", t.needs);
                }
            } else if let Some(t) = technique {
                let _ = writeln!(ct, "label = {:?}\noutput = {:?}\ngroup = {:?}\nknown = false\nA0 = 1.0\nK0 = {}", t.works, t.good, t.group, fmt(gm.k0));
                let _ = writeln!(ct, "discover = {{ {} = {} }}", t.good, t.threshold());
                if !t.needs.is_empty() {
                    let _ = writeln!(ct, "needs = {:?}", t.needs);
                }
            } else if base.methods.iter().any(|m| m.name == c.method && m.output != c.output) {
                let _ = writeln!(ct, "output = {:?}", c.output);
            }
            if let Some(k) = &c.capital {
                let _ = writeln!(ct, "capital = {}", table(k));
            }
            if let Some(min) = c.min_capacity {
                // This is a threshold, so keep its exact value even when
                // the quantities per unit are rounded to four figures.
                let _ = writeln!(ct, "min_capacity = {min:?}");
            }
        }
    }

    // ---------------------------------------------------------------- tasks.toml
    let today = kinds_of(tasks)?;
    let mut tt = String::new();
    let _ = writeln!(tt, "# THE MATTER WORLD's classes of task (docs/worlds/matter.md at v0.6.0): data/tasks.toml with one kind for each method, named");
    let _ = writeln!(tt, "# by the method. A compiled method's shares are matter's hours by class over its row's total, at 1750 with the hand");
    let _ = writeln!(tt, "# pass; a method kept by hand keeps today's kind's. Written by the compile with content.toml; do not edit it by hand.");
    let _ = writeln!(tt, "# The classes, their spread and every machine for tasks are copied from data/tasks.toml as they stand (hand).\n");
    let head_start = tasks.find("[tasks]").ok_or("data/tasks.toml: no [tasks]")?;
    let after = &tasks[head_start..];
    let head_end = after.find("\n# ----").ok_or("data/tasks.toml: no divider after [tasks]")?;
    let _ = writeln!(tt, "{}\n", after[..head_end].trim_end());
    for m in &game.methods {
        let line = match cards.iter().find(|c| c.method == m.name) {
            Some(c) if c.own.iter().sum::<f64>() > 0.0 => {
                let _ = writeln!(tt, "# matter's {:?}, {:.1} per cent of its hours on estimates or fallbacks", c.process(), 100.0 * c.est_share);
                shares(&c.own)
            }
            _ => {
                let (k, s) = today.get(&m.name).ok_or_else(|| format!("data/tasks.toml names no kind for {}", m.name))?;
                let _ = writeln!(tt, "# today's kind {k:?} (hand{})", if cards.iter().any(|c| c.method == m.name) { ": matter's row has no kind" } else { "" });
                *s
            }
        };
        let _ = writeln!(tt, "[[kind]]\nname = \"{}\"\ntasks = {}\nmethods = [\"{}\"]\n", m.name, shares_text(&line), m.name);
    }
    let sec_start = tasks.find("[[sector]]").ok_or("data/tasks.toml: no [[sector]]")?;
    let uses_mark = tasks.find("# Machines for tasks").ok_or("data/tasks.toml: no machines for tasks")?;
    let uses_start = tasks[..uses_mark].rfind("# ----").ok_or("no divider before the machines")?;
    let _ = writeln!(tt, "# The land: today's lines (hand), and after them, so that they stand in place of today's, matter's split for each");
    let _ = writeln!(tt, "# compiled sector whose row's split is read from a source and rests on no estimate or fallback.\n");
    let _ = writeln!(tt, "{}\n", tasks[sec_start..uses_start].trim_end());
    if arm.land {
        for l in land.iter().filter(|l| l.est_share == 0.0 && l.own.iter().sum::<f64>() > 0.0) {
            let _ = writeln!(tt, "# matter's {:?}\n[[sector]]\nnames = [\"{}\"]\ntasks = {}\n", l.row, l.sector, shares_text(&shares(&l.own)));
        }
    }
    let _ = writeln!(tt, "# Every [[use]] below is copied as text from data/tasks.toml as of commit {tasks_commit} (hand).\n");
    let _ = write!(tt, "{}", &tasks[uses_start..]);

    // ---------------------------------------------------------------- sidecar.toml
    let mut sc = String::new();
    let _ = writeln!(sc, "# THE MATTER WORLD's sidecar (docs/worlds/matter.md at v0.6.0, docs/designs/matter-compile.md, \"A sidecar of what those");
    let _ = writeln!(sc, "# keys cannot hold\"): what matter says of this world that today's keys cannot hold. Read by nothing in a run. One");
    let _ = writeln!(sc, "# line an entry: the entry, what it would say, and the core piece whose key would take it.\n");
    let _ = writeln!(sc, "lines = [");
    let mut line = |entry: &str, says: &str, by: &str| {
        let _ = writeln!(sc, "  {{ entry = {entry:?}, says = {says:?}, key = {by:?} }},");
    };
    line("world", "every card is written for a new works of the usual size (K0) at the skill it is found with (A0): size and skill bend its materials, so mass holds there and at no other size", "a material input that does not shrink with size and skill; none agreed");
    line("world", &format!("matter prices plant at r = 0.06 plus one over its life; the core at its hurdle {} and wear {} a year", ch.hurdle, ch.wear), "step 5 (plant with a life, and the rate)");
    for c in &cards {
        for o in &c.others {
            line(&format!("method.{}", c.method), &format!("another output: {o}"), "interface 1's outputs; played with interface 2 (step 5)");
        }
        if !c.bill.is_empty() {
            line(&format!("method.{}", c.method), &format!("plant: {}", c.bill), "step 5 (a plant's life and least size)");
        }
        let bands: Vec<&String> = c.acc.folds.keys().filter(|k| k.starts_with("heat:")).collect();
        if !bands.is_empty() {
            line(&format!("method.{}", c.method), &format!("heat at {} C", bands.iter().map(|b| b.trim_start_matches("heat:")).collect::<Vec<_>>().join(", ")), "a band on a method and a reach on a fuel; none agreed");
        }
    }
    for (m, o, i, air) in &mass {
        line(&format!("method.{m}"), &format!("mass not kept: its unit weighs {o:.2} kg, its inputs {i:.2} kg{}", if *air { " (its row takes air or water)" } else { "" }), "the compile's own: a content mend");
    }
    for l in &land {
        line(&format!("sector.{}", l.sector), &format!("rent {:.4} hours a unit beside {:.4} hours of work: alpha {:.4}{}", l.rent, l.h, l.rent / (l.rent + l.h).max(1e-300),
            if l.alpha_from_rent { "" } else { " (matter charges no rent here; today's alpha written)" }), "the land's own rent; none agreed");
        if !l.left.is_empty() {
            line(&format!("sector.{}", l.sector), &format!("the row takes {} that the sector cannot", l.left.join(", ")), "inputs on a land sector; none agreed");
        }
    }
    // the staple food: what its basket leaves out, and the diets of the other periods, which one land card
    // cannot hold
    for gg in &game.goods {
        let Some(key) = hand.good.get(&gg.name).and_then(|g| g.diet.as_ref()) else { continue };
        let diet = read_diet(DIET)?;
        let b = &diet.basket[key];
        for lf in &b.left {
            line(&format!("good.{}", gg.name), &format!("the diet of {} without {}: {}", b.period, lf.name, lf.why), "goods of the island's own (step 5's content move); none agreed");
        }
        for p in diet.period.iter().filter(|p| p.key != b.period) {
            let tot: f64 = p.kcal;
            let gs: Vec<String> = Diet::groups(p).iter().map(|(g, k)| format!("{g} {:.0} per cent", 100.0 * k / tot)).collect();
            line(&format!("good.{}", gg.name), &format!("the diet of {} ({}, {:.0} kcal a head a day): {}", p.key, p.who, p.kcal, gs.join(", ")), "the content's era table (a land card by period); none agreed");
        }
    }
    if let Some(r) = mx.row("keep sheep (a sheep a year)") {
        let row = &mx.hm.rows[r];
        for &(g, q) in &row.outs {
            if mx.key(g) != "mat:wool" {
                line("sector.pasture", &format!("the sheep's {} {q:.3} a sheep a year beyond its wool", mx.key(g)), "interface 1's outputs on a sector; played with interface 2");
            }
        }
    }
    for gg in &game.goods {
        let Some(hg) = hand.good.get(&gg.name) else { continue };
        for dep in &hg.deposits {
            if let Some(di) = mx.e.d.deposits.iter().position(|d| &d.name == dep) {
                let ores: Vec<String> = mx.e.d.ores.iter().filter(|o| o.deposit == di).map(|o| format!("{} at {:.0} m", o.grade, o.depth_m)).collect();
                line(&format!("deposit.{dep}"), &format!("folded into {} ({})", gg.name, ores.join(", ")), "deposits as content (prospecting's S7)");
            }
        }
    }
    let placed: BTreeSet<&String> = hand.good.values().flat_map(|g| g.deposits.iter()).collect();
    for d in &mx.e.d.deposits {
        if !placed.contains(&d.name) {
            line(&format!("deposit.{}", d.name), "unplaced: no field of the world stands for it", "deposits as content (prospecting's S7)");
        }
    }
    line("ideas", "each idea's parents and source, from matter's inventions: not written by this compile (left to the last, and not reached)", "parents and source on an idea (step 4)");
    let _ = writeln!(sc, "]");

    // ---------------------------------------------------------------- params.toml
    let mut pt = String::new();
    let _ = writeln!(pt, "# THE MATTER WORLD (docs/worlds/matter.md at v0.6.0): {}{size} as matter writes them.", if trades.is_empty() { "today's " } else { "" });
    let _ = writeln!(pt, "# Laid over the game's rules with --params; the paths are from the repository's root, where the command is run.");
    let _ = writeln!(pt, "# Compiled by");
    let _ = writeln!(pt, "#");
    let _ = writeln!(pt, "#   cargo run --profile work -p isostate-matter --example compile -- --out data/worlds/matter");
    let _ = writeln!(pt, "#");
    let _ = writeln!(pt, "# and played by");
    let _ = writeln!(pt, "#");
    let _ = writeln!(pt, "#   isostate-core sweep --seeds gate --rules game --start settled,landfall --end-year 2050 \\");
    let _ = writeln!(pt, "#       --params data/worlds/matter/params.toml --out runs/worlds/matter");
    if let Some(cap) = ch.works_capacity {
        if cap == 0 {
            return Err("[chosen]: works_capacity must be positive".into());
        }
        let _ = writeln!(pt, "\n# A closed works keeps its number. Check works_slots_used at the end of the run.");
        let _ = writeln!(pt, "F_max = {cap}");
    }
    if let Some(stock) = ch.standing_timber_t_ha.filter(|_| arm.land) {
        // The core draws timber against this many units times the share of the cell and its cover
        // (econ.rs). Each cell is two kilometres square (docs/rules/land.md).
        let kg = game.unit_kg("timber").ok_or("timber has no mass")?;
        let capacity = stock * 400.0 * 1000.0 / kg;
        if !capacity.is_finite() || capacity <= 0.0 {
            return Err("[chosen]: standing_timber_t_ha must give a positive finite forest capacity".into());
        }
        let _ = writeln!(pt, "\n# A full cell of woodland holds 400 ha at {stock} t/ha, in units of {kg} kg (data/hand.toml).");
        let _ = writeln!(pt, "forest_capacity = {capacity:.12e}");
    }
    let _ = writeln!(pt, "\n[tree]\n# the overlay: each of today's goods, sectors and methods, by name\nworld = \"data/worlds/matter/content.toml\"");
    let _ = writeln!(pt, "\n[tasks]\n# one kind for each method, with matter's split by class\nfile = \"data/worlds/matter/tasks.toml\"");

    if let Some(o) = &opening {
        let found = fingerprint::fingerprint(content, tasks, &ct, &tt, &pt)?;
        if o.fingerprint != found {
            return Err(format!("opening sales: stale table for {} (world {found}). Compile with --opening game and measure it with the core's opening_sales example", o.fingerprint));
        }
    }

    // ---------------------------------------------------------------- the gap table
    let mut gap = gap_table(mx, &base, &world, &cards, &land, &kept, arm, (&p_world, &p_game), (&h_world, &h_game), (&by_world, &by_game), &map_notes, &weights, &mass, est_share);
    for t in &trades {
        let m = world.methods.iter().find(|m| m.name == t.method).unwrap();
        let _ = writeln!(gap, "\n### {} ({})\n\n{} kg per unit, {:.4} hours along the chain, base price {}. {} units per month at the least works. Inputs {}.",
            t.label, t.method, t.kg, h_world[&t.good], fmt(p_world[&t.good]), fmt(m.k0), table(&m.inputs));
    }
    for t in &techniques {
        let m = world.methods.iter().find(|m| m.name == t.method).unwrap();
        let _ = writeln!(gap, "\n### {} ({})\n\n{} units of {} per month at the least works. Inputs {}. Discovery at {}. Parents {:?}.",
            t.works, t.method, fmt(m.k0), t.good, table(&m.inputs), t.measure(), t.needs);
    }
    let files = vec![("params.toml".to_string(), pt), ("content.toml".to_string(), ct), ("tasks.toml".to_string(), tt), ("sidecar.toml".to_string(), sc)];
    Ok(Written { files, gap, cards, land, kept, mass, weights, est_share })
}

/// The gap table (docs/worlds/matter.md at v0.6.0): each good's hours a unit, the game's beside the world's and
/// history's; each method's card, the game's beside the world's; each land sector's alpha and A; each base
/// price three ways.
#[allow(clippy::too_many_arguments)]
fn gap_table(mx: &Matter, game: &Game, world: &Game, cards: &[Card], land: &[Land], kept: &[(String, String)], arm: &Arm, p: (&BTreeMap<String, f64>, &BTreeMap<String, f64>),
    h: (&BTreeMap<String, f64>, &BTreeMap<String, f64>), by: (&BTreeMap<String, String>, &BTreeMap<String, String>), notes: &[String], weights: &[String], mass: &[(String, f64, f64, bool)], est: f64) -> String {
    let f = |x: f64| if !x.is_finite() { "-".to_string() } else if x == 0.0 { "0".into() } else if x.abs() >= 100.0 { format!("{x:.0}") } else if x.abs() >= 1.0 { format!("{x:.2}") } else { format!("{:.3}", sig(x, 3)) };
    let r = |a: f64, b: f64| if a.is_finite() && b.is_finite() && b > 0.0 { let x = a / b; if x < 0.1 { format!("{:.2e}", x) } else { format!("{x:.2}") } } else { "-".into() };
    let mut s = String::new();
    let _ = writeln!(s, "## The gap table\n");
    let _ = writeln!(s, "Matter at 1750 with its hand pass: {} rounds of the step's prices, {}. Compiled: {} methods and {} land sectors; kept by hand: {} methods. Hours resting on estimates or fallbacks: {:.1} per cent of the compiled cards' hours a unit, summed.\n",
        mx.rounds, if mx.settled { "settled" } else { "not settled" }, cards.len(), if arm.land { land.len() } else { 0 }, kept.len(), 100.0 * est);
    let _ = writeln!(s, "### Hours a unit, by each good's chain in 1750\n");
    let _ = writeln!(s, "A new works of the usual size; the game's land at the labour's share of its base price at the base wage, the world's at matter's hours. History's where a read ruler gives one near 1750 (matter's `data/rulers.toml`).\n");
    let _ = writeln!(s, "| good | a unit | the game | the world | world / game | history | history's ruler |\n|---|---|---|---|---|---|---|");
    for g in &game.goods {
        let unit = g.unit_t.map(|t| format!("{:.1} kg", t * 1000.0)).unwrap_or_else(|| "no mass".into());
        let (hh, key) = match (crate::rulers::bridge_hours(&g.name, 1750), g.unit_t) {
            (Some((h_t, k, y)), Some(t)) => (h_t * t, format!("{k} {y}")),
            _ => (f64::NAN, String::new()),
        };
        let _ = writeln!(s, "| {} | {unit} | {} | {} | {} | {} | {key} |", g.name, f(h.1[&g.name]), f(h.0[&g.name]), r(h.0[&g.name], h.1[&g.name]), f(hh));
    }
    let _ = writeln!(s, "\n### The methods' cards, the game's beside the world's\n");
    let _ = writeln!(s, "Labour in worker-months, inputs in units, heat in units of heat, capital in units a unit of monthly capacity; each as the card is written. Matter's row and its hours a unit (before size and skill) beside.\n");
    let _ = writeln!(s, "| method | labour: game, world | inputs: game | inputs: world | heat: game, world | capital: game | capital: world | matter's row (hours a unit) |\n|---|---|---|---|---|---|---|---|");
    let tbl = |m: &BTreeMap<String, f64>| m.iter().map(|(k, v)| format!("{} {k}", f(*v))).collect::<Vec<_>>().join(", ");
    for gm in &game.methods {
        let wm = world.methods.iter().find(|m| m.name == gm.name).unwrap();
        match cards.iter().find(|c| c.method == gm.name) {
            Some(c) if arm.methods => {
                let _ = writeln!(s, "| {} | {}, {} | {} | {} | {}, {} | {} | {} | {} ({}) |", gm.name, f(gm.labor), f(wm.labor), tbl(&gm.inputs), tbl(&wm.inputs), f(gm.heat), f(wm.heat), tbl(&gm.capital),
                    if c.capital.is_some() { tbl(&wm.capital) } else { "today's".into() }, c.process(), f(c.acc.labour_h()));
            }
            _ => {
                let why = kept.iter().find(|k| k.0 == gm.name).map(|k| k.1.as_str()).unwrap_or("not compiled in this arm");
                let _ = writeln!(s, "| {} | {}, kept | {} | kept | {}, kept | {} | kept | kept: {why} |", gm.name, f(gm.labor), tbl(&gm.inputs), f(gm.heat), tbl(&gm.capital));
            }
        }
    }
    let _ = writeln!(s, "\n### The land\n");
    let _ = writeln!(s, "| sector | matter's row | hours a unit | rent a unit (hours) | alpha: game, world | A: game, world | on estimates |\n|---|---|---|---|---|---|---|");
    for l in land {
        let gs = game.sectors.iter().find(|x| x.name == l.sector).unwrap();
        let row = if l.basket.is_empty() { l.row.clone() } else { "the staple food (data/diet.toml)".into() };
        let _ = writeln!(s, "| {} | {} | {} | {} | {}, {} | {}, {} | {:.0} per cent |", l.sector, row, f(l.h), f(l.rent), f(gs.alpha), f(l.alpha), f(gs.a), if arm.land { f(l.a) } else { "today's".into() }, 100.0 * l.est_share);
    }
    for l in land.iter().filter(|l| !l.basket.is_empty()) {
        let _ = writeln!(s, "\n### The staple food\n\nThe {} sector's {} is a basket of matter's foods by the diet (data/diet.toml), {} kg a unit:\n", l.sector, l.good, f(l.per_unit));
        for b in &l.basket {
            let _ = writeln!(s, "- {b}");
        }
    }
    let _ = writeln!(s, "\n### Base prices three ways\n");
    let scale = if arm.prices == Prices::Usual { "at K0" } else { "without a size premium" };
    let _ = writeln!(s, "Today's prices beside the recursion over each set of cards, {scale} at initial skill. The game keeps its land prices. The world takes any import quotations as given.\n");
    let _ = writeln!(s, "| good | today's | the world's | by | the game's cards | by | the game's cards / today's |\n|---|---|---|---|---|---|---|");
    for g in &game.goods {
        let _ = writeln!(s, "| {} | {} | {} | {} | {} | {} | {} |", g.name, f(g.price), f(p.0[&g.name]), by.0.get(&g.name).map(|x| x.as_str()).unwrap_or("-"), f(p.1[&g.name]), by.1.get(&g.name).map(|x| x.as_str()).unwrap_or("-"), r(p.1[&g.name], g.price));
    }
    if !weights.is_empty() || !notes.is_empty() || !mass.is_empty() {
        let _ = writeln!(s, "\n### Checks\n");
        for w in weights {
            let _ = writeln!(s, "- weight: {w}");
        }
        for n in notes {
            let _ = writeln!(s, "- map: {n}");
        }
        for (m, o, i, air) in mass {
            let _ = writeln!(s, "- mass: {m}'s unit weighs {o:.2} kg, its inputs {i:.2} kg{}", if *air { " (its row takes air or water)" } else { "" });
        }
    }
    s
}

/// The commit `data/tasks.toml` was last changed in, by git, from the repository's root; "unknown" where git
/// cannot say.
pub fn tasks_commit(root: &std::path::Path) -> String {
    std::process::Command::new("git").args(["log", "-1", "--format=%h", "--abbrev=9", "--", "data/tasks.toml"]).current_dir(root).output().ok()
        .filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "unknown".into())
}
