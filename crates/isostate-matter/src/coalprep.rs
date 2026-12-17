//! Coal's own preparation (docs/designs/matter-coal-prep.md at v0.6.0), filling the era's hook (docs/designs/matter-era.md at v0.6.0). Asleep
//! behind `p.era.coalprep`; written at build time by `era::build`, after warmth's hearths and farms' rows and before
//! plant's, so that it can reach the hearths and plant sees its rows. Every number is a line of `data/coalprep.toml`.
//!
//! **Coal as it comes from the pit.** Without the switch every coal is crushed to 10 mm and washed as a metal ore is
//! (`rules::crush_rows`, `rules::concentrate_rows`), at a stamp battery's and a buddle's crews under the hand pass. With
//! it, each coal ore of at least `min_coal_share` coal is no longer crushed or washed: those rows are made unreachable
//! (their heat set past any furnace, as warmth does with the walls' rows, so indices hold), and one row gives the
//! ore's coal, the mineral the furnaces, the boilers and the hearths burn, its stone and ash thrown out. The lean ores
//! keep the old path.
//!
//! **What a use asks more of it** is bought as a service beside the coal, a product with no atoms, one for each rank:
//! `prod:coal:screened:<rank>` (a kilogram screened and picked at the pit-head), which a home's coal hearth takes
//! with each kilogram it burns, and `prod:coal:washed:<rank>` (a kilogram cleaned for the coke oven), which the coke
//! rows take with each kilogram they coke. Each way of giving a service is a row taking the coal its refuse carries
//! away, its work and its crew's hours, keyed by its year. A furnace takes neither: the boiler burnt run-of-mine
//! coal or slack.
//!
//! The rows' class is `coal preparation`, whose kind is keyed: its ways are its hand and machine variants, chosen by
//! price, so the hand pass keeps their hours and the tasks rule leaves them alone.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::capability::Req;
use crate::principles::{key, Ctx};
use crate::Data;

/// One way of giving a service.
#[derive(Clone, Debug, Deserialize)]
pub struct Way {
    pub name: String,
    /// "screened" or "washed"
    pub service: String,
    /// a key of `capability::KEYS`, or empty for one known from 1750
    #[serde(default)]
    pub key: String,
    pub year: i32,
    pub crew_h_t: f64,
    pub work_mj_t: f64,
    /// the share of the coal treated that comes out clean
    pub recovery: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct File {
    pub min_coal_share: f64,
    pub plant_share: f64,
    pub ranks: Vec<String>,
    pub way: Vec<Way>,
}

/// The file, read once.
pub fn file() -> &'static File {
    static F: OnceLock<File> = OnceLock::new();
    F.get_or_init(|| toml::from_str(include_str!("../data/coalprep.toml")).expect("data/coalprep.toml"))
}

/// The row class of every row this module writes.
pub const CLASS: &str = "coal preparation";

/// A rank's short name for a product's key: the mineral's name before " (".
pub fn short(rank: &str) -> &str {
    rank.split(" (").next().unwrap_or(rank)
}

/// The coal of an ore, if it is a coal ore of one of the file's ranks with at least `min_coal_share` coal: (the
/// rank's index in the file, the mineral's index, its share of the ore).
pub fn coal_of(d: &Data, ore: usize) -> Option<(usize, usize, f64)> {
    let o = &d.ores[ore];
    if o.n_valuable != 1 || matches!(d.deposits[o.deposit].method.as_str(), "well" | "brine" | "sea") {
        return None;
    }
    let (m, f) = o.minerals[0];
    let rank = file().ranks.iter().position(|r| *r == d.mins.list[m].name)?;
    if f < file().min_coal_share {
        return None;
    }
    Some((rank, m, f))
}

/// The build part, from `era::build` under `p.era.coalprep`.
pub fn build(c: &mut Ctx) {
    let f = file();
    let d = c.d();
    let work = c.need("work");
    // the coal of each rank, and its two services
    let mut coal = Vec::new();
    for r in &f.ranks {
        let g = c.b.m.good(&format!("min:{r}"));
        let s = short(r);
        let scr = c.product(CLASS, format!("coal:screened:{s}"), format!("a kilogram of {s} screened and picked at the pit-head"), vec![]);
        let wsh = c.product(CLASS, format!("coal:washed:{s}"), format!("a kilogram of {s} cleaned for the coke oven"), vec![]);
        coal.push((g, scr, wsh));
    }
    // each rich enough coal ore: the old crushing and washing made unreachable, and the coal as it comes
    for i in 0..d.ores.len() {
        let Some((rank, _, share)) = coal_of(d, i) else { continue };
        let Some(og) = c.b.m.good(&format!("ore:{i}")) else { continue };
        let Some(mg) = coal[rank].0 else { continue };
        let crushed = c.b.m.good(&format!("crushed:{i}"));
        for row in c.b.m.rows.iter_mut() {
            let old = (row.class == "crush" && row.ins.iter().any(|x| x.0 == og))
                || (row.class == "concentrate" && crushed.is_some_and(|cg| row.ins.first().is_some_and(|x| x.0 == cg)));
            if old {
                row.req.t_c = f64::INFINITY;
            }
        }
        let name = format!("{} as it comes from the pit", c.b.m.goods[og].name);
        c.make(CLASS, name, vec![(og, 1.0 / share)], vec![(mg, 1.0)], (0.0, 0.0), vec![], Req::default(), None);
    }
    // the services, each way for each rank
    for (rank, &(g, scr, wsh)) in coal.iter().enumerate() {
        let Some(g) = g else { continue };
        for w in &f.way {
            let prod = if w.service == "washed" { wsh } else { scr };
            let keys: Vec<&'static str> = if w.key.is_empty() { vec![] } else { vec![key(&w.key)] };
            let ins = vec![(g, 1.0 / w.recovery - 1.0), (work, w.work_mj_t / 1000.0)];
            let hours = (w.crew_h_t / 1000.0, f.plant_share * w.crew_h_t / 1000.0);
            c.make(CLASS, format!("{}, {}", short(&f.ranks[rank]), w.name), ins, vec![(prod, 1.0)], hours, vec![], Req::new(0.0, &keys), None);
        }
    }
    // the uses: the coke rows take washed coal with their coal, a home's coal hearth screened coal with its own
    for row in c.b.m.rows.iter_mut() {
        let wants = match row.class {
            "coke" => 2,
            "fuel" if row.name.contains("coke") => 2,
            "hearth" => 1,
            _ => continue,
        };
        let mut add = Vec::new();
        for &(g, scr, wsh) in &coal {
            let Some(g) = g else { continue };
            let q = row.in_of(g);
            if q > 0.0 {
                add.push((if wants == 2 { wsh } else { scr }, q));
            }
        }
        row.ins.extend(add);
    }
}
