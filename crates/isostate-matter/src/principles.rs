//! Principles, the middle layer: materials with properties, and templates that
//! write rows from those properties and the world's constants. This module holds
//! what the templates share: the keys of know-how they add to stage 1's, the six
//! stand-in steps from 1750 to 2000, the settings a template reads, the context
//! that writes rows, and the bookkeeping that says which template, material and
//! member each row is.
//!
//! The rule every template follows (docs/designs/matter-principles.md at v0.6.0): a
//! template is a function that, for each configuration (a span, a height, a
//! pressure) and each material that qualifies, writes one row whose quantities
//! come from a formula of the material's properties and the world's constants.
//! Self-weight is written as a self-input: a member that must carry itself takes
//! a share `a` of its own product. A row is written even when a >= 1; the solver,
//! not the template, finds it impossible.

use std::collections::HashMap;

use crate::capability::{Capability, Req};
use crate::menu::{Good, Kind, Menu, Row};
use crate::rules::Builder;
use crate::solve::{self, Joint, Prices};
use crate::{generate, Data, World};

/// The keys this stage adds to stage 1's (capability.rs): (key, what it stands for, its year in our
/// history). The steps below are stand-ins and read no year; stage 3's run does: `history::capability`
/// knows each key from its year on.
pub const KEYS: &[(&str, &str, i32)] = &[
    // a trade divided among hands, "about eighteen distinct operations" for a pin (Smith 1776, I.1): what a small
    // works knows and a hearth does not (machines.rs, the pins; 20 December 2026). Its year is John Tilsley's pin
    // works at Gloucester, from memory; any year before 1750 serves, since Smith saw such works at work
    ("manufactory", "a trade divided among many hands in one shop, each at one operation", 1626),
    ("rotation", "a rotation of crops with clover, fixing nitrogen", 1730),
    ("crucible", "steel melted in clay crucibles", 1740),
    ("hydraulic_lime", "lime that sets under water", 1756),
    ("watt", "the separate condenser", 1769),
    ("mule", "the spinning jenny and mule", 1779),
    ("argand", "the Argand oil lamp", 1780),
    ("puddling", "wrought iron puddled from pig iron with coal", 1784),
    ("high_pressure", "boilers and engines at high pressure", 1800),
    ("gas_light", "coal gas piped for lighting", 1807),
    ("canning", "food sealed in tinned iron cans", 1810),
    ("macadam", "roads of graded broken stone", 1815),
    ("power_loom", "the power loom", 1822),
    ("portland", "Portland cement burned at 1450 C", 1824),
    ("tunnel_shield", "the tunnelling shield", 1825),
    ("reaper", "the horse reaper and the threshing machine", 1831),
    ("steam_shovel", "the steam shovel", 1839),
    ("superphosphate", "phosphate rock opened with sulfuric acid", 1842),
    ("gutta_percha", "gutta-percha moulded", 1843),
    ("vulcanisation", "rubber vulcanised with sulfur", 1844),
    ("wood_pulp", "paper from wood pulp", 1844),
    ("aniline", "dyes from coal tar", 1856),
    ("elevator", "the safety lift for passengers", 1857),
    ("rock_drill", "the pneumatic rock drill", 1861),
    ("open_hearth", "the regenerative open-hearth furnace", 1865),
    ("dynamite", "nitroglycerine held in earth", 1867),
    ("compound", "the compound and triple-expansion engine", 1870),
    ("refrigeration", "mechanical refrigeration", 1873),
    ("ic_engine", "the internal combustion engine", 1876),
    ("carbon_filament", "the carbon filament lamp in a vacuum", 1879),
    ("chrome_tanning", "leather tanned with chromium salts", 1884),
    ("steel_frame", "the steel-framed building", 1885),
    ("gas_mantle", "the incandescent gas mantle", 1891),
    ("reinforced", "concrete reinforced with steel bars", 1892),
    ("diesel", "the compression-ignition engine", 1897),
    ("hss", "high-speed tool steel", 1900),
    ("arc_steel", "steel melted in the electric arc", 1900),
    ("tarmac", "roads bound with tar or bitumen", 1902),
    ("aircraft", "the powered aeroplane", 1903),
    ("age_hardening", "aluminium alloys hardened by ageing", 1906),
    ("bakelite", "the first plastic from phenol", 1907),
    ("tungsten_filament", "the drawn tungsten filament", 1910),
    ("stainless", "stainless steel", 1913),
    ("tractor", "the farm tractor", 1917),
    ("carbide", "cemented tungsten carbide tools", 1926),
    ("welding", "arc-welded steel structures", 1930),
    ("pvc", "PVC", 1931),
    ("alnico", "alnico magnets", 1931),
    ("mineral_wool", "glass wool for insulation", 1933),
    ("nylon", "nylon", 1938),
    ("fluorescent", "the fluorescent lamp", 1938),
    ("polyethylene", "polyethylene", 1939),
    ("jet", "the gas turbine for flight", 1939),
    ("synthetic_rubber", "synthetic rubber", 1942),
    ("vacuum_arc", "metals remelted in a vacuum arc", 1950),
    ("zone_refining", "zone refining and single crystals", 1951),
    ("ferrite", "ceramic ferrite magnets", 1952),
    ("bof", "the basic oxygen furnace", 1952),
    ("anfo", "ammonium nitrate and fuel oil", 1955),
    ("siemens_silicon", "polysilicon by the Siemens reactor", 1957),
    ("supercritical", "boilers above water's critical point", 1957),
    ("dwarf_wheat", "short-strawed wheat that takes nitrogen without falling over", 1960),
    ("tbm", "the tunnel boring machine in hard rock", 1970),
    ("ndfeb", "neodymium magnets", 1984),
    ("led", "the white light-emitting diode", 1996),
];

/// A key by name as a static string: stage 1's or this stage's. Panics on a name neither knows,
/// so that a typing slip in a data file is caught when the menu is built.
pub fn key(name: &str) -> &'static str {
    if let Some(k) = crate::capability::KEYS.iter().find(|k| k.0 == name) {
        return k.0;
    }
    if let Some(k) = KEYS.iter().find(|k| k.0 == name) {
        return k.0;
    }
    panic!("no key {name}")
}

/// The six stand-in steps of our world, near 1750, 1800, 1850, 1900, 1950 and 2000: each the
/// stage 1 keys and this stage's keys known by then, the hottest furnace and the best engine.
pub fn steps() -> Vec<Capability> {
    let mut out = Vec::new();
    let add = |c: &mut Capability, ks: &[&str]| {
        for k in ks {
            c.keys.insert(key(k).to_string());
        }
    };
    let mut c = Capability::ancient(1600.0);
    add(&mut c, &["condenser", "coking", "steam_engine", "acids", "crucible", "rotation", "manufactory"]);
    add(&mut c, &["hearth_grate"]);
    c.engine_eff = 0.01;
    out.push(c.clone().named("1750"));
    add(&mut c, &["alkali", "watt", "puddling", "hydraulic_lime", "mule", "argand"]);
    add(&mut c, &["hearth_rumford", "hearth_range"]);
    c.engine_eff = 0.03;
    out.push(c.clone().named("1800"));
    add(&mut c, &["hot_blast", "parkes", "metallothermy", "fractional_crystallisation", "high_pressure", "gas_light", "canning", "macadam", "portland",
        "power_loom", "tunnel_shield", "superphosphate", "reaper", "gutta_percha", "vulcanisation", "wood_pulp", "steam_shovel"]);
    add(&mut c, &["spring_pole"]);
    add(&mut c, &["hearth_stove", "hearth_central"]);
    c.engine_eff = 0.08;
    out.push(c.clone().named("1850"));
    add(&mut c, &["converter", "pgm_refining", "refinery", "solvay", "contact_acid", "electricity", "turbine", "magnetic_separation", "cyanide", "bayer",
        "cryogenics", "elevator", "aniline", "rock_drill", "open_hearth", "dynamite", "compound", "refrigeration", "ic_engine", "carbon_filament",
        "chrome_tanning", "steel_frame", "gas_mantle", "reinforced", "diesel", "hss", "arc_steel", "tarmac"]);
    add(&mut c, &["cable_tool", "rotary"]);
    add(&mut c, &["oil_burner", "gas_main"]);
    add(&mut c, &["traction_engine"]);
    add(&mut c, &["hearth_gas_cooker", "hearth_gas_fire"]);
    c.engine_eff = 0.15;
    c.hottest_c = 2000.0;
    out.push(c.clone().named("1900"));
    add(&mut c, &["flotation", "haber", "chlorination", "hydrogen_reduction", "kroll", "aircraft", "age_hardening", "bakelite", "tungsten_filament",
        "stainless", "tractor", "carbide", "welding", "pvc", "alnico", "mineral_wool", "nylon", "fluorescent", "polyethylene", "jet", "synthetic_rubber",
        "vacuum_arc"]);
    add(&mut c, &["hearth_electric_cooker", "hearth_electric_fire"]);
    c.engine_eff = 0.30;
    out.push(c.clone().named("1950"));
    add(&mut c, &["solvent_extraction", "zone_refining", "ferrite", "bof", "anfo", "siemens_silicon", "supercritical", "dwarf_wheat", "tbm", "ndfeb", "led"]);
    c.engine_eff = 0.38;
    c.hottest_c = 3000.0;
    out.push(c.named("2000"));
    out
}

/// What the templates read beyond the world's constants (World: gravity, the air's density, the
/// wind). Each may be set from an example's command line, `--set p.NAME=VALUE`.
#[derive(Clone, Debug)]
pub struct Settings {
    /// the live load on a floor, kPa (offices and dwellings: 2 to 3)
    pub floor_live_kpa: f64,
    /// the height of a storey, m
    pub storey_m: f64,
    /// the design wind for structures, m/s (a fifty-year gust in a temperate country)
    pub design_wind_m_s: f64,
    /// a bridge's or viaduct's deck load, tonnes a metre: two railway tracks or a road ten metres
    /// wide, live load and deck together
    pub deck_t_m: f64,
    /// the rent of farmland, hours a hectare a year (England near 1750: a pound a hectare against a labourer's twenty a year of 3,000 hours, about 150)
    pub farm_rent_h_ha: f64,
    /// the rent of land in a town, hours a square metre (the storeys' sweep changes it)
    pub town_rent_h_m2: f64,
    /// the traffic over a way, millions of tonnes a year, and the years it is counted for
    pub traffic_mt: f64,
    pub traffic_years: f64,
    /// the era's switches for the route's mends, every one off (`--set p.era.NAME=V`; era.rs)
    pub era: crate::era::EraSettings,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { floor_live_kpa: 3.0, storey_m: 3.5, design_wind_m_s: 40.0, deck_t_m: 12.5, farm_rent_h_ha: 150.0, town_rent_h_m2: 20.0, traffic_mt: 1.0, traffic_years: 50.0,
            era: crate::era::EraSettings::default() }
    }
}

impl Settings {
    pub fn set(&mut self, name: &str, v: f64) -> Result<(), String> {
        if let Some(e) = name.strip_prefix("era.") {
            return self.era.set(e, v);
        }
        match name {
            "floor_live_kpa" => self.floor_live_kpa = v,
            "storey_m" => self.storey_m = v,
            "design_wind_m_s" => self.design_wind_m_s = v,
            "deck_t_m" => self.deck_t_m = v,
            "farm_rent_h_ha" => self.farm_rent_h_ha = v,
            "town_rent_h_m2" => self.town_rent_h_m2 = v,
            "traffic_mt" => self.traffic_mt = v,
            "traffic_years" => self.traffic_years = v,
            _ => return Err(format!("no setting p.{name}")),
        }
        Ok(())
    }

    /// The world and the settings from a command line: `--set p.NAME=V` are this stage's, every
    /// other `--set` and `--world` the world's (World::from_args).
    pub fn from_args(args: &[String]) -> (World, Settings, Vec<String>) {
        let mut s = Settings::default();
        let mut rest = Vec::new();
        let mut i = 0;
        while i < args.len() {
            if args[i] == "--set" && i + 1 < args.len() && args[i + 1].starts_with("p.") {
                let (k, v) = args[i + 1][2..].split_once('=').unwrap_or_else(|| panic!("--set wants name=value"));
                s.set(k, v.parse().unwrap_or_else(|_| panic!("{v} is not a number"))).unwrap_or_else(|e| panic!("{e}"));
                i += 2;
            } else {
                rest.push(args[i].clone());
                i += 1;
            }
        }
        let (w, rest) = World::from_args(&rest);
        (w, s, rest)
    }
}

/// The templates whose steel must be made in bulk (see `Ctx::row`).
pub const BULK: [&str; 13] = ["column", "pier", "beam", "arch", "viaduct", "tower", "building", "boiler", "pipe", "vessel", "track", "ship", "aircraft"];

/// What a row of this stage is: its template, the product it makes, the material it is made of (if
/// one), the member good it is built on (if a structure), and a label of its configuration.
#[derive(Clone, Debug)]
pub struct Info {
    pub template: &'static str,
    pub product: usize,
    pub mat: Option<usize>,
    pub member: Option<usize>,
    pub label: String,
}

/// A product a template writes: its good, its template and its configuration's numbers.
#[derive(Clone, Debug)]
pub struct Product {
    pub key: String,
    pub good: usize,
    pub template: &'static str,
    pub params: Vec<(&'static str, f64)>,
}

/// Everything this stage adds to a menu, beside the menu itself.
#[derive(Clone, Debug, Default)]
pub struct Principles {
    pub mats: Vec<crate::materials::Mat>,
    pub mat_index: HashMap<String, usize>,
    /// the material whose good a good is, by good
    pub mat_of_good: HashMap<usize, usize>,
    pub info: HashMap<usize, Info>,
    pub products: Vec<Product>,
    pub product_index: HashMap<String, usize>,
    /// Bills for processes added to this menu alone, outside the common plant file.
    pub extra_bills: Vec<&'static crate::plant_bills::File>,
    /// rows a template meant to write and could not (a material route whose outputs held more atoms
    /// than its inputs, a good it named that is not there): each a line saying why
    pub failed: Vec<String>,
    pub settings: Settings,
}

impl Principles {
    pub fn mat(&self, key: &str) -> Option<&crate::materials::Mat> {
        self.mat_index.get(key).map(|&i| &self.mats[i])
    }
    pub fn product(&self, key: &str) -> Option<usize> {
        self.product_index.get(key).map(|&i| self.products[i].good)
    }
    /// Products of a template.
    pub fn of_template(&self, t: &str) -> Vec<&Product> {
        self.products.iter().filter(|p| p.template == t).collect()
    }
}

/// The context templates write in: stage 1's builder (its menu and its goods) and this stage's books.
pub struct Ctx<'a> {
    pub b: Builder<'a>,
    pub p: Principles,
}

impl<'a> Ctx<'a> {
    pub fn d(&self) -> &'a Data {
        self.b.d
    }
    pub fn g(&self) -> f64 {
        self.b.d.world.g
    }
    pub fn s(&self) -> &Settings {
        &self.p.settings
    }

    /// A good by its key (see data/materials.toml's head); None if the world has no such thing.
    pub fn good(&mut self, k: &str) -> Option<usize> {
        let d = self.b.d;
        if let Some(sym) = k.strip_prefix("el:") {
            return d.el.by_sym.get(sym).map(|&e| self.b.element(e));
        }
        if let Some(n) = k.strip_prefix("min:") {
            return d.mins.list.iter().position(|m| m.name == n).map(|i| self.b.mineral(i));
        }
        if let Some(n) = k.strip_prefix("cpd:") {
            return d.cp.list.iter().position(|c| c.name == n).map(|_| self.b.compound(n));
        }
        if let Some(n) = k.strip_prefix("ore:") {
            return shallow_typical(d, n).map(|i| self.b.ore(i));
        }
        if let Some(n) = k.strip_prefix("crushed:") {
            return shallow_typical(d, n).map(|i| self.b.crushed(i));
        }
        if k.starts_with("mat:") || k.starts_with("prod:") || k.starts_with("nat:") {
            return self.b.m.good(k);
        }
        match k {
            "work" => Some(self.b.work()),
            "electricity" => Some(self.b.elec()),
            "air" => Some(self.b.air()),
            "water" => Some(self.b.water()),
            _ => {
                if let Some(t) = k.strip_prefix("heat:") {
                    return t.parse().ok().map(|b| self.b.heat(b));
                }
                self.b.m.good(k)
            }
        }
    }

    /// A good that must be there: a missing one is a fault in this stage's code, not in a world.
    pub fn need(&mut self, k: &str) -> usize {
        self.good(k).unwrap_or_else(|| panic!("no good {k}"))
    }

    /// A good with no atoms (a product: a metre of bridge, a megajoule of light, a tonne-kilometre).
    pub fn product(&mut self, template: &'static str, key: String, name: String, params: Vec<(&'static str, f64)>) -> usize {
        let full = format!("prod:{key}");
        let (g, new) = self.b.m.add_good(full.clone(), Good { name, kind: Kind::Mix(vec![]), atoms: vec![] });
        if new {
            self.p.product_index.insert(full.clone(), self.p.products.len());
            self.p.products.push(Product { key: full, good: g, template, params });
        }
        g
    }

    /// Write a template's row: `ins` (zero amounts dropped), a self-input `self_in` of the product,
    /// hours, sites and needs; every atom the inputs hold is built into the product, so it is written
    /// as waste. Returns the row, or None if a number is not finite (a configuration past any
    /// sense, as a cable whose own weight overflows) or the menu already had the same row.
    #[allow(clippy::too_many_arguments)]
    pub fn row(&mut self, template: &'static str, prod: usize, ins: Vec<(usize, f64)>, self_in: f64, hours: (f64, f64), sites: Vec<(usize, f64)>,
        req: Req, mat: Option<usize>, member: Option<usize>, label: String) -> Option<usize> {
        let mut ins: Vec<(usize, f64)> = ins.into_iter().filter(|x| x.1 != 0.0).collect();
        if ins.iter().any(|x| !x.1.is_finite() || x.1 < 0.0) || !self_in.is_finite() || !hours.0.is_finite() || !hours.1.is_finite() {
            return None;
        }
        if self_in > 0.0 {
            ins.push((prod, self_in));
        }
        // steel in bulk: cementation and the crucible make bars and ingots of a few tens of kilograms, enough
        // for tools, springs and wire but not for a girder, a rail, a boiler's plate or a hull; those wait
        // for steel made by the tonne (the converter and after)
        let mut req = req;
        if let Some(mi) = mat {
            if self.p.mats[mi].key.starts_with("steel_") && BULK.contains(&template) && !req.keys.contains(&key("converter")) {
                req.keys.push(key("converter"));
            }
        }
        let n_before = self.b.m.rows.len();
        let r = self.b.row_rest_to_waste(template, label.clone(), ins, vec![(prod, 1.0)], "built in", hours.0, hours.1, sites, req)?;
        if self.b.m.rows.len() > n_before {
            self.p.info.insert(r, Info { template, product: prod, mat, member, label });
        }
        Some(r)
    }

    /// Write a row that makes goods with atoms (a material, a crop), its waste the rest of its inputs.
    #[allow(clippy::too_many_arguments)]
    pub fn make(&mut self, class: &'static str, name: String, ins: Vec<(usize, f64)>, outs: Vec<(usize, f64)>, hours: (f64, f64), sites: Vec<(usize, f64)>,
        req: Req, mat: Option<usize>) -> Option<usize> {
        let ins: Vec<(usize, f64)> = ins.into_iter().filter(|x| x.1 > 0.0).collect();
        let prod = outs.first()?.0;
        let n_before = self.b.m.rows.len();
        match self.b.row_rest_to_waste(class, name.clone(), ins, outs, "slag, gas and losses", hours.0, hours.1, sites, req) {
            Some(r) => {
                if self.b.m.rows.len() > n_before {
                    self.p.info.insert(r, Info { template: class, product: prod, mat, member: None, label: name });
                }
                Some(r)
            }
            None => {
                self.p.failed.push(format!("{class}: {name}: its outputs hold atoms its inputs do not"));
                None
            }
        }
    }

    pub fn nature(&mut self, class: &'static str, name: String, outs: Vec<(usize, f64)>, hours: (f64, f64), sites: Vec<(usize, f64)>, req: Req) -> Option<usize> {
        self.nature_with(class, name, vec![], outs, hours, sites, req)
    }

    /// A row of nature's (a forest, a field's own fertility, whales): no material in (energy may be: a
    /// sawmill's work), atoms from the site.
    #[allow(clippy::too_many_arguments)]
    pub fn nature_with(&mut self, class: &'static str, name: String, energy: Vec<(usize, f64)>, outs: Vec<(usize, f64)>, hours: (f64, f64), sites: Vec<(usize, f64)>,
        req: Req) -> Option<usize> {
        let prod = outs.first()?.0;
        let main = prod;
        assert!(energy.iter().all(|x| self.b.m.goods[x.0].atoms.is_empty()), "a row of nature takes no material");
        let n_before = self.b.m.rows.len();
        let r = self.b.add(Row { class, name: name.clone(), ins: energy, outs, waste: vec![], labour: hours.0, plant: hours.1, sites, req, main })?;
        if self.b.m.rows.len() > n_before {
            let mat = self.p.mat_of_good.get(&prod).copied();
            self.p.info.insert(r, Info { template: class, product: prod, mat, member: None, label: name });
        }
        Some(r)
    }
}

/// The shallowest typical ore of a deposit type, by the type's name.
pub fn shallow_typical(d: &Data, deposit: &str) -> Option<usize> {
    let di = d.deposits.iter().position(|t| t.name == deposit)?;
    d.ores.iter().enumerate().filter(|(_, o)| o.deposit == di && o.grade == "typical").min_by(|a, b| a.1.depth_m.partial_cmp(&b.1.depth_m).unwrap()).map(|(i, _)| i)
}

/// The menu with this stage's rows: stage 1's bottom-up menu, then the materials, then every template
/// in the order their goods are needed.
pub fn build(d: &Data, s: &Settings) -> (Menu, Principles) {
    let (m, _) = generate::bottom_up(d);
    extend(d, m, s)
}

/// This stage's rows laid on a menu stage 1 built.
pub fn extend(d: &Data, m: Menu, s: &Settings) -> (Menu, Principles) {
    let mut b = Builder::new(d);
    b.m = m;
    let mut c = Ctx { b, p: Principles { settings: s.clone(), ..Default::default() } };
    crate::materials::write(&mut c);
    crate::living::write(&mut c);
    crate::machines::write_early(&mut c);
    crate::materials::write_routes(&mut c);
    crate::machines::write_wire(&mut c);
    crate::needs::write_ware(&mut c);
    crate::templates::write(&mut c);
    crate::machines::write(&mut c);
    crate::carriage::write(&mut c);
    crate::needs::write(&mut c);
    // the route's build-time rows (plant, carting, drilling), each only when its switch is on: era.rs
    crate::era::build(&mut c);
    // every row filed again under its key as it now is, before stage 3 adds its rows: stage 1's burn rows
    // take their hours, carting its leads and drilling its first methods in place, after add_row (menu.rs)
    c.b.m.rekey();
    (c.b.m, c.p)
}

/// Rents for the recursion: every site at zero but farmland and town land, at the settings' rents.
pub fn rents(m: &Menu, s: &Settings) -> Vec<f64> {
    let mut r = vec![0.0; m.sites.len()];
    if let Some(&i) = m.site_index.get("farmland") {
        r[i] = s.farm_rent_h_ha;
    }
    if let Some(&i) = m.site_index.get("town land") {
        r[i] = s.town_rent_h_m2;
    }
    r
}

/// The recursion at a step, with the settings' rents.
pub fn prices(m: &Menu, s: &Settings, cap: &Capability) -> Prices {
    let allowed = m.allowed(cap);
    solve::recursion(m, &allowed, Joint::Whole, &rents(m, s), 50_000)
}

/// A row's unit cost at solved prices: (inputs other than its product, hours, rents) / (output less
/// self-input): the recursion's own closed form. Infinite where the row is at or past its wall, or an
/// input has no price.
pub fn unit_cost(m: &Menu, r: &Row, p: &[f64], rent: &[f64]) -> f64 {
    let j = r.main;
    let q = r.out_of(j);
    let a = r.in_of(j);
    if q <= a {
        return f64::INFINITY;
    }
    let mut c = r.hours();
    for &(g, x) in &r.ins {
        if g == j {
            continue;
        }
        if !p[g].is_finite() {
            return f64::INFINITY;
        }
        c += x * p[g];
    }
    for &(si, x) in &r.sites {
        c += x * rent.get(si).copied().unwrap_or(0.0);
    }
    let _ = m;
    c / (q - a)
}

/// The material a good is chosen to be made of at a solution: the material of its best row, or of
/// that row's member's best row, down the chain of members.
pub fn material_of(m: &Menu, pr: &Principles, p: &Prices, good: usize) -> Option<usize> {
    let mut g = good;
    for _ in 0..8 {
        let ri = p.best[g]?;
        let info = pr.info.get(&ri)?;
        if let Some(mi) = info.mat {
            return Some(mi);
        }
        g = info.member?;
    }
    let _ = m;
    None
}

/// The self-input share of a row: what of its own product it takes for each unit it gives.
pub fn self_share(r: &Row) -> f64 {
    let q = r.out_of(r.main);
    if q > 0.0 { r.in_of(r.main) / q } else { f64::INFINITY }
}

/// The capability by name among the steps (or "all").
pub fn step(name: &str) -> Capability {
    if name == "all" {
        return Capability::all();
    }
    steps().into_iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no step {name}"))
}

/// The six steps with the era's reach laid on each (era.rs's entry for a step's capability): `steps()`
/// itself when `p.era.reach` is off.
pub fn steps_with(s: &Settings) -> Vec<Capability> {
    steps().into_iter().map(|c| crate::era::step_capability(c, &s.era)).collect()
}

/// One step by name, with the era's reach laid on it (see `steps_with`).
pub fn step_with(name: &str, s: &Settings) -> Capability {
    crate::era::step_capability(step(name), &s.era)
}

/// Allowed rows at a capability with one template's rows held to one material (for the sweeps that ask
/// what a material alone could do): rows of `template` whose material is not `mat` are taken out.
pub fn allowed_only(m: &Menu, pr: &Principles, cap: &Capability, template: &str, mat: usize) -> Vec<bool> {
    let mut a = m.allowed(cap);
    for (ri, info) in &pr.info {
        if info.template == template && info.mat != Some(mat) {
            a[*ri] = false;
        }
    }
    a
}

/// Hours of labour and plant to shape and build `kg` of a material in place: a family's hours a tonne
/// (stated in materials.rs), divided by the material's workability; plant half the labour.
pub fn build_hours(m: &crate::materials::Mat, kg: f64) -> (f64, f64) {
    let h = m.build_h_t() * kg / 1000.0 / m.work.max(0.05);
    (h, 0.5 * h)
}

/// What a good's best row spends at a solution, a unit of the good: its hours, each input's share and each
/// site's rent, largest first, and the row's name and self-input. For reading a chain by hand.
pub fn explain(m: &Menu, p: &Prices, rent: &[f64], good: usize) -> Option<(String, f64, Vec<(String, f64)>)> {
    let ri = p.best[good]?;
    let r = &m.rows[ri];
    let q = r.out_of(good);
    let a = r.in_of(good);
    let k = 1.0 / (q - a);
    let mut parts = vec![("hours".to_string(), r.hours() * k)];
    for &(g, x) in &r.ins {
        if g != good {
            parts.push((format!("{:.4} of {}", x * k, m.goods[g].name), x * p.p[g] * k));
        }
    }
    for &(si, x) in &r.sites {
        parts.push((format!("site {}", m.sites[si].name), x * rent.get(si).copied().unwrap_or(0.0) * k));
    }
    parts.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal));
    Some((r.name.clone(), a / q, parts))
}
