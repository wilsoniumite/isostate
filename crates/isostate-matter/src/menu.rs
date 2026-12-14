//! The menu: goods and the rows that make them. One menu, whoever wrote the
//! rows (nature's rules here; principles and inventions in later stages).
//!
//! A good is an ore, a crushed ore, a mineral, a compound, an energy good (heat at
//! a temperature, work, electricity, in MJ), a free good (air, water) or a
//! mixture: a list of elements each in one form (as metal, oxide, chloride, ...).
//! A mixture of one element in one form IS that element or that compound, so the
//! chains from a mineral and the chains from a pure reagent meet in one good.
//!
//! A row takes goods, labour (hours) and the use of sites (deposits, land, falls
//! of water, wind), and gives goods and waste. Every row is scaled so that the
//! larger of its inputs' and outputs' mass is one kilogram (an energy row: one MJ
//! out), so that the atoms' books can be held to 1e-9 of a mole.

use std::collections::HashMap;

use crate::capability::Req;
use crate::Data;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Form {
    Metal,
    Oxide,
    Chloride,
    Fluoride,
    Sulfate,
    Carbonate,
    Hydroxide,
    Carbide,
}

impl Form {
    pub fn role(self) -> &'static str {
        match self {
            Form::Metal => "element",
            Form::Oxide => "oxide",
            Form::Chloride => "chloride",
            Form::Fluoride => "fluoride",
            Form::Sulfate => "sulfate",
            Form::Carbonate => "carbonate",
            Form::Hydroxide => "hydroxide",
            Form::Carbide => "carbide",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Ore(usize),
    Crushed(usize),
    Mineral(usize),
    /// a listed compound that is not an element's canonical form (a reagent: H2SO4, NaCN, cryolite)
    Compound(usize),
    /// elements each in a form, moles per kg
    Mix(Vec<(usize, Form, f64)>),
    Heat(u32),
    Work,
    Electricity,
    Air,
    Water,
}

#[derive(Clone, Debug)]
pub struct Good {
    pub name: String,
    pub kind: Kind,
    /// moles of each element in a kilogram (empty for the energy goods)
    pub atoms: Vec<f64>,
}

impl Good {
    pub fn is_energy(&self) -> bool {
        matches!(self.kind, Kind::Heat(_) | Kind::Work | Kind::Electricity)
    }
    pub fn is_free(&self) -> bool {
        matches!(self.kind, Kind::Air | Kind::Water)
    }
    /// The element this good is, if it is one pure element.
    pub fn element(&self) -> Option<usize> {
        match &self.kind {
            Kind::Mix(c) if c.len() == 1 && c[0].1 == Form::Metal => Some(c[0].0),
            _ => None,
        }
    }
}

/// A site: what no row makes (a deposit's ore, land, a fall of water, wind). Its capacity is a
/// year's use; None is unbounded.
#[derive(Clone, Debug)]
pub struct Site {
    pub name: String,
    pub cap: Option<f64>,
    pub unit: &'static str,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub class: &'static str,
    pub name: String,
    pub ins: Vec<(usize, f64)>,
    pub outs: Vec<(usize, f64)>,
    /// what is thrown away, each with its atoms (moles)
    pub waste: Vec<(String, Vec<f64>)>,
    pub labour: f64,
    pub plant: f64,
    pub sites: Vec<(usize, f64)>,
    pub req: Req,
    /// the output the row is written for (for names, the recursion's choice and the reports)
    pub main: usize,
}

impl Row {
    /// Hours: labour and plant (the plant is a charge of hours, stated in rules.rs).
    pub fn hours(&self) -> f64 {
        self.labour + self.plant
    }
    pub fn out_of(&self, g: usize) -> f64 {
        self.outs.iter().filter(|o| o.0 == g).map(|o| o.1).sum::<f64>()
    }
    pub fn in_of(&self, g: usize) -> f64 {
        self.ins.iter().filter(|o| o.0 == g).map(|o| o.1).sum::<f64>()
    }
}

/// What `Menu::rekey` found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rekeyed {
    /// rows the map did not file under their own key, by index
    pub moved: Vec<usize>,
    /// entries of the old map that named a row under a key no longer its own
    pub stale: usize,
    /// pairs of rows that share a key: (the row filed, the later row)
    pub shared: Vec<(usize, usize)>,
}

#[derive(Clone, Debug, Default)]
pub struct Menu {
    pub goods: Vec<Good>,
    pub index: HashMap<String, usize>,
    pub rows: Vec<Row>,
    pub sites: Vec<Site>,
    pub site_index: HashMap<String, usize>,
    row_keys: HashMap<String, usize>,
}

impl Menu {
    pub fn good(&self, key: &str) -> Option<usize> {
        self.index.get(key).copied()
    }

    /// Add a good under a key, or return the one already there.
    pub fn add_good(&mut self, key: String, g: Good) -> (usize, bool) {
        if let Some(&i) = self.index.get(&key) {
            return (i, false);
        }
        let i = self.goods.len();
        self.goods.push(g);
        self.index.insert(key, i);
        (i, true)
    }

    pub fn add_site(&mut self, name: &str, cap: Option<f64>, unit: &'static str) -> usize {
        if let Some(&i) = self.site_index.get(name) {
            return i;
        }
        let i = self.sites.len();
        self.sites.push(Site { name: name.to_string(), cap, unit });
        self.site_index.insert(name.to_string(), i);
        i
    }

    /// A row's key: what makes two rows one. It is everything a solve reads: the class, the inputs and
    /// outputs, the labour, the plant and the sites, each rounded to 1e-9, and the requirements (the keys,
    /// the heat to a tenth of a degree, the engine, the depth and how it is dug). It leaves out the name, the
    /// main output and the waste, which no solve reads: the first two label a row, and its waste follows from
    /// its inputs and outputs by the atoms' books. Two rows alike in all of it are one process written twice,
    /// and are kept once, since the run's logit (`history::shares`) weighs each row once.
    pub fn row_key(r: &Row) -> String {
        let q = |x: f64| (x * 1e9).round() as i64;
        let list = |l: &[(usize, f64)]| l.iter().map(|x| (x.0, q(x.1))).collect::<Vec<_>>();
        format!("{}|{:?}|{:?}|{:?}|{:?}|{}|{}|{:?}|{}|{}|{:?}", r.class, list(&r.ins), list(&r.outs), r.req.keys, (r.req.t_c * 10.0).round() as i64,
            q(r.labour), q(r.plant), list(&r.sites), q(r.req.engine), q(r.req.depth_m), r.req.dug)
    }

    /// The row filed under a key, if any.
    pub fn keyed(&self, key: &str) -> Option<usize> {
        self.row_keys.get(key).copied()
    }

    /// File every row again under its key as it now is. A row changed in place after `add_row` (stage 1's
    /// burn rows take their hours so; carting lays its lead and drilling its method on rows already
    /// filed) keeps its old key in the map until this is called, and a later `add_row` with that old key
    /// would be given the changed row. Returns the rows whose key moved (a row the map did not file under
    /// its own key, or not at all), the entries that named a row under a key no longer its own, and any
    /// pairs of rows that now share a key: of such a pair the first is filed, and no row is removed.
    pub fn rekey(&mut self) -> Rekeyed {
        let mut out = Rekeyed::default();
        let mut keys: HashMap<String, usize> = HashMap::with_capacity(self.rows.len());
        for (i, r) in self.rows.iter().enumerate() {
            let k = Menu::row_key(r);
            if self.row_keys.get(&k) != Some(&i) {
                out.moved.push(i);
            }
            if let Some(&j) = keys.get(&k) {
                out.shared.push((j, i));
            } else {
                keys.insert(k, i);
            }
        }
        out.stale = self.row_keys.iter().filter(|(k, i)| keys.get(*k) != Some(*i)).count();
        self.row_keys = keys;
        out
    }

    /// Add a row unless one with the same key (`Menu::row_key`) is there, and return its index, or the
    /// index of the row already there. The row is scaled to its stated size first (see the module's head).
    pub fn add_row(&mut self, mut r: Row) -> Option<usize> {
        let mass = |list: &[(usize, f64)], goods: &[Good]| -> f64 {
            list.iter().filter(|x| !goods[x.0].is_energy()).map(|x| x.1).sum::<f64>()
        };
        let energy_out: f64 = r.outs.iter().filter(|x| self.goods[x.0].is_energy()).map(|x| x.1).sum();
        let scale_base = mass(&r.ins, &self.goods).max(mass(&r.outs, &self.goods));
        let s = if scale_base > 0.0 { 1.0 / scale_base } else if energy_out > 0.0 { 1.0 / energy_out } else { 1.0 };
        if !(s.is_finite()) || s <= 0.0 {
            return None;
        }
        for x in r.ins.iter_mut().chain(r.outs.iter_mut()) {
            x.1 *= s;
        }
        for w in r.waste.iter_mut() {
            for a in w.1.iter_mut() {
                *a *= s;
            }
        }
        r.labour *= s;
        r.plant *= s;
        for x in r.sites.iter_mut() {
            x.1 *= s;
        }
        r.ins.retain(|x| x.1 > 0.0);
        r.outs.retain(|x| x.1 > 0.0);
        if r.outs.is_empty() || r.ins.iter().chain(&r.outs).any(|x| !x.1.is_finite()) {
            return None;
        }
        let key = Menu::row_key(&r);
        if let Some(&i) = self.row_keys.get(&key) {
            return Some(i);
        }
        let i = self.rows.len();
        self.rows.push(r);
        self.row_keys.insert(key, i);
        Some(i)
    }

    /// The atoms a row leaves unaccounted: inputs less outputs less waste, moles. Zero to 1e-9
    /// for every row the rules write (the test `atoms`).
    pub fn imbalance(&self, r: &Row, n_el: usize) -> Vec<f64> {
        let mut v = vec![0.0; n_el];
        if self.from_nature(r) {
            return v;
        }
        for &(g, q) in &r.ins {
            for (a, x) in v.iter_mut().zip(&self.goods[g].atoms) {
                *a += q * x;
            }
        }
        for &(g, q) in &r.outs {
            for (a, x) in v.iter_mut().zip(&self.goods[g].atoms) {
                *a -= q * x;
            }
        }
        for (_, w) in &r.waste {
            for (a, x) in v.iter_mut().zip(w) {
                *a -= x;
            }
        }
        v
    }

    /// A row of nature's: one that takes no material and brings atoms in from a site or from the
    /// sky (a mine, a forest, a field or a fishery, the air and water drawn). Every other row conserves atoms.
    pub fn from_nature(&self, r: &Row) -> bool {
        let material_in = r.ins.iter().any(|x| !self.goods[x.0].atoms.is_empty());
        !material_in && (!r.sites.is_empty() || r.class == "free") && matches!(r.class, "mine" | "forest" | "free" | "farm")
    }

    /// Rows a capability allows.
    pub fn allowed(&self, cap: &crate::capability::Capability) -> Vec<bool> {
        self.rows.iter().map(|r| cap.allows(&r.req)).collect()
    }

    /// Count rows by class, in the order classes first appear.
    pub fn by_class(&self) -> Vec<(&'static str, usize)> {
        let mut out: Vec<(&'static str, usize)> = Vec::new();
        for r in &self.rows {
            if let Some(x) = out.iter_mut().find(|x| x.0 == r.class) {
                x.1 += 1;
            } else {
                out.push((r.class, 1));
            }
        }
        out
    }

    /// Goods that are pure elements: (element, good).
    pub fn elements(&self) -> Vec<(usize, usize)> {
        self.goods.iter().enumerate().filter_map(|(i, g)| g.element().map(|e| (e, i))).collect()
    }

    /// A good's mass of an element per kg of good.
    pub fn element_kg(&self, d: &Data, g: usize, e: usize) -> f64 {
        self.goods[g].atoms.get(e).copied().unwrap_or(0.0) * d.el.list[e].mass / 1000.0
    }
}
