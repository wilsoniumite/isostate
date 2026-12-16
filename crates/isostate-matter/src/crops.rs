//! Crop operations and yields, measured on the field. Read the requirements
//! from the rows themselves. The years in a comparison belong to its caller.
//! The conversion to the game's mixed food is separate, in [staple].

use crate::inventions::Top;
use crate::{Capability, Menu, Row};
use serde::{Deserialize, Serialize};

pub mod service;
pub mod staple;
pub mod trial;

pub const NAMES: &str = include_str!("../data/crops.toml");
pub const WHEAT: &str = "nat:grain";
pub const LAND: &str = "nat:land";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Names {
    operation: Vec<Operation>,
    yield_gate: Vec<Gate>,
    pub staple: staple::Aliases,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Operation {
    key: String,
    drive: String,
    knowledge: Option<String>,
    machine: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Gate {
    above_kg_ha: f64,
    knowledge: String,
}

/// A way of working at a particular yield, per hectare-year of crop. The
/// operation key and gross yield identify the row without its name or index.
#[derive(Clone, Debug, Serialize)]
pub struct Method {
    pub key: String,
    pub operation_keys: Vec<String>,
    pub yield_keys: Vec<String>,
    pub machine: Option<String>,
    pub gross_kg_ha: f64,
    pub seed_kg_ha: f64,
    pub net_kg_ha: f64,
    pub labour_h_ha: f64,
    /// The plant charge stated in hours in living.rs, for comparison only.
    pub plant_h_ha: f64,
    pub draught_mj_ha: f64,
    #[serde(skip_serializing_if = "zero")]
    pub engine_mj_ha: f64,
    pub n_kg_ha: f64,
    pub p_kg_ha: f64,
    pub k_kg_ha: f64,
    #[serde(skip)]
    pub row: String,
}

fn zero(x: &f64) -> bool {
    *x == 0.0
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9
}

impl Method {
    /// Whether the know-how suffices. Inputs, including a machine, must
    /// still be supplied. The reader rejects other kinds of requirement.
    pub fn known(&self, cap: &Capability) -> bool {
        self.operation_keys.iter().chain(&self.yield_keys).all(|key| cap.has(key))
    }
}

impl Names {
    /// Read all the wheat rows, including those outside the first pair.
    pub fn wheat(&self, menu: &Menu, top: &Top) -> Result<Vec<Method>, String> {
        let grain = menu.good(WHEAT).ok_or("no wheat")?;
        let mut methods: Vec<Method> = Vec::new();
        for row in menu.rows.iter().filter(|r| r.class == "crop" && r.main == grain) {
            let item = self.read(menu, top, row).map_err(|why| format!("{}: {why}", row.name))?;
            if methods.iter().any(|m| m.key == item.key && same(m.gross_kg_ha, item.gross_kg_ha)) {
                return Err(format!("{}: repeated operation at this yield", row.name));
            }
            methods.push(item);
        }
        if methods.is_empty() {
            return Err("no wheat rows".into());
        }
        methods.sort_by(|a, b| a.gross_kg_ha.total_cmp(&b.gross_kg_ha).then(a.key.cmp(&b.key)));
        Ok(methods)
    }

    fn read(&self, menu: &Menu, top: &Top, r: &Row) -> Result<Method, String> {
        if r.outs.len() != 1 || !r.sites.is_empty() || r.req.t_c != 0.0 || r.req.engine != 0.0 || r.req.depth_m != 0.0
            || r.req.dug != crate::capability::Dug::Surface
        {
            return Err("expected one crop, its land as an input and knowledge as its only requirement".into());
        }
        let good = |key| menu.good(key).ok_or_else(|| format!("no good {key}"));
        let land = good(LAND)?;
        let n = good("nat:N")?;
        let p = good("nat:P")?;
        let k = good("nat:K")?;
        let draught = good("draught")?;
        let engine = good("prod:work:ic")?;
        let allowed = [r.main, land, n, p, k, draught, engine, good("water")?, good("nat:co2")?];
        for &(g, q) in &r.ins {
            if !allowed.contains(&g) || !q.is_finite() || q < 0.0 {
                return Err(format!("unrecognised input or invalid quantity for good {g}"));
            }
        }
        // Menu::add_row scales a row by the greater of its input and output
        // masses. Its input of land restores the hectare.
        let ha = r.in_of(land);
        let gross = r.out_of(r.main) / ha;
        let take = |g| (r.in_of(g) + 0.0) / ha; // an absent input sums to negative zero
        let net = gross - take(r.main);
        if ![ha, gross, net, take(r.main), r.labour / ha].iter().all(|x| x.is_finite() && *x > 0.0)
            || !(r.plant / ha).is_finite() || r.plant < 0.0 || !allowed.iter().all(|&g| take(g).is_finite())
        {
            return Err("invalid area, yield after seed, hours or inputs".into());
        }
        let gates: Vec<String> = self.yield_gate.iter()
            .filter(|g| gross > g.above_kg_ha && !same(gross, g.above_kg_ha))
            .map(|g| g.knowledge.clone()).collect();
        let mut matches = self.operation.iter().filter(|o| {
            let mut expected = o.knowledge.iter().chain(&gates);
            expected.clone().count() == r.req.keys.len() && expected.all(|key| r.req.keys.contains(&key.as_str()))
        });
        let op = matches.next().ok_or("unexpected operation or yield requirements")?;
        if matches.next().is_some() || op.key.is_empty() {
            return Err("ambiguous or unnamed operation".into());
        }
        let drive = good(&op.drive)?;
        if ![draught, engine].contains(&drive) || take(drive) <= 0.0 || (take(draught) > 0.0 && take(engine) > 0.0) {
            return Err("missing or conflicting source of work".into());
        }
        if let Some(machine) = &op.machine {
            let inv = machine.strip_prefix("inv:").and_then(|k| top.invention(k)).ok_or_else(|| format!("unknown machine {machine}"))?;
            let maker = inv.row.and_then(|i| menu.rows.get(i)).ok_or_else(|| format!("no method makes {machine}"))?;
            if !maker.req.keys.contains(&machine.as_str()) || op.knowledge.as_ref().is_none_or(|key| !maker.req.keys.contains(&key.as_str())) {
                return Err(format!("the requirements to make {machine} disagree with the operation"));
            }
        }
        Ok(Method {
            key: op.key.clone(), operation_keys: op.knowledge.iter().cloned().collect(), yield_keys: gates, machine: op.machine.clone(),
            gross_kg_ha: gross, seed_kg_ha: take(r.main), net_kg_ha: net, labour_h_ha: r.labour / ha, plant_h_ha: r.plant / ha,
            draught_mj_ha: take(draught), engine_mj_ha: take(engine), n_kg_ha: take(n), p_kg_ha: take(p), k_kg_ha: take(k),
            row: r.name.clone(),
        })
    }
}
