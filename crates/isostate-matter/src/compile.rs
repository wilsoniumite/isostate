//! The compile (docs/worlds/matter.md): matter writes today's goods, land sectors and methods as a world the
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
use crate::tasks::{self, RowSplit, CLASSES};
use crate::{history, kinds, worlds};

/// A hand-month, hours: 26 days of 8 (`haul::HOURS_A_MONTH`).
pub const HOURS_A_MONTH: f64 = 208.0;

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

/// What a compile writes, and how.
#[derive(Clone, Debug, PartialEq)]
pub enum Prices {
    /// each good's base price from the cards' own cost recursion
    Compiled,
    /// today's base prices, by name (the arm)
    Today,
}

/// Which parts a compile writes: the methods, the land, and the prices' rule.
#[derive(Clone, Debug)]
pub struct Arm {
    pub methods: bool,
    pub land: bool,
    pub prices: Prices,
}

impl Default for Arm {
    fn default() -> Arm {
        Arm { methods: true, land: true, prices: Prices::Compiled }
    }
}

/// A compiled world: its files by name, and the gap table as markdown.
pub struct Written {
    pub files: Vec<(String, String)>,
    pub gap: String,
}

/// Compile the world (see the module's head).
pub fn compile(mx: &Matter, content: &str, tasks: &str, hand: &str, arm: &Arm) -> Result<Written, String> {
    let _ = (mx, content, tasks, hand, arm);
    Err("not yet".into())
}
