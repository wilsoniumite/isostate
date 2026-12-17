//! Yearly spatial update: transport, catchments, delivered prices and land use.
//!
//! Land goes to whoever bids the most rent for it. For land-based sectors the bid
//! is the Cobb-Douglas land rent a cell would earn at the town's prices and wage,
//! after carting costs. Industry and towns outbid farms near markets; farms push
//! outward; forests survive where nobody can pay for the land.

use isostate_globe::m;
use crate::content::Content;
use crate::econ::sector_tfp;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::State;
use crate::transport as tr;
use crate::util::{argsort, bool_f, pairwise_sum};

pub const USE_SEA: u8 = 0;
pub const USE_WILD: u8 = 1;
pub const USE_SECTOR0: u8 = 2;

/// The land uses a cell may have (`State::land_use`), numbered from the
/// content's sectors: sea 0, wild 1, then each sector in the content's order
/// from `USE_SECTOR0`, then works, town ground and derelict ground. The game's
/// seven sectors put works at 9, town ground at 10 and derelict ground at 11,
/// as they were written by hand until 10 December 2026; a world with another
/// count of sectors numbers its last three on from its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uses {
    pub industry: u8,
    pub urban: u8,
    pub derelict: u8,
    /// Each use's name, by its number: "sea", "wild", the sectors' names,
    /// "industry", "urban", "derelict" (the record's `uses`).
    pub names: Vec<String>,
    /// What a reader calls a square of each use, by its number: the map's own
    /// below (`OWN_WORDS`), each sector's from its card (`square`).
    pub square: Vec<String>,
    /// What a district of each use is called when a line serves it: "works"
    /// for the works, each sector's from its card (`district`), "district"
    /// for the rest.
    pub district: Vec<String>,
}

/// The map's own uses, their words for a square and for a district served:
/// sea and wild land before the sectors, then works, town and derelict ground.
const OWN_WORDS: [(&str, &str); 5] = [("sea", "district"), ("wild land", "district"), ("works", "works"), ("town", "district"), ("derelict ground", "district")];

impl Uses {
    pub fn of(C: &Content) -> Uses {
        let industry = USE_SECTOR0 + u8::try_from(C.NS).ok().filter(|&n| n <= 250).expect("at most 250 land sectors");
        let mut names = vec!["sea".to_string(), "wild".to_string()];
        names.extend(C.sector_name.iter().cloned());
        names.extend(["industry", "urban", "derelict"].map(String::from));
        // the map's own two first, the sectors' cards, then the map's own three
        let words = |sector: &[String], pick: fn(&(&str, &str)) -> String| -> Vec<String> {
            let mut v: Vec<String> = OWN_WORDS[..2].iter().map(pick).collect();
            v.extend(sector.iter().cloned());
            v.extend(OWN_WORDS[2..].iter().map(pick));
            v
        };
        let square = words(&C.sector_square, |w| w.0.to_string());
        let district = words(&C.sector_district, |w| w.1.to_string());
        Uses { industry, urban: industry + 1, derelict: industry + 2, names, square, district }
    }

    /// The name of use `u`, if a use has that number.
    pub fn name(&self, u: u8) -> Option<&str> {
        self.names.get(u as usize).map(String::as_str)
    }

    /// The sector whose land use `u` is, if it is a sector's.
    pub fn sector(&self, u: u8) -> Option<usize> {
        (u >= USE_SECTOR0 && u < self.industry).then(|| (u - USE_SECTOR0) as usize)
    }
}

/// Whether use `u` is the land of a sector whose card says `mine`: ground no
/// town spreads over (until 10 December 2026, the uses of sectors 5 and 6).
pub fn mine_use(C: &Content, u: u8) -> bool {
    u >= USE_SECTOR0 && C.sector_mine.get((u - USE_SECTOR0) as usize).copied().unwrap_or(false)
}

/// Rebuild the cost graph, the shortest paths from every town, catchments and
/// town-to-town costs.
///
/// Python ends this function with `delta_fields`, but every caller (`init_state`
/// and `yearly`) recomputes the delta fields before anything reads them, so that
/// pass (one Dijkstra per good) is left to the callers here.
pub fn update_transport(st: &mut State, _C: &Content, _P: &Params) {
    // the turn timed (`turn_times`, off unless asked): every call of the year
    let _timed = crate::turn_times::timer(crate::turn_times::Step::Transport);
    let N = st.N;
    let T = st.T_max;
    let mut port = vec![false; N];
    for i in 0..T {
        if st.town_active[i] {
            let n = st.town_node[i];
            port[n] = st.world.coast[n];
            // land: a town on a lake's shore has a harbour on the lake
            if let Some(lf) = &st.world.landform {
                port[n] = port[n] || lf.shore[n];
            }
        }
    }
    // the lorry (docs/rules/lorry.md): a land square cheaper where lorries run
    let mult = crate::lorry::road_mult(st, _P);
    // haulage (docs/rules/haulage.md): from 1901 the railway a layer of its own, with a station's charge
    let mut graph = crate::haulage::build_graph(st, _P, &port, &mult);
    // ports (docs/rules/ports.md): each shore edge costs its berth's charge of the year
    crate::ports::charges(st, _P, &mut graph);
    // canals (docs/rules/canals.md): the canals open so far, as a layer of water over the cells
    crate::canals::float(st, _P, &mut graph);
    // roads (docs/probes/dx-roads.md): a trust's road costs its toll to pass
    crate::roads::tolls(st, _P, &mut graph);
    // crossings (docs/rules/crossings.md): a way over water with no bridge costs a ford or a ferry
    crate::crossings::charges(st, _P, &mut graph);
    let first = (0..T).find(|&i| st.town_active[i]).expect("no active town");
    let nodes: Vec<usize> = (0..T).map(|i| if st.town_active[i] { st.town_node[i] } else { st.town_node[first] }).collect();
    let (dist, pred, settle, by) = tr::town_paths_by(&graph, &nodes, &st.town_active);
    let (catch, dmin) = tr::catchments(&dist, &st.town_active, &st.world.land);
    let mut tc = Mat::filled(T, T, f64::INFINITY);
    for i in 0..T {
        for j in 0..T {
            if st.town_active[i] && st.town_active[j] {
                tc[(i, j)] = dist[(i, nodes[j])];
            }
        }
    }
    st.graph = graph;
    st.dist = dist;
    st.pred = pred;
    st.settle = settle;
    st.hl.by = by;
    st.catch = catch;
    st.dcatch = dmin;
    st.town_cost = tc;
}

/// Delivered price of each good at each cell relative to its town price.
///
/// A cell next to a colliery gets coal cheaper than the town price; a cell far
/// out pays carting from town. One shortest-path pass per good, from a virtual
/// source joined to every producing cell.
pub fn delta_fields(st: &mut State, C: &Content, P: &Params) {
    let (G, N) = (C.G, st.N);
    let d = &st.dcatch;
    let mut delta = Mat::zeros(G, N);
    let mut is_src = vec![false; N];
    // tree: with the overlay laid, the pass is run only for the goods some works
    // buys to work with (an input or a fuel). Nothing reads the others' fields,
    // and they are left at the price of carting from the market
    let read = crate::tree::delivered_goods(C);
    for g in 0..G {
        is_src.iter_mut().for_each(|x| *x = false);
        let mut any = false;
        for (u, &s) in st.ex_sector.iter().enumerate() {
            if C.sector_makes(s, g) {
                is_src[st.ex_cell[u]] = true;
                any = true;
            }
        }
        for f in 0..st.F_count {
            if st.f_alive[f] && C.method_makes(st.f_method[f], g) && st.f_K[f] > 0.0 {
                is_src[st.f_cell[f]] = true;
                any = true;
            }
        }
        let mut base: Vec<f64> = d.iter().map(|&x| if x.is_finite() { x } else { 1e6 }).collect();
        if any && read[g] {
            // np.unique: ascending cells; only cells with a market
            let s: Vec<usize> = (0..N).filter(|&c| is_src[c] && d[c].is_finite()).collect();
            if !s.is_empty() {
                let offsets: Vec<f64> = s.iter().map(|&c| -d[c]).collect();
                let E = tr::multi_source_field(&st.graph, &s, &offsets);
                for c in 0..N {
                    let e = if E[c].is_finite() { E[c] } else { 1e6 };
                    base[c] = base[c].min(e);
                }
            }
        }
        let k = crate::longrun::freight(st, P) * C.weight[g];
        for c in 0..N {
            // carriage (docs/rules/carriage.md): the cell's own market's wage under `carriage.wage = "town"`
            let kc = if st.catch[c] >= 0 { crate::carriage::freight_at(st, P, st.catch[c] as usize) * C.weight[g] } else { k };
            delta[(g, c)] = kc * base[c];
        }
    }
    st.delta = delta;
}

/// Each sector's resource field: the world's, or the current tree cover for forestry.
pub fn sector_fields(st: &State, C: &Content) -> Vec<Vec<f64>> {
    // a field the world does not make gives no riches (and is refused when the game is made)
    C.sector_field.iter().map(|name| if name == crate::world::FOREST { st.cover.clone() } else { st.world.field(name).map_or_else(|| vec![0.0; st.N], <[f64]>::to_vec) }).collect()
}

/// A clear cell earns B x^(1-a) - w x for x units of work. At its
/// unconstrained optimum, (1-a) times the bid equals a times the work
/// bill. Keep that bid exactly if the work fits. At a binding limit the
/// land earns the surplus on the work actually possible.
fn feasible_bid(bid: f64, a: f64, B: f64, w: f64, work: f64) -> f64 {
    if work <= 0.0 {
        return 0.0;
    }
    if (1.0 - a) * bid <= a * w * work {
        return bid;
    }
    (B * crate::util::pow_ln(work, 1.0 - a) - w * work).max(0.0)
}

/// With rented housing, a whole field bidding on imaginary hands can
/// swamp the town's money in ground rents. Price only feasible work
/// there. The separate switch lets the old households face the same bids.
fn bound_bids(C: &Content, P: &Params) -> bool {
    P.hands.feasible_bids || crate::wants::room_on(C, P)
}

/// Monthly land rent each land-based sector could pay on every cell.
pub fn sector_bids(st: &State, C: &Content, P: &Params, pbar: &Mat, wbar: &[f64]) -> Mat {
    // At the town before allowing for the journey to each cell. The
    // same mix gives both the price of work and how much can be done.
    #[derive(Clone, Copy)]
    struct Terms {
        A: f64,
        in_unit: f64,
        hands: f64,
        machine: f64,
        cost: f64,
        wage_term: f64,
    }

    let (N, NS, T) = (st.N, C.NS, st.T_max);
    let catch = &st.catch;
    let d = &st.dcatch;
    let ct: Vec<usize> = catch.iter().map(|&c| if c >= 0 { c as usize } else { 0 }).collect();
    let mut bids = Mat::zeros(NS, N);
    let fields = sector_fields(st, C);
    // the far cost (docs/rules/far-cost.md): a hand on a square far from its town
    // does 1/(1 + c) of a hand's work, so the hands' part of an hour's work costs
    // 1 + c times as much there (None while the rule is off)
    let far = crate::far::read(st, P);
    // A hypothetical whole cell may bid for every hand in its town.
    // Which employers actually get them is settled each month.
    let limits = bound_bids(C, P).then(|| (crate::who_works::supply(st, P), crate::tasks::yield_limits(st, C, P)));
    for s in 0..NS {
        let outs = &C.sector_outputs[s];
        let a = C.sector_alpha[s];
        let mut per_town = vec![None; T];
        let f = &fields[s];
        for c in 0..N {
            let ok = catch[c] >= 0;
            let t = ct[c];
            let Terms { A, in_unit, hands, machine, cost, wage_term } = *per_town[t].get_or_insert_with(|| {
                let (mult, bill) = sector_tfp(st, C, P, s, t, pbar, &st.fill);
                let (hands, machine) = crate::tasks::land_work_parts(st, C, P, t, s, &|g| pbar[(t, g)]);
                let cost = (hands * wbar[t] + machine).max(1e-6);
                let wage_term = a * m::powf((1.0 - a) / cost, (1.0 - a) / a);
                Terms { A: C.sector_A[s] * mult, in_unit: bill.cost, hands, machine, cost, wage_term }
            });
            let dd = if ok { d[c] } else { 1e9 };
            // a run's revenue here: each output's price less its carriage to market
            // (joint, docs/rules/joint.md: at the merchants' take of each)
            let npr = crate::joint::revenue(st, outs, t, |g| pbar[(t, g)] - crate::carriage::freight_at(st, P, t) * C.weight[g] * dd) - in_unit;
            let good = ok && npr > 0.0 && f[c] > 0.0;
            if good {
                let base = A * f[c] * npr;
                let away = far.map_or(0.0, |cv| cv[c].max(0.0));
                let (w, wage_term) = if away > 0.0 {
                    let w = crate::far::work_cost(hands * wbar[t].max(1e-6), machine, 1.0 + away).max(1e-6);
                    (w, a * crate::util::pow_ln((1.0 - a) / w, (1.0 - a) / a))
                } else {
                    (cost, wage_term)
                };
                let bid = wage_term * crate::util::pow_ln(base, 1.0 / a);
                bids[(s, c)] = if let Some((supply, yields)) = &limits {
                    let mut work = if hands > 0.0 { supply[t] / (hands * (1.0 + away)) } else { f64::INFINITY };
                    if let Some(y) = yields.as_ref().and_then(|limit| limit(s, c)) {
                        work = work.min(m::powf(y / (A * f[c]), 1.0 / (1.0 - a)));
                    }
                    feasible_bid(bid, a, base, w, work)
                } else {
                    bid
                };
            }
        }
    }
    bids
}

/// Towns grow outward from their centre along the cheapest ground.
pub fn update_urban(st: &mut State, C: &Content, P: &Params, year: i64, wbar: &[f64]) {
    let (N, T) = (st.N, st.T_max);
    let mut urban = vec![false; N];
    let mut res = vec![0.0; N];
    st.urban_rent = vec![0.0; T];
    st.cell_urban_rent = vec![0.0; N];
    let density = P.urban_density0 + P.urban_density_growth * (year - C.start_year) as f64;
    let blocked: Vec<bool> = st
        .land_use
        .iter()
        .map(|&u| u == st.uses.industry || u == USE_SEA || mine_use(C, u))
        .enumerate()
        // mines: nor over a pit head at work, which no longer shows as the cell's main use
        .map(|(c, b)| b || crate::mines::blocks_town(st, P, c))
        .collect();
    for i in 0..T {
        if !st.town_active[i] {
            continue;
        }
        // (who works, docs/rules/who-works.md: the town's people in work)
        let share = 0.04 + 0.8 * st.ind_labor[i] / crate::who_works::hands(st, P, i).max(1.0);
        let U = st.pop[i] * share.clamp(0.06, 0.95);
        let n = 1usize.max((U / density).ceil() as usize);
        let node = st.town_node[i];
        let cells: Vec<usize> =
            (0..N).filter(|&c| st.catch[c] == i as i64 && (!blocked[c] || c == node)).collect();
        let score: Vec<f64> = cells
            .iter()
            .map(|&c| {
                if c == node {
                    1e9
                } else {
                    -st.dist[(i, c)] + 0.8 * st.world.jitter[c] + 0.4 * bool_f(st.world.coast[c] || st.world.river[c])
                }
            })
            .collect();
        let k = n.min(cells.len());
        let neg: Vec<f64> = score.iter().map(|&s| -s).collect();
        let top: Vec<usize> = argsort(&neg)[..k].iter().map(|&j| cells[j]).collect();
        let dtop: Vec<f64> = top.iter().map(|&c| st.dist[(i, c)]).collect();
        let dmax = dtop.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let wgt: Vec<f64> = dtop.iter().map(|&d| m::exp(-d / (dmax + 1.0).max(1.0) * 2.0)).collect();
        let wsum = pairwise_sum(&wgt);
        let fringe = dmax + 1.0;
        let mut cell_rent = vec![0.0; k];
        for (j, &c) in top.iter().enumerate() {
            let r = U * wgt[j] / wsum;
            urban[c] = true;
            res[c] = r;
            cell_rent[j] = r * P.urban_rent_rate * wbar[i] * (1.0 - dtop[j] / fringe).max(0.0);
            st.cell_urban_rent[c] = cell_rent[j];
        }
        st.urban_rent[i] = pairwise_sum(&cell_rent);
        st.urban_pop[i] = U;
    }
    st.urban = urban;
    st.urban_res = res;
    st.urban_density = density;
}

/// Each cell's land is shared between sectors in proportion to bid^(1/theta).
///
/// Shares move part of the way toward that target every year, so land use
/// shifts smoothly as prices change instead of flipping wholesale. The last
/// share is "wild": land not worth the fixed cost of working it.
pub fn update_land_use(st: &mut State, C: &Content, P: &Params, year: i64, pbar: &Mat, wbar: &[f64], initial: bool) {
    let (N, NS) = (st.N, C.NS);
    // mines (docs/rules/mines.md): a working bids for no surface
    let bids = crate::mines::surface_bids(C, P, sector_bids(st, C, P, pbar, wbar));
    let ct: Vec<usize> = st.catch.iter().map(|&c| if c >= 0 { c as usize } else { 0 }).collect();
    let wild_bid: Vec<f64> = ct.iter().map(|&t| P.land_fixed_cost * wbar[t].max(1e-6)).collect();
    // the far cost (docs/rules/far-cost.md): the wild's bid is a cost in hands,
    // and a hand there does 1/(1 + c) of a hand's work
    let wild_bid: Vec<f64> = match crate::far::read(st, P) {
        Some(cv) => wild_bid.iter().enumerate().map(|(c, &b)| b * (1.0 + cv[c])).collect(),
        None => wild_bid,
    };

    if P.towns.enabled {
        // towns: a town keeps its ground and grows from it, in place of the yearly re-pick
        crate::towns::update_urban(st, C, P, year, wbar, &bids, initial);
    } else {
        update_urban(st, C, P, year, wbar);
    }

    for t in st.derelict_timer.iter_mut() {
        *t = (*t - 1).max(0);
    }
    let land = st.world.land.clone();
    let ks = st.cell_K_share.clone();
    let taken: Vec<bool> = (0..N)
        .map(|c| st.urban[c] || ks[c] >= 0.6 || st.derelict_timer[c] > 0 || !land[c] || st.catch[c] < 0)
        .collect();
    // mines: the year's review of the workings, and the surface they take of each
    // cell (zeros while the mechanism is off), left out of what the rest share
    let ms = crate::mines::review(st, C, P, year, pbar, wbar, &taken, initial);

    let mut target = Mat::zeros(NS + 1, N);
    let mut logb = vec![0.0; NS + 1];
    for c in 0..N {
        let mut mx = f64::NEG_INFINITY;
        for r in 0..=NS {
            let b = if r < NS { bids[(r, c)] } else { wild_bid[c] };
            let b = if b > 0.0 { b } else { 0.0 };
            logb[r] = if b > 0.0 { m::ln(b.max(1e-12)) / P.land_theta } else { f64::NEG_INFINITY };
            mx = mx.max(logb[r]);
        }
        let shift = if mx.is_finite() { mx } else { 0.0 };
        let mut zsum = 0.0;
        for r in 0..=NS {
            let z = m::exp(logb[r] - shift);
            target[(r, c)] = z;
            zsum += z;
        }
        for r in 0..=NS {
            target[(r, c)] = target[(r, c)] / zsum.max(1e-12) * (1.0 - ks[c] - ms[c]);
        }
        if taken[c] {
            for r in 0..=NS {
                target[(r, c)] = 0.0;
            }
            if land[c] && !st.urban[c] && ks[c] < 0.6 {
                target[(NS, c)] = 1.0;
            }
        }
    }

    let lam = st.lam.clone();
    let mut lam_new = Mat::zeros(NS + 1, N);
    for c in 0..N {
        for r in 0..=NS {
            let v = if initial || taken[c] { target[(r, c)] } else { lam[(r, c)] + P.land_adjust * (target[(r, c)] - lam[(r, c)]) };
            lam_new[(r, c)] = if v < 0.01 { 0.0 } else { v };
        }
        let mut tot = 0.0;
        for r in 0..=NS {
            tot += lam_new[(r, c)];
        }
        // (mines: a pit head may stand on a cell left derelict, whose waste is then the rest)
        let room = if taken[c] { 1.0 - ms[c] } else { 1.0 - ks[c] - ms[c] };
        for r in 0..=NS {
            lam_new[(r, c)] = if tot > 0.0 { lam_new[(r, c)] / tot.max(1e-12) * room } else { 0.0 };
        }
    }
    // mines: the workings' surface goes into the shares, which sum as before
    crate::mines::write_surface(st, P, &mut lam_new);

    // forest: cover lives on the woodland and wild share; clearing yields timber
    let fi = st.forestry_sector;
    let timber = C.gi("timber");
    let mut c_new = vec![0.0; N];
    let mut cleared = vec![0.0; N];
    let mut wood_share = vec![0.0; N];
    // woods (docs/rules/woods.md): where its market town knows managed woodland,
    // the woods grow back faster; with the rule off the rate is the port's
    let managed = crate::woods::managed(C, P);
    for c in 0..N {
        let pot = st.world.forest_pot[c];
        wood_share[c] = lam_new[(fi, c)] + lam_new[(NS, c)];
        let old_wood = if initial { wood_share[c] } else { lam[(fi, c)] + lam[(NS, c)] };
        let cv = st.cover[c];
        let regrow = crate::woods::regrow(st, P, managed, c) * cv * (1.0 - cv / pot.max(1e-6)) + 0.01 * (pot - cv);
        c_new[c] = (cv + regrow * bool_f(wood_share[c] > 0.0)).max(0.0).min(pot);
        cleared[c] = (old_wood - wood_share[c]).max(0.0) * c_new[c];
    }
    if !initial && cleared.iter().any(|&x| x > 0.0) {
        for c in 0..N {
            if st.catch[c] >= 0 && cleared[c] > 0.0 {
                st.inv[(st.catch[c] as usize, timber)] += cleared[c] * P.clearing_timber;
                // accounts: timber that no woodman cut goes into the town's books as made
                crate::accounts::note_cleared(st, st.catch[c] as usize, timber, cleared[c] * P.clearing_timber);
            }
        }
    }
    for c in 0..N {
        if !(wood_share[c] > 0.02) {
            c_new[c] = if taken[c] { 0.0 } else { c_new[c] * 0.5 };
        }
    }
    st.cover = c_new;

    // dominant use for the map
    let mut land_use = vec![0u8; N];
    for c in 0..N {
        let mut dom = 0;
        for r in 1..=NS {
            if lam_new[(r, c)] > lam_new[(dom, c)] {
                dom = r;
            }
        }
        let mut u = if dom == NS { USE_WILD } else { USE_SECTOR0 + dom as u8 };
        if st.derelict_timer[c] > 0 {
            u = st.uses.derelict;
        }
        if st.urban[c] {
            u = st.uses.urban;
        }
        if ks[c] >= 0.25 && !st.urban[c] {
            u = st.uses.industry;
        }
        if !(land[c] && st.catch[c] >= 0) {
            u = if land[c] { USE_WILD } else { USE_SEA };
        }
        land_use[c] = u;
    }
    st.land_use = land_use;
    st.lam = lam_new;

    // extractive units (cell, sector) used by the monthly loop, ordered by cell then sector
    let mut old_lprev = vec![f64::NAN; NS * N];
    if !st.ex_cell.is_empty() && st.ex_Lprev.len() == st.ex_cell.len() {
        for u in 0..st.ex_cell.len() {
            old_lprev[st.ex_sector[u] * N + st.ex_cell[u]] = st.ex_Lprev[u];
        }
    }
    let fields = sector_fields(st, C);
    let (mut ex_cell, mut ex_sector, mut ex_lam, mut ex_town, mut ex_field, mut ex_tau, mut carried) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for c in 0..N {
        for s in 0..NS {
            // mines: a working's fixed factor is its cell's deposit, less what it has gone through
            let l = crate::mines::unit_share(st, P, s, c, st.lam[(s, c)]);
            if l > 0.0 {
                ex_cell.push(c);
                ex_sector.push(s);
                ex_lam.push(l);
                ex_town.push(st.catch[c] as usize);
                ex_field.push(crate::mines::unit_field(st, P, s, c, fields[s][c]));
                // a run's carriage to market: the same sum as its revenue, of each output's carriage
                ex_tau.push(crate::content::revenue(&C.sector_outputs[s], |g| crate::carriage::freight_at(st, P, st.catch[c] as usize) * C.weight[g] * st.dcatch[c]));
                let prev = old_lprev[s * N + c];
                carried.push(if prev.is_nan() { 0.0 } else { prev });
            }
        }
    }
    st.ex_Lprev = carried;
    st.ex_cell = ex_cell;
    st.ex_sector = ex_sector;
    st.ex_lam = ex_lam;
    st.ex_town = ex_town;
    st.ex_field = ex_field;
    st.ex_tau = ex_tau;

    // rent on every cell, for firms deciding where to locate and for the map
    let mut rent = vec![0.0; N];
    for c in 0..N {
        let mut r = 0.0;
        for s in 0..NS {
            r += st.lam[(s, c)] * bids[(s, c)];
        }
        rent[c] = if st.urban[c] { st.cell_urban_rent[c] } else { r };
    }
    st.land_rent_only = rent.clone();
    crate::mines::add_royalties(st, P, &mut rent); // mines: the map's rent counts the royalties
    for f in 0..st.F_count {
        if st.f_alive[f] {
            rent[st.f_cell[f]] += st.f_rent[f];
        }
    }
    st.cell_rent = rent;
    st.bids = bids;
    crate::towns::price_ground(st, P, wbar); // towns: what ground costs a works, on town ground and where works hold the cell
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bid_stops_at_the_best_feasible_amount_of_work() {
        // 12 sqrt(x) - 3 x earns 12 at x = 4, or 9 if only one
        // worker is available. More hands than four add nothing.
        let rent = |x| feasible_bid(12.0, 0.5, 12.0, 3.0, x);
        assert_eq!(rent(0.0), 0.0);
        assert_eq!(rent(1.0), 9.0);
        assert_eq!(rent(4.0), 12.0);
        assert_eq!(rent(10.0), 12.0);
    }

    #[test]
    fn charging_for_room_always_uses_a_feasible_bid() {
        let raw = crate::content::default_content();
        let mut c = crate::tree::lay(&raw, crate::content::DEFAULT_CONTENT_TOML, crate::tree::GAME_STAGE).unwrap();
        // the game bids what is feasible (hands.feasible_bids); the rest is read with it off
        let mut p = crate::params::default_params();
        assert!(p.hands.feasible_bids);
        p.hands.feasible_bids = false;
        assert!(!bound_bids(&c, &p));
        p.wants.facts = true;
        assert!(!bound_bids(&c, &p));
        p.wants.enabled = true;
        // The housing table is added when the game's tree is laid.
        assert!(!bound_bids(&raw, &p));
        assert!(bound_bids(&c, &p));
        p.wants.room = false;
        assert!(!bound_bids(&c, &p));
        p.wants.room = true;
        c.room_builds.clear();
        assert!(!bound_bids(&c, &p));
        p.hands.feasible_bids = true;
        assert!(bound_bids(&c, &p));
    }

    #[test]
    fn feasible_bids_are_on_in_the_game_and_unwritten_when_off() {
        assert!(crate::params::default_params().hands.feasible_bids);
        let mut off = crate::params::default_params();
        off.hands.feasible_bids = false;
        let text = serde_json::to_string(&off).unwrap();
        assert!(!text.contains("feasible_bids"));
        assert!(crate::rulebook::rulebook(&off).iter().any(|e| e.name == "hands.feasible_bids" && e.value.as_bool() == Some(false)));
        let set = |p, value| crate::params::set_field::<Params>(p, "hands.feasible_bids", &serde_json::json!(value)).unwrap();
        let on = set(&off, true);
        assert!(on.hands.feasible_bids);
        assert_eq!(Params::from_json_str(&serde_json::to_string(&on).unwrap()).unwrap(), on);
        assert_eq!(serde_json::to_string(&set(&on, false)).unwrap(), text);
    }
}
