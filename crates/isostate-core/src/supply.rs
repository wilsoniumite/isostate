//! Supply watches: every way of getting a good, cheapest first
//! (docs/designs/supply.md, piece 1).
//!
//! At each year's end, for every town and every good, the ways of getting it,
//! each with what a unit costs and how much it can give in a year: every works
//! standing in the town that makes it, at a run's cost (its inputs, heat and
//! hours at the year's prices and the town's wage; its plant is built); the
//! land's sectors that made it, at the year's cost a unit from the books; and
//! what each joined town that made more than it used could send, at its own
//! line's price with the handling and the freight. Lined up cheapest first,
//! the line's price is the cost of the last way needed to supply what was
//! bought in the year, less what the shelf gave (the merchants' stock drawn
//! down in the year, made before and served first). Where every way together
//! gives less, there is no way left: no hand's way is on the line yet (that is
//! piece 2).
//!
//! Then every plan of the year (`plans::Note`, a new works, a sister or a
//! growth) is put on its good's line at its run's cost and its capacity, and
//! the price it leaves is read: what it would earn there over its plant.
//!
//! It watches and writes nothing back. It reads the state, the year's books
//! and the reckoning, draws no random number, and a run with it listening is
//! the same run to the byte (`tests/supply.rs`). Nothing of it is saved.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::accounts::{self, KG, KL, KT, KW};
use crate::content::Content;
use crate::params::Params;
use crate::plans::{Kind, Note};
use crate::reckoning::Source;
use crate::state::State;

/// A market price within this share of the line's (or the reckoned) price
/// stands "within" it; the brief's measure, picked by hand.
pub const WITHIN: f64 = 0.25;

/// Where a way on the line comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// a works standing in the town (a counted record is one way, all its shops)
    Works(usize),
    /// the land's sector that made it in the town
    Sector(usize),
    /// sent from this joined town, as far as its spare goes
    Town(usize),
    /// a plan read on the line (`plan_left`)
    Plan,
}

/// One way of getting a good in a town.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub from: Origin,
    /// what a unit costs by this way
    pub cost: f64,
    /// what it can give in a year
    pub cap: f64,
    /// what it did make (or send) in the year
    pub made: f64,
    /// a run of it gives several goods, whose cost is shared by what each sold for
    pub joint: bool,
}

/// One town's ways of getting one good, cheapest first.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub ways: Vec<Way>,
    /// what was bought in the town in the year, by every buyer for use there
    pub bought: f64,
    /// of it, by households and landlords
    pub households: f64,
    /// what the shelf gave: the merchants' stock drawn down in the year, served first
    pub shelf: f64,
}

impl Line {
    /// What the ways must give of `q` bought: what the shelf did not.
    pub fn need(&self, q: f64) -> f64 {
        q - self.shelf
    }
}

/// The cost of the last way needed to give `q` (the first unit's where
/// nothing is asked); None where every way together gives less.
pub fn price_at(ways: &[Way], q: f64) -> Option<f64> {
    last_needed(ways, q).map(|i| ways[i].cost)
}

/// The way whose cost `price_at` reads: the last needed to give `q`.
pub fn last_needed(ways: &[Way], q: f64) -> Option<usize> {
    if ways.is_empty() {
        return None;
    }
    if !(q > 0.0) {
        return Some(0);
    }
    let mut cum = 0.0;
    for (i, w) in ways.iter().enumerate() {
        cum += w.cap;
        if cum >= q * (1.0 - 1e-9) {
            return Some(i);
        }
    }
    None
}

/// Ways sorted cheapest first, the same at a tie on every machine.
fn sort(ways: &mut [Way]) {
    let key = |f: &Origin| match *f {
        Origin::Works(x) => (0, x),
        Origin::Sector(x) => (1, x),
        Origin::Town(x) => (2, x),
        Origin::Plan => (3, 0),
    };
    ways.sort_by(|a, b| a.cost.total_cmp(&b.cost).then(key(&a.from).cmp(&key(&b.from))));
}

/// A works' running costs, read the way the month runs it: a run's goods, its
/// heat and its hours a unit of capacity.
struct Run {
    inputs: Vec<(usize, f64)>,
    heat: f64,
    hours: f64,
}

/// The year's lines, every town by every good, `[T * G]`.
#[derive(Clone, Debug, Default)]
pub struct Year {
    pub year: i64,
    pub towns: usize,
    pub goods: usize,
    pub lines: Vec<Line>,
    /// the year's market price (NaN where none)
    pub market: Vec<f64>,
    /// the reckoned price (NaN where none)
    pub reckoned: Vec<f64>,
    /// the reckoned price leans on a borrowed market price somewhere in its way
    pub borrowed: Vec<bool>,
    /// the line's price (NaN where no way is left)
    pub line: Vec<f64>,
    /// each (town, method) with two works or more: the dearest run over the cheapest, and the pair
    pub spread: Vec<(usize, usize, f64)>,
    /// works with a good bought that has no price in the town, left off the line
    pub works_unpriced: usize,
    /// each (town, method): the cheapest run of its works standing
    pub cheapest: BTreeMap<(usize, usize), f64>,
    /// the year's prices a run and a plan are costed at, and the households choose at:
    /// the market's mean, or the town's price now where it had none (infinite for neither)
    prices: Vec<f64>,
    /// a town's wage, and the year's household budget a head a month
    wage: Vec<f64>,
    budget: Vec<f64>,
}

impl Year {
    pub fn at(&self, t: usize, g: usize) -> &Line {
        &self.lines[t * self.goods + g]
    }
}

/// What a column of the books is.
fn col(fields: &[&str], name: &str) -> usize {
    fields.iter().position(|&n| n == name).expect("a column of the books")
}

/// The run of method `m` at capacity `K` and productivity `prod`, its hands
/// walking out to `cell` where it stands, its machines holding `held` (a
/// standing works' own) or the town's target (a plan).
fn run_of(st: &State, C: &Content, P: &Params, t: usize, m: usize, K: f64, prod: f64, cell: Option<usize>, held: Option<&[f64; crate::tasks::K]>) -> Option<(Run, f64)> {
    let care = crate::care::method(C);
    let (fac, heat, l0) = crate::econ::unit_factors(C, care, m, K, prod);
    if !(fac.is_finite() && heat.is_finite() && l0.is_finite()) {
        return None;
    }
    let mut l = [l0];
    if let Some(c) = cell {
        crate::works::walk_to_work(st, P, &[c], &mut l);
    }
    let base = l[0];
    let mut hours = base;
    let mut inputs: Vec<(usize, f64)> = (0..C.G).filter(|&g| C.m_in[(m, g)] != 0.0).map(|g| (g, C.m_in[(m, g)] * fac)).collect();
    let adj = match held {
        Some(h) => crate::tasks::adjust(st, C, P, t, m, h),
        None => crate::tasks::at_target(st, C, P, t, m),
    };
    if let Some(a) = adj {
        hours = base * a.factor;
        inputs.extend(a.run.iter().map(|&(g, v)| (g, base * v)));
    }
    Some((Run { inputs, heat, hours }, base))
}

/// Read the lines of the year the books have just closed. None while the
/// books are off or empty.
pub fn read(st: &State, C: &Content, P: &Params, year: i64) -> Option<Year> {
    let b = &st.acct;
    if !b.on {
        return None;
    }
    let rec = b.year(b.hist.n.checked_sub(1)?)?;
    let (T, G, NS) = (st.T_max, C.G, C.NS);
    let f = |v: f32| v as f64;
    let gf = accounts::GOODS_FIELDS;
    let (g_price, g_made) = (col(&gf, "price"), col(&gf, "made"));
    let used_cols: Vec<usize> = ["households", "landlords", "works_inputs", "works_fuel", "land", "building", "projects"].iter().map(|n| col(&gf, n)).collect();
    let hh_cols = [col(&gf, "households"), col(&gf, "landlords")];
    let (g_open, g_stock) = (col(&gf, "stock_open"), col(&gf, "stock"));
    let lf = accounts::LAND_FIELDS;
    let (l_out, l_wages, l_cart, l_inputs) = (col(&lf, "out"), col(&lf, "wages"), col(&lf, "carting"), col(&lf, "inputs"));
    let tf = accounts::TOWN_FIELDS;
    let (t_wage, t_pop, t_hh, t_lords) = (col(&tf, "wage"), col(&tf, "pop"), col(&tf, "spend_households"), col(&tf, "spend_landlords"));
    let w_out = col(&accounts::WORKS_FIELDS, "out");
    let towns: Vec<usize> = (0..T.min(st.town_active.len())).filter(|&t| st.town_active[t]).collect();
    let good = |t: usize, g: usize, c: usize| f(rec.goods[(t * G + g) * KG + c]);

    let mut y = Year {
        year,
        towns: T,
        goods: G,
        lines: vec![Line::default(); T * G],
        market: vec![f64::NAN; T * G],
        reckoned: vec![f64::NAN; T * G],
        borrowed: vec![false; T * G],
        line: vec![f64::NAN; T * G],
        spread: Vec::new(),
        works_unpriced: 0,
        cheapest: BTreeMap::new(),
        prices: vec![f64::INFINITY; T * G],
        wage: vec![0.0; T],
        budget: vec![0.0; T],
    };
    // the year's prices: the market's mean, or where it had none the price the
    // town stands at now (a good bought by a works the month it opened)
    let mut pin = vec![f64::NAN; T * G];
    for &t in &towns {
        for g in 0..G {
            let k = t * G + g;
            let p = good(t, g, g_price);
            if p > 0.0 {
                y.market[k] = p;
                pin[k] = p;
            } else if st.price.data.len() == T * G && st.price[(t, g)] > 0.0 && st.price[(t, g)].is_finite() {
                pin[k] = st.price[(t, g)];
            }
            if pin[k].is_finite() {
                y.prices[k] = pin[k];
            }
            let line = &mut y.lines[k];
            line.bought = used_cols.iter().map(|&c| good(t, g, c).max(0.0)).sum();
            line.households = hh_cols.iter().map(|&c| good(t, g, c).max(0.0)).sum();
            line.shelf = (good(t, g, g_open) - good(t, g, g_stock)).max(0.0);
        }
        let w = f(rec.towns[t * KT + t_wage]);
        y.wage[t] = if w > 0.0 { w } else { st.wage.get(t).copied().unwrap_or(0.0) };
        let pop = f(rec.towns[t * KT + t_pop]);
        if pop > 0.0 {
            y.budget[t] = (f(rec.towns[t * KT + t_hh]) + f(rec.towns[t * KT + t_lords])).max(0.0) / pop / 12.0;
        }
    }
    // the reckoned price, and whether its way leans on a borrowed market price
    if let Some(rk) = crate::reckoning::last(st).filter(|r| r.price.len() == T * G) {
        for &t in &towns {
            for g in 0..G {
                if let Some(r) = rk.at(G, t, g) {
                    y.reckoned[t * G + g] = r;
                }
            }
        }
        for &t in &towns {
            for g in 0..G {
                y.borrowed[t * G + g] = leans(st, C, P, rk, t, g, 0);
            }
        }
    }
    // a share of a run's cost for each output, by what each sold for
    let worth = |t: usize, g: usize| {
        let p = pin[t * G + g];
        if p.is_finite() { p } else { C.base_price[g] }
    };
    let shares_of = |t: usize, outs: &[(usize, f64)]| -> Vec<(usize, f64, f64)> {
        let v: Vec<f64> = outs.iter().map(|&(g, yld)| (yld * worth(t, g)).max(0.0)).collect();
        let sum: f64 = v.iter().sum();
        outs.iter().zip(&v).filter(|((_, yld), _)| *yld > 0.0).map(|(&(g, yld), &v)| (g, yld, if sum > 0.0 { v / sum } else { 1.0 / outs.len() as f64 })).collect()
    };
    // heat a unit at the town's fuels, as the works mix them
    let fuels = &C.fuel_goods;
    let heat_f: Vec<f64> = fuels.iter().map(|&g| C.heat[g]).collect();
    let mut share = vec![0.0; fuels.len()];
    let heat_unit: Vec<f64> = (0..T)
        .map(|t| {
            if !towns.contains(&t) || fuels.is_empty() {
                return f64::INFINITY;
            }
            let fp: Vec<f64> = fuels.iter().map(|&g| if pin[t * G + g].is_finite() { pin[t * G + g] } else { f64::INFINITY }).collect();
            if fp.iter().all(|p| !p.is_finite()) {
                return f64::INFINITY;
            }
            crate::econ::heat_mix(&fp, &heat_f, P.heat_theta, &mut share)
        })
        .collect();
    let run_cost = |t: usize, r: &Run| -> Option<f64> {
        let mut c = r.hours * y.wage[t];
        for &(g, q) in &r.inputs {
            let p = pin[t * G + g];
            if !p.is_finite() {
                return None;
            }
            c += q * p;
        }
        if r.heat > 0.0 {
            let h = heat_unit[t];
            if !h.is_finite() {
                return None;
            }
            c += r.heat * h;
        }
        c.is_finite().then_some(c)
    };

    // ---- the works standing
    let mut row_of = vec![usize::MAX; st.F_count];
    for (j, &fid) in rec.works_id.iter().enumerate() {
        if (fid as usize) < row_of.len() {
            row_of[fid as usize] = j;
        }
    }
    let mut by_tm: BTreeMap<(usize, usize), (f64, f64)> = BTreeMap::new();
    for fid in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_K[f] > 1e-9) {
        let (t, m) = (st.f_town[fid], st.method(fid));
        if !towns.contains(&t) || !(y.wage[t] > 0.0) {
            continue;
        }
        let held = st.tasks.f_held.get(fid);
        let held = held.filter(|h| h.iter().any(|&x| x > 0.0));
        let Some((run, _)) = run_of(st, C, P, t, m, st.shop_K(fid), st.f_prod[fid], Some(st.f_cell[fid]), held) else { continue };
        let Some(cost) = run_cost(t, &run) else {
            y.works_unpriced += 1;
            continue;
        };
        let out = match row_of[fid] {
            j if j != usize::MAX => f(rec.works[j * KW + w_out]).max(0.0),
            _ => 0.0,
        };
        let outs = &C.method_outputs[m];
        let joint = outs.iter().filter(|o| o.1 > 0.0).count() > 1;
        for (g, yld, sh) in shares_of(t, outs) {
            y.lines[t * G + g].ways.push(Way { from: Origin::Works(fid), cost: cost * sh / yld, cap: 12.0 * st.f_K[fid] * yld, made: out * yld, joint });
        }
        // the spread among the works of one method in one town, a run's cost
        let e = by_tm.entry((t, m)).or_insert((f64::INFINITY, 0.0));
        e.0 = e.0.min(cost);
        e.1 = e.1.max(cost);
    }
    let mut n_tm: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for fid in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_K[f] > 1e-9) {
        *n_tm.entry((st.f_town[fid], st.method(fid))).or_default() += 1;
    }
    for (&(t, m), &(lo, hi)) in &by_tm {
        if n_tm.get(&(t, m)).copied().unwrap_or(0) >= 2 && lo > 0.0 {
            y.spread.push((t, m, hi / lo));
        }
        y.cheapest.insert((t, m), lo);
    }

    // ---- the land
    for &t in &towns {
        for s in 0..NS {
            let r = &rec.land[(t * NS + s) * KL..(t * NS + s + 1) * KL];
            let out = f(r[l_out]);
            if !(out > 0.0) {
                continue;
            }
            // its wages, its carting to market and its machinery a unit; its rent is
            // what the earlier loads leave over, not a cost of the last
            let cost = (f(r[l_wages]).max(0.0) + f(r[l_cart]).max(0.0) + f(r[l_inputs]).max(0.0)) / out;
            let outs = &C.sector_outputs[s];
            let joint = outs.iter().filter(|o| o.1 > 0.0).count() > 1;
            for (g, yld, sh) in shares_of(t, outs) {
                y.lines[t * G + g].ways.push(Way { from: Origin::Sector(s), cost: cost * sh / yld, cap: out * yld, made: out * yld, joint });
            }
        }
    }
    for &t in &towns {
        for g in 0..G {
            sort(&mut y.lines[t * G + g].ways);
        }
    }

    // ---- brought: each joined town that made more than it used, at its own line's
    // price (of its own ways) with the handling and the freight, as far as its spare goes
    let local: Vec<f64> = (0..T * G).map(|k| price_at(&y.lines[k].ways, y.lines[k].need(y.lines[k].bought)).unwrap_or(f64::NAN)).collect();
    let freight: Vec<f64> = (0..T).map(|s| if towns.contains(&s) { crate::carriage::freight_at(st, P, s) } else { 0.0 }).collect();
    for g in crate::tree::traded_goods(C) {
        for &t in &towns {
            let mut add = Vec::new();
            for &s in towns.iter().filter(|&&s| s != t) {
                let cost = st.town_cost[(s, t)];
                let ks = s * G + g;
                let spare = good(s, g, g_made) - y.lines[ks].bought;
                let p = local[ks];
                if !(cost.is_finite() && spare > 0.0 && p.is_finite()) {
                    continue;
                }
                let unit = p + P.handling * p + freight[s] * C.weight[g] * cost;
                add.push(Way { from: Origin::Town(s), cost: unit, cap: spare, made: 0.0, joint: false });
            }
            if !add.is_empty() {
                let ways = &mut y.lines[t * G + g].ways;
                ways.extend(add);
                sort(ways);
            }
        }
    }
    for &t in &towns {
        for g in 0..G {
            let k = t * G + g;
            y.line[k] = price_at(&y.lines[k].ways, y.lines[k].need(y.lines[k].bought)).unwrap_or(f64::NAN);
        }
    }
    Some(y)
}

/// Whether the reckoned price of `g` in `t` leans on a borrowed market price:
/// its way buys a good, a fuel or a plant with no reckoned price in the town,
/// or it is brought from a town where it does.
fn leans(st: &State, C: &Content, P: &Params, rk: &crate::reckoning::Year, t: usize, g: usize, depth: usize) -> bool {
    let G = C.G;
    let none = |g: usize| rk.at(G, t, g).is_none();
    match Source::of_code(rk.from[t * G + g], C.M, C.NS) {
        Source::None => false,
        Source::Method(m) => {
            (0..G).any(|g| (C.m_in[(m, g)] != 0.0 || C.m_cap[(m, g)] != 0.0) && none(g))
                || (C.m_heat[m] > 0.0 && !C.fuel_goods.iter().any(|&f| !none(f)))
                || crate::tasks::at_target(st, C, P, t, m).is_some_and(|a| a.run.iter().chain(&a.plant).any(|&(g, _)| none(g)))
        }
        Source::Sector(_) => false,
        Source::Town(s) => depth < 4 && s != t && leans(st, C, P, rk, s, g, depth + 1),
    }
}

/// Where a line clears: the price at which what is asked (`asked`, falling
/// with the price where `elastic`) is what the ways cheaper than it give.
/// It is the cost of the last way needed, or, where buyers will not pay what
/// the next way costs, the price at which they want just what the cheaper
/// ways make. Some(price, what is asked there); None where even every way
/// together gives less than is asked at the market's price `market` (and, for
/// a good households buy, at sixty-four times it).
pub fn clear(ways: &[Way], asked: &dyn Fn(f64) -> f64, elastic: bool, market: f64) -> Option<(f64, f64)> {
    let n = ways.len();
    if n == 0 {
        return None;
    }
    if !elastic {
        let q = asked(f64::NAN);
        return price_at(ways, q).map(|p| (p, q));
    }
    let mut cum = Vec::with_capacity(n);
    let mut sum = 0.0;
    for w in ways {
        sum += w.cap;
        cum.push(sum);
    }
    // the price at which what is asked is `have`, between `lo` and `hi` (asked(lo) > have >= asked(hi))
    let root = |mut lo: f64, mut hi: f64, have: f64| {
        for _ in 0..12 {
            let mid = 0.5 * (lo + hi);
            if asked(mid) > have { lo = mid } else { hi = mid }
        }
        let p = 0.5 * (lo + hi);
        (p, have)
    };
    // the first way whose cumulative capacity meets what is asked at its own cost
    let meets = |i: usize| {
        let q = asked(ways[i].cost);
        (cum[i] >= q * (1.0 - 1e-9), q)
    };
    let (ok_last, q_last) = meets(n - 1);
    if !ok_last {
        // past the last way: the price at which buyers want just what every way gives
        let have = cum[n - 1];
        let mut hi = market.max(ways[n - 1].cost);
        let top = 64.0 * hi;
        while asked(hi) > have {
            hi *= 4.0;
            if hi > top || !hi.is_finite() {
                return None;
            }
        }
        let _ = q_last;
        return Some(root(ways[n - 1].cost, hi, have));
    }
    let (mut lo, mut hi) = (0usize, n - 1);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if meets(mid).0 { hi = mid } else { lo = mid + 1 }
    }
    let i = lo;
    let q = asked(ways[i].cost);
    let before = if i > 0 { cum[i - 1] } else { 0.0 };
    if i > 0 && before >= q && ways[i - 1].cost < ways[i].cost {
        // the ways before it are enough at its cost: buyers want just what they give at a price between
        return Some(root(ways[i - 1].cost, ways[i].cost, before));
    }
    Some((ways[i].cost, q))
}

/// What the households of town `t` buy a head of good `g` in a month at the
/// year's prices with `g` at `p`, with the year's budget a head (`wants`).
fn households_at(C: &Content, y: &Year, ctx: &Choice, t: usize, g: usize, p: f64) -> f64 {
    let G = y.goods;
    let mut row = y.prices[t * G..(t + 1) * G].to_vec();
    row[g] = p;
    let shop = crate::wants::Shop::at(&row, &ctx.servers, &ctx.needs);
    let weights = match &ctx.weights {
        Some(w) => w.row(t).to_vec(),
        None => C.weights.clone(),
    };
    let held = vec![0.0; C.S];
    let (mut low, mut more) = (vec![0.0; C.S], vec![0.0; C.S]);
    crate::wants::choose(y.budget[t], &ctx.needs, &weights, &shop, &held, &mut low, &mut more);
    let mut out = Vec::new();
    crate::wants::goods_of(&shop, &low, &more, &mut out);
    out.iter().filter(|o| o.1 == g).map(|o| o.2).sum()
}

/// What the households' choice reads, once a year.
struct Choice {
    servers: Vec<Vec<(usize, f64)>>,
    needs: Vec<crate::wants::Need>,
    weights: Option<crate::mat::Mat>,
}

/// One plan read on its good's line.
#[derive(Clone, Copy, Debug)]
pub struct Left {
    pub note: Note,
    /// its return a year at the price it leaves, over its plant at the year's prices
    pub roi: f64,
    /// a run's outputs at the price left, over the market's
    pub price_over_market: f64,
    /// no way was left on a line of its goods, even with it: the price left is not known
    pub no_way: bool,
    /// it sells nothing at the price left: dearer than the last way needed
    pub idle: bool,
    /// its run's cost over the price left of its named output's share, and over
    /// the cheapest run of a works of its method standing in the town (NaN for none)
    pub cost_over_price: f64,
    pub cost_over_cheapest: f64,
}

/// Every plan of `notes` that is a works' (new, sister, growth), put on the
/// lines of the goods it makes at its run's cost and its capacity: the
/// price it leaves, and its return there. The quantity is the year's, with
/// the households' part as they would buy at the price left (`wants`), and
/// the works' asks as they were.
pub fn plans_left(st: &State, C: &Content, P: &Params, y: &Year, notes: &[Note]) -> Vec<Left> {
    let G = y.goods;
    let ctx = Choice {
        servers: C.household_servers(&st.tech_year).into_owned(),
        needs: crate::wants::needs(C, P),
        weights: crate::care::town_rich(st, C, P, &C.weights),
    };
    let mut base: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut best_cell: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut out = Vec::new();
    for n in notes.iter().filter(|n| matches!(n.kind, Kind::New | Kind::Sister | Kind::Growth)) {
        let (t, m) = (n.town, n.what);
        if t >= y.towns || !(y.wage[t] > 0.0) || !n.roi.is_finite() {
            continue;
        }
        // its capacity: a growth that would ask for nothing is read at the limit of a small one
        let K = if n.cap > 0.0 { n.cap } else { 1e-6 * C.m_K0[m] };
        // its productivity on the town's best cell for it, as a site's plan reads it
        // (`firms::evaluate_sites`): the works of its method already there lift it
        let agglo = *best_cell.entry((t, m)).or_insert_with(|| {
            crate::firms::standable_cells(st, t).iter().map(|&c| 1.0 + P.agglo_same * isostate_globe::m::ln_1p(st.same_counts[(m, c)])).fold(1.0, f64::max)
        });
        let know = st.know[(t, m)];
        let prod = st.method_A[m] * (0.5 + 0.5 * know) * agglo * crate::city::scale(st, t).unwrap_or(1.0);
        let Some((run, base_l)) = run_of(st, C, P, t, m, K, prod, None, None) else { continue };
        // its cost a run, at the year's prices (as `read` prices a works')
        let price = |g: usize| {
            let p = y.prices[t * G + g];
            if p.is_finite() { p } else { f64::NAN }
        };
        let mut cost = run.hours * y.wage[t];
        let mut ok = true;
        for &(g, q) in &run.inputs {
            let p = price(g);
            ok &= p.is_finite();
            cost += q * p;
        }
        if run.heat > 0.0 {
            let fuels = &C.fuel_goods;
            let fp: Vec<f64> = fuels.iter().map(|&g| y.prices[t * G + g]).collect();
            let heat_f: Vec<f64> = fuels.iter().map(|&g| C.heat[g]).collect();
            let mut sh = vec![0.0; fuels.len()];
            let h = if fp.iter().any(|p| p.is_finite()) { crate::econ::heat_mix(&fp, &heat_f, P.heat_theta, &mut sh) } else { f64::NAN };
            ok &= h.is_finite();
            cost += run.heat * h;
        }
        // its plant at the year's prices, and its machines' at the town's target
        let mut plant = C.sum_goods(|g| if C.m_cap[(m, g)] != 0.0 { C.m_cap[(m, g)] * price(g) } else { 0.0 });
        if let Some(adj) = crate::tasks::at_target(st, C, P, t, m) {
            plant += crate::tasks::plant_cost(&adj, base_l, &|g| price(g));
        }
        if !(ok && cost.is_finite() && plant.is_finite() && plant > 0.0) {
            continue;
        }
        let outs = &C.method_outputs[m];
        let v: Vec<f64> = outs.iter().map(|&(g, yld)| (yld * if price(g).is_finite() { price(g) } else { C.base_price[g] }).max(0.0)).collect();
        let sum: f64 = v.iter().sum();
        let (mut margin, mut at_left, mut at_market, mut no_way, mut sells, mut over) = (0.0, 0.0, 0.0, false, 0.0, f64::NAN);
        for (&(g, yld), &vg) in outs.iter().zip(&v) {
            if !(yld > 0.0) {
                continue;
            }
            let k = t * G + g;
            let sh = if sum > 0.0 { vg / sum } else { 1.0 / outs.len() as f64 };
            let c = cost * sh / yld;
            let cap = 12.0 * K * yld;
            let line = &y.lines[k];
            let mut ways = line.ways.clone();
            ways.push(Way { from: Origin::Plan, cost: c, cap, made: 0.0, joint: outs.len() > 1 });
            sort(&mut ways);
            let market = y.market[k];
            // what is asked at a price: the works' asks as they were, the households' as
            // they would choose there, by what they buy a head at it over at the market's
            let q0 = if line.households > 0.0 && market.is_finite() && y.budget[t] > 0.0 {
                *base.entry((t, g)).or_insert_with(|| households_at(C, y, &ctx, t, g, market))
            } else {
                0.0
            };
            let asked = |p: f64| {
                if q0 > 0.0 {
                    line.need(line.bought - line.households + line.households * households_at(C, y, &ctx, t, g, p) / q0)
                } else {
                    line.need(line.bought)
                }
            };
            let Some((p, q)) = clear(&ways, &asked, q0 > 0.0, market) else {
                no_way = true;
                continue;
            };
            // what it sells: all of its capacity where it is cheaper than the last way
            // needed, what is left to give where it is the last, nothing where dearer
            let cheaper: f64 = ways.iter().filter(|w| w.cost < c).map(|w| w.cap).sum();
            let sold = if c > p { 0.0 } else { cap.min((q - cheaper).max(0.0)) };
            margin += sold * (p - c);
            sells += sold;
            if g == C.method_out[m] {
                over = c / p;
            }
            at_left += yld * p;
            at_market += yld * if market.is_finite() { market } else { p };
        }
        out.push(Left { note: *n, roi: margin / (K * plant), price_over_market: if at_market > 0.0 { at_left / at_market } else { f64::NAN }, no_way, idle: !(sells > 0.0), cost_over_price: over, cost_over_cheapest: y.cheapest.get(&(t, m)).map_or(f64::NAN, |&lo| cost / lo) });
    }
    out
}

/// The watch over one history: every year's plans read on the line, by
/// decade, and the report's lines at the marks.
#[derive(Clone, Debug, Default)]
pub struct Watch {
    /// by decade: each plan's return reckoned, and its return at the price left
    /// (NaN where no way was left even with it), and whether it sells nothing there
    by: BTreeMap<i64, Vec<(f64, f64, bool)>>,
    /// the highest at the price left, one each town and method
    best: BTreeMap<(usize, usize), (f64, Left)>,
    /// the plans that sell nothing at the price left: their run's cost over that price,
    /// and over the cheapest run of their method's works standing in the town
    idle: (Vec<f64>, Vec<f64>),
    /// the last year read
    pub last: Option<Year>,
    /// the year's new works' plans that reckoned most, the best of each method
    top: Vec<Left>,
}

/// How many of the year's new works' plans that reckoned most the report reads on the line.
pub const TOP: usize = 6;

impl Watch {
    /// The year just closed: its lines, and its plans read on them.
    pub fn year(&mut self, st: &State, C: &Content, P: &Params, year: i64, notes: &[Note]) {
        let Some(y) = read(st, C, P, year) else { return };
        let left = plans_left(st, C, P, &y, notes);
        // the new works' plans that reckoned most: the best of each method
        let mut best_new: BTreeMap<usize, Left> = BTreeMap::new();
        for l in left.iter().filter(|l| l.note.kind == Kind::New) {
            let e = best_new.entry(l.note.what).or_insert(*l);
            if l.note.roi > e.note.roi {
                *e = *l;
            }
        }
        self.top = best_new.into_values().collect();
        self.top.sort_by(|a, b| b.note.roi.total_cmp(&a.note.roi).then(a.note.what.cmp(&b.note.what)));
        self.top.truncate(TOP);
        for l in left {
            if !l.roi.is_finite() {
                continue;
            }
            self.by.entry(year.div_euclid(10) * 10).or_default().push((l.note.roi, if l.no_way { f64::NAN } else { l.roi }, l.idle));
            if l.no_way {
                continue;
            }
            if l.idle {
                self.idle.0.push(l.cost_over_price);
                if l.cost_over_cheapest.is_finite() {
                    self.idle.1.push(l.cost_over_cheapest);
                }
            }
            let e = self.best.entry((l.note.town, l.note.what)).or_insert((f64::NEG_INFINITY, l));
            if l.roi > e.0 {
                *e = (l.roi, l);
            }
        }
        self.last = Some(y);
    }

    /// The lines of the year last read, in words.
    pub fn lines(&self, st: &State, C: &Content) -> String {
        let Some(y) = &self.last else { return String::new() };
        let G = y.goods;
        let mut out = String::new();
        let towns: Vec<usize> = (0..y.towns.min(st.town_active.len())).filter(|&t| st.town_active[t]).collect();
        // the shares, weighed by what was sold (bought at the market's price)
        let (mut line, mut reck) = ([0.0f64; 5], [0.0f64; 5]);
        let (mut nline, mut nreck) = ([0usize; 5], [0usize; 5]);
        let mut none: Vec<(f64, usize, usize)> = Vec::new();
        let (mut joint, mut keeps_not, mut untraded, mut unreckoned, mut borrowed, mut sold_n) = (0, 0, 0, 0, 0, 0);
        let side = |m: f64, p: f64| -> usize {
            if !p.is_finite() {
                3
            } else if m > (1.0 + WITHIN) * p {
                1
            } else if m < (1.0 - WITHIN) * p {
                2
            } else {
                0
            }
        };
        for &t in &towns {
            for g in 0..G {
                let k = t * G + g;
                let (m, l) = (y.market[k], &y.lines[k]);
                let w = l.bought * m;
                if !(w > 0.0 && w.is_finite()) {
                    continue;
                }
                sold_n += 1;
                // (no way, but the shelf gave all that was bought)
                let a = if !y.line[k].is_finite() && l.ways.is_empty() && l.need(l.bought) <= 0.0 { 4 } else { side(m, y.line[k]) };
                line[a] += w;
                nline[a] += 1;
                if a == 3 {
                    none.push((w, t, g));
                }
                let b = side(m, y.reckoned[k]);
                reck[b] += w;
                nreck[b] += 1;
                joint += l.ways.iter().any(|w| w.joint) as usize;
                keeps_not += (C.stock_months.get(g).copied().flatten() == Some(0.0)) as usize;
                untraded += !C.traded.get(g).copied().unwrap_or(true) as usize;
                unreckoned += !y.reckoned[k].is_finite() as usize;
                borrowed += (y.reckoned[k].is_finite() && y.borrowed[k]) as usize;
            }
        }
        let total: f64 = line.iter().sum();
        let pc = |v: f64| if total > 0.0 { format!("{:.0}%", 100.0 * v / total) } else { "-".into() };
        let _ = writeln!(
            out,
            "  supply {}: {sold_n} town-goods sold; the market's price against the line's: within a quarter {} ({}), above {} ({}), below {} ({}), no way left {} ({}), no way but the shelf gave all {} ({})",
            y.year, pc(line[0]), nline[0], pc(line[1]), nline[1], pc(line[2]), nline[2], pc(line[3]), nline[3], pc(line[4]), nline[4]
        );
        let _ = writeln!(
            out,
            "    against the reckoned: within {} ({}), above {} ({}), below {} ({}), no reckoned price {} ({}); reckoned on a borrowed price {borrowed}; a way of several goods {joint}, a good that does not keep {keeps_not}, one not carried {untraded}; works left off for a good with no price {}",
            pc(reck[0]), nreck[0], pc(reck[1]), nreck[1], pc(reck[2]), nreck[2], pc(reck[3]), nreck[3], y.works_unpriced
        );
        let _ = unreckoned;
        // the line's price against the reckoned, where both stand
        let mut lr: Vec<f64> = Vec::new();
        for &t in &towns {
            for g in 0..G {
                let k = t * G + g;
                if y.lines[k].bought > 0.0 && y.line[k].is_finite() && y.reckoned[k].is_finite() && y.reckoned[k] > 0.0 {
                    lr.push(y.line[k] / y.reckoned[k]);
                }
            }
        }
        if !lr.is_empty() {
            lr.sort_by(f64::total_cmp);
            let q = |f: f64| lr[((lr.len() - 1) as f64 * f).round() as usize];
            let _ = writeln!(out, "    the line's price over the reckoned: tenth {:.2}, median {:.2}, ninth tenth {:.2}", q(0.1), q(0.5), q(0.9));
        }
        none.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        if !none.is_empty() {
            let _ = write!(out, "    most sold with no way left:");
            for &(w, t, g) in none.iter().take(10) {
                let l = &y.lines[t * G + g];
                let can: f64 = l.ways.iter().map(|w| w.cap).sum();
                let town = st.town_name.get(t).map_or("?", |s| s.as_str());
                let _ = write!(out, " {} at {town} {:.1} (ways give {:.0}% of {:.3} bought, the shelf {:.0}%);", C.good_name[g], w, 100.0 * can / l.bought, l.bought, 100.0 * l.shelf / l.bought);
            }
            out.push('\n');
        }
        if !y.spread.is_empty() {
            let mut v: Vec<&(usize, usize, f64)> = y.spread.iter().collect();
            v.sort_by(|a, b| a.2.total_cmp(&b.2));
            let med = v[(v.len() - 1) / 2].2;
            let worst = v[v.len() - 1];
            let town = st.town_name.get(worst.0).map_or("?", |s| s.as_str());
            let _ = writeln!(out, "    a run's cost among works of one method in one town, dearest over cheapest: {} pairs, median {med:.2}, worst {:.2} ({} at {town})", v.len(), worst.2, C.method_name[worst.1]);
        }
        // the year's new works' plans that reckoned most: how far their good's market
        // stands above the cost of the last way needed there, and which way that is
        if !self.top.is_empty() {
            let _ = writeln!(out, "    the new works' plans that reckoned most this year: their good's market price over the line's, and the way that sets the line");
        }
        for l in &self.top {
            let (t, m) = (l.note.town, l.note.what);
            let g = C.method_out[m];
            let k = t * G + g;
            let line = &y.lines[k];
            let town = st.town_name.get(t).map_or("?", |s| s.as_str());
            let way = match last_needed(&line.ways, line.need(line.bought)) {
                Some(i) => {
                    let w = &line.ways[i];
                    let by = match w.from {
                        Origin::Works(f) if f < st.F_count => format!("a {} works", C.method_name[st.method(f)]),
                        Origin::Works(_) => "a works".to_string(),
                        Origin::Sector(s) => C.sector_name.get(s).cloned().unwrap_or_default(),
                        Origin::Town(s) => format!("brought from {}", st.town_name.get(s).map_or("?", |x| x.as_str())),
                        Origin::Plan => "the plan".to_string(),
                    };
                    format!("{:.0}x the line's {:.4}, set by {by}, {} of {} ways", y.market[k] / y.line[k], y.line[k], i + 1, line.ways.len())
                }
                None => format!("no way left ({} ways give {:.0}% of what was bought)", line.ways.len(), 100.0 * line.ways.iter().map(|w| w.cap).sum::<f64>() / line.need(line.bought).max(1e-12)),
            };
            let left = if l.no_way { "no way left even with it".to_string() } else { format!("{:.0}% at the price left", 100.0 * l.roi) };
            let _ = writeln!(out, "      {} ({}) at {town}: reckoned {:.0}%, {left}; market {:.4}, {way}", C.method_name[m], C.good_name[g], 100.0 * l.note.roi, y.market[k]);
        }
        out
    }

    /// The plans read on the line, by decade, and the five highest at the price left.
    pub fn plan_lines(&self, st: &State, C: &Content) -> String {
        if self.by.is_empty() {
            return String::new();
        }
        let mut out = String::from("  plans on the line: decade, n, return reckoned median p90; with a way left: n, at the price left median p90 (% a year), share selling nothing there\n");
        for (d, v) in &self.by {
            let q = |mut x: Vec<f64>, f: f64| {
                if x.is_empty() {
                    return f64::NAN;
                }
                x.sort_by(f64::total_cmp);
                100.0 * x[((x.len() - 1) as f64 * f).round() as usize]
            };
            let a: Vec<f64> = v.iter().map(|p| p.0).collect();
            let left: Vec<&(f64, f64, bool)> = v.iter().filter(|p| p.1.is_finite()).collect();
            let b: Vec<f64> = left.iter().map(|p| p.1).collect();
            let idle = left.iter().filter(|p| p.2).count() as f64 / left.len().max(1) as f64;
            let _ = writeln!(out, "    {d}s {:>7} {:>9.1} {:>9.1} {:>7} {:>9.1} {:>9.1} {:>6.0}%", v.len(), q(a.clone(), 0.5), q(a, 0.9), b.len(), q(b.clone(), 0.5), q(b, 0.9), 100.0 * idle);
        }
        let med = |v: &[f64]| {
            let mut v: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
            v.sort_by(f64::total_cmp);
            if v.is_empty() { f64::NAN } else { v[(v.len() - 1) / 2] }
        };
        let _ = writeln!(
            out,
            "    plans selling nothing at the price left: {}; a run's cost over that price, median {:.2}; over the cheapest run of their method's works in the town ({} of them), median {:.2}",
            self.idle.0.len(),
            med(&self.idle.0),
            self.idle.1.len(),
            med(&self.idle.1)
        );
        let mut top: Vec<&(f64, Left)> = self.best.values().collect();
        top.sort_by(|a, b| b.0.total_cmp(&a.0));
        if !top.is_empty() {
            let _ = write!(out, "    highest at the price left:");
            for (r, l) in top.iter().take(5) {
                let town = st.town_name.get(l.note.town).map_or("?", |s| s.as_str());
                let _ = write!(out, " {} {} at {town} {:.0}% (reckoned {:.0}%, price left {:.2} of the market's);", l.note.year, C.method_name[l.note.what], 100.0 * r, 100.0 * l.note.roi, l.price_over_market);
            }
            out.push('\n');
        }
        out
    }
}
