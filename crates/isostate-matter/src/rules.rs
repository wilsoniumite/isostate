//! Chemistry as rules that write rows. Each process class is a function that,
//! given a good, writes the rows the class allows, by stoichiometry, with its
//! requirements (the heat's temperature, keys known, reagents) and its yields and
//! losses as named numbers. Every row conserves atoms: what a rule does not put in
//! an output it lists as waste, element by element.
//!
//! Labour and plant (the stated measure of complexity): a class has a number of
//! unit operations `ops`; each operation costs `H_OP` hours of labour for each
//! tonne of solid it handles, and the same again as a charge for plant (the hours
//! that built and keep it, spread over its life). The hours are those of a
//! mechanised works around 1900, the same at every capability: a capability
//! changes which rows exist, not how fast a row's workers are.

use std::collections::BTreeMap;

use crate::capability::Req;
use crate::deposits::Ore;
use crate::energy::{self, Blast, BANDS};
use crate::menu::{Form, Good, Kind, Menu, Row};
use crate::thermo::{Sp, Thermo, K0};
use crate::Data;

/// Hours of labour (and again of plant) for one unit operation on one tonne.
pub const H_OP: f64 = 0.5;
/// The heat capacity of a solid charge, MJ/(kg K) (a round number for rock, ore and metal).
pub const CP: f64 = 0.001;
/// Faraday's constant, C/mol.
pub const F: f64 = 96485.0;

/// The volatile oxides: (element, the temperature its canonical oxide boils or sublimes at, C)
/// (CRC Handbook, section 4).
pub const VOLATILE_OXIDES: [(&str, f64); 6] = [("As", 465.0), ("Se", 315.0), ("Re", 360.0), ("Os", 130.0), ("Mo", 1155.0), ("Tl", 1080.0)];

/// Metals that dissolve carbon and melt low with it: (element, the eutectic's melting point, C)
/// (the Fe-C, Ni-C, Co-C and Mn-C phase diagrams).
pub const CARBON_EUTECTIC: [(&str, f64); 4] = [("Fe", 1147.0), ("Ni", 1326.0), ("Co", 1320.0), ("Mn", 1215.0)];

/// A slag of the common gangue melts with lime or silica added from about this temperature, C
/// (the fayalite and lime-silica slags: 1150 to 1250).
pub const SLAG_C: f64 = 1150.0;

/// What a metal does when an oxide is heated with carbon at a temperature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fate {
    Stays,
    Metal,
    Carbide,
}

/// Per element, worked out once: the carbon reduction's onsets (K).
#[derive(Clone, Debug, Default)]
pub struct Redox {
    pub low: Option<usize>,
    pub oxide: Option<usize>,
    pub carbide: Option<usize>,
    pub metal_onset: Option<f64>,
    pub carbide_onset: Option<f64>,
    pub via_onset: Option<f64>,
    pub h2_onset: Option<f64>,
}

pub struct Builder<'a> {
    pub d: &'a Data,
    pub th: Thermo<'a>,
    pub m: Menu,
    pub redox: Vec<Redox>,
    /// goods made since the rules last ran on them
    pub fresh: Vec<usize>,
    /// a restriction to the goods holding these elements (top-down generation); None is all
    pub only: Option<Vec<bool>>,
}

fn sp_c(d: &Data, name: &str) -> Sp {
    Sp::C(d.cp.idx(name))
}

impl<'a> Builder<'a> {
    pub fn new(d: &'a Data) -> Builder<'a> {
        let th = Thermo { el: &d.el, cp: &d.cp };
        let mut redox = vec![Redox::default(); d.el.n()];
        let c = d.el.idx("C");
        let co = sp_c(d, "CO");
        let h = d.el.idx("H");
        let h2o = sp_c(d, "H2O");
        for e in 0..d.el.n() {
            let low = d.cp.canonical(e, "low");
            let carbide = d.cp.canonical(e, "carbide");
            let mut r = Redox { low, oxide: d.cp.canonical(e, "oxide"), carbide, ..Default::default() };
            if let Some(lo) = low {
                if let Ok(rx) = th.balance(&[Sp::C(lo), Sp::E(c)], &[Sp::E(e), co], 0) {
                    r.metal_onset = th.onset(&rx, 3600.0);
                }
                if let Ok(rx) = th.balance(&[Sp::C(lo), Sp::E(h)], &[Sp::E(e), h2o], 0) {
                    r.h2_onset = th.onset(&rx, 1600.0);
                }
                if let Some(cb) = carbide {
                    if let Ok(rx) = th.balance(&[Sp::C(lo), Sp::E(c)], &[Sp::C(cb), co], 0) {
                        r.carbide_onset = th.onset(&rx, 3600.0);
                    }
                    if let Ok(rx) = th.balance(&[Sp::C(lo), Sp::C(cb)], &[Sp::E(e), co], 0) {
                        r.via_onset = th.onset(&rx, 3600.0);
                    }
                }
            }
            redox[e] = r;
        }
        Builder { d, th, m: Menu::default(), redox, fresh: Vec::new(), only: None }
    }

    // ---------- goods ----------

    fn push(&mut self, key: String, g: Good) -> usize {
        let (i, new) = self.m.add_good(key, g);
        if new {
            self.fresh.push(i);
        }
        i
    }

    pub fn sym(&self, e: usize) -> &str {
        &self.d.el.list[e].sym
    }

    /// The atoms of one mole of an element in a form (its canonical compound divided by the
    /// element's count in it); None if the element has no such compound.
    pub fn unit_atoms(&self, e: usize, f: Form) -> Option<Vec<f64>> {
        if f == Form::Metal {
            let mut v = vec![0.0; self.d.el.n()];
            v[e] = 1.0;
            return Some(v);
        }
        let c = self.d.cp.canonical(e, f.role())?;
        let cc = &self.d.cp.list[c];
        Some(cc.atoms.iter().map(|a| a / cc.atoms[e]).collect())
    }

    pub fn unit_kg(&self, e: usize, f: Form) -> Option<f64> {
        self.unit_atoms(e, f).map(|a| self.d.el.mass_kg(&a))
    }

    pub fn element(&mut self, e: usize) -> usize {
        let el = &self.d.el.list[e];
        let mut atoms = vec![0.0; self.d.el.n()];
        atoms[e] = 1000.0 / el.mass;
        let g = Good { name: el.name.clone(), kind: Kind::Mix(vec![(e, Form::Metal, 1000.0 / el.mass)]), atoms };
        self.push(format!("el:{}", el.sym), g)
    }

    pub fn el_sym(&mut self, s: &str) -> usize {
        let e = self.d.el.idx(s);
        self.element(e)
    }

    /// An element's canonical compound in a form as a good (the element itself for Metal).
    pub fn canon(&mut self, e: usize, f: Form) -> Option<usize> {
        if f == Form::Metal {
            return Some(self.element(e));
        }
        let c = self.d.cp.canonical(e, f.role())?;
        let cc = &self.d.cp.list[c];
        let per_kg = 1.0 / cc.molar_kg;
        let atoms: Vec<f64> = cc.atoms.iter().map(|a| a * per_kg).collect();
        let n = cc.atoms[e] * per_kg;
        let g = Good { name: cc.name.clone(), kind: Kind::Mix(vec![(e, f, n)]), atoms };
        Some(self.push(format!("cp:{:?}:{}", f, self.d.el.list[e].sym), g))
    }

    /// A listed compound as a good: its element's canonical good if it is one, else a reagent.
    pub fn compound(&mut self, name: &str) -> usize {
        let ci = self.d.cp.idx(name);
        let cc = &self.d.cp.list[ci];
        if let Some(e) = cc.metal {
            for f in [Form::Oxide, Form::Chloride, Form::Fluoride, Form::Sulfate, Form::Carbonate, Form::Hydroxide, Form::Carbide] {
                if self.d.cp.canonical(e, f.role()) == Some(ci) {
                    return self.canon(e, f).unwrap();
                }
            }
        }
        let per_kg = 1.0 / cc.molar_kg;
        let g = Good { name: cc.name.clone(), kind: Kind::Compound(ci), atoms: cc.atoms.iter().map(|a| a * per_kg).collect() };
        self.push(format!("cpd:{}", cc.name), g)
    }

    pub fn mineral(&mut self, i: usize) -> usize {
        let mm = &self.d.mins.list[i];
        let g = Good { name: mm.name.clone(), kind: Kind::Mineral(i), atoms: mm.atoms.iter().map(|a| a / mm.molar_kg).collect() };
        self.push(format!("min:{}", mm.name), g)
    }

    fn ore_atoms(&self, o: &Ore) -> Vec<f64> {
        let mut v = vec![0.0; self.d.el.n()];
        for &(mi, f) in &o.minerals {
            let mm = &self.d.mins.list[mi];
            for (a, x) in v.iter_mut().zip(&mm.atoms) {
                *a += f * x / mm.molar_kg;
            }
        }
        v
    }

    pub fn ore(&mut self, i: usize) -> usize {
        let o = &self.d.ores[i];
        let g = Good { name: o.name.clone(), kind: Kind::Ore(i), atoms: self.ore_atoms(o) };
        self.push(format!("ore:{i}"), g)
    }

    pub fn crushed(&mut self, i: usize) -> usize {
        let o = &self.d.ores[i];
        let g = Good { name: format!("crushed {}", o.name), kind: Kind::Crushed(i), atoms: self.ore_atoms(o) };
        self.push(format!("crushed:{i}"), g)
    }

    /// A mixture of elements in forms, from moles (any scale): one component is its element or
    /// canonical compound; more are a mixture good named by its origin.
    pub fn mix(&mut self, comps: &[(usize, Form, f64)], label: &str) -> Option<usize> {
        let mut c: BTreeMap<(usize, Form), f64> = BTreeMap::new();
        for &(e, f, n) in comps {
            if n > 0.0 {
                *c.entry((e, f)).or_insert(0.0) += n;
            }
        }
        if c.is_empty() {
            return None;
        }
        if c.len() == 1 {
            let (&(e, f), _) = c.iter().next().unwrap();
            return self.canon(e, f);
        }
        let mass: f64 = c.iter().map(|(&(e, f), n)| n * self.unit_kg(e, f).unwrap()).sum();
        let mut atoms = vec![0.0; self.d.el.n()];
        let mut list = Vec::new();
        for (&(e, f), &n) in &c {
            let ua = self.unit_atoms(e, f).unwrap();
            for (a, x) in atoms.iter_mut().zip(&ua) {
                *a += n / mass * x;
            }
            list.push((e, f, n / mass));
        }
        let key = format!("mix:{}", list.iter().map(|(e, f, n)| format!("{}{:?}{:.6e}", self.sym(*e), f, n)).collect::<Vec<_>>().join(","));
        let g = Good { name: label.to_string(), kind: Kind::Mix(list), atoms };
        Some(self.push(key, g))
    }

    pub fn heat(&mut self, b: u32) -> usize {
        self.push(format!("heat:{b}"), Good { name: format!("heat at {b} C"), kind: Kind::Heat(b), atoms: vec![] })
    }
    pub fn work(&mut self) -> usize {
        self.push("work".into(), Good { name: "work".into(), kind: Kind::Work, atoms: vec![] })
    }
    /// Work given by something that walks or rides along, for what moves or works the field (draught.rs);
    /// `work` is power at a shaft.
    pub fn draught(&mut self) -> usize {
        self.push("draught".into(), Good { name: "draught".into(), kind: Kind::Work, atoms: vec![] })
    }
    /// Work from steam raised aboard an engine that moves: the train, the steamship, the traction engine.
    pub fn steam_aboard(&mut self) -> usize {
        self.push("steam_aboard".into(), Good { name: "steam aboard".into(), kind: Kind::Work, atoms: vec![] })
    }
    pub fn elec(&mut self) -> usize {
        self.push("electricity".into(), Good { name: "electricity".into(), kind: Kind::Electricity, atoms: vec![] })
    }
    pub fn air(&mut self) -> usize {
        // a kilogram of dry air: O2 at the world's share, the noble gases at the elements' table's
        // parts per million by volume, nitrogen the rest (carbon dioxide and hydrogen left out)
        let d = self.d;
        let w = &d.world;
        let mut x: Vec<(usize, f64, f64)> = Vec::new(); // (element, mole fraction, atoms a molecule)
        let mut rest = 1.0 - w.oxygen;
        for s in ["Ar", "Ne", "He", "Kr", "Xe"] {
            let e = d.el.idx(s);
            let f = d.el.list[e].air_ppmv.unwrap_or(0.0) * 1e-6;
            x.push((e, f, 1.0));
            rest -= f;
        }
        x.push((d.el.idx("O"), w.oxygen, 2.0));
        x.push((d.el.idx("N"), rest, 2.0));
        let mol_kg: f64 = x.iter().map(|&(e, f, k)| f * k * d.el.list[e].mass / 1000.0).sum();
        let mut atoms = vec![0.0; d.el.n()];
        for &(e, f, k) in &x {
            atoms[e] = f * k / mol_kg;
        }
        self.push("air".into(), Good { name: "air".into(), kind: Kind::Air, atoms })
    }
    pub fn water(&mut self) -> usize {
        let (h, o) = (self.d.el.idx("H"), self.d.el.idx("O"));
        let mut atoms = vec![0.0; self.d.el.n()];
        atoms[h] = 2.0 / 0.018015;
        atoms[o] = 1.0 / 0.018015;
        self.push("water".into(), Good { name: "water".into(), kind: Kind::Water, atoms })
    }

    /// Moles of O atoms in a kilogram of air.
    pub fn air_o(&mut self) -> f64 {
        let a = self.air();
        self.m.goods[a].atoms[self.d.el.idx("O")]
    }

    // ---------- writing rows ----------

    fn vec0(&self) -> Vec<f64> {
        vec![0.0; self.d.el.n()]
    }

    /// The atoms of a list of (good, kg).
    pub fn atoms_of(&self, list: &[(usize, f64)]) -> Vec<f64> {
        let mut v = self.vec0();
        for &(g, q) in list {
            for (a, x) in v.iter_mut().zip(&self.m.goods[g].atoms) {
                *a += q * x;
            }
        }
        v
    }

    /// Write a row whose waste is everything its inputs hold that its outputs do not: the rules
    /// that use this say so, and still list each output's amount from stoichiometry. Fails
    /// (returns None) if the outputs would hold more of any element than the inputs.
    #[allow(clippy::too_many_arguments)]
    pub fn row_rest_to_waste(&mut self, class: &'static str, name: String, ins: Vec<(usize, f64)>, outs: Vec<(usize, f64)>, waste_label: &str,
        labour: f64, plant: f64, sites: Vec<(usize, f64)>, req: Req) -> Option<usize> {
        let a_in = self.atoms_of(&ins);
        let a_out = self.atoms_of(&outs);
        let mut w = self.vec0();
        for i in 0..w.len() {
            w[i] = a_in[i] - a_out[i];
            let scale = a_in[i].abs().max(a_out[i].abs()).max(1.0);
            if w[i] < -1e-9 * scale {
                return None;
            }
            if w[i] < 0.0 {
                w[i] = 0.0;
            }
        }
        let main = outs.first()?.0;
        let waste = if w.iter().any(|x| *x > 0.0) { vec![(waste_label.to_string(), w)] } else { vec![] };
        self.add(Row { class, name, ins, outs, waste, labour, plant, sites, req, main })
    }

    pub fn add(&mut self, r: Row) -> Option<usize> {
        if r.outs.is_empty() {
            return None;
        }
        self.m.add_row(r)
    }

    /// Hours for `ops` operations on `kg` of solid: (labour, plant).
    pub fn hours(ops: f64, kg: f64) -> (f64, f64) {
        (ops * H_OP * kg / 1000.0, ops * H_OP * kg / 1000.0)
    }

    /// The heat (MJ) to bring `kg` of charge to `t_c` and take `dh_mj` of reaction heat (MJ,
    /// negative if the reaction gives heat). Never below zero.
    pub fn charge_heat(&self, kg: f64, t_c: f64, dh_mj: f64) -> f64 {
        (kg * CP * (t_c - self.d.world.ambient_c).max(0.0) + dh_mj).max(0.0)
    }

    /// Add heat at the band for t_c to a row's inputs, and return the requirement.
    pub fn with_heat(&mut self, ins: &mut Vec<(usize, f64)>, t_c: f64, mj: f64, keys: &[&'static str]) -> Option<Req> {
        let b = energy::band_for(t_c)?;
        if mj > 0.0 {
            let h = self.heat(b);
            ins.push((h, mj));
        }
        Some(Req::new(t_c, keys))
    }

    // ---------- the element's chemistry ----------

    pub fn is_anion(&self, e: usize) -> bool {
        crate::thermo::is_anion_element(self.sym(e))
    }

    /// The free energy of forming an element's canonical oxide from it at T (K), per mole of the element.
    pub fn oxide_dg(&self, e: usize, t: f64) -> Option<f64> {
        let ox = self.d.cp.canonical(e, "oxide")?;
        let o = self.d.el.idx("O");
        let r = self.th.balance(&[Sp::E(e), Sp::E(o)], &[Sp::C(ox)], 0).ok()?;
        Some(self.th.dg(&r, t))
    }

    /// What carbon does to an element's oxide at T (K).
    pub fn fate(&self, e: usize, t: f64) -> Fate {
        let r = &self.redox[e];
        if r.carbide.is_some() && r.carbide_onset.is_some_and(|x| x <= t) {
            if r.via_onset.is_some_and(|x| x <= t) { Fate::Metal } else { Fate::Carbide }
        } else if r.metal_onset.is_some_and(|x| x <= t) {
            Fate::Metal
        } else {
            Fate::Stays
        }
    }

    pub fn boils_below(&self, e: usize, t_c: f64) -> bool {
        self.d.el.list[e].boil_c.is_some_and(|b| b < t_c)
    }

    pub fn melt_c(&self, e: usize) -> f64 {
        let s = self.sym(e);
        if let Some(&(_, t)) = CARBON_EUTECTIC.iter().find(|x| x.0 == s) {
            return t;
        }
        self.d.el.list[e].melt_c.unwrap_or(5000.0)
    }

    pub fn e0(&self, e: usize) -> Option<f64> {
        self.d.e0.get(&e).copied()
    }

    /// The family an element must be separated from its like within, and that separation's
    /// difficulty: the rare earths with yttrium and scandium; zirconium and hafnium; niobium and
    /// tantalum; cobalt and nickel; the platinum metals.
    pub fn family(&self, e: usize) -> Option<&'static str> {
        let el = &self.d.el.list[e];
        if el.rare_earth() {
            return Some("rare earths");
        }
        match el.sym.as_str() {
            "Zr" | "Hf" => Some("zirconium and hafnium"),
            "Nb" | "Ta" => Some("niobium and tantalum"),
            "Co" | "Ni" => Some("cobalt and nickel"),
            "Ru" | "Rh" | "Pd" | "Os" | "Ir" | "Pt" => Some("platinum metals"),
            _ => None,
        }
    }

    /// Whether a good is wanted by the top-down generation's restriction.
    pub fn in_scope(&self, g: usize) -> bool {
        match &self.only {
            None => true,
            Some(keep) => self.m.goods[g].atoms.iter().enumerate().any(|(e, a)| *a > 0.0 && keep[e] && !self.is_anion(e)),
        }
    }

    /// Components of a mixture good, or a pure compound good's one component.
    pub fn comps(&self, g: usize) -> Option<Vec<(usize, Form, f64)>> {
        match &self.m.goods[g].kind {
            Kind::Mix(c) => Some(c.clone()),
            _ => None,
        }
    }
}

// =====================================================================================
// Energy: furnaces, engines, falls of water, wind, men and horses
// =====================================================================================

/// The rows of power at a shaft that `energy_rows` writes, by the name each is written under, with the
/// source history counts it as (`history::energy_by_source` reads this list, never a substring of a row's
/// name): men and horses are muscle, the wheel and the turbine water, the mill and the wind turbine wind.
pub const MAN_AT_A_SHAFT: (&str, &str) = ("a man's work", "muscle");
pub const HORSE_GIN: (&str, &str) = ("a horse's work", "muscle");
pub const WATER_WHEEL: (&str, &str) = ("a water wheel", "water");
pub const WATER_TURBINE: (&str, &str) = ("a water turbine", "water");
pub const WINDMILL: (&str, &str) = ("a windmill", "wind");
pub const WIND_TURBINE: (&str, &str) = ("a wind turbine", "wind");
pub const SHAFT_MAKERS: [(&str, &str); 6] = [MAN_AT_A_SHAFT, HORSE_GIN, WATER_WHEEL, WATER_TURBINE, WINDMILL, WIND_TURBINE];

pub fn energy_rows(b: &mut Builder) {
    let d = b.d;
    let work = b.work();
    let elec = b.elec();
    let air = b.air();
    let water = b.water();
    let _ = water;
    // the free goods: drawn at no cost
    b.add(Row { class: "free", name: "draw air".into(), ins: vec![], outs: vec![(air, 1.0)], waste: vec![], labour: 0.0, plant: 0.0, sites: vec![], req: Req::default(), main: air });
    // (the sky gives air: its atoms come from no input, the one exception to the books, by design)
    let water = b.water();
    b.add(Row { class: "free", name: "draw water".into(), ins: vec![], outs: vec![(water, 1.0)], waste: vec![], labour: 0.0, plant: 0.0, sites: vec![], req: Req::default(), main: water });
    // work here is power at a shaft, for what stands; what moves or works the field takes draught (draught.rs)
    // a man's work at a crank or capstan: 75 W kept up, 0.27 MJ an hour (data/draught.toml says why it is kept)
    let man_mj_h = crate::draught::table().man_at_a_shaft.watts * 3600.0 / 1e6;
    b.add(Row { class: "work", name: MAN_AT_A_SHAFT.0.into(), ins: vec![], outs: vec![(work, 1.0)], waste: vec![], labour: 1.0 / man_mj_h, plant: 0.0, sites: vec![], req: Req::default(), main: work });
    // a horse's work is the horse gin, walking round: 1.46 MJ an hour, the year's care and costs over the 1,020
    // hours it works, fed from farmland of its own, its oats grown and its hay made: data/draught.toml
    let farm = b.m.add_site("farmland", Some(d.world.land_km2 * 100.0 * 0.1), "ha a year");
    let (gl, gp, gland) = crate::draught::gin();
    b.add(Row { class: "work", name: HORSE_GIN.0.into(), ins: vec![], outs: vec![(work, 1.0)], waste: vec![], labour: gl, plant: gp, sites: vec![(farm, gland)], req: Req::default(), main: work });
    // falling water: a wheel takes 0.6 of the fall's work, a turbine 0.9; tending and the dam's plant
    let hydro = b.m.add_site("falling water", Some(d.world.land_km2 * 1e6 * 0.3 * 100.0 * 0.3), "t m a year");
    for (eta, name, keys) in [(0.6, WATER_WHEEL.0, vec![]), (0.9, WATER_TURBINE.0, vec!["turbine"])] {
        let per = 1.0 / (energy::hydro_mj_per_unit(d) * eta);
        b.add(Row { class: "work", name: name.into(), ins: vec![], outs: vec![(work, 1.0)], waste: vec![], labour: 0.0005, plant: 0.002, sites: vec![(hydro, per)], req: Req::new(0.0, &keys), main: work });
    }
    // wind: a mill's sails take 0.3 of the wind's work through them, a turbine 0.45
    let wind = b.m.add_site("wind", Some(d.world.land_km2 * 1e6 * 1e-3), "m2 swept a year");
    for (cp, name, keys) in [(0.3, WINDMILL.0, vec![]), (0.45, WIND_TURBINE.0, vec!["electricity"])] {
        let per = 1.0 / (energy::wind_mj_per_m2_year(d) * cp);
        b.add(Row { class: "work", name: name.into(), ins: vec![], outs: vec![(work, 1.0)], waste: vec![], labour: 0.0005, plant: 0.003, sites: vec![(wind, per)], req: Req::new(0.0, &keys), main: work });
    }
    // engines: heat at 200 C into work
    let h200 = b.heat(200);
    for (eta, name, keys) in energy::ENGINES {
        let mut req = Req::new(200.0, keys);
        req.engine = eta;
        b.add(Row { class: "engine", name: name.into(), ins: vec![(h200, 1.0 / eta)], outs: vec![(work, 1.0)], waste: vec![], labour: 0.002, plant: 0.002, sites: vec![], req, main: work });
    }
    // a generator, a motor, and electric heat (the arc and the resistance furnace) at any band
    b.add(Row { class: "engine", name: "a generator".into(), ins: vec![(work, 1.0 / 0.95)], outs: vec![(elec, 1.0)], waste: vec![], labour: 0.0002, plant: 0.001, sites: vec![], req: Req::new(0.0, &["electricity"]), main: elec });
    b.add(Row { class: "engine", name: "a motor".into(), ins: vec![(elec, 1.0 / 0.9)], outs: vec![(work, 1.0)], waste: vec![], labour: 0.0002, plant: 0.0005, sites: vec![], req: Req::new(0.0, &["electricity"]), main: work });
    for &bd in BANDS.iter() {
        let h = b.heat(bd);
        b.add(Row { class: "furnace", name: format!("electric heat at {bd} C"), ins: vec![(elec, 1.0 / 0.8)], outs: vec![(h, 1.0)], waste: vec![], labour: 0.0001, plant: 0.0005,
            sites: vec![], req: Req::new(bd as f64, &["electricity"]), main: h });
    }
    // heat of a band serves the band below
    for w in BANDS.windows(2) {
        let (lo, hi) = (b.heat(w[0]), b.heat(w[1]));
        b.add(Row { class: "furnace", name: format!("heat at {} C used at {} C", w[1], w[0]), ins: vec![(hi, 1.0)], outs: vec![(lo, 1.0)], waste: vec![], labour: 0.0, plant: 0.0,
            sites: vec![], req: Req::new(w[0] as f64, &[]), main: lo });
    }
}

/// Hours of the colliers' work a kilogram of air-dry wood charred, the heap built, minded and drawn (20 December
/// 2026). "A skilled wood-cutter can cut about a cord of wood in a day", most woods "mass around 4,000lbs
/// (1,814kg) per cord", and "a larger operation with both dedicated wood-cutters and colliers" might "cut the
/// man-days-per-cord down to something like 3 or 4" (B. Devereaux, "Iron, How Did They Make It? Part II, Trees
/// for Blooms", A Collection of Unmitigated Pedantry, 25 September 2020, after Sim and Ridge, Iron for the
/// Eagles, 2002; read 20 December 2026). The cutting is the wood's own row (`cut wood`), so 2 to 3 man-days a
/// cord are the colliers': 2.5 days of ten hours (the hand file's day, Rankine 1858) over 1,814 kg. A collier
/// alone with his heap, which burns six to eight days, needed 8 to 10 days a cord (the same page): three to four
/// times this. Until this date the hand pass read a heap's minding alone, 0.0053 hours a kilogram of wood.
pub const CHARCOAL_H_KG_WOOD: f64 = 2.5 * 10.0 / 1814.0;

/// Wood from a forest's land: 5 t a hectare a year, a day's cutting a tonne. Charcoal from wood: a
/// quarter of the wood's weight, the rest gone up in smoke (stated; the kilns of the colliers: the best of
/// the 4:1 to 12:1 of the old heaps, 7:1 their usual, as Devereaux 2020 gives Sim and Ridge's), at the
/// colliers' hours (`CHARCOAL_H_KG_WOOD`).
pub fn fuel_rows(b: &mut Builder) {
    let d = b.d;
    let wood = b.mineral(d.mins.idx("wood (air-dry)"));
    let forest = b.m.add_site("forest", Some(d.world.land_km2 * 100.0 * 0.3), "ha a year");
    b.add(Row { class: "forest", name: "cut wood".into(), ins: vec![], outs: vec![(wood, 1.0)], waste: vec![], labour: 0.008, plant: 0.001,
        sites: vec![(forest, 1.0 / 5000.0)], req: Req::default(), main: wood });
    let c = b.el_sym("C");
    let (_, p) = Builder::hours(8.0, 1.0);
    b.row_rest_to_waste("charcoal", "burn charcoal".into(), vec![(wood, 4.0)], vec![(c, 1.0)], "smoke and water", 4.0 * CHARCOAL_H_KG_WOOD, p, vec![], Req::new(400.0, &[]));
}

/// Furnaces: each fuel good burnt with each blast heats each band below its reach. Air (or oxygen)
/// in, flue gas and ash out as waste.
pub fn furnace_rows(b: &mut Builder) {
    let d = b.d;
    let fuels: Vec<usize> = (0..b.m.goods.len()).filter(|&g| is_fuel(b, g)).collect();
    let air = b.air();
    let o2g = b.el_sym("O");
    let o_idx = d.el.idx("O");
    for g in fuels {
        let atoms = b.m.goods[g].atoms.clone();
        let lhv_t = match &b.m.goods[g].kind {
            Kind::Compound(ci) => energy::lhv_thermo(d, Sp::C(*ci)),
            Kind::Mix(c) if c.len() == 1 && c[0].1 == Form::Metal => energy::lhv_thermo(d, Sp::E(c[0].0)),
            Kind::Mix(c) if c.len() == 1 => d.cp.canonical(c[0].0, c[0].1.role()).and_then(|ci| energy::lhv_thermo(d, Sp::C(ci))),
            _ => None,
        };
        let burn = energy::burn(d, &atoms, lhv_t);
        if burn.lhv <= 1.0 || burn.o2 <= 0.0 {
            continue;
        }
        // a liquid fuel, crude or refined, is burnt as a spray from an atomising burner (`oil_burner`, 1870: capability::KEYS).
        // Crude is burnt raw too: the American trials burnt "the undistilled oil" (Hodgetts 1890, ch. IX), and crude "may be used
        // in their crude form, but usually the superior value of the distillates leads to these being first separated" (Booth,
        // Liquid Fuel and its Combustion, 1903, ch. III): whether refining pays better is for the prices to say. The natural gases
        // take no key here: a gas well waits for the gas main (mine_rows), and the coke oven's gas keeps its own history
        let liquid = match &b.m.goods[g].kind {
            Kind::Mineral(i) => d.mins.list[*i].name == "crude oil",
            Kind::Compound(ci) => matches!(d.cp.list[*ci].name.as_str(), "C8H18" | "C12H26" | "C16H34" | "C30H62"),
            _ => false,
        };
        for blast in Blast::ALL {
            let reach = energy::flame_reach(d, &burn, blast);
            for (lname, lmax, lkey) in energy::LININGS {
                let top = reach.min(lmax);
                for &bd in BANDS.iter() {
                    let eff = energy::furnace_eff(top, bd as f64, d.world.ambient_c);
                    // a band is written only for the cheapest lining that reaches it
                    let lower_lining_reaches = energy::LININGS.iter().take_while(|x| x.0 != lname).any(|x| reach.min(x.1) > bd as f64 + 50.0);
                    if eff <= 0.02 || lower_lining_reaches {
                        continue;
                    }
                    let h = b.heat(bd);
                    let mut keys: Vec<&'static str> = vec![];
                    if let Some(k) = blast.key() {
                        keys.push(k);
                    }
                    if let Some(k) = lkey {
                        keys.push(k);
                    }
                    if liquid {
                        keys.push("oil_burner");
                    }
                    let o2_mol = burn.o2 * blast.excess();
                    let ins = if blast == Blast::Oxygen {
                        vec![(g, 1.0), (o2g, o2_mol * 2.0 * d.el.list[o_idx].mass / 1000.0)]
                    } else {
                        let air_o = b.air_o();
                        vec![(g, 1.0), (air, o2_mol * 2.0 / air_o)]
                    };
                    let name = format!("burn {} with {} in {} at {bd} C", b.m.goods[g].name, blast.name(), lname);
                    b.row_rest_to_waste("furnace", name, ins, vec![(h, burn.lhv * eff)], "flue gas and ash", 0.0, 0.0, vec![], Req::new(bd as f64, &keys));
                    // the hours of firing: 1e-4 h a MJ of fuel, labour and plant (stated)
                    if let Some(r) = b.m.rows.last_mut() {
                        if r.class == "furnace" && r.labour == 0.0 {
                            let fuel_mj = burn.lhv * r.in_of(g);
                            r.labour = 1e-4 * fuel_mj;
                            r.plant = 1e-4 * fuel_mj;
                        }
                    }
                }
            }
        }
    }
}

/// Goods that are burnt as fuel: carbon, hydrogen, the hydrocarbons and CO, the coals, oil and wood.
pub fn is_fuel(b: &Builder, g: usize) -> bool {
    let d = b.d;
    match &b.m.goods[g].kind {
        Kind::Mineral(i) => d.mins.list[*i].is_fuel(),
        Kind::Compound(ci) => {
            let n = &d.cp.list[*ci].name;
            matches!(n.as_str(), "CH4" | "C2H6" | "C3H8" | "C8H18" | "C12H26" | "C16H34" | "C30H62" | "CO")
        }
        Kind::Mix(c) => c.len() == 1 && c[0].1 == Form::Metal && matches!(d.el.list[c[0].0].sym.as_str(), "C" | "H"),
        _ => false,
    }
}

// =====================================================================================
// Mining, crushing and concentration
// =====================================================================================

/// Labour (h/t) and plant (h/t) of a way of mining, and how far the ore and its water are lifted
/// as a share of the depth.
pub(crate) fn mining(method: &str, depth: f64) -> (f64, f64, f64) {
    match method {
        "open_pit" => (0.1, 0.05, 0.5),
        "quarry" => (0.08, 0.04, 0.5),
        "placer" => (0.3, 0.05, 0.5),
        "underground" => (1.0 * (1.0 + depth / 1000.0), 0.5, 1.0),
        "bog" => (2.0, 0.02, 0.0),
        "well" => (0.05, 0.2, 1.0),
        "brine" => (0.02, 0.05, 1.0),
        "sea" => (0.002, 0.01, 0.0),
        _ => (1.0, 0.5, 1.0),
    }
}

/// The care of an oil well, its pumping and gauging, in hours a tonne of ore: data/reach.toml's `tend_oil_h_t` (hours a
/// tonne of crude, the census of 1880's men caring for wells over the oil they drew) times the ore's share of crude oil.
/// Nought for any ore not drawn by a well. Read by `mine_rows` and by the spatial programme's pricing of mines
/// (`sites_solve::Spatial::build`), so that both give a well the same hours.
pub(crate) fn well_care(d: &Data, o: &Ore) -> f64 {
    if d.deposits[o.deposit].method != "well" {
        return 0.0;
    }
    let crude: f64 = o.minerals.iter().filter(|&&(m, _)| d.mins.list[m].name == "crude oil").map(|x| x.1).sum();
    if crude <= 0.0 {
        return 0.0;
    }
    crate::reach::file().rate("any", "tend_oil_h_t").expect("data/reach.toml has no tend_oil_h_t") * crude
}

pub fn mine_rows(b: &mut Builder) {
    let d = b.d;
    let work = b.work();
    for (i, o) in d.ores.iter().enumerate() {
        let og = b.ore(i);
        if !b.in_scope(og) {
            continue;
        }
        let dt = &d.deposits[o.deposit];
        let (lab, plant, lift) = mining(&dt.method, o.depth_m);
        // an oil well is cared for, pumped and gauged, for each tonne of crude it gives, drilled or not
        let lab = lab + well_care(d, o);
        // hoisting the ore and pumping its water: g x height x mass; gas wells flow by themselves
        let gas = d.mins.list[o.minerals[0].0].class == "gas";
        let water = if dt.method == "underground" || dt.method == "well" { dt.water * o.depth_m / 100.0 } else { dt.water };
        let mj = if gas { 0.0 } else { d.world.g * o.depth_m * lift * (1.0 + water) / 1e6 };
        let cap = o.tonnes.map(|t| t * 1000.0 / d.world.deposit_years);
        let site = b.m.add_site(&o.name, cap, "kg a year");
        let mut ins = vec![];
        if mj > 0.0 {
            ins.push((work, mj));
        }
        // a well's key: a gas well's gas waits for the gas main (`gas_main`, 1884); an oil well, and native sulphur's, the
        // refinery that makes crude worth drawing (1859). Drilling's method keys go on top (drilling.rs)
        let well_keys: &[&str] = if dt.method != "well" { &[] } else if gas { &["gas_main"] } else { &["refinery"] };
        b.add(Row { class: "mine", name: format!("mine {}", o.name), ins, outs: vec![(og, 1.0)], waste: vec![], labour: lab / 1000.0, plant: plant / 1000.0,
            sites: vec![(site, 1.0)], req: Req { depth_m: o.depth_m, dug: crate::capability::Dug::of_method(&dt.method), ..Req::new(0.0, well_keys) }, main: og });
    }
}

/// The Bond work index of a rock from its minerals' hardness, kWh/t: 4 + 2 x the mean Mohs
/// hardness (stated: quartz gives 18, limestone 10, against measured 13 to 16 and 11).
fn work_index(b: &Builder, o: &Ore) -> f64 {
    let m: f64 = o.minerals.iter().map(|&(mi, f)| f * b.d.mins.list[mi].mohs).sum();
    4.0 + 2.0 * m
}

/// Bond's law: MJ a kg to grind from F80 to P80 (micrometres).
fn bond_mj_kg(wi: f64, f80: f64, p80: f64) -> f64 {
    10.0 * wi * (1.0 / p80.sqrt() - 1.0 / f80.sqrt()) * 3.6 / 1000.0
}

fn fluid_ore(b: &Builder, o: &Ore) -> bool {
    matches!(b.d.deposits[o.deposit].method.as_str(), "brine" | "sea" | "well")
}

pub fn crush_rows(b: &mut Builder) {
    let d = b.d;
    let work = b.work();
    for (i, o) in d.ores.iter().enumerate() {
        if fluid_ore(b, o) {
            continue;
        }
        let og = b.ore(i);
        if !b.in_scope(og) {
            continue;
        }
        let cg = b.crushed(i);
        let mj = bond_mj_kg(work_index(b, o), 100_000.0, 10_000.0);
        let (l, p) = Builder::hours(0.5, 1.0);
        b.add(Row { class: "crush", name: format!("crush {}", o.name), ins: vec![(og, 1.0), (work, mj)], outs: vec![(cg, 1.0)], waste: vec![], labour: l, plant: p,
            sites: vec![], req: Req::default(), main: cg });
    }
}

/// Concentration: gravity (reads g), magnets, froth flotation, hand-sorting, washing, and the
/// separation of a well's fluids. Each writes one row taking a kilogram of crushed ore and giving
/// every valuable mineral it takes at its recovery; the rest is tailings.
pub fn concentrate_rows(b: &mut Builder) {
    let d = b.d;
    let work = b.work();
    for (i, o) in d.ores.iter().enumerate() {
        let fluid = fluid_ore(b, o);
        let src = if fluid { b.ore(i) } else { b.crushed(i) };
        if !b.in_scope(src) {
            continue;
        }
        let dt = &d.deposits[o.deposit];
        if matches!(dt.method.as_str(), "brine" | "sea") {
            continue; // brines go to the salt pans (salts_rows)
        }
        let wi = work_index(b, o);
        let val = &o.minerals[..o.n_valuable];
        let gangue_rho: f64 = {
            let g = &o.minerals[o.n_valuable..];
            let s: f64 = g.iter().map(|x| x.1).sum();
            if s > 0.0 { g.iter().map(|&(m, f)| f * d.mins.list[m].density).sum::<f64>() / s } else { 2.7 }
        };
        let gas_ore = d.mins.list[val[0].0].class == "gas";
        let oil_ore = d.mins.list[val[0].0].name == "crude oil";
        let coal = val.iter().all(|&(m, _)| d.mins.list[m].is_fuel());
        // (method, P80 micrometres, ops, keys, recovery of a mineral or None if it does not take it)
        type Rec = Box<dyn Fn(&crate::minerals::Mineral, f64) -> Option<f64>>;
        let g_rel = d.world.g / 9.81;
        let mut methods: Vec<(&str, f64, f64, Vec<&'static str>, Rec)> = Vec::new();
        if gas_ore {
            methods.push(("gas plant", 0.0, 0.2, vec!["refinery"], Box::new(|m, _| if m.name == "helium gas" { None } else { Some(0.95) })));
            methods.push(("gas plant with helium", 0.0, 0.4, vec!["refinery", "cryogenics"], Box::new(|_, _| Some(0.95))));
        } else if oil_ore {
            methods.push(("separate oil from water", 0.0, 0.1, vec!["refinery"], Box::new(|_, _| Some(0.99))));
        } else if coal {
            // the coal kept: 0.96 (was 0.85, stated with no source). Lincoln, Coal Washing in Illinois (University of Illinois
            // Engineering Experiment Station Bulletin 69, 1913), p. 8: Illinois's washeries made 12.8 per cent of refuse on the
            // raw coal in 1912, and the refuse ran 70 to 74 per cent ash, so about 4 per cent of the coal went with it
            methods.push(("wash coal", 2000.0, 0.3 / g_rel, vec![], Box::new(|_, _| Some(0.96))));
            methods.push(("hand-pick coal", 50_000.0, 2.0, vec![], Box::new(|_, f| if f > 0.3 { Some(0.7) } else { None })));
        } else {
            let gr = gangue_rho;
            let placer = dt.method == "placer";
            // gravity: a mineral at least 1 g/cm3 denser than its gangue; settling is in proportion to g
            methods.push(("gravity separation", 500.0, 1.0 / g_rel, vec![], Box::new(move |m, _| {
                let dr = m.density - gr;
                if dr < 1.0 || m.class == "organic" { None } else { Some((0.3 + 0.15 * dr).min(0.9) + if placer { 0.05 } else { 0.0 }) }
            })));
            methods.push(("magnetic separation", 200.0, 0.5, vec!["magnetic_separation"], Box::new(|m, _| if m.magnetic == 2 { Some(0.9) } else { None })));
            methods.push(("high-intensity magnetic separation", 200.0, 0.6, vec!["magnetic_separation", "electricity"], Box::new(|m, _| if m.magnetic >= 1 { Some(0.75) } else { None })));
            methods.push(("froth flotation", 100.0, 1.0, vec!["flotation"], Box::new(|m, _| {
                if m.sulfidic() || m.class == "native" { Some(0.9) } else if matches!(m.class.as_str(), "organic" | "gas" | "dissolved") { None } else { Some(0.7) }
            })));
            methods.push(("hand-sorting", 20_000.0, 10.0, vec![], Box::new(|_, f| if f >= 0.02 { Some(0.5) } else { None })));
        }
        for (mname, p80, ops, keys, rec) in methods {
            let mut outs = Vec::new();
            for &(mi, f) in val {
                if let Some(r) = rec(&d.mins.list[mi], f) {
                    let mg = b.mineral(mi);
                    outs.push((mg, f * r));
                }
            }
            if outs.is_empty() {
                continue;
            }
            let mut ins = vec![(src, 1.0)];
            if p80 > 0.0 && p80 < 10_000.0 {
                ins.push((work, bond_mj_kg(wi, 10_000.0, p80)));
            }
            let (l, p) = Builder::hours(ops, 1.0);
            let name = format!("{mname} of {}", b.m.goods[src].name);
            b.row_rest_to_waste("concentrate", name, ins, outs, "tailings", l, p, vec![], Req::new(0.0, &keys));
        }
    }
}

// =====================================================================================
// Opening a mineral: roasting, calcining, dehydrating, to a mixture of oxides
// =====================================================================================

/// The atoms of a good split into the oxides (or metals) of its elements at T, and what leaves as
/// gas. Returns (components, volatile components, needs roasting, needs calcining, needs dehydrating).
pub struct Opened {
    pub comps: Vec<(usize, Form, f64)>,
    pub fume: Vec<(usize, Form, f64)>,
    pub roast: bool,
    pub calcine_k: f64,
    pub hydrous: bool,
}

pub fn open_atoms(b: &Builder, atoms: &[f64], t_c: f64) -> Opened {
    let d = b.d;
    let t = t_c + K0;
    let mut comps = Vec::new();
    let mut fume = Vec::new();
    let s = atoms[d.el.idx("S")];
    let c = atoms[d.el.idx("C")];
    let h = atoms[d.el.idx("H")];
    let mut calcine_k: f64 = 0.0;
    for (e, &n) in atoms.iter().enumerate() {
        if n <= 0.0 || b.is_anion(e) {
            continue;
        }
        let sym = b.sym(e);
        let volatile_ox = VOLATILE_OXIDES.iter().find(|x| x.0 == sym).is_some_and(|x| x.1 < t_c);
        let stable = b.oxide_dg(e, t).is_some_and(|g| g < 0.0);
        let f = if stable { Form::Oxide } else { Form::Metal };
        if (f == Form::Oxide && volatile_ox) || (f == Form::Metal && b.boils_below(e, t_c)) {
            fume.push((e, f, n));
        } else {
            comps.push((e, f, n));
        }
        // a carbonate's decomposition temperature, if the element has one
        if c > 0.0 {
            if let (Some(cb), Some(ox)) = (d.cp.canonical(e, "carbonate"), d.cp.canonical(e, "oxide")) {
                let co2 = sp_c(d, "CO2");
                if let Ok(r) = b.th.balance(&[Sp::C(cb)], &[Sp::C(ox), co2], 0) {
                    if let Some(tk) = b.th.onset(&r, 2500.0) {
                        calcine_k = calcine_k.max(tk);
                    }
                }
            }
        }
    }
    Opened { comps, fume, roast: s > 0.0, calcine_k, hydrous: h > 0.0 }
}

/// Open minerals, crushed ores rich enough to smelt without concentrating, and mixtures that are
/// not yet oxides: roasting (a sulfide, 650 C, air), calcining (a carbonate, at its decomposition
/// temperature), dehydrating (400 C).
pub fn open_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let (label, atoms, rich_enough) = match &b.m.goods[g].kind {
        Kind::Mineral(i) => {
            let mm = &d.mins.list[*i];
            if mm.is_fuel() || mm.soluble() || mm.class == "gas" {
                return;
            }
            // a sulfate of the alkalis and alkaline earths does not roast: barite, gypsum and
            // celestine go by their own reactions (industry.rs)
            if mm.class == "sulfate" && ["Ca", "Ba", "Sr", "Na", "K", "Mg"].iter().any(|s| mm.atoms[d.el.idx(s)] > 0.0) {
                return;
            }
            (mm.name.clone(), b.m.goods[g].atoms.clone(), true)
        }
        Kind::Crushed(i) => {
            let o = &d.ores[*i];
            let vfrac: f64 = o.minerals[..o.n_valuable].iter().map(|x| x.1).sum();
            if vfrac < 0.25 || o.minerals[..o.n_valuable].iter().any(|&(m, _)| d.mins.list[m].is_fuel() || d.mins.list[m].soluble()) {
                return;
            }
            (o.name.clone(), b.m.goods[g].atoms.clone(), true)
        }
        Kind::Mix(c) => {
            // a mixture already of oxides and metals needs no opening; carbonates and hydroxides do
            if c.iter().all(|x| matches!(x.1, Form::Oxide | Form::Metal)) {
                return;
            }
            if c.iter().any(|x| matches!(x.1, Form::Chloride | Form::Fluoride | Form::Carbide | Form::Sulfate)) {
                return;
            }
            (b.m.goods[g].name.clone(), b.m.goods[g].atoms.clone(), true)
        }
        _ => return,
    };
    if !rich_enough {
        return;
    }
    let halogen = ["F", "Cl", "Br", "I"].iter().any(|s| atoms[d.el.idx(s)] > 0.0);
    let s = atoms[d.el.idx("S")];
    let c = atoms[d.el.idx("C")];
    let h = atoms[d.el.idx("H")];
    let first = open_atoms(b, &atoms, 650.0);
    if !first.roast && first.calcine_k == 0.0 && !first.hydrous && !halogen && atoms[d.el.idx("N")] == 0.0 {
        return; // already oxides: the reduction and leaching rules take it as it is
    }
    let mut t_c: f64 = 400.0;
    if first.roast {
        t_c = t_c.max(650.0);
    }
    if first.calcine_k > 0.0 {
        t_c = t_c.max(first.calcine_k - K0);
    }
    if halogen {
        t_c = t_c.max(800.0);
    }
    let op = open_atoms(b, &atoms, t_c);
    if op.comps.is_empty() && op.fume.is_empty() {
        return;
    }
    // oxygen's books: the oxides and the gases' oxygen against the good's own
    let o_idx = d.el.idx("O");
    let mut o_need = 0.0;
    for &(e, f, n) in op.comps.iter().chain(&op.fume) {
        o_need += n * b.unit_atoms(e, f).unwrap()[o_idx];
    }
    o_need += 2.0 * s + 2.0 * c + h / 2.0;
    let o_have = atoms[o_idx];
    let air = b.air();
    let air_o = b.m.goods[air].atoms[o_idx];
    let mut ins = vec![(g, 1.0)];
    if o_need > o_have {
        ins.push((air, (o_need - o_have) / air_o));
    }
    let calc = if op.comps.len() > 1 { format!("calcine of {label}") } else { label.clone() };
    let Some(main) = b.mix(&op.comps, &calc) else { return };
    // the main output's mass: the components' moles at their unit masses
    let mass: f64 = op.comps.iter().map(|&(e, f, n)| n * b.unit_kg(e, f).unwrap()).sum();
    let outs = vec![(main, mass)];
    let mut keys: Vec<&'static str> = vec![];
    // the fume: mercury caught in a condenser, arsenic in a flue's dust chambers, selenium and
    // rhenium scrubbed from the gas
    for &(e, f, n) in &op.fume {
        let sym = b.sym(e).to_string();
        let key = match sym.as_str() {
            "Hg" | "As" | "Tl" => "condenser",
            "Se" | "Re" | "Os" | "Mo" => "solvent_extraction",
            _ => "condenser",
        };
        if let Some(fg) = b.canon(e, f) {
            let kg = n * b.unit_kg(e, f).unwrap() * 0.9;
            let mut o2 = outs.clone();
            o2.push((fg, kg));
            let mut k2 = keys.clone();
            k2.push(key);
            let (l, p) = Builder::hours(if first.roast { 2.0 } else { 1.0 } + 1.0, 1.0);
            let dh = open_heat(b, s, c, h, &atoms);
            let mut ins2 = ins.clone();
            let Some(req) = b.with_heat(&mut ins2, t_c, b.charge_heat(1.0, t_c, dh), &k2) else { return };
            b.row_rest_to_waste(if first.roast { "roast" } else { "calcine" }, format!("open {label} at {t_c:.0} C, keeping the {}", b.m.goods[fg].name), ins2, o2, "gas and fume", l, p, vec![], req);
        }
    }
    let _ = &mut keys;
    let (l, p) = Builder::hours(if first.roast { 2.0 } else { 1.0 }, 1.0);
    let dh = open_heat(b, s, c, h, &atoms);
    let Some(req) = b.with_heat(&mut ins, t_c, b.charge_heat(1.0, t_c, dh), &[]) else { return };
    let class = if first.roast { "roast" } else { "calcine" };
    b.row_rest_to_waste(class, format!("{} {label} at {t_c:.0} C", if first.roast { "roast" } else { "calcine" }), ins, outs, "gas and fume", l, p, vec![], req);
}

/// The heat of opening a kilogram: roasting gives 10 MJ for each kg of sulfur burnt (pyrite's
/// roasting gives 12.9), a carbonate takes 1.8 MJ for each kg of CO2 driven off (calcite's 4.07
/// MJ/kg of CO2, magnesite's and siderite's less: a round middle), water 2.5 MJ a kg (stated).
fn open_heat(b: &Builder, s: f64, c: f64, h: f64, _atoms: &[f64]) -> f64 {
    let _ = b;
    -10.0 * s * 0.03206 + 3.0 * c * 0.04401 + 2.5 * h / 2.0 * 0.018015
}

// =====================================================================================
// Reduction by carbon, smelting with flux, distillation of a metal that boils off
// =====================================================================================

pub fn reduce_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some(comps) = oxide_comps(b, g) else { return };
    if comps.iter().all(|x| x.1 == Form::Metal) {
        return;
    }
    let label = b.m.goods[g].name.clone();
    let c_el = d.el.idx("C");
    let carbon = b.element(c_el);
    let lime = d.el.idx("Ca");
    let mut last: Option<String> = None;
    // from 600 C to 2500 C: past that only the arc's own processes go
    for &bd in BANDS.iter().skip(2).filter(|&&b2| b2 <= 2500) {
        let t_c = bd as f64;
        let t = t_c + K0;
        // which components reduce, and to what
        let mut fates: Vec<(usize, Form, f64, Fate)> = Vec::new();
        for &(e, f, n) in &comps {
            let fate = if f == Form::Metal { Fate::Metal } else { b.fate(e, t) };
            fates.push((e, f, n, fate));
        }
        // the metal phase: reduced metals that do not boil off; the condensate: those that do
        let reduced: Vec<(usize, f64, Fate)> = fates.iter().filter(|x| x.3 != Fate::Stays).map(|x| (x.0, x.2, x.3)).collect();
        if reduced.iter().all(|x| x.0 == c_el) || reduced.is_empty() {
            continue;
        }
        let (gas, metal): (Vec<&(usize, f64, Fate)>, Vec<&(usize, f64, Fate)>) = reduced.iter().partition(|x| x.2 == Fate::Metal && b.boils_below(x.0, t_c));
        let slag: Vec<(usize, Form, f64)> = fates.iter().filter(|x| x.3 == Fate::Stays).map(|x| (x.0, x.1, x.2)).collect();
        let slag_kg: f64 = slag.iter().map(|&(e, f, n)| n * b.unit_kg(e, f).unwrap()).sum();
        let metal_kg: f64 = metal.iter().map(|x| x.1 * if x.2 == Fate::Carbide { carbide_kg_per_mol(b, x.0) } else { d.el.list[x.0].mass / 1000.0 }).sum();
        let main_metal = metal.iter().max_by(|a, b2| (a.1 * d.el.list[a.0].mass).partial_cmp(&(b2.1 * d.el.list[b2.0].mass)).unwrap()).map(|x| x.0);
        // carbides: a minor carbide-former dissolves in an iron-group metal as metal; as the main
        // metal it comes out as its carbide
        let iron_group = main_metal.is_some_and(|m| CARBON_EUTECTIC.iter().any(|x| x.0 == b.sym(m)));
        let mut metal_comps: Vec<(usize, Form, f64)> = Vec::new();
        for x in &metal {
            if x.2 == Fate::Carbide && !(iron_group && Some(x.0) != main_metal) {
                metal_comps.push((x.0, Form::Carbide, x.1 / carbide_metal_atoms(b, x.0)));
            } else {
                metal_comps.push((x.0, Form::Metal, x.1));
            }
        }
        // the metal must melt, or it comes out as a sponge to be hammered
        let liquid = main_metal.is_some_and(|m| t_c >= b.melt_c(m));
        let needs_slag = slag_kg > 0.05 * (slag_kg + metal_kg) && !metal.is_empty();
        if needs_slag && t_c < SLAG_C {
            continue;
        }
        let condense = !gas.is_empty();
        let outcome = format!("{:?}{:?}{}{}", metal_comps.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>(), gas.iter().map(|x| x.0).collect::<Vec<_>>(), liquid, needs_slag);
        if last.as_ref() == Some(&outcome) {
            continue;
        }
        last = Some(outcome);
        // carbon: one atom for each oxygen removed (leaving as CO), and one for each carbide's
        let o = d.el.idx("O");
        let mut c_mol = 0.0;
        for x in &reduced {
            let (e, f) = (x.0, comps.iter().find(|c| c.0 == x.0).unwrap().1);
            if f == Form::Oxide {
                c_mol += x.1 * b.unit_atoms(e, Form::Oxide).unwrap()[o];
            }
            if x.2 == Fate::Carbide && !(iron_group && Some(x.0) != main_metal) {
                c_mol += x.1 * b.unit_atoms(x.0, Form::Carbide).unwrap()[c_el];
            }
        }
        let mut ins = vec![(g, 1.0), (carbon, c_mol * 0.012011)];
        let flux = if needs_slag { 0.3 * slag_kg } else { 0.0 };
        if flux > 0.0 {
            if let Some(cao) = b.canon(lime, Form::Oxide) {
                ins.push((cao, flux));
            }
        }
        let mut outs = Vec::new();
        let metal_label = if metal_comps.len() > 1 { format!("bullion from {label} at {bd} C") } else { String::new() };
        let sponge = 0.8; // a sponge's yield: a fifth stays in the slag (stated)
        let y = if liquid || metal.is_empty() { 0.98 } else { sponge };
        let scaled: Vec<(usize, Form, f64)> = metal_comps.iter().map(|&(e, f, n)| (e, f, n * y)).collect();
        if let Some(mg) = b.mix(&scaled, &metal_label) {
            let kg: f64 = scaled.iter().map(|&(e, f, n)| n * b.unit_kg(e, f).unwrap()).sum();
            outs.push((mg, kg));
        }
        let mut keys: Vec<&'static str> = vec![];
        if condense {
            let gas_comps: Vec<(usize, Form, f64)> = gas.iter().map(|x| (x.0, Form::Metal, x.1 * 0.9)).collect();
            let lab = if gas_comps.len() > 1 { format!("condensate from {label}") } else { String::new() };
            if let Some(cg) = b.mix(&gas_comps, &lab) {
                let kg: f64 = gas_comps.iter().map(|&(e, f, n)| n * b.unit_kg(e, f).unwrap()).sum();
                outs.push((cg, kg));
                keys.push("condenser");
            }
        }
        // a slag worth keeping: one rich in an oxide that is not common rock
        let common = ["Fe", "Si", "Ca", "Mg", "Al", "Na", "K", "Mn", "P"];
        let rare_kg: f64 = slag.iter().filter(|x| !common.contains(&b.sym(x.0))).map(|&(e, f, n)| n * b.unit_kg(e, f).unwrap()).sum();
        if slag_kg > 0.0 && rare_kg > 0.25 * slag_kg && !outs.is_empty() {
            let keep: Vec<(usize, Form, f64)> = slag.iter().filter(|x| !common.contains(&b.sym(x.0))).copied().collect();
            if let Some(sg) = b.mix(&keep, &format!("slag from {label} at {bd} C")) {
                outs.push((sg, keep.iter().map(|&(e, f, n)| n * b.unit_kg(e, f).unwrap()).sum()));
            }
        }
        if outs.is_empty() {
            continue;
        }
        // heat: the charge to temperature, the reactions' heat, the slag's melting (0.5 MJ/kg)
        let mut dh = 0.0;
        for x in &reduced {
            if let Some(lo) = b.redox[x.0].low {
                let co = sp_c(d, "CO");
                if let Ok(r) = b.th.balance(&[Sp::C(lo), Sp::E(c_el)], &[Sp::E(x.0), co], 0) {
                    let per_e = -r.iter().find(|y| y.0 == Sp::E(x.0)).map(|y| y.1).unwrap_or(1.0);
                    dh += b.th.dh(&r, t) / -per_e * x.1 / 1000.0;
                }
            }
        }
        dh += 0.5 * slag_kg;
        let kg_in = 1.0 + c_mol * 0.012011 + flux;
        let mj = b.charge_heat(kg_in, t_c, dh);
        let Some(req) = b.with_heat(&mut ins, t_c, mj, &keys) else { continue };
        let ops = 4.0 * if liquid || metal.is_empty() { 1.0 } else { 3.0 };
        let (l, p) = Builder::hours(ops, kg_in);
        let class = if condense && metal.is_empty() { "distil" } else if needs_slag { "smelt" } else { "reduce" };
        let verb = if liquid || metal.is_empty() { "smelt" } else { "reduce to a sponge" };
        b.row_rest_to_waste(class, format!("{verb} {label} with carbon at {bd} C"), ins, outs, "slag and furnace gas", l, p, vec![], req);
    }
}

fn carbide_metal_atoms(b: &Builder, e: usize) -> f64 {
    b.redox[e].carbide.map(|c| b.d.cp.list[c].atoms[e]).unwrap_or(1.0)
}

fn carbide_kg_per_mol(b: &Builder, e: usize) -> f64 {
    b.redox[e].carbide.map(|c| b.d.cp.list[c].molar_kg / b.d.cp.list[c].atoms[e]).unwrap_or(0.0)
}

/// A good as oxides and metals: a mixture already in those forms, or a mineral or crushed ore
/// that is nothing but oxides (its atoms only metals and oxygen).
pub fn oxide_comps(b: &Builder, g: usize) -> Option<Vec<(usize, Form, f64)>> {
    let d = b.d;
    match &b.m.goods[g].kind {
        Kind::Mix(c) if c.iter().all(|x| matches!(x.1, Form::Oxide | Form::Metal)) => Some(c.clone()),
        Kind::Mineral(_) | Kind::Crushed(_) => {
            if let Kind::Crushed(i) = &b.m.goods[g].kind {
                let o = &d.ores[*i];
                let vfrac: f64 = o.minerals[..o.n_valuable].iter().map(|x| x.1).sum();
                if vfrac < 0.25 {
                    return None;
                }
            }
            let atoms = &b.m.goods[g].atoms;
            if ["S", "C", "H", "N", "F", "Cl", "Br", "I"].iter().any(|s| atoms[d.el.idx(s)] > 0.0) {
                return None;
            }
            let op = open_atoms(b, atoms, 25.0);
            if !op.fume.is_empty() {
                return None;
            }
            // the oxygen must be what the oxides hold (a mineral's own oxidation state may differ:
            // magnetite's Fe3O4 is not two thirds Fe2O3); the difference is taken from or given to air
            Some(op.comps)
        }
        _ => None,
    }
}
