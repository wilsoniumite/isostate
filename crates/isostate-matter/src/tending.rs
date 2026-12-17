//! Tending, clerking and judging read from the process (docs/designs/matter-labour.md, "Each row's hours by class"): for each row, the
//! hours a person would spend about 1750, or in its process's first years, minding the plant kept running and
//! the charge held (tend), weighing, entering and paying for the lots in and out (clerk), and assaying the
//! inputs and drawing what a template builds (judge). It fills those three classes of `tasks::split`. Asleep
//! behind `p.era.hand`: nothing reads it until the hand pass does.
//!
//! The rates are in `data/kinds.toml`, each on its own line with its source or its reason: the head table
//! `[hand]` (the lots, an hour of clerking a lot, an assay, the fee for drawing, the stoker's hours a tonne)
//! and each kind's own fields beside the hooks' (its crew, charge and hold, and what it reads), read here by
//! a reader of this module's own (`kinds.rs` passes over them).
//!
//! Each hour is counted once. A fire is tended in the firing row that burns the fuel and an engine in the
//! engine row that makes the work; a row that takes heat or work as a good tends its own vessel and charge,
//! never the fire or the engine behind it. The effort of lifting, pumping, crushing, grinding and rolling
//! stays in the row's work input: tend counts the minding, never the effort.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::Deserialize;

use crate::era::EraCtx;
use crate::menu::{Kind, Menu, Row};
use crate::Data;

/// A row's hours in three of the five classes, for one unit of its main good (as `hauling::haul_hours`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tend {
    pub tend: f64,
    pub clerk: f64,
    pub judge: f64,
}

/// The rates that are not a kind's: `data/kinds.toml`'s head table `[hand]`.
#[derive(Clone, Debug, Deserialize)]
pub struct Rates {
    /// a lot by road, a cartload (carriage.rs's own carts), kg
    pub road_lot_kg: f64,
    /// a lot of ore, coal, stone and other minerals by waggon, kg
    pub waggon_lot_kg: f64,
    /// hours to weigh, enter and pay for a lot
    pub clerk_h_lot: f64,
    /// hours to assay a lot of ore
    pub assay_h: f64,
    /// the fee for drawing and superintending a work, a share of its cost
    pub fee_share: f64,
    /// the stoker's hours a tonne of fuel fired by hand
    pub stoker_h_t: f64,
}

/// A kind's own fields for the hand hours, beside the hooks' (`kinds::ProcessKind`).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct KindHand {
    pub name: String,
    /// "read" or "written"; None: a schedule kind reads, a keyed kind is written
    #[serde(default)]
    pub total: Option<String>,
    /// the classes read from each row
    #[serde(default)]
    pub reads: Vec<String>,
    #[serde(default)]
    pub tend_crew: Option<f64>,
    #[serde(default)]
    pub tend_charge_kg: Option<f64>,
    #[serde(default)]
    pub tend_hold_h: Option<f64>,
    /// "main": the charge is of the row's main good; otherwise of the row's larger side
    #[serde(default)]
    pub tend_of: Option<String>,
    #[serde(default)]
    pub tend_fuel: bool,
    #[serde(default)]
    pub tend_site: bool,
    #[serde(default)]
    pub drawn: bool,
}

impl KindHand {
    pub fn reads(&self, class: &str) -> bool {
        self.reads.iter().any(|c| c == class)
    }
}

#[derive(Deserialize)]
struct File {
    hand: Rates,
    #[serde(default)]
    kind: Vec<KindHand>,
}

fn file() -> &'static File {
    static F: OnceLock<File> = OnceLock::new();
    F.get_or_init(|| toml::from_str(include_str!("../data/kinds.toml")).expect("kinds.toml's hand rates"))
}

/// The rates of the file's head.
pub fn rates() -> &'static Rates {
    &file().hand
}

/// Each kind's hand fields, in `kinds::all()`'s order (the same file, the same entries).
pub fn kinds() -> &'static [KindHand] {
    &file().kind
}

/// The lot a good comes in: a waggon for ore, crushed ore and minerals (coal, stone, wood), a cartload
/// otherwise. None for what is not weighed and paid for by the lot: energy, air and water, products, which
/// hold no atoms (a metre of bridge is no lot), and the fluids drawn from wells, brines and the sea, which
/// run by pipe and channel.
pub fn lot_kg(m: &Menu, d: &Data, g: usize, r: &Rates) -> Option<f64> {
    let good = &m.goods[g];
    if good.atoms.is_empty() || good.is_free() || good.is_energy() || fluid(m, d, g) {
        return None;
    }
    match good.kind {
        Kind::Ore(_) | Kind::Crushed(_) | Kind::Mineral(_) => Some(r.waggon_lot_kg),
        _ => Some(r.road_lot_kg),
    }
}

/// Is a good a fluid drawn up a bore or from the sea (an ore of a well, a brine or the sea)?
pub fn fluid(m: &Menu, d: &Data, g: usize) -> bool {
    match m.goods[g].kind {
        Kind::Ore(i) | Kind::Crushed(i) => d.ores.get(i).is_some_and(|o| matches!(d.deposits[o.deposit].method.as_str(), "well" | "brine" | "sea")),
        _ => false,
    }
}

/// Does a good's grade vary from lot to lot, so that each lot is assayed? Ore and crushed ore: every
/// deposit comes in three grades (deposits.rs's `GRADES`: rich at twice the typical, lean at 0.4 of it), so
/// a lot's metal may differ fivefold. A good of fixed composition needs no assay.
pub fn varies(m: &Menu, g: usize) -> bool {
    matches!(m.goods[g].kind, Kind::Ore(_) | Kind::Crushed(_))
}

/// The charge a row puts through its vessel, kg a unit of activity: the mass of its larger side, leaving out
/// energy and the air and water drawn free (blown or run through a vessel, never charged into it). About one
/// for most rows, which are scaled to one kilogram of their larger side at `Menu::add_row`.
pub fn larger_side(m: &Menu, row: &Row) -> f64 {
    let mass = |l: &[(usize, f64)]| l.iter().filter(|x| !m.goods[x.0].is_energy() && !m.goods[x.0].is_free()).map(|x| x.1).sum::<f64>();
    mass(&row.ins).max(mass(&row.outs))
}

/// A row's three classes for one unit of its activity, each split into the part resting on a sourced rate
/// and the part resting on an estimate (see `data/kinds.toml`). Tend read from a row's written hours
/// (`tend_site`) is neither, and is counted as written.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    pub tend: f64,
    /// the part of `tend` resting on an estimated rate
    pub tend_est: f64,
    pub clerk: f64,
    /// all of clerk rests on the estimated hours a lot
    pub judge: f64,
    /// the part of `judge` resting on an estimated rate (the assay)
    pub judge_est: f64,
    /// a drawn work with no price the decade before, nor a cost: its fee could not be read
    pub no_price: bool,
}

/// Each row's tend, clerk and judge for one unit of its activity (`Row.labour`'s unit), given every row's
/// kind (`kinds::of_menu`). A row with no kind reads nothing.
pub fn per_activity(cx: &EraCtx, m: &Menu, of: &[Option<usize>]) -> Vec<Reading> {
    let rt = rates();
    let ks = kinds();
    // the products with measures to draw to: a product of the templates with parameters (span, storeys)
    let measured: HashSet<usize> = cx.pr.products.iter().filter(|p| !p.params.is_empty()).map(|p| p.good).collect();
    let mut out = vec![Reading::default(); m.rows.len()];
    for (r, row) in m.rows.iter().enumerate() {
        let Some(k) = of.get(r).copied().flatten() else { continue };
        let Some(kh) = ks.get(k) else { continue };
        let o = &mut out[r];
        if kh.reads("tend") {
            if kh.tend_fuel {
                // the stoker: the fuel is the burning row's first input, a material (an electric fire and heat let
                // down from a hotter band have none)
                if let Some(&(g, q)) = row.ins.first() {
                    if lot_kg(m, cx.d, g, rt).is_some() {
                        o.tend = rt.stoker_h_t * q / 1000.0;
                    }
                }
            } else if kh.tend_site {
                if !row.sites.is_empty() {
                    o.tend = row.labour;
                }
            } else if let (Some(crew), Some(charge), Some(hold)) = (kh.tend_crew, kh.tend_charge_kg, kh.tend_hold_h) {
                let base = if kh.tend_of.as_deref() == Some("main") { row.out_of(row.main) } else { larger_side(m, row) };
                if charge > 0.0 {
                    o.tend = crew * hold / charge * base;
                    o.tend_est = o.tend;
                }
            }
        }
        if kh.reads("clerk") {
            let mut lots = 0.0;
            for &(g, q) in row.ins.iter().chain(&row.outs) {
                if let Some(lot) = lot_kg(m, cx.d, g, rt) {
                    lots += q / lot;
                }
            }
            o.clerk = rt.clerk_h_lot * lots;
        }
        if kh.reads("judge") {
            let mut assay = 0.0;
            for &(g, q) in &row.ins {
                if varies(m, g) {
                    if let Some(lot) = lot_kg(m, cx.d, g, rt) {
                        assay += rt.assay_h * q / lot;
                    }
                }
            }
            let mut fee = 0.0;
            if kh.drawn && measured.contains(&row.main) {
                let q = row.out_of(row.main);
                let price = work_price(cx, m, row);
                match price {
                    Some(p) => fee = rt.fee_share * p * q,
                    None => o.no_price = true,
                }
            }
            o.judge = assay + fee;
            o.judge_est = assay;
        }
    }
    out
}

/// What a unit of a row's work cost the decade before, in hours (matter's numeraire): the price of its main
/// good the decade before (`cx.before.p`; at a step, the step's own first pricing with every switch off),
/// never this year's, so that the fee hangs on no price the year is solving for. Where the good had no price
/// then (nothing known could make it), the row's own cost at the decade before's prices and rents. None if
/// neither is a number.
pub fn work_price(cx: &EraCtx, m: &Menu, row: &Row) -> Option<f64> {
    let p = cx.before.p.get(row.main).copied().unwrap_or(f64::INFINITY);
    if p.is_finite() && p >= 0.0 {
        return Some(p);
    }
    if cx.before.p.len() < m.goods.len() {
        return None;
    }
    let c = crate::principles::unit_cost(m, row, &cx.before.p, &cx.before.rent);
    if c.is_finite() && c >= 0.0 { Some(c) } else { None }
}

/// Each row's tend, clerk and judge hours for one unit of its main good, a side table beside `m.rows`. A
/// charge that needs a price (the fee for drawing a work) reads the decade before's prices, `cx.before.p`.
pub fn read(cx: &EraCtx, m: &Menu) -> Vec<Tend> {
    let of = crate::kinds::of_menu(m, cx.d, cx.pr);
    per_activity(cx, m, &of).iter().zip(&m.rows).map(|(a, row)| {
        let q = row.out_of(row.main);
        if q > 0.0 { Tend { tend: a.tend / q, clerk: a.clerk / q, judge: a.judge / q } } else { Tend::default() }
    }).collect()
}

/// What is wrong with the file's hand fields, a line each (empty when all is well): every kind has its hand
/// fields under the same name, a presence share in 0..1, a fallback over the four open classes summing to
/// one, reads that name a class, and a kind that reads its total a fallback that leaves room for what it reads.
pub fn check() -> Vec<String> {
    let mut bad = Vec::new();
    let ks = crate::kinds::all();
    let hs = kinds();
    if ks.len() != hs.len() {
        bad.push(format!("{} kinds but {} hand entries", ks.len(), hs.len()));
    }
    let open = ["haul", "tend", "clerk", "judge"];
    let mut names: HashMap<&str, usize> = HashMap::new();
    for (k, h) in ks.iter().zip(hs) {
        *names.entry(k.name.as_str()).or_insert(0) += 1;
        if k.name != h.name {
            bad.push(format!("kind {} has the hand entry of {}", k.name, h.name));
        }
        match k.presence {
            Some(s) if (0.0..=1.0).contains(&s) => {}
            Some(s) => bad.push(format!("{}: presence {s} is not a share", k.name)),
            None => bad.push(format!("{}: no presence share", k.name)),
        }
        let sum: f64 = k.fallback.values().sum();
        if (sum - 1.0).abs() > 1e-9 || k.fallback.values().any(|v| !(*v >= 0.0)) {
            bad.push(format!("{}: its fallback sums to {sum}", k.name));
        }
        for c in k.fallback.keys().chain(h.reads.iter()) {
            if !open.contains(&c.as_str()) {
                bad.push(format!("{}: {c} is no open class", k.name));
            }
        }
        if let Some(t) = &h.total {
            if t != "read" && t != "written" {
                bad.push(format!("{}: total {t}", k.name));
            }
        }
        if crate::tasks::reads_total(k, h) {
            let unread: f64 = open.iter().filter(|c| !h.reads(c)).map(|c| k.fallback.get(*c).copied().unwrap_or(0.0)).sum();
            if unread >= 1.0 - 1e-9 || k.presence.unwrap_or(0.0) >= 1.0 {
                bad.push(format!("{}: it reads its total, and its fallback leaves nothing to what it reads", k.name));
            }
        }
        let tends = [h.tend_crew.is_some(), h.tend_charge_kg.is_some(), h.tend_hold_h.is_some()];
        if tends.iter().any(|x| *x) && !tends.iter().all(|x| *x) {
            bad.push(format!("{}: a crew, a charge and a hold come together", k.name));
        }
    }
    for (n, c) in names {
        if c > 1 {
            bad.push(format!("{n} named {c} times"));
        }
    }
    bad
}
