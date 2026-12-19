//! The plans' own returns, measured: what a new works, a sister works and a
//! works' growth reckon they will earn in a year, and the machines' sums, at
//! the prices each read. The report listens (`listen`); a run that does not
//! is the same run, and one that does moves nothing either: a note is only
//! written down.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::State;

/// Which plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A new works' best site, where it was proposed (`firms::entry`).
    New,
    /// A sister works' best site, where a works at full size grows next door.
    Sister,
    /// A works' growth where it stands, at its review: its return a year on
    /// its plant, as it reads it.
    Growth,
    /// The land's machines (`machines::uses`): what one adds to the output a
    /// month over what it costs a month, less one.
    LandMachine,
    /// A machine for a task (`tasks::end_month`): its cost a unit at the
    /// prices it read over its cost at the reckoned prices, less one.
    TaskMachine,
}

impl Kind {
    pub const ALL: [Kind; 5] = [Kind::New, Kind::Sister, Kind::Growth, Kind::LandMachine, Kind::TaskMachine];

    pub fn name(self) -> &'static str {
        match self {
            Kind::New => "new works",
            Kind::Sister => "sister works",
            Kind::Growth => "growth",
            Kind::LandMachine => "land machine, gain over cost",
            Kind::TaskMachine => "task machine, cost read over reckoned",
        }
    }
}

/// One plan weighed.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub year: i64,
    pub kind: Kind,
    pub town: usize,
    /// The method (a works' plan), the sector (a land machine) or the use (a task machine).
    pub what: usize,
    pub roi: f64,
    /// A run's outputs at the prices the plan read, and at the town's reckoned prices.
    pub sells: f64,
    pub sells_reckoned: f64,
    /// A unit of capacity's plant at the prices the plan read, and at the reckoned.
    pub plant: f64,
    pub plant_reckoned: f64,
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static NOTES: RefCell<Vec<Note>> = const { RefCell::new(Vec::new()) };
}

/// Write down the plans weighed on this thread from now (or stop).
pub fn listen(on: bool) {
    ON.set(on);
    NOTES.with_borrow_mut(|v| v.clear());
}

pub fn listening() -> bool {
    ON.get()
}

/// The notes written down since the last take.
pub fn take() -> Vec<Note> {
    NOTES.with_borrow_mut(std::mem::take)
}

fn reckoned(st: &State, G: usize, t: usize, g: usize) -> f64 {
    crate::reckoning::last(st).and_then(|y| y.at(G, t, g)).unwrap_or(f64::NAN)
}

/// A works' plan of method `m` in town `town`, which returns `roi` a year at `price`.
#[allow(clippy::too_many_arguments)]
pub fn note(st: &State, C: &Content, kind: Kind, year: i64, town: usize, m: usize, roi: f64, price: &Mat) {
    if !ON.get() {
        return;
    }
    let G = C.G;
    let outs = &C.method_outputs[m];
    let plant_at = |p: &dyn Fn(usize) -> f64| C.sum_goods(|g| if C.m_cap[(m, g)] != 0.0 { C.m_cap[(m, g)] * p(g) } else { 0.0 });
    let n = Note {
        year,
        kind,
        town,
        what: m,
        roi,
        sells: crate::content::revenue(outs, |g| price[(town, g)]),
        sells_reckoned: crate::content::revenue(outs, |g| reckoned(st, G, town, g)),
        plant: plant_at(&|g| price[(town, g)]),
        plant_reckoned: plant_at(&|g| reckoned(st, G, town, g)),
    };
    NOTES.with_borrow_mut(|v| v.push(n));
}

/// The year's machines, read at its end: every land machine's gain over its
/// cost at the prices the land's machines read (`machines_price`), and every
/// task machine's cost a unit at the month's prices over its cost at the
/// reckoned.
pub fn note_machines(st: &State, C: &Content, P: &Params, year: i64, machines_price: &Mat) {
    if !ON.get() {
        return;
    }
    let G = C.G;
    let mut out = Vec::new();
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        for s in 0..C.NS {
            for u in crate::machines::uses(st, C, P, s, t, machines_price) {
                if u.priced && u.cost > 0.0 && u.gain.is_finite() {
                    let p = |g: usize| machines_price[(t, g)];
                    let r = |g: usize| reckoned(st, G, t, g);
                    let sells = crate::content::revenue(&C.sector_outputs[s], p);
                    let sells_reckoned = crate::content::revenue(&C.sector_outputs[s], r);
                    let bill = |f: &dyn Fn(usize) -> f64| C.improvements[u.line].buys.iter().map(|&(g, x)| x.of(P) * f(g)).sum::<f64>();
                    out.push(Note { year, kind: Kind::LandMachine, town: t, what: s, roi: u.gain / u.cost - 1.0, sells, sells_reckoned, plant: bill(&p), plant_reckoned: bill(&r) });
                }
            }
        }
        let tb = &C.tasks;
        for (u, us) in tb.uses.iter().enumerate() {
            let found = st.tasks.found.get(u).is_some_and(|&y| y >= 0);
            let w = st.wage.get(t).copied().unwrap_or(0.0);
            if !found || !(w > 0.0) {
                continue;
            }
            let cost = |f: &dyn Fn(usize) -> f64| {
                let plant: f64 = us.plant.iter().map(|&(g, v)| v * f(g)).sum();
                let run: f64 = us.run.iter().map(|&(g, v)| v * f(g)).sum();
                ((P.hurdle + 1.0 / us.life) / 12.0 * plant + run + us.minders * w, plant)
            };
            let (read, plant) = cost(&|g| st.price[(t, g)]);
            let (reck, plant_reckoned) = cost(&|g| reckoned(st, G, t, g));
            if read > 0.0 && reck > 0.0 {
                out.push(Note { year, kind: Kind::TaskMachine, town: t, what: u, roi: read / reck - 1.0, sells: f64::NAN, sells_reckoned: f64::NAN, plant, plant_reckoned });
            }
        }
    }
    NOTES.with_borrow_mut(|v| v.extend(out));
}

/// The plans of one history, gathered: by decade and kind, every return; and
/// each kind's highest return of each town and method.
#[derive(Clone, Debug, Default)]
pub struct Book {
    by: BTreeMap<(i64, Kind), Vec<f64>>,
    best: BTreeMap<(Kind, usize, usize), Note>,
}

impl Book {
    pub fn add(&mut self, notes: Vec<Note>) {
        for n in notes {
            if !n.roi.is_finite() {
                continue;
            }
            self.by.entry((n.year.div_euclid(10) * 10, n.kind)).or_default().push(n.roi);
            let b = self.best.entry((n.kind, n.town, n.what)).or_insert(n);
            if n.roi > b.roi {
                *b = n;
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.by.is_empty()
    }

    /// The book in words: a line for each kind and decade (how many, the
    /// tenth, the median, the ninth tenth and the most, in per cent a year),
    /// then the ten highest of the works' plans with their good and town, the
    /// price they read and the reckoned.
    pub fn lines(&self, st: &State, C: &Content) -> String {
        let mut out = String::new();
        for kind in Kind::ALL {
            let rows: Vec<_> = self.by.iter().filter(|((_, k), _)| *k == kind).collect();
            if rows.is_empty() {
                continue;
            }
            let _ = writeln!(out, "  plans, {}: decade n p10 median p90 most (% a year)", kind.name());
            for ((decade, _), v) in rows {
                let mut v = v.clone();
                v.sort_by(f64::total_cmp);
                let q = |f: f64| 100.0 * v[((v.len() - 1) as f64 * f).round() as usize];
                let _ = writeln!(out, "    {decade}s {:>7} {:>9.1} {:>9.1} {:>9.1} {:>11.1}", v.len(), q(0.1), q(0.5), q(0.9), q(1.0));
            }
        }
        let mut top: Vec<&Note> = self.best.values().filter(|n| matches!(n.kind, Kind::New | Kind::Sister | Kind::Growth)).collect();
        top.sort_by(|a, b| b.roi.total_cmp(&a.roi));
        if !top.is_empty() {
            let _ = writeln!(out, "  the ten highest works' plans: year, kind, method (good), town, return; a run's outputs read / reckoned; a unit's plant read / reckoned");
        }
        for n in top.iter().take(10) {
            let town = st.town_name.get(n.town).map_or("?", |s| s.as_str());
            let good = &C.good_name[C.method_out[n.what]];
            let _ = writeln!(
                out,
                "    {} {:<6} {} ({good}) at {town}: {:.0}%; sells {:.3} / {:.3} ({:.1}x); plant {:.3} / {:.3} ({:.1}x)",
                n.year,
                match n.kind {
                    Kind::New => "new",
                    Kind::Sister => "sister",
                    _ => "growth",
                },
                C.method_name[n.what],
                100.0 * n.roi,
                n.sells,
                n.sells_reckoned,
                n.sells / n.sells_reckoned,
                n.plant,
                n.plant_reckoned,
                n.plant / n.plant_reckoned
            );
        }
        out
    }
}
