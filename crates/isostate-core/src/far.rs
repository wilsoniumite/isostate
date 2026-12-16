//! The far cost (`people.far_cost`; docs/rules/far-cost.md): how much dearer
//! the household's basket is on a land square than in the town the square is
//! worked from, and, read, a hand there doing `1/(1 + c)` of a hand's work.
//!
//! On square `s`, worked from town `t`, `c(s)` is the rise of the basket's
//! cost from town to square, by the logit's own cost (its log-sum, `rise`),
//! over what the town's households spend: never below nothing.
//!
//! - every good the square does not yield costs the town's price plus
//!   `freight_at(t) x dcatch(s) x weight`: it is carted out; a good had by a
//!   journey (`JOURNEYS`) costs the journey's time at the wage instead
//!   (`journey_rate`), over the journey's own path (`journey_paths`: a walk,
//!   and on the made roads of the path the motor's speed, `MOTOR`, as far as
//!   the motor has spread), by the journey's weight (`journey_weight`);
//! - the land goods the square yields (the good of every land sector holding a
//!   share of it, and timber where woods stand on it) cost the town's price;
//! - each need is spread over the goods that serve it by the logit the
//!   households already use (`econ::service_mix_widths`), at those prices, so a
//!   wooded square warms and shelters itself from its own timber;
//! - the needs are weighed by the town's own budget shares by need, last year's.
//!
//! It is reckoned once a year, only while the switch is on (S4a), and read
//! (S4b) as a hand on the square doing `1/(1 + c)` of a hand's work: in the
//! month's hiring (`hiring`), the land's bid and the pits' (`work_cost`), the
//! wild's bid (times `1 + c`) and the frontier's free land (`free_weight`, in
//! place of its radius). No money moves.

use isostate_globe::m;
use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::State;

/// The far cost's state, empty while the switch is off.
#[derive(Clone, Debug, Default)]
pub struct FarState {
    /// (T, S): what each town's households spent on each need in the months of
    /// the year now running, at those months' prices.
    pub need_acc: Mat,
    /// (T, S): each town's budget shares by need over the last complete year,
    /// summing to one in every town (the island's where a town spent nothing).
    pub shares: Mat,
    /// (T, G): the town prices `c` was last reckoned at (last year's means).
    pub prices: Mat,
    /// (T, S): a unit of each need in each town at those prices, by the logit;
    /// infinite where no good serves the need.
    pub unit: Mat,
    /// (N): `c` on every land square worked from a town at the last year's
    /// turn; nothing on the sea and on land no town reaches.
    pub c: Vec<f64>,
    /// (T): what a journey costs from each town, a unit of weight over a unit
    /// of path (`journey_rate`), at the last turn.
    pub journey: Vec<f64>,
    /// (N): the journey's path from each square's town (`journey_paths`), in
    /// path units of a walk, with the motor's part at the motor's speed; and
    /// the same path all at a walk. Infinite where `c` is not reckoned.
    pub go: Vec<f64>,
    pub walk: Vec<f64>,
    /// (G): the goods a household (or a tradesman) makes a journey for,
    /// `JOURNEYS`, and what a unit of each weighs as a journey
    /// (`journey_weight`).
    pub by_journey: Vec<bool>,
    pub journey_weight: Vec<f64>,
    /// The farm's share of land (`alpha`), at the last turn: the frontier's
    /// free land is weighed by the farm's hiring factor (`free_weight`).
    pub farm_alpha: f64,
    /// The year whose turn `c` was reckoned at.
    pub year: i64,
}

/// The goods that are not carted to a square but had by a journey: services
/// (the inn, the shop, the church, the smith's and the doctor's trades), which
/// the household goes to town for; building work, whose builders walk or ride
/// out to the square; and care, people going to the hospital. Town gas and
/// electricity, which are not carried between towns either, reach a square by
/// their pipes and wires, not by anybody's journey, and are carted as the
/// rest.
pub const JOURNEYS: [&str; 3] = ["services", "building", "care"];

/// A journey's time by motor over its time on foot, on a made road: 0.127.
/// From the Department for Transport's National Travel Survey: England 2015
/// (published 8 September 2016), its key facts by mode: a walking trip went
/// 0.92 miles in 18 minutes (184 miles in 200 trips a person a year), 3.07
/// miles an hour, and a trip by car or van, driver or passenger, 8.83 miles in
/// 22 minutes (5,159 miles in 584 trips), 24.1 miles an hour. A survey of the
/// journeys people make, door to door, so that the parking, the town's
/// streets and the waiting are in it, which a car's top speed is not; and of
/// the motor fully spread, which the rule spreads by the core's own share of
/// the motor (`motor_share`). The walk stands for the cart too, as it always
/// has here: a horse and cart go at a walk.
pub const MOTOR: f64 = 0.127;

/// The month's spending by need, each town's, added to the year's (nothing
/// while the switch is off). Called from the households' month in
/// `econ::month_ledger`, once their quantities of each need are known: `q` is
/// (T, S), a head's quantity of each need, and `unit` (T, S) the month's price
/// of a unit of it by the logit.
pub fn note_month(st: &mut State, P: &Params, q: &Mat, unit: &Mat) {
    if !P.people.far_cost {
        return;
    }
    let (T, S) = (q.rows, q.cols);
    let fs = &mut st.far;
    if fs.need_acc.rows != T || fs.need_acc.cols != S {
        fs.need_acc = Mat::zeros(T, S);
    }
    for t in 0..T {
        if !st.town_active[t] || !(st.pop[t] > 0.0) {
            continue;
        }
        for s in 0..S {
            let v = q[(t, s)] * unit[(t, s)] * st.pop[t];
            if v.is_finite() && v > 0.0 {
                fs.need_acc[(t, s)] += v;
            }
        }
    }
}

/// The year's turn (nothing while the switch is off): last year's spending by
/// need becomes each town's budget shares, and `c` is reckoned on every land
/// square at `pbar`, the town prices of last year (with a new town's those
/// `towns::new_town_year` gave it). Called in `sim::yearly` once the land has
/// been shared out for the year.
pub fn year(st: &mut State, C: &Content, P: &Params, year: i64, pbar: &Mat, wbar: &[f64]) {
    if !P.people.far_cost {
        return;
    }
    let (T, S) = (st.T_max, C.S);
    let acc = std::mem::take(&mut st.far.need_acc);
    st.far.shares = shares_of(&acc, C, T, S);
    st.far.need_acc = Mat::zeros(T, S);
    st.far.prices = pbar.clone();
    st.far.journey = (0..T).map(|t| journey_rate(P, wbar.get(t).copied().unwrap_or(0.0))).collect();
    let (go, walk) = journey_paths(st, P);
    st.far.go = go;
    st.far.walk = walk;
    st.far.by_journey = C.good_name.iter().map(|n| JOURNEYS.contains(&n.as_str())).collect();
    st.far.journey_weight = (0..C.G).map(|g| journey_weight(C, g)).collect();
    st.far.farm_alpha = C.sector_name.iter().position(|n| n == "farm").map_or(C.sector_alpha[0], |s| C.sector_alpha[s]);
    st.far.unit = town_units(st, C, P, pbar);
    st.far.c = reckon(st, C, P);
    st.far.year = year;
}

/// What a journey costs at a town whose wage is `w` (last year's mean), a unit
/// of weight over a unit of path at a walk: the hands a load takes over a unit
/// of path by hand (`carriage.hands`, the core's measure of how long carriage
/// takes, read whether or not carriage is paid in hands), at the wage: a
/// journey costs the time of the hand who makes it. The motor is in the path
/// (`journey_paths`), not here. Nothing where the town has no wage.
pub fn journey_rate(P: &Params, w: f64) -> f64 {
    if !(w > 0.0 && w.is_finite()) {
        return 0.0;
    }
    P.carriage.hands * w
}

/// What a unit of good `g` weighs as a journey: its base price, in units of
/// weight a coin of grain's (grain weighs 1 and costs 1 in the content). A
/// journey good is hands' time had in person (a tradesman's day, a doctor's
/// hour, the household's errand in town), so the journeys it takes go with
/// the hands' time bought, which the price measures; and a coin's worth of it
/// takes as long to fetch as a coin's worth of grain, the good the cart bill
/// was set by. The content's weights (building work 12, services 4, care 0.5)
/// are cargo weights set for the cart bill, and are not read for a journey.
pub fn journey_weight(C: &Content, g: usize) -> f64 {
    let grain = C.good_index.get("grain").copied().unwrap_or(0);
    let per_coin = if C.base_price[grain] > 0.0 { C.weight[grain] / C.base_price[grain] } else { 1.0 };
    C.base_price[g] * per_coin
}

/// How far the motor has spread at town `t`: the share of its carting's
/// hauling its lorries in place did in the last month (`tasks::cart_held`, the
/// `lorry_share` the Traffic view reads), nothing before the lorry is found.
/// A journey goes by motor on that share of the made road.
pub fn motor_share(st: &State, t: usize) -> f64 {
    st.tasks.cart_held.get(t).map_or(0.0, |h| h[crate::tasks::HAUL]).clamp(0.0, 1.0)
}

/// The journey's path from each square's town (N), along the year's paths
/// (`st.pred`, the carting's), each step re-weighed: (the path with the motor
/// on its made roads, the path at a walk), in path units of a walk.
///
/// A step over the ground (from a square to its neighbour by the cost graph's
/// own edge) costs what it would cost with every road at the port's
/// multipliers (`ROAD_MULT`), without the lorry's cut, which is freight's, and
/// on a made road or a turnpike that times `1 - s (1 - MOTOR)`, `s` the
/// town's `motor_share`: on foot (or by cart, at a walk) where the motor has
/// not come, at the motor's speed where it has, and the motor only on the made
/// roads of the path, a track and open ground walked. The step's cost as laid
/// (its toll, its crossing, a trunk road's) is scaled by the same ratio. A
/// step by river, canal, train or sea keeps the cost it has: the motor does
/// not hasten it. Infinite where `c` is not reckoned.
pub fn journey_paths(st: &State, P: &Params) -> (Vec<f64>, Vec<f64>) {
    use crate::transport::{ROAD_MULT, SLOPE_K, TERRAIN_COST, step_len};
    let N = st.N;
    let (mut go, mut walk) = (vec![f64::INFINITY; N], vec![f64::INFINITY; N]);
    let T = st.T_max;
    let g = &st.graph;
    if st.pred.len() < T || st.settle.len() < T || st.dist.rows < T || g.w.len() != N * 8 || st.road.len() != N {
        return (st.dcatch.clone(), st.dcatch.clone());
    }
    let (W, wd) = (st.world.W as isize, &st.world);
    // metres (docs/rules/land.md): the height the carts' graph reads, so a
    // step's slope is weighed as `transport::build_graph_trains` laid it
    let hw = crate::landcells::way_heights(wd);
    let lorry = crate::lorry::road_mult(st, P);
    // a square's cost before its road's multiplier, as `transport::build_graph_trains` lays it
    let base = |c: usize| {
        let woods = if st.cover.get(c).copied().unwrap_or(0.0) > 0.6 && st.road[c] == 0 { 0.25 } else { 0.0 };
        TERRAIN_COST[wd.terrain[c] as usize] * (1.0 + woods)
    };
    // a journey on the water takes the time it took before history's freight
    // rates (`carting.sourced`, docs/rules/modes.md): those are money a ton,
    // and a boat or a ship was not the faster for carrying more tons a man.
    // Each step on the water is weighed by the port's cost over the graph's,
    // one to one while the switch is off.
    let (now, was) = (crate::carting::carry(P), crate::carting::port_carry(P));
    let (mut a_go, mut a_walk) = (vec![0.0; N], vec![0.0; N]);
    for t in 0..T {
        if !st.town_active[t] {
            continue;
        }
        let on_made = 1.0 - motor_share(st, t) * (1.0 - MOTOR);
        let by_motor: [f64; 4] = std::array::from_fn(|l| ROAD_MULT[l] * if l >= 2 { on_made } else { 1.0 });
        for &n in &st.settle[t] {
            let n = n as usize;
            let p = st.pred[t][n];
            if p < 0 {
                a_go[n] = 0.0;
                a_walk[n] = 0.0;
            } else {
                let p = p as usize;
                let d = st.dist[(t, n)] - st.dist[(t, p)];
                // the step's ratios, journey by motor and at a walk over the step as laid
                let (mut fg, mut fw) = (1.0, 1.0);
                let (dy, dx) = ((n as isize) / W - (p as isize) / W, (n as isize) % W - (p as isize) % W);
                if let Some(k) = crate::world::NEIGH8.iter().position(|&(a, b)| a == dy && b == dx) {
                    let e = p * 8 + k;
                    let laid = g.w[e];
                    let by_ground = laid.is_finite() && (d - laid).abs() <= 1e-9 * st.dist[(t, n)].max(1.0) && !g.railed[e];
                    if by_ground && wd.land[p] && wd.land[n] {
                        let step = step_len(k);
                        let slope = if st.road[p] == 0 { SLOPE_K * (hw[p] - hw[n]).abs() } else { 0.0 };
                        let (bp, bn, lp, ln) = (base(p), base(n), st.road[p] as usize, st.road[n] as usize);
                        let ground = step * 0.5 * (bp * lorry[lp] + bn * lorry[ln]) + slope;
                        let river = wd.navigable[p] && wd.navigable[n] && g.river * step < ground;
                        if !river && ground > 0.0 {
                            fg = (step * 0.5 * (bp * by_motor[lp] + bn * by_motor[ln]) + slope) / ground;
                            fw = (step * 0.5 * (bp * ROAD_MULT[lp] + bn * ROAD_MULT[ln]) + slope) / ground;
                        } else if river {
                            (fg, fw) = (was.river / now.river, was.river / now.river);
                        }
                    } else if by_ground && !wd.land[p] && !wd.land[n] {
                        (fg, fw) = (was.sea / now.sea, was.sea / now.sea);
                    }
                } else {
                    // not a neighbour: a link of canal, with its wharf
                    (fg, fw) = (was.canal / now.canal, was.canal / now.canal);
                }
                a_go[n] = a_go[p] + d * fg;
                a_walk[n] = a_walk[p] + d * fw;
            }
            if st.catch[n] == t as i64 && reckoned(st, n) {
                go[n] = a_go[n];
                walk[n] = a_walk[n];
            }
        }
    }
    (go, walk)
}

/// `c` on every square, where the rule is read: the switch on and a year's
/// turn reckoned (`c` is empty until the first). None otherwise, and every
/// reader then does what it did before.
pub fn read<'a>(st: &'a State, P: &Params) -> Option<&'a [f64]> {
    if P.people.far_cost && st.far.c.len() == st.N { Some(&st.far.c) } else { None }
}

/// `1 + c` on square `cell` where the rule is read, 1 elsewhere.
pub fn one_plus(c: Option<&[f64]>, cell: usize) -> f64 {
    1.0 + c.and_then(|c| c.get(cell)).copied().unwrap_or(0.0)
}

/// The cost of an hour of a land sector's work on a square whose hands each do
/// `1/far` of a hand's work: the hands' part of it (`hw`, hands an hour times
/// the wage) times `far`, and the machines' part `m` as it is. With no
/// machine it is the wage times `far`.
pub fn work_cost(hw: f64, m: f64, far: f64) -> f64 {
    hw * far + m
}

/// The far cost in the month's hiring on the land (`econ::month_ledger`).
pub struct Hiring {
    /// By unit: `1 + c` on its square; its work is its hands over this.
    pub far: Vec<f64>,
    /// By unit: what its hands wanted at a wage are multiplied by. A unit
    /// wants work `lam (Cc / cL')^(1/alpha)` at the cost of an hour of work
    /// `cL' = hands x w x (1 + c) + cost` (`work_cost`), and `(1 + c)` hands
    /// for each hand's worth of work it wants, so against the month's rule
    /// (work `lam (Cc / cL)^(1/alpha)` and a hand for each) its hands are
    /// `(1 + c) (cL / cL')^(1/alpha)` times as many: `(1 + c)^(1 - 1/alpha)`
    /// where no machine holds any of the work. Where machines do, the factor
    /// is fixed at last month's wage, so that the month's search for the wage
    /// keeps its one sum for each town and sector.
    pub hands: Vec<f64>,
}

/// The month's factors for the land units (None while the rule is not read):
/// `ex`, `et`, `sec` and `alpha` each unit's square, town, sector and share of
/// land; `lt` the land's month, whose mixture of hands and machines a unit's
/// cost of an hour of work is.
pub fn hiring(st: &State, P: &Params, ex: &[usize], et: &[usize], sec: &[usize], alpha: &[f64], lt: Option<&crate::tasks::LandMonth>, NS: usize) -> Option<Hiring> {
    let c = read(st, P)?;
    let n = ex.len();
    let (mut far, mut hands) = (vec![1.0; n], vec![1.0; n]);
    HANDS_FACTOR.with_borrow_mut(|kept| {
        for u in 0..n {
            let f = one_plus(Some(c), ex[u]);
            let mix = lt.and_then(|l| l.mix_of(et[u], sec[u], NS)).map(|m| (m.hands, m.cost));
            let w = st.wage.get(et[u]).copied().unwrap_or(0.0);
            let ratio = match mix {
                Some((h, m)) if m > 0.0 && h * w > 0.0 => (h * w + m) / work_cost(h * w, m, f),
                _ => 1.0 / f,
            };
            far[u] = f;
            let inv = 1.0 / alpha[u];
            hands[u] = f * kept.get(u, ratio, inv, || crate::util::pow_ln(ratio, inv));
        }
    });
    Some(Hiring { far, hands })
}

thread_local! {
    /// The power in `hiring`, kept by unit with the ratio and exponent it was
    /// taken at (`util::Kept`): where no machine holds the work the ratio is
    /// the square's own and stays from month to month (sixty million powers in
    /// a run to 2050 until 15 December 2026).
    static HANDS_FACTOR: std::cell::RefCell<crate::util::Kept> = std::cell::RefCell::new(crate::util::Kept::default());
}

/// How much a square's free land counts toward its town's frontier
/// (`frontier::free_shares`), where the rule is read: the farm's hiring factor
/// there, `(1 + c)^(-1/alpha)`, the hands a farm would put on the square
/// against one in town where a hand does `1/(1 + c)` of a hand's work (the
/// land's bid over the wild's falls by the same factor). It took the place of
/// the frontier's radius, a setting that went on 4 December 2026. None where
/// the rule is not read.
pub fn free_weight(st: &State, P: &Params, cell: usize) -> Option<f64> {
    let c = read(st, P)?;
    let a = if st.far.farm_alpha > 0.0 { st.far.farm_alpha } else { return Some(1.0) };
    Some(m::powf(one_plus(Some(c), cell), -1.0 / a))
}

/// Each town's budget shares by need from its spending; a town that spent
/// nothing takes the island's, and an island that spent nothing the content's
/// marginal shares.
fn shares_of(acc: &Mat, C: &Content, T: usize, S: usize) -> Mat {
    let mut island = vec![0.0; S];
    if acc.rows == T && acc.cols == S {
        for t in 0..T {
            for s in 0..S {
                island[s] += acc[(t, s)];
            }
        }
    }
    let tot: f64 = island.iter().sum();
    if !(tot > 0.0) {
        island = (0..S).map(|s| C.shares.get(s).copied().unwrap_or(0.0).max(0.0)).collect();
    }
    let tot: f64 = island.iter().sum::<f64>().max(1e-300);
    island.iter_mut().for_each(|v| *v /= tot);
    let mut out = Mat::zeros(T, S);
    for t in 0..T {
        let own: f64 = if acc.rows == T && acc.cols == S { (0..S).map(|s| acc[(t, s)]).sum() } else { 0.0 };
        for s in 0..S {
            out[(t, s)] = if own > 0.0 { acc[(t, s)] / own } else { island[s] };
        }
    }
    out
}

/// For each need, the goods that serve it and how much (`props`).
fn servers(st: &State, C: &Content) -> Vec<Vec<(usize, f64)>> {
    let props = C.household_props(&st.tech_year);
    (0..C.S).map(|s| (0..C.G).filter(|&g| props[(g, s)] > 0.0).map(|g| (g, props[(g, s)])).collect()).collect()
}

/// A unit of a need at the prices `price(g)`, by the households' logit
/// (`econ::service_mix_widths`, the same arithmetic): the share of the need on
/// each of its goods is written into `share` beside each good's price a unit of
/// the need, and the mean price a unit is returned. Infinite where no good
/// serves it at a finite price.
fn unit_of(serve: &[(usize, f64)], theta: f64, price: &dyn Fn(usize) -> f64, sv: &mut Vec<f64>, share: &mut Vec<f64>) -> f64 {
    sv.clear();
    share.clear();
    let mut smin = f64::INFINITY;
    for &(g, p) in serve {
        let v = price(g) / p;
        let v = if v.is_finite() { v } else { f64::INFINITY };
        sv.push(v);
        smin = smin.min(v);
    }
    if !smin.is_finite() {
        share.resize(serve.len(), 0.0);
        return f64::INFINITY;
    }
    let mut zsum = 0.0;
    for &v in sv.iter() {
        let z = if v.is_finite() { m::exp(-(v / smin - 1.0) / theta) } else { 0.0 };
        share.push(z);
        zsum += z;
    }
    let mut u = 0.0;
    for k in 0..serve.len() {
        share[k] /= zsum;
        u += share[k] * if sv[k].is_finite() { sv[k] } else { 0.0 };
    }
    u
}

/// (T, S): a unit of each need in each town at its prices `pbar`.
fn town_units(st: &State, C: &Content, P: &Params, pbar: &Mat) -> Mat {
    let widths = crate::tree::widths(C, P);
    let serve = servers(st, C);
    let (mut sv, mut sh) = (Vec::new(), Vec::new());
    let mut out = Mat::zeros(pbar.rows, C.S);
    for t in 0..pbar.rows {
        for s in 0..C.S {
            out[(t, s)] = unit_of(&serve[s], widths[s], &|g| pbar[(t, g)], &mut sv, &mut sh);
        }
    }
    out
}

/// The goods square `c` yields of itself, which its household has at the
/// town's price: the good of every land sector that holds a share of it (the
/// land rule sets a share under a hundredth to nothing), and timber where woods
/// stand on a hundredth of it or more (its woodland and wild shares times their
/// cover, `woods::cover`'s measure, at the land rule's own floor for a share).
pub fn yields(st: &State, C: &Content, c: usize) -> Vec<bool> {
    let mut y = vec![false; C.G];
    let NS = C.NS;
    if st.lam.cols <= c || st.lam.rows <= NS {
        return y;
    }
    for s in 0..NS {
        if st.lam[(s, c)] > 0.0 {
            y[C.sector_good[s]] = true;
        }
    }
    let woods = (st.lam[(st.forestry_sector, c)] + st.lam[(NS, c)]) * st.cover.get(c).copied().unwrap_or(0.0);
    if woods >= 0.01 {
        if let Some(&g) = C.good_index.get("timber") {
            y[g] = true;
        }
    }
    y
}

/// Whether `c` is reckoned on square `cell`: land, worked from a town, with a
/// finite path to it.
fn reckoned(st: &State, cell: usize) -> bool {
    st.world.land[cell] && st.catch[cell] >= 0 && st.dcatch[cell].is_finite()
}

/// `c` on every square, from `st.far`'s prices, units and shares (0 where it
/// is not reckoned). The yearly field the switch keeps, without keeping it.
pub fn reckon(st: &State, C: &Content, P: &Params) -> Vec<f64> {
    let widths = crate::tree::widths(C, P);
    let serve = servers(st, C);
    let (mut sv, mut sh) = (Vec::new(), Vec::new());
    // each town's log-sum of a need, kept for all its squares (`rise`)
    let mut town_lnz = vec![None; st.T_max * C.S];
    (0..st.N).map(|cell| if reckoned(st, cell) { c_of(st, C, P, cell, &yields(st, C, cell), &widths, &serve, &mut sv, &mut sh, &mut town_lnz) } else { 0.0 }).collect()
}

/// `c` on square `cell` as though it yielded the goods `y` (G) of itself: what
/// the tables ask of a square wooded or open. 0 where `c` is not reckoned.
pub fn at(st: &State, C: &Content, P: &Params, cell: usize, y: &[bool]) -> f64 {
    if !reckoned(st, cell) || st.far.unit.rows == 0 {
        return 0.0;
    }
    let (mut sv, mut sh) = (Vec::new(), Vec::new());
    c_of(st, C, P, cell, y, &crate::tree::widths(C, P), &servers(st, C), &mut sv, &mut sh, &mut vec![None; st.T_max * C.S])
}

#[allow(clippy::too_many_arguments)]
fn c_of(st: &State, C: &Content, P: &Params, cell: usize, y: &[bool], widths: &[f64], serve: &[Vec<(usize, f64)>], sv: &mut Vec<f64>, sh: &mut Vec<f64>, town_lnz: &mut [Option<f64>]) -> f64 {
    let t = st.catch[cell] as usize;
    let price = square_prices(st, C, P, cell, y, None);
    let town = |g: usize| st.far.prices[(t, g)];
    let (mut sum, mut w) = (0.0, 0.0);
    for s in 0..C.S {
        let ut = st.far.unit[(t, s)];
        let b = st.far.shares[(t, s)];
        if !(ut > 0.0 && ut.is_finite()) || !(b > 0.0) {
            continue;
        }
        let de = rise(&serve[s], widths[s], &town, &|g| price[g], sv, sh, &mut town_lnz[t * C.S + s]);
        if de.is_finite() {
            sum += b * de / ut;
            w += b;
        }
    }
    if w > 0.0 { sum / w } else { 0.0 }
}

/// What a unit of a need costs more at the prices `at` than at the town's
/// prices `town`, by the logit's own cost: its log-sum,
/// `e(v) = -mu ln sum exp(-v / mu)` over the goods that serve the need, `v`
/// each good's price a unit of the need, at the town's scale
/// `mu = theta x (the cheapest v in town)`, which is the scale the
/// households' logit has in town (`econ::service_mix_widths`). `e` rises in
/// every price (its slope in each is that good's share), so with every price at
/// or above the town's the rise is at or above nothing. Only the change is
/// used: the log-sum's level carries a constant the change does not. Written
/// into `sv` and `share` beside each good: its price a unit of the need at
/// `at`, and its share of the need there at the town's scale. Infinite where no
/// good serves the need at a finite price at `at`; nothing where none does in
/// town (the need is then not read). `town_lnz` keeps the town's log-sum,
/// which is the same for every square of the town: `reckon` keeps it for each
/// town and need through the year's reckoning (until 15 December 2026 it was
/// worked out again on every square, a fifth of the far cost's time).
#[allow(clippy::too_many_arguments)]
fn rise(serve: &[(usize, f64)], theta: f64, town: &dyn Fn(usize) -> f64, at: &dyn Fn(usize) -> f64, sv: &mut Vec<f64>, share: &mut Vec<f64>, town_lnz: &mut Option<f64>) -> f64 {
    sv.clear();
    share.clear();
    let finite = |v: f64| if v.is_finite() { v } else { f64::INFINITY };
    let mut tmin = f64::INFINITY;
    let mut smin = f64::INFINITY;
    for &(g, p) in serve {
        tmin = tmin.min(finite(town(g) / p));
        let v = finite(at(g) / p);
        sv.push(v);
        smin = smin.min(v);
    }
    if !tmin.is_finite() || !(tmin > 0.0) {
        share.resize(serve.len(), 0.0);
        return 0.0;
    }
    if !smin.is_finite() {
        share.resize(serve.len(), 0.0);
        return f64::INFINITY;
    }
    let mu = theta * tmin;
    // ln Z in town, every exponent at or below nothing
    let lnzt = *town_lnz.get_or_insert_with(|| m::ln(serve.iter().map(|&(g, p)| finite(town(g) / p)).filter(|v| v.is_finite()).map(|v| m::exp(-(v - tmin) / mu)).sum::<f64>()));
    // ln Z at the square, shifted by its own cheapest good so that nothing underflows to nothing
    let mut zs = 0.0;
    for &v in sv.iter() {
        let z = if v.is_finite() { m::exp(-(v - smin) / mu) } else { 0.0 };
        share.push(z);
        zs += z;
    }
    share.iter_mut().for_each(|z| *z /= zs);
    // de = mu (ln Z_town - ln Z_square), with ln Z_square = -(smin - tmin) / mu + ln zs
    (smin - tmin) + mu * (lnzt - m::ln(zs))
}

/// The price of every good (G) on square `cell` as its household meets it:
/// the town's, and for a good the square does not yield (`y`) the carting of
/// it out to the square by the good's weight, or for a good had by a journey
/// (`JOURNEYS`) the journey's time at the wage (`journey_rate`) over the
/// journey's path (`journey_paths`), by the journey's weight
/// (`journey_weight`). With `away`, the square is read as though it lay that
/// many path units from its town, by cart and by journey alike.
fn square_prices(st: &State, C: &Content, P: &Params, cell: usize, y: &[bool], away: Option<f64>) -> Vec<f64> {
    let t = st.catch[cell] as usize;
    let d = away.unwrap_or(st.dcatch[cell]);
    let carry = crate::carriage::freight_at(st, P, t) * d;
    let path = away.or_else(|| st.far.go.get(cell).copied().filter(|v| v.is_finite())).unwrap_or(d);
    let go = st.far.journey.get(t).copied().unwrap_or(0.0) * path;
    let by = |g: usize| st.far.by_journey.get(g).copied().unwrap_or(false);
    let jw = |g: usize| st.far.journey_weight.get(g).copied().unwrap_or_else(|| journey_weight(C, g));
    (0..C.G).map(|g| st.far.prices[(t, g)] + if y[g] { 0.0 } else if by(g) { go * jw(g) } else { carry * C.weight[g] }).collect()
}

/// `c` on one square taken apart: for each good (G), the carting the
/// household pays on what it buys of it at the square (its share of each need
/// there, at the town's scale, times the rise in its price), as a share of the
/// basket's cost in town; and, apart, the re-mix: the rest of the log-sum's
/// rise, never below nothing (the log-sum is concave in the prices, so its rise
/// is at least the carting at the square's mix): what being pushed off the mix
/// it would choose in town costs the household beyond the carting. The goods'
/// parts and the re-mix sum to `c`; all nothing where `c` is not reckoned. `y`
/// is what the square yields (`yields`, or a square as the tables ask it,
/// wooded or open).
pub fn parts(st: &State, C: &Content, P: &Params, cell: usize, y: &[bool]) -> (Vec<f64>, f64) {
    parts_away(st, C, P, cell, y, None)
}

/// `parts`, with the square read as though it lay `away` path units from its
/// town (`None`: where it lies).
pub fn parts_away(st: &State, C: &Content, P: &Params, cell: usize, y: &[bool], away: Option<f64>) -> (Vec<f64>, f64) {
    let mut out = vec![0.0; C.G];
    let mut remix = 0.0;
    if !reckoned(st, cell) || st.far.unit.rows == 0 {
        return (out, remix);
    }
    let widths = crate::tree::widths(C, P);
    let serve = servers(st, C);
    let t = st.catch[cell] as usize;
    let price = square_prices(st, C, P, cell, y, away);
    let town = |g: usize| st.far.prices[(t, g)];
    let (mut sv, mut sh) = (Vec::new(), Vec::new());
    let mut w = 0.0;
    for s in 0..C.S {
        let ut = st.far.unit[(t, s)];
        let b = st.far.shares[(t, s)];
        if !(ut > 0.0 && ut.is_finite()) || !(b > 0.0) {
            continue;
        }
        let de = rise(&serve[s], widths[s], &town, &|g| price[g], &mut sv, &mut sh, &mut None);
        if !de.is_finite() {
            continue;
        }
        w += b;
        let mut carts = 0.0;
        for (k, &(g, p)) in serve[s].iter().enumerate() {
            let v0 = town(g) / p;
            // a good dear past any number at the town is bought by neither
            if !(sv[k].is_finite() && v0.is_finite()) {
                continue;
            }
            let part = b * sh[k] * (sv[k] - v0) / ut;
            out[g] += part;
            carts += part;
        }
        remix += b * de / ut - carts;
    }
    if w > 0.0 {
        out.iter_mut().for_each(|v| *v /= w);
        remix /= w;
    }
    (out, remix)
}

/// The path units beyond which a land hand is far from its market, and at
/// which the far cost is read by good in the facts: 20.
pub const FAR: f64 = 20.0;

/// The rule's series while the switch is on: the share of the land's hands
/// (each square's land hands as the year's turn set them, `cell_labor`, so one
/// figure for all twelve months; town ground left out) working beyond `FAR`
/// path units of their market.
pub fn add_series(reg: &mut crate::observer::Series, P: &Params, n_months: usize) {
    if P.people.far_cost {
        reg.add("far_hands_share", "Land hands beyond 20 path units of their market", "people", "share", n_months);
    }
}

/// The month's figure (`observer::record_month`): nothing in a run begun with
/// the switch off, which made no series for it.
pub fn record_month(st: &State, P: &Params, s: &mut crate::observer::Series, t: usize) {
    if !P.people.far_cost || !s.index.contains_key("far_hands_share") {
        return;
    }
    let (mut all, mut far) = (0.0, 0.0);
    for c in 0..st.N {
        if !reckoned(st, c) || st.urban[c] {
            continue;
        }
        let h = st.cell_labor.get(c).copied().unwrap_or(0.0);
        all += h;
        if st.dcatch[c] > FAR {
            far += h;
        }
    }
    s.set("far_hands_share", t, if all > 0.0 { far / all } else { 0.0 });
}

/// The facts of the year `c` was last reckoned at (`facts::facts`), while the
/// switch is on: `c` on every land square worked from a town (town ground
/// left out) read as though it lay `FAR` path units from its town, at its
/// town's prices, units and shares and its own yields (`parts_away`), the plain
/// mean over the squares, as `far_cost_20_Y`; and taken apart into the re-mix,
/// `far_cost_20_remix_Y`, and the carting of each good, `far_cost_20_<good>_Y`.
/// Read so, and not on the squares that do lie 20 units out, since by 1900
/// none do (`far_hands_share`). Nothing where no square is worked.
pub fn facts(r: &crate::sim::RunResult) -> Vec<(String, crate::facts::Kind, f64)> {
    let (st, C, P) = (&r.state, &r.content, &r.params);
    let mut out = Vec::new();
    if !P.people.far_cost || st.far.c.len() != st.N || st.far.unit.rows == 0 {
        return out;
    }
    let y = st.far.year;
    let (mut n, mut c_sum, mut remix_sum) = (0usize, 0.0, 0.0);
    let mut by_good = vec![0.0; C.G];
    for cell in 0..st.N {
        if !reckoned(st, cell) || st.urban[cell] {
            continue;
        }
        let (carts, remix) = parts_away(st, C, P, cell, &yields(st, C, cell), Some(FAR));
        n += 1;
        c_sum += carts.iter().sum::<f64>() + remix;
        remix_sum += remix;
        by_good.iter_mut().zip(&carts).for_each(|(a, v)| *a += v);
    }
    if n == 0 {
        return out;
    }
    let k = n as f64;
    use crate::facts::Kind::Real;
    out.push((format!("far_cost_20_{y}"), Real, c_sum / k));
    out.push((format!("far_cost_20_remix_{y}"), Real, remix_sum / k));
    for (g, v) in by_good.iter().enumerate() {
        out.push((format!("far_cost_20_{}_{y}", C.good_name[g]), Real, v / k));
    }
    out
}
