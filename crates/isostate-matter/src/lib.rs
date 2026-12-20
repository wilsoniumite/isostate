//! Isolated State, matter from the bottom up (a proof of concept): the elements
//! from hydrogen to uranium, minerals with their compositions, ores and
//! deposits, chemistry as rules that write the rows freeing each element, energy,
//! and two solvers that price any menu: the cost recursion with the choice of
//! technique (Leontief 1936, Sraffa 1960) and the activity-analysis linear
//! programme whose duals are prices and rents.
//!
//! docs/designs/matter.md says what this is for and what it found; the crate's
//! README says how to run it.

pub mod capability;
pub mod chem;
pub mod csv;
pub mod deposits;
pub mod elements;
pub mod energy;
pub mod formula;
pub mod generate;
pub mod industry;
pub mod lp;
pub mod menu;
pub mod minerals;
pub mod picture;
pub mod rules;
pub mod solve;
pub mod thermo;
pub mod world;
pub mod ages;

// the era's hooks for the route's mends (docs/designs/matter-era.md at v0.6.0): the switches, the year's menu, the
// build and the carry, and every row's kind of process; the mends' own modules, each a stub until its
// owner fills it, every one asleep behind its switch
pub mod era;
pub mod kinds;
pub mod tasks;
pub mod hauling;
pub mod tending;
pub mod plant;
pub mod plant_bills;
pub mod carting;
pub mod reach;
pub mod drilling;
pub mod labour;
// the compile: matter writes today's goods, sectors and methods as a world the game plays (docs/worlds/matter.md at v0.6.0)
pub mod compile;
pub mod export;
pub mod hand_way;
pub mod catalogue;
pub mod soap;

use std::collections::HashMap;

use serde::Deserialize;

pub use capability::{Capability, Req};
pub use menu::{Form, Good, Kind, Menu, Row};
pub use world::World;

/// Everything nature gives a world: the tables read and the world's settings applied.
#[derive(Clone, Debug)]
pub struct Data {
    pub world: World,
    pub el: elements::Elements,
    pub cp: thermo::Compounds,
    pub mins: minerals::Minerals,
    pub deposits: Vec<deposits::DepositType>,
    pub ores: Vec<deposits::Ore>,
    /// standard electrode potential of each element that has one, volts
    pub e0: HashMap<usize, f64>,
}

#[derive(Deserialize, Default)]
struct Extras {
    #[serde(default)]
    element: Vec<ExtraElement>,
    #[serde(default)]
    compound: Vec<ExtraCompound>,
    #[serde(default)]
    mineral: Vec<ExtraMineral>,
    #[serde(default)]
    deposit: Vec<deposits::DepositType>,
}

#[derive(Deserialize)]
struct ExtraElement {
    sym: String,
    name: String,
    group: String,
    mass: f64,
    density: f64,
    melt_c: f64,
    boil_c: f64,
    #[serde(default)]
    h_fus: f64,
    #[serde(default)]
    h_vap: f64,
    #[serde(default)]
    s298: f64,
    crust_ppm: f64,
    #[serde(default)]
    young_gpa: Option<f64>,
    #[serde(default)]
    uts_mpa: Option<f64>,
    #[serde(default)]
    e0: Option<f64>,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize)]
struct ExtraCompound {
    name: String,
    formula: String,
    dhf: f64,
    s: f64,
    #[serde(default)]
    canon: String,
}

#[derive(Deserialize)]
struct ExtraMineral {
    name: String,
    formula: String,
    class: String,
    role: String,
    density: f64,
    mohs: f64,
    #[serde(default)]
    magnetic: u8,
}

impl Data {
    /// Earth.
    pub fn earth() -> Data {
        Data::load(World::default())
    }

    /// The tables read into a world, with its extra files laid on. Panics with `try_load`'s message
    /// if a world's file cannot be read.
    pub fn load(world: World) -> Data {
        Data::try_load(world).unwrap_or_else(|e| panic!("{e}"))
    }

    /// As `load`, but a world's extra file that cannot be read, is not TOML of the right shape, or
    /// gives a mineral a formula that does not parse is an error naming the file, not a panic. The
    /// crate's own tables are compiled in and held by the tests, so their faults still panic.
    pub fn try_load(world: World) -> Result<Data, String> {
        let mut el = elements::Elements::parse(include_str!("../data/elements.csv"));
        let mut extras: Vec<Extras> = Vec::new();
        for f in &world.extras {
            let text = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
            extras.push(toml::from_str(&text).map_err(|e| format!("{f}: {e}"))?);
        }
        for x in extras.iter() {
            for e in &x.element {
                el.push(elements::Element {
                    z: 0,
                    sym: e.sym.clone(),
                    name: e.name.clone(),
                    group: e.group.clone(),
                    mass: e.mass,
                    phase: 's',
                    density: e.density,
                    melt_c: Some(e.melt_c),
                    boil_c: Some(e.boil_c),
                    h_fus: e.h_fus,
                    h_vap: e.h_vap,
                    s298: e.s298,
                    crust_ppm: e.crust_ppm,
                    sea_mg_l: None,
                    air_ppmv: None,
                    resistivity: None,
                    conductivity: None,
                    ox: vec![],
                    young_gpa: e.young_gpa,
                    uts_mpa: e.uts_mpa,
                    vickers_mpa: None,
                    mohs: None,
                    src: "world".into(),
                    note: e.note.clone(),
                });
            }
        }
        let mut ctext = include_str!("../data/compounds.csv").to_string();
        for x in &extras {
            for c in &x.compound {
                ctext.push_str(&format!("\n{},{},s,{},{},{},world,", c.name, c.formula, c.dhf, c.s, c.canon));
            }
        }
        let cp = thermo::Compounds::parse(&ctext, &el);
        let mut mins = minerals::Minerals::parse(include_str!("../data/minerals.csv"), &el);
        for (x, f) in extras.iter().zip(&world.extras) {
            for m in &x.mineral {
                let atoms = formula::parse(&m.formula, &el).map_err(|e| format!("{f}: {e}"))?;
                mins.push(minerals::Mineral {
                    name: m.name.clone(),
                    formula: m.formula.clone(),
                    molar_kg: el.mass_kg(&atoms),
                    atoms,
                    class: m.class.clone(),
                    role: m.role.clone(),
                    density: m.density,
                    mohs: m.mohs,
                    magnetic: m.magnetic,
                    src: "world".into(),
                    note: String::new(),
                });
            }
        }
        let df: deposits::DepositFile = toml::from_str(include_str!("../data/deposits.toml")).expect("deposits.toml");
        let mut types = df.deposit;
        for x in &mut extras {
            types.append(&mut x.deposit);
        }
        let ores = deposits::ores(&types, &mins, &el, &world);
        let mut e0 = HashMap::new();
        let pt = csv::Table::parse(include_str!("../data/potentials.csv"));
        for r in &pt.rows {
            e0.insert(el.idx(pt.get(r, "sym")), pt.num(r, "e0").unwrap());
        }
        for x in &extras {
            for e in &x.element {
                if let Some(v) = e.e0 {
                    e0.insert(el.idx(&e.sym), v);
                }
            }
        }
        Ok(Data { world, el, cp, mins, deposits: types, ores, e0 })
    }

    pub fn thermo(&self) -> thermo::Thermo<'_> {
        thermo::Thermo { el: &self.el, cp: &self.cp }
    }
}

// Stage 2, principles: materials, templates, needs (docs/designs/matter-principles.md at v0.6.0)
pub mod principles;
pub mod materials;
pub mod living;
pub mod crops;
// what each crop asks of a year (goods.md, piece 5): read by the region's land
pub mod crop_climate;
pub mod machines;
pub mod templates;
pub mod cover;
pub mod carriage;
pub mod needs;
pub mod draught;
pub mod warmth;
pub mod farms;
pub mod coalprep;

// stage 2s: the crust from the planet (docs/designs/matter-crust.md): deposits laid from the game's
// planet, the played area's sites, haulage between them, and the programme of where works stand
pub mod crust;
pub mod sites_land;
pub mod sites_lp;
pub mod sites;
pub mod sites_solve;
pub mod haul;
pub mod tasks_rule;

// stage 3: inventions, the run from 1750 to 2050, other worlds and the edges
// (docs/designs/matter-inventions.md): rows written by hand on top of the menu, history's years, and the
// measures of where the menu explodes
pub mod inventions;
pub mod history;
pub mod worlds;
pub mod rulers;

// stage 4: computation, the bridge to the game's content and the design of the core
// (docs/designs/matter-core.md at v0.6.0): menus of every size and an iterative market to time
pub mod bench;
pub mod bench_market;
pub mod bench_core;
pub mod bench_cases;
