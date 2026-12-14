//! Carting from the pit or the face to the works or to water, pipelines, and carriage's journey back
//! (docs/designs/matter-carting.md; the hooks' contract is docs/designs/matter-era.md). Asleep behind
//! `p.era.carting` (the leads and the pipelines) and `p.era.back` (the journey back). The rows it writes (a
//! lead's carriage by each mode, a pipeline's) carry the class `carriage`, so they take carriage's own kind in
//! `data/kinds.toml` (keyed: each mode a variant, chosen by price).
//!
//! Every number is read from `data/carting.toml`, where each has its source or says why it is estimated.
//!
//! **The lead.** A mined good is carted from the pit to the works or to water, bought as tonne-km of a lead
//! product: `prod:lead:bulk` (coal, stone, clay, ironstone and peat, sold as mined, the carts and wagons
//! coming back empty), `prod:lead:ore` (a dressed ore's concentrate, its carriage coming back as general
//! traffic does) and `prod:lead:oil` (oil from the field). Each lead product has one row of class `carriage`
//! for each mode it may go by, taking a tonne-km of `prod:carriage:road` or `prod:carriage:rail` (and, for
//! oil, `prod:carriage:pipe`), so that price chooses the mode in each year: the horse and cart, the
//! wagonway, steam, the lorry and the pipe arrive through carriage's own rows, keyed by their years. One
//! product for each lead, rather than a variant of each mine row for each mode, keeps the mine rows as many
//! as they were (so every side table keyed by row holds) and keeps the dedup key's question small.
//!
//! Where the mass travels: a good history sold as mined takes the whole lead on its mine row, so its raw mass
//! goes, and any washing or crushing it gets is done where it arrives (its dressing rows take no lead); an ore
//! dressed at the mine takes the lead on its dressing rows (class `concentrate`), for the concentrate; the
//! ore's way from the face to its own dressing floor is inside the works, which is matter-haul's lead, not
//! this one. So nothing is carried twice. Gas takes the pipe alone, `prod:carriage:gas_pipe`, on its gas
//! plant's rows: matter writes no cart or wagon that carries gas at a well's pressure.
//!
//! The lead's input is a product, which carries no atoms, so a mine row stays nature's (`Menu::from_nature`)
//! and the atoms' books are untouched. The rows are changed in place, after they were added: their inputs no
//! longer match the key `add_row` filed them under. No row is added after this pass with a mine's or a
//! dressing floor's class (only stage 1's `generate` writes them, before `principles::extend`), so no later
//! row can be merged into a changed one by its old key; the test `carting::no_row_twice` checks the menu
//! holds no two rows alike. The scaling of `add_row` is not run again, and would not move: a lead of a few
//! kilometres is a few thousandths of a tonne-km a kilogram, far below the row's one kilogram.
//!
//! **Pipelines.** `prod:carriage:pipe` (oil) and `prod:carriage:gas_pipe` (gas): a line of the stand-in main
//! (`prod:pipe:water_main`, 0.3 m across, machines.rs) over what it carries in its life, its pumping work from
//! friction in the pipe (Darcy and Weisbach), and its staff. Known with the oil industry (`refinery`). A cost
//! that cannot be computed (a life or a throughput of nought) writes no row: no price, never a free good.
//!
//! **The journey back** is written where the vehicles are, in `carriage.rs`, which asks `back_k` here for
//! each mode's empty kilometres a loaded one; `build` does nothing for it. Here only the lead's rows take
//! more tonne-km where mineral traffic came back emptier than the mode's general traffic.
//!
//! The spatial programme never sees any of this: its menu is stage 1's (`generate::top_down`), written
//! without `principles::extend`, so it has no carriage goods and `era::build` never runs on it; its own haul
//! columns (`Haulage`) carry goods between sites. The two cannot overlap today.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::capability::Req;
use crate::menu::{Kind, Menu};
use crate::principles::{key, Ctx};
use crate::Data;

/// A group of deposits and its lead.
#[derive(Clone, Debug, Deserialize)]
pub struct Lead {
    pub name: String,
    pub deposits: Vec<String>,
    /// "mine", "dressing" or "none": which rows carry the lead
    pub at: String,
    /// "bulk", "ore", "oil" or "gas": the product it is bought as
    pub lead: String,
    pub km: f64,
    pub status: String,
}

/// A mode's empty running: the share of its kilometres run empty.
#[derive(Clone, Debug, Deserialize)]
pub struct Back {
    pub mode: String,
    #[serde(default)]
    pub mineral: bool,
    pub empty: f64,
    pub status: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Ballast {
    /// a ship's fuel in ballast, a share of its fuel laden
    pub fuel_share: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Oil {
    pub velocity_m_s: f64,
    pub density_kg_m3: f64,
    pub viscosity_pa_s: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Gas {
    pub velocity_m_s: f64,
    pub pressure_pa: f64,
    pub viscosity_pa_s: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Pipe {
    pub diameter_m: f64,
    pub life_years: f64,
    pub hours_a_year: f64,
    pub staff_h_km_year: f64,
    pub pump_efficiency: f64,
    pub oil: Oil,
    pub gas: Gas,
}

/// `data/carting.toml`, the parts the code reads (the sources and the spread are for the reader).
#[derive(Clone, Debug, Deserialize)]
pub struct Table {
    pub lead: Vec<Lead>,
    pub back: Vec<Back>,
    pub ballast: Ballast,
    pub pipe: Pipe,
}

/// The table, read once.
pub fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| toml::from_str(include_str!("../data/carting.toml")).expect("data/carting.toml"))
}

/// The lead of a deposit, by its name: the first group that names it, or the group named "*".
pub fn lead_of(deposit: &str) -> Option<&'static Lead> {
    let t = table();
    t.lead.iter().find(|l| l.deposits.iter().any(|d| d == deposit)).or_else(|| t.lead.iter().find(|l| l.deposits.iter().any(|d| d == "*")))
}

/// Empty kilometres run for each loaded one, by mode, for general or mineral traffic: empty / (1 - empty).
/// Nought for a mode the table does not name (air).
pub fn empty_k(mode: &str, mineral: bool) -> f64 {
    let t = table();
    let e = t.back.iter().find(|b| b.mode == mode && b.mineral == mineral).or_else(|| t.back.iter().find(|b| b.mode == mode && !b.mineral)).map(|b| b.empty);
    match e {
        Some(e) if e > 0.0 && e < 1.0 => e / (1.0 - e),
        _ => 0.0,
    }
}

/// The journey back as carriage.rs reads it: a mode's empty kilometres a loaded one under `p.era.back`, and
/// nought with the switch off, so that every row of carriage is written as it was.
pub fn back_k(c: &Ctx, mode: &str) -> f64 {
    if c.s().era.back { empty_k(mode, false) } else { 0.0 }
}

/// Darcy's friction factor in a smooth pipe at a Reynolds number: 64 / Re in laminar flow, Blasius's
/// 0.316 Re^-0.25 to Re of 100,000, and Haaland's smooth-pipe form above it.
pub fn friction(re: f64) -> f64 {
    if re < 2300.0 {
        64.0 / re
    } else if re < 1e5 {
        0.316 * re.powf(-0.25)
    } else {
        (1.0 / (-1.8 * (6.9 / re).log10())).powi(2)
    }
}

/// A pipeline's numbers for a fluid: (MJ of work a tonne-km, tonnes a year through the line).
pub fn pipe_line(rho: f64, mu: f64, v: f64) -> (f64, f64) {
    let p = &table().pipe;
    let d = p.diameter_m;
    let re = rho * v * d / mu;
    let f = friction(re);
    // J a kg a km: f (L / D) v^2 / 2 with L = 1,000 m; a tonne is 1,000 kg; over the pump's efficiency
    let mj_tkm = f * (1000.0 / d) * v * v / 2.0 * 1000.0 / 1e6 / p.pump_efficiency;
    let area = std::f64::consts::PI * d * d / 4.0;
    let t_year = rho * v * area * 3600.0 * p.hours_a_year / 1000.0;
    (mj_tkm, t_year)
}

/// Methane's density at the gas line's pressure and 15 C, kg/m3, from the ideal gas and the atoms' masses.
pub fn gas_density(d: &Data) -> f64 {
    let m = |s: &str| d.el.by_sym.get(s).map(|&e| d.el.list[e].mass).unwrap_or(f64::NAN);
    let molar = (m("C") + 4.0 * m("H")) / 1000.0;
    table().pipe.gas.pressure_pa * molar / (8.314_462 * 288.15)
}

/// The deposit a mine or dressing row works, by its main good (a mine) or its first input (a dressing row).
fn deposit_of(m: &Menu, d: &Data, r: usize) -> Option<usize> {
    let row = &m.rows[r];
    let g = match row.class {
        "mine" => row.main,
        "concentrate" => row.ins.first()?.0,
        _ => return None,
    };
    match m.goods[g].kind {
        Kind::Ore(i) | Kind::Crushed(i) => d.ores.get(i).map(|o| o.deposit),
        _ => None,
    }
}

/// The rows carting gives a lead, with the lead's group, its tonne-km a unit of the row's activity, and the
/// product it is bought as. What `build` does, read again from a menu (for the example and the tests).
pub fn carted(m: &Menu, d: &Data) -> Vec<(usize, &'static Lead, f64, usize)> {
    let goods: Vec<Option<usize>> = ["prod:lead:bulk", "prod:lead:ore", "prod:lead:oil", "prod:carriage:gas_pipe"].iter().map(|k| m.good(k)).collect();
    let mut out = Vec::new();
    for r in 0..m.rows.len() {
        let Some(dep) = deposit_of(m, d, r) else { continue };
        let Some(l) = lead_of(&d.deposits[dep].name) else { continue };
        for g in goods.iter().flatten() {
            let q = m.rows[r].in_of(*g);
            if q > 0.0 {
                out.push((r, l, q, *g));
            }
        }
    }
    out
}

/// The build part, from `era::build` under `p.era.carting` or `p.era.back`. Under carting: the pipelines,
/// the lead products and their rows, and each mine or dressing row's lead. The journey back is not here but in
/// `carriage.rs` (`back_k`), beside each vehicle's numbers; with back alone this does nothing.
pub fn build(c: &mut Ctx) {
    if !c.s().era.carting {
        return;
    }
    let back = c.s().era.back;
    let t = table();
    let road = c.good("prod:carriage:road");
    let rail = c.good("prod:carriage:rail");
    let work = c.need("work");
    let main = c.good("prod:pipe:water_main");
    let refinery = Req { keys: vec![key("refinery")], ..Req::default() };

    // pipelines: a line of the stand-in main, its pumping work and its staff, for oil and for gas
    let pipe = c.product("carriage", "carriage:pipe".into(), "a tonne of oil carried a kilometre by pipe".into(), vec![]);
    let gas_pipe = c.product("carriage", "carriage:gas_pipe".into(), "a tonne of gas carried a kilometre by pipe".into(), vec![]);
    let gas_rho = gas_density(c.d());
    let lines = [(pipe, t.pipe.oil.density_kg_m3, t.pipe.oil.viscosity_pa_s, t.pipe.oil.velocity_m_s, "oil"),
        (gas_pipe, gas_rho, t.pipe.gas.viscosity_pa_s, t.pipe.gas.velocity_m_s, "gas")];
    if let Some(main) = main {
        for (prod, rho, mu, v, what) in lines {
            let (mj, t_year) = pipe_line(rho, mu, v);
            let metres = 1000.0 / (t_year * t.pipe.life_years);
            let staff = t.pipe.staff_h_km_year / t_year;
            // Ctx::row writes no row where a number is not finite: no price, never a free good
            c.row("carriage", prod, vec![(main, metres), (work, mj)], 0.0, (staff, 0.3 * staff), vec![], refinery.clone(), None, Some(main),
                format!("{what} by a pipe 0.3 m across at {v} m/s"));
        }
    }

    // the lead products, one row for each mode; a mineral lead takes the extra empty running of its mode's
    // mineral traffic (back on) as more tonne-km of the same carriage
    let extra = |mode: &str, mineral: bool| if back && mineral { (empty_k(mode, true) - empty_k(mode, false)).max(0.0) } else { 0.0 };
    let mut leads = Vec::new();
    for (k, name, mineral, by_pipe) in [("bulk", "a tonne of mined goods sold as mined, carted a kilometre from the pit", true, false),
        ("ore", "a tonne of dressed ore carted a kilometre from the dressing floor", false, false),
        ("oil", "a tonne of oil carried a kilometre from the field", true, true)] {
        let prod = c.product("carriage", format!("lead:{k}"), name.into(), vec![]);
        for (mode, g) in [("road", road), ("rail", rail)] {
            let Some(g) = g else { continue };
            c.row("carriage", prod, vec![(g, 1.0 + extra(mode, mineral))], 0.0, (0.0, 0.0), vec![], Req::default(), None, Some(g), format!("{k} lead by {mode}"));
        }
        if by_pipe {
            c.row("carriage", prod, vec![(pipe, 1.0)], 0.0, (0.0, 0.0), vec![], Req::default(), None, Some(pipe), format!("{k} lead by pipe"));
        }
        leads.push((k, prod));
    }
    let lead_good = |k: &str| if k == "gas" { Some(gas_pipe) } else { leads.iter().find(|x| x.0 == k).map(|x| x.1) };

    // each mine or dressing row its lead, in place
    let d = c.d();
    let n = c.b.m.rows.len();
    for r in 0..n {
        let Some(dep) = deposit_of(&c.b.m, d, r) else { continue };
        let Some(l) = lead_of(&d.deposits[dep].name) else { continue };
        let class = c.b.m.rows[r].class;
        let here = matches!((class, l.at.as_str()), ("mine", "mine") | ("concentrate", "dressing"));
        if !here || l.km <= 0.0 {
            continue;
        }
        // a well's fluids go by what they are, whatever their deposit's group: gas by pipe alone, oil as oil
        let name = &c.b.m.rows[r].name;
        let kind = if class == "concentrate" && name.starts_with("gas plant") {
            "gas"
        } else if class == "concentrate" && name.starts_with("separate oil") {
            "oil"
        } else {
            l.lead.as_str()
        };
        let Some(g) = lead_good(kind) else { continue };
        let row = &c.b.m.rows[r];
        let goods = &c.b.m.goods;
        let mass: f64 = row.outs.iter().filter(|x| !goods[x.0].is_energy()).map(|x| x.1).sum();
        let tkm = l.km / 1000.0 * mass;
        if tkm.is_finite() && tkm > 0.0 {
            c.b.m.rows[r].ins.push((g, tkm));
        }
    }
}
