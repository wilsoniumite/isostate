//! Hauling by hand from physics (docs/designs/matter-haul.md at v0.6.0): for each row, the hours a person would spend
//! about 1750 moving and breaking by hand the tonnes the row moves for each unit of its main good, read from
//! the masses it takes, gives and throws away, its kind's lead inside the works and its kind's sourced
//! re-handlings; and, for the rows that win ore, the rock broken at the face, the putting underground and the
//! overburden of an open pit. The rates and their sources are in `data/handwork.toml`. It fills the class
//! `haul` of `tasks::split`. Asleep behind `p.era.hand`: nothing reads it until the hand pass does.
//!
//! The boundary, decided for this round by the matter session on 11 December 2026 and not by the designer,
//! who may overrule it: a task physics sets by energy (lifting, pumping, crushing to a size, grinding,
//! rolling) is bought as work from muscle or engines, chosen by price, so lifting and pumping stay with the
//! row's work input and nothing here counts them. A task a person's time sets (handling, hewing) is here, and
//! machines take it through the copied tasks rule. Were it overruled, this module would add the lift's hours,
//! and the labour piece would stop the work input from counting the winding too.
//!
//! The rules, each stated once:
//!
//! - **What is hauled.** Every input and output with atoms, each moved once over the kind's lead: filled into
//!   a barrow and wheeled (`fill_h_t` plus `wheel_h_tkm` times the lead). Energy goods carry no mass at the row
//!   that uses them: a fuel's mass and its ash are hauled by the furnace row that burns it, so a row that buys
//!   heat hauls no coal. Products (goods with no atoms: a metre of bridge, a tonne-km) carry none either.
//! - **Fluids are not hauled** (`is_fluid`): air and water; a well's, a brine's and the sea's ore, which are
//!   pumped; the minerals of a gas or a brine and crude oil; compounds that are gases or liquids at 25 C; an
//!   element that is not a solid at 25 C; a mixture all of whose parts are fluids. They go by pipe and pump.
//! - **The solid part of a waste** (`solid_waste_kg`). Waste labelled "built in" is a structure's own
//!   material: it was hauled into place as the input it is, and is not hauled again. In a hot row (one that
//!   takes heat, or works at 100 C or more) every atom of hydrogen, carbon, nitrogen, oxygen, sulfur, the
//!   halogens and the noble gases leaves as gas, and so does any element that boils below the row's
//!   temperature; each other element stays as its canonical oxide (as its metal where it has none): ash and
//!   slag. In a cold row the waste is all solid but for the mass of the fluids the row took in (its water,
//!   its acids, its air), which run off as they came.
//! - **Re-handlings**: a kind whose charge is handled again (a furnace charged at its top) fills and wheels
//!   every input once more over its lead.
//! - **At the face** (mine rows): coal is hewn at `hew_coal_h_t`; rock is bored and blasted at hours a tonne
//!   that go geometrically with the ore's mean Mohs hardness between limestone's and granite's (`break_h_t`);
//!   loose ground (placers, bogs and the deposits `loose` names) is dug with the shovel alone, no breaking.
//!   A crush or concentrate row's breaking is its Bond's-law work, bought as energy, and is not counted.
//! - **Underground** the ore is put to the pit bottom over the band's putting lead, at `put_h_tkm`.
//! - **Open pits** move their overburden, at the method's stripping, filled and wheeled once over the lead.
//!
//! What rests on estimates (`Haul::estimated`): the wheeling over every lead inside a works (no source read
//! gives a works' distances), the rock broken at the face (two of its numbers are estimated), the putting
//! below the first band, the stripping of every method but the open pit, and re-handlings marked estimated.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::menu::{Form, Kind, Menu, Row};
use crate::principles::Principles;
use crate::solve::Prices;
use crate::Data;

/// The rates of `data/handwork.toml`'s head.
#[derive(Clone, Debug, Deserialize)]
pub struct Rates {
    pub fill_h_t: f64,
    pub wheel_h_tkm: f64,
    pub put_h_tkm: f64,
    pub hew_coal_h_t: f64,
    pub rock_soft_h_t: f64,
    pub rock_hard_h_t: f64,
    pub rock_soft_mohs: f64,
    pub rock_hard_mohs: f64,
    pub quarry_stone_h_t: f64,
    pub put_lead_m: f64,
    pub lead_m: f64,
}

/// The putting lead of one band of depth.
#[derive(Clone, Debug, Deserialize)]
pub struct Put {
    pub band_m: [f64; 2],
    pub lead_m: f64,
}

/// A method's stripping, tonnes of overburden a tonne of ore.
#[derive(Clone, Debug, Deserialize)]
pub struct Strip {
    pub method: String,
    pub t_per_t: f64,
}

/// A kind of process that differs from one stage's lead, or handles its charge again.
#[derive(Clone, Debug, Deserialize)]
pub struct KindRate {
    pub name: String,
    #[serde(default)]
    pub rehandle: f64,
    #[serde(default)]
    pub lead_m: Option<f64>,
}

/// The whole file.
#[derive(Clone, Debug, Deserialize)]
pub struct Handwork {
    pub rates: Rates,
    #[serde(default)]
    pub put: Vec<Put>,
    #[serde(default)]
    pub strip: Vec<Strip>,
    #[serde(default)]
    pub loose: Vec<String>,
    #[serde(default)]
    pub kind: Vec<KindRate>,
}

impl Handwork {
    /// A kind's lead inside the works, metres, and its re-handlings.
    pub fn of_kind(&self, name: Option<&str>) -> (f64, f64) {
        match name.and_then(|n| self.kind.iter().find(|k| k.name == n)) {
            Some(k) => (k.lead_m.unwrap_or(self.rates.lead_m), k.rehandle),
            None => (self.rates.lead_m, 0.0),
        }
    }
    /// The putting lead at a depth, metres (the band that holds it; the deepest band below them all).
    pub fn put_lead(&self, depth_m: f64) -> f64 {
        self.put.iter().find(|p| depth_m >= p.band_m[0] && depth_m < p.band_m[1]).or(self.put.last()).map(|p| p.lead_m).unwrap_or(self.rates.put_lead_m)
    }
    /// A method's stripping, tonnes a tonne (nought for a method not listed).
    pub fn strip(&self, method: &str) -> f64 {
        self.strip.iter().find(|s| s.method == method).map(|s| s.t_per_t).unwrap_or(0.0)
    }
    /// Hours a tonne to bore and blast rock of a mean Mohs hardness (the rule of the file's head).
    pub fn break_h_t(&self, mohs: f64) -> f64 {
        let r = &self.rates;
        let x = (mohs - r.rock_soft_mohs) / (r.rock_hard_mohs - r.rock_soft_mohs);
        r.rock_soft_h_t * (r.rock_hard_h_t / r.rock_soft_h_t).powf(x)
    }
}

/// The rates, as `data/handwork.toml` gives them.
pub fn handwork() -> &'static Handwork {
    static H: OnceLock<Handwork> = OnceLock::new();
    H.get_or_init(|| parse(include_str!("../data/handwork.toml")))
}

/// Rates from a file's text.
pub fn parse(text: &str) -> Handwork {
    toml::from_str(text).expect("handwork.toml")
}

/// What a row hauls, by its parts, for one unit of its main good: tonnes and hours.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Haul {
    /// tonnes taken in, given out and thrown away as solid waste, each moved once
    pub t_in: f64,
    pub t_out: f64,
    pub t_waste: f64,
    /// tonnes of overburden moved (open pits)
    pub t_over: f64,
    /// tonnes broken by hand at the face
    pub t_broken: f64,
    /// tonne-kilometres put underground
    pub put_tkm: f64,
    /// the lead inside the works, metres, and the charge's re-handlings
    pub lead_m: f64,
    pub rehandle: f64,
    /// hours: filling, wheeling over the lead, re-handling, breaking, putting, overburden
    pub fill_h: f64,
    pub wheel_h: f64,
    pub rehandle_h: f64,
    pub break_h: f64,
    pub put_h: f64,
    pub over_h: f64,
    /// of the hours, those resting on an estimated number
    pub estimated_h: f64,
}

impl Haul {
    pub fn hours(&self) -> f64 {
        self.fill_h + self.wheel_h + self.rehandle_h + self.break_h + self.put_h + self.over_h
    }
    /// Tonnes moved once over the lead (in, out, waste and overburden).
    pub fn moved_t(&self) -> f64 {
        self.t_in + self.t_out + self.t_waste + self.t_over
    }
    fn scaled(mut self, k: f64) -> Haul {
        for x in [&mut self.t_in, &mut self.t_out, &mut self.t_waste, &mut self.t_over, &mut self.t_broken, &mut self.put_tkm, &mut self.fill_h, &mut self.wheel_h,
            &mut self.rehandle_h, &mut self.break_h, &mut self.put_h, &mut self.over_h, &mut self.estimated_h] {
            *x *= k;
        }
        self
    }
}

/// Is a good a fluid, moved by pipe or pump and not hauled? (See the module's head.)
pub fn is_fluid(m: &Menu, d: &Data, g: usize) -> bool {
    let fluid_part = |e: usize, f: Form| -> bool {
        if f == Form::Metal {
            d.el.list[e].phase != 's'
        } else {
            d.cp.canonical(e, f.role()).is_some_and(|ci| d.cp.list[ci].phase != 's')
        }
    };
    match &m.goods[g].kind {
        Kind::Air | Kind::Water => true,
        Kind::Heat(_) | Kind::Work | Kind::Electricity => false,
        Kind::Ore(i) => d.ores.get(*i).is_some_and(|o| matches!(d.deposits[o.deposit].method.as_str(), "well" | "brine" | "sea")),
        Kind::Crushed(_) => false,
        Kind::Mineral(i) => {
            let mm = &d.mins.list[*i];
            matches!(mm.class.as_str(), "gas" | "dissolved") || mm.name == "crude oil"
        }
        Kind::Compound(ci) => d.cp.list[*ci].phase != 's',
        Kind::Mix(c) => !c.is_empty() && c.iter().all(|&(e, f, _)| fluid_part(e, f)),
    }
}

/// Does a good carry mass that is hauled: atoms, not energy, not a fluid?
fn hauled(m: &Menu, fluid: &[bool], g: usize) -> bool {
    let gd = &m.goods[g];
    !gd.is_energy() && !gd.atoms.is_empty() && !fluid[g]
}

/// Is a row hot (it takes heat, or works at 100 C or more)?
pub fn is_hot(m: &Menu, r: &Row) -> bool {
    r.req.t_c >= 100.0 || r.ins.iter().any(|x| matches!(m.goods[x.0].kind, Kind::Heat(_)))
}

/// Elements that leave a hot row as gas whatever its temperature.
fn volatile(sym: &str) -> bool {
    matches!(sym, "H" | "C" | "N" | "O" | "S" | "F" | "Cl" | "Br" | "I" | "He" | "Ne" | "Ar" | "Kr" | "Xe" | "Rn")
}

/// Kilograms a mole of an element weighs where it stays in a hot row's waste: as its canonical oxide, or as
/// its metal where it has none.
fn stays_kg_mol(d: &Data, e: usize) -> f64 {
    match d.cp.canonical(e, "oxide") {
        Some(ci) if d.cp.list[ci].atoms[e] > 0.0 => d.cp.list[ci].molar_kg / d.cp.list[ci].atoms[e],
        _ => d.el.list[e].mass / 1000.0,
    }
}

/// The solid part of a row's waste, kg for one unit of its activity (the rule of the module's head).
pub fn solid_waste_kg(m: &Menu, d: &Data, r: &Row) -> f64 {
    let fluid: Vec<bool> = (0..m.goods.len()).map(|g| is_fluid(m, d, g)).collect();
    solid_waste_with(m, d, r, &fluid)
}

fn solid_waste_with(m: &Menu, d: &Data, r: &Row, fluid: &[bool]) -> f64 {
    let wastes: Vec<&Vec<f64>> = r.waste.iter().filter(|w| w.0 != "built in").map(|w| &w.1).collect();
    if wastes.is_empty() {
        return 0.0;
    }
    if is_hot(m, r) {
        let mut kg = 0.0;
        for w in &wastes {
            for (e, &n) in w.iter().enumerate() {
                if n <= 0.0 {
                    continue;
                }
                let el = &d.el.list[e];
                if volatile(&el.sym) || el.boil_c.is_some_and(|b| b < r.req.t_c) {
                    continue;
                }
                kg += n * stays_kg_mol(d, e);
            }
        }
        kg
    } else {
        let all: f64 = wastes.iter().map(|w| d.el.mass_kg(w)).sum();
        let fluid_in: f64 = r.ins.iter().filter(|x| fluid[x.0] && !m.goods[x.0].atoms.is_empty()).map(|x| x.1).sum();
        (all - fluid_in).max(0.0)
    }
}

/// The ore a mine row wins, if it is one: its index in `d.ores`.
fn mined_ore(m: &Menu, r: &Row) -> Option<usize> {
    if r.class != "mine" {
        return None;
    }
    match m.goods[r.main].kind {
        Kind::Ore(i) => Some(i),
        _ => None,
    }
}

/// How an ore is got at the face: dug (no breaking), hewn (coal) or bored and blasted (rock, by hardness).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    Dug,
    Hewn,
    Blasted(f64),
}

/// How a deposit's ore is got at the face, with its mean Mohs hardness where it is blasted.
pub fn face(d: &Data, ore: usize) -> Face {
    let h = handwork();
    let o = &d.ores[ore];
    let dt = &d.deposits[o.deposit];
    if matches!(dt.method.as_str(), "placer" | "bog") || h.loose.iter().any(|n| *n == dt.name) {
        return Face::Dug;
    }
    let val = &o.minerals[..o.n_valuable];
    if !val.is_empty() && val.iter().all(|&(mi, _)| d.mins.list[mi].is_fuel()) {
        return Face::Hewn;
    }
    let mohs: f64 = o.minerals.iter().map(|&(mi, f)| f * d.mins.list[mi].mohs).sum();
    Face::Blasted(mohs)
}

/// Each row's haul by its parts, for one unit of its main good, a side table beside `m.rows`.
pub fn breakdown(m: &Menu, d: &Data, pr: &Principles) -> Vec<Haul> {
    let h = handwork();
    let r8 = &h.rates;
    let fluid: Vec<bool> = (0..m.goods.len()).map(|g| is_fluid(m, d, g)).collect();
    let kinds = crate::kinds::of_menu(m, d, pr);
    let names = crate::kinds::all();
    let mut out = Vec::with_capacity(m.rows.len());
    for (ri, r) in m.rows.iter().enumerate() {
        let q = r.out_of(r.main);
        if !(q > 0.0) {
            out.push(Haul::default());
            continue;
        }
        let kname = kinds[ri].map(|k| names[k].name.as_str());
        let (lead_m, rehandle) = h.of_kind(kname);
        let kind_estimated = !matches!(kname, Some("roasting and smelting") | Some("ironworks"));
        let lead_km = lead_m / 1000.0;
        let kg_in: f64 = r.ins.iter().filter(|x| hauled(m, &fluid, x.0)).map(|x| x.1).sum::<f64>() + 0.0;
        let kg_out: f64 = r.outs.iter().filter(|x| hauled(m, &fluid, x.0)).map(|x| x.1).sum::<f64>() + 0.0;
        let kg_w = solid_waste_with(m, d, r, &fluid);
        let mut a = Haul { t_in: kg_in / 1000.0, t_out: kg_out / 1000.0, t_waste: kg_w / 1000.0, lead_m, rehandle, ..Haul::default() };
        if let Some(oi) = mined_ore(m, r) {
            if hauled(m, &fluid, r.main) {
                let o = &d.ores[oi];
                let method = d.deposits[o.deposit].method.as_str();
                let won = kg_out / 1000.0;
                match face(d, oi) {
                    Face::Dug => {}
                    Face::Hewn => {
                        a.t_broken = won;
                        a.break_h = won * r8.hew_coal_h_t;
                    }
                    Face::Blasted(mohs) => {
                        a.t_broken = won;
                        a.break_h = won * h.break_h_t(mohs);
                        a.estimated_h += a.break_h;
                    }
                }
                if method == "underground" {
                    let lead = h.put_lead(o.depth_m);
                    a.put_tkm = won * lead / 1000.0;
                    a.put_h = a.put_tkm * r8.put_h_tkm;
                    if o.depth_m >= 100.0 {
                        a.estimated_h += a.put_h;
                    }
                }
                // the overburden filled and wheeled once over the lead to its tip
                a.t_over = won * h.strip(method);
                a.over_h = a.t_over * (r8.fill_h_t + r8.wheel_h_tkm * lead_km);
                a.estimated_h += if method == "open_pit" { a.t_over * r8.wheel_h_tkm * lead_km } else { a.over_h };
            }
        }
        let moved = a.t_in + a.t_out + a.t_waste;
        a.fill_h = moved * r8.fill_h_t;
        a.wheel_h = moved * r8.wheel_h_tkm * lead_km;
        a.estimated_h += a.wheel_h;
        a.rehandle_h = rehandle * a.t_in * (r8.fill_h_t + r8.wheel_h_tkm * lead_km);
        if kind_estimated {
            a.estimated_h += a.rehandle_h;
        } else {
            a.estimated_h += rehandle * a.t_in * r8.wheel_h_tkm * lead_km;
        }
        let a = a.scaled(1.0 / q);
        out.push(if a.hours().is_finite() && a.hours() >= 0.0 { a } else { Haul::default() });
    }
    out
}

/// Each row's hand haul hours for one unit of its main good (not a unit of the row's activity: rows are
/// scaled at `Menu::add_row`, so multiply by `Row::out_of(row.main)` to have them per unit of activity), a
/// side table beside `m.rows`. matter-tend's `tasks::split` builds on this one signature.
pub fn haul_hours(m: &Menu, d: &Data, pr: &Principles) -> Vec<f64> {
    breakdown(m, d, pr).iter().map(|h| h.hours()).collect()
}

/// The templates that already buy the lift of what they build (as work in their own rows).
pub const BUY_THEIR_LIFT: [&str; 4] = ["embankment", "cutting", "tunnel", "lock"];

/// A template row's material lifted into place, MJ for one unit of its main good: the material's mass
/// (every input hauled) times g times its mean lift, half the product's height (a building's storeys times
/// the storey's height). Nought for a row that is not a template's, a product with no height, and the
/// templates that already buy their lift (`BUY_THEIR_LIFT`). A side table beside `m.rows`. Under the
/// boundary of the module's head this is energy, bought as work in the template's own row: nothing reads it
/// yet (`templates.rs` is another piece's).
pub fn lift_mj(m: &Menu, d: &Data, pr: &Principles) -> Vec<f64> {
    let fluid: Vec<bool> = (0..m.goods.len()).map(|g| is_fluid(m, d, g)).collect();
    let prod_of: std::collections::HashMap<usize, &crate::principles::Product> = pr.products.iter().map(|p| (p.good, p)).collect();
    m.rows.iter().enumerate().map(|(ri, r)| {
        let Some(info) = pr.info.get(&ri) else { return 0.0 };
        if BUY_THEIR_LIFT.contains(&info.template) {
            return 0.0;
        }
        let Some(p) = prod_of.get(&info.product) else { return 0.0 };
        let param = |k: &str| p.params.iter().find(|x| x.0 == k).map(|x| x.1);
        let height = param("height_m").or(param("storeys").map(|n| n * pr.settings.storey_m));
        let Some(hm) = height else { return 0.0 };
        let q = r.out_of(r.main);
        if !(q > 0.0) {
            return 0.0;
        }
        let kg: f64 = r.ins.iter().filter(|x| hauled(m, &fluid, x.0)).map(|x| x.1).sum();
        kg * d.world.g * hm / 2.0 / 1e6 / q
    }).collect()
}

/// Each good's hauling along its whole chain, hours for one unit of it: the cost recursion of Leontief and
/// Sraffa, with each row's haul hours (for one unit of its activity) in place of its hours, along the rows
/// `best` names (one for each good, as `Prices.best` gives them). A row's joint products share its haul by
/// their value at the prices `p` (a good with no finite price, or a row whose outputs have none, puts the
/// whole on the row's main good). Iterated from nought until nothing moves by 1e-12 of itself; goods no
/// row makes are nought.
pub fn chain(m: &Menu, per_activity: &[f64], p: &Prices, best: &[Option<usize>]) -> Vec<f64> {
    let n = m.goods.len();
    let mut hh = vec![0.0; n];
    for _ in 0..20_000 {
        let mut moved = 0.0f64;
        for g in 0..n {
            let Some(ri) = best[g] else { continue };
            let r = &m.rows[ri];
            let net = |k: usize| r.out_of(k) - r.in_of(k);
            let ng = net(g);
            if !(ng > 0.0) {
                continue;
            }
            let mut c = per_activity[ri];
            for &(i, a) in &r.ins {
                if r.outs.iter().any(|o| o.0 == i) {
                    continue;
                }
                c += a * hh[i];
            }
            let mut v = 0.0;
            let mut seen: Vec<usize> = Vec::new();
            for &(k, _) in &r.outs {
                if seen.contains(&k) {
                    continue;
                }
                seen.push(k);
                let nk = net(k);
                if nk > 0.0 && p.p[k].is_finite() {
                    v += nk * p.p[k];
                }
            }
            let share = if v > 0.0 && p.p[g].is_finite() { ng * p.p[g] / v } else if g == r.main { 1.0 } else { 0.0 };
            let x = share * c / ng;
            let x = if x.is_finite() { x } else { 0.0 };
            let dlt = (x - hh[g]).abs() / x.abs().max(1e-300);
            if dlt > moved {
                moved = dlt;
            }
            hh[g] = x;
        }
        if moved < 1e-12 {
            break;
        }
    }
    hh
}

/// Each row's haul hours for one unit of its activity (`haul_hours` times the row's output of its main good).
pub fn per_activity(m: &Menu, per_main: &[f64]) -> Vec<f64> {
    m.rows.iter().zip(per_main).map(|(r, h)| h * r.out_of(r.main)).collect()
}

/// One ore's own chain: its mine row, its crush row (none for a fluid ore) and its dressing row by a method.
#[derive(Clone, Debug)]
pub struct OreChain {
    pub mine: usize,
    pub crush: Option<usize>,
    pub dress: usize,
    /// the dressing row's main good (its first valuable mineral), and the element the deposit is worked for
    pub conc: usize,
    pub element: Option<usize>,
}

/// The rows of one ore's chain with a dressing method (`method` is the head of the dressing row's name,
/// before " of "); None where the ore has no such row.
pub fn ore_chain(m: &Menu, d: &Data, ore: usize, method: &str) -> Option<OreChain> {
    let og = m.goods.iter().position(|g| g.kind == Kind::Ore(ore))?;
    let mine = m.rows.iter().position(|r| r.class == "mine" && r.main == og)?;
    let crush = m.rows.iter().position(|r| r.class == "crush" && r.ins.iter().any(|x| x.0 == og));
    let src = match crush {
        Some(c) => m.rows[c].main,
        None => og,
    };
    let dress = m.rows.iter().position(|r| r.class == "concentrate" && r.ins.iter().any(|x| x.0 == src) && r.name.split(" of ").next() == Some(method))?;
    let e = d.el.idx(&d.deposits[d.ores[ore].deposit].element);
    let element = m.goods.iter().position(|g| g.element() == Some(e));
    Some(OreChain { mine, crush, dress, conc: m.rows[dress].main, element })
}

/// The whole chain's haul along one ore's own rows: `best` with the ore's mine, crush and dressing rows
/// named for the goods they make (every valuable mineral the dressing row gives), then `chain`.
pub fn along_ore(m: &Menu, oc: &OreChain, per_activity: &[f64], p: &Prices) -> Vec<f64> {
    let mut best = p.best.clone();
    best[m.rows[oc.mine].main] = Some(oc.mine);
    if let Some(c) = oc.crush {
        best[m.rows[c].main] = Some(c);
    }
    for &(g, _) in &m.rows[oc.dress].outs {
        best[g] = Some(oc.dress);
    }
    chain(m, per_activity, p, &best)
}
