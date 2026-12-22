//! Ports (see docs/rules/ports.md): a quay, later a dock, built by a town
//! where its trade pays for it.
//!
//! Without this rule every active town's own cell on a coast or a lake's
//! shore is a harbour nobody built (`land::update_transport`'s `port`), at
//! 0.74 a load, and any other shore a landing at 0.78 (`transport::Carry`).
//! With it, every shore cell has a **berth** (`LANDING`, `QUAY`, `DOCK`,
//! `TERMINAL`), and the edge between the cell and the water costs what that
//! berth charges a ton in the year (`data/ports.toml`: the handling with its
//! dues, and the ship's time there, in pence of 1830 a ton). A shore with no
//! work is a landing, a town's cell included:
//!
//! - **The charge by berth and year.** A landing's never changes: boats and
//!   small craft, worked by hand. A quay's and a dock's fall as cranes come,
//!   and a dock takes larger ships, whose day in port costs less a ton. Only
//!   the ends are charged: the sea's step stays the coasting trade's of 1830
//!   (`Carry::sea`), one layer, since on this region the sea's part of a
//!   voyage is under a tenth of it before 1900 (docs/rules/ports.md, "The
//!   voyage table").
//! - **Who builds, and when.** Each year, after the year's traffic is
//!   measured, the shore cells that loaded or landed goods are screened by
//!   their own traffic times what the next berth would save there; the best
//!   `priced` of each town are reckoned in full as a line is (`ways::Net`):
//!   on a copy of the graph with the berth laid, the carting saved between
//!   every cell and its market and on the trade between every pair of towns,
//!   so that a quay that would draw its neighbours' landings is credited
//!   with them. Where the saving pays the parishes' `crossings.hurdle` a year
//!   on the berth's cost, the town's harbour trust puts the best in hand out
//!   of the parish's rate (`crossings.rate`), borrowing on it for as many
//!   years as the hurdle gives a work to pay for itself (twenty). The
//!   work is a road works (`ways::ROAD`, serving `QUAY`): its stone bought at
//!   the town's market, with `wages` on every shilling of it paid to the
//!   town's men. When its stone is all bought the berth stands, and its year
//!   is kept.
//! - **1750 and landfall.** At the first recorded year the shore gets the
//!   berths its first year's trade pays for by the same test, built by
//!   earlier centuries and paid for by nobody, as the roads of 1750 come with
//!   their bridges; the landfall's harbour keeps its quay; and the mouth of a
//!   navigable tideway is a quay by nature, since ships lie afloat in its
//!   shelter, as the graph has had it since the land was made.
//!
//! The rule had a switch until 17 December 2026 (`ports.enabled`), on in
//! every game; off, every town's cell was a harbour nobody built and every
//! other shore a landing. Every flow of money is between purses
//! `econ::money_total` counts, as the bridges' are.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::params::Params;
use crate::state::{Event, Project, State};
use crate::transport as tr;

/// `Project::serves` of a harbour works (roads use 2, 3 and 9, crossings 4,
/// highways 5 to 7).
pub const QUAY: u8 = 10;

/// The berths, by their place in `data/ports.toml`, cheapest to build first.
pub const LANDING: u8 = 0;
pub const QUAY_BERTH: u8 = 1;
pub const DOCK: u8 = 2;
pub const TERMINAL: u8 = 3;
/// How many kinds of berth there are.
pub const KINDS: usize = 4;

/// A berth that stood before the first recorded year, or that nature made.
pub const INHERITED: i32 = i32::MIN;
/// No berth has been built at a cell (it is a landing).
pub const NOT_BUILT: i32 = i32::MAX;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PortParams {
    /// The shore cells of each town reckoned in full a year, best first by
    /// their own traffic's saving.
    pub priced: usize,
    /// Wages paid on every shilling of stone (the bridges' `crossings.wages`).
    pub wages: f64,
}

impl crate::params::Rule for PortParams {}

impl Default for PortParams {
    /// The game's.
    fn default() -> PortParams {
        PortParams { priced: 3, wages: 2.0 }
    }
}

impl PortParams {
    /// The ports as built.
    pub fn game() -> PortParams {
        PortParams::default()
    }
}

// ------------------------------------------------------------------ the data

/// `data/ports.toml`, as it is read.
pub const PORTS_TOML: &str = include_str!("../../../data/ports.toml");

/// One year's figures for a berth.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub year: i64,
    /// The largest ship it takes, tons.
    pub ship: f64,
    /// Loading or landing a ton with its dues, and the ship's time there a
    /// ton, pence of 1830.
    pub handling: f64,
    pub time: f64,
    /// Where the row's numbers come from.
    pub note: String,
}

/// One kind of berth.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Berth {
    pub name: String,
    /// The first year one may be built.
    pub from: i64,
    /// What one costs to build, hand-months of an ordinary hand, and the
    /// months it takes if the market fills every order.
    pub hand_months: f64,
    pub months: f64,
    pub source: String,
    pub rows: Vec<Row>,
}

/// The coasting ships of a year, a ruler the code does not read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ship {
    pub year: i64,
    pub tons: f64,
    pub note: String,
}

/// The whole file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub ships: Vec<Ship>,
    pub berth: Vec<Berth>,
}

/// The berths' table, read once.
pub fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let t: Table = toml::from_str(PORTS_TOML).expect("data/ports.toml");
        assert_eq!(t.berth.len(), KINDS, "data/ports.toml: {KINDS} berths");
        t
    })
}

/// The figures of berth `kind` in `year`: read straight between its rows,
/// and as its first or last row has them before and after.
pub fn row(kind: u8, year: i64) -> (f64, f64, f64) {
    let rows = &table().berth[kind as usize].rows;
    let f = |r: &Row| (r.ship, r.handling, r.time);
    let first = &rows[0];
    if year <= first.year {
        return f(first);
    }
    for w in rows.windows(2) {
        if year <= w[1].year {
            let t = (year - w[0].year) as f64 / (w[1].year - w[0].year) as f64;
            let (a, b) = (f(&w[0]), f(&w[1]));
            return (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1), a.2 + t * (b.2 - a.2));
        }
    }
    f(rows.last().unwrap())
}

/// What berth `kind` charges a ton in `year`, pence of 1830.
pub fn charge_pence(kind: u8, year: i64) -> f64 {
    let (_, h, t) = row(kind, year);
    h + t
}

/// What berth `kind` charges a ton in `year`, in the cost graph's units.
pub fn charge(kind: u8, year: i64) -> f64 {
    charge_pence(kind, year) * tr::penny_a_ton()
}

/// Whether berth `kind` may be built in `year`.
pub fn buildable(kind: u8, year: i64) -> bool {
    kind > LANDING && (kind as usize) < KINDS && year >= table().berth[kind as usize].from
}

// ------------------------------------------------------------------ the state

/// A berth, as it was built.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Built {
    pub cell: usize,
    pub kind: u8,
    pub year: i64,
    /// The town whose trust paid; none for one inherited.
    pub town: usize,
    /// What it cost, money.
    pub cost: f64,
    /// It stood before the first recorded year, or nature made it.
    pub inherited: bool,
}

/// One year's sums, for the facts.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PortYear {
    pub year: i64,
    /// The shore cells that loaded or landed anything.
    pub used: usize,
    /// The weight loaded and landed in all, and through the three busiest
    /// berths, and through the busiest tenth of those used.
    pub weight: f64,
    pub top3: f64,
    pub tenth: f64,
    /// The weight through each kind of berth, and how many of each stand.
    pub by_kind: [f64; KINDS],
    pub standing: [usize; KINDS],
}

/// Everything the ports keep. Empty while the rule is off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortState {
    /// By cell: its berth (`LANDING` for every cell that has none).
    pub berth: Vec<u8>,
    /// By cell: the year its berth was built, `INHERITED`, or `NOT_BUILT`.
    pub year: Vec<i32>,
    /// By cell: the weight it loaded and landed last year.
    pub traffic: Vec<f64>,
    /// Works under way: (town, cell, kind).
    pub works: Vec<(usize, usize, u8)>,
    /// Every berth in the order it was built.
    pub built: Vec<Built>,
    /// The first recorded year has begun.
    pub begun: bool,
    pub years: Vec<PortYear>,
}

/// The berths for the state's island, made once: every cell a landing, and
/// the mouth of a navigable tideway a quay by nature.
fn ensure(st: &mut State) {
    if st.ports.berth.len() == st.N {
        return;
    }
    let N = st.N;
    st.ports.berth = vec![LANDING; N];
    st.ports.year = vec![NOT_BUILT; N];
    st.ports.traffic = vec![0.0; N];
    if let Some(lf) = &st.world.landform {
        for c in 0..N {
            if st.world.land[c] && lf.estuary[c] && st.world.navigable[c] {
                st.ports.berth[c] = QUAY_BERTH;
                st.ports.year[c] = INHERITED;
            }
        }
    }
}

/// Whether the edge from `a` to its neighbour `b` is a shore's, a load put
/// on the water or taken off it, and which cell is the land: not a
/// navigable river's way into its lake (a river step), nor the wild.
fn shore_edge(st: &State, a: usize, b: usize) -> Option<usize> {
    let w = &st.world;
    if w.land[a] == w.land[b] {
        return None;
    }
    let (land, water) = if w.land[a] { (a, b) } else { (b, a) };
    if let Some(lf) = &w.landform {
        if (lf.lake[water] && w.navigable[land]) || lf.is_wild(land) {
            return None;
        }
    }
    Some(land)
}

/// The berths in the cost graph (`land::update_transport`, right after the
/// graph is built): each shore edge costs its cell's berth's charge of the
/// year, both ways.
pub fn charges(st: &mut State, g: &mut tr::Graph) {
    ensure(st);
    let year = st.hl.year;
    let price: Vec<f64> = (0..KINDS as u8).map(|k| charge(k, year)).collect();
    let (H, W) = (st.world.H, st.world.W);
    for a in 0..st.N {
        for k in 0..8 {
            let Some(b) = tr::neighbour(H, W, a, k) else { continue };
            let Some(land) = shore_edge(st, a, b) else { continue };
            if g.w[a * 8 + k].is_finite() {
                g.w[a * 8 + k] = price[st.ports.berth[land] as usize].max(1e-3);
            }
        }
    }
    let finite = g.w.iter().copied().filter(|x| x.is_finite());
    g.min_w = finite.clone().fold(f64::INFINITY, f64::min);
    g.max_w = finite.fold(0.0, f64::max);
}

/// The weight loaded and landed at each shore cell last year: the same trees
/// and flows `sim::update_roads` wore the roads with (`crossings::link_traffic`'s
/// walk), counted at each step between a cell and the water.
fn shore_traffic(st: &State) -> Vec<f64> {
    let (N, W) = (st.N, st.world.W);
    let mut out = vec![0.0; N];
    if st.cell_flow_year.len() != N {
        return out;
    }
    let step = |p: usize, n: usize, f: f64, out: &mut Vec<f64>| {
        if crate::traffic::direction(W, p, n).is_some() {
            if let Some(land) = shore_edge(st, p, n) {
                out[land] += f;
            }
        }
    };
    let mut acc = vec![0.0; N];
    for i in 0..st.T_max {
        if !st.town_active[i] || st.pred[i].len() != N {
            continue;
        }
        let mut any = false;
        for c in 0..N {
            acc[c] = if st.catch[c] == i as i64 { st.cell_flow_year[c] } else { 0.0 };
            any |= acc[c] > 0.0;
        }
        if !any {
            continue;
        }
        for &n in st.settle[i].iter().rev() {
            let n = n as usize;
            let p = st.pred[i][n];
            if p >= 0 && acc[n] > 0.0 {
                acc[p as usize] += acc[n];
                step(p as usize, n, acc[n], &mut out);
            }
        }
    }
    let T = st.T_max;
    if st.trade_F_year.rows == T && st.town_cost.rows == T {
        for i in 0..T {
            if !st.town_active[i] || st.pred[i].len() != N {
                continue;
            }
            let root = st.town_node[i] as i64;
            for j in 0..T {
                let f = st.trade_F_year[(i, j)];
                if f <= 0.0 || i == j || !st.town_cost[(i, j)].is_finite() {
                    continue;
                }
                let mut n = st.town_node[j] as i64;
                let mut steps = 0;
                while n != root && n >= 0 && steps < 100_000 {
                    let p = st.pred[i][n as usize];
                    if p >= 0 {
                        step(p as usize, n as usize, f, &mut out);
                    }
                    n = p;
                    steps += 1;
                }
            }
        }
    }
    out
}

/// What a berth of `kind` at `cell` would save in a year at last year's
/// traffic, in money, reckoned as a line is (`ways::Net::sums`): on `g` with
/// the berth laid, the carting between every cell and its market (`d0`, each
/// cell's cost to its cheapest market on `g`) and on the trade between every
/// pair of towns (`from`, each active town's cost to every cell).
#[allow(clippy::too_many_arguments)]
fn saving(st: &State, g: &mut tr::Graph, d0: &[f64], from: &[(usize, &[f64])], boats: &[u32], room: &mut crate::ways::Better, cell: usize, kind: u8, year: i64, freight: f64) -> f64 {
    let (H, W) = (st.world.H, st.world.W);
    let new = charge(kind, year).max(1e-3);
    let mut changed = Vec::new();
    for k in 0..8 {
        let Some(b) = tr::neighbour(H, W, cell, k) else { continue };
        if shore_edge(st, cell, b).is_none() {
            continue;
        }
        let back = (0..8).find(|&j| tr::neighbour(H, W, b, j) == Some(cell)).unwrap();
        for e in [cell * 8 + k, b * 8 + back] {
            if g.w[e].is_finite() && new < g.w[e] {
                changed.push((e, g.w[e]));
                g.w[e] = new;
            }
        }
    }
    if changed.is_empty() {
        return 0.0;
    }
    // only the cells the berth makes cheaper are read: every other cell's saving is nothing,
    // which adds nothing to the sum (`ways::improve_into`)
    crate::ways::improve_into(g, d0, &changed, boats, room, f64::INFINITY);
    let mut local = 0.0;
    for &(c, d1) in room.bettered() {
        let (c, f) = (c as usize, st.cell_flow_year[c as usize]);
        if f > 0.0 && d0[c].is_finite() && d1.is_finite() {
            local += f * (d0[c] - d1).max(0.0);
        }
    }
    let F = &st.trade_F_year;
    let mut trade = 0.0;
    if F.rows == st.T_max {
        for (n, &(t, c0)) in from.iter().enumerate() {
            // the towns its trade is reckoned with: the search need settle no further than the
            // dearest of them, and none at all where it trades with none (a pair that does not
            // trade adds nothing to the sum)
            let with = |j: usize| F[(t, j)] + F[(j, t)] != 0.0 && c0[st.town_node[j]].is_finite();
            let stop = from[n + 1..].iter().filter(|&&(j, _)| with(j)).map(|&(j, _)| c0[st.town_node[j]]).fold(f64::NEG_INFINITY, f64::max);
            if stop == f64::NEG_INFINITY {
                continue;
            }
            crate::ways::improve_into(g, c0, &changed, boats, room, stop);
            for &(j, _) in &from[n + 1..] {
                if !with(j) {
                    continue;
                }
                let (was, now) = (c0[st.town_node[j]], room.at(c0, st.town_node[j]));
                if was.is_finite() && now.is_finite() && now < was {
                    trade += (F[(t, j)] + F[(j, t)]) * (was - now);
                }
            }
        }
    }
    for &(e, w) in changed.iter().rev() {
        g.w[e] = w;
    }
    freight * (local + trade)
}

/// The town whose district holds shore cell `c`, if it is active.
fn town_of(st: &State, c: usize) -> Option<usize> {
    let t = st.catch[c];
    (t >= 0 && st.town_active[t as usize]).then_some(t as usize)
}

/// What a berth of `kind` costs the trust of town `t` to build, money: its
/// hand-months at the town's wage.
fn cost_of(st: &State, kind: u8, t: usize) -> f64 {
    table().berth[kind as usize].hand_months * st.wage[t].max(0.0)
}

/// The year's ports, after `sim::update_roads` has measured the year's
/// traffic: the weight through each shore cell is counted; in the first
/// recorded year the shore gets the berths its trade pays for; and each
/// town's harbour trust puts the best berth that would pay for itself in hand.
pub fn yearly(st: &mut State, C: &Content, P: &Params, year: i64, warm: bool) {
    ensure(st);
    st.ports.traffic = shore_traffic(st);
    if warm {
        return;
    }
    note_year(st, year);
    let first = !st.ports.begun;
    if first {
        st.ports.begun = true;
        // landfall (docs/rules/landfall.md): the harbour the colony landed at keeps its quay
        if P.start.landfall {
            for t in 0..st.T_max {
                let n = st.town_node[t];
                if st.town_active[t] && st.ports.berth[n] == LANDING && (0..8).any(|k| tr::neighbour(st.world.H, st.world.W, n, k).is_some_and(|b| shore_edge(st, n, b).is_some())) {
                    st.ports.berth[n] = QUAY_BERTH;
                    st.ports.year[n] = INHERITED;
                    st.ports.built.push(Built { cell: n, kind: QUAY_BERTH, year, town: t, cost: 0.0, inherited: true });
                }
            }
        }
    }
    let X = &P.crossings;
    let gs = C.gi("stone");
    let freight = crate::longrun::freight(st, P);
    let T = st.T_max;
    let mut busy = vec![false; T];
    let mut working = vec![false; st.N];
    for &(t, c, _) in &st.ports.works {
        busy[t] = true;
        working[c] = true;
    }
    // the screen: (cell, kind, its own traffic's saving over its cost) by town
    let mut screen: Vec<Vec<(usize, u8, f64)>> = vec![Vec::new(); T];
    for c in 0..st.N {
        let w = st.ports.traffic[c];
        if w <= 0.0 || working[c] {
            continue;
        }
        let Some(t) = town_of(st, c) else { continue };
        if busy[t] && !first {
            continue;
        }
        let now = charge(st.ports.berth[c], year);
        for kind in st.ports.berth[c] + 1..KINDS as u8 {
            if !buildable(kind, year) {
                continue;
            }
            let cost = cost_of(st, kind, t);
            if !(cost > 0.0) {
                continue;
            }
            let own = freight * w * (now - charge(kind, year)).max(0.0);
            if own > 0.0 {
                screen[t].push((c, kind, own / cost));
            }
        }
    }
    if screen.iter().all(|s| s.is_empty()) {
        return;
    }
    // the graph the trusts reckon on: the year's, with the railway put back on the ground
    let mut g = st.graph.clone();
    let layered = g.has_train();
    g.flatten_train();
    let act: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
    // each active town's cost to every cell, and each cell's to its cheapest town: where the
    // railway is not a layer of its own (up to 1900) the graph is the year's own, and these are
    // the year's paths (`State::dist`, worked out on it by `land::update_transport`), the same
    // costs to the bit as a search afresh gives them (until 20 December 2026 they were searched
    // again here, a search for every town: speed-2x)
    let year_paths = !layered && st.dist.rows == T && st.dist.cols == st.N;
    // (from 1901 each town's costs searched afresh, each search on a thread of its own
    // (`threads`): a town's row reads only the graph, and the rows come back in the towns'
    // order, so they are the same on any number of threads; year-fast, 21 December 2026)
    let made: Vec<Vec<f64>> = if year_paths {
        Vec::new()
    } else {
        use rayon::prelude::*;
        let (g, st) = (&g, &*st);
        crate::threads::pool().install(|| act.par_iter().map(|&t| tr::distances(g, &[(st.town_node[t], 0.0)])).collect())
    };
    let (d0, from): (Vec<f64>, Vec<(usize, &[f64])>) = if year_paths {
        // the cheapest from any town is the least of the towns' rows: the costs are
        // sums along paths, the same sums whichever search finds them
        let from: Vec<(usize, &[f64])> = act.iter().map(|&t| (t, st.dist.row(t))).collect();
        let mut d0 = vec![f64::INFINITY; st.N];
        for (_, row) in &from {
            for (d, &x) in d0.iter_mut().zip(row.iter()) {
                if x < *d {
                    *d = x;
                }
            }
        }
        (d0, from)
    } else {
        let nodes: Vec<(usize, f64)> = act.iter().map(|&t| (st.town_node[t], 0.0)).collect();
        (tr::distances(&g, &nodes), act.iter().zip(&made).map(|(&t, row)| (t, &row[..])).collect())
    };
    // the cells with a canal, and room for the searches that better the costs (`ways::improve_into`)
    let boats = crate::ways::boat_cells(&g);
    // each town's trust prices its berths on a thread of its own (`threads`), on a copy of the
    // graph of its own: the pricing reads nothing a trust's choice changes, so each town's list
    // is the same on any number of threads, and the choices are made in the towns' order after
    // (cell, kind, cost, what it saves a year over what it costs), and what the debug line says
    type Priced = (Vec<(usize, u8, f64, f64)>, String);
    let debug = std::env::var_os("ISOSTATE_PORTS_DEBUG").is_some();
    let towns: Vec<(usize, &mut Vec<(usize, u8, f64)>)> = screen.iter_mut().enumerate().filter(|(_, s)| !s.is_empty()).collect();
    let mut priced: Vec<Priced> = vec![(Vec::new(), String::new()); T];
    let found: Vec<(usize, Priced)> = {
        use rayon::prelude::*;
        let st: &State = st;
        let g = &g;
        let (d0, from, boats) = (&d0, &from, &boats);
        crate::threads::pool().install(|| {
            towns.into_par_iter().map_init(|| (g.clone(), crate::ways::Better::default()), |(g, room), (t, list)| {
                list.sort_by(|x, y| y.2.total_cmp(&x.2).then(x.0.cmp(&y.0)).then(x.1.cmp(&y.1)));
                let mut best: Vec<(usize, u8, f64, f64)> = Vec::new();
                let mut said = String::new();
                let mut cells_priced = Vec::new();
                for &(c, kind, _) in list.iter() {
                    if !cells_priced.contains(&c) {
                        if cells_priced.len() >= P.ports.priced {
                            continue;
                        }
                        cells_priced.push(c);
                    }
                    let cost = cost_of(st, kind, t);
                    let saves = saving(st, g, d0, from, boats, room, c, kind, year, freight);
                    if debug {
                        said += &format!("ports {year} town {t} cell {c} kind {kind}: weight {:.0}, own {:.1}, saves {:.1}, cost {:.1}, hurdle {:.1}, lords {:.1}\n", st.ports.traffic[c], freight * st.ports.traffic[c] * (charge(st.ports.berth[c], year) - charge(kind, year)), saves, cost, X.hurdle * cost, st.lord_cash[t]);
                    }
                    if saves >= X.hurdle * cost {
                        best.push((c, kind, cost, saves / cost));
                    }
                }
                (t, (best, said))
            }).collect()
        })
    };
    for (t, p) in found {
        priced[t] = p;
    }
    let mut new_works = Vec::new();
    for t in 0..T {
        let (mut best, said) = std::mem::take(&mut priced[t]);
        if !said.is_empty() {
            eprint!("{said}");
        }
        if best.is_empty() {
            continue;
        }
        if first {
            // the shore of 1750: every cell's best berth that pays stands, built by earlier centuries
            best.sort_by(|x, y| x.0.cmp(&y.0).then(y.1.cmp(&x.1)));
            best.dedup_by_key(|b| b.0);
            for &(c, kind, _, _) in &best {
                st.ports.berth[c] = kind;
                st.ports.year[c] = INHERITED;
                st.ports.built.push(Built { cell: c, kind, year, town: t, cost: 0.0, inherited: true });
            }
            continue;
        }
        best.sort_by(|x, y| y.3.total_cmp(&x.3).then(x.0.cmp(&y.0)));
        let (c, kind, cost, _) = best[0];
        let months = table().berth[kind as usize].months.max(1.0);
        let lords = st.lord_cash[t] > 0.0;
        let budget = if lords { X.rate * st.lord_cash[t] } else { 0.25 * X.rate * st.hh_cash[t].max(0.0) };
        // the trust borrows on the rate: it may owe as many years of it as the
        // work takes to pay for itself by the parishes' test (1 / hurdle, twenty)
        crate::caps!(QuayBudget, t, 1.0, cost, cost.min(budget / X.hurdle));
        if cost > budget / X.hurdle {
            continue;
        }
        let p = st.pbar[(t, gs)] * (1.0 + P.ports.wages);
        if !(p > 0.0) {
            continue;
        }
        let stone = cost / p;
        let cash = cost.min(budget);
        if lords {
            st.lord_cash[t] -= cash;
        } else {
            st.hh_cash[t] -= cash;
        }
        let mut need = vec![0.0; C.G];
        need[gs] = stone;
        new_works.push(Project {
            a: t,
            b: t,
            target: c,
            town: t,
            cells: vec![c],
            order: need.clone(),
            need,
            cash,
            start: year,
            cost,
            way: crate::ways::ROAD,
            months,
            serves: QUAY,
            paid_in: cash,
            subs: vec![(lords, t, cash)],
            wages: P.ports.wages,
            ..Project::default()
        });
        st.ports.works.push((t, c, kind));
    }
    st.projects.extend(new_works);
}

/// The year's sums, from last year's traffic (`yearly`).
fn note_year(st: &mut State, year: i64) {
    let ps = &st.ports;
    let mut used: Vec<f64> = ps.traffic.iter().copied().filter(|&w| w > 0.0).collect();
    used.sort_by(|a, b| b.total_cmp(a));
    let weight: f64 = used.iter().sum();
    let tenth = used.len().div_ceil(10);
    let mut y = PortYear { year, used: used.len(), weight, top3: used.iter().take(3).sum(), tenth: used.iter().take(tenth).sum(), ..PortYear::default() };
    for c in 0..st.N {
        let k = ps.berth[c] as usize;
        y.by_kind[k] += ps.traffic[c];
        if k > 0 {
            y.standing[k] += 1;
        }
    }
    st.ports.years.push(y);
}

/// The month's end for the harbour works (after `econ::step_month`): a works
/// short of cash calls on its town for more, and a works whose stone is all
/// bought opens its berth.
pub fn month(st: &mut State, C: &Content, year_float: f64, events: &mut Vec<Event>) {
    if st.ports.works.is_empty() {
        return;
    }
    let gs = C.gi("stone");
    let projects = std::mem::take(&mut st.projects);
    let mut keep = Vec::with_capacity(projects.len());
    for mut pr in projects {
        if pr.way != crate::ways::ROAD || pr.serves != QUAY {
            keep.push(pr);
            continue;
        }
        let t = pr.town;
        let rq = pr.order[gs].min(pr.need[gs] / pr.months.max(1.0));
        let short = rq * st.price[(t, gs)] * (1.0 + pr.wages) - pr.cash;
        if short > 0.0 {
            let (lords, frac) = if st.lord_cash[t] > 0.0 { (true, 0.1) } else { (false, 0.025) };
            let cash = if lords { &mut st.lord_cash } else { &mut st.hh_cash };
            let call = (cash[t].max(0.0) * frac).min(short);
            if call > 0.0 {
                cash[t] -= call;
                pr.cash += call;
                pr.paid_in += call;
                match pr.subs.iter_mut().find(|s| s.0 == lords && s.1 == t) {
                    Some(s) => s.2 += call,
                    None => pr.subs.push((lords, t, call)),
                }
            }
        }
        if pr.order.iter().sum::<f64>() > 0.01 * pr.need.iter().sum::<f64>() {
            keep.push(pr);
            continue;
        }
        // done: the berth stands
        let Some(w) = st.ports.works.iter().position(|&(town, c, _)| town == t && c == pr.target) else {
            keep.push(pr);
            continue;
        };
        let (_, c, kind) = st.ports.works.remove(w);
        let spent = pr.paid_in - pr.cash;
        let year = year_float.floor() as i64;
        st.ports.berth[c] = kind;
        st.ports.year[c] = year as i32;
        st.ports.built.push(Built { cell: c, kind, year, town: t, cost: spent, inherited: false });
        let subs = std::mem::take(&mut pr.subs);
        crate::ways::repay(st, &subs, pr.cash);
        pr.cash = 0.0;
        let name = &table().berth[kind as usize].name;
        let head = format!("{} builds a {}", st.town_name[t], name);
        let body = format!("The harbour trust of {} has built a {} where ships loaded off the shore. It was paid for out of the rates.", st.town_name[t], name);
        let mut ev = Event::new(year_float, "port", 0.2, head, body);
        ev.town = Some(t);
        ev.cell = Some(c);
        events.push(ev);
    }
    st.projects = keep;
}

/// A berth that stands, for the viewer and the record.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PortOut {
    pub cell: usize,
    /// Its kind's name in `data/ports.toml` (`quay`, `dock`, `terminal`).
    pub kind: String,
    /// The year it was built, or none for one that stood in the first
    /// recorded year or that nature made.
    pub built: Option<i64>,
    /// The town whose district holds it, when it was built or inherited.
    pub town: Option<usize>,
}

/// The berths that stand (empty while the rule is off): every cell that is
/// more than a landing.
pub fn ports_out(st: &State) -> Vec<PortOut> {
    let ps = &st.ports;
    (0..ps.berth.len())
        .filter(|&c| ps.berth[c] != LANDING)
        .map(|c| {
            let y = ps.year[c];
            let town = ps.built.iter().rev().find(|b| b.cell == c).map(|b| b.town);
            PortOut { cell: c, kind: table().berth[ps.berth[c] as usize].name.clone(), built: (y != INHERITED && y != NOT_BUILT).then_some(y as i64), town }
        })
        .collect()
}

/// What a town's card says of its berths: its best, with the year it was
/// built ("quay, 1834"; "quay, inherited" for one that stood in the first
/// recorded year), and one being built ("dock building"); "landing" where it
/// has none.
pub fn town_berth(st: &State, t: usize) -> String {
    let ps = &st.ports;
    let best = ps.built.iter().filter(|b| b.town == t && ps.berth.get(b.cell) == Some(&b.kind)).max_by_key(|b| (b.kind, b.year));
    let mut said = match best {
        Some(b) => format!("{}, {}", table().berth[b.kind as usize].name, if b.inherited { "inherited".to_string() } else { b.year.to_string() }),
        None => "landing".to_string(),
    };
    if let Some(&(_, _, k)) = ps.works.iter().find(|w| w.0 == t) {
        said += &format!("; {} building", table().berth[k as usize].name);
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_reads_and_each_berth_is_cheaper_than_the_last() {
        let t = table();
        assert_eq!(t.berth.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["landing", "quay", "dock", "terminal"]);
        for y in [1750, 1800, 1850, 1900, 1950, 2000, 2050] {
            for k in 1..KINDS as u8 {
                if buildable(k, y) {
                    assert!(charge(k, y) < charge(k - 1, y), "{y}: {k}");
                }
            }
        }
        // read straight between rows
        let (_, h, _) = row(QUAY_BERTH, 1875);
        assert!((h - (22.9 + 13.7) / 2.0).abs() < 1e-9);
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Row { year, ship, handling, time, note });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Built { cell, kind, year, town, cost, inherited });
