//! How deep a shaft, a pit and a well can go in each era (docs/designs/matter-depth.md at v0.6.0), filling the era's
//! hook (docs/designs/matter-era.md at v0.6.0). Asked by `history::capability_with` for a decade and by
//! `era::step_capability` for a step, under `p.era.reach`. A row's depth is `Req.depth_m` and how it is
//! reached `Req.dug`; the capability's `deepest_m` (a shaft), `deepest_pit_m` and `deepest_well_m` are what
//! `Capability::allows` reads.
//!
//! The reach is read from `data/reach.toml`, matter's own, where every record says its source or why it is
//! estimated. For each way (a shaft, a pit, a well by each method of drilling) the reach in a year is the
//! deepest record of that year or before; between two records that each went deeper than all before it,
//! a straight line in the year; after the last record, the last record's depth (no source gives the
//! future, and the reach is never extrapolated); before the first, the first's. A well's reach is the
//! deeper of the shaft's (a well can always be sunk by hand, as a shaft is) and the deepest any method of
//! drilling known in the year reaches. An open-pit band deeper than its era's pits is not worked at all:
//! matter's rows carry the costs of the way they are written, a pit's are a pit's, and the deposits that
//! history worked by shaft are the underground types of `data/deposits.toml` (see the page).

use std::sync::OnceLock;

use serde::Deserialize;

use crate::capability::{Capability, Dug};
use crate::era::EraSettings;

/// One record of `[[reach]]`.
#[derive(Clone, Debug, Deserialize)]
pub struct Record {
    pub how: String,
    #[serde(default)]
    pub method: String,
    pub year: i32,
    pub depth_m: f64,
    pub region: String,
    pub definition: String,
    pub source: String,
    #[serde(default)]
    pub estimated: String,
}

/// One number of `[[rate]]`: what a metre of well took by a method.
#[derive(Clone, Debug, Deserialize)]
pub struct Rate {
    pub method: String,
    pub what: String,
    pub value: f64,
    pub unit: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub estimated: String,
}

/// One line of `[[output]]`: a well's lifetime output by method and fluid.
#[derive(Clone, Debug, Deserialize)]
pub struct Output {
    pub method: String,
    pub fluid: String,
    /// tonnes a day of the fluid's valuable part (of brine, for a brine)
    pub t_a_day: f64,
    pub years: f64,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub estimated: String,
}

impl Output {
    /// The well's lifetime output, tonnes.
    pub fn lifetime_t(&self) -> f64 {
        self.t_a_day * 365.0 * self.years
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct File {
    #[serde(default)]
    pub reach: Vec<Record>,
    #[serde(default)]
    pub rate: Vec<Rate>,
    #[serde(default)]
    pub output: Vec<Output>,
}

impl File {
    /// A method's number by name, or None.
    pub fn rate(&self, method: &str, what: &str) -> Option<f64> {
        self.rate.iter().find(|r| r.method == method && r.what == what).map(|r| r.value)
    }

    /// A method's lifetime output of a fluid, or None.
    pub fn output(&self, method: &str, fluid: &str) -> Option<&Output> {
        self.output.iter().find(|o| o.method == method && o.fluid == fluid)
    }
}

/// The methods of drilling, oldest first: each is also a key of `capability::KEYS`, whose year is the
/// method's first use.
pub const METHODS: [&str; 3] = ["spring_pole", "cable_tool", "rotary"];

/// `data/reach.toml`, read once.
pub fn file() -> &'static File {
    static F: OnceLock<File> = OnceLock::new();
    F.get_or_init(|| toml::from_str(include_str!("../data/reach.toml")).expect("reach.toml"))
}

/// The year a key came in (`capability::KEYS`).
pub fn key_year(k: &str) -> i32 {
    crate::capability::KEYS.iter().find(|x| x.0 == k).map(|x| x.2).unwrap_or_else(|| panic!("no key {k}"))
}

/// The frontier of one way's records: those that went deeper than every record before them, in order
/// of year, as (year, depth).
pub fn frontier(how: &str, method: &str) -> Vec<(i32, f64)> {
    let mut rs: Vec<&Record> = file().reach.iter().filter(|r| r.how == how && r.method == method).collect();
    rs.sort_by_key(|r| r.year);
    let mut out: Vec<(i32, f64)> = Vec::new();
    for r in rs {
        if out.last().is_none_or(|l| r.depth_m > l.1) {
            if out.last().is_some_and(|l| l.0 == r.year) {
                out.pop();
            }
            out.push((r.year, r.depth_m));
        }
    }
    out
}

/// The reach of one way in a year, m (see the module's head): infinite where the way has no record.
pub fn along(how: &str, method: &str, y: i32) -> f64 {
    let f = frontier(how, method);
    if f.is_empty() {
        return f64::INFINITY;
    }
    crate::history::lerp(&f, y)
}

/// The deepest a shaft may be sunk in a year, m.
pub fn shaft_m(y: i32) -> f64 {
    along("shaft", "", y)
}

/// The deepest an open pit may be dug in a year, m.
pub fn pit_m(y: i32) -> f64 {
    along("pit", "", y)
}

/// The deepest a method of drilling reaches in a year, m: nought before the method's key, and never past
/// the method's deepest record ever (its `deepest_m` rate, where one is given).
pub fn method_m(method: &str, y: i32) -> f64 {
    if y < key_year(method) {
        return 0.0;
    }
    along("well", method, y).min(deepest_ever(method))
}

/// The deepest a method has ever drilled (its `deepest_m` rate), m: infinite where none is given.
pub fn deepest_ever(method: &str) -> f64 {
    file().rate(method, "deepest_m").unwrap_or(f64::INFINITY)
}

/// The deepest a well may go in a year, m: the deeper of the shaft's and any method's known by then.
pub fn well_m(y: i32) -> f64 {
    METHODS.iter().map(|m| method_m(m, y)).fold(shaft_m(y), f64::max)
}

/// The reach of a way of digging in a year, m.
pub fn of(dug: Dug, y: i32) -> f64 {
    match dug {
        Dug::Surface => f64::INFINITY,
        Dug::Shaft => shaft_m(y),
        Dug::Pit => pit_m(y),
        Dug::Well => well_m(y),
    }
}

/// Lay the deepest reach by year and method on a capability (`year` None: a capability named by no
/// year, whose reach stays infinite).
pub fn limit(cap: &mut Capability, year: Option<i32>, s: &EraSettings) {
    let _ = s;
    let Some(y) = year else { return };
    cap.deepest_m = shaft_m(y);
    cap.deepest_pit_m = pit_m(y);
    cap.deepest_well_m = well_m(y);
}

/// The deepest band of `deposits::DEPTHS` that any of a capability's reaches touches (the band's top is
/// shallower than the deepest reach): the last band where every reach is infinite.
pub fn deepest_band(cap: &Capability) -> usize {
    let r = cap.deepest_m.max(cap.deepest_pit_m).max(cap.deepest_well_m);
    let d = crate::deposits::DEPTHS;
    (0..d.len()).rev().find(|&b| d[b].0 < r).unwrap_or(0)
}
