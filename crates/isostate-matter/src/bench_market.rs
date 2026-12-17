//! Stage 4: an iterative market like the game's, on the same programme the
//! simplex solves, to count the rounds it needs to come within 1 per cent of the
//! programme's prices and quantities (docs/designs/matter-core.md at v0.6.0,
//! "Computation").
//!
//! The game's markets move each good's price by its excess demand, month by
//! month, and its works back the method with the best return at the prices they
//! see. Here a round is a month of that, on a menu's rows:
//!
//! 1. Each row's cost a unit of its main good at last round's prices: its inputs,
//!    hours and rents, less its other outputs at their prices only if `credit` (a
//!    by-product sold); without it the main good bears the whole cost.
//! 2. Quantities follow demand by merit order: each good's makers, cheapest first,
//!    run until the good's final demand and the other rows' inputs are met or the
//!    site's room is used up, the rest falling to the next (with `theta` > 0 the
//!    makers share the work by a logit of their costs instead). Up to 400 sweeps of
//!    the quantities, as a month's orders pass down the chain; a sweep whose
//!    quantities run away (a loop of rows that makes more of its own inputs) is
//!    counted as blown.
//! 3. A good short of its demand raises its price by a share `lambda` of its
//!    shortage. Otherwise its price moves a share `lambda` toward its marginal cost
//!    (with `theta`, the share-weighted mean cost). A good in surplus whose own
//!    works stand idle (a by-product more than covers its use) loses a share
//!    `lambda` of its price: free disposal, reached by excess supply.
//! 4. A full site's rent moves toward the Ricardian rent: the good's price less
//!    the row's cost without rent, against the next maker in the merit order.
//!
//! What it showed (docs/designs/matter-core.md at v0.6.0, "Computation"): on rows of one
//! output iron settles within 1 per cent from the 26th round; with joint
//! products co-produced concentrates decay to nought and no demanded good
//! settles in 300 rounds, the weighted price error staying near 0.6 to 0.9.
//!
//! No price is set from the programme: the market starts with every good at an
//! hour a unit and every rent at nought.
//!
//! That is the old rule, `run`, kept as it was (`bench size ... --rule old`, the
//! default). It had two faults: a row ran only for its main good, and a full
//! site's rent was set against the next maker, usually the row from abroad at a
//! hundred times the island's price.
//!
//! # The textbook rule (`textbook`, `bench size ... --rule textbook`)
//!
//! Each price moves on its own excess demand, and each row decides on its whole
//! revenue (docs/designs/matter-market.md at v0.6.0). A round is a month:
//!
//! 1. Each row's margin at last month's prices and rents: its whole revenue (every
//!    output at its price) less its inputs, its hours and its sites' rents, over
//!    that whole cost. Fault 1 mended: no output is the row's "own".
//! 2. What the row asks of its hands: its supply scale times e^(margin / width),
//!    the exponent held within ±50 as the core's sigmoid holds its argument
//!    (isostate-core econ.rs :54). Its hands move a share `hands` of the way there
//!    each month, rising by no more than `cap` in logs above the larger of its
//!    hands and its scale: the core's works are bounded by their capacity, which
//!    grows only by investment, and the bench has neither. A row that costs nothing
//!    (drawing air or water) has an unbounded margin while what it makes has any
//!    price. A row whose cost is not a number asks for no hands at all: a NaN cost
//!    is no price, and never makes a good free.
//! 3. The month's make, all at once. Each good is shared among the rows that ask
//!    for it and the final demand in proportion to their asks, out of what is made
//!    this month; each site among its rows, out of its room. A row runs at its
//!    hands times the least share of its inputs and sites. From every row at its
//!    hands, sweeps come down to the greatest such level (at most `SWEEPS`, to a
//!    part in 10^13), so a loop of rows that feeds itself keeps running. What a row
//!    was given and could not use goes to the final demand first; the rest of what
//!    was made is thrown away (free disposal). So for each good, every month: made =
//!    taken by the rows + final demand met + thrown away.
//! 4. Each price moves by `price_step` times its relative excess demand, (asked −
//!    offered) / (asked + offered), in logs, the move held within `cap`; it never
//!    falls below `PRICE_FLOOR`, which is read as nought (free disposal). A good
//!    asked and offered in less than 10^-9 units all told does not move, as in the
//!    core (econ.rs :1550).
//! 5. Fault 2 mended: each full site's rent moves on the site's own excess demand,
//!    (asked − room) / (asked + room), by the same step, rising no further than the
//!    bid, which is what a unit of the site is worth to the row that values it most
//!    (its revenue less its cost without this site's rent, a unit of the site: the
//!    price less the row's cost). It falls on room left over, to nought below
//!    `RENT_FLOOR`. A rent at nought cannot move by a multiple, so its first step is
//!    the price's step times the excess demand, taken as a share of the bid. `ABROAD`
//!    plays no part: it is the programme's door, not the rent's yardstick.
//!
//! ## The smoothing, from the core's own monthly speeds (`Smoothing::game`)
//!
//! Read from isostate-core's source on main at f1c0b83f:
//!
//! - **The cap, 0.12 in logs a month.** `prices::MAX_STEP` (prices.rs :40) holds
//!   every price's move in a month; the old rule's step (econ.rs :1561) holds it
//!   the same. Here it holds every price's and rent's step. With an excess demand
//!   of at most 1 and a step of 0.08 it does not bind, as in the core, where 0.03
//!   + 0.08 = 0.11 is under it too.
//! - **0.08 a unit of imbalance** (`price_flow`, params.rs :809) is the price step:
//!   the core's imbalance (econ.rs :1550) is this rule's relative excess demand,
//!   with the same form, asked against arriving over their sum.
//! - **0.03 a unit of stock gap** (`price_speed`, params.rs :808) is dropped. It
//!   reads a stock's distance from its target, and the bench keeps no stocks:
//!   what a month does not take is thrown away. A stock is the sum of past
//!   imbalances, and the price, moving on each month's imbalance, already holds
//!   that sum; a second sum would need the core's markup (prices.rs :203-212) to
//!   damp it, which the bench does not copy.
//! - **The works' band, 0.04** (`util_band`, params.rs :837), is the width: the
//!   margin that moves a row's answer by a factor of e. The core reads its margin
//!   over revenue and puts it through a sigmoid of a works' capacity (econ.rs
//!   :702); the bench has no capacity (no plant, no investment), so its answer is
//!   unbounded, its scale standing where capacity stands. The core's
//!   `util_target_margin` 0.03 (params.rs :836) is left out: it stands for a
//!   normal return on plant, which the programme's hours already carry, and kept
//!   it would hold every price about 3 per cent above the programme's.
//! - **Hands move 0.35 of the way a month** (`labor_adjust_firm`, params.rs :811,
//!   taken as `kf` at econ.rs :689 and used at :703) toward what that answer asks.
//!
//! The small copy's smoothing (`Smoothing::small`): a width of 0.1 and a price
//! step of half that, 0.05, with the same cap and hands.
//!
//! What the speeds imply, for one good and one row near its answer, in logs: the
//! price moves by −(step / 2) times the activity's gap, and the hands a share h of
//! the way to e^(price's gap / width). The pair's two roots have a product of
//! 1 − h + h × step / (2 × width), and they are complex, so each month's swing is
//! that product's square root. At the game's speeds it is 1 − 0.35 + 0.35 × 0.08 /
//! 0.08 = 1 exactly: the core's `price_flow` is twice its `util_band`, and a lone
//! good swings for ever, neither growing nor dying. At the small copy's it is
//! 0.74, and a swing halves in four or five months. The core's own sigmoid is
//! half as steep at half its capacity as at its foot (its slope in logs is (1 −
//! use) / band), so a width of twice the band, 0.08 (`Smoothing::middle`), is the
//! game's speeds read at half capacity: there the product is 0.825.
//!
//! ## The starts and the scales, fixed before any run
//!
//! - **Cold:** every price an hour a unit, every rent nought (as the old rule
//!   starts), no activity, and a supply scale of `COLD_SCALE` (10) on every row.
//! - **Warm, as the game would start:** the step before's final state (its prices,
//!   rents and activities); its activities are the supply scale. A row that ran
//!   below `COLD_SCALE` at the step before, or is new at the step, takes
//!   `COLD_SCALE`, as at a cold start: the scale is never nought, so a row the
//!   step before had no use for can still come in. 1750 has no step before, so it
//!   starts cold.
//! - **Shock:** the programme's own prices, rents and activities, with demand
//!   raised by a tenth (`SHOCK`), and the warm start's scale. A measure of
//!   stability, since it starts at the answer.
//! - **The limit:** `ROUNDS`, 3,600 months, the game's 300 years. A run also stops
//!   when it is at rest by its own measure (no price, rent or activity moving by
//!   more than a part in 10^10 in a month).
//!
//! The supply scale is never the programme's activity, from any start.
//!
//! The order of things, for the record: the speeds, starts, scales and limit were
//! committed before any run. The first runs on s1-4types then showed three faults
//! of the rule as first written, mended before any run that is reported: rows that
//! cost nothing never ran (so air, and all heat, were never made); last month's
//! make as this month's supply let no loop of rows start from nothing; and the
//! clamp at ±50 let a new row leap to e^50 times its scale in a month. The third
//! mend, the hands' rise held within the cap, is the one new speed, and it is the
//! cap's own number. The core's guard on tiny goods was added with them.

use crate::lp::{Problem, Solution};

/// What the market did.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub rounds: usize,
    /// rounds until the value-weighted price error of the demanded goods and the error in the whole
    /// hours were both under 1 per cent (None: never within the rounds allowed)
    pub to_1pct: Option<usize>,
    /// rounds until the largest price error of any demanded good was under 1 per cent
    pub to_1pct_max: Option<usize>,
    pub secs: f64,
    /// each round's (weighted price error, largest price error, hours error)
    pub trace: Vec<(f64, f64, f64)>,
    pub prices: Vec<f64>,
    /// rounds whose quantities ran away (the rows chosen at that round's prices formed a loop that makes
    /// less than it takes: the Hawkins–Simon condition broken by prices, not by the menu)
    pub blown: usize,
    /// each demanded good (a row of the problem's goods) and the round from which its price stayed
    /// within 1 per cent of the programme's to the last round (None: it did not)
    pub settled: Vec<(usize, Option<usize>)>,
}

/// Run the market on a programme for at most `max_rounds`. `main` is each column's main good (a row of
/// the problem's goods); `lp_prices` and `lp_hours` the programme's answer to measure against.
#[allow(clippy::too_many_arguments)]
pub fn run(p: &Problem, main: &[usize], lp_prices: &[f64], lp_hours: f64, lambda: f64, theta: f64, credit: bool, max_rounds: usize) -> Run {
    let t0 = std::time::Instant::now();
    let ng = p.demand.len();
    let ns = p.cap.len();
    let nc = p.cost.len();
    // each good's makers (columns whose main it is), each column's main coefficient
    let mut makers: Vec<Vec<usize>> = vec![Vec::new(); ng];
    let mut a_main = vec![0.0; nc];
    for j in 0..nc {
        let i = main[j];
        if i < ng {
            let a: f64 = p.cols[j].iter().filter(|x| x.0 == i).map(|x| x.1).sum();
            if a > 0.0 {
                makers[i].push(j);
                a_main[j] = a;
            }
        }
    }
    let mut price = vec![1.0; ng];
    let mut rent = vec![0.0; ns];
    let mut x = vec![0.0; nc];
    let dem_value: Vec<f64> = (0..ng).map(|i| p.demand[i] * lp_prices[i].abs()).collect();
    let dem_total: f64 = dem_value.iter().sum::<f64>().max(1e-300);
    let mut out = Run::default();
    let mut chosen = vec![usize::MAX; ng];
    let mut unit = vec![f64::INFINITY; ng];
    let mut cost_of = vec![f64::INFINITY; nc];
    let mut order = makers.clone();
    let mut share = vec![0.0; nc];
    let mut last_out = vec![0usize; ng];
    for round in 1..=max_rounds {
        // 1. each row's cost a unit of its main good at last round's prices, and each good's cheapest
        for i in 0..ng {
            chosen[i] = usize::MAX;
            unit[i] = f64::INFINITY;
            for &j in &makers[i] {
                let mut c = p.cost[j];
                for &(g, a) in &p.cols[j] {
                    // inputs are paid; other outputs are credited only with `credit` (without it a row's
                    // whole cost falls on its main good and its by-products go free, as in the game,
                    // whose methods have one output each)
                    if g != i && (a < 0.0 || credit) {
                        c -= a * price[g];
                    }
                }
                for &(k, s) in &p.site_cols[j] {
                    c += s * rent[k];
                }
                // a cost that is not a number is no price: the row does not run and its good is not
                // made free by it (`f64::max` would have read NaN as nought, the cheapest of all)
                let u = if c.is_nan() { f64::INFINITY } else { (c / a_main[j]).max(0.0) };
                cost_of[j] = u;
                if u < unit[i] {
                    unit[i] = u;
                    chosen[i] = j;
                }
            }
        }
        // 2. quantities: each good's rows in order of their cost run to meet its demand and the other
        // rows' inputs, by-products first; a row runs no further than its sites have room for (a
        // deposit's year), and the next row takes the rest: a merit order
        for i in 0..ng {
            order[i].sort_by(|&a, &b| cost_of[a].total_cmp(&cost_of[b]).then(a.cmp(&b)));
        }
        x.iter_mut().for_each(|v| *v = 0.0);
        let mut need = vec![0.0; ng];
        let mut supply = vec![0.0; ng];
        let mut blown = false;
        for _sweep in 0..400 {
            for i in 0..ng {
                need[i] = p.demand[i];
                supply[i] = 0.0;
            }
            for j in 0..nc {
                if x[j] > 0.0 {
                    for &(g, a) in &p.cols[j] {
                        if a < 0.0 {
                            need[g] -= a * x[j];
                        } else if g != main[j] {
                            supply[g] += a * x[j];
                        }
                    }
                }
            }
            let mut room = p.cap.clone();
            let mut moved = 0.0f64;
            let mut size = 0.0f64;
            for i in 0..ng {
                let mut want = (need[i] - supply[i]).max(0.0);
                // with a logit's width, the rows share the good by their cost first (as the game's
                // households and works share a need among its goods); the rest in merit order
                if theta > 0.0 && order[i].len() > 1 {
                    let least = order[i].iter().map(|&j| cost_of[j]).fold(f64::INFINITY, f64::min);
                    if least.is_finite() {
                        let w: Vec<f64> = order[i].iter().map(|&j| if cost_of[j].is_finite() { (-(cost_of[j] / least.max(1e-300) - 1.0) / theta).exp() } else { 0.0 }).collect();
                        let tot: f64 = w.iter().sum();
                        let whole = want;
                        for (n, &j) in order[i].iter().enumerate() {
                            let mut most = whole * w[n] / tot / a_main[j];
                            for &(k, s) in &p.site_cols[j] {
                                if s > 0.0 {
                                    most = most.min((room[k] / s).max(0.0));
                                }
                            }
                            for &(k, s) in &p.site_cols[j] {
                                room[k] -= s * most;
                            }
                            share[j] = most;
                            want -= most * a_main[j];
                        }
                    }
                } else {
                    for &j in &order[i] {
                        share[j] = 0.0;
                    }
                }
                for &j in &order[i] {
                    let mut most = want / a_main[j];
                    for &(k, s) in &p.site_cols[j] {
                        if s > 0.0 {
                            most = most.min((room[k] / s).max(0.0));
                        }
                    }
                    if !cost_of[j].is_finite() {
                        most = 0.0;
                    }
                    for &(k, s) in &p.site_cols[j] {
                        room[k] -= s * most;
                    }
                    let level = most + share[j];
                    moved = moved.max((level - x[j]).abs());
                    size = size.max(level);
                    x[j] = level;
                    want -= most * a_main[j];
                }
            }
            if !(size < 1e30) {
                blown = true;
                break;
            }
            if moved <= 1e-12 * size.max(1e-300) {
                break;
            }
        }
        if blown {
            out.blown += 1;
        }
        // what each good has, all told, against what it needs
        let mut have = supply.clone();
        for j in 0..nc {
            if main[j] < ng {
                have[main[j]] += a_main[j] * x[j];
            }
        }
        // 3. prices: a good whose works run goes toward the cost of the dearest row running (the margin);
        // one in surplus with its works idle loses value
        for i in 0..ng {
            let marginal = if theta > 0.0 {
                // the mean cost of what is made, by the rows' shares
                let (mut num, mut den) = (0.0, 0.0);
                for &j in &order[i] {
                    if x[j] > 0.0 && cost_of[j].is_finite() {
                        num += x[j] * a_main[j] * cost_of[j];
                        den += x[j] * a_main[j];
                    }
                }
                if den > 0.0 { num / den } else { f64::NEG_INFINITY }
            } else {
                order[i].iter().filter(|&&j| x[j] > 0.0).map(|&j| cost_of[j]).fold(f64::NEG_INFINITY, f64::max)
            };
            let surplus = have[i] - need[i];
            if -surplus > 1e-9 * need[i].max(1e-300) {
                // short (the rows that make it are held by their sites): the price rises with the
                // shortage, as the game's prices rise with excess demand
                price[i] *= 1.0 + lambda * (-surplus / need[i]).min(1.0);
            } else if marginal.is_finite() {
                price[i] += lambda * (marginal - price[i]);
            } else if surplus > 1e-9 * need[i].max(have[i]).max(1e-300) || order[i].is_empty() {
                price[i] *= 1.0 - lambda;
            } else if unit[i].is_finite() {
                price[i] += lambda * (unit[i] - price[i]);
            }
        }
        // rents: a full site's rent goes toward what its row saves against the good's marginal row (the
        // Ricardian rent, per unit of the site); a site with room loses its rent
        let mut used = vec![0.0; ns];
        for j in 0..nc {
            if x[j] > 0.0 {
                for &(k, s) in &p.site_cols[j] {
                    used[k] += s * x[j];
                }
            }
        }
        let mut target = vec![0.0f64; ns];
        for i in 0..ng {
            let marginal = order[i].iter().filter(|&&j| x[j] > 0.0).map(|&j| cost_of[j]).fold(f64::NEG_INFINITY, f64::max);
            // the cost of the next row not running, if the margin is met by a row that is full
            let next = order[i].iter().find(|&&j| x[j] <= 0.0).map(|&j| cost_of[j]).unwrap_or(f64::INFINITY);
            for &j in &order[i] {
                if x[j] <= 0.0 {
                    continue;
                }
                for &(k, s) in &p.site_cols[j] {
                    if s > 0.0 && used[k] >= p.cap[k] * (1.0 - 1e-9) {
                        let edge = price[i].max(if next.is_finite() { next.max(marginal) } else { marginal });
                        let gap = (edge - cost_of[j]) * a_main[j] / s;
                        target[k] = target[k].max(rent[k] + gap.max(0.0));
                    }
                }
            }
        }
        for k in 0..ns {
            rent[k] += lambda * (target[k] - rent[k]);
        }
        // how far from the programme
        let hours: f64 = (0..nc).map(|j| p.cost[j] * x[j]).sum();
        let mut werr = 0.0;
        let mut maxerr = 0.0f64;
        for i in 0..ng {
            if p.demand[i] > 0.0 && lp_prices[i] > 0.0 {
                let e = (price[i] - lp_prices[i]).abs() / lp_prices[i];
                werr += dem_value[i] / dem_total * e;
                maxerr = maxerr.max(e);
            }
        }
        for i in 0..ng {
            if p.demand[i] > 0.0 && lp_prices[i] > 0.0 && (price[i] - lp_prices[i]).abs() >= 0.01 * lp_prices[i] {
                last_out[i] = round;
            }
        }
        let herr = (hours - lp_hours).abs() / lp_hours.abs().max(1e-300);
        out.trace.push((werr, maxerr, herr));
        out.rounds = round;
        if out.to_1pct.is_none() && werr < 0.01 && herr < 0.01 {
            out.to_1pct = Some(round);
        }
        if out.to_1pct_max.is_none() && maxerr < 0.01 && herr < 0.01 {
            out.to_1pct_max = Some(round);
        }
        if out.to_1pct_max.is_some() && round >= out.to_1pct_max.unwrap() + 10 {
            break;
        }
    }
    out.secs = t0.elapsed().as_secs_f64();
    for i in 0..ng {
        if p.demand[i] > 0.0 && lp_prices[i] > 0.0 {
            out.settled.push((i, (last_out[i] < out.rounds).then_some(last_out[i] + 1)));
        }
    }
    out.prices = price;
    out
}

/// The least price, hours a unit, read as nought: a good at it is free (free disposal). Below it a good's
/// whole value on the island is under a tenth of an hour a year even at 10^8 units a year (the largest
/// flows, heat in megajoules), against some 5×10^5 hours of the programme. Climbing back from it to an
/// hour a unit takes 259 months at the game's step and a full excess demand.
pub const PRICE_FLOOR: f64 = 1e-9;
/// The least rent, hours a unit of the site, read as nought.
pub const RENT_FLOOR: f64 = 1e-9;
/// The cold start's price, hours a unit, as the old rule starts.
pub const COLD_PRICE: f64 = 1.0;
/// The cold start's supply scale on every row, and the scale of a row new at a step or idle at the step
/// before: a stated uniform scale, not the programme's. Ten units a year is far below any demanded
/// good's flow (the island's least, tin, is 4×10^4 kg a year), so a row's activity is the market's doing.
pub const COLD_SCALE: f64 = 10.0;
/// The round limit: 3,600 months, the game's 300 years, so "does not settle within the game's span" is a
/// plain reading.
pub const ROUNDS: usize = 3600;
/// The shock: demand raised by a tenth.
pub const SHOCK: f64 = 1.1;
/// The most sweeps of a month's make (each row's level given what is made of what it takes).
pub const SWEEPS: usize = 1000;
/// A run is at rest when nothing moves by more than this share in a month.
pub const REST: f64 = 1e-10;

/// How fast the textbook market moves (see the module's head for each number's source).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smoothing {
    /// the margin that moves a row's answer by a factor of e
    pub width: f64,
    /// a price's (and a rent's) move in logs a unit of relative excess demand
    pub price_step: f64,
    /// the most a price or rent moves in a month, in logs
    pub cap: f64,
    /// the share of the way a row's hands move toward its answer in a month
    pub hands: f64,
    /// whether a price reads each row's effective ask of a good (what it could use given what it got of
    /// its other inputs and sites) rather than its notional one (what its hands ask)
    pub effective: bool,
}

impl Smoothing {
    /// The core's monthly speeds: `util_band` 0.04, `price_flow` 0.08, `MAX_STEP` 0.12,
    /// `labor_adjust_firm` 0.35.
    pub fn game() -> Smoothing {
        Smoothing { width: 0.04, price_step: 0.08, cap: 0.12, hands: 0.35, effective: false }
    }
    /// The small copy's: a width of 0.1 and a price step of half that.
    pub fn small() -> Smoothing {
        Smoothing { width: 0.1, price_step: 0.05, cap: 0.12, hands: 0.35, effective: false }
    }
    /// The same speeds with prices that read effective asks.
    pub fn effective(self) -> Smoothing {
        Smoothing { effective: true, ..self }
    }
    /// The game's speeds with the width read at half a works' capacity, where the core's sigmoid is half
    /// as steep as at its foot: twice `util_band`, 0.08 (reported beside the two, for what it tells).
    pub fn middle() -> Smoothing {
        Smoothing { width: 0.08, price_step: 0.08, cap: 0.12, hands: 0.35, effective: false }
    }
}

/// Where a textbook market starts: each good's price, each capped site's rent, each column's activity.
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub prices: Vec<f64>,
    pub rents: Vec<f64>,
    pub activity: Vec<f64>,
}

impl Start {
    /// The cold start: an hour a unit, no rent, nothing running.
    pub fn cold(p: &Problem) -> Start {
        Start { prices: vec![COLD_PRICE; p.demand.len()], rents: vec![0.0; p.cap.len()], activity: vec![0.0; p.cost.len()] }
    }
    /// The programme's own answer (the shock's start).
    pub fn programme(s: &Solution) -> Start {
        Start { prices: s.prices.clone(), rents: s.rents.clone(), activity: s.x.clone() }
    }
}

/// How far a month of the market stands from the programme.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measures {
    /// prices: the demanded goods' relative errors weighted by the value of their demand at the
    /// programme's prices (as the old rule weighs them), and the largest
    pub price: f64,
    pub price_max: f64,
    /// the whole hours against the programme's objective
    pub hours: f64,
    /// quantities: each row's activity against the programme's, weighted by its hours,
    /// Σ hours_j |x_j − x*_j| / Σ hours_j x*_j; then over the rows of one output and the joint rows alone
    pub quantity: f64,
    pub quantity_single: f64,
    pub quantity_joint: f64,
    /// the joint rows' revenue a unit at the market's prices against the programme's, weighted by the
    /// programme's revenue of each: Σ x*_j |v_j − v*_j| / Σ x*_j v*_j
    pub joint_value: f64,
    /// the rents against the programme's, weighted by the sites' room: Σ cap_k |r_k − r*_k| / Σ cap_k r*_k
    pub rent: f64,
}

/// What the textbook market did.
#[derive(Clone, Debug, Default)]
pub struct Textbook {
    pub rounds: usize,
    /// the first round with the weighted price error and the hours error both under 1 per cent, as the
    /// old rule counts it; and with the largest price error under 1 per cent too
    pub to_1pct: Option<usize>,
    pub to_1pct_max: Option<usize>,
    /// the round from which the weighted price and hours errors stayed under 1 per cent to the end
    pub within_from: Option<usize>,
    /// the round at which nothing moved any more (None: it moved to the end)
    pub at_rest: Option<usize>,
    pub secs: f64,
    /// each round's measures (empty when no programme was given to measure against)
    pub trace: Vec<Measures>,
    /// the state at the end: prices, rents, each row's hands (its level) and what it ran
    pub prices: Vec<f64>,
    pub rents: Vec<f64>,
    pub hands: Vec<f64>,
    pub activity: Vec<f64>,
    /// the worst books of any round: for a good, |made − taken − met − thrown| over made; for a row,
    /// |revenue − inputs − hours − rents − profit| over its revenue and costs; and the least of any of
    /// those terms (none may be negative)
    pub books_goods: f64,
    pub books_rows: f64,
    pub least_term: f64,
    /// the sweeps of the month's make: the most in any month, all told, and the months that reached
    /// `SWEEPS` before their level settled
    pub sweeps_most: usize,
    pub sweeps_total: usize,
    pub unsettled_months: usize,
}

/// The textbook market on a programme from `start`, with each row's supply `scale`, for at most
/// `max_rounds` months; `main` is each column's main good (a row of the problem's goods, or `usize::MAX`),
/// read only to tell joint rows (a kept output besides the main) in the measures; `against` is the
/// programme's answer to measure against, if it has one. The probe (docs/designs/matter-probe.md at v0.6.0) calls
/// it on its own cases.
pub fn textbook(p: &Problem, main: &[usize], start: &Start, scale: &[f64], sm: &Smoothing, against: Option<&Solution>, max_rounds: usize) -> Textbook {
    let t0 = std::time::Instant::now();
    let ng = p.demand.len();
    let ns = p.cap.len();
    let nc = p.cost.len();
    assert_eq!((start.prices.len(), start.rents.len(), start.activity.len(), scale.len(), main.len()), (ng, ns, nc, nc, nc));
    let mut price = start.prices.clone();
    let mut rent = start.rents.clone();
    let mut hands = start.activity.clone();
    let mut x = vec![0.0; nc];
    let mut made = vec![0.0; ng];
    let joint: Vec<bool> = (0..nc).map(|j| p.cols[j].iter().any(|&(i, a)| a > 0.0 && i != main[j])).collect();
    // the programme's side of the measures
    let (dem_value, dem_total, prog_hours, prog_hours_s, prog_hours_j, prog_value, prog_rent) = match against {
        Some(s) => {
            let dv: Vec<f64> = (0..ng).map(|i| p.demand[i] * s.prices[i].abs()).collect();
            let dt = dv.iter().sum::<f64>().max(1e-300);
            let h = |f: &dyn Fn(usize) -> bool| (0..nc).filter(|&j| f(j)).map(|j| p.cost[j] * s.x[j]).sum::<f64>().max(1e-300);
            let v: Vec<f64> = (0..nc).map(|j| p.cols[j].iter().filter(|x| x.1 > 0.0).map(|&(i, a)| a * s.prices[i]).sum()).collect();
            let pr = (0..ns).map(|k| p.cap[k] * s.rents[k]).sum::<f64>();
            (dv, dt, h(&|_| true), h(&|j| !joint[j]), h(&|j| joint[j]), v, pr)
        }
        None => (Vec::new(), 1.0, 1.0, 1.0, 1.0, Vec::new(), 0.0),
    };
    let mut out = Textbook { least_term: f64::INFINITY, ..Textbook::default() };
    let mut last_out = 0usize;
    let mut ask = vec![0.0; ng];
    let mut price_ask = vec![0.0; ng];
    let mut room_ask = vec![0.0; ns];
    let mut fill = vec![0.0; ng];
    let mut fill_site = vec![0.0; ns];
    let mut site_share = vec![0.0; nc];
    let mut margin = vec![0.0; nc];
    let mut profit = vec![0.0; nc];
    let mut whole = vec![0.0; nc];
    let mut bid = vec![0.0; ns];
    for round in 1..=max_rounds {
        // 1 and 2: each row's margin on its whole revenue, and its hands
        let mut moved = 0.0f64;
        for j in 0..nc {
            let (mut rev, mut inp) = (0.0, 0.0);
            for &(i, a) in &p.cols[j] {
                if a > 0.0 {
                    rev += a * price[i];
                } else {
                    inp -= a * price[i];
                }
            }
            let rents: f64 = p.site_cols[j].iter().map(|&(k, s)| s * rent[k]).sum();
            whole[j] = inp + p.cost[j] + rents;
            // a row that costs nothing (drawing air or water) has an unbounded margin while what it makes
            // has any price at all, and asks for the most the clamp allows
            profit[j] = rev - whole[j];
            margin[j] = if whole[j] == 0.0 && rev >= 0.0 { if rev > 0.0 { f64::INFINITY } else { 0.0 } } else { (rev - whole[j]) / whole[j] };
            let want = if margin[j].is_nan() || whole[j] < 0.0 { 0.0 } else { scale[j] * (margin[j] / sm.width).clamp(-50.0, 50.0).exp() };
            // a share `hands` of the way toward the answer, rising by no more than the cap in logs above
            // the larger of the hands and the scale (the bench has no capacity to bound it, and no
            // investment to build one)
            let h = (hands[j] + sm.hands * (want - hands[j])).min(hands[j].max(scale[j]) * sm.cap.exp());
            let h = if h.is_finite() { h.max(0.0) } else { 0.0 };
            moved = moved.max((h - hands[j]).abs() / h.max(hands[j]).max(1e-300));
            hands[j] = h;
        }
        // 3: what is asked of each good and site, and the share each asker gets
        for i in 0..ng {
            ask[i] = p.demand[i];
        }
        room_ask.iter_mut().for_each(|v| *v = 0.0);
        for j in 0..nc {
            for &(i, a) in &p.cols[j] {
                if a < 0.0 {
                    ask[i] -= a * hands[j];
                }
            }
            for &(k, s) in &p.site_cols[j] {
                room_ask[k] += s * hands[j];
            }
        }
        for k in 0..ns {
            fill_site[k] = if room_ask[k] > p.cap[k] { p.cap[k] / room_ask[k] } else { 1.0 };
        }
        for j in 0..nc {
            site_share[j] = p.site_cols[j].iter().filter(|x| x.1 > 0.0).map(|x| fill_site[x.0]).fold(1.0, f64::min);
            x[j] = hands[j] * site_share[j];
        }
        // the month's make, all at once: each row runs at its hands times the least share it gets of its
        // sites and of the goods it takes, each good shared among those who ask for it, in proportion to
        // their asks, out of what is made this month. From every row at its hands the sweeps come down to
        // the greatest such level (a loop of rows that feeds itself keeps running), to a part in 10^13
        let mut sweeps = 0;
        loop {
            made.iter_mut().for_each(|v| *v = 0.0);
            for j in 0..nc {
                for &(i, a) in &p.cols[j] {
                    if a > 0.0 {
                        made[i] += a * x[j];
                    }
                }
            }
            sweeps += 1;
            if sweeps > SWEEPS {
                out.unsettled_months += 1;
                break;
            }
            for i in 0..ng {
                fill[i] = if ask[i] > made[i] { made[i] / ask[i] } else { 1.0 };
            }
            let mut change = 0.0f64;
            for j in 0..nc {
                let mut f = site_share[j];
                for &(i, a) in &p.cols[j] {
                    if a < 0.0 {
                        f = f.min(fill[i]);
                    }
                }
                let v = hands[j] * f;
                change = change.max((x[j] - v).abs() / x[j].max(1e-300));
                x[j] = v;
            }
            if change <= 1e-13 {
                // made once more from the level found, for the books
                made.iter_mut().for_each(|v| *v = 0.0);
                for j in 0..nc {
                    for &(i, a) in &p.cols[j] {
                        if a > 0.0 {
                            made[i] += a * x[j];
                        }
                    }
                }
                break;
            }
        }
        out.sweeps_most = out.sweeps_most.max(sweeps);
        out.sweeps_total += sweeps;
        for i in 0..ng {
            fill[i] = if ask[i] > made[i] { made[i] / ask[i] } else { 1.0 };
        }
        // what each row took, and what it was given and could not use
        let mut taken = vec![0.0; ng];
        let mut left = vec![0.0; ng];
        for j in 0..nc {
            for &(i, a) in &p.cols[j] {
                if a < 0.0 {
                    taken[i] -= a * x[j];
                    left[i] -= a * (fill[i] * hands[j] - x[j]);
                }
            }
        }
        // the goods' books: made = taken + final demand met + thrown away
        for i in 0..ng {
            let given = fill[i] * p.demand[i];
            let met = (given + left[i]).min(p.demand[i]);
            let thrown = made[i] - fill[i] * ask[i] + left[i] - (met - given);
            if made[i] > 0.0 {
                out.books_goods = out.books_goods.max((made[i] - taken[i] - met - thrown).abs() / made[i]);
                out.least_term = out.least_term.min(taken[i].min(met).min(thrown).min(left[i]) / made[i]);
            } else {
                // nothing made: nothing may be taken, met or thrown
                out.books_goods = out.books_goods.max(taken[i].abs() + met.abs() + thrown.abs());
            }
        }
        // the rows' books at the month's prices: revenue = inputs + hours + rents + profit
        for j in 0..nc {
            if x[j] <= 0.0 {
                continue;
            }
            let (mut rev, mut inp) = (0.0, 0.0);
            for &(i, a) in &p.cols[j] {
                if a > 0.0 {
                    rev += a * price[i] * x[j];
                } else {
                    inp -= a * price[i] * x[j];
                }
            }
            let hours = p.cost[j] * x[j];
            let rents: f64 = p.site_cols[j].iter().map(|&(k, s)| s * rent[k] * x[j]).sum();
            let earned = profit[j] * x[j];
            let gap = (rev - inp - hours - rents - earned).abs() / rev.max(inp + hours + rents).max(1e-300);
            out.books_rows = out.books_rows.max(gap);
        }
        // what is asked, for the prices: each row's notional ask (its hands), or with `effective` what it
        // could use given what it got of its other inputs and its sites (Clower's effective demand)
        if sm.effective {
            for i in 0..ng {
                price_ask[i] = p.demand[i];
            }
            for j in 0..nc {
                // the least and second least share among the row's inputs
                let (mut lo, mut lo2, mut at) = (f64::INFINITY, f64::INFINITY, usize::MAX);
                for &(i, a) in &p.cols[j] {
                    if a < 0.0 {
                        if fill[i] < lo {
                            lo2 = lo;
                            lo = fill[i];
                            at = i;
                        } else if fill[i] < lo2 {
                            lo2 = fill[i];
                        }
                    }
                }
                for &(i, a) in &p.cols[j] {
                    if a < 0.0 {
                        let other = if i == at { lo2 } else { lo };
                        price_ask[i] -= a * hands[j] * site_share[j].min(other).min(1.0);
                    }
                }
            }
        } else {
            price_ask.copy_from_slice(&ask);
        }
        // 4: prices on their own excess demand, offered being what was made this month; a good asked and
        // offered in less than 1e-9 units all told does not move, as in the core (econ.rs :1550)
        for i in 0..ng {
            let (a, o) = (price_ask[i], made[i]);
            if a + o > 1e-9 {
                let step = (sm.price_step * (a - o) / (a + o)).clamp(-sm.cap, sm.cap);
                let np = (price[i] * step.exp()).max(PRICE_FLOOR);
                moved = moved.max((np / price[i]).ln().abs());
                price[i] = np;
            }
        }
        // 5: rents on the site's own excess demand, rising no further than the bid (at the month's
        // prices, the ones the rows decided on)
        bid.iter_mut().for_each(|v| *v = f64::NEG_INFINITY);
        for j in 0..nc {
            if p.site_cols[j].is_empty() || !profit[j].is_finite() {
                continue;
            }
            for &(k, s) in &p.site_cols[j] {
                if s > 0.0 {
                    // what a unit of the site is worth to this row: its profit before this site's rent
                    bid[k] = bid[k].max((profit[j] + s * rent[k]) / s);
                }
            }
        }
        for k in 0..ns {
            let (a, c) = (room_ask[k], p.cap[k]);
            if a + c <= 0.0 {
                continue;
            }
            let e = (a - c) / (a + c);
            let r0 = rent[k];
            let r = if e > 0.0 {
                if rent[k] < RENT_FLOOR {
                    (sm.price_step * e).min(sm.cap) * bid[k].max(0.0)
                } else {
                    let up = rent[k] * (sm.price_step * e).min(sm.cap).exp();
                    if rent[k] >= bid[k] { rent[k] } else { up.min(bid[k]) }
                }
            } else {
                let down = rent[k] * (sm.price_step * e).max(-sm.cap).exp();
                if down < RENT_FLOOR { 0.0 } else { down }
            };
            moved = moved.max((r - r0).abs() / r.max(r0).max(1e-300));
            rent[k] = r;
        }
        // how far from the programme
        if let Some(s) = against {
            let mut m = Measures::default();
            for i in 0..ng {
                if p.demand[i] > 0.0 && s.prices[i] > 0.0 {
                    let e = (price[i] - s.prices[i]).abs() / s.prices[i];
                    m.price += dem_value[i] / dem_total * e;
                    m.price_max = m.price_max.max(e);
                }
            }
            let hours: f64 = (0..nc).map(|j| p.cost[j] * x[j]).sum();
            m.hours = (hours - s.objective).abs() / s.objective.abs().max(1e-300);
            let (mut q, mut qs, mut qj, mut jv, mut jv0) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for j in 0..nc {
                let d = p.cost[j] * (x[j] - s.x[j]).abs();
                q += d;
                if joint[j] {
                    qj += d;
                    let v: f64 = p.cols[j].iter().filter(|x| x.1 > 0.0).map(|&(i, a)| a * price[i]).sum();
                    jv += s.x[j] * (v - prog_value[j]).abs();
                    jv0 += s.x[j] * prog_value[j];
                } else {
                    qs += d;
                }
            }
            m.quantity = q / prog_hours;
            m.quantity_single = qs / prog_hours_s;
            m.quantity_joint = qj / prog_hours_j;
            m.joint_value = if jv0 > 0.0 { jv / jv0 } else { 0.0 };
            m.rent = if prog_rent > 0.0 { (0..ns).map(|k| p.cap[k] * (rent[k] - s.rents[k]).abs()).sum::<f64>() / prog_rent } else { 0.0 };
            if m.price >= 0.01 || m.hours >= 0.01 {
                last_out = round;
            }
            if out.to_1pct.is_none() && m.price < 0.01 && m.hours < 0.01 {
                out.to_1pct = Some(round);
            }
            if out.to_1pct_max.is_none() && m.price_max < 0.01 && m.hours < 0.01 {
                out.to_1pct_max = Some(round);
            }
            out.trace.push(m);
        }
        out.rounds = round;
        if moved <= REST {
            out.at_rest = Some(round);
            break;
        }
    }
    out.secs = t0.elapsed().as_secs_f64();
    if against.is_some() && last_out < out.rounds {
        out.within_from = Some(last_out + 1);
    }
    out.prices = price;
    out.rents = rent;
    out.hands = hands;
    out.activity = x;
    out
}
