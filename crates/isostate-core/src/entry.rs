//! Entry's weighing made sparse (docs/rules/works.md, "How it works").
//!
//! Each year every town weighs every method it knows for a new works
//! (`firms::entry`). The full weighing draws the method's candidate sites,
//! sizes the works, and works out its return on every site, through tables of
//! every site by every good. At 300 goods and 1,200 methods that was half the
//! year, though in a town most methods could not pay on any site.
//!
//! This weighing chooses exactly what the full one chooses, to the bit, with
//! four changes in how it gets there:
//!
//! - **The draw stays, made cheaply.** The candidate sites are drawn from the
//!   firms' random stream, and how many numbers a draw takes depends on the
//!   sites' weights. A method passed over without its draw would move every
//!   later draw and the game with it, so every method's draw is made as
//!   before. Most methods have no works near the town; their weights are the
//!   same to the bit, so they are worked out once a town (`rng::Drawn`), and
//!   a method no works of which has stood since the counts of works near were
//!   made is known to be one without reading them (`counted_methods`).
//! - **A bound first.** Before any site is weighed, the best return the method
//!   could make on any site of the town is bounded from above: the output at
//!   the town's price, every input at its cheapest delivered price on any of
//!   the town's sites, the works as productive as the best site allows, the
//!   cheapest rent. Where even that is below the hurdle, no site can pass it,
//!   and the method is passed over (after its draw). The bound keeps a margin
//!   of a part in a thousand million for rounding, so it never refuses what
//!   the full weighing would propose.
//! - **Only the goods a method uses.** Where the bound leaves a method in, its
//!   return on each site is worked out over its own inputs, not all goods
//!   (`rois`), with the same sums in the same order, and so the same numbers.
//! - **The best site's sums alone.** A method that passes the hurdle keeps the
//!   full sums (every good) of its best site only, for the record of why its
//!   works stands: a site's sums do not depend on the others', except where
//!   the tasks' machines price their plant at the sites' mean hands, and such
//!   a method is weighed in full as before.
//!
//! The full weighing (`firms::proposals_full`) stays as the definition. With
//! `ISOSTATE_ENTRY_CHECK` set in the environment (or `set_check(true)` on the
//! thread), every entry runs both and stops the run where they differ in any
//! proposal, any return, or the state of the random stream (tests/entry_sparse.rs).

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use isostate_globe::m;

use crate::content::{Content, revenue};
use crate::econ::unit_factors;
use crate::firms::{self, Proposal};
use crate::mat::Mat;
use crate::params::Params;
use crate::rng::{Drawn, Rng, choice_without_replacement};
use crate::state::State;
use crate::util::argmax;
use crate::works;

/// What entry did with the towns' methods, summed over the calls since the
/// last `take_counts`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counts {
    /// A town and a method it knows, with sites to draw from: the draws made.
    pub drawn: u64,
    /// Of those, passed over by the bound.
    pub bounded: u64,
    /// No site with room for the works.
    pub no_room: u64,
    /// Weighed site by site on the method's own goods.
    pub weighed: u64,
    /// Proposed: a site passed the hurdle.
    pub proposed: u64,
}

thread_local! {
    static CHECK: Cell<bool> = Cell::new(std::env::var("ISOSTATE_ENTRY_CHECK").is_ok_and(|v| !v.is_empty() && v != "0"));
    static COUNTS: Cell<Counts> = Cell::new(Counts::default());
}

/// Every entry on this thread from now runs the full weighing beside the
/// sparse one and stops where they differ (`ISOSTATE_ENTRY_CHECK` sets it for
/// a whole run).
pub fn set_check(on: bool) {
    CHECK.set(on);
}

pub fn checking() -> bool {
    CHECK.get()
}

/// The counts since the last call, and nought again.
pub fn take_counts() -> Counts {
    COUNTS.replace(Counts::default())
}

/// With `ISOSTATE_ENTRY_COUNTS` set in the environment, one line to stderr
/// for each call of entry with what it did (`Counts`), read by nothing in a run.
pub(crate) fn print_counts(year: i64) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var("ISOSTATE_ENTRY_COUNTS").is_ok_and(|v| !v.is_empty() && v != "0")) {
        let c = take_counts();
        eprintln!("entry {year}: drawn {}, bounded {}, no room {}, weighed {}, proposed {}", c.drawn, c.bounded, c.no_room, c.weighed, c.proposed);
    }
}

/// What the weighing needs of method m, read from the content once a call.
#[derive(Clone)]
struct Row {
    /// Its inputs a unit and its plant a unit of capacity, good by good, in
    /// the goods' order, leaving out the goods it does not use.
    inputs: Vec<(usize, f64)>,
    caps: Vec<(usize, f64)>,
    bulkiest: Option<usize>,
    /// Some share of its labour is in the tasks' classes (`tasks::adjust`
    /// may change its hands and add machines): never bounded, weighed in full.
    tasks: bool,
    /// Its inputs, heat, labour and outputs are none of them below nothing,
    /// as the bound's reasoning takes them.
    plain: bool,
}

impl Row {
    fn new(C: &Content, m: usize) -> Row {
        let inputs: Vec<(usize, f64)> = (0..C.G).filter(|&g| C.m_in[(m, g)] != 0.0).map(|g| (g, C.m_in[(m, g)])).collect();
        let caps = (0..C.G).filter(|&g| C.m_cap[(m, g)] != 0.0).map(|g| (g, C.m_cap[(m, g)])).collect();
        let tasks = C.tasks.method.get(m).is_some_and(|sh| sh.iter().any(|&s| s != 0.0));
        let plain = inputs.iter().all(|&(_, v)| v > 0.0)
            && C.m_heat[m] >= 0.0
            && C.m_labor[m] >= 0.0
            && C.method_outputs[m].iter().all(|&(g, y)| y >= 0.0 && C.weight[g] >= 0.0);
        Row { inputs, caps, bulkiest: firms::bulkiest_input(C, m), tasks, plain }
    }
}

/// One town's sites, shared by every method it weighs.
struct Town {
    i: usize,
    cells: Vec<usize>,
    /// The draw's shares for a method with no works near any site.
    drawn: Option<Drawn>,
    /// Each good's cheapest delivered price on any site (NaN until asked).
    pin_low: Vec<f64>,
    rent_low: f64,
    /// No site is nearer than the town itself, so carriage and the walk to
    /// work only ever add to a site's costs.
    near_ok: bool,
    cheapest: BTreeMap<usize, Vec<usize>>,
    /// The price of heat on a site (the fuels' mix at their delivered
    /// prices there), the same for every method that burns.
    hunit: HashMap<usize, f64>,
    /// Each good's price and the hands' wage as a plan reads what it buys:
    /// the month's, as the month's line costs a run (docs/rules/prices.md).
    flow: Vec<f64>,
    wage: f64,
}

impl Town {
    fn new(st: &State, C: &Content, P: &Params, i: usize, pbar: &Mat, wbar: &[f64]) -> Town {
        let cells = firms::standable_cells(st, i);
        let rent_low = cells.iter().map(|&c| st.land_rent_only[c]).fold(f64::INFINITY, f64::min);
        let near_ok = cells.iter().all(|&c| st.dcatch[c] >= 0.0);
        let _ = P;
        // (as `firms::evaluate_sites` reads them: the year's)
        let flow = pbar.row(i).to_vec();
        let wage = wbar.get(i).copied().filter(|w| w.is_finite() && *w > 0.0).unwrap_or(st.wage[i]);
        Town { i, cells, drawn: None, pin_low: vec![f64::NAN; C.G], rent_low, near_ok, cheapest: BTreeMap::new(), hunit: HashMap::new(), flow, wage }
    }

    /// Whether any works of method m stands near any site (its weights are
    /// then its own), and the most of them near one site. `counted`: whether
    /// any works of the method could have been counted in `same_counts`
    /// (`counted_methods`); where none could, its row is nought throughout.
    fn near(&self, st: &State, m: usize, counted: bool) -> (bool, f64) {
        if !counted && !checking() {
            return (false, 0.0);
        }
        // (the counts are kept by row: `get` reads what the whole matrix held, nought
        // where no works of the method counts in a row)
        let sc = &st.same_counts;
        // a number is other than nought where any bit but its sign is set
        let mut bits = 0u64;
        for &c in &self.cells {
            bits |= sc.get(m, c).to_bits();
        }
        if bits & !(1u64 << 63) == 0 {
            return (false, 0.0);
        }
        assert!(counted, "same_counts holds works of method {m} near a town's sites, though no works of it stood since it was counted");
        (true, self.cells.iter().fold(0.0f64, |most, &c| most.max(sc.get(m, c))))
    }

    fn drawn(&mut self, st: &State) -> &Drawn {
        self.drawn.get_or_insert_with(|| Drawn::new(firms::site_shares(&firms::site_weights(st, &self.cells, None))))
    }

    /// Good g's cheapest delivered price on any site, as `evaluate_sites` prices it.
    fn pin_low(&mut self, st: &State, g: usize) -> f64 {
        if self.pin_low[g].is_nan() {
            let p = self.flow[g];
            let row = st.delta.row(g);
            self.pin_low[g] = self.cells.iter().map(|&c| (p + row[c]).max(0.25 * p)).fold(f64::INFINITY, f64::min);
        }
        self.pin_low[g]
    }

    fn cheapest(&mut self, st: &State, g: usize) -> &[usize] {
        let cells = &self.cells;
        self.cheapest.entry(g).or_insert_with(|| firms::cheapest_cells(st, g, cells))
    }
}

/// Whether each method could have works counted in `same_counts`: some works
/// of it stands, or closed in `year` or the year before. `same_counts` is made
/// once a year (`firms::update_productivity`), at the latest the year before
/// entry (the year's end before a year of entry by month), from the works
/// standing then; each of those still stands or has closed since, and a works
/// never changes its method. So a method with none has a row of noughts.
fn counted_methods(st: &State, C: &Content, year: i64) -> Vec<bool> {
    let mut counted = vec![false; C.M];
    for f in 0..st.F_count {
        if st.f_alive[f] || st.f_died[f] >= year - 1 {
            counted[st.method(f)] = true;
        }
    }
    counted
}

/// Every town's proposals in `year`, as `firms::proposals_full` makes them,
/// and drawing the same numbers from `rng`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn proposals(st: &State, C: &Content, P: &Params, rng: &mut Rng, year: i64, pbar: &Mat, wbar: &[f64], due: &dyn Fn(usize) -> bool) -> Vec<Proposal> {
    let check = checking();
    let care = crate::care::method(C);
    let counted = counted_methods(st, C, year);
    let mut rows: Vec<Option<Row>> = vec![None; C.M];
    let mut n = Counts::default();
    let mut out = Vec::new();
    for i in 0..st.T_max {
        if !st.town_active[i] || !due(i) {
            continue;
        }
        let mut town: Option<Town> = None;
        for m in 0..C.M {
            if !(st.know[(i, m)] > 0.02) {
                continue;
            }
            // TOWN-FLOW-HAND: a method turned off here by hand (edits.rs; none in a run with no such edit)
            if crate::edits::forbidden(st, i, m) {
                continue;
            }
            // prices (docs/rules/prices.md): nor one that needs a good with no price here
            if !crate::prices::can_source(st, C, i, m) {
                continue;
            }
            let town = town.get_or_insert_with(|| Town::new(st, C, P, i, pbar, wbar));
            if town.cells.is_empty() {
                continue;
            }
            n.drawn += 1;
            // the draw, as `candidate_cells` makes it
            let (near, most) = town.near(st, m, counted[m]);
            let k = P.candidates.min(town.cells.len());
            crate::caps!(Candidates, m, 1.0, town.cells.len(), k);
            let picked = if near {
                choice_without_replacement(rng, k, &firms::site_shares(&firms::site_weights(st, &town.cells, Some(m))))
            } else {
                town.drawn(st).choose(rng, k)
            };
            let row = rows[m].get_or_insert_with(|| Row::new(C, m));
            let K = works::entry_K(st, C, P, i, m);
            let need = crate::plans::hurdle(P);
            let bounded = !could_pay(st, C, P, town, row, care, m, K, need, most, pbar);
            if bounded && !check {
                n.bounded += 1;
                continue;
            }
            let mut chosen: BTreeSet<usize> = picked.into_iter().map(|j| town.cells[j]).collect();
            if let Some(g) = row.bulkiest {
                chosen.extend(town.cheapest(st, g).iter().copied());
            }
            let cells = works::sites_with_room(st, C, P, i, m, K, chosen.into_iter().collect());
            if cells.is_empty() {
                if bounded {
                    n.bounded += 1;
                } else {
                    n.no_room += 1;
                }
                continue;
            }
            if bounded {
                // the check: the full weighing would not have proposed it
                let ev = firms::evaluate_sites(st, C, P, i, m, &cells, K, pbar, wbar);
                let j = argmax(&ev.roi);
                assert!(!(ev.roi[j] > need), "entry's bound passed over {} in town {i}, which returns {} against a hurdle of {need}", C.method_name[m], ev.roi[j]);
                n.bounded += 1;
                continue;
            }
            n.weighed += 1;
            let Some((roi, weighed)) = rois(st, C, P, town, row, care, m, &cells, K, pbar, wbar, need) else {
                if check {
                    // the check: the full weighing would not have proposed it
                    let full = firms::evaluate_sites(st, C, P, i, m, &cells, K, pbar, wbar).roi;
                    let j = argmax(&full);
                    assert!(!(full[j] > need), "the sites' bound passed over {} in town {i}, which returns {} against a hurdle of {need}", C.method_name[m], full[j]);
                }
                continue;
            };
            if check {
                // the check: the full weighing takes the same site at the same return
                let full = firms::evaluate_sites(st, C, P, i, m, &cells, K, pbar, wbar).roi;
                let (j, k) = (argmax(&full), argmax(&roi));
                let same = roi.len() == full.len() && j == k && roi[k].to_bits() == full[j].to_bits();
                assert!(same, "entry's best site for {} in town {i} differs from the full weighing's: site {k} at {} against site {j} at {}", C.method_name[m], roi[k], full[j]);
            }
            let j = argmax(&roi);
            if !(roi[j] > need) {
                continue;
            }
            n.proposed += 1;
            crate::plans::note(st, C, P, crate::plans::Kind::New, year, i, m, K, roi[j], pbar);
            // the sums kept for the works' record: where its sites are weighed
            // each on its own (no machines of the tasks, whose plant is priced
            // at the sites' mean hands), those on the best site alone
            let alone = !(row.tasks && crate::tasks::at_target(st, C, P, i, m).is_some());
            if alone {
                let ev = firms::evaluate_sites(st, C, P, i, m, &cells[j..=j], K, pbar, wbar);
                if check {
                    let full = firms::evaluate_sites(st, C, P, i, m, &cells, K, pbar, wbar);
                    assert!(same_sums(&ev, 0, &full, j), "entry's sums on the best site of {} in town {i} differ from the full weighing's", C.method_name[m]);
                }
                out.push(Proposal { roi: roi[j], i, m, cells, ev, j, at: 0, K });
            } else {
                // (the full weighing `rois` made, where it made one: the same sums)
                let ev = weighed.unwrap_or_else(|| firms::evaluate_sites(st, C, P, i, m, &cells, K, pbar, wbar));
                out.push(Proposal { roi: ev.roi[j], i, m, cells, ev, j, at: j, K });
            }
        }
    }
    COUNTS.set({
        let mut c = COUNTS.get();
        c.drawn += n.drawn;
        c.bounded += n.bounded;
        c.no_room += n.no_room;
        c.weighed += n.weighed;
        c.proposed += n.proposed;
        c
    });
    out
}

/// Whether method m could return more than `need` on any of the town's sites:
/// false only where the best it could do, every cost at its least on any
/// site, falls short (by more than rounding could explain). `most` is the
/// most works of method m near any site (`same_counts`).
#[allow(clippy::too_many_arguments)]
fn could_pay(st: &State, C: &Content, P: &Params, town: &mut Town, row: &Row, care: Option<usize>, m: usize, K: f64, need: f64, most: f64, pbar: &Mat) -> bool {
    let i = town.i;
    let scale = crate::city::scale(st, i);
    // where the bound's reasoning does not hold, the method is weighed in full
    if !(need >= 0.0)
        || row.tasks
        || !row.plain
        || !town.near_ok
        || !(K > 0.0)
        || !(P.agglo_same >= 0.0)
        || !(P.works.walk >= 0.0)
        || !(st.method_A[m] > 0.0)
        || scale.is_some_and(|s| !(s > 0.0))
        || !(town.wage >= 0.0)
        || !(crate::carriage::freight_at(st, P, i) >= 0.0)
    {
        return true;
    }
    // the most productive any site makes it: where most works of its own stand near
    let agglo = 1.0 + P.agglo_same * m::ln_1p(most.max(0.0));
    let mut prod = st.method_A[m] * (0.5 + 0.5 * st.know[(i, m)]) * agglo;
    if let Some(s) = scale {
        prod *= s;
    }
    if !(prod > 0.0 && prod.is_finite()) {
        return true;
    }
    // inputs, heat and hands a unit are least where it is most productive; the
    // walk to work only adds hands
    let (f, h, l) = unit_factors(C, care, m, K, prod);
    let mut inputs = 0.0;
    for &(g, v) in &row.inputs {
        inputs += v * f * town.pin_low(st, g);
    }
    let mut hunit = 0.0;
    if h > 0.0 {
        // the fuel mix's price of heat is a mean of the fuels' prices: no less than the cheapest
        if C.fuel_goods.is_empty() || C.fuel_goods.iter().any(|&g| !(C.heat[g] > 0.0)) {
            return true;
        }
        hunit = f64::INFINITY;
        for &g in &C.fuel_goods {
            hunit = hunit.min(town.pin_low(st, g) / C.heat[g]);
        }
    }
    // the most its good could fetch: where the line prices it, the most the
    // price its works would leave could be (`line::Line::most`), and it sells
    // no more than it makes; else the town's price, as `firms::site_return` reads it
    let outs = &C.method_outputs[m];
    let top = |g: usize| match outs[..] {
        [(o, _)] if o == g => st.line.most(i, g, &st.line.orders_at(i, g)).unwrap_or(town.flow[g]),
        _ => town.flow[g],
    };
    if outs.iter().any(|&(g, _)| !(top(g) >= town.flow[g]) && top(g).is_finite()) {
        return true;
    }
    let rev = revenue(outs, top);
    let pout = rev - works::entry_spread(P, rev);
    let costs = inputs + h * hunit + l * town.wage;
    let margin = pout - inputs - h * hunit - l * town.wage;
    let foot = works::land_take(C, P, m, K);
    if !(foot >= 0.0) {
        return true;
    }
    let rent = 0.01f64.max(1.25 * town.rent_low * foot);
    // (its plant reckoned as `firms::site_return` reckons it, on the least its run could cost)
    let cap = firms::plant_worth(K * row.caps.iter().fold(0.0, |s, &(g, v)| s + v * pbar[(i, g)]), K * costs);
    let best = firms::site_roi(K, 1.0, margin.max(0.0), rent, cap);
    let slack = 1e-9 * 12.0 * (K * (pout.abs() + costs) + rent) / cap.max(1e-9) + 1e-12;
    !(best + slack < need)
}

/// The returns of method m on `cells`, as `evaluate_sites(..).roi` has the
/// best site's: worked out over the goods the method uses, the same sums in
/// the same order, so the same number to the bit (a good it does not use adds
/// nothing to a sum); every other site's return is given as less than
/// nothing, the line being read for as few sites as settle which is best
/// (`firms::best_site`). A method whose hands the tasks' machines change is
/// weighed by `firms::evaluate_sites_over`, and that weighing is given back
/// with its returns. None where no site returns more than `need`.
#[allow(clippy::too_many_arguments)]
fn rois(st: &State, C: &Content, P: &Params, town: &mut Town, row: &Row, care: Option<usize>, m: usize, cells: &[usize], K: f64, pbar: &Mat, wbar: &[f64], need: f64) -> Option<(Vec<f64>, Option<firms::SiteEval>)> {
    let i = town.i;
    if row.tasks && crate::tasks::at_target(st, C, P, i, m).is_some() {
        let ev = firms::evaluate_sites_over(st, C, P, i, m, cells, K, pbar, wbar, need)?;
        return Some((ev.roi.clone(), Some(ev)));
    }
    let A = st.method_A[m];
    let k = st.know[(i, m)];
    let scale = crate::city::scale(st, i);
    let mut f = Vec::with_capacity(cells.len());
    let mut h = Vec::with_capacity(cells.len());
    let mut l = Vec::with_capacity(cells.len());
    // a site with no works of the method near: the same sums on every such site
    let mut alone: Option<(f64, f64, f64)> = None;
    for &c in cells {
        let near = st.same_counts[(m, c)];
        let factors = |near: f64| {
            let agglo = 1.0 + P.agglo_same * m::ln_1p(near);
            let mut prod = A * (0.5 + 0.5 * k) * agglo;
            if let Some(s) = scale {
                prod *= s;
            }
            unit_factors(C, care, m, K, prod)
        };
        let (fj, hj, lj) = if near.to_bits() == 0 { *alone.get_or_insert_with(|| factors(0.0)) } else { factors(near) };
        f.push(fj);
        h.push(hj);
        l.push(lj);
    }
    works::walk_to_work(st, P, cells, &mut l);
    let fuels = &C.fuel_goods;
    // a method that burns nothing: its heat costs nothing a unit, whatever the
    // fuels' price, as long as that price is a number
    let flow = &town.flow;
    let no_heat = C.m_heat[m] == 0.0 && P.heat_theta > 0.0 && fuels.iter().all(|&g| flow[g] > 0.0 && flow[g].is_finite() && C.heat[g] > 0.0 && C.heat[g].is_finite());
    let heat_f: Vec<f64> = fuels.iter().map(|&g| C.heat[g]).collect();
    let had = crate::line::fuels_had(st, C, i);
    let mut share = vec![0.0; fuels.len()];
    let mut fp = vec![0.0; fuels.len()];
    let wage = town.wage;
    let foot = works::land_take(C, P, m, K);
    let cap_cost = K * row.caps.iter().fold(0.0, |s, &(g, v)| s + v * pbar[(i, g)]);
    let pin = |g: usize, c: usize| (flow[g] + st.delta[(g, c)]).max(0.25 * flow[g]);
    // each site's run and rent, then the bound, then the line read site by site
    let sums: Vec<(f64, f64)> = cells
        .iter()
        .enumerate()
        .map(|(j, &c)| {
            let hunit = if no_heat {
                1.0
            } else {
                *town.hunit.entry(c).or_insert_with(|| {
                    for (x, &g) in fp.iter_mut().zip(fuels) {
                        *x = if crate::prices::has_price(st, i, g) { pin(g, c) } else { f64::INFINITY };
                    }
                    crate::econ::heat_mix_had(&fp, &heat_f, P.heat_theta, &had, &mut share)
                })
            };
            let mut in_cost = 0.0;
            for &(g, v) in &row.inputs {
                in_cost += v * f[j] * pin(g, c);
            }
            let heat_cost = h[j] * hunit;
            let labor_cost = l[j] * wage;
            let rent_bid = 0.01f64.max(1.25 * st.land_rent_only[c] * foot);
            (in_cost + heat_cost + labor_cost, rent_bid)
        })
        .collect();
    let site = |j: usize| (cells[j], sums[j].0, sums[j].1);
    let mut weigh = |j: usize| -> firms::Six {
        let c = cells[j];
        let cart = |g: usize| crate::carriage::freight_at(st, P, i) * C.weight[g] * st.dcatch[c];
        firms::site_return(st, C, P, i, m, K, sums[j].0, &cart, sums[j].1, cap_cost, &|g| flow[g])
    };
    let (j, six) = firms::best_site(st, C, P, i, m, K, cells.len(), &site, cap_cost, need, &mut weigh)?;
    let mut roi = vec![f64::NEG_INFINITY; cells.len()];
    roi[j] = six.0;
    Some((roi, None))
}

/// Whether `a`'s sums on site `ja` are `b`'s on site `jb`, to the bit.
fn same_sums(a: &firms::SiteEval, ja: usize, b: &firms::SiteEval, jb: usize) -> bool {
    let eq = |x: f64, y: f64| x.to_bits() == y.to_bits();
    let row = |e: &firms::SiteEval, j: usize| -> Vec<u64> { (0..e.a.cols).flat_map(|g| [e.a[(j, g)].to_bits(), e.pin[(j, g)].to_bits()]).collect() };
    eq(a.roi[ja], b.roi[jb])
        && eq(a.margin[ja], b.margin[jb])
        && eq(a.pout[ja], b.pout[jb])
        && eq(a.h[ja], b.h[jb])
        && eq(a.hunit[ja], b.hunit[jb])
        && eq(a.l[ja], b.l[jb])
        && eq(a.rent_bid[ja], b.rent_bid[jb])
        && eq(a.cap_cost, b.cap_cost)
        && eq(a.agglo[ja], b.agglo[jb])
        && eq(a.in_cost[ja], b.in_cost[jb])
        && eq(a.heat_cost[ja], b.heat_cost[jb])
        && eq(a.labor_cost[ja], b.labor_cost[jb])
        && eq(a.machines, b.machines)
        && row(a, ja) == row(b, jb)
}

fn check_stream(full: &Rng, sparse: &Rng, year: i64) {
    // Pcg64's Debug hides the state even when one weighing drew more sites.
    assert!(full == sparse, "{year}: entry's sparse weighing left the firms' stream elsewhere than the full one");
}

/// The check (`ISOSTATE_ENTRY_CHECK`): the full weighing on a copy of the
/// random stream, then the sparse one on the stream itself; the run stops
/// where their proposals or the streams differ.
#[allow(clippy::too_many_arguments)]
pub(crate) fn checked(st: &State, C: &Content, P: &Params, rng: &mut Rng, year: i64, pbar: &Mat, wbar: &[f64], due: &dyn Fn(usize) -> bool) -> Vec<Proposal> {
    let mut copy = rng.clone();
    let full = firms::proposals_full(st, C, P, &mut copy, pbar, wbar, due);
    let sparse = proposals(st, C, P, rng, year, pbar, wbar, due);
    check_stream(&copy, rng, year);
    assert_eq!(full.len(), sparse.len(), "entry's sparse weighing made {} proposals where the full one made {}", sparse.len(), full.len());
    for (a, b) in full.iter().zip(&sparse) {
        let same = a.i == b.i && a.m == b.m && a.j == b.j && a.cells == b.cells && a.roi.to_bits() == b.roi.to_bits() && a.K.to_bits() == b.K.to_bits() && same_sums(&a.ev, a.at, &b.ev, b.at);
        assert!(same, "entry's sparse weighing proposed {} in town {} where the full one proposed {} in town {}", C.method_name[b.m], b.i, C.method_name[a.m], a.i);
    }
    sparse
}

#[cfg(test)]
mod tests {
    #[test]
    #[should_panic(expected = "1901: entry's sparse weighing left the firms' stream elsewhere")]
    fn the_check_detects_an_extra_draw() {
        let full = crate::rng::make_rngs(7).firms;
        let mut sparse = full.clone();
        crate::rng::random(&mut sparse);
        super::check_stream(&full, &sparse, 1901);
    }
}
