//! The reckoning: what a thing costs to make here (docs/rules/reckoning.md,
//! docs/designs/reckoning.md, piece 1).
//!
//! At each year's end, for every town and every good, the cheaper of two: made
//! here by the cheapest way the town knows, its inputs at their own reckoned
//! cost, its hours at the town's wage of the year, its ground at the year's
//! rent and its plant at the rate (`hurdle`, 12%) and its wear; or brought from
//! the town where it is cheapest, with the carriage. Each reckoned price comes
//! apart into four parts, hours, ground, waiting and carriage, which add up to
//! it, and says where it comes from: a way of making (a method or a land
//! sector) or a town.
//!
//! It watches. Nothing in the economy reads `State::reckoning`, no random
//! number is drawn, and a run with it on is the same run, to the byte, as one
//! with it off (`tests/reckoning.rs`). The gauges read it, town by town
//! (`gauges.rs`). It needs the books: with `accounts.enabled` off it does
//! nothing.

use serde::{Deserialize, Serialize};

use crate::accounts::{self, KG, KL, KT};
use crate::content::Content;
use crate::params::Params;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReckoningParams {
    /// Reckon each year what every good costs to make in every town (needs `accounts.enabled`).
    pub enabled: bool,
}

impl crate::params::Rule for ReckoningParams {
    const SWITCH: Option<&'static str> = Some("enabled");
}

impl Default for ReckoningParams {
    /// Off: the game without this rule.
    fn default() -> ReckoningParams {
        ReckoningParams { enabled: false }
    }
}

impl ReckoningParams {
    /// The game's reckoning.
    pub fn game() -> ReckoningParams {
        ReckoningParams { enabled: true }
    }
}

/// The four parts of a reckoned price, in the order `Year::parts` keeps them.
pub const PARTS: [&str; 4] = ["hours", "ground", "waiting", "carriage"];

/// The most passes over the towns before the reckoning stops; in the game's
/// content it settles in a few dozen.
pub const PASSES: usize = 200;

/// The passes stop when no price moved by more than this share in the last.
pub const SETTLED: f64 = 1e-7;

/// Where a reckoned price comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// no way to make it here or bring it
    None,
    /// made here in works by this method
    Method(usize),
    /// made here on the land by this sector
    Sector(usize),
    /// brought from this town
    Town(usize),
}

impl Source {
    /// The number the record keeps: 0 for none, then the methods, the
    /// sectors and the towns, each from one.
    pub fn code(self, M: usize, NS: usize) -> u32 {
        match self {
            Source::None => 0,
            Source::Method(m) => 1 + m as u32,
            Source::Sector(s) => 1 + (M + s) as u32,
            Source::Town(t) => 1 + (M + NS + t) as u32,
        }
    }

    pub fn of_code(code: u32, M: usize, NS: usize) -> Source {
        let c = code as usize;
        if c == 0 {
            Source::None
        } else if c <= M {
            Source::Method(c - 1)
        } else if c <= M + NS {
            Source::Sector(c - 1 - M)
        } else {
            Source::Town(c - 1 - M - NS)
        }
    }
}

/// One year's reckoning, every town's place by every good, `[T * G]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Year {
    pub year: i64,
    /// The reckoned price; NaN where the town can neither make it nor bring it.
    pub price: Vec<f64>,
    /// Its four parts (`PARTS`), `[T * G * 4]`; they add up to the price.
    pub parts: Vec<f64>,
    /// Of the hours, those whose work no machine may do (the class of
    /// presence, `tasks::PRESENCE`), along the whole chain: the gauges' floor.
    pub presence: Vec<f64>,
    /// Where it comes from (`Source::code`).
    pub from: Vec<u32>,
    /// The year's market price, the books' (NaN where it had none).
    pub market: Vec<f64>,
    /// Passes over the towns the reckoning took to settle.
    pub passes: usize,
}

impl Year {
    pub fn at(&self, G: usize, t: usize, g: usize) -> Option<f64> {
        self.price.get(t * G + g).copied().filter(|p| p.is_finite())
    }

    pub fn parts_at(&self, G: usize, t: usize, g: usize) -> [f64; 4] {
        let k = (t * G + g) * 4;
        [self.parts[k], self.parts[k + 1], self.parts[k + 2], self.parts[k + 3]]
    }

    /// The market price over the reckoned less one: above nothing where the
    /// good sells for more than it costs to make or bring.
    pub fn gap(&self, G: usize, t: usize, g: usize) -> Option<f64> {
        let r = self.at(G, t, g)?;
        let p = self.market.get(t * G + g).copied().filter(|p| p.is_finite() && *p > 0.0)?;
        (r > 0.0).then(|| p / r - 1.0)
    }
}

/// `State::reckoning`: empty while the rule is off.
#[derive(Clone, Debug, Default)]
pub struct Reckoning {
    /// Set by `init` when `reckoning.enabled` and `accounts.enabled`.
    pub on: bool,
    /// The town slots and goods each year below is laid out over.
    pub towns: usize,
    pub goods: usize,
    /// The first year reckoned.
    pub first: i64,
    /// Every year's reckoned price from `first`, `[year][T][G]`, NaN for none.
    pub prices: Vec<f32>,
    /// Every year's four parts as shares of the price, 0 to 255, `[year][T][G][4]`.
    pub shares: Vec<u8>,
    /// Every year's `Source::code`, `[year][T][G]`.
    pub from: Vec<u32>,
    /// The last year whole.
    pub last: Option<Year>,
    /// The spells of the gaps (`SPELL`): for each town and good, `[T][G]`, the
    /// first year of the spell open there, or -1.
    pub open: Vec<i64>,
    /// The years of every spell closed, in the order they closed.
    pub closed: Vec<i64>,
    /// The speed a gap closes at in the region, a year: one over the median
    /// spell so far (`median_spell`), nought while none has been seen.
    pub speed: f64,
}

/// A spell is the years a town's market price of a good stands above this
/// many times its reckoned price (the report's measure since 19 December 2026).
pub const SPELL: f64 = 2.0;

impl Reckoning {
    /// Years kept.
    pub fn years(&self) -> usize {
        let n = self.towns * self.goods;
        if n == 0 { 0 } else { self.prices.len() / n }
    }

    /// The reckoned price of good `g` in town `t` in `year`, if it had one.
    pub fn price(&self, year: i64, t: usize, g: usize) -> Option<f64> {
        let k = usize::try_from(year - self.first).ok()?;
        if k >= self.years() || t >= self.towns || g >= self.goods {
            return None;
        }
        self.prices.get((k * self.towns + t) * self.goods + g).map(|&p| p as f64).filter(|p| p.is_finite())
    }
}

/// Make ready (`sim::start_from`, after the books open).
pub fn init(st: &mut State, P: &Params) {
    if !(P.reckoning.enabled && P.accounts.enabled) {
        return;
    }
    st.reckoning = Reckoning { on: true, ..Reckoning::default() };
}

/// Reckon the year the books have just closed (`sim::end_year`, before the gauges).
pub fn close_year(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !st.reckoning.on || !st.acct.on || st.acct.hist.n == 0 {
        return;
    }
    let y = reckon(st, C, P, year);
    let rk = &mut st.reckoning;
    let (T, G) = (st.T_max, C.G);
    if rk.years() == 0 {
        rk.towns = T;
        rk.goods = G;
        rk.first = year;
    }
    // a year skipped (none is, but a record must never slide) is kept as none
    while (rk.first + rk.years() as i64) < year {
        rk.prices.extend(std::iter::repeat_n(f32::NAN, T * G));
        rk.shares.extend(std::iter::repeat_n(0u8, T * G * 4));
        rk.from.extend(std::iter::repeat_n(0u32, T * G));
    }
    for k in 0..T * G {
        let p = y.price[k];
        rk.prices.push(p as f32);
        for j in 0..4 {
            let s = if p.is_finite() && p > 0.0 { y.parts[k * 4 + j] / p } else { 0.0 };
            rk.shares.push((s.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
    }
    rk.from.extend_from_slice(&y.from);
    // the spells: one opens where the market stands above `SPELL` times the
    // reckoned price, and closes the first year it does not, or its town goes
    if rk.open.len() != T * G {
        rk.open = vec![-1; T * G];
    }
    for t in 0..T {
        let active = st.town_active.get(t).copied().unwrap_or(false);
        for g in 0..G {
            let k = t * G + g;
            let over = active && y.gap(G, t, g).is_some_and(|gap| gap > SPELL - 1.0);
            if over && rk.open[k] < 0 {
                rk.open[k] = year;
            } else if !over && rk.open[k] >= 0 {
                rk.closed.push(year - rk.open[k]);
                rk.open[k] = -1;
            }
        }
    }
    rk.speed = median_spell(&rk.closed, rk.open.iter().filter(|&&f| f >= 0).map(|&f| year + 1 - f)).map_or(0.0, |m| 1.0 / m);
    rk.last = Some(y);
}

/// The median of the spells' years, the closed ones and the open ones counted
/// to the year after the last (which are known only to last at least that
/// long), by the product-limit (Kaplan and Meier's): the first length at which
/// half the spells have closed. Where fewer than half have closed by the
/// longest seen, that length. None where there are none.
pub fn median_spell(closed: &[i64], open: impl Iterator<Item = i64>) -> Option<f64> {
    // (length, closed) sorted by length, the closed first at a tie
    let mut all: Vec<(i64, bool)> = closed.iter().map(|&n| (n, true)).chain(open.map(|n| (n, false))).collect();
    if all.is_empty() {
        return None;
    }
    all.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    let mut left = all.len() as f64;
    let mut surviving = 1.0;
    let mut i = 0;
    while i < all.len() {
        let n = all[i].0;
        let (mut ended, mut here) = (0.0, 0.0);
        while i < all.len() && all[i].0 == n {
            ended += all[i].1 as u8 as f64;
            here += 1.0;
            i += 1;
        }
        surviving *= 1.0 - ended / left;
        left -= here;
        if surviving <= 0.5 {
            return Some(n.max(1) as f64);
        }
    }
    Some(all[all.len() - 1].0.max(1) as f64)
}

/// The goods a works in each town could make (a method the town knows makes
/// it, and every good it buys has a price there) with no reckoned price there
/// in the last year: the town-goods, and the
/// goods so in some town.
pub fn makeable_unpriced(st: &State, C: &Content) -> (usize, usize) {
    let Some(y) = last(st) else { return (0, 0) };
    let G = C.G;
    let (mut pairs, mut goods) = (0, vec![false; G]);
    for t in (0..st.T_max.min(st.town_active.len())).filter(|&t| st.town_active[t]) {
        let mut can = vec![false; G];
        for m in (0..C.M).filter(|&m| st.know[(t, m)] > crate::prices::KNOWN && crate::prices::can_source(st, C, t, m)) {
            for &(g, q) in &C.method_outputs[m] {
                if q > 0.0 {
                    can[g] = true;
                }
            }
        }
        for g in (0..G).filter(|&g| can[g] && y.at(G, t, g).is_none()) {
            pairs += 1;
            goods[g] = true;
        }
    }
    (pairs, goods.iter().filter(|&&b| b).count())
}

/// The last year's reckoning (None while it is off or empty).
pub fn last(st: &State) -> Option<&Year> {
    st.reckoning.last.as_ref()
}

/// One way of making in one town: what a run takes and gives.
struct Way {
    from: Source,
    /// goods used up a run (materials, the machines' run goods, the land's machinery)
    inputs: Vec<(usize, f64)>,
    /// heat a run, bought as the cheapest fuel
    heat: f64,
    /// plant a run of capacity, by good: its value pays the rate and its wear is used up
    plant: Vec<(usize, f64)>,
    /// hours, ground and carriage a run, in money, and of the hours the presence
    hours: f64,
    ground: f64,
    carriage: f64,
    presence: f64,
    /// each output, its yield a run and its share of the run's cost
    outputs: Vec<(usize, f64, f64)>,
}

/// The whole reckoning of one year, read off the state and the books just
/// closed. It reads and writes nothing else.
pub fn reckon(st: &State, C: &Content, P: &Params, year: i64) -> Year {
    let b = &st.acct;
    let rec = b.year(b.hist.n - 1).expect("the year the books have just closed");
    let (T, G, NS, M) = (st.T_max, C.G, C.NS, C.M);
    let f = |v: f32| v as f64;
    let gcol = |name: &str| accounts::GOODS_FIELDS.iter().position(|&n| n == name).expect("a goods column");
    let tcol = |name: &str| accounts::TOWN_FIELDS.iter().position(|&n| n == name).expect("a town column");
    let lcol = |name: &str| accounts::LAND_FIELDS.iter().position(|&n| n == name).expect("a land column");
    let (g_price, g_land) = (gcol("price"), gcol("land"));
    let towns: Vec<usize> = (0..T.min(st.town_active.len())).filter(|&t| st.town_active[t]).collect();
    let good = |t: usize, g: usize, c: usize| f(rec.goods[(t * G + g) * KG + c]);
    // the year's market price, and the one the outputs of a run share its cost by
    let market = |t: usize, g: usize| {
        let p = good(t, g, g_price);
        if p > 0.0 { p } else { f64::NAN }
    };
    let worth = |t: usize, g: usize| {
        let p = market(t, g);
        if p.is_finite() {
            p
        } else if st.price.data.len() == T * G && st.price[(t, g)] > 0.0 {
            st.price[(t, g)]
        } else {
            C.base_price[g]
        }
    };
    let shares_of = |t: usize, outs: &[(usize, f64)]| -> Vec<(usize, f64, f64)> {
        let v: Vec<f64> = outs.iter().map(|&(g, y)| (y * worth(t, g)).max(0.0)).collect();
        let sum: f64 = v.iter().sum();
        outs.iter().zip(&v).filter(|((_, y), _)| *y > 0.0).map(|(&(g, y), &v)| (g, y, if sum > 0.0 { v / sum } else { 1.0 / outs.len() as f64 })).collect()
    };
    let rate = P.hurdle;
    let wear = P.depreciation;
    let care = crate::care::method(C);
    let presence_of = |m: usize| C.tasks.method.get(m).map_or(0.0, |s| s[crate::tasks::PRESENCE]);
    // each method's materials and plant, the goods its recipe names
    let m_inputs: Vec<Vec<(usize, f64)>> = (0..M).map(|m| (0..G).filter(|&g| C.m_in[(m, g)] != 0.0).map(|g| (g, C.m_in[(m, g)])).collect()).collect();
    let m_plant: Vec<Vec<(usize, f64)>> = (0..M).map(|m| (0..G).filter(|&g| C.m_cap[(m, g)] != 0.0).map(|g| (g, C.m_cap[(m, g)])).collect()).collect();

    // ---- the ways each town knows
    let mut ways: Vec<Vec<Way>> = (0..T).map(|_| Vec::new()).collect();
    let bids_ok = st.bids.rows == NS && st.bids.cols == st.N && st.lam.rows == NS + 1 && st.lam.cols == st.N;
    for &t in &towns {
        let wage = {
            let w = f(rec.towns[t * KT + tcol("wage")]);
            if w > 0.0 { w } else { st.wage.get(t).copied().unwrap_or(0.0) }
        };
        if !(wage > 0.0) {
            continue;
        }
        // works: ground at the town's mean rent of a cell a works may stand on
        let cells = crate::firms::standable_cells(st, t);
        let rent_cell = if cells.is_empty() { 0.0 } else { cells.iter().map(|&c| st.land_rent_only[c].max(0.0)).sum::<f64>() / cells.len() as f64 };
        let scale = crate::city::scale(st, t).unwrap_or(1.0);
        for m in 0..M {
            let k = st.know[(t, m)];
            if !(k > crate::prices::KNOWN) {
                continue;
            }
            let K = C.m_K0[m];
            let prod = st.method_A[m] * (0.5 + 0.5 * k) * scale;
            let (fac, heat, mut l) = crate::econ::unit_factors(C, care, m, K, prod);
            if !(fac.is_finite() && heat.is_finite() && l.is_finite()) {
                continue;
            }
            let mut inputs: Vec<(usize, f64)> = m_inputs[m].iter().map(|&(g, q)| (g, q * fac)).collect();
            let mut plant = m_plant[m].clone();
            // tasks: the town's machines, where they hold a part of the work
            if let Some(adj) = crate::tasks::at_target(st, C, P, t, m) {
                let base = l;
                l = base * adj.factor;
                inputs.extend(adj.run.iter().map(|&(g, v)| (g, base * v)));
                plant.extend(adj.plant.iter().map(|&(g, v)| (g, base * v)));
            }
            let foot = crate::works::land_take(C, P, m, K);
            let hours = l * wage;
            ways[t].push(Way {
                from: Source::Method(m),
                inputs,
                heat,
                plant,
                hours,
                ground: rent_cell * foot / K.max(1e-12),
                carriage: 0.0,
                presence: hours * presence_of(m),
                outputs: shares_of(t, &C.method_outputs[m]),
            });
        }
        // the land: its year in the books, a run at a time
        let land_paid: f64 = (0..NS).map(|s| f(rec.land[(t * NS + s) * KL + lcol("inputs")]).max(0.0)).sum();
        let land_goods: Vec<(usize, f64)> = (0..G).map(|g| (g, good(t, g, g_land))).filter(|x| x.1 > 0.0).collect();
        for s in 0..NS {
            let r = &rec.land[(t * NS + s) * KL..(t * NS + s + 1) * KL];
            let out = f(r[lcol("out")]);
            if !(out > 0.0) {
                continue;
            }
            // the ground: what the land market says the sector's ground rents for
            // (its bid on its share of each cell), or, for a working that bids for
            // no surface, the royalty the books say it paid
            let mut ground = 0.0;
            if bids_ok && !C.sector_mine[s] {
                let month: f64 = (0..st.N).filter(|&c| st.catch[c] == t as i64).map(|c| st.bids[(s, c)].max(0.0) * st.lam[(s, c)]).sum();
                ground = 12.0 * month / out;
            }
            if !(ground > 0.0) {
                ground = f(r[lcol("rent")]).max(0.0) / out;
            }
            let share = if land_paid > 0.0 { f(r[lcol("inputs")]).max(0.0) / land_paid } else { 0.0 };
            ways[t].push(Way {
                from: Source::Sector(s),
                inputs: land_goods.iter().map(|&(g, q)| (g, share * q / out)).filter(|x| x.1 > 0.0).collect(),
                heat: 0.0,
                plant: Vec::new(),
                hours: f(r[lcol("wages")]).max(0.0) / out,
                ground,
                carriage: f(r[lcol("carting")]).max(0.0) / out,
                presence: 0.0,
                outputs: shares_of(t, &C.sector_outputs[s]),
            });
        }
    }

    // ---- carriage between towns: a unit's freight from s to t, and the handling
    let traded = crate::tree::traded_goods(C);
    let freight: Vec<f64> = (0..T).map(|s| if st.town_active.get(s).copied().unwrap_or(false) { crate::carriage::freight_at(st, P, s) } else { 0.0 }).collect();
    let links: Vec<Vec<(usize, f64)>> = (0..T)
        .map(|t| towns.iter().copied().filter(|&s| s != t).map(|s| (s, st.town_cost[(s, t)])).filter(|x| x.1.is_finite()).collect())
        .collect();

    // ---- the passes. Each price is the cheapest of the ways to make it here and the
    // towns to bring it from, at the prices of the pass before. A chain may close on
    // itself (ore is dug with machinery made of iron made of ore), so the passes start
    // from last year's reckoning, or the year's market prices where there is none, and
    // go until no price moves; a price that was only ever a starting one and has no way
    // under it goes. The parts: hours, ground, waiting, carriage, and the presence
    // among the hours.
    let mut price = vec![f64::INFINITY; T * G];
    let mut parts = vec![[0.0f64; 5]; T * G];
    let mut from = vec![Source::None; T * G];
    let before = st.reckoning.last.as_ref().filter(|y| y.price.len() == T * G);
    for &t in &towns {
        for g in 0..G {
            let k = t * G + g;
            let p = before.map_or(f64::NAN, |y| y.price[k]);
            let p = if p.is_finite() && p > 0.0 { p } else { market(t, g) };
            if p.is_finite() {
                price[k] = p;
                parts[k] = [p, 0.0, 0.0, 0.0, 0.0];
            }
        }
    }
    let fuels = &C.fuel_goods;
    let mut passes = 0;
    let (mut next, mut next_parts, mut next_from) = (vec![f64::INFINITY; G], vec![[0.0f64; 5]; G], vec![Source::None; G]);
    for pass in 0..PASSES {
        passes = pass + 1;
        let mut moved: f64 = 0.0;
        let mut changed = false;
        for &t in &towns {
            next.fill(f64::INFINITY);
            next_from.fill(Source::None);
            // a good with no reckoned price in this pass: the way borrows its market
            // price instead (`borrowed`), and drops out only where it has neither
            let lend = |g: usize| market(t, g);
            // heat at its cheapest fuel here
            let heat_unit = fuels
                .iter()
                .filter_map(|&g| {
                    let p = if price[t * G + g].is_finite() { price[t * G + g] } else { lend(g) };
                    (C.heat[g] > 0.0 && p.is_finite()).then(|| (p / C.heat[g], g))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            'ways: for w in &ways[t] {
                let mut x = [w.hours, w.ground, 0.0, w.carriage, w.presence];
                // what the way pays at market prices for goods with no reckoned price
                let mut borrowed = 0.0;
                for &(g, q) in &w.inputs {
                    let k = t * G + g;
                    if !price[k].is_finite() {
                        let p = lend(g);
                        if !p.is_finite() {
                            continue 'ways;
                        }
                        borrowed += q * p;
                        continue;
                    }
                    for j in 0..5 {
                        x[j] += q * parts[k][j];
                    }
                }
                if w.heat > 0.0 {
                    let Some((unit, fg)) = heat_unit else { continue };
                    let q = w.heat / C.heat[fg];
                    if price[t * G + fg].is_finite() {
                        for j in 0..5 {
                            x[j] += q * parts[t * G + fg][j];
                        }
                    } else {
                        borrowed += w.heat * unit;
                    }
                }
                // the plant: a year's rate on its worth, and its wear, over a year of runs
                let mut worth = 0.0;
                for &(g, q) in &w.plant {
                    let k = t * G + g;
                    if !price[k].is_finite() {
                        let p = lend(g);
                        if !p.is_finite() {
                            continue 'ways;
                        }
                        worth += q * p;
                        borrowed += wear / 12.0 * q * p;
                        continue;
                    }
                    worth += q * price[k];
                    for j in 0..5 {
                        x[j] += wear / 12.0 * q * parts[k][j];
                    }
                }
                x[2] += rate / 12.0 * worth;
                // a borrowed price is not known to be hours, ground, waiting or carriage:
                // it is shared among them as the rest of the way's cost is (all hours
                // where the way has no other cost)
                if borrowed > 0.0 {
                    let known = x[0] + x[1] + x[2] + x[3];
                    if known > 0.0 {
                        let f = 1.0 + borrowed / known;
                        x.iter_mut().for_each(|v| *v *= f);
                    } else {
                        x[0] += borrowed;
                    }
                }
                let total = x[0] + x[1] + x[2] + x[3];
                if !(total.is_finite() && total > 0.0) {
                    continue;
                }
                for &(g, y, share) in &w.outputs {
                    let unit = total * share / y;
                    if unit > 0.0 && unit < next[g] {
                        next[g] = unit;
                        let s = share / y;
                        next_parts[g] = [x[0] * s, x[1] * s, x[2] * s, x[3] * s, x[4] * s];
                        next_from[g] = w.from;
                    }
                }
            }
            // brought from the town where it is cheapest, of the towns that make it
            // (by way of a third town is not tried: the path's cost between two towns
            // is already the shortest there is)
            for &g in &traded {
                for &(s, cost) in &links[t] {
                    let ks = s * G + g;
                    let p = price[ks];
                    if !p.is_finite() || matches!(from[ks], Source::Town(_) | Source::None) {
                        continue;
                    }
                    let carriage = P.handling * p + freight[s] * C.weight[g] * cost;
                    let unit = p + carriage;
                    if unit > 0.0 && unit < next[g] {
                        next[g] = unit;
                        let ps = parts[ks];
                        next_parts[g] = [ps[0], ps[1], ps[2], ps[3] + carriage, ps[4]];
                        next_from[g] = Source::Town(s);
                    }
                }
            }
            for g in 0..G {
                let k = t * G + g;
                let (old, new) = (price[k], next[g]);
                if old.is_finite() != new.is_finite() {
                    changed = true;
                } else if new.is_finite() {
                    moved = moved.max((new - old).abs() / new);
                }
                if new.is_finite() {
                    let p = next_parts[g];
                    price[k] = p[0] + p[1] + p[2] + p[3];
                    parts[k] = p;
                } else {
                    price[k] = f64::INFINITY;
                    parts[k] = [0.0; 5];
                }
                from[k] = next_from[g];
            }
        }
        if !changed && moved < SETTLED {
            break;
        }
    }

    let mut y = Year {
        year,
        price: vec![f64::NAN; T * G],
        parts: vec![0.0; T * G * 4],
        presence: vec![0.0; T * G],
        from: vec![0; T * G],
        market: vec![f64::NAN; T * G],
        passes,
    };
    for &t in &towns {
        for g in 0..G {
            let k = t * G + g;
            y.market[k] = market(t, g);
            if price[k].is_finite() {
                // (the price is the sum of its parts, so that they add up to it to the bit)
                let p = parts[k];
                y.price[k] = p[0] + p[1] + p[2] + p[3];
                y.parts[k * 4..k * 4 + 4].copy_from_slice(&p[..4]);
                y.presence[k] = p[4];
                y.from[k] = from[k].code(M, NS);
            }
        }
    }
    y
}

/// One line of the widest gaps between what a good sells for and what it
/// costs to make or bring, for the report.
#[derive(Clone, Debug, PartialEq)]
pub struct Gap {
    pub town: usize,
    pub good: usize,
    pub market: f64,
    pub reckoned: f64,
    /// market over reckoned, less one
    pub gap: f64,
}

/// The `n` widest gaps of the last year, by how far the market stands off
/// the reckoned price either way (by the log of their ratio).
pub fn widest_gaps(st: &State, C: &Content, n: usize) -> Vec<Gap> {
    let Some(y) = last(st) else { return Vec::new() };
    let G = C.G;
    let mut all: Vec<Gap> = Vec::new();
    for t in (0..st.T_max.min(st.town_active.len())).filter(|&t| st.town_active[t]) {
        for g in 0..G {
            if let (Some(gap), Some(r)) = (y.gap(G, t, g), y.at(G, t, g)) {
                all.push(Gap { town: t, good: g, market: y.market[t * G + g], reckoned: r, gap });
            }
        }
    }
    let size = |g: &Gap| isostate_globe::m::ln(1.0 + g.gap).abs();
    all.sort_by(|a, b| size(b).total_cmp(&size(a)).then(a.town.cmp(&b.town)).then(a.good.cmp(&b.good)));
    all.truncate(n);
    all
}

/// The way or the town a reckoned price comes from, in words.
pub fn from_words(st: &State, C: &Content, code: u32) -> String {
    match Source::of_code(code, C.M, C.NS) {
        Source::None => "none".into(),
        Source::Method(m) => C.method_label.get(m).cloned().unwrap_or_default(),
        Source::Sector(s) => C.sector_label.get(s).cloned().unwrap_or_default(),
        Source::Town(t) => format!("from {}", st.town_name.get(t).cloned().unwrap_or_default()),
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Reckoning { on, towns, goods, first, prices, shares, from, last, open, closed, speed });
crate::state_file::keep!(Year { year, price, parts, presence, from, market, passes });
