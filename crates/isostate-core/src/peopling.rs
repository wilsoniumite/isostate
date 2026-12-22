//! The game's rules for people (`P.people`; docs/rules/people.md, docs/rules/towns-founded.md):
//! a population that answers to how people live, towns founded all century, and
//! households that go with their cells when a market's area changes.
//!
//! `people.rs` calls them:
//!
//! - each town's people are kept by single years of age (`ages.rs`), and
//!   `growth` sends those a dearth drives abroad and brings the settlers;
//! - `limit_arrivals` keeps a town from taking in more migrants than it can house;
//! - `found_towns` founds towns, and is called once the year's roads are known,
//!   so that the new town's area can be counted exactly;
//! - `move_with_cells` moves households with their cells every year, and what
//!   the district was used to (its wage, the prices of its produce) goes with it.

use isostate_globe::m;
use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::land;
use crate::mat::Mat;
use crate::names::town_name;
use crate::ndimage::{self, Mode};
use crate::params::Params;
use crate::rng;
use crate::state::{Event, State};
use crate::transport as tr;
use crate::util::{argmax, argsort, bool_f, fmt_pct, fmt_thousands_f0, pairwise_sum};
use crate::world::site_context;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PeopleParams {
    // ---- births and deaths (docs/rules/births.md, docs/rules/people.md)
    /// A bare living: the baskets a head at which food lowers no hazard, where
    /// the births that replace a people (`R0`) are read, and the living the
    /// first people grew up in. 1.3, tuned under the old yearly net rate on
    /// islands 1 to 6 and kept, not refitted (docs/rules/people.md, "Its
    /// numbers"). Births no longer compare income with it (docs/rules/births.md).
    pub y_still: f64,
    /// Extra deaths a year per head of those living on town ground in a great town.
    pub town_deaths: f64,
    /// Townsfolk at which a town is half way to being a great one.
    pub town_size: f64,
    /// Dearth begins when the worst month's food falls below this share of need...
    pub dearth_from: f64,
    /// ...and is complete at this share.
    pub dearth_full: f64,
    /// Deaths a year, per head, in a complete dearth.
    pub dearth: f64,
    /// Baskets a head at which drains and clean water begin...
    pub clean_from: f64,
    /// ...and how many more baskets a head make them complete, when a crowded
    /// town costs no more lives than the country.
    pub clean_span: f64,
    /// Share of a town's people who leave the island in a complete dearth, if a
    /// port can be reached. Their cash is spent at that port on the passage.
    pub emigration: f64,

    // ---- migration
    /// Migrants a town can take in a year, as a share of its own people.
    pub arrivals_max: f64,

    // ---- new towns
    /// A new market is founded where the carting it would save in a year is at
    /// least this share of the year's wages earned in the district it would serve.
    pub found_saving: f64,
    /// The district must hold at least this many cells...
    pub found_cells: usize,
    /// ...and this many people.
    pub found_people: f64,
    /// Least distance in cells from the new town to any other.
    pub found_spacing: f64,
    /// No town gives up more than this share of its people to a founding.
    pub donor_max: f64,
    /// Years a town that gave people to a founding is left alone.
    pub donor_rest: i64,

}

impl crate::params::Rule for PeopleParams {}

impl Default for PeopleParams {
    /// The game's.
    fn default() -> PeopleParams {
        PeopleParams {
            y_still: 1.3,
            town_deaths: 0.012,
            town_size: 10_000.0,
            dearth_from: 1.0,
            dearth_full: 0.6,
            dearth: 0.03,
            clean_from: 4.0,
            clean_span: 6.0,
            emigration: 0.02,
            arrivals_max: 0.1,
            found_saving: 0.08,
            found_cells: 40,
            found_people: 3000.0,
            found_spacing: 8.0,
            donor_max: 0.2,
            donor_rest: 8,
        }
    }
}

impl PeopleParams {
    /// The game's people.
    pub fn game() -> PeopleParams {
        PeopleParams::default()
    }
}

/// A town founded under these rules, and why.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Founding {
    pub town: usize,
    pub year: i64,
    /// What most of the district's hands do: "coal", "iron", "stone", "works" or "farm".
    pub kind: String,
    /// The site is on the coast, so the town is a port.
    pub port: bool,
    /// A railway ran within a cell of the site when the town was founded.
    pub rail: bool,
    /// Cells and people of the district on the day.
    pub cells: usize,
    pub people: f64,
    /// Carting saved in a year over the year's wages of the district.
    pub saving: f64,
}

// ---------------------------------------------------------------- deaths and sailings

/// What the town itself costs in lives: the share of people on town ground, times
/// how great the town is.
pub fn crowding_term(pp: &PeopleParams, townsfolk: f64, people: f64) -> f64 {
    if people <= 0.0 || townsfolk <= 0.0 {
        return 0.0;
    }
    pp.town_deaths * (townsfolk / people).min(1.0) * townsfolk / (townsfolk + pp.town_size)
}

/// How complete the dearth was, 0 to 1, from the worst month's food over need.
pub fn dearth_depth(pp: &PeopleParams, food_min: f64) -> f64 {
    ((pp.dearth_from - food_min) / (pp.dearth_from - pp.dearth_full).max(1e-9)).clamp(0.0, 1.0)
}

/// Deaths and sailings both answer to the same shortage. The newspaper
/// separately reports whether the whole town ran short.
pub fn town_dearth(st: &State, _P: &Params, t: usize) -> f64 {
    st.engel.meals.peak_dearth(t)
}

/// How far drains and clean water have come at `y` baskets a head, 0 to 1:
/// what they take off crowding's toll (`ages::year`).
pub fn drains(pp: &PeopleParams, y: f64) -> f64 {
    ((y - pp.clean_from) / pp.clean_span.max(1e-9)).clamp(0.0, 1.0)
}

/// The year's sailings and settlers, before the rows make the year's births
/// and deaths (`ages::year`): those a dearth drives to the nearest port take
/// ship, with their cash for the passage, and the settlers come
/// (`immigration::year`). Each town's rate is what they take away or bring.
/// Each town's share of free land is reckoned here too (`frontier::year`),
/// which its births read.
pub fn growth(st: &mut State, P: &Params, y: &[f64], year: i64, events: &mut Vec<Event>) -> Vec<f64> {
    let pp = &P.people;
    let T = st.T_max;
    let mut g = vec![0.0; T];
    // the port a town's emigrants sail from: the nearest town on the coast
    let ports: Vec<usize> = (0..T).filter(|&t| st.town_active[t] && st.world.coast[st.town_node[t]]).collect();
    // who sailed this year: from each town, and through each port
    let (mut left, mut sailed) = (vec![0.0; T], vec![0.0; T]);
    // frontier (docs/rules/frontier.md): each town's share of free land, which lifts its births
    crate::frontier::year(st, P);
    for t in 0..T {
        if !st.town_active[t] {
            continue;
        }
        let depth = town_dearth(st, P, t);
        let mut rate = 0.0;
        if depth > 0.0 && pp.emigration > 0.0 {
            let port = ports.iter().copied().filter(|&j| st.town_cost[(t, j)].is_finite()).min_by(|&a, &b| st.town_cost[(t, a)].total_cmp(&st.town_cost[(t, b)]));
            if let Some(j) = port {
                let share = pp.emigration * depth;
                // the passage: what they had goes to the port's merchants
                let fare = st.hh_cash[t].max(0.0) * share;
                st.hh_cash[t] -= fare;
                st.merch_cash[j] += fare;
                st.pp_emigrants += st.pop[t] * share;
                left[t] = st.pop[t] * share;
                sailed[j] += st.pop[t] * share;
                rate -= share;
            }
        }
        g[t] = rate;
    }
    // immigration (docs/rules/immigration.md): settlers by ship to the ports, added to their rates
    crate::immigration::year(st, P, y, year, &mut g, events);
    st.pp_growth = g.clone();
    // ages (docs/rules/people.md): who took ship from each town, for the reckoning of ages
    crate::ages::sailed(st, P, &left);
    // news when a thousandth of the island takes ship in one year
    let gone = pairwise_sum(&left);
    let island = pairwise_sum(&st.pop);
    if gone > 0.001 * island {
        let (from, port) = (argmax(&left), argmax(&sailed));
        let others = left.iter().filter(|&&v| v > 0.0).count() - 1;
        let whence = match others {
            0 => format!("from {}", st.town_name[from]),
            1 => format!("from {} and one other town", st.town_name[from]),
            k => format!("from {} and {k} other towns", st.town_name[from]),
        };
        let quay = match (others, from == port) {
            (0, true) => "from its own quay".to_string(),
            (0, false) => format!("at {}", st.town_name[port]),
            _ => format!("most of them at {}", st.town_name[port]),
        };
        let mut ev = Event::new(
            year as f64 + 0.6,
            "emigration",
            0.5,
            format!("{} people leave the region", fmt_thousands_f0(gone)),
            format!("After a hungry year {} people {whence} take ship, {quay}. What they had goes on the passage.", fmt_thousands_f0(gone)),
        );
        ev.town = Some(port);
        ev.cell = Some(st.town_node[port]);
        // chronicle (docs/rules/chronicle.md): its own reason, so that the hunger's is
        // not written over it (that one speaks of the food in the town named, and the
        // town named here is the port, which may have eaten well)
        ev.why = crate::chronicle::why(
            P,
            "people leave the region after a hungry year",
            "people who took ship in the year",
            gone,
            0.001 * island,
            Some(island),
            format!(
                "{} of {} people left (it needs one in a thousand); they go from towns whose worst month fed less than everyone, where a port can be reached",
                fmt_thousands_f0(gone),
                fmt_thousands_f0(island)
            ),
        );
        events.push(ev);
    }
    g
}

// ---------------------------------------------------------------- migration

/// Scale the flows into each town so that the year's arrivals are at most
/// `arrivals_max` of its people. `flow[(i, j)]` is from `act[i]` to `act[j]`.
pub fn limit_arrivals(st: &State, P: &Params, act: &[usize], flow: &mut Mat) {
    let n = act.len();
    for j in 0..n {
        let mut arrivals = 0.0;
        for i in 0..n {
            arrivals += flow[(i, j)];
        }
        let room = P.people.arrivals_max * st.pop[act[j]];
        crate::caps!(MovesIn, act[j], st.pop[act[j]], arrivals, arrivals.min(room));
        if arrivals > room {
            let k = room / arrivals;
            for i in 0..n {
                flow[(i, j)] *= k;
            }
        }
    }
}

// ---------------------------------------------------------------- new towns

/// Labour at work on each cell last month: land units and works together.
/// (Between the yearly land-use update and the next month the land units are new
/// and have no labour yet; nothing here is called then.)
fn work_by_cell(st: &State) -> Vec<f64> {
    let mut work = vec![0.0; st.N];
    for u in 0..st.ex_cell.len().min(st.ex_labor.len()) {
        work[st.ex_cell[u]] += st.ex_labor[u];
    }
    for f in 0..st.F_count {
        if st.f_alive[f] {
            work[st.f_cell[f]] += st.f_labor[f];
        }
    }
    work
}

/// Each town's total of a per-cell quantity over the cells of `catch`.
fn by_town(catch: &[i64], v: &[f64], T: usize) -> Vec<f64> {
    let mut tot = vec![0.0; T];
    for (c, &i) in catch.iter().enumerate() {
        if i >= 0 {
            tot[i as usize] += v[c];
        }
    }
    tot
}

/// A site that might become a town, and what the district round it looks like.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub cell: usize,
    /// Cells that would trade through a market here.
    pub cells: usize,
    pub people: f64,
    /// Carting saved in a year, in money.
    pub saved: f64,
    /// The year's wages of the district.
    pub wages: f64,
    /// The largest share any one town would give up of its people.
    pub donor_share: f64,
    /// Towns that would give up people.
    pub donors: Vec<usize>,
    pub kind: String,
    /// The share of the district's land that is free (frontier, docs/rules/frontier.md).
    pub free: f64,
}

/// What the district is known for: the trade that takes a larger share of its
/// hands than it does on the island as a whole (each sector's `trade` on its
/// card, "coal", "iron" and "stone" in the game, or "works"), or "farm" where
/// none stands out. Services are left out: they follow people.
fn district_kind(st: &State, C: &Content, cells: &[bool]) -> String {
    // the trades in the order of the sectors that have one, from the last card
    // to the first (in the game coal, iron, stone, the order they were written
    // in until 11 December 2026), and then the works
    let mut names: Vec<&str> = Vec::new();
    for t in C.sector_trade.iter().rev().filter(|t| !t.is_empty()) {
        if !names.contains(&t.as_str()) {
            names.push(t);
        }
    }
    names.push("works");
    let n = names.len();
    let trade_of = |s: usize| names.iter().position(|t| *t == C.sector_trade[s]).map_or(0, |k| k + 1);
    // [land, each trade, works], in the district and on the island
    let (mut here, mut all) = (vec![0.0; n + 1], vec![0.0; n + 1]);
    for u in 0..st.ex_cell.len().min(st.ex_labor.len()) {
        let k = trade_of(st.ex_sector[u]);
        all[k] += st.ex_labor[u];
        if cells[st.ex_cell[u]] {
            here[k] += st.ex_labor[u];
        }
    }
    // (a content with no good of that name has no services to leave out)
    let services = C.good_index.get("services").copied();
    for f in 0..st.F_count {
        if st.f_alive[f] && Some(st.output(C, f)) != services {
            all[n] += st.f_labor[f];
            if cells[st.f_cell[f]] {
                here[n] += st.f_labor[f];
            }
        }
    }
    let (h, a): (f64, f64) = (here.iter().sum(), all.iter().sum());
    let mut best = ("farm", 1.25);
    for k in 1..=n {
        let (share, usual) = (here[k] / h.max(1e-9), all[k] / a.max(1e-9));
        if share >= 0.1 && share / usual.max(1e-9) > best.1 {
            best = (names[k - 1], share / usual.max(1e-9));
        }
    }
    best.0.to_string()
}

/// The sites worth a look this year, best first: where the most carting would be
/// saved by a market, counted on last year's roads. Nothing is changed.
pub fn candidates(st: &State, C: &Content, P: &Params) -> Vec<Candidate> {
    let pp = &P.people;
    let (H, W, N, T) = (st.world.H, st.world.W, st.N, st.T_max);
    let act: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
    let work = work_by_cell(st);
    let work_town = by_town(&st.catch, &work, T);
    // what each cell pays to cart its year's tonnage to market
    let bill: Vec<f64> = (0..N).map(|c| if st.catch[c] >= 0 && st.dcatch[c].is_finite() { st.cell_flow_year[c] * st.dcatch[c] } else { 0.0 }).collect();
    let near: Vec<f64> = ndimage::uniform_filter(&bill, H, W, 7, Mode::Constant).iter().map(|v| v * 49.0).collect();
    // Both town rules always take the centre.
    let mut ok: Vec<bool> = (0..N)
        .map(|c| {
            st.world.land[c] && st.world.terrain[c] < 3 && st.catch[c] >= 0 && st.dcatch[c].is_finite() && st.cell_K_share[c] < 0.5
        })
        .collect();
    for &i in &act {
        let (ty, tx) = ((st.town_node[i] / W) as f64, (st.town_node[i] % W) as f64);
        for c in 0..N {
            // the root of a whole number of squares, which is what `m::hypot` gives
            // of whole numbers to the bit (and a tenth of its time)
            let (dy, dx) = ((c / W) as f64 - ty, (c % W) as f64 - tx);
            ok[c] = ok[c] && (dy * dy + dx * dx).sqrt() > pp.found_spacing;
        }
    }
    // the busiest spots, a few cells apart, each settled on the best ground nearby
    let score: Vec<f64> = (0..N).map(|c| if ok[c] { -near[c] } else { 0.0 }).collect();
    let mut peaks: Vec<usize> = Vec::new();
    for &c in argsort(&score).iter() {
        if !ok[c] || near[c] <= 0.0 || peaks.len() >= 6 {
            break;
        }
        let (y, x) = ((c / W) as f64, (c % W) as f64);
        if peaks.iter().all(|&p| m::hypot((p / W) as f64 - y, (p % W) as f64 - x) > 5.0) {
            peaks.push(c);
        }
    }
    let mut out: Vec<Candidate> = Vec::new();
    for &c in &peaks {
        let (cy, cx) = ((c / W) as isize, (c % W) as isize);
        let (mut best, mut bc) = (f64::NEG_INFINITY, c);
        for dy in -2isize..=2 {
            for dx in -2isize..=2 {
                let (ny, nx) = (cy + dy, cx + dx);
                if ny >= 0 && ny < H as isize && nx >= 0 && nx < W as isize {
                    let nc = ny as usize * W + nx as usize;
                    if ok[nc] {
                        let s = near[nc] / near[c].max(1e-9) + 0.3 * bool_f(st.world.river[nc]) + 0.3 * bool_f(st.world.coast[nc])
                            - 0.2 * (st.world.terrain[nc] as f64 - 1.0);
                        if s > best {
                            best = s;
                            bc = nc;
                        }
                    }
                }
            }
        }
        if out.iter().any(|o| o.cell == bc) {
            continue;
        }
        // the district: every cell nearer to this spot than to its market
        let d = tr::distances(&st.graph, &[(bc, 0.0)]);
        let mine: Vec<bool> = (0..N).map(|k| st.catch[k] >= 0 && d[k] < st.dcatch[k]).collect();
        let (mut cells, mut saved, mut wages) = (0usize, 0.0, 0.0);
        let mut gone = vec![0.0; T];
        for k in 0..N {
            if mine[k] {
                let i = st.catch[k] as usize;
                cells += 1;
                saved += crate::carriage::freight_at(st, P, i) * st.cell_flow_year[k] * (st.dcatch[k] - d[k]);
                wages += 12.0 * work[k] * st.wbar[i];
                gone[i] += work[k];
            }
        }
        let share: Vec<f64> = (0..T).map(|i| if work_town[i] > 0.0 { gone[i] / work_town[i] } else { 0.0 }).collect();
        out.push(Candidate {
            cell: bc,
            cells,
            people: pairwise_sum(&(0..T).map(|i| share[i] * st.pop[i]).collect::<Vec<_>>()),
            saved,
            wages,
            donor_share: share.iter().cloned().fold(0.0, f64::max),
            donors: (0..T).filter(|&i| gone[i] > 0.0).collect(),
            kind: district_kind(st, C, &mine),
            free: if P.frontier.hamlets { crate::frontier::district_free(st, P, (0..N).filter(|&k| mine[k])) } else { 0.0 },
        });
    }
    out.sort_by(|a, b| b.saved.total_cmp(&a.saved));
    out
}

/// Whether a district is enough to keep a market: the safeguards every founding
/// has to pass, on the estimate and again on the real catchment.
pub fn district_ok(pp: &PeopleParams, cells: usize, people: f64, donor_share: f64) -> bool {
    cells >= pp.found_cells && people >= pp.found_people && donor_share <= pp.donor_max
}

/// `district_ok`, with the people and the donor's share a district whose land
/// is free may be founded at (frontier's hamlets, docs/rules/frontier.md).
fn district_ok_free(P: &Params, cells: usize, people: f64, donor_share: f64, free: f64) -> bool {
    let (need, donor) = crate::frontier::founding_needs(P, free);
    cells >= P.people.found_cells && people >= need && donor_share <= donor
}

/// What the cells trading through town `n` under `st.catch` hold, counted against
/// the areas the towns had before (`old`): cells, people, the largest share of
/// its people any one town gives up, and the towns that give people.
pub fn district_of(st: &State, old: &[i64], n: usize) -> (usize, f64, f64, Vec<usize>) {
    let T = st.T_max;
    let work = work_by_cell(st);
    let work_town = by_town(old, &work, T);
    let mut gone = vec![0.0; T];
    let mut cells = 0;
    for c in 0..st.N {
        if st.catch[c] == n as i64 {
            cells += 1;
            if old[c] >= 0 {
                gone[old[c] as usize] += work[c];
            }
        }
    }
    let share: Vec<f64> = (0..T).map(|i| if i != n && work_town[i] > 0.0 { gone[i] / work_town[i] } else { 0.0 }).collect();
    let people = pairwise_sum(&(0..T).map(|i| share[i] * st.pop[i]).collect::<Vec<_>>());
    (cells, people, share.iter().cloned().fold(0.0, f64::max), (0..T).filter(|&i| share[i] > 0.0).collect())
}

/// Make `cell` the node of a new town in the next free slot, with its donor's
/// prices, expected prices, wage and knowledge, and give it a name. No people
/// yet: they come with their cells in `move_with_cells`, which also sets the
/// prices of the district's own produce and its wage. Returns the town's index.
pub fn open_town(st: &mut State, C: &Content, P: &Params, cell: usize, donor: usize, year: i64) -> usize {
    let n = (0..st.T_max).filter(|&t| st.town_active[t]).count();
    let ctx = site_context(&st.world, cell);
    if st.pp_rng.is_none() {
        st.pp_rng = Some(rng::people_stream(P.seed));
    }
    let name = town_name(st.pp_rng.as_mut().unwrap(), ctx, &mut st.used_names);
    st.town_active[n] = true;
    st.town_node[n] = cell;
    st.town_name.push(name);
    st.town_founded[n] = year;
    st.town_new[n] = true;
    for g in 0..st.price.cols {
        st.price[(n, g)] = st.price[(donor, g)];
        // the port leaves the slot's expected prices as they were set in 1750, and for
        // some months a new town's land is worked for prices nobody is paying
        st.pexp[(n, g)] = st.pexp[(donor, g)];
        st.fill[(n, g)] = st.fill[(donor, g)];
    }
    // prices (docs/rules/prices.md): and the donor's anchors, as at a founding under
    // the port's rule. It also takes the carriage to the donor off what is expected
    // here; `move_with_cells` then sets every price the district has any trade in,
    // so that stands only for goods nobody here makes or asks for.
    crate::prices::found_town(st, C, P, n, donor, cell);
    st.wage[n] = st.wage[donor];
    for t in 0..st.know.cols {
        st.know[(n, t)] = st.know[(donor, t)];
    }
    st.tools_mult[n] = st.tools_mult[donor];
    st.imp_pc[n] = st.imp_pc[donor];
    // and the living its young grew up in, which its cohorts' schooling is bought with and
    // their births are read against: else it climbs from nought a tenth a year, and its
    // young are schooled as if poor and have births at their most (docs/rules/births.md)
    if donor < st.ages.ybar.len() && n < st.ages.ybar.len() {
        st.ages.ybar[n] = st.ages.ybar[donor];
    }
    n
}

/// At most one new town a year: the site where a market would save the most
/// carting, if that is worth `found_saving` of the district's wages and the
/// district passes the safeguards. Call after the year's roads are settled and
/// before `land::update_transport`.
///
/// The district is first reckoned on last year's paths. The best site that passes
/// is then tried for real: the town's node is switched on, the catchments are
/// worked out as `update_transport` will work them out, and the town stands only
/// if its real area still passes. So no town can begin with a handful of cells.
pub fn found_towns(st: &mut State, C: &Content, P: &Params, year: i64, events: &mut Vec<Event>) -> Vec<usize> {
    let pp = &P.people;
    let T = st.T_max;
    let n = (0..T).filter(|&t| st.town_active[t]).count();
    if n >= T {
        return Vec::new();
    }
    if st.pp_gave.len() != T {
        st.pp_gave = vec![-10_000; T];
    }
    // tests and scenarios: a town ordered at a given cell is founded whatever its district
    if let Some(cell) = st.pp_found_next.take() {
        let named = st.pp_found_name.take();
        if st.catch[cell] >= 0 {
            let t = open_town(st, C, P, cell, st.catch[cell] as usize, year);
            // a name given by hand takes the place of the one drawn (which is still drawn, so
            // that what follows draws as it would have)
            if let Some(name) = named {
                st.used_names.insert(name.clone());
                st.town_name[t] = name;
            }
            st.pp_gave[t] = year;
            return vec![t];
        }
    }
    let mut tried = 0;
    for cand in candidates(st, C, P) {
        #[cfg(feature = "caps-count")]
        if cand.saved >= pp.found_saving * cand.wages {
            let (need, donor) = crate::frontier::founding_needs(P, cand.free);
            let rest = cand.donors.iter().all(|&i| year - st.pp_gave[i] >= pp.donor_rest);
            crate::caps!(FoundPeople, 0, 1.0, need.max(cand.people), cand.people);
            crate::caps!(FoundRest, 0, 1.0, if rest { cand.donor_share } else { cand.donor_share.max(2.0 * donor) }, cand.donor_share.min(donor));
        }
        if cand.saved < pp.found_saving * cand.wages
            || !district_ok_free(P, cand.cells, cand.people, cand.donor_share, cand.free)
            || !cand.donors.iter().all(|&i| year - st.pp_gave[i] >= pp.donor_rest)
        {
            continue;
        }
        // try it for real (at most twice a year: each try is a full set of paths)
        tried += 1;
        if tried > 2 {
            break;
        }
        let (old, old_d) = (st.catch.clone(), st.dcatch.clone());
        let donor = old[cand.cell] as usize;
        let node_before = st.town_node[n];
        st.town_active[n] = true;
        st.town_node[n] = cand.cell;
        land::update_transport(st, C, P);
        let (cells, people, donor_share, givers) = district_of(st, &old, n);
        // frontier: the real area's free land, for the hamlet's needs (nothing while off)
        let free = if P.frontier.hamlets { crate::frontier::district_free(st, P, (0..st.N).filter(|&k| st.catch[k] == n as i64)) } else { 0.0 };
        // the caller keeps last year's areas and carting to compare against, and works the paths out again
        st.catch = old;
        st.dcatch = old_d;
        st.town_active[n] = false;
        st.town_node[n] = node_before;
        // the real area may draw on a town the estimate did not: it is owed its rest too
        if !district_ok_free(P, cells, people, donor_share, free) || !givers.iter().all(|&i| year - st.pp_gave[i] >= pp.donor_rest) {
            continue;
        }
        let rail = {
            let (W, H) = (st.world.W as isize, st.world.H as isize);
            let (cy, cx) = ((cand.cell as isize) / W, (cand.cell as isize) % W);
            (-1..=1).any(|dy| (-1..=1).any(|dx| {
                let (y, x) = (cy + dy, cx + dx);
                y >= 0 && y < H && x >= 0 && x < W && st.rail[(y * W + x) as usize] > 0
            }))
        };
        let t = open_town(st, C, P, cand.cell, donor, year);
        for &i in &givers {
            st.pp_gave[i] = year;
        }
        st.pp_gave[t] = year;
        let name = st.town_name[t].clone();
        let port = st.world.coast[cand.cell];
        let what = match (cand.kind.as_str(), port) {
            ("coal", _) => "a colliery town",
            ("iron", _) => "a mining town",
            ("stone", _) => "a quarry town",
            ("works", _) => "a town of works",
            (_, true) => "a harbour town",
            _ => "a market town",
        };
        let mut text = format!(
            "The carts from this district to {} cost a good part of what its {} people earn. {name} grows up among them as {what}, with a market of its own. Nobody moves: the district's people are counted in {name}'s market area from now on.",
            st.town_name[donor],
            fmt_thousands_f0(people)
        );
        if port && cand.kind != "farm" {
            text.push_str(" It stands on the coast, and ships call.");
        }
        if rail {
            text.push_str(" The railway passes its door.");
        }
        let mut ev = Event::new(year as f64 + 0.9, "town", 0.6, format!("{name} founded"), text);
        ev.town = Some(t);
        ev.cell = Some(cand.cell);
        events.push(ev);
        st.pp_foundings.push(Founding { town: t, year, kind: cand.kind.to_string(), port, rail, cells, people, saving: cand.saved / cand.wages.max(1e-9) });
        return vec![t];
    }
    Vec::new()
}

// ---------------------------------------------------------------- people go with their cells

/// After the catchments are worked out again: the households of every cell that
/// now trades through another town go to that town, with their cash and their
/// landlords' cash. A town founded this year gets its people this way, and with
/// them a share of the old market's stocks, its merchants' cash and their
/// measure of sales; under `shelves_go` so does any town that takes a district.
///
/// The share of a town's people on a group of cells is the share of its labour at
/// work there, so a town keeps the people whose cells it keeps.
///
/// What the district was used to goes with it: its prices (`prices_go_with_trade`),
/// the wage its people were paid and what they earned last month.
///
/// Returns each district that went from one standing town to another: the
/// giver, the taker, the people and the squares (a new town's own district is
/// told by its founding and left out), for `district_news`.
pub fn move_with_cells(st: &mut State, C: &Content, P: &Params) -> Vec<(usize, usize, f64, usize)> {
    let (N, T) = (st.N, st.T_max);
    let mut changed = Vec::new();
    let mut squares = vec![0usize; T * T];
    let work = work_by_cell(st);
    let work_town = by_town(&st.prev_catch, &work, T);
    // moved[(i, j)]: labour on cells that left town i for town j
    let mut moved = Mat::zeros(T, T);
    st.pp_moved = vec![0.0; T];
    let mut any = false;
    for c in 0..N {
        let (i, j) = (st.prev_catch[c], st.catch[c]);
        if i >= 0 && j >= 0 && i != j && work[c] > 0.0 {
            moved[(i as usize, j as usize)] += work[c];
            squares[i as usize * T + j as usize] += 1;
            any = true;
        }
    }
    if any {
        // share[(i, j)]: the part of town i's people who go to town j
        let mut share = Mat::zeros(T, T);
        for i in 0..T {
            if work_town[i] > 0.0 {
                // a town always keeps its own cell, and with it some of its people
                let leaving = pairwise_sum(moved.row(i)) / work_town[i];
                let keep = if leaving > 0.95 { 0.95 / leaving } else { 1.0 };
                for j in 0..T {
                    share[(i, j)] = keep * moved[(i, j)] / work_town[i];
                }
            }
        }
        prices_go_with_trade(st, C, P, &share);
        st.engel.meals.move_with_cells(&share);
        let (pop, hh, lord, wage) = (st.pop.clone(), st.hh_cash.clone(), st.lord_cash.clone(), st.wage.clone());
        let (merch, inv, outflow) = (st.merch_cash.clone(), st.inv.clone(), st.outflow.clone());
        let (hh_earned, lord_earned) = (st.hh_income_prev.clone(), st.lord_income_prev.clone());
        // carting (docs/rules/carting.md): carters are people, and the same share of them goes
        let carters = if st.carters.len() == T { st.carters.clone() } else { Vec::new() };
        // by the town they come to: the newcomers, and the month's wages they were earning
        let (mut came, mut earned) = (vec![0.0; T], vec![0.0; T]);
        for i in 0..T {
            for j in 0..T {
                let frac = share[(i, j)];
                if frac <= 0.0 {
                    continue;
                }
                // (the rows move below, and the people are written from them)
                let people = pop[i] * frac;
                came[j] += people;
                if !st.town_new[j] {
                    changed.push((i, j, people, squares[i * T + j]));
                }
                earned[j] += people * wage[i];
                for (v, was) in [(&mut st.hh_cash, &hh), (&mut st.lord_cash, &lord)] {
                    let cash = was[i].max(0.0) * frac;
                    v[i] -= cash;
                    v[j] += cash;
                }
                // and what they earned last month, which is what they spend out of this
                // month (not a purse: without it a new town buys next to no bread in its
                // first month, and the year goes down as a famine)
                for (v, was) in [(&mut st.hh_income_prev, &hh_earned), (&mut st.lord_income_prev, &lord_earned)] {
                    let income = was[i] * frac;
                    v[i] -= income;
                    v[j] += income;
                }
                if !carters.is_empty() {
                    st.carters[i] -= carters[i] * frac;
                    st.carters[j] += carters[i] * frac;
                }
                // a new market starts with its share of the old one's trade; an old market
                // that takes a district takes its share too, so that it opens January with
                // bread for its new people and orders for them after (docs/rules/prices.md)
                let cash = merch[i].max(0.0) * frac;
                st.merch_cash[i] -= cash;
                st.merch_cash[j] += cash;
                for g in 0..inv.cols {
                    let stock = inv[(i, g)] * frac;
                    st.inv[(i, g)] -= stock;
                    st.inv[(j, g)] += stock;
                    let sales = outflow[(i, g)] * frac;
                    st.outflow[(i, g)] -= sales;
                    st.outflow[(j, g)] += sales;
                }
            }
        }
        // ages (docs/rules/people.md): the newcomers bring their ages and schooling
        crate::ages::move_with_cells(st, P, &pop, &share);
        crate::ages::write_pop(st, P);
        // the town's wage starts the year as the average of what its old hands and its
        // new were paid (a new town has no old hands: it starts at the newcomers' wage)
        for j in 0..T {
            if came[j] > 0.0 {
                let own = if st.town_new[j] { 0.0 } else { pop[j] };
                st.wage[j] = (own * wage[j] + earned[j]) / (own + came[j]);
            }
        }
        // chronicle (docs/rules/chronicle.md): how much of each town came or went, against
        // the people it had (a new town had none: all of it came)
        for t in 0..T {
            let left = pop[t] * pairwise_sum(share.row(t));
            st.pp_moved[t] = if pop[t] > 0.0 { came[t].max(left) / pop[t] } else { bool_f(came[t] > 0.0) };
        }
    }
    st.town_new.iter_mut().for_each(|v| *v = false);
    changed
}

/// The news when a district changes its market town (`move_with_cells`): a
/// road, a canal, a quay or a new town makes another market the cheaper, and
/// the people of those squares trade there from the year's end. Nobody moves,
/// but the giver's line on every chart falls by them, so the news says so
/// where the move is a story by the chronicle's own measure: at least
/// `chronicle::REDRAWN_SHARE` of the giver's people, and a thousandth of the
/// region's (the floor the sailings' news has). One item for each pair of towns.
/// Where in its year a district's change of market is dated: at the very end of December, after
/// the last month's works (a berth finished in a month is dated at its middle, `sim::run_month`'s
/// `ports::month`, so December's at 11.5 / 12).
pub const DISTRICT_NEWS_AT: f64 = 11.9 / 12.0;

pub fn district_news(st: &State, P: &Params, year: i64, changed: &[(usize, usize, f64, usize)], events: &mut Vec<Event>) {
    let island = pairwise_sum(&st.pop);
    for &(i, j, people, squares) in changed {
        // the giver's people before the move: what it has now and what it gave
        let had = st.pop[i] + people;
        let floor = (crate::chronicle::REDRAWN_SHARE * had).max(0.001 * island);
        if had <= 0.0 || people < floor {
            continue;
        }
        let (from, to) = (&st.town_name[i], &st.town_name[j]);
        let share = people / had;
        let part = if share >= 0.45 {
            "about half".to_string()
        } else if share >= 0.3 {
            "about a third".to_string()
        } else if share >= 0.22 {
            "about a quarter".to_string()
        } else {
            fmt_pct(share, 0)
        };
        let place = if squares == 1 { "one square".to_string() } else { format!("{} squares", fmt_thousands_f0(squares as f64)) };
        let mut ev = Event::new(
            // dated at the year's end, when the squares change market: after the quay, road or canal
            // finished in the year that made the other market the cheaper, which is dated by its month
            // (at 0.9, November, it listed before the December quay that caused it, 21 December 2026)
            year as f64 + DISTRICT_NEWS_AT,
            // as much a story as a founding, which is the same act (its weight)
            "region",
            0.6,
            format!("{to} takes a district from {from}"),
            format!(
                "The cheaper way to market from {place} now runs to {to}, and their {} people buy and sell there. Nobody moves: {from}'s market area loses {part} of its people, and {to}'s grows by as many.",
                fmt_thousands_f0(people)
            ),
        );
        ev.town = Some(j);
        ev.cell = Some(st.town_node[j]);
        ev.why = crate::chronicle::why(
            P,
            "people whose squares changed their market town",
            &format!("people of {from}'s market area who now trade at {to}"),
            people,
            floor,
            Some(had),
            format!(
                "{} of {from}'s {} (it needs {} of them, and a thousandth of the region's {})",
                fmt_thousands_f0(people),
                fmt_thousands_f0(had),
                fmt_pct(crate::chronicle::REDRAWN_SHARE, 0),
                fmt_thousands_f0(island)
            ),
        );
        events.push(ev);
    }
}

/// The going price goes with the trade. A market's price for coal was made by
/// the coal it handled. When a coalfield comes over to it from another market
/// (a road was made, a town was founded) the price has to answer to the
/// newcomers too, or pits that hardly paid yesterday are offered a buyer's price
/// at the pit mouth today and want more hands than the town has: the wage in
/// Kelrigg on seed 7 went to a hundred times the island's that way in 1752.
///
/// So each market's price for each good, and the price expected there, becomes
/// the average of three, weighted by a month's trade:
///
/// - its own price, by its own turnover (a new market has none);
/// - for what the arriving land yields, the price at which its producers are no
///   better or worse off than they were (their old market's price, less what they
///   now save in carting), by the produce they bring;
/// - for what the arriving people buy, the price at which their old market can
///   still supply them (its price, plus the cart from there and the merchant's
///   handling), by what they used to ask for.
///
/// From there the market's own rule takes over. `share[(i, j)]` is the part of
/// town i's people who go to town j.
fn prices_go_with_trade(st: &mut State, C: &Content, P: &Params, share: &Mat) {
    let (T, G) = (st.T_max, C.G);
    if st.pp_dcatch_was.len() != st.N {
        return;
    }
    // per market and good: the month's trade arriving, and its worth at the price
    // it is used to and at the price expected
    let (mut trade, mut worth, mut hoped) = (Mat::zeros(T, G), Mat::zeros(T, G), Mat::zeros(T, G));
    for u in 0..st.ex_cell.len().min(st.ex_out.len()) {
        let c = st.ex_cell[u];
        let (i, j) = (st.prev_catch[c], st.catch[c]);
        if i < 0 || j < 0 || i == j || !(st.ex_out[u] > 0.0) || !st.pp_dcatch_was[c].is_finite() {
            continue;
        }
        let (i, j) = (i as usize, j as usize);
        // each output's make, and what it fetches at either market less the carting saved
        for (g, x) in crate::content::made(&C.sector_outputs[st.ex_sector[u]], st.ex_out[u]) {
            let saved = crate::carriage::freight_at(st, P, j) * C.weight[g] * (st.pp_dcatch_was[c] - st.dcatch[c]);
            trade[(j, g)] += x;
            worth[(j, g)] += x * (st.price[(i, g)] - saved);
            hoped[(j, g)] += x * (st.pexp[(i, g)] - saved);
        }
    }
    for i in 0..T {
        for j in 0..T {
            if share[(i, j)] <= 0.0 || !st.town_cost[(i, j)].is_finite() {
                continue;
            }
            for g in 0..G {
                let asked = share[(i, j)] * st.requests[(i, g)];
                // what `econ::step_month` charges a merchant to bring a unit from i to j
                let fetch = crate::carriage::freight_at(st, P, i) * C.weight[g] * st.town_cost[(i, j)] + P.handling * st.price[(i, g)];
                trade[(j, g)] += asked;
                worth[(j, g)] += asked * (st.price[(i, g)] + fetch);
                hoped[(j, g)] += asked * (st.pexp[(i, g)] + fetch);
            }
        }
    }
    for j in 0..T {
        for g in 0..G {
            if trade[(j, g)] > 0.0 {
                let own = st.outflow[(j, g)].max(0.0);
                let (lo, hi) = (crate::longrun::floor(st, P, C, g), crate::longrun::ceiling_at(st, P, C, j, g));
                let was = st.price[(j, g)];
                for (v, sum) in [(&mut st.price, &worth), (&mut st.pexp, &hoped)] {
                    let mean = (own * v[(j, g)] + sum[(j, g)]) / (own + trade[(j, g)]);
                    v[(j, g)] = mean.clamp(lo, hi);
                    crate::caps!(DistrictPrice, g, 1.0, mean, v[(j, g)]);
                }
                // prices (docs/rules/prices.md): the merchants' anchor goes the same way
                crate::prices::anchor_follows(st, C, P, j, g, was);
            }
        }
    }
}
